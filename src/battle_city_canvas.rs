//! 《经典坦克大战 · Battle City》纯整数像素画布渲染器（416×416 = 208×208 NES 2× 整数放大，Nearest 采样）。
//! 零外部图片依赖，还原 brick/steel/bush/water/ice/eagle、双帧履带动画、像素爆炸暖光晕、道具闪标与砖墙立体 LOGO。

use crate::battle_city_game::{
    BattleCityGame, BcDir, BcPowerUpKind,
};
use crate::battle_city_levels::{
    get_tile, BcEnemyKind, BcTile, GRID_HALF,
};

pub const BC_CW: usize = 416;
pub const BC_CH: usize = 416;
pub const BC_SCALE: usize = 2; // 1 NES virtual px = 2×2 canvas px

const BG_RGB: [u8; 3] = [13, 16, 23];
const GRID_RGB: [u8; 3] = [26, 32, 44];

// ---------------------------------------------------------------------------
// Authentic FC Battle City 1985 / 1990 Pixel Art Matrices
// ---------------------------------------------------------------------------
const BRICK_8: [&str; 8] = [
    "HHHHHHHH",
    "BBRRBBDD",
    "BBRRBBDD",
    "MMMMMMMM",
    "HHHHMHHH",
    "RBBDBBRB",
    "RBBDBBRB",
    "MMMMMMMM",
];
const STEEL_8: [&str; 8] = [
    "LLLLLLLL",
    "LWWWWWWG",
    "LWSSSSDG",
    "LWSLLSDG",
    "LWSLLSDG",
    "LWSSSSDG",
    "LGGGGGGG",
    "DDDDDDDD",
];
const BUSH_8: [&str; 8] = [
    ".DG.LG..",
    "DLGLDGLD",
    "GLLGDLLG",
    ".GLGGLD.",
    "DGLGGGLD",
    "GLLDDGLG",
    "DGGLGLLD",
    ".D..GD..",
];
const WATER_8_A: [&str; 8] = [
    "BBBBCCBB",
    "BWWBBBBW",
    "BBBBBBBB",
    "CBBBBWWB",
    "BBCCBBBB",
    "BBBBBBBB",
    "WBBBBCCB",
    "BBWWBBBB",
];
const WATER_8_B: [&str; 8] = [
    "BBCCBBBB",
    "BBBBWWBB",
    "WBBBBCCB",
    "BBBBBBBB",
    "BBBBCCBB",
    "BWWBBBBW",
    "CBBBBWWB",
    "BBBBBBBB",
];
const ICE_8: [&str; 8] = [
    "WWLLSSLL",
    "WLLSSLLW",
    "LLSSLLWW",
    "LSSLLWWS",
    "SSLLWWSS",
    "SLLWWSSL",
    "LLWWSSLL",
    "LWWSSLLL",
];
const EAGLE_16: [&str; 16] = [
    "......YYYY......",
    ".....YYGGYY.....",
    "WWWW..YWWY..WWWW",
    "WGGWW.GGGG.WWGGW",
    "WGGGWWWWWWWWGGGW",
    ".WGGGYYYYYYGGGW.",
    ".WWGGYDDDDYGGWW.",
    "..WWGYYGGYYGWW..",
    "...WGYYYYYYGW...",
    "...WWGYYYYGWW...",
    "....WGGGGGGW....",
    "....WWGGGGWW....",
    "...WWDDDDDDWW...",
    "..WWGGGGGGGGWW..",
    ".WWWWYYYYYYWWWW.",
    ".DDDDDDDDDDDDDD.",
];
const EAGLE_DEAD_16: [&str; 16] = [
    "................",
    "..D..D....D..D..",
    ".DRR.DD..DD.RRD.",
    "..DRRRDDDDDRRD..",
    "...DGGDRRGGGD...",
    "..DDGDDDDDDGGD..",
    ".DRRDGDDGGDDRRD.",
    "..DDGGDRRGGDDD..",
    "...DGGDDRRGGD...",
    "..DRRDDDDDDRRD..",
    ".DDD..DDDD..DDD.",
    "..D..DRRRRD..D..",
    "....DRGDDGRD....",
    "...DDGGDDGGDD...",
    "..DDDDDDDDDDDD..",
    "................",
];

