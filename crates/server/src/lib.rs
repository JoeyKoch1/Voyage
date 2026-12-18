//! Connection handshake state machine for the Reaper gameserver.
//!
//! Sans-IO: feed decoded handshake messages in, pull outbound messages out.
//! The socket layer lives in the binary; this crate only owns state.
//!
//! State flow:
//!
//! ```text
//! Stateless --Hello--> ChallengeSent --Login--> LoginReceived --(Welcome queued)--> WelcomeSent --Join--> Joined
//! ```
//!
//! Any message that does not fit the current state is rejected without
//! changing state.

use std::collections::VecDeque;
use std::net::SocketAddr;

use ue_bits::{BitError, BitReader, BitWriter};
use ue_net::{AckHistory, Bunch, BunchHeader, ControlMessage, MovePacket, PacketHeader, SequenceNumber};
use ue_rep::{FName, NetExport, NetGuid, NetGuidCache, PropertyBag, PropertyTag, PropertyTagFormat, PropertyValue};

/// FName table for replicated properties: real 28.30 indexes where the name
/// exists, placeholders otherwise.
mod names_generated;

pub mod names {
    pub use super::names_generated::*;
}

/// Resolves the server's FName indexes while decoding property blocks.
pub struct ServerNameLookup;

impl ue_rep::NameLookup for ServerNameLookup {
    fn resolve(&self, index: u32) -> Option<&str> {
        match index {
            names::INT_PROPERTY => Some("IntProperty"),
            names::BOOL_PROPERTY => Some("BoolProperty"),
            names::FLOAT_PROPERTY => Some("FloatProperty"),
            names::NAME_PROPERTY => Some("NameProperty"),
            names::STR_PROPERTY => Some("StrProperty"),
            names::OBJECT_PROPERTY => Some("ObjectProperty"),
            names::STRUCT_PROPERTY => Some("StructProperty"),
            names::BYTE_PROPERTY => Some("ByteProperty"),
            names::ENUM_PROPERTY => Some("EnumProperty"),
            names::ARRAY_PROPERTY => Some("ArrayProperty"),
            names::SET_PROPERTY => Some("SetProperty"),
            names::MAP_PROPERTY => Some("MapProperty"),
            _ => None,
        }
    }
}

pub fn int_tag(name: u32) -> PropertyTag {
    PropertyTag {
        name: FName { index: name, number: 0 },
        type_name: FName { index: names::INT_PROPERTY, number: 0 },
        size: 4,
        ..Default::default()
    }
}

fn string_tag(name: u32) -> PropertyTag {
    PropertyTag {
        name: FName { index: name, number: 0 },
        type_name: FName { index: names::STR_PROPERTY, number: 0 },
        ..Default::default()
    }
}

fn float_tag(name: u32) -> PropertyTag {
    PropertyTag {
        name: FName { index: name, number: 0 },
        type_name: FName { index: names::FLOAT_PROPERTY, number: 0 },
        size: 4,
        ..Default::default()
    }
}

fn vector_tag(name: u32) -> PropertyTag {
    PropertyTag {
        name: FName { index: name, number: 0 },
        type_name: FName { index: names::STRUCT_PROPERTY, number: 0 },
        size: 12,
        struct_name: Some(FName { index: names::VECTOR, number: 0 }),
        ..Default::default()
    }
}

fn vector_bytes(position: [f32; 3]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(12);
    for value in position {
        bytes.extend_from_slice(&value.to_bits().to_le_bytes());
    }
    bytes
}

/// Inserts or replaces a property on an actor and marks it dirty.
fn upsert(actor: &mut Actor, tag: PropertyTag, value: PropertyValue) {
    let name = tag.name;
    if let Some(index) = actor
        .properties
        .entries()
        .iter()
        .position(|(existing, _)| existing.name == name)
    {
        let (_, existing) = &mut actor.properties.entries_mut()[index];
        *existing = value;
    } else {
        actor.properties.push(tag, value);
    }
    actor.dirty = true;
}

/// Rate limits applied to `NMT_Netspeed` (`MIN_CLIENT_RATE` / `MaxClientRate`).
pub const MIN_CLIENT_RATE: u32 = 1800;
pub const MAX_CLIENT_RATE: u32 = 15000;

/// Channel used by the PlayerController actor in our world.
pub const CONTROLLER_CHANNEL: u32 = 2;

mod match_state;
mod interest;

pub use match_state::{MatchPhase, MatchState};
pub use interest::{distance, estimate_update_bytes, InterestManager, SpatialGrid};

/// Channel used by the Pawn actor in our world.
pub const PAWN_CHANNEL: u32 = 4;

/// The actors a client needs before it leaves the loading screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorRole {
    GameState,
    PlayerController,
    PlayerState,
    Pawn,
    Building,
    Beacon,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Actor {
    pub role: ActorRole,
    pub channel: u32,
    pub instance_path: String,
    pub class_path: String,
    pub dirty: bool,
    pub eliminated: bool,
    pub damage_accumulator: f32,
    pub position: [f32; 3],
    pub inventory: Inventory,
    pub properties: PropertyBag,
}

impl Actor {
    fn new(role: ActorRole, channel: u32, instance_path: &str, class_path: &str) -> Self {
        Self {
            role,
            channel,
            instance_path: instance_path.to_string(),
            class_path: class_path.to_string(),
            dirty: false,
            eliminated: false,
            damage_accumulator: 0.0,
            position: [0.0; 3],
            inventory: Inventory::default(),
            properties: PropertyBag::default(),
        }
    }
}

/// Minimal world: actor list with stable channel indexes.
#[derive(Debug, Default)]
pub struct World {
    actors: Vec<Actor>,
    match_state: MatchState,
    closed: Vec<u32>,
    opened: Vec<u32>,
}

impl World {
    pub fn match_state(&self) -> &MatchState {
        &self.match_state
    }

    /// Advances the match simulation: phase clock, storm shrinkage and storm
    /// damage, replicating every changed value.
    pub fn tick(&mut self, dt: f32) {
        // Storm damage applies to every living pawn.
        let damage = self.match_state.storm_damage(dt);
        let mut closed_now = Vec::new();
        if damage > 0.0 {
            for actor in self
                .actors
                .iter_mut()
                .filter(|actor| actor.role == ActorRole::Pawn && !actor.eliminated)
            {
                actor.damage_accumulator += damage;
                if actor.damage_accumulator < 1.0 {
                    continue;
                }

                let dealt = actor.damage_accumulator.floor();
                actor.damage_accumulator -= dealt;
                let health = actor
                    .properties
                    .get(FName { index: names::HEALTH, number: 0 })
                    .and_then(|value| match value {
                        PropertyValue::Int(value) => Some(*value),
                        _ => None,
                    })
                    .unwrap_or(0);

                let next = health.saturating_sub(dealt as u32);
                upsert(actor, int_tag(names::HEALTH), PropertyValue::Int(next));
                if next == 0 {
                    actor.eliminated = true;
                    closed_now.push(actor.channel);
                }
            }
        }

        self.closed.extend(closed_now);

        // Keep the match state in sync with the pawns.
        let total = self.actors.iter().filter(|actor| actor.role == ActorRole::Pawn).count().max(1) as u32;
        let alive = self
            .actors
            .iter()
            .filter(|actor| actor.role == ActorRole::Pawn && !actor.eliminated)
            .count() as u32;
        self.match_state.total_players = total;
        self.match_state.alive_players = alive;

        let phase_changed = self.match_state.tick(dt);
        if phase_changed {
            self.set_property(
                ActorRole::GameState,
                int_tag(names::GAME_PHASE),
                PropertyValue::Int(self.match_state.phase.as_int()),
            );

            if self.match_state.phase == MatchPhase::Ended {
                let winner = self
                    .actors
                    .iter()
                    .find(|actor| actor.role == ActorRole::Pawn && !actor.eliminated)
                    .map(|actor| actor.channel);
                self.match_state.winner = winner;

                let label = winner
                    .and_then(|channel| self.actor_by_channel(channel))
                    .map(|actor| actor.instance_path.clone())
                    .unwrap_or_else(|| "none".to_string());
                self.set_property(
                    ActorRole::GameState,
                    string_tag(names::WINNER),
                    PropertyValue::String(label),
                );
            }
        }

        self.set_property(
            ActorRole::GameState,
            float_tag(names::ELAPSED_TIME),
            PropertyValue::Float(self.match_state.elapsed_seconds),
        );

        if self.match_state.phase == MatchPhase::InProgress {
            self.set_property(
                ActorRole::GameState,
                float_tag(names::STORM_RADIUS),
                PropertyValue::Float(self.match_state.storm_radius),
            );
        }

        // Replicate the match state string (WaitingToStart/InProgress/...).
        let match_state = match self.match_state.phase {
            MatchPhase::Warmup | MatchPhase::Bus => "WaitingToStart",
            MatchPhase::InProgress => "InProgress",
            MatchPhase::Ended => "WaitingPostMatch",
        };
        self.set_property(
            ActorRole::GameState,
            string_tag(names::MATCH_STATE),
            PropertyValue::String(match_state.to_string()),
        );
    }
    /// Spawns the four core actors once. Paths are placeholders until the
    /// content dump names are wired in.
    pub fn spawn_core(&mut self) -> Vec<Actor> {
        if self.actors.is_empty() {
            let defs = [
                (ActorRole::GameState, "/Game/Athena/GameState.GameState_C", "/Script/FortniteGame.FortGameStateAthena"),
                (ActorRole::PlayerController, "/Game/Athena/PlayerController.PlayerController_C", "/Script/FortniteGame.FortPlayerControllerAthena"),
                (ActorRole::PlayerState, "/Game/Athena/PlayerState.PlayerState_C", "/Script/FortniteGame.FortPlayerStateAthena"),
                (ActorRole::Pawn, "/Game/Athena/PlayerPawn.PlayerPawn_C", "/Script/FortniteGame.FortPlayerPawnAthena"),
            ];
            for (channel, (role, instance, class)) in defs.into_iter().enumerate() {
                // Channel 0 is the control channel; actors start at 1.
                self.actors.push(Actor::new(role, channel as u32 + 1, instance, class));
            }

            // Initial replicated state comes from the generated 28.30 types.
            self.set_bag(ActorRole::GameState, game_types::AFortGameStateAthena::default().to_property_bag());
            self.set_bag(ActorRole::PlayerController, game_types::AFortPlayerControllerAthena::default().to_property_bag());
            self.set_bag(ActorRole::PlayerState, game_types::AFortPlayerStateAthena::default().to_property_bag());
            self.set_bag(ActorRole::Pawn, game_types::AFortPawn::default().to_property_bag());

            // Demo overrides on top of the generated defaults.
            self.set_property(ActorRole::GameState, int_tag(names::GAME_PHASE), PropertyValue::Int(0));
            self.set_property(ActorRole::PlayerState, string_tag(names::PLAYER_NAME), PropertyValue::String("Joester".into()));
            self.set_property(ActorRole::PlayerState, int_tag(names::TEAM_INDEX), PropertyValue::Int(0));
            self.set_property(ActorRole::Pawn, int_tag(names::HEALTH), PropertyValue::Int(100));
            self.set_property(ActorRole::Pawn, int_tag(names::MAX_HEALTH), PropertyValue::Int(100));
            self.set_property(ActorRole::GameState, float_tag(names::ELAPSED_TIME), PropertyValue::Float(0.0));
        }
        self.actors.clone()
    }

    pub fn actors(&self) -> &[Actor] {
        &self.actors
    }

    /// Replaces an actor's property bag (e.g. from a generated game type).
    pub fn set_bag(&mut self, role: ActorRole, bag: PropertyBag) {
        if let Some(actor) = self.actors.iter_mut().find(|actor| actor.role == role) {
            actor.properties = bag;
        }
    }

