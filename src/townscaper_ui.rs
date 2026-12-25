//! True-3D PBR Organic Harbor renderer & Deep Navy-Glass HUD for 「城镇叠叠乐」(Townscaper 3D).
//! Follows the 3 approved design mockups:
//!   - `design_townscaper_3d_1798098033339.jpg` (Daylight organic grid, stone quays, arches, courtyard, lighthouse)
//!   - `design_townscaper_night_3d.png` (Twilight ocean, full moon, stars, warm glowing windows, lighthouse beam)
//!   - `design_townscaper_rules.png` (6 auto-growth rules, 4 lighting moods, 9 Mediterranean stucco colors)

use super::*;
use crate::townscaper_game::{
    AxisDir, HoverTarget, OrganicGrid, TimeMood, TownscaperGame, TsSfx, GRID_N, MAX_LAYERS,
    PALETTE, QUAY_HEIGHT,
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

// Deep steel-navy glass HUD palette matching the approved Townscaper mockups
const HUD_GLASS: Color = Color::srgba(0.08, 0.16, 0.26, 0.84);
const HUD_GLASS_DARK: Color = Color::srgba(0.05, 0.11, 0.20, 0.86);
const HUD_BORDER: Color = Color::srgba(0.76, 0.88, 0.96, 0.42);
const HUD_BORDER_GLOW: Color = Color::srgba(0.32, 0.82, 0.98, 0.88);
const HUD_ACTIVE_DAY: Color = Color::srgba(0.24, 0.56, 0.86, 0.92);
const HUD_ACTIVE_NIGHT: Color = Color::srgba(0.12, 0.62, 0.94, 0.94);
const HUD_ACTIVE_WARM: Color = Color::srgba(0.84, 0.50, 0.18, 0.92);
const TEXT_WHITE: Color = Color::srgb(0.97, 0.99, 1.0);
const TEXT_SOFT: Color = Color::srgb(0.84, 0.91, 0.96);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TownscaperAction {
    BackToLibrary,
    SelectColor(u8),
    Undo,
    Redo,
    CycleMood,
    ToggleGrid,
    TogglePhoto,
    LoadPreset,
    ClearTown,
    ZoomIn,
    ZoomOut,
    ResetCamera,
}

pub(super) fn apply_townscaper_action(s: &mut Session, action: TownscaperAction) {
    match action {
        TownscaperAction::BackToLibrary => {
            s.townscaper.photo_mode = false;
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        TownscaperAction::SelectColor(c) => s.townscaper.select_color(c),
        TownscaperAction::Undo => {
            let _ = s.townscaper.undo();
        }
        TownscaperAction::Redo => {
            let _ = s.townscaper.redo();
        }
        TownscaperAction::CycleMood => s.townscaper.cycle_mood(),
        TownscaperAction::ToggleGrid => s.townscaper.toggle_grid(),
        TownscaperAction::TogglePhoto => s.townscaper.toggle_photo_mode(),
        TownscaperAction::LoadPreset => s.townscaper.load_preset_town(),
        TownscaperAction::ClearTown => s.townscaper.clear_town(),
        TownscaperAction::ZoomIn => s.townscaper.zoom_by(0.84),
        TownscaperAction::ZoomOut => s.townscaper.zoom_by(1.18),
        TownscaperAction::ResetCamera => s.townscaper.reset_camera(),
    }
    if s.townscaper.save_dirty {
        s.townscaper.save_dirty = false;
        s.persist_townscaper();
    }
    if s.townscaper.ui_dirty {
        s.townscaper.ui_dirty = false;
        s.ui_dirty = true;
    }
}

#[derive(Resource)]
pub(super) struct TownscaperAssets {
    cube: Handle<Mesh>,
    cyl: Handle<Mesh>,
    sphere: Handle<Mesh>,
    cone: Handle<Mesh>,
    quad: Handle<Mesh>,
    wing_mesh: Handle<Mesh>,
    mat_sky_sunrise: Handle<StandardMaterial>,
    mat_sky_day: Handle<StandardMaterial>,
    mat_sky_sunset: Handle<StandardMaterial>,
    mat_sky_night: Handle<StandardMaterial>,
    mat_water_sunrise: Handle<StandardMaterial>,
    mat_water_day: Handle<StandardMaterial>,
    mat_water_sunset: Handle<StandardMaterial>,
    mat_water_night: Handle<StandardMaterial>,
    mat_stone: Handle<StandardMaterial>,
    mat_stone_dark: Handle<StandardMaterial>,
    mat_stone_cap: Handle<StandardMaterial>,
    mat_foam: Handle<StandardMaterial>,
    mat_iron: Handle<StandardMaterial>,
    mat_grass: Handle<StandardMaterial>,
    mat_bark: Handle<StandardMaterial>,
    mat_wood_bench: Handle<StandardMaterial>,
    mat_foliage_dark: Handle<StandardMaterial>,
    mat_foliage_light: Handle<StandardMaterial>,
    mat_wall: [Handle<StandardMaterial>; 9],
    mat_roof: [Handle<StandardMaterial>; 9],
    mat_roof_slate: Handle<StandardMaterial>,
    mat_door: Handle<StandardMaterial>,
    mat_win_frame: Handle<StandardMaterial>,
    mat_win_day: Handle<StandardMaterial>,
    mat_win_lit: Handle<StandardMaterial>,
    mat_lh_red: Handle<StandardMaterial>,
    mat_lh_white: Handle<StandardMaterial>,
    mat_lh_brass: Handle<StandardMaterial>,
    mat_lh_glass: Handle<StandardMaterial>,
    mat_beacon_beam: Handle<StandardMaterial>,
    mat_glow_halo: Handle<StandardMaterial>,
    mat_water_shimmer: Handle<StandardMaterial>,
    mat_grid_line: Handle<StandardMaterial>,
    mat_hover_pad: Handle<StandardMaterial>,
    mat_hover_plus: Handle<StandardMaterial>,
    mat_hover_edge: Handle<StandardMaterial>,
    mat_seagull: Handle<StandardMaterial>,
    mat_moon: Handle<StandardMaterial>,
    mat_star: Handle<StandardMaterial>,
    mat_rope: Handle<StandardMaterial>,
    mat_laundry: [Handle<StandardMaterial>; 5],
}

#[derive(Resource)]
pub(super) struct TownscaperSfxBank {
    place_stone: Handle<AudioSource>,
    place_house: Handle<AudioSource>,
    place_tower: Handle<AudioSource>,
    remove: Handle<AudioSource>,
    mood: Handle<AudioSource>,
    undo: Handle<AudioSource>,
}

#[derive(Resource, Default)]
pub(super) struct TownscaperSceneState {
    built_once: bool,
    built_mood: Option<TimeMood>,
    orbit_dragging: bool,
    pointer_down: bool,
    right_dragging: bool,
    down_pos: Vec2,
    last_cursor: Vec2,
    moved_px: f32,
    mouse_hold_secs: f32,
    mouse_long_fired: bool,
    active_touch: Option<u64>,
    touch_down_pos: Vec2,
    touch_moved: bool,
    touch_hold_secs: f32,
    touch_long_fired: bool,
    touch_cell: Option<HoverTarget>,
    pinch_dist: Option<f32>,
    last_hover: Option<HoverTarget>,
    last_show_grid: bool,
}

#[derive(Component)]
pub(super) struct TsWorldRoot;
#[derive(Component)]
pub(super) struct TsTownRoot;
#[derive(Component)]
pub(super) struct TsHoverRoot;
#[derive(Component)]
pub(super) struct TsGridRoot;
#[derive(Component)]
pub(super) struct TsBeaconSpin;
#[derive(Component)]
pub(super) struct TsSkyBackdrop;
#[derive(Component)]
pub(super) struct TsWaterPlane;
#[derive(Component)]
pub(super) struct TsSeagull {
    radius: f32,
    height: f32,
    speed: f32,
    phase: f32,
}
#[derive(Component)]
pub(super) struct TsSeagullWing {
    side: f32,
    phase: f32,
}
#[derive(Component)]
pub(super) struct TsCellGroup {
    gx: usize,
    gz: usize,
}
#[derive(Component)]
pub(super) struct TsFoamRing {
    phase: f32,
}
#[derive(Component)]
pub(super) struct TsStarOrb {
    phase: f32,
    base_scale: f32,
}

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

fn hash2(x: u32, y: u32) -> f32 {
    let mut n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}

fn rgba_image(w: u32, h: u32, data: Vec<u8>, repeat: bool) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = linear_sampler(repeat);
    img
}

/// Subtle warm Mediterranean lime-plaster stucco texture (grayscale around 230 so color tint stays crisp).
fn build_stucco_tex() -> Image {
    let s = 256u32;
    let mut d = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let n1 = hash2(x, y);
            let n2 = hash2(x / 4, y / 4);
            let n3 = hash2(x / 16, y / 16);
            let plaster = 0.89 + n1 * 0.04 + n2 * 0.06 + n3 * 0.05;
            let v = (242.0 * plaster).clamp(180.0, 255.0) as u8;
            let r = v;
            let g = v.saturating_sub(2);
            let b = v.saturating_sub(5);
            d.extend_from_slice(&[r, g, b, 255]);
        }
    }
    rgba_image(s, s, d, true)
}

/// Terracotta scalloped barrel roof-tile texture.
fn build_roof_tile_tex() -> Image {
    let s = 256u32;
    let mut d = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        let row = y / 24;
        let row_t = (y % 24) as f32 / 24.0;
        let stagger = (row % 2) * 16;
        for x in 0..s {
            let col_t = ((x + stagger) % 32) as f32 / 32.0;
            let arc = (col_t * PI).sin();
            let lip = if row_t < 0.14 { 0.72 } else { 0.86 + row_t * 0.14 };
            let jitter = (hash2((x + stagger) / 32, row) - 0.5) * 0.10;
            let grain = (hash2(x / 2, y / 2) - 0.5) * 0.05;
            let shade = ((0.76 + arc * 0.28) * lip + jitter + grain).clamp(0.45, 1.08);
            let r = (240.0 * shade).clamp(90.0, 255.0) as u8;
            let g = (232.0 * shade).clamp(80.0, 250.0) as u8;
            let b = (224.0 * shade).clamp(72.0, 244.0) as u8;
            d.extend_from_slice(&[r, g, b, 255]);
        }
    }
    rgba_image(s, s, d, true)
}

/// Hand-cut coastal harbor ashlar stone masonry texture for quays & arch bridges.
fn build_stone_masonry_tex() -> Image {
    let s = 256u32;
    let mut d = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        let row = y / 32;
        let ry = y % 32;
        let off = (row % 2) * 28;
        for x in 0..s {
            let cx = (x + off) % 56;
            let col = (x + off) / 56;
            let mortar = ry < 3 || cx < 3;
            if mortar {
                d.extend_from_slice(&[118, 114, 108, 255]);
            } else {
                let block_var = (hash2(col, row) - 0.5) * 26.0;
                let grain = (hash2(x / 2, y / 2) - 0.5) * 14.0;
                // Subtle damp waterline darkening near bottom
                let damp = 1.0 - (y as f32 / s as f32).powi(3) * 0.16;
                let base_r = ((196.0 + block_var + grain) * damp).clamp(80.0, 238.0) as u8;
                let base_g = ((188.0 + block_var * 0.94 + grain) * damp).clamp(78.0, 230.0) as u8;
                let base_b = ((176.0 + block_var * 0.85 + grain) * damp).clamp(74.0, 220.0) as u8;
                d.extend_from_slice(&[base_r, base_g, base_b, 255]);
            }
        }
    }
    rgba_image(s, s, d, true)
}

/// Soft radial golden glow halo for night windows & lighthouse lantern.
fn build_glow_halo_tex() -> Image {
    let s = 96u32;
    let mut d = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let dx = (x as f32 / s as f32 - 0.5) * 2.0;
            let dy = (y as f32 / s as f32 - 0.5) * 2.0;
            let r = (dx * dx + dy * dy).sqrt();
            let a = if r >= 1.0 {
                0.0
            } else {
                ((1.0 - r).powf(2.4)).clamp(0.0, 1.0)
            };
            d.extend_from_slice(&[255, 224, 148, (a * 255.0) as u8]);
        }
    }
    rgba_image(s, s, d, false)
}

/// Feathered volumetric lighthouse light beam texture (bright at source left, fades smoothly to zero!).
fn build_beam_fade_tex() -> Image {
    let w = 128u32;
    let h = 64u32;
    let mut d = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let v = (y as f32 / h as f32 - 0.5) * 2.0;
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            let half_spread = 0.10 + u * 0.88;
            let edge_fade = (1.0 - (v.abs() / half_spread)).clamp(0.0, 1.0).powf(1.8);
            let len_fade = (1.0 - u).powf(1.65) * (u * 14.0).min(1.0);
            let a = (edge_fade * len_fade * 0.44).clamp(0.0, 1.0);
            d.extend_from_slice(&[255, 232, 158, (a * 255.0) as u8]);
        }
    }
    rgba_image(w, h, d, false)
}

