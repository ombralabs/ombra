//! GeeTest v4's boards (plan E4c): the rule on the boards the recon recorded (qa/out/g-recon/v4en-iconcrush-1,
//! v4en-gobang-1, 2026-10-20: two boards of one lot each) and on synthetic ones; the board probe's answers on the
//! recon's DOM (the cells' classes and boxes) and the play of a board in a series — what the browser is asked for.

use ombra_captcha::board::{drawn, drop, moves, swap, Drawn, Move, DRAW_MS, GAP_MS, LOOK_MS, OUTCOME_MS, SCRIPT, UNPRESSED_MAX};
use ombra_captcha::detector::{Detector, Observation};
use ombra_captcha::event::{CaptchaInfo, State};
use ombra_captcha::geetest::Board;
use ombra_captcha::grid::POLL_MS;
use ombra_captcha::policy::Policy;
use ombra_captcha::signatures::Point;
use ombra_captcha::solver::{Click, Solver, Step, SETTLE_MS};
use serde_json::{json, Value};

fn mv(from: (usize, usize), to: (usize, usize)) -> Option<Move> {
    Some(Move { from, to })
}
fn rows<const N: usize>(r: [[u8; N]; N]) -> Vec<Vec<u8>> {
    r.iter().map(|r| r.to_vec()).collect()
}

#[test]
fn the_recorded_match_boards_get_the_swap_that_lines_up_three() {
    // Both of the recon's boards: swap (2,1) and (2,2) — ques' row 2 is the screen's column 2 (match's i runs along x)
    // —, then ques' column 1 (the first board) or column 2 (the refreshed one) holds three equal icons.
    assert_eq!(swap(&rows([[1, 3, 2], [2, 3, 0], [0, 2, 3]])), mv((2, 1), (2, 2)));
    assert_eq!(swap(&rows([[2, 2, 3], [1, 2, 3], [1, 3, 0]])), mv((2, 1), (2, 2)));
}

#[test]
fn the_recorded_winlinze_boards_get_the_drop_that_lines_up_five() {
    // The first board: column 4 is 4 _ 4 4 4 — the first piece row-major, (0,0)'s 4, goes to (1,4). The refreshed one:
    // column 1 is 1 1 1 _ 1 — three of its own 1s are on the line, (4,0)'s goes to (3,1).
    assert_eq!(drop(&rows([[4, 3, 1, 3, 4], [1, 0, 2, 0, 0], [3, 1, 1, 0, 4], [1, 2, 2, 3, 4], [0, 1, 0, 2, 4]])),
               mv((0, 0), (1, 4)));
    assert_eq!(drop(&rows([[0, 1, 0, 0, 4], [0, 1, 0, 0, 0], [0, 1, 0, 0, 0], [0, 0, 3, 0, 0], [1, 1, 0, 0, 0]])),
               mv((4, 0), (3, 1)));
}

#[test]
fn a_board_with_no_line_to_make_gets_no_move() {
    assert_eq!(swap(&rows([[0, 1, 2], [3, 0, 1], [2, 3, 0]])), None);
    assert_eq!(drop(&rows([[1, 2, 3, 4, 1], [2, 3, 4, 1, 2], [0, 0, 0, 0, 0], [3, 4, 1, 2, 3], [4, 1, 2, 3, 4]])), None);
    // Four 1s on the main diagonal, (3,3) empty, no other 1: every candidate is on the line itself.
    assert_eq!(drop(&rows([[1, 0, 0, 0, 0], [0, 1, 0, 0, 0], [0, 0, 1, 0, 0], [0, 0, 0, 0, 0], [2, 0, 0, 0, 1]])), None);
}

#[test]
fn a_diagonal_is_lined_up_in_the_second_pass() {
    assert_eq!(drop(&rows([[1, 0, 0, 0, 0], [0, 1, 0, 0, 0], [0, 0, 1, 0, 0], [0, 0, 0, 0, 0], [1, 0, 0, 0, 1]])),
               mv((4, 0), (3, 3)), "the main diagonal");
    assert_eq!(drop(&rows([[0, 0, 0, 0, 1], [0, 0, 0, 1, 0], [0, 0, 0, 0, 0], [0, 1, 0, 0, 0], [1, 0, 0, 1, 2]])),
               mv((4, 3), (2, 2)), "the other one");
}

#[test]
fn the_right_neighbour_is_tried_before_the_one_below() {
    // Both (0,0)->(0,1) and (0,0)->(1,0) line up three; row-major with the right neighbour first picks the former.
    assert_eq!(swap(&rows([[0, 1, 1], [1, 0, 2], [1, 2, 0]])), mv((0, 0), (0, 1)));
}

#[test]
fn the_first_line_found_is_the_one_made() {
    // match: row-major, the right neighbour before the one below; this swap lines up two rows at once.
    assert_eq!(swap(&rows([[1, 2, 1], [2, 1, 2], [1, 2, 1]])), mv((0, 1), (1, 1)));
    // winlinze: row 4 (1 1 1 _ 1) by (0,0)'s 1 — rows and columns first — though the diagonal's target (2,2), by
    // (4,0)'s 1, comes earlier row-major.
    assert_eq!(drop(&rows([[1, 0, 0, 0, 0], [0, 1, 0, 0, 0], [0, 0, 0, 0, 0], [0, 0, 0, 1, 0], [1, 1, 1, 0, 1]])),
               mv((0, 0), (4, 3)));
}

#[test]
fn a_piece_already_on_the_line_is_never_the_one_moved() {
    // Row 0 is 1 1 1 1 _: its own 1s would leave a hole; the 1 at (4,4) completes it.
    assert_eq!(drop(&rows([[1, 1, 1, 1, 0], [0, 0, 0, 0, 0], [0, 0, 0, 0, 0], [0, 0, 0, 0, 0], [0, 0, 0, 0, 1]])),
               mv((4, 4), (0, 4)));
}

#[test]
fn the_move_follows_the_boards_kind() {
    let board = |kind, cells| Board { kind, cells, serial: 1, pictures: Vec::new() };
    assert_eq!(moves(&board("icon-swap", rows([[1, 3, 2], [2, 3, 0], [0, 2, 3]]))), mv((2, 1), (2, 2)));
    let five = rows([[4, 3, 1, 3, 4], [1, 0, 2, 0, 0], [3, 1, 1, 0, 4], [1, 2, 2, 3, 4], [0, 1, 0, 2, 4]]);
    assert_eq!(moves(&board("icon-gobang", five.clone())), mv((0, 0), (1, 4)));
    assert_eq!(moves(&board("slider", five)), None, "no rule for another kind");
}

// Plan E4c, task 2: the board probe's answers and the play.

const MATCH_1: [[u8; 3]; 3] = [[1, 3, 2], [2, 3, 0], [0, 2, 3]];
const MATCH_2: [[u8; 3]; 3] = [[2, 2, 3], [1, 2, 3], [1, 3, 0]];
const WIN_1: [[u8; 5]; 5] = [[4, 3, 1, 3, 4], [1, 0, 2, 0, 0], [3, 1, 1, 0, 4], [1, 2, 2, 3, 4], [0, 1, 0, 2, 4]];
const WIN_2: [[u8; 5]; 5] = [[0, 1, 0, 0, 4], [0, 1, 0, 0, 0], [0, 1, 0, 0, 0], [0, 0, 3, 0, 0], [1, 1, 0, 0, 0]];
/// The widget's host frame: GeeTest draws into the page itself, its probe and its clicks are the main frame's.
const HOST: &str = "F0";

fn swap_board(cells: [[u8; 3]; 3], serial: u32) -> Board {
    Board { kind: "icon-swap", cells: rows(cells), serial, pictures: Vec::new() }
}
fn drop_board(cells: [[u8; 5]; 5], serial: u32) -> Board {
    Board { kind: "icon-gobang", cells: rows(cells), serial, pictures: Vec::new() }
}

/// The recon's box of cell (i, j) (qa/out/g-recon: the box at (822, 467), its board at (842, 527)): match's i runs
/// along x (98x84 cells, 100 and 86.5 px apart), winlinze's along y (39x41 cells, 60 and 49 px apart).
fn cell_rect(kind: &str, i: usize, j: usize) -> Value {
    let (i, j) = (i as f64, j as f64);
    if kind == "icon-swap" {
        json!({"x": 842.0 + 100.0 * i, "y": 527.0 + 86.5 * j, "width": 98.0, "height": 84.0})
    } else {
        json!({"x": 851.0 + 60.0 * j, "y": 537.0 + 49.0 * i, "width": 39.0, "height": 41.0})
    }
}

/// The board probe's answer for `b` drawn as served (the recon's geometry) in a 1440x900 viewport.
fn shown(b: &Board) -> Value {
    let swap = b.kind == "icon-swap";
    let n = b.cells.len();
    let cells: Vec<Value> = (0..n * n)
        .map(|t| {
            let (i, j) = (t / n, t % n);
            let mark = if swap { u32::from(b.cells[i][j]) } else { u32::from(b.cells[i][j] != 0) };
            json!({"i": i, "j": j, "rect": cell_rect(b.kind, i, j), "mark": mark})
        })
        .collect();
    json!({"kind": if swap { "match" } else { "winlinze" }, "cells": cells, "view": {"width": 1440.0, "height": 900.0}})
}

fn read(v: &Value) -> Drawn {
    serde_json::from_value(v.clone()).expect("a board probe's answer")
}

/// The centre of cell `tile` (row · columns + column) of `b`.
fn centre(b: &Board, tile: usize) -> (f64, f64) {
    let n = b.cells.len();
    let r = cell_rect(b.kind, tile / n, tile % n);
    let f = |k: &str| r[k].as_f64().unwrap();
    (f("x") + f("width") / 2.0, f("y") + f("height") / 2.0)
}

/// A GeeTest v4 captcha in `state` with `board` (its kind the board's, else icon-swap) and, for a button widget
/// (`button`: float, popup), the button's click point; bind has none.
fn gee(state: State, board: Option<Board>, button: bool) -> CaptchaInfo {
    CaptchaInfo {
        id: 1,
        frame_id: HOST.into(),
        vendor: "geetest".into(),
        variant: "v4".into(),
        task_type: board.as_ref().map_or("icon-swap", |b| b.kind).into(),
        state,
        bbox: None,
        click: button.then_some(Point { x: 918.0, y: 502.0 }),
        ready: true,
        rounds: 1,
        rejections: 0,
        suspected_hard_mode: false,
        challenge: None,
        challenge_document: 0,
        board,
        slide: None,
        element: None,
        task_served: false,
    }
}

fn names(step: &Step) -> Vec<String> {
    step.events.iter().map(|e| serde_json::to_value(e).unwrap()["event"].as_str().unwrap().to_string()).collect()
}
fn ev(step: &Step, i: usize) -> Value {
    serde_json::to_value(&step.events[i]).unwrap()
}
fn policy(json: &str) -> Policy {
    Policy::parse(json).unwrap()
}

