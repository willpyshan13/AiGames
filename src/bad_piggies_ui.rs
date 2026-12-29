//! True-3D PBR Coastal Canyon renderer & Navy-Glass HUD for 「造车大冒险」(Bad Piggies Native).
//! Matches the 3 approved design mockups: Build Workshop (`工程侧视` + glowing cyan 5×3 3D grid),
//! Drive Action (`3D跟车` + glowing icon-medallion trigger buttons), and 3★ Victory Settlement (`3D电影视角`).

use super::*;
use crate::bad_piggies_game::{
    BadPiggiesGame, BpCameraPreset, BpParticleKind, BpSfx, BuildTool, PartKind,
    SimOutcome, CELL_SIZE, GRID_H, GRID_W, SANDBOX_INDEX,
};
use bevy::image::{
    ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor,
};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::f32::consts::PI;

const DESIGN_W: f32 = 1568.0;
const DESIGN_H: f32 = 720.0;
const TRACK_HALF_Z: f32 = 2.6;

// Deep steel-navy glass HUD palette (unified with approved mockups & Poly Bridge V3)
const HUD_NAVY: Color = Color::srgba(0.043, 0.098, 0.184, 0.88);
const HUD_DEEP: Color = Color::srgba(0.027, 0.062, 0.125, 0.94);
const HUD_ROW: Color = Color::srgba(0.065, 0.135, 0.235, 0.90);
const HUD_BORDER: Color = Color::srgba(0.541, 0.729, 0.925, 0.52);
const CYAN_GLOW: Color = Color::srgb(0.22, 0.78, 0.97);
const BLUE_ACTIVE: Color = Color::srgb(0.13, 0.52, 0.84);
const GREEN_BTN: Color = Color::srgb(0.14, 0.72, 0.36);
const GREEN_EDGE: Color = Color::srgb(0.56, 0.96, 0.70);
const AMBER_BTN: Color = Color::srgb(0.86, 0.56, 0.14);
const RED_BTN: Color = Color::srgb(0.84, 0.24, 0.23);
const RED_BORDER: Color = Color::srgb(1.0, 0.58, 0.56);
const GOLD_STAR: Color = Color::srgb(0.98, 0.75, 0.14);
const TEXT_WHITE: Color = Color::srgb(0.96, 0.98, 1.0);
const TEXT_MUTED: Color = Color::srgb(0.68, 0.80, 0.90);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BadPiggiesAction {
    BackToLibrary,
    SelectPart(PartKind),
    RotateDir,
    ToggleRemove,
    ToggleLevels,
    SelectLevel(usize),
    Undo,
    Clear,
    LoadReference,
    StartSim,
    StopSim,
    RetrySim,
    NextLevel,
    TriggerRockets,
    ToggleMotor,
    ToggleFans,
    ReleaseBalloons,
    SetCameraPreset(BpCameraPreset),
    ZoomIn,
    ZoomOut,
    ResetCamera,
}

pub(super) fn apply_bad_piggies_action(s: &mut Session, action: BadPiggiesAction) {
    match action {
        BadPiggiesAction::BackToLibrary => {
            s.bad_piggies.stop_sim();
            s.bad_piggies.level_drawer_open = false;
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        BadPiggiesAction::SelectPart(k) => s.bad_piggies.select_part(k),
        BadPiggiesAction::RotateDir => s.bad_piggies.rotate_selected_dir(),
        BadPiggiesAction::ToggleRemove => s.bad_piggies.toggle_remove_tool(),
        BadPiggiesAction::ToggleLevels => {
            s.bad_piggies.level_drawer_open = !s.bad_piggies.level_drawer_open;
            s.bad_piggies.ui_dirty = true;
        }
        BadPiggiesAction::SelectLevel(idx) => s.bad_piggies.load_level(idx),
        BadPiggiesAction::Undo => {
            let _ = s.bad_piggies.undo();
        }
        BadPiggiesAction::Clear => s.bad_piggies.clear_blueprint(),
        BadPiggiesAction::LoadReference => s.bad_piggies.apply_reference_blueprint(),
        BadPiggiesAction::StartSim => {
            let _ = s.bad_piggies.start_sim();
        }
        BadPiggiesAction::StopSim => s.bad_piggies.stop_sim(),
        BadPiggiesAction::RetrySim => {
            s.bad_piggies.stop_sim();
            let _ = s.bad_piggies.start_sim();
        }
        BadPiggiesAction::NextLevel => {
            let next = (s.bad_piggies.level_idx + 1) % s.bad_piggies.levels.len();
            s.bad_piggies.load_level(next);
        }
        BadPiggiesAction::TriggerRockets => s.bad_piggies.trigger_rockets(),
        BadPiggiesAction::ToggleMotor => s.bad_piggies.toggle_motor(),
        BadPiggiesAction::ToggleFans => s.bad_piggies.toggle_fans(),
        BadPiggiesAction::ReleaseBalloons => s.bad_piggies.release_balloons(),
        BadPiggiesAction::SetCameraPreset(p) => s.bad_piggies.set_camera_preset(p),
        BadPiggiesAction::ZoomIn => s.bad_piggies.zoom_by(0.84),
        BadPiggiesAction::ZoomOut => s.bad_piggies.zoom_by(1.18),
        BadPiggiesAction::ResetCamera => s.bad_piggies.reset_camera(),
    }
    if s.bad_piggies.ui_dirty {
        s.bad_piggies.ui_dirty = false;
        s.ui_dirty = true;
    }
}

#[derive(Resource)]
pub(super) struct BadPiggiesAssets {
    cube: Handle<Mesh>,
    cyl: Handle<Mesh>,
    sphere: Handle<Mesh>,
    quad: Handle<Mesh>,
    star_mesh: Handle<Mesh>,
    water_mesh: Handle<Mesh>,
    ico_star: Handle<Image>,
    ico_parts: [Handle<Image>; 10],
    ico_act_rocket: Handle<Image>,
    ico_act_motor: Handle<Image>,
    ico_act_fan: Handle<Image>,
    ico_act_balloon: Handle<Image>,
    mat_sky_day: Handle<StandardMaterial>,
    mat_sky_sunset: Handle<StandardMaterial>,
    mat_water_day: Handle<StandardMaterial>,
    mat_water_sunset: Handle<StandardMaterial>,
    mat_cliff: Handle<StandardMaterial>,
    mat_mesa_dark: Handle<StandardMaterial>,
    mat_stone: Handle<StandardMaterial>,
    mat_grass: Handle<StandardMaterial>,
    mat_dirt: Handle<StandardMaterial>,
    mat_plank_deck: Handle<StandardMaterial>,
    mat_wood: Handle<StandardMaterial>,
    mat_wood_rail: Handle<StandardMaterial>,
    mat_wood_dark: Handle<StandardMaterial>,
    mat_wood_crack: Handle<StandardMaterial>,
    mat_iron: Handle<StandardMaterial>,
    mat_steel_dark: Handle<StandardMaterial>,
    mat_brass: Handle<StandardMaterial>,
    mat_tire: Handle<StandardMaterial>,
    mat_rim: Handle<StandardMaterial>,
    mat_chrome: Handle<StandardMaterial>,
    mat_pilot_green: Handle<StandardMaterial>,
    mat_pilot_snout: Handle<StandardMaterial>,
    mat_leather: Handle<StandardMaterial>,
    mat_glass: Handle<StandardMaterial>,
    mat_eye_white: Handle<StandardMaterial>,
    mat_eye_dark: Handle<StandardMaterial>,
    mat_rocket_red: Handle<StandardMaterial>,
    mat_balloon_red: Handle<StandardMaterial>,
    mat_wing_cream: Handle<StandardMaterial>,
    mat_fan_teal: Handle<StandardMaterial>,
    mat_gold: Handle<StandardMaterial>,
    mat_flag_white: Handle<StandardMaterial>,
    mat_flag_dark: Handle<StandardMaterial>,
    mat_grid_line: Handle<StandardMaterial>,
    mat_grid_node: Handle<StandardMaterial>,
    mat_grid_cell_bg: Handle<StandardMaterial>,
    mat_grid_cell_hi: Handle<StandardMaterial>,
    mat_grid_cell_del: Handle<StandardMaterial>,
    mat_ghost: Handle<StandardMaterial>,
    mat_ghost_arrow: Handle<StandardMaterial>,
    mat_flame: Handle<StandardMaterial>,
    mat_flame_core: Handle<StandardMaterial>,
    mat_smoke: Handle<StandardMaterial>,
    mat_spark: Handle<StandardMaterial>,
    mat_shadow: Handle<StandardMaterial>,
    mat_tree_leaf: Handle<StandardMaterial>,
    mat_tree_leaf_lt: Handle<StandardMaterial>,
    mat_tree_trunk: Handle<StandardMaterial>,
    mat_rope: Handle<StandardMaterial>,
}

#[derive(Resource)]
pub(super) struct BadPiggiesSfxBank {
    place: Handle<AudioSource>,
    remove: Handle<AudioSource>,
    rocket: Handle<AudioSource>,
    motor: Handle<AudioSource>,
    pop: Handle<AudioSource>,
    crack: Handle<AudioSource>,
    smash: Handle<AudioSource>,
    star: Handle<AudioSource>,
    victory: Handle<AudioSource>,
    fail: Handle<AudioSource>,
}

#[derive(Resource, Default)]
pub(super) struct BadPiggiesSceneState {
    built_level: Option<usize>,
    orbit_dragging: bool,
    right_dragged: bool,
    last_cursor: Vec2,
    active_touch: Option<u64>,
    last_paint_cell: Option<(usize, usize)>,
    pinch_dist: Option<f32>,
    pinch_mid: Option<Vec2>,
}

#[derive(Component)]
pub(super) struct BpStaticRoot;
#[derive(Component)]
pub(super) struct BpDynRoot;
#[derive(Component)]
pub(super) struct BpSkyBackdrop;
#[derive(Component)]
pub(super) struct BpHudTimerText;

fn linear_sampler(repeat: bool) -> ImageSampler {
    let mode = if repeat {
        ImageAddressMode::Repeat
    } else {
        ImageAddressMode::ClampToEdge
    };
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        address_mode_w: mode,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    })
}

fn load_tex(server: &AssetServer, path: &'static str, repeat: bool) -> Handle<Image> {
    server.load_with_settings(path, move |s: &mut ImageLoaderSettings| {
        s.sampler = linear_sampler(repeat);
    })
}

fn part_idx(k: PartKind) -> usize {
    match k {
        PartKind::WoodCrate => 0,
        PartKind::IronCrate => 1,
        PartKind::Pilot => 2,
        PartKind::Wheel => 3,
        PartKind::PowerWheel => 4,
        PartKind::Motor => 5,
        PartKind::Rocket => 6,
        PartKind::Balloon => 7,
        PartKind::Fan => 8,
        PartKind::Wing => 9,
    }
}

fn hash2(x: u32, y: u32) -> f32 {
    let mut n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}

fn rgba_image(w: u32, h: u32, data: Vec<u8>, repeat: bool) -> Image {
    let mut img = Image::new(
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = linear_sampler(repeat);
    img
}

/// Natural dusty hillside dirt trail texture with ruts, pebbles & subtle grain.
fn build_dirt_trail_tex() -> Image {
    let s = 256u32;
    let mut d = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let v = y as f32 / s as f32;
            let n1 = hash2(x, y);
            let n2 = hash2(x / 4, y / 4);
            let n3 = hash2(x / 16, y / 16);
            // Soft wheel-rut tracks along center
            let rut = (-((v - 0.30).abs() / 0.08).powi(2)).exp()
                + (-((v - 0.70).abs() / 0.08).powi(2)).exp();
            let pebble = if n1 > 0.965 { 24.0 } else if n1 < 0.025 { -22.0 } else { 0.0 };
            let tone = 0.84 + n2 * 0.16 + n3 * 0.12 - rut * 0.11;
            let r = (164.0 * tone + pebble).clamp(32.0, 235.0) as u8;
            let g = (122.0 * tone + pebble * 0.8).clamp(24.0, 210.0) as u8;
            let b = (82.0 * tone + pebble * 0.6).clamp(18.0, 175.0) as u8;
            d.extend_from_slice(&[r, g, b, 255]);
        }
    }
    rgba_image(s, s, d, true)
}

/// Warm weathered oak crate planks with fine horizontal grain & plank seams.
fn build_oak_crate_tex() -> Image {
    let s = 256u32;
    let mut d = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        let seam = if y % 64 < 3 { -36.0 } else if y % 64 < 5 { 14.0 } else { 0.0 };
        let plank_id = y / 64;
        let plank_tint = (hash2(plank_id, 7) - 0.5) * 18.0;
        for x in 0..s {
            let grain = (hash2(x / 12, y) - 0.5) * 20.0 + (hash2(x, y / 2) - 0.5) * 10.0;
            let u = x as f32 / s as f32 - 0.5;
            let v = y as f32 / s as f32 - 0.5;
            let vig = 1.0 - (u * u + v * v) * 0.30;
            let r = ((168.0 + grain + plank_tint + seam) * vig).clamp(28.0, 235.0) as u8;
            let g = ((118.0 + grain * 0.78 + plank_tint * 0.75 + seam * 0.8) * vig).clamp(22.0, 200.0) as u8;
            let b = ((72.0 + grain * 0.52 + plank_tint * 0.55 + seam * 0.6) * vig).clamp(14.0, 155.0) as u8;
            d.extend_from_slice(&[r, g, b, 255]);
        }
    }
    rgba_image(s, s, d, true)
}

