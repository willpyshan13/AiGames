//! True-3D PBR Isometric Arena Renderer & Deep Navy-Glass HUD for 「机甲无双」(Mecha Survivor 3D).
//! Matches all 3 approved design mockups:
//!   - `design_survivor_battle_3d.png` (wet steel deck, orbiting crimson blades, missiles, violet lightning, crystals, Boss bar, joystick)
//!   - `design_survivor_upgrade_3d.png` (3 tall sci-fi upgrade cards, gold super-weapon evolution, 6-pair legend)
//!   - `design_survivor_meta_3d.png` (Boss Golden Chest 5-Draw + Permanent Meta Talent Tree + Standard/Endless launch)

use super::*;
use crate::mecha_survivor_game::{
    EnemyKind, MechaSurvivorGame, MetaTalent, MsRunMode, MsScreen, MsSfx,
    PickupKind, ProjKind, UpgradeChoice, WeaponKind, ARENA_HALF,
};
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::render::render_asset::RenderAssetUsages;
use std::f32::consts::PI;

const DESIGN_W: f32 = 1568.0;
const DESIGN_H: f32 = 720.0;

// Unified deep steel-navy glass HUD palette
const HUD_NAVY: Color = Color::srgba(0.043, 0.092, 0.172, 0.88);
const HUD_DEEP: Color = Color::srgba(0.032, 0.068, 0.132, 0.94);
const HUD_ROW: Color = Color::srgba(0.072, 0.150, 0.262, 0.88);
const HUD_BORDER: Color = Color::srgba(0.54, 0.73, 0.92, 0.54);
const CYAN_GLOW: Color = Color::srgb(0.22, 0.78, 0.98);
const GOLD_RIM: Color = Color::srgb(0.98, 0.76, 0.16);
const VIOLET_GLOW: Color = Color::srgb(0.70, 0.38, 0.98);
const CRIMSON_HP: Color = Color::srgb(0.88, 0.22, 0.20);
const GREEN_BTN: Color = Color::srgb(0.14, 0.70, 0.36);
const GREEN_EDGE: Color = Color::srgb(0.56, 0.96, 0.70);
const TEXT_WHITE: Color = Color::srgb(0.96, 0.98, 1.0);
const TEXT_GOLD: Color = Color::srgb(1.0, 0.88, 0.44);
const TEXT_MUTED: Color = Color::srgb(0.70, 0.82, 0.92);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MechaSurvivorAction {
    BackToLibrary,
    TogglePause,
    OpenHangar,
    StartRun(MsRunMode),
    PickUpgrade(usize),
    RerollUpgrades,
    ClaimChest,
    BuyTalent(MetaTalent),
}

pub(super) fn apply_mecha_survivor_action(s: &mut Session, action: MechaSurvivorAction) {
    match action {
        MechaSurvivorAction::BackToLibrary => {
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        MechaSurvivorAction::TogglePause => s.mecha_survivor.toggle_pause(),
        MechaSurvivorAction::OpenHangar => s.mecha_survivor.open_hangar(),
        MechaSurvivorAction::StartRun(mode) => s.mecha_survivor.start_run(mode),
        MechaSurvivorAction::PickUpgrade(i) => s.mecha_survivor.pick_upgrade(i),
        MechaSurvivorAction::RerollUpgrades => s.mecha_survivor.reroll_choices(),
        MechaSurvivorAction::ClaimChest => s.mecha_survivor.claim_boss_chest(),
        MechaSurvivorAction::BuyTalent(t) => {
            let _ = s.mecha_survivor.buy_talent(t);
        }
    }
    if s.mecha_survivor.save_dirty {
        s.mecha_survivor.save_dirty = false;
        s.persist_mecha_survivor();
    }
    if s.mecha_survivor.ui_dirty {
        s.mecha_survivor.ui_dirty = false;
        s.ui_dirty = true;
    }
}

#[derive(Resource)]
pub(super) struct MechaSurvivorAssets {
    cube: Handle<Mesh>,
    cyl: Handle<Mesh>,
    sphere: Handle<Mesh>,
    cone: Handle<Mesh>,
    quad: Handle<Mesh>,
    ico_star: Handle<Image>,
    mat_deck: Handle<StandardMaterial>,
    mat_crate: Handle<StandardMaterial>,
    mat_hazard: Handle<StandardMaterial>,
    mat_blade_ring: Handle<StandardMaterial>,
    mat_blade_glow: Handle<StandardMaterial>,
    mat_hero_blue: Handle<StandardMaterial>,
    mat_hero_white: Handle<StandardMaterial>,
    mat_hero_orange: Handle<StandardMaterial>,
    mat_hero_visor: Handle<StandardMaterial>,
    mat_drone: Handle<StandardMaterial>,
    mat_enemy_dark: Handle<StandardMaterial>,
    mat_enemy_spider: Handle<StandardMaterial>,
    mat_enemy_tank: Handle<StandardMaterial>,
    mat_enemy_elite: Handle<StandardMaterial>,
    mat_boss_red: Handle<StandardMaterial>,
    mat_boss_metal: Handle<StandardMaterial>,
    mat_eye_red: Handle<StandardMaterial>,
    mat_hit_flash: Handle<StandardMaterial>,
    mat_missile: Handle<StandardMaterial>,
    mat_trail: Handle<StandardMaterial>,
    mat_drone_bolt: Handle<StandardMaterial>,
    mat_enemy_orb: Handle<StandardMaterial>,
    mat_lightning: Handle<StandardMaterial>,
    mat_laser: Handle<StandardMaterial>,
    mat_fire_pool: Handle<StandardMaterial>,
    mat_explosion: Handle<StandardMaterial>,
    mat_xp_cyan: Handle<StandardMaterial>,
    mat_xp_green: Handle<StandardMaterial>,
    mat_xp_gold: Handle<StandardMaterial>,
    mat_coin: Handle<StandardMaterial>,
    mat_magnet: Handle<StandardMaterial>,
    mat_medkit: Handle<StandardMaterial>,
    mat_chest: Handle<StandardMaterial>,
}

#[derive(Resource)]
pub(super) struct MechaSurvivorSfxBank {
    missile: Handle<AudioSource>,
    lightning: Handle<AudioSource>,
    laser: Handle<AudioSource>,
    explosion: Handle<AudioSource>,
    gem: Handle<AudioSource>,
    magnet: Handle<AudioSource>,
    levelup: Handle<AudioSource>,
    hit: Handle<AudioSource>,
    victory: Handle<AudioSource>,
}

#[derive(Resource, Default)]
pub(super) struct MechaSurvivorInputState {
    built_static: bool,
    joystick_active: bool,
    joystick_origin: Vec2,
    move_vec: Vec2,
    active_touch: Option<u64>,
}

#[derive(Component)]
pub(super) struct MsWorldRoot;
#[derive(Component)]
pub(super) struct MsDynRoot;
#[derive(Component)]
pub(super) struct MsHudTimer;
#[derive(Component)]
pub(super) struct MsHudKills;
#[derive(Component)]
pub(super) struct MsHudCoins;
#[derive(Component)]
pub(super) struct MsHudXpFill;
#[derive(Component)]
pub(super) struct MsHudBossFill;

fn hash2(x: u32, y: u32) -> f32 {
    let mut n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}

fn linear_sampler(repeat: bool) -> ImageSampler {
    let mode = if repeat { ImageAddressMode::Repeat } else { ImageAddressMode::ClampToEdge };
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

/// Dark wet riveted industrial steel deck with steel grates & yellow hazard stripes.
fn build_steel_deck_tex() -> Image {
    let s = 256u32;
    let mut d = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let seam = x % 64 < 3 || y % 64 < 3;
            let noise = (hash2(x / 2, y / 2) - 0.5) * 14.0;
            let puddle = (hash2(x / 24, y / 24) > 0.72) as u8;
            let is_grate = (x >= 16 && x < 48 && y >= 144 && y < 176) && (x % 6 < 3 || y % 6 < 2);
            let is_hazard = y >= 120 && y < 128 && ((x + y) / 10) % 2 == 0;
            let (mut r, mut g, mut b) = if is_hazard {
                (168.0 + noise, 132.0 + noise * 0.8, 36.0)
            } else if is_grate {
                (22.0, 26.0, 32.0)
            } else if seam {
                (28.0, 34.0, 42.0)
            } else {
                let wet = if puddle > 0 { 10.0 } else { 0.0 };
                (52.0 + noise + wet, 60.0 + noise + wet, 70.0 + noise + wet * 1.4)
            };
            // Subtle rivets in plate corners
            let lx = x % 64;
            let ly = y % 64;
            if (lx == 7 || lx == 57) && (ly == 7 || ly == 57) {
                r += 24.0; g += 26.0; b += 28.0;
            }
            d.extend_from_slice(&[
                r.clamp(12.0, 220.0) as u8,
                g.clamp(14.0, 225.0) as u8,
                b.clamp(18.0, 232.0) as u8,
                255,
            ]);
        }
    }
    rgba_image(s, s, d, true)
}