/// What steps of `s` every POLL_MS from `t0` to `t1` with captcha `c` asked of the browser, whose part is done at once:
/// each board probe — in the host frame — answered with `answer`, each click ended (`clicked`) at the next step.
struct Saw {
    events: Vec<Value>,
    /// (when, the click)
    clicks: Vec<(u64, Click)>,
    cancel: usize,
}
fn run(s: &mut Solver, p: &Policy, ts: (u64, u64), c: &CaptchaInfo, answer: &Value) -> Saw {
    run_with(s, p, ts, c, answer, |s, t, k| s.clicked(t, k.captcha, k.play))
}
/// As `run`, each click's end told by `end` at the next step: `clicked` (pressed), `unpressed` or nothing.
fn run_with(s: &mut Solver, p: &Policy, (t0, t1): (u64, u64), c: &CaptchaInfo, answer: &Value,
            mut end: impl FnMut(&mut Solver, u64, &Click)) -> Saw {
    let mut saw = Saw { events: Vec::new(), clicks: Vec::new(), cancel: 0 };
    let mut ending: Option<Click> = None;
    let mut t = t0;
    while t <= t1 {
        if let Some(k) = ending.take() {
            end(s, t, &k);
        }
        let st = s.step(t, std::slice::from_ref(c), p, true, false);
        saw.events.extend(st.events.iter().map(|e| serde_json::to_value(e).unwrap()));
        saw.cancel += st.cancel.len();
        if let Some(pr) = &st.probe {
            assert_eq!((pr.frame_id.as_str(), pr.script), (HOST, SCRIPT), "the board probe, in the host frame");
            s.grid(&pr.frame_id, pr.play, pr.seq, &answer.to_string());
        }
        for k in st.clicks {
            ending = Some(k.clone());
            saw.clicks.push((t, k));
        }
        t += POLL_MS;
    }
    saw
}
fn solving(saw: &Saw) -> Vec<(Value, Value, Value)> {
    saw.events.iter().map(|e| (e["event"].clone(), e["strategy"].clone(), e["attempt"].clone())).collect()
}
/// A click as the browser gets it: its aim, its tile, its point.
type Aimed = (Option<&'static str>, Option<usize>, (f64, f64));
fn tiles(saw: &Saw) -> Vec<Aimed> {
    saw.clicks.iter().map(|(_, k)| (k.aim, k.tile, (k.x, k.y))).collect()
}

#[test]
#[ignore = "a tool: OMBRA_BOARD_JS=<file> cargo test --release --test board -- --ignored --exact the_board_probe_to_a_file"]
fn the_board_probe_to_a_file() {
    // The board probe as the browser runs it, for a check in a browser before a rebuild (plan E4c;
    // qa/tests/captcha/test_board_probe_slices.py).
    let path = std::env::var("OMBRA_BOARD_JS").expect("OMBRA_BOARD_JS: the file to write the board probe to");
    std::fs::write(path, SCRIPT).expect("written");
}

#[test]
fn a_board_is_drawn_only_as_served_every_cell_once_with_its_marker_in_view() {
    // Plan E4c-3: the DOM is the board's geometry and its check, never its source.
    let (m, w) = (swap_board(MATCH_1, 1), drop_board(WIN_1, 1));
    assert!(drawn(&m, &read(&shown(&m))) && drawn(&w, &read(&shown(&w))));
    assert!(!drawn(&m, &read(&shown(&swap_board(MATCH_2, 2)))), "another board's icons");
    assert!(!drawn(&w, &read(&shown(&drop_board(WIN_2, 2)))), "another board's empty cells");
    let off = |f: &dyn Fn(&mut Value)| {
        let mut v = shown(&m);
        f(&mut v);
        drawn(&m, &read(&v))
    };
    assert!(!off(&|v| v["cells"][4]["mark"] = json!(0)), "one icon not /load's");
    assert!(!off(&|v| v["cells"][4]["mark"] = Value::Null), "an icon without its class");
    assert!(!off(&|v| { v["cells"].as_array_mut().unwrap().pop(); }), "a cell missing");
    assert!(!off(&|v| v["cells"][8] = v["cells"][0].clone()), "a cell twice, one missing");
    assert!(!off(&|v| v["cells"][8]["i"] = json!(3)), "a cell beyond the board");
    assert!(!off(&|v| v["view"]["height"] = json!(700.0)), "a row below the fold: its centres at y 742");
    assert!(!off(&|v| v["cells"][0]["rect"]["width"] = json!(0.0)), "a cell of no size");
    assert!(!off(&|v| v["kind"] = json!("winlinze")), "the other kind");
    assert!(!off(&|v| v["kind"] = Value::Null), "none or two boards shown");
    assert!(serde_json::from_str::<Drawn>(r#"{"error": "probe: no result"}"#).is_err(), "an error reply is no read");
}

#[test]
fn a_float_board_is_played_by_two_clicks_on_its_cells_after_the_button_and_its_pass_ends_the_series() {
    // Plan E4c-5..E4c-8: the button's click (behavioral) brings the box with /load's board; the board strategy on the
    // same attempt; the probe in the host frame shows the board drawn; a person's look, the swap's first cell, GAP_MS
    // after its end the second — each at its cell's centre (aim "cell", tile row · 3 + column); GeeTest's pass.
    let p = Policy::default();
    let b = swap_board(MATCH_1, 1);
    let mut s = Solver::new();
    let ready = gee(State::Ready, Some(b.clone()), true);
    assert_eq!(names(&s.step(0, std::slice::from_ref(&ready), &p, true, false)), ["captchaSolving"]);
    let st = s.step(SETTLE_MS, std::slice::from_ref(&ready), &p, true, false);
    assert_eq!((st.clicks.len(), st.clicks[0].aim, st.clicks[0].x), (1, None, 918.0), "the button");
    s.clicked(3_000, 1, st.clicks[0].play);
    let saw = run(&mut s, &p, (4_000, 9_000), &gee(State::Challenge, Some(b.clone()), true), &shown(&b));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(1))]);
    assert_eq!(tiles(&saw), [(Some("cell"), Some(7), centre(&b, 7)), (Some("cell"), Some(8), centre(&b, 8))],
               "(2,1), then (2,2)");
    assert!(saw.clicks.iter().all(|(_, k)| k.frame_id == HOST));
    let (t1, t2) = (saw.clicks[0].0, saw.clicks[1].0);
    assert!(t1 >= 4_250 + LOOK_MS && t2 >= t1 + POLL_MS + GAP_MS, "drawn at 4 250, the look, the gap: {t1} {t2}");
    let st = s.step(9_250, &[gee(State::Solved, Some(b), true)], &p, true, false);
    assert_eq!(names(&st), ["captchaSolved"]);
    assert_eq!((ev(&st, 0)["strategy"].clone(), ev(&st, 0)["attempts"].clone()), (json!("board"), json!(1)));
}

#[test]
fn a_bind_board_starts_a_series_of_its_own_with_no_click_but_its_cells() {
    // Plan E4c-7: bind's box after the site's own action, its board served — startable, Ombra.solveCaptcha too; the
    // series starts with the board strategy, never the button's; failed, its strategies are the board alone.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let c = gee(State::Challenge, Some(b.clone()), false);
    assert_eq!(Solver::new().request(std::slice::from_ref(&c), &p, None, None), 1, "Ombra.solveCaptcha finds it");
    let mut s = Solver::new();
    let saw = run(&mut s, &p, (1_000, 6_000), &c, &shown(&b));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(1))]);
    assert_eq!(tiles(&saw), [(Some("cell"), Some(0), centre(&b, 0)), (Some("cell"), Some(9), centre(&b, 9))],
               "the piece at (0,0), then the empty (1,4)");
    let st = s.step(1_000 + 50_000, &[c], &p, true, false);
    assert_eq!((ev(&st, 0)["event"].clone(), ev(&st, 0)["reason"].clone(), ev(&st, 0)["strategies"].clone()),
               (json!("captchaFailed"), json!("budget"), json!(["board"])), "no verdict: the budget's end");
}

#[test]
fn a_refused_move_and_geetests_next_board_are_the_next_attempt() {
    // Plan E4c-6: /verify's fail after the move (rejections + 1), then GeeTest's next board of the lot (a new serial):
    // attempt 2 under the board strategy, its own move; its pass ends the series with two attempts.
    let p = Policy::default();
    let (b1, b2) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
    let mut s = Solver::new();
    let c1 = gee(State::Challenge, Some(b1.clone()), false);
    assert_eq!(run(&mut s, &p, (1_000, 4_000), &c1, &shown(&b1)).clicks.len(), 2);
    let refused = CaptchaInfo { rejections: 1, ..c1.clone() };
    let saw = run(&mut s, &p, (4_250, 5_000), &refused, &shown(&b1));
    assert!(saw.events.is_empty() && saw.clicks.is_empty(), "the refusal alone: GeeTest's next board is waited for");
    let c2 = CaptchaInfo { board: Some(b2.clone()), ..refused };
    let saw = run(&mut s, &p, (5_250, 9_000), &c2, &shown(&b2));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(2))]);
    assert_eq!(tiles(&saw), [(Some("cell"), Some(20), centre(&b2, 20)), (Some("cell"), Some(16), centre(&b2, 16))],
               "(4,0), then (3,1)");
    let st = s.step(9_250, &[CaptchaInfo { state: State::Solved, ..c2 }], &p, true, false);
    assert_eq!((ev(&st, 0)["event"].clone(), ev(&st, 0)["attempts"].clone(), ev(&st, 0)["strategy"].clone()),
               (json!("captchaSolved"), json!(2), json!("board")));
}

#[test]
fn after_max_attempts_refused_boards_no_more_moves_and_the_budget_ends_it_with_attempts() {
    // Plan E4c-6: the third refused board's next one is not played (maxAttempts 3): the series waits for a late pass to
    // its budget's end and fails attempts.
    let p = Policy::default();
    let mut s = Solver::new();
    let mut t = 1_000;
    for (k, cells) in [WIN_1, WIN_2, WIN_1].into_iter().enumerate() {
        let b = drop_board(cells, k as u32 + 1);
        let c = CaptchaInfo { rejections: k as u32, ..gee(State::Challenge, Some(b.clone()), false) };
        assert_eq!(run(&mut s, &p, (t, t + 3_000), &c, &shown(&b)).clicks.len(), 2, "board {k}");
        t += 3_250;
    }
    let next = drop_board(WIN_2, 4);
    let c = CaptchaInfo { rejections: 3, ..gee(State::Challenge, Some(next.clone()), false) };
    let saw = run(&mut s, &p, (t, t + 5_000), &c, &shown(&next));
    assert!(saw.events.is_empty() && saw.clicks.is_empty() && saw.cancel == 0, "no fourth move");
    let st = s.step(1_000 + 50_000, &[c], &p, true, false);
    assert_eq!((ev(&st, 0)["event"].clone(), ev(&st, 0)["reason"].clone(), ev(&st, 0)["attempts"].clone()),
               (json!("captchaFailed"), json!("attempts"), json!(3)));
}

