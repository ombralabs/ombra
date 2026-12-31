//! GeeTest v4's word task (plan E4e1): its /load as a task with its pictures' hashes, the word probe's check that the
//! box shows that very task, the look's request and its answer judged, and the play in a series — the characters'
//! clicks in the prompt's order and OK, GeeTest's refresh when not sure (REFRESH_MAX a series, no attempt), the word
//! model unavailable, a refusal's next task, the deadlines and a person's input — and icon, word's second mode (plan
//! 4д-3б): the look by the task's bodies, the library's answer judged, the glyphs' clicks in the prompt's order and OK.
//! Synthetic values only: the box's geometry is the recon's (qa/out/g-recon/gt4-word-1, its DOM snapshot), the paths
//! and hashes are the tests' own.

use ombra_captcha::detector::Detector;
use ombra_captcha::event::{CaptchaInfo, State};
use ombra_captcha::geetest::{read, Board};
use ombra_captcha::grid::{CLOSED_MS, POLL_MS};
use ombra_captcha::policy::Policy;
use ombra_captcha::signatures::Point;
use ombra_captcha::solver::{Solver, Step, SETTLE_MS};
use ombra_captcha::nine;
use ombra_captcha::word::{
    drawn, judge, judge_icon, Drawn, Verdict, ANSWER_MS, DRAW_MS, GAP_MS, LOOK_MS, OUTCOME_MS, P_MIN, READ_MS, REFRESH_MAX,
    SCRIPT, SEP_MIN, SUBMIT_MS, UNPRESSED_MAX,
};
use serde_json::{json, Value};

const HOST: &str = "F0";
const LOAD: &str = "https://gcaptcha4.geetest.com/load?callback=geetest_1&risk_type=word";
/// The word probe's hashes (grid::fnv, as the probe's JS has them — node, 2026-10-23) of the stand-in's paths:
/// captcha_v4/e4e1/word/stand-in/1.jpg and nerualpic/e4e1/stand-in/1-{0,1,2}.png.
const PICTURES: [&str; 4] = ["308a68e9:35", "9c49c9ef:31", "8621931c:31", "57c5baf5:31"];

fn word_load(ques: &str) -> String {
    format!(r#"geetest_1({{"status": "success", "data": {{"lot_number": "stand-in-lot", "captcha_type": "word",
        "imgs": "captcha_v4/e4e1/word/stand-in/1.jpg", "ques": {ques}, "pt": "1"}}}})"#)
}

