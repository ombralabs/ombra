use ombra_captcha::detector::{Detector, Observation, ProbeRole, HARD_MODE_ROUNDS, INVISIBLE_GRACE_MS, MAX_CAPTCHAS, PICTURE_BUDGET};
use ombra_captcha::event::{Event, State};
use ombra_captcha::geetest::Version;
use ombra_captcha::signatures::Point;
use serde_json::{json, Value};

const MAIN: &str = "F0";
const ANCHOR: &str = "https://www.google.com/recaptcha/api2/anchor?ar=1&k=6LeI&co=aHR0cA..&hl=en&v=pC&size=normal&cb=a";
const INVISIBLE: &str = "https://www.google.com/recaptcha/api2/anchor?ar=1&k=6LeI&co=aHR0cA..&hl=en&v=pC&size=invisible&cb=b";
const BFRAME: &str = "https://www.google.com/recaptcha/api2/bframe?hl=en&v=pC&k=6LeI";
const TURNSTILE: &str = "https://challenges.cloudflare.com/cdn-cgi/challenge-platform/h/b/turnstile/if/ov2/av0/rcv/a/0x4AA/light/fbE/new/normal/auto/";
const HC_BOX: &str = "https://newassets.hcaptcha.com/captcha/v1/0c2a/static/hcaptcha.html#frame=checkbox&id=0a&host=site.test";

fn obs(d: &mut Detector, t: u64, v: Value) -> Vec<Event> {
    d.observe(t, serde_json::from_value::<Observation>(v).expect("an observation"))
}
fn page(d: &mut Detector, t: u64) -> Vec<Event> {
    let mut e = obs(d, t, json!({"kind": "navigation", "frame": MAIN, "url": "https://site.test/", "status": 200}));
    e.extend(obs(d, t, json!({"kind": "frame", "frame": MAIN, "url": "https://site.test/", "main": true})));
    e
}
fn frame(d: &mut Detector, t: u64, id: &str, url: &str, w: f64, h: f64) -> Vec<Event> {
    obs(d, t, json!({"kind": "frame", "frame": id, "parent": MAIN, "url": url, "committed": true,
                     "bbox": {"x": 10.0, "y": 20.0, "width": w, "height": h}}))
}
fn host_of(d: &mut Detector, t: u64, id: &str, result: Value) -> Vec<Event> {
    obs(d, t, json!({"kind": "probe", "frame": id, "role": "host", "result": result}))
}
fn host(d: &mut Detector, t: u64, result: Value) -> Vec<Event> {
    host_of(d, t, MAIN, result)
}
fn probe(d: &mut Detector, t: u64, id: &str, role: &str, result: Value) -> Vec<Event> {
    obs(d, t, json!({"kind": "probe", "frame": id, "role": role, "result": result}))
}
fn task(t: &str, payload: &str, prompt: &str, rejection: bool) -> Value {
    json!({"task": t, "payload": payload, "prompt": prompt, "dynamicText": prompt, "rejection": rejection, "blocked": false})
}
fn names(events: &[Event]) -> Vec<String> {
    events.iter().map(|e| serde_json::to_value(e).unwrap()["event"].as_str().unwrap().to_string()).collect()
}
fn field(e: &Event, key: &str) -> Value {
    serde_json::to_value(e).unwrap()["captcha"][key].clone()
}
fn state_of(d: &Detector, id: u32) -> State {
    d.captchas().into_iter().find(|c| c.id == id).expect("the captcha").state
}

#[test]
fn a_checkbox_goes_loading_ready_challenge_solved_expired() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let e = frame(&mut d, 100, "A", ANCHOR, 304.0, 78.0);
    assert_eq!(names(&e), ["captchaDetected"]);
    assert_eq!(field(&e[0], "vendor"), "recaptcha");
    assert_eq!(field(&e[0], "variant"), "v2-checkbox");
    assert_eq!(field(&e[0], "taskType"), "checkbox");
    assert_eq!(field(&e[0], "state"), "loading");
    assert_eq!(field(&e[0], "click"), json!({"x": 27.0, "y": 37.0}));
    assert_eq!(field(&e[0], "frameId"), "A");
    let e = probe(&mut d, 600, "A", "widget", json!({"present": true, "ready": true, "checked": false, "blockText": ""}));
    assert_eq!(names(&e), ["captchaStateChanged"]);
    assert_eq!(field(&e[0], "state"), "ready");
    frame(&mut d, 700, "B", BFRAME, 400.0, 580.0);
    probe(&mut d, 800, "B", "challenge", task("image-grid-3x3", "p1", "Select all images with buses", false));
    let e = host(&mut d, 900, json!({"frames": [{"src": BFRAME, "visible": true}, {"src": ANCHOR, "visible": true}]}));
    assert_eq!(names(&e), ["captchaStateChanged"]);
    assert_eq!(field(&e[0], "state"), "challenge");
    assert_eq!(field(&e[0], "taskType"), "image-grid-3x3");
    assert_eq!(field(&e[0], "rounds"), json!(1));
    let e = probe(&mut d, 1100, "A", "widget", json!({"present": true, "ready": true, "checked": true, "blockText": ""}));
    assert_eq!(field(&e[0], "state"), "solved");
    let e = host(&mut d, 1200, json!({"frames": [{"src": BFRAME, "visible": false}, {"src": ANCHOR, "visible": true}]}));
    assert_eq!(names(&e), ["captchaStateChanged"], "the task closes after the pass");
    assert_eq!((field(&e[0], "state"), field(&e[0], "taskType")), (json!("solved"), json!("checkbox")));
    let e = probe(&mut d, 1300, "A", "widget", json!({"present": true, "ready": true, "checked": false, "blockText": ""}));
    assert_eq!(names(&e), ["captchaStateChanged"]);
    assert_eq!(field(&e[0], "state"), "expired");
}

#[test]
fn recaptcha_v3_and_invisible_v2_are_told_apart_by_the_page_script() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    assert!(frame(&mut d, 10, "A", INVISIBLE, 256.0, 60.0).is_empty(), "no event before the page's scripts are known");
    let e = host(&mut d, 20, json!({"scripts": ["https://www.google.com/recaptcha/api.js?render=6LeIxAc"]}));
    assert_eq!(names(&e), ["captchaInvisible"]);
    assert_eq!(field(&e[0], "variant"), "v3");

    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "A", INVISIBLE, 256.0, 60.0);
    let e = host(&mut d, 20, json!({"scripts": ["https://www.google.com/recaptcha/api.js?render=explicit"]}));
    assert_eq!(names(&e), ["captchaInvisible"]);
    assert_eq!(field(&e[0], "variant"), "v2-invisible");
    frame(&mut d, 30, "B", BFRAME, 400.0, 580.0);
    probe(&mut d, 40, "B", "challenge", task("image-grid-4x4", "p", "", false));
    let e = host(&mut d, 50, json!({"frames": [{"src": BFRAME, "visible": true}]}));
    assert_eq!(names(&e), ["captchaDetected"], "an invisible v2 that shows a task is a visible captcha");
    assert_eq!(field(&e[0], "state"), "challenge");
    assert_eq!(field(&e[0], "taskType"), "image-grid-4x4");
}

#[test]
fn a_dynamic_grid_is_named_so_and_its_replacements_are_one_round() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
    frame(&mut d, 20, "B", BFRAME, 400.0, 580.0);
    host(&mut d, 25, json!({"frames": [{"src": BFRAME, "visible": true}]}));
    let prompt = "Select all images with cars Click verify once there are none left";
    let e = probe(&mut d, 30, "B", "challenge", task("image-grid-3x3", "p1", prompt, false));
    assert_eq!(field(e.last().unwrap(), "taskType"), "image-dynamic-3x3");
    for (i, p) in ["p2", "p3", "p4"].iter().enumerate() {
        probe(&mut d, 40 + i as u64, "B", "challenge", task("image-grid-3x3", p, prompt, false));
    }
    assert_eq!(d.captchas()[0].rounds, 1, "tile replacements are the same round");
    probe(&mut d, 60, "B", "challenge", task("image-grid-3x3", "p5", "Select all images with buses Click verify once there are none left", false));
    assert_eq!(d.captchas()[0].rounds, 2, "a new prompt is a new round");
}

#[test]
fn a_hidden_challenge_counts_no_rounds() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
    frame(&mut d, 20, "B", BFRAME, 400.0, 580.0);
    host(&mut d, 25, json!({"frames": [{"src": BFRAME, "visible": false}]}));
    for r in 0..HARD_MODE_ROUNDS + 2 {
        let e = probe(&mut d, 100 + u64::from(r), "B", "challenge", task("image-grid-4x4", &format!("p{r}"), "", true));
        assert!(!names(&e).contains(&"captchaHardMode".to_string()));
    }
    let c = &d.captchas()[0];
    assert_eq!((c.rounds, c.rejections), (0, 0));
    assert_eq!(c.task_type, "checkbox", "a hidden challenge names no task");
}

#[test]
fn an_invisible_turnstile_waits_its_grace_then_says_invisible() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    host(&mut d, 5, json!({}));
    assert!(frame(&mut d, 10, "T", TURNSTILE, 0.0, 0.0).is_empty());
    assert!(host(&mut d, 10 + INVISIBLE_GRACE_MS - 1, json!({})).is_empty());
    let e = host(&mut d, 10 + INVISIBLE_GRACE_MS, json!({}));
    assert_eq!(names(&e), ["captchaInvisible"]);
    assert_eq!(field(&e[0], "vendor"), "turnstile");
    let turnstile = d.pack().vendors.iter().position(|v| v.id == "turnstile").unwrap();
    let e = host(&mut d, 4000, json!({"tokens": [{"vendor": turnstile, "frame": TURNSTILE}]}));
    assert_eq!(names(&e), ["captchaStateChanged"], "an invisible check reports its pass");
    assert_eq!((field(&e[0], "state"), serde_json::to_value(&e[0]).unwrap()["previousState"].clone()),
               (json!("solved"), json!("invisible")));
    assert_eq!(d.captchas()[0].state, State::Solved);
}

#[test]
fn a_vendor_page_in_the_main_frame_is_a_captcha() {
    let mut d = Detector::builtin();
    let e = obs(&mut d, 0, json!({"kind": "navigation", "frame": MAIN, "url": "https://geo.captcha-delivery.com/captcha/?initialCid=1",
        "status": 200}));
    assert_eq!(names(&e), ["captchaDetected"]);
    assert_eq!((field(&e[0], "vendor"), field(&e[0], "frameId")), (json!("datadome"), json!(MAIN)));
}

#[test]
fn a_cloudflare_challenge_page_is_a_captcha_a_bare_403_is_a_block() {
    let mut d = Detector::builtin();
    let e = obs(&mut d, 0, json!({"kind": "navigation", "frame": MAIN, "url": "https://site.test/", "status": 403,
        "headers": {"cf-mitigated": "challenge", "cf-ray": "1"}}));
    assert_eq!(names(&e), ["captchaDetected"]);
    assert_eq!(field(&e[0], "variant"), "challenge-page");
    assert_eq!(field(&e[0], "taskType"), "managed");

    let mut d = Detector::builtin();
    obs(&mut d, 0, json!({"kind": "navigation", "frame": MAIN, "url": "https://site.test/", "status": 403, "headers": {"cf-ray": "1"}}));
    assert!(d.probes(1).iter().any(|p| p.role == ProbeRole::Host && p.script.contains("\"text\":true")),
            "a block candidate's host probe asks for the text");
    let e = host(&mut d, 2, json!({"title": "Attention Required! | Cloudflare", "text": "Sorry, you have been blocked"}));
    assert_eq!(names(&e), ["captchaBlocked"]);
    assert_eq!(serde_json::to_value(&e[0]).unwrap()["vendor"], "cloudflare");
    assert!(host(&mut d, 3, json!({"title": "x", "text": "y"})).is_empty(), "once per page");

    let mut d = Detector::builtin();
    obs(&mut d, 0, json!({"kind": "navigation", "frame": MAIN, "url": "https://site.test/", "status": 200, "headers": {"cf-ray": "1"}}));
    assert!(host(&mut d, 2, json!({"title": "Access denied", "text": "Access denied"})).is_empty(), "a 200 is no block page");
}

#[test]
fn the_vendor_refusing_is_a_blocked_state_and_event() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
    let e = probe(&mut d, 20, "A", "widget", json!({"present": true, "ready": true, "checked": false,
        "blockText": "Try again later. Your computer or network may be sending automated queries."}));
    assert_eq!(names(&e), ["captchaStateChanged", "captchaBlocked"]);
    assert_eq!(field(&e[0], "state"), "blocked");
}

#[test]
fn rounds_without_a_pass_raise_hard_mode_once() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
    frame(&mut d, 20, "B", BFRAME, 400.0, 580.0);
    host(&mut d, 30, json!({"frames": [{"src": BFRAME, "visible": true}]}));
    let mut all = Vec::new();
    for r in 0..HARD_MODE_ROUNDS + 3 {
        let t = 100 + u64::from(r) * 100;
        all.extend(probe(&mut d, t, "B", "challenge", task("image-grid-4x4", &format!("p{r}"), "", r % 2 == 1)));
    }
    let hard: Vec<_> = all.iter().filter(|e| names(std::slice::from_ref(*e)) == ["captchaHardMode"]).collect();
    assert_eq!(hard.len(), 1);
    // A reCAPTCHA round is no change of its own (plan E4d2): its task's change only, at round 1; taskServed false.
    let changes: Vec<Value> = all.iter().map(|e| serde_json::to_value(e).unwrap())
        .filter(|v| v["event"] == "captchaStateChanged").map(|v| json!([v["captcha"]["rounds"], v["captcha"]["taskServed"]])).collect();
    assert_eq!(changes, [json!([1, false])], "rounds 2 and on say nothing; no GeeTest, no task served");
    assert_eq!(field(hard[0], "rounds"), json!(HARD_MODE_ROUNDS));
    assert_eq!(field(hard[0], "suspectedHardMode"), json!(true));
    assert!(d.captchas()[0].rejections >= 3);
}

#[test]
fn a_solved_captcha_raises_no_hard_mode() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
    frame(&mut d, 20, "B", BFRAME, 400.0, 580.0);
    host(&mut d, 30, json!({"frames": [{"src": BFRAME, "visible": true}]}));
    probe(&mut d, 40, "A", "widget", json!({"present": true, "ready": true, "checked": true, "blockText": ""}));
    for r in 0..HARD_MODE_ROUNDS + 2 {
        let e = probe(&mut d, 100 + u64::from(r), "B", "challenge", task("image-grid-3x3", &format!("p{r}"), "", false));
        assert!(!names(&e).contains(&"captchaHardMode".to_string()));
    }
}

#[test]
fn navigation_and_gone_frames_end_captchas() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
    frame(&mut d, 20, "A2", &ANCHOR.replace("cb=a", "cb=c"), 304.0, 78.0);
    let e = obs(&mut d, 30, json!({"kind": "frameGone", "frame": "A"}));
    assert_eq!(names(&e), ["captchaGone"]);
    let e = page(&mut d, 40);
    assert_eq!(names(&e), ["captchaGone"]);
    assert!(d.captchas().is_empty());
    assert!(probe(&mut d, 50, "A2", "widget", json!({"present": true, "ready": true})).is_empty(), "a stale probe is dropped");
}

#[test]
fn a_new_document_in_a_widget_frame_ends_the_old_captcha() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let first = frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
    let e = frame(&mut d, 20, "A", &ANCHOR.replace("k=6LeI", "k=6LeJ"), 304.0, 78.0);
    assert_eq!(names(&e), ["captchaGone", "captchaDetected"]);
    assert_ne!(field(&e[1], "id"), field(&first[0], "id"));
    let e = frame(&mut d, 25, "A", &ANCHOR.replace("k=6LeI", "k=6LeJ"), 304.0, 78.0);
    assert_eq!(names(&e), ["captchaGone", "captchaDetected"], "a reload at the same URL is a new document too");
    let e = frame(&mut d, 30, "A", "https://site.test/plain", 304.0, 78.0);
    assert_eq!(names(&e), ["captchaGone"]);
    assert!(d.captchas().is_empty());

    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "H", HC_BOX, 300.0, 75.0);
    let e = obs(&mut d, 20, json!({"kind": "frame", "frame": "H", "parent": MAIN, "url": format!("{HC_BOX}&theme=dark")}));
    assert!(e.is_empty(), "a box or same-document URL change keeps the captcha");
    assert_eq!(d.captchas().len(), 1);
}

#[test]
fn two_widgets_keep_their_own_state() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let second = ANCHOR.replace("cb=a", "cb=c");
    let a = frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
    let b = frame(&mut d, 20, "A2", &second, 304.0, 78.0);
    let (a, b) = (field(&a[0], "id").as_u64().unwrap() as u32, field(&b[0], "id").as_u64().unwrap() as u32);
    assert_ne!(a, b);
    frame(&mut d, 30, "B", BFRAME, 400.0, 580.0);
    probe(&mut d, 40, "B", "challenge", task("image-grid-3x3", "p", "", false));
    host(&mut d, 50, json!({"frames": [{"src": ANCHOR, "name": "a-111", "visible": true},
        {"src": second, "name": "a-222", "visible": true}, {"src": BFRAME, "name": "c-222", "visible": true}]}));
    assert_eq!(state_of(&d, b), State::Challenge, "the challenge frame belongs to the widget of its name");
    assert_eq!(state_of(&d, a), State::Loading);
    host(&mut d, 60, json!({"frames": [{"src": ANCHOR, "name": "a-111", "visible": true},
        {"src": second, "name": "a-222", "visible": true}, {"src": BFRAME, "name": "c-222", "visible": true}],
        "tokens": [{"vendor": 0, "frame": ANCHOR}]}));
    assert_eq!(state_of(&d, a), State::Solved, "a response field counts for its own widget");
    assert_eq!(state_of(&d, b), State::Challenge);
    host(&mut d, 70, json!({"frames": [{"src": BFRAME, "name": "c-222", "visible": true}], "tokens": [{"vendor": 0, "frame": ""}]}));
    assert_eq!(state_of(&d, a), State::Expired, "a field without its widget tells neither of two: no latch");
}

#[test]
fn a_challenge_before_its_widget_is_adopted() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    assert!(frame(&mut d, 10, "B", BFRAME, 400.0, 580.0).is_empty(), "a hidden challenge frame alone is no captcha");
    host(&mut d, 15, json!({}));
    let e = frame(&mut d, 20, "A", ANCHOR, 304.0, 78.0);
    assert_eq!(names(&e), ["captchaDetected"]);
    probe(&mut d, 30, "B", "challenge", task("image-grid-4x4", "p", "", false));
    let e = host(&mut d, 40, json!({"frames": [{"src": BFRAME, "visible": true}]}));
    assert_eq!(names(&e), ["captchaStateChanged"]);
    assert_eq!((field(&e[0], "state"), field(&e[0], "taskType")), (json!("challenge"), json!("image-grid-4x4")));
    assert_eq!(d.captchas().len(), 1);
}

