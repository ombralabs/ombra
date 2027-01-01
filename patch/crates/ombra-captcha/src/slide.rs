//! GeeTest's slider (plan E4d): v4 `slide` and v3 `slide`, played as GeeTest serves them. The task is GeeTest's own
//! answer (geetest::Slide: v4 /load's and v3 get.php's `ypos`, kept by the detector — CaptchaInfo.slide); the gap's x a
//! look at the picture as the user sees it — the browser's capture of the picture area, matched here (`gap`: a patch of
//! the piece at rest found where the same picture is darkened in place; v4's fallback, the outline of the piece's box
//! — `outline`); the move one drag of the persona's hand on the handle (Click.drag). The page's DOM is the slider's
//! geometry and its check, never its source (SCRIPT, `drawn`): the look and the drag are made only while the probe
//! shows the slider being played drawn at rest. No I/O: the series (solver.rs) hands the play the probes', the look's
//! and the drag's ends, the play hands back the probe, the look and the drag.

use crate::board::Turn;
use crate::event::Rect;
use crate::geetest::{Slide, Version};
use crate::grid::{Look, Probe, POLL_MS};
use crate::solver::{Before, Click, Played, Step};
use serde::Deserialize;
use serde_json::json;

/// The slide strategy (plan E4d-8): after the behavioral click on GeeTest's button (v4) or radar (v3), or the first on a
/// box shown without one (bind).
pub const STRATEGY: &str = "slide";
/// The task type played (geetest::v4_kind's and v3's "slider").
pub const KINDS: &[&str] = &["slider"];
/// A person's look at the slider once it is drawn, before the drag (as the board's).
pub const LOOK_MS: u64 = 1_500;
/// The slider drawn at rest within this of its task's arrival, or the task is handed off.
pub const DRAW_MS: u64 = 10_000;
/// After the drag: GeeTest's pass or its refusal within this — else no more moves.
pub const OUTCOME_MS: u64 = 10_000;
/// The same drag refused before its press (unpressed) this many times in a row, and once more: the move on this picture
/// is lost (as the board's UNPRESSED_MAX).
pub const UNPRESSED_MAX: u32 = 3;
/// v3: attempts on one slider at most — a drag each (plan E4d-7; recon 2026-10-21: GeeTest answered forbidden — the
/// widget dead — to a first drag and to a second after a fail; a third risks it more).
pub const V3_ATTEMPTS: u32 = 2;
/// The matcher (plan E4d-5): its patch's side, CSS px — v4's 24, v3's 20 (the piece is 50-64 px there).
pub const PATCH_V4: usize = 24;
pub const PATCH_V3: usize = 20;
/// v3's piece box at rest, CSS px from (xpos, ypos): no answer tells its size (the slice PNG is 50-64 x 50-63), so the
/// matcher tries patches over its body (V3_SHIFTS) and takes the best.
pub const V3_PIECE: f64 = 52.0;
pub const V3_SHIFTS: (&[f64], &[f64]) = (&[-6.0, -2.0, 2.0, 6.0], &[-8.0, -4.0, 0.0, 4.0, 8.0]);
/// A match is sure when its normalised cross-correlation is at least MIN_SCORE and beats by MARGIN every score of any
/// patch more than APART px away anywhere on the row (Codex review C5, round 4), and lies within the longest drag;
/// else the task is handed off. Fixed on the recon's 21 captures of 18 pictures (plan E4d, task 1; Codex plan review
/// 6: the whole row): 19 right within 2 px, scores 0.665-0.995, margins 0.084-0.477, two handed off (v4-float-2-3: a
/// rival past the longest drag 0.009 behind; v3-float-3-0: a neighbouring patch's plateau along the gap 0.021
/// behind); the wrong answers of the variants tried on them (a v3 patch at a fixed centre, rows ±2, v4 patches over
/// the piece) had margins 0.007-0.070. On the 28 v4 captures recorded since (task 1b, review round 1): 21 sure, within
/// 3.5 px of the truth (v4-float-8-2 3.02) but v4-bind-2-3 (207, the bodies' 212.27: 5.27 off — task 1's, for the
/// controller); 7 handed off — 2 with the best past the longest drag, 3 then taken by the outline (EDGE_MIN), 2 left.
pub const MIN_SCORE: f64 = 0.6;
pub const MARGIN: f64 = 0.08;
pub const APART: i64 = 6;
/// v4's outline (task 1b; `outline`), tried only when the patch is not sure: GeeTest draws the piece at rest lightened
/// and bevelled, and on low-texture pictures (a grey 3-D scene, flat colour fields) its centre patch has nothing to
/// match (A-on: 12 of 38 pictures handed off). The Sobel gradient magnitude of the whole piece box at rest — its rows
/// within the capture, EDGE_ROWS of them at least — is matched by normalised cross-correlation along the piece's rows,
/// EDGE_SLACK rows either way, at every dx past the box (no overlap with its rest place: there the piece matches
/// itself — up to 0.32, margins to 0.17, at dx 32-48 on the recon; Codex's two bars 60 px apart, 0.69 at dx 60) to the
/// capture's end. Sure as the patch's rule, with EDGE_MIN and EDGE_MARGIN, and only darker than the piece: the
/// magnitude drops the gradient's sign, a bright copy of the piece matches as well as the gap — GeeTest darkens the
/// gap and lightens the piece, so the best's square of the patch, on its rows, at most DARK_RATIO of the piece's grey
/// at rest.
/// Fixed on the recon's 40 v4 captures of 37 pictures (task 1b, review round 1; the truth the lab's body match, six
/// of them — five where it answers nothing, and v4-bind-2-3 — the bodies' masked match): the patch hands off 8 — 2
/// with its best past the longest drag, no outline —; the outline takes 4 (scores 0.33-0.59, margins 0.15-0.43), 2
/// stay under EDGE_MIN (0.283, 0.230); the look sure on 36 of the 40. Run on all 40 the outline is sure on 26, every
/// one within 1 px of the truth, and none of its bests is farther than 3.5 px; with the gap's ±12 px hidden, the best
/// false peaks score 0.261 (margin 0.020) and 0.248 (margin 0.149) — 0.039 and 0.052 under EDGE_MIN — and are 0.89
/// and 0.94 as light as the piece; the 40 bests 0.47-0.59, read on their own rows (0.157 under DARK_RATIO).
/// Known limits: the outline's resolution — a best within APART of another is one peak, as the patch's (the gap's
/// own shoulders score within 0.08 of it); a darkened shape repeated in the picture at the piece's rows (a decoy) is
/// handed off only by the margin; a gap overlapping the piece's rest place (none on the recon: 110 px at least) or cut
/// by the capture's edge (GeeTest's v4 gap fits its picture) is never a candidate.
pub const EDGE_MIN: f64 = 0.30;
pub const EDGE_MARGIN: f64 = 0.08;
pub const EDGE_SLACK: i64 = 2;
pub const EDGE_ROWS: f64 = 0.9;
pub const DARK_RATIO: f64 = 0.75;
/// The widget's own end of a drag at scale 1, CSS px (Codex plan review 5): v4 220 · comfirm (gcaptcha4.js; its box
/// at its widest — 340 · comfirm — makes a = A_FULL · comfirm, so comfirm ≥ a / A_FULL), v3 200 · zoom (slide.7.9.3.js;
/// zoom = the window's width / 260). The longest drag: that at the measured scale — v3's END_MARGIN short; v4's the
/// widget's end itself (plan E4d2: gaps at 218-220 were handed off; a step past it ends the drag there as an up).
pub const END_V4: f64 = 220.0;
pub const END_V3: f64 = 200.0;
pub const A_FULL: f64 = 0.8876 * 340.0 / 300.0;
pub const END_MARGIN: f64 = 2.0;
/// The bodies' gap (plan E4d2) within END_SLACK past the longest drag is dragged to it: the picture's last x (220) is
/// 0.04 (float) to 1.33 (bind) CSS px past v4's end at the window's scale — within GeeTest's ±5 px.
pub const END_SLACK: f64 = 1.5;
/// A drag within END_EPS of the longest is at it (the final review, I1): the longest as the look's request and answer
/// carry it is read back by serde_json without float_roundtrip — up to 1 ulp off.
const END_EPS: f64 = 1e-6;
/// The glue's press lands within this of the handle's centre (kAimSlack, CSS px): the release — the press and the drag
/// — must lie inside the slider's bounds for every such press, else the task is handed off (Codex plan review 5).
pub const AIM_SLACK: f64 = 8.0;
/// A look is two captures LOOK_GAP_MS apart (Codex plan review 1): the drag only from a capture painted (its thumbnail
/// spans PAINTED grey levels), still (the last one's within STILL) and — for a new task — novel (at least NOVEL from
/// the previous task's own picture on the widget: solver.rs's Before); else the slider is looked at again, until
/// DRAW_MS. The thumbnail: a grey mean per THUMB_PX square. Fixed on the recon's captures: the same picture
/// twice 0.00 apart; two tasks on one background, the gap elsewhere, 2.73-6.36 (six pairs), other pairs 9.8 and more;
/// every picture spans 132 levels or more.
pub const LOOK_GAP_MS: u64 = 300;
pub const THUMB_PX: usize = 10;
pub const STILL: f64 = 0.5;
pub const NOVEL: f64 = 1.5;
pub const PAINTED: u8 = 16;
/// The slider stands as it did at the look a drag was measured on while its boxes are within this, CSS px (Codex
/// review C4; as "at rest").
const SAME_PX: f64 = 0.5;