/// Blazing crimson-orange energy blade ring slash texture.
fn build_blade_ring_tex() -> Image {
    let s = 128u32;
    let mut d = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let dx = (x as f32 / s as f32 - 0.5) * 2.0;
            let dy = (y as f32 / s as f32 - 0.5) * 2.0;
            let r = (dx * dx + dy * dy).sqrt();
            let ring = (-((r - 0.82).abs() / 0.11).powi(2)).exp();
            let core = (-((r - 0.82).abs() / 0.035).powi(2)).exp();
            let a = (ring * 0.72 + core * 0.28).clamp(0.0, 0.92);
            let rr = 255u8;
            let gg = (84.0 + core * 150.0).clamp(0.0, 255.0) as u8;
            let bb = (36.0 + core * 120.0).clamp(0.0, 255.0) as u8;
            d.extend_from_slice(&[rr, gg, bb, (a * 255.0) as u8]);
        }
    }
    rgba_image(s, s, d, false)
}

fn build_glow_disc_tex(rgb: [u8; 3]) -> Image {
    let s = 96u32;
    let mut d = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let dx = (x as f32 / s as f32 - 0.5) * 2.0;
            let dy = (y as f32 / s as f32 - 0.5) * 2.0;
            let r = (dx * dx + dy * dy).sqrt();
            let a = if r >= 1.0 { 0.0 } else { (1.0 - r).powf(1.85).clamp(0.0, 1.0) };
            d.extend_from_slice(&[rgb[0], rgb[1], rgb[2], (a * 255.0) as u8]);
        }
    }
    rgba_image(s, s, d, false)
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
            let mut inside = false;
            let mut j = 9;
            for i in 0..10 {
                let (xi, yi) = pts[i];
                let (xj, yj) = pts[j];
                if ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi + 1e-6) + xi) {
                    inside = !inside;
                }
                j = i;
            }
            if inside {
                // Pure white star mask so ImageNode.color tints gold / violet / cyan accurately!
                d.extend_from_slice(&[255, 255, 255, 255]);
            } else {
                d.extend_from_slice(&[0, 0, 0, 0]);
            }
        }
    }
    rgba_image(s, s, d, false)
}

fn synth_wav(f0: f32, f1: f32, secs: f32, vol: f32, harm: f32) -> AudioSource {
    let sr = 22_050u32;
    let n = (sr as f32 * secs) as usize;
    let mut wav = Vec::with_capacity(44 + n * 2);
    let db = (n * 2) as u32;
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + db).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&sr.to_le_bytes());
    wav.extend_from_slice(&(sr * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&db.to_le_bytes());
    let mut ph = 0.0f32;
    for i in 0..n {
        let t = i as f32 / n as f32;
        ph += 2.0 * PI * (f0 + (f1 - f0) * t.powf(0.6)) / sr as f32;
        let env = (1.0 - t).powf(1.8) * (t * 28.0).min(1.0);
        let s = (ph.sin() + (ph * 2.1).sin() * harm) * env * vol;
        wav.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes());
    }
    AudioSource { bytes: wav.into() }
}

pub(super) fn setup_mecha_survivor_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    let tex_deck = images.add(build_steel_deck_tex());
    let tex_ring = images.add(build_blade_ring_tex());
    let tex_fire = images.add(build_glow_disc_tex([255, 118, 36]));
    let tex_exp = images.add(build_glow_disc_tex([255, 192, 68]));
    let ico_star = images.add(build_star_icon_tex());

    commands.insert_resource(MechaSurvivorAssets {
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        cyl: meshes.add(Cylinder::new(0.5, 1.0)),
        sphere: meshes.add(Sphere::new(0.5)),
        cone: meshes.add(Cone::new(0.5, 1.0)),
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        ico_star,
        mat_deck: materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.90, 0.96),
            base_color_texture: Some(tex_deck),
            perceptual_roughness: 0.72,
            metallic: 0.25,
            uv_transform: bevy::math::Affine2::from_scale(Vec2::splat(11.0)),
            ..default()
        }),
        mat_crate: materials.add(StandardMaterial {
            base_color: Color::srgb(0.24, 0.30, 0.32),
            metallic: 0.45,
            perceptual_roughness: 0.56,
            ..default()
        }),
        mat_hazard: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.68, 0.16),
            perceptual_roughness: 0.62,
            ..default()
        }),
        mat_blade_ring: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.48, 0.24, 0.88),
            base_color_texture: Some(tex_ring),
            emissive: LinearRgba::new(2.8, 0.9, 0.3, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        mat_blade_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.42, 0.20),
            emissive: LinearRgba::new(4.2, 1.2, 0.35, 1.0),
            unlit: true,
            ..default()
        }),
        mat_hero_blue: materials.add(StandardMaterial { base_color: Color::srgb(0.18, 0.44, 0.86), metallic: 0.52, perceptual_roughness: 0.32, ..default() }),
        mat_hero_white: materials.add(StandardMaterial { base_color: Color::srgb(0.90, 0.93, 0.98), metallic: 0.28, perceptual_roughness: 0.38, ..default() }),
        mat_hero_orange: materials.add(StandardMaterial { base_color: Color::srgb(0.96, 0.52, 0.16), emissive: LinearRgba::new(0.4, 0.15, 0.02, 1.0), metallic: 0.35, ..default() }),
        mat_hero_visor: materials.add(StandardMaterial { base_color: Color::srgb(0.38, 0.92, 1.0), emissive: LinearRgba::new(2.5, 4.5, 5.2, 1.0), unlit: true, ..default() }),
        mat_drone: materials.add(StandardMaterial { base_color: Color::srgb(0.24, 0.72, 0.96), emissive: LinearRgba::new(0.5, 1.4, 2.2, 1.0), metallic: 0.5, perceptual_roughness: 0.28, ..default() }),
        mat_enemy_dark: materials.add(StandardMaterial { base_color: Color::srgb(0.24, 0.26, 0.32), metallic: 0.55, perceptual_roughness: 0.42, ..default() }),
        mat_enemy_spider: materials.add(StandardMaterial { base_color: Color::srgb(0.30, 0.22, 0.28), metallic: 0.60, perceptual_roughness: 0.38, ..default() }),
        mat_enemy_tank: materials.add(StandardMaterial { base_color: Color::srgb(0.34, 0.38, 0.44), metallic: 0.72, perceptual_roughness: 0.36, ..default() }),
        mat_enemy_elite: materials.add(StandardMaterial { base_color: Color::srgb(0.68, 0.24, 0.56), emissive: LinearRgba::new(0.5, 0.1, 0.35, 1.0), metallic: 0.65, ..default() }),
        mat_boss_red: materials.add(StandardMaterial { base_color: Color::srgb(0.68, 0.18, 0.18), metallic: 0.68, perceptual_roughness: 0.34, ..default() }),
        mat_boss_metal: materials.add(StandardMaterial { base_color: Color::srgb(0.28, 0.30, 0.34), metallic: 0.80, perceptual_roughness: 0.32, ..default() }),
        mat_eye_red: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.26, 0.22), emissive: LinearRgba::new(4.2, 0.6, 0.4, 1.0), unlit: true, ..default() }),
        mat_hit_flash: materials.add(StandardMaterial { base_color: Color::WHITE, emissive: LinearRgba::new(3.5, 3.5, 3.5, 1.0), unlit: true, ..default() }),
        mat_missile: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.66, 0.22), emissive: LinearRgba::new(3.2, 1.5, 0.35, 1.0), unlit: true, ..default() }),
        mat_trail: materials.add(StandardMaterial { base_color: Color::srgba(1.0, 0.78, 0.48, 0.65), emissive: LinearRgba::new(1.2, 0.6, 0.2, 1.0), alpha_mode: AlphaMode::Blend, unlit: true, ..default() }),
        mat_drone_bolt: materials.add(StandardMaterial { base_color: Color::srgb(0.42, 0.94, 1.0), emissive: LinearRgba::new(1.8, 4.0, 4.8, 1.0), unlit: true, ..default() }),
        mat_enemy_orb: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.32, 0.28), emissive: LinearRgba::new(4.0, 0.6, 0.4, 1.0), unlit: true, ..default() }),
        mat_lightning: materials.add(StandardMaterial { base_color: Color::srgb(0.84, 0.56, 1.0), emissive: LinearRgba::new(2.8, 1.2, 5.2, 1.0), unlit: true, ..default() }),
        mat_laser: materials.add(StandardMaterial { base_color: Color::srgb(0.68, 0.96, 1.0), emissive: LinearRgba::new(2.4, 4.6, 5.4, 1.0), unlit: true, ..default() }),
        mat_fire_pool: materials.add(StandardMaterial { base_color: Color::srgba(1.0, 0.46, 0.16, 0.72), base_color_texture: Some(tex_fire), emissive: LinearRgba::new(2.4, 0.8, 0.2, 1.0), alpha_mode: AlphaMode::Blend, unlit: true, cull_mode: None, ..default() }),
        mat_explosion: materials.add(StandardMaterial { base_color: Color::srgba(1.0, 0.78, 0.28, 0.86), base_color_texture: Some(tex_exp), emissive: LinearRgba::new(3.2, 1.8, 0.4, 1.0), alpha_mode: AlphaMode::Blend, unlit: true, cull_mode: None, ..default() }),
        mat_xp_cyan: materials.add(StandardMaterial { base_color: Color::srgb(0.28, 0.92, 1.0), emissive: LinearRgba::new(1.1, 3.2, 4.0, 1.0), unlit: true, ..default() }),
        mat_xp_green: materials.add(StandardMaterial { base_color: Color::srgb(0.26, 0.98, 0.58), emissive: LinearRgba::new(0.8, 3.4, 1.8, 1.0), unlit: true, ..default() }),
        mat_xp_gold: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.84, 0.22), emissive: LinearRgba::new(3.2, 2.2, 0.5, 1.0), unlit: true, ..default() }),
        mat_coin: materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.80, 0.18), metallic: 0.75, perceptual_roughness: 0.24, ..default() }),
        mat_magnet: materials.add(StandardMaterial { base_color: Color::srgb(0.36, 0.78, 1.0), emissive: LinearRgba::new(1.2, 2.8, 4.5, 1.0), unlit: true, ..default() }),
        mat_medkit: materials.add(StandardMaterial { base_color: Color::srgb(0.28, 0.94, 0.48), emissive: LinearRgba::new(0.6, 2.6, 1.0, 1.0), unlit: true, ..default() }),
        mat_chest: materials.add(StandardMaterial { base_color: Color::srgb(0.98, 0.74, 0.14), emissive: LinearRgba::new(1.4, 0.9, 0.15, 1.0), metallic: 0.72, perceptual_roughness: 0.26, ..default() }),
    });
    commands.insert_resource(MechaSurvivorInputState::default());
    commands.insert_resource(MechaSurvivorSfxBank {
        missile: audio.add(synth_wav(380.0, 160.0, 0.09, 0.16, 0.2)),
        lightning: audio.add(synth_wav(920.0, 260.0, 0.08, 0.14, 0.45)),
        laser: audio.add(synth_wav(740.0, 420.0, 0.14, 0.18, 0.32)),
        explosion: audio.add(synth_wav(150.0, 48.0, 0.18, 0.22, 0.24)),
        gem: audio.add(synth_wav(680.0, 1120.0, 0.07, 0.14, 0.16)),
        magnet: audio.add(synth_wav(320.0, 1280.0, 0.32, 0.22, 0.3)),
        levelup: audio.add(synth_wav(440.0, 880.0, 0.26, 0.22, 0.28)),
        hit: audio.add(synth_wav(200.0, 80.0, 0.12, 0.22, 0.18)),
        victory: audio.add(synth_wav(440.0, 990.0, 0.48, 0.26, 0.34)),
    });
}

