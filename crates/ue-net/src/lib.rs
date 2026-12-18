//! Unreal Engine packet layer: sequence numbers, ack history and bunch headers.
//!
//! Sans-IO like `ue-bits`: bytes go in, structures come out. Layouts that vary
//! between builds are kept behind explicit fields documented against the
//! captures we validate with.

use ue_bits::{BitError, BitReader, BitWriter};
pub use ue_bits::{FName, NetGuid};

pub use ue_bits;

/// `MAX_CHANNELID` from the engine.
pub const MAX_CHANNELS: u32 = 32767;

/// A 16-bit sequence number with wrapping comparison semantics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SequenceNumber(pub u16);

impl SequenceNumber {
    pub const MAX: Self = Self(u16::MAX);

    pub fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }

    /// Wrapping distance from `older` to `self` (assumes `self` is the newer).
    pub fn distance(self, older: Self) -> u16 {
        self.0.wrapping_sub(older.0)
    }

    /// True when `self` is newer than `other`, accounting for wraparound.
    pub fn is_newer_than(self, other: Self) -> bool {
        let distance = self.distance(other);
        distance != 0 && distance < 0x8000
    }
}

/// The acknowledgement of the highest received sequence plus a bitmask of the
/// 32 packets before it. Bit `n - 1` means `ack - n` was received.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AckHistory {
    ack: SequenceNumber,
    received: u32,
}

impl AckHistory {
    pub fn new(ack: SequenceNumber, received: u32) -> Self {
        Self { ack, received }
    }

    pub fn ack(&self) -> SequenceNumber {
        self.ack
    }

    pub fn received(&self) -> u32 {
        self.received
    }

    pub fn is_acked(&self, sequence: SequenceNumber) -> bool {
        let distance = self.ack.distance(sequence);
        if distance == 0 {
            true
        } else if distance <= 32 {
            self.received & (1 << (distance - 1)) != 0
        } else {
            false
        }
    }

    /// Records a received sequence. Returns true when the history changed.
    pub fn add(&mut self, sequence: SequenceNumber) -> bool {
        if self.is_acked(sequence) {
            return false;
        }

        if sequence.is_newer_than(self.ack) {
            let gap = self.ack.distance(sequence);
            // Bit i means `ack - (i + 1)` was received: the old history shifts
            // up by `gap` and the old ack lands on bit `gap - 1`.
            self.received = if gap >= 32 {
                if gap == 32 { 1 << 31 } else { 0 }
            } else {
                (self.received << gap) | (1 << (gap - 1))
            };
            self.ack = sequence;
        } else {
            let distance = self.ack.distance(sequence);
            if distance <= 32 {
                self.received |= 1 << (distance - 1);
            }
        }

        true
    }
}

/// The header of one bunch in a packet.
///
/// Layout from `UNetConnection::ReceivedPacket` (UE 5.4).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BunchHeader {
    pub control: bool,
    pub open: bool,
    pub close: bool,
    /// `EChannelCloseReason` (only when closed).
    pub close_reason: u8,
    pub replication_paused: bool,
    pub reliable: bool,
    /// Packed channel index.
    pub channel: u32,
    pub has_package_map_exports: bool,
    pub has_must_be_mapped_guids: bool,
    pub partial: bool,
    pub partial_initial: bool,
    pub partial_final: bool,
    /// Reliable channel sequence (reliable bunches only).
    pub sequence: u32,
}

/// `EChannelCloseReason` count used by `ReadInt`.
pub const CLOSE_REASON_MAX: u32 = 16;
/// `MAX_CHSEQUENCE`.
pub const MAX_CHSEQUENCE: u32 = 32767;

impl BunchHeader {
    pub fn read(reader: &mut BitReader<'_>) -> Result<Self, BitError> {
        let control = reader.read_bit()?;
        let open = control && reader.read_bit()?;
        let close = control && reader.read_bit()?;
        let close_reason = if close { reader.read_int(CLOSE_REASON_MAX)? as u8 } else { 0 };
        let replication_paused = reader.read_bit()?;
        let reliable = reader.read_bit()?;
        let channel = reader.read_int_packed()?;
        let has_package_map_exports = reader.read_bit()?;
        let has_must_be_mapped_guids = reader.read_bit()?;
        let partial = reader.read_bit()?;
        let (partial_initial, partial_final) = if partial {
            (reader.read_bit()?, reader.read_bit()?)
        } else {
            (false, false)
        };
        let sequence = if reliable { reader.read_int(MAX_CHSEQUENCE)? } else { 0 };

        Ok(Self {
            control,
            open,
            close,
            close_reason,
            replication_paused,
            reliable,
            channel,
            has_package_map_exports,
            has_must_be_mapped_guids,
            partial,
            partial_initial,
            partial_final,
            sequence,
        })
    }

    pub fn write(&self, writer: &mut BitWriter) {
        writer.write_bit(self.control);
        if self.control {
            writer.write_bit(self.open);
            writer.write_bit(self.close);
        }
        if self.close {
            writer.write_int(self.close_reason as u32, CLOSE_REASON_MAX);
        }
        writer.write_bit(self.replication_paused);
        writer.write_bit(self.reliable);
        writer.write_int_packed(self.channel);
        writer.write_bit(self.has_package_map_exports);
        writer.write_bit(self.has_must_be_mapped_guids);
        writer.write_bit(self.partial);
        if self.partial {
            writer.write_bit(self.partial_initial);
            writer.write_bit(self.partial_final);
        }
        if self.reliable {
            writer.write_int(self.sequence, MAX_CHSEQUENCE);
        }
    }
}

/// `MAX_PACKETID` from the engine.
pub const MAX_PACKET_ID: u32 = 1024;

/// Packed movement sample. A documented default layout: position plus yaw.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MovePacket {
    pub position: [f32; 3],
    pub yaw: u16,
}

impl MovePacket {
    pub fn read(reader: &mut BitReader<'_>) -> Result<Self, BitError> {
        let x = f32::from_bits(reader.read_u32()?);
        let y = f32::from_bits(reader.read_u32()?);
        let z = f32::from_bits(reader.read_u32()?);
        let yaw = reader.read_bits(16)? as u16;
        Ok(Self { position: [x, y, z], yaw })
    }

    pub fn write(&self, writer: &mut BitWriter) {
        for value in self.position {
            writer.write_u32(value.to_bits());
        }
        writer.write_bits(self.yaw as u64, 16);
    }
}


/// Fixed handshake header size in bits, excluding the session/client id
/// (`BASE_PACKET_SIZE_BITS` in the engine).
pub const BASE_PACKET_SIZE_BITS: usize = 82;
/// Random data appended to handshake packets (`BaseRandomDataLengthBytes`).
pub const RANDOM_DATA_LEN_BYTES: usize = 16;
/// Handshake secret size (`SECRET_BYTE_SIZE`).
pub const SECRET_BYTE_SIZE: usize = 64;

/// Serializes an FString like `FMemoryWriter`: int32 length including the
/// NUL terminator, ANSI bytes, NUL terminator.
pub fn fstring_bytes(text: &str) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() + 5);
    bytes.extend_from_slice(&((text.len() + 1) as i32).to_le_bytes());
    bytes.extend_from_slice(text.as_bytes());
    bytes.push(0);
    bytes
}

/// Generates the handshake cookie exactly like the engine
/// (`StatelessConnectHandlerComponent::GenerateCookie`):
/// `HMAC-SHA1(secret, timestamp double + client address FString)`.
pub fn generate_cookie(secret: &[u8], timestamp: f64, address: &str) -> [u8; 20] {
    use hmac::{Hmac, Mac};
    use sha1::Sha1;

    let mut data = Vec::with_capacity(8 + address.len() + 5);
    data.extend_from_slice(&timestamp.to_bits().to_le_bytes());
    data.extend_from_slice(&fstring_bytes(address));

    let mut mac = Hmac::<Sha1>::new_from_slice(secret).expect("HMAC accepts any key length");
    mac.update(&data);

    let mut cookie = [0u8; 20];
    cookie.copy_from_slice(&mac.finalize().into_bytes());
    cookie
}
/// Packet header (`FNetPacketNotify::FNotificationHeader`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PacketHeader {
    /// 14-bit outgoing sequence number.
    pub sequence: u16,
    /// 14-bit last acknowledged sequence number.
    pub acked_sequence: u16,
    /// Ack history words (one bit per packet, 1-8 words).
    pub history: Vec<u32>,
    /// Optional packet info payload.
    pub packet_info: Option<PacketInfo>,
}

