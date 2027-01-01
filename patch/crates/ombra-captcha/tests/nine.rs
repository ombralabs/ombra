//! GeeTest v4's nine task (plan E4e2): its /load as a task with its two pictures' hashes, the nine probe's check that the
//! box shows that very task, the look's request and its answer judged, and the play in a series — the three cells'
//! clicks row by row and no confirm, GeeTest's refresh when not sure (word's REFRESH_MAX a series, no attempt), the nine
//! model unavailable, a refusal's next task, the deadlines and a person's input; by Codex's plan review: a cell covered
//! (no look, no click), a /load not copied or not read (no aim at once), a refresh never pressed (no refresh of the
//! series), across word and nine. Synthetic values only: the box's geometry is the recon's (nine-dom.md: the box at
//! (800, 204)), the paths and hashes are the tests' own.

use ombra_captcha::detector::{Detector, Observation};
use ombra_captcha::event::{CaptchaInfo, State};
use ombra_captcha::geetest::{read, Board};
use ombra_captcha::grid::POLL_MS;
use ombra_captcha::nine::{drawn, judge, Drawn, Verdict, ANSWER_MS, DRAW_MS, FRESH_MS, GAP_MS, LOOK_MS, M_MIN, OUTCOME_MS,
                          READ_MS, REFRESH_MAX, SCRIPT, UNPRESSED_MAX};
use ombra_captcha::policy::Policy;
use ombra_captcha::signatures::Point;
use ombra_captcha::solver::{Solver, Step, SETTLE_MS};
use ombra_captcha::word;
use serde_json::{json, Value};

const HOST: &str = "F0";
const LOAD: &str = "https://gcaptcha4.geetest.com/load?callback=geetest_1&risk_type=nine";
/// The nine probe's hashes (grid::fnv, as the probe's JS has them — node, 2026-10-24) of the stand-in's paths:
/// captcha_v4/e4e2/nine/stand-in/1.png and static_resources/e4e2/nine/stand-in/1.png.
const PICTURES: [&str; 2] = ["e087bf20:35", "aa6f247f:41"];

fn nine_load(extra: &str) -> String {
    format!(r#"geetest_1({{"status": "success", "data": {{"lot_number": "stand-in-lot", "captcha_type": "nine",
        "imgs": "captcha_v4/e4e2/nine/stand-in/1.png", {extra} "pt": "1"}}}})"#)
}
const ONE: &str = r#""ques": ["static_resources/e4e2/nine/stand-in/1.png"], "nine_nums": 3,"#;