#[test]
fn a_challenge_waits_for_the_names_before_it_pairs() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let second = ANCHOR.replace("cb=a", "cb=c");
    let a = frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
    frame(&mut d, 20, "B", BFRAME, 400.0, 580.0);        // before its own widget, no names known yet
    let b = frame(&mut d, 25, "A2", &second, 304.0, 78.0);
    let (a, b) = (field(&a[0], "id").as_u64().unwrap() as u32, field(&b[0], "id").as_u64().unwrap() as u32);
    probe(&mut d, 28, "B", "challenge", task("image-grid-3x3", "p", "", false));
    host(&mut d, 30, json!({"frames": [{"src": ANCHOR, "name": "a-111", "visible": true},
        {"src": second, "name": "a-222", "visible": true}, {"src": BFRAME, "name": "c-222", "visible": true}]}));
    assert_eq!(state_of(&d, b), State::Challenge);
    assert_eq!(state_of(&d, a), State::Loading, "the first widget did not take a challenge that is not its own");
}

#[test]
fn a_challenge_announced_alone_merges_into_its_widget_later() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "B", BFRAME, 400.0, 580.0);
    probe(&mut d, 15, "B", "challenge", task("image-grid-3x3", "p", "", false));
    let e = host(&mut d, 20, json!({"frames": [{"src": BFRAME, "name": "c-9", "visible": true}]}));
    assert_eq!(names(&e), ["captchaDetected"], "a visible task without its widget is a captcha already");
    let alone = field(&e[0], "id");
    frame(&mut d, 30, "A", ANCHOR, 304.0, 78.0);
    let e = host(&mut d, 40, json!({"frames": [{"src": ANCHOR, "name": "a-9", "visible": true},
        {"src": BFRAME, "name": "c-9", "visible": true}]}));
    assert_eq!(names(&e), ["captchaGone", "captchaStateChanged"]);
    assert_eq!(field(&e[0], "id"), alone, "the lone record ends");
    assert_eq!((field(&e[1], "state"), field(&e[1], "rounds")), (json!("challenge"), json!(1)), "its widget carries its round on");
    assert_eq!(d.captchas().len(), 1);
}

#[test]
fn a_blocked_challenge_stays_blocked_when_it_merges() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "B", BFRAME, 400.0, 580.0);
    probe(&mut d, 15, "B", "challenge", json!({"task": null, "blocked": true}));
    let e = host(&mut d, 20, json!({"frames": [{"src": BFRAME, "name": "c-9", "visible": true}]}));
    assert_eq!(names(&e), ["captchaDetected", "captchaBlocked"]);
    frame(&mut d, 30, "A", ANCHOR, 304.0, 78.0);
    let e = host(&mut d, 40, json!({"frames": [{"src": ANCHOR, "name": "a-9", "visible": true},
        {"src": BFRAME, "name": "c-9", "visible": true}]}));
    assert_eq!(names(&e), ["captchaGone", "captchaStateChanged"], "blocked once, not again for the widget");
    assert_eq!(field(&e[1], "state"), "blocked");
}

#[test]
fn a_challenge_without_a_task_gives_the_widget_its_task_back() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
    frame(&mut d, 20, "B", BFRAME, 400.0, 580.0);
    host(&mut d, 25, json!({"frames": [{"src": BFRAME, "visible": true}]}));
    probe(&mut d, 30, "B", "challenge", task("image-grid-3x3", "p1", "", false));
    let e = probe(&mut d, 40, "B", "challenge", json!({"task": null}));
    assert_eq!(field(e.last().unwrap(), "taskType"), "checkbox");
    probe(&mut d, 50, "B", "challenge", task("image-grid-3x3", "p1", "", false));
    assert_eq!(d.captchas()[0].rounds, 1, "the same picture again is the same round");
}

#[test]
fn a_widget_inside_a_site_frame_is_found() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    obs(&mut d, 5, json!({"kind": "frame", "frame": "S", "parent": MAIN, "url": "https://site.test/form"}));
    let e = obs(&mut d, 10, json!({"kind": "frame", "frame": "A", "parent": "S", "url": ANCHOR, "committed": true}));
    assert_eq!(names(&e), ["captchaDetected"]);
    assert!(d.probes(20).iter().any(|p| p.frame == "S" && p.role == ProbeRole::Host), "its host frame is probed");
}

#[test]
fn a_container_inside_a_site_frame_is_found() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    obs(&mut d, 5, json!({"kind": "frame", "frame": "S", "parent": MAIN, "url": "https://site.test/login"}));
    assert!(d.probes(10).iter().any(|p| p.frame == "S" && p.role == ProbeRole::Host), "a site frame is probed as a host");
    let geetest = d.pack().vendors.iter().position(|v| v.id == "geetest").unwrap();
    let e = host_of(&mut d, 20, "S", json!({"containers": [{"vendor": geetest, "index": 0, "id": 1, "visible": true,
        "rect": {"x": 0.0, "y": 0.0, "width": 300.0, "height": 200.0}}]}));
    assert_eq!(names(&e), ["captchaDetected"]);
    assert_eq!(field(&e[0], "vendor"), "geetest");
    assert_eq!(field(&e[0], "variant"), "v4", "the pack's first GeeTest rule is v4's root");
    assert_eq!(field(&e[0], "frameId"), "S");
}

#[test]
fn a_vendor_drawn_into_the_page_is_found_by_its_container() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let geetest = d.pack().vendors.iter().position(|v| v.id == "geetest").unwrap();
    let seen = |id: u64| json!({"vendor": geetest, "index": 0, "id": id, "visible": true,
        "rect": {"x": 0.0, "y": 0.0, "width": 300.0, "height": 200.0}});
    let e = host(&mut d, 10, json!({"containers": [seen(1), seen(2)]}));
    assert_eq!(names(&e), ["captchaDetected", "captchaDetected"], "two elements are two captchas");
    let e = host(&mut d, 20, json!({"containers": [seen(2)]}));
    assert_eq!(names(&e), ["captchaGone"]);
    assert_eq!(d.captchas().len(), 1);
    let friendly = d.pack().vendors.iter().position(|v| v.id == "friendlycaptcha").unwrap();
    let e = host(&mut d, 25, json!({"containers": [{"vendor": friendly, "index": 0, "id": 2, "visible": true}]}));
    assert_eq!(names(&e), ["captchaGone", "captchaDetected"], "an element that changed its vendor is another captcha");
    assert_eq!(field(&e[1], "vendor"), "friendlycaptcha");
    assert_eq!(names(&host(&mut d, 30, json!({"containers": []}))), ["captchaGone"]);
}

#[test]
fn plain_pages_give_no_events() {
    let mut d = Detector::builtin();
    let mut all = page(&mut d, 0);
    for (i, url) in ["https://www.youtube.com/embed/x", "https://www.google.com/maps/embed?pb=1",
                     "https://td.doubleclick.net/td/ga/rul?tid=1", "about:blank"].iter().enumerate() {
        all.extend(frame(&mut d, 10 + i as u64, &format!("X{i}"), url, 300.0, 200.0));
    }
    all.extend(host(&mut d, 100, json!({"scripts": ["https://www.google.com/recaptcha/api.js?render=explicit",
        "https://js.datadome.co/tags.js", "https://www.googletagmanager.com/gtag/js"],
        "frames": [{"src": "https://www.youtube.com/embed/x", "visible": true}]})));
    assert!(all.is_empty(), "{:?}", names(&all));
}

#[test]
fn probes_follow_the_cadence() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let hosts = |d: &mut Detector, t| d.probes(t).iter().filter(|p| p.role == ProbeRole::Host).count();
    assert_eq!(hosts(&mut d, 0), 1);
    assert_eq!(hosts(&mut d, 500), 1, "every tick within the window after a navigation");
    assert_eq!(hosts(&mut d, 25_000), 1);
    assert_eq!(hosts(&mut d, 25_500), 0, "then every 2 s while the page shows no captcha");
    assert_eq!(hosts(&mut d, 27_000), 1);
    frame(&mut d, 27_100, "A", ANCHOR, 304.0, 78.0);
    let p = d.probes(27_200);
    assert!(p.iter().any(|p| p.role == ProbeRole::Host && p.frame == MAIN));
    assert!(p.iter().any(|p| p.frame == "A" && p.role == ProbeRole::Widget && p.script.contains("elementFromPoint")));
}

#[test]
fn bad_json_is_an_error_event() {
    let mut d = Detector::builtin();
    let out: Value = serde_json::from_str(&d.observe_json(0, "{nope")).unwrap();
    assert_eq!(out[0]["event"], "error");
    let out: Value = serde_json::from_str(&d.observe_json(0, r#"{"kind": "frameGone", "frame": "x"}"#)).unwrap();
    assert_eq!(out, json!([]));
}

#[test]
fn a_block_page_waits_for_its_text() {
    let mut d = Detector::builtin();
    obs(&mut d, 0, json!({"kind": "navigation", "frame": MAIN, "url": "https://site.test/", "status": 403, "headers": {"cf-ray": "1"}}));
    assert!(host(&mut d, 1, json!({"title": "", "text": ""})).is_empty(), "no body yet");
    assert!(d.probes(2).iter().any(|p| p.role == ProbeRole::Host && p.script.contains("\"text\":true")), "the text is asked again");
    let e = host(&mut d, 3, json!({"title": "Attention Required! | Cloudflare", "text": "Sorry, you have been blocked"}));
    assert_eq!(names(&e), ["captchaBlocked"]);
}

#[test]
fn long_frame_urls_keep_their_own_identity() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let long = |tail: &str| format!("{ANCHOR}&pad={}{tail}", "a".repeat(600));
    let (one, two) = (long("1"), long("2"));
    let a = frame(&mut d, 10, "A", &one, 304.0, 78.0);
    let b = frame(&mut d, 20, "A2", &two, 304.0, 78.0);
    let (a, b) = (field(&a[0], "id").as_u64().unwrap() as u32, field(&b[0], "id").as_u64().unwrap() as u32);
    host(&mut d, 30, json!({"tokens": [{"vendor": 0, "frame": two}]}));
    assert_eq!((state_of(&d, a), state_of(&d, b)), (State::Loading, State::Solved), "the field's own widget, past 400 characters");
}

#[test]
fn captchas_per_tab_are_capped() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    for i in 0..MAX_CAPTCHAS + 8 {
        frame(&mut d, 10 + i as u64, &format!("A{i}"), &ANCHOR.replace("cb=a", &format!("cb={i}")), 304.0, 78.0);
    }
    assert_eq!(d.captchas().len(), MAX_CAPTCHAS);
    frame(&mut d, 100, "B", BFRAME, 400.0, 580.0);
    let first = ANCHOR.replace("cb=a", "cb=0");
    host(&mut d, 110, json!({"frames": [{"src": first, "name": "a-0", "visible": true}, {"src": BFRAME, "name": "c-0", "visible": true}]}));
    let id = d.captchas()[0].id;
    assert_eq!(state_of(&d, id), State::Challenge, "a full tab still takes a tracked captcha's challenge");
}

#[test]
fn waiting_challenges_are_capped_without_losing_a_tracked_captchas_own() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    for i in 0..MAX_CAPTCHAS + 4 {
        frame(&mut d, 10 + i as u64, &format!("B{i}"), &BFRAME.replace("k=6LeI", &format!("k=x{i}")), 400.0, 580.0);
    }
    frame(&mut d, 100, "A", ANCHOR, 304.0, 78.0);
    let mine = BFRAME.replace("k=6LeI", "k=mine");
    frame(&mut d, 110, "C", &mine, 400.0, 580.0);
    host(&mut d, 120, json!({"frames": [{"src": ANCHOR, "name": "a-7", "visible": true}, {"src": mine, "name": "c-7", "visible": true}]}));
    assert_eq!(d.captchas().len(), 1);
    assert_eq!(d.captchas()[0].state, State::Challenge, "its own challenge joined it past the waiting ones");
}

#[test]
fn a_container_found_first_becomes_its_widgets_captcha() {
    let mt = "https://service.mtcaptcha.com/mtcv1/client/iframe.html?v=1&sitekey=MTPublic";
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let mtc = d.pack().vendors.iter().position(|v| v.id == "mtcaptcha").unwrap();
    let seen = json!({"containers": [{"vendor": mtc, "index": 0, "id": 1, "visible": true,
        "rect": {"x": 0.0, "y": 0.0, "width": 300.0, "height": 100.0}}]});
    let e = host(&mut d, 10, seen.clone());
    assert_eq!(names(&e), ["captchaDetected"]);
    let id = field(&e[0], "id");
    assert!(names(&frame(&mut d, 20, "M", mt, 300.0, 100.0)).iter().all(|n| n != "captchaDetected"), "no second captcha");
    assert_eq!(d.captchas().len(), 1);
    assert_eq!(serde_json::to_value(&d.captchas()[0]).unwrap()["id"], id);
    assert!(host(&mut d, 30, json!({"containers": []})).is_empty(), "the widget frame holds it now");

    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "M", mt, 300.0, 100.0);
    host(&mut d, 20, seen);
    assert_eq!(d.captchas().len(), 1, "the other order: the container around a found widget is no new captcha");
}

#[test]
fn a_container_box_follows_the_page() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let geetest = d.pack().vendors.iter().position(|v| v.id == "geetest").unwrap();
    let at = |y: f64| json!({"containers": [{"vendor": geetest, "index": 0, "id": 1, "visible": true,
        "rect": {"x": 0.0, "y": y, "width": 300.0, "height": 200.0}}]});
    host(&mut d, 10, at(100.0));
    host(&mut d, 20, at(40.0));
    assert_eq!(d.captchas()[0].bbox.unwrap().y, 40.0, "scrolled: the box moved");
}

#[test]
fn announced_lone_challenges_count_against_the_cap() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let mut seen = Vec::new();
    for i in 0..MAX_CAPTCHAS {
        let url = BFRAME.replace("k=6LeI", &format!("k=x{i}"));
        frame(&mut d, 10 + i as u64, &format!("B{i}"), &url, 400.0, 580.0);
        seen.push(json!({"src": url, "name": format!("c-{i}"), "visible": true}));
    }
    host(&mut d, 100, json!({"frames": seen}));
    assert_eq!(d.captchas().len(), MAX_CAPTCHAS, "each visible task is a captcha");
    frame(&mut d, 110, "A", ANCHOR, 304.0, 78.0);
    assert_eq!(d.captchas().len(), MAX_CAPTCHAS, "no 33rd");
}

#[test]
fn a_lone_challenge_past_the_cap_is_not_announced() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    for i in 0..MAX_CAPTCHAS {
        frame(&mut d, 10 + i as u64, &format!("A{i}"), &ANCHOR.replace("cb=a", &format!("cb={i}")), 304.0, 78.0);
    }
    frame(&mut d, 100, "B", BFRAME, 400.0, 580.0);
    host(&mut d, 110, json!({"frames": [{"src": BFRAME, "name": "c-unpaired", "visible": true}]}));
    assert_eq!(d.captchas().len(), MAX_CAPTCHAS, "a visible task of no widget here is no 33rd captcha");
}

#[test]
fn a_new_document_in_the_challenge_frame_gets_a_number_of_its_own() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
    frame(&mut d, 20, "B", BFRAME, 400.0, 580.0);
    probe(&mut d, 30, "B", "challenge", task("image-grid-3x3", "p", "", false));
    host(&mut d, 40, json!({"frames": [{"src": BFRAME, "visible": true}]}));
    let c = d.captchas()[0].clone();
    assert_eq!((c.state, c.challenge.as_deref(), c.task_type.as_str()),
               (State::Challenge, Some("B"), "image-grid-3x3"));
    frame(&mut d, 50, "B", BFRAME, 400.0, 580.0); // committed: another document at the same URL
    let n = d.captchas()[0].clone();
    assert_eq!((n.id, n.state, n.challenge.as_deref()), (c.id, State::Challenge, Some("B")));
    assert_ne!(n.challenge_document, c.challenge_document, "the solver's play of the old one ends (plan E2b, F2)");
    assert_eq!(n.task_type, "checkbox", "the new document's task is not known until its probe tells it");
}

