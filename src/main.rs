//! `doo-rs`: checks placement files (`war3map.doo`, `war3mapUnits.doo`)
//! and converts them to text and back. See `usage`.

use std::process::ExitCode;

use doo_rs::{FileKind, Layout, text};

fn usage() {
    eprintln!("usage: doo-rs <file.doo> [<war3map.w3i>]                       check: read and write back");
    eprintln!("       doo-rs --text <file.doo> [<war3map.w3i>]                the text form, to stdout");
    eprintln!("       doo-rs --from-text <in.ini> <file.doo> [<war3map.w3i>]  the text form back to a file");
    eprintln!();
    eprintln!("  war3mapUnits.doo is units, any other .doo doodads. The map's war3map.w3i says");
    eprintln!("  the layout (1.32 added skins); without it, the older one is tried first.");
}

fn layout(w3i: Option<&&str>, bytes: Option<&[u8]>, name: &str) -> Result<Layout, String> {
    if let Some(w3i) = w3i {
        let info = std::fs::read(w3i).map_err(|e| format!("{w3i}: {e}"))?;
        return Layout::from_w3i(&info).ok_or(format!("{w3i}: too short to say its version"));
    }
    // Without the w3i: whichever layout the file reads in.
    Ok(match (bytes, FileKind::of(name)) {
        (Some(b), FileKind::Doodads) => doo_rs::parse_doodads_any(b).map(|f| f.layout).unwrap_or_default(),
        (Some(b), FileKind::Units) => doo_rs::parse_units_any(b).map(|f| f.layout).unwrap_or_default(),
        (None, _) => Layout::default(),
    })
}

fn run(args: &[&str]) -> Result<(), String> {
    match args {
        ["--text", path, rest @ ..] if rest.len() <= 1 => {
            let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            let layout = layout(rest.first(), Some(&bytes), path)?;
            print!("{}", text::to_text(path, &bytes, layout).map_err(|e| format!("{path}: {e}"))?);
            Ok(())
        }
        ["--from-text", input, output, rest @ ..] if rest.len() <= 1 => {
            let src = std::fs::read_to_string(input).map_err(|e| format!("{input}: {e}"))?;
            let layout = layout(rest.first(), None, output)?;
            let bytes = text::from_text(output, &src, layout).map_err(|errors| {
                errors.iter().map(|e| format!("{input}:{}:{}: {}", e.line, e.col, e.message)).collect::<Vec<_>>().join("\n")
            })?;
            std::fs::write(output, bytes).map_err(|e| format!("{output}: {e}"))
        }
        [path, rest @ ..] if rest.len() <= 1 && !path.starts_with('-') => {
            let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            let layout = layout(rest.first(), Some(&bytes), path)?;
            let (written, what) = match FileKind::of(path) {
                FileKind::Doodads => {
                    let f = doo_rs::parse_doodads(&bytes, layout).map_err(|e| format!("{path}: {e}"))?;
                    (f.to_bytes(), format!("{} doodads, {} special", f.doodads.len(), f.specials.len()))
                }
                FileKind::Units => {
                    let f = doo_rs::parse_units(&bytes, layout).map_err(|e| format!("{path}: {e}"))?;
                    (f.to_bytes(), format!("{} units", f.units.len()))
                }
            };
            if written.ok() != Some(bytes) {
                return Err(format!("{path}: differs after writing"));
            }
            println!("{path}: {what}, layout for {}", layout.describe());
            Ok(())
        }
        _ => {
            usage();
            Err(String::new())
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            if !e.is_empty() {
                eprintln!("{e}");
            }
            ExitCode::FAILURE
        }
    }
}