    pub fn actor(&self, role: ActorRole) -> Option<&Actor> {
        self.actors.iter().find(|actor| actor.role == role)
    }

    pub fn position(&self, role: ActorRole) -> Option<[f32; 3]> {
        self.actor(role).map(|actor| actor.position)
    }

    /// Moves an actor and marks it dirty. Returns false when it does not exist.
    pub fn set_position(&mut self, role: ActorRole, position: [f32; 3]) -> bool {
        if let Some(actor) = self.actors.iter_mut().find(|actor| actor.role == role) {
            upsert(actor, vector_tag(names::LOCATION), PropertyValue::Raw(vector_bytes(position)));
            actor.position = position;
            return true;
        }
        false
    }

    pub fn actor_by_channel(&self, channel: u32) -> Option<&Actor> {
        self.actors.iter().find(|actor| actor.channel == channel)
    }

    pub fn position_by_channel(&self, channel: u32) -> Option<[f32; 3]> {
        self.actor_by_channel(channel).map(|actor| actor.position)
    }

    /// Moves the actor owning `channel` and marks it dirty.
    pub fn set_position_by_channel(&mut self, channel: u32, position: [f32; 3]) -> bool {
        if let Some(actor) = self.actors.iter_mut().find(|actor| actor.channel == channel) {
            upsert(actor, vector_tag(names::LOCATION), PropertyValue::Raw(vector_bytes(position)));
            actor.position = position;
            return true;
        }
        false
    }

    /// Spawns an extra player pawn. Player 2 gets channel 4, and so on.
    pub fn spawn_player_pawn(&mut self, player_index: u32) -> Actor {        let channel = PAWN_CHANNEL + player_index - 1;
        let instance = format!("/Game/Athena/PlayerPawn_{player_index}.PlayerPawn_{player_index}_C");
        let mut actor = Actor::new(ActorRole::Pawn, channel, &instance, "/Script/FortniteGame.FortPlayerPawnAthena");
        actor.position = [1000.0 * player_index as f32, 0.0, 0.0];
        upsert(&mut actor, int_tag(names::HEALTH), PropertyValue::Int(100));
        upsert(&mut actor, int_tag(names::MAX_HEALTH), PropertyValue::Int(100));
        self.actors.push(actor.clone());
        actor
    }

    /// Spawns a build actor at `position` (channel = next free index).
    pub fn spawn_build(&mut self, position: [f32; 3]) -> Actor {
        // Channels 1..=len are taken (0 is the control channel).
        let channel = self.actors.len() as u32 + 1;
        let instance = format!("/Game/Athena/Building/Building_{channel}.Building_{channel}_C");
        let mut actor = Actor::new(ActorRole::Building, channel, &instance, "/Script/FortniteGame.BuildingSMActor");
        actor.position = position;
        upsert(&mut actor, int_tag(names::HEALTH), PropertyValue::Int(500));
        upsert(&mut actor, vector_tag(names::LOCATION), PropertyValue::Raw(vector_bytes(position)));
        self.actors.push(actor.clone());
        self.opened.push(channel);
        actor
    }

    /// Channels opened since the last call (new actors to replicate).
    pub fn take_opened(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.opened)
    }

    /// Applies damage to an actor's Health property. Returns remaining health.
    pub fn apply_damage(&mut self, channel: u32, damage: u32) -> Option<u32> {
        let actor = self.actors.iter_mut().find(|actor| actor.channel == channel)?;
        let health = actor
            .properties
            .get(FName { index: names::HEALTH, number: 0 })
            .and_then(|value| match value {
                PropertyValue::Int(value) => Some(*value),
                _ => None,
            })
            .unwrap_or(0);
        let remaining = health.saturating_sub(damage);
        upsert(actor, int_tag(names::HEALTH), PropertyValue::Int(remaining));
        if remaining == 0 && actor.role == ActorRole::Pawn {
            actor.eliminated = true;
            self.closed.push(channel);
        }
        Some(remaining)
    }

    /// Channels closed since the last call (eliminated actors).
    pub fn take_closed(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.closed)
    }

    /// Adds an item to the inventory of the actor owning `channel`.
    /// Returns the number of stacks.
    pub fn add_inventory(&mut self, channel: u32, template: &str, count: u32) -> Option<usize> {
        let actor = self.actors.iter_mut().find(|actor| actor.channel == channel)?;
        let slots = actor.inventory.add(template, count);
        upsert(actor, int_tag(names::INVENTORY_SLOTS), PropertyValue::Int(slots as u32));
        upsert(actor, string_tag(names::INVENTORY_LAST), PropertyValue::String(template.to_string()));
        Some(slots)
    }

    /// Removes items from a slot of the actor owning `channel`.
    /// Returns the remaining stack size.
    pub fn remove_inventory(&mut self, channel: u32, slot: usize, count: u32) -> Option<u32> {
        let actor = self.actors.iter_mut().find(|actor| actor.channel == channel)?;
        let remaining = actor.inventory.remove(slot, count)?;
        let slots = actor.inventory.len();
        upsert(actor, int_tag(names::INVENTORY_SLOTS), PropertyValue::Int(slots as u32));
        upsert(actor, string_tag(names::INVENTORY_LAST), PropertyValue::String(format!("drop:{slot}")));
        Some(remaining)
    }

    /// Updates a property on the actor owning `channel`.
    pub fn set_property_by_channel(&mut self, channel: u32, tag: PropertyTag, value: PropertyValue) -> bool {
        if let Some(actor) = self.actors.iter_mut().find(|actor| actor.channel == channel) {
            upsert(actor, tag, value);
            return true;
        }
        false
    }

    /// Updates a property and marks the actor dirty. Returns true if the actor
    /// exists.
    pub fn set_property(&mut self, role: ActorRole, tag: PropertyTag, value: PropertyValue) -> bool {
        if let Some(actor) = self.actors.iter_mut().find(|actor| actor.role == role) {
            upsert(actor, tag, value);
            return true;
        }
        false
    }

    /// Returns the actors changed since the last call and clears their flags.
    pub fn take_dirty(&mut self) -> Vec<Actor> {
        let mut dirty = Vec::new();
        for actor in self.actors.iter_mut() {
            if actor.dirty {
                actor.dirty = false;
                dirty.push(actor.clone());
            }
        }
        dirty
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Stateless,
    ChallengeSent,
    LoginReceived,
    WelcomeSent,
    NetspeedReceived,
    Joined,
    InMap,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerInfo {
    pub account_id: String,
    pub token: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    /// Challenge string sent in NMT_Challenge.
    pub challenge: String,
    /// Map the client loads after Welcome.
    pub map: String,
    /// Token accepted at login (issued by the backend session flow).
    pub login_token: String,
    /// Run the UE stateless-connect handshake before control messages.
    pub stateless_enabled: bool,
    /// Act as a content beacon: control messages drive the beacon flow.
    pub beacon_mode: bool,
    /// Content beacon reports ready for clients to join (engine default is off).
    pub beacon_ready_for_clients: bool,
    /// Bits before the packet header: the stateless handler's magic header
    /// plus its handshake bit (source-confirmed for connected packets).
    pub packet_prefix_bits: usize,
    /// Version gates for the stateless-connect packet layout.
    pub handshake_layout: ue_net::HandshakeLayout,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            challenge: "1234ABCD".to_string(),
            map: "/Game/Athena/Maps/Athena_Main.Athena_Main".to_string(),
            login_token: "lawinstokenlol".to_string(),
            stateless_enabled: false,
            beacon_mode: false,
            beacon_ready_for_clients: true,
            packet_prefix_bits: 0,
            // Empirically detected from the real client's packets: handshake
            // bit at offset 9 (4-bit prefix + session/client id), then the
            // version fields (see the layout search in captures/README.md).
            handshake_layout: ue_net::HandshakeLayout {
                magic_header_bits: 4,
                session_client_id: true,
                randomized: true,
                net_cl_version: true,
            },
        }
    }
}

/// State of the UE stateless-connect handshake for one connection.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatelessState {
    pub started: bool,
    pub secret_bytes: Vec<u8>,
    pub restart_requests: u32,
    pub passed: bool,
    pub secret: u8,
    pub timestamp: f64,
    pub cookie: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RejectReason {
    UnexpectedMessage,
    BadCookie,
    BadToken,
    Malformed,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConnectionEvent {
    ChallengeQueued,
    LoginAccepted(PlayerInfo),
    WelcomeQueued,
    NetspeedReceived { speed: i32 },
    Joined,
    PossessionAcknowledged { pawn: NetGuid },
    Moved { position: [f32; 3] },
    Interacted { target: NetGuid },
    AbilityActivated { ability_id: u32 },
    BuildSpawned { channel: u32, position: [f32; 3] },
    ItemDropped { item: NetGuid, count: u32 },
    DamageApplied { channel: u32, remaining: u32 },
    InventoryUpdated { channel: u32, slots: u32 },
    ItemRemoved { channel: u32, remaining: u32 },
    Rejected(RejectReason),
}

/// One stack in a player's inventory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryItem {
    pub template: String,
    pub count: u32,
}

/// A player's inventory: a list of stacks.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Inventory {
    items: Vec<InventoryItem>,
}

impl Inventory {
    /// Adds `count` of `template` (merging into an existing stack).
    /// Returns the number of stacks.
    pub fn add(&mut self, template: &str, count: u32) -> usize {
        if let Some(item) = self.items.iter_mut().find(|item| item.template == template) {
            item.count += count;
        } else {
            self.items.push(InventoryItem { template: template.to_string(), count });
        }
        self.items.len()
    }

    /// Removes `count` from `slot`. Returns the remaining stack size, or None
    /// when the slot does not exist.
    pub fn remove(&mut self, slot: usize, count: u32) -> Option<u32> {
        let item = self.items.get_mut(slot)?;
        let remaining = item.count.saturating_sub(count);
        if remaining == 0 {
            self.items.remove(slot);
        } else {
            item.count = remaining;
        }
        Some(remaining)
    }

    pub fn items(&self) -> &[InventoryItem] {
        &self.items
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// What one queued bunch does on its channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BunchKind {
    Open,
    Update,
    Close,
}

pub struct Connection {
    config: ServerConfig,
    state: ConnectionState,
    control_channel_open: bool,
    pending_bunches: VecDeque<(u32, BunchKind, Vec<u8>, usize)>,
    player: Option<PlayerInfo>,
    possession: Option<Possession>,
    guid_cache: NetGuidCache,
    next_guid: u32,
    next_packet_id: u32,
    exported: std::collections::HashMap<String, NetGuid>,
    interest: InterestManager,
    /// Sequence state of the packets received from this client.
    received: AckHistory,
    /// Client transfer rate after `NMT_Netspeed` (clamped).
    net_speed: u32,
    /// Next outgoing reliable sequence per channel.
    out_reliable: std::collections::HashMap<u32, u32>,
    stateless: StatelessState,
    stateless_counter: u32,
}

impl Connection {
    pub fn new(config: ServerConfig) -> Self {
        Self {
            config,
            state: ConnectionState::Stateless,
            control_channel_open: false,
            pending_bunches: VecDeque::new(),
            player: None,
            possession: None,
            guid_cache: NetGuidCache::default(),
            next_guid: 1,
            next_packet_id: 1,
            exported: std::collections::HashMap::new(),
            interest: InterestManager::default(),
            received: AckHistory::default(),
            net_speed: 0,
            out_reliable: std::collections::HashMap::new(),
            stateless: StatelessState::default(),
            stateless_counter: 0,
        }
    }

