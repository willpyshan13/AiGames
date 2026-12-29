//! True-3D PBR Windmill Canyon renderer & Deep Navy-Glass HUD for 「胶球世界」(World of Goo 3D).
//! Matches the 3 approved design mockups:
//!   - `design_world_of_goo_3d.png` (Level 5 风车峡谷 elastic bridge, balloons, dashed preview, suction pipe)
//!   - `design_world_of_goo_rules.png` (5 goo types & 4 hazards)
//!   - `design_world_of_goo_victory_3d.png` (Glowing suction vortex & right-side 3★ settlement card)

use super::*;
use crate::world_of_goo_game::{
    GooKind, GooState, WogCameraPreset, WogMood, WogOutcome, WogSfx, WorldOfGooGame,
    NODE_RADIUS, SANDBOX_INDEX,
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

// Deep steel-navy glass HUD palette unified across all approved 3D mockups
const HUD_NAVY: Color = Color::srgba(0.043, 0.092, 0.172, 0.88);
const HUD_DEEP: Color = Color::srgba(0.030, 0.068, 0.132, 0.94);
const HUD_ROW: Color = Color::srgba(0.070, 0.148, 0.258, 0.88);
const HUD_BORDER: Color = Color::srgba(0.54, 0.73, 0.92, 0.52);
const CYAN_GLOW: Color = Color::srgb(0.24, 0.78, 0.97);
const BLUE_ACTIVE: Color = Color::srgb(0.14, 0.54, 0.88);
const GOLD_RIM: Color = Color::srgb(0.98, 0.76, 0.16);
const GREEN_BTN: Color = Color::srgb(0.14, 0.70, 0.36);
const GREEN_EDGE: Color = Color::srgb(0.56, 0.96, 0.70);
const TEXT_WHITE: Color = Color::srgb(0.96, 0.98, 1.0);
const TEXT_GOLD: Color = Color::srgb(1.0, 0.88, 0.48);
const TEXT_MUTED: Color = Color::srgb(0.68, 0.80, 0.90);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WorldOfGooAction {
    BackToLibrary,
    Undo,
    Retry,
    NextLevel,
    ToggleLevels,
    SelectLevel(usize),
    SetCameraPreset(WogCameraPreset),
    SpawnBall(GooKind),
    ZoomIn,
    ZoomOut,
    ResetCamera,
}

pub(super) fn apply_world_of_goo_action(s: &mut Session, action: WorldOfGooAction) {
    match action {
        WorldOfGooAction::BackToLibrary => {
            s.world_of_goo.level_drawer_open = false;
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        WorldOfGooAction::Undo => {
            let _ = s.world_of_goo.undo();
        }
        WorldOfGooAction::Retry => s.world_of_goo.reset_level(),
        WorldOfGooAction::NextLevel => {
            let next = (s.world_of_goo.level_idx + 1) % s.world_of_goo.levels.len();
            s.world_of_goo.load_level(next);
        }
        WorldOfGooAction::ToggleLevels => {
            s.world_of_goo.level_drawer_open = !s.world_of_goo.level_drawer_open;
            s.world_of_goo.ui_dirty = true;
        }
        WorldOfGooAction::SelectLevel(idx) => s.world_of_goo.load_level(idx),
        WorldOfGooAction::SetCameraPreset(p) => s.world_of_goo.apply_camera_preset(p),
        WorldOfGooAction::SpawnBall(k) => s.world_of_goo.spawn_sandbox_ball(k),
        WorldOfGooAction::ZoomIn => s.world_of_goo.zoom_by(0.85),
        WorldOfGooAction::ZoomOut => s.world_of_goo.zoom_by(1.18),
        WorldOfGooAction::ResetCamera => s.world_of_goo.reset_camera(),
    }
    if s.world_of_goo.save_dirty {
        s.world_of_goo.save_dirty = false;
        s.persist_world_of_goo();
    }
    if s.world_of_goo.ui_dirty {
        s.world_of_goo.ui_dirty = false;
        s.ui_dirty = true;
    }
}

#[derive(Resource)]
pub(super) struct WorldOfGooAssets {
    sphere: Handle<Mesh>,
    cyl: Handle<Mesh>,
    cube: Handle<Mesh>,
    cone: Handle<Mesh>,
    quad: Handle<Mesh>,
    torus: Handle<Mesh>,
    saw_tooth: Handle<Mesh>,
    ico_star: Handle<Image>,
    mat_sky_sunset: Handle<StandardMaterial>,
    mat_sky_morning: Handle<StandardMaterial>,
    mat_sky_dusk: Handle<StandardMaterial>,
    mat_cliff: Handle<StandardMaterial>,
    mat_grass: Handle<StandardMaterial>,
    mat_wood: Handle<StandardMaterial>,
    mat_bark: Handle<StandardMaterial>,
    mat_pipe_metal: Handle<StandardMaterial>,
    mat_pipe_brass: Handle<StandardMaterial>,
    mat_pipe_glow: Handle<StandardMaterial>,
    mat_vortex: Handle<StandardMaterial>,
    mat_halo: Handle<StandardMaterial>,
    mat_firefly: Handle<StandardMaterial>,
    mat_goo_black: Handle<StandardMaterial>,
    mat_goo_green: Handle<StandardMaterial>,
    mat_goo_balloon: Handle<StandardMaterial>,
    mat_goo_drop: Handle<StandardMaterial>,
    mat_goo_iron: Handle<StandardMaterial>,
    mat_strut_black: Handle<StandardMaterial>,
    mat_strut_green: Handle<StandardMaterial>,
    mat_strut_strain: Handle<StandardMaterial>,
    mat_strut_danger: Handle<StandardMaterial>,
    mat_strut_balloon: Handle<StandardMaterial>,
    mat_strut_drop: Handle<StandardMaterial>,
    mat_eye_white: Handle<StandardMaterial>,
    mat_eye_pupil: Handle<StandardMaterial>,
    mat_preview_valid: Handle<StandardMaterial>,
    mat_preview_invalid: Handle<StandardMaterial>,
    mat_saw_metal: Handle<StandardMaterial>,
    mat_saw_tip: Handle<StandardMaterial>,
    mat_spike: Handle<StandardMaterial>,
    mat_particle: [Handle<StandardMaterial>; 5],
}

#[derive(Resource)]
pub(super) struct WorldOfGooSfxBank {
    grab: Handle<AudioSource>,
    attach: Handle<AudioSource>,
    detach: Handle<AudioSource>,
    suction: Handle<AudioSource>,
    pop: Handle<AudioSource>,
    undo: Handle<AudioSource>,
    victory: Handle<AudioSource>,
}

#[derive(Resource, Default)]
pub(super) struct WorldOfGooSceneState {
    built_level: Option<usize>,
    orbit_dragging: bool,
    pointer_down: bool,
    last_cursor: Vec2,
    active_touch: Option<u64>,
    touch_start: Vec2,
    pinch_dist: Option<f32>,
    pinch_mid: Option<Vec2>,
}

#[derive(Component)]
pub(super) struct WogWorldRoot;
#[derive(Component)]
pub(super) struct WogDynRoot;
#[derive(Component)]
pub(super) struct WogSkyBackdrop;
#[derive(Component)]
pub(super) struct WogWindmillSails;
#[derive(Component)]
pub(super) struct WogVortexCone;
#[derive(Component)]
pub(super) struct WogSawSpin {
    idx: usize,
}
#[derive(Component)]
pub(super) struct WogFirefly {
    base: Vec3,
    phase: f32,
}
#[derive(Component)]
pub(super) struct WogHudCounter;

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

fn build_halo_tex() -> Image {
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
                (1.0 - r).powf(2.2).clamp(0.0, 1.0)
            };
            d.extend_from_slice(&[255, 240, 198, (a * 255.0) as u8]);
        }
    }
    rgba_image(s, s, d, false)
}

/// Swirling translucent cyan-gold suction vortex beam texture (fades softly toward bottom & edges!).
fn build_vortex_tex() -> Image {
    let w = 128u32;
    let h = 128u32;
    let mut d = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32; // 0 = top pipe mouth, 1 = bottom fade
        for x in 0..w {
            let u = (x as f32 / (w - 1) as f32 - 0.5) * 2.0;
            let width = 0.42 + v * 0.52;
            let edge = (1.0 - (u.abs() / width)).clamp(0.0, 1.0).powf(1.4);
            let swirl = ((u * 8.0 + v * 14.0).sin() * 0.5 + 0.5).powf(1.5);
            let len_fade = (1.0 - v).powf(1.15);
            let a = (edge * len_fade * (0.36 + swirl * 0.42)).clamp(0.0, 0.85);
            let r = (158.0 + swirl * 92.0).clamp(0.0, 255.0) as u8;
            let g = (232.0 + swirl * 20.0).clamp(0.0, 255.0) as u8;
            let b = (242.0 - v * 28.0).clamp(0.0, 255.0) as u8;
            d.extend_from_slice(&[r, g, b, (a * 255.0) as u8]);
        }
    }
    rgba_image(w, h, d, false)
}