/// Soft organic sea-foam edge strip texture (no boxy white rectangles!).
fn build_foam_tex() -> Image {
    let w = 128u32;
    let h = 48u32;
    let mut d = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            let edge_x = (u * PI).sin().powf(0.45);
            let wave = (u * 18.0).sin() * 0.12 + (hash2(x / 4, y / 3) - 0.5) * 0.14;
            let body = (1.0 - (v + wave).abs()).clamp(0.0, 1.0).powf(1.5);
            let a = (edge_x * body * 0.62).clamp(0.0, 1.0);
            d.extend_from_slice(&[235, 248, 252, (a * 255.0) as u8]);
        }
    }
    rgba_image(w, h, d, false)
}

/// Tiny soft WAV generator for tactile relaxing Townscaper foley audio.
fn synth_wav(freq_start: f32, freq_end: f32, secs: f32, vol: f32, harmonic: f32) -> AudioSource {
    let sr = 22_050u32;
    let n = (sr as f32 * secs) as usize;
    let mut samples = Vec::with_capacity(n);
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let f = freq_start + (freq_end - freq_start) * t.powf(0.6);
        phase += 2.0 * PI * f / sr as f32;
        let env = (1.0 - t).powf(2.0) * (t * 28.0).min(1.0);
        let s = (phase.sin() + (phase * 2.0).sin() * harmonic) * env * vol;
        samples.push((s.clamp(-1.0, 1.0) * 32_767.0) as i16);
    }
    let data_bytes = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&sr.to_le_bytes());
    wav.extend_from_slice(&(sr * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for s in samples {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    AudioSource {
        bytes: wav.into(),
    }
}

pub(super) fn setup_townscaper_assets(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    let tex_sky = load_tex(&server, "rabbit_3d/sky-forest-vista.png", false);
    let tex_water = load_tex(&server, "rabbit_3d/tex-river-water.png", true);
    let tex_grass = load_tex(&server, "rabbit_3d/tex-meadow-grass.png", true);
    let tex_bark = load_tex(&server, "rabbit_3d/tex-bark-oak.png", true);
    let tex_planks = load_tex(&server, "rabbit_3d/tex-bridge-planks.png", true);
    let tex_stucco = images.add(build_stucco_tex());
    let tex_roof = images.add(build_roof_tile_tex());
    let tex_stone = images.add(build_stone_masonry_tex());
    let tex_halo = images.add(build_glow_halo_tex());
    let tex_beam = images.add(build_beam_fade_tex());
    let tex_foam = images.add(build_foam_tex());

    let make_sky = |mats: &mut Assets<StandardMaterial>, tint: Color, em: LinearRgba| {
        mats.add(StandardMaterial {
            base_color: tint,
            base_color_texture: Some(tex_sky.clone()),
            emissive: em,
            unlit: true,
            fog_enabled: false,
            cull_mode: None,
            ..default()
        })
    };

    let make_water = |mats: &mut Assets<StandardMaterial>, tint: Color, rough: f32, em: LinearRgba| {
        mats.add(StandardMaterial {
            base_color: tint,
            base_color_texture: Some(tex_water.clone()),
            perceptual_roughness: rough,
            metallic: 0.0,
            reflectance: 0.12,
            emissive: em,
            uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(18.0)),
            ..default()
        })
    };

    let mat_sky_sunrise = make_sky(
        &mut materials,
        Color::srgb(1.0, 0.78, 0.62),
        LinearRgba::new(0.45, 0.22, 0.14, 1.0),
    );
    let mat_sky_day = make_sky(
        &mut materials,
        Color::srgb(0.86, 0.94, 1.0),
        LinearRgba::new(0.18, 0.26, 0.34, 1.0),
    );
    let mat_sky_sunset = make_sky(
        &mut materials,
        Color::srgb(0.98, 0.58, 0.42),
        LinearRgba::new(0.38, 0.14, 0.10, 1.0),
    );
    let mat_sky_night = make_sky(
        &mut materials,
        Color::srgb(0.18, 0.25, 0.46),
        LinearRgba::new(0.03, 0.05, 0.12, 1.0),
    );
    let mat_water_sunrise = make_water(
        &mut materials,
        Color::srgb(0.28, 0.56, 0.66),
        0.82,
        LinearRgba::new(0.05, 0.08, 0.10, 1.0),
    );
    let mat_water_day = make_water(
        &mut materials,
        Color::srgb(0.18, 0.58, 0.66),
        0.84,
        LinearRgba::new(0.02, 0.10, 0.12, 1.0),
    );
    let mat_water_sunset = make_water(
        &mut materials,
        Color::srgb(0.20, 0.42, 0.56),
        0.82,
        LinearRgba::new(0.04, 0.05, 0.08, 1.0),
    );
    let mat_water_night = make_water(
        &mut materials,
        Color::srgb(0.12, 0.28, 0.46),
        0.86,
        LinearRgba::new(0.01, 0.04, 0.10, 1.0),
    );

    let mat_wall = std::array::from_fn(|i| {
        let [r, g, b] = PALETTE[i].wall;
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            base_color_texture: Some(tex_stucco.clone()),
            perceptual_roughness: 0.86,
            metallic: 0.0,
            ..default()
        })
    });

    let mat_roof = std::array::from_fn(|i| {
        let [r, g, b] = PALETTE[i].roof;
        materials.add(StandardMaterial {
            base_color: Color::srgb(r, g, b),
            base_color_texture: Some(tex_roof.clone()),
            perceptual_roughness: 0.72,
            metallic: 0.02,
            ..default()
        })
    });

    let laundry_colors = [
        Color::srgb(0.95, 0.92, 0.86),
        Color::srgb(0.84, 0.36, 0.28),
        Color::srgb(0.92, 0.76, 0.32),
        Color::srgb(0.36, 0.68, 0.72),
        Color::srgb(0.88, 0.56, 0.52),
    ];
    let mat_laundry = std::array::from_fn(|i| {
        materials.add(StandardMaterial {
            base_color: laundry_colors[i],
            perceptual_roughness: 0.92,
            cull_mode: None,
            ..default()
        })
    });

    let assets = TownscaperAssets {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        cyl: meshes.add(Cylinder::new(0.5, 1.0)),
        sphere: meshes.add(Sphere::new(0.5)),
        cone: meshes.add(Cone::new(0.5, 1.0)),
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        wing_mesh: meshes.add(build_wing_mesh()),
        mat_sky_sunrise,
        mat_sky_day,
        mat_sky_sunset,
        mat_sky_night,
        mat_water_sunrise,
        mat_water_day,
        mat_water_sunset,
        mat_water_night,
        mat_stone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.80, 0.74),
            base_color_texture: Some(tex_stone.clone()),
            perceptual_roughness: 0.90,
            ..default()
        }),
        mat_stone_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.59, 0.56),
            base_color_texture: Some(tex_stone.clone()),
            perceptual_roughness: 0.92,
            ..default()
        }),
        mat_stone_cap: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.72, 0.66),
            base_color_texture: Some(tex_stone.clone()),
            perceptual_roughness: 0.90,
            ..default()
        }),
        mat_foam: materials.add(StandardMaterial {
            base_color: Color::srgba(0.95, 0.99, 1.0, 0.78),
            base_color_texture: Some(tex_foam),
            emissive: LinearRgba::new(0.08, 0.12, 0.14, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        mat_iron: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.19, 0.22),
            metallic: 0.55,
            perceptual_roughness: 0.48,
            ..default()
        }),
        mat_grass: materials.add(StandardMaterial {
            base_color: Color::srgb(0.80, 0.90, 0.70),
            base_color_texture: Some(tex_grass),
            perceptual_roughness: 0.94,
            uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(1.8)),
            ..default()
        }),
        mat_bark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.58, 0.42, 0.30),
            base_color_texture: Some(tex_bark),
            perceptual_roughness: 0.92,
            ..default()
        }),
        mat_wood_bench: materials.add(StandardMaterial {
            base_color: Color::srgb(0.72, 0.50, 0.32),
            base_color_texture: Some(tex_planks),
            perceptual_roughness: 0.84,
            ..default()
        }),
        mat_foliage_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.28, 0.48, 0.26),
            perceptual_roughness: 0.88,
            ..default()
        }),
        mat_foliage_light: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.62, 0.32),
            perceptual_roughness: 0.85,
            ..default()
        }),
        mat_wall,
        mat_roof,
        mat_roof_slate: materials.add(StandardMaterial {
            base_color: Color::srgb(0.28, 0.32, 0.38),
            base_color_texture: Some(tex_roof),
            perceptual_roughness: 0.68,
            ..default()
        }),
        mat_door: materials.add(StandardMaterial {
            base_color: Color::srgb(0.44, 0.30, 0.20),
            perceptual_roughness: 0.82,
            ..default()
        }),
        mat_win_frame: materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.89, 0.84),
            perceptual_roughness: 0.78,
            ..default()
        }),
        mat_win_day: materials.add(StandardMaterial {
            base_color: Color::srgb(0.26, 0.38, 0.48),
            perceptual_roughness: 0.16,
            metallic: 0.35,
            ..default()
        }),
        mat_win_lit: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.46),
            emissive: LinearRgba::new(4.2, 2.5, 0.85, 1.0),
            unlit: true,
            ..default()
        }),
        mat_lh_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.78, 0.24, 0.20),
            base_color_texture: Some(tex_stucco.clone()),
            perceptual_roughness: 0.76,
            ..default()
        }),
        mat_lh_white: materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.92, 0.86),
            base_color_texture: Some(tex_stucco),
            perceptual_roughness: 0.78,
            ..default()
        }),
        mat_lh_brass: materials.add(StandardMaterial {
            base_color: Color::srgb(0.84, 0.68, 0.32),
            metallic: 0.72,
            perceptual_roughness: 0.32,
            ..default()
        }),
        mat_lh_glass: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.90, 0.56),
            emissive: LinearRgba::new(5.2, 3.6, 1.4, 1.0),
            unlit: true,
            ..default()
        }),
        mat_beacon_beam: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.90, 0.56, 0.90),
            base_color_texture: Some(tex_beam),
            emissive: LinearRgba::new(1.15, 0.82, 0.28, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            depth_bias: -1.0,
            ..default()
        }),
        mat_glow_halo: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.84, 0.46, 0.52),
            base_color_texture: Some(tex_halo.clone()),
            emissive: LinearRgba::new(1.8, 1.1, 0.40, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        mat_water_shimmer: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.82, 0.42, 0.36),
            base_color_texture: Some(tex_halo),
            emissive: LinearRgba::new(1.4, 0.85, 0.30, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        mat_grid_line: materials.add(StandardMaterial {
            base_color: Color::srgba(0.92, 0.98, 1.0, 0.24),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        mat_hover_pad: materials.add(StandardMaterial {
            base_color: Color::srgba(0.96, 0.99, 1.0, 0.46),
            emissive: LinearRgba::new(0.42, 0.56, 0.68, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        mat_hover_plus: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: LinearRgba::new(1.2, 1.2, 1.2, 1.0),
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        mat_hover_edge: materials.add(StandardMaterial {
            base_color: Color::srgba(0.92, 0.98, 1.0, 0.92),
            emissive: LinearRgba::new(0.6, 0.9, 1.1, 1.0),
            unlit: true,
            ..default()
        }),
        mat_seagull: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.97, 0.99),
            perceptual_roughness: 0.72,
            cull_mode: None,
            ..default()
        }),
        mat_moon: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.95, 0.78),
            emissive: LinearRgba::new(1.8, 1.6, 1.2, 1.0),
            unlit: true,
            fog_enabled: false,
            ..default()
        }),
        mat_star: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.97, 1.0),
            emissive: LinearRgba::new(1.6, 1.7, 2.0, 1.0),
            unlit: true,
            fog_enabled: false,
            ..default()
        }),
        mat_rope: materials.add(StandardMaterial {
            base_color: Color::srgb(0.28, 0.24, 0.22),
            perceptual_roughness: 0.9,
            ..default()
        }),
        mat_laundry,
    };

    commands.insert_resource(assets);
    commands.insert_resource(TownscaperSceneState::default());
    commands.insert_resource(TownscaperSfxBank {
        place_stone: audio.add(synth_wav(190.0, 120.0, 0.14, 0.24, 0.12)),
        place_house: audio.add(synth_wav(320.0, 480.0, 0.12, 0.20, 0.25)),
        place_tower: audio.add(synth_wav(480.0, 740.0, 0.16, 0.22, 0.32)),
        remove: audio.add(synth_wav(280.0, 130.0, 0.11, 0.18, 0.08)),
        mood: audio.add(synth_wav(520.0, 660.0, 0.10, 0.14, 0.20)),
        undo: audio.add(synth_wav(380.0, 260.0, 0.09, 0.14, 0.15)),
    });
}

// -----------------------------------------------------------------------------
// Custom Organic-Quad Geometry Builders (guaranteed outward normals!)
// -----------------------------------------------------------------------------

