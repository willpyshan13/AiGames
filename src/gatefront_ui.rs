//! Real-3D Bevy `bevy_pbr` renderer, procedural PBR textures, touch/mouse/keyboard input,
//! and v2 dark-navy & gold HUD for 「枪火兵团 · 机甲前线」 (Gatefront Offline).

use super::*;
use crate::gatefront_game::{
    format_comma, stage_name, BossLaserPhase, EnemyKind, GatefrontGame, GatefrontPlayMode,
    GatefrontScreen, GatefrontWeapon, UpgradeKind, BOSS_Z, SQUAD_Z,
};
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::render::render_asset::RenderAssetUsages;
use std::f32::consts::PI;

const DESIGN_W: f32 = 1568.0;
const DESIGN_H: f32 = 720.0;

// Dark-navy & gold v2 palette
const NAVY_GLASS: Color = Color::srgba(0.031, 0.071, 0.149, 0.86);
const NAVY_DEEP: Color = Color::srgba(0.024, 0.055, 0.125, 0.92);
const NAVY_ROW: Color = Color::srgba(0.047, 0.102, 0.204, 0.88);
const GOLD: Color = Color::srgb(0.984, 0.749, 0.141);
const GOLD_BRIGHT: Color = Color::srgb(1.0, 0.941, 0.541);
const GOLD_BTN: Color = Color::srgb(0.961, 0.620, 0.043);
const GOLD_INK: Color = Color::srgb(0.11, 0.05, 0.01);
const CYAN: Color = Color::srgb(0.220, 0.855, 1.0);
const CYAN_SOFT: Color = Color::srgb(0.74, 0.96, 1.0);
const EMERALD: Color = Color::srgb(0.20, 0.93, 0.58);
const CRIMSON: Color = Color::srgb(0.957, 0.247, 0.290);
const VIOLET: Color = Color::srgb(0.753, 0.518, 0.988);
const WHITE_SOFT: Color = Color::srgb(0.88, 0.94, 0.99);
const MUTED_BLUE: Color = Color::srgb(0.62, 0.74, 0.88);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GatefrontAction {
    BackToLibrary,
    BackToHangar,
    SetPlayMode(GatefrontPlayMode),
    ChangeStage(i32),
    SelectWeapon(GatefrontWeapon),
    SwapWeapon,
    Upgrade(UpgradeKind),
    StartRun,
    TogglePause,
    TriggerAirstrike,
    PickCard(usize),
    RefreshCards,
    NextStage,
}

pub(super) fn apply_gatefront_action(s: &mut Session, action: GatefrontAction) {
    match action {
        GatefrontAction::BackToLibrary => {
            s.library_open = true;
            s.gatefront.paused = false;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        GatefrontAction::BackToHangar => s.gatefront.open_hangar(),
        GatefrontAction::SetPlayMode(m) => s.gatefront.set_play_mode(m),
        GatefrontAction::ChangeStage(d) => s.gatefront.change_stage(d),
        GatefrontAction::SelectWeapon(w) => s.gatefront.select_weapon(w),
        GatefrontAction::SwapWeapon => s.gatefront.swap_weapon(),
        GatefrontAction::Upgrade(k) => s.gatefront.upgrade(k),
        GatefrontAction::StartRun => s.gatefront.start_run(),
        GatefrontAction::TogglePause => s.gatefront.toggle_pause(),
        GatefrontAction::TriggerAirstrike => {
            s.gatefront.trigger_airstrike();
        }
        GatefrontAction::PickCard(idx) => {
            s.gatefront.pick_card(idx);
        }
        GatefrontAction::RefreshCards => {
            s.gatefront.refresh_cards();
        }
        GatefrontAction::NextStage => {
            s.gatefront.change_stage(1);
            s.gatefront.start_run();
        }
    }
    if s.gatefront.take_save_dirty() {
        s.persist_gatefront();
    }
    if s.gatefront.take_ui_rebuild() {
        s.ui_dirty = true;
    }
}

#[derive(Component)]
pub(super) struct Gatefront3d;

#[derive(Component)]
pub(super) struct GatefrontDyn;

// HUD marker components for zero-rebuild 60 FPS dynamic updates
#[derive(Component)]
pub(super) struct GfHudDistText;
#[derive(Component)]
pub(super) struct GfHudDistFill;
#[derive(Component)]
pub(super) struct GfHudSquadText;
#[derive(Component)]
pub(super) struct GfHudScoreText;
#[derive(Component)]
pub(super) struct GfHudLeftBreach;
#[derive(Component)]
pub(super) struct GfHudRightBreach;
#[derive(Component)]
pub(super) struct GfHudCombo;
#[derive(Component)]
pub(super) struct GfHudOverdrive;
#[derive(Component)]
pub(super) struct GfHudAirstrikeBtn;
#[derive(Component)]
pub(super) struct GfHudAirstrikeSub;
#[derive(Component)]
pub(super) struct GfHudAirstrikeRing;
#[derive(Component)]
pub(super) struct GfHudBossHpFill;
#[derive(Component)]
pub(super) struct GfHudBossHpText;
#[derive(Component)]
pub(super) struct GfHudBossBanner;
#[derive(Component)]
pub(super) struct GfHudBossBannerText;
#[derive(Component)]
pub(super) struct GfHudTurretTag;
#[derive(Component)]
pub(super) struct GfHudCoreReticle;
#[derive(Component)]
pub(super) struct GfHudGateOverlay(usize); // 0 = left, 1 = right
#[derive(Component)]
pub(super) struct GfHudGateTitle(usize);
#[derive(Component)]
pub(super) struct GfHudGateSub(usize);
#[derive(Component)]
pub(super) struct GfHudGateBar(usize);
#[derive(Component)]
pub(super) struct GfHudGateBarFill(usize);

#[derive(Resource, Default)]
pub(super) struct GatefrontPointer {
    pub dragging: bool,
    pub active_touch: Option<u64>,
    pub last_x: f32,
}

#[derive(Resource, Default)]
pub(super) struct GatefrontSceneState {
    pub env_active: bool,
    pub env_boss_mood: bool,
}

#[derive(Resource)]
pub(super) struct GatefrontAssets {
    cube: Handle<Mesh>,
    sphere: Handle<Mesh>,
    cyl: Handle<Mesh>,
    cone: Handle<Mesh>,
    torus: Handle<Mesh>,
    plane: Handle<Mesh>,
    ring_flat: Handle<Mesh>,

    asphalt_mat: Handle<StandardMaterial>,
    ocean_mat: Handle<StandardMaterial>,
    sky_battle_mat: Handle<StandardMaterial>,
    sky_boss_mat: Handle<StandardMaterial>,
    curb_mat: Handle<StandardMaterial>,
    rail_gold_mat: Handle<StandardMaterial>,
    led_cyan_mat: Handle<StandardMaterial>,
    led_amber_mat: Handle<StandardMaterial>,
    rail_laser_mat: Handle<StandardMaterial>,
    lane_glow_red: Handle<StandardMaterial>,

    armor_blue: Handle<StandardMaterial>,
    armor_gold: Handle<StandardMaterial>,
    armor_dark: Handle<StandardMaterial>,
    cape_red: Handle<StandardMaterial>,
    visor_cyan: Handle<StandardMaterial>,
    thruster_cyan: Handle<StandardMaterial>,
    bolt_cyan: Handle<StandardMaterial>,
    bolt_gold: Handle<StandardMaterial>,
    muzzle_glow: Handle<StandardMaterial>,

    enemy_metal: Handle<StandardMaterial>,
    enemy_red: Handle<StandardMaterial>,
    enemy_flash: Handle<StandardMaterial>,
    boss_gunmetal: Handle<StandardMaterial>,
    boss_crimson: Handle<StandardMaterial>,
    boss_cannon_glow: Handle<StandardMaterial>,
    boss_core_cyan: Handle<StandardMaterial>,
    boss_dead: Handle<StandardMaterial>,

    gate_frame: Handle<StandardMaterial>,
    gate_blue_panel: Handle<StandardMaterial>,
    gate_red_panel: Handle<StandardMaterial>,
    gate_green_panel: Handle<StandardMaterial>,

    hazard_ring_mat: Handle<StandardMaterial>,
    explosion_core_mat: Handle<StandardMaterial>,
    explosion_ring_mat: Handle<StandardMaterial>,
    explosion_green_mat: Handle<StandardMaterial>,
    shadow_disc_mat: Handle<StandardMaterial>,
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
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    })
}

fn hash2(x: u32, y: u32) -> f32 {
    let mut n = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}

fn smooth_noise(x: f32, y: f32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - x.floor();
    let fy = y - y.floor();
    let u = fx * fx * (3.0 - 2.0 * fx);
    let v = fy * fy * (3.0 - 2.0 * fy);
    let a = hash2(ix as u32, iy as u32);
    let b = hash2((ix + 1) as u32, iy as u32);
    let c = hash2(ix as u32, (iy + 1) as u32);
    let d = hash2((ix + 1) as u32, (iy + 1) as u32);
    let ab = a + (b - a) * u;
    let cd = c + (d - c) * u;
    ab + (cd - ab) * v
}

fn build_wet_asphalt_image() -> Image {
    let w = 256u32;
    let h = 256u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let grain = smooth_noise(x as f32 * 0.24, y as f32 * 0.24);
            let fine = hash2(x, y) * 0.10;
            let puddle = smooth_noise(x as f32 * 0.05 + 4.1, y as f32 * 0.05 + 1.9);
            let wet = ((puddle - 0.50) * 4.8).clamp(0.0, 1.0);
            // Damp slate-charcoal asphalt with subtle cyan-blue sky reflections in puddles
            let mut r = 0.18 + grain * 0.06 + fine - wet * 0.04;
            let mut g = 0.20 + grain * 0.06 + fine + wet * 0.04;
            let mut b = 0.24 + grain * 0.07 + fine + wet * 0.12;

            // Side shoulder solid wear lines
            if (u - 0.06).abs() < 0.009 || (u - 0.94).abs() < 0.009 {
                r = 0.72;
                g = 0.68;
                b = 0.56;
            }
            // Crisp dashed center & lane markings per 16m tiled segment
            let dash = (v * 2.0).fract() < 0.44;
            if dash && ((u - 0.5).abs() < 0.007 || (u - 0.27).abs() < 0.005 || (u - 0.73).abs() < 0.005)
            {
                r = 0.80;
                g = 0.84;
                b = 0.88;
            }
            // Slight curb shadow vignette
            let edge = (u * (1.0 - u) * 4.0).powf(0.32).clamp(0.48, 1.0);
            let i = ((y * w + x) * 4) as usize;
            data[i] = (r * edge * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 1] = (g * edge * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 2] = (b * edge * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 3] = 255;
        }
    }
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
    img.sampler = linear_sampler(true);
    img
}

fn build_ocean_image() -> Image {
    let w = 256u32;
    let h = 256u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let n1 = smooth_noise(x as f32 * 0.08, y as f32 * 0.22);
            let n2 = smooth_noise(x as f32 * 0.19 + 12.0, y as f32 * 0.45 + 3.0);
            let wave = (n1 * 0.6 + n2 * 0.4).clamp(0.0, 1.0);
            let foam = ((wave - 0.72) * 4.5).clamp(0.0, 1.0);
            let r = 0.09 + wave * 0.09 + foam * 0.42;
            let g = 0.24 + wave * 0.18 + foam * 0.44;
            let b = 0.34 + wave * 0.20 + foam * 0.36;
            let i = ((y * w + x) * 4) as usize;
            data[i] = (r * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 1] = (g * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 2] = (b * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 3] = 255;
        }
    }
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
    img.sampler = linear_sampler(true);
    img
}

