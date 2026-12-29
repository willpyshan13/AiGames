//! 《三国战纪 · 风云再起（张辽版）》国风 2.5D 卷轴画布渲染器（784×360）。

use crate::kov_game::{
    KovEnemy, KovEnemyAiState, KovFxKind, KovGame, KovPickup, KovPickupKind, KovProjKind,
    KovProjectile,
};
use crate::kov_levels::{KovBossKind, KovEnemyKind, KovHeroKind, KOV_LANE_TOP};

pub const KOV_CW: u32 = 784;
pub const KOV_CH: u32 = 360;
#[allow(dead_code)]
pub const KOV_TITLE_CW: u32 = 352;
#[allow(dead_code)]
pub const KOV_TITLE_CH: u32 = 360;
const S: f32 = 0.5;
const INK: [u8; 3] = [24, 18, 16];

struct Canvas<'a> {
    buf: &'a mut [u8],
    w: i32,
    h: i32,
}

impl<'a> Canvas<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        Self::with_size(buf, KOV_CW as i32, KOV_CH as i32)
    }
    fn with_size(buf: &'a mut [u8], w: i32, h: i32) -> Self {
        Self { buf, w, h }
    }
    #[inline]
    fn px(&mut self, x: i32, y: i32, rgb: [u8; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.004 { return; }
        let i = ((y * self.w + x) * 4) as usize;
        if a >= 0.996 {
            self.buf[i] = rgb[0]; self.buf[i + 1] = rgb[1]; self.buf[i + 2] = rgb[2]; self.buf[i + 3] = 255;
        } else {
            let dst_a = self.buf[i + 3] as f32 / 255.0;
            let inv = 1.0 - a;
            let out_a = a + dst_a * inv;
            if out_a <= 0.004 {
                return;
            }
            let src_w = a / out_a;
            let dst_w = dst_a * inv / out_a;
            self.buf[i] = (self.buf[i] as f32 * dst_w + rgb[0] as f32 * src_w).round().clamp(0.0, 255.0) as u8;
            self.buf[i + 1] = (self.buf[i + 1] as f32 * dst_w + rgb[1] as f32 * src_w).round().clamp(0.0, 255.0) as u8;
            self.buf[i + 2] = (self.buf[i + 2] as f32 * dst_w + rgb[2] as f32 * src_w).round().clamp(0.0, 255.0) as u8;
            self.buf[i + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }
    fn sky(&mut self, top: [u8; 3], bot: [u8; 3]) {
        for y in 0..self.h {
            let t = y as f32 / self.h as f32;
            let r = (top[0] as f32 * (1.0 - t) + bot[0] as f32 * t) as u8;
            let g = (top[1] as f32 * (1.0 - t) + bot[1] as f32 * t) as u8;
            let b = (top[2] as f32 * (1.0 - t) + bot[2] as f32 * t) as u8;
            let row = (y * self.w * 4) as usize;
            for x in 0..self.w {
                let i = row + (x * 4) as usize;
                self.buf[i] = r; self.buf[i + 1] = g; self.buf[i + 2] = b; self.buf[i + 3] = 255;
            }
        }
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: [u8; 3], a: f32) {
        let x0 = x.floor().max(0.0) as i32; let y0 = y.floor().max(0.0) as i32;
        let x1 = (x + w).ceil().min(self.w as f32) as i32; let y1 = (y + h).ceil().min(self.h as f32) as i32;
        for py in y0..y1 { for px in x0..x1 { self.px(px, py, rgb, a); } }
    }
    fn rect_ink(&mut self, x: f32, y: f32, w: f32, h: f32, fill: [u8; 3], b: f32) {
        self.rect(x - b, y - b, w + b * 2.0, h + b * 2.0, INK, 1.0);
        self.rect(x, y, w, h, fill, 1.0);
    }
    fn circle(&mut self, cx: f32, cy: f32, r: f32, rgb: [u8; 3], a: f32) {
        let x0 = (cx - r - 1.0).floor().max(0.0) as i32; let y0 = (cy - r - 1.0).floor().max(0.0) as i32;
        let x1 = (cx + r + 1.0).ceil().min(self.w as f32) as i32; let y1 = (cy + r + 1.0).ceil().min(self.h as f32) as i32;
        let r2 = r * r;
        for py in y0..y1 { for px in x0..x1 { let dx = px as f32 - cx; let dy = py as f32 - cy; if dx * dx + dy * dy <= r2 { self.px(px, py, rgb, a); } } }
    }
    fn circle_ink(&mut self, cx: f32, cy: f32, r: f32, fill: [u8; 3], b: f32) {
        self.circle(cx, cy, r + b, INK, 1.0);
        self.circle(cx, cy, r, fill, 1.0);
    }
    fn ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rgb: [u8; 3], a: f32) {
        let x0 = (cx - rx - 1.0).floor().max(0.0) as i32; let y0 = (cy - ry - 1.0).floor().max(0.0) as i32;
        let x1 = (cx + rx + 1.0).ceil().min(self.w as f32) as i32; let y1 = (cy + ry + 1.0).ceil().min(self.h as f32) as i32;
        let irx = 1.0 / rx.max(0.1); let iry = 1.0 / ry.max(0.1);
        for py in y0..y1 { for px in x0..x1 { let dx = (px as f32 - cx) * irx; let dy = (py as f32 - cy) * iry; if dx * dx + dy * dy <= 1.0 { self.px(px, py, rgb, a); } } }
    }
    fn ring(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, thick: f32, rgb: [u8; 3], a: f32) {
        let segs = 28;
        for i in 0..segs {
            let t0 = i as f32 / segs as f32 * std::f32::consts::TAU;
            let t1 = (i + 1) as f32 / segs as f32 * std::f32::consts::TAU;
            self.line(
                cx + t0.cos() * rx, cy + t0.sin() * ry,
                cx + t1.cos() * rx, cy + t1.sin() * ry,
                thick, rgb, a,
            );
        }
    }
    fn star(&mut self, cx: f32, cy: f32, r: f32, rgb: [u8; 3], a: f32) {
        for i in 0..8 {
            let ang = i as f32 * std::f32::consts::FRAC_PI_4;
            let len = if i % 2 == 0 { r } else { r * 0.56 };
            self.line(cx, cy, cx + ang.cos() * len, cy + ang.sin() * len, 3.6, rgb, a);
        }
        self.circle(cx, cy, r * 0.30, [255, 250, 224], a);
    }
    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, rgb: [u8; 3], a: f32) {
        let dist = (x1 - x0).hypot(y1 - y0).max(1.0);
        let steps = (dist * 1.2).ceil() as i32;
        let r = thick * 0.5;
        for i in 0..=steps { let t = i as f32 / steps.max(1) as f32; self.circle(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, r, rgb, a); }
    }
}