fn spawn_arena(commands: &mut Commands, a: &MechaSurvivorAssets) {
    commands
        .spawn((
            MsWorldRoot,
            Transform::default(),
            GlobalTransform::default(),
            Visibility::Visible,
            InheritedVisibility::default(),
            ViewVisibility::default(),
        ))
        .with_children(|root| {
            // Wet dark riveted industrial steel deck
            root.spawn((
                Mesh3d(a.quad.clone()),
                MeshMaterial3d(a.mat_deck.clone()),
                Transform::from_xyz(0.0, 0.0, 0.0)
                    .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                    .with_scale(Vec3::new(ARENA_HALF * 2.6, ARENA_HALF * 2.6, 1.0)),
            ));

            // Armored industrial crates & yellow tactical barriers around outer lane
            for (cx, cz, sx, sz) in [
                (-11.5, -5.5, 1.8, 1.6), (-12.2, 2.2, 2.2, 1.4), (11.8, -4.8, 1.9, 1.7),
                (12.6, 4.5, 2.0, 1.6), (-6.2, -10.5, 2.4, 1.4), (6.5, -9.8, 2.2, 1.4),
                (-16.0, -10.0, 2.6, 2.0), (16.5, -11.0, 2.6, 2.0),
            ] {
                root.spawn((
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.mat_crate.clone()),
                    Transform::from_xyz(cx, 0.68, cz).with_scale(Vec3::new(sx, 1.36, sz)),
                ));
                root.spawn((
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.mat_hazard.clone()),
                    Transform::from_xyz(cx, 1.38, cz).with_scale(Vec3::new(sx * 0.88, 0.12, sz * 0.25)),
                ));
            }

            // Dramatic cool steel ambient + warm rim directional lights
            root.spawn((
                DirectionalLight { color: Color::srgb(0.84, 0.92, 1.0), illuminance: 3900.0, shadows_enabled: true, ..default() },
                Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.65, -0.82, 0.0)),
            ));
            root.spawn((
                DirectionalLight { color: Color::srgb(1.0, 0.64, 0.36), illuminance: 1850.0, shadows_enabled: false, ..default() },
                Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, -1.8, -0.45, 0.0)),
            ));
            root.spawn((
                DirectionalLight { color: Color::srgb(0.46, 0.72, 1.0), illuminance: 1200.0, shadows_enabled: false, ..default() },
                Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 2.4, -0.5, 0.0)),
            ));

            root.spawn((
                MsDynRoot,
                Transform::default(),
                GlobalTransform::default(),
                Visibility::Visible,
                InheritedVisibility::default(),
                ViewVisibility::default(),
            ));
        });
}

fn spawn_hero_mech(root: &mut ChildSpawnerCommands, a: &MechaSurvivorAssets, g: &MechaSurvivorGame) {
    let hp = g.hero.pos;
    let yaw = g.hero.facing.x.atan2(-g.hero.facing.y);
    let bob = (g.hero.walk_phase.sin().abs()) * 0.12;
    let flash = g.hero.invuln > 0.38;

    root.spawn((
        Transform::from_xyz(hp.x, bob, -hp.y).with_rotation(Quat::from_rotation_y(yaw)),
        GlobalTransform::default(),
        Visibility::Visible,
        InheritedVisibility::default(),
        ViewVisibility::default(),
    ))
    .with_children(|m| {
        let m_blue = if flash { a.mat_hit_flash.clone() } else { a.mat_hero_blue.clone() };
        let m_white = if flash { a.mat_hit_flash.clone() } else { a.mat_hero_white.clone() };
        // Legs
        let swing = g.hero.walk_phase.sin() * 0.28;
        for sx in [-0.42f32, 0.42] {
            m.spawn((
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(m_blue.clone()),
                Transform::from_xyz(sx, 0.52, sx.signum() * swing).with_scale(Vec3::new(0.38, 1.04, 0.44)),
            ));
        }
        // Beefy heroic torso
        m.spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(m_white.clone()),
            Transform::from_xyz(0.0, 1.44, 0.0).with_scale(Vec3::new(1.18, 1.12, 0.88)),
        ));
        // Cobalt shoulder pauldrons & orange twin missile pods
        for sx in [-0.82f32, 0.82] {
            m.spawn((
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(m_blue.clone()),
                Transform::from_xyz(sx, 1.72, 0.0).with_scale(Vec3::new(0.52, 0.58, 0.72)),
            ));
            m.spawn((
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.mat_hero_orange.clone()),
                Transform::from_xyz(sx * 0.82, 2.24, -0.05).with_scale(Vec3::new(0.42, 0.40, 0.66)),
            ));
        }
        // Helmet & glowing cyan visor
        m.spawn((
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(m_white),
            Transform::from_xyz(0.0, 2.18, 0.06).with_scale(Vec3::splat(0.68)),
        ));
        m.spawn((
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.mat_hero_visor.clone()),
            Transform::from_xyz(0.0, 2.18, 0.34).with_scale(Vec3::new(0.44, 0.16, 0.12)),
        ));
        // Dual heavy arm cannons
        for sx in [-0.94f32, 0.94] {
            m.spawn((
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.mat_boss_metal.clone()),
                Transform::from_xyz(sx, 1.28, 0.48)
                    .with_rotation(Quat::from_rotation_x(PI * 0.5))
                    .with_scale(Vec3::new(0.22, 0.86, 0.22)),
            ));
        }
    });

    // Flanking cyan combat drones
    if g.hero.weapons[WeaponKind::Drone.idx()] > 0 {
        for side in [-1.0f32, 1.0] {
            let dy = 1.65 + (g.clock * 3.8 + side).sin() * 0.16;
            root.spawn((
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.mat_drone.clone()),
                Transform::from_xyz(hp.x + side * 1.9, dy, -hp.y).with_scale(Vec3::new(0.68, 0.32, 0.78)),
            ));
        }
    }
}

