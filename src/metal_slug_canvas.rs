//! 《合金弹头 · 铁血街机重制》高清描边手绘风格 2D RGBA 画布渲染器（784×360 等比映射 1568×720）。

use crate::metal_slug_game::{
    MetalSlugGame, MsBulletOwner, MsEnemyEnt, MsPowState, MsSlugTank,
};
use crate::metal_slug_levels::{
    MsBossKind, MsEnemyKind, MsPickupKind, MsPropKind, MsWeapon, MS_DESIGN_W, MS_GROUND_Y,
};

pub const MS_CW: u32 = 784;
pub const MS_CH: u32 = 360;
pub const MS_TITLE_CW: u32 = 408;
pub const MS_TITLE_CH: u32 = 360;
const S: f32 = 0.5; // 1568x720 -> 784x360

const INK: [u8; 3] = [28, 22, 18];

struct Canvas<'a> {
    buf: &'a mut [u8],
    w: i32,
    h: i32,
}

impl<'a> Canvas<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        Self::with_size(buf, MS_CW as i32, MS_CH as i32)
    }

    fn with_size(buf: &'a mut [u8], w: i32, h: i32) -> Self {
        Self { buf, w, h }
    }

    #[inline]
    fn blend_px(&mut self, x: i32, y: i32, rgb: [u8; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.004 {
            return;
        }
        let idx = ((y * self.w + x) * 4) as usize;
        if a >= 0.996 {
            self.buf[idx] = rgb[0];
            self.buf[idx + 1] = rgb[1];
            self.buf[idx + 2] = rgb[2];
            self.buf[idx + 3] = 255;
        } else {
            let inv = 1.0 - a;
            self.buf[idx] = (self.buf[idx] as f32 * inv + rgb[0] as f32 * a) as u8;
            self.buf[idx + 1] = (self.buf[idx + 1] as f32 * inv + rgb[1] as f32 * a) as u8;
            self.buf[idx + 2] = (self.buf[idx + 2] as f32 * inv + rgb[2] as f32 * a) as u8;
            self.buf[idx + 3] = 255;
        }
    }

    fn fill_grad_sky(&mut self, top: [u8; 3], bot: [u8; 3]) {
        for y in 0..self.h {
            let t = y as f32 / (self.h.max(1) as f32);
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

    fn fill_rect(&mut self, x: f32, y: f32, w: f32, h: f32, rgb: [u8; 3], a: f32) {
        let x0 = x.floor().max(0.0) as i32;
        let y0 = y.floor().max(0.0) as i32;
        let x1 = (x + w).ceil().min(self.w as f32) as i32;
        let y1 = (y + h).ceil().min(self.h as f32) as i32;
        for py in y0..y1 {
            for px in x0..x1 {
                self.blend_px(px, py, rgb, a);
            }
        }
    }

    fn rect_ink(&mut self, x: f32, y: f32, w: f32, h: f32, fill: [u8; 3], border: f32) {
        self.fill_rect(x - border, y - border, w + border * 2.0, h + border * 2.0, INK, 1.0);
        self.fill_rect(x, y, w, h, fill, 1.0);
    }

    fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, rgb: [u8; 3], a: f32) {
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
                    self.blend_px(px, py, rgb, a);
                }
            }
        }
    }

    fn circle_ink(&mut self, cx: f32, cy: f32, r: f32, fill: [u8; 3], border: f32) {
        self.fill_circle(cx, cy, r + border, INK, 1.0);
        self.fill_circle(cx, cy, r, fill, 1.0);
    }

    fn fill_ellipse(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, rgb: [u8; 3], a: f32) {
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
                    self.blend_px(px, py, rgb, a);
                }
            }
        }
    }

    fn draw_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, rgb: [u8; 3], a: f32) {
        let dist = (x1 - x0).hypot(y1 - y0).max(1.0);
        let steps = (dist * 1.2).ceil() as i32;
        let r = thick * 0.5;
        for i in 0..=steps {
            let t = i as f32 / steps.max(1) as f32;
            let px = x0 + (x1 - x0) * t;
            let py = y0 + (y1 - y0) * t;
            self.fill_circle(px, py, r, rgb, a);
        }
    }

    fn draw_bitmap_text(&mut self, text: &str, x: f32, y: f32, rgb: [u8; 3]) {
        // Tiny crisp 3x5 glyph renderer for IN ^ badge on SV-001
        let mut cx = x;
        for ch in text.chars() {
            let rows: [u8; 5] = match ch {
                'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
                'N' => [0b101, 0b111, 0b111, 0b101, 0b101],
                '^' => [0b010, 0b111, 0b010, 0b010, 0b010],
                _ => [0, 0, 0, 0, 0],
            };
            for (ry, bits) in rows.iter().enumerate() {
                for rx in 0..3 {
                    if (bits >> (2 - rx)) & 1 == 1 {
                        self.fill_rect(cx + rx as f32 * 2.0 - 1.0, y + ry as f32 * 2.0 - 1.0, 4.0, 4.0, INK, 1.0);
                    }
                }
            }
            for (ry, bits) in rows.iter().enumerate() {
                for rx in 0..3 {
                    if (bits >> (2 - rx)) & 1 == 1 {
                        self.fill_rect(cx + rx as f32 * 2.0, y + ry as f32 * 2.0, 2.0, 2.0, rgb, 1.0);
                    }
                }
            }
            cx += 9.0;
        }
    }
}

