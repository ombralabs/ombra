//! The typing planner: event sequences, line breaks and picked characters, K-03 on plans, and the
//! final value of 1000 random texts through a model of the field.

mod common;

use common::{ks_lognormal_p, ks_p_value, lognormal_vs_uniform, skewness};
use ombra_humanize::keyboard::layout::{physical, EN_US, RU};
use ombra_humanize::keyboard::timing::{pair_class, PairClass};
use ombra_humanize::keyboard::{plan_typing, Action, Field, Previous, Role, TimedAction, TypingContext, TypingPlan};
use ombra_humanize::rng::Rng;
use ombra_humanize::persona::{LogNormal, PasteTraits};
use ombra_humanize::{Os, Persona, Preset};
use std::collections::HashMap;

const FIELDS: [Field; 9] = [
    Field::Text, Field::Search, Field::Telephone, Field::Password, Field::Email, Field::Number, Field::Url, Field::TextArea, Field::ContentEditable,
];

fn ctx(field: Field, language: &str) -> TypingContext<'_> {
    TypingContext { field, language, layout: None, just_focused: false, previous: None, submit: false, max_ms: None, paste: false }
}

fn plan(text: &str, field: Field, language: &str, seed: u64) -> TypingPlan {
    plan_typing(&Persona::from_seed(seed, Os::Macos), Preset::Default, &ctx(field, language), text, seed)
}

/// What the field holds after the stock `insertText` of `text`: in a one-line field trailing line
/// breaks dropped and inner ones turned into spaces (Blink's text_field_input_type.cc), in a
/// multi-line one each "\r\n" or '\r' a '\n'; cut at `max_len` characters.
fn expected(text: &str, field: Field, max_len: Option<usize>) -> String {
    let kept = if field.multiline() {
        text.replace("\r\n", "\n").replace('\r', "\n")
    } else {
        text.trim_end_matches(['\r', '\n']).replace("\r\n", " ").replace(['\r', '\n'], " ")
    };
    kept.chars().take(max_len.unwrap_or(usize::MAX)).collect()
}

/// The field the executor types into: a value whose last `selected` characters are selected (the
/// next keystroke replaces them) and room for at most `max_len` characters.
struct FieldModel {
    value: Vec<char>,
    selected: usize,
    max_len: Option<usize>,
}

/// What the executor types into. `insert` tells whether the page kept the character: the
/// executor sees the field grow.
trait Page {
    fn insert(&mut self, c: char) -> bool;
    fn backspace(&mut self);
}

impl Page for FieldModel {
    /// Types `c` over the selection, if the field has room for it.
    fn insert(&mut self, c: char) -> bool {
        if self.max_len.map_or(true, |m| self.value.len() - self.selected < m) {
            self.value.truncate(self.value.len() - self.selected);
            self.selected = 0;
            self.value.push(c);
            return true;
        }
        false
    }

    /// Deletes the selection, or else the character before the caret.
    fn backspace(&mut self) {
        if self.selected > 0 {
            self.value.truncate(self.value.len() - self.selected);
            self.selected = 0;
        } else {
            self.value.pop();
        }
    }
}

/// One-character boxes of a code (`qa/humanize/site/forms.html`): a character fills the focused box
/// and moves the focus on to the next one; a Backspace in an empty box moves it back and deletes
/// there.
struct CodeModel {
    boxes: Vec<Option<char>>,
    focus: usize,
}

impl Page for CodeModel {
    fn insert(&mut self, c: char) -> bool {
        if self.boxes[self.focus].is_some() {
            return false;
        }
        self.boxes[self.focus] = Some(c);
        self.focus = (self.focus + 1).min(self.boxes.len() - 1);
        true
    }

    fn backspace(&mut self) {
        if self.boxes[self.focus].is_none() && self.focus > 0 {
            self.focus -= 1;
        }
        self.boxes[self.focus] = None;
    }
}

/// The plan applied to a field that takes at most `max_len` characters.
fn execute(plan: &TypingPlan, field: Field, max_len: Option<usize>) -> String {
    execute_over(plan, field, max_len, "")
}

/// `execute` on a field that already holds `old`, all of it selected — what Playwright's `fill()`
/// does before `insertText`.
fn execute_over(plan: &TypingPlan, field: Field, max_len: Option<usize>, old: &str) -> String {
    let mut f = FieldModel { value: old.chars().collect(), selected: old.chars().count(), max_len };
    run(plan, field, &mut f);
    f.value.into_iter().collect()
}

/// A model of the executor (stage Э4): applies the plan to the page, correcting typos by the
/// `Role` protocol — what the page took of a `Typo` block decides how many Backspaces go.
fn run(plan: &TypingPlan, field: Field, page: &mut impl Page) {
    let (mut prev_role, mut took, mut typed, mut budget): (Role, usize, usize, usize) = (Role::Plain, 0, 0, 0);
    for (i, a) in plan.actions.iter().enumerate() {
        if a.role != prev_role {
            if a.role == Role::Typo {
                (took, typed) = (0, 0);
            }
            if a.role == Role::Fix {
                let planned = plan.actions[i..]
                    .iter()
                    .take_while(|b| b.role == Role::Fix)
                    .filter(|b| matches!(&b.action, Action::KeyDown { key, .. } if key.code == "Backspace"))
                    .count();
                budget = planned.saturating_sub(typed.saturating_sub(took));
            }
            prev_role = a.role;
        }
        match &a.action {
            Action::KeyDown { key, text } if key.code == "Backspace" => {
                if a.role != Role::Fix {
                    page.backspace();
                } else if budget > 0 {
                    page.backspace();
                    budget -= 1;
                }
                assert!(text.is_none());
            }
            Action::KeyDown { text: Some('\r'), .. } => {
                assert!(field.multiline(), "Enter in a one-line field submits the form");
                took += usize::from(page.insert('\n'));
            }
            Action::KeyDown { text: Some(c), .. } => {
                typed += usize::from(a.role == Role::Typo);
                took += usize::from(page.insert(*c));
            }
            Action::KeyDown { text: None, .. } | Action::KeyUp { .. } => {}
            Action::ImeCommit { text } => {
                for c in text.chars() {
                    took += usize::from(page.insert(c));
                }
            }
            Action::Paste { text } => {
                for c in expected(text, field, None).chars() {
                    took += usize::from(page.insert(c));
                }
            }
        }
    }
}

/// A key that is down: whether Shift was held at its keydown, its character, its role.
type Held = (bool, Option<char>, Role);

