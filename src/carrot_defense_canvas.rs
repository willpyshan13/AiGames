//! 《保卫萝卜 · 萌系塔防》2.5D 等距 3D 黏土草垫、平滑弧形鹅卵石路、接地阴影、等距射程椭圆与迷你沙盘画板。
//! 采用 1176×540（0.75× 设计分辨率）透明 RGBA 缓冲 + 线性采样，兼顾高清抗锯齿与手机端 60 FPS。

use crate::carrot_defense_game::{
    BeamKind, CarrotDefenseGame, FocusTarget, ProjKind, SelectionState,
};
use crate::carrot_defense_levels::{
    cell_center, grid_to_screen, iso_range_radii, screen_to_grid, LevelDef, MonsterKind, PropKind,
    TurretKind, DESIGN_H, DESIGN_W, GRID_COLS, GRID_ROWS, ISO_OX, ISO_OY, ISO_UX, ISO_UY, ISO_VX,
    ISO_VY,
};

pub const CD_CW: usize = 1176;
pub const CD_CH: usize = 540;
const SCALE: f32 = CD_CW as f32 / DESIGN_W; // 0.75

pub const MINI_W: usize = 460;
pub const MINI_H: usize = 220;

#[inline]
fn blend_px(buf: &mut [u8], w: usize, h: usize, x: i32, y: i32, r: u8, g: u8, b: u8, a: u8) {
    if a == 0 || x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return;
    }
    let idx = ((y as usize) * w + (x as usize)) * 4;
    let sa = a as f32 / 255.0;
    let da = buf[idx + 3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 1e-4 {
        return;
    }
    let inv = 1.0 - sa;
    buf[idx] = ((r as f32 * sa + buf[idx] as f32 * da * inv) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    buf[idx + 1] = ((g as f32 * sa + buf[idx + 1] as f32 * da * inv) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    buf[idx + 2] = ((b as f32 * sa + buf[idx + 2] as f32 * da * inv) / out_a)
        .round()
        .clamp(0.0, 255.0) as u8;
    buf[idx + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
}

#[inline]
fn hash_noise(x: i32, y: i32) -> f32 {
    let mut n = (x.wrapping_mul(374761393)).wrapping_add(y.wrapping_mul(668265263));
    n = (n ^ (n >> 13)).wrapping_mul(1274126177);
    let u = (n ^ (n >> 16)) as u32;
    (u & 0xFFFF) as f32 / 65535.0
}

#[inline]
fn smooth_grain(x: f32, y: f32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);
    let a = hash_noise(ix, iy);
    let b = hash_noise(ix + 1, iy);
    let c = hash_noise(ix, iy + 1);
    let d = hash_noise(ix + 1, iy + 1);
    let ab = a + (b - a) * ux;
    let cd = c + (d - c) * ux;
    (ab + (cd - ab) * uy) * 2.0 - 1.0
}

#[inline]
fn rbox_sdf(u: f32, v: f32, half: f32, rad: f32) -> f32 {
    let qx = u.abs() - (half - rad);
    let qy = v.abs() - (half - rad);
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rad
}

#[inline]
fn clamp_u8(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn fill_rrect(
    buf: &mut [u8],
    w: usize,
    h: usize,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    rad: f32,
    col: [u8; 4],
) {
    let min_x = (x0.floor() as i32 - 1).max(0);
    let max_x = (x1.ceil() as i32 + 1).min(w as i32 - 1);
    let min_y = (y0.floor() as i32 - 1).max(0);
    let max_y = (y1.ceil() as i32 + 1).min(h as i32 - 1);
    let r = rad.min((x1 - x0) * 0.5).min((y1 - y0) * 0.5).max(0.0);
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let hx = (x1 - x0) * 0.5 - r;
    let hy = (y1 - y0) * 0.5 - r;

    for y in min_y..=max_y {
        let qy = (y as f32 + 0.5 - cy).abs() - hy;
        for x in min_x..=max_x {
            let qx = (x as f32 + 0.5 - cx).abs() - hx;
            let dist = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r;
            if dist < 0.7 {
                let cov = (0.7 - dist).clamp(0.0, 1.0);
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], (col[3] as f32 * cov) as u8);
            }
        }
    }
}

fn fill_ellipse(buf: &mut [u8], w: usize, h: usize, cx: f32, cy: f32, rx: f32, ry: f32, col: [u8; 4]) {
    let min_x = ((cx - rx).floor() as i32 - 1).max(0);
    let max_x = ((cx + rx).ceil() as i32 + 1).min(w as i32 - 1);
    let min_y = ((cy - ry).floor() as i32 - 1).max(0);
    let max_y = ((cy + ry).ceil() as i32 + 1).min(h as i32 - 1);
    let rx = rx.max(1.0);
    let ry = ry.max(1.0);
    let avg_r = (rx * ry).sqrt();
    for y in min_y..=max_y {
        let ny = (y as f32 + 0.5 - cy) / ry;
        for x in min_x..=max_x {
            let nx = (x as f32 + 0.5 - cx) / rx;
            let d = (nx.hypot(ny) - 1.0) * avg_r;
            if d < 0.9 {
                let cov = (0.9 - d).clamp(0.0, 1.0);
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], (col[3] as f32 * cov) as u8);
            }
        }
    }
}

fn fill_soft_shadow(buf: &mut [u8], w: usize, h: usize, cx: f32, cy: f32, rx: f32, ry: f32, max_alpha: u8) {
    let min_x = ((cx - rx).floor() as i32 - 1).max(0);
    let max_x = ((cx + rx).ceil() as i32 + 1).min(w as i32 - 1);
    let min_y = ((cy - ry).floor() as i32 - 1).max(0);
    let max_y = ((cy + ry).ceil() as i32 + 1).min(h as i32 - 1);
    let rx = rx.max(1.0);
    let ry = ry.max(1.0);
    for y in min_y..=max_y {
        let ny = (y as f32 + 0.5 - cy) / ry;
        for x in min_x..=max_x {
            let nx = (x as f32 + 0.5 - cx) / rx;
            let d2 = nx * nx + ny * ny;
            if d2 < 1.0 {
                let falloff = (1.0 - d2).powf(1.45);
                blend_px(buf, w, h, x, y, 42, 34, 16, (max_alpha as f32 * falloff) as u8);
            }
        }
    }
}