// 16×16 Detailed Tank Sprites (Base facing UP)
const TANK_PLAYER_0: [&str; 16] = [
    ".......BB.......",
    ".......BB.......",
    ".LLL...HH...LLL.",
    "LTTDL..BB..LDTTL",
    "LDDDL.HBBH.LDDDL",
    "LTTDLMBHHBMLDTTL",
    "LDDDLMBHHBMLDDDL",
    "LTTDLMBBBBMDDTTL",
    "LDDDLMBBBBMDDDDL",
    "LTTDLMMMMMMLDTTL",
    "LDDDTHBBBBHTDDDL",
    "LTTDL.HHHH.LDTTL",
    "LDDDL.DDDD.LDDDL",
    ".DDD........DDD.",
    "................",
    "................",
];
const TANK_PLAYER_LV3: [&str; 16] = [
    ".......HH.......",
    "......HBBH......",
    ".LLL..HBBH..LLL.",
    "LTTDL.HBBH.LDTTL",
    "LDDDTHHBBHHTDDDL",
    "LTTDLMMLLMMLDTTL",
    "LDDDLMBBBBMDDDDL",
    "LTTDLMBHHBMLDTTL",
    "LDDDLMBHHBMLDDDL",
    "LTTDLMBHHBMLDTTL",
    "LDDDLMBBBBMDDDDL",
    "LTTDLMMMMMMLDTTL",
    "LDDDTHBBBBHTDDDL",
    "LTTDL.HHHH.LDTTL",
    ".DDD........DDD.",
    "................",
];
const TANK_BASIC: [&str; 16] = [
    ".......LL.......",
    ".......BB.......",
    "..LL...BB...LL..",
    ".LTTL..BB..LTTL.",
    ".LDDL.HHHH.LDDL.",
    ".LTTLHBBBBHLTTL.",
    ".LDDLHBMHBHLDDL.",
    ".LTTLHBMHBHLTTL.",
    ".LDDLHBMHBHLDDL.",
    ".LTTLHBBBBHLTTL.",
    ".LDDL.MMMM.LDDL.",
    ".LTTL.DDDD.LTTL.",
    ".LDDL......LDDL.",
    "..DD........DD..",
    "................",
    "................",
];
const TANK_FAST: [&str; 16] = [
    ".......HH.......",
    ".......BB.......",
    ".......BB.......",
    "..LL..HBBH..LL..",
    ".LTTL.HBBH.LTTL.",
    ".LDDLHBBBBHLDDL.",
    ".LTTLHBMHBHLTTL.",
    ".LDDLHBMHBHLDDL.",
    ".LTTLHBBBBHLTTL.",
    ".LDDLHMMMMHLDDL.",
    ".LTTL.HBBH.LTTL.",
    ".LDDL.DDDD.LDDL.",
    "..DD........DD..",
    "................",
    "................",
    "................",
];
const TANK_RAPID: [&str; 16] = [
    "......HHHH......",
    "......HBBH......",
    ".LLL..HBBH..LLL.",
    "LTTDL.HBBH.LDTTL",
    "LDDDLHBBBBHLDDDL",
    "LTTDLMBHHBMLDTTL",
    "LDDDLMBHHBMLDDDL",
    "LTTDLMBBBBMDDTTL",
    "LDDDLMMMMMMLDDDL",
    "LTTDLHBBBBHLDTTL",
    "LDDDL.DDDD.LDDDL",
    "LTTDL......LDTTL",
    ".DDD........DDD.",
    "................",
    "................",
    "................",
];
const TANK_HEAVY: [&str; 16] = [
    "......HHHH......",
    "......HBBH......",
    "LLLL..HBBH..LLLL",
    "LTTDLHHBBHHLTTDL",
    "LDDDLBBBBBBMDDDL",
    "LTTDLBHYYHBMTTDL",
    "LDDDLBHYYHBMDDDL",
    "LTTDLBHHHBBMTTDL",
    "LDDDLBBBBBBMDDDL",
    "LTTDLMMMMMMMTTDL",
    "LDDDLHHBBHHMDDDL",
    "LTTDLDDDDDDLTTDL",
    "DDDD........DDDD",
    "................",
    "................",
    "................",
];

// Power-ups & UI pixel icons
const STAR_PU_16: [&str; 16] = [
    "DDDDDDDDDDDDDDDD",
    "DWWWWWWWWWWWWWWD",
    "DWBBBBBBBBBBBBWD",
    "DWBBBBBYYBBBBBWD",
    "DWBBBBBYYBBBBBWD",
    "DWBBBBYYYYBBBBWD",
    "DWYYYYYYYYYYYYWD",
    "DWBYYYYYYHYYYBWD",
    "DWBBBYYYYYYBBBWD",
    "DWBBBYYYYYYBBBWD",
    "DWBBYYYBBYYYBBWD",
    "DWBYYBBBBBBYYBWD",
    "DWBBBBBBBBBBBBWD",
    "DWBBBBBBBBBBBBWD",
    "DWWWWWWWWWWWWWWD",
    "DDDDDDDDDDDDDDDD",
];
const SHIELD_12: [&str; 12] = [
    "...CCCCCC...",
    "..CHHHHWWC..",
    ".CHWWBBWWHC.",
    ".CHWBBBBWHC.",
    ".CHWBBBBWHC.",
    "..CWBBBBWC..",
    "..CWBBBBWC..",
    "...CWBWWC...",
    "...CWBBWC...",
    "....CWWC....",
    ".....CC.....",
    "............",
];
const SHOVEL_12: [&str; 12] = [
    "......YYY...",
    ".....YHHY...",
    "....YHY.Y...",
    "...YHY..Y...",
    "..YHY...Y...",
    ".YSSY.......",
    "YSSSSY......",
    "YSSSSY......",
    ".YSSY.......",
    "..YY........",
    "............",
    "............",
];
const CLOCK_12: [&str; 12] = [
    "...YYYYYY...",
    "..YHHHHWWY..",
    ".YHWBBBBWYY.",
    ".YHBBYBBBHY.",
    ".YWBBYBBBHY.",
    ".YWBBYYYBHY.",
    ".YWBBBBBBHY.",
    ".YWBBBBBBHY.",
    "..YWWBBBBY..",
    "...YYYYYY...",
    "............",
    "............",
];
const BOMB_12: [&str; 12] = [
    ".......HRY..",
    "......HR..R.",
    ".....YY.....",
    "...DDDDDD...",
    "..DDSSSSDD..",
    ".DDSHHSSSDD.",
    ".DDSHSSSSDD.",
    ".DDSSSSSSDD.",
    "..DDSSSSDD..",
    "...DDDDDD...",
    "............",
    "............",
];
const BOAT_12: [&str; 12] = [
    ".....WW.....",
    "....WWWW....",
    "....WWCC....",
    ".....BB.....",
    ".YYYYYYYYYY.",
    "YYBBBBBBBBYY",
    ".YCCCCCCCCY.",
    "..YYYYYYYY..",
    "............",
    "............",
    "............",
    "............",
];
const MINI_ENEMY_8: [&str; 8] = [
    "D..GG..D",
    "D.RRRR.D",
    "DRRHHHRD",
    "DRRRRRRD",
    "DRRHHHRD",
    "D.RRRR.D",
    "D..RR..D",
    "........",
];
const FLAG_14: [&str; 14] = [
    ".RR...........",
    ".RRRRRR.......",
    ".RRRRRRRRRR...",
    ".RRRRRRRRRRRRR",
    ".RRRRRRRRRR...",
    ".RRRRRR.......",
    ".RR...........",
    ".DD...........",
    ".DD...........",
    ".DD...........",
    ".DD...........",
    "DDDDDD........",
    "WWWWWW........",
    "..............",
];
const SPEAKER_ON_12: [&str; 12] = [
    "......W...W.",
    ".....WW..W.W",
    "..WWWWWW...W",
    ".WWWWWWW.W.W",
    ".WWWWWWW.W.W",
    ".WWWWWWW.W.W",
    ".WWWWWWW.W.W",
    "..WWWWWW...W",
    ".....WW..W.W",
    "......W...W.",
    "............",
    "............",
];
const SPEAKER_OFF_12: [&str; 12] = [
    "......W.....",
    ".....WW.R..R",
    "..WWWWW..RR.",
    ".WWWWWW..RR.",
    ".WWWWWW.R..R",
    ".WWWWWW.....",
    ".WWWWWW.....",
    "..WWWWW.....",
    ".....WW.....",
    "......W.....",
    "............",
    "............",
];