fn shift_held(down: &HashMap<&str, Held>) -> bool {
    down.contains_key("ShiftLeft") || down.contains_key("ShiftRight")
}

/// Shift or the paste chord's modifier: a key that types nothing and holds others.
fn modifier(code: &str) -> bool {
    code.starts_with("Shift") || code == "MetaLeft" || code == "ControlLeft"
}

/// Properties every plan keeps whatever the text.
fn check_invariants(plan: &TypingPlan, field: Field) {
    let mut down: HashMap<&str, Held> = HashMap::new();
    let mut last = 0.0;
    for a in &plan.actions {
        assert!(a.at_ms.is_finite() && a.at_ms >= last, "time goes back at {a:?}");
        last = a.at_ms;
        match &a.action {
            Action::KeyDown { key, text } => {
                let shift = shift_held(&down);
                assert!(down.insert(key.code, (shift, *text, a.role)).is_none(), "{} pressed twice", key.code);
                assert!(key.key_code != 0 && !key.key.is_empty(), "{key:?}");
                match text {
                    Some('\r') => assert!(key.code == "Enter" && field.multiline(), "Enter in {field:?}"),
                    Some(c) => {
                        assert!([&EN_US, &RU].iter().any(|l| l.character(key.code, shift) == Some(*c)), "{c:?} on {} with Shift {shift}", key.code);
                        assert_eq!(key.key, c.to_string());
                    }
                    None if key.code == "Backspace" => assert!(!shift, "Shift+Backspace"),
                    None if key.code == "KeyV" => assert!(down.contains_key("MetaLeft") || down.contains_key("ControlLeft"), "V without its chord"),
                    None => assert!(modifier(key.code), "{key:?}"),
                }
                assert!(down.keys().filter(|c| !modifier(c)).count() <= 2, "three keys down");
                // D16: a key goes down over a held one only as a rollover between typed characters of
                // one role, not into a new word, on keys of different hands or fingers.
                if !modifier(key.code) {
                    for (code, &(_, held, role)) in down.iter().filter(|(code, _)| **code != key.code && !modifier(code)) {
                        let (Some(held), Some(new)) = (held, *text) else { panic!("{} down over {code}: Backspace in a rollover", key.code) };
                        assert!(held != '\r' && new != '\r', "{} down over {code}: Enter in a rollover", key.code);
                        assert!(!(held == ' ' && new != ' '), "{} down over the space: a rollover into a new word", key.code);
                        let class = pair_class(physical(code).unwrap(), physical(key.code).unwrap());
                        assert!(matches!(class, PairClass::Alternating | PairClass::SameHand), "{} down over {code}: {class:?}", key.code);
                        assert_eq!(role, a.role, "{} down over {code}: a rollover across roles", key.code);
                    }
                }
            }
            Action::KeyUp { key } => {
                let (shift_at_down, ..) = down.remove(key.code).unwrap_or_else(|| panic!("{} released while up", key.code));
                if !key.code.starts_with("Shift") {
                    assert_eq!(shift_held(&down), shift_at_down, "Shift changed under a held {}: its key would change", key.code);
                }
            }
            Action::ImeCommit { text } => {
                assert!(!shift_held(&down), "commit {text:?} with Shift held");
                assert!(!text.is_empty());
            }
            Action::Paste { .. } => {
                assert!(down.contains_key("KeyV") && (down.contains_key("MetaLeft") || down.contains_key("ControlLeft")), "a paste without its chord: {down:?}");
                assert!(!plan.actions.is_empty() && plan.pasted);
            }
        }
    }
    assert!(down.is_empty(), "{down:?} still held at the end");
}

fn keydowns(plan: &TypingPlan) -> Vec<(&str, Option<char>)> {
    plan.actions
        .iter()
        .filter_map(|a| match &a.action {
            Action::KeyDown { key, text } => Some((key.code, *text)),
            _ => None,
        })
        .collect()
}

#[test]
fn keys_carry_their_fields() {
    // Password: no typos, so the exact sequence.
    let p = plan("tT@.", Field::Password, "en-US", 1);
    check_invariants(&p, Field::Password);
    let downs: Vec<&TimedAction> = p.actions.iter().filter(|a| matches!(a.action, Action::KeyDown { .. })).collect();
    let fields: Vec<(&str, &str, u16, u8)> = downs
        .iter()
        .map(|a| match &a.action {
            Action::KeyDown { key, .. } => (key.code, key.key.as_str(), key.key_code, key.location),
            _ => unreachable!(),
        })
        .collect();
    let shift = fields.iter().find(|f| f.0.starts_with("Shift")).unwrap();
    assert_eq!((shift.1, shift.2), ("Shift", 16));
    assert!(shift.3 == 1 || shift.3 == 2, "ShiftLeft is location 1, ShiftRight 2");
    let typed: Vec<_> = fields.iter().filter(|f| !f.0.starts_with("Shift")).copied().collect();
    assert_eq!(typed, [("KeyT", "t", 84, 0), ("KeyT", "T", 84, 0), ("Digit2", "@", 50, 0), ("Period", ".", 190, 0)]);
    assert_eq!(execute(&p, Field::Password, None), "tT@.");
}

#[test]
fn russian_types_on_the_ru_keys() {
    let p = plan("Йо, ёж.", Field::Password, "ru-RU", 2);
    check_invariants(&p, Field::Password);
    let codes: Vec<&str> = keydowns(&p).into_iter().filter(|k| k.1.is_some()).map(|k| k.0).collect();
    assert_eq!(codes, ["KeyQ", "KeyJ", "Slash", "Space", "Backquote", "Semicolon", "Slash"]);
    assert_eq!(p.layout, "ru");
    assert_eq!(execute(&p, Field::Password, None), "Йо, ёж.");
}