fn stroke_ellipse(buf: &mut [u8], w: usize, h: usize, cx: f32, cy: f32, rx: f32, ry: f32, lw: f32, col: [u8; 4]) {
    let hw = lw * 0.5;
    let min_x = ((cx - rx - hw).floor() as i32 - 2).max(0);
    let max_x = ((cx + rx + hw).ceil() as i32 + 2).min(w as i32 - 1);
    let min_y = ((cy - ry - hw).floor() as i32 - 2).max(0);
    let max_y = ((cy + ry + hw).ceil() as i32 + 2).min(h as i32 - 1);
    let rx = rx.max(1.0);
    let ry = ry.max(1.0);
    for y in min_y..=max_y {
        let dy = y as f32 + 0.5 - cy;
        let ny = dy / ry;
        for x in min_x..=max_x {
            let dx = x as f32 + 0.5 - cx;
            let nx = dx / rx;
            let r = nx.hypot(ny);
            if r < 1e-4 {
                continue;
            }
            // Approximate Euclidean distance to ellipse using gradient magnitude
            let f = r - 1.0;
            let gx = nx / (rx * r);
            let gy = ny / (ry * r);
            let g_len = gx.hypot(gy).max(1e-5);
            let dist = (f / g_len).abs() - hw;
            if dist < 0.85 {
                let cov = (0.85 - dist).clamp(0.0, 1.0);
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], (col[3] as f32 * cov) as u8);
            }
        }
    }
}

fn fill_circle(buf: &mut [u8], w: usize, h: usize, cx: f32, cy: f32, r: f32, col: [u8; 4]) {
    let min_x = ((cx - r).floor() as i32 - 1).max(0);
    let max_x = ((cx + r).ceil() as i32 + 1).min(w as i32 - 1);
    let min_y = ((cy - r).floor() as i32 - 1).max(0);
    let max_y = ((cy + r).ceil() as i32 + 1).min(h as i32 - 1);
    for y in min_y..=max_y {
        let dy = y as f32 + 0.5 - cy;
        for x in min_x..=max_x {
            let dx = x as f32 + 0.5 - cx;
            let dist = dx.hypot(dy) - r;
            if dist < 0.8 {
                let cov = (0.8 - dist).clamp(0.0, 1.0);
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], (col[3] as f32 * cov) as u8);
            }
        }
    }
}

fn stroke_circle(buf: &mut [u8], w: usize, h: usize, cx: f32, cy: f32, r: f32, lw: f32, col: [u8; 4]) {
    let hw = lw * 0.5;
    let min_x = ((cx - r - hw).floor() as i32 - 1).max(0);
    let max_x = ((cx + r + hw).ceil() as i32 + 1).min(w as i32 - 1);
    let min_y = ((cy - r - hw).floor() as i32 - 1).max(0);
    let max_y = ((cy + r + hw).ceil() as i32 + 1).min(h as i32 - 1);
    for y in min_y..=max_y {
        let dy = y as f32 + 0.5 - cy;
        for x in min_x..=max_x {
            let dx = x as f32 + 0.5 - cx;
            let dist = (dx.hypot(dy) - r).abs() - hw;
            if dist < 0.8 {
                let cov = (0.8 - dist).clamp(0.0, 1.0);
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], (col[3] as f32 * cov) as u8);
            }
        }
    }
}

fn draw_line(buf: &mut [u8], w: usize, h: usize, x0: f32, y0: f32, x1: f32, y1: f32, lw: f32, col: [u8; 4]) {
    let hw = lw * 0.5;
    let min_x = (x0.min(x1) - hw - 1.0).floor().max(0.0) as i32;
    let max_x = (x0.max(x1) + hw + 1.0).ceil().min(w as f32 - 1.0) as i32;
    let min_y = (y0.min(y1) - hw - 1.0).floor().max(0.0) as i32;
    let max_y = (y0.max(y1) + hw + 1.0).ceil().min(h as f32 - 1.0) as i32;
    let vx = x1 - x0;
    let vy = y1 - y0;
    let len2 = (vx * vx + vy * vy).max(1e-4);

    for y in min_y..=max_y {
        let py = y as f32 + 0.5;
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let t = (((px - x0) * vx + (py - y0) * vy) / len2).clamp(0.0, 1.0);
            let dist = (px - (x0 + vx * t)).hypot(py - (y0 + vy * t)) - hw;
            if dist < 0.8 {
                let cov = (0.8 - dist).clamp(0.0, 1.0);
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], (col[3] as f32 * cov) as u8);
            }
        }
    }
}

fn fill_tri(buf: &mut [u8], w: usize, h: usize, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), col: [u8; 4]) {
    let min_x = p0.0.min(p1.0).min(p2.0).floor().max(0.0) as i32;
    let max_x = p0.0.max(p1.0).max(p2.0).ceil().min(w as f32 - 1.0) as i32;
    let min_y = p0.1.min(p1.1).min(p2.1).floor().max(0.0) as i32;
    let max_y = p0.1.max(p1.1).max(p2.1).ceil().min(h as f32 - 1.0) as i32;
    let area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p2.0 - p0.0) * (p1.1 - p0.1);
    if area.abs() < 1e-4 {
        return;
    }
    let sign = if area > 0.0 { 1.0 } else { -1.0 };
    for y in min_y..=max_y {
        let py = y as f32 + 0.5;
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let e0 = ((p1.0 - p0.0) * (py - p0.1) - (p1.1 - p0.1) * (px - p0.0)) * sign;
            let e1 = ((p2.0 - p1.0) * (py - p1.1) - (p2.1 - p1.1) * (px - p1.0)) * sign;
            let e2 = ((p0.0 - p2.0) * (py - p2.1) - (p0.1 - p2.1) * (px - p2.0)) * sign;
            if e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0 {
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], col[3]);
            }
        }
    }
}

