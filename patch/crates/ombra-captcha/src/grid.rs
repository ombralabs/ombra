//! The grid executor (plan E2b; captcha C114-C117): a reCAPTCHA v2 challenge played round by round as the lab's
//! solver plays it (qa/ombra_qa/captcha/solver.py; its waits and their live observations kept). A round reads the grid
//! in the challenge frame (SCRIPT: the lab's STATE_JS with the boxes of the tiles and the buttons), looks — the browser
//! captures the grid and asks the model (crates/ombra-grid) —, clicks the chosen tiles one at a time, follows a dynamic
//! grid's waves of new images, clicks «Verify» and reads the outcome; a grid it cannot play is reloaded. No I/O: the
//! series (solver.rs) hands it the probes' answers and the model's, it hands back the probe, the look and the click.
//! A round's class and type are reCAPTCHA's own when the browser caught its response for the grid's picture (plan E2c,
//! task 4c: metas), else the prompt's text (E2b).

use crate::event::Rect;
use crate::solver::{Click, Step};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// The local model's strategy (spec 4.3 p.3): the router's next one after the behavioral click.
pub const STRATEGY: &str = "local-model";
/// The task types the executor plays (the detector's names for grid.kind's 3x3, 3x3-dynamic and 4x4).
pub const KINDS: &[&str] = &["image-grid-3x3", "image-dynamic-3x3", "image-grid-4x4"];
/// A grid reCAPTCHA shows that the model does not play (4x2): reloaded like an unknown class (C117).
pub const RELOADED: &[&str] = &["image-grid-4x2"];
/// A verify's or a reload's outcome shows within this (solver.OUTCOME_MS).
pub const OUTCOME_MS: u64 = 10_000;
/// "Please try again." shows within this after the new grid (solver.INCORRECT_MS; observed ~2 s).
pub const INCORRECT_MS: u64 = 3_500;
/// An open grid whose images have not loaded this long is reloaded (solver.LOAD_MS).
pub const LOAD_MS: u64 = 20_000;
/// A dynamic grid's clicked tile has its new image within this (solver.REPLACE_MS) ...
pub const REPLACE_MS: u64 = 10_000;
/// ... and the new image has faded in after this (solver.FADE_MS).
pub const FADE_MS: u64 = 500;
/// A dynamic grid's «Verify» no sooner than this after its last replacement: reCAPTCHA answers an earlier one at once
/// with "dynamic-more" (solver.VERIFY_AFTER_REPLACE_MS; S1, S2).
pub const VERIFY_AFTER_REPLACE_MS: u64 = 2_000;
/// Replaced tiles looked at and clicked again at most this many times a round (solver.DYNAMIC_WAVES).
pub const DYNAMIC_WAVES: usize = 8;
/// The challenge closed this long with no pass is closed without a verdict (solver.CLOSED_MS) ...
pub const CLOSED_MS: u64 = 2_000;
/// ... and after a verify a late token still comes within this more (solver.CLOSED_GRACE_MS).
pub const CLOSED_GRACE_MS: u64 = 3_000;
/// The grid is read this often while a challenge is played (drivers.POLL_MS).
pub const POLL_MS: u64 = 250;
/// The model's classes (crates/ombra-grid's WORDS) by reCAPTCHA's Knowledge Graph id (MID; plan E2c, task 4c): the
/// class a round asks the model for, in its English name, whatever the prompt's language. Any other MID — taxis, a
/// school bus, vehicles… — names a class the model does not read: the look gets the MID, no class, and the grid is
/// reloaded (C117).
pub const CLASSES: &[(&str, &str)] = &[
    ("/m/0199g", "bicycle"),
    ("/m/019jd", "boat"),
    ("/m/015kr", "bridge"),
    ("/m/01bjv", "bus"),
    ("/m/0k4j", "car"),
    ("/m/01jk_4", "chimney"),
    ("/m/014xcs", "crosswalk"),
    ("/m/01pns0", "fire hydrant"),
    ("/m/04_sv", "motorcycle"),
    ("/m/09d_r", "mountain"),
    ("/m/0cdl1", "palm tree"),
    ("/m/015qbp", "parking meter"),
    ("/m/01lynh", "stairs"),
    ("/m/013xlm", "tractor"),
    ("/m/015qff", "traffic light"),
];
/// The grids of reCAPTCHA's responses a tab keeps, the last ones (a multicaptcha's response brings two or more).
pub const METAS: usize = 16;
/// The errors of a grid that stays after «Verify»: it is reloaded (solver.SAME_GRID; its timeout is OUTCOME_MS here,
/// its LLM refusal is gone with the reserve, C117).
const SAME_GRID: &[&str] = &["select-more", "dynamic-more", "select-something"];