#[allow(dead_code)]
pub fn render_kov_canvas(g: &KovGame, buf: &mut [u8]) {
    render_kov_canvas_layered(g, buf, false);
}

pub fn render_kov_canvas_layered(g: &KovGame, buf: &mut [u8], gpu_layers: bool) {
    let cam_x = g.cam_x;
    if gpu_layers {
        buf.fill(0);
    }
    let mut c = Canvas::new(buf);

    if !gpu_layers {
        let pal = g.def.palette;
        c.sky(pal.sky_top, pal.sky_bot);

        // Ink-wash mountains & fortress banners
        for i in 0..9 {
            let bx = ((i as f32 * 145.0 - cam_x * 0.14) % 1305.0 + 1305.0) % 1305.0 - 90.0;
            let mh = 92.0 + ((i * 29) % 48) as f32;
            c.ellipse(bx + 70.0, KOV_LANE_TOP * S - 6.0, 98.0, mh, pal.far_mtn, 1.0);
        }
        for i in 0..6 {
            let bx = ((i as f32 * 240.0 - cam_x * 0.25) % 1440.0 + 1440.0) % 1440.0 - 40.0;
            c.rect(bx, 112.0, 4.0, 86.0, [74, 52, 34], 1.0);
            c.rect_ink(bx + 4.0, 116.0, 22.0, 34.0, [186, 42, 38], 1.2);
            c.rect(bx + 7.0, 124.0, 16.0, 4.0, [242, 198, 62], 0.85);
        }

        // 2.5D cobblestone floor
        let top_y = KOV_LANE_TOP * S - 8.0;
        c.rect(0.0, top_y - 6.0, KOV_CW as f32, 8.0, pal.accent, 0.72);
        c.rect(0.0, top_y + 2.0, KOV_CW as f32, KOV_CH as f32 - top_y, pal.road, 1.0);
        let start_s = ((cam_x / 88.0).floor() as i32) * 88;
        for wx in (start_s..(cam_x + 1700.0) as i32).step_by(88) {
            let sx = (wx as f32 - cam_x) * S;
            c.rect(sx, top_y + 18.0, 34.0, 12.0, [255, 248, 228], 0.14);
            c.rect(sx + 20.0, top_y + 58.0, 38.0, 14.0, [24, 18, 12], 0.14);
        }
    }

    // Ground danger warning rings (AirSlam & FireBomb)!
    let pulse = 0.65 + 0.35 * (g.time * 18.0).sin().abs();
    for e in &g.enemies {
        if e.alive && e.ai_state == KovEnemyAiState::AirSlam && e.z > 6.0 {
            let tx = (e.target_x - cam_x) * S;
            let ty = e.target_y * S;
            c.ellipse(tx, ty, 52.0 * pulse, 16.0 * pulse, [255, 64, 38], 0.25);
            c.ring(tx, ty, 56.0, 18.0, 2.5, [255, 212, 68], 0.85);
        }
    }
    for p in &g.projectiles {
        if p.alive && p.kind == KovProjKind::FireBomb {
            let tx = (p.origin_x - cam_x) * S;
            let ty = p.y * S;
            c.ring(tx, ty, 44.0 * pulse, 14.0 * pulse, 2.2, [255, 112, 36], 0.78);
        }
    }

    // Secret Room Four-Sword glowing chest aura (subtle ring so chest details stay crisp!)
    if let Some(sw) = g.def.secret_sword {
        if !g.secret_chest_open {
            let sx = (g.def.secret_x - cam_x) * S;
            let sy = 460.0 * S;
            let p = 0.72 + 0.28 * (g.time * 7.0).sin().abs();
            c.ring(sx, sy - 16.0, 26.0 * p, 22.0 * p, 2.2, sw.color(), 0.56);
            c.ring(sx, sy + 2.0, 26.0 * p, 8.5 * p, 2.2, sw.color(), 0.68);
            if !gpu_layers {
                c.rect_ink(sx - 18.0, sy - 28.0, 36.0, 26.0, sw.color(), 1.8);
                c.rect(sx - 14.0, sy - 16.0, 28.0, 4.0, INK, 1.0);
            }
        }
    }

    // Y-sorted pickups, hero & enemies
    let mut order: Vec<(f32, u8, usize)> = Vec::new();
    order.push((g.hero.y, 1, 0));
    for (i, e) in g.enemies.iter().enumerate() {
        if e.alive { order.push((e.y, 2, i)); }
    }
    for (i, pk) in g.pickups.iter().enumerate() {
        if pk.alive { order.push((pk.y, 0, i)); }
    }
    order.sort_by(|a, b| a.0.total_cmp(&b.0));

    for (_, kind, idx) in order {
        match kind {
            0 => draw_pickup(&mut c, &g.pickups[idx], cam_x, g.time, gpu_layers),
            1 => draw_hero(&mut c, g, cam_x, gpu_layers),
            _ => draw_enemy(&mut c, &g.enemies[idx], cam_x, g.time, gpu_layers),
        }
    }

    // Enemy projectiles
    for p in &g.projectiles {
        if p.alive {
            draw_projectile(&mut c, p, cam_x, g.time);
        }
    }

    // Sharp Wuxia VFX
    for f in &g.fx {
        let t = (f.age / f.max_age).clamp(0.0, 1.0);
        let inv = 1.0 - t;
        let fx = (f.x - cam_x) * S;
        let fy = (f.y - f.z) * S;
        match f.kind {
            KovFxKind::ImpactStar => {
                c.star(fx, fy, f.r * S * (0.65 + 0.55 * t), f.color, inv * 0.95);
            }
            KovFxKind::SlashArc => {
                let rr = f.r * S;
                let dir = f.facing;
                for k in 0..5 {
                    let a0 = -1.1 + k as f32 * 0.44;
                    let a1 = a0 + 0.5;
                    let x0 = fx - dir * rr * 0.2 + a0.cos() * rr * dir;
                    let y0 = fy + a0.sin() * rr * 0.72;
                    let x1 = fx - dir * rr * 0.2 + a1.cos() * rr * dir;
                    let y1 = fy + a1.sin() * rr * 0.72;
                    c.line(x0, y0, x1, y1, 7.0 * inv + 2.0, f.color, inv * 0.9);
                    c.line(x0, y0, x1, y1, 2.8 * inv + 1.0, [255, 250, 224], inv * 0.95);
                }
            }
            KovFxKind::ShockRing => {
                let rr = f.r * S * (0.35 + 0.78 * t);
                c.ring(fx, fy, rr, rr * 0.34, 4.2 * inv + 1.4, f.color, inv * 0.88);
            }
            KovFxKind::LightningArc => {
                let tx = (f.x2 - cam_x) * S;
                let ty = (f.y2 - 36.0) * S;
                let mut px = fx;
                let mut py = fy;
                for seg in 1..=5 {
                    let st = seg as f32 / 5.0;
                    let nx = fx + (tx - fx) * st;
                    let jit = if seg < 5 { ((seg as f32 * 13.7 + f.age * 60.0).sin()) * 14.0 } else { 0.0 };
                    let ny = fy + (ty - fy) * st + jit;
                    c.line(px, py, nx, ny, 4.2, f.color, inv * 0.92);
                    c.line(px, py, nx, ny, 1.8, [255, 255, 255], inv * 0.95);
                    px = nx;
                    py = ny;
                }
            }
            KovFxKind::FlamePillar => {
                let rr = f.r * S * (0.55 + 0.45 * t);
                c.ellipse(fx, fy - 18.0 * t, rr * 0.46, rr * 0.95, f.color, inv * 0.82);
                c.ellipse(fx, fy - 12.0 * t, rr * 0.24, rr * 0.62, [255, 232, 112], inv * 0.9);
            }
            KovFxKind::DustPuff => {
                c.circle(fx, fy, f.r * S * (0.55 + 0.6 * t), f.color, inv * 0.58);
            }
            KovFxKind::FullscreenFlash => {
                c.rect(0.0, 0.0, KOV_CW as f32, KOV_CH as f32, f.color, inv * 0.30);
                c.ring(fx, fy, f.r * S * (0.3 + 0.9 * t), f.r * S * (0.2 + 0.6 * t), 5.0 * inv + 1.5, [255, 248, 212], inv * 0.85);
            }
        }
    }
}

