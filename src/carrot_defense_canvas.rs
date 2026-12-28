//! 《保卫萝卜 · 萌系塔防》3D 黏土草坪格子、石砖弯道、射程圈、准星与弹道特效画板。
//! 采用 1176×540（0.75× 设计分辨率）透明 RGBA 缓冲 + 线性采样，兼顾高清抗锯齿与手机端 60 FPS。

use crate::carrot_defense_game::{
    BeamKind, CarrotDefenseGame, FocusTarget, ProjKind, SelectionState,
};
use crate::carrot_defense_levels::{
    cell_center, LevelDef, CELL_H, CELL_W, DESIGN_H, DESIGN_W, GRID_COLS, GRID_ROWS,
};

pub const CD_CW: usize = 1176;
pub const CD_CH: usize = 540;
const SCALE: f32 = CD_CW as f32 / DESIGN_W; // 0.75

pub const MINI_W: usize = 360;
pub const MINI_H: usize = 180;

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
        let py = y as f32 + 0.5;
        let qy = (py - cy).abs() - hy;
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let qx = (px - cx).abs() - hx;
            let ox = qx.max(0.0);
            let oy = qy.max(0.0);
            let dist = ox.hypot(oy) + qx.max(qy).min(0.0) - r;
            if dist < 0.7 {
                let cov = (0.7 - dist).clamp(0.0, 1.0);
                let a = (col[3] as f32 * cov) as u8;
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], a);
            }
        }
    }
}

fn stroke_rrect(
    buf: &mut [u8],
    w: usize,
    h: usize,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    rad: f32,
    thickness: f32,
    col: [u8; 4],
) {
    let hw = thickness * 0.5;
    let min_x = ((x0 - hw).floor() as i32 - 1).max(0);
    let max_x = ((x1 + hw).ceil() as i32 + 1).min(w as i32 - 1);
    let min_y = ((y0 - hw).floor() as i32 - 1).max(0);
    let max_y = ((y1 + hw).ceil() as i32 + 1).min(h as i32 - 1);
    let r = rad.min((x1 - x0) * 0.5).min((y1 - y0) * 0.5).max(0.0);
    let cx = (x0 + x1) * 0.5;
    let cy = (y0 + y1) * 0.5;
    let hx = (x1 - x0) * 0.5 - r;
    let hy = (y1 - y0) * 0.5 - r;

    for y in min_y..=max_y {
        let py = y as f32 + 0.5;
        let qy = (py - cy).abs() - hy;
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let qx = (px - cx).abs() - hx;
            let dist = (qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r).abs() - hw;
            if dist < 0.7 {
                let cov = (0.7 - dist).clamp(0.0, 1.0);
                let a = (col[3] as f32 * cov) as u8;
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], a);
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
                let a = (col[3] as f32 * cov) as u8;
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], a);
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
                let a = (col[3] as f32 * cov) as u8;
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], a);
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
                let a = (col[3] as f32 * cov) as u8;
                blend_px(buf, w, h, x, y, col[0], col[1], col[2], a);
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