/// Packet info payload carried by the first packet of a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PacketInfo {
    pub jitter_clock_ms: u32,
    pub server_frame_time: Option<u8>,
}

impl PacketHeader {
    pub const SEQUENCE_BITS: usize = 14;
    pub const SEQUENCE_MASK: u32 = (1 << Self::SEQUENCE_BITS) - 1;
    pub const HISTORY_WORD_COUNT_BITS: usize = 4;
    pub const ACK_SEQ_SHIFT: usize = Self::HISTORY_WORD_COUNT_BITS;
    pub const SEQ_SHIFT: usize = Self::ACK_SEQ_SHIFT + Self::SEQUENCE_BITS;
    /// `MaxJitterClockTimeValue + 1` - the bound used by SerializeInt.
    pub const JITTER_CLOCK_MAX: u32 = 1024; // MaxJitterClockTimeValue + 1 (10 bits)

    pub fn read(reader: &mut BitReader<'_>) -> Result<Self, BitError> {
        Self::read_with_role(reader, false)
    }

    /// Reads a header from a server (as the client sees it): the frame-time
    /// bit is followed by a byte when set (`WriteFinalPacketInfo`).
    pub fn read_from_server(reader: &mut BitReader<'_>) -> Result<Self, BitError> {
        Self::read_with_role(reader, true)
    }

    fn read_with_role(reader: &mut BitReader<'_>, from_server: bool) -> Result<Self, BitError> {
        let packed = reader.read_u32()?;
        let sequence = ((packed >> Self::SEQ_SHIFT) & Self::SEQUENCE_MASK) as u16;
        let acked_sequence = ((packed >> Self::ACK_SEQ_SHIFT) & Self::SEQUENCE_MASK) as u16;
        let history_words = ((packed & ((1 << Self::HISTORY_WORD_COUNT_BITS) - 1)) + 1) as usize;

        let mut history = Vec::with_capacity(history_words);
        for _ in 0..history_words {
            history.push(reader.read_u32()?);
        }

        let packet_info = if reader.read_bit()? {
            let jitter_clock_ms = reader.read_int(Self::JITTER_CLOCK_MAX)?;
            let has_server_frame_time = reader.read_bit()?;
            let server_frame_time = if has_server_frame_time && from_server {
                Some(reader.read_u8()?)
            } else {
                None
            };
            Some(PacketInfo { jitter_clock_ms, server_frame_time })
        } else {
            None
        };

        Ok(Self { sequence, acked_sequence, history, packet_info })
    }

    pub fn write(&self, writer: &mut BitWriter) {
        let history_words = self.history.len().clamp(1, 1 << Self::HISTORY_WORD_COUNT_BITS);
        let packed = ((self.sequence as u32 & Self::SEQUENCE_MASK) << Self::SEQ_SHIFT)
            | ((self.acked_sequence as u32 & Self::SEQUENCE_MASK) << Self::ACK_SEQ_SHIFT)
            | (history_words as u32 - 1);
        writer.write_u32(packed);

        for index in 0..history_words {
            writer.write_u32(self.history.get(index).copied().unwrap_or(0));
        }

        match &self.packet_info {
            Some(info) => {
                writer.write_bit(true);
                writer.write_int(info.jitter_clock_ms, Self::JITTER_CLOCK_MAX);
                match info.server_frame_time {
                    Some(frame_time) => {
                        writer.write_bit(true);
                        writer.write_u8(frame_time);
                    }
                    None => writer.write_bit(false),
                }
            }
            None => writer.write_bit(false),
        }
    }
}


/// `ENetMode` handshake message types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HandshakeKind {
    Hello = 1,
    Challenge = 2,
    Login = 3,
    Welcome = 4,
    Upgrade = 5,
    NetSpeed = 6,
    Join = 7,
}

impl HandshakeKind {
    pub fn from_u8(value: u8) -> Option<Self> {
        Some(match value {
            1 => Self::Hello,
            2 => Self::Challenge,
            3 => Self::Login,
            4 => Self::Welcome,
            5 => Self::Upgrade,
            6 => Self::NetSpeed,
            7 => Self::Join,
            _ => return None,
        })
    }
}

/// Version gates for handshake framing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandshakeFormat {
    /// Bits used for the message kind (`SerializeInt(MAX_NMT)`).
    pub nmt_bits: usize,
}

impl Default for HandshakeFormat {
    fn default() -> Self {
        Self { nmt_bits: 3 } // MAX_NMT = 7
    }
}

/// One decoded handshake message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandshakeMessage {
    pub kind: HandshakeKind,
    /// Payload bits after the kind (already stripped of padding/terminator).
    pub payload: Vec<u8>,
    pub payload_bits: usize,
}

/// Reads `[u8 byte length][kind | payload | pad | terminator]`.
pub fn read_handshake(
    reader: &mut BitReader<'_>,
    format: HandshakeFormat,
) -> Result<HandshakeMessage, BitError> {
    let byte_length = reader.read_u8()? as usize;
    if byte_length == 0 {
        return Err(BitError::Malformed);
    }
    let payload_bits = byte_length * 8 - 1; // last bit is the terminator
    let kind_raw = reader.read_bits(format.nmt_bits)? as u8;
    let kind = HandshakeKind::from_u8(kind_raw).ok_or(BitError::Malformed)?;
    let rest_bits = payload_bits.checked_sub(format.nmt_bits).ok_or(BitError::Malformed)?;

    let mut payload = vec![0u8; rest_bits / 8 + 1];
    for i in 0..rest_bits {
        if reader.read_bit()? {
            payload[i / 8] |= 1 << (i % 8);
        }
    }

    Ok(HandshakeMessage { kind, payload, payload_bits: rest_bits })
}

/// Writes `[u8 byte length][kind | payload | pad | terminator]`.
pub fn write_handshake(writer: &mut BitWriter, kind: HandshakeKind, payload: &BitWriter, format: HandshakeFormat) {
    let payload_bits = payload.bit_len();
    let total_bits = format.nmt_bits + payload_bits + 1; // + terminator
    let byte_length = total_bits.div_ceil(8);
    writer.write_u8(byte_length as u8);
    writer.write_bits(kind as u64, format.nmt_bits);
    writer.write_bits_from(payload, payload_bits);
    let padding = byte_length * 8 - total_bits;
    writer.write_bits(0, padding);
    writer.write_bit(true);
}

/// Bits of a datagram's payload (LSB first, terminator excluded).
pub fn payload_bit_len(data: &[u8]) -> usize {
    let last = *data.last().unwrap_or(&0);
    data.len() * 8 - last.leading_zeros() as usize - 1
}

/// Random-access view of a datagram's payload bits.
#[derive(Debug, Clone, Copy)]
pub struct Payload<'a> {
    data: &'a [u8],
    len: usize,
}

impl<'a> Payload<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, len: payload_bit_len(data) }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn bit(&self, index: usize) -> Option<bool> {
        if index >= self.len {
            return None;
        }
        Some((self.data[index / 8] >> (index % 8)) & 1 == 1)
    }

    pub fn bits(&self, start: usize, count: usize) -> Option<u64> {
        if count > 64 || start + count > self.len {
            return None;
        }
        let mut value = 0u64;
        for i in 0..count {
            if self.bit(start + i)? {
                value |= 1 << i;
            }
        }
        Some(value)
    }

    pub fn u8(&self, start: usize) -> Option<u8> {
        Some(self.bits(start, 8)? as u8)
    }

    pub fn u32(&self, start: usize) -> Option<u32> {
        Some(self.bits(start, 32)? as u32)
    }
}

