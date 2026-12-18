//! Dumps a captured datagram bit by bit with greedy packed-int guesses, or
//! searches a capture for the handshake layout that fits every packet.
//!
//! ```text
//! cargo run -p ue-net --bin decode_capture -- <hex>
//! cargo run -p ue-net --bin decode_capture -- --search captures/real-client-1.log
//! ```

use std::collections::HashMap;

use ue_net::{HandshakeLayout, Payload};

fn hex(text: &str) -> Vec<u8> {
    let text = text.trim();
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
        .collect()
}

fn payload_bits(data: &[u8]) -> usize {
    let last = *data.last().unwrap();
    data.len() * 8 - last.leading_zeros() as usize - 1
}

fn bit_at(data: &[u8], index: usize) -> bool {
    (data[index / 8] >> (index % 8)) & 1 == 1
}

fn read_bits(data: &[u8], start: usize, count: usize, len: usize) -> u32 {
    let mut value = 0u32;
    for i in 0..count {
        if start + i < len && bit_at(data, start + i) {
            value |= 1 << i;
        }
    }
    value
}

fn dump(label: &str, data: &[u8]) {
    let len = payload_bits(data);
    println!("== {label}: {} bytes, {len} payload bits ==", data.len());

    for start in (0..len).step_by(8) {
        let chunk: String = (start..(start + 8).min(len))
            .map(|i| if bit_at(data, i) { '1' } else { '0' })
            .collect();
        println!("  [{start:>3}] {chunk}");
    }

    // Greedy SerializeIntPacked guesses (low bit = more follows).
    let mut pos = 0;
    while pos < len {
        let mut value = 0u64;
        let mut shift = 0;
        let mut consumed = 0;
        loop {
            if pos + consumed >= len || shift > 28 {
                break;
            }
            let byte = read_bits(data, pos + consumed, 8, len);
            value |= ((byte >> 1) as u64) << shift;
            consumed += 8;
            shift += 7;
            if byte & 1 == 0 {
                break;
            }
        }
        println!("  int_packed @{pos:>3}: {value}");
        pos += consumed;
    }
}

/// Fields of a stateless-connect packet read without requiring the whole
/// packet to be valid.
#[derive(Clone, Copy)]
struct Fields {
    min_version: u8,
    version: u8,
    packet_type: u8,
    packet_count: u8,
    network_version: u32,
}

fn read_fields(payload: &Payload, layout: HandshakeLayout) -> Option<Fields> {
    let mut pos = layout.magic_header_bits;
    if layout.session_client_id {
        pos += 5;
    }
    if !payload.bit(pos)? {
        return None; // not a handshake packet
    }
    pos += 2; // handshake + restart

    let (min_version, version, packet_type, packet_count) = if layout.randomized {
        (payload.u8(pos)?, payload.u8(pos + 8)?, payload.u8(pos + 16)?, payload.u8(pos + 24)?)
    } else {
        (0, 0, 0, 0)
    };
    pos += 32;

    let network_version = if layout.net_cl_version {
        let value = payload.u32(pos)?;
        pos += 48;
        let _features = pos;
        value
    } else {
        0
    };

    Some(Fields { min_version, version, packet_type, packet_count, network_version })
}