/// Task 6b: a challenge frame that goes, takes a new document or hides while its anchor stays leaves the captcha with
/// the anchor — the series of its grid play ends solved once the anchor is checked and goes on while it is not; only
/// the anchor's going is captchaGone, and the series fails «gone».
#[test]
fn a_closed_challenge_leaves_the_captcha_with_its_anchor() {
    use ombra_captcha::policy::Policy;
    use ombra_captcha::solver::Solver;
    let shown = |visible: bool| json!({"frames": [{"src": ANCHOR, "name": "a-x1", "visible": true},
                                                  {"src": BFRAME, "name": "c-x1", "visible": visible}]});
    let widget = |checked: bool| json!({"present": true, "ready": true, "checked": checked, "blockText": ""});
    let closings = [
        json!({"kind": "frameGone", "frame": "B"}),
        json!({"kind": "frame", "frame": "B", "parent": MAIN, "url": BFRAME, "committed": true}),
        json!({"kind": "probe", "frame": MAIN, "role": "host", "result": shown(false)}),
        json!({"kind": "frameGone", "frame": "A"}),
    ];
    let p = Policy::parse(r#"{"enabled": true}"#).unwrap();
    for (i, close) in closings.iter().enumerate() {
        for checked in [true, false] {
            let (mut d, mut s) = (Detector::builtin(), Solver::new());
            page(&mut d, 0);
            frame(&mut d, 10, "A", ANCHOR, 304.0, 78.0);
            frame(&mut d, 20, "B", BFRAME, 400.0, 580.0);
            host(&mut d, 30, shown(false));
            probe(&mut d, 40, "A", "widget", widget(false));
            s.step(100, &d.captchas(), &p, true, false);
            let st = s.step(3000, &d.captchas(), &p, true, false);
            s.clicked(3500, 1, st.clicks[0].play);
            probe(&mut d, 4000, "B", "challenge", task("image-grid-3x3", "p", "Select all images with buses", false));
            host(&mut d, 4000, shown(true));
            let st = s.step(4000, &d.captchas(), &p, true, false);
            assert_eq!(serde_json::to_value(&st.events[0]).unwrap()["strategy"], "local-model", "the grid is played");
            let mut seen = names(&obs(&mut d, 6000, close.clone()));
            let mut last = s.step(6000, &d.captchas(), &p, true, false);
            seen.extend(names(&last.events));
            if i == 3 {
                assert_eq!(seen, ["captchaGone", "captchaFailed"], "the anchor went");
                assert_eq!(serde_json::to_value(&last.events[0]).unwrap()["reason"], "gone");
                continue;
            }
            probe(&mut d, 6500, "A", "widget", widget(checked));
            for t in [6500, 7000, 9000] {
                last = s.step(t, &d.captchas(), &p, true, false);
                seen.extend(names(&last.events));
            }
            assert!(!seen.iter().any(|e| e == "captchaGone" || e == "captchaFailed"), "closing {i}: {seen:?}");
            assert_eq!(seen.contains(&"captchaSolved".to_string()), checked, "closing {i}: {seen:?}");
            assert_eq!(last.hold, !checked, "closing {i}: the series goes on while the anchor is not checked");
        }
    }
}

// GeeTest (plans E4a, E4b): the pack's container rules in order (tests/signatures.rs pins them) — v4's button root, v4's
// bind root, v3's radar holder, v3's bind panel.
const GT_V4: usize = 0;
const GT_BIND: usize = 1;
const GT_V3: usize = 2;
const GT_PANEL: usize = 3;
const GT_LOAD: &str = "https://gcaptcha4.geetest.com/load?callback=geetest_1792443493797&captcha_id=fcd636b4514bf7ac4143922550b3008b&client_type=web&risk_type=slide&lang=en";
const GT_VERIFY: &str = "https://gcaptcha4.geetest.com/verify?callback=geetest_1792443487611&captcha_id=fcd636b4514bf7ac4143922550b3008b&client_type=web&lot_number=7750e2ac&w=9a2c";
const GT3_GETTYPE: &str = "https://api.geetest.com/gettype.php?gt=81388ea1fc187e0c335c0a8907ff2625&callback=geetest_1792444141811";
const GT3_AJAX: &str = "https://api.geevisit.com/ajax.php?gt=81388ea1fc187e0c335c0a8907ff2625&challenge=98691c22&lang=en&w=3c0b&callback=geetest_1792444149803";
const GT3_GET: &str = "https://api.geevisit.com/get.php?is_next=true&type=slide3&gt=81388ea1fc187e0c335c0a8907ff2625&challenge=98691c22&callback=geetest_1792444150552";

const GT_LOT: &str = "7750e2ac6569476f919a7b6f01b6b4bb";

fn gt_load(kind: &str, lot: &str) -> String {
    format!(r#"geetest_1792443493797({{"status": "success", "data": {{"lot_number": "{lot}", "captcha_type": "{kind}", "payload": "AgFD"}}}})"#)
}
fn gt_verify(result: &str, lot: &str) -> String {
    format!(r#"geetest_1792443487611({{"status": "success", "data": {{"lot_number": "{lot}", "result": "{result}"}}}})"#)
}
/// A GeeTest container element as the host probe answers for it: rule `index`, element `id`, and the rule's markup
/// in the document — its task open (`challenge`), its pass (`solved`), the kind it shows (`task`); for the rules with a
/// button (v4's root, v3's holder) the ready button over the whole element (plan E4b).
fn gt(d: &Detector, index: usize, id: u64, challenge: bool, solved: bool, task: Option<&str>) -> Value {
    let vendor = d.pack().vendors.iter().position(|v| v.id == "geetest").unwrap();
    let rect = json!({"x": 0.0, "y": 0.0, "width": 300.0, "height": 50.0});
    let button = if index == GT_V4 || index == GT_V3 { rect.clone() } else { Value::Null };
    json!({"vendor": vendor, "index": index, "id": id, "visible": true, "rect": rect,
           "challenge": challenge, "solved": solved, "task": task, "alone": true, "button": button})
}
fn gt_host(d: &mut Detector, t: u64, frame: &str, seen: Value) -> Vec<Event> {
    host_of(d, t, frame, json!({"containers": [seen]}))
}

#[test]
fn a_geetest_widget_is_one_captcha_of_its_version() {
    // Plans E4a-2, E4b: a v4 widget (its root, the holder inside it, the body-level popup) answers as its root alone, a
    // bind product as its own root, a v3 one as its radar's holder or its bind panel — the v3 rule passes over holders
    // inside a v4 root, a popup, v3's own windows and its bind panel (tests/signatures.rs). Only a button rule's
    // captcha has a click.
    for (index, variant, task, click) in [(GT_V4, "v4", "unknown", true), (GT_BIND, "v4", "unknown", false),
                                          (GT_V3, "v3", "checkbox", true), (GT_PANEL, "v3", "unknown", false)] {
        let mut d = Detector::builtin();
        page(&mut d, 0);
        let seen = gt(&d, index, 1, false, false, None);
        let e = gt_host(&mut d, 10, MAIN, seen);
        assert_eq!(names(&e), ["captchaDetected"], "{index}");
        assert_eq!((field(&e[0], "vendor"), field(&e[0], "variant"), field(&e[0], "taskType"), field(&e[0], "state")),
                   (json!("geetest"), json!(variant), json!(task), json!("ready")), "{index}");
        assert_eq!(field(&e[0], "click").is_object(), click, "{index}");
        assert_eq!(d.captchas().len(), 1);
    }
}

#[test]
fn a_geetest_button_is_where_the_module_clicks_left_of_its_logo_once_ready() {
    // Plan E4b; recon 2026-10-20 (qa/out/g-recon-4b, geom-loaded): v4's .geetest_btn_click covers its 260x50 holder, the
    // logo link at x width-36.5…-16.5; v3's radar button is 300x44, its logo at width-33…-13. The click: 30 % in, the
    // vertical middle, never within 40 px of the right edge; none while the button's ready state is not there.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let mut v4 = gt(&d, GT_V4, 1, false, false, None);
    v4["rect"] = json!({"x": 840.0, "y": 477.0, "width": 260.0, "height": 50.0});
    v4["button"] = Value::Null;
    let e = gt_host(&mut d, 10, MAIN, v4.clone());
    assert_eq!((field(&e[0], "state"), field(&e[0], "ready"), field(&e[0], "click")),
               (json!("loading"), json!(false), Value::Null), "the root drawn, no geetest_nextReady: a click now is lost");
    v4["button"] = v4["rect"].clone();
    let e = gt_host(&mut d, 20, MAIN, v4.clone());
    assert_eq!((field(&e[0], "state"), field(&e[0], "ready"), field(&e[0], "click")),
               (json!("ready"), json!(true), json!({"x": 918.0, "y": 502.0})));
    v4["button"]["y"] = json!(377.0);
    assert!(gt_host(&mut d, 30, MAIN, v4).is_empty(), "scrolled: the same state");
    assert_eq!(d.captchas()[0].click, Some(Point { x: 918.0, y: 402.0 }), "the click follows the button");
    // Below 80 px (a future pack's button; opus final review) the middle: the hand's 3 px stay inside.
    for (width, x) in [(300.0, 613.0 + 90.0), (100.0, 613.0 + 30.0), (80.0, 613.0 + 24.0), (79.0, 613.0 + 39.5),
                       (50.0, 613.0 + 25.0), (30.0, 613.0 + 15.0)] {
        let mut d = Detector::builtin();
        page(&mut d, 0);
        let mut v3 = gt(&d, GT_V3, 1, false, false, None);
        v3["rect"] = json!({"x": 613.0, "y": 299.0, "width": width, "height": 44.0});
        v3["button"] = v3["rect"].clone();
        gt_host(&mut d, 10, MAIN, v3);
        assert_eq!(d.captchas()[0].click, Some(Point { x, y: 321.0 }), "{width}");
    }
    let mut d = Detector::builtin();
    page(&mut d, 0);
    obs(&mut d, 5, json!({"kind": "frame", "frame": "S", "parent": MAIN, "url": "https://site.test/login", "committed": true}));
    let seen = gt(&d, GT_V4, 1, false, false, None);
    let e = gt_host(&mut d, 10, "S", seen);
    assert_eq!((field(&e[0], "state"), field(&e[0], "click")), (json!("ready"), Value::Null),
               "a site frame's button: ready, but the browser aims in the main frame only");
}

#[test]
fn a_v4_bind_root_shows_by_its_box_or_its_result_and_passes_by_its_own_class() {
    // Recon v4-bind-slide-1, v4-bind-ai-1 (plan E4b): body > .geetest_captcha.geetest_bind is display:none 0x0 before the
    // site's showBox(), 1440x0 while shown; its face (the rule's `shown`) is the box (550, 257, 340, 386), or for ai the
    // result box while the root takes geetest_success, then geetest_lock_success. No button: no click, ever.
    let face = json!({"x": 550.0, "y": 257.0, "width": 340.0, "height": 386.0});
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    let mut hidden = gt(&d, GT_BIND, 7, false, false, Some("slider"));
    hidden["visible"] = json!(false);
    assert!(gt_host(&mut d, 10, MAIN, hidden.clone()).is_empty(), "before showBox(): no captcha");
    let mut shown = gt(&d, GT_BIND, 7, true, false, Some("slider"));
    shown["rect"] = face.clone();
    let e = gt_host(&mut d, 20, MAIN, shown);
    assert_eq!(names(&e), ["captchaDetected"]);
    assert_eq!((field(&e[0], "variant"), field(&e[0], "state"), field(&e[0], "taskType"), field(&e[0], "bbox"),
                field(&e[0], "click")), (json!("v4"), json!("challenge"), json!("slider"), face, Value::Null));
    assert_eq!(names(&gt_host(&mut d, 30, MAIN, hidden)), ["captchaGone"], "closed: the root 1440x0, its box hidden");
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_load("ai", GT_LOT));
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    let mut result = gt(&d, GT_BIND, 7, false, false, None);
    result["rect"] = json!({"x": 550.0, "y": 256.0, "width": 340.0, "height": 388.0});
    let e = gt_host(&mut d, 10, MAIN, result.clone());
    assert_eq!(field(&e[0], "state"), "ready", "ai's /verify at init is no pass (C157): the root's class is");
    result["solved"] = json!(true);
    let e = gt_host(&mut d, 20, MAIN, result);
    assert_eq!((field(&e[0], "state"), field(&e[0], "taskType")), (json!("solved"), json!("checkbox")));
}

#[test]
fn an_empty_geetest_root_while_gcaptcha4_css_loads_drops_no_kind() {
    // Recon v4-bind-ai-1 (timeline): gcaptcha4.js keeps an empty <div class="geetest_captcha"> at the body's end while
    // gcaptcha4.css loads (83-140 ms); a bind root comes inside that window. The 2026.10.20-1 rule `.geetest_captcha`
    // matched both: two elements, neither alone (C165) — /load's ai dropped and no /load follows: the kind stays unknown
    // (E4a's one miss ai -> unknown fits it, a hypothesis). Rule 0 is `.geetest_captcha:not(.geetest_bind):has(
    // .geetest_holder)` now (tests/signatures.rs): the empty root is no rule's element, the probe answers one widget.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_load("ai", GT_LOT));
    let mut empty = gt(&d, GT_V4, 1, false, false, None);
    empty["visible"] = json!(false);
    empty["alone"] = json!(false);
    empty["button"] = Value::Null;
    let mut widget = gt(&d, GT_V4, 2, false, false, None);
    widget["alone"] = json!(false);
    host(&mut d, 10, json!({"containers": [empty, widget.clone()]}));
    widget["alone"] = json!(true);
    gt_host(&mut d, 20, MAIN, widget.clone());
    assert_eq!(d.captchas()[0].task_type, "unknown", "as the old selector answered: the kind dropped for good");
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_load("ai", GT_LOT));
    let e = gt_host(&mut d, 10, MAIN, widget);
    assert_eq!(field(&e[0], "taskType"), "checkbox", "the empty root matched by no rule: /load's kind holds");
}

#[test]
fn the_v3_bind_panel_is_one_v3_captcha_that_takes_v3s_answers() {
    // Recon v3-fullpage-bind-1, v3-click-bind-1 (plan E4b): body > div.geetest_panel (and the theme get.php names:
    // geetest_wind, geetest_douyufullpage), shown by its inline display and opacity after the site's verify(); its face is
    // its box (580, 307, 280, 287). The slider's holder in it is no v3 widget, nor its footer .geetest_panel a second
    // panel (`body > .geetest_panel`): the panel is alone, v3's answers apply. bindForm's field outside every holder
    // passes it (C166; not seen live: GeeTest's demos call no bindForm).
    let face = json!({"x": 580.0, "y": 307.0, "width": 280.0, "height": 287.0});
    let vendor = Detector::builtin().pack().vendors.iter().position(|v| v.id == "geetest").unwrap();
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT3_GETTYPE, r#"geetest_1792444141811({"status": "success", "data": {"type": "fullpage"}})"#);
    let mut hidden = gt(&d, GT_PANEL, 3, false, false, None);
    hidden["visible"] = json!(false);
    assert!(gt_host(&mut d, 10, MAIN, hidden.clone()).is_empty(), "after get.php, display:none and opacity 0");
    let mut shown = gt(&d, GT_PANEL, 3, true, false, None);
    shown["rect"] = face.clone();
    let e = gt_host(&mut d, 20, MAIN, shown.clone());
    assert_eq!((field(&e[0], "variant"), field(&e[0], "state"), field(&e[0], "taskType"), field(&e[0], "bbox"),
                field(&e[0], "click")), (json!("v3"), json!("challenge"), json!("unknown"), face, Value::Null),
               "the panel shown is the task's window; its kind not told yet");
    d.response(MAIN, GT3_AJAX, r#"geetest_1792444149803({"status": "success", "data": {"result": "slide"}})"#);
    d.response(MAIN, GT3_GET, r#"geetest_1792444150552({"gt": "81388ea1", "challenge": "98691c22j6", "bg": "pictures/gt/9c8ef4d1a/bg/ab2e466b6.jpg", "fullbg": "pictures/gt/9c8ef4d1a/9c8ef4d1a.jpg", "ypos": 78})"#);
    shown["task"] = json!("slider");
    let e = gt_host(&mut d, 30, MAIN, shown.clone());
    assert_eq!((field(&e[0], "taskType"), field(&e[0], "rounds")), (json!("slider"), json!(1)));
    let token = json!({"vendor": vendor, "index": GT_PANEL, "container": null});
    let e = host(&mut d, 40, json!({"containers": [shown], "tokens": [token]}));
    assert_eq!(field(&e[0], "state"), "solved");
    assert_eq!(names(&gt_host(&mut d, 50, MAIN, hidden)), ["captchaGone"]);
}

#[test]
fn a_geetest_captchas_markup_tells_its_kind_its_open_task_and_its_pass() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let seen = gt(&d, GT_V4, 1, false, false, Some("slider"));
    let e = gt_host(&mut d, 10, MAIN, seen);
    assert_eq!((field(&e[0], "taskType"), field(&e[0], "state")), (json!("slider"), json!("ready")),
               "v4 builds its box at init: the kind is known before it opens (E4a-3, E4a-4)");
    let seen = gt(&d, GT_V4, 1, true, false, Some("slider"));
    let e = gt_host(&mut d, 20, MAIN, seen);
    assert_eq!((names(&e), field(&e[0], "state")), (vec!["captchaStateChanged".to_string()], json!("challenge")));
    let seen = gt(&d, GT_V4, 1, false, true, Some("slider"));
    assert_eq!(field(&gt_host(&mut d, 30, MAIN, seen)[0], "state"), "solved");
    let seen = gt(&d, GT_V4, 1, false, false, None);
    let e = gt_host(&mut d, 40, MAIN, seen);
    assert_eq!((field(&e[0], "state"), field(&e[0], "taskType")), (json!("expired"), json!("unknown")),
               "the pass and the kind went: the rule's task");
}

#[test]
fn a_geetest_response_before_its_widget_shows_counts_once_it_does() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let line: Value = serde_json::from_str(&d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT))).expect("a debug line");
    assert_eq!(line, json!({"version": "v4", "endpoint": "load", "raw": "slide", "kind": "slider", "round": true, "passed": null,
                           "board": null}));
    let seen = gt(&d, GT_V4, 1, false, false, Some("icon-click"));
    let e = gt_host(&mut d, 10, MAIN, seen);
    assert_eq!(names(&e), ["captchaDetected"]);
    assert_eq!((field(&e[0], "taskType"), field(&e[0], "state"), field(&e[0], "rounds")),
               (json!("slider"), json!("ready"), json!(1)), "the response's kind over the markup's; ready until the box opens");
    assert_eq!(d.response(MAIN, "https://static.geetest.com/v4/gt4.js", "x"), "", "not GeeTest's API: no line");
    assert_eq!(d.response(MAIN, GT_LOAD, "<html>502</html>"), "", "unreadable: no line");
}

#[test]
fn a_geetest_response_counts_for_its_frame_and_version_only() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    obs(&mut d, 5, json!({"kind": "frame", "frame": "S", "parent": MAIN, "url": "https://site.test/login", "committed": true}));
    let seen = gt(&d, GT_V4, 1, false, false, None);
    gt_host(&mut d, 10, MAIN, seen.clone());
    assert!(!d.response("S", GT_LOAD, &gt_load("slide", GT_LOT)).is_empty(), "the line is written whoever's it is");
    d.response(MAIN, GT3_GET, r#"geetest_1({"status": "success", "data": {"pic": "/captcha_v3/a.jpg", "pic_type": "icon"}})"#);
    d.response("X", GT_VERIFY, &gt_verify("success", GT_LOT));
    assert!(gt_host(&mut d, 20, MAIN, seen).is_empty());
    let c = &d.captchas()[0];
    assert_eq!((c.task_type.as_str(), c.rounds, c.state), ("unknown", 0, State::Ready),
               "a site frame's, v3's and an unknown frame's responses are not the main frame's v4 widget's");
}