pub fn render_metal_slug_canvas(g: &MetalSlugGame, buf: &mut [u8]) {
    let mut c = Canvas::new(buf);
    let pal = g.def.palette;
    let cam_x = g.cam_x;
    let shake_x = 0.0_f32;
    let shake_y = 0.0_f32;
    let boss_zone = g.is_boss_zone();

    // 1. Sky gradient (sunset dramatic glow during Boss!)
    if boss_zone {
        c.fill_grad_sky([194, 86, 36], [248, 178, 76]);
    } else {
        c.fill_grad_sky(pal.sky_top, pal.sky_bot);
    }

    // Warm sun & clouds
    let sun_x = if boss_zone { 250.0 } else { 580.0 };
    let sun_y = if boss_zone { 128.0 } else { 90.0 };
    c.fill_circle(sun_x, sun_y, 38.0, [255, 240, 172], 0.45);
    c.fill_circle(sun_x, sun_y, 24.0, [255, 248, 206], 0.85);
    for i in 0..5 {
        let cx = ((i as f32 * 190.0 - cam_x * 0.08) % 950.0 + 950.0) % 950.0 - 80.0;
        let cy = 44.0 + (i % 3) as f32 * 22.0;
        let col = if boss_zone { [248, 186, 118] } else { [252, 248, 232] };
        c.fill_ellipse(cx, cy, 42.0, 12.0, col, 0.55);
        c.fill_ellipse(cx + 24.0, cy - 6.0, 26.0, 10.0, col, 0.55);
    }

    // 2. Parallax mountains, waterfall & ruins
    for i in 0..10 {
        let bx = ((i as f32 * 130.0 - cam_x * 0.14) % 1300.0 + 1300.0) % 1300.0 - 120.0;
        let mh = 95.0 + ((i * 37) % 58) as f32;
        let mcol = if boss_zone { [146, 68, 42] } else { pal.far_mtn };
        c.fill_ellipse(bx + 70.0, MS_GROUND_Y * S - 20.0, 96.0, mh, mcol, 1.0);
    }
    if g.mission_idx == 0 && !boss_zone {
        // Waterfall behind jungle ruins!
        let wf_x = ((680.0 - cam_x * 0.25) % 1000.0 + 1000.0) % 1000.0 - 100.0;
        c.fill_rect(wf_x, 82.0, 48.0, 200.0, [154, 214, 232], 0.65);
        c.fill_rect(wf_x + 12.0, 82.0, 14.0, 200.0, [238, 250, 255], 0.72);
    }
    for i in 0..12 {
        let rx = ((i as f32 * 112.0 - cam_x * 0.30) % 1344.0 + 1344.0) % 1344.0 - 80.0;
        let rh = 64.0 + ((i * 23) % 44) as f32;
        let rcol = if boss_zone { [92, 48, 36] } else { pal.mid_bg };
        c.fill_rect(rx, MS_GROUND_Y * S - rh, 56.0, rh, rcol, 1.0);
        c.fill_rect(rx + 6.0, MS_GROUND_Y * S - rh - 10.0, 44.0, 12.0, rcol, 1.0);
    }

    // Palm / Pine trees or suspension bridge cables
    if boss_zone {
        // Burning canyon suspension bridge silhouettes behind
        c.draw_line(0.0, 118.0, 380.0, 240.0, 3.0, [58, 38, 28], 0.9);
        c.draw_line(784.0, 122.0, 460.0, 240.0, 3.0, [58, 38, 28], 0.9);
        for px in (40..780).step_by(62) {
            c.fill_rect(px as f32, 180.0, 3.0, 100.0, [68, 44, 34], 0.75);
        }
    }

    // 3. Ground road & elevated OneWay platforms
    let gy = MS_GROUND_Y * S + shake_y;
    for p in &g.def.platforms {
        let sx = (p.x - cam_x) * S + shake_x;
        let sy = p.y * S + shake_y;
        let sw = p.w * S;
        let sh = p.h * S;
        if sx + sw < -10.0 || sx > MS_CW as f32 + 10.0 {
            continue;
        }
        if p.one_way {
            c.rect_ink(sx, sy, sw, sh.min(12.0), [146, 108, 66], 1.5);
            // Support pillars
            for px in [sx + 10.0, sx + sw - 16.0] {
                c.fill_rect(px, sy + 11.0, 6.0, (gy - sy - 11.0).max(0.0), [88, 64, 42], 0.85);
            }
        } else {
            c.fill_rect(sx, sy - 2.0, sw, 4.0, INK, 1.0);
            c.fill_rect(sx, sy, sw, 14.0, pal.ground_top, 1.0);
            c.fill_rect(sx, sy + 14.0, sw, sh, pal.ground_rock, 1.0);
            // Chunky stone road blocks
            let start_b = ((cam_x / 64.0).floor() as i32) * 64;
            for wx in (start_b..(cam_x + MS_DESIGN_W + 64.0) as i32).step_by(64) {
                let bx = (wx as f32 - cam_x) * S + shake_x;
                c.fill_rect(bx, sy + 2.0, 28.0, 8.0, [212, 194, 148], 0.45);
                c.fill_rect(bx + 16.0, sy + 20.0, 38.0, 18.0, [92, 74, 48], 0.55);
                c.fill_rect(bx + 2.0, sy + 44.0, 48.0, 20.0, [74, 58, 38], 0.55);
            }
        }
    }

    // 4. Destructible Props (Wooden Watchtower, Sandbag Bunker, Ammo Crate)
    for p in &g.props {
        if !p.alive {
            continue;
        }
        let sx = (p.x - cam_x) * S + shake_x;
        let sy = p.y * S + shake_y;
        if sx < -80.0 || sx > MS_CW as f32 + 80.0 {
            continue;
        }
        let flash = p.hit_flash > 0.1;
        match p.kind {
            MsPropKind::Watchtower => {
                let wood = if flash { [255, 240, 200] } else { [146, 98, 52] };
                let dark = [98, 62, 32];
                // Legs & X-bracing
                c.draw_line(sx - 22.0, sy, sx - 16.0, sy - 64.0, 5.0, INK, 1.0);
                c.draw_line(sx + 22.0, sy, sx + 16.0, sy - 64.0, 5.0, INK, 1.0);
                c.draw_line(sx - 22.0, sy, sx - 16.0, sy - 64.0, 3.0, wood, 1.0);
                c.draw_line(sx + 22.0, sy, sx + 16.0, sy - 64.0, 3.0, wood, 1.0);
                c.draw_line(sx - 18.0, sy - 8.0, sx + 18.0, sy - 46.0, 3.0, dark, 1.0);
                c.draw_line(sx + 18.0, sy - 8.0, sx - 18.0, sy - 46.0, 3.0, dark, 1.0);
                // Cabin + roof
                c.rect_ink(sx - 24.0, sy - 76.0, 48.0, 22.0, wood, 1.8);
                c.fill_rect(sx - 12.0, sy - 71.0, 24.0, 9.0, [48, 36, 24], 1.0);
                c.rect_ink(sx - 28.0, sy - 86.0, 56.0, 10.0, dark, 1.8);
            }
            MsPropKind::SandbagBunker => {
                let bag = if flash { [255, 242, 200] } else { [192, 174, 132] };
                for row in 0..2 {
                    for col in -1..=1 {
                        let ox = col as f32 * 14.0 + if row == 1 { 4.0 } else { 0.0 };
                        let oy = row as f32 * 9.0;
                        c.fill_ellipse(sx + ox, sy - 6.0 - oy, 10.0, 6.0, INK, 1.0);
                        c.fill_ellipse(sx + ox, sy - 6.0 - oy, 8.2, 4.4, bag, 1.0);
                    }
                }
            }
            MsPropKind::AmmoCrate => {
                let box_c = if flash { [255, 246, 210] } else { [152, 162, 172] };
                c.rect_ink(sx - 15.0, sy - 28.0, 30.0, 28.0, box_c, 1.8);
                c.fill_rect(sx - 11.0, sy - 24.0, 22.0, 20.0, [96, 108, 122], 1.0);
                c.fill_rect(sx - 6.0, sy - 19.0, 12.0, 10.0, [252, 208, 68], 1.0);
            }
        }
    }

    // 5. White-bearded POWs
    for pow in &g.pows {
        if pow.state == MsPowState::Gone {
            continue;
        }
        let sx = (pow.x - cam_x) * S + shake_x;
        let sy = pow.y * S + shake_y;
        if sx < -40.0 || sx > MS_CW as f32 + 40.0 {
            continue;
        }
        c.fill_ellipse(sx, sy + 1.0, 11.0, 3.5, [0, 0, 0], 0.35);
        // Legs / torn tan shorts
        c.rect_ink(sx - 7.0, sy - 14.0, 14.0, 10.0, [196, 168, 116], 1.4);
        c.rect_ink(sx - 6.0, sy - 28.0, 12.0, 14.0, [238, 198, 152], 1.4);
        // Iconic white beard + head
        c.circle_ink(sx, sy - 35.0, 8.0, [238, 198, 152], 1.4);
        c.fill_ellipse(sx + 2.0, sy - 28.0, 7.0, 8.0, [246, 244, 236], 1.0);
        if pow.state == MsPowState::Tied {
            // Yellow ropes!
            c.draw_line(sx - 9.0, sy - 22.0, sx + 9.0, sy - 22.0, 3.0, [224, 184, 72], 1.0);
            c.draw_line(sx - 9.0, sy - 17.0, sx + 9.0, sy - 17.0, 3.0, [224, 184, 72], 1.0);
        } else if pow.state == MsPowState::FreedSalute {
            // Happy salute arm!
            c.draw_line(sx + 5.0, sy - 24.0, sx + 10.0, sy - 38.0, 4.0, [238, 198, 152], 1.0);
        }
    }

    // 6. Glowing Weapon / Supply Pickups
    for pk in &g.pickups {
        let sx = (pk.x - cam_x) * S + shake_x;
        let bob = (g.time * 6.0 + pk.age * 4.0).sin() * 2.5;
        let sy = pk.y * S + shake_y - 12.0 + bob;
        let col = match pk.kind {
            MsPickupKind::HeavyMachineGun => [252, 188, 52],
            MsPickupKind::Shotgun => [248, 108, 62],
            MsPickupKind::RocketLauncher => [118, 212, 92],
            MsPickupKind::FlameShot => [255, 86, 42],
            MsPickupKind::BombBox => [102, 186, 238],
            MsPickupKind::SlugRepair => [98, 238, 192],
            MsPickupKind::Treasure => [255, 224, 78],
        };
        c.fill_circle(sx, sy, 14.0, col, 0.25);
        c.rect_ink(sx - 10.0, sy - 10.0, 20.0, 20.0, [224, 230, 238], 1.6);
        c.fill_rect(sx - 7.0, sy - 7.0, 14.0, 14.0, col, 1.0);
    }

    // 7. Boss (massive riveted multi-turret mechanical fortress!)
    if g.boss.active && !g.boss.dead {
        draw_boss(&mut c, g, cam_x, shake_x, shake_y);
    }

    // 8. Enemies (Rebels, Shield Troopers, Rebel Tanks, Choppers)
    for e in &g.enemies {
        if !e.alive {
            continue;
        }
        draw_enemy(&mut c, e, cam_x, shake_x, shake_y, g.time);
    }

    // 9. SV-001 Metal Slug Mini-Tank
    if g.slug.exists && g.slug.alive {
        draw_sv001(&mut c, &g.slug, cam_x, shake_x, shake_y, g.can_board_slug(), g.time);
    }

    // 10. Hero Commando (on foot when not boarded!)
    if !g.hero.in_slug {
        draw_hero(&mut c, g, cam_x, shake_x, shake_y);
    }

    // 11. Bullets & Tracers
    for b in &g.bullets {
        let sx = (b.x - cam_x) * S + shake_x;
        let sy = b.y * S + shake_y;
        if b.owner == MsBulletOwner::Enemy {
            c.circle_ink(sx, sy, 4.5, [255, 86, 72], 1.2);
            c.fill_circle(sx, sy, 2.2, [255, 240, 200], 1.0);
            continue;
        }
        match b.weapon {
            MsWeapon::Shotgun => {
                c.fill_circle(sx, sy, 10.0, [255, 168, 52], 0.85);
                c.fill_circle(sx, sy, 5.5, [255, 246, 200], 0.95);
            }
            MsWeapon::FlameShot => {
                c.fill_circle(sx, sy, 11.0, [248, 92, 32], 0.85);
                c.fill_circle(sx, sy, 6.0, [255, 224, 96], 0.92);
            }
            MsWeapon::RocketLauncher => {
                c.fill_circle(sx - 8.0, sy, 5.0, [240, 232, 212], 0.72);
                c.rect_ink(sx - 8.0, sy - 3.5, 16.0, 7.0, [224, 72, 48], 1.2);
            }
            _ => {
                let dx = b.vx * 0.008;
                let dy = b.vy * 0.008;
                c.draw_line(sx - dx, sy - dy, sx + dx * 0.4, sy + dy * 0.4, 4.2, [255, 178, 52], 0.92);
                c.draw_line(sx - dx * 0.6, sy - dy * 0.6, sx + dx * 0.4, sy + dy * 0.4, 2.0, [255, 252, 224], 1.0);
            }
        }
    }

    // 12. Parabolic Grenades & SV-001 Main Cannon Shells
    for gr in &g.grenades {
        let sx = (gr.x - cam_x) * S + shake_x;
        let sy = gr.y * S + shake_y;
        if gr.is_cannon_shell {
            c.fill_circle(sx - 12.0, sy, 8.0, [255, 148, 42], 0.82);
            c.fill_ellipse(sx, sy, 12.0, 5.5, INK, 1.0);
            c.fill_ellipse(sx, sy, 10.0, 3.8, [255, 228, 128], 1.0);
        } else if gr.from_player {
            c.circle_ink(sx, sy, 5.2, [84, 124, 62], 1.4);
            c.fill_rect(sx - 2.0, sy - 7.0, 4.0, 3.0, [218, 186, 86], 1.0);
        } else {
            c.circle_ink(sx, sy, 5.5, [196, 62, 48], 1.4);
        }
    }

    // 13. Shell Casings & Debris Planks
    for sh in &g.shells {
        let sx = (sh.x - cam_x) * S + shake_x;
        let sy = sh.y * S + shake_y;
        c.fill_rect(sx - 2.0, sy - 1.0, 4.0, 2.0, [248, 212, 86], 1.0);
    }
    for d in &g.debris {
        let sx = (d.x - cam_x) * S + shake_x;
        let sy = d.y * S + shake_y;
        let ca = d.angle.cos();
        let sa = d.angle.sin();
        let hw = d.w * S * 0.5;
        c.draw_line(sx - ca * hw, sy - sa * hw, sx + ca * hw, sy + sa * hw, 4.0, d.color, 1.0);
    }

    // 14. Comic Mushroom Explosions
    for fx in &g.explosions {
        let t = (fx.age / fx.max_age).clamp(0.0, 1.0);
        let r = fx.radius * S * (0.45 + 0.72 * t.sqrt());
        let a = (1.0 - t * t).clamp(0.0, 1.0);
        let sx = (fx.x - cam_x) * S + shake_x;
        let sy = fx.y * S + shake_y;
        if fx.kind == 1 {
            c.fill_circle(sx, sy, r, [255, 214, 96], a);
            c.fill_circle(sx, sy, r * 0.55, [255, 252, 232], a);
        } else {
            c.fill_circle(sx, sy, r, [224, 78, 32], a * 0.92);
            c.fill_circle(sx - r * 0.25, sy - r * 0.2, r * 0.72, [255, 168, 48], a);
            c.fill_circle(sx + r * 0.15, sy - r * 0.15, r * 0.48, [255, 242, 164], a);
        }
    }
}