// Simple 3×5 pixel digits & '+' for floating combat score popups (+100..+500)
fn digit_3x5(ch: char) -> [&'static str; 5] {
    match ch {
        '0' => ["111", "101", "101", "101", "111"],
        '1' => ["010", "110", "010", "010", "111"],
        '2' => ["111", "001", "111", "100", "111"],
        '3' => ["111", "001", "111", "001", "111"],
        '4' => ["101", "101", "111", "001", "001"],
        '5' => ["111", "100", "111", "001", "111"],
        '+' => ["000", "010", "111", "010", "000"],
        _ => ["000", "000", "000", "000", "000"],
    }
}

// Color palettes
#[derive(Clone, Copy)]
struct TankPal {
    h: [u8; 4],
    b: [u8; 4],
    m: [u8; 4],
    y: [u8; 4],
    l: [u8; 4],
    t: [u8; 4],
    d: [u8; 4],
}

const PAL_GOLD: TankPal = TankPal {
    h: [255, 240, 152, 255],
    b: [236, 174, 34, 255],
    m: [182, 118, 16, 255],
    y: [255, 250, 210, 255],
    l: [252, 224, 128, 255],
    t: [198, 134, 24, 255],
    d: [118, 72, 8, 255],
};
const PAL_GREY: TankPal = TankPal {
    h: [244, 248, 252, 255],
    b: [188, 196, 208, 255],
    m: [124, 134, 148, 255],
    y: [255, 255, 255, 255],
    l: [222, 228, 236, 255],
    t: [152, 160, 174, 255],
    d: [76, 82, 92, 255],
};
const PAL_FAST: TankPal = TankPal {
    h: [238, 244, 255, 255],
    b: [166, 186, 222, 255],
    m: [102, 124, 162, 255],
    y: [255, 255, 255, 255],
    l: [214, 228, 246, 255],
    t: [132, 152, 186, 255],
    d: [64, 78, 108, 255],
};
const PAL_RAPID: TankPal = TankPal {
    h: [255, 238, 214, 255],
    b: [222, 174, 118, 255],
    m: [162, 108, 56, 255],
    y: [255, 244, 196, 255],
    l: [244, 212, 168, 255],
    t: [182, 128, 72, 255],
    d: [96, 62, 30, 255],
};
const PAL_HEAVY_GREEN: TankPal = TankPal {
    h: [176, 242, 172, 255],
    b: [62, 182, 86, 255],
    m: [28, 122, 48, 255],
    y: [252, 218, 86, 255],
    l: [144, 214, 140, 255],
    t: [42, 146, 64, 255],
    d: [18, 72, 30, 255],
};
const PAL_HEAVY_GOLD: TankPal = TankPal {
    h: [255, 244, 176, 255],
    b: [222, 182, 48, 255],
    m: [148, 112, 18, 255],
    y: [255, 255, 220, 255],
    l: [246, 218, 118, 255],
    t: [182, 142, 34, 255],
    d: [96, 68, 8, 255],
};
const PAL_RED_BONUS: TankPal = TankPal {
    h: [255, 164, 172, 255],
    b: [236, 56, 62, 255],
    m: [162, 24, 32, 255],
    y: [255, 232, 152, 255],
    l: [255, 124, 132, 255],
    t: [204, 42, 48, 255],
    d: [108, 14, 20, 255],
};

#[inline]
fn put_px(buf: &mut [u8], w: usize, h: usize, x: i32, y: i32, c: [u8; 4]) {
    if c[3] == 0 || x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return;
    }
    let idx = (y as usize * w + x as usize) * 4;
    if c[3] == 255 {
        buf[idx] = c[0];
        buf[idx + 1] = c[1];
        buf[idx + 2] = c[2];
        buf[idx + 3] = 255;
    } else {
        let sa = c[3] as u32;
        let inv = 255 - sa;
        buf[idx] = ((c[0] as u32 * sa + buf[idx] as u32 * inv) / 255) as u8;
        buf[idx + 1] = ((c[1] as u32 * sa + buf[idx + 1] as u32 * inv) / 255) as u8;
        buf[idx + 2] = ((c[2] as u32 * sa + buf[idx + 2] as u32 * inv) / 255) as u8;
        buf[idx + 3] = 255;
    }
}

#[inline]
fn fill_rect(buf: &mut [u8], w: usize, h: usize, x0: i32, y0: i32, rw: i32, rh: i32, c: [u8; 4]) {
    let sx0 = x0.max(0);
    let sy0 = y0.max(0);
    let sx1 = (x0 + rw).min(w as i32);
    let sy1 = (y0 + rh).min(h as i32);
    for y in sy0..sy1 {
        for x in sx0..sx1 {
            put_px(buf, w, h, x, y, c);
        }
    }
}

fn fill_glow_circle(buf: &mut [u8], w: usize, h: usize, cx: f32, cy: f32, r: f32, rgb: [u8; 3], max_a: f32) {
    let x0 = (cx - r).floor().max(0.0) as i32;
    let x1 = (cx + r).ceil().min(w as f32 - 1.0) as i32;
    let y0 = (cy - r).floor().max(0.0) as i32;
    let y1 = (cy + r).ceil().min(h as f32 - 1.0) as i32;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let d = (x as f32 + 0.5 - cx).hypot(y as f32 + 0.5 - cy) / r.max(1.0);
            if d < 1.0 {
                let fall = (1.0 - d * d).powf(1.5);
                put_px(buf, w, h, x, y, [rgb[0], rgb[1], rgb[2], (max_a * fall) as u8]);
            }
        }
    }
}