/// The slider probe (read-only, the isolated world of spec 4.2), run in the main frame: every shown slider — v4's
/// `.geetest_subitem.geetest_slide` (its `.geetest_window`, its piece `.geetest_slice`, its handle `.geetest_btn`), v3's
/// holder of a `.geetest_slider_button` (its `.geetest_window`, a `canvas.geetest_canvas_slice` in it) —, each box (CSS
/// px) and how far its handle (v4: and its piece) is moved off its place (the transform's x; null: not a translation),
/// whether its piece shows (`slice`: v4's `.geetest_slice`, one of v3's slice canvases; Codex review O5); the viewport
/// and its device px per CSS px, the slider's bounds a release must stay in (v4's `.geetest_slider`, v3's holder: its
/// pointer moves and release are the holder's). One slider shown: it; none or two: `version` null. Recon 2026-10-21
/// (qa/out/g-recon/e4d-*, DOM snapshots).
pub const SCRIPT: &str = r#"(() => {
const shown = e => { const r = e.getBoundingClientRect(), s = getComputedStyle(e); return r.width > 1 && r.height > 1 && s.visibility !== 'hidden' && s.display !== 'none' && Number(s.opacity) > 0; };
const box = e => { const r = e.getBoundingClientRect(); return {x: r.x, y: r.y, width: r.width, height: r.height}; };
const moved = e => { const t = getComputedStyle(e).transform; if (t === 'none') return 0; const m = /^matrix\(([^)]*)\)$/.exec(t); return m ? Number(m[1].split(',')[4]) : null; };
const view = {width: innerWidth, height: innerHeight, scale: devicePixelRatio * (visualViewport ? visualViewport.scale : 1)};
const out = [];
for (const s of document.querySelectorAll('.geetest_subitem.geetest_slide')) {
  const w = s.querySelector('.geetest_window'), p = s.querySelector('.geetest_slice'), h = s.querySelector('.geetest_btn'), b = s.querySelector('.geetest_slider');
  if (w && p && h && b && shown(s) && shown(w) && shown(h)) out.push({version: 4, window: box(w), piece: box(p), handle: box(h), bounds: box(b), moved: [moved(h), moved(p)], slice: shown(p)});
  if (out.length > 2) break;
}
for (const h of document.querySelectorAll('.geetest_slider_button')) {
  const s = h.closest('.geetest_holder'), w = s && s.querySelector('.geetest_window'), c = s ? [...s.querySelectorAll('canvas.geetest_canvas_slice')] : [];
  if (w && c.length && shown(w) && shown(h)) out.push({version: 3, window: box(w), piece: null, handle: box(h), bounds: box(s), moved: [moved(h)], slice: c.some(shown)});
  if (out.length > 2) break;
}
return out.length === 1 ? Object.assign(out[0], {view}) : {version: null, view};
})()"#;

/// The viewport (CSS px) and its device px per CSS px (the device's ratio and the pinch zoom).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct View {
    pub width: f64,
    pub height: f64,
    pub scale: f64,
}