    /// Builds a challenge for a client that just restarted its handshake:
    /// sets a fresh secret, timestamp and cookie, and echoes the client's
    /// handshake versions and network version (decoded from its packets).
    pub fn build_restart_challenge(&mut self, from: SocketAddr) -> ue_net::StatelessPacket {
        use ue_net::{HandshakePacketType, StatelessPacket};

        self.stateless_counter += 1;
        self.stateless.started = true;
        self.stateless.secret = 1;
        self.stateless.timestamp = 1000.5 + self.stateless_counter as f64;
        self.stateless.secret_bytes = vec![self.stateless_counter as u8; ue_net::SECRET_BYTE_SIZE];
        self.stateless.cookie =
            ue_net::generate_cookie(&self.stateless.secret_bytes, self.stateless.timestamp, &from.to_string()).to_vec();

        StatelessPacket {
            session_id: 0,
            client_id: 0,
            restart: false,
            min_version: 3, // client's min supported handshake version
            version: 4,     // client's current handshake version
            packet_type: HandshakePacketType::Challenge,
            packet_count: 0,
            network_version: 0xe765d931, // client's network version hash
            network_features: 0,
            secret_id: self.stateless.secret,
            timestamp: self.stateless.timestamp,
            cookie: self.stateless.cookie.clone(),
            // Anti-amplification padding - the client detects the protocol
            // version from the packet size.
            random_data: vec![(self.stateless_counter as u8).wrapping_mul(0x9E); 12],
        }
    }

    pub fn stateless(&self) -> &StatelessState {
        &self.stateless
    }

    /// Runs one step of the UE stateless-connect handshake and returns the
    /// reply packet, if any. The cookie derivation is a deterministic
    /// simplification of the engine's address+secret+timestamp hash.
    pub fn handle_stateless(&mut self, from: SocketAddr, packet: ue_net::StatelessPacket) -> Option<ue_net::StatelessPacket> {
        use ue_net::{HandshakePacketType, StatelessPacket};

        let address = from.to_string();
        match packet.packet_type {
            HandshakePacketType::InitialPacket
            | HandshakePacketType::RestartHandshake
            | HandshakePacketType::VersionUpgrade => {
                self.stateless_counter += 1;
                self.stateless.started = true;
                self.stateless.secret = 1;
                self.stateless.timestamp = 1000.5 + self.stateless_counter as f64;
                self.stateless.secret_bytes = vec![self.stateless_counter as u8; ue_net::SECRET_BYTE_SIZE];
                self.stateless.cookie =
                    ue_net::generate_cookie(&self.stateless.secret_bytes, self.stateless.timestamp, &address).to_vec();

                Some(StatelessPacket {
                    packet_type: HandshakePacketType::Challenge,
                    // The server's session id is its own; the client id is the
                    // one the client used (engine semantics).
                    session_id: 0,
                    restart: false,
                    secret_id: self.stateless.secret,
                    timestamp: self.stateless.timestamp,
                    cookie: self.stateless.cookie.clone(),
                    random_data: vec![(self.stateless_counter as u8).wrapping_mul(0x9E); 12],
                    ..packet
                })
            }

            HandshakePacketType::Response | HandshakePacketType::RestartResponse => {
                // Regenerate the cookie from the echoed values and compare,
                // like StatelessConnectHandlerComponent::IncomingConnectionless.
                let expected =
                    ue_net::generate_cookie(&self.stateless.secret_bytes, packet.timestamp, &address);
                if packet.secret_id == self.stateless.secret && packet.cookie == expected {
                    self.stateless.passed = true;
                    Some(StatelessPacket {
                        packet_type: HandshakePacketType::Ack,
                        secret_id: 0,
                        timestamp: -1.0,
                        cookie: self.stateless.cookie.clone(),
                        random_data: vec![(self.stateless_counter as u8).wrapping_mul(0x5A); 12],
                        ..packet
                    })
                } else {
                    None
                }
            }

            _ => None,
        }
    }

    pub fn interest(&self) -> &InterestManager {
        &self.interest
    }

    pub fn set_interest(&mut self, interest: InterestManager) {
        self.interest = interest;
    }

    /// Registers an object path and returns its NetGUID (stable per path).
    pub fn cache_export(&mut self, path: &str) -> NetGuid {
        if let Some(guid) = self.exported.get(path) {
            return *guid;
        }

        let guid = NetGuid(self.next_guid);
        self.next_guid += 1;
        self.exported.insert(path.to_string(), guid);
        self.guid_cache.insert(&NetExport {
            guid,
            path: Some(path.to_string()),
            no_load: false,
            network_checksum: None,
        });
        guid
    }

    /// Resolves a NetGUID received from the client.
    pub fn resolve(&self, guid: NetGuid) -> Option<&str> {
        self.guid_cache.lookup(guid)
    }

    pub fn state(&self) -> ConnectionState {
        self.state
    }

    pub fn player(&self) -> Option<&PlayerInfo> {
        self.player.as_ref()
    }

    pub fn has_pending(&self) -> bool {
        !self.pending_bunches.is_empty()
    }

    /// Handles one inbound control message (NMT_Hello, NMT_Login, ...).
    pub fn handle(&mut self, message: &ControlMessage) -> Vec<ConnectionEvent> {
        match (self.state, message) {
            (ConnectionState::Stateless, ControlMessage::Hello { .. }) => {
                self.queue_control(ControlMessage::Challenge {
                    challenge: self.config.challenge.clone(),
                });
                self.state = ConnectionState::ChallengeSent;
                vec![ConnectionEvent::ChallengeQueued]
            }

            (ConnectionState::ChallengeSent, ControlMessage::Login { token, account, .. }) => {
                if token != &self.config.login_token {
                    self.queue_control(ControlMessage::Failure { reason: "Invalid login token".to_string() });
                    return vec![ConnectionEvent::Rejected(RejectReason::BadToken)];
                }

                let player = PlayerInfo {
                    account_id: account.contents.clone(),
                    token: token.clone(),
                };
                self.player = Some(player.clone());
                self.state = ConnectionState::LoginReceived;

                self.queue_control(ControlMessage::Welcome {
                    map: self.config.map.clone(),
                    game: "/Script/FortniteGame.FortGameModeAthena".to_string(),
                    redirect: String::new(),
                });
                self.state = ConnectionState::WelcomeSent;

                vec![ConnectionEvent::LoginAccepted(player), ConnectionEvent::WelcomeQueued]
            }

            (ConnectionState::WelcomeSent, ControlMessage::Netspeed { speed }) => {
                // Clamped to the driver's limits (World.cpp:6437).
                let clamped = (*speed).clamp(MIN_CLIENT_RATE as i32, MAX_CLIENT_RATE as i32);
                self.net_speed = clamped as u32;
                self.state = ConnectionState::NetspeedReceived;
                vec![ConnectionEvent::NetspeedReceived { speed: clamped }]
            }

            (ConnectionState::NetspeedReceived, ControlMessage::Join) => {
                self.state = ConnectionState::Joined;
                vec![ConnectionEvent::Joined]
            }

            _ => vec![ConnectionEvent::Rejected(RejectReason::UnexpectedMessage)],
        }
    }

    /// Queues a control message as bunches on the control channel, opening it
    /// first (the engine sends NMT messages inside channel-0 bunches).
    fn queue_control(&mut self, message: ControlMessage) {
        if !self.control_channel_open {
            self.control_channel_open = true;
            self.pending_bunches.push_back((0, BunchKind::Open, Vec::new(), 0));
        }

        let mut payload = BitWriter::new();
        message.write(&mut payload);
        let (bytes, bits) = payload.into_bits();
        self.pending_bunches.push_back((0, BunchKind::Update, bytes, bits));
    }

    /// Writes the next pending outbound message into `writer`:
    /// handshake messages first, then actor open bunches.
    /// Returns false when nothing is queued.
    pub fn poll_transmit(&mut self, writer: &mut BitWriter) -> bool {
        if let Some((channel, kind, payload, payload_bits)) = self.pending_bunches.pop_front() {
            // Stateless handler prefix: magic header bits + handshake bit.
            for _ in 0..self.config.packet_prefix_bits {
                writer.write_bit(false);
            }

            let header = PacketHeader {
                sequence: (self.next_packet_id & PacketHeader::SEQUENCE_MASK) as u16,
                acked_sequence: self.received.ack().0,
                history: vec![self.received.received()],
                packet_info: None,
            };
            self.next_packet_id = self.next_packet_id.wrapping_add(1);
            header.write(writer);

            // Reliable bunches need a per-channel sequence or the client
            // treats every later one as a duplicate.
            let sequence = {
                let next = self.out_reliable.entry(channel).or_insert(0);
                let current = *next;
                *next = next.wrapping_add(1) & ue_net::MAX_CHSEQUENCE;
                current
            };

            Bunch {
                header: BunchHeader {
                    control: kind != BunchKind::Update,
                    open: kind == BunchKind::Open,
                    close: kind == BunchKind::Close,
                    reliable: true,
                    channel,
                    has_package_map_exports: kind == BunchKind::Open,
                    has_must_be_mapped_guids: false,
                    sequence,
                    ..Default::default()
                },
                payload,
                payload_bits,
            }
            .write(writer);
            return true;
        }

        false
    }

    /// Queues an actor-open bunch: NetGUID exports for the actor and its
    /// class, the spawn transform and the initial property block.
    pub fn queue_open(&mut self, actor: &Actor) {
        let actor_guid = self.cache_export(&actor.instance_path);
        let class_guid = self.cache_export(&actor.class_path);

        let mut payload = BitWriter::new();
        payload.write_net_guid(actor_guid);
        payload.write_net_guid(class_guid);
        for value in actor.position {
            payload.write_u32(value.to_bits());
        }
        actor.properties.write_with(&mut payload, PropertyTagFormat::default(), &ServerNameLookup);

        let (bytes, bits) = payload.into_bits();
        self.pending_bunches.push_back((actor.channel, BunchKind::Open, bytes, bits));
    }

    /// Queues the possession round trip: ClientRestart RPC on the controller
    /// channel carrying the pawn's NetGUID.
    pub fn queue_possession(&mut self, pawn: &Actor) {
        let pawn_guid = self.cache_export(&pawn.instance_path);
        let call = RpcCall {
            function: FName { index: names::CLIENT_RESTART, number: 0 },
            params: vec![RpcParam::Object(pawn_guid)],
        };

        let mut payload = BitWriter::new();
        call.write(&mut payload);
        let (bytes, bits) = payload.into_bits();
        self.pending_bunches.push_back((CONTROLLER_CHANNEL, BunchKind::Update, bytes, bits));
        self.possession = Some(Possession {
            controller_channel: CONTROLLER_CHANNEL,
            pawn: pawn_guid,
            pawn_channel: pawn.channel,
            acknowledged: false,
        });
    }

    pub fn possession(&self) -> Option<&Possession> {
        self.possession.as_ref()
    }

    /// Client transfer rate after `NMT_Netspeed` (clamped to the driver limits).
    pub fn net_speed(&self) -> u32 {
        self.net_speed
    }

    /// Aligns sequence state with an inbound packet header: the server's next
    /// outgoing sequence continues from what the client last acked, and the
    /// client's sequence is tracked for our own acks.
    pub fn observe_client_header(&mut self, header: &PacketHeader) {
        self.received.add(SequenceNumber(header.sequence));
        self.next_packet_id = (header.acked_sequence as u32).wrapping_add(1);
    }