/// Render the static 3D sculpted clay grass pads + connected cobblestone path ONCE per level!
pub fn render_terrain_layer(buf: &mut [u8], def: &LevelDef) {
    buf.fill(0);
    let (g_top, g_side, g_hi, g_shd) = def.theme.grass_palette();
    let (p_a, p_b, p_mortar, p_edge) = def.theme.path_palette();

    // Pass 1: Connected 3D cobblestone road base & curbs
    for r in 0..GRID_ROWS as u8 {
        for c in 0..GRID_COLS as u8 {
            if !def.is_path(c, r) {
                continue;
            }
            let (cx, cy) = cell_center(c, r);
            let x0 = (cx - CELL_W * 0.5) * SCALE;
            let y0 = (cy - CELL_H * 0.5) * SCALE;
            let x1 = (cx + CELL_W * 0.5) * SCALE;
            let y1 = (cy + CELL_H * 0.5) * SCALE;
            let pad = 2.0;

            let n = r > 0 && def.is_path(c, r - 1);
            let s = (r + 1) < GRID_ROWS as u8 && def.is_path(c, r + 1);
            let w_n = c > 0 && def.is_path(c - 1, r);
            let e = (c + 1) < GRID_COLS as u8 && def.is_path(c + 1, r);

            // Outer curb shadow
            fill_rrect(
                buf, CD_CW, CD_CH,
                x0 - if w_n { 3.0 } else { -pad },
                y0 - if n { 3.0 } else { -pad },
                x1 + if e { 3.0 } else { -pad },
                y1 + if s { 3.0 } else { -pad } + 4.5,
                14.0,
                [p_edge[0], p_edge[1], p_edge[2], 195],
            );
            // Mortar road bed
            fill_rrect(
                buf, CD_CW, CD_CH,
                x0 - if w_n { 3.0 } else { -pad - 2.0 },
                y0 - if n { 3.0 } else { -pad - 2.0 },
                x1 + if e { 3.0 } else { -pad - 2.0 },
                y1 + if s { 3.0 } else { -pad - 2.0 },
                13.0,
                [p_mortar[0], p_mortar[1], p_mortar[2], 242],
            );
        }
    }

    // Pass 2: Individual rounded sunlit cobblestones inside every path cell
    for r in 0..GRID_ROWS as u8 {
        for c in 0..GRID_COLS as u8 {
            if !def.is_path(c, r) {
                continue;
            }
            let (cx, cy) = cell_center(c, r);
            let x0 = (cx - CELL_W * 0.5) * SCALE + 4.0;
            let y0 = (cy - CELL_H * 0.5) * SCALE + 4.0;
            let cw = CELL_W * SCALE - 8.0;
            let ch = CELL_H * SCALE - 8.0;
            let cols = 3;
            let rows = 3;
            let sw = cw / cols as f32;
            let sh = ch / rows as f32;
            for sr in 0..rows {
                let offset = if sr % 2 == 1 { sw * 0.22 } else { -sw * 0.10 };
                for sc in 0..cols {
                    let sx0 = (x0 + sc as f32 * sw + offset).max(x0 - 2.0) + 1.5;
                    let sy0 = y0 + sr as f32 * sh + 1.5;
                    let sx1 = (sx0 + sw - 3.5).min(x0 + cw + 2.0);
                    let sy1 = sy0 + sh - 3.5;
                    if sx1 - sx0 < 6.0 {
                        continue;
                    }
                    let alt = (c as usize + r as usize + sc + sr) % 2 == 0;
                    let base = if alt { p_a } else { p_b };
                    fill_rrect(buf, CD_CW, CD_CH, sx0, sy0, sx1, sy1, 5.0, [base[0], base[1], base[2], 252]);
                    // Subtle warm specular lip
                    fill_rrect(
                        buf, CD_CW, CD_CH,
                        sx0 + 2.0, sy0 + 1.2, sx1 - 2.5, sy0 + (sy1 - sy0) * 0.40,
                        3.0, [255, 252, 240, 68],
                    );
                }
            }
        }
    }

    // Pass 3: Sculpted 3D raised clay grass pads on every buildable tile
    for r in 0..GRID_ROWS as u8 {
        for c in 0..GRID_COLS as u8 {
            if def.is_path(c, r) {
                continue;
            }
            let (cx, cy) = cell_center(c, r);
            let x0 = (cx - CELL_W * 0.5) * SCALE + 4.5;
            let y0 = (cy - CELL_H * 0.5) * SCALE + 3.5;
            let x1 = (cx + CELL_W * 0.5) * SCALE - 4.5;
            let y1 = (cy + CELL_H * 0.5) * SCALE - 4.5;
            let alt = (c + r) % 2 == 0;

            // Soft contact shadow
            fill_rrect(
                buf, CD_CW, CD_CH,
                x0 + 1.0, y0 + 5.5, x1 + 1.0, y1 + 5.5,
                11.0, [g_shd[0], g_shd[1], g_shd[2], 95],
            );
            // 3D vertical clay lip
            fill_rrect(
                buf, CD_CW, CD_CH,
                x0, y0 + 3.5, x1, y1 + 2.8,
                11.0, [g_side[0], g_side[1], g_side[2], 242],
            );
            // Sunlit top face
            let tr = if alt { g_top[0] } else { g_top[0].saturating_sub(8) };
            let tg = if alt { g_top[1] } else { g_top[1].saturating_sub(6) };
            let tb = if alt { g_top[2] } else { g_top[2].saturating_sub(6) };
            fill_rrect(
                buf, CD_CW, CD_CH,
                x0, y0, x1, y1 - 2.0,
                10.5, [tr, tg, tb, 232],
            );
            // Soft inner gloss highlight
            fill_rrect(
                buf, CD_CW, CD_CH,
                x0 + 4.0, y0 + 3.0, x1 - 4.0, y0 + (y1 - y0) * 0.34,
                7.0, [g_hi[0], g_hi[1], g_hi[2], 78],
            );
        }
    }
}

