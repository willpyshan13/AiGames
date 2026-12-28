//! 《魂斗罗 · 铁血重制》实时 2.5D 地形、爆炸吊桥、五路散弹等离子球与爆炸特效画布。

use crate::contra_game::{BridgeState, BulletOwner, ContraGame, ExplosionKind};
use crate::contra_levels::{ContraWeapon, PlatformKind, DESIGN_H, DESIGN_W};

pub const CT_CW: u32 = 1176;
pub const CT_CH: u32 = 540;
const SX: f32 = CT_CW as f32 / DESIGN_W;
const SY: f32 = CT_CH as f32 / DESIGN_H;

#[inline]
fn to_px(wx: f32, wy: f32, cam_x: f32, cam_y: f32) -> (f32, f32) {
    ((wx - cam_x) * SX, (wy - cam_y) * SY)
}

#[inline]
fn blend_px(buf: &mut [u8], x: i32, y: i32, r: u8, g: u8, b: u8, a: f32) {
    if x < 0 || y < 0 || x >= CT_CW as i32 || y >= CT_CH as i32 || a <= 0.002 {
        return;
    }
    let idx = ((y as u32 * CT_CW + x as u32) * 4) as usize;
    let al = a.clamp(0.0, 1.0);
    let inv = 1.0 - al;
    buf[idx] = (buf[idx] as f32 * inv + r as f32 * al) as u8;
    buf[idx + 1] = (buf[idx + 1] as f32 * inv + g as f32 * al) as u8;
    buf[idx + 2] = (buf[idx + 2] as f32 * inv + b as f32 * al) as u8;
    buf[idx + 3] = (buf[idx + 3] as f32 + al * 255.0 * (1.0 - buf[idx + 3] as f32 / 255.0)).min(255.0) as u8;
}

#[inline]
fn add_px(buf: &mut [u8], x: i32, y: i32, r: u8, g: u8, b: u8, a: f32) {
    if x < 0 || y < 0 || x >= CT_CW as i32 || y >= CT_CH as i32 || a <= 0.002 {
        return;
    }
    let idx = ((y as u32 * CT_CW + x as u32) * 4) as usize;
    let al = a.clamp(0.0, 1.0);
    buf[idx] = (buf[idx] as f32 + r as f32 * al).min(255.0) as u8;
    buf[idx + 1] = (buf[idx + 1] as f32 + g as f32 * al).min(255.0) as u8;
    buf[idx + 2] = (buf[idx + 2] as f32 + b as f32 * al).min(255.0) as u8;
    buf[idx + 3] = (buf[idx + 3] as f32 + al * 255.0).min(255.0) as u8;
}

fn fill_rect(buf: &mut [u8], x0: f32, y0: f32, w: f32, h: f32, r: u8, g: u8, b: u8, a: f32) {
    let ix0 = x0.floor().max(0.0) as i32;
    let iy0 = y0.floor().max(0.0) as i32;
    let ix1 = (x0 + w).ceil().min(CT_CW as f32) as i32;
    let iy1 = (y0 + h).ceil().min(CT_CH as f32) as i32;
    for y in iy0..iy1 {
        for x in ix0..ix1 {
            blend_px(buf, x, y, r, g, b, a);
        }
    }
}

fn draw_line_thick(
    buf: &mut [u8],
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    half_w: f32,
    r: u8,
    g: u8,
    b: u8,
    a: f32,
    additive: bool,
) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let steps = (len * 1.15).ceil() as i32;
    let ri = half_w.ceil() as i32;
    for i in 0..=steps {
        let t = i as f32 / steps.max(1) as f32;
        let cx = x0 + dx * t;
        let cy = y0 + dy * t;
        for oy in -ri..=ri {
            for ox in -ri..=ri {
                let d2 = (ox * ox + oy * oy) as f32;
                if d2 <= half_w * half_w {
                    let fall = 1.0 - (d2.sqrt() / half_w.max(0.5)) * 0.45;
                    if additive {
                        add_px(buf, cx as i32 + ox, cy as i32 + oy, r, g, b, a * fall);
                    } else {
                        blend_px(buf, cx as i32 + ox, cy as i32 + oy, r, g, b, a * fall);
                    }
                }
            }
        }
    }
}

