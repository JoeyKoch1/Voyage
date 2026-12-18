//! Unreal Engine replication primitives: property tags and their values.
//!
//! The property block format is stable across builds apart from a few
//! version gates, which are collected in [`PropertyTagFormat`] instead of
//! being guessed inline. Schema-driven property types land once the schema
//! exporter (Phase 0) has produced a dump.

pub use ue_bits::{FName, NetGuid};
use ue_bits::{BitError, BitReader, BitWriter};

/// Version gates for the property tag layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyTagFormat {
    /// Size and ArrayIndex are `SerializeIntPacked` instead of raw int32.
    pub packed_size: bool,
    /// Struct properties carry a FGuid after the struct name.
    pub struct_guid: bool,
}

impl Default for PropertyTagFormat {
    fn default() -> Self {
        Self { packed_size: true, struct_guid: true }
    }
}

/// Resolves FName indexes to strings (the package name table).
pub trait NameLookup {
    fn resolve(&self, index: u32) -> Option<&str>;
}

impl NameLookup for &[&str] {
    fn resolve(&self, index: u32) -> Option<&str> {
        self.get(index as usize).copied()
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct PropertyTag {
    pub name: FName,
    pub type_name: FName,
    pub size: u32,
    pub array_index: u32,
    pub struct_name: Option<FName>,
    pub struct_guid: Option<[u8; 16]>,
    pub enum_name: Option<FName>,
    pub inner_type: Option<FName>,
    pub value_type: Option<FName>,
    pub bool_value: Option<bool>,
}

impl PropertyTag {
    pub fn read(reader: &mut BitReader<'_>, format: PropertyTagFormat) -> Result<Option<Self>, BitError> {
        Self::read_with(reader, format, &NAME_STRINGS)
    }

    pub fn read_with(reader: &mut BitReader<'_>, format: PropertyTagFormat, names: &dyn NameLookup) -> Result<Option<Self>, BitError> {
        let name = reader.read_name()?;
        if name.index == 0 && name.number == 0 {
            return Ok(None); // None terminator
        }

        let type_name = reader.read_name()?;
        let size = if format.packed_size { reader.read_int_packed()? } else { reader.read_u32()? };
        let array_index = if format.packed_size { reader.read_int_packed()? } else { reader.read_u32()? };

        let mut tag = Self {
            name,
            type_name,
            size,
            array_index,
            ..Default::default()
        };

        let type_str = names.resolve(type_name.index);
        match type_str {
            Some("StructProperty") => {
                tag.struct_name = Some(reader.read_name()?);
                if format.struct_guid {
                    let mut guid = [0u8; 16];
                    for byte in guid.iter_mut() {
                        *byte = reader.read_u8()?;
                    }
                    tag.struct_guid = Some(guid);
                }
            }
            Some("BoolProperty") => {
                tag.bool_value = Some(reader.read_bit()?);
                tag.size = 0;
            }
            Some("ByteProperty") | Some("EnumProperty") => {
                tag.enum_name = Some(reader.read_name()?);
            }
            Some("ArrayProperty") | Some("SetProperty") | Some("OptionalProperty") => {
                tag.inner_type = Some(reader.read_name()?);
            }
            Some("MapProperty") => {
                tag.inner_type = Some(reader.read_name()?);
                tag.value_type = Some(reader.read_name()?);
            }
            _ => {}
        }

        Ok(Some(tag))
    }

    pub fn write(&self, writer: &mut BitWriter, format: PropertyTagFormat) {
        self.write_with(writer, format, &NAME_STRINGS)
    }

    pub fn write_with(&self, writer: &mut BitWriter, format: PropertyTagFormat, names: &dyn NameLookup) {
        writer.write_name(self.name);
        writer.write_name(self.type_name);
        if format.packed_size {
            writer.write_int_packed(self.size);
            writer.write_int_packed(self.array_index);
        } else {
            writer.write_u32(self.size);
            writer.write_u32(self.array_index);
        }

        let type_str = names.resolve(self.type_name.index);
        match type_str {
            Some("StructProperty") => {
                writer.write_name(self.struct_name.unwrap_or_default());
                if format.struct_guid {
                    for byte in self.struct_guid.unwrap_or([0; 16]) {
                        writer.write_u8(byte);
                    }
                }
            }
            Some("BoolProperty") => {
                writer.write_bit(self.bool_value.unwrap_or(false));
            }
            Some("ByteProperty") | Some("EnumProperty") => {
                writer.write_name(self.enum_name.unwrap_or_default());
            }
            Some("ArrayProperty") | Some("SetProperty") | Some("OptionalProperty") => {
                writer.write_name(self.inner_type.unwrap_or_default());
            }
            Some("MapProperty") => {
                writer.write_name(self.inner_type.unwrap_or_default());
                writer.write_name(self.value_type.unwrap_or_default());
            }
            _ => {}
        }
    }

    /// A property block ends with a zero name.
    pub fn write_none(writer: &mut BitWriter) {
        writer.write_name(FName::default());
    }
}

/// A decoded property value for the types we can already handle without a
/// schema.
#[derive(Debug, Clone, PartialEq)]
pub enum PropertyValue {
    Int(u32),
    Float(f32),
    Bool(bool),
    Byte(u8),
    Name(FName),
    String(String),
    Object(NetGuid),
    Raw(Vec<u8>),
}

impl PropertyValue {
    pub fn read(reader: &mut BitReader<'_>, tag: &PropertyTag) -> Result<Self, BitError> {
        Self::read_with(reader, tag, &NAME_STRINGS)
    }

    /// Decodes the value that follows `tag`, bounded by `tag.size` where the
    /// type has a variable width.
    pub fn read_with(reader: &mut BitReader<'_>, tag: &PropertyTag, names: &dyn NameLookup) -> Result<Self, BitError> {
        let type_str = names.resolve(tag.type_name.index);
        match type_str {
            Some("IntProperty") => Ok(Self::Int(reader.read_u32()?)),
            Some("FloatProperty") => Ok(Self::Float(f32::from_bits(reader.read_u32()?))),
            Some("BoolProperty") => Ok(Self::Bool(tag.bool_value.unwrap_or(false))),
            Some("ByteProperty") => Ok(Self::Byte(reader.read_u8()?)),
            Some("NameProperty") => Ok(Self::Name(reader.read_name()?)),
            Some("StrProperty") => Ok(Self::String(reader.read_string()?)),
            Some("ObjectProperty") => Ok(Self::Object(reader.read_net_guid()?)),
            _ => {
                let mut bytes = Vec::with_capacity(tag.size as usize);
                for _ in 0..tag.size {
                    bytes.push(reader.read_u8()?);
                }
                Ok(Self::Raw(bytes))
            }
        }
    }

    /// Encodes the value; the type is taken from the accompanying tag.
    pub fn write(&self, writer: &mut BitWriter) {
        match self {
            Self::Int(value) => writer.write_u32(*value),
            Self::Float(value) => writer.write_u32(value.to_bits()),
            Self::Bool(_) => {} // carried by the tag
            Self::Byte(value) => writer.write_u8(*value),
            Self::Name(name) => writer.write_name(*name),
            Self::String(text) => writer.write_string(text),
            Self::Object(guid) => writer.write_net_guid(*guid),
            Self::Raw(bytes) => {
                for byte in bytes {
                    writer.write_u8(*byte);
                }
            }
        }
    }
}

/// An ordered property block, terminated by a zero name.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PropertyBag {
    entries: Vec<(PropertyTag, PropertyValue)>,
}

impl PropertyBag {
    pub fn read(reader: &mut BitReader<'_>, format: PropertyTagFormat) -> Result<Self, BitError> {
        Self::read_with(reader, format, &NAME_STRINGS)
    }

