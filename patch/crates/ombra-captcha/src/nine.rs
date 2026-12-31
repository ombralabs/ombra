//! GeeTest v4's nine task (plan E4e2): click the three of nine pictures that show the prompt icon's category. The task
//! is GeeTest's own /load (geetest::board: `nine`, kept by the detector — CaptchaInfo.board, with its two pictures'
//! hashes: the composite of the nine cells and the icon); which cells a look at the widget as the user sees it — the
//! browser's capture of the cells and the icon, read by the grid library's nine model (crates/ombra-grid:
//! ombra_grid_nine; the icon named over a list of names, no catalogue of icons); the move the persona's hand: a click on
//! each of the three cells, row by row, and GeeTest's own verdict after the third — no confirm button. The page's DOM is
//! the task's geometry and its check, never its source (SCRIPT, `drawn`): the look and the clicks are made only while
//! the probe shows this very task's cells and icon. A look not sure — its margin under M_MIN, its cells not three of
//! the nine, a look that failed — presses GeeTest's refresh (another task, the same attempt) while the series has
//! REFRESH_MAX of them (word's: one count a series), else the task is handed off. No I/O: the series (solver.rs) hands
//! the play the probes', the look's and the clicks' ends, the play hands back the probe, the look and the clicks.

use crate::board::{Turn, View};
use crate::event::Rect;
use crate::geetest::Board;
use crate::grid::{self, Look, Probe, POLL_MS};
use crate::solver::{Before, Click, Played, Step};
use serde::Deserialize;
use serde_json::json;

/// The nine strategy: the local model's, as the grid's and word's.
pub const STRATEGY: &str = grid::STRATEGY;
/// The task type played (geetest::v4_kind's nine).
pub const KINDS: &[&str] = &["icon-grid-3x3"];
/// From the task drawn as served to the look: its pictures painted.
pub const LOOK_MS: u64 = 1_000;
/// From the task drawn as served to the first click at the earliest: a person looks at the icon and the nine pictures.
pub const READ_MS: u64 = 2_500;
/// From a click's end to the next cell's click.
pub const GAP_MS: u64 = 500;
/// The task drawn as served within this of its arrival, the look again drawn within this of its time — else the task is
/// handed off; the click due clickable within this of its time — else the task is handed off (the first cell's, the
/// refresh: nothing pressed) or the move lost (a later cell's; review of task 2, opus I-1).
pub const DRAW_MS: u64 = 10_000;
/// A read is the page's now while its probe went out this long ago at most (4 x POLL_MS; Codex review of task 2, P1):
/// an older one — its probe answered late, or the next one still out — is no read for the look, a click or its aim
/// (the browser's, asked between steps: the age at the last step).
pub const FRESH_MS: u64 = 1_000;
/// The look's answer within this of its asking (the nine model: about 1 s on one thread, its first look loads it), else
/// the task is handed off.
pub const ANSWER_MS: u64 = 15_000;
/// After the third cell's press or the refresh's: GeeTest's pass, its refusal's next task or the refresh's within this —
/// else no more moves; the refresh's next task while the box still shows: within the budget (a refresh is no move;
/// final review 4д-2, I-2).
pub const OUTCOME_MS: u64 = 10_000;
/// The same click refused (unpressed) this many times in a row, and once more: the move on this task is lost — the
/// first cell's or the refresh's, nothing pressed: the task is handed off (final review 4д-2, M-4).
pub const UNPRESSED_MAX: u32 = 3;
/// Sure (plan E4e2; the study's 134 distinct recon tasks: 115 clicks, all right, at 0.03): the third cell's cosine with
/// the icon's name at least M_MIN over the fourth's. Else GeeTest's refresh, at most REFRESH_MAX a series — word's
/// count; a refresh is no attempt.
pub const M_MIN: f64 = 0.03;
pub const REFRESH_MAX: u32 = crate::word::REFRESH_MAX;
/// GeeTest's cell (96 x 83.1 CSS px): the probe's first filter on what the library bounds (ombra-grid's nine::CELL,
/// ASPECT, CELL_MIN, ICON_MIN).
pub const CELL: f64 = 96.0 / 83.0;
pub const ASPECT: f64 = 0.05;
pub const CELL_MIN: f64 = 48.0;
pub const ICON_MIN: f64 = 12.0;
/// The icon the look captures: its box and this many CSS px around it, on whole px (the study's 26 x 26 crop).
pub const ICON_PAD: f64 = 1.0;