#[test]
fn a_word_load_is_a_task_with_its_pictures_hashes_and_anything_else_is_none() {
    let three = r#"["nerualpic/e4e1/stand-in/1-0.png", "nerualpic/e4e1/stand-in/1-1.png", "nerualpic/e4e1/stand-in/1-2.png"]"#;
    let (_, _, s) = read(LOAD, &word_load(three)).expect("a /load");
    let want = Board { kind: "text-click", cells: Vec::new(), serial: 0, pictures: PICTURES.map(String::from).to_vec() };
    assert_eq!((s.kind.as_deref(), s.board), (Some("text-click"), Some(want)), "the detector numbers it");
    for ques in [r#"["a.png", "b.png"]"#, r#"["a.png", "b.png", "c.png", "d.png"]"#, r#"["a.png", 2, "c.png"]"#, "null"] {
        let (_, _, s) = read(LOAD, &word_load(ques)).expect("a /load");
        assert_eq!((s.kind.as_deref(), s.board), (Some("text-click"), None), "{ques}: no task to play");
    }
    let no_imgs = word_load(three).replace(r#""imgs": "captcha_v4/e4e1/word/stand-in/1.jpg", "#, "");
    assert_eq!(read(LOAD, &no_imgs).expect("a /load").2.board, None, "no picture named");
    // The debug log's line: the kind and the round, no board size, never a path.
    let line = Detector::builtin().response(HOST, LOAD, &word_load(three));
    let v: Value = serde_json::from_str(&line).unwrap();
    assert_eq!((v["kind"].clone(), v["board"].clone()), (json!("text-click"), Value::Null));
    assert!(!line.contains("stand-in/") && !line.contains(PICTURES[0]), "{line}");
}

/// A word task of serial `serial` (the stand-in's pictures).
fn task(serial: u32) -> Board {
    Board { kind: "text-click", cells: Vec::new(), serial, pictures: PICTURES.map(String::from).to_vec() }
}

fn r(x: f64, y: f64, w: f64, h: f64) -> Value {
    json!({"x": x, "y": y, "width": w, "height": h})
}
/// The recon's box (gt4-word-1, at (800, 204)): the picture, the prompt, OK, the refresh button.
const PIC: (f64, f64, f64, f64) = (819.98, 264.0, 300.03, 200.11);
/// The word probe's answer for `t` drawn as served in a 1440x900 viewport, OK `enabled` or not.
fn shown(t: &Board, enabled: bool) -> Value {
    json!({"picture": r(PIC.0, PIC.1, PIC.2, PIC.3), "image": t.pictures[0], "prompt": r(1049.0, 225.0, 72.0, 24.0),
           "glyphs": t.pictures[1..], "loaded": true, "submit": r(820.0, 473.0, 300.0, 50.0), "enabled": enabled,
           "refresh": r(856.0, 544.0, 25.0, 25.0), "view": {"width": 1440.0, "height": 900.0}})
}
fn probe(v: &Value) -> Drawn {
    serde_json::from_value(v.clone()).expect("a word probe's answer")
}

#[test]
fn the_word_probe_sees_the_task_drawn_only_as_served_whole_in_view() {
    let t = task(1);
    assert!(drawn(&t, &probe(&shown(&t, false))));
    let off = |f: &dyn Fn(&mut Value)| {
        let mut v = shown(&t, false);
        f(&mut v);
        drawn(&t, &probe(&v))
    };
    assert!(!off(&|v| v["image"] = json!("1234abcd:35")), "another task's picture");
    assert!(!off(&|v| v["glyphs"] = json!([PICTURES[2], PICTURES[1], PICTURES[3]])), "the prompt's glyphs in another order");
    assert!(!off(&|v| v["glyphs"] = json!(PICTURES[1..3])), "a glyph missing");
    assert!(!off(&|v| v["loaded"] = json!(false)), "a glyph not loaded yet");
    assert!(!off(&|v| v["picture"]["height"] = json!(150.0)), "not GeeTest's 3:2");
    assert!(!off(&|v| v["picture"] = r(10.0, 10.0, 120.0, 80.0)), "too small to read");
    assert!(!off(&|v| v["view"]["height"] = json!(460.0)), "the picture below the fold");
    assert!(!off(&|v| v["prompt"]["y"] = json!(2.0)), "the prompt strip out of view (its pad above the top)");
    assert!(!off(&|v| v["submit"]["y"] = json!(890.0)), "OK's centre out of view");
    assert!(!off(&|v| v["refresh"] = Value::Null), "no refresh button");
    assert!(!off(&|v| *v = json!({"picture": null, "view": {"width": 1440.0, "height": 900.0}})), "none or two boxes");
    assert!(!drawn(&Board { pictures: Vec::new(), ..t.clone() }, &probe(&shown(&t, false))), "a board's task: none");
    assert!(serde_json::from_str::<Drawn>(r#"{"error": "probe: no result"}"#).is_err(), "an error reply is no read");
    assert!(SCRIPT.contains(".geetest_ques_tips") && SCRIPT.contains("geetest_disable"));
}

/// A look's answer: the prompt read and its three characters (x, y, p).
fn answer(read: &str, chars: [(f64, f64, f64); 3]) -> String {
    let c: Vec<Value> = read.chars().zip(chars).map(|(ch, (x, y, p))| {
        json!({"char": ch.to_string(), "x": x, "y": y, "p": p, "second": 0.01})
    }).collect();
    json!({"read": read, "chars": c, "latencyMs": 2100}).to_string()
}
const POINTS: [(f64, f64, f64); 3] = [(0.2, 0.25, 0.98), (0.5, 0.7, 0.9), (0.8, 0.3, 0.12)];

#[test]
fn a_look_is_sure_only_on_three_characters_read_each_at_p_min_within_the_picture_and_apart() {
    let sure = Verdict::Sure([(0.2, 0.25), (0.5, 0.7), (0.8, 0.3)]);
    assert_eq!(judge(&answer("酸木瓜", POINTS)), sure);
    let low = [POINTS[0], POINTS[1], (0.8, 0.3, P_MIN - 1e-4)];
    assert_eq!(judge(&answer("酸木瓜", low)), Verdict::Unsure, "a character under P_MIN");
    assert_eq!(judge(&answer("酸木瓜", [POINTS[0], POINTS[1], (0.8, 0.3, P_MIN)])), Verdict::Sure([(0.2, 0.25), (0.5, 0.7), (0.8, 0.3)]));
    let near = |dx: f64| [POINTS[0], (0.2 + dx / 300.0, 0.25, 0.9), POINTS[2]];
    assert_eq!(judge(&answer("酸木瓜", near(SEP_MIN - 0.5))), Verdict::Unsure, "two points under SEP_MIN apart");
    assert!(matches!(judge(&answer("酸木瓜", near(SEP_MIN + 0.5))), Verdict::Sure(_)));
    assert_eq!(judge(&answer("酸木瓜", [(1.2, 0.25, 0.98), POINTS[1], POINTS[2]])), Verdict::Unsure, "off the picture");
    let two = json!({"read": "酸木", "chars": [], "latencyMs": 900}).to_string();
    assert_eq!(judge(&two), Verdict::Unsure, "the prompt read as two characters: none found");
    let four = answer("酸木瓜", POINTS).replace(r#""read":"酸木瓜""#, r#""read":"酸木瓜糕""#);
    assert_eq!(judge(&four), Verdict::Unsure, "read as four");
    assert_eq!(judge(r#"{"error": "capture failed: 3"}"#), Verdict::Unsure, "a failed look");
    assert_eq!(judge("not json"), Verdict::Unsure);
    assert_eq!(judge(r#"{"unavailable": "word.json: No such file or directory"}"#), Verdict::Unavailable);
}

/// A GeeTest v4 captcha in `state`, its word task `board` (its kind the board's, else text-click) and, for a button
/// widget (`button`: float), the button's click point; bind has none.
fn gee(state: State, board: Option<Board>, button: bool) -> CaptchaInfo {
    CaptchaInfo {
        id: 1,
        frame_id: HOST.into(),
        vendor: "geetest".into(),
        variant: "v4".into(),
        task_type: board.as_ref().map_or("text-click", |b| b.kind).into(),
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
/// each word probe answered `shown(task, OK enabled once three characters were clicked)`, each look with `look(t)`,
/// each click ended (`clicked`) at the next step — or not at all (`unanswered`) for the looks.
struct Saw {
    events: Vec<Value>,
    /// (when, the look's rect and request)
    looks: Vec<(u64, Value)>,
    clicks: Vec<Clicked>,
}
fn run(s: &mut Solver, p: &Policy, range: (u64, u64), c: &CaptchaInfo, look: &dyn Fn(u64) -> Option<String>) -> Saw {
    run_showing(s, p, range, c, &c.board.clone().expect("a word task"), look)
}
/// As `run`, the box showing task `t` whatever the captcha's.
fn run_showing(s: &mut Solver, p: &Policy, range: (u64, u64), c: &CaptchaInfo, t: &Board,
               look: &dyn Fn(u64) -> Option<String>) -> Saw {
    run_with(s, p, range, c, &|_, chars| shown(t, chars >= 3), look)
}
/// As `run`, each word probe asked at `now` answered `show(now, the characters clicked so far)`.
fn run_with(s: &mut Solver, p: &Policy, range: (u64, u64), c: &CaptchaInfo, show: &dyn Fn(u64, usize) -> Value,
            look: &dyn Fn(u64) -> Option<String>) -> Saw {
    run_ending(s, p, range, c, show, look, &|s, now, (captcha, play), _| s.clicked(now, captcha, play))
}
/// As `run_with`, each click's end told at the next step by `end(s, now, (captcha, play), the clicks so far)`.
type End<'a> = &'a dyn Fn(&mut Solver, u64, (u32, u64), usize);
fn run_ending(s: &mut Solver, p: &Policy, (t0, t1): (u64, u64), c: &CaptchaInfo, show: &dyn Fn(u64, usize) -> Value,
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
            assert_eq!((pr.frame_id.as_str(), pr.script), (HOST, SCRIPT), "the word probe, in the host frame");
            let chars = saw.clicks.iter().filter(|k| k.1 == "char").count();
            s.grid(&pr.frame_id, pr.play, pr.seq, &show(now, chars).to_string());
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
fn events(saw: &Saw) -> Vec<Value> {
    saw.events.iter().map(|e| e["event"].clone()).collect()
}
/// The series' end in `saw`'s first event: (event, reason, its time from the series' start).
fn failed(saw: &Saw) -> (Value, Value, Value) {
    let e = saw.events.first().expect("an event");
    (e["event"].clone(), e["reason"].clone(), e["durationMs"].clone())
}
/// The last step on the POLL_MS grid from 1 000 before `due`: its probe is the one the step at `due` - 1 or `due` reads.
fn before(due: u64) -> u64 {
    due - 1 - (due - 1 - 1_000) % POLL_MS
}
/// Character k's point on the recon's picture.
fn at(k: usize) -> (f64, f64) {
    (PIC.0 + POINTS[k].0 * PIC.2, PIC.1 + POINTS[k].1 * PIC.3)
}

#[test]
fn a_float_word_task_is_looked_at_once_drawn_its_characters_clicked_in_the_prompts_order_then_ok() {
    // Plan E4e1: the button's click (behavioral) brings the box with /load's word task; the local model's strategy on
    // the same attempt; the probe shows the task drawn; LOOK_MS on, one look — one capture of the picture (on whole CSS
    // px) and the prompt strip (its box and PROMPT_PAD, whole px) —; the sure answer's points clicked in the prompt's
    // order, the first READ_MS after the task was drawn, GAP_MS between; OK once enabled, SUBMIT_MS after the third;
    // GeeTest's pass.
    let p = Policy::default();
    let t = task(1);
    let mut s = Solver::new();
    let ready = gee(State::Ready, Some(t.clone()), true);
    assert_eq!(names(&s.step(0, std::slice::from_ref(&ready), &p, true, false)), ["captchaSolving"]);
    let st = s.step(SETTLE_MS, std::slice::from_ref(&ready), &p, true, false);
    assert_eq!((st.clicks.len(), st.clicks[0].aim), (1, None), "the button");
    s.clicked(3_000, 1, st.clicks[0].play);
    let sure = answer("酸木瓜", POINTS);
    let saw = run(&mut s, &p, (4_000, 12_000), &gee(State::Challenge, Some(t.clone()), true), &|_| Some(sure.clone()));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("local-model"), json!(1))]);
    assert_eq!(saw.looks.len(), 1);
    let (t_look, look) = &saw.looks[0];
    assert_eq!(*t_look, 4_250 + LOOK_MS, "drawn at 4 250 (the first probe's answer), LOOK_MS on");
    assert_eq!(look["rect"], r(820.0, 221.0, 305.0, 243.0), "the union of the picture and the prompt strip");
    assert_eq!(look["request"], json!({"word": {}, "tiles": [[0.0, 43.0, 300.0, 200.0], [225.0, 0.0, 80.0, 32.0]]}));
    assert_eq!(aims(&saw), [("char", Some(0)), ("char", Some(1)), ("char", Some(2)), ("submit", None)]);
    assert_eq!(saw.clicks.iter().take(3).map(|k| k.3).collect::<Vec<_>>(), [at(0), at(1), at(2)]);
    assert_eq!(saw.clicks[3].3, (970.0, 498.0), "OK's centre");
    let ts: Vec<u64> = saw.clicks.iter().map(|k| k.0).collect();
    assert!(ts[0] >= 4_250 + READ_MS, "READ_MS after the task was drawn: {ts:?}");
    assert!(ts[1] >= ts[0] + POLL_MS + GAP_MS && ts[2] >= ts[1] + POLL_MS + GAP_MS, "GAP_MS between: {ts:?}");
    assert!(ts[3] >= ts[2] + POLL_MS + SUBMIT_MS, "OK SUBMIT_MS after the third: {ts:?}");
    let st = s.step(12_250, &[gee(State::Solved, Some(t), true)], &p, true, false);
    assert_eq!(names(&st), ["captchaSolved"]);
    let e = serde_json::to_value(&st.events[0]).unwrap();
    assert_eq!((e["strategy"].clone(), e["attempts"].clone()), (json!("local-model"), json!(1)));
}

#[test]
fn each_click_is_aimed_at_its_own_target_only_while_it_is_the_one_due() {
    // The browser asks Solver::aim on the hand's way (C129): a character's point only while it is the one due, OK only
    // once due and enabled, nothing of another task (the detector's serial, aim_at).
    let p = Policy::default();
    let t = task(1);
    let mut s = Solver::new();
    let c = gee(State::Challenge, Some(t.clone()), false);
    let sure = answer("酸木瓜", POINTS);
    let mut clicks = Vec::new();
    let mut enabled = false;
    let mut now = 1_000;
    while now <= 12_000 {
        let st = s.step(now, std::slice::from_ref(&c), &p, true, false);
        if let Some(l) = &st.look {
            s.looked(l.captcha, l.play, l.seq, &sure);
        }
        if let Some(pr) = &st.probe {
            s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&t, enabled).to_string());
        }
        for k in st.clicks {
            match (k.aim, k.tile) {
                (Some("char"), Some(0)) => {
                    assert_eq!(s.aim_at(1, "char", Some(0), Some(1)), Some(at(0)));
                    assert_eq!(s.aim_at(1, "char", Some(1), Some(1)), None, "the second is not due yet");
                    assert_eq!(s.aim_at(1, "submit", None, Some(1)), None);
                    assert_eq!(s.aim_at(1, "refresh", None, Some(1)), None);
                    assert_eq!(s.aim_at(1, "char", Some(0), Some(2)), None, "the detector's task is another");
                }
                (Some("char"), Some(2)) => {
                    s.clicked(now + 100, k.captcha, k.play);
                    // OK due, not enabled: no click, no aim, until a probe shows it enabled.
                    let mut t2 = now + POLL_MS;
                    while t2 < now + 3_000 {
                        let st = s.step(t2, std::slice::from_ref(&c), &p, true, false);
                        assert!(st.clicks.is_empty(), "OK not enabled");
                        if let Some(pr) = &st.probe {
                            s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&t, false).to_string());
                        }
                        t2 += POLL_MS;
                    }
                    assert_eq!(s.aim_at(1, "submit", None, Some(1)), None, "OK not enabled");
                    enabled = true;
                    now = t2;
                    clicks.push(k.tile);
                    continue;
                }
                _ => {}
            }
            clicks.push(k.tile);
            if k.aim == Some("submit") {
                assert_eq!(s.aim_at(1, "submit", None, Some(1)), Some((970.0, 498.0)));
            }
            s.clicked(now + 100, k.captcha, k.play);
        }
        now += POLL_MS;
    }
    assert_eq!(clicks, [Some(0), Some(1), Some(2), None]);
}

#[test]
fn a_look_not_sure_presses_refresh_and_geetests_next_task_is_played_in_the_same_attempt() {
    // Plan E4e1, design 3: a character under P_MIN — GeeTest's refresh (aim "refresh"), no click on the picture; the
    // next /load (a new serial, no refusal) is looked at and played in the same attempt, no new captchaSolving.
    let p = Policy::default();
    let mut s = Solver::new();
    let c1 = gee(State::Challenge, Some(task(1)), false);
    let unsure = answer("酸木包", [POINTS[0], POINTS[1], (0.8, 0.3, 0.004)]);
    let saw = run(&mut s, &p, (1_000, 5_500), &c1, &|_| Some(unsure.clone()));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("local-model"), json!(1))]);
    assert_eq!(aims(&saw), [("refresh", None)]);
    assert_eq!(saw.clicks[0].3, (868.5, 556.5), "the refresh button's centre");
    assert!(saw.clicks[0].0 >= 1_250 + READ_MS, "a person's read first");
    let c2 = gee(State::Challenge, Some(task(2)), false);
    let sure = answer("酸木瓜", POINTS);
    let saw = run(&mut s, &p, (5_750, 13_000), &c2, &|_| Some(sure.clone()));
    assert!(saw.events.is_empty(), "the same attempt: {:?}", saw.events);
    assert_eq!(aims(&saw), [("char", Some(0)), ("char", Some(1)), ("char", Some(2)), ("submit", None)]);
    let st = s.step(13_250, &[gee(State::Solved, Some(task(2)), false)], &p, true, false);
    assert_eq!(serde_json::to_value(&st.events[0]).unwrap()["attempts"], json!(1));
}

#[test]
fn after_refresh_max_refreshes_the_series_hands_the_task_off_with_no_click_on_the_picture() {
    // REFRESH_MAX a series (C117's reload has none but the budget; design 3): unsure task after task — REFRESH_MAX
    // refreshes, then unsupported-task, one attempt, never a click on a picture.
    let p = Policy::default();
    let mut s = Solver::new();
    let unsure = answer("酸木包", [POINTS[0], POINTS[1], (0.8, 0.3, 0.004)]);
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
fn a_refresh_whose_next_task_comes_before_its_clicks_end_still_counts() {
    // GeeTest's refresh answers fast: its /load may come before the browser tells the refresh click's end — the press is
    // out all the same, the next task is the series' refresh (REFRESH_MAX holds), never an attempt.
    let p = Policy::default();
    let mut s = Solver::new();
    let unsure = answer("酸木包", [POINTS[0], POINTS[1], (0.8, 0.3, 0.004)]);
    let (mut now, mut refreshes, mut events) = (1_000, 0, Vec::new());
    for serial in 1..=REFRESH_MAX + 1 {
        let c = gee(State::Challenge, Some(task(serial)), false);
        let until = now + 6_000;
        while now <= until {
            let st = s.step(now, std::slice::from_ref(&c), &p, true, false);
            events.extend(st.events.iter().map(|e| serde_json::to_value(e).unwrap()));
            if let Some(l) = &st.look {
                s.looked(l.captcha, l.play, l.seq, &unsure);
            }
            if let Some(pr) = &st.probe {
                s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&task(serial), false).to_string());
            }
            now += POLL_MS;
            if st.clicks.iter().any(|k| k.aim == Some("refresh")) {
                refreshes += 1;
                break; // the click's end never told: the next task comes first
            }
        }
    }
    assert_eq!(refreshes, REFRESH_MAX);
    let end = events.last().unwrap();
    assert_eq!((end["event"].clone(), end["reason"].clone(), end["attempts"].clone()),
               (json!("captchaFailed"), json!("unsupported-task"), json!(1)), "{events:?}");
}