pub(super) fn sync_mecha_survivor_3d(
    mut commands: Commands,
    s: Res<Session>,
    assets: Option<Res<MechaSurvivorAssets>>,
    mut st: ResMut<MechaSurvivorInputState>,
    world_q: Query<Entity, With<MsWorldRoot>>,
    dyn_q: Query<Entity, With<MsDynRoot>>,
) {
    let Some(a) = assets else { return };
    if s.mode != GameMode::MechaSurvivor || s.library_open {
        for e in &world_q { commands.entity(e).despawn(); }
        st.built_static = false;
        return;
    }
    if !st.built_static {
        for e in &world_q { commands.entity(e).despawn(); }
        spawn_arena(&mut commands, &a);
        st.built_static = true;
        return;
    }
    let Ok(dyn_root) = dyn_q.single() else { return };
    commands.entity(dyn_root).despawn_related::<Children>();
    let g = &s.mecha_survivor;

    commands.entity(dyn_root).with_children(|root| {
        // 1. Orbiting Plasma Blade Ring & 6 Blades
        if g.hero.weapons[WeaponKind::Blade.idx()] > 0 {
            let lv = g.hero.weapons[WeaponKind::Blade.idx()];
            let evo = g.hero.evolved[WeaponKind::Blade.idx()];
            let count = if evo { 6 } else { (1 + lv as usize).min(5) };
            let orbit_r = (if evo { 3.9 } else { 3.0 }) * g.area_mult();
            root.spawn((
                Mesh3d(a.quad.clone()),
                MeshMaterial3d(a.mat_blade_ring.clone()),
                Transform::from_xyz(g.hero.pos.x, 0.92, -g.hero.pos.y)
                    .with_rotation(Quat::from_rotation_x(-PI * 0.5) * Quat::from_rotation_z(-g.blade_angle))
                    .with_scale(Vec3::splat(orbit_r * 2.38)),
            ));
            for bi in 0..count {
                let ang = g.blade_angle + (bi as f32 / count as f32) * 2.0 * PI;
                let bx = g.hero.pos.x + ang.cos() * orbit_r;
                let bz = -(g.hero.pos.y + ang.sin() * orbit_r);
                root.spawn((
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.mat_blade_glow.clone()),
                    Transform::from_xyz(bx, 0.96, bz)
                        .with_rotation(Quat::from_rotation_y(ang))
                        .with_scale(Vec3::new(1.38, 0.14, 0.34)),
                ));
            }
        }

        // 2. Hero Mech & Drones
        spawn_hero_mech(root, &a, g);

        // 3. Fire Pools
        for fp in &g.fire_pools {
            root.spawn((
                Mesh3d(a.quad.clone()),
                MeshMaterial3d(a.mat_fire_pool.clone()),
                Transform::from_xyz(fp.pos.x, 0.08, -fp.pos.y)
                    .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                    .with_scale(Vec3::splat(fp.radius * 2.0)),
            ));
        }

        // 4. Enemies & Towering Crimson Siege Boss
        for e in &g.enemies {
            let ex = e.pos.x;
            let ez = -e.pos.y;
            let bob = (e.walk_phase.sin().abs()) * 0.08;
            let flash = e.hit_flash > 0.25;
            match e.kind {
                EnemyKind::Boss => {
                    let mb = if flash { a.mat_hit_flash.clone() } else { a.mat_boss_red.clone() };
                    root.spawn((
                        Transform::from_xyz(ex, bob, ez),
                        GlobalTransform::default(),
                        Visibility::Visible,
                        InheritedVisibility::default(),
                        ViewVisibility::default(),
                    ))
                    .with_children(|b| {
                        // 4 heavy spider legs
                        for (lx, lz) in [(-1.4, -1.2), (1.4, -1.2), (-1.4, 1.2), (1.4, 1.2)] {
                            b.spawn((
                                Mesh3d(a.cube.clone()),
                                MeshMaterial3d(a.mat_boss_metal.clone()),
                                Transform::from_xyz(lx, 0.85, lz).with_scale(Vec3::new(0.55, 1.7, 0.55)),
                            ));
                        }
                        // Massive crimson hull
                        b.spawn((
                            Mesh3d(a.cube.clone()),
                            MeshMaterial3d(mb.clone()),
                            Transform::from_xyz(0.0, 2.05, 0.0).with_scale(Vec3::new(2.55, 1.45, 2.35)),
                        ));
                        // Dual shoulder cannons & glowing red core eye
                        for sx in [-1.15f32, 1.15] {
                            b.spawn((
                                Mesh3d(a.cyl.clone()),
                                MeshMaterial3d(a.mat_boss_metal.clone()),
                                Transform::from_xyz(sx, 2.95, 0.45)
                                    .with_rotation(Quat::from_rotation_x(PI * 0.5))
                                    .with_scale(Vec3::new(0.38, 1.85, 0.38)),
                            ));
                        }
                        b.spawn((
                            Mesh3d(a.sphere.clone()),
                            MeshMaterial3d(a.mat_eye_red.clone()),
                            Transform::from_xyz(0.0, 2.05, 1.22).with_scale(Vec3::splat(0.55)),
                        ));
                    });
                }
                _ => {
                    let body_m = if flash {
                        a.mat_hit_flash.clone()
                    } else {
                        match e.kind {
                            EnemyKind::Swarmer => a.mat_enemy_dark.clone(),
                            EnemyKind::Spider => a.mat_enemy_spider.clone(),
                            EnemyKind::Tank => a.mat_enemy_tank.clone(),
                            EnemyKind::Elite => a.mat_enemy_elite.clone(),
                            EnemyKind::Boss => a.mat_boss_red.clone(),
                        }
                    };
                    let sc = e.radius * 1.65;
                    let yaw_e = (g.hero.pos.x - e.pos.x).atan2(-(g.hero.pos.y - e.pos.y));
                    root.spawn((
                        Transform::from_xyz(ex, e.radius * 0.72 + bob, ez)
                            .with_rotation(Quat::from_rotation_y(yaw_e)),
                        GlobalTransform::default(),
                        Visibility::Visible,
                        InheritedVisibility::default(),
                        ViewVisibility::default(),
                    ))
                    .with_children(|sp| {
                        // Armored carapace body
                        sp.spawn((
                            Mesh3d(a.sphere.clone()),
                            MeshMaterial3d(body_m.clone()),
                            Transform::from_scale(Vec3::new(sc, sc * 0.68, sc * 1.12)),
                        ));
                        // 4 mechanical spider legs for crisp insectoid silhouette!
                        let leg_spread = e.radius * 1.15;
                        for (lx, lz, rot_z) in [
                            (-leg_spread, -0.25, 0.55f32),
                            (leg_spread, -0.25, -0.55),
                            (-leg_spread, 0.28, 0.55),
                            (leg_spread, 0.28, -0.55),
                        ] {
                            sp.spawn((
                                Mesh3d(a.cube.clone()),
                                MeshMaterial3d(a.mat_boss_metal.clone()),
                                Transform::from_xyz(lx * 0.75, -0.14, lz)
                                    .with_rotation(Quat::from_rotation_z(rot_z))
                                    .with_scale(Vec3::new(e.radius * 0.95, 0.12, 0.14)),
                            ));
                        }
                        // Twin glowing red eyes facing the hero mech
                        for sx in [-0.18f32, 0.18] {
                            sp.spawn((
                                Mesh3d(a.sphere.clone()),
                                MeshMaterial3d(a.mat_eye_red.clone()),
                                Transform::from_xyz(sx * e.radius * 1.8, 0.12 * e.radius, e.radius * 0.78)
                                    .with_scale(Vec3::splat(e.radius * 0.28)),
                            ));
                        }
                    });
                }
            }
        }

        // 5. Projectiles & Homing Missile Trails
        for p in &g.projectiles {
            let (mat, sc) = match p.kind {
                ProjKind::Missile => (a.mat_missile.clone(), Vec3::new(0.30, 0.26, 0.66)),
                ProjKind::DroneBolt => (a.mat_drone_bolt.clone(), Vec3::splat(0.32)),
                ProjKind::BombShell => (a.mat_hero_orange.clone(), Vec3::splat(0.56)),
                ProjKind::EnemyOrb => (a.mat_enemy_orb.clone(), Vec3::splat(0.52)),
            };
            root.spawn((
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(p.pos.x, 1.05, -p.pos.y).with_scale(sc),
            ));
            for (ti, tp) in p.trail.iter().enumerate() {
                let s_k = 0.14 + ti as f32 * 0.04;
                root.spawn((
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(a.mat_trail.clone()),
                    Transform::from_xyz(tp.x, 1.02, -tp.y).with_scale(Vec3::splat(s_k)),
                ));
            }
        }

        // 6. Violet Chain Lightning Arcs
        for arc in &g.lightnings {
            for w in arc.pts.windows(2) {
                let a0 = Vec3::new(w[0].x, 1.15, -w[0].y);
                let b0 = Vec3::new(w[1].x, 1.15, -w[1].y);
                let diff = b0 - a0;
                let len = diff.length();
                if len < 0.05 { continue; }
                let mid = (a0 + b0) * 0.5;
                let yaw = diff.x.atan2(diff.z);
                root.spawn((
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.mat_lightning.clone()),
                    Transform::from_translation(mid)
                        .with_rotation(Quat::from_rotation_y(yaw))
                        .with_scale(Vec3::new(0.10, 0.10, len)),
                ));
                root.spawn((
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.mat_hit_flash.clone()),
                    Transform::from_translation(mid + Vec3::new(0.0, 0.04, 0.0))
                        .with_rotation(Quat::from_rotation_y(yaw))
                        .with_scale(Vec3::new(0.04, 0.04, len)),
                ));
            }
        }

        // 7. Piercing Laser Beams
        for l in &g.lasers {
            let dir = Vec2::new(l.angle.cos(), l.angle.sin());
            let mid = l.origin + dir * (l.len * 0.5);
            root.spawn((
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.mat_laser.clone()),
                Transform::from_xyz(mid.x, 1.1, -mid.y)
                    .with_rotation(Quat::from_rotation_y(-l.angle))
                    .with_scale(Vec3::new(l.len, l.width * 0.35, l.width)),
            ));
        }

        // 8. Pickups: Cyan/Emerald/Gold XP Crystals, Coins, Magnet Globe, Medkit, Boss Chest
        for pk in &g.pickups {
            let bob = 0.42 + (pk.phase.sin() * 0.12);
            let (mesh, mat, sc) = match pk.kind {
                PickupKind::XpCyan => (a.cone.clone(), a.mat_xp_cyan.clone(), Vec3::new(0.36, 0.58, 0.36)),
                PickupKind::XpGreen => (a.cone.clone(), a.mat_xp_green.clone(), Vec3::new(0.42, 0.68, 0.42)),
                PickupKind::XpGold => (a.cone.clone(), a.mat_xp_gold.clone(), Vec3::new(0.50, 0.80, 0.50)),
                PickupKind::Coin => (a.cyl.clone(), a.mat_coin.clone(), Vec3::new(0.45, 0.14, 0.45)),
                PickupKind::MagnetGlobe => (a.sphere.clone(), a.mat_magnet.clone(), Vec3::splat(0.68)),
                PickupKind::Medkit => (a.cube.clone(), a.mat_medkit.clone(), Vec3::splat(0.58)),
                PickupKind::BossChest => (a.cube.clone(), a.mat_chest.clone(), Vec3::new(1.15, 0.85, 0.90)),
            };
            root.spawn((
                Mesh3d(mesh),
                MeshMaterial3d(mat),
                Transform::from_xyz(pk.pos.x, bob, -pk.pos.y)
                    .with_rotation(Quat::from_rotation_y(pk.phase))
                    .with_scale(sc),
            ));
        }

        // 9. Explosions
        for fx in &g.explosions {
            let prog = 1.0 - (fx.life / fx.max_life).clamp(0.0, 1.0);
            let r = fx.radius * (0.65 + prog * 0.72);
            root.spawn((
                Mesh3d(a.quad.clone()),
                MeshMaterial3d(a.mat_explosion.clone()),
                Transform::from_xyz(fx.pos.x, 0.35 + prog * 0.2, -fx.pos.y)
                    .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                    .with_scale(Vec3::splat(r * 2.1)),
            ));
        }
    });
}