/// The nine probe (read-only, the isolated world of spec 4.2), run in the widget's host frame: the one shown box with a
/// nine task (`.geetest_box` holding `.geetest_subitem.geetest_nine`; none or two: `cells` null) — its nine cells
/// `.geetest_window > .geetest_item.geetest_<n>`, n = 0..8 (each its box, its picture `.geetest_item_img`'s background
/// path as fnv, grid::SCRIPT's hash: GeeTest draws all nine from one composite, and whether the top element at its
/// centre is inside it — `elementFromPoint`, the hit test the browser's mouse event finds its target by: an overlay
/// that takes no pointer events passes, one that does covers; Codex plan review E4e2 2), the icon `.geetest_ques_tips
/// img` (its box, its path's fnv, whether it is loaded) and the refresh button `.geetest_refresh` —; the viewport's
/// size. GeeTest names each element geetest_<name>_<hash> and geetest_<name> (recon nine-dom.md): the plain class.
pub const SCRIPT: &str = r#"(() => {
const shown = e => { if (!e) return false; const r = e.getBoundingClientRect(), s = getComputedStyle(e); return r.width > 1 && r.height > 1 && s.visibility !== 'hidden' && s.display !== 'none' && Number(s.opacity) > 0; };
const box = e => { const r = e.getBoundingClientRect(); return {x: r.x, y: r.y, width: r.width, height: r.height}; };
const fnv = s => { let x = 0x811c9dc5; for (let i = 0; i < s.length; i++) { x ^= s.charCodeAt(i); x = Math.imul(x, 0x01000193); } return (x >>> 0).toString(16) + ':' + s.length; };
const path = u => { try { return new URL(u, location.href).pathname.slice(1); } catch (e) { return ''; } };
const hit = c => { const r = c.getBoundingClientRect(), e = document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2); return !!e && c.contains(e); };
const bg = e => { const m = e && /url\(["']?([^"')]*)["']?\)/.exec(getComputedStyle(e).backgroundImage); return m ? fnv(path(m[1])) : ''; };
const view = {width: innerWidth, height: innerHeight};
const boxes = [...document.querySelectorAll('.geetest_box')].filter(b => shown(b) && b.querySelector('.geetest_subitem.geetest_nine'));
if (boxes.length !== 1) return {cells: null, view};
const b = boxes[0], w = b.querySelector('.geetest_subitem.geetest_nine .geetest_window');
const icon = b.querySelector('.geetest_ques_tips img'), again = b.querySelector('.geetest_refresh');
const cells = [0, 1, 2, 3, 4, 5, 6, 7, 8].map(n => w && w.querySelector(':scope > .geetest_item.geetest_' + n));
if (![w, icon, again, ...cells].every(shown)) return {cells: null, view};
return {cells: cells.map(c => ({rect: box(c), image: bg(c.querySelector('.geetest_item_img')), hit: hit(c)})), icon: box(icon),
        glyph: fnv(path(icon.src)), loaded: icon.complete && icon.naturalWidth > 0, refresh: box(again), view};
})()"#;

/// One cell as SCRIPT reads it: its box, its picture's path hash, whether its centre's top element is inside it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cell {
    pub rect: Rect,
    pub image: String,
    pub hit: bool,
}

/// What SCRIPT answers; anything else (an error reply) is no read.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawn {
    pub cells: Option<Vec<Cell>>,
    #[serde(default)]
    pub icon: Option<Rect>,
    #[serde(default)]
    pub glyph: String,
    #[serde(default)]
    pub loaded: bool,
    #[serde(default)]
    pub refresh: Option<Rect>,
    pub view: View,
}