fn blit_matrix(
    buf: &mut [u8],
    bw: usize,
    bh: usize,
    rows: &[&str],
    x0: i32,
    y0: i32,
    scale: usize,
    dir: BcDir,
    map_ch: impl Fn(char) -> Option<[u8; 4]>,
) {
    let sh = rows.len();
    let sw = rows[0].len();
    for ry in 0..sh {
        let bytes = rows[ry].as_bytes();
        for rx in 0..sw {
            let ch = bytes[rx] as char;
            let Some(col) = map_ch(ch) else { continue };
            let (tx, ty) = match dir {
                BcDir::Up => (rx, ry),
                BcDir::Right => (sh - 1 - ry, rx),
                BcDir::Down => (sw - 1 - rx, sh - 1 - ry),
                BcDir::Left => (ry, sw - 1 - rx),
            };
            let px = x0 + (tx * scale) as i32;
            let py = y0 + (ty * scale) as i32;
            fill_rect(buf, bw, bh, px, py, scale as i32, scale as i32, col);
        }
    }
}

#[inline]
fn brick_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'H' => Some([236, 134, 68, 255]),
        'B' => Some([184, 72, 24, 255]),
        'R' => Some([208, 92, 34, 255]),
        'D' => Some([126, 38, 12, 255]),
        'M' => Some([76, 62, 58, 255]),
        _ => None,
    }
}

#[inline]
fn steel_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'L' => Some([232, 238, 246, 255]),
        'W' => Some([196, 204, 214, 255]),
        'S' => Some([146, 154, 166, 255]),
        'G' => Some([108, 114, 124, 255]),
        'D' => Some([68, 72, 82, 255]),
        _ => None,
    }
}

#[inline]
fn bush_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'L' => Some([124, 224, 78, 245]),
        'G' => Some([56, 156, 36, 242]),
        'D' => Some([24, 88, 18, 238]),
        _ => None,
    }
}

#[inline]
fn water_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'B' => Some([30, 74, 198, 255]),
        'C' => Some([62, 126, 238, 255]),
        'W' => Some([152, 218, 255, 255]),
        _ => None,
    }
}

#[inline]
fn ice_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'W' => Some([222, 238, 248, 255]),
        'L' => Some([178, 204, 224, 255]),
        'S' => Some([136, 164, 188, 255]),
        _ => None,
    }
}

#[inline]
fn eagle_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'Y' => Some([246, 208, 72, 255]),
        'W' => Some([236, 238, 242, 255]),
        'G' => Some([146, 154, 168, 255]),
        'D' => Some([76, 82, 92, 255]),
        'R' => Some([216, 68, 42, 255]),
        _ => None,
    }
}

#[inline]
fn tank_color(ch: char, pal: &TankPal, tread_alt: bool) -> Option<[u8; 4]> {
    match ch {
        'H' => Some(pal.h),
        'B' => Some(pal.b),
        'M' => Some(pal.m),
        'Y' => Some(pal.y),
        'L' => Some(if tread_alt { pal.t } else { pal.l }),
        'T' => Some(if tread_alt { pal.l } else { pal.t }),
        'D' => Some(pal.d),
        _ => None,
    }
}

fn draw_tank(buf: &mut [u8], x: f32, y: f32, dir: BcDir, rows: &[&str], pal: &TankPal, tread_alt: bool) {
    let px = (x * BC_SCALE as f32).round() as i32;
    let py = (y * BC_SCALE as f32).round() as i32;
    blit_matrix(buf, BC_CW, BC_CH, rows, px, py, BC_SCALE, dir, |ch| {
        tank_color(ch, pal, tread_alt)
    });
}

fn draw_shield_ring(buf: &mut [u8], cx: f32, cy: f32, anim: f32) {
    let scx = cx * BC_SCALE as f32;
    let scy = cy * BC_SCALE as f32;
    fill_glow_circle(buf, BC_CW, BC_CH, scx, scy, 26.0, [72, 198, 255], 58.0);
    let r = 20.5f32;
    let flash = ((anim * 16.0) as i32) & 1;
    for i in 0..24 {
        let ang = i as f32 * std::f32::consts::TAU / 24.0;
        let px = (scx + ang.cos() * r).round() as i32;
        let py = (scy + ang.sin() * r).round() as i32;
        let col = if (i + flash) % 2 == 0 {
            [222, 248, 255, 255]
        } else {
            [84, 206, 255, 240]
        };
        fill_rect(buf, BC_CW, BC_CH, px - 2, py - 2, 4, 4, col);
    }
}

fn draw_spawn_star(buf: &mut [u8], x: f32, y: f32, anim: f32) {
    let cx = (x + 8.0) * BC_SCALE as f32;
    let cy = (y + 8.0) * BC_SCALE as f32;
    let pulse = 0.72 + 0.28 * (anim * 16.0).sin().abs();
    let r = (14.0 * pulse) as i32;
    fill_glow_circle(buf, BC_CW, BC_CH, cx, cy, r as f32 * 1.4, [196, 232, 255], 112.0);
    let icx = cx.round() as i32;
    let icy = cy.round() as i32;
    fill_rect(buf, BC_CW, BC_CH, icx - r, icy - 2, r * 2, 4, [244, 252, 255, 255]);
    fill_rect(buf, BC_CW, BC_CH, icx - 2, icy - r, 4, r * 2, [244, 252, 255, 255]);
    fill_rect(buf, BC_CW, BC_CH, icx - 5, icy - 5, 10, 10, [138, 214, 255, 255]);
    fill_rect(buf, BC_CW, BC_CH, icx - 3, icy - 3, 6, 6, [255, 255, 255, 255]);
}

