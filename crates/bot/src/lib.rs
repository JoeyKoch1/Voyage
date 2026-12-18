//! Headless test client (roadmap Phase 7 groundwork): drives the handshake
//! against [`server::SessionManager`] and decodes whatever the server sends
//! back, without a game client or a socket.

use std::net::SocketAddr;

use server::{names, RpcCall, RpcParam, ServerNameLookup};
use ue_bits::{BitReader, BitWriter};
use ue_net::{
    read_control_message, write_control_message, Bunch, BunchHeader, ControlMessage, MovePacket,
    PacketHeader,
};
use ue_rep::{FName, NetGuid, PropertyBag, PropertyTagFormat};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BotStage {
    New,
    ChallengeSent,
    LoginSent,
    JoinSent,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BotEvent {
    Challenge { challenge: String },
    Welcome { map: String },
    ActorOpened { channel: u32, actor: NetGuid, class: NetGuid, properties: PropertyBag },
    ActorUpdate { channel: u32, properties: PropertyBag },
    ActorClosed { channel: u32 },
    Rpc { channel: u32, call: RpcCall },
    Ignored,
}

pub struct Bot {
    pub addr: SocketAddr,
    pub stage: BotStage,
    pub challenge: String,
    pub opened_channels: Vec<u32>,
    login_token: String,
}

impl Bot {
    pub fn new(addr: SocketAddr) -> Self {
        Self::with_token(addr, "lawinstokenlol")
    }

    pub fn with_token(addr: SocketAddr, login_token: &str) -> Self {
        Self {
            addr,
            stage: BotStage::New,
            challenge: String::new(),
            opened_channels: Vec::new(),
            login_token: login_token.to_string(),
        }
    }

    fn control(&self, message: &ControlMessage) -> Vec<u8> {
        let mut writer = BitWriter::new();
        write_control_message(&mut writer, message);
        writer.finish()
    }

    pub fn hello(&mut self) -> Vec<u8> {
        self.stage = BotStage::ChallengeSent;
        self.control(&ControlMessage::Hello {
            network_version: 1,
            engine_version: 28_30,
            remote_id: "Joester".into(),
            features: 0,
        })
    }

    pub fn login(&mut self) -> Vec<u8> {
        self.stage = BotStage::LoginSent;
        self.control(&ControlMessage::Login {
            token: self.login_token.clone(),
            payload: String::new(),
            account: ue_net::UniqueNetIdRepl { id_type: FName { index: 1, number: 0 }, contents: "Joester".into() },
            platform: "WIN".into(),
        })
    }

    pub fn netspeed(&mut self) -> Vec<u8> {
        self.control(&ControlMessage::Netspeed { speed: 1_000_000 })
    }

    pub fn join(&mut self) -> Vec<u8> {
        self.stage = BotStage::JoinSent;
        self.control(&ControlMessage::Join)
    }

    /// Decodes one datagram from the server.
    pub fn receive(&mut self, data: &[u8]) -> BotEvent {
        // Control replies are bare messages; anything else is a bunch packet.
        if let Ok(mut control_reader) = BitReader::from_packet(data) {
            if let Ok(message) = read_control_message(&mut control_reader) {
                match message {
                    ControlMessage::Challenge { challenge } if self.stage == BotStage::ChallengeSent => {
                        self.challenge = challenge.clone();
                        return BotEvent::Challenge { challenge };
                    }
                    ControlMessage::Welcome { map, .. } if self.stage == BotStage::LoginSent => {
                        return BotEvent::Welcome { map };
                    }
                    _ => {}
                }
            }
        }

        // Actor bunch: packet header + bunch.
        let Ok(mut reader) = BitReader::from_packet(data) else {
            return BotEvent::Ignored;
        };
        let _header = match PacketHeader::read_from_server(&mut reader) {
            Ok(header) => header,
            Err(_) => return BotEvent::Ignored,
        };
        let Ok(bunch) = Bunch::read(&mut reader) else {
            return BotEvent::Ignored;
        };

        if bunch.header.close {
            return BotEvent::ActorClosed { channel: bunch.header.channel };
        }

        let Ok(mut payload) = BitReader::from_bits(&bunch.payload, bunch.payload_bits) else {
            return BotEvent::Ignored;
        };

        if bunch.header.open {
            // The control channel opens with an empty payload.
            let Ok(actor) = payload.read_net_guid() else {
                return BotEvent::Ignored;
            };
            let class = payload.read_net_guid().unwrap();
            let _x = payload.read_u32().unwrap();
            let _y = payload.read_u32().unwrap();
            let _z = payload.read_u32().unwrap();
            let properties =
                PropertyBag::read_with(&mut payload, PropertyTagFormat::default(), &ServerNameLookup)
                    .unwrap();
            self.opened_channels.push(bunch.header.channel);
            BotEvent::ActorOpened { channel: bunch.header.channel, actor, class, properties }
        } else if bunch.header.channel == 0 {
            // Control-channel messages travel in bunches.
            if let Ok(message) = ControlMessage::read(&mut payload) {
                match message {
                    ControlMessage::Challenge { challenge } if self.stage == BotStage::ChallengeSent => {
                        self.challenge = challenge.clone();
                        return BotEvent::Challenge { challenge };
                    }
                    ControlMessage::Welcome { map, .. } if self.stage == BotStage::LoginSent => {
                        return BotEvent::Welcome { map };
                    }
                    _ => {}
                }
            }
            BotEvent::Ignored
        } else {
            // Could be an RPC or a property update: both start with an FName.
            let mut rpc_reader = BitReader::from_bits(&bunch.payload, bunch.payload_bits).unwrap();
            if let Ok(call) = RpcCall::read(&mut rpc_reader) {
                if call.function.index == names::CLIENT_RESTART
                    || call.function.index == names::CLIENT_MOVE_RESPONSE
                {
                    return BotEvent::Rpc { channel: bunch.header.channel, call };
                }
            }

            let mut payload = BitReader::from_bits(&bunch.payload, bunch.payload_bits).unwrap();
            let properties =
                PropertyBag::read_with(&mut payload, PropertyTagFormat::default(), &ServerNameLookup)
                    .unwrap_or_default();
            BotEvent::ActorUpdate { channel: bunch.header.channel, properties }
        }
    }

    /// Client -> server: sends an RPC in a reliable bunch.
    fn rpc_datagram(&self, channel: u32, call: RpcCall) -> Vec<u8> {
        let mut payload = BitWriter::new();
        call.write(&mut payload);
        let (bytes, bits) = payload.into_bits();

        let mut writer = BitWriter::new();
        PacketHeader { sequence: 100, acked_sequence: 0, history: vec![0], packet_info: None }
            .write(&mut writer);
        Bunch {
            header: BunchHeader {
                control: false,
                open: false,
                close: false,
                reliable: true,
                channel,
                has_package_map_exports: false,
                has_must_be_mapped_guids: false,
                ..Default::default()
            },
            payload: bytes,
            payload_bits: bits,
        }
        .write(&mut writer);
        writer.finish()
    }

    /// Client -> server: acknowledges possession of the pawn.
    pub fn ack_possession(&mut self, channel: u32, pawn: NetGuid) -> Vec<u8> {
        self.rpc_datagram(
            channel,
            RpcCall {
                function: FName { index: names::SERVER_ACK_POSSESSION, number: 0 },
                params: vec![RpcParam::Object(pawn)],
            },
        )
    }

    /// Client -> server: sends a movement sample.
    pub fn move_to(&mut self, channel: u32, position: [f32; 3], yaw: u16) -> Vec<u8> {
        self.rpc_datagram(
            channel,
            RpcCall {
                function: FName { index: names::SERVER_MOVE, number: 0 },
                params: vec![RpcParam::Move(MovePacket { position, yaw })],
            },
        )
    }

    /// Client -> server: adds an item to the possessed pawn's inventory.
    pub fn give_item(&mut self, channel: u32, template: &str, count: u32) -> Vec<u8> {
        self.rpc_datagram(
            channel,
            RpcCall {
                function: FName { index: names::SERVER_GIVE_ITEM, number: 0 },
                params: vec![RpcParam::String(template.to_string()), RpcParam::Int(count)],
            },
        )
    }

    /// Client -> server: spawns a build actor at a position.
    pub fn build_actor(&mut self, channel: u32, position: [f32; 3]) -> Vec<u8> {
        self.rpc_datagram(
            channel,
            RpcCall {
                function: FName { index: names::SERVER_BUILD_ACTOR, number: 0 },
                params: vec![
                    RpcParam::Object(NetGuid(1)),
                    RpcParam::Move(MovePacket { position, yaw: 0 }),
                ],
            },
        )
    }

    /// Client -> server: damages an actor channel.
    pub fn damage_actor(&mut self, channel: u32, target: u32, damage: u32) -> Vec<u8> {
        self.rpc_datagram(
            channel,
            RpcCall {
                function: FName { index: names::SERVER_DAMAGE_ACTOR, number: 0 },
                params: vec![RpcParam::Int(target), RpcParam::Int(damage)],
            },
        )
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use server::{int_tag, ActorRole, ServerConfig, SessionManager};
    use ue_rep::{FName, PropertyValue};

    #[test]
    fn bot_login_datagram_parses() {
        let mut bot = Bot::new("127.0.0.1:7777".parse().unwrap());
        let data = bot.login();
        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(
            read_control_message(&mut reader).unwrap(),
            ControlMessage::Login {
                token: "lawinstokenlol".into(),
                payload: String::new(),
                account: ue_net::UniqueNetIdRepl { id_type: FName { index: 1, number: 0 }, contents: "Joester".into() },
                platform: "WIN".into()
            }
        );
    }

    #[test]
    fn bot_completes_handshake_and_opens_actors() {
        let config = ServerConfig::default();
        let mut manager = SessionManager::new(config.clone());
        let mut bot = Bot::new("127.0.0.1:7777".parse().unwrap());

        let reply = manager.handle_datagram(bot.addr, &bot.hello()).unwrap();
        let mut event = bot.receive(&reply);
        while event == BotEvent::Ignored {
            let mut writer = BitWriter::new();
            assert!(manager.poll_transmit(bot.addr, &mut writer));
            event = bot.receive(&writer.finish());
        }
        match event {
            BotEvent::Challenge { challenge } => {
                assert_eq!(challenge, config.challenge);
            }
            other => panic!("expected challenge, got {other:?}"),
        }

        let login_data = bot.login();
        let reply = manager.handle_datagram(bot.addr, &login_data).unwrap();
        match bot.receive(&reply) {
            BotEvent::Welcome { map } => assert_eq!(map, config.map),
            other => panic!("expected welcome, got {other:?}"),
        }

        let first = {
            manager.handle_datagram(bot.addr, &bot.netspeed());
            manager.handle_datagram(bot.addr, &bot.join()).unwrap()
        };
        let mut events = vec![bot.receive(&first)];
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(bot.addr, &mut writer) {
                break;
            }
            events.push(bot.receive(&writer.finish()));
        }

        assert_eq!(bot.opened_channels, [1, 2, 3, 4]);
        let pawn = events.iter().find_map(|event| match event {
            BotEvent::ActorOpened { channel: 4, properties, .. } => Some(properties),
            _ => None,
        });
        let pawn = pawn.expect("pawn open bunch");
        assert_eq!(
            pawn.get(FName { index: names::MAX_HEALTH, number: 0 }),
            Some(&PropertyValue::Int(100))
        );

        // Possession round trip: ClientRestart with the pawn, then the ack.
        let restart = events
            .iter()
            .find_map(|event| match event {
                BotEvent::Rpc { channel, call } if *channel == server::CONTROLLER_CHANNEL => Some(call.clone()),
                _ => None,
            })
            .expect("client restart rpc");
        assert_eq!(restart.function.index, names::CLIENT_RESTART);
        assert_eq!(restart.params, vec![RpcParam::Object(NetGuid(7))]);

        let ack = bot.ack_possession(server::CONTROLLER_CHANNEL, NetGuid(7));
        manager.handle_datagram(bot.addr, &ack);
        assert!(manager.session(bot.addr).unwrap().possession().unwrap().acknowledged);
        assert_eq!(manager.session(bot.addr).unwrap().state(), server::ConnectionState::InMap);

        // Movement round trip: ServerMove -> ClientMoveResponse.
        let reply = manager
            .handle_datagram(bot.addr, &bot.move_to(server::PAWN_CHANNEL, [12.0, -4.0, 7.5], 1000))
            .unwrap();
        match bot.receive(&reply) {
            BotEvent::Rpc { channel, call } => {
                assert_eq!(channel, server::PAWN_CHANNEL);
                assert_eq!(call.function.index, names::CLIENT_MOVE_RESPONSE);
                assert_eq!(
                    call.params,
                    vec![RpcParam::Move(MovePacket { position: [12.0, -4.0, 7.5], yaw: 1000 })]
                );
            }
            other => panic!("expected move response, got {other:?}"),
        }
        assert_eq!(
            manager.world().position_by_channel(server::PAWN_CHANNEL),
            Some([12.0, -4.0, 7.5])
        );

        // Match loop: bus -> in progress -> ended, streamed as update bunches,
        // with storm damage draining the pawn's health.
        let mut phases: Vec<u32> = Vec::new();
        let mut lowest_health = u32::MAX;
        for _ in 0..(30 * 140) {
            manager.tick();
            loop {
                let mut writer = BitWriter::new();
                if !manager.poll_transmit(bot.addr, &mut writer) {
                    break;
                }
                match bot.receive(&writer.finish()) {
                    BotEvent::ActorUpdate { channel: 1, properties } => {
                        if let Some(PropertyValue::Int(phase)) =
                            properties.get(FName { index: names::GAME_PHASE, number: 0 })
                        {
                            if phases.last() != Some(phase) {
                                phases.push(*phase);
                            }
                        }
                    }
                    BotEvent::ActorUpdate { channel: 4, properties } => {
                        if let Some(PropertyValue::Int(health)) =
                            properties.get(FName { index: names::HEALTH, number: 0 })
                        {
                            lowest_health = lowest_health.min(*health);
                        }
                    }
                    _ => {}
                }
            }
        }

        assert_eq!(phases, [0, 1, 2, 3]); // Warmup, Bus, InProgress, Ended
        assert_eq!(lowest_health, 0);
        assert_eq!(manager.world().match_state().phase, server::MatchPhase::Ended);

        // Flush the update bunches queued by spawning.
        manager.tick();
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(bot.addr, &mut writer) {
                break;
            }
            bot.receive(&writer.finish());
        }

        // A dirty property comes back as an update bunch (other actors may be
        // dirty in the same tick, so scan until the pawn's update arrives).
        manager.set_property(ActorRole::Pawn, int_tag(names::MAX_HEALTH), PropertyValue::Int(7));
        manager.tick();
        let mut found = false;
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(bot.addr, &mut writer) {
                break;
            }
            if let BotEvent::ActorUpdate { channel, properties } = bot.receive(&writer.finish()) {
                if channel == server::PAWN_CHANNEL {
                    assert_eq!(
                        properties.get(FName { index: names::MAX_HEALTH, number: 0 }),
                        Some(&PropertyValue::Int(7))
                    );
                    found = true;
                }
            }
        }
        assert!(found, "no pawn update received");
    }

    fn join(manager: &mut SessionManager, bot: &mut Bot) {
        let reply = manager.handle_datagram(bot.addr, &bot.hello()).unwrap();
        bot.receive(&reply);
        let reply = manager.handle_datagram(bot.addr, &bot.login()).unwrap();
        bot.receive(&reply);
        manager.handle_datagram(bot.addr, &bot.netspeed());
        manager.handle_datagram(bot.addr, &bot.join());
    }

    fn decode_vector(bytes: &[u8]) -> [f32; 3] {
        let mut out = [0.0f32; 3];
        for i in 0..3 {
            out[i] = f32::from_bits(u32::from_le_bytes([
                bytes[i * 4],
                bytes[i * 4 + 1],
                bytes[i * 4 + 2],
                bytes[i * 4 + 3],
            ]));
        }
        out
    }

    #[test]
    fn second_player_movement_replicates_to_the_first() {
        let config = ServerConfig::default();
        let mut manager = SessionManager::new(config.clone());
        let mut first = Bot::new("127.0.0.1:32001".parse().unwrap());
        let mut second = Bot::new("127.0.0.1:32002".parse().unwrap());
        join(&mut manager, &mut first);
        join(&mut manager, &mut second);

        // Drain both queues.
        for bot in [&mut first, &mut second] {
            loop {
                let mut writer = BitWriter::new();
                if !manager.poll_transmit(bot.addr, &mut writer) {
                    break;
                }
                bot.receive(&writer.finish());
            }
        }

        // The second player moves its pawn (channel 4).
        let moved = [2000.0, 10.0, -5.0];
        manager.handle_datagram(second.addr, &second.move_to(4, moved, 0));
        manager.tick();

        // The first bot receives the update for channel 4 with the new location.
        let mut replicated = None;
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(first.addr, &mut writer) {
                break;
            }
            if let BotEvent::ActorUpdate { channel: 4, properties } = first.receive(&writer.finish()) {
                if let Some(PropertyValue::Raw(bytes)) =
                    properties.get(FName { index: names::LOCATION, number: 0 })
                {
                    replicated = Some(decode_vector(bytes));
                }
            }
        }
        assert_eq!(replicated, Some(moved));

        // Play the match out to the end with both players connected.
        let mut ticks = 0;
        while manager.world().match_state().phase != server::MatchPhase::Ended && ticks < 30 * 200 {
            manager.tick();
            let _ = manager.drain();
            ticks += 1;
        }
        assert_eq!(manager.world().match_state().phase, server::MatchPhase::Ended);
    }

    #[test]
    fn second_player_opens_its_pawn_on_the_first_bot() {
        let config = ServerConfig::default();
        let mut manager = SessionManager::new(config.clone());

        let mut first = Bot::new("127.0.0.1:31001".parse().unwrap());
        let mut second = Bot::new("127.0.0.1:31002".parse().unwrap());

        join(&mut manager, &mut first);
        join(&mut manager, &mut second);

        // The first bot's stream now contains the second player's pawn open.
        let mut open_channels = Vec::new();
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(first.addr, &mut writer) {
                break;
            }
            if let BotEvent::ActorOpened { channel, .. } = first.receive(&writer.finish()) {
                open_channels.push(channel);
            }
        }

        assert!(
            open_channels.contains(&4),
            "expected the second player's pawn on channel 4, got {open_channels:?}"
        );
    }

    #[test]
    fn scale_many_connections_within_tick_budget() {
        let config = ServerConfig::default();
        let mut manager = SessionManager::new(config.clone());

        let mut bots: Vec<Bot> = (0..100)
            .map(|i| Bot::new(format!("127.0.0.1:{}", 20000 + i).parse().unwrap()))
            .collect();

        for bot in bots.iter_mut() {
            let reply = manager.handle_datagram(bot.addr, &bot.hello()).unwrap();
            bot.receive(&reply);
            let reply = manager.handle_datagram(bot.addr, &bot.login()).unwrap();
            bot.receive(&reply);
            manager.handle_datagram(bot.addr, &bot.netspeed());
            manager.handle_datagram(bot.addr, &bot.join());
        }
        assert_eq!(manager.session_count(), 100);

        let ticks = 100;
        let started = std::time::Instant::now();
        for _ in 0..ticks {
            manager.tick();
            let _ = manager.drain();
        }
        let per_tick_ms = started.elapsed().as_secs_f64() * 1000.0 / ticks as f64;
        println!("{per_tick_ms:.3} ms per tick with {} sessions", manager.session_count());

        assert!(
            per_tick_ms < 33.0,
            "{per_tick_ms:.3} ms per tick exceeds the 33 ms budget"
        );
    }

    #[test]
    fn elimination_ends_the_match_with_a_winner() {
        let config = ServerConfig::default();
        let mut manager = SessionManager::new(config.clone());
        let mut first = Bot::new("127.0.0.1:33001".parse().unwrap());
        let mut second = Bot::new("127.0.0.1:33002".parse().unwrap());
        join(&mut manager, &mut first);
        join(&mut manager, &mut second);

        // Weaken the second player's pawn so the storm eliminates it first.
        assert!(manager
            .world_mut()
            .set_property_by_channel(5, int_tag(names::HEALTH), PropertyValue::Int(1)));

        let mut ticks = 0;
        while manager.world().match_state().phase != server::MatchPhase::Ended && ticks < 30 * 200 {
            manager.tick();
            let _ = manager.drain();
            ticks += 1;
        }

        let state = manager.world().match_state();
        assert_eq!(state.phase, server::MatchPhase::Ended);
        assert_eq!(state.winner, Some(server::PAWN_CHANNEL));
        assert!(manager.world().actor_by_channel(5).unwrap().eliminated);
    }

    #[test]
    fn runtime_state_is_replicated_to_the_bot() {
        let config = ServerConfig::default();
        let mut manager = SessionManager::new(config.clone());
        let mut bot = Bot::new("127.0.0.1:34001".parse().unwrap());
        join(&mut manager, &mut bot);

        // Drain everything queued by the join.
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(bot.addr, &mut writer) {
                break;
            }
            bot.receive(&writer.finish());
        }

        // Giving an item replicates the inventory summary.
        manager.handle_datagram(bot.addr, &bot.give_item(server::PAWN_CHANNEL, "WID_Shotgun", 2));
        manager.tick();

        let mut slots = None;
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(bot.addr, &mut writer) {
                break;
            }
            if let BotEvent::ActorUpdate { channel, properties } = bot.receive(&writer.finish()) {
                if channel == server::PAWN_CHANNEL {
                    if let Some(PropertyValue::Int(value)) =
                        properties.get(FName { index: names::INVENTORY_SLOTS, number: 0 })
                    {
                        slots = Some(*value);
                    }
                }
            }
        }
        assert_eq!(slots, Some(1));

        // Lethal damage closes the pawn's channel.
        manager.handle_datagram(
            bot.addr,
            &bot.damage_actor(server::PAWN_CHANNEL, server::PAWN_CHANNEL, 1000),
        );
        manager.tick();

        let mut closed = false;
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(bot.addr, &mut writer) {
                break;
            }
            if let BotEvent::ActorClosed { channel } = bot.receive(&writer.finish()) {
                if channel == server::PAWN_CHANNEL {
                    closed = true;
                }
            }
        }
        assert!(closed, "pawn channel was not closed after lethal damage");
    }

    #[test]
    fn build_actor_is_broadcast_and_damage_replicates() {
        let config = ServerConfig::default();
        let mut manager = SessionManager::new(config.clone());
        let mut first = Bot::new("127.0.0.1:35001".parse().unwrap());
        let mut second = Bot::new("127.0.0.1:35002".parse().unwrap());
        join(&mut manager, &mut first);
        join(&mut manager, &mut second);

        for bot in [&mut first, &mut second] {
            loop {
                let mut writer = BitWriter::new();
                if !manager.poll_transmit(bot.addr, &mut writer) {
                    break;
                }
                bot.receive(&writer.finish());
            }
        }

        // The first player builds an actor; both connections get its open.
        let first_addr = first.addr;
        let mut first_opened = false;
        if let Some(reply) = manager.handle_datagram(first.addr, &first.build_actor(server::PAWN_CHANNEL, [5.0, 6.0, 7.0])) {
            if let BotEvent::ActorOpened { channel: 6, .. } = first.receive(&reply) {
                first_opened = true;
            }
        }

        let building_channel = 6; // control 0, core 1-4, second player's pawn 5
        for bot in [&mut first, &mut second] {
            let mut opened = if bot.addr == first_addr { first_opened } else { false };
            loop {
                let mut writer = BitWriter::new();
                if !manager.poll_transmit(bot.addr, &mut writer) {
                    break;
                }
                if let BotEvent::ActorOpened { channel, .. } = bot.receive(&writer.finish()) {
                    if channel == building_channel {
                        opened = true;
                    }
                }
            }
            assert!(opened, "building open missing on {:?}", bot.addr);
        }

        // Damage to the building replicates as a health update to both.
        manager.handle_datagram(first.addr, &first.damage_actor(server::PAWN_CHANNEL, building_channel, 100));
        manager.tick();

        for bot in [&mut first, &mut second] {
            let mut health = None;
            loop {
                let mut writer = BitWriter::new();
                if !manager.poll_transmit(bot.addr, &mut writer) {
                    break;
                }
                if let BotEvent::ActorUpdate { channel, properties } = bot.receive(&writer.finish()) {
                    if channel == building_channel {
                        if let Some(PropertyValue::Int(value)) =
                            properties.get(FName { index: names::HEALTH, number: 0 })
                        {
                            health = Some(*value);
                        }
                    }
                }
            }
            assert_eq!(health, Some(400), "building health missing on {:?}", bot.addr);
        }
    }
}
