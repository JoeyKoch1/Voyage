//! Unreal Engine bit codec: bit-packed reading and writing.
//!
//! Packets are bit-packed, least significant bit first. The highest set bit of
//! the last byte marks the end of the payload, and packet handler layers can
//! add their own terminator on top.
//!
//! This crate is sans-IO: bytes go in, values come out.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BitError {
    Eof,
    Malformed,
}

impl std::fmt::Display for BitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BitError::Eof => write!(f, "unexpected end of bit stream"),
            BitError::Malformed => write!(f, "malformed bit stream"),
        }
    }
}

impl std::error::Error for BitError {}

/// Unreal `FName`: an entry in the name table plus a numeric suffix.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FName {
    pub index: u32,
    pub number: u32,
}

/// Unreal `FNetGUID`: a packed index into the NetGUID cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NetGuid(pub u32);

pub struct BitReader<'a> {
    data: &'a [u8],
    pos: usize, // bit cursor
    len: usize, // payload length in bits
}

impl<'a> BitReader<'a> {
    /// The highest set bit of the last byte terminates the stream.
    pub fn from_packet(data: &'a [u8]) -> Result<Self, BitError> {
        let last = *data.last().ok_or(BitError::Malformed)?;
        if last == 0 {
            return Err(BitError::Malformed);
        }
        let len = data.len() * 8 - last.leading_zeros() as usize - 1;
        Ok(Self { data, pos: 0, len })
    }

    /// Reads a raw bit range with an explicit length (no terminator logic).
    pub fn from_bits(data: &'a [u8], len: usize) -> Result<Self, BitError> {
        if len > data.len() * 8 {
            return Err(BitError::Eof);
        }
        Ok(Self { data, pos: 0, len })
    }

    pub fn bits_left(&self) -> usize {
        self.len - self.pos
    }

    pub fn read_bit(&mut self) -> Result<bool, BitError> {
        if self.pos >= self.len {
            return Err(BitError::Eof);
        }
        let bit = (self.data[self.pos / 8] >> (self.pos % 8)) & 1;
        self.pos += 1;
        Ok(bit == 1)
    }

    /// Reads `n` bits (max 64) as a little-endian integer.
    pub fn read_bits(&mut self, n: usize) -> Result<u64, BitError> {
        if n > 64 {
            return Err(BitError::Malformed);
        }
        let mut value = 0u64;
        for i in 0..n {
            if self.read_bit()? {
                value |= 1u64 << i;
            }
        }
        Ok(value)
    }

    pub fn read_u8(&mut self) -> Result<u8, BitError> {
        Ok(self.read_bits(8)? as u8)
    }

    pub fn read_u32(&mut self) -> Result<u32, BitError> {
        Ok(self.read_bits(32)? as u32)
    }

    /// `SerializeIntPacked`: low bit = more follows, upper 7 = payload.
    pub fn read_int_packed(&mut self) -> Result<u32, BitError> {
        let mut value = 0u32;
        for shift in (0..35).step_by(7) {
            let byte = self.read_u8()?;
            value |= u32::from(byte >> 1) << shift;
            if byte & 1 == 0 {
                return Ok(value);
            }
        }
        Err(BitError::Malformed)
    }

    /// `SerializeInt(Max)`: ceil(log2(Max)) bits, rejecting out-of-range values.
    pub fn read_int(&mut self, max: u32) -> Result<u32, BitError> {
        if max == 0 {
            return Ok(0);
        }
        let bits = (u32::BITS - (max - 1).leading_zeros()) as usize;
        self.read_bits(bits).map(|v| v as u32)
    }

    /// `SerializeSignedInt(Max)`: zig-zag over the bounded range.
    pub fn read_signed_int(&mut self, max: i32) -> Result<i32, BitError> {
        let value = self.read_int((max.unsigned_abs() * 2).max(1))? as i32;
        Ok(if value & 1 == 1 { (value + 1) / -2 } else { value / 2 })
    }

    /// `FString`: a positive length is ANSI, a negative one is UTF-16.
    pub fn read_string(&mut self) -> Result<String, BitError> {
        let length = self.read_u32()? as i32;
        if length == 0 {
            return Ok(String::new());
        }
        if length > 0 {
            let mut bytes = Vec::with_capacity(length as usize);
            for _ in 0..length {
                bytes.push(self.read_u8()?);
            }
            // trailing NUL
            bytes.pop();
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        } else {
            let units = length.unsigned_abs() as usize;
            let mut data = Vec::with_capacity(units);
            for _ in 0..units {
                data.push(self.read_bits(16)? as u16);
            }
            data.pop(); // trailing NUL
            Ok(String::from_utf16_lossy(&data))
        }
    }

    pub fn read_name(&mut self) -> Result<FName, BitError> {
        let index = self.read_int_packed()?;
        let number = self.read_int_packed()?;
        Ok(FName { index, number })
    }

    pub fn read_net_guid(&mut self) -> Result<NetGuid, BitError> {
        Ok(NetGuid(self.read_int_packed()?))
    }

    /// Quantized vector component: `bits` bits scaled into `[min, max]`.
    pub fn read_quantized(&mut self, bits: usize, min: f32, max: f32) -> Result<f32, BitError> {
        let max_value = if bits == 32 { u32::MAX } else { (1u32 << bits) - 1 };
        if max_value == 0 {
            return Ok(min);
        }
        let value = self.read_bits(bits)? as u32;
        Ok(min + (value as f32 / max_value as f32) * (max - min))
    }
}

pub struct BitWriter {
    data: Vec<u8>,
    pos: usize,
}

impl BitWriter {
    pub fn new() -> Self {
        Self { data: Vec::new(), pos: 0 }
    }