fn draw_explosion(buf: &mut [u8], x: f32, y: f32, progress: f32, large: bool) {
    let cx = x * BC_SCALE as f32;
    let cy = y * BC_SCALE as f32;
    let max_r = if large { 24.0 } else { 11.0 };
    let rad = (max_r * (0.45 + 0.65 * (progress * std::f32::consts::PI).sin())).max(3.0);
    let glow_a = if large { 128.0 } else { 90.0 } * (1.0 - progress * 0.5);
    fill_glow_circle(buf, BC_CW, BC_CH, cx, cy, rad * 1.55, [255, 132, 34], glow_a);

    let icx = cx.round() as i32;
    let icy = cy.round() as i32;
    let layers: [(f32, [u8; 4]); 4] = [
        (rad, [186, 42, 16, 255]),
        (rad * 0.78, [242, 118, 24, 255]),
        (rad * 0.54, [255, 206, 56, 255]),
        (rad * 0.28, [255, 250, 224, 255]),
    ];
    for (lr, col) in layers {
        let ir = lr.round() as i32;
        let step = 4;
        for gy in (-ir..=ir).step_by(step) {
            for gx in (-ir..=ir).step_by(step) {
                if gx * gx + gy * gy <= ir * ir {
                    fill_rect(buf, BC_CW, BC_CH, icx + gx - 2, icy + gy - 2, 4, 4, col);
                }
            }
        }
    }
}

fn draw_powerup(buf: &mut [u8], kind: BcPowerUpKind, x: f32, y: f32, anim: f32) {
    let px = (x * BC_SCALE as f32).round() as i32;
    let py = (y * BC_SCALE as f32).round() as i32;
    if ((anim * 8.0) as i32) % 4 == 3 {
        return; // classic blink
    }
    fill_glow_circle(buf, BC_CW, BC_CH, (px + 16) as f32, (py + 16) as f32, 24.0, [255, 224, 72], 112.0);
    // Crisp framed badge backing
    fill_rect(buf, BC_CW, BC_CH, px, py, 32, 32, [42, 42, 52, 255]);
    fill_rect(buf, BC_CW, BC_CH, px + 2, py + 2, 28, 28, [244, 248, 255, 255]);
    fill_rect(buf, BC_CW, BC_CH, px + 4, py + 4, 24, 24, [28, 56, 124, 255]);

    match kind {
        BcPowerUpKind::Star => {
            blit_matrix(buf, BC_CW, BC_CH, &STAR_PU_16, px, py, 2, BcDir::Up, pu_star_color);
        }
        BcPowerUpKind::Helmet => {
            blit_matrix(buf, BC_CW, BC_CH, &SHIELD_12, px + 4, py + 4, 2, BcDir::Up, shield_color);
        }
        BcPowerUpKind::Shovel => {
            blit_matrix(buf, BC_CW, BC_CH, &SHOVEL_12, px + 4, py + 4, 2, BcDir::Up, shovel_color);
        }
        BcPowerUpKind::Clock => {
            blit_matrix(buf, BC_CW, BC_CH, &CLOCK_12, px + 4, py + 4, 2, BcDir::Up, clock_color);
        }
        BcPowerUpKind::Bomb => {
            blit_matrix(buf, BC_CW, BC_CH, &BOMB_12, px + 4, py + 4, 2, BcDir::Up, bomb_color);
        }
        BcPowerUpKind::ExtraLife => {
            blit_matrix(buf, BC_CW, BC_CH, &TANK_PLAYER_0, px + 4, py + 4, 1, BcDir::Up, |ch| {
                tank_color(ch, &PAL_GOLD, false)
            });
            blit_matrix(buf, BC_CW, BC_CH, &TANK_PLAYER_0, px + 8, py + 8, 1, BcDir::Up, |ch| {
                tank_color(ch, &PAL_GOLD, false)
            });
        }
        BcPowerUpKind::Pistol => {
            blit_matrix(buf, BC_CW, BC_CH, &TANK_PLAYER_LV3, px, py, 2, BcDir::Up, |ch| {
                tank_color(ch, &PAL_RED_BONUS, false)
            });
        }
        BcPowerUpKind::Boat => {
            blit_matrix(buf, BC_CW, BC_CH, &BOAT_12, px + 4, py + 4, 2, BcDir::Up, boat_color);
        }
    }
}

fn draw_score_popup(buf: &mut [u8], text: &str, cx: f32, cy: f32) {
    let sc = 2usize;
    let total_w = text.len() * (3 * sc + sc);
    let mut cur_x = (cx * BC_SCALE as f32 - total_w as f32 * 0.5).round() as i32;
    let y0 = (cy * BC_SCALE as f32 - 5.0).round() as i32;
    for ch in text.chars() {
        let pat = digit_3x5(ch);
        for (ry, row) in pat.iter().enumerate() {
            for (rx, b) in row.bytes().enumerate() {
                if b == b'1' {
                    let px = cur_x + (rx * sc) as i32;
                    let py = y0 + (ry * sc) as i32;
                    fill_rect(buf, BC_CW, BC_CH, px - 1, py - 1, sc as i32 + 2, sc as i32 + 2, [48, 18, 6, 255]);
                }
            }
        }
        for (ry, row) in pat.iter().enumerate() {
            for (rx, b) in row.bytes().enumerate() {
                if b == b'1' {
                    let px = cur_x + (rx * sc) as i32;
                    let py = y0 + (ry * sc) as i32;
                    fill_rect(buf, BC_CW, BC_CH, px, py, sc as i32, sc as i32, [255, 250, 210, 255]);
                }
            }
        }
        cur_x += (3 * sc + sc) as i32;
    }
}

#[inline]
fn pu_star_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'D' => Some([42, 42, 52, 255]),
        'W' => Some([244, 248, 255, 255]),
        'B' => Some([28, 56, 124, 255]),
        'Y' => Some([255, 214, 52, 255]),
        'H' => Some([255, 250, 210, 255]),
        _ => None,
    }
}
#[inline]
fn shield_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'C' => Some([34, 86, 148, 255]),
        'H' => Some([222, 248, 255, 255]),
        'W' => Some([146, 224, 255, 255]),
        'B' => Some([58, 166, 242, 255]),
        _ => None,
    }
}
#[inline]
fn shovel_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'Y' => Some([236, 186, 56, 255]),
        'H' => Some([255, 240, 164, 255]),
        'S' => Some([204, 216, 232, 255]),
        _ => None,
    }
}
#[inline]
fn clock_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'Y' => Some([236, 186, 56, 255]),
        'H' => Some([255, 244, 184, 255]),
        'W' => Some([236, 244, 255, 255]),
        'B' => Some([38, 62, 114, 255]),
        _ => None,
    }
}
#[inline]
fn bomb_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'D' => Some([24, 26, 32, 255]),
        'S' => Some([88, 96, 112, 255]),
        'H' => Some([214, 224, 240, 255]),
        'R' => Some([242, 76, 48, 255]),
        'Y' => Some([255, 224, 72, 255]),
        _ => None,
    }
}
#[inline]
fn boat_color(ch: char) -> Option<[u8; 4]> {
    match ch {
        'W' => Some([244, 248, 255, 255]),
        'C' => Some([112, 204, 255, 255]),
        'B' => Some([42, 116, 212, 255]),
        'Y' => Some([246, 198, 62, 255]),
        _ => None,
    }
}