/// The grid probe (read-only, the isolated world of spec 4.2): solver.py's STATE_JS, the tiles' and the buttons' boxes
/// (CSS px of the challenge frame) and each tile's image as a hash of its URL, not the URL; `payloads` — each tile's
/// picture as reCAPTCHA's response names it (plan E2c, task 4c; every tile's, E2c's final review: a dynamic grid's
/// replaced tile shows another): fnv of its URL's `p`, and "/<id>" after it for a multicaptcha's next grid (`id`),
/// empty without a `p`; `selected` — each tile's tick (a static grid's rc-imageselect-tileselected; E2c's final
/// review).
pub const SCRIPT: &str = r#"(() => {
const E = {"select-more": ".rc-imageselect-error-select-more", "dynamic-more": ".rc-imageselect-error-dynamic-more",
  "select-something": ".rc-imageselect-error-select-something", "incorrect": ".rc-imageselect-incorrect-response"};
const q = s => document.querySelector(s);
const shown = s => { const e = q(s); return !!e && e.offsetParent !== null && getComputedStyle(e).display !== 'none'; };
const text = s => (q(s) ? q(s).innerText : '').replace(/\s+/g, ' ').trim();
const box = e => { if (!e) return null; const r = e.getBoundingClientRect(); return {x: r.x, y: r.y, width: r.width, height: r.height}; };
const fnv = s => { let x = 0x811c9dc5; for (let i = 0; i < s.length; i++) { x ^= s.charCodeAt(i); x = Math.imul(x, 0x01000193); } return (x >>> 0).toString(16) + ':' + s.length; };
const pay = s => { try { const u = new URL(s).searchParams, p = u.get('p'), id = u.get('id'); return p ? fnv(p) + (id ? '/' + id : '') : ''; } catch (e) { return ''; } };
const table = q('table[class*="rc-imageselect-table-"]');
const tds = [...document.querySelectorAll('td.rc-imageselect-tile')];
const imgs = tds.map(td => td.querySelector('img'));
return {blocked: !!q('.rc-doscaptcha-header'), table: table ? table.className : '',
  prompt: text('.rc-imageselect-instructions'), target: text('.rc-imageselect-desc-wrapper strong'),
  tiles: tds.map(box), srcs: imgs.map(i => fnv(i ? i.src : '')), payloads: imgs.map(i => pay(i ? i.src : '')),
  selected: tds.map(td => td.classList.contains('rc-imageselect-tileselected')),
  done: imgs.map(i => !!i && i.complete && i.naturalWidth > 0),
  busy: tds.map(td => td.className.includes('dynamic-selected')),
  errors: Object.keys(E).filter(k => shown(E[k])),
  verify: box(q('#recaptcha-verify-button')), reload: box(q('#recaptcha-reload-button'))};
})()"#;

/// A grid probe for the browser to run in the challenge frame; its answer comes back through Solver::grid with `play`
/// and `seq`. The browser answers every probe — its result, or an error reply such as {"error": why} — however late;
/// one at a time is out (Play::advance).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Probe {
    pub captcha: u32,
    pub frame_id: String,
    pub play: u64,
    pub seq: u32,
    pub script: &'static str,
}

/// A look for the browser: capture the grid and ask the model `request` (crates/ombra-grid's Request); the answer comes
/// back through Solver::looked with `play` and `seq`. `rect` and the request's `tiles` are CSS px of the challenge frame
/// (the tiles from `rect`'s corner); the browser captures at the scale of the lab's screenshots and gives the model the
/// capture's width and height and the tiles in the capture's px, each the box the lab's screenshot of it cuts.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub captcha: u32,
    pub frame_id: String,
    pub play: u64,
    pub seq: u32,
    pub rect: Rect,
    pub request: serde_json::Value,
}