#[test]
fn a_nine_load_is_a_task_with_its_two_pictures_hashes_and_anything_else_is_none() {
    let (_, _, s) = read(LOAD, &nine_load(ONE)).expect("a /load");
    let want = Board { kind: "icon-grid-3x3", cells: Vec::new(), serial: 0, pictures: PICTURES.map(String::from).to_vec() };
    assert_eq!((s.kind.as_deref(), s.board), (Some("icon-grid-3x3"), Some(want)), "the detector numbers it");
    for extra in [r#""ques": ["a.png"], "nine_nums": 2,"#, r#""ques": ["a.png"],"#, r#""ques": ["a.png", "b.png"], "nine_nums": 3,"#,
                  r#""ques": [], "nine_nums": 3,"#, r#""ques": [7], "nine_nums": 3,"#, r#""ques": "a.png", "nine_nums": 3,"#] {
        let (_, _, s) = read(LOAD, &nine_load(extra)).expect("a /load");
        assert_eq!((s.kind.as_deref(), s.board), (Some("icon-grid-3x3"), None), "{extra}: no task to play");
    }
    let no_imgs = nine_load(ONE).replace(r#""imgs": "captcha_v4/e4e2/nine/stand-in/1.png", "#, "");
    assert_eq!(read(LOAD, &no_imgs).expect("a /load").2.board, None, "no picture named");
    // The debug log's line: the kind and the round, no board size, never a path.
    let line = Detector::builtin().response(HOST, LOAD, &nine_load(ONE));
    let v: Value = serde_json::from_str(&line).unwrap();
    assert_eq!((v["kind"].clone(), v["board"].clone()), (json!("icon-grid-3x3"), Value::Null));
    assert!(!line.contains("stand-in/") && !line.contains(PICTURES[0]), "{line}");
}

/// A nine task of serial `serial` (the stand-in's pictures).
fn task(serial: u32) -> Board {
    Board { kind: "icon-grid-3x3", cells: Vec::new(), serial, pictures: PICTURES.map(String::from).to_vec() }
}

fn r(x: f64, y: f64, w: f64, h: f64) -> Value {
    json!({"x": x, "y": y, "width": w, "height": h})
}
/// The recon's box (nine-dom.md, at (800, 204)): cell n's top left — x 820, 922, 1024 by column, y 264, 353.1, 442.1 by
/// row —, 96 x 83.1.
fn cell(n: usize) -> (f64, f64) {
    (820.0 + 102.0 * (n % 3) as f64, [264.0, 353.1, 442.1][n / 3])
}
/// The nine probe's answer for `t` drawn as served in a 1440x900 viewport, no cell covered.
fn shown(t: &Board) -> Value {
    let cells: Vec<Value> = (0..9)
        .map(|n| json!({"rect": r(cell(n).0, cell(n).1, 96.0, 83.1), "image": t.pictures[0], "hit": true}))
        .collect();
    json!({"cells": cells, "icon": r(1097.0, 225.0, 24.0, 24.0), "glyph": t.pictures[1], "loaded": true,
           "refresh": r(855.9, 543.5, 25.0, 25.0), "view": {"width": 1440.0, "height": 900.0}})
}
fn probe(v: &Value) -> Drawn {
    serde_json::from_value(v.clone()).expect("a nine probe's answer")
}

#[test]
fn the_nine_probe_sees_the_task_drawn_only_as_served_whole_in_view() {
    let t = task(1);
    assert!(drawn(&t, &probe(&shown(&t))));
    let off = |f: &dyn Fn(&mut Value)| {
        let mut v = shown(&t);
        f(&mut v);
        drawn(&t, &probe(&v))
    };
    assert!(!off(&|v| v["cells"][4]["image"] = json!("1234abcd:35")), "a cell of another task's picture");
    assert!(!off(&|v| v["cells"][4]["hit"] = json!(false)), "a cell's centre under another element");
    assert!(!off(&|v| v["glyph"] = json!(PICTURES[0])), "another icon");
    assert!(!off(&|v| v["loaded"] = json!(false)), "the icon not loaded yet");
    assert!(!off(&|v| v["cells"].as_array_mut().unwrap().truncate(8)), "a cell missing");
    assert!(!off(&|v| v["cells"].as_array_mut().unwrap().swap(1, 2)), "cells out of their order");
    assert!(!off(&|v| v["cells"][4]["rect"]["y"] = json!(358.1)), "a cell out of its row's line");
    assert!(!off(&|v| v["cells"][5]["rect"]["x"] = json!(1030.0)), "a cell out of its column's line");
    assert!(!off(&|v| for n in [1, 4, 7] { v["cells"][n]["rect"]["x"] = json!(912.0) }), "a column over its left one");
    assert!(!off(&|v| for n in [3, 4, 5] { v["cells"][n]["rect"]["y"] = json!(343.1) }), "a row over the one above");
    assert!(!off(&|v| v["cells"][0]["rect"]["height"] = json!(96.0)), "a square cell: not GeeTest's 96:83");
    assert!(!off(&|v| for c in v["cells"].as_array_mut().unwrap() { c["rect"]["width"] = json!(40.0); c["rect"]["height"] = json!(34.6) }),
            "cells too small to tell");
    assert!(!off(&|v| v["icon"]["height"] = json!(30.0)), "the icon not square");
    assert!(!off(&|v| v["icon"] = r(1097.0, 225.0, 9.0, 9.0)), "the icon too small: padded, 11 x 11 (M-3)");
    assert!(!off(&|v| { v["view"]["height"] = json!(520.0); v["refresh"]["y"] = json!(300.0) }), "the last row below the fold");
    assert!(!off(&|v| v["icon"]["y"] = json!(0.5)), "the icon's pad above the top");
    assert!(!off(&|v| v["refresh"]["y"] = json!(890.0)), "the refresh's centre out of view");
    assert!(!off(&|v| v["refresh"] = Value::Null), "no refresh button");
    assert!(!off(&|v| *v = json!({"cells": null, "view": {"width": 1440.0, "height": 900.0}})), "none or two boxes");
    assert!(!drawn(&Board { pictures: vec![PICTURES[0].into(); 4], ..t.clone() }, &probe(&shown(&t))), "a word task: none");
    assert!(serde_json::from_str::<Drawn>(r#"{"error": "probe: no result"}"#).is_err(), "an error reply is no read");
    assert!(SCRIPT.contains(".geetest_subitem.geetest_nine") && SCRIPT.contains(".geetest_ques_tips img"));
    assert!(SCRIPT.contains("document.elementFromPoint(r.x + r.width / 2, r.y + r.height / 2)") && SCRIPT.contains("c.contains(e)"),
            "each cell's centre hit-tested as the browser's mouse event is");
}

/// A look's answer: the name, the three cells, the margin.
fn answer(cells: [usize; 3], margin: f64) -> String {
    json!({"name": "ladder", "cells": cells, "margin": margin, "ms": 870}).to_string()
}

#[test]
fn a_look_is_sure_only_on_three_distinct_cells_at_m_min() {
    assert_eq!(judge(&answer([1, 5, 6], 0.12)), Verdict::Sure([1, 5, 6]));
    assert_eq!(judge(&answer([6, 1, 5], M_MIN)), Verdict::Sure([1, 5, 6]), "M_MIN itself; row by row");
    assert_eq!(judge(&answer([1, 5, 6], M_MIN - 1e-4)), Verdict::Unsure, "under M_MIN");
    assert_eq!(judge(&answer([1, 5, 5], 0.12)), Verdict::Unsure, "a cell twice");
    assert_eq!(judge(&answer([1, 5, 9], 0.12)), Verdict::Unsure, "not one of the nine");
    let two = json!({"name": "ladder", "cells": [1, 5], "margin": 0.2, "ms": 870}).to_string();
    assert_eq!(judge(&two), Verdict::Unsure, "two cells");
    let four = json!({"name": "ladder", "cells": [1, 5, 6, 6], "margin": 0.2, "ms": 870}).to_string();
    assert_eq!(judge(&four), Verdict::Unsure, "four cells, one twice");
    assert_eq!(judge(&json!({"name": "ladder", "cells": [1, 5, 6], "ms": 870}).to_string()), Verdict::Unsure, "no margin");
    assert_eq!(judge(&json!({"cells": [-1, 5, 6], "margin": 0.2}).to_string()), Verdict::Unsure, "a negative cell");
    assert_eq!(judge(r#"{"error": "capture failed: 3"}"#), Verdict::Unsure, "a failed look");
    assert_eq!(judge("not json"), Verdict::Unsure);
    assert_eq!(judge(r#"{"unavailable": "nine.json: No such file or directory"}"#), Verdict::Unavailable);
}

/// A GeeTest v4 captcha in `state`, its nine task `board` and, for a button widget (`button`: float), the button's
/// click point; bind has none.
fn gee(state: State, board: Option<Board>, button: bool) -> CaptchaInfo {
    CaptchaInfo {
        id: 1,
        frame_id: HOST.into(),
        vendor: "geetest".into(),
        variant: "v4".into(),
        task_type: "icon-grid-3x3".into(),
        state,
        bbox: None,
        click: button.then_some(Point { x: 918.0, y: 502.0 }),
        ready: true,
        rounds: 1,
        rejections: 0,
        suspected_hard_mode: false,
        task_served: true,
        challenge: None,
        challenge_document: 0,
        board,
        slide: None,
        element: None,
    }
}
fn names(step: &Step) -> Vec<String> {
    step.events.iter().map(|e| serde_json::to_value(e).unwrap()["event"].as_str().unwrap().to_string()).collect()
}

/// A click as the browser gets it: when, its aim ("button" for none), its tile, its point.
type Clicked = (u64, &'static str, Option<usize>, (f64, f64));

/// What steps of `s` every POLL_MS from `t0` to `t1` with captcha `c` asked of the browser, whose part is done at once:
/// each nine probe answered `shown(t)`, each look with `look(t)`, each click ended (`clicked`) at the next step.
struct Saw {
    events: Vec<Value>,
    /// (when, the look's rect and request, its play and seq)
    looks: Vec<(u64, Value)>,
    clicks: Vec<Clicked>,
}
fn run(s: &mut Solver, p: &Policy, range: (u64, u64), c: &CaptchaInfo, look: &dyn Fn(u64) -> Option<String>) -> Saw {
    run_showing(s, p, range, c, &c.board.clone().expect("a nine task"), look)
}
/// As `run`, the box showing task `t` whatever the captcha's.
fn run_showing(s: &mut Solver, p: &Policy, range: (u64, u64), c: &CaptchaInfo, t: &Board,
               look: &dyn Fn(u64) -> Option<String>) -> Saw {
    run_probing(s, p, range, c, &|_| shown(t), look)
}
/// As `run`, each nine probe asked at `now` answered `probe(now)`.
fn run_probing(s: &mut Solver, p: &Policy, range: (u64, u64), c: &CaptchaInfo, probe: &dyn Fn(u64) -> Value,
               look: &dyn Fn(u64) -> Option<String>) -> Saw {
    run_ending(s, p, range, c, probe, look, &|s, now, (captcha, play), _| s.clicked(now, captcha, play))
}
/// As `run_probing`, each click's end told at the next step by `end(s, now, (captcha, play), the clicks so far)`.
type End<'a> = &'a dyn Fn(&mut Solver, u64, (u32, u64), usize);
fn run_ending(s: &mut Solver, p: &Policy, (t0, t1): (u64, u64), c: &CaptchaInfo, probe: &dyn Fn(u64) -> Value,
              look: &dyn Fn(u64) -> Option<String>, end: End) -> Saw {
    let mut saw = Saw { events: Vec::new(), looks: Vec::new(), clicks: Vec::new() };
    let mut ending: Option<(u32, u64)> = None;
    let mut now = t0;
    while now <= t1 {
        if let Some(k) = ending.take() {
            end(s, now, k, saw.clicks.len());
        }
        let st = s.step(now, std::slice::from_ref(c), p, true, false);
        saw.events.extend(st.events.iter().map(|e| serde_json::to_value(e).unwrap()));
        if let Some(l) = &st.look {
            saw.looks.push((now, json!({"rect": l.rect, "request": l.request, "play": l.play, "seq": l.seq})));
            if let Some(a) = look(now) {
                s.looked(l.captcha, l.play, l.seq, &a);
            }
        }
        if let Some(pr) = &st.probe {
            assert_eq!((pr.frame_id.as_str(), pr.script), (HOST, SCRIPT), "the nine probe, in the host frame");
            s.grid(&pr.frame_id, pr.play, pr.seq, &probe(now).to_string());
        }
        for k in st.clicks {
            ending = Some((k.captcha, k.play));
            saw.clicks.push((now, k.aim.unwrap_or("button"), k.tile, (k.x, k.y)));
        }
        now += POLL_MS;
    }
    saw
}
fn solving(saw: &Saw) -> Vec<(Value, Value, Value)> {
    saw.events.iter().map(|e| (e["event"].clone(), e["strategy"].clone(), e["attempt"].clone())).collect()
}
fn aims(saw: &Saw) -> Vec<(&'static str, Option<usize>)> {
    saw.clicks.iter().map(|k| (k.1, k.2)).collect()
}
/// Cell n's centre on the recon's box.
fn at(n: usize) -> (f64, f64) {
    (cell(n).0 + 48.0, cell(n).1 + 41.55)
}
const SURE: [usize; 3] = [6, 1, 5];
const PICKS: [(&str, Option<usize>); 3] = [("image", Some(1)), ("image", Some(5)), ("image", Some(6))];

#[test]
fn a_float_nine_task_is_looked_at_once_drawn_and_its_three_cells_clicked_row_by_row_with_no_confirm() {
    // Plan E4e2: the button's click (behavioral) brings the box with /load's nine task; the local model's strategy on
    // the same attempt; the probe shows the task drawn; LOOK_MS on, one look — one capture of the nine cells (on whole
    // CSS px) and the icon (its box and ICON_PAD, whole px) —; the sure answer's cells clicked row by row at their
    // centres, the first READ_MS after the task was drawn, GAP_MS between; nothing after the third; GeeTest's pass.
    let p = Policy::default();
    let t = task(1);
    let mut s = Solver::new();
    let ready = gee(State::Ready, Some(t.clone()), true);
    assert_eq!(names(&s.step(0, std::slice::from_ref(&ready), &p, true, false)), ["captchaSolving"]);
    let st = s.step(SETTLE_MS, std::slice::from_ref(&ready), &p, true, false);
    assert_eq!((st.clicks.len(), st.clicks[0].aim), (1, None), "the button");
    s.clicked(3_000, 1, st.clicks[0].play);
    let sure = answer(SURE, 0.12);
    let saw = run(&mut s, &p, (4_000, 12_000), &gee(State::Challenge, Some(t.clone()), true), &|_| Some(sure.clone()));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("local-model"), json!(1))]);
    assert_eq!(saw.looks.len(), 1);
    let (t_look, look) = &saw.looks[0];
    assert_eq!(*t_look, 4_250 + LOOK_MS, "drawn at 4 250 (the first probe's answer), LOOK_MS on");
    assert_eq!(look["rect"], r(820.0, 224.0, 302.0, 301.0), "the union of the cells and the padded icon");
    let mut tiles: Vec<[f64; 4]> = (0..9).map(|n| [102.0 * (n % 3) as f64, 40.0 + 89.0 * (n / 3) as f64, 96.0, 83.0]).collect();
    tiles.push([276.0, 0.0, 26.0, 26.0]);
    assert_eq!(look["request"], json!({"nine": {}, "tiles": tiles}));
    assert_eq!(aims(&saw), PICKS, "row by row, no confirm");
    assert_eq!(saw.clicks.iter().map(|k| k.3).collect::<Vec<_>>(), [at(1), at(5), at(6)], "each cell's centre");
    let ts: Vec<u64> = saw.clicks.iter().map(|k| k.0).collect();
    assert!(ts[0] >= 4_250 + READ_MS, "READ_MS after the task was drawn: {ts:?}");
    assert!(ts[1] >= ts[0] + POLL_MS + GAP_MS && ts[2] >= ts[1] + POLL_MS + GAP_MS, "GAP_MS between: {ts:?}");
    let st = s.step(12_250, &[gee(State::Solved, Some(t), true)], &p, true, false);
    assert_eq!(names(&st), ["captchaSolved"]);
    let e = serde_json::to_value(&st.events[0]).unwrap();
    assert_eq!((e["strategy"].clone(), e["attempts"].clone()), (json!("local-model"), json!(1)));
}

#[test]
fn each_cell_is_aimed_at_only_while_it_is_the_one_due() {
    // The browser asks Solver::aim on the hand's way (C129): a cell's centre only while it is the cell due, nothing of
    // another task (the detector's serial, aim_at).
    let p = Policy::default();
    let t = task(1);
    let mut s = Solver::new();
    let c = gee(State::Challenge, Some(t.clone()), false);
    let sure = answer(SURE, 0.12);
    let mut picks = Vec::new();
    let mut now = 1_000;
    while now <= 10_000 {
        let st = s.step(now, std::slice::from_ref(&c), &p, true, false);
        if let Some(l) = &st.look {
            s.looked(l.captcha, l.play, l.seq, &sure);
        }
        if let Some(pr) = &st.probe {
            s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&t).to_string());
        }
        for k in st.clicks {
            if picks.is_empty() {
                assert_eq!(s.aim_at(1, "image", Some(1), Some(1)), Some(at(1)));
                assert_eq!(s.aim_at(1, "image", Some(5), Some(1)), None, "the second is not due yet");
                assert_eq!(s.aim_at(1, "image", Some(0), Some(1)), None, "not one of the three");
                assert_eq!(s.aim_at(1, "cell", Some(1), Some(1)), None, "a board's aim");
                assert_eq!(s.aim_at(1, "refresh", None, Some(1)), None);
                assert_eq!(s.aim_at(1, "image", Some(1), Some(2)), None, "the detector's task is another");
            }
            picks.push(k.tile);
            s.clicked(now + 100, k.captcha, k.play);
        }
        now += POLL_MS;
    }
    assert_eq!(picks, [Some(1), Some(5), Some(6)]);
}

const UNSURE: f64 = 0.004;

#[test]
fn a_look_not_sure_presses_refresh_and_geetests_next_task_is_played_in_the_same_attempt() {
    // Plan E4e2, design 3: a margin under M_MIN — GeeTest's refresh (aim "refresh"), no click on a cell; the next /load
    // (a new serial, no refusal) is looked at and played in the same attempt, no new captchaSolving.
    let p = Policy::default();
    let mut s = Solver::new();
    let unsure = answer([0, 3, 6], UNSURE);
    let saw = run(&mut s, &p, (1_000, 5_500), &gee(State::Challenge, Some(task(1)), false), &|_| Some(unsure.clone()));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("local-model"), json!(1))]);
    assert_eq!(aims(&saw), [("refresh", None)]);
    assert_eq!(saw.clicks[0].3, (868.4, 556.0), "the refresh button's centre");
    assert!(saw.clicks[0].0 >= 1_250 + READ_MS, "a person's look first");
    let sure = answer(SURE, 0.12);
    let saw = run(&mut s, &p, (5_750, 12_000), &gee(State::Challenge, Some(task(2)), false), &|_| Some(sure.clone()));
    assert!(saw.events.is_empty(), "the same attempt: {:?}", saw.events);
    assert_eq!(aims(&saw), PICKS);
    let st = s.step(12_250, &[gee(State::Solved, Some(task(2)), false)], &p, true, false);
    assert_eq!(serde_json::to_value(&st.events[0]).unwrap()["attempts"], json!(1));
}