    /// Handles an inbound bunch from the client (RPCs) against the shared world.
    pub fn handle_bunch(
        &mut self,
        world: &mut World,
        header: BunchHeader,
        payload: &mut BitReader<'_>,
    ) -> Vec<ConnectionEvent> {
        if header.open {
            return vec![ConnectionEvent::Rejected(RejectReason::UnexpectedMessage)];
        }

        // Control channel traffic carries NMT control messages.
        if header.channel == 0 {
            return match ControlMessage::read(payload) {
                Ok(message) => self.handle(&message),
                Err(_) => vec![ConnectionEvent::Rejected(RejectReason::Malformed)],
            };
        }

        match RpcCall::read(payload) {
            Ok(call) => self.handle_rpc(world, header.channel, call),
            Err(_) => vec![ConnectionEvent::Rejected(RejectReason::Malformed)],
        }
    }

    pub fn handle_rpc(&mut self, world: &mut World, channel: u32, call: RpcCall) -> Vec<ConnectionEvent> {
        if call.function.index == names::SERVER_ACK_POSSESSION {
            if let Some(possession) = &mut self.possession {
                if channel == possession.controller_channel {
                    possession.acknowledged = true;
                    self.state = ConnectionState::InMap;
                    return vec![ConnectionEvent::PossessionAcknowledged { pawn: possession.pawn }];
                }
            }
        }

        if call.function.index == names::SERVER_MOVE {
            if let Some(RpcParam::Move(movement)) = call.params.first() {
                world.set_position_by_channel(channel, movement.position);

                let response = RpcCall {
                    function: FName { index: names::CLIENT_MOVE_RESPONSE, number: 0 },
                    params: vec![RpcParam::Move(*movement)],
                };
                let mut payload = BitWriter::new();
                response.write(&mut payload);
                let (bytes, bits) = payload.into_bits();
                self.pending_bunches.push_back((channel, BunchKind::Update, bytes, bits));

                return vec![ConnectionEvent::Moved { position: movement.position }];
            }
            return vec![ConnectionEvent::Rejected(RejectReason::Malformed)];
        }

        if call.function.index == names::SERVER_INTERACT {
            if let Some(RpcParam::Object(target)) = call.params.first() {
                return vec![ConnectionEvent::Interacted { target: *target }];
            }
            return vec![ConnectionEvent::Rejected(RejectReason::Malformed)];
        }

        if call.function.index == names::SERVER_TRY_ACTIVATE_ABILITY {
            if let Some(RpcParam::Int(ability_id)) = call.params.first() {
                // The client predicts the ability; the server confirms it.
                let reply = RpcCall {
                    function: FName { index: names::CLIENT_ABILITY_SUCCEED, number: 0 },
                    params: vec![RpcParam::Int(*ability_id), RpcParam::Bool(true)],
                };
                let mut payload = BitWriter::new();
                reply.write(&mut payload);
                let (bytes, bits) = payload.into_bits();
                self.pending_bunches.push_back((channel, BunchKind::Update, bytes, bits));

                return vec![ConnectionEvent::AbilityActivated { ability_id: *ability_id }];
            }
            return vec![ConnectionEvent::Rejected(RejectReason::Malformed)];
        }

        if call.function.index == names::SERVER_BUILD_ACTOR {
            if let (Some(RpcParam::Object(_item)), Some(RpcParam::Move(location))) =
                (call.params.first(), call.params.get(1))
            {
                let actor = world.spawn_build(location.position);
                return vec![ConnectionEvent::BuildSpawned {
                    channel: actor.channel,
                    position: actor.position,
                }];
            }
            return vec![ConnectionEvent::Rejected(RejectReason::Malformed)];
        }

        if call.function.index == names::SERVER_INVENTORY_DROP {
            if let (Some(RpcParam::Object(item)), Some(RpcParam::Int(count))) =
                (call.params.first(), call.params.get(1))
            {
                return vec![ConnectionEvent::ItemDropped { item: *item, count: *count }];
            }
            return vec![ConnectionEvent::Rejected(RejectReason::Malformed)];
        }

        if call.function.index == names::SERVER_DAMAGE_ACTOR {
            if let (Some(RpcParam::Int(channel)), Some(RpcParam::Int(damage))) =
                (call.params.first(), call.params.get(1))
            {
                return match world.apply_damage(*channel, *damage) {
                    Some(remaining) => vec![ConnectionEvent::DamageApplied { channel: *channel, remaining }],
                    None => vec![ConnectionEvent::Rejected(RejectReason::UnexpectedMessage)],
                };
            }
            return vec![ConnectionEvent::Rejected(RejectReason::Malformed)];
        }

        if call.function.index == names::SERVER_GIVE_ITEM {
            if let (Some(RpcParam::String(template)), Some(RpcParam::Int(count))) =
                (call.params.first(), call.params.get(1))
            {
                let channel = self
                    .possession
                    .map(|possession| possession.pawn_channel)
                    .unwrap_or(PAWN_CHANNEL);
                return match world.add_inventory(channel, template, *count) {
                    Some(slots) => vec![ConnectionEvent::InventoryUpdated { channel, slots: slots as u32 }],
                    None => vec![ConnectionEvent::Rejected(RejectReason::UnexpectedMessage)],
                };
            }
            return vec![ConnectionEvent::Rejected(RejectReason::Malformed)];
        }

        if call.function.index == names::SERVER_DROP_SLOT {
            if let (Some(RpcParam::Int(slot)), Some(RpcParam::Int(count))) =
                (call.params.first(), call.params.get(1))
            {
                let channel = self
                    .possession
                    .map(|possession| possession.pawn_channel)
                    .unwrap_or(PAWN_CHANNEL);
                return match world.remove_inventory(channel, *slot as usize, *count) {
                    Some(remaining) => vec![ConnectionEvent::ItemRemoved { channel, remaining }],
                    None => vec![ConnectionEvent::Rejected(RejectReason::Malformed)],
                };
            }
            return vec![ConnectionEvent::Rejected(RejectReason::Malformed)];
        }

        vec![ConnectionEvent::Rejected(RejectReason::UnexpectedMessage)]
    }
    /// Queues a close bunch for an actor channel.
    pub fn queue_close(&mut self, channel: u32) {
        self.pending_bunches.push_back((channel, BunchKind::Close, Vec::new(), 0));
    }

