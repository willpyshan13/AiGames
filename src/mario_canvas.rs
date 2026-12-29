//! 《超级玛丽》16-bit 手绘粗描边复古横版画布渲染器（战斗 784×360 / 标题 360×360）。

use crate::mario_game::{
    MarioEnemy, MarioEnemyState, MarioForm, MarioGame, MarioItem, MarioItemKind,
};
use crate::mario_levels::{MarioEnemyKind, MarioTheme, MarioTile, MARIO_ROWS, MARIO_TILE};

pub const MARIO_CW: u32 = 784;
pub const MARIO_CH: u32 = 360;
pub const MARIO_TITLE_CW: u32 = 360;
pub const MARIO_TITLE_CH: u32 = 360;
const S: f32 = 0.5;
const INK: [u8; 3] = [20, 16, 18];

struct Canvas<'a> {
    buf: &'a mut [u8],
    w: i32,
    h: i32,
}

impl<'a> Canvas<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        Self::with_size(buf, MARIO_CW as i32, MARIO_CH as i32)
    }
    fn with_size(buf: &'a mut [u8], w: i32, h: i32) -> Self {
        Self { buf, w, h }
    }
    #[inline]
    fn px(&mut self, x: i32, y: i32, rgb: [u8; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.004 {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        if a >= 0.996 {
            self.buf[i] = rgb[0];
            self.buf[i + 1] = rgb[1];
            self.buf[i + 2] = rgb[2];
            self.buf[i + 3] = 255;
        } else {
            let da = self.buf[i + 3] as f32 / 255.0;
            let out_a = a + da * (1.0 - a);
            if out_a <= 0.001 {
                return;
            }
            let w_src = a / out_a;
            let w_dst = da * (1.0 - a) / out_a;
            self.buf[i] = (rgb[0] as f32 * w_src + self.buf[i] as f32 * w_dst).clamp(0.0, 255.0) as u8;
            self.buf[i + 1] = (rgb[1] as f32 * w_src + self.buf[i + 1] as f32 * w_dst).clamp(0.0, 255.0) as u8;
            self.buf[i + 2] = (rgb[2] as f32 * w_src + self.buf[i + 2] as f32 * w_dst).clamp(0.0, 255.0) as u8;
            self.buf[i + 3] = (out_a * 255.0).clamp(0.0, 255.0) as u8;
        }
    }
    fn sky(&mut self, top: [u8; 3], bot: [u8; 3]) {
        let denom = self.h.max(1) as f32;
        for y in 0..self.h {
            let t = y as f32 / denom;
            let r = (top[0] as f32 * (1.0 - t) + bot[0] as f32 * t) as u8;
            let g = (top[1] as f32 * (1.0 - t) + bot[1] as f32 * t) as u8;
            let b = (top[2] as f32 * (1.0 - t) + bot[2] as f32 * t) as u8;
            let row = (y * self.w * 4) as usize;
            for x in 0..self.w {
                let i = row + (x * 4) as usize;
                self.buf[i] = r;
                self.buf[i + 1] = g;
                self.buf[i + 2] = b;
                self.buf[i + 3] = 255;
            }
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: [u8; 3], a: f32) {
        let x0 = x.floor().max(0.0) as i32;
        let y0 = y.floor().max(0.0) as i32;
        let x1 = (x + w).ceil().min(self.w as f32) as i32;
        let y1 = (y + h).ceil().min(self.h as f32) as i32;
        for py in y0..y1 {
            for px in x0..x1 {
                self.px(px, py, rgb, a);
            }
        }
    }
    fn rect_ink(&mut self, x: f32, y: f32, w: f32, h: f32, fill: [u8; 3], b: f32) {
        self.rect(x - b, y - b, w + b * 2.0, h + b * 2.0, INK, 1.0);
        self.rect(x, y, w, h, fill, 1.0);
    }
    fn rect_bevel(&mut self, x: f32, y: f32, w: f32, h: f32, base: [u8; 3], hi: [u8; 3], sh: [u8; 3]) {
        self.rect(x, y, w, h, base, 1.0);
        self.rect(x, y, w, 1.6, hi, 0.9);
        self.rect(x, y, 1.6, h, hi, 0.65);
        self.rect(x, y + h - 1.8, w, 1.8, sh, 0.85);
        self.rect(x + w - 1.6, y, 1.6, h, sh, 0.72);
    }
    fn circle(&mut self, cx: f32, cy: f32, r: f32, rgb: [u8; 3], a: f32) {
        let x0 = (cx - r - 1.0).floor().max(0.0) as i32;
        let y0 = (cy - r - 1.0).floor().max(0.0) as i32;
        let x1 = (cx + r + 1.0).ceil().min(self.w as f32) as i32;
        let y1 = (cy + r + 1.0).ceil().min(self.h as f32) as i32;
        let r2 = r * r;
        for py in y0..y1 {
            for px in x0..x1 {
                let dx = px as f32 - cx;
                let dy = py as f32 - cy;
                if dx * dx + dy * dy <= r2 {
                    self.px(px, py, rgb, a);
                }
            }
        }
    }
    fn circle_ink(&mut self, cx: f32, cy: f32, r: f32, fill: [u8; 3], b: f32) {
        self.circle(cx, cy, r + b, INK, 1.0);
        self.circle(cx, cy, r, fill, 1.0);
    }
    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rgb: [u8; 3], a: f32) {
        let x0 = (cx - rx - 1.0).floor().max(0.0) as i32;
        let y0 = (cy - ry - 1.0).floor().max(0.0) as i32;
        let x1 = (cx + rx + 1.0).ceil().min(self.w as f32) as i32;
        let y1 = (cy + ry + 1.0).ceil().min(self.h as f32) as i32;
        let irx = 1.0 / rx.max(0.1);
        let iry = 1.0 / ry.max(0.1);
        for py in y0..y1 {
            for px in x0..x1 {
                let dx = (px as f32 - cx) * irx;
                let dy = (py as f32 - cy) * iry;
                if dx * dx + dy * dy <= 1.0 {
                    self.px(px, py, rgb, a);
                }
            }
        }
    }
    fn ellipse_ink(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, fill: [u8; 3], b: f32) {
        self.ellipse(cx, cy, rx + b, ry + b, INK, 1.0);
        self.ellipse(cx, cy, rx, ry, fill, 1.0);
    }
    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, rgb: [u8; 3], a: f32) {
        let dist = (x1 - x0).hypot(y1 - y0).max(1.0);
        let steps = (dist * 1.15).ceil() as i32;
        let r = thick * 0.5;
        for i in 0..=steps {
            let t = i as f32 / steps.max(1) as f32;
            self.circle(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, r, rgb, a);
        }
    }
    fn tri(&mut self, ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32, rgb: [u8; 3], a: f32) {
        let x0 = ax.min(bx).min(cx).floor().max(0.0) as i32;
        let y0 = ay.min(by).min(cy).floor().max(0.0) as i32;
        let x1 = ax.max(bx).max(cx).ceil().min(self.w as f32) as i32;
        let y1 = ay.max(by).max(cy).ceil().min(self.h as f32) as i32;
        let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
        if area.abs() < 0.001 {
            return;
        }
        let sgn = if area > 0.0 { 1.0 } else { -1.0 };
        for py in y0..y1 {
            for px in x0..x1 {
                let pxf = px as f32 + 0.5;
                let pyf = py as f32 + 0.5;
                let e0 = ((bx - ax) * (pyf - ay) - (by - ay) * (pxf - ax)) * sgn;
                let e1 = ((cx - bx) * (pyf - by) - (cy - by) * (pxf - bx)) * sgn;
                let e2 = ((ax - cx) * (pyf - cy) - (ay - cy) * (pxf - cx)) * sgn;
                if e0 >= 0.0 && e1 >= 0.0 && e2 >= 0.0 {
                    self.px(px, py, rgb, a);
                }
            }
        }
    }
    fn tri_ink(&mut self, ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32, fill: [u8; 3]) {
        self.tri(ax, ay, bx, by, cx, cy, fill, 1.0);
        self.line(ax, ay, bx, by, 1.8, INK, 1.0);
        self.line(bx, by, cx, cy, 1.8, INK, 1.0);
        self.line(cx, cy, ax, ay, 1.8, INK, 1.0);
    }
    fn cloud(&mut self, cx: f32, cy: f32, scale: f32, tint: [u8; 3]) {
        // Cool shaded underside rim
        self.ellipse(cx, cy + 3.0 * scale, 29.0 * scale, 11.5 * scale, tint, 0.85);
        self.circle(cx - 12.0 * scale, cy - 3.5 * scale, 11.0 * scale, tint, 0.85);
        self.circle(cx + 10.0 * scale, cy - 5.5 * scale, 13.0 * scale, tint, 0.85);
        // Bright white sunlit puffs
        self.ellipse(cx, cy, 27.5 * scale, 10.5 * scale, [252, 254, 255], 0.98);
        self.circle(cx - 12.0 * scale, cy - 6.0 * scale, 10.2 * scale, [252, 254, 255], 0.98);
        self.circle(cx + 10.0 * scale, cy - 8.0 * scale, 12.2 * scale, [252, 254, 255], 0.98);
    }
    fn hill(&mut self, cx: f32, base_y: f32, rx: f32, ry: f32, body: [u8; 3], hi: [u8; 3], spot: [u8; 3]) {
        self.ellipse(cx, base_y, rx + 1.6, ry + 1.6, [18, 64, 28], 0.72);
        self.ellipse(cx, base_y, rx, ry, body, 1.0);
        self.ellipse(cx - rx * 0.16, base_y - ry * 0.18, rx * 0.62, ry * 0.62, hi, 0.35);
        // Classic retro oval hillside spots
        self.ellipse(cx - rx * 0.28, base_y - ry * 0.34, 4.5, 9.0, spot, 0.55);
        self.ellipse(cx + rx * 0.24, base_y - ry * 0.44, 4.0, 8.0, spot, 0.55);
        self.ellipse(cx + rx * 0.04, base_y - ry * 0.16, 5.0, 10.0, spot, 0.45);
    }
    fn bush(&mut self, cx: f32, base_y: f32, scale: f32) {
        self.ellipse(cx, base_y, 28.0 * scale, 14.0 * scale, [20, 74, 28], 0.75);
        self.circle(cx - 14.0 * scale, base_y - 3.0 * scale, 11.0 * scale, [48, 178, 58], 1.0);
        self.circle(cx + 14.0 * scale, base_y - 3.0 * scale, 11.0 * scale, [48, 178, 58], 1.0);
        self.circle(cx, base_y - 9.0 * scale, 14.0 * scale, [62, 198, 70], 1.0);
        self.circle(cx - 4.0 * scale, base_y - 13.0 * scale, 5.5 * scale, [128, 232, 102], 0.65);
    }
}

