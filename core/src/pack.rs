use std::collections::BTreeSet;

use ed25519_dalek::{Signature, VerifyingKey};
use sha2::{Digest, Sha256};
use toml::Value;

use crate::config::*;
use crate::layout::LAYOUT_FORMAT;
use crate::limits::{PACK_FILES_MAX, PACK_MANIFEST_MAX_BYTES};
use crate::message::{ids, Message};

pub const PUBLIC_KEY_BYTES: usize = 32;
pub const SIGNATURE_FILE_BYTES: usize = 96;

const TOP_FIELDS: &[&str] = &["id", "name", "version", "format", "file"];
const FILE_FIELDS: &[&str] = &["path", "role", "sha256", "licence"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackRole {
    Layout,
    Placement,
    Words,
    Affixes,
    Conversion,
    EmojiList,
    EmojiNames,
    Notice,
}

impl PackRole {
    pub fn named(name: &str) -> Option<Self> {
        match name {
            "layout" => Some(Self::Layout),
            "placement" => Some(Self::Placement),
            "words" => Some(Self::Words),
            "affixes" => Some(Self::Affixes),
            "conversion" => Some(Self::Conversion),
            "emoji_list" => Some(Self::EmojiList),
            "emoji_names" => Some(Self::EmojiNames),
            "notice" => Some(Self::Notice),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Layout => "layout",
            Self::Placement => "placement",
            Self::Words => "words",
            Self::Affixes => "affixes",
            Self::Conversion => "conversion",
            Self::EmojiList => "emoji_list",
            Self::EmojiNames => "emoji_names",
            Self::Notice => "notice",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackFile {
    pub path: String,
    pub role: PackRole,
    pub sha256: String,
    pub licence: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack {
    pub id: String,
    pub name: String,
    pub version: u32,
    pub format: i64,
    pub files: Vec<PackFile>,
    pub layouts: Vec<String>,
}

pub fn check_pack(
    manifest: &[u8],
    signature: &[u8],
    files: &[(&str, &[u8])],
    trusted_keys: &[[u8; PUBLIC_KEY_BYTES]],
) -> Result<Pack, Vec<Message>> {
    check_signature(manifest, signature, trusted_keys).map_err(|m| vec![m])?;
    let mut pack = read_manifest(manifest)?;
    let mut errors = Vec::new();
    if pack.format > LAYOUT_FORMAT {
        let m = Message::new(ids::PACK_FORMAT_NEWER);
        errors.push(m.arg("format", pack.format).arg("supported", LAYOUT_FORMAT));
    }
    let given: BTreeSet<&str> = files.iter().map(|(path, _)| *path).collect();
    for listed in &pack.files {
        if !given.contains(listed.path.as_str()) {
            errors.push(Message::new(ids::PACK_FILE_MISSING).arg("path", &listed.path));
        }
    }
    for (path, bytes) in files {
        let Some(listed) = pack.files.iter().find(|f| f.path == *path) else {
            errors.push(Message::new(ids::PACK_FILE_EXTRA).arg("path", *path));
            continue;
        };
        if hex(&Sha256::digest(bytes)) != listed.sha256.to_ascii_lowercase() {
            errors.push(Message::new(ids::PACK_HASH_MISMATCH).arg("path", *path));
            continue;
        }
        if listed.role == PackRole::Layout {
            match crate::layout::parse_layout(bytes) {
                Ok(parsed) => pack.layouts.push(parsed.value.id),
                Err(found) => errors.extend(found.into_iter().map(|m| m.arg("file", *path))),
            }
        }
        if listed.role == PackRole::Placement && !placement_fits(bytes, pack.version) {
            errors.push(Message::new(ids::PACK_PLACEMENT_INVALID).arg("path", *path));
        }
    }
    if errors.is_empty() {
        Ok(pack)
    } else {
        Err(errors)
    }
}

fn placement_fits(bytes: &[u8], version: u32) -> bool {
    let Ok(text) = std::str::from_utf8(bytes) else {
        return false;
    };
    let Ok(root) = text.parse::<toml::Table>() else {
        return false;
    };
    root.get("version").and_then(Value::as_integer) == Some(i64::from(version))
}

fn check_signature(
    manifest: &[u8],
    signature: &[u8],
    trusted_keys: &[[u8; PUBLIC_KEY_BYTES]],
) -> Result<(), Message> {
    let Ok(bytes) = <[u8; SIGNATURE_FILE_BYTES]>::try_from(signature) else {
        return Err(Message::new(ids::PACK_BAD_SIGNATURE));
    };
    let mut key = [0u8; PUBLIC_KEY_BYTES];
    key.copy_from_slice(&bytes[..PUBLIC_KEY_BYTES]);
    if !trusted_keys.contains(&key) {
        return Err(Message::new(ids::PACK_UNTRUSTED_KEY));
    }
    let mut sig = [0u8; SIGNATURE_FILE_BYTES - PUBLIC_KEY_BYTES];
    sig.copy_from_slice(&bytes[PUBLIC_KEY_BYTES..]);
    let verified = VerifyingKey::from_bytes(&key).ok().is_some_and(|k| {
        k.verify_strict(manifest, &Signature::from_bytes(&sig))
            .is_ok()
    });
    if verified {
        Ok(())
    } else {
        Err(Message::new(ids::PACK_BAD_SIGNATURE))
    }
}

fn read_manifest(bytes: &[u8]) -> Result<Pack, Vec<Message>> {
    let root = load(bytes, PACK_MANIFEST_MAX_BYTES).map_err(|m| vec![m])?;
    let mut d = Diag::default();
    check_fields(&root, "", &[TOP_FIELDS], &mut d);
    let id = require(&root, "id", "", &mut d, opt_str).unwrap_or_default();
    if id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
    {
        d.error(invalid_value("id".to_string(), &id));
    }
    let name = require(&root, "name", "", &mut d, opt_str).unwrap_or_default();
    let version = match require(&root, "version", "", &mut d, opt_int) {
        Some(v) => u32::try_from(v).unwrap_or_else(|_| {
            d.error(invalid_value("version".to_string(), &v.to_string()));
            0
        }),
        None => 0,
    };
    let format = require(&root, "format", "", &mut d, opt_int).unwrap_or(0);
    if format < 1 {
        d.error(invalid_value("format".to_string(), &format.to_string()));
    }
    let mut files: Vec<PackFile> = Vec::new();
    let list = require(&root, "file", "", &mut d, opt_array)
        .cloned()
        .unwrap_or_default();
    if list.len() > PACK_FILES_MAX {
        d.error(invalid_value("file".to_string(), &list.len().to_string()));
    }
    for (i, entry) in list.iter().enumerate() {
        let base = index("file", i);
        let Value::Table(t) = entry else {
            d.error(invalid_type(base, "table"));
            continue;
        };
        check_fields(t, &base, &[FILE_FIELDS], &mut d);
        let path = require(t, "path", &base, &mut d, opt_str).unwrap_or_default();
        if !safe_path(&path) || files.iter().any(|f| f.path == path) {
            d.error(invalid_value(join(&base, "path"), &path));
        }
        let role = require_enum(t, "role", &base, &mut d, PackRole::named);
        let sha256 = require(t, "sha256", &base, &mut d, opt_str).unwrap_or_default();
        if sha256.len() != 64 || !sha256.chars().all(|c| c.is_ascii_hexdigit()) {
            d.error(invalid_value(join(&base, "sha256"), &sha256));
        }
        let licence = require(t, "licence", &base, &mut d, opt_str).unwrap_or_default();
        if licence.is_empty() {
            d.error(invalid_value(join(&base, "licence"), ""));
        }
        if let Some(role) = role {
            files.push(PackFile {
                path,
                role,
                sha256,
                licence,
            });
        }
    }
    if !files
        .iter()
        .any(|f| f.role == PackRole::Layout || f.role == PackRole::EmojiList)
    {
        d.error(with_path(ids::MISSING_FIELD, "file"));
    }
    if !d.errors.is_empty() {
        return Err(d.errors);
    }
    Ok(Pack {
        id,
        name,
        version,
        format,
        files,
        layouts: Vec::new(),
    })
}

fn safe_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 255
        && path
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        && !path.starts_with('.')
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