#[test]
fn after_refresh_max_refreshes_the_series_hands_the_task_off_with_no_click_on_a_cell() {
    let p = Policy::default();
    let mut s = Solver::new();
    let unsure = answer([0, 3, 6], UNSURE);
    let (mut clicks, mut events, mut t0) = (Vec::new(), Vec::new(), 1_000);
    for serial in 1..=REFRESH_MAX + 1 {
        let saw = run(&mut s, &p, (t0, t0 + 5_000), &gee(State::Challenge, Some(task(serial)), false), &|_| Some(unsure.clone()));
        clicks.extend(aims(&saw));
        events.extend(saw.events);
        t0 += 5_250;
    }
    assert_eq!(clicks, vec![("refresh", None); REFRESH_MAX as usize]);
    let end = events.last().unwrap();
    assert_eq!((end["event"].clone(), end["reason"].clone(), end["attempts"].clone(), end["strategies"].clone()),
               (json!("captchaFailed"), json!("unsupported-task"), json!(1), json!(["local-model"])));
}

#[test]
fn a_refresh_under_way_when_the_box_closes_still_counts_once() {
    // As word's (E4e1's Codex plan review 3): the box closes while the refresh click is with the browser (its end never
    // told), GeeTest's next task comes at once — counted once, REFRESH_MAX holds over repeated races, no attempt spent.
    let p = Policy::default();
    let mut s = Solver::new();
    let unsure = answer([0, 3, 6], UNSURE);
    let (mut now, mut refreshes, mut events) = (1_000, 0, Vec::new());
    let steps = |s: &mut Solver, c: &CaptchaInfo, now: u64, events: &mut Vec<Value>| -> Step {
        let st = s.step(now, std::slice::from_ref(c), &p, true, false);
        events.extend(st.events.iter().map(|e| serde_json::to_value(e).unwrap()));
        st
    };
    for serial in 1..=REFRESH_MAX + 1 {
        let c = gee(State::Challenge, Some(task(serial)), false);
        let until = now + 6_000;
        while now <= until {
            let st = steps(&mut s, &c, now, &mut events);
            if let Some(l) = &st.look {
                s.looked(l.captcha, l.play, l.seq, &unsure);
            }
            if let Some(pr) = &st.probe {
                s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&task(serial)).to_string());
            }
            now += POLL_MS;
            if st.clicks.iter().any(|k| k.aim == Some("refresh")) {
                refreshes += 1;
                break;
            }
        }
        // The box closes over the click under way (its end never told), the next task follows within CLOSED_MS.
        steps(&mut s, &gee(State::Ready, Some(task(serial)), false), now, &mut events);
        now += POLL_MS;
    }
    assert_eq!(refreshes, REFRESH_MAX, "{events:?}");
    let end = events.last().unwrap();
    assert_eq!((end["event"].clone(), end["reason"].clone(), end["attempts"].clone()),
               (json!("captchaFailed"), json!("unsupported-task"), json!(1)), "{events:?}");
}