pub fn render_mario_canvas(g: &MarioGame, buf: &mut [u8]) {
    render_mario_canvas_layered(g, buf, false);
}

pub fn render_mario_canvas_layered(g: &MarioGame, buf: &mut [u8], gpu_layers: bool) {
    let mut c = Canvas::new(buf);
    let pal = g.def.palette;
    let cam_x = g.cam_x;
    if gpu_layers {
        c.buf.fill(0);
    } else {
        match g.def.theme {
            MarioTheme::Castle => render_castle_bg(&mut c, cam_x, g.time),
            MarioTheme::Underground => render_underground_bg(&mut c, cam_x, g.time),
            MarioTheme::Athletic => render_athletic_bg(&mut c, cam_x),
            MarioTheme::Overworld => {
                c.sky(pal.sky_top, pal.sky_bot);
                for i in 0..7 {
                    let cx = ((i as f32 * 185.0 - cam_x * 0.12) % 1295.0 + 1295.0) % 1295.0 - 90.0;
                    let cy = 54.0 + (i % 3) as f32 * 28.0;
                    c.cloud(cx, cy, 0.92 + (i % 2) as f32 * 0.18, [188, 222, 248]);
                }
                for i in 0..6 {
                    let hx = ((i as f32 * 240.0 - cam_x * 0.14) % 1440.0 + 1440.0) % 1440.0 - 110.0;
                    c.hill(
                        hx + 80.0,
                        316.0,
                        108.0,
                        72.0 + (i % 2) as f32 * 26.0,
                        [42, 148, 86],
                        [78, 188, 108],
                        [26, 102, 58],
                    );
                }
                for i in 0..6 {
                    let hx = ((i as f32 * 220.0 - cam_x * 0.24) % 1320.0 + 1320.0) % 1320.0 - 90.0;
                    c.hill(
                        hx + 52.0,
                        316.0,
                        78.0,
                        48.0 + (i % 2) as f32 * 20.0,
                        pal.hill,
                        [88, 206, 94],
                        [28, 118, 42],
                    );
                    c.bush(hx + 148.0, 314.0, 0.88 + (i % 2) as f32 * 0.22);
                }
            }
        }
    }

    // Tile grid (non-pipe tiles first, then PiranhaPlants behind pipe lips, then pipes!)
    let ts = MARIO_TILE * S; // 24.0
    let c0 = (cam_x / MARIO_TILE).floor().max(0.0) as usize;
    let c1 = ((cam_x + MARIO_CW as f32 / S) / MARIO_TILE).ceil().min(g.def.cols as f32) as usize;

    for row in 0..MARIO_ROWS {
        for col in c0..c1 {
            let tile = g.tile_at(col as i32, row as i32);
            if tile == MarioTile::Empty
                || matches!(
                    tile,
                    MarioTile::PipeTL | MarioTile::PipeTR | MarioTile::PipeBL | MarioTile::PipeBR
                )
            {
                continue;
            }
            let has_ground_above = tile == MarioTile::Ground && g.tile_at(col as i32, row as i32 - 1) == MarioTile::Ground;
            let bump_y = g.bumps.iter()
                .find(|b| b.col == col && b.row == row)
                .map(|b| -(b.age / 0.16 * std::f32::consts::PI).sin() * 9.0)
                .unwrap_or(0.0);
            let x = (col as f32 * MARIO_TILE - cam_x) * S;
            let y = row as f32 * ts + bump_y;
            draw_tile(&mut c, tile, x, y, ts, pal, g.time, g.def.theme, !has_ground_above);
        }
    }

    // PiranhaPlants drawn behind pipe lips when not using GPU sprite layers
    if !gpu_layers {
        for e in &g.enemies {
            if e.alive && e.kind == MarioEnemyKind::PiranhaPlant {
                draw_enemy(&mut c, e, cam_x, g.time);
            }
        }
    }

    for row in 0..MARIO_ROWS {
        for col in c0..c1 {
            let tile = g.tile_at(col as i32, row as i32);
            if !matches!(
                tile,
                MarioTile::PipeTL | MarioTile::PipeTR | MarioTile::PipeBL | MarioTile::PipeBR
            ) {
                continue;
            }
            let x = (col as f32 * MARIO_TILE - cam_x) * S;
            let y = row as f32 * ts;
            draw_tile(&mut c, tile, x, y, ts, pal, g.time, g.def.theme, false);
        }
    }

    // Subtle golden down-chevron above unused secret warp pipe
    if !g.warp_used {
        if let Some((ec, er, _, _)) = g.def.warp_pipe {
            let px = ((ec + 1) as f32 * MARIO_TILE - cam_x) * S;
            let py = er as f32 * ts - 12.0 + (g.time * 5.0).sin() * 3.0;
            if px > -24.0 && px < MARIO_CW as f32 + 24.0 {
                c.circle(px, py - 2.0, 9.0, [255, 224, 68], 0.24);
                c.tri_ink(px - 6.0, py - 6.0, px + 6.0, py - 6.0, px, py + 3.0, [255, 228, 72]);
            }
        }
    }

    // Mid-stage Checkpoint Flagpole
    {
        let cp_x = (g.def.checkpoint_col as f32 + 0.5) * MARIO_TILE;
        let sx = (cp_x - cam_x) * S;
        if sx > -30.0 && sx < MARIO_CW as f32 + 30.0 {
            let base_y = if g.stage_idx == 3 { 12.0 * ts } else { 13.0 * ts };
            c.rect_ink(sx - 2.0, base_y - 70.0, 4.0, 70.0, [228, 232, 238], 0.8);
            let flag_col = if g.checkpoint_hit { [236, 46, 36] } else { [164, 174, 186] };
            let flag_y = if g.checkpoint_hit { base_y - 68.0 } else { base_y - 44.0 };
            c.tri_ink(sx + 2.0, flag_y, sx + 26.0, flag_y + 7.0, sx + 2.0, flag_y + 15.0, flag_col);
            c.circle_ink(sx, base_y - 72.0, 4.8, [255, 224, 62], 1.0);
        }
    }

    // Flagpole waving pennant & classic end-of-stage brick fortress
    if let Some(fc) = g.def.flag_col {
        let px = (fc as f32 * MARIO_TILE - cam_x + 24.0) * S;
        let fy = g.flag_y * S;
        c.tri_ink(px - 2.0, fy, px - 24.0, fy + 8.0, px - 2.0, fy + 16.0, [48, 208, 72]);
        c.circle(px - 9.0, fy + 8.0, 3.0, [255, 234, 88], 1.0);
        // End-of-stage brick fortress right after flagpole
        let cx = ((fc + 4) as f32 * MARIO_TILE - cam_x) * S;
        if cx > -120.0 && cx < MARIO_CW as f32 + 120.0 {
            let base_y = 13.0 * ts;
            let cleared = g.hero.flag_slide_t > 0.0 || g.outcome != crate::mario_game::MarioOutcome::Playing;
            // Celebratory flag rising on clear
            if cleared {
                c.rect_ink(cx + 38.0, base_y - 118.0, 3.0, 28.0, [232, 238, 242], 0.6);
                c.tri_ink(cx + 41.0, base_y - 116.0, cx + 62.0, base_y - 109.0, cx + 41.0, base_y - 101.0, [236, 48, 38]);
                c.circle(cx + 48.0, base_y - 109.0, 2.2, [255, 224, 62], 1.0);
            }
            // Lower fortress body & upper keep
            c.rect_ink(cx, base_y - 54.0, 80.0, 54.0, [168, 86, 56], 1.2);
            c.rect_bevel(cx + 1.0, base_y - 53.0, 78.0, 52.0, [168, 86, 56], [216, 128, 88], [108, 52, 34]);
            c.rect_ink(cx + 16.0, base_y - 90.0, 48.0, 36.0, [168, 86, 56], 1.2);
            c.rect_bevel(cx + 17.0, base_y - 89.0, 46.0, 34.0, [168, 86, 56], [216, 128, 88], [108, 52, 34]);
            // Crenellated battlements
            for k in 0..5 {
                c.rect_ink(cx + k as f32 * 16.5, base_y - 62.0, 11.0, 9.0, [182, 92, 60], 0.8);
            }
            for k in 0..3 {
                c.rect_ink(cx + 16.0 + k as f32 * 18.0, base_y - 98.0, 11.0, 9.0, [182, 92, 60], 0.8);
            }
            // Arched dark doorway & upper window
            c.rect(cx + 28.0, base_y - 26.0, 24.0, 26.0, [22, 18, 22], 1.0);
            c.ellipse(cx + 40.0, base_y - 26.0, 12.0, 12.0, [22, 18, 22], 1.0);
            c.rect(cx + 35.0, base_y - 78.0, 10.0, 14.0, [22, 18, 22], 1.0);
        }
    }

    // Moving platforms
    for mp in &g.moving_plats {
        let x = (mp.x - cam_x) * S;
        let y = mp.y * S;
        let w = mp.w * S;
        c.rect_ink(x, y, w, 10.0, [218, 152, 42], 1.2);
        c.rect_bevel(x, y, w, 10.0, [238, 178, 48], [255, 240, 148], [138, 82, 22]);
        c.circle(x + 4.0, y + 5.0, 1.5, INK, 0.85);
        c.circle(x + w - 4.0, y + 5.0, 1.5, INK, 0.85);
    }

    // Rotating Castle Firebars (with stone pivot block & iron chain links)
    for fb in &g.def.firebars {
        let cx = ((fb.col as f32 + 0.5) * MARIO_TILE - cam_x) * S;
        let cy = (fb.row as f32 + 0.5) * ts;
        let ang = g.time * fb.speed;
        let outer_r = fb.count as f32 * 24.0 * S;
        c.line(cx, cy, cx + ang.cos() * outer_r, cy + ang.sin() * outer_r, 2.2, [104, 112, 128], 0.85);
        c.rect_ink(cx - 10.0, cy - 10.0, 20.0, 20.0, [96, 104, 118], 1.2);
        c.rect_bevel(cx - 9.0, cy - 9.0, 18.0, 18.0, [112, 120, 134], [162, 172, 186], [56, 62, 74]);
        c.circle_ink(cx, cy, 3.6, [255, 198, 72], 0.8);
        for k in 1..=fb.count {
            let r = k as f32 * 24.0 * S;
            let bx = cx + ang.cos() * r;
            let by = cy + ang.sin() * r;
            c.circle(bx, by, 7.6, [255, 86, 22], 0.42);
            c.circle(bx, by, 5.8, [255, 128, 32], 0.96);
            c.circle(bx, by, 3.1, [255, 246, 148], 1.0);
        }
    }

    // Items (rendered by GPU sprite pool when gpu_layers == true)
    if !gpu_layers {
        for it in &g.items {
            if it.alive {
                draw_item(&mut c, it, cam_x, g.time);
            }
        }
    }

    // Non-pipe enemies (Podoboo lava orb always stays on dynamic glow canvas)
    for e in &g.enemies {
        if e.alive && (!gpu_layers && e.kind != MarioEnemyKind::PiranhaPlant || e.kind == MarioEnemyKind::Podoboo) {
            draw_enemy(&mut c, e, cam_x, g.time);
        }
    }

    // Bowser HP bar & rage aura when using GPU Bowser sprite
    if gpu_layers {
        for e in &g.enemies {
            if e.alive && e.kind == MarioEnemyKind::Bowser {
                let sx = (e.x - cam_x) * S;
                let sy = e.y * S;
                if e.hp > 0 && e.hp <= 6 {
                    let pulse = 0.22 + 0.14 * (g.time * 12.0).sin().abs();
                    c.ellipse(sx, sy - 30.0, 42.0, 38.0, [255, 72, 28], pulse);
                }
                if e.hp > 0 {
                    let ratio = (e.hp as f32 / 12.0).clamp(0.0, 1.0);
                    c.rect_ink(sx - 28.0, sy - 98.0, 56.0, 7.2, [24, 20, 22], 1.0);
                    c.rect(sx - 27.0, sy - 97.0, 54.0, 5.2, [68, 24, 22], 1.0);
                    c.rect(sx - 27.0, sy - 97.0, 54.0 * ratio, 5.2, [255, 92, 34], 1.0);
                    c.rect(sx - 27.0, sy - 97.0, 54.0 * ratio, 1.8, [255, 212, 92], 0.8);
                }
            }
        }
        // Star power rainbow aura behind GPU hero sprite
        if g.hero.star_t > 0.0 {
            let hx = (g.hero.x - cam_x) * S;
            let hy = g.hero.y * S - g.hero.form.height(g.hero.crouching) * S * 0.5;
            let pulse = 1.0 + (g.time * 18.0).sin() * 0.15;
            let col = match ((g.time * 16.0) as usize) % 3 {
                0 => [255, 232, 68],
                1 => [96, 232, 255],
                _ => [255, 118, 178],
            };
            c.circle(hx, hy, 26.0 * pulse, col, 0.34);
        }
    } else {
        draw_hero(&mut c, g, cam_x);
    }

    // Fireballs & Bowser roaring flame jet
    for f in &g.fireballs {
        if !f.alive {
            continue;
        }
        let fx = (f.x - cam_x) * S;
        let fy = f.y * S;
        if f.friendly {
            let trail = if f.vx >= 0.0 { -1.0 } else { 1.0 };
            c.circle(fx + trail * 10.0, fy - 1.0, 3.0, [255, 132, 28], 0.65);
            c.circle(fx + trail * 6.0, fy + 1.0, 4.4, [255, 112, 28], 0.8);
            c.circle(fx, fy, 8.6, [255, 86, 22], 0.35);
            c.circle_ink(fx, fy, 6.2, [255, 134, 28], 0.9);
            c.circle(fx, fy, 3.6, [255, 244, 128], 1.0);
        } else {
            // Roaring flame plume heading left
            let flicker = (g.time * 28.0 + f.age * 14.0).sin() * 2.0;
            c.ellipse(fx + 14.0, fy + flicker * 0.4, 10.0, 5.2, [238, 62, 18], 0.72);
            c.ellipse(fx + 5.0, fy - flicker * 0.3, 14.0, 7.2, [255, 96, 24], 0.92);
            c.ellipse(fx - 3.0, fy, 11.0, 6.2, [255, 178, 42], 0.96);
            c.ellipse(fx - 5.0, fy, 6.5, 3.4, [255, 248, 162], 1.0);
        }
    }

    // Coin popups & Debris / Sparks / Dust
    for cp in &g.coin_pops {
        let cx = (cp.x - cam_x) * S;
        let cy = cp.y * S;
        let w = (3.0 + (cp.age * 28.0).sin().abs() * 4.5).max(2.0);
        c.ellipse_ink(cx, cy, w, 9.0, [255, 214, 42], 0.9);
        c.ellipse(cx - w * 0.25, cy - 1.5, (w * 0.45).max(1.0), 5.0, [255, 246, 152], 0.9);
    }
    for d in &g.debris {
        let dx = (d.x - cam_x) * S;
        let dy = d.y * S;
        let is_soft = d.color[0] > 210 && d.color[1] > 160;
        if is_soft {
            c.circle(dx, dy, 3.6, d.color, (1.0 - d.age).clamp(0.25, 0.95));
        } else {
            c.rect_ink(dx - 3.8, dy - 3.8, 7.6, 7.6, d.color, 1.0);
        }
    }
}