/// Build smooth rounded polyline in grid coordinates `(cf, rf)` with quadratic corner fillets!
fn build_smooth_path_grid(path: &[(u8, u8)]) -> Vec<(f32, f32)> {
    if path.is_empty() {
        return Vec::new();
    }
    // Extract corner vertices only
    let mut corners: Vec<(f32, f32)> = Vec::new();
    for (i, &(c, r)) in path.iter().enumerate() {
        let pt = (c as f32 + 0.5, r as f32 + 0.5);
        if i == 0 || i + 1 == path.len() {
            corners.push(pt);
        } else {
            let (pc, pr) = path[i - 1];
            let (nc, nr) = path[i + 1];
            let dx1 = c as i32 - pc as i32;
            let dy1 = r as i32 - pr as i32;
            let dx2 = nc as i32 - c as i32;
            let dy2 = nr as i32 - r as i32;
            if dx1 != dx2 || dy1 != dy2 {
                corners.push(pt);
            }
        }
    }

    // Extend start/end slightly outward for visual road entrance & carrot pad
    let mut out = Vec::new();
    if corners.len() >= 2 {
        let (sx, sy) = corners[0];
        let (nx, ny) = corners[1];
        let len = (nx - sx).hypot(ny - sy).max(1e-4);
        let ux = (nx - sx) / len;
        let uy = (ny - sy) / len;
        out.push((sx - ux * 0.42, sy - uy * 0.42));
    }

    let rad = 0.42f32;
    for i in 0..corners.len() {
        if i == 0 || i + 1 == corners.len() {
            out.push(corners[i]);
            continue;
        }
        let p_prev = corners[i - 1];
        let p_cur = corners[i];
        let p_next = corners[i + 1];
        let v1 = (p_prev.0 - p_cur.0, p_prev.1 - p_cur.1);
        let v2 = (p_next.0 - p_cur.0, p_next.1 - p_cur.1);
        let l1 = v1.0.hypot(v1.1).max(1e-4);
        let l2 = v2.0.hypot(v2.1).max(1e-4);
        let d = rad.min(l1 * 0.46).min(l2 * 0.46);
        let a = (p_cur.0 + v1.0 / l1 * d, p_cur.1 + v1.1 / l1 * d);
        let b = (p_cur.0 + v2.0 / l2 * d, p_cur.1 + v2.1 / l2 * d);
        for k in 0..=8 {
            let t = k as f32 / 8.0;
            let mt = 1.0 - t;
            let x = mt * mt * a.0 + 2.0 * mt * t * p_cur.0 + t * t * b.0;
            let y = mt * mt * a.1 + 2.0 * mt * t * p_cur.1 + t * t * b.1;
            out.push((x, y));
        }
    }

    if corners.len() >= 2 {
        let n = corners.len();
        let (px, py) = corners[n - 2];
        let (ex, ey) = corners[n - 1];
        let len = (ex - px).hypot(ey - py).max(1e-4);
        out.push((ex + (ex - px) / len * 0.16, ey + (ey - py) / len * 0.16));
    }
    out
}

/// Evaluate shortest distance from grid point `(cg, rg)` to smooth polyline + arc length `s` & lateral offset `lat`.
fn sample_polyline_dist(pts: &[(f32, f32)], cum_len: &[f32], cg: f32, rg: f32) -> (f32, f32, f32) {
    let mut best_d2 = f32::MAX;
    let mut best_s = 0.0f32;
    let mut best_lat = 0.0f32;
    for i in 0..pts.len().saturating_sub(1) {
        let (ax, ay) = pts[i];
        let (bx, by) = pts[i + 1];
        let vx = bx - ax;
        let vy = by - ay;
        let l2 = (vx * vx + vy * vy).max(1e-6);
        let t = (((cg - ax) * vx + (rg - ay) * vy) / l2).clamp(0.0, 1.0);
        let px = ax + vx * t;
        let py = ay + vy * t;
        let dx = cg - px;
        let dy = rg - py;
        let d2 = dx * dx + dy * dy;
        if d2 < best_d2 {
            best_d2 = d2;
            let seg_len = l2.sqrt();
            best_s = cum_len[i] + seg_len * t;
            // Signed lateral coordinate perpendicular to road tangent
            let nx = -vy / seg_len;
            let ny = vx / seg_len;
            best_lat = dx * nx + dy * ny;
        }
    }
    (best_d2.sqrt(), best_s, best_lat)
}

