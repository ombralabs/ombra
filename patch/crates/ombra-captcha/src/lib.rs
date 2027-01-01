//! Ombra's captcha module (captcha spec 4.1): signatures as data, a detector fed with what the browser
//! observes in a tab, the policy and the solver of a tab's captchas. No I/O: the browser feeds observations,
//! runs the probes the detector asks for and the clicks the solver asks for; everything here is testable with
//! `cargo test` on recorded observations.

pub mod board;
pub mod bodies;
pub mod detector;
pub mod diagnosis;
pub mod event;
pub mod geetest;
pub mod grid;
pub mod nine;
pub mod policy;
pub mod probe;
pub mod signatures;
pub mod slide;
pub mod solver;
pub mod update;
pub mod word;

pub use detector::{Detector, Observation, ProbeRequest, ProbeRole};
pub use event::{CaptchaInfo, Event, Rect, State};
pub use policy::Policy;
pub use signatures::{builtin, Pack};
pub use solver::{Click, Solver, Step};
