//! Probes (captcha spec 4.2): read-only scripts the browser runs in an isolated world of a frame, and
//! what they answer. They read the DOM and change nothing; the page cannot see them.

use crate::event::Rect;
use crate::signatures::{FrameRule, Pack};
use serde::Deserialize;
use serde_json::json;

/// How much of a frame's URL the host probe returns: the frame's identity when it matches the frame's URL.
pub const SRC_CAP: usize = 4096;

const VISIBLE: &str = "const styled = e => { const s = getComputedStyle(e); return s.visibility !== 'hidden' && \
s.display !== 'none' && Number(s.opacity) > 0; }; const vis = e => { const r = e.getBoundingClientRect(); \
return r.width > 1 && r.height > 1 && r.bottom > 0 && r.right > 0 && styled(e); };";

/// A frame that hosts captchas (the page, or a site frame): its scripts; the vendors' containers, each element
/// with an id that stays its own for the document's life (kept in the isolated world, which the page cannot
/// see; plan E1-15); filled response fields with their widget's iframe (the first ancestor holding exactly one
/// iframe; none when the first one that holds any holds several: the field's widget is unknown); its
/// iframes, their names and whether they show; the title and the start of the text when `text` (a refusal page
/// is told by its words). A container rule whose `unless` matches in the document is passed over; an element shows
/// itself or, with the rule's `shown`, by its first visible part while its own style hides nothing — its box is then
/// that part's (plan E4b); one that shows answers its markup too (plan E4a-5): `challenge`, `solved`, `task`, and the box
/// of its `button` when one shows (plan E4b); a filled field of its `token`, with the element that holds it (none:
/// outside them all). A widget is the element of a rule; GeeTest's version (a rule's `variant`) is all its rules'
/// widgets: a marker outside its widget counts, and a field's holder is looked for, over the whole version — a marker
/// outside every widget only when the version has one widget in the document (plan E4b, review: GeeTest's rules split
/// a version into several, each with one element). Another vendor's rule stands alone: outside its elements, a marker
/// counts only when the rule matches once (C185).
pub fn host_script(pack: &Pack, text: bool) -> String {
    let containers: Vec<_> = pack
        .vendors
        .iter()
        .enumerate()
        .flat_map(|(v, vendor)| {
            vendor.containers.iter().enumerate().map(move |(i, c)| {
                let tasks: Vec<_> = c.tasks.iter().map(|t| json!([t.selector, t.task])).collect();
                json!([v, i, c.selector, c.unless, c.challenge, c.solved, tasks, c.token, c.shown, c.button, c.variant, vendor.id == "geetest"])
            })
        })
        .collect();
    let tokens: Vec<_> = pack
        .vendors
        .iter()
        .enumerate()
        .flat_map(|(v, vendor)| vendor.tokens.iter().map(move |t| json!([v, t])))
        .collect();
    let spec = json!({"containers": containers, "tokens": tokens, "text": text});
    format!(
        "(() => {{ const S = {spec}; {VISIBLE}
const W = globalThis, ids = W.__ombraCaptchaIds || (W.__ombraCaptchaIds = new WeakMap());
const idOf = e => {{ if (!ids.has(e)) {{ W.__ombraCaptchaNext = (W.__ombraCaptchaNext || 0) + 1; ids.set(e, W.__ombraCaptchaNext); }} return ids.get(e); }};
const rect = e => {{ const r = e.getBoundingClientRect(); return {{x: r.x, y: r.y, width: r.width, height: r.height}}; }};
const out = {{scripts: [], containers: [], tokens: [], frames: []}}, ruled = [];
for (const s of document.scripts) {{ if (s.src) out.scripts.push(s.src.slice(0, 400)); if (out.scripts.length >= 64) break; }}
const rules = [], versions = {{}}, cut = {{}};
for (const [v, i, sel, unless, ch, ok, tasks, tk, part, btn, variant, gee] of S.containers) {{ if (unless && document.querySelector(unless)) continue;
  const every = document.querySelectorAll(sel), all = [...every].slice(0, 64);
  const top = all.filter(e => !all.some(o => o !== e && o.contains(e))).slice(0, 16), key = v + ' ' + variant;
  // GeeTest's rules are one version, widgets nested or not; a list cut at 64 matches credits nothing (fails closed).
  if (gee) {{ (versions[key] = versions[key] || []).push(...all); if (every.length > 64) cut[key] = true; }}
  rules.push([v, i, ch, ok, tasks, tk, part, btn, every.length, top, key, gee]); }}
for (const [v, i, ch, ok, tasks, tk, part, btn, count, top, key, gee] of rules) {{
  // A marker counts inside its innermost widget of the version (nested ones included); one outside every widget (a
  // popup's box under body) only when the version has one widget in the document.
  const mine = gee ? versions[key] : top, one = (gee ? mine.length : count) === 1 && !cut[key],
    inner = n => cut[key] ? null : mine.filter(w => w.contains(n)).reduce((a, w) => !a || a.contains(w) ? w : a, null),
    within = (e, q) => [...(e.matches(q) ? [e] : []), ...e.querySelectorAll(q)].filter(n => inner(n) === e),
    found = (e, q) => {{ const w = within(e, q); return w.length ? w : one ? [...document.querySelectorAll(q)] : []; }};
  // A root that measures nothing (GeeTest's bind root, 1440x0) or the whole page (v3's bind panel) shows by its part.
  const faces = top.map(e => part ? (styled(e) ? within(e, part).find(vis) : undefined) : (vis(e) ? e : undefined));
  const mark = e => {{ const t = tasks.find(([q]) => found(e, q).length), b = btn && within(e, btn).find(vis);
    return {{challenge: !!ch && found(e, ch).some(vis), solved: !!ok && found(e, ok).length > 0, task: t ? t[1] : null,
             button: b ? rect(b) : null}}; }};
  top.forEach((e, k) => out.containers.push({{vendor: v, index: i, id: idOf(e), visible: !!faces[k], rect: rect(faces[k] || e), alone: count === 1, ...(faces[k] ? mark(e) : {{}})}}));
  // A rule's fields have their own 32: they never take the place of the vendors' fields below. A field's holder is any
  // widget of the version: the radar's form is the radar's, whatever rule's selector found the field.
  if (tk) for (const f of document.querySelectorAll(tk)) {{ if (!(f.value || '').length) continue; if (ruled.length >= 32) break;
    const own = inner(f); ruled.push({{vendor: v, index: i, container: own ? idOf(own) : null}}); }} }}
for (const [v, sel] of S.tokens) {{ for (const e of document.querySelectorAll(sel)) {{ if (!(e.value || '').length) continue;
  let a = e.parentElement, f = '';
  while (a) {{ const fs = a.querySelectorAll('iframe'); if (fs.length === 1) {{ f = fs[0].src || ''; break; }} if (fs.length > 1) break; a = a.parentElement; }}
  out.tokens.push({{vendor: v, frame: f.slice(0, {SRC_CAP})}}); if (out.tokens.length >= 32) break; }} }}
out.tokens.push(...ruled);
for (const f of document.querySelectorAll('iframe')) {{ out.frames.push({{src: (f.src || '').slice(0, {SRC_CAP}), name: (f.name || '').slice(0, 100), visible: vis(f)}}); if (out.frames.length >= 64) break; }}
if (S.text) {{ out.title = (document.title || '').slice(0, 200); out.text = (document.body ? document.body.innerText : '').slice(0, 2000); }}
return out; }})()"
    )
}