fn build_sky_image(boss_mood: bool) -> Image {
    let w = 1024u32;
    let h = 512u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32; // 0 = top, 1 = bottom
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            let cloud = smooth_noise(u * 8.0 + 1.5, v * 11.0 + 2.3) * 0.55
                + smooth_noise(u * 18.0 + 5.1, v * 24.0 + 0.9) * 0.30
                + smooth_noise(u * 38.0, v * 46.0) * 0.15;
            let streak = (smooth_noise(u * 5.0 + 2.0, v * 28.0) - 0.48).max(0.0);
            let (mut r, mut g, mut b) = if boss_mood {
                // Fiery golden-crimson apocalyptic sunset matching boss-v2
                let sun_dist = ((u - 0.80).powi(2) * 2.1 + (v - 0.56).powi(2) * 4.8).sqrt();
                let sun = (1.0 - sun_dist).clamp(0.0, 1.0).powf(1.8);
                let top = (0.24, 0.12, 0.22);
                let mid = (0.76, 0.27, 0.21);
                let hor = (0.99, 0.58, 0.24);
                let (br, bg, bb) = if v < 0.45 {
                    let t = v / 0.45;
                    (top.0 + (mid.0 - top.0) * t, top.1 + (mid.1 - top.1) * t, top.2 + (mid.2 - top.2) * t)
                } else {
                    let t = ((v - 0.45) / 0.35).clamp(0.0, 1.0);
                    (mid.0 + (hor.0 - mid.0) * t, mid.1 + (hor.1 - mid.1) * t, mid.2 + (hor.2 - mid.2) * t)
                };
                let c_mix = (cloud - 0.42).clamp(0.0, 0.6) * 0.52 + streak * 0.36;
                (
                    br + c_mix * 0.34 + sun * 0.42,
                    bg + c_mix * 0.15 + sun * 0.36,
                    bb + c_mix * 0.08 + sun * 0.12,
                )
            } else {
                // Moody golden-blue twilight coastal sky matching battle-v2
                let sun_dist = ((u - 0.82).powi(2) * 2.3 + (v - 0.58).powi(2) * 5.2).sqrt();
                let sun = (1.0 - sun_dist).clamp(0.0, 1.0).powf(1.9);
                let top = (0.16, 0.30, 0.46);
                let mid = (0.48, 0.56, 0.62);
                let hor = (0.94, 0.80, 0.56);
                let (br, bg, bb) = if v < 0.42 {
                    let t = v / 0.42;
                    (top.0 + (mid.0 - top.0) * t, top.1 + (mid.1 - top.1) * t, top.2 + (mid.2 - top.2) * t)
                } else {
                    let t = ((v - 0.42) / 0.36).clamp(0.0, 1.0);
                    (mid.0 + (hor.0 - mid.0) * t, mid.1 + (hor.1 - mid.1) * t, mid.2 + (hor.2 - mid.2) * t)
                };
                let c_mix = (cloud - 0.44).clamp(0.0, 0.6) * 0.40 + streak * 0.25;
                (
                    br + c_mix * 0.34 + sun * 0.30,
                    bg + c_mix * 0.28 + sun * 0.26,
                    bb + c_mix * 0.18 + sun * 0.10,
                )
            };

            // Distant sea below horizon line (v > 0.69)
            if v > 0.69 {
                let st = ((v - 0.69) / 0.31).clamp(0.0, 1.0);
                if boss_mood {
                    r = 0.24 - st * 0.10 + (cloud - 0.5) * 0.08;
                    g = 0.16 - st * 0.06 + (cloud - 0.5) * 0.04;
                    b = 0.22 - st * 0.06 + (cloud - 0.5) * 0.05;
                } else {
                    r = 0.14 - st * 0.04;
                    g = 0.34 - st * 0.08;
                    b = 0.44 - st * 0.08;
                }
            }
            // Continuous smooth trigonometric coastal ridge silhouette (zero stair-stepping!)
            let ridge = 0.042 * (u * PI * 3.2 + 0.5).sin().powi(2)
                + 0.024 * (u * PI * 7.5 + 1.4).sin().abs()
                + 0.011 * (u * PI * 15.0 + 0.8).sin();
            let center_gap = (1.0 - ((u - 0.5) * 3.4).abs().clamp(0.0, 1.0)).powi(2);
            let mtn_top = 0.695 - ridge * (1.0 - center_gap * 0.88);
            if v > mtn_top && v <= 0.70 {
                let mist = ((0.70 - v) * 8.0).clamp(0.0, 0.28);
                r = r * (0.42 + mist * 0.3);
                g = g * (0.44 + mist * 0.3);
                b = b * (0.54 + mist * 0.25);
            }
            let i = ((y * w + x) * 4) as usize;
            data[i] = (r * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 1] = (g * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 2] = (b * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 3] = 255;
        }
    }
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
    img.sampler = linear_sampler(false);
    img
}

fn build_gate_energy_image(col: [f32; 3]) -> Image {
    let w = 128u32;
    let h = 128u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            let border = (u < 0.065 || u > 0.935 || v < 0.075 || v > 0.925) as i32 as f32;
            let inner = (u < 0.13 || u > 0.87 || v < 0.14 || v > 0.86) as i32 as f32;
            let scan = ((y % 8) == 0) as i32 as f32 * 0.18;
            let hex = ((x + y) % 16 == 0 || (x as i32 - y as i32).rem_euclid(16) == 0) as i32 as f32 * 0.10;
            let edge_glow = (1.0 - (u * (1.0 - u) * 4.0).powf(0.45)).clamp(0.0, 1.0);
            let alpha = (0.28 + edge_glow * 0.34 + inner * 0.22 + border * 0.65 + scan * 0.25 + hex * 0.20)
                .clamp(0.0, 0.94);
            let bright = 0.85 + border * 0.55 + inner * 0.20 + scan * 0.35;
            let i = ((y * w + x) * 4) as usize;
            data[i] = (col[0] * bright * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 1] = (col[1] * bright * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 2] = (col[2] * bright * 255.0).clamp(0.0, 255.0) as u8;
            data[i + 3] = (alpha * 255.0).clamp(0.0, 255.0) as u8;
        }
    }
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
    img.sampler = linear_sampler(false);
    img
}

pub(super) fn setup_gatefront_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let asphalt_tex = images.add(build_wet_asphalt_image());
    let ocean_tex = images.add(build_ocean_image());
    let sky_battle_tex = images.add(build_sky_image(false));
    let sky_boss_tex = images.add(build_sky_image(true));
    let gate_blue_tex = images.add(build_gate_energy_image([0.22, 0.84, 1.0]));
    let gate_red_tex = images.add(build_gate_energy_image([1.0, 0.26, 0.30]));
    let gate_green_tex = images.add(build_gate_energy_image([0.18, 0.96, 0.56]));

    let assets = GatefrontAssets {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        sphere: meshes.add(Sphere::new(0.5)),
        cyl: meshes.add(Cylinder::new(0.5, 1.0)),
        cone: meshes.add(Cone::new(0.5, 1.0)),
        torus: meshes.add(Torus::new(0.42, 0.08)),
        plane: meshes.add(Plane3d::default().mesh().size(1.0, 1.0)),
        ring_flat: meshes.add(Annulus::new(0.82, 1.0)),

        asphalt_mat: materials.add(StandardMaterial {
            base_color_texture: Some(asphalt_tex),
            metallic: 0.28,
            perceptual_roughness: 0.34,
            reflectance: 0.62,
            ..default()
        }),
        ocean_mat: materials.add(StandardMaterial {
            base_color_texture: Some(ocean_tex),
            metallic: 0.35,
            perceptual_roughness: 0.28,
            ..default()
        }),
        sky_battle_mat: materials.add(StandardMaterial {
            base_color_texture: Some(sky_battle_tex),
            unlit: true,
            ..default()
        }),
        sky_boss_mat: materials.add(StandardMaterial {
            base_color_texture: Some(sky_boss_tex),
            unlit: true,
            ..default()
        }),
        curb_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.35, 0.39),
            metallic: 0.42,
            perceptual_roughness: 0.55,
            ..default()
        }),
        rail_gold_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.66, 0.53, 0.25),
            metallic: 0.72,
            perceptual_roughness: 0.34,
            ..default()
        }),
        led_cyan_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.94, 1.0),
            emissive: LinearRgba::rgb(0.4, 2.8, 4.2),
            unlit: true,
            ..default()
        }),
        led_amber_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.72, 0.28),
            emissive: LinearRgba::rgb(3.6, 1.8, 0.25),
            unlit: true,
            ..default()
        }),
        rail_laser_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.24, 0.24, 0.88),
            emissive: LinearRgba::rgb(4.6, 0.35, 0.28),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        lane_glow_red: materials.add(StandardMaterial {
            base_color: Color::srgba(0.98, 0.16, 0.18, 0.24),
            emissive: LinearRgba::rgb(2.4, 0.20, 0.16),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),

        armor_blue: materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.38, 0.78),
            metallic: 0.74,
            perceptual_roughness: 0.26,
            ..default()
        }),
        armor_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.75, 0.24),
            metallic: 0.86,
            perceptual_roughness: 0.20,
            ..default()
        }),
        armor_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.18, 0.24),
            metallic: 0.68,
            perceptual_roughness: 0.42,
            ..default()
        }),
        cape_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.80, 0.14, 0.18),
            emissive: LinearRgba::rgb(0.18, 0.02, 0.02),
            perceptual_roughness: 0.66,
            ..default()
        }),
        visor_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.6, 0.96, 1.0),
            emissive: LinearRgba::rgb(0.6, 3.6, 5.2),
            unlit: true,
            ..default()
        }),
        thruster_cyan: materials.add(StandardMaterial {
            base_color: Color::srgba(0.45, 0.92, 1.0, 0.92),
            emissive: LinearRgba::rgb(0.5, 3.8, 5.8),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        bolt_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.75, 0.97, 1.0),
            emissive: LinearRgba::rgb(0.8, 4.4, 6.4),
            unlit: true,
            ..default()
        }),
        bolt_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.92, 0.55),
            emissive: LinearRgba::rgb(5.2, 3.6, 0.5),
            unlit: true,
            ..default()
        }),
        muzzle_glow: materials.add(StandardMaterial {
            base_color: Color::srgba(0.75, 0.97, 1.0, 0.85),
            emissive: LinearRgba::rgb(1.2, 4.6, 6.5),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),

        enemy_metal: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.24, 0.29),
            metallic: 0.78,
            perceptual_roughness: 0.34,
            ..default()
        }),
        enemy_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.16, 0.18),
            metallic: 0.55,
            perceptual_roughness: 0.32,
            emissive: LinearRgba::rgb(0.65, 0.08, 0.06),
            ..default()
        }),
        enemy_flash: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: LinearRgba::rgb(4.5, 3.8, 2.8),
            unlit: true,
            ..default()
        }),
        boss_gunmetal: materials.add(StandardMaterial {
            base_color: Color::srgb(0.21, 0.23, 0.28),
            metallic: 0.82,
            perceptual_roughness: 0.32,
            ..default()
        }),
        boss_crimson: materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.14, 0.16),
            metallic: 0.62,
            perceptual_roughness: 0.30,
            ..default()
        }),
        boss_cannon_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.56, 0.14),
            emissive: LinearRgba::rgb(5.2, 1.9, 0.22),
            unlit: true,
            ..default()
        }),
        boss_core_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.72, 0.98, 1.0),
            emissive: LinearRgba::rgb(0.9, 4.8, 6.8),
            unlit: true,
            ..default()
        }),
        boss_dead: materials.add(StandardMaterial {
            base_color: Color::srgb(0.11, 0.11, 0.13),
            metallic: 0.4,
            perceptual_roughness: 0.85,
            ..default()
        }),

        gate_frame: materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.66, 0.72),
            metallic: 0.72,
            perceptual_roughness: 0.32,
            ..default()
        }),
        gate_blue_panel: materials.add(StandardMaterial {
            base_color_texture: Some(gate_blue_tex),
            emissive: LinearRgba::rgb(0.18, 1.65, 2.55),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        gate_red_panel: materials.add(StandardMaterial {
            base_color_texture: Some(gate_red_tex),
            emissive: LinearRgba::rgb(2.65, 0.34, 0.28),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        gate_green_panel: materials.add(StandardMaterial {
            base_color_texture: Some(gate_green_tex),
            emissive: LinearRgba::rgb(0.24, 2.60, 1.15),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),

        hazard_ring_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.28, 0.24, 0.84),
            emissive: LinearRgba::rgb(3.6, 0.36, 0.20),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        explosion_core_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.82, 0.36, 0.94),
            emissive: LinearRgba::rgb(5.8, 3.0, 0.45),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        explosion_ring_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.78, 0.32, 0.85),
            emissive: LinearRgba::rgb(4.6, 2.2, 0.35),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        explosion_green_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.32, 1.0, 0.56, 0.92),
            emissive: LinearRgba::rgb(0.55, 4.4, 1.65),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        shadow_disc_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.02, 0.04, 0.08, 0.45),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
    };

    commands.insert_resource(assets);
    commands.init_resource::<GatefrontPointer>();
    commands.init_resource::<GatefrontSceneState>();
}

pub(super) fn update_gatefront_camera(
    gf: &GatefrontGame,
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
    commands: &mut Commands,
    cam_entity: Entity,
) {
    let boss_mood = matches!(gf.screen, GatefrontScreen::Boss | GatefrontScreen::Cards);
    camera.viewport = None;
    camera.clear_color = ClearColorConfig::Custom(if boss_mood {
        Color::srgb(0.32, 0.14, 0.18)
    } else {
        Color::srgb(0.24, 0.36, 0.46)
    });
    ambient.color = if boss_mood {
        Color::srgb(1.0, 0.72, 0.58)
    } else {
        Color::srgb(0.86, 0.92, 1.0)
    };
    ambient.brightness = if boss_mood { 620.0 } else { 780.0 };

    let fov_deg = match gf.screen {
        GatefrontScreen::Hangar => 48.0,
        GatefrontScreen::Boss | GatefrontScreen::Cards => 50.0,
        _ => 48.0,
    };
    *projection = Projection::Perspective(PerspectiveProjection {
        fov: fov_deg * PI / 180.0,
        near: 0.2,
        far: 240.0,
        ..default()
    });
    commands.entity(cam_entity).insert(DistanceFog {
        color: if boss_mood {
            Color::srgb(0.56, 0.28, 0.22)
        } else {
            Color::srgb(0.58, 0.64, 0.68)
        },
        falloff: FogFalloff::Linear {
            start: 42.0,
            end: 138.0,
        },
        ..default()
    });

    let shake = if gf.screen_shake > 0.01 {
        Vec3::new(
            (gf.run_time * 47.0).sin() * gf.screen_shake * 0.22,
            (gf.run_time * 61.0).cos() * gf.screen_shake * 0.16,
            0.0,
        )
    } else {
        Vec3::ZERO
    };

    *transform = match gf.screen {
        GatefrontScreen::Hangar => {
            // Pull back so the full 8-trooper Blue Falcon squad, capes, thrusters & drones
            // stand cleanly in the left showcase space above the bottom weapon pills.
            Transform::from_xyz(3.15, 5.5, 16.9).looking_at(Vec3::new(3.05, 1.85, -3.2), Vec3::Y)
        }
        GatefrontScreen::Boss | GatefrontScreen::Cards => {
            Transform::from_xyz(0.0 + shake.x, 5.65 + shake.y, 17.6)
                .looking_at(Vec3::new(0.0, 2.85, -10.5), Vec3::Y)
        }
        _ => {
            let cx = gf.squad_x * 0.22;
            Transform::from_xyz(cx + shake.x, 6.45 + shake.y, 17.6)
                .looking_at(Vec3::new(gf.squad_x * 0.10, 1.85, -10.5), Vec3::Y)
        }
    };
}

