//! The module's policy (captcha spec 5.1, decisions C12, C23; plan E1-12): what to solve and how long.

use serde::Serialize;

/// What the classifier names (plan E1-5); hCaptcha's grids carry their size: image-grid-9. GeeTest's kinds (plan
/// E4a-3): icon-click, text-click, text-order, icon-grid-3x3, icon-swap, icon-gobang, spatial.
pub const TASK_TYPES: &[&str] = &[
    "checkbox", "image-grid-3x3", "image-grid-4x4", "image-grid-4x2", "image-dynamic-3x3", "image-area", "audio",
    "text", "slider", "press-hold", "managed", "unknown", "icon-click", "text-click", "text-order", "icon-grid-3x3",
    "icon-swap", "icon-gobang", "spatial",
];

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Policy {
    /// False: detect and report only.
    pub enabled: bool,
    /// The task types to solve; None: every supported one; empty: none (detect only).
    pub types: Option<Vec<String>>,
    pub time_budget_ms: u32,
    pub max_attempts: u32,
    #[serde(rename = "allowLLM")]
    pub allow_llm: bool,
    pub manual_mode: bool,
    pub manual_resume_ms: u32,
}

impl Default for Policy {
    fn default() -> Self {
        Policy {
            enabled: true,
            types: None,
            time_budget_ms: 50_000, // C23
            max_attempts: 3,        // C23
            allow_llm: false,
            manual_mode: false,
            manual_resume_ms: 3_000, // prior
        }
    }
}

impl Policy {
    /// A whole policy from JSON: the fields given over the defaults.
    pub fn parse(json: &str) -> Result<Policy, String> {
        Policy::default().merge(json)
    }

    /// The launch switch's policy (C37, as the owner amended it on 2026-10-17 for the solving era): one the crate
    /// rejects leaves the module detecting only — `enabled` false over the defaults, which solve — and the error.
    pub fn parse_switch(json: &str) -> (Policy, Option<String>) {
        match Policy::parse(json) {
            Ok(p) => (p, None),
            Err(e) => (Policy { enabled: false, ..Policy::default() }, Some(e)),
        }
    }

    /// Lays a patch (an object over the fields) over this policy; the result is checked whole, and every
    /// error names its field.
    pub fn merge(&self, patch: &str) -> Result<Policy, String> {
        let patch: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(patch).map_err(|e| format!("policy: {e}"))?;
        let mut p = self.clone();
        for (key, value) in patch {
            p.set(&key, value)?;
        }
        p.validate()?;
        Ok(p)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("a policy serializes")
    }

    fn set(&mut self, key: &str, value: serde_json::Value) -> Result<(), String> {
        let bad = |e: serde_json::Error| format!("policy: {key}: {e}");
        match key {
            "enabled" => self.enabled = serde_json::from_value(value).map_err(bad)?,
            "types" => self.types = serde_json::from_value(value).map_err(bad)?,
            "timeBudgetMs" => self.time_budget_ms = serde_json::from_value(value).map_err(bad)?,
            "maxAttempts" => self.max_attempts = serde_json::from_value(value).map_err(bad)?,
            "allowLLM" => self.allow_llm = serde_json::from_value(value).map_err(bad)?,
            "manualMode" => self.manual_mode = serde_json::from_value(value).map_err(bad)?,
            "manualResumeMs" => self.manual_resume_ms = serde_json::from_value(value).map_err(bad)?,
            _ => return Err(format!("policy: unknown field `{key}`")),
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), String> {
        if !(1_000..=600_000).contains(&self.time_budget_ms) {
            return Err(format!("policy: timeBudgetMs {} is outside 1000..600000", self.time_budget_ms));
        }
        if !(1..=10).contains(&self.max_attempts) {
            return Err(format!("policy: maxAttempts {} is outside 1..10", self.max_attempts));
        }
        if self.manual_resume_ms > 600_000 {
            return Err(format!("policy: manualResumeMs {} is outside 0..600000", self.manual_resume_ms));
        }
        // A huge list would overflow the launch command line (E2BIG) on every later start.
        if self.types.as_ref().is_some_and(|t| t.len() > 32) {
            return Err("policy: types: more than 32 entries".to_string());
        }
        for t in self.types.iter().flatten() {
            // hCaptcha's grids carry their size as the classifier writes it: image-grid-9.
            let grid = t
                .strip_prefix("image-grid-")
                .is_some_and(|n| !n.is_empty() && !n.starts_with('0') && n.bytes().all(|b| b.is_ascii_digit()));
            if !grid && !TASK_TYPES.contains(&t.as_str()) {
                return Err(format!("policy: types: unknown task type `{t}`"));
            }
        }
        Ok(())
    }
}
