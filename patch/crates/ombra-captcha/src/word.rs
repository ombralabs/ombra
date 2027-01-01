//! GeeTest v4's word task (plan E4e1): click the prompt's three Chinese characters in its order, then OK. The task is
//! GeeTest's own /load (geetest::board: `word`, kept by the detector — CaptchaInfo.board, with its pictures' hashes);
//! the characters and where they are drawn a look at the widget as the user sees it — the browser's capture of the
//! picture and the prompt strip, read by the grid library's word model (crates/ombra-grid: ombra_grid_word); the move
//! the persona's hand: a click on each character's point, then one on OK. The page's DOM is the task's geometry and its
//! check, never its source (SCRIPT, `drawn`): the look and the clicks are made only while the probe shows this very
//! task's picture and prompt. A look not sure — the prompt not read as three characters, one of them under P_MIN, two
//! points closer than SEP_MIN, a look that failed — presses GeeTest's refresh (another task, the same attempt) while the
//! series has REFRESH_MAX of them, else the task is handed off. No I/O: the series (solver.rs) hands the play the
//! probes', the look's and the clicks' ends, the play hands back the probe, the look and the clicks.
//!
//! GeeTest v4's icon task (plan 4д-3б: `icon`, icon-click) is word's second mode — its box, probe, timers, OK and
//! refresh are word's; the play tells it by its task's kind. Only the look and its judge differ: the look is word's
//! capture with the key `icon` and the task's serial — the glue hands the grid library's icon model (ombra_grid_icon)
//! the task's own four bodies the detector kept (Detector::icon_look: the picture, the prompt's three glyphs), never
//! the capture —, and its answer is the library's (judge_icon): sure, or GeeTest's refresh.

use crate::board::{Turn, View};
use crate::event::Rect;
use crate::geetest::Board;
use crate::grid::{self, Look, Probe, POLL_MS};
use crate::solver::{Before, Click, Played, Step};
use serde::Deserialize;
use serde_json::json;

/// The word strategy: the local model's, as the grid's (spec 4.3 p.3) — after the behavioral click on GeeTest's button,
/// or the first on a box shown without one (bind).
pub const STRATEGY: &str = grid::STRATEGY;
/// The task types played (geetest::v4_kind's word and icon).
pub const KINDS: &[&str] = &["text-click", "icon-click"];
/// From the task drawn as served to the look: its picture painted (the recon: the box fades in with it).
pub const LOOK_MS: u64 = 1_000;
/// From the task drawn as served to the first click at the earliest: a person reads three characters — or icons — and
/// finds them.
pub const READ_MS: u64 = 2_500;
/// From a click's end to the next character's (or icon's) click.
pub const GAP_MS: u64 = 500;
/// From the third character's (or icon's) click to OK.
pub const SUBMIT_MS: u64 = 600;
/// The task drawn as served within this of its arrival, the look again drawn within this of its time, OK enabled within
/// this of its time — else the task is handed off (OK: the move lost).
pub const DRAW_MS: u64 = 10_000;
/// The look's answer within this of its asking (the word model takes 2-6 s on one thread, icon's ≈ 70 ms at p95), else
/// the task is handed off.
pub const ANSWER_MS: u64 = 15_000;
/// After OK or the refresh: GeeTest's pass, its refusal's next task or the refresh's within this — else no more moves;
/// the refresh's next task while the box still shows: within the budget (a refresh is no move; final review 4д-2, I-2).
pub const OUTCOME_MS: u64 = 10_000;
/// The same click refused (unpressed) this many times in a row, and once more: the move on this task is lost (as the
/// board's) — the first character's or the refresh's, nothing pressed: the task is handed off (final review 4д-2, M-4).
pub const UNPRESSED_MAX: u32 = 3;
/// Sure (plan E4e1; the recon's 25 tasks and the study's negatives): every character's probability at least P_MIN,
/// the three points at least SEP_MIN picture px apart, the prompt read as three characters. Else GeeTest's refresh, at
/// most REFRESH_MAX a series — one count for word, nine and icon tasks (solver.rs: Series.refreshes); a refresh is no
/// attempt. Icon's sure is its library's own rule (judge_icon).
pub const P_MIN: f64 = 0.1;
pub const SEP_MIN: f64 = 24.0;
pub const REFRESH_MAX: u32 = 3;
/// The picture's size the word and icon models' points are fractions of (GeeTest's 300 x 200).
pub const PICTURE: (f64, f64) = (300.0, 200.0);
/// The prompt strip the look captures: the prompt's box and this many CSS px around it (the study read its ink with 4).
pub const PROMPT_PAD: f64 = 4.0;