/// Render an isometric rounded grass pad cushion into `buf` with custom scale transform!
fn draw_iso_grass_pad(
    buf: &mut [u8],
    w: usize,
    h: usize,
    cx_sc: f32,
    cy_sc: f32,
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
    wall_h: f32,
    alt: bool,
    g_top: [u8; 3],
    g_side: [u8; 3],
    g_hi: [u8; 3],
    g_shd: [u8; 3],
    with_grain: bool,
) {
    let det = ux * vy - vx * uy;
    let half_w = ux.abs() * 0.56 + vx.abs() * 0.56;
    let half_h = uy.abs() * 0.56 + vy.abs() * 0.56;
    let min_x = (cx_sc - half_w - 3.0).floor().max(0.0) as i32;
    let max_x = (cx_sc + half_w + 3.0).ceil().min(w as f32 - 1.0) as i32;
    let min_y = (cy_sc - half_h - 3.0).floor().max(0.0) as i32;
    let max_y = (cy_sc + half_h + wall_h + 9.0).ceil().min(h as f32 - 1.0) as i32;

    let pad_half = 0.455f32;
    let pad_rad = 0.145f32;
    let aa = 0.032f32;

    let top_base = [
        if alt { g_top[0] } else { g_top[0].saturating_sub(9) },
        if alt { g_top[1] } else { g_top[1].saturating_sub(7) },
        if alt { g_top[2] } else { g_top[2].saturating_sub(7) },
    ];

    for y in min_y..=max_y {
        let py = y as f32 + 0.5;
        // Local offsets for top, side bottom, and shadow
        let ry_top = py - cy_sc;
        let ry_bot = py - (cy_sc + wall_h);
        let ry_shd = py - (cy_sc + wall_h + 5.5);

        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let rx = px - cx_sc;

            // 1. Soft ground ambient occlusion drop shadow
            let su = ((rx - 1.0) * vy - ry_shd * vx) / det;
            let sv = (ux * ry_shd - uy * (rx - 1.0)) / det;
            let sd = rbox_sdf(su, sv, pad_half + 0.015, pad_rad + 0.02);
            if sd < 0.08 {
                let fall = (1.0 - ((sd + 0.08) / 0.16).clamp(0.0, 1.0)).powf(1.2);
                blend_px(buf, w, h, x, y, g_shd[0], g_shd[1], g_shd[2], (92.0 * fall) as u8);
            }

            // 2. Thick 3D extruded clay wall (sweep bottom face + vertical side band)
            let bu = (rx * vy - ry_bot * vx) / det;
            let bv = (ux * ry_bot - uy * rx) / det;
            let bd = rbox_sdf(bu, bv, pad_half, pad_rad);
            let tu = (rx * vy - ry_top * vx) / det;
            let tv = (ux * ry_top - uy * rx) / det;
            let td = rbox_sdf(tu, tv, pad_half, pad_rad);

            let in_wall = if td > 0.0 && bd < aa {
                // Check vertical mid slices only when outside top face and near bottom skirt
                let mut hit_t = -1.0f32;
                let samples = if wall_h > 4.0 { 4 } else { 2 };
                for si in 1..=samples {
                    let frac = si as f32 / samples as f32;
                    let ryi = py - (cy_sc + wall_h * frac);
                    let mui = (rx * vy - ryi * vx) / det;
                    let mvi = (ux * ryi - uy * rx) / det;
                    if rbox_sdf(mui, mvi, pad_half, pad_rad) < 0.0 {
                        hit_t = frac;
                        break;
                    }
                }
                if hit_t < 0.0 && bd < 0.0 { 1.0 } else { hit_t }
            } else {
                -1.0
            };

            if in_wall >= 0.0 {
                // Directional light: bottom-left wall edge catches warm sun; bottom-right edge is deeper cool shade
                let side_lit = if tu > tv { 0.80 } else { 1.06 };
                let grad = (1.0 - in_wall * 0.24) * side_lit;
                let grain = if with_grain { smooth_grain(px * 0.25, py * 0.25) * 4.5 } else { 0.0 };
                let a = if bd > -aa { ((aa - bd) / (aa * 1.4)).clamp(0.0, 1.0) * 255.0 } else { 255.0 };
                blend_px(
                    buf, w, h, x, y,
                    clamp_u8(g_side[0] as f32 * grad + grain),
                    clamp_u8(g_side[1] as f32 * grad + grain),
                    clamp_u8(g_side[2] as f32 * grad + grain * 0.5),
                    a as u8,
                );
            }

            // 3. Velvety sunlit top cushion face
            if td < aa {
                let cov = ((aa - td) / aa).clamp(0.0, 1.0);
                // Sun from upper-left (-u, +v) -> soft convex pillow lighting
                let sun = (0.50 - tu * 0.32 + tv * 0.38).clamp(0.0, 1.0);
                let rim = ((td + 0.14) / 0.14).clamp(0.0, 1.0);
                let bevel_hi = rim * (0.35 + 0.65 * (tv - tu).max(0.0));
                let grain = if with_grain {
                    smooth_grain(px * 0.22, py * 0.22) * 5.8 + smooth_grain(px * 0.55, py * 0.55) * 2.6
                } else {
                    0.0
                };
                let r = top_base[0] as f32 * (0.90 + 0.14 * sun) + (g_hi[0] as f32 - top_base[0] as f32) * (bevel_hi * 0.28 + sun * 0.14) + grain;
                let g = top_base[1] as f32 * (0.90 + 0.14 * sun) + (g_hi[1] as f32 - top_base[1] as f32) * (bevel_hi * 0.28 + sun * 0.14) + grain * 1.1;
                let b = top_base[2] as f32 * (0.90 + 0.14 * sun) + (g_hi[2] as f32 - top_base[2] as f32) * (bevel_hi * 0.24 + sun * 0.10) + grain * 0.55;
                blend_px(buf, w, h, x, y, clamp_u8(r), clamp_u8(g), clamp_u8(b), (cov * 255.0) as u8);
            }
        }
    }
}

