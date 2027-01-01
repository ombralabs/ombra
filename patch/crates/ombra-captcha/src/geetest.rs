//! GeeTest v3 and v4 by their responses (plan E4a-3..E4a-7): every request of GeeTest's widget is a JSONP `<script>`
//! GET to its API hosts; the browser copies the bodies of the endpoints named here (`endpoint`) to the detector
//! (`Detector::response`), which reads from them what the markup tells late or not at all — the kind of the task
//! (known at v4's /load, before the box opens), a new round, GeeTest's own pass or failure, a board task's board
//! (plan E4c-2: match's and winlinze's `ques`) and a slide task's piece row (plan E4d-2: v4 /load's and v3 get.php's
//! `ypos`) — and which static pictures are a slide or an icon task's bodies (`picture`, plans E4d2, 4д-3б). The
//! prompt's text is never read: the kind comes from endpoints and markup (plan E4a-4).

use serde::Serialize;
use serde_json::{Map, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Version {
    V3,
    V4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Endpoint {
    Load,
    Verify,
    GetType,
    Get,
    Ajax,
    Refresh,
}

/// v4's API hosts: gt4.js's own and the two fallbacks it lists.
const V4_HOSTS: &[&str] = &["gcaptcha4.geetest.com", "gcaptcha4.geevisit.com", "gcaptcha4.gsensebot.com"];
/// v4's static hosts (its /load's `static_servers`): its slide and icon pictures come from them (plans E4d2, 4д-3б).
const V4_STATIC: &[&str] = &["static.geetest.com", "static.geevisit.com"];
/// v3's API hosts: gt.js's own (gettype, the first get) and the one its get.php names (`api_server`).
const V3_HOSTS: &[&str] = &["api.geetest.com", "apiv6.geetest.com", "api-na.geetest.com", "api.geevisit.com"];

/// The GeeTest endpoint of `url`: https, an exact host on the default port (no port, no user info) and an exact path;
/// the query is not looked at. None for anything else.
pub fn endpoint(url: &str) -> Option<(Version, Endpoint)> {
    let rest = url.strip_prefix("https://")?;
    let cut = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let (host, tail) = rest.split_at(cut);
    let path = &tail[..tail.find(['?', '#']).unwrap_or(tail.len())];
    let (v4, v3) = (V4_HOSTS.contains(&host), V3_HOSTS.contains(&host));
    match path {
        "/load" if v4 => Some((Version::V4, Endpoint::Load)),
        "/verify" if v4 => Some((Version::V4, Endpoint::Verify)),
        "/gettype.php" if v3 => Some((Version::V3, Endpoint::GetType)),
        "/get.php" if v3 => Some((Version::V3, Endpoint::Get)),
        "/ajax.php" if v3 => Some((Version::V3, Endpoint::Ajax)),
        "/refresh.php" if v3 => Some((Version::V3, Endpoint::Refresh)),
        _ => None,
    }
}

/// The pictures of v4's slide task (plan E4d2): the background with its gap darkened in place, and the piece; of its
/// icon task (plan 4д-3б): the picture (/load's `imgs`) and a glyph of the prompt (one of its `ques`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Picture {
    Bg,
    Slice,
    Icon,
    Glyph,
}

/// A v4 slide or icon picture at `url` (plan E4d2; recon 2026-10-22; plan 4д-3б): https, a static host on the default
/// port, a path `shape` names, no query or fragment — which picture, and its path as /load names it (no leading
/// slash). None for anything else.
pub fn picture(url: &str) -> Option<(Picture, &str)> {
    let (host, path) = url.strip_prefix("https://")?.split_once('/')?;
    if !V4_STATIC.contains(&host) || path.contains(['?', '#']) {
        return None;
    }
    shape(path).map(|p| (p, path))
}

/// The picture a /load path names when it is a slide task's — `captcha_v4/…/slide/…/{bg,slice}/<name>.png` — or an icon
/// task's: its picture `captcha_v4/…/icon/…/<name>.jpg`, a glyph `static_resources/icon/…/<name>.png`. Never with `..`.
fn shape(path: &str) -> Option<Picture> {
    let (dir, file) = path.rsplit_once('/')?;
    let (up, kind) = dir.rsplit_once('/')?;
    let ext = |e: &str| file.len() > 4 && file.ends_with(e) && !path.contains("..");
    let v4 = path.starts_with("captcha_v4/");
    let slide = v4 && up.contains("/slide/") && ext(".png");
    match kind {
        "bg" if slide => Some(Picture::Bg),
        "slice" if slide => Some(Picture::Slice),
        _ if v4 && dir.contains("/icon/") && ext(".jpg") => Some(Picture::Icon),
        _ if dir.starts_with("static_resources/icon/") && ext(".png") => Some(Picture::Glyph),
        _ => None,
    }
}

/// The value of `key` in `url`'s query as sent (GeeTest's challenges are hex: nothing to decode).
fn query<'a>(url: &'a str, key: &str) -> Option<&'a str> {
    let q = url.split_once('?')?.1;
    let q = &q[..q.find('#').unwrap_or(q.len())];
    q.split('&').find_map(|kv| kv.strip_prefix(key)?.strip_prefix('='))
}

