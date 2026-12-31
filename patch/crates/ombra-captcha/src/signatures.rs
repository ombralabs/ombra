//! Signatures as data (captcha spec 4.1, decision C14): how each vendor's frames, scripts, containers,
//! response fields and pages look. The built-in pack ships in the crate (data/signatures.json); E1b feeds
//! a downloaded one through `Pack::from_json`. No regular expressions (plan E1-10): Chromium vendors
//! `regex` for tests only, so a rule is hosts and substrings.

use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::sync::{Arc, OnceLock, RwLock};

const BUILTIN: &str = include_str!("../data/signatures.json");

fn default_variant() -> String {
    "default".into()
}

fn unknown() -> String {
    "unknown".into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// The frame a person clicks (a checkbox) or the vendor's only frame.
    Widget,
    /// The frame that shows the task.
    Challenge,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// An https URL whose host is one of `hosts` or under one (any host when empty), and whose rest (path,
/// query, fragment) contains every string of `all`, one of `any` (when given) and none of `none`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct UrlRule {
    pub hosts: Vec<String>,
    pub all: Vec<String>,
    pub any: Vec<String>,
    pub none: Vec<String>,
}

impl UrlRule {
    pub fn matches(&self, url: &str) -> bool {
        let Some(rest) = url.strip_prefix("https://") else { return false };
        let cut = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (authority, tail) = rest.split_at(cut);
        let host = authority.rsplit('@').next().unwrap_or(authority);
        let host = host.split(':').next().unwrap_or(host).to_ascii_lowercase();
        let host_ok = self.hosts.is_empty() || self.hosts.iter().any(|h| host == *h || host.ends_with(&format!(".{h}")));
        host_ok
            && self.all.iter().all(|s| tail.contains(s.as_str()))
            && (self.any.is_empty() || self.any.iter().any(|s| tail.contains(s.as_str())))
            && !self.none.iter().any(|s| tail.contains(s.as_str()))
    }

    fn check(&self, at: &str) -> Result<(), String> {
        for h in &self.hosts {
            if h.is_empty() || h.contains(['/', ':', '*', '@']) || *h != h.to_ascii_lowercase() {
                return Err(format!("{at}.hosts: `{h}` is not a lower-case host"));
            }
        }
        if self.all.iter().chain(&self.any).chain(&self.none).any(|s| s.is_empty()) {
            return Err(format!("{at}: an empty substring matches every URL"));
        }
        if self.hosts.is_empty() && self.all.is_empty() && self.any.is_empty() {
            return Err(format!("{at}: the rule matches every URL"));
        }
        Ok(())
    }
}

/// Words: the text contains one of them, case aside. Empty: matches nothing.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(transparent)]
pub struct TextRule(pub Vec<String>);

impl TextRule {
    pub fn matches(&self, text: &str) -> bool {
        let text = text.to_lowercase();
        self.0.iter().any(|w| text.contains(&w.to_lowercase()))
    }
}

/// A response header: present (no value rule), equal to `equals` or containing `contains`, case aside.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HeaderRule {
    pub name: String,
    #[serde(default)]
    pub equals: Option<String>,
    #[serde(default)]
    pub contains: Option<String>,
}

impl HeaderRule {
    pub fn matches(&self, value: &str) -> bool {
        let value = value.trim().to_ascii_lowercase();
        self.equals.as_ref().map_or(true, |e| value == e.to_ascii_lowercase())
            && self.contains.as_ref().map_or(true, |c| value.contains(&c.to_ascii_lowercase()))
    }
}

/// How a widget frame and its challenge frame are told to belong together (plan E1-15): the same value of a
/// URL parameter (query or fragment), or the same suffix of their iframe elements' names after the first '-'
/// (reCAPTCHA's a-X and c-X).
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct PairRule {
    pub param: Option<String>,
    pub name: bool,
}

impl PairRule {
    /// The frame's key from its URL and its iframe element's name (once a host probe saw it).
    pub fn key(&self, url: &str, name: Option<&str>) -> Option<String> {
        if let Some(p) = &self.param {
            return url_param(url, p).map(str::to_string);
        }
        if self.name {
            return name.and_then(|n| n.split_once('-')).map(|(_, k)| k.to_string()).filter(|k| !k.is_empty());
        }
        None
    }
}