/// The word probe (read-only, the isolated world of spec 4.2), run in the widget's host frame: the one shown box with a
/// click task (`.geetest_box` holding `.geetest_subitem.geetest_click`; none or two: `picture` null) — its picture
/// `.geetest_bg` (its box and its background image's path as fnv, grid::SCRIPT's hash), the prompt `.geetest_ques_tips`
/// (its box, each glyph image's path as fnv and whether all are loaded), OK `.geetest_submit` (its box; enabled:
/// without `geetest_disable`) and the refresh button `.geetest_refresh` —; the viewport's size. GeeTest names each
/// element geetest_<name>_<hash> and geetest_<name> (recon qa/out/g-recon/gt4-word-1, DOM snapshots): the plain class.
pub const SCRIPT: &str = r#"(() => {
const shown = e => { if (!e) return false; const r = e.getBoundingClientRect(), s = getComputedStyle(e); return r.width > 1 && r.height > 1 && s.visibility !== 'hidden' && s.display !== 'none' && Number(s.opacity) > 0; };
const box = e => { const r = e.getBoundingClientRect(); return {x: r.x, y: r.y, width: r.width, height: r.height}; };
const fnv = s => { let x = 0x811c9dc5; for (let i = 0; i < s.length; i++) { x ^= s.charCodeAt(i); x = Math.imul(x, 0x01000193); } return (x >>> 0).toString(16) + ':' + s.length; };
const path = u => { try { return new URL(u, location.href).pathname.slice(1); } catch (e) { return ''; } };
const view = {width: innerWidth, height: innerHeight};
const boxes = [...document.querySelectorAll('.geetest_box')].filter(b => shown(b) && b.querySelector('.geetest_subitem.geetest_click'));
if (boxes.length !== 1) return {picture: null, view};
const b = boxes[0], bg = b.querySelector('.geetest_subitem.geetest_click .geetest_bg'), tips = b.querySelector('.geetest_ques_tips');
const ok = b.querySelector('.geetest_submit'), again = b.querySelector('.geetest_refresh');
if (![bg, tips, ok, again].every(shown)) return {picture: null, view};
const url = /url\(["']?([^"')]*)["']?\)/.exec(getComputedStyle(bg).backgroundImage), glyphs = [...tips.querySelectorAll('img')].slice(0, 8);
return {picture: box(bg), image: url ? fnv(path(url[1])) : '', prompt: box(tips), glyphs: glyphs.map(i => fnv(path(i.src))),
        loaded: glyphs.every(i => i.complete && i.naturalWidth > 0), submit: box(ok), enabled: !ok.classList.contains('geetest_disable'),
        refresh: box(again), view};
})()"#;

/// What SCRIPT answers; anything else (an error reply) is no read.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawn {
    pub picture: Option<Rect>,
    #[serde(default)]
    pub image: String,
    #[serde(default)]
    pub prompt: Option<Rect>,
    #[serde(default)]
    pub glyphs: Vec<String>,
    #[serde(default)]
    pub loaded: bool,
    #[serde(default)]
    pub submit: Option<Rect>,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub refresh: Option<Rect>,
    pub view: View,
}