/// Render smooth curving 2.5D cobblestone road onto `buf` inside the grid bounding box!
fn draw_iso_cobble_road(
    buf: &mut [u8],
    w: usize,
    h: usize,
    def: &LevelDef,
    ox: f32,
    oy: f32,
    ux: f32,
    uy: f32,
    vx: f32,
    vy: f32,
    p_a: [u8; 3],
    p_b: [u8; 3],
    p_mortar: [u8; 3],
    p_edge: [u8; 3],
    detailed: bool,
) {
    let poly = build_smooth_path_grid(&def.path);
    if poly.len() < 2 {
        return;
    }
    let mut cum_len = vec![0.0f32; poly.len()];
    for i in 1..poly.len() {
        cum_len[i] = cum_len[i - 1] + (poly[i].0 - poly[i - 1].0).hypot(poly[i].1 - poly[i - 1].1);
    }
    let det = ux * vy - vx * uy;

    // Tight pixel bounding box covering the whole isometric road
    let mut min_x = w as f32;
    let mut max_x = 0.0f32;
    let mut min_y = h as f32;
    let mut max_y = 0.0f32;
    for &(cg, rg) in &poly {
        let sx = ox + cg * ux + rg * vx;
        let sy = oy + cg * uy + rg * vy;
        min_x = min_x.min(sx - ux.abs() * 0.8);
        max_x = max_x.max(sx + ux.abs() * 0.8);
        min_y = min_y.min(sy - uy.abs() * 1.1);
        max_y = max_y.max(sy + uy.abs() * 1.1);
    }
    let ix0 = min_x.floor().max(0.0) as i32;
    let ix1 = max_x.ceil().min(w as f32 - 1.0) as i32;
    let iy0 = min_y.floor().max(0.0) as i32;
    let iy1 = max_y.ceil().min(h as f32 - 1.0) as i32;

    let road_hw = 0.36f32; // half-width in grid cells
    let curb_hw = 0.435f32;
    let shd_hw = 0.485f32;

    // Coarse cell-grid prefilter? No, skip pixels far outside the board first for fast debug perf!
    for y in iy0..=iy1 {
        let py = y as f32 + 0.5;
        let ry = py - oy;
        for x in ix0..=ix1 {
            let px = x as f32 + 0.5;
            let rx = px - ox;
            let cg = (rx * vy - ry * vx) / det;
            let rg = (ux * ry - uy * rx) / det;
            if cg < -0.9 || cg > GRID_COLS as f32 + 0.6 || rg < -0.6 || rg > GRID_ROWS as f32 + 0.6 {
                continue;
            }
            let (dist, s, lat) = sample_polyline_dist(&poly, &cum_len, cg, rg);
            if dist > shd_hw {
                continue;
            }

            if dist > curb_hw {
                // Soft sunken earth outer shadow
                let fall = (1.0 - (dist - curb_hw) / (shd_hw - curb_hw)).clamp(0.0, 1.0);
                blend_px(buf, w, h, x, y, p_edge[0], p_edge[1], p_edge[2], (145.0 * fall) as u8);
            } else if dist > road_hw {
                // Raised warm curb lip
                let t = (dist - road_hw) / (curb_hw - road_hw);
                let shade = 0.86 + 0.14 * (1.0 - t);
                let r = p_edge[0] as f32 * (0.45 * t) + p_mortar[0] as f32 * (1.0 - 0.45 * t);
                let g = p_edge[1] as f32 * (0.45 * t) + p_mortar[1] as f32 * (1.0 - 0.45 * t);
                let b = p_edge[2] as f32 * (0.45 * t) + p_mortar[2] as f32 * (1.0 - 0.45 * t);
                blend_px(buf, w, h, x, y, clamp_u8(r * shade), clamp_u8(g * shade), clamp_u8(b * shade), 245);
            } else {
                // Mortar bed + staggered rounded sunlit flagstones aligned smoothly to path tangent!
                if !detailed {
                    // Clean warm cream-tan ribbon for tiny level-select diorama minimaps
                    let grain = smooth_grain(s * 5.0, lat * 5.0) * 6.0;
                    blend_px(
                        buf, w, h, x, y,
                        clamp_u8(p_a[0] as f32 + grain),
                        clamp_u8(p_a[1] as f32 + grain),
                        clamp_u8(p_a[2] as f32 + grain * 0.7),
                        250,
                    );
                    continue;
                }
                let rows = 3.0f32;
                let row_f = (lat / (road_hw * 2.0) + 0.5) * rows;
                let row_i = row_f.floor() as i32;
                let v_loc = (row_f - row_i as f32) - 0.5;
                let stone_len = 0.27f32;
                let stagger = if row_i.rem_euclid(2) == 1 { 0.5 } else { 0.0 };
                let col_f = s / stone_len + stagger;
                let col_i = col_f.floor() as i32;
                let u_loc = (col_f - col_i as f32) - 0.5;

                // Rounded cobble SDF inside each staggered flagstone cell
                let sd = rbox_sdf(u_loc * 1.04, v_loc * 1.04, 0.44, 0.16);
                if sd > 0.0 {
                    // Warm mortar seam
                    blend_px(buf, w, h, x, y, p_mortar[0], p_mortar[1], p_mortar[2], 250);
                } else {
                    let cov = (-sd / 0.07).clamp(0.0, 1.0);
                    let jitter = hash_noise(col_i * 7 + 3, row_i * 13 + 5);
                    let base = if jitter > 0.52 { p_a } else { p_b };
                    let tint = (jitter - 0.5) * 14.0;
                    // Pillow highlight on upper half of every cobblestone
                    let dome = 1.0 - (u_loc * u_loc + v_loc * v_loc) * 0.38;
                    let hi = (-v_loc).max(0.0) * 18.0 * cov;
                    let r = base[0] as f32 * dome + tint + hi;
                    let g = base[1] as f32 * dome + tint + hi * 0.92;
                    let b = base[2] as f32 * dome + tint * 0.72 + hi * 0.72;
                    // Blend over mortar along soft rounded stone bevel
                    let mr = p_mortar[0] as f32;
                    let mg = p_mortar[1] as f32;
                    let mb = p_mortar[2] as f32;
                    blend_px(
                        buf, w, h, x, y,
                        clamp_u8(r * cov + mr * (1.0 - cov)),
                        clamp_u8(g * cov + mg * (1.0 - cov)),
                        clamp_u8(b * cov + mb * (1.0 - cov)),
                        253,
                    );
                }
            }
        }
    }
}

/// Render the static 2.5D sculpted clay grass pads + smooth curving cobblestone road ONCE per level!
pub fn render_terrain_layer(buf: &mut [u8], def: &LevelDef) {
    buf.fill(0);
    let (g_top, g_side, g_hi, g_shd) = def.theme.grass_palette();
    let (p_a, p_b, p_mortar, p_edge) = def.theme.path_palette();

    // Pass 1: Smooth curving cobblestone road bed
    draw_iso_cobble_road(
        buf, CD_CW, CD_CH, def,
        ISO_OX * SCALE, ISO_OY * SCALE,
        ISO_UX * SCALE, ISO_UY * SCALE,
        ISO_VX * SCALE, ISO_VY * SCALE,
        p_a, p_b, p_mortar, p_edge,
        true,
    );

    // Pass 2: Painter-sorted 2.5D sculpted mossy clay grass cushions
    let mut pads: Vec<(u8, u8, f32)> = Vec::with_capacity(GRID_COLS * GRID_ROWS);
    for r in 0..GRID_ROWS as u8 {
        for c in 0..GRID_COLS as u8 {
            if !def.is_path(c, r) {
                let (_, cy) = cell_center(c, r);
                pads.push((c, r, cy));
            }
        }
    }
    pads.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));

    for (c, r, _) in pads {
        let (cx, cy) = cell_center(c, r);
        draw_iso_grass_pad(
            buf, CD_CW, CD_CH,
            cx * SCALE, (cy - 3.5) * SCALE,
            ISO_UX * SCALE, ISO_UY * SCALE,
            ISO_VX * SCALE, ISO_VY * SCALE,
            8.2,
            (c + r) % 2 == 0,
            g_top, g_side, g_hi, g_shd,
            true,
        );
    }
}

