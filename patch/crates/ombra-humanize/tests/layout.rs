//! Layout tables, physical keys, Chrome-on-macOS key codes and the digraph lists.

use ombra_humanize::keyboard::digraphs::{digraph_rank, top_digraphs};
use ombra_humanize::keyboard::layout::{layouts_for_language, mac_key_code, physical, Finger, Hand, SpecialKey, BACKSPACE, ENTER, EN_US, KEYS, RU, SHIFT_LEFT, SHIFT_RIGHT};
use ombra_humanize::rng::fnv1a;
use std::collections::HashSet;

#[test]
fn every_printable_ascii_character_is_on_en_us() {
    for c in (b' '..=b'~').map(char::from) {
        let k = EN_US.keystroke(c).unwrap_or_else(|| panic!("{c:?} missing"));
        assert_eq!(EN_US.character(k.key.code, k.shift), Some(c));
    }
}

#[test]
fn every_russian_letter_and_ru_punctuation_is_on_ru() {
    let letters = "абвгдеёжзийклмнопрстуфхцчшщъыьэюя";
    // All but the capital Ё, which macOS «Russian – PC» does not type (decision D21).
    let capitals = letters.to_uppercase().replace('Ё', "");
    for c in letters.chars().chain(capitals.chars()).chain("0123456789 .,;:!?\"№%*()-_=+\\/".chars()) {
        assert!(RU.contains(c), "{c:?} missing from ru");
    }
    assert!(!RU.contains('q') && !RU.contains('@'), "ru has no Latin letters and no @");
}