#[test]
fn a_refresh_under_way_when_the_box_closes_still_counts_once() {
    // E4e1's Codex plan review 3: the box closes while the refresh click is with the browser (its end never told),
    // GeeTest's next task comes at once — the refresh is latched across the close: counted once, REFRESH_MAX holds over
    // repeated races, the next unsure task is handed off, no attempt spent.
    let p = Policy::default();
    let mut s = Solver::new();
    let unsure = answer("酸木包", [POINTS[0], POINTS[1], (0.8, 0.3, 0.004)]);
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
                s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&task(serial), false).to_string());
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
fn a_refresh_the_browser_tells_never_pressed_is_no_refresh_of_the_series() {
    // Codex plan review E4e2 4 (word's too): the refresh's click ended unpressed, or called off by a person's input
    // before its press — GeeTest's next task, come by itself, is no refresh of the series: REFRESH_MAX of them are still
    // pressed after it. One pressed counts.
    let p = Policy::default();
    let unsure = answer("酸木包", [POINTS[0], POINTS[1], (0.8, 0.3, 0.004)]);
    let after = |first: &dyn Fn(&mut Solver, u64, u64)| -> usize {
        let mut s = Solver::new();
        let one = gee(State::Challenge, Some(task(1)), false);
        let mut now = 1_000;
        loop {
            let st = s.step(now, std::slice::from_ref(&one), &p, true, false);
            if let Some(l) = &st.look {
                s.looked(l.captcha, l.play, l.seq, &unsure);
            }
            if let Some(pr) = &st.probe {
                s.grid(&pr.frame_id, pr.play, pr.seq, &shown(&task(1), false).to_string());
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
            let saw = run(&mut s, &p, (now, now + 8_000), &gee(State::Challenge, Some(task(serial)), false), &|_| Some(unsure.clone()));
            pressed += aims(&saw).iter().filter(|a| a.0 == "refresh").count();
            now += 8_000;
            if saw.events.iter().any(|e| e["event"] == json!("captchaFailed")) {
                break;
            }
        }
        pressed
    };
    let max = REFRESH_MAX as usize;
    assert_eq!(after(&|s, now, play| s.unpressed(now, 1, play)), max, "unpressed");
    assert_eq!(after(&|s, now, _| s.input(now, true)), max, "called off");
    assert_eq!(after(&|s, now, play| s.clicked(now, 1, play)), max - 1, "pressed");
}

#[test]
fn a_refresh_whose_box_stays_closed_past_closed_ms_keeps_its_attempt_until_outcome_ms() {
    // Review of task 2, Codex 1: the refresh out, the box closed longer than CLOSED_MS (bind: no button; float: the
    // button's) — GeeTest's next task within OUTCOME_MS of the refresh is the same attempt, maxAttempts 1 plays it; past
    // OUTCOME_MS, or the refresh refused before its press, the close's next attempt as ever (none left here).
    let p = Policy::parse(r#"{"maxAttempts": 1}"#).unwrap();
    let unsure = answer("酸木包", [POINTS[0], POINTS[1], (0.8, 0.3, 0.004)]);
    let sure = answer("酸木瓜", POINTS);
    for button in [false, true] {
        for (closed, refused, played) in [(CLOSED_MS + 1_000, false, true), (OUTCOME_MS + 500, false, false),
                                          (CLOSED_MS + 1_000, true, false)] {
            let what = format!("button {button}, closed {closed} ms, refused {refused}");
            let mut s = Solver::new();
            let c1 = gee(State::Challenge, Some(task(1)), button);
            let saw = run(&mut s, &p, (1_000, 3_750), &c1, &|_| Some(unsure.clone()));
            assert_eq!((aims(&saw), saw.clicks[0].0), (vec![("refresh", None)], 3_750), "{what}");
            let play = saw.looks[0].1["play"].as_u64().unwrap();
            if refused {
                s.unpressed(3_900, 1, play);
            } else {
                s.clicked(3_900, 1, play);
            }
            let saw = run(&mut s, &p, (4_000, 4_000 + closed), &gee(State::Ready, Some(task(1)), button), &|_| None);
            assert!(saw.events.is_empty() && saw.clicks.is_empty(), "{what}: {:?}", saw.events);
            let t0 = 4_000 + closed + POLL_MS;
            let saw = run(&mut s, &p, (t0, t0 + 10_000), &gee(State::Challenge, Some(task(2)), button), &|_| Some(sure.clone()));
            if played {
                assert!(saw.events.is_empty(), "{what}: the same attempt: {:?}", saw.events);
                assert_eq!(aims(&saw), [("char", Some(0)), ("char", Some(1)), ("char", Some(2)), ("submit", None)], "{what}");
            } else {
                assert!(saw.clicks.is_empty(), "{what}: no attempt left");
            }
        }
    }
    // Float, no next task: the button's next attempt once OUTCOME_MS passed since the refresh's end, not before.
    let p = Policy::parse(r#"{"maxAttempts": 2}"#).unwrap();
    let mut s = Solver::new();
    let saw = run(&mut s, &p, (1_000, 3_750), &gee(State::Challenge, Some(task(1)), true), &|_| Some(unsure.clone()));
    s.clicked(3_900, 1, saw.looks[0].1["play"].as_u64().unwrap());
    let closed = gee(State::Ready, Some(task(1)), true);
    let saw = run(&mut s, &p, (4_000, 3_900 + OUTCOME_MS - 1), &closed, &|_| None);
    assert!(saw.events.is_empty(), "the refresh's next task awaited: {:?}", saw.events);
    let saw = run(&mut s, &p, (3_900 + OUTCOME_MS + 100, 3_900 + OUTCOME_MS + 100), &closed, &|_| None);
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("behavioral"), json!(2))]);
}