    pub fn queue_updates(&mut self, viewer: [f32; 3], dirty: &[Actor]) {
        if !matches!(self.state, ConnectionState::Joined | ConnectionState::InMap) {
            return;
        }

        let mut budget = self.interest.byte_budget;
        for actor in dirty {
            // Interest management: only relevant actors within the byte budget.
            if distance(actor.position, viewer) > self.interest.radius {
                continue;
            }
            let cost = estimate_update_bytes(actor);
            if cost > budget {
                continue;
            }
            budget -= cost;

            let mut payload = BitWriter::new();
            actor.properties.write_with(&mut payload, PropertyTagFormat::default(), &ServerNameLookup);
            let (bytes, bits) = payload.into_bits();
            self.pending_bunches.push_back((actor.channel, BunchKind::Update, bytes, bits));
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RpcParam {
    Object(NetGuid),
    Int(u32),
    Bool(bool),
    Move(MovePacket),
    String(String),
}

/// One remote procedure call: the function name plus typed parameters.
/// The wire layout is our documented default until captures pin it down.
#[derive(Debug, Clone, PartialEq)]
pub struct RpcCall {
    pub function: FName,
    pub params: Vec<RpcParam>,
}

impl RpcCall {
    pub fn write(&self, writer: &mut BitWriter) {
        writer.write_name(self.function);
        writer.write_int_packed(self.params.len() as u32);
        for param in &self.params {
            match param {
                RpcParam::Object(guid) => {
                    writer.write_u8(0);
                    writer.write_net_guid(*guid);
                }
                RpcParam::Int(value) => {
                    writer.write_u8(1);
                    writer.write_u32(*value);
                }
                RpcParam::Bool(value) => {
                    writer.write_u8(2);
                    writer.write_bit(*value);
                }
                RpcParam::Move(movement) => {
                    writer.write_u8(3);
                    movement.write(writer);
                }
                RpcParam::String(value) => {
                    writer.write_u8(4);
                    writer.write_string(value);
                }
            }
        }
    }

    pub fn read(reader: &mut BitReader<'_>) -> Result<Self, BitError> {
        let function = reader.read_name()?;
        let count = reader.read_int_packed()?;
        let mut params = Vec::new();
        for _ in 0..count {
            params.push(match reader.read_u8()? {
                0 => RpcParam::Object(reader.read_net_guid()?),
                1 => RpcParam::Int(reader.read_u32()?),
                2 => RpcParam::Bool(reader.read_bit()?),
                3 => RpcParam::Move(MovePacket::read(reader)?),
                4 => RpcParam::String(reader.read_string()?),
                _ => return Err(BitError::Malformed),
            });
        }
        Ok(Self { function, params })
    }
}

/// Possession state for the PlayerController <-> Pawn round trip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Possession {
    pub controller_channel: u32,
    pub pawn: NetGuid,
    pub pawn_channel: u32,
    pub acknowledged: bool,
}

/// Records raw datagrams for protocol analysis (the Phase 0 captures).
#[derive(Debug, Default)]
pub struct DatagramLog {
    entries: Vec<(SocketAddr, Vec<u8>)>,
}

impl DatagramLog {
    pub fn record(&mut self, from: SocketAddr, data: &[u8]) {
        self.entries.push((from, data.to_vec()));
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// One line per datagram: `<addr> <byte len> <hex>`.
    pub fn format_line(from: SocketAddr, data: &[u8]) -> String {
        let hex: String = data.iter().map(|byte| format!("{byte:02x}")).collect();
        format!("{from} {} {hex}", data.len())
    }

    pub fn lines(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|(from, data)| Self::format_line(*from, data))
            .collect()
    }

    /// Parses a line produced by [`Self::format_line`].
    pub fn parse_line(line: &str) -> Option<(SocketAddr, Vec<u8>)> {
        let mut parts = line.split_whitespace();
        let addr: SocketAddr = parts.next()?.parse().ok()?;
        let len: usize = parts.next()?.parse().ok()?;
        let hex = parts.next()?;
        if hex.len() != len * 2 {
            return None;
        }
        let mut data = Vec::with_capacity(len);
        for i in 0..len {
            data.push(u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?);
        }
        Some((addr, data))
    }
}

/// One [`Connection`] per remote address, fed from raw datagrams.
///
/// This is the sans-IO core of the server binary: the UDP loop in `main`
/// only moves bytes in and out. All sessions share one [`World`].
pub struct SessionManager {
    config: ServerConfig,
    sessions: std::collections::HashMap<SocketAddr, Connection>,
    beacons: std::collections::HashMap<SocketAddr, BeaconConnection>,
    world: World,
}

impl SessionManager {
    pub fn new(config: ServerConfig) -> Self {
        Self {
            config,
            sessions: std::collections::HashMap::new(),
            beacons: std::collections::HashMap::new(),
            world: World::default(),
        }
    }

    /// The beacon for an address, created ready for reservations.
    fn beacon_for(&mut self, from: SocketAddr) -> &mut BeaconConnection {
        let ready = self.config.beacon_ready_for_clients;
        self.beacons.entry(from).or_insert_with(|| {
            let mut beacon = BeaconConnection::default();
            beacon.set_ready_for_clients(ready);
            beacon
        })
    }

    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }

    pub fn session(&self, from: SocketAddr) -> Option<&Connection> {
        self.sessions.get(&from)
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
    }

    /// Pulls the next pending datagram for a session (e.g. remaining actor
    /// bunches after a join).
    pub fn poll_transmit(&mut self, from: SocketAddr, writer: &mut BitWriter) -> bool {
        self.sessions
            .get_mut(&from)
            .map(|session| session.poll_transmit(writer))
            .unwrap_or(false)
    }

    /// Ticks the shared world once, then queues per-session updates.
    pub fn tick(&mut self) {
        self.world.tick(1.0 / 30.0);
        let dirty = self.world.take_dirty();
        let closed = self.world.take_closed();

        for session in self.sessions.values_mut() {
            let viewer = session
                .possession()
                .and_then(|possession| self.world.position_by_channel(possession.pawn_channel))
                .unwrap_or([0.0; 3]);
            session.queue_updates(viewer, &dirty);
            for channel in &closed {
                session.queue_close(*channel);
            }
        }
    }

    /// Sets a property on the shared world.
    pub fn set_property(&mut self, role: ActorRole, tag: PropertyTag, value: PropertyValue) {
        self.world.set_property(role, tag, value);
    }

    /// Overrides interest management for one session.
    pub fn set_interest(&mut self, from: SocketAddr, interest: InterestManager) {
        if let Some(session) = self.sessions.get_mut(&from) {
            session.set_interest(interest);
        }
    }

    /// Drains all pending datagrams for all sessions.
    pub fn drain(&mut self) -> Vec<(SocketAddr, Vec<u8>)> {
        let mut datagrams = Vec::new();
        for (addr, session) in self.sessions.iter_mut() {
            loop {
                let mut writer = BitWriter::new();
                if !session.poll_transmit(&mut writer) {
                    break;
                }
                datagrams.push((*addr, writer.finish()));
            }
        }
        datagrams
    }

    /// Handles one datagram (handshake message or client bunch).
    /// Returns the reply datagram, if any.
    pub fn handle_datagram(&mut self, from: SocketAddr, data: &[u8]) -> Option<Vec<u8>> {
        if !self.sessions.contains_key(&from) {
            self.sessions.insert(from, Connection::new(self.config.clone()));
        }

        // Stateless-connect layer (UE handshake before any control message).
        if self.config.stateless_enabled {
            // Negotiate the handshake format from the packet (newest first).
            if let Some((packet, layout)) = ue_net::parse_stateless_packet_with(data, self.config.handshake_layout) {
                if matches!(
                    packet.packet_type,
                    ue_net::HandshakePacketType::InitialPacket
                        | ue_net::HandshakePacketType::Response
                        | ue_net::HandshakePacketType::RestartHandshake
                        | ue_net::HandshakePacketType::RestartResponse
                        | ue_net::HandshakePacketType::VersionUpgrade
                ) {
                    let session = self.sessions.get_mut(&from).unwrap();
                    let reply = session.handle_stateless(from, packet);
                    let mut writer = BitWriter::new();
                    if let Some(reply) = reply {
                        reply.write(&mut writer, layout);
                        return Some(writer.finish());
                    }
                    return None;
                }
            }

            if let Some(session) = self.sessions.get(&from) {
                // No control traffic until the stateless handshake passed. The
                // first unexpected packet gets a restart request (engine
                // behaviour), the client's restart attempt gets a challenge.
                if !session.stateless().passed {
                    let mut writer = BitWriter::new();
                    let challenge = self.sessions.get_mut(&from).unwrap().build_restart_challenge(from);
                    challenge.write(&mut writer, self.config.handshake_layout);
                    return Some(writer.finish());
                }
            }
        }

        // Control messages are length-prefixed bare messages.
        let mut handled = false;
        if let Ok(mut reader) = BitReader::from_packet(data) {
            if let Ok(message) = ue_net::read_control_message(&mut reader) {
                if self.config.beacon_mode {
                    // Only real beacon control messages; the rest is bunch traffic.
                    let is_beacon_control = matches!(
                        message,
                        ControlMessage::Hello { .. }
                            | ControlMessage::Netspeed { .. }
                            | ControlMessage::BeaconJoin { .. }
                            | ControlMessage::BeaconNetGuidAck { .. }
                    );
                    if is_beacon_control {
                        let replies = self.beacon_for(from).handle(&message);

                        // The beacon client actor is replicated as soon as the
                        // server assigns its NetGUID.
                        let assign_guid = replies.iter().find_map(|reply| match reply {
                            ControlMessage::BeaconAssignGuid { guid } => Some(*guid),
                            _ => None,
                        });
                        if let Some(guid) = assign_guid {
                            let mut actor = Actor::new(
                                ActorRole::Beacon,
                                1,
                                "/Game/Beacon/BeaconClient.BeaconClient_C",
                                "/Script/Engine.OnlineBeaconClient",
                            );
                            actor.properties.push(int_tag(names::BEACON_GUID), PropertyValue::Int(guid.0));
                            let session = self.sessions.get_mut(&from).unwrap();
                            session.queue_open(&actor);
                        }

                        if let Some(reply) = replies.first() {
                            let mut writer = BitWriter::new();
                            ue_net::write_control_message(&mut writer, reply);
                            return Some(writer.finish());
                        }
                        return None;
                    }
                } else {
                    let session = self.sessions.get_mut(&from).unwrap();
                    let was_joined = session.state() == ConnectionState::Joined;
                    session.handle(&message);
                    if !was_joined && session.state() == ConnectionState::Joined {
                        self.spawn_player(from);
                    }
                    handled = true;
                }
            }
        }

        // Everything else is a packet carrying one bunch (client RPCs).
        if !handled {
            if let Ok(mut reader) = BitReader::from_packet(data) {
                // Stateless handler prefix on every connected packet.
                let _ = reader.read_bits(self.config.packet_prefix_bits);
                if let Ok(header) = PacketHeader::read(&mut reader) {
                    if let Ok(bunch) = Bunch::read(&mut reader) {
                        if let Ok(mut payload) =
                            BitReader::from_bits(&bunch.payload, bunch.payload_bits)
                        {
                            if self.config.beacon_mode && bunch.header.channel != 0 {
                                // Beacon actor traffic: the client opens its
                                // beacon actor first (accept it), then sends
                                // reservation RPCs.
                                let replies = if bunch.header.open {
                                    Vec::new()
                                } else {
                                    match RpcCall::read(&mut payload) {
                                        Ok(call) => self.beacon_for(from).handle_rpc(call),
                                        Err(_) => Vec::new(),
                                    }
                                };

                                let session = self.sessions.get_mut(&from).unwrap();
                                session.observe_client_header(&header);
                                for reply in replies {
                                    let mut reply_payload = BitWriter::new();
                                    reply.write(&mut reply_payload);
                                    let (bytes, bits) = reply_payload.into_bits();
                                    session.pending_bunches.push_back((
                                        bunch.header.channel,
                                        BunchKind::Update,
                                        bytes,
                                        bits,
                                    ));
                                }
                            } else {
                                let session = self.sessions.get_mut(&from).unwrap();
                                session.observe_client_header(&header);
                                session.handle_bunch(&mut self.world, bunch.header, &mut payload);
                            }
                        }
                    }
                }
            }
        }

        // New actors are opened on every connection.
        for channel in self.world.take_opened() {
            if let Some(actor) = self.world.actor_by_channel(channel).cloned() {
                for session in self.sessions.values_mut() {
                    session.queue_open(&actor);
                }
            }
        }

        let mut writer = BitWriter::new();
        if !self.sessions.get_mut(&from).unwrap().poll_transmit(&mut writer) {
            return None;
        }
        Some(writer.finish())
    }

    /// Spawns the shared actors for a newly joined player and opens them on
    /// their connection. The first player gets the core actors and pawn; later
    /// players get their own pawn actor, opened to every connection.
    fn spawn_player(&mut self, from: SocketAddr) {
        if self.world.actors().is_empty() {
            self.world.spawn_core();
        }

        let joined = self
            .sessions
            .values()
            .filter(|session| matches!(session.state(), ConnectionState::Joined | ConnectionState::InMap))
            .count() as u32;

        let pawn = if joined <= 1 {
            self.world.actor(ActorRole::Pawn).cloned()
        } else {
            Some(self.world.spawn_player_pawn(joined))
        };

        let actors = self.world.actors().to_vec();
        let session = self.sessions.get_mut(&from).unwrap();
        for actor in &actors {
            session.queue_open(actor);
        }
        if let Some(pawn) = pawn {
            session.queue_possession(&pawn);
        }

        // Open the new player's pawn on every other connection as well.
        if joined > 1 {
            if let Some(pawn) = self.world.actor_by_channel(PAWN_CHANNEL + joined - 1).cloned() {
                for (addr, session) in self.sessions.iter_mut() {
                    if *addr != from {
                        session.queue_open(&pawn);
                    }
                }
            }
        }
    }
}

/// Beacon connection state (`OnlineBeacon` control flow).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeaconState {
    WaitingHello,
    WelcomeSent,
    GuidAssigned,
    Connected,
}

/// Minimal content-beacon connection: answers the client's hello and walks it
/// through the beacon control messages
/// (`Hello -> BeaconWelcome -> Netspeed + BeaconJoin -> BeaconAssignGUID -> BeaconNetGUIDAck`).
#[derive(Debug)]
pub struct BeaconConnection {
    state: BeaconState,
    guid: NetGuid,
    /// Whether the host is ready to accept reservations
    /// (`AContentBeaconHostObjectV2::SetServerIsReadyForClientsToJoin`).
    ready_for_clients: bool,
}

impl Default for BeaconConnection {
    fn default() -> Self {
        Self { state: BeaconState::WaitingHello, guid: NetGuid(1), ready_for_clients: false }
    }
}

impl BeaconConnection {
    pub fn state(&self) -> BeaconState {
        self.state
    }

    pub fn set_ready_for_clients(&mut self, ready: bool) {
        self.ready_for_clients = ready;
    }

    pub fn ready_for_clients(&self) -> bool {
        self.ready_for_clients
    }

