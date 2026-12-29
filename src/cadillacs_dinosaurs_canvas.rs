//! 《恐龙快打 · 铁血清版重制》纯透明 2.5D 投影与 CPS-1 美漫放射特效画布（784×360）。
//!
//! 所有前景角色、凯迪拉克、迅猛龙、暴徒、Boss、木箱与掉落物均已升级为
//! GPU `ImageNode` 透明精灵池并按脚底 Y 轴实时深度排序；本画布仅负责：
//! 1. `render_cadillacs_shadows`：柏油路脚底接触投影与掉落物微光；
//! 2. `render_cadillacs_vfx`：12 角放射打击火花、飞踢速度线、排气管尾焰、弹道与必杀冲击波。

use crate::cadillacs_dinosaurs_game::{CadillacsGame, CdEnemyState};
use crate::cadillacs_dinosaurs_levels::{CdCrateKind, CdEnemyKind};

pub const CD_CW: u32 = 784;
pub const CD_CH: u32 = 360;
const S: f32 = 0.5;
const INK: [u8; 3] = [24, 18, 16];

struct Canvas<'a> {
    buf: &'a mut [u8],
    w: i32,
    h: i32,
}

impl<'a> Canvas<'a> {
    fn new(buf: &'a mut [u8]) -> Self {
        Self { buf, w: CD_CW as i32, h: CD_CH as i32 }
    }