/// Returns a description when the layout fits every packet of the capture.
fn check_layout(packets: &[(String, Vec<u8>)], layout: HandshakeLayout) -> Option<String> {
    let mut per_addr: HashMap<String, Fields> = HashMap::new();
    let mut counts_by_addr: HashMap<String, u8> = HashMap::new();
    let mut counts: Vec<u8> = Vec::new();

    for (addr, data) in packets {
        let payload = Payload::new(data);
        let fields = read_fields(&payload, layout)?;

        // Version fields must be plausible and constant per address.
        if layout.randomized {
            if fields.version > 20 || fields.min_version > fields.version {
                return None;
            }
        }

        match per_addr.get(addr) {
            None => {
                per_addr.insert(addr.clone(), fields);
                counts_by_addr.insert(addr.clone(), fields.packet_count);
            }
            Some(previous) => {
                if previous.min_version != fields.min_version
                    || previous.version != fields.version
                    || previous.packet_type != fields.packet_type
                    || previous.network_version != fields.network_version
                {
                    return None;
                }
                // Per socket the sent-packet count advances by exactly one.
                if layout.randomized {
                    let last = *counts_by_addr.get(addr)?;
                    if fields.packet_count != last.wrapping_add(1) {
                        return None;
                    }
                    counts_by_addr.insert(addr.clone(), fields.packet_count);
                }
            }
        }

        counts.push(fields.packet_count);
    }

    // The packet count is shared by both client sockets and only grows.
    if layout.randomized {
        for pair in counts.windows(2) {
            if pair[1] < pair[0] {
                return None;
            }
        }
        if counts.last()? <= counts.first()? {
            return None;
        }
    }

    let first = per_addr.values().next()?;
    Some(format!(
        "addresses={} type={} min={} cur={} netver={:#010x}",
        per_addr.len(),
        first.packet_type,
        first.min_version,
        first.version,
        first.network_version
    ))
}

fn search(path: &str) {    let text = std::fs::read_to_string(path).unwrap();
    let packets: Vec<(String, Vec<u8>)> = text
        .lines()
        .filter_map(|line| {
            let mut parts: Vec<&str> = line.split_whitespace().collect();
            if parts.first() == Some(&"beacon") {
                parts.remove(0);
            }
            let addr = parts.first()?;
            if *addr == "reply" || *addr == "beacon-reply" {
                return None;
            }
            let _len: usize = parts.get(1)?.parse().ok()?;
            let data = hex(parts.get(2)?);
            Some((addr.to_string(), data))
        })
        .collect();

    println!("{} packets", packets.len());

    for magic_header_bits in 0..=32 {
        for session_client_id in [false, true] {
            for randomized in [false, true] {
                for net_cl_version in [false, true] {
                    let layout = HandshakeLayout {
                        magic_header_bits,
                        session_client_id,
                        randomized,
                        net_cl_version,
                    };
                    if let Some(description) = check_layout(&packets, layout) {
                        println!(
                            "layout magic={magic_header_bits} sci={session_client_id} rand={randomized} netcl={net_cl_version} -> {description}"
                        );
                    }
                }
            }
        }
    }
}

/// Searches for the FNetPacketNotify header offset on small (post-handshake)
/// packets: the 14-bit sequence number must advance by one per packet sent
/// from the same address, and the history word count must fit the packet.
fn packet_search(path: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    let packets: Vec<(String, Vec<u8>)> = text
        .lines()
        .filter_map(|line| {
            let mut parts: Vec<&str> = line.split_whitespace().collect();
            if parts.first() == Some(&"beacon") {
                parts.remove(0);
            }
            let addr = parts.first()?;
            if *addr == "reply" || *addr == "beacon-reply" {
                return None;
            }
            let len: usize = parts.get(1)?.parse().ok()?;
            if len > 30 {
                return None; // handshake packets have the stateless prefix
            }
            Some((addr.to_string(), hex(parts.get(2)?)))
        })
        .collect();

    println!("{} small packets", packets.len());

    for offset in 0..=16usize {
        let mut per_addr: HashMap<String, u16> = HashMap::new();
        let mut words_seen = 0u32;
        let mut ok = true;

        for (addr, data) in &packets {
            let len = payload_bits(data);
            let mut packed = 0u32;
            for b in 0..32 {
                if offset + b >= len {
                    ok = false;
                    break;
                }
                if bit_at(data, offset + b) {
                    packed |= 1 << b;
                }
            }
            if !ok {
                break;
            }

            let sequence = ((packed >> 18) & 0x3FFF) as u16;
            let words = (packed & 0xF) + 1;
            if 32 + (words as usize) * 32 + 1 > len {
                ok = false;
                break;
            }

            match per_addr.get(addr) {
                None => {
                    per_addr.insert(addr.clone(), sequence);
                    words_seen = words;
                }
                Some(last) => {
                    // Sequence stays on retransmits and advances by one otherwise.
                    if sequence != *last && sequence != last.wrapping_add(1) & 0x3FFF {
                        ok = false;
                        break;
                    }
                    per_addr.insert(addr.clone(), sequence);
                }
            }
        }

        if ok && per_addr.len() > 1 {
            println!("packet header offset {offset}: sequences advance, history words={words_seen}");
        }
    }
}