#[test]
fn a_v4_pass_holds_until_the_next_load_and_a_failure_is_a_rejection() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let shown = |d: &Detector, open: bool| gt(d, GT_V4, 1, open, false, None);
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    let seen = shown(&d, true);
    let e = gt_host(&mut d, 10, MAIN, seen);
    assert_eq!((field(&e[0], "state"), field(&e[0], "taskType"), field(&e[0], "rounds")),
               (json!("challenge"), json!("slider"), json!(1)));
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    let seen = shown(&d, true);
    let e = gt_host(&mut d, 20, MAIN, seen);
    assert_eq!(field(&e[0], "state"), "solved", "GeeTest's own verdict on the task, before its markup says so");
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    let seen = shown(&d, false);
    let e = gt_host(&mut d, 30, MAIN, seen);
    assert_eq!((field(&e[0], "state"), field(&e[0], "taskType"), field(&e[0], "rounds")),
               (json!("expired"), json!("slider"), json!(2)), "a new lot: the pass no longer holds");
    let seen = shown(&d, true);
    assert_eq!(field(&gt_host(&mut d, 40, MAIN, seen)[0], "state"), "challenge");
    let line: Value = serde_json::from_str(&d.response(MAIN, GT_VERIFY, &gt_verify("fail", GT_LOT))).unwrap();
    assert_eq!((line["endpoint"].clone(), line["passed"].clone()), (json!("verify"), json!(false)));
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT)); // the next picture after the failure
    let seen = shown(&d, true);
    gt_host(&mut d, 50, MAIN, seen);
    let c = &d.captchas()[0];
    assert_eq!((c.state, c.rejections, c.rounds), (State::Challenge, 1, 3));
}

#[test]
fn an_ai_verify_success_before_the_click_is_no_pass() {
    // Recon 2026-10-20: for kind ai the demo's /verify answers success 0.6-7 s after /load, before any input; the widget
    // passes (root geetest_lock_success, onSuccess, getValidate) only once its button is clicked.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_load("ai", GT_LOT));
    let seen = gt(&d, GT_V4, 1, false, false, None);
    let e = gt_host(&mut d, 10, MAIN, seen.clone());
    assert_eq!((field(&e[0], "taskType"), field(&e[0], "state"), field(&e[0], "rounds")),
               (json!("checkbox"), json!("ready"), json!(0)), "ai: no task");
    let line: Value = serde_json::from_str(&d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT))).unwrap();
    assert_eq!(line["passed"], json!(true), "the line tells what GeeTest answered");
    assert!(gt_host(&mut d, 20, MAIN, seen).is_empty(), "no pass before the click");
    assert_eq!(d.captchas()[0].state, State::Ready);
    let seen = gt(&d, GT_V4, 1, false, true, None);
    let e = gt_host(&mut d, 30, MAIN, seen);
    assert_eq!((field(&e[0], "state"), field(&e[0], "taskType")), (json!("solved"), json!("checkbox")),
               "the root's geetest_lock_success after the click");
    d.response(MAIN, GT_VERIFY, &gt_verify("fail", GT_LOT));
    let seen = gt(&d, GT_V4, 1, false, false, None);
    gt_host(&mut d, 40, MAIN, seen);
    assert_eq!(d.captchas()[0].rejections, 1, "a failure is a rejection whatever the kind");
}

#[test]
fn a_v3_widget_takes_its_kind_from_the_responses_and_its_pass_from_its_field() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT3_GETTYPE, r#"geetest_1792444141811({"status": "success", "data": {"type": "fullpage", "slide": "/static/js/slide.7.9.3.js"}})"#);
    let seen = gt(&d, GT_V3, 1, false, false, None);
    let e = gt_host(&mut d, 10, MAIN, seen);
    assert_eq!(field(&e[0], "taskType"), "checkbox", "fullpage: the button first");
    d.response(MAIN, GT3_AJAX, r#"geetest_1792444149803({"status": "success", "data": {"result": "slide"}})"#);
    d.response(MAIN, GT3_GET, r#"geetest_1792444150552({"gt": "81388ea1", "challenge": "98691c22j6", "bg": "pictures/gt/9c8ef4d1a/bg/ab2e466b6.jpg", "fullbg": "pictures/gt/9c8ef4d1a/9c8ef4d1a.jpg", "slice": "pictures/gt/9c8ef4d1a/slice/ab2e466b6.png", "ypos": 78, "type": "multilink"})"#);
    let seen = gt(&d, GT_V3, 1, true, false, Some("slider"));
    let e = gt_host(&mut d, 20, MAIN, seen);
    assert_eq!((field(&e[0], "state"), field(&e[0], "taskType"), field(&e[0], "rounds")),
               (json!("challenge"), json!("slider"), json!(1)));
    let seen = gt(&d, GT_V3, 1, false, false, Some("slider"));
    let (inside, outside) = (gt_token(&d, Some(1)), gt_token(&d, None));
    let e = host(&mut d, 30, json!({"containers": [seen.clone()], "tokens": [inside]}));
    assert_eq!(field(&e[0], "state"), "solved", "geetest_validate filled in the holder's form (gt.js's own place)");
    let e = host(&mut d, 40, json!({"containers": [seen.clone()], "tokens": []}));
    assert_eq!(field(&e[0], "state"), "expired");
    let e = host(&mut d, 50, json!({"containers": [seen], "tokens": [outside]}));
    assert_eq!(field(&e[0], "state"), "solved", "the form moved to the site's form (2captcha's demo): the only v3 widget's");
}

/// GeeTest v3's filled `.geetest_form input[name=geetest_validate]` as the host probe reports it: the v3 rule's field,
/// held by the rule's element `owner` (None: outside every one of them, in a form the site moved it to).
fn gt_token(d: &Detector, owner: Option<u64>) -> Value {
    let vendor = d.pack().vendors.iter().position(|v| v.id == "geetest").unwrap();
    json!({"vendor": vendor, "index": GT_V3, "container": owner})
}

#[test]
fn a_v3_field_never_solves_a_v4_captcha() {
    // Codex final review: a solved v3 widget hidden with its field kept, an unsolved v4 widget the only one shown.
    for owner in [Some(1), None] {
        let mut d = Detector::builtin();
        page(&mut d, 0);
        let mut v3 = gt(&d, GT_V3, 1, false, false, None);
        v3["visible"] = json!(false);
        let (v4, token) = (gt(&d, GT_V4, 2, false, false, None), gt_token(&d, owner));
        host(&mut d, 10, json!({"containers": [v3, v4], "tokens": [token]}));
        let cs = d.captchas();
        assert_eq!((cs.len(), cs[0].variant.as_str(), cs[0].state), (1, "v4", State::Ready), "{owner:?}");
    }
    // Both shown, the field outside them: the v3 rule's only element's, never v4's.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let (v3, v4, token) = (gt(&d, GT_V3, 1, false, false, None), gt(&d, GT_V4, 2, false, false, None), gt_token(&d, None));
    host(&mut d, 10, json!({"containers": [v3, v4], "tokens": [token]}));
    let got: Vec<_> = d.captchas().iter().map(|c| (c.variant.clone(), c.state)).collect();
    assert_eq!(got, [("v3".to_string(), State::Solved), ("v4".to_string(), State::Ready)]);
}

#[test]
fn a_v3_field_solves_the_v3_widget_that_holds_it_only() {
    // Two v3 widgets: the field in one's holder is that one's pass; one outside both cannot be told whose: neither's.
    for (owner, want) in [(Some(2), [State::Ready, State::Solved]), (None, [State::Ready, State::Ready])] {
        let mut d = Detector::builtin();
        page(&mut d, 0);
        let (a, b) = (crowded(gt(&d, GT_V3, 1, false, false, None), true), crowded(gt(&d, GT_V3, 2, false, false, None), true));
        let token = gt_token(&d, owner);
        host(&mut d, 10, json!({"containers": [a, b], "tokens": [token]}));
        let got: Vec<_> = d.captchas().iter().map(|c| c.state).collect();
        assert_eq!(got, want, "{owner:?}");
    }
}

#[test]
fn another_vendors_field_outside_its_rules_element_is_that_rules_alone() {
    // Final review (Codex): only GeeTest's rules share a version. Another vendor's two rules of one variant, one element
    // each: a field outside rule 0's element counts for it, as at a8ced93, never for rule 1's.
    let pack = ombra_captcha::signatures::Pack::from_json(
        r#"{"version": "x", "vendors": [{"id": "a", "containers": [{"selector": ".a", "token": "input.t"},
                                                                  {"selector": ".b", "token": "input.t"}]}]}"#,
    )
    .unwrap();
    let mut d = Detector::new(std::sync::Arc::new(pack));
    page(&mut d, 0);
    let seen = |index: usize, id: u64| json!({"vendor": 0, "index": index, "id": id, "visible": true, "alone": true,
                                              "rect": {"x": 0.0, "y": 0.0, "width": 300.0, "height": 100.0}});
    host(&mut d, 10, json!({"containers": [seen(0, 1), seen(1, 2)], "tokens": [{"vendor": 0, "index": 0, "container": null}]}));
    let got: Vec<_> = d.captchas().iter().map(|c| c.state).collect();
    assert_eq!(got, [State::Solved, State::Ready]);
}

#[test]
fn a_new_document_drops_the_geetest_responses_of_the_old() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let login = json!({"kind": "frame", "frame": "S", "parent": MAIN, "url": "https://site.test/login", "committed": true});
    obs(&mut d, 5, login.clone());
    d.response("S", GT_LOAD, &gt_load("slide", GT_LOT));
    let seen = gt(&d, GT_V4, 1, false, false, None);
    assert_eq!(field(&gt_host(&mut d, 10, "S", seen.clone())[0], "taskType"), "slider", "a widget in a site frame");
    assert_eq!(names(&obs(&mut d, 20, login)), ["captchaGone"], "the frame's new document");
    let e = gt_host(&mut d, 30, "S", seen.clone());
    assert_eq!((field(&e[0], "taskType"), field(&e[0], "rounds")), (json!("unknown"), json!(0)), "the old /load is gone");
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    page(&mut d, 40);
    assert_eq!(field(&gt_host(&mut d, 50, MAIN, seen)[0], "taskType"), "unknown", "a navigation drops them too");
}

#[test]
fn a_v4_verify_success_without_its_task_load_is_no_pass() {
    // Review (plan E4a): a /load the browser did not copy (over the cap, unreadable, missed) leaves no task known — a
    // success then is no pass, a failure no rejection.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let seen = gt(&d, GT_V4, 1, true, false, None);
    gt_host(&mut d, 10, MAIN, seen.clone());
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    d.response(MAIN, GT_VERIFY, &gt_verify("fail", GT_LOT));
    assert!(gt_host(&mut d, 20, MAIN, seen).is_empty());
    let c = &d.captchas()[0];
    assert_eq!((c.state, c.rejections), (State::Challenge, 0));
}

#[test]
fn an_old_verify_after_a_new_load_is_no_pass_nor_rejection() {
    let (old, new) = ("4b0f2c1d9e8a4f6b8c7d6e5f4a3b2c1d", GT_LOT);
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_load("slide", old));
    d.response(MAIN, GT_LOAD, &gt_load("slide", new));
    d.response(MAIN, GT_VERIFY, &gt_verify("success", old));
    d.response(MAIN, GT_VERIFY, &gt_verify("fail", old));
    let seen = gt(&d, GT_V4, 1, true, false, None);
    let e = gt_host(&mut d, 10, MAIN, seen.clone());
    assert_eq!((field(&e[0], "state"), field(&e[0], "rejections"), field(&e[0], "rounds")),
               (json!("challenge"), json!(0), json!(2)), "the old lot's verdicts answer no challenge shown now");
    d.response(MAIN, GT_VERIFY, &gt_verify("success", new));
    assert_eq!(field(&gt_host(&mut d, 20, MAIN, seen)[0], "state"), "solved", "the new lot's verdict does");
}

#[test]
fn a_markers_pass_is_its_own_widgets() {
    // Review: two v4 roots, one passed (the probe reports solved per element) — only that one is solved.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let (a, b) = (gt(&d, GT_V4, 1, false, true, None), gt(&d, GT_V4, 2, false, false, None));
    host(&mut d, 10, json!({"containers": [a, b]}));
    let mut states: Vec<_> = d.captchas().iter().map(|c| c.state).collect();
    states.sort_by_key(|s| format!("{s:?}"));
    assert_eq!(states, [State::Ready, State::Solved]);
}

#[test]
fn geetest_responses_are_withheld_from_two_widgets_of_one_version() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    let (a, b) = (gt(&d, GT_V4, 1, false, false, None), gt(&d, GT_V4, 2, false, false, None));
    host(&mut d, 10, json!({"containers": [a, b]}));
    let cs = d.captchas();
    assert_eq!(cs.len(), 2);
    for c in cs {
        assert_eq!((c.task_type.as_str(), c.state, c.rounds), ("unknown", State::Ready, 0), "no response applies to either");
    }
}

#[test]
fn geetest_v4_with_a_field_outside_geetest_form_is_not_a_pass() {
    // The pack's token selector is v3's `.geetest_form input[name=geetest_validate]` (tests/signatures.rs); a v4 page's
    // same-named field is not reported by the probe, so a lone v4 ai widget stays ready.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let seen = gt(&d, GT_V4, 1, false, false, None);
    host(&mut d, 10, json!({"containers": [seen], "tokens": []}));
    assert_eq!(d.captchas()[0].state, State::Ready);
}

/// `seen` as one of several elements of its rule in the document.
fn crowded(mut seen: Value, visible: bool) -> Value {
    seen["alone"] = json!(false);
    seen["visible"] = json!(visible);
    seen
}

#[test]
fn a_hidden_second_widget_still_makes_geetest_responses_ambiguous() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let (a, b) = (crowded(gt(&d, GT_V4, 1, false, false, None), true), crowded(gt(&d, GT_V4, 2, false, false, None), false));
    host(&mut d, 10, json!({"containers": [a.clone(), b]}));
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    let b = crowded(gt(&d, GT_V4, 2, false, false, None), false);
    host(&mut d, 20, json!({"containers": [a, b]}));
    let c = &d.captchas()[0];
    assert_eq!((c.task_type.as_str(), c.state, c.rounds), ("unknown", State::Ready, 0));
}

#[test]
fn a_lone_geetest_entry_not_alone_in_its_rule_takes_no_response() {
    // The probe reports one outermost element yet `alone: false` (a hidden duplicate nested inside it): ambiguous.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let seen = crowded(gt(&d, GT_V4, 1, false, false, None), true);
    host(&mut d, 10, json!({"containers": [seen.clone()]}));
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    host(&mut d, 20, json!({"containers": [seen]}));
    let c = &d.captchas()[0];
    assert_eq!((c.task_type.as_str(), c.state, c.rounds), ("unknown", State::Ready, 0));
}

#[test]
fn geetest_responses_of_an_ambiguous_document_do_not_pass_to_the_one_left() {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    // Responses before the probe are kept ...
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    let two = |d: &Detector| vec![crowded(gt(d, GT_V4, 1, false, false, None), true), crowded(gt(d, GT_V4, 2, false, false, None), true)];
    let both = two(&d);
    host(&mut d, 10, json!({"containers": both}));
    // ... until the probe finds two widgets; later ones are not kept either.
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    d.response(MAIN, GT_VERIFY, &gt_verify("fail", GT_LOT));
    // B hides but stays in the DOM, then goes: A alone again, with an empty state.
    let hidden = vec![crowded(gt(&d, GT_V4, 1, false, false, None), true), crowded(gt(&d, GT_V4, 2, false, false, None), false)];
    host(&mut d, 20, json!({"containers": hidden}));
    let a = gt(&d, GT_V4, 1, false, false, None);
    host(&mut d, 30, json!({"containers": [a.clone()]}));
    let c = &d.captchas()[0];
    assert_eq!((c.task_type.as_str(), c.state, c.rounds, c.rejections), ("unknown", State::Ready, 0, 0));
    // Only the responses after count.
    d.response(MAIN, GT_LOAD, &gt_load("slide", "aaaa"));
    d.response(MAIN, GT_VERIFY, &gt_verify("success", "aaaa"));
    host(&mut d, 40, json!({"containers": [a]}));
    assert_eq!(d.captchas()[0].state, State::Solved);
}

#[test]
fn geetest_ambiguity_ends_when_no_widget_of_its_version_is_left() {
    // Opus final review: a modal with two v4 widgets closes (both removed); later one widget comes, its ai /load before
    // the probe sees its root (ai has no markup of its kind): the kind is the response's.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let two = vec![crowded(gt(&d, GT_V4, 1, false, false, None), true), crowded(gt(&d, GT_V4, 2, false, false, None), true)];
    host(&mut d, 10, json!({"containers": two}));
    assert_eq!(names(&host(&mut d, 20, json!({"containers": []}))), ["captchaGone", "captchaGone"]);
    d.response(MAIN, GT_LOAD, &gt_load("ai", GT_LOT));
    let one = gt(&d, GT_V4, 3, false, false, None);
    host(&mut d, 30, json!({"containers": [one]}));
    let c = &d.captchas()[0];
    assert_eq!((c.task_type.as_str(), c.state), ("checkbox", State::Ready));
}

#[test]
fn a_v3_field_outside_every_holder_needs_the_rule_alone() {
    // Re-review (Codex): several v3 holders (nested, say) reach the detector as one container, not alone; a filled field
    // outside every holder cannot be told whose: no pass.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let (seen, token) = (crowded(gt(&d, GT_V3, 1, false, false, None), true), gt_token(&d, None));
    host(&mut d, 10, json!({"containers": [seen], "tokens": [token]}));
    assert_eq!(d.captchas()[0].state, State::Ready);
}

/// A GeeTest v3 field as the host probe reports it for rule `index`: held by the version's widget `owner` (plan E4b:
/// the probe looks for the holder over every rule of the version), or by none.
fn gt_field(d: &Detector, index: usize, owner: Option<u64>) -> Value {
    let vendor = d.pack().vendors.iter().position(|v| v.id == "geetest").unwrap();
    json!({"vendor": vendor, "index": index, "container": owner})
}

#[test]
fn a_v3_field_is_the_pass_of_the_widget_of_its_version_that_holds_it_only() {
    // Codex (plan E4b review): with v3 split into the radar's rule and the bind panel's, each rule has one element, and
    // a field outside a rule's elements passed that rule's only one — the panel took the radar's own form. Now the
    // holder is any widget of the version (the probe looks over every v3 rule), and a field outside them all passes the
    // version's only widget: with a radar and a panel, none.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let (radar, panel) = (gt(&d, GT_V3, 1, false, false, None), gt(&d, GT_PANEL, 2, true, false, None));
    let held = [gt_field(&d, GT_V3, Some(1)), gt_field(&d, GT_PANEL, Some(1))];
    host(&mut d, 10, json!({"containers": [radar.clone(), panel.clone()], "tokens": held}));
    let states = |d: &Detector| d.captchas().iter().map(|c| (c.variant.clone(), c.state)).collect::<Vec<_>>();
    assert_eq!(states(&d), [("v3".to_string(), State::Solved), ("v3".to_string(), State::Challenge)],
               "the radar's form passes the radar, never the panel beside it");
    let outside = [gt_field(&d, GT_V3, None), gt_field(&d, GT_PANEL, None)];
    host(&mut d, 20, json!({"containers": [radar, panel], "tokens": outside}));
    assert_eq!(states(&d), [("v3".to_string(), State::Expired), ("v3".to_string(), State::Challenge)],
               "a field outside both of two v3 widgets: nobody's");
}