    #[inline]
    fn px(&mut self, x: i32, y: i32, rgb: [u8; 3], a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.004 {
            return;
        }
        let i = ((y * self.w + x) * 4) as usize;
        let sa = a.clamp(0.0, 1.0);
        let da = self.buf[i + 3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 0.001 {
            return;
        }
        let inv = da * (1.0 - sa);
        self.buf[i] = ((rgb[0] as f32 * sa + self.buf[i] as f32 * inv) / out_a) as u8;
        self.buf[i + 1] = ((rgb[1] as f32 * sa + self.buf[i + 1] as f32 * inv) / out_a) as u8;
        self.buf[i + 2] = ((rgb[2] as f32 * sa + self.buf[i + 2] as f32 * inv) / out_a) as u8;
        self.buf[i + 3] = (out_a * 255.0).min(255.0) as u8;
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

    fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, rgb: [u8; 3], a: f32) {
        let dist = (x1 - x0).hypot(y1 - y0).max(1.0);
        let steps = (dist * 1.25).ceil() as i32;
        let r = thick * 0.5;
        for i in 0..=steps {
            let t = i as f32 / steps.max(1) as f32;
            self.circle(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, r, rgb, a);
        }
    }

    fn polygon(&mut self, pts: &[(f32, f32)], rgb: [u8; 3], a: f32) {
        if pts.len() < 3 {
            return;
        }
        let mut min_y = f32::MAX;
        let mut max_y = f32::MIN;
        for &(_, y) in pts {
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        let y0 = min_y.floor().max(0.0) as i32;
        let y1 = max_y.ceil().min((self.h - 1) as f32) as i32;
        let n = pts.len();
        let mut xs: Vec<f32> = Vec::with_capacity(n);
        for py in y0..=y1 {
            let fy = py as f32 + 0.5;
            xs.clear();
            for i in 0..n {
                let (x1, y1p) = pts[i];
                let (x2, y2p) = pts[(i + 1) % n];
                if (y1p <= fy && y2p > fy) || (y2p <= fy && y1p > fy) {
                    let t = (fy - y1p) / (y2p - y1p);
                    xs.push(x1 + t * (x2 - x1));
                }
            }
            xs.sort_by(|u, v| u.total_cmp(v));
            for pair in xs.chunks(2) {
                if pair.len() == 2 {
                    let ix0 = pair[0].floor().max(0.0) as i32;
                    let ix1 = pair[1].ceil().min((self.w - 1) as f32) as i32;
                    for px in ix0..=ix1 {
                        self.px(px, py, rgb, a);
                    }
                }
            }
        }
    }

    fn starburst(&mut self, cx: f32, cy: f32, r_outer: f32, spikes: usize, color: [u8; 3], alpha: f32, rot: f32) {
        let count = spikes * 2;
        let mut ink_pts = Vec::with_capacity(count);
        let mut mid_pts = Vec::with_capacity(count);
        let mut core_pts = Vec::with_capacity(count);
        for i in 0..count {
            let ang = rot + i as f32 * std::f32::consts::PI / spikes as f32;
            let alt = if i % 2 == 0 {
                if i % 4 == 0 { 1.0 } else { 0.78 }
            } else {
                0.38
            };
            let ri = r_outer * alt + 3.0;
            let rm = r_outer * alt;
            let rc = r_outer * alt * 0.52;
            ink_pts.push((cx + ang.cos() * ri, cy + ang.sin() * ri));
            mid_pts.push((cx + ang.cos() * rm, cy + ang.sin() * rm));
            core_pts.push((cx + (ang + 0.06).cos() * rc, cy + (ang + 0.06).sin() * rc));
        }
        self.polygon(&ink_pts, INK, alpha * 0.88);
        self.polygon(&mid_pts, color, alpha);
        self.polygon(&core_pts, [255, 252, 230], alpha);
    }
}

/// 底层透明接触阴影 + 掉落物微光（位于 GPU 精灵之下）。
pub fn render_cadillacs_shadows(g: &CadillacsGame, buf: &mut [u8]) {
    buf.fill(0);
    let mut c = Canvas::new(buf);
    let cam_x = g.cam_x;

    for cr in &g.crates {
        if !cr.alive { continue; }
        let sx = (cr.x - cam_x) * S;
        c.ellipse(sx, cr.y * S + 2.0, 29.0, 7.5, [0, 0, 0], 0.42);
    }
    for (i, pk) in g.pickups.iter().enumerate() {
        if !pk.alive { continue; }
        let sx = (pk.x - cam_x) * S;
        let pulse = 0.22 + 0.14 * (g.time * 5.0 + i as f32).sin().abs();
        let glow_col = match pk.kind {
            crate::cadillacs_dinosaurs_levels::CdPickupKind::GoldBar => [255, 224, 62],
            crate::cadillacs_dinosaurs_levels::CdPickupKind::Food(_) => [118, 246, 152],
            crate::cadillacs_dinosaurs_levels::CdPickupKind::Weapon(_) => [112, 226, 255],
        };
        c.ellipse(sx, pk.y * S - 6.0, 26.0, 12.0, glow_col, pulse);
        if (pk.x - g.hero.x).abs() < 64.0 && (pk.y - g.hero.y).abs() < 42.0 {
            c.ellipse(sx, pk.y * S + 1.0, 32.0, 9.5, [255, 238, 92], 0.55 + 0.25 * (g.time * 12.0).sin().abs());
        }
        c.ellipse(sx, pk.y * S + 1.0, 19.0, 5.5, [0, 0, 0], 0.36);
    }
    if let Some((cx, cy, chp)) = g.parked_car {
        if chp > 0 {
            let sx = (cx - cam_x) * S;
            if (g.hero.x - cx).abs() < 110.0 && (g.hero.y - cy).abs() < 52.0 {
                c.ellipse(sx, cy * S + 4.0, 122.0, 20.0, [118, 238, 255], 0.45 + 0.25 * (g.time * 10.0).sin().abs());
            }
            c.ellipse(sx, cy * S + 4.0, 108.0, 15.0, [0, 0, 0], 0.46);
        }
    }
    for e in &g.enemies {
        if !e.alive { continue; }
        let sx = (e.x - cam_x) * S;
        if sx < -120.0 || sx > CD_CW as f32 + 120.0 { continue; }
        let (rx, ry, a) = if e.is_boss {
            (58.0, 12.0, 0.44)
        } else if e.kind == CdEnemyKind::Velociraptor {
            (46.0, 9.5, 0.40)
        } else {
            let fade = (1.0 - e.z / 300.0).clamp(0.45, 1.0);
            (28.0 * fade, 7.0 * fade, 0.38 * fade)
        };
        c.ellipse(sx, e.y * S + 2.0, rx, ry, [0, 0, 0], a);
        // Pulsing danger landing ring for Boss AirSlam (泰山压顶)
        if e.ai_state == CdEnemyState::AirSlam {
            let pulse = 0.52 + 0.32 * (g.time * 18.0).sin().abs();
            let tx = (e.slam_target_x - cam_x) * S;
            let ty = e.slam_target_y * S;
            c.ellipse(tx, ty, 68.0, 18.0, [255, 58, 42], pulse * 0.65);
            c.ellipse(tx, ty, 44.0, 12.0, [255, 224, 72], pulse * 0.72);
        }
    }
    // Pulsing ground warning rings under airborne enemy grenades
    for p in &g.projs {
        if p.is_grenade {
            let pulse = 0.45 + 0.35 * (g.time * 20.0).sin().abs();
            c.ellipse((p.x - cam_x) * S, p.y * S, 48.0, 14.0, [255, 76, 42], pulse * 0.58);
            c.ellipse((p.x - cam_x) * S, p.y * S, 24.0, 7.0, [255, 232, 96], pulse * 0.68);
        }
    }
    let hsx = (g.hero.x - cam_x) * S;
    if g.hero.in_car {
        c.ellipse(hsx, g.hero.y * S + 4.0, 108.0, 15.0, [0, 0, 0], 0.48);
    } else {
        let fade = (1.0 - g.hero.z / 260.0).clamp(0.45, 1.0);
        c.ellipse(hsx, g.hero.y * S + 3.0, 34.0 * fade, 8.0 * fade, [0, 0, 0], 0.44 * fade);
    }
}

/// 顶层透明美漫特效（位于 GPU 精灵之上）：放射火花、速度线、尾焰、弹道与必杀光波。
pub fn render_cadillacs_vfx(g: &CadillacsGame, buf: &mut [u8]) {
    buf.fill(0);
    let mut c = Canvas::new(buf);
    let cam_x = g.cam_x;
    let h = &g.hero;
    let hsx = (h.x - cam_x) * S;
    let hby = (h.y - h.z) * S;

    // Cadillac rear turbo exhaust flames
    if h.in_car {
        let f = h.facing;
        let flame_r = 16.0 + (g.time * 28.0).sin().abs() * 9.0;
        c.starburst(hsx - f * 106.0, hby - 18.0, flame_r, 8, [255, 146, 32], 0.94, g.time * 18.0);
    } else {
        // Golden comic speed streaks trailing behind flying kick
        if h.dash_atk_t > 0.0 || h.air_kick_t > 0.0 {
            let f = h.facing;
            c.line(hsx - f * 96.0, hby - 58.0, hsx - f * 50.0, hby - 52.0, 4.0, [255, 192, 56], 0.56);
            c.line(hsx - f * 108.0, hby - 38.0, hsx - f * 62.0, hby - 34.0, 3.0, [255, 238, 134], 0.62);
            c.line(hsx - f * 88.0, hby - 20.0, hsx - f * 48.0, hby - 16.0, 2.4, [255, 250, 200], 0.68);
        }
        // Golden upward rising-special arc (↓↑+A signature move)
        if h.rising_t > 0.0 {
            let f = h.facing;
            c.line(hsx - f * 22.0, hby + 8.0, hsx + f * 38.0, hby - 88.0, 9.0, [255, 206, 56], 0.62);
            c.line(hsx - f * 12.0, hby + 2.0, hsx + f * 48.0, hby - 94.0, 4.5, [255, 250, 212], 0.78);
        }
        // Gun muzzle flash starburst + tiny brass shell glint
        if h.muzzle_t > 0.0 {
            let f = h.facing;
            let t = (h.muzzle_t / 0.10).clamp(0.0, 1.0);
            c.starburst(hsx + f * 62.0, hby - 58.0, 18.0 + t * 14.0, 8, [255, 214, 62], 0.94, g.time * 24.0);
            c.ellipse(hsx + f * 22.0, hby - 72.0 - (1.0 - t) * 14.0, 4.0, 2.2, [255, 224, 108], 0.90);
        }
        // Metallic silver-white curved blade / pipe slash arc
        if h.slash_t > 0.0 {
            let f = h.facing;
            let a = (h.slash_t / 0.14).clamp(0.0, 1.0);
            let pts = [
                (hsx + f * 18.0, hby - 96.0),
                (hsx + f * 58.0, hby - 78.0),
                (hsx + f * 72.0, hby - 48.0),
                (hsx + f * 52.0, hby - 20.0),
                (hsx + f * 44.0, hby - 28.0),
                (hsx + f * 58.0, hby - 48.0),
                (hsx + f * 44.0, hby - 70.0),
                (hsx + f * 16.0, hby - 84.0),
            ];
            c.polygon(&pts, [224, 240, 255], a * 0.85);
            c.line(hsx + f * 24.0, hby - 88.0, hsx + f * 64.0, hby - 48.0, 3.2, [255, 255, 255], a * 0.92);
        }
        // Pulsing comic grapple lock ring between hero and grabbed enemy
        if h.grappling.is_some() {
            let pulse = 0.55 + 0.35 * (g.time * 18.0).sin().abs();
            c.ellipse(hsx + h.facing * 26.0, hby - 58.0, 22.0, 16.0, [255, 198, 56], pulse * 0.55);
            c.ellipse(hsx + h.facing * 26.0, hby - 58.0, 13.0, 9.0, [255, 242, 162], pulse * 0.72);
        }
        // Carried boulder fallback (BlueBarrel is rendered as a real GPU prop_barrel.webp sprite!)
        if h.carrying == Some(CdCrateKind::Boulder) {
            c.rect_ink(hsx - 20.0, hby - 142.0, 40.0, 32.0, [132, 134, 138], 2.0);
            c.rect(hsx - 18.0, hby - 134.0, 36.0, 6.0, [176, 178, 184], 0.85);
        }
        // Mega Crush SP shockwave starburst
        if h.sp_t > 0.0 {
            c.starburst(hsx, hby - 58.0, 92.0, 14, [255, 198, 52], 0.68, g.time * 18.0);
        }
    }

    // Enemy telegraph glints (Windup) & dash speed trails (Charge)
    for e in &g.enemies {
        if !e.alive { continue; }
        let sx = (e.x - cam_x) * S;
        let by = (e.y - e.z) * S;
        if sx < -120.0 || sx > CD_CW as f32 + 120.0 { continue; }
        if e.ai_state == CdEnemyState::Windup {
            let r = 13.0 + (g.time * 26.0).sin().abs() * 5.0;
            c.starburst(sx, by - if e.is_boss { 128.0 } else { 104.0 }, r, 8, [255, 72, 48], 0.92, g.time * 8.0);
        } else if e.ai_state == CdEnemyState::Charge {
            let f = e.facing;
            let col = if matches!(e.boss_kind, Some(crate::cadillacs_dinosaurs_levels::CdBossKind::Slice | crate::cadillacs_dinosaurs_levels::CdBossKind::SliceMutation)) {
                [108, 236, 255]
            } else {
                [255, 168, 56]
            };
            c.line(sx - f * 86.0, by - 64.0, sx - f * 18.0, by - 60.0, 4.0, col, 0.55);
            c.line(sx - f * 102.0, by - 40.0, sx - f * 24.0, by - 36.0, 3.2, [255, 248, 200], 0.60);
            c.line(sx - f * 72.0, by - 18.0, sx - f * 14.0, by - 16.0, 2.8, col, 0.52);
        }
    }

    // Projectiles (bullets, rockets, thrown empty guns, blue barrels, boulders, enemy threats)
    for p in &g.projs {
        let sx = (p.x - cam_x) * S;
        let sy = (p.y - p.z) * S;
        if p.is_barrel {
            c.rect_ink(sx - 15.0, sy - 12.0, 30.0, 24.0, [46, 118, 198], 1.8);
            c.rect(sx - 13.0, sy - 4.0, 26.0, 5.0, [112, 182, 246], 0.9);
        } else if p.is_boulder {
            c.ellipse(sx, sy, 15.0, 13.0, INK, 1.0);
            c.ellipse(sx, sy, 13.0, 11.0, [132, 134, 138], 1.0);
        } else if p.is_knife {
            c.line(sx - 13.0, sy, sx + 13.0, sy, 5.2, INK, 0.9);
            c.line(sx - 11.0, sy, sx + 11.0, sy, 2.6, [226, 236, 248], 1.0);
        } else if p.is_boomerang {
            let r = 13.0;
            c.starburst(sx, sy, r, 4, [118, 236, 255], 0.92, g.time * 22.0);
        } else if p.is_grenade && p.is_boulder {
            // Falling volcanic rock with fiery trail
            c.starburst(sx, sy + 6.0, 14.0, 6, [255, 118, 36], 0.85, g.time * 12.0);
            c.ellipse(sx, sy, 18.0, 15.0, INK, 1.0);
            c.ellipse(sx, sy, 15.0, 12.5, [116, 68, 56], 1.0);
            c.circle(sx - 4.0, sy - 3.0, 5.0, [255, 158, 62], 0.85);
        } else if p.is_grenade {
            let blink = if (g.time * 24.0).sin() > 0.0 { [255, 86, 48] } else { [52, 86, 48] };
            c.ellipse(sx, sy, 9.0, 11.0, INK, 1.0);
            c.ellipse(sx, sy, 7.0, 9.0, blink, 1.0);
            c.circle(sx, sy - 10.0, 3.5, [255, 224, 92], 0.95);
        } else if p.is_acid {
            c.ellipse(sx, sy, 11.0, 8.0, INK, 0.9);
            c.ellipse(sx, sy, 9.0, 6.2, [124, 248, 72], 0.96);
            c.circle(sx - 2.0, sy - 1.5, 3.0, [238, 255, 198], 0.95);
        } else if p.is_thrown_gun {
            c.rect_ink(sx - 12.0, sy - 4.5, 24.0, 9.0, [132, 144, 158], 1.6);
        } else if p.is_rocket {
            c.starburst(sx - p.vx.signum() * 14.0, sy, 13.0, 8, [255, 194, 52], 0.92, g.time * 12.0);
            c.rect_ink(sx - 13.0, sy - 5.0, 26.0, 10.0, [232, 74, 42], 1.5);
        } else if !p.from_player {
            c.line(sx - 11.0, sy, sx + 11.0, sy, 5.4, INK, 0.8);
            c.line(sx - 10.0, sy, sx + 10.0, sy, 3.0, [255, 118, 68], 1.0);
        } else {
            c.line(sx - 11.0, sy, sx + 11.0, sy, 5.2, INK, 0.72);
            c.line(sx - 10.0, sy, sx + 10.0, sy, 2.8, [255, 238, 128], 1.0);
        }
    }

    // Ground dust puffs & wooden crate splinters
    for d in &g.dusts {
        let t = (d.age / d.max_age).clamp(0.0, 1.0);
        c.circle((d.x - cam_x) * S, (d.y - d.z) * S, d.r * (1.0 - t * 0.45), d.color, (1.0 - t) * 0.72);
    }

    // CPS-1 spiky comic impact starbursts
    for b in &g.bursts {
        let t = (b.age / b.max_age).clamp(0.0, 1.0);
        let r = b.r * S * (0.68 + 0.52 * t);
        c.starburst((b.x - cam_x) * S, (b.y - b.z) * S, r, 12, b.color, 1.0 - t * 0.85, t * 1.1);
    }
}