fn push_tri(
    pos: &mut Vec<[f32; 3]>,
    nrm: &mut Vec<[f32; 3]>,
    uv: &mut Vec<[f32; 2]>,
    idx: &mut Vec<u32>,
    a: Vec3,
    b: Vec3,
    c: Vec3,
    ua: Vec2,
    ub: Vec2,
    uc: Vec2,
    expected_out: Vec3,
) {
    let mut n = (b - a).cross(c - a);
    let (v1, v2, u1, u2) = if n.dot(expected_out) < 0.0 {
        n = -n;
        (c, b, uc, ub)
    } else {
        (b, c, ub, uc)
    };
    let n = n.normalize_or_zero();
    let base = pos.len() as u32;
    pos.push(a.to_array());
    pos.push(v1.to_array());
    pos.push(v2.to_array());
    nrm.push(n.to_array());
    nrm.push(n.to_array());
    nrm.push(n.to_array());
    uv.push(ua.to_array());
    uv.push(u1.to_array());
    uv.push(u2.to_array());
    idx.extend_from_slice(&[base, base + 1, base + 2]);
}

fn push_quad(
    pos: &mut Vec<[f32; 3]>,
    nrm: &mut Vec<[f32; 3]>,
    uv: &mut Vec<[f32; 2]>,
    idx: &mut Vec<u32>,
    a: Vec3,
    b: Vec3,
    c: Vec3,
    d: Vec3,
    u_max: f32,
    v_max: f32,
    expected_out: Vec3,
) {
    push_tri(
        pos,
        nrm,
        uv,
        idx,
        a,
        b,
        c,
        Vec2::new(0.0, v_max),
        Vec2::new(u_max, v_max),
        Vec2::new(u_max, 0.0),
        expected_out,
    );
    push_tri(
        pos,
        nrm,
        uv,
        idx,
        a,
        c,
        d,
        Vec2::new(0.0, v_max),
        Vec2::new(u_max, 0.0),
        Vec2::new(0.0, 0.0),
        expected_out,
    );
}

fn finish_mesh(pos: Vec<[f32; 3]>, nrm: Vec<[f32; 3]>, uv: Vec<[f32; 2]>, idx: Vec<u32>) -> Mesh {
    let mut m = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(idx));
    m
}

fn inset_quad(q: [Vec2; 4], scale: f32) -> [Vec2; 4] {
    let c = (q[0] + q[1] + q[2] + q[3]) * 0.25;
    std::array::from_fn(|i| c + (q[i] - c) * scale)
}

/// Builds a watertight prism extruded from arbitrary convex XZ quad `[p0..p3]`.
fn build_quad_prism_mesh(q: [Vec2; 4], y0: f32, y1: f32, uv_scale: f32) -> Mesh {
    let c2 = (q[0] + q[1] + q[2] + q[3]) * 0.25;
    let center = Vec3::new(c2.x, (y0 + y1) * 0.5, c2.y);
    let mut pos = Vec::new();
    let mut nrm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();

    let b = |i: usize| Vec3::new(q[i].x, y0, q[i].y);
    let t = |i: usize| Vec3::new(q[i].x, y1, q[i].y);

    // 4 vertical side faces
    for i in 0..4 {
        let j = (i + 1) % 4;
        let a = b(i);
        let bb = b(j);
        let cc = t(j);
        let dd = t(i);
        let mid = (a + bb + cc + dd) * 0.25;
        let out = Vec3::new(mid.x - center.x, 0.0, mid.z - center.z);
        let len = q[i].distance(q[j]) * uv_scale;
        let h = (y1 - y0) * uv_scale;
        push_quad(&mut pos, &mut nrm, &mut uv, &mut idx, a, bb, cc, dd, len, h, out);
    }
    // Top cap
    push_quad(
        &mut pos,
        &mut nrm,
        &mut uv,
        &mut idx,
        t(0),
        t(1),
        t(2),
        t(3),
        1.0,
        1.0,
        Vec3::Y,
    );
    finish_mesh(pos, nrm, uv, idx)
}

/// Builds a charming Mediterranean pitched gable/hip roof right over the organic quad.
fn build_hip_roof_mesh(q: [Vec2; 4], y_base: f32, ridge_h: f32, along_x: bool) -> Mesh {
    let e = inset_quad(q, 1.07);
    let c2 = (e[0] + e[1] + e[2] + e[3]) * 0.25;
    let mut pos = Vec::new();
    let mut nrm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();

    let p = |i: usize| Vec3::new(e[i].x, y_base, e[i].y);
    let (r0, r1) = if along_x {
        let m0 = (e[0] + e[3]) * 0.5;
        let m1 = (e[1] + e[2]) * 0.5;
        (
            Vec3::new(m0.lerp(c2, 0.14).x, y_base + ridge_h, m0.lerp(c2, 0.14).y),
            Vec3::new(m1.lerp(c2, 0.14).x, y_base + ridge_h, m1.lerp(c2, 0.14).y),
        )
    } else {
        let m0 = (e[0] + e[1]) * 0.5;
        let m1 = (e[3] + e[2]) * 0.5;
        (
            Vec3::new(m0.lerp(c2, 0.14).x, y_base + ridge_h, m0.lerp(c2, 0.14).y),
            Vec3::new(m1.lerp(c2, 0.14).x, y_base + ridge_h, m1.lerp(c2, 0.14).y),
        )
    };
    let mid_up = Vec3::Y;

    if along_x {
        let o0 = (p(0) + p(1) + r1 + r0) * 0.25 - Vec3::new(c2.x, y_base, c2.y) + mid_up * 0.6;
        push_quad(&mut pos, &mut nrm, &mut uv, &mut idx, p(0), p(1), r1, r0, 1.4, 1.0, o0);
        let o2 = (p(2) + p(3) + r0 + r1) * 0.25 - Vec3::new(c2.x, y_base, c2.y) + mid_up * 0.6;
        push_quad(&mut pos, &mut nrm, &mut uv, &mut idx, p(2), p(3), r0, r1, 1.4, 1.0, o2);
        let o1 = (p(1) + p(2) + r1) / 3.0 - Vec3::new(c2.x, y_base, c2.y) + mid_up * 0.35;
        push_tri(&mut pos, &mut nrm, &mut uv, &mut idx, p(1), p(2), r1, Vec2::new(0., 1.), Vec2::new(1., 1.), Vec2::new(0.5, 0.), o1);
        let o3 = (p(3) + p(0) + r0) / 3.0 - Vec3::new(c2.x, y_base, c2.y) + mid_up * 0.35;
        push_tri(&mut pos, &mut nrm, &mut uv, &mut idx, p(3), p(0), r0, Vec2::new(0., 1.), Vec2::new(1., 1.), Vec2::new(0.5, 0.), o3);
    } else {
        let o1 = (p(1) + p(2) + r1 + r0) * 0.25 - Vec3::new(c2.x, y_base, c2.y) + mid_up * 0.6;
        push_quad(&mut pos, &mut nrm, &mut uv, &mut idx, p(1), p(2), r1, r0, 1.4, 1.0, o1);
        let o3 = (p(3) + p(0) + r0 + r1) * 0.25 - Vec3::new(c2.x, y_base, c2.y) + mid_up * 0.6;
        push_quad(&mut pos, &mut nrm, &mut uv, &mut idx, p(3), p(0), r0, r1, 1.4, 1.0, o3);
        let o0 = (p(0) + p(1) + r0) / 3.0 - Vec3::new(c2.x, y_base, c2.y) + mid_up * 0.35;
        push_tri(&mut pos, &mut nrm, &mut uv, &mut idx, p(0), p(1), r0, Vec2::new(0., 1.), Vec2::new(1., 1.), Vec2::new(0.5, 0.), o0);
        let o2 = (p(2) + p(3) + r1) / 3.0 - Vec3::new(c2.x, y_base, c2.y) + mid_up * 0.35;
        push_tri(&mut pos, &mut nrm, &mut uv, &mut idx, p(2), p(3), r1, Vec2::new(0., 1.), Vec2::new(1., 1.), Vec2::new(0.5, 0.), o2);
    }
    // Under-eave soffit cap so camera looking slightly up sees solid underside
    push_quad(&mut pos, &mut nrm, &mut uv, &mut idx, p(0), p(1), p(2), p(3), 1.0, 1.0, Vec3::NEG_Y);
    finish_mesh(pos, nrm, uv, idx)
}

/// Builds a delicate flat strip quad mesh for the organic water grid lines.
fn build_organic_grid_lines_mesh(grid: &OrganicGrid) -> Mesh {
    let mut pos = Vec::new();
    let mut nrm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    let y = 0.032;
    let hw = 0.017;

    let mut add_seg = |a: Vec2, b: Vec2| {
        let dir = (b - a).normalize_or_zero();
        let perp = Vec2::new(-dir.y, dir.x) * hw;
        let v0 = Vec3::new(a.x - perp.x, y, a.y - perp.y);
        let v1 = Vec3::new(b.x - perp.x, y, b.y - perp.y);
        let v2 = Vec3::new(b.x + perp.x, y, b.y + perp.y);
        let v3 = Vec3::new(a.x + perp.x, y, a.y + perp.y);
        push_quad(&mut pos, &mut nrm, &mut uv, &mut idx, v0, v1, v2, v3, 1.0, 1.0, Vec3::Y);
    };

    // Draw unique edges belonging to active cells
    let mut seen = std::collections::BTreeSet::new();
    for gz in 0..GRID_N {
        for gx in 0..GRID_N {
            if !grid.is_active(gx, gz) {
                continue;
            }
            let q = grid.quad_corners(gx, gz);
            let vs = [
                (gz * (GRID_N + 1) + gx, gz * (GRID_N + 1) + gx + 1),
                (gz * (GRID_N + 1) + gx + 1, (gz + 1) * (GRID_N + 1) + gx + 1),
                ((gz + 1) * (GRID_N + 1) + gx + 1, (gz + 1) * (GRID_N + 1) + gx),
                ((gz + 1) * (GRID_N + 1) + gx, gz * (GRID_N + 1) + gx),
            ];
            for i in 0..4 {
                let (u, v) = vs[i];
                let key = (u.min(v), u.max(v));
                if seen.insert(key) {
                    add_seg(q[i], q[(i + 1) % 4]);
                }
            }
        }
    }
    finish_mesh(pos, nrm, uv, idx)
}

/// Builds a vaulted stone arch bridge spanning local X from `-len/2..+len/2`.
fn build_arch_bridge_mesh(span_len: f32, width: f32, deck_y: f32) -> Mesh {
    let segs = 12usize;
    let half_l = span_len * 0.56;
    let half_w = width * 0.5;
    let arch_r = (span_len * 0.36).min(deck_y * 0.86);
    let mut pos = Vec::new();
    let mut nrm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();

    for i in 0..segs {
        let t0 = i as f32 / segs as f32;
        let t1 = (i + 1) as f32 / segs as f32;
        let x0 = -half_l + t0 * half_l * 2.0;
        let x1 = -half_l + t1 * half_l * 2.0;
        let arch_y = |x: f32| {
            let u = x / arch_r;
            if u.abs() >= 1.0 {
                -0.12
            } else {
                (1.0 - u * u).sqrt() * arch_r * 0.92 + 0.02
            }
        };
        let b0 = arch_y(x0);
        let b1 = arch_y(x1);
        let top_y = |x: f32| {
            let bump = (1.0 - (x / half_l).abs()).max(0.0);
            deck_y + bump * 0.24
        };
        let d0 = top_y(x0);
        let d1 = top_y(x1);

        // Front (+Z) & Back (-Z) spandrel walls
        push_quad(
            &mut pos,
            &mut nrm,
            &mut uv,
            &mut idx,
            Vec3::new(x0, b0, half_w),
            Vec3::new(x1, b1, half_w),
            Vec3::new(x1, d1, half_w),
            Vec3::new(x0, d0, half_w),
            0.35,
            0.65,
            Vec3::Z,
        );
        push_quad(
            &mut pos,
            &mut nrm,
            &mut uv,
            &mut idx,
            Vec3::new(x1, b1, -half_w),
            Vec3::new(x0, b0, -half_w),
            Vec3::new(x0, d0, -half_w),
            Vec3::new(x1, d1, -half_w),
            0.35,
            0.65,
            Vec3::NEG_Z,
        );
        // Deck top
        push_quad(
            &mut pos,
            &mut nrm,
            &mut uv,
            &mut idx,
            Vec3::new(x0, d0, -half_w),
            Vec3::new(x0, d0, half_w),
            Vec3::new(x1, d1, half_w),
            Vec3::new(x1, d1, -half_w),
            0.4,
            1.0,
            Vec3::Y,
        );
        // Curved underside vault
        push_quad(
            &mut pos,
            &mut nrm,
            &mut uv,
            &mut idx,
            Vec3::new(x0, b0, half_w),
            Vec3::new(x0, b0, -half_w),
            Vec3::new(x1, b1, -half_w),
            Vec3::new(x1, b1, half_w),
            0.4,
            1.0,
            Vec3::NEG_Y,
        );
    }
    finish_mesh(pos, nrm, uv, idx)
}