fn draw_sv001(c: &mut Canvas<'_>, slug: &MsSlugTank, cam_x: f32, sx_off: f32, sy_off: f32, show_in: bool, time: f32) {
    let sx = (slug.x - cam_x) * S + sx_off;
    let sy = slug.y * S + sy_off;
    if sx < -90.0 || sx > MS_CW as f32 + 90.0 {
        return;
    }
    let f = slug.facing;
    let flash = slug.hit_flash > 0.15;
    let body = if flash {
        [255, 240, 200]
    } else if slug.armor == 1 && (time * 12.0).sin() > 0.0 {
        [224, 112, 82]
    } else {
        [142, 158, 118]
    };
    let dark = [84, 96, 72];
    // Shadow
    c.fill_ellipse(sx, sy + 2.0, 34.0, 6.0, [0, 0, 0], 0.35);
    // Chunky treads
    c.rect_ink(sx - 30.0, sy - 18.0, 60.0, 17.0, [68, 72, 68], 2.0);
    for i in 0..4 {
        let wx = sx - 20.0 + i as f32 * 13.5 + ((slug.tread_phase.sin()) * 1.5);
        c.circle_ink(wx, sy - 9.5, 5.5, [122, 128, 116], 1.2);
    }
    // Bulbous olive hull & turret
    c.fill_ellipse(sx, sy - 28.0, 26.0, 16.0, INK, 1.0);
    c.fill_ellipse(sx, sy - 28.0, 24.0, 14.0, body, 1.0);
    c.fill_ellipse(sx - f * 2.0, sy - 41.0, 18.0, 13.0, INK, 1.0);
    c.fill_ellipse(sx - f * 2.0, sy - 41.0, 16.0, 11.0, body, 1.0);
    // Headlight & exhaust
    c.circle_ink(sx + f * 20.0, sy - 24.0, 4.5, [255, 240, 142], 1.2);
    c.rect_ink(sx - f * 26.0, sy - 46.0, 6.0, 16.0, dark, 1.4);
    // Stubby main cannon barrel
    let rec = slug.cannon_recoil * S;
    c.rect_ink(
        if f > 0.0 { sx + 10.0 - rec } else { sx - 32.0 + rec },
        sy - 40.0,
        22.0,
        9.0,
        [102, 114, 92],
        1.6,
    );
    // Top-mounted Vulcan turret (with commando head peeking if boarded!)
    if slug.boarded {
        c.circle_ink(sx - f * 2.0, sy - 54.0, 6.5, [238, 198, 152], 1.3);
        c.fill_rect(sx - f * 8.0, sy - 58.0, 12.0, 3.0, [224, 52, 42], 1.0);
    }
    let va = slug.vulcan_angle;
    c.draw_line(
        sx + f * 6.0,
        sy - 51.0,
        sx + f * 6.0 + va.cos() * 18.0,
        sy - 51.0 + va.sin() * 18.0,
        5.0,
        INK,
        1.0,
    );
    c.draw_line(
        sx + f * 6.0,
        sy - 51.0,
        sx + f * 6.0 + va.cos() * 18.0,
        sy - 51.0 + va.sin() * 18.0,
        2.8,
        [218, 224, 212],
        1.0,
    );
    if show_in {
        let bob = (time * 6.0).sin() * 3.0;
        c.draw_bitmap_text("IN^", sx - 12.0, sy - 74.0 + bob, [255, 228, 72]);
    }
}