#[test]
fn the_word_model_unavailable_fails_the_series_model_unavailable_with_no_click() {
    let p = Policy::default();
    let mut s = Solver::new();
    let none = r#"{"unavailable": "word.json: No such file or directory"}"#;
    let saw = run(&mut s, &p, (1_000, 4_000), &gee(State::Challenge, Some(task(1)), false), &|_| Some(none.into()));
    assert!(saw.clicks.is_empty());
    let end = saw.events.last().unwrap();
    assert_eq!((end["event"].clone(), end["reason"].clone()), (json!("captchaFailed"), json!("model-unavailable")));
}

#[test]
fn a_refused_submission_and_geetests_next_task_are_the_next_attempt() {
    // GeeTest's refusal (rejections + 1) brings its next task by itself (design: the board's and slider's rule).
    let p = Policy::default();
    let mut s = Solver::new();
    let sure = answer("酸木瓜", POINTS);
    let c1 = gee(State::Challenge, Some(task(1)), false);
    assert_eq!(run(&mut s, &p, (1_000, 8_000), &c1, &|_| Some(sure.clone())).clicks.len(), 4);
    let c2 = CaptchaInfo { rejections: 1, ..gee(State::Challenge, Some(task(2)), false) };
    let saw = run(&mut s, &p, (8_250, 16_000), &c2, &|_| Some(sure.clone()));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("local-model"), json!(2))]);
    assert_eq!(aims(&saw), [("char", Some(0)), ("char", Some(1)), ("char", Some(2)), ("submit", None)]);
}