#[test]
fn a_hidden_widget_makes_a_field_outside_every_widget_nobodys() {
    // Codex (plan E4b review): a hidden v3 radar beside the bind panel shown — two widgets of the version — and a filled
    // field outside both: the panel, its rule's only element, is not passed by it.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let mut radar = gt(&d, GT_V3, 1, false, false, None);
    radar["visible"] = json!(false);
    let panel = gt(&d, GT_PANEL, 2, true, false, None);
    let outside = [gt_field(&d, GT_V3, None), gt_field(&d, GT_PANEL, None)];
    host(&mut d, 10, json!({"containers": [radar, panel], "tokens": outside}));
    assert_eq!(d.captchas().iter().map(|c| c.state).collect::<Vec<_>>(), [State::Challenge]);
}

#[test]
fn a_v4_button_beside_a_bind_root_passes_by_its_own_markers_only() {
    // Codex (plan E4b review): a v4 button widget and a bind root in one document — two widgets of the version. Each one's
    // pass is its own markup (the probe reads a marker outside a widget only when the version has one widget,
    // tests/signatures.rs and the browser check of task 1), and GeeTest's answers go to neither (C165).
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    let button = gt(&d, GT_V4, 1, false, false, None);
    let mut bind = gt(&d, GT_BIND, 2, true, false, Some("slider"));
    bind["rect"] = json!({"x": 550.0, "y": 257.0, "width": 340.0, "height": 386.0});
    host(&mut d, 10, json!({"containers": [button.clone(), bind.clone()]}));
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    bind["solved"] = json!(true);
    host(&mut d, 20, json!({"containers": [button, bind]}));
    let got: Vec<_> = d.captchas().iter().map(|c| (c.state, c.task_type.clone())).collect();
    assert_eq!(got, [(State::Ready, "unknown".to_string()), (State::Solved, "slider".to_string())],
               "the bind root's own lock class; the button stays ready, no /load or /verify applied to either");
}

/// A v4 /load of a board task (plan E4c-2): `ques` as served.
fn gt_board(kind: &str, ques: &str) -> String {
    format!(r#"geetest_1792443493797({{"status": "success", "data": {{"lot_number": "{GT_LOT}", "captcha_type": "{kind}", "imgs": [], "ques": {ques}, "payload": "AgFD"}}}})"#)
}
// The recon's two match boards of one lot (qa/out/g-recon/v4en-iconcrush-1: the second after a refresh).
const MATCH_1: &str = "[[1, 3, 2], [2, 3, 0], [0, 2, 3]]";
const MATCH_2: &str = "[[2, 2, 3], [1, 2, 3], [1, 3, 0]]";

#[test]
fn a_v4_board_comes_with_its_load_each_load_a_serial_of_its_own_and_goes_with_a_load_of_another_kind() {
    // Plan E4c-2: GeeTest's own board, kept with the kind per (host frame, version); a refresh of the same lot is a new
    // board, a /load of another kind (or one whose ques is no board) leaves none. Never on the wire; the debug line has
    // its size only.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let line: Value = serde_json::from_str(&d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_1))).expect("a line");
    assert_eq!((line["kind"].clone(), line["board"].clone()), (json!("icon-swap"), json!("3x3")));
    assert!(!line.to_string().contains('['), "the board's size, never its values: {line}");
    let seen = gt(&d, GT_V4, 1, true, false, None);
    let e = gt_host(&mut d, 10, MAIN, seen.clone());
    assert_eq!((field(&e[0], "state"), field(&e[0], "taskType")), (json!("challenge"), json!("icon-swap")));
    assert!(field(&e[0], "board").is_null(), "not on the wire");
    let first = d.captchas()[0].board.clone().expect("the board");
    assert_eq!((first.kind, first.cells.clone()), ("icon-swap", vec![vec![1, 3, 2], vec![2, 3, 0], vec![0, 2, 3]]));
    d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_2));
    gt_host(&mut d, 20, MAIN, seen.clone());
    let second = d.captchas()[0].board.clone().expect("the refreshed board");
    assert!(second.serial > first.serial && second.cells == vec![vec![2, 2, 3], vec![1, 2, 3], vec![1, 3, 0]]);
    d.response(MAIN, GT_VERIFY, &gt_verify("fail", GT_LOT));
    gt_host(&mut d, 30, MAIN, seen.clone());
    assert_eq!((d.captchas()[0].board.clone(), d.captchas()[0].rejections), (Some(second.clone()), 1),
               "a verdict keeps the board");
    d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_2));
    gt_host(&mut d, 40, MAIN, seen.clone());
    let third = d.captchas()[0].board.clone().expect("the next board");
    assert!(third.serial > second.serial && third.cells == second.cells, "the same values: a new board all the same");
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    gt_host(&mut d, 50, MAIN, seen.clone());
    assert_eq!((d.captchas()[0].task_type.as_str(), d.captchas()[0].board.clone()), ("slider", None));
    d.response(MAIN, GT_LOAD, &gt_board("winlinze", "[[1, 0], [0, 1]]"));
    gt_host(&mut d, 60, MAIN, seen);
    assert_eq!((d.captchas()[0].task_type.as_str(), d.captchas()[0].board.clone()), ("icon-gobang", None),
               "no board as served: the kind alone");
}

#[test]
fn two_v4_widgets_in_one_document_get_no_board() {
    // C165: GeeTest's answers name no widget — with two of its version in the document neither gets the board; the
    // kind is the markup's. The solver hands such a task off (tests/board.rs).
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_1));
    let (a, b) = (gt(&d, GT_V4, 1, true, false, Some("icon-swap")), gt(&d, GT_V4, 2, false, false, None));
    host(&mut d, 10, json!({"containers": [a.clone(), b.clone()]}));
    d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_2));
    host(&mut d, 20, json!({"containers": [a, b]}));
    let shown = d.captchas().into_iter().find(|c| c.state == State::Challenge).expect("the box shown");
    assert_eq!((shown.task_type.as_str(), shown.board), ("icon-swap", None));
}

#[test]
fn a_board_in_a_site_frame_is_no_board_to_play() {
    // Plan E4c-5, as GeeTest's button (C176): the browser aims in the main frame only — a site frame's widget keeps
    // /load's kind, and no board: the task stays the client's.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    obs(&mut d, 5, json!({"kind": "frame", "frame": "S", "parent": MAIN, "url": "https://site.test/login", "committed": true}));
    d.response("S", GT_LOAD, &gt_board("winlinze", "[[4, 3, 1, 3, 4], [1, 0, 2, 0, 0], [3, 1, 1, 0, 4], [1, 2, 2, 3, 4], [0, 1, 0, 2, 4]]"));
    let seen = gt(&d, GT_BIND, 1, true, false, None);
    let e = gt_host(&mut d, 10, "S", seen);
    assert_eq!((field(&e[0], "state"), field(&e[0], "taskType")), (json!("challenge"), json!("icon-gobang")));
    assert_eq!(d.captchas()[0].board, None);
}

#[test]
fn a_new_boards_load_is_the_captchas_board_serial_at_once() {
    // Plan E4c-5 (Codex review): the board's serial the browser checks a cell's click against is the frame's last
    // /load's at once — not the captcha's as last reconciled, which a refresh changes only at the next observation.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_1));
    let seen = gt(&d, GT_V4, 1, true, false, None);
    gt_host(&mut d, 10, MAIN, seen.clone());
    let c = d.captchas()[0].clone();
    let first = c.board.clone().expect("the board").serial;
    assert_eq!(d.board_serial(c.id), Some(first));
    d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_2));
    assert_eq!(d.captchas()[0].board.as_ref().map(|b| b.serial), Some(first), "the captcha's: as last reconciled");
    assert_eq!(d.board_serial(c.id), Some(first + 1), "the frame's: the new board already");
    d.response(MAIN, GT_LOAD, &gt_load("slide", GT_LOT));
    assert_eq!(d.board_serial(c.id), None, "a /load of another kind: no board");
    assert_eq!(d.board_serial(c.id + 7), None, "no such captcha");
    let mut two = Detector::builtin();
    page(&mut two, 0);
    two.response(MAIN, GT_LOAD, &gt_board("match", MATCH_1));
    let (a, b) = (gt(&two, GT_V4, 1, true, false, None), gt(&two, GT_V4, 2, false, false, None));
    host(&mut two, 10, json!({"containers": [a, b]}));
    assert!(two.captchas().iter().all(|c| two.board_serial(c.id).is_none()), "two widgets of the version (C165)");
}

// Step 4в-2 (plan E4c2).

#[test]
fn a_load_whose_ques_is_no_board_drops_the_board_before_it() {
    // Plan E4c-2 (4в task 1's minor): a board kind's /load with no board as served leaves none — for the browser's aim
    // at once (board_serial), for the captcha at the next observation; the kind stays /load's.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_1));
    let seen = gt(&d, GT_V4, 1, true, false, None);
    gt_host(&mut d, 10, MAIN, seen.clone());
    let c = d.captchas()[0].clone();
    assert!(c.board.is_some() && d.board_serial(c.id).is_some());
    d.response(MAIN, GT_LOAD, &gt_board("match", "[[1, 3, 2], [2, 3], [0, 2, 3]]"));
    assert_eq!(d.board_serial(c.id), None, "at once");
    assert!(d.captchas()[0].board.is_some(), "the captcha as last reconciled");
    gt_host(&mut d, 20, MAIN, seen);
    assert_eq!((d.captchas()[0].task_type.as_str(), d.captchas()[0].board.clone()), ("icon-swap", None));
}

/// A GeeTest root hidden: the host probe answers no markup for it.
fn gt_hidden(d: &Detector, index: usize, id: u64) -> Value {
    let mut seen = gt(d, index, id, false, false, None);
    seen["visible"] = json!(false);
    seen
}

#[test]
fn a_bind_box_hidden_at_geetests_pass_is_solved_first_and_gone_at_the_next_observation() {
    // Plan E4c2-3 (4в final review I2): a site's hideBindSuccess hides bind's box at GeeTest's success — the
    // observation that first sees it hidden is the first to see the pass: one reconcile more, solved (a person's pass
    // and the module's alike), gone at the next observation that still sees it hidden.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_1));
    let shown = gt(&d, GT_BIND, 7, true, false, None);
    assert_eq!(names(&gt_host(&mut d, 10, MAIN, shown)), ["captchaDetected"]);
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    let hidden = gt_hidden(&d, GT_BIND, 7);
    let e = gt_host(&mut d, 20, MAIN, hidden.clone());
    assert_eq!(names(&e), ["captchaStateChanged"]);
    assert_eq!((field(&e[0], "state"), field(&e[0], "taskType")), (json!("solved"), json!("icon-swap")));
    let e = gt_host(&mut d, 30, MAIN, hidden);
    assert_eq!((names(&e), field(&e[0], "state")), (vec!["captchaGone".to_string()], json!("solved")));
    assert!(d.captchas().is_empty());
}

#[test]
fn a_geetest_box_hidden_without_its_lots_pass_is_gone_at_once_as_before() {
    // Plan E4c2-3: only GeeTest's pass of the lot shown, not announced yet, keeps a box one observation more — closed
    // without one, a pass of a lot before the last /load, a pass already announced (the success shown 2 s), two widgets
    // of the version (C165) go at the first observation that sees them hidden. Other vendors' containers:
    // a_vendor_drawn_into_the_page_is_found_by_its_container.
    let gone = |d: &mut Detector, t: u64| {
        let hidden = gt_hidden(d, GT_BIND, 7);
        names(&gt_host(d, t, MAIN, hidden))
    };
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_1));
    let shown = gt(&d, GT_BIND, 7, true, false, None);
    gt_host(&mut d, 10, MAIN, shown.clone());
    assert_eq!(gone(&mut d, 20), ["captchaGone"], "closed without a pass");
    gt_host(&mut d, 30, MAIN, shown.clone());
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_2));
    assert_eq!(gone(&mut d, 40), ["captchaGone"], "the pass of the lot before the last /load");
    gt_host(&mut d, 50, MAIN, shown.clone());
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    assert_eq!(field(&gt_host(&mut d, 60, MAIN, shown.clone())[0], "state"), "solved", "the success shown");
    assert_eq!(gone(&mut d, 70), ["captchaGone"], "the pass announced already");
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_board("match", MATCH_1));
    let button = gt(&d, GT_V4, 8, false, false, None);
    host(&mut d, 10, json!({"containers": [shown, button.clone()]}));
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    let hidden = gt_hidden(&d, GT_BIND, 7);
    assert_eq!(names(&host(&mut d, 20, json!({"containers": [hidden, button]}))), ["captchaGone"], "two widgets of v4");
}

#[test]
fn the_debug_logs_copy_of_an_observation_cuts_its_urls_at_the_query_and_changes_nothing_else() {
    // C213 (plan E4c2-4): GeeTest's JSONP puts its lot and captcha_id in a page script's query (4a's recon logs) — the
    // log's copy of an observation cuts every URL in it at its first ? or #: a frame's or navigation's url, the host
    // probe's scripts, its frames' src, its fields' widget frame. Everything else as it came; the detector reads the
    // observation whole.
    let host = json!({"kind": "probe", "frame": MAIN, "role": "host", "result": {
        "scripts": [GT_LOAD, GT_VERIFY, "https://site.test/app.js", "https://site.test/a.js#v2"],
        "containers": [gt(&Detector::builtin(), GT_BIND, 7, true, false, Some("icon-swap"))],
        "tokens": [{"vendor": 3, "frame": ANCHOR}, {"vendor": 5, "index": 1, "container": 7}],
        "frames": [{"src": ANCHOR, "name": "a-1", "visible": true}, {"src": HC_BOX, "name": "", "visible": false}],
        "title": "Log in?", "text": "Who are you? #1"}});
    let line = ombra_captcha::detector::obs_line(&host.to_string());
    assert!(!line.contains("lot_number") && !line.contains("captcha_id"), "{line}");
    let mut want = host.clone();
    want["result"]["scripts"] = json!(["https://gcaptcha4.geetest.com/load", "https://gcaptcha4.geetest.com/verify",
                                       "https://site.test/app.js", "https://site.test/a.js"]);
    want["result"]["tokens"][0]["frame"] = json!("https://www.google.com/recaptcha/api2/anchor");
    want["result"]["frames"][0]["src"] = json!("https://www.google.com/recaptcha/api2/anchor");
    want["result"]["frames"][1]["src"] = json!("https://newassets.hcaptcha.com/captcha/v1/0c2a/static/hcaptcha.html");
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap(), want);
    for kind in ["frame", "navigation"] {
        let o = json!({"kind": kind, "frame": "F1", "parent": MAIN, "url": ANCHOR, "status": 200, "committed": true,
                       "headers": {"server": "a?b"}, "bbox": {"x": 10.5, "y": 20.0, "width": 304.0, "height": 78.0}});
        let mut want = o.clone();
        want["url"] = json!("https://www.google.com/recaptcha/api2/anchor");
        assert_eq!(serde_json::from_str::<Value>(&ombra_captcha::detector::obs_line(&o.to_string())).unwrap(), want, "{kind}");
    }
    let challenge = json!({"kind": "probe", "frame": "C", "role": "challenge",
                           "result": task("image-grid-3x3", "9f1c:88", "Select all images with buses? #2", false)});
    assert_eq!(serde_json::from_str::<Value>(&ombra_captcha::detector::obs_line(&challenge.to_string())).unwrap(), challenge,
               "no URL in it: as it came");
    assert_eq!(ombra_captcha::detector::obs_line("not json"), "", "nothing to log");
}