fn payload_bits(data: &[u8]) -> Vec<bool> {
    let len = payload_bit_len(data);
    (0..len).map(|i| (data[i / 8] >> (i % 8)) & 1 == 1).collect()
}

/// Longest common bit run between two datagrams, as
/// `(offset_a, offset_b, length)` - the core tool for diffing captures.
pub fn longest_common_bits(a: &[u8], b: &[u8]) -> (usize, usize, usize) {
    longest_common_bits_from(a, b, 0)
}

/// Like [`longest_common_bits`] but matches may only start at `min_offset`
/// in both datagrams (used to look past an already-identified region).
pub fn longest_common_bits_from(a: &[u8], b: &[u8], min_offset: usize) -> (usize, usize, usize) {
    let bits_a = payload_bits(a);
    let bits_b = payload_bits(b);
    let mut best = (0, 0, 0);
    for i in min_offset..bits_a.len() {
        for j in min_offset..bits_b.len() {
            let mut k = 0;
            while i + k < bits_a.len() && j + k < bits_b.len() && bits_a[i + k] == bits_b[j + k] {
                k += 1;
            }
            if k > best.2 {
                best = (i, j, k);
            }
        }
    }
    best
}

/// First-byte flags of a stateless-connect datagram, as observed on 28.30.
///
/// Captured progression (LSB-first):
/// - client hello: `0x01`
/// - server challenge: `0x07` (stage 0)
/// - client answer: `0x47` (stage 1)
/// - next stage (after the challenge ack): `0x87` (stage 2)
///
/// Bits 6-7 carry a 2-bit stage value that advances with each message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatelessFlags(pub u8);

impl StatelessFlags {
    /// Bit 0 marks a handshake packet (set in every capture).
    pub fn is_handshake(self) -> bool {
        self.0 & 0x01 != 0
    }

    /// Two-bit stage value at bits 6-7.
    pub fn stage(self) -> u8 {
        (self.0 >> 6) & 0b11
    }

    pub fn raw(self) -> u8 {
        self.0
    }
}

/// The client's initial stateless-connect packet, fully decoded from the
/// 28.30 captures: `[bHandshakePacket=1][bRestartHandshake][SecretIdPad]`
/// followed by zero filler (anti-amplification padding).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientHello {
    pub restart: bool,
    pub filler_bits: usize,
}

impl ClientHello {
    pub fn read(reader: &mut BitReader<'_>) -> Result<Self, BitError> {
        if !reader.read_bit()? {
            return Err(BitError::Malformed); // not a handshake packet
        }
        let restart = reader.read_bit()?;
        let _secret_id_pad = reader.read_bit()?;

        let filler_bits = reader.bits_left();
        for _ in 0..filler_bits {
            if reader.read_bit()? {
                return Err(BitError::Malformed); // filler must be zero
            }
        }

        Ok(Self { restart, filler_bits })
    }

    pub fn write(&self, writer: &mut BitWriter) {
        writer.write_bit(true);
        writer.write_bit(self.restart);
        writer.write_bit(false);
        writer.write_bits(0, self.filler_bits);
    }
}

/// Replays a captured stateless-connect exchange to drive a real client past
/// the handshake while the server implementation is still incomplete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandshakeReplay {
    /// Server replies in order: challenge, challenge ack, next-stage ack...
    pub replies: Vec<Vec<u8>>,
}

impl HandshakeReplay {
    /// Builds from capture-log text (`<addr> <len> <hex>` / `reply <len> <hex>`):
    /// every server reply in order is one stage.
    pub fn from_capture(text: &str) -> Option<Self> {
        let replies: Vec<Vec<u8>> = text
            .lines()
            .filter_map(|line| {
                let mut parts = line.split_whitespace();
                if parts.next()? != "reply" {
                    return None;
                }
                let _len: usize = parts.next()?.parse().ok()?;
                hex_decode(parts.next()?)
            })
            .collect();

        if replies.len() < 2 {
            return None;
        }
        Some(Self { replies })
    }

    /// The reply for a stage, in order: 0 = challenge, 1 = challenge ack, ...
    pub fn reply(&self, stage: usize) -> Option<&[u8]> {
        self.replies.get(stage).map(Vec::as_slice)
    }

    /// True when the datagram is a client's initial stateless-connect probe.
    pub fn is_hello(request: &[u8]) -> bool {
        BitReader::from_packet(request)
            .ok()
            .and_then(|mut reader| ClientHello::read(&mut reader).ok())
            .map(|hello| !hello.restart)
            .unwrap_or(false)
    }
}

fn hex_decode(text: &str) -> Option<Vec<u8>> {
    if text.len() % 2 != 0 {
        return None;
    }
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).ok())
        .collect()
}

/// Reads `[u8 byte length][control message][padding][terminator]`, the
/// framing our server uses for control messages on the wire.
pub fn read_control_message(reader: &mut BitReader<'_>) -> Result<ControlMessage, BitError> {
    let byte_length = reader.read_u8()? as usize;
    if byte_length == 0 {
        return Err(BitError::Malformed);
    }

    let payload_bits = byte_length * 8 - 1; // last bit is the terminator
    let mut payload = vec![0u8; payload_bits.div_ceil(8)];
    for i in 0..payload_bits {
        if reader.read_bit()? {
            payload[i / 8] |= 1 << (i % 8);
        }
    }

    let mut payload_reader = BitReader::from_bits(&payload, payload_bits)?;
    ControlMessage::read(&mut payload_reader)
}

/// Writes `[u8 byte length][control message][padding][terminator]`.
pub fn write_control_message(writer: &mut BitWriter, message: &ControlMessage) {
    let mut payload = BitWriter::new();
    message.write(&mut payload);

    let payload_bits = payload.bit_len();
    let total_bits = payload_bits + 1; // terminator
    let byte_length = total_bits.div_ceil(8);

    writer.write_u8(byte_length as u8);
    writer.write_bits_from(&payload, payload_bits);
    writer.write_bits(0, byte_length * 8 - total_bits);
    writer.write_bit(true);
}

/// Control channel message types (`DataChannel.h`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ControlMessageType {
    Hello = 0,
    Welcome = 1,
    Upgrade = 2,
    Challenge = 3,
    Netspeed = 4,
    Login = 5,
    Failure = 6,
    Join = 9,
    JoinSplit = 10,
    Skip = 12,
    Abort = 13,
    PcSwap = 15,
    ActorChannelFailure = 16,
    DebugText = 17,
    NetGuidAssign = 18,
    SecurityViolation = 19,
    GameSpecific = 20,
    EncryptionAck = 21,
    DestructionInfo = 22,
    CloseReason = 23,
    NetPing = 24,
    BeaconWelcome = 25,
    BeaconJoin = 26,
    BeaconAssignGuid = 27,
    BeaconNetGuidAck = 28,
}

impl ControlMessageType {
    pub fn from_u8(value: u8) -> Option<Self> {
        Some(match value {
            0 => Self::Hello,
            1 => Self::Welcome,
            2 => Self::Upgrade,
            3 => Self::Challenge,
            4 => Self::Netspeed,
            5 => Self::Login,
            6 => Self::Failure,
            9 => Self::Join,
            10 => Self::JoinSplit,
            12 => Self::Skip,
            13 => Self::Abort,
            15 => Self::PcSwap,
            16 => Self::ActorChannelFailure,
            17 => Self::DebugText,
            18 => Self::NetGuidAssign,
            19 => Self::SecurityViolation,
            20 => Self::GameSpecific,
            21 => Self::EncryptionAck,
            22 => Self::DestructionInfo,
            23 => Self::CloseReason,
            24 => Self::NetPing,
            25 => Self::BeaconWelcome,
            26 => Self::BeaconJoin,
            27 => Self::BeaconAssignGuid,
            28 => Self::BeaconNetGuidAck,
            _ => return None,
        })
    }
}