fn centre(r: &Rect) -> (f64, f64) {
    (r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// A box on whole CSS px (a cell's tile).
fn whole(r: &Rect) -> Rect {
    Rect { x: r.x.round(), y: r.y.round(), width: r.width.round(), height: r.height.round() }
}

/// The icon's box with ICON_PAD around it, on whole CSS px.
fn padded(r: &Rect) -> Rect {
    let (x, y) = ((r.x - ICON_PAD).floor(), (r.y - ICON_PAD).floor());
    Rect { x, y, width: (r.x + r.width + ICON_PAD).ceil() - x, height: (r.y + r.height + ICON_PAD).ceil() - y }
}

/// `r` of `aspect` (width to height) within ASPECT, `min` CSS px wide at least.
fn shaped(r: &Rect, aspect: f64, min: f64) -> bool {
    r.width >= min && r.height > 0.0 && (r.width / r.height / aspect - 1.0).abs() <= ASPECT
}

/// The refresh can be pressed on the read (review of task 2, opus I-1): the box shows this task — its nine cells
/// (re-review of task 2, 3), each one's picture /load's `imgs`, the icon /load's `ques` (their paths' hashes) —, the
/// refresh's centre in the viewport; whatever covers the cells.
fn refreshable(task: &Board, d: &Drawn) -> bool {
    let (Some(cells), Some(again)) = (&d.cells, d.refresh) else { return false };
    let (x, y) = centre(&again);
    task.pictures.len() == 2
        && cells.len() == 9
        && cells.iter().all(|c| c.image == task.pictures[0])
        && d.glyph == task.pictures[1]
        && (0.0..d.view.width).contains(&x)
        && (0.0..d.view.height).contains(&y)
}

/// As drawn, whatever covers the cells: a cell's click needs its own uncovered only (review of task 2, opus I-1). The
/// shapes are checked on what the look sends the library, which checks them so — the cells on whole CSS px, the icon
/// padded (final review 4д-2, M-3): a geometry it would refuse is not drawn, no refresh spent on it.
fn served(task: &Board, d: &Drawn) -> bool {
    let (Some(cells), Some(icon)) = (&d.cells, d.icon) else { return false };
    let inside = |r: &Rect| r.x >= 0.0 && r.y >= 0.0 && r.x + r.width <= d.view.width && r.y + r.height <= d.view.height;
    let grid = cells.len() == 9
        && (0..9).all(|n| {
            let r = &cells[n].rect;
            let left = n % 3 == 0 || {
                let l = &cells[n - 1].rect;
                r.x >= l.x + l.width && (r.y - l.y).abs() < 1.0
            };
            let above = n < 3 || {
                let a = &cells[n - 3].rect;
                r.y >= a.y + a.height && (r.x - a.x).abs() < 1.0
            };
            shaped(&whole(r), CELL, CELL_MIN) && inside(r) && left && above
        });
    grid && refreshable(task, d) && d.loaded && shaped(&padded(&icon), 1.0, ICON_MIN) && inside(&padded(&icon))
}

/// The task is drawn as /load served it (plan E4e2): the one shown nine box, every cell's picture /load's `imgs` and the
/// icon /load's `ques` (their paths' hashes), the icon loaded; the cells GeeTest's shape, an exact 3 x 3 — row by row,
/// each right of the one before in its row and below the one above, the rows' tops and the columns' lefts within a CSS
/// px —, every cell and the padded icon whole in the viewport, the refresh's centre in it; no cell covered — the top
/// element at each cell's centre inside it (Codex plan review E4e2 2: a cover keeps every pixel of the look). Not
/// drawn: no look. A cell's click needs its own cell uncovered only, the refresh none (`served`, `refreshable`).
pub fn drawn(task: &Board, d: &Drawn) -> bool {
    served(task, d) && d.cells.iter().flatten().all(|c| c.hit)
}

/// The nine model's answer (crates/ombra-grid's nine::Answer), or the browser's: {"unavailable": why} — the library or
/// its nine model cannot be had —, {"error": why} — this look failed.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Answer {
    cells: Vec<usize>,
    margin: Option<f64>,
    error: Option<String>,
    unavailable: Option<String>,
}

/// What a look's answer tells the play.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Verdict {
    /// The three cells to click, row by row (0..8, ascending).
    Sure([usize; 3]),
    /// Not sure (or the look failed): GeeTest's refresh, or a hand-off.
    Unsure,
    /// The nine model cannot be had: the series fails model-unavailable.
    Unavailable,
}