fn draw_hero(c: &mut Canvas<'_>, g: &MetalSlugGame, cam_x: f32, sx_off: f32, sy_off: f32) {
    let h = &g.hero;
    let sx = (h.x - cam_x) * S + sx_off;
    let sy = h.y * S + sy_off;
    let f = h.facing;
    let flash = h.hit_flash > 0.1 || (h.invuln_t > 0.0 && (g.time * 18.0).sin() > 0.5);
    let vest = if flash { [255, 244, 198] } else { [186, 162, 102] };
    let shirt = [242, 238, 226];
    let pants = [118, 128, 92];
    let skin = [238, 194, 148];

    c.fill_ellipse(sx, sy + 1.0, 12.0, 3.5, [0, 0, 0], 0.35);
    let stride = if h.vx.abs() > 18.0 && h.grounded { h.run_phase.sin() * 7.0 } else { 0.0 };
    let cy = if h.crouching { sy - 14.0 } else { sy - 22.0 };

    // Legs
    c.draw_line(sx - 3.0, cy + 4.0, sx - stride - 3.0, sy - 2.0, 7.0, INK, 1.0);
    c.draw_line(sx - 3.0, cy + 4.0, sx - stride - 3.0, sy - 2.0, 4.5, pants, 1.0);
    c.draw_line(sx + 3.0, cy + 4.0, sx + stride + 3.0, sy - 2.0, 7.0, INK, 1.0);
    c.draw_line(sx + 3.0, cy + 4.0, sx + stride + 3.0, sy - 2.0, 4.5, pants, 1.0);

    // Torso (khaki vest over white tee)
    c.rect_ink(sx - 8.5, cy - 14.0, 17.0, 18.0, shirt, 1.6);
    c.rect_ink(sx - 8.0, cy - 14.0, 16.0, 14.0, vest, 1.2);
    // Head + iconic red headband + fluttering tails
    c.circle_ink(sx, cy - 22.0, 8.2, skin, 1.6);
    c.fill_rect(sx - 8.0, cy - 29.0, 16.0, 5.0, [218, 168, 62], 1.0); // spiky blonde hair
    c.fill_rect(sx - 8.5, cy - 25.0, 17.0, 3.5, [226, 48, 38], 1.0); // red headband
    let tail_w = (g.time * 14.0).sin() * 3.0;
    c.draw_line(sx - f * 8.0, cy - 24.0, sx - f * 20.0, cy - 21.0 + tail_w, 3.5, [226, 48, 38], 1.0);

    // Weapon along aim direction
    let gx = sx + h.aim_x * 20.0;
    let gy = cy - 6.0 + h.aim_y * 20.0;
    c.draw_line(sx, cy - 6.0, gx, gy, 6.5, INK, 1.0);
    c.draw_line(sx, cy - 6.0, gx, gy, 3.6, [82, 88, 96], 1.0);
    if h.muzzle_t > 0.01 {
        c.fill_circle(gx + h.aim_x * 4.0, gy + h.aim_y * 4.0, 8.5, [255, 168, 48], 0.92);
        c.fill_circle(gx + h.aim_x * 4.0, gy + h.aim_y * 4.0, 4.5, [255, 252, 224], 1.0);
    }

    // Gleaming knife slash arc!
    if h.knife_t > 0.01 {
        c.draw_line(sx + f * 8.0, cy - 18.0, sx + f * 30.0, cy - 6.0, 6.0, [196, 242, 255], 0.92);
        c.draw_line(sx + f * 30.0, cy - 6.0, sx + f * 14.0, cy + 10.0, 5.0, [255, 255, 255], 0.95);
    }
}