#[test]
fn a_new_board_mid_move_calls_the_old_click_off_and_is_played_only_once_drawn_in_the_same_attempt() {
    // Plan E4c-6 (a refresh of the lot mid-move, no refusal) and review focus 1: the old board's click under way is
    // called off; while the DOM still shows the old board no cell is clicked and none is aimed at; the new one, once
    // drawn, is played from a fresh look in the same attempt — no new captchaSolving.
    let p = Policy::default();
    let (b1, b2) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
    let mut s = Solver::new();
    let c1 = gee(State::Challenge, Some(b1.clone()), false);
    let mut t = 1_000;
    let mut first = None;
    while first.is_none() {
        let st = s.step(t, std::slice::from_ref(&c1), &p, true, false);
        if let Some(pr) = &st.probe {
            s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&b1).to_string());
        }
        first = st.clicks.first().cloned();
        t += POLL_MS;
    }
    assert_eq!(first.as_ref().map(|k| k.tile), Some(Some(0)));
    assert_eq!(s.aim(1, "cell", Some(0)), Some(centre(&b1, 0)), "the first cell, with the hand");
    let c2 = gee(State::Challenge, Some(b2.clone()), false);
    let saw = run(&mut s, &p, (t, t + 2_000), &c2, &shown(&b1));
    assert_eq!((saw.cancel, saw.events.len(), saw.clicks.len()), (1, 0, 0), "called off; the old DOM: no click");
    assert_eq!(s.aim(1, "cell", Some(0)), None, "the old board's cell is no cell of the new one");
    let saw = run(&mut s, &p, (t + 2_250, t + 6_000), &c2, &shown(&b2));
    assert!(saw.events.is_empty(), "the same attempt");
    assert_eq!(tiles(&saw), [(Some("cell"), Some(20), centre(&b2, 20)), (Some("cell"), Some(16), centre(&b2, 16))]);
}

#[test]
fn a_board_never_drawn_as_served_is_handed_off_at_draw_ms_with_no_click() {
    // Plan E4c-3, review focus 2: an icon not /load's, a cell missing or twice, a row below the fold, none or two
    // boards, the probe's error reply — never a click; DRAW_MS after the board's arrival the task is handed off.
    let p = Policy::default();
    let b = swap_board(MATCH_1, 1);
    let off = |f: &dyn Fn(&mut Value)| {
        let mut v = shown(&b);
        f(&mut v);
        v
    };
    for (why, dom) in [
        ("an icon not /load's", off(&|v| v["cells"][4]["mark"] = json!(0))),
        ("a cell missing", off(&|v| { v["cells"].as_array_mut().unwrap().pop(); })),
        ("a cell twice", off(&|v| v["cells"][8] = v["cells"][0].clone())),
        ("a row below the fold", off(&|v| v["view"]["height"] = json!(700.0))),
        ("none or two boards", off(&|v| v["kind"] = Value::Null)),
        ("an error reply", json!({"error": "probe: the frame's document is gone"})),
    ] {
        let c = gee(State::Challenge, Some(b.clone()), false);
        let mut s = Solver::new();
        let saw = run(&mut s, &p, (1_000, 1_000 + DRAW_MS - POLL_MS), &c, &dom);
        assert!(saw.clicks.is_empty() && saw.events.len() == 1, "{why}");
        let saw = run(&mut s, &p, (1_000 + DRAW_MS, 1_000 + DRAW_MS), &c, &dom);
        assert_eq!((saw.events[0]["event"].clone(), saw.events[0]["reason"].clone(), saw.events[0]["captcha"]["taskType"].clone()),
                   (json!("captchaFailed"), json!("unsupported-task"), json!("icon-swap")), "{why}");
        assert!(saw.clicks.is_empty(), "{why}");
    }
}

#[test]
fn a_board_with_no_move_is_handed_off_at_once_with_no_probe_and_no_click() {
    // Plan E4c-4, review focus 3: never a guess.
    let p = Policy::default();
    let c = gee(State::Challenge, Some(swap_board([[0, 1, 2], [3, 0, 1], [2, 3, 0]], 1)), false);
    let st = Solver::new().step(1_000, &[c], &p, true, false);
    assert_eq!(names(&st), ["captchaSolving", "captchaFailed"]);
    assert_eq!((ev(&st, 1)["reason"].clone(), st.probe.is_none(), st.clicks.is_empty()),
               (json!("unsupported-task"), true, true));
}

#[test]
fn no_pass_and_no_new_board_within_outcome_ms_of_the_move_is_no_more_moves() {
    // Plan E4c-6: the series waits for a late pass to its budget's end; a board that comes after is not played.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let c = gee(State::Challenge, Some(b.clone()), false);
    let mut s = Solver::new();
    assert_eq!(run(&mut s, &p, (1_000, 4_000), &c, &shown(&b)).clicks.len(), 2, "moved at 3 750");
    run(&mut s, &p, (4_250, 3_750 + OUTCOME_MS), &c, &shown(&b));
    let later = CaptchaInfo { rejections: 1, ..gee(State::Challenge, Some(drop_board(WIN_2, 2)), false) };
    let saw = run(&mut s, &p, (3_750 + OUTCOME_MS + POLL_MS, 20_000), &later, &shown(&drop_board(WIN_2, 2)));
    assert!(saw.events.is_empty() && saw.clicks.is_empty());
    let st = s.step(1_000 + 50_000, &[later], &p, true, false);
    assert_eq!((ev(&st, 0)["reason"].clone(), ev(&st, 0)["attempts"].clone()), (json!("budget"), json!(1)));
}

#[test]
fn the_box_closed_mid_move_calls_the_click_off_and_the_next_attempt_clicks_the_button_again() {
    // Plan E4c-6, review focus 4 (as a grid's challenge closed): a click under way would land on the page.
    let p = Policy::default();
    let b = swap_board(MATCH_1, 1);
    let ready = gee(State::Ready, Some(b.clone()), true);
    let mut s = Solver::new();
    s.step(0, std::slice::from_ref(&ready), &p, true, false);
    let st = s.step(SETTLE_MS, std::slice::from_ref(&ready), &p, true, false);
    s.clicked(3_000, 1, st.clicks[0].play);
    let shown_ = gee(State::Challenge, Some(b.clone()), true);
    let mut t = 4_000;
    loop {
        let st = s.step(t, std::slice::from_ref(&shown_), &p, true, false);
        if let Some(pr) = &st.probe {
            s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&b).to_string());
        }
        t += POLL_MS;
        if !st.clicks.is_empty() {
            break;
        }
    }
    let st = s.step(t, std::slice::from_ref(&ready), &p, true, false);
    assert_eq!((st.cancel, st.clicks.len()), (vec![1], 0), "closed: the cell's click called off");
    let saw = run(&mut s, &p, (t + POLL_MS, t + 2_000 + SETTLE_MS + 500), &ready, &shown(&b));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("behavioral"), json!(2))]);
    assert_eq!(tiles(&saw), [(None, None, (918.0, 502.0))], "the button again");
}

#[test]
fn a_persons_input_mid_move_calls_the_click_off_unspent_and_the_board_is_looked_at_afresh() {
    // Plan E4c-6 (as the grid's, plan E2c), review focus 5: the browser calls the first cell's click off before its
    // press; the pause (manualResumeMs 3 000) stands the play — no probe, no click —; after it a fresh probe, the look
    // again and the same first cell, in the same attempt.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let c = gee(State::Challenge, Some(b.clone()), false);
    let mut s = Solver::new();
    let saw = run(&mut s, &p, (1_000, 2_750), &c, &shown(&b));
    assert_eq!(saw.clicks.iter().map(|(t, k)| (*t, k.tile)).collect::<Vec<_>>(), [(2_750, Some(0))]);
    s.input(2_900, true);
    let mut quiet = true;
    for t in (3_000..6_000).step_by(POLL_MS as usize) {
        let st = s.step(t, std::slice::from_ref(&c), &p, true, false);
        quiet &= st.probe.is_none() && st.clicks.is_empty() && st.paused;
    }
    assert!(quiet, "the person's pause: the play stands");
    let saw = run(&mut s, &p, (6_000, 9_000), &c, &shown(&b));
    assert!(saw.events.is_empty(), "no attempt spent");
    let (t1, k1) = &saw.clicks[0];
    assert!(*t1 >= 6_250 + LOOK_MS && k1.tile == Some(0), "a fresh look, the same piece: {t1}");
    assert_eq!(tiles(&saw)[1].1, Some(9));
}

#[test]
fn a_hidden_tab_mid_move_stands_the_play_and_it_looks_afresh_once_shown() {
    // Plan E4c-6: nobody clicks in a tab out of sight; shown again, the board is looked at afresh.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let c = gee(State::Challenge, Some(b.clone()), false);
    let mut s = Solver::new();
    assert!(run(&mut s, &p, (1_000, 2_000), &c, &shown(&b)).clicks.is_empty(), "drawn, the look under way");
    s.set_hidden(true);
    let saw = run(&mut s, &p, (2_250, 4_000), &c, &shown(&b));
    assert!(saw.clicks.is_empty() && saw.events.is_empty(), "hidden: no click");
    s.set_hidden(false);
    let saw = run(&mut s, &p, (4_250, 8_000), &c, &shown(&b));
    assert!(saw.clicks[0].0 >= 4_500 + LOOK_MS && saw.clicks[0].1.tile == Some(0), "the look again");
}

#[test]
fn types_without_the_board_kinds_hand_a_float_board_off_and_never_start_a_bind_one() {
    // Plan E4c-8: a client with its own pipeline gets stage 4b's behaviour.
    let p = policy(r#"{"types": ["checkbox", "slider"]}"#);
    let bind = gee(State::Challenge, Some(swap_board(MATCH_1, 1)), false);
    assert_eq!(Solver::new().step(1_000, std::slice::from_ref(&bind), &p, true, false), Step::default());
    assert_eq!(Solver::new().request(std::slice::from_ref(&bind), &p, None, None), 0);
    // The demo's float: ai's /load first (checkbox, no board), the board's /load after the click.
    let ai = CaptchaInfo { task_type: "checkbox".into(), ..gee(State::Ready, None, true) };
    let mut s = Solver::new();
    s.step(0, std::slice::from_ref(&ai), &p, true, false);
    let st = s.step(SETTLE_MS, std::slice::from_ref(&ai), &p, true, false);
    s.clicked(3_000, 1, st.clicks[0].play);
    let st = s.step(4_000, &[gee(State::Challenge, Some(swap_board(MATCH_1, 1)), true)], &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["reason"].clone(), st.probe.is_none()),
               (vec!["captchaFailed".to_string()], json!("unsupported-task"), true));
}

#[test]
fn a_board_kind_with_no_board_served_is_handed_off_as_in_4b() {
    // Review focus 3 (C165: two widgets of the version — no board; a malformed ques — none): the box's kind from the
    // markup, no board: unsupported-task at once, no probe.
    let p = Policy::default();
    let ready = gee(State::Ready, None, true);
    let mut s = Solver::new();
    s.step(0, std::slice::from_ref(&ready), &p, true, false);
    let st = s.step(SETTLE_MS, std::slice::from_ref(&ready), &p, true, false);
    s.clicked(3_000, 1, st.clicks[0].play);
    let st = s.step(4_000, &[gee(State::Challenge, None, true)], &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["reason"].clone(), ev(&st, 0)["captcha"]["taskType"].clone(), st.probe.is_none()),
               (vec!["captchaFailed".to_string()], json!("unsupported-task"), json!("icon-swap"), true));
}