/// Render static tile map preview (used on Title screen, Stage Select & Map Editor!).
pub fn render_tiles_preview(buf: &mut [u8], tiles: &[BcTile; GRID_HALF * GRID_HALF], anim: f32, show_spawns: bool) {
    // 1. Deep #0D1017 background + subtle 1px lane grid seams
    for y in 0..BC_CH {
        let on_h = y > 0 && y % 32 == 0;
        for x in 0..BC_CW {
            let on_v = x > 0 && x % 32 == 0;
            let rgb = if on_h || on_v { GRID_RGB } else { BG_RGB };
            let idx = (y * BC_CW + x) * 4;
            buf[idx] = rgb[0];
            buf[idx + 1] = rgb[1];
            buf[idx + 2] = rgb[2];
            buf[idx + 3] = 255;
        }
    }

    let water_mat = if ((anim * 2.5) as i32) % 2 == 0 {
        &WATER_8_A
    } else {
        &WATER_8_B
    };

    for r in 0..GRID_HALF {
        for c in 0..GRID_HALF {
            let t = get_tile(tiles, c, r);
            let px = (c * 16) as i32;
            let py = (r * 16) as i32;
            match t {
                BcTile::Brick => blit_matrix(buf, BC_CW, BC_CH, &BRICK_8, px, py, 2, BcDir::Up, brick_color),
                BcTile::Steel => blit_matrix(buf, BC_CW, BC_CH, &STEEL_8, px, py, 2, BcDir::Up, steel_color),
                BcTile::Water => blit_matrix(buf, BC_CW, BC_CH, water_mat, px, py, 2, BcDir::Up, water_color),
                BcTile::Ice => blit_matrix(buf, BC_CW, BC_CH, &ICE_8, px, py, 2, BcDir::Up, ice_color),
                _ => {}
            }
        }
    }

    // Eagle HQ 2×2 core
    let e_tile = get_tile(tiles, 12, 24);
    let eagle_mat = if e_tile == BcTile::EagleDead { &EAGLE_DEAD_16 } else { &EAGLE_16 };
    blit_matrix(buf, BC_CW, BC_CH, eagle_mat, 12 * 16, 24 * 16, 2, BcDir::Up, eagle_color);

    if show_spawns {
        draw_tank(buf, 8.0 * 8.0, 24.0 * 8.0, BcDir::Up, &TANK_PLAYER_LV3, &PAL_GOLD, false);
        draw_tank(buf, 0.0, 2.0 * 8.0, BcDir::Down, &TANK_BASIC, &PAL_GREY, false);
        draw_tank(buf, 12.0 * 8.0, 2.0 * 8.0, BcDir::Down, &TANK_HEAVY, &PAL_HEAVY_GREEN, false);
        draw_tank(buf, 24.0 * 8.0, 2.0 * 8.0, BcDir::Down, &TANK_BASIC, &PAL_RED_BONUS, false);
    }

    // Forest bushes drawn on top
    for r in 0..GRID_HALF {
        for c in 0..GRID_HALF {
            if get_tile(tiles, c, r) == BcTile::Bush {
                let px = (c * 16) as i32;
                let py = (r * 16) as i32;
                blit_matrix(buf, BC_CW, BC_CH, &BUSH_8, px, py, 2, BcDir::Up, bush_color);
            }
        }
    }
}