#[test]
fn the_nine_model_unavailable_fails_the_series_model_unavailable_with_no_click() {
    let p = Policy::default();
    let mut s = Solver::new();
    let none = r#"{"unavailable": "nine.json: No such file or directory"}"#;
    let saw = run(&mut s, &p, (1_000, 4_000), &gee(State::Challenge, Some(task(1)), false), &|_| Some(none.into()));
    assert!(saw.clicks.is_empty());
    let end = saw.events.last().unwrap();
    assert_eq!((end["event"].clone(), end["reason"].clone()), (json!("captchaFailed"), json!("model-unavailable")));
}

#[test]
fn a_refused_answer_and_geetests_next_task_are_the_next_attempt() {
    // GeeTest's refusal (rejections + 1) brings its next task by itself (the board's and word's rule).
    let p = Policy::default();
    let mut s = Solver::new();
    let sure = answer(SURE, 0.12);
    assert_eq!(aims(&run(&mut s, &p, (1_000, 8_000), &gee(State::Challenge, Some(task(1)), false), &|_| Some(sure.clone()))),
               PICKS);
    let c2 = CaptchaInfo { rejections: 1, ..gee(State::Challenge, Some(task(2)), false) };
    let other = answer([0, 4, 8], 0.09);
    let saw = run(&mut s, &p, (8_250, 16_000), &c2, &|_| Some(other.clone()));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("local-model"), json!(2))]);
    assert_eq!(aims(&saw), [("image", Some(0)), ("image", Some(4)), ("image", Some(8))]);
}

#[test]
fn a_task_not_drawn_as_served_is_never_looked_at_and_is_handed_off_at_draw_ms() {
    let p = Policy::default();
    let mut s = Solver::new();
    let c = gee(State::Challenge, Some(task(2)), false);
    let other = Board { pictures: vec!["1:1".into(); 2], ..task(1) };
    let saw = run_showing(&mut s, &p, (1_000, 1_000 + DRAW_MS - 1), &c, &other, &|_| Some(answer(SURE, 0.12)));
    assert!(saw.looks.is_empty() && saw.clicks.is_empty() && saw.events.len() == 1, "not before DRAW_MS");
    let saw = run_showing(&mut s, &p, (1_000 + DRAW_MS, 1_000 + DRAW_MS), &c, &other, &|_| Some(answer(SURE, 0.12)));
    let end = saw.events.first().expect("an event");
    assert_eq!((end["event"].clone(), end["reason"].clone(), end["durationMs"].clone()),
               (json!("captchaFailed"), json!("unsupported-task"), json!(DRAW_MS)));
}

#[test]
fn a_look_never_answered_or_answered_late_is_handed_off_at_answer_ms() {
    // The look at 2 250 (drawn at 1 250, LOOK_MS on): its answer awaited ANSWER_MS; one a step takes before it is
    // played, one that comes after the last step before it is no answer.
    let p = Policy::default();
    let c = gee(State::Challenge, Some(task(1)), false);
    let due = 2_250 + ANSWER_MS;
    let mut s = Solver::new();
    let saw = run(&mut s, &p, (1_000, due - 1), &c, &|_| None);
    assert_eq!((saw.looks.len(), saw.looks[0].0, saw.clicks.len(), saw.events.len()), (1, 2_250, 0, 1));
    let saw = run(&mut s, &p, (due, due), &c, &|_| None);
    assert_eq!((saw.events[0]["reason"].clone(), saw.events[0]["durationMs"].clone()), (json!("unsupported-task"), json!(due - 1_000)));
    for (answered, played) in [(due - 2 * POLL_MS, true), (due - POLL_MS, false)] {
        let mut s = Solver::new();
        let saw = run(&mut s, &p, (1_000, answered), &c, &|_| None);
        let l = &saw.looks[0].1;
        s.looked(1, l["play"].as_u64().unwrap(), l["seq"].as_u64().unwrap() as u32, &answer(SURE, 0.12));
        let saw = run(&mut s, &p, (answered + POLL_MS, answered + 8_000), &c, &|_| None);
        assert_eq!(aims(&saw), if played { PICKS.to_vec() } else { vec![] }, "{answered}");
    }
}

#[test]
fn a_persons_input_before_the_first_press_looks_afresh_and_past_it_loses_the_move() {
    let p = Policy::default();
    let sure = answer(SURE, 0.12);
    let c = gee(State::Challenge, Some(task(1)), false);
    // Before the first press: the task is looked at afresh after the pause (its look again).
    let mut s = Solver::new();
    let saw = run(&mut s, &p, (1_000, 2_500), &c, &|_| None);
    assert_eq!(saw.looks.len(), 1, "a look out, not answered yet");
    s.input(2_600, false);
    let saw = run(&mut s, &p, (2_750 + p.manual_resume_ms as u64, 12_000), &c, &|_| Some(sure.clone()));
    assert_eq!((saw.looks.len(), aims(&saw)), (1, PICKS.to_vec()), "looked at afresh");
    // Past the first press: no click more on this task.
    let mut s = Solver::new();
    let saw = run(&mut s, &p, (1_000, 4_000), &c, &|_| Some(sure.clone()));
    assert_eq!(aims(&saw), [PICKS[0]]);
    s.input(4_100, false);
    let from = 4_250 + p.manual_resume_ms as u64;
    let saw = run(&mut s, &p, (from, from + OUTCOME_MS + 1_000), &c, &|_| Some(sure.clone()));
    assert!(saw.clicks.is_empty() && saw.events.is_empty(), "the move lost, the series waits for a late pass");
}