/// Soft alpha-feathered billowy smoke puff cloud (no hard sphere edges!).
fn build_smoke_puff_tex() -> Image {
    let s = 128u32;
    let mut d = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let dx = (x as f32 / s as f32 - 0.5) * 2.0;
            let dy = (y as f32 / s as f32 - 0.5) * 2.0;
            let r = (dx * dx + dy * dy).sqrt();
            let wobble = (dx * 3.1).sin() * (dy * 3.4).cos() * 0.08 + (hash2(x / 4, y / 4) - 0.5) * 0.08;
            let a = (1.0 - smoothstep(0.32, 0.96, r + wobble)).clamp(0.0, 1.0);
            let shade = (232.0 + (1.0 - r).max(0.0) * 22.0 - (dy * 12.0)).clamp(185.0, 255.0) as u8;
            d.extend_from_slice(&[shade, shade, shade.saturating_add(3), (a * 215.0) as u8]);
        }
    }
    rgba_image(s, s, d, false)
}

/// Authentic 5-pointed faceted 3D golden star mesh with raised front/back peaks!
fn build_star_3d_mesh() -> Mesh {
    let r_out = 0.62_f32;
    let r_in = 0.27_f32;
    let depth = 0.16_f32;
    let mut pos = Vec::with_capacity(60);
    let mut norm = Vec::with_capacity(60);
    let mut idx = Vec::with_capacity(60);
    let ring: Vec<[f32; 2]> = (0..10)
        .map(|i| {
            let ang = PI * 0.5 + i as f32 * PI / 5.0;
            let r = if i % 2 == 0 { r_out } else { r_in };
            [ang.cos() * r, ang.sin() * r]
        })
        .collect();

    for side in [1.0_f32, -1.0_f32] {
        let apex = Vec3::new(0.0, 0.0, side * depth);
        for i in 0..10 {
            let p0 = Vec3::new(ring[i][0], ring[i][1], 0.0);
            let p1 = Vec3::new(ring[(i + 1) % 10][0], ring[(i + 1) % 10][1], 0.0);
            let (a, b, c) = if side > 0.0 { (apex, p0, p1) } else { (apex, p1, p0) };
            let n = (b - a).cross(c - a).normalize_or_zero();
            let base = pos.len() as u32;
            pos.push(a.to_array());
            pos.push(b.to_array());
            pos.push(c.to_array());
            norm.push(n.to_array());
            norm.push(n.to_array());
            norm.push(n.to_array());
            idx.extend_from_slice(&[base, base + 1, base + 2]);
        }
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    m.insert_indices(Indices::U32(idx));
    m
}

fn set_px(buf: &mut [u8], s: usize, x: i32, y: i32, col: [u8; 4]) {
    if x < 0 || y < 0 || x >= s as i32 || y >= s as i32 {
        return;
    }
    let idx = (y as usize * s + x as usize) * 4;
    let a = col[3] as f32 / 255.0;
    for c in 0..3 {
        buf[idx + c] = (buf[idx + c] as f32 * (1.0 - a) + col[c] as f32 * a) as u8;
    }
    buf[idx + 3] = (buf[idx + 3] as f32 + col[3] as f32 * (1.0 - buf[idx + 3] as f32 / 255.0)).min(255.0) as u8;
}

fn fill_rect(buf: &mut [u8], s: usize, x0: i32, y0: i32, x1: i32, y1: i32, col: [u8; 4]) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            set_px(buf, s, x, y, col);
        }
    }
}

fn fill_disc(buf: &mut [u8], s: usize, cx: f32, cy: f32, r: f32, col: [u8; 4]) {
    for y in (cy - r - 2.0) as i32..=(cy + r + 2.0) as i32 {
        for x in (cx - r - 2.0) as i32..=(cx + r + 2.0) as i32 {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if d <= r + 1.0 {
                let aa = ((r + 1.0 - d) / 1.4).clamp(0.0, 1.0);
                set_px(buf, s, x, y, [col[0], col[1], col[2], (col[3] as f32 * aa) as u8]);
            }
        }
    }
}

fn build_part_icon(kind: PartKind) -> Image {
    let s = 96usize;
    let mut b = vec![0u8; s * s * 4];
    match kind {
        PartKind::WoodCrate => {
            fill_rect(&mut b, s, 14, 14, 82, 82, [118, 76, 38, 255]);
            fill_rect(&mut b, s, 21, 21, 75, 75, [176, 124, 68, 255]);
            fill_rect(&mut b, s, 14, 44, 82, 52, [132, 86, 44, 255]);
            for &(cx, cy) in &[(14, 14), (68, 14), (14, 68), (68, 68)] {
                fill_rect(&mut b, s, cx, cy, cx + 14, cy + 14, [152, 166, 180, 255]);
            }
        }
        PartKind::IronCrate => {
            fill_rect(&mut b, s, 14, 14, 82, 82, [68, 82, 98, 255]);
            fill_rect(&mut b, s, 23, 23, 73, 73, [128, 146, 164, 255]);
            for &(cx, cy) in &[(20, 20), (76, 20), (20, 76), (76, 76)] {
                fill_disc(&mut b, s, cx as f32, cy as f32, 4.2, [222, 234, 246, 255]);
            }
        }
        PartKind::Pilot => {
            fill_disc(&mut b, s, 48.0, 50.0, 29.0, [64, 158, 48, 255]);
            fill_disc(&mut b, s, 48.0, 48.0, 26.0, [104, 208, 68, 255]);
            fill_rect(&mut b, s, 20, 26, 76, 39, [118, 72, 36, 255]);
            fill_disc(&mut b, s, 37.0, 33.0, 10.5, [168, 224, 252, 255]);
            fill_disc(&mut b, s, 59.0, 33.0, 10.5, [168, 224, 252, 255]);
            fill_disc(&mut b, s, 48.0, 56.0, 11.5, [138, 232, 94, 255]);
            fill_disc(&mut b, s, 44.0, 56.0, 2.8, [34, 88, 22, 255]);
            fill_disc(&mut b, s, 52.0, 56.0, 2.8, [34, 88, 22, 255]);
        }
        PartKind::Wheel | PartKind::PowerWheel => {
            fill_disc(&mut b, s, 48.0, 48.0, 31.0, [32, 36, 42, 255]);
            fill_disc(&mut b, s, 48.0, 48.0, 24.0, [56, 62, 70, 255]);
            let hub = if kind == PartKind::PowerWheel { [238, 178, 48, 255] } else { [186, 198, 212, 255] };
            fill_disc(&mut b, s, 48.0, 48.0, 14.0, hub);
            fill_disc(&mut b, s, 48.0, 48.0, 5.0, [48, 56, 66, 255]);
        }
        PartKind::Motor => {
            fill_rect(&mut b, s, 16, 26, 80, 72, [82, 94, 108, 255]);
            fill_rect(&mut b, s, 26, 22, 62, 68, [202, 152, 54, 255]);
            fill_disc(&mut b, s, 44.0, 48.0, 16.0, [242, 196, 86, 255]);
            fill_disc(&mut b, s, 44.0, 48.0, 7.0, [86, 64, 28, 255]);
            fill_rect(&mut b, s, 60, 14, 70, 34, [162, 174, 188, 255]);
        }
        PartKind::Rocket => {
            for i in 0..38 {
                let cx = 24.0 + i as f32 * 1.25;
                let cy = 66.0 - i as f32 * 0.95;
                fill_disc(&mut b, s, cx, cy, 13.0, [216, 48, 40, 255]);
            }
            fill_disc(&mut b, s, 44.0, 50.0, 13.0, [200, 214, 226, 255]);
            fill_disc(&mut b, s, 20.0, 70.0, 10.5, [255, 188, 48, 255]);
            fill_disc(&mut b, s, 16.0, 74.0, 6.2, [255, 246, 188, 255]);
        }
        PartKind::Balloon => {
            fill_rect(&mut b, s, 47, 56, 49, 86, [214, 190, 146, 255]);
            fill_disc(&mut b, s, 48.0, 36.0, 23.0, [224, 48, 46, 255]);
            fill_disc(&mut b, s, 40.0, 28.0, 6.5, [255, 178, 172, 225]);
        }
        PartKind::Fan => {
            fill_disc(&mut b, s, 48.0, 48.0, 29.0, [52, 138, 168, 255]);
            fill_disc(&mut b, s, 48.0, 48.0, 23.0, [26, 52, 72, 255]);
            fill_rect(&mut b, s, 26, 44, 70, 52, [218, 236, 248, 255]);
            fill_rect(&mut b, s, 44, 26, 52, 70, [218, 236, 248, 255]);
            fill_disc(&mut b, s, 48.0, 48.0, 7.0, [238, 192, 68, 255]);
        }
        PartKind::Wing => {
            for i in 0..56 {
                let x = 18.0 + i as f32;
                let y = 58.0 - (i as f32 * 0.25);
                fill_disc(&mut b, s, x, y, 7.0 - (i as f32 * 0.05), [238, 232, 212, 255]);
            }
            fill_rect(&mut b, s, 22, 48, 72, 54, [186, 132, 72, 255]);
        }
    }
    rgba_image(s as u32, s as u32, b, false)
}

fn build_star_icon() -> Image {
    let s = 96usize;
    let mut b = vec![0u8; s * s * 4];
    for y in 0..s {
        for x in 0..s {
            let dx = x as f32 - 48.0;
            let dy = y as f32 - 48.0;
            let ang = dy.atan2(dx) + PI * 0.5;
            let sec = (ang.rem_euclid(PI * 2.0 / 5.0) - PI / 5.0).abs();
            let r = (dx * dx + dy * dy).sqrt();
            let edge = 17.5 / (sec * 1.45).cos().max(0.38);
            if r <= edge + 1.0 {
                let col = if r <= edge - 3.0 {
                    if dy < -4.0 { [255, 236, 108, 255] } else { [250, 198, 48, 255] }
                } else {
                    [196, 128, 22, 255]
                };
                set_px(&mut b, s, x as i32, y as i32, col);
            }
        }
    }
    rgba_image(s as u32, s as u32, b, false)
}

fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn build_faded_sea_mesh() -> Mesh {
    let nx = 32usize;
    let nz = 18usize;
    let (x0, x1, z0, z1) = (-36.0_f32, 68.0_f32, -22.0_f32, 20.0_f32);
    let mut pos = Vec::with_capacity((nx + 1) * (nz + 1));
    let mut norm = Vec::with_capacity((nx + 1) * (nz + 1));
    let mut uv = Vec::with_capacity((nx + 1) * (nz + 1));
    let mut col = Vec::with_capacity((nx + 1) * (nz + 1));
    let mut idx = Vec::with_capacity(nx * nz * 6);
    for iz in 0..=nz {
        let z = z0 + (z1 - z0) * (iz as f32 / nz as f32);
        let ab = smoothstep(-22.0, -7.0, z);
        let af = 1.0 - smoothstep(10.0, 20.0, z);
        for ix in 0..=nx {
            let x = x0 + (x1 - x0) * (ix as f32 / nx as f32);
            let a = (ab * af * 0.90).clamp(0.0, 0.90);
            pos.push([x, 0.0, z]);
            norm.push([0.0, 1.0, 0.0]);
            uv.push([x / 12.0, z / 12.0]);
            col.push([1.0, 1.0, 1.0, a]);
        }
    }
    let st = (nx + 1) as u32;
    for iz in 0..nz {
        for ix in 0..nx {
            let i0 = iz as u32 * st + ix as u32;
            idx.extend_from_slice(&[i0, i0 + st, i0 + 1, i0 + 1, i0 + st, i0 + st + 1]);
        }
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_attribute(Mesh::ATTRIBUTE_COLOR, col);
    m.insert_indices(Indices::U32(idx));
    m
}

fn build_terrain_slice_mesh(x0: f32, y0: f32, x1: f32, y1: f32, base_y: f32, half_z: f32) -> Mesh {
    let t0 = y0 - 0.14;
    let t1 = y1 - 0.14;
    let positions = vec![
        [x0, base_y, half_z], [x1, base_y, half_z], [x1, t1, half_z], [x0, t0, half_z],
        [x1, base_y, -half_z], [x0, base_y, -half_z], [x0, t0, -half_z], [x1, t1, -half_z],
        [x0, base_y, -half_z], [x0, base_y, half_z], [x0, t0, half_z], [x0, t0, -half_z],
        [x1, base_y, half_z], [x1, base_y, -half_z], [x1, t1, -half_z], [x1, t1, half_z],
    ];
    let normals = vec![
        [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0],
        [0.0, 0.0, -1.0], [0.0, 0.0, -1.0], [0.0, 0.0, -1.0], [0.0, 0.0, -1.0],
        [-1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [-1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0],
    ];
    let sx = ((x1 - x0).abs() / 6.0).max(0.5);
    let sy0 = ((t0 - base_y) / 6.0).max(0.5);
    let sy1 = ((t1 - base_y) / 6.0).max(0.5);
    let uvs = vec![
        [0.0, 0.0], [sx, 0.0], [sx, sy1], [0.0, sy0],
        [0.0, 0.0], [sx, 0.0], [sx, sy0], [0.0, sy1],
        [0.0, 0.0], [1.0, 0.0], [1.0, sy0], [0.0, sy0],
        [0.0, 0.0], [1.0, 0.0], [1.0, sy1], [0.0, sy1],
    ];
    let mut indices = Vec::with_capacity(24);
    for face in 0..4u32 {
        let b = face * 4;
        indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
    }
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    m.insert_indices(Indices::U32(indices));
    m
}

fn synth_wav(dur_s: f32, mut f: impl FnMut(f32, f32) -> f32) -> AudioSource {
    let sr = 22050u32;
    let n = (dur_s * sr as f32) as usize;
    let mut bytes = Vec::with_capacity(44 + n * 2);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&((36 + n * 2) as u32).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&sr.to_le_bytes());
    bytes.extend_from_slice(&(sr * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&((n * 2) as u32).to_le_bytes());
    for i in 0..n {
        let t = i as f32 / sr as f32;
        let s = (f(t, t / dur_s).clamp(-1.0, 1.0) * 30000.0) as i16;
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    AudioSource { bytes: bytes.into() }
}

pub(super) fn setup_bad_piggies_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
) {
    // Reuse crisp studio-painted nature & wood textures already bundled in the repo (ZERO APK bloat!)
    let sky_tex = load_tex(&asset_server, "rabbit_3d/sky-forest-vista.png", false);
    let grass_tex = load_tex(&asset_server, "rabbit_3d/tex-meadow-grass.png", true);
    let plank_tex = load_tex(&asset_server, "rabbit_3d/tex-bridge-planks.png", true);
    let bark_tex = load_tex(&asset_server, "rabbit_3d/tex-bark-oak.png", true);
    let water_tex = load_tex(&asset_server, "rabbit_3d/tex-river-water.png", true);
    let cliff_tex = load_tex(&asset_server, "builders/island-cliff-v2.png", true);

    let dirt_tex = images.add(build_dirt_trail_tex());
    let oak_crate_tex = images.add(build_oak_crate_tex());
    let smoke_tex = images.add(build_smoke_puff_tex());

    let pbr = |c: Color, r: f32, m: f32| StandardMaterial {
        base_color: c,
        perceptual_roughness: r,
        metallic: m,
        ..default()
    };
    let unlit_a = |c: Color| StandardMaterial {
        base_color: c,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    };

    let ico_parts = std::array::from_fn(|i| images.add(build_part_icon(PartKind::ALL[i])));

    commands.insert_resource(BadPiggiesAssets {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        cyl: meshes.add(Cylinder::new(0.5, 1.0).mesh().resolution(18)),
        sphere: meshes.add(Sphere::new(0.5).mesh().ico(3).unwrap()),
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        star_mesh: meshes.add(build_star_3d_mesh()),
        water_mesh: meshes.add(build_faded_sea_mesh()),
        ico_star: images.add(build_star_icon()),
        ico_parts,
        ico_act_rocket: images.add(build_part_icon(PartKind::Rocket)),
        ico_act_motor: images.add(build_part_icon(PartKind::Motor)),
        ico_act_fan: images.add(build_part_icon(PartKind::Fan)),
        ico_act_balloon: images.add(build_part_icon(PartKind::Balloon)),
        mat_sky_day: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.99, 1.0),
            base_color_texture: Some(sky_tex.clone()),
            unlit: true,
            ..default()
        }),
        mat_sky_sunset: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.72, 0.56),
            base_color_texture: Some(sky_tex),
            unlit: true,
            ..default()
        }),
        mat_water_day: materials.add(StandardMaterial {
            base_color: Color::srgba(0.68, 0.92, 0.98, 0.90),
            base_color_texture: Some(water_tex.clone()),
            perceptual_roughness: 0.76,
            reflectance: 0.08,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        mat_water_sunset: materials.add(StandardMaterial {
            base_color: Color::srgba(0.95, 0.74, 0.60, 0.90),
            base_color_texture: Some(water_tex),
            perceptual_roughness: 0.78,
            reflectance: 0.08,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        mat_cliff: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.54, 0.39),
            base_color_texture: Some(cliff_tex.clone()),
            perceptual_roughness: 0.90,
            ..default()
        }),
        mat_mesa_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.66, 0.44, 0.32),
            base_color_texture: Some(cliff_tex),
            perceptual_roughness: 0.92,
            ..default()
        }),
        mat_stone: materials.add(pbr(Color::srgb(0.54, 0.56, 0.58), 0.86, 0.08)),
        mat_grass: materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.96, 0.84),
            base_color_texture: Some(grass_tex),
            perceptual_roughness: 0.88,
            ..default()
        }),
        mat_dirt: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(dirt_tex),
            perceptual_roughness: 0.92,
            ..default()
        }),
        mat_plank_deck: materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.88, 0.82),
            base_color_texture: Some(plank_tex),
            perceptual_roughness: 0.78,
            ..default()
        }),
        mat_wood: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(oak_crate_tex.clone()),
            perceptual_roughness: 0.74,
            ..default()
        }),
        mat_wood_rail: materials.add(StandardMaterial {
            base_color: Color::srgb(0.78, 0.70, 0.60),
            base_color_texture: Some(oak_crate_tex.clone()),
            perceptual_roughness: 0.78,
            ..default()
        }),
        mat_wood_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.52, 0.40, 0.30),
            base_color_texture: Some(oak_crate_tex.clone()),
            perceptual_roughness: 0.84,
            ..default()
        }),
        mat_wood_crack: materials.add(StandardMaterial {
            base_color: Color::srgb(0.68, 0.54, 0.42),
            base_color_texture: Some(oak_crate_tex),
            perceptual_roughness: 0.86,
            ..default()
        }),
        mat_iron: materials.add(pbr(Color::srgb(0.52, 0.59, 0.67), 0.36, 0.74)),
        mat_steel_dark: materials.add(pbr(Color::srgb(0.24, 0.28, 0.33), 0.44, 0.64)),
        mat_brass: materials.add(pbr(Color::srgb(0.86, 0.64, 0.22), 0.26, 0.80)),
        mat_tire: materials.add(pbr(Color::srgb(0.11, 0.12, 0.14), 0.92, 0.0)),
        mat_rim: materials.add(pbr(Color::srgb(0.74, 0.78, 0.82), 0.24, 0.82)),
        mat_chrome: materials.add(pbr(Color::srgb(0.84, 0.88, 0.92), 0.16, 0.90)),
        mat_pilot_green: materials.add(pbr(Color::srgb(0.36, 0.80, 0.24), 0.34, 0.06)),
        mat_pilot_snout: materials.add(pbr(Color::srgb(0.54, 0.92, 0.36), 0.34, 0.04)),
        mat_leather: materials.add(pbr(Color::srgb(0.38, 0.22, 0.11), 0.64, 0.08)),
        mat_glass: materials.add(pbr(Color::srgb(0.46, 0.80, 0.98), 0.06, 0.66)),
        mat_eye_white: materials.add(pbr(Color::srgb(0.98, 0.98, 0.98), 0.20, 0.0)),
        mat_eye_dark: materials.add(pbr(Color::srgb(0.06, 0.08, 0.10), 0.18, 0.0)),
        mat_rocket_red: materials.add(pbr(Color::srgb(0.86, 0.17, 0.15), 0.20, 0.32)),
        mat_balloon_red: materials.add(pbr(Color::srgb(0.90, 0.17, 0.19), 0.14, 0.08)),
        mat_wing_cream: materials.add(pbr(Color::srgb(0.92, 0.89, 0.80), 0.56, 0.06)),
        mat_fan_teal: materials.add(pbr(Color::srgb(0.18, 0.56, 0.70), 0.32, 0.52)),
        mat_gold: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.80, 0.16), emissive: Color::srgb(0.28, 0.18, 0.02).into(), perceptual_roughness: 0.22, metallic: 0.74, ..default() }),
        mat_flag_white: materials.add(pbr(Color::srgb(0.96, 0.97, 0.98), 0.62, 0.0)),
        mat_flag_dark: materials.add(pbr(Color::srgb(0.12, 0.14, 0.18), 0.68, 0.0)),
        mat_grid_line: materials.add(unlit_a(Color::srgba(0.32, 0.90, 1.0, 0.92))),
        mat_grid_node: materials.add(unlit_a(Color::srgba(0.76, 0.98, 1.0, 0.96))),
        mat_grid_cell_bg: materials.add(unlit_a(Color::srgba(0.06, 0.16, 0.28, 0.44))),
        mat_grid_cell_hi: materials.add(unlit_a(Color::srgba(0.18, 0.78, 0.96, 0.36))),
        mat_grid_cell_del: materials.add(unlit_a(Color::srgba(0.92, 0.26, 0.22, 0.38))),
        mat_ghost: materials.add(unlit_a(Color::srgba(0.22, 0.86, 1.0, 0.52))),
        mat_ghost_arrow: materials.add(unlit_a(Color::srgba(0.50, 0.96, 1.0, 0.95))),
        mat_flame: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.52, 0.10), emissive: Color::srgb(2.0, 0.75, 0.10).into(), unlit: true, ..default() }),
        mat_flame_core: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.96, 0.65), emissive: Color::srgb(2.6, 2.0, 0.85).into(), unlit: true, ..default() }),
        mat_smoke: materials.add(StandardMaterial {
            base_color: Color::srgba(0.95, 0.96, 0.98, 0.78),
            base_color_texture: Some(smoke_tex),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        mat_spark: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.90, 0.40), emissive: Color::srgb(1.6, 1.2, 0.3).into(), unlit: true, ..default() }),
        mat_shadow: materials.add(unlit_a(Color::srgba(0.06, 0.08, 0.06, 0.34))),
        mat_tree_leaf: materials.add(pbr(Color::srgb(0.26, 0.46, 0.22), 0.88, 0.0)),
        mat_tree_leaf_lt: materials.add(pbr(Color::srgb(0.36, 0.56, 0.26), 0.86, 0.0)),
        mat_tree_trunk: materials.add(StandardMaterial {
            base_color: Color::srgb(0.72, 0.60, 0.50),
            base_color_texture: Some(bark_tex),
            perceptual_roughness: 0.92,
            ..default()
        }),
        mat_rope: materials.add(pbr(Color::srgb(0.76, 0.64, 0.44), 0.86, 0.0)),
    });

    commands.insert_resource(BadPiggiesSfxBank {
        place: audio_sources.add(synth_wav(0.07, |t, u| (1.0 - u) * (t * 520.0 * PI * 2.0).sin() * 0.30)),
        remove: audio_sources.add(synth_wav(0.08, |t, u| (1.0 - u) * (t * (360.0 - 150.0 * u) * PI * 2.0).sin() * 0.24)),
        rocket: audio_sources.add(synth_wav(0.45, |t, u| (1.0 - u * 0.5) * (((t * 7123.3).sin() * 43758.5).fract() * 2.0 - 1.0) * 0.28)),
        motor: audio_sources.add(synth_wav(0.18, |t, u| (u * PI).sin() * (t * 140.0 * PI * 2.0).sin() * 0.22)),
        pop: audio_sources.add(synth_wav(0.10, |t, u| (1.0 - u).powf(2.0) * (t * (780.0 - 500.0 * u) * PI * 2.0).sin() * 0.34)),
        crack: audio_sources.add(synth_wav(0.12, |t, u| (1.0 - u).powf(2.0) * (((t * 4891.0).sin() * 21345.0).fract() * 2.0 - 1.0) * 0.32)),
        smash: audio_sources.add(synth_wav(0.22, |t, u| (1.0 - u).powf(1.5) * (((t * 6311.0).sin() * 34211.0).fract() * 2.0 - 1.0) * 0.38)),
        star: audio_sources.add(synth_wav(0.28, |t, u| (1.0 - u * 0.6) * (t * (if u < 0.5 { 880.0 } else { 1174.6 }) * PI * 2.0).sin() * 0.28)),
        victory: audio_sources.add(synth_wav(0.55, |t, u| {
            let f = if u < 0.33 { 523.25 } else if u < 0.66 { 659.25 } else { 783.99 };
            (1.0 - u * 0.7) * (t * f * PI * 2.0).sin() * 0.28
        })),
        fail: audio_sources.add(synth_wav(0.35, |t, u| (1.0 - u) * (t * (280.0 - 120.0 * u) * PI * 2.0).sin() * 0.26)),
    });

    commands.init_resource::<BadPiggiesSceneState>();
}

pub(super) fn update_bad_piggies_camera(
    game: &BadPiggiesGame,
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
) {
    camera.viewport = None;
    let sunset = game.is_sunset_level();
    camera.clear_color = ClearColorConfig::Custom(if sunset {
        Color::srgb(0.72, 0.46, 0.36)
    } else {
        Color::srgb(0.46, 0.74, 0.92)
    });
    ambient.color = if sunset { Color::srgb(1.0, 0.80, 0.62) } else { Color::srgb(0.92, 0.95, 1.0) };
    ambient.brightness = if sunset { 260.0 } else { 300.0 };

    *projection = Projection::Perspective(PerspectiveProjection {
        fov: 34.0_f32.to_radians(),
        near: 0.4,
        far: 240.0,
        ..default()
    });

    let dist = (if game.is_simulating() { 15.6 } else { 15.0 }) * game.cam_zoom;
    let look_at = Vec3::new(game.cam_follow_x, game.cam_follow_y, 0.0);
    let yaw = game.cam_yaw;
    let pitch = game.cam_pitch;
    let cam_pos = look_at
        + Vec3::new(
            dist * pitch.cos() * yaw.sin(),
            dist * pitch.sin() + 0.65,
            dist * pitch.cos() * yaw.cos(),
        );
    *transform = Transform::from_translation(cam_pos).looking_at(look_at, Vec3::Y);
}

fn spawn_box(p: &mut ChildSpawnerCommands, mesh: &Handle<Mesh>, mat: &Handle<StandardMaterial>, pos: Vec3, scale: Vec3, rot_z: f32) {
    p.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation(pos).with_rotation(Quat::from_rotation_z(rot_z)).with_scale(scale),
    ));
}

fn spawn_beam(p: &mut ChildSpawnerCommands, cube: &Handle<Mesh>, mat: &Handle<StandardMaterial>, a: Vec3, b: Vec3, thick: f32) {
    let d = b - a;
    let len = d.length();
    if len < 1e-4 {
        return;
    }
    p.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation((a + b) * 0.5)
            .with_rotation(Quat::from_rotation_arc(Vec3::X, d / len))
            .with_scale(Vec3::new(len, thick, thick)),
    ));
}