#[test]
fn a_task_not_drawn_as_served_is_never_looked_at_and_is_handed_off_at_draw_ms() {
    // The box shows another task's picture (a /load not seen, a redraw not done): no look, no click; DRAW_MS.
    let p = Policy::default();
    let mut s = Solver::new();
    let c = gee(State::Challenge, Some(task(2)), false);
    let other = Board { pictures: vec!["1:1".into(); 4], ..task(1) };
    let sure = answer("酸木瓜", POINTS);
    let saw = run_showing(&mut s, &p, (1_000, 1_000 + DRAW_MS - 1), &c, &other, &|_| Some(sure.clone()));
    assert!(saw.looks.is_empty() && saw.clicks.is_empty());
    assert_eq!(events(&saw), [json!("captchaSolving")], "not before DRAW_MS");
    let saw = run_showing(&mut s, &p, (1_000 + DRAW_MS, 1_000 + DRAW_MS), &c, &other, &|_| Some(sure.clone()));
    assert!(saw.looks.is_empty() && saw.clicks.is_empty());
    assert_eq!(failed(&saw), (json!("captchaFailed"), json!("unsupported-task"), json!(DRAW_MS)), "at DRAW_MS");
}

#[test]
fn a_look_never_answered_is_handed_off_at_answer_ms() {
    // The look at 2 250 (drawn at 1 250, LOOK_MS on): its answer awaited ANSWER_MS, not less.
    let p = Policy::default();
    let mut s = Solver::new();
    let c = gee(State::Challenge, Some(task(1)), false);
    let due = 2_250 + ANSWER_MS;
    let saw = run(&mut s, &p, (1_000, due - 1), &c, &|_| None);
    assert_eq!((saw.looks.len(), saw.looks[0].0, saw.clicks.len()), (1, 2_250, 0));
    assert_eq!(events(&saw), [json!("captchaSolving")], "not before ANSWER_MS");
    let saw = run(&mut s, &p, (due, due), &c, &|_| None);
    assert_eq!(failed(&saw), (json!("captchaFailed"), json!("unsupported-task"), json!(due - 1_000)), "at ANSWER_MS");
}

#[test]
fn a_looks_answer_is_played_only_when_a_step_takes_it_within_answer_ms() {
    // Review of task 2, Codex 2: the answer that comes after the last step before ANSWER_MS is no answer — the step at
    // ANSWER_MS hands the task off, no click; one a step takes before it is played.
    let p = Policy::default();
    let sure = answer("酸木瓜", POINTS);
    let c = gee(State::Challenge, Some(task(1)), false);
    let due = 2_250 + ANSWER_MS;
    for (answered, played) in [(due - 2 * POLL_MS, true), (due - POLL_MS, false)] {
        let mut s = Solver::new();
        let saw = run(&mut s, &p, (1_000, answered), &c, &|_| None);
        let l = &saw.looks[0].1;
        s.looked(1, l["play"].as_u64().unwrap(), l["seq"].as_u64().unwrap() as u32, &sure);
        let saw = run(&mut s, &p, (answered + POLL_MS, answered + 8_000), &c, &|_| None);
        if played {
            assert!(saw.events.is_empty(), "{answered}: {:?}", saw.events);
            assert_eq!(aims(&saw), [("char", Some(0)), ("char", Some(1)), ("char", Some(2)), ("submit", None)]);
        } else {
            assert!(saw.clicks.is_empty(), "{answered}: a late answer, no click");
            assert_eq!(failed(&saw), (json!("captchaFailed"), json!("unsupported-task"), json!(due - 1_000)));
        }
    }
}