pub(super) fn gatefront_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut pointer: ResMut<GatefrontPointer>,
    mut s: ResMut<Session>,
) {
    if s.library_open || s.help_open || s.mode != GameMode::Gatefront {
        pointer.dragging = false;
        pointer.active_touch = None;
        return;
    }
    let dt = time.delta_secs();
    if keys.just_pressed(KeyCode::KeyP) || keys.just_pressed(KeyCode::Escape) {
        s.gatefront.toggle_pause();
        if s.gatefront.take_ui_rebuild() {
            s.ui_dirty = true;
        }
        return;
    }
    if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyE) {
        s.gatefront.trigger_airstrike();
    }
    if keys.just_pressed(KeyCode::KeyQ) || keys.just_pressed(KeyCode::Tab) {
        s.gatefront.swap_weapon();
        if s.gatefront.take_ui_rebuild() {
            s.ui_dirty = true;
        }
    }

    if !matches!(s.gatefront.screen, GatefrontScreen::Battle | GatefrontScreen::Boss)
        || s.gatefront.paused
    {
        return;
    }

    let mut dir = 0.0;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        dir -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        dir += 1.0;
    }
    if dir != 0.0 {
        s.gatefront.steer(dir, dt);
        return;
    }

    let Ok(window) = windows.single() else {
        return;
    };
    let w = window.width().max(1.0);
    let h = window.height().max(1.0);

    // Touch drag
    if let Some(tid) = pointer.active_touch {
        if let Some(t) = touches.get_pressed(tid) {
            let p = t.position();
            let dx = (p.x - pointer.last_x) / w * 11.5;
            pointer.last_x = p.x;
            let next = s.gatefront.squad_x + dx;
            s.gatefront.set_squad_target_x(next, dt);
            return;
        } else {
            pointer.active_touch = None;
            pointer.dragging = false;
        }
    }
    for t in touches.iter_just_pressed() {
        let p = t.position();
        // Avoid hijacking top bar or right airstrike corner
        if p.y > h * 0.14 && !(p.x > w * 0.84 && p.y > h * 0.68) {
            pointer.active_touch = Some(t.id());
            pointer.last_x = p.x;
            pointer.dragging = true;
            break;
        }
    }
    if pointer.active_touch.is_some() {
        return;
    }

    // Mouse drag
    if mouse.just_pressed(MouseButton::Left) {
        if let Some(p) = window.cursor_position() {
            if p.y > h * 0.14 && !(p.x > w * 0.84 && p.y > h * 0.68) {
                pointer.dragging = true;
                pointer.last_x = p.x;
            }
        }
    } else if mouse.pressed(MouseButton::Left) && pointer.dragging {
        if let Some(p) = window.cursor_position() {
            let dx = (p.x - pointer.last_x) / w * 11.5;
            pointer.last_x = p.x;
            let next = s.gatefront.squad_x + dx;
            s.gatefront.set_squad_target_x(next, dt);
        }
    } else {
        pointer.dragging = false;
    }
}

pub(super) fn sync_gatefront_3d(
    mut commands: Commands,
    s: Res<Session>,
    assets: Option<Res<GatefrontAssets>>,
    mut state: ResMut<GatefrontSceneState>,
    env_q: Query<Entity, With<Gatefront3d>>,
    dyn_q: Query<Entity, With<GatefrontDyn>>,
) {
    let Some(assets) = assets else {
        return;
    };
    let active = s.mode == GameMode::Gatefront && !s.library_open;
    if !active {
        if state.env_active {
            for e in &env_q {
                commands.entity(e).despawn();
            }
            for e in &dyn_q {
                commands.entity(e).despawn();
            }
            state.env_active = false;
        }
        return;
    }

    let gf = &s.gatefront;
    let boss_mood = matches!(gf.screen, GatefrontScreen::Boss | GatefrontScreen::Cards);

    if !state.env_active || state.env_boss_mood != boss_mood {
        for e in &env_q {
            commands.entity(e).despawn();
        }
        spawn_bridge_env(&mut commands, &assets, boss_mood);
        state.env_active = true;
        state.env_boss_mood = boss_mood;
    }

    for e in &dyn_q {
        commands.entity(e).despawn();
    }

    spawn_dynamic_entities(&mut commands, &assets, gf, boss_mood);
}

fn spawn_bridge_env(commands: &mut Commands, a: &GatefrontAssets, boss_mood: bool) {
    // Sunset / twilight key directional light
    commands.spawn((
        Gatefront3d,
        DirectionalLight {
            color: if boss_mood {
                Color::srgb(1.0, 0.62, 0.36)
            } else {
                Color::srgb(1.0, 0.86, 0.66)
            },
            illuminance: if boss_mood { 13_500.0 } else { 15_500.0 },
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(14.0, 12.0, -8.0).looking_at(Vec3::new(0.0, 0.0, -4.0), Vec3::Y),
    ));

    // Cool cyan rim light from opposite side for crisp cobalt mecha specular edges
    commands.spawn((
        Gatefront3d,
        DirectionalLight {
            color: Color::srgb(0.45, 0.82, 1.0),
            illuminance: 4_800.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(-16.0, 10.0, 14.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));

    // Large twilight sky backdrop wall behind the suspension bridge horizon
    commands.spawn((
        Gatefront3d,
        Mesh3d(a.plane.clone()),
        MeshMaterial3d(if boss_mood {
            a.sky_boss_mat.clone()
        } else {
            a.sky_battle_mat.clone()
        }),
        Transform::from_xyz(0.0, 18.0, -78.0)
            .with_rotation(Quat::from_rotation_x(PI * 0.5))
            .with_scale(Vec3::new(190.0, 1.0, 96.0)),
    ));

    // Stormy ocean surfaces flanking left & right
    for side in [-1.0_f32, 1.0] {
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.plane.clone()),
            MeshMaterial3d(a.ocean_mat.clone()),
            Transform::from_xyz(side * 42.0, -4.2, -26.0).with_scale(Vec3::new(72.0, 1.0, 120.0)),
        ));
    }

    // 6 tiled damp glossy asphalt bridge segments for razor-sharp dashes & tarmac detail
    for seg_z in [8.0_f32, -8.0, -24.0, -40.0, -56.0, -72.0] {
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.plane.clone()),
            MeshMaterial3d(a.asphalt_mat.clone()),
            Transform::from_xyz(0.0, 0.0, seg_z).with_scale(Vec3::new(11.6, 1.0, 16.05)),
        ));
    }

    // Left & right raised concrete/steel curbs, guardrails, and recessed cyan/amber LED strips
    let led_mat = if boss_mood {
        a.led_amber_mat.clone()
    } else {
        a.led_cyan_mat.clone()
    };
    for side in [-1.0_f32, 1.0] {
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.curb_mat.clone()),
            Transform::from_xyz(side * 6.25, 0.45, -24.0).with_scale(Vec3::new(0.9, 0.9, 96.0)),
        ));
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.armor_dark.clone()),
            Transform::from_xyz(side * 6.62, 1.38, -24.0).with_scale(Vec3::new(0.18, 0.16, 96.0)),
        ));
        // Recessed LED segments along curb
        for k in 0..14 {
            let z = 10.0 - k as f32 * 5.8;
            commands.spawn((
                Gatefront3d,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(led_mat.clone()),
                Transform::from_xyz(side * 5.79, 0.50, z).with_scale(Vec3::new(0.08, 0.16, 2.8)),
            ));
            // Rail posts
            commands.spawn((
                Gatefront3d,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(side * 6.60, 1.02, z).with_scale(Vec3::new(0.16, 0.84, 0.16)),
            ));
        }
        // Main diagonal suspension cables dropping from bridge towers
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.cyl.clone()),
            MeshMaterial3d(a.rail_gold_mat.clone()),
            Transform::from_xyz(side * 7.6, 8.6, -12.0)
                .with_rotation(Quat::from_rotation_x(1.18))
                .with_scale(Vec3::new(0.24, 42.0, 0.24)),
        ));
        // Vertical suspender rods
        for k in 0..10 {
            let z = 8.0 - k as f32 * 4.4;
            let h = (6.0 + (z + 28.0).abs() * 0.25).min(18.0);
            commands.spawn((
                Gatefront3d,
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.rail_gold_mat.clone()),
                Transform::from_xyz(side * 7.3, h * 0.5, z).with_scale(Vec3::new(0.08, h, 0.08)),
            ));
        }
    }

    // Two monumental golden-steel suspension bridge towers with arch crossbeams
    for tz in [-26.0_f32, -52.0] {
        for side in [-1.0_f32, 1.0] {
            commands.spawn((
                Gatefront3d,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.rail_gold_mat.clone()),
                Transform::from_xyz(side * 7.3, 12.0, tz).with_scale(Vec3::new(1.5, 25.0, 1.8)),
            ));
        }
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.rail_gold_mat.clone()),
            Transform::from_xyz(0.0, 18.8, tz).with_scale(Vec3::new(16.0, 1.6, 1.6)),
        ));
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.rail_gold_mat.clone()),
            Transform::from_xyz(0.0, 13.8, tz).with_scale(Vec3::new(14.8, 1.0, 1.1)),
        ));
        // Curved arch look built with angled steel struts
        for side in [-1.0_f32, 1.0] {
            commands.spawn((
                Gatefront3d,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.rail_gold_mat.clone()),
                Transform::from_xyz(side * 4.4, 15.8, tz)
                    .with_rotation(Quat::from_rotation_z(-side * 0.42))
                    .with_scale(Vec3::new(6.6, 0.9, 1.1)),
            ));
        }
    }

    // Central railway tracks (glowing crimson in Boss mode!)
    if boss_mood {
        for side in [-1.0_f32, 1.0] {
            commands.spawn((
                Gatefront3d,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(side * 0.95, 0.04, -4.0).with_scale(Vec3::new(0.22, 0.08, 38.0)),
            ));
            commands.spawn((
                Gatefront3d,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.rail_laser_mat.clone()),
                Transform::from_xyz(side * 1.18, 0.05, -4.0).with_scale(Vec3::new(0.18, 0.05, 38.0)),
            ));
        }
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.plane.clone()),
            MeshMaterial3d(a.lane_glow_red.clone()),
            Transform::from_xyz(0.0, 0.03, -4.0).with_scale(Vec3::new(2.3, 1.0, 38.0)),
        ));
    }
}

fn spawn_dynamic_entities(
    commands: &mut Commands,
    a: &GatefrontAssets,
    gf: &GatefrontGame,
    boss_mood: bool,
) {
    let bank = (-gf.squad_vx * 0.025).clamp(-0.16, 0.16);
    let visible_troopers = match gf.screen {
        GatefrontScreen::Hangar => 8usize,
        GatefrontScreen::Boss | GatefrontScreen::Cards => 5usize,
        _ => (gf.squad_count as usize).clamp(3, 10),
    };

    // Glowing 3D ground launch-pad ring directly under the Hangar squad's boots
    if gf.screen == GatefrontScreen::Hangar {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.ring_flat.clone()),
            MeshMaterial3d(a.led_cyan_mat.clone()),
            Transform::from_xyz(0.0, 0.04, SQUAD_Z + 1.0)
                .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                .with_scale(Vec3::splat(3.65)),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.ring_flat.clone()),
            MeshMaterial3d(a.visor_cyan.clone()),
            Transform::from_xyz(0.0, 0.045, SQUAD_Z + 1.0)
                .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                .with_scale(Vec3::splat(2.75)),
        ));
    }

    // Chibi 3D Mecha Trooper Formation
    let slots: &[(f32, f32)] = &[
        (0.0, 0.0),
        (-1.15, 0.45),
        (1.15, 0.45),
        (-0.55, 1.35),
        (0.55, 1.35),
        (-1.95, 1.25),
        (1.95, 1.25),
        (-1.25, 2.25),
        (0.0, 2.35),
        (1.25, 2.25),
    ];
    for &(ox, oz) in slots.iter().take(visible_troopers) {
        let tx = gf.squad_x + ox * if boss_mood { 0.85 } else { 1.0 };
        let tz = SQUAD_Z + oz * if boss_mood { 0.82 } else { 0.95 };
        let bob = (gf.run_time * 9.0 + ox * 2.0 + oz).sin() * 0.04;
        spawn_trooper(commands, a, Vec3::new(tx, bob, tz), bank, gf.muzzle_flash > 0.2);
    }

    // Orbiting spherical blue-gold Shield Wingman Drones
    let drone_count = gf.wingman_drones.min(4) as usize;
    for i in 0..drone_count {
        let side = if i % 2 == 0 { -1.0_f32 } else { 1.0 };
        let rank = (i / 2) as f32;
        let dx = gf.squad_x + side * (2.45 + rank * 0.9);
        let dz = SQUAD_Z + 0.65 + rank * 1.1;
        let dy = 1.52 + (gf.run_time * 4.5 + i as f32).sin() * 0.12;
        spawn_wingman_drone(commands, a, Vec3::new(dx, dy, dz));
    }

    // Dual Holographic Gates
    for g in &gf.gates {
        spawn_gate_pair(commands, a, g);
    }

    // Advancing Spider Mechs & Heavy Mechs
    for e in &gf.enemies {
        spawn_enemy(commands, a, Vec3::new(e.x, 0.0, e.z), e.kind, e.flash_timer > 0.0);
    }

    // Red Ground Artillery Warning Rings
    for h in &gf.hazards {
        let pulse = 1.0 + (gf.run_time * 10.0).sin() * 0.05;
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.ring_flat.clone()),
            MeshMaterial3d(a.hazard_ring_mat.clone()),
            Transform::from_xyz(h.x, 0.05, h.z)
                .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                .with_scale(Vec3::splat(h.radius * pulse)),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.ring_flat.clone()),
            MeshMaterial3d(a.hazard_ring_mat.clone()),
            Transform::from_xyz(h.x, 0.06, h.z)
                .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                .with_scale(Vec3::splat(h.radius * 0.62 * pulse)),
        ));
    }

    // Towering Iron Crab Railway Boss 「巨蟹号」
    if let Some(boss) = gf.boss.as_ref() {
        spawn_iron_crab_boss(commands, a, boss);
    }

    // Blazing electric-cyan laser bolts (reserve gold for ChainArc bolts!)
    for b in &gf.bullets {
        let yaw = (-b.vx / b.vz.abs().max(1.0)).atan();
        let len = if boss_mood { 3.8 } else { 2.6 };
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cyl.clone()),
            MeshMaterial3d(if b.is_arc {
                a.bolt_gold.clone()
            } else {
                a.bolt_cyan.clone()
            }),
            Transform::from_xyz(b.x, b.y, b.z)
                .with_rotation(Quat::from_euler(EulerRot::YXZ, yaw, PI * 0.5, 0.0))
                .with_scale(Vec3::new(0.14, len, 0.14)),
        ));
    }

    // Multi-layered fiery Explosions & Shockwave Rings
    for fx in &gf.explosions {
        let t = (fx.age / fx.duration.max(0.01)).clamp(0.0, 1.0);
        let r = fx.max_radius * (0.35 + t * 0.72);
        let is_green_flip = fx.max_radius < 2.0 && fx.y > 1.5;
        if is_green_flip {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.explosion_green_mat.clone()),
                Transform::from_xyz(fx.x, fx.y, fx.z).with_scale(Vec3::splat(r * 0.9)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.torus.clone()),
                MeshMaterial3d(a.explosion_green_mat.clone()),
                Transform::from_xyz(fx.x, fx.y, fx.z)
                    .with_rotation(Quat::from_rotation_x(0.25))
                    .with_scale(Vec3::new(r * 1.9, r * 0.5, r * 1.9)),
            ));
        } else {
            // Bright white-gold core + 4 offset molten fireball lobes + outer ember puffs
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.explosion_core_mat.clone()),
                Transform::from_xyz(fx.x, fx.y, fx.z).with_scale(Vec3::splat(r * 0.72)),
            ));
            for (ox, oy, oz, sc, use_orange) in [
                (-0.48, 0.28, 0.12, 0.56, true),
                (0.52, 0.18, -0.08, 0.62, true),
                (0.14, -0.34, 0.22, 0.48, false),
                (-0.24, -0.22, -0.18, 0.46, true),
                (0.32, 0.58, -0.20, 0.42, true),
            ] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(if use_orange {
                        a.boss_cannon_glow.clone()
                    } else {
                        a.explosion_core_mat.clone()
                    }),
                    Transform::from_xyz(fx.x + ox * r, fx.y + oy * r, fx.z + oz * r)
                        .with_scale(Vec3::splat(r * sc)),
                ));
            }
            // Angled thin luminous shockwave ring
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.torus.clone()),
                MeshMaterial3d(a.explosion_ring_mat.clone()),
                Transform::from_xyz(fx.x, fx.y, fx.z)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.20, 0.0, -0.12))
                    .with_scale(Vec3::new(r * 2.25, r * 0.28, r * 2.25)),
            ));
            // Radial spark streaks shooting outward
            for ang in [0.4_f32, 1.15, 2.0, 2.85, 3.7, 4.55, 5.4] {
                let dx = ang.cos() * r * 0.92;
                let dy = ang.sin() * r * 0.78;
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cyl.clone()),
                    MeshMaterial3d(a.bolt_gold.clone()),
                    Transform::from_xyz(fx.x + dx, fx.y + dy, fx.z + 0.15)
                        .with_rotation(Quat::from_rotation_z(ang - PI * 0.5))
                        .with_scale(Vec3::new(0.09, r * 0.85, 0.09)),
                ));
            }
        }
    }
}