fn draw_enemy(c: &mut Canvas<'_>, e: &MsEnemyEnt, cam_x: f32, sx_off: f32, sy_off: f32, time: f32) {
    let sx = (e.x - cam_x) * S + sx_off;
    let sy = e.y * S + sy_off;
    if sx < -80.0 || sx > MS_CW as f32 + 80.0 {
        return;
    }
    let f = e.facing;
    let flash = e.hit_flash > 0.1;
    match e.kind {
        MsEnemyKind::RebelTank => {
            let body = if flash { [255, 240, 200] } else { [92, 108, 86] };
            c.rect_ink(sx - 26.0, sy - 14.0, 52.0, 14.0, [52, 54, 52], 1.8);
            c.rect_ink(sx - 22.0, sy - 32.0, 44.0, 20.0, body, 1.8);
            c.rect_ink(sx + f * 14.0 - if f > 0.0 { 0.0 } else { 24.0 }, sy - 27.0, 24.0, 7.0, [72, 82, 70], 1.5);
        }
        MsEnemyKind::Chopper => {
            let body = if flash { [255, 240, 200] } else { [96, 114, 92] };
            c.fill_ellipse(sx, sy, 28.0, 13.0, INK, 1.0);
            c.fill_ellipse(sx, sy, 26.0, 11.0, body, 1.0);
            c.fill_rect(sx - 8.0, sy - 19.0, 16.0, 4.0, [212, 218, 224], 1.0);
            let rw = 36.0 * (time * 32.0).sin().abs().max(0.25);
            c.draw_line(sx - rw, sy - 20.0, sx + rw, sy - 20.0, 3.0, INK, 0.9);
        }
        _ => {
            let hop = if e.panic_t > 0.0 { -(e.panic_t * 14.0).sin().abs() * 14.0 } else { 0.0 };
            let suit = if flash { [255, 240, 200] } else { [82, 128, 72] };
            c.fill_ellipse(sx, sy + 1.0, 10.0, 3.0, [0, 0, 0], 0.32);
            c.rect_ink(sx - 7.0, sy - 26.0 + hop, 14.0, 24.0, suit, 1.5);
            c.circle_ink(sx, sy - 33.0 + hop, 7.5, [238, 198, 152], 1.4);
            // Iconic green rebel helmet!
            c.fill_ellipse(sx, sy - 37.0 + hop, 9.0, 5.5, [62, 104, 54], 1.0);
            if e.panic_t > 0.0 {
                // Raised panicking arms!
                c.draw_line(sx - 6.0, sy - 20.0 + hop, sx - 13.0, sy - 36.0 + hop, 3.5, suit, 1.0);
                c.draw_line(sx + 6.0, sy - 20.0 + hop, sx + 13.0, sy - 36.0 + hop, 3.5, suit, 1.0);
            } else {
                c.draw_line(sx, sy - 19.0, sx + f * 18.0, sy - 19.0, 3.8, [68, 72, 76], 1.0);
            }
            if e.kind == MsEnemyKind::ShieldTrooper {
                let shx = sx + f * 12.0;
                c.rect_ink(shx - 4.0, sy - 34.0, 8.0, 32.0, [132, 144, 156], 1.6);
            }
        }
    }
}