fn spawn_cyl_z(p: &mut ChildSpawnerCommands, cyl: &Handle<Mesh>, mat: &Handle<StandardMaterial>, pos: Vec3, diam: f32, depth: f32) {
    p.spawn((
        Mesh3d(cyl.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation(pos).with_rotation(Quat::from_rotation_x(PI * 0.5)).with_scale(Vec3::new(diam, depth, diam)),
    ));
}

fn spawn_open_crate_frame<'a>(
    p: &mut ChildSpawnerCommands,
    a: &'a BadPiggiesAssets,
    loc: impl Fn(f32, f32, f32) -> Vec3,
    rot_z: f32,
    rail_mat: &'a Handle<StandardMaterial>,
    corner_mat: &'a Handle<StandardMaterial>,
) {
    let r = 0.44_f32;
    let t = 0.11_f32;
    // 4 vertical corner posts + 8 horizontal rails
    for sx in [-r, r] {
        for sz in [-r, r] {
            spawn_box(p, &a.cube, rail_mat, loc(sx, 0.0, sz), Vec3::new(t, 0.96, t), rot_z);
        }
    }
    for sy in [-r, r] {
        for sz in [-r, r] {
            spawn_box(p, &a.cube, rail_mat, loc(0.0, sy, sz), Vec3::new(0.96, t, t), rot_z);
        }
        for sx in [-r, r] {
            spawn_box(p, &a.cube, rail_mat, loc(sx, sy, 0.0), Vec3::new(t, t, 0.96), rot_z);
        }
    }
    // 8 riveted steel corner plates
    for sx in [-0.45_f32, 0.45] {
        for sy in [-0.45_f32, 0.45] {
            for sz in [-0.45_f32, 0.45] {
                spawn_box(p, &a.cube, corner_mat, loc(sx, sy, sz), Vec3::splat(0.16), rot_z);
            }
        }
    }
}

fn spawn_part_3d<'a>(
    p: &mut ChildSpawnerCommands,
    a: &'a BadPiggiesAssets,
    kind: PartKind,
    dir: u8,
    pos: Vec3,
    rot_z: f32,
    wheel_spin: f32,
    susp: f32,
    damaged: bool,
    rocket_firing: bool,
    balloon_attached: bool,
    anim_t: f32,
    ghost: bool,
) {
    let (sr, cr) = rot_z.sin_cos();
    let loc = |lx: f32, ly: f32, lz: f32| -> Vec3 {
        Vec3::new(pos.x + lx * cr - ly * sr, pos.y + lx * sr + ly * cr, pos.z + lz)
    };
    let gm = |normal: &'a Handle<StandardMaterial>| -> &'a Handle<StandardMaterial> {
        if ghost { &a.mat_ghost } else { normal }
    };

    match kind {
        PartKind::WoodCrate | PartKind::IronCrate => {
            let core_mat = if kind == PartKind::IronCrate {
                gm(&a.mat_steel_dark)
            } else if damaged {
                gm(&a.mat_wood_crack)
            } else {
                gm(&a.mat_wood)
            };
            let rail_mat = if kind == PartKind::IronCrate { gm(&a.mat_iron) } else { gm(&a.mat_wood_rail) };
            let corner_mat = if kind == PartKind::IronCrate { gm(&a.mat_chrome) } else { gm(&a.mat_iron) };
            // Recessed inner core + outer framed rails + riveted corner brackets!
            spawn_box(p, &a.cube, core_mat, pos, Vec3::splat(0.84), rot_z);
            spawn_open_crate_frame(p, a, loc, rot_z, rail_mat, corner_mat);
            if !ghost && kind == PartKind::WoodCrate {
                for sz in [-0.43_f32, 0.43] {
                    spawn_box(p, &a.cube, &a.mat_wood_dark, loc(0.0, 0.0, sz), Vec3::new(0.86, 0.11, 0.05), rot_z + 0.74);
                }
            }
        }
        PartKind::Pilot => {
            spawn_open_crate_frame(p, a, loc, rot_z, gm(&a.mat_wood_rail), gm(&a.mat_iron));
            spawn_box(p, &a.cube, gm(&a.mat_wood_dark), loc(0.0, -0.40, 0.0), Vec3::new(0.88, 0.14, 0.88), rot_z);
            // Round bright green cheerful aviator facing 3/4 toward camera
            p.spawn((
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(gm(&a.mat_pilot_green).clone()),
                Transform::from_translation(loc(0.0, 0.02, 0.02)).with_scale(Vec3::splat(0.76)),
            ));
            // Cute ears peeking out under aviator cap
            for ex in [-0.28_f32, 0.28] {
                p.spawn((
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(gm(&a.mat_pilot_green).clone()),
                    Transform::from_translation(loc(ex, 0.24, 0.08)).with_scale(Vec3::new(0.18, 0.20, 0.16)),
                ));
            }
            // Oval snout & nostrils angled forward-right
            p.spawn((
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(gm(&a.mat_pilot_snout).clone()),
                Transform::from_translation(loc(0.14, -0.06, 0.34)).with_scale(Vec3::new(0.32, 0.24, 0.24)),
            ));
            if !ghost {
                for nx in [0.08_f32, 0.20] {
                    spawn_cyl_z(p, &a.cyl, &a.mat_eye_dark, loc(nx, -0.06, 0.45), 0.06, 0.06);
                }
                // Happy wide grin below snout
                spawn_box(p, &a.cube, &a.mat_eye_dark, loc(0.12, -0.22, 0.30), Vec3::new(0.24, 0.055, 0.12), rot_z);
                // Fitted leather aviator cap + brass-rimmed twin goggles with cyan lenses
                p.spawn((
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(a.mat_leather.clone()),
                    Transform::from_translation(loc(0.0, 0.20, 0.0)).with_scale(Vec3::new(0.78, 0.44, 0.78)),
                ));
                for ex in [-0.14_f32, 0.16] {
                    spawn_cyl_z(p, &a.cyl, &a.mat_eye_white, loc(ex + 0.06, 0.08, 0.34), 0.20, 0.12);
                    spawn_cyl_z(p, &a.cyl, &a.mat_eye_dark, loc(ex + 0.08, 0.08, 0.39), 0.09, 0.08);
                    spawn_cyl_z(p, &a.cyl, &a.mat_brass, loc(ex + 0.04, 0.26, 0.35), 0.21, 0.10);
                    spawn_cyl_z(p, &a.cyl, &a.mat_glass, loc(ex + 0.04, 0.26, 0.40), 0.15, 0.08);
                }
            }
        }
        PartKind::Wheel | PartKind::PowerWheel => {
            // Exposed coil-spring shock absorber clearly visible above the dropped tire!
            let tire_y = -0.20 + susp * 0.45;
            spawn_box(p, &a.cube, gm(&a.mat_steel_dark), loc(0.0, 0.42, 0.0), Vec3::new(0.46, 0.12, 0.56), rot_z);
            for side in [-0.20_f32, 0.20] {
                // Inner chrome shock piston shaft
                spawn_box(p, &a.cube, gm(&a.mat_chrome), loc(0.0, 0.12 + susp * 0.2, side), Vec3::new(0.09, 0.62 - susp * 0.4, 0.09), rot_z);
                // 5 visible metallic coil rings
                for ri in 0..5usize {
                    let ry = -0.05 + ri as f32 * 0.105 - susp * 0.18;
                    spawn_box(p, &a.cube, gm(&a.mat_iron), loc(0.0, ry, side), Vec3::new(0.24, 0.042, 0.24), rot_z + 0.12);
                }
            }
            let hub_mat = if kind == PartKind::PowerWheel { gm(&a.mat_brass) } else { gm(&a.mat_rim) };
            for side in [-0.36_f32, 0.36] {
                spawn_cyl_z(p, &a.cyl, gm(&a.mat_tire), loc(0.0, tire_y, side), 0.88, 0.28);
                spawn_cyl_z(p, &a.cyl, hub_mat, loc(0.0, tire_y, side * 1.18), 0.44, 0.16);
                let sp = rot_z - wheel_spin;
                spawn_box(p, &a.cube, gm(&a.mat_steel_dark), loc(0.0, tire_y, side * 1.38), Vec3::new(0.36, 0.075, 0.05), sp);
                spawn_box(p, &a.cube, gm(&a.mat_steel_dark), loc(0.0, tire_y, side * 1.38), Vec3::new(0.075, 0.36, 0.05), sp);
            }
            if !ghost {
                p.spawn((
                    Mesh3d(a.quad.clone()),
                    MeshMaterial3d(a.mat_shadow.clone()),
                    Transform::from_translation(loc(0.0, tire_y - 0.43, 0.0))
                        .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                        .with_scale(Vec3::new(1.1, 1.2, 1.0)),
                ));
            }
        }
        PartKind::Motor => {
            // Open-sided weathered wooden crate housing dark engine + 3 spinning brass gears!
            spawn_open_crate_frame(p, a, loc, rot_z, gm(&a.mat_wood_rail), gm(&a.mat_iron));
            spawn_box(p, &a.cube, gm(&a.mat_steel_dark), loc(-0.02, -0.06, 0.0), Vec3::new(0.66, 0.62, 0.66), rot_z);
            spawn_box(p, &a.cube, gm(&a.mat_chrome), loc(0.22, 0.46, 0.0), Vec3::new(0.14, 0.36, 0.14), rot_z - 0.15);
            spawn_box(p, &a.cube, gm(&a.mat_chrome), loc(0.28, 0.62, 0.0), Vec3::new(0.24, 0.12, 0.12), rot_z);
            let gs = anim_t * 6.0;
            for (gx, gy, diam, spd) in [(-0.10_f32, -0.04, 0.34, 1.0), (0.14, 0.12, 0.24, -1.4), (0.16, -0.18, 0.20, -1.6)] {
                for sz in [-0.36_f32, 0.36] {
                    spawn_cyl_z(p, &a.cyl, gm(&a.mat_brass), loc(gx, gy, sz), diam, 0.08);
                    spawn_box(p, &a.cube, gm(&a.mat_gold), loc(gx, gy, sz * 1.12), Vec3::new(diam * 0.85, 0.06, 0.05), gs * spd);
                }
            }
        }
        PartKind::Rocket => {
            let dir_ang = rot_z + (dir as f32) * PI * 0.5;
            let (ds, dc) = dir_ang.sin_cos();
            // Rounded glossy crimson pressurized bottle + nose dome + silver straps + nozzle collar
            p.spawn((
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(gm(&a.mat_rocket_red).clone()),
                Transform::from_translation(pos)
                    .with_rotation(Quat::from_rotation_z(dir_ang - PI * 0.5))
                    .with_scale(Vec3::new(0.48, 0.82, 0.48)),
            ));
            p.spawn((
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(gm(&a.mat_rocket_red).clone()),
                Transform::from_translation(pos + Vec3::new(dc * 0.36, ds * 0.36, 0.0)).with_scale(Vec3::splat(0.48)),
            ));
            p.spawn((
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(gm(&a.mat_rocket_red).clone()),
                Transform::from_translation(pos - Vec3::new(dc * 0.34, ds * 0.34, 0.0)).with_scale(Vec3::splat(0.46)),
            ));
            for off in [-0.18_f32, 0.18] {
                p.spawn((
                    Mesh3d(a.cyl.clone()),
                    MeshMaterial3d(gm(&a.mat_chrome).clone()),
                    Transform::from_translation(pos + Vec3::new(dc * off, ds * off, 0.0))
                        .with_rotation(Quat::from_rotation_z(dir_ang - PI * 0.5))
                        .with_scale(Vec3::new(0.52, 0.10, 0.52)),
                ));
            }
            // Nozzle brass collar
            p.spawn((
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(gm(&a.mat_brass).clone()),
                Transform::from_translation(pos - Vec3::new(dc * 0.52, ds * 0.52, 0.0))
                    .with_rotation(Quat::from_rotation_z(dir_ang - PI * 0.5))
                    .with_scale(Vec3::new(0.24, 0.22, 0.24)),
            ));
            if rocket_firing && !ghost {
                let flicker = 0.88 + 0.30 * (anim_t * 36.0).sin().abs();
                p.spawn((
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(a.mat_flame.clone()),
                    Transform::from_translation(pos - Vec3::new(dc * 0.86, ds * 0.86, 0.0))
                        .with_rotation(Quat::from_rotation_z(dir_ang))
                        .with_scale(Vec3::new(0.86 * flicker, 0.38, 0.38)),
                ));
                p.spawn((
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(a.mat_flame_core.clone()),
                    Transform::from_translation(pos - Vec3::new(dc * 0.72, ds * 0.72, 0.0))
                        .with_rotation(Quat::from_rotation_z(dir_ang))
                        .with_scale(Vec3::new(0.52 * flicker, 0.22, 0.22)),
                ));
            }
            if ghost {
                spawn_beam(p, &a.cube, &a.mat_ghost_arrow, pos - Vec3::new(dc * 0.92, ds * 0.92, 0.0), pos + Vec3::new(dc * 0.92, ds * 0.92, 0.0), 0.10);
            }
        }
        PartKind::Balloon => {
            if balloon_attached || ghost {
                let bob = (anim_t * 2.4 + pos.x).sin() * 0.06;
                let bp = pos + Vec3::new(0.0, 1.25 + bob, 0.0);
                spawn_beam(p, &a.cube, gm(&a.mat_rope), pos + Vec3::new(0.0, -0.56, 0.0), bp + Vec3::new(0.0, -0.46, 0.0), 0.045);
                p.spawn((
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(gm(&a.mat_balloon_red).clone()),
                    Transform::from_translation(bp + Vec3::new(0.0, -0.52, 0.0)).with_scale(Vec3::new(0.22, 0.16, 0.22)),
                ));
                p.spawn((
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(gm(&a.mat_balloon_red).clone()),
                    Transform::from_translation(bp).with_scale(Vec3::new(1.04, 1.18, 1.04)),
                ));
            }
        }
        PartKind::Fan => {
            let dir_ang = rot_z + (dir as f32) * PI * 0.5;
            p.spawn((
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(gm(&a.mat_fan_teal).clone()),
                Transform::from_translation(pos)
                    .with_rotation(Quat::from_rotation_z(dir_ang - PI * 0.5))
                    .with_scale(Vec3::new(0.84, 0.38, 0.84)),
            ));
            let spin = anim_t * 14.0;
            p.spawn((
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(gm(&a.mat_chrome).clone()),
                Transform::from_translation(pos)
                    .with_rotation(Quat::from_rotation_z(dir_ang) * Quat::from_rotation_x(spin))
                    .with_scale(Vec3::new(0.08, 0.72, 0.14)),
            ));
        }
        PartKind::Wing => {
            spawn_box(p, &a.cube, gm(&a.mat_wing_cream), loc(0.0, 0.18, 0.0), Vec3::new(1.38, 0.12, 1.85), rot_z - 0.08);
            spawn_box(p, &a.cube, gm(&a.mat_wood_dark), loc(0.0, -0.10, 0.0), Vec3::new(0.14, 0.52, 0.14), rot_z);
        }
    }
}