fn spawn_trooper(
    commands: &mut Commands,
    a: &GatefrontAssets,
    pos: Vec3,
    bank: f32,
    muzzle: bool,
) {
    let root_rot = Quat::from_rotation_z(bank);
    // Ground contact shadow
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.plane.clone()),
        MeshMaterial3d(a.shadow_disc_mat.clone()),
        Transform::from_xyz(pos.x, 0.02, pos.z).with_scale(Vec3::new(1.05, 1.0, 1.05)),
    ));
    // Legs
    for side in [-0.18_f32, 0.18] {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.armor_blue.clone()),
            Transform::from_xyz(pos.x + side, pos.y + 0.28, pos.z)
                .with_rotation(root_rot)
                .with_scale(Vec3::new(0.22, 0.52, 0.26)),
        ));
    }
    // Torso
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.armor_blue.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.78, pos.z)
            .with_rotation(root_rot)
            .with_scale(Vec3::new(0.60, 0.56, 0.44)),
    ));
    // Gold shoulder pauldrons
    for side in [-0.36_f32, 0.36] {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(a.armor_gold.clone()),
            Transform::from_xyz(pos.x + side, pos.y + 0.94, pos.z)
                .with_scale(Vec3::new(0.32, 0.26, 0.34)),
        ));
    }
    // Chibi Helmet + Gold crest + Cyan visor
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.sphere.clone()),
        MeshMaterial3d(a.armor_blue.clone()),
        Transform::from_xyz(pos.x, pos.y + 1.32, pos.z)
            .with_scale(Vec3::new(0.68, 0.62, 0.66)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.armor_gold.clone()),
        Transform::from_xyz(pos.x, pos.y + 1.60, pos.z - 0.04)
            .with_scale(Vec3::new(0.14, 0.14, 0.56)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.visor_cyan.clone()),
        Transform::from_xyz(pos.x, pos.y + 1.30, pos.z - 0.31)
            .with_scale(Vec3::new(0.46, 0.14, 0.08)),
    ));
    // Fluttering Crimson Cape
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.cape_red.clone()),
        Transform::from_xyz(pos.x - 0.08, pos.y + 0.62, pos.z + 0.42)
            .with_rotation(Quat::from_rotation_x(0.45))
            .with_scale(Vec3::new(0.56, 0.88, 0.07)),
    ));
    // Jetpack & Cyan Thruster Plumes
    for side in [-0.15_f32, 0.15] {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cone.clone()),
            MeshMaterial3d(a.thruster_cyan.clone()),
            Transform::from_xyz(pos.x + side, pos.y + 0.42, pos.z + 0.36)
                .with_rotation(Quat::from_rotation_x(2.15))
                .with_scale(Vec3::new(0.16, 0.72, 0.16)),
        ));
    }
    // Sci-fi Rifle + optional Muzzle Flare
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.armor_dark.clone()),
        Transform::from_xyz(pos.x + 0.38, pos.y + 0.84, pos.z - 0.42)
            .with_scale(Vec3::new(0.16, 0.18, 0.78)),
    ));
    if muzzle {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(a.muzzle_glow.clone()),
            Transform::from_xyz(pos.x + 0.38, pos.y + 0.84, pos.z - 0.88)
                .with_scale(Vec3::splat(0.32)),
        ));
    }
}

fn spawn_wingman_drone(commands: &mut Commands, a: &GatefrontAssets, pos: Vec3) {
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.sphere.clone()),
        MeshMaterial3d(a.armor_blue.clone()),
        Transform::from_xyz(pos.x, pos.y, pos.z).with_scale(Vec3::splat(0.76)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.armor_gold.clone()),
        Transform::from_xyz(pos.x, pos.y, pos.z).with_scale(Vec3::new(1.16, 0.18, 0.28)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.torus.clone()),
        MeshMaterial3d(a.visor_cyan.clone()),
        Transform::from_xyz(pos.x, pos.y, pos.z + 0.24)
            .with_rotation(Quat::from_rotation_x(PI * 0.5))
            .with_scale(Vec3::splat(0.55)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cone.clone()),
        MeshMaterial3d(a.thruster_cyan.clone()),
        Transform::from_xyz(pos.x, pos.y - 0.46, pos.z)
            .with_rotation(Quat::from_rotation_x(PI))
            .with_scale(Vec3::new(0.24, 0.48, 0.24)),
    ));
}

fn spawn_gate_pair(commands: &mut Commands, a: &GatefrontAssets, g: &crate::gatefront_game::GatePair) {
    for (cx, panel) in [(-2.65_f32, &g.left), (2.65_f32, &g.right)] {
        let ratio = panel.conversion_ratio();
        let mat = if panel.is_blue() && panel.converted && matches!(panel.effect, crate::gatefront_game::GateEffect::Multiply(_)) {
            a.gate_blue_panel.clone()
        } else if panel.is_blue() {
            a.gate_green_panel.clone()
        } else if ratio > 0.52 {
            a.gate_green_panel.clone()
        } else {
            a.gate_red_panel.clone()
        };

        // Energy barrier panel
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.plane.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(cx, 2.05, g.z)
                .with_rotation(Quat::from_rotation_x(PI * 0.5))
                .with_scale(Vec3::new(4.85, 1.0, 3.65)),
        ));
        // If partially flipping red gate, render opposing crimson flank glow
        if !panel.is_blue() && ratio > 0.05 && ratio < 0.98 {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.plane.clone()),
                MeshMaterial3d(a.gate_red_panel.clone()),
                Transform::from_xyz(cx + 1.15, 2.05, g.z + 0.04)
                    .with_rotation(Quat::from_rotation_x(PI * 0.5))
                    .with_scale(Vec3::new(2.3, 1.0, 3.6)),
            ));
        }

        // Brushed steel side pylons & crossbar
        for side in [-2.52_f32, 2.52] {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.gate_frame.clone()),
                Transform::from_xyz(cx + side, 2.05, g.z).with_scale(Vec3::new(0.42, 4.1, 0.56)),
            ));
        }
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.gate_frame.clone()),
            Transform::from_xyz(cx, 3.98, g.z).with_scale(Vec3::new(5.4, 0.34, 0.52)),
        ));
    }
}

fn spawn_enemy(
    commands: &mut Commands,
    a: &GatefrontAssets,
    pos: Vec3,
    kind: EnemyKind,
    flashing: bool,
) {
    let sc = if kind == EnemyKind::HeavyMech { 1.38 } else { 1.0 };
    let body_mat = if flashing {
        a.enemy_flash.clone()
    } else {
        a.enemy_metal.clone()
    };
    let plate_mat = if flashing {
        a.enemy_flash.clone()
    } else {
        a.enemy_red.clone()
    };

    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(body_mat),
        Transform::from_xyz(pos.x, 1.05 * sc, pos.z).with_scale(Vec3::new(1.25, 0.72, 1.15) * sc),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(plate_mat.clone()),
        Transform::from_xyz(pos.x, 1.48 * sc, pos.z + 0.1 * sc)
            .with_scale(Vec3::new(0.95, 0.32, 0.82) * sc),
    ));
    // Glowing red eye slit
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.rail_laser_mat.clone()),
        Transform::from_xyz(pos.x, 1.12 * sc, pos.z + 0.60 * sc)
            .with_scale(Vec3::new(0.56, 0.16, 0.10) * sc),
    ));
    // 4 articulated spider legs
    for sx in [-1.0_f32, 1.0] {
        for sz in [-0.45_f32, 0.45] {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(plate_mat.clone()),
                Transform::from_xyz(pos.x + sx * 0.85 * sc, 0.56 * sc, pos.z + sz * sc)
                    .with_rotation(Quat::from_rotation_z(-sx * 0.52))
                    .with_scale(Vec3::new(0.24, 1.18, 0.24) * sc),
            ));
        }
    }
}

fn spawn_iron_crab_boss(
    commands: &mut Commands,
    a: &GatefrontAssets,
    boss: &crate::gatefront_game::BossState,
) {
    let body_mat = if boss.hit_flash > 0.0 {
        a.enemy_flash.clone()
    } else {
        a.boss_gunmetal.clone()
    };
    let plate_mat = if boss.hit_flash > 0.0 {
        a.enemy_flash.clone()
    } else {
        a.boss_crimson.clone()
    };
    let z = BOSS_Z;

    // Twin Heavy Railway Crawler Treads spanning the red tracks
    for side in [-2.65_f32, 2.65] {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.armor_dark.clone()),
            Transform::from_xyz(side, 0.88, z).with_scale(Vec3::new(1.55, 1.65, 3.85)),
        ));
        // Diagonal leg struts connecting treads to pelvis
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(body_mat.clone()),
            Transform::from_xyz(side * 0.68, 2.05, z)
                .with_rotation(Quat::from_rotation_z(side.signum() * 0.46))
                .with_scale(Vec3::new(1.2, 2.1, 1.35)),
        ));
    }

    // Main armored torso
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(body_mat.clone()),
        Transform::from_xyz(0.0, 3.85, z).with_scale(Vec3::new(4.1, 2.75, 2.7)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(plate_mat.clone()),
        Transform::from_xyz(0.0, 4.78, z + 0.35).with_scale(Vec3::new(4.65, 1.05, 2.5)),
    ));

    // Glowing Cyan Chest Reactor Core
    let core_sc = 1.18 + boss.core_pulse.sin() * 0.10;
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.sphere.clone()),
        MeshMaterial3d(a.boss_core_cyan.clone()),
        Transform::from_xyz(0.0, 3.88, z + 1.38).with_scale(Vec3::splat(core_sc)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.torus.clone()),
        MeshMaterial3d(a.armor_dark.clone()),
        Transform::from_xyz(0.0, 3.88, z + 1.28)
            .with_rotation(Quat::from_rotation_x(PI * 0.5))
            .with_scale(Vec3::splat(1.78)),
    ));

    // Armored Head + Cyan Visor
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(body_mat.clone()),
        Transform::from_xyz(0.0, 5.55, z + 0.25).with_scale(Vec3::new(1.75, 1.15, 1.55)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.visor_cyan.clone()),
        Transform::from_xyz(0.0, 5.58, z + 1.02).with_scale(Vec3::new(1.05, 0.24, 0.14)),
    ));

    // Twin heavy claw arms
    for side in [-1.0_f32, 1.0] {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(plate_mat.clone()),
            Transform::from_xyz(side * 3.15, 4.15, z + 0.4)
                .with_rotation(Quat::from_rotation_z(side * 0.35))
                .with_scale(Vec3::new(1.65, 1.45, 1.55)),
        ));
        // Beveled shoulder armor guard plate & glowing orange side vent
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(body_mat.clone()),
            Transform::from_xyz(side * 2.35, 5.25, z + 0.15)
                .with_rotation(Quat::from_rotation_z(side * 0.25))
                .with_scale(Vec3::new(1.65, 0.85, 2.25)),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.armor_dark.clone()),
            Transform::from_xyz(side * 1.45, 3.35, z + 1.40)
                .with_scale(Vec3::new(0.65, 1.25, 0.18)),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.rail_laser_mat.clone()),
            Transform::from_xyz(side * 2.65, 0.90, z + 1.94)
                .with_scale(Vec3::new(0.95, 0.24, 0.08)),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(body_mat.clone()),
            Transform::from_xyz(side * 3.95, 2.75, z + 1.1)
                .with_rotation(Quat::from_rotation_x(-0.32))
                .with_scale(Vec3::new(1.38, 1.95, 1.48)),
        ));
    }

    // Twin Molten-Orange Shoulder Cannons (Weakpoints!)
    for (side, hp, flash) in [
        (-1.0_f32, boss.left_turret_hp, boss.left_flash),
        (1.0_f32, boss.right_turret_hp, boss.right_flash),
    ] {
        let alive = hp > 0.0;
        let mat = if !alive {
            a.boss_dead.clone()
        } else if flash > 0.0 {
            a.enemy_flash.clone()
        } else {
            a.boss_gunmetal.clone()
        };
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cyl.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(side * 2.15, 6.45, z - 0.15)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.85, 0.0, -side * 0.18))
                .with_scale(Vec3::new(1.18, 2.65, 1.18)),
        ));
        if alive {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.boss_cannon_glow.clone()),
                Transform::from_xyz(side * 2.38, 7.18, z + 0.92).with_scale(Vec3::splat(0.76)),
            ));
        }
    }

    // Active firing central crimson beam if in Firing phase
    if boss.laser_phase == BossLaserPhase::Firing {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cyl.clone()),
            MeshMaterial3d(a.rail_laser_mat.clone()),
            Transform::from_xyz(0.0, 1.5, z + 11.5)
                .with_rotation(Quat::from_rotation_x(PI * 0.5))
                .with_scale(Vec3::new(1.25, 22.0, 1.25)),
        ));
    }
}