/// The look's answer judged (plan E4e2): sure when its margin is M_MIN or more and its cells are three distinct of the
/// nine.
pub fn judge(answer: &str) -> Verdict {
    let a: Answer = serde_json::from_str(answer).unwrap_or_else(|_| Answer { error: Some("answer".into()), ..Answer::default() });
    if a.unavailable.is_some() {
        return Verdict::Unavailable;
    }
    let mut cells = a.cells.clone();
    cells.sort_unstable();
    cells.dedup();
    match (a.error, a.margin, cells.as_slice()) {
        (None, Some(m), &[c0, c1, c2]) if m >= M_MIN && c2 <= 8 && a.cells.len() == 3 => Verdict::Sure([c0, c1, c2]),
        _ => Verdict::Unsure,
    }
}

/// Where a play stands (plan E4e2).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// Until the task is drawn as served.
    Draw,
    /// Drawn: the look at `at`.
    Look { at: u64 },
    /// The look `seq`, asked at `at`, is with the browser: its answer awaited — `verdict` once it came, acted on at the
    /// next step only within ANSWER_MS of the asking (as word's).
    Measure { seq: u32, at: u64, verdict: Option<Verdict> },
    /// The `k`-th of the three cells' click due at `at`: with the browser while `clicking`, else due (called off before
    /// its press).
    Cell { k: usize, at: u64 },
    /// The refresh button due at `at`.
    Refresh { at: u64 },
    /// Not sure with no refresh left, never drawn, or the first cell or the refresh not clickable within DRAW_MS of its
    /// time or refused past UNPRESSED_MAX: the task is handed off.
    HandOff,
    /// The nine model cannot be had.
    Unavailable,
    /// Since `at` GeeTest's pass, its refusal's next task or the refresh's within OUTCOME_MS — and no click more on this
    /// task. `moved`: the third cell's press went out; else the refresh's went (`refresh_out`) or the move was lost (an
    /// interruption past the first press, a later cell refused past UNPRESSED_MAX or not clickable within DRAW_MS).
    Done { at: u64, moved: bool },
}

/// One nine task's play within an attempt.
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
    /// The look's three cells, row by row (Verdict::Sure).
    cells: [usize; 3],
    /// The last read, its probe sent at `read_at` (a read FRESH_MS old at the last step, `stepped`, is none); probe
    /// `asked` is out while `pending` (one at a time, as the grid's).
    read: Option<Drawn>,
    read_at: u64,
    stepped: u64,
    asked: u32,
    asked_at: Option<u64>,
    pending: bool,
    looks: u32,
    clicking: bool,
    /// Since when a hidden tab or a person's pause stands the play, until it goes on (the next `advance` with no click
    /// under way): before the first press the task is looked at afresh then; past it the move is lost at this time.
    stood: Option<u64>,
    /// The refusals (unpressed) of the click due, in a row.
    refused: u32,
    /// The refresh's click was given to the browser — its press out, or maybe: latched, whatever comes after (the click's
    /// end, the box closed, the task back), so the series counts it once when the next task comes (word's rule, E4e1's
    /// Codex plan review 3); but one the browser tells never pressed — unpressed, called off — is none (Codex plan
    /// review E4e2 4, word's too).
    refresh_out: bool,
}

impl Play {
    /// The play of nine task `task` of captcha `captcha` in its host frame `frame`, under generation `play`, from `now`;
    /// `refresh`: the series may still press GeeTest's refresh (REFRESH_MAX).
    pub fn new(captcha: u32, frame: String, task: Board, rejections: u32, play: u64, now: u64, refresh: bool) -> Play {
        Play {
            captcha, frame, play, task, rejections, refresh, since: now, stage: Stage::Draw, drawn_at: now, cells: [0; 3],
            read: None, read_at: 0, stepped: now, asked: 0, asked_at: None, pending: false, looks: 0, clicking: false,
            stood: None, refused: 0, refresh_out: false,
        }
    }

    /// The last read while its probe went out FRESH_MS before the last step at most (Codex review of task 2, P1).
    fn fresh(&self) -> Option<&Drawn> {
        self.read.as_ref().filter(|_| self.stepped <= self.read_at + FRESH_MS)
    }

    fn drawn(&self) -> Option<&Drawn> {
        self.fresh().filter(|d| drawn(&self.task, d))
    }

    /// Past the first press, with no click under way: the move on this task is lost at `at`.
    fn lose_past_the_press(&mut self, at: u64) {
        if matches!(self.stage, Stage::Cell { k: 1.., .. }) && !self.clicking {
            self.stage = Stage::Done { at, moved: false };
        }
    }