fn centre(r: &Rect) -> (f64, f64) {
    (r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// The prompt's box with PROMPT_PAD around it, on whole CSS px.
fn strip(r: &Rect) -> Rect {
    let (x, y) = ((r.x - PROMPT_PAD).floor(), (r.y - PROMPT_PAD).floor());
    Rect { x, y, width: (r.x + r.width + PROMPT_PAD).ceil() - x, height: (r.y + r.height + PROMPT_PAD).ceil() - y }
}

/// The task is drawn as /load served it (plan E4e1): the one shown word box, its picture /load's `imgs` and its prompt's
/// glyphs /load's `ques` in order (their paths' hashes), the glyphs loaded; the picture GeeTest's 3:2 at 150 CSS px wide
/// or more, it and the prompt strip whole in the viewport, OK's and the refresh's centres in it.
pub fn drawn(task: &Board, d: &Drawn) -> bool {
    let (Some(pic), Some(tips), Some(ok), Some(again)) = (d.picture, d.prompt, d.submit, d.refresh) else { return false };
    let inside = |r: &Rect| r.x >= 0.0 && r.y >= 0.0 && r.x + r.width <= d.view.width && r.y + r.height <= d.view.height;
    let seen = |r: &Rect| {
        let (x, y) = centre(r);
        (0.0..d.view.width).contains(&x) && (0.0..d.view.height).contains(&y)
    };
    task.pictures.len() == 4
        && d.image == task.pictures[0]
        && d.glyphs == task.pictures[1..]
        && d.loaded
        && pic.width >= PICTURE.0 / 2.0
        && (pic.width / pic.height / (PICTURE.0 / PICTURE.1) - 1.0).abs() <= 0.05
        && inside(&pic)
        && inside(&strip(&tips))
        && seen(&ok)
        && seen(&again)
}

/// The word model's answer (crates/ombra-grid's word::Answer), or the browser's: {"unavailable": why} — the library or
/// its word model cannot be had —, {"error": why} — this look failed.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Answer {
    read: String,
    chars: Vec<Found>,
    error: Option<String>,
    unavailable: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Found {
    x: f64,
    y: f64,
    p: f64,
}

/// What a look's answer tells the play.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict {
    /// The three points to click, in the prompt's order: fractions of the picture's width and height.
    Sure([(f64, f64); 3]),
    /// Not sure (or the look failed): GeeTest's refresh, or a hand-off.
    Unsure,
    /// The word (or icon) model cannot be had: the series fails model-unavailable.
    Unavailable,
}

/// The look's answer judged (plan E4e1): sure when the prompt reads three characters, each found at P_MIN or more
/// within the picture, the three SEP_MIN picture px apart or more.
pub fn judge(answer: &str) -> Verdict {
    let a: Answer = serde_json::from_str(answer).unwrap_or_else(|_| Answer { error: Some("answer".into()), ..Answer::default() });
    if a.unavailable.is_some() {
        return Verdict::Unavailable;
    }
    let ok = |f: &Found| f.p >= P_MIN && (0.0..=1.0).contains(&f.x) && (0.0..=1.0).contains(&f.y);
    if a.error.is_some() || a.read.chars().count() != 3 || a.chars.len() != 3 || !a.chars.iter().all(ok) {
        return Verdict::Unsure;
    }
    let pts = [0, 1, 2].map(|k| (a.chars[k].x, a.chars[k].y));
    let far = |i: usize, j: usize| ((pts[i].0 - pts[j].0) * PICTURE.0).hypot((pts[i].1 - pts[j].1) * PICTURE.1) >= SEP_MIN;
    if far(0, 1) && far(0, 2) && far(1, 2) {
        Verdict::Sure(pts)
    } else {
        Verdict::Unsure
    }
}

/// The icon library's answer (crates/ombra-grid: ombra_grid_icon) — {"sure", "points" (sure only), "why", "margin",
/// "low", "ms"} —, or the browser's: {"unavailable": why}, {"error": why} (this look failed, or the task's four
/// bodies are not all kept: the glue's {"error": "bodies"}).
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct IconAnswer {
    sure: bool,
    points: Vec<(f64, f64)>,
    unavailable: Option<String>,
}

/// The icon look's answer judged (plan 4д-3б): sure when the library is, with three points within the picture — its
/// rule is the library's (the model pair's thresholds); anything else not sure, but the library unavailable.
pub fn judge_icon(answer: &str) -> Verdict {
    let a: IconAnswer = serde_json::from_str(answer).unwrap_or_default();
    if a.unavailable.is_some() {
        return Verdict::Unavailable;
    }
    let inside = |&(x, y): &(f64, f64)| (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y);
    match a.points[..] {
        [p0, p1, p2] if a.sure && a.points.iter().all(inside) => Verdict::Sure([p0, p1, p2]),
        _ => Verdict::Unsure,
    }
}

/// Where a play stands (plan E4e1).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// Until the task is drawn as served.
    Draw,
    /// Drawn: the look at `at`.
    Look { at: u64 },
    /// The look `seq`, asked at `at`, is with the browser: its answer awaited — `verdict` once it came, acted on at the
    /// next step only within ANSWER_MS of the asking (review of task 2, Codex 2: a later one is no answer).
    Measure { seq: u32, at: u64, verdict: Option<Verdict> },
    /// Character `k`'s click due at `at`: with the browser while `clicking`, else due (called off before its press).
    Char { k: usize, at: u64 },
    /// OK due at `at`, once enabled.
    Submit { at: u64 },
    /// The refresh button due at `at`.
    Refresh { at: u64 },
    /// Not sure with no refresh left, never drawn, or the first character or the refresh refused past UNPRESSED_MAX:
    /// the task is handed off.
    HandOff,
    /// The word model cannot be had.
    Unavailable,
    /// Since `at` GeeTest's pass, its refusal's next task or the refresh's within OUTCOME_MS — and no click more on this
    /// task. `moved`: OK's press went out; else the refresh's went (`refresh_out`) or the move was lost (an interruption
    /// past the first press, a later click refused past UNPRESSED_MAX, OK never enabled).
    Done { at: u64, moved: bool },
}