#[test]
fn types_without_icon_grid_3x3_hand_the_nine_task_off_at_once() {
    let p = Policy::parse(r#"{"types": ["slider", "text-click"]}"#).unwrap();
    let mut s = Solver::new();
    let st = s.step(1_000, &[gee(State::Ready, Some(task(1)), true)], &p, true, false);
    assert!(st.events.is_empty(), "no series on a button whose kind the types leave out");
    let mut s = Solver::new();
    let saw = run(&mut s, &p, (1_000, 3_000), &gee(State::Challenge, Some(task(1)), false), &|_| None);
    assert!(saw.looks.is_empty() && saw.clicks.is_empty() && saw.events.is_empty(), "nothing started: {:?}", saw.events);
}

// Codex's plan review (E4e2): a cell covered, a /load not copied or not read, a refresh never pressed.

/// The probe's answer for `t` with cells `covered` under another element (their centres' top element not theirs) —
/// as `.geetest_ai_detect`'s box (338 x 192 at the box's top: the recon's DOM) would cover rows 0 and 1, did it take
/// the hits.
fn covered(t: &Board, covered: &[usize]) -> Value {
    let mut v = shown(t);
    for &n in covered {
        v["cells"][n]["hit"] = json!(false);
    }
    v
}
const ROWS_0_1: [usize; 6] = [0, 1, 2, 3, 4, 5];

#[test]
fn cells_covered_before_the_look_are_never_looked_at_and_the_task_is_handed_off_at_draw_ms() {
    let p = Policy::default();
    let mut s = Solver::new();
    let c = gee(State::Challenge, Some(task(1)), false);
    let under = |_: u64| covered(&task(1), &ROWS_0_1);
    let saw = run_probing(&mut s, &p, (1_000, 1_000 + DRAW_MS - 1), &c, &under, &|_| Some(answer(SURE, 0.12)));
    assert!(saw.looks.is_empty() && saw.clicks.is_empty() && saw.events.len() == 1, "no look while a cell is covered");
    let saw = run_probing(&mut s, &p, (1_000 + DRAW_MS, 1_000 + DRAW_MS), &c, &under, &|_| Some(answer(SURE, 0.12)));
    let end = saw.events.first().expect("an event");
    assert_eq!((end["event"].clone(), end["reason"].clone(), end["durationMs"].clone()),
               (json!("captchaFailed"), json!("unsupported-task"), json!(DRAW_MS)));
}

#[test]
fn a_cover_after_the_look_holds_each_click_until_it_goes() {
    // The look taken uncovered; a cover from 3 000 to 4 500 (over the first cell's click, due at 3 750) and another
    // from 5 000 to 7 000 (over the second's): no click is made on a read that shows a cell covered, each made once
    // the cover goes — and the browser's aim on the hand's way (aim_at) is none while the last read shows one.
    let p = Policy::default();
    let t = task(1);
    let c = gee(State::Challenge, Some(t.clone()), false);
    let cover = |now: u64| (3_000..4_500).contains(&now) || (5_000..7_000).contains(&now);
    let read = |now: u64| if cover(now) { covered(&t, &[1, 5, 6]) } else { shown(&t) };
    let mut s = Solver::new();
    let saw = run_probing(&mut s, &p, (1_000, 12_000), &c, &read, &|_| Some(answer(SURE, 0.12)));
    assert_eq!(saw.looks.len(), 1);
    assert_eq!(aims(&saw), PICKS, "each cell once, row by row");
    let ts: Vec<u64> = saw.clicks.iter().map(|k| k.0).collect();
    assert!(ts.iter().all(|&t| !cover(t - POLL_MS)), "each click on a read with no cover: {ts:?}");
    assert!(ts[0] >= 4_500 && ts[1] >= 7_000, "held while covered: {ts:?}");
    // The hand's way: the first click out at 3 750 (no cover yet), then a read with its cell covered.
    let mut s = Solver::new();
    run(&mut s, &p, (1_000, 3_750), &c, &|_| Some(answer(SURE, 0.12)));
    assert_eq!(s.aim_at(1, "image", Some(1), Some(1)), Some(at(1)), "the first cell's click with the browser");
    let st = s.step(4_000, std::slice::from_ref(&c), &p, true, false);
    let pr = st.probe.expect("the next probe");
    s.grid(&pr.frame_id, pr.play, pr.seq, &covered(&t, &[1]).to_string());
    assert_eq!(s.aim_at(1, "image", Some(1), Some(1)), None, "covered: the browser calls it off");
}

#[test]
fn the_nine_probe_hit_tests_each_cell_by_element_from_point_and_containment() {
    // What this checks is the probe's text only: each cell's `hit` is elementFromPoint at its centre, kept when the top
    // element is inside the cell — the hit test the browser's mouse event finds its target by (an overlay with no pointer
    // events passes, one with them covers: the engine's tests run SCRIPT on a page, task 3) —; with every hit, the look
    // and the three clicks.
    assert!(SCRIPT.contains("const hit = c =>") && SCRIPT.contains("hit: hit(c)") && SCRIPT.contains("return !!e && c.contains(e);"));
    let p = Policy::default();
    let mut s = Solver::new();
    let saw = run(&mut s, &p, (1_000, 10_000), &gee(State::Challenge, Some(task(1)), false), &|_| Some(answer(SURE, 0.12)));
    assert_eq!((saw.looks.len(), aims(&saw)), (1, PICKS.to_vec()));
}

fn obs(d: &mut Detector, t: u64, v: Value) {
    d.observe(t, serde_json::from_value::<Observation>(v).expect("an observation"));
}

#[test]
fn a_load_not_copied_or_read_calls_the_queued_cells_aim_off_at_once() {
    // Codex plan review E4e2 1: the first cell's click with the browser (its aim from the detector's task, aim_at); a
    // /load the browser could not copy, or one the detector reads no task of, may bring a task the page draws — no aim
    // from then on, before any probe; a readable /load is another task.
    let no_task = ["geetest_1(not json", r#"geetest_1({"status": "error", "code": "-50100"})"#,
                   r#"geetest_1({"status": "success", "data": {"lot_number": "stand-in-lot"}})"#];
    for body in [None].into_iter().chain(no_task.map(Some)) {
        let p = Policy::default();
        let mut d = Detector::builtin();
        obs(&mut d, 0, json!({"kind": "navigation", "frame": HOST, "url": "https://site.test/", "status": 200}));
        obs(&mut d, 0, json!({"kind": "frame", "frame": HOST, "url": "https://site.test/", "main": true}));
        d.response(HOST, LOAD, &nine_load(ONE));
        let vendor = d.pack().vendors.iter().position(|v| v.id == "geetest").unwrap();
        let root = json!({"vendor": vendor, "index": 1, "id": 7, "visible": true, "challenge": true, "solved": false,
                          "rect": {"x": 800.0, "y": 204.0, "width": 340.0, "height": 385.0}, "task": null, "alone": true});
        obs(&mut d, 10, json!({"kind": "probe", "frame": HOST, "role": "host", "result": {"containers": [root]}}));
        let c = d.captchas()[0].clone();
        let serial = c.board.as_ref().expect("the nine task").serial;
        let mut s = Solver::new();
        run(&mut s, &p, (1_000, 3_750), &c, &|_| Some(answer(SURE, 0.12)));
        assert_eq!(s.aim_at(c.id, "image", Some(1), d.board_serial(c.id)), Some(at(1)), "the first cell's click out");
        match body {
            None => assert_ne!(d.response_missed(HOST, LOAD), "", "a GeeTest /load"),
            Some(body) => {
                d.response(HOST, LOAD, body);
            }
        }
        assert_eq!(s.aim_at(c.id, "image", Some(1), d.board_serial(c.id)), None, "at once: {body:?}");
        d.response(HOST, LOAD, &nine_load(ONE));
        assert_eq!(d.board_serial(c.id), Some(serial + 1), "a readable /load: another task");
        assert_eq!(s.aim_at(c.id, "image", Some(1), d.board_serial(c.id)), None);
    }
}

/// Task 1 unsure, its refresh's click out and then `first` (its end told, or anything); GeeTest's next task comes,
/// then unsure task after task, each refresh pressed: how many refreshes the series still pressed after task 1's.
fn refreshes_after(p: &Policy, first: &dyn Fn(&mut Solver, u64, u64)) -> usize {
    let mut s = Solver::new();
    let unsure = answer([0, 3, 6], UNSURE);
    let one = gee(State::Challenge, Some(task(1)), false);
    let mut now = 1_000;
    loop {
        let st = s.step(now, std::slice::from_ref(&one), p, true, false);
        if let Some(l) = &st.look {
            s.looked(l.captcha, l.play, l.seq, &unsure);
        }
        if let Some(pr) = &st.probe {
            s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&task(1)).to_string());
        }
        now += POLL_MS;
        if let Some(k) = st.clicks.iter().find(|k| k.aim == Some("refresh")) {
            first(&mut s, now, k.play);
            break;
        }
        assert!(now < 20_000, "task 1's refresh");
    }
    let mut pressed = 0;
    for serial in 2..=REFRESH_MAX + 2 {
        now += POLL_MS;
        let saw = run(&mut s, p, (now, now + 8_000), &gee(State::Challenge, Some(task(serial)), false), &|_| Some(unsure.clone()));
        pressed += aims(&saw).iter().filter(|a| a.0 == "refresh").count();
        now += 8_000;
        if saw.events.iter().any(|e| e["event"] == json!("captchaFailed")) {
            break;
        }
    }
    pressed
}