/// Natural Mediterranean coastal pine tree planted firmly in grass (flat layered canopies, NOT plastic balls!).
fn spawn_coastal_pine(p: &mut ChildSpawnerCommands, a: &BadPiggiesAssets, base: Vec3, scale: f32) {
    spawn_box(p, &a.cyl, &a.mat_tree_trunk, base + Vec3::new(0.0, 0.75 * scale, 0.0), Vec3::new(0.24 * scale, 1.5 * scale, 0.24 * scale), 0.05);
    spawn_box(p, &a.cyl, &a.mat_tree_trunk, base + Vec3::new(0.18 * scale, 1.25 * scale, 0.08 * scale), Vec3::new(0.14 * scale, 0.85 * scale, 0.14 * scale), -0.45);
    for (ox, oy, oz, sx, sy, sz, lt) in [
        (0.0_f32, 1.65, 0.0, 1.95, 0.62, 1.65, false),
        (-0.55, 1.48, 0.12, 1.25, 0.50, 1.15, true),
        (0.62, 1.56, -0.08, 1.32, 0.52, 1.22, true),
        (-0.08, 2.02, 0.06, 1.42, 0.48, 1.28, true),
    ] {
        p.spawn((
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(if lt { a.mat_tree_leaf_lt.clone() } else { a.mat_tree_leaf.clone() }),
            Transform::from_translation(base + Vec3::new(ox * scale, oy * scale, oz * scale))
                .with_scale(Vec3::new(sx * scale, sy * scale, sz * scale)),
        ));
    }
}

pub(super) fn sync_bad_piggies_3d(
    mut commands: Commands,
    s: Res<Session>,
    assets: Option<Res<BadPiggiesAssets>>,
    mut meshes: ResMut<Assets<Mesh>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut state: ResMut<BadPiggiesSceneState>,
    static_q: Query<Entity, With<BpStaticRoot>>,
    dyn_q: Query<Entity, With<BpDynRoot>>,
    mut sky_q: Query<&mut Transform, With<BpSkyBackdrop>>,
) {
    let Some(a) = assets else { return };
    if s.mode != GameMode::BadPiggies || s.library_open {
        for e in &static_q { commands.entity(e).despawn(); }
        for e in &dyn_q { commands.entity(e).despawn(); }
        state.built_level = None;
        return;
    }

    let g = &s.bad_piggies;
    let lvl = g.level();
    let sunset = g.is_sunset_level();

    if state.built_level != Some(g.level_idx) {
        for e in &static_q { commands.entity(e).despawn(); }
        state.built_level = Some(g.level_idx);

        commands.spawn((BpStaticRoot, Transform::default(), Visibility::Visible)).with_children(|p| {
            let (kc, kl, fc, fl) = if sunset {
                (Color::srgb(1.0, 0.72, 0.44), 4_800.0, Color::srgb(0.68, 0.56, 0.78), 1_450.0)
            } else {
                (Color::srgb(1.0, 0.96, 0.88), 5_100.0, Color::srgb(0.68, 0.86, 1.0), 1_600.0)
            };
            p.spawn((DirectionalLight { color: kc, illuminance: kl, shadows_enabled: false, ..default() }, Transform::from_xyz(-14.0, 22.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y)));
            p.spawn((DirectionalLight { color: fc, illuminance: fl, shadows_enabled: false, ..default() }, Transform::from_xyz(16.0, 12.0, 10.0).looking_at(Vec3::ZERO, Vec3::Y)));
            p.spawn((DirectionalLight { color: Color::srgb(1.0, 0.90, 0.76), illuminance: 880.0, shadows_enabled: false, ..default() }, Transform::from_xyz(0.0, 8.0, -24.0).looking_at(Vec3::ZERO, Vec3::Y)));

            // Studio-painted sunlit Pixar sky vista panorama (NO sci-fi skyscrapers or cranes!)
            p.spawn((
                BpSkyBackdrop,
                Mesh3d(a.quad.clone()),
                MeshMaterial3d(if sunset { a.mat_sky_sunset.clone() } else { a.mat_sky_day.clone() }),
                Transform::from_xyz(0.0, 0.0, -90.0).with_scale(Vec3::new(158.0, 72.0, 1.0)),
            ));

            // Faded textured coastal sea in valley
            p.spawn((
                Mesh3d(a.water_mesh.clone()),
                MeshMaterial3d(if sunset { a.mat_water_sunset.clone() } else { a.mat_water_day.clone() }),
                Transform::from_xyz(0.0, lvl.water_y, 0.0),
            ));

            let base_y = lvl.water_y - 2.2;
            // Background sculpted sandstone mesa cliffs rising behind left workshop pad (echoes approved mockups!)
            for (mx, my, mz, sx, sy, sz) in [
                (lvl.start_x - 8.5, lvl.start_y + 2.8, -5.8, 12.0, 11.5, 4.5),
                (lvl.start_x - 2.8, lvl.start_y + 1.8, -6.2, 8.5, 9.5, 4.0),
                (lvl.start_x - 14.0, lvl.start_y + 3.6, -5.2, 10.0, 13.0, 5.2),
            ] {
                spawn_box(p, &a.cube, &a.mat_mesa_dark, Vec3::new(mx, my, mz), Vec3::new(sx, sy, sz), 0.03);
                spawn_box(p, &a.cube, &a.mat_grass, Vec3::new(mx, my + sy * 0.5 + 0.1, mz), Vec3::new(sx + 0.2, 0.42, sz + 0.2), 0.03);
            }

            // Extruded sloped 3D hillside canyon terrain segments
            for w in lvl.terrain.windows(2) {
                let (p0, p1) = (w[0], w[1]);
                let dx = p1[0] - p0[0];
                let dy = p1[1] - p0[1];
                let len = (dx * dx + dy * dy).sqrt();
                if len < 0.05 || (p0[1] < lvl.water_y && p1[1] < lvl.water_y) {
                    continue;
                }
                let ang = dy.atan2(dx);
                let mx = 0.5 * (p0[0] + p1[0]);
                let my = 0.5 * (p0[1] + p1[1]);
                let cliff_mesh = meshes.add(build_terrain_slice_mesh(p0[0], p0[1], p1[0], p1[1], base_y, TRACK_HALF_Z));
                p.spawn((Mesh3d(cliff_mesh), MeshMaterial3d(a.mat_cliff.clone()), Transform::default()));
                // Natural meadow grass shoulders + textured dirt wheel-rut track
                spawn_box(p, &a.cube, &a.mat_grass, Vec3::new(mx, my - 0.10, 0.0), Vec3::new(len + 0.18, 0.30, TRACK_HALF_Z * 2.12), ang);
                spawn_box(p, &a.cube, &a.mat_dirt, Vec3::new(mx, my + 0.02, 0.0), Vec3::new(len + 0.14, 0.13, 2.65), ang);

                // Grounded Mediterranean coastal pines & mossy boulders on rear grassy shoulder
                if dx.abs() > 4.5 && my > 0.4 {
                    spawn_coastal_pine(p, &a, Vec3::new(mx, my + 0.02, -2.18), 0.92 + (mx.abs() % 0.25));
                    // Scattered sandstone boulders along rear edge
                    p.spawn((Mesh3d(a.sphere.clone()), MeshMaterial3d(a.mat_cliff.clone()), Transform::from_xyz(mx + 1.8, my + 0.14, -2.05).with_scale(Vec3::new(0.85, 0.52, 0.72))));
                    p.spawn((Mesh3d(a.sphere.clone()), MeshMaterial3d(a.mat_stone.clone()), Transform::from_xyz(mx - 1.5, my + 0.10, -2.12).with_scale(Vec3::new(0.62, 0.42, 0.58))));
                }
            }

            // Timber-and-stone starting workshop terrace (`tex-bridge-planks.png` + stone border!)
            spawn_box(p, &a.cube, &a.mat_stone, Vec3::new(lvl.start_x, lvl.start_y - 0.02, 0.0), Vec3::new(6.6, 0.28, 4.1), 0.0);
            spawn_box(p, &a.cube, &a.mat_plank_deck, Vec3::new(lvl.start_x, lvl.start_y + 0.13, 0.0), Vec3::new(6.1, 0.10, 3.6), 0.0);

            // Wooden plank jump ramps with timber support posts & rustic side railings
            for rm in &lvl.ramps {
                let dx = rm.x1 - rm.x0;
                let dy = rm.y1 - rm.y0;
                let len = (dx * dx + dy * dy).sqrt();
                let ang = dy.atan2(dx);
                let mx = 0.5 * (rm.x0 + rm.x1);
                let my = 0.5 * (rm.y0 + rm.y1);
                spawn_box(p, &a.cube, &a.mat_plank_deck, Vec3::new(mx, my - 0.06, 0.0), Vec3::new(len, 0.22, 3.1), ang);
                for sz in [-1.38_f32, 1.38] {
                    spawn_box(p, &a.cube, &a.mat_wood_dark, Vec3::new(rm.x1 - 0.35, (rm.y1 + base_y) * 0.5, sz), Vec3::new(0.28, (rm.y1 - base_y).max(2.0), 0.28), 0.0);
                    spawn_box(p, &a.cube, &a.mat_wood_dark, Vec3::new(rm.x0 + 0.45, rm.y0 + 0.42, sz), Vec3::new(0.16, 0.85, 0.16), 0.0);
                    spawn_box(p, &a.cube, &a.mat_wood_dark, Vec3::new(rm.x1 - 0.35, rm.y1 + 0.42, sz), Vec3::new(0.16, 0.85, 0.16), 0.0);
                    spawn_beam(p, &a.cube, &a.mat_rope, Vec3::new(rm.x0 + 0.45, rm.y0 + 0.72, sz), Vec3::new(rm.x1 - 0.35, rm.y1 + 0.72, sz), 0.06);
                }
            }

            // Rustic wooden finish flag & checkered cloth
            spawn_box(p, &a.cyl, &a.mat_wood_dark, Vec3::new(lvl.goal_x, lvl.goal_y + 1.9, -1.5), Vec3::new(0.14, 3.8, 0.14), 0.0);
            for r in 0..4usize {
                for c in 0..5usize {
                    let mat = if (r + c) % 2 == 0 { &a.mat_flag_white } else { &a.mat_flag_dark };
                    spawn_box(p, &a.cube, mat, Vec3::new(lvl.goal_x + 0.18 + c as f32 * 0.30, lvl.goal_y + 2.75 + r as f32 * 0.30, -1.5), Vec3::new(0.30, 0.30, 0.06), 0.0);
                }
            }
        });
    }

    // Track panorama billboard behind camera
    if let Ok(cam_xf) = cameras.single() {
        let cam_pos = cam_xf.translation();
        let cam_fwd = cam_xf.forward().as_vec3();
        let cam_rot = cam_xf.to_scale_rotation_translation().1;
        for mut sky_tf in &mut sky_q {
            sky_tf.translation = cam_pos + cam_fwd * 92.0 + Vec3::new(0.0, 3.2, 0.0);
            sky_tf.rotation = cam_rot;
            sky_tf.scale = Vec3::new(152.0, 68.0, 1.0);
        }
    }

    // Rebuild dynamic entities (faceted 3D golden stars, blueprint grid, vehicle, soft smoke puffs)
    for e in &dyn_q { commands.entity(e).despawn(); }
    commands.spawn((BpDynRoot, Transform::default(), Visibility::Visible)).with_children(|p| {
        for (si, &sp) in lvl.stars.iter().enumerate() {
            let collected = g.sim.as_ref().is_some_and(|sim| sim.stars_collected.get(si).copied().unwrap_or(false));
            if collected { continue; }
            let bob = (g.anim_time * 3.0 + si as f32 * 1.4).sin() * 0.14;
            let spin = g.anim_time * 1.6 + si as f32;
            p.spawn((
                Mesh3d(a.star_mesh.clone()),
                MeshMaterial3d(a.mat_gold.clone()),
                Transform::from_xyz(sp[0], sp[1] + bob, 0.0).with_rotation(Quat::from_rotation_y(spin)),
            ));
        }

        if let Some(sim) = &g.sim {
            for c in &sim.cells {
                if c.broken && c.kind != PartKind::Pilot { continue; }
                spawn_part_3d(
                    p, &a, c.kind, c.dir, Vec3::new(c.pos[0], c.pos[1], 0.0),
                    c.rot, c.wheel_spin, c.susp_compress, c.damaged, c.rocket_firing,
                    c.balloon_attached, g.anim_time, false,
                );
            }
            for pt in &sim.particles {
                match pt.kind {
                    BpParticleKind::Smoke | BpParticleKind::Dust => {
                        let s = pt.size * 2.4 * (0.7 + pt.life / pt.max_life * 0.9);
                        p.spawn((
                            Mesh3d(a.quad.clone()),
                            MeshMaterial3d(a.mat_smoke.clone()),
                            Transform::from_xyz(pt.pos[0], pt.pos[1], pt.pos[2] + 0.15).with_scale(Vec3::splat(s)),
                        ));
                    }
                    BpParticleKind::Flame => {
                        p.spawn((
                            Mesh3d(a.sphere.clone()),
                            MeshMaterial3d(a.mat_flame.clone()),
                            Transform::from_xyz(pt.pos[0], pt.pos[1], pt.pos[2]).with_scale(Vec3::splat(pt.size * (1.0 - pt.life / pt.max_life * 0.4))),
                        ));
                    }
                    BpParticleKind::WoodChip => {
                        p.spawn((
                            Mesh3d(a.cube.clone()),
                            MeshMaterial3d(a.mat_wood.clone()),
                            Transform::from_xyz(pt.pos[0], pt.pos[1], pt.pos[2]).with_scale(Vec3::splat(pt.size)),
                        ));
                    }
                    BpParticleKind::Spark | BpParticleKind::StarBurst => {
                        p.spawn((
                            Mesh3d(a.sphere.clone()),
                            MeshMaterial3d(a.mat_spark.clone()),
                            Transform::from_xyz(pt.pos[0], pt.pos[1], pt.pos[2]).with_scale(Vec3::splat(pt.size)),
                        ));
                    }
                }
            }
        } else {
            let o = g.grid_origin();
            let x0 = o[0] - 0.5;
            let x1 = o[0] + (GRID_W as f32 - 0.5);
            let y0 = o[1] - 0.5;
            let y1 = o[1] + (GRID_H as f32 - 0.5);
            // Crisp single-layer translucent blueprint tiles (no confusing double-layer wireframe!)
            for r in 0..GRID_H {
                for c in 0..GRID_W {
                    let wp = g.cell_world_pos(c, r);
                    let hovered = g.hover_cell == Some((c, r));
                    let mat = if hovered && g.tool == BuildTool::Remove {
                        a.mat_grid_cell_del.clone()
                    } else if hovered {
                        a.mat_grid_cell_hi.clone()
                    } else {
                        a.mat_grid_cell_bg.clone()
                    };
                    p.spawn((
                        Mesh3d(a.quad.clone()),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(wp[0], wp[1], -0.46)
                            .with_scale(Vec3::splat(CELL_SIZE - 0.06)),
                    ));
                }
            }
            for c in 0..=GRID_W {
                let x = x0 + c as f32 * CELL_SIZE;
                spawn_beam(p, &a.cube, &a.mat_grid_line, Vec3::new(x, y0, -0.42), Vec3::new(x, y1, -0.42), 0.036);
            }
            for r in 0..=GRID_H {
                let y = y0 + r as f32 * CELL_SIZE;
                spawn_beam(p, &a.cube, &a.mat_grid_line, Vec3::new(x0, y, -0.42), Vec3::new(x1, y, -0.42), 0.036);
            }
            for c in 0..=GRID_W {
                for r in 0..=GRID_H {
                    p.spawn((
                        Mesh3d(a.sphere.clone()),
                        MeshMaterial3d(a.mat_grid_node.clone()),
                        Transform::from_xyz(x0 + c as f32 * CELL_SIZE, y0 + r as f32 * CELL_SIZE, -0.40)
                            .with_scale(Vec3::splat(0.085)),
                    ));
                }
            }
            for part in &g.blueprint.parts {
                let wp = g.cell_world_pos(part.col, part.row);
                spawn_part_3d(p, &a, part.kind, part.dir, Vec3::new(wp[0], wp[1], 0.0), 0.0, 0.0, 0.0, false, false, true, g.anim_time, false);
            }
            if g.tool == BuildTool::Place {
                if let Some((hc, hr)) = g.hover_cell {
                    if g.blueprint.part_at(hc, hr).is_none() && g.remaining_count(g.selected_part) > 0 {
                        let wp = g.cell_world_pos(hc, hr);
                        spawn_part_3d(p, &a, g.selected_part, g.selected_dir, Vec3::new(wp[0], wp[1], 0.0), 0.0, 0.0, 0.0, false, false, true, g.anim_time, true);
                    }
                }
            }
        }
    });
}

