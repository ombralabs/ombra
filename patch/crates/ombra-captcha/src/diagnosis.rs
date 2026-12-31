//! The diagnosis in captchaBlocked, captchaHardMode and getCaptchaState (captcha spec 5.6, decision C15, plan
//! E1b-7, E1b-8): the exit as the lab's echo sees it — class, country, network, blocklists — against the persona's
//! time zone and locale, and humanization. The address itself stays out.

use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Echo {
    country: Option<String>,
    asn: Option<u32>,
    org: Option<String>,
    ip_class: Option<String>,
    lists: Vec<String>,
}

/// `echo`: the echo's JSON (none or unreadable: the exit is unknown); `tz_region`, `locale_region`: the ISO country
/// of the persona's time zone and locale, when it has them; `humanization`: "on" or "off".
pub fn build(echo: Option<&str>, tz_region: Option<&str>, locale_region: Option<&str>, humanization: &str) -> Value {
    let Some(e) = echo.and_then(|s| serde_json::from_str::<Echo>(s).ok()) else {
        return json!({"humanization": humanization, "exit": "unknown"});
    };
    let country = e.country.filter(|c| c.len() == 2 && c.bytes().all(|b| b.is_ascii_alphabetic())).map(|c| c.to_ascii_uppercase());
    let mut mismatch = Vec::new();
    if let Some(c) = &country {
        if tz_region.is_some_and(|r| !r.eq_ignore_ascii_case(c)) {
            mismatch.push("timezone");
        }
        if locale_region.is_some_and(|r| !r.eq_ignore_ascii_case(c)) {
            mismatch.push("locale");
        }
    }
    json!({
        "humanization": humanization,
        "exit": "known",
        "ipClass": e.ip_class.unwrap_or_else(|| "unknown".into()),
        "country": country,
        "asn": e.asn,
        "org": e.org,
        "ipListed": !e.lists.is_empty(),
        "lists": e.lists,
        "geoMismatch": mismatch,
    })
}