/// What the grid probe answers; anything else (an error reply) is no grid.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GridState {
    pub blocked: bool,
    pub table: String,
    pub prompt: String,
    pub target: String,
    pub tiles: Vec<Rect>,
    pub srcs: Vec<String>,
    pub payloads: Vec<String>,
    pub selected: Vec<bool>,
    pub done: Vec<bool>,
    pub busy: Vec<bool>,
    pub errors: Vec<String>,
    pub verify: Option<Rect>,
    pub reload: Option<Rect>,
}

/// One grid reCAPTCHA serves, as its response tells it (plan E2c, task 4c): which picture, the type, the class's MID.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Meta {
    /// The challenge frame whose request it answered (the browser's token of the frame).
    #[serde(skip)]
    pub frame: String,
    /// Its picture as the grid probe hashes it (SCRIPT's `payloads`): fnv of the payload id, "/<n>" for a
    /// multicaptcha's n-th grid past the first.
    pub payload: String,
    /// rresp[5]: imageselect, dynamic, tileselect or multicaptcha.
    #[serde(rename = "type")]
    pub kind_name: String,
    /// The task type it is (KINDS).
    pub kind: &'static str,
    pub mid: String,
    /// CLASSES' class of the MID; none — one the model does not read.
    pub class: Option<&'static str>,
}

/// A round's start for the debug log (plan E2c, task 4c): its task type, where its class and type came from — "meta",
/// reCAPTCHA's response for its picture, or "text", the prompt — and the class the model is asked for (by the MID;
/// none on the text path or for a MID the model does not read). No prompt, no token.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Round {
    pub captcha: u32,
    pub kind: &'static str,
    pub source: &'static str,
    pub class: Option<&'static str>,
}

/// SCRIPT's fnv: FNV-1a 32 over the UTF-16 code units, hex, then ":" and their count (word::SCRIPT's too).
pub(crate) fn fnv(s: &str) -> String {
    let x = s.encode_utf16().fold(0x811c_9dc5_u32, |x, c| (x ^ u32::from(c)).wrapping_mul(0x0100_0193));
    format!("{x:x}:{}", s.encode_utf16().count())
}