/// The JSON of a JSONP body `name(` JSON `)`, a `;` after it allowed, or of a bare JSON object; None for anything else.
pub fn unwrap_jsonp(body: &str) -> Option<&str> {
    let body = body.trim();
    if body.starts_with('{') {
        return Some(body);
    }
    let open = body.find('(')?;
    let name = &body[..open];
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$') {
        return None;
    }
    let inner = &body[open + 1..];
    let inner = inner.strip_suffix(';').unwrap_or(inner).trim_end();
    Some(inner.strip_suffix(')')?.trim())
}

/// What one response tells (plan E4a-3, E4a-5).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Seen {
    /// The task type (E4a-3); Some only when the response names one.
    pub kind: Option<String>,
    /// GeeTest's own name: v4 captcha_type or /verify result, v3 gettype type, ajax result or pic_type.
    pub raw: Option<String>,
    /// The response carries a challenge: a new round.
    pub round: bool,
    /// v4 /verify and v3's flat ajax.php verdict (plan E4d-3): Some(true) success, Some(false) fail; None otherwise —
    /// v3's forbidden and abuse (`raw`) are no verdict on a task: GeeTest's widget is dead (error_113).
    pub passed: Option<bool>,
    /// v4 /load: a new lot — a pass before it no longer holds.
    pub reset: bool,
    /// v4 /load and /verify: the lot (data.lot_number) — which challenge a verdict answers; never in the debug line.
    pub lot: Option<String>,
    /// v4 /load of a board task (plan E4c-2): its board, serial 0 (the detector numbers it); its values never in the
    /// debug line, its size only.
    pub board: Option<Board>,
    /// v4 /load and v3 get.php/refresh.php of a slide task (plan E4d-2): its piece's row, serial 0 (the detector
    /// numbers it); never in the debug line.
    pub slide: Option<Slide>,
    /// v3's slide get.php: its `so` (None: not named); refresh.php names none — the widget's stays (the detector's,
    /// Codex plan review 2).
    pub so: Option<u64>,
    /// v3: the challenge a slide get.php/refresh.php answers (its body's, else its request's) or a flat ajax.php asks
    /// about (its request's) — the detector ties a verdict to its task by it (Codex plan review 3); kept in memory
    /// only, never in the debug line nor an event.
    pub challenge: Option<String>,
}

/// A board task's board as v4's /load serves it (plan E4c-2): the task type (icon-swap: match, icon-gobang: winlinze),
/// its cells row by row (`ques`; match: an icon 0..=9 in each, winlinze: 0 an empty cell, else a piece) and its serial
/// in the tab — a number of its own for every board /load the detector keeps, a refresh of the same lot too. A word
/// task (plan E4e1: text-click) is one too, with no cells: its `pictures` — /load's `imgs`, then each of its `ques` —
/// by their paths' hashes (grid::fnv, as the word probe hashes what the box shows); so are a nine task (plan E4e2:
/// icon-grid-3x3: its composite and its icon) and an icon task (plan 4д-3б: icon-click, word's shape: its picture and
/// its prompt's three glyphs); the boards' are none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Board {
    pub kind: &'static str,
    pub cells: Vec<Vec<u8>>,
    pub serial: u32,
    pub pictures: Vec<String>,
}