fn build_star_icon_tex() -> Image {
    let s = 96u32;
    let mut d = Vec::with_capacity((s * s * 4) as usize);
    let mut pts = [(0.0f32, 0.0f32); 10];
    for i in 0..10 {
        let ang = PI * 0.5 + i as f32 * PI / 5.0;
        let rr = if i % 2 == 0 { 0.88 } else { 0.39 };
        pts[i] = (ang.cos() * rr, ang.sin() * rr);
    }
    for y in 0..s {
        for x in 0..s {
            let px = (x as f32 / s as f32 - 0.5) * 2.0;
            let py = (0.5 - y as f32 / s as f32) * 2.0;
            // Exact polygon winding test for razor-sharp 5-point golden star
            let mut inside = false;
            let mut j = 9;
            for i in 0..10 {
                let (xi, yi) = pts[i];
                let (xj, yj) = pts[j];
                if ((yi > py) != (yj > py))
                    && (px < (xj - xi) * (py - yi) / (yj - yi + 1e-6) + xi)
                {
                    inside = !inside;
                }
                j = i;
            }
            if inside {
                let shine = (0.55 + py * 0.35).clamp(0.3, 1.0);
                let rr = (248.0 + shine * 7.0).clamp(0.0, 255.0) as u8;
                let gg = (176.0 + shine * 58.0).clamp(0.0, 255.0) as u8;
                let bb = (22.0 + shine * 48.0).clamp(0.0, 255.0) as u8;
                d.extend_from_slice(&[rr, gg, bb, 255]);
            } else {
                d.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
    rgba_image(s, s, d, false)
}

fn build_saw_tooth_mesh() -> Mesh {
    let pos = vec![
        [-0.14, 0.0, -0.05],
        [0.14, 0.0, -0.05],
        [0.0, 0.28, -0.05],
        [-0.14, 0.0, 0.05],
        [0.14, 0.0, 0.05],
        [0.0, 0.28, 0.05],
    ];
    let nrm = vec![
        [0.0, 0.0, -1.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, -1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
    ];
    let uv = vec![[0.0, 0.0], [1.0, 0.0], [0.5, 1.0], [0.0, 0.0], [1.0, 0.0], [0.5, 1.0]];
    let idx = vec![0, 2, 1, 3, 4, 5, 0, 1, 4, 0, 4, 3, 1, 2, 5, 1, 5, 4, 2, 0, 3, 2, 3, 5];
    let mut m = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    m.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, nrm);
    m.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    m.insert_indices(Indices::U32(idx));
    m
}

fn synth_wav(f0: f32, f1: f32, secs: f32, vol: f32, harm: f32) -> AudioSource {
    let sr = 22_050u32;
    let n = (sr as f32 * secs) as usize;
    let mut wav = Vec::with_capacity(44 + n * 2);
    let data_bytes = (n * 2) as u32;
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
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let f = f0 + (f1 - f0) * t.powf(0.65);
        phase += 2.0 * PI * f / sr as f32;
        let env = (1.0 - t).powf(1.9) * (t * 24.0).min(1.0);
        let s = (phase.sin() + (phase * 2.0).sin() * harm) * env * vol;
        wav.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes());
    }
    AudioSource { bytes: wav.into() }
}

pub(super) fn setup_world_of_goo_assets(
    mut commands: Commands,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    let tex_sky = load_tex(&server, "rabbit_3d/sky-forest-vista.png", false);
    let tex_grass = load_tex(&server, "rabbit_3d/tex-meadow-grass.png", true);
    let tex_cliff = load_tex(&server, "builders/island-cliff-v2.png", true);
    let tex_bark = load_tex(&server, "rabbit_3d/tex-bark-oak.png", true);
    let tex_wood = load_tex(&server, "rabbit_3d/tex-bridge-planks.png", true);
    let tex_halo = images.add(build_halo_tex());
    let tex_vortex = images.add(build_vortex_tex());
    let ico_star = images.add(build_star_icon_tex());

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

    let mat_sky_sunset = make_sky(
        &mut materials,
        Color::srgb(1.0, 0.72, 0.44),
        LinearRgba::new(0.46, 0.22, 0.08, 1.0),
    );
    let mat_sky_morning = make_sky(
        &mut materials,
        Color::srgb(0.92, 0.96, 1.0),
        LinearRgba::new(0.24, 0.28, 0.30, 1.0),
    );
    let mat_sky_dusk = make_sky(
        &mut materials,
        Color::srgb(0.48, 0.56, 0.78),
        LinearRgba::new(0.14, 0.14, 0.22, 1.0),
    );

    let mat_particle = [
        materials.add(StandardMaterial { base_color: Color::srgb(0.14, 0.16, 0.20), perceptual_roughness: 0.25, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(0.28, 0.78, 0.32), emissive: LinearRgba::new(0.1, 0.35, 0.1, 1.0), perceptual_roughness: 0.22, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(0.94, 0.40, 0.62), perceptual_roughness: 0.24, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(0.26, 0.72, 0.94), perceptual_roughness: 0.15, ..default() }),
        materials.add(StandardMaterial { base_color: Color::srgb(0.96, 0.88, 0.48), emissive: LinearRgba::new(0.8, 0.6, 0.2, 1.0), unlit: true, ..default() }),
    ];

    let assets = WorldOfGooAssets {
        sphere: meshes.add(Sphere::new(1.0)),
        cyl: meshes.add(Cylinder::new(1.0, 1.0)),
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        cone: meshes.add(Cone::new(1.0, 1.0)),
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        torus: meshes.add(Torus::new(0.49, 0.58)),
        saw_tooth: meshes.add(build_saw_tooth_mesh()),
        ico_star,
        mat_sky_sunset,
        mat_sky_morning,
        mat_sky_dusk,
        mat_cliff: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.44, 0.42),
            base_color_texture: Some(tex_cliff),
            perceptual_roughness: 0.94,
            uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(2.0)),
            ..default()
        }),
        mat_grass: materials.add(StandardMaterial {
            base_color: Color::srgb(0.68, 0.84, 0.56),
            base_color_texture: Some(tex_grass),
            perceptual_roughness: 0.92,
            uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(2.5)),
            ..default()
        }),
        mat_wood: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.56, 0.36),
            base_color_texture: Some(tex_wood),
            perceptual_roughness: 0.86,
            ..default()
        }),
        mat_bark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.56, 0.40, 0.28),
            base_color_texture: Some(tex_bark),
            perceptual_roughness: 0.92,
            ..default()
        }),
        mat_pipe_metal: materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.34, 0.38),
            metallic: 0.72,
            perceptual_roughness: 0.40,
            ..default()
        }),
        mat_pipe_brass: materials.add(StandardMaterial {
            base_color: Color::srgb(0.66, 0.52, 0.28),
            metallic: 0.78,
            perceptual_roughness: 0.32,
            ..default()
        }),
        mat_pipe_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(0.66, 0.96, 1.0),
            emissive: LinearRgba::new(2.2, 4.2, 4.6, 1.0),
            unlit: true,
            ..default()
        }),
        mat_vortex: materials.add(StandardMaterial {
            base_color: Color::srgba(0.86, 0.98, 1.0, 0.88),
            base_color_texture: Some(tex_vortex),
            emissive: LinearRgba::new(0.7, 1.35, 1.45, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        mat_halo: materials.add(StandardMaterial {
            base_color: Color::srgba(0.95, 0.98, 1.0, 0.55),
            base_color_texture: Some(tex_halo),
            emissive: LinearRgba::new(0.9, 1.1, 1.2, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        mat_firefly: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.92, 0.52),
            emissive: LinearRgba::new(2.6, 2.0, 0.65, 1.0),
            unlit: true,
            ..default()
        }),
        mat_goo_black: materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.11, 0.14),
            metallic: 0.18,
            perceptual_roughness: 0.16,
            reflectance: 0.72,
            ..default()
        }),
        mat_goo_green: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.72, 0.24),
            emissive: LinearRgba::new(0.06, 0.26, 0.06, 1.0),
            metallic: 0.08,
            perceptual_roughness: 0.18,
            reflectance: 0.65,
            ..default()
        }),
        mat_goo_balloon: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.36, 0.58),
            emissive: LinearRgba::new(0.14, 0.03, 0.07, 1.0),
            metallic: 0.04,
            perceptual_roughness: 0.18,
            ..default()
        }),
        mat_goo_drop: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.68, 0.92),
            emissive: LinearRgba::new(0.04, 0.16, 0.24, 1.0),
            perceptual_roughness: 0.12,
            metallic: 0.08,
            ..default()
        }),
        mat_goo_iron: materials.add(StandardMaterial {
            base_color: Color::srgb(0.48, 0.52, 0.58),
            metallic: 0.85,
            perceptual_roughness: 0.30,
            ..default()
        }),
        mat_strut_black: materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.14, 0.17),
            metallic: 0.22,
            perceptual_roughness: 0.24,
            ..default()
        }),
        mat_strut_green: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.54, 0.20),
            perceptual_roughness: 0.28,
            ..default()
        }),
        mat_strut_strain: materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.56, 0.14),
            emissive: LinearRgba::new(0.4, 0.2, 0.02, 1.0),
            perceptual_roughness: 0.30,
            ..default()
        }),
        mat_strut_danger: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.22, 0.18),
            emissive: LinearRgba::new(0.7, 0.1, 0.08, 1.0),
            perceptual_roughness: 0.28,
            ..default()
        }),
        mat_strut_balloon: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.82, 0.84),
            perceptual_roughness: 0.65,
            ..default()
        }),
        mat_strut_drop: materials.add(StandardMaterial {
            base_color: Color::srgb(0.28, 0.74, 0.96),
            perceptual_roughness: 0.18,
            ..default()
        }),
        mat_eye_white: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.99, 1.0),
            emissive: LinearRgba::new(0.22, 0.22, 0.24, 1.0),
            unlit: true,
            ..default()
        }),
        mat_eye_pupil: materials.add(StandardMaterial {
            base_color: Color::srgb(0.06, 0.07, 0.09),
            unlit: true,
            ..default()
        }),
        mat_preview_valid: materials.add(StandardMaterial {
            base_color: Color::srgba(0.28, 1.0, 0.72, 0.96),
            emissive: LinearRgba::new(0.45, 2.1, 1.35, 1.0),
            unlit: true,
            ..default()
        }),
        mat_preview_invalid: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.44, 0.32, 0.86),
            emissive: LinearRgba::new(1.6, 0.42, 0.24, 1.0),
            unlit: true,
            ..default()
        }),
        mat_saw_metal: materials.add(StandardMaterial {
            base_color: Color::srgb(0.70, 0.74, 0.78),
            metallic: 0.88,
            perceptual_roughness: 0.28,
            ..default()
        }),
        mat_saw_tip: materials.add(StandardMaterial {
            base_color: Color::srgb(0.90, 0.24, 0.22),
            metallic: 0.45,
            perceptual_roughness: 0.36,
            ..default()
        }),
        mat_spike: materials.add(StandardMaterial {
            base_color: Color::srgb(0.78, 0.44, 0.24),
            metallic: 0.65,
            perceptual_roughness: 0.38,
            ..default()
        }),
        mat_particle,
    };

    commands.insert_resource(assets);
    commands.insert_resource(WorldOfGooSceneState::default());
    commands.insert_resource(WorldOfGooSfxBank {
        grab: audio.add(synth_wav(280.0, 420.0, 0.08, 0.20, 0.18)),
        attach: audio.add(synth_wav(220.0, 360.0, 0.11, 0.24, 0.26)),
        detach: audio.add(synth_wav(420.0, 210.0, 0.09, 0.20, 0.14)),
        suction: audio.add(synth_wav(320.0, 860.0, 0.18, 0.22, 0.28)),
        pop: audio.add(synth_wav(260.0, 90.0, 0.12, 0.26, 0.10)),
        undo: audio.add(synth_wav(420.0, 260.0, 0.09, 0.16, 0.12)),
        victory: audio.add(synth_wav(440.0, 880.0, 0.42, 0.26, 0.35)),
    });
}