fn draw_pickup(c: &mut Canvas<'_>, pk: &KovPickup, cam_x: f32, time: f32, gpu_layers: bool) {
    let sx = (pk.x - cam_x) * S;
    let bob = (time * 6.0 + pk.x * 0.04).sin() * 2.5;
    let sy = (pk.y - pk.z) * S + bob;
    c.ellipse(sx, pk.y * S + 2.0, 12.0, 4.0, [0, 0, 0], 0.32);
    if gpu_layers {
        if matches!(pk.kind, KovPickupKind::QiOrb | KovPickupKind::RandomTome) {
            let glow = if pk.kind == KovPickupKind::QiOrb { [255, 224, 72] } else { [96, 198, 255] };
            c.circle(sx, sy - 9.0, 14.0, glow, 0.30);
        }
        return;
    }
    match pk.kind {
        KovPickupKind::SteamedBun => {
            c.circle_ink(sx, sy - 8.0, 8.0, [248, 242, 224], 1.3);
            c.circle(sx, sy - 12.0, 2.5, [224, 96, 88], 0.9);
        }
        KovPickupKind::RoastMeat => {
            c.ellipse(sx, sy - 8.0, 10.0, 7.0, [198, 86, 48], 1.0);
            c.rect(sx + 8.0, sy - 10.0, 6.0, 4.0, [246, 238, 220], 1.0);
        }
        KovPickupKind::QiOrb => {
            c.circle(sx, sy - 9.0, 12.0, [255, 224, 72], 0.38);
            c.circle_ink(sx, sy - 9.0, 7.0, [255, 238, 102], 1.4);
        }
        KovPickupKind::GoldIngot => {
            c.rect_ink(sx - 9.0, sy - 12.0, 18.0, 9.0, [255, 206, 52], 1.4);
        }
        KovPickupKind::RandomTome => {
            c.rect_ink(sx - 8.0, sy - 15.0, 16.0, 14.0, [78, 168, 238], 1.4);
            c.rect(sx - 4.0, sy - 12.0, 8.0, 3.0, [255, 232, 92], 1.0);
        }
    }
}

