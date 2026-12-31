use ombra_captcha::geetest::{endpoint, picture, read, unwrap_jsonp, v3_click_kind, v4_kind, Board, Endpoint, Picture, Seen, Slide, Version};
use ombra_captcha::policy::TASK_TYPES;

// Recorded on 2026-10-20 (qa/out/g-recon): the URLs as the page asked for them, the bodies as GeeTest served them,
// long strings cut.
const LOAD: &str = "https://gcaptcha4.geetest.com/load?callback=geetest_1792443493797&captcha_id=fcd636b4514bf7ac4143922550b3008b&challenge=63992bf844&client_type=web&risk_type=slide&lang=en";
const REFRESH: &str = "https://gcaptcha4.geetest.com/load?callback=geetest_1792443501386&captcha_id=fcd636b4514bf7ac4143922550b3008b&client_type=web&lot_number=7750e2ac6569476f919a7b6f01b6b4bb&risk_type=slide&pt=1&lang=eng&payload=AgFD8g&process_token=e63910f5&payload_protocol=1";
const VERIFY: &str = "https://gcaptcha4.geetest.com/verify?callback=geetest_1792443487611&captcha_id=fcd636b4514bf7ac4143922550b3008b&client_type=web&lot_number=159f2e5053f1429f930603f93a05fb20&risk_type=ai&payload=AgFD8g&process_token=e63910f5&payload_protocol=1&pt=1&w=9a2cfd44";
const GETTYPE: &str = "https://api.geetest.com/gettype.php?gt=81388ea1fc187e0c335c0a8907ff2625&callback=geetest_1792444141811";
const GET: &str = "https://api.geetest.com/get.php?gt=81388ea1fc187e0c335c0a8907ff2625&challenge=98691c2253d82f4f3ccf91babae15ea3&lang=en&pt=0&client_type=web&w=7f1e&callback=geetest_1792444142552";
const AJAX: &str = "https://api.geevisit.com/ajax.php?gt=81388ea1fc187e0c335c0a8907ff2625&challenge=98691c2253d82f4f3ccf91babae15ea3&lang=en&pt=0&client_type=web&w=3c0b&callback=geetest_1792444149803";
const NEXT: &str = "https://api.geevisit.com/get.php?is_next=true&type=slide3&gt=81388ea1fc187e0c335c0a8907ff2625&challenge=98691c2253d82f4f3ccf91babae15ea3&lang=en&https=true&protocol=https%3A%2F%2F&offline=false&product=embed&api_server=api.geevisit.com&isPC=true&autoReset=true&width=100%25&callback=geetest_1792444150552";
const REFRESH_V3: &str = "https://api.geevisit.com/refresh.php?gt=81388ea1fc187e0c335c0a8907ff2625&challenge=98691c2253d82f4f3ccf91babae15ea3j6&lang=en&type=multilink&callback=geetest_1792444156073";

/// A v4 /load of kind `kind` with its own fields `extra`.
fn load(kind: &str, extra: &str) -> String {
    format!(
        r#"geetest_1792443493797({{"status": "success", "data": {{"lot_number": "7750e2ac6569476f919a7b6f01b6b4bb", "captcha_type": "{kind}", {extra}"js": "/js/gcaptcha4.js", "css": "/css/gcaptcha4.css", "static_path": "/v4/static/v1.9.7-0ad79a", "captcha_mode": "risk_manage", "guard": false, "language": "en", "pow_detail": {{"version": "1", "bits": 0, "hashfunc": "md5"}}, "payload": "AgFD8gWUUuHFx", "process_token": "e63910f583b5e5f2", "payload_protocol": 1}}}})"#
    )
}

const LOT: &str = "7750e2ac6569476f919a7b6f01b6b4bb";
const VERIFY_LOT: &str = "159f2e5053f1429f930603f93a05fb20";

fn seen(kind: Option<&str>, raw: Option<&str>, round: bool, passed: Option<bool>, reset: bool) -> Seen {
    Seen { kind: kind.map(str::to_string), raw: raw.map(str::to_string), round, passed, reset, ..Seen::default() }
}
fn lot(s: Seen, lot: &str) -> Seen {
    Seen { lot: Some(lot.to_string()), ..s }
}

