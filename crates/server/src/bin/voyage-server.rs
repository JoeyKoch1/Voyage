//! Voyage gameserver binary: UDP socket loop over [`server::SessionManager`].
//!
//! ```text
//! cargo run -p server --bin reaper-server -- 0.0.0.0:7777 [--capture capture.log]
//! ```
//!
//! `--capture` records every inbound datagram as `<addr> <len> <hex>` so the
//! real client's wire layout can be pinned down later.

use std::fs::File;
use std::io::Write;
use std::net::UdpSocket;
use std::time::{Duration, Instant};

use server::{int_tag, names, ActorRole, DatagramLog, ServerConfig, SessionManager};
use ue_net::HandshakeReplay;
use ue_rep::PropertyValue;

fn main() -> std::io::Result<()> {
    let mut bind = "0.0.0.0:7777".to_string();
    let mut capture: Option<File> = None;
    let mut forward: Option<std::net::SocketAddr> = None;
    let mut replay: Option<HandshakeReplay> = None;
    let mut stateless = false;
    let mut beacon_bind: Option<String> = None;

    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--capture" => {
                i += 1;
                if let Some(path) = args.get(i) {
                    capture = Some(File::create(path)?);
                }
            }
            "--forward" => {
                i += 1;
                if let Some(target) = args.get(i) {
                    forward = Some(target.parse().expect("invalid --forward address"));
                }
            }
            "--stateless" => stateless = true,
            "--beacon" => {
                i += 1;
                beacon_bind = args.get(i).cloned();
            }
            "--replay" => {
                i += 1;
                if let Some(path) = args.get(i) {
                    let text = std::fs::read_to_string(path)?;
                    replay = HandshakeReplay::from_capture(&text);
                    if replay.is_none() {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "capture needs two reply lines",
                        ));
                    }
                }
            }
            other => bind = other.to_string(),
        }
        i += 1;
    }

    let socket = UdpSocket::bind(&bind)?;
    socket.set_read_timeout(Some(Duration::from_millis(10)))?;

    println!("Voyage server listening on {}", socket.local_addr()?);
    if capture.is_some() {
        println!("Capturing datagrams");
    }

    // Proxy mode: relay client datagrams to the real host while recording
    // both directions.
    if let Some(target) = forward {
        let upstream = UdpSocket::bind("0.0.0.0:0")?;
        upstream.connect(target)?;
        upstream.set_read_timeout(Some(Duration::from_millis(50)))?;
        println!("Forwarding to {target}");

        let mut capture = capture;
        let mut buffer = [0u8; 4096];
        let mut reply = [0u8; 4096];
        let mut last_client: Option<std::net::SocketAddr> = None;
        let mut waiting: std::collections::VecDeque<std::net::SocketAddr> = std::collections::VecDeque::new();
        let mut stages: std::collections::HashMap<std::net::SocketAddr, usize> = std::collections::HashMap::new();
        loop {
            if let Ok((size, from)) = socket.recv_from(&mut buffer) {
                last_client = Some(from);
                if !waiting.contains(&from) {
                    waiting.push_back(from);
                }
                let data = &buffer[..size];
                if let Some(file) = capture.as_mut() {
                    writeln!(file, "{}", DatagramLog::format_line(from, data))?;
                    file.flush()?;
                }

                // Replay the captured stateless-connect exchange stage by
                // stage (challenge, ack, next-stage ack, ...).
                let response: Option<Vec<u8>> = match replay.as_ref() {
                    Some(replay) if HandshakeReplay::is_hello(data) => {
                        replay.reply(0).map(<[u8]>::to_vec)
                    }
                    Some(replay) => {
                        let stage = stages.entry(from).or_insert(1);
                        let reply = replay.reply(*stage).map(<[u8]>::to_vec);
                        if reply.is_some() {
                            *stage += 1;
                        }
                        reply
                    }
                    None => None,
                };

                if let Some(response) = response {
                    socket.send_to(&response, from)?;
                    if let Some(file) = capture.as_mut() {
                        let hex: String = response.iter().map(|byte| format!("{byte:02x}")).collect();
                        writeln!(file, "reply {} {hex}", response.len())?;
                        file.flush()?;
                    }
                    continue;
                }

                upstream.send(data)?;
            }

            while let Ok((size, _)) = upstream.recv_from(&mut reply) {
                if let Some(file) = capture.as_mut() {
                    let hex: String = reply[..size].iter().map(|byte| format!("{byte:02x}")).collect();
                    writeln!(file, "reply {size} {hex}")?;
                    file.flush()?;
                }

                // Deliver to every client socket waiting on this exchange.
                while let Some(client) = waiting.pop_front() {
                    socket.send_to(&reply[..size], client)?;
                }
            }
        }
    }

    let mut manager = SessionManager::new(ServerConfig { stateless_enabled: stateless, ..ServerConfig::default() });

    // Content beacon: its own socket and manager (beacon control flow).
    let beacon_socket = match &beacon_bind {
        Some(addr) => {
            let socket = UdpSocket::bind(addr)?;
            socket.set_nonblocking(true)?;
            println!("Beacon listening on {}", socket.local_addr()?);
            Some(socket)
        }
        None => None,
    };
    let mut beacon_manager =
        SessionManager::new(ServerConfig { beacon_mode: true, stateless_enabled: true, ..ServerConfig::default() });
    let mut capture = capture;
    let mut buffer = [0u8; 4096];

    let mut last_tick = Instant::now();
    let mut last_demo = Instant::now();
    let mut counter = 0;

    loop {
        // 30 Hz tick: queue dirty-actor updates and flush every session.
        if last_tick.elapsed() >= Duration::from_millis(33) {
            // Demo: bump a counter so update replication can be watched live.
            if last_demo.elapsed() >= Duration::from_secs(5) {
                counter += 1;
                manager.set_property(
                    ActorRole::GameState,
                    int_tag(names::TEST_COUNTER),
                    PropertyValue::Int(counter),
                );
                last_demo = Instant::now();
            }

            manager.tick();
            for (to, datagram) in manager.drain() {
                socket.send_to(&datagram, to)?;
            }
            last_tick = Instant::now();
        }

        match socket.recv_from(&mut buffer) {
            Ok((size, from)) => {
                if let Some(file) = capture.as_mut() {
                    let line = DatagramLog::format_line(from, &buffer[..size]);
                    writeln!(file, "{line}")?;
                    file.flush()?;
                }

                if let Some(reply) = manager.handle_datagram(from, &buffer[..size]) {
                    if let Some(file) = capture.as_mut() {
                        let hex: String = reply.iter().map(|byte| format!("{byte:02x}")).collect();
                        writeln!(file, "reply {} {hex}", reply.len())?;
                        file.flush()?;
                    }
                    socket.send_to(&reply, from)?;
                }
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock
                    || error.kind() == std::io::ErrorKind::TimedOut => {}
            Err(error) => return Err(error),
        }

        // Content beacon traffic.
        if let Some(beacon_socket) = beacon_socket.as_ref() {
            let mut beacon_buffer = [0u8; 4096];
            while let Ok((size, from)) = beacon_socket.recv_from(&mut beacon_buffer) {
                if let Some(file) = capture.as_mut() {
                    writeln!(file, "beacon {}", DatagramLog::format_line(from, &beacon_buffer[..size]))?;
                    file.flush()?;
                }
                if let Some(reply) = beacon_manager.handle_datagram(from, &beacon_buffer[..size]) {
                    if let Some(file) = capture.as_mut() {
                        let hex: String = reply.iter().map(|byte| format!("{byte:02x}")).collect();
                        writeln!(file, "beacon-reply {} {hex}", reply.len())?;
                        file.flush()?;
                    }
                    beacon_socket.send_to(&reply, from)?;
                }
            }
        }
    }
}
