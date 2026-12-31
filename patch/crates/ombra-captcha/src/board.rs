//! GeeTest v4's boards (plan E4c): `match` (icon-swap) and `winlinze` (icon-gobang), played as GeeTest serves them. The
//! board is GeeTest's own /load answer (`data.ques`: geetest::board, kept by the detector — CaptchaInfo.board), the move
//! a rule on it (`moves`: a swap, a drop), the input two clicks of the persona's hand in the widget's host frame at the
//! cells' centres. The page's DOM is the board's geometry and its check, never its source (SCRIPT, `drawn`): a cell is
//! clicked only while the probe shows the board being played drawn as /load served it. The prompt's text is never
//! read. No I/O: the series (solver.rs) hands the play the probes' answers and the clicks' ends, the play hands back
//! the probe and the clicks.

use crate::event::Rect;
use crate::geetest::Board;
use crate::grid::{Probe, POLL_MS};
use crate::solver::{Click, Played, Step};
use serde::Deserialize;

/// The board strategy (plan E4c-8): the router's next one after the behavioral click on GeeTest's button, or the first
/// on a box shown without one (bind).
pub const STRATEGY: &str = "board";
/// The task types played: match's and winlinze's (geetest::v4_kind).
pub const KINDS: &[&str] = &["icon-swap", "icon-gobang"];
/// A person's look at the board once it is drawn, before the first click (plan E4c-5).
pub const LOOK_MS: u64 = 1_500;
/// From the first click's end to the second (plan E4c-5).
pub const GAP_MS: u64 = 400;
/// The board drawn as /load served it within this of its arrival, or the task is handed off (plan E4c-3).
pub const DRAW_MS: u64 = 10_000;
/// After the move: GeeTest's pass, or its next board, within this — else no more moves (plan E4c-6).
pub const OUTCOME_MS: u64 = 10_000;
/// The same click refused (unpressed) this many times in a row, and once more: the move on this board is lost
/// (controller's ruling, plan E4c, task 2) — no click more on it, as after an interruption past the first press.
pub const UNPRESSED_MAX: u32 = 3;

/// The board probe (read-only, the isolated world of spec 4.2), run in the widget's host frame: the one shown board
/// (`.geetest_subitem.geetest_match` or `.geetest_winlinze`; none or two: `kind` null) and each of its cells by its class
/// `geetest_item-<i>-<j>` — its box (CSS px of the frame) and its marker: match — the value of its icon's class
/// `geetest_item_<v>`, winlinze — 0 for `geetest_isEmpty`, else 1 (a piece) —; the viewport's size. Recon 2026-10-20
/// (qa/out/g-recon/v4en-iconcrush-1, v4en-gobang-1): match's i runs along x on screen, winlinze's along y — cells are
/// told by their class, never by their place.
pub const SCRIPT: &str = r#"(() => {
const shown = e => { const r = e.getBoundingClientRect(), s = getComputedStyle(e); return r.width > 1 && r.height > 1 && s.visibility !== 'hidden' && s.display !== 'none' && Number(s.opacity) > 0; };
const view = {width: innerWidth, height: innerHeight};
const boards = [...document.querySelectorAll('.geetest_subitem.geetest_match, .geetest_subitem.geetest_winlinze')].filter(shown);
if (boards.length !== 1) return {kind: null, cells: [], view};
const b = boards[0], kind = b.classList.contains('geetest_match') ? 'match' : 'winlinze', cells = [];
const num = (e, re) => { for (const c of e ? e.classList : []) { const m = re.exec(c); if (m) return m.slice(1).map(Number); } return null; };
for (const e of b.querySelectorAll('[class*="geetest_item-"]')) {
  const at = num(e, /^geetest_item-(\d+)-(\d+)$/);
  if (!at) continue;
  const icon = num(e.querySelector('[class*="geetest_item_"]'), /^geetest_item_(\d+)$/);
  const r = e.getBoundingClientRect();
  cells.push({i: at[0], j: at[1], rect: {x: r.x, y: r.y, width: r.width, height: r.height},
              mark: kind === 'match' ? (icon ? icon[0] : null) : (e.classList.contains('geetest_isEmpty') ? 0 : 1)});
  if (cells.length >= 64) break;
}
return {kind, cells, view};
})()"#;

/// A move on a board: the cell clicked first and the one clicked second, (row, column) of `ques` — match: the two
/// cells swapped; winlinze: the piece, then the empty cell it goes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: (usize, usize),
    pub to: (usize, usize),
}

