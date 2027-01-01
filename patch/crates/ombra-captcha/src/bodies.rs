//! GeeTest v4's slide pictures as GeeTest serves them (plan E4d2): the task's own bg and slice — copied by the browser
//! on their way to the page (Detector::picture) — decoded here (png 0.18, safe Rust: untrusted bytes in the browser
//! process), the gap found on them (`gap`), and a capture checked to show this very picture (`shown`) before the drag
//! goes by them. No I/O.

use crate::slide::{grey, judge, origin, Gap, Request};

/// The bodies as GeeTest serves them, and nothing else: bg 300x200 RGB8, slice 80x80 RGBA8, not interlaced (recon
/// 2026-10-22: the 41 pairs of qa/out/g-recon/e4d-v4-*, IHDR, IDAT and IEND only); at most DECODE_BYTES allocated.
pub const BG: (u32, u32) = (300, 200);
pub const SLICE: u32 = 80;
pub const DECODE_BYTES: usize = 1 << 20;
/// The slice's body: alpha at least BODY_ALPHA (its soft shadow and rim out), eroded BODY_ERODE times (4-neighbour:
/// GeeTest lightens the piece and shades the gap inward from their edges), each grey less its HIGHPASS-square mean
/// (the shading's slow ramp gone, the texture kept).
pub const BODY_ALPHA: u8 = 250;
pub const BODY_ERODE: usize = 7;
pub const HIGHPASS: usize = 5;
/// The bodies' gap is sure at a score of BODY_MIN at least and BODY_MARGIN over every x more than APART away (as the
/// screen's patch). Fixed on the recon's 40 v4 pictures (plan E4d2, task 1): all 40 right within 1 px of the truth,
/// scores 0.983-0.999, margins 0.266-0.893; with the gap's box hidden, none sure — the best false peak 0.733.
pub const BODY_MIN: f64 = 0.9;
pub const BODY_MARGIN: f64 = 0.15;
/// The capture shows this task's picture (plan E4d2): bg's grey sampled at each capture px (bilinear, the window's
/// scale, the best of SHOWN_OFFSETS picture px each way) correlates by SHOWN_NCC at least over the window SHOWN_INSET
/// px in from its edge and out of the piece's rest box grown by SHOWN_INSET; and on the gap's own body there — the
/// slice's alpha at least BODY_ALPHA at the gap, half of its px at least — the mean |capture − bg| is SHOWN_GAP grey
/// levels at most (GeeTest's next task on the same picture, its gap elsewhere, is told apart only there). Fixed on the
/// recon's 40 captures (task 1): its own picture NCC 0.980-1.000, gap 0.17-3.53; 1554 pairs of another picture NCC
/// 0.982 at most, and where 0.9 or more, gap 15.5 or more; a capture's lower quarter or half blank NCC 0.733 at most.
/// SHOWN_GAP 5, not 8 (the final review, Codex P1): the difference is absolute — a stale gap 4-6 px off, darkened flat,
/// passed 8 at 5.9-7.6 grey.
pub const SHOWN_NCC: f64 = 0.9;
pub const SHOWN_GAP: f64 = 5.0;
/// And the gap there is dark (Codex plan review 2): the capture's grey on the slice's body (BODY_ERODE) at the gap is
/// DARK_BODY of the slice's own grey there at most — GeeTest darkens the gap in place, a picture without this gap shows
/// that texture as it is (≈ 1). A slice too dark to tell by — the mean grey of the very px the ratio takes under
/// DARK_FLOOR (Shown.texture, after every exclusion: Codex's re-check, A2) — takes no drag on the bodies
/// (slide::look_with_bodies: the screen path). DARK_BODY fixed on the recon (task 1); DARK_FLOOR 90 by the controller's
/// ruling (task 1's report, concern 1): SHOWN_GAP is absolute, and on a slice of 30-80 grey a picture with its gap
/// 29-6 px off passed it; the recon's slices are 89.9-224.8 grey (v4-bind-1-0, the one under: the screen path).
pub const DARK_BODY: f64 = 0.7;
pub const DARK_FLOOR: f64 = 90.0;
pub const SHOWN_OFFSETS: &[f64] = &[-0.5, 0.0, 0.5];
pub const SHOWN_INSET: f64 = 2.0;

/// A task's decoded bodies: bg's grey (BG), the slice's grey and alpha (SLICE x SLICE), row by row.
#[derive(Debug, Clone)]
pub struct Bodies {
    pub bg: Vec<f64>,
    pub slice: Vec<f64>,
    pub alpha: Vec<u8>,
}