    /// Handles one control message, returning the messages to send back.
    pub fn handle(&mut self, message: &ControlMessage) -> Vec<ControlMessage> {
        match (self.state, message) {
            (BeaconState::WaitingHello, ControlMessage::Hello { .. }) => {
                self.state = BeaconState::WelcomeSent;
                vec![ControlMessage::BeaconWelcome]
            }
            (BeaconState::WelcomeSent, ControlMessage::Netspeed { .. }) => Vec::new(),
            (BeaconState::WelcomeSent, ControlMessage::BeaconJoin { .. }) => {
                self.state = BeaconState::GuidAssigned;
                vec![ControlMessage::BeaconAssignGuid { guid: self.guid }]
            }
            (BeaconState::GuidAssigned, ControlMessage::BeaconNetGuidAck { .. }) => {
                self.state = BeaconState::Connected;
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Handles a beacon actor RPC, returning the RPCs to send back.
    ///
    /// The RPC surface is from the 28.30 SDK dump (`AFortPartyBeaconClient`):
    /// the client requests a reservation and the server approves it with
    /// `ClientAllowedToProceedFromReservation`.
    pub fn handle_rpc(&mut self, call: RpcCall) -> Vec<RpcCall> {
        let reply = |function: u32, params: Vec<RpcParam>| {
            vec![RpcCall { function: FName { index: function, number: 0 }, params }]
        };

        if call.function.index == names::SERVER_EMPTY_SERVER_RESERVATION_REQUEST {
            // The host must be ready for clients to join, like the engine
            // content beacon (otherwise the client tears the reservation down).
            if !self.ready_for_clients {
                return Vec::new();
            }
            return reply(names::CLIENT_ALLOWED_TO_PROCEED_FROM_RESERVATION, Vec::new());
        }
        if call.function.index == names::SERVER_REQUEST_INITIALIZATION_STATE {
            // EServerInitializationState::READY_FOR_PLAYERS = 2 (MAX = 3 is the bound).
            return reply(names::CLIENT_NOTIFY_SERVER_READINESS_CHANGED, vec![RpcParam::Int(2)]);
        }
        if call.function.index == names::SERVER_RECONNECT_EXISTING_RESERVATION {
            // EPartyReservationResult value kept raw (accepted).
            return reply(names::CLIENT_RECONNECT_RESPONSE, vec![RpcParam::Int(1)]);
        }
        if call.function.index == names::SERVER_ABANDON_EXISTING_RESERVATION {
            return reply(names::CLIENT_ABANDON_RESPONSE, vec![RpcParam::Int(1)]);
        }

        // Party beacon: the reservation request must be accepted or the client
        // stops at the reservation stage (EPartyReservationResult kept raw).
        if call.function.index == names::SERVER_RESERVATION_REQUEST {
            return reply(names::CLIENT_RESERVATION_RESPONSE, vec![RpcParam::Int(1)]);
        }

        // Lobby beacon: complete the login and tell the client to join.
        if call.function.index == names::SERVER_LOGIN_PLAYER {
            return vec![
                RpcCall {
                    function: FName { index: names::CLIENT_LOGIN_COMPLETE, number: 0 },
                    params: vec![RpcParam::Bool(true)],
                },
                RpcCall {
                    function: FName { index: names::CLIENT_JOIN_GAME, number: 0 },
                    params: Vec::new(),
                },
            ];
        }

        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ue_net::{read_control_message, write_control_message};

    fn control(message: &ControlMessage) -> Vec<u8> {
        let mut writer = BitWriter::new();
        write_control_message(&mut writer, message);
        writer.finish()
    }

    fn hello() -> ControlMessage {
        ControlMessage::Hello {
            network_version: 1,
            engine_version: 28_30,
            remote_id: "Joester".into(),
            features: 0,
        }
    }

    fn login(account: &str, token: &str) -> ControlMessage {
        ControlMessage::Login {
            token: token.into(),
            payload: String::new(),
            account: ue_net::UniqueNetIdRepl { id_type: FName { index: 1, number: 0 }, contents: account.to_string() },
            platform: "WIN".into(),
        }
    }

    fn netspeed() -> ControlMessage {
        ControlMessage::Netspeed { speed: 1_000_000 }
    }

    fn join() -> ControlMessage {
        ControlMessage::Join
    }

    fn take_outbound(connection: &mut Connection) -> ControlMessage {
        loop {
            let mut writer = BitWriter::new();
            assert!(connection.poll_transmit(&mut writer));
            let data = writer.finish();
            let mut reader = BitReader::from_packet(&data).unwrap();
            let _header = PacketHeader::read(&mut reader).unwrap();
            let bunch = Bunch::read(&mut reader).unwrap();
            if bunch.header.open {
                continue; // control channel open
            }
            let mut payload = BitReader::from_bits(&bunch.payload, bunch.payload_bits).unwrap();
            return ControlMessage::read(&mut payload).unwrap();
        }
    }

    fn decode_control(data: &[u8]) -> Option<ControlMessage> {
        let mut reader = BitReader::from_packet(data).unwrap();
        let _header = PacketHeader::read(&mut reader).unwrap();
        let bunch = Bunch::read(&mut reader).unwrap();
        if bunch.header.open {
            return None;
        }
        let mut payload = BitReader::from_bits(&bunch.payload, bunch.payload_bits).unwrap();
        Some(ControlMessage::read(&mut payload).unwrap())
    }

    fn drain_control(manager: &mut SessionManager, addr: SocketAddr) -> Vec<ControlMessage> {
        let mut messages = Vec::new();
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(addr, &mut writer) {
                break;
            }
            if let Some(message) = decode_control(&writer.finish()) {
                messages.push(message);
            }
        }
        messages
    }

    #[test]
    fn happy_path_reaches_joined() {
        let config = ServerConfig::default();
        let mut connection = Connection::new(config.clone());

        assert_eq!(connection.handle(&hello()), vec![ConnectionEvent::ChallengeQueued]);
        assert_eq!(
            take_outbound(&mut connection),
            ControlMessage::Challenge { challenge: config.challenge.clone() }
        );

        let events = connection.handle(&login("Joester", &config.login_token));
        assert_eq!(
            events[0],
            ConnectionEvent::LoginAccepted(PlayerInfo {
                account_id: "Joester".into(),
                token: config.login_token.clone()
            })
        );
        assert!(events.contains(&ConnectionEvent::WelcomeQueued));
        assert_eq!(
            take_outbound(&mut connection),
            ControlMessage::Welcome {
                map: config.map.clone(),
                game: "/Script/FortniteGame.FortGameModeAthena".into(),
                redirect: String::new()
            }
        );

        assert_eq!(
            connection.handle(&netspeed()),
            vec![ConnectionEvent::NetspeedReceived { speed: MAX_CLIENT_RATE as i32 }]
        );
        assert_eq!(connection.net_speed(), MAX_CLIENT_RATE);
        assert_eq!(connection.handle(&join()), vec![ConnectionEvent::Joined]);
        assert_eq!(connection.state(), ConnectionState::Joined);
        assert!(!connection.has_pending());
    }

    #[test]
    fn rejects_login_before_hello() {
        let config = ServerConfig::default();
        let mut connection = Connection::new(config.clone());

        let events = connection.handle(&login("Joester", &config.login_token));
        assert_eq!(events, vec![ConnectionEvent::Rejected(RejectReason::UnexpectedMessage)]);
        assert_eq!(connection.state(), ConnectionState::Stateless);
    }

    #[test]
    fn rejects_bad_token() {
        let config = ServerConfig::default();
        let mut connection = Connection::new(config.clone());
        connection.handle(&hello());
        take_outbound(&mut connection);

        let events = connection.handle(&login("Joester", "nope"));
        assert_eq!(events, vec![ConnectionEvent::Rejected(RejectReason::BadToken)]);
        assert_eq!(connection.state(), ConnectionState::ChallengeSent);
        // The client is told why (NMT_Failure), after the control channel opens.
        assert_eq!(take_outbound(&mut connection), ControlMessage::Failure { reason: "Invalid login token".to_string() });
    }

    #[test]
    fn rejects_out_of_order_messages() {
        let mut connection = Connection::new(ServerConfig::default());
        assert_eq!(
            connection.handle(&join()),
            vec![ConnectionEvent::Rejected(RejectReason::UnexpectedMessage)]
        );
        assert_eq!(connection.state(), ConnectionState::Stateless);
    }

    #[test]
    fn connection_caches_net_guids() {
        let mut connection = Connection::new(ServerConfig::default());
        let first = connection.cache_export("/Game/Athena/PlayerPawn.PlayerPawn_C");
        assert_eq!(first, ue_rep::NetGuid(1));
        assert_eq!(connection.resolve(first), Some("/Game/Athena/PlayerPawn.PlayerPawn_C"));

        let second = connection.cache_export("/Game/Athena/GameState.GameState_C");
        assert_eq!(second, ue_rep::NetGuid(2));
        assert_eq!(connection.resolve(ue_rep::NetGuid(3)), None);
    }

    fn datagram(message: &ControlMessage) -> Vec<u8> {
        control(message)
    }

    #[test]
    fn session_manager_completes_handshake_over_datagrams() {
        let config = ServerConfig::default();
        let mut manager = SessionManager::new(config.clone());
        let addr: SocketAddr = "127.0.0.1:12345".parse().unwrap();

        let first = manager.handle_datagram(addr, &datagram(&hello())).unwrap();
        let challenge = decode_control(&first)
            .or_else(|| drain_control(&mut manager, addr).into_iter().next())
            .unwrap();
        assert_eq!(
            challenge,
            ControlMessage::Challenge { challenge: config.challenge.clone() }
        );

        let first = manager
            .handle_datagram(addr, &datagram(&login("Joester", &config.login_token)))
            .unwrap();
        let welcome = decode_control(&first)
            .or_else(|| drain_control(&mut manager, addr).into_iter().next())
            .unwrap();
        assert!(matches!(welcome, ControlMessage::Welcome { .. }));
        assert_eq!(manager.session_count(), 1);
        assert_eq!(manager.session(addr).unwrap().state(), ConnectionState::WelcomeSent);

        manager.handle_datagram(addr, &datagram(&netspeed()));
        assert!(manager.handle_datagram(addr, &datagram(&join())).is_some());
        assert_eq!(manager.session(addr).unwrap().state(), ConnectionState::Joined);

        // The join queued actor-open bunches; drain the rest.
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(addr, &mut writer) {
                break;
            }
        }
    }

    #[test]
    fn stateless_connect_gates_control_messages() {
        let config = ServerConfig { stateless_enabled: true, ..Default::default() };
        let mut manager = SessionManager::new(config.clone());
        let addr: SocketAddr = "127.0.0.1:9999".parse().unwrap();
        let layout = config.handshake_layout;

        // Control messages are dropped before the stateless handshake - the
        // server answers with a challenge carrying the client's own versions.
        let challenge_data = manager.handle_datagram(addr, &datagram(&hello())).unwrap();
        let mut reader = BitReader::from_packet(&challenge_data).unwrap();
        let restart_challenge = ue_net::StatelessPacket::read(&mut reader, layout).unwrap();
        assert_eq!(restart_challenge.packet_type, ue_net::HandshakePacketType::Challenge);
        assert_eq!(restart_challenge.min_version, 3);
        assert_eq!(restart_challenge.version, 4);
        assert_eq!(restart_challenge.network_version, 0xe765d931);
        assert_eq!(restart_challenge.cookie.len(), ue_net::StatelessPacket::COOKIE_LEN);

        // Client initial packet -> challenge.
        let initial = ue_net::StatelessPacket {
            session_id: 0,
            client_id: 0,
            restart: false,
            min_version: 1,
            version: 1,
            packet_type: ue_net::HandshakePacketType::InitialPacket,
            packet_count: 0,
            network_version: 0,
            network_features: 0,
            secret_id: 0,
            timestamp: 0.0,
            cookie: Vec::new(),
            random_data: Vec::new(),
        };
        let mut writer = BitWriter::new();
        initial.write(&mut writer, layout);
        writer.write_bits(0, 200); // random-data padding to the engine size
        let challenge_data = manager.handle_datagram(addr, &writer.finish()).unwrap();

        let mut reader = BitReader::from_packet(&challenge_data).unwrap();
        let challenge = ue_net::StatelessPacket::read(&mut reader, layout).unwrap_or_else(|e| panic!("challenge hex: {:02x?} err {:?}", challenge_data, e));
        assert_eq!(challenge.packet_type, ue_net::HandshakePacketType::Challenge);

        // The cookie is the engine HMAC over the timestamp and client address.
        let state = manager.session(addr).unwrap().stateless();
        assert_eq!(
            challenge.cookie,
            ue_net::generate_cookie(&state.secret_bytes, state.timestamp, &addr.to_string()).to_vec()
        );

        // Response echoing secret/timestamp/cookie -> ack, handshake passed.
        let response = ue_net::StatelessPacket {
            packet_type: ue_net::HandshakePacketType::Response,
            secret_id: challenge.secret_id,
            timestamp: challenge.timestamp,
            cookie: challenge.cookie.clone(),
            ..challenge
        };
        let mut writer = BitWriter::new();
        response.write(&mut writer, layout);
        // (the packet already carries its random-data block)
        let ack_data = manager.handle_datagram(addr, &writer.finish()).unwrap();

        let mut reader = BitReader::from_packet(&ack_data).unwrap();
        let ack = ue_net::StatelessPacket::read(&mut reader, layout).unwrap_or_else(|e| panic!("challenge hex: {:02x?} err {:?}", challenge_data, e));
        assert_eq!(ack.packet_type, ue_net::HandshakePacketType::Ack);
        assert!(manager.session(addr).unwrap().stateless().passed);

        // A tampered cookie from another address is rejected.
        let addr2: SocketAddr = "127.0.0.1:10000".parse().unwrap();
        let mut writer = BitWriter::new();
        initial.write(&mut writer, layout);
        let challenge_data = manager.handle_datagram(addr2, &writer.finish()).unwrap();
        let mut reader = BitReader::from_packet(&challenge_data).unwrap();
        let mut tampered = ue_net::StatelessPacket::read(&mut reader, layout).unwrap_or_else(|e| panic!("challenge hex: {:02x?} err {:?}", challenge_data, e));
        tampered.packet_type = ue_net::HandshakePacketType::Response;
        tampered.cookie[0] ^= 0xFF;
        let mut writer = BitWriter::new();
        tampered.write(&mut writer, layout);
        assert_eq!(manager.handle_datagram(addr2, &writer.finish()), None);
        assert!(!manager.session(addr2).unwrap().stateless().passed);

        // Now the control channel works.
        let challenge_data = manager.handle_datagram(addr, &datagram(&hello())).unwrap();
        let challenge = decode_control(&challenge_data)
            .or_else(|| drain_control(&mut manager, addr).into_iter().next())
            .unwrap();
        assert_eq!(challenge, ControlMessage::Challenge { challenge: config.challenge.clone() });
    }

    fn joined_manager() -> (SessionManager, SocketAddr, ServerConfig, Vec<u8>) {
        let config = ServerConfig::default();
        let mut manager = SessionManager::new(config.clone());
        let addr: SocketAddr = "127.0.0.1:7777".parse().unwrap();

        manager.handle_datagram(addr, &datagram(&hello())).unwrap();
        manager
            .handle_datagram(addr, &datagram(&login("Joester", &config.login_token)))
            .unwrap();
        manager.handle_datagram(addr, &datagram(&netspeed()));
        let first = manager.handle_datagram(addr, &datagram(&join())).unwrap();
        (manager, addr, config, first)
    }

    #[test]
    fn join_opens_actors_and_starts_possession() {
        let (mut manager, addr, _config, first) = joined_manager();

        let mut datagrams = vec![first];
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(addr, &mut writer) {
                break;
            }
            datagrams.push(writer.finish());
        }

        let mut channels = Vec::new();
        let mut possession_rpc = None;
        for data in datagrams {
            let mut reader = BitReader::from_packet(&data).unwrap();
            let _header = PacketHeader::read(&mut reader).unwrap();
            let bunch = Bunch::read(&mut reader).unwrap();
            if bunch.header.open {
                assert!(bunch.header.control && bunch.header.reliable);
                channels.push(bunch.header.channel);
            } else {
                let mut payload = BitReader::from_bits(&bunch.payload, bunch.payload_bits).unwrap();
                possession_rpc = Some((bunch.header.channel, RpcCall::read(&mut payload).unwrap()));
            }
        }

        assert_eq!(channels, [1, 2, 3, 4]);
        let (channel, call) = possession_rpc.expect("client restart rpc");
        assert_eq!(channel, CONTROLLER_CHANNEL);
        assert_eq!(call.function.index, names::CLIENT_RESTART);
        assert_eq!(call.params, vec![RpcParam::Object(NetGuid(7))]);

        let session = manager.session(addr).unwrap();
        assert_eq!(session.possession().unwrap().pawn, NetGuid(7));
        assert_eq!(session.possession().unwrap().pawn_channel, PAWN_CHANNEL);
        assert!(!session.possession().unwrap().acknowledged);
        assert_eq!(manager.world().actors().len(), 4);
    }

    #[test]
    fn interest_management_clips_far_actors() {
        let (mut manager, addr, _config, _first) = joined_manager();
        while manager.poll_transmit(addr, &mut BitWriter::new()) {}

        // Move the pawn far away: every other actor falls out of relevancy.
        manager.world_mut().set_position_by_channel(PAWN_CHANNEL, [90_000.0, 0.0, 0.0]);
        manager.tick();

        let mut channels = Vec::new();
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(addr, &mut writer) {
                break;
            }
            let data = writer.finish();
            let mut reader = BitReader::from_packet(&data).unwrap();
            let _ = PacketHeader::read(&mut reader).unwrap();
            let bunch = Bunch::read(&mut reader).unwrap();
            channels.push(bunch.header.channel);
        }

        assert_eq!(channels, [PAWN_CHANNEL], "only the pawn is relevant at 90000 units");
    }