// -----------------------------------------------------------------------------
// Static Canyon Environment & Dynamic Goo / Struts / Vortex Sync
// -----------------------------------------------------------------------------

fn spawn_static_world(commands: &mut Commands, g: &WorldOfGooGame, a: &WorldOfGooAssets) {
    let lvl = g.level();
    let sky_mat = match lvl.mood {
        WogMood::Sunset => a.mat_sky_sunset.clone(),
        WogMood::Morning => a.mat_sky_morning.clone(),
        WogMood::Dusk => a.mat_sky_dusk.clone(),
    };

    commands
        .spawn((
            WogWorldRoot,
            Transform::default(),
            GlobalTransform::default(),
            Visibility::Visible,
            InheritedVisibility::default(),
            ViewVisibility::default(),
        ))
        .with_children(|root| {
            // Sky backdrop (already carries painterly clouds, god-rays & distant misty hills!)
            root.spawn((
                WogSkyBackdrop,
                Mesh3d(a.quad.clone()),
                MeshMaterial3d(sky_mat),
                Transform::from_xyz(0.0, 2.8, -32.0).with_scale(Vec3::new(92.0, 42.0, 1.0)),
            ));

            // Wooden Dutch windmill grounded firmly onto a wide rolling grassy hillside
            if lvl.has_windmill {
                root.spawn((
                    Transform::from_xyz(3.4, -1.55, -10.8),
                    GlobalTransform::default(),
                    Visibility::Visible,
                    InheritedVisibility::default(),
                    ViewVisibility::default(),
                ))
                .with_children(|wm| {
                    // Wide rolling hillside mound extending cleanly past bottom frame
                    wm.spawn((
                        Mesh3d(a.sphere.clone()),
                        MeshMaterial3d(a.mat_grass.clone()),
                        Transform::from_xyz(0.2, -5.8, -0.4).with_scale(Vec3::new(11.5, 6.8, 4.0)),
                    ));
                    // Tapered wooden mill body
                    wm.spawn((
                        Mesh3d(a.cone.clone()),
                        MeshMaterial3d(a.mat_wood.clone()),
                        Transform::from_xyz(0.0, 1.4, 0.0).with_scale(Vec3::new(1.5, 3.8, 1.5)),
                    ));
                    wm.spawn((
                        Mesh3d(a.cone.clone()),
                        MeshMaterial3d(a.mat_bark.clone()),
                        Transform::from_xyz(0.0, 3.1, 0.0).with_scale(Vec3::new(0.95, 1.1, 0.95)),
                    ));
                    // Rotating 4-sail wooden blades
                    wm.spawn((
                        WogWindmillSails,
                        Transform::from_xyz(0.0, 2.55, 0.65),
                        GlobalTransform::default(),
                        Visibility::Visible,
                        InheritedVisibility::default(),
                        ViewVisibility::default(),
                    ))
                    .with_children(|sails| {
                        for bi in 0..4 {
                            let ang = bi as f32 * PI * 0.5 + 0.4;
                            sails.spawn((
                                Mesh3d(a.cube.clone()),
                                MeshMaterial3d(a.mat_bark.clone()),
                                Transform::from_rotation(Quat::from_rotation_z(ang))
                                    .with_translation(Quat::from_rotation_z(ang) * Vec3::new(0.0, 1.18, 0.0))
                                    .with_scale(Vec3::new(0.14, 2.35, 0.08)),
                            ));
                            sails.spawn((
                                Mesh3d(a.cube.clone()),
                                MeshMaterial3d(a.mat_wood.clone()),
                                Transform::from_rotation(Quat::from_rotation_z(ang))
                                    .with_translation(Quat::from_rotation_z(ang) * Vec3::new(0.20, 1.38, 0.02))
                                    .with_scale(Vec3::new(0.36, 1.68, 0.04)),
                            ));
                        }
                        sails.spawn((
                            Mesh3d(a.sphere.clone()),
                            MeshMaterial3d(a.mat_bark.clone()),
                            Transform::from_scale(Vec3::splat(0.22)),
                        ));
                    });
                });
            }

            // Solid Terrain Cliffs with lush mossy grass caps
            for tb in &lvl.terrain {
                root.spawn((
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.mat_cliff.clone()),
                    Transform::from_xyz(tb.center.x, tb.center.y, 0.0)
                        .with_scale(Vec3::new(tb.half.x * 2.0, tb.half.y * 2.0, 3.8)),
                ));
                if tb.is_grass {
                    root.spawn((
                        Mesh3d(a.cube.clone()),
                        MeshMaterial3d(a.mat_grass.clone()),
                        Transform::from_xyz(tb.center.x, tb.center.y + tb.half.y + 0.06, 0.0)
                            .with_scale(Vec3::new(tb.half.x * 2.0 + 0.24, 0.36, 4.0)),
                    ));
                }
            }

            // Rustic wooden signpost on left cliff
            if let Some(first_tb) = lvl.terrain.first() {
                let sx = first_tb.center.x - first_tb.half.x * 0.15;
                let sy = first_tb.center.y + first_tb.half.y + 0.22;
                root.spawn((
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.mat_bark.clone()),
                    Transform::from_xyz(sx, sy + 0.45, -1.05).with_scale(Vec3::new(0.16, 1.15, 0.16)),
                ));
                root.spawn((
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.mat_wood.clone()),
                    Transform::from_xyz(sx, sy + 0.85, -0.96)
                        .with_rotation(Quat::from_rotation_z(-0.08))
                        .with_scale(Vec3::new(1.55, 0.56, 0.10)),
                ));
            }

            // Giant riveted brass/iron suction pipe above target goal
            if !g.is_sandbox() {
                let pp = lvl.pipe.pos;
                root.spawn((
                    Transform::from_xyz(pp.x, pp.y, 0.0),
                    GlobalTransform::default(),
                    Visibility::Visible,
                    InheritedVisibility::default(),
                    ViewVisibility::default(),
                ))
                .with_children(|pipe| {
                    // Flanged bell mouth
                    pipe.spawn((
                        Mesh3d(a.cyl.clone()),
                        MeshMaterial3d(a.mat_pipe_metal.clone()),
                        Transform::from_xyz(0.0, 0.55, 0.0).with_scale(Vec3::new(0.95, 1.2, 0.95)),
                    ));
                    pipe.spawn((
                        Mesh3d(a.cyl.clone()),
                        MeshMaterial3d(a.mat_pipe_brass.clone()),
                        Transform::from_xyz(0.0, 0.02, 0.0).with_scale(Vec3::new(1.22, 0.26, 1.22)),
                    ));
                    // Tall industrial duct rising cleanly off the top edge of viewport
                    pipe.spawn((
                        Mesh3d(a.cyl.clone()),
                        MeshMaterial3d(a.mat_pipe_metal.clone()),
                        Transform::from_xyz(0.0, 3.6, 0.0).with_scale(Vec3::new(0.84, 6.4, 0.84)),
                    ));
                    // Flanged collar ring midway up pipe for riveted industrial look
                    pipe.spawn((
                        Mesh3d(a.cyl.clone()),
                        MeshMaterial3d(a.mat_pipe_brass.clone()),
                        Transform::from_xyz(0.0, 1.85, 0.0).with_scale(Vec3::new(0.96, 0.22, 0.96)),
                    ));
                    // 8 brass rivets around flange
                    for ri in 0..8 {
                        let ang = (ri as f32 / 8.0) * 2.0 * PI;
                        pipe.spawn((
                            Mesh3d(a.sphere.clone()),
                            MeshMaterial3d(a.mat_pipe_brass.clone()),
                            Transform::from_xyz(ang.cos() * 1.15, 0.02, ang.sin() * 1.15)
                                .with_scale(Vec3::splat(0.11)),
                        ));
                    }
                    // Glowing inner mouth ring + soft halo burst
                    pipe.spawn((
                        Mesh3d(a.cyl.clone()),
                        MeshMaterial3d(a.mat_pipe_glow.clone()),
                        Transform::from_xyz(0.0, -0.10, 0.0).with_scale(Vec3::new(0.96, 0.09, 0.96)),
                    ));
                    pipe.spawn((
                        Mesh3d(a.quad.clone()),
                        MeshMaterial3d(a.mat_halo.clone()),
                        Transform::from_xyz(0.0, -0.45, 0.35).with_scale(Vec3::splat(3.4)),
                        if g.pipe_active { Visibility::Visible } else { Visibility::Hidden },
                    ));
                    // Animated translucent cyan-gold suction vortex beam!
                    pipe.spawn((
                        WogVortexCone,
                        Mesh3d(a.quad.clone()),
                        MeshMaterial3d(a.mat_vortex.clone()),
                        Transform::from_xyz(0.0, -2.15, 0.25).with_scale(Vec3::new(4.2, 4.25, 1.0)),
                        if g.pipe_active { Visibility::Visible } else { Visibility::Hidden },
                    ));
                });
            }

            // Static cliff spikes
            for sp in &lvl.spikes {
                root.spawn((
                    Mesh3d(a.cone.clone()),
                    MeshMaterial3d(a.mat_spike.clone()),
                    Transform::from_xyz(sp.pos.x, sp.pos.y + sp.height * 0.5, 0.0)
                        .with_scale(Vec3::new(sp.half_w, sp.height, 0.55)),
                ));
            }

            // Spinning sawblades
            for (si, saw) in lvl.saws.iter().enumerate() {
                root.spawn((
                    WogSawSpin { idx: si },
                    Transform::from_xyz(saw.center.x, saw.center.y, 0.0),
                    GlobalTransform::default(),
                    Visibility::Visible,
                    InheritedVisibility::default(),
                    ViewVisibility::default(),
                ))
                .with_children(|sw| {
                    sw.spawn((
                        Mesh3d(a.cyl.clone()),
                        MeshMaterial3d(a.mat_saw_metal.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(PI * 0.5))
                            .with_scale(Vec3::new(saw.radius * 0.85, 0.16, saw.radius * 0.85)),
                    ));
                    for ti in 0..10 {
                        let ang = (ti as f32 / 10.0) * 2.0 * PI;
                        let pos = Vec3::new(ang.cos() * saw.radius * 0.78, ang.sin() * saw.radius * 0.78, 0.0);
                        sw.spawn((
                            Mesh3d(a.saw_tooth.clone()),
                            MeshMaterial3d(a.mat_saw_tip.clone()),
                            Transform::from_translation(pos)
                                .with_rotation(Quat::from_rotation_z(ang - PI * 0.5))
                                .with_scale(Vec3::splat(saw.radius * 1.1)),
                        ));
                    }
                    sw.spawn((
                        Mesh3d(a.cyl.clone()),
                        MeshMaterial3d(a.mat_pipe_brass.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(PI * 0.5))
                            .with_scale(Vec3::new(0.24, 0.24, 0.24)),
                    ));
                });
            }

            // Warm golden fireflies drifting in canyon twilight
            for fi in 0..14 {
                let bx = -7.5 + (fi as f32 * 1.25);
                let by = -1.2 + ((fi * 7) % 5) as f32 * 1.25;
                let bz = -1.6 - (fi % 3) as f32 * 1.1;
                root.spawn((
                    WogFirefly { base: Vec3::new(bx, by, bz), phase: fi as f32 * 1.17 },
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(a.mat_firefly.clone()),
                    Transform::from_xyz(bx, by, bz).with_scale(Vec3::splat(0.065)),
                ));
            }

            // Balanced 3-point warm sunset lighting
            let (key_c, key_i) = match lvl.mood {
                WogMood::Sunset => (Color::srgb(1.0, 0.84, 0.62), 4800.0),
                WogMood::Morning => (Color::srgb(1.0, 0.96, 0.88), 5100.0),
                WogMood::Dusk => (Color::srgb(0.76, 0.84, 1.0), 3200.0),
            };
            root.spawn((
                DirectionalLight { color: key_c, illuminance: key_i, shadows_enabled: true, ..default() },
                Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.45, -0.52, 0.0)),
            ));
            root.spawn((
                DirectionalLight { color: Color::srgb(0.62, 0.78, 0.98), illuminance: 1650.0, shadows_enabled: false, ..default() },
                Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, -1.6, -0.35, 0.0)),
            ));
            root.spawn((
                DirectionalLight { color: Color::srgb(1.0, 0.78, 0.56), illuminance: 960.0, shadows_enabled: false, ..default() },
                Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 2.7, -0.4, 0.0)),
            ));

            root.spawn((
                WogDynRoot,
                Transform::default(),
                GlobalTransform::default(),
                Visibility::Visible,
                InheritedVisibility::default(),
                ViewVisibility::default(),
            ));
        });
}

