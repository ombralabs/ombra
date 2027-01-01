use ombra_captcha::policy::Policy;
use serde_json::{json, Value};

fn value(p: &Policy) -> Value {
    serde_json::from_str(&p.to_json()).unwrap()
}

#[test]
fn the_defaults_are_c23_and_the_plan() {
    assert_eq!(value(&Policy::default()), json!({"enabled": true, "types": null, "timeBudgetMs": 50000, "maxAttempts": 3,
        "allowLLM": false, "manualMode": false, "manualResumeMs": 3000}));
}

#[test]
fn a_partial_policy_takes_the_defaults_for_the_rest() {
    let p = Policy::parse(r#"{"maxAttempts": 5, "types": ["checkbox", "image-grid-3x3", "image-grid-9"]}"#).unwrap();
    assert_eq!(p.max_attempts, 5);
    assert_eq!(p.time_budget_ms, 50_000);
}

#[test]
fn a_bad_policy_is_an_error_that_names_the_field() {
    for (json, word) in [(r#"{"colour": 1}"#, "colour"), (r#"{"maxAttempts": "3"}"#, "maxAttempts"),
                         (r#"{"maxAttempts": 0}"#, "maxAttempts"), (r#"{"timeBudgetMs": 999}"#, "timeBudgetMs"),
                         (r#"{"timeBudgetMs": 600001}"#, "timeBudgetMs"), (r#"{"types": ["sudoku"]}"#, "sudoku"),
                         (r#"{"manualResumeMs": -1}"#, "manualResumeMs"), ("[]", "policy"), ("{", "policy")] {
        let err = Policy::parse(json).unwrap_err();
        assert!(err.contains(word), "{json}: {err}");
    }
}

#[test]
fn merge_changes_what_is_given_and_nothing_on_an_error() {
    let p = Policy::default();
    let q = p.merge(r#"{"enabled": false, "types": []}"#).unwrap();
    assert!(!q.enabled);
    assert_eq!(q.types, Some(vec![]));
    assert_eq!(q.max_attempts, 3);
    assert_eq!(q.merge(r#"{"types": null}"#).unwrap().types, None);
    assert!(q.merge(r#"{"enabled": true, "colour": 1}"#).is_err());
    assert!(q.merge(r#"{"enabled": true, "maxAttempts": 99}"#).is_err());
    assert!(!q.enabled, "the original stays as it was");
}

#[test]
fn grid_sizes_are_canonical_numbers() {
    for good in ["image-grid-9", "image-grid-16", "image-grid-256", "image-grid-3x3"] {
        assert!(Policy::parse(&format!(r#"{{"types": ["{good}"]}}"#)).is_ok(), "{good}");
    }
    for bad in ["image-grid-0", "image-grid-09", "image-grid-+9", "image-grid-", "image-grid-9a"] {
        assert!(Policy::parse(&format!(r#"{{"types": ["{bad}"]}}"#)).unwrap_err().contains(bad), "{bad}");
    }
}

#[test]
fn a_policy_round_trips_through_its_json() {
    let p = Policy::parse(r#"{"enabled": false, "types": ["checkbox"], "maxAttempts": 5, "allowLLM": true}"#).unwrap();
    assert_eq!(Policy::parse(&p.to_json()).unwrap(), p);
    assert_eq!(Policy::parse(&Policy::default().to_json()).unwrap(), Policy::default());
}

#[test]
fn types_are_capped_at_32_entries() {
    let list = |n: usize| json!({"types": vec!["checkbox"; n]}).to_string();
    assert!(Policy::parse(&list(32)).is_ok());
    assert!(Policy::parse(&list(33)).unwrap_err().starts_with("policy: types"));
}

#[test]
fn a_rejected_switch_policy_leaves_the_module_detecting_only() {
    // Owner, 2026-10-17 (C37 for the solving era): the defaults solve, so a launch switch the crate rejects is not
    // replaced by them but by enabled false over them; the error goes to the browser's log.
    for json in [r#"{"maxAttempts": 0}"#, r#"{"enabled": true, "colour": 1}"#, "{nope", "[]", ""] {
        let (p, err) = Policy::parse_switch(json);
        assert_eq!(p, Policy { enabled: false, ..Policy::default() }, "{json}");
        assert!(err.is_some_and(|e| e.starts_with("policy")), "{json}");
    }
    let (p, err) = Policy::parse_switch(r#"{"maxAttempts": 5}"#);
    assert_eq!((p, err), (Policy { max_attempts: 5, ..Policy::default() }, None));
}

#[test]
fn geetest_kinds_are_task_types() {
    let kinds = ["icon-click", "text-click", "text-order", "icon-grid-3x3", "icon-swap", "icon-gobang", "spatial"];
    let p = Policy::parse(&json!({"types": kinds}).to_string()).expect("GeeTest's kinds (plan E4a-3)");
    assert_eq!(p.types.unwrap(), kinds);
}