/// `FUniqueNetIdRepl` as serialized in control messages: FName type + FString
/// contents (`OnlineReplStructs.cpp`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UniqueNetIdRepl {
    pub id_type: FName,
    pub contents: String,
}

impl UniqueNetIdRepl {
    pub fn read(reader: &mut BitReader<'_>) -> Result<Self, BitError> {
        Ok(Self { id_type: reader.read_name()?, contents: reader.read_string()? })
    }

    pub fn write(&self, writer: &mut BitWriter) {
        writer.write_name(self.id_type);
        writer.write_string(&self.contents);
    }
}

/// A decoded control message. The login's `FUniqueNetIdRepl` is kept as its
/// raw int32-prefixed bytes until the unique-net-id layout is modelled.
#[derive(Debug, Clone, PartialEq)]
pub enum ControlMessage {
    Hello { network_version: u8, engine_version: u32, remote_id: String, features: u16 },
    Welcome { map: String, game: String, redirect: String },
    Upgrade { engine_version: u32, features: u16 },
    Challenge { challenge: String },
    Netspeed { speed: i32 },
    Login { token: String, payload: String, account: UniqueNetIdRepl, platform: String },
    Join,
    BeaconWelcome,
    BeaconJoin { beacon_type: String, account: UniqueNetIdRepl },
    BeaconAssignGuid { guid: NetGuid },
    BeaconNetGuidAck { ack: String },
    Failure { reason: String },
    Unknown { message_type: u8 },
}

impl ControlMessage {
    pub fn read(reader: &mut BitReader<'_>) -> Result<Self, BitError> {        let message_type = reader.read_u8()?;
        Ok(match message_type {
            0 => Self::Hello {
                network_version: reader.read_u8()?,
                engine_version: reader.read_u32()?,
                remote_id: reader.read_string()?,
                features: reader.read_bits(16)? as u16,
            },
            1 => Self::Welcome {
                map: reader.read_string()?,
                game: reader.read_string()?,
                redirect: reader.read_string()?,
            },
            2 => Self::Upgrade {
                engine_version: reader.read_u32()?,
                features: reader.read_bits(16)? as u16,
            },
            3 => Self::Challenge { challenge: reader.read_string()? },
            4 => Self::Netspeed { speed: reader.read_u32()? as i32 },
            5 => {
                let token = reader.read_string()?;
                let payload = reader.read_string()?;
                let account = UniqueNetIdRepl::read(reader)?;
                let platform = reader.read_string()?;
                Self::Login { token, payload, account, platform }
            }
            6 => Self::Failure { reason: reader.read_string()? },
            9 => Self::Join,
            25 => Self::BeaconWelcome,
            26 => {
                let beacon_type = reader.read_string()?;
                let account = UniqueNetIdRepl::read(reader)?;
                Self::BeaconJoin { beacon_type, account }
            }
            27 => Self::BeaconAssignGuid { guid: reader.read_net_guid()? },
            28 => Self::BeaconNetGuidAck { ack: reader.read_string()? },
            other => Self::Unknown { message_type: other },
        })
    }

    pub fn write(&self, writer: &mut BitWriter) {
        match self {
            Self::Hello { network_version, engine_version, remote_id, features } => {
                writer.write_u8(0);
                writer.write_u8(*network_version);
                writer.write_u32(*engine_version);
                writer.write_string(remote_id);
                writer.write_bits(*features as u64, 16);
            }
            Self::Welcome { map, game, redirect } => {
                writer.write_u8(1);
                writer.write_string(map);
                writer.write_string(game);
                writer.write_string(redirect);
            }
            Self::Upgrade { engine_version, features } => {
                writer.write_u8(2);
                writer.write_u32(*engine_version);
                writer.write_bits(*features as u64, 16);
            }
            Self::Challenge { challenge } => {
                writer.write_u8(3);
                writer.write_string(challenge);
            }
            Self::Netspeed { speed } => {
                writer.write_u8(4);
                writer.write_u32(*speed as u32);
            }
            Self::Login { token, payload, account, platform } => {
                writer.write_u8(5);
                writer.write_string(token);
                writer.write_string(payload);
                account.write(writer);
                writer.write_string(platform);
            }
            Self::Join => writer.write_u8(9),
            Self::BeaconWelcome => writer.write_u8(25),
            Self::BeaconJoin { beacon_type, account } => {
                writer.write_u8(26);
                writer.write_string(beacon_type);
                account.write(writer);
            }
            Self::BeaconAssignGuid { guid } => {
                writer.write_u8(27);
                writer.write_net_guid(*guid);
            }
            Self::BeaconNetGuidAck { ack } => {
                writer.write_u8(28);
                writer.write_string(ack);
            }
            Self::Failure { reason } => {
                writer.write_u8(6);
                writer.write_string(reason);
            }
            Self::Unknown { message_type } => writer.write_u8(*message_type),
        }
    }
}

/// Handshake packet types (`EHandshakePacketType`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HandshakePacketType {
    InitialPacket = 0,
    Challenge = 1,
    Response = 2,
    Ack = 3,
    RestartHandshake = 4,
    RestartResponse = 5,
    VersionUpgrade = 6,
}

impl HandshakePacketType {
    pub fn from_u8(value: u8) -> Option<Self> {
        Some(match value {
            0 => Self::InitialPacket,
            1 => Self::Challenge,
            2 => Self::Response,
            3 => Self::Ack,
            4 => Self::RestartHandshake,
            5 => Self::RestartResponse,
            6 => Self::VersionUpgrade,
            _ => return None,
        })
    }
}

/// Per-build gates for the stateless-connect header
/// (`EHandshakeVersion` in the engine).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HandshakeLayout {
    pub magic_header_bits: usize,
    /// Session id (2 bits) and client id (3 bits) precede the flags.
    pub session_client_id: bool,
    /// Min/current version, packet type and packet count are present.
    pub randomized: bool,
    /// Network CL version (u32) and runtime features (16 bits).
    pub net_cl_version: bool,
}

impl Default for HandshakeLayout {
    fn default() -> Self {
        Self {
            magic_header_bits: 0,
            session_client_id: true,
            randomized: true,
            net_cl_version: true,
        }
    }
}

impl HandshakeLayout {
    /// Known format versions, newest first: Current (5.4), Randomized, Original.
    /// The engine negotiates between these based on packet size
    /// (`ParseHandshakePacket`).
    pub fn candidates() -> [Self; 3] {
        [
            Self {
                magic_header_bits: 0,
                session_client_id: true,
                randomized: true,
                net_cl_version: true,
            },
            Self {
                magic_header_bits: 0,
                session_client_id: false,
                randomized: true,
                net_cl_version: false,
            },
            Self {
                magic_header_bits: 0,
                session_client_id: false,
                randomized: false,
                net_cl_version: false,
            },
        ]
    }
}

/// Detects the handshake format by trying the known layouts newest-first,
/// like the engine does from the packet size ranges in `ParseHandshakePacket`.
pub fn parse_stateless_packet(data: &[u8]) -> Option<(StatelessPacket, HandshakeLayout)> {
    parse_stateless_packet_with(data, HandshakeLayout::candidates()[0])
}

/// Like [`parse_stateless_packet`] but tries `preferred` first - the layout
/// detected from the client's own packets.
pub fn parse_stateless_packet_with(
    data: &[u8],
    preferred: HandshakeLayout,
) -> Option<(StatelessPacket, HandshakeLayout)> {
    let bits = payload_bit_len(data);

    let mut layouts = vec![preferred];
    for candidate in HandshakeLayout::candidates() {
        if !layouts.contains(&candidate) {
            layouts.push(candidate);
        }
    }

    for layout in layouts {
        let mut reader = BitReader::from_packet(data).ok()?;
        if let Ok(packet) = StatelessPacket::read(&mut reader, layout) {
            if layout.randomized && (packet.version < 1 || packet.version > 20 || packet.min_version > packet.version) {
                continue;
            }
            if !size_fits(layout, &packet, bits) {
                continue;
            }
            return Some((packet, layout));
        }
    }
    None
}