#[test]
fn switching_layouts_is_a_pause_without_keys() {
    let persona = Persona::from_seed(3, Os::Macos);
    let p = plan_typing(&persona, Preset::Default, &ctx(Field::Password, "ru"), "да ok", 3);
    check_invariants(&p, Field::Password);
    assert_eq!(keydowns(&p).iter().filter(|k| k.1.is_none()).count(), 0, "no shortcut or modifier events");
    let at = |code: &str| p.actions.iter().find(|a| matches!(&a.action, Action::KeyDown { key, .. } if key.code == code)).unwrap().at_ms;
    let space_up = p.actions.iter().find(|a| matches!(&a.action, Action::KeyUp { key } if key.code == "Space")).unwrap().at_ms;
    assert!(at("KeyO") - space_up >= 250.0, "switch pause {}", at("KeyO") - space_up);
    assert_eq!(p.layout, "en-US");
    let next = TypingContext { layout: Some(p.layout), ..ctx(Field::Text, "ru") };
    let q = plan_typing(&persona, Preset::Default, &next, "ok", 4);
    assert!(q.actions[0].at_ms < 1e-9, "already on en-US: no switch pause");
    assert_eq!(plan_typing(&persona, Preset::Default, &ctx(Field::Text, "en-US"), "ok", 4).layout, "en-US");
}

#[test]
fn characters_outside_the_layouts_come_from_the_picker() {
    let p = plan("a😀👨‍👩‍👧🇺🇸e\u{301}中b", Field::Text, "en-US", 5);
    check_invariants(&p, Field::Text);
    let commits: Vec<(&str, f64)> = p
        .actions
        .iter()
        .filter_map(|a| match &a.action {
            Action::ImeCommit { text } => Some((text.as_str(), a.at_ms)),
            _ => None,
        })
        .collect();
    assert_eq!(commits.iter().map(|c| c.0).collect::<Vec<_>>(), ["😀", "👨‍👩‍👧", "🇺🇸", "e\u{301}", "中"]);
    let a_down = p.actions[0].at_ms;
    assert!(commits[0].1 - a_down >= 800.0, "the picker opens first");
    assert!(commits.windows(2).all(|w| w[1].1 - w[0].1 >= 250.0));
    assert_eq!(execute(&p, Field::Text, None), "a😀👨‍👩‍👧🇺🇸e\u{301}中b");
    let q = plan("«Ой» — да", Field::Text, "ru", 6);
    assert_eq!(execute(&q, Field::Text, None), "«Ой» — да");
}

#[test]
fn line_breaks_and_tabs_follow_the_field() {
    for field in FIELDS {
        let p = plan("a\nb\r\nc\rd\te", field, "en-US", 7);
        check_invariants(&p, field);
        let enters = keydowns(&p).iter().filter(|k| k.0 == "Enter").count();
        assert_eq!(enters, if field.multiline() { 3 } else { 0 }, "{field:?}");
        assert!(keydowns(&p).iter().all(|k| k.0 != "Tab"), "Tab would move the focus");
        assert!(p.actions.iter().any(|a| a.action == Action::ImeCommit { text: "\t".into() }));
        assert_eq!(execute(&p, field, None), expected("a\nb\r\nc\rd\te", field, None), "{field:?}");
        if !field.multiline() {
            assert_eq!(execute(&p, field, None), "a b c d\te", "{field:?}: inner breaks become spaces");
        }
    }
    // Trailing breaks vanish in a one-line field, as in Blink: no space typed at the end.
    let p = plan("ab\r\n\n", Field::Password, "en-US", 7);
    assert_eq!(execute(&p, Field::Password, None), "ab");
    assert_eq!(keydowns(&p).iter().filter(|k| k.1 == Some(' ')).count(), 0);
}

/// The first key in a field just focused waits the persona's first-key pause (stage Э6б); in one typed into already it
/// goes at once.
#[test]
fn the_first_key_waits_after_focus() {
    let persona = Persona::from_seed(8, Os::Macos);
    let mut pauses = Vec::new();
    for seed in 0..1000 {
        let focused = TypingContext { just_focused: true, ..ctx(Field::Text, "en-US") };
        pauses.push(plan_typing(&persona, Preset::Default, &focused, "hi", seed).actions[0].at_ms);
        assert_eq!(plan_typing(&persona, Preset::Default, &ctx(Field::Text, "en-US"), "hi", seed).actions[0].at_ms, 0.0);
    }
    let pause = persona.keyboard.first_key;
    assert!(ks_lognormal_p(&pauses, pause.median, pause.sigma) > 0.01, "the pause after focus is not the persona's");
}

#[test]
fn a_seed_replays_its_plan() {
    let persona = Persona::from_seed(14, Os::Macos);
    let context = ctx(Field::Text, "ru");
    let text = "Привет, world!\n😀";
    assert_eq!(plan_typing(&persona, Preset::Default, &context, text, 5), plan_typing(&persona, Preset::Default, &context, text, 5));
    assert_ne!(plan_typing(&persona, Preset::Default, &context, text, 5), plan_typing(&persona, Preset::Default, &context, text, 6));
}

#[test]
fn control_characters_never_join_a_cluster() {
    for field in [Field::Text, Field::TextArea] {
        let text = "\n\u{301}a\u{200D}\nb\t\u{301}";
        let p = plan(text, field, "en-US", 15);
        check_invariants(&p, field);
        assert_eq!(execute(&p, field, None), expected(text, field, None), "{field:?}");
    }
}

#[test]
fn empty_and_dropped_text_types_nothing() {
    for text in ["", "\n", "\r\n\n"] {
        let p = plan(text, Field::Text, "en-US", 9);
        assert!(p.actions.is_empty(), "{text:?}");
        assert_eq!(p.layout, "en-US");
    }
}

#[test]
fn presets_change_the_pace() {
    let text = "The quick brown fox jumps over the lazy dog. ".repeat(4);
    let total = |preset: Preset| -> f64 {
        (0..50u64)
            .map(|s| plan_typing(&Persona::from_seed(s, Os::Macos), preset, &ctx(Field::Password, "en-US"), &text, s).actions.last().unwrap().at_ms)
            .sum()
    };
    let (fast, default, careful) = (total(Preset::Fast), total(Preset::Default), total(Preset::Careful));
    assert!(fast < default && default < careful, "{fast} {default} {careful}");
}

const EN: &str = "the history of typing is a story of small habits that add up over many years of work and play \
    so every person keeps a rhythm of their own when the hands find the keys without looking at them \
    a fast typist rolls from one key into the next while a careful one waits for each letter to land ";
const RU_TEXT: &str = "у каждого человека свой ритм набора и его трудно подделать потому что он складывается из \
    привычек пальцев за многие годы работы с клавиатурой одни печатают быстро и внахлёст другие \
    медленно и по одной букве но у всех есть паузы между словами и после знаков препинания ";