fn pointer_blocked_by_hud(pos: Vec2, w: f32, h: f32, g: &BadPiggiesGame) -> bool {
    let k = (w / DESIGN_W).min(h / DESIGN_H).max(0.45);
    let ox = (w - DESIGN_W * k) * 0.5;
    let oy = (h - DESIGN_H * k) * 0.5;
    let dx = (pos.x - ox) / k;
    let dy = (pos.y - oy) / k;
    if g.level_drawer_open {
        return true;
    }
    if g.sim.as_ref().is_some_and(|sim| sim.outcome != SimOutcome::Running) {
        return true;
    }
    if dy <= 82.0 {
        return true;
    }
    if !g.is_simulating() && dx <= 116.0 && dy >= 134.0 && dy <= 364.0 {
        return true;
    }
    if dx >= 1478.0 && dy >= 246.0 && dy <= 434.0 {
        return true;
    }
    if !g.is_simulating() && dy >= 584.0 && dx >= 240.0 && dx <= 1180.0 {
        return true;
    }
    if dy >= 638.0 && (dx <= 360.0 || dx >= 1142.0) {
        return true;
    }
    if g.is_simulating() && dy >= 514.0 && dx >= 1060.0 {
        return true;
    }
    false
}

fn ray_to_grid_cell(
    game: &BadPiggiesGame,
    camera: &Camera,
    cam_xf: &GlobalTransform,
    cursor_px: Vec2,
) -> Option<(usize, usize)> {
    let ray = camera.viewport_to_world(cam_xf, cursor_px).ok()?;
    let d = *ray.direction;
    if d.z.abs() < 1e-4 {
        return None;
    }
    let t = -ray.origin.z / d.z;
    if t <= 0.0 {
        return None;
    }
    let hit = ray.origin + d * t;
    let o = game.grid_origin();
    let gx = (hit.x - o[0]) / CELL_SIZE;
    let gy = (hit.y - o[1]) / CELL_SIZE;
    if gx < -0.68 || gx > GRID_W as f32 - 0.32 || gy < -0.68 || gy > GRID_H as f32 - 0.32 {
        return None;
    }
    let col = gx.round().clamp(0.0, (GRID_W - 1) as f32) as usize;
    let row = gy.round().clamp(0.0, (GRID_H - 1) as f32) as usize;
    Some((col, row))
}

pub(super) fn bad_piggies_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheels: EventReader<MouseWheel>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut state: ResMut<BadPiggiesSceneState>,
    mut s: ResMut<Session>,
) {
    if s.mode != GameMode::BadPiggies || s.library_open || s.help_open {
        state.orbit_dragging = false;
        state.active_touch = None;
        state.last_paint_cell = None;
        state.pinch_dist = None;
        state.pinch_mid = None;
        wheels.clear();
        return;
    }

    if keys.just_pressed(KeyCode::Space) {
        if s.bad_piggies.is_simulating() { s.bad_piggies.stop_sim(); } else { let _ = s.bad_piggies.start_sim(); }
        s.ui_dirty = true;
        return;
    }
    if keys.just_pressed(KeyCode::KeyR) && s.bad_piggies.is_simulating() {
        apply_bad_piggies_action(&mut s, BadPiggiesAction::RetrySim);
    }
    if keys.just_pressed(KeyCode::KeyJ) { apply_bad_piggies_action(&mut s, BadPiggiesAction::TriggerRockets); }
    if keys.just_pressed(KeyCode::KeyK) { apply_bad_piggies_action(&mut s, BadPiggiesAction::ToggleFans); }
    if keys.just_pressed(KeyCode::KeyL) { apply_bad_piggies_action(&mut s, BadPiggiesAction::ReleaseBalloons); }
    if s.bad_piggies.is_simulating() {
        if keys.pressed(KeyCode::KeyD) { s.bad_piggies.set_motor_drive(1); }
        else if keys.pressed(KeyCode::KeyA) { s.bad_piggies.set_motor_drive(-1); }
        else if keys.just_released(KeyCode::KeyD) || keys.just_released(KeyCode::KeyA) { s.bad_piggies.set_motor_drive(0); }
    }
    if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd) { s.bad_piggies.zoom_by(0.84); }
    else if keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract) { s.bad_piggies.zoom_by(1.18); }
    if keys.pressed(KeyCode::ArrowLeft) { s.bad_piggies.orbit_by(0.030, 0.0); }
    if keys.pressed(KeyCode::ArrowRight) { s.bad_piggies.orbit_by(-0.030, 0.0); }
    if keys.pressed(KeyCode::ArrowUp) { s.bad_piggies.orbit_by(0.0, 0.022); }
    if keys.pressed(KeyCode::ArrowDown) { s.bad_piggies.orbit_by(0.0, -0.022); }

    for ev in wheels.read() {
        let delta = match ev.unit { MouseScrollUnit::Line => ev.y, MouseScrollUnit::Pixel => ev.y * 0.04 };
        if delta.abs() > 0.001 { s.bad_piggies.zoom_by((1.0 - delta * 0.12).clamp(0.75, 1.32)); }
    }

    let (Ok(window), Ok((camera, cam_xf))) = (windows.single(), cameras.single()) else { return };
    let w = window.width();
    let h = window.height();

    if touches.iter_just_canceled().next().is_some() {
        state.active_touch = None;
        state.last_paint_cell = None;
        state.pinch_dist = None;
        state.pinch_mid = None;
    }

    // Touch controls (mutually exclusive with mouse):
    // - 1 finger in build mode: 100% dedicated to blueprint grid (tap to place/rotate/remove, slide to paint!)
    // - 2 fingers: pinch zoom + drag midpoint to orbit 3D camera
    let pts: Vec<_> = touches.iter().collect();
    let touch_active = !pts.is_empty()
        || state.active_touch.is_some()
        || touches.iter_just_released().next().is_some()
        || touches.iter_just_canceled().next().is_some();

    if pts.len() >= 2 {
        state.active_touch = None;
        state.last_paint_cell = None;
        let p0 = pts[0].position();
        let p1 = pts[1].position();
        let d = p0.distance(p1);
        let mid = (p0 + p1) * 0.5;
        if let Some(prev) = state.pinch_dist {
            if d > 10.0 && prev > 10.0 { s.bad_piggies.zoom_by((prev / d).clamp(0.85, 1.18)); }
        }
        if let Some(prev_mid) = state.pinch_mid {
            let delta = mid - prev_mid;
            s.bad_piggies.orbit_by(-delta.x * 0.006, delta.y * 0.0045);
        }
        state.pinch_dist = Some(d);
        state.pinch_mid = Some(mid);
    } else {
        state.pinch_dist = None;
        state.pinch_mid = None;
        if state.active_touch.is_none() {
            if let Some(t) = touches.iter_just_pressed().next() {
                let p = t.position();
                if !pointer_blocked_by_hud(p, w, h, &s.bad_piggies) && !s.bad_piggies.is_simulating() {
                    if let Some((c, r)) = ray_to_grid_cell(&s.bad_piggies, camera, cam_xf, p) {
                        state.active_touch = Some(t.id());
                        state.last_paint_cell = Some((c, r));
                        s.bad_piggies.click_grid_cell(c, r);
                        if s.bad_piggies.ui_dirty { s.bad_piggies.ui_dirty = false; s.ui_dirty = true; }
                    }
                }
            }
        }
        if let Some(tid) = state.active_touch {
            if let Some(t) = touches.get_pressed(tid) {
                if !s.bad_piggies.is_simulating() {
                    if let Some((c, r)) = ray_to_grid_cell(&s.bad_piggies, camera, cam_xf, t.position()) {
                        if state.last_paint_cell != Some((c, r)) {
                            state.last_paint_cell = Some((c, r));
                            s.bad_piggies.place_or_paint_cell(c, r);
                            if s.bad_piggies.ui_dirty { s.bad_piggies.ui_dirty = false; s.ui_dirty = true; }
                        }
                    }
                }
            } else {
                state.active_touch = None;
                state.last_paint_cell = None;
            }
        }
    }

    if touch_active {
        return;
    }

    let Some(cursor) = window.cursor_position() else { return };
    let blocked = pointer_blocked_by_hud(cursor, w, h, &s.bad_piggies);
    if !s.bad_piggies.is_simulating() && !blocked {
        s.bad_piggies.hover_cell = ray_to_grid_cell(&s.bad_piggies, camera, cam_xf, cursor);
    } else {
        s.bad_piggies.hover_cell = None;
    }

    if mouse.just_pressed(MouseButton::Right) && !blocked {
        state.last_cursor = cursor;
        state.right_dragged = false;
        state.orbit_dragging = true;
        return;
    }
    if mouse.pressed(MouseButton::Right) && state.orbit_dragging {
        let delta = cursor - state.last_cursor;
        if delta.length() > 1.5 {
            state.right_dragged = true;
            s.bad_piggies.orbit_by(-delta.x * 0.0075, delta.y * 0.0055);
        }
        state.last_cursor = cursor;
        return;
    }
    if mouse.just_released(MouseButton::Right) {
        if !state.right_dragged && !blocked && !s.bad_piggies.is_simulating() {
            if let Some((c, r)) = ray_to_grid_cell(&s.bad_piggies, camera, cam_xf, cursor) {
                s.bad_piggies.remove_at(c, r);
                if s.bad_piggies.ui_dirty { s.bad_piggies.ui_dirty = false; s.ui_dirty = true; }
            }
        }
        state.orbit_dragging = false;
        return;
    }

    // Left mouse in build mode: 100% dedicated to grid (never spins camera on miss!)
    if mouse.just_pressed(MouseButton::Left) && !blocked && !s.bad_piggies.is_simulating() {
        state.last_cursor = cursor;
        if let Some((c, r)) = ray_to_grid_cell(&s.bad_piggies, camera, cam_xf, cursor) {
            state.last_paint_cell = Some((c, r));
            s.bad_piggies.click_grid_cell(c, r);
            if s.bad_piggies.ui_dirty { s.bad_piggies.ui_dirty = false; s.ui_dirty = true; }
        }
    } else if mouse.pressed(MouseButton::Left) && state.last_paint_cell.is_some() && !s.bad_piggies.is_simulating() {
        if let Some((c, r)) = ray_to_grid_cell(&s.bad_piggies, camera, cam_xf, cursor) {
            if state.last_paint_cell != Some((c, r)) {
                state.last_paint_cell = Some((c, r));
                s.bad_piggies.place_or_paint_cell(c, r);
                if s.bad_piggies.ui_dirty { s.bad_piggies.ui_dirty = false; s.ui_dirty = true; }
            }
        }
    } else if mouse.just_released(MouseButton::Left) {
        state.last_paint_cell = None;
    }
}