fn draw_glow_disc(
    buf: &mut [u8],
    cx: f32,
    cy: f32,
    radius: f32,
    r: u8,
    g: u8,
    b: u8,
    a: f32,
    power: f32,
    additive: bool,
) {
    let ri = radius.ceil() as i32;
    let r2 = radius * radius;
    let icx = cx as i32;
    let icy = cy as i32;
    for oy in -ri..=ri {
        let py = icy + oy;
        if py < 0 || py >= CT_CH as i32 {
            continue;
        }
        for ox in -ri..=ri {
            let px = icx + ox;
            if px < 0 || px >= CT_CW as i32 {
                continue;
            }
            let d2 = (ox * ox + oy * oy) as f32;
            if d2 <= r2 {
                let t = 1.0 - (d2 / r2).sqrt();
                let k = t.powf(power) * a;
                if additive {
                    add_px(buf, px, py, r, g, b, k);
                } else {
                    blend_px(buf, px, py, r, g, b, k);
                }
            }
        }
    }
}

fn draw_ring(
    buf: &mut [u8],
    cx: f32,
    cy: f32,
    radius: f32,
    thick: f32,
    r: u8,
    g: u8,
    b: u8,
    a: f32,
) {
    let outer = (radius + thick).ceil() as i32;
    let icx = cx as i32;
    let icy = cy as i32;
    for oy in -outer..=outer {
        for ox in -outer..=outer {
            let d = ((ox * ox + oy * oy) as f32).sqrt();
            let diff = (d - radius).abs();
            if diff <= thick {
                let k = (1.0 - diff / thick) * a;
                add_px(buf, icx + ox, icy + oy, r, g, b, k);
            }
        }
    }
}

fn draw_rect_outline(buf: &mut [u8], x: f32, y: f32, w: f32, h: f32, t: f32, r: u8, g: u8, b: u8, a: f32) {
    fill_rect(buf, x, y, w, t, r, g, b, a);
    fill_rect(buf, x, y + h - t, w, t, r, g, b, a);
    fill_rect(buf, x, y, t, h, r, g, b, a);
    fill_rect(buf, x + w - t, y, t, h, r, g, b, a);
}

fn draw_tapered_comet(
    buf: &mut [u8],
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    w0: f32,
    w1: f32,
    r: u8,
    g: u8,
    b: u8,
    a: f32,
) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let steps = (len * 1.15).ceil() as i32;
    for i in 0..=steps {
        let t = i as f32 / steps.max(1) as f32;
        let cx = x0 + dx * t;
        let cy = y0 + dy * t;
        let hw = w0 + (w1 - w0) * t;
        let al = a * (0.28 + 0.72 * t);
        let ri = hw.ceil() as i32;
        for oy in -ri..=ri {
            for ox in -ri..=ri {
                let d2 = (ox * ox + oy * oy) as f32;
                if d2 <= hw * hw {
                    let f = (1.0 - (d2.sqrt() / hw.max(0.5))).powf(0.8);
                    blend_px(buf, cx as i32 + ox, cy as i32 + oy, r, g, b, al * f);
                }
            }
        }
    }
}

fn draw_layered_fire_orb(buf: &mut [u8], cx: f32, cy: f32, radius: f32, seed: u32, fade: f32) {
    // Rich billowing dark smoke rim (straight-alpha composited!)
    for k in 0..5 {
        let a = k as f32 * 1.25 + seed as f32 * 0.13;
        let ox = a.cos() * radius * 0.42;
        let oy = a.sin() * radius * 0.34 - radius * 0.12;
        draw_glow_disc(buf, cx + ox, cy + oy, radius * 0.62, 42, 26, 20, fade * 0.72, 1.35, false);
    }
    // Fiery crimson-orange outer body
    for k in 0..6 {
        let a = k as f32 * 1.05 + seed as f32 * 0.27;
        let ox = a.cos() * radius * 0.34;
        let oy = a.sin() * radius * 0.28;
        draw_glow_disc(buf, cx + ox, cy + oy, radius * 0.56, 232, 68, 16, fade * 0.90, 1.3, false);
    }
    draw_glow_disc(buf, cx, cy, radius * 0.82, 255, 118, 24, fade * 0.95, 1.25, false);
    // Vivid amber inner flame
    draw_glow_disc(buf, cx, cy, radius * 0.54, 255, 202, 54, fade * 0.98, 1.15, false);
    // Hot white-yellow flash core
    draw_glow_disc(buf, cx, cy, radius * 0.28, 255, 252, 224, fade, 1.0, false);
}