fn spawn_goo_eyes(
    parent: &mut ChildSpawnerCommands,
    a: &WorldOfGooAssets,
    r: f32,
    blink_open: f32,
    look: Vec2,
) {
    let eye_y = r * 0.14;
    let eye_z = r * 0.84;
    let er = r * 0.28;
    for sx in [-1.0f32, 1.0] {
        parent.spawn((
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(a.mat_eye_white.clone()),
            Transform::from_xyz(sx * r * 0.30, eye_y, eye_z)
                .with_scale(Vec3::new(er, er * blink_open, er * 0.55)),
        ));
        if blink_open > 0.35 {
            parent.spawn((
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.mat_eye_pupil.clone()),
                Transform::from_xyz(
                    sx * r * 0.30 + look.x * er * 0.25,
                    eye_y + look.y * er * 0.22,
                    eye_z + er * 0.48,
                )
                .with_scale(Vec3::new(er * 0.48, er * 0.48, er * 0.30)),
            ));
        }
    }
}

pub(super) fn sync_world_of_goo_3d(
    mut commands: Commands,
    s: Res<Session>,
    assets: Option<Res<WorldOfGooAssets>>,
    mut st: ResMut<WorldOfGooSceneState>,
    world_q: Query<Entity, With<WogWorldRoot>>,
    dyn_q: Query<Entity, With<WogDynRoot>>,
    mut sails_q: Query<&mut Transform, (With<WogWindmillSails>, Without<WogSawSpin>, Without<WogFirefly>, Without<WogSkyBackdrop>, Without<WogVortexCone>)>,
    mut saw_q: Query<(&WogSawSpin, &mut Transform), (Without<WogWindmillSails>, Without<WogFirefly>, Without<WogSkyBackdrop>, Without<WogVortexCone>)>,
    mut fire_q: Query<(&WogFirefly, &mut Transform), (Without<WogWindmillSails>, Without<WogSawSpin>, Without<WogSkyBackdrop>, Without<WogVortexCone>)>,
    mut vortex_q: Query<(&mut Visibility, &mut Transform), (With<WogVortexCone>, Without<WogWindmillSails>, Without<WogSawSpin>, Without<WogFirefly>, Without<WogSkyBackdrop>)>,
    mut sky_q: Query<&mut Transform, (With<WogSkyBackdrop>, Without<WogWindmillSails>, Without<WogSawSpin>, Without<WogFirefly>, Without<WogVortexCone>)>,
) {
    let Some(a) = assets else { return };
    if s.mode != GameMode::WorldOfGoo || s.library_open {
        for e in &world_q {
            commands.entity(e).despawn();
        }
        st.built_level = None;
        return;
    }

    let g = &s.world_of_goo;
    if st.built_level != Some(g.level_idx) {
        for e in &world_q {
            commands.entity(e).despawn();
        }
        spawn_static_world(&mut commands, g, &a);
        st.built_level = Some(g.level_idx);
        return;
    }

    let t = g.clock;
    for mut tf in &mut sails_q {
        tf.rotation = Quat::from_rotation_z(-t * 0.65);
    }
    for (saw_c, mut tf) in &mut saw_q {
        if let Some(sd) = g.level().saws.get(saw_c.idx) {
            let p = sd.center + sd.patrol_amp * (t * 1.15 + sd.phase).sin();
            tf.translation = Vec3::new(p.x, p.y, 0.0);
            tf.rotation = Quat::from_rotation_z(-t * sd.speed);
        }
    }
    for (ff, mut tf) in &mut fire_q {
        tf.translation = ff.base
            + Vec3::new((t * 0.9 + ff.phase).sin() * 0.35, (t * 1.3 + ff.phase).cos() * 0.25, 0.0);
    }
    for (mut vis, mut tf) in &mut vortex_q {
        *vis = if g.pipe_active { Visibility::Visible } else { Visibility::Hidden };
        let pulse = 1.0 + (t * 4.5).sin() * 0.05;
        tf.scale = Vec3::new(3.6 * pulse, 3.85, 1.0);
    }
    let yaw = g.cam_yaw;
    for mut tf in &mut sky_q {
        tf.translation = Vec3::new(-yaw.sin() * 32.0, 2.8, -yaw.cos() * 32.0);
        tf.rotation = Quat::from_rotation_y(yaw);
    }

    // Rebuild dynamic elastic struts, living goo balls, dashed drag previews & particles
    let Ok(dyn_root) = dyn_q.single() else { return };
    commands.entity(dyn_root).despawn_related::<Children>();
    let pipe_pos = g.level().pipe.pos;

    commands.entity(dyn_root).with_children(|root| {
        // 1. Elastic Struts (offset slightly back in Z so glossy balls pop cleanly in front)
        for st_edge in &g.struts {
            if st_edge.broken {
                continue;
            }
            let pa = g.nodes[st_edge.a].pos;
            let pb = g.nodes[st_edge.b].pos;
            let diff = pb - pa;
            let len = diff.length();
            if len < 0.05 {
                continue;
            }
            let mid = (pa + pb) * 0.5;
            let angle = diff.y.atan2(diff.x) - PI * 0.5;
            let (mat, thickness) = if st_edge.is_balloon_line {
                (a.mat_strut_balloon.clone(), 0.032)
            } else if st_edge.is_drop_line {
                (a.mat_strut_drop.clone(), 0.095)
            } else if st_edge.strain > 0.72 {
                (a.mat_strut_danger.clone(), 0.095)
            } else if st_edge.strain > 0.36 {
                (a.mat_strut_strain.clone(), 0.105)
            } else if g.nodes[st_edge.a].kind == GooKind::Green
                || g.nodes[st_edge.b].kind == GooKind::Green
            {
                (a.mat_strut_green.clone(), 0.125)
            } else {
                (a.mat_strut_black.clone(), 0.12)
            };
            root.spawn((
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(mid.x, mid.y, 0.0)
                    .with_rotation(Quat::from_rotation_z(angle))
                    .with_scale(Vec3::new(thickness, len, thickness)),
            ));
        }

        // 2. Dashed Preview Lines + Anchor Highlight Rings when dragging a goo ball
        if let Some(gi) = g.grabbed_idx {
            let gp = g.nodes[gi].pos;
            let valid = g.is_drag_valid();
            let dash_mat = if valid {
                a.mat_preview_valid.clone()
            } else {
                a.mat_preview_invalid.clone()
            };
            // Glowing halo behind grabbed ball
            root.spawn((
                Mesh3d(a.quad.clone()),
                MeshMaterial3d(a.mat_halo.clone()),
                Transform::from_xyz(gp.x, gp.y, -0.06).with_scale(Vec3::splat(if valid { 2.25 } else { 1.75 })),
            ));
            for &anc in &g.preview_anchors {
                let ap = g.nodes[anc].pos;
                let diff = ap - gp;
                let len = diff.length();
                let ang = diff.y.atan2(diff.x);
                let dashes = 5;
                for di in 0..dashes {
                    let frac = (di as f32 + 0.5) / dashes as f32;
                    let dp = gp.lerp(ap, frac);
                    root.spawn((
                        Mesh3d(a.cube.clone()),
                        MeshMaterial3d(dash_mat.clone()),
                        Transform::from_xyz(dp.x, dp.y, 0.24)
                            .with_rotation(Quat::from_rotation_z(ang))
                            .with_scale(Vec3::new((len / dashes as f32) * 0.56, 0.082, 0.04)),
                    ));
                }
                // Sleek glowing outer ring around valid target anchor (clears 0.42 ball radius cleanly!)
                root.spawn((
                    Mesh3d(a.torus.clone()),
                    MeshMaterial3d(dash_mat.clone()),
                    Transform::from_xyz(ap.x, ap.y, 0.14)
                        .with_rotation(Quat::from_rotation_x(PI * 0.5)),
                ));
            }
        }

        // 3. Living 3D Goo Balls with blinking googly eyes!
        for n in &g.nodes {
            if matches!(n.state, GooState::Popped) {
                continue;
            }
            let r = match n.kind {
                GooKind::Iron => NODE_RADIUS * 1.12,
                GooKind::Balloon => NODE_RADIUS * 1.28,
                GooKind::Green => NODE_RADIUS * 1.04,
                GooKind::Drop => NODE_RADIUS * 0.94,
                GooKind::Black => NODE_RADIUS,
            };
            let mat = match n.kind {
                GooKind::Black => a.mat_goo_black.clone(),
                GooKind::Green => a.mat_goo_green.clone(),
                GooKind::Balloon => a.mat_goo_balloon.clone(),
                GooKind::Drop => a.mat_goo_drop.clone(),
                GooKind::Iron => a.mat_goo_iron.clone(),
            };
            let scale = if n.kind == GooKind::Balloon {
                Vec3::new(r, r * 1.22, r)
            } else if n.kind == GooKind::Drop {
                Vec3::new(r * 0.92, r * 1.16, r * 0.92)
            } else {
                Vec3::splat(r)
            };

            let look = (pipe_pos - n.pos).normalize_or_zero();
            let blink_cyc = (t * 0.85 + n.blink_phase).rem_euclid(4.2);
            let blink_open = if blink_cyc < 0.12 { 0.18 } else { 1.0 };

            let z_off = match n.state {
                GooState::Grabbed => 0.28,
                GooState::Crawling { .. } => 0.16,
                _ => 0.0,
            };
            root.spawn((
                Transform::from_xyz(n.pos.x, n.pos.y, z_off),
                GlobalTransform::default(),
                Visibility::Visible,
                InheritedVisibility::default(),
                ViewVisibility::default(),
            ))
            .with_children(|ball| {
                ball.spawn((
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_scale(scale),
                ));
                if n.kind == GooKind::Balloon {
                    ball.spawn((
                        Mesh3d(a.cone.clone()),
                        MeshMaterial3d(a.mat_goo_balloon.clone()),
                        Transform::from_xyz(0.0, -r * 1.22, 0.0)
                            .with_scale(Vec3::new(0.14, 0.18, 0.14)),
                    ));
                } else {
                    spawn_goo_eyes(ball, &a, r, blink_open, look);
                }
            });
        }

        // 4. Goo Burst & Sparkle Particles
        for p in &g.particles {
            let s_k = (p.life / p.max_life).clamp(0.0, 1.0) * 0.16;
            let mat = a.mat_particle[p.color_idx as usize % a.mat_particle.len()].clone();
            root.spawn((
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(p.pos.x, p.pos.y, 0.25).with_scale(Vec3::splat(s_k)),
            ));
        }
    });
}