/// The grids a body of reCAPTCHA's /reload or /userverify serves, its request from challenge frame `frame` (plan E2c,
/// task 4c; the stand's bodies, qa/out/e2c-mid): `)]}'` and a JSON array — rresp, or uvresp whose [7] is the next
/// challenge's rresp after a wrong answer. rresp: [4] pmeta, [5] the type, [9] the payload id (the grid image's `p`);
/// pmeta [1] is [MID, _, _, rows, columns, …], a multicaptcha's [5][0] a list of them, one per grid. Fields it does
/// not read may come and go; anything else — another body (a pass, replaceimage's dresp, nocaptcha), a field missing
/// or of another kind, a grid whose rows and columns are not its type's — names no grid, and the round reads the
/// prompt's text as in E2b.
pub fn metas(frame: &str, body: &str) -> Vec<Meta> {
    let json = body.strip_prefix(")]}'").unwrap_or(body);
    let Ok(v) = serde_json::from_str::<Value>(json) else { return Vec::new() };
    let tag = |v: &Value| v.get(0).and_then(Value::as_str).map(str::to_owned);
    let rr = match tag(&v).as_deref() {
        Some("rresp") => &v,
        Some("uvresp") => match v.get(7) {
            Some(r) if tag(r).as_deref() == Some("rresp") => r,
            _ => return Vec::new(),
        },
        _ => return Vec::new(),
    };
    let name = rr.get(5).and_then(Value::as_str);
    let (Some(name), Some(p), Some(pmeta)) = (name, rr.get(9).and_then(Value::as_str), rr.get(4)) else {
        return Vec::new();
    };
    let (kind, n) = match name {
        "imageselect" => (KINDS[0], 3),
        "dynamic" => (KINDS[1], 3),
        "tileselect" | "multicaptcha" => (KINDS[2], 4),
        _ => return Vec::new(),
    };
    let grids = match (tag(pmeta).as_deref(), name) {
        (Some("pmeta"), "multicaptcha") => pmeta.get(5).and_then(|g| g.get(0)).and_then(Value::as_array).cloned(),
        (Some("pmeta"), _) => pmeta.get(1).map(|g| vec![g.clone()]),
        _ => None,
    };
    let one = |i: usize, g: &Value| {
        let mid = g.get(0)?.as_str()?;
        let fits = g.get(3)?.as_u64()? == n && g.get(4)?.as_u64()? == n;
        fits.then(|| Meta {
            frame: frame.to_owned(),
            payload: if i == 0 { fnv(p) } else { format!("{}/{}", fnv(p), i + 1) },
            kind_name: name.to_owned(),
            kind,
            mid: mid.to_owned(),
            class: CLASSES.iter().find(|(m, _)| *m == mid).map(|(_, c)| *c),
        })
    };
    match grids {
        Some(g) if !p.is_empty() && !g.is_empty() => {
            g.iter().enumerate().map(|(i, g)| one(i, g)).collect::<Option<_>>().unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

/// What tells one grid from the next (solver.signature): the table, the prompt, the tiles' images.
type Signature = (String, String, Vec<String>);

impl GridState {
    /// grid.kind as a task type: the 3x3 table (dynamic when the prompt says "none left") or the 4x4 one; None for
    /// any other (4x2, audio) or none.
    pub fn kind(&self) -> Option<&'static str> {
        let has = |c: &str| self.table.split_whitespace().any(|t| t == c);
        if has("rc-imageselect-table-33") {
            Some(if self.prompt.to_lowercase().contains("none left") { KINDS[1] } else { KINDS[0] })
        } else if has("rc-imageselect-table-44") {
            Some(KINDS[2])
        } else {
            None
        }
    }

    /// solver.py's `st["loaded"] and not st["busy"]`: every tile's image there, none being replaced — and as many tiles
    /// as the table has.
    fn loaded(&self) -> bool {
        let n = self.kind().map_or(self.tiles.len(), |k| side(k).pow(2));
        n > 0
            && self.tiles.len() == n
            && self.done.len() == n
            && self.done.iter().all(|&d| d)
            && !self.busy.iter().any(|&b| b)
    }

    fn signature(&self) -> Signature {
        (self.table.clone(), self.prompt.clone(), self.srcs.clone())
    }
}

fn side(kind: &str) -> usize {
    if kind == KINDS[2] {
        4
    } else {
        3
    }
}

fn center(r: &Rect) -> (f64, f64) {
    (r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// The model's answer (crates/ombra-grid's Answer), or the browser's: {"unavailable": why} — the library or its model
/// cannot be had —, {"error": why} — this look failed.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Answer {
    class: Option<String>,
    chosen: Vec<usize>,
    scores: Vec<f64>,
    error: Option<String>,
    unavailable: Option<String>,
}

#[derive(Debug)]
enum Phase {
    /// The next round: a loaded grid, then the look.
    Read,
    /// The look `seq` with the browser; `first`: the round's first (else a dynamic wave's, `among` its new tiles).
    Look { seq: u32, among: Vec<usize>, first: bool },
    /// The tiles to click, in order; the first one is with the browser while `clicking`.
    Tiles(Vec<usize>),
    /// The wave just clicked waits for its new images since `since`.
    Replace { since: u64 },
    /// New images fading in until `until`, then the next look.
    Fade { until: u64 },
    /// A dynamic grid's «Verify» waits until `until`.
    Settle { until: u64 },
    /// «Verify» with the browser; `before`: the grid as it was.
    Verify { before: Signature },
    /// The verify's outcome since `since`.
    Outcome { before: Signature, since: u64 },
    /// A new grid after «Verify»: "Please try again." may show until `until` (solver._outcome).
    NewGrid { until: u64 },
    /// The reload button with the browser.
    Reload { before: Signature },
    /// A new grid after the reload since `since`.
    Reloading { before: Signature, since: u64 },
}

/// One challenge frame document's play within an attempt.
#[derive(Debug)]
pub struct Play {
    captcha: u32,
    frame: String,
    document: u32,
    /// The play's generation (the solver's, a new one for each play: review F2): a reply to the probe, the look or
    /// the click of another play is dropped, whatever its seq.
    play: u64,
    phase: Phase,
    /// The last grid read; probe `asked` is out while `pending` — only its answer is taken, once (review F2).
    state: Option<GridState>,
    asked: u32,
    asked_at: Option<u64>,
    pending: bool,
    looks: u32,
    answer: Option<Answer>,
    /// A click is with the browser.
    clicking: bool,
    /// A «Verify» was clicked: a closing challenge may still bring a late token (CLOSED_GRACE_MS).
    verified: bool,
    /// `verified` as it was before the last «Verify» click was issued (restored if that click is called off).
    verified_before: bool,
    // The round.
    side: usize,
    dynamic: bool,
    /// Since when the open grid has not loaded.
    unloaded: Option<u64>,
    /// Waves of new images looked at this round.
    waves: usize,
    /// The tiles last clicked.
    wave: Vec<usize>,
    /// The tiles' images at the last look.
    srcs: Vec<String>,
    /// What the round's looks ask the model for: the class from reCAPTCHA's response, else the prompt's text.
    text: String,
    /// When the last wave's images were all new.
    replaced: Option<u64>,
    /// A person's pause stood the play (Play::stand).
    stood: bool,
}

impl Play {
    pub fn new(captcha: u32, frame: String, document: u32, play: u64) -> Play {
        Play {
            captcha, frame, document, play, phase: Phase::Read, state: None, asked: 0, asked_at: None,
            pending: false, looks: 0, answer: None, clicking: false, verified: false, verified_before: false, side: 3, dynamic: false,
            unloaded: None, waves: 0, wave: Vec::new(), srcs: Vec::new(), text: String::new(), replaced: None,
            stood: false,
        }
    }

    /// This play is of the challenge frame `frame`'s document `document`.
    pub fn of(&self, frame: &str, document: u32) -> bool {
        self.frame == frame && self.document == document
    }

    pub fn clicking(&self) -> bool {
        self.clicking
    }

    pub fn verified(&self) -> bool {
        self.verified
    }

    /// The browser called the click with it off before its press (a person's input, plan E2c): nothing of the round is
    /// spent — once the play goes on, the same tile, «Verify» or reload is clicked again. A called-off «Verify» was
    /// never pressed: the late-token grace is not owed for it. Contract: the caller must not report the called-off
    /// click's end through `clicked` afterwards.
    pub fn call_off(&mut self) {
        if self.clicking && matches!(self.phase, Phase::Verify { .. }) {
            self.verified = self.verified_before;
        }
        self.clicking = false;
    }

    /// A person's pause stands the play (E2c's final review): once it is over, the round starts again (advance).
    pub fn stand(&mut self) {
        self.stood = true;
    }

    /// The answer of this play's probe `seq` from the challenge frame `frame`: taken for the probe out only, once; an
    /// error reply frees the probe and keeps the grid read.
    pub fn probed(&mut self, frame: &str, play: u64, seq: u32, result: &str) {
        if frame == self.frame && play == self.play && self.pending && seq == self.asked {
            self.pending = false;
            if let Ok(st) = serde_json::from_str::<GridState>(result) {
                self.state = Some(st);
            }
        }
    }

    /// The answer to this play's look `seq`: the first one only.
    pub fn looked(&mut self, play: u64, seq: u32, answer: &str) {
        if play == self.play && self.answer.is_none() && matches!(self.phase, Phase::Look { seq: s, .. } if s == seq) {
            self.answer = Some(serde_json::from_str(answer).unwrap_or_else(|e| Answer {
                error: Some(format!("answer: {e}")),
                ..Answer::default()
            }));
        }
    }

    /// The click with the browser ended (made, or called off: the round goes on as the lab's after a lab-miss);
    /// `play`: the click's.
    pub fn clicked(&mut self, now: u64, play: u64) {
        if play != self.play || !std::mem::take(&mut self.clicking) {
            return;
        }
        self.phase = match std::mem::replace(&mut self.phase, Phase::Read) {
            Phase::Tiles(mut left) => {
                if !left.is_empty() {
                    left.remove(0);
                }
                Phase::Tiles(left)
            }
            // What follows «Verify» or the reload is read from probes asked after it only.
            Phase::Verify { before } => {
                (self.pending, self.state) = (false, None);
                Phase::Outcome { before, since: now }
            }
            Phase::Reload { before } => {
                (self.pending, self.state) = (false, None);
                Phase::Reloading { before, since: now }
            }
            p => p,
        };
    }

    /// Where `aim` is now (CSS px of the challenge frame): tile `tile` while its image is the one looked at, «Verify»,
    /// the reload button; None once it is gone.
    pub fn aim(&self, aim: &str, tile: Option<usize>) -> Option<(f64, f64)> {
        let st = self.state.as_ref()?;
        match aim {
            "tile" => {
                let i = tile?;
                if st.srcs.get(i) != self.srcs.get(i) {
                    return None;
                }
                st.tiles.get(i).map(center)
            }
            "verify" => st.verify.as_ref().map(center),
            "reload" => st.reload.as_ref().map(center),
            _ => None,
        }
    }

    /// One step at `now`: the probe due, then the round's move. Some(reason) when the series fails: blocked, a task the
    /// policy's `types` leave out (unsupported-task), the model unavailable (model-unavailable). `metas`: the grids of
    /// reCAPTCHA's responses the tab caught (Solver::response).
    pub fn advance(&mut self, now: u64, types: Option<&[String]>, metas: &[Meta], out: &mut Step)
                   -> Option<&'static str> {
        // After a person's pause (E2c's final review) the grid may not be the one the round's plan was made for — tiles
        // ticked, a reload, a «Verify» —: once no click of it is out, the round starts again from a fresh probe and
        // look, its attempt kept. What waits for the grid to change after the module's own «Verify» or reload goes on
        // waiting: it reads the grid afresh once it does.
        if self.stood && !self.clicking {
            self.stood = false;
            (self.pending, self.state, self.answer) = (false, None, None);
            if !matches!(self.phase, Phase::Outcome { .. } | Phase::NewGrid { .. } | Phase::Reloading { .. }) {
                self.phase = Phase::Read;
            }
        }
        // One probe out at a time, answerable while this play lives (review F2): the browser answers each one, a
        // result or an error reply; a frame whose document is lost meanwhile is a document change — a new play —, and
        // a renderer that never answers is bounded by the series' budget (C70). The probe out when a «Verify» or
        // reload click ends is given up (clicked): what follows the click is read from probes asked after it, and no
        // such click comes before the grid is read again.
        if !self.pending && self.asked_at.map_or(true, |t| now >= t + POLL_MS) {
            self.asked += 1;
            self.asked_at = Some(now);
            self.pending = true;
            out.probe = Some(Probe {
                captcha: self.captcha,
                frame_id: self.frame.clone(),
                play: self.play,
                seq: self.asked,
                script: SCRIPT,
            });
        }
        let st = self.state.clone()?;
        if st.blocked {
            return Some("blocked");
        }
        if self.clicking {
            return None;
        }
        match std::mem::replace(&mut self.phase, Phase::Read) {
            Phase::Read => return self.read(now, &st, types, metas, out),
            Phase::Look { seq, among, first } => match self.answer.take() {
                None => self.phase = Phase::Look { seq, among, first },
                Some(a) if a.unavailable.is_some() => return Some("model-unavailable"),
                // A look that failed, or a prompt the model does not know (C117): another grid.
                Some(a) if a.error.is_some() || a.class.is_none() => self.reload(&st, out),
                Some(a) => {
                    // The tiles whose tick is not the model's choice (E2c's final review): a chosen one not ticked, a
                    // ticked one not chosen — a person's in a pause; a dynamic grid's new images carry no tick.
                    let ticked = |i: &usize| st.selected.get(*i) == Some(&true);
                    let mut picked: Vec<usize> =
                        among.iter().copied().filter(|i| a.chosen.contains(i) != ticked(i)).collect();
                    // The forced pick (solver.py, the controller's S2 ruling): a dynamic grid's first wave of new
                    // images always has a target — the tile the model scored highest.
                    if picked.is_empty() && !first && self.waves == 0 {
                        let score = |i: usize| a.scores.get(i).copied().unwrap_or(0.0);
                        picked = among.iter().copied().reduce(|best, i| if score(i) > score(best) { i } else { best })
                            .into_iter().collect();
                    }
                    if !first {
                        self.waves += 1;
                    }
                    self.wave.clone_from(&picked);
                    self.phase = Phase::Tiles(picked);
                    self.click_next(now, &st, out);
                }
            },
            Phase::Tiles(left) => {
                self.phase = Phase::Tiles(left);
                self.click_next(now, &st, out);
            }
            Phase::Replace { since } => {
                let new = |i: &usize| {
                    st.srcs.get(*i).is_some_and(|s| Some(s) != self.srcs.get(*i))
                        && st.done.get(*i) == Some(&true)
                        && st.busy.get(*i) == Some(&false)
                };
                if self.wave.iter().all(new) {
                    self.replaced = Some(now);
                    self.phase = Phase::Fade { until: now + FADE_MS };
                } else if now >= since + REPLACE_MS {
                    self.verify_after_waves(now, &st, out); // a clicked tile was not replaced
                } else {
                    self.phase = Phase::Replace { since };
                }
            }
            Phase::Fade { until } if now >= until => self.look(&st, self.wave.clone(), false, out),
            Phase::Settle { until } if now >= until => self.verify(&st, out),
            Phase::Outcome { before, since } => {
                if st.signature() != before {
                    self.phase = Phase::NewGrid { until: now + INCORRECT_MS };
                } else if st.errors.iter().any(|e| SAME_GRID.contains(&e.as_str())) || now >= since + OUTCOME_MS {
                    self.reload(&st, out); // the same grid: an error, or no outcome at all
                } else {
                    self.phase = Phase::Outcome { before, since };
                }
            }
            Phase::NewGrid { until } if now < until && !st.errors.iter().any(|e| e == "incorrect") => {
                self.phase = Phase::NewGrid { until };
            }
            Phase::NewGrid { .. } => {}
            Phase::Reloading { before, since } if st.signature() == before && now < since + OUTCOME_MS => {
                self.phase = Phase::Reloading { before, since };
            }
            Phase::Reloading { .. } => {}
            // A «Verify» or reload click called off (call_off): clicked again.
            Phase::Verify { .. } => self.verify(&st, out),
            Phase::Reload { .. } => self.reload(&st, out),
            p => self.phase = p,
        }
        None
    }

    fn read(&mut self, now: u64, st: &GridState, types: Option<&[String]>, metas: &[Meta], out: &mut Step)
            -> Option<&'static str> {
        if !st.loaded() {
            let since = *self.unloaded.get_or_insert(now);
            if now >= since + LOAD_MS {
                self.unloaded = None;
                self.reload(st, out);
            }
            return None;
        }
        self.unloaded = None;
        // 4x2, or no grid at all: the model plays none of them (C117).
        let Some(table) = st.kind() else {
            self.reload(st, out);
            return None;
        };
        // reCAPTCHA's own type and class of this picture (plan E2c, task 4c), when its table agrees; else the prompt's
        // (E2b): grid.kind, and the target, else the whole prompt, for the model's words (the lab's Brain.target).
        // Any tile of the picture names it (E2c's final review): a dynamic grid's replaced tiles show others.
        let meta = metas.iter().rev().find(|m| {
            m.frame == self.frame && side(m.kind) == side(table) && st.payloads.contains(&m.payload)
        });
        let kind = meta.map_or(table, |m| m.kind);
        self.text = match meta {
            Some(m) => m.class.unwrap_or(&m.mid).to_owned(),
            None if st.target.is_empty() => st.prompt.clone(),
            None => st.target.clone(),
        };
        // The policy's types, by the round's own kind (the series let either 3x3 type in, C131).
        if types.is_some_and(|t| !t.iter().any(|x| x == kind)) {
            return Some("unsupported-task");
        }
        out.round = Some(Round {
            captcha: self.captcha,
            kind,
            source: if meta.is_some() { "meta" } else { "text" },
            class: meta.and_then(|m| m.class),
        });
        self.side = side(kind);
        self.dynamic = kind == KINDS[1];
        self.waves = 0;
        self.wave.clear();
        self.replaced = None;
        self.look(st, (0..self.side * self.side).collect(), true, out);
        None
    }

    /// The look at the grid as it is now: every tile captured, the model asked about `among`.
    fn look(&mut self, st: &GridState, among: Vec<usize>, first: bool, out: &mut Step) {
        let x0 = st.tiles.iter().map(|t| t.x).fold(f64::INFINITY, f64::min).floor();
        let y0 = st.tiles.iter().map(|t| t.y).fold(f64::INFINITY, f64::min).floor();
        let x1 = st.tiles.iter().map(|t| t.x + t.width).fold(f64::NEG_INFINITY, f64::max).ceil();
        let y1 = st.tiles.iter().map(|t| t.y + t.height).fold(f64::NEG_INFINITY, f64::max).ceil();
        let tiles: Vec<[f64; 4]> = st.tiles.iter().map(|t| [t.x - x0, t.y - y0, t.width, t.height]).collect();
        self.looks += 1;
        self.srcs.clone_from(&st.srcs);
        out.look = Some(Look {
            captcha: self.captcha,
            frame_id: self.frame.clone(),
            play: self.play,
            seq: self.looks,
            rect: Rect { x: x0, y: y0, width: x1 - x0, height: y1 - y0 },
            request: json!({"grid": self.side, "text": self.text, "among": among, "tiles": tiles}),
        });
        self.phase = Phase::Look { seq: self.looks, among, first };
    }

    fn click(&mut self, at: (f64, f64), aim: &'static str, tile: Option<usize>, out: &mut Step) {
        self.clicking = true;
        out.clicks.push(Click {
            captcha: self.captcha,
            frame_id: self.frame.clone(),
            x: at.0,
            y: at.1,
            aim: Some(aim),
            tile,
            play: self.play,
            drag: None,
        });
    }

    /// The next chosen tile, else what follows the clicks: the dynamic grid's wave, or «Verify».
    fn click_next(&mut self, now: u64, st: &GridState, out: &mut Step) {
        let next = match &self.phase {
            Phase::Tiles(left) => left.first().copied(),
            _ => return,
        };
        match next {
            Some(i) => match st.tiles.get(i).map(center) {
                Some(at) => self.click(at, "tile", Some(i), out),
                None => {
                    // A tile the grid no longer has: the next one.
                    if let Phase::Tiles(left) = &mut self.phase {
                        left.remove(0);
                    }
                }
            },
            None if self.dynamic && !self.wave.is_empty() && self.waves < DYNAMIC_WAVES => {
                self.phase = Phase::Replace { since: now };
            }
            None => self.verify_after_waves(now, st, out),
        }
    }

    /// «Verify», no sooner than VERIFY_AFTER_REPLACE_MS after the last new images.
    fn verify_after_waves(&mut self, now: u64, st: &GridState, out: &mut Step) {
        match self.replaced {
            Some(t) if now < t + VERIFY_AFTER_REPLACE_MS => self.phase = Phase::Settle { until: t + VERIFY_AFTER_REPLACE_MS },
            _ => self.verify(st, out),
        }
    }

    fn verify(&mut self, st: &GridState, out: &mut Step) {
        match &st.verify {
            Some(r) => {
                self.verified_before = self.verified;
                self.verified = true;
                self.phase = Phase::Verify { before: st.signature() };
                self.click(center(r), "verify", None, out);
            }
            None => self.reload(st, out),
        }
    }

    /// Another grid (solver._reload); without a reload button the round reads the grid again.
    fn reload(&mut self, st: &GridState, out: &mut Step) {
        match &st.reload {
            Some(r) => {
                self.phase = Phase::Reload { before: st.signature() };
                self.click(center(r), "reload", None, out);
            }
            None => self.phase = Phase::Read,
        }
    }
}