fn draw_projectile(c: &mut Canvas<'_>, p: &KovProjectile, cam_x: f32, time: f32) {
    let sx = (p.x - cam_x) * S;
    let sy = (p.y - p.z) * S;
    if sx < -40.0 || sx > KOV_CW as f32 + 40.0 { return; }
    let dir = if p.vx >= 0.0 { 1.0 } else { -1.0 };
    match p.kind {
        KovProjKind::Arrow => {
            c.line(sx - dir * 14.0, sy, sx + dir * 12.0, sy, 2.6, [242, 222, 168], 1.0);
            c.circle(sx + dir * 12.0, sy, 2.8, [224, 236, 248], 1.0);
        }
        KovProjKind::FireArrow => {
            c.line(sx - dir * 16.0, sy, sx + dir * 12.0, sy, 3.6, [255, 112, 32], 0.95);
            c.circle(sx + dir * 12.0, sy, 4.8, [255, 232, 112], 0.95);
        }
        KovProjKind::Chakram => {
            let r = 10.0;
            c.ring(sx, sy, r, r, 3.2, [255, 212, 82], 0.95);
            let a = time * 24.0;
            c.line(sx - a.cos() * r, sy - a.sin() * r, sx + a.cos() * r, sy + a.sin() * r, 2.0, [255, 248, 224], 0.9);
        }
        KovProjKind::HalberdBolt => {
            c.circle(sx, sy, 10.0, [255, 76, 38], 0.45);
            c.circle_ink(sx, sy, 6.0, [255, 224, 92], 1.2);
        }
        KovProjKind::SwordWave => {
            c.line(sx - dir * 4.0, sy - 16.0, sx + dir * 8.0, sy, 5.2, p.color, 0.92);
            c.line(sx + dir * 8.0, sy, sx - dir * 4.0, sy + 16.0, 5.2, p.color, 0.92);
            c.line(sx - dir * 2.0, sy - 12.0, sx + dir * 6.0, sy, 2.2, [255, 252, 224], 0.95);
        }
        KovProjKind::ShockWave => {
            c.ellipse(sx, sy + 4.0, 14.0, 7.0, p.color, 0.85);
            c.line(sx - dir * 8.0, sy - 10.0, sx + dir * 8.0, sy + 4.0, 3.2, [255, 244, 178], 0.9);
        }
        KovProjKind::FireBomb => {
            c.circle(sx, sy, 10.0, [255, 86, 32], 0.55);
            c.circle_ink(sx, sy, 6.5, [255, 224, 92], 1.2);
        }
    }
}