#[test]
fn a_cells_aim_is_its_centre_in_the_last_read_while_the_board_is_drawn_and_nothing_else() {
    let p = Policy::default();
    let b = swap_board(MATCH_1, 1);
    let c = gee(State::Challenge, Some(b.clone()), false);
    let mut s = Solver::new();
    run(&mut s, &p, (1_000, 1_250), &c, &shown(&b));
    assert_eq!(s.aim(1, "cell", Some(7)), Some(centre(&b, 7)));
    for (captcha, aim, tile) in [(1, "tile", Some(7)), (1, "cell", Some(9)), (1, "cell", None), (2, "cell", Some(7))] {
        assert_eq!(s.aim(captcha, aim, tile), None, "{captcha} {aim} {tile:?}");
    }
    let mut stale = shown(&b);
    stale["cells"][7]["mark"] = json!(0);
    run(&mut s, &p, (1_500, 1_750), &c, &stale);
    assert_eq!(s.aim(1, "cell", Some(7)), None, "a read not of the board: no aim");
}


// Codex review of the plan (2026-10-21): a press the browser did not make, an interruption after the first press, GeeTest's
// count of refusals, a late board, a new board's /load before any probe shows it.

/// The cells clicked, in order.
fn cells(saw: &Saw) -> Vec<Option<usize>> {
    saw.clicks.iter().map(|(_, k)| k.tile).collect()
}

#[test]
fn a_first_click_the_browser_did_not_press_is_made_again_before_the_second() {
    // Plan E4c-5: the browser refused the first cell's press (the cell moved from where the hand aimed, the tab hid, no
    // point to aim at): nothing reached GeeTest — `from` again once a fresh probe shows the board drawn, then `to`.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let c = gee(State::Challenge, Some(b.clone()), false);
    let mut s = Solver::new();
    let mut refused = true;
    let saw = run_with(&mut s, &p, (1_000, 8_000), &c, &shown(&b), |s, t, k| {
        if std::mem::take(&mut refused) {
            s.unpressed(t, k.captcha, k.play)
        } else {
            s.clicked(t, k.captcha, k.play)
        }
    });
    assert_eq!(cells(&saw), [Some(0), Some(0), Some(9)]);
    let (t1, t2) = (saw.clicks[0].0, saw.clicks[1].0);
    assert!(t2 > t1 + POLL_MS, "a fresh read first: {t1} {t2}");
    assert_eq!(saw.events.len(), 1, "the same attempt");
}

#[test]
fn a_second_click_the_browser_did_not_press_is_made_again_and_the_first_never_twice() {
    // Plan E4c-5: the first press went out (GeeTest selected the piece); the second one did not — `to` again, never
    // `from` (a piece clicked twice is deselected).
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let c = gee(State::Challenge, Some(b.clone()), false);
    let mut s = Solver::new();
    let mut n = 0;
    let saw = run_with(&mut s, &p, (1_000, 8_000), &c, &shown(&b), |s, t, k| {
        n += 1;
        if n == 2 {
            s.unpressed(t, k.captcha, k.play)
        } else {
            s.clicked(t, k.captcha, k.play)
        }
    });
    assert_eq!(cells(&saw), [Some(0), Some(9), Some(9)]);
}

#[test]
fn a_cell_the_browser_keeps_refusing_to_press_loses_the_move_on_that_board_past_unpressed_max() {
    // Controller's ruling (plan E4c, task 2): the same click refused UNPRESSED_MAX times in a row and once more — the
    // move on this board is lost, as after a person's input past the first press: no click more on it, a pass still
    // ends the series by the board.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let c = gee(State::Challenge, Some(b.clone()), false);
    let mut s = Solver::new();
    let saw = run_with(&mut s, &p, (1_000, 9_000), &c, &shown(&b), |s, t, k| s.unpressed(t, k.captcha, k.play));
    assert_eq!(cells(&saw), vec![Some(0); UNPRESSED_MAX as usize + 1], "the piece, then no click more");
    assert_eq!(saw.events.len(), 1, "the same attempt");
    let st = s.step(9_250, &[CaptchaInfo { state: State::Solved, ..c }], &p, true, false);
    assert_eq!((ev(&st, 0)["event"].clone(), ev(&st, 0)["strategy"].clone()), (json!("captchaSolved"), json!("board")));
}

/// A bind winlinze board played to its second click: the first one pressed, the second with the browser. The solver,
/// the second click and its moment.
fn to_the_second_click(p: &Policy, c: &CaptchaInfo, b: &Board) -> (Solver, Click, u64) {
    let mut s = Solver::new();
    let saw = run_with(&mut s, p, (1_000, 3_500), c, &shown(b), |s, t, k| {
        if k.tile == Some(0) {
            s.clicked(t, k.captcha, k.play)
        }
    });
    assert_eq!(saw.clicks.iter().map(|(t, k)| (*t, k.tile)).collect::<Vec<_>>(), [(2_750, Some(0)), (3_500, Some(9))]);
    let second = saw.clicks[1].1.clone();
    (s, second, 3_500)
}

#[test]
fn a_persons_input_after_the_first_press_loses_the_move_on_that_board_and_nothing_more_is_clicked_on_it() {
    // Plan E4c-6: the first press went out, then a person's input called the second click off: never `from` again (it
    // would undo GeeTest's selection), never `to` (the selection may be the person's now). The play waits as after a
    // move: a pass still ends the series by the board, a new board is played.
    let p = Policy::default();
    let (b, b2) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
    let c = gee(State::Challenge, Some(b.clone()), false);
    let (mut s, _, t) = to_the_second_click(&p, &c, &b);
    s.input(t + 100, true);
    let saw = run(&mut s, &p, (t + 250, t + 8_000), &c, &shown(&b));
    assert!(saw.clicks.is_empty() && saw.events.is_empty(), "no click more on this board");
    let st = s.step(t + 8_250, &[CaptchaInfo { state: State::Solved, ..c.clone() }], &p, true, false);
    assert_eq!((ev(&st, 0)["event"].clone(), ev(&st, 0)["strategy"].clone()), (json!("captchaSolved"), json!("board")));
    let (mut s, _, t) = to_the_second_click(&p, &c, &b);
    s.input(t + 100, true);
    run(&mut s, &p, (t + 250, t + 4_000), &c, &shown(&b));
    let saw = run(&mut s, &p, (t + 4_250, t + 9_000), &gee(State::Challenge, Some(b2.clone()), false), &shown(&b2));
    assert_eq!(tiles(&saw), [(Some("cell"), Some(20), centre(&b2, 20)), (Some("cell"), Some(16), centre(&b2, 16))],
               "a new board is played");
}

#[test]
fn a_hidden_tab_after_the_first_press_loses_the_move_on_that_board() {
    // Plan E4c-6: the tab hid between the two presses; shown again, nothing more is clicked on this board.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let c = gee(State::Challenge, Some(b.clone()), false);
    let mut s = Solver::new();
    assert_eq!(cells(&run(&mut s, &p, (1_000, 3_000), &c, &shown(&b))), [Some(0)], "the first press, ended at 3 000");
    s.set_hidden(true);
    assert!(run(&mut s, &p, (3_250, 5_000), &c, &shown(&b)).clicks.is_empty());
    s.set_hidden(false);
    let saw = run(&mut s, &p, (5_250, 12_000), &c, &shown(&b));
    assert!(saw.clicks.is_empty() && saw.events.is_empty(), "shown again: no click more on this board");
}

#[test]
fn a_refusal_and_the_next_board_before_the_second_clicks_end_are_the_next_attempt() {
    // Plan E4c-6: GeeTest's own count tells a refused move — /verify's fail and the next board may reach the solver
    // before the browser ends the second click; that late end of the old play is dropped.
    let p = Policy::default();
    let (b, b2) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
    let c = gee(State::Challenge, Some(b.clone()), false);
    let (mut s, second, t) = to_the_second_click(&p, &c, &b);
    let c2 = CaptchaInfo { rejections: 1, board: Some(b2.clone()), ..c.clone() };
    let saw = run(&mut s, &p, (t + 250, t + 250), &c2, &shown(&b2));
    assert_eq!((solving(&saw), saw.cancel), (vec![(json!("captchaSolving"), json!("board"), json!(2))], 1));
    s.clicked(t + 300, 1, second.play);
    let saw = run(&mut s, &p, (t + 500, t + 5_000), &c2, &shown(&b2));
    assert_eq!(tiles(&saw), [(Some("cell"), Some(20), centre(&b2, 20)), (Some("cell"), Some(16), centre(&b2, 16))]);
}

#[test]
fn a_board_first_seen_past_outcome_ms_of_the_move_is_not_played() {
    // Plan E4c-6: no step fell between the move's OUTCOME_MS and the next board — it still comes too late: no more
    // moves (Last), the budget's end fails the series.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let c = gee(State::Challenge, Some(b.clone()), false);
    let mut s = Solver::new();
    assert_eq!(run(&mut s, &p, (1_000, 4_000), &c, &shown(&b)).clicks.len(), 2, "moved at 3 750");
    let late = CaptchaInfo { rejections: 1, ..gee(State::Challenge, Some(drop_board(WIN_2, 2)), false) };
    let saw = run(&mut s, &p, (3_750 + OUTCOME_MS, 20_000), &late, &shown(&drop_board(WIN_2, 2)));
    assert!(saw.events.is_empty() && saw.clicks.is_empty(), "too late: not played");
    let st = s.step(1_000 + 50_000, &[late], &p, true, false);
    assert_eq!((ev(&st, 0)["event"].clone(), ev(&st, 0)["reason"].clone()), (json!("captchaFailed"), json!("budget")));
}

fn obs(d: &mut Detector, t: u64, v: Value) {
    d.observe(t, serde_json::from_value::<Observation>(v).expect("an observation"));
}
/// A v4 /load of winlinze with `ques` (the URL's query is not read).
fn winlinze_load(ques: [[u8; 5]; 5]) -> String {
    format!(r#"geetest_1({{"status": "success", "data": {{"lot_number": "7750e2ac", "captcha_type": "winlinze", "imgs": [], "ques": {}}}}})"#,
            json!(ques))
}
const LOAD: &str = "https://gcaptcha4.geetest.com/load?callback=geetest_1";