fn render_castle_bg(c: &mut Canvas<'_>, cam_x: f32, time: f32) {
    // Deep cool slate stone fortress backdrop (aligned to approved 1-4 mockup)
    c.sky([22, 28, 42], [44, 46, 62]);
    // Beveled masonry rows
    let bw = 46.0;
    let bh = 22.0;
    for r in 0..16 {
        let y = r as f32 * bh;
        let off = if r % 2 == 0 { 0.0 } else { bw * 0.5 };
        for k in -1..19 {
            let x = k as f32 * bw + off - (cam_x * 0.14) % bw;
            let shade = if (r + k) % 3 == 0 { [48, 56, 74] } else { [40, 48, 66] };
            c.rect(x + 1.0, y + 1.0, bw - 2.0, bh - 2.0, shade, 0.85);
            c.rect(x + 1.0, y + 1.0, bw - 2.0, 1.4, [72, 82, 102], 0.45);
        }
    }
    // Repeating tall gothic recessed stone arches with columns
    let arch_sp = 132.0;
    let scroll = (cam_x * 0.18) % arch_sp;
    for k in -1..8 {
        let ax = k as f32 * arch_sp - scroll + 36.0;
        // Recessed dark arch interior
        c.rect(ax, 118.0, 68.0, 198.0, [18, 20, 30], 0.88);
        c.ellipse(ax + 34.0, 118.0, 34.0, 34.0, [18, 20, 30], 0.88);
        // Stone arch trim & pillar capitals
        c.ellipse(ax + 34.0, 118.0, 40.0, 40.0, [68, 76, 94], 0.25);
        c.rect_bevel(ax - 14.0, 106.0, 16.0, 212.0, [56, 64, 82], [86, 96, 116], [28, 32, 44]);
        c.rect_bevel(ax - 18.0, 100.0, 24.0, 10.0, [68, 76, 96], [108, 118, 138], [32, 36, 48]);
        c.rect_bevel(ax + 66.0, 106.0, 16.0, 212.0, [56, 64, 82], [86, 96, 116], [28, 32, 44]);
        c.rect_bevel(ax + 62.0, 100.0, 24.0, 10.0, [68, 76, 96], [108, 118, 138], [32, 36, 48]);
        // Carved stone gargoyle silhouettes perched above capitals
        for gx in [ax - 6.0, ax + 74.0] {
            c.ellipse(gx, 93.0, 6.0, 7.0, [52, 58, 74], 0.92);
            c.tri(gx - 9.0, 88.0, gx - 2.0, 84.0, gx - 1.0, 95.0, [44, 50, 64], 0.88);
            c.tri(gx + 9.0, 88.0, gx + 2.0, 84.0, gx + 1.0, 95.0, [44, 50, 64], 0.88);
            c.circle(gx, 86.0, 3.4, [60, 68, 86], 0.95);
        }
        // Flickering iron wall sconce torch on left pillar!
        let tx = ax - 6.0;
        let ty = 152.0;
        let flk = 0.85 + 0.15 * (time * 11.0 + k as f32 * 2.1).sin();
        c.circle(tx, ty - 6.0, 22.0 * flk, [255, 138, 36], 0.16);
        c.circle(tx, ty - 6.0, 11.0 * flk, [255, 198, 62], 0.24);
        c.rect_ink(tx - 2.0, ty - 1.0, 4.0, 12.0, [46, 48, 56], 0.6);
        c.rect_ink(tx - 4.5, ty - 2.5, 9.0, 3.2, [68, 72, 82], 0.6);
        c.tri(tx - 3.6, ty - 2.5, tx + 3.6, ty - 2.5, tx + (time * 9.0 + k as f32).sin() * 1.6, ty - 12.0 * flk, [255, 118, 24], 0.96);
        c.tri(tx - 2.0, ty - 3.0, tx + 2.0, ty - 3.0, tx, ty - 8.5 * flk, [255, 242, 128], 1.0);
    }
    // Draped diagonal heavy iron chains from upper walls
    for (x0, y0, x1, y1) in [(24.0, 22.0, 178.0, 112.0), (c.w as f32 - 24.0, 22.0, c.w as f32 - 196.0, 118.0)] {
        let steps = 14;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let sag = (t * std::f32::consts::PI).sin() * 14.0;
            let lx = x0 + (x1 - x0) * t;
            let ly = y0 + (y1 - y0) * t + sag;
            c.ellipse(lx, ly, 4.2, 2.4, [72, 82, 98], 0.85);
            c.ellipse(lx, ly, 1.8, 0.9, [22, 26, 36], 0.85);
        }
    }
    // Subtle hanging iron chains near ceiling
    for k in 0..6 {
        let cx = ((k as f32 * 164.0 + 96.0 - cam_x * 0.22) % 984.0 + 984.0) % 984.0 - 40.0;
        let len = 58.0 + (k % 3) as f32 * 24.0;
        let mut y = 26.0;
        while y < len {
            c.ellipse(cx, y, 2.6, 4.4, [72, 82, 98], 0.85);
            c.ellipse(cx, y, 1.0, 2.2, [24, 28, 40], 0.9);
            y += 7.0;
        }
    }
    // Flickering warm molten lava under-glow rising along lower castle wall
    let pulse = 0.88 + 0.12 * (time * 5.0).sin();
    for band in 0..10 {
        let y = 198.0 + band as f32 * 14.0;
        let a = (band as f32 / 10.0).powi(2) * 0.44 * pulse;
        c.rect(0.0, y, c.w as f32, 14.0, [255, 112, 28], a);
    }
}