#[test]
fn the_look_and_ok_are_due_until_draw_ms_and_not_at_it() {
    // Review of task 2, Codex 3: each deadline first. The task drawn again by the step 1 ms before the look's DRAW_MS is
    // looked at, at DRAW_MS it is handed off; OK shown enabled by the step 1 ms before its DRAW_MS is pressed, at it the
    // move is lost (no OK after it).
    let p = Policy::default();
    let t = task(1);
    let c = gee(State::Challenge, Some(t.clone()), false);
    let other = Board { pictures: vec!["1:1".into(); 4], ..task(1) };
    // The look: drawn at 1 250 (LOOK_MS on), another task's picture after, the task again from the probe before `due`.
    let due = 1_250 + LOOK_MS + DRAW_MS;
    let back = before(due);
    let show = |now: u64, _: usize| if now == 1_000 || now >= back { shown(&t, false) } else { shown(&other, false) };
    for (step, looked) in [(due - 1, true), (due, false)] {
        let mut s = Solver::new();
        let saw = run_with(&mut s, &p, (1_000, back), &c, &show, &|_| None);
        assert!(saw.looks.is_empty() && events(&saw) == [json!("captchaSolving")], "{step}");
        let saw = run_with(&mut s, &p, (step, step), &c, &show, &|_| None);
        assert_eq!((saw.looks.len(), saw.events.len()), if looked { (1, 0) } else { (0, 1) }, "{step}: {:?}", saw.events);
    }
    // OK: due SUBMIT_MS after the third character's click ended (told at the next step), DRAW_MS on.
    let sure = answer("酸木瓜", POINTS);
    let mut s = Solver::new();
    let saw = run_with(&mut s, &p, (1_000, 8_000), &c, &|_, _| shown(&t, false), &|_| Some(sure.clone()));
    assert_eq!(aims(&saw), [("char", Some(0)), ("char", Some(1)), ("char", Some(2))], "OK never enabled");
    let due = saw.clicks[2].0 + POLL_MS + SUBMIT_MS + DRAW_MS;
    let back = before(due);
    let show = |now: u64, chars: usize| shown(&t, chars >= 3 && now >= back);
    for (step, pressed) in [(due - 1, true), (due, false)] {
        let mut s = Solver::new();
        let saw = run_with(&mut s, &p, (1_000, back), &c, &show, &|_| Some(sure.clone()));
        assert_eq!(aims(&saw).len(), 3, "{step}");
        let saw = run_with(&mut s, &p, (step, step), &c, &show, &|_| None);
        assert_eq!(aims(&saw), if pressed { vec![("submit", None)] } else { vec![] }, "{step}");
        if !pressed {
            assert!(run_with(&mut s, &p, (due + POLL_MS, due + 3_000), &c, &show, &|_| None).clicks.is_empty(), "lost");
        }
    }
}

#[test]
fn a_persons_input_before_the_first_press_looks_afresh_and_past_it_loses_the_move() {
    let p = Policy::default();
    let sure = answer("酸木瓜", POINTS);
    // Before the first press: the task is looked at afresh after the pause (its look again).
    let mut s = Solver::new();
    let c = gee(State::Challenge, Some(task(1)), false);
    let saw = run(&mut s, &p, (1_000, 2_500), &c, &|_| None);
    assert_eq!(saw.looks.len(), 1, "a look out, not answered yet");
    s.input(2_600, false);
    let saw = run(&mut s, &p, (2_750 + p.manual_resume_ms as u64, 12_000), &c, &|_| Some(sure.clone()));
    assert_eq!(saw.looks.len(), 1, "looked at afresh");
    assert_eq!(aims(&saw).len(), 4);
    // Past the first press: no click more on this task.
    let mut s = Solver::new();
    let saw = run(&mut s, &p, (1_000, 4_000), &c, &|_| Some(sure.clone()));
    assert_eq!(aims(&saw), [("char", Some(0))]);
    s.input(4_100, false);
    let saw = run(&mut s, &p, (4_250 + p.manual_resume_ms as u64, 4_250 + p.manual_resume_ms as u64 + OUTCOME_MS + 1_000), &c,
                  &|_| Some(sure.clone()));
    assert!(saw.clicks.is_empty() && saw.events.is_empty(), "the move lost, the series waits for a late pass");
}