fn draw_hero(c: &mut Canvas<'_>, g: &KovGame, cam_x: f32, gpu_layers: bool) {
    let h = &g.hero;
    let sx = (h.x - cam_x) * S + h.hit_jitter * S;
    let sy = h.y * S;
    let by = sy - h.z * S;
    let f = h.facing;
    let (armor, cape) = h.kind.armor_color();
    let alpha = if h.invis_t > 0.0 { 0.45 } else { 1.0 };

    c.ellipse(sx, sy + 2.0, 24.0, 7.0, [0, 0, 0], 0.38);

    // Dash skill afterimages (张辽 追风腿!).
    if h.dash_skill_t > 0.0 {
        for k in 1..=2 {
            let gx = sx - f * (k as f32 * 22.0);
            c.ring(gx, by - 34.0, 16.0, 26.0, 2.0, [96, 208, 255], if gpu_layers { 0.34 / k as f32 } else { 0.5 / k as f32 });
            if !gpu_layers {
                c.ellipse(gx, by - 28.0, 16.0, 24.0, [96, 208, 255], 0.24 / k as f32);
            }
        }
    }
    // Golden Burst Mode super-armor aura (crisp golden rings, transparent center so hero shines through!)
    if h.burst_t > 0.0 {
        let p = 0.78 + 0.22 * (g.time * 14.0).sin().abs();
        if gpu_layers {
            c.circle(sx, by - 40.0, 48.0 * p, [255, 224, 72], 0.11);
        } else {
            c.circle(sx, by - 36.0, 44.0 * p, [255, 224, 72], 0.28);
        }
        c.ring(sx, by - 40.0, 40.0 * p, 42.0 * p, 2.4, [255, 240, 128], 0.62);
        c.ring(sx, sy + 1.0, 38.0 * p, 11.5 * p, 2.8, [255, 232, 92], 0.82);
    }

    let lean = if h.knocked_t > 0.0 { -f * 10.0 } else if h.dash_skill_t > 0.0 { f * 7.0 } else { 0.0 };
    if !gpu_layers {
        // Flowing cape
        let cw = (g.time * 10.0).sin() * 4.0;
        c.line(sx - f * 6.0 + lean, by - 44.0, sx - f * 24.0, by - 14.0 + cw, 11.0, cape, alpha);
        // Body & helm
        let body_col = if h.hit_flash > 0.15 { [255, 240, 198] } else { armor };
        c.rect_ink(sx - 12.0 + lean, by - 46.0, 24.0, 28.0, body_col, 1.8);
        c.rect(sx - 8.0, by - 18.0, 6.0, 16.0, [56, 56, 62], alpha);
        c.rect(sx + 2.0, by - 18.0, 6.0, 16.0, [56, 56, 62], alpha);
        c.circle_ink(sx + lean, by - 55.0, 10.0, [238, 198, 156], 1.6);
        c.rect_ink(sx - 10.0 + lean, by - 64.0, 20.0, 7.0, [242, 198, 62], 1.4);
    }

    // Elemental Sword slash aura!
    let sc = h.sword.color();
    let slash_len = if h.super_t > 0.0 { 72.0 } else if h.skill_t > 0.0 { 58.0 } else if h.atk_t > 0.0 { 48.0 } else { 32.0 };
    if !gpu_layers {
        c.line(sx + f * 8.0 + lean, by - 34.0, sx + f * slash_len, by - 26.0, 6.2, INK, 1.0);
        c.line(sx + f * 8.0 + lean, by - 34.0, sx + f * slash_len, by - 26.0, 3.8, sc, 1.0);
    }
    if h.atk_t > 0.0 || h.skill_t > 0.0 || h.super_t > 0.0 {
        c.circle(sx + f * slash_len * 0.86, by - 34.0, if h.super_t > 0.0 { 26.0 } else { 15.0 }, sc, if gpu_layers { 0.20 } else { 0.36 });
    }
}