fn url_param<'a>(url: &'a str, name: &str) -> Option<&'a str> {
    let start = url.find(['?', '#'])?;
    url[start + 1..]
        .split(['&', '?', '#'])
        .find_map(|kv| kv.strip_prefix(name)?.strip_prefix('='))
        .filter(|v| !v.is_empty())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VariantRule {
    pub url: UrlRule,
    pub variant: String,
    #[serde(default)]
    pub invisible: bool,
    /// The id of a script rule of the vendor that must be in the host page too (reCAPTCHA v3 vs invisible v2).
    #[serde(default)]
    pub script: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WidgetProbe {
    pub present: String,
    /// Ready when the present element is at least this tall (CSS px), instead of the hit test at the click
    /// point: a widget drawn in a closed shadow root answers the hit test with its host (Turnstile's body).
    #[serde(default)]
    pub min_height: Option<f64>,
    #[serde(default)]
    pub checked: Option<String>,
    #[serde(default)]
    pub block_selector: Option<String>,
    #[serde(default)]
    pub block_text: TextRule,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TaskRule {
    pub selector: String,
    pub task: String,
    /// The task's name gets the number of matching visible elements: image-grid-9.
    #[serde(default)]
    pub count: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChallengeProbe {
    #[serde(default)]
    pub tasks: Vec<TaskRule>,
    #[serde(default)]
    pub prompt: Option<String>,
    #[serde(default)]
    pub payload: Option<String>,
    #[serde(default)]
    pub dynamic_selector: Option<String>,
    #[serde(default)]
    pub dynamic_text: TextRule,
    #[serde(default)]
    pub rejections: Vec<String>,
    #[serde(default)]
    pub blocked: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FrameRule {
    pub url: UrlRule,
    pub role: Role,
    #[serde(default)]
    pub variants: Vec<VariantRule>,
    #[serde(default = "default_variant")]
    pub default_variant: String,
    #[serde(default = "unknown")]
    pub task: String,
    #[serde(default)]
    pub click: Option<Point>,
    #[serde(default)]
    pub pair: Option<PairRule>,
    #[serde(default)]
    pub widget: Option<WidgetProbe>,
    #[serde(default)]
    pub challenge: Option<ChallengeProbe>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScriptRule {
    pub id: String,
    pub url: UrlRule,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContainerRule {
    pub selector: String,
    /// The rule is passed over in a document where this matches (GeeTest's bind popup: a captcha only with no root).
    #[serde(default)]
    pub unless: Option<String>,
    #[serde(default = "default_variant")]
    pub variant: String,
    #[serde(default = "unknown")]
    pub task: String,
    /// The rule's markup, read for each of its elements that shows: in the element itself, anywhere in the document only
    /// when the rule has one element (plan E4a-5, C165) — GeeTest's only when the version (all its rules of one
    /// `variant`) has one widget, a marker within a widget being its innermost one's (plan E4b, C186): the task is open
    /// (a visible match of `challenge`), passed (a match of `solved`), of a kind (the first of `tasks` whose selector
    /// matches, shown or not: GeeTest v4 builds its box at init; `count` is not read here).
    #[serde(default)]
    pub challenge: Option<String>,
    #[serde(default)]
    pub solved: Option<String>,
    #[serde(default)]
    pub tasks: Vec<TaskRule>,
    /// The widget's response field (GeeTest v3's form): filled, it passes the rule's element that holds it, or with
    /// none holding it the rule's only element in the document (final review). GeeTest's: the innermost widget of the
    /// version that holds it, or with none the version's only widget (plan E4b: all the rules of one `variant` count).
    #[serde(default)]
    pub token: Option<String>,
    /// The element shows by a part of it (plan E4b: GeeTest v4's bind root measures 1440x0 while its box shows, v3's
    /// bind panel the whole page): the first visible match within it, while the element's own style hides nothing; the
    /// captcha's box is that part's.
    #[serde(default)]
    pub shown: Option<String>,
    /// The widget's button (plan E4b): the first visible match within the element is where a person clicks it — the
    /// selector names the button's ready state too: none, not ready. A rule without one has nothing to click.
    #[serde(default)]
    pub button: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PageRule {
    pub status: Vec<u16>,
    #[serde(default)]
    pub header: Option<HeaderRule>,
    pub variant: String,
    pub task: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Vendor {
    pub id: String,
    #[serde(default)]
    pub frames: Vec<FrameRule>,
    #[serde(default)]
    pub scripts: Vec<ScriptRule>,
    #[serde(default)]
    pub containers: Vec<ContainerRule>,
    /// Selectors of the response field in the host page: filled means passed.
    #[serde(default)]
    pub tokens: Vec<String>,
    /// The page itself is the challenge (Cloudflare's 403 with cf-mitigated: challenge).
    #[serde(default)]
    pub challenge_page: Option<PageRule>,
}

/// A refusal page without a task (spec 3.3): detected and reported, never a captcha.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Block {
    pub vendor: String,
    pub status: Vec<u16>,
    #[serde(default)]
    pub header: Option<HeaderRule>,
    pub text: TextRule,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Pack {
    pub version: String,
    pub vendors: Vec<Vendor>,
    #[serde(default)]
    pub blocks: Vec<Block>,
}

impl Pack {
    pub fn from_json(json: &str) -> Result<Pack, String> {
        let mut pack: Pack = serde_json::from_str(json).map_err(|e| format!("signatures: {e}"))?;
        pack.check()?;
        Ok(pack)
    }

    fn check(&mut self) -> Result<(), String> {
        let mut ids: Vec<String> = Vec::new();
        for v in &mut self.vendors {
            if ids.contains(&v.id) {
                return Err(format!("{}: the vendor is there twice", v.id));
            }
            ids.push(v.id.clone());
            for (i, s) in v.scripts.iter().enumerate() {
                s.url.check(&format!("{}.scripts[{i}].url", v.id))?;
            }
            for (i, f) in v.frames.iter().enumerate() {
                let at = format!("{}.frames[{i}]", v.id);
                f.url.check(&format!("{at}.url"))?;
                for (j, x) in f.variants.iter().enumerate() {
                    x.url.check(&format!("{at}.variants[{j}].url"))?;
                    if let Some(s) = &x.script {
                        if !v.scripts.iter().any(|r| &r.id == s) {
                            return Err(format!("{at}.variants[{j}].script: no script rule {s}"));
                        }
                    }
                }
            }
            if let Some(h) = v.challenge_page.as_mut().and_then(|p| p.header.as_mut()) {
                h.name = h.name.to_ascii_lowercase();
            }
        }
        for b in &mut self.blocks {
            if let Some(h) = b.header.as_mut() {
                h.name = h.name.to_ascii_lowercase();
            }
        }
        Ok(())
    }

    /// The vendor and frame rule of a frame URL: the first that matches.
    pub fn frame(&self, url: &str) -> Option<(usize, usize)> {
        self.vendors
            .iter()
            .enumerate()
            .find_map(|(v, vendor)| vendor.frames.iter().position(|f| f.url.matches(url)).map(|f| (v, f)))
    }

    /// Lower-case names of the response headers the rules read: the browser sends only these.
    pub fn header_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .vendors
            .iter()
            .filter_map(|v| v.challenge_page.as_ref().and_then(|p| p.header.as_ref()))
            .chain(self.blocks.iter().filter_map(|b| b.header.as_ref()))
            .map(|h| h.name.clone())
            .collect();
        names.sort();
        names.dedup();
        names
    }
}

/// The pack built into the crate, parsed once.
pub fn builtin() -> Arc<Pack> {
    static PACK: OnceLock<Arc<Pack>> = OnceLock::new();
    PACK.get_or_init(|| Arc::new(Pack::from_json(BUILTIN).expect("the built-in signatures parse"))).clone()
}

static INSTALLED: RwLock<Option<Arc<Pack>>> = RwLock::new(None);

/// The pack in force: the last one installed (a signed update, plan E1b), else the built-in one.
pub fn current() -> Arc<Pack> {
    INSTALLED.read().ok().and_then(|p| p.clone()).unwrap_or_else(builtin)
}

/// A pack version `YYYY.MM.DD-N` as its date and number; None for any other.
fn version_key(version: &str) -> Option<(&str, u32)> {
    let (date, n) = version.split_once('-')?;
    let shape = date.len() == 10
        && date.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'.' } else { b.is_ascii_digit() });
    let n = if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) { n.parse().ok()? } else { return None };
    shape.then_some((date, n))
}

/// How pack version `a` orders against `b` (plan E4a, review): by the date, then by the number (-10 after -9); None
/// when either is no `YYYY.MM.DD-N`.
pub fn version_order(a: &str, b: &str) -> Option<Ordering> {
    Some(version_key(a)?.cmp(&version_key(b)?))
}

/// Puts `json` in force; detectors take it at their tab's next primary navigation (plan E1b-6). The pack is checked
/// whole first: a bad one changes nothing, nor does one older than the built-in pack (an update channel or a cache
/// that serves an old pack must not roll the built-in rules back, plan E4a). Its version.
pub fn install(json: &str) -> Result<String, String> {
    let pack = Pack::from_json(json)?;
    let floor = builtin();
    match version_order(&pack.version, &floor.version) {
        Some(Ordering::Less) => {
            return Err(format!("signatures: {} is older than the built-in pack {}", pack.version, floor.version))
        }
        None => return Err(format!("signatures: version `{}` is not YYYY.MM.DD-N", pack.version)),
        _ => {}
    }
    let version = pack.version.clone();
    *INSTALLED.write().map_err(|_| "signatures: the pack in force is poisoned".to_string())? = Some(Arc::new(pack));
    Ok(version)
}