#[test]
fn a_refresh_the_browser_tells_never_pressed_is_no_refresh_of_the_series() {
    // Codex plan review E4e2 4: the refresh's click ended unpressed, or called off by a person's input before its press
    // — GeeTest's next task, come by itself, is no refresh of the series: REFRESH_MAX of them are still pressed. One
    // pressed counts.
    let p = Policy::default();
    let max = REFRESH_MAX as usize;
    assert_eq!(refreshes_after(&p, &|s, now, play| s.unpressed(now, 1, play)), max, "unpressed");
    assert_eq!(refreshes_after(&p, &|s, now, _| s.input(now, true)), max, "called off");
    assert_eq!(refreshes_after(&p, &|s, now, play| s.clicked(now, 1, play)), max - 1, "pressed");
}

#[test]
fn a_refresh_under_way_across_its_boxs_close_and_reopen_counts_once() {
    // Its end never told: the box closes over the click, the same task is back within CLOSED_MS, GeeTest's next task
    // comes — the refresh counts once (latched across the close and the reopen; word's rule).
    let p = Policy::default();
    let close_reopen = |s: &mut Solver, now: u64, _: u64| {
        s.step(now, &[gee(State::Ready, Some(task(1)), false)], &p, true, false);
        s.step(now + POLL_MS, &[gee(State::Challenge, Some(task(1)), false)], &p, true, false);
    };
    assert_eq!(refreshes_after(&p, &close_reopen), REFRESH_MAX as usize - 1);
}

/// A word task (plan E4e1; tests/word.rs's box) and the word probe's answer for it drawn as served.
fn word_task(serial: u32) -> Board {
    Board { kind: "text-click", cells: Vec::new(), serial, pictures: ["w0:9", "w1:9", "w2:9", "w3:9"].map(String::from).to_vec() }
}
fn word_shown(t: &Board) -> Value {
    json!({"picture": r(819.98, 264.0, 300.03, 200.11), "image": t.pictures[0], "prompt": r(1049.0, 225.0, 72.0, 24.0),
           "glyphs": t.pictures[1..], "loaded": true, "submit": r(820.0, 473.0, 300.0, 50.0), "enabled": false,
           "refresh": r(856.0, 544.0, 25.0, 25.0), "view": {"width": 1440.0, "height": 900.0}})
}

#[test]
fn a_series_counts_its_refreshes_once_across_a_word_task_and_nine_tasks() {
    // REFRESH_MAX is the series' (word's count): a word task's refresh, then nine tasks GeeTest serves next — REFRESH_MAX
    // refreshes in all, the next unsure task handed off, one attempt.
    let p = Policy::default();
    let mut s = Solver::new();
    let word_unsure = json!({"read": "酸木包", "chars": [
        {"char": "酸", "x": 0.2, "y": 0.25, "p": 0.98, "second": 0.01}, {"char": "木", "x": 0.5, "y": 0.7, "p": 0.9, "second": 0.01},
        {"char": "包", "x": 0.8, "y": 0.3, "p": 0.004, "second": 0.01}], "latencyMs": 2100}).to_string();
    let nine_unsure = answer([0, 3, 6], UNSURE);
    let (mut now, mut pressed, mut events) = (1_000, Vec::new(), Vec::new());
    for serial in 1..=REFRESH_MAX + 1 {
        let (t, c) = if serial == 1 {
            (word_task(1), CaptchaInfo { task_type: "text-click".into(), ..gee(State::Challenge, Some(word_task(1)), false) })
        } else {
            (task(serial), gee(State::Challenge, Some(task(serial)), false))
        };
        let mut ending: Option<(u32, u64)> = None;
        let until = now + 8_000;
        while now <= until {
            if let Some((captcha, play)) = ending.take() {
                s.clicked(now, captcha, play);
            }
            let st = s.step(now, std::slice::from_ref(&c), &p, true, false);
            events.extend(st.events.iter().map(|e| serde_json::to_value(e).unwrap()));
            if let Some(l) = &st.look {
                s.looked(l.captcha, l.play, l.seq, if serial == 1 { &word_unsure } else { &nine_unsure });
            }
            if let Some(pr) = &st.probe {
                let read = if pr.script == word::SCRIPT { word_shown(&t) } else { shown(&t) };
                s.grid(&pr.frame_id, pr.play, pr.seq, &read.to_string());
            }
            for k in st.clicks {
                ending = Some((k.captcha, k.play));
                pressed.push((serial, k.aim));
            }
            now += POLL_MS;
        }
    }
    assert_eq!(pressed, (1..=REFRESH_MAX).map(|n| (n, Some("refresh"))).collect::<Vec<_>>(), "{events:?}");
    let end = events.last().unwrap();
    assert_eq!((end["event"].clone(), end["reason"].clone(), end["attempts"].clone()),
               (json!("captchaFailed"), json!("unsupported-task"), json!(1)), "{events:?}");
}

// Review of task 2 (round 1): a cover over a cell not due, a refresh under covers, the cell due covered past DRAW_MS
// (opus I-1); a probe answered late or never (Codex P1).

#[test]
fn covers_over_the_cells_not_due_hold_no_click() {
    // The look needs all nine cells uncovered; a cell's click its own only: covers over the six others after the look
    // change nothing of the three clicks, nor of their times.
    let p = Policy::default();
    let t = task(1);
    let c = gee(State::Challenge, Some(t.clone()), false);
    let sure = answer(SURE, 0.12);
    let read = |now: u64| if now >= 2_500 { covered(&t, &[0, 2, 3, 4, 7, 8]) } else { shown(&t) };
    let saw = run_probing(&mut Solver::new(), &p, (1_000, 12_000), &c, &read, &|_| Some(sure.clone()));
    let plain = run(&mut Solver::new(), &p, (1_000, 12_000), &c, &|_| Some(sure.clone()));
    assert_eq!((saw.looks.len(), aims(&saw)), (1, PICKS.to_vec()));
    assert_eq!(saw.clicks, plain.clicks, "as with no cover");
}

#[test]
fn the_refresh_is_pressed_whatever_covers_the_cells() {
    // The refresh needs its button only (the task's pictures, its centre in view): every cell covered after the look —
    // the refresh as with none.
    let p = Policy::default();
    let t = task(1);
    let c = gee(State::Challenge, Some(t.clone()), false);
    let unsure = answer([0, 3, 6], UNSURE);
    let all: Vec<usize> = (0..9).collect();
    let read = |now: u64| if now >= 2_500 { covered(&t, &all) } else { shown(&t) };
    let saw = run_probing(&mut Solver::new(), &p, (1_000, 5_500), &c, &read, &|_| Some(unsure.clone()));
    let plain = run(&mut Solver::new(), &p, (1_000, 5_500), &c, &|_| Some(unsure.clone()));
    assert_eq!(aims(&saw), [("refresh", None)]);
    assert_eq!(saw.clicks, plain.clicks, "as with no cover");
}