pub(super) fn update_mecha_survivor_camera(
    g: &MechaSurvivorGame,
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
) {
    camera.viewport = None;
    camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.08, 0.11, 0.16));
    ambient.color = Color::srgb(0.76, 0.86, 1.0);
    ambient.brightness = 360.0;
    *projection = Projection::Perspective(PerspectiveProjection {
        fov: 0.68,
        near: 0.2,
        far: 180.0,
        ..default()
    });
    let sx = if g.screen_shake > 0.0 { (g.clock * 48.0).sin() * g.screen_shake * 0.35 } else { 0.0 };
    let sz = if g.screen_shake > 0.0 { (g.clock * 54.0).cos() * g.screen_shake * 0.28 } else { 0.0 };
    let tx = g.hero.pos.x + sx;
    let tz = -g.hero.pos.y + sz;
    let eye = Vec3::new(tx, 16.5, tz + 14.5);
    *transform = Transform::from_translation(eye).looking_at(Vec3::new(tx, 0.6, tz), Vec3::Y);
}

pub(super) fn mecha_survivor_input(
    mut s: ResMut<Session>,
    mut st: ResMut<MechaSurvivorInputState>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if s.mode != GameMode::MechaSurvivor || s.library_open {
        st.move_vec = Vec2::ZERO;
        return;
    }
    if keys.just_pressed(KeyCode::Space) {
        s.mecha_survivor.toggle_pause();
    }
    if s.mecha_survivor.screen == MsScreen::LevelUp {
        if keys.just_pressed(KeyCode::Digit1) { s.mecha_survivor.pick_upgrade(0); }
        if keys.just_pressed(KeyCode::Digit2) { s.mecha_survivor.pick_upgrade(1); }
        if keys.just_pressed(KeyCode::Digit3) { s.mecha_survivor.pick_upgrade(2); }
    }
    let mut mv = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { mv.y += 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { mv.y -= 1.0; }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { mv.x -= 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { mv.x += 1.0; }

    if let Ok(window) = windows.single() {
        if let Some(cursor) = window.cursor_position() {
            if mouse.just_pressed(MouseButton::Left) && cursor.y > 90.0 && s.mecha_survivor.screen == MsScreen::Playing {
                st.joystick_active = true;
                st.joystick_origin = cursor;
            }
            if st.joystick_active && mouse.pressed(MouseButton::Left) {
                let d = cursor - st.joystick_origin;
                if d.length() > 6.0 {
                    mv = Vec2::new(d.x, -d.y).clamp_length_max(70.0) / 70.0;
                }
            }
            if mouse.just_released(MouseButton::Left) {
                st.joystick_active = false;
            }
        }
    }
    for t in touches.iter_just_pressed() {
        if t.position().y > 90.0 && s.mecha_survivor.screen == MsScreen::Playing {
            st.active_touch = Some(t.id());
            st.joystick_origin = t.position();
        }
    }
    if let Some(tid) = st.active_touch {
        if let Some(t) = touches.get_pressed(tid) {
            let d = t.position() - st.joystick_origin;
            if d.length() > 6.0 {
                mv = Vec2::new(d.x, -d.y).clamp_length_max(70.0) / 70.0;
            }
        } else {
            st.active_touch = None;
        }
    }
    st.move_vec = mv.clamp_length_max(1.0);
    let mv_now = st.move_vec;
    s.mecha_survivor.advance(time.delta_secs(), mv_now);
    if s.mecha_survivor.save_dirty {
        s.mecha_survivor.save_dirty = false;
        s.persist_mecha_survivor();
    }
    if s.mecha_survivor.ui_dirty {
        s.mecha_survivor.ui_dirty = false;
        s.ui_dirty = true;
    }
}

pub(super) fn mecha_survivor_sfx_system(
    mut commands: Commands,
    mut s: ResMut<Session>,
    bank: Option<Res<MechaSurvivorSfxBank>>,
) {
    let Some(bank) = bank else { return };
    while let Some(sfx) = s.mecha_survivor.sfx_queue.pop_front() {
        let (h, vol) = match sfx {
            MsSfx::Missile => (bank.missile.clone(), 0.25),
            MsSfx::BladeHit => (bank.hit.clone(), 0.14),
            MsSfx::Lightning => (bank.lightning.clone(), 0.22),
            MsSfx::Laser => (bank.laser.clone(), 0.28),
            MsSfx::Explosion => (bank.explosion.clone(), 0.28),
            MsSfx::XpGem(_) => (bank.gem.clone(), 0.16),
            MsSfx::Magnet => (bank.magnet.clone(), 0.42),
            MsSfx::LevelUp | MsSfx::ChestOpen => (bank.levelup.clone(), 0.44),
            MsSfx::Hit => (bank.hit.clone(), 0.36),
            MsSfx::Victory | MsSfx::Defeat => (bank.victory.clone(), 0.48),
        };
        commands.spawn((
            AudioPlayer::new(h),
            PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(vol)),
        ));
    }
}

// -----------------------------------------------------------------------------
// Deep Steel-Navy Glass HUD (1568×720 Mobile Landscape)
// -----------------------------------------------------------------------------

fn panel(
    parent: &mut ChildSpawnerCommands,
    x: f32, y: f32, w: f32, h: f32, ox: f32, oy: f32, k: f32,
    bg: Color, border: Color, bw: f32, radius: f32,
) -> Entity {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(ox + x * k),
            top: Val::Px(oy + y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            border: UiRect::all(Val::Px(bw * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(bg),
        BorderColor(border),
        BorderRadius::all(Val::Px(radius * k)),
    )).id()
}

fn hud_btn(
    parent: &mut ChildSpawnerCommands,
    art: &Art, label: &str, action: MechaSurvivorAction,
    x: f32, y: f32, w: f32, h: f32, ox: f32, oy: f32, k: f32,
    bg: Color, border: Color, tc: Color, fs: f32, rad: f32,
) {
    parent.spawn((
        Button,
        Action::MechaSurvivor(action),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(ox + x * k),
            top: Val::Px(oy + y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            border: UiRect::all(Val::Px(1.6 * k)),
            display: Display::Flex,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(bg),
        BorderColor(border),
        BorderRadius::all(Val::Px(rad * k)),
    )).with_children(|b| {
        b.spawn((Text::new(label), TextFont { font: art.font.clone(), font_size: fs * k, ..default() }, TextColor(tc)));
    });
}

pub(super) fn mecha_survivor_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    ms_assets: Option<&MechaSurvivorAssets>,
    width: f32,
    height: f32,
) {
    let g = &s.mecha_survivor;
    let k = (width / DESIGN_W).min(height / DESIGN_H).max(0.45);
    let ox = (width - DESIGN_W * k) * 0.5;
    let oy = (height - DESIGN_H * k) * 0.5;

    commands.spawn((
        UiRoot,
        Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(width), height: Val::Px(height), ..default() },
        bevy::ui::FocusPolicy::Pass,
    )).with_children(|root| {
        if g.screen == MsScreen::Hangar {
            spawn_hangar_ui(root, art, ms_assets, g, ox, oy, k);
            return;
        }

        // Full-width top glowing cyan XP bar
        let xp_ratio = (g.hero.xp / g.hero.xp_next.max(1.0)).clamp(0.0, 1.0);
        let _xp_bg = panel(root, 0.0, 0.0, DESIGN_W, 18.0, ox, oy, k, Color::srgba(0.04, 0.09, 0.16, 0.90), CYAN_GLOW, 0.8, 0.0);
        root.spawn((
            MsHudXpFill,
            Node { position_type: PositionType::Absolute, left: Val::Px(ox), top: Val::Px(oy), width: Val::Px(DESIGN_W * xp_ratio * k), height: Val::Px(17.0 * k), ..default() },
            BackgroundColor(CYAN_GLOW),
        ));

        let lv_box = panel(root, 12.0, 24.0, 82.0, 32.0, ox, oy, k, Color::srgba(0.06, 0.20, 0.36, 0.94), CYAN_GLOW, 1.8, 10.0);
        root.commands().entity(lv_box).with_children(|c| {
            c.spawn((Text::new(format!("LV.{}", g.hero.level)), TextFont { font: art.font.clone(), font_size: 16.0 * k, ..default() }, TextColor(TEXT_WHITE)));
        });

        // Top-left back + live stats capsule
        hud_btn(root, art, "<", MechaSurvivorAction::BackToLibrary, 104.0, 24.0, 42.0, 42.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 21.0, 21.0);
        let stats = panel(root, 156.0, 24.0, 344.0, 42.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 1.5, 21.0);
        root.commands().entity(stats).with_children(|c| {
            let mm = (g.elapsed as u32) / 60;
            let ss = (g.elapsed as u32) % 60;
            c.spawn((MsHudTimer, Node { position_type: PositionType::Absolute, left: Val::Px(18.0 * k), ..default() }, Text::new(format!("{mm:02}:{ss:02}")), TextFont { font: art.font.clone(), font_size: 17.5 * k, ..default() }, TextColor(TEXT_WHITE)));
            c.spawn((MsHudKills, Node { position_type: PositionType::Absolute, left: Val::Px(104.0 * k), ..default() }, Text::new(format!("击杀 {}", g.kills)), TextFont { font: art.font.clone(), font_size: 16.5 * k, ..default() }, TextColor(Color::srgb(0.50, 0.94, 1.0))));
            c.spawn((MsHudCoins, Node { position_type: PositionType::Absolute, left: Val::Px(216.0 * k), ..default() }, Text::new(format!("金币 {}", g.run_coins)), TextFont { font: art.font.clone(), font_size: 16.5 * k, ..default() }, TextColor(TEXT_GOLD)));
        });

        // Compact 6-weapon + 6-passive mini slot tray
        let w_cols = [Color::srgb(0.96, 0.70, 0.16), Color::srgb(0.94, 0.34, 0.26), Color::srgb(0.68, 0.38, 0.98), Color::srgb(0.96, 0.56, 0.22), Color::srgb(0.28, 0.80, 0.98), Color::srgb(0.32, 0.88, 0.56)];
        for i in 0..6 {
            let active = g.hero.weapons[i] > 0;
            let evo = g.hero.evolved[i];
            let slot = panel(root, 16.0 + i as f32 * 44.0, 78.0, 38.0, 38.0, ox, oy, k, HUD_DEEP, if evo { GOLD_RIM } else if active { w_cols[i] } else { HUD_BORDER }, if evo { 2.4 } else { 1.3 }, 8.0);
            if active {
                root.commands().entity(slot).with_children(|c| {
                    c.spawn((Node { width: Val::Px(18.0 * k), height: Val::Px(18.0 * k), ..default() }, BackgroundColor(w_cols[i]), BorderRadius::all(Val::Px(9.0 * k))));
                });
            }
            let p_active = g.hero.passives[i] > 0;
            let _pslot = panel(root, 16.0 + i as f32 * 44.0, 122.0, 34.0, 20.0, ox, oy, k, HUD_DEEP, if p_active { w_cols[i] } else { Color::srgba(0.4, 0.5, 0.6, 0.35) }, 1.1, 6.0);
        }

        // Top-center crimson Boss HP bar (percent-width inner bar scales cleanly!)
        if let Some(boss) = g.active_boss() {
            let br = (boss.hp / boss.max_hp.max(1.0)).clamp(0.0, 1.0);
            let btrack = panel(root, 562.0, 28.0, 492.0, 34.0, ox, oy, k, Color::srgba(0.10, 0.04, 0.05, 0.92), CRIMSON_HP, 2.0, 14.0);
            root.commands().entity(btrack).with_children(|bt| {
                bt.spawn((
                    MsHudBossFill,
                    Node { position_type: PositionType::Absolute, left: Val::Px(3.0 * k), top: Val::Px(3.0 * k), bottom: Val::Px(3.0 * k), width: Val::Percent(br * 98.8), ..default() },
                    BackgroundColor(CRIMSON_HP),
                    BorderRadius::all(Val::Px(10.0 * k)),
                ));
                bt.spawn((
                    Text::new("重装毁灭首领"),
                    TextFont { font: art.font.clone(), font_size: 16.0 * k, ..default() },
                    TextColor(TEXT_WHITE),
                ));
            });
        }

        // Top-right Pause & Hangar pills
        hud_btn(root, art, "强化", MechaSurvivorAction::OpenHangar, 1344.0, 24.0, 92.0, 42.0, ox, oy, k, HUD_NAVY, GOLD_RIM, TEXT_GOLD, 16.5, 21.0);
        hud_btn(root, art, "暂停", MechaSurvivorAction::TogglePause, 1448.0, 24.0, 96.0, 42.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 17.5, 21.0);

        // Floating battlefield damage / crit popups (clean screen positions in preview / play!)
        if g.screen == MsScreen::Playing {
            for pop in g.popups.iter().take(6) {
                let px = (784.0 + (pop.pos.x - g.hero.pos.x) * 66.0).clamp(160.0, 1400.0);
                let py = (360.0 - (pop.pos.y - g.hero.pos.y) * 58.0).clamp(96.0, 610.0);
                let col = match pop.color_kind {
                    1 => GOLD_RIM,
                    2 => Color::srgb(0.45, 0.96, 1.0),
                    3 => GREEN_EDGE,
                    _ => TEXT_WHITE,
                };
                let sz = if pop.color_kind == 1 { 25.0 } else { 21.0 };
                let p_box = panel(root, px - 10.0, py - 4.0, (pop.text.chars().count() as f32 * 18.0).max(68.0) + 20.0, sz + 12.0, ox, oy, k, Color::srgba(0.04, 0.06, 0.12, 0.62), Color::srgba(0.0, 0.0, 0.0, 0.0), 0.0, 10.0);
                root.commands().entity(p_box).with_children(|pc| {
                    pc.spawn((
                        Text::new(pop.text.clone()),
                        TextFont { font: art.font.clone(), font_size: sz * k, ..default() },
                        TextColor(col),
                    ));
                });
            }

            // Bottom-left translucent virtual joystick ring
            let _jr = panel(root, 70.0, 496.0, 152.0, 152.0, ox, oy, k, Color::srgba(0.05, 0.14, 0.24, 0.44), Color::srgba(0.42, 0.86, 1.0, 0.72), 2.6, 76.0);
            let _jk = panel(root, 120.0, 546.0, 52.0, 52.0, ox, oy, k, Color::srgba(0.46, 0.88, 1.0, 0.65), TEXT_WHITE, 1.8, 26.0);
            let hint = panel(root, 58.0, 662.0, 194.0, 34.0, ox, oy, k, HUD_NAVY, Color::srgba(0.42, 0.76, 0.94, 0.48), 1.2, 16.0);
            root.commands().entity(hint).with_children(|c| {
                c.spawn((Text::new("单指走位 · 自动开火"), TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() }, TextColor(TEXT_WHITE)));
            });
        }

        // Level-Up 3-Choice Modal matching `design_survivor_upgrade_3d.png`!
        if g.screen == MsScreen::LevelUp {
            root.spawn((
                Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(width), height: Val::Px(height), ..default() },
                BackgroundColor(Color::srgba(0.02, 0.05, 0.10, 0.72)),
            ));
            hud_btn(root, art, "< 游戏库", MechaSurvivorAction::BackToLibrary, 24.0, 24.0, 118.0, 44.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 16.5, 20.0);
            let hdr = panel(root, 464.0, 24.0, 640.0, 58.0, ox, oy, k, HUD_DEEP, CYAN_GLOW, 2.0, 24.0);
            root.commands().entity(hdr).with_children(|c| {
                c.spawn((Text::new(format!("升级强化 · 三选一（LV.{} → LV.{}）", g.hero.level.saturating_sub(1), g.hero.level)), TextFont { font: art.font.clone(), font_size: 24.0 * k, ..default() }, TextColor(TEXT_GOLD)));
            });

            for (i, ch) in g.choices.iter().enumerate() {
                let x0 = 184.0 + i as f32 * 412.0;
                let (badge, title, sub, bullets, acc) = match *ch {
                    UpgradeChoice::Evolve(w) => ("★ 超武进化", w.evolved_label(), format!("{} + {}", w.label(), w.pair_passive().label()), w.evolved_desc(), GOLD_RIM),
                    UpgradeChoice::Weapon(w) => ("史诗强化", w.label(), format!("Lv.{} → Lv.{}", g.hero.weapons[w.idx()], (g.hero.weapons[w.idx()] + 1).min(5)), w.desc(), VIOLET_GLOW),
                    UpgradeChoice::Passive(p) => ("稀有辅助", p.label(), format!("Lv.{} → Lv.{}", g.hero.passives[p.idx()], (g.hero.passives[p.idx()] + 1).min(5)), p.desc(), CYAN_GLOW),
                };
                let card = panel(root, x0, 114.0, 376.0, 456.0, ox, oy, k, HUD_DEEP, acc, if matches!(ch, UpgradeChoice::Evolve(_)) { 3.2 } else { 2.2 }, 24.0);
                root.commands().entity(card).with_children(|c| {
                    let b = panel(c, 96.0, -16.0, 184.0, 38.0, 0.0, 0.0, k, acc, TEXT_WHITE, 1.2, 14.0);
                    c.commands().entity(b).with_children(|bc| {
                        bc.spawn((Text::new(badge), TextFont { font: art.font.clone(), font_size: 16.5 * k, ..default() }, TextColor(if matches!(ch, UpgradeChoice::Evolve(_)) { Color::srgb(0.20, 0.10, 0.0) } else { TEXT_WHITE })));
                    });
                    let icon_box = panel(c, 144.0, 82.0, 88.0, 88.0, 0.0, 0.0, k, Color::srgba(0.12, 0.22, 0.36, 0.85), acc, 2.5, 44.0);
                    if let Some(ma) = ms_assets {
                        c.commands().entity(icon_box).with_children(|ic| {
                            ic.spawn((
                                Node { width: Val::Px(50.0 * k), height: Val::Px(50.0 * k), ..default() },
                                ImageNode { image: ma.ico_star.clone(), color: acc, ..default() },
                            ));
                        });
                    }
                    c.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(198.0 * k), ..default() }, Text::new(title), TextFont { font: art.font.clone(), font_size: 26.0 * k, ..default() }, TextColor(TEXT_WHITE)));
                    c.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(242.0 * k), ..default() }, Text::new(sub), TextFont { font: art.font.clone(), font_size: 16.5 * k, ..default() }, TextColor(acc)));
                    for (bi, bt) in bullets.into_iter().enumerate() {
                        let r = panel(c, 28.0, 284.0 + bi as f32 * 38.0, 320.0, 30.0, 0.0, 0.0, k, HUD_ROW, Color::srgba(0.4, 0.6, 0.8, 0.3), 1.0, 9.0);
                        c.commands().entity(r).with_children(|rc| {
                            rc.spawn((Text::new(bt), TextFont { font: art.font.clone(), font_size: 15.0 * k, ..default() }, TextColor(TEXT_WHITE)));
                        });
                    }
                    hud_btn(c, art, "选择强化", MechaSurvivorAction::PickUpgrade(i), 44.0, 404.0, 288.0, 38.0, 0.0, 0.0, k, acc, TEXT_WHITE, if matches!(ch, UpgradeChoice::Evolve(_)) { Color::srgb(0.20, 0.10, 0.0) } else { TEXT_WHITE }, 16.5, 16.0);
                });
            }

            // Bottom 6-pair evolution legend + Refresh button
            let leg = panel(root, 36.0, 602.0, 1268.0, 88.0, ox, oy, k, HUD_DEEP, HUD_BORDER, 1.8, 18.0);
            let pairs = ["导弹+装弹=蜂群", "光刀+冷却=风暴环", "闪电+磁力=天雷链", "爆弹+范围=火海", "激光+穿透=星河炮", "浮游+暴击=双子炮"];
            root.commands().entity(leg).with_children(|c| {
                for (pi, pt) in pairs.into_iter().enumerate() {
                    let col = pi % 3; let row = pi / 3;
                    let r = panel(c, 24.0 + col as f32 * 408.0, 12.0 + row as f32 * 34.0, 386.0, 28.0, 0.0, 0.0, k, HUD_ROW, if pi == 0 { GOLD_RIM } else { HUD_BORDER }, 1.0, 8.0);
                    c.commands().entity(r).with_children(|rc| {
                        rc.spawn((Text::new(pt), TextFont { font: art.font.clone(), font_size: 15.0 * k, ..default() }, TextColor(if pi == 0 { TEXT_GOLD } else { TEXT_MUTED })));
                    });
                }
            });
            hud_btn(root, art, "免费刷新", MechaSurvivorAction::RerollUpgrades, 1326.0, 608.0, 206.0, 74.0, ox, oy, k, Color::srgb(0.10, 0.50, 0.78), CYAN_GLOW, TEXT_WHITE, 22.0, 20.0);
        }

        // Boss Chest 5-Draw Modal
        if g.screen == MsScreen::BossChest {
            root.spawn((
                Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(width), height: Val::Px(height), ..default() },
                BackgroundColor(Color::srgba(0.02, 0.05, 0.10, 0.76)),
            ));
            hud_btn(root, art, "< 游戏库", MechaSurvivorAction::BackToLibrary, 24.0, 24.0, 118.0, 44.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 16.5, 20.0);
            let card = panel(root, 404.0, 72.0, 760.0, 576.0, ox, oy, k, HUD_DEEP, GOLD_RIM, 3.0, 24.0);
            root.commands().entity(card).with_children(|c| {
                spawn_chest_contents(c, art, ms_assets, g, k, 760.0);
            });
        }

        // Pause / GameOver Overlay
        if matches!(g.screen, MsScreen::Paused | MsScreen::GameOver { .. }) {
            let (title, btn1, act1) = match g.screen {
                MsScreen::Paused => ("已暂停", "继续战斗", MechaSurvivorAction::TogglePause),
                MsScreen::GameOver { victory: true } => ("主线通关 · 胜利!", "进入无尽狂潮", MechaSurvivorAction::StartRun(MsRunMode::Endless)),
                _ => ("机体受损", "再来一把", MechaSurvivorAction::StartRun(g.run_mode)),
            };
            let card = panel(root, 544.0, 190.0, 480.0, 340.0, ox, oy, k, HUD_DEEP, GOLD_RIM, 2.4, 24.0);
            root.commands().entity(card).with_children(|c| {
                c.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(34.0 * k), ..default() }, Text::new(title), TextFont { font: art.font.clone(), font_size: 28.0 * k, ..default() }, TextColor(TEXT_GOLD)));
                c.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(96.0 * k), ..default() }, Text::new(format!("击杀 {} · 获得金币 {}", g.kills, g.run_coins)), TextFont { font: art.font.clone(), font_size: 19.0 * k, ..default() }, TextColor(TEXT_WHITE)));
                hud_btn(c, art, btn1, act1, 44.0, 174.0, 186.0, 54.0, 0.0, 0.0, k, GREEN_BTN, GREEN_EDGE, TEXT_WHITE, 19.0, 16.0);
                hud_btn(c, art, "永久强化", MechaSurvivorAction::OpenHangar, 250.0, 174.0, 186.0, 54.0, 0.0, 0.0, k, Color::srgb(0.14, 0.44, 0.72), CYAN_GLOW, TEXT_WHITE, 19.0, 16.0);
                hud_btn(c, art, "返回游戏库", MechaSurvivorAction::BackToLibrary, 44.0, 248.0, 392.0, 50.0, 0.0, 0.0, k, HUD_ROW, HUD_BORDER, TEXT_WHITE, 19.0, 16.0);
            });
        }
    });
}