/// Result of probing a candidate packet-header offset.
struct NotifyProbe {
    history_words: usize,
    sequence: u16,
    acked: u16,
    has_info: bool,
    /// The packet ends exactly with the connection and handler terminators.
    exact_end: bool,
}

/// Reads a candidate `FNetPacketNotify` header at `start`, then the packet-info
/// payload, and checks that the packet ends with the two termination bits
/// (connection-level, then packet-handler-level) followed only by zero padding.
fn probe_notify(data: &[u8], start: usize) -> Option<NotifyProbe> {
    use ue_bits::BitReader;
    let mut reader = BitReader::from_packet(data).ok()?;
    reader.read_bits(start).ok()?;
    let packed = reader.read_u32().ok()?;
    let history_words = ((packed & 0xF) + 1) as usize;
    let acked = ((packed >> 4) & 0x3FFF) as u16;
    let sequence = ((packed >> 18) & 0x3FFF) as u16;
    for _ in 0..history_words {
        reader.read_u32().ok()?;
    }
    let has_info = reader.read_bit().ok()?;
    if has_info {
        reader.read_int(0x10000).ok()?;
        if reader.read_bit().ok()? {
            reader.read_u8().ok()?;
        }
    }
    let exact_end = reader.read_bit().unwrap_or(false)
        && reader.read_bit().unwrap_or(false)
        && std::iter::from_fn(|| reader.read_bit().ok()).all(|bit| !bit);
    Some(NotifyProbe { history_words, sequence, acked, has_info, exact_end })
}

/// Reads a candidate bunch header at `start` (UE 5.4 layout, no channel name
/// or payload length) and returns `(control, channel, open, reliable)`.
fn probe_bunch(data: &[u8], start: usize) -> Option<(bool, u32, bool, bool)> {
    use ue_bits::BitReader;
    let mut reader = BitReader::from_packet(data).ok()?;
    reader.read_bits(start).ok()?;
    let control = reader.read_bit().ok()?;
    let mut open = false;
    if control {
        open = reader.read_bit().ok()?;
        if reader.read_bit().ok()? {
            reader.read_int(16).ok()?;
        }
    }
    reader.read_bit().ok()?; // replication paused
    let reliable = reader.read_bit().ok()?;
    let channel = reader.read_int_packed().ok()?;
    Some((control, channel, open, reliable))
}

/// Scans the post-handshake packet family for the header/bunch offset.
///
/// For every candidate offset this reports how many packets end exactly with
/// the two termination bits after a header with a given history word count,
/// and how many start with a control bunch on channel 0.
fn family_scan(path: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    let mut groups: HashMap<String, Vec<Vec<u8>>> = HashMap::new();
    for line in text.lines() {
        let mut parts: Vec<&str> = line.split_whitespace().collect();
        if parts.first() == Some(&"beacon") {
            parts.remove(0);
        }
        let Some(addr) = parts.first() else { continue };
        if *addr == "reply" || *addr == "beacon-reply" {
            continue;
        }
        let Some(len) = parts.get(1).and_then(|v| v.parse::<usize>().ok()) else { continue };
        let Some(hexstr) = parts.get(2) else { continue };
        let data = hex(hexstr);
        // Game packets keep the stateless prefix but clear its handshake bit.
        if data.len() != len || data.len() < 2 || bit_at(&data, 9) {
            continue;
        }
        groups.entry(addr.to_string()).or_default().push(data);
    }
    let packets: Vec<&Vec<u8>> = groups.values().flatten().collect();
    println!("{} post-handshake packets on {} addresses", packets.len(), groups.len());

    for extra in 0..=2 {
        for prefix in 0..=20 {
            let start = prefix + extra;
            let mut fits = 0;
            let mut exact = 0;
            let mut bunch_control = 0;
            let mut bunch_channel0 = 0;
            let mut shortest_history = usize::MAX;
            let mut example = String::new();
            for data in &packets {
                if let Some(probe) = probe_notify(data, start) {
                    fits += 1;
                    shortest_history = shortest_history.min(probe.history_words);
                    if probe.exact_end && probe.history_words <= 2 {
                        exact += 1;
                    }
                    if example.is_empty() {
                        example = format!(
                            "example: hwc={} seq={} acked={} info={}",
                            probe.history_words, probe.sequence, probe.acked, probe.has_info
                        );
                    }
                }
                if let Some((control, channel, _, _)) = probe_bunch(data, start) {
                    if control {
                        bunch_control += 1;
                        if channel == 0 {
                            bunch_channel0 += 1;
                        }
                    }
                }
            }
            println!(
                "prefix {prefix} extra {extra}: header_fits={fits} exact_end={exact} \
                 min_history={shortest_history} bunch_ctl={bunch_control} bunch_ch0={bunch_channel0} {example}"
            );
        }
    }
}