fn draw_boss(c: &mut Canvas<'_>, g: &MetalSlugGame, cam_x: f32, sx_off: f32, sy_off: f32) {
    let b = &g.boss;
    let sx = (b.x - cam_x) * S + sx_off;
    let sy = b.y * S + sy_off;
    let flash = b.hit_flash > 0.15;
    let hull = if flash {
        [255, 224, 192]
    } else {
        match b.kind {
            MsBossKind::ArcticBomber => [138, 162, 184],
            MsBossKind::DeepLeviathan => [78, 102, 122],
            MsBossKind::MordenFlagship => [124, 62, 56],
            _ => [118, 128, 96],
        }
    };
    let dark = [66, 72, 58];
    // Phase 2 overload aura + rising damage smoke & sparks!
    if b.phase2 && !b.dead {
        let hp_pulse = 0.72 + 0.28 * (g.time * 16.0).sin().abs();
        c.fill_circle(sx - 8.0, sy - 76.0, 88.0 * hp_pulse, [255, 76, 32], 0.22);
        for k in 0..3 {
            let cyc = (g.time * 1.4 + k as f32 * 0.33).fract();
            let px = sx - 36.0 + k as f32 * 38.0 + (g.time * 5.0 + k as f32).sin() * 6.0;
            let py = sy - 110.0 - cyc * 68.0;
            c.fill_circle(px, py, 9.0 + cyc * 14.0, [56, 54, 52], (1.0 - cyc) * 0.52);
        }
        if (g.time * 18.0).sin() > 0.25 {
            c.fill_circle(sx - 18.0 + (g.time * 43.0).sin() * 24.0, sy - 82.0, 6.5, [255, 224, 96], 0.92);
        }
    }
    // Massive caterpillar treads
    c.rect_ink(sx - 82.0, sy - 30.0, 164.0, 30.0, [48, 52, 50], 2.2);
    for i in 0..6 {
        c.circle_ink(sx - 66.0 + i as f32 * 26.0, sy - 15.0, 10.0, [96, 102, 96], 1.4);
    }
    // Towering riveted armored fortress body
    c.rect_ink(sx - 76.0, sy - 102.0, 152.0, 74.0, hull, 2.2);
    c.rect_ink(sx - 56.0, sy - 148.0, 112.0, 50.0, hull, 2.2);
    // Heavy twin turret barrels pointing left
    c.rect_ink(sx - 104.0, sy - 128.0, 52.0, 12.0, dark, 1.8);
    c.rect_ink(sx - 98.0, sy - 86.0, 44.0, 10.0, dark, 1.8);
    if b.muzzle_t > 0.01 {
        c.fill_circle(sx - 110.0, sy - 122.0, 14.0, [255, 168, 48], 0.9);
    }
    // Readable windup charge telegraph!
    if b.windup_t > 0.01 {
        let p = 0.72 + 0.28 * (g.time * 28.0).sin().abs();
        c.fill_circle(sx - 108.0, sy - 122.0, 18.0 * p, [255, 88, 36], 0.65);
        c.fill_circle(sx - 108.0, sy - 122.0, 9.0 * p, [255, 248, 178], 0.95);
        c.fill_circle(sx - 102.0, sy - 81.0, 12.0 * p, [255, 204, 52], 0.75);
        c.rect_ink(sx - 9.0, sy - 178.0, 18.0, 20.0, [255, 214, 52], 1.8);
        c.fill_rect(sx - 2.5, sy - 174.0, 5.0, 9.0, [196, 28, 22], 1.0);
        c.fill_rect(sx - 2.5, sy - 163.0, 5.0, 3.0, [196, 28, 22], 1.0);
    }
    // Glowing exposed crimson weak-point core!
    let pulse = 0.78 + 0.22 * (g.time * 10.0).sin().abs();
    c.circle_ink(sx - 54.0, sy - 50.0, 20.0, [52, 22, 22], 2.0);
    c.fill_circle(sx - 54.0, sy - 50.0, 16.0 * pulse, [242, 56, 42], 0.95);
    c.fill_circle(sx - 54.0, sy - 50.0, 8.0 * pulse, [255, 224, 148], 1.0);
}

