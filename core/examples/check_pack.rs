use std::fs;
use std::path::Path;
use std::process::ExitCode;

use swarachakra_core::pack::{check_pack, PUBLIC_KEY_BYTES};

fn key(hex: &str) -> Option<[u8; PUBLIC_KEY_BYTES]> {
    let digits = hex.trim();
    if digits.len() != PUBLIC_KEY_BYTES * 2 {
        return None;
    }
    let mut key = [0u8; PUBLIC_KEY_BYTES];
    for (i, byte) in key.iter_mut().enumerate() {
        *byte = u8::from_str_radix(digits.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(key)
}

fn check(folder: &Path, trusted: &[[u8; PUBLIC_KEY_BYTES]]) -> Result<String, String> {
    let read = |name: &str| fs::read(folder.join(name)).map_err(|e| format!("{name}: {e}"));
    let manifest = read("pack.toml")?;
    let signature = read("pack.sig")?;
    let mut files = Vec::new();
    for entry in fs::read_dir(folder).map_err(|e| e.to_string())? {
        let name = entry
            .map_err(|e| e.to_string())?
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name != "pack.toml" && name != "pack.sig" {
            let bytes = read(&name)?;
            files.push((name, bytes));
        }
    }
    let given: Vec<(&str, &[u8])> = files
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();
    match check_pack(&manifest, &signature, &given, trusted) {
        Ok(pack) => Ok(format!(
            "{} {} ({} files, layouts {:?})",
            pack.id,
            pack.version,
            pack.files.len(),
            pack.layouts
        )),
        Err(errors) => Err(errors
            .iter()
            .map(|m| format!("{} {:?}", m.id, m.args))
            .collect::<Vec<_>>()
            .join("; ")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (Some(dir), Some(trusted)) = (args.first(), args.get(1).and_then(|h| key(h))) else {
        eprintln!("usage: check_pack <staged-packs-folder> <public-key-hex>");
        return ExitCode::from(2);
    };
    let mut folders: Vec<_> = match fs::read_dir(dir) {
        Ok(list) => list
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect(),
        Err(e) => {
            eprintln!("{dir}: {e}");
            return ExitCode::from(2);
        }
    };
    folders.sort();
    let mut failed = false;
    for folder in &folders {
        match check(folder, &[trusted]) {
            Ok(line) => println!("ok {line}"),
            Err(line) => {
                failed = true;
                println!("error {}: {line}", folder.display());
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