/// Tries to decode one datagram as `[optional leading bit][packet header][bunch]`
/// at a few candidate offsets, using our own parser.
fn try_packet(hexstr: &str) {
    let data = hex(hexstr);
    println!("== {} bytes ==", data.len());

    for skip in 0..=8usize {
        let mut reader = match ue_bits::BitReader::from_packet(&data) {
            Ok(reader) => reader,
            Err(error) => {
                println!("skip {skip}: packet err {error:?}");
                continue;
            }
        };
        let _ = reader.read_bits(skip);

        match ue_net::PacketHeader::read(&mut reader) {
            Ok(header) => match ue_net::Bunch::read(&mut reader) {
                Ok(bunch) => println!(
                    "skip {skip}: header seq={} acked={} words={} | bunch control={} open={} close={} reliable={} channel={} payloadBits={}",
                    header.sequence, header.acked_sequence, header.history.len(),
                    bunch.header.control, bunch.header.open, bunch.header.close,
                    bunch.header.reliable, bunch.header.channel, bunch.payload_bits
                ),
                Err(error) => println!("skip {skip}: header ok (seq={}), bunch err {error:?}", header.sequence),
            },
            Err(error) => println!("skip {skip}: header err {error:?}"),
        }
    }
}

/// Scans a capture for datagrams that parse as a control-channel open bunch
/// (channel 0, control=true, open=true) - the anchor for aligning the prefix.
fn find_control_open(path: &str) {
    let text = std::fs::read_to_string(path).unwrap();
    for line in text.lines() {
        let mut parts: Vec<&str> = line.split_whitespace().collect();
        let direction = if parts.first() == Some(&"beacon") {
            parts.remove(0);
            "beacon"
        } else if parts.first() == Some(&"reply") || parts.first() == Some(&"beacon-reply") {
            continue;
        } else {
            "client"
        };
        let Some(hexstr) = parts.get(2) else { continue };
        let data = hex(hexstr);
        if data.len() < 7 {
            continue;
        }

        for skip in 0..=8usize {
            let Ok(mut reader) = ue_bits::BitReader::from_packet(&data) else { continue };
            let _ = reader.read_bits(skip);
            let Ok(header) = ue_net::PacketHeader::read(&mut reader) else { continue };
            let Ok(bunch) = ue_net::Bunch::read(&mut reader) else { continue };
            if bunch.header.control && bunch.header.open && bunch.header.channel == 0 {
                println!(
                    "{direction} skip={skip} seq={} acked={} words={} open ch0 payloadBits={} hex={}",
                    header.sequence, header.acked_sequence, header.history.len(), bunch.payload_bits, hexstr
                );
            }
        }
    }
}