fn render_underground_bg(c: &mut Canvas<'_>, cam_x: f32, time: f32) {
    c.sky([14, 24, 42], [22, 38, 62]);
    for r in 0..15 {
        let y = r as f32 * 24.0;
        let off = if r % 2 == 0 { 0.0 } else { 24.0 };
        for k in -1..18 {
            let x = k as f32 * 48.0 + off - (cam_x * 0.14) % 48.0;
            c.rect(x + 1.0, y + 1.0, 44.0, 20.0, [28, 48, 76], 0.42);
            c.rect(x + 1.0, y + 1.0, 44.0, 1.5, [62, 98, 138], 0.25);
        }
    }
    // Cool teal crystal glints in cavern rock
    for k in 0..8 {
        let gx = ((k as f32 * 136.0 + 40.0 - cam_x * 0.2) % 1088.0 + 1088.0) % 1088.0 - 40.0;
        let gy = 80.0 + (k % 4) as f32 * 44.0;
        let tw = 0.28 + 0.22 * (time * 3.5 + k as f32).sin().abs();
        c.circle(gx, gy, 5.5, [76, 224, 238], tw * 0.5);
        c.circle(gx, gy, 2.0, [196, 248, 255], tw);
    }
}

fn render_athletic_bg(c: &mut Canvas<'_>, cam_x: f32) {
    c.sky([54, 134, 232], [176, 224, 255]);
    // Distant cool mountain silhouettes
    for i in 0..5 {
        let mx = ((i as f32 * 260.0 - cam_x * 0.10) % 1300.0 + 1300.0) % 1300.0 - 120.0;
        c.tri(mx, 360.0, mx + 120.0, 210.0 - (i % 2) as f32 * 30.0, mx + 240.0, 360.0, [112, 168, 228], 0.45);
    }
    // Upper fluffy clouds
    for i in 0..6 {
        let cx = ((i as f32 * 190.0 - cam_x * 0.12) % 1140.0 + 1140.0) % 1140.0 - 80.0;
        c.cloud(cx, 56.0 + (i % 3) as f32 * 24.0, 1.0, [192, 222, 248]);
    }
    // Lower cloud deck
    for i in 0..8 {
        let cx = ((i as f32 * 130.0 - cam_x * 0.22) % 1040.0 + 1040.0) % 1040.0 - 60.0;
        c.cloud(cx, 326.0 + (i % 2) as f32 * 12.0, 1.65, [202, 226, 246]);
    }
}