fn build_wing_mesh() -> Mesh {
    let mut pos = Vec::new();
    let mut nrm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    push_tri(
        &mut pos,
        &mut nrm,
        &mut uv,
        &mut idx,
        Vec3::new(0.0, 0.0, -0.10),
        Vec3::new(0.46, 0.04, 0.05),
        Vec3::new(0.0, 0.0, 0.14),
        Vec2::ZERO,
        Vec2::X,
        Vec2::Y,
        Vec3::Y,
    );
    finish_mesh(pos, nrm, uv, idx)
}

fn build_hover_quad_mesh(q: [Vec2; 4], y: f32) -> Mesh {
    let mut pos = Vec::new();
    let mut nrm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    let s = inset_quad(q, 0.94);
    push_quad(
        &mut pos,
        &mut nrm,
        &mut uv,
        &mut idx,
        Vec3::new(s[0].x, y, s[0].y),
        Vec3::new(s[1].x, y, s[1].y),
        Vec3::new(s[2].x, y, s[2].y),
        Vec3::new(s[3].x, y, s[3].y),
        1.0,
        1.0,
        Vec3::Y,
    );
    finish_mesh(pos, nrm, uv, idx)
}

// -----------------------------------------------------------------------------
// World Spawning & Incremental Rebuild
// -----------------------------------------------------------------------------

fn spawn_base_environment(
    commands: &mut Commands,
    g: &TownscaperGame,
    a: &TownscaperAssets,
    meshes: &mut Assets<Mesh>,
) -> Entity {
    let mood = g.save.mood;
    let sky_mat = match mood {
        TimeMood::Sunrise => a.mat_sky_sunrise.clone(),
        TimeMood::Day => a.mat_sky_day.clone(),
        TimeMood::Sunset => a.mat_sky_sunset.clone(),
        TimeMood::Night => a.mat_sky_night.clone(),
    };
    let water_mat = match mood {
        TimeMood::Sunrise => a.mat_water_sunrise.clone(),
        TimeMood::Day => a.mat_water_day.clone(),
        TimeMood::Sunset => a.mat_water_sunset.clone(),
        TimeMood::Night => a.mat_water_night.clone(),
    };

    commands
        .spawn((
            TsWorldRoot,
            Transform::default(),
            GlobalTransform::default(),
            Visibility::Visible,
            InheritedVisibility::default(),
            ViewVisibility::default(),
        ))
        .with_children(|root| {
            // Vast sunlit/twilight Mediterranean ocean plane
            root.spawn((
                TsWaterPlane,
                Mesh3d(a.quad.clone()),
                MeshMaterial3d(water_mat),
                Transform::from_xyz(0.0, 0.0, 0.0)
                    .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                    .with_scale(Vec3::new(260.0, 260.0, 1.0)),
            ));

            // Panoramic studio-painted sky backdrop positioned so sunlit clouds frame rooftops cleanly
            root.spawn((
                TsSkyBackdrop,
                Mesh3d(a.quad.clone()),
                MeshMaterial3d(sky_mat),
                Transform::from_xyz(0.0, 12.0, -58.0).with_scale(Vec3::new(165.0, 44.0, 1.0)),
            ));

            // Full glowing moon & crisp twinkling stars strictly above rooftop horizon in Night mode
            if mood == TimeMood::Night {
                root.spawn((
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(a.mat_moon.clone()),
                    Transform::from_xyz(-8.2, 8.6, -29.0).with_scale(Vec3::splat(1.85)),
                ));
                root.spawn((
                    Mesh3d(a.quad.clone()),
                    MeshMaterial3d(a.mat_glow_halo.clone()),
                    Transform::from_xyz(-8.2, 8.6, -29.6).with_scale(Vec3::splat(5.2)),
                ));
                for si in 0..72u32 {
                    let ang = (si as f32 / 72.0) * 2.0 * PI + (hash2(si, 7) - 0.5) * 0.08;
                    let dist = 34.0 + hash2(si, 37) * 4.0;
                    let rx = ang.sin() * dist;
                    let rz = -ang.cos() * dist;
                    let ry = 6.2 + hash2(si, 23) * 7.8;
                    let base_s = 0.08 + hash2(si, 53) * 0.13;
                    root.spawn((
                        TsStarOrb {
                            phase: si as f32 * 0.87,
                            base_scale: base_s,
                        },
                        Mesh3d(a.sphere.clone()),
                        MeshMaterial3d(a.mat_star.clone()),
                        Transform::from_xyz(rx, ry, rz).with_scale(Vec3::splat(base_s)),
                    ));
                }
            }

            // Balanced 3-point sunlight tuned per mood (zero blown highlights!)
            let (sun_color, sun_int, sun_rot, fill_color, fill_int, rim_color, rim_int) = match mood
            {
                TimeMood::Sunrise => (
                    Color::srgb(1.0, 0.80, 0.62),
                    4200.0,
                    Quat::from_euler(EulerRot::YXZ, 0.85, -0.36, 0.0),
                    Color::srgb(0.68, 0.74, 0.90),
                    1350.0,
                    Color::srgb(1.0, 0.72, 0.56),
                    920.0,
                ),
                TimeMood::Day => (
                    Color::srgb(1.0, 0.97, 0.91),
                    4850.0,
                    Quat::from_euler(EulerRot::YXZ, 0.55, -0.68, 0.0),
                    Color::srgb(0.66, 0.82, 0.98),
                    1620.0,
                    Color::srgb(0.96, 0.92, 0.84),
                    880.0,
                ),
                TimeMood::Sunset => (
                    Color::srgb(1.0, 0.68, 0.44),
                    3900.0,
                    Quat::from_euler(EulerRot::YXZ, -0.92, -0.30, 0.0),
                    Color::srgb(0.46, 0.52, 0.78),
                    1280.0,
                    Color::srgb(1.0, 0.64, 0.42),
                    960.0,
                ),
                TimeMood::Night => (
                    Color::srgb(0.54, 0.68, 0.98),
                    1350.0,
                    Quat::from_euler(EulerRot::YXZ, -0.52, -0.78, 0.0),
                    Color::srgb(0.28, 0.36, 0.62),
                    820.0,
                    Color::srgb(0.88, 0.76, 0.52),
                    480.0,
                ),
            };
            root.spawn((
                DirectionalLight {
                    color: sun_color,
                    illuminance: sun_int,
                    shadows_enabled: true,
                    ..default()
                },
                Transform::from_rotation(sun_rot),
            ));
            root.spawn((
                DirectionalLight {
                    color: fill_color,
                    illuminance: fill_int,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, -1.8, -0.45, 0.0)),
            ));
            root.spawn((
                DirectionalLight {
                    color: rim_color,
                    illuminance: rim_int,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 2.8, -0.55, 0.0)),
            ));

            // Organic sea grid overlay entity
            let grid_mesh = meshes.add(build_organic_grid_lines_mesh(&g.grid));
            root.spawn((
                TsGridRoot,
                Mesh3d(grid_mesh),
                MeshMaterial3d(a.mat_grid_line.clone()),
                Transform::default(),
                if g.save.show_grid && !g.photo_mode {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                },
            ));

            // Town geometry container
            root.spawn((
                TsTownRoot,
                Transform::default(),
                GlobalTransform::default(),
                Visibility::Visible,
                InheritedVisibility::default(),
                ViewVisibility::default(),
            ));

            // Hover preview container
            root.spawn((
                TsHoverRoot,
                Transform::default(),
                GlobalTransform::default(),
                Visibility::Visible,
                InheritedVisibility::default(),
                ViewVisibility::default(),
            ));

            // 5 gliding white coastal seagulls
            for bi in 0..5 {
                let rad = 5.6 + bi as f32 * 1.35;
                let h = 6.2 + (bi % 3) as f32 * 1.15;
                let speed = 0.24 + (bi % 2) as f32 * 0.08;
                let phase = bi as f32 * 1.25;
                root.spawn((
                    TsSeagull {
                        radius: rad,
                        height: h,
                        speed,
                        phase,
                    },
                    Transform::from_xyz(rad, h, 0.0),
                    GlobalTransform::default(),
                    Visibility::Visible,
                    InheritedVisibility::default(),
                    ViewVisibility::default(),
                ))
                .with_children(|bird| {
                    bird.spawn((
                        Mesh3d(a.sphere.clone()),
                        MeshMaterial3d(a.mat_seagull.clone()),
                        Transform::from_scale(Vec3::new(0.14, 0.10, 0.28)),
                    ));
                    bird.spawn((
                        TsSeagullWing { side: 1.0, phase },
                        Mesh3d(a.wing_mesh.clone()),
                        MeshMaterial3d(a.mat_seagull.clone()),
                        Transform::from_xyz(0.03, 0.02, 0.0),
                    ));
                    bird.spawn((
                        TsSeagullWing { side: -1.0, phase },
                        Mesh3d(a.wing_mesh.clone()),
                        MeshMaterial3d(a.mat_seagull.clone()),
                        Transform::from_xyz(-0.03, 0.02, 0.0).with_scale(Vec3::new(-1.0, 1.0, 1.0)),
                    ));
                });
            }
        })
        .id()
}

fn spawn_railing_edge(
    parent: &mut ChildSpawnerCommands,
    a: &TownscaperAssets,
    p0: Vec2,
    p1: Vec2,
    y_base: f32,
) {
    let dir = p1 - p0;
    let len = dir.length();
    if len < 0.08 {
        return;
    }
    let angle = -dir.y.atan2(dir.x);
    let mid = (p0 + p1) * 0.5;
    // Top rail & mid rail
    for h in [0.16, 0.29] {
        parent.spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.mat_iron.clone()),
            Transform::from_xyz(mid.x, y_base + h, mid.y)
                .with_rotation(Quat::from_rotation_y(angle))
                .with_scale(Vec3::new(len, 0.032, 0.032)),
        ));
    }
    // Posts
    for t in [0.08, 0.5, 0.92] {
        let p = p0.lerp(p1, t);
        parent.spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.mat_iron.clone()),
            Transform::from_xyz(p.x, y_base + 0.15, p.y).with_scale(Vec3::new(0.04, 0.30, 0.04)),
        ));
    }
}

fn spawn_window_or_door(
    parent: &mut ChildSpawnerCommands,
    a: &TownscaperAssets,
    p0: Vec2,
    p1: Vec2,
    y_mid: f32,
    out_n: Vec3,
    is_door: bool,
    lit: bool,
) {
    let mid = (p0 + p1) * 0.5;
    let yaw = out_n.x.atan2(out_n.z);
    let face_pos = Vec3::new(mid.x, y_mid, mid.y) + out_n * 0.022;
    let rot = Quat::from_rotation_y(yaw);

    if is_door {
        // Warm timber door with cream frame & stone step
        parent.spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.mat_win_frame.clone()),
            Transform::from_translation(face_pos + Vec3::new(0.0, -0.14, 0.0))
                .with_rotation(rot)
                .with_scale(Vec3::new(0.36, 0.56, 0.045)),
        ));
        parent.spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.mat_door.clone()),
            Transform::from_translation(face_pos + out_n * 0.015 + Vec3::new(0.0, -0.16, 0.0))
                .with_rotation(rot)
                .with_scale(Vec3::new(0.28, 0.48, 0.032)),
        ));
        // Tiny warm lantern glow above door at dusk/night
        if lit {
            parent.spawn((
                Mesh3d(a.quad.clone()),
                MeshMaterial3d(a.mat_glow_halo.clone()),
                Transform::from_translation(face_pos + out_n * 0.09 + Vec3::new(0.0, 0.22, 0.0))
                    .with_rotation(rot)
                    .with_scale(Vec3::splat(0.58)),
            ));
        }
    } else {
        // Mullioned Mediterranean window
        parent.spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.mat_win_frame.clone()),
            Transform::from_translation(face_pos)
                .with_rotation(rot)
                .with_scale(Vec3::new(0.34, 0.40, 0.042)),
        ));
        let pane_mat = if lit {
            a.mat_win_lit.clone()
        } else {
            a.mat_win_day.clone()
        };
        parent.spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(pane_mat),
            Transform::from_translation(face_pos + out_n * 0.014)
                .with_rotation(rot)
                .with_scale(Vec3::new(0.26, 0.32, 0.030)),
        ));
        // Cream window cross-mullions
        parent.spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.mat_win_frame.clone()),
            Transform::from_translation(face_pos + out_n * 0.028)
                .with_rotation(rot)
                .with_scale(Vec3::new(0.28, 0.03, 0.022)),
        ));
        parent.spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.mat_win_frame.clone()),
            Transform::from_translation(face_pos + out_n * 0.028)
                .with_rotation(rot)
                .with_scale(Vec3::new(0.03, 0.34, 0.022)),
        ));
        // Soft warm amber bloom halo at Sunset / Night
        if lit {
            parent.spawn((
                Mesh3d(a.quad.clone()),
                MeshMaterial3d(a.mat_glow_halo.clone()),
                Transform::from_translation(face_pos + out_n * 0.12)
                    .with_rotation(rot)
                    .with_scale(Vec3::splat(0.95)),
            ));
        }
    }
}