// -----------------------------------------------------------------------------
// Camera & Input Picking
// -----------------------------------------------------------------------------

pub(super) fn update_world_of_goo_camera(
    g: &WorldOfGooGame,
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
) {
    camera.viewport = None;
    let (clear, amb_c, amb_b) = match g.level().mood {
        WogMood::Sunset => (Color::srgb(0.92, 0.68, 0.42), Color::srgb(1.0, 0.86, 0.68), 340.0),
        WogMood::Morning => (Color::srgb(0.70, 0.84, 0.94), Color::srgb(0.88, 0.95, 1.0), 360.0),
        WogMood::Dusk => (Color::srgb(0.24, 0.30, 0.48), Color::srgb(0.68, 0.76, 0.96), 280.0),
    };
    camera.clear_color = ClearColorConfig::Custom(clear);
    ambient.color = amb_c;
    ambient.brightness = amb_b;
    *projection = Projection::Perspective(PerspectiveProjection {
        fov: 0.62,
        near: 0.2,
        far: 220.0,
        ..default()
    });
    let cp = g.cam_pitch.cos();
    let eye = Vec3::new(
        g.cam_focus.x + g.cam_yaw.sin() * cp * g.cam_zoom,
        g.cam_focus.y + g.cam_pitch.sin() * g.cam_zoom,
        g.cam_yaw.cos() * cp * g.cam_zoom,
    );
    *transform = Transform::from_translation(eye)
        .looking_at(Vec3::new(g.cam_focus.x, g.cam_focus.y, 0.0), Vec3::Y);
}