#[test]
fn types_without_text_click_hand_the_word_task_off_at_once() {
    let p = Policy::parse(r#"{"types": ["slider", "icon-swap"]}"#).unwrap();
    let mut s = Solver::new();
    let st = s.step(1_000, &[gee(State::Ready, Some(task(1)), true)], &p, true, false);
    assert!(st.events.is_empty(), "no series on a button whose kind the types leave out");
    let p = Policy::parse(r#"{"types": ["checkbox", "slider"]}"#).unwrap();
    let mut s = Solver::new();
    let saw = run(&mut s, &p, (1_000, 3_000), &gee(State::Challenge, Some(task(1)), false), &|_| None);
    assert!(saw.looks.is_empty() && saw.clicks.is_empty() && saw.events.is_empty(), "nothing started: {:?}", saw.events);
}

// Final review of 4д-2: a refresh's next task after OUTCOME_MS (I-2), the first click refused past UNPRESSED_MAX (M-4).

/// Task 1 unsure, its refresh's click at 3 750 and its press told at REFRESH_PRESS.
const REFRESH_PRESS: u64 = 4_000;
fn refresh_pressed(s: &mut Solver, p: &Policy) {
    let unsure = answer("酸木包", [POINTS[0], POINTS[1], (0.8, 0.3, 0.004)]);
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
    let sure = answer("酸木瓜", POINTS);
    let two = gee(State::Challenge, Some(task(2)), false);
    let saw = run(&mut s, &p, (next, next + 10_000), &two, &|_| Some(sure.clone()));
    assert!(saw.events.is_empty(), "the same attempt: {:?}", saw.events);
    let all = vec![("char", Some(0)), ("char", Some(1)), ("char", Some(2)), ("submit", None)];
    assert_eq!((saw.looks.len(), aims(&saw)), (1, all));
}

#[test]
fn a_refreshs_next_task_that_never_comes_ends_the_series_at_its_budget() {
    let p = Policy::default();
    let mut s = Solver::new();
    refresh_pressed(&mut s, &p);
    let end = 1_000 + u64::from(p.time_budget_ms);
    let saw = run(&mut s, &p, (REFRESH_PRESS + POLL_MS, end), &gee(State::Challenge, Some(task(1)), false), &|_| None);
    assert!(saw.clicks.is_empty(), "{:?}", saw.clicks);
    let end = (json!("captchaFailed"), json!("budget"), json!(p.time_budget_ms));
    assert_eq!((saw.events.len(), failed(&saw)), (1, end));
}

#[test]
fn the_first_characters_click_or_the_refresh_refused_past_unpressed_max_hands_the_task_off() {
    // M-4: nothing pressed — the task handed off then, not left to the budget; a later character's (the first one
    // pressed) loses the move as before: no click more, no hand-off, the series waits for a late pass.
    let p = Policy::default();
    let c = gee(State::Challenge, Some(task(1)), false);
    let show = |_: u64, _: usize| shown(&task(1), false);
    let refuse = |s: &mut Solver, now: u64, (captcha, play): (u32, u64), _: usize| s.unpressed(now, captcha, play);
    let max = UNPRESSED_MAX as usize + 1;
    let unsure = answer("酸木包", [POINTS[0], POINTS[1], (0.8, 0.3, 0.004)]);
    for (what, look, aim) in [("the first character", answer("酸木瓜", POINTS), ("char", Some(0))),
                              ("the refresh", unsure, ("refresh", None))] {
        let saw = run_ending(&mut Solver::new(), &p, (1_000, 15_000), &c, &show, &|_| Some(look.clone()), &refuse);
        assert_eq!(aims(&saw), vec![aim; max], "{what}");
        let end = saw.events.last().unwrap();
        let why = (end["event"].clone(), end["reason"].clone());
        assert_eq!(why, (json!("captchaFailed"), json!("unsupported-task")), "{what}");
        assert!(end["durationMs"].as_u64().unwrap() <= saw.clicks[max - 1].0 + 2 * POLL_MS - 1_000, "{what}: at once");
    }
    let second = |s: &mut Solver, now: u64, (captcha, play): (u32, u64), n: usize| {
        if n == 1 { s.clicked(now, captcha, play) } else { s.unpressed(now, captcha, play) }
    };
    let saw = run_ending(&mut Solver::new(), &p, (1_000, 30_000), &c, &show, &|_| Some(answer("酸木瓜", POINTS)), &second);
    assert_eq!(aims(&saw), [vec![("char", Some(0))], vec![("char", Some(1)); max]].concat());
    assert_eq!(saw.events.len(), 1, "no hand-off past the first press: {:?}", saw.events);
}

// Plan 4д-3б: icon, word's second mode — word's box, probe, timers and refresh; the look by the task's bodies (its
// serial: the glue hands the library the task's four bodies), the icon library's answer judged.

/// An icon task of serial `serial` (word's box; the tests' own hashes).
fn icon_task(serial: u32) -> Board {
    Board { kind: "icon-click", cells: Vec::new(), serial, pictures: ["i0:9", "i1:9", "i2:9", "i3:9"].map(String::from).to_vec() }
}
/// The icon library's answer (crates/ombra-grid: ombra_grid_icon): sure with its points (fractions of the picture, in
/// the prompt's order), or not sure — no points.
fn icon_answer(sure: bool, points: [(f64, f64); 3]) -> String {
    let a = if sure {
        json!({"sure": true, "points": points.map(|(x, y)| [x, y]), "why": null, "margin": 0.31, "low": 0.62, "ms": 64})
    } else {
        json!({"sure": false, "why": "margin", "margin": 0.12, "low": 0.62, "ms": 64})
    };
    a.to_string()
}
const ICON_POINTS: [(f64, f64); 3] = [(0.2, 0.25), (0.5, 0.7), (0.8, 0.3)];

#[test]
fn an_icon_task_is_looked_at_once_drawn_by_its_bodies_its_glyphs_clicked_in_the_prompts_order_then_ok() {
    // Word's play: drawn at 1 250, LOOK_MS on one look — word's capture (the glue's unchanged) with the key `icon` and
    // the task's serial (the glue looks by its bodies) —; the sure answer's points clicked as `char` in the prompt's
    // order, the first READ_MS after drawn, GAP_MS between; OK once enabled; GeeTest's pass.
    let p = Policy::default();
    let t = icon_task(1);
    let mut s = Solver::new();
    let sure = icon_answer(true, ICON_POINTS);
    let saw = run(&mut s, &p, (1_000, 9_000), &gee(State::Challenge, Some(t.clone()), false), &|_| Some(sure.clone()));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("local-model"), json!(1))]);
    assert_eq!(saw.looks.len(), 1);
    let (t_look, look) = &saw.looks[0];
    assert_eq!(*t_look, 1_250 + LOOK_MS);
    assert_eq!(look["rect"], r(820.0, 221.0, 305.0, 243.0), "word's: the union of the picture and the prompt strip");
    assert_eq!(look["request"], json!({"icon": {}, "serial": 1, "tiles": [[0.0, 43.0, 300.0, 200.0], [225.0, 0.0, 80.0, 32.0]]}));
    assert_eq!(aims(&saw), [("char", Some(0)), ("char", Some(1)), ("char", Some(2)), ("submit", None)]);
    let points: Vec<(f64, f64)> = ICON_POINTS.iter().map(|(fx, fy)| (PIC.0 + fx * PIC.2, PIC.1 + fy * PIC.3)).collect();
    assert_eq!(saw.clicks.iter().take(3).map(|k| k.3).collect::<Vec<_>>(), points);
    assert_eq!(saw.clicks[3].3, (970.0, 498.0), "OK's centre");
    let ts: Vec<u64> = saw.clicks.iter().map(|k| k.0).collect();
    assert!(ts[0] >= 1_250 + READ_MS && ts[1] >= ts[0] + POLL_MS + GAP_MS && ts[3] >= ts[2] + POLL_MS + SUBMIT_MS, "{ts:?}");
    let st = s.step(9_250, &[gee(State::Solved, Some(t), false)], &p, true, false);
    let e = serde_json::to_value(&st.events[0]).unwrap();
    assert_eq!((e["event"].clone(), e["strategy"].clone(), e["attempts"].clone()), (json!("captchaSolved"), json!("local-model"), json!(1)));
}

#[test]
fn an_icon_look_not_sure_presses_refresh_and_geetests_next_task_is_played_in_the_same_attempt() {
    let p = Policy::default();
    let mut s = Solver::new();
    let unsure = icon_answer(false, ICON_POINTS);
    let saw = run(&mut s, &p, (1_000, 5_500), &gee(State::Challenge, Some(icon_task(1)), false), &|_| Some(unsure.clone()));
    assert_eq!(solving(&saw), [(json!("captchaSolving"), json!("local-model"), json!(1))]);
    assert_eq!((aims(&saw), saw.clicks[0].3), (vec![("refresh", None)], (868.5, 556.5)), "no click on the picture");
    let sure = icon_answer(true, ICON_POINTS);
    let saw = run(&mut s, &p, (5_750, 13_000), &gee(State::Challenge, Some(icon_task(2)), false), &|_| Some(sure.clone()));
    assert!(saw.events.is_empty(), "the same attempt: {:?}", saw.events);
    assert_eq!(saw.looks[0].1["request"]["serial"], json!(2), "the next task's own bodies");
    assert_eq!(aims(&saw), [("char", Some(0)), ("char", Some(1)), ("char", Some(2)), ("submit", None)]);
    let st = s.step(13_250, &[gee(State::Solved, Some(icon_task(2)), false)], &p, true, false);
    assert_eq!(serde_json::to_value(&st.events[0]).unwrap()["attempts"], json!(1));
}

#[test]
fn an_icon_look_unavailable_fails_the_series_model_unavailable_with_no_click() {
    let p = Policy::default();
    let mut s = Solver::new();
    let none = r#"{"unavailable": "icon.json: No such file or directory"}"#;
    let saw = run(&mut s, &p, (1_000, 4_000), &gee(State::Challenge, Some(icon_task(1)), false), &|_| Some(none.into()));
    assert!(saw.clicks.is_empty());
    let end = saw.events.last().unwrap();
    assert_eq!((end["event"].clone(), end["reason"].clone()), (json!("captchaFailed"), json!("model-unavailable")));
}

#[test]
fn an_icon_look_error_is_unsure() {
    // The glue's {"error": "bodies"} (not all four kept) and the library's {"error"} (a body out of bounds, not
    // decodable, a model output not finite): not sure — GeeTest's refresh, no click on the picture.
    for error in [r#"{"error": "bodies"}"#, r#"{"error": "the picture is not 300 x 200"}"#] {
        assert_eq!(judge_icon(error), Verdict::Unsure, "{error}");
        let saw = run(&mut Solver::new(), &Policy::default(), (1_000, 5_500), &gee(State::Challenge, Some(icon_task(1)), false),
                      &|_| Some(error.into()));
        assert_eq!(aims(&saw), [("refresh", None)], "{error}");
    }
}