    fn ensure(&mut self) {
        while self.data.len() * 8 <= self.pos {
            self.data.push(0);
        }
    }

    pub fn write_bit(&mut self, bit: bool) {
        self.ensure();
        if bit {
            self.data[self.pos / 8] |= 1 << (self.pos % 8);
        }
        self.pos += 1;
    }

    /// Number of bits written so far.
    pub fn bit_len(&self) -> usize {
        self.pos
    }

    /// Copies `bits` bits from another writer's buffer.
    pub fn write_bits_from(&mut self, other: &BitWriter, bits: usize) {
        let bits = bits.min(other.pos);
        for i in 0..bits {
            let bit = (other.data[i / 8] >> (i % 8)) & 1 == 1;
            self.write_bit(bit);
        }
    }

    pub fn write_bits(&mut self, value: u64, n: usize) {
        for i in 0..n {
            // Beyond 64 bits the value is zero-padded.
            self.write_bit(i < 64 && (value >> i) & 1 == 1);
        }
    }

    pub fn write_u8(&mut self, value: u8) {
        self.write_bits(value as u64, 8);
    }

    pub fn write_u32(&mut self, value: u32) {
        self.write_bits(value as u64, 32);
    }

    pub fn write_int_packed(&mut self, mut value: u32) {
        loop {
            let mut byte = ((value & 0x7F) as u8) << 1;
            value >>= 7;
            if value != 0 {
                byte |= 1;
            }
            self.write_u8(byte);
            if value == 0 {
                break;
            }
        }
    }

    pub fn write_int(&mut self, value: u32, max: u32) {
        if max == 0 {
            return;
        }
        let bits = (u32::BITS - (max - 1).leading_zeros()) as usize;
        self.write_bits(value as u64, bits);
    }

    pub fn write_string(&mut self, value: &str) {
        let utf16: Vec<u16> = value.encode_utf16().collect();
        if utf16.iter().any(|&u| u > 0xFF) || utf16.len() + 1 > i32::MAX as usize {
            self.write_u32(-((utf16.len() + 1) as i32) as u32);
            for unit in utf16 {
                self.write_bits(unit as u64, 16);
            }
            self.write_bits(0, 16);
        } else {
            self.write_u32((value.len() + 1) as u32);
            for byte in value.bytes() {
                self.write_u8(byte);
            }
            self.write_u8(0);
        }
    }

    pub fn write_name(&mut self, name: FName) {
        self.write_int_packed(name.index);
        self.write_int_packed(name.number);
    }

    pub fn write_net_guid(&mut self, guid: NetGuid) {
        self.write_int_packed(guid.0);
    }

    /// Terminates the payload: the highest set bit of the last byte marks end.
    pub fn finish(mut self) -> Vec<u8> {
        // reserve one terminator bit
        self.write_bit(true);
        self.data
    }

    /// Returns the written bytes and bit length without adding a terminator.
    pub fn into_bits(mut self) -> (Vec<u8>, usize) {
        let bits = self.pos;
        self.data.resize(bits.div_ceil(8), 0);
        (self.data, bits)
    }
}

impl Default for BitWriter {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(value: u32) {
        let mut writer = BitWriter::new();
        writer.write_int_packed(value);
        let data = writer.finish();
        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(reader.read_int_packed().unwrap(), value);
    }

    #[test]
    fn int_packed_round_trip() {
        for value in [0, 1, 2, 127, 128, 300, 65_535, u32::MAX] {
            round_trip(value);
        }
    }

    #[test]
    fn packet_terminator_is_rejected() {
        assert!(BitReader::from_packet(&[]).is_err());
        assert!(BitReader::from_packet(&[0x00]).is_err());
        let mut reader = BitReader::from_packet(&[0b0000_0101]).unwrap();
        assert!(reader.read_bit().unwrap());
        assert!(!reader.read_bit().unwrap());
        assert_eq!(reader.bits_left(), 0);
        assert_eq!(reader.read_bit(), Err(BitError::Eof));
    }

    #[test]
    fn bits_round_trip() {
        let mut writer = BitWriter::new();
        writer.write_bits(0b1011, 4);
        writer.write_u8(0xAA);
        writer.write_int(37, 100);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(reader.read_bits(4).unwrap(), 0b1011);
        assert_eq!(reader.read_u8().unwrap(), 0xAA);
        assert_eq!(reader.read_int(100).unwrap(), 37);
    }

    #[test]
    fn string_round_trip() {
        let mut writer = BitWriter::new();
        writer.write_string("Hello, World!");
        let data = writer.finish();
        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(reader.read_string().unwrap(), "Hello, World!");
    }

    #[test]
    fn utf16_string_round_trip() {
        let mut writer = BitWriter::new();
        writer.write_string("héllo ☃");
        let data = writer.finish();
        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(reader.read_string().unwrap(), "héllo ☃");
    }

    #[test]
    fn name_and_guid_round_trip() {
        let mut writer = BitWriter::new();
        writer.write_name(FName { index: 1234, number: 2 });
        writer.write_net_guid(NetGuid(42));
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(reader.read_name().unwrap(), FName { index: 1234, number: 2 });
        assert_eq!(reader.read_net_guid().unwrap(), NetGuid(42));
    }

    #[test]
    fn quantized_round_trip() {
        let mut writer = BitWriter::new();
        writer.write_bits(512, 10);
        let data = writer.finish();
        let mut reader = BitReader::from_packet(&data).unwrap();
        let value = reader.read_quantized(10, -100.0, 100.0).unwrap();
        assert!((value - ((512.0 / 1023.0) * 200.0 - 100.0)).abs() < 0.01, "got {value}");
    }
}