// =========================================================================
// v2 DARK-NAVY & GOLD HUD (Hangar / Battle / Boss / Cards / Victory / Defeat)
// =========================================================================

pub(super) fn gatefront_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    view_w: f32,
    view_h: f32,
) {
    let k = (view_w / DESIGN_W).min(view_h / DESIGN_H).max(0.35);
    let ox = (view_w - DESIGN_W * k) * 0.5;
    let oy = (view_h - DESIGN_H * k) * 0.5;
    let font = art.font.clone();
    let gf = &s.gatefront;

    let root = commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(ox),
                top: Val::Px(oy),
                width: Val::Px(DESIGN_W * k),
                height: Val::Px(DESIGN_H * k),
                ..default()
            },
        ))
        .id();

    commands.entity(root).with_children(|parent| {
        match gf.screen {
            GatefrontScreen::Hangar => build_hangar_hud(parent, gf, &font, k),
            GatefrontScreen::Battle => build_battle_hud(parent, gf, &font, k),
            GatefrontScreen::Boss => build_boss_hud(parent, gf, &font, k),
            GatefrontScreen::Cards => build_cards_hud(parent, gf, &font, k),
            GatefrontScreen::Victory => build_result_hud(parent, gf, &font, k, true),
            GatefrontScreen::Defeat => build_result_hud(parent, gf, &font, k, false),
        }
        if gf.paused {
            build_pause_overlay(parent, &font, k);
        }
    });
}

fn px(v: f32, k: f32) -> Val {
    Val::Px(v * k)
}

fn glass_panel(
    parent: &mut ChildSpawnerCommands,
    rect: (f32, f32, f32, f32),
    bg: Color,
    border: Color,
    radius: f32,
    bw: f32,
    k: f32,
) -> Entity {
    let (x, y, w, h) = rect;
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(x, k),
                top: px(y, k),
                width: px(w, k),
                height: px(h, k),
                border: UiRect::all(px(bw, k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(border),
            BorderRadius::all(px(radius, k)),
        ))
        .id()
}

fn action_pill(
    parent: &mut ChildSpawnerCommands,
    rect: (f32, f32, f32, f32),
    action: GatefrontAction,
    bg: Color,
    border: Color,
    radius: f32,
    bw: f32,
    k: f32,
) -> Entity {
    let (x, y, w, h) = rect;
    parent
        .spawn((
            Button,
            Action::Gatefront(action),
            ButtonTone(bg),
            Node {
                position_type: PositionType::Absolute,
                left: px(x, k),
                top: px(y, k),
                width: px(w, k),
                height: px(h, k),
                border: UiRect::all(px(bw, k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(border),
            BorderRadius::all(px(radius, k)),
        ))
        .id()
}

fn spawn_text(
    parent: &mut ChildSpawnerCommands,
    text: impl Into<String>,
    size: f32,
    color: Color,
    font: &Handle<Font>,
    k: f32,
) {
    parent.spawn((
        Text::new(text),
        TextFont {
            font: font.clone(),
            font_size: (size * k).max(8.0),
            ..default()
        },
        TextColor(color),
    ));
}

fn build_hangar_hud(parent: &mut ChildSpawnerCommands, gf: &GatefrontGame, font: &Handle<Font>, k: f32) {
    // Smooth multi-band horizontal alpha gradient under the right upgrades column (no hard seam!)
    let bands = 8;
    for i in 0..bands {
        let bx = 560.0 + i as f32 * 35.0;
        let a = 0.07 + (i as f32 / (bands - 1) as f32) * 0.51;
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(bx, k),
                top: px(0.0, k),
                width: px(36.0, k),
                height: px(720.0, k),
                ..default()
            },
            BackgroundColor(Color::srgba(0.02, 0.05, 0.11, a)),
        ));
    }
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(840.0, k),
            top: px(0.0, k),
            width: px(728.0, k),
            height: px(720.0, k),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.05, 0.11, 0.60)),
    ));

    // Top bar: Back, Title, Mode switcher, Merits
    let back = action_pill(
        parent,
        (24.0, 16.0, 50.0, 50.0),
        GatefrontAction::BackToLibrary,
        NAVY_GLASS,
        GOLD,
        25.0,
        2.0,
        k,
    );
    parent.commands().entity(back).with_children(|b| {
        spawn_text(b, "←", 22.0, Color::WHITE, font, k);
    });

    let title = glass_panel(
        parent,
        (90.0, 16.0, 306.0, 50.0),
        Color::srgba(0.047, 0.133, 0.282, 0.90),
        GOLD,
        25.0,
        2.0,
        k,
    );
    parent.commands().entity(title).with_children(|t| {
        spawn_text(t, "枪火兵团 · 机甲前线", 21.0, Color::srgb(1.0, 0.96, 0.84), font, k);
    });

    // Mode switch pill
    glass_panel(
        parent,
        (416.0, 16.0, 350.0, 50.0),
        NAVY_GLASS,
        Color::srgba(0.44, 0.60, 0.77, 0.78),
        25.0,
        2.0,
        k,
    );
    let is_camp = gf.play_mode == GatefrontPlayMode::Campaign;
    let camp_btn = action_pill(
        parent,
        (422.0, 21.0, 192.0, 40.0),
        GatefrontAction::SetPlayMode(GatefrontPlayMode::Campaign),
        if is_camp { GOLD_BTN } else { Color::NONE },
        if is_camp { GOLD_BRIGHT } else { Color::NONE },
        20.0,
        if is_camp { 2.0 } else { 0.0 },
        k,
    );
    parent.commands().entity(camp_btn).with_children(|b| {
        spawn_text(
            b,
            "关卡战役 1-8",
            16.0,
            if is_camp { GOLD_INK } else { MUTED_BLUE },
            font,
            k,
        );
    });
    let end_btn = action_pill(
        parent,
        (618.0, 21.0, 142.0, 40.0),
        GatefrontAction::SetPlayMode(GatefrontPlayMode::Endless),
        if !is_camp { GOLD_BTN } else { Color::NONE },
        if !is_camp { GOLD_BRIGHT } else { Color::NONE },
        20.0,
        if !is_camp { 2.0 } else { 0.0 },
        k,
    );
    parent.commands().entity(end_btn).with_children(|b| {
        spawn_text(
            b,
            "无尽战线",
            16.0,
            if !is_camp { GOLD_INK } else { MUTED_BLUE },
            font,
            k,
        );
    });

    // Merits pill
    let merits = glass_panel(
        parent,
        (1278.0, 16.0, 266.0, 50.0),
        NAVY_DEEP,
        GOLD,
        25.0,
        2.0,
        k,
    );
    parent.commands().entity(merits).with_children(|m| {
        m.spawn((
            Node {
                width: px(18.0, k),
                height: px(18.0, k),
                margin: UiRect::right(px(8.0, k)),
                border: UiRect::all(px(2.0, k)),
                ..default()
            },
            BackgroundColor(GOLD_BTN),
            BorderColor(GOLD_BRIGHT),
            BorderRadius::all(px(9.0, k)),
        ));
        spawn_text(
            m,
            format!("战功积分 {}", format_comma(gf.save.merits)),
            18.0,
            GOLD_BRIGHT,
            font,
            k,
        );
    });

    // Left hero badge + subtitle
    let h_badge = glass_panel(
        parent,
        (58.0, 88.0, 230.0, 34.0),
        Color::srgba(0.047, 0.165, 0.361, 0.92),
        CYAN,
        17.0,
        2.0,
        k,
    );
    parent.commands().entity(h_badge).with_children(|b| {
        spawn_text(b, "蓝隼小队 · 末日出击", 15.0, CYAN_SOFT, font, k);
    });
    let h_sub = glass_panel(
        parent,
        (32.0, 128.0, 282.0, 34.0),
        Color::srgba(0.031, 0.078, 0.157, 0.84),
        Color::srgba(1.0, 1.0, 1.0, 0.42),
        17.0,
        1.0,
        k,
    );
    parent.commands().entity(h_sub).with_children(|b| {
        spawn_text(b, "满编突击小队 · 浮游僚机支援", 13.0, WHITE_SOFT, font, k);
    });

    // Bottom-left 4 weapon selector pills
    let pw = 180.0;
    let ph = 70.0;
    let pgap = 12.0;
    for (i, w) in GatefrontWeapon::ALL.iter().enumerate() {
        let unlocked = gf.save.unlocked_weapons[i];
        let active = gf.save.primary_weapon == *w;
        let x0 = 28.0 + i as f32 * (pw + pgap);
        let (bg, bd, bw, tc, sc) = if active {
            (
                Color::srgba(0.18, 0.12, 0.04, 0.94),
                GOLD,
                3.0,
                GOLD_BRIGHT,
                GOLD,
            )
        } else if !unlocked {
            (
                Color::srgba(0.031, 0.063, 0.118, 0.84),
                Color::srgba(0.42, 0.51, 0.65, 0.70),
                2.0,
                Color::srgb(0.70, 0.78, 0.88),
                Color::srgb(0.58, 0.67, 0.78),
            )
        } else {
            (
                Color::srgba(0.031, 0.086, 0.180, 0.88),
                Color::srgba(0.33, 0.69, 0.89, 0.82),
                2.0,
                WHITE_SOFT,
                CYAN,
            )
        };
        let btn = action_pill(
            parent,
            (x0, 620.0, pw, ph),
            GatefrontAction::SelectWeapon(*w),
            bg,
            bd,
            16.0,
            bw,
            k,
        );
        let sub_lbl = if unlocked {
            format!("Lv.{} · {}", w.base_lv(), w.tag())
        } else {
            format!("{} 解锁", format_comma(w.unlock_cost()))
        };
        parent.commands().entity(btn).with_children(|b| {
            b.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4.0, k),
                ..default()
            })
            .with_children(|col| {
                spawn_text(col, w.name(), 16.0, tc, font, k);
                spawn_text(col, sub_lbl, 12.0, sc, font, k);
            });
        });
    }

    // Right: Base Permanent Upgrades Card
    let card = glass_panel(
        parent,
        (824.0, 90.0, 720.0, 488.0),
        NAVY_DEEP,
        GOLD,
        22.0,
        2.0,
        k,
    );
    parent.commands().entity(card).with_children(|c| {
        // Header row
        c.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(26.0, k),
            top: px(16.0, k),
            width: px(668.0, k),
            height: px(38.0, k),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|hdr| {
            spawn_text(hdr, "基地永久强化（离线存档）", 21.0, GOLD_BRIGHT, font, k);
            hdr.spawn((
                Node {
                    padding: UiRect::axes(px(14.0, k), px(5.0, k)),
                    border: UiRect::all(px(1.5, k)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.055, 0.227, 0.282, 0.92)),
                BorderColor(CYAN),
                BorderRadius::all(px(14.0, k)),
            ))
            .with_children(|p| {
                spawn_text(p, "本地自动存档", 12.0, Color::srgb(0.57, 0.96, 0.93), font, k);
            });
        });

        // Divider
        c.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(24.0, k),
                top: px(62.0, k),
                width: px(672.0, k),
                height: px(1.5, k),
                ..default()
            },
            BackgroundColor(Color::srgba(0.984, 0.749, 0.141, 0.46)),
        ));

        let accents = [
            CYAN,
            Color::srgb(0.98, 0.57, 0.24),
            EMERALD,
            GOLD,
            VIOLET,
        ];
        let glyphs = ["兵", "火", "盾", "雷", "星"];
        for (i, kind) in UpgradeKind::ALL.iter().enumerate() {
            let lv = gf.save.level_of(*kind);
            let cost = gf.save.upgrade_cost(*kind);
            let can = gf.save.can_upgrade(*kind);
            let ry = 76.0 + i as f32 * 82.0;

            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(20.0, k),
                    top: px(ry, k),
                    width: px(680.0, k),
                    height: px(72.0, k),
                    border: UiRect::all(px(1.0, k)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(NAVY_ROW),
                BorderColor(Color::srgba(0.30, 0.49, 0.72, 0.62)),
                BorderRadius::all(px(14.0, k)),
            ))
            .with_children(|row| {
                // Icon badge
                row.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: px(14.0, k),
                        top: px(14.0, k),
                        width: px(44.0, k),
                        height: px(44.0, k),
                        border: UiRect::all(px(2.0, k)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.055, 0.125, 0.243, 0.95)),
                    BorderColor(accents[i]),
                    BorderRadius::all(px(11.0, k)),
                ))
                .with_children(|ic| {
                    spawn_text(ic, glyphs[i], 18.0, accents[i], font, k);
                });

                // Title & description
                row.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(72.0, k),
                    top: px(12.0, k),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4.0, k),
                    ..default()
                })
                .with_children(|col| {
                    spawn_text(col, format!("{} Lv.{}", kind.title(), lv), 17.0, WHITE_SOFT, font, k);
                    spawn_text(col, kind.desc(lv), 12.0, MUTED_BLUE, font, k);
                });

                // Segmented cyan level bar
                row.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: px(312.0, k),
                    top: px(20.0, k),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(6.0, k),
                    ..default()
                })
                .with_children(|bar_col| {
                    bar_col
                        .spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: px(4.0, k),
                            ..default()
                        })
                        .with_children(|segs| {
                            for s_idx in 0..6 {
                                segs.spawn((
                                    Node {
                                        width: px(26.0, k),
                                        height: px(14.0, k),
                                        ..default()
                                    },
                                    BackgroundColor(if s_idx < lv {
                                        CYAN
                                    } else {
                                        Color::srgba(0.09, 0.16, 0.29, 0.90)
                                    }),
                                    BorderRadius::all(px(4.0, k)),
                                ));
                            }
                        });
                    spawn_text(bar_col, format!("当前等级 {lv}/6"), 11.0, Color::srgb(0.56, 0.84, 0.97), font, k);
                });

                // Upgrade button
                let up_bg = if lv >= 6 {
                    Color::srgba(0.14, 0.24, 0.34, 0.85)
                } else if can {
                    GOLD_BTN
                } else {
                    Color::srgba(0.28, 0.22, 0.12, 0.85)
                };
                let up_label = if lv >= 6 {
                    "已满级".to_string()
                } else {
                    format!("升级 {cost}")
                };
                let up_btn = action_pill(
                    row,
                    (532.0, 16.0, 128.0, 40.0),
                    GatefrontAction::Upgrade(*kind),
                    up_bg,
                    if can { GOLD_BRIGHT } else { Color::srgba(0.55, 0.58, 0.66, 0.6) },
                    20.0,
                    2.0,
                    k,
                );
                row.commands().entity(up_btn).with_children(|ub| {
                    spawn_text(
                        ub,
                        up_label,
                        15.0,
                        if can { GOLD_INK } else { Color::srgb(0.84, 0.84, 0.86) },
                        font,
                        k,
                    );
                });
            });
        }
    });

    // Launch CTA button (with compact < > stage selector arrows)
    let launch_btn = action_pill(
        parent,
        (824.0, 598.0, 720.0, 90.0),
        GatefrontAction::StartRun,
        GOLD_BTN,
        GOLD_BRIGHT,
        24.0,
        3.0,
        k,
    );
    let stage = gf.save.selected_stage;
    let cta_title = if gf.play_mode == GatefrontPlayMode::Endless {
        "出击 · 无尽战线挑战".to_string()
    } else {
        format!("出击 · 第 {stage} 关 {}", stage_name(stage))
    };
    parent.commands().entity(launch_btn).with_children(|lb| {
        lb.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4.0, k),
            ..default()
        })
        .with_children(|col| {
            spawn_text(col, cta_title, 26.0, GOLD_INK, font, k);
            spawn_text(col, "全离线 3D 机甲体验 · 无需联网", 13.0, Color::srgb(0.36, 0.13, 0.02), font, k);
        });
    });

    if gf.save.max_stage_unlocked > 1 && gf.play_mode == GatefrontPlayMode::Campaign {
        let prev = action_pill(
            parent,
            (844.0, 622.0, 42.0, 42.0),
            GatefrontAction::ChangeStage(-1),
            Color::srgba(0.18, 0.08, 0.02, 0.36),
            GOLD_INK,
            21.0,
            1.5,
            k,
        );
        parent.commands().entity(prev).with_children(|b| {
            spawn_text(b, "‹", 24.0, GOLD_INK, font, k);
        });
        let next = action_pill(
            parent,
            (1482.0, 622.0, 42.0, 42.0),
            GatefrontAction::ChangeStage(1),
            Color::srgba(0.18, 0.08, 0.02, 0.36),
            GOLD_INK,
            21.0,
            1.5,
            k,
        );
        parent.commands().entity(next).with_children(|b| {
            spawn_text(b, "›", 24.0, GOLD_INK, font, k);
        });
    }
}