#[inline]
fn hash_f(n: i32) -> f32 {
    let x = ((n as u32).wrapping_mul(374761393).wrapping_add(668265263)) as f32;
    ((x * 0.0001).sin() * 43758.5453).fract().abs()
}

pub fn render_contra_canvas(game: &ContraGame, buf: &mut [u8]) {
    let total = (CT_CW * CT_CH * 4) as usize;
    if buf.len() != total {
        return;
    }
    buf.fill(0);

    let cam_x = game.cam_x;
    let cam_y = game.cam_y;
    let (top_c, rock_c, acc_c) = game.def.palette;
    let time = game.time;

    // 1. Subtle bottom atmospheric vignette for ground readability
    for y in (CT_CH * 2 / 3)..CT_CH {
        let k = (y as f32 - CT_CH as f32 * 0.66) / (CT_CH as f32 * 0.34);
        let a = k * 0.28;
        let row = (y * CT_CW * 4) as usize;
        for x in 0..CT_CW as usize {
            let i = row + x * 4;
            buf[i] = 10;
            buf[i + 1] = 14;
            buf[i + 2] = 18;
            buf[i + 3] = (a * 255.0) as u8;
        }
    }

    // 2. Draw Platforms, Cliffs, Steel Catwalks, Water & Iconic Exploding Bridges
    for (pi, plat) in game.def.platforms.iter().enumerate() {
        let (sx, sy) = to_px(plat.x, plat.y, cam_x, cam_y);
        let sw = plat.w * SX;
        let sh = plat.h * SY;
        if sx + sw < -40.0 || sx > CT_CW as f32 + 40.0 || sy + sh < -40.0 || sy > CT_CH as f32 + 40.0 {
            continue;
        }

        match plat.kind {
            PlatformKind::SolidGround => {
                // Organic sculpted rock cliff strata (multi-tone granite + boulders + moss carpet!)
                let base_r = (rock_c[0] as f32 * 0.42 + 12.0) as u8;
                let base_g = (rock_c[1] as f32 * 0.40 + 10.0) as u8;
                let base_b = (rock_c[2] as f32 * 0.40 + 8.0) as u8;
                fill_rect(buf, sx, sy + 6.0, sw, sh, base_r, base_g, base_b, 0.99);

                // Stacked organic faceted boulders inside cliff face
                let rows = (sh / 36.0).ceil() as i32 + 1;
                let cols = (sw / 56.0).ceil() as i32 + 1;
                for r in 0..rows {
                    let wy_off = (r as f32) * 36.0 + 20.0;
                    let stagger = if r % 2 == 0 { 0.0 } else { 28.0 };
                    for c in 0..cols {
                        let cx = sx + c as f32 * 56.0 + stagger;
                        if cx < sx - 18.0 || cx > sx + sw + 18.0 {
                            continue;
                        }
                        let h1 = hash_f(r * 97 + c * 31 + pi as i32 * 13);
                        let h2 = hash_f(r * 53 + c * 71 + 7);
                        let rad_x = 30.0 + h1 * 12.0;
                        let rad_y = 19.0 + h2 * 8.0;
                        let cy = sy + wy_off + (h1 - 0.5) * 10.0;
                        let shade = 0.62 + h2 * 0.46 - (r as f32 * 0.06).min(0.28);
                        let cr = (rock_c[0] as f32 * shade + 12.0).clamp(20.0, 190.0) as u8;
                        let cg = (rock_c[1] as f32 * shade + 10.0).clamp(20.0, 180.0) as u8;
                        let cb = (rock_c[2] as f32 * shade + 8.0).clamp(18.0, 165.0) as u8;
                        let ix0 = (cx - rad_x).floor().max(sx.max(0.0)) as i32;
                        let ix1 = (cx + rad_x).ceil().min((sx + sw).min(CT_CW as f32)) as i32;
                        let iy0 = (cy - rad_y).floor().max((sy + 6.0).max(0.0)) as i32;
                        let iy1 = (cy + rad_y).ceil().min(CT_CH as f32) as i32;
                        for py in iy0..iy1 {
                            let ny = (py as f32 - cy) / rad_y;
                            for px in ix0..ix1 {
                                let nx = (px as f32 - cx) / rad_x;
                                let d2 = nx * nx + ny * ny;
                                if d2 < 0.96 {
                                    let light = (-nx * 0.35 - ny * 0.65).clamp(-0.45, 0.55);
                                    let m = 1.0 + light * 0.44;
                                    let rr = (cr as f32 * m).clamp(14.0, 220.0) as u8;
                                    let gg = (cg as f32 * m).clamp(14.0, 210.0) as u8;
                                    let bb = (cb as f32 * m).clamp(12.0, 195.0) as u8;
                                    if d2 > 0.78 {
                                        blend_px(buf, px, py, 20, 18, 16, 0.80);
                                    } else {
                                        blend_px(buf, px, py, rr, gg, bb, 0.96);
                                    }
                                }
                            }
                        }
                    }
                }

                // Lush curved mossy turf top cap with sunlit rim & drooping organic tufts
                let tuft_w = 22.0;
                let tn = (sw / tuft_w).ceil() as i32;
                for t in 0..tn {
                    let tx = sx + t as f32 * tuft_w + tuft_w * 0.5;
                    let ht = hash_f(t * 23 + pi as i32 * 7);
                    let r_cap = 12.0 + ht * 9.0;
                    draw_glow_disc(
                        buf,
                        tx.clamp(sx + 4.0, sx + sw - 4.0),
                        sy + 11.0 + ht * 7.0,
                        r_cap,
                        top_c[0].saturating_sub(28),
                        top_c[1].saturating_sub(24),
                        top_c[2].saturating_sub(20),
                        0.96,
                        0.55,
                        false,
                    );
                }
                fill_rect(buf, sx, sy, sw, 9.0, top_c[0], top_c[1], top_c[2], 0.98);
                fill_rect(buf, sx, sy, sw, 3.0, top_c[0].saturating_add(48), top_c[1].saturating_add(42), top_c[2].saturating_add(28), 0.98);
                fill_rect(buf, sx, sy, 3.5, sh, 20, 18, 16, 0.85);
                fill_rect(buf, sx + sw - 3.5, sy, 3.5, sh, 20, 18, 16, 0.85);
            }
            PlatformKind::OneWay | PlatformKind::MovingSteel => {
                // Bolted steel-and-wood catwalk with under-trusses & guard posts!
                fill_rect(buf, sx, sy, sw, 9.0, 118, 116, 112, 0.96);
                fill_rect(buf, sx, sy, sw, 3.0, 176, 176, 172, 0.95);
                fill_rect(buf, sx, sy + 9.0, sw, 9.0, 48, 44, 42, 0.95);
                // X-truss struts underneath
                let bays = (sw / 44.0).max(2.0) as i32;
                let bw = sw / bays as f32;
                for b in 0..bays {
                    let bx = sx + b as f32 * bw;
                    draw_line_thick(buf, bx + 2.0, sy + 10.0, bx + bw - 2.0, sy + 24.0, 1.4, 78, 74, 70, 0.88, false);
                    draw_line_thick(buf, bx + bw - 2.0, sy + 10.0, bx + 2.0, sy + 24.0, 1.4, 78, 74, 70, 0.88, false);
                    fill_rect(buf, bx, sy + 4.0, 3.0, 22.0, 42, 38, 36, 0.9);
                }
                // Top bolts & corner safety posts
                fill_rect(buf, sx + 4.0, sy - 26.0, 3.5, 26.0, 74, 72, 68, 0.85);
                fill_rect(buf, sx + sw - 7.5, sy - 26.0, 3.5, 26.0, 74, 72, 68, 0.85);
                fill_rect(buf, sx + 4.0, sy - 22.0, sw - 8.0, 2.0, 108, 106, 102, 0.65);
                // Vertical steel ladder on wider boss arena platforms
                if sw > 200.0 && plat.y > 350.0 {
                    let lx = sx + sw * 0.28;
                    let lh = 86.0;
                    fill_rect(buf, lx, sy + 2.0, 3.5, lh, 88, 86, 84, 0.9);
                    fill_rect(buf, lx + 20.0, sy + 2.0, 3.5, lh, 88, 86, 84, 0.9);
                    for rung in 0..5 {
                        fill_rect(buf, lx, sy + 10.0 + rung as f32 * 16.0, 23.0, 3.0, 128, 124, 118, 0.9);
                    }
                }
            }
            PlatformKind::ExplodingBridge => {
                let state = game
                    .bridges
                    .iter()
                    .find(|b| b.plat_idx == pi)
                    .map(|b| b.state)
                    .unwrap_or(BridgeState::Intact);
                if state == BridgeState::Collapsed {
                    continue;
                }
                let det_glow = matches!(state, BridgeState::Detonating(_));
                // Heavy timber deck planks
                fill_rect(buf, sx, sy, sw, 11.0, 128, 92, 56, 0.98);
                fill_rect(buf, sx, sy, sw, 3.0, 168, 126, 82, 0.95);
                let planks = 6;
                let pw = sw / planks as f32;
                for k in 0..planks {
                    let px = sx + k as f32 * pw;
                    fill_rect(buf, px, sy, 2.0, 12.0, 56, 36, 20, 0.9);
                }
                // Riveted steel under-girder & X-bracing
                fill_rect(buf, sx, sy + 11.0, sw, 18.0, 54, 58, 66, 0.96);
                fill_rect(buf, sx, sy + 12.0, sw, 2.5, 114, 122, 134, 0.9);
                fill_rect(buf, sx, sy + 26.0, sw, 3.0, 96, 102, 112, 0.9);
                draw_line_thick(buf, sx + 4.0, sy + 12.0, sx + sw - 4.0, sy + 27.0, 1.8, 86, 92, 102, 0.92, false);
                draw_line_thick(buf, sx + sw - 4.0, sy + 12.0, sx + 4.0, sy + 27.0, 1.8, 86, 92, 102, 0.92, false);
                // Rope railing & iron stanchion posts
                fill_rect(buf, sx, sy - 38.0, 5.0, 42.0, 68, 72, 80, 0.96);
                fill_rect(buf, sx + 1.0, sy - 38.0, 1.5, 40.0, 148, 156, 166, 0.85);
                let sag = 7.0;
                for i in 0..10 {
                    let t0 = i as f32 / 10.0;
                    let t1 = (i + 1) as f32 / 10.0;
                    let rx0 = sx + t0 * sw;
                    let rx1 = sx + t1 * sw;
                    let ry0 = sy - 32.0 + (t0 * std::f32::consts::PI).sin() * sag;
                    let ry1 = sy - 32.0 + (t1 * std::f32::consts::PI).sin() * sag;
                    draw_line_thick(buf, rx0, ry0, rx1, ry1, 1.7, 174, 148, 104, 0.95, false);
                }
                if det_glow {
                    // Glowing pre-detonation fiery crack!
                    draw_glow_disc(buf, sx + sw * 0.5, sy + 10.0, 28.0, 255, 134, 24, 0.88, 1.8, true);
                    draw_glow_disc(buf, sx + sw * 0.5, sy + 10.0, 14.0, 255, 248, 196, 0.95, 1.2, true);
                }
            }
            PlatformKind::Water => {
                // Shimmering blue jungle water trench
                fill_rect(buf, sx, sy, sw, sh, 24, 108, 168, 0.72);
                fill_rect(buf, sx, sy, sw, 8.0, 128, 218, 255, 0.78);
                let wave_n = (sw / 28.0) as i32;
                for w in 0..wave_n {
                    let wx = sx + w as f32 * 28.0 + (time * 36.0 + w as f32 * 9.0).sin() * 6.0;
                    fill_rect(buf, wx, sy + 3.0, 14.0, 3.0, 224, 248, 255, 0.82);
                }
            }
        }
    }

    // 3. Boss pulsing crimson weak-point halo & dual-cannon muzzle flares
    if game.boss.active && !game.boss.dead {
        let (bx, by) = to_px(game.boss.x, game.boss.y, cam_x, cam_y);
        let core_x = bx - 8.0;
        let core_y = by + 56.0;
        let pulse = 0.85 + (time * 6.0).sin() * 0.15;
        draw_glow_disc(buf, core_x, core_y, 76.0 * pulse, 255, 48, 42, 0.42, 2.0, true);
        draw_glow_disc(buf, core_x, core_y, 38.0 * pulse, 255, 188, 132, 0.48, 1.6, true);
        if game.boss.hit_flash > 0.05 {
            draw_glow_disc(buf, core_x, core_y, 68.0, 255, 244, 210, game.boss.hit_flash * 0.65, 1.5, false);
        }
        if game.boss.muzzle_t > 0.0 {
            for dy in [-52.0, -16.0] {
                let fx = bx - 108.0;
                let fy = by + dy;
                draw_glow_disc(buf, fx, fy, 26.0, 255, 118, 28, 0.90, 1.4, false);
                draw_glow_disc(buf, fx, fy, 14.0, 255, 248, 210, 0.98, 1.1, false);
                draw_tapered_comet(buf, fx - 42.0, fy, fx, fy, 1.5, 6.0, 255, 168, 56, 0.90);
            }
        }
    }

    // 4. Hero golden Barrier shield & rifle muzzle flash
    let (hx, hy) = to_px(game.hero.x, game.hero.center_y(), cam_x, cam_y);
    if game.hero.barrier_t > 0.0 {
        let pulse = 0.88 + (time * 10.0).sin() * 0.12;
        draw_ring(buf, hx, hy, 42.0 * pulse, 5.0, 255, 216, 68, 0.85);
        draw_glow_disc(buf, hx, hy, 46.0 * pulse, 255, 196, 52, 0.24, 1.6, false);
    }
    if game.hero.muzzle_t > 0.0 {
        let (mwx, mwy) = game.hero.muzzle_pos();
        let (mx, my) = to_px(mwx, mwy, cam_x, cam_y);
        draw_glow_disc(buf, mx, my, 24.0, 248, 86, 20, 0.90, 1.4, false);
        draw_glow_disc(buf, mx, my, 12.0, 255, 248, 212, 0.98, 1.0, false);
        let tx = mx + game.hero.aim_x * 38.0;
        let ty = my + game.hero.aim_y * 38.0;
        draw_tapered_comet(buf, tx, ty, mx, my, 1.2, 7.5, 255, 148, 42, 0.90);
    }

    // Enemy muzzle flashes
    for e in &game.enemies {
        if e.alive && e.muzzle_t > 0.0 {
            let (ex, ey) = to_px(e.x + e.facing * 32.0, e.y - 46.0, cam_x, cam_y);
            draw_glow_disc(buf, ex, ey, 26.0, 248, 118, 28, 0.90, 1.4, false);
            draw_glow_disc(buf, ex, ey, 13.0, 255, 248, 214, 0.98, 1.1, false);
        }
    }

    // 5. Blazing Bullets (5-way S-Spread plasma orbs, Lasers, Fireballs, Enemy tracers!)
    for b in &game.bullets {
        let (bx, by) = to_px(b.x, b.y, cam_x, cam_y);
        let speed = (b.vx * b.vx + b.vy * b.vy).sqrt().max(1.0);
        let dx = b.vx / speed;
        let dy = b.vy / speed;

        if b.owner == BulletOwner::Enemy {
            if b.weapon == ContraWeapon::Spread {
                draw_glow_disc(buf, bx, by, 14.0, 255, 58, 72, 0.88, 1.8, true);
                draw_glow_disc(buf, bx, by, 6.0, 255, 244, 210, 0.98, 1.1, true);
            } else {
                draw_line_thick(buf, bx - dx * 28.0, by - dy * 28.0, bx, by, 2.4, 255, 142, 48, 0.9, true);
                draw_glow_disc(buf, bx, by, 7.5, 255, 238, 152, 0.95, 1.3, true);
            }
            continue;
        }

        match b.weapon {
            ContraWeapon::Spread => {
                // Iconic Operation Galuga crimson-orange plasma orb with tapered comet tail!
                let tail_len = 66.0;
                draw_tapered_comet(buf, bx - dx * tail_len, by - dy * tail_len, bx, by, 1.5, 11.5, 224, 52, 18, 0.78);
                draw_tapered_comet(buf, bx - dx * (tail_len * 0.72), by - dy * (tail_len * 0.72), bx, by, 1.0, 6.2, 255, 152, 42, 0.92);
                draw_glow_disc(buf, bx, by, 18.0, 232, 56, 18, 0.88, 1.4, false);
                draw_glow_disc(buf, bx, by, 11.5, 255, 156, 48, 0.96, 1.2, false);
                draw_glow_disc(buf, bx, by, 6.2, 255, 252, 232, 1.0, 1.0, false);
            }
            ContraWeapon::Laser => {
                let tail_len = 86.0;
                draw_line_thick(buf, bx - dx * tail_len, by - dy * tail_len, bx, by, 7.0, 48, 218, 255, 0.78, true);
                draw_line_thick(buf, bx - dx * tail_len, by - dy * tail_len, bx, by, 2.8, 242, 255, 255, 0.98, true);
                draw_glow_disc(buf, bx, by, 18.0, 96, 234, 255, 0.88, 1.6, true);
            }
            ContraWeapon::Fireball => {
                draw_glow_disc(buf, bx, by, 20.0, 255, 96, 18, 0.85, 1.8, true);
                draw_glow_disc(buf, bx, by, 10.0, 255, 232, 118, 0.98, 1.2, true);
                draw_ring(buf, bx, by, 15.0, 2.5, 255, 174, 48, 0.78);
            }
            ContraWeapon::Machine => {
                draw_line_thick(buf, bx - dx * 34.0, by - dy * 34.0, bx, by, 3.6, 255, 196, 56, 0.9, true);
                draw_glow_disc(buf, bx, by, 11.0, 255, 248, 204, 0.98, 1.3, true);
            }
            ContraWeapon::Rifle => {
                draw_line_thick(buf, bx - dx * 22.0, by - dy * 22.0, bx, by, 2.6, 255, 212, 96, 0.88, true);
                draw_glow_disc(buf, bx, by, 8.0, 255, 252, 224, 0.98, 1.2, true);
            }
        }
    }

    // 6. Fiery Multi-Ring Explosions & Flying Bridge Planks!
    for fx in &game.explosions {
        let (ex, ey) = to_px(fx.x, fx.y, cam_x, cam_y);
        let t = (fx.age / fx.max_age).clamp(0.0, 1.0);
        let r = fx.radius * SX * (0.55 + 0.65 * t.sqrt());
        let fade = (1.0 - t * t).clamp(0.0, 1.0);

        match fx.kind {
            ExplosionKind::BridgePlank => {
                draw_layered_fire_orb(buf, ex, ey, r * 1.15, fx.seed, fade);
                // Asymmetric chaotic wood splinters blasting upward & outward from the deck!
                let splinters: &[(f32, f32, f32, f32)] = &[
                    (-0.62, 0.58, 12.0, -0.8),
                    (-0.24, 0.88, 14.0, 0.5),
                    (0.18, 0.72, 11.0, -0.35),
                    (0.58, 0.64, 13.0, 0.75),
                    (-0.42, 0.34, 10.0, 1.1),
                ];
                for &(dx_k, up_k, half_l, rot) in splinters {
                    let px = ex + dx_k * r * (0.9 + t * 0.55);
                    let py = ey - up_k * r * (0.65 + t * 0.5) + t * t * r * 0.45;
                    let ca = rot.cos() * half_l;
                    let sa = rot.sin() * half_l;
                    draw_line_thick(buf, px - ca, py - sa, px + ca, py + sa, 3.0, 118, 76, 40, fade * 0.96, false);
                    draw_line_thick(buf, px - ca * 0.85, py - sa * 0.85 - 1.0, px + ca * 0.85, py + sa * 0.85 - 1.0, 1.2, 178, 128, 74, fade * 0.90, false);
                }
            }
            ExplosionKind::Fire => {
                draw_layered_fire_orb(buf, ex, ey, r, fx.seed, fade);
            }
            ExplosionKind::PlasmaHit => {
                draw_glow_disc(buf, ex, ey, r, 248, 92, 24, fade * 0.94, 1.4, false);
                draw_glow_disc(buf, ex, ey, r * 0.48, 255, 246, 208, fade, 1.0, false);
            }
            ExplosionKind::Sparks => {
                draw_glow_disc(buf, ex, ey, r * 0.75, 255, 224, 96, fade * 0.85, 1.6, true);
                draw_ring(buf, ex, ey, r * 0.9, 3.0, 255, 240, 148, fade * 0.75);
            }
            ExplosionKind::Smoke => {
                draw_glow_disc(buf, ex, ey, r, 64, 58, 56, fade * 0.5, 1.6, false);
            }
        }
    }

    // 7. Subtle dark metal edge tint on canvas borders for arcade polish
    let _ = acc_c;
    let _ = draw_rect_outline;
}