/// A v4 /load of a slide task, its picture's piece at `ypos` (synthetic values).
fn gt_slide(ypos: u32, lot: &str) -> String {
    format!(r#"geetest_1({{"status": "success", "data": {{"lot_number": "{lot}", "captcha_type": "slide", "bg": "captcha_v4/a/slide/b/bg/c.png", "slice": "captcha_v4/a/slide/b/slice/c.png", "ypos": {ypos}, "arrow": "arrow_1", "payload": "p"}}}})"#)
}
/// v3's sessions of the synthetic answers below: get.php answers one with two characters more (4а's recorded bodies).
const V3_A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const V3_B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
/// A v3 slide get.php or refresh.php body (flat, synthetic), its piece at `ypos`, in session `session`, its `so`.
fn gt3_slide(ypos: u32, session: &str, so: &str) -> String {
    gt3_task(ypos, &format!("{session}xy"), so)
}
/// As gt3_slide, its body's challenge `challenge` whole.
fn gt3_task(ypos: u32, challenge: &str, so: &str) -> String {
    format!(r#"geetest_1({{"gt": "g", "challenge": "{challenge}", "bg": "pictures/gt/a1/bg/b2.jpg", "fullbg": "pictures/gt/a1/a1.jpg", "slice": "pictures/gt/a1/slice/b2.png", "ypos": {ypos}, "xpos": 0, "height": 160{so}, "type": "multilink"}})"#)
}
/// v3's ajax.php asking about session `session`'s task (the challenge as get.php answered it).
fn gt3_ajax(session: &str) -> String {
    gt3_ask(&format!("{session}xy"))
}
/// v3's ajax.php asking about challenge `challenge` whole.
fn gt3_ask(challenge: &str) -> String {
    format!("https://api.geevisit.com/ajax.php?gt=g&challenge={challenge}&w=w&callback=geetest_1")
}
const SO0: &str = r#", "so": 0"#;
#[test]
fn a_slide_tasks_answers_are_the_captchas_slide_numbered_as_boards_never_on_the_wire_nor_in_the_line() {
    // Plan E4d-2: v4's /load slide — its piece row, a serial of its own for each answer (a refresh's, a refusal's next
    // picture too), shared with the boards'; a /load of another kind leaves none. Not in the events, nor in the debug
    // line (no ypos).
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let line: Value = serde_json::from_str(&d.response(MAIN, GT_LOAD, &gt_slide(119, GT_LOT))).unwrap();
    assert_eq!(line, json!({"version": "v4", "endpoint": "load", "raw": "slide", "kind": "slider", "round": true, "passed": null,
                           "board": null}), "the line: the kind, no piece row");
    let (open, closed) = (gt(&d, GT_V4, 1, true, false, Some("slider")), gt(&d, GT_V4, 1, false, false, None));
    let e = gt_host(&mut d, 10, MAIN, open.clone());
    let c = d.captchas()[0].clone();
    let first = c.slide.as_ref().map(|t| (t.version, t.ypos, t.dead)).zip(c.slide.as_ref().map(|t| t.serial));
    assert_eq!(first.map(|f| f.0), Some((Version::V4, 119, false)));
    let first = first.unwrap().1;
    assert_eq!(d.board_serial(c.id), Some(first), "the browser's check of the drag: the slide's serial");
    assert!(!serde_json::to_string(&e).unwrap().contains("119"), "never on the wire");
    d.response(MAIN, GT_LOAD, &gt_slide(50, GT_LOT));
    assert_eq!(d.board_serial(c.id), Some(first + 1), "the frame's new picture, at once");
    gt_host(&mut d, 20, MAIN, open);
    assert_eq!(d.captchas()[0].slide.as_ref().map(|t| (t.ypos, t.serial)), Some((50, first + 1)));
    d.response(MAIN, GT_LOAD, &gt_load("ai", GT_LOT));
    gt_host(&mut d, 30, MAIN, closed);
    assert_eq!((d.captchas()[0].slide.clone(), d.board_serial(c.id)), (None, None), "another kind: no slide");
}

#[test]
fn a_slide_tasks_index_counts_its_gees_slide_pictures_in_the_document_kept_or_not() {
    // Addendum at the review cap: each slide picture of a host frame's version in its document numbers the task the
    // detector keeps (1: the document's first) — one it keeps none of counts too (a row out of range, v3's `so` 1, two
    // widgets of the version); another kind's /load is no picture; a new document counts from 1. The solver's only:
    // not in the line, not on the wire.
    let index = |d: &mut Detector, t: u64, seen: Value| {
        let e = gt_host(d, t, MAIN, seen);
        assert!(!serde_json::to_string(&e).unwrap().contains("index"), "never on the wire");
        d.captchas()[0].slide.as_ref().map(|s| s.index)
    };
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let open = gt(&d, GT_V4, 1, true, false, Some("slider"));
    let line: Value = serde_json::from_str(&d.response(MAIN, GT_LOAD, &gt_slide(119, GT_LOT))).unwrap();
    assert!(line.get("index").is_none() && !line.to_string().contains("119"), "the line: {line}");
    assert_eq!(index(&mut d, 10, open.clone()), Some(1), "the document's first");
    d.response(MAIN, GT_LOAD, &gt_load("ai", GT_LOT));
    d.response(MAIN, GT_LOAD, &gt_slide(150, GT_LOT));
    assert_eq!(index(&mut d, 20, open.clone()), None, "a row out of range: no task");
    d.response(MAIN, GT_LOAD, &gt_slide(50, GT_LOT));
    assert_eq!(index(&mut d, 30, open.clone()), Some(3), "ai's /load no picture, the one not kept a picture");
    let two = vec![crowded(open.clone(), true), crowded(gt(&d, GT_V4, 2, false, false, None), true)];
    host(&mut d, 40, json!({"containers": two}));
    d.response(MAIN, GT_LOAD, &gt_slide(60, GT_LOT));
    host(&mut d, 50, json!({"containers": [open.clone()]}));
    d.response(MAIN, GT_LOAD, &gt_slide(70, GT_LOT));
    assert_eq!(index(&mut d, 60, open), Some(5), "a picture under two widgets counts, their ambiguity over");
    page(&mut d, 70);
    d.response(MAIN, GT_LOAD, &gt_slide(80, GT_LOT));
    let open = gt(&d, GT_V4, 1, true, false, Some("slider"));
    assert_eq!(index(&mut d, 80, open), Some(1), "a new document");
    // v3: get.php under `so` 1 keeps no task, a picture still; get.php under 0, then its refresh.
    let mut d = v3_bind_shown_with(r#", "so": 1"#);
    assert_eq!(d.captchas()[0].slide.as_ref().map(|s| s.index), None);
    let panel = v3_panel(&d, true);
    d.response(MAIN, GT3_GET, &gt3_slide(30, V3_B, SO0));
    assert_eq!(index(&mut d, 20, panel.clone()), Some(2));
    d.response(MAIN, "https://api.geevisit.com/refresh.php?gt=g&challenge=c&callback=geetest_1", &gt3_slide(40, V3_B, ""));
    assert_eq!(index(&mut d, 30, panel), Some(3), "its refresh");
}

#[test]
fn a_geetest_response_the_browser_could_not_copy_breaks_its_frames_slide_chains_until_a_new_document() {
    // Plan E4d, task 3 (A2; Codex's check of the addendum): a GeeTest response of a frame's document the browser did not
    // copy — redirected, too big, a read error, not UTF-8 — may be a slide picture the index never counted: from it the
    // frame's slide tasks, of every version, the one now and every next one, are of index 0 (none known: the solver
    // hands them off) and no aim (board_serial), until the frame's next document. Another URL's miss, or an unknown
    // frame's, is nothing; another frame's is its own. The line: the endpoint, nothing of the URL.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    frame(&mut d, 0, "F1", "https://site.test/inner", 300.0, 200.0);
    let open = gt(&d, GT_V4, 1, true, false, Some("slider"));
    d.response(MAIN, GT_LOAD, &gt_slide(119, GT_LOT));
    gt_host(&mut d, 10, MAIN, open.clone());
    let c = d.captchas()[0].clone();
    let serial = c.slide.as_ref().map(|t| t.serial).expect("a slide task");
    assert_eq!((c.slide.as_ref().map(|t| t.index), d.board_serial(c.id)), (Some(1), Some(serial)));
    assert_eq!(d.response_missed(MAIN, "https://www.google.com/recaptcha/api2/reload?k=a"), "", "not GeeTest's");
    assert_eq!(d.response_missed("F9", GT_LOAD), "", "a frame not known");
    assert_ne!(d.response_missed("F1", GT_LOAD), "", "another frame's");
    gt_host(&mut d, 15, MAIN, open.clone());
    assert_eq!((d.captchas()[0].slide.as_ref().map(|t| t.index), d.board_serial(c.id)), (Some(1), Some(serial)));
    let line: Value = serde_json::from_str(&d.response_missed(MAIN, GT_LOAD)).unwrap();
    assert_eq!(line, json!({"version": "v4", "endpoint": "load", "missed": true}), "the line");
    assert_eq!(d.board_serial(c.id), None, "the task now: no aim, at once");
    gt_host(&mut d, 20, MAIN, open.clone());
    assert_eq!(d.captchas()[0].slide.as_ref().map(|t| (t.serial, t.index)), Some((serial, 0)), "the task now");
    d.response(MAIN, GT_LOAD, &gt_slide(50, GT_LOT));
    gt_host(&mut d, 30, MAIN, open);
    let c = d.captchas()[0].clone();
    assert_eq!((c.slide.as_ref().map(|t| (t.serial, t.index)), d.board_serial(c.id)), (Some((serial + 1, 0)), None),
               "every next task");
    // A new document: from 1 again — then a v3 answer missed breaks the v4 chain of its frame too.
    page(&mut d, 40);
    let open = gt(&d, GT_V4, 1, true, false, Some("slider"));
    d.response(MAIN, GT_LOAD, &gt_slide(80, GT_LOT));
    gt_host(&mut d, 50, MAIN, open.clone());
    let c = d.captchas()[0].clone();
    assert_eq!(c.slide.as_ref().map(|t| t.index), Some(1), "a new document");
    assert!(d.board_serial(c.id).is_some());
    d.response_missed(MAIN, GT3_GET);
    gt_host(&mut d, 60, MAIN, open);
    assert_eq!((d.captchas()[0].slide.as_ref().map(|t| t.index), d.board_serial(c.id)), (Some(0), None), "every Gee of it");
}

#[test]
fn a_page_back_from_the_cache_or_prerendered_starts_its_slide_chains_broken() {
    // Plan E4d, task 3 (A3; Codex's check of the addendum): a page kept aside — the back-forward cache, a prerender —
    // made the tab's is a new document for the detector, its pixels as they were: its slide tasks are of index 0 (the
    // solver hands them off) and no aim; a navigation that loads afresh counts from 1 again.
    let mut d = Detector::builtin();
    obs(&mut d, 0, json!({"kind": "navigation", "frame": MAIN, "url": "https://site.test/", "status": 200, "activation": true}));
    obs(&mut d, 0, json!({"kind": "frame", "frame": MAIN, "url": "https://site.test/", "main": true}));
    let open = gt(&d, GT_V4, 1, true, false, Some("slider"));
    d.response(MAIN, GT_LOAD, &gt_slide(119, GT_LOT));
    gt_host(&mut d, 10, MAIN, open.clone());
    let c = d.captchas()[0].clone();
    assert_eq!((c.slide.as_ref().map(|t| t.index), d.board_serial(c.id)), (Some(0), None), "activated");
    page(&mut d, 20);
    d.response(MAIN, GT_LOAD, &gt_slide(119, GT_LOT));
    gt_host(&mut d, 30, MAIN, open);
    let c = d.captchas()[0].clone();
    assert_eq!(c.slide.as_ref().map(|t| t.index), Some(1), "loaded afresh");
    assert!(d.board_serial(c.id).is_some());
}

#[test]
fn v3s_flat_verdict_answers_its_last_task_a_fail_keeps_the_picture_and_forbidden_kills_it() {
    // Plan E4d-3; recon 2026-10-21 (e4d-v3-*): the radar's float slider — get.php's slide task; ajax.php's flat fail is a
    // rejection on the same picture (the same serial), its success the pass; refresh.php a new picture; forbidden kills
    // the task (the widget dead, error_113).
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT3_GETTYPE, r#"geetest_1({"status": "success", "data": {"type": "fullpage"}})"#);
    let (radar, open) = (gt(&d, GT_V3, 1, false, false, None), gt(&d, GT_V3, 1, true, false, Some("slider")));
    gt_host(&mut d, 10, MAIN, radar.clone());
    d.response(MAIN, GT3_AJAX, r#"geetest_1({"status": "success", "data": {"result": "slide"}})"#);
    d.response(MAIN, GT3_GET, &gt3_slide(77, V3_A, SO0));
    gt_host(&mut d, 20, MAIN, open.clone());
    let c = d.captchas()[0].clone();
    let serial = c.slide.as_ref().map(|t| t.serial).expect("v3's slide task");
    assert_eq!((c.state, c.slide.as_ref().map(|t| (t.version, t.ypos)), d.board_serial(c.id)),
               (State::Challenge, Some((Version::V3, 77)), Some(serial)));
    let line: Value = serde_json::from_str(&d.response(MAIN, &gt3_ajax(V3_A), r#"geetest_1({"success": 0, "message": "fail"})"#)).unwrap();
    assert_eq!((line["endpoint"].clone(), line["raw"].clone(), line["passed"].clone()), (json!("ajax"), json!("fail"), json!(false)));
    gt_host(&mut d, 30, MAIN, open.clone());
    let c = &d.captchas()[0];
    assert_eq!((c.state, c.rejections, c.slide.as_ref().map(|t| t.serial)), (State::Challenge, 1, Some(serial)),
               "a refusal on the same picture");
    d.response(MAIN, &gt3_ajax(V3_A), r#"geetest_1({"success": 1, "message": "success", "validate": "f00df00d", "score": "1"})"#);
    assert_eq!(field(&gt_host(&mut d, 40, MAIN, open.clone())[0], "state"), "solved", "GeeTest's own pass");
    let refresh = "https://api.geevisit.com/refresh.php?gt=g&challenge=c&callback=geetest_1";
    d.response(MAIN, refresh, &gt3_slide(64, V3_A, ""));
    gt_host(&mut d, 50, MAIN, open);
    let c = d.captchas()[0].clone();
    assert_eq!((c.state, c.slide.as_ref().map(|t| (t.ypos, t.serial))), (State::Challenge, Some((64, serial + 1))),
               "a new picture: no pass any more");
    d.response(MAIN, &gt3_ajax(V3_A), r#"geetest_1({"success": 0, "message": "forbidden"})"#);
    gt_host(&mut d, 60, MAIN, radar);
    let c = &d.captchas()[0];
    assert_eq!((c.rejections, c.slide.as_ref().map(|t| t.dead)), (1, Some(true)), "forbidden: no rejection, the task dead");
}

#[test]
fn a_v3_bind_panel_hidden_at_its_slide_pass_is_solved_first_and_gone_at_the_next_observation() {
    // Plan E4d-3 with E4c2-3: v3's bind panel hides at the pass (recon e4d-v3-bind-1: captchaGone without solved in 4в);
    // its ajax.php verdict comes first — solved, then gone.
    let mut d = v3_bind_shown();
    d.response(MAIN, &gt3_ajax(V3_A), r#"geetest_1({"success": 1, "message": "success", "validate": "f00df00d", "score": "1"})"#);
    let hidden = v3_panel(&d, false);
    let e = gt_host(&mut d, 20, MAIN, hidden.clone());
    assert_eq!((names(&e), field(&e[0], "state")), (vec!["captchaStateChanged".to_string()], json!("solved")));
    assert_eq!(names(&gt_host(&mut d, 30, MAIN, hidden)), ["captchaGone"]);
}

/// v3's bind panel, shown (`visible`) or hidden.
fn v3_panel(d: &Detector, visible: bool) -> Value {
    let mut p = gt(d, GT_PANEL, 3, visible, false, visible.then_some("slider"));
    if visible {
        p["rect"] = json!({"x": 580.0, "y": 198.5, "width": 280.0, "height": 287.0});
    } else {
        p["visible"] = json!(false);
    }
    p
}

/// v3's bind panel shown with get.php's slide task of session V3_A.
fn v3_bind_shown() -> Detector {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT3_GETTYPE, r#"geetest_1({"status": "success", "data": {"type": "fullpage"}})"#);
    d.response(MAIN, GT3_AJAX, r#"geetest_1({"status": "success", "data": {"result": "slide"}})"#);
    d.response(MAIN, GT3_GET, &gt3_slide(64, V3_A, SO0));
    let shown = v3_panel(&d, true);
    assert_eq!(names(&gt_host(&mut d, 10, MAIN, shown)), ["captchaDetected"]);
    d
}

#[test]
fn a_v3_bind_panel_hidden_at_its_tasks_forbidden_keeps_it_one_observation_more_dead() {
    // Codex plan review 10: a panel hidden as GeeTest answers forbidden (the widget dead, error_113) stays one
    // observation more, its task dead — the series ends `attempts`, not `gone` —, then goes.
    let mut d = v3_bind_shown();
    d.response(MAIN, &gt3_ajax(V3_A), r#"geetest_1({"success": 0, "message": "forbidden"})"#);
    let hidden = v3_panel(&d, false);
    let e = gt_host(&mut d, 20, MAIN, hidden.clone());
    assert!(!names(&e).contains(&"captchaGone".to_string()), "{:?}", names(&e));
    assert_eq!(d.captchas()[0].slide.as_ref().map(|t| t.dead), Some(true), "its task dead");
    assert_eq!(names(&gt_host(&mut d, 30, MAIN, hidden)), ["captchaGone"]);
}

#[test]
fn a_v3_widgets_so_comes_from_its_get_and_a_refresh_inherits_it() {
    // Codex plan review 2: get.php's so is the widget's; refresh.php names none and keeps it — a task is played only
    // under so 0 (another, or none named: handed off).
    for (so, playable) in [(SO0, true), (r#", "so": 1"#, false), ("", false)] {
        let mut d = v3_bind_shown_with(so);
        assert_eq!(d.captchas()[0].slide.is_some(), playable, "get.php{so}");
        d.response(MAIN, "https://api.geevisit.com/refresh.php?gt=g&challenge=c&callback=geetest_1", &gt3_slide(40, V3_A, ""));
        let open = v3_panel(&d, true);
        gt_host(&mut d, 20, MAIN, open);
        assert_eq!(d.captchas()[0].slide.as_ref().map(|t| t.ypos), playable.then_some(40), "its refresh{so}");
    }
}

/// As v3_bind_shown, get.php naming `so`.
fn v3_bind_shown_with(so: &str) -> Detector {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT3_AJAX, r#"geetest_1({"status": "success", "data": {"result": "slide"}})"#);
    d.response(MAIN, GT3_GET, &gt3_slide(64, V3_A, so));
    let open = v3_panel(&d, true);
    gt_host(&mut d, 10, MAIN, open);
    d
}

#[test]
fn a_late_v3_verdict_of_a_widget_started_again_counts_for_nothing() {
    // Codex plan review 3: the widget started again (a new get.php, another session) while an ajax.php of the old one
    // was out — its fail, its pass, its forbidden touch nothing of the new task; the new session's own counts.
    let mut d = v3_bind_shown();
    d.response(MAIN, GT3_GET, &gt3_slide(30, V3_B, SO0));
    let open = v3_panel(&d, true);
    gt_host(&mut d, 20, MAIN, open);
    let serial = d.captchas()[0].slide.as_ref().map(|t| t.serial);
    for late in [r#"{"success": 0, "message": "fail"}"#, r#"{"success": 0, "message": "forbidden"}"#,
                 r#"{"success": 1, "message": "success", "validate": "v"}"#] {
        d.response(MAIN, &gt3_ajax(V3_A), &format!("geetest_1({late})"));
    }
    let open = v3_panel(&d, true);
    gt_host(&mut d, 30, MAIN, open);
    let c = &d.captchas()[0];
    assert_eq!((c.state, c.rejections, c.slide.as_ref().map(|t| (t.serial, t.dead))), (State::Challenge, 0, serial.map(|s| (s, false))));
    d.response(MAIN, &gt3_ajax(V3_B), r#"geetest_1({"success": 0, "message": "fail"})"#);
    let open = v3_panel(&d, true);
    gt_host(&mut d, 40, MAIN, open);
    assert_eq!(d.captchas()[0].rejections, 1, "the new session's own fail");
}

#[test]
fn a_late_v3_verdict_of_the_picture_before_a_refresh_counts_for_nothing_whatever_its_session() {
    // Codex review C2: refresh.php answers the session's challenge with two other characters — slide.7.9.3's ajax.php
    // asks about its config's challenge whole, and each get.php or refresh.php body replaces it (recon) —: a late
    // verdict on the picture before the refresh, of the same 32 first characters, is not the new picture's.
    let mut d = v3_bind_shown();
    let serial = d.captchas()[0].slide.as_ref().map(|t| t.serial).expect("v3's slide task");
    let refresh = "https://api.geevisit.com/refresh.php?gt=g&challenge=c&callback=geetest_1";
    let next = format!("{V3_A}zw");
    d.response(MAIN, refresh, &gt3_task(40, &next, ""));
    for late in [r#"{"success": 0, "message": "fail"}"#, r#"{"success": 0, "message": "forbidden"}"#,
                 r#"{"success": 1, "message": "success", "validate": "v"}"#] {
        d.response(MAIN, &gt3_ajax(V3_A), &format!("geetest_1({late})"));
    }
    let open = v3_panel(&d, true);
    gt_host(&mut d, 20, MAIN, open);
    let c = &d.captchas()[0];
    assert_eq!((c.state, c.rejections, c.slide.as_ref().map(|t| (t.serial, t.dead))),
               (State::Challenge, 0, Some((serial + 1, false))), "the old picture's verdicts: nothing");
    d.response(MAIN, &gt3_ask(&next), r#"geetest_1({"success": 0, "message": "fail"})"#);
    let open = v3_panel(&d, true);
    gt_host(&mut d, 30, MAIN, open);
    assert_eq!(d.captchas()[0].rejections, 1, "the new picture's own fail");
}

#[test]
fn a_geetest_containers_element_stays_its_own_across_its_hiding_and_a_new_document_makes_another() {
    // Codex review C3: v3's bind panel hidden (not at a pass: gone) and shown again is a new captcha of the same element
    // of the main frame's document — the solver counts the widget's drags by it —; after a navigation the same element
    // id is another document's.
    let mut d = v3_bind_shown();
    let first = d.captchas()[0].clone();
    assert!(first.element.is_some(), "a container in the main frame");
    let hidden = v3_panel(&d, false);
    assert_eq!(names(&gt_host(&mut d, 20, MAIN, hidden)), ["captchaGone"]);
    let shown = v3_panel(&d, true);
    assert_eq!(names(&gt_host(&mut d, 30, MAIN, shown)), ["captchaDetected"]);
    let again = d.captchas()[0].clone();
    assert_eq!((again.id == first.id, again.element), (false, first.element), "a new captcha, the same element");
    page(&mut d, 40);
    let shown = v3_panel(&d, true);
    gt_host(&mut d, 50, MAIN, shown);
    let other = d.captchas()[0].element;
    assert!(other.is_some() && other != first.element, "another document's element: {other:?}");
}

/// The bodies a picture URL got in these tests: synthetic bytes (the detector keeps them as they are).
const STATIC: &str = "https://static.geetest.com/";
const BG: &str = "captcha_v4/a/slide/b/bg/c.png";
const SLICE: &str = "captcha_v4/a/slide/b/slice/c.png";

#[test]
fn a_picture_is_kept_only_for_the_frames_v4_slide_task_whose_load_named_its_path() {
    // Plan E4d2, Review Focus 1: a body is its task's by exact path and serial — kept for the main frame's v4 slide task
    // whose /load named it, never before that /load, for another path or frame, or with two v4 widgets in the document;
    // the next /load's task takes none of the old bodies (bodies() of its serial: none until its own come). The debug
    // line names the picture and whether it was kept, never its path or bytes.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let line: Value = serde_json::from_str(&d.picture(MAIN, &format!("{STATIC}{BG}"), b"early")).unwrap();
    assert_eq!(line, json!({"version": "v4", "picture": "bg", "kept": false}), "before its /load");
    d.response(MAIN, GT_LOAD, &gt_slide(50, GT_LOT));
    let open = gt(&d, GT_V4, 1, true, false, Some("slider"));
    gt_host(&mut d, 10, MAIN, open);
    let serial = d.captchas()[0].slide.as_ref().map(|t| t.serial).unwrap();
    assert_eq!(d.picture("F9", &format!("{STATIC}{BG}"), b"bg"), "", "a frame not known");
    let other = d.picture(MAIN, &format!("{STATIC}captcha_v4/a/slide/b/bg/d.png"), b"bg");
    assert!(other.contains(r#""kept":false"#) && !other.contains("captcha_v4"), "{other}");
    assert_eq!(d.picture(MAIN, "https://static.geetest.com/v4/gt4.js", b"js"), "", "no picture");
    assert!(d.picture(MAIN, &format!("{STATIC}{BG}"), b"bg").contains(r#""kept":true"#));
    assert_eq!(d.bodies(serial), None, "bg alone");
    assert!(d.picture(MAIN, &format!("https://static.geevisit.com/{SLICE}"), b"slice").contains(r#""kept":true"#));
    assert_eq!(d.bodies(serial), Some((&b"bg"[..], &b"slice"[..])));
    d.response(MAIN, GT_LOAD, &gt_slide(60, GT_LOT));
    let next = serial + 1;
    assert_eq!((d.bodies(serial), d.bodies(next)), (None, None), "the next task: none of the old bodies");
    d.picture(MAIN, &format!("{STATIC}{BG}"), b"bg2");
    d.picture(MAIN, &format!("{STATIC}{SLICE}"), b"slice2");
    assert_eq!((d.bodies(next), d.bodies(serial)), (Some((&b"bg2"[..], &b"slice2"[..])), None), "its own, never the old serial's");
    let two = json!({"containers": [gt(&d, GT_V4, 1, true, false, Some("slider")), gt(&d, GT_V4, 2, false, false, None)]});
    host_of(&mut d, 20, MAIN, two);
    d.response(MAIN, GT_LOAD, &gt_slide(70, GT_LOT));
    assert!(d.picture(MAIN, &format!("{STATIC}{BG}"), b"bg3").contains(r#""kept":false"#), "two v4 widgets");
}

#[test]
fn a_body_backed_task_is_aimed_at_whatever_its_chain_and_a_missed_answer_drops_its_bodies() {
    // Plan E4d2: the shown check stands for the ownership chain — a task whose chain a missed answer broke (index 0)
    // is no aim without its bodies, and is one with both. Codex plan review 2: a GeeTest answer missed may be the next
    // /load — the bodies kept before it go with it, never inherited; and never taken again (Codex's re-check, A3: a late
    // copy of them is not kept) — the next task's, of index 0 (the chain broken), is aimed at with both of its own.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_slide(50, GT_LOT));
    let open = gt(&d, GT_V4, 1, true, false, Some("slider"));
    gt_host(&mut d, 10, MAIN, open);
    let c = d.captchas()[0].clone();
    let serial = c.slide.as_ref().map(|t| t.serial);
    d.picture(MAIN, &format!("{STATIC}{BG}"), b"bg");
    d.picture(MAIN, &format!("{STATIC}{SLICE}"), b"slice");
    assert_eq!(d.board_serial(c.id), serial, "its chain whole");
    d.response_missed(MAIN, GT_VERIFY);
    assert_eq!((d.board_serial(c.id), d.bodies(serial.unwrap())), (None, None), "a broken chain: its bodies gone");
    d.picture(MAIN, &format!("{STATIC}{BG}"), b"bg");
    d.picture(MAIN, &format!("{STATIC}{SLICE}"), b"slice");
    assert_eq!((d.board_serial(c.id), d.bodies(serial.unwrap())), (None, None), "its bodies after the miss: never again");
    d.response(MAIN, GT_LOAD, &gt_slide(60, GT_LOT));
    let next = serial.map(|s| s + 1);
    d.picture(MAIN, &format!("{STATIC}{BG}"), b"bg");
    assert_eq!(d.board_serial(c.id), None, "bg alone");
    d.picture(MAIN, &format!("{STATIC}{SLICE}"), b"slice");
    assert_eq!(d.board_serial(c.id), next, "the next task, index 0, with both of its bodies");
}

#[test]
fn a_tasks_bodies_go_at_its_pass_and_its_series_end_and_the_tabs_budget_drops_the_oldest() {
    // Codex plan review 4: bodies go when their task ends — GeeTest's pass (/verify success of its lot), the series'
    // end (the bridge's series_ended) — and all a tab keeps stays within PICTURE_BUDGET, the oldest task's first. Gone
    // for good (Codex's re-check, A3): a late copy after the pass is not kept; the next task's are.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    let keep = |d: &mut Detector, frame: &str| {
        d.picture(frame, &format!("{STATIC}{BG}"), &vec![7u8; 300 << 10]);
        d.picture(frame, &format!("{STATIC}{SLICE}"), &vec![7u8; 100 << 10]);
    };
    d.response(MAIN, GT_LOAD, &gt_slide(50, GT_LOT));
    let open = gt(&d, GT_V4, 1, true, false, Some("slider"));
    gt_host(&mut d, 10, MAIN, open);
    let c = d.captchas()[0].clone();
    let serial = c.slide.as_ref().map(|t| t.serial).unwrap();
    keep(&mut d, MAIN);
    assert!(d.bodies(serial).is_some());
    d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
    assert_eq!((d.bodies(serial), d.picture_bytes()), (None, 0), "its pass");
    keep(&mut d, MAIN);
    assert_eq!((d.bodies(serial), d.picture_bytes()), (None, 0), "a late copy after its pass: never again");
    d.response(MAIN, GT_LOAD, &gt_slide(60, GT_LOT));
    let serial = serial + 1;
    keep(&mut d, MAIN);
    assert!(d.bodies(serial).is_some(), "the next task's own");
    d.series_ended(c.id);
    assert_eq!(d.bodies(serial), None, "the series' end");
    let mut serials = Vec::new();
    for (i, f) in ["F1", "F2", "F3", "F4", "F5", "F6"].iter().enumerate() {
        frame(&mut d, 20 + i as u64, f, "https://site.test/frame", 300.0, 400.0);
        d.response(f, GT_LOAD, &gt_slide(50, GT_LOT));
        keep(&mut d, f);
        serials.push(serial + 1 + i as u32);
    }
    assert!(d.picture_bytes() <= PICTURE_BUDGET, "{}", d.picture_bytes());
    assert_eq!(d.bodies(serials[0]), None, "the oldest first");
    assert!(d.bodies(serials[5]).is_some(), "the newest kept");
}

#[test]
fn a_v3_widgets_new_session_drops_the_whole_task_of_the_one_before() {
    // 4г's final review I1, Codex plan review 1: forbidden kills the task (error_113); the site starts the widget again
    // — gettype.php, or the first get.php (fullpage: neither fullbg nor pic_type) — and the old session's ownership goes
    // whole: its dead task, its so (a refresh.php inherits none), its challenge — a late success, fail or forbidden of
    // it answers nothing —, a pass it stored; the new session's slide get.php is a task of its own.
    let fullpage = "https://apiv6.geetest.com/get.php?gt=g&challenge=c&callback=geetest_1";
    let restarts = [(GT3_GETTYPE, r#"geetest_1({"status": "success", "data": {"type": "fullpage"}})"#),
                    (fullpage, r#"geetest_1({"status": "success", "data": {"theme": "wind", "api_server": "api.geevisit.com"}})"#)];
    for (url, body) in restarts {
        let mut d = v3_bind_shown();
        d.response(MAIN, &gt3_ajax(V3_A), r#"geetest_1({"success": 0, "message": "forbidden"})"#);
        let open = v3_panel(&d, true);
        gt_host(&mut d, 20, MAIN, open.clone());
        assert_eq!(d.captchas()[0].slide.as_ref().map(|t| t.dead), Some(true));
        d.response(MAIN, url, body);
        gt_host(&mut d, 30, MAIN, open.clone());
        assert_eq!((d.captchas()[0].slide.clone(), d.captchas()[0].task_served), (None, false), "{url}: the dead task gone");
        d.response(MAIN, "https://api.geevisit.com/refresh.php?gt=g&challenge=c&callback=geetest_1", &gt3_slide(50, V3_B, ""));
        gt_host(&mut d, 35, MAIN, open.clone());
        assert_eq!(d.captchas()[0].slide, None, "{url}: a refresh inherits no so of the session before");
        for late in [r#"geetest_1({"success": 1, "message": "success", "validate": "f00df00d", "score": "1"})"#,
                     r#"geetest_1({"success": 0, "message": "fail"})"#, r#"geetest_1({"success": 0, "message": "forbidden"})"#] {
            d.response(MAIN, &gt3_ajax(V3_A), late);
        }
        d.response(MAIN, GT3_GET, &gt3_slide(40, V3_B, SO0));
        gt_host(&mut d, 40, MAIN, open);
        let c = &d.captchas()[0];
        assert_eq!((c.state, c.rejections, c.slide.as_ref().map(|t| (t.ypos, t.dead))), (State::Challenge, 0, Some((40, false))),
                   "{url}: the old session's late verdicts answer nothing; the new session's task");
    }
    // A pass stored before the reset does not survive it.
    let mut d = v3_bind_shown();
    d.response(MAIN, &gt3_ajax(V3_A), r#"geetest_1({"success": 1, "message": "success", "validate": "f00df00d", "score": "1"})"#);
    let open = v3_panel(&d, true);
    assert_eq!(field(&gt_host(&mut d, 20, MAIN, open.clone())[0], "state"), "solved");
    d.response(MAIN, GT3_GETTYPE, r#"geetest_1({"status": "success", "data": {"type": "fullpage"}})"#);
    gt_host(&mut d, 30, MAIN, open);
    assert_ne!(d.captchas()[0].state, State::Solved, "the old session's pass gone");
}

#[test]
fn geetests_task_served_is_a_state_change_of_its_own_and_a_round_alone_is_not() {
    // 4г's final review I2, Codex plan review 8 and 10 (spec 5.2): v3's bind panel shows with ajax.php's kind and no task
    // yet (taskServed false); its slide get.php — the task — comes later: one captchaStateChanged of the same state,
    // taskServed true; a probe with nothing new says nothing; a refresh's picture (another round) says nothing either;
    // the widget's new session — taskServed false — is a change again. v4: its /load of a task kind serves the task at
    // once, its refresh says nothing. reCAPTCHA's taskServed: false.
    let changed = |e: &[Event]| -> Vec<(String, Value, Value, Value)> {
        e.iter().map(|x| serde_json::to_value(x).unwrap())
            .map(|v| (v["event"].as_str().unwrap().to_string(), v["previousState"].clone(), v["captcha"]["state"].clone(),
                      v["captcha"]["taskServed"].clone()))
            .collect()
    };
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT3_GETTYPE, r#"geetest_1({"status": "success", "data": {"type": "fullpage"}})"#);
    d.response(MAIN, GT3_AJAX, r#"geetest_1({"status": "success", "data": {"result": "slide"}})"#);
    let open = v3_panel(&d, true);
    let e = gt_host(&mut d, 10, MAIN, open.clone());
    assert_eq!(changed(&e), [("captchaDetected".to_string(), Value::Null, json!("challenge"), json!(false))]);
    d.response(MAIN, GT3_GET, &gt3_slide(64, V3_A, SO0));
    let e = gt_host(&mut d, 20, MAIN, open.clone());
    assert_eq!(changed(&e), [("captchaStateChanged".to_string(), json!("challenge"), json!("challenge"), json!(true))]);
    assert!(gt_host(&mut d, 30, MAIN, open.clone()).is_empty(), "nothing new, nothing said");
    d.response(MAIN, "https://api.geevisit.com/refresh.php?gt=g&challenge=c&callback=geetest_1", &gt3_slide(40, V3_A, ""));
    assert!(gt_host(&mut d, 40, MAIN, open.clone()).is_empty(), "a round alone: nothing");
    assert_eq!(d.captchas()[0].rounds, 2);
    d.response(MAIN, GT3_GETTYPE, r#"geetest_1({"status": "success", "data": {"type": "fullpage"}})"#);
    let e = gt_host(&mut d, 50, MAIN, open);
    assert_eq!(changed(&e), [("captchaStateChanged".to_string(), json!("challenge"), json!("challenge"), json!(false))],
               "a new session: no task served");
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_slide(50, GT_LOT));
    let open = gt(&d, GT_V4, 1, true, false, Some("slider"));
    let e = gt_host(&mut d, 10, MAIN, open.clone());
    assert_eq!(field(&e[0], "taskServed"), json!(true), "v4: the /load serves its task");
    d.response(MAIN, GT_LOAD, &gt_slide(60, GT_LOT));
    assert!(gt_host(&mut d, 20, MAIN, open).is_empty(), "v4's refresh: a round alone");
}

#[test]
fn geetests_task_served_is_its_kinds_and_a_new_kind_has_none_until_its_own_task() {
    // Codex's re-check of the plan, A1: taskServed belongs to the kind it was served for. v3: the click get.php serves
    // the click task; the wrapped ajax.php then naming the slider changes the kind — no task of it served (false) —
    // until its slide get.php (true). v4: a board /load, then a slide /load of the same lot — each kind's own /load
    // serves it, never the kind before's.
    let served = |d: &Detector| d.captchas().first().map(|c| (c.task_type.clone(), c.task_served));
    let fullpage = r#"geetest_1({"status": "success", "data": {"type": "fullpage"}})"#;
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT3_GETTYPE, fullpage);
    d.response(MAIN, GT3_GET, r#"geetest_1({"status": "success", "data": {"pic": "/captcha_v3/a.jpg", "pic_type": "icon"}})"#);
    let open = v3_panel(&d, true);
    gt_host(&mut d, 10, MAIN, open.clone());
    assert_eq!(served(&d), Some(("icon-click".into(), true)), "the click task served");
    d.response(MAIN, GT3_AJAX, r#"geetest_1({"status": "success", "data": {"result": "slide"}})"#);
    let e = gt_host(&mut d, 20, MAIN, open.clone());
    assert_eq!(served(&d), Some(("slider".into(), false)), "the slider's kind: no task of it yet");
    assert_eq!(e.iter().map(|e| (field(e, "taskType"), field(e, "taskServed"))).collect::<Vec<_>>(),
               [(json!("slider"), json!(false))], "one change, the new kind unserved");
    d.response(MAIN, GT3_GET, &gt3_slide(64, V3_A, SO0));
    let e = gt_host(&mut d, 30, MAIN, open);
    assert_eq!(served(&d), Some(("slider".into(), true)), "its slide get.php");
    assert_eq!(names(&e), ["captchaStateChanged"]);
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_load("match", GT_LOT));
    let open = gt(&d, GT_V4, 1, true, false, None);
    gt_host(&mut d, 10, MAIN, open.clone());
    assert_eq!(served(&d), Some(("icon-swap".into(), true)), "the board's /load");
    d.response(MAIN, GT_LOAD, &gt_slide(50, GT_LOT));
    let e = gt_host(&mut d, 20, MAIN, open);
    assert_eq!(e.iter().map(|e| (field(e, "taskType"), field(e, "taskServed"))).collect::<Vec<_>>(),
               [(json!("slider"), json!(true))], "the slide's /load serves its own");
}

/// A late copy of the task's two pictures to `frame`: neither kept, `serial` without bodies.
fn late(d: &mut Detector, frame: &str, serial: u32, why: &str) {
    for p in [BG, SLICE] {
        let line = d.picture(frame, &format!("{STATIC}{p}"), b"late");
        assert!(line.is_empty() || line.contains(r#""kept":false"#), "{why}: {line}");
    }
    assert_eq!(d.bodies(serial), None, "{why}");
}

/// A main-frame v4 slide task, both its bodies kept (`keep`) or none yet: the detector, the captcha's id, its serial.
fn body_task(keep: bool) -> (Detector, u32, u32) {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_slide(50, GT_LOT));
    let open = gt(&d, GT_V4, 1, true, false, Some("slider"));
    gt_host(&mut d, 10, MAIN, open);
    let c = d.captchas()[0].clone();
    let serial = c.slide.as_ref().map(|t| t.serial).unwrap();
    if keep {
        d.picture(MAIN, &format!("{STATIC}{BG}"), b"bg");
        d.picture(MAIN, &format!("{STATIC}{SLICE}"), b"slice");
        assert!(d.bodies(serial).is_some());
    }
    (d, c.id, serial)
}

#[test]
fn a_tasks_bodies_once_gone_are_never_taken_again_only_a_new_tasks() {
    // Codex's re-check of the plan, A3: a task's bodies go for good — at its pass, a refusal's next task, its series'
    // end, its document's, the tab's budget, a GeeTest answer missed: a late copy of its pictures after any of them is
    // kept by no task (its serial takes bodies never again) — one that went before any was copied too —; only a new
    // task, a serial of its own, takes them.
    for keep in [true, false] {
        let (mut d, _, serial) = body_task(keep);
        d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
        late(&mut d, MAIN, serial, &format!("its pass (kept before: {keep})"));
        let (mut d, id, serial) = body_task(keep);
        d.series_ended(id);
        late(&mut d, MAIN, serial, &format!("its series' end (kept before: {keep})"));
    }
    let (mut d, _, serial) = body_task(true);
    d.response(MAIN, GT_VERIFY, &gt_verify("fail", GT_LOT));
    assert!(d.bodies(serial).is_some(), "a refusal alone: the task is still the frame's");
    d.response(MAIN, GT_LOAD, &gt_slide(60, GT_LOT).replace("/c.png", "/d.png"));
    late(&mut d, MAIN, serial, "a refusal's next task");
    late(&mut d, MAIN, serial + 1, "the old pictures are not the next task's");
    d.picture(MAIN, &format!("{STATIC}{}", BG.replace("/c.png", "/d.png")), b"bg2");
    d.picture(MAIN, &format!("{STATIC}{}", SLICE.replace("/c.png", "/d.png")), b"slice2");
    assert_eq!(d.bodies(serial + 1), Some((&b"bg2"[..], &b"slice2"[..])), "the next task's own");
    let (mut d, id, serial) = body_task(true);
    d.response_missed(MAIN, GT_VERIFY);
    late(&mut d, MAIN, serial, "a GeeTest answer missed");
    assert_eq!(d.board_serial(id), None, "its broken chain no aim");
    let (mut d, _, serial) = body_task(true);
    page(&mut d, 20);
    late(&mut d, MAIN, serial, "its document's end");
    // The budget: six frames' tasks of 400 KiB each; the oldest's go, and a late copy of them is kept by no one.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    for (i, f) in ["F1", "F2", "F3", "F4", "F5", "F6"].iter().enumerate() {
        frame(&mut d, 20 + i as u64, f, "https://site.test/frame", 300.0, 400.0);
        d.response(f, GT_LOAD, &gt_slide(50, GT_LOT));
        d.picture(f, &format!("{STATIC}{BG}"), &vec![7u8; 300 << 10]);
        d.picture(f, &format!("{STATIC}{SLICE}"), &vec![7u8; 100 << 10]);
    }
    assert!(d.bodies(6).is_some() && d.bodies(1).is_none(), "the oldest evicted");
    let bytes = d.picture_bytes();
    late(&mut d, "F1", 1, "the budget's eviction");
    assert!(d.bodies(6).is_some() && d.picture_bytes() == bytes, "nothing else evicted for it");
}

#[test]
fn a_v3_slide_task_the_module_does_not_play_is_no_task_served() {
    // The final review (Codex P2, opus m1; spec 5.2: «задание, которое модуль может сыграть»): v3's slide get.php of so 1,
    // or of xpos 4, serves a slider the module does not play (M4: no Slide) — taskServed false; so 0 and xpos 0 — true.
    for (body, served) in [(gt3_slide(64, V3_A, r#", "so": 1"#), false), (gt3_slide(64, V3_A, SO0).replace(r#""xpos": 0"#, r#""xpos": 4"#), false),
                           (gt3_slide(64, V3_A, SO0), true)] {
        let mut d = Detector::builtin();
        page(&mut d, 0);
        d.response(MAIN, GT3_AJAX, r#"geetest_1({"status": "success", "data": {"result": "slide"}})"#);
        d.response(MAIN, GT3_GET, &body);
        let open = v3_panel(&d, true);
        gt_host(&mut d, 10, MAIN, open);
        let c = &d.captchas()[0];
        assert_eq!((c.task_type.as_str(), c.slide.is_some(), c.task_served), ("slider", served, served), "{body}");
    }
}

// Plan 4д-3б: the icon task's bodies — its picture (a JPEG) and its prompt's three glyphs (PNGs), kept by their paths'
// hashes for the frame's icon board while it lasts, handed to the look in the prompt's order (synthetic paths).
const ICON: &str = "captcha_v4/e4e3b/icon/stand-in/2026-10-25T00/1.jpg";
const GLYPHS: [&str; 3] = ["static_resources/icon/20261025/stand-in/1-0.png", "static_resources/icon/20261025/stand-in/1-1.png",
                           "static_resources/icon/20261025/stand-in/1-2.png"];
/// A v4 icon /load: its picture `imgs`, its prompt's glyphs `ques`.
fn gt_icon(imgs: &str, ques: [&str; 3]) -> String {
    format!(r#"geetest_1({{"status": "success", "data": {{"lot_number": "{GT_LOT}", "captcha_type": "icon", "imgs": "{imgs}", "ques": ["{}", "{}", "{}"], "payload": "p"}}}})"#,
            ques[0], ques[1], ques[2])
}
/// A main-frame v4 icon task (ICON, GLYPHS) shown: the detector, the captcha's id, its serial.
fn icon_task() -> (Detector, u32, u32) {
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_icon(ICON, GLYPHS));
    let open = gt(&d, GT_V4, 1, true, false, Some("icon-click"));
    gt_host(&mut d, 10, MAIN, open);
    let c = d.captchas()[0].clone();
    (d, c.id, c.board.as_ref().map(|b| b.serial).expect("the icon board"))
}
/// The body of picture `path` copied to `frame`: the debug line.
fn copy(d: &mut Detector, frame: &str, path: &str, body: &[u8]) -> String {
    d.picture(frame, &format!("{STATIC}{path}"), body)
}
/// Task `serial`'s four bodies copied to `frame`, the glyphs first (the network's order is any).
fn copy_all(d: &mut Detector, frame: &str, sizes: [usize; 4]) {
    for (path, n) in [(GLYPHS[2], sizes[3]), (ICON, sizes[0]), (GLYPHS[0], sizes[1]), (GLYPHS[1], sizes[2])] {
        copy(d, frame, path, &vec![7u8; n]);
    }
}
/// The look's request for task `serial`, as the play asks it (word's tiles).
fn icon_request(serial: u32) -> String {
    json!({"icon": {}, "serial": serial, "tiles": [[0.0, 43.0, 300.0, 200.0], [225.0, 0.0, 80.0, 32.0]]}).to_string()
}
/// icon_look of task `serial`: some (its request with parts, its bytes), or none — the request as asked, no bytes.
fn looked(d: &Detector, serial: u32) -> Option<(Value, Vec<u8>)> {
    let (request, bytes) = d.icon_look(&icon_request(serial));
    if bytes.is_empty() {
        assert_eq!(request, icon_request(serial), "no bodies: the request as asked");
        return None;
    }
    Some((serde_json::from_str(&request).expect("the request"), bytes))
}

#[test]
fn the_icon_tasks_four_bodies_are_kept_by_their_hashes_and_icon_look_gives_them_in_order() {
    // The bodies come in any order; each is its place's — the picture's (0) by `imgs`, each glyph's (1-3) by its
    // `ques`; icon_look gives them in the prompt's order, `parts` their sizes, the request's other keys as asked. The
    // debug line names the picture and whether it was kept, never its path nor its bytes.
    let (mut d, _, serial) = icon_task();
    for (path, body, kind) in [(GLYPHS[2], &b"g2.."[..], "glyph"), (ICON, b"picture", "icon"), (GLYPHS[0], b"g0", "glyph")] {
        let line: Value = serde_json::from_str(&copy(&mut d, MAIN, path, body)).unwrap();
        assert_eq!(line, json!({"version": "v4", "picture": kind, "kept": true}), "{path}");
        assert_eq!(looked(&d, serial), None, "not all four yet");
    }
    copy(&mut d, MAIN, GLYPHS[1], b"g1.");
    let (request, bytes) = looked(&d, serial).expect("all four");
    assert_eq!(request, json!({"icon": {}, "serial": serial, "tiles": [[0.0, 43.0, 300.0, 200.0], [225.0, 0.0, 80.0, 32.0]],
                               "parts": [7, 2, 3, 4]}));
    assert_eq!(bytes, b"pictureg0g1.g2..");
    assert_eq!(d.picture_bytes(), 16);
    // A glyph twice in the prompt: its one body is both places'.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_icon(ICON, [GLYPHS[1], GLYPHS[0], GLYPHS[1]]));
    copy(&mut d, MAIN, ICON, b"picture");
    copy(&mut d, MAIN, GLYPHS[0], b"g0");
    assert!(copy(&mut d, MAIN, GLYPHS[1], b"g1.").contains(r#""kept":true"#));
    let (request, bytes) = looked(&d, 1).expect("all four places");
    assert_eq!((request["parts"].clone(), bytes), (json!([7, 3, 2, 3]), b"pictureg1.g0g1.".to_vec()));
}

#[test]
fn a_icon_look_without_all_four_bodies_asks_with_none_and_refreshes() {
    // Review Focus 1: a glyph never copied (Blink's memory cache, a body past the glue's cap, a race with /load) — the
    // look gets no bytes and the request as asked (the glue answers {"error": "bodies"}: not sure, GeeTest's refresh).
    for missing in 0..4 {
        let (mut d, _, serial) = icon_task();
        for (i, path) in [ICON, GLYPHS[0], GLYPHS[1], GLYPHS[2]].into_iter().enumerate().filter(|(i, _)| *i != missing) {
            copy(&mut d, MAIN, path, &[i as u8 + 1]);
        }
        assert_eq!(looked(&d, serial), None, "place {missing} missing");
    }
    let (mut d, _, serial) = icon_task();
    copy_all(&mut d, MAIN, [5, 1, 1, 1]);
    assert!(looked(&d, serial).is_some());
    assert_eq!(looked(&d, serial + 1), None, "another serial");
    for request in ["not json", r#"{"icon": {}}"#, r#"{"icon": {}, "serial": "1"}"#, "[1]"] {
        assert_eq!(d.icon_look(request), (request.to_string(), Vec::new()), "{request}");
    }
}

#[test]
fn a_body_for_another_serial_or_another_tasks_path_is_never_kept() {
    // A body is its place's by exact hash: none before the /load, of another path, of another frame or kind of task,
    // or with two v4 widgets; the picture's path is never a glyph's place, nor a glyph's the picture's. The next task,
    // even one of the same paths, takes none of the old bodies.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    assert!(copy(&mut d, MAIN, ICON, b"early").contains(r#""kept":false"#), "before its /load");
    d.response(MAIN, GT_LOAD, &gt_slide(50, GT_LOT));
    assert!(copy(&mut d, MAIN, ICON, b"picture").contains(r#""kept":false"#), "a slide task's frame");
    let (mut d, _, serial) = icon_task();
    let other = copy(&mut d, MAIN, &ICON.replace("/1.jpg", "/2.jpg"), b"picture");
    assert!(other.contains(r#""kept":false"#) && !other.contains("captcha_v4"), "{other}");
    assert!(copy(&mut d, MAIN, &GLYPHS[0].replace("1-0", "1-3"), b"g").contains(r#""kept":false"#), "a glyph not the prompt's");
    assert!(copy(&mut d, MAIN, BG, b"bg").contains(r#""kept":false"#), "a slide picture");
    frame(&mut d, 20, "F1", "https://site.test/frame", 300.0, 400.0);
    assert!(copy(&mut d, "F1", ICON, b"picture").contains(r#""kept":false"#), "another frame's");
    assert_eq!(d.picture_bytes(), 0);
    copy_all(&mut d, MAIN, [5, 1, 1, 1]);
    d.response(MAIN, GT_LOAD, &gt_icon(ICON, GLYPHS));
    assert_eq!((looked(&d, serial), looked(&d, serial + 1), d.picture_bytes()), (None, None, 0), "the next task: none of the old");
    copy_all(&mut d, MAIN, [6, 1, 1, 1]);
    assert_eq!((looked(&d, serial), looked(&d, serial + 1).map(|l| l.1.len())), (None, Some(9)), "its own, never the old serial's");
    // A crafted /load naming a glyph's path as its picture and the picture's as a glyph: neither in the other's place.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    d.response(MAIN, GT_LOAD, &gt_icon(GLYPHS[0], [ICON, GLYPHS[1], GLYPHS[2]]));
    assert!(copy(&mut d, MAIN, GLYPHS[0], b"g0").contains(r#""kept":false"#), "a glyph is never the picture");
    assert!(copy(&mut d, MAIN, ICON, b"picture").contains(r#""kept":false"#), "the picture is never a glyph");
    let two = json!({"containers": [gt(&d, GT_V4, 1, true, false, Some("icon-click")), gt(&d, GT_V4, 2, false, false, None)]});
    host_of(&mut d, 20, MAIN, two);
    d.response(MAIN, GT_LOAD, &gt_icon(ICON, GLYPHS));
    assert!(copy(&mut d, MAIN, ICON, b"picture").contains(r#""kept":false"#), "two v4 widgets");
}

#[test]
fn a_late_icon_body_after_the_series_ended_is_never_kept() {
    // Review Focus 2, Codex design review 6: the series ends — or GeeTest passes the task, or an answer is missed —
    // before any body came: the task's serial is spent all the same, a late body is kept never, the look gets none.
    for why in ["its series' end", "its pass", "an answer missed"] {
        let (mut d, id, serial) = icon_task();
        match why {
            "its series' end" => d.series_ended(id),
            "its pass" => {
                d.response(MAIN, GT_VERIFY, &gt_verify("success", GT_LOT));
            }
            _ => {
                d.response_missed(MAIN, GT_VERIFY);
            }
        }
        for path in [ICON, GLYPHS[0], GLYPHS[1], GLYPHS[2]] {
            assert!(copy(&mut d, MAIN, path, b"late").contains(r#""kept":false"#), "{why}: {path}");
        }
        assert_eq!((looked(&d, serial), d.picture_bytes()), (None, 0), "{why}");
    }
    let (mut d, id, serial) = icon_task();
    copy_all(&mut d, MAIN, [5, 1, 1, 1]);
    d.series_ended(id);
    copy_all(&mut d, MAIN, [5, 1, 1, 1]);
    assert_eq!((looked(&d, serial), d.picture_bytes()), (None, 0), "kept, then the series' end: never again");
}

#[test]
fn the_next_icon_load_drops_the_last_tasks_bodies() {
    // A refresh's or a refusal's next task (its own paths), or a /load of another kind: the old task's bodies go; a
    // refusal alone keeps them (the task is still the frame's); a /load unreadable — the page may draw another task
    // (Codex plan review E4e2 1) — leaves the look none of them.
    let (mut d, _, serial) = icon_task();
    copy_all(&mut d, MAIN, [5, 1, 1, 1]);
    d.response(MAIN, GT_VERIFY, &gt_verify("fail", GT_LOT));
    assert!(looked(&d, serial).is_some(), "a refusal alone");
    let (mut d2, _, serial2) = icon_task();
    copy_all(&mut d2, MAIN, [5, 1, 1, 1]);
    d2.response(MAIN, GT_LOAD, "<html>502</html>");
    assert_eq!(looked(&d2, serial2), None, "a /load unreadable: the task is no longer the frame's");
    let next = [GLYPHS[0], GLYPHS[1], GLYPHS[2]].map(|g| g.replace("stand-in/", "stand-in/2-"));
    d.response(MAIN, GT_LOAD, &gt_icon(&ICON.replace("/1.jpg", "/2.jpg"), [&next[0], &next[1], &next[2]]));
    assert_eq!((looked(&d, serial), d.picture_bytes()), (None, 0), "the next task's /load");
    assert!(copy(&mut d, MAIN, ICON, b"late").contains(r#""kept":false"#), "the old picture: no place in the next task");
    copy(&mut d, MAIN, &ICON.replace("/1.jpg", "/2.jpg"), b"picture");
    for g in &next {
        copy(&mut d, MAIN, g, b"g");
    }
    assert_eq!(looked(&d, serial + 1).map(|l| l.1), Some(b"pictureggg".to_vec()), "the next task's own");
    d.response(MAIN, GT_LOAD, &gt_slide(50, GT_LOT));
    assert_eq!((looked(&d, serial + 1), d.picture_bytes()), (None, 0), "a slide task's /load");
}

#[test]
fn icon_bodies_count_against_the_tabs_picture_budget() {
    // As the slide's (Codex plan review 4; Codex plan 2): six frames' icon tasks of 420 KiB each — past PICTURE_BUDGET
    // the oldest task's go first, a late copy of them is kept by no one, the newest stay.
    let mut d = Detector::builtin();
    page(&mut d, 0);
    for (i, f) in ["F1", "F2", "F3", "F4", "F5", "F6"].iter().enumerate() {
        frame(&mut d, 20 + i as u64, f, "https://site.test/frame", 300.0, 400.0);
        d.response(f, GT_LOAD, &gt_icon(ICON, GLYPHS));
        copy_all(&mut d, f, [300 << 10, 40 << 10, 40 << 10, 40 << 10]);
    }
    assert!(d.picture_bytes() <= PICTURE_BUDGET, "{}", d.picture_bytes());
    assert_eq!((looked(&d, 1), looked(&d, 2)), (None, None), "the oldest first");
    assert!((3..=6).all(|s| looked(&d, s).is_some()), "the newest kept");
    let bytes = d.picture_bytes();
    copy(&mut d, "F1", ICON, b"late");
    assert_eq!((looked(&d, 1), d.picture_bytes()), (None, bytes), "the budget's eviction: never again");
}