fn build_battle_hud(parent: &mut ChildSpawnerCommands, gf: &GatefrontGame, font: &Handle<Font>, k: f32) {
    // Top bar
    let back = action_pill(parent, (24.0, 16.0, 50.0, 50.0), GatefrontAction::BackToHangar, NAVY_GLASS, GOLD, 25.0, 2.0, k);
    parent.commands().entity(back).with_children(|b| {
        spawn_text(b, "←", 22.0, Color::WHITE, font, k);
    });

    let st_pill = glass_panel(
        parent,
        (90.0, 16.0, 266.0, 50.0),
        Color::srgba(0.047, 0.165, 0.376, 0.90),
        CYAN,
        25.0,
        2.0,
        k,
    );
    parent.commands().entity(st_pill).with_children(|p| {
        spawn_text(
            p,
            format!("第 {} 关 · {}", gf.save.selected_stage, stage_name(gf.save.selected_stage)),
            18.0,
            Color::WHITE,
            font,
            k,
        );
    });

    // Progress bar pill
    let prog = glass_panel(parent, (378.0, 16.0, 304.0, 50.0), NAVY_GLASS, GOLD, 25.0, 2.0, k);
    parent.commands().entity(prog).with_children(|p| {
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(22.0, k),
                top: px(18.0, k),
                width: px(188.0, k),
                height: px(14.0, k),
                ..default()
            },
            BackgroundColor(Color::srgb(0.10, 0.17, 0.29)),
            BorderRadius::all(px(7.0, k)),
        ))
        .with_children(|track| {
            let pct = 1.0 - (gf.distance_remaining / gf.total_distance.max(1.0)).clamp(0.0, 1.0);
            track.spawn((
                GfHudDistFill,
                Node {
                    width: Val::Percent(pct * 100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(CYAN),
                BorderRadius::all(px(7.0, k)),
            ));
        });
        p.spawn((
            GfHudDistText,
            Node {
                position_type: PositionType::Absolute,
                right: px(18.0, k),
                ..default()
            },
            Text::new(format!("距{}m", gf.distance_remaining.round() as u32)),
            TextFont {
                font: font.clone(),
                font_size: (14.0 * k).max(8.0),
                ..default()
            },
            TextColor(CYAN_SOFT),
        ));
    });

    // Squad & Score pill
    let stat = glass_panel(parent, (704.0, 16.0, 276.0, 50.0), NAVY_GLASS, GOLD, 25.0, 2.0, k);
    parent.commands().entity(stat).with_children(|p| {
        p.spawn((
            GfHudSquadText,
            Node {
                position_type: PositionType::Absolute,
                left: px(24.0, k),
                ..default()
            },
            Text::new(format!("兵团 ×{}", gf.squad_count)),
            TextFont {
                font: font.clone(),
                font_size: (18.0 * k).max(8.0),
                ..default()
            },
            TextColor(CYAN),
        ));
        p.spawn((
            GfHudScoreText,
            Node {
                position_type: PositionType::Absolute,
                right: px(24.0, k),
                ..default()
            },
            Text::new(format!("积分 {}", format_comma(gf.score))),
            TextFont {
                font: font.clone(),
                font_size: (17.0 * k).max(8.0),
                ..default()
            },
            TextColor(GOLD_BRIGHT),
        ));
    });

    let pause = action_pill(parent, (1462.0, 16.0, 82.0, 50.0), GatefrontAction::TogglePause, NAVY_GLASS, GOLD, 25.0, 2.0, k);
    parent.commands().entity(pause).with_children(|b| {
        spawn_text(b, "暂停", 17.0, WHITE_SOFT, font, k);
    });

    // Top-center golden Extreme Dodge Overdrive Banner
    parent
        .spawn((
            GfHudOverdrive,
            Node {
                position_type: PositionType::Absolute,
                left: px(634.0, k),
                top: px(80.0, k),
                width: px(300.0, k),
                height: px(34.0, k),
                border: UiRect::all(px(2.0, k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(GOLD_BTN),
            BorderColor(GOLD_BRIGHT),
            BorderRadius::all(px(17.0, k)),
            if gf.overdrive_timer > 0.05 {
                Visibility::Visible
            } else {
                Visibility::Hidden
            },
        ))
        .with_children(|b| {
            spawn_text(b, "极限闪避！火力过载 2.5s", 16.0, GOLD_INK, font, k);
        });

    // Left compact tactical indicators
    let left_defs = [
        (0, format!("左路防线 {}/10", gf.left_breach), CYAN),
        (1, format!("右路防线 {}/10", gf.right_breach), CRIMSON),
        (2, format!("连击 ×{}", gf.combo), GOLD_BRIGHT),
    ];
    for (idx, lbl, col) in left_defs {
        let p = glass_panel(
            parent,
            (24.0, 104.0 + idx as f32 * 48.0, 160.0, 38.0),
            NAVY_GLASS,
            col,
            12.0,
            2.0,
            k,
        );
        parent.commands().entity(p).with_children(|box_p| {
            let mut ec = box_p.spawn((
                Text::new(lbl),
                TextFont {
                    font: font.clone(),
                    font_size: (15.0 * k).max(8.0),
                    ..default()
                },
                TextColor(col),
            ));
            match idx {
                0 => {
                    ec.insert(GfHudLeftBreach);
                }
                1 => {
                    ec.insert(GfHudRightBreach);
                }
                _ => {
                    ec.insert(GfHudCombo);
                }
            }
        });
    }

    // 3D-projected floating holographic Gate labels (Left = 0, Right = 1)
    for side in 0..2 {
        parent
            .spawn((
                GfHudGateOverlay(side),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(if side == 0 { 474.0 } else { 914.0 }, k),
                    top: px(164.0, k),
                    width: px(200.0, k),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(5.0, k),
                    ..default()
                },
                Visibility::Hidden,
            ))
            .with_children(|ov| {
                ov.spawn((
                    Node {
                        padding: UiRect::axes(px(14.0, k), px(2.0, k)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.02, 0.06, 0.14, 0.64)),
                    BorderRadius::all(px(10.0, k)),
                ))
                .with_children(|tp| {
                    tp.spawn((
                        GfHudGateTitle(side),
                        Text::new(if side == 0 { "兵力 ×2" } else { "+4" }),
                        TextFont {
                            font: font.clone(),
                            font_size: (30.0 * k).max(11.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
                ov.spawn((
                    GfHudGateBar(side),
                    Node {
                        width: px(176.0, k),
                        height: px(14.0, k),
                        border: UiRect::all(px(1.5, k)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.07, 0.09, 0.14, 0.88)),
                    BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.82)),
                    BorderRadius::all(px(7.0, k)),
                ))
                .with_children(|tr| {
                    tr.spawn((
                        GfHudGateBarFill(side),
                        Node {
                            width: Val::Percent(72.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(EMERALD),
                        BorderRadius::all(px(6.0, k)),
                    ));
                });
                ov.spawn((
                    Node {
                        padding: UiRect::axes(px(12.0, k), px(4.0, k)),
                        border: UiRect::all(px(1.5, k)),
                        ..default()
                    },
                    BackgroundColor(if side == 0 {
                        Color::srgba(0.04, 0.25, 0.53, 0.88)
                    } else {
                        Color::srgba(0.055, 0.306, 0.204, 0.90)
                    }),
                    BorderColor(if side == 0 { CYAN } else { EMERALD }),
                    BorderRadius::all(px(12.0, k)),
                ))
                .with_children(|sub| {
                    sub.spawn((
                        GfHudGateSub(side),
                        Text::new(if side == 0 {
                            "蓝门 · 通过翻倍"
                        } else {
                            "射击红门翻转中 72%"
                        }),
                        TextFont {
                            font: font.clone(),
                            font_size: (12.0 * k).max(8.0),
                            ..default()
                        },
                        TextColor(if side == 0 { CYAN_SOFT } else { Color::srgb(0.73, 1.0, 0.84) }),
                    ));
                });
            });
    }

    // Bottom-right Weapon Swap pill & Airstrike button
    let swap = action_pill(
        parent,
        (1306.0, 616.0, 98.0, 40.0),
        GatefrontAction::SwapWeapon,
        NAVY_GLASS,
        CYAN,
        20.0,
        2.0,
        k,
    );
    parent.commands().entity(swap).with_children(|b| {
        spawn_text(b, "主/副武器", 13.0, WHITE_SOFT, font, k);
    });
    build_airstrike_button(parent, gf, font, k);

    // Bottom hint pill
    let hint = glass_panel(
        parent,
        (518.0, 668.0, 532.0, 36.0),
        Color::srgba(0.024, 0.063, 0.133, 0.80),
        Color::srgba(1.0, 1.0, 1.0, 0.38),
        18.0,
        1.0,
        k,
    );
    parent.commands().entity(hint).with_children(|h| {
        spawn_text(h, "左右滑动屏幕控制兵团 · 射击红门可翻转为蓝门", 14.0, WHITE_SOFT, font, k);
    });
}

fn build_boss_hud(parent: &mut ChildSpawnerCommands, gf: &GatefrontGame, font: &Handle<Font>, k: f32) {
    let boss = gf.boss.as_ref();
    let hp_pct = boss.map_or(0, |b| b.hp_percent());

    let back = action_pill(parent, (24.0, 16.0, 50.0, 50.0), GatefrontAction::BackToHangar, NAVY_GLASS, GOLD, 25.0, 2.0, k);
    parent.commands().entity(back).with_children(|b| {
        spawn_text(b, "←", 22.0, Color::WHITE, font, k);
    });

    let tag = glass_panel(
        parent,
        (90.0, 16.0, 226.0, 50.0),
        Color::srgba(0.478, 0.094, 0.165, 0.92),
        Color::srgb(1.0, 0.66, 0.48),
        25.0,
        2.0,
        k,
    );
    parent.commands().entity(tag).with_children(|t| {
        spawn_text(t, format!("BOSS 决战 · 第 {} 关", gf.save.selected_stage), 18.0, Color::srgb(1.0, 0.93, 0.84), font, k);
    });

    // Wide gold-framed Boss HP bar
    let bar = glass_panel(parent, (346.0, 14.0, 866.0, 54.0), NAVY_DEEP, GOLD, 27.0, 3.0, k);
    parent.commands().entity(bar).with_children(|p| {
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(28.0, k),
                ..default()
            },
            Text::new("重装铁轨堡垒 · 巨蟹号"),
            TextFont {
                font: font.clone(),
                font_size: (17.0 * k).max(8.0),
                ..default()
            },
            TextColor(GOLD_BRIGHT),
        ));
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(266.0, k),
                top: px(14.0, k),
                width: px(572.0, k),
                height: px(24.0, k),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.22, 0.09, 0.13)),
            BorderRadius::all(px(12.0, k)),
        ))
        .with_children(|tr| {
            tr.spawn((
                GfHudBossHpFill,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(hp_pct as f32),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(CRIMSON),
                BorderRadius::all(px(12.0, k)),
            ));
            tr.spawn((
                GfHudBossHpText,
                Text::new(format!("{hp_pct}%")),
                TextFont {
                    font: font.clone(),
                    font_size: (15.0 * k).max(8.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
    });

    let sq = glass_panel(parent, (1244.0, 16.0, 200.0, 50.0), NAVY_GLASS, GOLD, 25.0, 2.0, k);
    parent.commands().entity(sq).with_children(|p| {
        p.spawn((
            GfHudSquadText,
            Text::new(format!("兵团 ×{}", gf.squad_count)),
            TextFont {
                font: font.clone(),
                font_size: (18.0 * k).max(8.0),
                ..default()
            },
            TextColor(CYAN),
        ));
    });

    let pause = action_pill(parent, (1462.0, 16.0, 82.0, 50.0), GatefrontAction::TogglePause, NAVY_GLASS, GOLD, 25.0, 2.0, k);
    parent.commands().entity(pause).with_children(|b| {
        spawn_text(b, "暂停", 17.0, WHITE_SOFT, font, k);
    });

    // 3D-projected Boss left shoulder cannon weakpoint tag
    parent
        .spawn((
            GfHudTurretTag,
            Node {
                position_type: PositionType::Absolute,
                left: px(530.0, k),
                top: px(100.0, k),
                padding: UiRect::axes(px(14.0, k), px(6.0, k)),
                border: UiRect::all(px(2.0, k)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.84, 0.27, 0.05, 0.92)),
            BorderColor(Color::srgb(1.0, 0.81, 0.48)),
            BorderRadius::all(px(14.0, k)),
        ))
        .with_children(|b| {
            spawn_text(b, "左炮台弱点", 13.0, Color::srgb(1.0, 0.97, 0.87), font, k);
        });

    // 3D-projected glowing cyan lock ring on Boss chest core
    parent.spawn((
        GfHudCoreReticle,
        Node {
            position_type: PositionType::Absolute,
            left: px(744.0, k),
            top: px(196.0, k),
            width: px(76.0, k),
            height: px(76.0, k),
            border: UiRect::all(px(3.0, k)),
            ..default()
        },
        BorderColor(Color::srgba(0.56, 0.96, 1.0, 0.94)),
        BorderRadius::all(px(38.0, k)),
    ));

    // Airstrike hit banner
    parent
        .spawn((
            GfHudBossBanner,
            Node {
                position_type: PositionType::Absolute,
                left: px(1018.0, k),
                top: px(286.0, k),
                padding: UiRect::axes(px(18.0, k), px(8.0, k)),
                border: UiRect::all(px(2.0, k)),
                ..default()
            },
            BackgroundColor(GOLD_BTN),
            BorderColor(GOLD_BRIGHT),
            BorderRadius::all(px(18.0, k)),
            if gf.airstrike_banner_timer > 0.05 {
                Visibility::Visible
            } else {
                Visibility::Hidden
            },
        ))
        .with_children(|b| {
            b.spawn((
                GfHudBossBannerText,
                Text::new(if gf.airstrike_banner_text.is_empty() {
                    "火力支援命中 -2,400!"
                } else {
                    &gf.airstrike_banner_text
                }),
                TextFont {
                    font: font.clone(),
                    font_size: (15.0 * k).max(8.0),
                    ..default()
                },
                TextColor(GOLD_INK),
            ));
        });

    build_airstrike_button(parent, gf, font, k);

    let hint = glass_panel(
        parent,
        (518.0, 668.0, 532.0, 36.0),
        Color::srgba(0.024, 0.063, 0.133, 0.80),
        Color::srgba(1.0, 1.0, 1.0, 0.38),
        18.0,
        1.0,
        k,
    );
    parent.commands().entity(hint).with_children(|h| {
        spawn_text(h, "避开中央红色激光轨道 · 集火 Boss 胸口蓝核与肩炮", 14.0, WHITE_SOFT, font, k);
    });
}

fn build_airstrike_button(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    font: &Handle<Font>,
    k: f32,
) {
    let ready = gf.airstrike_charge >= 100.0;
    let pct = gf.airstrike_charge.round() as u32;
    let cx = 1474.0;
    let cy = 588.0;
    let r = 56.0;
    let btn = action_pill(
        parent,
        (cx - r, cy - r, r * 2.0, r * 2.0),
        GatefrontAction::TriggerAirstrike,
        if ready { GOLD_BTN } else { NAVY_GLASS },
        if ready { GOLD_BRIGHT } else { Color::srgb(0.44, 0.57, 0.73) },
        r,
        4.0,
        k,
    );
    parent.commands().entity(btn).insert(GfHudAirstrikeBtn);
    parent.commands().entity(btn).with_children(|b| {
        b.spawn((
            GfHudAirstrikeRing,
            Node {
                position_type: PositionType::Absolute,
                left: px(6.0, k),
                top: px(6.0, k),
                width: px((r - 6.0) * 2.0, k),
                height: px((r - 6.0) * 2.0, k),
                border: UiRect::all(px(2.0, k)),
                ..default()
            },
            BorderColor(if ready {
                Color::srgba(1.0, 1.0, 1.0, 0.72)
            } else {
                Color::srgba(0.98, 0.75, 0.14, 0.65)
            }),
            BorderRadius::all(px(r - 6.0, k)),
        ));
        b.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(2.0, k),
            ..default()
        })
        .with_children(|col| {
            // Simple crisp crosshair icon made of two small bars & circle
            col.spawn((
                Node {
                    width: px(32.0, k),
                    height: px(32.0, k),
                    border: UiRect::all(px(3.0, k)),
                    margin: UiRect::bottom(px(2.0, k)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderColor(if ready { GOLD_INK } else { Color::srgb(0.73, 0.81, 0.89) }),
                BorderRadius::all(px(16.0, k)),
            ))
            .with_children(|ring| {
                ring.spawn((
                    Node {
                        width: px(6.0, k),
                        height: px(6.0, k),
                        ..default()
                    },
                    BackgroundColor(if ready { GOLD_INK } else { Color::srgb(0.73, 0.81, 0.89) }),
                    BorderRadius::all(px(3.0, k)),
                ));
            });
            spawn_text(col, "火力支援", 15.0, if ready { GOLD_INK } else { WHITE_SOFT }, font, k);
            col.spawn((
                GfHudAirstrikeSub,
                Text::new(if ready {
                    "READY!".to_string()
                } else {
                    format!("{pct}%")
                }),
                TextFont {
                    font: font.clone(),
                    font_size: (12.0 * k).max(8.0),
                    ..default()
                },
                TextColor(if ready { Color::srgb(0.44, 0.11, 0.03) } else { GOLD_BRIGHT }),
            ));
        });
    });
}

fn build_cards_hud(parent: &mut ChildSpawnerCommands, gf: &GatefrontGame, font: &Handle<Font>, k: f32) {
    // Full-screen translucent scrim letting blurred sunset Boss arena glow through
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.05, 0.12, 0.56)),
    ));

    // Outer glass modal frame
    glass_panel(
        parent,
        (70.0, 24.0, 1428.0, 672.0),
        Color::srgba(0.027, 0.063, 0.141, 0.72),
        GOLD,
        28.0,
        2.0,
        k,
    );

    // Header badge & subtitle
    let hdr = glass_panel(parent, (578.0, 44.0, 412.0, 44.0), GOLD_BTN, GOLD_BRIGHT, 22.0, 2.0, k);
    parent.commands().entity(hdr).with_children(|h| {
        spawn_text(h, "击破首领宝箱 · 战地三选一强化", 20.0, GOLD_INK, font, k);
    });
    parent
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: px(0.0, k),
            top: px(96.0, k),
            width: px(DESIGN_W, k),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|s| {
            spawn_text(
                s,
                format!(
                    "第 {} 关 · {}首领已击破  ·  选择 1 项强化立刻装配进入下一波",
                    gf.save.selected_stage,
                    stage_name(gf.save.selected_stage)
                ),
                14.0,
                Color::srgb(0.82, 0.89, 0.97),
                font,
                k,
            );
        });

    // 3 glossy rarity-bordered cards
    let cw = 408.0;
    let ch = 434.0;
    let cgap = 48.0;
    let x_start = (DESIGN_W - (3.0 * cw + 2.0 * cgap)) * 0.5;
    for (idx, card) in gf.card_choices.iter().enumerate() {
        let (pri, sec, bg, pill_bg, pill_fg, lift, cta_txt, cta_gold, emblem_glyph) =
            match card.rarity() {
                crate::gatefront_game::CardRarity::Rare => (
                    CYAN,
                    CYAN_SOFT,
                    Color::srgba(0.039, 0.110, 0.227, 0.94),
                    Color::srgb(0.055, 0.282, 0.557),
                    CYAN_SOFT,
                    0.0,
                    "点击装备",
                    false,
                    "散",
                ),
                crate::gatefront_game::CardRarity::Legendary => (
                    GOLD,
                    GOLD_BRIGHT,
                    Color::srgba(0.133, 0.102, 0.063, 0.95),
                    GOLD_BTN,
                    GOLD_INK,
                    -12.0,
                    "推荐 · 立即装备",
                    true,
                    "电",
                ),
                crate::gatefront_game::CardRarity::Epic => (
                    VIOLET,
                    Color::srgb(0.88, 0.82, 1.0),
                    Color::srgba(0.094, 0.063, 0.204, 0.94),
                    Color::srgb(0.463, 0.165, 0.769),
                    Color::srgb(0.96, 0.89, 1.0),
                    0.0,
                    "点击装备",
                    false,
                    "机",
                ),
            };
        let x0 = x_start + idx as f32 * (cw + cgap);
        let y0 = 136.0 + lift;
        let btn = action_pill(parent, (x0, y0, cw, ch), GatefrontAction::PickCard(idx), bg, pri, 24.0, 3.0, k);
        parent.commands().entity(btn).with_children(|c| {
            c.spawn(Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(28.0, k), px(22.0, k)),
                row_gap: px(12.0, k),
                ..default()
            })
            .with_children(|col| {
                // Rarity pill
                col.spawn((
                    Node {
                        padding: UiRect::axes(px(18.0, k), px(4.0, k)),
                        border: UiRect::all(px(1.5, k)),
                        ..default()
                    },
                    BackgroundColor(pill_bg),
                    BorderColor(sec),
                    BorderRadius::all(px(14.0, k)),
                ))
                .with_children(|rp| {
                    spawn_text(rp, card.rarity().label(), 14.0, pill_fg, font, k);
                });

                // Title
                spawn_text(col, card.title(), 27.0, Color::WHITE, font, k);

                // Emblem badge
                col.spawn((
                    Node {
                        width: px(108.0, k),
                        height: px(108.0, k),
                        margin: UiRect::vertical(px(8.0, k)),
                        border: UiRect::all(px(3.0, k)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.09, 0.18, 0.85)),
                    BorderColor(pri),
                    BorderRadius::all(px(54.0, k)),
                ))
                .with_children(|em| {
                    em.spawn((
                        Node {
                            width: px(84.0, k),
                            height: px(84.0, k),
                            border: UiRect::all(px(2.0, k)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.08, 0.16, 0.30, 0.65)),
                        BorderColor(sec),
                        BorderRadius::all(px(42.0, k)),
                    ))
                    .with_children(|inner| {
                        spawn_text(inner, emblem_glyph, 38.0, sec, font, k);
                    });
                });

                // 3 Stat pills
                col.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(10.0, k),
                    ..default()
                })
                .with_children(|row| {
                    for st in card.stats() {
                        row.spawn((
                            Node {
                                width: px(108.0, k),
                                height: px(32.0, k),
                                border: UiRect::all(px(1.0, k)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.031, 0.071, 0.149, 0.88)),
                            BorderColor(pri),
                            BorderRadius::all(px(16.0, k)),
                        ))
                        .with_children(|sp| {
                            spawn_text(sp, st, 13.0, sec, font, k);
                        });
                    }
                });

                // 2-line description
                col.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    margin: UiRect::top(px(6.0, k)),
                    row_gap: px(3.0, k),
                    ..default()
                })
                .with_children(|d| {
                    spawn_text(d, card.desc_line1(), 14.0, WHITE_SOFT, font, k);
                    spawn_text(d, card.desc_line2(), 14.0, WHITE_SOFT, font, k);
                });

                // Card CTA bar
                col.spawn((
                    Node {
                        width: px(332.0, k),
                        height: px(46.0, k),
                        margin: UiRect::top(px(10.0, k)),
                        border: UiRect::all(px(2.0, k)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(if cta_gold {
                        GOLD_BTN
                    } else {
                        Color::srgba(0.071, 0.165, 0.306, 0.92)
                    }),
                    BorderColor(if cta_gold { GOLD_BRIGHT } else { pri }),
                    BorderRadius::all(px(23.0, k)),
                ))
                .with_children(|cta| {
                    spawn_text(cta, cta_txt, 17.0, if cta_gold { GOLD_INK } else { Color::WHITE }, font, k);
                });
            });
        });
    }

    // Free refresh button
    let ref_enabled = gf.free_refresh_left > 0;
    let ref_btn = action_pill(
        parent,
        (642.0, 578.0, 284.0, 44.0),
        GatefrontAction::RefreshCards,
        Color::srgba(0.055, 0.118, 0.227, 0.92),
        if ref_enabled { GOLD } else { Color::srgb(0.4, 0.45, 0.52) },
        22.0,
        2.0,
        k,
    );
    parent.commands().entity(ref_btn).with_children(|rb| {
        spawn_text(
            rb,
            format!("免费刷新一次 ({}/1)", gf.free_refresh_left),
            16.0,
            if ref_enabled { GOLD_BRIGHT } else { MUTED_BLUE },
            font,
            k,
        );
    });

    // Squad summary strip
    let strip = glass_panel(
        parent,
        (214.0, 636.0, 1140.0, 42.0),
        NAVY_GLASS,
        Color::srgba(0.36, 0.58, 0.82, 0.72),
        21.0,
        1.0,
        k,
    );
    parent.commands().entity(strip).with_children(|st| {
        spawn_text(
            st,
            format!(
                "当前编制：兵团 ×{}   |   主武器：{} Lv.{}   |   已有强化：射速 +{}% · 护盾 {}   |   战功积分：{}",
                gf.squad_count,
                gf.save.primary_weapon.name(),
                gf.save.primary_weapon.base_lv(),
                (gf.bonus_fire_rate * 100.0).round() as u32,
                gf.fatal_shields + 1,
                format_comma(gf.save.merits)
            ),
            14.0,
            WHITE_SOFT,
            font,
            k,
        );
    });
}

