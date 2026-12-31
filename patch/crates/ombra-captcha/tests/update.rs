use ombra_captcha::detector::{Detector, Observation};
use ombra_captcha::signatures::{self, builtin, version_order};
use ombra_captcha::update::Manifest;
use serde_json::json;
use std::cmp::Ordering;

const HEX: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const BUILTIN: &str = include_str!("../data/signatures.json");

fn manifest(version: &str, pack: &str, sha: &str) -> String {
    json!({"version": version, "pack": pack, "sha256": sha}).to_string()
}

fn nav(frame: &str) -> Observation {
    serde_json::from_value(json!({"kind": "navigation", "frame": frame, "url": "https://site.test/", "status": 200})).unwrap()
}

fn renamed(version: &str) -> String {
    BUILTIN.replacen(&format!("\"version\": \"{}\"", builtin().version), &format!("\"version\": \"{version}\""), 1)
}

#[test]
fn manifests_are_checked_whole() {
    let m = Manifest::parse(&manifest("2026.10.20-1", "packs/2026.10.20-1.json", HEX)).unwrap();
    assert_eq!((m.version.as_str(), m.pack.as_str()), ("2026.10.20-1", "packs/2026.10.20-1.json"));
    for (bad, word) in [
        (manifest("../x", "packs/../x.json", HEX), "version"),
        (manifest("", "packs/.json", HEX), "version"),
        (manifest("v1", "packs/v2.json", HEX), "pack"),
        (manifest("v1", "/etc/passwd", HEX), "pack"),
        (manifest("v1", "packs/v1.json", &HEX[1..]), "sha256"),
        (manifest("v1", "packs/v1.json", &HEX.to_uppercase()), "sha256"),
        (r#"{"version": "v1", "pack": "packs/v1.json", "sha256": "x", "extra": 1}"#.to_string(), "extra"),
        ("{".to_string(), "manifest"),
    ] {
        let err = Manifest::parse(&bad).unwrap_err();
        assert!(err.contains(word), "{bad}: {err}");
    }
}

#[test]
fn a_pack_fits_its_manifest() {
    let v = builtin().version.clone();
    let m = Manifest::parse(&manifest(&v, &format!("packs/{v}.json"), HEX)).unwrap();
    assert!(m.check(BUILTIN).is_ok());
    let other = Manifest::parse(&manifest("other", "packs/other.json", HEX)).unwrap();
    assert!(other.check(BUILTIN).unwrap_err().contains("version"));
    assert!(m.check("{").is_err());
}

#[test]
fn an_installed_pack_takes_over_at_the_next_navigation() {
    let original = builtin().version.clone();
    let mut d = Detector::builtin();
    d.observe(0, nav("F0"));
    assert!(signatures::install("{").is_err());
    assert_eq!(signatures::current().version, original, "a bad pack changes nothing");
    assert_eq!(signatures::install(BUILTIN).unwrap(), original, "the built-in pack's own version is taken");
    assert_eq!(signatures::install(&renamed("9999.12.31-1")).unwrap(), "9999.12.31-1");
    assert_eq!(signatures::current().version, "9999.12.31-1");
    assert_eq!(d.pack().version, original, "the tab keeps its pack until it navigates");
    d.observe(10, nav("F1"));
    assert_eq!(d.pack().version, "9999.12.31-1");
    let mut own = Detector::new(builtin());
    own.observe(20, nav("F2"));
    assert_eq!(own.pack().version, original, "a detector given its pack keeps it");
}

#[test]
fn a_pack_older_than_the_built_in_one_is_refused() {
    // Review (plan E4a): the update channel and the cache still serve 2026.10.15-1 — it must not roll GeeTest back.
    for old in ["2026.10.15-1", "2025.12.31-99", "2026.10.20-0"] {
        let err = signatures::install(&renamed(old)).expect_err(old);
        assert!(err.contains("older than the built-in pack"), "{old}: {err}");
        assert_ne!(signatures::current().version, old, "the pack in force stays");
    }
    for bad in ["test-2", "2026.10.20", "2026-10-20-1", "2026.10.20-", "2026.10.20-x", "2026.1.20-1", "v2026.10.20-1"] {
        let err = signatures::install(&renamed(bad)).expect_err(bad);
        assert!(err.contains("YYYY.MM.DD-N"), "{bad}: {err}");
    }
}

#[test]
fn pack_versions_order_by_date_then_number() {
    assert_eq!(version_order("2026.10.20-10", "2026.10.20-9"), Some(Ordering::Greater), "-10 after -9");
    assert_eq!(version_order("2026.10.20-1", "2026.10.20-1"), Some(Ordering::Equal));
    assert_eq!(version_order("2026.10.15-9", "2026.10.20-1"), Some(Ordering::Less));
    assert_eq!(version_order("2026.11.01-1", "2026.10.31-5"), Some(Ordering::Greater));
    assert_eq!(version_order("test-2", "2026.10.20-1"), None);
    assert!(version_order(&builtin().version, "2026.10.20-1").is_some(), "the built-in pack's version is one");
}