/// K-03 on plans: keydown intervals and holds are skewed and closer to log-normal than to uniform,
/// and rollover matches the persona within ±25 %.
#[test]
fn rhythm_matches_k03() {
    for seed in 0..12u64 {
        let persona = Persona::from_seed(seed, Os::Macos);
        for (text, language) in [(EN, "en-US"), (RU_TEXT, "ru")] {
            let text = text.repeat(40);
            // Password: no typos, the rhythm alone.
            let p = plan_typing(&persona, Preset::Default, &ctx(Field::Password, language), &text, seed);
            check_invariants(&p, Field::Password);
            let mut ups: HashMap<&str, Vec<f64>> = HashMap::new();
            for a in &p.actions {
                if let Action::KeyUp { key } = &a.action {
                    ups.entry(key.code).or_default().push(a.at_ms);
                }
            }
            // Each keydown with its keyup: the first keyup of that key after it.
            let mut used: HashMap<&str, usize> = HashMap::new();
            let strokes: Vec<(char, &str, f64, f64)> = p
                .actions
                .iter()
                .filter_map(|a| match &a.action {
                    Action::KeyDown { key, text: Some(c) } => {
                        let i = used.entry(key.code).or_default();
                        let up = ups[key.code][*i];
                        *i += 1;
                        Some((*c, key.code, a.at_ms, up))
                    }
                    _ => None,
                })
                .collect();
            let dwell: Vec<f64> = strokes.iter().map(|s| s.3 - s.2).collect();
            let mut iki = Vec::new();
            let (mut eligible, mut overlapped) = (0usize, 0usize);
            for w in strokes.windows(2) {
                let ((a, ca, da, ua), (b, cb, db, _)) = (w[0], w[1]);
                if a.is_alphabetic() && b.is_alphabetic() {
                    iki.push(db - da);
                }
                let class = pair_class(physical(ca).unwrap(), physical(cb).unwrap());
                let boundary = a == ' ' && b != ' ';
                if !boundary && matches!(class, PairClass::Alternating | PairClass::SameHand) {
                    eligible += 1;
                    overlapped += usize::from(db < ua);
                }
            }
            for (name, values) in [("iki", &iki), ("dwell", &dwell)] {
                let (d_lognormal, d_uniform) = lognormal_vs_uniform(values);
                assert!(d_lognormal < d_uniform, "seed {seed} {language} {name}: KS {d_lognormal} vs uniform {d_uniform}");
                assert!(ks_p_value(d_uniform, values.len()) < 0.01, "seed {seed} {language} {name}: KS does not reject the uniform");
                assert!(skewness(values) > 0.0, "seed {seed} {language} {name}: skewness {}", skewness(values));
            }
            let share = overlapped as f64 / eligible as f64;
            let target = persona.keyboard.rollover;
            assert!((share / target - 1.0).abs() <= 0.25, "seed {seed} {language}: rollover {share:.3} vs {target:.3} over {eligible} pairs");
        }
    }
}

fn random_text(rng: &mut Rng) -> String {
    const PIECES: [&str; 34] = [
        "the ", "quick ", "Brown ", "fox", "привет ", "Мир", "ёжик ", "Hello, World! ", "a@b.c ", "123 ", "№5 ", "\n", "\r\n", "\t", "😀",
        "👨‍👩‍👧", "🇺🇸", "e\u{301}", "中文", "—", "«ой»", " ", "x", "Ж", "?", ";", "\"", "'", "~", "\r", "USA ", "ЁЛКИ", "\u{301}", "\u{200D}",
    ];
    (0..rng.below(14)).map(|_| PIECES[rng.below(PIECES.len())]).collect()
}

/// Spec 6.2: the field ends up with exactly the client's text, whatever the text and the field.
#[test]
fn a_thousand_random_texts_end_up_exact() {
    let mut rng = Rng::new(2026);
    for case in 0..1000u64 {
        let text = random_text(&mut rng);
        let field = FIELDS[rng.below(FIELDS.len())];
        let language = ["en-US", "ru-RU", "de-DE"][rng.below(3)];
        let preset = [Preset::Default, Preset::Careful, Preset::Fast][rng.below(3)];
        let persona = Persona::from_seed(rng.next_u64(), Os::Macos);
        let context = TypingContext { field, language, layout: [None, Some("en-US"), Some("ru")][rng.below(3)], just_focused: rng.chance(0.5), previous: None, submit: false, max_ms: None, paste: false };
        let p = plan_typing(&persona, preset, &context, &text, case);
        check_invariants(&p, field);
        assert_eq!(execute(&p, field, None), expected(&text, field, None), "case {case}: {text:?} in {field:?}");
    }
}

#[test]
fn long_text_is_planned_whole() {
    let text = EN.repeat(40);
    assert!(text.chars().count() > 10_000);
    let p = plan(&text, Field::TextArea, "en-US", 10);
    check_invariants(&p, Field::TextArea);
    assert_eq!(execute(&p, Field::TextArea, None), text);
}

