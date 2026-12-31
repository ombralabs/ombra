//! The router and the attempt (captcha spec 4.3 p.3-5, plans E2a, E2b): which captcha of a tab the module works on, the
//! series of attempts on it within the policy's budget, and when it is solved or failed. An attempt starts with the
//! behavioral strategy — a person's click on the widget once it is drawn (C24); a reCAPTCHA grid it brings is played
//! by the local model (grid.rs, C114-C117), GeeTest v4's board — match, winlinze — by the rule (board.rs, plan E4c),
//! GeeTest's slider — v4's and v3's — by a look at its picture and a drag (slide.rs, plan E4d; a series may start on a
//! board or a slider shown without a click, bind's), and a challenge that closes without a pass ends the attempt. No I/O: the browser feeds the tab's captchas as the detector last reported them, the end of each click,
//! the grid probes' and the model's answers, whether client input waits for the module and when a person's input of
//! the OS last reached the tab (plan E2c), and reCAPTCHA's responses in its frames (plan E2c, task 4c); the solver
//! answers with the events, the clicks to make or call off, the probe and the look to make, whether the tab's client
//! input waits (C10), whether a person's pause stands the series and whether it is a manual one (the indicator).

use crate::board::{self, Turn};
use crate::event::{CaptchaInfo, Event, State};
use crate::geetest::Version;
use crate::grid::{self, Look, Meta, Play, Probe, Round, CLOSED_GRACE_MS, CLOSED_MS};
use crate::nine;
use crate::policy::Policy;
use crate::slide;
use crate::word;
use serde::Serialize;
use std::collections::HashMap;

/// The behavioral strategy: a click and the vendor's verdict (spec 3.3, wave 1).
pub const STRATEGY: &str = "behavioral";
/// The task types the module solves: the checkbox (plan E2-3) and, within its series, reCAPTCHA's grids (plan E2b).
pub const SUPPORTED: &[&str] = &["checkbox", "image-grid-3x3", "image-dynamic-3x3", "image-grid-4x4"];
/// A person's pause between the widget being drawn and the click (the lab's drivers.SETTLE_MS: an early click is lost).
pub const SETTLE_MS: u64 = 2_500;
/// Turnstile's managed check may pass by itself: no first click before this (the lab's drivers.TURNSTILE_SELF_MS).
pub const SELF_PASS_MS: u64 = 15_000;
/// After a click: no task, no pass, no refusal this long — the click was lost (the lab's solver.NO_CHALLENGE_S).
pub const LOST_CLICK_MS: u64 = 8_000;
/// No new attempt with less of the budget left than this (the lab's solver.RECLICK_MIN_MS).
pub const RECLICK_MIN_MS: u64 = 10_000;
/// The vendor whose button the module clicks whatever its kind (plan E4b): one click passes GeeTest's ai, and any task
/// it shows is handed off at once.
const GEETEST: &str = "geetest";
/// GeeTest boards no series plays again kept per tab, the latest (plan E4c2-2): the detector's serials only grow, and a
/// board shows again only as its frame's last /load.
pub const SPENT: usize = 32;

/// A click for the browser: the point, in CSS px, of a frame of the captcha — the widget's, or with `aim` its
/// challenge frame's tile `tile`, «Verify» or the reload button (plan E2b), a GeeTest board's cell (plan E4c) or its
/// slider's handle (plan E4d) —, which the browser checks against Solver::aim before each event of the hand's way up to
/// the press. `drag` (plan E4d-6): the press is held and the hand goes this many CSS px right of where it pressed,
/// then lets go. `play`: the generation of the attempt (the widget's click) or of its grid, board or slider play, which
/// the click's end brings back to Solver::clicked (review F2).
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Click {
    pub captcha: u32,
    pub frame_id: String,
    pub x: f64,
    pub y: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aim: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tile: Option<usize>,
    pub play: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drag: Option<f64>,
}

/// What the browser does after a step: send the events, call off the clicks of `cancel` (captchas whose series ended,
/// or whose challenge closed, while their click was with the browser: a press not yet out never goes, plan E2-8), make
/// the clicks, run the grid probe and make the look (plan E2b), and keep the tab's client input waiting while `hold`
/// (a series is under way, a person's pause too). `manual`: the series under way began by the policy's manualMode
/// without a client — the window shows its indicator; `paused`: a person's input stands it (plan E2c); `round`: a grid's
/// round began, for the debug log (plan E2c, task 4c).
#[derive(Debug, Default, PartialEq, Serialize)]
pub struct Step {
    pub events: Vec<Event>,
    /// Whether a series began during this observation.
    pub started: bool,
    pub cancel: Vec<u32>,
    pub clicks: Vec<Click>,
    pub hold: bool,
    pub manual: bool,
    pub paused: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub probe: Option<Probe>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub look: Option<Look>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub round: Option<Round>,
}

impl Step {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self)
            .unwrap_or_else(|_| r#"{"events":[],"cancel":[],"clicks":[],"hold":false}"#.into())
    }
}

#[derive(Debug)]
enum Phase {
    /// The widget is not clickable yet: loading, or not drawn again after an attempt.
    Wait,
    /// A person's pause before the click, until `at`.
    Settle { at: u64 },
    /// The click is with the browser.
    Clicking,
    /// Clicked at `at`: the outcome shows within LOST_CLICK_MS, or the click was lost.
    Verify { at: u64 },
    /// A grid shows: the local model plays it (plan E2b).
    Grid(Box<Play>),
    /// GeeTest's task shows: its board played by the rule (plan E4c), its slider by a look and a drag (plan E4d).
    Board(Box<dyn Played>),
    /// The challenge closed at `at` without a pass: the next attempt after CLOSED_MS and `grace`.
    Closed { at: u64, grace: u64 },
    /// No attempt left: a late pass may still come before the budget ends.
    Last,
}

struct Series {
    /// The captcha as last seen.
    captcha: CaptchaInfo,
    started: u64,
    budget_ms: u64,
    max_attempts: u32,
    types: Option<Vec<String>>,
    attempts: u32,
    phase: Phase,
    /// The generation of the attempt, or of its grid or board play once one began (review F2).
    play: u64,
    /// The attempt's strategy now (behavioral, local-model, board), and those the series used, in order (plan E4c: a
    /// series begun on a board has no behavioral one).
    on: &'static str,
    used: Vec<&'static str>,
    /// Begun by the policy's manualMode without a client (plan E2c).
    manual: bool,
    /// When the current settling began.
    settle_from: u64,
    /// The last task's play once its box closed (review of task 2, Codex C1): its serial, GeeTest's count of
    /// refusals when it began, its move made or lost and when — for the task that comes next.
    last: Option<Box<dyn Played>>,
    /// The widget's drags given to the browser — pressed or under way — across the tab's series (Solver::dragged):
    /// v3's at V3_ATTEMPTS get no more, whatever its serials (Codex plan review 4).
    dragged: u32,
    /// GeeTest's refreshes the series pressed on word, nine and icon tasks (plans E4e1, E4e2, 4д-3б): REFRESH_MAX at
    /// most, one count for all; none is an attempt.
    refreshes: u32,
}