/// A slide task as GeeTest serves it (plan E4d-2): the version, the top of the piece in the picture's px (`ypos`: v4's
/// 300x200 picture, v3's 260x160), its serial in the tab — a number of its own for every slide answer the detector
/// keeps (a refusal's or a refresh's new picture too) —, its `index`: the slide pictures its host frame's document got
/// of its version up to it, kept or not (1: the document's first; addendum at the review cap: the solver's ownership
/// chain; in memory only, never in an event nor the debug line) — and `dead`: v3's ajax.php answered forbidden or abuse
/// (plan E4d-3; error_113: the widget is dead until the site starts it again) — and v4's `bg` and `slice`: its pictures'
/// paths as /load names them (plan E4d2: their bodies are kept by them; None: not named so, the screen path), never in
/// an event nor the debug line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slide {
    pub version: Version,
    pub ypos: u32,
    pub serial: u32,
    pub index: u32,
    pub dead: bool,
    pub bg: Option<String>,
    pub slice: Option<String>,
}

/// The slide task of a v4 /load `slide` or a v3 slide get.php/refresh.php body (plan E4d-2), only as recorded: an
/// integer `ypos` with the piece inside the picture — v4 0..=120 (its 80 px piece in 200), v3 0..=110 (a 50-64 px
/// piece in 160) —; v3 also `xpos` 0. v3's `so` is the widget's, not the answer's (the detector's: its get.php's, a
/// refresh inherits it). Anything else is no task: handed off, never a guess.
pub fn slide(version: Version, data: &Map<String, Value>) -> Option<Slide> {
    let int = |key: &str| data.get(key).and_then(Value::as_u64);
    let ypos = int("ypos")?;
    let ok = match version {
        Version::V4 => ypos <= 120,
        Version::V3 => ypos <= 110 && int("xpos") == Some(0),
    };
    let path = |key: &str, kind| {
        data.get(key).and_then(Value::as_str).filter(|p| version == Version::V4 && shape(p) == Some(kind)).map(str::to_string)
    };
    let (bg, slice) = (path("bg", Picture::Bg), path("slice", Picture::Slice));
    ok.then_some(Slide { version, ypos: ypos as u32, serial: 0, index: 0, dead: false, bg, slice })
}

/// The board of a v4 /load named `name` (plan E4c-2): `ques` exactly 3x3 for match, 5x5 for winlinze, every cell an
/// integer 0..=9 — anything else (another size, a ragged row, a negative, a fraction, a string, none) is no board. A
/// word or icon /load (plans E4e1, 4д-3б): its `imgs` a path and its `ques` three — else no task; a nine /load (plan
/// E4e2): its `imgs` a path, its `ques` one and its `nine_nums` 3 (all the recon's) — else no task.
pub fn board(name: &str, data: &Map<String, Value>) -> Option<Board> {
    let n = match name {
        "match" => 3,
        "winlinze" => 5,
        "word" | "icon" | "nine" => {
            if name == "nine" && data.get("nine_nums").and_then(Value::as_u64) != Some(3) {
                return None;
            }
            let glyphs = if name == "nine" { 1 } else { 3 };
            let ques = data.get("ques")?.as_array().filter(|q| q.len() == glyphs)?;
            let paths = std::iter::once(data.get("imgs")?).chain(ques).map(Value::as_str).collect::<Option<Vec<_>>>()?;
            let pictures = paths.into_iter().map(crate::grid::fnv).collect();
            return Some(Board { kind: v4_kind(name), cells: Vec::new(), serial: 0, pictures });
        }
        _ => return None,
    };
    let rows = data.get("ques")?.as_array().filter(|r| r.len() == n)?;
    let cells = rows
        .iter()
        .map(|r| {
            let r = r.as_array().filter(|r| r.len() == n)?;
            r.iter().map(|v| v.as_u64().filter(|v| *v <= 9).map(|v| v as u8)).collect::<Option<Vec<u8>>>()
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Board { kind: v4_kind(name), cells, serial: 0, pictures: Vec::new() })
}

/// v4's captcha_type as a task type (E4a-3).
pub fn v4_kind(name: &str) -> &'static str {
    match name {
        "ai" => "checkbox",
        "slide" => "slider",
        "icon" => "icon-click",
        "word" => "text-click",
        "phrase" => "text-order",
        "nine" => "icon-grid-3x3",
        "match" => "icon-swap",
        "winlinze" => "icon-gobang",
        "space" => "spatial",
        "voice" => "audio",
        _ => "unknown",
    }
}

