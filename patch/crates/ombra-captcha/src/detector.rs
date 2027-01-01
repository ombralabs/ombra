//! The detector (captcha spec 4.3): what the browser observes in a tab — frames, the main frame's
//! response, the answers of probes, the bodies of GeeTest's responses — in; the tab's captchas and their events out
//! (plan E1-4..E1-16, E4a).

use crate::event::{CaptchaInfo, Event, Rect, State};
use crate::geetest::{self, Board, Endpoint, Picture, Slide, Version};
use crate::probe::{self, ChallengeResult, ContainerSeen, FrameSeen, HostResult, TokenSeen, WidgetResult, SRC_CAP};
use crate::signatures::{HeaderRule, Pack, Point, Role};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Rounds of one challenge without a pass after which the exit is suspected worn (C24, E1-6; S2: a worn exit
/// got 10-19 rounds a session and almost no acceptances). A prior: stage 2 calibrates it.
pub const HARD_MODE_ROUNDS: u32 = 6;
/// The main frame is probed every tick this long after a navigation (E1-8) ...
pub const HOST_WINDOW_MS: u64 = 20_000;
/// ... then this often while it shows no captcha; a site frame this often too. A host with a captcha (its
/// challenge's visibility, its response fields) is probed every tick, wherever it is.
pub const HOST_EVERY_MS: u64 = 2_000;
/// Site frames (no vendor's) probed as hosts, the first by arrival (Review Focus 3, 5).
pub const MAX_SITE_HOSTS: usize = 16;
/// A widget frame smaller than this (px²) after INVISIBLE_GRACE_MS is an invisible check.
pub const MIN_VISIBLE_AREA: f64 = 100.0;
pub const INVISIBLE_GRACE_MS: u64 = 3_000;
/// Captchas tracked in one tab: a page that makes more gets the first ones (Review Focus 3).
pub const MAX_CAPTCHAS: usize = 32;

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Observation {
    Frame {
        frame: String,
        #[serde(default)]
        parent: Option<String>,
        url: String,
        #[serde(default)]
        main: bool,
        #[serde(default)]
        bbox: Option<Rect>,
        /// A document committed in the frame: a new one each time, even at the same URL. False: the frame's
        /// box moved or its URL changed within the same document.
        #[serde(default)]
        committed: bool,
    },
    FrameGone { frame: String },
    /// The primary main frame committed a new document.
    Navigation {
        frame: String,
        url: String,
        status: u16,
        #[serde(default)]
        headers: HashMap<String, String>,
        /// A page kept aside — the back-forward cache, a prerender — made the tab's (plan E4d, task 3): its pixels as
        /// they were, GeeTest's answers to it never seen — its slide chains start broken (Slide.index 0).
        #[serde(default)]
        activation: bool,
    },
    /// A probe's answer. The browser delivers only answers from the frame's current document (E1-16):
    /// one from a document that is gone never reaches the detector.
    Probe { frame: String, role: ProbeRole, result: serde_json::Value },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProbeRole {
    Host,
    Widget,
    Challenge,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProbeRequest {
    pub frame: String,
    pub role: ProbeRole,
    pub script: String,
}

struct FrameRec {
    url: String,
    /// A vendor's frame: never probed as a host.
    vendor: bool,
    /// Arrival order: the first MAX_SITE_HOSTS site frames are hosts.
    order: u64,
}

struct Captcha {
    id: u32,
    vendor: usize,
    rule: Option<usize>,
    widget: Option<String>,
    challenge: Option<String>,
    challenge_rule: Option<usize>,
    /// The challenge frame's document: the id of the record its commit made (every new document makes one).
    challenge_document: u32,
    host: Option<String>,
    /// The page itself is the challenge.
    page: bool,
    /// Drawn into the host page: a container element, its id in the host's document (E1-15).
    container: bool,
    instance: Option<u64>,
    /// A container of the main frame: its document's number (Detector::document) — with `instance`, its element in the
    /// tab (CaptchaInfo.element, Codex review C3).
    document: Option<u64>,
    variant: String,
    /// The widget's own task; `task` is the visible challenge's task, else this.
    base_task: String,
    task: String,
    invisible_variant: bool,
    created: u64,
    bbox: Option<Rect>,
    click: Option<Point>,
    ready: bool,
    checked: bool,
    token: bool,
    challenge_visible: bool,
    blocked: bool,
    was_solved: bool,
    rounds: u32,
    rejections: u32,
    /// The round key of the challenge's last probe (task, prompt, picture) and the last one counted (E1-14).
    key: String,
    counted: String,
    /// The task the challenge frame shows; it becomes the captcha's task while the frame is visible.
    seen_task: Option<String>,
    /// The kind a container's markup shows (its rule's `tasks`, plan E4a-4).
    marked_task: Option<String>,
    /// GeeTest's own pass by its /verify, until the document's next /load (plan E4a-5).
    passed: bool,
    /// GeeTest v4's board of the document's last /load (plan E4c-2), for a lone widget of its version.
    board: Option<Board>,
    /// GeeTest's slide task of the document's last /load or slide get.php (plan E4d-2), for a lone widget of its version.
    slide: Option<Slide>,
    /// GeeTest's task of the current kind served (plan E4d2; CaptchaInfo.task_served).
    task_served: bool,
    /// A GeeTest container hidden at GeeTest's pass of its lot — or at v3's forbidden of its task (Codex plan review
    /// 10) —, kept one observation more (plan E4c2-3).
    leaving: bool,
    rejecting: bool,
    hard_mode: bool,
    /// None: nothing sent yet; Some(false): sent as an invisible check; Some(true): sent as a visible captcha.
    announced: Option<bool>,
    /// The state, task and taskServed last sent (plan E4d2, I2: GeeTest's task served is a change).
    last: (State, String, bool),
    blocked_reported: bool,
}

impl Captcha {
    fn new(id: u32, vendor: usize, now: u64, task: &str) -> Self {
        Captcha {
            id, vendor, rule: None, widget: None, challenge: None, challenge_rule: None, challenge_document: 0,
            host: None, page: false, container: false, instance: None, document: None, variant: String::new(), base_task: task.into(),
            task: task.into(),
            invisible_variant: false, created: now, bbox: None, click: None, ready: false, checked: false,
            token: false, challenge_visible: false, blocked: false, was_solved: false, rounds: 0, rejections: 0,
            key: String::new(), counted: String::new(), seen_task: None, marked_task: None, passed: false, board: None,
            slide: None, task_served: false, leaving: false, rejecting: false, hard_mode: false,
            announced: None, last: (State::Loading, String::new(), false), blocked_reported: false,
        }
    }

    /// A challenge frame not (yet) tied to its widget.
    fn orphan(&self) -> bool {
        self.widget.is_none() && self.challenge.is_some() && !self.container && !self.page
    }

    /// Some(true): an invisible check; Some(false): a visible captcha; None: not decided yet.
    fn hidden(&self, now: u64) -> Option<bool> {
        if self.challenge_visible || self.page {
            return Some(false);
        }
        if self.orphan() {
            return None; // a hidden challenge frame alone is no captcha: its widget tells
        }
        if self.invisible_variant {
            return Some(true);
        }
        if !self.bbox.is_some_and(|b| b.area() < MIN_VISIBLE_AREA) {
            return Some(false);
        }
        (now >= self.created + INVISIBLE_GRACE_MS).then_some(true)
    }

    fn frame_id(&self) -> String {
        self.widget.clone().or_else(|| self.challenge.clone()).or_else(|| self.host.clone()).unwrap_or_default()
    }

    fn info(&self, pack: &Pack, state: State) -> CaptchaInfo {
        CaptchaInfo {
            id: self.id,
            frame_id: self.frame_id(),
            vendor: pack.vendors[self.vendor].id.clone(),
            variant: self.variant.clone(),
            task_type: self.task.clone(),
            state,
            bbox: self.bbox,
            click: self.click,
            ready: self.ready,
            rounds: self.rounds,
            rejections: self.rejections,
            suspected_hard_mode: self.hard_mode,
            task_served: self.task_served,
            challenge: self.challenge.clone(),
            challenge_document: self.challenge_document,
            board: self.board.clone(),
            slide: self.slide.clone(),
            element: self.document.zip(self.instance),
        }
    }

    fn state(&mut self, now: u64) -> State {
        if self.blocked {
            State::Blocked
        } else if self.checked || self.token || self.passed {
            self.was_solved = true;
            State::Solved
        } else if self.challenge_visible || self.page {
            State::Challenge
        } else if self.was_solved {
            State::Expired
        } else if self.hidden(now) == Some(true) {
            State::Invisible
        } else if self.ready {
            State::Ready
        } else {
            State::Loading
        }
    }

    /// A container's markup as its host's probe read it (plan E4a-5): the task open, passed, the kind it shows.
    fn marked(&mut self, seen: &ContainerSeen) {
        self.challenge_visible = seen.challenge;
        self.checked = seen.solved;
        self.marked_task = seen.task.clone();
    }

    /// A container's button as its host's probe read it (plan E4b): ready while it shows — a rule without one is ready
    /// once drawn —, and where a person clicks it, in the main frame only: the browser aims at no other frame's CSS px.
    fn aimed(&mut self, has_button: bool, button: Option<Rect>, main: bool) {
        self.ready = !has_button || button.is_some();
        self.click = button.filter(|_| main).map(aim);
    }
}

/// Where a person clicks a container's button (plan E4b): its vertical middle, 30 % in from the left and never within
/// 40 px of the right edge — GeeTest's logo link sits at width − 36…−16 (v4) and −33…−13 (v3) —; a button narrower
/// than 80 px at its middle (final review: the hand's spread stays inside it). The persona's hand aims within 3 px of
/// it (ombra-humanize's ClickOptions), as at a frame rule's fixed point.
fn aim(r: Rect) -> Point {
    let x = if r.width < 80.0 { r.width / 2.0 } else { (r.width * 3.0 / 10.0).min(r.width - 40.0) };
    Point { x: r.x + x, y: r.y + r.height / 2.0 }
}

/// The last v4 /load of a document (plan E4a-5): none seen, kind ai (no task: its /verify answers before any input, the
/// widget passes only on its button), a task.
#[derive(Default, PartialEq)]
enum Load {
    #[default]
    Unseen,
    Ai,
    Task,
}

/// What the GeeTest responses of a frame's document told for one version (plan E4a-5, E4a-7).
#[derive(Default)]
struct Gee {
    kind: Option<String>,
    load: Load,
    /// The last /load's lot: the challenge a /verify must answer to count.
    lot: Option<String>,
    passed: bool,
    rounds: u32,
    rejections: u32,
    /// The last /load's board (plan E4c-2): a /load of another kind, or one whose `ques` is no board, clears it.
    board: Option<Board>,
    /// The last slide task (plan E4d-2): v4's /load, v3's slide get.php or refresh.php; any other /load or v3 task
    /// answer clears it, v3's forbidden kills it.
    slide: Option<Slide>,
    /// v3: the widget's `so`, its slide get.php's — a refresh.php inherits it (Codex plan review 2); a task is played
    /// only under Some(0): none seen, none named, or another — handed off.
    so: Option<u64>,
    /// v3: the challenge of the last slide task — an ajax.php verdict counts for it only when it asks about that
    /// challenge whole (Codex plan review 3, review C2: get.php and refresh.php answer the session's with two characters
    /// of their own, and slide.7.9.3's ajax.php asks about the last one whole); in memory only.
    challenge: Option<String>,
    /// The bodies of the slide task's pictures — or of the icon task's (plan 4д-3б) — as the browser copied them (plan
    /// E4d2; Detector::picture): kept for the task they were of while it lasts — its pass, the next /load, a GeeTest
    /// answer missed, the series' end (series_ended), the tab's budget or the document's drop them for good
    /// (drop_bodies); a later task takes none of them.
    bodies: Option<Kept>,
    /// The last slide or icon task whose bodies went (Codex's re-check, A3): none of its serial, or an older one, is
    /// kept again — serials only grow, a new task's is past it.
    spent: u32,
    /// The kind GeeTest served a task of (plan E4d2; Codex's re-check, A1: CaptchaInfo.task_served only while it is
    /// `kind`): v4's /load of a task kind; v3's slide get.php or refresh.php, or its click get.php, since the session
    /// began.
    served: Option<String>,
}

impl Gee {
    /// The slide or icon task's bodies go for good (Codex's re-check, A3): those kept, and any of its serial or older
    /// later — the board's serial too (Codex design review 6: an icon task's, even with none kept yet).
    fn drop_bodies(&mut self) {
        let kept = self.bodies.take().map(|k| k.serial);
        let tasks = self.slide.as_ref().map(|t| t.serial).into_iter().chain(self.board.as_ref().map(|b| b.serial));
        self.spent = kept.into_iter().chain(tasks).fold(self.spent, u32::max);
    }
}

/// A v4 task's picture bodies (plans E4d2, 4д-3б): of task `serial` — a slide's bg and slice, or an icon's picture
/// (`icon` 0) and its prompt's glyphs (1-3, in the prompt's order) — as served; `stamp`: when first kept, for the
/// tab's budget (PICTURE_BUDGET: the oldest go first).
#[derive(Default)]
struct Kept {
    serial: u32,
    stamp: u64,
    bg: Option<Vec<u8>>,
    slice: Option<Vec<u8>>,
    icon: [Option<Vec<u8>>; 4],
}

impl Kept {
    fn bytes(&self) -> usize {
        [&self.bg, &self.slice].into_iter().chain(&self.icon).flatten().map(Vec::len).sum()
    }
}

/// The picture bodies a tab's detector keeps at most, all its frames together (plan E4d2): past it, the oldest task's
/// go first. Two bodies are ≈ 150 KB (recon: bg ≤ 137 KB, slice ≈ 8-12 KB); each copy is 256 KiB at most (the glue):
/// an icon task's four bodies (plan 4д-3б) 1 MiB at most, within it.
pub const PICTURE_BUDGET: usize = 2 << 20;

/// The GeeTest version of a container rule's variant (data/signatures.json).
fn gee_version(variant: &str) -> Option<Version> {
    match variant {
        "v4" => Some(Version::V4),
        "v3" => Some(Version::V3),
        _ => None,
    }
}

fn header_matches(rule: &Option<HeaderRule>, headers: &HashMap<String, String>) -> bool {
    rule.as_ref().map_or(true, |h| headers.get(&h.name).is_some_and(|v| h.matches(v)))
}

/// The host's iframe element `src` is the frame's URL (cut at SRC_CAP like the probe cuts it).
fn same_frame(src: &str, url: &str) -> bool {
    let n = url.len().min(SRC_CAP);
    src.len() == n && url.starts_with(src)
}

/// The debug log's copy of an observation (C213, plan E4c2-4): the same JSON with every URL in it — a frame's or a
/// navigation's `url`, the host probe's `scripts`, its frames' `src` and its fields' widget `frame` — cut at its first
/// `?` or `#` (a page script's query carries GeeTest's lot and captcha_id); empty for no JSON. The detector reads the
/// observation whole: rules match whole URLs (reCAPTCHA's `render=`).
pub fn obs_line(observation: &str) -> String {
    fn bare(url: Option<&mut serde_json::Value>) {
        if let Some(serde_json::Value::String(u)) = url {
            if let Some(i) = u.find(['?', '#']) {
                u.truncate(i);
            }
        }
    }
    let Ok(mut v) = serde_json::from_str::<serde_json::Value>(observation) else { return String::new() };
    bare(v.get_mut("url"));
    if let Some(r) = v.get_mut("result") {
        for s in r.get_mut("scripts").and_then(|s| s.as_array_mut()).into_iter().flatten() {
            bare(Some(s));
        }
        for (list, key) in [("frames", "src"), ("tokens", "frame")] {
            for e in r.get_mut(list).and_then(|l| l.as_array_mut()).into_iter().flatten() {
                bare(e.get_mut(key));
            }
        }
    }
    v.to_string()
}

pub struct Detector {
    pack: Arc<Pack>,
    /// Takes the pack in force (signatures::current) at each primary navigation; `new` keeps the one it was given.
    follow: bool,
    main: Option<String>,
    /// The main frame's document: a number of its own for each primary navigation (Codex review C3: the probe's element
    /// ids are a document's).
    document: u64,
    nav_at: u64,
    block_candidates: Vec<usize>,
    block_done: bool,
    frames: HashMap<String, FrameRec>,
    order: u64,
    /// Each host's iframes as its last probe saw them.
    hosts: HashMap<String, Vec<FrameSeen>>,
    /// Each host's scripts; a host is in here once its first probe answered (E1-8, Review Focus 5).
    scripts: HashMap<String, Vec<String>>,
    host_probed_at: HashMap<String, u64>,
    /// GeeTest's responses per host frame and version, for the frame's document (plan E4a-7): a response can come before
    /// the probe sees the widget.
    // ponytail: two widgets of one version in one document share it; a per-widget tie when a page with two shows up.
    geetest: HashMap<(String, Version), Gee>,
    /// (Host frame, version) whose latest probe showed more than one widget, or one not alone in its rule: responses
    /// name no widget, so none is kept for it until a probe shows a single one (plan E4a).
    gee_ambiguous: HashSet<(String, Version)>,
    /// The slide pictures each host frame's document got per version (addendum at the review cap: Slide.index): every
    /// one, kept as a task or not — under another `so`, a row out of range, two widgets of the version; dropped with
    /// the document only, never with the Gee's ambiguity.
    slide_loads: HashMap<(String, Version), u32>,
    /// The host frames whose document got a GeeTest answer the browser could not copy (response_missed), and whether
    /// the main frame's document is a page kept aside made the tab's (Observation::Navigation's `activation`): their
    /// slide chains are broken — every slide task of index 0 — until the frame's next document (plan E4d, task 3).
    missed: HashSet<String>,
    activated: bool,
    /// GeeTest boards and slide tasks kept so far (plans E4c-2, E4d-2): each gets the next serial, whatever its frame or
    /// document.
    boards: u32,
    /// The picture bodies kept so far (plan E4d2): Kept.stamp.
    stamp: u64,
    captchas: Vec<Captcha>,
    next_id: u32,
}

impl Detector {
    pub fn new(pack: Arc<Pack>) -> Self {
        Detector {
            pack, follow: false, main: None, document: 0, nav_at: 0, block_candidates: Vec::new(), block_done: false, frames: HashMap::new(),
            order: 0, hosts: HashMap::new(), scripts: HashMap::new(), host_probed_at: HashMap::new(),
            geetest: HashMap::new(), gee_ambiguous: HashSet::new(), slide_loads: HashMap::new(), missed: HashSet::new(),
            activated: false, boards: 0, stamp: 0, captchas: Vec::new(), next_id: 1,
        }
    }

    pub fn builtin() -> Self {
        let mut d = Self::new(crate::signatures::current());
        d.follow = true;
        d
    }

    pub fn pack(&self) -> &Pack {
        &self.pack
    }

    fn next(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id - 1
    }

    pub fn observe(&mut self, now: u64, obs: Observation) -> Vec<Event> {
        let mut events = Vec::new();
        match obs {
            Observation::Navigation { frame, url, status, headers, activation } => {
                self.navigate(now, frame, &url, status, headers, &mut events);
                self.activated = activation;
            }
            Observation::Frame { frame, parent, url, main, bbox, committed } => {
                self.frame(now, frame, parent, url, main, bbox, committed, &mut events)
            }
            Observation::FrameGone { frame } => {
                self.end_frame(&frame, &mut events);
                self.frames.remove(&frame);
            }
            Observation::Probe { frame, role, result } => self.probed(now, &frame, role, result, &mut events),
        }
        self.adopt(&mut events);
        self.trim_orphans();
        self.reconcile(now, &mut events);
        events
    }

    fn gone_event(pack: &Pack, c: &Captcha, events: &mut Vec<Event>) {
        if c.announced.is_some() {
            events.push(Event::CaptchaGone { captcha: c.info(pack, c.last.0) });
        }
    }

    fn navigate(&mut self, now: u64, frame: String, url: &str, status: u16, headers: HashMap<String, String>,
                events: &mut Vec<Event>) {
        let pack = self.pack.clone();
        for c in self.captchas.drain(..) {
            Self::gone_event(&pack, &c, events);
        }
        if self.follow {
            self.pack = crate::signatures::current(); // a newly installed pack takes over here (E1b-6)
        }
        let pack = self.pack.clone();
        let headers: HashMap<String, String> = headers.into_iter().map(|(k, v)| (k.to_ascii_lowercase(), v)).collect();
        self.frames.clear();
        self.hosts.clear();
        self.scripts.clear();
        self.host_probed_at.clear();
        self.geetest.clear();
        self.gee_ambiguous.clear();
        self.slide_loads.clear();
        self.missed.clear();
        self.main = Some(frame.clone());
        self.document += 1;
        self.nav_at = now;
        self.block_done = false;
        self.frames.insert(frame.clone(), FrameRec { url: url.to_string(), vendor: false, order: 0 });
        for (v, vendor) in pack.vendors.iter().enumerate() {
            let Some(rule) = &vendor.challenge_page else { continue };
            if rule.status.contains(&status) && header_matches(&rule.header, &headers) {
                let mut c = Captcha::new(self.next(), v, now, &rule.task);
                c.page = true;
                c.host = Some(frame.clone());
                c.variant = rule.variant.clone();
                self.captchas.push(c);
            }
        }
        // A vendor's own page in the main frame (DataDome's captcha page opened at the top).
        if let Some((v, f)) = pack.frame(url) {
            if !self.captchas.iter().any(|c| c.vendor == v) {
                let rule = &pack.vendors[v].frames[f];
                let mut c = Captcha::new(self.next(), v, now, &rule.task);
                c.page = true;
                c.host = Some(frame.clone());
                c.variant = rule.default_variant.clone();
                self.captchas.push(c);
            }
        }
        self.block_candidates = pack
            .blocks
            .iter()
            .enumerate()
            .filter(|(_, b)| b.status.contains(&status) && header_matches(&b.header, &headers))
            .map(|(i, _)| i)
            .collect();
    }

    fn has_script(&self, vendor: usize, id: &str, host: Option<&str>) -> bool {
        let Some(scripts) = host.and_then(|h| self.scripts.get(h)) else { return false };
        self.pack.vendors[vendor].scripts.iter().filter(|s| s.id == id).any(|s| scripts.iter().any(|src| s.url.matches(src)))
    }

    fn variant_of(&self, vendor: usize, rule: usize, url: &str, host: Option<&str>) -> (String, bool) {
        let f = &self.pack.vendors[vendor].frames[rule];
        f.variants
            .iter()
            .find(|v| v.url.matches(url) && v.script.as_deref().map_or(true, |s| self.has_script(vendor, s, host)))
            .map_or((f.default_variant.clone(), false), |v| (v.variant.clone(), v.invisible))
    }

    #[allow(clippy::too_many_arguments)]
    fn frame(&mut self, now: u64, frame: String, parent: Option<String>, url: String, main: bool, bbox: Option<Rect>,
             committed: bool, events: &mut Vec<Event>) {
        for c in self.captchas.iter_mut().filter(|c| c.widget.as_deref() == Some(frame.as_str())) {
            if bbox.is_some() {
                c.bbox = bbox;
            }
        }
        if main {
            if self.main.is_none() {
                self.main = Some(frame.clone());
            }
            self.frames.entry(frame).or_insert(FrameRec { url, vendor: false, order: 0 });
            return;
        }
        let prev = self.frames.get(&frame).map(|f| f.order);
        if prev.is_some() && committed {
            // A new document in a known frame, even at the same URL: what the old one was ends (Review Focus 2).
            self.end_frame(&frame, events);
        }
        let matched = self.pack.frame(&url);
        let order = prev.unwrap_or_else(|| {
            self.order += 1;
            self.order
        });
        self.frames.insert(frame.clone(), FrameRec { url: url.clone(), vendor: matched.is_some(), order });
        if prev.is_some() && !committed {
            return; // the same document: its box or its URL within the document changed
        }
        let Some((v, f)) = matched else { return };
        let pack = self.pack.clone();
        let rule = &pack.vendors[v].frames[f];
        let host = parent.or_else(|| self.main.clone());
        if rule.role == Role::Challenge {
            // Its widget adopts it (adopt), in whichever order the two arrive.
            let mut c = Captcha::new(self.next(), v, now, &rule.task);
            c.host = host;
            c.challenge = Some(frame);
            c.challenge_rule = Some(f);
            c.challenge_document = c.id;
            c.variant = rule.default_variant.clone();
            c.invisible_variant = true;
            self.captchas.push(c);
            return;
        }
        let (variant, invisible) = self.variant_of(v, f, &url, host.as_deref());
        // A vendor drawn into the page around its widget frame (MTCaptcha) is one captcha: a container found first
        // becomes the widget's record and keeps its id (E1-15).
        if let Some(c) = self.captchas.iter_mut().find(|c| c.container && c.vendor == v && c.host == host) {
            c.container = false;
            c.instance = None;
            c.rule = Some(f);
            c.widget = Some(frame);
            c.variant = variant;
            c.invisible_variant = invisible;
            c.base_task = rule.task.clone();
            c.click = rule.click;
            c.bbox = bbox.or(c.bbox);
            c.ready = rule.widget.is_none();
            return;
        }
        if self.full() {
            return;
        }
        let mut c = Captcha::new(self.next(), v, now, &rule.task);
        c.host = host;
        c.rule = Some(f);
        c.widget = Some(frame);
        c.variant = variant;
        c.invisible_variant = invisible;
        c.click = rule.click;
        c.bbox = bbox;
        c.ready = rule.widget.is_none();
        self.captchas.push(c);
    }

    /// MAX_CAPTCHAS captchas tracked: the announced ones and the widgets (challenge frames still waiting for their
    /// widget unannounced aside: see trim_orphans).
    fn full(&self) -> bool {
        self.captchas.iter().filter(|c| !c.orphan() || c.announced.is_some()).count() >= MAX_CAPTCHAS
    }

    /// Challenge frames waiting for their widget beyond MAX_CAPTCHAS: the oldest not yet announced go. A
    /// challenge frame always gets in first, so one of a tracked captcha joins it (adopt) whatever waits.
    fn trim_orphans(&mut self) {
        while self.captchas.iter().filter(|c| c.orphan()).count() > MAX_CAPTCHAS {
            let Some(i) = self.captchas.iter().position(|c| c.orphan() && c.announced.is_none()) else { break };
            self.captchas.remove(i);
        }
    }

    /// The frame's document is gone (the frame went or committed another): its captchas end, its host data too.
    fn end_frame(&mut self, frame: &str, events: &mut Vec<Event>) {
        self.hosts.remove(frame);
        self.scripts.remove(frame);
        self.host_probed_at.remove(frame);
        self.geetest.retain(|(f, _), _| f != frame);
        self.gee_ambiguous.retain(|(f, _)| f != frame);
        self.slide_loads.retain(|(f, _), _| f != frame);
        self.missed.remove(frame);
        let pack = self.pack.clone();
        let mut kept = Vec::new();
        for mut c in self.captchas.drain(..) {
            let lost = c.widget.as_deref() == Some(frame)
                || (c.widget.is_none() && (c.challenge.as_deref() == Some(frame) || c.host.as_deref() == Some(frame)));
            if c.challenge.as_deref() == Some(frame) {
                c.challenge = None;
                c.challenge_rule = None;
                c.challenge_visible = false;
                c.seen_task = None;
                c.key.clear();
            }
            if lost {
                Self::gone_event(&pack, &c, events);
            } else {
                kept.push(c);
            }
        }
        self.captchas = kept;
    }

    /// A frame's pair key once the evidence is in (E1-15): Some(Some(key)), Some(None) when the frame has none
    /// (no pair rule, no such parameter, an unnamed element); None while it is not known yet (a name-paired
    /// frame whose element its host's probe has not seen).
    fn pair_evidence(&self, vendor: usize, rule: usize, frame: &str, host: Option<&str>) -> Option<Option<String>> {
        let url = &self.frames.get(frame)?.url;
        let Some(pair) = self.pack.vendors[vendor].frames[rule].pair.as_ref() else { return Some(None) };
        if pair.param.is_some() {
            return Some(pair.key(url, None));
        }
        let seen = self.hosts.get(host?)?.iter().find(|s| same_frame(&s.src, url))?;
        Some(pair.key(url, Some(&seen.name)))
    }

    /// Ties each challenge frame to its widget (E1-15), in whichever order they arrive: the same pair key; a
    /// challenge with no key goes to the vendor's only free widget in that host; while the keys are not known
    /// yet, it waits. A challenge already announced as a captcha of its own ends (captchaGone) and its widget's
    /// captcha carries its rounds on.
    fn adopt(&mut self, events: &mut Vec<Event>) {
        let pack = self.pack.clone();
        let mut i = 0;
        while i < self.captchas.len() {
            let o = &self.captchas[i];
            if !o.orphan() {
                i += 1;
                continue;
            }
            let (v, host) = (o.vendor, o.host.clone());
            let (ch, rule) = (o.challenge.clone().unwrap_or_default(), o.challenge_rule.unwrap_or_default());
            let free: Vec<usize> = (0..self.captchas.len())
                .filter(|&j| {
                    let c = &self.captchas[j];
                    c.vendor == v && c.host == host && c.widget.is_some() && c.challenge.is_none()
                })
                .collect();
            let target = match self.pair_evidence(v, rule, &ch, host.as_deref()) {
                None => None,
                Some(Some(k)) => free.iter().copied().find(|&j| {
                    let c = &self.captchas[j];
                    let (Some(r), Some(w)) = (c.rule, c.widget.as_deref()) else { return false };
                    self.pair_evidence(v, r, w, host.as_deref()) == Some(Some(k.clone()))
                }),
                Some(None) => match free[..] {
                    [only] => Some(only),
                    _ => None,
                },
            };
            let Some(j) = target else {
                i += 1;
                continue;
            };
            let o = self.captchas.remove(i);
            Self::gone_event(&pack, &o, events);
            let j = if j > i { j - 1 } else { j };
            let c = &mut self.captchas[j];
            c.challenge = o.challenge;
            c.challenge_rule = o.challenge_rule;
            c.challenge_document = o.challenge_document;
            c.seen_task = o.seen_task;
            c.key = o.key;
            c.counted = o.counted;
            c.rounds += o.rounds;
            c.rejections += o.rejections;
            c.rejecting = o.rejecting;
            c.hard_mode |= o.hard_mode;
            c.blocked |= o.blocked;
            c.blocked_reported |= o.blocked_reported;
        }
    }

    fn probed(&mut self, now: u64, frame: &str, role: ProbeRole, result: serde_json::Value, events: &mut Vec<Event>) {
        if !self.frames.contains_key(frame) {
            return; // the frame is gone or the page navigated meanwhile: a stale answer
        }
        match role {
            ProbeRole::Host => {
                if let Ok(r) = serde_json::from_value::<HostResult>(result) {
                    self.host_probed(now, frame, r, events);
                }
            }
            ProbeRole::Widget => {
                if let Ok(r) = serde_json::from_value::<WidgetResult>(result) {
                    self.widget_probed(frame, r);
                }
            }
            ProbeRole::Challenge => {
                if let Ok(r) = serde_json::from_value::<ChallengeResult>(result) {
                    self.challenge_probed(frame, r);
                }
            }
        }
    }

    fn host_probed(&mut self, now: u64, frame: &str, r: HostResult, events: &mut Vec<Event>) {
        let pack = self.pack.clone();
        let is_main = self.main.as_deref() == Some(frame);
        self.scripts.insert(frame.to_string(), r.scripts.clone());
        self.hosts.insert(frame.to_string(), r.frames.clone());
        // Variants that depend on the host page's scripts (reCAPTCHA v3 vs invisible v2), until announced.
        for i in 0..self.captchas.len() {
            let c = &self.captchas[i];
            if c.host.as_deref() != Some(frame) || c.announced.is_some() {
                continue;
            }
            let (Some(f), Some(w)) = (c.rule, c.widget.clone()) else { continue };
            let Some(url) = self.frames.get(&w).map(|x| x.url.clone()) else { continue };
            let (variant, invisible) = self.variant_of(c.vendor, f, &url, Some(frame));
            self.captchas[i].variant = variant;
            self.captchas[i].invisible_variant = invisible;
        }
        if is_main && !self.block_done && !self.block_candidates.is_empty() {
            if let (Some(title), Some(text)) = (&r.title, &r.text) {
                let words = format!("{title}\n{text}");
                let hit = self.block_candidates.iter().copied().find(|&b| pack.blocks[b].text.matches(&words));
                if let Some(b) = hit {
                    if self.captchas.is_empty() {
                        events.push(Event::CaptchaBlocked {
                            frame_id: frame.to_string(),
                            vendor: pack.blocks[b].vendor.clone(),
                            reason: "block-page".into(),
                        });
                    }
                }
                // An empty page (no body yet) tells nothing: the text is asked for again.
                if hit.is_some() || !words.trim().is_empty() {
                    self.block_done = true;
                }
            }
        }
        // Vendors drawn into this host page (E1-11, E1-15): each visible container element is a captcha of
        // its own; it ends when its element goes or hides — a GeeTest one hidden at GeeTest's pass of its lot, not
        // announced yet (a site's hideBindSuccess), or at v3's forbidden of its slide task (Codex plan review 10), at
        // the next observation that still sees it hidden: this one's reconcile announces the pass — or the dead task,
        // the series' end `attempts` — first (plan E4c2-3). A vendor already found here by its frames is not found
        // again by the container around them.
        let here = |c: &Captcha| c.container && c.host.as_deref() == Some(frame);
        let hidden = |c: &Captcha| !r.containers.iter().any(|s| s.visible && s.vendor == c.vendor && Some(s.id) == c.instance);
        let held: HashSet<u32> = self
            .captchas
            .iter()
            .filter(|c| here(c) && hidden(c) && !c.leaving && c.announced.is_some() && c.last.0 != State::Solved)
            .filter(|c| self.gee_of(c).is_some_and(|g| g.passed || g.slide.as_ref().is_some_and(|t| t.dead)))
            .map(|c| c.id)
            .collect();
        let mut kept = Vec::new();
        for mut c in self.captchas.drain(..) {
            if here(&c) {
                c.leaving = hidden(&c);
                if c.leaving && !held.contains(&c.id) {
                    Self::gone_event(&pack, &c, events);
                    continue;
                }
            }
            kept.push(c);
        }
        self.captchas = kept;
        for seen in r.containers.iter().filter(|s| s.visible) {
            let Some(rule) = pack.vendors.get(seen.vendor).and_then(|v| v.containers.get(seen.index)) else { continue };
            let mine = |c: &Captcha| c.host.as_deref() == Some(frame) && c.vendor == seen.vendor;
            if let Some(c) = self.captchas.iter_mut().find(|c| mine(c) && c.container && c.instance == Some(seen.id)) {
                if is_main {
                    c.bbox = seen.rect; // the box moves with scrolling and layout
                }
                c.marked(seen);
                c.aimed(rule.button.is_some(), seen.button, is_main);
                continue;
            }
            if self.captchas.iter().any(|c| mine(c) && !c.container) || self.full() {
                continue;
            }
            let mut c = Captcha::new(self.next(), seen.vendor, now, &rule.task);
            c.container = true;
            c.instance = Some(seen.id);
            c.document = is_main.then_some(self.document);
            c.host = Some(frame.to_string());
            c.variant = rule.variant.clone();
            c.bbox = if is_main { seen.rect } else { None };
            c.marked(seen);
            c.aimed(rule.button.is_some(), seen.button, is_main);
            self.captchas.push(c);
        }
        // GeeTest: the responses of a (frame, version) hold only while one widget, alone in its rule, is in the document.
        for version in [Version::V3, Version::V4] {
            let of_version: Vec<_> = r
                .containers
                .iter()
                .filter(|s| {
                    let v = pack.vendors.get(s.vendor);
                    v.is_some_and(|v| v.id == "geetest")
                        && v.and_then(|v| v.containers.get(s.index)).and_then(|c| gee_version(&c.variant)) == Some(version)
                })
                .collect();
            let key = (frame.to_string(), version);
            // No widget of the version left: its state was dropped on entering the ambiguity, the next /load is the new one's.
            if of_version.is_empty() || of_version.len() == 1 && of_version[0].alone {
                self.gee_ambiguous.remove(&key);
            } else {
                self.geetest.remove(&key);
                self.gee_ambiguous.insert(key);
            }
        }
        self.tokens(frame, &r.tokens, &r.containers);
    }

    /// Filled response fields (E1-15): a field whose widget iframe is known counts for that widget's captcha
    /// (for none when its iframe matches two); one without counts only for the vendor's only captcha in this
    /// host. A container rule's field (GeeTest v3's form) counts for the widget of its version that holds it, whatever
    /// rule found it; one outside them all for the version's only widget when it is alone in its rule (nested ones
    /// counted), else for none (final review; plan E4b: the radar's and the bind panel's rules are one version). Only
    /// GeeTest's rules share a version: another vendor's field outside them all is its rule's only element's (a8ced93).
    /// Recomputed on every probe.
    fn tokens(&mut self, frame: &str, tokens: &[TokenSeen], containers: &[ContainerSeen]) {
        let pack = self.pack.clone();
        let variant = |vendor: usize, rule: usize| pack.vendors.get(vendor).and_then(|v| v.containers.get(rule)).map(|c| &c.variant);
        let gee = |vendor: usize| pack.vendors.get(vendor).is_some_and(|v| v.id == "geetest");
        let owner = |t: &TokenSeen, rule: usize| {
            let version = variant(t.vendor, rule);
            let ours = |s: &&ContainerSeen| {
                s.vendor == t.vendor && if gee(t.vendor) { variant(s.vendor, s.index) == version } else { s.index == rule }
            };
            t.container.or(match containers.iter().filter(ours).collect::<Vec<_>>()[..] {
                [only] if only.alone => Some(only.id),
                _ => None,
            })
        };
        for v in 0..self.pack.vendors.len() {
            let here: Vec<usize> = (0..self.captchas.len())
                .filter(|&i| self.captchas[i].vendor == v && self.captchas[i].host.as_deref() == Some(frame))
                .collect();
            let urls: Vec<Option<String>> = here
                .iter()
                .map(|&i| self.captchas[i].widget.as_ref().and_then(|w| self.frames.get(w)).map(|f| f.url.clone()))
                .collect();
            let owners = |t: &TokenSeen| -> Vec<usize> {
                if t.frame.is_empty() {
                    return Vec::new();
                }
                (0..urls.len()).filter(|&k| urls[k].as_deref().is_some_and(|u| same_frame(&t.frame, u))).collect()
            };
            for (k, &i) in here.iter().enumerate() {
                let instance = self.captchas[i].instance;
                self.captchas[i].token = tokens.iter().filter(|t| t.vendor == v).any(|t| match (t.index, &owners(t)[..]) {
                    (Some(rule), _) => owner(t, rule).is_some_and(|o| instance == Some(o)),
                    (None, [o]) => *o == k,
                    (None, []) => here.len() == 1,
                    _ => false,
                });
            }
        }
    }

    fn widget_probed(&mut self, frame: &str, r: WidgetResult) {
        let pack = self.pack.clone();
        for c in self.captchas.iter_mut().filter(|c| c.widget.as_deref() == Some(frame)) {
            c.ready = r.present && r.ready;
            c.checked = r.checked;
            let block = c.rule.and_then(|f| pack.vendors[c.vendor].frames[f].widget.as_ref()).map(|w| &w.block_text);
            if block.is_some_and(|t| t.matches(&r.block_text)) {
                c.blocked = true;
            }
        }
    }

    fn challenge_probed(&mut self, frame: &str, r: ChallengeResult) {
        let pack = self.pack.clone();
        for c in self.captchas.iter_mut().filter(|c| c.challenge.as_deref() == Some(frame)) {
            let rule = c.challenge_rule.and_then(|f| pack.vendors[c.vendor].frames[f].challenge.as_ref());
            match &r.task {
                Some(task) => {
                    let dynamic = rule.is_some_and(|x| x.dynamic_text.matches(&r.dynamic_text));
                    let task = if dynamic && task == "image-grid-3x3" { "image-dynamic-3x3".to_string() } else { task.clone() };
                    // A new prompt or picture is a new round; a dynamic grid's replaced tiles are the same (E1-14).
                    c.key = if dynamic { format!("{task}|{}", r.prompt) } else { format!("{task}|{}|{}", r.prompt, r.payload) };
                    c.seen_task = Some(task);
                }
                None => {
                    c.seen_task = None;
                    c.key.clear();
                }
            }
            if r.rejection && !c.rejecting && c.challenge_visible {
                c.rejections += 1;
            }
            c.rejecting = r.rejection;
            c.blocked |= r.blocked;
        }
    }

    fn reconcile(&mut self, now: u64, events: &mut Vec<Event>) {
        let pack = self.pack.clone();
        // A lone challenge is announced only within MAX_CAPTCHAS (the cap counts what is announced or a widget).
        let mut tracked = self.captchas.iter().filter(|c| !c.orphan() || c.announced.is_some()).count();
        // GeeTest container captchas per (host frame, version): responses carry no widget, so they apply to a lone one only.
        let mut widgets: HashMap<(String, Version), usize> = HashMap::new();
        for c in self.captchas.iter().filter(|c| c.container && pack.vendors[c.vendor].id == "geetest") {
            if let Some(key) = gee_version(&c.variant).zip(c.host.clone()).map(|(v, h)| (h, v)) {
                *widgets.entry(key).or_default() += 1;
            }
        }
        for c in self.captchas.iter_mut() {
            if let (Some(ch), Some(host)) = (&c.challenge, &c.host) {
                if let (Some(rec), Some(seen)) = (self.frames.get(ch), self.hosts.get(host)) {
                    c.challenge_visible = seen.iter().any(|s| s.visible && same_frame(&s.src, &rec.url));
                }
            }
            // GeeTest's responses for this host's widgets of the captcha's version (plan E4a-5).
            let gee = (c.container && pack.vendors[c.vendor].id == "geetest")
                .then(|| gee_version(&c.variant).zip(c.host.clone()))
                .flatten()
                .filter(|(v, h)| widgets.get(&(h.clone(), *v)) == Some(&1))
                .and_then(|(v, h)| self.geetest.get(&(h, v)));
            c.passed = false;
            c.board = None;
            c.slide = None;
            c.task_served = false;
            if let Some(g) = gee {
                c.passed = g.passed;
                c.rounds = g.rounds;
                c.rejections = g.rejections;
                // In the main frame only, as GeeTest's button (C176): the browser aims at no other frame's CSS px.
                c.board = g.board.clone().filter(|_| c.host == self.main);
                c.slide = g.slide.clone().filter(|_| c.host == self.main);
                // A slider's task served is one the module plays (the final review, Codex P2; spec 5.2): its Slide —
                // v3's so 1 or xpos ≠ 0 serve none (M4).
                c.task_served = g.served.is_some() && g.served == g.kind && (g.kind.as_deref() != Some("slider") || c.slide.is_some());
            }
            // A hidden challenge frame keeps an old task: only a visible one names the task and counts rounds (E1-14).
            // A container's: the last response's kind, else its markup's, else its rule's (plan E4a-4).
            c.task = match (&c.seen_task, c.challenge_visible) {
                (Some(task), true) => task.clone(),
                _ => gee.and_then(|g| g.kind.clone()).or_else(|| c.marked_task.clone()).unwrap_or_else(|| c.base_task.clone()),
            };
            if c.challenge_visible && !c.key.is_empty() && c.key != c.counted {
                c.counted = c.key.clone();
                c.rounds += 1;
            }
            let state = c.state(now);
            let scripts_known = c.host.as_ref().map_or(true, |h| self.scripts.contains_key(h));
            match (c.announced, c.hidden(now)) {
                (None, Some(true)) => {
                    if scripts_known || !c.invisible_variant {
                        c.announced = Some(false);
                        c.last = (state, c.task.clone(), c.task_served);
                        events.push(Event::CaptchaInvisible { captcha: c.info(&pack, state) });
                    }
                }
                // A visible captcha, or an invisible check that now shows a task.
                (None, Some(false)) if c.orphan() && tracked >= MAX_CAPTCHAS => {}
                (None | Some(false), Some(false)) => {
                    if c.orphan() && c.announced.is_none() {
                        tracked += 1;
                    }
                    c.announced = Some(true);
                    c.last = (state, c.task.clone(), c.task_served);
                    events.push(Event::CaptchaDetected { captcha: c.info(&pack, state) });
                }
                (None, None) => {}
                (Some(_), _) => {
                    // GeeTest's task served is a change of its own (plan E4d2, I2): v3's slide task — its get.php —
                    // comes after the answer that named its kind, in the same state. A round alone is none.
                    if c.last.0 != state || c.last.1 != c.task || c.last.2 != c.task_served {
                        let previous_state = c.last.0;
                        c.last = (state, c.task.clone(), c.task_served);
                        events.push(Event::CaptchaStateChanged { captcha: c.info(&pack, state), previous_state });
                    }
                }
            }
            if state == State::Blocked && c.announced.is_some() && !c.blocked_reported {
                c.blocked_reported = true;
                events.push(Event::CaptchaBlocked { frame_id: c.frame_id(), vendor: pack.vendors[c.vendor].id.clone(), reason: "captcha".into() });
            }
            if !c.hard_mode && !c.was_solved && c.rounds >= HARD_MODE_ROUNDS && c.announced == Some(true) {
                c.hard_mode = true;
                events.push(Event::CaptchaHardMode { captcha: c.info(&pack, state) });
            }
        }
    }

    /// The probes due now (E1-8): hosts, then each tracked widget and challenge frame.
    pub fn probes(&mut self, now: u64) -> Vec<ProbeRequest> {
        let pack = self.pack.clone();
        let mut hosts: Vec<String> = self.main.iter().cloned().collect();
        let mut busy: HashSet<String> = HashSet::new();
        for c in &self.captchas {
            if let Some(h) = &c.host {
                if !hosts.contains(h) {
                    hosts.push(h.clone());
                }
                if c.challenge.is_some() || c.hidden(now) != Some(true) {
                    busy.insert(h.clone());
                }
            }
        }
        let mut site: Vec<(u64, &String)> = self
            .frames
            .iter()
            .filter(|(t, f)| !f.vendor && self.main.as_ref() != Some(*t))
            .map(|(t, f)| (f.order, t))
            .collect();
        site.sort();
        for (_, t) in site.into_iter().take(MAX_SITE_HOSTS) {
            if !hosts.contains(t) {
                hosts.push(t.clone());
            }
        }
        let mut out = Vec::new();
        for h in hosts {
            let main = self.main.as_deref() == Some(h.as_str());
            let window = main && now < self.nav_at + HOST_WINDOW_MS;
            let due = busy.contains(&h) || window || self.host_probed_at.get(&h).map_or(true, |&t| now >= t + HOST_EVERY_MS);
            if !due {
                continue;
            }
            self.host_probed_at.insert(h.clone(), now);
            let text = main && !self.block_done && !self.block_candidates.is_empty();
            out.push(ProbeRequest { frame: h, role: ProbeRole::Host, script: probe::host_script(&pack, text) });
        }
        for c in &self.captchas {
            if let (Some(w), Some(f)) = (&c.widget, c.rule) {
                if let Some(script) = probe::widget_script(&pack.vendors[c.vendor].frames[f]) {
                    out.push(ProbeRequest { frame: w.clone(), role: ProbeRole::Widget, script });
                }
            }
            if let (Some(ch), Some(f)) = (&c.challenge, c.challenge_rule) {
                if let Some(script) = probe::challenge_script(&pack.vendors[c.vendor].frames[f]) {
                    out.push(ProbeRequest { frame: ch.clone(), role: ProbeRole::Challenge, script });
                }
            }
        }
        out
    }

    /// A body of GeeTest's endpoint `url` that frame `frame`'s document got (plan E4a-6; the browser checks the document is
    /// the frame's now): its kind, round, pass or failure are kept for the frame's GeeTest widgets of its version — the
    /// ones its probe finds later too — and go with the frame's document; events follow at the next observation. The
    /// debug log's line of it, or empty when it is not GeeTest's or unreadable: a board's size, never its values (plan
    /// E4c-2), nothing of a slide task (plan E4d-2). v3 (plan E4d-3): a task's get.php or refresh.php (a new picture) is
    /// the task its flat ajax.php verdict answers — v3 names no lot —; forbidden or abuse kills the slide task. A /load
    /// that sets up no task — unreadable, no kind named — leaves the frame no board (board_lost).
    pub fn response(&mut self, frame: &str, url: &str, body: &str) -> String {
        let read = geetest::read(url, body);
        // A /load that sets up no task: unreadable, or no kind named (Codex plan review E4e2 1).
        let task = read.as_ref().is_some_and(|(_, _, s)| s.reset);
        if !task && geetest::endpoint(url).is_some_and(|(_, e)| e == Endpoint::Load) {
            self.board_lost(frame);
        }
        let Some((version, endpoint, seen)) = read else { return String::new() };
        // A slide picture of its own (addendum at the review cap): v4's /load slide, v3's slide get.php or refresh.php.
        let picture = seen.kind.as_deref() == Some("slider") && (seen.reset || version == Version::V3 && seen.round);
        let key = (frame.to_string(), version);
        if picture && self.frames.contains_key(frame) {
            *self.slide_loads.entry(key.clone()).or_default() += 1;
        }
        let broken = self.activated || self.missed.contains(frame);
        let index = if broken { 0 } else { self.slide_loads.get(&key).copied().unwrap_or(0) };
        if self.frames.contains_key(frame) && !self.gee_ambiguous.contains(&key) {
            let g = self.geetest.entry(key).or_default();
            if seen.reset {
                g.passed = false;
                g.load = if seen.raw.as_deref() == Some("ai") { Load::Ai } else { Load::Task };
                g.lot = seen.lot.clone();
                g.served = seen.kind.clone().filter(|_| seen.round);
                g.drop_bodies(); // the task before goes, its pictures with it (plan E4d2)
                // Every board /load is a board of its own, a refresh of the same lot too (plan E4c-2).
                g.board = seen.board.clone().map(|b| {
                    self.boards += 1;
                    Board { serial: self.boards, ..b }
                });
            }
            if version == Version::V3 && seen.round {
                g.passed = false;
                g.load = Load::Task;
                g.served = seen.kind.clone();
            }
            // v3's widget started again (4г's final review I1, Codex plan review 1): gettype.php, or a fullpage get.php —
            // neither fullbg nor pic_type — begins a session: the whole task ownership of the one before goes — its task,
            // dead or not, its so and challenge (a late verdict of it answers nothing), its load, its pass, its pictures.
            if version == Version::V3 && (endpoint == Endpoint::GetType || endpoint == Endpoint::Get && seen.kind.is_none()) {
                (g.slide, g.so, g.challenge, g.load, g.passed, g.bodies, g.served) = (None, None, None, Load::Unseen, false, None, None);
            }
            // v3's slide answer (Codex plan review 2, 3): get.php names the widget's `so` — a refresh.php inherits it —
            // and its task's challenge.
            if version == Version::V3 && endpoint != Endpoint::Ajax && seen.challenge.is_some() {
                if endpoint == Endpoint::Get {
                    g.so = seen.so;
                }
                g.challenge = seen.challenge.clone();
            }
            // Every slide answer is a picture of its own, numbered as the boards are (plan E4d-2); v3's only under the
            // widget's `so` 0.
            if seen.reset || version == Version::V3 && seen.round {
                let so = version == Version::V4 || g.so == Some(0);
                g.slide = seen.slide.clone().filter(|_| so).map(|t| {
                    self.boards += 1;
                    Slide { serial: self.boards, index, ..t }
                });
            }
            // A verdict counts for the last /load's lot only (an old /verify after a new /load, one with no /load seen:
            // nothing) — v3's for its last task, asked about in its challenge whole (no lot; Codex plan review 3 and
            // review C2: a late answer for a widget started again, or for the picture before a refresh, counts for
            // nothing); a success is a pass for a task only — ai's comes before the click, its pass is the markup's.
            let ours = match version {
                Version::V4 => seen.lot.is_some() && seen.lot == g.lot,
                Version::V3 => g.load == Load::Task && seen.challenge.is_some() && seen.challenge == g.challenge,
            };
            if version == Version::V3 && endpoint == Endpoint::Ajax && ours && matches!(seen.raw.as_deref(), Some("forbidden" | "abuse")) {
                if let Some(t) = g.slide.as_mut() {
                    t.dead = true;
                }
            }
            if let Some(passed) = seen.passed.filter(|_| ours) {
                g.passed = passed && g.load == Load::Task;
                g.rejections += u32::from(!passed);
                if passed {
                    g.drop_bodies(); // the task passed: its pictures go (plan E4d2)
                }
            }
            g.rounds += u32::from(seen.round);
            if seen.kind.is_some() {
                g.kind = seen.kind.clone();
            }
        }
        // A word task's board has no cells (plan E4e1): no size.
        let size = seen.board.as_ref().filter(|b| !b.cells.is_empty()).map(|b| format!("{}x{}", b.cells.len(), b.cells[0].len()));
        serde_json::json!({"version": version, "endpoint": endpoint, "raw": seen.raw, "kind": seen.kind,
                           "round": seen.round, "passed": seen.passed, "board": size})
        .to_string()
    }

    /// A GeeTest answer to frame `frame`'s document at `url` the browser could not copy — redirected, too big, a read
    /// error, not UTF-8 (plan E4d, task 3; Codex's check of the addendum): it may be a slide picture Slide.index never
    /// counted, so the frame's slide chains of every version break until its next document — the task now and every
    /// next one of index 0 (the solver hands them off), the task now no aim at once (board_serial); a /load missed, the
    /// frame's boards go too (board_lost). The debug log's line ({version, endpoint, missed}), or empty: not GeeTest's,
    /// or a frame not known.
    pub fn response_missed(&mut self, frame: &str, url: &str) -> String {
        let Some((version, endpoint)) = geetest::endpoint(url).filter(|_| self.frames.contains_key(frame)) else {
            return String::new();
        };
        self.missed.insert(frame.to_string());
        if endpoint == Endpoint::Load {
            self.board_lost(frame);
        }
        // The task now may be stale (its next /load not copied): its pictures go too (Codex plan review 2).
        for (_, g) in self.geetest.iter_mut().filter(|((f, _), _)| f == frame) {
            g.drop_bodies();
            if let Some(t) = g.slide.as_mut() {
                t.index = 0;
            }
        }
        serde_json::json!({"version": version, "endpoint": endpoint, "missed": true}).to_string()
    }

    /// A GeeTest /load of frame `frame` that sets up no task the detector knows — not copied (response_missed),
    /// unreadable or naming no kind (response) — (Codex plan review E4e2 1): the page may draw another task, so the
    /// frame's boards go at once, of every board-like kind (board, word, nine, icon) — no aim for a click of the one
    /// before (board_serial: None), before any probe shows the page — until a readable /load sets up another.
    fn board_lost(&mut self, frame: &str) {
        for (_, g) in self.geetest.iter_mut().filter(|((f, _), _)| f == frame) {
            g.board = None;
        }
    }

    /// A v4 slide or icon picture's body at `url` that frame `frame`'s document got (plans E4d2, 4д-3б; the browser
    /// checks the document is the frame's now, and copies 256 KiB at most): kept for the frame's v4 task whose /load
    /// named that very path — a slide's bg or slice; an icon task's picture (`imgs`: place 0 only) or a glyph of its
    /// prompt (`ques`: every place 1-3 of that path, by its hash as the board keeps it) —, while that task is the
    /// frame's and its bodies have not gone (A3: a late copy after they went is kept never); any other is dropped:
    /// another frame's, another path's, one before its /load, two widgets of v4 in the document. The debug log's line
    /// ({"version": "v4", "picture": "bg" | "slice" | "icon" | "glyph", "kept"}), never the path nor the bytes; empty
    /// when `url` is no v4 slide or icon picture or the frame is not known.
    pub fn picture(&mut self, frame: &str, url: &str, body: &[u8]) -> String {
        let Some((kind, path)) = geetest::picture(url).filter(|_| self.frames.contains_key(frame)) else {
            return String::new();
        };
        let key = (frame.to_string(), Version::V4);
        let g = self.geetest.get_mut(&key).filter(|_| !self.gee_ambiguous.contains(&key));
        // The task's serial and, for an icon task, the body's places in it.
        let task = g.as_ref().and_then(|g| match kind {
            Picture::Bg | Picture::Slice => {
                let t = g.slide.as_ref().filter(|t| t.serial > g.spent)?;
                let named = if kind == Picture::Bg { &t.bg } else { &t.slice };
                (named.as_deref() == Some(path)).then(|| (t.serial, Vec::new()))
            }
            Picture::Icon | Picture::Glyph => {
                let b = g.board.as_ref().filter(|b| b.kind == "icon-click" && b.serial > g.spent)?;
                let hash = crate::grid::fnv(path);
                let places = if kind == Picture::Icon { 0..1 } else { 1..4 };
                let at: Vec<usize> = places.filter(|&i| b.pictures.get(i) == Some(&hash)).collect();
                (!at.is_empty()).then_some((b.serial, at))
            }
        });
        let serial = task.as_ref().map(|t| t.0);
        if let (Some(g), Some((serial, at))) = (g, task) {
            self.stamp += 1;
            let k = g.bodies.get_or_insert_with(Kept::default);
            if k.serial != serial || k.stamp == 0 {
                *k = Kept { serial, stamp: self.stamp, ..Kept::default() };
            }
            match kind {
                Picture::Bg => k.bg = Some(body.to_vec()),
                Picture::Slice => k.slice = Some(body.to_vec()),
                Picture::Icon | Picture::Glyph => {
                    for i in at {
                        k.icon[i] = Some(body.to_vec());
                    }
                }
            }
            self.within_budget(&key);
        }
        serde_json::json!({"version": Version::V4, "picture": kind, "kept": serial.is_some()}).to_string()
    }

    /// The tab's picture bodies within PICTURE_BUDGET (plan E4d2, Codex plan review 4): the oldest other task's go first.
    fn within_budget(&mut self, keep: &(String, Version)) {
        loop {
            let total: usize = self.geetest.values().filter_map(|g| g.bodies.as_ref()).map(Kept::bytes).sum();
            let oldest = self
                .geetest
                .iter_mut()
                .filter(|(k, g)| *k != keep && g.bodies.is_some())
                .min_by_key(|(_, g)| g.bodies.as_ref().map_or(0, |b| b.stamp));
            match oldest {
                Some((_, g)) if total > PICTURE_BUDGET => g.drop_bodies(),
                _ => return,
            }
        }
    }

    /// Captcha `id`'s series ended (plan E4d2; the bridge tells it after each step): its task's picture bodies go.
    pub fn series_ended(&mut self, id: u32) {
        let Some(c) = self.captchas.iter().find(|c| c.id == id) else { return };
        let Some(key) = gee_version(&c.variant).zip(c.host.clone()).map(|(v, h)| (h, v)) else { return };
        if let Some(g) = self.geetest.get_mut(&key) {
            g.drop_bodies();
        }
    }

    /// The picture bytes the tab keeps (plan E4d2, PICTURE_BUDGET).
    #[doc(hidden)]
    pub fn picture_bytes(&self) -> usize {
        self.geetest.values().filter_map(|g| g.bodies.as_ref()).map(Kept::bytes).sum()
    }

    /// Slide task `serial`'s bodies (plan E4d2): its bg's and its slice's, both kept, while it is its frame's task now.
    pub fn bodies(&self, serial: u32) -> Option<(&[u8], &[u8])> {
        self.geetest.values().find_map(|g| {
            let k = g.bodies.as_ref().filter(|k| k.serial == serial && g.slide.as_ref().is_some_and(|t| t.serial == serial))?;
            Some((k.bg.as_deref()?, k.slice.as_deref()?))
        })
    }

    /// The browser's look at a slider (the bridge's slide_look, plan E4d2): slide::look_with_bodies with the bodies of
    /// the request's task, if both are kept.
    pub fn slide_look(&self, rgba: &[u8], width: u32, height: u32, request: &str) -> String {
        let bodies = crate::slide::serial_of(request).and_then(|s| self.bodies(s));
        crate::slide::look_with_bodies(rgba, width, height, request, bodies)
    }

    /// The browser's look at an icon task (the bridge's icon_look, plan 4д-3б): the request with `parts` added — the
    /// sizes of the four bodies of its `serial`'s task, the picture's then the glyphs' in the prompt's order — and
    /// those bodies one after another, when all four are kept while that task is its frame's; else the request as asked
    /// and no bytes (the glue answers {"error": "bodies"}: not sure, GeeTest's refresh).
    pub fn icon_look(&self, request: &str) -> (String, Vec<u8>) {
        let asked = || (request.to_string(), Vec::new());
        let Ok(Value::Object(mut req)) = serde_json::from_str::<Value>(request) else { return asked() };
        let Some(serial) = req.get("serial").and_then(Value::as_u64) else { return asked() };
        let bodies = self.geetest.values().find_map(|g| {
            let ours = |s: u32| u64::from(s) == serial;
            g.board.as_ref().filter(|b| b.kind == "icon-click" && ours(b.serial))?;
            let k = g.bodies.as_ref().filter(|k| ours(k.serial))?;
            k.icon.iter().map(Option::as_deref).collect::<Option<Vec<&[u8]>>>()
        });
        let Some(bodies) = bodies else { return asked() };
        req.insert("parts".into(), bodies.iter().map(|b| b.len()).collect());
        (Value::Object(req).to_string(), bodies.concat())
    }

    /// The serial of captcha `id`'s GeeTest board — or slide task (plan E4d-2) — as its frame's last answer left it —
    /// read now, not at the next observation (plan E4c-5, Codex review: a new board's /load calls the old board's
    /// clicks off before any probe shows it); None: neither (another kind, two widgets of the version, not the main
    /// frame, no such captcha), or a slide task of a broken chain (index 0, plan E4d task 3: its drag called off).
    pub fn board_serial(&self, id: u32) -> Option<u32> {
        let c = self.captchas.iter().find(|c| c.id == id && c.host == self.main)?;
        let g = self.gee_of(c)?;
        // A task with its bodies: the shown check stands for the chain (plan E4d2).
        let own = |t: &&Slide| t.index != 0 || g.bodies.as_ref().is_some_and(|b| b.serial == t.serial && b.bg.is_some() && b.slice.is_some());
        g.board.as_ref().map(|b| b.serial).or(g.slide.as_ref().filter(own).map(|t| t.serial))
    }

    /// The GeeTest responses of container captcha `c`'s host frame and version, while it is the lone widget of its
    /// version there (C165: the responses name no widget).
    fn gee_of(&self, c: &Captcha) -> Option<&Gee> {
        let version = gee_version(&c.variant).filter(|_| c.container && self.pack.vendors[c.vendor].id == "geetest")?;
        let lone = self
            .captchas
            .iter()
            .filter(|o| o.container && o.vendor == c.vendor && o.host == c.host && gee_version(&o.variant) == Some(version))
            .count()
            == 1;
        self.geetest.get(&(c.host.clone()?, version)).filter(|_| lone)
    }

    /// The captchas announced so far (visible or invisible), as last sent.
    pub fn captchas(&self) -> Vec<CaptchaInfo> {
        self.captchas.iter().filter(|c| c.announced.is_some()).map(|c| c.info(&self.pack, c.last.0)).collect()
    }

    pub fn observe_json(&mut self, now: u64, json: &str) -> String {
        match serde_json::from_str::<Observation>(json) {
            Ok(obs) => serde_json::to_string(&self.observe(now, obs)).unwrap_or_else(|_| "[]".into()),
            Err(e) => serde_json::json!([{"event": "error", "message": e.to_string()}]).to_string(),
        }
    }

    pub fn probes_json(&mut self, now: u64) -> String {
        serde_json::to_string(&self.probes(now)).unwrap_or_else(|_| "[]".into())
    }

    pub fn state_json(&self) -> String {
        serde_json::to_string(&self.captchas()).unwrap_or_else(|_| "[]".into())
    }
}
