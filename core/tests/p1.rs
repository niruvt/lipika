use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256};
use swarachakra_core::engine::Engine;
use swarachakra_core::message::ids;
use swarachakra_core::pack::{check_pack, Pack, PackRole};

const MARATHI: &[u8] = include_bytes!("../../packs/marathi/marathi.toml");
const HINDI: &[u8] = include_bytes!("../../packs/hindi/hindi.toml");
const LATIN: &[u8] = include_bytes!("../../layouts/latin.toml");
const WORDS: &[u8] = "घर\t9\nघराला\t3\n".as_bytes();
const NOTICE: &[u8] = b"Test notice.\n";
const DEFAULTS: &[u8] = b"format_version = 1\n";

fn key() -> SigningKey {
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).expect("random seed");
    SigningKey::from_bytes(&seed)
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn manifest(format: i64, files: &[(&str, &str, &[u8])]) -> Vec<u8> {
    let mut text = format!("id = \"marathi\"\nname = \"मराठी\"\nversion = 3\nformat = {format}\n");
    for (path, role, bytes) in files {
        text.push_str(&format!(
            "\n[[file]]\npath = \"{path}\"\nrole = \"{role}\"\nsha256 = \"{}\"\nlicence = \"GPL-3.0-or-later\"\n",
            hex(bytes)
        ));
    }
    text.into_bytes()
}

fn sign(key: &SigningKey, manifest: &[u8]) -> Vec<u8> {
    let mut out = key.verifying_key().to_bytes().to_vec();
    out.extend_from_slice(&key.sign(manifest).to_bytes());
    out
}

fn listed() -> Vec<(&'static str, &'static str, &'static [u8])> {
    vec![
        ("marathi.toml", "layout", MARATHI),
        ("mr-words.txt", "words", WORDS),
        ("NOTICE.txt", "notice", NOTICE),
    ]
}

fn given(
    files: &[(&'static str, &'static str, &'static [u8])],
) -> Vec<(&'static str, &'static [u8])> {
    files
        .iter()
        .map(|(path, _, bytes)| (*path, *bytes))
        .collect()
}

fn errors(result: Result<Pack, Vec<swarachakra_core::Message>>) -> Vec<&'static str> {
    match result {
        Ok(pack) => panic!("pack {} was accepted", pack.id),
        Err(found) => found.iter().map(|m| m.id).collect(),
    }
}

#[test]
fn test_78_pack_check() {
    let signer = key();
    let trusted = [signer.verifying_key().to_bytes()];
    let files = listed();
    let text = manifest(1, &files);
    let signature = sign(&signer, &text);
    let pack = match check_pack(&text, &signature, &given(&files), &trusted) {
        Ok(pack) => pack,
        Err(found) => panic!("pack rejected: {found:?}"),
    };
    assert_eq!(
        (pack.id.as_str(), pack.version, pack.name.as_str()),
        ("marathi", 3, "मराठी")
    );
    assert_eq!(pack.layouts, ["marathi"]);
    assert_eq!(
        pack.files
            .iter()
            .filter(|f| f.role == PackRole::Words)
            .count(),
        1
    );

    let mut forged = text.clone();
    forged.extend_from_slice(b"\n");
    assert_eq!(
        errors(check_pack(&forged, &signature, &given(&files), &trusted)),
        [ids::PACK_BAD_SIGNATURE]
    );
    let mut broken = signature.clone();
    broken[40] ^= 1;
    assert_eq!(
        errors(check_pack(&text, &broken, &given(&files), &trusted)),
        [ids::PACK_BAD_SIGNATURE]
    );

    let stranger = key();
    let foreign = sign(&stranger, &text);
    assert_eq!(
        errors(check_pack(&text, &foreign, &given(&files), &trusted)),
        [ids::PACK_UNTRUSTED_KEY]
    );

    let mut changed = given(&files);
    changed[1].1 = b"changed\t1\n";
    assert_eq!(
        errors(check_pack(&text, &signature, &changed, &trusted)),
        [ids::PACK_HASH_MISMATCH]
    );

    let missing = &given(&files)[..2];
    assert_eq!(
        errors(check_pack(&text, &signature, missing, &trusted)),
        [ids::PACK_FILE_MISSING]
    );

    let mut extra = given(&files);
    extra.push(("extra.txt", b"x"));
    assert_eq!(
        errors(check_pack(&text, &signature, &extra, &trusted)),
        [ids::PACK_FILE_EXTRA]
    );

    let newer = manifest(2, &files);
    let found = errors(check_pack(
        &newer,
        &sign(&signer, &newer),
        &given(&files),
        &trusted,
    ));
    assert_eq!(found, [ids::PACK_FORMAT_NEWER]);

    let bad_layout: &'static [u8] = b"format_version = 1\n[layout]\nid = \"marathi\"\n";
    let mut wrong = listed();
    wrong[0].2 = bad_layout;
    let text = manifest(1, &wrong);
    let found = errors(check_pack(
        &text,
        &sign(&signer, &text),
        &given(&wrong),
        &trusted,
    ));
    assert!(!found.is_empty());
    assert!(found.iter().all(|id| !id.starts_with("pack-")), "{found:?}");
}

fn ids_of(e: &Engine) -> Vec<String> {
    e.layout_info().into_iter().map(|l| l.id).collect()
}

fn engine(master: &[u8], settings: &[u8]) -> Engine {
    match Engine::new(master, &[LATIN, MARATHI, HINDI], settings) {
        Ok(e) => e,
        Err(found) => panic!("engine rejected: {found:?}"),
    }
}

#[test]
fn test_79_installed_layouts() {
    let e = engine(b"format_version = 1\n", DEFAULTS);
    assert_eq!(ids_of(&e), ["hindi", "latin", "marathi"]);
    assert_eq!(e.state().layout, "hindi");
    let e = engine(
        b"format_version = 1\nlayouts = [\"marathi.toml\", \"gone.toml\"]\n",
        DEFAULTS,
    );
    assert_eq!(ids_of(&e), ["marathi", "hindi", "latin"]);
    assert_eq!(e.state().layout, "marathi");
    let settings = b"format_version = 1\n[global]\nlayout_order = [\"latin\"]\n";
    let e = engine(
        b"format_version = 1\nlayouts = [\"marathi.toml\"]\n",
        settings,
    );
    assert_eq!(e.state().layout, "latin");
    let signer = key();
    let files = listed();
    let text = manifest(1, &files);
    let pack = match check_pack(
        &text,
        &sign(&signer, &text),
        &given(&files),
        &[signer.verifying_key().to_bytes()],
    ) {
        Ok(pack) => pack,
        Err(found) => panic!("pack rejected: {found:?}"),
    };
    let from_pack = given(&files)[0].1;
    let bundled = match Engine::new(b"format_version = 1\n", &[MARATHI], DEFAULTS) {
        Ok(e) => e,
        Err(found) => panic!("{found:?}"),
    };
    let installed = match Engine::new(b"format_version = 1\n", &[from_pack], DEFAULTS) {
        Ok(e) => e,
        Err(found) => panic!("{found:?}"),
    };
    assert_eq!(pack.layouts, [installed.state().layout.clone()]);
    assert_eq!(bundled.layout(), installed.layout());
    assert_eq!(bundled.state(), installed.state());
}