    pub fn read_with(reader: &mut BitReader<'_>, format: PropertyTagFormat, names: &dyn NameLookup) -> Result<Self, BitError> {
        let mut entries = Vec::new();
        while let Some(tag) = PropertyTag::read_with(reader, format, names)? {
            let value = PropertyValue::read_with(reader, &tag, names)?;
            entries.push((tag, value));
        }
        Ok(Self { entries })
    }

    pub fn write(&self, writer: &mut BitWriter, format: PropertyTagFormat) {
        self.write_with(writer, format, &NAME_STRINGS)
    }

    pub fn write_with(&self, writer: &mut BitWriter, format: PropertyTagFormat, names: &dyn NameLookup) {
        for (tag, value) in &self.entries {
            tag.write_with(writer, format, names);
            value.write(writer);
        }
        PropertyTag::write_none(writer);
    }

    pub fn push(&mut self, tag: PropertyTag, value: PropertyValue) {
        self.entries.push((tag, value));
    }

    pub fn entries(&self) -> &[(PropertyTag, PropertyValue)] {
        &self.entries
    }

    pub fn entries_mut(&mut self) -> &mut Vec<(PropertyTag, PropertyValue)> {
        &mut self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, name: FName) -> Option<&PropertyValue> {
        self.entries
            .iter()
            .find(|(tag, _)| tag.name == name)
            .map(|(_, value)| value)
    }
}

/// Names are indices into the package name table; the entries this crate needs
/// to recognise are mapped here and the full table comes from the schema dump.
pub static NAME_STRINGS: &[&str] = &[
    "None",
    "IntProperty",
    "BoolProperty",
    "FloatProperty",
    "NameProperty",
    "StrProperty",
    "ObjectProperty",
    "StructProperty",
    "ByteProperty",
    "EnumProperty",
    "ArrayProperty",
    "SetProperty",
    "MapProperty",
    "OptionalProperty",
];

/// Flags carried by a NetGUID export.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ExportFlags {
    pub has_path: bool,
    pub no_load: bool,
    pub has_network_checksum: bool,
}