/// Overlay grounded contact shadows, glowing isometric tile selector, ambient halos & white range ellipse!
/// Rendered BELOW 3D sprites (`ZIndex(1)`).
pub fn render_battle_ground_fx(buf: &mut [u8], terrain: &[u8], g: &CarrotDefenseGame) {
    buf.copy_from_slice(terrain);
    let t_anim = g.anim_time;

    // 1. Selected empty tile: glowing isometric rounded diamond + centered emerald '+' badge
    if let SelectionState::EmptyTile(col, row) = g.selection {
        let (cx, cy) = cell_center(col, row);
        let scx = cx * SCALE;
        let scy = (cy - 3.5) * SCALE;
        let ux = ISO_UX * SCALE;
        let uy = ISO_UY * SCALE;
        let vx = ISO_VX * SCALE;
        let vy = ISO_VY * SCALE;
        let det = ux * vy - vx * uy;
        let hw = ux.abs() * 0.56 + vx.abs() * 0.56;
        let hh = uy.abs() * 0.56 + vy.abs() * 0.56;
        let pulse = 0.86 + 0.14 * (t_anim * 5.0).sin();

        let min_x = (scx - hw - 2.0).floor().max(0.0) as i32;
        let max_x = (scx + hw + 2.0).ceil().min(CD_CW as f32 - 1.0) as i32;
        let min_y = (scy - hh - 2.0).floor().max(0.0) as i32;
        let max_y = (scy + hh + 2.0).ceil().min(CD_CH as f32 - 1.0) as i32;
        for y in min_y..=max_y {
            let ry = y as f32 + 0.5 - scy;
            for x in min_x..=max_x {
                let rx = x as f32 + 0.5 - scx;
                let tu = (rx * vy - ry * vx) / det;
                let tv = (ux * ry - uy * rx) / det;
                let d = rbox_sdf(tu, tv, 0.455, 0.135);
                if d < 0.03 {
                    if d > -0.055 {
                        blend_px(buf, CD_CW, CD_CH, x, y, 255, 255, 255, (248.0 * pulse) as u8);
                    } else {
                        blend_px(buf, CD_CW, CD_CH, x, y, 255, 252, 206, (88.0 * pulse) as u8);
                    }
                }
            }
        }

        fill_circle(buf, CD_CW, CD_CH, scx, scy, 15.0, [46, 192, 92, 255]);
        stroke_circle(buf, CD_CW, CD_CH, scx, scy, 15.0, 2.2, [255, 255, 255, 255]);
        fill_rrect(buf, CD_CW, CD_CH, scx - 2.3, scy - 7.8, scx + 2.3, scy + 7.8, 1.8, [255, 255, 255, 255]);
        fill_rrect(buf, CD_CW, CD_CH, scx - 7.8, scy - 2.3, scx + 7.8, scy + 2.3, 1.8, [255, 255, 255, 255]);
    }

    // 2. Selected existing turret: TRUE 2.5D isometric white range ellipse!
    if let SelectionState::TurretTile(col, row) = g.selection {
        if let Some(tur) = g.turret_at(col, row) {
            let (cx, cy) = cell_center(col, row);
            let scx = cx * SCALE;
            let scy = (cy - 2.0) * SCALE;
            let (rx, ry) = iso_range_radii(tur.kind.range(tur.level));
            let srx = rx * SCALE;
            let sry = ry * SCALE;
            fill_ellipse(buf, CD_CW, CD_CH, scx, scy, srx, sry, [255, 255, 255, 58]);
            stroke_ellipse(buf, CD_CW, CD_CH, scx, scy, srx, sry, 2.6, [255, 255, 255, 238]);
            stroke_ellipse(buf, CD_CW, CD_CH, scx, scy, srx - 4.0, sry - 2.0, 1.0, [255, 255, 255, 92]);
        }
    }

    // 3. Ambient subtle aura halos beneath Sunflower & IceStar (matches design_carrot_02_battle.png!)
    for t in &g.turrets {
        let (tx, ty) = cell_center(t.col, t.row);
        let stx = tx * SCALE;
        let sty = ty * SCALE;
        match t.kind {
            TurretKind::Sunflower => {
                let p = 0.88 + 0.12 * (t_anim * 3.8 + t.id as f32).sin();
                stroke_ellipse(buf, CD_CW, CD_CH, stx, sty - 28.0, 38.0 * p, 14.0 * p, 2.2, [255, 236, 128, 128]);
            }
            TurretKind::IceStar => {
                let p = 0.84 + 0.16 * (t_anim * 3.0 + t.id as f32).cos();
                fill_ellipse(buf, CD_CW, CD_CH, stx, sty - 2.0, 28.0 * p, 13.0 * p, [168, 236, 255, 62]);
            }
            _ => {}
        }
    }

    // 4. Grounded soft elliptical contact shadows for every 3D toy sprite!
    let (sc, sr) = g.def.spawn_cell();
    let (sx, sy) = cell_center(sc, sr);
    fill_soft_shadow(buf, CD_CW, CD_CH, sx * SCALE, (sy + 4.0) * SCALE, 44.0, 17.0, 102);

    let (ec, er) = g.def.carrot_cell();
    let (ex, ey) = cell_center(ec, er);
    fill_soft_shadow(buf, CD_CW, CD_CH, ex * SCALE, (ey + 8.0) * SCALE, 42.0, 17.0, 120);

    for p in &g.props {
        let (px, py) = cell_center(p.col, p.row);
        let (rx, ry) = match p.kind {
            PropKind::Chest => (36.0, 15.0),
            PropKind::Pine => (29.0, 12.5),
            _ => (25.0, 11.0),
        };
        fill_soft_shadow(buf, CD_CW, CD_CH, px * SCALE, (py + 6.0) * SCALE, rx, ry, 110);
    }
    for t in &g.turrets {
        let (tx, ty) = cell_center(t.col, t.row);
        let k_lv = 1.0 + (t.level.saturating_sub(1) as f32) * 0.08;
        fill_soft_shadow(buf, CD_CW, CD_CH, tx * SCALE, (ty + 6.0) * SCALE, 32.0 * k_lv, 13.5 * k_lv, 118);
    }
    for m in &g.monsters {
        let hop = m.bob_phase.sin().abs();
        let shrink = 1.0 - hop * 0.16;
        let base_r = if m.kind == MonsterKind::Boss { 40.0 } else { 23.0 };
        fill_soft_shadow(buf, CD_CW, CD_CH, m.x * SCALE, (m.y + 4.0) * SCALE, base_r * shrink, base_r * 0.42 * shrink, 112);
    }
}