fn pointer_blocked_by_hud(pos: Vec2, w: f32, h: f32, g: &WorldOfGooGame) -> bool {
    let k = (w / DESIGN_W).min(h / DESIGN_H).max(0.45);
    let ox = (w - DESIGN_W * k) * 0.5;
    let oy = (h - DESIGN_H * k) * 0.5;
    let dx = (pos.x - ox) / k;
    let dy = (pos.y - oy) / k;
    if g.level_drawer_open {
        return true;
    }
    if matches!(g.outcome, WogOutcome::Victory { .. }) && dx >= 1020.0 && dy >= 210.0 {
        return true;
    }
    // Only block exact top bar, right zoom rail, and bottom corner pills (never swallow bottom-center balls!)
    if dy <= 82.0 {
        return true;
    }
    if dx >= 1474.0 && dy >= 244.0 && dy <= 462.0 {
        return true;
    }
    if dy >= 638.0 && (dx <= 440.0 || dx >= 1118.0) {
        return true;
    }
    false
}

fn ray_to_z0_plane(camera: &Camera, cam_tf: &GlobalTransform, cursor: Vec2) -> Option<Vec2> {
    let ray = camera.viewport_to_world(cam_tf, cursor).ok()?;
    let d = *ray.direction;
    if d.z.abs() < 1e-4 {
        return None;
    }
    let t = -ray.origin.z / d.z;
    if t <= 0.0 {
        return None;
    }
    let hit = ray.origin + d * t;
    Some(Vec2::new(hit.x, hit.y))
}

pub(super) fn world_of_goo_input(
    mut s: ResMut<Session>,
    mut st: ResMut<WorldOfGooSceneState>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheel: EventReader<MouseWheel>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if s.mode != GameMode::WorldOfGoo || s.library_open {
        wheel.clear();
        return;
    }
    let Ok(window) = windows.single() else { return };
    let Ok((camera, cam_tf)) = cameras.single() else { return };
    let w = window.width();
    let h = window.height();
    let dt = time.delta_secs();

    if keys.just_pressed(KeyCode::KeyZ) {
        let _ = s.world_of_goo.undo();
    }
    if keys.just_pressed(KeyCode::KeyR) {
        s.world_of_goo.reset_level();
    }
    if keys.just_pressed(KeyCode::Digit1) {
        s.world_of_goo.apply_camera_preset(WogCameraPreset::Depth3D);
    }
    if keys.just_pressed(KeyCode::Digit2) {
        s.world_of_goo.apply_camera_preset(WogCameraPreset::SideEng);
    }
    if keys.just_pressed(KeyCode::Digit3) {
        s.world_of_goo.apply_camera_preset(WogCameraPreset::FreeOrbit);
    }
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        s.world_of_goo.orbit_by(-1.4 * dt, 0.0);
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        s.world_of_goo.orbit_by(1.4 * dt, 0.0);
    }
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        s.world_of_goo.orbit_by(0.0, 0.9 * dt);
    }
    if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        s.world_of_goo.orbit_by(0.0, -0.9 * dt);
    }
    if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd) {
        s.world_of_goo.zoom_by(0.86);
    }
    if keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract) {
        s.world_of_goo.zoom_by(1.16);
    }

    for ev in wheel.read() {
        let dy = match ev.unit {
            MouseScrollUnit::Line => ev.y,
            MouseScrollUnit::Pixel => ev.y * 0.025,
        };
        if dy.abs() > 0.01 {
            s.world_of_goo.zoom_by((1.0 - dy * 0.08).clamp(0.75, 1.32));
        }
    }

    // Clear stale touch state whenever a touch is canceled or level switches
    if touches.iter_just_canceled().next().is_some() {
        if s.world_of_goo.grabbed_idx.is_some() {
            let _ = s.world_of_goo.release_drag();
        }
        st.active_touch = None;
        st.pinch_dist = None;
        st.pinch_mid = None;
    }

    // Touch controls (mutually exclusive with mouse):
    // - 1 finger: 100% dedicated to grab & drag goo balls (offset upward +0.95 so thumb never hides ball!)
    // - 2 fingers: pinch to zoom + drag midpoint to orbit camera
    let active: Vec<_> = touches.iter().collect();
    let touch_active = !active.is_empty()
        || st.active_touch.is_some()
        || touches.iter_just_released().next().is_some()
        || touches.iter_just_canceled().next().is_some();

    if active.len() >= 2 {
        if s.world_of_goo.grabbed_idx.is_some() {
            let _ = s.world_of_goo.release_drag();
        }
        st.active_touch = None;
        let p0 = active[0].position();
        let p1 = active[1].position();
        let d = p0.distance(p1);
        let mid = (p0 + p1) * 0.5;
        if let Some(prev) = st.pinch_dist {
            if prev > 8.0 && d > 8.0 {
                s.world_of_goo.zoom_by((prev / d).clamp(0.85, 1.18));
            }
        }
        if let Some(prev_mid) = st.pinch_mid {
            let delta = mid - prev_mid;
            s.world_of_goo.orbit_by(-delta.x * 0.0055, delta.y * 0.0042);
        }
        st.pinch_dist = Some(d);
        st.pinch_mid = Some(mid);
    } else {
        st.pinch_dist = None;
        st.pinch_mid = None;
        if st.active_touch.is_none() {
            for t in touches.iter_just_pressed() {
                let p = t.position();
                if pointer_blocked_by_hud(p, w, h, &s.world_of_goo) {
                    continue;
                }
                if let Some(wp) = ray_to_z0_plane(camera, cam_tf, p) {
                    if s.world_of_goo.try_grab(wp) {
                        st.active_touch = Some(t.id());
                        st.touch_start = p;
                        break;
                    }
                }
            }
        }
        if let Some(tid) = st.active_touch {
            if let Some(t) = touches.get_pressed(tid) {
                if s.world_of_goo.grabbed_idx.is_some() {
                    let tp = t.position();
                    let drag_px = tp.distance(st.touch_start);
                    // Only apply upward thumb offset once user intentionally drags (>14px),
                    // so a quick accidental tap never jumps & welds a ball onto the bridge!
                    if drag_px > 14.0 {
                        let ramp = ((drag_px - 14.0) / 48.0).clamp(0.0, 1.0);
                        if let Some(wp) = ray_to_z0_plane(camera, cam_tf, tp) {
                            s.world_of_goo.update_drag(wp + Vec2::new(0.0, 0.95 * ramp));
                        }
                    }
                }
            } else {
                if s.world_of_goo.grabbed_idx.is_some() {
                    let _ = s.world_of_goo.release_drag();
                }
                st.active_touch = None;
            }
        }
    }

    // Desktop mouse controls (ignored while touch is active):
    // - Left button: 100% dedicated to grab & drag goo balls (never spins camera on miss!)
    // - Right button: drag to orbit camera smoothly
    if !touch_active {
        if let Some(cursor) = window.cursor_position() {
            let blocked = pointer_blocked_by_hud(cursor, w, h, &s.world_of_goo);
            if mouse.just_pressed(MouseButton::Left) && !blocked {
                st.pointer_down = true;
                st.last_cursor = cursor;
                if let Some(wp) = ray_to_z0_plane(camera, cam_tf, cursor) {
                    let _ = s.world_of_goo.try_grab(wp);
                }
            }
            if st.pointer_down && mouse.pressed(MouseButton::Left) {
                if s.world_of_goo.grabbed_idx.is_some() {
                    if let Some(wp) = ray_to_z0_plane(camera, cam_tf, cursor) {
                        s.world_of_goo.update_drag(wp);
                    }
                }
                st.last_cursor = cursor;
            }
            if mouse.just_released(MouseButton::Left) {
                if s.world_of_goo.grabbed_idx.is_some() {
                    let _ = s.world_of_goo.release_drag();
                }
                st.pointer_down = false;
            }

            if mouse.just_pressed(MouseButton::Right) && !blocked {
                st.orbit_dragging = true;
                st.last_cursor = cursor;
            }
            if st.orbit_dragging && mouse.pressed(MouseButton::Right) {
                let delta = cursor - st.last_cursor;
                st.last_cursor = cursor;
                s.world_of_goo.orbit_by(-delta.x * 0.006, delta.y * 0.0045);
            }
            if mouse.just_released(MouseButton::Right) {
                st.orbit_dragging = false;
            }
        }
    }

    if s.world_of_goo.ui_dirty {
        s.world_of_goo.ui_dirty = false;
        s.ui_dirty = true;
    }
}