/// Fixed handshake sizes per format version (`HANDSHAKE_PACKET_SIZE_BITS` and
/// friends in the engine).
fn handshake_base_size(layout: HandshakeLayout, packet_type: HandshakePacketType) -> usize {
    let handshake = if layout.net_cl_version {
        307
    } else if layout.randomized {
        259
    } else {
        227
    };
    let restart = if layout.net_cl_version {
        82
    } else if layout.randomized {
        34
    } else {
        2
    };
    let restart_response = if layout.net_cl_version {
        467
    } else if layout.randomized {
        419
    } else {
        387
    };

    match packet_type {
        HandshakePacketType::InitialPacket
        | HandshakePacketType::Challenge
        | HandshakePacketType::Response
        | HandshakePacketType::Ack => handshake,
        HandshakePacketType::RestartHandshake => restart,
        HandshakePacketType::RestartResponse => restart_response,
        HandshakePacketType::VersionUpgrade => restart,
    }
}

/// Payload sizes: fixed base plus 8-16 bytes of random data.
fn size_fits(layout: HandshakeLayout, packet: &StatelessPacket, bits: usize) -> bool {
    let base = handshake_base_size(layout, packet.packet_type);
    bits >= base + 64 && bits <= base + 128
}
/// A stateless-connect handshake packet, matching the engine's
/// `StatelessConnectHandlerComponent` layout.
#[derive(Debug, Clone, PartialEq)]
pub struct StatelessPacket {
    pub session_id: u8,
    pub client_id: u8,
    pub restart: bool,
    pub min_version: u8,
    pub version: u8,
    pub packet_type: HandshakePacketType,
    pub packet_count: u8,
    pub network_version: u32,
    pub network_features: u16,
    /// Secret id bit carried by challenge/response/ack.
    pub secret_id: u8,
    /// Server timestamp (double) carried by challenge/response/ack.
    pub timestamp: f64,
    /// 20-byte cookie carried by challenge/response/ack.
    pub cookie: Vec<u8>,
    /// Anti-amplification random padding (8-16 bytes in the engine).
    pub random_data: Vec<u8>,
}

impl StatelessPacket {
    pub const COOKIE_LEN: usize = 20;
    pub const SESSION_ID_BITS: usize = 2;
    pub const CLIENT_ID_BITS: usize = 3;

    fn carries_cookie(packet_type: HandshakePacketType) -> bool {
        matches!(
            packet_type,
            HandshakePacketType::Challenge | HandshakePacketType::Response | HandshakePacketType::Ack
        )
    }

    pub fn read(reader: &mut BitReader<'_>, layout: HandshakeLayout) -> Result<Self, BitError> {
        reader.read_bits(layout.magic_header_bits)?;

        let (session_id, client_id) = if layout.session_client_id {
            (
                reader.read_bits(Self::SESSION_ID_BITS)? as u8,
                reader.read_bits(Self::CLIENT_ID_BITS)? as u8,
            )
        } else {
            (0, 0)
        };

        if !reader.read_bit()? {
            return Err(BitError::Malformed); // not a handshake packet
        }
        let restart = reader.read_bit()?;

        let (min_version, version, packet_type, packet_count) = if layout.randomized {
            let min_version = reader.read_u8()?;
            let version = reader.read_u8()?;
            let packet_type =
                HandshakePacketType::from_u8(reader.read_u8()?).ok_or(BitError::Malformed)?;
            let packet_count = reader.read_u8()?;
            (min_version, version, packet_type, packet_count)
        } else {
            (0, 0, HandshakePacketType::InitialPacket, 0)
        };

        let (network_version, network_features) = if layout.net_cl_version {
            (reader.read_u32()?, reader.read_bits(16)? as u16)
        } else {
            (0, 0)
        };

        let (secret_id, timestamp, cookie) = if Self::carries_cookie(packet_type) {
            let secret_id = reader.read_bit()? as u8;
            let timestamp = f64::from_bits(reader.read_bits(64)?);
            let mut cookie = vec![0u8; Self::COOKIE_LEN];
            for byte in cookie.iter_mut() {
                *byte = reader.read_u8()?;
            }
            (secret_id, timestamp, cookie)
        } else {
            (0, 0.0, Vec::new())
        };

        // Whatever is left is random padding.
        let mut random_data = Vec::new();
        while let Ok(byte) = reader.read_u8() {
            random_data.push(byte);
        }

        Ok(Self {
            session_id,
            client_id,
            restart,
            min_version,
            version,
            packet_type,
            packet_count,
            network_version,
            network_features,
            secret_id,
            timestamp,
            cookie,
            random_data,
        })
    }

    pub fn write(&self, writer: &mut BitWriter, layout: HandshakeLayout) {
        writer.write_bits(0, layout.magic_header_bits);

        if layout.session_client_id {
            writer.write_bits(self.session_id as u64, Self::SESSION_ID_BITS);
            writer.write_bits(self.client_id as u64, Self::CLIENT_ID_BITS);
        }

        writer.write_bit(true); // bHandshakePacket
        writer.write_bit(self.restart);

        if layout.randomized {
            writer.write_u8(self.min_version);
            writer.write_u8(self.version);
            writer.write_u8(self.packet_type as u8);
            writer.write_u8(self.packet_count);
        }

        if layout.net_cl_version {
            writer.write_u32(self.network_version);
            writer.write_bits(self.network_features as u64, 16);
        }

        if Self::carries_cookie(self.packet_type) {
            writer.write_bit(self.secret_id != 0);
            writer.write_bits(self.timestamp.to_bits(), 64);
            for byte in &self.cookie {
                writer.write_u8(*byte);
            }
        }

        for byte in &self.random_data {
            writer.write_u8(*byte);
        }
    }
}

/// Writes a minimal restart-handshake request: handshake bit + restart bit
/// (`SendRestartHandshakeRequest` in the engine).
pub fn write_restart_handshake_request(writer: &mut BitWriter, layout: HandshakeLayout) {
    writer.write_bits(0, layout.magic_header_bits);
    writer.write_bit(true); // bHandshakePacket
    writer.write_bit(true); // bRestartHandshake
}

/// The pinned stateless-connect prefix from the 28.30 captures: 40 bits of
/// flags/unidentified fields followed by the 4-byte cookie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handshake {
    /// Bits 0-39 verbatim (bit 0 = handshake marker, bits 6-7 = stage).
    pub prefix: u64,
    /// The 4-byte cookie at bit 40.
    pub cookie: u32,
}

impl Handshake {
    pub const PREFIX_BITS: usize = 40;
    pub const COOKIE_BITS: usize = 32;

    pub fn read(reader: &mut BitReader<'_>) -> Result<Self, BitError> {
        let prefix = reader.read_bits(Self::PREFIX_BITS)?;
        if prefix & 1 == 0 {
            return Err(BitError::Malformed); // not a handshake packet
        }
        let cookie = reader.read_bits(Self::COOKIE_BITS)? as u32;
        Ok(Self { prefix, cookie })
    }

    pub fn write(&self, writer: &mut BitWriter) {
        writer.write_bits(self.prefix, Self::PREFIX_BITS);
        writer.write_bits(self.cookie as u64, Self::COOKIE_BITS);
    }

    /// The stage bits (6-7 of the first byte).
    pub fn stage(&self) -> u8 {
        StatelessFlags(self.prefix as u8).stage()
    }

    /// The cookie as the bytes that appear on the wire.
    pub fn cookie_bytes(&self) -> [u8; 4] {
        self.cookie.to_le_bytes()
    }
}