/// What SCRIPT answers; anything else (an error reply) is no read.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawn {
    pub version: Option<u8>,
    #[serde(default)]
    pub window: Option<Rect>,
    #[serde(default)]
    pub piece: Option<Rect>,
    #[serde(default)]
    pub handle: Option<Rect>,
    #[serde(default)]
    pub bounds: Option<Rect>,
    #[serde(default)]
    pub moved: Vec<Option<f64>>,
    /// The piece shows (Codex review O5).
    #[serde(default)]
    pub slice: bool,
    pub view: View,
}

fn number(v: Version) -> u8 {
    match v {
        Version::V3 => 3,
        Version::V4 => 4,
    }
}

fn inside(r: &Rect, v: &View) -> bool {
    r.x >= 0.0 && r.y >= 0.0 && r.x + r.width <= v.width && r.y + r.height <= v.height
}

/// The slider is drawn at rest as `task` served it (plan E4d-4): the one shown slider, of its version, its piece shown,
/// at 1 device px per CSS px, its picture area whole in the viewport at GeeTest's own scale (v4: 300 px of picture,
/// a = the piece's width / 80 within 5 %; v3: 260, within 1 %), its handle in the viewport, nothing moved off its
/// place, and v4's piece at the window's left, its top `ypos`·a below the window's within 1 px. The piece box the look matches (page CSS px): v4's
/// own, v3's the nominal V3_PIECE at `ypos`. None: not drawn.
pub fn drawn(task: &Slide, d: &Drawn) -> Option<Rect> {
    let (w, h, _) = (d.window?, d.handle?, d.bounds?);
    let at_rest = !d.moved.is_empty() && d.moved.iter().all(|m| m.is_some_and(|m| m.abs() < 0.5));
    let (cx, cy) = (h.x + h.width / 2.0, h.y + h.height / 2.0);
    let ok = d.slice
        && d.version == Some(number(task.version))
        && (d.view.scale - 1.0).abs() < 1e-3
        && inside(&w, &d.view)
        && (0.0..d.view.width).contains(&cx)
        && (0.0..d.view.height).contains(&cy)
        && at_rest;
    if !ok {
        return None;
    }
    match task.version {
        Version::V4 => {
            let p = d.piece?;
            let a = p.width / 80.0;
            let scaled = (0.95..=1.05).contains(&a) && (0.95..=1.05).contains(&(w.width / 300.0));
            (scaled && (p.x - w.x).abs() <= 1.0 && (p.y - w.y - f64::from(task.ypos) * a).abs() <= 1.0).then_some(p)
        }
        Version::V3 => ((w.width / 260.0 - 1.0).abs() <= 0.01).then_some(Rect {
            x: w.x,
            y: w.y + f64::from(task.ypos),
            width: V3_PIECE,
            height: V3_PIECE,
        }),
    }
}

/// The look's request (the slide's part; Look.request): the version, the picture area and the piece box in page CSS px,
/// the longest drag at the widget's measured scale. The browser captures `window` (tiles: the one box of it) and hands the pixels to `look`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Request {
    pub version: u8,
    pub window: Rect,
    pub piece: Rect,
    pub max: f64,
}

#[derive(Deserialize)]
struct Asked {
    slide: Request,
}

/// What a look found (plan E4d-5): the drag (CSS px) — Some only when sure —, the best match's score and its margin
/// over the rivals, the path whose they are (`by`: "patch", or v4's "outline" when it decided — task 1b) and, v4's
/// both unsure, the outline's score and margin (the patch's are `score` and `margin`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gap {
    pub dx: Option<f64>,
    pub score: f64,
    pub margin: f64,
    pub by: &'static str,
    pub outline: Option<(f64, f64)>,
}

/// The gap (plan E4d-5, "S3" of the recon): `rgba` (`width` x `height`, rows without padding) is the browser's capture
/// of `req.window`, from the page CSS px it starts on (the glue's Capture takes the enclosing whole px at 1 device px per
/// CSS px — another size is no answer). The piece at rest shows the picture's cut-out; the gap is the same picture
/// darkened in place on the piece's own rows. A patch of the piece's body (v4: one at the centre of its box; v3: one of
/// each V3_SHIFTS, the best taken) is matched by normalised cross-correlation (invariant to the darkening's gain and
/// offset) along those rows, right of the piece's place — from half a patch inside its right edge — to the capture's
/// end (Codex plan review 6: a peak past the longest drag is the best or a rival, never dropped); the drag is the best
/// match's x less the patch's own, only within the longest drag; the rival the best score of any patch at any x more
/// than APART from it (`pick`; Codex review C5, round 4). v4, the patch not sure: the outline of the piece box (task
/// 1b, `outline`) — sure, it decides; else the patch's answer stands, with the outline's numbers —, unless the patch's
/// best, of MIN_SCORE at least, lies past the longest drag: the gap is where no drag reaches (its box may run off the
/// capture, where the outline cannot see it and would take a copy in range). Err: the capture or the request does not
/// fit.
pub fn gap(rgba: &[u8], width: usize, height: usize, req: &Request) -> Result<Gap, String> {
    let (wx, wy) = origin(rgba, width, height, req)?;
    let gray = grey(rgba);
    let (patch, shifts): (usize, (&[f64], &[f64])) =
        if req.version == 3 { (PATCH_V3, V3_SHIFTS) } else { (PATCH_V4, (&[0.0], &[0.0])) };
    let p = &req.piece;
    let (cx, cy) = (p.x + p.width / 2.0 - wx, p.y + p.height / 2.0 - wy);
    let from = (p.x + p.width - wx - patch as f64 / 2.0).round() as i64;
    // Every patch's scores by dx.
    let mut patches: Vec<Vec<(i64, f64)>> = Vec::new();
    for &sy in shifts.1 {
        for &sx in shifts.0 {
            let px = (cx + sx - patch as f64 / 2.0).round() as i64;
            let py = (cy + sy - patch as f64 / 2.0).round() as i64;
            if px < 0 || py < 0 || py as usize + patch > height || px as usize + patch > width {
                continue;
            }
            let (px, py) = (px as usize, py as usize);
            let to = width - patch;
            patches.push(
                (from.max(0) as usize..=to)
                    .map(|x| (x as i64 - px as i64, ncc(&gray, width, (px, py), (x, py), (patch, patch))))
                    .collect(),
            );
        }
    }
    let patched = pick(&patches, req.max).ok_or("capture: the piece is not inside it")?;
    let best = patches.iter().flatten().max_by(|a, b| a.1.total_cmp(&b.1));
    let past = best.is_some_and(|&(dx, score)| score >= MIN_SCORE && dx as f64 > req.max);
    if req.version == 3 || patched.dx.is_some() || past {
        return Ok(patched);
    }
    Ok(match outline(rgba, width, height, req) {
        Some(o) if o.dx.is_some() => o,
        Some(o) => Gap { outline: Some((o.score, o.margin)), ..patched },
        None => patched,
    })
}

