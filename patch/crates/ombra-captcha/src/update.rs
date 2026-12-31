//! The update channel's manifest (captcha spec 4.3 p.8, decision C14, plan E1b-1): which pack is published, and the
//! check of a downloaded pack against it. The browser checks the signature and the hash (BoringSSL) before this.

use crate::signatures::Pack;
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
    pub version: String,
    pub pack: String,
    pub sha256: String,
}

impl Manifest {
    /// A manifest whose pack path is exactly packs/<version>.json, the version a short name of [A-Za-z0-9._-] and
    /// the hash 64 lower-case hex digits: nothing in it can point outside the channel.
    pub fn parse(json: &str) -> Result<Manifest, String> {
        let m: Manifest = serde_json::from_str(json).map_err(|e| format!("manifest: {e}"))?;
        let name = |b: u8| b.is_ascii_alphanumeric() || b"._-".contains(&b);
        if m.version.is_empty() || m.version.len() > 64 || !m.version.bytes().all(name) || m.version.starts_with('.') {
            return Err(format!("manifest: version `{}` is no pack name", m.version));
        }
        if m.pack != format!("packs/{}.json", m.version) {
            return Err(format!("manifest: pack `{}` is not packs/{}.json", m.pack, m.version));
        }
        if m.sha256.len() != 64 || !m.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
            return Err("manifest: sha256 is not 64 lower-case hex digits".into());
        }
        Ok(m)
    }

    /// A downloaded pack fits this manifest: it parses and checks whole, and it carries the manifest's version.
    pub fn check(&self, pack_json: &str) -> Result<(), String> {
        let pack = Pack::from_json(pack_json)?;
        if pack.version != self.version {
            return Err(format!("pack version `{}` is not the manifest's `{}`", pack.version, self.version));
        }
        Ok(())
    }
}
