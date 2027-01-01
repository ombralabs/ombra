//! What the module tells the browser's sessions (captcha spec 5.2, plan decisions E1-4, E1-5).

use crate::geetest::{Board, Slide};
use crate::signatures::Point;
use serde::{Deserialize, Serialize};

/// A box in the page's CSS px (plan E1-9).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn area(&self) -> f64 {
        self.width.max(0.0) * self.height.max(0.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    /// The vendor's frame is there, the widget is not drawn yet: a click now is lost.
    Loading,
    /// The widget is drawn at its click point.
    Ready,
    /// A task shows.
    Challenge,
    /// Checked, or the response field is filled.
    Solved,
    /// Was solved, is not any more.
    Expired,
    /// The vendor refuses: "try again later", a DoS screen.
    Blocked,
    /// An invisible check (reCAPTCHA v3, invisible v2 or Turnstile without a task).
    Invisible,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptchaInfo {
    pub id: u32,
    pub frame_id: String,
    pub vendor: String,
    pub variant: String,
    pub task_type: String,
    pub state: State,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbox: Option<Rect>,
    /// Where a person clicks the widget, in the widget frame's coordinates.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub click: Option<Point>,
    /// The widget is drawn now (the last probe saw it): an expired pass is clicked again only then.
    pub ready: bool,
    pub rounds: u32,
    pub rejections: u32,
    pub suspected_hard_mode: bool,
    /// GeeTest: its task of the current kind is served (plan E4d2) — v4: its /load of a task kind; v3: its slide
    /// get.php or refresh.php, or its click get.php, since the widget's session began — of the kind it names now (Codex's
    /// re-check, A1: v3's ajax.php naming the slider after a click task, false until its slide get.php) — for the slider,
    /// a task the module can play (the final review: its slide task kept; v3's so 1 or xpos ≠ 0 none). False before
    /// that, after a v3 session's reset, and for every other vendor. A change of it is a captchaStateChanged of its own.
    pub task_served: bool,
    /// The challenge frame tied to the widget (plan E2b: where the grid is played); not on the wire.
    #[serde(skip)]
    pub challenge: Option<String>,
    /// The challenge frame's document: a number of its own for each one the frame commits (plan E2b: a new document
    /// is a new play of the grid); not on the wire.
    #[serde(skip)]
    pub challenge_document: u32,
    /// GeeTest v4's board as its /load served it (plan E4c-2: match, winlinze) — for a lone widget of its version only
    /// (C165) —; the solver plays it. Not on the wire: the board's values stay in the browser.
    #[serde(skip)]
    pub board: Option<Board>,
    /// GeeTest's slide task as its answers served it (plan E4d-2: v4 /load's, v3 get.php's piece row) — for a lone
    /// widget of its version in the main frame —; the solver plays it. Not on the wire.
    #[serde(skip)]
    pub slide: Option<Slide>,
    /// A container's element in the main frame's document (Codex review C3): (the document's number in the tab, the
    /// element's id in it) — the same widget hidden and shown again, whatever its captcha's id; the solver counts a
    /// widget's drags and captures by it. Not on the wire.
    #[serde(skip)]
    pub element: Option<(u64, u64)>,
}

/// The browser adds targetId and pageUrl (and the diagnosis to blocked, hardMode and failed) before sending.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "event", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Event {
    CaptchaDetected { captcha: CaptchaInfo },
    CaptchaStateChanged { captcha: CaptchaInfo, previous_state: State },
    CaptchaInvisible { captcha: CaptchaInfo },
    CaptchaBlocked { frame_id: String, vendor: String, reason: String },
    CaptchaHardMode { captcha: CaptchaInfo },
    CaptchaGone { captcha: CaptchaInfo },
    /// A strategy of the module began on an attempt (plans E2-11, E2b, E4c, E4d): behavioral — the attempt's click, the
    /// first one at the start of a series —, local-model — the attempt's grid, played by the model —, board — GeeTest's
    /// board, played by the rule —, slide — GeeTest's slider, its gap found in a look at the picture and the handle
    /// dragged there (a board or a slider shown without a click starts a series of its own: bind).
    CaptchaSolving { captcha: CaptchaInfo, strategy: String, attempt: u32 },
    /// The captcha became solved within the series' budget; `strategy` is the one the pass came under.
    CaptchaSolved { captcha: CaptchaInfo, duration_ms: u64, attempts: u32, rounds: u32, strategy: String },
    /// The series ended without a pass: `reason` is budget, attempts, unsupported-task, model-unavailable, blocked or
    /// gone; `strategies` the ones it tried.
    CaptchaFailed { captcha: CaptchaInfo, attempts: u32, strategies: Vec<String>, duration_ms: u64, reason: String },
}
