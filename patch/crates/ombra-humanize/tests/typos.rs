//! Typo kinds and what each slip types (spec 6.3).

use ombra_humanize::keyboard::layout::{EN_US, RU};
use ombra_humanize::keyboard::typos::{corrupt, typo_kind, TypoKind};
use ombra_humanize::rng::Rng;

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

#[test]
fn kinds_follow_the_spec_shares() {
    let mut rng = Rng::new(1);
    let mut counts = [0usize; 4];
    for _ in 0..100_000 {
        counts[typo_kind(&mut rng) as usize] += 1;
    }
    for (count, share) in counts.iter().zip([0.60, 0.15, 0.15, 0.10]) {
        assert!((*count as f64 / 100_000.0 - share).abs() < 0.01, "{counts:?}");
    }
}

#[test]
fn each_slip_types_what_a_finger_would() {
    let mut rng = Rng::new(2);
    let window = chars("hello");
    let near_h: Vec<char> = EN_US.neighbors("KeyH").iter().map(|k| EN_US.character(k.code, false).unwrap()).collect();
    for _ in 0..50 {
        let (wrong, right) = corrupt(TypoKind::Adjacent, &window, 0, &EN_US, &mut rng).unwrap();
        assert_eq!(right, ['h']);
        assert!(wrong.len() == 1 && near_h.contains(&wrong[0]), "{wrong:?}");
    }
    let mut check = |kind, noticed, wrong: &str, right: &str| {
        assert_eq!(corrupt(kind, &window, noticed, &EN_US, &mut rng).unwrap(), (chars(wrong), chars(right)), "{kind:?} {noticed}");
    };
    check(TypoKind::Omission, 0, "e", "he"); // a skip shows with the next character
    check(TypoKind::Omission, 2, "el", "hel");
    check(TypoKind::Double, 0, "hh", "h");
    check(TypoKind::Double, 2, "hhel", "hel");
    check(TypoKind::Transposition, 0, "eh", "he");
    check(TypoKind::Transposition, 1, "ehl", "hel");
    check(TypoKind::Double, 9, "hhello", "hello"); // noticed at the latest by the window's end
}

#[test]
fn slips_that_cannot_happen_become_adjacent_keys() {
    let mut rng = Rng::new(3);
    let (wrong, right) = corrupt(TypoKind::Transposition, &chars("llo"), 0, &EN_US, &mut rng).unwrap();
    assert_eq!(right, ['l']);
    assert!(wrong.len() == 1 && wrong[0] != 'l');
    let (wrong, right) = corrupt(TypoKind::Omission, &chars("h"), 0, &EN_US, &mut rng).unwrap();
    assert_eq!((wrong.len(), right), (1, vec!['h']));
    assert!(corrupt(TypoKind::Adjacent, &[], 0, &EN_US, &mut rng).is_none());
}

#[test]
fn a_slip_keeps_the_shift_and_the_layout() {
    let mut rng = Rng::new(4);
    for _ in 0..50 {
        let (wrong, _) = corrupt(TypoKind::Adjacent, &chars("Hi"), 0, &EN_US, &mut rng).unwrap();
        assert!(wrong[0].is_ascii_uppercase(), "{wrong:?}");
        let (wrong, _) = corrupt(TypoKind::Adjacent, &chars("ж"), 0, &RU, &mut rng).unwrap();
        assert!(RU.contains(wrong[0]) && wrong[0] != 'ж', "{wrong:?}");
    }
}