/// The capture's first whole px in the page (the window's, as the glue's Capture takes it); Err: `rgba` (`width` x
/// `height`) is not the window at 1 device px per CSS px.
pub(crate) fn origin(rgba: &[u8], width: usize, height: usize, req: &Request) -> Result<(f64, f64), String> {
    let (wx, wy) = ((req.window.x + 1e-3).floor(), (req.window.y + 1e-3).floor());
    let w_css = (req.window.x + req.window.width - 1e-3).ceil() - wx;
    let h_css = (req.window.y + req.window.height - 1e-3).ceil() - wy;
    if rgba.len() != width * height * 4 || w_css != width as f64 || h_css != height as f64 {
        return Err(format!("capture: {width}x{height}, the window {w_css}x{h_css}"));
    }
    Ok((wx, wy))
}

/// v4's outline match (task 1b, review round 1; EDGE_MIN) on the capture `rgba` (`width` x `height`) of `req`'s
/// window, whatever the patch says (`gap` asks it only when the patch is not sure): the Sobel gradient magnitude of its
/// grey, the template the piece box at rest in whole px — its rows within the capture, EDGE_ROWS of them at least —,
/// matched along those rows ± EDGE_SLACK at every dx past the box (no overlap with its rest place) whose box fits the
/// capture (GeeTest's v4 gap fits its picture: a gap cut by the capture's edge is no candidate); judged as the patch's
/// (`judge`) with EDGE_MIN and EDGE_MARGIN, and sure only when the best is darker than the piece at rest — the patch's
/// square there, on the best's own rows (review 2), at most DARK_RATIO of its grey at the rest place; a best that is
/// not, handed off (never the second best). None: the capture or the box does not fit, or no dx.
pub fn outline(rgba: &[u8], width: usize, height: usize, req: &Request) -> Option<Gap> {
    let (wx, wy) = origin(rgba, width, height, req).ok()?;
    let p = &req.piece;
    let (x0, y0, n) = ((p.x - wx).round() as i64, (p.y - wy).round() as i64, p.width.round() as usize);
    let (top, bottom) = (y0.max(0), (y0 + n as i64).min(height as i64));
    if x0 < 0 || x0 as usize + n > width || n == 0 || ((bottom - top) as f64) < EDGE_ROWS * n as f64 {
        return None;
    }
    let (x0, top, rows) = (x0 as usize, top as usize, (bottom - top) as usize);
    let gray = grey(rgba);
    let edges = sobel(&gray, width, height);
    let tops: Vec<i64> =
        (-EDGE_SLACK..=EDGE_SLACK).map(|r| top as i64 + r).filter(|&y| y >= 0 && y as usize + rows <= height).collect();
    let scores: Vec<Vec<(i64, f64)>> = tops
        .iter()
        .map(|&y| {
            (x0 + n..=width - n).map(|x| ((x - x0) as i64, ncc(&edges, width, (x0, top), (x, y as usize), (n, rows)))).collect()
        })
        .collect();
    let (g, row) = judge(&scores, req.max, EDGE_MIN, EDGE_MARGIN)?;
    // The patch's square at the piece's centre (its grey summed): at rest, and at the best on the winner's rows (Codex
    // review 2: its row offset within EDGE_SLACK).
    let half = PATCH_V4 as f64 / 2.0;
    let (px, py) = ((p.x + p.width / 2.0 - wx - half).round(), (p.y + p.height / 2.0 - wy - half).round());
    let gray = &gray;
    let grey_at = |dx: f64, dy: f64| -> Option<f64> {
        let (x, y) = (px + dx, py + dy);
        (x >= 0.0 && y >= 0.0 && x as usize + PATCH_V4 <= width && y as usize + PATCH_V4 <= height).then(|| {
            let (x, y) = (x as usize, y as usize);
            (y..y + PATCH_V4).flat_map(|y| (x..x + PATCH_V4).map(move |x| gray[y * width + x])).sum()
        })
    };
    let dy = (tops[row] - top as i64) as f64;
    let dark = g.dx.is_some_and(|dx| {
        grey_at(0.0, 0.0).zip(grey_at(dx, dy)).is_some_and(|(rest, best)| best <= DARK_RATIO * rest)
    });
    Some(Gap { dx: g.dx.filter(|_| dark), by: "outline", ..g })
}

/// The Sobel 3x3 gradient magnitude of `gray` (`width` x `height`), its edge rows and columns repeated outward.
fn sobel(gray: &[f64], width: usize, height: usize) -> Vec<f64> {
    let at = |x: usize, y: usize, dx: isize, dy: isize| {
        let x = x.saturating_add_signed(dx).min(width - 1);
        let y = y.saturating_add_signed(dy).min(height - 1);
        gray[y * width + x]
    };
    (0..width * height)
        .map(|i| {
            let (x, y) = (i % width, i / width);
            let gx = at(x, y, 1, -1) + 2.0 * at(x, y, 1, 0) + at(x, y, 1, 1)
                - at(x, y, -1, -1) - 2.0 * at(x, y, -1, 0) - at(x, y, -1, 1);
            let gy = at(x, y, -1, 1) + 2.0 * at(x, y, 0, 1) + at(x, y, 1, 1)
                - at(x, y, -1, -1) - 2.0 * at(x, y, 0, -1) - at(x, y, 1, -1);
            gx.hypot(gy)
        })
        .collect()
}