/// A widget frame: the widget is there, drawn at its click point (C24) or, with `minHeight`, drawn that tall;
/// checked; the vendor's refusal text.
pub fn widget_script(rule: &FrameRule) -> Option<String> {
    let w = rule.widget.as_ref()?;
    let (x, y, point) = rule.click.map_or((0.0, 0.0, false), |p| (p.x, p.y, true));
    let spec = json!({"present": w.present, "minHeight": w.min_height, "checked": w.checked, "block": w.block_selector,
                      "x": x, "y": y, "point": point});
    Some(format!(
        "(() => {{ const S = {spec};
const e = document.querySelector(S.present);
const at = S.point ? document.elementFromPoint(S.x, S.y) : e;
const ready = !!e && (S.minHeight ? e.getBoundingClientRect().height >= S.minHeight
  : !!at && at !== document.body && at !== document.documentElement);
const checked = !!(S.checked && document.querySelector(S.checked));
const b = S.block ? document.querySelector(S.block) : null;
return {{present: !!e, ready, checked, blockText: b ? (b.innerText || '').slice(0, 300) : ''}}; }})()"
    ))
}

/// A challenge frame: the task that shows, its prompt and payload (a hash of the whole picture URL and its
/// length: a new prompt or picture is a new round, plan E1-14), a rejection on screen, the vendor's DoS screen.
pub fn challenge_script(rule: &FrameRule) -> Option<String> {
    let c = rule.challenge.as_ref()?;
    let tasks: Vec<_> = c.tasks.iter().map(|t| json!([t.selector, t.task, t.count])).collect();
    let spec = json!({"tasks": tasks, "prompt": c.prompt, "payload": c.payload, "dynamic": c.dynamic_selector,
                      "rejections": c.rejections, "blocked": c.blocked});
    Some(format!(
        "(() => {{ const S = {spec}; {VISIBLE}
const shown = sel => [...document.querySelectorAll(sel)].filter(vis);
let task = null;
for (const [sel, name, count] of S.tasks) {{ const all = shown(sel); if (all.length) {{ task = count ? name + '-' + all.length : name; break; }} }}
const text = sel => {{ const e = sel ? document.querySelector(sel) : null; return e ? (e.innerText || '').slice(0, 300) : ''; }};
const fnv = s => {{ let x = 0x811c9dc5; for (let i = 0; i < s.length; i++) {{ x ^= s.charCodeAt(i); x = Math.imul(x, 0x01000193); }} return (x >>> 0).toString(16) + ':' + s.length; }};
let payload = '';
if (S.payload) {{ const e = document.querySelector(S.payload); if (e) payload = fnv(e.getAttribute('src') || getComputedStyle(e).backgroundImage || ''); }}
return {{task, prompt: text(S.prompt), payload, dynamicText: text(S.dynamic),
  rejection: S.rejections.some(sel => shown(sel).length > 0), blocked: !!(S.blocked && shown(S.blocked).length)}}; }})()"
    ))
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct HostResult {
    pub scripts: Vec<String>,
    pub containers: Vec<ContainerSeen>,
    pub tokens: Vec<TokenSeen>,
    pub frames: Vec<FrameSeen>,
    pub title: Option<String>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ContainerSeen {
    pub vendor: usize,
    pub index: usize,
    /// The element's id within its document.
    pub id: u64,
    pub visible: bool,
    #[serde(default)]
    pub rect: Option<Rect>,
    /// The rule's markup in the document (plan E4a-5; ContainerRule): its task open, passed, its kind.
    #[serde(default)]
    pub challenge: bool,
    #[serde(default)]
    pub solved: bool,
    #[serde(default)]
    pub task: Option<String>,
    /// The rule has no other element in the document, hidden and nested ones counted (plan E4a: responses name no widget).
    #[serde(default)]
    pub alone: bool,
    /// The box of the rule's `button` within the element while it shows (plan E4b); none: not ready, or no button rule.
    #[serde(default)]
    pub button: Option<Rect>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FrameSeen {
    pub src: String,
    #[serde(default)]
    pub name: String,
    pub visible: bool,
}

/// A filled response field of a vendor and the src of its widget's iframe (empty: none found); a container rule's
/// field (`index`: the rule; its `token`) with the id of the rule's element that holds it (`container`; none: outside them all).
#[derive(Debug, Clone, Deserialize)]
pub struct TokenSeen {
    pub vendor: usize,
    #[serde(default)]
    pub frame: String,
    #[serde(default)]
    pub index: Option<usize>,
    #[serde(default)]
    pub container: Option<u64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WidgetResult {
    pub present: bool,
    pub ready: bool,
    pub checked: bool,
    pub block_text: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChallengeResult {
    pub task: Option<String>,
    pub prompt: String,
    pub payload: String,
    pub dynamic_text: String,
    pub rejection: bool,
    pub blocked: bool,
}