/// Walks one datagram through the 5.4 `ReceivedPacket` read path field by
/// field, printing the remaining bit count after each step.
fn walk(hexstr: &str, skip: usize) {
    let data = hex(hexstr);
    let mut reader = match ue_bits::BitReader::from_packet(&data) {
        Ok(reader) => reader,
        Err(error) => {
            println!("packet error: {error:?}");
            return;
        }
    };

    println!("== {} bytes, {} payload bits, prefix {} ==", data.len(), reader.bits_left(), skip);
    let _ = reader.read_bits(skip);

    let packed = match reader.read_u32() {
        Ok(value) => value,
        Err(error) => {
            println!("header err {error:?}");
            return;
        }
    };
    let seq = (packed >> 18) & 0x3FFF;
    let acked = (packed >> 4) & 0x3FFF;
    let words = (packed & 0xF) + 1;
    println!("[{:>4}] notify header: seq={seq} acked={acked} historyWords={words}", reader.bits_left());

    for _ in 0..words {
        if reader.read_u32().is_err() {
            println!("history err");
            return;
        }
    }
    println!("[{:>4}] history", reader.bits_left());

    match reader.read_bit() {
        Ok(has) => {
            println!("[{:>4}] bHasPacketInfoPayload={has}", reader.bits_left());
            if has {
                let jitter = reader.read_int(1024).unwrap_or(0); // 10 bits
                let frame = reader.read_bit().unwrap_or(false);
                println!("[{:>4}] jitter={jitter} bHasServerFrameTime={frame}", reader.bits_left());
            }
        }
        Err(error) => {
            println!("packet info err {error:?}");
            return;
        }
    }

    let control = reader.read_bit().unwrap_or(false);
    let open = control && reader.read_bit().unwrap_or(false);
    let close = control && reader.read_bit().unwrap_or(false);
    println!("[{:>4}] bunch: control={control} open={open} close={close}", reader.bits_left());
    if close {
        let reason = reader.read_int(16).unwrap_or(0);
        println!("[{:>4}] closeReason={reason}", reader.bits_left());
    }
    let paused = reader.read_bit().unwrap_or(false);
    let reliable = reader.read_bit().unwrap_or(false);
    let channel = reader.read_int_packed().unwrap_or(u32::MAX);
    println!("[{:>4}] paused={paused} reliable={reliable} channel={channel}", reader.bits_left());
    let exports = reader.read_bit().unwrap_or(false);
    let mapped = reader.read_bit().unwrap_or(false);
    let partial = reader.read_bit().unwrap_or(false);
    println!("[{:>4}] packageMapExports={exports} mustBeMapped={mapped} partial={partial}", reader.bits_left());
    if partial {
        let initial = reader.read_bit().unwrap_or(false);
        let fin = reader.read_bit().unwrap_or(false);
        println!("[{:>4}] partialInitial={initial} partialFinal={fin}", reader.bits_left());
    }
    if reliable {
        let chseq = reader.read_int(32767).unwrap_or(0);
        println!("[{:>4}] reliable sequence={chseq}", reader.bits_left());
    }
    println!("[{:>4}] payload bits left", reader.bits_left());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--walk") {
        let skip: usize = args.get(2).and_then(|value| value.parse().ok()).unwrap_or(0);
        if let Some(packet) = args.get(1) {
            walk(packet, skip);
        }
        return;
    }
    if args.first().map(String::as_str) == Some("--find-control") {
        if let Some(path) = args.get(1) {
            find_control_open(path);
        }
        return;
    }
    if args.first().map(String::as_str) == Some("--packet") {
        if let Some(packet) = args.get(1) {
            try_packet(packet);
        }
        return;
    }
    if args.first().map(String::as_str) == Some("--search") {
        if let Some(path) = args.get(1) {
            search(path);
        }
        return;
    }
    if args.first().map(String::as_str) == Some("--packet-search") {
        if let Some(path) = args.get(1) {
            packet_search(path);
        }
        return;
    }
    if args.first().map(String::as_str) == Some("--family-scan") {
        if let Some(path) = args.get(1) {
            family_scan(path);
        }
        return;
    }

    for arg in args {
        let data = hex(&arg);
        if !data.is_empty() {
            dump("datagram", &data);
        }
    }
}