/// v3's click task (get.php pic_type) as a task type (E4a-3).
pub fn v3_click_kind(name: &str) -> &'static str {
    match name {
        "icon" => "icon-click",
        "word" => "text-click",
        "phrase" => "text-order",
        "nine" => "icon-grid-3x3",
        "space" => "spatial",
        _ => "unknown",
    }
}

/// A response of GeeTest's endpoint `url`: its version, endpoint and what it tells. None when `url` is no GeeTest
/// endpoint or the body is no JSON object (plain or JSONP).
pub fn read(url: &str, body: &str) -> Option<(Version, Endpoint, Seen)> {
    let (version, endpoint) = endpoint(url)?;
    let json: Value = serde_json::from_str(unwrap_jsonp(body)?).ok()?;
    let top = json.as_object()?;
    // v4 and v3's gettype answer in {"status", "data"} and nothing else counts; v3's ajax too, but for its slide
    // verdict, which is flat (plan E4d-3); v3's get and refresh are flat or wrapped.
    let data: &Map<String, Value> = match endpoint {
        Endpoint::Ajax if top.get("success").is_some_and(Value::is_u64) => top,
        // get and refresh: flat as recorded for slide; the click task's was never captured, so a `data` wrapper is read too.
        Endpoint::Get | Endpoint::Refresh => top
            .get("data")
            .and_then(Value::as_object)
            .filter(|d| d.contains_key("pic_type") || d.contains_key("fullbg"))
            .unwrap_or(top),
        _ => top.get("data").and_then(Value::as_object)?,
    };
    let text = |key: &str| data.get(key).and_then(Value::as_str).map(str::to_string);
    let mut seen = Seen::default();
    match endpoint {
        Endpoint::Load => {
            if let Some(name) = text("captcha_type") {
                seen.kind = Some(v4_kind(&name).to_string());
                seen.round = name != "ai"; // ai passes without a task (or shows a kind on the next /load)
                seen.reset = true;
                seen.board = board(&name, data);
                seen.slide = if name == "slide" { slide(Version::V4, data) } else { None };
                seen.raw = Some(name);
                seen.lot = text("lot_number");
            }
        }
        Endpoint::Verify => {
            seen.lot = text("lot_number");
            seen.raw = text("result");
            seen.passed = match seen.raw.as_deref() {
                Some("success") => Some(true),
                Some("fail") => Some(false),
                _ => None, // forbidden, continue, reset, error: no verdict on a task
            };
        }
        // v3's slide verdict (plan E4d-3): success 1 a pass, 0 with fail a refusal (the same picture, a retry allowed);
        // forbidden or abuse no verdict on the task (the detector kills the slide).
        Endpoint::Ajax if data.contains_key("success") => {
            seen.raw = text("message");
            seen.challenge = query(url, "challenge").map(str::to_string);
            seen.passed = match (data.get("success").and_then(Value::as_u64), seen.raw.as_deref()) {
                (Some(1), _) => Some(true),
                (Some(0), Some("fail")) => Some(false),
                _ => None,
            };
        }
        // gettype's fullpage and ajax's click name no kind yet: the rule's stays, or the get that follows tells.
        Endpoint::GetType | Endpoint::Ajax => {
            seen.raw = text(if endpoint == Endpoint::GetType { "type" } else { "result" });
            seen.kind = (seen.raw.as_deref() == Some("slide")).then(|| "slider".to_string());
        }
        Endpoint::Get | Endpoint::Refresh => {
            if let Some(pic) = text("pic_type") {
                seen.kind = Some(v3_click_kind(&pic).to_string());
                seen.round = true;
                seen.raw = Some(pic);
            } else if data.get("fullbg").is_some_and(Value::is_string) {
                seen.kind = Some("slider".to_string());
                seen.round = true;
                seen.slide = slide(Version::V3, data);
                seen.so = data.get("so").and_then(Value::as_u64).filter(|_| endpoint == Endpoint::Get);
                seen.challenge = text("challenge").or_else(|| query(url, "challenge").map(str::to_string));
            }
        }
    }
    Some((version, endpoint, seen))
}
