//! Schema pipeline: JSON class dump -> Rust types.
//!
//! The input JSON is produced by the Phase 0 exporter (a Dumper-7 SDK dump
//! reduced to what replication needs). The format is pinned here so the
//! exporter and this crate can evolve together.

use serde::{Deserialize, Serialize};

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RpcDirection {
    #[serde(rename = "client")]
    ClientToServer,
    #[serde(rename = "server")]
    ServerToClient,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropertySchema {
    pub name: String,
    #[serde(rename = "type")]
    pub type_name: String,
    #[serde(default)]
    pub array_dim: u32,
    #[serde(default)]
    pub struct_name: Option<String>,
    #[serde(default)]
    pub enum_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RpcSchema {
    pub name: String,
    pub direction: RpcDirection,
    #[serde(default)]
    pub reliable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassSchema {
    pub name: String,
    #[serde(default)]
    pub super_name: Option<String>,
    #[serde(default)]
    pub properties: Vec<PropertySchema>,
    #[serde(default)]
    pub rpcs: Vec<RpcSchema>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Schema {
    #[serde(default)]
    pub classes: Vec<ClassSchema>,
}

impl Schema {
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn class(&self, name: &str) -> Option<&ClassSchema> {
        self.classes.iter().find(|c| c.name == name)
    }

    /// All replicated properties, including inherited ones from super classes.
    pub fn flattened_properties(&self, name: &str) -> Vec<&PropertySchema> {
        let mut chain = Vec::new();
        let mut current = name.to_string();
        while let Some(class) = self.class(&current) {
            chain.push(class);
            match &class.super_name {
                Some(super_name) => current = super_name.clone(),
                None => break,
            }
        }

        let mut properties = Vec::new();
        for class in chain.iter().rev() {
            properties.extend(class.properties.iter());
        }
        properties
    }

    /// Renders a Rust struct for one class.
    pub fn render_class(&self, name: &str) -> Option<String> {
        let class = self.class(name)?;
        let mut out = String::new();
        if let Some(doc) = &class.super_name {
            out.push_str(&format!("/// Replicates `{}` (extends `{}`).\n", class.name, doc));
        } else {
            out.push_str(&format!("/// Replicates `{}`.\n", class.name));
        }
        out.push_str(&format!("#[derive(Default)]\npub struct {} {{\n", class.name));
        for (property, field) in self.unique_properties(name) {
            out.push_str(&format!(
                "    /// {} (array dim {})\n",
                property.type_name, property.array_dim
            ));
            let ty = rust_type(&property.type_name);
            if property.array_dim > 1 {
                out.push_str(&format!("    pub {}: [{}; {}],\n", field, ty, property.array_dim));
            } else {
                out.push_str(&format!("    pub {}: {},\n", field, ty));
            }
        }
        out.push_str("}\n");
        Some(out)
    }

    /// Properties with deduplicated Rust field names, in inheritance order
    /// (super class first). A redeclared property keeps its last declaration.
    pub fn unique_properties(&self, name: &str) -> Vec<(&PropertySchema, String)> {
        let mut seen = std::collections::HashSet::new();
        let mut properties: Vec<(&PropertySchema, String)> = Vec::new();
        for property in self.flattened_properties(name) {
            let field = rust_field_name(&property.name);
            if !seen.insert(field.clone()) {
                continue;
            }
            properties.push((property, field));
        }
        properties
    }

    /// Renders `impl <class> { pub fn to_property_bag(&self) -> PropertyBag }`
    /// using the real FName indexes from the names dump.
    pub fn render_property_bag(
        &self,
        name: &str,
        names: &std::collections::HashMap<String, u32>,
    ) -> Option<String> {
        let class = self.class(name)?;
        let mut out = String::new();
        out.push_str(&format!("impl {} {{\n", class.name));
        out.push_str("    /// Builds the replicated property block from this instance.\n");
        out.push_str("    pub fn to_property_bag(&self) -> ue_rep::PropertyBag {\n");
        out.push_str("        let mut bag = ue_rep::PropertyBag::default();\n");

        for (property, field) in self.unique_properties(name) {
            let Some(&field_index) = names.get(&property.name) else {
                continue;
            };

            let (value, type_name, size, extra) = match rust_type(&property.type_name) {
                "u32" => (format!("ue_rep::PropertyValue::Int(self.{field})"), "IntProperty", "4", String::new()),
                "f32" => (format!("ue_rep::PropertyValue::Float(self.{field})"), "FloatProperty", "4", String::new()),
                "bool" => (
                    format!("ue_rep::PropertyValue::Bool(self.{field})"),
                    "BoolProperty",
                    "0",
                    format!("bool_value: Some(self.{field}), "),
                ),
                "String" => (format!("ue_rep::PropertyValue::String(self.{field}.clone())"), "StrProperty", "0", String::new()),
                "FName" => (format!("ue_rep::PropertyValue::Name(self.{field})"), "NameProperty", "0", String::new()),
                "NetGuid" => (format!("ue_rep::PropertyValue::Object(self.{field})"), "ObjectProperty", "0", String::new()),
                _ => continue,
            };
            let Some(&type_index) = names.get(type_name) else {
                continue;
            };

            out.push_str(&format!(
                "        bag.push(\n            ue_rep::PropertyTag {{ name: ue_rep::FName {{ index: {field_index}, number: 0 }}, type_name: ue_rep::FName {{ index: {type_index}, number: 0 }}, size: {size}, {extra}..Default::default() }},\n            {value},\n        );\n"
            ));
        }

        out.push_str("        bag\n    }\n}\n");
        Some(out)
    }

    /// Parses every `*_classes.h` file under `dir` (a Dumper-7 style SDK dump)
    /// into the schema.
    pub fn parse_dumper_headers(dir: &Path) -> std::io::Result<Self> {
        let mut schema = Self::default();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(current) = stack.pop() {
            for entry in std::fs::read_dir(&current)? {
                let path = entry?.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.file_name().and_then(|n| n.to_str()).map_or(false, |n| n.ends_with("_classes.h")) {
                    let text = std::fs::read_to_string(&path)?;
                    schema.parse_dumper_text(&text);
                }
            }
        }
        Ok(schema)
    }

    /// Parses one Dumper-7 SDK header.
    ///
    /// ```text
    /// // Class FortniteGame.FortGameInstance
    /// // Size: 0xea8 (Inherited: 0x1c0)
    /// struct UFortGameInstance : UGameInstance {
    ///     bool bBattleRoyaleMatchmakingEnabled; // 0x4d8(0x01)
    /// };
    /// ```
    pub fn parse_dumper_text(&mut self, text: &str) {
        let mut current: Option<ClassSchema> = None;

        for line in text.lines() {
            let trimmed = line.trim();

            if let Some(rest) = trimmed.strip_prefix("// Class ") {
                if let Some(class) = current.take() {
                    self.classes.push(class);
                }
                let name = rest.rsplit('.').next().unwrap_or(rest).trim().to_string();
                current = Some(ClassSchema {
                    name,
                    super_name: None,
                    properties: Vec::new(),
                    rpcs: Vec::new(),
                });
                continue;
            }

            let Some(class) = current.as_mut() else { continue };

            if trimmed.starts_with("//") || trimmed.is_empty() {
                continue;
            }

            if trimmed.ends_with('{') && (trimmed.starts_with("struct ") || trimmed.starts_with("class ")) {
                let header = trimmed.trim_end_matches('{').trim();
                let mut parts = header.splitn(2, ':');
                let left = parts.next().unwrap_or_default().trim();
                let base = parts.next().map(|s| s.trim().trim_start_matches("public ").trim());

                // The comment name drops the U/A prefix; the declaration has it.
                let declared = left.split_whitespace().last().unwrap_or("");
                if !declared.is_empty() {
                    class.name = declared.to_string();
                }
                if let Some(base) = base {
                    if !base.is_empty() && base != "UObject" {
                        class.super_name = Some(base.to_string());
                    }
                }
                continue;
            }

            if trimmed == "};" {
                if let Some(class) = current.take() {
                    self.classes.push(class);
                }
                continue;
            }

            // Field or function line: `<decl>; // <comment>`
            let Some((decl, comment)) = trimmed.split_once("; //") else { continue };
            let decl = decl.trim();
            if decl.is_empty() || decl.starts_with("char pad_") || decl.starts_with("//") {
                continue;
            }

            // Native functions are dumped like `void Foo();` - they are not
            // replicated properties.
            if decl.contains('(') {
                let name = decl.split('(').next().unwrap_or(decl).split_whitespace().last().unwrap_or("").to_string();
                if !name.is_empty() {
                    class.rpcs.push(RpcSchema {
                        name,
                        direction: if comment.contains("Server") {
                            RpcDirection::ClientToServer
                        } else {
                            RpcDirection::ServerToClient
                        },
                        reliable: comment.contains("Reliable"),
                    });
                }
                continue;
            }

            let (field_decl, bitfield) = match decl.split_once(':') {
                Some((field, _bits)) => (field.trim(), true),
                None => (decl, false),
            };
            let name = field_decl.split_whitespace().last().unwrap_or("");
            let name = name.split('[').next().unwrap_or(name);
            if name.is_empty() {
                continue;
            }

            let (type_name, detail) = classify_dumper_type(field_decl, bitfield);
            class.properties.push(PropertySchema {
                name: name.to_string(),
                type_name: type_name.to_string(),
                array_dim: 1,
                struct_name: detail,
                enum_name: None,
            });
        }

        if let Some(class) = current.take() {
            self.classes.push(class);
        }
    }
}

/// Maps a dumped C++ field declaration to a replication type.
fn classify_dumper_type(decl: &str, bitfield: bool) -> (&'static str, Option<String>) {
    let decl = decl.trim();

    if bitfield || decl.starts_with("bool ") || decl.starts_with("uint8 ") && decl.contains("b") {
        return ("BoolProperty", None);
    }
    if decl.starts_with("uint8 ") || decl.starts_with("int8 ") || decl.starts_with("char ") {
        return ("ByteProperty", None);
    }
    if decl.starts_with("int32 ") || decl.starts_with("int ") || decl.starts_with("uint32 ") {
        return ("IntProperty", None);
    }
    if decl.starts_with("float ") || decl.starts_with("double ") {
        return ("FloatProperty", None);
    }
    if decl.starts_with("struct FString ") {
        return ("StrProperty", None);
    }
    if decl.starts_with("struct FName ") || decl.starts_with("struct FName") {
        return ("NameProperty", None);
    }

    if let Some(rest) = decl.strip_prefix("struct TArray<") {
        return ("ArrayProperty", Some(rest.trim_end_matches('>').trim().to_string()));
    }
    if let Some(rest) = decl.strip_prefix("struct TSet<") {
        return ("SetProperty", Some(rest.trim_end_matches('>').trim().to_string()));
    }
    if let Some(rest) = decl.strip_prefix("struct TMap<") {
        return ("MapProperty", Some(rest.trim_end_matches('>').trim().to_string()));
    }

    if let Some(star) = decl.find('*') {
        let target = decl[..star].trim().trim_start_matches("struct ").trim_start_matches("class ").trim();
        return ("ObjectProperty", Some(target.to_string()));
    }

    if let Some(rest) = decl.strip_prefix("struct ") {
        let type_name = rest.split_whitespace().next().unwrap_or(rest);
        return ("StructProperty", Some(type_name.to_string()));
    }

    ("RawProperty", None)
}

fn rust_type(type_name: &str) -> &'static str {    match type_name {
        "IntProperty" => "u32",
        "BoolProperty" => "bool",
        "FloatProperty" => "f32",
        "StrProperty" => "String",
        "NameProperty" => "FName",
        "ObjectProperty" => "NetGuid",
        _ => "Vec<u8>", // raw until the schema covers the type
    }
}

fn rust_field_name(name: &str) -> String {
    let mut out = String::new();
    let mut uppercase = false;
    for (i, c) in name.chars().enumerate() {
        if c == ' ' || c == '_' {
            uppercase = true;
            if !out.ends_with('_') && !out.is_empty() {
                out.push('_');
            }
            continue;
        }
        if uppercase || (i == 0) {
            out.extend(c.to_lowercase());
            uppercase = false;
        } else if c.is_uppercase() {
            out.push('_');
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    let trimmed = out.trim_matches('_').to_string();
    match trimmed.as_str() {
        "type" | "match" | "struct" | "enum" | "fn" | "loop" | "move" => format!("{trimmed}_"),
        _ => trimmed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
    {
      "classes": [
        {
          "name": "FortPlayerControllerAthena",
          "super_name": "FortPlayerController",
          "properties": [
            { "name": "MyFortPawn", "type": "ObjectProperty" },
            { "name": "bIsSpectator", "type": "BoolProperty" }
          ],
          "rpcs": [
            { "name": "ServerClientReady", "direction": "client", "reliable": true }
          ]
        },
        {
          "name": "FortPlayerController",
          "properties": [
            { "name": "PlayerState", "type": "ObjectProperty" },
            { "name": "TeamIndex", "type": "IntProperty", "array_dim": 2 }
          ]
        }
      ]
    }
    "#;

    #[test]
    fn parses_and_flattens_inheritance() {
        let schema = Schema::from_json(SAMPLE).unwrap();
        let properties = schema.flattened_properties("FortPlayerControllerAthena");
        let names: Vec<_> = properties.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["PlayerState", "TeamIndex", "MyFortPawn", "bIsSpectator"]);
    }

    #[test]
    fn renders_rust_struct() {
        let schema = Schema::from_json(SAMPLE).unwrap();
        let rendered = schema.render_class("FortPlayerControllerAthena").unwrap();
        assert!(rendered.contains("pub struct FortPlayerControllerAthena {"));
        assert!(rendered.contains("pub my_fort_pawn: NetGuid,"));
        assert!(rendered.contains("pub b_is_spectator: bool,"));
        assert!(rendered.contains("pub team_index: [u32; 2],"));
    }

    #[test]
    fn json_round_trip() {
        let schema = Schema::from_json(SAMPLE).unwrap();
        let again = Schema::from_json(&schema.to_json().unwrap()).unwrap();
        assert_eq!(schema, again);
    }

    #[test]
    fn parses_dumper_header() {
        let text = r#"
// Class FortniteGame.FortGameInstance
// Size: 0xea8 (Inherited: 0x1c0)
struct UFortGameInstance : UGameInstance {
    char pad_1C0[0x48]; // 0x1c0(0x48)
    struct TSet<struct FString> LoadedGameFeaturePluginURLsForActivePlaylist; // 0x208(0x50)
    bool bBattleRoyaleMatchmakingEnabled; // 0x4d8(0x01)
    int32 MaxPlayers; // 0x4dc(0x04)
};

// Class FortniteGame.FortPlayerControllerAthena
// Size: 0x1 (Inherited: 0x1)
struct AFortPlayerControllerAthena : AFortPlayerController {
    struct AFortPawn* MyFortPawn; // 0x1(0x08)
    struct TArray<struct UFortItemDefinition*> Items; // 0x9(0x10)
    void ServerReady(); // Function FortniteGame.FortPlayerControllerAthena.ServerReady // (Net|NetReliableNative|Event|Public|NetServer)
};
"#;

        let mut schema = Schema::default();
        schema.parse_dumper_text(text);

        assert_eq!(schema.classes.len(), 2);

        let instance = schema.class("UFortGameInstance").unwrap();
        assert_eq!(instance.super_name.as_deref(), Some("UGameInstance"));
        assert_eq!(instance.properties.len(), 3); // pad_ skipped
        assert_eq!(instance.properties[0].type_name, "SetProperty");
        assert_eq!(instance.properties[1].type_name, "BoolProperty");
        assert_eq!(instance.properties[2].type_name, "IntProperty");

        let controller = schema.class("AFortPlayerControllerAthena").unwrap();
        assert_eq!(controller.super_name.as_deref(), Some("AFortPlayerController"));
        assert_eq!(controller.properties[0].type_name, "ObjectProperty");
        assert_eq!(controller.properties[0].struct_name.as_deref(), Some("AFortPawn"));
        assert_eq!(controller.properties[1].type_name, "ArrayProperty");
        assert_eq!(controller.rpcs.len(), 1);
        assert_eq!(controller.rpcs[0].name, "ServerReady");
        assert_eq!(controller.rpcs[0].direction, RpcDirection::ClientToServer);
    }
}