/// Full live Battle City frame into `416×416` RGBA buffer.
pub fn render_battle_frame(buf: &mut [u8], g: &BattleCityGame) {
    // 1. Background & base terrain (except Bush canopy)
    for y in 0..BC_CH {
        let on_h = y > 0 && y % 32 == 0;
        for x in 0..BC_CW {
            let on_v = x > 0 && x % 32 == 0;
            let rgb = if on_h || on_v { GRID_RGB } else { BG_RGB };
            let idx = (y * BC_CW + x) * 4;
            buf[idx] = rgb[0];
            buf[idx + 1] = rgb[1];
            buf[idx + 2] = rgb[2];
            buf[idx + 3] = 255;
        }
    }

    let water_mat = if ((g.anim_time * 2.5) as i32) % 2 == 0 {
        &WATER_8_A
    } else {
        &WATER_8_B
    };
    for r in 0..GRID_HALF {
        for c in 0..GRID_HALF {
            let t = get_tile(&g.tiles, c, r);
            let px = (c * 16) as i32;
            let py = (r * 16) as i32;
            match t {
                BcTile::Brick => blit_matrix(buf, BC_CW, BC_CH, &BRICK_8, px, py, 2, BcDir::Up, brick_color),
                BcTile::Steel => blit_matrix(buf, BC_CW, BC_CH, &STEEL_8, px, py, 2, BcDir::Up, steel_color),
                BcTile::Water => blit_matrix(buf, BC_CW, BC_CH, water_mat, px, py, 2, BcDir::Up, water_color),
                BcTile::Ice => blit_matrix(buf, BC_CW, BC_CH, &ICE_8, px, py, 2, BcDir::Up, ice_color),
                _ => {}
            }
        }
    }

    // 2. Eagle HQ
    let eagle_mat = if g.eagle_destroyed { &EAGLE_DEAD_16 } else { &EAGLE_16 };
    blit_matrix(buf, BC_CW, BC_CH, eagle_mat, 12 * 16, 24 * 16, 2, BcDir::Up, eagle_color);

    // 3. Enemy Spawn Twinkle Stars
    for st in &g.spawn_stars {
        draw_spawn_star(buf, st.x, st.y, g.anim_time);
    }

    // 4. Player tank + boat aura + shield ring
    if g.player.alive {
        if g.player.boat_shield {
            let cx = (g.player.x + 8.0) * BC_SCALE as f32;
            let cy = (g.player.y + 8.0) * BC_SCALE as f32;
            fill_glow_circle(buf, BC_CW, BC_CH, cx, cy, 24.0, [62, 174, 255], 76.0);
        }
        let rows = if g.player.tier >= 2 { &TANK_PLAYER_LV3 } else { &TANK_PLAYER_0 };
        let tread_alt = ((g.player.tread_phase) as i32) & 1 == 1;
        draw_tank(buf, g.player.x, g.player.y, g.player.dir, rows, &PAL_GOLD, tread_alt);
        if g.player.shield_timer > 0.0 {
            draw_shield_ring(buf, g.player.x + 8.0, g.player.y + 8.0, g.anim_time);
        }
    }

    // 5. Enemy tanks (4 classic archetypes + flashing red bonus tank!)
    let flash_bonus = ((g.anim_time * 9.0) as i32) & 1 == 0;
    for e in &g.enemies {
        let (rows, base_pal) = match e.kind {
            BcEnemyKind::Basic => (&TANK_BASIC, &PAL_GREY),
            BcEnemyKind::Fast => (&TANK_FAST, &PAL_FAST),
            BcEnemyKind::Rapid => (&TANK_RAPID, &PAL_RAPID),
            BcEnemyKind::Heavy => (
                &TANK_HEAVY,
                match e.hp {
                    4 => &PAL_HEAVY_GREEN,
                    3 => &PAL_HEAVY_GOLD,
                    2 => &PAL_GREY,
                    _ => &PAL_FAST,
                },
            ),
        };
        let pal = if e.is_bonus && flash_bonus { &PAL_RED_BONUS } else { base_pal };
        let tread_alt = ((e.tread_phase) as i32) & 1 == 1;
        draw_tank(buf, e.x, e.y, e.dir, rows, pal, tread_alt);
    }

    // 6. Tracer Bullets
    for b in &g.bullets {
        let bx = (b.x * BC_SCALE as f32).round() as i32;
        let by = (b.y * BC_SCALE as f32).round() as i32;
        if b.friendly {
            fill_glow_circle(buf, BC_CW, BC_CH, bx as f32, by as f32, 11.0, [255, 206, 82], 122.0);
        }
        let (bw, bh) = if b.dir.is_horizontal() { (8, 5) } else { (5, 8) };
        let col = if b.friendly { [255, 252, 230, 255] } else { [255, 224, 148, 255] };
        fill_rect(buf, BC_CW, BC_CH, bx - bw / 2, by - bh / 2, bw, bh, col);
    }

    // 7. Forest canopy drawn OVER tanks & bullets for authentic stealth cover!
    for r in 0..GRID_HALF {
        for c in 0..GRID_HALF {
            if get_tile(&g.tiles, c, r) == BcTile::Bush {
                let px = (c * 16) as i32;
                let py = (r * 16) as i32;
                blit_matrix(buf, BC_CW, BC_CH, &BUSH_8, px, py, 2, BcDir::Up, bush_color);
            }
        }
    }

    // 8. Explosions, Power-ups & Floating Score Popups
    for ex in &g.explosions {
        let prog = (1.0 - ex.timer / ex.duration.max(0.01)).clamp(0.0, 1.0);
        draw_explosion(buf, ex.x, ex.y, prog, ex.large);
    }
    for pu in &g.powerups {
        draw_powerup(buf, pu.kind, pu.x, pu.y, g.anim_time);
    }
    for pop in &g.popups {
        draw_score_popup(buf, &pop.text, pop.x, pop.y);
    }
}

// ---------------------------------------------------------------------------
// Startup Pixel-Art UI Icon Generators (Zero External Asset Files!)
// ---------------------------------------------------------------------------
fn glyph_5x5(ch: char) -> [&'static str; 5] {
    match ch {
        'B' => ["11110", "10001", "11110", "10001", "11110"],
        'A' => ["01110", "10001", "11111", "10001", "10001"],
        'T' => ["11111", "00100", "00100", "00100", "00100"],
        'L' => ["10000", "10000", "10000", "10000", "11111"],
        'E' => ["11111", "10000", "11110", "10000", "11111"],
        'C' => ["01111", "10000", "10000", "10000", "01111"],
        'I' => ["11111", "00100", "00100", "00100", "11111"],
        'Y' => ["10001", "01010", "00100", "00100", "00100"],
        _ => ["00000", "00000", "00000", "00000", "00000"],
    }
}

/// Sculpted pixel-brick `BATTLE` / `CITY` masonry logo (`580×190` RGBA) matching `design_tank_01_title.png`!
pub fn render_brick_logo_rgba() -> (usize, usize, Vec<u8>) {
    let w = 580usize;
    let h = 190usize;
    let mut buf = vec![0u8; w * h * 4];
    let cell = 16usize;

    let draw_word = |buf: &mut [u8], word: &str, top_y: i32| {
        let cols = word.len() * 6 - 1;
        let start_x = ((w - cols * cell) / 2) as i32;
        // Shadow pass
        for (li, ch) in word.chars().enumerate() {
            let pat = glyph_5x5(ch);
            for (r, row) in pat.iter().enumerate() {
                for (c, b) in row.bytes().enumerate() {
                    if b == b'1' {
                        let px = start_x + ((li * 6 + c) * cell) as i32 + 4;
                        let py = top_y + (r * cell) as i32 + 5;
                        fill_rect(buf, w, h, px, py, cell as i32, cell as i32, [62, 18, 8, 255]);
                    }
                }
            }
        }
        // Brick masonry pass + top bevel highlight
        for (li, ch) in word.chars().enumerate() {
            let pat = glyph_5x5(ch);
            for (r, row) in pat.iter().enumerate() {
                for (c, b) in row.bytes().enumerate() {
                    if b == b'1' {
                        let px = start_x + ((li * 6 + c) * cell) as i32;
                        let py = top_y + (r * cell) as i32;
                        blit_matrix(buf, w, h, &BRICK_8, px, py, 2, BcDir::Up, brick_color);
                        if r == 0 || pat[r - 1].as_bytes()[c] == b'0' {
                            fill_rect(buf, w, h, px, py, cell as i32, 3, [255, 206, 138, 200]);
                        }
                    }
                }
            }
        }
    };

    draw_word(&mut buf, "BATTLE", 4);
    draw_word(&mut buf, "CITY", 98);
    (w, h, buf)
}