#[test]
fn judge_icon_is_sure_only_on_sure_with_three_points_within_the_picture() {
    assert_eq!(judge_icon(&icon_answer(true, ICON_POINTS)), Verdict::Sure(ICON_POINTS));
    let edges = [(0.0, 0.0), (1.0, 1.0), (0.5, 0.5)];
    assert_eq!(judge_icon(&icon_answer(true, edges)), Verdict::Sure(edges), "the picture's edges are in it");
    assert_eq!(judge_icon(&icon_answer(false, ICON_POINTS)), Verdict::Unsure, "not sure");
    let with = |a: Value| judge_icon(&a.to_string());
    let pts = json!([[0.2, 0.25], [0.5, 0.7], [0.8, 0.3]]);
    assert_eq!(with(json!({"sure": false, "points": pts, "ms": 64})), Verdict::Unsure, "not sure, its points none the less");
    assert_eq!(with(json!({"points": pts, "ms": 64})), Verdict::Unsure, "no sure");
    assert_eq!(with(json!({"sure": true, "ms": 64})), Verdict::Unsure, "no points");
    assert_eq!(with(json!({"sure": true, "points": [[0.2, 0.25], [0.5, 0.7]]})), Verdict::Unsure, "two points");
    assert_eq!(with(json!({"sure": true, "points": [[0.2, 0.25], [0.5, 0.7], [0.8, 0.3], [0.1, 0.1]]})), Verdict::Unsure, "four");
    assert_eq!(with(json!({"sure": true, "points": [[1.2, 0.25], [0.5, 0.7], [0.8, 0.3]]})), Verdict::Unsure, "x 1.2");
    assert_eq!(with(json!({"sure": true, "points": [[0.2, 0.25], [0.5, -0.1], [0.8, 0.3]]})), Verdict::Unsure, "y below 0");
    assert_eq!(with(json!({"sure": true, "points": [[0.2], [0.5, 0.7], [0.8, 0.3]]})), Verdict::Unsure, "a point of one");
    assert_eq!(with(json!({"sure": "true", "points": pts})), Verdict::Unsure, "sure a string");
    assert_eq!(judge_icon("not json"), Verdict::Unsure);
    assert_eq!(judge_icon(r#"{"unavailable": "icon: no ombra_grid_icon (ABI 3)"}"#), Verdict::Unavailable);
    assert_eq!(judge(&icon_answer(true, ICON_POINTS)), Verdict::Unsure, "word's judge reads no icon answer");
}

#[test]
fn a_series_counts_its_refreshes_once_across_word_nine_and_icon_tasks() {
    // REFRESH_MAX is the series' (word's count), whatever the kinds GeeTest serves in turn: a word task's refresh, an
    // icon's, a nine's — then the next unsure icon task handed off, one attempt.
    let p = Policy::default();
    let mut s = Solver::new();
    let nine_task = |serial| Board { kind: "icon-grid-3x3", cells: Vec::new(), serial, pictures: ["n0:9", "n1:9"].map(String::from).to_vec() };
    let nine_shown = |t: &Board| {
        let cells: Vec<Value> = (0..9)
            .map(|n| json!({"rect": r(820.0 + 102.0 * (n % 3) as f64, [264.0, 353.1, 442.1][n / 3], 96.0, 83.1), "image": t.pictures[0], "hit": true}))
            .collect();
        json!({"cells": cells, "icon": r(1097.0, 225.0, 24.0, 24.0), "glyph": t.pictures[1], "loaded": true,
               "refresh": r(855.9, 543.5, 25.0, 25.0), "view": {"width": 1440.0, "height": 900.0}})
    };
    let tasks = [task(1), icon_task(2), nine_task(3), icon_task(4)];
    let unsure = |t: &Board| match t.kind {
        "text-click" => answer("酸木包", [POINTS[0], POINTS[1], (0.8, 0.3, 0.004)]),
        "icon-click" => icon_answer(false, ICON_POINTS),
        _ => json!({"name": "ladder", "cells": [0, 3, 6], "margin": 0.004, "ms": 870}).to_string(),
    };
    let (mut now, mut pressed, mut events) = (1_000, Vec::new(), Vec::new());
    for t in &tasks {
        let c = gee(State::Challenge, Some(t.clone()), false);
        let mut ending: Option<(u32, u64)> = None;
        let until = now + 8_000;
        while now <= until {
            if let Some((captcha, play)) = ending.take() {
                s.clicked(now, captcha, play);
            }
            let st = s.step(now, std::slice::from_ref(&c), &p, true, false);
            events.extend(st.events.iter().map(|e| serde_json::to_value(e).unwrap()));
            if let Some(l) = &st.look {
                s.looked(l.captcha, l.play, l.seq, &unsure(t));
            }
            if let Some(pr) = &st.probe {
                let read = if pr.script == nine::SCRIPT { nine_shown(t) } else { shown(t, false) };
                s.grid(&pr.frame_id, pr.play, pr.seq, &read.to_string());
            }
            for k in st.clicks {
                ending = Some((k.captcha, k.play));
                pressed.push((t.serial, k.aim));
            }
            now += POLL_MS;
        }
    }
    assert_eq!(pressed, (1..=REFRESH_MAX).map(|n| (n, Some("refresh"))).collect::<Vec<_>>(), "{events:?}");
    let end = events.last().unwrap();
    assert_eq!((end["event"].clone(), end["reason"].clone(), end["attempts"].clone()),
               (json!("captchaFailed"), json!("unsupported-task"), json!(1)), "{events:?}");
}

#[test]
fn types_without_icon_click_hand_the_icon_task_off_at_once() {
    // A client allowing word's text-click only: the icon task is another kind — no series, no look.
    let p = Policy::parse(r#"{"types": ["text-click", "slider"]}"#).unwrap();
    let mut s = Solver::new();
    let st = s.step(1_000, &[gee(State::Ready, Some(icon_task(1)), true)], &p, true, false);
    assert!(st.events.is_empty(), "no series on a button whose kind the types leave out");
    let mut s = Solver::new();
    let saw = run(&mut s, &p, (1_000, 3_000), &gee(State::Challenge, Some(icon_task(1)), false), &|_| None);
    assert!(saw.looks.is_empty() && saw.clicks.is_empty() && saw.events.is_empty(), "nothing started: {:?}", saw.events);
    let p = Policy::parse(r#"{"types": ["icon-click"]}"#).unwrap();
    let saw = run(&mut Solver::new(), &p, (1_000, 3_000), &gee(State::Challenge, Some(icon_task(1)), false), &|_| None);
    assert_eq!((events(&saw), saw.looks.len()), (vec![json!("captchaSolving")], 1), "icon-click allowed: played");
}