/// The cells equal to (i, j)'s through it along ±(di, dj), itself counted.
fn run(c: &[Vec<u8>], (i, j): (usize, usize), (di, dj): (isize, isize)) -> usize {
    let n = c.len() as isize;
    let v = c[i][j];
    let mut k = 1;
    for s in [1, -1] {
        let (mut a, mut b) = (i as isize + s * di, j as isize + s * dj);
        while (0..n).contains(&a) && (0..n).contains(&b) && c[a as usize][b as usize] == v {
            k += 1;
            a += s * di;
            b += s * dj;
        }
    }
    k
}

const STRAIGHT: [(isize, isize); 2] = [(0, 1), (1, 0)];
const DIAGONAL: [(isize, isize); 2] = [(1, 1), (1, -1)];

/// match (plan E4c-4): swap two orthogonally adjacent cells of different values so that a row or a column holds three
/// equal values in a row through one of them. Cells row-major, for each its right neighbour, then the one below; the
/// first swap that makes a line. None: no such swap.
pub fn swap(cells: &[Vec<u8>]) -> Option<Move> {
    let n = cells.len();
    for i in 0..n {
        for j in 0..n {
            for (a, b) in [(i, j + 1), (i + 1, j)] {
                if a >= n || b >= n || cells[i][j] == cells[a][b] {
                    continue;
                }
                let mut c = cells.to_vec();
                (c[i][j], c[a][b]) = (cells[a][b], cells[i][j]);
                if [(i, j), (a, b)].iter().any(|&p| STRAIGHT.iter().any(|&d| run(&c, p, d) >= 3)) {
                    return Some(Move { from: (i, j), to: (a, b) });
                }
            }
        }
    }
    None
}

/// winlinze (plan E4c-4): move one piece (non-zero) to an empty cell (zero) so that five equal pieces stand in a row
/// through it — a row or a column first, the two diagonals in a second pass. Empty cells row-major, for each the pieces
/// row-major; the first move that makes a line. A piece already on the line is never the one moved: its cell would
/// break it. None: no such move.
pub fn drop(cells: &[Vec<u8>]) -> Option<Move> {
    let n = cells.len();
    let all = || (0..n).flat_map(move |i| (0..n).map(move |j| (i, j)));
    for dirs in [STRAIGHT, DIAGONAL] {
        for to in all().filter(|&(i, j)| cells[i][j] == 0) {
            for from in all().filter(|&(i, j)| cells[i][j] != 0) {
                let mut c = cells.to_vec();
                (c[to.0][to.1], c[from.0][from.1]) = (cells[from.0][from.1], 0);
                if dirs.iter().any(|&d| run(&c, to, d) >= 5) {
                    return Some(Move { from, to });
                }
            }
        }
    }
    None
}

/// The board's move by its kind; None: none (handed off, never a guess).
pub fn moves(board: &Board) -> Option<Move> {
    match board.kind {
        "icon-swap" => swap(&board.cells),
        "icon-gobang" => drop(&board.cells),
        _ => None,
    }
}

/// One cell as SCRIPT reads it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Cell {
    pub i: usize,
    pub j: usize,
    pub rect: Rect,
    pub mark: Option<u32>,
}

/// The viewport's size (CSS px).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct View {
    pub width: f64,
    pub height: f64,
}

/// What SCRIPT answers; anything else (an error reply) is no read.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawn {
    pub kind: Option<String>,
    pub cells: Vec<Cell>,
    pub view: View,
}

fn center(r: &Rect) -> (f64, f64) {
    (r.x + r.width / 2.0, r.y + r.height / 2.0)
}

/// The board is drawn as /load served it (plan E4c-3): the one shown board of its kind, its cells exactly the board's
/// rows x columns, once each, every marker the board's (match: the icon's value; winlinze: empty where 0), every cell's
/// centre in the viewport.
pub fn drawn(board: &Board, d: &Drawn) -> bool {
    let kind = if board.kind == KINDS[0] { "match" } else { "winlinze" };
    let n = board.cells.len();
    let at = |c: &Cell| board.cells.get(c.i).and_then(|r| r.get(c.j)).copied();
    let once = (0..n).all(|i| (0..n).all(|j| d.cells.iter().filter(|c| (c.i, c.j) == (i, j)).count() == 1));
    d.kind.as_deref() == Some(kind)
        && d.cells.len() == n * n
        && once
        && d.cells.iter().all(|c| {
            let (x, y) = center(&c.rect);
            let mark = at(c).map(|v| if kind == "match" { u32::from(v) } else { u32::from(v != 0) });
            c.mark.is_some() && c.mark == mark && c.rect.width > 1.0 && c.rect.height > 1.0
                && (0.0..d.view.width).contains(&x) && (0.0..d.view.height).contains(&y)
        })
}