#[test]
fn a_new_boards_load_calls_the_old_boards_cells_off_at_once() {
    // Plan E4c-5: the browser checks a cell's click against the detector's board now (Detector::board_serial) — the
    // lot's next board's /load, before any observation or probe shows it, leaves no cell of the old board to aim at.
    let p = Policy::default();
    let mut d = Detector::builtin();
    obs(&mut d, 0, json!({"kind": "navigation", "frame": HOST, "url": "https://site.test/", "status": 200}));
    obs(&mut d, 0, json!({"kind": "frame", "frame": HOST, "url": "https://site.test/", "main": true}));
    d.response(HOST, LOAD, &winlinze_load(WIN_1));
    let vendor = d.pack().vendors.iter().position(|v| v.id == "geetest").unwrap();
    let root = json!({"vendor": vendor, "index": 1, "id": 7, "visible": true, "challenge": true, "solved": false,
                      "rect": {"x": 822.0, "y": 467.0, "width": 340.0, "height": 385.0}, "task": null, "alone": true});
    obs(&mut d, 10, json!({"kind": "probe", "frame": HOST, "role": "host", "result": {"containers": [root]}}));
    let c = d.captchas()[0].clone();
    let b = c.board.clone().expect("bind's board");
    let mut s = Solver::new();
    run(&mut s, &p, (1_000, 1_250), &c, &shown(&b));
    assert_eq!(s.aim_at(c.id, "cell", Some(0), d.board_serial(c.id)), Some(centre(&b, 0)), "the board played, drawn");
    d.response(HOST, LOAD, &winlinze_load(WIN_2));
    for t in 0..25 {
        assert_eq!(s.aim_at(c.id, "cell", Some(t), d.board_serial(c.id)), None, "tile {t}");
    }
    assert!(s.aim(c.id, "cell", Some(0)).is_some(), "the play's own read still shows the old board drawn");
}

/// Bodies of a /load the detector reads no task of (Codex plan review E4e2 1): not JSON, no `data`, no kind named.
const NO_TASK: [&str; 3] = ["geetest_1(not json", r#"geetest_1({"status": "error", "code": "-50100"})"#,
                                r#"geetest_1({"status": "success", "data": {"lot_number": "stand-in-lot"}})"#];

#[test]
fn a_load_not_copied_or_read_calls_the_boards_cells_off_at_once_until_a_readable_one() {
    // Codex plan review E4e2 1: a /load the browser could not copy (response_missed), or one the detector reads no task
    // of, may bring a task the page draws — no cell of the board played has an aim from then on, before any probe
    // shows the page; a readable /load sets up the next board.
    for body in [None].into_iter().chain(NO_TASK.map(Some)) {
        let p = Policy::default();
        let mut d = Detector::builtin();
        obs(&mut d, 0, json!({"kind": "navigation", "frame": HOST, "url": "https://site.test/", "status": 200}));
        obs(&mut d, 0, json!({"kind": "frame", "frame": HOST, "url": "https://site.test/", "main": true}));
        d.response(HOST, LOAD, &winlinze_load(WIN_1));
        let vendor = d.pack().vendors.iter().position(|v| v.id == "geetest").unwrap();
        let root = json!({"vendor": vendor, "index": 1, "id": 7, "visible": true, "challenge": true, "solved": false,
                          "rect": {"x": 822.0, "y": 467.0, "width": 340.0, "height": 385.0}, "task": null, "alone": true});
        obs(&mut d, 10, json!({"kind": "probe", "frame": HOST, "role": "host", "result": {"containers": [root]}}));
        let c = d.captchas()[0].clone();
        let b = c.board.clone().expect("bind's board");
        let mut s = Solver::new();
        run(&mut s, &p, (1_000, 1_250), &c, &shown(&b));
        assert_eq!(s.aim_at(c.id, "cell", Some(0), d.board_serial(c.id)), Some(centre(&b, 0)), "the board played, drawn");
        match body {
            None => assert_ne!(d.response_missed(HOST, LOAD), "", "a GeeTest /load"),
            Some(body) => {
                d.response(HOST, LOAD, body);
            }
        }
        assert_eq!(s.aim_at(c.id, "cell", Some(0), d.board_serial(c.id)), None, "at once: {body:?}");
        d.response(HOST, LOAD, &winlinze_load(WIN_2));
        assert_eq!(d.board_serial(c.id), Some(b.serial + 1), "a readable /load: the next board");
    }
}


// Review of task 2 (round 1): a board that comes while the play stands, a box closed with no button, the same board
// back after its box shut, an interruption's time, a person's input with no pause, refusals across fresh looks, a late
// first read.

/// A Challenge the board probe will show `b` in: a bind box (no button).
fn bind(b: &Board) -> CaptchaInfo {
    gee(State::Challenge, Some(b.clone()), false)
}

#[test]
fn a_board_that_comes_while_the_tab_is_hidden_is_probed_and_played_once_shown() {
    // Review R1: the board's DRAW_MS and the person's look start when the play goes on, not while the tab is out of
    // sight — never a hand-off with no probe.
    let p = Policy::default();
    let b = swap_board(MATCH_1, 1);
    let ready = gee(State::Ready, Some(b.clone()), true);
    let mut s = Solver::new();
    s.step(0, std::slice::from_ref(&ready), &p, true, false);
    let st = s.step(SETTLE_MS, std::slice::from_ref(&ready), &p, true, false);
    s.clicked(3_000, 1, st.clicks[0].play);
    s.set_hidden(true);
    let c = gee(State::Challenge, Some(b.clone()), true);
    let saw = run(&mut s, &p, (3_250, 15_000), &c, &shown(&b));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(1))]);
    assert!(saw.clicks.is_empty(), "nothing clicked out of sight");
    s.set_hidden(false);
    let saw = run(&mut s, &p, (15_250, 20_000), &c, &shown(&b));
    assert!(saw.events.is_empty(), "no hand-off: {:?}", solving(&saw));
    assert_eq!(cells(&saw), [Some(7), Some(8)]);
    assert!(saw.clicks[0].0 >= 15_500 + LOOK_MS, "probed and looked at once shown: {}", saw.clicks[0].0);
}

#[test]
fn a_bind_box_closed_without_a_pass_announces_no_button_attempt_and_its_next_board_is_the_next_attempt() {
    // Review R2: bind has no button — no behavioral attempt and no click after its box closed; the series waits, the
    // next board in challenge is the next attempt under the board strategy.
    for shut in [State::Ready, State::Invisible] {
        let p = Policy::default();
        let (b, b2) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
        let mut s = Solver::new();
        assert_eq!(run(&mut s, &p, (1_000, 4_000), &bind(&b), &shown(&b)).clicks.len(), 2, "moved at 3 750");
        let closed = CaptchaInfo { state: shut, ..bind(&b) };
        let saw = run(&mut s, &p, (4_250, 12_000), &closed, &shown(&b));
        assert!(saw.events.is_empty() && saw.clicks.is_empty(), "{shut:?}: nothing to click, no attempt announced: {:?}",
                solving(&saw));
        let saw = run(&mut s, &p, (12_250, 17_000), &bind(&b2), &shown(&b2));
        assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(2))], "{shut:?}");
        assert_eq!(cells(&saw), [Some(20), Some(16)], "{shut:?}");
        let st = s.step(1_000 + 50_000, &[bind(&b2)], &p, true, false);
        assert_eq!((ev(&st, 0)["reason"].clone(), ev(&st, 0)["strategies"].clone()), (json!("budget"), json!(["board"])),
                   "{shut:?}");
    }
}

#[test]
fn the_same_board_back_after_its_box_shut_past_the_first_press_is_never_clicked_again() {
    // Codex C1 (reviewer minor 4): a step out of challenge after the first press — the same board back is no fresh
    // play: `from` again would undo GeeTest's selection. A pass still ends the series by the board.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let mut s = Solver::new();
    assert_eq!(cells(&run(&mut s, &p, (1_000, 3_000), &bind(&b), &shown(&b))), [Some(0)], "the first press, ended at 3 000");
    assert!(run(&mut s, &p, (3_250, 3_250), &CaptchaInfo { state: State::Ready, ..bind(&b) }, &shown(&b)).clicks.is_empty());
    let saw = run(&mut s, &p, (3_500, 12_000), &bind(&b), &shown(&b));
    assert!(saw.clicks.is_empty() && saw.events.is_empty(), "the same board: no click more on it: {:?}", cells(&saw));
    let st = s.step(12_250, &[CaptchaInfo { state: State::Solved, ..bind(&b) }], &p, true, false);
    assert_eq!((ev(&st, 0)["event"].clone(), ev(&st, 0)["strategy"].clone()), (json!("captchaSolved"), json!("board")));
}

#[test]
fn the_same_board_back_after_its_box_shut_past_the_unpressed_max_loss_is_never_clicked() {
    // Codex C1: the move lost on this board stays lost across its box's close.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let mut s = Solver::new();
    let refuse = |s: &mut Solver, t: u64, k: &Click| s.unpressed(t, k.captcha, k.play);
    let saw = run_with(&mut s, &p, (1_000, 6_000), &bind(&b), &shown(&b), refuse);
    assert_eq!(cells(&saw), vec![Some(0); UNPRESSED_MAX as usize + 1]);
    run(&mut s, &p, (6_250, 6_250), &CaptchaInfo { state: State::Ready, ..bind(&b) }, &shown(&b));
    let saw = run_with(&mut s, &p, (6_500, 14_000), &bind(&b), &shown(&b), refuse);
    assert!(saw.clicks.is_empty() && saw.events.is_empty(), "the same board: no click on it: {:?}", cells(&saw));
}

#[test]
fn a_refusals_next_board_back_within_the_close_delay_is_the_next_attempt_once() {
    // Codex C1: GeeTest's fail, its box shut a moment, its next board — the attempt is counted by GeeTest's count across
    // the close, exactly once.
    let p = Policy::default();
    let (b1, b2) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
    let mut s = Solver::new();
    assert_eq!(run(&mut s, &p, (1_000, 4_000), &bind(&b1), &shown(&b1)).clicks.len(), 2, "moved at 3 750");
    let shut = CaptchaInfo { rejections: 1, state: State::Ready, ..bind(&b1) };
    assert!(run(&mut s, &p, (4_250, 4_500), &shut, &shown(&b1)).events.is_empty());
    let c2 = CaptchaInfo { rejections: 1, ..bind(&b2) };
    let saw = run(&mut s, &p, (4_750, 12_000), &c2, &shown(&b2));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(2))], "the next attempt, once");
    assert_eq!(cells(&saw), [Some(20), Some(16)]);
    let st = s.step(12_250, &[CaptchaInfo { state: State::Solved, ..c2 }], &p, true, false);
    assert_eq!(ev(&st, 0)["attempts"], json!(2));
}