pub(super) fn world_of_goo_sfx_system(
    mut commands: Commands,
    mut s: ResMut<Session>,
    bank: Option<Res<WorldOfGooSfxBank>>,
) {
    let Some(bank) = bank else { return };
    while let Some(sfx) = s.world_of_goo.sfx_queue.pop_front() {
        let h = match sfx {
            WogSfx::Grab => bank.grab.clone(),
            WogSfx::Attach => bank.attach.clone(),
            WogSfx::Detach => bank.detach.clone(),
            WogSfx::Suction => bank.suction.clone(),
            WogSfx::Pop => bank.pop.clone(),
            WogSfx::Undo => bank.undo.clone(),
            WogSfx::Victory => bank.victory.clone(),
        };
        commands.spawn((
            AudioPlayer::new(h),
            PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(0.5)),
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
    action: WorldOfGooAction,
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
            Action::WorldOfGoo(action),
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
                TextFont { font: art.font.clone(), font_size: font_size * k, ..default() },
                TextColor(text_color),
            ));
        });
}

pub(super) fn world_of_goo_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    wog_assets: Option<&WorldOfGooAssets>,
    width: f32,
    height: f32,
) {
    let g = &s.world_of_goo;
    let lvl = g.level();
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
            // Top-left back button & clickable level title capsule
            hud_btn(root, art, "<", WorldOfGooAction::BackToLibrary, 26.0, 22.0, 50.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 24.0, 25.0);
            hud_btn(root, art, lvl.name, WorldOfGooAction::ToggleLevels, 90.0, 22.0, 250.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 19.0, 25.0);

            // Top-center hint banner (hidden on Victory screen to match mockup!)
            if !matches!(g.outcome, WogOutcome::Victory { .. }) {
                let hpill = glass_panel(root, 504.0, 22.0, 444.0, 48.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 22.0);
                root.commands().entity(hpill).with_children(|c| {
                    c.spawn((
                        Text::new(format!("关卡提示：{}", lvl.hint)),
                        TextFont { font: art.font.clone(), font_size: 17.5 * k, ..default() },
                        TextColor(TEXT_WHITE),
                    ));
                });
            }

            // Top-right gold-rimmed collected counter + 撤销 + 重试
            let counter_txt = if g.is_sandbox() {
                format!("高度 {:.1}m · 最高 {:.1}m", g.sandbox_height, g.save.sandbox_max_height)
            } else {
                format!("已回收 {} / {}", g.collected, lvl.pipe.target)
            };
            let cpill = glass_panel(root, 1138.0, 22.0, 222.0, 48.0, ox, oy, k, HUD_DEEP, GOLD_RIM, 24.0);
            root.commands().entity(cpill).with_children(|c| {
                c.spawn((
                    WogHudCounter,
                    Text::new(counter_txt),
                    TextFont { font: art.font.clone(), font_size: 17.0 * k, ..default() },
                    TextColor(TEXT_GOLD),
                ));
            });
            hud_btn(root, art, "撤销", WorldOfGooAction::Undo, 1372.0, 22.0, 78.0, 48.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 16.5, 22.0);
            hud_btn(root, art, "重试", WorldOfGooAction::Retry, 1460.0, 22.0, 78.0, 48.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 16.5, 22.0);

            // Right-edge zoom/reset rail (hidden during Victory card)
            if !matches!(g.outcome, WogOutcome::Victory { .. }) {
                let _zr = glass_panel(root, 1482.0, 250.0, 62.0, 204.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 26.0);
                hud_btn(root, art, "+", WorldOfGooAction::ZoomIn, 1488.0, 260.0, 50.0, 54.0, ox, oy, k, Color::srgba(0.12, 0.24, 0.36, 0.85), HUD_BORDER, TEXT_WHITE, 26.0, 14.0);
                hud_btn(root, art, "-", WorldOfGooAction::ZoomOut, 1488.0, 324.0, 50.0, 54.0, ox, oy, k, Color::srgba(0.12, 0.24, 0.36, 0.85), HUD_BORDER, TEXT_WHITE, 28.0, 14.0);
                hud_btn(root, art, "复位", WorldOfGooAction::ResetCamera, 1488.0, 388.0, 50.0, 54.0, ox, oy, k, Color::srgba(0.12, 0.24, 0.36, 0.85), HUD_BORDER, TEXT_MUTED, 15.0, 14.0);
            }

            // Bottom-left hint OR sandbox 5-ball spawner bar
            if g.is_sandbox() {
                for (i, kind) in GooKind::all().into_iter().enumerate() {
                    let bg = match kind {
                        GooKind::Black => Color::srgb(0.14, 0.17, 0.22),
                        GooKind::Green => Color::srgb(0.18, 0.56, 0.22),
                        GooKind::Balloon => Color::srgb(0.76, 0.28, 0.46),
                        GooKind::Drop => Color::srgb(0.18, 0.52, 0.74),
                        GooKind::Iron => Color::srgb(0.36, 0.42, 0.48),
                    };
                    hud_btn(root, art, kind.short_label(), WorldOfGooAction::SpawnBall(kind), 26.0 + i as f32 * 82.0, 646.0, 74.0, 48.0, ox, oy, k, bg, CYAN_GLOW, TEXT_WHITE, 16.0, 18.0);
                }
            } else if !matches!(g.outcome, WogOutcome::Victory { .. }) {
                let bh = glass_panel(root, 26.0, 646.0, 386.0, 46.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 22.0);
                root.commands().entity(bh).with_children(|c| {
                    c.spawn((
                        Text::new("单指拖球搭桥 · 双指缩放/环视"),
                        TextFont { font: art.font.clone(), font_size: 15.5 * k, ..default() },
                        TextColor(TEXT_WHITE),
                    ));
                });
            }

            // Bottom-right 3 camera preset pills
            if !matches!(g.outcome, WogOutcome::Victory { .. }) {
                for (i, p) in [WogCameraPreset::Depth3D, WogCameraPreset::SideEng, WogCameraPreset::FreeOrbit].into_iter().enumerate() {
                    let active = g.cam_preset == p;
                    hud_btn(
                        root,
                        art,
                        p.label(),
                        WorldOfGooAction::SetCameraPreset(p),
                        1128.0 + i as f32 * 138.0,
                        646.0,
                        130.0,
                        46.0,
                        ox,
                        oy,
                        k,
                        if active { BLUE_ACTIVE } else { HUD_NAVY },
                        if active { CYAN_GLOW } else { HUD_BORDER },
                        TEXT_WHITE,
                        15.0,
                        20.0,
                    );
                }
            }

            // Level selector drawer overlay
            if g.level_drawer_open {
                root.spawn((
                    Button,
                    Action::WorldOfGoo(WorldOfGooAction::ToggleLevels),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Px(width),
                        height: Val::Px(height),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.02, 0.05, 0.09, 0.56)),
                ));
                let panel = glass_panel(root, 124.0, 96.0, 1320.0, 520.0, ox, oy, k, HUD_DEEP, CYAN_GLOW, 24.0);
                root.commands().entity(panel).with_children(|p| {
                    p.spawn((
                        Node { position_type: PositionType::Absolute, left: Val::Px(32.0 * k), top: Val::Px(22.0 * k), ..default() },
                        Text::new("选择关卡 · 12 关物理闯关 + 自由冲天塔"),
                        TextFont { font: art.font.clone(), font_size: 22.0 * k, ..default() },
                        TextColor(TEXT_GOLD),
                    ));
                    hud_btn(
                        p,
                        art,
                        "关闭",
                        WorldOfGooAction::ToggleLevels,
                        1206.0,
                        18.0,
                        86.0,
                        40.0,
                        0.0,
                        0.0,
                        k,
                        Color::srgb(0.76, 0.24, 0.24),
                        Color::srgb(1.0, 0.68, 0.68),
                        TEXT_WHITE,
                        17.0,
                        12.0,
                    );
                    for (idx, ldef) in g.levels.iter().enumerate() {
                        let col = idx % 4;
                        let row = idx / 4;
                        let cx = 32.0 + col as f32 * 316.0;
                        let cy = 74.0 + row as f32 * 108.0;
                        let sel = idx == g.level_idx;
                        let st = if idx < 12 { g.save.level_stars[idx] } else { 0 };
                        let star_line = if idx == SANDBOX_INDEX {
                            format!("最高纪录 {:.1}m", g.save.sandbox_max_height)
                        } else {
                            format!("{}{}", "★".repeat(st as usize), "☆".repeat((3 - st.min(3)) as usize))
                        };
                        p.spawn((
                            Button,
                            Action::WorldOfGoo(WorldOfGooAction::SelectLevel(idx)),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(cx * k),
                                top: Val::Px(cy * k),
                                width: Val::Px(298.0 * k),
                                height: Val::Px(92.0 * k),
                                border: UiRect::all(Val::Px(1.8 * k)),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                row_gap: Val::Px(4.0 * k),
                                ..default()
                            },
                            BackgroundColor(if sel { Color::srgba(0.14, 0.34, 0.56, 0.94) } else { HUD_ROW }),
                            BorderColor(if sel { CYAN_GLOW } else { HUD_BORDER }),
                            BorderRadius::all(Val::Px(14.0 * k)),
                        ))
                        .with_children(|c| {
                            c.spawn((Text::new(ldef.name), TextFont { font: art.font.clone(), font_size: 16.5 * k, ..default() }, TextColor(TEXT_WHITE)));
                            c.spawn((Text::new(ldef.hint), TextFont { font: art.font.clone(), font_size: 12.0 * k, ..default() }, TextColor(TEXT_MUTED)));
                            c.spawn((Text::new(star_line), TextFont { font: art.font.clone(), font_size: 14.0 * k, ..default() }, TextColor(GOLD_RIM)));
                        });
                    }
                });
            }

            // Right-side 3★ Victory Settlement Card matching `design_world_of_goo_victory_3d.png`!
            if let WogOutcome::Victory { stars, extra, elapsed } = g.outcome {
                let card = glass_panel(root, 1044.0, 240.0, 488.0, 410.0, ox, oy, k, HUD_DEEP, GOLD_RIM, 24.0);
                root.commands().entity(card).with_children(|c| {
                    let rib = c.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(104.0 * k),
                            top: Val::Px(-24.0 * k),
                            width: Val::Px(280.0 * k),
                            height: Val::Px(48.0 * k),
                            display: Display::Flex,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(1.8 * k)),
                            ..default()
                        },
                        BackgroundColor(GOLD_RIM),
                        BorderColor(Color::srgb(1.0, 0.96, 0.78)),
                        BorderRadius::all(Val::Px(16.0 * k)),
                    )).id();
                    c.commands().entity(rib).with_children(|r| {
                        r.spawn((
                            Text::new(if stars == 3 { "完美过关 · 三星" } else { "成功过关" }),
                            TextFont { font: art.font.clone(), font_size: 19.5 * k, ..default() },
                            TextColor(Color::srgb(0.28, 0.14, 0.02)),
                        ));
                    });

                    if let Some(wa) = wog_assets {
                        for si in 0..3u8 {
                            let sx = 128.0 + si as f32 * 84.0;
                            let sy = if si == 1 { 38.0 } else { 48.0 };
                            c.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(sx * k),
                                    top: Val::Px(sy * k),
                                    width: Val::Px(64.0 * k),
                                    height: Val::Px(64.0 * k),
                                    ..default()
                                },
                                ImageNode {
                                    image: wa.ico_star.clone(),
                                    color: if si < stars { Color::WHITE } else { Color::srgba(0.32, 0.36, 0.42, 0.45) },
                                    ..default()
                                },
                            ));
                        }
                    }

                    let rows = [
                        (format!("★ 达到吸管目标 ({} / {} 球)", g.collected, lvl.pipe.target), Color::srgb(0.49, 0.96, 0.66)),
                        (format!("★ 额外收集 +{extra} 颗胶球"), TEXT_GOLD),
                        (format!("★ 结构稳固 · 用时 {elapsed:.1}s"), Color::srgb(0.66, 0.88, 1.0)),
                    ];
                    for (ri, (line, col)) in rows.into_iter().enumerate() {
                        let row = glass_panel(c, 28.0, 134.0 + ri as f32 * 54.0, 432.0, 42.0, 0.0, 0.0, k, HUD_ROW, Color::srgba(0.36, 0.60, 0.52, 0.48), 12.0);
                        c.commands().entity(row).with_children(|r| {
                            r.spawn((
                                Node { position_type: PositionType::Absolute, left: Val::Px(18.0 * k), top: Val::Px(10.0 * k), ..default() },
                                Text::new(line),
                                TextFont { font: art.font.clone(), font_size: 16.5 * k, ..default() },
                                TextColor(col),
                            ));
                        });
                    }

                    hud_btn(c, art, "重玩本关", WorldOfGooAction::Retry, 28.0, 322.0, 200.0, 58.0, 0.0, 0.0, k, Color::srgb(0.17, 0.27, 0.39), HUD_BORDER, TEXT_WHITE, 19.5, 15.0);
                    hud_btn(c, art, "下一关 →", WorldOfGooAction::NextLevel, 248.0, 322.0, 212.0, 58.0, 0.0, 0.0, k, GREEN_BTN, GREEN_EDGE, TEXT_WHITE, 19.5, 15.0);
                });
            }
        });
}

pub(super) fn animate_world_of_goo_hud(
    s: Res<Session>,
    mut q: Query<&mut Text, With<WogHudCounter>>,
) {
    if s.mode != GameMode::WorldOfGoo || s.library_open {
        return;
    }
    let g = &s.world_of_goo;
    let msg = if g.is_sandbox() {
        format!("高度 {:.1}m · 最高 {:.1}m", g.sandbox_height, g.save.sandbox_max_height)
    } else {
        format!("已回收 {} / {}", g.collected, g.level().pipe.target)
    };
    for mut t in &mut q {
        if t.0 != msg {
            t.0 = msg.clone();
        }
    }
}