impl Series {
    /// A word, nine or icon task's refresh went out before its box closed (plans E4e1, E4e2, 4д-3б; review of task 2,
    /// Codex 1): GeeTest's next task is awaited until OUTCOME_MS after it — the same attempt, not the close's next one.
    fn refreshing(&self, now: u64) -> bool {
        self.last.as_ref().is_some_and(|p| p.refreshed() && p.over() && !p.spent(now))
    }

    fn clicking(&self) -> bool {
        match &self.phase {
            Phase::Clicking => true,
            Phase::Grid(play) => play.clicking(),
            Phase::Board(play) => play.clicking(),
            _ => false,
        }
    }

    /// The board whose first click is with the browser: its press may be out — a series that calls it off spends the
    /// board (C238), the browser never tells that click's end.
    fn pressing(&self) -> Option<u32> {
        match &self.phase {
            Phase::Board(p) if p.pressing() => Some(p.serial()),
            _ => None,
        }
    }

    /// The attempt goes on under `strategy`, one the series used (captchaFailed's strategies).
    fn use_strategy(&mut self, strategy: &'static str) {
        self.on = strategy;
        if !self.used.contains(&strategy) {
            self.used.push(strategy);
        }
    }
}

/// A tab's solver: one series at a time (the tab has one input), the captchas in the order the detector found them.
#[derive(Default)]
pub struct Solver {
    series: Option<Series>,
    /// Captchas a client asked for (Ombra.solveCaptcha), in the order asked.
    queued: Vec<u32>,
    /// How each captcha's last series ended: true solved, false failed.
    ended: HashMap<u32, bool>,
    /// The serials of the tab's spent GeeTest boards (plan E4c2-2, Codex review): one whose first press went out — spent
    /// then, or when the first click is called off under way, its press maybe out (C238) — or one a series ended solved
    /// on; no series plays it again, whatever captcha shows it, however the series began; a board merely shown, or one
    /// whose clicks the browser never pressed, is not spent (C236); the last SPENT.
    spent: Vec<u32>,
    /// The tab is out of sight (set_hidden); `hid`: it went out of sight since the last step, even if shown again.
    hidden: bool,
    hid: bool,
    /// When a person's input last reached the tab (Solver::input); `input_new`: since the last step.
    input: Option<u64>,
    input_new: bool,
    /// The last generation given (review F2): each attempt and each grid play — an attempt's grid, a new document of
    /// its challenge frame — gets the next one, whatever the series.
    play: u64,
    /// The grids of reCAPTCHA's responses in the tab's frames, the last grid::METAS (Solver::response).
    metas: Vec<Meta>,
    /// The drags each widget was given (Series::dragged) — a drag ended unpressed takes its count back; by its element,
    /// whatever its captcha's id (Codex review C3: bind's panel hidden and shown again). One entry a dragged widget of
    /// the tab, never dropped: a hidden widget's count must stand.
    dragged: HashMap<Widget, u32>,
    /// Each Gee's slider captures by its chain of slide tasks (Codex plan review 1, review C1, the addendum at the review
    /// cap). The accepted cost: a broken chain — a task the solver never owned the picture of — hands off the Gee's
    /// later tasks until a new document (recovery: a reload).
    shots: HashMap<Chain, Shots>,
    /// The last step's time: when an answer between steps came, at the earliest (Codex review C6, round 3).
    now: u64,
}

/// A widget the solver counts drags of (Codex review C3): a container's element in the main frame's
/// document (CaptchaInfo.element), else the captcha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Widget {
    Element(u64, u64),
    Captcha(u32),
}

fn widget(c: &CaptchaInfo) -> Widget {
    c.element.map_or(Widget::Captcha(c.id), |(d, e)| Widget::Element(d, e))
}

/// A GeeTest state whose slide tasks chain (addendum at the review cap): the main frame's document, the host frame and
/// the version — the detector's Gee, whose slide pictures Slide.index counts; whatever element shows them (a re-detect,
/// a new element: the same chain).
type Chain = (Option<u64>, String, String);

fn chain(c: &CaptchaInfo) -> Chain {
    (c.element.map(|e| e.0), c.frame_id.clone(), c.variant.clone())
}

/// A task keeps its last SHOTS captures.
const SHOTS: usize = 64;

/// A Gee's slider captures by task (Codex review C1, rounds 3-5, the addendum at the review cap): its slide task now
/// (its serial and index) and that task's captures, and the task served just before it — what that one's own picture
/// had to differ from and its captures — (None: the task now is index 1, the document's first slide picture: nothing to
/// differ from), whatever play or element each capture was of. A task of index n > 1 differs from the own picture of
/// index n − 1 only: the solver never served n − 1 (two /loads between two steps, a widget first seen at n) — none
/// known (Kept::Lost), handed off. The order is the calls' (round 4: no tie of ms): a capture is of the last task
/// served before it was asked for; a task is served at the step it is first seen at, before any capture of that step.
#[derive(Default)]
struct Shots {
    task: Option<(u32, u32)>,
    taken: Vec<Shot>,
    before: Option<(Kept, Vec<Shot>)>,
}

/// A capture: its look (captcha, play, seq) and its thumbnail once answered — None while not, or for good (lost, an
/// answer without one); `trusted`: its answer showed the task's own picture by its bodies (plan E4d2); `rejected`: the
/// shown check said it is not (Codex's review r1).
struct Shot {
    look: (u32, u64, u32),
    thumb: Option<Vec<u8>>,
    trusted: bool,
    rejected: bool,
}

/// What a task's own picture had to differ from, kept once the next task came: nothing (index 1), its predecessor's
/// own picture, or none known.
enum Kept {
    First,
    Thumb(Vec<u8>),
    Lost,
}

impl Kept {
    fn of(&self) -> Before<'_> {
        match self {
            Kept::First => Before::Nothing,
            Kept::Thumb(t) => Before::Thumb(t),
            Kept::Lost => Before::Wait,
        }
    }
}

/// A task's own picture (Codex review, round 5): the later of its last two consecutive captures a look takes —
/// painted, alike, novel against `before`, what the task had to differ from (slide::settled) —, or alike and both shown
/// by the task's bodies (plan E4d2, Codex plan review 7: the bodies prove the picture, no novelty needed). A pair
/// alike but not novel is the picture before the task's, still shown; none: the task was replaced before its picture
/// was seen. A capture the shown check rejected is none, nor any before it (Codex's review r1): the task's last word
/// on its picture was "not shown" — it owns none unless captures shown by its bodies came after.
fn own<'a>(before: Before, taken: &'a [Shot]) -> Option<&'a [u8]> {
    let after = taken.iter().rposition(|s| s.rejected).map_or(0, |i| i + 1);
    taken[after..].windows(2).rev().find_map(|w| match (&w[0].thumb, &w[1].thumb) {
        (Some(a), Some(b)) if slide::settled(Some(a), b, before) => Some(b.as_slice()),
        (Some(a), Some(b)) if w[0].trusted && w[1].trusted && slide::differ(a, b) <= slide::STILL => Some(b.as_slice()),
        _ => None,
    })
}