/// Animated live Metal Slug Title Hub showcase (408×360 matches right 52% panel with zero squash!).
pub fn render_title_showcase(buf: &mut [u8], time: f32) {
    let mut c = Canvas::with_size(buf, MS_TITLE_CW as i32, MS_TITLE_CH as i32);
    c.fill_grad_sky([96, 174, 218], [244, 214, 148]);
    // Fluffy sunlit clouds
    c.fill_ellipse(82.0, 74.0, 42.0, 18.0, [252, 248, 232], 0.85);
    c.fill_ellipse(102.0, 66.0, 26.0, 14.0, [255, 252, 242], 0.9);
    c.fill_ellipse(308.0, 64.0, 38.0, 16.0, [252, 244, 222], 0.82);
    // Distant hills silhouette
    c.fill_ellipse(90.0, 278.0, 130.0, 78.0, [132, 152, 114], 0.72);
    c.fill_ellipse(310.0, 278.0, 140.0, 88.0, [118, 138, 102], 0.76);
    // Sunlit stone temple ruins & doorway
    c.rect_ink(74.0, 128.0, 96.0, 152.0, [154, 144, 114], 1.6);
    c.rect_ink(66.0, 118.0, 112.0, 14.0, [172, 162, 130], 1.4);
    c.fill_rect(100.0, 180.0, 44.0, 100.0, [68, 86, 68], 1.0);
    // Distant fiery explosion burst (round, zero stretch!)
    let pulse = 0.88 + 0.12 * (time * 3.8).sin();
    c.fill_circle(318.0, 188.0, 52.0 * pulse, [224, 92, 28], 0.82);
    c.fill_circle(312.0, 184.0, 36.0 * pulse, [252, 162, 42], 0.92);
    c.fill_circle(308.0, 182.0, 22.0 * pulse, [255, 232, 118], 0.96);
    // Desert ground & tread tracks
    c.fill_rect(0.0, 276.0, MS_TITLE_CW as f32, 84.0, [186, 162, 108], 1.0);
    c.fill_rect(0.0, 274.0, MS_TITLE_CW as f32, 4.0, INK, 1.0);
    c.fill_rect(0.0, 288.0, MS_TITLE_CW as f32, 6.0, [156, 132, 82], 0.7);
    c.fill_rect(0.0, 304.0, MS_TITLE_CW as f32, 4.0, [142, 118, 72], 0.5);
    // Sandbags on left
    for (bx, by) in [(32.0, 270.0), (58.0, 270.0), (45.0, 258.0)] {
        c.fill_ellipse(bx, by, 14.0, 7.5, INK, 1.0);
        c.fill_ellipse(bx, by, 12.2, 5.8, [198, 178, 128], 1.0);
    }

    // Heroic SV-001 Mini-Tank facing left-to-right dynamically in center-right
    let dummy_slug = MsSlugTank {
        exists: true,
        alive: true,
        boarded: true,
        active_kamikaze: false,
        x: 446.0,
        y: 556.0 + (time * 2.4).sin() * 3.0,
        vx: 0.0,
        vy: 0.0,
        facing: 1.0,
        grounded: true,
        armor: 3,
        max_armor: 3,
        cannon_recoil: 0.0,
        vulcan_angle: -0.18,
        hit_flash: 0.0,
        tread_phase: time * 3.5,
    };
    draw_sv001(&mut c, &dummy_slug, 0.0, 0.0, 0.0, false, time);
    // Rising smoke puff from exhaust/barrel
    let sy_puff = (time * 24.0) % 28.0;
    c.fill_circle(252.0, 240.0 - sy_puff, 7.0 + sy_puff * 0.24, [246, 240, 224], (1.0 - sy_puff / 28.0) * 0.65);
}