fn spawn_courtyard_tree(
    parent: &mut ChildSpawnerCommands,
    a: &TownscaperAssets,
    pos: Vec3,
    scale: f32,
) {
    parent.spawn((
        Mesh3d(a.cyl.clone()),
        MeshMaterial3d(a.mat_bark.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.30 * scale, pos.z)
            .with_scale(Vec3::new(0.11 * scale, 0.60 * scale, 0.11 * scale)),
    ));
    parent.spawn((
        Mesh3d(a.sphere.clone()),
        MeshMaterial3d(a.mat_foliage_dark.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.68 * scale, pos.z)
            .with_scale(Vec3::new(0.56 * scale, 0.50 * scale, 0.54 * scale)),
    ));
    parent.spawn((
        Mesh3d(a.sphere.clone()),
        MeshMaterial3d(a.mat_foliage_light.clone()),
        Transform::from_xyz(pos.x + 0.14 * scale, pos.y + 0.80 * scale, pos.z + 0.08 * scale)
            .with_scale(Vec3::new(0.38 * scale, 0.34 * scale, 0.36 * scale)),
    ));
}

fn rebuild_town_geometry(
    commands: &mut Commands,
    town_root: Entity,
    g: &TownscaperGame,
    a: &TownscaperAssets,
    meshes: &mut Assets<Mesh>,
) {
    commands.entity(town_root).despawn_related::<Children>();
    let lit = g.save.mood.windows_lit();
    let beacon_on = g.save.mood.beacon_on();

    commands.entity(town_root).with_children(|root| {
        // 1. Occupied Cells: Stone Quays, Courtyards, Cottages, Spires, Lighthouse
        for gz in 0..GRID_N {
            for gx in 0..GRID_N {
                if !g.grid.is_active(gx, gz) {
                    continue;
                }
                let stack = g.cell_stack(gx, gz);
                let is_garden = g.is_courtyard_garden(gx, gz);
                if stack.is_empty() && !is_garden {
                    continue;
                }
                let q = g.grid.quad_corners(gx, gz);
                let c2 = g.grid.quad_center(gx, gz);
                let is_lh = g.is_lighthouse_column(gx, gz);
                let is_spire = g.is_spire_tower(gx, gz);
                let pop = g.pop_scale_for(gx, gz);

                let q_local: [Vec2; 4] = std::array::from_fn(|i| q[i] - c2);

                root.spawn((
                    TsCellGroup { gx, gz },
                    Transform::from_xyz(c2.x, 0.0, c2.y)
                        .with_scale(Vec3::new(1.0, pop, 1.0)),
                    GlobalTransform::default(),
                    Visibility::Visible,
                    InheritedVisibility::default(),
                    ViewVisibility::default(),
                ))
                .with_children(|cell| {
                    // Always spawn stone quay foundation (layer 0)
                    let quay_q = inset_quad(q_local, 1.015);
                    let quay_mesh = meshes.add(build_quad_prism_mesh(quay_q, -0.35, QUAY_HEIGHT, 0.65));
                    cell.spawn((
                        Mesh3d(quay_mesh),
                        MeshMaterial3d(a.mat_stone.clone()),
                        Transform::default(),
                    ));
                    // Stone coping lip along top of quay
                    let cap_q = inset_quad(q_local, 1.045);
                    let cap_mesh = meshes.add(build_quad_prism_mesh(
                        cap_q,
                        QUAY_HEIGHT - 0.11,
                        QUAY_HEIGHT + 0.02,
                        0.8,
                    ));
                    cell.spawn((
                        Mesh3d(cap_mesh),
                        MeshMaterial3d(a.mat_stone_cap.clone()),
                        Transform::default(),
                    ));

                    // White animated sea-foam collar & dark wrought-iron railing on water edges
                    for edge in 0..4 {
                        if g.edge_is_exposed(gx, gz, 0, edge) {
                            let p0 = quay_q[edge];
                            let p1 = quay_q[(edge + 1) % 4];
                            let mid = (p0 + p1) * 0.5;
                            let out2 = mid.normalize_or_zero();
                            let len = p0.distance(p1);
                            let angle = -(p1.y - p0.y).atan2(p1.x - p0.x);

                            cell.spawn((
                                TsFoamRing {
                                    phase: (gx * 3 + gz * 7 + edge) as f32 * 0.7,
                                },
                                Mesh3d(a.quad.clone()),
                                MeshMaterial3d(a.mat_foam.clone()),
                                Transform::from_xyz(mid.x + out2.x * 0.16, 0.038, mid.y + out2.y * 0.16)
                                    .with_rotation(
                                        Quat::from_rotation_y(angle)
                                            * Quat::from_rotation_x(-PI * 0.5),
                                    )
                                    .with_scale(Vec3::new(len + 0.24, 0.24, 1.0)),
                            ));

                            // Iron railings along open quay terraces (height == 1)
                            if stack.len() <= 1 && !is_garden {
                                spawn_railing_edge(cell, a, p0, p1, QUAY_HEIGHT + 0.02);
                            }
                        }
                    }

                    // Courtyard Garden (Rule 5)
                    if is_garden {
                        let grass_q = inset_quad(q_local, 0.90);
                        let grass_mesh = meshes.add(build_quad_prism_mesh(
                            grass_q,
                            QUAY_HEIGHT + 0.01,
                            QUAY_HEIGHT + 0.08,
                            1.0,
                        ));
                        cell.spawn((
                            Mesh3d(grass_mesh),
                            MeshMaterial3d(a.mat_grass.clone()),
                            Transform::default(),
                        ));
                        // Low brick/terracotta garden curb on exposed edges
                        for edge in 0..4 {
                            if g.edge_is_exposed(gx, gz, 1, edge) {
                                let p0 = grass_q[edge];
                                let p1 = grass_q[(edge + 1) % 4];
                                let mid = (p0 + p1) * 0.5;
                                let len = p0.distance(p1);
                                let angle = -(p1.y - p0.y).atan2(p1.x - p0.x);
                                cell.spawn((
                                    Mesh3d(a.cube.clone()),
                                    MeshMaterial3d(a.mat_wall[3].clone()),
                                    Transform::from_xyz(mid.x, QUAY_HEIGHT + 0.20, mid.y)
                                        .with_rotation(Quat::from_rotation_y(angle))
                                        .with_scale(Vec3::new(len, 0.28, 0.12)),
                                ));
                            }
                        }
                        // Trees & wooden bench inside courtyard
                        spawn_courtyard_tree(cell, a, Vec3::new(-0.24, QUAY_HEIGHT + 0.06, -0.18), 1.05);
                        spawn_courtyard_tree(cell, a, Vec3::new(0.28, QUAY_HEIGHT + 0.06, -0.06), 0.84);
                        spawn_courtyard_tree(cell, a, Vec3::new(-0.14, QUAY_HEIGHT + 0.06, 0.28), 0.72);
                        cell.spawn((
                            Mesh3d(a.cube.clone()),
                            MeshMaterial3d(a.mat_wood_bench.clone()),
                            Transform::from_xyz(0.24, QUAY_HEIGHT + 0.18, 0.30)
                                .with_rotation(Quat::from_rotation_y(-0.35))
                                .with_scale(Vec3::new(0.38, 0.10, 0.14)),
                        ));
                        return;
                    }

                    // Lighthouse Landmark (Rule 3a)
                    if is_lh && stack.len() >= 2 {
                        let base_y = QUAY_HEIGHT;
                        let tiers = (stack.len() - 1).min(MAX_LAYERS);
                        let tier_h = 0.86;
                        for ti in 0..tiers {
                            let r_frac = 1.0 - (ti as f32 / (tiers + 1) as f32) * 0.26;
                            let mat = if ti % 2 == 0 {
                                a.mat_lh_white.clone()
                            } else {
                                a.mat_lh_red.clone()
                            };
                            cell.spawn((
                                Mesh3d(a.cyl.clone()),
                                MeshMaterial3d(mat),
                                Transform::from_xyz(0.0, base_y + (ti as f32 + 0.5) * tier_h, 0.0)
                                    .with_scale(Vec3::new(1.06 * r_frac, tier_h + 0.02, 1.06 * r_frac)),
                            ));
                        }
                        let deck_y = base_y + tiers as f32 * tier_h;
                        // Balcony ring
                        cell.spawn((
                            Mesh3d(a.cyl.clone()),
                            MeshMaterial3d(a.mat_stone_cap.clone()),
                            Transform::from_xyz(0.0, deck_y + 0.07, 0.0)
                                .with_scale(Vec3::new(1.02, 0.14, 1.02)),
                        ));
                        cell.spawn((
                            Mesh3d(a.cyl.clone()),
                            MeshMaterial3d(a.mat_iron.clone()),
                            Transform::from_xyz(0.0, deck_y + 0.24, 0.0)
                                .with_scale(Vec3::new(0.96, 0.05, 0.96)),
                        ));
                        // Lantern room
                        cell.spawn((
                            Mesh3d(a.cyl.clone()),
                            MeshMaterial3d(if lit {
                                a.mat_lh_glass.clone()
                            } else {
                                a.mat_win_day.clone()
                            }),
                            Transform::from_xyz(0.0, deck_y + 0.48, 0.0)
                                .with_scale(Vec3::new(0.62, 0.54, 0.62)),
                        ));
                        cell.spawn((
                            Mesh3d(a.cyl.clone()),
                            MeshMaterial3d(a.mat_lh_brass.clone()),
                            Transform::from_xyz(0.0, deck_y + 0.78, 0.0)
                                .with_scale(Vec3::new(0.72, 0.08, 0.72)),
                        ));
                        // Pointed roof cap & finial
                        cell.spawn((
                            Mesh3d(a.cone.clone()),
                            MeshMaterial3d(a.mat_lh_red.clone()),
                            Transform::from_xyz(0.0, deck_y + 1.12, 0.0)
                                .with_scale(Vec3::new(0.84, 0.62, 0.84)),
                        ));
                        cell.spawn((
                            Mesh3d(a.sphere.clone()),
                            MeshMaterial3d(a.mat_lh_brass.clone()),
                            Transform::from_xyz(0.0, deck_y + 1.48, 0.0)
                                .with_scale(Vec3::splat(0.14)),
                        ));
                        // Night beacon glow halo & feathered volumetric rotating light beams
                        if beacon_on {
                            cell.spawn((
                                Mesh3d(a.quad.clone()),
                                MeshMaterial3d(a.mat_glow_halo.clone()),
                                Transform::from_xyz(0.0, deck_y + 0.48, 0.42)
                                    .with_scale(Vec3::splat(2.6)),
                            ));
                            cell.spawn((
                                TsBeaconSpin,
                                Transform::from_xyz(0.0, deck_y + 0.48, 0.0)
                                    .with_rotation(Quat::from_rotation_y(-0.35)),
                                GlobalTransform::default(),
                                Visibility::Visible,
                                InheritedVisibility::default(),
                                ViewVisibility::default(),
                            ))
                            .with_children(|spin| {
                                // Left & right feathered fan beams sweeping gently across sky & sea
                                spin.spawn((
                                    Mesh3d(a.quad.clone()),
                                    MeshMaterial3d(a.mat_beacon_beam.clone()),
                                    Transform::from_xyz(-4.4, 0.25, -0.3)
                                        .with_rotation(Quat::from_rotation_y(PI))
                                        .with_scale(Vec3::new(8.6, 3.6, 1.0)),
                                ));
                                spin.spawn((
                                    Mesh3d(a.quad.clone()),
                                    MeshMaterial3d(a.mat_beacon_beam.clone()),
                                    Transform::from_xyz(4.4, 0.25, 0.3)
                                        .with_scale(Vec3::new(8.6, 3.6, 1.0)),
                                ));
                            });
                        }
                        return;
                    }

                    // Standard Mediterranean Cottage / Townhouse Stories (layers 1..stack.len())
                    let house_q = inset_quad(q_local, 0.96);
                    for layer in 1..stack.len() {
                        let color_idx = stack[layer] as usize % PALETTE.len();
                        let (y0, y1) = OrganicGrid::layer_y_range(layer);
                        let story_mesh = meshes.add(build_quad_prism_mesh(house_q, y0, y1, 0.7));
                        cell.spawn((
                            Mesh3d(story_mesh),
                            MeshMaterial3d(a.mat_wall[color_idx].clone()),
                            Transform::default(),
                        ));
                        // Windows / doors on every exposed side
                        for edge in 0..4 {
                            if g.edge_is_exposed(gx, gz, layer, edge) {
                                let p0 = house_q[edge];
                                let p1 = house_q[(edge + 1) % 4];
                                let e_mid = (p0 + p1) * 0.5;
                                let out = Vec3::new(e_mid.x, 0.0, e_mid.y).normalize_or_zero();
                                let is_door = layer == 1
                                    && (gx + gz + edge) % 3 == 0
                                    && g.cell_height(gx, gz) >= 2;
                                spawn_window_or_door(
                                    cell,
                                    a,
                                    p0,
                                    p1,
                                    (y0 + y1) * 0.5,
                                    out,
                                    is_door,
                                    lit,
                                );
                                // Subtle warm water shimmer beneath front lit walls at night
                                if lit && layer == 1 && (gx + gz) % 2 == 0 {
                                    cell.spawn((
                                        Mesh3d(a.quad.clone()),
                                        MeshMaterial3d(a.mat_water_shimmer.clone()),
                                        Transform::from_xyz(
                                            out.x * 1.15,
                                            0.045,
                                            out.z * 1.15,
                                        )
                                        .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                                        .with_scale(Vec3::new(1.0, 1.35, 1.0)),
                                    ));
                                }
                            }
                        }
                    }

                    // Roofs (Rule 2 & Rule 3b)
                    if stack.len() >= 2 {
                        let top_c = *stack.last().unwrap_or(&0) as usize % PALETTE.len();
                        let top_y = OrganicGrid::top_y_for_height(stack.len());
                        if is_spire {
                            // Pointed conical dark slate / terracotta spire tower
                            cell.spawn((
                                Mesh3d(a.cone.clone()),
                                MeshMaterial3d(a.mat_roof_slate.clone()),
                                Transform::from_xyz(0.0, top_y + 0.92, 0.0)
                                    .with_scale(Vec3::new(1.42, 1.88, 1.42)),
                            ));
                            cell.spawn((
                                Mesh3d(a.sphere.clone()),
                                MeshMaterial3d(a.mat_lh_brass.clone()),
                                Transform::from_xyz(0.0, top_y + 1.90, 0.0)
                                    .with_scale(Vec3::splat(0.14)),
                            ));
                        } else {
                            let along_x = (gx + gz) % 2 == 0;
                            let roof_mesh = meshes.add(build_hip_roof_mesh(
                                house_q,
                                top_y - 0.02,
                                0.68,
                                along_x,
                            ));
                            cell.spawn((
                                Mesh3d(roof_mesh),
                                MeshMaterial3d(a.mat_roof[top_c].clone()),
                                Transform::default(),
                            ));
                            // Charming tiny chimney
                            if (gx * 5 + gz * 3) % 2 == 0 {
                                cell.spawn((
                                    Mesh3d(a.cube.clone()),
                                    MeshMaterial3d(a.mat_stone_cap.clone()),
                                    Transform::from_xyz(0.28, top_y + 0.48, -0.20)
                                        .with_scale(Vec3::new(0.18, 0.56, 0.18)),
                                ));
                            }
                        }
                    }
                });
            }
        }

        // 2. Vaulted Stone Arch Bridges (Rule 4)
        for span in g.canal_arch_spans() {
            let c2 = g.grid.quad_center(span.gx, span.gz);
            let rot = match span.axis {
                AxisDir::X => Quat::IDENTITY,
                AxisDir::Z => Quat::from_rotation_y(PI * 0.5),
            };
            let bridge_mesh = meshes.add(build_arch_bridge_mesh(1.88, 1.06, QUAY_HEIGHT));
            root.spawn((
                Mesh3d(bridge_mesh),
                MeshMaterial3d(a.mat_stone.clone()),
                Transform::from_xyz(c2.x, 0.0, c2.y).with_rotation(rot),
            ))
            .with_children(|br| {
                // Bridge side railings
                spawn_railing_edge(
                    br,
                    a,
                    Vec2::new(-0.96, 0.49),
                    Vec2::new(0.96, 0.49),
                    QUAY_HEIGHT + 0.18,
                );
                spawn_railing_edge(
                    br,
                    a,
                    Vec2::new(-0.96, -0.49),
                    Vec2::new(0.96, -0.49),
                    QUAY_HEIGHT + 0.18,
                );
                if lit {
                    br.spawn((
                        Mesh3d(a.quad.clone()),
                        MeshMaterial3d(a.mat_glow_halo.clone()),
                        Transform::from_xyz(0.0, QUAY_HEIGHT + 0.46, 0.56)
                            .with_scale(Vec3::splat(0.75)),
                    ));
                }
            });
        }

        // 3. Stone Stairs Connecting Adjacent Height-Step-1 Terraces (Rule 6a)
        // Only render stairs neatly along exposed canal/side transitions (skip front flat house walls).
        for st in g.stairs_edges() {
            if st.dir == 2 {
                continue;
            }
            let ca = g.grid.quad_center(st.from_gx, st.from_gz);
            let cb = g.grid.quad_center(st.to_gx, st.to_gz);
            let mid = ca.lerp(cb, 0.44);
            let dir = (cb - ca).normalize_or_zero();
            let angle = -dir.y.atan2(dir.x);
            let y0 = OrganicGrid::top_y_for_height(st.from_layer);
            let y1 = OrganicGrid::top_y_for_height(st.from_layer + 1);
            let steps = 4;
            for si in 0..steps {
                let t = (si as f32 + 0.5) / steps as f32;
                let p = mid + dir * ((t - 0.5) * 0.52);
                let sy = y0 + (y1 - y0) * t;
                root.spawn((
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.mat_stone_dark.clone()),
                    Transform::from_xyz(p.x, sy - 0.12, p.y)
                        .with_rotation(Quat::from_rotation_y(angle))
                        .with_scale(Vec3::new(0.18, 0.22, 0.48)),
                ));
            }
        }

        // 4. Festive Clotheslines & Bunting Pennants Across Alleys (Rule 6b)
        for cl in g.clothesline_pairs() {
            let pa = g.grid.quad_center(cl.a.0, cl.a.1);
            let pb = g.grid.quad_center(cl.b.0, cl.b.1);
            let y_base = OrganicGrid::top_y_for_height(cl.layer + 1) - 0.25;
            let len = pa.distance(pb) * 0.72;
            let mid = (pa + pb) * 0.5;
            let angle = -(pb.y - pa.y).atan2(pb.x - pa.x);
            root.spawn((
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.mat_rope.clone()),
                Transform::from_xyz(mid.x, y_base - 0.08, mid.y)
                    .with_rotation(Quat::from_rotation_y(angle))
                    .with_scale(Vec3::new(len, 0.022, 0.022)),
            ));
            for fi in 0..5 {
                let t = (fi as f32 + 0.5) / 5.0;
                let sag = -((t - 0.5).abs() * -2.0 + 1.0) * 0.10;
                let p = pa.lerp(pb, 0.16 + t * 0.68);
                let mat = a.mat_laundry[(cl.a.0 + cl.a.1 + fi) % a.mat_laundry.len()].clone();
                root.spawn((
                    Mesh3d(a.quad.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(p.x, y_base - 0.16 + sag, p.y)
                        .with_rotation(Quat::from_rotation_y(angle))
                        .with_scale(Vec3::new(0.18, 0.22, 1.0)),
                ));
            }
        }
    });
}