/// Where a play stands (plan E4c-5).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// Until the board is drawn as served.
    Draw,
    /// Drawn: a person's look until `at`.
    Look { at: u64 },
    /// The first click: with the browser while `clicking`, else due again (called off).
    First,
    /// The first click ended: the second after `at`.
    Gap { at: u64 },
    /// The second click, as the first.
    Second,
    /// Since `at` GeeTest's pass, or its next board, within OUTCOME_MS — and no click more on this board. `moved`: the
    /// second press went out (its /verify may still answer); false: the move was lost — the first press went out and
    /// an interruption came before the second (plan E4c-6, Codex review): `from` again would undo GeeTest's selection
    /// (winlinze deselects a piece clicked twice), `to` may no longer be the person's; or the same click was refused
    /// past UNPRESSED_MAX in a row.
    Done { at: u64, moved: bool },
}

/// What a step of the play tells its series.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// The play goes on.
    On,
    /// No move on this board, or it was never drawn as served within DRAW_MS: the task is handed off
    /// (unsupported-task).
    HandOff,
    /// The move was made (or lost) and neither a pass nor a new board came within OUTCOME_MS: no more moves.
    Spent,
    /// The model the task needs cannot be had (plan E4e1: word's): the series fails model-unavailable.
    Unavailable,
}

/// One board's play within an attempt.
#[derive(Debug)]
pub struct Play {
    captcha: u32,
    frame: String,
    play: u64,
    board: Board,
    mv: Option<Move>,
    /// The captcha's rejections when the play began: more by the next board — GeeTest refused a move on this one
    /// (plan E4c-6, Codex review: told by GeeTest's own count, whatever order the click's end came in).
    rejections: u32,
    since: u64,
    stage: Stage,
    /// The last read; probe `asked` is out while `pending` (one at a time, as the grid's).
    read: Option<Drawn>,
    asked: u32,
    asked_at: Option<u64>,
    pending: bool,
    clicking: bool,
    /// Since when a hidden tab or a person's pause stands the play, until it goes on (the next `advance` with no click
    /// under way): before the first press the board is looked at afresh then; past it the move is lost at this time.
    stood: Option<u64>,
    /// The refusals (unpressed) of the click due, in a row: kept across fresh looks of the same cell, reset by a press
    /// (review of task 2, Codex C4).
    refused: u32,
}

impl Play {
    /// The play of `board` of captcha `captcha` in its host frame `frame`, under generation `play`, from `now`; its
    /// move is the rule's.
    pub fn new(captcha: u32, frame: String, board: Board, rejections: u32, play: u64, now: u64) -> Play {
        let mv = moves(&board);
        Play {
            captcha, frame, play, board, mv, rejections, since: now, stage: Stage::Draw, read: None, asked: 0,
            asked_at: None, pending: false, clicking: false, stood: None, refused: 0,
        }
    }

    /// The board played: its serial is the detector's.
    pub fn serial(&self) -> u32 {
        self.board.serial
    }

    pub fn rejections(&self) -> u32 {
        self.rejections
    }

    /// A new attempt began with the captcha's `rejections` (Solver::again; review of task 2, Codex N1): a refusal is
    /// counted once — the next board compares GeeTest's count with this.
    pub fn rebase(&mut self, rejections: u32) {
        self.rejections = rejections;
    }

    /// The move was made or lost: no click more on this board.
    pub fn over(&self) -> bool {
        matches!(self.stage, Stage::Done { .. })
    }

    /// The first click is with the browser: its press may be out (C238) — a series that calls it off spends the board.
    pub fn pressing(&self) -> bool {
        self.stage == Stage::First && self.clicking
    }

    /// The move was made: its second press went out.
    pub fn moved(&self) -> bool {
        matches!(self.stage, Stage::Done { moved: true, .. })
    }

    /// The move was made or lost OUTCOME_MS ago or more: the next board comes too late to be played (plan E4c-6,
    /// Codex review).
    pub fn spent(&self, now: u64) -> bool {
        matches!(self.stage, Stage::Done { at, .. } if now >= at + OUTCOME_MS)
    }

    pub fn clicking(&self) -> bool {
        self.clicking
    }