    #[test]
    fn server_continues_the_clients_sequence_baseline() {
        let (mut manager, addr, _config, _first) = joined_manager();
        while manager.poll_transmit(addr, &mut BitWriter::new()) {}

        // A client packet claiming it last acked sequence 420, sent as 7.
        let mut writer = BitWriter::new();
        PacketHeader { sequence: 7, acked_sequence: 420, history: vec![0], packet_info: None }
            .write(&mut writer);
        Bunch {
            header: BunchHeader {
                control: false,
                open: false,
                close: false,
                reliable: true,
                channel: PAWN_CHANNEL,
                has_package_map_exports: false,
                has_must_be_mapped_guids: false,
                ..Default::default()
            },
            payload: Vec::new(),
            payload_bits: 0,
        }
        .write(&mut writer);
        manager.handle_datagram(addr, &writer.finish());

        // The next outgoing header continues at 421 and acks the client's 7.
        manager.set_property(ActorRole::Pawn, int_tag(names::HEALTH), PropertyValue::Int(90));
        manager.tick();

        let mut writer = BitWriter::new();
        assert!(manager.poll_transmit(addr, &mut writer));
        let data = writer.finish();
        let mut reader = BitReader::from_packet(&data).unwrap();
        let header = PacketHeader::read(&mut reader).unwrap();
        assert_eq!(header.sequence, 421);
        assert_eq!(header.acked_sequence, 7);
    }

    #[test]
    fn generated_types_build_property_bags() {
        let mut player_state = game_types::AFortPlayerStateAthena::default();
        player_state.max_health = 321.0;

        let bag = player_state.to_property_bag();
        assert_eq!(
            bag.get(ue_rep::FName { index: names::MAX_HEALTH, number: 0 }),
            Some(&PropertyValue::Float(321.0))
        );
        assert!(bag.len() >= 20, "expected a real schema, got {} fields", bag.len());
    }

    #[test]
    fn dirty_actors_are_resent_as_update_bunches() {
        let (mut manager, addr, _config, _first) = joined_manager();
        while manager.poll_transmit(addr, &mut BitWriter::new()) {}

        // Spawning marked the actors dirty: flush those updates first.
        manager.tick();
        while manager.poll_transmit(addr, &mut BitWriter::new()) {}

        manager.set_property(ActorRole::Pawn, int_tag(names::HEALTH), PropertyValue::Int(42));
        manager.tick();

        // Other actors may be dirty in the same tick: scan for the pawn update.
        let mut found = None;
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(addr, &mut writer) {
                break;
            }
            let data = writer.finish();
            let mut reader = BitReader::from_packet(&data).unwrap();
            let _header = PacketHeader::read(&mut reader).unwrap();
            let bunch = Bunch::read(&mut reader).unwrap();
            if bunch.header.channel != PAWN_CHANNEL {
                continue;
            }
            let mut payload = BitReader::from_bits(&bunch.payload, bunch.payload_bits).unwrap();
            found = Some(
                PropertyBag::read_with(&mut payload, PropertyTagFormat::default(), &ServerNameLookup).unwrap(),
            );
        }

        let bag = found.expect("no pawn update");
        assert_eq!(
            bag.get(ue_rep::FName { index: names::HEALTH, number: 0 }),
            Some(&PropertyValue::Int(42))
        );
    }

    #[test]
    fn datagram_log_round_trips_lines() {
        let from: SocketAddr = "127.0.0.1:7777".parse().unwrap();
        let mut log = DatagramLog::default();
        log.record(from, &[0xde, 0xad, 0xbe, 0xef]);
        log.record(from, &[0x01]);

        let lines = log.lines();
        assert_eq!(log.len(), 2);
        assert_eq!(DatagramLog::parse_line(&lines[0]), Some((from, vec![0xde, 0xad, 0xbe, 0xef])));
        assert_eq!(DatagramLog::parse_line(&lines[1]), Some((from, vec![0x01])));
        assert_eq!(DatagramLog::parse_line("garbage"), None);
    }

    #[test]
    fn gameplay_rpcs_are_handled() {
        let mut world = World::default();
        world.spawn_core();
        let mut connection = Connection::new(ServerConfig::default());

        let events = connection.handle_rpc(
            &mut world,
            CONTROLLER_CHANNEL,
            RpcCall {
                function: FName { index: names::SERVER_INTERACT, number: 0 },
                params: vec![RpcParam::Object(NetGuid(7))],
            },
        );
        assert_eq!(events, vec![ConnectionEvent::Interacted { target: NetGuid(7) }]);

        let events = connection.handle_rpc(
            &mut world,
            PAWN_CHANNEL,
            RpcCall {
                function: FName { index: names::SERVER_TRY_ACTIVATE_ABILITY, number: 0 },
                params: vec![RpcParam::Int(42)],
            },
        );
        assert_eq!(events, vec![ConnectionEvent::AbilityActivated { ability_id: 42 }]);

        // The ability confirmation is queued for the client.
        let mut writer = BitWriter::new();
        assert!(connection.poll_transmit(&mut writer));
        let data = writer.finish();
        let mut reader = BitReader::from_packet(&data).unwrap();
        let _ = PacketHeader::read(&mut reader).unwrap();
        let bunch = Bunch::read(&mut reader).unwrap();
        let mut payload = BitReader::from_bits(&bunch.payload, bunch.payload_bits).unwrap();
        let reply = RpcCall::read(&mut payload).unwrap();
        assert_eq!(reply.function.index, names::CLIENT_ABILITY_SUCCEED);
        assert_eq!(reply.params, vec![RpcParam::Int(42), RpcParam::Bool(true)]);
    }

    #[test]
    fn build_drop_and_damage_rpcs() {
        let mut world = World::default();
        world.spawn_core();
        let mut connection = Connection::new(ServerConfig::default());

        // ServerBuildActor: item guid + build location.
        let events = connection.handle_rpc(
            &mut world,
            PAWN_CHANNEL,
            RpcCall {
                function: FName { index: names::SERVER_BUILD_ACTOR, number: 0 },
                params: vec![
                    RpcParam::Object(NetGuid(3)),
                    RpcParam::Move(ue_net::MovePacket { position: [10.0, 20.0, 30.0], yaw: 0 }),
                ],
            },
        );
        let channel = match &events[..] {
            [ConnectionEvent::BuildSpawned { channel, position }] => {
                assert_eq!(*position, [10.0, 20.0, 30.0]);
                *channel
            }
            other => panic!("unexpected events: {other:?}"),
        };
        assert_eq!(channel, 5);
        assert_eq!(world.actors().len(), 5);

        // ServerDamageActor: the building starts at 500 health.
        let events = connection.handle_rpc(
            &mut world,
            PAWN_CHANNEL,
            RpcCall {
                function: FName { index: names::SERVER_DAMAGE_ACTOR, number: 0 },
                params: vec![RpcParam::Int(channel), RpcParam::Int(200)],
            },
        );
        assert_eq!(events, vec![ConnectionEvent::DamageApplied { channel, remaining: 300 }]);

        // ServerInventoryDrop.
        let events = connection.handle_rpc(
            &mut world,
            PAWN_CHANNEL,
            RpcCall {
                function: FName { index: names::SERVER_INVENTORY_DROP, number: 0 },
                params: vec![RpcParam::Object(NetGuid(9)), RpcParam::Int(2)],
            },
        );
        assert_eq!(events, vec![ConnectionEvent::ItemDropped { item: NetGuid(9), count: 2 }]);
    }