fn draw_tile(
    c: &mut Canvas<'_>,
    tile: MarioTile,
    x: f32,
    y: f32,
    ts: f32,
    pal: crate::mario_levels::MarioPalette,
    time: f32,
    theme: MarioTheme,
    top_grass: bool,
) {
    match tile {
        MarioTile::Ground => {
            let hi = [
                (pal.ground[0] as i32 + 38).min(255) as u8,
                (pal.ground[1] as i32 + 34).min(255) as u8,
                (pal.ground[2] as i32 + 28).min(255) as u8,
            ];
            let sh = [
                (pal.ground[0] as i32 - 42).max(0) as u8,
                (pal.ground[1] as i32 - 38).max(0) as u8,
                (pal.ground[2] as i32 - 34).max(0) as u8,
            ];
            c.rect_bevel(x, y, ts, ts, pal.ground, hi, sh);
            // Inner stone seam
            c.rect(x + 2.0, y + ts * 0.52, ts - 4.0, 1.4, sh, 0.55);
            c.rect(x + ts * 0.5, y + 2.0, 1.4, ts * 0.52, sh, 0.48);
            if theme == MarioTheme::Overworld && top_grass {
                c.rect(x, y, ts, 5.5, [48, 198, 72], 1.0);
                c.rect(x, y, ts, 2.0, [132, 238, 108], 1.0);
                // Notched overhanging grass blades
                c.rect(x + 3.0, y + 5.0, 4.0, 2.5, [38, 168, 56], 1.0);
                c.rect(x + 13.0, y + 5.0, 5.0, 3.0, [38, 168, 56], 1.0);
            }
        }
        MarioTile::Brick | MarioTile::BrickMultiCoin => {
            let hi = [
                (pal.brick[0] as i32 + 44).min(255) as u8,
                (pal.brick[1] as i32 + 38).min(255) as u8,
                (pal.brick[2] as i32 + 32).min(255) as u8,
            ];
            let sh = [
                (pal.brick[0] as i32 - 48).max(0) as u8,
                (pal.brick[1] as i32 - 42).max(0) as u8,
                (pal.brick[2] as i32 - 36).max(0) as u8,
            ];
            c.rect_ink(x + 0.5, y + 0.5, ts - 1.0, ts - 1.0, pal.brick, 0.85);
            c.rect_bevel(x + 1.0, y + 1.0, ts - 2.0, ts * 0.46, pal.brick, hi, sh);
            c.rect_bevel(x + 1.0, y + ts * 0.52, ts - 2.0, ts * 0.44, pal.brick, hi, sh);
            c.rect(x + 1.0, y + ts * 0.48, ts - 2.0, 2.0, INK, 0.78);
            c.rect(x + ts * 0.5, y + 1.0, 1.8, ts * 0.48, INK, 0.75);
            c.rect(x + ts * 0.25, y + ts * 0.5, 1.8, ts * 0.48, INK, 0.75);
            c.rect(x + ts * 0.75, y + ts * 0.5, 1.8, ts * 0.48, INK, 0.75);
        }
        MarioTile::QuestionCoin | MarioTile::QuestionPower | MarioTile::QuestionStar | MarioTile::Question1Up => {
            let p = (time * 6.0).sin() * 14.0;
            let fill = [
                (244.0 + p).clamp(0.0, 255.0) as u8,
                (186.0 + p).clamp(0.0, 255.0) as u8,
                34,
            ];
            c.rect_ink(x + 0.6, y + 0.6, ts - 1.2, ts - 1.2, fill, 1.0);
            c.rect_bevel(x + 1.2, y + 1.2, ts - 2.4, ts - 2.4, fill, [255, 244, 152], [178, 98, 18]);
            let sc = ts / 24.0;
            // 4 corner brass rivets
            for (rx, ry) in [(3.5 * sc, 3.5 * sc), (ts - 5.5 * sc, 3.5 * sc), (3.5 * sc, ts - 5.5 * sc), (ts - 5.5 * sc, ts - 5.5 * sc)] {
                c.rect(x + rx, y + ry, 2.2 * sc, 2.2 * sc, [118, 60, 14], 0.9);
            }
            // Drop-shadowed "?" glyph
            for (ox, oy, col) in [(sc, sc, [118, 56, 12]), (0.0, 0.0, [255, 250, 224])] {
                c.rect(x + 7.5 * sc + ox, y + 5.0 * sc + oy, 9.0 * sc, 2.8 * sc, col, 1.0);
                c.rect(x + 13.5 * sc + ox, y + 7.0 * sc + oy, 3.0 * sc, 4.6 * sc, col, 1.0);
                c.rect(x + 10.2 * sc + ox, y + 10.6 * sc + oy, 6.2 * sc, 2.8 * sc, col, 1.0);
                c.rect(x + 10.2 * sc + ox, y + 16.5 * sc + oy, 3.2 * sc, 3.2 * sc, col, 1.0);
            }
            // Subtle animated corner glint shimmer
            let glint = (time * 4.5 + x * 0.05).sin();
            if glint > 0.72 {
                c.circle(x + 5.5 * sc, y + 5.5 * sc, 2.0 * sc, [255, 255, 238], 0.9);
            }
        }
        MarioTile::Used => {
            c.rect_ink(x + 0.6, y + 0.6, ts - 1.2, ts - 1.2, [132, 86, 48], 1.0);
            c.rect_bevel(x + 1.2, y + 1.2, ts - 2.4, ts - 2.4, [136, 90, 52], [178, 128, 82], [78, 48, 26]);
            for (rx, ry) in [(3.2, 3.2), (ts - 5.4, 3.2), (3.2, ts - 5.4), (ts - 5.4, ts - 5.4)] {
                c.rect(x + rx, y + ry, 2.2, 2.2, INK, 0.85);
            }
        }
        MarioTile::HardBlock => {
            let hi = [
                (pal.brick[0] as i32 + 48).min(255) as u8,
                (pal.brick[1] as i32 + 48).min(255) as u8,
                (pal.brick[2] as i32 + 48).min(255) as u8,
            ];
            let sh = [
                (pal.brick[0] as i32 - 48).max(0) as u8,
                (pal.brick[1] as i32 - 48).max(0) as u8,
                (pal.brick[2] as i32 - 48).max(0) as u8,
            ];
            c.rect_ink(x + 0.5, y + 0.5, ts - 1.0, ts - 1.0, pal.brick, 1.0);
            c.rect_bevel(x + 1.2, y + 1.2, ts - 2.4, ts - 2.4, pal.brick, hi, sh);
            c.rect_bevel(x + 4.5, y + 4.5, ts - 9.0, ts - 9.0, pal.brick, hi, sh);
        }
        MarioTile::PipeTL => {
            c.rect_ink(x - 2.0, y, ts + 2.0, ts, [28, 168, 46], 1.2);
            c.rect(x + 1.0, y + 1.5, 4.0, ts - 3.0, [52, 202, 68], 1.0);
            c.rect(x + 5.0, y + 1.5, 6.5, ts - 3.0, [142, 244, 112], 0.96);
            c.rect(x + 11.5, y + 1.5, 11.0, ts - 3.0, [36, 178, 52], 1.0);
            c.rect(x - 1.5, y + 1.0, ts + 1.0, 2.0, [188, 255, 152], 0.65);
            c.rect(x - 1.5, y + ts - 2.6, ts + 1.0, 2.6, [18, 92, 28], 0.8);
        }
        MarioTile::PipeTR => {
            c.rect_ink(x, y, ts + 2.0, ts, [28, 156, 42], 1.2);
            c.rect(x, y + 1.5, 12.0, ts - 3.0, [32, 164, 46], 1.0);
            c.rect(x + 12.0, y + 1.5, 6.5, ts - 3.0, [20, 120, 34], 1.0);
            c.rect(x + 18.5, y + 1.5, 5.5, ts - 3.0, [14, 86, 26], 1.0);
            c.rect(x, y + 1.0, ts + 1.0, 2.0, [142, 232, 112], 0.35);
            c.rect(x, y + ts - 2.6, ts + 1.0, 2.6, [14, 78, 24], 0.85);
        }
        MarioTile::PipeBL => {
            c.rect_ink(x + 2.0, y, ts - 2.0, ts, [24, 152, 42], 1.0);
            c.rect(x + 6.0, y, 6.0, ts, [132, 238, 102], 0.94);
            c.rect(x + 12.0, y, 11.0, ts, [32, 164, 48], 1.0);
            c.rect(x + 2.0, y, ts - 2.0, 3.0, INK, 0.35);
        }
        MarioTile::PipeBR => {
            c.rect_ink(x, y, ts - 2.0, ts, [24, 142, 38], 1.0);
            c.rect(x + 11.0, y, 6.5, ts, [18, 108, 30], 1.0);
            c.rect(x + 17.5, y, 4.5, ts, [12, 78, 24], 1.0);
            c.rect(x, y, ts - 2.0, 3.0, INK, 0.35);
        }
        MarioTile::Bridge => {
            // Stone/wood plank bridge with iron chain rail (matching 1-4 mockup)
            c.rect_ink(x, y + 2.0, ts, 10.5, [158, 118, 72], 1.0);
            c.rect_bevel(x + 1.0, y + 2.8, ts - 2.0, 9.0, [168, 128, 78], [218, 178, 118], [96, 66, 36]);
            c.circle(x + 4.5, y + 7.2, 1.4, [48, 42, 38], 0.9);
            c.circle(x + ts - 4.5, y + 7.2, 1.4, [48, 42, 38], 0.9);
            // Iron link suspension chain beneath plank
            c.ellipse(x + 6.0, y + 14.5, 4.5, 2.2, [96, 104, 118], 0.92);
            c.ellipse(x + 18.0, y + 14.5, 4.5, 2.2, [82, 88, 102], 0.92);
        }
        MarioTile::Lava => {
            let w1 = (time * 5.2 + x * 0.08).sin() * 2.4;
            let w2 = (time * 7.8 + x * 0.14).cos() * 1.8;
            // Deep molten base + bright wave + golden crest
            c.rect(x, y + 4.0 + w1, ts, ts, [218, 52, 18], 1.0);
            c.rect(x, y + 2.0 + w1, ts, 8.5, [252, 122, 24], 0.96);
            c.rect(x, y + 1.0 + w2, ts, 4.0, [255, 218, 72], 0.96);
            // Animated surface bubble & rising spark ember
            let bphase = (time * 2.6 + x * 0.07) % 1.0;
            if bphase < 0.35 {
                c.ellipse(x + ts * 0.48, y + 4.0 + w1 - bphase * 6.0, 3.2, 2.2, [255, 232, 112], 0.9);
            }
            let ephase = (time * 1.8 + x * 0.11) % 1.0;
            if ephase > 0.65 {
                let ey = y - (ephase - 0.65) * 48.0;
                c.circle(x + ts * 0.72, ey, 1.4, [255, 224, 96], 0.85);
            }
        }
        MarioTile::FlagPole => {
            c.rect_ink(x + ts * 0.5 - 2.0, y, 4.0, ts, [232, 238, 242], 0.7);
            c.rect(x + ts * 0.5 - 1.0, y, 1.5, ts, [255, 255, 255], 0.8);
        }
        MarioTile::FlagTop => {
            c.rect_ink(x + ts * 0.5 - 2.0, y + ts * 0.4, 4.0, ts * 0.6, [232, 238, 242], 0.7);
            c.circle_ink(x + ts * 0.5, y + ts * 0.4, 6.8, [255, 216, 52], 1.2);
            c.circle(x + ts * 0.5 - 2.0, y + ts * 0.4 - 2.0, 2.2, [255, 250, 198], 0.9);
        }
        MarioTile::Axe => {
            // Gleaming double-bladed golden battle axe on stone trigger pedestal
            let p = 0.78 + 0.22 * (time * 7.5).sin().abs();
            c.circle(x + ts * 0.5, y + 6.0, 12.0 * p, [255, 224, 96], 0.24);
            c.circle(x + ts * 0.5, y + 6.0, 7.5 * p, [255, 244, 152], 0.22);
            // Glowing chain linking down toward bridge
            c.line(x - 10.0, y + 24.0, x + 8.0, y + 18.0, 2.6, [255, 174, 48], 0.92);
            // Crisp slate stone pedestal
            c.rect_ink(x + 4.0, y + 17.0, 16.0, 7.0, [118, 126, 142], 1.0);
            c.rect(x + 5.0, y + 18.0, 14.0, 2.0, [172, 182, 198], 0.8);
            c.line(x + 12.0, y + 18.0, x + 12.0, y + 2.0, 3.0, [132, 82, 36], 1.0);
            // Double golden axe blades
            c.tri_ink(x + 12.0, y + 7.0, x + 1.5, y + 0.5, x + 1.5, y + 13.5, [255, 212, 48]);
            c.tri_ink(x + 12.0, y + 7.0, x + 22.5, y + 0.5, x + 22.5, y + 13.5, [255, 234, 82]);
            c.line(x + 3.5, y + 2.5, x + 10.0, y + 6.0, 1.5, [255, 255, 236], 0.95);
            c.line(x + 20.5, y + 2.5, x + 14.0, y + 6.0, 1.5, [255, 255, 236], 0.95);
        }
        MarioTile::CastleWall => {
            c.rect_ink(x, y, ts, ts, [92, 98, 112], 0.8);
            c.rect_bevel(x + 1.0, y + 1.0, ts - 2.0, ts - 2.0, [98, 106, 120], [142, 152, 168], [52, 56, 68]);
            c.rect(x + 8.5, y + 6.0, 7.0, 10.0, [24, 22, 30], 0.88);
            c.circle(x + 12.0, y + 6.5, 3.5, [24, 22, 30], 0.88);
        }
        MarioTile::Empty | MarioTile::Hidden1Up => {}
    }
}