/// Overlay dynamic selection tile, translucent white range ring, projectiles, beams, HP bars & red focus crosshair!
pub fn render_battle_vfx(buf: &mut [u8], terrain: &[u8], g: &CarrotDefenseGame) {
    buf.copy_from_slice(terrain);
    let t_anim = g.anim_time;

    // 1. Selected empty tile highlight + emerald '+' badge (matches design_carrot_02_battle.png!)
    if let SelectionState::EmptyTile(col, row) = g.selection {
        let (cx, cy) = cell_center(col, row);
        let x0 = (cx - CELL_W * 0.5) * SCALE + 4.0;
        let y0 = (cy - CELL_H * 0.5) * SCALE + 3.0;
        let x1 = (cx + CELL_W * 0.5) * SCALE - 4.0;
        let y1 = (cy + CELL_H * 0.5) * SCALE - 4.5;
        let pulse = 0.86 + 0.14 * (t_anim * 5.0).sin();

        fill_rrect(buf, CD_CW, CD_CH, x0, y0, x1, y1, 11.0, [255, 255, 224, (92.0 * pulse) as u8]);
        stroke_rrect(buf, CD_CW, CD_CH, x0, y0, x1, y1, 11.0, 3.0, [255, 255, 255, 245]);

        let scx = cx * SCALE;
        let scy = (cy - 2.0) * SCALE;
        fill_circle(buf, CD_CW, CD_CH, scx, scy, 14.5, [46, 188, 92, 255]);
        stroke_circle(buf, CD_CW, CD_CH, scx, scy, 14.5, 2.0, [255, 255, 255, 255]);
        fill_rrect(buf, CD_CW, CD_CH, scx - 2.2, scy - 7.5, scx + 2.2, scy + 7.5, 1.8, [255, 255, 255, 255]);
        fill_rrect(buf, CD_CW, CD_CH, scx - 7.5, scy - 2.2, scx + 7.5, scy + 2.2, 1.8, [255, 255, 255, 255]);
    }

    // 2. Selected existing turret translucent white attack range ring!
    if let SelectionState::TurretTile(col, row) = g.selection {
        if let Some(tur) = g.turret_at(col, row) {
            let (cx, cy) = cell_center(col, row);
            let scx = cx * SCALE;
            let scy = cy * SCALE;
            let sr = tur.kind.range(tur.level) * SCALE;
            fill_circle(buf, CD_CW, CD_CH, scx, scy, sr, [255, 255, 255, 56]);
            stroke_circle(buf, CD_CW, CD_CH, scx, scy, sr, 2.6, [255, 255, 255, 232]);
            stroke_circle(buf, CD_CW, CD_CH, scx, scy, sr - 5.0, 1.0, [255, 255, 255, 86]);
        }
    }

    // 3. Beams, shockwaves & explosions
    for fx in &g.fx {
        let p = (1.0 - fx.timer / fx.duration.max(0.01)).clamp(0.0, 1.0);
        let fade = (1.0 - p).clamp(0.0, 1.0);
        match fx.kind {
            BeamKind::Magic => {
                let lw = 7.0 * fade + 1.5;
                draw_line(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, fx.x2 * SCALE, fx.y2 * SCALE, lw + 4.0, [186, 112, 255, (140.0 * fade) as u8]);
                draw_line(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, fx.x2 * SCALE, fx.y2 * SCALE, lw, [246, 224, 255, (240.0 * fade) as u8]);
            }
            BeamKind::IceWave => {
                let r = fx.radius * SCALE * (0.25 + 0.78 * p);
                fill_circle(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, r, [120, 214, 255, (58.0 * fade) as u8]);
                stroke_circle(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, r, 3.2, [215, 246, 255, (220.0 * fade) as u8]);
            }
            BeamKind::SunBurst => {
                let r = fx.radius * SCALE * (0.28 + 0.74 * p);
                fill_circle(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, r, [255, 218, 72, (74.0 * fade) as u8]);
                stroke_circle(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, r, 4.0, [255, 242, 148, (235.0 * fade) as u8]);
            }
            BeamKind::Explosion => {
                let r = fx.radius * SCALE * (0.30 + 0.72 * p);
                fill_circle(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, r, [255, 166, 62, (130.0 * fade) as u8]);
                fill_circle(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, r * 0.56, [255, 240, 178, (180.0 * fade) as u8]);
            }
            BeamKind::HitSpark => {
                let r = fx.radius * SCALE * (0.35 + 0.65 * p);
                fill_circle(buf, CD_CW, CD_CH, fx.x1 * SCALE, fx.y1 * SCALE, r, [255, 246, 200, (145.0 * fade) as u8]);
            }
        }
    }

    // 4. Projectiles
    for pr in &g.projectiles {
        let sx = pr.x * SCALE;
        let sy = pr.y * SCALE;
        match pr.kind {
            ProjKind::Bottle => {
                let tx = sx - pr.angle.cos() * 14.0;
                let ty = sy - pr.angle.sin() * 14.0;
                draw_line(buf, CD_CW, CD_CH, tx, ty, sx, sy, 6.0, [112, 224, 255, 150]);
                fill_circle(buf, CD_CW, CD_CH, sx, sy, 6.8, [58, 188, 255, 255]);
                fill_circle(buf, CD_CW, CD_CH, sx - 1.5, sy - 1.5, 3.0, [235, 252, 255, 240]);
            }
            ProjKind::Rocket => {
                let tx = sx - pr.angle.cos() * 20.0;
                let ty = sy - pr.angle.sin() * 20.0;
                draw_line(buf, CD_CW, CD_CH, tx, ty, sx, sy, 7.5, [255, 178, 72, 200]);
                fill_circle(buf, CD_CW, CD_CH, tx, ty, 5.5, [255, 236, 176, 190]);
                fill_circle(buf, CD_CW, CD_CH, sx, sy, 7.2, [236, 62, 54, 255]);
                fill_circle(buf, CD_CW, CD_CH, sx + pr.angle.cos() * 3.0, sy + pr.angle.sin() * 3.0, 3.8, [255, 248, 242, 255]);
            }
            ProjKind::Fan => {
                fill_circle(buf, CD_CW, CD_CH, sx, sy, 8.5, [110, 234, 188, 230]);
                stroke_circle(buf, CD_CW, CD_CH, sx, sy, 8.5, 2.0, [255, 255, 255, 240]);
                let a = t_anim * 16.0;
                draw_line(buf, CD_CW, CD_CH, sx - a.cos() * 8.0, sy - a.sin() * 8.0, sx + a.cos() * 8.0, sy + a.sin() * 8.0, 3.2, [255, 224, 96, 255]);
            }
            ProjKind::Poison => {
                fill_circle(buf, CD_CW, CD_CH, sx, sy, 6.2, [82, 226, 78, 255]);
                stroke_circle(buf, CD_CW, CD_CH, sx, sy, 6.2, 1.5, [235, 255, 225, 230]);
            }
            ProjKind::OctopusBubble => {
                fill_circle(buf, CD_CW, CD_CH, sx, sy, 6.5, [92, 214, 238, 195]);
                stroke_circle(buf, CD_CW, CD_CH, sx, sy, 6.5, 1.6, [255, 255, 255, 235]);
            }
        }
    }

    // 5. Compact HP bars above damaged props & monsters
    for p in &g.props {
        let is_focused = g.focus == Some(FocusTarget::Prop(p.id));
        if p.hp < p.max_hp || is_focused {
            let (px, py) = cell_center(p.col, p.row);
            draw_hp_bar(buf, px * SCALE, (py - 36.0) * SCALE, 48.0, (p.hp / p.max_hp).clamp(0.0, 1.0));
        }
    }
    for m in &g.monsters {
        let is_focused = g.focus == Some(FocusTarget::Monster(m.id));
        if m.hp < m.max_hp || is_focused || m.kind == crate::carrot_defense_levels::MonsterKind::Boss {
            let bw = if m.kind == crate::carrot_defense_levels::MonsterKind::Boss { 66.0 } else { 38.0 };
            let by = if m.kind == crate::carrot_defense_levels::MonsterKind::Boss { 48.0 } else { 34.0 };
            draw_hp_bar(buf, m.x * SCALE, (m.y - by) * SCALE, bw, (m.hp / m.max_hp).clamp(0.0, 1.0));
        }
    }

    // 6. Bouncing RED target crosshair + downward marker over focus_target!
    if let Some(ft) = g.focus {
        let target_pos = match ft {
            FocusTarget::Prop(pid) => g.props.iter().find(|p| p.id == pid).map(|p| cell_center(p.col, p.row)),
            FocusTarget::Monster(mid) => g.monsters.iter().find(|m| m.id == mid).map(|m| (m.x, m.y)),
        };
        if let Some((fx, fy)) = target_pos {
            let bounce = (t_anim * 7.0).sin().abs() * 5.0;
            let sx = fx * SCALE;
            let sy = fy * SCALE;
            draw_crosshair(buf, sx, sy, 18.0);
            let py = (fy - 44.0 - bounce) * SCALE;
            fill_tri(buf, CD_CW, CD_CH, (sx - 8.5, py - 2.0), (sx + 8.5, py - 2.0), (sx, py + 9.0), [255, 255, 255, 255]);
            fill_tri(buf, CD_CW, CD_CH, (sx - 6.0, py - 1.0), (sx + 6.0, py - 1.0), (sx, py + 6.5), [238, 38, 48, 255]);
        }
    }
}