    #[test]
    fn inventory_rpcs_update_the_pawn_inventory() {
        let mut world = World::default();
        world.spawn_core();
        let mut connection = Connection::new(ServerConfig::default());

        let events = connection.handle_rpc(
            &mut world,
            PAWN_CHANNEL,
            RpcCall {
                function: FName { index: names::SERVER_GIVE_ITEM, number: 0 },
                params: vec![RpcParam::String("WID_Shotgun".into()), RpcParam::Int(3)],
            },
        );
        assert_eq!(events, vec![ConnectionEvent::InventoryUpdated { channel: PAWN_CHANNEL, slots: 1 }]);

        let events = connection.handle_rpc(
            &mut world,
            PAWN_CHANNEL,
            RpcCall {
                function: FName { index: names::SERVER_DROP_SLOT, number: 0 },
                params: vec![RpcParam::Int(0), RpcParam::Int(2)],
            },
        );
        assert_eq!(events, vec![ConnectionEvent::ItemRemoved { channel: PAWN_CHANNEL, remaining: 1 }]);
        assert_eq!(world.actor_by_channel(PAWN_CHANNEL).unwrap().inventory.items()[0].count, 1);
    }

    #[test]
    fn lethal_damage_eliminates_a_pawn() {
        let mut world = World::default();
        world.spawn_core();
        let mut connection = Connection::new(ServerConfig::default());

        let events = connection.handle_rpc(
            &mut world,
            PAWN_CHANNEL,
            RpcCall {
                function: FName { index: names::SERVER_DAMAGE_ACTOR, number: 0 },
                params: vec![RpcParam::Int(PAWN_CHANNEL), RpcParam::Int(1000)],
            },
        );
        assert_eq!(events, vec![ConnectionEvent::DamageApplied { channel: PAWN_CHANNEL, remaining: 0 }]);
        assert!(world.actor_by_channel(PAWN_CHANNEL).unwrap().eliminated);
    }

    #[test]
    fn storm_radius_is_replicated() {
        let mut world = World::default();
        world.spawn_core();

        world.tick(10.1); // warmup -> bus
        world.tick(5.1); // bus -> in progress
        world.tick(1.0); // storm shrinks

        let radius = world
            .actor(ActorRole::GameState)
            .unwrap()
            .properties
            .get(FName { index: names::STORM_RADIUS, number: 0 });
        assert!(
            matches!(radius, Some(PropertyValue::Float(value)) if *value < 8000.0),
            "got {radius:?}"
        );
    }

    #[test]
    fn match_state_string_is_replicated() {
        let mut world = World::default();
        world.spawn_core();

        world.tick(10.1); // warmup -> bus
        world.tick(5.1); // bus -> in progress

        let state = world
            .actor(ActorRole::GameState)
            .unwrap()
            .properties
            .get(FName { index: names::MATCH_STATE, number: 0 });
        assert_eq!(state, Some(&PropertyValue::String("InProgress".into())));
    }

    #[test]
    fn control_channel_bunches_drive_the_login_flow() {
        let mut world = World::default();
        let mut connection = Connection::new(ServerConfig::default());

        let mut payload = BitWriter::new();
        ControlMessage::Hello {
            network_version: 1,
            engine_version: 28_30,
            remote_id: "Joester".into(),
            features: 0,
        }
        .write(&mut payload);
        let (bytes, bits) = payload.into_bits();

        let events = connection.handle_bunch(
            &mut world,
            BunchHeader {
                control: true,
                open: false,
                close: false,
                reliable: true,
                channel: 0,
                has_package_map_exports: false,
                has_must_be_mapped_guids: false,
                ..Default::default()
            },
            &mut BitReader::from_bits(&bytes, bits).unwrap(),
        );

        assert_eq!(events, vec![ConnectionEvent::ChallengeQueued]);
        assert_eq!(connection.state(), ConnectionState::ChallengeSent);
    }

    #[test]
    fn beacon_flow_reaches_connected() {
        let mut beacon = BeaconConnection::default();

        let replies = beacon.handle(&ControlMessage::Hello {
            network_version: 1,
            engine_version: 28_30,
            remote_id: "Joester".into(),
            features: 0,
        });
        assert_eq!(replies, vec![ControlMessage::BeaconWelcome]);

        let replies = beacon.handle(&ControlMessage::Netspeed { speed: 1_000_000 });
        assert!(replies.is_empty());

        let replies = beacon.handle(&ControlMessage::BeaconJoin {
            beacon_type: "FortOnlineBeaconClient".into(),
            account: ue_net::UniqueNetIdRepl::default(),
        });
        assert_eq!(replies, vec![ControlMessage::BeaconAssignGuid { guid: NetGuid(1) }]);

        let replies = beacon.handle(&ControlMessage::BeaconNetGuidAck { ack: "ok".into() });
        assert!(replies.is_empty());
        assert_eq!(beacon.state(), BeaconState::Connected);
    }

    #[test]
    fn party_and_lobby_join_rpcs_are_answered() {
        let mut beacon = BeaconConnection::default();
        beacon.set_ready_for_clients(true);

        // Party beacon reservation.
        let replies = beacon.handle_rpc(RpcCall {
            function: FName { index: names::SERVER_RESERVATION_REQUEST, number: 0 },
            params: vec![RpcParam::String("session".into())],
        });
        assert_eq!(replies.len(), 1);
        assert_eq!(replies[0].function.index, names::CLIENT_RESERVATION_RESPONSE);

        // Lobby beacon login completes and tells the client to join.
        let replies = beacon.handle_rpc(RpcCall {
            function: FName { index: names::SERVER_LOGIN_PLAYER, number: 0 },
            params: vec![RpcParam::String("session".into())],
        });
        assert_eq!(replies.len(), 2);
        assert_eq!(replies[0].function.index, names::CLIENT_LOGIN_COMPLETE);
        assert_eq!(replies[1].function.index, names::CLIENT_JOIN_GAME);
    }

    #[test]
    fn beacon_manager_answers_hello() {
        let config = ServerConfig { beacon_mode: true, ..Default::default() };
        let mut manager = SessionManager::new(config);
        let addr: SocketAddr = "127.0.0.1:9998".parse().unwrap();

        let mut writer = BitWriter::new();
        write_control_message(
            &mut writer,
            &ControlMessage::Hello {
                network_version: 1,
                engine_version: 28_30,
                remote_id: "Joester".into(),
                features: 0,
            },
        );
        let reply = manager.handle_datagram(addr, &writer.finish()).unwrap();

        let mut reader = BitReader::from_packet(&reply).unwrap();
        assert_eq!(read_control_message(&mut reader).unwrap(), ControlMessage::BeaconWelcome);
    }

    #[test]
    fn beacon_reservation_is_approved() {
        let mut beacon = BeaconConnection::default();

        // Not ready for clients: the reservation is not approved.
        assert!(beacon
            .handle_rpc(RpcCall {
                function: FName { index: names::SERVER_EMPTY_SERVER_RESERVATION_REQUEST, number: 0 },
                params: vec![RpcParam::String("session".into())],
            })
            .is_empty());

        beacon.set_ready_for_clients(true);
        assert!(beacon.ready_for_clients());

        let replies = beacon.handle_rpc(RpcCall {
            function: FName { index: names::SERVER_EMPTY_SERVER_RESERVATION_REQUEST, number: 0 },
            params: vec![RpcParam::String("session".into())],
        });
        assert_eq!(replies.len(), 1);
        assert_eq!(replies[0].function.index, names::CLIENT_ALLOWED_TO_PROCEED_FROM_RESERVATION);

        let replies = beacon.handle_rpc(RpcCall {
            function: FName { index: names::SERVER_REQUEST_INITIALIZATION_STATE, number: 0 },
            params: Vec::new(),
        });
        assert_eq!(replies[0].function.index, names::CLIENT_NOTIFY_SERVER_READINESS_CHANGED);

        let replies = beacon.handle_rpc(RpcCall {
            function: FName { index: names::SERVER_RECONNECT_EXISTING_RESERVATION, number: 0 },
            params: Vec::new(),
        });
        assert_eq!(replies[0].function.index, names::CLIENT_RECONNECT_RESPONSE);
        assert_eq!(replies[0].params, vec![RpcParam::Int(1)]);

        assert!(beacon
            .handle_rpc(RpcCall { function: FName { index: 999, number: 0 }, params: Vec::new() })
            .is_empty());
    }

    #[test]
    fn beacon_reservation_rpc_is_routed_and_approved() {
        let config = ServerConfig { beacon_mode: true, ..Default::default() };
        let mut manager = SessionManager::new(config);
        let addr: SocketAddr = "127.0.0.1:9997".parse().unwrap();
        manager.beacons.entry(addr).or_default().set_ready_for_clients(true);

        let call = RpcCall {
            function: FName { index: names::SERVER_EMPTY_SERVER_RESERVATION_REQUEST, number: 0 },
            params: vec![RpcParam::String("session".into())],
        };

        let mut payload = BitWriter::new();
        call.write(&mut payload);
        let (bytes, bits) = payload.into_bits();

        let mut writer = BitWriter::new();
        PacketHeader { sequence: 1, acked_sequence: 0, history: vec![0], packet_info: None }
            .write(&mut writer);
        Bunch {
            header: BunchHeader {
                control: false,
                open: false,
                close: false,
                reliable: true,
                channel: 1,
                ..Default::default()
            },
            payload: bytes,
            payload_bits: bits,
        }
        .write(&mut writer);

        let reply = manager.handle_datagram(addr, &writer.finish()).unwrap();

        let mut reader = BitReader::from_packet(&reply).unwrap();
        let _header = PacketHeader::read(&mut reader).unwrap();
        let bunch = Bunch::read(&mut reader).unwrap();
        let mut payload = BitReader::from_bits(&bunch.payload, bunch.payload_bits).unwrap();
        let call = RpcCall::read(&mut payload).unwrap();
        assert_eq!(call.function.index, names::CLIENT_ALLOWED_TO_PROCEED_FROM_RESERVATION);
    }

    #[test]
    fn beacon_join_opens_client_actor() {
        let config = ServerConfig { beacon_mode: true, ..Default::default() };
        let mut manager = SessionManager::new(config);
        let addr: SocketAddr = "127.0.0.1:9996".parse().unwrap();

        manager.handle_datagram(
            addr,
            &datagram(&ControlMessage::Hello {
                network_version: 1,
                engine_version: 28_30,
                remote_id: "Joester".into(),
                features: 0,
            }),
        );
        manager.handle_datagram(addr, &datagram(&ControlMessage::Netspeed { speed: 1_000_000 }));

        let reply = manager
            .handle_datagram(
                addr,
                &datagram(&ControlMessage::BeaconJoin {
                    beacon_type: "FortPartyBeaconClient".into(),
                    account: ue_net::UniqueNetIdRepl::default(),
                }),
            )
            .unwrap();

        let mut reader = BitReader::from_packet(&reply).unwrap();
        assert!(matches!(
            read_control_message(&mut reader).unwrap(),
            ControlMessage::BeaconAssignGuid { .. }
        ));

        // The beacon client actor is opened on channel 1.
        let mut opened = false;
        loop {
            let mut writer = BitWriter::new();
            if !manager.poll_transmit(addr, &mut writer) {
                break;
            }
            let data = writer.finish();
            let mut reader = BitReader::from_packet(&data).unwrap();
            let _header = PacketHeader::read(&mut reader).unwrap();
            let bunch = Bunch::read(&mut reader).unwrap();
            if bunch.header.open && bunch.header.channel == 1 {
                opened = true;
            }
        }
        assert!(opened, "beacon actor was not opened");
    }
}