//! Renders replicated class types and their PropertyBag builders from a
//! schema JSON plus the SDK names dump.
//!
//! ```text
//! cargo run -p schema-gen --bin render -- <schema.json> <names_dump.txt> <out.rs> <class> [class...]
//! ```

use std::collections::HashMap;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!("usage: render <schema.json> <names_dump.txt> <out.rs> <class> [class...]");
        std::process::exit(1);
    }

    let schema = schema_gen::Schema::from_json(&std::fs::read_to_string(&args[1]).expect("read schema"))
        .expect("parse schema");
    let names = parse_names(&std::fs::read_to_string(&args[2]).expect("read names dump"));

    let mut out = String::new();
    out.push_str("//! Replicated Fortnite class types generated from the 28.30 SDK dump.\n//!\n");
    out.push_str("//! Regenerate with:\n//! cargo run -p schema-gen --bin render -- schema-28.30.json <names_dump.txt> crates/game-types/src/lib.rs <class...>\n\n");
    out.push_str("use ue_rep::{FName, NetGuid};\n\n");

    let mut rendered = 0;
    for name in &args[4..] {
        // Accept both "FortPawn" and the dumped "AFortPawn"/"UFortPawn".
        let resolved = if schema.class(name).is_some() {
            name.clone()
        } else if schema.class(&format!("A{name}")).is_some() {
            format!("A{name}")
        } else if schema.class(&format!("U{name}")).is_some() {
            format!("U{name}")
        } else {
            name.clone()
        };

        match (schema.render_class(&resolved), schema.render_property_bag(&resolved, &names)) {
            (Some(class), Some(bag)) => {
                out.push_str(&class);
                out.push('\n');
                out.push_str(&bag);
                out.push('\n');
                rendered += 1;
            }
            _ => eprintln!("warning: class `{name}` not found in schema"),
        }
    }

    std::fs::write(&args[3], out).expect("write output");
    println!("rendered {rendered} classes -> {} ({} names in table)", args[3], names.len());
}

/// Parses `[000123] Name` lines from the SDK names dump.
fn parse_names(text: &str) -> HashMap<String, u32> {
    let mut names = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix('[') else {
            continue;
        };
        let Some(end) = rest.find(']') else {
            continue;
        };
        let Ok(index) = rest[..end].parse::<u32>() else {
            continue;
        };
        let name = rest[end + 1..].trim();
        if !name.is_empty() {
            names.entry(name.to_string()).or_insert(index);
        }
    }
    names
}