fn boss_colors(bk: KovBossKind) -> ([u8; 3], [u8; 3]) {
    match bk {
        KovBossKind::SunJi => ([188, 68, 92], [248, 210, 92]),
        KovBossKind::XiahouYuan => ([68, 92, 152], [255, 118, 48]),
        KovBossKind::CaoZhang => ([178, 132, 48], [228, 72, 46]),
        KovBossKind::LuBu => ([142, 26, 36], [255, 204, 62]),
        KovBossKind::ShaMoKe => ([96, 62, 128], [224, 168, 62]),
        KovBossKind::XuChu => ([112, 82, 62], [218, 72, 46]),
        KovBossKind::CaoCao => ([164, 24, 28], [255, 218, 72]),
    }
}

fn draw_enemy(c: &mut Canvas<'_>, e: &KovEnemy, cam_x: f32, time: f32, gpu_layers: bool) {
    let sx = (e.x - cam_x) * S + e.hit_jitter * S;
    let sy = e.y * S;
    if sx < -80.0 || sx > KOV_CW as f32 + 80.0 { return; }
    let by = sy - e.z * S;
    let f = e.facing;
    let sc = if e.is_boss {
        if e.boss_kind == Some(KovBossKind::XuChu) { 1.48 } else { 1.38 }
    } else if e.kind == KovEnemyKind::HeavyGuard {
        1.16
    } else {
        1.0
    };

    // Motion afterimage on Charge!
    if e.ai_state == KovEnemyAiState::Charge {
        c.ellipse(sx - f * 20.0, by - 30.0 * sc, 18.0 * sc, 26.0 * sc, [255, 112, 56], 0.24);
    }
    // Phase 2 enraged aura
    if e.phase2 {
        let p = 0.76 + 0.24 * (time * 16.0).sin().abs();
        if gpu_layers {
            c.ring(sx, by - 46.0 * sc, 42.0 * p, 46.0 * p, 2.2, [255, 68, 38], 0.42);
        } else {
            c.circle(sx, by - 38.0 * sc, 40.0 * p, [255, 68, 38], 0.26);
        }
    }
    // Spin whirlwind ring
    if e.ai_state == KovEnemyAiState::Spin {
        c.ring(sx, by - 26.0, 38.0, 12.0, 3.5, [255, 212, 72], 0.86);
    }

    c.ellipse(sx, sy + 2.0, 22.0 * sc, 6.5, [0, 0, 0], 0.38);

    if !gpu_layers {
        let (base_col, accent) = if let Some(bk) = e.boss_kind {
            boss_colors(bk)
        } else {
            match e.kind {
                KovEnemyKind::Infantry => ([92, 98, 114], [198, 206, 218]),
                KovEnemyKind::Spearman => ([74, 112, 118], [228, 236, 244]),
                KovEnemyKind::Archer => ([84, 108, 72], [238, 212, 132]),
                KovEnemyKind::HeavyGuard => ([82, 76, 86], [224, 168, 56]),
                KovEnemyKind::Boss => ([152, 34, 42], [255, 204, 62]),
            }
        };
        let body = if e.freeze_t > 0.0 {
            [96, 224, 255]
        } else if e.hit_flash > 0.1 {
            [255, 244, 200]
        } else {
            base_col
        };
        let lean = if e.ai_state == KovEnemyAiState::Windup { -f * 6.0 } else { 0.0 };

        if e.is_boss {
            c.line(sx - f * 8.0, by - 46.0 * sc, sx - f * 28.0, by - 14.0, 12.0, accent, 0.92);
        }
        c.rect_ink(sx - 11.0 * sc + lean, by - 42.0 * sc, 22.0 * sc, 30.0 * sc, body, 1.8);
        c.circle_ink(sx + lean, by - 52.0 * sc, 9.5 * sc, [232, 192, 150], 1.6);

        match (e.boss_kind, e.kind) {
            (Some(KovBossKind::LuBu), _) => {
                c.line(sx + lean, by - 62.0 * sc, sx - 20.0, by - 88.0 * sc, 3.2, [255, 204, 62], 1.0);
                c.line(sx + lean, by - 62.0 * sc, sx + 20.0, by - 88.0 * sc, 3.2, [255, 72, 48], 1.0);
                c.line(sx + f * 6.0, by - 22.0 * sc, sx + f * 52.0, by - 44.0 * sc, 3.4, [242, 232, 188], 1.0);
            }
            (Some(KovBossKind::ShaMoKe), _) => {
                c.line(sx + f * 6.0, by - 26.0 * sc, sx + f * 36.0, by - 36.0 * sc, 3.5, [92, 72, 54], 1.0);
                c.circle_ink(sx + f * 38.0, by - 38.0 * sc, 9.0, [142, 138, 148], 1.5);
            }
            (Some(_), _) => {
                c.line(sx + lean, by - 62.0 * sc, sx - 14.0, by - 80.0 * sc, 2.8, accent, 1.0);
                c.line(sx + lean, by - 62.0 * sc, sx + 14.0, by - 80.0 * sc, 2.8, accent, 1.0);
                c.line(sx + f * 8.0, by - 28.0 * sc, sx + f * 44.0, by - 34.0 * sc, 3.5, accent, 1.0);
            }
            (None, KovEnemyKind::Spearman) => {
                c.line(sx - f * 6.0, by - 26.0, sx + f * 42.0, by - 26.0, 2.8, [224, 232, 240], 1.0);
            }
            (None, KovEnemyKind::Archer) => {
                c.ring(sx + f * 12.0, by - 28.0, 6.0, 14.0, 2.4, [218, 178, 92], 1.0);
            }
            (None, KovEnemyKind::HeavyGuard) => {
                c.rect_ink(sx + f * 8.0, by - 38.0, 10.0, 24.0, accent, 1.4);
            }
            _ => {
                c.line(sx + f * 8.0, by - 26.0, sx + f * 26.0, by - 32.0, 3.0, [214, 222, 232], 1.0);
            }
        }
    }

    // Windup telegraph: crimson-gold glint + floating warning mark!
    if e.ai_state == KovEnemyAiState::Windup {
        let p = 0.72 + 0.28 * (time * 28.0).sin().abs();
        let warn_y = by - (if gpu_layers { 76.0 } else { 76.0 }) * sc;
        c.star(sx + f * 20.0, by - 38.0 * sc, 16.0 * p, [255, 86, 48], 0.92);
        c.rect_ink(sx - 5.0, warn_y, 10.0, 12.0, [255, 214, 62], 1.4);
        c.rect(sx - 1.5, warn_y + 2.0, 3.0, 6.0, [196, 28, 22], 1.0);
    }

    if e.burn_t > 0.0 {
        c.circle(sx + f * 6.0, by - 30.0 + (time * 16.0).sin() * 4.0, 9.5, [255, 112, 32], if gpu_layers { 0.34 } else { 0.68 });
    }
    if e.shock_t > 0.0 {
        c.line(sx - 14.0, by - 54.0, sx + 14.0, by - 16.0, 3.0, [255, 244, 72], 0.9);
    }
}