impl Shots {
    /// Task `serial` of `index` seen: a new one makes the task now the one before (its reference kept as it stands) —
    /// none known unless the task now is index − 1; only index 1 needs none. Index 0 is the detector's broken chain (a
    /// GeeTest answer the browser could not copy, a page back from the cache; plan E4d, task 3): none known — for the
    /// task now too once its index turns 0.
    fn serve(&mut self, serial: u32, index: u32) {
        if let Some(t) = self.task.as_mut().filter(|t| t.0 == serial) {
            if index == 0 && t.1 != 0 {
                t.1 = 0;
                // Broken: none of the task before's captures is a reference, a pair its bodies showed neither (Codex's
                // review r1: a gap in the chain wins over trust).
                self.before = Some((Kept::Lost, Vec::new()));
            }
            return;
        }
        let gap = self.task.map(|t| t.1 + 1) != Some(index);
        let kept = match &self.before {
            _ if gap => Kept::Lost,
            None => Kept::First,
            Some((k, taken)) => own(k.of(), taken).map_or(Kept::Lost, |b| Kept::Thumb(b.to_vec())),
        };
        // Across a gap the task now is not the new one's before: its captures go, its trusted pair with them (review r1).
        let taken = std::mem::take(&mut self.taken);
        self.before = (index != 1).then_some((kept, if gap { Vec::new() } else { taken }));
        self.task = Some((serial, index));
    }

    /// The capture of `look`, of the task now or the one before.
    fn shot(&mut self, look: (u32, u64, u32)) -> Option<&mut Shot> {
        let before = self.before.iter_mut().flat_map(|b| b.1.iter_mut());
        self.taken.iter_mut().chain(before).find(|e| e.look == look)
    }

    /// What task `serial`'s captures must differ from (Codex review C1, rounds 4, 5): the own picture of the task
    /// served just before it — never an older one in its place.
    fn before(&self, serial: u32) -> Before<'_> {
        if self.task.map(|t| t.0) != Some(serial) {
            return Before::Wait;
        }
        match &self.before {
            None => Before::Nothing,
            Some((k, taken)) => own(k.of(), taken).map_or(Before::Wait, Before::Thumb),
        }
    }
}

/// What a slider task's captures must differ from (Codex review C1, rounds 3-5, the addendum at the review cap): the
/// own picture of its Gee's task of the index before (Thumb), none needed — index 1 (Nothing) —, or none known — that
/// task never served to the solver, replaced before its own picture was seen settled, a capture of it unanswered, or the
/// task not known served (Wait): no capture of the task is new while so — it is handed off at DRAW_MS.
#[derive(Debug, Clone, Copy)]
pub enum Before<'a> {
    Nothing,
    Thumb(&'a [u8]),
    Wait,
}

/// A widget the behavioral strategy can click: a click point and a task type the module solves that `types` allow —
/// GeeTest's button of any kind the types allow (plan E4b; SUPPORTED stays the module's own list).
fn solvable(c: &CaptchaInfo, policy: &Policy) -> bool {
    c.click.is_some()
        && (c.vendor == GEETEST || SUPPORTED.contains(&c.task_type.as_str()))
        && policy.types.as_ref().map_or(true, |t| t.contains(&c.task_type))
}

/// A GeeTest task the series plays (plans E4c, E4d): a board by its cells (board::Play), a slider by a look and a drag
/// (slide::Play). Its probe's, look's and click's ends come back here; it tells the series where it stands.
pub trait Played: std::fmt::Debug {
    /// The task's strategy: board, slide.
    fn strategy(&self) -> &'static str;
    /// The task played: its serial is the detector's.
    fn serial(&self) -> u32;
    /// The captcha's rejections when the play began (or the attempt, `rebase`): more by the next task — GeeTest refused
    /// a move on this one.
    fn rejections(&self) -> u32;
    fn rebase(&mut self, rejections: u32);
    /// The move was made or lost: nothing more on this task.
    fn over(&self) -> bool;
    /// The move was made: its press went out.
    fn moved(&self) -> bool;
    /// GeeTest's refresh was pressed instead of a move (plans E4e1, E4e2, 4д-3б: a word, nine or icon task not sure):
    /// the next task is the series' refresh, the same attempt.
    fn refreshed(&self) -> bool {
        false
    }
    /// The move's first click is with the browser: its press may be out — a series that calls it off spends the task
    /// (C238).
    fn pressing(&self) -> bool;
    /// The move was made or lost OUTCOME_MS ago or more: a task coming next is too late to be played.
    fn spent(&self, now: u64) -> bool;
    fn clicking(&self) -> bool;
    /// A person's input reached the tab at `now` (plan E2c); `call_off`: the browser called the click under way off
    /// before its press.
    fn input(&mut self, now: u64, call_off: bool);
    /// A person's pause, or a hidden tab, stands the play from `now`.
    fn stand(&mut self, now: u64);
    /// The task's box closed at `now` (its click under way called off, its end never told).
    fn close(&mut self, now: u64);
    /// The same task back in its box: the play goes on under generation `play` from `now`.
    fn reopen(&mut self, play: u64, now: u64);
    /// The answer of this play's probe `seq` from `frame`.
    fn probed(&mut self, frame: &str, play: u64, seq: u32, result: &str);
    /// The answer of this play's look `seq` (a slider's: slide::look), come at `now` at the earliest; `before`: what
    /// the task's captures must differ from (Codex plan review 1, review C1).
    fn looked(&mut self, _now: u64, _play: u64, _seq: u32, _answer: &str, _before: Before) {}
    /// The click with the browser ended, its press made; `play`: the click's. True: it was the move's first press —
    /// the series spends the task (C238).
    fn clicked(&mut self, now: u64, play: u64) -> bool;
    /// The click with the browser ended without its press.
    fn unpressed(&mut self, now: u64, play: u64);
    /// Where `aim` (`tile`) is now, CSS px of the host frame; None: the browser calls the click off.
    fn aim(&self, aim: &str, tile: Option<usize>) -> Option<(f64, f64)>;
    /// One step at `now`.
    fn advance(&mut self, now: u64, out: &mut Step) -> Turn;
}

