use ombra_captcha::diagnosis::build;
use serde_json::json;

const ECHO: &str = r#"{"ip": "203.0.113.7", "country": "nl", "asn": 64512, "org": "Lab Net", "ipClass": "datacenter",
                       "lists": ["firehol_level1"]}"#;

#[test]
fn the_exit_meets_the_persona() {
    assert_eq!(build(Some(ECHO), Some("DE"), Some("NL"), "on"), json!({
        "humanization": "on", "exit": "known", "ipClass": "datacenter", "country": "NL", "asn": 64512, "org": "Lab Net",
        "ipListed": true, "lists": ["firehol_level1"], "geoMismatch": ["timezone"]}));
    let d = build(Some(ECHO), Some("NL"), None, "off");
    assert_eq!(d["geoMismatch"], json!([]));
    assert!(d.get("ip").is_none(), "the address never goes into an event");
}

#[test]
fn an_exit_the_echo_does_not_know() {
    assert_eq!(build(None, Some("DE"), None, "off"), json!({"humanization": "off", "exit": "unknown"}));
    assert_eq!(build(Some("not json"), None, None, "off"), json!({"humanization": "off", "exit": "unknown"}));
    let bare = build(Some(r#"{"ip": "2001:db8::1"}"#), Some("DE"), None, "on");
    assert_eq!(bare, json!({"humanization": "on", "exit": "known", "ipClass": "unknown", "country": null, "asn": null,
                            "org": null, "ipListed": false, "lists": [], "geoMismatch": []}));
}