fn draw_item(c: &mut Canvas<'_>, it: &MarioItem, cam_x: f32, time: f32) {
    let sx = (it.x - cam_x) * S;
    let emerge = it.emerge_t / 0.42 * 16.0;
    let sy = it.y * S + emerge.max(0.0);
    match it.kind {
        MarioItemKind::SuperMushroom | MarioItemKind::OneUpMushroom => {
            let cap = if it.kind == MarioItemKind::OneUpMushroom { [42, 198, 68] } else { [228, 38, 32] };
            c.rect_ink(sx - 5.5, sy - 8.5, 11.0, 8.5, [248, 228, 192], 1.0);
            c.rect(sx - 2.4, sy - 6.5, 1.6, 3.5, INK, 0.9);
            c.rect(sx + 1.0, sy - 6.5, 1.6, 3.5, INK, 0.9);
            c.ellipse_ink(sx, sy - 11.5, 10.5, 7.8, cap, 1.1);
            c.circle(sx - 4.2, sy - 13.5, 2.7, [255, 255, 255], 1.0);
            c.circle(sx + 4.4, sy - 12.5, 2.4, [255, 255, 255], 1.0);
            c.circle(sx, sy - 16.2, 2.0, [255, 255, 255], 0.9);
        }
        MarioItemKind::FireFlower => {
            c.rect_ink(sx - 1.5, sy - 10.0, 3.0, 10.0, [48, 192, 62], 0.7);
            c.ellipse_ink(sx - 5.0, sy - 5.0, 4.5, 2.5, [48, 198, 68], 0.8);
            c.ellipse_ink(sx + 5.0, sy - 5.0, 4.5, 2.5, [48, 198, 68], 0.8);
            let outer = if (time * 12.0).sin() > 0.0 { [255, 96, 28] } else { [255, 206, 42] };
            c.ellipse_ink(sx, sy - 14.5, 9.8, 6.8, outer, 1.1);
            c.ellipse(sx, sy - 14.5, 5.4, 3.6, [255, 248, 212], 1.0);
            c.rect(sx - 2.0, sy - 16.0, 1.4, 2.8, INK, 0.85);
            c.rect(sx + 0.8, sy - 16.0, 1.4, 2.8, INK, 0.85);
        }
        MarioItemKind::SuperStar => {
            let glow = if (time * 16.0).sin() > 0.0 { [255, 240, 72] } else { [96, 232, 255] };
            c.circle(sx, sy - 10.5, 13.5, glow, 0.36);
            c.tri_ink(sx, sy - 20.5, sx - 9.0, sy - 2.0, sx + 9.0, sy - 2.0, [255, 224, 48]);
            c.tri_ink(sx - 10.0, sy - 13.0, sx + 10.0, sy - 13.0, sx, sy - 5.5, [255, 232, 68]);
            c.rect(sx - 2.6, sy - 12.5, 1.8, 3.8, INK, 1.0);
            c.rect(sx + 1.0, sy - 12.5, 1.8, 3.8, INK, 1.0);
        }
    }
}

fn draw_enemy(c: &mut Canvas<'_>, e: &MarioEnemy, cam_x: f32, time: f32) {
    let sx = (e.x - cam_x) * S;
    let sy = e.y * S;
    if sx < -60.0 || sx > MARIO_CW as f32 + 60.0 {
        return;
    }
    match e.kind {
        MarioEnemyKind::Goomba => {
            draw_goomba_sprite(c, sx, sy, matches!(e.state, MarioEnemyState::Squashed(_)), time);
        }
        MarioEnemyKind::GreenKoopa | MarioEnemyKind::RedKoopa => {
            let shell = if e.kind == MarioEnemyKind::RedKoopa { [218, 52, 42] } else { [42, 178, 68] };
            let hi = if e.kind == MarioEnemyKind::RedKoopa { [252, 128, 102] } else { [128, 236, 112] };
            if matches!(e.state, MarioEnemyState::ShellIdle | MarioEnemyState::ShellMoving) {
                c.ellipse_ink(sx, sy - 8.0, 10.8, 8.2, shell, 1.1);
                c.ellipse(sx - 2.0, sy - 11.0, 6.5, 3.6, hi, 0.55);
                c.rect(sx - 9.0, sy - 3.5, 18.0, 2.8, [244, 232, 198], 1.0);
                if e.state == MarioEnemyState::ShellMoving {
                    let g_off = (time * 24.0).sin() * 4.0;
                    c.rect(sx + g_off - 2.0, sy - 13.0, 4.0, 8.0, [255, 255, 255], 0.5);
                }
            } else {
                let stride = (time * 9.0).sin() * 2.5;
                c.ellipse_ink(sx - 4.0 + stride, sy - 2.5, 4.0, 2.6, [242, 206, 98], 0.8);
                c.ellipse_ink(sx + 4.0 - stride, sy - 2.5, 4.0, 2.6, [242, 206, 98], 0.8);
                c.ellipse_ink(sx - e.facing * 2.0, sy - 12.0, 9.8, 9.6, shell, 1.2);
                c.ellipse(sx - e.facing * 4.0, sy - 14.5, 5.2, 4.2, hi, 0.5);
                c.rect(sx - 9.0, sy - 6.0, 14.0, 2.8, [244, 232, 198], 0.9);
                // Expressive crested turtle head
                let hx = sx + e.facing * 8.0;
                c.circle_ink(hx, sy - 21.0, 6.2, [244, 212, 108], 1.1);
                c.circle(hx + e.facing * 2.5, sy - 22.0, 2.2, [255, 255, 255], 1.0);
                c.circle(hx + e.facing * 3.2, sy - 22.0, 1.0, INK, 1.0);
            }
        }
        MarioEnemyKind::PiranhaPlant => {
            c.rect_ink(sx - 3.2, sy - 10.0, 6.4, 18.0, [38, 178, 52], 0.9);
            let bite = ((time * 8.0).sin() * 0.5 + 0.5) * 4.0;
            c.circle_ink(sx, sy - 16.0, 9.6, [224, 42, 36], 1.2);
            c.circle(sx - 4.0, sy - 19.0, 2.2, [255, 255, 255], 1.0);
            c.circle(sx + 4.5, sy - 17.5, 2.0, [255, 255, 255], 1.0);
            // Open chomping mouth with white teeth
            c.tri(sx - 7.0, sy - 21.0 - bite, sx, sy - 16.0, sx + 7.0, sy - 21.0 - bite, [42, 12, 12], 1.0);
            c.rect(sx - 4.5, sy - 20.5 - bite, 2.0, 2.6, [255, 255, 255], 1.0);
            c.rect(sx + 2.5, sy - 20.5 - bite, 2.0, 2.6, [255, 255, 255], 1.0);
        }
        MarioEnemyKind::Podoboo => {
            c.circle(sx, sy - 10.0, 12.0, [255, 86, 22], 0.35);
            c.circle_ink(sx, sy - 10.0, 8.8, [255, 118, 28], 1.0);
            c.circle(sx, sy - 10.0, 4.8, [255, 242, 118], 1.0);
            c.rect(sx - 3.0, sy - 12.5, 1.8, 3.0, INK, 0.85);
            c.rect(sx + 1.2, sy - 12.5, 1.8, 3.0, INK, 0.85);
        }
        MarioEnemyKind::Bowser => {
            draw_bowser_boss(c, sx, sy, e.facing, e.hp, e.fire_cd, time);
        }
    }
}