/// GeeTest's task the series plays (plans E4c, E4d), of a kind `types` allow (None: every kind): the board /load served
/// (match, winlinze) or the slide task its answers served (v4 /load, v3 get.php) while GeeTest has not killed it — its
/// serial and its strategy.
fn task_of(c: &CaptchaInfo, types: Option<&[String]>) -> Option<(u32, &'static str)> {
    let kind = c.task_type.as_str();
    if c.vendor != GEETEST || !types.map_or(true, |t| t.contains(&c.task_type)) {
        return None;
    }
    if board::KINDS.contains(&kind) {
        return c.board.as_ref().map(|b| (b.serial, board::STRATEGY));
    }
    if slide::KINDS.contains(&kind) {
        return c.slide.as_ref().filter(|t| !t.dead).map(|t| (t.serial, slide::STRATEGY));
    }
    if word::KINDS.contains(&kind) {
        return c.board.as_ref().filter(|b| b.kind == kind).map(|b| (b.serial, word::STRATEGY));
    }
    if nine::KINDS.contains(&kind) {
        return c.board.as_ref().filter(|b| b.kind == kind).map(|b| (b.serial, nine::STRATEGY));
    }
    None
}

/// A new play of captcha `c`'s task (task_of) under generation `play` from `now`; `refresh`: a word, icon (word's
/// second mode, word::KINDS) or nine task may still press GeeTest's refresh (plans E4e1, E4e2, 4д-3б).
fn play_of(c: &CaptchaInfo, play: u64, now: u64, refresh: bool) -> Option<Box<dyn Played>> {
    let (id, frame) = (c.id, c.frame_id.clone());
    if board::KINDS.contains(&c.task_type.as_str()) {
        let b = c.board.clone()?;
        return Some(Box::new(board::Play::new(id, frame, b, c.rejections, play, now)));
    }
    if word::KINDS.contains(&c.task_type.as_str()) {
        let b = c.board.clone()?;
        return Some(Box::new(word::Play::new(id, frame, b, c.rejections, play, now, refresh)));
    }
    if nine::KINDS.contains(&c.task_type.as_str()) {
        let b = c.board.clone()?;
        return Some(Box::new(nine::Play::new(id, frame, b, c.rejections, play, now, refresh)));
    }
    let t = c.slide.clone()?;
    Some(Box::new(slide::Play::new(id, frame, t, c.rejections, play, now)))
}

/// GeeTest's task shown (plans E4c-7, E4d-8): a series starts on it with no click (bind's box after the site's action, a
/// box a client opened itself).
fn on_task(c: &CaptchaInfo, policy: &Policy) -> bool {
    c.state == State::Challenge && task_of(c, policy.types.as_deref()).is_some()
}

/// Something to solve now or soon: loading (the series waits for the widget), ready or expired; or GeeTest's task shown.
fn startable(c: &CaptchaInfo, policy: &Policy) -> bool {
    solvable(c, policy) && matches!(c.state, State::Loading | State::Ready | State::Expired) || on_task(c, policy)
}

impl Solver {
    pub fn new() -> Self {
        Self::default()
    }

    /// The tab is out of sight — behind another tab, its window hidden (review M3 of E2a): a person clicks nothing
    /// there. No series starts, and a series under way pauses before its click (back to waiting for the widget, the
    /// person's pause again once shown; a grid's play stops where it is; a board's is stood from the next step —
    /// looked at afresh once shown, its move lost past the first press, plan E4c); its budget runs on.
    pub fn set_hidden(&mut self, hidden: bool) {
        self.hid |= hidden;
        self.hidden = hidden;
    }

    /// A person's input of the OS — the mouse, the wheel, a key, not automation's — reached the tab at `now` (plan
    /// E2c, spec 5.5). For the policy's manualResumeMs from it every series stands as in a hidden tab: none starts,
    /// one under way gets the person's pause again before its click, a grid's play stops where it is; the budget runs
    /// on, and a pass meanwhile ends the series. `call_off`: the browser called off the module's click under way before
    /// its press (a press already out goes on to its end): nothing of it is spent — after the pause the attempt clicks
    /// the widget again, under a new generation (review F2), a grid the same tile, «Verify» or reload. A click being
    /// settled (scheduled, not issued) is settled afresh after the pause (step does it), even if no step fell inside
    /// it; a grid's round starts again from a fresh look (E2c's final review). Past a board's first press the input
    /// loses its move, whatever the pause (board::Play::input, plan E4c). Contract: after `call_off` the caller must
    /// not report the called-off click's end through `clicked`.
    pub fn input(&mut self, now: u64, call_off: bool) {
        self.input = Some(now);
        self.input_new = true;
        let Some(s) = self.series.as_mut() else { return };
        match &mut s.phase {
            Phase::Clicking if call_off => {
                self.play += 1;
                s.play = self.play;
                s.phase = Phase::Wait;
            }
            Phase::Grid(play) if call_off => play.call_off(),
            Phase::Board(play) => {
                let drag = play.clicking() && play.strategy() == slide::STRATEGY;
                play.input(now, call_off);
                // Called off before its press (4г's final review M3): no drag of the widget's.
                if drag && !play.clicking() {
                    undrag(s, &mut self.dragged);
                }
            }
            _ => {}
        }
    }

    /// What the solver keeps of a tab's sliders (plan E4d2, M2): the chains of captures, the widgets' drags.
    #[doc(hidden)]
    pub fn kept(&self) -> (usize, usize) {
        (self.shots.len(), self.dragged.len())
    }