/// The matcher's verdict on every patch's scores by dx (`gap`'s): the best of them all, its rival the best score of any
/// patch more than APART from its dx (Codex review C5, round 4: a patch's plateau or hump around the gap and another
/// patch's ridge over it are one at the scores' level — both doubt). A known limit (Codex review, round 5): two maxima
/// within APART px are not told apart — one peak for the rule (a wrong best 0.99 with the truth APART away at 0.98 and
/// every score farther 0.70 at most is sure); the recon has none (its worst 1.98 px). None: no score.
pub fn pick(patches: &[Vec<(i64, f64)>], max: f64) -> Option<Gap> {
    judge(patches, max, MIN_SCORE, MARGIN).map(|(g, _)| g)
}

/// `pick`'s rule with the score `min` and the margin `margin` a sure match needs (the outline's: EDGE_MIN, EDGE_MARGIN);
/// with the verdict, the index of the scores the best is of (the outline's: its row offset).
pub(crate) fn judge(scores: &[Vec<(i64, f64)>], max: f64, min: f64, margin: f64) -> Option<(Gap, usize)> {
    let all = || scores.iter().enumerate().flat_map(|(i, s)| s.iter().map(move |&(dx, score)| (i, dx, score)));
    let (at, dx, score) = all().max_by(|a, b| a.2.total_cmp(&b.2))?;
    let rival = all().filter(|q| (q.1 - dx).abs() > APART).map(|q| q.2).fold(-1.0, f64::max);
    let sure = score >= min && score - rival >= margin && dx > APART && dx as f64 <= max;
    Some((Gap { dx: sure.then_some(dx as f64), score, margin: score - rival, by: "patch", outline: None }, at))
}

pub(crate) fn grey(rgba: &[u8]) -> Vec<f64> {
    rgba.chunks_exact(4).map(|p| 0.299 * f64::from(p[0]) + 0.587 * f64::from(p[1]) + 0.114 * f64::from(p[2])).collect()
}

/// The thumbnail of a capture (`width` x `height` RGBA): its grey mean per THUMB_PX square, row by row (the last ones
/// as wide or tall as is left) — what the looks compare (Codex plan review 1).
pub fn thumb(rgba: &[u8], width: usize, height: usize) -> Vec<u8> {
    let gray = grey(rgba);
    let mut out = Vec::new();
    for by in (0..height).step_by(THUMB_PX) {
        for bx in (0..width).step_by(THUMB_PX) {
            let (ys, xs) = (by..(by + THUMB_PX).min(height), bx..(bx + THUMB_PX).min(width));
            let n = (ys.len() * xs.len()) as f64;
            let sum: f64 = ys.flat_map(|y| xs.clone().map(move |x| (y, x))).map(|(y, x)| gray[y * width + x]).sum();
            out.push((sum / n) as u8);
        }
    }
    out
}

/// The mean absolute difference of two thumbnails, grey levels; infinite when they are not of one size.
pub fn differ(a: &[u8], b: &[u8]) -> f64 {
    if a.len() != b.len() || a.is_empty() {
        return f64::INFINITY;
    }
    a.iter().zip(b).map(|(x, y)| f64::from(x.abs_diff(*y))).sum::<f64>() / a.len() as f64
}

/// Normalised cross-correlation of the `w` x `h` patches at `a` and `b` of `gray` (`width` per row); 0 when either is
/// flat — its variance under one grey level squared: nothing to match.
fn ncc(gray: &[f64], width: usize, a: (usize, usize), b: (usize, usize), (w, h): (usize, usize)) -> f64 {
    let at = |(x, y): (usize, usize), i: usize, j: usize| gray[(y + i) * width + x + j];
    let mean = |o| (0..h).flat_map(|i| (0..w).map(move |j| (i, j))).map(|(i, j)| at(o, i, j)).sum::<f64>() / (w * h) as f64;
    let (ma, mb) = (mean(a), mean(b));
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for i in 0..h {
        for j in 0..w {
            let (u, v) = (at(a, i, j) - ma, at(b, i, j) - mb);
            ab += u * v;
            aa += u * u;
            bb += v * v;
        }
    }
    let flat = (w * h) as f64;
    if aa < flat || bb < flat { 0.0 } else { ab / (aa * bb).sqrt() }
}

/// The browser's look at a slider (the bridge's slide_look): the capture `rgba` (`width` x `height`) and the look's
/// request JSON ({"slide": Request, …}). The answer for Solver::looked: {"dx", "score", "margin", "by", "thumb"} when
/// sure, {"unsure": true, "score", "margin", "by", "thumb"} when not — v4's, the outline's "outline_score" and
/// "outline_margin" too —, {"error": why} when the capture or the request does not fit (`by`: the path whose score and
/// margin they are — "patch" or "outline", task 1b; `thumb`: the capture's thumbnail; the glue's debug line drops it
/// and `dx`).
pub fn look(rgba: &[u8], width: u32, height: u32, request: &str) -> String {
    let req = match serde_json::from_str::<Asked>(request) {
        Ok(a) => a.slide,
        Err(e) => return json!({"error": format!("request: {e}")}).to_string(),
    };
    let (w, h) = (width as usize, height as usize);
    match gap(rgba, w, h, &req) {
        Ok(Gap { dx: Some(dx), score, margin, by, .. }) => {
            json!({"dx": dx, "score": score, "margin": margin, "by": by, "thumb": thumb(rgba, w, h)})
        }
        Ok(Gap { dx: None, score, margin, by, outline }) => {
            let mut a = json!({"unsure": true, "score": score, "margin": margin, "by": by, "thumb": thumb(rgba, w, h)});
            if let Some((s, m)) = outline {
                (a["outline_score"], a["outline_margin"]) = (json!(s), json!(m));
            }
            a
        }
        Err(e) => json!({"error": e}),
    }
    .to_string()
}

/// The path a look took on the bodies (plan E4d2): its answer's `by`.
pub const BODIES: &str = "bodies";

#[derive(Deserialize)]
struct Own {
    slide: OwnTask,
}
#[derive(Deserialize)]
struct OwnTask {
    serial: u32,
    ypos: u32,
}

/// The slide task a look's request is of (its `slide.serial`): whose bodies the look may take (Detector::slide_look).
pub fn serial_of(request: &str) -> Option<u32> {
    serde_json::from_str::<Own>(request).ok().map(|o| o.slide.serial)
}