#[test]
fn a_pause_past_outcome_ms_after_the_first_press_leaves_a_later_board_unplayed() {
    // Codex C2: the move is lost at the person's input itself; OUTCOME_MS counts from it — a board that comes later than
    // that within a long pause is not played (Last), whatever comes once the pause is over.
    let p = policy(r#"{"manualResumeMs": 15000}"#);
    let (b, b2) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
    let mut s = Solver::new();
    assert_eq!(cells(&run(&mut s, &p, (1_000, 3_000), &bind(&b), &shown(&b))), [Some(0)], "the first press, ended at 3 000");
    s.input(3_100, false);
    assert!(run(&mut s, &p, (3_250, 14_000), &bind(&b), &shown(&b)).clicks.is_empty());
    let saw = run(&mut s, &p, (14_250, 30_000), &bind(&b2), &shown(&b2));
    assert!(saw.events.is_empty() && saw.clicks.is_empty(), "past OUTCOME_MS of the lost move: not played: {:?}", cells(&saw));
}

#[test]
fn a_refusals_next_board_within_the_pause_is_the_next_attempt_played_once_the_pause_is_over() {
    // Codex C2: within OUTCOME_MS of the move lost at the input, GeeTest's next board after a refusal is the next
    // attempt; nobody clicks in the person's pause — a fresh look after it.
    let p = Policy::default();
    let (b, b2) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
    let mut s = Solver::new();
    assert_eq!(cells(&run(&mut s, &p, (1_000, 3_000), &bind(&b), &shown(&b))), [Some(0)], "the first press, ended at 3 000");
    s.input(3_100, false);
    let c2 = CaptchaInfo { rejections: 1, ..bind(&b2) };
    let saw = run(&mut s, &p, (3_250, 6_000), &c2, &shown(&b2));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(2))]);
    assert!(saw.clicks.is_empty(), "the person's pause (to 6 100)");
    let saw = run(&mut s, &p, (6_250, 12_000), &c2, &shown(&b2));
    assert_eq!(cells(&saw), [Some(20), Some(16)]);
    assert!(saw.clicks[0].0 >= 6_500 + LOOK_MS, "a fresh look after the pause: {}", saw.clicks[0].0);
}

#[test]
fn with_no_pause_a_persons_input_between_the_presses_still_loses_the_move_on_that_board() {
    // Codex C3: manualResumeMs 0 — past the first press the person's input loses the move all the same; before it,
    // nothing changes (the first click as ever).
    let p = policy(r#"{"manualResumeMs": 0}"#);
    let b = drop_board(WIN_1, 1);
    let mut s = Solver::new();
    run(&mut s, &p, (1_000, 2_000), &bind(&b), &shown(&b));
    s.input(2_100, false);
    let saw = run(&mut s, &p, (2_250, 3_000), &bind(&b), &shown(&b));
    assert_eq!(saw.clicks.iter().map(|(t, k)| (*t, k.tile)).collect::<Vec<_>>(), [(2_750, Some(0))], "before the press: as ever");
    s.input(3_100, false);
    let saw = run(&mut s, &p, (3_250, 9_000), &bind(&b), &shown(&b));
    assert!(saw.clicks.is_empty() && saw.events.is_empty(), "no second click on that board: {:?}", cells(&saw));
}

#[test]
fn refusals_of_one_click_across_hide_and_show_count_to_unpressed_max() {
    // Codex C4: a fresh look of the same cell on the same board keeps its refusals — interruptions never defeat the cap.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let mut s = Solver::new();
    let saw = run_with(&mut s, &p, (1_000, 20_000), &bind(&b), &shown(&b), |s, t, k| {
        s.unpressed(t, k.captcha, k.play);
        s.set_hidden(true);
        s.set_hidden(false);
    });
    assert_eq!(cells(&saw), vec![Some(0); UNPRESSED_MAX as usize + 1]);
}

#[test]
fn a_first_drawn_read_past_draw_ms_is_handed_off_with_no_click() {
    // Codex C5: the draw's deadline is checked before a drawn read is taken.
    let p = Policy::default();
    let b = swap_board(MATCH_1, 1);
    let c = bind(&b);
    let mut s = Solver::new();
    let pr = s.step(1_000, std::slice::from_ref(&c), &p, true, false).probe.expect("the board probe");
    s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&b).to_string());
    let st = s.step(1_000 + DRAW_MS, std::slice::from_ref(&c), &p, true, false);
    assert_eq!(names(&st), ["captchaFailed"], "clicks {:?}", st.clicks);
    assert_eq!((ev(&st, 0)["reason"].clone(), st.clicks.is_empty()), (json!("unsupported-task"), true));
}

#[test]
fn the_second_click_has_its_own_unpressed_max_once_the_first_is_pressed() {
    // Reviewer minor 5: the first click refused UNPRESSED_MAX times, then pressed — its refusals do not count against
    // the second, which is lost past its own UNPRESSED_MAX.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let mut s = Solver::new();
    let mut n = 0;
    let saw = run_with(&mut s, &p, (1_000, 12_000), &bind(&b), &shown(&b), |s, t, k| {
        n += 1;
        if n == UNPRESSED_MAX + 1 {
            s.clicked(t, k.captcha, k.play)
        } else {
            s.unpressed(t, k.captcha, k.play)
        }
    });
    let max = UNPRESSED_MAX as usize;
    assert_eq!(cells(&saw), [vec![Some(0); max + 1], vec![Some(9); max + 1]].concat());
    let st = s.step(12_250, &[CaptchaInfo { state: State::Solved, ..bind(&b) }], &p, true, false);
    assert_eq!(ev(&st, 0)["strategy"], json!("board"));
}


// Review of task 2 (round 2): a first click under way when the box shut, an interruption's time at a click's later
// end, one refusal counted once across the button's retry.

#[test]
fn the_same_board_back_after_its_box_shut_with_the_first_click_under_way_is_never_clicked_again() {
    // Codex C1: the solver cannot know whether a click under way was pressed — the box shut with it out: the move on
    // this board is lost then; the same board back is never clicked, the old click's late end changes nothing.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    let mut s = Solver::new();
    let saw = run_with(&mut s, &p, (1_000, 2_750), &bind(&b), &shown(&b), |_, _, _| {});
    assert_eq!(cells(&saw), [Some(0)], "the first click, with the browser");
    let first = saw.clicks[0].1.clone();
    let shut = run(&mut s, &p, (3_000, 3_000), &CaptchaInfo { state: State::Ready, ..bind(&b) }, &shown(&b));
    assert_eq!(shut.cancel, 1, "called off with the box");
    let back = run(&mut s, &p, (3_250, 3_250), &bind(&b), &shown(&b));
    s.clicked(3_300, 1, first.play);
    let saw = run(&mut s, &p, (3_500, 12_000), &bind(&b), &shown(&b));
    assert!(back.clicks.is_empty() && saw.clicks.is_empty() && saw.events.is_empty(),
            "the same board: no click more on it: {:?}", cells(&saw));
}

#[test]
fn an_interrupted_fourth_refusal_of_the_second_click_loses_the_move_at_the_interruption() {
    // Codex C2: a person's input at 5 300 while the second click is out, its fourth refusal told at 5 500 — the move
    // is lost at 5 300: a board first seen at 15 400 comes past OUTCOME_MS and is not played (Last).
    let p = Policy::default();
    let (b, b2) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
    let mut s = Solver::new();
    let mut n = 0;
    let saw = run_with(&mut s, &p, (1_000, 5_000), &bind(&b), &shown(&b), |s, t, k| {
        n += 1;
        if n == 1 {
            s.clicked(t, k.captcha, k.play)
        } else {
            s.unpressed(t, k.captcha, k.play)
        }
    });
    assert_eq!(saw.clicks.iter().map(|(t, k)| (*t, k.tile)).collect::<Vec<_>>(),
               [(2_750, Some(0)), (3_500, Some(9)), (4_000, Some(9)), (4_500, Some(9)), (5_000, Some(9))]);
    let fourth = saw.clicks[4].1.clone();
    s.input(5_300, false);
    s.unpressed(5_500, 1, fourth.play);
    assert!(run(&mut s, &p, (5_750, 15_250), &bind(&b), &shown(&b)).clicks.is_empty());
    let saw = run(&mut s, &p, (15_400, 30_000), &bind(&b2), &shown(&b2));
    assert!(saw.events.is_empty() && saw.clicks.is_empty(), "past OUTCOME_MS of 5 300: not played: {:?}", cells(&saw));
}

#[test]
fn a_refusals_button_retry_counts_it_once_when_the_old_board_shows_before_its_replacement() {
    // Codex N1: the refused board's box shut, the button's retry (behavioral, attempt 2); the box shows the old board a
    // moment before the replacement's /load — never clicked, and the replacement is attempt 2's board, played.
    let p = policy(r#"{"maxAttempts": 2}"#);
    let (a, b) = (swap_board(MATCH_1, 1), swap_board(MATCH_2, 2));
    let ready = gee(State::Ready, Some(a.clone()), true);
    let mut s = Solver::new();
    s.step(0, std::slice::from_ref(&ready), &p, true, false);
    let st = s.step(SETTLE_MS, std::slice::from_ref(&ready), &p, true, false);
    s.clicked(3_000, 1, st.clicks[0].play);
    let open = gee(State::Challenge, Some(a.clone()), true);
    assert_eq!(cells(&run(&mut s, &p, (4_000, 9_000), &open, &shown(&a))), [Some(7), Some(8)], "moved at 6 750");
    let saw = run(&mut s, &p, (9_250, 17_250), &CaptchaInfo { rejections: 1, ..ready.clone() }, &shown(&a));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("behavioral"), json!(2))]);
    assert_eq!(tiles(&saw), [(None, None, (918.0, 502.0))], "the button again");
    let old = run(&mut s, &p, (17_500, 17_750), &CaptchaInfo { rejections: 1, ..open.clone() }, &shown(&a));
    assert!(old.events.is_empty() && old.clicks.is_empty(), "the old board: {:?}", solving(&old));
    let next = CaptchaInfo { rejections: 1, ..gee(State::Challenge, Some(b.clone()), true) };
    let saw = run(&mut s, &p, (18_000, 24_000), &next, &shown(&b));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(2))], "attempt 2's board, not 3");
    assert_eq!(cells(&saw), [Some(7), Some(8)], "played");
}

#[test]
fn a_button_retry_rebases_the_refusals_of_a_board_kept_unplayed() {
    // Codex N1: the retry is the attempt the refusal began — a board kept with nothing pressed, looked at again in it,
    // carries the attempt's count: its replacement is the same attempt, played.
    let p = policy(r#"{"maxAttempts": 2}"#);
    let (a, b) = (swap_board(MATCH_1, 1), swap_board(MATCH_2, 2));
    let ready = gee(State::Ready, Some(a.clone()), true);
    let mut s = Solver::new();
    s.step(0, std::slice::from_ref(&ready), &p, true, false);
    let st = s.step(SETTLE_MS, std::slice::from_ref(&ready), &p, true, false);
    s.clicked(3_000, 1, st.clicks[0].play);
    let open = gee(State::Challenge, Some(a.clone()), true);
    assert!(run(&mut s, &p, (4_000, 5_000), &open, &shown(&a)).clicks.is_empty(), "drawn, the look under way");
    let saw = run(&mut s, &p, (5_250, 10_250), &CaptchaInfo { rejections: 1, ..ready.clone() }, &shown(&a));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("behavioral"), json!(2))]);
    let saw = run(&mut s, &p, (10_500, 10_750), &CaptchaInfo { rejections: 1, ..open.clone() }, &shown(&a));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(2))], "the board kept, looked at again");
    let next = CaptchaInfo { rejections: 1, ..gee(State::Challenge, Some(b.clone()), true) };
    let saw = run(&mut s, &p, (11_000, 16_000), &next, &shown(&b));
    assert!(saw.events.is_empty(), "the same attempt: {:?}", solving(&saw));
    assert_eq!(cells(&saw), [Some(7), Some(8)], "played");
}