#[test]
fn the_refresh_is_pressed_only_while_the_box_shows_its_task() {
    // The refresh's read must still show the task — its nine cells' pictures and its icon's: another task's from after
    // the look on, or no cell (re-review of task 2, 3) — no refresh, the task handed off DRAW_MS from the refresh's time.
    let p = Policy::default();
    let t = task(1);
    let c = gee(State::Challenge, Some(t.clone()), false);
    let other = Board { pictures: vec!["1:1".into(); 2], ..task(1) };
    let mut none = shown(&t);
    none["cells"] = json!([]);
    let unsure = answer([0, 3, 6], UNSURE);
    for (what, wrong) in [("another task", shown(&other)), ("no cell", none)] {
        let read = |now: u64| if now >= 2_500 { wrong.clone() } else { shown(&t) };
        let saw = run_probing(&mut Solver::new(), &p, (1_000, 3_750 + DRAW_MS), &c, &read, &|_| Some(unsure.clone()));
        assert!(saw.clicks.is_empty(), "{what}: {:?}", saw.clicks);
        let end = saw.events.last().unwrap();
        let why = (end["event"].clone(), end["reason"].clone());
        assert_eq!(why, (json!("captchaFailed"), json!("unsupported-task")), "{what}");
    }
}

#[test]
fn the_cell_due_covered_past_draw_ms_hands_the_first_off_and_loses_a_later_one() {
    // The cell due under a cover from before its time until past DRAW_MS from it: the first (nothing pressed) hands the
    // task off then; a later one loses the move then — no click more once the cover goes, no hand-off: the series waits
    // for a late pass.
    let p = Policy::default();
    let t = task(1);
    let c = gee(State::Challenge, Some(t.clone()), false);
    let sure = answer(SURE, 0.12);
    // The first cell (1), due at 3 750.
    let read = |now: u64| if (3_000..15_000).contains(&now) { covered(&t, &[1]) } else { shown(&t) };
    let due = 3_750 + DRAW_MS;
    let mut s = Solver::new();
    let saw = run_probing(&mut s, &p, (1_000, due - 1), &c, &read, &|_| Some(sure.clone()));
    assert!(saw.clicks.is_empty() && saw.events.len() == 1, "{:?}", saw.events);
    let saw = run_probing(&mut s, &p, (due, 20_000), &c, &read, &|_| Some(sure.clone()));
    let end = saw.events.first().expect("an event");
    assert_eq!((end["event"].clone(), end["reason"].clone(), end["durationMs"].clone()),
               (json!("captchaFailed"), json!("unsupported-task"), json!(due - 1_000)));
    assert!(saw.clicks.is_empty());
    // The second (5), due at 4 500: the first's end at 4 000, GAP_MS on.
    let read = |now: u64| if (4_000..16_000).contains(&now) { covered(&t, &[5]) } else { shown(&t) };
    let saw = run_probing(&mut Solver::new(), &p, (1_000, 30_000), &c, &read, &|_| Some(sure.clone()));
    assert_eq!(aims(&saw), [PICKS[0]], "the move lost at 4 500 + DRAW_MS");
    assert_eq!(saw.events.len(), 1, "no hand-off past the first press: {:?}", saw.events);
}

/// What a play of task 1 from 1 000 to `t1` asked of the browser, its look answered `look` at once and each probe `shown`
/// at once — but the one sent at `stall`, answered at `late` (None: never), none other out meanwhile —: when each look
/// and click went out, the events, and the browser's aim at `aim` (aim_at) after each step.
struct Stalled {
    looks: Vec<u64>,
    clicks: Vec<(u64, &'static str)>,
    events: Vec<Value>,
    aims: Vec<(u64, Option<(f64, f64)>)>,
}
fn stalled(t1: u64, look: &str, stall: u64, late: Option<u64>, aim: (&str, Option<usize>)) -> Stalled {
    let p = Policy::default();
    let t = task(1);
    let c = gee(State::Challenge, Some(t.clone()), false);
    let mut s = Solver::new();
    let mut saw = Stalled { looks: Vec::new(), clicks: Vec::new(), events: Vec::new(), aims: Vec::new() };
    let (mut ending, mut held) = (None, None);
    let mut now = 1_000;
    while now <= t1 {
        if let Some((captcha, play)) = ending.take() {
            s.clicked(now, captcha, play);
        }
        let st = s.step(now, std::slice::from_ref(&c), &p, true, false);
        saw.events.extend(st.events.iter().map(|e| serde_json::to_value(e).unwrap()));
        if let Some(l) = &st.look {
            saw.looks.push(now);
            s.looked(l.captcha, l.play, l.seq, look);
        }
        if let Some(pr) = st.probe {
            if now == stall {
                held = Some(pr);
            } else {
                s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&t).to_string());
            }
        }
        if late == Some(now) {
            let pr = held.take().expect("the probe held");
            s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&t).to_string());
        }
        for k in st.clicks {
            ending = Some((k.captcha, k.play));
            saw.clicks.push((now, k.aim.unwrap_or("button")));
        }
        saw.aims.push((now, s.aim_at(1, aim.0, aim.1, Some(1))));
        now += POLL_MS;
    }
    saw
}

#[test]
fn a_read_whose_probe_went_out_past_fresh_ms_is_no_look() {
    // The first probe answered at 1 000 (the task drawn at 1 250), the second, sent at 1 250, out until 3 000: the look
    // due at 2 250 is not taken on the first's read, FRESH_MS old; nor on the late answer (its probe sent at 1 250); the
    // next probe's (sent at 3 250, answered at once) is.
    assert_eq!(FRESH_MS, 4 * POLL_MS);
    let saw = stalled(4_000, &answer(SURE, 0.12), 1_250, Some(3_000), ("image", Some(1)));
    assert_eq!(saw.looks, [3_500]);
}

#[test]
fn a_read_whose_probe_went_out_past_fresh_ms_is_no_click_nor_aim() {
    // The look at 2 250 answered at once; the probe sent at 2 500 out until 4 000: the click due at 3 750 — a cell's or
    // the refresh — is neither made nor aimed at on the read FRESH_MS old, nor on the late answer; on the next probe's
    // (sent at 4 250, answered at once) it is. Never answered: the task is handed off DRAW_MS from the click's time.
    for (look, aim, point) in [(answer(SURE, 0.12), ("image", Some(1)), at(1)),
                               (answer([0, 3, 6], UNSURE), ("refresh", None), (868.4, 556.0))] {
        let saw = stalled(5_000, &look, 2_500, Some(4_000), aim);
        assert_eq!(saw.clicks.first(), Some(&(4_500, aim.0)), "{aim:?}");
        let aimed = |t: u64| saw.aims.iter().find(|a| a.0 == t).unwrap().1;
        assert_eq!((aimed(3_750), aimed(4_000), aimed(4_250)), (None, None, Some(point)), "{aim:?}");
        let saw = stalled(3_750 + DRAW_MS, &look, 2_500, None, aim);
        let end = saw.events.last().unwrap();
        assert!(saw.clicks.is_empty(), "{aim:?}");
        assert_eq!((end["event"].clone(), end["reason"].clone(), end["durationMs"].clone()),
                   (json!("captchaFailed"), json!("unsupported-task"), json!(2_750 + DRAW_MS)), "{aim:?}");
    }
}

// Re-review of task 2: a click out while the tab is hidden, a read with too few cells.

#[test]
fn a_click_out_while_the_tab_is_hidden_is_aimed_at_on_a_fresh_read_only() {
    // The first cell's click with the browser at 3 750 (the last read's probe sent then), the tab hidden from then: the
    // series stands the play each step, no probe — the cell's aim goes once that read is FRESH_MS old.
    let p = Policy::default();
    let c = gee(State::Challenge, Some(task(1)), false);
    let mut s = Solver::new();
    run(&mut s, &p, (1_000, 3_750), &c, &|_| Some(answer(SURE, 0.12)));
    s.set_hidden(true);
    let mut aimed = Vec::new();
    for now in (4_000..=5_250).step_by(POLL_MS as usize) {
        let st = s.step(now, std::slice::from_ref(&c), &p, true, false);
        assert!(st.probe.is_none() && st.clicks.is_empty(), "{now}");
        aimed.push((now, s.aim_at(1, "image", Some(1), Some(1)).is_some()));
    }
    assert_eq!(aimed, [(4_000, true), (4_250, true), (4_500, true), (4_750, true), (5_000, false), (5_250, false)]);
}