/// Overlay projectiles, shockwaves, beams, HP bars & bouncing red focus crosshair ON TOP of all 3D sprites (`ZIndex(1800)`)!
pub fn render_battle_top_fx(buf: &mut [u8], g: &CarrotDefenseGame) {
    buf.fill(0);
    let t_anim = g.anim_time;

    // 5. Beams, shockwaves & explosions (isometric ground ellipses for AoE waves!)
    for fx in &g.fx {
        let p = (1.0 - fx.timer / fx.duration.max(0.01)).clamp(0.0, 1.0);
        let fade = (1.0 - p).clamp(0.0, 1.0);
        match fx.kind {
            BeamKind::Magic => {
                let lw = 7.0 * fade + 1.5;
                draw_line(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, fx.x2 * SCALE, fx.y2 * SCALE, lw + 4.0, [186, 112, 255, (145.0 * fade) as u8]);
                draw_line(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, fx.x2 * SCALE, fx.y2 * SCALE, lw, [246, 224, 255, (242.0 * fade) as u8]);
            }
            BeamKind::IceWave => {
                let (rx, ry) = iso_range_radii(fx.radius);
                let s = 0.25 + 0.78 * p;
                fill_ellipse(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, rx * SCALE * s, ry * SCALE * s, [120, 214, 255, (64.0 * fade) as u8]);
                stroke_ellipse(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, rx * SCALE * s, ry * SCALE * s, 3.0, [220, 248, 255, (226.0 * fade) as u8]);
            }
            BeamKind::SunBurst => {
                let (rx, ry) = iso_range_radii(fx.radius);
                let s = 0.28 + 0.74 * p;
                fill_ellipse(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, rx * SCALE * s, ry * SCALE * s, [255, 220, 74, (74.0 * fade) as u8]);
                stroke_ellipse(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, rx * SCALE * s, ry * SCALE * s, 3.8, [255, 244, 156, (238.0 * fade) as u8]);
            }
            BeamKind::Explosion => {
                let r = fx.radius * SCALE * (0.30 + 0.72 * p);
                fill_circle(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, r, [255, 166, 62, (132.0 * fade) as u8]);
                fill_circle(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, r * 0.56, [255, 242, 182, (186.0 * fade) as u8]);
            }
            BeamKind::HitSpark => {
                let r = fx.radius * SCALE * (0.35 + 0.65 * p);
                fill_circle(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, r, [255, 246, 200, (148.0 * fade) as u8]);
            }
        }
    }

    // 6. Projectiles
    for pr in &g.projectiles {
        let sx = pr.x * SCALE;
        let sy = pr.y * SCALE;
        match pr.kind {
            ProjKind::Bottle => {
                let tx = sx - pr.angle.cos() * 18.0;
                let ty = sy - pr.angle.sin() * 18.0;
                draw_line(buf, CD_CW, CD_CH, tx, ty, sx, sy, 8.0, [146, 234, 255, 110]);
                draw_line(buf, CD_CW, CD_CH, tx, ty, sx, sy, 4.5, [224, 252, 255, 210]);
                fill_circle(buf, CD_CW, CD_CH, sx, sy, 7.2, [64, 194, 255, 255]);
                fill_circle(buf, CD_CW, CD_CH, sx - 1.6, sy - 1.6, 3.2, [238, 254, 255, 248]);
            }
            ProjKind::Rocket => {
                let tx = sx - pr.angle.cos() * 22.0;
                let ty = sy - pr.angle.sin() * 22.0;
                draw_line(buf, CD_CW, CD_CH, tx, ty, sx, sy, 8.0, [255, 178, 72, 200]);
                fill_circle(buf, CD_CW, CD_CH, tx, ty, 5.8, [255, 238, 178, 196]);
                fill_circle(buf, CD_CW, CD_CH, sx, sy, 7.4, [236, 62, 54, 255]);
                fill_circle(buf, CD_CW, CD_CH, sx + pr.angle.cos() * 3.0, sy + pr.angle.sin() * 3.0, 3.8, [255, 248, 242, 255]);
            }
            ProjKind::Fan => {
                fill_circle(buf, CD_CW, CD_CH, sx, sy, 9.0, [110, 234, 188, 235]);
                stroke_circle(buf, CD_CW, CD_CH, sx, sy, 9.0, 2.0, [255, 255, 255, 244]);
                let a = t_anim * 16.0;
                draw_line(buf, CD_CW, CD_CH, sx - a.cos() * 8.5, sy - a.sin() * 8.5, sx + a.cos() * 8.5, sy + a.sin() * 8.5, 3.4, [255, 224, 96, 255]);
            }
            ProjKind::Poison => {
                fill_circle(buf, CD_CW, CD_CH, sx, sy, 6.5, [82, 226, 78, 255]);
                stroke_circle(buf, CD_CW, CD_CH, sx, sy, 6.5, 1.5, [235, 255, 225, 232]);
            }
            ProjKind::OctopusBubble => {
                fill_circle(buf, CD_CW, CD_CH, sx, sy, 6.8, [96, 218, 242, 198]);
                stroke_circle(buf, CD_CW, CD_CH, sx, sy, 6.8, 1.6, [255, 255, 255, 238]);
            }
        }
    }

    // 7. Compact HP bars above damaged/focused props & monsters
    for p in &g.props {
        let is_focused = g.focus == Some(FocusTarget::Prop(p.id));
        if p.hp < p.max_hp || is_focused {
            let (px, py) = cell_center(p.col, p.row);
            draw_hp_bar(buf, px * SCALE, (py - 92.0) * SCALE, 54.0, (p.hp / p.max_hp).clamp(0.0, 1.0));
        }
    }
    for m in &g.monsters {
        let is_focused = g.focus == Some(FocusTarget::Monster(m.id));
        if m.hp < m.max_hp || is_focused || m.kind == MonsterKind::Boss {
            let bw = if m.kind == MonsterKind::Boss { 72.0 } else { 42.0 };
            let by = if m.kind == MonsterKind::Boss { 118.0 } else { 76.0 };
            draw_hp_bar(buf, m.x * SCALE, (m.y - by) * SCALE, bw, (m.hp / m.max_hp).clamp(0.0, 1.0));
        }
    }

    // 8. Bouncing RED target crosshair + downward marker over focus_target!
    if let Some(ft) = g.focus {
        let target_pos = match ft {
            FocusTarget::Prop(pid) => g.props.iter().find(|p| p.id == pid).map(|p| {
                let (px, py) = cell_center(p.col, p.row);
                (px, py - 38.0)
            }),
            FocusTarget::Monster(mid) => g.monsters.iter().find(|m| m.id == mid).map(|m| (m.x, m.y - 32.0)),
        };
        if let Some((fx, fy)) = target_pos {
            let bounce = (t_anim * 7.0).sin().abs() * 5.0;
            let sx = fx * SCALE;
            let sy = fy * SCALE;
            draw_crosshair(buf, sx, sy, 19.5);
            let py = (fy - 36.0 - bounce) * SCALE;
            fill_tri(buf, CD_CW, CD_CH, (sx - 8.5, py - 2.0), (sx + 8.5, py - 2.0), (sx, py + 9.0), [255, 255, 255, 255]);
            fill_tri(buf, CD_CW, CD_CH, (sx - 6.0, py - 1.0), (sx + 6.0, py - 1.0), (sx, py + 6.5), [238, 38, 48, 255]);
        }
    }
}