/// The data itself, not just a round trip: a swapped pair of keys must fail.
#[test]
fn tables_hold_the_real_layouts() {
    for c in 'a'..='z' {
        let code = format!("Key{}", c.to_ascii_uppercase());
        assert_eq!((EN_US.character(&code, false), EN_US.character(&code, true)), (Some(c), Some(c.to_ascii_uppercase())), "{code}");
    }
    for (n, shifted) in "0123456789".chars().zip(")!@#$%^&*(".chars()) {
        let code = format!("Digit{n}");
        assert_eq!((EN_US.character(&code, false), EN_US.character(&code, true)), (Some(n), Some(shifted)), "{code}");
    }
    // For letters and punctuation on en-US the character's US key code and the physical key's agree,
    // so the vk column and the character map pin each other. The digit row and Space always report
    // their physical key code (see `mac_key_code`); they are pinned separately below.
    for &(code, base, shifted) in EN_US.keys {
        let key = physical(code).unwrap();
        assert_eq!((mac_key_code(base, key), mac_key_code(shifted, key)), (key.vk, key.vk), "{code}");
    }
    for n in 0..=9u16 {
        assert_eq!(physical(&format!("Digit{n}")).unwrap().vk, 48 + n, "Digit{n}");
    }
    assert_eq!(physical("Space").unwrap().vk, 32);
    let ru_rows: [(&str, &[&str]); 3] = [
        ("йцукенгшщзхъ", &["KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyY", "KeyU", "KeyI", "KeyO", "KeyP", "BracketLeft", "BracketRight"]),
        ("фывапролджэ", &["KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyH", "KeyJ", "KeyK", "KeyL", "Semicolon", "Quote"]),
        ("ячсмитьбю", &["KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "KeyN", "KeyM", "Comma", "Period"]),
    ];
    for (letters, codes) in ru_rows {
        assert_eq!(letters.chars().count(), codes.len());
        for (c, code) in letters.chars().zip(codes) {
            let upper = c.to_uppercase().next().unwrap();
            assert_eq!((RU.character(code, false), RU.character(code, true)), (Some(c), Some(upper)), "{code}");
        }
    }
    for (shifted, n) in "!\"№;%:?*()".chars().zip("1234567890".chars()) {
        assert_eq!(RU.character(&format!("Digit{n}"), true), Some(shifted), "Digit{n}");
    }
    assert_eq!((RU.character("Slash", false), RU.character("Slash", true)), (Some('.'), Some(',')));
    assert_eq!((RU.character("Backslash", false), RU.character("Backslash", true)), (Some('\\'), Some('/')));
}

#[test]
fn special_keys_carry_chromes_fields() {
    let fields = |k: SpecialKey| (k.code, k.key, k.key_code, k.location);
    assert_eq!(fields(BACKSPACE), ("Backspace", "Backspace", 8, 0));
    assert_eq!(fields(ENTER), ("Enter", "Enter", 13, 0));
    assert_eq!(fields(SHIFT_LEFT), ("ShiftLeft", "Shift", 16, 1));
    assert_eq!(fields(SHIFT_RIGHT), ("ShiftRight", "Shift", 16, 2));
}

#[test]
fn tables_name_real_keys_once() {
    for layout in [&EN_US, &RU] {
        let codes: Vec<&str> = layout.keys.iter().map(|k| k.0).collect();
        assert_eq!(codes.iter().collect::<HashSet<_>>().len(), codes.len(), "{}: a key twice", layout.id);
        assert!(codes.iter().all(|c| physical(c).is_some()), "{}: unknown code", layout.id);
    }
    assert_eq!(KEYS.iter().map(|k| k.code).collect::<HashSet<_>>().len(), KEYS.len());
}

#[test]
fn key_codes_follow_chrome_on_macos() {
    let code = |layout: &ombra_humanize::keyboard::layout::Layout, c: char| {
        let k = layout.keystroke(c).unwrap();
        (k.key.code, k.shift, mac_key_code(c, k.key))
    };
    assert_eq!(code(&EN_US, 'a'), ("KeyA", false, 65));
    assert_eq!(code(&EN_US, 'T'), ("KeyT", true, 84));
    assert_eq!(code(&EN_US, '@'), ("Digit2", true, 50));
    assert_eq!(code(&EN_US, '"'), ("Quote", true, 222));
    assert_eq!(code(&EN_US, '.'), ("Period", false, 190));
    assert_eq!(code(&EN_US, ' '), ("Space", false, 32));
    assert_eq!(code(&RU, 'й'), ("KeyQ", false, 81));
    assert_eq!(code(&RU, 'Ж'), ("Semicolon", true, 186));
    assert_eq!(code(&RU, 'ё'), ("Backquote", false, 192));
    // macOS «Russian – PC» (decision D21, the K-01 reference): Shift+ё types a Latin Ë, and the
    // Cyrillic Ё has no key at all, so typing it goes through the picker.
    assert_eq!(code(&RU, '\u{00CB}'), ("Backquote", true, 192));
    assert!(!RU.contains('\u{0401}'));
    assert_eq!(code(&RU, '.'), ("Slash", false, 190), "ASCII by character, not by the physical key");
    assert_eq!(code(&RU, ','), ("Slash", true, 188));
    assert_eq!(code(&RU, '"'), ("Digit2", true, 50), "the digit row always reports its digit");
    assert_eq!(code(&RU, '№'), ("Digit3", true, 51));
    assert_eq!(code(&RU, '/'), ("Backslash", true, 191));
}

#[test]
fn neighbors_are_nearby_keys_of_the_layout() {
    let around_g: HashSet<&str> = EN_US.neighbors("KeyG").iter().map(|k| k.code).collect();
    for expected in ["KeyF", "KeyH", "KeyT", "KeyY", "KeyV", "KeyB"] {
        assert!(around_g.contains(expected), "{expected} next to G");
    }
    assert!(!around_g.contains("KeyG") && !around_g.contains("Space") && !around_g.contains("KeyA"));
    assert!(EN_US.neighbors("Backslash").iter().all(|k| k.code != "Backspace" && k.code != "Enter"), "keys outside the layout are no slip target");
    for k in KEYS.iter().filter(|k| EN_US.keys.iter().any(|e| e.0 == k.code) && k.row < 4) {
        assert!(!EN_US.neighbors(k.code).is_empty(), "{} has no neighbour", k.code);
    }
}

#[test]
fn hands_and_fingers_follow_touch_typing() {
    let rows: [(&[&str], f32); 4] = [
        (&["Backquote", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7", "Digit8", "Digit9", "Digit0", "Minus", "Equal"], 0.5),
        (&["KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyY", "KeyU", "KeyI", "KeyO", "KeyP", "BracketLeft", "BracketRight"], 2.0),
        (&["KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyH", "KeyJ", "KeyK", "KeyL", "Semicolon", "Quote"], 2.25),
        (&["KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "KeyN", "KeyM", "Comma", "Period", "Slash"], 2.75),
    ];
    // The ANSI stagger: one key width apart, each row shifted.
    for (row, (codes, start)) in rows.iter().enumerate() {
        for (i, code) in codes.iter().enumerate() {
            let k = physical(code).unwrap();
            assert_eq!((usize::from(k.row), k.x), (row, start + i as f32), "{code}");
        }
    }
    let left = ["Backquote", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB"];
    for k in KEYS.iter().filter(|k| k.row < 4) {
        assert_eq!(k.hand == Hand::Left, left.contains(&k.code), "{}", k.code);
    }
    assert_eq!(physical("Space").unwrap().hand, Hand::Thumb);
    // Letter rows: pinky, ring, middle, index, index | index, index, middle, ring, pinky, then pinky.
    let fingers = [Finger::Pinky, Finger::Ring, Finger::Middle, Finger::Index, Finger::Index, Finger::Index, Finger::Index, Finger::Middle, Finger::Ring, Finger::Pinky];
    for (codes, _) in &rows[1..] {
        for (i, code) in codes.iter().enumerate() {
            assert_eq!(physical(code).unwrap().finger, *fingers.get(i).unwrap_or(&Finger::Pinky), "{code}");
        }
    }
}

#[test]
fn languages_pick_their_layouts() {
    let ids = |lang: &str| layouts_for_language(lang).iter().map(|l| l.id).collect::<Vec<_>>();
    assert_eq!(ids("ru-RU"), ["ru", "en-US"]);
    assert_eq!(ids("ru"), ["ru", "en-US"]);
    for language in [" ru-RU", "ru;q=0.9", "RU", "ru_RU", "ru-RU,ru;q=0.9,en-US;q=0.8"] {
        assert_eq!(ids(language), ["ru", "en-US"], "{language:?}");
    }
    assert_eq!(ids("en-US"), ["en-US"]);
    assert_eq!(ids("de-DE"), ["en-US"], "no table yet: Latin through en-US");
    assert_eq!(ids("uk-UA"), ["en-US"], "no table yet");
    assert_eq!(ids(""), ["en-US"]);
}

#[test]
fn digraph_lists_have_forty_typeable_pairs() {
    for (id, layout) in [("en-US", &EN_US), ("ru", &RU)] {
        let list = top_digraphs(id);
        assert_eq!(list.len(), 40);
        assert_eq!(list.iter().collect::<HashSet<_>>().len(), 40);
        assert!(list.iter().all(|d| d.chars().count() == 2 && d.chars().all(|c| layout.contains(c))));
    }
    assert_eq!(digraph_rank("en-US", 'T', 'h'), Some(0));
    assert_eq!(digraph_rank("ru", 'Т', 'ь'), Some(0));
    assert_eq!(digraph_rank("ru", 'с', 'Т'), Some(2));
    assert_eq!(digraph_rank("en-US", 'q', 'z'), None);
    assert!(top_digraphs("de").is_empty());
    // The order assigns the persona's signature multipliers (Persona::digraph_multipliers is
    // positional): reordering changes every persona's handwriting, so it needs GENERATOR_VERSION.
    assert_eq!(fnv1a(&top_digraphs("en-US").join(" ")), 0x229aba4e320b938c);
    assert_eq!(fnv1a(&top_digraphs("ru").join(" ")), 0xe022d1a77f050950);
}