/// Balanced 352×360 showcase matching right 45% panel with zero squash!
#[allow(dead_code)]
pub fn render_title_showcase(buf: &mut [u8], hero: KovHeroKind, time: f32) {
    let mut c = Canvas::with_size(buf, KOV_TITLE_CW as i32, KOV_TITLE_CH as i32);
    c.sky([68, 18, 24], [224, 118, 42]);
    // Distant silhouetted mountains & war banner
    c.ellipse(76.0, 268.0, 128.0, 88.0, [48, 22, 24], 0.85);
    c.ellipse(276.0, 268.0, 134.0, 96.0, [38, 18, 22], 0.9);
    c.rect(54.0, 108.0, 4.0, 160.0, [42, 28, 22], 1.0);
    c.rect_ink(58.0, 112.0, 32.0, 62.0, [186, 36, 32], 1.4);
    c.rect(64.0, 126.0, 20.0, 6.0, [248, 204, 72], 0.95);
    // Cobblestone ground
    c.rect(0.0, 268.0, KOV_TITLE_CW as f32, 92.0, [86, 68, 52], 1.0);
    c.rect(0.0, 268.0, KOV_TITLE_CW as f32, 3.0, [242, 198, 72], 0.7);
    for col in 0..8 {
        let sx = col as f32 * 48.0;
        c.rect(sx + 4.0, 282.0, 38.0, 14.0, [108, 86, 66], 0.55);
        c.rect(sx + 20.0, 306.0, 38.0, 14.0, [72, 56, 44], 0.55);
    }
    let (armor, cape) = hero.armor_color();
    let p = 0.82 + 0.18 * (time * 4.0).sin().abs();
    let cx = 188.0;
    let cy = 192.0;
    // Glowing golden & ice dual Qi halo (crisp circle, zero stretch!)
    c.circle(cx, cy, 86.0 * p, [255, 198, 52], 0.28);
    c.circle(cx, cy, 58.0 * p, [96, 224, 255], 0.30);
    // Flowing cape
    let flutter = (time * 5.0).sin() * 8.0;
    c.line(cx - 24.0, cy - 6.0, cx - 78.0, cy + 72.0 + flutter, 22.0, cape, 1.0);
    // Shadow
    c.ellipse(cx, 272.0, 36.0, 9.0, [20, 14, 12], 0.5);
    // Legs / boots
    c.rect_ink(cx - 18.0, cy + 44.0, 14.0, 28.0, [48, 38, 34], 1.6);
    c.rect_ink(cx + 6.0, cy + 44.0, 14.0, 28.0, [48, 38, 34], 1.6);
    // Armor torso & golden shoulder guards
    c.rect_ink(cx - 28.0, cy - 22.0, 56.0, 68.0, armor, 2.2);
    c.rect_ink(cx - 38.0, cy - 22.0, 16.0, 18.0, [242, 198, 62], 1.6);
    c.rect_ink(cx + 22.0, cy - 22.0, 16.0, 18.0, [242, 198, 62], 1.6);
    c.rect(cx - 28.0, cy + 20.0, 56.0, 10.0, [242, 198, 62], 0.92);
    // Head & gold crown
    c.circle_ink(cx, cy - 48.0, 22.0, [242, 202, 160], 2.0);
    c.rect_ink(cx - 21.0, cy - 70.0, 42.0, 13.0, [242, 198, 62], 1.6);
    // Eyes
    c.rect(cx - 8.0, cy - 50.0, 4.0, 4.0, INK, 1.0);
    c.rect(cx + 6.0, cy - 50.0, 4.0, 4.0, INK, 1.0);
    // Blazing divine sword diagonal slash!
    c.line(cx + 24.0, cy + 6.0, cx + 108.0, cy - 66.0, 13.0, [255, 112, 36], 0.55);
    c.line(cx + 24.0, cy + 6.0, cx + 108.0, cy - 66.0, 7.5, [255, 142, 42], 1.0);
    c.line(cx + 24.0, cy + 6.0, cx + 108.0, cy - 66.0, 3.6, [255, 248, 206], 1.0);
}
