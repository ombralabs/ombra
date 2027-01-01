//! The grid executor (plan E2b) on scripted challenge frames and model answers: what the lab's solver.py does with the
//! same grids — the look, the tiles clicked in order, a dynamic grid's waves and its forced pick, «Verify» and the
//! outcome, the reloads, a closed challenge clicked again — and what the browser is asked for.

use ombra_captcha::event::{CaptchaInfo, State};
use ombra_captcha::grid::{
    Probe, CLOSED_GRACE_MS, CLOSED_MS, LOAD_MS, METAS, OUTCOME_MS, SCRIPT, VERIFY_AFTER_REPLACE_MS,
};
use ombra_captcha::policy::Policy;
use ombra_captcha::signatures::Point;
use ombra_captcha::solver::{Click, Solver, Step, LOST_CLICK_MS, SETTLE_MS};
use serde_json::{json, Value};

/// The grid's top left corner in the challenge frame (CSS px).
const AT: (f64, f64) = (10.0, 120.0);
const STATIC: &str = "Select all images with buses";
const DYNAMIC: &str = "Select all images with buses Click verify once there are none left.";

fn captcha(state: State, task: &str) -> CaptchaInfo {
    CaptchaInfo {
        id: 1,
        frame_id: "W1".into(),
        vendor: "recaptcha".into(),
        variant: "v2-checkbox".into(),
        task_type: task.into(),
        state,
        bbox: None,
        click: Some(Point { x: 27.0, y: 37.0 }),
        ready: true,
        rounds: 1,
        rejections: 0,
        suspected_hard_mode: false,
        challenge: Some("C1".into()),
        challenge_document: 1,
        board: None,
        slide: None,
        element: None,
        task_served: false,
    }
}

fn side(n: usize) -> f64 {
    if n == 4 {
        95.0
    } else {
        126.0
    }
}

/// The grid probe's answer: an n x n table of `srcs` (all loaded, none being replaced) under `prompt`.
fn grid(n: usize, prompt: &str, srcs: &[String]) -> Value {
    let s = side(n);
    let tiles: Vec<Value> = (0..n * n)
        .map(|i| json!({"x": AT.0 + (i % n) as f64 * s, "y": AT.1 + (i / n) as f64 * s, "width": s, "height": s}))
        .collect();
    json!({"blocked": false, "table": format!("rc-imageselect-table-{n}{n} rc-imageselect-table"), "prompt": prompt,
           "target": "buses", "tiles": tiles, "srcs": srcs, "done": vec![true; n * n], "busy": vec![false; n * n],
           "errors": [], "verify": {"x": 300.0, "y": 520.0, "width": 100.0, "height": 40.0},
           "reload": {"x": 20.0, "y": 520.0, "width": 40.0, "height": 40.0}})
}

fn srcs(n: usize, tag: &str) -> Vec<String> {
    (0..n * n).map(|i| format!("{tag}{i}")).collect()
}

/// `g` with the tiles `ticked` selected (a static grid's tick, rc-imageselect-tileselected).
fn ticked(mut g: Value, ticked: &[usize]) -> Value {
    let n = g["tiles"].as_array().unwrap().len();
    g["selected"] = json!((0..n).map(|i| ticked.contains(&i)).collect::<Vec<_>>());
    g
}

/// Tile i's centre in a 3x3 grid.
fn center(i: usize) -> (f64, f64) {
    (AT.0 + (i % 3) as f64 * 126.0 + 63.0, AT.1 + (i / 3) as f64 * 126.0 + 63.0)
}

/// The generation of a series' first grid play (its first attempt has 1).
const FIRST: u64 = 2;

/// Tile i's click in the first play.
fn tile_click(i: usize) -> Click {
    let (x, y) = center(i);
    Click { captcha: 1, frame_id: "C1".into(), x, y, aim: Some("tile"), tile: Some(i), play: FIRST, drag: None }
}

const VERIFY: (f64, f64) = (350.0, 540.0);
const RELOAD: (f64, f64) = (40.0, 540.0);

fn button(aim: &'static str, at: (f64, f64)) -> Click {
    Click { captcha: 1, frame_id: "C1".into(), x: at.0, y: at.1, aim: Some(aim), tile: None, play: FIRST, drag: None }
}

fn names(step: &Step) -> Vec<String> {
    step.events.iter().map(|e| serde_json::to_value(e).unwrap()["event"].as_str().unwrap().to_string()).collect()
}

fn ev(step: &Step, i: usize) -> Value {
    serde_json::to_value(&step.events[i]).unwrap()
}

/// A tab with one reCAPTCHA whose series clicked its checkbox and got a challenge; every step's probe is answered with
/// `shown`, which the play reads from the next step on; `clicked` ends the last click asked for.
struct Run {
    s: Solver,
    p: Policy,
    c: CaptchaInfo,
    now: u64,
    shown: Value,
    play: u64,
}

impl Run {
    fn challenged(p: Policy, shown: Value) -> (Run, Step) {
        let mut r = Run { s: Solver::new(), p, c: captcha(State::Ready, "checkbox"), now: 0, shown, play: 0 };
        r.step(0);
        assert_eq!(r.step(SETTLE_MS).clicks.len(), 1, "the checkbox");
        r.clicked();
        r.c = captcha(State::Challenge, "image-grid-3x3");
        let st = r.step(500);
        (r, st)
    }

    /// A step whose probe the test answers itself.
    fn bare(&mut self, ms: u64) -> Step {
        self.now += ms;
        let st = self.s.step(self.now, std::slice::from_ref(&self.c), &self.p, true, false);
        if let Some(c) = st.clicks.last() {
            self.play = c.play;
        }
        st
    }

    fn step(&mut self, ms: u64) -> Step {
        let st = self.bare(ms);
        if let Some(p) = &st.probe {
            self.s.grid(&p.frame_id, p.play, p.seq, &self.shown.to_string());
        }
        st
    }

    fn answer(&mut self, st: &Step, answer: Value) {
        let look = st.look.as_ref().expect("a look");
        self.s.looked(look.captcha, look.play, look.seq, &answer.to_string());
    }

    fn clicked(&mut self) {
        self.s.clicked(self.now, 1, self.play);
    }
}

fn bus(chosen: &[usize], scores: &[f64]) -> Value {
    json!({"class": "bus", "chosen": chosen, "scores": scores, "latencyMs": 20})
}