#[test]
fn endpoints_are_exact_https_hosts_and_paths_on_the_default_port() {
    use Endpoint::*;
    use Version::*;
    for (url, want) in [
        (LOAD, (V4, Load)),
        (REFRESH, (V4, Load)),
        (VERIFY, (V4, Verify)),
        ("https://gcaptcha4.geevisit.com/load?callback=geetest_1", (V4, Load)),
        ("https://gcaptcha4.gsensebot.com/verify", (V4, Verify)),
        (GETTYPE, (V3, GetType)),
        (GET, (V3, Get)),
        ("https://apiv6.geetest.com/gettype.php?gt=1", (V3, GetType)),
        ("https://api-na.geetest.com/get.php?gt=1", (V3, Get)),
        (AJAX, (V3, Ajax)),
        (NEXT, (V3, Get)),
        (REFRESH_V3, (V3, Refresh)),
        ("https://api.geevisit.com/ajax.php#x", (V3, Ajax)),
    ] {
        assert_eq!(endpoint(url), Some(want), "{url}");
    }
    for url in [
        "http://gcaptcha4.geetest.com/load?callback=geetest_1",
        "https://gcaptcha4.geetest.com:8443/load",
        "https://gcaptcha4.geetest.com:443/load",
        "https://user@gcaptcha4.geetest.com/load",
        "https://gcaptcha4.geetest.com.evil.test/load",
        "https://xgcaptcha4.geetest.com/load",
        "https://cdn.gcaptcha4.geetest.com/load",
        "https://evil.test/load?u=https://gcaptcha4.geetest.com/load",
        "https://static.geetest.com/v4/gt4.js",
        "https://static.geetest.com/static/tools/gt.js",
        "https://gcaptcha4.geetest.com/load/",
        "https://gcaptcha4.geetest.com/v4/load",
        "https://gcaptcha4.geetest.com/get.php",
        "https://api.geetest.com/load",
        "https://gcaptcha4.geetest.com/validate?captcha_id=fcd636b4514bf7ac4143922550b3008b",
        "https://api.geetest.com/validate.php",
        "https://api.geetest.com/register.php?gt=1",
        "https://gcaptcha4.geetest.com",
        "https://gcaptcha4.geetest.com?/load",
        "",
    ] {
        assert_eq!(endpoint(url), None, "{url}");
    }
}