fn rebuild_hover_preview(
    commands: &mut Commands,
    hover_root: Entity,
    g: &TownscaperGame,
    a: &TownscaperAssets,
    meshes: &mut Assets<Mesh>,
) {
    commands.entity(hover_root).despawn_related::<Children>();
    if g.photo_mode {
        return;
    }
    let Some(h) = g.hover_target else {
        return;
    };
    if !g.grid.is_active(h.gx, h.gz) {
        return;
    }
    let q = g.grid.quad_corners(h.gx, h.gz);
    let c2 = g.grid.quad_center(h.gx, h.gz);
    let y = if h.target_layer == 0 {
        0.048
    } else if h.target_layer >= MAX_LAYERS {
        OrganicGrid::top_y_for_height(MAX_LAYERS) + 0.04
    } else {
        OrganicGrid::top_y_for_height(h.target_layer) + 0.04
    };
    commands.entity(hover_root).with_children(|hr| {
        let pad_mesh = meshes.add(build_hover_quad_mesh(q, y));
        hr.spawn((
            Mesh3d(pad_mesh),
            MeshMaterial3d(a.mat_hover_pad.clone()),
            Transform::default(),
        ));
        // Crisp border edges
        for i in 0..4 {
            let p0 = c2 + (q[i] - c2) * 0.94;
            let p1 = c2 + (q[(i + 1) % 4] - c2) * 0.94;
            let mid = (p0 + p1) * 0.5;
            let len = p0.distance(p1);
            let angle = -(p1.y - p0.y).atan2(p1.x - p0.x);
            hr.spawn((
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.mat_hover_edge.clone()),
                Transform::from_xyz(mid.x, y + 0.015, mid.y)
                    .with_rotation(Quat::from_rotation_y(angle))
                    .with_scale(Vec3::new(len, 0.036, 0.046)),
            ));
        }
        // Bright centered '+' cross on hovered water cell (matches mockup!)
        if h.target_layer == 0 {
            hr.spawn((
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.mat_hover_plus.clone()),
                Transform::from_xyz(c2.x, y + 0.02, c2.y).with_scale(Vec3::new(0.42, 0.03, 0.075)),
            ));
            hr.spawn((
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.mat_hover_plus.clone()),
                Transform::from_xyz(c2.x, y + 0.02, c2.y).with_scale(Vec3::new(0.075, 0.03, 0.42)),
            ));
        }
    });
}

