use ombra_captcha::signatures::{builtin, HeaderRule, Pack, Role, TextRule, UrlRule};

const ANCHOR: &str = "https://www.google.com/recaptcha/api2/anchor?ar=1&k=6LeIxAcTAAAAAJcZVRqyHh4&co=aHR0cA..&hl=en&v=pCoGBhjs&size=normal&cb=xyz";
const BFRAME: &str = "https://www.google.com/recaptcha/api2/bframe?hl=en&v=pCoGBhjs&k=6LeIxAcTAAAAAJcZVRqyHh4";
const HC_BOX: &str = "https://newassets.hcaptcha.com/captcha/v1/0c2a3b4/static/hcaptcha.html#frame=checkbox&id=0abc&host=localhost&sitekey=10000000-ffff-ffff-ffff-000000000001";
const HC_TASK: &str = "https://newassets.hcaptcha.com/captcha/v1/0c2a3b4/static/hcaptcha.html#frame=challenge&id=0abc&host=localhost";
const TURNSTILE: &str = "https://challenges.cloudflare.com/cdn-cgi/challenge-platform/h/b/turnstile/if/ov2/av0/rcv/a1b2/0x4AAAAAAA/light/fbE/new/normal/auto/";

fn role(url: &str) -> Option<(String, Role)> {
    let pack = builtin();
    pack.frame(url).map(|(v, f)| (pack.vendors[v].id.clone(), pack.vendors[v].frames[f].role))
}

#[test]
fn the_built_in_pack_parses_and_names_every_vendor_of_the_spec() {
    let pack = builtin();
    assert!(!pack.version.is_empty());
    for id in ["recaptcha", "turnstile", "hcaptcha", "smartcaptcha", "geetest", "arkose", "datadome", "awswaf", "human",
               "tencent", "yidun", "dingxiang", "friendlycaptcha", "altcha", "mtcaptcha", "vaptcha", "cap", "alibaba"] {
        assert!(pack.vendors.iter().any(|v| v.id == id), "{id} is missing");
    }
}

#[test]
fn vendor_frames_are_matched_with_their_role() {
    assert_eq!(role(ANCHOR), Some(("recaptcha".into(), Role::Widget)));
    assert_eq!(role(BFRAME), Some(("recaptcha".into(), Role::Challenge)));
    assert_eq!(role(&ANCHOR.replace("www.google.com", "www.recaptcha.net")), Some(("recaptcha".into(), Role::Widget)));
    assert_eq!(role(&ANCHOR.replace("/api2/", "/enterprise/")), Some(("recaptcha".into(), Role::Widget)));
    assert_eq!(role(HC_BOX), Some(("hcaptcha".into(), Role::Widget)));
    assert_eq!(role(HC_TASK), Some(("hcaptcha".into(), Role::Challenge)));
    assert_eq!(role(TURNSTILE), Some(("turnstile".into(), Role::Widget)));
    assert_eq!(role("https://smartcaptcha.cloud.yandex.ru/checkbox?sitekey=abc"), Some(("smartcaptcha".into(), Role::Widget)));
    assert_eq!(role("https://smartcaptcha.cloud.yandex.ru/advanced?sitekey=abc"), Some(("smartcaptcha".into(), Role::Challenge)));
    assert_eq!(role("https://smartcaptcha.yandexcloud.net/invisible?sitekey=abc"), Some(("smartcaptcha".into(), Role::Widget)),
               "any other SmartCaptcha frame is its widget (an invisible one included)");
    assert_eq!(role("https://client-api.arkoselabs.com/fc/gc/?token=1"), Some(("arkose".into(), Role::Widget)));
    assert_eq!(role("https://geo.captcha-delivery.com/captcha/?initialCid=1"), Some(("datadome".into(), Role::Widget)));
    assert_eq!(role("https://turing.captcha.qcloud.com/cap_union_prehandle?aid=1"), Some(("tencent".into(), Role::Widget)));
}

#[test]
fn ordinary_and_lookalike_frames_are_no_vendor() {
    for url in ["https://www.google.com/maps/embed?pb=1", "https://www.youtube.com/embed/abc",
                "https://fonts.gstatic.com/s/roboto/v30/a.woff2", "https://cdnjs.cloudflare.com/ajax/libs/x.js",
                "https://www.google.com/recaptcha/admin", "https://td.doubleclick.net/td/ga/rul?tid=1",
                "https://challenges.cloudflare.com/", "https://hcaptcha.com/privacy", "about:blank",
                "https://evil.test/?u=https://www.google.com/recaptcha/api2/anchor?k=1",
                "https://notgoogle.com/recaptcha/api2/anchor?k=1", "http://www.google.com/recaptcha/api2/anchor?k=1"] {
        assert_eq!(role(url), None, "{url}");
    }
}