#[test]
fn jsonp_is_unwrapped_and_anything_else_is_not() {
    assert_eq!(unwrap_jsonp(r#"geetest_1792443493797({"status": "success"})"#), Some(r#"{"status": "success"}"#));
    assert_eq!(unwrap_jsonp(r#"geetest_1({"a": 1});"#), Some(r#"{"a": 1}"#));
    assert_eq!(unwrap_jsonp(" \n geetest_1( {\"a\": 1} ) ;\n"), Some(r#"{"a": 1}"#));
    assert_eq!(unwrap_jsonp("$cb_2({})"), Some("{}"));
    assert_eq!(unwrap_jsonp(" {\"a\": 1}\n"), Some(r#"{"a": 1}"#), "bare JSON");
    for bad in ["", "  ", "geetest_1", "geetest_1(", "geetest_1({}", "geetest_1({})x", "({})", "geetest-1({})",
                "a b({})", "<html>(x)</html>", "[1, 2]", "null"] {
        assert_eq!(unwrap_jsonp(bad), None, "{bad:?}");
    }
}

#[test]
fn a_v4_load_names_its_kind_and_starts_a_round_on_a_new_lot() {
    let five = r#""/nerualpic/v4_test/v4_winlinze_test/img_winlinze_0.png", "/nerualpic/v4_test/v4_winlinze_test/img_winlinze_1.png", "/nerualpic/v4_test/v4_winlinze_test/img_winlinze_2.png", "/nerualpic/v4_test/v4_winlinze_test/img_winlinze_3.png", "/nerualpic/v4_test/v4_winlinze_test/img_winlinze_4.png""#;
    for (raw, extra, kind) in [
        ("ai", String::new(), "checkbox"),
        ("slide", r#""slice": "captcha_v4/e70fbf1d77/slide/e7874d46ba/2022-04-21T09/slice/ed8daea4.png", "bg": "captcha_v4/e70fbf1d77/slide/e7874d46ba/2022-04-21T09/bg/ed8daea4.png", "ypos": 119, "arrow": "arrow_1", "#.to_string(), "slider"),
        ("icon", r#""imgs": "captcha_v4/1b05ff6a0b/icon/7953a08f.jpg", "ques": ["nerualpic/original_icon_pic/a1.png", "nerualpic/original_icon_pic/b2.png", "nerualpic/original_icon_pic/c3.png"], "#.to_string(), "icon-click"),
        ("word", r#""imgs": "captcha_v4/policy/fd5e/word/e816.jpg", "ques": ["nerualpic/original_word_pic/a1.png", "nerualpic/original_word_pic/b2.png", "nerualpic/original_word_pic/c3.png"], "#.to_string(), "text-click"),
        ("phrase", r#""imgs": "captcha_v4/policy/68ab/phrase/fd66.jpg", "#.to_string(), "text-order"),
        ("nine", r#""imgs": "captcha_v4/policy/3d4e/nine/bb96.jpg", "ques": ["static_resources/nine/20260828/icon_prompt/5f.png"], "nine_nums": 3, "#.to_string(), "icon-grid-3x3"),
        ("match", r#""imgs": ["/nerualpic/v4_test/v4_match_test/3d/3Dicon5.png", "/nerualpic/v4_test/v4_match_test/3d/3Dicon2.png", "/nerualpic/v4_test/v4_match_test/3d/3Dicon1.png", "/nerualpic/v4_test/v4_match_test/3d/3Dicon3.png"], "ques": [[1, 3, 2], [2, 3, 0], [0, 2, 3]], "#.to_string(), "icon-swap"),
        ("winlinze", format!(r#""imgs": [{five}], "ques": [[4, 3, 1, 3, 4], [1, 0, 2, 0, 0], [3, 1, 1, 0, 4], [1, 2, 2, 3, 4], [0, 1, 0, 2, 4]], "#), "icon-gobang"),
        ("space", String::new(), "spatial"),
        ("voice", String::new(), "audio"),
        ("svg_seed", r#""question_path": "M10 10L20 20Z", "answer_path": "M1 1Z", "#.to_string(), "unknown"),
        ("pencil", String::new(), "unknown"),
    ] {
        let (v, e, s) = read(LOAD, &load(raw, &extra)).unwrap_or_else(|| panic!("{raw}"));
        assert_eq!((v, e), (Version::V4, Endpoint::Load));
        // Plan E4c-2: match's and winlinze's /load carries the board — word's, nine's and icon's their pictures (plans
        // E4e1, E4e2, 4д-3б) —, slide's its piece row (plan E4d-2; tested apart below and in tests/word.rs,
        // tests/nine.rs).
        let boards = matches!(raw, "match" | "winlinze" | "word" | "nine" | "icon");
        let board = Seen { board: s.board.clone().filter(|_| boards), slide: s.slide.clone().filter(|_| raw == "slide"),
                           ..seen(Some(kind), Some(raw), raw != "ai", None, true) };
        assert_eq!(s, lot(board, LOT), "{raw}");
        assert_eq!(s.board.is_some(), boards, "{raw}");
        assert_eq!(s.slide.is_some(), raw == "slide", "{raw}");
    }
    let (_, _, s) = read(REFRESH, &load("slide", "")).expect("a refresh");
    assert_eq!(s, lot(seen(Some("slider"), Some("slide"), true, None, true), LOT), "a refresh: the same lot, new pictures — a round");
    let error = r#"geetest_1({"status": "error", "code": "-50101", "msg": "param decrypt error"})"#;
    assert_eq!(read(LOAD, error), None, "no data served: nothing told");
}

#[test]
fn a_v4_verify_tells_a_pass_or_a_failure() {
    let pass = r#"geetest_1792443487611({"status": "success", "data": {"lot_number": "159f2e5053f1429f930603f93a05fb20", "result": "success", "seccode": {"captcha_id": "fcd636b4514bf7ac4143922550b3008b", "lot_number": "159f2e5053f1429f930603f93a05fb20", "pass_token": "d44a6bb3f4400c8c", "gen_time": "1792443486", "captcha_output": "Ab3Xz"}, "score": "1", "payload": "AgFD8g", "process_token": "11dc9d48", "payload_protocol": 1}})"#;
    assert_eq!(read(VERIFY, pass), Some((Version::V4, Endpoint::Verify, lot(seen(None, Some("success"), false, Some(true), false), VERIFY_LOT))));
    // The failure's shape was not recorded: gcaptcha4.js reads data.result (and a fail count) of it.
    let fail = r#"geetest_1792443487612({"status": "success", "data": {"lot_number": "159f2e5053f1429f930603f93a05fb20", "result": "fail", "fail_count": 1}})"#;
    assert_eq!(read(VERIFY, fail).map(|r| r.2), Some(lot(seen(None, Some("fail"), false, Some(false), false), VERIFY_LOT)));
    for other in ["forbidden", "continue", "reset", "error"] {
        let body = format!(r#"geetest_1({{"status": "success", "data": {{"result": "{other}"}}}})"#);
        assert_eq!(read(VERIFY, &body).map(|r| r.2), Some(seen(None, Some(other), false, None, false)), "{other}");
    }
}

#[test]
fn v3_names_its_kind_at_gettype_ajax_and_the_task_get() {
    let fullpage = r#"geetest_1792444141811({"status": "success", "data": {"type": "fullpage", "static_servers": ["static.geetest.com/", "static.geevisit.com/"], "click": "/static/js/click.3.1.2.js", "fullpage": "/static/js/fullpage.9.2.0-guwyxh.js", "slide": "/static/js/slide.7.9.3.js", "geetest": "/static/js/geetest.6.0.9.js", "aspect_radio": {"slide": 103, "click": 128, "voice": 128, "beeline": 50}}})"#;
    assert_eq!(read(GETTYPE, fullpage), Some((Version::V3, Endpoint::GetType, seen(None, Some("fullpage"), false, None, false))),
               "fullpage: the button first, the rule's kind stays");
    let slide = r#"geetest_1({"status": "success", "data": {"type": "slide", "static_servers": ["static.geetest.com/"]}})"#;
    assert_eq!(read(GETTYPE, slide).map(|r| r.2), Some(seen(Some("slider"), Some("slide"), false, None, false)));
    let first = r#"geetest_1792444142552({"status": "success", "data": {"theme": "wind", "theme_version": "1.5.8", "static_servers": ["static.geetest.com", "static.geevisit.com"], "api_server": "api.geevisit.com", "logo": true, "c": [12, 58, 98, 36, 43, 95, 62, 15, 12], "s": "49703a76", "i18n_labels": {"ready": "Click to verify"}}})"#;
    assert_eq!(read(GET, first), Some((Version::V3, Endpoint::Get, Seen::default())), "the button's get: no task");
    let ajax = |result: &str| format!(r#"geetest_1792444149803({{"status": "success", "data": {{"result": "{result}"}}}})"#);
    assert_eq!(read(AJAX, &ajax("slide")).map(|r| r.2), Some(seen(Some("slider"), Some("slide"), false, None, false)));
    assert_eq!(read(AJAX, &ajax("click")).map(|r| r.2), Some(seen(None, Some("click"), false, None, false)),
               "click: the kind waits for the get that follows");
    let next = r#"geetest_1792444150552({"gt": "81388ea1fc187e0c335c0a8907ff2625", "challenge": "98691c2253d82f4f3ccf91babae15ea3j6", "id": "a98691c2253d82f4f3ccf91babae15ea3", "bg": "pictures/gt/9c8ef4d1a/bg/ab2e466b6.jpg", "fullbg": "pictures/gt/9c8ef4d1a/9c8ef4d1a.jpg", "ypos": 78, "xpos": 0, "height": 160, "slice": "pictures/gt/9c8ef4d1a/slice/ab2e466b6.png", "type": "multilink", "product": "embed", "version": "6.0.9"})"#;
    let piece = |ypos| Some(Slide { version: Version::V3, ypos, serial: 0, index: 0, dead: false, bg: None, slice: None });
    // Codex plan review 3: the task's challenge, its body's — get.php's the page's with two more characters.
    let (v, e, s) = read(NEXT, next).expect("the slide's get");
    assert_eq!((v, e, s.challenge.as_deref().map(str::len)), (Version::V3, Endpoint::Get, Some(34)));
    assert_eq!(Seen { challenge: None, ..s }, Seen { slide: piece(78), ..seen(Some("slider"), None, true, None, false) });
    let refresh = r#"geetest_1792444156073({"challenge": "98691c2253d82f4f3ccf91babae15ea3gh", "id": "", "type": "multilink", "fullbg": "pictures/gt/9f6d13c10/9f6d13c10.jpg", "bg": "pictures/gt/9f6d13c10/bg/320ca33bd.jpg", "height": 160, "ypos": 66, "xpos": 0, "slice": "pictures/gt/9f6d13c10/slice/320ca33bd.png"})"#;
    let (v, e, s) = read(REFRESH_V3, refresh).expect("a refresh");
    assert_eq!((v, e, s.challenge.as_deref().map(|c| c.len())), (Version::V3, Endpoint::Refresh, Some(34)), "two others");
    assert_eq!(Seen { challenge: None, ..s }, Seen { slide: piece(66), ..seen(Some("slider"), None, true, None, false) });
    // The click task's get (click.3.1.2.js reads pic, pic_type, sign, num, spec of it); not recorded live.
    for (pic, kind) in [("icon", "icon-click"), ("word", "text-click"), ("phrase", "text-order"), ("nine", "icon-grid-3x3"),
                        ("space", "spatial"), ("beeline", "unknown")] {
        let body = format!(r#"geetest_1({{"pic": "/captcha_v3/batch/v3/2026-10-19T12/{pic}/1a2b.jpg", "pic_type": "{pic}", "sign": "s", "num": 0, "spec": "344*344"}})"#);
        assert_eq!(read(NEXT, &body).map(|r| r.2), Some(seen(Some(kind), Some(pic), true, None, false)), "{pic}");
    }
}

#[test]
fn an_unreadable_body_or_another_url_tells_nothing() {
    for body in ["", "geetest_1(", r#"geetest_1({"status": "success", "data": {)"#, r#"geetest_1("success")"#,
                 "geetest_1([1, 2])", "<html><body>502 Bad Gateway</body></html>"] {
        assert_eq!(read(LOAD, body), None, "{body:?}");
    }
    assert_eq!(read("https://static.geetest.com/v4/gt4.js", &load("slide", "")), None);
    assert_eq!(read("https://www.google.com/recaptcha/api2/reload?k=1", r#"{"data": {"captcha_type": "slide"}}"#), None);
}

#[test]
fn every_kind_named_is_a_policy_task_type() {
    for name in ["ai", "slide", "icon", "word", "phrase", "nine", "match", "winlinze", "space", "voice", "svg_seed",
                 "pencil", "beeline", "new"] {
        assert!(TASK_TYPES.contains(&v4_kind(name)), "v4 {name}");
        assert!(TASK_TYPES.contains(&v3_click_kind(name)), "v3 {name}");
    }
}

#[test]
fn only_the_endpoints_own_envelope_is_read() {
    // v4 and v3's gettype/ajax answer in {"status", "data"}: a top-level look-alike is no answer.
    let top = r#"geetest_1({"captcha_type": "slide", "lot_number": "7750e2ac", "result": "success", "type": "slide"})"#;
    let null = r#"geetest_1({"status": "success", "data": null, "captcha_type": "slide", "result": "success"})"#;
    for (url, e) in [(LOAD, Endpoint::Load), (VERIFY, Endpoint::Verify), (GETTYPE, Endpoint::GetType), (AJAX, Endpoint::Ajax)] {
        assert_eq!(read(url, top), None, "{e:?}");
        assert_eq!(read(url, null), None, "{e:?}");
    }
    // v3's get.php and refresh.php: flat (wrapped too, see v3_get_and_refresh_are_read_flat_or_wrapped).
    let flat = r#"geetest_1({"fullbg": "pictures/gt/a.jpg", "type": "multilink"})"#;
    assert_eq!(read(NEXT, flat).map(|r| r.2.kind), Some(Some("slider".to_string())));
}

#[test]
fn v3_get_and_refresh_are_read_flat_or_wrapped() {
    // The click task's get was never captured live: a `data` wrapper is as plausible as the slide's flat body.
    let want = Some(seen(Some("icon-click"), Some("icon"), true, None, false));
    let fields = r#""pic": "/captcha_v3/a/icon/1a2b.jpg", "pic_type": "icon", "sign": "s""#;
    for url in [NEXT, REFRESH_V3] {
        assert_eq!(read(url, &format!(r#"geetest_1({{{fields}}})"#)).map(|r| r.2), want, "flat {url}");
        assert_eq!(read(url, &format!(r#"geetest_1({{"status": "success", "data": {{{fields}}}}})"#)).map(|r| r.2), want, "wrapped {url}");
    }
    let slide = r#"geetest_1({"fullbg": "pictures/gt/a.jpg", "type": "multilink"})"#;
    assert_eq!(read(NEXT, slide).map(|r| r.2.kind), Some(Some("slider".to_string())));
    assert_eq!(read(NEXT, r#"geetest_1({"status": "success", "data": {"theme": "wind"}})"#).map(|r| r.2), Some(Seen::default()));
}

#[test]
fn a_board_tasks_load_carries_its_board_as_served_and_nothing_else_is_one() {
    // Plan E4c-2; the recon's first boards (qa/out/g-recon/v4en-iconcrush-1, v4en-gobang-1).
    let five = [[4, 3, 1, 3, 4], [1, 0, 2, 0, 0], [3, 1, 1, 0, 4], [1, 2, 2, 3, 4], [0, 1, 0, 2, 4]];
    for (raw, ques, kind, cells) in [
        ("match", "[[1, 3, 2], [2, 3, 0], [0, 2, 3]]", "icon-swap", vec![vec![1, 3, 2], vec![2, 3, 0], vec![0, 2, 3]]),
        ("winlinze", "[[4, 3, 1, 3, 4], [1, 0, 2, 0, 0], [3, 1, 1, 0, 4], [1, 2, 2, 3, 4], [0, 1, 0, 2, 4]]", "icon-gobang",
         five.iter().map(|r| r.to_vec()).collect()),
    ] {
        let (_, _, s) = read(LOAD, &load(raw, &format!(r#""imgs": [], "ques": {ques}, "#))).expect(raw);
        assert_eq!(s.board, Some(Board { kind, cells, serial: 0, pictures: Vec::new() }), "{raw}: the detector numbers it");
    }
    // Only as recorded: match exactly 3x3, winlinze 5x5, each cell an integer 0..=9; the size is the kind's own.
    for (raw, ques) in [
        ("match", "[[1, 3, 2], [2, 3, 0]]"),
        ("match", "[[1, 3, 2], [2, 3], [0, 2, 3]]"),
        ("match", "[[1, 3, 2], [2, 3, 0], [0, 2, 3], [1, 1, 1]]"),
        ("match", "[[1, 3, 2], [2, -1, 0], [0, 2, 3]]"),
        ("match", "[[1, 3, 2], [2, 1.5, 0], [0, 2, 3]]"),
        ("match", "[[1, 3, 2], [2, 10, 0], [0, 2, 3]]"),
        ("match", r#"[[1, 3, 2], [2, "3", 0], [0, 2, 3]]"#),
        ("match", "[[1, 3, 2], null, [0, 2, 3]]"),
        ("match", r#""1,3,2""#),
        ("match", "null"),
        ("winlinze", "[[1, 3, 2], [2, 3, 0], [0, 2, 3]]"),
        ("slide", "[[1, 3, 2], [2, 3, 0], [0, 2, 3]]"),
    ] {
        let (_, _, s) = read(LOAD, &load(raw, &format!(r#""ques": {ques}, "#))).expect(raw);
        assert_eq!(s.board, None, "{raw} {ques}");
    }
    let (_, _, s) = read(LOAD, &load("match", "")).expect("no ques");
    assert_eq!((s.board, s.kind.as_deref()), (None, Some("icon-swap")), "no ques: the kind, no board");
}

#[test]
fn a_slide_tasks_answer_carries_its_piece_row_as_served_and_nothing_else_is_one() {
    // Plan E4d-2; recon 2026-10-21 (qa/out/g-recon/e4d-*): v4's /load names ypos 11…119 (its 80 px piece in the 300x200
    // picture), the stand's v3 get.php ypos 16…84 with xpos 0 (the piece 50-64 px in 260x160); v3's so is the
    // widget's (tested apart below).
    let v4 = |ypos: &str| read(LOAD, &load("slide", &format!(r#""bg": "captcha_v4/a/slide/b/bg/c.png", "ypos": {ypos}, "#))).unwrap().2.slide;
    assert_eq!(v4("119"), Some(Slide { version: Version::V4, ypos: 119, serial: 0, index: 0, dead: false,
                                       bg: Some("captcha_v4/a/slide/b/bg/c.png".into()), slice: None }), "the detector numbers it");
    assert_eq!(v4("0").map(|t| t.ypos), Some(0));
    for bad in ["121", "-1", "11.5", r#""11""#, "null"] {
        assert_eq!(v4(bad), None, "v4 ypos {bad}");
    }
    assert_eq!(read(LOAD, &load("slide", "")).unwrap().2.slide, None, "no ypos: no task, the kind stays");
    assert_eq!(read(LOAD, &load("match", r#""ypos": 50, "ques": [[1, 3, 2], [2, 3, 0], [0, 2, 3]], "#)).unwrap().2.slide, None,
               "another kind's ypos is no slide");
    let v3 = |fields: &str| read(NEXT, &format!(r#"geetest_1({{"fullbg": "pictures/gt/a/a.jpg", "bg": "pictures/gt/a/bg/b.jpg", {fields}}})"#)).unwrap().2.slide;
    assert_eq!(v3(r#""ypos": 84, "xpos": 0, "so": 0"#),
               Some(Slide { version: Version::V3, ypos: 84, serial: 0, index: 0, dead: false, bg: None, slice: None }));
    assert_eq!(v3(r#""ypos": 110, "xpos": 0"#).map(|t| t.ypos), Some(110));
    for bad in [r#""ypos": 111, "xpos": 0"#, r#""ypos": 84, "xpos": 4"#, r#""ypos": 84"#, r#""xpos": 0"#] {
        assert_eq!(v3(bad), None, "v3 {bad}: handed off, never a guess");
    }
    let pic = read(NEXT, r#"geetest_1({"pic": "/captcha_v3/a/icon/1a2b.jpg", "pic_type": "icon", "ypos": 50, "xpos": 0})"#);
    assert_eq!(pic.unwrap().2.slide, None, "v3's click task is no slide");
}

#[test]
fn v3s_slide_verdict_is_flat_a_pass_a_refusal_or_no_verdict() {
    // Plan E4d-3; recon 2026-10-21 (e4d-v3-*): the slide's ajax.php answers with no {"status", "data"} wrapper —
    // {"success": 1, "message": "success", "validate": …}, {"success": 0, "message": "fail"} (the same picture, a retry
    // allowed), {"success": 0, "message": "forbidden"} (slide.7.9.3.js: also abuse; error_113, the widget dead).
    let verdict = |body: &str| read(AJAX, body).map(|r| (r.1, r.2.raw, r.2.passed, r.2.kind));
    let pass = r#"geetest_1({"success": 1, "message": "success", "validate": "f00df00d", "score": "1"})"#;
    assert_eq!(verdict(pass), Some((Endpoint::Ajax, Some("success".into()), Some(true), None)));
    assert_eq!(verdict(r#"geetest_1({"success": 0, "message": "fail"})"#), Some((Endpoint::Ajax, Some("fail".into()), Some(false), None)));
    for dead in ["forbidden", "abuse"] {
        let body = format!(r#"geetest_1({{"success": 0, "message": "{dead}"}})"#);
        assert_eq!(verdict(&body), Some((Endpoint::Ajax, Some(dead.into()), None, None)), "{dead}: no verdict on the task");
    }
    assert_eq!(verdict(r#"geetest_1({"success": "1", "message": "success"})"#), None, "a string is no verdict");
    let kind = r#"geetest_1({"status": "success", "data": {"result": "slide"}})"#;
    assert_eq!(verdict(kind), Some((Endpoint::Ajax, Some("slide".into()), None, Some("slider".into()))), "the kind's ajax as before");
}

#[test]
fn v3s_slide_answers_carry_the_widgets_so_and_their_challenge_and_a_verdict_its_own() {
    // Codex plan review 2-3: get.php names the widget's so — refresh.php names none, the detector keeps the widget's —;
    // a slide answer's challenge is its body's, else its request's; a flat ajax.php verdict's its request's (synthetic
    // values).
    let get = |fields: &str| read(NEXT, &format!(r#"geetest_1({{"fullbg": "pictures/gt/a/a.jpg", "ypos": 84, "xpos": 0, {fields}}})"#)).unwrap().2;
    assert_eq!(get(r#""so": 0"#).so, Some(0));
    assert_eq!(get(r#""so": 3"#).so, Some(3));
    assert_eq!((get(r#""so": 3"#).slide.is_some(), get(r#""so": "0""#).so, get(r#""bg": "b""#).so), (true, None, None),
               "the task stands, the widget's so is the detector's; a string or none names none");
    assert_eq!(get(r#""challenge": "c1""#).challenge.as_deref(), Some("c1"), "the body's");
    assert_eq!(get(r#""so": 0"#).challenge.as_deref().map(str::len), Some(32), "no body's: the request's");
    let refresh = "https://api.geevisit.com/refresh.php?gt=g&challenge=c2&callback=geetest_1";
    let r = read(refresh, r#"geetest_1({"fullbg": "pictures/gt/a/a.jpg", "ypos": 84, "xpos": 0, "so": 0})"#).unwrap().2;
    assert_eq!((r.so, r.challenge.as_deref()), (None, Some("c2")), "refresh.php: no so, the request's challenge");
    let ajax = "https://api.geevisit.com/ajax.php?gt=g&challenge=c3&w=w&callback=geetest_1";
    let v = read(ajax, r#"geetest_1({"success": 0, "message": "fail"})"#).unwrap().2;
    assert_eq!((v.passed, v.challenge.as_deref()), (Some(false), Some("c3")));
    let kind = read(ajax, r#"geetest_1({"status": "success", "data": {"result": "slide"}})"#).unwrap().2;
    assert_eq!(kind.challenge, None, "the kind's ajax ties nothing");
}

#[test]
fn a_v4_slide_tasks_pictures_are_its_loads_paths_and_only_static_slide_pngs_are_pictures() {
    // Plan E4d2 (recon 2026-10-22): /load names its bg and slice by path; the browser copies a GET at a static host whose
    // path is a slide picture's — no other host, port, query, kind or extension; v3's pictures (webp) are no bodies.
    let path = "captcha_v4/e4d2/slide/p/2026-10-22T00/bg/p1.png";
    assert_eq!(picture(&format!("https://static.geetest.com/{path}")), Some((Picture::Bg, path)));
    assert_eq!(picture("https://static.geevisit.com/captcha_v4/a/slide/b/slice/c.png"),
               Some((Picture::Slice, "captcha_v4/a/slide/b/slice/c.png")));
    for no in ["http://static.geetest.com/captcha_v4/a/slide/b/bg/c.png", "https://static.geetest.com:8443/captcha_v4/a/slide/b/bg/c.png",
               "https://evil.test/captcha_v4/a/slide/b/bg/c.png", "https://static.geetest.com/captcha_v4/a/slide/b/bg/c.png?x=1",
               "https://static.geetest.com/captcha_v4/a/icon/b/bg/c.png", "https://static.geetest.com/captcha_v4/a/slide/b/bg/c.jpg",
               "https://static.geetest.com/captcha_v4/a/slide/b/arrow/c.png", "https://static.geetest.com/pictures/gt/a/slice/b.png",
               "https://static.geetest.com/captcha_v4/a/slide/../bg/c.png", "https://static.geetest.com/v4/static/css/sprite.png"] {
        assert_eq!(picture(no), None, "{no}");
    }
    let task = |extra: &str| read(LOAD, &load("slide", &format!(r#"{extra} "ypos": 50, "#))).unwrap().2.slide.unwrap();
    let t = task(r#""bg": "captcha_v4/a/slide/b/bg/c.png", "slice": "captcha_v4/a/slide/b/slice/c.png","#);
    assert_eq!((t.bg.as_deref(), t.slice.as_deref()), (Some("captcha_v4/a/slide/b/bg/c.png"), Some("captcha_v4/a/slide/b/slice/c.png")));
    let swapped = task(r#""bg": "captcha_v4/a/slide/b/slice/c.png", "slice": "captcha_v4/a/slide/b/bg/c.png","#);
    assert_eq!((swapped.bg, swapped.slice), (None, None), "a path not its picture's: none");
    assert_eq!(task("").bg, None, "none named");
}

// Plan 4д-3б: the icon task — word's shape, its picture a JPEG, its prompt's three glyphs PNGs (synthetic paths).
const ICON: &str = "captcha_v4/e4e3b/icon/stand-in/2026-10-25T00/1.jpg";
const GLYPHS: [&str; 3] = ["static_resources/icon/20261025/stand-in/1-0.png", "static_resources/icon/20261025/stand-in/1-1.png",
                           "static_resources/icon/20261025/stand-in/1-2.png"];

#[test]
fn an_icon_load_is_a_board_with_its_picture_and_three_glyph_hashes_and_anything_else_is_none() {
    // As word's (grid::fnv of the paths: the word probe's hashes — python, 2026-10-26): `imgs` its picture's path, its
    // `ques` exactly three glyphs' — anything else no task to play, the kind stays.
    let icon = |extra: &str| read(LOAD, &load("icon", extra)).expect("a /load").2;
    let s = icon(&format!(r#""imgs": "{ICON}", "ques": ["{}", "{}", "{}"], "#, GLYPHS[0], GLYPHS[1], GLYPHS[2]));
    let pictures = ["70f77ebb:50", "1d825853:47", "398ee6e0:47", "7174d519:47"].map(String::from).to_vec();
    assert_eq!((s.kind.as_deref(), s.board), (Some("icon-click"), Some(Board { kind: "icon-click", cells: Vec::new(), serial: 0, pictures })));
    for extra in [format!(r#""imgs": "{ICON}", "ques": ["{}", "{}"], "#, GLYPHS[0], GLYPHS[1]),
                  format!(r#""imgs": "{ICON}", "ques": ["{}", "{}", "{}", "{}"], "#, GLYPHS[0], GLYPHS[1], GLYPHS[2], GLYPHS[0]),
                  format!(r#""imgs": "{ICON}", "ques": ["{}", 7, "{}"], "#, GLYPHS[0], GLYPHS[2]),
                  format!(r#""imgs": "{ICON}", "ques": "{}", "#, GLYPHS[0]),
                  format!(r#""imgs": ["{ICON}"], "ques": ["{}", "{}", "{}"], "#, GLYPHS[0], GLYPHS[1], GLYPHS[2]),
                  format!(r#""ques": ["{}", "{}", "{}"], "#, GLYPHS[0], GLYPHS[1], GLYPHS[2])] {
        let s = icon(&extra);
        assert_eq!((s.kind.as_deref(), s.board), (Some("icon-click"), None), "{extra}");
    }
}

#[test]
fn the_icon_picture_and_glyph_paths_are_pictures_and_others_are_not() {
    // Plan 4д-3б: the picture a JPEG under captcha_v4/…/icon/…, a glyph a PNG under static_resources/icon/…, at a
    // static host, no query nor fragment nor `..`; the slide's shapes as before.
    assert_eq!(picture(&format!("https://static.geetest.com/{ICON}")), Some((Picture::Icon, ICON)));
    assert_eq!(picture(&format!("https://static.geevisit.com/{}", GLYPHS[1])), Some((Picture::Glyph, GLYPHS[1])));
    assert_eq!(serde_json::to_value([Picture::Icon, Picture::Glyph]).unwrap(), serde_json::json!(["icon", "glyph"]));
    for no in [format!("https://static.geetest.com/{ICON}?x=1"), format!("https://static.geetest.com/{}#a", GLYPHS[0]),
               "https://static.geetest.com/captcha_v4/e4e3b/icon/../1.jpg".into(),
               "https://static.geetest.com/static_resources/icon/20261025/../1-0.png".into(),
               format!("https://evil.test/{ICON}"), format!("https://evil.test/{}", GLYPHS[0]), format!("http://static.geetest.com/{ICON}"),
               "https://static.geetest.com/captcha_v4/e4e3b/icon/stand-in/1.png".into(),
               "https://static.geetest.com/static_resources/icon/20261025/stand-in/1.jpg".into(),
               "https://static.geetest.com/static_resources/icon/1-0.png".into(),
               "https://static.geetest.com/captcha_v4/e4e3b/icon/1.jpg".into(),
               "https://static.geetest.com/captcha_v4/e4e1/word/stand-in/1.jpg".into(),
               "https://static.geetest.com/static_resources/e4e2/nine/stand-in/1.png".into(),
               "https://static.geetest.com/nerualpic/original_icon_pic/a1.png".into()] {
        assert_eq!(picture(&no), None, "{no}");
    }
    assert_eq!(picture("https://static.geetest.com/captcha_v4/a/slide/b/bg/c.png"), Some((Picture::Bg, "captcha_v4/a/slide/b/bg/c.png")));
    assert_eq!(picture("https://static.geetest.com/captcha_v4/a/slide/b/slice/c.png"),
               Some((Picture::Slice, "captcha_v4/a/slide/b/slice/c.png")));
}