pub(super) fn bad_piggies_sfx_system(
    mut s: ResMut<Session>,
    bank: Option<Res<BadPiggiesSfxBank>>,
    mut commands: Commands,
) {
    let Some(bank) = bank else { return };
    while let Some(sfx) = s.bad_piggies.sfx_queue.pop_front() {
        let clip = match sfx {
            BpSfx::Place => bank.place.clone(),
            BpSfx::Remove => bank.remove.clone(),
            BpSfx::Rocket => bank.rocket.clone(),
            BpSfx::Motor => bank.motor.clone(),
            BpSfx::BalloonPop => bank.pop.clone(),
            BpSfx::Crack => bank.crack.clone(),
            BpSfx::Smash => bank.smash.clone(),
            BpSfx::Star => bank.star.clone(),
            BpSfx::Victory => bank.victory.clone(),
            BpSfx::Fail => bank.fail.clone(),
        };
        commands.spawn((AudioPlayer::new(clip), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.55))));
    }
}

fn hud_btn(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    txt: &str,
    action: BadPiggiesAction,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    ox: f32,
    oy: f32,
    k: f32,
    bg: Color,
    border: Color,
    fg: Color,
    fs: f32,
    rad: f32,
) {
    p.spawn((
        Button,
        ButtonTone(bg),
        Action::BadPiggies(action),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(ox + x * k),
            top: Val::Px(oy + y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px((1.8 * k).max(1.0))),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor(border),
        BorderRadius::all(Val::Px(rad * k)),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(txt),
            TextFont { font: art.font.clone(), font_size: fs * k, ..default() },
            TextColor(fg),
            TextLayout::new_with_justify(JustifyText::Center),
        ));
    });
}

fn panel(p: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, h: f32, ox: f32, oy: f32, k: f32, bg: Color, border: Color, rad: f32) -> Entity {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(ox + x * k),
            top: Val::Px(oy + y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            border: UiRect::all(Val::Px((1.6 * k).max(1.0))),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor(border),
        BorderRadius::all(Val::Px(rad * k)),
    ))
    .id()
}