/// Spec 8.2 p.6: a plan within 2 ms at p95 (500 characters, the default long-text threshold).
#[test]
fn planning_is_within_the_budget() {
    if cfg!(debug_assertions) {
        return;
    }
    let text: String = EN.chars().chain(RU_TEXT.chars()).take(500).collect();
    let persona = Persona::from_seed(11, Os::Macos);
    let mut times: Vec<f64> = (0..200u64)
        .map(|s| {
            let start = std::time::Instant::now();
            std::hint::black_box(plan_typing(&persona, Preset::Default, &ctx(Field::TextArea, "ru"), &text, s));
            start.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    times.sort_by(f64::total_cmp);
    let p95 = times[times.len() * 95 / 100];
    eprintln!("plan p95 {p95:.3} ms");
    assert!(p95 <= 2.0, "plan p95 {p95:.3} ms");
}

fn typo_persona(seed: u64, rate: f64) -> Persona {
    let mut persona = Persona::from_seed(seed, Os::Macos);
    persona.keyboard.typo_rate = rate;
    persona
}

fn episodes(plan: &TypingPlan) -> usize {
    let mut prev = Role::Plain;
    plan.actions
        .iter()
        .filter(|a| {
            let starts = a.role == Role::Typo && prev != Role::Typo;
            prev = a.role;
            starts
        })
        .count()
}

/// The executor's protocol relies on the block order: Typo, then Fix and/or Retype.
fn check_roles(plan: &TypingPlan) {
    let mut prev = Role::Plain;
    for a in &plan.actions {
        let allowed = match (prev, a.role) {
            (p, r) if p == r => true,
            (Role::Plain | Role::Fix | Role::Retype, Role::Typo) => true,
            (Role::Typo, Role::Fix | Role::Retype) | (Role::Fix, Role::Retype) => true,
            (Role::Fix | Role::Retype, Role::Plain) => true,
            _ => false,
        };
        assert!(allowed, "{prev:?} -> {:?}", a.role);
        prev = a.role;
    }
}

#[test]
fn typos_come_at_the_personas_rate() {
    for seed in 0..10u64 {
        let persona = Persona::from_seed(seed, Os::Macos);
        let rate = persona.keyboard.typo_rate;
        let text = EN.repeat((400.0 / rate / EN.len() as f64).ceil() as usize);
        let p = plan_typing(&persona, Preset::Default, &ctx(Field::Text, "en-US"), &text, seed);
        let expected = rate * text.chars().filter(|c| *c != ' ').count() as f64;
        let found = episodes(&p) as f64;
        assert!((found / expected - 1.0).abs() < 0.2, "seed {seed}: {found} episodes, expected {expected:.0}");
        check_roles(&p);
        assert_eq!(execute(&p, Field::Text, None), text);
    }
}

#[test]
fn no_typos_where_the_spec_forbids_them() {
    let persona = typo_persona(12, 0.3);
    let text = EN.repeat(3);
    for field in [Field::Password, Field::Email, Field::Number, Field::Url] {
        let p = plan_typing(&persona, Preset::Default, &ctx(field, "en-US"), &text, 1);
        assert_eq!(episodes(&p), 0, "{field:?}");
    }
    assert_eq!(episodes(&plan_typing(&persona, Preset::Fast, &ctx(Field::Text, "en-US"), &text, 1)), 0, "fast");
    for field in [Field::Text, Field::Search, Field::Telephone, Field::TextArea, Field::ContentEditable] {
        assert!(episodes(&plan_typing(&persona, Preset::Default, &ctx(field, "en-US"), &text, 1)) > 0, "{field:?}");
    }
}

/// Review Focus: a typo at `maxlength` must not cost a right character. The field model rejects
/// what does not fit; the result still equals the text as the field takes it.
#[test]
fn typos_end_up_exact_even_when_the_field_rejects() {
    let mut rng = Rng::new(77);
    for case in 0..1000u64 {
        let text = random_text(&mut rng);
        let field = [Field::Text, Field::Search, Field::Telephone, Field::TextArea, Field::ContentEditable][rng.below(5)];
        let language = ["en-US", "ru-RU"][rng.below(2)];
        let max_len = if rng.chance(0.7) { Some(rng.below(40)) } else { None };
        let persona = typo_persona(rng.next_u64(), 0.25);
        let p = plan_typing(&persona, Preset::Default, &ctx(field, language), &text, case);
        check_invariants(&p, field);
        check_roles(&p);
        assert_eq!(execute(&p, field, max_len), expected(&text, field, max_len), "case {case}: {text:?} max {max_len:?}");
    }
}

#[test]
fn corrections_are_quick_and_come_after_the_persona_delay() {
    let persona = typo_persona(13, 0.08);
    let p = plan_typing(&persona, Preset::Default, &ctx(Field::Text, "en-US"), &EN.repeat(30), 13);
    let downs: Vec<(&TimedAction, &str)> = p
        .actions
        .iter()
        .filter_map(|a| match &a.action {
            Action::KeyDown { key, .. } => Some((a, key.code)),
            _ => None,
        })
        .collect();
    let (mut backspace, mut letters, mut delays) = (Vec::new(), Vec::new(), Vec::new());
    for w in downs.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        match (a.role, b.role) {
            (Role::Fix, Role::Fix) => backspace.push(b.at_ms - a.at_ms),
            (Role::Typo, Role::Fix) => delays.push(b.at_ms - a.at_ms),
            (Role::Plain, Role::Plain) if ca.starts_with("Key") && cb.starts_with("Key") => letters.push(b.at_ms - a.at_ms),
            _ => {}
        }
    }
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    assert!(backspace.len() > 50 && delays.len() > 50, "{} {}", backspace.len(), delays.len());
    assert!(median(backspace.clone()) < median(letters), "Backspace runs go faster");
    let delay = median(delays);
    let target = persona.keyboard.correction.median;
    assert!((delay / target - 1.0).abs() < 0.25, "correction {delay:.0} ms vs persona {target:.0}");
}

/// Review Focus 4: a code of one-character boxes that move the focus on. A slip that runs past the
/// last box has characters rejected by another box than the one it began in; counting what the
/// page took, wherever the focus went, keeps every right digit.
#[test]
fn typos_in_a_code_of_boxes_end_up_exact() {
    for seed in 0..5000u64 {
        let persona = typo_persona(seed, 0.25);
        for text in ["123456", "1234567890"] {
            let p = plan_typing(&persona, Preset::Default, &ctx(Field::Text, "en-US"), text, seed);
            let mut code = CodeModel { boxes: vec![None; 6], focus: 0 };
            run(&p, Field::Text, &mut code);
            assert_eq!(code.boxes.iter().flatten().collect::<String>(), "123456", "seed {seed}: {text}");
        }
    }
}

/// Review Focus 2 with a selection: Playwright's `fill()` selects the old value, so the first
/// keystroke — a slip, at times — replaces it: the page took it all the same.
#[test]
fn typos_over_a_selected_value_end_up_exact() {
    for (case, text) in ["hello world", "Привет, мир", "USA 2026, ok?"].iter().enumerate() {
        for seed in 0..300u64 {
            let persona = typo_persona(seed, 0.3);
            let p = plan_typing(&persona, Preset::Default, &ctx(Field::Text, "ru-RU"), text, seed);
            check_roles(&p);
            for max_len in [None, Some(6)] {
                assert_eq!(execute_over(&p, Field::Text, max_len, "old value"), expected(text, Field::Text, max_len), "case {case} seed {seed} max {max_len:?}");
            }
        }
    }
}

#[test]
fn a_capital_yo_comes_from_the_picker_on_macos() {
    let p = plan("Ёлка ёлка", Field::Text, "ru", 3);
    check_invariants(&p, Field::Text);
    assert_eq!(p.actions[0].action, Action::ImeCommit { text: "Ё".into() });
    assert!(keydowns(&p).iter().all(|k| k.1 != Some('Ё')), "no key types the Cyrillic Ё on macOS «Russian – PC»");
    assert_eq!(execute(&p, Field::Text, None), "Ёлка ёлка");
}

/// Playwright and Puppeteer `type()` send a character outside their US keyboard (Cyrillic) as an
/// `Input.insertText` of its own: one plan a character, and the rhythm must go on across them.
#[test]
fn the_rhythm_goes_on_from_the_previous_key() {
    let persona = Persona::from_seed(21, Os::Macos);
    let at = |previous: Option<Previous>, just_focused: bool, seed: u64| {
        let context = TypingContext { previous, just_focused, ..ctx(Field::Text, "ru") };
        plan_typing(&persona, Preset::Default, &context, "б", seed).actions[0].at_ms
    };
    for seed in 0..200 {
        let recent = Previous { ch: Some('а'), down_ms: -30.0, up_ms: -5.0 };
        assert!(at(Some(recent), false, seed) > 0.0, "a key 30 ms ago: the next one waits");
        let long_ago = Previous { ch: Some('а'), down_ms: -5000.0, up_ms: -4900.0 };
        assert_eq!(at(Some(long_ago), false, seed), 0.0, "a key long ago: no wait");
        assert_eq!(at(Some(recent), true, seed), at(None, true, seed), "a new field: the pause after focus, not the rhythm");
    }
    // A Cyrillic text typed one command a character, each answered at its last keyup, keeps the
    // persona's pace: the median interval stays where a whole-text plan puts it.
    let text: Vec<char> = "привет как дела у тебя сегодня всё хорошо".chars().filter(|c| *c != ' ').collect();
    let (mut now, mut previous, mut downs) = (0.0, None, Vec::new());
    for (i, c) in text.iter().cycle().take(600).enumerate() {
        let context = TypingContext { previous, ..ctx(Field::Text, "ru") };
        let p = plan_typing(&persona, Preset::Default, &context, &c.to_string(), i as u64);
        let down = now + p.actions.iter().find(|a| matches!(a.action, Action::KeyDown { text: Some(_), .. })).unwrap().at_ms;
        let up = now + p.actions.last().unwrap().at_ms;
        downs.push(down);
        previous = Some(Previous { ch: Some(*c), down_ms: down - up, up_ms: 0.0 });
        now = up;
    }
    let mut iki: Vec<f64> = downs.windows(2).map(|w| w[1] - w[0]).collect();
    iki.sort_by(f64::total_cmp);
    let median = iki[iki.len() / 2];
    let expected = 1000.0 / persona.keyboard.keys_per_sec;
    assert!((median / expected - 1.0).abs() < 0.25, "median interval {median} ms, the persona's {expected} ms");
}

/// Persona 11 with its slips off: its word pause (×1.65) stands out of the noise of the tests below.
fn steady_persona() -> Persona {
    typo_persona(11, 0.0)
}

/// Keydown times of `text` planned after `previous`, a key sent into the same field before the plan.
fn downs_after(persona: &Persona, field: Field, previous: Previous, text: &str, seed: u64) -> Vec<f64> {
    let context = TypingContext { previous: Some(previous), ..ctx(field, "ru") };
    let p = plan_typing(persona, Preset::Default, &context, text, seed);
    p.actions.iter().filter(|a| matches!(a.action, Action::KeyDown { .. })).map(|a| a.at_ms).collect()
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

/// The previous key is up before the plan starts: the next one (or its Shift) goes down after the keyup, as after a
/// released key inside a plan. After a key the planner cannot place — a picked character or a key that types none
/// (Backspace), both sent with no character, or one outside the layouts — a plain interval goes by first, not just
/// the client's round trip.
#[test]
fn the_first_key_goes_down_after_the_previous_keyup() {
    let persona = steady_persona();
    // Held 300 ms and up 2 ms before the plan: the rhythm from its keydown alone puts the next one inside the hold.
    let held = Previous { ch: Some('а'), down_ms: -300.0, up_ms: -2.0 };
    for seed in 0..1000 {
        for text in ["б", "Б"] {
            let first = downs_after(&persona, Field::Text, held, text, seed)[0];
            assert!(first >= held.up_ms + 5.0, "seed {seed} {text}: down at {first:.1} ms, the previous key up at {} ms", held.up_ms);
        }
    }
    let plain = 1000.0 / persona.keyboard.keys_per_sec;
    for ch in [None, Some('ü')] {
        let keyless = Previous { ch, down_ms: -90.0, up_ms: -2.0 };
        let waits: Vec<f64> = (0..1000).map(|seed| downs_after(&persona, Field::Text, keyless, "б", seed)[0] - keyless.up_ms).collect();
        let shortest = waits.iter().copied().fold(f64::INFINITY, f64::min);
        assert!(shortest >= 5.0, "{ch:?}: a key {shortest:.1} ms after the keyup");
        let wait = median(waits);
        assert!((wait / plain - 1.0).abs() < 0.15, "{ch:?}: median {wait:.0} ms after the keyup, a plain interval {plain:.0} ms");
    }
}

/// What the previous key typed carries over as inside one plan: the word pause after a space, the longer one after a
/// full stop, the line-start pause after Enter — Playwright's and Puppeteer's type() press it between the Cyrillic
/// characters they insert, and its event types '\r'. From the previous key's keydown (or the space's, when the plan
/// types the space) to the word's first: medians of 2000 plans each way within 10 %.
#[test]
fn the_previous_character_starts_the_next_word_as_inside_one_plan() {
    let persona = steady_persona();
    // (the text as one plan, the previous key's character, what the next plan types, the field)
    let cases = [
        ("а б", ' ', "б", Field::Text),
        ("а. б", '.', " б", Field::Text),
        ("а\nб", '\n', "б", Field::TextArea),
        ("а\nб", '\r', "б", Field::TextArea),
    ];
    for (whole, ch, rest, field) in cases {
        let inside = median(
            (0..2000)
                .map(|seed| {
                    let p = plan_typing(&persona, Preset::Default, &ctx(field, "ru"), whole, seed);
                    let downs: Vec<f64> = p.actions.iter().filter(|a| matches!(a.action, Action::KeyDown { .. })).map(|a| a.at_ms).collect();
                    downs[downs.len() - 1] - downs[downs.len() - 2]
                })
                .collect(),
        );
        let previous = Previous { ch: Some(ch), down_ms: -100.0, up_ms: -10.0 };
        let across = median(
            (0..2000)
                .map(|seed| match downs_after(&persona, field, previous, rest, seed)[..] {
                    [word] => word - previous.down_ms,
                    [space, word] => word - space,
                    ref downs => panic!("{rest:?}: keydowns {downs:?}"),
                })
                .collect(),
        );
        assert!((across / inside - 1.0).abs() < 0.1, "{ch:?}: {across:.0} ms after it, {inside:.0} ms inside one plan");
    }
}

/// The in-browser agent types and submits (decision D32): Enter comes last, in a one-line field too.
#[test]
fn submit_ends_with_enter_in_any_field() {
    for field in FIELDS {
        let context = TypingContext { submit: true, ..ctx(field, "en-US") };
        let p = plan_typing(&Persona::from_seed(9, Os::Macos), Preset::Default, &context, "find me\n", 4);
        let keys = keydowns(&p);
        assert_eq!(keys.last().map(|k| k.0), Some("Enter"), "{field:?}");
        let enters = keys.iter().filter(|k| k.0 == "Enter").count();
        assert_eq!(enters, if field.multiline() { 2 } else { 1 }, "{field:?}: the text's own break, then the submit");
    }
}

/// What starts in a plan: key presses and commits, not the releases.
fn starts(plan: &TypingPlan) -> Vec<&TimedAction> {
    plan.actions.iter().filter(|a| !matches!(a.action, Action::KeyUp { .. })).collect()
}

/// The paste chord of a plan (decision D50): the modifier, V with the paste at its keydown, V up, the modifier up.
fn chord(plan: &TypingPlan) -> Vec<&Action> {
    plan.actions.iter().map(|a| &a.action).collect()
}

/// Decisions D42 and D50: a text whose typing would start a key past the cap is not typed at all — the plan is the paste
/// chord, Command+V on macOS, with the whole text, and the field ends with exactly the text.
#[test]
fn a_plan_past_the_cap_is_pasted_whole() {
    let text = "Hi Anna,\nthe ORDER 😀 looks fine\tПривет, Ёжик! See you";
    for field in [Field::Text, Field::TextArea] {
        for seed in 0..100u64 {
            let persona = typo_persona(seed, 0.1);
            let whole = plan_typing(&persona, Preset::Default, &ctx(field, "ru"), text, seed);
            // A cap anywhere from the plan's start to just before its last key.
            let max_ms = starts(&whole).last().unwrap().at_ms * (seed as f64 + 0.5) / 101.0;
            let p = plan_typing(&persona, Preset::Default, &TypingContext { max_ms: Some(max_ms), ..ctx(field, "ru") }, text, seed);
            check_invariants(&p, field);
            assert!(p.pasted, "seed {seed} {field:?}");
            let [Action::KeyDown { key: meta, text: None }, Action::KeyDown { key: v, text: None }, Action::Paste { text: pasted }, Action::KeyUp { key: first_up }, Action::KeyUp { key: second_up }] = chord(&p)[..] else {
                panic!("seed {seed} {field:?}: not the chord {:?}", chord(&p));
            };
            assert_eq!((meta.code, meta.key.as_str(), meta.key_code, meta.location), ("MetaLeft", "Meta", 91, 1));
            assert_eq!((v.code, v.key.as_str(), v.key_code, v.location), ("KeyV", "v", 86, 0));
            assert_eq!(pasted.as_str(), text, "seed {seed} {field:?}");
            // V up under Command is V's own event; after Command it reports the layout's character (the paste reference).
            let (v_up, meta_up) = if first_up.code == "KeyV" { (first_up, second_up) } else { (second_up, first_up) };
            assert_eq!(meta_up, meta, "seed {seed} {field:?}");
            assert_eq!((v_up.code, v_up.key_code), ("KeyV", 86), "seed {seed} {field:?}");
            assert_eq!(execute(&p, field, None), expected(text, field, None), "seed {seed} {field:?}");
        }
    }
}

/// D50 with the agent's submit (decision D40): its Enter is pressed after the chord, the plan's last keys.
#[test]
fn a_pasted_submit_presses_enter_after_the_chord() {
    let text = "the nearest pharmacy open now";
    for seed in 0..100u64 {
        let context = TypingContext { submit: true, max_ms: Some(1000.0), ..ctx(Field::TextArea, "en-US") };
        let p = plan_typing(&typo_persona(seed, 0.1), Preset::Default, &context, text, seed);
        check_invariants(&p, Field::TextArea);
        let n = p.actions.len();
        let tail: Vec<&Action> = p.actions[n - 3..].iter().map(|a| &a.action).collect();
        assert!(p.pasted, "seed {seed}");
        assert!(
            matches!(tail[..], [Action::KeyUp { key: last }, Action::KeyDown { key: down, text: Some('\r') }, Action::KeyUp { key: up }] if ["MetaLeft", "KeyV"].contains(&last.code) && down.code == "Enter" && up.code == "Enter"),
            "seed {seed}: ends {tail:?}"
        );
        assert!(p.actions[n - 2].at_ms > p.actions[n - 3].at_ms, "seed {seed}: Enter with the chord");
        assert_eq!(execute(&p, Field::TextArea, None), format!("{text}\n"), "seed {seed}");
    }
}

/// D50: the executor asks to paste (a text over its length limit): the chord whatever the text, Control off macOS.
#[test]
fn a_paste_asked_for_is_the_chord_of_the_personas_os() {
    let text = "x".repeat(600);
    for (os, modifier, key_code) in [(Os::Macos, "MetaLeft", 91), (Os::Windows, "ControlLeft", 17), (Os::Linux, "ControlLeft", 17)] {
        for field in FIELDS {
            let p = plan_typing(&Persona::from_seed(7, os), Preset::Default, &TypingContext { paste: true, ..ctx(field, "ru") }, &text, 7);
            check_invariants(&p, field);
            let codes: Vec<(&str, u16)> = p.actions.iter().filter_map(|a| match &a.action {
                Action::KeyDown { key, .. } | Action::KeyUp { key } => Some((key.code, key.key_code)),
                _ => None,
            }).collect();
            assert_eq!(codes[..2], [(modifier, key_code), ("KeyV", 86)], "{os:?} {field:?}");
            let mut ups = codes[2..].to_vec();
            ups.sort();
            let mut want = [(modifier, key_code), ("KeyV", 86)];
            want.sort();
            assert_eq!(ups, want, "{os:?} {field:?}");
            assert_eq!(execute(&p, field, None), expected(&text, field, None), "{os:?} {field:?}");
        }
    }
}

/// The time of a chord key's keydown (`up` false) or keyup in a paste plan.
fn chord_at(plan: &TypingPlan, code: &str, up: bool) -> f64 {
    plan.actions
        .iter()
        .find(|a| match &a.action {
            Action::KeyDown { key, .. } => !up && key.code == code,
            Action::KeyUp { key } => up && key.code == code,
            _ => false,
        })
        .unwrap_or_else(|| panic!("no {code} {}", if up { "up" } else { "down" }))
        .at_ms
}

/// D50 and stage Э6б: the chord's timing is the persona's — the first-key pause in a field just focused, V its
/// Command-to-V after the modifier, the paste right at V's keydown, V held as the persona holds a key, the modifier up
/// its release offset after V's keyup (before it when negative), but never sooner than 20 ms after V went down.
#[test]
fn the_paste_chord_takes_a_persons_time() {
    let mut persona = Persona::from_seed(3, Os::Macos);
    persona.keyboard.paste = PasteTraits { command_to_v: LogNormal { median: 400.0, sigma: 0.3 }, release_mean_ms: -30.0, release_sd_ms: 15.0 };
    let (mut pause, mut to_v, mut release) = (Vec::new(), Vec::new(), Vec::new());
    for seed in 0..2000u64 {
        let focused = TypingContext { paste: true, just_focused: true, ..ctx(Field::Text, "en-US") };
        let p = plan_typing(&persona, Preset::Default, &focused, "pasted", seed);
        let (meta, v, v_up, meta_up) = (chord_at(&p, "MetaLeft", false), chord_at(&p, "KeyV", false), chord_at(&p, "KeyV", true), chord_at(&p, "MetaLeft", true));
        let paste = p.actions.iter().find(|a| matches!(a.action, Action::Paste { .. })).unwrap().at_ms;
        assert_eq!(paste, v, "seed {seed}: the paste is at V's keydown");
        assert!(v_up - v > 20.0, "seed {seed}: V held {:.0} ms", v_up - v);
        assert!(meta_up - v >= 20.0, "seed {seed}: Command up {:.0} ms after V down", meta_up - v);
        pause.push(meta);
        to_v.push(v - meta);
        release.push(meta_up - v_up);
    }
    let first = persona.keyboard.first_key;
    assert!(ks_lognormal_p(&pause, first.median, first.sigma) > 0.01, "the pause before the chord is not the persona's first key");
    assert!(ks_lognormal_p(&to_v, 400.0, 0.3) > 0.01, "Command to V is not the persona's");
    let n = release.len() as f64;
    let mean = release.iter().sum::<f64>() / n;
    let sd = (release.iter().map(|r| (r - mean).powi(2)).sum::<f64>() / n).sqrt();
    assert!((mean + 30.0).abs() < 2.0 && (sd - 15.0).abs() < 2.0, "release {mean:.1} ± {sd:.1} instead of -30 ± 15");
    let first_share = release.iter().filter(|r| **r < 0.0).count() as f64 / n;
    assert!((0.9..0.99).contains(&first_share), "Command first in {first_share:.2} of the chords");
}

/// Stage Э6б, the paste reference (`macos-paste-*.json`, variant command-first): V released after Command reports the
/// character of the layout the person types in — «м» in Russian – PC, «v» in U.S. — and «v» in a password field, where
/// macOS's secure input keeps an ASCII layout; released under Command, it stays «v».
#[test]
fn v_released_after_command_reports_the_layouts_character() {
    let mut persona = Persona::from_seed(5, Os::Macos);
    for (mean, field, language, want) in [
        (-200.0, Field::Text, "ru", "м"),
        (-200.0, Field::TextArea, "en-US", "v"),
        (-200.0, Field::Password, "ru", "v"),
        (200.0, Field::Text, "ru", "v"),
    ] {
        persona.keyboard.paste.release_mean_ms = mean;
        for seed in 0..50u64 {
            let p = plan_typing(&persona, Preset::Default, &TypingContext { paste: true, ..ctx(field, language) }, "текст", seed);
            check_invariants(&p, field);
            let v_up = p.actions.iter().find_map(|a| match &a.action {
                Action::KeyUp { key } if key.code == "KeyV" => Some(key),
                _ => None,
            });
            assert_eq!(v_up.unwrap().key, want, "{field:?} {language} release {mean}");
            assert_eq!(chord_at(&p, "MetaLeft", true) < chord_at(&p, "KeyV", true), mean < 0.0, "{field:?} {language} release {mean}");
        }
    }
}

/// D42: a plan whose keys start within the cap is the same with it as without, action for action, and typed.
#[test]
fn a_plan_within_the_cap_is_unchanged() {
    let mut rng = Rng::new(2042);
    for case in 0..1000u64 {
        let text = random_text(&mut rng);
        let field = FIELDS[rng.below(FIELDS.len())];
        let persona = typo_persona(rng.next_u64(), 0.1);
        let context = TypingContext { just_focused: rng.chance(0.5), submit: rng.chance(0.3), ..ctx(field, "ru-RU") };
        let whole = plan_typing(&persona, Preset::Default, &context, &text, case);
        let (Some(last), Some(end)) = (starts(&whole).last().map(|a| a.at_ms), whole.actions.last().map(|a| a.at_ms)) else { continue };
        for max_ms in [end, last] {
            let capped = TypingContext { max_ms: Some(max_ms), ..context };
            assert_eq!(plan_typing(&persona, Preset::Default, &capped, &text, case), whole, "case {case}: {text:?} capped at {max_ms}");
            assert!(!whole.pasted, "case {case}");
        }
    }
}

/// D42 and D50 over many personas: a long text past 60 s of typing in 200 plans, slips and both layouts included, is
/// pasted whole; the field ends with the text.
#[test]
fn long_texts_past_the_cap_are_pasted_over_many_plans() {
    for seed in 0..200u64 {
        let (field, language, text) = [(Field::Text, "en-US", EN), (Field::TextArea, "ru", RU_TEXT)][seed as usize % 2];
        let text = text.repeat(3);
        let context = TypingContext { just_focused: true, max_ms: Some(60_000.0), ..ctx(field, language) };
        let p = plan_typing(&Persona::from_seed(seed, Os::Macos), Preset::Default, &context, &text, seed);
        check_invariants(&p, field);
        assert!(p.pasted && p.actions.len() == 5, "seed {seed}: {} actions", p.actions.len());
        assert_eq!(execute(&p, field, None), expected(&text, field, None), "seed {seed}");
    }
}