fn draw_goomba_sprite(c: &mut Canvas<'_>, sx: f32, sy: f32, squashed: bool, time: f32) {
    if squashed {
        c.ellipse_ink(sx, sy - 4.0, 11.5, 4.2, [148, 76, 36], 1.0);
        c.rect(sx - 5.0, sy - 5.0, 10.0, 1.6, INK, 0.9);
        return;
    }
    let step = (time * 9.0).sin() * 2.2;
    c.ellipse_ink(sx - 5.0 + step, sy - 2.6, 4.2, 2.8, [68, 38, 22], 0.9);
    c.ellipse_ink(sx + 5.0 - step, sy - 2.6, 4.2, 2.8, [68, 38, 22], 0.9);
    c.rect_ink(sx - 5.8, sy - 9.0, 11.6, 6.2, [238, 206, 158], 0.9);
    c.ellipse_ink(sx, sy - 13.5, 10.6, 8.8, [162, 82, 36], 1.1);
    c.ellipse(sx - 3.0, sy - 17.5, 5.2, 2.6, [206, 118, 62], 0.55);
    // Angry eyes + slanted V-brows
    c.rect(sx - 4.8, sy - 14.5, 3.2, 4.6, [255, 255, 255], 1.0);
    c.rect(sx + 1.6, sy - 14.5, 3.2, 4.6, [255, 255, 255], 1.0);
    c.rect(sx - 3.6, sy - 13.5, 1.8, 3.0, INK, 1.0);
    c.rect(sx + 2.2, sy - 13.5, 1.8, 3.0, INK, 1.0);
    c.line(sx - 6.0, sy - 16.5, sx - 1.0, sy - 14.2, 1.8, INK, 1.0);
    c.line(sx + 6.0, sy - 16.5, sx + 1.0, sy - 14.2, 1.8, INK, 1.0);
    // Tiny bottom fangs
    c.rect(sx - 4.0, sy - 9.6, 1.6, 1.8, [255, 255, 255], 0.95);
    c.rect(sx + 2.4, sy - 9.6, 1.6, 1.8, [255, 255, 255], 0.95);
}

fn draw_bowser_boss(c: &mut Canvas<'_>, sx: f32, sy: f32, facing: f32, hp: i32, fire_cd: f32, time: f32) {
    // Detailed dragon-turtle king matching approved 1-4 mockup
    let bob = (time * 5.0).sin().abs() * 2.2;
    let f = if facing < 0.0 { -1.0 } else { 1.0 }; // faces hero (-1 = left)
    let by = sy - bob;
    // Pulsing crimson-orange rage glow when Bowser drops to <= 6 HP
    if hp > 0 && hp <= 6 {
        let pulse = 0.24 + 0.14 * (time * 12.0).sin().abs();
        c.ellipse(sx, by - 26.0, 38.0, 34.0, [255, 72, 28], pulse);
    }
    // Tail behind body
    c.tri_ink(sx - f * 12.0, by - 12.0, sx - f * 30.0, by - 6.0, sx - f * 10.0, by - 2.0, [96, 152, 48]);
    // Arched spiky dark-green shell
    c.ellipse_ink(sx - f * 10.0, by - 24.0, 20.0, 23.0, [36, 118, 42], 1.5);
    c.ellipse(sx - f * 7.0, by - 27.0, 14.0, 16.0, [56, 148, 54], 0.65);
    // 4 cream conical shell spikes
    for (ox, oy, dx, dy) in [
        (-f * 20.0, -39.0, -f * 8.0, -10.0),
        (-f * 27.0, -28.0, -f * 10.0, -4.0),
        (-f * 26.0, -16.0, -f * 9.0, 2.0),
        (-f * 10.0, -45.0, -f * 3.0, -11.0),
    ] {
        c.tri_ink(sx + ox - 4.0, by + oy + 4.0, sx + ox + 4.0, by + oy + 4.0, sx + ox + dx, by + oy + dy, [246, 236, 192]);
    }
    // Muscular legs & white claws
    let step = (time * 5.5).sin() * 2.4;
    c.ellipse_ink(sx - f * 6.0 + step, by - 6.0, 9.5, 7.5, [104, 158, 52], 1.2);
    c.ellipse_ink(sx + f * 9.0 - step, by - 6.0, 9.5, 7.5, [118, 174, 58], 1.2);
    c.rect(sx + f * 14.0 - step, by - 4.0, 3.5, 3.5, [252, 248, 224], 1.0);
    // Main torso & ribbed golden belly armor
    c.ellipse_ink(sx + f * 2.0, by - 22.0, 17.5, 19.0, [112, 168, 54], 1.4);
    c.ellipse_ink(sx + f * 9.5, by - 21.0, 10.5, 14.0, [238, 212, 128], 1.0);
    for ry in [-28.0, -22.5, -17.0, -12.0] {
        c.line(sx + f * 2.0, by + ry, sx + f * 17.0, by + ry, 1.4, [156, 118, 52], 0.85);
    }
    // Extended clawed arm + spiked black cuff
    c.line(sx + f * 8.0, by - 28.0, sx + f * 21.0, by - 22.0, 9.0, INK, 1.0);
    c.line(sx + f * 8.0, by - 28.0, sx + f * 21.0, by - 22.0, 6.2, [118, 174, 58], 1.0);
    c.rect_ink(sx + f * 13.0 - 3.0, by - 29.0, 6.0, 7.0, [38, 42, 48], 0.8);
    // Horned fierce dragon head
    let hx = sx + f * 11.0;
    let hy = by - 39.0;
    c.circle_ink(hx, hy, 12.8, [118, 174, 58], 1.4);
    // Spiky fiery red crest hair
    c.tri_ink(hx - f * 8.0, hy - 8.0, hx - f * 1.0, hy - 12.0, hx - f * 7.0, hy - 20.0, [224, 52, 28]);
    c.tri_ink(hx - f * 2.0, hy - 10.0, hx + f * 6.0, hy - 10.0, hx + f * 1.0, hy - 19.0, [238, 72, 34]);
    // Curved cream horns
    c.tri_ink(hx - f * 6.0, hy - 8.0, hx - f * 2.0, hy - 11.0, hx - f * 11.0, hy - 17.0, [248, 238, 198]);
    c.tri_ink(hx + f * 2.0, hy - 9.0, hx + f * 7.0, hy - 8.0, hx + f * 5.0, hy - 18.0, [248, 238, 198]);
    // Snout & roaring jaw
    c.ellipse_ink(hx + f * 10.5, hy + 1.0, 9.5, 6.8, [228, 188, 118], 1.2);
    c.ellipse(hx + f * 9.5, hy + 6.5, 8.2, 4.2, [82, 16, 16], 1.0);
    // White fangs inside jaw
    c.rect(hx + f * 11.0, hy + 2.8, 2.2, 3.0, [255, 255, 255], 1.0);
    c.rect(hx + f * 6.5, hy + 2.8, 2.2, 3.0, [255, 255, 255], 1.0);
    // Fierce blazing eye
    c.ellipse_ink(hx + f * 4.0, hy - 4.0, 3.8, 3.0, [255, 224, 52], 0.9);
    c.circle(hx + f * 5.2, hy - 4.0, 1.4, [188, 24, 18], 1.0);
    // Mouth ember glow when about to breathe fire
    if fire_cd < 0.45 {
        c.circle(hx + f * 16.0, hy + 5.0, 6.5, [255, 168, 42], 0.55);
        c.circle(hx + f * 16.0, hy + 5.0, 3.0, [255, 248, 162], 0.9);
    }
    // Sleek gold-rimmed Boss HP bar above Bowser
    if hp > 0 {
        let ratio = (hp as f32 / 12.0).clamp(0.0, 1.0);
        c.rect_ink(sx - 24.0, sy - 66.0, 48.0, 6.4, [24, 20, 22], 1.0);
        c.rect(sx - 23.0, sy - 65.0, 46.0, 4.4, [68, 24, 22], 1.0);
        c.rect(sx - 23.0, sy - 65.0, 46.0 * ratio, 4.4, [255, 92, 34], 1.0);
        c.rect(sx - 23.0, sy - 65.0, 46.0 * ratio, 1.6, [255, 212, 92], 0.8);
    }
}