// Step 4в-2 (plan E4c2): a series again on bind's next board after a pass, a box hidden at GeeTest's pass.

const VERIFY: &str = "https://gcaptcha4.geetest.com/verify?callback=geetest_2";
/// GeeTest's /verify of the lot winlinze_load serves.
fn verdict(result: &str) -> String {
    format!(r#"geetest_2({{"status": "success", "data": {{"lot_number": "7750e2ac", "result": "{result}"}}}})"#)
}
/// A tab whose page is the host frame, bind's /load of `ques` served, its box shown at 10.
fn bind_tab(ques: [[u8; 5]; 5]) -> Detector {
    let mut d = Detector::builtin();
    obs(&mut d, 0, json!({"kind": "navigation", "frame": HOST, "url": "https://site.test/", "status": 200}));
    obs(&mut d, 0, json!({"kind": "frame", "frame": HOST, "url": "https://site.test/", "main": true}));
    d.response(HOST, LOAD, &winlinze_load(ques));
    seen(&mut d, 10, true);
    d
}
/// The host probe's answer at `t`: bind's root (the pack's rule 1), its box shown (the challenge) or hidden.
fn seen(d: &mut Detector, t: u64, shown: bool) {
    let vendor = d.pack().vendors.iter().position(|v| v.id == "geetest").unwrap();
    let root = json!({"vendor": vendor, "index": 1, "id": 7, "visible": shown, "challenge": shown, "solved": false,
                      "rect": {"x": 822.0, "y": 467.0, "width": 340.0, "height": 385.0}, "task": null, "alone": true});
    obs(d, t, json!({"kind": "probe", "frame": HOST, "role": "host", "result": {"containers": [root]}}));
}

#[test]
fn after_the_modules_pass_on_bind_a_new_board_gets_a_series_of_its_own_and_the_passed_one_never_does() {
    // Plan E4c2-2 (4в final review I1), review focus 1: the site's check fails, it resets GeeTest and shows the box
    // again — a /load, a new board on the same widget in challenge, no click point: a series of its own from attempt 1
    // under the board strategy. The board the pass was on — back in challenge by a late fail of its lot, no /load —
    // starts none.
    let p = Policy::default();
    let mut d = bind_tab(WIN_1);
    let c = d.captchas()[0].clone();
    let b1 = c.board.clone().expect("bind's board");
    let mut s = Solver::new();
    assert_eq!(cells(&run(&mut s, &p, (1_000, 4_000), &c, &shown(&b1))), [Some(0), Some(9)]);
    d.response(HOST, VERIFY, &verdict("success"));
    seen(&mut d, 4_100, true);
    assert_eq!(names(&s.step(4_250, &d.captchas(), &p, true, false)), ["captchaSolved"]);
    d.response(HOST, VERIFY, &verdict("fail"));
    seen(&mut d, 4_400, true);
    let back = d.captchas()[0].clone();
    assert_eq!((back.state, back.board.as_ref().map(|b| b.serial)), (State::Challenge, Some(b1.serial)));
    let saw = run(&mut s, &p, (4_500, 9_000), &back, &shown(&b1));
    assert!(saw.events.is_empty() && saw.clicks.is_empty(), "the board the pass was on: {:?}", solving(&saw));
    d.response(HOST, LOAD, &winlinze_load(WIN_2));
    seen(&mut d, 9_100, true);
    let next = d.captchas()[0].clone();
    let b2 = next.board.clone().expect("the reset's board");
    let saw = run(&mut s, &p, (9_250, 14_000), &next, &shown(&b2));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(1))]);
    assert_eq!(cells(&saw), [Some(20), Some(16)]);
    d.response(HOST, VERIFY, &verdict("success"));
    seen(&mut d, 14_100, true);
    let st = s.step(14_250, &d.captchas(), &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["attempts"].clone(), ev(&st, 0)["strategy"].clone()),
               (vec!["captchaSolved".to_string()], json!(1), json!("board")));
}

#[test]
fn a_failed_bind_series_starts_again_on_a_new_board_only_after_a_pass_the_page_made() {
    // Plan E4c2-2: unchanged for a series that failed — a new board after it is the client's, until a pass the page made
    // itself shows; the next new board then gets a series.
    let p = Policy::default();
    let (b1, b2, b3) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2), drop_board(WIN_1, 3));
    let mut s = Solver::new();
    run(&mut s, &p, (1_000, 4_000), &bind(&b1), &shown(&b1));
    let st = s.step(1_000 + 50_000, &[bind(&b1)], &p, true, false);
    assert_eq!((ev(&st, 0)["event"].clone(), ev(&st, 0)["reason"].clone()), (json!("captchaFailed"), json!("budget")));
    let saw = run(&mut s, &p, (51_250, 56_000), &bind(&b2), &shown(&b2));
    assert!(saw.events.is_empty() && saw.clicks.is_empty(), "failed: the next board is the client's: {:?}", solving(&saw));
    assert!(s.step(56_250, &[CaptchaInfo { state: State::Solved, ..bind(&b2) }], &p, true, false).events.is_empty());
    let saw = run(&mut s, &p, (56_500, 61_000), &bind(&b3), &shown(&b3));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(1))]);
}

#[test]
fn a_bind_box_hidden_at_geetests_pass_ends_the_modules_series_solved_not_gone() {
    // Plan E4c2-3 (4в final review I2): a site's hideBindSuccess hides bind's box at GeeTest's success — the probe that
    // first sees it hidden is the first to see the pass: the series ends captchaSolved by the board, the captcha goes at
    // the next observation.
    let p = Policy::default();
    let mut d = bind_tab(WIN_1);
    let c = d.captchas()[0].clone();
    let b = c.board.clone().expect("bind's board");
    let mut s = Solver::new();
    assert_eq!(cells(&run(&mut s, &p, (1_000, 4_000), &c, &shown(&b))), [Some(0), Some(9)]);
    d.response(HOST, VERIFY, &verdict("success"));
    seen(&mut d, 4_100, false);
    let st = s.step(4_250, &d.captchas(), &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["strategy"].clone()), (vec!["captchaSolved".to_string()], json!("board")));
    seen(&mut d, 4_600, false);
    assert!(d.captchas().is_empty(), "gone at the next observation");
    assert!(s.step(4_750, &d.captchas(), &p, true, false).events.is_empty());
}

#[test]
fn a_spent_board_is_never_played_again_by_a_series_begun_on_the_expired_widget() {
    // Plan E4c2-2 (Codex plan review 1): float's pass on board 1, a late fail of its lot, its box shut — the widget
    // expired: a series begins on the button again; the box back with board 1, no /load — no cell clicked on it; the
    // next /load's board is played.
    let p = Policy::default();
    let (b1, b2) = (swap_board(MATCH_1, 1), swap_board(MATCH_2, 2));
    let ready = gee(State::Ready, Some(b1.clone()), true);
    let mut s = Solver::new();
    s.step(0, std::slice::from_ref(&ready), &p, true, false);
    let st = s.step(SETTLE_MS, std::slice::from_ref(&ready), &p, true, false);
    s.clicked(3_000, 1, st.clicks[0].play);
    let open = |b: &Board| gee(State::Challenge, Some(b.clone()), true);
    assert_eq!(cells(&run(&mut s, &p, (4_000, 9_000), &open(&b1), &shown(&b1))), [Some(7), Some(8)]);
    let passed = gee(State::Solved, Some(b1.clone()), true);
    assert_eq!(names(&s.step(9_250, &[passed], &p, true, false)), ["captchaSolved"]);
    let saw = run(&mut s, &p, (9_500, 13_000), &gee(State::Expired, Some(b1.clone()), true), &shown(&b1));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("behavioral"), json!(1))]);
    assert_eq!(tiles(&saw), [(None, None, (918.0, 502.0))], "the button again");
    let saw = run(&mut s, &p, (13_250, 30_000), &open(&b1), &shown(&b1));
    assert!(saw.events.is_empty() && saw.clicks.is_empty(), "board 1 is spent: {:?}", cells(&saw));
    let saw = run(&mut s, &p, (30_250, 36_000), &open(&b2), &shown(&b2));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(1))]);
    assert_eq!(cells(&saw), [Some(7), Some(8)]);
}

#[test]
fn a_spent_board_is_never_played_by_a_new_captcha_of_its_widget_shown_again() {
    // Plan E4c2-2 (Codex plan review 2): a bind series fails on board 1; its box hides one observation and shows
    // again — a new captcha (a site's show again is a new show), GeeTest's board the same: no series, no click on it;
    // the next /load's board gets a series.
    let p = Policy::default();
    let mut d = bind_tab(WIN_1);
    let c = d.captchas()[0].clone();
    let b1 = c.board.clone().expect("bind's board");
    let mut s = Solver::new();
    assert_eq!(cells(&run(&mut s, &p, (1_000, 4_000), &c, &shown(&b1))), [Some(0), Some(9)]);
    let st = s.step(1_000 + 50_000, &d.captchas(), &p, true, false);
    assert_eq!((ev(&st, 0)["event"].clone(), ev(&st, 0)["reason"].clone()), (json!("captchaFailed"), json!("budget")));
    seen(&mut d, 51_100, false);
    seen(&mut d, 51_200, true);
    let again = d.captchas()[0].clone();
    assert_eq!((again.id != c.id, again.board.clone()), (true, Some(b1.clone())), "a new captcha, the same board");
    let saw = run(&mut s, &p, (51_250, 60_000), &again, &shown(&b1));
    assert!(saw.events.is_empty() && saw.clicks.is_empty(), "board 1 is spent: {:?}", solving(&saw));
    d.response(HOST, LOAD, &winlinze_load(WIN_2));
    seen(&mut d, 60_100, true);
    let next = d.captchas()[0].clone();
    let b2 = next.board.clone().expect("the next board");
    let saw = run(&mut s, &p, (60_250, 65_000), &next, &shown(&b2));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(1))]);
    assert_eq!(cells(&saw), [Some(20), Some(16)]);
}

#[test]
fn a_board_a_series_ended_on_with_no_move_is_played_by_the_next_series() {
    // Final review of 4в-2 (A): a series' end spends only the boards it played and the one it passed on, never a board
    // merely shown. Bind's box shut before the move, then the budget: Ombra.solveCaptcha on that board plays it, and so
    // does the policy's own series on a new captcha that shows it (the box hidden and shown again).
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    for id in [1, 2] {
        let mut s = Solver::new();
        assert!(run(&mut s, &p, (1_000, 1_250), &bind(&b), &shown(&b)).clicks.is_empty(), "drawn, the look under way");
        let saw = run(&mut s, &p, (1_500, 51_000), &CaptchaInfo { state: State::Ready, ..bind(&b) }, &shown(&b));
        let ends: Vec<_> = saw.events.iter().map(|e| (e["event"].clone(), e["reason"].clone())).collect();
        assert_eq!(ends, [(json!("captchaFailed"), json!("budget"))], "no move on the board");
        let c = CaptchaInfo { id, ..bind(&b) };
        if id == 1 {
            assert_eq!(s.request(std::slice::from_ref(&c), &p, None, None), 1, "Ombra.solveCaptcha");
        }
        let saw = run(&mut s, &p, (51_250, 56_000), &c, &shown(&b));
        assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("board"), json!(1))], "captcha {id}");
        assert_eq!(cells(&saw), [Some(0), Some(9)], "captcha {id}: the board is played");
    }
}