    /// Nothing pressed yet: the task is looked at afresh from `now` — a fresh probe, DRAW_MS and the look again.
    fn afresh(&mut self, now: u64) {
        if matches!(self.stage, Stage::Draw | Stage::Look { .. } | Stage::Measure { .. } | Stage::Cell { k: 0, .. } | Stage::Refresh { .. }) {
            (self.pending, self.read) = (false, None);
            (self.stage, self.since) = (Stage::Draw, now);
        }
    }

    /// The look at the task as it is drawn now: the nine cells (on whole CSS px) and the padded icon, one capture.
    fn look(&mut self, now: u64, out: &mut Step) {
        let Some((cells, icon)) = self.drawn().and_then(|d| d.cells.as_ref().zip(d.icon)) else { return };
        let boxes: Vec<Rect> = cells.iter().map(|c| whole(&c.rect)).chain([padded(&icon)]).collect();
        let x0 = boxes.iter().map(|r| r.x).fold(f64::INFINITY, f64::min);
        let y0 = boxes.iter().map(|r| r.y).fold(f64::INFINITY, f64::min);
        let x1 = boxes.iter().map(|r| r.x + r.width).fold(f64::NEG_INFINITY, f64::max);
        let y1 = boxes.iter().map(|r| r.y + r.height).fold(f64::NEG_INFINITY, f64::max);
        let tiles: Vec<[f64; 4]> = boxes.iter().map(|r| [r.x - x0, r.y - y0, r.width, r.height]).collect();
        self.looks += 1;
        self.stage = Stage::Measure { seq: self.looks, at: now, verdict: None };
        out.look = Some(Look {
            captcha: self.captcha,
            frame_id: self.frame.clone(),
            play: self.play,
            seq: self.looks,
            rect: Rect { x: x0, y: y0, width: x1 - x0, height: y1 - y0 },
            request: json!({"nine": {}, "tiles": tiles}),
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

    /// The first cell's click or the refresh is with the browser: its press may be out (C238).
    fn pressing(&self) -> bool {
        self.clicking && matches!(self.stage, Stage::Cell { k: 0, .. } | Stage::Refresh { .. })
    }

    fn spent(&self, now: u64) -> bool {
        matches!(self.stage, Stage::Done { at, .. } if now >= at + OUTCOME_MS)
    }

    fn clicking(&self) -> bool {
        self.clicking
    }

    /// GeeTest's refresh was pressed on this task, or may have been (`refresh_out`): the next task is the series'
    /// refresh, not an attempt.
    fn refreshed(&self) -> bool {
        self.refresh_out
    }

    /// As word's: past the first press — or with it going out — the move on this task is lost then, whatever the pause;
    /// before it nothing is spent.
    fn input(&mut self, now: u64, call_off: bool) {
        if call_off {
            self.refresh_out &= !(self.clicking && matches!(self.stage, Stage::Refresh { .. }));
            self.clicking = false;
        }
        if matches!(self.stage, Stage::Cell { k: 1.., .. }) || self.pressing() {
            self.stand(now);
        }
    }

    /// The series stands the play each step instead of advancing it (a hidden tab, a person's pause): the step's time
    /// still ages the read a click under way is aimed by (re-review of task 2, 1).
    fn stand(&mut self, now: u64) {
        self.stepped = now;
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
            self.read_at = self.asked_at.unwrap_or(0);
        }
    }

    /// The look's answer (judge), kept with its look: `advance` acts on it.
    fn looked(&mut self, _now: u64, play: u64, seq: u32, answer: &str, _before: Before) {
        if let Stage::Measure { seq: s, verdict, .. } = &mut self.stage {
            if play == self.play && *s == seq {
                *verdict = Some(judge(answer));
            }
        }
    }

    /// The click's press went out: the next cell after GAP_MS, GeeTest's outcome after the third. True: the first press
    /// — the first cell's or the refresh's —: the series spends the task (C238).
    fn clicked(&mut self, now: u64, play: u64) -> bool {
        if play != self.play || !std::mem::take(&mut self.clicking) {
            return false;
        }
        self.refused = 0;
        let first = matches!(self.stage, Stage::Cell { k: 0, .. } | Stage::Refresh { .. });
        self.stage = match self.stage {
            Stage::Cell { k, .. } if k < 2 => Stage::Cell { k: k + 1, at: now + GAP_MS },
            Stage::Cell { .. } => Stage::Done { at: now, moved: true },
            Stage::Refresh { .. } => Stage::Done { at: now, moved: false },
            s => s,
        };
        if let Some(at) = self.stood {
            self.lose_past_the_press(at);
        }
        first
    }

    /// As word's: the same click again once a fresh probe shows the task drawn; refused past UNPRESSED_MAX in a row, the
    /// move on this task is lost — nothing pressed (the first cell's, the refresh's): the task is handed off (M-4).
    fn unpressed(&mut self, now: u64, play: u64) {
        if play != self.play || !std::mem::take(&mut self.clicking) {
            return;
        }
        self.refresh_out &= !matches!(self.stage, Stage::Refresh { .. });
        (self.pending, self.read) = (false, None);
        self.refused += 1;
        let at = self.stood.unwrap_or(now);
        if self.refused > UNPRESSED_MAX && matches!(self.stage, Stage::Cell { k: 0, .. } | Stage::Refresh { .. }) {
            self.stage = Stage::HandOff;
        } else if self.refused > UNPRESSED_MAX {
            self.stage = Stage::Done { at, moved: false };
        } else if self.stood.is_some() {
            self.lose_past_the_press(at);
        }
    }

    /// Where `aim` is now (CSS px of the host frame), on a fresh read (FRESH_MS): "image" `tile` n — cell n's centre,
    /// while it is the cell due, the task served and cell n uncovered —, "refresh" while it is due and can be pressed
    /// (review of task 2, opus I-1: a cover over another cell holds neither). None otherwise: the browser calls the
    /// click off.
    fn aim(&self, aim: &str, tile: Option<usize>) -> Option<(f64, f64)> {
        let d = self.fresh()?;
        match (aim, self.stage) {
            // Served first: nine cells (re-review of task 2, 2: a short read indexed is a panic).
            ("image", Stage::Cell { k, .. }) if tile == Some(self.cells[k]) && served(&self.task, d) => {
                let c = &d.cells.as_ref()?[self.cells[k]];
                c.hit.then(|| centre(&c.rect))
            }
            ("refresh", Stage::Refresh { .. }) if refreshable(&self.task, d) => d.refresh.as_ref().map(centre),
            _ => None,
        }
    }

    /// One step at `now`: the look's answer taken, the probe due, then the play's next stage.
    fn advance(&mut self, now: u64, out: &mut Step) -> Turn {
        self.stepped = now;
        // The look's answer, taken within ANSWER_MS of its asking only (as word's): sure — the cells' clicks, the first at
        // READ_MS from the task drawn at the earliest —; not sure — GeeTest's refresh then, if one is left, else a
        // hand-off —; the model unavailable.
        if let Stage::Measure { at: asked, verdict: Some(v), .. } = self.stage {
            if now < asked + ANSWER_MS {
                let at = now.max(self.drawn_at + READ_MS);
                self.stage = match v {
                    Verdict::Sure(cells) => {
                        self.cells = cells;
                        Stage::Cell { k: 0, at }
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
        match self.stage {
            // Each deadline first (as word's): a drawn read first taken at it or past it is too late; the click due not
            // made within DRAW_MS of its time (its cell covered, no fresh read): nothing pressed — a hand-off —, else
            // the move lost (review of task 2, opus I-1, Codex P1).
            Stage::Draw if now >= self.since + DRAW_MS => return Turn::HandOff,
            Stage::Draw if drawn => (self.stage, self.drawn_at) = (Stage::Look { at: now + LOOK_MS }, now),
            Stage::Look { at } if now >= at + DRAW_MS => return Turn::HandOff,
            Stage::Look { at } if drawn && now >= at => self.look(now, out),
            Stage::Measure { at, .. } if now >= at + ANSWER_MS => return Turn::HandOff,
            Stage::Cell { k: 0, at } | Stage::Refresh { at } if now >= at + DRAW_MS => return Turn::HandOff,
            Stage::Cell { at, .. } if now >= at + DRAW_MS => self.stage = Stage::Done { at: now, moved: false },
            Stage::Cell { k, at } if now >= at => self.click("image", Some(self.cells[k]), out),
            Stage::Refresh { at } if now >= at => self.click("refresh", None, out),
            Stage::Done { at, .. } if now >= at + OUTCOME_MS => return Turn::Spent,
            _ => {}
        }
        Turn::On
    }
}