fn build_result_hud(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    font: &Handle<Font>,
    k: f32,
    victory: bool,
) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.05, 0.12, 0.65)),
    ));
    let modal = glass_panel(
        parent,
        (464.0, 160.0, 640.0, 390.0),
        NAVY_DEEP,
        if victory { GOLD } else { CRIMSON },
        26.0,
        3.0,
        k,
    );
    parent.commands().entity(modal).with_children(|m| {
        m.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(18.0, k),
            ..default()
        })
        .with_children(|col| {
            spawn_text(
                col,
                if victory {
                    "战役胜利 · 巨蟹号已击破!"
                } else {
                    "防线失守 · 请整备再战"
                },
                32.0,
                if victory { GOLD_BRIGHT } else { CRIMSON },
                font,
                k,
            );
            spawn_text(
                col,
                format!(
                    "本局得分 {}  ·  获得战功积分 +{}",
                    format_comma(gf.score),
                    format_comma(gf.last_merits_earned)
                ),
                19.0,
                WHITE_SOFT,
                font,
                k,
            );
            spawn_text(
                col,
                format!("剩余兵团 ×{}  ·  总战功积分 {}", gf.squad_count, format_comma(gf.save.merits)),
                16.0,
                CYAN_SOFT,
                font,
                k,
            );
            col.spawn(Node {
                margin: UiRect::top(px(16.0, k)),
                column_gap: px(24.0, k),
                ..default()
            })
            .with_children(|row| {
                let hbtn = row
                    .spawn((
                        Button,
                        Action::Gatefront(GatefrontAction::BackToHangar),
                        ButtonTone(NAVY_ROW),
                        Node {
                            width: px(190.0, k),
                            height: px(54.0, k),
                            border: UiRect::all(px(2.0, k)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(NAVY_ROW),
                        BorderColor(CYAN),
                        BorderRadius::all(px(27.0, k)),
                    ))
                    .id();
                row.commands().entity(hbtn).with_children(|b| {
                    spawn_text(b, "返回机库", 19.0, WHITE_SOFT, font, k);
                });
                let next_act = if victory {
                    GatefrontAction::NextStage
                } else {
                    GatefrontAction::StartRun
                };
                let nbtn = row
                    .spawn((
                        Button,
                        Action::Gatefront(next_act),
                        ButtonTone(GOLD_BTN),
                        Node {
                            width: px(210.0, k),
                            height: px(54.0, k),
                            border: UiRect::all(px(2.0, k)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(GOLD_BTN),
                        BorderColor(GOLD_BRIGHT),
                        BorderRadius::all(px(27.0, k)),
                    ))
                    .id();
                row.commands().entity(nbtn).with_children(|b| {
                    spawn_text(b, if victory { "挑战下一关" } else { "重新出击" }, 19.0, GOLD_INK, font, k);
                });
            });
        });
    });
}

fn build_pause_overlay(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, k: f32) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.02, 0.05, 0.12, 0.62)),
    ));
    let modal = glass_panel(parent, (554.0, 220.0, 460.0, 270.0), NAVY_DEEP, GOLD, 24.0, 2.0, k);
    parent.commands().entity(modal).with_children(|m| {
        m.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(18.0, k),
            ..default()
        })
        .with_children(|col| {
            spawn_text(col, "战斗暂停", 28.0, GOLD_BRIGHT, font, k);
            let res = col
                .spawn((
                    Button,
                    Action::Gatefront(GatefrontAction::TogglePause),
                    ButtonTone(GOLD_BTN),
                    Node {
                        width: px(220.0, k),
                        height: px(48.0, k),
                        border: UiRect::all(px(2.0, k)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(GOLD_BTN),
                    BorderColor(GOLD_BRIGHT),
                    BorderRadius::all(px(24.0, k)),
                ))
                .id();
            col.commands().entity(res).with_children(|b| {
                spawn_text(b, "继续作战", 18.0, GOLD_INK, font, k);
            });
            let quit = col
                .spawn((
                    Button,
                    Action::Gatefront(GatefrontAction::BackToHangar),
                    ButtonTone(NAVY_ROW),
                    Node {
                        width: px(220.0, k),
                        height: px(46.0, k),
                        border: UiRect::all(px(2.0, k)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(NAVY_ROW),
                    BorderColor(CYAN),
                    BorderRadius::all(px(23.0, k)),
                ))
                .id();
            col.commands().entity(quit).with_children(|b| {
                spawn_text(b, "返回机库", 17.0, WHITE_SOFT, font, k);
            });
        });
    });
}

// Live 60 FPS HUD updaters (disjoint single queries prevent Bevy B0001 conflicts completely)
#[allow(clippy::type_complexity)]
pub(super) fn animate_gatefront_hud_stats(
    s: Res<Session>,
    mut texts: Query<(
        &mut Text,
        Has<GfHudDistText>,
        Has<GfHudSquadText>,
        Has<GfHudScoreText>,
        Has<GfHudLeftBreach>,
        Has<GfHudRightBreach>,
        Has<GfHudCombo>,
        Has<GfHudAirstrikeSub>,
        Has<GfHudBossHpText>,
        Has<GfHudBossBannerText>,
    )>,
    mut bars: ParamSet<(
        Query<&mut Node, With<GfHudDistFill>>,
        Query<&mut Node, With<GfHudBossHpFill>>,
    )>,
    mut air_btn: Query<(&mut BackgroundColor, &mut BorderColor), With<GfHudAirstrikeBtn>>,
    mut vis_set: ParamSet<(
        Query<&mut Visibility, With<GfHudOverdrive>>,
        Query<&mut Visibility, With<GfHudBossBanner>>,
    )>,
) {
    if s.mode != GameMode::Gatefront || s.library_open {
        return;
    }
    let gf = &s.gatefront;
    let ready = gf.airstrike_charge >= 100.0;
    let boss_hp_pct = gf.boss.as_ref().map(|b| b.hp_percent());

    for (mut t, is_dist, is_sq, is_sc, is_lb, is_rb, is_cb, is_as, is_bhp, is_bb) in &mut texts {
        if is_dist {
            **t = format!("距{}m", gf.distance_remaining.round() as u32);
        } else if is_sq {
            **t = format!("兵团 ×{}", gf.squad_count);
        } else if is_sc {
            **t = format!("积分 {}", format_comma(gf.score));
        } else if is_lb {
            **t = format!("左路防线 {}/10", gf.left_breach);
        } else if is_rb {
            **t = format!("右路防线 {}/10", gf.right_breach);
        } else if is_cb {
            **t = format!("连击 ×{}", gf.combo);
        } else if is_as {
            **t = if ready {
                "READY!".into()
            } else {
                format!("{}%", gf.airstrike_charge.round() as u32)
            };
        } else if is_bhp {
            if let Some(pct) = boss_hp_pct {
                **t = format!("{pct}%");
            }
        } else if is_bb && !gf.airstrike_banner_text.is_empty() {
            **t = gf.airstrike_banner_text.clone();
        }
    }
    for mut n in &mut bars.p0() {
        let pct = 1.0 - (gf.distance_remaining / gf.total_distance.max(1.0)).clamp(0.0, 1.0);
        n.width = Val::Percent(pct * 100.0);
    }
    if let Some(pct) = boss_hp_pct {
        for mut n in &mut bars.p1() {
            n.width = Val::Percent(pct as f32);
        }
    }
    for (mut bg, mut bd) in &mut air_btn {
        *bg = BackgroundColor(if ready { GOLD_BTN } else { NAVY_GLASS });
        *bd = BorderColor(if ready { GOLD_BRIGHT } else { Color::srgb(0.44, 0.57, 0.73) });
    }
    for mut vis in &mut vis_set.p0() {
        *vis = if gf.overdrive_timer > 0.05 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    for mut vis in &mut vis_set.p1() {
        *vis = if gf.airstrike_banner_timer > 0.05 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn animate_gatefront_hud_projections(
    s: Res<Session>,
    layout: Res<Layout>,
    ui_scale: Res<UiScale>,
    cam_q: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    mut node_set: ParamSet<(
        Query<(&mut Node, &mut Visibility), With<GfHudTurretTag>>,
        Query<&mut Node, With<GfHudCoreReticle>>,
        Query<(&GfHudGateOverlay, &mut Node, &mut Visibility)>,
        Query<(&GfHudGateBarFill, &mut Node)>,
        Query<(&GfHudGateBar, &mut Visibility)>,
    )>,
    mut gate_txt: ParamSet<(
        Query<(&GfHudGateTitle, &mut Text)>,
        Query<(&GfHudGateSub, &mut Text)>,
    )>,
) {
    if s.mode != GameMode::Gatefront || s.library_open {
        return;
    }
    let gf = &s.gatefront;
    let ui_sc = ui_scale.0.max(0.01);
    let vw = layout.width / ui_sc;
    let vh = layout.height / ui_sc;
    let k = (vw / DESIGN_W).min(vh / DESIGN_H).max(0.35);
    let ox = (vw - DESIGN_W * k) * 0.5;
    let oy = (vh - DESIGN_H * k) * 0.5;

    let Ok((camera, cam_gt)) = cam_q.single() else {
        return;
    };
    let to_design = |world: Vec3| -> Option<(f32, f32)> {
        let p = camera.world_to_viewport(cam_gt, world).ok()?;
        Some(((p.x / ui_sc - ox) / k, (p.y / ui_sc - oy) / k))
    };

    // Project Boss left shoulder cannon weakpoint tag & chest core lock ring
    if let Some(boss) = gf.boss.as_ref() {
        if let Some((x, y)) = to_design(Vec3::new(-2.35, 7.15, BOSS_Z + 0.8)) {
            for (mut n, mut vis) in &mut node_set.p0() {
                if boss.left_turret_hp > 0.0 {
                    n.left = px((x - 122.0).clamp(120.0, DESIGN_W - 220.0), k);
                    n.top = px((y - 16.0).clamp(76.0, DESIGN_H - 120.0), k);
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
        }
        if let Some((x, y)) = to_design(Vec3::new(0.0, 3.88, BOSS_Z + 1.38)) {
            for mut n in &mut node_set.p1() {
                n.left = px(x - 38.0, k);
                n.top = px(y - 38.0, k);
            }
        }
    }

    // Project active dual holographic gate labels cleanly over the real 3D gates
    if gf.screen == GatefrontScreen::Battle {
        if let Some(g) = gf
            .gates
            .iter()
            .filter(|g| g.z < SQUAD_Z - 1.5 && g.z > -38.0)
            .max_by(|a, b| a.z.total_cmp(&b.z))
        {
            for side in 0..2 {
                let cx = if side == 0 { -2.65 } else { 2.65 };
                let panel = if side == 0 { &g.left } else { &g.right };
                if let Some((sx, sy)) = to_design(Vec3::new(cx, 2.35, g.z)) {
                    for (ov, mut n, mut vis) in &mut node_set.p2() {
                        if ov.0 == side {
                            n.left = px((sx - 100.0).clamp(40.0, DESIGN_W - 240.0), k);
                            n.top = px((sy - 46.0).clamp(80.0, DESIGN_H - 180.0), k);
                            *vis = Visibility::Visible;
                        }
                    }
                    for (tag, mut t) in &mut gate_txt.p0() {
                        if tag.0 == side {
                            **t = panel.display_headline();
                        }
                    }
                    for (tag, mut t) in &mut gate_txt.p1() {
                        if tag.0 == side {
                            **t = panel.display_sub();
                        }
                    }
                    for (tag, mut vis) in &mut node_set.p4() {
                        if tag.0 == side {
                            *vis = if !panel.is_blue() {
                                Visibility::Visible
                            } else {
                                Visibility::Hidden
                            };
                        }
                    }
                    for (tag, mut n) in &mut node_set.p3() {
                        if tag.0 == side {
                            n.width = Val::Percent(panel.conversion_ratio() * 100.0);
                        }
                    }
                }
            }
        } else {
            for (_, _, mut vis) in &mut node_set.p2() {
                *vis = Visibility::Hidden;
            }
        }
    }
}