pub(super) fn sync_townscaper_3d(
    mut commands: Commands,
    mut s: ResMut<Session>,
    assets: Option<Res<TownscaperAssets>>,
    mut st: ResMut<TownscaperSceneState>,
    mut meshes: ResMut<Assets<Mesh>>,
    world_q: Query<Entity, With<TsWorldRoot>>,
    town_q: Query<Entity, With<TsTownRoot>>,
    hover_q: Query<Entity, With<TsHoverRoot>>,
    mut grid_q: Query<&mut Visibility, With<TsGridRoot>>,
    mut cell_q: Query<(&TsCellGroup, &mut Transform)>,
    mut beacon_q: Query<&mut Transform, (With<TsBeaconSpin>, Without<TsCellGroup>, Without<TsSeagull>, Without<TsSeagullWing>, Without<TsFoamRing>, Without<TsStarOrb>)>,
    mut gull_q: Query<(&TsSeagull, &mut Transform), (Without<TsCellGroup>, Without<TsBeaconSpin>, Without<TsSeagullWing>, Without<TsFoamRing>, Without<TsStarOrb>)>,
    mut wing_q: Query<(&TsSeagullWing, &mut Transform), (Without<TsCellGroup>, Without<TsBeaconSpin>, Without<TsSeagull>, Without<TsFoamRing>, Without<TsStarOrb>)>,
    mut foam_q: Query<(&TsFoamRing, &mut Transform), (Without<TsCellGroup>, Without<TsBeaconSpin>, Without<TsSeagull>, Without<TsSeagullWing>, Without<TsStarOrb>)>,
    mut star_q: Query<(&TsStarOrb, &mut Transform), (Without<TsCellGroup>, Without<TsBeaconSpin>, Without<TsSeagull>, Without<TsSeagullWing>, Without<TsFoamRing>)>,
    mut sky_q: Query<&mut Transform, (With<TsSkyBackdrop>, Without<TsCellGroup>, Without<TsBeaconSpin>, Without<TsSeagull>, Without<TsSeagullWing>, Without<TsFoamRing>, Without<TsStarOrb>)>,
) {
    let Some(a) = assets else {
        return;
    };
    if s.mode != GameMode::Townscaper || s.library_open {
        for e in &world_q {
            commands.entity(e).despawn();
        }
        st.built_once = false;
        st.built_mood = None;
        return;
    }

    let mood_changed = st.built_mood != Some(s.townscaper.save.mood);
    if !st.built_once || mood_changed {
        for e in &world_q {
            commands.entity(e).despawn();
        }
        spawn_base_environment(&mut commands, &s.townscaper, &a, &mut meshes);
        st.built_once = true;
        st.built_mood = Some(s.townscaper.save.mood);
        st.last_show_grid = s.townscaper.save.show_grid && !s.townscaper.photo_mode;
        s.townscaper.mesh_dirty = true;
        st.last_hover = None;
        return; // TownRoot spawns this frame; fill geometry next frame
    }

    let show_grid = s.townscaper.save.show_grid && !s.townscaper.photo_mode;
    if st.last_show_grid != show_grid {
        st.last_show_grid = show_grid;
        for mut vis in &mut grid_q {
            *vis = if show_grid {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }

    if s.townscaper.mesh_dirty {
        if let Ok(town_root) = town_q.single() {
            rebuild_town_geometry(&mut commands, town_root, &s.townscaper, &a, &mut meshes);
            s.townscaper.mesh_dirty = false;
        }
    }

    let cur_hover = if s.townscaper.photo_mode {
        None
    } else {
        s.townscaper.hover_target
    };
    if st.last_hover != cur_hover {
        if let Ok(hover_root) = hover_q.single() {
            rebuild_hover_preview(&mut commands, hover_root, &s.townscaper, &a, &mut meshes);
            st.last_hover = cur_hover;
        }
    }

    let t = s.townscaper.clock;
    // Pop-in animation scales
    for (cg, mut tf) in &mut cell_q {
        let p = s.townscaper.pop_scale_for(cg.gx, cg.gz);
        tf.scale = Vec3::new(1.0, p, 1.0);
    }
    // Rotating lighthouse beacon
    for mut tf in &mut beacon_q {
        tf.rotation = Quat::from_rotation_y(-0.32 + t * 0.45);
    }
    // Gliding seagulls
    for (bird, mut tf) in &mut gull_q {
        let ang = t * bird.speed + bird.phase;
        let x = ang.cos() * bird.radius;
        let z = ang.sin() * bird.radius;
        let y = bird.height + (t * 0.8 + bird.phase).sin() * 0.35;
        tf.translation = Vec3::new(x, y, z);
        tf.rotation = Quat::from_rotation_y(-ang);
    }
    for (wing, mut tf) in &mut wing_q {
        let flap = (t * 5.2 + wing.phase).sin() * 0.42;
        tf.rotation = Quat::from_rotation_z(wing.side * flap);
    }
    // Gentle sea-foam breathing
    for (f, mut tf) in &mut foam_q {
        tf.translation.y = 0.028 + (t * 1.9 + f.phase).sin() * 0.010;
    }
    // Subtle twinkling stars
    for (so, mut tf) in &mut star_q {
        let tw = 0.78 + (t * 1.7 + so.phase).sin() * 0.24;
        tf.scale = Vec3::splat(so.base_scale * tw);
    }
    // Billboard sky gently tracks yaw behind camera so horizon never ends during 360° orbit
    let yaw = s.townscaper.cam_yaw;
    for mut tf in &mut sky_q {
        let dist = 58.0;
        tf.translation = Vec3::new(-yaw.sin() * dist, 12.0, -yaw.cos() * dist);
        tf.rotation = Quat::from_rotation_y(yaw);
    }
}

// -----------------------------------------------------------------------------
// Camera & Input Picking
// -----------------------------------------------------------------------------

pub(super) fn update_townscaper_camera(
    g: &TownscaperGame,
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
) {
    camera.viewport = None;
    let (clear, amb_c, amb_b) = match g.save.mood {
        TimeMood::Sunrise => (
            Color::srgb(0.92, 0.72, 0.58),
            Color::srgb(1.0, 0.84, 0.74),
            340.0,
        ),
        TimeMood::Day => (
            Color::srgb(0.66, 0.82, 0.92),
            Color::srgb(0.86, 0.94, 1.0),
            360.0,
        ),
        TimeMood::Sunset => (
            Color::srgb(0.84, 0.50, 0.40),
            Color::srgb(0.94, 0.68, 0.58),
            290.0,
        ),
        TimeMood::Night => (
            Color::srgb(0.08, 0.14, 0.26),
            Color::srgb(0.36, 0.46, 0.70),
            240.0,
        ),
    };
    camera.clear_color = ClearColorConfig::Custom(clear);
    ambient.color = amb_c;
    ambient.brightness = amb_b;

    *projection = Projection::Perspective(PerspectiveProjection {
        fov: 0.68,
        near: 0.2,
        far: 300.0,
        ..default()
    });

    let cp = g.cam_pitch.cos();
    let eye = Vec3::new(
        g.cam_yaw.sin() * cp * g.cam_zoom,
        g.cam_target_y + g.cam_pitch.sin() * g.cam_zoom,
        g.cam_yaw.cos() * cp * g.cam_zoom,
    );
    *transform = Transform::from_translation(eye)
        .looking_at(Vec3::new(0.0, g.cam_target_y, 0.0), Vec3::Y);
}

fn pointer_blocked_by_hud(pos: Vec2, w: f32, h: f32, photo_mode: bool) -> bool {
    let k = (w / DESIGN_W).min(h / DESIGN_H).max(0.45);
    let ox = (w - DESIGN_W * k) * 0.5;
    let oy = (h - DESIGN_H * k) * 0.5;
    let dx = (pos.x - ox) / k;
    let dy = (pos.y - oy) / k;
    if photo_mode {
        return dx >= 1360.0 && dy <= 88.0;
    }
    // Top bar left/right
    if dy <= 86.0 && (dx <= 450.0 || dx >= 840.0) {
        return true;
    }
    // Left 9-color vertical swatch capsule
    if dx <= 118.0 && dy >= 110.0 && dy <= 610.0 {
        return true;
    }
    // Right zoom/reset capsule
    if dx >= 1456.0 && dy >= 220.0 && dy <= 470.0 {
        return true;
    }
    // Bottom hint pill
    if dy >= 632.0 && dx >= 450.0 && dx <= 1120.0 {
        return true;
    }
    false
}

/// Ray-to-organic-grid picker testing top caps and all 4 vertical side walls of every
/// occupied prism, then falling back to the `y = 0` water surface.
/// Side-wall hits preview growing sideways into the adjacent neighbor while keeping
/// `remove_cell` pointing at the actual hit building for right-click / long-press demolish.
fn pick_target_from_ray(g: &TownscaperGame, ray: Ray3d) -> Option<HoverTarget> {
    let origin = ray.origin;
    let dir = *ray.direction;

    let mut best_t = f32::MAX;
    let mut best: Option<HoverTarget> = None;

    for (&k, stack) in &g.save.cells {
        let (gx, gz) = TownscaperGame::unkey(k);
        let h = stack.len();
        if h == 0 {
            continue;
        }
        let top_y = OrganicGrid::top_y_for_height(h);
        let q = g.grid.quad_corners(gx, gz);
        let center = g.grid.quad_center(gx, gz);

        // 1. Horizontal top face hit (still picked at MAX_LAYERS so demolish works!)
        if dir.y < -1e-4 {
            let t = (top_y - origin.y) / dir.y;
            if t > 0.0 && t < best_t {
                let hit = origin + dir * t;
                if g.grid.point_in_quad(Vec2::new(hit.x, hit.z), gx, gz) {
                    best_t = t;
                    best = Some(HoverTarget {
                        gx,
                        gz,
                        target_layer: h,
                        is_occupied: true,
                        remove_cell: Some((gx, gz)),
                    });
                }
            }
        }

        // 2. Vertical side-wall hits (edges: 0=-Z, 1=+X, 2=+Z, 3=-X)
        for edge in 0..4 {
            let a = q[edge];
            let b = q[(edge + 1) % 4];
            let ab = b - a;
            let ab_len2 = ab.length_squared();
            if ab_len2 < 1e-6 {
                continue;
            }
            let mid = (a + b) * 0.5;
            let out_n = Vec3::new(mid.x - center.x, 0.0, mid.y - center.y).normalize_or_zero();
            let denom = dir.dot(out_n);
            if denom >= -1e-4 {
                continue;
            }
            let p0 = Vec3::new(a.x, 0.0, a.y);
            let t = (p0 - origin).dot(out_n) / denom;
            if t <= 0.0 || t >= best_t {
                continue;
            }
            let hit = origin + dir * t;
            if hit.y < 0.0 || hit.y > top_y {
                continue;
            }
            let u = (Vec2::new(hit.x, hit.z) - a).dot(ab) / ab_len2;
            if (0.0..=1.0).contains(&u) {
                best_t = t;
                let neighbor = match edge {
                    0 => (gz > 0).then(|| (gx, gz - 1)),
                    1 => (gx + 1 < GRID_N).then(|| (gx + 1, gz)),
                    2 => (gz + 1 < GRID_N).then(|| (gx, gz + 1)),
                    _ => (gx > 0).then(|| (gx - 1, gz)),
                };
                if let Some((nx, nz)) = neighbor {
                    if g.grid.is_active(nx, nz) && g.cell_height(nx, nz) < MAX_LAYERS {
                        let nh = g.cell_height(nx, nz);
                        best = Some(HoverTarget {
                            gx: nx,
                            gz: nz,
                            target_layer: nh,
                            is_occupied: nh > 0,
                            remove_cell: Some((gx, gz)),
                        });
                        continue;
                    }
                }
                best = Some(HoverTarget {
                    gx,
                    gz,
                    target_layer: h,
                    is_occupied: true,
                    remove_cell: Some((gx, gz)),
                });
            }
        }
    }

    // 3. Fallback to y = 0 active water quad
    if best.is_none() && dir.y < -1e-4 {
        let t = -origin.y / dir.y;
        if t > 0.0 {
            let hit = origin + dir * t;
            if let Some((gx, gz)) = g.grid.pick_water_cell(Vec2::new(hit.x, hit.z)) {
                let h = g.cell_height(gx, gz);
                best = Some(HoverTarget {
                    gx,
                    gz,
                    target_layer: h,
                    is_occupied: h > 0,
                    remove_cell: (h > 0).then_some((gx, gz)),
                });
            }
        }
    }
    best
}

pub(super) fn townscaper_input(
    mut s: ResMut<Session>,
    mut st: ResMut<TownscaperSceneState>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: EventReader<MouseWheel>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if s.mode != GameMode::Townscaper || s.library_open {
        wheel.clear();
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((camera, cam_tf)) = cameras.single() else {
        return;
    };
    let w = window.width();
    let h = window.height();

    // Keyboard shortcuts
    for (key, c) in [
        (KeyCode::Digit1, 0u8),
        (KeyCode::Digit2, 1),
        (KeyCode::Digit3, 2),
        (KeyCode::Digit4, 3),
        (KeyCode::Digit5, 4),
        (KeyCode::Digit6, 5),
        (KeyCode::Digit7, 6),
        (KeyCode::Digit8, 7),
        (KeyCode::Digit9, 8),
    ] {
        if keys.just_pressed(key) {
            s.townscaper.select_color(c);
        }
    }
    if keys.just_pressed(KeyCode::KeyZ) {
        let _ = s.townscaper.undo();
    }
    if keys.just_pressed(KeyCode::KeyY) {
        let _ = s.townscaper.redo();
    }
    if keys.just_pressed(KeyCode::KeyG) {
        s.townscaper.toggle_grid();
    }
    if keys.just_pressed(KeyCode::KeyT) {
        s.townscaper.cycle_mood();
    }
    if keys.just_pressed(KeyCode::KeyP) {
        s.townscaper.toggle_photo_mode();
    }
    if keys.just_pressed(KeyCode::KeyR) {
        s.townscaper.reset_camera();
    }
    if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd) {
        s.townscaper.zoom_by(0.86);
    }
    if keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract) {
        s.townscaper.zoom_by(1.16);
    }
    let dt = time.delta_secs();
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        s.townscaper.orbit_by(-1.6 * dt, 0.0);
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        s.townscaper.orbit_by(1.6 * dt, 0.0);
    }
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        s.townscaper.orbit_by(0.0, 1.1 * dt);
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        s.townscaper.orbit_by(0.0, -1.1 * dt);
    }

    // Mouse wheel / trackpad zoom
    for ev in wheel.read() {
        let dy = match ev.unit {
            MouseScrollUnit::Line => ev.y,
            MouseScrollUnit::Pixel => ev.y * 0.025,
        };
        if dy.abs() > 0.01 {
            s.townscaper.zoom_by((1.0 - dy * 0.08).clamp(0.75, 1.32));
        }
    }

    // Pointer hover & mouse place/remove/orbit
    if let Some(cursor) = window.cursor_position() {
        let blocked = pointer_blocked_by_hud(cursor, w, h, s.townscaper.photo_mode);
        if !blocked && !st.orbit_dragging && !st.right_dragging {
            if let Ok(ray) = camera.viewport_to_world(cam_tf, cursor) {
                s.townscaper.hover_target = pick_target_from_ray(&s.townscaper, ray);
            }
        } else if blocked {
            s.townscaper.hover_target = None;
        }

        if mouse.just_pressed(MouseButton::Left) && !blocked {
            st.pointer_down = true;
            st.down_pos = cursor;
            st.last_cursor = cursor;
            st.moved_px = 0.0;
            st.mouse_hold_secs = 0.0;
            st.mouse_long_fired = false;
        }
        if mouse.just_pressed(MouseButton::Right) && !blocked {
            st.right_dragging = true;
            st.down_pos = cursor;
            st.last_cursor = cursor;
            st.moved_px = 0.0;
        }

        if st.pointer_down && mouse.pressed(MouseButton::Left) {
            let delta = cursor - st.last_cursor;
            st.last_cursor = cursor;
            st.moved_px += delta.length();
            if st.moved_px > 7.0 {
                st.orbit_dragging = true;
                s.townscaper.orbit_by(-delta.x * 0.0065, delta.y * 0.0052);
            } else if !st.orbit_dragging && !st.mouse_long_fired && !s.townscaper.photo_mode {
                st.mouse_hold_secs += dt;
                if st.mouse_hold_secs >= 0.42 {
                    st.mouse_long_fired = true;
                    if let Ok(ray) = camera.viewport_to_world(cam_tf, cursor) {
                        if let Some(hit) = pick_target_from_ray(&s.townscaper, ray) {
                            let (rgx, rgz) = hit.remove_cell.unwrap_or((hit.gx, hit.gz));
                            s.townscaper.remove_top_block(rgx, rgz);
                        }
                    }
                }
            }
        }
        if st.right_dragging && mouse.pressed(MouseButton::Right) {
            let delta = cursor - st.last_cursor;
            st.last_cursor = cursor;
            st.moved_px += delta.length();
            if st.moved_px > 6.0 {
                st.orbit_dragging = true;
                s.townscaper.orbit_by(-delta.x * 0.0065, delta.y * 0.0052);
            }
        }

        if mouse.just_released(MouseButton::Left) {
            if st.pointer_down
                && !st.orbit_dragging
                && !st.mouse_long_fired
                && !blocked
                && !s.townscaper.photo_mode
            {
                if let Ok(ray) = camera.viewport_to_world(cam_tf, cursor) {
                    if let Some(hit) = pick_target_from_ray(&s.townscaper, ray) {
                        if hit.target_layer < MAX_LAYERS {
                            s.townscaper.place_block(hit.gx, hit.gz);
                        }
                    }
                }
            }
            st.pointer_down = false;
            st.orbit_dragging = false;
            st.mouse_hold_secs = 0.0;
            st.mouse_long_fired = false;
        }
        if mouse.just_released(MouseButton::Right) {
            if st.right_dragging && st.moved_px <= 6.0 && !blocked && !s.townscaper.photo_mode {
                if let Ok(ray) = camera.viewport_to_world(cam_tf, cursor) {
                    if let Some(hit) = pick_target_from_ray(&s.townscaper, ray) {
                        let (rgx, rgz) = hit.remove_cell.unwrap_or((hit.gx, hit.gz));
                        s.townscaper.remove_top_block(rgx, rgz);
                    }
                }
            }
            st.right_dragging = false;
            st.orbit_dragging = false;
        }
    }

    // Touch controls: tap place, long-press (0.42s) remove, drag orbit, 2-finger pinch zoom
    let active: Vec<_> = touches.iter().collect();
    if active.len() == 2 {
        let d = active[0].position().distance(active[1].position());
        if let Some(prev) = st.pinch_dist {
            if prev > 8.0 && d > 8.0 {
                s.townscaper.zoom_by((prev / d).clamp(0.85, 1.18));
            }
        }
        st.pinch_dist = Some(d);
        st.touch_moved = true;
    } else {
        st.pinch_dist = None;
        for t in touches.iter_just_pressed() {
            let p = t.position();
            if pointer_blocked_by_hud(p, w, h, s.townscaper.photo_mode) {
                continue;
            }
            st.active_touch = Some(t.id());
            st.touch_down_pos = p;
            st.touch_moved = false;
            st.touch_hold_secs = 0.0;
            st.touch_long_fired = false;
            st.touch_cell = camera
                .viewport_to_world(cam_tf, p)
                .ok()
                .and_then(|ray| pick_target_from_ray(&s.townscaper, ray));
        }
        if let Some(tid) = st.active_touch {
            if let Some(t) = touches.get_pressed(tid) {
                let delta = t.delta();
                if t.position().distance(st.touch_down_pos) > 10.0 {
                    st.touch_moved = true;
                }
                if st.touch_moved {
                    s.townscaper.orbit_by(-delta.x * 0.007, delta.y * 0.0055);
                } else if !st.touch_long_fired && !s.townscaper.photo_mode {
                    st.touch_hold_secs += dt;
                    if st.touch_hold_secs >= 0.42 {
                        st.touch_long_fired = true;
                        if let Some(hit) = st.touch_cell {
                            let (rgx, rgz) = hit.remove_cell.unwrap_or((hit.gx, hit.gz));
                            s.townscaper.remove_top_block(rgx, rgz);
                        }
                    }
                }
            } else {
                if !st.touch_moved && !st.touch_long_fired && !s.townscaper.photo_mode {
                    if let Some(hit) = st.touch_cell {
                        if hit.target_layer < MAX_LAYERS {
                            s.townscaper.place_block(hit.gx, hit.gz);
                        }
                    }
                }
                st.active_touch = None;
            }
        }
    }

    if s.townscaper.save_dirty {
        s.townscaper.save_dirty = false;
        s.persist_townscaper();
    }
    if s.townscaper.ui_dirty {
        s.townscaper.ui_dirty = false;
        s.ui_dirty = true;
    }
}