fn draw_hero(c: &mut Canvas<'_>, g: &MarioGame, cam_x: f32) {
    let h = &g.hero;
    if h.invuln_t > 0.0 && (g.time * 22.0).sin() > 0.0 {
        return;
    }
    let sx = (h.x - cam_x) * S;
    let sy = h.y * S;
    let hh = h.form.height(h.crouching) * S;
    let rainbow = h.star_t > 0.0;
    let (hat, shirt, overalls) = if rainbow {
        let p = ((g.time * 20.0) as usize) % 3;
        match p {
            0 => ([255, 224, 52], [255, 112, 48], [62, 212, 255]),
            1 => ([96, 238, 128], [255, 238, 82], [255, 92, 168]),
            _ => ([96, 218, 255], [255, 255, 255], [255, 128, 42]),
        }
    } else if h.form == MarioForm::Fire {
        ([248, 248, 252], [248, 248, 252], [224, 48, 38])
    } else {
        ([228, 38, 32], [228, 38, 32], [38, 96, 212])
    };
    draw_hero_sprite(
        c,
        sx,
        sy,
        hh,
        h.facing,
        h.form == MarioForm::Small,
        h.grounded,
        h.vx,
        h.run_phase,
        h.fire_anim_t > 0.0,
        h.skidding,
        rainbow,
        hat,
        shirt,
        overalls,
        g.time,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_hero_sprite(
    c: &mut Canvas<'_>,
    sx: f32,
    sy: f32,
    hh: f32,
    facing: f32,
    small: bool,
    grounded: bool,
    vx: f32,
    run_phase: f32,
    throwing: bool,
    skidding: bool,
    rainbow: bool,
    hat: [u8; 3],
    shirt: [u8; 3],
    overalls: [u8; 3],
    time: f32,
) {
    let f = if facing < 0.0 { -1.0 } else { 1.0 };
    if rainbow {
        for k in 0..4 {
            let ang = time * 10.0 + k as f32 * std::f32::consts::FRAC_PI_2;
            c.circle(sx + ang.cos() * 14.0, sy - hh * 0.5 + ang.sin() * 14.0, 2.2, [255, 248, 162], 0.9);
        }
    }
    let head_r = if small { 7.6 } else { 9.2 };
    let body_h = (hh - head_r * 1.9 - 4.0).max(7.0);
    let stride = if grounded && vx.abs() > 20.0 {
        run_phase.sin() * 4.2
    } else if !grounded {
        3.2
    } else {
        0.0
    };
    let lean = if skidding { -f * 2.0 } else if vx.abs() > 80.0 { f * 1.2 } else { 0.0 };
    // Animated brown boots
    c.ellipse_ink(sx - 4.8 + stride, sy - 2.6, 4.6, 2.8, [118, 60, 24], 0.9);
    c.ellipse_ink(sx + 4.8 - stride, sy - 2.6, 4.6, 2.8, [118, 60, 24], 0.9);
    // Back arm (white glove)
    let back_arm_y = sy - 4.0 - body_h * 0.65;
    c.line(sx + lean - f * 5.0, back_arm_y, sx + lean - f * 10.0, back_arm_y + if grounded { 3.0 } else { -4.0 }, 5.0, shirt, 1.0);
    c.circle_ink(sx + lean - f * 11.0, back_arm_y + if grounded { 3.0 } else { -5.0 }, 3.2, [252, 252, 255], 0.9);
    // Torso (shirt + overalls + vertical straps + 2 golden buttons)
    let body_y = sy - 4.0 - body_h;
    c.rect_ink(sx + lean - 7.5, body_y, 15.0, body_h, overalls, 1.1);
    c.rect(sx + lean - 7.5, body_y, 15.0, body_h * 0.42, shirt, 1.0);
    c.rect(sx + lean - 4.8, body_y, 2.6, body_h * 0.56, overalls, 1.0);
    c.rect(sx + lean + 2.2, body_y, 2.6, body_h * 0.56, overalls, 1.0);
    c.circle(sx + lean - 3.5, body_y + body_h * 0.46, 1.4, [255, 224, 52], 1.0);
    c.circle(sx + lean + 3.5, body_y + body_h * 0.46, 1.4, [255, 224, 52], 1.0);
    // Front arm (raised when jumping, extended straight forward with sparkle when throwing fireball)
    let arm_sx = sx + lean + f * 5.5;
    let arm_sy = body_y + 3.5;
    let (arm_ex, arm_ey) = if throwing {
        (arm_sx + f * 11.5, arm_sy + 1.0)
    } else if !grounded {
        (arm_sx + f * 6.5, arm_sy - 11.0)
    } else {
        (arm_sx + f * 5.5, arm_sy + 4.5 + stride * 0.4)
    };
    c.line(arm_sx, arm_sy, arm_ex, arm_ey, 5.4, INK, 1.0);
    c.line(arm_sx, arm_sy, arm_ex, arm_ey, 3.6, shirt, 1.0);
    c.circle_ink(arm_ex, arm_ey, 3.4, [252, 252, 255], 0.9);
    if throwing {
        c.circle(arm_ex + f * 4.5, arm_ey, 4.5, [255, 198, 62], 0.65);
        c.circle(arm_ex + f * 4.5, arm_ey, 2.2, [255, 252, 212], 0.95);
    }
    // Head + clean sideburn + crisp eye + rounded nose + mustache
    let hx = sx + lean;
    let hy = body_y - head_r * 0.85;
    c.circle_ink(hx, hy, head_r, [250, 212, 174], 1.2);
    c.ellipse(hx - f * head_r * 0.62, hy + 0.5, 2.2, 3.4, [82, 46, 22], 1.0);
    c.rect(hx + f * 2.2, hy - 2.0, 1.6, 2.9, INK, 1.0);
    c.ellipse_ink(hx + f * (head_r * 0.72), hy + 0.8, 2.8, 2.2, [244, 194, 152], 0.55);
    c.ellipse(hx + f * 3.8, hy + 3.6, 3.6, 1.5, [62, 34, 18], 1.0);
    // Curved peaked cap with visor brim & emblem dot
    c.ellipse_ink(hx, hy - head_r * 0.64, head_r * 1.04, head_r * 0.50, hat, 1.0);
    c.rect_ink(hx + f * 1.0, hy - head_r * 0.44, f * (head_r * 1.15), 2.5, hat, 0.8);
    c.circle(hx + f * 2.8, hy - head_r * 0.74, 2.1, [255, 255, 255], 0.96);
    c.circle(hx + f * 2.8, hy - head_r * 0.74, 0.85, [224, 42, 36], 0.95);
}

pub fn render_title_showcase(buf: &mut [u8], time: f32) {
    // 1:1 balanced diorama (360×360) for zero stretching in right 45% title panel!
    let mut c = Canvas::with_size(buf, MARIO_TITLE_CW as i32, MARIO_TITLE_CH as i32);
    c.sky([64, 148, 242], [164, 218, 254]);
    // Shaded multi-puff clouds
    c.cloud(86.0, 62.0, 1.15, [190, 224, 248]);
    c.cloud(266.0, 92.0, 0.95, [190, 224, 248]);
    // Layered emerald hills & bushes
    c.hill(96.0, 286.0, 118.0, 86.0, [42, 148, 84], [82, 194, 112], [26, 102, 58]);
    c.hill(288.0, 286.0, 96.0, 68.0, [52, 168, 74], [96, 212, 98], [28, 114, 42]);
    c.bush(168.0, 284.0, 1.05);
    c.bush(42.0, 284.0, 0.85);
    // Distant goal flagpole silhouette on far right hill
    c.rect(326.0, 168.0, 3.0, 62.0, [238, 244, 248], 0.88);
    c.tri(326.0, 172.0, 306.0, 179.0, 326.0, 186.0, [48, 212, 74], 0.92);
    c.circle(327.5, 166.0, 4.2, [255, 222, 58], 0.95);
    // Beveled brick road with overhanging turf
    let pal = crate::mario_levels::MarioPalette {
        sky_top: [64, 148, 242],
        sky_bot: [164, 218, 254],
        hill: [52, 168, 74],
        brick: [194, 92, 46],
        ground: [188, 92, 48],
        accent: [255, 218, 52],
    };
    for col in 0..12 {
        let x = col as f32 * 30.0;
        draw_tile(&mut c, MarioTile::Ground, x, 284.0, 30.0, pal, time, MarioTheme::Overworld, true);
        draw_tile(&mut c, MarioTile::Ground, x, 314.0, 30.0, pal, time, MarioTheme::Overworld, false);
        draw_tile(&mut c, MarioTile::Ground, x, 344.0, 30.0, pal, time, MarioTheme::Overworld, false);
    }
    // Glossy emerald warp pipe on right
    draw_tile(&mut c, MarioTile::PipeTL, 254.0, 216.0, 34.0, pal, time, MarioTheme::Overworld, false);
    draw_tile(&mut c, MarioTile::PipeTR, 288.0, 216.0, 34.0, pal, time, MarioTheme::Overworld, false);
    draw_tile(&mut c, MarioTile::PipeBL, 254.0, 250.0, 34.0, pal, time, MarioTheme::Overworld, false);
    draw_tile(&mut c, MarioTile::PipeBR, 288.0, 250.0, 34.0, pal, time, MarioTheme::Overworld, false);
    // Floating riveted "?" block + popping spinning coin & sparkles
    let qy = 118.0 + (time * 4.0).sin() * 3.5;
    draw_tile(&mut c, MarioTile::Brick, 96.0, 122.0, 36.0, pal, time, MarioTheme::Overworld, false);
    draw_tile(&mut c, MarioTile::QuestionCoin, 132.0, qy, 36.0, pal, time, MarioTheme::Overworld, false);
    draw_tile(&mut c, MarioTile::Brick, 168.0, 122.0, 36.0, pal, time, MarioTheme::Overworld, false);
    let cy = qy - 26.0 - (time * 5.0).sin().abs() * 14.0;
    let cw = (3.5 + (time * 7.0).sin().abs() * 5.5).max(2.5);
    c.ellipse_ink(150.0, cy, cw, 11.0, [255, 216, 44], 1.1);
    c.circle(136.0, cy - 10.0, 2.2, [255, 252, 202], 0.9);
    c.circle(166.0, cy - 6.0, 2.0, [255, 252, 202], 0.9);
    // Waddling angry Goomba
    let gx = 212.0 + (time * 1.4).sin() * 18.0;
    draw_goomba_sprite(&mut c, gx, 284.0, false, time);
    // Expressive hero leaping joyfully upward toward the "?" block!
    let my = 248.0 - (time * 4.6).sin().abs() * 38.0;
    draw_hero_sprite(
        &mut c,
        142.0,
        my,
        52.0,
        1.0,
        false,
        false,
        160.0,
        time * 6.0,
        false,
        false,
        false,
        [228, 38, 32],
        [228, 38, 32],
        [38, 96, 212],
        time,
    );
}