pub fn render_icon_tank(kind: Option<BcEnemyKind>, dir: BcDir) -> (usize, usize, Vec<u8>) {
    let s = 32usize;
    let mut buf = vec![0u8; s * s * 4];
    let (rows, pal) = match kind {
        None => (&TANK_PLAYER_LV3, &PAL_GOLD),
        Some(BcEnemyKind::Basic) => (&TANK_BASIC, &PAL_GREY),
        Some(BcEnemyKind::Fast) => (&TANK_FAST, &PAL_FAST),
        Some(BcEnemyKind::Rapid) => (&TANK_RAPID, &PAL_RAPID),
        Some(BcEnemyKind::Heavy) => (&TANK_HEAVY, &PAL_HEAVY_GREEN),
    };
    blit_matrix(&mut buf, s, s, rows, 0, 0, 2, dir, |ch| tank_color(ch, pal, false));
    (s, s, buf)
}

pub fn render_icon_enemy_mini() -> (usize, usize, Vec<u8>) {
    let s = 16usize;
    let mut buf = vec![0u8; s * s * 4];
    blit_matrix(&mut buf, s, s, &MINI_ENEMY_8, 0, 0, 2, BcDir::Up, |ch| match ch {
        'R' => Some([236, 98, 42, 255]),
        'H' => Some([255, 198, 134, 255]),
        'G' => Some([255, 236, 178, 255]),
        'D' => Some([28, 22, 22, 255]),
        _ => None,
    });
    (s, s, buf)
}

pub fn render_icon_flag() -> (usize, usize, Vec<u8>) {
    let s = 28usize;
    let mut buf = vec![0u8; s * s * 4];
    blit_matrix(&mut buf, s, s, &FLAG_14, 0, 0, 2, BcDir::Up, |ch| match ch {
        'R' => Some([238, 86, 36, 255]),
        'D' => Some([28, 26, 26, 255]),
        'W' => Some([244, 244, 244, 255]),
        _ => None,
    });
    (s, s, buf)
}

pub fn render_icon_star(lit: bool) -> (usize, usize, Vec<u8>) {
    let s = 32usize;
    let mut buf = vec![0u8; s * s * 4];
    blit_matrix(&mut buf, s, s, &STAR_PU_16, 0, 0, 2, BcDir::Up, |ch| {
        if lit {
            pu_star_color(ch)
        } else {
            match ch {
                'D' => Some([32, 36, 44, 255]),
                'W' => Some([96, 104, 118, 255]),
                'B' => Some([46, 52, 64, 255]),
                'Y' | 'H' => Some([88, 96, 110, 255]),
                _ => None,
            }
        }
    });
    (s, s, buf)
}

pub fn render_icon_shield() -> (usize, usize, Vec<u8>) {
    let s = 24usize;
    let mut buf = vec![0u8; s * s * 4];
    blit_matrix(&mut buf, s, s, &SHIELD_12, 0, 0, 2, BcDir::Up, shield_color);
    (s, s, buf)
}

pub fn render_icon_shovel() -> (usize, usize, Vec<u8>) {
    let s = 24usize;
    let mut buf = vec![0u8; s * s * 4];
    blit_matrix(&mut buf, s, s, &SHOVEL_12, 0, 0, 2, BcDir::Up, shovel_color);
    (s, s, buf)
}

pub fn render_icon_clock() -> (usize, usize, Vec<u8>) {
    let s = 24usize;
    let mut buf = vec![0u8; s * s * 4];
    blit_matrix(&mut buf, s, s, &CLOCK_12, 0, 0, 2, BcDir::Up, clock_color);
    (s, s, buf)
}

pub fn render_icon_eagle() -> (usize, usize, Vec<u8>) {
    let s = 32usize;
    let mut buf = vec![0u8; s * s * 4];
    blit_matrix(&mut buf, s, s, &EAGLE_16, 0, 0, 2, BcDir::Up, eagle_color);
    (s, s, buf)
}

pub fn render_icon_speaker(on: bool) -> (usize, usize, Vec<u8>) {
    let s = 24usize;
    let mut buf = vec![0u8; s * s * 4];
    let mat = if on { &SPEAKER_ON_12 } else { &SPEAKER_OFF_12 };
    blit_matrix(&mut buf, s, s, mat, 0, 0, 2, BcDir::Up, |ch| match ch {
        'W' => Some([232, 238, 248, 255]),
        'R' => Some([244, 82, 74, 255]),
        _ => None,
    });
    (s, s, buf)
}

pub fn render_icon_tile_swatch(tile: BcTile) -> (usize, usize, Vec<u8>) {
    let s = 32usize;
    let mut buf = vec![0u8; s * s * 4];
    for r in 0..2 {
        for c in 0..2 {
            let px = (c * 16) as i32;
            let py = (r * 16) as i32;
            match tile {
                BcTile::Brick => blit_matrix(&mut buf, s, s, &BRICK_8, px, py, 2, BcDir::Up, brick_color),
                BcTile::Steel => blit_matrix(&mut buf, s, s, &STEEL_8, px, py, 2, BcDir::Up, steel_color),
                BcTile::Bush => blit_matrix(&mut buf, s, s, &BUSH_8, px, py, 2, BcDir::Up, bush_color),
                BcTile::Water => blit_matrix(&mut buf, s, s, &WATER_8_A, px, py, 2, BcDir::Up, water_color),
                BcTile::Ice => blit_matrix(&mut buf, s, s, &ICE_8, px, py, 2, BcDir::Up, ice_color),
                _ => fill_rect(&mut buf, s, s, px, py, 16, 16, [22, 26, 34, 255]),
            }
        }
    }
    (s, s, buf)
}