    /// One step at `now` (ms): after the detector's captchas changed, or time passed. `client`: a CDP client drives
    /// the tab (plan E2-4); without one the module starts nothing of itself unless the policy's `manualMode`.
    /// `waiting`: client input held by the last series has not all gone yet — no series starts until it has (plan
    /// E2-10: a client command waits for one series at most).
    pub fn step(&mut self, now: u64, captchas: &[CaptchaInfo], policy: &Policy, client: bool, waiting: bool) -> Step {
        let mut out = Step::default();
        let here = |id: u32| captchas.iter().any(|c| c.id == id);
        self.ended.retain(|&id, _| here(id));
        self.now = now;
        // A tab's slider records of an older document than the newest a captcha is of go (4г's final review M2): its
        // widgets and their pictures are gone with it.
        if let Some(newest) = captchas.iter().filter_map(|c| c.element.map(|e| e.0)).max() {
            self.shots.retain(|k, _| k.0.map_or(true, |d| d >= newest));
            self.dragged.retain(|w, _| !matches!(w, Widget::Element(d, _) if *d < newest));
        }
        // Each widget's slide task served (Codex review C1, rounds 3-5): at the step it is first seen at, before any
        // capture this step asks for.
        for c in captchas {
            if let Some(t) = &c.slide {
                self.shots.entry(chain(c)).or_default().serve(t.serial, t.index);
            }
        }
        // A pass seen after a failed series (the page solved it itself) re-arms the restart on expiry or a new board.
        for c in captchas.iter().filter(|c| c.state == State::Solved) {
            if let Some(e) = self.ended.get_mut(&c.id) {
                *e = true;
            }
        }
        self.queued.retain(|&id| here(id));
        let paused = self.input.is_some_and(|t| now < t.saturating_add(u64::from(policy.manual_resume_ms)));
        let stand = self.hidden || paused;
        // A click being settled when a person's input came is settled afresh, even if no step fell inside the pause.
        if let (Some(t), true) = (self.input, policy.manual_resume_ms > 0) {
            if let Some(s) = self.series.as_mut().filter(|s| matches!(s.phase, Phase::Settle { .. }) && t >= s.settle_from) {
                s.phase = Phase::Wait;
            }
        }
        // A grid's play a person's pause stands — even one no step fell inside — goes on from a fresh look once it is
        // over (E2c's final review): the person may have ticked tiles, reloaded or verified meanwhile. A board's play
        // is stood by a hidden tab too, even one shown again before this step, from this step (plan E4c).
        let fresh = std::mem::take(&mut self.input_new) && policy.manual_resume_ms > 0;
        let hid = std::mem::take(&mut self.hid);
        match self.series.as_mut().map(|s| &mut s.phase) {
            Some(Phase::Grid(play)) if fresh => play.stand(),
            Some(Phase::Board(play)) if fresh || hid || stand => play.stand(now),
            _ => {}
        }
        // A series that ends hands the tab to the next one in the same step, unless client input waits: then it goes
        // first, and the next series starts once it has all gone.
        for _ in 0..2 {
            if self.series.is_none() && !waiting && !stand && self.candidate(captchas, policy, client).is_some() {
                if out.started {
                    break;
                }
                self.start(now, captchas, policy, client, &mut out);
            }
            let Some(mut s) = self.series.take() else { break };
            let (from, look) = (out.clicks.len(), out.look.as_ref().map(|l| (l.play, l.seq)));
            let ended = Self::advance(&mut s, now, captchas, stand, &mut self.play, &self.metas, &mut self.spent, &mut out);
            // A slider's capture is taken now, of the task now (Codex review C1, rounds 3-5).
            if let Some(l) = out.look.as_ref().filter(|l| l.request.get("slide").is_some() && look != Some((l.play, l.seq))) {
                let taken = &mut self.shots.entry(chain(&s.captcha)).or_default().taken;
                taken.push(Shot { look: (l.captcha, l.play, l.seq), thumb: None, trusted: false, rejected: false });
                // ponytail: SHOTS a task — an older pair is its own picture only when none of the last is (a hand-off
                // then, never a guess); bounded memory over a task played by series after series.
                if taken.len() > SHOTS {
                    taken.remove(0);
                }
            }
            // The widget's drags (Codex plan review 4): each one given to the browser counts, until it ends unpressed.
            let drags = out.clicks[from..].iter().filter(|k| k.drag.is_some()).count() as u32;
            if drags > 0 {
                s.dragged += drags;
                self.dragged.insert(widget(&s.captcha), s.dragged);
            }
            match ended {
                None => {
                    self.series = Some(s);
                    break;
                }
                Some(solved) => {
                    if s.clicking() {
                        out.cancel.push(s.captcha.id);
                    }
                    // The first click called off under way (C238), and the task the series passed on (C236).
                    let c = &s.captcha;
                    let task = c.board.as_ref().map(|b| b.serial).or(c.slide.as_ref().map(|t| t.serial));
                    for serial in s.pressing().into_iter().chain(task.filter(|_| solved)) {
                        spend(&mut self.spent, serial);
                    }
                    self.ended.insert(s.captcha.id, solved);
                }
            }
        }
        out.hold = self.series.is_some();
        out.manual = self.series.as_ref().is_some_and(|s| s.manual);
        out.paused = paused && self.series.is_some();
        out
    }

    /// The browser made the click of `captcha` (or could not: the attempt then goes on as a lost click, a grid's round
    /// as the lab's after a click that did not land). `play`: the click's; the end of a click of another attempt or
    /// play is dropped (review F2). A GeeTest task's first press spends the task at once (C238).
    pub fn clicked(&mut self, now: u64, captcha: u32, play: u64) {
        let Some(s) = self.series.as_mut().filter(|s| s.captcha.id == captcha) else { return };
        match &mut s.phase {
            Phase::Clicking if play == s.play => s.phase = Phase::Verify { at: now },
            Phase::Grid(p) => p.clicked(now, play),
            Phase::Board(p) => {
                if p.clicked(now, play) {
                    spend(&mut self.spent, p.serial());
                }
            }
            _ => {}
        }
    }

    /// The browser ended the click of `captcha` without its press (plan E4c-5, Codex review: it refused the press — the
    /// target moved from where the hand aimed, the tab hid — or had no point to aim at): a board's cell is clicked again
    /// once the board is drawn afresh, a slider's drag after a fresh look (plan E4d); any other click is as `clicked` — a
    /// lost click, as before stage 4c. `play`: the click's.
    pub fn unpressed(&mut self, now: u64, captcha: u32, play: u64) {
        if let Some(s) = self.series.as_mut().filter(|s| s.captcha.id == captcha) {
            if let Phase::Board(p) = &mut s.phase {
                let drag = p.clicking() && p.strategy() == slide::STRATEGY;
                p.unpressed(now, play);
                if drag && !p.clicking() {
                    undrag(s, &mut self.dragged); // no press went out: not one of the widget's drags (Codex plan review 4)
                }
                return;
            }
        }
        self.clicked(now, captcha, play);
    }

    /// A body of reCAPTCHA's /reload or /userverify that challenge frame `frame`'s document got (plan E2c, task 4c;
    /// the browser checks the document is the frame's now): the grids it serves (grid::metas) are kept for the rounds
    /// that show their pictures, whatever the series. The debug log's line of them — payloads as the probe's hashes,
    /// types, MIDs, classes; never a token — or empty when it names none.
    pub fn response(&mut self, frame: &str, body: &str) -> String {
        let new = grid::metas(frame, body);
        if new.is_empty() {
            return String::new();
        }
        let line = serde_json::to_string(&new).unwrap_or_default();
        self.metas.extend(new);
        let over = self.metas.len().saturating_sub(grid::METAS);
        self.metas.drain(..over);
        line
    }

    /// The answer of grid probe (`play`, `seq`) from challenge frame `frame` (plan E2b), or of a board's or a slider's
    /// probe from the host frame (plans E4c, E4d); one of another play is dropped.
    pub fn grid(&mut self, frame: &str, play: u64, seq: u32, result: &str) {
        match self.series.as_mut().map(|s| &mut s.phase) {
            Some(Phase::Grid(p)) => p.probed(frame, play, seq, result),
            Some(Phase::Board(p)) => p.probed(frame, play, seq, result),
            _ => {}
        }
    }

    /// The answer to look (`play`, `seq`) of `captcha`: the model's of a grid (plan E2b) — crates/ombra-grid's JSON, or
    /// the browser's {"unavailable": why} or {"error": why} —, or slide::look's of a slider (plan E4d); one to a look of
    /// another play is dropped.
    pub fn looked(&mut self, captcha: u32, play: u64, seq: u32, answer: &str) {
        // Every slider capture's thumbnail goes to its Gee's history, whatever its play — one replaced since too
        // (Codex review C1, round 3) —, however late (round 4), while its task is the one now or the one before.
        if let Some(e) = self.shots.values_mut().find_map(|h| h.shot((captcha, play, seq))) {
            if e.thumb.is_none() {
                (e.thumb, e.trusted, e.rejected) = (slide::thumb_of(answer), slide::trusted_of(answer), slide::rejected_of(answer));
            }
        }
        let Some(s) = self.series.as_mut().filter(|s| s.captcha.id == captcha) else { return };
        match &mut s.phase {
            Phase::Grid(p) => p.looked(play, seq, answer),
            Phase::Board(p) => {
                let before = self.shots.get(&chain(&s.captcha)).map_or(Before::Wait, |h| h.before(p.serial()));
                p.looked(self.now, play, seq, answer, before);
            }
            _ => {}
        }
    }

