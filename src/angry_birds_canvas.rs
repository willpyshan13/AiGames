//! 《怒鸟弹弓》60-FPS 抗锯齿矢量渲染引擎（纯 Rust RGBA8 光栅化）。
//! 严格还原已确认设计稿 `design_angry_birds_battle.png` 与 `design_angry_birds_levels.png`。

use crate::angry_birds_game::{
    level_def, AbBiome, AngryBirdsGame, BannerSpec, BirdKind, BlockBody, BlockMat, BoulderBody,
    ParticleKind, PigBody, PigKind, TurnPhase, DESIGN_H, DESIGN_W, GROUND_Y, SLING_X, SLING_Y,
};
use std::f32::consts::PI;

pub const AB_CW: usize = 1176; // 0.75× of 1568 design width
pub const AB_CH: usize = 540;  // 0.75× of 720 design height
const S: f32 = 0.75;

pub const THUMB_W: usize = 240;
pub const THUMB_H: usize = 120;
pub const PORTRAIT_SZ: usize = 64;
pub const ICON_SZ: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudIcon {
    Back,
    Retry,
    Zoom,
}

#[derive(Clone, Copy, Debug)]
struct Rgba {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}

impl Rgba {
    const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }
    const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
    fn lerp(self, other: Self, t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        let inv = 1.0 - t;
        Self {
            r: (self.r as f32 * inv + other.r as f32 * t + 0.5) as u8,
            g: (self.g as f32 * inv + other.g as f32 * t + 0.5) as u8,
            b: (self.b as f32 * inv + other.b as f32 * t + 0.5) as u8,
            a: (self.a as f32 * inv + other.a as f32 * t + 0.5) as u8,
        }
    }
}

struct AbCanvas {
    w: usize,
    h: usize,
    data: Vec<u8>,
}

impl AbCanvas {
    fn new(w: usize, h: usize, clear: Rgba) -> Self {
        let mut data = vec![0u8; w * h * 4];
        for px in data.chunks_exact_mut(4) {
            px[0] = clear.r;
            px[1] = clear.g;
            px[2] = clear.b;
            px[3] = clear.a;
        }
        Self { w, h, data }
    }

    fn from_buf(w: usize, h: usize, data: Vec<u8>) -> Self {
        Self { w, h, data }
    }

    #[inline]
    fn blend_px(&mut self, x: i32, y: i32, c: Rgba, cov: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let sa = (c.a as f32 / 255.0) * cov.clamp(0.0, 1.0);
        if sa <= 0.002 {
            return;
        }
        let idx = (y as usize * self.w + x as usize) * 4;
        let da = self.data[idx + 3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 1e-4 {
            return;
        }
        let inv = 1.0 - sa;
        if da > 0.995 {
            self.data[idx] = (self.data[idx] as f32 * inv + c.r as f32 * sa + 0.5) as u8;
            self.data[idx + 1] = (self.data[idx + 1] as f32 * inv + c.g as f32 * sa + 0.5) as u8;
            self.data[idx + 2] = (self.data[idx + 2] as f32 * inv + c.b as f32 * sa + 0.5) as u8;
            self.data[idx + 3] = 255;
        } else {
            self.data[idx] = ((self.data[idx] as f32 * da * inv + c.r as f32 * sa) / out_a + 0.5) as u8;
            self.data[idx + 1] = ((self.data[idx + 1] as f32 * da * inv + c.g as f32 * sa) / out_a + 0.5) as u8;
            self.data[idx + 2] = ((self.data[idx + 2] as f32 * da * inv + c.b as f32 * sa) / out_a + 0.5) as u8;
            self.data[idx + 3] = (out_a * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        }
    }

    fn fill_vgrad_rect(&mut self, x0: f32, y0: f32, w: f32, h: f32, stops: &[(f32, Rgba)]) {
        let min_x = x0.floor().max(0.0) as i32;
        let max_x = (x0 + w).ceil().min(self.w as f32) as i32;
        let min_y = y0.floor().max(0.0) as i32;
        let max_y = (y0 + h).ceil().min(self.h as f32) as i32;
        for y in min_y..max_y {
            let t = ((y as f32 + 0.5 - y0) / h.max(1.0)).clamp(0.0, 1.0);
            let col = sample_stops(stops, t);
            for x in min_x..max_x {
                let idx = (y as usize * self.w + x as usize) * 4;
                self.data[idx] = col.r;
                self.data[idx + 1] = col.g;
                self.data[idx + 2] = col.b;
                self.data[idx + 3] = col.a;
            }
        }
    }

    fn fill_radial_glow(&mut self, cx: f32, cy: f32, radius: f32, inner: Rgba, outer: Rgba) {
        let min_x = (cx - radius).floor().max(0.0) as i32;
        let max_x = (cx + radius).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (cy - radius).floor().max(0.0) as i32;
        let max_y = (cy + radius).ceil().min(self.h as f32 - 1.0) as i32;
        let r_inv = 1.0 / radius.max(1.0);
        for y in min_y..=max_y {
            let dy = y as f32 + 0.5 - cy;
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let t = (dx.hypot(dy) * r_inv).clamp(0.0, 1.0);
                if t >= 1.0 {
                    continue;
                }
                let col = inner.lerp(outer, t);
                self.blend_px(x, y, col, 1.0);
            }
        }
    }

    fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Rgba) {
        let min_x = x.floor().max(0.0) as i32;
        let max_x = (x + w).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = y.floor().max(0.0) as i32;
        let max_y = (y + h).ceil().min(self.h as f32 - 1.0) as i32;
        for py in min_y..=max_y {
            let cy = (py as f32 + 1.0).min(y + h) - (py as f32).max(y);
            if cy <= 0.0 {
                continue;
            }
            for px in min_x..=max_x {
                let cx = (px as f32 + 1.0).min(x + w) - (px as f32).max(x);
                if cx > 0.0 {
                    self.blend_px(px, py, c, cx * cy);
                }
            }
        }
    }

    fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgba) {
        let pad = r + 1.5;
        let min_x = (cx - pad).floor().max(0.0) as i32;
        let max_x = (cx + pad).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (cy - pad).floor().max(0.0) as i32;
        let max_y = (cy + pad).ceil().min(self.h as f32 - 1.0) as i32;
        for y in min_y..=max_y {
            let dy = y as f32 + 0.5 - cy;
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let d = dx.hypot(dy) - r;
                if d < 0.7 {
                    self.blend_px(x, y, c, (0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }

    fn fill_circle_grad(&mut self, cx: f32, cy: f32, r: f32, lx: f32, ly: f32, stops: &[(f32, Rgba)]) {
        let pad = r + 1.5;
        let min_x = (cx - pad).floor().max(0.0) as i32;
        let max_x = (cx + pad).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (cy - pad).floor().max(0.0) as i32;
        let max_y = (cy + pad).ceil().min(self.h as f32 - 1.0) as i32;
        for y in min_y..=max_y {
            let dy = y as f32 + 0.5 - cy;
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let d = dx.hypot(dy) - r;
                if d < 0.7 {
                    let gx = x as f32 + 0.5 - lx;
                    let gy = y as f32 + 0.5 - ly;
                    let t = (gx.hypot(gy) / (r * 1.15).max(1.0)).clamp(0.0, 1.0);
                    self.blend_px(x, y, sample_stops(stops, t), (0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }

    fn stroke_circle(&mut self, cx: f32, cy: f32, r: f32, width: f32, c: Rgba) {
        let hw = (width * 0.5).max(0.5);
        let pad = r + hw + 1.5;
        let min_x = (cx - pad).floor().max(0.0) as i32;
        let max_x = (cx + pad).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (cy - pad).floor().max(0.0) as i32;
        let max_y = (cy + pad).ceil().min(self.h as f32 - 1.0) as i32;
        for y in min_y..=max_y {
            let dy = y as f32 + 0.5 - cy;
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let d = (dx.hypot(dy) - r).abs() - hw;
                if d < 0.7 {
                    self.blend_px(x, y, c, (0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }

    fn fill_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, c: Rgba) {
        let (s, co) = rot.sin_cos();
        let pad = rx.max(ry) + 1.5;
        let min_x = (cx - pad).floor().max(0.0) as i32;
        let max_x = (cx + pad).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (cy - pad).floor().max(0.0) as i32;
        let max_y = (cy + pad).ceil().min(self.h as f32 - 1.0) as i32;
        let rx_i = 1.0 / rx.max(0.5);
        let ry_i = 1.0 / ry.max(0.5);
        for y in min_y..=max_y {
            let dy = y as f32 + 0.5 - cy;
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let lx = (dx * co + dy * s) * rx_i;
                let ly = (-dx * s + dy * co) * ry_i;
                let k = lx.hypot(ly);
                let d = (k - 1.0) * rx.min(ry);
                if d < 0.7 {
                    self.blend_px(x, y, c, (0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }

    fn fill_ellipse_grad(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, stops: &[(f32, Rgba)]) {
        let (s, co) = rot.sin_cos();
        let pad = rx.max(ry) + 1.5;
        let min_x = (cx - pad).floor().max(0.0) as i32;
        let max_x = (cx + pad).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (cy - pad).floor().max(0.0) as i32;
        let max_y = (cy + pad).ceil().min(self.h as f32 - 1.0) as i32;
        let rx_i = 1.0 / rx.max(0.5);
        let ry_i = 1.0 / ry.max(0.5);
        for y in min_y..=max_y {
            let dy = y as f32 + 0.5 - cy;
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let lx = (dx * co + dy * s) * rx_i;
                let ly = (-dx * s + dy * co) * ry_i;
                let k = lx.hypot(ly);
                let d = (k - 1.0) * rx.min(ry);
                if d < 0.7 {
                    let gdist = ((lx + 0.25).hypot(ly + 0.30) / 1.25).clamp(0.0, 1.0);
                    self.blend_px(x, y, sample_stops(stops, gdist), (0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }

    fn stroke_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rot: f32, width: f32, c: Rgba) {
        let (s, co) = rot.sin_cos();
        let hw = (width * 0.5).max(0.5);
        let pad = rx.max(ry) + hw + 1.5;
        let min_x = (cx - pad).floor().max(0.0) as i32;
        let max_x = (cx + pad).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (cy - pad).floor().max(0.0) as i32;
        let max_y = (cy + pad).ceil().min(self.h as f32 - 1.0) as i32;
        let rx_i = 1.0 / rx.max(0.5);
        let ry_i = 1.0 / ry.max(0.5);
        for y in min_y..=max_y {
            let dy = y as f32 + 0.5 - cy;
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let lx = (dx * co + dy * s) * rx_i;
                let ly = (-dx * s + dy * co) * ry_i;
                let k = lx.hypot(ly);
                let d = ((k - 1.0) * rx.min(ry)).abs() - hw;
                if d < 0.7 {
                    self.blend_px(x, y, c, (0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }

    fn draw_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, width: f32, c: Rgba) {
        let r = (width * 0.5).max(0.5);
        let pad = r + 1.5;
        let min_x = (x0.min(x1) - pad).floor().max(0.0) as i32;
        let max_x = (x0.max(x1) + pad).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (y0.min(y1) - pad).floor().max(0.0) as i32;
        let max_y = (y0.max(y1) + pad).ceil().min(self.h as f32 - 1.0) as i32;
        let dx = x1 - x0;
        let dy = y1 - y0;
        let len2 = dx * dx + dy * dy;
        for y in min_y..=max_y {
            let py = y as f32 + 0.5;
            for x in min_x..=max_x {
                let px = x as f32 + 0.5;
                let t = if len2 > 1e-4 {
                    (((px - x0) * dx + (py - y0) * dy) / len2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let d = (px - (x0 + dx * t)).hypot(py - (y0 + dy * t)) - r;
                if d < 0.7 {
                    self.blend_px(x, y, c, (0.5 - d).clamp(0.0, 1.0));
                }
            }
        }
    }

    fn fill_arc_ring(&mut self, cx: f32, cy: f32, r: f32, width: f32, start_a: f32, end_a: f32, c: Rgba) {
        let steps = 20;
        let mut px = cx + start_a.cos() * r;
        let mut py = cy + start_a.sin() * r;
        for i in 1..=steps {
            let a = start_a + (end_a - start_a) * (i as f32 / steps as f32);
            let nx = cx + a.cos() * r;
            let ny = cy + a.sin() * r;
            self.draw_line(px, py, nx, ny, width, c);
            px = nx;
            py = ny;
        }
    }

    fn fill_triangle(&mut self, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), c: Rgba) {
        self.fill_polygon(&[p0, p1, p2], c);
    }

    fn fill_polygon(&mut self, pts: &[(f32, f32)], c: Rgba) {
        if pts.len() < 3 {
            return;
        }
        let mut min_x = f32::MAX;
        let mut max_x = f32::MIN;
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        for &(x, y) in pts {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let x0 = (min_x - 1.0).floor().max(0.0) as i32;
        let x1 = (max_x + 1.0).ceil().min(self.w as f32 - 1.0) as i32;
        let y0 = (min_y - 1.0).floor().max(0.0) as i32;
        let y1 = (max_y + 1.0).ceil().min(self.h as f32 - 1.0) as i32;
        for y in y0..=y1 {
            let py = y as f32 + 0.5;
            for x in x0..=x1 {
                let px = x as f32 + 0.5;
                let mut inside = false;
                let mut min_d = f32::MAX;
                let mut j = pts.len() - 1;
                for i in 0..pts.len() {
                    let (xi, yi) = pts[i];
                    let (xj, yj) = pts[j];
                    if ((yi > py) != (yj > py))
                        && (px < (xj - xi) * (py - yi) / ((yj - yi).abs().max(1e-6) * (yj - yi).signum()) + xi)
                    {
                        inside = !inside;
                    }
                    let d = point_seg_dist(px, py, xi, yi, xj, yj);
                    if d < min_d {
                        min_d = d;
                    }
                    j = i;
                }
                let sd = if inside { -min_d } else { min_d };
                if sd < 0.7 {
                    self.blend_px(x, y, c, (0.5 - sd).clamp(0.0, 1.0));
                }
            }
        }
    }

    fn stroke_polygon(&mut self, pts: &[(f32, f32)], width: f32, c: Rgba) {
        for i in 0..pts.len() {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            self.draw_line(a.0, a.1, b.0, b.1, width, c);
        }
    }

    fn fill_rot_round_rect_vgrad(
        &mut self,
        cx: f32,
        cy: f32,
        w: f32,
        h: f32,
        rot: f32,
        radius: f32,
        c_top: Rgba,
        c_mid: Rgba,
        c_bot: Rgba,
        border: Option<(f32, Rgba)>,
    ) {
        let (s, co) = rot.sin_cos();
        let hw = w * 0.5;
        let hh = h * 0.5;
        let r = radius.min(hw).min(hh);
        let bw = border.map(|b| b.0).unwrap_or(0.0);
        let pad = hw.hypot(hh) + bw + 2.0;
        let min_x = (cx - pad).floor().max(0.0) as i32;
        let max_x = (cx + pad).ceil().min(self.w as f32 - 1.0) as i32;
        let min_y = (cy - pad).floor().max(0.0) as i32;
        let max_y = (cy + pad).ceil().min(self.h as f32 - 1.0) as i32;
        for y in min_y..=max_y {
            let dy = y as f32 + 0.5 - cy;
            for x in min_x..=max_x {
                let dx = x as f32 + 0.5 - cx;
                let lx = dx * co + dy * s;
                let ly = -dx * s + dy * co;
                let qx = lx.abs() - (hw - r);
                let qy = ly.abs() - (hh - r);
                let d = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
                if d < bw * 0.5 + 0.7 {
                    let t = ((ly + hh) / h.max(1.0)).clamp(0.0, 1.0);
                    let fill_col = if t < 0.5 {
                        c_top.lerp(c_mid, t * 2.0)
                    } else {
                        c_mid.lerp(c_bot, (t - 0.5) * 2.0)
                    };
                    if d <= -bw * 0.5 {
                        self.blend_px(x, y, fill_col, 1.0);
                    } else {
                        let fill_cov = (0.5 - d).clamp(0.0, 1.0);
                        self.blend_px(x, y, fill_col, fill_cov);
                        if let Some((b_width, b_col)) = border {
                            let bd = d.abs() - b_width * 0.5;
                            if bd < 0.7 {
                                self.blend_px(x, y, b_col, (0.5 - bd).clamp(0.0, 1.0));
                            }
                        }
                    }
                }
            }
        }
    }

    fn fill_hill_band(&mut self, pts: &[(f32, f32)], scale: f32, c: Rgba) {
        let mut samples = vec![self.h as f32; self.w];
        for seg in 0..(pts.len() - 1) {
            let (px, py) = pts[seg];
            let (nx, ny) = pts[seg + 1];
            let cx = (px + nx) * 0.5;
            let cy = (py + ny) * 0.5 - 22.0;
            for step in 0..=80 {
                let t = step as f32 / 80.0;
                let u = 1.0 - t;
                let x = (u * u * px + 2.0 * u * t * cx + t * t * nx) * scale;
                let y = (u * u * py + 2.0 * u * t * cy + t * t * ny) * scale;
                let xi = x.round() as i32;
                if xi >= 0 && xi < self.w as i32 {
                    samples[xi as usize] = samples[xi as usize].min(y);
                }
            }
        }
        // Fill small gaps by linear interpolation
        let mut last = samples[0];
        for v in &mut samples {
            if *v >= self.h as f32 - 0.5 {
                *v = last;
            } else {
                last = *v;
            }
        }
        for x in 0..self.w {
            let top = samples[x];
            let start = top.floor().max(0.0) as i32;
            for y in start..self.h as i32 {
                let cov = (y as f32 + 1.0 - top).clamp(0.0, 1.0);
                self.blend_px(x as i32, y, c, cov);
            }
        }
    }
}

fn sample_stops(stops: &[(f32, Rgba)], t: f32) -> Rgba {
    if stops.is_empty() {
        return Rgba::rgb(255, 255, 255);
    }
    if t <= stops[0].0 {
        return stops[0].1;
    }
    for i in 0..(stops.len() - 1) {
        let (t0, c0) = stops[i];
        let (t1, c1) = stops[i + 1];
        if t <= t1 {
            return c0.lerp(c1, (t - t0) / (t1 - t0).max(1e-5));
        }
    }
    stops.last().unwrap().1
}

#[inline]
fn point_seg_dist(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len2 = dx * dx + dy * dy;
    let t = if len2 > 1e-4 {
        (((px - x0) * dx + (py - y0) * dy) / len2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (px - (x0 + dx * t)).hypot(py - (y0 + dy * t))
}

fn draw_cloud(c: &mut AbCanvas, cx: f32, cy: f32, scale: f32, alpha: u8) {
    c.fill_ellipse(
        cx,
        cy + 12.0 * scale,
        68.0 * scale,
        16.0 * scale,
        0.0,
        Rgba::rgba(217, 238, 252, alpha),
    );
    let puffs = [
        (-46.0, 2.0, 26.0, 18.0),
        (-18.0, -12.0, 34.0, 26.0),
        (16.0, -15.0, 38.0, 29.0),
        (46.0, -2.0, 28.0, 20.0),
        (66.0, 7.0, 18.0, 12.0),
    ];
    for (ox, oy, rx, ry) in puffs {
        c.fill_ellipse_grad(
            cx + ox * scale,
            cy + oy * scale,
            rx * scale,
            ry * scale,
            0.0,
            &[
                (0.0, Rgba::rgba(255, 255, 255, alpha)),
                (0.75, Rgba::rgba(244, 250, 255, alpha)),
                (1.0, Rgba::rgba(224, 241, 252, alpha)),
            ],
        );
    }
}

fn draw_bg_tree(c: &mut AbCanvas, x: f32, y: f32, sc: f32, col: Rgba, hi: Rgba) {
    c.fill_rect(x - 4.0 * sc, y - 22.0 * sc, 8.0 * sc, 26.0 * sc, Rgba::rgb(110, 76, 48));
    c.fill_circle(x, y - 34.0 * sc, 22.0 * sc, col);
    c.fill_circle(x - 6.0 * sc, y - 41.0 * sc, 12.0 * sc, hi);
}

// =====================================================================
// Static Pre-Baked Backgrounds
// =====================================================================

pub fn render_battle_bg(biome: AbBiome) -> Vec<u8> {
    let mut c = AbCanvas::new(AB_CW, AB_CH, Rgba::rgb(94, 184, 240));
    let gy = GROUND_Y * S;

    match biome {
        AbBiome::Meadow => {
            c.fill_vgrad_rect(
                0.0,
                0.0,
                AB_CW as f32,
                gy + 4.0,
                &[
                    (0.0, Rgba::rgb(60, 157, 227)),
                    (0.45, Rgba::rgb(126, 203, 248)),
                    (0.84, Rgba::rgb(207, 240, 254)),
                    (1.0, Rgba::rgb(244, 251, 230)),
                ],
            );
            c.fill_radial_glow(
                340.0 * S,
                128.0 * S,
                320.0 * S,
                Rgba::rgba(255, 253, 224, 235),
                Rgba::rgba(255, 245, 190, 0),
            );
            draw_cloud(&mut c, 190.0 * S, 152.0 * S, 1.05 * S, 240);
            draw_cloud(&mut c, 605.0 * S, 122.0 * S, 1.25 * S, 242);
            draw_cloud(&mut c, 1045.0 * S, 148.0 * S, 1.10 * S, 240);
            draw_cloud(&mut c, 1410.0 * S, 182.0 * S, 0.88 * S, 218);
            draw_cloud(&mut c, 820.0 * S, 210.0 * S, 0.65 * S, 184);
            c.fill_hill_band(&[(0.0, 440.0), (260.0, 390.0), (560.0, 450.0), (880.0, 378.0), (1220.0, 438.0), (1568.0, 388.0)], S, Rgba::rgb(139, 207, 199));
            let castle = Rgba::rgb(115, 185, 178);
            c.fill_rect(855.0 * S, 344.0 * S, 48.0 * S, 36.0 * S, castle);
            c.fill_rect(849.0 * S, 326.0 * S, 14.0 * S, 54.0 * S, castle);
            c.fill_rect(894.0 * S, 330.0 * S, 14.0 * S, 50.0 * S, castle);
            c.fill_triangle((847.0 * S, 326.0 * S), (856.0 * S, 308.0 * S), (865.0 * S, 326.0 * S), castle);
            c.fill_triangle((892.0 * S, 330.0 * S), (901.0 * S, 314.0 * S), (910.0 * S, 330.0 * S), castle);
            c.fill_hill_band(&[(0.0, 488.0), (220.0, 442.0), (490.0, 505.0), (760.0, 466.0), (1080.0, 502.0), (1390.0, 452.0), (1568.0, 486.0)], S, Rgba::rgb(95, 194, 118));
            draw_bg_tree(&mut c, 360.0 * S, 502.0 * S, 0.92 * S, Rgba::rgb(59, 166, 90), Rgba::rgb(92, 209, 120));
            draw_bg_tree(&mut c, 425.0 * S, 514.0 * S, 0.72 * S, Rgba::rgb(47, 148, 79), Rgba::rgb(78, 192, 106));
            draw_bg_tree(&mut c, 740.0 * S, 496.0 * S, 0.85 * S, Rgba::rgb(59, 166, 90), Rgba::rgb(92, 209, 120));
            draw_bg_tree(&mut c, 1505.0 * S, 505.0 * S, 1.05 * S, Rgba::rgb(59, 166, 90), Rgba::rgb(92, 209, 120));
            c.fill_hill_band(&[(0.0, 548.0), (310.0, 520.0), (640.0, 558.0), (980.0, 535.0), (1340.0, 552.0), (1568.0, 530.0)], S, Rgba::rgb(72, 181, 91));
            c.fill_ellipse(230.0 * S, gy + 2.0, 135.0 * S, 18.0 * S, 0.0, Rgba::rgb(86, 201, 80));
            c.fill_vgrad_rect(0.0, gy, AB_CW as f32, AB_CH as f32 - gy, &[
                (0.0, Rgba::rgb(106, 217, 91)),
                (0.11, Rgba::rgb(68, 181, 71)),
                (0.19, Rgba::rgb(156, 102, 57)),
                (0.45, Rgba::rgb(122, 75, 40)),
                (1.0, Rgba::rgb(84, 50, 25)),
            ]);
            c.fill_rect(0.0, gy + 11.0 * S, AB_CW as f32, 9.0 * S, Rgba::rgb(61, 166, 64));
            let mut x = 0.0;
            while x < DESIGN_W {
                c.fill_ellipse((x + 24.0) * S, gy + 13.0 * S, 22.0 * S, 11.0 * S, 0.0, Rgba::rgb(82, 196, 75));
                x += 48.0;
            }
            c.fill_rect(0.0, gy, AB_CW as f32, 11.0 * S, Rgba::rgb(88, 206, 80));
            c.fill_rect(0.0, gy, AB_CW as f32, 3.0 * S, Rgba::rgb(122, 228, 106));
            let peb = Rgba::rgb(96, 59, 32);
            for (px, py, rx, ry) in [(110.0, 645.0, 9.0, 5.0), (290.0, 668.0, 13.0, 6.0), (520.0, 648.0, 11.0, 5.0), (780.0, 675.0, 14.0, 7.0), (1040.0, 642.0, 10.0, 5.0), (1260.0, 672.0, 12.0, 6.0), (1460.0, 650.0, 9.0, 5.0)] {
                c.fill_ellipse(px * S, py * S, rx * S, ry * S, 0.1, peb);
            }
        }
        AbBiome::Canyon => {
            c.fill_vgrad_rect(0.0, 0.0, AB_CW as f32, gy + 4.0, &[
                (0.0, Rgba::rgb(194, 65, 12)),
                (0.38, Rgba::rgb(249, 115, 22)),
                (0.75, Rgba::rgb(253, 186, 116)),
                (1.0, Rgba::rgb(254, 243, 199)),
            ]);
            c.fill_radial_glow(360.0 * S, 240.0 * S, 280.0 * S, Rgba::rgba(255, 247, 205, 220), Rgba::rgba(251, 146, 60, 0));
            c.fill_circle(360.0 * S, 240.0 * S, 54.0 * S, Rgba::rgba(254, 240, 138, 215));
            draw_cloud(&mut c, 240.0 * S, 150.0 * S, 1.0 * S, 125);
            draw_cloud(&mut c, 940.0 * S, 132.0 * S, 1.2 * S, 110);
            // Distant flat-topped mesas
            let mesa_far = Rgba::rgb(194, 92, 42);
            c.fill_polygon(&[(180.0 * S, gy), (240.0 * S, 360.0 * S), (460.0 * S, 360.0 * S), (520.0 * S, gy)], mesa_far);
            c.fill_polygon(&[(760.0 * S, gy), (830.0 * S, 326.0 * S), (1080.0 * S, 326.0 * S), (1160.0 * S, gy)], mesa_far);
            c.fill_hill_band(&[(0.0, 480.0), (290.0, 446.0), (620.0, 502.0), (960.0, 460.0), (1320.0, 492.0), (1568.0, 456.0)], S, Rgba::rgb(154, 52, 18));
            c.fill_hill_band(&[(0.0, 540.0), (340.0, 514.0), (740.0, 554.0), (1140.0, 522.0), (1568.0, 544.0)], S, Rgba::rgb(124, 45, 18));
            // Canyon layered ochre ground
            c.fill_vgrad_rect(0.0, gy, AB_CW as f32, AB_CH as f32 - gy, &[
                (0.0, Rgba::rgb(217, 119, 6)),
                (0.18, Rgba::rgb(180, 83, 9)),
                (0.55, Rgba::rgb(146, 64, 14)),
                (1.0, Rgba::rgb(92, 36, 12)),
            ]);
            c.fill_rect(0.0, gy, AB_CW as f32, 4.0 * S, Rgba::rgb(251, 191, 36));
            c.fill_rect(0.0, gy + 36.0 * S, AB_CW as f32, 6.0 * S, Rgba::rgba(120, 53, 15, 140));
            c.fill_rect(0.0, gy + 74.0 * S, AB_CW as f32, 7.0 * S, Rgba::rgba(69, 26, 3, 145));
        }
        AbBiome::Glacier => {
            c.fill_vgrad_rect(0.0, 0.0, AB_CW as f32, gy + 4.0, &[
                (0.0, Rgba::rgb(15, 23, 42)),
                (0.35, Rgba::rgb(30, 58, 138)),
                (0.76, Rgba::rgb(56, 189, 248)),
                (1.0, Rgba::rgb(224, 242, 254)),
            ]);
            // Subtle arctic stars in upper sky
            for i in 0..42 {
                let sx = ((i * 251 + 43) % 1568) as f32 * S;
                let sy = ((i * 67 + 19) % 210) as f32 * S;
                let r = if i % 6 == 0 { 1.8 } else { 1.1 } * S;
                let a = (95 + (i % 4) * 32).min(210) as u8;
                c.fill_circle(sx, sy, r, Rgba::rgba(224, 242, 254, a));
            }
            // Smooth luminous emerald-cyan aurora curtains
            let aurora_w = AB_CW as i32;
            for band in 0..2 {
                let base_y = if band == 0 { 128.0 } else { 176.0 } * S;
                let amp = if band == 0 { 26.0 } else { 20.0 } * S;
                let freq = if band == 0 { 0.0052 } else { 0.0041 };
                let phase = if band == 0 { 0.4 } else { 2.3 };
                let half_h = if band == 0 { 64.0 } else { 50.0 } * S;
                let col_top = if band == 0 { Rgba::rgb(52, 211, 153) } else { Rgba::rgb(56, 189, 248) };
                let col_bot = if band == 0 { Rgba::rgb(45, 212, 191) } else { Rgba::rgb(129, 140, 248) };
                for px in 0..aurora_w {
                    let xf = px as f32 / S;
                    let cy = base_y + (xf * freq + phase).sin() * amp + (xf * 0.011 + phase * 1.7).cos() * (8.0 * S);
                    let shimmer = 0.72 + 0.28 * (xf * 0.019 + band as f32 * 1.5).sin();
                    let edge_fade = ((xf / 160.0).min(1.0) * ((1568.0 - xf) / 160.0).min(1.0)).clamp(0.0, 1.0);
                    let y_start = (cy - half_h).max(0.0) as i32;
                    let y_end = (cy + half_h * 0.42).min(gy) as i32;
                    for py in y_start..=y_end {
                        let d = (py as f32 - cy) / half_h;
                        // Bright lower edge fading smoothly upward like real curtains
                        let fall = if d <= 0.0 {
                            (1.0 + d).clamp(0.0, 1.0).powi(2)
                        } else {
                            (1.0 - d / 0.42).clamp(0.0, 1.0).powi(2)
                        };
                        let alpha = (fall * 0.34 * shimmer * edge_fade).clamp(0.0, 1.0);
                        if alpha > 0.006 {
                            let mix_t = ((d + 1.0) * 0.5).clamp(0.0, 1.0);
                            let col = col_top.lerp(col_bot, mix_t);
                            c.blend_px(px, py, col, alpha);
                        }
                    }
                }
            }
            // Jagged snow-capped peaks
            let peak_col = Rgba::rgb(148, 197, 224);
            let cap_col = Rgba::rgb(240, 249, 255);
            for (px, py, hw) in [(260.0, 310.0, 190.0), (700.0, 268.0, 220.0), (1180.0, 298.0, 210.0), (1490.0, 340.0, 150.0)] {
                c.fill_triangle(((px - hw) * S, gy), (px * S, py * S), ((px + hw) * S, gy), peak_col);
                c.fill_triangle(((px - hw * 0.34) * S, (py + (gy / S - py) * 0.34) * S), (px * S, py * S), ((px + hw * 0.34) * S, (py + (gy / S - py) * 0.34) * S), cap_col);
            }
            c.fill_hill_band(&[(0.0, 520.0), (360.0, 480.0), (780.0, 528.0), (1220.0, 486.0), (1568.0, 518.0)], S, Rgba::rgb(125, 211, 252));
            // Crisp snow crust + glacial ice cross-section
            c.fill_vgrad_rect(0.0, gy, AB_CW as f32, AB_CH as f32 - gy, &[
                (0.0, Rgba::rgb(240, 249, 255)),
                (0.16, Rgba::rgb(186, 230, 253)),
                (0.35, Rgba::rgb(56, 189, 248)),
                (1.0, Rgba::rgb(3, 105, 161)),
            ]);
            c.fill_rect(0.0, gy, AB_CW as f32, 4.0 * S, Rgba::rgb(255, 255, 255));
        }
        AbBiome::Volcano => {
            c.fill_vgrad_rect(0.0, 0.0, AB_CW as f32, gy + 4.0, &[
                (0.0, Rgba::rgb(42, 10, 24)),
                (0.42, Rgba::rgb(127, 29, 29)),
                (0.78, Rgba::rgb(234, 88, 12)),
                (1.0, Rgba::rgb(253, 186, 116)),
            ]);
            c.fill_radial_glow(820.0 * S, 360.0 * S, 320.0 * S, Rgba::rgba(251, 146, 60, 110), Rgba::rgba(234, 88, 12, 0));
            // Twin volcano cones with glowing crater vents and continuous lava rivers
            let volc = Rgba::rgb(52, 20, 25);
            c.fill_radial_glow(555.0 * S, 316.0 * S, 92.0 * S, Rgba::rgba(251, 146, 60, 145), Rgba::rgba(234, 88, 12, 0));
            c.fill_polygon(&[(360.0 * S, gy), (520.0 * S, 320.0 * S), (590.0 * S, 320.0 * S), (750.0 * S, gy)], volc);
            // Left volcano lava stream reaching cleanly into ridge
            c.fill_polygon(
                &[
                    (534.0 * S, 320.0 * S),
                    (576.0 * S, 320.0 * S),
                    (580.0 * S, 378.0 * S),
                    (606.0 * S, 444.0 * S),
                    (638.0 * S, 514.0 * S),
                    (592.0 * S, 518.0 * S),
                    (568.0 * S, 456.0 * S),
                    (546.0 * S, 392.0 * S),
                ],
                Rgba::rgba(234, 88, 12, 225),
            );
            c.fill_polygon(
                &[
                    (544.0 * S, 320.0 * S),
                    (566.0 * S, 320.0 * S),
                    (571.0 * S, 376.0 * S),
                    (594.0 * S, 444.0 * S),
                    (618.0 * S, 514.0 * S),
                    (602.0 * S, 516.0 * S),
                    (578.0 * S, 452.0 * S),
                    (556.0 * S, 388.0 * S),
                ],
                Rgba::rgba(253, 224, 71, 210),
            );
            c.fill_radial_glow(1180.0 * S, 292.0 * S, 108.0 * S, Rgba::rgba(251, 146, 60, 155), Rgba::rgba(234, 88, 12, 0));
            c.fill_polygon(&[(960.0 * S, gy), (1140.0 * S, 296.0 * S), (1220.0 * S, 296.0 * S), (1410.0 * S, gy)], volc);
            // Right volcano lava stream reaching cleanly into ridge
            c.fill_polygon(
                &[
                    (1156.0 * S, 296.0 * S),
                    (1204.0 * S, 296.0 * S),
                    (1190.0 * S, 368.0 * S),
                    (1162.0 * S, 434.0 * S),
                    (1148.0 * S, 502.0 * S),
                    (1106.0 * S, 500.0 * S),
                    (1134.0 * S, 430.0 * S),
                    (1154.0 * S, 364.0 * S),
                ],
                Rgba::rgba(234, 88, 12, 225),
            );
            c.fill_polygon(
                &[
                    (1168.0 * S, 296.0 * S),
                    (1192.0 * S, 296.0 * S),
                    (1178.0 * S, 368.0 * S),
                    (1154.0 * S, 434.0 * S),
                    (1134.0 * S, 500.0 * S),
                    (1120.0 * S, 498.0 * S),
                    (1142.0 * S, 430.0 * S),
                    (1162.0 * S, 364.0 * S),
                ],
                Rgba::rgba(253, 224, 71, 210),
            );
            // Glowing magma embers rising softly above craters
            for (ex, ey, er) in [(548.0, 294.0, 3.0), (566.0, 276.0, 2.2), (534.0, 268.0, 1.8), (1168.0, 268.0, 3.2), (1192.0, 250.0, 2.4), (1152.0, 244.0, 1.8)] {
                c.fill_circle(ex * S, ey * S, er * S, Rgba::rgba(254, 240, 138, 190));
            }
            c.fill_hill_band(&[(0.0, 505.0), (280.0, 466.0), (620.0, 520.0), (980.0, 480.0), (1340.0, 515.0), (1568.0, 476.0)], S, Rgba::rgb(46, 20, 26));
            // Obsidian ground with glowing feathered lava fissures
            c.fill_vgrad_rect(0.0, gy, AB_CW as f32, AB_CH as f32 - gy, &[
                (0.0, Rgba::rgb(51, 33, 36)),
                (0.18, Rgba::rgb(35, 22, 26)),
                (0.75, Rgba::rgb(24, 15, 18)),
                (1.0, Rgba::rgb(120, 28, 12)),
            ]);
            c.fill_rect(0.0, gy, AB_CW as f32, 3.5 * S, Rgba::rgb(251, 146, 60));
            for lx in [190.0, 540.0, 920.0, 1310.0] {
                c.fill_radial_glow(lx * S, gy + 64.0 * S, 96.0 * S, Rgba::rgba(249, 115, 22, 95), Rgba::rgba(234, 88, 12, 0));
                c.fill_ellipse(lx * S, gy + 64.0 * S, 70.0 * S, 7.5 * S, 0.03, Rgba::rgba(249, 115, 22, 165));
                c.fill_ellipse(lx * S, gy + 64.0 * S, 42.0 * S, 3.5 * S, 0.03, Rgba::rgba(253, 224, 71, 185));
            }
        }
        AbBiome::NightCastle => {
            // Exact 1:1 match to design_ab_60_boss.png!
            c.fill_vgrad_rect(0.0, 0.0, AB_CW as f32, gy + 4.0, &[
                (0.0, Rgba::rgb(16, 14, 46)),
                (0.38, Rgba::rgb(35, 29, 88)),
                (0.75, Rgba::rgb(74, 47, 130)),
                (1.0, Rgba::rgb(123, 79, 166)),
            ]);
            // Twinkling stars
            for i in 0..88 {
                let sx = ((i * 217 + 31) % 1568) as f32 * S;
                let sy = ((i * 83 + 17) % 380) as f32 * S;
                let r = if i % 7 == 0 { 2.4 } else if i % 3 == 0 { 1.5 } else { 1.0 } * S;
                let a = (102 + (i % 5) * 35).min(245) as u8;
                c.fill_circle(sx, sy, r, Rgba::rgba(255, 249, 210, a));
            }
            // Full moon + soft craters
            c.fill_radial_glow(360.0 * S, 148.0 * S, 240.0 * S, Rgba::rgba(255, 251, 214, 215), Rgba::rgba(139, 92, 246, 0));
            c.fill_circle(360.0 * S, 148.0 * S, 52.0 * S, Rgba::rgb(254, 249, 195));
            c.fill_circle(345.0 * S, 138.0 * S, 12.0 * S, Rgba::rgba(234, 179, 8, 48));
            c.fill_circle(378.0 * S, 162.0 * S, 8.0 * S, Rgba::rgba(234, 179, 8, 48));
            // Lavender translucent clouds
            for (cx, cy, sc, a) in [(210.0, 210.0, 1.15, 68), (680.0, 132.0, 1.05, 56), (1120.0, 168.0, 1.1, 52)] {
                c.fill_ellipse(cx * S, cy * S, 54.0 * sc * S, 18.0 * sc * S, 0.0, Rgba::rgba(196, 181, 253, a));
                c.fill_ellipse((cx - 24.0) * S, (cy - 10.0) * S, 32.0 * sc * S, 18.0 * sc * S, 0.0, Rgba::rgba(196, 181, 253, a));
                c.fill_ellipse((cx + 22.0) * S, (cy - 12.0) * S, 36.0 * sc * S, 20.0 * sc * S, 0.0, Rgba::rgba(196, 181, 253, a));
            }
            // Distant hills
            c.fill_hill_band(&[(0.0, 445.0), (290.0, 392.0), (580.0, 452.0), (900.0, 380.0), (1250.0, 435.0), (1568.0, 390.0)], S, Rgba::rgb(45, 39, 92));
            // Gothic royal castle anchored cleanly into midground ridge
            let cas = Rgba::rgb(34, 28, 74);
            c.fill_rect(620.0 * S, 315.0 * S, 92.0 * S, 195.0 * S, cas);
            c.fill_rect(606.0 * S, 286.0 * S, 24.0 * S, 224.0 * S, cas);
            c.fill_rect(698.0 * S, 294.0 * S, 24.0 * S, 216.0 * S, cas);
            c.fill_rect(648.0 * S, 260.0 * S, 34.0 * S, 62.0 * S, cas);
            c.fill_triangle((602.0 * S, 286.0 * S), (618.0 * S, 248.0 * S), (634.0 * S, 286.0 * S), cas);
            c.fill_triangle((644.0 * S, 260.0 * S), (665.0 * S, 214.0 * S), (686.0 * S, 260.0 * S), cas);
            c.fill_triangle((694.0 * S, 294.0 * S), (710.0 * S, 258.0 * S), (726.0 * S, 294.0 * S), cas);
            let win = Rgba::rgb(253, 224, 71);
            for (wx, wy) in [(614.0, 304.0), (614.0, 332.0), (661.0, 284.0), (661.0, 314.0), (661.0, 344.0), (706.0, 312.0), (706.0, 340.0)] {
                c.fill_rect(wx * S, wy * S, 7.0 * S, 11.0 * S, win);
            }
            c.fill_hill_band(&[(0.0, 502.0), (260.0, 462.0), (560.0, 514.0), (890.0, 476.0), (1220.0, 510.0), (1568.0, 466.0)], S, Rgba::rgb(31, 47, 76));
            c.fill_hill_band(&[(0.0, 558.0), (320.0, 534.0), (660.0, 566.0), (980.0, 542.0), (1340.0, 558.0), (1568.0, 536.0)], S, Rgba::rgb(27, 58, 75));
            // Royal cobblestone battlement ground
            c.fill_vgrad_rect(0.0, gy, AB_CW as f32, AB_CH as f32 - gy, &[
                (0.0, Rgba::rgb(100, 116, 139)),
                (0.14, Rgba::rgb(71, 85, 105)),
                (0.32, Rgba::rgb(51, 65, 85)),
                (1.0, Rgba::rgb(15, 23, 42)),
            ]);
            c.fill_rect(0.0, gy, AB_CW as f32, 3.0 * S, Rgba::rgb(56, 189, 248));
            let mortar = Rgba::rgba(15, 23, 42, 145);
            let mut bx = 0.0;
            while bx < DESIGN_W {
                c.draw_line(bx * S, gy + 12.0 * S, bx * S, gy + 40.0 * S, 1.5, mortar);
                c.draw_line((bx + 32.0) * S, gy + 42.0 * S, (bx + 32.0) * S, gy + 72.0 * S, 1.5, mortar);
                bx += 64.0;
            }
            c.draw_line(0.0, gy + 41.0 * S, AB_CW as f32, gy + 41.0 * S, 1.5, mortar);
        }
    }

    c.data
}

pub fn render_levels_bg(biome: AbBiome) -> Vec<u8> {
    let mut c = AbCanvas::new(AB_CW, AB_CH, Rgba::rgb(76, 168, 230));
    match biome {
        AbBiome::Meadow => {
            c.fill_vgrad_rect(0.0, 0.0, AB_CW as f32, AB_CH as f32, &[
                (0.0, Rgba::rgb(76, 168, 230)),
                (0.55, Rgba::rgb(155, 215, 250)),
                (1.0, Rgba::rgb(232, 247, 254)),
            ]);
            draw_cloud(&mut c, 260.0 * S, 128.0 * S, 1.1 * S, 210);
            draw_cloud(&mut c, 820.0 * S, 108.0 * S, 1.2 * S, 210);
            draw_cloud(&mut c, 1320.0 * S, 145.0 * S, 0.95 * S, 200);
            c.fill_hill_band(&[(0.0, 500.0), (320.0, 448.0), (680.0, 515.0), (1080.0, 442.0), (1568.0, 495.0)], S, Rgba::rgb(134, 211, 184));
            c.fill_hill_band(&[(0.0, 578.0), (390.0, 535.0), (780.0, 588.0), (1180.0, 540.0), (1568.0, 576.0)], S, Rgba::rgb(90, 199, 114));
            c.fill_rect(0.0, 646.0 * S, AB_CW as f32, 74.0 * S, Rgba::rgb(64, 175, 83));
        }
        AbBiome::Canyon => {
            c.fill_vgrad_rect(0.0, 0.0, AB_CW as f32, AB_CH as f32, &[
                (0.0, Rgba::rgb(194, 65, 12)),
                (0.55, Rgba::rgb(251, 146, 60)),
                (1.0, Rgba::rgb(254, 243, 199)),
            ]);
            c.fill_hill_band(&[(0.0, 510.0), (340.0, 456.0), (720.0, 518.0), (1100.0, 452.0), (1568.0, 502.0)], S, Rgba::rgb(180, 83, 9));
            c.fill_hill_band(&[(0.0, 590.0), (420.0, 548.0), (880.0, 594.0), (1280.0, 550.0), (1568.0, 582.0)], S, Rgba::rgb(124, 45, 18));
            c.fill_rect(0.0, 646.0 * S, AB_CW as f32, 74.0 * S, Rgba::rgb(92, 36, 12));
        }
        AbBiome::Glacier => {
            c.fill_vgrad_rect(0.0, 0.0, AB_CW as f32, AB_CH as f32, &[
                (0.0, Rgba::rgb(15, 23, 42)),
                (0.45, Rgba::rgb(30, 64, 175)),
                (1.0, Rgba::rgb(125, 211, 252)),
            ]);
            c.fill_hill_band(&[(0.0, 505.0), (320.0, 452.0), (680.0, 514.0), (1080.0, 448.0), (1568.0, 498.0)], S, Rgba::rgb(148, 197, 224));
            c.fill_hill_band(&[(0.0, 582.0), (390.0, 538.0), (780.0, 586.0), (1180.0, 544.0), (1568.0, 578.0)], S, Rgba::rgb(224, 242, 254));
            c.fill_rect(0.0, 646.0 * S, AB_CW as f32, 74.0 * S, Rgba::rgb(56, 189, 248));
        }
        AbBiome::Volcano => {
            c.fill_vgrad_rect(0.0, 0.0, AB_CW as f32, AB_CH as f32, &[
                (0.0, Rgba::rgb(42, 10, 24)),
                (0.5, Rgba::rgb(127, 29, 29)),
                (1.0, Rgba::rgb(234, 88, 12)),
            ]);
            c.fill_hill_band(&[(0.0, 512.0), (340.0, 462.0), (720.0, 520.0), (1100.0, 458.0), (1568.0, 508.0)], S, Rgba::rgb(69, 24, 28));
            c.fill_hill_band(&[(0.0, 590.0), (420.0, 548.0), (880.0, 594.0), (1280.0, 550.0), (1568.0, 582.0)], S, Rgba::rgb(35, 22, 26));
            c.fill_rect(0.0, 646.0 * S, AB_CW as f32, 74.0 * S, Rgba::rgb(24, 15, 18));
        }
        AbBiome::NightCastle => {
            c.fill_vgrad_rect(0.0, 0.0, AB_CW as f32, AB_CH as f32, &[
                (0.0, Rgba::rgb(20, 19, 54)),
                (0.45, Rgba::rgb(42, 35, 99)),
                (0.82, Rgba::rgb(78, 49, 132)),
                (1.0, Rgba::rgb(107, 66, 152)),
            ]);
            for i in 0..65 {
                let sx = ((i * 251 + 43) % 1568) as f32 * S;
                let sy = ((i * 97 + 19) % 360) as f32 * S;
                let r = if i % 5 == 0 { 2.2 } else { 1.2 } * S;
                c.fill_circle(sx, sy, r, Rgba::rgba(255, 250, 214, (115 + (i % 4) * 35) as u8));
            }
            c.fill_radial_glow(340.0 * S, 165.0 * S, 190.0 * S, Rgba::rgba(255, 249, 212, 108), Rgba::rgba(255, 249, 212, 0));
            c.fill_hill_band(&[(0.0, 505.0), (320.0, 448.0), (680.0, 515.0), (1080.0, 442.0), (1568.0, 495.0)], S, Rgba::rgb(40, 37, 82));
            c.fill_hill_band(&[(0.0, 580.0), (390.0, 535.0), (780.0, 588.0), (1180.0, 540.0), (1568.0, 576.0)], S, Rgba::rgb(30, 41, 66));
            c.fill_rect(0.0, 646.0 * S, AB_CW as f32, 74.0 * S, Rgba::rgb(21, 30, 50));
        }
    }
    c.data
}

// =====================================================================
// Vector Birds & Pigs
// =====================================================================

fn draw_bird(c: &mut AbCanvas, kind: BirdKind, x: f32, y: f32, r: f32, rot: f32) {
    let (s, co) = rot.sin_cos();
    let tr = |lx: f32, ly: f32| -> (f32, f32) { (x + lx * co - ly * s, y + lx * s + ly * co) };

    match kind {
        BirdKind::Red => {
            // Tail feathers
            let tail = Rgba::rgb(30, 41, 59);
            c.fill_triangle(tr(-r * 0.8, 0.0), tr(-r * 1.42, -r * 0.36), tr(-r * 1.32, -r * 0.08), tail);
            c.fill_triangle(tr(-r * 0.8, r * 0.05), tr(-r * 1.5, r * 0.05), tr(-r * 1.3, r * 0.28), tail);
            // Crest feathers
            let (c1x, c1y) = tr(-r * 0.08, -r * 1.05);
            c.fill_ellipse(c1x, c1y, r * 0.18, r * 0.34, rot - 0.35, Rgba::rgb(217, 26, 60));
            let (c2x, c2y) = tr(r * 0.18, -r * 0.98);
            c.fill_ellipse(c2x, c2y, r * 0.16, r * 0.26, rot + 0.25, Rgba::rgb(217, 26, 60));
            // Glossy crimson body
            let (lx, ly) = tr(-r * 0.3, -r * 0.35);
            c.fill_circle_grad(
                x,
                y,
                r,
                lx,
                ly,
                &[
                    (0.0, Rgba::rgb(255, 77, 106)),
                    (0.55, Rgba::rgb(225, 29, 72)),
                    (1.0, Rgba::rgb(159, 18, 57)),
                ],
            );
            // Cream belly
            let (bx, by) = tr(r * 0.05, r * 0.62);
            c.fill_ellipse(bx, by, r * 0.60, r * 0.28, rot, Rgba::rgb(254, 243, 199));
            c.stroke_circle(x, y, r, (r * 0.11).max(1.5), Rgba::rgb(110, 13, 37));
            // Eyes
            let (e1x, e1y) = tr(r * 0.12, -r * 0.06);
            let (e2x, e2y) = tr(r * 0.56, -r * 0.06);
            c.fill_ellipse(e1x, e1y, r * 0.27, r * 0.29, rot, Rgba::rgb(255, 255, 255));
            c.stroke_ellipse(e1x, e1y, r * 0.27, r * 0.29, rot, 1.3, Rgba::rgb(30, 41, 59));
            c.fill_ellipse(e2x, e2y, r * 0.25, r * 0.27, rot, Rgba::rgb(255, 255, 255));
            c.stroke_ellipse(e2x, e2y, r * 0.25, r * 0.27, rot, 1.3, Rgba::rgb(30, 41, 59));
            let (p1x, p1y) = tr(r * 0.20, -r * 0.05);
            let (p2x, p2y) = tr(r * 0.60, -r * 0.05);
            c.fill_circle(p1x, p1y, r * 0.11, Rgba::rgb(15, 23, 42));
            c.fill_circle(p2x, p2y, r * 0.11, Rgba::rgb(15, 23, 42));
            // Fierce V-eyebrows
            let b_l = tr(-r * 0.16, -r * 0.38);
            let b_m = tr(r * 0.36, -r * 0.18);
            let b_r = tr(r * 0.86, -r * 0.36);
            c.draw_line(b_l.0, b_l.1, b_m.0, b_m.1, r * 0.19, Rgba::rgb(17, 24, 39));
            c.draw_line(b_m.0, b_m.1, b_r.0, b_r.1, r * 0.19, Rgba::rgb(17, 24, 39));
            // Beak
            let bk = [tr(r * 0.28, r * 0.10), tr(r * 0.98, r * 0.24), tr(r * 0.32, r * 0.44)];
            c.fill_polygon(&bk, Rgba::rgb(245, 158, 11));
            c.stroke_polygon(&bk, 1.2, Rgba::rgb(120, 53, 15));
        }
        BirdKind::Blue => {
            let (lx, ly) = tr(-r * 0.25, -r * 0.3);
            c.fill_circle_grad(
                x,
                y,
                r,
                lx,
                ly,
                &[
                    (0.0, Rgba::rgb(125, 211, 252)),
                    (0.6, Rgba::rgb(37, 99, 235)),
                    (1.0, Rgba::rgb(30, 58, 138)),
                ],
            );
            c.stroke_circle(x, y, r, (r * 0.12).max(1.4), Rgba::rgb(23, 37, 84));
            let (e1x, e1y) = tr(-r * 0.12, -r * 0.02);
            let (e2x, e2y) = tr(r * 0.40, -r * 0.02);
            c.fill_circle(e1x, e1y, r * 0.26, Rgba::rgb(255, 255, 255));
            c.stroke_circle(e1x, e1y, r * 0.26, 1.2, Rgba::rgb(17, 24, 39));
            c.fill_circle(e2x, e2y, r * 0.24, Rgba::rgb(255, 255, 255));
            c.stroke_circle(e2x, e2y, r * 0.24, 1.2, Rgba::rgb(17, 24, 39));
            let (p1x, p1y) = tr(-r * 0.04, -r * 0.02);
            let (p2x, p2y) = tr(r * 0.46, -r * 0.02);
            c.fill_circle(p1x, p1y, r * 0.11, Rgba::rgb(17, 24, 39));
            c.fill_circle(p2x, p2y, r * 0.11, Rgba::rgb(17, 24, 39));
            let bk = [tr(r * 0.14, r * 0.18), tr(r * 0.88, r * 0.32), tr(r * 0.18, r * 0.48)];
            c.fill_polygon(&bk, Rgba::rgb(245, 158, 11));
            c.stroke_polygon(&bk, 1.1, Rgba::rgb(120, 53, 15));
        }
        BirdKind::Yellow => {
            // Tail
            c.fill_triangle(
                tr(-r * 0.72, r * 0.3),
                tr(-r * 1.25, r * 0.05),
                tr(-r * 1.15, r * 0.45),
                Rgba::rgb(30, 41, 59),
            );
            let poly = [
                tr(0.0, -r * 1.08),
                tr(r * 1.02, r * 0.78),
                tr(0.0, r * 0.94),
                tr(-r * 1.02, r * 0.78),
            ];
            c.fill_polygon(&poly, Rgba::rgb(250, 204, 21));
            // Highlight triangle
            c.fill_polygon(&[tr(0.0, -r * 0.96), tr(r * 0.48, r * 0.08), tr(-r * 0.45, r * 0.25)], Rgba::rgba(254, 240, 138, 190));
            c.stroke_polygon(&poly, (r * 0.12).max(1.5), Rgba::rgb(146, 64, 14));
            let (e1x, e1y) = tr(-r * 0.12, r * 0.20);
            let (e2x, e2y) = tr(r * 0.34, r * 0.20);
            c.fill_circle(e1x, e1y, r * 0.21, Rgba::rgb(255, 255, 255));
            c.stroke_circle(e1x, e1y, r * 0.21, 1.2, Rgba::rgb(17, 24, 39));
            c.fill_circle(e2x, e2y, r * 0.21, Rgba::rgb(255, 255, 255));
            c.stroke_circle(e2x, e2y, r * 0.21, 1.2, Rgba::rgb(17, 24, 39));
            let (p1x, p1y) = tr(-r * 0.05, r * 0.20);
            let (p2x, p2y) = tr(r * 0.40, r * 0.20);
            c.fill_circle(p1x, p1y, r * 0.09, Rgba::rgb(17, 24, 39));
            c.fill_circle(p2x, p2y, r * 0.09, Rgba::rgb(17, 24, 39));
            let bl = tr(-r * 0.36, -r * 0.06);
            let bm = tr(r * 0.10, r * 0.08);
            let br = tr(r * 0.56, -r * 0.06);
            c.draw_line(bl.0, bl.1, bm.0, bm.1, r * 0.16, Rgba::rgb(120, 53, 15));
            c.draw_line(bm.0, bm.1, br.0, br.1, r * 0.16, Rgba::rgb(120, 53, 15));
            let bk = [tr(r * 0.08, r * 0.32), tr(r * 0.72, r * 0.48), tr(r * 0.08, r * 0.64)];
            c.fill_polygon(&bk, Rgba::rgb(249, 115, 22));
            c.stroke_polygon(&bk, 1.2, Rgba::rgb(124, 45, 18));
        }
        BirdKind::Black => {
            // Sparking fuse
            let f0 = tr(0.0, -r * 0.94);
            let f1 = tr(r * 0.35, -r * 1.28);
            let f2 = tr(r * 0.56, -r * 1.18);
            c.draw_line(f0.0, f0.1, f1.0, f1.1, (r * 0.16).max(2.0), Rgba::rgb(146, 64, 14));
            c.draw_line(f1.0, f1.1, f2.0, f2.1, (r * 0.16).max(2.0), Rgba::rgb(146, 64, 14));
            c.fill_circle(f2.0, f2.1, r * 0.28, Rgba::rgb(253, 224, 71));
            c.fill_circle(f2.0, f2.1, r * 0.15, Rgba::rgb(249, 115, 22));
            let (lx, ly) = tr(-r * 0.3, -r * 0.35);
            c.fill_circle_grad(
                x,
                y,
                r,
                lx,
                ly,
                &[
                    (0.0, Rgba::rgb(71, 85, 105)),
                    (0.55, Rgba::rgb(30, 41, 59)),
                    (1.0, Rgba::rgb(2, 6, 23)),
                ],
            );
            c.stroke_circle(x, y, r, (r * 0.11).max(1.5), Rgba::rgb(2, 6, 23));
            let (sp_x, sp_y) = tr(-r * 0.02, -r * 0.30);
            c.fill_circle(sp_x, sp_y, r * 0.12, Rgba::rgb(100, 116, 139));
            let (e1x, e1y) = tr(r * 0.08, -r * 0.05);
            let (e2x, e2y) = tr(r * 0.50, -r * 0.05);
            c.fill_circle(e1x, e1y, r * 0.24, Rgba::rgb(255, 255, 255));
            c.fill_circle(e2x, e2y, r * 0.22, Rgba::rgb(255, 255, 255));
            let (p1x, p1y) = tr(r * 0.15, -r * 0.05);
            let (p2x, p2y) = tr(r * 0.55, -r * 0.05);
            c.fill_circle(p1x, p1y, r * 0.10, Rgba::rgb(17, 24, 39));
            c.fill_circle(p2x, p2y, r * 0.10, Rgba::rgb(17, 24, 39));
            let bl = tr(-r * 0.15, -r * 0.34);
            let bm = tr(r * 0.30, -r * 0.18);
            let br = tr(r * 0.72, -r * 0.32);
            c.draw_line(bl.0, bl.1, bm.0, bm.1, r * 0.16, Rgba::rgb(239, 68, 68));
            c.draw_line(bm.0, bm.1, br.0, br.1, r * 0.16, Rgba::rgb(239, 68, 68));
            let bk = [tr(r * 0.22, r * 0.12), tr(r * 0.85, r * 0.26), tr(r * 0.26, r * 0.44)];
            c.fill_polygon(&bk, Rgba::rgb(245, 158, 11));
        }
        BirdKind::White => {
            c.fill_ellipse_grad(
                x,
                y,
                r * 0.86,
                r * 1.04,
                rot,
                &[
                    (0.0, Rgba::rgb(255, 255, 255)),
                    (0.65, Rgba::rgb(248, 246, 238)),
                    (1.0, Rgba::rgb(203, 213, 225)),
                ],
            );
            c.stroke_ellipse(x, y, r * 0.86, r * 1.04, rot, (r * 0.11).max(1.5), Rgba::rgb(100, 116, 139));
            let (e1x, e1y) = tr(-r * 0.14, -r * 0.10);
            let (e2x, e2y) = tr(r * 0.34, -r * 0.10);
            c.fill_circle(e1x, e1y, r * 0.22, Rgba::rgb(255, 255, 255));
            c.stroke_circle(e1x, e1y, r * 0.22, 1.2, Rgba::rgb(51, 65, 85));
            c.fill_circle(e2x, e2y, r * 0.22, Rgba::rgb(255, 255, 255));
            c.stroke_circle(e2x, e2y, r * 0.22, 1.2, Rgba::rgb(51, 65, 85));
            let (p1x, p1y) = tr(-r * 0.08, -r * 0.10);
            let (p2x, p2y) = tr(r * 0.40, -r * 0.10);
            c.fill_circle(p1x, p1y, r * 0.10, Rgba::rgb(17, 24, 39));
            c.fill_circle(p2x, p2y, r * 0.10, Rgba::rgb(17, 24, 39));
            let bk = [tr(r * 0.10, r * 0.14), tr(r * 0.80, r * 0.30), tr(r * 0.12, r * 0.46)];
            c.fill_polygon(&bk, Rgba::rgb(245, 158, 11));
            c.stroke_polygon(&bk, 1.1, Rgba::rgb(120, 53, 15));
        }
    }
}

fn draw_pig(c: &mut AbCanvas, p: &PigBody, sx: f32, sy: f32, sc: f32) {
    let r = p.r * sc;
    let bruised = p.hp < p.max_hp * 0.65;
    let outline = Rgba::rgb(43, 110, 20);
    let body_hi = if bruised { Rgba::rgb(148, 224, 96) } else { Rgba::rgb(163, 240, 86) };
    let body_mid = if bruised { Rgba::rgb(88, 178, 52) } else { Rgba::rgb(101, 201, 53) };
    let body_lo = Rgba::rgb(59, 138, 27);

    // Ears
    c.fill_circle(sx - r * 0.68, sy - r * 0.68, r * 0.24, body_mid);
    c.stroke_circle(sx - r * 0.68, sy - r * 0.68, r * 0.24, 1.4, outline);
    c.fill_circle(sx + r * 0.68, sy - r * 0.68, r * 0.24, body_mid);
    c.stroke_circle(sx + r * 0.68, sy - r * 0.68, r * 0.24, 1.4, outline);

    // Glossy lime body
    c.fill_circle_grad(
        sx,
        sy,
        r,
        sx - r * 0.28,
        sy - r * 0.32,
        &[(0.0, body_hi), (0.55, body_mid), (1.0, body_lo)],
    );
    c.stroke_circle(sx, sy, r, (r * 0.10).max(1.5), outline);

    // Wide goofy eyes
    c.fill_circle(sx - r * 0.48, sy - r * 0.10, r * 0.25, Rgba::rgb(255, 255, 255));
    c.stroke_circle(sx - r * 0.48, sy - r * 0.10, r * 0.25, 1.2, outline);
    c.fill_circle(sx + r * 0.48, sy - r * 0.10, r * 0.25, Rgba::rgb(255, 255, 255));
    c.stroke_circle(sx + r * 0.48, sy - r * 0.10, r * 0.25, 1.2, outline);
    c.fill_circle(sx - r * 0.42, sy - r * 0.12, r * 0.10, Rgba::rgb(17, 24, 39));
    c.fill_circle(sx + r * 0.52, sy - r * 0.08, r * 0.10, Rgba::rgb(17, 24, 39));

    if bruised {
        // Bruise band-aid mark / dazed brow
        c.draw_line(sx - r * 0.68, sy - r * 0.36, sx - r * 0.26, sy - r * 0.22, 1.8, outline);
        c.draw_line(sx + r * 0.68, sy - r * 0.36, sx + r * 0.26, sy - r * 0.22, 1.8, outline);
    }

    // Oval upturned snout
    c.fill_ellipse(sx, sy + r * 0.06, r * 0.36, r * 0.28, 0.0, Rgba::rgb(140, 240, 72));
    c.stroke_ellipse(sx, sy + r * 0.06, r * 0.36, r * 0.28, 0.0, 1.3, outline);
    c.fill_ellipse(sx - r * 0.13, sy + r * 0.05, r * 0.07, r * 0.11, 0.0, Rgba::rgb(30, 84, 12));
    c.fill_ellipse(sx + r * 0.13, sy + r * 0.05, r * 0.07, r * 0.11, 0.0, Rgba::rgb(30, 84, 12));

    // Smug grin
    c.fill_arc_ring(sx, sy + r * 0.34, r * 0.24, 1.5, 0.35, PI - 0.35, outline);

    match p.kind {
        PigKind::Normal => {}
        PigKind::Mustache => {
            c.fill_ellipse(sx - r * 0.25, sy + r * 0.36, r * 0.30, r * 0.11, -0.25, Rgba::rgb(120, 53, 15));
            c.fill_ellipse(sx + r * 0.25, sy + r * 0.36, r * 0.30, r * 0.11, 0.25, Rgba::rgb(120, 53, 15));
        }
        PigKind::Helmet => {
            let mut dome = Vec::new();
            for i in 0..=14 {
                let a = PI + (PI * i as f32 / 14.0);
                dome.push((sx + a.cos() * r * 0.96, sy - r * 0.26 + a.sin() * r * 0.88));
            }
            c.fill_polygon(&dome, Rgba::rgb(100, 116, 139));
            c.stroke_polygon(&dome, 1.6, Rgba::rgb(51, 65, 85));
            c.fill_rect(sx - r * 0.98, sy - r * 0.30, r * 1.96, r * 0.14, Rgba::rgb(148, 163, 184));
        }
        PigKind::King | PigKind::Boss => {
            if p.kind == PigKind::Boss {
                c.stroke_circle(sx, sy, r * 1.18, 3.0, Rgba::rgba(253, 224, 71, 150));
            }
            let h_mul = if p.kind == PigKind::Boss { 1.62 } else { 1.52 };
            let crown = [
                (sx - r * 0.56, sy - r * 0.78),
                (sx - r * 0.72, sy - r * (h_mul - 0.14)),
                (sx - r * 0.24, sy - r * 1.06),
                (sx, sy - r * h_mul),
                (sx + r * 0.24, sy - r * 1.06),
                (sx + r * 0.72, sy - r * (h_mul - 0.14)),
                (sx + r * 0.56, sy - r * 0.78),
            ];
            c.fill_polygon(&crown, Rgba::rgb(250, 204, 21));
            c.stroke_polygon(&crown, 1.6, Rgba::rgb(146, 64, 14));
            c.fill_circle(sx, sy - r * 0.98, r * 0.14, Rgba::rgb(225, 29, 72));
            c.fill_circle(sx - r * 0.38, sy - r * 0.92, r * 0.09, Rgba::rgb(56, 189, 248));
            c.fill_circle(sx + r * 0.38, sy - r * 0.92, r * 0.09, Rgba::rgb(56, 189, 248));
        }
    }
}

// =====================================================================
// Block Materials & Vector "TNT" Label
// =====================================================================

fn draw_block(c: &mut AbCanvas, b: &BlockBody, sx: f32, sy: f32, sc: f32, time: f32) {
    let w = b.w * sc;
    let h = b.h * sc;
    let rot = b.angle;
    let (s, co) = rot.sin_cos();
    let tr = |lx: f32, ly: f32| -> (f32, f32) { (sx + lx * co - ly * s, sy + lx * s + ly * co) };

    match b.mat {
        BlockMat::Wood => {
            c.fill_rot_round_rect_vgrad(
                sx,
                sy,
                w,
                h,
                rot,
                3.0,
                Rgba::rgb(232, 168, 86),
                Rgba::rgb(200, 125, 50),
                Rgba::rgb(158, 92, 30),
                Some((1.7, Rgba::rgb(107, 59, 16))),
            );
            // Wood grain line
            let grain = Rgba::rgba(255, 224, 178, 95);
            if w > h {
                let p0 = tr(-w * 0.42, -h * 0.18);
                let p1 = tr(w * 0.42, -h * 0.18);
                c.draw_line(p0.0, p0.1, p1.0, p1.1, 1.2, grain);
            } else {
                let p0 = tr(-w * 0.16, -h * 0.42);
                let p1 = tr(-w * 0.16, h * 0.42);
                c.draw_line(p0.0, p0.1, p1.0, p1.1, 1.2, grain);
            }
            // Corner nails
            let nail = Rgba::rgb(92, 50, 14);
            let n1 = tr(-w * 0.5 + 4.5, -h * 0.5 + 4.5);
            let n2 = tr(w * 0.5 - 4.5, h * 0.5 - 4.5);
            c.fill_circle(n1.0, n1.1, 1.6, nail);
            c.fill_circle(n2.0, n2.1, 1.6, nail);
        }
        BlockMat::Glass => {
            c.fill_rot_round_rect_vgrad(
                sx,
                sy,
                w,
                h,
                rot,
                3.0,
                Rgba::rgba(165, 238, 255, 165),
                Rgba::rgba(125, 226, 255, 148),
                Rgba::rgba(92, 206, 245, 155),
                Some((1.5, Rgba::rgb(2, 132, 199))),
            );
            // White inner specular rim & diagonal gleam
            let d0 = tr(-w * 0.34, h * 0.40);
            let d1 = tr(w * 0.34, -h * 0.40);
            c.draw_line(d0.0, d0.1, d1.0, d1.1, (w.min(h) * 0.32).max(2.0), Rgba::rgba(255, 255, 255, 118));
        }
        BlockMat::Stone | BlockMat::Foundation | BlockMat::FloatingLedge => {
            if b.mat == BlockMat::FloatingLedge {
                // Soft mystic hover glow beneath floating stone ledges
                c.fill_ellipse(
                    sx,
                    sy + h * 0.65,
                    w * 0.44,
                    h * 0.75,
                    0.0,
                    Rgba::rgba(167, 139, 250, 72),
                );
            }
            c.fill_rot_round_rect_vgrad(
                sx,
                sy,
                w,
                h,
                rot,
                3.0,
                Rgba::rgb(203, 213, 225),
                Rgba::rgb(148, 163, 184),
                Rgba::rgb(100, 116, 139),
                Some((1.8, Rgba::rgb(51, 65, 85))),
            );
            if b.mat == BlockMat::FloatingLedge {
                c.fill_rect(sx - w * 0.43, sy + h * 0.25, w * 0.86, 2.5, Rgba::rgb(167, 139, 250));
            }
            let h0 = tr(-w * 0.46, -h * 0.5 + 2.5);
            let h1 = tr(w * 0.46, -h * 0.5 + 2.5);
            c.draw_line(h0.0, h0.1, h1.0, h1.1, 1.2, Rgba::rgba(255, 255, 255, 115));
        }
        BlockMat::Tnt => {
            // Subtle tempting golden dashed target ring
            let pulse = 0.55 + 0.25 * (time * 4.2).sin();
            let ring_r = w * 0.72;
            let ring_col = Rgba::rgba(253, 224, 71, (pulse * 220.0) as u8);
            for i in 0..10 {
                let a0 = i as f32 * PI * 0.2 + time * 0.6;
                c.fill_arc_ring(sx, sy, ring_r, 2.0, a0, a0 + 0.36, ring_col);
            }
            c.fill_rot_round_rect_vgrad(
                sx,
                sy,
                w,
                h,
                rot,
                4.5,
                Rgba::rgb(239, 68, 68),
                Rgba::rgb(220, 38, 38),
                Rgba::rgb(185, 28, 28),
                Some((2.2, Rgba::rgb(127, 29, 29))),
            );
            // Yellow middle band
            c.fill_rot_round_rect_vgrad(
                sx,
                sy,
                w * 0.88,
                h * 0.42,
                rot,
                1.5,
                Rgba::rgb(254, 240, 138),
                Rgba::rgb(254, 240, 138),
                Rgba::rgb(250, 204, 21),
                Some((1.3, Rgba::rgb(127, 29, 29))),
            );
            // Crisp vector "TNT" lettering
            let lc = Rgba::rgb(153, 27, 27);
            let lw = (w * 0.055).max(1.6);
            // Left T
            let t1_top_l = tr(-w * 0.34, -h * 0.11);
            let t1_top_r = tr(-w * 0.14, -h * 0.11);
            let t1_mid = tr(-w * 0.24, -h * 0.11);
            let t1_bot = tr(-w * 0.24, h * 0.12);
            c.draw_line(t1_top_l.0, t1_top_l.1, t1_top_r.0, t1_top_r.1, lw, lc);
            c.draw_line(t1_mid.0, t1_mid.1, t1_bot.0, t1_bot.1, lw, lc);
            // Middle N
            let n_bl = tr(-w * 0.09, h * 0.12);
            let n_tl = tr(-w * 0.09, -h * 0.11);
            let n_br = tr(w * 0.09, h * 0.12);
            let n_tr = tr(w * 0.09, -h * 0.11);
            c.draw_line(n_bl.0, n_bl.1, n_tl.0, n_tl.1, lw, lc);
            c.draw_line(n_tl.0, n_tl.1, n_br.0, n_br.1, lw, lc);
            c.draw_line(n_br.0, n_br.1, n_tr.0, n_tr.1, lw, lc);
            // Right T
            let t2_top_l = tr(w * 0.14, -h * 0.11);
            let t2_top_r = tr(w * 0.34, -h * 0.11);
            let t2_mid = tr(w * 0.24, -h * 0.11);
            let t2_bot = tr(w * 0.24, h * 0.12);
            c.draw_line(t2_top_l.0, t2_top_l.1, t2_top_r.0, t2_top_r.1, lw, lc);
            c.draw_line(t2_mid.0, t2_mid.1, t2_bot.0, t2_bot.1, lw, lc);
        }
    }

    // Damage cracks
    if !b.mat.is_static() && b.hp < b.max_hp * 0.65 {
        let crack_col = if b.mat == BlockMat::Glass {
            Rgba::rgba(255, 255, 255, 235)
        } else {
            Rgba::rgba(52, 28, 12, 210)
        };
        let p0 = tr(-w * 0.08, -h * 0.45);
        let p1 = tr(w * 0.10, -h * 0.04);
        let p2 = tr(-w * 0.06, h * 0.45);
        c.draw_line(p0.0, p0.1, p1.0, p1.1, 1.5, crack_col);
        c.draw_line(p1.0, p1.1, p2.0, p2.1, 1.5, crack_col);
    }
}

// =====================================================================
// Slingshot & Live Frame Renderer
// =====================================================================

pub fn render_battle_frame(g: &AngryBirdsGame, bg_buf: &[u8], out: &mut [u8]) {
    let mut c = AbCanvas::from_buf(AB_CW, AB_CH, Vec::with_capacity(0));
    let zoom = g.camera_zoom.clamp(1.0, 1.5);
    let view_w = DESIGN_W / zoom;
    let view_h = DESIGN_H / zoom;
    let shake_x = if g.camera_shake > 0.1 {
        (g.time * 57.0).sin() * g.camera_shake
    } else {
        0.0
    };
    let shake_y = if g.camera_shake > 0.1 {
        (g.time * 73.0).cos() * g.camera_shake * 0.7
    } else {
        0.0
    };
    let center_x = (DESIGN_W * 0.5 + g.camera_pan_x).clamp(view_w * 0.5, DESIGN_W - view_w * 0.5);
    let cam_left = center_x - view_w * 0.5 + shake_x;
    let cam_top = (DESIGN_H - view_h) * 0.72 + shake_y;

    // Fast copy / crop-zoom blit of pre-baked panorama
    if zoom <= 1.005 && g.camera_shake <= 0.1 {
        c.data = bg_buf.to_vec();
    } else {
        c.data = vec![0u8; AB_CW * AB_CH * 4];
        for py in 0..AB_CH {
            let wy = cam_top + (py as f32 / AB_CH as f32) * view_h;
            let sy = (wy * S).round().clamp(0.0, (AB_CH - 1) as f32) as usize;
            let dst_row = py * AB_CW * 4;
            let src_row = sy * AB_CW * 4;
            for px in 0..AB_CW {
                let wx = cam_left + (px as f32 / AB_CW as f32) * view_w;
                let sx = (wx * S).round().clamp(0.0, (AB_CW - 1) as f32) as usize;
                let di = dst_row + px * 4;
                let si = src_row + sx * 4;
                c.data[di..di + 4].copy_from_slice(&bg_buf[si..si + 4]);
            }
        }
    }

    let sc = S * zoom;
    let wx = |x: f32| (x - cam_left) * sc;
    let wy = |y: f32| (y - cam_top) * sc;

    // 1. Queued waiting birds behind slingshot
    let q_step = if g.queue.len() >= 4 { 38.0 } else { 44.0 };
    let q_start = if g.queue.len() >= 4 { 154.0 } else { 148.0 };
    for (i, &kind) in g.queue.iter().enumerate() {
        let qx = q_start - i as f32 * q_step;
        let hop = (g.time * 3.2 + i as f32 * 1.4).sin().max(0.0) * 4.0;
        let qy = GROUND_Y - kind.radius() + 1.0 - hop;
        draw_bird(&mut c, kind, wx(qx), wy(qy), kind.radius() * sc, 0.0);
    }

    // 2. Back fork prong of slingshot
    let back_prong = [
        (wx(240.0), wy(GROUND_Y + 2.0)),
        (wx(240.0), wy(520.0)),
        (wx(266.0), wy(466.0)),
        (wx(280.0), wy(474.0)),
        (wx(256.0), wy(526.0)),
        (wx(256.0), wy(GROUND_Y + 2.0)),
    ];
    c.fill_polygon(&back_prong, Rgba::rgb(124, 66, 28));
    c.stroke_polygon(&back_prong, 2.0, Rgba::rgb(74, 37, 14));

    // Active bird resting in pouch / dragged
    let bird_pouch_pos = if matches!(g.phase, TurnPhase::Aiming) {
        (SLING_X + g.pull.0, SLING_Y + g.pull.1)
    } else if let TurnPhase::NextBirdHop { timer } = g.phase {
        let t = 1.0 - (timer / 0.36).clamp(0.0, 1.0);
        let arc = (t * PI).sin() * 56.0;
        (148.0 + (SLING_X - 148.0) * t, GROUND_Y - 24.0 + (SLING_Y - (GROUND_Y - 24.0)) * t - arc)
    } else {
        (SLING_X, SLING_Y)
    };

    // 3. Back elastic rubber band
    if g.active_bird.is_some() && !matches!(g.phase, TurnPhase::NextBirdHop { .. }) {
        c.draw_line(
            wx(270.0),
            wy(476.0),
            wx(bird_pouch_pos.0),
            wy(bird_pouch_pos.1),
            6.2 * sc / S,
            Rgba::rgb(59, 29, 10),
        );
    }

    // 4. Held bird in slingshot
    if let Some(kind) = g.active_bird {
        let rot = if matches!(g.phase, TurnPhase::Aiming) {
            (-g.pull.1).atan2((-g.pull.0).max(12.0)) * 0.4
        } else {
            0.0
        };
        draw_bird(
            &mut c,
            kind,
            wx(bird_pouch_pos.0),
            wy(bird_pouch_pos.1),
            kind.radius() * sc * 1.04,
            rot,
        );
    }

    // 5. Front leather pouch + front elastic band
    if g.active_bird.is_some() && !matches!(g.phase, TurnPhase::NextBirdHop { .. }) {
        let pouch_x = bird_pouch_pos.0 - 20.0;
        let pouch_y = bird_pouch_pos.1 + 2.0;
        c.fill_ellipse(wx(pouch_x), wy(pouch_y), 9.0 * sc, 14.0 * sc, -0.18, Rgba::rgb(92, 44, 16));
        c.draw_line(
            wx(222.0),
            wy(476.0),
            wx(pouch_x + 2.0),
            wy(pouch_y),
            6.8 * sc / S,
            Rgba::rgb(77, 38, 14),
        );
    }

    // 6. Front fork prong of slingshot
    let front_prong = [
        (wx(234.0), wy(GROUND_Y + 2.0)),
        (wx(234.0), wy(522.0)),
        (wx(212.0), wy(472.0)),
        (wx(228.0), wy(464.0)),
        (wx(248.0), wy(522.0)),
        (wx(248.0), wy(GROUND_Y + 2.0)),
    ];
    c.fill_polygon(&front_prong, Rgba::rgb(168, 95, 42));
    c.stroke_polygon(&front_prong, 2.0, Rgba::rgb(74, 37, 14));

    // 7. Blocks (static plinths & floating ledges first)
    for b in &g.blocks {
        if b.alive && b.mat.is_static() {
            draw_block(&mut c, b, wx(b.x), wy(b.y), sc, g.time);
        }
    }
    for b in &g.blocks {
        if b.alive && !b.mat.is_static() {
            draw_block(&mut c, b, wx(b.x), wy(b.y), sc, g.time);
        }
    }

    // 7b. Royal pennant banners fluttering gently
    for bn in &g.banners {
        draw_banner(&mut c, bn, wx(bn.x), wy(bn.base_y), sc, g.time);
    }

    // 7c. Heavy rolling boulders
    for bo in &g.boulders {
        if bo.alive {
            draw_boulder(&mut c, bo, wx(bo.x), wy(bo.y), sc);
        }
    }

    // Subtle yellow dashed rolling hint arc beneath the left floating boulder on Level 60
    if g.active_level == 59 && matches!(g.phase, TurnPhase::Aiming | TurnPhase::ReadyToAim) {
        for i in 0..8 {
            let t0 = i as f32 / 8.0;
            let px = 855.0 + 110.0 * t0;
            let py = 306.0 + 139.0 * t0 * t0 + 10.0 * t0;
            c.fill_circle(wx(px), wy(py), 2.8 * sc, Rgba::rgba(253, 224, 71, 185));
        }
    }

    // 8. Pigs
    for p in &g.pigs {
        if p.alive {
            draw_pig(&mut c, p, wx(p.x), wy(p.y), sc);
        }
    }

    // 9. Flying bird trails & birds
    for b in &g.birds {
        for (i, &(tx, ty)) in b.trail.iter().enumerate() {
            let r = if i % 2 == 0 { 4.2 } else { 2.8 } * sc;
            c.fill_circle(wx(tx), wy(ty), r, Rgba::rgba(255, 255, 255, 190));
        }
        if b.alive {
            draw_bird(&mut c, b.kind, wx(b.x), wy(b.y), b.r * sc, b.angle);
        }
    }

    // 10. Eggs dropped by White Bird
    for egg in &g.eggs {
        if egg.alive {
            c.fill_ellipse(wx(egg.x), wy(egg.y), egg.r * 0.85 * sc, egg.r * 1.1 * sc, 0.0, Rgba::rgb(255, 253, 245));
            c.stroke_ellipse(wx(egg.x), wy(egg.y), egg.r * 0.85 * sc, egg.r * 1.1 * sc, 0.0, 1.5, Rgba::rgb(100, 116, 139));
        }
    }

    // 11. Parabolic dotted aim trajectory & golden reticle (drawn ABOVE fortress!)
    let (pts, impact) = g.predict_aim_points();
    for (i, (px, py)) in pts.iter().enumerate() {
        let t = i as f32 / pts.len().max(1) as f32;
        let r = if i % 2 == 0 { 6.2 } else { 4.2 } * sc;
        let alpha = ((0.95 - t * 0.28) * 255.0) as u8;
        c.fill_circle(wx(*px), wy(*py), r, Rgba::rgba(255, 255, 255, alpha));
        c.stroke_circle(wx(*px), wy(*py), r, 1.0, Rgba::rgba(15, 58, 92, 68));
    }
    if let Some((ix, iy)) = impact {
        c.stroke_circle(wx(ix), wy(iy), 21.0 * sc, 2.5, Rgba::rgba(255, 255, 255, 240));
        c.stroke_circle(wx(ix), wy(iy), 24.0 * sc, 1.2, Rgba::rgba(180, 83, 9, 90));
        c.fill_circle(wx(ix), wy(iy), 7.5 * sc, Rgba::rgb(253, 224, 71));
        c.stroke_circle(wx(ix), wy(iy), 7.5 * sc, 1.3, Rgba::rgb(180, 83, 9));
    }

    // 12. Shockwave rings
    for sw in &g.shockwaves {
        let k = (sw.life / sw.max_life).clamp(0.0, 1.0);
        c.stroke_circle(
            wx(sw.x),
            wy(sw.y),
            sw.radius * sc,
            (5.5 * k).max(1.5),
            Rgba::rgba(sw.color[0], sw.color[1], sw.color[2], (k * 225.0) as u8),
        );
    }

    // 13. Debris / smoke / sparks / feathers
    for p in &g.particles {
        let k = (p.life / p.max_life).clamp(0.0, 1.0);
        let col = Rgba::rgba(p.color[0], p.color[1], p.color[2], (p.color[3] as f32 * k) as u8);
        match p.kind {
            ParticleKind::Smoke => c.fill_circle(wx(p.x), wy(p.y), p.size * sc * (1.2 - k * 0.4), col),
            ParticleKind::Spark => c.fill_circle(wx(p.x), wy(p.y), p.size * sc, col),
            ParticleKind::Feather => c.fill_ellipse(wx(p.x), wy(p.y), p.size * 1.4 * sc, p.size * 0.55 * sc, p.rot, col),
            ParticleKind::Debris => c.fill_rot_round_rect_vgrad(
                wx(p.x),
                wy(p.y),
                p.size * 1.6 * sc,
                p.size * 0.85 * sc,
                p.rot,
                1.5,
                col,
                col,
                col,
                None,
            ),
        }
    }

    if out.len() == c.data.len() {
        out.copy_from_slice(&c.data);
    }
}

// =====================================================================
// Mini Thumbnails, Bird Portraits & Crisp HUD Icons
// =====================================================================

pub fn render_bird_portrait(kind: BirdKind) -> Vec<u8> {
    let mut c = AbCanvas::new(PORTRAIT_SZ, PORTRAIT_SZ, Rgba::rgba(0, 0, 0, 0));
    draw_bird(&mut c, kind, 32.0, 34.0, 21.0, 0.0);
    c.data
}

pub fn render_level_thumb(level_idx: usize, locked: bool) -> Vec<u8> {
    let def = level_def(level_idx);
    let mut c = AbCanvas::new(THUMB_W, THUMB_H, Rgba::rgb(223, 243, 253));
    let horizon = (THUMB_H as f32 * 0.76).round();
    let (sky_t, sky_b, gr_t, gr_b) = match def.biome {
        AbBiome::Meadow => (Rgba::rgb(223, 243, 253), Rgba::rgb(239, 250, 242), Rgba::rgb(122, 217, 93), Rgba::rgb(69, 176, 67)),
        AbBiome::Canyon => (Rgba::rgb(251, 146, 60), Rgba::rgb(254, 243, 199), Rgba::rgb(180, 83, 9), Rgba::rgb(124, 45, 18)),
        AbBiome::Glacier => (Rgba::rgb(30, 58, 138), Rgba::rgb(125, 211, 252), Rgba::rgb(240, 249, 255), Rgba::rgb(56, 189, 248)),
        AbBiome::Volcano => (Rgba::rgb(69, 10, 28), Rgba::rgb(194, 65, 12), Rgba::rgb(51, 33, 36), Rgba::rgb(24, 15, 18)),
        AbBiome::NightCastle => (
            if def.is_boss { Rgba::rgb(46, 16, 101) } else { Rgba::rgb(30, 27, 75) },
            if def.is_boss { Rgba::rgb(109, 40, 217) } else { Rgba::rgb(76, 29, 149) },
            Rgba::rgb(49, 46, 129),
            Rgba::rgb(30, 41, 59),
        ),
    };
    c.fill_vgrad_rect(0.0, 0.0, THUMB_W as f32, horizon, &[(0.0, sky_t), (1.0, sky_b)]);
    c.fill_vgrad_rect(0.0, horizon, THUMB_W as f32, THUMB_H as f32 - horizon, &[(0.0, gr_t), (1.0, gr_b)]);

    if locked {
        let slate = Rgba::rgb(100, 116, 139);
        let dark = Rgba::rgb(71, 85, 105);
        c.fill_arc_ring(120.0, 48.0, 17.0, 7.5, PI, PI * 2.0, dark);
        c.draw_line(103.0, 48.0, 103.0, 58.0, 7.5, dark);
        c.draw_line(137.0, 48.0, 137.0, 58.0, 7.5, dark);
        c.fill_rot_round_rect_vgrad(120.0, 76.0, 56.0, 48.0, 0.0, 9.0, slate, slate, dark, None);
        c.fill_circle(120.0, 74.0, 7.5, Rgba::rgb(203, 213, 225));
        return c.data;
    }

    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    let mut min_y = f32::MAX;
    for b in &def.blocks {
        min_x = min_x.min(b.x);
        max_x = max_x.max(b.x + b.w);
        min_y = min_y.min(b.y);
    }
    for p in &def.pigs {
        min_x = min_x.min(p.cx - p.kind.radius());
        max_x = max_x.max(p.cx + p.kind.radius());
        min_y = min_y.min(p.cy - p.kind.radius() * 1.4);
    }
    for bo in &def.boulders {
        min_x = min_x.min(bo.cx - bo.r);
        max_x = max_x.max(bo.cx + bo.r);
        min_y = min_y.min(bo.cy - bo.r);
    }
    let fw = (max_x - min_x).max(160.0);
    let fh = (GROUND_Y - min_y).max(120.0);
    let scale = ((THUMB_W as f32 * 0.72) / fw).min((horizon * 0.82) / fh);
    let center_wx = (min_x + max_x) * 0.5;
    let tx = |x: f32| THUMB_W as f32 * 0.5 + (x - center_wx) * scale;
    let ty = |y: f32| horizon - (GROUND_Y - y) * scale;

    for b in &def.blocks {
        let (top, mid, bot, edge) = match b.mat {
            BlockMat::Wood => (Rgba::rgb(232, 168, 86), Rgba::rgb(200, 125, 50), Rgba::rgb(176, 108, 38), Rgba::rgb(107, 59, 16)),
            BlockMat::Glass => (Rgba::rgba(145, 226, 255, 190), Rgba::rgba(125, 211, 252, 180), Rgba::rgba(100, 195, 240, 185), Rgba::rgb(2, 132, 199)),
            BlockMat::Stone | BlockMat::Foundation | BlockMat::FloatingLedge => (Rgba::rgb(178, 192, 208), Rgba::rgb(148, 163, 184), Rgba::rgb(118, 132, 152), Rgba::rgb(51, 65, 85)),
            BlockMat::Tnt => (Rgba::rgb(239, 68, 68), Rgba::rgb(220, 38, 38), Rgba::rgb(185, 28, 28), Rgba::rgb(127, 29, 29)),
        };
        c.fill_rot_round_rect_vgrad(
            tx(b.x + b.w * 0.5),
            ty(b.y + b.h * 0.5),
            (b.w * scale).max(3.0),
            (b.h * scale).max(3.0),
            0.0,
            1.5,
            top,
            mid,
            bot,
            Some((1.0, edge)),
        );
    }
    for bo in &def.boulders {
        let bx = tx(bo.cx);
        let by = ty(bo.cy);
        let br = (bo.r * scale).max(6.0);
        c.fill_circle(bx, by, br, Rgba::rgb(148, 163, 184));
        c.stroke_circle(bx, by, br, 1.3, Rgba::rgb(30, 41, 59));
    }
    for p in &def.pigs {
        let px = tx(p.cx);
        let py = ty(p.cy);
        let pr = (p.kind.radius() * scale).max(5.5);
        c.fill_circle(px, py, pr, Rgba::rgb(101, 201, 53));
        c.stroke_circle(px, py, pr, 1.2, Rgba::rgb(43, 110, 20));
        c.fill_ellipse(px, py + pr * 0.14, pr * 0.36, pr * 0.25, 0.0, Rgba::rgb(140, 240, 72));
        if matches!(p.kind, PigKind::King | PigKind::Boss) {
            let crown = [
                (px - pr * 0.5, py - pr * 0.72),
                (px - pr * 0.55, py - pr * 1.25),
                (px, py - pr * 1.05),
                (px + pr * 0.55, py - pr * 1.25),
                (px + pr * 0.5, py - pr * 0.72),
            ];
            c.fill_polygon(&crown, Rgba::rgb(250, 204, 21));
        }
    }
    c.data
}

fn draw_boulder(c: &mut AbCanvas, bo: &BoulderBody, sx: f32, sy: f32, sc: f32) {
    let r = bo.r * sc;
    let (s, co) = bo.angle.sin_cos();
    let tr = |lx: f32, ly: f32| -> (f32, f32) { (sx + lx * co - ly * s, sy + lx * s + ly * co) };
    let (lx, ly) = tr(-r * 0.3, -r * 0.32);
    c.fill_circle_grad(
        sx,
        sy,
        r,
        lx,
        ly,
        &[
            (0.0, Rgba::rgb(226, 232, 240)),
            (0.55, Rgba::rgb(148, 163, 184)),
            (1.0, Rgba::rgb(51, 65, 85)),
        ],
    );
    c.stroke_circle(sx, sy, r, (r * 0.09).max(1.8), Rgba::rgb(15, 23, 42));
    // Rotating rocky crack facets
    let crack = Rgba::rgba(30, 41, 59, 130);
    let p0 = tr(-r * 0.4, -r * 0.2);
    let p1 = tr(r * 0.1, r * 0.1);
    let p2 = tr(r * 0.45, -r * 0.15);
    let p3 = tr(-r * 0.1, r * 0.55);
    c.draw_line(p0.0, p0.1, p1.0, p1.1, 1.5, crack);
    c.draw_line(p1.0, p1.1, p2.0, p2.1, 1.5, crack);
    c.draw_line(p1.0, p1.1, p3.0, p3.1, 1.5, crack);
}

fn draw_banner(c: &mut AbCanvas, _bn: &BannerSpec, sx: f32, sy: f32, sc: f32, time: f32) {
    let wave = (time * 3.8 + sx * 0.04).sin() * 3.0 * sc;
    let pole_h = 58.0 * sc;
    c.draw_line(sx, sy, sx, sy - pole_h, (3.6 * sc).max(2.0), Rgba::rgb(250, 204, 21));
    let flag = [
        (sx + 1.5 * sc, sy - pole_h + 2.0 * sc),
        (sx + 34.0 * sc, sy - pole_h + 12.0 * sc + wave),
        (sx + 24.0 * sc, sy - pole_h + 22.0 * sc + wave * 0.7),
        (sx + 34.0 * sc, sy - pole_h + 32.0 * sc + wave),
        (sx + 1.5 * sc, sy - pole_h + 34.0 * sc),
    ];
    c.fill_polygon(&flag, Rgba::rgb(225, 29, 72));
    c.stroke_polygon(&flag, 1.2, Rgba::rgb(159, 18, 57));
}

pub fn render_hud_icon(icon: HudIcon) -> Vec<u8> {
    let mut c = AbCanvas::new(ICON_SZ, ICON_SZ, Rgba::rgba(0, 0, 0, 0));
    let w = Rgba::rgb(255, 255, 255);
    match icon {
        HudIcon::Back => {
            c.draw_line(29.0, 11.0, 16.0, 24.0, 5.2, w);
            c.draw_line(16.0, 24.0, 29.0, 37.0, 5.2, w);
        }
        HudIcon::Retry => {
            c.fill_arc_ring(24.0, 25.0, 12.0, 4.4, -0.4, PI * 1.68, w);
            c.fill_triangle((31.0, 9.0), (37.0, 19.0), (25.0, 18.0), w);
        }
        HudIcon::Zoom => {
            c.stroke_circle(21.5, 21.5, 9.5, 4.2, w);
            c.draw_line(28.8, 28.8, 37.0, 37.0, 4.6, w);
        }
    }
    c.data
}