/// One word or icon task's play within an attempt (the task's kind tells the mode).
#[derive(Debug)]
pub struct Play {
    captcha: u32,
    frame: String,
    play: u64,
    task: Board,
    /// The captcha's rejections when the play began: more by the next task — GeeTest refused this one's move.
    rejections: u32,
    /// A refresh is left in the series (REFRESH_MAX).
    refresh: bool,
    since: u64,
    stage: Stage,
    /// When the task was last seen drawn as served (Stage::Look began).
    drawn_at: u64,
    /// The look's points, in the prompt's order (Verdict::Sure).
    points: [(f64, f64); 3],
    /// The last read; probe `asked` is out while `pending` (one at a time, as the grid's).
    read: Option<Drawn>,
    asked: u32,
    asked_at: Option<u64>,
    pending: bool,
    looks: u32,
    clicking: bool,
    /// Since when a hidden tab or a person's pause stands the play, until it goes on (the next `advance` with no click
    /// under way): before the first press the task is looked at afresh then; past it the move is lost at this time.
    stood: Option<u64>,
    /// The refusals (unpressed) of the click due, in a row (as the board's).
    refused: u32,
    /// The refresh's click was given to the browser — its press out, or maybe (E4e1's Codex plan review 3): latched,
    /// whatever comes after — the click's end, the box closed, the task back —, so the series counts it once, when the
    /// next task comes; but one the browser tells never pressed — unpressed, called off — is none (Codex plan review
    /// E4e2 4: a next task that comes by itself is no refresh of the series).
    refresh_out: bool,
}

impl Play {
    /// The play of word or icon task `task` of captcha `captcha` in its host frame `frame`, under generation `play`,
    /// from `now`; `refresh`: the series may still press GeeTest's refresh (REFRESH_MAX).
    pub fn new(captcha: u32, frame: String, task: Board, rejections: u32, play: u64, now: u64, refresh: bool) -> Play {
        Play {
            captcha, frame, play, task, rejections, refresh, since: now, stage: Stage::Draw, drawn_at: now,
            points: [(0.0, 0.0); 3], read: None, asked: 0, asked_at: None, pending: false, looks: 0, clicking: false,
            stood: None, refused: 0, refresh_out: false,
        }
    }