    /// Where the click `aim` of `captcha` lies now in its challenge frame (CSS px; tile `tile`, verify, reload) or, of a
    /// GeeTest task, in its host frame (a board's `cell` `tile`, plan E4c; a slider's `handle`, plan E4d); None once it
    /// is gone, another picture or task, or nothing is played: the browser calls the click off (plan E2b).
    pub fn aim(&self, captcha: u32, aim: &str, tile: Option<usize>) -> Option<(f64, f64)> {
        match &self.series.as_ref().filter(|s| s.captcha.id == captcha)?.phase {
            Phase::Grid(play) => play.aim(aim, tile),
            Phase::Board(play) => play.aim(aim, tile),
            _ => None,
        }
    }

    /// As `aim`, with `board` — the detector's task of the captcha now (Detector::board_serial: its board or slide;
    /// plans E4c-5, E4d): a task's aim only while it is the task played — a new answer calls the old one's clicks off at
    /// once, before any probe shows it. The browser asks this one.
    pub fn aim_at(&self, captcha: u32, aim: &str, tile: Option<usize>, board: Option<u32>) -> Option<(f64, f64)> {
        match &self.series.as_ref().filter(|s| s.captcha.id == captcha)?.phase {
            Phase::Board(play) if board != Some(play.serial()) => None,
            _ => self.aim(captcha, aim, tile),
        }
    }

    /// Ombra.solveCaptcha in this tab (plan E2-12): a new series with a new budget for each captcha that matches —
    /// `frame` and `id` when given — and has something to solve (`startable`). The policy's `enabled` does not matter:
    /// the client asks; its `types` do. A series under way goes on. How many matched; the series start from the next
    /// step, one at a time in the order asked.
    pub fn request(&mut self, captchas: &[CaptchaInfo], policy: &Policy, frame: Option<&str>, id: Option<u32>) -> usize {
        let mut n = 0;
        for c in captchas {
            if frame.is_some_and(|f| f != c.frame_id) || id.is_some_and(|i| i != c.id) || !startable(c, policy) {
                continue;
            }
            n += 1;
            if !self.series.as_ref().is_some_and(|s| s.captcha.id == c.id) && !self.queued.contains(&c.id) {
                self.queued.push(c.id);
            }
        }
        n
    }