/// Bit offset of the handshake cookie observed on 28.30
/// (`captures/chapter5-handshake.log`). It is the only 4-byte value echoed
/// through challenge, answer and ack, and it is identical across sessions -
/// Erbium derives it deterministically.
pub const HANDSHAKE_COOKIE_BIT_OFFSET: usize = 40;
pub const HANDSHAKE_COOKIE_LEN: usize = 4;

/// Reads the handshake cookie at [`HANDSHAKE_COOKIE_BIT_OFFSET`]. The fields
/// before it are not identified yet, so they are skipped; a full handshake
/// decoder replaces this once they are.
pub fn read_handshake_cookie(reader: &mut BitReader<'_>) -> Result<Vec<u8>, BitError> {
    Ok(Handshake::read(reader)?.cookie_bytes().to_vec())
}

/// One bunch: header plus opaque payload bits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bunch {
    pub header: BunchHeader,
    pub payload: Vec<u8>,
    pub payload_bits: usize,
}

impl Bunch {
    /// Reads the header and consumes everything up to the packet end as payload.
    /// Valid for the last (or only) bunch of a datagram; earlier bunches carry
    /// an explicit payload length that is build-specific.
    pub fn read(reader: &mut BitReader<'_>) -> Result<Self, BitError> {
        let header = BunchHeader::read(reader)?;
        let payload_bits = reader.bits_left();
        let mut payload = vec![0u8; payload_bits.div_ceil(8)];
        for i in 0..payload_bits {
            if reader.read_bit()? {
                payload[i / 8] |= 1 << (i % 8);
            }
        }
        Ok(Self { header, payload, payload_bits })
    }