pub(super) fn townscaper_sfx_system(
    mut commands: Commands,
    mut s: ResMut<Session>,
    bank: Option<Res<TownscaperSfxBank>>,
) {
    let Some(bank) = bank else {
        return;
    };
    if s.townscaper.sfx_queue.is_empty() {
        return;
    }
    let queued: Vec<_> = s.townscaper.sfx_queue.drain(..).collect();
    for sfx in queued {
        let h = match sfx {
            TsSfx::PlaceStone => bank.place_stone.clone(),
            TsSfx::PlaceHouse => bank.place_house.clone(),
            TsSfx::PlaceTower => bank.place_tower.clone(),
            TsSfx::Remove => bank.remove.clone(),
            TsSfx::MoodSwitch => bank.mood.clone(),
            TsSfx::Undo | TsSfx::Clear | TsSfx::Preset => bank.undo.clone(),
        };
        commands.spawn((
            AudioPlayer::new(h),
            PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(0.55)),
        ));
    }
}

// -----------------------------------------------------------------------------
// Deep Steel-Navy Glass HUD (1568×720 Mobile Landscape)
// -----------------------------------------------------------------------------

fn glass_panel(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    ox: f32,
    oy: f32,
    k: f32,
    bg: Color,
    border: Color,
    radius: f32,
) -> Entity {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(ox + x * k),
                top: Val::Px(oy + y * k),
                width: Val::Px(w * k),
                height: Val::Px(h * k),
                border: UiRect::all(Val::Px(1.5 * k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(border),
            BorderRadius::all(Val::Px(radius * k)),
        ))
        .id()
}

fn hud_btn(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    label: &str,
    action: TownscaperAction,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    ox: f32,
    oy: f32,
    k: f32,
    bg: Color,
    border: Color,
    text_color: Color,
    font_size: f32,
    radius: f32,
) {
    parent
        .spawn((
            Button,
            Action::Townscaper(action),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(ox + x * k),
                top: Val::Px(oy + y * k),
                width: Val::Px(w * k),
                height: Val::Px(h * k),
                border: UiRect::all(Val::Px(1.4 * k)),
                display: Display::Flex,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(border),
            BorderRadius::all(Val::Px(radius * k)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(label),
                TextFont {
                    font: art.font.clone(),
                    font_size: font_size * k,
                    ..default()
                },
                TextColor(text_color),
            ));
        });
}

pub(super) fn townscaper_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let g = &s.townscaper;
    let k = (width / DESIGN_W).min(height / DESIGN_H).max(0.45);
    let ox = (width - DESIGN_W * k) * 0.5;
    let oy = (height - DESIGN_H * k) * 0.5;

    commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(width),
                height: Val::Px(height),
                ..default()
            },
            bevy::ui::FocusPolicy::Pass,
        ))
        .with_children(|root| {
            if g.photo_mode {
                hud_btn(
                    root,
                    art,
                    "退出拍照",
                    TownscaperAction::TogglePhoto,
                    1386.0,
                    26.0,
                    148.0,
                    48.0,
                    ox,
                    oy,
                    k,
                    HUD_GLASS_DARK,
                    HUD_BORDER_GLOW,
                    TEXT_WHITE,
                    18.0,
                    24.0,
                );
                return;
            }

            let is_night = g.save.mood == TimeMood::Night;
            let bar_bg = if is_night { HUD_GLASS_DARK } else { HUD_GLASS };
            let bar_border = if is_night {
                Color::srgba(0.32, 0.78, 0.96, 0.65)
            } else {
                HUD_BORDER
            };

            // Top-left circular back button & title capsule
            hud_btn(
                root,
                art,
                "<",
                TownscaperAction::BackToLibrary,
                34.0,
                26.0,
                50.0,
                50.0,
                ox,
                oy,
                k,
                bar_bg,
                bar_border,
                TEXT_WHITE,
                24.0,
                25.0,
            );
            let title = glass_panel(root, 98.0, 26.0, 290.0, 50.0, ox, oy, k, bar_bg, bar_border, 25.0);
            root.commands().entity(title).with_children(|c| {
                c.spawn((
                    Text::new("城镇叠叠乐 · 自由建造"),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 20.0 * k,
                        ..default()
                    },
                    TextColor(TEXT_WHITE),
                ));
            });

            // Top-right unified utility bar: 撤销 / 重做 / 时段 / 网格 / 拍照 / 预设 / 清空
            let mood_bg = match g.save.mood {
                TimeMood::Day => HUD_ACTIVE_DAY,
                TimeMood::Night => HUD_ACTIVE_NIGHT,
                TimeMood::Sunrise | TimeMood::Sunset => HUD_ACTIVE_WARM,
            };
            let btns: [(&str, TownscaperAction, f32, Color, Color); 7] = [
                ("撤销", TownscaperAction::Undo, 78.0, bar_bg, bar_border),
                ("重做", TownscaperAction::Redo, 78.0, bar_bg, bar_border),
                (g.save.mood.label(), TownscaperAction::CycleMood, 86.0, mood_bg, HUD_BORDER_GLOW),
                (
                    "网格",
                    TownscaperAction::ToggleGrid,
                    78.0,
                    if g.save.show_grid { Color::srgba(0.18, 0.44, 0.62, 0.88) } else { bar_bg },
                    if g.save.show_grid { HUD_BORDER_GLOW } else { bar_border },
                ),
                ("拍照", TownscaperAction::TogglePhoto, 78.0, bar_bg, bar_border),
                ("预设", TownscaperAction::LoadPreset, 78.0, bar_bg, bar_border),
                ("清空", TownscaperAction::ClearTown, 78.0, Color::srgba(0.38, 0.16, 0.18, 0.82), Color::srgba(0.92, 0.54, 0.52, 0.55)),
            ];
            let mut bx = 944.0;
            for (lbl, act, bw, bg, bd) in btns {
                hud_btn(
                    root, art, lbl, act, bx, 26.0, bw, 46.0, ox, oy, k, bg, bd, TEXT_WHITE, 16.5, 22.0,
                );
                bx += bw + 8.0;
            }

            // Left vertical 9-color Mediterranean circular swatch capsule
            let _swatch_bg = glass_panel(root, 36.0, 126.0, 68.0, 482.0, ox, oy, k, bar_bg, bar_border, 34.0);
            for (i, cinfo) in PALETTE.iter().enumerate() {
                let selected = g.save.selected_color as usize == i;
                let sz = if selected { 44.0 } else { 38.0 };
                let sx = 70.0 - sz * 0.5;
                let sy = 144.0 + i as f32 * 50.0 + (44.0 - sz) * 0.5;
                let [r, gr, b] = cinfo.wall;
                root.spawn((
                    Button,
                    Action::Townscaper(TownscaperAction::SelectColor(i as u8)),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(ox + sx * k),
                        top: Val::Px(oy + sy * k),
                        width: Val::Px(sz * k),
                        height: Val::Px(sz * k),
                        border: UiRect::all(Val::Px(if selected { 3.2 * k } else { 1.4 * k })),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(r, gr, b)),
                    BorderColor(if selected {
                        Color::WHITE
                    } else {
                        Color::srgba(1.0, 1.0, 1.0, 0.34)
                    }),
                    BorderRadius::all(Val::Px(sz * 0.5 * k)),
                ));
            }

            // Right vertical zoom / reset capsule (+ / - / 复位)
            let _zoom_rail = glass_panel(root, 1468.0, 248.0, 68.0, 214.0, ox, oy, k, bar_bg, bar_border, 32.0);
            hud_btn(root, art, "+", TownscaperAction::ZoomIn, 1476.0, 260.0, 52.0, 56.0, ox, oy, k, Color::srgba(0.16, 0.28, 0.38, 0.80), bar_border, TEXT_WHITE, 28.0, 16.0);
            hud_btn(root, art, "-", TownscaperAction::ZoomOut, 1476.0, 326.0, 52.0, 56.0, ox, oy, k, Color::srgba(0.16, 0.28, 0.38, 0.80), bar_border, TEXT_WHITE, 30.0, 16.0);
            hud_btn(root, art, "复位", TownscaperAction::ResetCamera, 1476.0, 392.0, 52.0, 56.0, ox, oy, k, Color::srgba(0.16, 0.28, 0.38, 0.80), bar_border, TEXT_SOFT, 16.0, 16.0);

            // Bottom-center gentle glass hint pill
            let hint = glass_panel(root, 496.0, 646.0, 576.0, 46.0, ox, oy, k, bar_bg, bar_border, 23.0);
            root.commands().entity(hint).with_children(|c| {
                c.spawn((
                    Text::new("轻点水面或屋顶生长建筑 · 长按拆除 · 拖动360°环视"),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 16.5 * k,
                        ..default()
                    },
                    TextColor(TEXT_WHITE),
                ));
            });
        });
}