fn spawn_chest_contents(
    c: &mut ChildSpawnerCommands,
    art: &Art,
    ms_assets: Option<&MechaSurvivorAssets>,
    g: &MechaSurvivorGame,
    k: f32,
    pw: f32,
) {
    let rib = panel(c, (pw - 320.0) * 0.5, 22.0, 320.0, 46.0, 0.0, 0.0, k, GOLD_RIM, TEXT_WHITE, 1.5, 18.0);
    c.commands().entity(rib).with_children(|r| {
        r.spawn((Text::new("首领金宝箱 · 五连抽"), TextFont { font: art.font.clone(), font_size: 21.0 * k, ..default() }, TextColor(Color::srgb(0.20, 0.10, 0.0))));
    });
    // Radiant chest emblem
    let _cg = panel(c, (pw - 180.0) * 0.5, 96.0, 180.0, 118.0, 0.0, 0.0, k, Color::srgb(0.65, 0.38, 0.09), GOLD_RIM, 3.0, 16.0);
    let _cl = panel(c, (pw - 196.0) * 0.5, 86.0, 196.0, 48.0, 0.0, 0.0, k, GOLD_RIM, TEXT_WHITE, 2.0, 10.0);
    // 5 reward cards
    let rw = 122.0;
    let total_w = 5.0 * rw + 4.0 * 12.0;
    let start_x = (pw - total_w) * 0.5;
    for (i, rwd) in g.chest_rewards.iter().take(5).enumerate() {
        let rc = if rwd.is_gold { GOLD_RIM } else if rwd.is_epic { VIOLET_GLOW } else { CYAN_GLOW };
        let rc_card = panel(c, start_x + i as f32 * (rw + 12.0), 258.0, rw, 174.0, 0.0, 0.0, k, HUD_ROW, rc, 2.0, 14.0);
        c.commands().entity(rc_card).with_children(|r| {
            let b = panel(r, 20.0, 12.0, rw - 40.0, 24.0, 0.0, 0.0, k, rc, TEXT_WHITE, 0.8, 8.0);
            r.commands().entity(b).with_children(|bc| {
                bc.spawn((Text::new(rwd.tier), TextFont { font: art.font.clone(), font_size: 13.0 * k, ..default() }, TextColor(if rwd.is_gold { Color::srgb(0.20, 0.10, 0.0) } else { TEXT_WHITE })));
            });
            if let Some(ma) = ms_assets {
                r.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(56.0 * k), width: Val::Px(46.0 * k), height: Val::Px(46.0 * k), ..default() }, ImageNode { image: ma.ico_star.clone(), color: rc, ..default() }));
            }
            r.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(118.0 * k), ..default() }, Text::new(rwd.title), TextFont { font: art.font.clone(), font_size: 13.5 * k, ..default() }, TextColor(TEXT_WHITE)));
        });
    }
    hud_btn(c, art, "全部收下", MechaSurvivorAction::ClaimChest, (pw - 320.0) * 0.5, 480.0, 320.0, 62.0, 0.0, 0.0, k, GREEN_BTN, GREEN_EDGE, TEXT_WHITE, 23.0, 20.0);
}