fn decode_png(bytes: &[u8], (w, h): (u32, u32), color: png::ColorType) -> Option<Vec<u8>> {
    let mut d = png::Decoder::new_with_limits(std::io::Cursor::new(bytes), png::Limits { bytes: DECODE_BYTES });
    let i = d.read_header_info().ok()?;
    if (i.width, i.height, i.color_type, i.bit_depth, i.interlaced) != (w, h, color, png::BitDepth::Eight, false) {
        return None;
    }
    let mut r = d.read_info().ok()?;
    let mut buf = vec![0; r.output_buffer_size()?];
    let n = r.next_frame(&mut buf).ok()?.buffer_size();
    r.finish().ok()?; // to IEND whole (Codex's review r1: next_frame ends before it — a body cut short passed)
    let channels = if color == png::ColorType::Rgb { 3 } else { 4 };
    buf.truncate(n);
    (n == (w * h) as usize * channels).then_some(buf)
}

/// The bodies of `bg` and `slice` as served — None for any other size or format, a broken stream, or a picture whose
/// header asks more than DECODE_BYTES (refused before any pixel).
pub fn decode(bg: &[u8], slice: &[u8]) -> Option<Bodies> {
    let b = decode_png(bg, BG, png::ColorType::Rgb)?;
    let s = decode_png(slice, (SLICE, SLICE), png::ColorType::Rgba)?;
    let rgba: Vec<u8> = b.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect();
    Some(Bodies { bg: grey(&rgba), slice: grey(&s), alpha: s.chunks_exact(4).map(|p| p[3]).collect() })
}

/// `g` (`w` x `h`) less its HIGHPASS-square mean, the edges repeated outward.
fn highpass(g: &[f64], w: usize, h: usize) -> Vec<f64> {
    let r = (HIGHPASS / 2) as isize;
    let at = |x: isize, y: isize| g[y.clamp(0, h as isize - 1) as usize * w + x.clamp(0, w as isize - 1) as usize];
    (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as isize, (i / w) as isize);
            let sum: f64 = (-r..=r).flat_map(|dy| (-r..=r).map(move |dx| at(x + dx, y + dy))).sum();
            g[i] - sum / (HIGHPASS * HIGHPASS) as f64
        })
        .collect()
}

/// The slice's px of alpha BODY_ALPHA at least, eroded `times` (4-neighbour, the slice's edge outside): (x, y).
fn body(alpha: &[u8], times: usize) -> Vec<(usize, usize)> {
    let n = SLICE as usize;
    let mut m: Vec<bool> = alpha.iter().map(|&a| a >= BODY_ALPHA).collect();
    for _ in 0..times {
        m = (0..n * n)
            .map(|i| {
                let (x, y) = (i % n, i / n);
                x > 0 && y > 0 && x + 1 < n && y + 1 < n && m[i] && m[i - 1] && m[i + 1] && m[i - n] && m[i + n]
            })
            .collect();
    }
    (0..n * n).filter(|&i| m[i]).map(|i| (i % n, i / n)).collect()
}

/// NCC of `a` and `b` (as long); 0 when either is flat — its variance under one grey level squared.
fn ncc(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len() as f64;
    let (ma, mb) = (a.iter().sum::<f64>() / n, b.iter().sum::<f64>() / n);
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        let (u, v) = (x - ma, y - mb);
        ab += u * v;
        aa += u * u;
        bb += v * v;
    }
    if aa < n || bb < n { 0.0 } else { ab / (aa * bb).sqrt() }
}

/// The gap on the bodies (plan E4d2): the slice's body (BODY_ERODE), both highpassed, matched by NCC over bg's rows at
/// `ypos` at every x of the picture (0..=BG.0 − SLICE), judged as the screen's patch (slide::judge: APART) with BODY_MIN
/// and BODY_MARGIN — `dx` the x in picture px, Some only when sure, `by` "bodies". None: `ypos` puts the slice off the
/// picture, or the slice has no body.
pub fn gap(b: &Bodies, ypos: u32) -> Option<Gap> {
    let (w, h, n) = (BG.0 as usize, BG.1 as usize, SLICE as usize);
    let y0 = ypos as usize;
    let px = body(&b.alpha, BODY_ERODE);
    if y0.checked_add(n).map_or(true, |end| end > h) || px.is_empty() {
        return None;
    }
    let (bg, slice) = (highpass(&b.bg, w, h), highpass(&b.slice, n, n));
    let t: Vec<f64> = px.iter().map(|&(x, y)| slice[y * n + x]).collect();
    let scores: Vec<(i64, f64)> = (0..=w - n)
        .map(|x0| (x0 as i64, ncc(&t, &px.iter().map(|&(x, y)| bg[(y0 + y) * w + x0 + x]).collect::<Vec<_>>())))
        .collect();
    judge(&[scores], (w - n) as f64, BODY_MIN, BODY_MARGIN).map(|(g, _)| Gap { by: "bodies", ..g })
}

/// What the shown check saw: the window's NCC, the gap's mean difference and darkness, the slice's mean grey on the px
/// the darkness took (A2: under DARK_FLOOR, too dark to tell by) — the last three infinite: too little of the gap seen
/// —, ok.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub ncc: f64,
    pub mad: f64,
    pub dark: f64,
    pub texture: f64,
    pub ok: bool,
}