#[test]
fn url_and_text_rules_read_hosts_and_substrings() {
    let rule: UrlRule = serde_json::from_str(r#"{"hosts": ["google.com"], "all": ["/recaptcha/"], "any": ["/anchor?", "/bframe?"], "none": ["size=invisible"]}"#).unwrap();
    assert!(rule.matches("https://www.google.com/recaptcha/api2/anchor?k=1"));
    assert!(rule.matches("https://google.com:443/recaptcha/api2/bframe?k=1"));
    assert!(!rule.matches("https://www.google.com/recaptcha/api2/anchor?k=1&size=invisible"));
    assert!(!rule.matches("https://www.google.com/recaptcha/api2/reload?k=1"));
    let text: TextRule = serde_json::from_str(r#"["Try again later", "доступ ограничен"]"#).unwrap();
    assert!(text.matches("Please TRY AGAIN LATER."));
    assert!(text.matches("Доступ ограничен"));
    assert!(!text.matches("all good"));
    assert!(!TextRule::default().matches("anything"));
}

#[test]
fn the_response_headers_the_rules_read_are_named() {
    let names = builtin().header_names();
    assert!(names.contains(&"cf-mitigated".to_string()));
    assert!(names.contains(&"cf-ray".to_string()));
    assert!(names.iter().all(|n| n == &n.to_ascii_lowercase()));
}

#[test]
fn a_bad_pack_is_an_error_that_names_the_place() {
    let unknown = r#"{"version": "x", "vendors": [{"id": "a", "colour": 1}]}"#;
    assert!(Pack::from_json(unknown).expect_err("an unknown field").contains("colour"));
    let host = r#"{"version": "x", "vendors": [{"id": "a", "frames": [{"url": {"hosts": ["https://x.test"]}, "role": "widget"}]}]}"#;
    assert!(Pack::from_json(host).expect_err("a URL as a host").starts_with("a.frames[0].url.hosts"));
    let every = r#"{"version": "x", "vendors": [{"id": "a", "frames": [{"url": {}, "role": "widget"}]}]}"#;
    assert!(Pack::from_json(every).expect_err("a rule for every URL").contains("every URL"));
    let script = r#"{"version": "x", "vendors": [{"id": "a", "frames": [{"url": {"hosts": ["x.test"]}, "role": "widget",
        "variants": [{"url": {"all": ["y"]}, "variant": "v", "script": "nope"}]}]}]}"#;
    assert!(Pack::from_json(script).expect_err("a missing script rule").contains("nope"));
    let twice = r#"{"version": "x", "vendors": [{"id": "a"}, {"id": "a"}]}"#;
    assert!(Pack::from_json(twice).expect_err("a vendor twice").contains("twice"));
}

#[test]
fn widget_and_challenge_frames_pair_by_their_rule() {
    let pack = builtin();
    let key = |url: &str, name: Option<&str>| {
        let (v, f) = pack.frame(url).expect("a vendor frame");
        pack.vendors[v].frames[f].pair.as_ref().expect("a pair rule").key(url, name)
    };
    assert_eq!(key(HC_BOX, None), Some("0abc".into()));
    assert_eq!(key(HC_TASK, None), Some("0abc".into()));
    assert_eq!(key(ANCHOR, Some("a-8nwmyn2xtqk9")), Some("8nwmyn2xtqk9".into()));
    assert_eq!(key(BFRAME, Some("c-8nwmyn2xtqk9")), Some("8nwmyn2xtqk9".into()));
    assert_eq!(key(ANCHOR, None), None, "a reCAPTCHA frame's key is its element's name");
}

#[test]
fn empty_substrings_and_bad_variant_urls_are_rejected() {
    let empty = r#"{"version": "x", "vendors": [{"id": "a", "frames": [{"url": {"all": [""]}, "role": "widget"}]}]}"#;
    assert!(Pack::from_json(empty).expect_err("an empty substring").contains("empty substring"));
    let variant = r#"{"version": "x", "vendors": [{"id": "a", "frames": [{"url": {"hosts": ["x.test"]}, "role": "widget",
        "variants": [{"url": {"hosts": ["https://x.test"]}, "variant": "v"}]}]}]}"#;
    assert!(Pack::from_json(variant).expect_err("a URL as a variant host").starts_with("a.frames[0].variants[0].url.hosts"));
}