    pub fn write(&self, writer: &mut BitWriter) {
        self.header.write(writer);
        for i in 0..self.payload_bits {
            let bit = (self.payload[i / 8] >> (i % 8)) & 1 == 1;
            writer.write_bit(bit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_packet_round_trip() {
        let movement = MovePacket { position: [12.5, -3.0, 88.25], yaw: 16384 };

        let mut writer = BitWriter::new();
        movement.write(&mut writer);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(MovePacket::read(&mut reader).unwrap(), movement);
    }

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn captured_chapter5_client_hello_decodes() {
        // The 25-byte probe from captures/chapter5-handshake.log.
        let hello = hex("01000000000000000000000000000000000000000000000004");

        let mut reader = BitReader::from_packet(&hello).unwrap();
        let parsed = ClientHello::read(&mut reader).unwrap();
        assert!(!parsed.restart);
        assert_eq!(parsed.filler_bits, 191);

        // Re-encoding reproduces the packet's payload bits (the last byte of
        // the original also carries the terminator, so compare bit by bit).
        let mut writer = BitWriter::new();
        parsed.write(&mut writer);
        let (bytes, bits) = writer.into_bits();
        let original_len = reader_bits(&hello);
        assert_eq!(bits, original_len);
        for i in 0..bits {
            assert_eq!((bytes[i / 8] >> (i % 8)) & 1, (hello[i / 8] >> (i % 8)) & 1, "bit {i}");
        }
    }

    fn reader_bits(data: &[u8]) -> usize {
        let last = *data.last().unwrap();
        data.len() * 8 - last.leading_zeros() as usize - 1
    }

    #[test]
    fn captured_chapter5_no_echo_beyond_the_cookie() {
        // Answer vs ack in one session: past the cookie region the longest
        // shared run is a dozen bits, i.e. no other field is echoed. So the
        // 4-byte value at bit 40 is the only echoed cookie.
        let answer = hex("471a20000888c92e3b070000000000000000000000000000000000000000000000000000000000c097e20a2152806a1b");
        let ack = hex("471a20300888c92e3b0f0068cce9127ed0008a975d0b");
        let (_, _, len) = longest_common_bits_from(&answer, &ack, 100);
        assert!(len < 16, "unexpected echoed field of {len} bits");

        let answer = hex("471a20000888c92e3b070000000000000000000000000000000000000000000000000000000000f02b4507184d863816");
        let ack = hex("471a20300888c92e3b0f0050a3d90264d07a55f33a6fbba90e");
        let (_, _, len) = longest_common_bits_from(&answer, &ack, 100);
        assert!(len < 16, "unexpected echoed field of {len} bits");
    }

    #[test]
    fn control_messages_round_trip() {
        let messages = [
            ControlMessage::Hello {
                network_version: 1,
                engine_version: 28_30,
                remote_id: "Joester".into(),
                features: 0,
            },
            ControlMessage::Challenge { challenge: "AB12CD34".into() },
            ControlMessage::Welcome {
                map: "/Game/Athena/Maps/Athena_Main.Athena_Main".into(),
                game: "Fortnite".into(),
                redirect: String::new(),
            },
            ControlMessage::Netspeed { speed: 1_000_000 },
            ControlMessage::Login {
                token: "lawinstokenlol".into(),
                payload: "eyJhbGciOi".into(),
                account: UniqueNetIdRepl { id_type: FName { index: 1, number: 0 }, contents: "Joester".into() },
                platform: "WIN".into(),
            },
            ControlMessage::Join,
            ControlMessage::Failure { reason: "nope".into() },
        ];

        for message in messages {
            let mut writer = BitWriter::new();
            message.write(&mut writer);
            let data = writer.finish();

            let mut reader = BitReader::from_packet(&data).unwrap();
            assert_eq!(ControlMessage::read(&mut reader).unwrap(), message);
        }

        // The type byte is the first value, matching the engine table.
        let mut writer = BitWriter::new();
        ControlMessage::Join.write(&mut writer);
        let (bytes, _) = writer.into_bits();
        assert_eq!(bytes[0], ControlMessageType::Join as u8);
    }

    #[test]
    fn restart_handshake_request_is_two_bits() {
        let layout = HandshakeLayout { magic_header_bits: 0, ..HandshakeLayout::default() };
        let mut writer = BitWriter::new();
        write_restart_handshake_request(&mut writer, layout);
        let (bytes, bits) = writer.into_bits();
        assert_eq!(bits, 2);
        assert_eq!(bytes, [0b11]);
    }

    #[test]
    fn captured_real_client_response_decodes() {
        // From captures/real-client-full-2.log: the client's stateless packet.
        let packet = hex("471a20000888c92e3b0700000000000000000000000000000000000000000000000000000000007064b138f07465db");

        let layout = HandshakeLayout {
            magic_header_bits: 4,
            session_client_id: true,
            randomized: true,
            net_cl_version: true,
        };

        let mut reader = BitReader::from_packet(&packet).unwrap();
        let decoded = StatelessPacket::read(&mut reader, layout).unwrap();

        assert_eq!(decoded.min_version, 3);
        assert_eq!(decoded.version, 4);
        assert_eq!(decoded.packet_type, HandshakePacketType::InitialPacket);
        assert_eq!(decoded.network_version, 0xe765d931);
        assert!(!decoded.restart);
    }

    #[test]
    fn captured_chapter5_hello_parses_as_initial_packet() {
        // Real 28.30 hello: three flag bits then zero filler.
        let hello = hex("01000000000000000000000000000000000000000000000004");

        // This build's initial packet carries no version fields (they arrive
        // with later packets), so only the flag bits are enabled.
        let minimal = HandshakeLayout {
            magic_header_bits: 0,
            session_client_id: false,
            randomized: false,
            net_cl_version: false,
        };

        let mut reader = BitReader::from_packet(&hello).unwrap();
        let packet = StatelessPacket::read(&mut reader, minimal).unwrap();
        assert_eq!(packet.packet_type, HandshakePacketType::InitialPacket);
        assert!(!packet.restart);
        // The rest of the packet is anti-amplification filler.
        assert_eq!(packet.random_data.len(), 24);
        assert!(packet.random_data.iter().all(|byte| *byte == 0));
    }

    #[test]
    fn probe_real_client_handshake_layout() {
        // A real 28.30 client response captured by the Rust server
        // (capture-real-client.log).
        let answer = hex("471a20000888c92e3b070000000000000000000000000000000000000000000000000000000000209f0e26c25781f04015");

        // Scan every bit offset for a plausible elapsed-time double: the
        // engine writes the timestamp as a raw 64-bit double. None exists in
        // this packet, so it is not a challenge response.
        let mut found = Vec::new();
        for offset in 0..(answer.len() * 8 - 64) {
            let mut reader = BitReader::from_packet(&answer).unwrap();
            let _ = reader.read_bits(offset);
            let value = f64::from_bits(reader.read_bits(64).unwrap_or(0));
            if value.is_finite() && value > 1.0 && value < 1.0e6 {
                found.push((offset, value));
            }
        }
        assert!(found.is_empty(), "unexpected timestamp doubles: {found:?}");
    }

    #[test]
    fn captured_chapter5_challenge_does_not_fit_epic_layout() {
        // The Erbium challenge (21 bytes) cannot be an engine challenge: the
        // full layout needs header bits + secret + double + 20-byte cookie.
        let challenge = hex("071e18200088c92e3b0f00189b6dd2647be7b5a60d");

        // With session/client ids enabled the handshake bit is not where the
        // layout expects it.
        let mut reader = BitReader::from_packet(&challenge).unwrap();
        assert_eq!(StatelessPacket::read(&mut reader, HandshakeLayout::default()), Err(BitError::Malformed));

        // With just the later gates it reinterprets the bytes as a garbage
        // VersionUpgrade packet (min=129, net version 3417465344, no cookie) -
        // or fails outright, depending on the layout.
        let no_ids = HandshakeLayout { session_client_id: false, ..HandshakeLayout::default() };
        let mut reader = BitReader::from_packet(&challenge).unwrap();
        match StatelessPacket::read(&mut reader, no_ids) {
            Err(_) => {}
            Ok(packet) => {
                assert_ne!(packet.packet_type, HandshakePacketType::Challenge);
                assert!(packet.cookie.is_empty());
            }
        }
    }

    #[test]
    fn captured_real_client_prefix_fields() {
        // From captures/real-client-1.log. The offset (handshake bit at 9,
        // min/cur/type/count at 11) is the best-fitting layout found by the
        // search in decode_capture: min=3, cur=4, type=InitialPacket (0),
        // network version hash 0xe765d931, constant across all 38 packets,
        // while the packet count advances per socket.
        let packet = hex("471a20000888c92e3b070000000000000000000000000000000000000000000000000000000000209f0e26c25781f04015");
        let payload = Payload::new(&packet);

        assert!(payload.bit(9).unwrap()); // handshake bit
        assert_eq!(payload.u8(11).unwrap(), 3); // min supported handshake version
        assert_eq!(payload.u8(19).unwrap(), 4); // current handshake version
        assert_eq!(payload.u8(27).unwrap(), 0); // packet type: initial
        assert_eq!(payload.u32(43).unwrap(), 0xe765d931); // network version
    }

    #[test]
    fn stateless_packet_round_trips() {
        let layout = HandshakeLayout::default();
        let challenge = StatelessPacket {
            session_id: 1,
            client_id: 2,
            restart: false,
            min_version: 1,
            version: 3,
            packet_type: HandshakePacketType::Challenge,
            packet_count: 0,
            network_version: 31_573_682,
            network_features: 0,
            secret_id: 1,
            timestamp: 1234.5,
            cookie: (0u8..20).collect(),
            random_data: vec![3; 10],
        };

        let mut writer = BitWriter::new();
        challenge.write(&mut writer, layout);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(StatelessPacket::read(&mut reader, layout).unwrap(), challenge);

        // Packets without a cookie payload round trip too.
        let ack = StatelessPacket {
            packet_type: HandshakePacketType::Ack,
            cookie: (0u8..20).collect(),
            timestamp: -1.0,
            ..challenge
        };
        let mut writer = BitWriter::new();
        ack.write(&mut writer, layout);
        let data = writer.finish();
        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(StatelessPacket::read(&mut reader, layout).unwrap(), ack);

        let initial = StatelessPacket {
            packet_type: HandshakePacketType::InitialPacket,
            cookie: Vec::new(),
            timestamp: 0.0,
            secret_id: 0,
            ..ack
        };
        let mut writer = BitWriter::new();
        initial.write(&mut writer, layout);
        let data = writer.finish();
        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(StatelessPacket::read(&mut reader, layout).unwrap(), initial);
    }

    #[test]
    fn captured_chapter5_handshake_round_trips() {
        // Parsing and re-encoding the captured challenge reproduces its first
        // 72 bits exactly: 40-bit prefix + 4-byte cookie.
        let challenge = hex("071e18200088c92e3b0f00189b6dd2647be7b5a60d");

        let mut reader = BitReader::from_packet(&challenge).unwrap();
        let handshake = Handshake::read(&mut reader).unwrap();
        assert_eq!(handshake.stage(), 0);
        assert_eq!(handshake.cookie_bytes(), [0x88, 0xc9, 0x2e, 0x3b]);

        let mut writer = BitWriter::new();
        handshake.write(&mut writer);
        let (bytes, bits) = writer.into_bits();
        assert_eq!(bits, 72);
        assert_eq!(bytes, challenge[..9]);
    }

    #[test]
    fn captured_chapter5_echoed_region() {
        // Challenge and answer share exactly one long bit run: 39 bits from
        // bit 36 (the stable field plus guard bits) - identical in both
        // captured sessions. The timestamp is not echoed byte-aligned.
        let challenge = hex("071e18200088c92e3b0f00189b6dd2647be7b5a60d");
        let answer = hex("471a20000888c92e3b070000000000000000000000000000000000000000000000000000000000c097e20a2152806a1b");
        assert_eq!(longest_common_bits(&challenge, &answer), (36, 36, 39));

        let challenge = hex("071e18200088c92e3b0f0040e9dac36fac7989aec62b0f5e54070309");
        let answer = hex("471a20000888c92e3b070000000000000000000000000000000000000000000000000000000000f02b4507184d863816");
        assert_eq!(longest_common_bits(&challenge, &answer), (36, 36, 39));
    }

    #[test]
    fn captured_chapter5_stage_progression() {
        // captures/chapter5-replay-session.log
        let hello = hex("01000000000000000000000000000000000000000000000004");
        let challenge = hex("071e18200088c92e3b0f00189b6dd2647be7b5a60d");
        let answer = hex("471a20000888c92e3b07000000000000000000000000000000000000000000000000000000000090fdcab21525160a16");
        let next_stage = hex("871a20000888c92e3b070000000000000000000000000000000000000000000000000000000000f0d0b68ec5f66aa8805e14");

        let flags = |data: &[u8]| StatelessFlags(data[0]);
        assert!(flags(&hello).is_handshake());
        assert_eq!(flags(&challenge).raw() & 0x3F, flags(&answer).raw() & 0x3F);

        // Bits 6-7 carry a 2-bit stage value: 0 challenge, 1 answer, 2 next.
        assert_eq!(flags(&challenge).stage(), 0);
        assert_eq!(flags(&answer).stage(), 1);
        assert_eq!(flags(&next_stage).stage(), 2);

        // Except for the stage bits, the next stage reuses the answer's
        // payload up to byte 39; the tail differs.
        assert_eq!(&next_stage[1..39], &answer[1..39]);
        assert_ne!(&next_stage[39..], &answer[39..]);
    }

    #[test]
    fn handshake_replay_parses_capture() {
        let capture = "\
127.0.0.1:64171 25 01000000000000000000000000000000000000000000000004
reply 21 071e18200088c92e3b0f00189b6dd2647be7b5a60d
127.0.0.1:58720 48 471a20000888c92e3b070000000000000000000000000000000000000000000000000000000000c097e20a2152806a1b
reply 22 471a20300888c92e3b0f0068cce9127ed0008a975d0b
";
        let replay = HandshakeReplay::from_capture(capture).unwrap();
        assert_eq!(replay.replies.len(), 2);
        assert_eq!(replay.reply(0).unwrap().len(), 21);
        assert_eq!(replay.reply(1).unwrap().len(), 22);
        assert_eq!(replay.reply(2), None);

        assert!(HandshakeReplay::is_hello(&hex(
            "01000000000000000000000000000000000000000000000004"
        )));
        assert!(!HandshakeReplay::is_hello(replay.reply(0).unwrap()));
    }

    #[test]
    fn captured_chapter5_handshake_stable_field() {
        // Two independent sessions from captures/chapter5-handshake.log.
        let challenge_1 = hex("071e18200088c92e3b0f00189b6dd2647be7b5a60d");
        let challenge_2 = hex("071e18200088c92e3b0f0040e9dac36fac7989aec62b0f5e54070309");
        let answer_1 = hex("471a20000888c92e3b070000000000000000000000000000000000000000000000000000000000c097e20a2152806a1b");
        let answer_2 = hex("471a20000888c92e3b070000000000000000000000000000000000000000000000000000000000f02b4507184d863816");

        let field = |data: &[u8]| {
            let mut reader = BitReader::from_packet(data).unwrap();
            read_handshake_cookie(&mut reader).unwrap()
        };

        // The 4-byte field at bit 40 is identical across sessions...
        let stable = field(&challenge_1);
        assert_eq!(stable, [0x88, 0xc9, 0x2e, 0x3b]);
        assert_eq!(field(&challenge_2), stable);
        assert_eq!(field(&answer_1), stable);
        assert_eq!(field(&answer_2), stable);

        // ...while the per-session data lives in the tail.
        assert_ne!(challenge_1[12..], challenge_2[12..]);
        assert_ne!(answer_1[40..], answer_2[40..]);
    }

    #[test]
    fn sequence_wraps() {
        let a = SequenceNumber(65534);
        let b = SequenceNumber(65535);
        let c = SequenceNumber(0);
        let d = SequenceNumber(1);

        assert!(b.is_newer_than(a));
        assert!(c.is_newer_than(b));
        assert!(d.is_newer_than(c));
        assert!(!a.is_newer_than(b));
        assert_eq!(c.distance(b), 1);
    }

    #[test]
    fn ack_history_tracks_recent_packets() {
        let mut history = AckHistory::default();
        let seq = |n: u16| SequenceNumber(n);

        assert!(history.is_acked(seq(0))); // ack itself is always acked
        assert!(history.add(seq(5)));
        assert!(!history.add(seq(5))); // duplicate
        assert!(history.add(seq(3))); // out of order, older than ack
        assert!(history.is_acked(seq(5)));
        assert!(history.is_acked(seq(3)));
        assert!(!history.is_acked(seq(4)));
        assert!(!history.is_acked(seq(2)));

        assert!(history.add(seq(40))); // big jump
        assert!(history.is_acked(seq(40)));
        assert!(!history.is_acked(seq(5))); // fell out of the 32 window
    }

    #[test]
    fn bunch_header_round_trip() {        let header = BunchHeader {
            control: true,
            open: true,
            close: false,
            reliable: true,
            channel: 5,
            has_package_map_exports: true,
            has_must_be_mapped_guids: false,
            ..Default::default()
        };

        let mut writer = BitWriter::new();
        header.write(&mut writer);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(BunchHeader::read(&mut reader).unwrap(), header);
    }

        #[test]
    fn packet_header_round_trip() {
        let header = PacketHeader {
            sequence: 42,
            acked_sequence: 41,
            history: vec![0b101, 0xff],
            packet_info: Some(PacketInfo { jitter_clock_ms: 1234, server_frame_time: Some(16) }),
        };

        let mut writer = BitWriter::new();
        header.write(&mut writer);
        let data = writer.finish();

        // As the client reads it: the frame-time byte is present.
        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(PacketHeader::read_from_server(&mut reader).unwrap(), header);

        // As the server reads a client packet: no frame-time byte is consumed.
        let mut reader = BitReader::from_packet(&data).unwrap();
        let parsed = PacketHeader::read(&mut reader).unwrap();
        assert_eq!(parsed.packet_info.unwrap().server_frame_time, None);

        // Seq is packed at bit 18, acked seq at bit 4, word count at bit 0.
        assert_eq!(PacketHeader::SEQ_SHIFT, 18);
        assert_eq!(PacketHeader::ACK_SEQ_SHIFT, 4);
    }
    #[test]
    fn handshake_round_trip() {
        let format = HandshakeFormat::default();

        let mut payload = BitWriter::new();
        payload.write_u32(28_30);
        payload.write_string("win64");

        let mut writer = BitWriter::new();
        write_handshake(&mut writer, HandshakeKind::Hello, &payload, format);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        let message = read_handshake(&mut reader, format).unwrap();
        assert_eq!(message.kind, HandshakeKind::Hello);

        let mut payload_reader = BitReader::from_bits(&message.payload, message.payload_bits).unwrap();
        assert_eq!(payload_reader.read_u32().unwrap(), 28_30);
        assert_eq!(payload_reader.read_string().unwrap(), "win64");
    }

    #[test]
    fn bunch_round_trip() {
        let bunch = Bunch {
            header: BunchHeader {
                control: true,
                open: false,
                close: false,
                reliable: true,
                channel: 3,
                has_package_map_exports: false,
                has_must_be_mapped_guids: false,
                ..Default::default()
            },
            payload: vec![0b1010_0110, 0b0000_0011],
            payload_bits: 13,
        };

        let mut writer = BitWriter::new();
        bunch.write(&mut writer);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(Bunch::read(&mut reader).unwrap(), bunch);
    }
    #[test]
    fn stateless_packet_negotiates_layout_by_size() {
        // A full current-format challenge parses with the Current layout.
        let challenge = StatelessPacket {
            session_id: 0,
            client_id: 0,
            restart: false,
            min_version: 3,
            version: 4,
            packet_type: HandshakePacketType::Challenge,
            packet_count: 0,
            network_version: 0xe765d931,
            network_features: 0,
            secret_id: 1,
            timestamp: 1234.5,
            cookie: vec![9; StatelessPacket::COOKIE_LEN],
            random_data: Vec::new(),
        };
        let mut writer = BitWriter::new();
        challenge.write(&mut writer, HandshakeLayout::candidates()[0]);
        writer.write_bits(0, 64); // random-data padding to the engine size
        let (parsed, layout) = parse_stateless_packet(&writer.finish()).unwrap();
        assert_eq!(layout, HandshakeLayout::candidates()[0]);
        assert_eq!(parsed.packet_type, HandshakePacketType::Challenge);

        // A flags-only packet negotiates down to the Original layout.
        let mut writer = BitWriter::new();
        writer.write_bit(true); // handshake
        writer.write_bit(false); // restart
        writer.write_bits(0, 297); // filler to the original handshake size
        let (parsed, layout) = parse_stateless_packet(&writer.finish()).unwrap();
        assert_eq!(layout, HandshakeLayout::candidates()[2]);
        assert_eq!(parsed.packet_type, HandshakePacketType::InitialPacket);
    }

    #[test]
    fn cookie_matches_engine_algorithm() {
        let secret = [7u8; SECRET_BYTE_SIZE];

        let cookie = generate_cookie(&secret, 1234.5, "127.0.0.1:7777");
        assert_eq!(cookie.len(), 20);
        assert_eq!(cookie, generate_cookie(&secret, 1234.5, "127.0.0.1:7777"));

        // Timestamp, address and secret all feed the HMAC.
        assert_ne!(cookie, generate_cookie(&secret, 1234.6, "127.0.0.1:7777"));
        assert_ne!(cookie, generate_cookie(&secret, 1234.5, "127.0.0.1:7778"));
        assert_ne!(cookie, generate_cookie(&[8u8; SECRET_BYTE_SIZE], 1234.5, "127.0.0.1:7777"));

        // FString layout: int32 length incl. NUL, bytes, NUL.
        assert_eq!(fstring_bytes("AB"), [3, 0, 0, 0, b'A', b'B', 0]);
    }
}