    fn drawn(&self) -> Option<&Drawn> {
        self.read.as_ref().filter(|d| drawn(&self.task, d))
    }

    /// Icon's mode (plan 4д-3б): its look and its judge.
    fn icon(&self) -> bool {
        self.task.kind == "icon-click"
    }

    /// Past the first press, with no click under way: the move on this task is lost at `at` (as the board's).
    fn lose_past_the_press(&mut self, at: u64) {
        if matches!(self.stage, Stage::Char { k: 1.., .. } | Stage::Submit { .. }) && !self.clicking {
            self.stage = Stage::Done { at, moved: false };
        }
    }

    /// Nothing pressed yet: the task is looked at afresh from `now` — a fresh probe, DRAW_MS and the look again.
    fn afresh(&mut self, now: u64) {
        if matches!(self.stage, Stage::Draw | Stage::Look { .. } | Stage::Measure { .. } | Stage::Char { k: 0, .. } | Stage::Refresh { .. }) {
            (self.pending, self.read) = (false, None);
            (self.stage, self.since) = (Stage::Draw, now);
        }
    }

    /// The look at the task as it is drawn now: the picture (on whole CSS px) and the prompt strip, one capture; icon's
    /// with its task's serial (the glue looks by the task's bodies, Detector::icon_look).
    fn look(&mut self, now: u64, out: &mut Step) {
        let Some((pic, tips)) = self.drawn().and_then(|d| d.picture.zip(d.prompt)) else { return };
        let pic = Rect { x: pic.x.round(), y: pic.y.round(), width: pic.width.round(), height: pic.height.round() };
        let tips = strip(&tips);
        let (x0, y0) = (pic.x.min(tips.x), pic.y.min(tips.y));
        let (x1, y1) = ((pic.x + pic.width).max(tips.x + tips.width), (pic.y + pic.height).max(tips.y + tips.height));
        let tile = |r: &Rect| [r.x - x0, r.y - y0, r.width, r.height];
        self.looks += 1;
        self.stage = Stage::Measure { seq: self.looks, at: now, verdict: None };
        out.look = Some(Look {
            captcha: self.captcha,
            frame_id: self.frame.clone(),
            play: self.play,
            seq: self.looks,
            rect: Rect { x: x0, y: y0, width: x1 - x0, height: y1 - y0 },
            request: if self.icon() {
                json!({"icon": {}, "serial": self.task.serial, "tiles": [tile(&pic), tile(&tips)]})
            } else {
                json!({"word": {}, "tiles": [tile(&pic), tile(&tips)]})
            },
        });
    }

    fn click(&mut self, aim: &'static str, tile: Option<usize>, out: &mut Step) {
        if let Some((x, y)) = Played::aim(self, aim, tile) {
            self.clicking = true;
            self.refresh_out |= aim == "refresh";
            out.clicks.push(Click { captcha: self.captcha, frame_id: self.frame.clone(), x, y, aim: Some(aim), tile,
                                    play: self.play, drag: None });
        }
    }
}