/// Plays `b` (bind) until the first click goes out; with `pressed` the browser tells its press (the gap between the
/// presses), else the click stays under way. Returns the time of the last step.
fn first_press(s: &mut Solver, p: &Policy, b: &Board, pressed: bool) -> (u64, Click) {
    let mut t = 1_000;
    loop {
        let saw = run_with(s, p, (t, t), &bind(b), &shown(b), |_, _, _| {});
        if let Some((_, k)) = saw.clicks.first() {
            if pressed {
                s.clicked(t + 10, k.captcha, k.play);
            }
            return (t + 10, k.clone());
        }
        t += POLL_MS;
        assert!(t < 10_000, "no click");
    }
}

#[test]
fn a_board_whose_move_was_begun_when_its_series_ended_is_never_played_again() {
    // Stop-time review of 4в-2 (C238): a series ended (budget) past the first press, or with the first click under way,
    // leaves GeeTest's selection on the board — Ombra.solveCaptcha and the policy's own series on a new captcha showing
    // it do not click it; a new board is played.
    let p = Policy::default();
    let (b1, b2) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
    for pressed in [true, false] {
        for id in [1, 2] {
            let mut s = Solver::new();
            let (t, _) = first_press(&mut s, &p, &b1, pressed);
            let saw = run(&mut s, &p, (t + 50_000, t + 50_000), &bind(&b1), &shown(&b1));
            let ends: Vec<_> = saw.events.iter().map(|e| (e["event"].clone(), e["reason"].clone())).collect();
            assert_eq!(ends, [(json!("captchaFailed"), json!("budget"))], "pressed {pressed}");
            let c = CaptchaInfo { id, ..bind(&b1) };
            if id == 1 {
                assert_eq!(s.request(std::slice::from_ref(&c), &p, None, None), 1, "Ombra.solveCaptcha");
            }
            let saw = run(&mut s, &p, (t + 51_000, t + 56_000), &c, &shown(&b1));
            assert!(saw.clicks.is_empty(), "pressed {pressed}, captcha {id}: board 1 touched: {:?}", cells(&saw));
            let saw = run(&mut s, &p, (t + 57_000, t + 62_000), &bind(&b2), &shown(&b2));
            assert_eq!(cells(&saw), [Some(20), Some(16)], "pressed {pressed}, captcha {id}: the new board is played");
        }
    }
}

#[test]
fn a_click_called_off_before_its_press_leaves_the_board_unspent_when_the_series_ends() {
    // Stop-time re-check (C238): a board is spent when its first press goes out; the first click called off (the
    // browser's `unpressed`, or the person's input with `call_off`) before its press touches nothing — after the
    // series' end (budget, no new press) the board is played by Ombra.solveCaptcha and by a new captcha id.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    for off in ["unpressed", "input"] {
        for id in [1, 2] {
            let mut s = Solver::new();
            let (t, k) = first_press(&mut s, &p, &b, false);
            if off == "unpressed" {
                s.unpressed(t, k.captcha, k.play);
            } else {
                s.input(t, true);
            }
            let saw = run(&mut s, &p, (t + 50_000, t + 50_000), &bind(&b), &shown(&b));
            let ends: Vec<_> = saw.events.iter().map(|e| (e["event"].clone(), e["reason"].clone())).collect();
            assert_eq!(ends, [(json!("captchaFailed"), json!("budget"))], "{off}");
            let c = CaptchaInfo { id, ..bind(&b) };
            if id == 1 {
                assert_eq!(s.request(std::slice::from_ref(&c), &p, None, None), 1, "Ombra.solveCaptcha");
            }
            let saw = run(&mut s, &p, (t + 51_000, t + 56_000), &c, &shown(&b));
            assert_eq!(cells(&saw), [Some(0), Some(9)], "{off}, captcha {id}: the untouched board is played");
        }
    }
}

#[test]
fn a_touched_board_replaced_mid_series_is_spent_and_the_untouched_one_that_replaced_it_is_not() {
    // Stop-time re-check (C238): board A got its first press, board B replaced it before the second; the series ends
    // (budget) — A is never clicked by Ombra.solveCaptcha or a new captcha id showing it; B, untouched, is played.
    let p = Policy::default();
    let (a, b) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
    for id in [1, 2] {
        let mut s = Solver::new();
        let (t, _) = first_press(&mut s, &p, &a, true);
        s.step(t + 250, &[bind(&b)], &p, true, false);
        let saw = run(&mut s, &p, (t + 50_000, t + 50_000), &bind(&b), &shown(&b));
        let ends: Vec<_> = saw.events.iter().map(|e| (e["event"].clone(), e["reason"].clone())).collect();
        assert_eq!(ends, [(json!("captchaFailed"), json!("budget"))]);
        let c = CaptchaInfo { id, ..bind(&a) };
        if id == 1 {
            assert_eq!(s.request(std::slice::from_ref(&c), &p, None, None), 1, "Ombra.solveCaptcha");
        }
        let saw = run(&mut s, &p, (t + 51_000, t + 56_000), &c, &shown(&a));
        assert!(saw.clicks.is_empty(), "captcha {id}: board A touched: {:?}", cells(&saw));
        let c = CaptchaInfo { id: id + 10, ..bind(&b) };
        let saw = run(&mut s, &p, (t + 57_000, t + 62_000), &c, &shown(&b));
        assert_eq!(cells(&saw), [Some(20), Some(16)], "captcha {id}: B is played");
    }
}

// Stop-time re-check, round 4 (C238 by event): a board is spent when its first press goes out — or may have: the first
// click called off under way, its end never told — and the board a series passed on; no spend by phase.

/// The series' end at the budget (one step at `t`) with `c` shown.
fn budget_ends(s: &mut Solver, p: &Policy, t: u64, c: &CaptchaInfo, b: &Board) {
    let saw = run(s, p, (t, t), c, &shown(b));
    let ends: Vec<_> = saw.events.iter().map(|e| (e["event"].clone(), e["reason"].clone())).collect();
    assert_eq!(ends, [(json!("captchaFailed"), json!("budget"))]);
}

/// The cells a later series clicks on `b`: Ombra.solveCaptcha on captcha 1, or the policy's own series on captcha 2.
fn later(s: &mut Solver, p: &Policy, t: u64, id: u32, b: &Board) -> Vec<Option<usize>> {
    let c = CaptchaInfo { id, ..bind(b) };
    if id == 1 {
        assert_eq!(s.request(std::slice::from_ref(&c), p, None, None), 1, "Ombra.solveCaptcha");
    }
    cells(&run(s, p, (t, t + 5_000), &c, &shown(b)))
}

#[test]
fn a_board_whose_move_was_lost_past_its_first_press_and_given_up_is_never_played_by_a_later_series() {
    // Codex's path: the first press went out, a person's input lost the move (Done), the next step came past
    // OUTCOME_MS — no more moves (Last) —, then the budget: the board was spent at its first press.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    for id in [1, 2] {
        let mut s = Solver::new();
        let (t, _) = first_press(&mut s, &p, &b, true);
        s.input(t, false);
        let saw = run(&mut s, &p, (t + OUTCOME_MS + 3_000, t + OUTCOME_MS + 3_000), &bind(&b), &shown(&b));
        assert!(saw.events.is_empty() && saw.clicks.is_empty(), "no more moves");
        budget_ends(&mut s, &p, 51_000, &bind(&b), &b);
        assert_eq!(later(&mut s, &p, 51_250, id, &b), [], "captcha {id}: the board was pressed");
    }
}

#[test]
fn a_board_moved_on_after_more_touched_replacements_than_spent_keeps_is_never_played_by_a_later_series() {
    // Codex's path: a 600 s budget, 40 boards each replaced after its first press, then the move made on board 41 (C)
    // and no more moves past OUTCOME_MS, then the budget: C, spent once at its first press, is the newest of the last
    // SPENT — never evicted by older serials added again.
    let p = policy(r#"{"timeBudgetMs": 600000}"#);
    let c = drop_board(WIN_2, 41);
    for id in [1, 2] {
        let mut s = Solver::new();
        let mut t = 1_000;
        for serial in 1..=40 {
            let b = drop_board(WIN_1, serial);
            loop {
                let saw = run_with(&mut s, &p, (t, t), &bind(&b), &shown(&b), |_, _, _| {});
                t += POLL_MS;
                if let Some((_, k)) = saw.clicks.first() {
                    s.clicked(t, k.captcha, k.play);
                    break;
                }
                assert!(t < 500_000, "board {serial}: no click");
            }
        }
        assert_eq!(cells(&run(&mut s, &p, (t, t + 20_000), &bind(&c), &shown(&c))), [Some(20), Some(16)], "the move on C");
        budget_ends(&mut s, &p, 601_000, &bind(&c), &c);
        assert_eq!(later(&mut s, &p, 601_250, id, &c), [], "captcha {id}: C was pressed");
    }
}

#[test]
fn a_board_whose_first_click_the_browser_never_pressed_is_played_by_a_later_series() {
    // C236: the first click refused past UNPRESSED_MAX loses the move on the board, but no press reached GeeTest — after
    // the budget a later series plays it.
    let p = Policy::default();
    let b = drop_board(WIN_1, 1);
    for id in [1, 2] {
        let mut s = Solver::new();
        let refuse = |s: &mut Solver, t: u64, k: &Click| s.unpressed(t, k.captcha, k.play);
        let saw = run_with(&mut s, &p, (1_000, 9_000), &bind(&b), &shown(&b), refuse);
        assert_eq!(cells(&saw), vec![Some(0); UNPRESSED_MAX as usize + 1], "the move lost with no press");
        budget_ends(&mut s, &p, 51_000, &bind(&b), &b);
        assert_eq!(later(&mut s, &p, 51_250, id, &b), [Some(0), Some(9)], "captcha {id}: never pressed, played");
    }
}

#[test]
fn a_board_whose_first_click_was_called_off_under_way_by_its_box_or_its_replacement_is_never_played_again() {
    // The solver calls the first click off under way (the box shut, a new board came): the browser never tells its end,
    // the press may have gone out — the board is spent then, as at a series' end.
    let p = Policy::default();
    let (a, b2) = (drop_board(WIN_1, 1), drop_board(WIN_2, 2));
    for off in ["close", "replace"] {
        for id in [1, 2] {
            let mut s = Solver::new();
            let (t, _) = first_press(&mut s, &p, &a, false);
            let away = if off == "close" { CaptchaInfo { state: State::Ready, ..bind(&a) } } else { bind(&b2) };
            assert_eq!(run(&mut s, &p, (t + 240, t + 240), &away, &shown(&b2)).cancel, 1, "{off}: called off");
            budget_ends(&mut s, &p, 51_000, &away, &b2);
            assert_eq!(later(&mut s, &p, 51_250, id, &a), [], "{off}, captcha {id}: the board may have been pressed");
        }
    }
}