    /// The next series: an asked-for captcha first; else, with the policy on and a client (or manualMode), the first
    /// ready one in detection order that has not had a series yet — or passed and expired since (plan E2-3), or passed
    /// and shows a GeeTest task not spent (plan E4c2-2: bind's box after the site's reset has no click point, the next
    /// board or slider shows in challenge); a spent task starts none, a new captcha's neither.
    fn candidate<'a>(&self, captchas: &'a [CaptchaInfo], policy: &Policy, client: bool) -> Option<(&'a CaptchaInfo, bool)> {
        for id in &self.queued {
            if let Some(c) = captchas.iter().find(|c| c.id == *id && startable(c, policy)) {
                return Some((c, false));
            }
        }
        if !policy.enabled || !(client || policy.manual_mode) { return None; }
        captchas.iter().find(|c| {
            let fresh = on_task(c, policy) && task_of(c, policy.types.as_deref()).is_some_and(|t| !self.spent.contains(&t.0));
            (matches!(c.state, State::Ready | State::Expired) && solvable(c, policy) || fresh)
                && self.ended.get(&c.id).map_or(true, |&solved| solved && (c.state == State::Expired || fresh))
        }).map(|c| (c, !client))
    }

    fn start(&mut self, now: u64, captchas: &[CaptchaInfo], policy: &Policy, client: bool, out: &mut Step) {
        if let Some((c, manual)) = self.candidate(captchas, policy, client) {
            self.queued.retain(|id| *id != c.id);
            self.begin(now, c, policy, manual, out);
        }
    }

    fn begin(&mut self, now: u64, c: &CaptchaInfo, policy: &Policy, manual: bool, out: &mut Step) {
        out.started = true;
        // GeeTest's task shown with no click (plans E4c-7, E4d-8): the series starts on it, no behavioral strategy in it.
        let on = task_of(c, policy.types.as_deref()).filter(|_| on_task(c, policy)).map_or(STRATEGY, |t| t.1);
        out.events.push(Event::CaptchaSolving { captcha: c.clone(), strategy: on.into(), attempt: 1 });
        self.play += 1;
        self.series = Some(Series {
            captcha: c.clone(),
            started: now,
            budget_ms: u64::from(policy.time_budget_ms),
            max_attempts: policy.max_attempts,
            types: policy.types.clone(),
            attempts: 1,
            phase: Phase::Wait,
            play: self.play,
            on,
            used: vec![on],
            manual,
            settle_from: 0,
            last: None,
            dragged: self.dragged.get(&widget(c)).copied().unwrap_or(0),
            refreshes: 0,
        });
    }

    /// The series at `now`: Some(solved) once it ended (its event is in `out`), None while it goes on. `stand`: the tab
    /// out of sight or a person's pause (plan E2c). `plays`: the solver's last generation; `metas`: Solver::response's;
    /// `spent`: the boards no series plays again (plan E4c2-2), a first click called off under way among them (C238).
    #[allow(clippy::too_many_arguments)]
    fn advance(s: &mut Series, now: u64, captchas: &[CaptchaInfo], stand: bool, plays: &mut u64, metas: &[Meta],
               spent: &mut Vec<u32>, out: &mut Step) -> Option<bool> {
        let Some(c) = captchas.iter().find(|c| c.id == s.captcha.id) else {
            return Some(Self::fail(s, now, "gone", out));
        };
        s.captcha = c.clone();
        // GeeTest killed its slider (v3's forbidden, plan E4d-3): no attempt can pass any more.
        if c.vendor == GEETEST && c.state != State::Solved && c.slide.as_ref().is_some_and(|t| t.dead) {
            return Some(Self::fail(s, now, "attempts", out));
        }
        match c.state {
            State::Solved => {
                out.events.push(Event::CaptchaSolved {
                    captcha: c.clone(),
                    duration_ms: now.saturating_sub(s.started),
                    attempts: s.attempts,
                    rounds: c.rounds,
                    strategy: s.on.into(),
                });
                return Some(true);
            }
            State::Blocked => return Some(Self::fail(s, now, "blocked", out)),
            // GeeTest's board or slider (plans E4c, E4d): played while the policy's types allow its kind and GeeTest
            // served it; one of a kind not allowed, or none served, is handed off below as any task.
            State::Challenge if task_of(c, s.types.as_deref()).is_some() => Self::board(s, now, c, stand, plays, spent, out),
            State::Challenge => {
                // Until the challenge frame's probe tells the task, the detector names the widget's own (a new
                // document in the frame clears it): not known yet — waited for, a play under way goes on.
                let task = c.task_type.as_str();
                // GeeTest's literal "unknown" is no kind either (the 8 s window below).
                let known = !matches!(task, "" | "checkbox") && !(c.vendor == GEETEST && task == "unknown");
                // GeeTest's task that no answer named yet (v3's click kinds until get.php, an ai turned task) is handed
                // off as unknown once the click's window passed (plan E4b), not at the budget's end.
                if !known && c.vendor == GEETEST && matches!(s.phase, Phase::Verify { at } if now >= at + LOST_CLICK_MS) {
                    s.captcha.task_type = "unknown".into();
                    return Some(Self::fail(s, now, "unsupported-task", out));
                }
                // A reCAPTCHA grid the policy's types allow is the local model's (plan E2b); any other task spends
                // the behavioral strategy at once, no attempt wasted on it (plan E2-5). A 3x3 grid is static or
                // dynamic by its round (Play::read: reCAPTCHA's response, else the prompt; plan E2c, task 4c), not by
                // the detector's reading of the prompt: either 3x3 type lets it in, and each round checks its own.
                let allowed = |k: &str| s.types.as_ref().map_or(true, |t| t.iter().any(|x| x == k));
                let three = |k: &str| k == grid::KINDS[0] || k == grid::KINDS[1];
                let grid = (grid::KINDS.contains(&task) || grid::RELOADED.contains(&task))
                    && (allowed(task) || (three(task) && (allowed(grid::KINDS[0]) || allowed(grid::KINDS[1]))));
                if known && (!grid || c.challenge.is_none()) {
                    return Some(Self::fail(s, now, "unsupported-task", out));
                }
                let playing = matches!(s.phase, Phase::Grid(_));
                let frame = c.challenge.clone().filter(|_| known || playing);
                // A new play — the attempt's first grid, or a new document of its frame — under a generation of its
                // own: whatever the old one asked the browser for is not this one's (review F2).
                let new = |f: &String| !matches!(&s.phase, Phase::Grid(p) if p.of(f, c.challenge_document));
                if let Some(frame) = frame.filter(new) {
                    if s.clicking() {
                        out.cancel.push(c.id);
                    }
                    if s.on != grid::STRATEGY {
                        s.use_strategy(grid::STRATEGY);
                        out.events.push(Event::CaptchaSolving {
                            captcha: c.clone(),
                            strategy: grid::STRATEGY.into(),
                            attempt: s.attempts,
                        });
                    }
                    *plays += 1;
                    s.play = *plays;
                    s.phase = Phase::Grid(Box::new(Play::new(c.id, frame, c.challenge_document, s.play)));
                }
            }
            _ => {}
        }
        let end = s.started + s.budget_ms;
        if now >= end {
            let reason = if s.attempts >= s.max_attempts { "attempts" } else { "budget" };
            return Some(Self::fail(s, now, reason, out));
        }
        if let Phase::Board(play) = &mut s.phase {
            if c.state == State::Challenge {
                if stand {
                    return None;
                }
                match play.advance(now, out) {
                    Turn::On => return None,
                    Turn::HandOff => return Some(Self::fail(s, now, "unsupported-task", out)),
                    Turn::Unavailable => return Some(Self::fail(s, now, "model-unavailable", out)),
                    // A refresh's next task is awaited while the box shows; the budget bounds it, as Last's did (final
                    // review 4д-2, I-2: a refresh is no move).
                    Turn::Spent if play.refreshed() => return None,
                    Turn::Spent => {
                        s.phase = Phase::Last;
                        return None;
                    }
                }
            }
            // The box closed without a pass (as a grid's challenge): a click under way would land on the page; the
            // next attempt clicks the button again once it is drawn. The play is kept for the board that comes next
            // (Codex C1).
            if play.clicking() {
                out.cancel.push(c.id);
            }
            if play.pressing() {
                spend(spent, play.serial());
            }
            play.close(now);
            let grace = if play.moved() { CLOSED_GRACE_MS } else { 0 };
            if let Phase::Board(play) = std::mem::replace(&mut s.phase, Phase::Closed { at: now, grace }) {
                s.last = Some(play);
            }
        }
        if let Phase::Grid(play) = &mut s.phase {
            if c.state == State::Challenge {
                if stand {
                    return None;
                }
                let failed = play.advance(now, s.types.as_deref(), metas, out);
                return failed.map(|reason| Self::fail(s, now, reason, out));
            }
            // The challenge closed without a pass (solver.py's "closed"): a click under way would land on the page.
            if play.clicking() {
                out.cancel.push(c.id);
            }
            let grace = if play.verified() { CLOSED_GRACE_MS } else { 0 };
            s.phase = Phase::Closed { at: now, grace };
        }
        if c.state == State::Challenge {
            return None; // a task not known yet
        }
        // An expired pass is clicked once the widget is drawn again: the detector reports Expired before readiness.
        // Nothing is clickable in a tab out of sight or while a person works.
        let clickable = !stand && (c.state == State::Ready || (c.state == State::Expired && c.ready));
        match s.phase {
            Phase::Wait if clickable => {
                // Turnstile's managed check gets its window to pass by itself before the first click only.
                let pause = if s.attempts == 1 && c.vendor == "turnstile" { SELF_PASS_MS } else { SETTLE_MS };
                s.settle_from = now;
                s.phase = Phase::Settle { at: now + pause };
            }
            Phase::Settle { .. } if !clickable => s.phase = Phase::Wait,
            Phase::Settle { at } if now >= at => {
                if let Some(p) = c.click {
                    out.clicks.push(Click {
                        captcha: c.id,
                        frame_id: c.frame_id.clone(),
                        x: p.x,
                        y: p.y,
                        aim: None,
                        tile: None,
                        play: s.play,
                        drag: None,
                    });
                }
                s.phase = Phase::Clicking;
            }
            // A lost click (C24), or a challenge closed without a pass (solver.py, C23): the next attempt clicks the
            // checkbox again once it is drawn, as the lab's solver does — while attempts and RECLICK_MIN_MS of the
            // budget are left. A board's box with no button to click (bind's; review of task 2, R2) has no such
            // attempt: the series waits — its next board is the next attempt (Solver::board), a late pass counts. A word
            // task's refresh out before the close waits for GeeTest's next task first (Series::refreshing).
            Phase::Verify { at } if now >= at + LOST_CLICK_MS => Self::again(s, now, end, plays, out),
            Phase::Closed { at, grace }
                if now >= at + CLOSED_MS + grace && !s.refreshing(now) && (c.click.is_some() || s.last.is_none()) =>
            {
                Self::again(s, now, end, plays, out)
            }
            _ => {}
        }
        None
    }

    /// GeeTest's task of captcha `c` shown (plans E4c-6, E4d-7) — a board or a slider: the attempt's first one; a new
    /// one after a refusal — the captcha's rejections grew since the old one's play began (GeeTest's own count, whatever
    /// order the click's end came in; Codex review) — the next attempt, while attempts and RECLICK_MIN_MS of the budget
    /// are left, else no more moves; a new one with no refusal (a refresh mid-move) played again in the same attempt; one
    /// that comes OUTCOME_MS or more after the old one's move — no more moves either (a late pass still counts), but
    /// after a word, nine or icon task's refresh, no move, it is played while the budget lasts (final review 4д-2, I-2). v3's
    /// slider keeps its picture after a refusal (plan E4d-7): the same one, its drag refused, is the next attempt —
    /// a fresh look and a drag of its own —, at most V3_ATTEMPTS. Each a play of its own (review F2); a click of the old
    /// one under way is called off. Last stays Last. Across its box's close (review of task 2, Codex C1) the old task
    /// still counts: within the close's delay as above; the same task back goes on as its play stood (no click more past
    /// its first press) — after the button's retry, one whose move was made or lost is waited past (N1); past the delay
    /// with no button to click (R2), a new one is the next attempt. A play that begins while the series stands begins
    /// stood (R1). A spent task this series has no play of (plan E4c2-2: one another series passed on, or played) is
    /// never played: the series waits for a new one.
    fn board(s: &mut Series, now: u64, c: &CaptchaInfo, stand: bool, plays: &mut u64, spent: &mut Vec<u32>,
             out: &mut Step) {
        let Some((serial, strategy)) = task_of(c, s.types.as_deref()) else { return };
        let old = match &s.phase {
            Phase::Board(p) => Some(&**p),
            _ => s.last.as_deref(),
        };
        let same = old.is_some_and(|p| p.serial() == serial);
        // A word, nine or icon task's refresh brings the next one (plans E4e1, E4e2, 4д-3б): the series' refresh, not
        // an attempt.
        let refreshed = !same && old.is_some_and(|p| p.refreshed());
        let v3 = c.slide.as_ref().is_some_and(|t| t.version == Version::V3) && strategy == slide::STRATEGY;
        let retry = v3 && same && old.is_some_and(|p| p.moved() && c.rejections > p.rejections());
        let (within, past) = match &s.phase {
            Phase::Last => return,
            Phase::Board(p) if p.serial() == serial && !retry => return,
            Phase::Board(_) => (true, false),
            Phase::Closed { at, grace } => {
                let past = now >= at + CLOSED_MS + grace && !s.refreshing(now);
                (!past, past)
            }
            _ => (false, false),
        };
        // The same task, its move made or lost in an attempt before this one (the button's retry, Codex N1): never
        // clicked, nor this attempt's — GeeTest's next one is waited for.
        if same && !retry && !matches!(s.phase, Phase::Closed { .. }) && old.is_some_and(|p| p.over()) {
            return;
        }
        // A spent task with no play of this series (plan E4c2-2): never played — the next one is waited for.
        if !same && spent.contains(&serial) {
            return;
        }
        // A refresh's next task is never late: a refresh is no move (final review 4д-2, I-2).
        let late = within && old.is_some_and(|p| p.spent(now) && !p.refreshed());
        let next = retry || past || within && old.is_some_and(|p| c.rejections > p.rejections());
        let new = !same || retry;
        if let Some(serial) = s.pressing() {
            spend(spent, serial);
        }
        if s.clicking() {
            out.cancel.push(c.id);
        }
        if v3 {
            s.max_attempts = s.max_attempts.min(slide::V3_ATTEMPTS); // its attempts are V3_ATTEMPTS at most
            // ... and its widget's drags, whatever its serials (Codex plan review 4): no play of a third.
            if new && s.dragged >= slide::V3_ATTEMPTS {
                s.phase = Phase::Last;
                return;
            }
        }
        if new {
            if late {
                s.phase = Phase::Last;
                return;
            }
            s.refreshes += u32::from(refreshed);
            if next {
                if s.attempts >= s.max_attempts || (s.started + s.budget_ms).saturating_sub(now) < RECLICK_MIN_MS {
                    s.phase = Phase::Last;
                    return;
                }
                s.attempts += 1;
            }
        }
        if new && next || s.on != strategy {
            s.use_strategy(strategy);
            let attempt = s.attempts;
            out.events.push(Event::CaptchaSolving { captcha: c.clone(), strategy: strategy.into(), attempt });
        }
        *plays += 1;
        s.play = *plays;
        let mut play = match s.last.take().filter(|_| same && !retry) {
            Some(mut play) => {
                play.reopen(s.play, now);
                play
            }
            None => {
                let Some(play) = play_of(c, s.play, now, s.refreshes < word::REFRESH_MAX) else { return };
                play
            }
        };
        if stand {
            play.stand(now);
        }
        s.phase = Phase::Board(play);
    }

    fn again(s: &mut Series, now: u64, end: u64, plays: &mut u64, out: &mut Step) {
        if s.attempts < s.max_attempts && end - now >= RECLICK_MIN_MS {
            s.attempts += 1;
            // The board kept across its box's close counts GeeTest's refusals from this attempt's start (Codex N1).
            if let Some(play) = s.last.as_mut() {
                play.rebase(s.captcha.rejections);
            }
            *plays += 1;
            s.play = *plays;
            s.use_strategy(STRATEGY);
            out.events.push(Event::CaptchaSolving { captcha: s.captcha.clone(), strategy: STRATEGY.into(), attempt: s.attempts });
            s.phase = Phase::Wait;
        } else {
            s.phase = Phase::Last;
        }
    }

    fn fail(s: &Series, now: u64, reason: &str, out: &mut Step) -> bool {
        out.events.push(Event::CaptchaFailed {
            captcha: s.captcha.clone(),
            attempts: s.attempts,
            strategies: s.used.iter().map(|x| x.to_string()).collect(),
            duration_ms: now.saturating_sub(s.started),
            reason: reason.into(),
        });
        false
    }
}

/// A drag given to the browser that no press followed (unpressed, or called off by a person's input): the widget's
/// count takes it back (Codex plan review 4; 4г's final review M3).
fn undrag(s: &mut Series, dragged: &mut HashMap<Widget, u32>) {
    s.dragged = s.dragged.saturating_sub(1);
    dragged.insert(widget(&s.captcha), s.dragged);
}

/// Spends board `serial` (plan E4c2-2, C238): by event — its first press, its first click called off under way, its
/// pass —, once; the last SPENT kept (serials only grow: the oldest goes).
fn spend(spent: &mut Vec<u32>, serial: u32) {
    if !spent.contains(&serial) {
        spent.push(serial);
        let old = spent.len().saturating_sub(SPENT);
        spent.drain(..old);
    }
}