#[test]
fn header_rules_match_presence_equality_and_containment() {
    let rule = |json: &str| serde_json::from_str::<HeaderRule>(json).unwrap();
    assert!(rule(r#"{"name": "cf-ray"}"#).matches(""), "present, even empty");
    assert!(rule(r#"{"name": "cf-mitigated", "equals": "challenge"}"#).matches(" Challenge "));
    assert!(!rule(r#"{"name": "cf-mitigated", "equals": "challenge"}"#).matches(""));
    assert!(rule(r#"{"name": "server", "contains": "akamaighost"}"#).matches("AkamaiGHost/1.0"));
    assert!(!rule(r#"{"name": "server", "contains": "akamaighost"}"#).matches("nginx"));
}

#[test]
fn turnstile_is_ready_by_its_height() {
    let pack = builtin();
    let (v, f) = pack.frame(TURNSTILE).expect("turnstile");
    let rule = &pack.vendors[v].frames[f];
    assert_eq!(rule.widget.as_ref().and_then(|w| w.min_height), Some(30.0));
    let script = ombra_captcha::probe::widget_script(rule).expect("a widget probe");
    assert!(script.contains("\"minHeight\":30"), "{script}");
    let (r, a) = pack.frame(ANCHOR).expect("recaptcha");
    let anchor = ombra_captcha::probe::widget_script(&pack.vendors[r].frames[a]).expect("a widget probe");
    assert!(anchor.contains("\"minHeight\":null"), "reCAPTCHA keeps the hit test");
}

#[test]
fn geetest_finds_each_widget_once_with_its_markup() {
    // Plans E4a-2, E4a-5, E4b (recon qa/out/g-recon-4b): v4's button root (float, popup) — never bind's root, never the
    // empty root gcaptcha4.js keeps while its CSS loads —, v4's bind root under body (a captcha while its box or result
    // shows), v3's radar holder — never a holder inside a v4 root or popup, v3's windows (float's template, popup's own
    // root) or its bind panel —, v3's bind panel under body. The box shown is the challenge, not a root's class (a
    // refresh drops geetest_boxShow with the box still open); a button rule's button names its ready state.
    let pack = builtin();
    assert_eq!(pack.version, "2026.10.20-2", "new rule fields: a new pack (plan E4b)");
    let g = pack.vendors.iter().find(|v| v.id == "geetest").expect("geetest");
    let v3 = ".geetest_holder:not(.geetest_captcha .geetest_holder):not(.geetest_popup_wrap .geetest_holder)\
              :not(.geetest_fullpage_click .geetest_holder):not(.geetest_panel .geetest_holder):not(.geetest_popup)";
    let rules: Vec<_> = g.containers.iter().map(|c| (c.selector.as_str(), c.unless.as_deref(), c.variant.as_str(),
                                                      c.task.as_str(), c.shown.as_deref(), c.button.as_deref())).collect();
    assert_eq!(rules, [
        (".geetest_captcha:not(.geetest_bind):has(.geetest_holder)", None, "v4", "unknown", None,
         Some(".geetest_captcha.geetest_nextReady .geetest_holder .geetest_btn_click")),
        (".geetest_captcha.geetest_bind", None, "v4", "unknown", Some(".geetest_box, .geetest_bind_box"), None),
        (v3, None, "v3", "checkbox", None,
         Some(".geetest_holder:is(.geetest_ready, .geetest_start_detect, .geetest_detect, .geetest_wait_compute) .geetest_radar_btn")),
        ("body > .geetest_panel", None, "v3", "unknown", Some(".geetest_panel_box"), None),
    ]);
    let marks: Vec<_> = g.containers.iter().map(|c| (c.challenge.as_deref(), c.solved.as_deref())).collect();
    assert_eq!(marks, [
        (Some(".geetest_box"), Some(".geetest_captcha.geetest_lock_success")),
        (Some(".geetest_box"), Some(".geetest_captcha.geetest_lock_success, .geetest_captcha.geetest_success")),
        (Some(".geetest_fullpage_click.geetest_float .geetest_fullpage_click_box, .geetest_holder.geetest_popup .geetest_popup_box"),
         Some(".geetest_holder.geetest_radar_success")),
        (Some(".geetest_panel_box"), None),
    ]);
    let kinds = |i: usize| g.containers[i].tasks.iter().map(|t| t.task.as_str()).collect::<Vec<_>>();
    let v4 = ["slider", "icon-grid-3x3", "icon-swap", "icon-gobang", "icon-click", "text-click", "text-order"];
    assert_eq!((kinds(0), kinds(1), kinds(2), kinds(3)), (v4.to_vec(), v4.to_vec(), vec!["slider"], vec!["slider"]));
    assert_eq!((g.containers[2].tasks[0].selector.as_str(), g.containers[3].tasks[0].selector.as_str()),
               (".geetest_fullpage_click .geetest_slider_button, .geetest_holder.geetest_popup .geetest_slider_button",
                ".geetest_panel_box.geetest_panelshowslide"));
    // v3's field is its rule's, the pass of the v3 widget whose form it is (final review): no vendor-wide field.
    let field = Some(".geetest_form input[name=\"geetest_validate\"]");
    let fields: Vec<_> = g.containers.iter().map(|c| c.token.as_deref()).collect();
    assert_eq!(fields, [None, None, field, field]);
    assert!(g.tokens.is_empty());
    let script = ombra_captcha::probe::host_script(&pack, false);
    for s in ["original_icon_pic", ".geetest_holder.geetest_radar_success", ":has(.geetest_holder)", "body > .geetest_panel",
              "\".geetest_box, .geetest_bind_box\"", "geetest_start_detect", "const styled = e =>",
              r#"".geetest_form input[name=\"geetest_validate\"]""#] {
        assert!(script.contains(s), "the host probe carries the markup rules: {s}");
    }
    // Review (Codex): a marker outside its widget, and a field's holder, over the whole version — v4's button and bind
    // roots are one version, v3's radar and panel too —, never over one rule's elements.
    for s in ["one = (gee ? mine.length : count) === 1", "inner(f)", "filter(n => inner(n) === e)", "\"v4\"", "\"v3\""] {
        assert!(script.contains(s), "the host probe reads markers and fields by version: {s}");
    }
}

#[test]
#[ignore = "a tool: OMBRA_HOST_JS=<file> [OMBRA_PACK=<pack.json>] cargo test --release --test signatures -- --ignored --exact the_host_probe_to_a_file"]
fn the_host_probe_to_a_file() {
    // The host probe as the browser runs it — the built-in pack's, or OMBRA_PACK's —, for a check in a browser before a
    // rebuild (plan E4b; qa/tests/captcha/test_host_probe_slices.py).
    let path = std::env::var("OMBRA_HOST_JS").expect("OMBRA_HOST_JS: the file to write the host probe to");
    let pack = match std::env::var("OMBRA_PACK") {
        Ok(p) => std::sync::Arc::new(Pack::from_json(&std::fs::read_to_string(p).expect("OMBRA_PACK read")).expect("a pack")),
        Err(_) => builtin(),
    };
    std::fs::write(path, ombra_captcha::probe::host_script(&pack, false)).expect("written");
}

#[test]
fn a_container_rule_reads_its_markup_fields() {
    let pack = Pack::from_json(r#"{"version": "x", "vendors": [{"id": "a", "containers": [{"selector": ".a", "unless": ".b",
        "challenge": ".c", "solved": ".d", "tasks": [{"selector": ".e", "task": "slider"}], "token": ".f", "shown": ".g",
        "button": ".h"}]}]}"#).expect("a pack");
    let c = &pack.vendors[0].containers[0];
    assert_eq!((c.unless.as_deref(), c.challenge.as_deref(), c.solved.as_deref(), c.tasks[0].task.as_str(), c.token.as_deref()),
               (Some(".b"), Some(".c"), Some(".d"), "slider", Some(".f")));
    assert_eq!((c.shown.as_deref(), c.button.as_deref()), (Some(".g"), Some(".h")));
    let bare = Pack::from_json(r#"{"version": "x", "vendors": [{"id": "a", "containers": [{"selector": ".a"}]}]}"#).unwrap();
    let c = &bare.vendors[0].containers[0];
    assert!(c.unless.is_none() && c.challenge.is_none() && c.solved.is_none() && c.tasks.is_empty() && c.token.is_none());
    assert!(c.shown.is_none() && c.button.is_none());
    let unknown = r#"{"version": "x", "vendors": [{"id": "a", "containers": [{"selector": ".a", "colour": 1}]}]}"#;
    assert!(Pack::from_json(unknown).expect_err("an unknown field").contains("colour"));
}