impl Played for Play {
    fn strategy(&self) -> &'static str {
        STRATEGY
    }

    fn serial(&self) -> u32 {
        self.task.serial
    }

    fn rejections(&self) -> u32 {
        self.rejections
    }

    fn rebase(&mut self, rejections: u32) {
        self.rejections = rejections;
    }

    fn over(&self) -> bool {
        matches!(self.stage, Stage::Done { .. })
    }

    fn moved(&self) -> bool {
        matches!(self.stage, Stage::Done { moved: true, .. })
    }

    /// The first character's click or the refresh is with the browser: its press may be out (C238).
    fn pressing(&self) -> bool {
        self.clicking && matches!(self.stage, Stage::Char { k: 0, .. } | Stage::Refresh { .. })
    }

    fn spent(&self, now: u64) -> bool {
        matches!(self.stage, Stage::Done { at, .. } if now >= at + OUTCOME_MS)
    }

    fn clicking(&self) -> bool {
        self.clicking
    }

    /// GeeTest's refresh was pressed on this task, or may have been (`refresh_out`: its click under way when GeeTest's
    /// next task came, or the box closed over it): the next task is the series' refresh, not an attempt.
    fn refreshed(&self) -> bool {
        self.refresh_out
    }

    /// As the board's: past the first press — or with it going out — the move on this task is lost then, whatever the
    /// pause; before it nothing is spent.
    fn input(&mut self, now: u64, call_off: bool) {
        if call_off {
            self.refresh_out &= !(self.clicking && matches!(self.stage, Stage::Refresh { .. }));
            self.clicking = false;
        }
        if matches!(self.stage, Stage::Char { k: 1.., .. } | Stage::Submit { .. }) || self.pressing() {
            self.stand(now);
        }
    }

    fn stand(&mut self, now: u64) {
        let at = *self.stood.get_or_insert(now);
        self.lose_past_the_press(at);
    }

    /// The box closed at `now`: past the first press — or with the first one out, maybe pressed — the move is lost then.
    fn close(&mut self, now: u64) {
        let at = self.stood.unwrap_or(now);
        if self.pressing() {
            self.stage = Stage::Done { at, moved: false };
        }
        self.clicking = false;
        self.lose_past_the_press(at);
    }

    fn reopen(&mut self, play: u64, now: u64) {
        (self.play, self.pending, self.asked_at, self.stood) = (play, false, None, None);
        self.afresh(now);
    }

    fn probed(&mut self, frame: &str, play: u64, seq: u32, result: &str) {
        if frame == self.frame && play == self.play && self.pending && seq == self.asked {
            self.pending = false;
            self.read = serde_json::from_str(result).ok();
        }
    }

    /// The look's answer (judge, icon's judge_icon), kept with its look: `advance` acts on it.
    fn looked(&mut self, _now: u64, play: u64, seq: u32, answer: &str, _before: Before) {
        let judged = if self.icon() { judge_icon } else { judge };
        if let Stage::Measure { seq: s, verdict, .. } = &mut self.stage {
            if play == self.play && *s == seq {
                *verdict = Some(judged(answer));
            }
        }
    }

    /// The click's press went out: the next character after GAP_MS, OK after the third, then GeeTest's outcome. True:
    /// the first press — the first character's or the refresh's —: the series spends the task (C238).
    fn clicked(&mut self, now: u64, play: u64) -> bool {
        if play != self.play || !std::mem::take(&mut self.clicking) {
            return false;
        }
        self.refused = 0;
        let first = matches!(self.stage, Stage::Char { k: 0, .. } | Stage::Refresh { .. });
        self.stage = match self.stage {
            Stage::Char { k, .. } if k < 2 => Stage::Char { k: k + 1, at: now + GAP_MS },
            Stage::Char { .. } => Stage::Submit { at: now + SUBMIT_MS },
            Stage::Submit { .. } => Stage::Done { at: now, moved: true },
            Stage::Refresh { .. } => Stage::Done { at: now, moved: false },
            s => s,
        };
        if let Some(at) = self.stood {
            self.lose_past_the_press(at);
        }
        first
    }

    /// As the board's: the same click again once a fresh probe shows the task drawn; refused past UNPRESSED_MAX in a
    /// row, the move on this task is lost — nothing pressed (the first character's, the refresh's): the task is handed
    /// off (M-4).
    fn unpressed(&mut self, now: u64, play: u64) {
        if play != self.play || !std::mem::take(&mut self.clicking) {
            return;
        }
        self.refresh_out &= !matches!(self.stage, Stage::Refresh { .. });
        (self.pending, self.read) = (false, None);
        self.refused += 1;
        let at = self.stood.unwrap_or(now);
        if self.refused > UNPRESSED_MAX && matches!(self.stage, Stage::Char { k: 0, .. } | Stage::Refresh { .. }) {
            self.stage = Stage::HandOff;
        } else if self.refused > UNPRESSED_MAX {
            self.stage = Stage::Done { at, moved: false };
        } else if self.stood.is_some() {
            self.lose_past_the_press(at);
        }
    }

    /// Where `aim` is now (CSS px of the host frame), while the last read shows this task drawn: "char" `tile` k — the
    /// k-th character's (icon's: the prompt's k-th glyph's) point on the picture as drawn now —, "submit" — OK's centre
    /// once enabled —, "refresh"; each only while it is the click due. None otherwise: the browser calls the click off.
    fn aim(&self, aim: &str, tile: Option<usize>) -> Option<(f64, f64)> {
        let d = self.drawn()?;
        match (aim, self.stage) {
            ("char", Stage::Char { k, .. }) if tile == Some(k) => {
                let (p, (fx, fy)) = (d.picture?, self.points[k]);
                Some((p.x + fx * p.width, p.y + fy * p.height))
            }
            ("submit", Stage::Submit { .. }) if d.enabled => d.submit.as_ref().map(centre),
            ("refresh", Stage::Refresh { .. }) => d.refresh.as_ref().map(centre),
            _ => None,
        }
    }

    /// One step at `now`: the probe due, then the play's next stage.
    fn advance(&mut self, now: u64, out: &mut Step) -> Turn {
        // The look's answer, taken within ANSWER_MS of its asking only (Codex 2; a later one: the hand-off below): sure —
        // the characters' clicks, the first at READ_MS from the task drawn at the earliest —; not sure — GeeTest's
        // refresh then, if one is left, else a hand-off —; the model unavailable.
        if let Stage::Measure { at: asked, verdict: Some(v), .. } = self.stage {
            if now < asked + ANSWER_MS {
                let at = now.max(self.drawn_at + READ_MS);
                self.stage = match v {
                    Verdict::Sure(points) => {
                        self.points = points;
                        Stage::Char { k: 0, at }
                    }
                    Verdict::Unsure if self.refresh => Stage::Refresh { at },
                    Verdict::Unsure => Stage::HandOff,
                    Verdict::Unavailable => Stage::Unavailable,
                };
            }
        }
        match self.stage {
            Stage::HandOff => return Turn::HandOff,
            Stage::Unavailable => return Turn::Unavailable,
            _ => {}
        }
        if !self.clicking && self.stood.take().is_some() {
            self.afresh(now);
        }
        if !self.pending && self.asked_at.map_or(true, |t| now >= t + POLL_MS) {
            self.asked += 1;
            self.asked_at = Some(now);
            self.pending = true;
            out.probe = Some(Probe { captcha: self.captcha, frame_id: self.frame.clone(), play: self.play, seq: self.asked,
                                     script: SCRIPT });
        }
        if self.clicking {
            return Turn::On;
        }
        let drawn = self.drawn().is_some();
        let enabled = self.drawn().is_some_and(|d| d.enabled);
        match self.stage {
            // Each deadline first: a drawn read first taken at it or past it is too late (as the board's; review of task
            // 2, Codex 3).
            Stage::Draw if now >= self.since + DRAW_MS => return Turn::HandOff,
            Stage::Draw if drawn => (self.stage, self.drawn_at) = (Stage::Look { at: now + LOOK_MS }, now),
            Stage::Look { at } if now >= at + DRAW_MS => return Turn::HandOff,
            Stage::Look { at } if drawn && now >= at => self.look(now, out),
            Stage::Measure { at, .. } if now >= at + ANSWER_MS => return Turn::HandOff,
            Stage::Char { k, at } if drawn && now >= at => self.click("char", Some(k), out),
            Stage::Submit { at } if now >= at + DRAW_MS => self.stage = Stage::Done { at: now, moved: false },
            Stage::Submit { at } if enabled && now >= at => self.click("submit", None, out),
            Stage::Refresh { at } if drawn && now >= at => self.click("refresh", None, out),
            Stage::Done { at, .. } if now >= at + OUTCOME_MS => return Turn::Spent,
            _ => {}
        }
        Turn::On
    }
}