impl ExportFlags {
    const HAS_PATH: u8 = 1;
    const NO_LOAD: u8 = 2;
    const HAS_NETWORK_CHECKSUM: u8 = 4;

    pub fn read(reader: &mut BitReader<'_>) -> Result<Self, BitError> {
        let raw = reader.read_u8()?;
        Ok(Self {
            has_path: raw & Self::HAS_PATH != 0,
            no_load: raw & Self::NO_LOAD != 0,
            has_network_checksum: raw & Self::HAS_NETWORK_CHECKSUM != 0,
        })
    }

    pub fn write(&self, writer: &mut BitWriter) {
        let mut raw = 0u8;
        if self.has_path {
            raw |= Self::HAS_PATH;
        }
        if self.no_load {
            raw |= Self::NO_LOAD;
        }
        if self.has_network_checksum {
            raw |= Self::HAS_NETWORK_CHECKSUM;
        }
        writer.write_u8(raw);
    }
}

/// One NetGUID export: the guid plus what the client needs to resolve it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetExport {
    pub guid: NetGuid,
    pub path: Option<String>,
    pub no_load: bool,
    pub network_checksum: Option<u32>,
}

impl NetExport {
    pub fn read(reader: &mut BitReader<'_>) -> Result<Self, BitError> {
        let guid = reader.read_net_guid()?;
        let flags = ExportFlags::read(reader)?;
        let path = if flags.has_path {
            Some(reader.read_string()?)
        } else {
            None
        };
        let network_checksum = if flags.has_network_checksum {
            Some(reader.read_u32()?)
        } else {
            None
        };

        Ok(Self {
            guid,
            path,
            no_load: flags.no_load,
            network_checksum,
        })
    }

    pub fn write(&self, writer: &mut BitWriter) {
        writer.write_net_guid(self.guid);
        ExportFlags {
            has_path: self.path.is_some(),
            no_load: self.no_load,
            has_network_checksum: self.network_checksum.is_some(),
        }
        .write(writer);
        if let Some(path) = &self.path {
            writer.write_string(path);
        }
        if let Some(checksum) = self.network_checksum {
            writer.write_u32(checksum);
        }
    }
}

/// Maps NetGUIDs to object paths for the lifetime of a connection.
#[derive(Debug, Default)]
pub struct NetGuidCache {
    entries: std::collections::HashMap<u32, String>,
}

impl NetGuidCache {
    pub const NULL_GUID: NetGuid = NetGuid(0);

    /// Registers an export. Returns true when the guid is new.
    pub fn insert(&mut self, export: &NetExport) -> bool {
        if let Some(path) = &export.path {
            self.entries.insert(export.guid.0, path.clone()).is_none()
        } else {
            false
        }
    }

