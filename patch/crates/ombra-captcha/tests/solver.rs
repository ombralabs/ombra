use ombra_captcha::detector::{Detector, Observation};
use ombra_captcha::event::{CaptchaInfo, Event, State};
use ombra_captcha::policy::Policy;
use ombra_captcha::signatures::Point;
use ombra_captcha::solver::{Click, Solver, Step, LOST_CLICK_MS, SELF_PASS_MS, SETTLE_MS};
use serde_json::{json, Value};

fn captcha(id: u32, vendor: &str, state: State) -> CaptchaInfo {
    CaptchaInfo {
        id,
        frame_id: format!("W{id}"),
        vendor: vendor.into(),
        variant: "checkbox".into(),
        task_type: "checkbox".into(),
        state,
        bbox: None,
        click: Some(Point { x: 27.0, y: 37.0 }),
        ready: true,
        rounds: 0,
        rejections: 0,
        suspected_hard_mode: false,
        challenge: Some(format!("C{id}")),
        challenge_document: 1,
        board: None,
        slide: None,
        element: None,
        task_served: false,
    }
}
fn one(c: &CaptchaInfo) -> &[CaptchaInfo] {
    std::slice::from_ref(c)
}
fn with(c: &CaptchaInfo, state: State) -> CaptchaInfo {
    CaptchaInfo { state, ..c.clone() }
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
/// The widget's click of `captcha` in the attempt of generation `play`.
fn click(id: u32, play: u64) -> Vec<Click> {
    vec![Click { captcha: id, frame_id: format!("W{id}"), x: 27.0, y: 37.0, aim: None, tile: None, play, drag: None }]
}

#[test]
fn a_ready_checkbox_is_clicked_after_a_pause_and_its_pass_ends_the_series() {
    let p = Policy::default();
    let mut s = Solver::new();
    let a = captcha(1, "recaptcha", State::Ready);
    let st = s.step(1_000, one(&a), &p, true, false);
    assert_eq!(names(&st), ["captchaSolving"]);
    assert_eq!((ev(&st, 0)["strategy"].clone(), ev(&st, 0)["attempt"].clone()), (json!("behavioral"), json!(1)));
    assert!(st.hold && st.clicks.is_empty(), "the client's input waits from the series' start");
    assert!(s.step(1_000 + SETTLE_MS - 1, one(&a), &p, true, false).clicks.is_empty(), "a person's pause first");
    let st = s.step(1_000 + SETTLE_MS, one(&a), &p, true, false);
    assert_eq!(st.clicks, click(1, 1));
    assert!(st.events.is_empty() && st.hold);
    s.clicked(4_200, 1, 1);
    assert_eq!(s.step(4_500, one(&a), &p, true, false), Step { hold: true, ..Step::default() });
    let st = s.step(5_000, &[with(&a, State::Solved)], &p, true, false);
    assert_eq!(names(&st), ["captchaSolved"]);
    let e = ev(&st, 0);
    assert_eq!((e["durationMs"].clone(), e["attempts"].clone(), e["rounds"].clone(), e["strategy"].clone()),
               (json!(4_000), json!(1), json!(0), json!("behavioral")));
    assert_eq!(e["captcha"]["state"], "solved");
    assert!(!st.hold, "the client's input goes on");
    assert_eq!(s.step(9_000, &[with(&a, State::Solved)], &p, true, false), Step::default(), "no new series for a pass");
}

#[test]
fn turnstile_gets_its_window_to_pass_by_itself_first() {
    let p = Policy::default();
    let t = captcha(1, "turnstile", State::Ready);
    let mut s = Solver::new();
    assert_eq!(names(&s.step(0, one(&t), &p, true, false)), ["captchaSolving"]);
    assert!(s.step(SELF_PASS_MS - 1, one(&t), &p, true, false).clicks.is_empty());
    let st = s.step(5_000, &[with(&t, State::Solved)], &p, true, false);
    assert_eq!(names(&st), ["captchaSolved"]);
    assert_eq!(ev(&st, 0)["attempts"], 1);

    let mut s = Solver::new();
    s.step(0, one(&t), &p, true, false);
    assert!(s.step(SELF_PASS_MS - 1, one(&t), &p, true, false).clicks.is_empty());
    assert_eq!(s.step(SELF_PASS_MS, one(&t), &p, true, false).clicks, click(1, 1), "no pass by itself: the click");
}

#[test]
fn a_lost_click_is_clicked_again_while_attempts_and_budget_are_left() {
    let p = Policy::default(); // 50 000 ms, 3 attempts (C23)
    let a = captcha(1, "hcaptcha", State::Ready);
    let l = [a.clone()];
    let mut s = Solver::new();
    s.step(0, &l, &p, true, false);
    assert_eq!(s.step(2_500, &l, &p, true, false).clicks, click(1, 1));
    s.clicked(3_000, 1, 1);
    assert!(s.step(3_000 + LOST_CLICK_MS - 1, &l, &p, true, false).events.is_empty());
    let st = s.step(3_000 + LOST_CLICK_MS, &l, &p, true, false);
    assert_eq!(names(&st), ["captchaSolving"]);
    assert_eq!(ev(&st, 0)["attempt"], 2);
    assert!(st.clicks.is_empty(), "the widget drawn, then a person's pause, as the first time");
    assert!(s.step(11_500, &l, &p, true, false).clicks.is_empty());
    assert_eq!(s.step(14_000, &l, &p, true, false).clicks, click(1, 2));
    s.clicked(14_500, 1, 2);
    assert_eq!(ev(&s.step(22_500, &l, &p, true, false), 0)["attempt"], 3);
    s.step(23_000, &l, &p, true, false);
    assert_eq!(s.step(25_500, &l, &p, true, false).clicks, click(1, 3));
    s.clicked(26_000, 1, 3);
    let st = s.step(34_000, &l, &p, true, false);
    assert!(st.events.is_empty() && st.clicks.is_empty() && st.hold, "no attempt left: a late pass may still come");
    assert!(s.step(49_999, &l, &p, true, false).events.is_empty());
    let st = s.step(50_000, &l, &p, true, false);
    assert_eq!(names(&st), ["captchaFailed"]);
    let e = ev(&st, 0);
    assert_eq!((e["reason"].clone(), e["attempts"].clone(), e["strategies"].clone(), e["durationMs"].clone()),
               (json!("attempts"), json!(3), json!(["behavioral"]), json!(50_000)));
    assert!(!st.hold);
}

#[test]
fn no_attempt_without_budget_for_it() {
    let p = policy(r#"{"timeBudgetMs": 15000}"#);
    let l = [captcha(1, "recaptcha", State::Ready)];
    let mut s = Solver::new();
    s.step(0, &l, &p, true, false);
    s.step(2_500, &l, &p, true, false);
    s.clicked(3_000, 1, 1);
    let st = s.step(11_000, &l, &p, true, false);
    assert!(st.events.is_empty() && st.clicks.is_empty(), "4 s left: no attempt");
    let st = s.step(15_000, &l, &p, true, false);
    assert_eq!(names(&st), ["captchaFailed"]);
    assert_eq!((ev(&st, 0)["reason"].clone(), ev(&st, 0)["attempts"].clone()), (json!("budget"), json!(1)));
}

#[test]
fn a_task_the_module_does_not_play_fails_at_once() {
    let p = Policy::default();
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    s.step(2_500, one(&a), &p, true, false);
    s.clicked(3_000, 1, 1);
    let audio = CaptchaInfo { task_type: "audio".into(), rounds: 1, ..with(&a, State::Challenge) };
    let st = s.step(4_000, &[audio], &p, true, false);
    assert_eq!(names(&st), ["captchaFailed"]);
    let e = ev(&st, 0);
    assert_eq!((e["reason"].clone(), e["attempts"].clone(), e["captcha"]["taskType"].clone(), e["strategies"].clone()),
               (json!("unsupported-task"), json!(1), json!("audio"), json!(["behavioral"])));
    assert!(!st.hold);
    assert_eq!(s.step(9_000, one(&a), &p, true, false), Step::default(), "a failed captcha gets no series of itself");

    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    let st = s.step(1_000, &[with(&a, State::Blocked)], &p, true, false);
    assert_eq!(ev(&st, 0)["reason"], "blocked");
}

#[test]
fn a_captcha_gone_mid_series_fails_once_and_frees_the_tab() {
    let p = Policy::default();
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    assert_eq!(s.step(2_500, one(&a), &p, true, false).clicks, click(1, 1));
    let st = s.step(3_000, &[], &p, true, false);
    assert_eq!(names(&st), ["captchaFailed"]);
    assert_eq!((ev(&st, 0)["reason"].clone(), ev(&st, 0)["captcha"]["id"].clone()), (json!("gone"), json!(1)));
    assert_eq!(st.cancel, [1], "the click still with the browser is called off");
    assert!(!st.hold);
    s.clicked(3_200, 1, 1);
    assert_eq!(s.step(3_500, &[], &p, true, false), Step::default(), "once");
    let b = captcha(2, "recaptcha", State::Ready);
    let st = s.step(4_000, &[b], &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["captcha"]["id"].clone()), (vec!["captchaSolving".to_string()], json!(2)));
}

#[test]
fn nothing_starts_with_the_policy_off_or_without_a_client_but_a_request_does() {
    let a = captcha(1, "recaptcha", State::Ready);
    let l = [a.clone()];
    let off = policy(r#"{"enabled": false}"#);
    let mut s = Solver::new();
    assert_eq!(s.step(0, &l, &off, true, false), Step::default());
    assert_eq!(s.step(0, &l, &Policy::default(), false, false), Step::default(), "no client, no manual mode");
    let mut later = Solver::new();
    assert_eq!(later.step(0, &l, &off, true, false), Step::default());
    assert_eq!(names(&later.step(500, &l, &Policy::default(), true, false)), ["captchaSolving"],
               "turned on later (the matrix's module arm): a captcha already ready gets its series");
    assert_eq!(names(&Solver::new().step(0, &l, &policy(r#"{"manualMode": true}"#), false, false)), ["captchaSolving"]);

    assert_eq!(s.request(&l, &off, None, Some(2)), 0);
    assert_eq!(s.request(&l, &off, Some("W9"), None), 0);
    assert_eq!(s.request(&l, &policy(r#"{"types": ["image-grid-3x3"]}"#), None, None), 0);
    assert_eq!(s.request(&l, &policy(r#"{"types": []}"#), None, None), 0);
    assert_eq!(s.step(100, &l, &off, true, false), Step::default());
    assert_eq!(s.request(&l, &off, Some("W1"), Some(1)), 1);
    let st = s.step(200, &l, &off, true, false);
    assert_eq!(names(&st), ["captchaSolving"], "asked for: solved with the policy off");
    assert_eq!(s.step(2_700, &l, &off, true, false).clicks, click(1, 1));
    assert_eq!(s.request(&l, &off, None, None), 1, "the series under way goes on");

    let auto = policy(r#"{"types": ["image-grid-3x3"]}"#);
    assert_eq!(Solver::new().step(0, &l, &auto, true, false), Step::default(), "types leave the checkbox out");
    let mut no_point = a.clone();
    no_point.click = None;
    assert_eq!(Solver::new().step(0, &[no_point], &Policy::default(), true, false), Step::default(), "nothing to click");
}

#[test]
fn two_captchas_take_turns_in_detection_order() {
    let p = Policy::default();
    let (a, b) = (captcha(1, "recaptcha", State::Ready), captcha(2, "hcaptcha", State::Ready));
    let mut s = Solver::new();
    let st = s.step(0, &[a.clone(), b.clone()], &p, true, false);
    assert_eq!(ev(&st, 0)["captcha"]["id"], 1);
    assert_eq!(s.step(2_500, &[a.clone(), b.clone()], &p, true, false).clicks, click(1, 1));
    s.clicked(3_000, 1, 1);
    let st = s.step(4_000, &[with(&a, State::Solved), b.clone()], &p, true, false);
    assert_eq!(names(&st), ["captchaSolved", "captchaSolving"], "no client waits: the next one at once");
    assert_eq!(ev(&st, 1)["captcha"]["id"], 2);
    assert!(st.hold);
    assert_eq!(s.step(6_500, &[with(&a, State::Solved), b], &p, true, false).clicks, click(2, 2));
}

#[test]
fn a_waiting_client_goes_before_the_next_series() {
    let p = Policy::default();
    let (a, b) = (captcha(1, "recaptcha", State::Ready), captcha(2, "recaptcha", State::Ready));
    let mut s = Solver::new();
    s.step(0, &[a.clone(), b.clone()], &p, true, false);
    s.step(2_500, &[a.clone(), b.clone()], &p, true, true);
    s.clicked(3_000, 1, 1);
    let both = [with(&a, State::Solved), b.clone()];
    let st = s.step(4_000, &both, &p, true, true);
    assert_eq!(names(&st), ["captchaSolved"], "a client command waits: it goes first");
    assert!(!st.hold, "the input is let go");
    assert_eq!(s.step(4_500, &both, &p, true, true), Step::default(), "still draining");
    let st = s.step(5_000, &both, &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["captcha"]["id"].clone()), (vec!["captchaSolving".to_string()], json!(2)));
    assert!(st.hold);
    let mut asked = Solver::new();
    assert_eq!(asked.request(one(&a), &policy(r#"{"enabled": false}"#), None, None), 1);
    assert_eq!(asked.step(0, one(&a), &p, true, true), Step::default(), "a request waits for the drain too");
    assert_eq!(names(&asked.step(500, one(&a), &p, true, false)), ["captchaSolving"]);
}

#[test]
fn a_series_ended_mid_click_calls_the_click_off() {
    let p = policy(r#"{"timeBudgetMs": 5000}"#);
    let t = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(0, one(&t), &p, true, false);
    assert_eq!(s.step(2_500, one(&t), &p, true, false).clicks, click(1, 1));
    let st = s.step(2_800, &[with(&t, State::Solved)], &p, true, false);
    assert_eq!((names(&st), st.cancel.clone()), (vec!["captchaSolved".to_string()], vec![1]),
               "passed while the hand was on its way: no press");
    let mut s = Solver::new();
    s.step(0, one(&t), &p, true, false);
    s.step(2_500, one(&t), &p, true, false);
    let st = s.step(5_000, one(&t), &p, true, false);
    assert_eq!((ev(&st, 0)["reason"].clone(), st.cancel.clone()), (json!("budget"), vec![1]));
    let mut s = Solver::new();
    s.step(0, one(&t), &p, true, false);
    s.step(2_500, one(&t), &p, true, false);
    s.clicked(3_000, 1, 1);
    let st = s.step(3_500, &[with(&t, State::Solved)], &p, true, false);
    assert!(st.cancel.is_empty(), "the click was over: nothing to call off");
}

#[test]
fn a_request_after_a_failure_is_a_new_series_with_a_new_budget() {
    let p = policy(r#"{"timeBudgetMs": 15000}"#);
    let a = captcha(1, "recaptcha", State::Ready);
    let l = [a.clone()];
    let mut s = Solver::new();
    s.step(0, &l, &p, true, false);
    s.step(2_500, &l, &p, true, false);
    s.clicked(3_000, 1, 1);
    assert_eq!(ev(&s.step(15_000, &l, &p, true, false), 0)["reason"], "budget");
    assert_eq!(s.step(20_000, &l, &p, true, false), Step::default());
    assert_eq!(s.request(&l, &p, None, None), 1);
    let st = s.step(20_000, &l, &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["attempt"].clone()), (vec!["captchaSolving".to_string()], json!(1)));
    assert_eq!(s.step(22_500, &l, &p, true, false).clicks, click(1, 2));
    s.clicked(23_000, 1, 2);
    assert!(s.step(34_999, &l, &p, true, false).events.is_empty(), "the budget counts from the request");
    assert_eq!(ev(&s.step(35_000, &l, &p, true, false), 0)["reason"], "budget");
}

#[test]
fn an_expired_pass_is_solved_again() {
    let p = Policy::default();
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    s.step(2_500, one(&a), &p, true, false);
    s.clicked(3_000, 1, 1);
    s.step(4_000, &[with(&a, State::Solved)], &p, true, false);
    let st = s.step(130_000, &[with(&a, State::Expired)], &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["attempt"].clone()), (vec!["captchaSolving".to_string()], json!(1)));
    assert_eq!(s.step(132_500, &[with(&a, State::Expired)], &p, true, false).clicks, click(1, 2));
}

#[test]
fn an_asked_for_captcha_waits_for_its_widget() {
    let p = policy(r#"{"enabled": false}"#);
    let a = captcha(1, "recaptcha", State::Loading);
    let mut s = Solver::new();
    assert_eq!(s.request(one(&a), &p, None, None), 1);
    assert_eq!(names(&s.step(0, one(&a), &p, true, false)), ["captchaSolving"]);
    assert!(s.step(10_000, one(&a), &p, true, false).clicks.is_empty(), "no click into a widget not drawn yet");
    assert!(s.step(10_500, &[with(&a, State::Ready)], &p, true, false).clicks.is_empty());
    assert_eq!(s.step(13_000, &[with(&a, State::Ready)], &p, true, false).clicks, click(1, 1));
}

#[test]
fn the_detectors_captchas_drive_the_solver() {
    let anchor = "https://www.google.com/recaptcha/api2/anchor?ar=1&k=6LeI&co=aHR0cA..&hl=en&v=pC&size=normal&cb=a";
    let mut d = Detector::builtin();
    for o in [
        json!({"kind": "navigation", "frame": "F0", "url": "https://site.test/", "status": 200}),
        json!({"kind": "frame", "frame": "F0", "url": "https://site.test/", "main": true}),
        json!({"kind": "frame", "frame": "A", "parent": "F0", "url": anchor, "committed": true,
               "bbox": {"x": 10.0, "y": 20.0, "width": 304.0, "height": 78.0}}),
        json!({"kind": "probe", "frame": "A", "role": "widget",
               "result": {"present": true, "ready": true, "checked": false, "blockText": ""}}),
    ] {
        d.observe(0, serde_json::from_value::<Observation>(o).unwrap());
    }
    let mut s = Solver::new();
    let st = s.step(0, &d.captchas(), &Policy::default(), true, false);
    assert_eq!(ev(&st, 0)["captcha"]["state"], "ready");
    assert_eq!(s.step(2_500, &d.captchas(), &Policy::default(), true, false).clicks,
               [Click { captcha: 1, frame_id: "A".into(), x: 27.0, y: 37.0, aim: None, tile: None, play: 1, drag: None }]);
}

#[test]
fn the_step_serializes_as_the_glue_and_the_domain_read_it() {
    let st = Step {
        events: vec![Event::CaptchaFailed {
            captcha: captcha(1, "recaptcha", State::Ready),
            attempts: 2,
            strategies: vec!["behavioral".into()],
            duration_ms: 41_200,
            reason: "attempts".into(),
        }],
        cancel: vec![1],
        clicks: click(1, 1),
        hold: true,
        ..Step::default()
    };
    let v: Value = serde_json::from_str(&st.to_json()).unwrap();
    let e = &v["events"][0];
    assert_eq!((e["event"].clone(), e["durationMs"].clone(), e["strategies"].clone(), e["captcha"]["frameId"].clone()),
               (json!("captchaFailed"), json!(41_200), json!(["behavioral"]), json!("W1")));
    assert_eq!(v["clicks"][0], json!({"captcha": 1, "frameId": "W1", "x": 27.0, "y": 37.0, "play": 1}));
    assert_eq!((v["hold"].clone(), v["cancel"].clone()), (json!(true), json!([1])));
    let solving = Event::CaptchaSolving { captcha: captcha(1, "recaptcha", State::Ready), strategy: "behavioral".into(), attempt: 2 };
    let v = serde_json::to_value(solving).unwrap();
    assert_eq!((v["event"].clone(), v["attempt"].clone()), (json!("captchaSolving"), json!(2)));
}

fn recaptcha_after_a_pass(d: &mut Detector) {
    let anchor = "https://www.google.com/recaptcha/api2/anchor?ar=1&k=6LeI&co=aHR0cA..&hl=en&v=pC&size=normal&cb=a";
    for (t, o) in [
        (0, json!({"kind": "navigation", "frame": "F0", "url": "https://site.test/", "status": 200})),
        (0, json!({"kind": "frame", "frame": "F0", "url": "https://site.test/", "main": true})),
        (0, json!({"kind": "frame", "frame": "A", "parent": "F0", "url": anchor, "committed": true,
                   "bbox": {"x": 10.0, "y": 20.0, "width": 304.0, "height": 78.0}})),
    ] {
        d.observe(t, serde_json::from_value::<Observation>(o).unwrap());
    }
    widget(d, true, true, false);
    widget(d, true, true, true);
}
fn widget(d: &mut Detector, present: bool, ready: bool, checked: bool) {
    let o = json!({"kind": "probe", "frame": "A", "role": "widget",
                   "result": {"present": present, "ready": ready, "checked": checked, "blockText": ""}});
    d.observe(0, serde_json::from_value::<Observation>(o).unwrap());
}

#[test]
fn an_expired_pass_is_clicked_only_once_the_widget_is_drawn_again() {
    let p = Policy::default();
    let mut d = Detector::builtin();
    recaptcha_after_a_pass(&mut d);
    assert_eq!(d.captchas()[0].state, State::Solved);
    widget(&mut d, false, false, false);
    assert_eq!(d.captchas()[0].state, State::Expired);
    let mut s = Solver::new();
    assert_eq!(names(&s.step(0, &d.captchas(), &p, true, false)), ["captchaSolving"]);
    assert!(s.step(2_500, &d.captchas(), &p, true, false).clicks.is_empty(), "the widget is not drawn: no click");
    assert!(s.step(20_000, &d.captchas(), &p, true, false).clicks.is_empty());
    widget(&mut d, true, true, false);
    assert!(s.step(21_000, &d.captchas(), &p, true, false).clicks.is_empty(), "drawn: the pause first");
    assert_eq!(s.step(23_500, &d.captchas(), &p, true, false).clicks.len(), 1);
}

#[test]
fn a_pass_seen_after_a_failure_arms_the_restart_on_expiry() {
    let p = policy(r#"{"timeBudgetMs": 15000}"#);
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    s.step(2_500, one(&a), &p, true, false);
    s.clicked(3_000, 1, 1);
    assert_eq!(ev(&s.step(15_000, one(&a), &p, true, false), 0)["reason"], "budget");
    assert_eq!(s.step(16_000, one(&a), &p, true, false), Step::default());
    assert_eq!(s.step(17_000, &[with(&a, State::Solved)], &p, true, false), Step::default());
    let st = s.step(130_000, &[with(&a, State::Expired)], &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["attempt"].clone()), (vec!["captchaSolving".to_string()], json!(1)));
}

#[test]
fn a_pass_first_seen_after_the_deadline_is_still_a_pass() {
    let p = Policy::default();
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    s.step(2_500, one(&a), &p, true, false);
    s.clicked(3_000, 1, 1);
    assert!(s.step(49_999, one(&a), &p, true, false).events.is_empty());
    let st = s.step(50_500, &[with(&a, State::Solved)], &p, true, false);
    assert_eq!(names(&st), ["captchaSolved"]);
    assert_eq!(ev(&st, 0)["durationMs"], 50_500);
}

#[test]
fn one_attempt_allowed_is_one_attempt() {
    let p = policy(r#"{"maxAttempts": 1}"#);
    let l = [captcha(1, "recaptcha", State::Ready)];
    let mut s = Solver::new();
    s.step(0, &l, &p, true, false);
    s.step(2_500, &l, &p, true, false);
    s.clicked(3_000, 1, 1);
    let st = s.step(12_000, &l, &p, true, false);
    assert!(st.events.is_empty() && st.clicks.is_empty() && st.hold, "no second attempt");
    let st = s.step(50_000, &l, &p, true, false);
    assert_eq!((ev(&st, 0)["reason"].clone(), ev(&st, 0)["attempts"].clone()), (json!("attempts"), json!(1)));
}

#[test]
fn the_reclick_boundary_is_ten_seconds_of_budget_left() {
    // Lost at 3 000 + 8 000 = 11 000; the budget ends at 21 000: exactly 10 000 left re-clicks, 1 ms less does not.
    let l = [captcha(1, "recaptcha", State::Ready)];
    let run = |budget: u32| {
        let p = policy(&format!(r#"{{"timeBudgetMs": {budget}}}"#));
        let mut s = Solver::new();
        s.step(0, &l, &p, true, false);
        s.step(2_500, &l, &p, true, false);
        s.clicked(3_000, 1, 1);
        s.step(11_000, &l, &p, true, false)
    };
    let st = run(21_000);
    assert_eq!((names(&st), ev(&st, 0)["attempt"].clone()), (vec!["captchaSolving".to_string()], json!(2)));
    assert!(run(20_999).events.is_empty());
}

#[test]
fn a_block_during_a_series_ends_it_and_calls_the_pending_click_off() {
    let p = Policy::default();
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    assert_eq!(s.step(2_500, one(&a), &p, true, false).clicks, click(1, 1));
    let st = s.step(2_800, &[with(&a, State::Blocked)], &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["reason"].clone(), st.cancel.clone()), (vec!["captchaFailed".to_string()], json!("blocked"), vec![1]));
    assert!(!st.hold);
}

#[test]
fn a_hidden_tab_starts_nothing_and_its_series_pauses_with_its_budget_running() {
    // Review M3 (final E2a): headed, a tab nobody sees (behind another one, its window hidden) takes no person's click.
    let p = policy(r#"{"timeBudgetMs": 20000}"#);
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.set_hidden(true);
    assert_eq!(s.step(0, one(&a), &p, true, false), Step::default(), "no series in a hidden tab");
    assert_eq!(s.request(one(&a), &p, None, None), 1);
    assert_eq!(s.step(500, one(&a), &p, true, false), Step::default(), "nor the one a client asked for");
    s.set_hidden(false);
    assert_eq!(names(&s.step(1_000, one(&a), &p, true, false)), ["captchaSolving"], "shown: it starts");
    s.set_hidden(true);
    let st = s.step(1_000 + SETTLE_MS, one(&a), &p, true, false);
    assert!(st.clicks.is_empty() && st.events.is_empty() && st.hold, "hidden again: the series pauses, input held");
    s.set_hidden(false);
    assert!(s.step(1_000 + SETTLE_MS + 500, one(&a), &p, true, false).clicks.is_empty(), "a person's pause first");
    assert_eq!(s.step(1_000 + 2 * SETTLE_MS + 500, one(&a), &p, true, false).clicks, click(1, 1));
    let mut h = Solver::new();
    h.step(0, one(&a), &p, true, false);
    h.set_hidden(true);
    let st = h.step(20_000, one(&a), &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["reason"].clone()), (vec!["captchaFailed".to_string()], json!("budget")),
               "the budget runs while the tab is hidden");
}

#[test]
fn a_persons_input_holds_off_the_series_for_manual_resume_ms() {
    // Plan E2c (spec 5.5): a person's input of the OS reached the tab — no series starts until manualResumeMs (3000)
    // of quiet; a client's series pauses too (its real input is blocked anyway, D31: if it got in, a person is there).
    let p = Policy::default();
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.input(0, false);
    assert_eq!(s.step(0, one(&a), &p, true, false), Step::default(), "no series while the person works");
    assert_eq!(s.step(2_999, one(&a), &p, true, false), Step::default());
    let st = s.step(3_000, one(&a), &p, true, false);
    assert_eq!((names(&st), st.paused, st.hold), (vec!["captchaSolving".to_string()], false, true),
               "quiet for manualResumeMs: it starts");
    let mut off = Solver::new();
    off.input(0, false);
    assert_eq!(names(&off.step(0, one(&a), &policy(r#"{"manualResumeMs": 0}"#), true, false)), ["captchaSolving"],
               "manualResumeMs 0: no pause");
}

#[test]
fn a_click_called_off_by_a_persons_input_comes_again_in_the_same_attempt() {
    let p = Policy::default();
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    assert_eq!(s.step(SETTLE_MS, one(&a), &p, true, false).clicks, click(1, 1));
    s.input(2_600, true); // the browser called the click off before its press
    let st = s.step(2_600, one(&a), &p, true, false);
    assert!(st.clicks.is_empty() && st.events.is_empty() && st.cancel.is_empty(), "the browser called it off itself");
    assert!(st.paused && st.hold, "paused: the client's input still waits for the series (C10), the budget bounds it");
    assert!(s.step(5_599, one(&a), &p, true, false).clicks.is_empty(), "the pause");
    let st = s.step(5_600, one(&a), &p, true, false);
    assert!(st.clicks.is_empty() && st.events.is_empty() && !st.paused && st.hold, "resumed: a person's pause first");
    let st = s.step(5_600 + SETTLE_MS, one(&a), &p, true, false);
    assert_eq!((st.clicks.clone(), st.events.len()), (click(1, 2), 0), "the same attempt clicks again, a new generation");
    s.clicked(8_200, 1, 1);
    assert!(s.step(8_200 + LOST_CLICK_MS, one(&a), &p, true, false).events.is_empty(),
            "a late end of the called-off click is dropped: no lost click, no second attempt");
    s.clicked(16_300, 1, 2);
    let st = s.step(16_500, &[with(&a, State::Solved)], &p, true, false);
    assert_eq!(names(&st), ["captchaSolved"]);
    assert_eq!((ev(&st, 0)["attempts"].clone(), ev(&st, 0)["durationMs"].clone()), (json!(1), json!(16_500)));
}

#[test]
fn a_click_whose_press_went_out_goes_on_to_its_end_in_a_pause() {
    // The person's input came between the press and its release: the click is made, nothing is clicked twice.
    let p = Policy::default();
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    s.step(SETTLE_MS, one(&a), &p, true, false);
    s.input(2_600, false);
    let st = s.step(2_600, one(&a), &p, true, false);
    assert!(st.cancel.is_empty() && st.clicks.is_empty() && st.paused);
    s.clicked(2_700, 1, 1);
    assert!(s.step(3_000, one(&a), &p, true, false).events.is_empty(), "verified as any click");
    let st = s.step(3_500, &[with(&a, State::Solved)], &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["attempts"].clone()), (vec!["captchaSolved".to_string()], json!(1)));
}

#[test]
fn the_budget_runs_on_in_a_pause_and_a_pass_meanwhile_ends_the_series() {
    let p = policy(r#"{"timeBudgetMs": 20000}"#);
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    s.input(1_000, false);
    let st = s.step(1_500, &[with(&a, State::Solved)], &p, true, false);
    assert_eq!(names(&st), ["captchaSolved"], "the person solved it meanwhile: a pass");
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    for t in (1_000..20_000).step_by(2_000) {
        s.input(t, false);
        assert!(s.step(t, one(&a), &p, true, false).clicks.is_empty(), "the person never stops: no click");
    }
    let st = s.step(20_000, one(&a), &p, true, false);
    assert_eq!((names(&st), ev(&st, 0)["reason"].clone()), (vec!["captchaFailed".to_string()], json!("budget")));
}

#[test]
fn a_series_started_without_a_client_by_manual_mode_is_manual_for_the_indicator() {
    let manual = policy(r#"{"manualMode": true}"#);
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    let st = s.step(0, one(&a), &manual, false, false);
    assert_eq!((names(&st), st.manual, st.hold), (vec!["captchaSolving".to_string()], true, true));
    let v: Value = serde_json::from_str(&st.to_json()).unwrap();
    assert_eq!((v["manual"].clone(), v["paused"].clone()), (json!(true), json!(false)), "as the glue reads them");
    s.input(1_000, false);
    let st = s.step(1_000, one(&a), &manual, false, false);
    assert!(st.manual && st.paused, "the indicator stays through the pause");
    let st = s.step(9_000, &[with(&a, State::Solved)], &manual, false, false);
    assert_eq!((names(&st), st.manual, st.paused), (vec!["captchaSolved".to_string()], false, false), "over: no indicator");

    assert!(!Solver::new().step(0, one(&a), &manual, true, false).manual, "a client drives the tab: not manual");
    let mut asked = Solver::new();
    assert_eq!(asked.request(one(&a), &Policy::default(), None, None), 1);
    let st = asked.step(0, one(&a), &manual, false, false);
    assert!(names(&st) == ["captchaSolving"] && !st.manual, "asked for by solveCaptcha: a client's series");
}

#[test]
fn a_click_being_settled_is_settled_afresh_after_a_pause_nobody_stepped_in() {
    let p = Policy::default();
    let a = captcha(1, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    s.input(1_000, false);
    // No step during the pause: the next one finds it over, and must not click on the old schedule.
    let st = s.step(4_000, one(&a), &p, true, false);
    assert!(st.clicks.is_empty(), "a fresh settling first");
    assert_eq!(s.step(4_000 + SETTLE_MS, one(&a), &p, true, false).clicks, click(1, 1));
}

#[test]
fn without_a_pause_an_input_does_not_delay_a_click_being_settled() {
    let a = captcha(1, "recaptcha", State::Ready);
    let p = policy(r#"{"manualResumeMs": 0}"#);
    let mut s = Solver::new();
    s.step(0, one(&a), &p, true, false);
    s.input(1_000, false);
    assert_eq!(s.step(SETTLE_MS, one(&a), &p, true, false).clicks, click(1, 1), "manualResumeMs 0: no pause, no reset");
}

/// A GeeTest button widget (plan E4b): its click is the button's point in the main frame, no challenge frame.
fn gee(id: u32, task: &str, state: State) -> CaptchaInfo {
    CaptchaInfo { variant: "v4".into(), task_type: task.into(), click: Some(Point { x: 918.0, y: 502.0 }), challenge: None,
                  ..captcha(id, "geetest", state) }
}
fn gee_click(id: u32, play: u64) -> Vec<Click> {
    vec![Click { captcha: id, frame_id: format!("W{id}"), x: 918.0, y: 502.0, aim: None, tile: None, play, drag: None }]
}

#[test]
fn geetests_button_is_clicked_whatever_its_kind_the_policys_types_allow() {
    // Plan E4b: one click passes ai; any task it shows is handed off. SUPPORTED stays the module's own list: another
    // vendor's kind outside it is no widget to click; a client allowing checkboxes only never clicks into a slider (C155).
    let p = Policy::default();
    for task in ["checkbox", "slider", "text-order", "unknown"] {
        let a = gee(1, task, State::Ready);
        let mut s = Solver::new();
        assert_eq!(names(&s.step(1_000, one(&a), &p, true, false)), ["captchaSolving"], "{task}");
        assert_eq!(s.step(1_000 + SETTLE_MS, one(&a), &p, true, false).clicks, gee_click(1, 1), "{task}");
    }
    let only = policy(r#"{"types": ["checkbox"]}"#);
    assert!(Solver::new().step(1_000, one(&gee(1, "slider", State::Ready)), &only, true, false).events.is_empty());
    assert_eq!(names(&Solver::new().step(1_000, one(&gee(1, "checkbox", State::Ready)), &only, true, false)), ["captchaSolving"]);
    let other = CaptchaInfo { task_type: "slider".into(), ..captcha(1, "recaptcha", State::Ready) };
    assert!(Solver::new().step(1_000, one(&other), &p, true, false).events.is_empty());
}

#[test]
fn a_geetest_ai_click_passes_on_the_widgets_own_mark() {
    let p = Policy::default();
    let a = gee(1, "checkbox", State::Ready);
    let mut s = Solver::new();
    s.step(1_000, one(&a), &p, true, false);
    assert_eq!(s.step(1_000 + SETTLE_MS, one(&a), &p, true, false).clicks, gee_click(1, 1));
    s.clicked(4_000, 1, 1);
    let st = s.step(4_500, &[with(&a, State::Solved)], &p, true, false);
    assert_eq!(names(&st), ["captchaSolved"]);
    assert_eq!((ev(&st, 0)["strategy"].clone(), ev(&st, 0)["attempts"].clone()), (json!("behavioral"), json!(1)));
}

#[test]
fn a_geetest_task_the_click_shows_is_handed_off_with_its_kind() {
    // Recon 2026-10-20: the box shows ~1 s after the click (popup slide: 1008 ms), the root without its ready class
    // meanwhile (the detector: loading). A known kind: captchaFailed unsupported-task at once, never clicked again.
    let p = Policy::default();
    let a = gee(1, "slider", State::Ready);
    let mut s = Solver::new();
    s.step(1_000, one(&a), &p, true, false);
    s.step(1_000 + SETTLE_MS, one(&a), &p, true, false);
    s.clicked(4_000, 1, 1);
    let st = s.step(4_100, &[CaptchaInfo { ready: false, ..with(&a, State::Loading) }], &p, true, false);
    assert!(st.events.is_empty() && st.clicks.is_empty() && st.hold);
    let st = s.step(5_000, &[with(&a, State::Challenge)], &p, true, false);
    assert_eq!(names(&st), ["captchaFailed"]);
    let e = ev(&st, 0);
    assert_eq!((e["reason"].clone(), e["attempts"].clone(), e["captcha"]["taskType"].clone()),
               (json!("unsupported-task"), json!(1), json!("slider")));
    assert!(!st.hold);
    assert_eq!(s.step(9_000, one(&a), &p, true, false), Step::default(), "a failed series never restarts by itself");
}

#[test]
fn a_geetest_task_no_answer_named_is_handed_off_as_unknown_once_the_click_window_passed() {
    // v3's click kinds: ajax.php names none until get.php's body (C155); a task shown, its kind never told, is handed
    // off LOST_CLICK_MS after the click, as unknown — not at the budget's end. reCAPTCHA's challenge frame not read yet
    // keeps waiting, as before (its grid is the module's own to play).
    let p = Policy::default();
    let a = CaptchaInfo { variant: "v3".into(), ..gee(1, "checkbox", State::Ready) };
    let mut s = Solver::new();
    s.step(1_000, one(&a), &p, true, false);
    s.step(1_000 + SETTLE_MS, one(&a), &p, true, false);
    s.clicked(4_000, 1, 1);
    let shown = [with(&a, State::Challenge)];
    assert!(s.step(4_000 + LOST_CLICK_MS - 1, &shown, &p, true, false).events.is_empty(), "get.php may still name it");
    let st = s.step(4_000 + LOST_CLICK_MS, &shown, &p, true, false);
    assert_eq!(names(&st), ["captchaFailed"]);
    assert_eq!((ev(&st, 0)["reason"].clone(), ev(&st, 0)["captcha"]["taskType"].clone()),
               (json!("unsupported-task"), json!("unknown")));
    // v3's icon (get.php's pic_type) is no task the module plays (plan 4д-3б: v4's /load only): handed off at once.
    let mut s = Solver::new();
    s.step(1_000, one(&a), &p, true, false);
    s.step(1_000 + SETTLE_MS, one(&a), &p, true, false);
    s.clicked(4_000, 1, 1);
    let st = s.step(5_000, &[CaptchaInfo { task_type: "icon-click".into(), ..with(&a, State::Challenge) }], &p, true, false);
    assert_eq!(names(&st), ["captchaFailed"]);
    assert_eq!((ev(&st, 0)["reason"].clone(), ev(&st, 0)["captcha"]["taskType"].clone()),
               (json!("unsupported-task"), json!("icon-click")));
    let r = captcha(2, "recaptcha", State::Ready);
    let mut s = Solver::new();
    s.step(1_000, one(&r), &p, true, false);
    s.step(1_000 + SETTLE_MS, one(&r), &p, true, false);
    s.clicked(4_000, 2, 1);
    assert!(s.step(4_000 + LOST_CLICK_MS, &[with(&r, State::Challenge)], &p, true, false).events.is_empty());
}

#[test]
fn a_geetest_widget_without_a_button_never_starts_a_series() {
    // Plan E4b: bind's box comes up by the site's own action, and bind has no button: nothing to click, ever — the
    // state events (challenge, solved) are the client's signal; Ombra.solveCaptcha finds nothing to solve.
    let p = Policy::default();
    for state in [State::Ready, State::Challenge, State::Solved, State::Expired] {
        let b = CaptchaInfo { click: None, ..gee(1, "slider", state) };
        let mut s = Solver::new();
        assert_eq!(s.step(1_000, one(&b), &p, true, false), Step::default(), "{state:?}");
        assert_eq!(s.request(one(&b), &p, None, None), 0, "{state:?}");
    }
}

#[test]
fn a_geetest_literal_unknown_kind_waits_out_the_click_window_for_a_named_one() {
    // Fix round 1: "unknown" is the detector's name for a kind no answer told, not a kind to hand off at once.
    let p = Policy::default();
    let a = gee(1, "unknown", State::Ready);
    let go = || {
        let mut s = Solver::new();
        s.step(1_000, one(&a), &p, true, false);
        s.step(1_000 + SETTLE_MS, one(&a), &p, true, false);
        s.clicked(4_000, 1, 1);
        s
    };
    let shown = [with(&a, State::Challenge)];
    assert!(go().step(4_000 + LOST_CLICK_MS - 1, &shown, &p, true, false).events.is_empty(), "just before the boundary");
    let st = go().step(4_000 + LOST_CLICK_MS, &shown, &p, true, false);
    assert_eq!(names(&st), ["captchaFailed"]);
    assert_eq!(ev(&st, 0)["captcha"]["taskType"], json!("unknown"));
    let mut s = go();
    let named = [CaptchaInfo { task_type: "text-order".into(), ..with(&a, State::Challenge) }];
    let st = s.step(4_000 + LOST_CLICK_MS - 1_000, &named, &p, true, false);
    assert_eq!(names(&st), ["captchaFailed"]);
    assert_eq!(ev(&st, 0)["captcha"]["taskType"], json!("text-order"));
}

#[test]
fn a_checkbox_click_the_browser_did_not_press_ends_as_a_made_one_as_before_stage_4c() {
    // Plan E4c (Codex review): outside a GeeTest board Solver::unpressed is Solver::clicked — a lost click: LOST_CLICK_MS,
    // then the next attempt.
    let p = Policy::default();
    let a = captcha(1, "recaptcha", State::Ready);
    let run = |unpressed: bool| {
        let mut s = Solver::new();
        s.step(0, one(&a), &p, true, false);
        s.step(SETTLE_MS, one(&a), &p, true, false);
        if unpressed {
            s.unpressed(3_000, 1, 1);
        } else {
            s.clicked(3_000, 1, 1);
        }
        [s.step(3_000 + LOST_CLICK_MS - 1, one(&a), &p, true, false), s.step(3_000 + LOST_CLICK_MS, one(&a), &p, true, false)]
    };
    assert_eq!(run(true), run(false));
    assert_eq!(names(&run(true)[1]), ["captchaSolving"], "the next attempt");
}

#[test]
fn automatic_and_explicit_requests_start_without_a_server_permit() {
    let c = captcha(1, "recaptcha", State::Ready);
    for explicit in [false, true] {
        let mut s = Solver::default();
        let p = policy(if explicit { r#"{"enabled":false}"# } else { "{}" });
        if explicit { assert_eq!(s.request(one(&c), &p, None, None), 1); }
        let out = s.step(0, one(&c), &p, true, false);
        assert!(out.started && out.hold);
        assert_eq!(names(&out), ["captchaSolving"]);
    }
}

#[test]
fn next_series_starts_after_success_without_another_permit() {
    let c = captcha(1, "recaptcha", State::Ready);
    let next = captcha(2, "recaptcha", State::Ready);
    let p = Policy::default();
    let mut s = Solver::default();
    assert!(s.step(0, &[c.clone(), next.clone()], &p, true, false).started);
    let out = s.step(3_000, &[with(&c, State::Solved), next], &p, true, false);
    assert!(out.started);
    assert_eq!(names(&out), ["captchaSolved", "captchaSolving"]);
}