fn draw_hp_bar(buf: &mut [u8], cx: f32, cy: f32, bw: f32, ratio: f32) {
    let x0 = cx - bw * 0.5;
    let x1 = cx + bw * 0.5;
    let y0 = cy - 4.5;
    let y1 = cy + 4.5;
    fill_rrect(buf, CD_CW, CD_CH, x0 - 1.2, y0 - 1.2, x1 + 1.2, y1 + 1.2, 4.5, [42, 24, 14, 236]);
    let fill_col = if ratio > 0.55 {
        [156, 236, 62, 255]
    } else if ratio > 0.25 {
        [255, 198, 52, 255]
    } else {
        [244, 72, 62, 255]
    };
    let fx1 = x0 + (x1 - x0 - 3.0) * ratio.max(0.05) + 1.5;
    fill_rrect(buf, CD_CW, CD_CH, x0 + 1.5, y0 + 1.5, fx1, y1 - 1.5, 2.5, fill_col);
}

fn draw_crosshair(buf: &mut [u8], cx: f32, cy: f32, r: f32) {
    let white = [255, 255, 255, 248];
    let red = [238, 38, 48, 255];
    stroke_circle(buf, CD_CW, CD_CH, cx, cy, r, 5.4, white);
    for (dx, dy) in [(1.0f32, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        draw_line(buf, CD_CW, CD_CH, cx + dx * r * 0.50, cy + dy * r * 0.50, cx + dx * r * 1.44, cy + dy * r * 1.44, 5.4, white);
    }
    stroke_circle(buf, CD_CW, CD_CH, cx, cy, r, 2.8, red);
    for (dx, dy) in [(1.0f32, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        draw_line(buf, CD_CW, CD_CH, cx + dx * r * 0.50, cy + dy * r * 0.50, cx + dx * r * 1.44, cy + dy * r * 1.44, 2.8, red);
    }
    fill_circle(buf, CD_CW, CD_CH, cx, cy, 3.8, white);
    fill_circle(buf, CD_CW, CD_CH, cx, cy, 2.2, red);
}

/// Lush 2.5D isometric mini-diorama preview for Level-Select cards!
pub fn render_level_minimap(def: &LevelDef) -> Vec<u8> {
    let mut buf = vec![0u8; MINI_W * MINI_H * 4];
    let (g_top, g_side, g_hi, g_shd) = def.theme.grass_palette();
    let (p_a, p_b, p_mortar, p_edge) = def.theme.path_palette();

    // Scale 12×7 isometric grid cleanly into 460×220 card preview
    let k = 0.295f32;
    let ox = 22.0f32;
    let oy = 104.0f32;
    let ux = ISO_UX * k;
    let uy = ISO_UY * k;
    let vx = ISO_VX * k;
    let vy = ISO_VY * k;

    draw_iso_cobble_road(
        &mut buf, MINI_W, MINI_H, def,
        ox, oy, ux, uy, vx, vy,
        p_a, p_b, p_mortar, p_edge,
        false,
    );

    let mut pads: Vec<(u8, u8, f32)> = Vec::with_capacity(GRID_COLS * GRID_ROWS);
    for r in 0..GRID_ROWS as u8 {
        for c in 0..GRID_COLS as u8 {
            if !def.is_path(c, r) {
                let (_, gy) = (ox + (c as f32 + 0.5) * ux + (r as f32 + 0.5) * vx, oy + (c as f32 + 0.5) * uy + (r as f32 + 0.5) * vy);
                pads.push((c, r, gy));
            }
        }
    }
    pads.sort_by(|a, b| a.2.partial_cmp(&b.2).unwrap_or(std::cmp::Ordering::Equal));
    for (c, r, _) in pads {
        let cx = ox + (c as f32 + 0.5) * ux + (r as f32 + 0.5) * vx;
        let cy = oy + (c as f32 + 0.5) * uy + (r as f32 + 0.5) * vy;
        draw_iso_grass_pad(
            &mut buf, MINI_W, MINI_H,
            cx, cy - 1.5, ux, uy, vx, vy, 3.0,
            (c + r) % 2 == 0,
            g_top, g_side, g_hi, g_shd,
            false,
        );
    }

    // Painter-sorted tiny 3D clay markers for props, portal arch & carrot
    let mut markers: Vec<(f32, f32, f32, [u8; 4])> = Vec::new();
    for p in &def.props {
        let cx = ox + (p.col as f32 + 0.5) * ux + (p.row as f32 + 0.5) * vx;
        let cy = oy + (p.col as f32 + 0.5) * uy + (p.row as f32 + 0.5) * vy;
        let (rad, col) = match p.kind {
            PropKind::Chest => (6.8, [255, 198, 42, 255]),
            PropKind::Lollipop => (6.2, [255, 142, 178, 255]),
            PropKind::IceCream => (6.0, [255, 206, 212, 255]),
            PropKind::Pine => (7.0, [68, 152, 74, 255]),
            PropKind::Mushroom => (6.2, [232, 68, 62, 255]),
            PropKind::Crystal => (6.4, [118, 214, 252, 255]),
        };
        markers.push((cx, cy - 2.0, rad, col));
    }
    let (sc, sr) = def.spawn_cell();
    markers.push((
        ox + (sc as f32 + 0.5) * ux + (sr as f32 + 0.5) * vx,
        oy + (sc as f32 + 0.5) * uy + (sr as f32 + 0.5) * vy - 3.0,
        9.0,
        [156, 98, 52, 255],
    ));
    let (ec, er) = def.carrot_cell();
    markers.push((
        ox + (ec as f32 + 0.5) * ux + (er as f32 + 0.5) * vx,
        oy + (ec as f32 + 0.5) * uy + (er as f32 + 0.5) * vy - 3.0,
        10.2,
        [255, 138, 36, 255],
    ));
    markers.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    for (mx, my, mr, col) in markers {
        fill_soft_shadow(&mut buf, MINI_W, MINI_H, mx, my + mr * 0.45, mr * 1.15, mr * 0.45, 95);
        fill_circle(&mut buf, MINI_W, MINI_H, mx, my, mr, col);
        stroke_circle(&mut buf, MINI_W, MINI_H, mx, my, mr, 1.4, [255, 255, 255, 225]);
        fill_circle(&mut buf, MINI_W, MINI_H, mx - mr * 0.30, my - mr * 0.32, mr * 0.30, [255, 255, 255, 165]);
    }
    buf
}

#[allow(dead_code)]
fn _unused_helpers() {
    let _ = (DESIGN_H, grid_to_screen, screen_to_grid);
}