#[test]
fn a_static_grid_is_looked_at_clicked_in_order_and_verified() {
    let (mut r, st) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    assert_eq!(names(&st), ["captchaSolving"]);
    assert_eq!((ev(&st, 0)["strategy"].clone(), ev(&st, 0)["attempt"].clone()), (json!("local-model"), json!(1)));
    let probe = st.probe.as_ref().expect("the grid is read");
    assert_eq!((probe.frame_id.as_str(), probe.script), ("C1", SCRIPT));
    let st = r.step(300);
    let look = st.look.as_ref().expect("the round's look");
    assert_eq!((look.frame_id.as_str(), look.rect.x, look.rect.y, look.rect.width, look.rect.height), ("C1", 10.0, 120.0, 378.0, 378.0));
    assert_eq!(look.request["grid"], 3);
    assert_eq!(look.request["text"], "buses");
    assert_eq!(look.request["among"], json!([0, 1, 2, 3, 4, 5, 6, 7, 8]));
    assert_eq!(look.request["tiles"][4], json!([126.0, 126.0, 126.0, 126.0]));
    assert!(st.clicks.is_empty() && st.hold);
    r.answer(&st, bus(&[1, 5], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [tile_click(1)], "one tile at a time, in reading order");
    assert!(r.step(300).clicks.is_empty(), "the hand is still on its way");
    r.clicked();
    assert_eq!(r.step(300).clicks, [tile_click(5)]);
    r.clicked();
    assert_eq!(r.step(300).clicks, [button("verify", VERIFY)]);
    r.clicked();
    assert!(r.step(300).clicks.is_empty(), "the outcome is waited for");
    assert!(r.step(300).events.is_empty());
    r.c = captcha(State::Solved, "checkbox");
    let st = r.step(300);
    assert_eq!(names(&st), ["captchaSolved"]);
    let e = ev(&st, 0);
    assert_eq!((e["strategy"].clone(), e["attempts"].clone(), e["rounds"].clone()), (json!("local-model"), json!(1), json!(1)));
    assert!(!st.hold && st.probe.is_none());
}

#[test]
fn a_dynamic_grids_waves_get_the_forced_pick_and_a_late_verify() {
    let mut shown = srcs(3, "a");
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, DYNAMIC, &shown));
    let st = r.step(300);
    r.answer(&st, bus(&[2], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [tile_click(2)]);
    r.clicked();
    assert!(r.step(300).clicks.is_empty(), "a wave: the clicked tile's new image is waited for");
    shown[2] = "b2".into();
    r.shown = grid(3, DYNAMIC, &shown);
    assert!(r.step(300).look.is_none(), "read from the next step on");
    assert!(r.step(300).look.is_none(), "new: fading in");
    let st = r.step(500);
    let look = st.look.as_ref().expect("the wave's look");
    assert_eq!(look.request["among"], json!([2]));
    // The first wave picks nothing: the forced pick takes the tile the model scored highest.
    r.answer(&st, json!({"class": "bus", "chosen": [], "scores": [0.0, 0.0, 0.19, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]}));
    assert_eq!(r.step(300).clicks, [tile_click(2)], "forced");
    r.clicked();
    r.step(300);
    shown[2] = "c2".into();
    r.shown = grid(3, DYNAMIC, &shown);
    r.step(300);
    r.step(300);
    let replaced = r.now;
    let st = r.step(500);
    r.answer(&st, bus(&[], &[0.0; 9]));
    assert!(r.step(300).clicks.is_empty(), "a later wave keeps the rule; «Verify» waits");
    while r.now + 300 < replaced + VERIFY_AFTER_REPLACE_MS {
        assert!(r.step(300).clicks.is_empty());
    }
    r.now = replaced + VERIFY_AFTER_REPLACE_MS - 1;
    assert_eq!(r.step(1).clicks, [button("verify", VERIFY)], "no sooner than 2 s after the last new image");
}

#[test]
fn a_grid_it_cannot_play_is_reloaded() {
    // A prompt the model does not know (C117).
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, json!({"class": null, "chosen": [], "scores": [], "latencyMs": 0}));
    assert_eq!(r.step(300).clicks, [button("reload", RELOAD)]);
    r.clicked();
    r.shown = grid(3, STATIC, &srcs(3, "b"));
    assert!(r.step(300).look.is_none(), "the new grid is read from a probe asked after the reload");
    r.step(300);
    let st = r.step(300);
    assert_eq!(st.look.as_ref().expect("the next round").seq, 2);

    // «Verify» on the same grid: select-more.
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, bus(&[], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [button("verify", VERIFY)], "nothing chosen: verified as it is");
    r.clicked();
    let mut more = grid(3, STATIC, &srcs(3, "a"));
    more["errors"] = json!(["select-more"]);
    r.shown = more;
    r.step(300);
    assert_eq!(r.step(300).clicks, [button("reload", RELOAD)]);

    // No outcome at all within OUTCOME_MS.
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, bus(&[], &[0.0; 9]));
    r.step(300);
    r.clicked();
    let verified = r.now;
    while r.now + 300 < verified + OUTCOME_MS {
        assert!(r.step(300).clicks.is_empty());
    }
    r.now = verified + OUTCOME_MS - 1;
    assert_eq!(r.step(1).clicks, [button("reload", RELOAD)]);

    // 4x2: the model plays no such grid.
    let mut wide = grid(3, STATIC, &srcs(3, "a"));
    wide["table"] = json!("rc-imageselect-table-42");
    wide["tiles"] = json!(wide["tiles"].as_array().unwrap()[..8]);
    wide["srcs"] = json!(srcs(3, "a")[..8]);
    wide["done"] = json!(vec![true; 8]);
    wide["busy"] = json!(vec![false; 8]);
    let (mut r, _) = Run::challenged(Policy::default(), wide);
    assert_eq!(r.step(300).clicks, [button("reload", RELOAD)]);

    // Images that never load.
    let mut slow = grid(3, STATIC, &srcs(3, "a"));
    slow["done"][7] = json!(false);
    let (mut r, _) = Run::challenged(Policy::default(), slow);
    let from = r.now + 300;
    while r.now + 300 < from + LOAD_MS {
        assert!(r.step(300).clicks.is_empty());
    }
    r.now = from + LOAD_MS - 1;
    assert_eq!(r.step(1).clicks, [button("reload", RELOAD)]);
}

#[test]
fn a_closed_challenge_is_clicked_again_as_the_next_attempt() {
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, bus(&[], &[0.0; 9]));
    r.step(300);
    r.clicked();
    r.c = captcha(State::Ready, "checkbox"); // the frame faded out, the checkbox unticked, no token
    assert!(r.step(300).events.is_empty());
    let closed = r.now;
    r.now = closed + CLOSED_MS + CLOSED_GRACE_MS - 1;
    assert!(r.step(0).events.is_empty(), "a late token may still come after «Verify»");
    let st = r.step(1);
    assert_eq!(names(&st), ["captchaSolving"]);
    assert_eq!((ev(&st, 0)["strategy"].clone(), ev(&st, 0)["attempt"].clone()), (json!("behavioral"), json!(2)));
    r.step(0);
    let st = r.step(SETTLE_MS);
    assert_eq!(st.clicks.len(), 1);
    assert_eq!((st.clicks[0].frame_id.as_str(), st.clicks[0].aim), ("W1", None), "the checkbox again");
    r.clicked();
    r.c = captcha(State::Challenge, "image-grid-3x3");
    let st = r.step(300);
    assert_eq!((names(&st), ev(&st, 0)["strategy"].clone(), ev(&st, 0)["attempt"].clone()),
               (vec!["captchaSolving".to_string()], json!("local-model"), json!(2)));
}