fn spawn_hangar_ui(
    root: &mut ChildSpawnerCommands,
    art: &Art,
    ms_assets: Option<&MechaSurvivorAssets>,
    g: &MechaSurvivorGame,
    ox: f32,
    oy: f32,
    k: f32,
) {
    // Full dark navy hangar background
    root.spawn((
        Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
        BackgroundColor(Color::srgb(0.032, 0.068, 0.128)),
    ));

    // Left Half: Boss Golden Chest 5-Draw Showcase
    let left = panel(root, 30.0, 30.0, 712.0, 660.0, ox, oy, k, HUD_DEEP, GOLD_RIM, 2.8, 24.0);
    root.commands().entity(left).with_children(|c| {
        hud_btn(c, art, "< 返回游戏库", MechaSurvivorAction::BackToLibrary, 22.0, 22.0, 152.0, 42.0, 0.0, 0.0, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 16.5, 18.0);
        if !g.chest_rewards.is_empty() {
            spawn_chest_contents(c, art, ms_assets, g, k, 712.0);
        } else {
            c.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(190.0 * k), ..default() }, Text::new("击败首领开启金宝箱五连抽"), TextFont { font: art.font.clone(), font_size: 24.0 * k, ..default() }, TextColor(TEXT_GOLD)));
            c.spawn((Node { position_type: PositionType::Absolute, top: Val::Px(260.0 * k), ..default() }, Text::new(format!("历史最高击杀 {} · 最长存活 {:.0}s", g.save.best_kills, g.save.best_time)), TextFont { font: art.font.clone(), font_size: 18.0 * k, ..default() }, TextColor(TEXT_MUTED)));
        }
    });

    // Right Half: Permanent Meta Talent Tree + Launch Buttons
    let right = panel(root, 768.0, 30.0, 770.0, 660.0, ox, oy, k, HUD_DEEP, CYAN_GLOW, 2.0, 24.0);
    root.commands().entity(right).with_children(|c| {
        c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(30.0 * k), top: Val::Px(26.0 * k), ..default() }, Text::new("机甲永久强化树（局外成长）"), TextFont { font: art.font.clone(), font_size: 22.0 * k, ..default() }, TextColor(CYAN_GLOW)));
        let wallet = panel(c, 540.0, 22.0, 202.0, 42.0, 0.0, 0.0, k, Color::srgba(0.14, 0.10, 0.04, 0.94), GOLD_RIM, 1.8, 18.0);
        c.commands().entity(wallet).with_children(|w| {
            w.spawn((Text::new(format!("可用金币 {}", g.save.coins)), TextFont { font: art.font.clone(), font_size: 16.5 * k, ..default() }, TextColor(TEXT_GOLD)));
        });

        let t_cols = [Color::srgb(0.96, 0.44, 0.34), Color::srgb(0.30, 0.80, 0.50), CYAN_GLOW, VIOLET_GLOW, GOLD_RIM, Color::srgb(0.94, 0.40, 0.60)];
        for (idx, t) in MetaTalent::all().into_iter().enumerate() {
            let col = idx % 2; let row = idx / 2;
            let lv = g.save.talents[idx];
            let max_lv = t.max_level();
            let tc = t_cols[idx];
            let card = panel(c, 30.0 + col as f32 * 366.0, 88.0 + row as f32 * 144.0, 344.0, 126.0, 0.0, 0.0, k, HUD_ROW, tc, 1.8, 16.0);
            c.commands().entity(card).with_children(|tc_c| {
                let icon_c = panel(tc_c, 18.0, 24.0, 46.0, 46.0, 0.0, 0.0, k, tc, TEXT_WHITE, 1.0, 23.0);
                if let Some(ma) = ms_assets {
                    tc_c.commands().entity(icon_c).with_children(|ic| {
                        ic.spawn((
                            Node { width: Val::Px(24.0 * k), height: Val::Px(24.0 * k), ..default() },
                            ImageNode { image: ma.ico_star.clone(), color: TEXT_WHITE, ..default() },
                        ));
                    });
                }
                tc_c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(78.0 * k), top: Val::Px(16.0 * k), ..default() }, Text::new(t.label()), TextFont { font: art.font.clone(), font_size: 20.0 * k, ..default() }, TextColor(TEXT_WHITE)));
                tc_c.spawn((Node { position_type: PositionType::Absolute, right: Val::Px(18.0 * k), top: Val::Px(20.0 * k), ..default() }, Text::new(format!("Lv.{lv} / {max_lv}")), TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() }, TextColor(tc)));
                tc_c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(78.0 * k), top: Val::Px(48.0 * k), ..default() }, Text::new(t.effect_text(lv)), TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() }, TextColor(TEXT_MUTED)));
                for pi in 0..max_lv {
                    tc_c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px((78.0 + pi as f32 * 24.0) * k), top: Val::Px(86.0 * k), width: Val::Px(18.0 * k), height: Val::Px(12.0 * k), ..default() }, BackgroundColor(if pi < lv { tc } else { Color::srgba(0.2, 0.28, 0.4, 0.8) }), BorderRadius::all(Val::Px(4.0 * k))));
                }
                let cost_label = if lv >= max_lv { "已满级".to_string() } else { format!("{} 金币", t.cost_for(lv)) };
                hud_btn(tc_c, art, &cost_label, MechaSurvivorAction::BuyTalent(t), 224.0, 78.0, 104.0, 32.0, 0.0, 0.0, k, Color::srgb(0.10, 0.24, 0.38), GOLD_RIM, TEXT_GOLD, 13.5, 10.0);
            });
        }

        hud_btn(c, art, "出击 · 标准模式 →", MechaSurvivorAction::StartRun(MsRunMode::Standard), 30.0, 540.0, 344.0, 72.0, 0.0, 0.0, k, Color::srgb(0.09, 0.50, 0.84), CYAN_GLOW, TEXT_WHITE, 22.0, 20.0);
        hud_btn(c, art, "无尽狂潮 →", MechaSurvivorAction::StartRun(MsRunMode::Endless), 396.0, 540.0, 344.0, 72.0, 0.0, 0.0, k, Color::srgb(0.76, 0.26, 0.18), Color::srgb(1.0, 0.74, 0.46), TEXT_WHITE, 22.0, 20.0);
    });
}