pub(super) fn bad_piggies_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    bp_assets: Option<&BadPiggiesAssets>,
    view_w: f32,
    view_h: f32,
) {
    let k = (view_w / DESIGN_W).min(view_h / DESIGN_H);
    let ox = (view_w - DESIGN_W * k) * 0.5;
    let oy = (view_h - DESIGN_H * k) * 0.5;
    let g = &s.bad_piggies;
    let lvl = g.level();
    let is_sim = g.is_simulating();
    let modal_open = g.sim.as_ref().is_some_and(|sim| sim.outcome != SimOutcome::Running);

    commands
        .spawn((UiRoot, Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }))
        .with_children(|root| {
            // Top-Left: < + Level Card + 3 Star Slots
            hud_btn(root, art, "<", BadPiggiesAction::BackToLibrary, 24.0, 18.0, 50.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 22.0, 14.0);
            let tl = panel(root, 86.0, 18.0, 256.0, 68.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 14.0);
            root.commands().entity(tl).with_children(|c| {
                c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(14.0 * k), top: Val::Px(8.0 * k), ..default() }, Text::new(lvl.name), TextFont { font: art.font.clone(), font_size: 16.5 * k, ..default() }, TextColor(TEXT_WHITE)));
                let lit = if let Some(sim) = &g.sim {
                    sim.stars_count() as u8
                } else {
                    g.save.stars.get(g.level_idx).copied().unwrap_or(0)
                };
                if let Some(bpa) = bp_assets {
                    for si in 0..3u8 {
                        c.spawn((
                            Node { position_type: PositionType::Absolute, left: Val::Px((14.0 + si as f32 * 28.0) * k), top: Val::Px(36.0 * k), width: Val::Px(24.0 * k), height: Val::Px(24.0 * k), ..default() },
                            ImageNode { image: bpa.ico_star.clone(), color: if si < lit { Color::WHITE } else { Color::srgba(0.42, 0.48, 0.56, 0.55) }, ..default() },
                        ));
                    }
                }
            });

            // Top-Center: Level Hint Pill (Build) OR Live Telemetry (Drive)
            if !is_sim {
                let hp = panel(root, 404.0, 18.0, 620.0, 50.0, ox, oy, k, HUD_NAVY, CYAN_GLOW, 14.0);
                root.commands().entity(hp).with_children(|h| {
                    h.spawn((Node { width: Val::Percent(100.0), height: Val::Percent(100.0), display: Display::Flex, align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },))
                        .with_children(|c| {
                            c.spawn((Text::new(format!("关卡提示：{}", lvl.hint)), TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() }, TextColor(TEXT_WHITE)));
                        });
                });
            } else if let Some(sim) = &g.sim {
                let tp = panel(root, 500.0, 18.0, 420.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 14.0);
                root.commands().entity(tp).with_children(|t| {
                    t.spawn((
                        BpHudTimerText,
                        Node { width: Val::Percent(100.0), height: Val::Percent(100.0), display: Display::Flex, align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                    ))
                    .with_children(|c| {
                        c.spawn((Text::new(format!("星箱 {}/3 · 用时 {:.1}s", sim.stars_count(), sim.elapsed)), TextFont { font: art.font.clone(), font_size: 15.5 * k, ..default() }, TextColor(GOLD_STAR)));
                    });
                });
            }

            // Top-Right Action Controls
            if !is_sim {
                hud_btn(root, art, "示范", BadPiggiesAction::LoadReference, 1028.0, 18.0, 74.0, 50.0, ox, oy, k, BLUE_ACTIVE, CYAN_GLOW, TEXT_WHITE, 15.0, 13.0);
                hud_btn(root, art, "撤销", BadPiggiesAction::Undo, 1110.0, 18.0, 82.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 15.0, 13.0);
                hud_btn(root, art, "清空", BadPiggiesAction::Clear, 1202.0, 18.0, 82.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 15.0, 13.0);
                hud_btn(root, art, "▶ 发车测试", BadPiggiesAction::StartSim, 1296.0, 18.0, 248.0, 52.0, ox, oy, k, GREEN_BTN, GREEN_EDGE, TEXT_WHITE, 20.0, 14.0);
            } else {
                hud_btn(root, art, "重新拼装", BadPiggiesAction::StopSim, 1272.0, 18.0, 156.0, 50.0, ox, oy, k, GREEN_BTN, GREEN_EDGE, TEXT_WHITE, 17.5, 14.0);
                hud_btn(root, art, "重试", BadPiggiesAction::RetrySim, 1440.0, 18.0, 104.0, 50.0, ox, oy, k, AMBER_BTN, Color::srgb(1.0, 0.90, 0.62), TEXT_WHITE, 17.5, 14.0);
            }

            // Right-edge + / - / 复位 Zoom Rail (hidden when Settlement Modal is open!)
            if !modal_open {
                let zr = panel(root, 1486.0, 254.0, 60.0, 170.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 16.0);
                root.commands().entity(zr).with_children(|z| {
                    hud_btn(z, art, "+", BadPiggiesAction::ZoomIn, 6.0, 6.0, 48.0, 48.0, 0.0, 0.0, k, HUD_ROW, HUD_BORDER, TEXT_WHITE, 24.0, 12.0);
                    hud_btn(z, art, "-", BadPiggiesAction::ZoomOut, 6.0, 61.0, 48.0, 48.0, 0.0, 0.0, k, HUD_ROW, HUD_BORDER, TEXT_WHITE, 26.0, 12.0);
                    hud_btn(z, art, "复位", BadPiggiesAction::ResetCamera, 6.0, 116.0, 48.0, 46.0, 0.0, 0.0, k, HUD_ROW, CYAN_GLOW, TEXT_WHITE, 13.0, 12.0);
                });
            }

            // Bottom-Left Touch Hint Pill
            let hint_l = panel(root, 24.0, 650.0, 316.0, 50.0, ox, oy, k, HUD_NAVY, CYAN_GLOW, 13.0);
            root.commands().entity(hint_l).with_children(|lg| {
                lg.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(18.0 * k), top: Val::Px(16.0 * k), ..default() }, Text::new("点/滑网格拼车 · 双指缩放/环视"), TextFont { font: art.font.clone(), font_size: 13.5 * k, ..default() }, TextColor(TEXT_WHITE)));
            });

            // Bottom-Right 3-Mode Camera Preset Switcher
            let cam_bar = panel(root, 1152.0, 648.0, 390.0, 54.0, ox, oy, k, HUD_NAVY, CYAN_GLOW, 14.0);
            root.commands().entity(cam_bar).with_children(|cb| {
                for (i, preset) in [BpCameraPreset::Follow3D, BpCameraPreset::Cinema3D, BpCameraPreset::SideBuild].into_iter().enumerate() {
                    let act = g.cam_preset == preset && !g.cam_manual_orbit;
                    hud_btn(cb, art, preset.label(), BadPiggiesAction::SetCameraPreset(preset), 8.0 + i as f32 * 126.0, 7.0, 120.0, 40.0, 0.0, 0.0, k, if act { BLUE_ACTIVE } else { HUD_ROW }, if act { CYAN_GLOW } else { HUD_BORDER }, TEXT_WHITE, 13.5, 10.0);
                }
            });

            if !is_sim {
                // Unified Left Tool Dock (matches approved Build Workshop mockup!)
                let lr = panel(root, 24.0, 142.0, 82.0, 212.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 18.0);
                root.commands().entity(lr).with_children(|l| {
                    hud_btn(l, art, "旋转", BadPiggiesAction::RotateDir, 8.0, 10.0, 66.0, 58.0, 0.0, 0.0, k, if g.selected_part.rotatable() { BLUE_ACTIVE } else { HUD_ROW }, if g.selected_part.rotatable() { CYAN_GLOW } else { HUD_BORDER }, TEXT_WHITE, 15.0, 13.0);
                    hud_btn(l, art, "拆件", BadPiggiesAction::ToggleRemove, 8.0, 77.0, 66.0, 58.0, 0.0, 0.0, k, if g.tool == BuildTool::Remove { RED_BTN } else { HUD_ROW }, if g.tool == BuildTool::Remove { RED_BORDER } else { HUD_BORDER }, TEXT_WHITE, 15.0, 13.0);
                    hud_btn(l, art, "关卡", BadPiggiesAction::ToggleLevels, 8.0, 144.0, 66.0, 58.0, 0.0, 0.0, k, if g.level_drawer_open { BLUE_ACTIVE } else { HUD_ROW }, HUD_BORDER, TEXT_WHITE, 15.0, 13.0);
                });

                // Bottom-Center Modular Parts Dock
                let items: Vec<PartKind> = if g.level_idx == SANDBOX_INDEX {
                    PartKind::ALL.to_vec()
                } else {
                    lvl.inventory.iter().map(|(k, _)| *k).collect()
                };
                let card_w = if items.len() > 8 { 68.0 } else { 88.0 };
                let gap = 8.0;
                let dock_w = 24.0 + items.len() as f32 * (card_w + gap) - gap;
                let dock_x = (DESIGN_W - dock_w) * 0.5 - 12.0;
                let dk_ent = panel(root, dock_x, 594.0, dock_w, 108.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 18.0);
                root.commands().entity(dk_ent).with_children(|dk| {
                    for (i, kind) in items.into_iter().enumerate() {
                        let rem = g.remaining_count(kind);
                        let act = g.selected_part == kind && g.tool == BuildTool::Place;
                        let cx = 12.0 + i as f32 * (card_w + gap);
                        let bg = if act { Color::srgba(0.11, 0.30, 0.48, 0.96) } else if rem > 0 { HUD_ROW } else { Color::srgba(0.14, 0.17, 0.22, 0.55) };
                        let bd = if act { CYAN_GLOW } else { HUD_BORDER };
                        dk.spawn((
                            Button,
                            ButtonTone(bg),
                            Action::BadPiggies(BadPiggiesAction::SelectPart(kind)),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(cx * k),
                                top: Val::Px(9.0 * k),
                                width: Val::Px(card_w * k),
                                height: Val::Px(66.0 * k),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(Val::Px((if act { 2.6 } else { 1.4 }) * k)),
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor(bd),
                            BorderRadius::all(Val::Px(13.0 * k)),
                        ))
                        .with_children(|c| {
                            if let Some(bpa) = bp_assets {
                                c.spawn((Node { width: Val::Px(48.0 * k), height: Val::Px(48.0 * k), ..default() }, ImageNode::new(bpa.ico_parts[part_idx(kind)].clone())));
                            }
                        });
                        let lbl = if g.level_idx == SANDBOX_INDEX { kind.label().to_string() } else { format!("{} ×{}", kind.label(), rem) };
                        dk.spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(cx * k),
                            top: Val::Px(80.0 * k),
                            width: Val::Px(card_w * k),
                            height: Val::Px(18.0 * k),
                            display: Display::Flex,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        })
                        .with_children(|c| {
                            c.spawn((Text::new(lbl), TextFont { font: art.font.clone(), font_size: (if card_w < 74.0 { 11.0 } else { 12.0 }) * k, ..default() }, TextColor(if rem > 0 { TEXT_WHITE } else { TEXT_MUTED })));
                        });
                    }
                });
            } else if !modal_open {
                // Drive Mode: Glowing Circular ICON MEDALLIONS with label underneath (matches approved mockup!)
                if let (Some(sim), Some(bpa)) = (&g.sim, bp_assets) {
                    let mut trig: Vec<(&str, BadPiggiesAction, Color, Color, Handle<Image>)> = Vec::new();
                    if sim.has_rockets() {
                        let firing = sim.rockets_firing();
                        let ready = sim.rockets_ready();
                        trig.push((
                            "火箭点火",
                            BadPiggiesAction::TriggerRockets,
                            if firing { Color::srgba(0.95, 0.36, 0.14, 0.94) } else if ready { Color::srgba(0.82, 0.24, 0.14, 0.92) } else { Color::srgba(0.14, 0.18, 0.24, 0.72) },
                            Color::srgb(1.0, 0.70, 0.38),
                            bpa.ico_act_rocket.clone(),
                        ));
                    }
                    if sim.has_motor_drive() {
                        let on = sim.motor_dir == 1;
                        trig.push((
                            "马达加速",
                            BadPiggiesAction::ToggleMotor,
                            if on { Color::srgba(0.12, 0.54, 0.88, 0.94) } else { HUD_NAVY },
                            CYAN_GLOW,
                            bpa.ico_act_motor.clone(),
                        ));
                    }
                    if sim.has_fans() {
                        trig.push((
                            "风扇开关",
                            BadPiggiesAction::ToggleFans,
                            if sim.fans_on { Color::srgba(0.12, 0.54, 0.88, 0.94) } else { HUD_NAVY },
                            CYAN_GLOW,
                            bpa.ico_act_fan.clone(),
                        ));
                    }
                    if sim.has_balloons() {
                        trig.push((
                            "松开气球",
                            BadPiggiesAction::ReleaseBalloons,
                            Color::srgba(0.82, 0.20, 0.26, 0.92),
                            Color::srgb(1.0, 0.62, 0.66),
                            bpa.ico_act_balloon.clone(),
                        ));
                    }
                    let count = trig.len();
                    for (i, (label, act, bg, bd, ico)) in trig.into_iter().enumerate() {
                        let cx = 1542.0 - (count - i) as f32 * 116.0;
                        root.spawn((
                            Button,
                            ButtonTone(bg),
                            Action::BadPiggies(act),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(ox + (cx + 8.0) * k),
                                top: Val::Px(oy + 522.0 * k),
                                width: Val::Px(88.0 * k),
                                height: Val::Px(88.0 * k),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(Val::Px((3.0 * k).max(1.5))),
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor(bd),
                            BorderRadius::all(Val::Px(44.0 * k)),
                        ))
                        .with_children(|b| {
                            b.spawn((Node { width: Val::Px(54.0 * k), height: Val::Px(54.0 * k), ..default() }, ImageNode::new(ico)));
                        });
                        root.spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(ox + cx * k),
                            top: Val::Px(oy + 615.0 * k),
                            width: Val::Px(104.0 * k),
                            height: Val::Px(22.0 * k),
                            display: Display::Flex,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        })
                        .with_children(|l| {
                            l.spawn((Text::new(label), TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() }, TextColor(TEXT_WHITE)));
                        });
                    }
                }
            }

            if let Some((msg, _)) = &g.toast {
                let te = panel(root, (DESIGN_W - 420.0) * 0.5, 86.0, 420.0, 44.0, ox, oy, k, HUD_DEEP, GOLD_STAR, 14.0);
                root.commands().entity(te).with_children(|t| {
                    t.spawn(Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        display: Display::Flex,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|c| {
                        c.spawn((Text::new(msg.as_str()), TextFont { font: art.font.clone(), font_size: 15.0 * k, ..default() }, TextColor(TEXT_WHITE)));
                    });
                });
            }

            if g.level_drawer_open && !is_sim {
                let dim = panel(root, 0.0, 0.0, DESIGN_W, DESIGN_H, ox, oy, k, Color::srgba(0.03, 0.06, 0.12, 0.62), Color::NONE, 0.0);
                root.commands().entity(dim).insert((Button, Action::BadPiggies(BadPiggiesAction::ToggleLevels)));
                let modal = panel(root, 200.0, 96.0, 1168.0, 520.0, ox, oy, k, HUD_DEEP, CYAN_GLOW, 22.0);
                root.commands().entity(modal).with_children(|m| {
                    m.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(28.0 * k), top: Val::Px(22.0 * k), ..default() }, Text::new("选择关卡 · 10 关挑战 + 自由沙盒"), TextFont { font: art.font.clone(), font_size: 22.0 * k, ..default() }, TextColor(TEXT_WHITE)));
                    hud_btn(m, art, "关闭", BadPiggiesAction::ToggleLevels, 1054.0, 18.0, 86.0, 40.0, 0.0, 0.0, k, RED_BTN, RED_BORDER, TEXT_WHITE, 15.0, 11.0);
                    for (idx, ldef) in g.levels.iter().enumerate() {
                        let col = idx % 4;
                        let row = idx / 4;
                        let cx = 28.0 + col as f32 * 282.0;
                        let cy = 80.0 + row as f32 * 136.0;
                        let sel = idx == g.level_idx;
                        let st = g.save.stars.get(idx).copied().unwrap_or(0);
                        let bg = if sel { Color::srgb(0.11, 0.34, 0.52) } else if idx == SANDBOX_INDEX { Color::srgb(0.18, 0.34, 0.22) } else { HUD_ROW };
                        m.spawn((
                            Button,
                            ButtonTone(bg),
                            Action::BadPiggies(BadPiggiesAction::SelectLevel(idx)),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(cx * k),
                                top: Val::Px(cy * k),
                                width: Val::Px(266.0 * k),
                                height: Val::Px(116.0 * k),
                                padding: UiRect::all(Val::Px(12.0 * k)),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::SpaceBetween,
                                border: UiRect::all(Val::Px(1.8 * k)),
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor(if sel { CYAN_GLOW } else { HUD_BORDER }),
                            BorderRadius::all(Val::Px(13.0 * k)),
                        ))
                        .with_children(|c| {
                            c.spawn((Text::new(ldef.name), TextFont { font: art.font.clone(), font_size: 16.0 * k, ..default() }, TextColor(TEXT_WHITE)));
                            c.spawn((Text::new(ldef.hint), TextFont { font: art.font.clone(), font_size: 12.0 * k, ..default() }, TextColor(TEXT_MUTED)));
                            let line = if idx == SANDBOX_INDEX { "无限零件 · 自由试车".to_string() } else { format!("{}{}", "★".repeat(st as usize), "☆".repeat((3 - st.min(3)) as usize)) };
                            c.spawn((Text::new(line), TextFont { font: art.font.clone(), font_size: 14.0 * k, ..default() }, TextColor(GOLD_STAR)));
                        });
                    }
                });
            }

            if let Some(sim) = &g.sim {
                match sim.outcome {
                    SimOutcome::Victory => {
                        let card = panel(root, 1074.0, 272.0, 470.0, 356.0, ox, oy, k, HUD_DEEP, GOLD_STAR, 22.0);
                        root.commands().entity(card).with_children(|c| {
                            let rib = c
                                .spawn((
                                    Node { position_type: PositionType::Absolute, left: Val::Px(95.0 * k), top: Val::Px(-22.0 * k), width: Val::Px(280.0 * k), height: Val::Px(44.0 * k), display: Display::Flex, align_items: AlignItems::Center, justify_content: JustifyContent::Center, border: UiRect::all(Val::Px(1.6 * k)), ..default() },
                                    BackgroundColor(GOLD_STAR),
                                    BorderColor(Color::srgb(1.0, 0.96, 0.78)),
                                    BorderRadius::all(Val::Px(14.0 * k)),
                                ))
                                .id();
                            c.commands().entity(rib).with_children(|r| {
                                r.spawn((Text::new(if sim.earned_stars == 3 { "完美过关 · 三星" } else { "成功过关" }), TextFont { font: art.font.clone(), font_size: 18.0 * k, ..default() }, TextColor(Color::srgb(0.28, 0.14, 0.02))));
                            });
                            if let Some(bpa) = bp_assets {
                                for si in 0..3u8 {
                                    let sx = 132.0 + si as f32 * 78.0;
                                    let sy = if si == 1 { 34.0 } else { 44.0 };
                                    c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(sx * k), top: Val::Px(sy * k), width: Val::Px(56.0 * k), height: Val::Px(56.0 * k), ..default() }, ImageNode { image: bpa.ico_star.clone(), color: if si < sim.earned_stars { Color::WHITE } else { Color::srgba(0.35, 0.40, 0.46, 0.45) }, ..default() }));
                                }
                            }
                            let rows = [
                                (true, "★ 安全抵达终点旗".to_string()),
                                (sim.stars_count() == 3, format!("★ 收集全部星箱 ({} / 3)", sim.stars_count())),
                                (sim.intact_ok || (!lvl.require_intact && sim.time_ok), format!("★ {} · {}", if sim.time_ok { "限时达标".to_string() } else { format!("用时 {:.1}s", sim.elapsed) }, if sim.intact_ok { "车架完好" } else { "有零件受损" })),
                            ];
                            for (ri, (ok, line)) in rows.into_iter().enumerate() {
                                let row = panel(c, 26.0, 122.0 + ri as f32 * 48.0, 418.0, 38.0, 0.0, 0.0, k, HUD_ROW, Color::srgba(0.32, 0.56, 0.48, 0.40), 10.0);
                                c.commands().entity(row).with_children(|r| {
                                    r.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(14.0 * k), top: Val::Px(9.0 * k), ..default() }, Text::new(line), TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() }, TextColor(if ok { Color::srgb(0.46, 0.94, 0.62) } else { TEXT_MUTED })));
                                });
                            }
                            hud_btn(c, art, "重新拼装", BadPiggiesAction::StopSim, 26.0, 282.0, 196.0, 52.0, 0.0, 0.0, k, Color::srgb(0.18, 0.28, 0.40), HUD_BORDER, TEXT_WHITE, 18.0, 13.0);
                            hud_btn(c, art, "下一关 →", BadPiggiesAction::NextLevel, 240.0, 282.0, 204.0, 52.0, 0.0, 0.0, k, GREEN_BTN, GREEN_EDGE, TEXT_WHITE, 18.0, 13.0);
                        });
                    }
                    SimOutcome::Failed(reason) => {
                        let card = panel(root, 1086.0, 412.0, 456.0, 222.0, ox, oy, k, HUD_DEEP, RED_BTN, 20.0);
                        root.commands().entity(card).with_children(|c| {
                            c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(28.0 * k), top: Val::Px(24.0 * k), ..default() }, Text::new("未通过"), TextFont { font: art.font.clone(), font_size: 22.0 * k, ..default() }, TextColor(Color::srgb(1.0, 0.48, 0.44))));
                            c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(28.0 * k), top: Val::Px(66.0 * k), ..default() }, Text::new(reason.label()), TextFont { font: art.font.clone(), font_size: 16.0 * k, ..default() }, TextColor(TEXT_WHITE)));
                            hud_btn(c, art, "重新拼装", BadPiggiesAction::StopSim, 26.0, 144.0, 192.0, 52.0, 0.0, 0.0, k, Color::srgb(0.18, 0.28, 0.40), HUD_BORDER, TEXT_WHITE, 18.0, 13.0);
                            hud_btn(c, art, "重试", BadPiggiesAction::RetrySim, 234.0, 144.0, 196.0, 52.0, 0.0, 0.0, k, GREEN_BTN, GREEN_EDGE, TEXT_WHITE, 18.0, 13.0);
                        });
                    }
                    SimOutcome::Running => {}
                }
            }
        });
}

pub(super) fn animate_bad_piggies_hud(
    s: Res<Session>,
    mut timer_q: Query<&Children, With<BpHudTimerText>>,
    mut text_q: Query<&mut Text>,
) {
    if s.mode != GameMode::BadPiggies || s.library_open {
        return;
    }
    if let Some(sim) = &s.bad_piggies.sim {
        let msg = format!("星箱 {}/3 · 用时 {:.1}s", sim.stars_count(), sim.elapsed);
        for children in &mut timer_q {
            for child in children.iter() {
                if let Ok(mut t) = text_q.get_mut(child) {
                    if t.0 != msg {
                        t.0 = msg.clone();
                    }
                }
            }
        }
    }
}