    pub fn lookup(&self, guid: NetGuid) -> Option<&str> {
        self.entries.get(&guid.0).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(index: u32) -> FName {
        FName { index, number: 0 }
    }

    #[test]
    fn property_tag_round_trip() {
        let format = PropertyTagFormat::default();
        let tag = PropertyTag {
            name: name(42),
            type_name: name(1), // IntProperty
            size: 4,
            array_index: 0,
            ..Default::default()
        };

        let mut writer = BitWriter::new();
        tag.write(&mut writer, format);
        PropertyTag::write_none(&mut writer);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        let parsed = PropertyTag::read(&mut reader, format).unwrap().unwrap();
        assert_eq!(parsed.name, tag.name);
        assert_eq!(parsed.type_name, tag.type_name);
        assert_eq!(parsed.size, 4);
        assert_eq!(PropertyTag::read(&mut reader, format).unwrap(), None);
    }

    #[test]
    fn property_block_with_values() {
        let format = PropertyTagFormat::default();
        let mut writer = BitWriter::new();

        let int_tag = PropertyTag { name: name(10), type_name: name(1), size: 4, ..Default::default() };
        int_tag.write(&mut writer, format);
        writer.write_u32(1234);

        let bool_tag = PropertyTag { name: name(11), type_name: name(2), bool_value: Some(true), ..Default::default() };
        bool_tag.write(&mut writer, format);

        let str_tag = PropertyTag { name: name(12), type_name: name(5), size: 0, ..Default::default() };
        str_tag.write(&mut writer, format);
        writer.write_string("hello");

        PropertyTag::write_none(&mut writer);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();

        let tag = PropertyTag::read(&mut reader, format).unwrap().unwrap();
        assert_eq!(PropertyValue::read(&mut reader, &tag).unwrap(), PropertyValue::Int(1234));

        let tag = PropertyTag::read(&mut reader, format).unwrap().unwrap();
        assert_eq!(PropertyValue::read(&mut reader, &tag).unwrap(), PropertyValue::Bool(true));

        let tag = PropertyTag::read(&mut reader, format).unwrap().unwrap();
        assert_eq!(PropertyValue::read(&mut reader, &tag).unwrap(), PropertyValue::String("hello".into()));

        assert_eq!(PropertyTag::read(&mut reader, format).unwrap(), None);
    }

    #[test]
    fn struct_tag_carries_guid() {
        let format = PropertyTagFormat::default();
        let mut writer = BitWriter::new();
        let tag = PropertyTag {
            name: name(7),
            type_name: name(7), // StructProperty
            size: 16,
            struct_name: Some(name(8)),
            struct_guid: Some([7; 16]),
            ..Default::default()
        };
        tag.write(&mut writer, format);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        let parsed = PropertyTag::read(&mut reader, format).unwrap().unwrap();
        assert_eq!(parsed.struct_name, Some(name(8)));
        assert_eq!(parsed.struct_guid, Some([7; 16]));
    }

    #[test]
    fn net_export_round_trip() {
        let export = NetExport {
            guid: NetGuid(1234),
            path: Some("/Game/Athena/PlayerPawn.PlayerPawn_C".into()),
            no_load: true,
            network_checksum: Some(0xDEADBEEF),
        };

        let mut writer = BitWriter::new();
        export.write(&mut writer);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(NetExport::read(&mut reader).unwrap(), export);
    }

    #[test]
    fn net_export_without_path() {
        let export = NetExport {
            guid: NetGuid(7),
            path: None,
            no_load: false,
            network_checksum: None,
        };

        let mut writer = BitWriter::new();
        export.write(&mut writer);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        assert_eq!(NetExport::read(&mut reader).unwrap(), export);
    }

    #[test]
    fn net_guid_cache_maps_exports() {
        let mut cache = NetGuidCache::default();
        assert!(cache.is_empty());
        assert_eq!(cache.lookup(NetGuidCache::NULL_GUID), None);

        let export = NetExport {
            guid: NetGuid(99),
            path: Some("/Game/Athena/GameState.GameState_C".into()),
            no_load: false,
            network_checksum: None,
        };
        assert!(cache.insert(&export));
        assert!(!cache.insert(&export)); // duplicate
        assert_eq!(cache.lookup(NetGuid(99)), Some("/Game/Athena/GameState.GameState_C"));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn property_bag_round_trip() {
        let format = PropertyTagFormat::default();
        let mut bag = PropertyBag::default();
        bag.push(
            PropertyTag { name: name(10), type_name: name(1), size: 4, ..Default::default() },
            PropertyValue::Int(100),
        );
        bag.push(
            PropertyTag { name: name(11), type_name: name(2), bool_value: Some(true), ..Default::default() },
            PropertyValue::Bool(true),
        );
        bag.push(
            PropertyTag { name: name(12), type_name: name(5), ..Default::default() },
            PropertyValue::String("Joester".into()),
        );
        bag.push(
            PropertyTag { name: name(13), type_name: name(6), ..Default::default() },
            PropertyValue::Object(NetGuid(7)),
        );

        let mut writer = BitWriter::new();
        bag.write(&mut writer, format);
        let data = writer.finish();

        let mut reader = BitReader::from_packet(&data).unwrap();
        let parsed = PropertyBag::read(&mut reader, format).unwrap();
        assert_eq!(parsed, bag);
        assert_eq!(parsed.len(), 4);
        assert_eq!(parsed.get(name(10)), Some(&PropertyValue::Int(100)));
        assert_eq!(parsed.get(name(13)), Some(&PropertyValue::Object(NetGuid(7))));
        assert_eq!(parsed.get(name(99)), None);
    }
}