#[test]
fn a_read_of_too_few_cells_is_no_aim() {
    // The first cell's (1) click with the browser; the next read has one cell only: no aim, and no panic.
    let p = Policy::default();
    let t = task(1);
    let c = gee(State::Challenge, Some(t.clone()), false);
    let mut s = Solver::new();
    run(&mut s, &p, (1_000, 3_750), &c, &|_| Some(answer(SURE, 0.12)));
    assert_eq!(s.aim_at(1, "image", Some(1), Some(1)), Some(at(1)));
    let st = s.step(4_000, std::slice::from_ref(&c), &p, true, false);
    let pr = st.probe.expect("the next probe");
    let mut one = shown(&t);
    one["cells"].as_array_mut().unwrap().truncate(1);
    s.grid(&pr.frame_id, pr.play, pr.seq, &one.to_string());
    assert_eq!(s.aim_at(1, "image", Some(1), Some(1)), None);
}

// Final review of 4д-2: a refresh's next task after OUTCOME_MS (I-2), the shape checked on what the look sends (M-3),
// the first click refused past UNPRESSED_MAX (M-4).

/// Task 1 unsure, its refresh's click at 3 750 and its press told at REFRESH_PRESS.
const REFRESH_PRESS: u64 = 4_000;
fn refresh_pressed(s: &mut Solver, p: &Policy) {
    let unsure = answer([0, 3, 6], UNSURE);
    let one = gee(State::Challenge, Some(task(1)), false);
    let saw = run(s, p, (1_000, REFRESH_PRESS), &one, &|_| Some(unsure.clone()));
    assert_eq!((aims(&saw), saw.clicks[0].0), (vec![("refresh", None)], REFRESH_PRESS - POLL_MS));
}

#[test]
fn a_refreshs_next_task_after_outcome_ms_is_played_while_the_box_still_shows() {
    // I-2: a refresh is no move — its next task, come OUTCOME_MS + 3 s after the press (a slow proxy) while the box
    // still shows the old one, is looked at and played in the same attempt, not left to the budget.
    let p = Policy::default();
    let mut s = Solver::new();
    refresh_pressed(&mut s, &p);
    let next = REFRESH_PRESS + OUTCOME_MS + 3_000;
    let saw = run(&mut s, &p, (REFRESH_PRESS + POLL_MS, next - POLL_MS), &gee(State::Challenge, Some(task(1)), false),
                  &|_| None);
    assert!(saw.clicks.is_empty() && saw.events.is_empty(), "{:?}", saw.events);
    let sure = answer(SURE, 0.12);
    let two = gee(State::Challenge, Some(task(2)), false);
    let saw = run(&mut s, &p, (next, next + 10_000), &two, &|_| Some(sure.clone()));
    assert!(saw.events.is_empty(), "the same attempt: {:?}", saw.events);
    assert_eq!((saw.looks.len(), aims(&saw)), (1, PICKS.to_vec()));
}

#[test]
fn a_refreshs_next_task_that_never_comes_ends_the_series_at_its_budget() {
    let p = Policy::default();
    let mut s = Solver::new();
    refresh_pressed(&mut s, &p);
    let end = 1_000 + u64::from(p.time_budget_ms);
    let saw = run(&mut s, &p, (REFRESH_PRESS + POLL_MS, end), &gee(State::Challenge, Some(task(1)), false), &|_| None);
    assert!(saw.clicks.is_empty(), "{:?}", saw.clicks);
    let end = saw.events.iter().map(|e| (e["event"].clone(), e["reason"].clone(), e["durationMs"].clone()));
    assert_eq!(end.collect::<Vec<_>>(), [(json!("captchaFailed"), json!("budget"), json!(p.time_budget_ms))]);
}

#[test]
fn the_shape_is_checked_on_the_tiles_the_look_sends() {
    // M-3: the library checks the tiles it gets — the cells on whole CSS px, the icon padded —, so the probe does too.
    // A cell of 48.5 x 39.94 is 4.99 % off GeeTest's 96:83, on whole px (49 x 40) 5.9 %; an icon of 13 x 13 at x
    // 1097.5 pads to 16 x 15, 6.7 % off square: not drawn — no look, a hand-off at DRAW_MS. The recon's geometry
    // (96 x 83.1, a 24 px icon, at a whole x or not: 26 x 26, 27 x 26) still draws.
    let t = task(1);
    let mut small = shown(&t);
    for n in 0..9 {
        small["cells"][n]["rect"] = r(820.0 + 51.0 * (n % 3) as f64, 264.0 + 43.0 * (n / 3) as f64, 48.5, 39.94);
    }
    let mut icon = shown(&t);
    icon["icon"] = r(1097.5, 225.0, 13.0, 13.0);
    for (what, v) in [("cells", &small), ("icon", &icon)] {
        assert!(!drawn(&t, &probe(v)), "{what}");
        let (p, mut s) = (Policy::default(), Solver::new());
        let c = gee(State::Challenge, Some(t.clone()), false);
        let saw = run_probing(&mut s, &p, (1_000, 1_000 + DRAW_MS), &c, &|_| v.clone(), &|_| Some(answer(SURE, 0.12)));
        assert!(saw.looks.is_empty() && saw.clicks.is_empty(), "{what}");
        let end = saw.events.last().expect("an event");
        assert_eq!((end["event"].clone(), end["reason"].clone(), end["durationMs"].clone()),
                   (json!("captchaFailed"), json!("unsupported-task"), json!(DRAW_MS)), "{what}");
    }
    assert!(drawn(&t, &probe(&shown(&t))));
    let mut half = shown(&t);
    half["icon"] = r(1097.5, 225.0, 24.0, 24.0);
    assert!(drawn(&t, &probe(&half)), "a 24 px icon at a half px");
}

#[test]
fn the_first_cells_click_or_the_refresh_refused_past_unpressed_max_hands_the_task_off() {
    // M-4: nothing pressed — the task handed off then, not left to the budget; a later cell's (the first one pressed)
    // loses the move as before: no click more, no hand-off, the series waits for a late pass.
    let p = Policy::default();
    let c = gee(State::Challenge, Some(task(1)), false);
    let refuse = |s: &mut Solver, now: u64, (captcha, play): (u32, u64), _: usize| s.unpressed(now, captcha, play);
    let max = UNPRESSED_MAX as usize + 1;
    for (what, look, aim) in [("the first cell", answer(SURE, 0.12), ("image", Some(1))),
                              ("the refresh", answer([0, 3, 6], UNSURE), ("refresh", None))] {
        let saw = run_ending(&mut Solver::new(), &p, (1_000, 15_000), &c, &|_| shown(&task(1)), &|_| Some(look.clone()),
                             &refuse);
        assert_eq!(aims(&saw), vec![aim; max], "{what}");
        let end = saw.events.last().unwrap();
        let why = (end["event"].clone(), end["reason"].clone());
        assert_eq!(why, (json!("captchaFailed"), json!("unsupported-task")), "{what}");
        assert!(end["durationMs"].as_u64().unwrap() <= saw.clicks[max - 1].0 + 2 * POLL_MS - 1_000, "{what}: at once");
    }
    let second = |s: &mut Solver, now: u64, (captcha, play): (u32, u64), n: usize| {
        if n == 1 { s.clicked(now, captcha, play) } else { s.unpressed(now, captcha, play) }
    };
    let sure = answer(SURE, 0.12);
    let saw = run_ending(&mut Solver::new(), &p, (1_000, 30_000), &c, &|_| shown(&task(1)), &|_| Some(sure.clone()),
                         &second);
    assert_eq!(aims(&saw), [vec![PICKS[0]], vec![PICKS[1]; max]].concat());
    assert_eq!(saw.events.len(), 1, "no hand-off past the first press: {:?}", saw.events);
}