/// The browser's look at a slider with its task's bodies (the bridge's slide_look, plan E4d2): `bodies` — the task's
/// bg and slice as served (Detector::bodies), the request's v4 task's — decoded and their gap sure (bodies::gap), the
/// capture checked to show that picture (bodies::shown): {"dx" (CSS px: the gap's x at the window's scale; within
/// END_SLACK past the longest drag, the longest), "score", "margin", "by": "bodies", "ncc", "mad", "thumb"} when shown,
/// {"unshown": true, "by": "bodies", "score", "margin", "ncc", "mad", "thumb"} when not (whatever its gap: Codex's
/// review r1), {"unsure": true, "by": "bodies", …} when shown with a gap past the longest drag and END_SLACK. Else the screen path — `look`'s answer — with "bodies":
/// why not ("none": not both kept, or not a v4 task; "undecoded"; "dark": the slice too dark to tell its gap by,
/// bodies::DARK_FLOOR on the very px the shown check's darkness takes (Codex's re-check, A2); "unsure": their gap not
/// sure).
pub fn look_with_bodies(rgba: &[u8], width: u32, height: u32, request: &str, bodies: Option<(&[u8], &[u8])>) -> String {
    let (w, h) = (width as usize, height as usize);
    let parsed = serde_json::from_str::<Asked>(request).ok().map(|a| a.slide).zip(serde_json::from_str::<Own>(request).ok());
    let why = match (parsed, bodies) {
        (Some((req, own)), Some((bg, slice))) if req.version == 4 => match crate::bodies::decode(bg, slice) {
            None => "undecoded",
            Some(b) => match crate::bodies::gap(&b, own.slide.ypos).filter(|g| g.dx.is_some()) {
                None => "unsure",
                Some(g) => {
                    let x = g.dx.unwrap_or_default();
                    let dx = x * req.window.width / f64::from(crate::bodies::BG.0);
                    let Some(seen) = crate::bodies::shown(rgba, w, h, &req, &b, x as u32, own.slide.ypos) else {
                        return look(rgba, width, height, request);
                    };
                    if seen.texture < crate::bodies::DARK_FLOOR {
                        "dark"
                    } else {
                        let mut a = json!({"by": BODIES, "score": g.score, "margin": g.margin, "ncc": seen.ncc,
                                           "mad": seen.mad, "dark": seen.dark, "thumb": thumb(rgba, w, h)});
                        // The shown check's verdict first (Codex's review r1): a capture it rejected says so whatever
                        // its gap — the solver's history never takes it for a reference.
                        if !seen.ok {
                            a["unshown"] = json!(true);
                        } else if dx > req.max + END_SLACK {
                            a["unsure"] = json!(true);
                        } else {
                            a["dx"] = json!(dx.min(req.max));
                        }
                        return a.to_string();
                    }
                }
            },
        },
        _ => "none",
    };
    let mut a: serde_json::Value = serde_json::from_str(&look(rgba, width, height, request)).unwrap_or_default();
    if a.get("error").is_none() {
        a["bodies"] = json!(why);
    }
    a.to_string()
}

/// A capture's thumbnail `thumb` is a look at its task's own picture (Codex plan review 1, review C1, round 5):
/// painted — it spans PAINTED grey levels —, still — within STILL of `last`, the capture before it — and novel against
/// `before`: of its size and at least NOVEL from it (Codex review O2), none needed (its Gee's first slide task), never
/// while not known (Wait). The look takes it (Play::looked); a task's last capture so is its own picture, its next
/// task's reference (solver.rs).
pub(crate) fn settled(last: Option<&[u8]>, thumb: &[u8], before: Before) -> bool {
    let painted = thumb.iter().max().zip(thumb.iter().min()).is_some_and(|(hi, lo)| hi - lo >= PAINTED);
    let still = last.is_some_and(|s| differ(s, thumb) <= STILL);
    let novel = match before {
        Before::Nothing => true,
        Before::Thumb(b) => b.len() == thumb.len() && differ(b, thumb) >= NOVEL,
        Before::Wait => false,
    };
    painted && still && novel
}

#[derive(Deserialize, Default)]
struct Answer {
    dx: Option<f64>,
    thumb: Option<Vec<u8>>,
    by: Option<String>,
    #[serde(default)]
    unshown: bool,
}

/// A look's answer shows its task's own picture by its bodies (plan E4d2, Codex plan review 7): `by` bodies, a drag —
/// the solver's history takes such a capture as its task's own picture.
pub fn trusted_of(answer: &str) -> bool {
    serde_json::from_str::<Answer>(answer).is_ok_and(|a| a.by.as_deref() == Some(BODIES) && a.dx.is_some())
}

/// A look's answer the shown check rejected (Codex's review r1): `by` bodies, not shown — the capture another picture
/// than the task's; the solver's history never takes it, nor any capture of its task before it, for its own picture.
pub fn rejected_of(answer: &str) -> bool {
    serde_json::from_str::<Answer>(answer).is_ok_and(|a| a.by.as_deref() == Some(BODIES) && a.unshown)
}

/// The thumbnail a look's answer carries (`look`'s `thumb`); None for an error or anything else.
pub fn thumb_of(answer: &str) -> Option<Vec<u8>> {
    serde_json::from_str::<Answer>(answer).ok()?.thumb
}

/// Where a slider's play stands (plan E4d-5, E4d-6).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Stage {
    /// Until the slider is drawn at rest as served.
    Draw,
    /// Drawn: a person's look — or the next capture of the look (LOOK_GAP_MS) — until `at`.
    Look { at: u64 },
    /// The last capture was not yet one to drag from (not painted, still or novel): the next one LOOK_GAP_MS on.
    Again,
    /// The look `seq` is with the browser: its answer awaited.
    Measure { seq: u32 },
    /// The drag by `dx`: with the browser while `clicking`, else due (called off before its press).
    Drag { dx: f64 },
    /// Since `at` GeeTest's pass, or its refusal, within OUTCOME_MS — and no drag more on this picture. `moved`: the
    /// drag's press went out; false: the drag was lost (an interruption past the press, or refused past UNPRESSED_MAX).
    Done { at: u64, moved: bool },
}