pub(super) fn animate_mecha_survivor_hud(
    s: Res<Session>,
    mut timer_q: Query<&mut Text, (With<MsHudTimer>, Without<MsHudKills>, Without<MsHudCoins>)>,
    mut kills_q: Query<&mut Text, (With<MsHudKills>, Without<MsHudTimer>, Without<MsHudCoins>)>,
    mut coins_q: Query<&mut Text, (With<MsHudCoins>, Without<MsHudTimer>, Without<MsHudKills>)>,
    mut xp_q: Query<&mut Node, (With<MsHudXpFill>, Without<MsHudBossFill>)>,
    mut boss_q: Query<&mut Node, (With<MsHudBossFill>, Without<MsHudXpFill>)>,
) {
    if s.mode != GameMode::MechaSurvivor || s.library_open || s.mecha_survivor.screen != MsScreen::Playing {
        return;
    }
    let g = &s.mecha_survivor;
    let mm = (g.elapsed as u32) / 60;
    let ss = (g.elapsed as u32) % 60;
    for mut t in &mut timer_q { t.0 = format!("{mm:02}:{ss:02}"); }
    for mut t in &mut kills_q { t.0 = format!("击杀 {}", g.kills); }
    for mut t in &mut coins_q { t.0 = format!("金币 {}", g.run_coins); }
    let k = (s.mecha_survivor.hero.xp / s.mecha_survivor.hero.xp_next.max(1.0)).clamp(0.0, 1.0);
    for mut n in &mut xp_q { n.width = Val::Percent(k * 100.0); }
    if let Some(boss) = g.active_boss() {
        let br = (boss.hp / boss.max_hp.max(1.0)).clamp(0.0, 1.0);
        for mut n in &mut boss_q { n.width = Val::Percent(br * 98.8); }
    }
}