#[test]
fn a_challenge_closing_under_a_tile_click_calls_it_off() {
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, bus(&[4], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [tile_click(4)]);
    assert_eq!(r.s.aim(1, "tile", Some(4)), Some(center(4)));
    assert_eq!(r.s.aim(1, "verify", None), Some(VERIFY));
    assert_eq!(r.s.aim(2, "tile", Some(4)), None, "another captcha's");
    let mut swapped = srcs(3, "a");
    swapped[4] = "x4".into();
    r.shown = grid(3, STATIC, &swapped);
    r.step(300);
    assert_eq!(r.s.aim(1, "tile", Some(4)), None, "another picture there now");
    assert_eq!(r.s.aim(1, "tile", Some(3)), Some(center(3)));
    r.c = captcha(State::Ready, "checkbox");
    assert_eq!(r.step(300).cancel, [1], "a press at its old place would land on the page");
}

#[test]
fn the_series_fails_without_the_model_or_the_policys_types() {
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, json!({"unavailable": "libombra_grid.dylib: not found"}));
    let st = r.step(300);
    assert_eq!(names(&st), ["captchaFailed"]);
    let e = ev(&st, 0);
    assert_eq!((e["reason"].clone(), e["strategies"].clone(), e["attempts"].clone()),
               (json!("model-unavailable"), json!(["behavioral", "local-model"]), json!(1)));
    assert!(!st.hold);

    // The checkbox allowed, the grids not: unsupported at once, the model never asked.
    let p = Policy::parse(r#"{"types": ["checkbox"]}"#).unwrap();
    let (_, st) = Run::challenged(p, grid(3, STATIC, &srcs(3, "a")));
    assert_eq!(names(&st), ["captchaFailed"]);
    assert_eq!((ev(&st, 0)["reason"].clone(), ev(&st, 0)["strategies"].clone()), (json!("unsupported-task"), json!(["behavioral"])));
    assert!(st.probe.is_none());

    // The 3x3 allowed, a 4x4 after a reload not.
    let p = Policy::parse(r#"{"types": ["checkbox", "image-grid-3x3"]}"#).unwrap();
    let (mut r, _) = Run::challenged(p, grid(4, STATIC, &srcs(4, "a")));
    let st = r.step(300);
    assert_eq!((names(&st), ev(&st, 0)["reason"].clone()), (vec!["captchaFailed".to_string()], json!("unsupported-task")));
}

#[test]
fn the_budget_ends_a_grid_and_a_hidden_tab_pauses_it() {
    let p = Policy::parse(r#"{"timeBudgetMs": 20000}"#).unwrap();
    let (mut r, _) = Run::challenged(p, grid(3, STATIC, &srcs(3, "a")));
    r.s.set_hidden(true);
    let st = r.step(300);
    assert!(st.probe.is_none() && st.look.is_none() && st.hold, "out of sight: nothing is read or clicked");
    r.s.set_hidden(false);
    assert!(r.step(300).look.is_some());
    r.now = 20_000 - 1;
    assert!(r.step(0).events.is_empty());
    let st = r.step(1);
    assert_eq!(names(&st), ["captchaFailed"]);
    assert_eq!((ev(&st, 0)["reason"].clone(), ev(&st, 0)["strategies"].clone()), (json!("budget"), json!(["behavioral", "local-model"])));
}

#[test]
fn the_step_carries_the_probe_the_look_and_the_aimed_click_as_the_glue_reads_them() {
    let (mut r, st) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let v: Value = serde_json::from_str(&st.to_json()).unwrap();
    assert_eq!((v["probe"]["captcha"].clone(), v["probe"]["frameId"].clone(), v["probe"]["seq"].clone()), (json!(1), json!("C1"), json!(1)));
    assert_eq!(v["probe"]["play"], FIRST, "the play's generation, which its answer brings back (review F2)");
    assert!(v["probe"]["script"].as_str().unwrap().contains("rc-imageselect-tile"));
    let st = r.step(300);
    let v: Value = serde_json::from_str(&st.to_json()).unwrap();
    assert_eq!(v["look"]["rect"], json!({"x": 10.0, "y": 120.0, "width": 378.0, "height": 378.0}));
    assert_eq!((v["look"]["seq"].clone(), v["look"]["request"]["grid"].clone()), (json!(1), json!(3)));
    assert_eq!(v["look"]["play"], FIRST);
    r.answer(&st, bus(&[0], &[0.0; 9]));
    let v: Value = serde_json::from_str(&r.step(300).to_json()).unwrap();
    assert_eq!(v["clicks"][0],
               json!({"captcha": 1, "frameId": "C1", "x": 73.0, "y": 183.0, "aim": "tile", "tile": 0, "play": FIRST}));
}

#[test]
fn a_reply_of_the_last_attempt_is_dropped() {
    let (mut r, first) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let looked = r.step(300);
    r.answer(&looked, bus(&[4], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [tile_click(4)]);
    r.c = captcha(State::Ready, "checkbox"); // closed under the tile's press, before «Verify»: no grace
    assert_eq!(r.step(300).cancel, [1]);
    r.now += CLOSED_MS;
    assert_eq!(names(&r.step(0)), ["captchaSolving"], "attempt 2");
    r.step(0);
    assert_eq!(r.step(SETTLE_MS).clicks.len(), 1, "the checkbox again");
    // Attempt 1's tile press ends now: not the checkbox's click.
    r.s.clicked(r.now, 1, FIRST);
    r.c = captcha(State::Challenge, "image-grid-3x3");
    let st = r.bare(300);
    assert_eq!(st.cancel, [1], "the checkbox's click is still with the browser");
    // While attempt 2's first probe is out, attempt 1's first answers, under the same seq and with another grid; then
    // attempt 2's.
    let (old, new) = (first.probe.as_ref().unwrap(), st.probe.as_ref().unwrap());
    assert_eq!((old.seq, new.seq), (1, 1));
    assert_ne!(old.play, new.play);
    r.s.grid(&old.frame_id, old.play, old.seq, &grid(4, STATIC, &srcs(4, "z")).to_string());
    r.s.grid(&new.frame_id, new.play, new.seq, &r.shown.to_string());
    let st = r.step(300);
    let look = st.look.as_ref().expect("attempt 2's look");
    assert_eq!((look.seq, look.request["grid"].clone()), (1, json!(3)), "the grid attempt 2's own probe read");
    // Attempt 1's look answered again, under the seq of attempt 2's: not this look's.
    r.answer(&looked, bus(&[4], &[0.0; 9]));
    assert!(r.step(300).clicks.is_empty(), "attempt 2's look is still with the model");
    let play = look.play;
    r.answer(&st, bus(&[1], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [Click { play, ..tile_click(1) }]);
}

#[test]
fn a_new_document_in_the_challenge_frame_is_a_new_play() {
    let (mut r, first) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let looked = r.step(300);
    r.answer(&looked, bus(&[4], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [tile_click(4)]);
    // The frame commits another document while the tile's press is with the browser; the detector names no task
    // until the new document's probe tells it.
    r.c.challenge_document = 2;
    r.c.task_type = "checkbox".into();
    r.shown = grid(3, STATIC, &srcs(3, "b"));
    let st = r.bare(300);
    assert_eq!(st.cancel, [1], "a press at the old grid's place would land on another one");
    assert!(st.events.is_empty() && st.hold, "the series goes on");
    // While the new document's first probe is out, the old one's first answers, under the same seq and with another
    // grid; then the new one's.
    let (old, new) = (first.probe.as_ref().unwrap(), st.probe.as_ref().expect("the new document is read"));
    assert_eq!((old.seq, new.seq), (1, 1));
    assert_ne!(old.play, new.play);
    r.s.grid(&old.frame_id, old.play, old.seq, &grid(4, STATIC, &srcs(4, "z")).to_string());
    r.s.grid(&new.frame_id, new.play, new.seq, &r.shown.to_string());
    r.c.task_type = "image-grid-3x3".into();
    let st = r.step(300);
    let look = st.look.as_ref().expect("the new document's look");
    assert_eq!((look.seq, look.request["grid"].clone()), (1, json!(3)));
    // The old document's look answered again, under the same seq: dropped.
    r.answer(&looked, bus(&[4], &[0.0; 9]));
    assert!(r.step(300).clicks.is_empty());
    let play = look.play;
    r.answer(&st, bus(&[2, 5], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [Click { play, ..tile_click(2) }]);
    // The old tile's press ends only now: not this one's.
    r.s.clicked(r.now, 1, FIRST);
    assert!(r.step(300).clicks.is_empty(), "the hand is still on its way to tile 2");
    r.clicked();
    assert_eq!(r.step(300).clicks, [Click { play, ..tile_click(5) }]);
}

#[test]
fn a_challenge_whose_task_is_not_known_yet_is_waited_for() {
    let (shown, c) = (grid(3, STATIC, &srcs(3, "a")), captcha(State::Ready, "checkbox"));
    let mut r = Run { s: Solver::new(), p: Policy::default(), c, now: 0, shown, play: 0 };
    r.step(0);
    assert_eq!(r.step(SETTLE_MS).clicks.len(), 1, "the checkbox");
    r.clicked();
    r.c = captcha(State::Challenge, "checkbox"); // the frame shows; its probe has not told the task yet
    let st = r.step(LOST_CLICK_MS);
    assert!(st.events.is_empty() && st.probe.is_none() && st.hold, "neither unsupported nor a lost click: waited for");
    r.c = captcha(State::Challenge, "image-grid-3x3");
    let st = r.step(300);
    assert_eq!((names(&st), ev(&st, 0)["strategy"].clone(), ev(&st, 0)["attempt"].clone()),
               (vec!["captchaSolving".to_string()], json!("local-model"), json!(1)));
    assert!(st.probe.is_some());
}

#[test]
fn a_probe_and_a_look_are_answered_once_and_only_as_asked() {
    let (mut r, first) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let other = grid(4, STATIC, &srcs(4, "z")).to_string();
    // Probe 1, answered already, answered again with another grid: not taken.
    let p = first.probe.clone().unwrap();
    r.s.grid(&p.frame_id, p.play, p.seq, &other);
    let looked = r.bare(300);
    assert_eq!(looked.look.as_ref().expect("the look").request["grid"], 3, "probe 1's grid");
    let q = looked.probe.clone().expect("probe 2");
    // A probe never asked.
    r.s.grid(&q.frame_id, q.play, q.seq + 1, &other);
    assert_eq!(r.s.aim(1, "tile", Some(4)), Some(center(4)), "the grid read stays");
    // One probe out at a time, however long its answer takes.
    assert!(r.bare(300).probe.is_none(), "probe 2 is still out");
    assert!(r.bare(10_000).probe.is_none());
    r.s.grid(&q.frame_id, q.play, q.seq, &r.shown.to_string());
    // The look's first answer is the one.
    r.answer(&looked, bus(&[4], &[0.0; 9]));
    r.answer(&looked, bus(&[1], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [tile_click(4)]);
    r.clicked();
    assert_eq!(r.step(300).clicks, [button("verify", VERIFY)]);
    // A probe out when «Verify» ends is given up: the outcome is read from probes asked after it. Its answer comes
    // after the next one's, with an error the grid showed before: not taken.
    let v = r.bare(300).probe.expect("a probe while «Verify» is with the browser");
    r.clicked();
    let w = r.bare(300).probe.expect("the next probe");
    assert_eq!(w.seq, v.seq + 1);
    r.s.grid(&w.frame_id, w.play, w.seq, &r.shown.to_string());
    let mut before = r.shown.clone();
    before["errors"] = json!(["select-more"]);
    r.s.grid(&v.frame_id, v.play, v.seq, &before.to_string());
    assert!(r.step(300).clicks.is_empty(), "no reload: the outcome is read from probes asked after «Verify»");
    assert!(r.step(300).clicks.is_empty());
}

#[test]
fn a_late_checkbox_click_end_of_the_last_attempt_is_dropped() {
    let (shown, c) = (grid(3, STATIC, &srcs(3, "a")), captcha(State::Ready, "checkbox"));
    let mut r = Run { s: Solver::new(), p: Policy::default(), c, now: 0, shown, play: 0 };
    r.step(0);
    let first = r.step(SETTLE_MS).clicks[0].clone();
    // The challenge shows before the browser has told the click's end: the click is called off.
    r.c = captcha(State::Challenge, "image-grid-3x3");
    assert_eq!(r.step(300).cancel, [1]);
    r.c = captcha(State::Ready, "checkbox"); // closed, no «Verify»
    r.step(300);
    r.now += CLOSED_MS;
    assert_eq!(names(&r.step(0)), ["captchaSolving"], "attempt 2");
    r.step(0);
    let second = r.step(SETTLE_MS).clicks[0].clone();
    // Attempt 1's click ends only now: not attempt 2's.
    r.s.clicked(r.now, 1, first.play);
    r.c = captcha(State::Challenge, "image-grid-3x3");
    assert_eq!(r.step(300).cancel, [1], "attempt 2's click is still with the browser");
    assert_ne!(first.play, second.play);
}

#[test]
fn a_renderer_answering_late_still_gets_its_grid_played() {
    // Review (fix round 2): every probe is answered 6 s after it is asked while the solver's steps go on.
    let (shown, c) = (grid(3, STATIC, &srcs(3, "a")), captcha(State::Ready, "checkbox"));
    let mut r = Run { s: Solver::new(), p: Policy::default(), c, now: 0, shown, play: 0 };
    r.step(0);
    assert_eq!(r.step(SETTLE_MS).clicks.len(), 1, "the checkbox");
    r.clicked();
    r.c = captcha(State::Challenge, "image-grid-3x3");
    let mut out: Vec<(u64, Probe)> = Vec::new();
    let mut aims = Vec::new();
    while r.now < 40_000 && !aims.contains(&"reload") {
        for (_, p) in out.iter().filter(|(due, _)| *due <= r.now) {
            r.s.grid(&p.frame_id, p.play, p.seq, &r.shown.to_string());
        }
        out.retain(|(due, _)| *due > r.now);
        let st = r.bare(300);
        if let Some(p) = st.probe.clone() {
            out.push((r.now + 6_000, p));
        }
        if st.look.is_some() {
            r.answer(&st, bus(&[4], &[0.0; 9]));
        }
        for c in &st.clicks {
            aims.extend(c.aim);
            if c.aim == Some("verify") {
                r.shown["errors"] = json!(["select-more"]);
            }
        }
        if !st.clicks.is_empty() {
            r.clicked();
        }
    }
    assert_eq!(aims, ["tile", "verify", "reload"], "read, played, verified and reloaded at the renderer's pace");
}

#[test]
fn an_error_reply_frees_the_probe_and_keeps_the_grid_read() {
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let q = r.bare(300).probe.expect("probe 2");
    r.s.grid(&q.frame_id, q.play, q.seq, r#"{"error": "the frame could not run the probe"}"#);
    assert_eq!(r.s.aim(1, "tile", Some(4)), Some(center(4)), "an error reply is no grid");
    assert_eq!(r.bare(300).probe.expect("the next probe goes").seq, q.seq + 1);
}

/// The play once a person's pause is over (E2c's final review): a fresh probe `wait` ms on, then a fresh look, answered
/// with `answer`; the step after it.
fn looked_again(r: &mut Run, wait: u64, answer: Value) -> Step {
    let st = r.step(wait);
    assert!(st.clicks.is_empty() && st.look.is_none() && st.probe.is_some(), "after the pause a fresh probe first");
    let st = r.step(300);
    assert!(st.clicks.is_empty(), "no click before the look");
    r.answer(&st, answer);
    r.step(300)
}

#[test]
fn a_persons_input_stands_the_grid_and_a_called_off_click_comes_again_with_nothing_spent() {
    // Plan E2c: the browser calls a grid click off before its press; the play stands while the person works, then —
    // after a fresh look (E2c's final review) — the same tile, the same «Verify», the same reload is clicked again: no
    // tile skipped, no round or reload spent.
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, bus(&[1, 5, 7], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [tile_click(1)]);
    r.s.input(r.now, true);
    let st = r.step(0);
    assert!(st.clicks.is_empty() && st.probe.is_none() && st.look.is_none() && st.paused, "the play stands");
    assert!(r.step(2_999).clicks.is_empty(), "the pause");
    let st = looked_again(&mut r, 1, bus(&[1, 5, 7], &[0.0; 9]));
    assert_eq!(st.clicks, [tile_click(1)], "the same tile again: its press never went");
    // A press already out when the person moves: that tile is done — ticked —, and the next one waits for the quiet.
    r.s.input(r.now, false);
    r.clicked();
    r.shown = ticked(grid(3, STATIC, &srcs(3, "a")), &[1]);
    assert!(r.step(300).clicks.is_empty(), "no click in the pause");
    let st = looked_again(&mut r, 3_000, bus(&[1, 5, 7], &[0.0; 9]));
    assert_eq!(st.clicks, [tile_click(5)], "the next tile, not tile 1 twice");
    r.clicked();
    assert_eq!(r.step(300).clicks, [tile_click(7)]);
    r.clicked();
    r.shown = ticked(grid(3, STATIC, &srcs(3, "a")), &[1, 5, 7]);
    assert_eq!(r.step(300).clicks, [button("verify", VERIFY)]);
    r.s.input(r.now, true);
    assert!(r.step(0).clicks.is_empty());
    let st = looked_again(&mut r, 3_000, bus(&[1, 5, 7], &[0.0; 9]));
    assert_eq!(st.clicks, [button("verify", VERIFY)], "«Verify» again: every chosen tile is ticked");

    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, json!({"class": null, "chosen": [], "scores": []}));
    assert_eq!(r.step(300).clicks, [button("reload", RELOAD)], "a prompt the model does not know");
    r.s.input(r.now, true);
    assert!(r.step(0).clicks.is_empty());
    let st = looked_again(&mut r, 3_000, json!({"class": null, "chosen": [], "scores": []}));
    assert_eq!(st.clicks, [button("reload", RELOAD)], "the reload again");
}

#[test]
fn a_tile_the_person_ticked_in_a_pause_is_not_clicked_off_after_it() {
    // E2c's final review: the round goes on from a fresh look, and only the tiles whose tick differs from the model's
    // choice are clicked — the person's tick on a chosen tile stays, one on a tile the model did not choose is taken
    // off.
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, bus(&[1, 5, 7], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [tile_click(1)]);
    r.clicked();
    r.s.input(r.now, false);
    r.shown = ticked(grid(3, STATIC, &srcs(3, "a")), &[1, 5, 8]);     // the person ticks 5 and 8
    assert!(r.step(300).clicks.is_empty(), "the pause");
    let st = looked_again(&mut r, 3_000, bus(&[1, 5, 7], &[0.0; 9]));
    assert_eq!(st.clicks, [tile_click(7)], "tile 5 stays ticked");
    r.clicked();
    r.shown = ticked(grid(3, STATIC, &srcs(3, "a")), &[1, 5, 7, 8]);
    assert_eq!(r.step(300).clicks, [tile_click(8)], "a tick the model did not choose is taken off");
    r.clicked();
    r.shown = ticked(grid(3, STATIC, &srcs(3, "a")), &[1, 5, 7]);
    assert_eq!(r.step(300).clicks, [button("verify", VERIFY)]);
}

#[test]
fn a_grid_the_person_reloaded_in_a_pause_is_read_and_looked_at_before_any_click() {
    // E2c's final review: the old grid's tiles left to click are not clicked on the new one, nor is «Verify» pressed on
    // a grid the model never looked at.
    let (mut r, _) = Run::challenged(Policy::default(), shown(3, PL, "autobusy", P1, &srcs(3, "a")));
    r.s.response("C1", &body(&rresp(pmeta("/m/01bjv", 3), "imageselect", "P1")));
    let st = r.step(300);
    r.answer(&st, bus(&[1, 5], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [tile_click(1)]);
    r.clicked();
    // The person reloads in a pause: a new grid, and reCAPTCHA's response for it.
    r.s.input(r.now, false);
    r.s.response("C1", &body(&rresp(pmeta("/m/015qff", 3), "imageselect", "P2")));
    let prompt = "Wybierz wszystkie zdjęcia, na których jest sygnalizacja świetlna";
    r.shown = shown(3, prompt, "sygnalizacja świetlna", P2, &srcs(3, "b"));
    assert!(r.step(300).clicks.is_empty(), "the pause");
    let st = r.step(3_000);
    assert!(st.clicks.is_empty() && st.look.is_none(), "nothing of the old grid's plan: a fresh probe");
    let st = r.step(300);
    assert!(st.clicks.is_empty());
    assert_eq!(st.look.as_ref().expect("the new grid's look").request["text"], "traffic light");
    assert_eq!(st.round.as_ref().map(|x| (x.source, x.class)), Some(("meta", Some("traffic light"))));
    r.answer(&st, json!({"class": "traffic light", "chosen": [3], "scores": vec![0.0; 9]}));
    assert_eq!(r.step(300).clicks, [tile_click(3)], "the new grid's pick");
    r.clicked();
    assert_eq!(r.step(300).clicks, [button("verify", VERIFY)], "«Verify» after the new grid's look");
}

#[test]
fn a_pause_after_the_modules_verify_waits_for_its_outcome_and_verifies_once() {
    // A «Verify» whose press went out before the person's input: what follows it is waited for after the pause as
    // before — the grid it leaves is read afresh once it changes, never «Verify» again on the grid it was pressed on.
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, bus(&[], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [button("verify", VERIFY)]);
    r.s.input(r.now, false);
    r.clicked();
    assert!(r.step(300).clicks.is_empty(), "the pause");
    for ms in [3_000, 300, 300, 300, 300, 300, 300] {
        let st = r.step(ms);
        assert!(st.clicks.is_empty() && st.look.is_none(), "the outcome is waited for after the pause too");
    }
    r.shown = grid(3, STATIC, &srcs(3, "b"));       // "Please try again.": a new grid
    let look = next_look(&mut r);
    assert_eq!(look.request["among"], json!([0, 1, 2, 3, 4, 5, 6, 7, 8]), "the new grid's round");
}

#[test]
fn a_challenge_that_opens_in_a_pause_is_played_once_the_person_stops() {
    // The checkbox's press went out just before the person's input: the challenge opens meanwhile, the play waits.
    let mut r = Run { s: Solver::new(), p: Policy::default(), c: captcha(State::Ready, "checkbox"), now: 0,
                      shown: grid(3, STATIC, &srcs(3, "a")), play: 0 };
    r.step(0);
    assert_eq!(r.step(SETTLE_MS).clicks.len(), 1);
    r.s.input(r.now, false);
    r.clicked();
    r.c = captcha(State::Challenge, "image-grid-3x3");
    let st = r.step(300);
    assert_eq!((names(&st), ev(&st, 0)["strategy"].clone()), (vec!["captchaSolving".to_string()], json!("local-model")));
    assert!(st.probe.is_none() && st.clicks.is_empty(), "no checkbox click again, no probe in the pause");
    assert!(r.step(3_000).probe.is_some(), "after the quiet the grid is read");
    assert!(r.step(300).look.is_some());
}

#[test]
fn a_closure_after_a_called_off_verify_gets_no_late_token_grace() {
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, bus(&[], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [button("verify", VERIFY)]);
    r.s.input(r.now, true); // «Verify» called off before its press
    r.c = captcha(State::Ready, "checkbox"); // the challenge closes meanwhile
    r.step(300);
    let closed = r.now;
    r.now = closed + CLOSED_MS + 1_000; // the pause is over, a 3 s grace would not be
    assert_eq!(names(&r.step(0)), ["captchaSolving"], "as if «Verify» was never pressed: no grace");
}

/// reCAPTCHA's response body (plan E2c, task 4c): `)]}'` and a JSON array laid out as the stand's (qa/out/e2c-mid; its
/// tokens and the strings the module does not read put short): rresp [1] the challenge's token, [4] pmeta, [5] the
/// type, [9] the payload id — the grid image's `p`.
fn rresp(pmeta: Value, kind: &str, payload: &str) -> Value {
    json!(["rresp", "c-token", null, 120, pmeta, kind, null, null, "s8", payload, null, null, "s12", null, "s14", "s15",
           0])
}

fn pmeta(mid: &str, n: usize) -> Value {
    if n == 3 {
        json!(["pmeta", [mid, null, 3, 3, 3, null, "Label"]])
    } else {
        json!(["pmeta", [mid, null, 2, 4, 4]])
    }
}

fn body(v: &Value) -> String {
    format!(")]}}'\n{v}")
}

/// The grid probe's hash of payload ids "P1", "P2" (SCRIPT's fnv of the image's `p`: the values are the JS's).
const P1: &str = "1fffee1a:2";
const P2: &str = "1effec87:2";
const PL: &str = "Wybierz wszystkie obrazy, na których są autobusy";

/// A grid of `srcs` under `prompt` and its target, its images of reCAPTCHA's payload `payload` (the probe's hash).
fn shown(n: usize, prompt: &str, target: &str, payload: &str, srcs: &[String]) -> Value {
    let mut g = grid(n, prompt, srcs);
    g["target"] = json!(target);
    g["payloads"] = json!(vec![payload; n * n]);
    g
}

/// The next look the play asks for within 10 s of steps.
fn next_look(r: &mut Run) -> ombra_captcha::grid::Look {
    (0..40).find_map(|_| r.step(250).look).expect("a look")
}

#[test]
fn a_grid_gets_its_class_and_type_from_recaptchas_response_whatever_the_prompts_language() {
    // Plan E2c, task 4c (the owner's decision): the class by the response's MID, the type by its rresp[5] — a Polish
    // prompt the model's English words do not name is played as reCAPTCHA serves it.
    let (mut r, _) = Run::challenged(Policy::default(), shown(3, PL, "autobusy", P1, &srcs(3, "a")));
    let line = r.s.response("C1", &body(&rresp(pmeta("/m/01bjv", 3), "imageselect", "P1")));
    let st = r.step(300);
    let look = st.look.as_ref().expect("the round's look");
    assert_eq!((look.request["grid"].clone(), look.request["text"].clone()), (json!(3), json!("bus")));
    // The glue's `round` line: where the round's class and type came from.
    let v: Value = serde_json::from_str(&st.to_json()).unwrap();
    assert_eq!(v["round"], json!({"captcha": 1, "kind": "image-grid-3x3", "source": "meta", "class": "bus"}));
    r.answer(&st, bus(&[4], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [tile_click(4)]);
    r.clicked();
    assert_eq!(r.step(300).clicks, [button("verify", VERIFY)], "a static grid: «Verify» after its clicks");
    // The debug log's line: what the response says, its payload as the probe's hash — no token, no payload id.
    let v: Value = serde_json::from_str(&line).unwrap();
    assert_eq!(v, json!([{"payload": P1, "type": "imageselect", "kind": "image-grid-3x3", "mid": "/m/01bjv",
                          "class": "bus"}]));
    assert!(!line.contains("c-token") && !line.contains("\"P1\""), "{line}");
}

#[test]
fn a_grid_the_response_calls_dynamic_is_played_in_waves_and_keeps_its_class() {
    // The prompt has no "none left" (a language the text path does not read): the type is the response's.
    let prompt = "Wybierz wszystkie obrazy, na których są przejścia dla pieszych";
    let mut tiles = srcs(3, "a");
    let (mut r, _) = Run::challenged(Policy::default(), shown(3, prompt, "przejścia dla pieszych", P1, &tiles));
    let dynamic = json!(["pmeta", ["/m/014xcs", null, 3, 3, 3, null, "Pedestrian crossing"], null, [1]]);
    r.s.response("C1", &body(&rresp(dynamic, "dynamic", "P1")));
    let st = r.step(300);
    assert_eq!(st.look.as_ref().expect("the round's look").request["text"], "crosswalk");
    r.answer(&st, json!({"class": "crosswalk", "chosen": [2], "scores": vec![0.0; 9]}));
    assert_eq!(r.step(300).clicks, [tile_click(2)]);
    r.clicked();
    assert!(r.step(300).clicks.is_empty(), "no «Verify»: the clicked tile's new image is waited for");
    tiles[2] = "b2".into();
    r.shown = shown(3, prompt, "przejścia dla pieszych", P2, &tiles);   // a wave's probe may see another payload
    r.step(300);
    r.step(300);
    let st = r.step(500);
    let look = st.look.as_ref().expect("the wave's look");
    assert_eq!((look.request["among"].clone(), look.request["text"].clone()), (json!([2]), json!("crosswalk")),
               "the round's class across its waves");
}

#[test]
fn a_multicaptchas_grids_are_4x4_and_the_next_one_gets_its_own_class() {
    let first = shown(4, "Zaznacz wszystkie kwadraty z motocyklami", "motocyklami", P1, &srcs(4, "a"));
    let (mut r, _) = Run::challenged(Policy::default(), first);
    let two = json!(["pmeta", null, null, null, null, [[["/m/04_sv", null, 2, 4, 4], ["/m/0199g", null, 2, 4, 4]]]]);
    r.s.response("C1", &body(&rresp(two, "multicaptcha", "P1")));
    let st = r.step(300);
    let look = st.look.as_ref().expect("the first grid's look");
    assert_eq!((look.request["grid"].clone(), look.request["text"].clone()), (json!(4), json!("motorcycle")));
    r.answer(&st, json!({"class": "motorcycle", "chosen": [], "scores": vec![0.0; 16]}));
    let st = r.step(300);
    assert_eq!(st.clicks.iter().map(|c| c.aim).collect::<Vec<_>>(), [Some("verify")], "«Next»");
    r.clicked();
    // The second grid: the same `p`, its images' id=2.
    r.shown = shown(4, "Zaznacz wszystkie kwadraty z rowerami", "rowerami", &format!("{P1}/2"), &srcs(4, "b"));
    let look = next_look(&mut r);
    assert_eq!((look.request["grid"].clone(), look.request["text"].clone()), (json!(4), json!("bicycle")));
}

#[test]
fn the_next_challenge_after_a_wrong_answer_gets_its_own_from_the_userverify_response() {
    let (mut r, _) = Run::challenged(Policy::default(), shown(3, PL, "autobusy", P1, &srcs(3, "a")));
    r.s.response("C1", &body(&rresp(pmeta("/m/01bjv", 3), "imageselect", "P1")));
    let st = r.step(300);
    r.answer(&st, bus(&[], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [button("verify", VERIFY)]);
    let next = rresp(pmeta("/m/015qff", 3), "imageselect", "P2");
    r.s.response("C1", &body(&json!(["uvresp", "c-token-2", 0, null, null, null, null, next, null, null, null, 0])));
    r.clicked();
    let prompt = "Wybierz wszystkie zdjęcia, na których jest sygnalizacja świetlna";
    r.shown = shown(3, prompt, "sygnalizacja świetlna", P2, &srcs(3, "b"));
    assert_eq!(next_look(&mut r).request["text"], "traffic light");
}

const CROSSING: &str = "Wybierz wszystkie obrazy, na których są przejścia dla pieszych";

fn crossing_response() -> String {
    let dynamic = json!(["pmeta", ["/m/014xcs", null, 3, 3, 3, null, "Pedestrian crossing"], null, [1]]);
    body(&rresp(dynamic, "dynamic", "P1"))
}

#[test]
fn a_grid_whose_first_tile_was_replaced_still_takes_its_responses_class_and_type() {
    // E2c's final review: a dynamic grid's replaced tile shows another picture; any tile of the response's names the
    // grid.
    let mut g = shown(3, CROSSING, "przejścia dla pieszych", P1, &srcs(3, "a"));
    g["payloads"][0] = json!(P2);
    let (mut r, _) = Run::challenged(Policy::default(), g);
    r.s.response("C1", &crossing_response());
    let st = r.step(300);
    assert_eq!(st.look.as_ref().expect("the round's look").request["text"], "crosswalk");
    assert_eq!(st.round.as_ref().map(|x| (x.kind, x.source)), Some(("image-dynamic-3x3", "meta")));
}

#[test]
fn a_late_replacement_after_verify_keeps_the_rounds_class_and_type() {
    // E2c's final review: a tile replaced after «Verify» makes the grid a new one to the outcome; read again, it is
    // still the response's picture.
    let tiles = srcs(3, "a");
    let (mut r, _) = Run::challenged(Policy::default(), shown(3, CROSSING, "przejścia dla pieszych", P1, &tiles));
    r.s.response("C1", &crossing_response());
    let st = r.step(300);
    r.answer(&st, json!({"class": "crosswalk", "chosen": [], "scores": vec![0.0; 9]}));
    assert_eq!(r.step(300).clicks, [button("verify", VERIFY)], "nothing to pick: «Verify»");
    r.clicked();
    let mut late = tiles.clone();
    late[0] = "z0".into();
    let mut g = shown(3, CROSSING, "przejścia dla pieszych", P1, &late);
    g["payloads"][0] = json!(P2);
    r.shown = g;
    let st = (0..40).map(|_| r.step(250)).find(|st| st.round.is_some()).expect("the grid read again");
    let round = st.round.as_ref().unwrap();
    assert_eq!((round.kind, round.source, round.class), ("image-dynamic-3x3", "meta", Some("crosswalk")));
}

#[test]
fn the_latest_response_for_a_picture_wins_and_a_tab_keeps_the_last_grids() {
    // E2c's final review (task 4c's gaps): two responses name one picture — the later one's class; the METAS+1-th grid
    // caught pushes the first one out.
    let (mut r, _) = Run::challenged(Policy::default(), shown(3, PL, "autobusy", P1, &srcs(3, "a")));
    r.s.response("C1", &body(&rresp(pmeta("/m/01bjv", 3), "imageselect", "P1")));
    r.s.response("C1", &body(&rresp(pmeta("/m/015qff", 3), "imageselect", "P1")));
    assert_eq!(r.step(300).look.expect("the round's look").request["text"], "traffic light", "the latest");
    for (more, text) in [(METAS - 1, "bus"), (METAS, "autobusy")] {
        let (mut r, _) = Run::challenged(Policy::default(), shown(3, PL, "autobusy", P1, &srcs(3, "a")));
        r.s.response("C1", &body(&rresp(pmeta("/m/01bjv", 3), "imageselect", "P1")));
        for i in 0..more {
            r.s.response("C1", &body(&rresp(pmeta("/m/0k4j", 3), "imageselect", &format!("Q{i}"))));
        }
        let st = r.step(300);
        assert_eq!(st.look.expect("the round's look").request["text"], text, "{more} grids after it");
    }
}

#[test]
fn a_mid_the_model_does_not_read_is_looked_at_with_no_class_and_reloaded() {
    let taxis = shown(3, "Wybierz wszystkie obrazy, na których są taksówki", "taksówki", P1, &srcs(3, "a"));
    let (mut r, _) = Run::challenged(Policy::default(), taxis);
    r.s.response("C1", &body(&rresp(pmeta("/m/0pg52", 3), "imageselect", "P1")));
    let st = r.step(300);
    assert_eq!(st.look.as_ref().expect("the round's look").request["text"], "/m/0pg52", "no word of the model's");
    r.answer(&st, json!({"class": null, "chosen": [], "scores": []}));
    assert_eq!(r.step(300).clicks, [button("reload", RELOAD)], "as an unknown prompt in E2b (C117)");
}

#[test]
fn without_a_response_for_the_shown_grid_its_prompts_text_tells_it() {
    // No response for the picture shown — missed, another grid's, another frame's, or one the table disagrees with:
    // the text path of E2b, the English words and the English "none left".
    for (frame, payload, n) in [("C1", "P9", 3), ("C2", "P1", 3), ("C1", "P1", 4)] {
        let (mut r, _) = Run::challenged(Policy::default(), shown(n, DYNAMIC, "buses", P1, &srcs(n, "a")));
        r.s.response(frame, &body(&rresp(pmeta("/m/015qff", 3), "imageselect", payload)));
        let st = r.step(300);
        let look = st.look.as_ref().expect("the round's look");
        assert_eq!((look.request["grid"].clone(), look.request["text"].clone()), (json!(n), json!("buses")),
                   "{frame} {payload} {n}x{n}");
        let round = st.round.as_ref().expect("the round");
        assert_eq!((round.source, round.class), ("text", None));
        if n == 3 {
            r.answer(&st, bus(&[2], &[0.0; 9]));
            assert_eq!(r.step(300).clicks, [tile_click(2)]);
            r.clicked();
            assert!(r.step(300).clicks.is_empty(), "dynamic by the prompt's \"none left\": a wave, not «Verify»");
        }
    }
}

#[test]
fn only_a_response_of_the_known_shape_names_grids() {
    use ombra_captcha::grid::metas;
    let m = metas("C1", &body(&rresp(pmeta("/m/015qff", 4), "tileselect", "P1")));
    assert_eq!(m.iter().map(|m| (m.payload.as_str(), m.kind, m.mid.as_str(), m.class)).collect::<Vec<_>>(),
               [(P1, "image-grid-4x4", "/m/015qff", Some("traffic light"))]);
    assert_eq!(m[0].frame, "C1");
    let two = json!(["pmeta", null, null, null, null, [[["/m/04_sv", null, 2, 4, 4], ["/m/0199g", null, 2, 4, 4]]]]);
    let m = metas("C1", &body(&rresp(two, "multicaptcha", "P1")));
    assert_eq!(m.iter().map(|m| (m.payload.clone(), m.class)).collect::<Vec<_>>(),
               [(P1.to_string(), Some("motorcycle")), (format!("{P1}/2"), Some("bicycle"))]);
    // Fields the module does not read may come and go: more at the end, more in pmeta, no prefix.
    let mut more = rresp(pmeta("/m/0k4j", 3), "imageselect", "P1");
    more.as_array_mut().unwrap().extend([json!({"new": 1}), json!([1, 2])]);
    more[4].as_array_mut().unwrap().push(json!("extra"));
    assert_eq!(metas("C1", &more.to_string()).len(), 1);
    // Nothing else names a grid.
    let mut short = rresp(pmeta("/m/0k4j", 3), "imageselect", "P1");
    short.as_array_mut().unwrap().truncate(9);
    let bad_multi =
        json!(["pmeta", null, null, null, null, [[["/m/04_sv", null, 2, 4, 4], ["/m/0199g", null, 2, 3, 3]]]]);
    for b in [
        body(&json!(["rresp", "c-token", null, 120, null, "nocaptcha", null, null, "s8", "s9", null, 0])),
        body(&json!(["uvresp", "token", 1, 120, null, null, null, null, null, "s9", null, 0])),   // a pass
        body(&json!(["dresp", "c-token", null, null, null, "s5"])),                                // replaceimage
        body(&rresp(pmeta("/m/015qff", 3), "tileselect", "P1")),                                   // type and table
        body(&rresp(pmeta("/m/015qff", 4), "dynamic", "P1")),
        body(&rresp(pmeta("/m/015qff", 3), "audio", "P1")),                                        // a type unknown
        body(&rresp(json!(["pmeta", [42, null, 3, 3, 3]]), "imageselect", "P1")),                  // no MID
        body(&rresp(json!(["pmeta", ["/m/015qff", null, 3, "3", 3]]), "imageselect", "P1")),
        body(&rresp(json!(["meta", ["/m/015qff", null, 3, 3, 3]]), "imageselect", "P1")),
        body(&rresp(pmeta("/m/015qff", 3), "imageselect", "")),                                    // no payload
        body(&rresp(bad_multi, "multicaptcha", "P1")),
        body(&short),
        body(&json!({"rresp": 1})),
        ")]}'\n[\"rresp\", \"c-token\"".into(),
        String::new(),
        "<!doctype html>".into(),
    ] {
        assert!(metas("C1", &b).is_empty(), "{b}");
    }
}

#[test]
fn the_policys_types_are_checked_by_the_rounds_own_kind() {
    // Plan E2c, task 4c (Codex's review): the detector reads the Polish dynamic grid's prompt as a static 3x3; a policy
    // that allows the dynamic grid only plays it by the response's type, and fails a static one at its round.
    let p = Policy::parse(r#"{"types": ["checkbox", "image-dynamic-3x3"]}"#).unwrap();
    let prompt = "Wybierz wszystkie obrazy, na których są przejścia dla pieszych";
    let dynamic = json!(["pmeta", ["/m/014xcs", null, 3, 3, 3, null, "Pedestrian crossing"], null, [1]]);
    let (mut r, st) = Run::challenged(p.clone(), shown(3, prompt, "przejścia dla pieszych", P1, &srcs(3, "a")));
    assert_eq!(names(&st), ["captchaSolving"], "let in: either 3x3 type");
    r.s.response("C1", &body(&rresp(dynamic, "dynamic", "P1")));
    let st = r.step(300);
    assert!(st.events.is_empty() && st.look.is_some(), "played by the response's type");
    assert_eq!(st.round.as_ref().map(|x| x.kind), Some("image-dynamic-3x3"));

    let (mut r, _) = Run::challenged(p, shown(3, PL, "autobusy", P1, &srcs(3, "a")));
    r.s.response("C1", &body(&rresp(pmeta("/m/01bjv", 3), "imageselect", "P1")));
    let st = r.step(300);
    assert_eq!((names(&st), ev(&st, 0)["reason"].clone()), (vec!["captchaFailed".to_string()], json!("unsupported-task")),
               "a static 3x3 the types leave out: at its round");
    assert!(st.look.is_none() && st.round.is_none());
}

#[test]
fn a_tile_click_the_browser_did_not_press_ends_as_a_made_one_as_before_stage_4c() {
    // Plan E4c (Codex review): outside a GeeTest board Solver::unpressed is Solver::clicked — a grid's round goes on as
    // the lab's after a click that did not land (E2b).
    let (mut r, _) = Run::challenged(Policy::default(), grid(3, STATIC, &srcs(3, "a")));
    let st = r.step(300);
    r.answer(&st, bus(&[1, 5], &[0.0; 9]));
    assert_eq!(r.step(300).clicks, [tile_click(1)]);
    r.s.unpressed(r.now, 1, r.play);
    assert_eq!(r.step(300).clicks, [tile_click(5)], "the next tile, as after clicked");
}