/// One picture's play within an attempt.
#[derive(Debug)]
pub struct Play {
    captcha: u32,
    frame: String,
    play: u64,
    task: Slide,
    /// The captcha's rejections when the play began: more by the next answer — GeeTest refused a drag on this picture.
    rejections: u32,
    since: u64,
    stage: Stage,
    /// No sure gap, or a look that failed: the task is handed off.
    handoff: bool,
    /// The last read; probe `asked` is out while `pending` (one at a time, as the grid's).
    read: Option<Drawn>,
    /// The read the last look was asked on: the drag goes only while the slider stands as it did (Codex review C4).
    basis: Option<Drawn>,
    asked: u32,
    asked_at: Option<u64>,
    pending: bool,
    looks: u32,
    /// The thumbnail of this look's last capture (Codex plan review 1).
    seen: Option<Vec<u8>>,
    clicking: bool,
    /// Since when a hidden tab or a person's pause stands the play, until it goes on (the next `advance` with no drag
    /// under way): the slider is looked at afresh then.
    stood: Option<u64>,
    /// The refusals (unpressed) of the drag due, in a row.
    refused: u32,
}

impl Play {
    /// The play of `task` of captcha `captcha` in its host frame `frame` (the main one), under generation `play`, from
    /// `now`.
    pub fn new(captcha: u32, frame: String, task: Slide, rejections: u32, play: u64, now: u64) -> Play {
        Play {
            captcha, frame, play, task, rejections, since: now, stage: Stage::Draw, handoff: false, read: None, basis: None,
            asked: 0, asked_at: None, pending: false, looks: 0, seen: None, clicking: false, stood: None, refused: 0,
        }
    }

    fn drawn(&self) -> Option<Rect> {
        self.read.as_ref().and_then(|d| drawn(&self.task, d))
    }

    /// Nothing dragged yet: the slider is looked at afresh from `now` — a fresh probe, DRAW_MS, the look and the
    /// measure again (a look's answer still out is dropped).
    fn afresh(&mut self, now: u64) {
        if !matches!(self.stage, Stage::Done { .. }) {
            (self.pending, self.read, self.seen) = (false, None, None);
            (self.stage, self.since) = (Stage::Draw, now);
        }
    }

    /// The widget's own longest drag at its measured scale (Codex plan review 5; v3's END_MARGIN short).
    fn longest(&self, window: &Rect, piece: &Rect) -> f64 {
        match self.task.version {
            Version::V3 => END_V3 * window.width / 260.0 - END_MARGIN,
            Version::V4 => END_V4 * piece.width / 80.0 / A_FULL,
        }
    }

    fn measure(&mut self, piece: Rect, out: &mut Step) {
        let Some(window) = self.read.as_ref().and_then(|d| d.window) else { return };
        let (version, max) = (number(self.task.version), self.longest(&window, &piece));
        self.basis = self.read.clone();
        self.looks += 1;
        self.stage = Stage::Measure { seq: self.looks };
        out.look = Some(Look {
            captcha: self.captcha,
            frame_id: self.frame.clone(),
            play: self.play,
            seq: self.looks,
            rect: window,
            request: json!({"slide": {"version": version, "window": window, "piece": piece, "max": max,
                                      "serial": self.task.serial, "ypos": self.task.ypos},
                            "tiles": [[0.0, 0.0, window.width, window.height]]}),
        });
    }

    /// The release — the handle's centre, the press anywhere within AIM_SLACK of it, and `dx` — inside the slider's
    /// bounds in the last read (Codex plan review 5).
    fn releases_inside(&self, dx: f64) -> bool {
        let Some((h, b)) = self.read.as_ref().and_then(|d| d.handle.zip(d.bounds)) else { return false };
        let (x, y) = (h.x + h.width / 2.0 + dx, h.y + h.height / 2.0);
        x - AIM_SLACK >= b.x && x + AIM_SLACK <= b.x + b.width && y - AIM_SLACK >= b.y && y + AIM_SLACK <= b.y + b.height
    }

    /// The slider stands as it did at the look the drag `dx` was measured on (Codex review C4): drawn, its picture area,
    /// piece, handle and bounds within SAME_PX of then, `dx` within its longest drag now and its release inside its
    /// bounds now.
    fn fits(&self, dx: f64) -> bool {
        let (Some(now), Some(then)) = (self.read.as_ref(), self.basis.as_ref()) else { return false };
        let near = |a: Option<Rect>, b: Option<Rect>| match (a, b) {
            (Some(a), Some(b)) => [a.x - b.x, a.y - b.y, a.width - b.width, a.height - b.height].iter().all(|d| d.abs() <= SAME_PX),
            (a, b) => a.is_none() && b.is_none(),
        };
        near(now.window, then.window)
            && near(now.piece, then.piece)
            && near(now.handle, then.handle)
            && near(now.bounds, then.bounds)
            && self.end().is_some_and(|end| dx <= end + END_EPS)
            && self.releases_inside(dx)
    }

    /// The longest drag in the last read (the window's and the piece's now).
    fn end(&self) -> Option<f64> {
        Some(self.longest(&self.read.as_ref()?.window?, &self.drawn()?))
    }

    /// The drag `dx`, never past the longest (the final review, I1: the end as the answer carries it may be 1 ulp past).
    fn drag(&mut self, dx: f64, out: &mut Step) {
        let dx = self.end().map_or(dx, |end| dx.min(end));
        if let Some((x, y)) = Played::aim(self, "handle", None) {
            self.clicking = true;
            out.clicks.push(Click {
                captcha: self.captcha,
                frame_id: self.frame.clone(),
                x,
                y,
                aim: Some("handle"),
                tile: None,
                play: self.play,
                drag: Some(dx),
            });
        }
    }
}