    /// Past the first press, with no click under way: the move on this board is lost at `at` (plan E4c-6, Codex
    /// review) — `from` again would undo GeeTest's selection, `to` may no longer be the person's.
    fn lose_past_the_press(&mut self, at: u64) {
        if matches!(self.stage, Stage::Gap { .. } | Stage::Second) && !self.clicking {
            self.stage = Stage::Done { at, moved: false };
        }
    }

    /// Nothing pressed yet: the board is looked at afresh from `now` — a fresh probe, DRAW_MS and the look again.
    fn afresh(&mut self, now: u64) {
        if matches!(self.stage, Stage::Draw | Stage::Look { .. } | Stage::First) {
            (self.pending, self.read) = (false, None);
            (self.stage, self.since) = (Stage::Draw, now);
        }
    }

    /// A person's input reached the tab at `now` (plan E2c); `call_off`: the browser called the click under way off
    /// before its press. Past the first press — or with it going out — the move on this board is lost then, whatever
    /// the pause (review of task 2, Codex C3); before it nothing is spent: `from` is clicked again, after the pause if
    /// one stands the play. Contract: the caller must not report a called-off click's end through `clicked` or
    /// `unpressed` afterwards.
    pub fn input(&mut self, now: u64, call_off: bool) {
        if call_off {
            self.clicking = false;
        }
        if matches!(self.stage, Stage::Gap { .. } | Stage::Second) || self.stage == Stage::First && self.clicking {
            self.stand(now);
        }
    }

    /// A person's pause, or a hidden tab, stands the play from `now` (plan E4c-6). Before the first press went out,
    /// once it goes on the board is looked at afresh — a fresh probe, DRAW_MS and the look again; past it, the move on
    /// this board is lost at the time it began (Codex C2: OUTCOME_MS counts from the interruption) — at once, or at
    /// the end of the click under way; after the second, nothing changes.
    pub fn stand(&mut self, now: u64) {
        let at = *self.stood.get_or_insert(now);
        self.lose_past_the_press(at);
    }

    /// The board's box closed at `now` (its click under way called off, its end never told): past the first press —
    /// or with the first click out, maybe pressed (Codex C1) — the move on this board is lost then, or at the time an
    /// interruption already stood the play (Codex C2). The play is kept by the series in case the same board comes
    /// back (review of task 2, Codex C1).
    pub fn close(&mut self, now: u64) {
        let at = self.stood.unwrap_or(now);
        if std::mem::take(&mut self.clicking) && self.stage == Stage::First {
            self.stage = Stage::Done { at, moved: false };
        }
        self.lose_past_the_press(at);
    }

    /// The same board back in its box (Codex C1): its play goes on under generation `play` from `now` — looked at
    /// afresh if nothing was pressed, its refusals kept; else no click more on it, its outcome due as before.
    pub fn reopen(&mut self, play: u64, now: u64) {
        (self.play, self.pending, self.asked_at, self.stood) = (play, false, None, None);
        self.afresh(now);
    }

    /// The answer of this play's probe `seq` from `frame`: taken for the probe out only, once; an error reply is no
    /// read (no cell is aimed at by an old one).
    pub fn probed(&mut self, frame: &str, play: u64, seq: u32, result: &str) {
        if frame == self.frame && play == self.play && self.pending && seq == self.asked {
            self.pending = false;
            self.read = serde_json::from_str(result).ok();
        }
    }

    /// The click with the browser ended, its press made; `play`: the click's. Stood meanwhile, past the first press
    /// the move is lost. True: it was the first press — the series spends the board (C238).
    pub fn clicked(&mut self, now: u64, play: u64) -> bool {
        if play != self.play || !std::mem::take(&mut self.clicking) {
            return false;
        }
        self.refused = 0;
        let first = self.stage == Stage::First;
        self.stage = match self.stage {
            Stage::First => Stage::Gap { at: now + GAP_MS },
            Stage::Second => Stage::Done { at: now, moved: true },
            s => s,
        };
        if let Some(at) = self.stood {
            self.lose_past_the_press(at);
        }
        first
    }

    /// The click with the browser ended without its press (plan E4c-5, Codex review: the browser refused it — the cell
    /// moved from where the hand aimed, the tab hid — or had no point to aim at): nothing of it reached GeeTest. The
    /// same cell is clicked again once a fresh probe shows the board drawn — the first one: nothing is selected; the
    /// second one: the module's own selection stands, unless the play is stood (the move is lost). Refused past
    /// UNPRESSED_MAX in a row, the move on this board is lost (Stage::Done at `now`, or at the time an interruption
    /// already stood the play — Codex C2). `play`: the click's.
    pub fn unpressed(&mut self, now: u64, play: u64) {
        if play != self.play || !std::mem::take(&mut self.clicking) {
            return;
        }
        (self.pending, self.read) = (false, None);
        self.refused += 1;
        let at = self.stood.unwrap_or(now);
        if self.refused > UNPRESSED_MAX {
            self.stage = Stage::Done { at, moved: false };
        } else if self.stood.is_some() {
            self.lose_past_the_press(at);
        }
    }