fn draw_hp_bar(buf: &mut [u8], cx: f32, cy: f32, bw: f32, ratio: f32) {
    let x0 = cx - bw * 0.5;
    let x1 = cx + bw * 0.5;
    let y0 = cy - 4.0;
    let y1 = cy + 4.0;
    fill_rrect(buf, CD_CW, CD_CH, x0 - 1.0, y0 - 1.0, x1 + 1.0, y1 + 1.0, 4.0, [42, 24, 14, 232]);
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
    let white = [255, 255, 255, 245];
    let red = [238, 38, 48, 255];
    stroke_circle(buf, CD_CW, CD_CH, cx, cy, r, 5.4, white);
    for (dx, dy) in [(1.0f32, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        draw_line(buf, CD_CW, CD_CH, cx + dx * r * 0.52, cy + dy * r * 0.52, cx + dx * r * 1.44, cy + dy * r * 1.44, 5.4, white);
    }
    stroke_circle(buf, CD_CW, CD_CH, cx, cy, r, 2.8, red);
    for (dx, dy) in [(1.0f32, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        draw_line(buf, CD_CW, CD_CH, cx + dx * r * 0.52, cy + dy * r * 0.52, cx + dx * r * 1.44, cy + dy * r * 1.44, 2.8, red);
    }
    fill_circle(buf, CD_CW, CD_CH, cx, cy, 3.6, white);
    fill_circle(buf, CD_CW, CD_CH, cx, cy, 2.1, red);
}

/// Crisp route minimap overlay for Level-Select cards
pub fn render_level_minimap(def: &LevelDef) -> Vec<u8> {
    let mut buf = vec![0u8; MINI_W * MINI_H * 4];
    let (_, _, _, g_shd) = def.theme.grass_palette();
    let (p_a, _, p_mortar, _) = def.theme.path_palette();

    let pad_x = 18.0;
    let pad_y = 14.0;
    let cw = (MINI_W as f32 - pad_x * 2.0) / GRID_COLS as f32;
    let ch = (MINI_H as f32 - pad_y * 2.0) / GRID_ROWS as f32;

    // Subtle soft tile dots
    for r in 0..GRID_ROWS as u8 {
        for c in 0..GRID_COLS as u8 {
            if !def.is_path(c, r) {
                let x0 = pad_x + c as f32 * cw + 2.0;
                let y0 = pad_y + r as f32 * ch + 2.0;
                fill_rrect(&mut buf, MINI_W, MINI_H, x0, y0, x0 + cw - 4.0, y0 + ch - 4.0, 4.0, [g_shd[0], g_shd[1], g_shd[2], 70]);
            }
        }
    }
    // Path ribbon
    for pair in def.path.windows(2) {
        let (c0, r0) = pair[0];
        let (c1, r1) = pair[1];
        let x0 = pad_x + (c0 as f32 + 0.5) * cw;
        let y0 = pad_y + (r0 as f32 + 0.5) * ch;
        let x1 = pad_x + (c1 as f32 + 0.5) * cw;
        let y1 = pad_y + (r1 as f32 + 0.5) * ch;
        draw_line(&mut buf, MINI_W, MINI_H, x0, y0, x1, y1, ch * 0.78, [p_mortar[0], p_mortar[1], p_mortar[2], 230]);
        draw_line(&mut buf, MINI_W, MINI_H, x0, y0, x1, y1, ch * 0.56, [p_a[0], p_a[1], p_a[2], 245]);
    }
    // Obstacles tiny gold dots
    for p in &def.props {
        let cx = pad_x + (p.col as f32 + 0.5) * cw;
        let cy = pad_y + (p.row as f32 + 0.5) * ch;
        let col = if p.kind == crate::carrot_defense_levels::PropKind::Chest {
            [255, 206, 48, 255]
        } else {
            [255, 132, 162, 230]
        };
        fill_circle(&mut buf, MINI_W, MINI_H, cx, cy, 4.5, col);
        stroke_circle(&mut buf, MINI_W, MINI_H, cx, cy, 4.5, 1.2, [255, 255, 255, 210]);
    }
    // Spawn marker (blue) & Carrot marker (orange)
    let (sc, sr) = def.spawn_cell();
    let (ec, er) = def.carrot_cell();
    fill_circle(&mut buf, MINI_W, MINI_H, pad_x + (sc as f32 + 0.5) * cw, pad_y + (sr as f32 + 0.5) * ch, 8.0, [78, 178, 255, 255]);
    stroke_circle(&mut buf, MINI_W, MINI_H, pad_x + (sc as f32 + 0.5) * cw, pad_y + (sr as f32 + 0.5) * ch, 8.0, 2.0, [255, 255, 255, 255]);
    fill_circle(&mut buf, MINI_W, MINI_H, pad_x + (ec as f32 + 0.5) * cw, pad_y + (er as f32 + 0.5) * ch, 9.0, [255, 138, 38, 255]);
    stroke_circle(&mut buf, MINI_W, MINI_H, pad_x + (ec as f32 + 0.5) * cw, pad_y + (er as f32 + 0.5) * ch, 9.0, 2.0, [255, 255, 255, 255]);

    buf
}

#[allow(dead_code)]
fn _unused_consts() {
    let _ = DESIGN_H;
}