impl Played for Play {
    fn strategy(&self) -> &'static str {
        STRATEGY
    }

    fn serial(&self) -> u32 {
        self.task.serial
    }

    fn rejections(&self) -> u32 {
        self.rejections
    }

    fn rebase(&mut self, rejections: u32) {
        self.rejections = rejections;
    }

    fn over(&self) -> bool {
        matches!(self.stage, Stage::Done { .. })
    }

    fn moved(&self) -> bool {
        matches!(self.stage, Stage::Done { moved: true, .. })
    }

    /// The drag is with the browser: its press may be out (C238).
    fn pressing(&self) -> bool {
        self.clicking
    }

    fn spent(&self, now: u64) -> bool {
        matches!(self.stage, Stage::Done { at, .. } if now >= at + OUTCOME_MS)
    }

    fn clicking(&self) -> bool {
        self.clicking
    }

    /// A person's input reached the tab (the series stands the play for the pause): a drag called off before its press
    /// is looked at afresh after it; one whose press went out goes on to its end (the hand finishes it).
    fn input(&mut self, _now: u64, call_off: bool) {
        if call_off {
            self.clicking = false;
        }
    }

    fn stand(&mut self, now: u64) {
        self.stood.get_or_insert(now);
    }

    /// The box closed at `now`: a drag under way, maybe pressed, is lost then (or when an interruption stood the play).
    fn close(&mut self, now: u64) {
        if std::mem::take(&mut self.clicking) {
            self.stage = Stage::Done { at: self.stood.unwrap_or(now), moved: false };
        }
    }

    fn reopen(&mut self, play: u64, now: u64) {
        (self.play, self.pending, self.asked_at, self.stood) = (play, false, None, None);
        self.afresh(now);
    }

    fn probed(&mut self, frame: &str, play: u64, seq: u32, result: &str) {
        if frame == self.frame && play == self.play && self.pending && seq == self.asked {
            self.pending = false;
            self.read = serde_json::from_str(result).ok();
        }
    }

    /// The look's answer (slide::look; Codex plan review 1): a capture `settled` — painted, still since the last one
    /// and novel against `before` (the previous task's own picture on the widget: Codex review C1, O2, rounds 4, 5) —
    /// is the look's: its sure drag, released inside the slider, is due, anything else hands the task off, never a
    /// guess; a capture not yet one is followed by another LOOK_GAP_MS on; a failed look hands off. An answer at
    /// DRAW_MS or later is dropped (Codex review C6, round 3).
    fn looked(&mut self, now: u64, play: u64, seq: u32, answer: &str, before: Before) {
        if play != self.play || self.stage != (Stage::Measure { seq }) || now >= self.since + DRAW_MS {
            return;
        }
        let a: Answer = serde_json::from_str(answer).unwrap_or_default();
        let Some(thumb) = a.thumb else {
            self.handoff = true;
            return;
        };
        // On the bodies (plan E4d2): the shown check stands for the chain's — the drag from a shown capture still since
        // the one before (two captures, as the screen's); one not shown, or not yet still, is followed by another.
        if a.by.as_deref() == Some(BODIES) {
            let still = self.seen.as_deref().is_some_and(|s| differ(s, &thumb) <= STILL);
            match a.dx {
                Some(dx) if still && self.releases_inside(dx) => self.stage = Stage::Drag { dx },
                None if !a.unshown => self.handoff = true,
                Some(_) if still => self.handoff = true,
                _ => (self.seen, self.stage) = (Some(thumb), Stage::Again),
            }
            return;
        }
        if settled(self.seen.as_deref(), &thumb, before) {
            match a.dx.filter(|&dx| self.releases_inside(dx)) {
                Some(dx) => self.stage = Stage::Drag { dx },
                None => self.handoff = true,
            }
        } else {
            (self.seen, self.stage) = (Some(thumb), Stage::Again);
        }
    }

    /// The drag's press went out: the slider is spent (C238), its press being the move's only one.
    fn clicked(&mut self, now: u64, play: u64) -> bool {
        if play != self.play || !std::mem::take(&mut self.clicking) {
            return false;
        }
        self.refused = 0;
        self.stage = Stage::Done { at: now, moved: true };
        true
    }

    /// The drag ended without its press (the handle moved from where the hand aimed, the tab hid): looked at afresh —
    /// refused past UNPRESSED_MAX in a row, the drag on this picture is lost.
    fn unpressed(&mut self, now: u64, play: u64) {
        if play != self.play || !std::mem::take(&mut self.clicking) {
            return;
        }
        self.refused += 1;
        if self.refused > UNPRESSED_MAX {
            self.stage = Stage::Done { at: self.stood.unwrap_or(now), moved: false };
        } else {
            self.afresh(now);
        }
    }

    /// Where `aim` "handle" is now (CSS px of the main frame): its centre in the last read while the drag is due and
    /// the slider stands as it was measured (`fits`: drawn at rest, Codex review C4); None otherwise — the browser calls
    /// the drag off.
    fn aim(&self, aim: &str, _tile: Option<usize>) -> Option<(f64, f64)> {
        let Stage::Drag { dx } = self.stage else { return None };
        (aim == "handle" && self.fits(dx)).then_some(())?;
        let h = self.read.as_ref()?.handle?;
        Some((h.x + h.width / 2.0, h.y + h.height / 2.0))
    }

    /// One step at `now`: the probe due, then the play's next stage.
    fn advance(&mut self, now: u64, out: &mut Step) -> Turn {
        if self.handoff {
            return Turn::HandOff;
        }
        if !self.clicking && self.stood.take().is_some() {
            self.afresh(now);
        }
        if !self.pending && self.asked_at.map_or(true, |t| now >= t + POLL_MS) {
            self.asked += 1;
            self.asked_at = Some(now);
            self.pending = true;
            out.probe = Some(Probe {
                captcha: self.captcha,
                frame_id: self.frame.clone(),
                play: self.play,
                seq: self.asked,
                script: SCRIPT,
            });
        }
        if self.clicking {
            return Turn::On;
        }
        let drawn = self.drawn();
        match self.stage {
            Stage::Draw if now >= self.since + DRAW_MS => return Turn::HandOff,
            Stage::Draw if drawn.is_some() => self.stage = Stage::Look { at: now + LOOK_MS },
            Stage::Look { .. } | Stage::Again if now >= self.since + DRAW_MS => return Turn::HandOff,
            Stage::Again => self.stage = Stage::Look { at: now + LOOK_GAP_MS },
            Stage::Look { at } if now >= at => {
                if let Some(piece) = drawn {
                    self.measure(piece, out);
                }
            }
            // A look whose answer never came, a drag due whose slider went or changed (Codex review C6): within DRAW_MS,
            // the deadline before the drag (round 3: an answer late past it, given before this step).
            Stage::Measure { .. } | Stage::Drag { .. } if now >= self.since + DRAW_MS => return Turn::HandOff,
            Stage::Drag { dx } if self.fits(dx) => self.drag(dx, out),
            // The slider drawn but not as it was measured (Codex review C4): looked at again.
            Stage::Drag { .. } if drawn.is_some() => (self.stage, self.seen) = (Stage::Draw, None),
            Stage::Done { at, .. } if now >= at + OUTCOME_MS => return Turn::Spent,
            _ => {}
        }
        Turn::On
    }
}
