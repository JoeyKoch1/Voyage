//! Converts a Dumper-7 SDK dump directory into the Voyage schema JSON.
//!
//! ```text
//! cargo run -p schema-gen --bin export -- <sdk-dump-dir> <out.json>
//! ```

use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("usage: export <sdk-dump-dir> <out.json>");
        std::process::exit(1);
    }

    let schema = schema_gen::Schema::parse_dumper_headers(Path::new(&args[1])).expect("read dump directory");
    let json = schema.to_json().expect("serialize schema");
    std::fs::write(&args[2], json).expect("write schema");

    println!(
        "{} classes ({} properties, {} rpcs) -> {}",
        schema.classes.len(),
        schema.classes.iter().map(|c| c.properties.len()).sum::<usize>(),
        schema.classes.iter().map(|c| c.rpcs.len()).sum::<usize>(),
        args[2]
    );
}