/// The slice's body texture: its mean grey on the whole body (BODY_ERODE) — the tests' measure of a picture; the floor
/// is never this but Shown.texture, the px of it the darkness takes (A2).
#[doc(hidden)]
pub fn texture(b: &Bodies) -> f64 {
    let n = SLICE as usize;
    let px = body(&b.alpha, BODY_ERODE);
    px.iter().map(|&(x, y)| b.slice[y * n + x]).sum::<f64>() / px.len().max(1) as f64
}

/// The capture `rgba` (`width` x `height`: `req`'s window as slide::gap takes it, its whole page CSS px) shows this
/// task's picture (plan E4d2; SHOWN_*): its gap at (`gx`, `ypos`), picture px. None: the capture does not fit.
pub fn shown(rgba: &[u8], width: usize, height: usize, req: &Request, b: &Bodies, gx: u32, ypos: u32) -> Option<Shown> {
    let (x0, y0) = origin(rgba, width, height, req).ok()?;
    let cap = grey(rgba);
    let (w, h, n) = (BG.0 as usize, BG.1 as usize, SLICE as usize);
    let (sx, sy) = (f64::from(BG.0) / req.window.width, f64::from(BG.1) / req.window.height);
    let (win, p, inset) = (&req.window, &req.piece, SHOWN_INSET);
    // Each capture px kept: its index and its centre in picture px (no offset).
    let mut kept = Vec::new();
    for j in 0..height {
        for i in 0..width {
            let (cx, cy) = (x0 + i as f64 + 0.5, y0 + j as f64 + 0.5);
            let inside = cx >= win.x + inset && cx <= win.x + win.width - inset && cy >= win.y + inset
                && cy <= win.y + win.height - inset;
            let rest = cx >= p.x - inset && cx <= p.x + p.width + inset && cy >= p.y - inset && cy <= p.y + p.height + inset;
            if inside && !rest {
                kept.push((j * width + i, (cx - win.x) * sx - 0.5, (cy - win.y) * sy - 0.5));
            }
        }
    }
    let sample = |u: f64, v: f64| {
        let (u, v) = (u.clamp(0.0, (w - 1) as f64), v.clamp(0.0, (h - 1) as f64));
        let (x, y) = (u.floor() as usize, v.floor() as usize);
        let (x1, y1, fx, fy) = ((x + 1).min(w - 1), (y + 1).min(h - 1), u - x as f64, v - y as f64);
        let at = |x: usize, y: usize| b.bg[y * w + x];
        (at(x, y) * (1.0 - fx) + at(x1, y) * fx) * (1.0 - fy) + (at(x, y1) * (1.0 - fx) + at(x1, y1) * fx) * fy
    };
    let c: Vec<f64> = kept.iter().map(|k| cap[k.0]).collect();
    let (score, (ox, oy)) = SHOWN_OFFSETS
        .iter()
        .flat_map(|&ox| SHOWN_OFFSETS.iter().map(move |&oy| (ox, oy)))
        .map(|(ox, oy)| (ncc(&c, &kept.iter().map(|k| sample(k.1 + ox, k.2 + oy)).collect::<Vec<_>>()), (ox, oy)))
        .max_by(|a, b| a.0.total_cmp(&b.0))?;
    let core: std::collections::HashSet<(usize, usize)> = body(&b.alpha, BODY_ERODE).into_iter().collect();
    let (mut diff, mut seen, mut cap_core, mut slice_core) = (Vec::new(), 0usize, 0.0, 0.0);
    for &(i, u, v) in &kept {
        let (u, v) = (u + ox, v + oy);
        let (bx, by) = ((u + 0.5).floor() - f64::from(gx), (v + 0.5).floor() - f64::from(ypos));
        if !((0.0..n as f64).contains(&bx) && (0.0..n as f64).contains(&by)) {
            continue;
        }
        let (bx, by) = (bx as usize, by as usize);
        if b.alpha[by * n + bx] >= BODY_ALPHA {
            diff.push((cap[i] - sample(u, v)).abs());
        }
        if core.contains(&(bx, by)) {
            seen += 1;
            cap_core += cap[i];
            slice_core += b.slice[by * n + bx];
        }
    }
    let all = b.alpha.iter().filter(|&&a| a >= BODY_ALPHA).count();
    let whole = !diff.is_empty() && 2 * diff.len() >= all && 2 * seen >= core.len() && slice_core > 0.0;
    let (mad, dark, texture) = if whole {
        (diff.iter().sum::<f64>() / diff.len() as f64, cap_core / slice_core, slice_core / seen as f64)
    } else {
        (f64::INFINITY, f64::INFINITY, f64::INFINITY)
    };
    let ok = score >= SHOWN_NCC && mad <= SHOWN_GAP && dark <= DARK_BODY && texture >= DARK_FLOOR;
    Some(Shown { ncc: score, mad, dark, texture, ok })
}