    fn drawn(&self) -> bool {
        self.read.as_ref().is_some_and(|d| drawn(&self.board, d))
    }

    /// Where `aim` ("cell") `tile` (row · columns + column) is now (CSS px of the host frame): its centre in the last
    /// read while that read shows this board drawn; None otherwise — the browser calls the click off.
    pub fn aim(&self, aim: &str, tile: Option<usize>) -> Option<(f64, f64)> {
        let n = self.board.cells.len();
        let t = tile.filter(|_| aim == "cell" && self.drawn())?;
        let cell = self.read.as_ref()?.cells.iter().find(|c| (c.i, c.j) == (t / n, t % n))?;
        Some(center(&cell.rect))
    }

    fn click(&mut self, (i, j): (usize, usize), out: &mut Step) {
        let tile = i * self.board.cells.len() + j;
        if let Some((x, y)) = self.aim("cell", Some(tile)) {
            self.clicking = true;
            out.clicks.push(Click {
                captcha: self.captcha,
                frame_id: self.frame.clone(),
                x,
                y,
                aim: Some("cell"),
                tile: Some(tile),
                play: self.play,
                drag: None,
            });
        }
    }

    /// One step at `now`: the probe due, then the move's next stage.
    pub fn advance(&mut self, now: u64, out: &mut Step) -> Turn {
        let Some(mv) = self.mv else { return Turn::HandOff };
        if !self.clicking && self.stood.take().is_some() {
            self.afresh(now);
        }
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
        if self.clicking {
            return Turn::On;
        }
        let drawn = self.drawn();
        match self.stage {
            // The deadline first: a drawn read first taken past it is too late (Codex C5).
            Stage::Draw if now >= self.since + DRAW_MS => return Turn::HandOff,
            Stage::Draw if drawn => self.stage = Stage::Look { at: now + LOOK_MS },
            Stage::Look { at } if drawn && now >= at => {
                self.stage = Stage::First;
                self.click(mv.from, out);
            }
            Stage::First if drawn => self.click(mv.from, out),
            Stage::Gap { at } if drawn && now >= at => {
                self.stage = Stage::Second;
                self.click(mv.to, out);
            }
            Stage::Second if drawn => self.click(mv.to, out),
            Stage::Done { at, .. } if now >= at + OUTCOME_MS => return Turn::Spent,
            _ => {}
        }
        Turn::On
    }
}

/// The series plays a board through Played (plan E4d: a board or a slider alike).
impl Played for Play {
    fn strategy(&self) -> &'static str {
        STRATEGY
    }
    fn serial(&self) -> u32 {
        Play::serial(self)
    }
    fn rejections(&self) -> u32 {
        Play::rejections(self)
    }
    fn rebase(&mut self, rejections: u32) {
        Play::rebase(self, rejections)
    }
    fn over(&self) -> bool {
        Play::over(self)
    }
    fn moved(&self) -> bool {
        Play::moved(self)
    }
    fn pressing(&self) -> bool {
        Play::pressing(self)
    }
    fn spent(&self, now: u64) -> bool {
        Play::spent(self, now)
    }
    fn clicking(&self) -> bool {
        Play::clicking(self)
    }
    fn input(&mut self, now: u64, call_off: bool) {
        Play::input(self, now, call_off)
    }
    fn stand(&mut self, now: u64) {
        Play::stand(self, now)
    }
    fn close(&mut self, now: u64) {
        Play::close(self, now)
    }
    fn reopen(&mut self, play: u64, now: u64) {
        Play::reopen(self, play, now)
    }
    fn probed(&mut self, frame: &str, play: u64, seq: u32, result: &str) {
        Play::probed(self, frame, play, seq, result)
    }
    fn clicked(&mut self, now: u64, play: u64) -> bool {
        Play::clicked(self, now, play)
    }
    fn unpressed(&mut self, now: u64, play: u64) {
        Play::unpressed(self, now, play)
    }
    fn aim(&self, aim: &str, tile: Option<usize>) -> Option<(f64, f64)> {
        Play::aim(self, aim, tile)
    }
    fn advance(&mut self, now: u64, out: &mut Step) -> Turn {
        Play::advance(self, now, out)
    }
}
