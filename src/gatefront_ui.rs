//! Zero-flicker native Rust + Bevy `bevy_pbr` 3D renderer, WebP coastal panoramas,
//! procedural brushed alloy & hazard textures, native SFX, and v6 cool steel-navy HUD
//! for 「枪火军团 · 原生版」 (Gatefront Native).

use super::*;
use crate::gatefront_game::{
    format_comma, BattlefieldSummon, BossLaserPhase, BulletStyle, CardRarity, EnemyKind,
    GatefrontCard, GatefrontGame, GatefrontModal, GatefrontPlayMode, GatefrontScreen,
    GatefrontSfx, GatefrontWeapon, PopupTone, RoadBarrier, SceneryKind, SceneryProp,
    ShockwaveTone, SparkKind, SummonKind, UpgradeKind, BOSS_Z, BRIDGE_HALF_W, PRESET_CALLSIGNS,
    REROLL_COST, SQUAD_Z,
};
use bevy::image::{
    ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor,
};
use bevy::math::Affine2;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::f32::consts::PI;

const DESIGN_W: f32 = 1568.0;
const DESIGN_H: f32 = 720.0;

#[inline]
fn bridge_y(z: f32) -> f32 {
    if z >= -0.5 {
        0.0
    } else {
        (((-z - 0.5) / 22.0).powf(1.45) * 2.05).min(6.8)
    }
}

#[inline]
fn bridge_slope_pitch(z: f32) -> f32 {
    (bridge_y(z - 0.5) - bridge_y(z + 0.5)).atan2(1.0)
}

// Unified v6 cool steel-navy tactical tokens (matches approved gatefront_design.md)
const NAVY_GLASS: Color = Color::srgba(0.043, 0.098, 0.184, 0.90);
const NAVY_DEEP: Color = Color::srgba(0.027, 0.059, 0.118, 0.96);
const NAVY_ROW: Color = Color::srgba(0.055, 0.118, 0.220, 0.88);
const STEEL_BORDER: Color = Color::srgba(0.541, 0.722, 0.910, 0.44);
const GOLD: Color = Color::srgb(0.984, 0.749, 0.141);
const GOLD_BRIGHT: Color = Color::srgb(1.0, 0.941, 0.478);
const GOLD_BTN: Color = Color::srgb(0.961, 0.620, 0.043);
const GOLD_INK: Color = Color::srgb(0.122, 0.055, 0.008);
const CYAN: Color = Color::srgb(0.220, 0.741, 0.973);
const CYAN_BRIGHT: Color = Color::srgb(0.404, 0.910, 0.976);
const CYAN_SOFT: Color = Color::srgb(0.729, 0.902, 0.992);
const EMERALD: Color = Color::srgb(0.133, 0.961, 0.620);
const CRIMSON: Color = Color::srgb(0.957, 0.247, 0.369);
const VIOLET: Color = Color::srgb(0.659, 0.333, 0.969);
const WHITE_SOFT: Color = Color::srgb(0.945, 0.961, 0.976);
const MUTED_BLUE: Color = Color::srgb(0.580, 0.639, 0.722);
const HP_GREEN: Color = Color::srgb(0.133, 0.773, 0.369);
const HP_LOW: Color = Color::srgb(0.937, 0.267, 0.267);

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GatefrontAction {
    BackToLibrary,
    BackToHangar,
    OpenModal(GatefrontModal),
    CloseModal,
    SetPlayMode(GatefrontPlayMode),
    ChangeStage(i32),
    SelectWeapon(GatefrontWeapon),
    SwapWeapon,
    Upgrade(UpgradeKind),
    StartRun,
    ResumeRun,
    TogglePause,
    TogglePauseDetails,
    SaveAndExit,
    EndAndSettle,
    TriggerAirstrike,
    PickCard(usize),
    RefreshCards,
    NextStage,
    ToggleSfx,
    ToggleBgm,
    ToggleAutoAim,
    AdjustSens(i16),
    AdjustCamFollow(i16),
    AdjustShake(i16),
    AdjustGunVol(i16),
    AdjustHitVol(i16),
    AdjustBgmVol(i16),
    PreviewCombatSfx,
    PreviewBgmSfx,
    SetNickPreset(usize),
    ClearNick,
}

pub(super) fn apply_gatefront_action(s: &mut Session, action: GatefrontAction) {
    match action {
        GatefrontAction::BackToLibrary => {
            s.library_open = true;
            s.gatefront.paused = false;
            s.gatefront.modal = GatefrontModal::None;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        GatefrontAction::BackToHangar => s.gatefront.open_hangar(),
        GatefrontAction::OpenModal(m) => s.gatefront.open_modal(m),
        GatefrontAction::CloseModal => s.gatefront.close_modal(),
        GatefrontAction::SetPlayMode(_) => {}
        GatefrontAction::ChangeStage(_) => {}
        GatefrontAction::SelectWeapon(_) => {}
        GatefrontAction::SwapWeapon => {}
        GatefrontAction::Upgrade(k) => {
            s.gatefront.upgrade(k);
            s.gatefront.push_sfx(GatefrontSfx::Flip);
        }
        GatefrontAction::StartRun => {
            s.gatefront.start_run();
            s.gatefront.push_sfx(GatefrontSfx::Gate);
        }
        GatefrontAction::ResumeRun => {
            if s.gatefront.resume_run() {
                s.gatefront.push_sfx(GatefrontSfx::Gate);
            }
        }
        GatefrontAction::TogglePause => s.gatefront.toggle_pause(),
        GatefrontAction::TogglePauseDetails => {
            s.gatefront.pause_details_open = !s.gatefront.pause_details_open;
            s.ui_dirty = true;
        }
        GatefrontAction::SaveAndExit => {
            s.gatefront.save_and_exit();
            s.persist_gatefront();
        }
        GatefrontAction::EndAndSettle => s.gatefront.settle_defeat(),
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
            s.gatefront.start_run();
        }
        GatefrontAction::ToggleSfx => {
            s.gatefront.save.sfx_enabled = !s.gatefront.save.sfx_enabled;
            s.persist_gatefront();
            s.ui_dirty = true;
        }
        GatefrontAction::ToggleBgm => {
            s.gatefront.save.bgm_enabled = !s.gatefront.save.bgm_enabled;
            s.persist_gatefront();
            s.ui_dirty = true;
        }
        GatefrontAction::ToggleAutoAim => {
            s.gatefront.save.auto_aim = !s.gatefront.save.auto_aim;
            s.persist_gatefront();
            s.ui_dirty = true;
        }
        GatefrontAction::AdjustSens(delta) => {
            let next = (s.gatefront.save.drag_sens as i16 + delta).clamp(60, 160) as u16;
            s.gatefront.save.drag_sens = next;
            s.persist_gatefront();
            s.ui_dirty = true;
        }
        GatefrontAction::AdjustCamFollow(delta) => {
            let next = (s.gatefront.save.cam_follow as i16 + delta).clamp(0, 150) as u16;
            s.gatefront.save.cam_follow = next;
            s.persist_gatefront();
            s.ui_dirty = true;
        }
        GatefrontAction::AdjustShake(delta) => {
            let next = (s.gatefront.save.shake_pct as i16 + delta).clamp(0, 150) as u16;
            s.gatefront.save.shake_pct = next;
            s.persist_gatefront();
            s.ui_dirty = true;
        }
        GatefrontAction::AdjustGunVol(delta) => {
            let next = (s.gatefront.save.gun_vol as i16 + delta).clamp(0, 100) as u16;
            s.gatefront.save.gun_vol = next;
            s.persist_gatefront();
            s.ui_dirty = true;
        }
        GatefrontAction::AdjustHitVol(delta) => {
            let next = (s.gatefront.save.hit_vol as i16 + delta).clamp(0, 100) as u16;
            s.gatefront.save.hit_vol = next;
            s.persist_gatefront();
            s.ui_dirty = true;
        }
        GatefrontAction::AdjustBgmVol(delta) => {
            let next = (s.gatefront.save.bgm_vol as i16 + delta).clamp(0, 100) as u16;
            s.gatefront.save.bgm_vol = next;
            s.persist_gatefront();
            s.ui_dirty = true;
        }
        GatefrontAction::PreviewCombatSfx => {
            s.gatefront.push_sfx(GatefrontSfx::PreviewCombat);
        }
        GatefrontAction::PreviewBgmSfx => {
            s.gatefront.push_sfx(GatefrontSfx::PreviewBgm);
        }
        GatefrontAction::SetNickPreset(idx) => {
            if let Some(&name) = PRESET_CALLSIGNS.get(idx) {
                s.gatefront.set_nick(name);
                s.gatefront.close_modal();
            }
        }
        GatefrontAction::ClearNick => {
            s.gatefront.set_nick("");
            s.gatefront.close_modal();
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

#[derive(Component)]
pub(super) struct GatefrontScrollSeg {
    base_z: f32,
    wrap: f32,
    y_off: f32,
    z_off: f32,
    follow_pitch: bool,
}

// HUD marker components for zero-rebuild 60 FPS dirty-checked updates
#[derive(Component)]
pub(super) struct GfHudHpFill;
#[derive(Component)]
pub(super) struct GfHudHpText;
#[derive(Component)]
pub(super) struct GfHudArmorPip(u8);
#[derive(Component)]
pub(super) struct GfHudDistText;
#[derive(Component)]
pub(super) struct GfHudBossCntText;
#[derive(Component)]
pub(super) struct GfHudSquadText;
#[derive(Component)]
pub(super) struct GfHudScoreText;
#[derive(Component)]
pub(super) struct GfHudLeftBreach;
#[derive(Component)]
pub(super) struct GfHudRightBreach;
#[derive(Component)]
pub(super) struct GfHudOcCell;
#[derive(Component)]
pub(super) struct GfHudOcText;
#[derive(Component)]
pub(super) struct GfHudComboWrap;
#[derive(Component)]
pub(super) struct GfHudComboText;
#[derive(Component)]
pub(super) struct GfHudHintText;
#[derive(Component)]
pub(super) struct GfHudAirstrikeBtn;
#[derive(Component)]
pub(super) struct GfHudAirstrikeSub;
#[derive(Component)]
pub(super) struct GfHudAirstrikeLbl;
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
pub(super) struct GfHudTurretLine;
#[derive(Component)]
pub(super) struct GfHudCoreReticle;
#[derive(Component)]
pub(super) struct GfHudOcAura;
#[derive(Component)]
pub(super) struct GfHudHurtOverlay;
#[derive(Component)]
pub(super) struct GfHudDodgeOverlay;
#[derive(Component)]
pub(super) struct GfHudPopup(usize);
#[derive(Component)]
pub(super) struct GfHudGateOverlay(usize);
#[derive(Component)]
pub(super) struct GfHudGateUprightOnly(usize);
#[derive(Component)]
pub(super) struct GfHudGateTitle(usize);
#[derive(Component)]
pub(super) struct GfHudGateSub(usize);
#[derive(Component)]
pub(super) struct GfHudGatePill(usize);
#[derive(Component)]
pub(super) struct GfHudGatePip(usize, u8);
#[derive(Component)]
pub(super) struct GfHudWepStats;
#[derive(Component)]
pub(super) struct GfHudWepName;
#[derive(Component)]
pub(super) struct GfHudWepSub;
#[derive(Component)]
pub(super) struct GfHudAirRing;
#[derive(Component)]
pub(super) struct GatefrontBgmAudio {
    pub boss_mood: bool,
}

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
    pub env_zone: u8,
    pub last_shot_sfx_t: f32,
    pub last_uv_scroll: f32,
}

#[derive(Default)]
pub(super) struct HudCache {
    hp_pct: i32,
    hp_txt: String,
    armor: u8,
    dist: u32,
    bosses: u32,
    squad: u32,
    score: u32,
    l_breach: u8,
    r_breach: u8,
    oc_key: i32,
    combo: u32,
    hint: String,
    air_pct: u32,
    boss_hp_pct: u32,
    banner_vis: bool,
    banner_txt: String,
    hurt_q: i32,
    dodge_q: i32,
    oc_vis: bool,
    wep_stats: String,
    wep_name: String,
    wep_sub: String,
    sector: u32,
}

#[derive(Resource)]
pub(super) struct GatefrontSfxBank {
    shot_falcon: Handle<AudioSource>,
    shot_shotgun: Handle<AudioSource>,
    shot_vulcan: Handle<AudioSource>,
    shot_laser: Handle<AudioSource>,
    hit: Handle<AudioSource>,
    clang: Handle<AudioSource>,
    kill: Handle<AudioSource>,
    flip: Handle<AudioSource>,
    gate: Handle<AudioSource>,
    dodge: Handle<AudioSource>,
    airstrike: Handle<AudioSource>,
    boss: Handle<AudioSource>,
    bad: Handle<AudioSource>,
    card: Handle<AudioSource>,
    bgm_battle: Handle<AudioSource>,
    bgm_boss: Handle<AudioSource>,
    preview_bgm: Handle<AudioSource>,
}

fn synth_gf_wav(dur_s: f32, mut f: impl FnMut(f32, f32) -> f32) -> AudioSource {
    const SR: u32 = 22_050;
    let count = (dur_s * SR as f32).round() as usize;
    let mut samples = Vec::with_capacity(count);
    let mut seed: u32 = 0x1234_5678;
    for i in 0..count {
        let t = i as f32 / SR as f32;
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        let v = f(t, noise).clamp(-1.0, 1.0);
        samples.push((v * i16::MAX as f32) as i16);
    }
    let data_size = (samples.len() * 2) as u32;
    let mut bytes = Vec::with_capacity(44 + data_size as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&SR.to_le_bytes());
    bytes.extend_from_slice(&(SR * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_size.to_le_bytes());
    for sm in samples {
        bytes.extend_from_slice(&sm.to_le_bytes());
    }
    AudioSource { bytes: bytes.into() }
}

fn saw(p: f32) -> f32 {
    2.0 * p.fract() - 1.0
}

fn tri(p: f32) -> f32 {
    4.0 * (p.fract() - 0.5).abs() - 1.0
}

fn sq(p: f32) -> f32 {
    if p.fract() < 0.5 { 1.0 } else { -1.0 }
}

fn build_sfx_bank(audio: &mut Assets<AudioSource>) -> GatefrontSfxBank {
    GatefrontSfxBank {
        shot_falcon: audio.add(synth_gf_wav(0.065, |t, n| {
            let env = (-t * 58.0).exp();
            let f = 540.0 * (-t * 28.0).exp() + 150.0;
            (n * 0.42 + saw(t * f) * 0.34) * env * 0.46
        })),
        shot_shotgun: audio.add(synth_gf_wav(0.13, |t, n| {
            let env = (-t * 26.0).exp();
            let f = 195.0 * (-t * 14.0).exp() + 52.0;
            (n * 0.62 + saw(t * f) * 0.48) * env * 0.62
        })),
        shot_vulcan: audio.add(synth_gf_wav(0.05, |t, n| {
            let env = (-t * 68.0).exp();
            let f = 260.0 * (-t * 22.0).exp() + 110.0;
            (n * 0.48 + tri(t * f) * 0.42) * env * 0.42
        })),
        shot_laser: audio.add(synth_gf_wav(0.085, |t, _n| {
            let env = (-t * 36.0).exp();
            let f = 980.0 * (-t * 18.0).exp() + 280.0;
            (sq(t * f) * 0.28 + (std::f32::consts::TAU * (1480.0 - t * 9000.0) * t).sin() * 0.26) * env * 0.38
        })),
        hit: audio.add(synth_gf_wav(0.045, |t, _n| {
            let env = (-t * 72.0).exp();
            sq(t * (320.0 - t * 3200.0)) * env * 0.22
        })),
        clang: audio.add(synth_gf_wav(0.095, |t, n| {
            let env = (-t * 32.0).exp();
            (tri(t * (860.0 - t * 3200.0)) * 0.52 + n * 0.22) * env * 0.36
        })),
        kill: audio.add(synth_gf_wav(0.22, |t, n| {
            let env = (-t * 13.0).exp();
            let boom = saw(t * (135.0 * (-t * 8.0).exp() + 42.0)) * 0.52 + n * 0.48;
            let ping = if t < 0.08 { tri(t * (523.0 + t * 4400.0)) * (-t * 28.0).exp() * 0.28 } else { 0.0 };
            (boom * env * 0.52) + ping
        })),
        flip: audio.add(synth_gf_wav(0.28, |t, _n| {
            let f = if t < 0.08 { 523.0 } else if t < 0.16 { 659.0 } else { 784.0 + (t - 0.16) * 2600.0 };
            let lt = if t < 0.08 { t } else if t < 0.16 { t - 0.08 } else { t - 0.16 };
            (tri(lt * f) * 0.55 + (std::f32::consts::TAU * f * lt).sin() * 0.35) * (-lt * 10.0).exp() * 0.46
        })),
        gate: audio.add(synth_gf_wav(0.18, |t, _n| {
            let f = if t < 0.06 { 587.0 } else { 880.0 + (t - 0.06) * 1800.0 };
            tri(t * f) * (-t * 14.0).exp() * 0.42
        })),
        dodge: audio.add(synth_gf_wav(0.22, |t, _n| {
            let e = (-t * 12.0).exp();
            ((std::f32::consts::TAU * (740.0 + t * 3200.0) * t).sin() * 0.5
                + tri(t * (1108.0 + t * 2800.0)) * 0.3) * e * 0.44
        })),
        airstrike: audio.add(synth_gf_wav(0.48, |t, n| {
            let e = (-t * 5.2).exp();
            (n * 0.65 + saw(t * (190.0 * (-t * 3.5).exp() + 40.0)) * 0.45) * e * 0.65
        })),
        boss: audio.add(synth_gf_wav(0.62, |t, n| {
            let f = if t < 0.30 { 165.0 - t * 220.0 } else { 147.0 - (t - 0.30) * 185.0 };
            (saw(t * f.max(60.0)) * 0.55 + n * 0.25) * (-t * 3.5).exp() * 0.55
        })),
        bad: audio.add(synth_gf_wav(0.22, |t, n| {
            (saw(t * (240.0 - t * 620.0).max(80.0)) * 0.55 + n * 0.28) * (-t * 10.0).exp() * 0.48
        })),
        card: audio.add(synth_gf_wav(0.32, |t, _n| {
            let f = if t < 0.08 { 523.0 } else if t < 0.16 { 659.0 } else { 784.0 };
            let lt = if t < 0.08 { t } else if t < 0.16 { t - 0.08 } else { t - 0.16 };
            tri(lt * f) * (-lt * 8.0).exp() * 0.50
        })),
        bgm_battle: audio.add(build_bgm_wav(0.165, 1.0, false)),
        bgm_boss: audio.add(build_bgm_wav(0.135, 1.12, true)),
        preview_bgm: audio.add(synth_gf_wav(0.90, |t, _n| {
            const NOTES: [f32; 6] = [220.0, 261.6, 329.6, 293.6, 329.6, 440.0];
            let idx = ((t / 0.13) as usize).min(5);
            let lt = t - idx as f32 * 0.13;
            tri(lt * NOTES[idx]) * (-lt * 9.0).exp() * 0.42
        })),
    }
}

fn build_bgm_wav(step_s: f32, pitch_mul: f32, boss: bool) -> AudioSource {
    const BASS: [f32; 16] = [
        55.0, 55.0, 65.4, 55.0, 73.4, 55.0, 82.4, 65.4,
        55.0, 55.0, 65.4, 55.0, 87.3, 82.4, 73.4, 65.4,
    ];
    const ARP: [f32; 16] = [
        220.0, 261.6, 329.6, 440.0, 293.6, 329.6, 440.0, 523.3,
        220.0, 261.6, 329.6, 392.0, 349.2, 329.6, 293.6, 261.6,
    ];
    let dur = step_s * 16.0;
    synth_gf_wav(dur, |t, n| {
        let i = ((t / step_s) as usize).min(15);
        let lt = t - i as f32 * step_s;
        let bf = BASS[i] * pitch_mul;
        let bass = (saw(lt * bf) * 0.55 + (std::f32::consts::TAU * bf * lt).sin() * 0.45)
            * (-lt * 13.0).exp()
            * if boss { 0.28 } else { 0.22 };
        let kick = if i % 4 == 0 {
            let kf = 125.0 * (-lt * 26.0).exp() + 38.0;
            (std::f32::consts::TAU * kf * lt).sin() * (-lt * 22.0).exp() * 0.36
        } else {
            0.0
        };
        let arp = if i % 2 == 0 || boss {
            tri(lt * ARP[i] * pitch_mul) * (-lt * 16.0).exp() * 0.14
        } else {
            0.0
        };
        let hat = if i % 2 == 1 {
            n * (-lt * 68.0).exp() * 0.08
        } else {
            0.0
        };
        (bass + kick + arp + hat) * 0.85
    })
}

#[derive(Resource)]
pub(super) struct GatefrontAssets {
    // Original 1568x720 offline WebP panoramas shared with GatefrontWeb (zero extra APK bytes)
    pub cover_hero: Handle<Image>,
    pub hangar_scrim: Handle<Image>,
    pub oc_aura: Handle<Image>,
    coast_day_mat: Handle<StandardMaterial>,
    coast_boss_mat: Handle<StandardMaterial>,

    // Procedural vector UI icons (crisp anti-aliased RGBA textures)
    pub ico_avatar: Handle<Image>,
    pub ico_rifle: Handle<Image>,
    pub ico_jet: Handle<Image>,
    pub ico_air_ring: Handle<Image>,
    pub ico_sound_on: Handle<Image>,
    pub ico_sound_off: Handle<Image>,
    pub ico_pause: Handle<Image>,
    pub ico_gear: Handle<Image>,
    pub ico_book: Handle<Image>,
    pub ico_trophy: Handle<Image>,
    pub ico_star: Handle<Image>,
    pub ico_shield: Handle<Image>,
    pub ico_cores: Handle<Image>,
    pub ico_card_fan: Handle<Image>,
    pub ico_card_bolt: Handle<Image>,
    pub ico_card_drones: Handle<Image>,
    pub ico_card_mag: Handle<Image>,
    pub ico_card_pierce: Handle<Image>,
    pub ico_card_shield: Handle<Image>,
    pub ico_card_air: Handle<Image>,
    pub ico_card_squad: Handle<Image>,
    pub ico_upg_ammo: Handle<Image>,
    pub ico_upg_hp: Handle<Image>,
    pub ico_upg_atk: Handle<Image>,
    pub ico_upg_arm: Handle<Image>,
    pub ico_upg_air: Handle<Image>,

    cube: Handle<Mesh>,
    bevel: Handle<Mesh>,
    sphere: Handle<Mesh>,
    dome: Handle<Mesh>,
    cyl: Handle<Mesh>,
    cone: Handle<Mesh>,
    torus: Handle<Mesh>,
    plane: Handle<Mesh>,
    ring_flat: Handle<Mesh>,
    jet_wing: Handle<Mesh>,
    cape_top: Handle<Mesh>,
    cape_under: Handle<Mesh>,
    cape_tail: Handle<Mesh>,
    bridge_deck: Handle<Mesh>,
    curb_l: Handle<Mesh>,
    curb_r: Handle<Mesh>,
    cap_l: Handle<Mesh>,
    cap_r: Handle<Mesh>,

    asphalt_mat: Handle<StandardMaterial>,
    hazard_mat: Handle<StandardMaterial>,
    curb_mat: Handle<StandardMaterial>,
    rail_gold_mat: Handle<StandardMaterial>,
    pylon_glow_mat: Handle<StandardMaterial>,
    lamp_glow_mat: Handle<StandardMaterial>,
    cable_mat: Handle<StandardMaterial>,
    contrail_mat: Handle<StandardMaterial>,
    led_cyan_mat: Handle<StandardMaterial>,
    led_amber_mat: Handle<StandardMaterial>,
    rail_laser_mat: Handle<StandardMaterial>,
    lane_glow_red: Handle<StandardMaterial>,
    gate_spill_blue: Handle<StandardMaterial>,
    gate_spill_green: Handle<StandardMaterial>,
    gate_spill_red: Handle<StandardMaterial>,

    armor_blue: Handle<StandardMaterial>,
    armor_gold: Handle<StandardMaterial>,
    armor_silver: Handle<StandardMaterial>,
    armor_dark: Handle<StandardMaterial>,
    cape_red: Handle<StandardMaterial>,
    emerald_glow: Handle<StandardMaterial>,
    visor_cyan: Handle<StandardMaterial>,
    #[allow(dead_code)]
    thruster_cyan: Handle<StandardMaterial>,
    bolt_cyan: Handle<StandardMaterial>,
    bolt_gold: Handle<StandardMaterial>,
    muzzle_glow: Handle<StandardMaterial>,

    enemy_metal: Handle<StandardMaterial>,
    enemy_red: Handle<StandardMaterial>,
    enemy_gold: Handle<StandardMaterial>,
    enemy_purple: Handle<StandardMaterial>,
    enemy_orange: Handle<StandardMaterial>,
    enemy_shield_mat: Handle<StandardMaterial>,
    enemy_flash: Handle<StandardMaterial>,
    enemy_orb_mat: Handle<StandardMaterial>,

    boss_gunmetal: Handle<StandardMaterial>,
    boss_crimson: Handle<StandardMaterial>,
    boss_cobalt: Handle<StandardMaterial>,
    boss_obsidian: Handle<StandardMaterial>,
    boss_cannon_glow: Handle<StandardMaterial>,
    boss_core_cyan: Handle<StandardMaterial>,
    boss_core_ember: Handle<StandardMaterial>,
    boss_dead: Handle<StandardMaterial>,

    gate_frame: Handle<StandardMaterial>,
    gate_blue_panel: Handle<StandardMaterial>,
    gate_red_panel: Handle<StandardMaterial>,
    gate_green_panel: Handle<StandardMaterial>,

    jet_hull_mat: Handle<StandardMaterial>,
    jet_accent_mat: Handle<StandardMaterial>,
    hazard_ring_mat: Handle<StandardMaterial>,
    explosion_core_mat: Handle<StandardMaterial>,
    explosion_ring_mat: Handle<StandardMaterial>,
    explosion_green_mat: Handle<StandardMaterial>,
    shadow_disc_mat: Handle<StandardMaterial>,
    spark_gold_mat: Handle<StandardMaterial>,
    spark_red_mat: Handle<StandardMaterial>,
    spark_cyan_mat: Handle<StandardMaterial>,
    spark_brass_mat: Handle<StandardMaterial>,
    smoke_mat: Handle<StandardMaterial>,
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

fn load_linear_webp(asset_server: &AssetServer, path: &'static str) -> Handle<Image> {
    asset_server.load_with_settings(path, |s: &mut ImageLoaderSettings| {
        s.sampler = linear_sampler(false);
    })
}

fn hash2(x: u32, y: u32) -> f32 {
    let mut n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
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

/// Smooth horizontal edge-fade scrim for the Home screen so there are zero stripes or seams.
fn build_hangar_scrim_image() -> Image {
    let w = 256u32;
    let h = 1u32;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for x in 0..w {
        let u = x as f32 / (w - 1) as f32;
        let left_a = if u < 0.46 {
            0.70 * (0.5 + 0.5 * (std::f32::consts::PI * (u / 0.46)).cos())
        } else {
            0.0
        };
        let right_a = if u > 0.68 {
            0.62 * (0.5 + 0.5 * (std::f32::consts::PI * ((1.0 - u) / 0.32)).cos())
        } else {
            0.0
        };
        let a = left_a.max(right_a).clamp(0.0, 1.0);
        data.extend_from_slice(&[5, 13, 28, (a * 255.0).round() as u8]);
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

/// Brushed metallic alloy plate texture with panel seams and corner rivets.
fn build_alloy_image() -> Image {
    let w = 256u32;
    let h = 256u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let brush = (hash2(7, y) - 0.5) * 0.08;
        for x in 0..w {
            let grain = (hash2(x, y) - 0.5) * 0.04;
            let mut v = (0.90 + brush + grain).clamp(0.0, 1.0);
            // Outer beveled seam & mid horizontal seam
            let border = x < 5 || x >= w - 5 || y < 5 || y >= h - 5;
            let mid = (y as i32 - (h / 2) as i32).abs() < 3;
            let hi = (x == 7 || x == w - 8 || y == 7 || y == h - 8)
                && (x >= 7 && x <= w - 8 && y >= 7 && y <= h - 8);
            if border || mid {
                v *= 0.48;
            } else if hi {
                v = (v + 0.14).min(1.0);
            }
            // Corner rivets
            for &(rx, ry) in &[
                (18.0_f32, 18.0),
                (w as f32 - 18.0, 18.0),
                (18.0, h as f32 - 18.0),
                (w as f32 - 18.0, h as f32 - 18.0),
                (18.0, h as f32 * 0.5 - 12.0),
                (w as f32 - 18.0, h as f32 * 0.5 - 12.0),
                (18.0, h as f32 * 0.5 + 12.0),
                (w as f32 - 18.0, h as f32 * 0.5 + 12.0),
            ] {
                let d = ((x as f32 - rx).powi(2) + (y as f32 - ry).powi(2)).sqrt();
                if d < 5.0 {
                    v = if d < 2.2 && x as f32 <= rx && y as f32 <= ry {
                        1.0
                    } else {
                        0.45
                    };
                }
            }
            let c = (v * 255.0) as u8;
            let i = ((y * w + x) * 4) as usize;
            data[i] = c;
            data[i + 1] = c.saturating_add(4).min(255);
            data[i + 2] = c.saturating_add(10).min(255);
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

/// Crisp yellow-black diagonal hazard stripe texture for bridge curb caps.
fn build_hazard_image() -> Image {
    let w = 128u32;
    let h = 128u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let stripe = ((x + y) / 16) % 2 == 0;
            let i = ((y * w + x) * 4) as usize;
            if stripe {
                data[i] = 234;
                data[i + 1] = 179;
                data[i + 2] = 12;
            } else {
                data[i] = 24;
                data[i + 1] = 30;
                data[i + 2] = 40;
            }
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

fn build_wet_asphalt_image() -> Image {
    let w = 256u32;
    let h = 256u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / w as f32;
            let v = y as f32 / h as f32;
            let grain = smooth_noise(x as f32 * 0.24, y as f32 * 0.24);
            let fine = hash2(x, y) * 0.08;
            let puddle = smooth_noise(x as f32 * 0.05 + 4.1, y as f32 * 0.05 + 1.9);
            let wet = ((puddle - 0.50) * 4.5).clamp(0.0, 1.0);
            let mut r = 0.17 + grain * 0.05 + fine - wet * 0.03;
            let mut g = 0.20 + grain * 0.05 + fine + wet * 0.03;
            let mut b = 0.25 + grain * 0.06 + fine + wet * 0.10;

            // Tire wear tracks
            for &tc in &[0.20_f32, 0.34, 0.66, 0.80] {
                if (u - tc).abs() < 0.035 {
                    r *= 0.82;
                    g *= 0.82;
                    b *= 0.84;
                }
            }
            if (u - 0.05).abs() < 0.011 || (u - 0.95).abs() < 0.011 {
                r = 0.84;
                g = 0.88;
                b = 0.92;
            }
            let dash = (v * 2.0).fract() < 0.46;
            if dash && (u - 0.5).abs() < 0.012 {
                r = 0.94;
                g = 0.96;
                b = 0.98;
            }
            let edge = (u * (1.0 - u) * 4.0).powf(0.28).clamp(0.55, 1.0);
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

fn build_gate_energy_image(col: [f32; 3]) -> Image {
    let w = 128u32;
    let h = 128u32;
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            let border_x = (u < 0.06 || u > 0.94) as u8 as f32;
            let border_y = (v < 0.07 || v > 0.93) as u8 as f32;
            let scan = if (y / 4) % 2 == 0 { 0.07 } else { 0.0 };
            let grad = 0.28 + (1.0 - v) * 0.28 + scan;
            let rim = (border_x + border_y).clamp(0.0, 1.0);
            let alpha = (grad + rim * 0.42).clamp(0.18, 0.86);
            let bright = 0.85 + rim * 0.65;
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

// =========================================================================
// PROCEDURAL SCULPTED 3D MESHES (Matching Gatefront WebGL2 v7 Geometry)
// =========================================================================

fn make_mesh(pos: Vec<[f32; 3]>, norm: Vec<[f32; 3]>, uv: Vec<[f32; 2]>, idx: Vec<u32>) -> Mesh {
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, pos);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, norm);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uv);
    mesh.insert_indices(Indices::U32(idx));
    mesh
}

fn make_double_sided_facet_mesh(tris: &[[[f32; 3]; 3]]) -> Mesh {
    let mut pos = Vec::with_capacity(tris.len() * 6);
    let mut norm = Vec::with_capacity(tris.len() * 6);
    let mut uv = Vec::with_capacity(tris.len() * 6);
    let mut idx = Vec::with_capacity(tris.len() * 6);
    for tri in tris {
        let (a, b, c) = (Vec3::from(tri[0]), Vec3::from(tri[1]), Vec3::from(tri[2]));
        let n = (b - a).cross(c - a).normalize_or_zero();
        let base = pos.len() as u32;
        pos.push(tri[0]);
        pos.push(tri[1]);
        pos.push(tri[2]);
        norm.push(n.to_array());
        norm.push(n.to_array());
        norm.push(n.to_array());
        uv.push([0.0, 0.0]);
        uv.push([1.0, 0.0]);
        uv.push([0.5, 1.0]);
        idx.extend_from_slice(&[base, base + 1, base + 2]);
        let base2 = pos.len() as u32;
        pos.push(tri[0]);
        pos.push(tri[2]);
        pos.push(tri[1]);
        let nn = (-n).to_array();
        norm.push(nn);
        norm.push(nn);
        norm.push(nn);
        uv.push([0.0, 0.0]);
        uv.push([0.5, 1.0]);
        uv.push([1.0, 0.0]);
        idx.extend_from_slice(&[base2, base2 + 1, base2 + 2]);
    }
    make_mesh(pos, norm, uv, idx)
}

fn build_bevel_box_mesh(bv: f32) -> Mesh {
    let a = 0.5_f32;
    let c = 0.5 - bv;
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    let mut quad = |v0: [f32; 3], v1: [f32; 3], v2: [f32; 3], v3: [f32; 3], nrm: [f32; 3]| {
        let base = pos.len() as u32;
        let nn = Vec3::from(nrm).normalize_or_zero().to_array();
        pos.extend_from_slice(&[v0, v1, v2, v3]);
        norm.extend_from_slice(&[nn, nn, nn, nn]);
        uv.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        idx.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };
    quad([-c, -c, a], [c, -c, a], [c, c, a], [-c, c, a], [0.0, 0.0, 1.0]);
    quad([c, -c, -a], [-c, -c, -a], [-c, c, -a], [c, c, -a], [0.0, 0.0, -1.0]);
    quad([a, -c, c], [a, -c, -c], [a, c, -c], [a, c, c], [1.0, 0.0, 0.0]);
    quad([-a, -c, -c], [-a, -c, c], [-a, c, c], [-a, c, -c], [-1.0, 0.0, 0.0]);
    quad([-c, a, c], [c, a, c], [c, a, -c], [-c, a, -c], [0.0, 1.0, 0.0]);
    quad([-c, -a, -c], [c, -a, -c], [c, -a, c], [-c, -a, c], [0.0, -1.0, 0.0]);
    quad([-c, c, a], [c, c, a], [c, a, c], [-c, a, c], [0.0, 1.0, 1.0]);
    quad([c, c, -a], [-c, c, -a], [-c, a, -c], [c, a, -c], [0.0, 1.0, -1.0]);
    quad([c, -c, a], [-c, -c, a], [-c, -a, c], [c, -a, c], [0.0, -1.0, 1.0]);
    quad([-c, -c, -a], [c, -c, -a], [c, -a, -c], [-c, -a, -c], [0.0, -1.0, -1.0]);
    quad([a, c, c], [a, c, -c], [c, a, -c], [c, a, c], [1.0, 1.0, 0.0]);
    quad([-a, c, -c], [-a, c, c], [-c, a, c], [-c, a, -c], [-1.0, 1.0, 0.0]);
    quad([a, -c, -c], [a, -c, c], [c, -a, c], [c, -a, -c], [1.0, -1.0, 0.0]);
    quad([-a, -c, c], [-a, -c, -c], [-c, -a, -c], [-c, -a, c], [-1.0, -1.0, 0.0]);
    quad([c, -c, a], [a, -c, c], [a, c, c], [c, c, a], [1.0, 0.0, 1.0]);
    quad([-a, -c, c], [-c, -c, a], [-c, c, a], [-a, c, c], [-1.0, 0.0, 1.0]);
    quad([a, -c, -c], [c, -c, -a], [c, c, -a], [a, c, -c], [1.0, 0.0, -1.0]);
    quad([-c, -c, -a], [-a, -c, -c], [-a, c, -c], [-c, c, -a], [-1.0, 0.0, -1.0]);
    make_mesh(pos, norm, uv, idx)
}

fn build_dome_mesh(seg: u32, ring: u32) -> Mesh {
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    for y in 0..=ring {
        let v = y as f32 / ring as f32;
        let ph = v * PI * 0.5;
        for x in 0..=seg {
            let uu = x as f32 / seg as f32;
            let th = uu * PI * 2.0;
            let sx = ph.sin() * th.cos();
            let sy = ph.cos();
            let sz = ph.sin() * th.sin();
            pos.push([sx * 0.5, sy * 0.5, sz * 0.5]);
            norm.push([sx, sy, sz]);
            uv.push([uu, v]);
        }
    }
    for y in 0..ring {
        for x in 0..seg {
            let a = y * (seg + 1) + x;
            let b = a + seg + 1;
            idx.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    make_mesh(pos, norm, uv, idx)
}

fn build_jet_wing_mesh() -> Mesh {
    make_double_sided_facet_mesh(&[
        [[0.0, 0.08, -1.6], [-2.1, -0.02, 0.9], [0.0, 0.02, 0.7]],
        [[0.0, 0.08, -1.6], [0.0, 0.02, 0.7], [2.1, -0.02, 0.9]],
    ])
}

fn build_cape_top_mesh() -> Mesh {
    make_double_sided_facet_mesh(&[
        [[0.08, 0.12, 0.0], [-0.72, 0.08, 0.34], [-0.14, -0.06, 0.14]],
        [[-0.72, 0.08, 0.34], [-1.58, -0.06, 0.58], [-0.94, -0.22, 0.48]],
        [[0.08, 0.12, 0.0], [-0.46, 0.16, 0.20], [-0.72, 0.08, 0.34]],
    ])
}

fn build_cape_under_mesh() -> Mesh {
    make_double_sided_facet_mesh(&[
        [[-0.14, -0.06, 0.14], [-0.72, 0.08, 0.34], [-0.94, -0.22, 0.48]],
        [[-0.94, -0.22, 0.48], [-1.58, -0.06, 0.58], [-1.18, -0.34, 0.54]],
        [[0.02, -0.03, 0.06], [-0.94, -0.22, 0.48], [-0.46, -0.28, 0.28]],
    ])
}

fn build_cape_tail_mesh() -> Mesh {
    make_double_sided_facet_mesh(&[
        [[-0.08, -0.04, 0.10], [-0.94, -0.22, 0.48], [-0.38, -0.26, 0.24]],
        [[-0.94, -0.22, 0.48], [-1.32, -0.36, 0.52], [-0.56, -0.34, 0.30]],
    ])
}

fn build_bridge_deck_mesh() -> Mesh {
    let segs = 52u32;
    let z0 = 14.0_f32;
    let z1 = -62.0_f32;
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    for s in 0..=segs {
        let t = s as f32 / segs as f32;
        let z = z0 + (z1 - z0) * t;
        let y = bridge_y(z);
        let pi = bridge_slope_pitch(z);
        pos.push([-BRIDGE_HALF_W, y, z]);
        pos.push([BRIDGE_HALF_W, y, z]);
        norm.push([0.0, pi.cos(), pi.sin()]);
        norm.push([0.0, pi.cos(), pi.sin()]);
        uv.push([0.0, t * 5.8]);
        uv.push([1.0, t * 5.8]);
    }
    for s in 0..segs {
        let a = s * 2;
        idx.extend_from_slice(&[a, a + 1, a + 2, a + 1, a + 3, a + 2]);
    }
    make_mesh(pos, norm, uv, idx)
}

fn build_curb_wall_mesh(side: f32) -> Mesh {
    let segs = 52u32;
    let z0 = 14.0_f32;
    let z1 = -62.0_f32;
    let x_in = side * (BRIDGE_HALF_W + 0.01);
    let x_out = side * (BRIDGE_HALF_W + 0.55);
    let h = 0.52_f32;
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    for s in 0..=segs {
        let t = s as f32 / segs as f32;
        let z = z0 + (z1 - z0) * t;
        let y = bridge_y(z);
        let b = s * 4;
        pos.extend_from_slice(&[
            [x_in, y, z],
            [x_in, y + h, z],
            [x_in, y + h, z],
            [x_out, y + h, z],
        ]);
        norm.extend_from_slice(&[
            [-side, 0.0, 0.0],
            [-side, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ]);
        uv.extend_from_slice(&[
            [0.0, t * 14.0],
            [1.0, t * 14.0],
            [0.0, t * 14.0],
            [1.0, t * 14.0],
        ]);
        if s < segs {
            let nb = (s + 1) * 4;
            if side > 0.0 {
                idx.extend_from_slice(&[
                    b, b + 1, nb, b + 1, nb + 1, nb, b + 2, b + 3, nb + 2, b + 3, nb + 3, nb + 2,
                ]);
            } else {
                idx.extend_from_slice(&[
                    b, nb, b + 1, b + 1, nb, nb + 1, b + 2, nb + 2, b + 3, b + 3, nb + 2, nb + 3,
                ]);
            }
        }
    }
    make_mesh(pos, norm, uv, idx)
}

fn build_curb_cap_mesh(side: f32) -> Mesh {
    let segs = 52u32;
    let z0 = 14.0_f32;
    let z1 = -62.0_f32;
    let x_in = side * (BRIDGE_HALF_W - 0.02);
    let x_out = side * (BRIDGE_HALF_W + 0.24);
    let yb = 0.52_f32;
    let h = 0.13_f32;
    let mut pos = Vec::new();
    let mut norm = Vec::new();
    let mut uv = Vec::new();
    let mut idx = Vec::new();
    for s in 0..=segs {
        let t = s as f32 / segs as f32;
        let z = z0 + (z1 - z0) * t;
        let y = bridge_y(z) + yb;
        let b = s * 4;
        pos.extend_from_slice(&[
            [x_in, y, z],
            [x_in, y + h, z],
            [x_in, y + h, z],
            [x_out, y + h, z],
        ]);
        norm.extend_from_slice(&[
            [-side, 0.0, 0.0],
            [-side, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ]);
        uv.extend_from_slice(&[
            [0.0, t * 28.0],
            [0.35, t * 28.0],
            [0.35, t * 28.0],
            [1.0, t * 28.0],
        ]);
        if s < segs {
            let nb = (s + 1) * 4;
            if side > 0.0 {
                idx.extend_from_slice(&[
                    b, b + 1, nb, b + 1, nb + 1, nb, b + 2, b + 3, nb + 2, b + 3, nb + 3, nb + 2,
                ]);
            } else {
                idx.extend_from_slice(&[
                    b, nb, b + 1, b + 1, nb, nb + 1, b + 2, nb + 2, b + 3, b + 3, nb + 2, nb + 3,
                ]);
            }
        }
    }
    make_mesh(pos, norm, uv, idx)
}

// =========================================================================
// PROCEDURAL ANTI-ALIASED VECTOR UI ICONS (Crisp RGBA Textures)
// =========================================================================

struct CanvasBuf {
    w: u32,
    h: u32,
    data: Vec<u8>,
}

impl CanvasBuf {
    fn new(w: u32, h: u32) -> Self {
        Self { w, h, data: vec![0u8; (w * h * 4) as usize] }
    }

    fn blend(&mut self, x: i32, y: i32, col: [u8; 4], cov: f32) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let sa = (col[3] as f32 / 255.0) * cov.clamp(0.0, 1.0);
        if sa <= 0.002 {
            return;
        }
        let i = ((y as u32 * self.w + x as u32) * 4) as usize;
        let da = self.data[i + 3] as f32 / 255.0;
        let out_a = sa + da * (1.0 - sa);
        if out_a <= 0.001 {
            return;
        }
        for c in 0..3 {
            let sc = col[c] as f32 / 255.0;
            let dc = self.data[i + c] as f32 / 255.0;
            self.data[i + c] = (((sc * sa + dc * da * (1.0 - sa)) / out_a) * 255.0).clamp(0.0, 255.0) as u8;
        }
        self.data[i + 3] = (out_a * 255.0).clamp(0.0, 255.0) as u8;
    }

    fn fill_rrect(&mut self, x0: f32, y0: f32, w: f32, h: f32, rad: f32, col: [u8; 4]) {
        let cx = x0 + w * 0.5;
        let cy = y0 + h * 0.5;
        let hw = w * 0.5 - rad;
        let hh = h * 0.5 - rad;
        let sx = (x0 - 1.5).floor() as i32;
        let ex = (x0 + w + 1.5).ceil() as i32;
        let sy = (y0 - 1.5).floor() as i32;
        let ey = (y0 + h + 1.5).ceil() as i32;
        for y in sy..=ey {
            for x in sx..=ex {
                let dx = (x as f32 + 0.5 - cx).abs() - hw;
                let dy = (y as f32 + 0.5 - cy).abs() - hh;
                let d = Vec2::new(dx.max(0.0), dy.max(0.0)).length() + dx.max(dy).min(0.0) - rad;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(x, y, col, cov);
                }
            }
        }
    }

    fn fill_circle(&mut self, cx: f32, cy: f32, r: f32, col: [u8; 4]) {
        let sx = (cx - r - 1.5).floor() as i32;
        let ex = (cx + r + 1.5).ceil() as i32;
        let sy = (cy - r - 1.5).floor() as i32;
        let ey = (cy + r + 1.5).ceil() as i32;
        for y in sy..=ey {
            for x in sx..=ex {
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt() - r;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(x, y, col, cov);
                }
            }
        }
    }

    fn stroke_circle(&mut self, cx: f32, cy: f32, r: f32, thick: f32, col: [u8; 4]) {
        let ht = thick * 0.5;
        let sx = (cx - r - ht - 2.0).floor() as i32;
        let ex = (cx + r + ht + 2.0).ceil() as i32;
        let sy = (cy - r - ht - 2.0).floor() as i32;
        let ey = (cy + r + ht + 2.0).ceil() as i32;
        for y in sy..=ey {
            for x in sx..=ex {
                let d = (((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt() - r).abs() - ht;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(x, y, col, cov);
                }
            }
        }
    }

    fn stroke_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, thick: f32, col: [u8; 4]) {
        let ht = thick * 0.5;
        let pad = ht + 2.0;
        let sx = (x0.min(x1) - pad).floor() as i32;
        let ex = (x0.max(x1) + pad).ceil() as i32;
        let sy = (y0.min(y1) - pad).floor() as i32;
        let ey = (y0.max(y1) + pad).ceil() as i32;
        let vx = x1 - x0;
        let vy = y1 - y0;
        let len2 = (vx * vx + vy * vy).max(0.0001);
        for y in sy..=ey {
            for x in sx..=ex {
                let px = x as f32 + 0.5 - x0;
                let py = y as f32 + 0.5 - y0;
                let t = ((px * vx + py * vy) / len2).clamp(0.0, 1.0);
                let d = ((px - vx * t).powi(2) + (py - vy * t).powi(2)).sqrt() - ht;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.0 {
                    self.blend(x, y, col, cov);
                }
            }
        }
    }

    fn fill_poly(&mut self, pts: &[(f32, f32)], col: [u8; 4]) {
        if pts.len() < 3 {
            return;
        }
        let mut min_x = pts[0].0;
        let mut max_x = pts[0].0;
        let mut min_y = pts[0].1;
        let mut max_y = pts[0].1;
        for &(x, y) in pts {
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);
        }
        for y in (min_y.floor() as i32 - 1)..=(max_y.ceil() as i32 + 1) {
            for x in (min_x.floor() as i32 - 1)..=(max_x.ceil() as i32 + 1) {
                let mut inside = 0u8;
                for &(ox, oy) in &[(0.25_f32, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                    let px = x as f32 + ox;
                    let py = y as f32 + oy;
                    let mut c = false;
                    let mut j = pts.len() - 1;
                    for i in 0..pts.len() {
                        let (xi, yi) = pts[i];
                        let (xj, yj) = pts[j];
                        if ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / (yj - yi + 1e-6) + xi) {
                            c = !c;
                        }
                        j = i;
                    }
                    if c {
                        inside += 1;
                    }
                }
                if inside > 0 {
                    self.blend(x, y, col, inside as f32 / 4.0);
                }
            }
        }
    }

    fn into_image(self) -> Image {
        let mut img = Image::new(
            Extent3d { width: self.w, height: self.h, depth_or_array_layers: 1 },
            TextureDimension::D2,
            self.data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        img.sampler = linear_sampler(false);
        img
    }
}

fn build_ico_avatar() -> Image {
    let mut c = CanvasBuf::new(64, 64);
    c.fill_rrect(2.0, 2.0, 60.0, 60.0, 12.0, [20, 64, 152, 255]);
    c.fill_rrect(4.0, 4.0, 56.0, 56.0, 10.0, [14, 38, 86, 255]);
    // Shoulders
    c.fill_rrect(12.0, 42.0, 40.0, 16.0, 7.0, [32, 92, 198, 255]);
    c.fill_circle(16.0, 46.0, 7.0, [245, 190, 44, 255]);
    c.fill_circle(48.0, 46.0, 7.0, [245, 190, 44, 255]);
    // Helmet dome
    c.fill_circle(32.0, 29.0, 18.0, [36, 104, 218, 255]);
    c.fill_rrect(27.0, 8.0, 10.0, 15.0, 4.0, [252, 202, 58, 255]);
    // Ear pods
    c.fill_rrect(10.0, 24.0, 7.0, 13.0, 3.0, [214, 224, 240, 255]);
    c.fill_rrect(47.0, 24.0, 7.0, 13.0, 3.0, [214, 224, 240, 255]);
    // Faceplate & glowing cyan visor
    c.fill_rrect(19.0, 24.0, 26.0, 13.0, 5.0, [16, 26, 46, 255]);
    c.fill_rrect(21.0, 27.0, 22.0, 6.0, 2.5, [72, 232, 255, 255]);
    c.fill_rrect(25.0, 28.0, 14.0, 2.5, 1.0, [224, 252, 255, 255]);
    // Chin guard
    c.fill_rrect(24.0, 37.0, 16.0, 7.0, 2.5, [220, 230, 244, 255]);
    c.into_image()
}

fn build_ico_rifle() -> Image {
    let mut c = CanvasBuf::new(96, 48);
    // Receiver & cobalt top rail
    c.fill_rrect(10.0, 16.0, 54.0, 14.0, 3.0, [38, 52, 74, 255]);
    c.fill_rrect(16.0, 13.0, 42.0, 7.0, 2.0, [48, 128, 235, 255]);
    // Cyan scope rail glow
    c.fill_rrect(24.0, 10.0, 24.0, 3.5, 1.5, [80, 236, 255, 255]);
    // Stock & magazine & grip
    c.fill_poly(&[(10.0, 17.0), (2.0, 21.0), (2.0, 31.0), (14.0, 28.0)], [30, 42, 62, 255]);
    c.fill_rrect(26.0, 28.0, 9.0, 14.0, 2.0, [248, 192, 42, 255]);
    c.fill_poly(&[(42.0, 29.0), (49.0, 29.0), (54.0, 41.0), (47.0, 42.0)], [48, 60, 82, 255]);
    // Barrel & gold muzzle collar
    c.fill_rrect(62.0, 18.0, 22.0, 7.0, 2.0, [206, 220, 238, 255]);
    c.fill_rrect(76.0, 16.0, 10.0, 11.0, 2.0, [248, 192, 42, 255]);
    c.fill_circle(89.0, 21.5, 4.0, [255, 238, 140, 220]);
    c.into_image()
}

fn build_ico_jet() -> Image {
    let mut c = CanvasBuf::new(64, 64);
    let col = [244, 249, 255, 255];
    let acc = [120, 226, 255, 255];
    c.fill_poly(&[(32.0, 6.0), (40.0, 28.0), (58.0, 43.0), (56.0, 48.0), (39.0, 41.0), (37.0, 52.0), (44.0, 57.0), (43.0, 60.0), (32.0, 56.0), (21.0, 60.0), (20.0, 57.0), (27.0, 52.0), (25.0, 41.0), (8.0, 48.0), (6.0, 43.0), (24.0, 28.0)], col);
    c.fill_poly(&[(32.0, 14.0), (36.0, 28.0), (32.0, 34.0), (28.0, 28.0)], acc);
    c.into_image()
}

fn build_air_ring_image(pct: u32) -> Image {
    let sz = 104u32;
    let mut c = CanvasBuf::new(sz, sz);
    let cx = sz as f32 * 0.5;
    let cy = sz as f32 * 0.5;
    let r = 46.5_f32;
    let ht = 3.2_f32;
    let frac = (pct.min(100) as f32) / 100.0;
    let track = [255u8, 255, 255, 48];
    let fill = if pct >= 100 { [255u8, 232, 92, 255] } else { [250u8, 190, 36, 255] };
    for y in 0..sz as i32 {
        for x in 0..sz as i32 {
            let dx = x as f32 + 0.5 - cx;
            let dy = y as f32 + 0.5 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            let ring_d = (dist - r).abs() - ht;
            let cov = (0.6 - ring_d).clamp(0.0, 1.0);
            if cov <= 0.0 {
                continue;
            }
            let mut ang = dy.atan2(dx) + PI * 0.5;
            if ang < 0.0 {
                ang += PI * 2.0;
            }
            let ang_frac = ang / (PI * 2.0);
            c.blend(x, y, if ang_frac <= frac { fill } else { track }, cov);
        }
    }
    c.into_image()
}

fn build_ico_sound(on: bool) -> Image {
    let mut c = CanvasBuf::new(48, 48);
    let w = [244, 248, 255, 255];
    c.fill_rrect(8.0, 18.0, 10.0, 12.0, 2.0, w);
    c.fill_poly(&[(15.0, 18.0), (27.0, 9.0), (27.0, 39.0), (15.0, 30.0)], w);
    if on {
        c.stroke_line(32.0, 18.0, 35.0, 24.0, 3.0, w);
        c.stroke_line(35.0, 24.0, 32.0, 30.0, 3.0, w);
        c.stroke_line(37.0, 13.0, 42.0, 24.0, 3.0, w);
        c.stroke_line(42.0, 24.0, 37.0, 35.0, 3.0, w);
    } else {
        let red = [251, 113, 133, 255];
        c.stroke_line(32.0, 17.0, 42.0, 31.0, 3.6, red);
        c.stroke_line(42.0, 17.0, 32.0, 31.0, 3.6, red);
    }
    c.into_image()
}

fn build_ico_pause() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    let w = [244, 248, 255, 255];
    c.fill_rrect(13.0, 11.0, 8.0, 26.0, 2.5, w);
    c.fill_rrect(27.0, 11.0, 8.0, 26.0, 2.5, w);
    c.into_image()
}

fn build_ico_gear() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    let w = [226, 236, 248, 255];
    for i in 0..8 {
        let a = i as f32 * PI * 0.25;
        let x0 = 24.0 + a.cos() * 10.0;
        let y0 = 24.0 + a.sin() * 10.0;
        let x1 = 24.0 + a.cos() * 17.5;
        let y1 = 24.0 + a.sin() * 17.5;
        c.stroke_line(x0, y0, x1, y1, 6.5, w);
    }
    c.stroke_circle(24.0, 24.0, 11.0, 6.0, w);
    c.into_image()
}

fn build_ico_book() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    let w = [232, 242, 255, 255];
    let hi = [148, 212, 255, 255];
    // Open angled 3-panel book silhouette (distinct from pause ||)
    c.fill_poly(&[(6.0, 12.0), (22.0, 16.0), (22.0, 38.0), (6.0, 34.0)], w);
    c.fill_poly(&[(42.0, 12.0), (26.0, 16.0), (26.0, 38.0), (42.0, 34.0)], w);
    c.fill_poly(&[(22.0, 16.0), (26.0, 16.0), (26.0, 38.0), (22.0, 38.0)], hi);
    c.stroke_line(9.5, 20.0, 19.0, 22.5, 2.0, [14, 30, 56, 255]);
    c.stroke_line(9.5, 26.0, 19.0, 28.5, 2.0, [14, 30, 56, 255]);
    c.stroke_line(29.0, 22.5, 38.5, 20.0, 2.0, [14, 30, 56, 255]);
    c.stroke_line(29.0, 28.5, 38.5, 26.0, 2.0, [14, 30, 56, 255]);
    c.into_image()
}

fn build_oc_aura_image() -> Image {
    let (w, h) = (128u32, 72u32);
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let nx = (x as f32 / (w - 1) as f32 - 0.5) * 2.0;
            let ny = (y as f32 / (h - 1) as f32 - 0.58) * 2.0;
            let d = (nx * nx * 0.85 + ny * ny * 1.15).sqrt();
            let t = ((d - 0.72) / 0.65).clamp(0.0, 1.0);
            let a = (t * t * 0.52).clamp(0.0, 0.52);
            let i = ((y * w + x) * 4) as usize;
            data[i] = 250;
            data[i + 1] = (190.0 - t * 35.0) as u8;
            data[i + 2] = 32;
            data[i + 3] = (a * 255.0) as u8;
        }
    }
    Image::new(
        bevy::render::render_resource::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        bevy::render::render_resource::TextureDimension::D2,
        data,
        bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn build_ico_upg_ammo() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    let g = [253, 224, 71, 255];
    for x in [9.0_f32, 20.0, 31.0] {
        c.fill_rrect(x, 18.0, 8.0, 20.0, 2.0, g);
        c.fill_poly(&[(x, 19.0), (x + 4.0, 9.0), (x + 8.0, 19.0)], [255, 245, 165, 255]);
    }
    c.into_image()
}

fn build_ico_upg_hp() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    let gr = [74, 222, 128, 255];
    c.fill_circle(17.5, 19.0, 9.5, gr);
    c.fill_circle(30.5, 19.0, 9.5, gr);
    c.fill_poly(&[(8.5, 21.0), (39.5, 21.0), (24.0, 41.0)], gr);
    c.fill_rrect(21.5, 18.0, 5.0, 12.0, 1.5, [236, 253, 245, 255]);
    c.fill_rrect(18.0, 21.5, 12.0, 5.0, 1.5, [236, 253, 245, 255]);
    c.into_image()
}

fn build_ico_upg_atk() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    c.fill_poly(
        &[(28.0, 6.0), (11.0, 26.0), (23.0, 26.0), (19.0, 42.0), (37.0, 21.0), (25.0, 21.0)],
        [251, 146, 60, 255],
    );
    c.into_image()
}

fn build_ico_upg_arm() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    c.fill_poly(&[(24.0, 6.0), (40.0, 13.0), (38.0, 29.0), (24.0, 42.0), (10.0, 29.0), (8.0, 13.0)], [56, 189, 248, 255]);
    c.fill_poly(&[(24.0, 12.0), (34.0, 16.5), (32.5, 27.5), (24.0, 36.5)], [186, 230, 253, 180]);
    c.into_image()
}

fn build_ico_upg_air() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    c.fill_poly(
        &[
            (24.0, 6.0), (28.5, 18.0), (42.0, 28.0), (42.0, 32.0), (28.5, 28.0), (28.5, 36.0),
            (33.0, 40.0), (24.0, 38.0), (15.0, 40.0), (19.5, 36.0), (19.5, 28.0), (6.0, 32.0),
            (6.0, 28.0), (19.5, 18.0),
        ],
        [244, 248, 255, 255],
    );
    c.into_image()
}

fn build_ico_trophy() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    let g = [252, 198, 46, 255];
    c.fill_poly(&[(12.0, 9.0), (36.0, 9.0), (33.0, 27.0), (24.0, 32.0), (15.0, 27.0)], g);
    c.stroke_circle(12.0, 17.0, 5.5, 2.8, g);
    c.stroke_circle(36.0, 17.0, 5.5, 2.8, g);
    c.fill_rrect(21.0, 30.0, 6.0, 7.0, 1.0, g);
    c.fill_rrect(14.0, 36.0, 20.0, 5.0, 2.0, g);
    c.into_image()
}

fn build_ico_star() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    let g = [254, 214, 62, 255];
    let mut pts = Vec::with_capacity(10);
    for i in 0..10 {
        let r = if i % 2 == 0 { 19.0 } else { 8.5 };
        let a = -PI * 0.5 + i as f32 * PI / 5.0;
        pts.push((24.0 + a.cos() * r, 24.0 + a.sin() * r));
    }
    c.fill_poly(&pts, g);
    c.into_image()
}

fn build_ico_shield() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    let cy = [92, 224, 255, 255];
    c.fill_poly(&[(24.0, 6.0), (40.0, 13.0), (38.0, 29.0), (24.0, 42.0), (10.0, 29.0), (8.0, 13.0)], cy);
    c.fill_poly(&[(24.0, 11.0), (35.0, 16.0), (34.0, 27.0), (24.0, 36.0), (14.0, 27.0), (13.0, 16.0)], [16, 52, 92, 255]);
    c.fill_poly(&[(24.0, 15.0), (31.0, 18.0), (30.0, 26.0), (24.0, 32.0), (18.0, 26.0), (17.0, 18.0)], cy);
    c.into_image()
}

fn build_ico_cores() -> Image {
    let mut c = CanvasBuf::new(48, 48);
    c.fill_rrect(10.0, 12.0, 8.0, 24.0, 4.0, [96, 224, 255, 255]);
    c.fill_rrect(20.0, 8.0, 8.0, 32.0, 4.0, [196, 124, 255, 255]);
    c.fill_rrect(30.0, 15.0, 8.0, 21.0, 4.0, [72, 246, 178, 255]);
    c.into_image()
}

fn build_ico_card_fan() -> Image {
    let mut c = CanvasBuf::new(80, 80);
    for a in [-0.60_f32, -0.30, 0.0, 0.30, 0.60] {
        let x1 = 40.0 + a.sin() * 34.0;
        let y1 = 56.0 - a.cos() * 34.0;
        c.stroke_line(40.0, 56.0, x1, y1, 4.5, [110, 238, 255, 255]);
    }
    c.fill_rrect(28.0, 50.0, 24.0, 14.0, 4.0, [56, 189, 248, 255]);
    c.fill_circle(40.0, 57.0, 3.0, [255, 255, 255, 255]);
    c.into_image()
}

fn build_ico_card_bolt() -> Image {
    let mut c = CanvasBuf::new(80, 80);
    c.fill_poly(&[(45.0, 10.0), (22.0, 43.0), (39.0, 43.0), (34.0, 70.0), (59.0, 36.0), (42.0, 36.0)], [255, 216, 62, 255]);
    c.fill_poly(&[(43.0, 18.0), (28.0, 41.0), (41.0, 41.0), (38.0, 58.0), (52.0, 38.0), (40.0, 38.0)], [255, 248, 182, 255]);
    c.into_image()
}

fn build_ico_card_drones() -> Image {
    let mut c = CanvasBuf::new(80, 80);
    c.stroke_circle(40.0, 40.0, 20.0, 2.2, [196, 148, 255, 160]);
    for (cx, cy) in [(24.0_f32, 32.0), (56.0, 48.0)] {
        c.fill_circle(cx, cy, 12.0, [250, 204, 48, 255]);
        c.fill_circle(cx, cy, 8.5, [36, 112, 226, 255]);
        c.fill_circle(cx, cy, 4.0, [110, 242, 255, 255]);
    }
    c.into_image()
}

fn build_ico_card_mag() -> Image {
    let mut c = CanvasBuf::new(80, 80);
    for (i, x) in [20.0_f32, 35.0, 50.0].into_iter().enumerate() {
        let h = 34.0 + (i as f32) * 5.0;
        let y = 58.0 - h;
        c.fill_rrect(x, y, 10.0, h, 3.0, [246, 194, 48, 255]);
        c.fill_poly(&[(x, y + 6.0), (x + 5.0, y - 8.0), (x + 10.0, y + 6.0)], [110, 238, 255, 255]);
    }
    c.into_image()
}

fn build_ico_card_pierce() -> Image {
    let mut c = CanvasBuf::new(80, 80);
    c.stroke_line(14.0, 58.0, 62.0, 18.0, 6.0, [88, 238, 255, 255]);
    c.fill_poly(&[(68.0, 13.0), (52.0, 16.0), (62.0, 28.0)], [255, 244, 176, 255]);
    c.stroke_circle(30.0, 44.0, 12.0, 3.0, [168, 85, 247, 255]);
    c.stroke_circle(48.0, 29.0, 10.0, 3.0, [56, 189, 248, 255]);
    c.into_image()
}

fn build_ico_card_shield() -> Image {
    let mut c = CanvasBuf::new(80, 80);
    c.fill_poly(&[(40.0, 10.0), (64.0, 20.0), (60.0, 49.0), (40.0, 70.0), (20.0, 49.0), (16.0, 20.0)], [90, 224, 255, 255]);
    c.fill_poly(&[(40.0, 18.0), (56.0, 25.0), (53.0, 46.0), (40.0, 61.0), (27.0, 46.0), (24.0, 25.0)], [18, 52, 94, 255]);
    c.fill_rrect(36.0, 27.0, 8.0, 24.0, 2.0, [130, 248, 210, 255]);
    c.fill_rrect(28.0, 35.0, 24.0, 8.0, 2.0, [130, 248, 210, 255]);
    c.into_image()
}

fn build_ico_card_air() -> Image {
    let mut c = CanvasBuf::new(80, 80);
    c.fill_poly(&[(40.0, 10.0), (50.0, 34.0), (70.0, 50.0), (68.0, 56.0), (48.0, 48.0), (46.0, 60.0), (54.0, 66.0), (40.0, 62.0), (26.0, 66.0), (34.0, 60.0), (32.0, 48.0), (12.0, 56.0), (10.0, 50.0), (30.0, 34.0)], [250, 204, 48, 255]);
    c.fill_poly(&[(40.0, 18.0), (45.0, 34.0), (40.0, 42.0), (35.0, 34.0)], [255, 250, 214, 255]);
    c.into_image()
}

fn build_ico_card_squad() -> Image {
    let mut c = CanvasBuf::new(80, 80);
    for &(cx, cy, r, col) in &[
        (22.0_f32, 34.0, 9.0, [56, 189, 248, 255]),
        (58.0, 34.0, 9.0, [56, 189, 248, 255]),
        (40.0, 26.0, 12.0, [252, 204, 48, 255]),
    ] {
        c.fill_circle(cx, cy, r, col);
        c.fill_rrect(cx - r * 1.1, cy + r * 0.9, r * 2.2, r * 1.6, 5.0, col);
        c.fill_rrect(cx - r * 0.65, cy - r * 0.25, r * 1.3, r * 0.45, 2.0, [14, 34, 62, 255]);
    }
    c.into_image()
}

pub(super) fn setup_gatefront_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
) {
    let cover_hero = load_linear_webp(&asset_server, "gatefront_web/cover_hero.webp");
    let hangar_scrim = images.add(build_hangar_scrim_image());
    let oc_aura = images.add(build_oc_aura_image());
    let coast_day = load_linear_webp(&asset_server, "gatefront_web/coast_day.webp");
    let coast_boss = load_linear_webp(&asset_server, "gatefront_web/coast_boss.webp");

    let alloy_tex = images.add(build_alloy_image());
    let hazard_tex = images.add(build_hazard_image());
    let asphalt_tex = images.add(build_wet_asphalt_image());
    let gate_blue_tex = images.add(build_gate_energy_image([0.22, 0.84, 1.0]));
    let gate_red_tex = images.add(build_gate_energy_image([1.0, 0.28, 0.38]));
    let gate_green_tex = images.add(build_gate_energy_image([0.13, 0.96, 0.62]));

    let ico_avatar = images.add(build_ico_avatar());
    let ico_rifle = images.add(build_ico_rifle());
    let ico_jet = images.add(build_ico_jet());
    let ico_air_ring = images.add(build_air_ring_image(0));
    let ico_sound_on = images.add(build_ico_sound(true));
    let ico_sound_off = images.add(build_ico_sound(false));
    let ico_pause = images.add(build_ico_pause());
    let ico_gear = images.add(build_ico_gear());
    let ico_book = images.add(build_ico_book());
    let ico_trophy = images.add(build_ico_trophy());
    let ico_star = images.add(build_ico_star());
    let ico_shield = images.add(build_ico_shield());
    let ico_cores = images.add(build_ico_cores());
    let ico_card_fan = images.add(build_ico_card_fan());
    let ico_card_bolt = images.add(build_ico_card_bolt());
    let ico_card_drones = images.add(build_ico_card_drones());
    let ico_card_mag = images.add(build_ico_card_mag());
    let ico_card_pierce = images.add(build_ico_card_pierce());
    let ico_card_shield = images.add(build_ico_card_shield());
    let ico_card_air = images.add(build_ico_card_air());
    let ico_card_squad = images.add(build_ico_card_squad());
    let ico_upg_ammo = images.add(build_ico_upg_ammo());
    let ico_upg_hp = images.add(build_ico_upg_hp());
    let ico_upg_atk = images.add(build_ico_upg_atk());
    let ico_upg_arm = images.add(build_ico_upg_arm());
    let ico_upg_air = images.add(build_ico_upg_air());

    let assets = GatefrontAssets {
        cover_hero,
        hangar_scrim,
        oc_aura,
        coast_day_mat: materials.add(StandardMaterial {
            base_color_texture: Some(coast_day),
            unlit: true,
            fog_enabled: false,
            ..default()
        }),
        coast_boss_mat: materials.add(StandardMaterial {
            base_color_texture: Some(coast_boss),
            unlit: true,
            fog_enabled: false,
            ..default()
        }),
        ico_avatar,
        ico_rifle,
        ico_jet,
        ico_air_ring,
        ico_sound_on,
        ico_sound_off,
        ico_pause,
        ico_gear,
        ico_book,
        ico_trophy,
        ico_star,
        ico_shield,
        ico_cores,
        ico_card_fan,
        ico_card_bolt,
        ico_card_drones,
        ico_card_mag,
        ico_card_pierce,
        ico_card_shield,
        ico_card_air,
        ico_card_squad,
        ico_upg_ammo,
        ico_upg_hp,
        ico_upg_atk,
        ico_upg_arm,
        ico_upg_air,
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        bevel: meshes.add(build_bevel_box_mesh(0.13)),
        sphere: meshes.add(Sphere::new(0.5)),
        dome: meshes.add(build_dome_mesh(20, 9)),
        cyl: meshes.add(Cylinder::new(0.5, 1.0)),
        cone: meshes.add(Cone::new(0.5, 1.0)),
        torus: meshes.add(Torus::new(0.42, 0.08)),
        plane: meshes.add(Plane3d::default().mesh().size(1.0, 1.0)),
        ring_flat: meshes.add(Annulus::new(0.76, 1.0)),
        jet_wing: meshes.add(build_jet_wing_mesh()),
        cape_top: meshes.add(build_cape_top_mesh()),
        cape_under: meshes.add(build_cape_under_mesh()),
        cape_tail: meshes.add(build_cape_tail_mesh()),
        bridge_deck: meshes.add(build_bridge_deck_mesh()),
        curb_l: meshes.add(build_curb_wall_mesh(-1.0)),
        curb_r: meshes.add(build_curb_wall_mesh(1.0)),
        cap_l: meshes.add(build_curb_cap_mesh(-1.0)),
        cap_r: meshes.add(build_curb_cap_mesh(1.0)),

        asphalt_mat: materials.add(StandardMaterial {
            base_color_texture: Some(asphalt_tex),
            metallic: 0.22,
            perceptual_roughness: 0.38,
            reflectance: 0.56,
            ..default()
        }),
        hazard_mat: materials.add(StandardMaterial {
            base_color_texture: Some(hazard_tex),
            metallic: 0.20,
            perceptual_roughness: 0.48,
            ..default()
        }),
        curb_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.46, 0.50, 0.56),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.20,
            perceptual_roughness: 0.55,
            ..default()
        }),
        rail_gold_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.90, 0.64, 0.14),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.78,
            perceptual_roughness: 0.28,
            ..default()
        }),
        pylon_glow_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.98, 1.0),
            emissive: LinearRgba::rgb(2.4, 2.5, 2.8),
            unlit: true,
            ..default()
        }),
        lamp_glow_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.95, 0.78),
            emissive: LinearRgba::rgb(2.8, 2.3, 1.4),
            unlit: true,
            ..default()
        }),
        cable_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.82, 0.88),
            metallic: 0.85,
            perceptual_roughness: 0.32,
            ..default()
        }),
        contrail_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.96, 0.92, 0.62),
            emissive: LinearRgba::rgb(1.5, 1.45, 1.4),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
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
            base_color: Color::srgba(1.0, 0.22, 0.24, 0.92),
            emissive: LinearRgba::rgb(4.8, 0.36, 0.28),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        lane_glow_red: materials.add(StandardMaterial {
            base_color: Color::srgba(0.98, 0.16, 0.18, 0.24),
            emissive: LinearRgba::rgb(2.2, 0.18, 0.14),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        gate_spill_blue: materials.add(StandardMaterial {
            base_color: Color::srgba(0.22, 0.84, 1.0, 0.26),
            emissive: LinearRgba::rgb(0.22, 1.25, 1.95),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        gate_spill_green: materials.add(StandardMaterial {
            base_color: Color::srgba(0.13, 0.96, 0.62, 0.30),
            emissive: LinearRgba::rgb(0.18, 1.85, 0.98),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        gate_spill_red: materials.add(StandardMaterial {
            base_color: Color::srgba(0.98, 0.32, 0.44, 0.28),
            emissive: LinearRgba::rgb(1.95, 0.28, 0.34),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),

        armor_blue: materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.40, 0.84),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.76,
            perceptual_roughness: 0.24,
            ..default()
        }),
        armor_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.76, 0.18),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.88,
            perceptual_roughness: 0.18,
            ..default()
        }),
        armor_silver: materials.add(StandardMaterial {
            base_color: Color::srgb(0.82, 0.87, 0.94),
            metallic: 0.92,
            perceptual_roughness: 0.18,
            ..default()
        }),
        armor_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.15, 0.19, 0.26),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.74,
            perceptual_roughness: 0.38,
            ..default()
        }),
        cape_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.82, 0.10, 0.12),
            emissive: LinearRgba::rgb(0.10, 0.01, 0.01),
            perceptual_roughness: 0.56,
            ..default()
        }),
        emerald_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.96, 0.56),
            emissive: LinearRgba::rgb(0.22, 2.4, 0.95),
            unlit: true,
            ..default()
        }),
        visor_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.55, 0.96, 1.0),
            emissive: LinearRgba::rgb(0.55, 3.4, 4.8),
            unlit: true,
            ..default()
        }),
        thruster_cyan: materials.add(StandardMaterial {
            base_color: Color::srgba(0.45, 0.92, 1.0, 0.92),
            emissive: LinearRgba::rgb(0.5, 3.6, 5.4),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        bolt_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.72, 0.97, 1.0),
            emissive: LinearRgba::rgb(0.8, 4.2, 6.2),
            unlit: true,
            ..default()
        }),
        bolt_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.92, 0.48),
            emissive: LinearRgba::rgb(5.0, 3.4, 0.5),
            unlit: true,
            ..default()
        }),
        muzzle_glow: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.94, 0.56, 0.92),
            emissive: LinearRgba::rgb(5.4, 3.6, 0.8),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),

        enemy_metal: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.24, 0.30),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.78,
            perceptual_roughness: 0.32,
            ..default()
        }),
        enemy_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.16, 0.16),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.62,
            perceptual_roughness: 0.24,
            ..default()
        }),
        enemy_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.68, 0.14),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.76,
            perceptual_roughness: 0.26,
            ..default()
        }),
        enemy_purple: materials.add(StandardMaterial {
            base_color: Color::srgb(0.46, 0.18, 0.56),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.78,
            perceptual_roughness: 0.26,
            ..default()
        }),
        enemy_orange: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.36, 0.14),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.70,
            perceptual_roughness: 0.26,
            ..default()
        }),
        enemy_shield_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.22, 0.84, 1.0, 0.58),
            emissive: LinearRgba::rgb(0.25, 1.8, 3.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        enemy_flash: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: LinearRgba::rgb(4.5, 3.8, 2.8),
            unlit: true,
            ..default()
        }),
        enemy_orb_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.26, 0.30),
            emissive: LinearRgba::rgb(4.5, 0.5, 0.4),
            unlit: true,
            ..default()
        }),

        boss_gunmetal: materials.add(StandardMaterial {
            base_color: Color::srgb(0.21, 0.25, 0.32),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.82,
            perceptual_roughness: 0.28,
            ..default()
        }),
        boss_crimson: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.15, 0.16),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.72,
            perceptual_roughness: 0.26,
            ..default()
        }),
        boss_cobalt: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.44, 0.84),
            base_color_texture: Some(alloy_tex.clone()),
            metallic: 0.76,
            perceptual_roughness: 0.24,
            ..default()
        }),
        boss_obsidian: materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.15, 0.20),
            base_color_texture: Some(alloy_tex),
            metallic: 0.84,
            perceptual_roughness: 0.26,
            ..default()
        }),
        boss_cannon_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.56, 0.14),
            emissive: LinearRgba::rgb(5.2, 1.9, 0.22),
            unlit: true,
            ..default()
        }),
        boss_core_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.45, 0.96, 1.0),
            emissive: LinearRgba::rgb(0.9, 4.4, 6.2),
            unlit: true,
            ..default()
        }),
        boss_core_ember: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.38, 0.20),
            emissive: LinearRgba::rgb(5.2, 1.2, 0.4),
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
            base_color: Color::srgb(0.66, 0.72, 0.80),
            metallic: 0.78,
            perceptual_roughness: 0.28,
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
            emissive: LinearRgba::rgb(2.65, 0.34, 0.32),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),
        gate_green_panel: materials.add(StandardMaterial {
            base_color_texture: Some(gate_green_tex),
            emissive: LinearRgba::rgb(0.20, 2.60, 1.28),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            cull_mode: None,
            ..default()
        }),

        jet_hull_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.90, 0.96),
            metallic: 0.88,
            perceptual_roughness: 0.22,
            ..default()
        }),
        jet_accent_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.38, 0.68),
            metallic: 0.84,
            perceptual_roughness: 0.24,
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
            base_color: Color::srgba(1.0, 0.86, 0.36, 0.95),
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
            base_color: Color::srgba(0.22, 1.0, 0.62, 0.92),
            emissive: LinearRgba::rgb(0.45, 4.4, 1.85),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        shadow_disc_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.02, 0.04, 0.08, 0.42),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        spark_gold_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.90, 0.36),
            emissive: LinearRgba::rgb(4.6, 3.0, 0.5),
            unlit: true,
            ..default()
        }),
        spark_red_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.36, 0.42),
            emissive: LinearRgba::rgb(4.4, 0.5, 0.5),
            unlit: true,
            ..default()
        }),
        spark_cyan_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.45, 0.94, 1.0),
            emissive: LinearRgba::rgb(0.8, 3.8, 5.2),
            unlit: true,
            ..default()
        }),
        spark_brass_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.78, 0.28),
            metallic: 0.9,
            perceptual_roughness: 0.24,
            ..default()
        }),
        smoke_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.22, 0.24, 0.28, 0.62),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
    };

    let sfx_bank = build_sfx_bank(&mut audio_sources);
    commands.insert_resource(sfx_bank);
    commands.insert_resource(assets);
    commands.init_resource::<GatefrontPointer>();
    commands.init_resource::<GatefrontSceneState>();
}

/// ZERO-FLICKER camera update: only inserts `DistanceFog` when entering or changing mood!
#[allow(clippy::too_many_arguments)]
pub(super) fn update_gatefront_camera(
    gf: &GatefrontGame,
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
    commands: &mut Commands,
    cam_entity: Entity,
    fog_mood: &mut Option<bool>,
) {
    let boss_mood = matches!(gf.screen, GatefrontScreen::Boss | GatefrontScreen::Cards);
    if *fog_mood != Some(boss_mood) {
        *fog_mood = Some(boss_mood);
        camera.viewport = None;
        camera.clear_color = ClearColorConfig::Custom(if boss_mood {
            Color::srgb(0.28, 0.12, 0.16)
        } else {
            Color::srgb(0.16, 0.28, 0.44)
        });
        ambient.color = if boss_mood {
            Color::srgb(1.0, 0.72, 0.56)
        } else {
            Color::srgb(0.84, 0.92, 1.0)
        };
        ambient.brightness = if boss_mood { 660.0 } else { 820.0 };
        commands.entity(cam_entity).insert(DistanceFog {
            color: if boss_mood {
                Color::srgb(0.68, 0.34, 0.24)
            } else {
                Color::srgb(0.56, 0.76, 0.94)
            },
            falloff: FogFalloff::Linear {
                start: 44.0,
                end: 132.0,
            },
            ..default()
        });
        *projection = Projection::Perspective(PerspectiveProjection {
            fov: (if boss_mood { 48.0_f32 } else { 46.0_f32 }) * PI / 180.0,
            near: 0.2,
            far: 220.0,
            ..default()
        });
    }

    let shake_mul = gf.save.shake_pct as f32 / 100.0;
    let shake = if gf.screen_shake > 0.01 && shake_mul > 0.0 {
        Vec3::new(
            (gf.run_time * 47.0).sin() * gf.screen_shake * 0.22 * shake_mul,
            (gf.run_time * 61.0).cos() * gf.screen_shake * 0.16 * shake_mul,
            0.0,
        )
    } else {
        Vec3::ZERO
    };

    *transform = match gf.screen {
        GatefrontScreen::Hangar => {
            Transform::from_xyz(0.0, 5.2, 16.5).looking_at(Vec3::new(0.0, 1.8, -10.0), Vec3::Y)
        }
        GatefrontScreen::Boss | GatefrontScreen::Cards => {
            Transform::from_xyz(shake.x, 5.85 + shake.y, 17.8)
                .looking_at(Vec3::new(0.0, 2.45, -12.0), Vec3::Y)
        }
        _ => {
            let follow = (gf.save.cam_follow as f32 / 100.0) * 0.22;
            let cx = gf.squad_x * follow;
            Transform::from_xyz(cx + shake.x, 5.45 + shake.y, 16.6)
                .looking_at(Vec3::new(cx * 0.45, 0.72, -11.5), Vec3::Y)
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
    if keys.just_pressed(KeyCode::KeyP) {
        if s.gatefront.modal != GatefrontModal::None {
            s.gatefront.close_modal();
        } else {
            s.gatefront.toggle_pause();
        }
        if s.gatefront.take_ui_rebuild() {
            s.ui_dirty = true;
        }
        return;
    }
    if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyE) {
        s.gatefront.trigger_airstrike();
    }

    if !matches!(s.gatefront.screen, GatefrontScreen::Battle | GatefrontScreen::Boss)
        || s.gatefront.paused
        || s.gatefront.modal != GatefrontModal::None
    {
        return;
    }

    let sens = s.gatefront.save.drag_sens as f32 / 100.0;
    let mut dir = 0.0;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        dir -= 1.0;
    }
    if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        dir += 1.0;
    }
    if dir != 0.0 {
        s.gatefront.steer(dir * sens, dt);
        return;
    }

    let Ok(window) = windows.single() else {
        return;
    };
    let w = window.width().max(1.0);
    let h = window.height().max(1.0);

    // Touch drag (accumulate on target_x for crisp zero-lag response matching engine.js)
    if let Some(tid) = pointer.active_touch {
        if let Some(t) = touches.get_pressed(tid) {
            let p = t.position();
            let dx = (p.x - pointer.last_x) / w * 8.8 * sens;
            pointer.last_x = p.x;
            let next = s.gatefront.target_x + dx;
            s.gatefront.set_squad_target_x(next, dt);
            return;
        } else {
            pointer.active_touch = None;
            pointer.dragging = false;
        }
    }
    for t in touches.iter_just_pressed() {
        let p = t.position();
        let in_air = p.x > w * 0.84 && p.y > h * 0.68;
        let in_wep = p.x < w * 0.22 && p.y > h * 0.78;
        if p.y > h * 0.14 && !in_air && !in_wep {
            pointer.active_touch = Some(t.id());
            pointer.last_x = p.x;
            pointer.dragging = true;
            break;
        }
    }
    if pointer.active_touch.is_some() {
        return;
    }

    if mouse.just_pressed(MouseButton::Left) {
        if let Some(p) = window.cursor_position() {
            let in_air = p.x > w * 0.84 && p.y > h * 0.68;
            let in_wep = p.x < w * 0.22 && p.y > h * 0.78;
            if p.y > h * 0.14 && !in_air && !in_wep {
                pointer.dragging = true;
                pointer.last_x = p.x;
            }
        }
    } else if mouse.pressed(MouseButton::Left) && pointer.dragging {
        if let Some(p) = window.cursor_position() {
            let dx = (p.x - pointer.last_x) / w * 8.8 * sens;
            pointer.last_x = p.x;
            let next = s.gatefront.target_x + dx;
            s.gatefront.set_squad_target_x(next, dt);
        }
    } else {
        pointer.dragging = false;
    }
}

pub(super) fn gatefront_sfx_system(
    mut s: ResMut<Session>,
    gf_sfx: Option<Res<GatefrontSfxBank>>,
    mut state: ResMut<GatefrontSceneState>,
    mut bgm_q: Query<(Entity, &GatefrontBgmAudio, Option<&mut AudioSink>)>,
    mut commands: Commands,
) {
    let Some(bank) = gf_sfx else {
        return;
    };
    let in_gf = s.mode == GameMode::Gatefront && !s.library_open;
    let gf = &s.gatefront;
    let want_bgm = in_gf
        && !gf.preview_frozen
        && !gf.paused
        && gf.modal == GatefrontModal::None
        && matches!(gf.screen, GatefrontScreen::Battle | GatefrontScreen::Boss)
        && gf.save.bgm_enabled
        && gf.save.bgm_vol > 0;
    let want_boss = gf.screen == GatefrontScreen::Boss;
    let bgm_vol = (gf.save.bgm_vol as f32 / 100.0) * 0.42;

    if want_bgm {
        let mut matched = false;
        for (ent, tag, sink) in &mut bgm_q {
            if tag.boss_mood == want_boss && !matched {
                matched = true;
                if let Some(mut sk) = sink {
                    sk.set_volume(Volume::Linear(bgm_vol));
                }
            } else {
                commands.entity(ent).despawn();
            }
        }
        if !matched {
            commands.spawn((
                GatefrontBgmAudio { boss_mood: want_boss },
                AudioPlayer::new(if want_boss {
                    bank.bgm_boss.clone()
                } else {
                    bank.bgm_battle.clone()
                }),
                PlaybackSettings::LOOP.with_volume(Volume::Linear(bgm_vol)),
            ));
        }
    } else {
        for (ent, _, _) in &bgm_q {
            commands.entity(ent).despawn();
        }
    }

    if !in_gf {
        s.gatefront.pending_sfx.clear();
        return;
    }
    let sfx_on = s.gatefront.save.sfx_enabled;
    let gun_v = s.gatefront.save.gun_vol as f32 / 100.0;
    let hit_v = s.gatefront.save.hit_vol as f32 / 100.0;
    let now = s.gatefront.run_time;
    let events = std::mem::take(&mut s.gatefront.pending_sfx);
    for ev in events {
        if ev == GatefrontSfx::PreviewBgm {
            play_sound(&mut commands, bank.preview_bgm.clone(), bgm_vol.max(0.18));
            continue;
        }
        if !sfx_on {
            continue;
        }
        match ev {
            GatefrontSfx::Shot | GatefrontSfx::ShotFalcon => {
                if (now - state.last_shot_sfx_t).abs() >= 0.05 {
                    state.last_shot_sfx_t = now;
                    play_sound(&mut commands, bank.shot_falcon.clone(), 0.28 * gun_v);
                }
            }
            GatefrontSfx::ShotShotgun => {
                if (now - state.last_shot_sfx_t).abs() >= 0.08 {
                    state.last_shot_sfx_t = now;
                    play_sound(&mut commands, bank.shot_shotgun.clone(), 0.34 * gun_v);
                }
            }
            GatefrontSfx::ShotVulcan => {
                if (now - state.last_shot_sfx_t).abs() >= 0.045 {
                    state.last_shot_sfx_t = now;
                    play_sound(&mut commands, bank.shot_vulcan.clone(), 0.24 * gun_v);
                }
            }
            GatefrontSfx::ShotLaser => {
                if (now - state.last_shot_sfx_t).abs() >= 0.055 {
                    state.last_shot_sfx_t = now;
                    play_sound(&mut commands, bank.shot_laser.clone(), 0.26 * gun_v);
                }
            }
            GatefrontSfx::Hit => play_sound(&mut commands, bank.hit.clone(), 0.16 * hit_v),
            GatefrontSfx::Clang => play_sound(&mut commands, bank.clang.clone(), 0.24 * hit_v),
            GatefrontSfx::Kill => play_sound(&mut commands, bank.kill.clone(), 0.30 * hit_v),
            GatefrontSfx::Flip => play_sound(&mut commands, bank.flip.clone(), 0.32),
            GatefrontSfx::Gate => play_sound(&mut commands, bank.gate.clone(), 0.28),
            GatefrontSfx::Dodge => play_sound(&mut commands, bank.dodge.clone(), 0.32),
            GatefrontSfx::Airstrike => play_sound(&mut commands, bank.airstrike.clone(), 0.40 * hit_v),
            GatefrontSfx::Boss => play_sound(&mut commands, bank.boss.clone(), 0.38),
            GatefrontSfx::Bad | GatefrontSfx::Hurt => play_sound(&mut commands, bank.bad.clone(), 0.30),
            GatefrontSfx::Card => play_sound(&mut commands, bank.card.clone(), 0.32),
            GatefrontSfx::PreviewCombat => {
                play_sound(&mut commands, bank.shot_falcon.clone(), 0.30 * gun_v.max(0.25));
                play_sound(&mut commands, bank.kill.clone(), 0.30 * hit_v.max(0.25));
            }
            GatefrontSfx::PreviewBgm => {}
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync_gatefront_3d(
    mut commands: Commands,
    s: Res<Session>,
    assets: Option<Res<GatefrontAssets>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut state: ResMut<GatefrontSceneState>,
    env_q: Query<Entity, With<Gatefront3d>>,
    dyn_q: Query<Entity, With<GatefrontDyn>>,
    mut scroll_q: Query<(&GatefrontScrollSeg, &mut Transform)>,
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
    // On Hangar screen, the full-bleed cover_hero.webp artwork is displayed in UI.
    if gf.screen == GatefrontScreen::Hangar {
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

    let boss_mood = matches!(gf.screen, GatefrontScreen::Boss | GatefrontScreen::Cards);
    let env_zone = gf.env_zone();
    if !state.env_active || state.env_boss_mood != boss_mood || state.env_zone != env_zone {
        for e in &env_q {
            commands.entity(e).despawn();
        }
        spawn_bridge_env(&mut commands, &assets, &mut materials, boss_mood, env_zone);
        state.env_active = true;
        state.env_boss_mood = boss_mood;
        state.env_zone = env_zone;
        state.last_uv_scroll = -1.0;
    }

    // Smoothly scroll wet-asphalt & slim hazard-cap UVs without touching static geometry
    let off = gf.scroll_offset;
    if (off - state.last_uv_scroll).abs() > 0.001 {
        state.last_uv_scroll = off;
        let uv_off = -(off * 0.08).fract();
        if let Some(m) = materials.get_mut(&assets.asphalt_mat) {
            m.uv_transform = Affine2::from_translation(Vec2::new(0.0, uv_off));
        }
        if let Some(m) = materials.get_mut(&assets.hazard_mat) {
            m.uv_transform = Affine2::from_translation(Vec2::new(0.0, (uv_off * 4.0).fract()));
        }
    }

    // Smoothly ride scrolling lamps, towers & cables along the curved rising bridge
    for (seg, mut tf) in &mut scroll_q {
        let base_scroll = off % seg.wrap;
        let anchor_z = seg.base_z + base_scroll;
        let y = bridge_y(anchor_z);
        tf.translation.z = anchor_z + seg.z_off;
        tf.translation.y = y + seg.y_off;
        if seg.follow_pitch {
            tf.rotation = Quat::from_rotation_x(bridge_slope_pitch(anchor_z));
        }
    }

    for e in &dyn_q {
        commands.entity(e).despawn();
    }
    spawn_dynamic_entities(&mut commands, &assets, gf, boss_mood);
}

fn spawn_bridge_env(
    commands: &mut Commands,
    a: &GatefrontAssets,
    _materials: &mut Assets<StandardMaterial>,
    boss_mood: bool,
    env_zone: u8,
) {
    // Key directional light evolving smoothly across 4 distance zones
    let (key_col, key_lux, rim_col, use_sunset_bg) = match env_zone {
        0 => (Color::srgb(1.0, 0.96, 0.88), 17_000.0, Color::srgb(0.45, 0.84, 1.0), false),
        1 => (Color::srgb(1.0, 0.90, 0.72), 16_200.0, Color::srgb(0.55, 0.86, 1.0), false),
        2 => (Color::srgb(1.0, 0.78, 0.52), 15_200.0, Color::srgb(0.52, 0.76, 1.0), true),
        _ => (Color::srgb(1.0, 0.70, 0.42), 14_500.0, Color::srgb(0.45, 0.84, 1.0), true),
    };
    commands.spawn((
        Gatefront3d,
        DirectionalLight {
            color: key_col,
            illuminance: key_lux,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(14.0, 16.0, 8.0).looking_at(Vec3::new(0.0, 0.0, -8.0), Vec3::Y),
    ));

    // Cool cyan rim light for metallic cobalt mecha bevel highlights
    commands.spawn((
        Gatefront3d,
        DirectionalLight {
            color: rim_col,
            illuminance: 5_800.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(-16.0, 10.0, 14.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));

    // Panoramic WebP Harbor Backdrop (edge-to-edge fill behind rising bridge)
    commands.spawn((
        Gatefront3d,
        Mesh3d(a.plane.clone()),
        MeshMaterial3d(if boss_mood || use_sunset_bg {
            a.coast_boss_mat.clone()
        } else {
            a.coast_day_mat.clone()
        }),
        Transform::from_xyz(0.0, 6.2, -70.0)
            .with_rotation(Quat::from_rotation_x(PI * 0.5))
            .with_scale(Vec3::new(242.0, 1.0, 118.0)),
    ));

    // Single curved rising road deck + slim concrete curbs + slim diagonal hazard cap
    commands.spawn((
        Gatefront3d,
        Mesh3d(a.bridge_deck.clone()),
        MeshMaterial3d(a.asphalt_mat.clone()),
    ));
    for m in [a.curb_l.clone(), a.curb_r.clone()] {
        commands.spawn((
            Gatefront3d,
            Mesh3d(m),
            MeshMaterial3d(a.curb_mat.clone()),
        ));
    }
    for m in [a.cap_l.clone(), a.cap_r.clone()] {
        commands.spawn((
            Gatefront3d,
            Mesh3d(m),
            MeshMaterial3d(a.hazard_mat.clone()),
        ));
    }

    // Glowing cyan/amber curb beacons right beside the squad
    let led_mat = if boss_mood {
        a.led_amber_mat.clone()
    } else {
        a.led_cyan_mat.clone()
    };
    for side in [-1.0_f32, 1.0] {
        let bx = side * (BRIDGE_HALF_W + 0.16);
        let bz = 2.6;
        let by = bridge_y(bz);
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.bevel.clone()),
            MeshMaterial3d(a.armor_dark.clone()),
            Transform::from_xyz(bx, by + 0.72, bz).with_scale(Vec3::new(0.28, 0.38, 0.28)),
        ));
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(led_mat.clone()),
            Transform::from_xyz(bx, by + 0.94, bz).with_scale(Vec3::new(0.30, 0.12, 0.30)),
        ));

        // Cantilever street lamps (4 pairs scrolling smoothly on the bridge slope)
        for &lz in &[-2.0_f32, -12.0, -22.0, -32.0] {
            let xb = side * (BRIDGE_HALF_W + 0.44);
            let y0 = bridge_y(lz);
            commands.spawn((
                Gatefront3d,
                GatefrontScrollSeg { base_z: lz, wrap: 10.0, y_off: 2.1, z_off: 0.0, follow_pitch: false },
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(xb, y0 + 2.1, lz).with_scale(Vec3::new(0.15, 4.2, 0.15)),
            ));
            commands.spawn((
                Gatefront3d,
                GatefrontScrollSeg { base_z: lz, wrap: 10.0, y_off: 4.18, z_off: 0.0, follow_pitch: false },
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(xb - side * 0.42, y0 + 4.18, lz)
                    .with_rotation(Quat::from_rotation_z(side * 0.26))
                    .with_scale(Vec3::new(0.95, 0.13, 0.13)),
            ));
            commands.spawn((
                Gatefront3d,
                GatefrontScrollSeg { base_z: lz, wrap: 10.0, y_off: 4.28, z_off: 0.0, follow_pitch: false },
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.lamp_glow_mat.clone()),
                Transform::from_xyz(xb - side * 0.86, y0 + 4.28, lz)
                    .with_scale(Vec3::new(0.36, 0.11, 0.22)),
            ));
        }

        // Cable-stayed suspension pylons + crisp white glow collars + gold crown + diagonal steel cables
        for &tz in &[-9.5_f32, -24.5, -39.5] {
            let x = side * (BRIDGE_HALF_W + 0.62);
            let y0 = bridge_y(tz);
            commands.spawn((
                Gatefront3d,
                GatefrontScrollSeg { base_z: tz, wrap: 15.0, y_off: 3.4, z_off: 0.0, follow_pitch: false },
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_silver.clone()),
                Transform::from_xyz(x, y0 + 3.4, tz).with_scale(Vec3::new(0.60, 7.2, 0.60)),
            ));
            commands.spawn((
                Gatefront3d,
                GatefrontScrollSeg { base_z: tz, wrap: 15.0, y_off: 6.72, z_off: 0.0, follow_pitch: false },
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.pylon_glow_mat.clone()),
                Transform::from_xyz(x, y0 + 6.72, tz).with_scale(Vec3::new(0.64, 0.90, 0.64)),
            ));
            commands.spawn((
                Gatefront3d,
                GatefrontScrollSeg { base_z: tz, wrap: 15.0, y_off: 7.36, z_off: 0.0, follow_pitch: false },
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.rail_gold_mat.clone()),
                Transform::from_xyz(x, y0 + 7.36, tz).with_scale(Vec3::new(0.78, 0.44, 0.78)),
            ));
            // Exact cable-stayed steel wire from pylon top (z=tz, y=7.2) down to curb ahead (z=tz+8.5, y=0.55)
            let p_top = Vec3::new(x, y0 + 7.2, tz);
            let p_bot = Vec3::new(x, bridge_y(tz + 8.5) + 0.55, tz + 8.5);
            let cable_vec = p_top - p_bot;
            let cable_len = cable_vec.length();
            let cable_mid = (p_top + p_bot) * 0.5;
            let cable_rot = Quat::from_rotation_arc(Vec3::Y, cable_vec.normalize_or_zero());
            commands.spawn((
                Gatefront3d,
                GatefrontScrollSeg {
                    base_z: tz,
                    wrap: 15.0,
                    y_off: 3.875,
                    z_off: 4.25,
                    follow_pitch: false,
                },
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.cable_mat.clone()),
                Transform::from_translation(cable_mid)
                    .with_rotation(cable_rot)
                    .with_scale(Vec3::new(0.06, cable_len, 0.06)),
            ));
        }
    }

    // Center lane edge stripes in battle (dynamic Boss laser rails moved to spawn_dynamic_entities!)
    if !boss_mood {
        let ly = bridge_y(3.4) + 0.045;
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.visor_cyan.clone()),
            Transform::from_xyz(-2.65, ly, 3.4).with_scale(Vec3::new(5.1, 0.04, 0.16)),
        ));
        commands.spawn((
            Gatefront3d,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(a.armor_gold.clone()),
            Transform::from_xyz(2.65, ly, 3.4).with_scale(Vec3::new(5.1, 0.04, 0.16)),
        ));
    }
}

fn spawn_scenery_prop(commands: &mut Commands, a: &GatefrontAssets, p: &SceneryProp) {
    let sc = p.scale;
    let rot = Quat::from_rotation_y(p.yaw);
    match p.kind {
        SceneryKind::ContainerShip => {
            // Long navy hull + white bridge tower + stacked colorful cargo containers
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(p.x, p.y + 0.9 * sc, p.z).with_rotation(rot).with_scale(Vec3::new(3.6, 1.8, 12.5) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.armor_silver.clone()),
                Transform::from_xyz(p.x, p.y + 2.8 * sc, p.z + 3.6 * sc).with_rotation(rot).with_scale(Vec3::new(2.8, 2.2, 2.4) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.visor_cyan.clone()),
                Transform::from_xyz(p.x, p.y + 3.3 * sc, p.z + 2.35 * sc).with_rotation(rot).with_scale(Vec3::new(2.2, 0.42, 0.14) * sc),
            ));
            let mats = [a.boss_crimson.clone(), a.armor_gold.clone(), a.armor_blue.clone(), a.enemy_orange.clone()];
            for i in 0..4usize {
                let oz = -3.8 + (i % 2) as f32 * 2.6;
                let oy = 2.2 + (i / 2) as f32 * 1.15;
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(mats[(i + p.seed as usize) % mats.len()].clone()),
                    Transform::from_xyz(p.x, p.y + oy * sc, p.z + oz * sc).with_rotation(rot).with_scale(Vec3::new(2.6, 1.05, 2.2) * sc),
                ));
            }
        }
        SceneryKind::HarborCrane => {
            // Tall golden A-frame gantry crane + horizontal boom + hanging container
            for side in [-2.2_f32, 2.2] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.bevel.clone()),
                    MeshMaterial3d(a.armor_gold.clone()),
                    Transform::from_xyz(p.x, p.y + 5.6 * sc, p.z + side * sc).with_scale(Vec3::new(0.65, 11.2, 0.65) * sc),
                ));
            }
            let dir = if p.x < 0.0 { 1.0_f32 } else { -1.0_f32 };
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_gold.clone()),
                Transform::from_xyz(p.x + dir * 2.4 * sc, p.y + 10.6 * sc, p.z).with_scale(Vec3::new(8.2, 0.72, 1.4) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.led_amber_mat.clone()),
                Transform::from_xyz(p.x, p.y + 11.6 * sc, p.z).with_scale(Vec3::new(0.55, 0.55, 0.55) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.boss_crimson.clone()),
                Transform::from_xyz(p.x + dir * 4.2 * sc, p.y + 7.2 * sc, p.z).with_scale(Vec3::new(1.8, 1.1, 1.8) * sc),
            ));
        }
        SceneryKind::SkyscraperCluster => {
            for (i, (ox, oz, w, h)) in [(-2.4_f32, -1.8_f32, 3.2_f32, 15.0_f32), (1.8, 0.8, 3.8, 21.0), (4.6, -2.5, 2.8, 13.0)].into_iter().enumerate() {
                let mat = if i == 1 { a.boss_cobalt.clone() } else { a.armor_silver.clone() };
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.bevel.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_xyz(p.x + ox * sc, p.y + h * 0.5 * sc, p.z + oz * sc).with_scale(Vec3::new(w, h, w) * sc),
                ));
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(if i == 1 { a.visor_cyan.clone() } else { a.led_amber_mat.clone() }),
                    Transform::from_xyz(p.x + ox * sc, p.y + (h - 1.2) * sc, p.z + oz * sc).with_scale(Vec3::new(w + 0.16, 0.45, w + 0.16) * sc),
                ));
            }
        }
        SceneryKind::BridgeArchGantry => {
            // Dramatic steel arch gantry spanning cleanly over the bridge curbs!
            let by = bridge_y(p.z);
            let h = 6.6;
            for side in [-1.0_f32, 1.0] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.bevel.clone()),
                    MeshMaterial3d(a.armor_dark.clone()),
                    Transform::from_xyz(side * 6.35, by + h * 0.5, p.z).with_scale(Vec3::new(0.68, h, 0.90)),
                ));
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(if p.seed % 2 == 0 { a.led_cyan_mat.clone() } else { a.led_amber_mat.clone() }),
                    Transform::from_xyz(side * 6.02, by + h * 0.62, p.z).with_scale(Vec3::new(0.14, 2.2, 0.36)),
                ));
            }
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_silver.clone()),
                Transform::from_xyz(0.0, by + h + 0.35, p.z).with_scale(Vec3::new(13.6, 0.72, 1.15)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(if p.seed % 2 == 0 { a.visor_cyan.clone() } else { a.armor_gold.clone() }),
                Transform::from_xyz(0.0, by + h + 0.35, p.z + 0.60).with_scale(Vec3::new(8.4, 0.34, 0.10)),
            ));
        }
        SceneryKind::RadarDome => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(p.x, p.y + 1.4 * sc, p.z).with_scale(Vec3::new(5.2, 2.8, 5.2) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.armor_silver.clone()),
                Transform::from_xyz(p.x, p.y + 4.4 * sc, p.z).with_scale(Vec3::splat(3.4 * sc)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.visor_cyan.clone()),
                Transform::from_xyz(p.x, p.y + 6.8 * sc, p.z).with_scale(Vec3::new(0.22, 2.2, 0.22) * sc),
            ));
        }
        SceneryKind::FuelDepot => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(p.x, p.y + 0.8 * sc, p.z).with_scale(Vec3::new(5.8, 1.6, 8.2) * sc),
            ));
            for (i, oz) in [-2.2_f32, 0.2, 2.6].into_iter().enumerate() {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cyl.clone()),
                    MeshMaterial3d(if i == 1 { a.armor_gold.clone() } else { a.armor_silver.clone() }),
                    Transform::from_xyz(p.x, p.y + 4.2 * sc, p.z + oz * sc).with_scale(Vec3::new(2.2, 5.6, 2.2) * sc),
                ));
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.led_amber_mat.clone()),
                    Transform::from_xyz(p.x, p.y + 5.8 * sc, p.z + oz * sc).with_scale(Vec3::new(2.3, 0.28, 2.3) * sc),
                ));
            }
        }
        SceneryKind::MechaDock => {
            // Heavy shipyard frame holding a towering docked crimson/gold mecha silhouette!
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(p.x, p.y + 1.2 * sc, p.z).with_scale(Vec3::new(6.8, 2.4, 6.8) * sc),
            ));
            for side in [-2.8_f32, 2.8] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.armor_silver.clone()),
                    Transform::from_xyz(p.x + side * sc, p.y + 6.4 * sc, p.z).with_scale(Vec3::new(0.6, 10.6, 0.6) * sc),
                ));
            }
            // Grounded mecha legs connecting torso firmly to dock plinth
            for lside in [-1.0_f32, 1.0] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.bevel.clone()),
                    MeshMaterial3d(a.armor_dark.clone()),
                    Transform::from_xyz(p.x + lside * 1.0 * sc, p.y + 3.0 * sc, p.z).with_rotation(rot).with_scale(Vec3::new(1.2, 2.0, 1.8) * sc),
                ));
            }
            // Docked giant mecha torso + head + visor
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.boss_crimson.clone()),
                Transform::from_xyz(p.x, p.y + 6.2 * sc, p.z).with_rotation(rot).with_scale(Vec3::new(3.6, 5.2, 2.6) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_gold.clone()),
                Transform::from_xyz(p.x, p.y + 9.4 * sc, p.z).with_rotation(rot).with_scale(Vec3::new(1.8, 1.4, 1.6) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.visor_cyan.clone()),
                Transform::from_xyz(p.x, p.y + 9.5 * sc, p.z + 0.86 * sc).with_rotation(rot).with_scale(Vec3::new(1.2, 0.34, 0.14) * sc),
            ));
        }
        SceneryKind::BuoyBeacon => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.boss_crimson.clone()),
                Transform::from_xyz(p.x, p.y + 1.2 * sc, p.z).with_scale(Vec3::new(1.3, 2.4, 1.3) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.armor_silver.clone()),
                Transform::from_xyz(p.x, p.y + 3.0 * sc, p.z).with_scale(Vec3::new(0.85, 1.4, 0.85) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.led_amber_mat.clone()),
                Transform::from_xyz(p.x, p.y + 4.1 * sc, p.z).with_scale(Vec3::splat(0.72 * sc)),
            ));
        }
        SceneryKind::PatrolGunship => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.jet_hull_mat.clone()),
                Transform::from_xyz(p.x, p.y, p.z).with_rotation(rot).with_scale(Vec3::new(1.6, 0.8, 3.8) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.jet_accent_mat.clone()),
                Transform::from_xyz(p.x, p.y, p.z + 0.2 * sc).with_rotation(rot).with_scale(Vec3::new(4.8, 0.22, 1.4) * sc),
            ));
            for side in [-1.8_f32, 1.8] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(a.visor_cyan.clone()),
                    Transform::from_xyz(p.x + side * sc, p.y - 0.1 * sc, p.z + 1.2 * sc).with_scale(Vec3::splat(0.45 * sc)),
                ));
            }
        }
        SceneryKind::CoastalIsland => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.curb_mat.clone()),
                Transform::from_xyz(p.x, p.y + 1.2 * sc, p.z).with_rotation(rot).with_scale(Vec3::new(6.8, 2.4, 6.2) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.emerald_glow.clone()),
                Transform::from_xyz(p.x, p.y + 2.6 * sc, p.z).with_rotation(rot).with_scale(Vec3::new(5.4, 0.7, 4.8) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.armor_silver.clone()),
                Transform::from_xyz(p.x, p.y + 5.2 * sc, p.z).with_scale(Vec3::new(0.8, 4.4, 0.8) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.led_amber_mat.clone()),
                Transform::from_xyz(p.x, p.y + 7.6 * sc, p.z).with_scale(Vec3::splat(0.72 * sc)),
            ));
        }
        SceneryKind::CloudBank => {
            for (ox, oy, s) in [(-1.8_f32, 0.0_f32, 2.4_f32), (0.2, 0.8, 3.2), (2.2, -0.2, 2.2)] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(a.pylon_glow_mat.clone()),
                    Transform::from_xyz(p.x + ox * sc, p.y + oy * sc, p.z).with_scale(Vec3::new(s * 1.4, s * 0.65, s) * sc),
                ));
            }
        }
    }
}

fn spawn_road_barrier(commands: &mut Commands, a: &GatefrontAssets, b: &RoadBarrier) {
    let by = bridge_y(b.z);
    let pitch = bridge_slope_pitch(b.z);
    let w = b.half_w * 2.0;
    let body_mat = if b.flash > 0.0 {
        a.enemy_flash.clone()
    } else {
        a.armor_dark.clone()
    };
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(body_mat),
        Transform::from_xyz(b.x, by + 0.56, b.z)
            .with_rotation(Quat::from_rotation_x(pitch))
            .with_scale(Vec3::new(w, 1.05, 0.72)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.hazard_mat.clone()),
        Transform::from_xyz(b.x, by + 1.06, b.z)
            .with_rotation(Quat::from_rotation_x(pitch))
            .with_scale(Vec3::new(w + 0.08, 0.30, 0.80)),
    ));
    for side in [-1.0_f32, 1.0] {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(a.rail_laser_mat.clone()),
            Transform::from_xyz(b.x + side * (b.half_w - 0.12), by + 1.32, b.z)
                .with_scale(Vec3::splat(0.24)),
        ));
    }
}

fn spawn_summon(commands: &mut Commands, a: &GatefrontAssets, s: &BattlefieldSummon, time: f32) {
    let by = bridge_y(s.z);
    match s.kind {
        SummonKind::MechBeast => {
            let bob = (time * 12.0 + s.x).sin().abs() * 0.08;
            // Ground shadow
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.plane.clone()),
                MeshMaterial3d(a.shadow_disc_mat.clone()),
                Transform::from_xyz(s.x, by + 0.03, s.z).with_scale(Vec3::new(1.5, 1.0, 1.9)),
            ));
            // Sleek cobalt/gold assault beast body
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_blue.clone()),
                Transform::from_xyz(s.x, by + 0.72 + bob, s.z).with_scale(Vec3::new(0.86, 0.62, 1.48)),
            ));
            // Gold armored head + glowing cyan visor
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_gold.clone()),
                Transform::from_xyz(s.x, by + 0.92 + bob, s.z - 0.84).with_scale(Vec3::new(0.68, 0.48, 0.64)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.visor_cyan.clone()),
                Transform::from_xyz(s.x, by + 0.96 + bob, s.z - 1.18).with_scale(Vec3::new(0.50, 0.14, 0.08)),
            ));
            // Dorsal plasma blade spine
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.bolt_cyan.clone()),
                Transform::from_xyz(s.x, by + 1.14 + bob, s.z + 0.10).with_scale(Vec3::new(0.18, 0.24, 1.10)),
            ));
            // 4 animated stride legs
            let st = (time * 14.0).sin() * 0.22;
            for (lx, lz, sg) in [(-0.42_f32, -0.48_f32, 1.0_f32), (0.42, -0.48, -1.0), (-0.42, 0.48, -1.0), (0.42, 0.48, 1.0)] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.armor_dark.clone()),
                    Transform::from_xyz(s.x + lx, by + 0.34, s.z + lz + st * sg).with_scale(Vec3::new(0.22, 0.64, 0.26)),
                ));
            }
        }
        SummonKind::Gunship => {
            let hy = by + 4.15 + (time * 5.2 + s.x).sin() * 0.18;
            let roll = (-s.vx * 0.06).clamp(-0.22, 0.22);
            // Fuselage
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.jet_hull_mat.clone()),
                Transform::from_xyz(s.x, hy, s.z)
                    .with_rotation(Quat::from_rotation_z(roll))
                    .with_scale(Vec3::new(1.10, 0.62, 2.35)),
            ));
            // Gold canopy + wing crossbeam
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_gold.clone()),
                Transform::from_xyz(s.x, hy + 0.05, s.z + 0.10)
                    .with_rotation(Quat::from_rotation_z(roll))
                    .with_scale(Vec3::new(3.15, 0.16, 0.68)),
            ));
            // Twin spinning rotor discs + glowing cyan thruster pods
            for side in [-1.45_f32, 1.45] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cyl.clone()),
                    MeshMaterial3d(a.visor_cyan.clone()),
                    Transform::from_xyz(s.x + side, hy + 0.18, s.z + 0.05)
                        .with_scale(Vec3::new(1.05, 0.06, 1.05)),
                ));
            }
        }
    }
}

fn spawn_dynamic_entities(
    commands: &mut Commands,
    a: &GatefrontAssets,
    gf: &GatefrontGame,
    boss_mood: bool,
) {
    // Dynamic streaming roadside, overhead & sky scenery props
    for prop in &gf.scenery {
        spawn_scenery_prop(commands, a, prop);
    }
    // Tactical destructible/grazeable road barriers
    for br in &gf.barriers {
        spawn_road_barrier(commands, a, br);
    }
    // Autonomous battlefield summons (MechBeast & Gunship)
    for sum in &gf.summons {
        spawn_summon(commands, a, sum, gf.run_time);
    }
    let bank = (-gf.squad_vx * 0.025).clamp(-0.16, 0.16);
    let visible_troopers = (gf.squad_count as usize).clamp(1, 13);
    let slots: &[(f32, f32)] = &[
        (0.0, 0.0),
        (-1.15, 0.85),
        (1.15, 0.85),
        (-2.15, 1.45),
        (2.15, 1.45),
        (-0.62, 1.65),
        (0.62, 1.65),
        (-1.75, 2.25),
        (1.75, 2.25),
        (-2.85, 2.25),
        (2.85, 2.25),
        (-1.10, 2.95),
        (1.10, 2.95),
    ];
    let soldier_wep = match gf.army_rank {
        0..=1 => GatefrontWeapon::FalconRifle,
        2..=3 => GatefrontWeapon::StarRingLaser,
        4..=5 => GatefrontWeapon::Railgun,
        _ => GatefrontWeapon::GlacierBeam,
    };
    for (idx, &(ox, oz)) in slots.iter().take(visible_troopers).enumerate() {
        let is_leader = idx == 0;
        let sc = if is_leader { 1.02 } else { 0.78 };
        let tx = gf.squad_x + ox;
        let tz = SQUAD_Z + oz;
        let ty = bridge_y(tz);
        let bob = (gf.run_time * 8.5 + idx as f32 * 0.7).sin().abs() * 0.06;
        spawn_trooper(
            commands,
            a,
            Vec3::new(tx, ty + bob, tz),
            sc,
            bank,
            is_leader && gf.muzzle_flash > 0.2,
            is_leader && !boss_mood,
            is_leader,
            if is_leader { gf.active_weapon } else { soldier_wep },
            if is_leader { gf.gun_visual_tier() } else { 0 },
            if is_leader { &gf.fused_modules } else { &[] },
            gf.run_time + idx as f32 * 0.55,
            if is_leader { gf.recoil_kick } else { 0.0 },
        );
    }

    // Orbiting spherical blue-gold Shield Wingman Drones
    for i in 0..gf.wingman_drones.min(4) as usize {
        let side = if i % 2 == 0 { -1.0_f32 } else { 1.0 };
        let rank = (i / 2) as f32;
        let dx = gf.squad_x + side * (2.25 + rank * 0.70);
        let dz = SQUAD_Z + 0.35 + rank * 0.55;
        let dy = bridge_y(dz) + 1.72 + (gf.run_time * 4.5 + i as f32).sin() * 0.12;
        spawn_wingman_drone(commands, a, Vec3::new(dx, dy, dz));
    }

    // Dual Holographic Gates (floor light-spill in 3D, crisp vector HUD panel projected on top)
    for g in &gf.gates {
        spawn_gate_pair(commands, a, g, gf.squad_x);
    }

    // 5 Enemy Types riding the curved bridge (HeavyMech shield hides below 50% HP!)
    for e in &gf.enemies {
        spawn_enemy(
            commands,
            a,
            Vec3::new(e.x, bridge_y(e.z), e.z),
            e.kind,
            e.flash_timer > 0.0,
            e.kind == EnemyKind::HeavyMech && e.hp > e.max_hp * 0.5,
            gf.run_time,
        );
    }

    // Enemy plasma orbs fired by Drone interceptors
    for o in &gf.enemy_orbs {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(a.enemy_orb_mat.clone()),
            Transform::from_xyz(o.x, bridge_y(o.z) + 1.05, o.z).with_scale(Vec3::splat(0.46)),
        ));
    }

    // Airstrike Fighter Jets flying overhead with swept wings & contrails
    for j in &gf.jets {
        spawn_fighter_jet(commands, a, Vec3::new(j.x, 7.65, j.z));
    }

    // Red Ground Artillery Warning Rings on bridge surface
    for h in &gf.hazards {
        let pulse = 1.0 + (gf.run_time * 10.0).sin() * 0.05;
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.ring_flat.clone()),
            MeshMaterial3d(a.hazard_ring_mat.clone()),
            Transform::from_xyz(h.x, bridge_y(h.z) + 0.06, h.z)
                .with_rotation(Quat::from_rotation_x(-PI * 0.5 + bridge_slope_pitch(h.z)))
                .with_scale(Vec3::splat(h.radius * pulse)),
        ));
    }

    // 3 Boss Variants + dynamic 3-lane red laser telegraph / beam rail
    if let Some(boss) = gf.boss.as_ref() {
        let lane_x = boss.laser_lane as f32 * 2.35;
        let firing = boss.laser_phase == BossLaserPhase::Firing;
        for &z in &[1.5_f32, -4.5, -10.5] {
            let y = bridge_y(z) + 0.045;
            let p = bridge_slope_pitch(z);
            for side in [-1.0_f32, 1.0] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(if firing { a.rail_laser_mat.clone() } else { a.enemy_orb_mat.clone() }),
                    Transform::from_xyz(lane_x + side * 1.05, y, z)
                        .with_rotation(Quat::from_rotation_x(p))
                        .with_scale(Vec3::new(if firing { 0.20 } else { 0.14 }, 0.05, 6.2)),
                ));
            }
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.plane.clone()),
                MeshMaterial3d(a.lane_glow_red.clone()),
                Transform::from_xyz(lane_x, y - 0.015, z)
                    .with_rotation(Quat::from_rotation_x(p))
                    .with_scale(Vec3::new(if firing { 2.2 } else { 2.0 }, 1.0, 6.2)),
            ));
        }
        spawn_boss(commands, a, boss);
    }

    // Hit sparks, brass shell casings & destroyed Boss turret smoke puffs
    for sp in &gf.sparks {
        let mat = match sp.kind {
            SparkKind::Gold => a.spark_gold_mat.clone(),
            SparkKind::Red => a.spark_red_mat.clone(),
            SparkKind::Cyan => a.spark_cyan_mat.clone(),
            SparkKind::Brass => a.spark_brass_mat.clone(),
            SparkKind::Smoke => a.smoke_mat.clone(),
        };
        let sz = sp.size * (0.55 + 0.45 * (sp.life / sp.max_life.max(0.01)).clamp(0.0, 1.0));
        let sc = if sp.kind == SparkKind::Brass {
            Vec3::new(0.08, 0.08, 0.20)
        } else {
            Vec3::splat(sz)
        };
        commands.spawn((
            GatefrontDyn,
            Mesh3d(if sp.kind == SparkKind::Smoke { a.sphere.clone() } else { a.cube.clone() }),
            MeshMaterial3d(mat),
            Transform::from_xyz(sp.x, bridge_y(sp.z) + sp.y, sp.z).with_scale(sc),
        ));
    }

    // Wingman drone homing lasers & ChainArc lightning bolts
    for arc in &gf.arcs {
        let p0 = Vec3::new(arc.x1, bridge_y(arc.z1) + 1.45, arc.z1);
        let p1 = Vec3::new(arc.x2, bridge_y(arc.z2) + 1.15, arc.z2);
        let v = p1 - p0;
        let len = v.length().max(0.05);
        let mid = (p0 + p1) * 0.5;
        let rot = Quat::from_rotation_arc(Vec3::Y, v / len);
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cyl.clone()),
            MeshMaterial3d(a.bolt_cyan.clone()),
            Transform::from_translation(mid)
                .with_rotation(rot)
                .with_scale(Vec3::new(0.11, len, 0.11)),
        ));
    }

    // Distinct 3D projectiles following weapon & elemental ammo style
    for b in &gf.bullets {
        let yaw = (-b.vx / b.vz.abs().max(1.0)).atan();
        let (mat, rad, len, is_orb) = match b.style {
            BulletStyle::Rail => (a.visor_cyan.clone(), 0.14, 4.4, false),
            BulletStyle::Glacier => (a.bolt_cyan.clone(), 0.16, 4.2, false),
            BulletStyle::Nova | BulletStyle::Fire => (a.boss_cannon_glow.clone(), 0.30, 0.34, true),
            BulletStyle::Prism => (a.enemy_orb_mat.clone(), 0.12, 2.8, false),
            BulletStyle::Seeker => (a.spark_gold_mat.clone(), 0.16, 2.5, false),
            BulletStyle::Arc => (a.bolt_gold.clone(), 0.13, 2.4, false),
            BulletStyle::Shotgun => (a.spark_cyan_mat.clone(), 0.14, 1.5, false),
            BulletStyle::Gatling => (a.bolt_gold.clone(), 0.10, 2.0, false),
            BulletStyle::Ice => (a.bolt_cyan.clone(), 0.15, 2.3, false),
            BulletStyle::Falcon => (if b.is_arc { a.bolt_gold.clone() } else { a.bolt_cyan.clone() }, 0.11, 2.1, false),
        };
        let by = if boss_mood {
            bridge_y(b.z) + 1.35 + ((-b.z).max(0.0) / 14.0) * 1.4
        } else {
            bridge_y(b.z) + b.y
        };
        if is_orb {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(b.x, by, b.z).with_scale(Vec3::new(rad, rad, len)),
            ));
        } else {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(b.x, by, b.z)
                    .with_rotation(Quat::from_euler(EulerRot::YXZ, yaw, PI * 0.5, 0.0))
                    .with_scale(Vec3::new(rad, len, rad)),
            ));
        }
    }

    // Expanding 3D Shockwave Rings (gate pass, explosion, AOE blast, EMP shield burst)
    for sw in &gf.shockwaves {
        let t = (1.0 - sw.life / sw.max_life.max(0.01)).clamp(0.0, 1.0);
        let sc = sw.radius * (0.4 + t * 1.1);
        let mat = match sw.color {
            ShockwaveTone::Gold => a.explosion_ring_mat.clone(),
            ShockwaveTone::Cyan => a.visor_cyan.clone(),
            ShockwaveTone::Green => a.explosion_green_mat.clone(),
            ShockwaveTone::Orange => a.boss_cannon_glow.clone(),
        };
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.ring_flat.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(sw.x, bridge_y(sw.z) + sw.y, sw.z)
                .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                .with_scale(Vec3::splat(sc)),
        ));
    }

    // Layered Explosions & Crisp Expanding Shockwave Rings
    for fx in &gf.explosions {
        let t = (fx.age / fx.duration.max(0.01)).clamp(0.0, 1.0);
        let r = fx.max_radius * (0.42 + t * 0.62);
        let ey = bridge_y(fx.z) + fx.y;
        let is_green_flip = fx.max_radius < 2.0 && fx.y > 1.5;
        if is_green_flip {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.explosion_green_mat.clone()),
                Transform::from_xyz(fx.x, ey, fx.z).with_scale(Vec3::splat(r * 0.72)),
            ));
        } else {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.muzzle_glow.clone()),
                Transform::from_xyz(fx.x, ey, fx.z).with_scale(Vec3::splat(r * 0.50)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.explosion_core_mat.clone()),
                Transform::from_xyz(fx.x, ey, fx.z).with_scale(Vec3::splat(r * 0.70)),
            ));
            for (ox, oy, oz, sc) in [
                (-0.44, 0.22, 0.10, 0.44),
                (0.46, 0.14, -0.06, 0.46),
                (0.10, -0.22, 0.16, 0.36),
            ] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.sphere.clone()),
                    MeshMaterial3d(a.boss_cannon_glow.clone()),
                    Transform::from_xyz(fx.x + ox * r, ey + oy * r, fx.z + oz * r)
                        .with_scale(Vec3::splat(r * sc)),
                ));
            }
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.ring_flat.clone()),
                MeshMaterial3d(a.explosion_ring_mat.clone()),
                Transform::from_xyz(fx.x, ey, fx.z)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, -PI * 0.42, 0.0, -0.18))
                    .with_scale(Vec3::splat(r * 1.45)),
            ));
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_trooper(
    commands: &mut Commands,
    a: &GatefrontAssets,
    pos: Vec3,
    sc: f32,
    bank: f32,
    muzzle: bool,
    // Pass explicit is_leader so only Captain wears the flowing crimson scarf!
    gold_ring: bool,
    is_leader: bool,
    weapon: GatefrontWeapon,
    gun_tier: u8,
    fused_modules: &[crate::gatefront_game::FusedModule],
    phase: f32,
    recoil: f32,
) {
    let ground_y = bridge_y(pos.z);
    let pitch = bridge_slope_pitch(pos.z);
    let root_rot = Quat::from_rotation_z(bank);
    let stride = (phase * 6.5).sin() * 0.38;
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.plane.clone()),
        MeshMaterial3d(a.shadow_disc_mat.clone()),
        Transform::from_xyz(pos.x + 0.18 * sc, ground_y + 0.025, pos.z + 0.14 * sc)
            .with_rotation(Quat::from_rotation_x(pitch))
            .with_scale(Vec3::new(1.32 * sc, 1.0, 1.38 * sc)),
    ));
    if gold_ring {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.ring_flat.clone()),
            MeshMaterial3d(a.armor_gold.clone()),
            Transform::from_xyz(pos.x, ground_y + 0.048, pos.z)
                .with_rotation(Quat::from_rotation_x(-PI * 0.5 + pitch))
                .with_scale(Vec3::splat(1.12 * sc)),
        ));
    }
    for (idx, side) in [-0.22_f32, 0.22].into_iter().enumerate() {
        let leg_s = if idx == 0 { stride } else { -stride };
        let lrot = Quat::from_rotation_x(leg_s) * root_rot;
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.bevel.clone()),
            MeshMaterial3d(a.armor_blue.clone()),
            Transform::from_xyz(pos.x + side * sc, pos.y + 0.35 * sc, pos.z + leg_s * 0.18 * sc)
                .with_rotation(lrot)
                .with_scale(Vec3::new(0.28, 0.56, 0.31) * sc),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.bevel.clone()),
            MeshMaterial3d(a.armor_dark.clone()),
            Transform::from_xyz(pos.x + side * sc, pos.y + 0.42 * sc, pos.z + leg_s * 0.18 * sc)
                .with_rotation(lrot)
                .with_scale(Vec3::new(0.31, 0.15, 0.34) * sc),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.bevel.clone()),
            MeshMaterial3d(a.armor_gold.clone()),
            Transform::from_xyz(pos.x + side * sc, pos.y + 0.12 * sc, pos.z + leg_s * 0.26 * sc)
                .with_scale(Vec3::new(0.32, 0.21, 0.44) * sc),
        ));
    }
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(a.armor_blue.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.88 * sc, pos.z)
            .with_rotation(root_rot)
            .with_scale(Vec3::new(0.80, 0.69, 0.55) * sc),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(a.armor_gold.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.63 * sc, pos.z)
            .with_scale(Vec3::new(0.84, 0.15, 0.58) * sc),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(a.armor_dark.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.70 * sc, pos.z)
            .with_scale(Vec3::new(0.75, 0.12, 0.52) * sc),
    ));
    for side in [-0.47_f32, 0.47] {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.dome.clone()),
            MeshMaterial3d(a.armor_gold.clone()),
            Transform::from_xyz(pos.x + side * sc, pos.y + 1.00 * sc, pos.z)
                .with_rotation(Quat::from_rotation_z(-side.signum() * 0.22))
                .with_scale(Vec3::new(0.46, 0.42, 0.46) * sc),
        ));
    }
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(a.armor_blue.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.90 * sc, pos.z + 0.36 * sc)
            .with_scale(Vec3::new(0.60, 0.62, 0.32) * sc),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.armor_dark.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.90 * sc, pos.z + 0.49 * sc)
            .with_scale(Vec3::new(0.44, 0.46, 0.10) * sc),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.emerald_glow.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.90 * sc, pos.z + 0.55 * sc)
            .with_scale(Vec3::new(0.10, 0.30, 0.05) * sc),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.emerald_glow.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.90 * sc, pos.z + 0.55 * sc)
            .with_scale(Vec3::new(0.30, 0.10, 0.05) * sc),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.sphere.clone()),
        MeshMaterial3d(a.armor_blue.clone()),
        Transform::from_xyz(pos.x, pos.y + 1.56 * sc, pos.z)
            .with_scale(Vec3::new(0.99, 0.90, 0.95) * sc),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(a.armor_gold.clone()),
        Transform::from_xyz(pos.x, pos.y + 1.96 * sc, pos.z - 0.02 * sc)
            .with_scale(Vec3::new(0.19, 0.18, 0.78) * sc),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(a.armor_gold.clone()),
        Transform::from_xyz(pos.x, pos.y + 1.62 * sc, pos.z + 0.42 * sc)
            .with_scale(Vec3::new(0.22, 0.32, 0.14) * sc),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(a.visor_cyan.clone()),
        Transform::from_xyz(pos.x, pos.y + 1.50 * sc, pos.z - 0.44 * sc)
            .with_scale(Vec3::new(0.64, 0.18, 0.10) * sc),
    ));
    for side in [-1.0_f32, 1.0] {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cyl.clone()),
            MeshMaterial3d(a.armor_silver.clone()),
            Transform::from_xyz(pos.x + side * 0.50 * sc, pos.y + 1.54 * sc, pos.z)
                .with_rotation(Quat::from_rotation_z(PI * 0.5))
                .with_scale(Vec3::new(0.31, 0.18, 0.31) * sc),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cyl.clone()),
            MeshMaterial3d(a.armor_gold.clone()),
            Transform::from_xyz(pos.x + side * 0.59 * sc, pos.y + 1.54 * sc, pos.z)
                .with_rotation(Quat::from_rotation_z(PI * 0.5))
                .with_scale(Vec3::new(0.16, 0.08, 0.16) * sc),
        ));
    }
    // 3D multi-facet origami crimson scarf — Captain ONLY so he leads the squad clearly!
    if is_leader {
        let wv = (phase * 5.6).sin() * 0.07;
        let cp = Vec3::new(pos.x - 0.08 * sc, pos.y + 1.24 * sc, pos.z + 0.28 * sc);
        let cr = Quat::from_euler(EulerRot::XYZ, wv, 0.05, -0.03);
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cape_top.clone()),
            MeshMaterial3d(a.cape_red.clone()),
            Transform::from_translation(cp).with_rotation(cr).with_scale(Vec3::new(1.06, 1.0, 1.0) * sc),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cape_under.clone()),
            MeshMaterial3d(a.boss_crimson.clone()),
            Transform::from_translation(cp).with_rotation(cr).with_scale(Vec3::new(1.06, 1.0, 1.0) * sc),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cape_tail.clone()),
            MeshMaterial3d(a.cape_red.clone()),
            Transform::from_translation(cp)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, -wv * 0.8, 0.10, 0.06))
                .with_scale(Vec3::new(0.96, 0.96, 1.0) * sc),
        ));
    }
    let wx = pos.x + 0.60 * sc;
    let wy = pos.y + 0.94 * sc;
    let wz = pos.z - 0.44 * sc + recoil * sc;
    match weapon {
        GatefrontWeapon::RiftShotgun => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(wx, wy, wz).with_scale(Vec3::new(0.36, 0.30, 1.18) * sc),
            ));
            for bx in [-0.09_f32, 0.09] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cyl.clone()),
                    MeshMaterial3d(a.armor_silver.clone()),
                    Transform::from_xyz(wx + bx * sc, wy + 0.04 * sc, wz - 0.72 * sc)
                        .with_rotation(Quat::from_rotation_x(PI * 0.5))
                        .with_scale(Vec3::new(0.14, 0.52, 0.14) * sc),
                ));
            }
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.visor_cyan.clone()),
                Transform::from_xyz(wx, wy + 0.16 * sc, wz - 0.22 * sc)
                    .with_scale(Vec3::new(0.34, 0.09, 0.62) * sc),
            ));
        }
        GatefrontWeapon::ThunderCannon => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(wx, wy, wz + 0.08 * sc).with_scale(Vec3::new(0.36, 0.36, 1.02) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_gold.clone()),
                Transform::from_xyz(wx, wy + 0.16 * sc, wz + 0.02 * sc)
                    .with_scale(Vec3::new(0.38, 0.12, 0.72) * sc),
            ));
            for k in 0..3 {
                let ang = phase * 18.0 + k as f32 * (PI * 2.0 / 3.0);
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cyl.clone()),
                    MeshMaterial3d(a.armor_silver.clone()),
                    Transform::from_xyz(
                        wx + ang.cos() * 0.11 * sc,
                        wy + ang.sin() * 0.11 * sc,
                        wz - 0.74 * sc,
                    )
                    .with_rotation(Quat::from_rotation_x(PI * 0.5))
                    .with_scale(Vec3::new(0.09, 0.72, 0.09) * sc),
                ));
            }
        }
        GatefrontWeapon::Railgun => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(wx, wy, wz + 0.04 * sc).with_scale(Vec3::new(0.32, 0.30, 1.38) * sc),
            ));
            for bx in [-0.11_f32, 0.11] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.bevel.clone()),
                    MeshMaterial3d(a.armor_silver.clone()),
                    Transform::from_xyz(wx + bx * sc, wy + 0.02 * sc, wz - 0.72 * sc)
                        .with_scale(Vec3::new(0.08, 0.16, 1.15) * sc),
                ));
            }
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.visor_cyan.clone()),
                Transform::from_xyz(wx, wy + 0.02 * sc, wz - 0.65 * sc)
                    .with_scale(Vec3::new(0.10, 0.08, 1.05) * sc),
            ));
        }
        GatefrontWeapon::NovaCannon => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(wx, wy + 0.04 * sc, wz).with_scale(Vec3::new(0.46, 0.42, 1.12) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.boss_cannon_glow.clone()),
                Transform::from_xyz(wx, wy + 0.05 * sc, wz - 0.66 * sc)
                    .with_rotation(Quat::from_rotation_x(PI * 0.5))
                    .with_scale(Vec3::new(0.36, 0.48, 0.36) * sc),
            ));
        }
        GatefrontWeapon::PrismTwin => {
            for bx in [-0.14_f32, 0.14] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.bevel.clone()),
                    MeshMaterial3d(if bx < 0.0 { a.visor_cyan.clone() } else { a.enemy_orb_mat.clone() }),
                    Transform::from_xyz(wx + bx * sc, wy + 0.04 * sc, wz - 0.34 * sc)
                        .with_scale(Vec3::new(0.14, 0.18, 1.12) * sc),
                ));
            }
        }
        GatefrontWeapon::SeekerPulse => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_gold.clone()),
                Transform::from_xyz(wx, wy + 0.04 * sc, wz - 0.10 * sc).with_scale(Vec3::new(0.40, 0.28, 0.96) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.spark_gold_mat.clone()),
                Transform::from_xyz(wx, wy + 0.06 * sc, wz - 0.64 * sc)
                    .with_scale(Vec3::new(0.22, 0.22, 0.22) * sc),
            ));
        }
        GatefrontWeapon::GlacierBeam => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_blue.clone()),
                Transform::from_xyz(wx, wy + 0.02 * sc, wz).with_scale(Vec3::new(0.30, 0.30, 1.32) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.bolt_cyan.clone()),
                Transform::from_xyz(wx, wy + 0.02 * sc, wz - 0.84 * sc)
                    .with_rotation(Quat::from_rotation_x(PI * 0.5))
                    .with_scale(Vec3::new(0.16, 0.78, 0.16) * sc),
            ));
        }
        GatefrontWeapon::StarRingLaser => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_blue.clone()),
                Transform::from_xyz(wx, wy, wz).with_scale(Vec3::new(0.28, 0.30, 1.22) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.visor_cyan.clone()),
                Transform::from_xyz(wx, wy + 0.02 * sc, wz - 0.74 * sc)
                    .with_scale(Vec3::new(0.20, 0.20, 0.24) * sc),
            ));
        }
        GatefrontWeapon::FalconRifle => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(wx, wy, wz).with_scale(Vec3::new(0.28, 0.32, 1.38) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_blue.clone()),
                Transform::from_xyz(wx, wy + 0.11 * sc, wz - 0.06 * sc)
                    .with_scale(Vec3::new(0.30, 0.14, 0.88) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.visor_cyan.clone()),
                Transform::from_xyz(wx, wy + 0.21 * sc, wz + 0.02 * sc)
                    .with_scale(Vec3::new(0.14, 0.08, 0.74) * sc),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.armor_gold.clone()),
                Transform::from_xyz(wx, wy + 0.02 * sc, wz - 0.74 * sc)
                    .with_rotation(Quat::from_rotation_x(PI * 0.5))
                    .with_scale(Vec3::new(0.20, 0.28, 0.20) * sc),
            ));
        }
    }
    // 6-tier visual gun rig evolution extras
    if gun_tier >= 1 {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(if gun_tier >= 3 { a.armor_gold.clone() } else { a.visor_cyan.clone() }),
            Transform::from_xyz(wx, wy + 0.22 * sc, wz - 0.14 * sc)
                .with_scale(Vec3::new(0.20 + gun_tier as f32 * 0.03, 0.06, 0.90) * sc),
        ));
    }
    if gun_tier >= 2 {
        for side in [-1.0_f32, 1.0] {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_silver.clone()),
                Transform::from_xyz(wx + side * 0.24 * sc, wy + 0.04 * sc, wz - 0.24 * sc)
                    .with_scale(Vec3::new(0.08, 0.22, 0.76) * sc),
            ));
        }
    }
    if gun_tier >= 4 {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.ring_flat.clone()),
            MeshMaterial3d(a.muzzle_glow.clone()),
            Transform::from_xyz(wx, wy + 0.02 * sc, wz - 0.96 * sc)
                .with_scale(Vec3::splat(0.32 * sc)),
        ));
    }
    // Fused auxiliary weapon pods on Captain left/right shoulders
    for (mi, _m) in fused_modules.iter().take(3).enumerate() {
        let side = if mi % 2 == 0 { -1.0_f32 } else { 1.0 };
        let px = pos.x + side * (0.76 + (mi / 2) as f32 * 0.24) * sc;
        let py = pos.y + (1.42 + (mi / 2) as f32 * 0.20) * sc;
        let pz = pos.z - 0.20 * sc;
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.bevel.clone()),
            MeshMaterial3d(a.armor_gold.clone()),
            Transform::from_xyz(px, py, pz).with_scale(Vec3::new(0.24, 0.22, 0.72) * sc),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cyl.clone()),
            MeshMaterial3d(a.visor_cyan.clone()),
            Transform::from_xyz(px, py, pz - 0.44 * sc)
                .with_rotation(Quat::from_rotation_x(PI * 0.5))
                .with_scale(Vec3::new(0.09, 0.42, 0.09) * sc),
        ));
    }
    if muzzle {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.sphere.clone()),
            MeshMaterial3d(a.muzzle_glow.clone()),
            Transform::from_xyz(wx, wy + 0.02 * sc, wz - 1.12 * sc)
                .with_scale(Vec3::new(0.42, 0.42, 0.68) * sc),
        ));
    }
}

fn spawn_wingman_drone(commands: &mut Commands, a: &GatefrontAssets, pos: Vec3) {
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(a.armor_gold.clone()),
        Transform::from_xyz(pos.x, pos.y, pos.z).with_scale(Vec3::new(0.88, 0.14, 0.24)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.sphere.clone()),
        MeshMaterial3d(a.armor_blue.clone()),
        Transform::from_xyz(pos.x, pos.y, pos.z).with_scale(Vec3::splat(0.54)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.sphere.clone()),
        MeshMaterial3d(a.visor_cyan.clone()),
        Transform::from_xyz(pos.x, pos.y, pos.z + 0.23).with_scale(Vec3::new(0.24, 0.24, 0.12)),
    ));
}

fn spawn_fighter_jet(commands: &mut Commands, a: &GatefrontAssets, pos: Vec3) {
    let bank_pitch = Quat::from_rotation_x(0.32);
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.jet_wing.clone()),
        MeshMaterial3d(a.jet_hull_mat.clone()),
        Transform::from_xyz(pos.x, pos.y, pos.z)
            .with_rotation(bank_pitch)
            .with_scale(Vec3::new(1.26, 1.0, 1.44)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(a.jet_accent_mat.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.06, pos.z - 0.12)
            .with_rotation(bank_pitch)
            .with_scale(Vec3::new(0.42, 0.36, 3.3)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cone.clone()),
        MeshMaterial3d(a.armor_silver.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.68, pos.z - 2.02)
            .with_rotation(bank_pitch * Quat::from_rotation_x(-PI * 0.5))
            .with_scale(Vec3::new(0.36, 0.85, 0.36)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cone.clone()),
        MeshMaterial3d(a.boss_cannon_glow.clone()),
        Transform::from_xyz(pos.x, pos.y - 0.58, pos.z + 1.88)
            .with_rotation(bank_pitch * Quat::from_rotation_x(PI * 0.5))
            .with_scale(Vec3::new(0.32, 0.95, 0.32)),
    ));
    // Contrail ribbons anchored directly to the jet wingtips trailing backward-outward-upward
    for side in [-1.0_f32, 1.0] {
        let p_tip = Vec3::new(pos.x + side * 2.55, pos.y - 0.30, pos.z + 1.15);
        let p_far = Vec3::new(pos.x + side * 4.95, pos.y + 2.65, pos.z + 4.85);
        let v = p_far - p_tip;
        let len = v.length();
        let mid = (p_tip + p_far) * 0.5;
        let rot = Quat::from_rotation_arc(Vec3::Y, v.normalize_or_zero());
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cyl.clone()),
            MeshMaterial3d(a.contrail_mat.clone()),
            Transform::from_translation(mid)
                .with_rotation(rot)
                .with_scale(Vec3::new(0.065, len, 0.065)),
        ));
    }
}

fn spawn_gate_pair(
    commands: &mut Commands,
    a: &GatefrontAssets,
    g: &crate::gatefront_game::GatePair,
    squad_x: f32,
) {
    let gy = bridge_y(g.z);
    let pitch = bridge_slope_pitch(g.z);
    for (idx, (cx, panel)) in [(-2.65_f32, &g.left), (2.65_f32, &g.right)].into_iter().enumerate() {
        let active_lane = (idx == 0 && squad_x < 0.0) || (idx == 1 && squad_x >= 0.0);
        let spill_mat = if !panel.is_blue() {
            a.gate_spill_red.clone()
        } else if panel.is_weapon_gate() || panel.is_ammo_gate() || panel.is_summon_gate() {
            a.gate_spill_blue.clone()
        } else if matches!(panel.effect, crate::gatefront_game::GateEffect::Multiply(_)) && panel.converted {
            a.gate_spill_blue.clone()
        } else {
            a.gate_spill_green.clone()
        };
        // Floor carpet gate OR forward light-spill for upright tech gate
        if active_lane || g.is_floor {
            let len_z = if g.is_floor { 6.0 } else { 3.8 };
            let z_off = if g.is_floor { 0.45 } else { 1.9 };
            let mat = if g.is_floor && active_lane {
                a.gate_spill_green.clone()
            } else if g.is_floor {
                a.gate_spill_blue.clone()
            } else {
                spill_mat
            };
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.plane.clone()),
                MeshMaterial3d(mat),
                Transform::from_xyz(cx, gy + 0.045, g.z + z_off)
                    .with_rotation(Quat::from_rotation_x(pitch))
                    .with_scale(Vec3::new(4.78, 1.0, len_z)),
            ));
        }
        let edge_mat = if !panel.is_blue() {
            a.rail_laser_mat.clone()
        } else if panel.is_weapon_gate() {
            a.armor_gold.clone()
        } else if panel.is_summon_gate() {
            a.emerald_glow.clone()
        } else if panel.is_ammo_gate() {
            a.led_amber_mat.clone()
        } else if g.is_floor && active_lane {
            a.led_amber_mat.clone()
        } else if g.is_floor {
            a.led_cyan_mat.clone()
        } else if matches!(panel.effect, crate::gatefront_game::GateEffect::Multiply(_)) && panel.converted {
            a.led_cyan_mat.clone()
        } else {
            a.emerald_glow.clone()
        };
        let edge_z = if g.is_floor { g.z + 3.45 } else { g.z };
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cube.clone()),
            MeshMaterial3d(edge_mat),
            Transform::from_xyz(cx, gy + 0.065, edge_z).with_scale(Vec3::new(4.78, 0.075, if g.is_floor { 0.22 } else { 0.14 })),
        ));
    }
}

fn spawn_enemy(
    commands: &mut Commands,
    a: &GatefrontAssets,
    pos: Vec3,
    kind: EnemyKind,
    flashing: bool,
    shielded: bool,
    time: f32,
) {
    let pitch = bridge_slope_pitch(pos.z);
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.plane.clone()),
        MeshMaterial3d(a.shadow_disc_mat.clone()),
        Transform::from_xyz(pos.x, pos.y + 0.03, pos.z)
            .with_rotation(Quat::from_rotation_x(pitch))
            .with_scale(Vec3::new(1.18, 1.0, 1.05)),
    ));
    let fl = if flashing { Some(a.enemy_flash.clone()) } else { None };
    match kind {
        EnemyKind::SupplyBox => {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(fl.unwrap_or_else(|| a.enemy_gold.clone())),
                Transform::from_xyz(pos.x, pos.y + 0.48, pos.z).with_scale(Vec3::new(0.84, 0.68, 0.72)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cube.clone()),
                MeshMaterial3d(a.visor_cyan.clone()),
                Transform::from_xyz(pos.x, pos.y + 0.56, pos.z + 0.37).with_scale(Vec3::new(0.46, 0.16, 0.06)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(pos.x, pos.y + 0.16, pos.z).with_scale(Vec3::new(0.88, 0.16, 0.76)),
            ));
        }
        EnemyKind::Drone => {
            let hy = pos.y + 2.05 + (time * 4.2 + pos.x).sin() * 0.22;
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.jet_wing.clone()),
                MeshMaterial3d(fl.unwrap_or_else(|| a.enemy_metal.clone())),
                Transform::from_xyz(pos.x, hy, pos.z)
                    .with_rotation(Quat::from_rotation_y(PI))
                    .with_scale(Vec3::splat(0.62)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.enemy_orb_mat.clone()),
                Transform::from_xyz(pos.x, hy + 0.04, pos.z + 0.25).with_scale(Vec3::new(0.30, 0.24, 0.34)),
            ));
        }
        EnemyKind::Charger => {
            let wg = (time * 14.0 + pos.x * 2.0).sin().abs() * 0.14;
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(fl.unwrap_or_else(|| a.enemy_orange.clone())),
                Transform::from_xyz(pos.x, pos.y + 0.42 + wg, pos.z)
                    .with_rotation(Quat::from_rotation_x(0.18))
                    .with_scale(Vec3::new(0.56, 0.44, 1.18)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cone.clone()),
                MeshMaterial3d(a.armor_gold.clone()),
                Transform::from_xyz(pos.x, pos.y + 0.52 + wg, pos.z + 0.66)
                    .with_rotation(Quat::from_rotation_x(PI * 0.5))
                    .with_scale(Vec3::new(0.38, 0.44, 0.38)),
            ));
            for s in [-1.0_f32, 1.0] {
                for zo in [-0.34_f32, 0.34] {
                    commands.spawn((
                        GatefrontDyn,
                        Mesh3d(a.cube.clone()),
                        MeshMaterial3d(a.armor_dark.clone()),
                        Transform::from_xyz(pos.x + s * 0.30, pos.y + 0.20, pos.z + zo)
                            .with_rotation(Quat::from_rotation_x((time * 16.0 + zo).sin() * 0.55))
                            .with_scale(Vec3::new(0.12, 0.38, 0.12)),
                    ));
                }
            }
        }
        EnemyKind::HeavyMech => {
            let wg = (time * 6.0 + pos.x * 2.0).sin() * 0.03;
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(fl.unwrap_or_else(|| a.enemy_purple.clone())),
                Transform::from_xyz(pos.x, pos.y + 0.72 + wg, pos.z).with_scale(Vec3::new(1.12, 0.96, 0.84)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.bevel.clone()),
                MeshMaterial3d(a.armor_dark.clone()),
                Transform::from_xyz(pos.x, pos.y + 0.24, pos.z - 0.1).with_scale(Vec3::new(0.96, 0.36, 0.72)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.dome.clone()),
                MeshMaterial3d(a.enemy_purple.clone()),
                Transform::from_xyz(pos.x, pos.y + 1.16 + wg, pos.z).with_scale(Vec3::new(0.80, 0.44, 0.74)),
            ));
            if shielded {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.bevel.clone()),
                    MeshMaterial3d(a.enemy_shield_mat.clone()),
                    Transform::from_xyz(pos.x, pos.y + 0.68 + wg, pos.z + 0.54).with_scale(Vec3::new(1.28, 0.86, 0.10)),
                ));
            }
        }
        EnemyKind::Spider => {
            let wg = (time * 9.0 + pos.x * 3.0).sin() * 0.04;
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.enemy_metal.clone()),
                Transform::from_xyz(pos.x, pos.y + 0.34 + wg, pos.z).with_scale(Vec3::new(0.94, 0.18, 0.80)),
            ));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.dome.clone()),
                MeshMaterial3d(fl.unwrap_or_else(|| a.enemy_red.clone())),
                Transform::from_xyz(pos.x, pos.y + 0.38 + wg, pos.z).with_scale(Vec3::new(1.04, 0.78, 0.90)),
            ));
            for sx in [-0.17_f32, 0.17] {
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cube.clone()),
                    MeshMaterial3d(a.visor_cyan.clone()),
                    Transform::from_xyz(pos.x + sx, pos.y + 0.46 + wg, pos.z + 0.39)
                        .with_scale(Vec3::new(0.19, 0.10, 0.08)),
                ));
            }
            for s in [-1.0_f32, 1.0] {
                for zo in [-0.26_f32, 0.0, 0.26] {
                    let pump = (time * 10.0 + zo * 5.0 + pos.x).sin() * 0.14;
                    commands.spawn((
                        GatefrontDyn,
                        Mesh3d(a.cube.clone()),
                        MeshMaterial3d(a.enemy_metal.clone()),
                        Transform::from_xyz(pos.x + s * 0.52, pos.y + 0.30 + pump * 0.2, pos.z + zo)
                            .with_rotation(Quat::from_rotation_z(-s * 0.85))
                            .with_scale(Vec3::new(0.12, 0.36, 0.12)),
                    ));
                    commands.spawn((
                        GatefrontDyn,
                        Mesh3d(a.cube.clone()),
                        MeshMaterial3d(a.armor_dark.clone()),
                        Transform::from_xyz(pos.x + s * 0.66, pos.y + 0.14, pos.z + zo)
                            .with_rotation(Quat::from_rotation_z(s * 0.22))
                            .with_scale(Vec3::new(0.10, 0.30, 0.10)),
                    ));
                }
            }
        }
    }
}

fn spawn_boss(
    commands: &mut Commands,
    a: &GatefrontAssets,
    boss: &crate::gatefront_game::BossState,
) {
    let (gun_mat, hull_mat, accent_mat, core_mat) = match boss.variant % 3 {
        1 => (a.boss_cobalt.clone(), a.armor_gold.clone(), a.armor_gold.clone(), a.boss_core_cyan.clone()),
        2 => (a.boss_obsidian.clone(), a.boss_crimson.clone(), a.armor_gold.clone(), a.boss_core_ember.clone()),
        _ => (a.boss_gunmetal.clone(), a.boss_crimson.clone(), a.armor_gold.clone(), a.boss_core_cyan.clone()),
    };
    let body_mat = if boss.hit_flash > 0.0 {
        a.enemy_flash.clone()
    } else {
        gun_mat.clone()
    };
    let plate_mat = if boss.hit_flash > 0.0 {
        a.enemy_flash.clone()
    } else {
        hull_mat.clone()
    };
    let z = BOSS_Z;
    let y0 = bridge_y(z);
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.plane.clone()),
        MeshMaterial3d(a.shadow_disc_mat.clone()),
        Transform::from_xyz(0.0, y0 + 0.04, z + 0.6)
            .with_rotation(Quat::from_rotation_x(bridge_slope_pitch(z)))
            .with_scale(Vec3::new(8.8, 1.0, 5.6)),
    ));
    for side in [-2.5_f32, 2.5] {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.bevel.clone()),
            MeshMaterial3d(a.armor_dark.clone()),
            Transform::from_xyz(side, y0 + 0.80, z).with_scale(Vec3::new(1.54, 1.50, 3.70)),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.bevel.clone()),
            MeshMaterial3d(accent_mat.clone()),
            Transform::from_xyz(side, y0 + 1.58, z + 0.3).with_scale(Vec3::new(1.62, 0.26, 2.45)),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.bevel.clone()),
            MeshMaterial3d(body_mat.clone()),
            Transform::from_xyz(side * 0.72, y0 + 2.00, z)
                .with_rotation(Quat::from_rotation_z(side.signum() * 0.42))
                .with_scale(Vec3::new(1.20, 2.08, 1.34)),
        ));
    }
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(body_mat.clone()),
        Transform::from_xyz(0.0, y0 + 3.55, z).with_scale(Vec3::new(4.15, 2.58, 2.58)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(plate_mat.clone()),
        Transform::from_xyz(0.0, y0 + 4.44, z + 0.34).with_scale(Vec3::new(4.65, 0.98, 2.42)),
    ));
    let core_sc = 1.2 + boss.core_pulse.sin() * 0.08;
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cyl.clone()),
        MeshMaterial3d(a.armor_dark.clone()),
        Transform::from_xyz(0.0, y0 + 3.58, z + 1.26)
            .with_rotation(Quat::from_rotation_x(PI * 0.5))
            .with_scale(Vec3::new(1.70, 0.34, 1.70)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.sphere.clone()),
        MeshMaterial3d(core_mat.clone()),
        Transform::from_xyz(0.0, y0 + 3.58, z + 1.34).with_scale(Vec3::new(core_sc, core_sc, 0.72)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.bevel.clone()),
        MeshMaterial3d(body_mat.clone()),
        Transform::from_xyz(0.0, y0 + 5.18, z + 0.20).with_scale(Vec3::new(1.72, 1.10, 1.54)),
    ));
    commands.spawn((
        GatefrontDyn,
        Mesh3d(a.cube.clone()),
        MeshMaterial3d(core_mat),
        Transform::from_xyz(0.0, y0 + 5.20, z + 0.99).with_scale(Vec3::new(1.06, 0.22, 0.12)),
    ));
    for side in [-1.0_f32, 1.0] {
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.bevel.clone()),
            MeshMaterial3d(plate_mat.clone()),
            Transform::from_xyz(side * 3.06, y0 + 3.88, z + 0.40)
                .with_rotation(Quat::from_rotation_z(side * 0.32))
                .with_scale(Vec3::new(1.62, 1.40, 1.54)),
        ));
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.bevel.clone()),
            MeshMaterial3d(body_mat.clone()),
            Transform::from_xyz(side * 3.76, y0 + 2.52, z + 1.12)
                .with_rotation(Quat::from_rotation_x(-0.30))
                .with_scale(Vec3::new(1.34, 1.90, 1.44)),
        ));
    }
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
            a.armor_dark.clone()
        };
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cyl.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(side * 2.05, y0 + 5.88, z - 0.10)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.85, 0.0, -side * 0.18))
                .with_scale(Vec3::new(1.10, 2.52, 1.10)),
        ));
        if alive {
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(a.boss_cannon_glow.clone()),
                Transform::from_xyz(side * 2.28, y0 + 6.58, z + 0.94).with_scale(Vec3::splat(0.76)),
            ));
        }
    }
    // Sleek hex energy shield frame + glowing orange orbiting weak-point cores
    if !boss.shield_broken {
        let hex_r = 4.15_f32;
        let hy = y0 + 3.1;
        let hz = z + 2.25;
        for s in 0..6usize {
            let a0 = s as f32 * (PI / 3.0);
            let a1 = (s + 1) as f32 * (PI / 3.0);
            let p0 = Vec3::new(a0.cos() * hex_r, hy + a0.sin() * hex_r * 0.72, hz);
            let p1 = Vec3::new(a1.cos() * hex_r, hy + a1.sin() * hex_r * 0.72, hz);
            let mid = (p0 + p1) * 0.5;
            let len = p0.distance(p1);
            let rot = Quat::from_rotation_arc(Vec3::Y, (p1 - p0) / len.max(0.01));
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.cyl.clone()),
                MeshMaterial3d(a.bolt_cyan.clone()),
                Transform::from_translation(mid)
                    .with_rotation(rot)
                    .with_scale(Vec3::new(0.09, len, 0.09)),
            ));
        }
        for core in &boss.shield_cores {
            if core.hp <= 0.0 {
                continue;
            }
            let cy = y0 + 2.75;
            let cz = z + 2.42;
            let pulse = 1.0 + (boss.core_pulse * 1.4).sin() * 0.12;
            commands.spawn((
                GatefrontDyn,
                Mesh3d(a.sphere.clone()),
                MeshMaterial3d(if core.flash > 0.0 { a.enemy_flash.clone() } else { a.boss_cannon_glow.clone() }),
                Transform::from_xyz(core.x, cy, cz).with_scale(Vec3::splat(0.76 * pulse)),
            ));
            // Thin glowing outer crosshair diamond framing each orange core
            let r_c = 0.88 * pulse;
            for d in 0..4usize {
                let d0 = d as f32 * (PI * 0.5);
                let d1 = (d + 1) as f32 * (PI * 0.5);
                let p0 = Vec3::new(core.x + d0.cos() * r_c, cy + d0.sin() * r_c, cz + 0.15);
                let p1 = Vec3::new(core.x + d1.cos() * r_c, cy + d1.sin() * r_c, cz + 0.15);
                let mid = (p0 + p1) * 0.5;
                let len = p0.distance(p1);
                let rot = Quat::from_rotation_arc(Vec3::Y, (p1 - p0) / len.max(0.01));
                commands.spawn((
                    GatefrontDyn,
                    Mesh3d(a.cyl.clone()),
                    MeshMaterial3d(a.spark_gold_mat.clone()),
                    Transform::from_translation(mid)
                        .with_rotation(rot)
                        .with_scale(Vec3::new(0.06, len, 0.06)),
                ));
            }
        }
    }
    if boss.laser_phase == BossLaserPhase::Firing {
        let lx = boss.laser_lane as f32 * 2.35;
        commands.spawn((
            GatefrontDyn,
            Mesh3d(a.cyl.clone()),
            MeshMaterial3d(a.rail_laser_mat.clone()),
            Transform::from_xyz(lx, y0 * 0.4 + 1.5, z + 11.5)
                .with_rotation(Quat::from_rotation_x(PI * 0.5))
                .with_scale(Vec3::new(1.25, 22.0, 1.25)),
        ));
    }
}

// =========================================================================
// 1:1 APPROVED v6 COOL STEEL-NAVY TACTICAL HUD (Native Bevy UI)
// =========================================================================

pub(super) fn gatefront_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    gf_assets: Option<&GatefrontAssets>,
    view_w: f32,
    view_h: f32,
) {
    let k = (view_w / DESIGN_W).min(view_h / DESIGN_H).max(0.35);
    let ox = (view_w - DESIGN_W * k) * 0.5;
    let oy = (view_h - DESIGN_H * k) * 0.5;
    let font = art.font.clone();
    let gf = &s.gatefront;

    // Full-bleed cover_hero.webp backdrop MUST be spawned inside root behind HUD via ZIndex(-1)!
    let root = commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .id();

    if gf.screen == GatefrontScreen::Hangar {
        commands.entity(root).with_children(|bg| {
            if let Some(ga) = gf_assets {
                bg.spawn((
                    ZIndex(-10),
                    ImageNode::new(ga.cover_hero.clone()),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                ));
                bg.spawn((
                    ZIndex(-9),
                    ImageNode::new(ga.hangar_scrim.clone()),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                ));
            }
        });
    }

    let stage = commands
        .spawn((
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
    commands.entity(root).add_child(stage);

    commands.entity(stage).with_children(|parent| {
        // Red hurt, cyan extreme-dodge & gold overclock rim overlays + 10 pooled floating popups
        if matches!(gf.screen, GatefrontScreen::Battle | GatefrontScreen::Boss) {
            if let Some(ga) = gf_assets {
                parent.spawn((
                    GfHudOcAura,
                    ImageNode::new(ga.oc_aura.clone()),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    if gf.overdrive_timer > 0.05 { Visibility::Visible } else { Visibility::Hidden },
                ));
            }
            parent.spawn((
                GfHudHurtOverlay,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.94, 0.22, 0.22, 0.0)),
            ));
            parent.spawn((
                GfHudDodgeOverlay,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.22, 0.88, 1.0, 0.0)),
            ));
            for idx in 0..10usize {
                parent.spawn((
                    GfHudPopup(idx),
                    ZIndex(20),
                    Text::new(""),
                    TextFont { font: font.clone(), font_size: 20.0 * k, ..default() },
                    TextColor(GOLD_BRIGHT),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        ..default()
                    },
                    Visibility::Hidden,
                ));
            }
        }

        match gf.screen {
            GatefrontScreen::Hangar => build_home_hud(parent, gf, gf_assets, &font, k),
            GatefrontScreen::Battle => build_battle_hud(parent, gf, gf_assets, &font, k),
            GatefrontScreen::Boss => build_boss_hud(parent, gf, gf_assets, &font, k),
            GatefrontScreen::Cards => build_cards_modal(parent, gf, gf_assets, &font, k),
            GatefrontScreen::Victory => build_result_modal(parent, gf, &font, k, true),
            GatefrontScreen::Defeat => build_result_modal(parent, gf, &font, k, false),
        }

        match gf.modal {
            GatefrontModal::None => {}
            GatefrontModal::Upgrades => build_upgrades_modal(parent, gf, gf_assets, &font, k),
            GatefrontModal::Pause => build_pause_modal(parent, gf, &font, k),
            GatefrontModal::Records => build_records_modal(parent, gf, &font, k),
            GatefrontModal::Settings => build_settings_modal(parent, gf, &font, k),
            GatefrontModal::Help => build_help_modal(parent, &font, k),
            GatefrontModal::Codex => build_codex_modal(parent, &font, k),
            GatefrontModal::Nick => build_nick_modal(parent, gf, &font, k),
        }
    });
}

fn px(v: f32, k: f32) -> Val {
    Val::Px(v * k)
}

fn panel(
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

fn btn_abs(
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

fn txt(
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

fn spawn_scrim(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.016, 0.039, 0.086, 0.72)),
    ));
}

fn spawn_icon(parent: &mut ChildSpawnerCommands, img: Handle<Image>, w: f32, h: f32, k: f32) {
    parent.spawn((
        ImageNode::new(img),
        Node {
            width: px(w, k),
            height: px(h, k),
            ..default()
        },
    ));
}

fn spawn_l_brackets(parent: &mut ChildSpawnerCommands, len: f32, thick: f32, off: f32, col: Color, k: f32) {
    for (is_right, is_bottom) in [(false, false), (true, false), (false, true), (true, true)] {
        let h_node = Node {
            position_type: PositionType::Absolute,
            left: if is_right { Val::Auto } else { px(off, k) },
            right: if is_right { px(off, k) } else { Val::Auto },
            top: if is_bottom { Val::Auto } else { px(off, k) },
            bottom: if is_bottom { px(off, k) } else { Val::Auto },
            width: px(len, k),
            height: px(thick, k),
            ..default()
        };
        let v_node = Node {
            position_type: PositionType::Absolute,
            left: if is_right { Val::Auto } else { px(off, k) },
            right: if is_right { px(off, k) } else { Val::Auto },
            top: if is_bottom { Val::Auto } else { px(off, k) },
            bottom: if is_bottom { px(off, k) } else { Val::Auto },
            width: px(thick, k),
            height: px(len, k),
            ..default()
        };
        parent.spawn((h_node, BackgroundColor(col)));
        parent.spawn((v_node, BackgroundColor(col)));
    }
}

fn spawn_l_brackets_tagged(
    parent: &mut ChildSpawnerCommands,
    len: f32,
    thick: f32,
    off: f32,
    col: Color,
    k: f32,
    slot: usize,
) {
    let corners: &[(bool, bool)] = &[(true, true), (false, true), (true, false), (false, false)];
    for &(is_left, is_top) in corners {
        let mut h_node = Node {
            position_type: PositionType::Absolute,
            width: px(len, k),
            height: px(thick, k),
            ..default()
        };
        let mut v_node = Node {
            position_type: PositionType::Absolute,
            width: px(thick, k),
            height: px(len, k),
            ..default()
        };
        if is_left {
            h_node.left = px(off, k);
            v_node.left = px(off, k);
        } else {
            h_node.right = px(off, k);
            v_node.right = px(off, k);
        }
        if is_top {
            h_node.top = px(off, k);
            v_node.top = px(off, k);
        } else {
            h_node.bottom = px(off, k);
            v_node.bottom = px(off, k);
        }
        parent.spawn((GfHudGateUprightOnly(slot), h_node, BackgroundColor(col)));
        parent.spawn((GfHudGateUprightOnly(slot), v_node, BackgroundColor(col)));
    }
}

fn card_icon_for(card: GatefrontCard, ga: &GatefrontAssets) -> Handle<Image> {
    match card {
        GatefrontCard::SplitSpread | GatefrontCard::WepShotgun => ga.ico_card_fan.clone(),
        GatefrontCard::ChainArc | GatefrontCard::WepArc | GatefrontCard::LethalCrit => ga.ico_card_bolt.clone(),
        GatefrontCard::WingmanPair | GatefrontCard::MagnetPull => ga.ico_card_drones.clone(),
        GatefrontCard::OverclockCore | GatefrontCard::CrimsonOverdrive | GatefrontCard::BlastAmmo => ga.ico_card_mag.clone(),
        GatefrontCard::PiercingRay | GatefrontCard::WepVulcan | GatefrontCard::StarRailgun => ga.ico_card_pierce.clone(),
        GatefrontCard::HeavyArmor | GatefrontCard::ShieldBurst => ga.ico_card_shield.clone(),
        GatefrontCard::OrbitalPayload | GatefrontCard::RapidReload => ga.ico_card_air.clone(),
        GatefrontCard::EmergencyRepair => ga.ico_upg_hp.clone(),
    }
}

fn upgrade_icon_for(kind: UpgradeKind, ga: &GatefrontAssets) -> Handle<Image> {
    match kind {
        UpgradeKind::Ammo => ga.ico_upg_ammo.clone(),
        UpgradeKind::Hp => ga.ico_upg_hp.clone(),
        UpgradeKind::Fire => ga.ico_upg_atk.clone(),
        UpgradeKind::Armor => ga.ico_upg_arm.clone(),
        UpgradeKind::Airstrike => ga.ico_upg_air.clone(),
    }
}

fn build_home_hud(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    ga: Option<&GatefrontAssets>,
    font: &Handle<Font>,
    k: f32,
) {
    // Top-left clickable Commander profile card (opens preset callsign picker) + Back to Library
    let prof = btn_abs(
        parent,
        (26.0, 18.0, 228.0, 56.0),
        GatefrontAction::OpenModal(GatefrontModal::Nick),
        NAVY_GLASS,
        STEEL_BORDER,
        12.0,
        1.5,
        k,
    );
    parent.commands().entity(prof).with_children(|p| {
        p.spawn(Node {
            width: Val::Percent(100.0),
            padding: UiRect::horizontal(px(10.0, k)),
            column_gap: px(10.0, k),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            if let Some(a) = ga {
                row.spawn((
                    Node {
                        width: px(40.0, k),
                        height: px(40.0, k),
                        border: UiRect::all(px(1.5, k)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BorderColor(CYAN),
                    BorderRadius::all(px(8.0, k)),
                ))
                .with_children(|av| spawn_icon(av, a.ico_avatar.clone(), 38.0, 38.0, k));
            }
            row.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(2.0, k),
                ..default()
            })
            .with_children(|col| {
                txt(col, gf.save.display_nick(), 14.0, WHITE_SOFT, font, k);
                col.spawn(Node { column_gap: px(4.0, k), align_items: AlignItems::Center, ..default() })
                    .with_children(|sr| {
                        if let Some(a) = ga {
                            spawn_icon(sr, a.ico_star.clone(), 14.0, 14.0, k);
                        }
                        txt(sr, format!("{} 积分", format_comma(gf.save.merits)), 13.0, GOLD_BRIGHT, font, k);
                    });
            });
        });
    });

    let back = btn_abs(
        parent,
        (266.0, 22.0, 114.0, 46.0),
        GatefrontAction::BackToLibrary,
        NAVY_GLASS,
        STEEL_BORDER,
        10.0,
        1.5,
        k,
    );
    parent.commands().entity(back).with_children(|b| {
        txt(b, "← 游戏库", 14.0, CYAN_SOFT, font, k);
    });

    // Top-right action buttons: Help, Mute, Settings with crisp vector icons
    let help = btn_abs(
        parent,
        (1272.0, 18.0, 96.0, 46.0),
        GatefrontAction::OpenModal(GatefrontModal::Help),
        NAVY_GLASS,
        STEEL_BORDER,
        10.0,
        1.5,
        k,
    );
    parent.commands().entity(help).with_children(|b| {
        b.spawn(Node { column_gap: px(6.0, k), align_items: AlignItems::Center, ..default() })
            .with_children(|r| {
                if let Some(a) = ga {
                    spawn_icon(r, a.ico_book.clone(), 20.0, 20.0, k);
                }
                txt(r, "玩法", 14.0, WHITE_SOFT, font, k);
            });
    });
    let sfx_btn = btn_abs(
        parent,
        (1378.0, 18.0, 74.0, 46.0),
        GatefrontAction::ToggleSfx,
        NAVY_GLASS,
        if gf.save.sfx_enabled { STEEL_BORDER } else { CRIMSON },
        10.0,
        1.5,
        k,
    );
    parent.commands().entity(sfx_btn).with_children(|b| {
        if let Some(a) = ga {
            let ic = if gf.save.sfx_enabled { a.ico_sound_on.clone() } else { a.ico_sound_off.clone() };
            spawn_icon(b, ic, 24.0, 24.0, k);
        } else {
            txt(b, if gf.save.sfx_enabled { "音开" } else { "静音" }, 13.0, WHITE_SOFT, font, k);
        }
    });
    let set_btn = btn_abs(
        parent,
        (1462.0, 18.0, 80.0, 46.0),
        GatefrontAction::OpenModal(GatefrontModal::Settings),
        NAVY_GLASS,
        STEEL_BORDER,
        10.0,
        1.5,
        k,
    );
    parent.commands().entity(set_btn).with_children(|b| {
        if let Some(a) = ga {
            spawn_icon(b, a.ico_gear.clone(), 24.0, 24.0, k);
        } else {
            txt(b, "设置", 14.0, WHITE_SOFT, font, k);
        }
    });

    // Left hero column: Logo with crisp dark drop-shadow + Mode Selector + CTA + Records/Upgrades
    let eyebrow = panel(parent, (132.0, 146.0, 296.0, 28.0), Color::NONE, Color::NONE, 0.0, 0.0, k);
    parent.commands().entity(eyebrow).with_children(|e| {
        txt(e, "——  GATEFRONT  ——", 16.0, WHITE_SOFT, font, k);
    });

    // Crisp multi-offset dark stroke shadow around 「枪火军团」
    for &(dx, dy) in &[(-2.5_f32, 3.0_f32), (2.5, 3.0), (0.0, 6.0), (4.0, 6.0)] {
        let title_sh = panel(parent, (44.0 + dx, 174.0 + dy, 472.0, 118.0), Color::NONE, Color::NONE, 0.0, 0.0, k);
        parent.commands().entity(title_sh).with_children(|t| {
            t.spawn(Node { column_gap: px(4.0, k), align_items: AlignItems::Baseline, ..default() })
                .with_children(|row| {
                    txt(row, "枪火", 94.0, Color::srgba(0.03, 0.08, 0.19, 0.92), font, k);
                    txt(row, "军团", 94.0, Color::srgba(0.22, 0.08, 0.01, 0.92), font, k);
                });
        });
    }
    let title_box = panel(parent, (44.0, 174.0, 472.0, 118.0), Color::NONE, Color::NONE, 0.0, 0.0, k);
    parent.commands().entity(title_box).with_children(|t| {
        t.spawn(Node {
            column_gap: px(4.0, k),
            align_items: AlignItems::Baseline,
            ..default()
        })
        .with_children(|row| {
            txt(row, "枪火", 94.0, Color::srgb(0.76, 0.92, 1.0), font, k);
            txt(row, "军团", 94.0, GOLD_BRIGHT, font, k);
        });
    });

    let badge = panel(
        parent,
        (166.0, 298.0, 228.0, 30.0),
        Color::srgba(0.04, 0.09, 0.18, 0.85),
        STEEL_BORDER,
        15.0,
        1.0,
        k,
    );
    parent.commands().entity(badge).with_children(|b| {
        txt(b, "原生 Rust 3D · 离线版", 13.0, CYAN_SOFT, font, k);
    });

    // Clean single endless mode cap matching v6 Home layout
    let mode_cap = panel(
        parent,
        (182.0, 356.0, 196.0, 30.0),
        Color::srgba(0.05, 0.12, 0.23, 0.96),
        STEEL_BORDER,
        6.0,
        1.5,
        k,
    );
    parent.commands().entity(mode_cap).with_children(|b| {
        txt(b, "无尽战线 · 单人出发", 13.0, WHITE_SOFT, font, k);
    });

    // Big Gold Start Button
    let start = btn_abs(
        parent,
        (60.0, 384.0, 440.0, 72.0),
        GatefrontAction::StartRun,
        GOLD_BTN,
        GOLD_BRIGHT,
        10.0,
        2.5,
        k,
    );
    parent.commands().entity(start).with_children(|b| {
        txt(b, "开始游戏 »", 30.0, GOLD_INK, font, k);
    });

    let mut sub_y = 472.0;
    if let Some(snap) = gf.save.paused_run.as_ref() {
        let resume = btn_abs(
            parent,
            (60.0, 466.0, 440.0, 40.0),
            GatefrontAction::ResumeRun,
            NAVY_ROW,
            CYAN,
            8.0,
            1.8,
            k,
        );
        parent.commands().entity(resume).with_children(|b| {
            txt(
                b,
                format!(
                    "继续上次战局（{} m · {} 分）",
                    snap.dist_traveled.round() as u32,
                    format_comma(snap.score)
                ),
                14.0,
                CYAN_BRIGHT,
                font,
                k,
            );
        });
        sub_y = 518.0;
    }

    // Sub-buttons: Records & Base Upgrades
    let rec = btn_abs(
        parent,
        (60.0, sub_y, 212.0, 54.0),
        GatefrontAction::OpenModal(GatefrontModal::Records),
        NAVY_ROW,
        STEEL_BORDER,
        10.0,
        1.5,
        k,
    );
    parent.commands().entity(rec).with_children(|b| {
        b.spawn(Node { column_gap: px(8.0, k), align_items: AlignItems::Center, ..default() })
            .with_children(|r| {
                if let Some(a) = ga {
                    spawn_icon(r, a.ico_rifle.clone(), 34.0, 18.0, k);
                }
                txt(r, "战斗记录", 16.0, WHITE_SOFT, font, k);
            });
    });
    let upg = btn_abs(
        parent,
        (288.0, sub_y, 212.0, 54.0),
        GatefrontAction::OpenModal(GatefrontModal::Upgrades),
        NAVY_ROW,
        CYAN,
        10.0,
        2.0,
        k,
    );
    parent.commands().entity(upg).with_children(|b| {
        b.spawn(Node { column_gap: px(8.0, k), align_items: AlignItems::Center, ..default() })
            .with_children(|r| {
                if let Some(a) = ga {
                    spawn_icon(r, a.ico_cores.clone(), 22.0, 22.0, k);
                }
                txt(r, "基地强化", 16.0, CYAN_BRIGHT, font, k);
            });
    });

    let hint = panel(parent, (60.0, sub_y + 68.0, 440.0, 30.0), Color::NONE, Color::NONE, 0.0, 0.0, k);
    parent.commands().entity(hint).with_children(|h| {
        txt(h, "↔ 左右拖动或 A / D 横移 · 自动射击", 13.0, WHITE_SOFT, font, k);
    });

    // Right tall vertical TOP 10 leaderboard card
    let ranks = gf.merged_leaderboard();
    let card = panel(parent, (1216.0, 78.0, 326.0, 620.0), NAVY_GLASS, STEEL_BORDER, 12.0, 1.8, k);
    parent.commands().entity(card).with_children(|c| {
        c.spawn(Node {
            flex_direction: FlexDirection::Column,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        })
        .with_children(|col| {
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: px(50.0, k),
                    padding: UiRect::horizontal(px(16.0, k)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    border: UiRect::bottom(px(1.5, k)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.08, 0.16, 0.28, 0.80)),
                BorderColor(CYAN),
            ))
            .with_children(|hdr| {
                hdr.spawn(Node { column_gap: px(7.0, k), align_items: AlignItems::Center, ..default() })
                    .with_children(|hr| {
                        if let Some(a) = ga {
                            spawn_icon(hr, a.ico_trophy.clone(), 22.0, 22.0, k);
                        }
                        txt(hr, "排行榜", 17.0, WHITE_SOFT, font, k);
                    });
                hdr.spawn((
                    Node {
                        padding: UiRect::axes(px(10.0, k), px(3.0, k)),
                        ..default()
                    },
                    BackgroundColor(GOLD),
                    BorderRadius::all(px(4.0, k)),
                ))
                .with_children(|tag| txt(tag, "TOP 10", 11.0, GOLD_INK, font, k));
            });

            col.spawn(Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                justify_content: JustifyContent::SpaceBetween,
                padding: UiRect::axes(px(12.0, k), px(8.0, k)),
                ..default()
            })
            .with_children(|list| {
                for (i, (name, sc, is_me)) in ranks.iter().enumerate() {
                    let n = i + 1;
                    let badge_bg = match n {
                        1 => GOLD,
                        2 => Color::srgb(0.84, 0.88, 0.94),
                        3 => Color::srgb(0.92, 0.56, 0.28),
                        _ => Color::srgba(1.0, 1.0, 1.0, 0.10),
                    };
                    let val_col = match n {
                        1 => GOLD_BRIGHT,
                        2 => CYAN_SOFT,
                        3 => Color::srgb(0.98, 0.57, 0.24),
                        _ => WHITE_SOFT,
                    };
                    list.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: px(46.0, k),
                            padding: UiRect::horizontal(px(6.0, k)),
                            column_gap: px(10.0, k),
                            align_items: AlignItems::Center,
                            border: UiRect::bottom(px(1.0, k)),
                            ..default()
                        },
                        BackgroundColor(if *is_me {
                            Color::srgba(0.22, 0.74, 0.97, 0.16)
                        } else {
                            Color::NONE
                        }),
                        BorderColor(Color::srgba(0.58, 0.75, 0.92, 0.12)),
                    ))
                    .with_children(|row| {
                        row.spawn((
                            Node {
                                width: px(24.0, k),
                                height: px(24.0, k),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(badge_bg),
                            BorderRadius::all(px(5.0, k)),
                        ))
                        .with_children(|b| {
                            txt(
                                b,
                                n.to_string(),
                                12.0,
                                if n <= 3 { GOLD_INK } else { MUTED_BLUE },
                                font,
                                k,
                            );
                        });
                        row.spawn(Node { flex_grow: 1.0, ..default() }).with_children(|nm| {
                            txt(nm, name, 13.5, WHITE_SOFT, font, k);
                        });
                        txt(row, format_comma(*sc), 13.5, val_col, font, k);
                    });
                }
            });

            col.spawn((
                Button,
                Action::Gatefront(GatefrontAction::OpenModal(GatefrontModal::Records)),
                ButtonTone(Color::srgba(0.05, 0.10, 0.19, 0.90)),
                Node {
                    width: Val::Percent(100.0),
                    height: px(38.0, k),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::top(px(1.0, k)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.10, 0.19, 0.90)),
                BorderColor(Color::srgba(0.58, 0.75, 0.92, 0.16)),
            ))
            .with_children(|ft| {
                txt(ft, "本机离线存档 · 完整战绩 »", 12.0, CYAN_SOFT, font, k);
            });
        });
    });
}

fn spawn_common_battle_bottom(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    ga: Option<&GatefrontAssets>,
    font: &Handle<Font>,
    k: f32,
) {
    let wep = gf.active_weapon;
    let dmg_pct = gf.total_damage_pct();
    let rate_pct = gf.total_fire_rate_pct();
    let sps = gf.total_shots_per_sec();
    let range_m = gf.total_range_m();
    let bullets = gf.current_bullets();

    // Bottom-left real-time weapon stats pill
    let st = panel(parent, (20.0, 598.0, 316.0, 26.0), NAVY_DEEP, STEEL_BORDER, 6.0, 1.0, k);
    parent.commands().entity(st).with_children(|b| {
        b.spawn((
            GfHudWepStats,
            Text::new(format!("威力 {dmg_pct}%  ·  射速 {rate_pct}% · {sps:.1}/s  ·  射程 {range_m}m")),
            TextFont { font: font.clone(), font_size: 11.5 * k, ..default() },
            TextColor(CYAN_SOFT),
        ));
    });

    // Display-only gold-top Weapon Card (weapons swap via roguelite breakthrough cards, matching engine.js)
    let wep_card = panel(parent, (20.0, 628.0, 356.0, 74.0), NAVY_GLASS, GOLD, 10.0, 2.0, k);
    parent.commands().entity(wep_card).with_children(|w| {
        w.spawn(Node {
            width: Val::Percent(100.0),
            padding: UiRect::horizontal(px(12.0, k)),
            column_gap: px(10.0, k),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            if let Some(a) = ga {
                spawn_icon(row, a.ico_rifle.clone(), 58.0, 30.0, k);
            }
            row.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                row_gap: px(3.0, k),
                ..default()
            })
            .with_children(|col| {
                col.spawn((
                    GfHudWepName,
                    Text::new(format!("{}阶 {}", gf.gun_visual_tier() + 1, wep.name())),
                    TextFont { font: font.clone(), font_size: 17.0 * k, ..default() },
                    TextColor(WHITE_SOFT),
                ));
                col.spawn((
                    GfHudWepSub,
                    Text::new(if let Some(&syn) = gf.active_synergies.last() {
                        format!("共鸣 {} · ×{bullets} {}", syn.name(), gf.ammo_kind.map(|(a, _)| a.name()).unwrap_or(wep.ammo_label()))
                    } else if !gf.fused_modules.is_empty() {
                        let names: Vec<&str> = gf.fused_modules.iter().take(2).map(|m| m.weapon.name()).collect();
                        if let Some((ammo, r)) = gf.ammo_kind {
                            format!("{} Lv.{r} · 副炮 {}", ammo.name(), names.join("/"))
                        } else {
                            format!("×{bullets} · 融合 {}", names.join("/"))
                        }
                    } else if let Some((ammo, r)) = gf.ammo_kind {
                        format!("×{bullets} {} Lv.{r}", ammo.name())
                    } else {
                        format!("×{bullets} {}", wep.ammo_label())
                    }),
                    TextFont { font: font.clone(), font_size: 12.0 * k, ..default() },
                    TextColor(GOLD_BRIGHT),
                ));
            });
        });
    });

    // Bottom-center tactical diamond hint pill
    let hint_box = panel(parent, (504.0, 654.0, 560.0, 44.0), NAVY_GLASS, STEEL_BORDER, 10.0, 1.5, k);
    parent.commands().entity(hint_box).with_children(|h| {
        h.spawn(Node { column_gap: px(10.0, k), align_items: AlignItems::Center, ..default() })
            .with_children(|hr| {
                hr.spawn((
                    Node {
                        width: px(18.0, k),
                        height: px(18.0, k),
                        border: UiRect::all(px(1.5, k)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.08, 0.24, 0.44)),
                    BorderColor(CYAN),
                    BorderRadius::all(px(4.0, k)),
                ))
                .with_children(|dm| {
                    dm.spawn((
                        Node { width: px(7.0, k), height: px(7.0, k), ..default() },
                        BackgroundColor(GOLD_BRIGHT),
                        BorderRadius::all(px(2.0, k)),
                    ));
                });
                hr.spawn((
                    GfHudHintText,
                    Text::new(gf.hint_text.clone()),
                    TextFont {
                        font: font.clone(),
                        font_size: 14.5 * k,
                        ..default()
                    },
                    TextColor(GOLD_BRIGHT),
                ));
            });
    });

    // Bottom-right circular Airstrike button with golden arc progress ring & stealth jet icon
    let ready = gf.airstrike_charge >= 100.0;
    let air = btn_abs(
        parent,
        (1434.0, 580.0, 104.0, 104.0),
        GatefrontAction::TriggerAirstrike,
        if ready { Color::srgb(0.84, 0.34, 0.04) } else { NAVY_GLASS },
        Color::NONE,
        52.0,
        0.0,
        k,
    );
    parent.commands().entity(air).insert(GfHudAirstrikeBtn).with_children(|ab| {
        if let Some(a) = ga {
            ab.spawn((
                GfHudAirRing,
                ImageNode::new(a.ico_air_ring.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: px(104.0, k),
                    height: px(104.0, k),
                    ..default()
                },
            ));
        }
        ab.spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(1.0, k),
            ..default()
        })
        .with_children(|col| {
            if let Some(a) = ga {
                spawn_icon(col, a.ico_jet.clone(), 34.0, 34.0, k);
            }
            col.spawn((
                GfHudAirstrikeSub,
                Text::new(format!("{}%", gf.airstrike_charge.round() as u32)),
                TextFont { font: font.clone(), font_size: 17.0 * k, ..default() },
                TextColor(GOLD_BRIGHT),
            ));
        });
    });
    let rib = panel(parent, (1434.0, 676.0, 104.0, 26.0), NAVY_DEEP, CYAN, 5.0, 1.5, k);
    parent.commands().entity(rib).with_children(|rb| {
        rb.spawn((
            GfHudAirstrikeLbl,
            Text::new(if ready { "点击释放!" } else { "火力支援" }),
            TextFont { font: font.clone(), font_size: 12.0 * k, ..default() },
            TextColor(WHITE_SOFT),
        ));
    });
}

fn spawn_top_left_hp(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    ga: Option<&GatefrontAssets>,
    font: &Handle<Font>,
    k: f32,
    show_armor: bool,
) {
    let hp_card = panel(parent, (18.0, 12.0, 344.0, 62.0), NAVY_GLASS, STEEL_BORDER, 10.0, 1.5, k);
    parent.commands().entity(hp_card).with_children(|c| {
        c.spawn(Node {
            width: Val::Percent(100.0),
            padding: UiRect::horizontal(px(10.0, k)),
            column_gap: px(10.0, k),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            if let Some(a) = ga {
                row.spawn((
                    Node {
                        width: px(44.0, k),
                        height: px(44.0, k),
                        border: UiRect::all(px(1.5, k)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BorderColor(CYAN),
                    BorderRadius::all(px(8.0, k)),
                ))
                .with_children(|av| spawn_icon(av, a.ico_avatar.clone(), 42.0, 42.0, k));
            }
            row.spawn(Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                row_gap: px(4.0, k),
                ..default()
            })
            .with_children(|col| {
                col.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: px(22.0, k),
                        border: UiRect::all(px(1.0, k)),
                        overflow: Overflow::clip(),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.08, 0.14, 0.96)),
                    BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.22)),
                    BorderRadius::all(px(6.0, k)),
                ))
                .with_children(|tr| {
                    let pct = (gf.hp / gf.max_hp.max(1.0)).clamp(0.0, 1.0) * 100.0;
                    tr.spawn((
                        GfHudHpFill,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.0),
                            top: Val::Px(0.0),
                            width: Val::Percent(pct),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(if pct < 30.0 { HP_LOW } else { HP_GREEN }),
                    ));
                    tr.spawn((
                        GfHudHpText,
                        Text::new(format!("{} / {}", gf.hp.ceil() as u32, gf.max_hp.ceil() as u32)),
                        TextFont { font: font.clone(), font_size: 13.0 * k, ..default() },
                        TextColor(Color::WHITE),
                    ));
                });
                col.spawn((
                    GfHudSquadText,
                    Text::new(if gf.squad_count > 1 {
                        format!("{} 士兵 · {} {}阶", gf.squad_count - 1, gf.squad_rank_name(), gf.army_rank)
                    } else {
                        "单人作战".into()
                    }),
                    TextFont { font: font.clone(), font_size: 12.0 * k, ..default() },
                    TextColor(CYAN_SOFT),
                ));
            });
        });
    });

    if show_armor {
        let sh = panel(parent, (34.0, 74.0, 212.0, 24.0), NAVY_DEEP, STEEL_BORDER, 4.0, 1.0, k);
        parent.commands().entity(sh).with_children(|p| {
            p.spawn(Node { column_gap: px(6.0, k), align_items: AlignItems::Center, ..default() })
                .with_children(|row| {
                    if let Some(a) = ga {
                        spawn_icon(row, a.ico_shield.clone(), 16.0, 16.0, k);
                    }
                    for i in 0..5u8 {
                        row.spawn((
                            GfHudArmorPip(i),
                            Node {
                                width: px(28.0, k),
                                height: px(9.0, k),
                                border: UiRect::all(px(1.0, k)),
                                ..default()
                            },
                            BackgroundColor(if i < gf.armor_pips {
                                CYAN_BRIGHT
                            } else {
                                Color::srgba(1.0, 1.0, 1.0, 0.12)
                            }),
                            BorderColor(Color::srgba(0.6, 0.8, 0.96, 0.35)),
                        ));
                    }
                });
        });
    }
}

fn spawn_top_right_battle_btns(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    ga: Option<&GatefrontAssets>,
    font: &Handle<Font>,
    k: f32,
) {
    let hangar_btn = btn_abs(
        parent,
        (1324.0, 12.0, 86.0, 54.0),
        GatefrontAction::SaveAndExit,
        NAVY_GLASS,
        STEEL_BORDER,
        10.0,
        1.5,
        k,
    );
    parent.commands().entity(hangar_btn).with_children(|b| {
        txt(b, "← 机库", 14.0, CYAN_SOFT, font, k);
    });
    let sfx_btn = btn_abs(
        parent,
        (1420.0, 12.0, 60.0, 54.0),
        GatefrontAction::ToggleSfx,
        NAVY_GLASS,
        if gf.save.sfx_enabled { STEEL_BORDER } else { CRIMSON },
        10.0,
        1.5,
        k,
    );
    parent.commands().entity(sfx_btn).with_children(|b| {
        if let Some(a) = ga {
            let ic = if gf.save.sfx_enabled { a.ico_sound_on.clone() } else { a.ico_sound_off.clone() };
            spawn_icon(b, ic, 26.0, 26.0, k);
        } else {
            txt(b, if gf.save.sfx_enabled { "音开" } else { "静音" }, 13.0, WHITE_SOFT, font, k);
        }
    });
    let pause = btn_abs(
        parent,
        (1490.0, 12.0, 60.0, 54.0),
        GatefrontAction::TogglePause,
        NAVY_GLASS,
        STEEL_BORDER,
        10.0,
        1.5,
        k,
    );
    parent.commands().entity(pause).with_children(|b| {
        if let Some(a) = ga {
            spawn_icon(b, a.ico_pause.clone(), 24.0, 24.0, k);
        } else {
            txt(b, "暂停", 14.0, WHITE_SOFT, font, k);
        }
    });
}

fn build_battle_hud(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    ga: Option<&GatefrontAssets>,
    font: &Handle<Font>,
    k: f32,
) {
    spawn_top_left_hp(parent, gf, ga, font, k, true);
    spawn_top_right_battle_btns(parent, gf, ga, font, k);

    // Top-center unified plate (distance + bosses + sector + score)
    let center = panel(parent, (444.0, 12.0, 680.0, 58.0), NAVY_GLASS, STEEL_BORDER, 10.0, 1.5, k);
    parent.commands().entity(center).with_children(|c| {
        c.spawn(Node {
            width: Val::Percent(100.0),
            padding: UiRect::horizontal(px(24.0, k)),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|row| {
            row.spawn(Node { column_gap: px(14.0, k), align_items: AlignItems::Center, ..default() })
                .with_children(|l| {
                    l.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|dc| {
                        dc.spawn((
                            GfHudDistText,
                            Text::new(format!("{} m", gf.dist_traveled.round() as u32)),
                            TextFont { font: font.clone(), font_size: 21.0 * k, ..default() },
                            TextColor(CYAN_BRIGHT),
                        ));
                        dc.spawn((
                            GfHudBossCntText,
                            Text::new(format!("首领 ×{}", gf.bosses_defeated)),
                            TextFont { font: font.clone(), font_size: 12.0 * k, ..default() },
                            TextColor(GOLD_BRIGHT),
                        ));
                    });
                    txt(l, format!("蓝港高架 · 第 {} 段", gf.sector), 13.0, CYAN_SOFT, font, k);
                });
            row.spawn((
                GfHudScoreText,
                Text::new(format!("★ {}", format_comma(gf.score))),
                TextFont { font: font.clone(), font_size: 27.0 * k, ..default() },
                TextColor(WHITE_SOFT),
            ));
        });
    });

    // Attached 3-cell lane strip
    let l_cell = panel(parent, (444.0, 69.0, 210.0, 26.0), NAVY_DEEP, STEEL_BORDER, 4.0, 1.0, k);
    parent.commands().entity(l_cell).with_children(|c| {
        c.spawn((
            GfHudLeftBreach,
            Text::new(format!("左路 {}/10", gf.left_breach)),
            TextFont { font: font.clone(), font_size: 13.0 * k, ..default() },
            TextColor(WHITE_SOFT),
        ));
    });
    let is_oc = gf.overdrive_timer > 0.05;
    let m_cell = panel(
        parent,
        (654.0, 69.0, 260.0, 26.0),
        if is_oc { GOLD_BTN } else { NAVY_ROW },
        STEEL_BORDER,
        4.0,
        1.0,
        k,
    );
    parent.commands().entity(m_cell).insert(GfHudOcCell).with_children(|c| {
        c.spawn((
            GfHudOcText,
            Text::new(if is_oc { "超频 +1积分".into() } else { format!("击破 {}/30", gf.oc_kills) }),
            TextFont { font: font.clone(), font_size: 13.0 * k, ..default() },
            TextColor(if is_oc { GOLD_INK } else { CYAN_SOFT }),
        ));
    });
    let r_cell = panel(parent, (914.0, 69.0, 210.0, 26.0), NAVY_DEEP, STEEL_BORDER, 4.0, 1.0, k);
    parent.commands().entity(r_cell).with_children(|c| {
        c.spawn((
            GfHudRightBreach,
            Text::new(format!("右路 {}/10", gf.right_breach)),
            TextFont { font: font.clone(), font_size: 13.0 * k, ..default() },
            TextColor(WHITE_SOFT),
        ));
    });

    // Floating Combo indicator
    let combo_wrap = panel(parent, (24.0, 114.0, 180.0, 50.0), Color::NONE, Color::NONE, 0.0, 0.0, k);
    parent.commands().entity(combo_wrap).insert((
        GfHudComboWrap,
        if gf.combo > 1 { Visibility::Visible } else { Visibility::Hidden },
    )).with_children(|c| {
        c.spawn((
            GfHudComboText,
            Text::new(format!("{} 连击", gf.combo)),
            TextFont { font: font.clone(), font_size: 32.0 * k, ..default() },
            TextColor(GOLD_BRIGHT),
        ));
    });

    // Projected Holographic Tech Gate Overlays (4 slots: up to 2 simultaneous gate pairs)
    for slot in 0..4usize {
        let ov = parent
            .spawn((
                GfHudGateOverlay(slot),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(400.0 + (slot % 2) as f32 * 300.0, k),
                    top: px(250.0, k),
                    width: px(196.0, k),
                    height: px(142.0, k),
                    border: UiRect::all(px(2.5, k)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    padding: UiRect::axes(px(10.0, k), px(8.0, k)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.24, 0.44, 0.72)),
                BorderColor(CYAN_BRIGHT),
                BorderRadius::all(px(8.0, k)),
                Visibility::Hidden,
            ))
            .id();
        parent.commands().entity(ov).with_children(|col| {
            spawn_l_brackets_tagged(col, 14.0, 2.5, -1.0, Color::srgba(0.96, 0.98, 1.0, 0.95), k, slot);
            col.spawn((
                GfHudGatePill(slot),
                Node {
                    padding: UiRect::axes(px(14.0, k), px(3.0, k)),
                    border: UiRect::all(px(1.2, k)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.03, 0.08, 0.16, 0.92)),
                BorderColor(CYAN_BRIGHT),
                BorderRadius::all(px(6.0, k)),
            ))
            .with_children(|pill| {
                pill.spawn((
                    GfHudGateSub(slot),
                    Text::new(""),
                    TextFont { font: font.clone(), font_size: 13.0 * k, ..default() },
                    TextColor(CYAN_SOFT),
                ));
            });
            col.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(px(4.0, k)),
                ..default()
            })
            .with_children(|mid| {
                mid.spawn((
                    GfHudGateUprightOnly(slot),
                    Text::new("‹"),
                    TextFont { font: font.clone(), font_size: 24.0 * k, ..default() },
                    TextColor(Color::srgba(1.0, 1.0, 1.0, 0.34)),
                ));
                mid.spawn((
                    GfHudGateTitle(slot),
                    Text::new(""),
                    TextFont { font: font.clone(), font_size: 40.0 * k, ..default() },
                    TextColor(Color::WHITE),
                ));
                mid.spawn((
                    GfHudGateUprightOnly(slot),
                    Text::new("›"),
                    TextFont { font: font.clone(), font_size: 24.0 * k, ..default() },
                    TextColor(Color::srgba(1.0, 1.0, 1.0, 0.34)),
                ));
            });
            col.spawn((
                GfHudGateUprightOnly(slot),
                Node { column_gap: px(4.0, k), align_items: AlignItems::Center, ..default() },
            ))
            .with_children(|pips| {
                for i in 0..8u8 {
                    pips.spawn((
                        GfHudGatePip(slot, i),
                        Node { width: px(12.0, k), height: px(6.0, k), ..default() },
                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.25)),
                        BorderRadius::all(px(1.5, k)),
                    ));
                }
            });
        });
    }

    spawn_common_battle_bottom(parent, gf, ga, font, k);
}

fn build_boss_hud(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    ga: Option<&GatefrontAssets>,
    font: &Handle<Font>,
    k: f32,
) {
    spawn_top_left_hp(parent, gf, ga, font, k, false);
    spawn_top_right_battle_btns(parent, gf, ga, font, k);

    let b_name = gf.boss.as_ref().map(|b| b.name).unwrap_or("铁轨重装首领 · 巨蟹号");
    let b_pct = gf.boss.as_ref().map(|b| b.hp_percent()).unwrap_or(0);
    let card = panel(parent, (424.0, 12.0, 720.0, 68.0), NAVY_GLASS, CRIMSON, 10.0, 2.0, k);
    parent.commands().entity(card).with_children(|c| {
        c.spawn(Node {
            flex_direction: FlexDirection::Column,
            width: Val::Percent(100.0),
            padding: UiRect::horizontal(px(18.0, k)),
            row_gap: px(6.0, k),
            ..default()
        })
        .with_children(|col| {
            col.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|hdr| {
                txt(hdr, b_name, 16.0, GOLD_BRIGHT, font, k);
                hdr.spawn((
                    Node { padding: UiRect::axes(px(10.0, k), px(2.0, k)), ..default() },
                    BackgroundColor(CRIMSON),
                    BorderRadius::all(px(4.0, k)),
                ))
                .with_children(|bd| txt(bd, "BOSS 决战", 11.0, Color::WHITE, font, k));
            });
            col.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: px(22.0, k),
                    overflow: Overflow::clip(),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(px(1.0, k)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.18, 0.05, 0.09, 0.96)),
                BorderColor(Color::srgba(1.0, 0.72, 0.66, 0.4)),
                BorderRadius::all(px(5.0, k)),
            ))
            .with_children(|bar| {
                bar.spawn((
                    GfHudBossHpFill,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Percent(b_pct as f32),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(CRIMSON),
                ));
                bar.spawn((
                    GfHudBossHpText,
                    Text::new(format!("{b_pct}%")),
                    TextFont { font: font.clone(), font_size: 13.0 * k, ..default() },
                    TextColor(Color::WHITE),
                ));
            });
        });
    });

    // Projected weakpoint tag + golden leader connector line to left cannon muzzle
    parent.spawn((
        GfHudTurretLine,
        Node {
            position_type: PositionType::Absolute,
            left: px(556.0, k),
            top: px(173.0, k),
            width: px(96.0, k),
            height: px(2.5, k),
            ..default()
        },
        BackgroundColor(Color::srgb(1.0, 0.82, 0.48)),
        Visibility::Visible,
    ));
    let tag = parent
        .spawn((
            GfHudTurretTag,
            Node {
                position_type: PositionType::Absolute,
                left: px(460.0, k),
                top: px(160.0, k),
                width: px(108.0, k),
                height: px(28.0, k),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1.5, k)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.76, 0.20, 0.06, 0.94)),
            BorderColor(GOLD_BRIGHT),
            BorderRadius::all(px(6.0, k)),
            Visibility::Visible,
        ))
        .id();
    parent.commands().entity(tag).with_children(|t| {
        txt(t, "左炮台弱点", 13.0, Color::WHITE, font, k);
    });

    parent.spawn((
        GfHudCoreReticle,
        Node {
            position_type: PositionType::Absolute,
            left: px(746.0, k),
            top: px(214.0, k),
            width: px(76.0, k),
            height: px(76.0, k),
            border: UiRect::all(px(3.0, k)),
            ..default()
        },
        BorderColor(CYAN_BRIGHT),
        BorderRadius::all(px(38.0, k)),
    ));

    // Floating airstrike banner projected beside Boss explosion
    let ban = parent
        .spawn((
            GfHudBossBanner,
            Node {
                position_type: PositionType::Absolute,
                left: px(892.0, k),
                top: px(318.0, k),
                width: px(212.0, k),
                height: px(34.0, k),
                border: UiRect::all(px(2.0, k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(GOLD_BTN),
            BorderColor(GOLD_BRIGHT),
            BorderRadius::all(px(7.0, k)),
            if gf.airstrike_banner_timer > 0.05 && gf.screen != GatefrontScreen::Cards {
                Visibility::Visible
            } else {
                Visibility::Hidden
            },
        ))
        .id();
    parent.commands().entity(ban).with_children(|b| {
        b.spawn((
            GfHudBossBannerText,
            Text::new(gf.airstrike_banner_text.clone()),
            TextFont { font: font.clone(), font_size: 14.5 * k, ..default() },
            TextColor(GOLD_INK),
        ));
    });

    spawn_common_battle_bottom(parent, gf, ga, font, k);
}

fn spawn_modal_shell(
    parent: &mut ChildSpawnerCommands,
    w: f32,
    h: f32,
    eyebrow: &str,
    title: &str,
    font: &Handle<Font>,
    k: f32,
) -> Entity {
    spawn_scrim(parent);
    let x = (DESIGN_W - w) * 0.5;
    let y = (DESIGN_H - h) * 0.5;
    let modal = panel(parent, (x, y, w, h), NAVY_DEEP, STEEL_BORDER, 14.0, 1.8, k);
    // Cyan accent top bar
    parent.commands().entity(modal).with_children(|m| {
        m.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: px(3.5, k),
                ..default()
            },
            BackgroundColor(CYAN),
        ));
        m.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(24.0, k),
            right: px(24.0, k),
            top: px(16.0, k),
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::FlexStart,
            ..default()
        })
        .with_children(|hdr| {
            hdr.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2.0, k), ..default() })
                .with_children(|col| {
                    txt(col, eyebrow, 12.0, CYAN, font, k);
                    txt(col, title, 24.0, WHITE_SOFT, font, k);
                });
            hdr.spawn((
                Button,
                Action::Gatefront(GatefrontAction::CloseModal),
                ButtonTone(NAVY_ROW),
                Node {
                    width: px(38.0, k),
                    height: px(38.0, k),
                    border: UiRect::all(px(1.5, k)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(NAVY_ROW),
                BorderColor(STEEL_BORDER),
                BorderRadius::all(px(9.0, k)),
            ))
            .with_children(|cl| txt(cl, "×", 22.0, WHITE_SOFT, font, k));
        });
    });
    modal
}

fn build_upgrades_modal(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    ga: Option<&GatefrontAssets>,
    font: &Handle<Font>,
    k: f32,
) {
    let modal = spawn_modal_shell(
        parent,
        610.0,
        618.0,
        &format!("永久生效 / 已结算 {} 局", gf.save.runs_played),
        "基地强化",
        font,
        k,
    );
    parent.commands().entity(modal).with_children(|m| {
        m.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(24.0, k),
            right: px(24.0, k),
            top: px(78.0, k),
            bottom: px(18.0, k),
            flex_direction: FlexDirection::Column,
            row_gap: px(9.0, k),
            ..default()
        })
        .with_children(|body| {
            body.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(px(14.0, k), px(9.0, k)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1.0, k)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.02, 0.05, 0.10, 0.8)),
                BorderColor(STEEL_BORDER),
                BorderRadius::all(px(8.0, k)),
            ))
            .with_children(|bar| {
                txt(bar, format!("★ {} 积分", format_comma(gf.save.merits)), 15.0, GOLD_BRIGHT, font, k);
                txt(bar, format!("总计获得 {} · 从下一局开始生效", format_comma(gf.save.total_merits)), 12.0, MUTED_BLUE, font, k);
            });

            for &kind in &UpgradeKind::ALL {
                let lv = gf.save.level_of(kind);
                let is_max = lv >= 6;
                let cost = gf.save.upgrade_cost(kind);
                let can = gf.save.can_upgrade(kind);
                body.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: px(66.0, k),
                        padding: UiRect::horizontal(px(12.0, k)),
                        column_gap: px(12.0, k),
                        align_items: AlignItems::Center,
                        border: UiRect::all(px(1.0, k)),
                        ..default()
                    },
                    BackgroundColor(NAVY_ROW),
                    BorderColor(STEEL_BORDER),
                    BorderRadius::all(px(10.0, k)),
                ))
                .with_children(|row| {
                    row.spawn((
                        Node {
                            width: px(46.0, k),
                            height: px(46.0, k),
                            border: UiRect::all(px(1.5, k)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.05, 0.13, 0.25, 0.96)),
                        BorderColor(Color::srgba(0.43, 0.72, 0.94, 0.44)),
                        BorderRadius::all(px(10.0, k)),
                    ))
                    .with_children(|ic| {
                        if let Some(a) = ga {
                            spawn_icon(ic, upgrade_icon_for(kind, a), 32.0, 32.0, k);
                        }
                    });
                    row.spawn(Node {
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        row_gap: px(6.0, k),
                        ..default()
                    })
                    .with_children(|mid| {
                        mid.spawn(Node {
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            width: Val::Percent(100.0),
                            ..default()
                        })
                        .with_children(|top| {
                            txt(top, kind.title(), 16.0, WHITE_SOFT, font, k);
                            let delta = if is_max {
                                format!("已满级 {}", kind.fmt_val(lv))
                            } else {
                                format!("{} → {}", kind.fmt_val(lv), kind.fmt_val(lv + 1))
                            };
                            txt(top, delta, 13.0, if is_max { GOLD_BRIGHT } else { CYAN_SOFT }, font, k);
                        });
                        mid.spawn(Node { column_gap: px(5.0, k), width: Val::Percent(100.0), ..default() })
                            .with_children(|pips| {
                                for i in 0..6u8 {
                                    pips.spawn((
                                        Node {
                                            flex_grow: 1.0,
                                            height: px(7.0, k),
                                            ..default()
                                        },
                                        BackgroundColor(if i < lv {
                                            CYAN_BRIGHT
                                        } else {
                                            Color::srgba(1.0, 1.0, 1.0, 0.14)
                                        }),
                                        BorderRadius::all(px(2.0, k)),
                                    ));
                                }
                            });
                    });
                    row.spawn((
                        Button,
                        Action::Gatefront(GatefrontAction::Upgrade(kind)),
                        ButtonTone(if can { GOLD_BTN } else { Color::srgb(0.18, 0.24, 0.34) }),
                        Node {
                            width: px(122.0, k),
                            height: px(40.0, k),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(if can { GOLD_BTN } else { Color::srgb(0.18, 0.24, 0.34) }),
                        BorderRadius::all(px(8.0, k)),
                    ))
                    .with_children(|cta| {
                        txt(
                            cta,
                            if is_max { "已满级".into() } else { format!("★ {} 升级", format_comma(cost)) },
                            13.0,
                            if can { GOLD_INK } else { MUTED_BLUE },
                            font,
                            k,
                        );
                    });
                });
            }

            body.spawn(Node { width: Val::Percent(100.0), justify_content: JustifyContent::Center, margin: UiRect::top(px(4.0, k)), ..default() })
                .with_children(|n| txt(n, "精准过门、击破敌人和击败首领都能获得积分。积分也可用于换一组突破卡。", 12.0, MUTED_BLUE, font, k));
            body.spawn((
                Button,
                Action::Gatefront(GatefrontAction::CloseModal),
                ButtonTone(GOLD_BTN),
                Node {
                    width: px(240.0, k),
                    height: px(44.0, k),
                    align_self: AlignSelf::Center,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    margin: UiRect::top(px(2.0, k)),
                    ..default()
                },
                BackgroundColor(GOLD_BTN),
                BorderRadius::all(px(9.0, k)),
            ))
            .with_children(|b| txt(b, "返回首页 »", 16.0, GOLD_INK, font, k));
        });
    });
}

fn build_pause_modal(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    font: &Handle<Font>,
    k: f32,
) {
    let mm = (gf.run_time / 60.0) as u32;
    let ss = (gf.run_time % 60.0) as u32;
    let modal_h = if gf.pause_details_open { 616.0 } else { 548.0 };
    let modal = spawn_modal_shell(
        parent,
        560.0,
        modal_h,
        &format!("{} m · 蓝港高架", gf.dist_traveled.round() as u32),
        "作战暂停",
        font,
        k,
    );
    parent.commands().entity(modal).with_children(|m| {
        m.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(24.0, k),
            right: px(24.0, k),
            top: px(78.0, k),
            bottom: px(18.0, k),
            flex_direction: FlexDirection::Column,
            row_gap: px(10.0, k),
            ..default()
        })
        .with_children(|body| {
            body.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(px(18.0, k), px(12.0, k)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2.0, k),
                    border: UiRect::all(px(1.0, k)),
                    ..default()
                },
                BackgroundColor(NAVY_ROW),
                BorderColor(STEEL_BORDER),
                BorderRadius::all(px(10.0, k)),
            ))
            .with_children(|hero| {
                txt(hero, "当前分数", 12.0, CYAN_SOFT, font, k);
                txt(hero, format_comma(gf.score), 38.0, GOLD_BRIGHT, font, k);
                txt(hero, format!("{mm} 分 {ss} 秒"), 12.0, MUTED_BLUE, font, k);
            });

            body.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceAround,
                padding: UiRect::vertical(px(4.0, k)),
                ..default()
            })
            .with_children(|stats| {
                for (val, lbl) in [
                    (format!("{}/{}", gf.hp.ceil() as u32, gf.max_hp.ceil() as u32), "生命"),
                    (gf.armor_pips.to_string(), "护甲"),
                    (gf.kills.to_string(), "击破"),
                    (gf.bosses_defeated.to_string(), "首领"),
                ] {
                    stats.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() })
                        .with_children(|c| {
                            txt(c, val, 18.0, WHITE_SOFT, font, k);
                            txt(c, lbl, 12.0, MUTED_BLUE, font, k);
                        });
                }
            });

            body.spawn((
                Button,
                Action::Gatefront(GatefrontAction::CloseModal),
                ButtonTone(GOLD_BTN),
                Node {
                    width: Val::Percent(100.0),
                    height: px(46.0, k),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(GOLD_BTN),
                BorderRadius::all(px(10.0, k)),
            ))
            .with_children(|b| txt(b, "继续战斗 »", 18.0, GOLD_INK, font, k));

            body.spawn((
                Button,
                Action::Gatefront(GatefrontAction::SaveAndExit),
                ButtonTone(NAVY_ROW),
                Node {
                    width: Val::Percent(100.0),
                    height: px(42.0, k),
                    border: UiRect::all(px(1.5, k)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(NAVY_ROW),
                BorderColor(CYAN),
                BorderRadius::all(px(10.0, k)),
            ))
            .with_children(|b| txt(b, "保存并返回首页", 15.0, WHITE_SOFT, font, k));

            body.spawn(Node { width: Val::Percent(100.0), column_gap: px(12.0, k), ..default() })
                .with_children(|r2| {
                    for (lbl, act) in [
                        ("本局成长", GatefrontAction::TogglePauseDetails),
                        ("设置", GatefrontAction::OpenModal(GatefrontModal::Settings)),
                    ] {
                        r2.spawn((
                            Button,
                            Action::Gatefront(act),
                            ButtonTone(NAVY_ROW),
                            Node {
                                flex_grow: 1.0,
                                height: px(40.0, k),
                                border: UiRect::all(px(1.2, k)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(NAVY_ROW),
                            BorderColor(STEEL_BORDER),
                            BorderRadius::all(px(9.0, k)),
                        ))
                        .with_children(|b| txt(b, lbl, 14.0, WHITE_SOFT, font, k));
                    }
                });

            body.spawn((
                Button,
                Action::Gatefront(GatefrontAction::TogglePauseDetails),
                ButtonTone(Color::srgba(0.05, 0.11, 0.21, 0.72)),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(px(14.0, k), px(8.0, k)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1.0, k)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.11, 0.21, 0.72)),
                BorderColor(STEEL_BORDER),
                BorderRadius::all(px(8.0, k)),
            ))
            .with_children(|acc| {
                txt(
                    acc,
                    if gf.pause_details_open { "▼ 战斗记录与成长" } else { "▶ 战斗记录与成长" },
                    13.0,
                    CYAN_SOFT,
                    font,
                    k,
                );
                txt(acc, format!("小队 ×{}", gf.squad_count), 12.5, WHITE_SOFT, font, k);
            });

            if gf.pause_details_open {
                let cards_str = if gf.owned_cards.is_empty() {
                    "尚未获取".to_string()
                } else {
                    gf.owned_cards.iter().map(|c| c.title()).collect::<Vec<_>>().join(" / ")
                };
                body.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(px(10.0, k)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4.0, k),
                        border: UiRect::all(px(1.0, k)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.02, 0.06, 0.12, 0.85)),
                    BorderColor(STEEL_BORDER),
                    BorderRadius::all(px(8.0, k)),
                ))
                .with_children(|d| {
                    txt(
                        d,
                        format!(
                            "武器：{} · 弹道 ×{} · 威力 {}% · 射速 {}% · 暴击 {}%",
                            gf.active_weapon.name(),
                            gf.current_bullets(),
                            gf.total_damage_pct(),
                            gf.total_fire_rate_pct(),
                            (gf.crit_chance * 100.0).round() as u32
                        ),
                        12.0,
                        WHITE_SOFT,
                        font,
                        k,
                    );
                    txt(d, format!("突破卡：{cards_str}"), 11.5, CYAN_SOFT, font, k);
                });
            }

            body.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(px(14.0, k), px(8.0, k)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(1.0, k)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.02, 0.05, 0.10, 0.8)),
                BorderColor(STEEL_BORDER),
                BorderRadius::all(px(8.0, k)),
            ))
            .with_children(|bar| {
                txt(bar, format!("★ {} 积分", format_comma(gf.save.merits)), 14.0, GOLD_BRIGHT, font, k);
                txt(
                    bar,
                    format!("本局 +{}   刷新 -{}   待入账 {}", gf.pending_merits, gf.spent_reroll, gf.pending_merits),
                    12.0,
                    MUTED_BLUE,
                    font,
                    k,
                );
            });

            body.spawn((
                Button,
                Action::Gatefront(GatefrontAction::EndAndSettle),
                ButtonTone(Color::NONE),
                Node {
                    align_self: AlignSelf::Center,
                    padding: UiRect::axes(px(12.0, k), px(4.0, k)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ))
            .with_children(|b| txt(b, "结束本局并结算", 14.0, CRIMSON, font, k));
        });
    });
}

fn build_records_modal(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    font: &Handle<Font>,
    k: f32,
) {
    let mm = gf.save.best_time / 60;
    let ss = gf.save.best_time % 60;
    let modal = spawn_modal_shell(parent, 580.0, 410.0, "本机离线存档", "战斗记录", font, k);
    parent.commands().entity(modal).with_children(|m| {
        m.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(24.0, k),
            right: px(24.0, k),
            top: px(84.0, k),
            flex_direction: FlexDirection::Column,
            row_gap: px(14.0, k),
            ..default()
        })
        .with_children(|body| {
            body.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(px(18.0, k)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4.0, k),
                    border: UiRect::all(px(1.0, k)),
                    ..default()
                },
                BackgroundColor(NAVY_ROW),
                BorderColor(STEEL_BORDER),
                BorderRadius::all(px(10.0, k)),
            ))
            .with_children(|hero| {
                txt(hero, format!("最高战斗分 · 首领纪录 ×{}", gf.save.best_bosses), 13.0, CYAN_SOFT, font, k);
                txt(hero, format_comma(gf.save.best_endless_score), 42.0, GOLD_BRIGHT, font, k);
                txt(
                    hero,
                    format!(
                        "已结算 {} 局 · 总计积分 {} · 最远 {} m · {mm} 分 {ss} 秒",
                        gf.save.runs_played,
                        format_comma(gf.save.total_merits),
                        gf.save.best_dist
                    ),
                    12.5,
                    MUTED_BLUE,
                    font,
                    k,
                );
            });
            txt(body, "拾取首领宝箱或点击保存时自动存档，所有数据保存在本机，无需联网。", 13.0, MUTED_BLUE, font, k);
            body.spawn(Node { width: Val::Percent(100.0), column_gap: px(12.0, k), ..default() })
                .with_children(|row| {
                    row.spawn((
                        Button,
                        Action::Gatefront(GatefrontAction::OpenModal(GatefrontModal::Codex)),
                        ButtonTone(NAVY_ROW),
                        Node {
                            flex_grow: 1.0,
                            height: px(44.0, k),
                            border: UiRect::all(px(1.5, k)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(NAVY_ROW),
                        BorderColor(CYAN),
                        BorderRadius::all(px(9.0, k)),
                    ))
                    .with_children(|b| txt(b, "装备图鉴（18张）", 15.0, CYAN_BRIGHT, font, k));
                    row.spawn((
                        Button,
                        Action::Gatefront(GatefrontAction::CloseModal),
                        ButtonTone(GOLD_BTN),
                        Node {
                            flex_grow: 1.0,
                            height: px(44.0, k),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(GOLD_BTN),
                        BorderRadius::all(px(9.0, k)),
                    ))
                    .with_children(|b| txt(b, "返回 »", 16.0, GOLD_INK, font, k));
                });
        });
    });
}

fn spawn_stepper_row(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    val_txt: String,
    dec_act: GatefrontAction,
    inc_act: GatefrontAction,
    val_col: Color,
    font: &Handle<Font>,
    k: f32,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(px(12.0, k), px(8.0, k)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1.0, k)),
                ..default()
            },
            BackgroundColor(NAVY_ROW),
            BorderColor(STEEL_BORDER),
            BorderRadius::all(px(8.0, k)),
        ))
        .with_children(|row| {
            txt(row, label, 13.5, WHITE_SOFT, font, k);
            row.spawn(Node { column_gap: px(10.0, k), align_items: AlignItems::Center, ..default() })
                .with_children(|ctrl| {
                    ctrl.spawn((
                        Button,
                        Action::Gatefront(dec_act),
                        ButtonTone(NAVY_DEEP),
                        Node { width: px(32.0, k), height: px(28.0, k), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                        BackgroundColor(NAVY_DEEP),
                        BorderRadius::all(px(6.0, k)),
                    ))
                    .with_children(|b| txt(b, "−", 18.0, WHITE_SOFT, font, k));
                    txt(ctrl, val_txt, 14.0, val_col, font, k);
                    ctrl.spawn((
                        Button,
                        Action::Gatefront(inc_act),
                        ButtonTone(NAVY_DEEP),
                        Node { width: px(32.0, k), height: px(28.0, k), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                        BackgroundColor(NAVY_DEEP),
                        BorderRadius::all(px(6.0, k)),
                    ))
                    .with_children(|b| txt(b, "+", 18.0, WHITE_SOFT, font, k));
                });
        });
}

fn spawn_toggle_row(
    parent: &mut ChildSpawnerCommands,
    label: &str,
    on: bool,
    act: GatefrontAction,
    font: &Handle<Font>,
    k: f32,
) {
    parent
        .spawn((
            Button,
            Action::Gatefront(act),
            ButtonTone(NAVY_ROW),
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(px(12.0, k), px(7.0, k)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1.0, k)),
                ..default()
            },
            BackgroundColor(NAVY_ROW),
            BorderColor(STEEL_BORDER),
            BorderRadius::all(px(8.0, k)),
        ))
        .with_children(|row| {
            txt(row, label, 13.5, WHITE_SOFT, font, k);
            row.spawn((
                Node { padding: UiRect::axes(px(12.0, k), px(3.0, k)), ..default() },
                BackgroundColor(if on { HP_GREEN } else { Color::srgb(0.28, 0.34, 0.42) }),
                BorderRadius::all(px(6.0, k)),
            ))
            .with_children(|p| txt(p, if on { "开" } else { "关" }, 12.0, if on { Color::srgb(0.02, 0.18, 0.08) } else { WHITE_SOFT }, font, k));
        });
}

fn build_settings_modal(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    font: &Handle<Font>,
    k: f32,
) {
    let modal = spawn_modal_shell(parent, 780.0, 548.0, "OPTIONS", "作战设置", font, k);
    parent.commands().entity(modal).with_children(|m| {
        m.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(24.0, k),
            right: px(24.0, k),
            top: px(80.0, k),
            bottom: px(18.0, k),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            row_gap: px(10.0, k),
            ..default()
        })
        .with_children(|body| {
            body.spawn(Node {
                width: Val::Percent(100.0),
                height: px(346.0, k),
                column_gap: px(14.0, k),
                align_items: AlignItems::Stretch,
                ..default()
            })
            .with_children(|grid| {
                // Left column: controls & camera
                grid.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        height: Val::Percent(100.0),
                        padding: UiRect::axes(px(14.0, k), px(14.0, k)),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::FlexStart,
                        row_gap: px(12.0, k),
                        border: UiRect::all(px(1.0, k)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.08, 0.16, 0.72)),
                    BorderColor(STEEL_BORDER),
                    BorderRadius::all(px(10.0, k)),
                ))
                .with_children(|left| {
                    left.spawn(Node { padding: UiRect::bottom(px(2.0, k)), ..default() })
                        .with_children(|hdr| txt(hdr, "操作与镜头", 13.5, CYAN_SOFT, font, k));
                    spawn_stepper_row(left, "横移手感", format!("{}%", gf.save.drag_sens), GatefrontAction::AdjustSens(-10), GatefrontAction::AdjustSens(10), GOLD_BRIGHT, font, k);
                    spawn_stepper_row(left, "镜头跟随", format!("{}%", gf.save.cam_follow), GatefrontAction::AdjustCamFollow(-25), GatefrontAction::AdjustCamFollow(25), GOLD_BRIGHT, font, k);
                    spawn_stepper_row(left, "特效与震动", format!("{}%", gf.save.shake_pct), GatefrontAction::AdjustShake(-25), GatefrontAction::AdjustShake(25), GOLD_BRIGHT, font, k);
                    spawn_toggle_row(left, "自动瞄准辅助", gf.save.auto_aim, GatefrontAction::ToggleAutoAim, font, k);
                });
                // Right column: audio & preview
                grid.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: Val::Px(0.0),
                        height: Val::Percent(100.0),
                        padding: UiRect::axes(px(14.0, k), px(14.0, k)),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        row_gap: px(8.0, k),
                        border: UiRect::all(px(1.0, k)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.08, 0.16, 0.72)),
                    BorderColor(STEEL_BORDER),
                    BorderRadius::all(px(10.0, k)),
                ))
                .with_children(|right| {
                    spawn_toggle_row(right, "战斗音效", gf.save.sfx_enabled, GatefrontAction::ToggleSfx, font, k);
                    spawn_toggle_row(right, "背景音乐", gf.save.bgm_enabled, GatefrontAction::ToggleBgm, font, k);
                    spawn_stepper_row(right, "主枪音量", format!("{}%", gf.save.gun_vol), GatefrontAction::AdjustGunVol(-15), GatefrontAction::AdjustGunVol(15), CYAN_BRIGHT, font, k);
                    spawn_stepper_row(right, "命中与击破", format!("{}%", gf.save.hit_vol), GatefrontAction::AdjustHitVol(-15), GatefrontAction::AdjustHitVol(15), CYAN_BRIGHT, font, k);
                    spawn_stepper_row(right, "音乐音量", format!("{}%", gf.save.bgm_vol), GatefrontAction::AdjustBgmVol(-10), GatefrontAction::AdjustBgmVol(10), CYAN_BRIGHT, font, k);
                    right.spawn(Node { width: Val::Percent(100.0), column_gap: px(10.0, k), ..default() })
                        .with_children(|pr| {
                            for (lbl, act) in [("播放战斗", GatefrontAction::PreviewCombatSfx), ("播放配乐", GatefrontAction::PreviewBgmSfx)] {
                                pr.spawn((
                                    Button,
                                    Action::Gatefront(act),
                                    ButtonTone(NAVY_ROW),
                                    Node { flex_grow: 1.0, height: px(36.0, k), border: UiRect::all(px(1.0, k)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                                    BackgroundColor(NAVY_ROW),
                                    BorderColor(CYAN),
                                    BorderRadius::all(px(7.0, k)),
                                ))
                                .with_children(|b| txt(b, lbl, 13.0, CYAN_SOFT, font, k));
                            }
                        });
                });
            });

            body.spawn(Node { width: Val::Percent(100.0), justify_content: JustifyContent::Center, ..default() })
                .with_children(|n| txt(n, "全部枪声、爆炸与配乐均由原生 Rust 离线实时合成。", 12.0, MUTED_BLUE, font, k));

            body.spawn(Node { width: Val::Percent(100.0), justify_content: JustifyContent::Center, column_gap: px(14.0, k), ..default() })
                .with_children(|ft| {
                    ft.spawn((
                        Button,
                        Action::Gatefront(GatefrontAction::OpenModal(GatefrontModal::Help)),
                        ButtonTone(NAVY_ROW),
                        Node { width: px(180.0, k), height: px(42.0, k), border: UiRect::all(px(1.5, k)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                        BackgroundColor(NAVY_ROW),
                        BorderColor(STEEL_BORDER),
                        BorderRadius::all(px(9.0, k)),
                    ))
                    .with_children(|b| txt(b, "玩法说明", 15.0, WHITE_SOFT, font, k));
                    ft.spawn((
                        Button,
                        Action::Gatefront(GatefrontAction::CloseModal),
                        ButtonTone(GOLD_BTN),
                        Node { width: px(220.0, k), height: px(42.0, k), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                        BackgroundColor(GOLD_BTN),
                        BorderRadius::all(px(9.0, k)),
                    ))
                    .with_children(|b| txt(b, "保存返回 »", 16.0, GOLD_INK, font, k));
                });
        });
    });
}

fn build_codex_modal(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, k: f32) {
    let modal = spawn_modal_shell(parent, 1020.0, 628.0, "ARMORY", "装备与突破卡图鉴（18 张）", font, k);
    parent.commands().entity(modal).with_children(|m| {
        m.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(22.0, k),
            right: px(22.0, k),
            top: px(76.0, k),
            bottom: px(16.0, k),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            row_gap: px(10.0, k),
            ..default()
        })
        .with_children(|body| {
            body.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Column, row_gap: px(7.0, k), ..default() })
                .with_children(|rows| {
                    for chunk in GatefrontCard::ALL.chunks(3) {
                        rows.spawn(Node { width: Val::Percent(100.0), column_gap: px(9.0, k), ..default() })
                            .with_children(|r| {
                                for &c in chunk {
                                    let rcol = match c.rarity() {
                                        CardRarity::Legendary => GOLD_BRIGHT,
                                        CardRarity::Epic => Color::srgb(0.84, 0.66, 1.0),
                                        CardRarity::Rare => CYAN_BRIGHT,
                                    };
                                    r.spawn((
                                        Node {
                                            flex_grow: 1.0,
                                            flex_basis: Val::Px(0.0),
                                            height: px(72.0, k),
                                            padding: UiRect::axes(px(10.0, k), px(7.0, k)),
                                            flex_direction: FlexDirection::Column,
                                            justify_content: JustifyContent::SpaceBetween,
                                            border: UiRect::all(px(1.0, k)),
                                            ..default()
                                        },
                                        BackgroundColor(NAVY_ROW),
                                        BorderColor(STEEL_BORDER),
                                        BorderRadius::all(px(8.0, k)),
                                    ))
                                    .with_children(|item| {
                                        item.spawn(Node { width: Val::Percent(100.0), justify_content: JustifyContent::SpaceBetween, ..default() })
                                            .with_children(|top| {
                                                txt(top, c.title(), 13.0, GOLD_BRIGHT, font, k);
                                                txt(top, c.rarity().label(), 11.0, rcol, font, k);
                                            });
                                        txt(item, c.short_desc(), 10.5, WHITE_SOFT, font, k);
                                    });
                                }
                            });
                    }
                });
            body.spawn((
                Button,
                Action::Gatefront(GatefrontAction::OpenModal(GatefrontModal::Records)),
                ButtonTone(GOLD_BTN),
                Node { width: px(220.0, k), height: px(42.0, k), align_self: AlignSelf::Center, align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                BackgroundColor(GOLD_BTN),
                BorderRadius::all(px(9.0, k)),
            ))
            .with_children(|b| txt(b, "返回 »", 16.0, GOLD_INK, font, k));
        });
    });
}

fn build_nick_modal(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    font: &Handle<Font>,
    k: f32,
) {
    let modal = spawn_modal_shell(parent, 480.0, 340.0, "PROFILE", "选择队长代号", font, k);
    parent.commands().entity(modal).with_children(|m| {
        m.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(24.0, k),
            right: px(24.0, k),
            top: px(82.0, k),
            bottom: px(18.0, k),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            row_gap: px(12.0, k),
            ..default()
        })
        .with_children(|body| {
            txt(body, format!("当前代号：{}", gf.save.display_nick()), 14.0, CYAN_SOFT, font, k);
            body.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Column, row_gap: px(10.0, k), ..default() })
                .with_children(|grid| {
                    for chunk in PRESET_CALLSIGNS.chunks(3) {
                        grid.spawn(Node { width: Val::Percent(100.0), column_gap: px(10.0, k), ..default() })
                            .with_children(|row| {
                                for &name in chunk {
                                    let idx = PRESET_CALLSIGNS.iter().position(|&n| n == name).unwrap_or(0);
                                    let active = gf.save.display_nick() == name;
                                    row.spawn((
                                        Button,
                                        Action::Gatefront(GatefrontAction::SetNickPreset(idx)),
                                        ButtonTone(if active { GOLD_BTN } else { NAVY_ROW }),
                                        Node { flex_grow: 1.0, height: px(46.0, k), border: UiRect::all(px(1.5, k)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                                        BackgroundColor(if active { GOLD_BTN } else { NAVY_ROW }),
                                        BorderColor(if active { GOLD_BRIGHT } else { STEEL_BORDER }),
                                        BorderRadius::all(px(8.0, k)),
                                    ))
                                    .with_children(|b| txt(b, name, 14.5, if active { GOLD_INK } else { WHITE_SOFT }, font, k));
                                }
                            });
                    }
                });
            body.spawn(Node { width: Val::Percent(100.0), column_gap: px(12.0, k), ..default() })
                .with_children(|ft| {
                    ft.spawn((
                        Button,
                        Action::Gatefront(GatefrontAction::ClearNick),
                        ButtonTone(NAVY_ROW),
                        Node { flex_grow: 1.0, height: px(42.0, k), border: UiRect::all(px(1.2, k)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                        BackgroundColor(NAVY_ROW),
                        BorderColor(STEEL_BORDER),
                        BorderRadius::all(px(8.0, k)),
                    ))
                    .with_children(|b| txt(b, "默认代号", 14.0, WHITE_SOFT, font, k));
                    ft.spawn((
                        Button,
                        Action::Gatefront(GatefrontAction::CloseModal),
                        ButtonTone(GOLD_BTN),
                        Node { flex_grow: 1.0, height: px(42.0, k), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                        BackgroundColor(GOLD_BTN),
                        BorderRadius::all(px(8.0, k)),
                    ))
                    .with_children(|b| txt(b, "完成 »", 15.0, GOLD_INK, font, k));
                });
        });
    });
}

fn build_help_modal(parent: &mut ChildSpawnerCommands, font: &Handle<Font>, k: f32) {
    let modal = spawn_modal_shell(parent, 680.0, 380.0, "GUIDE", "玩法说明", font, k);
    parent.commands().entity(modal).with_children(|m| {
        m.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(24.0, k),
            right: px(24.0, k),
            top: px(84.0, k),
            flex_direction: FlexDirection::Column,
            row_gap: px(10.0, k),
            ..default()
        })
        .with_children(|body| {
            for (t, d) in [
                ("横移与红门翻转", "左右拖动或 A/D 控制蓝隼小队，自动开火射击红门可翻转为青绿增益门！"),
                ("五类敌兵", "红甲机虫、黄金补给箱（掉盾/回血）、紫钢重盾机、突击兽（闪避+250）与悬空截击机。"),
                ("30击破超频与空袭", "每击破 30 敌触发金色超频（射速提升、+1 积分）。蓄满右下角释放战机编队轰炸！"),
                ("三大首领与三选一", "巨蟹号、铁壁号、断浪号轮番登场；击破肩炮提高胸核弱点伤害，开启宝箱三选一强化。"),
            ] {
                body.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::all(px(10.0, k)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(3.0, k),
                        border: UiRect::all(px(1.0, k)),
                        ..default()
                    },
                    BackgroundColor(NAVY_ROW),
                    BorderColor(STEEL_BORDER),
                    BorderRadius::all(px(8.0, k)),
                ))
                .with_children(|item| {
                    txt(item, t, 14.0, GOLD_BRIGHT, font, k);
                    txt(item, d, 12.5, WHITE_SOFT, font, k);
                });
            }
        });
    });
}

fn build_cards_modal(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    ga: Option<&GatefrontAssets>,
    font: &Handle<Font>,
    k: f32,
) {
    spawn_scrim(parent);

    let shell = panel(
        parent,
        (98.0, 62.0, 1372.0, 596.0),
        Color::srgba(0.025, 0.055, 0.115, 0.96),
        Color::srgba(0.22, 0.74, 0.97, 0.55),
        16.0,
        2.0,
        k,
    );
    parent.commands().entity(shell).with_children(|sh| {
        sh.spawn((
            Node {
                position_type: PositionType::Absolute,
                right: px(48.0, k),
                top: Val::Px(0.0),
                width: px(78.0, k),
                height: px(7.0, k),
                ..default()
            },
            BackgroundColor(GOLD),
            BorderRadius::bottom(px(3.0, k)),
        ));

        sh.spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::axes(px(40.0, k), px(24.0, k)),
            ..default()
        })
        .with_children(|col| {
            col.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(8.0, k),
                ..default()
            })
            .with_children(|hc| {
                hc.spawn((
                    Node {
                        padding: UiRect::axes(px(28.0, k), px(7.0, k)),
                        border: UiRect::all(px(1.5, k)),
                        ..default()
                    },
                    BackgroundColor(GOLD_BTN),
                    BorderColor(GOLD_BRIGHT),
                    BorderRadius::all(px(6.0, k)),
                ))
                .with_children(|p| {
                    txt(p, "击破首领宝箱 · 战地三选一强化", 19.0, GOLD_INK, font, k);
                });
                txt(
                    hc,
                    format!("第 {} 段 · 蓝港跨海大桥首领已击破  ·  选择 1 项强化立刻装配进入下一波", gf.bosses_defeated.max(1)),
                    13.0,
                    CYAN_SOFT,
                    font,
                    k,
                );
            });

            col.spawn(Node {
                width: Val::Percent(100.0),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: px(28.0, k),
                ..default()
            })
            .with_children(|grid| {
                for (idx, &card) in gf.card_choices.iter().enumerate() {
                    let is_leg = matches!(card.rarity(), crate::gatefront_game::CardRarity::Legendary);
                    let (acc, pill_bg, card_bg) = match card.rarity() {
                        crate::gatefront_game::CardRarity::Legendary => {
                            (GOLD, GOLD_BTN, Color::srgba(0.17, 0.11, 0.03, 0.96))
                        }
                        crate::gatefront_game::CardRarity::Epic => {
                            (VIOLET, Color::srgb(0.42, 0.13, 0.66), Color::srgba(0.05, 0.06, 0.16, 0.96))
                        }
                        crate::gatefront_game::CardRarity::Rare => {
                            (CYAN, Color::srgb(0.05, 0.31, 0.54), Color::srgba(0.03, 0.09, 0.17, 0.96))
                        }
                    };
                    grid.spawn((
                        Button,
                        Action::Gatefront(GatefrontAction::PickCard(idx)),
                        ButtonTone(card_bg),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            height: px(408.0, k),
                            border: UiRect::all(px(2.0, k)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            padding: UiRect::all(px(20.0, k)),
                            ..default()
                        },
                        BackgroundColor(card_bg),
                        BorderColor(acc),
                        BorderRadius::all(px(12.0, k)),
                    ))
                    .with_children(|c| {
                        spawn_l_brackets(c, 18.0, 2.5, 4.0, acc, k);

                        c.spawn((
                            Node { padding: UiRect::axes(px(18.0, k), px(4.0, k)), ..default() },
                            BackgroundColor(pill_bg),
                            BorderRadius::all(px(4.0, k)),
                        ))
                        .with_children(|t| {
                            txt(t, card.rarity().label(), 12.5, if is_leg { GOLD_INK } else { Color::WHITE }, font, k);
                        });

                        txt(c, card.title(), 27.0, Color::WHITE, font, k);

                        c.spawn((
                            Node {
                                width: px(96.0, k),
                                height: px(96.0, k),
                                border: UiRect::all(px(1.5, k)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.03, 0.07, 0.14, 0.92)),
                            BorderColor(acc),
                            BorderRadius::all(px(14.0, k)),
                        ))
                        .with_children(|eb| {
                            if let Some(a) = ga {
                                spawn_icon(eb, card_icon_for(card, a), 72.0, 72.0, k);
                            }
                        });

                        c.spawn(Node { column_gap: px(6.0, k), ..default() }).with_children(|pips| {
                            let owned = (usize::from(gf.card_levels[card.index()]) + 1).min(3);
                            for p in 0..3usize {
                                pips.spawn((
                                    Node { width: px(28.0, k), height: px(5.0, k), ..default() },
                                    BackgroundColor(if p < owned { acc } else { Color::srgba(1.0, 1.0, 1.0, 0.16) }),
                                    BorderRadius::all(px(2.5, k)),
                                ));
                            }
                        });

                        c.spawn(Node { column_gap: px(6.0, k), ..default() }).with_children(|st| {
                            for s in card.stats() {
                                st.spawn((
                                    Node {
                                        padding: UiRect::axes(px(9.0, k), px(4.0, k)),
                                        border: UiRect::all(px(1.0, k)),
                                        ..default()
                                    },
                                    BackgroundColor(NAVY_ROW),
                                    BorderColor(acc),
                                    BorderRadius::all(px(4.0, k)),
                                ))
                                .with_children(|sb| txt(sb, s, 12.0, WHITE_SOFT, font, k));
                            }
                        });

                        c.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(3.0, k), ..default() })
                            .with_children(|d| {
                                txt(d, card.desc_line1(), 13.0, CYAN_SOFT, font, k);
                                txt(d, card.desc_line2(), 13.0, CYAN_SOFT, font, k);
                            });

                        c.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: px(44.0, k),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(px(1.2, k)),
                                ..default()
                            },
                            BackgroundColor(if is_leg { GOLD_BTN } else { NAVY_ROW }),
                            BorderColor(if is_leg { GOLD_BRIGHT } else { STEEL_BORDER }),
                            BorderRadius::all(px(8.0, k)),
                        ))
                        .with_children(|eq| {
                            txt(
                                eq,
                                if is_leg { "推荐 · 立即装备" } else { "点击装备" },
                                15.0,
                                if is_leg { GOLD_INK } else { WHITE_SOFT },
                                font,
                                k,
                            );
                        });
                    });
                }
            });

            col.spawn(Node { column_gap: px(16.0, k), align_items: AlignItems::Center, ..default() })
                .with_children(|ft| {
                    ft.spawn((
                        Button,
                        Action::Gatefront(GatefrontAction::RefreshCards),
                        ButtonTone(NAVY_ROW),
                        Node {
                            padding: UiRect::axes(px(22.0, k), px(10.0, k)),
                            border: UiRect::all(px(1.5, k)),
                            ..default()
                        },
                        BackgroundColor(NAVY_ROW),
                        BorderColor(STEEL_BORDER),
                        BorderRadius::all(px(8.0, k)),
                    ))
                    .with_children(|r| {
                        let (lbl, col) = if gf.free_refresh_left > 0 {
                            ("免费刷新一次 (1/1)".to_string(), CYAN_BRIGHT)
                        } else if gf.save.merits >= REROLL_COST {
                            (format!("花费 {REROLL_COST} 积分换一组"), GOLD_BRIGHT)
                        } else {
                            (format!("需 {REROLL_COST} 积分刷新"), MUTED_BLUE)
                        };
                        txt(r, lbl, 13.5, col, font, k);
                    });
                    ft.spawn((
                        Node {
                            padding: UiRect::axes(px(26.0, k), px(10.0, k)),
                            border: UiRect::all(px(1.0, k)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.03, 0.08, 0.16, 0.90)),
                        BorderColor(STEEL_BORDER),
                        BorderRadius::all(px(8.0, k)),
                    ))
                    .with_children(|sb| {
                        txt(
                            sb,
                            format!(
                                "当前编制：兵团 ×{}  |  主武器：{}  |  护盾 {}  |  暴击 {}%  |  战功积分：{}",
                                gf.squad_count,
                                gf.active_weapon.name(),
                                gf.armor_pips,
                                (gf.crit_chance * 100.0).round() as u32,
                                format_comma(gf.save.merits)
                            ),
                            13.0,
                            CYAN_SOFT,
                            font,
                            k,
                        );
                    });
                });
        });
    });
}

fn build_result_modal(
    parent: &mut ChildSpawnerCommands,
    gf: &GatefrontGame,
    font: &Handle<Font>,
    k: f32,
    victory: bool,
) {
    let modal = spawn_modal_shell(
        parent,
        560.0,
        360.0,
        if victory { "STAGE CLEAR" } else { "RUN SETTLED" },
        if victory { "战役胜利 · 首领已击破" } else { "本局结算" },
        font,
        k,
    );
    parent.commands().entity(modal).with_children(|m| {
        m.spawn(Node {
            position_type: PositionType::Absolute,
            left: px(24.0, k),
            right: px(24.0, k),
            top: px(84.0, k),
            flex_direction: FlexDirection::Column,
            row_gap: px(16.0, k),
            ..default()
        })
        .with_children(|body| {
            body.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(px(16.0, k)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(4.0, k),
                    border: UiRect::all(px(1.0, k)),
                    ..default()
                },
                BackgroundColor(NAVY_ROW),
                BorderColor(if victory { GOLD } else { CRIMSON }),
                BorderRadius::all(px(10.0, k)),
            ))
            .with_children(|h| {
                txt(h, format!("得分 {}", format_comma(gf.score)), 36.0, GOLD_BRIGHT, font, k);
                txt(h, format!("本局入账 +{} 积分  ·  总积分 {}", gf.last_merits_earned, format_comma(gf.save.merits)), 14.0, CYAN_SOFT, font, k);
            });
            body.spawn(Node { width: Val::Percent(100.0), column_gap: px(14.0, k), ..default() })
                .with_children(|r| {
                    r.spawn((Button, Action::Gatefront(GatefrontAction::BackToHangar), ButtonTone(NAVY_ROW), Node { flex_grow: 1.0, height: px(48.0, k), border: UiRect::all(px(1.5, k)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }, BackgroundColor(NAVY_ROW), BorderColor(STEEL_BORDER), BorderRadius::all(px(10.0, k))))
                        .with_children(|b| txt(b, "返回首页", 16.0, WHITE_SOFT, font, k));
                    let next_act = if victory && gf.play_mode == GatefrontPlayMode::Campaign { GatefrontAction::NextStage } else { GatefrontAction::StartRun };
                    r.spawn((Button, Action::Gatefront(next_act), ButtonTone(GOLD_BTN), Node { flex_grow: 1.0, height: px(48.0, k), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() }, BackgroundColor(GOLD_BTN), BorderRadius::all(px(10.0, k))))
                        .with_children(|b| txt(b, if victory { "挑战下一关 »" } else { "再来一局 »" }, 16.0, GOLD_INK, font, k));
                });
        });
    });
}

// =========================================================================
// DIRTY-CHECKED 60 FPS HUD UPDATERS (Zero needless redraw/churn!)
// =========================================================================

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub(super) fn animate_gatefront_hud_stats(
    s: Res<Session>,
    gf_assets: Option<Res<GatefrontAssets>>,
    mut images: ResMut<Assets<Image>>,
    mut cache: Local<HudCache>,
    mut texts: ParamSet<(
        Query<(
            &mut Text,
            Has<GfHudHpText>,
            Has<GfHudDistText>,
            Has<GfHudBossCntText>,
            Has<GfHudSquadText>,
            Has<GfHudScoreText>,
            Has<GfHudLeftBreach>,
            Has<GfHudRightBreach>,
            Has<GfHudOcText>,
            Has<GfHudComboText>,
            Has<GfHudHintText>,
            Has<GfHudAirstrikeSub>,
            Has<GfHudAirstrikeLbl>,
            Has<GfHudBossHpText>,
            Has<GfHudBossBannerText>,
        )>,
        Query<(&mut Text, Has<GfHudWepStats>, Has<GfHudWepName>, Has<GfHudWepSub>), Or<(With<GfHudWepStats>, With<GfHudWepName>, With<GfHudWepSub>)>>,
    )>,
    mut bars: ParamSet<(
        Query<(&mut Node, &mut BackgroundColor), With<GfHudHpFill>>,
        Query<&mut Node, With<GfHudBossHpFill>>,
        Query<(&GfHudArmorPip, &mut BackgroundColor)>,
        Query<(&mut BackgroundColor, &mut BorderColor), With<GfHudAirstrikeBtn>>,
        Query<&mut BackgroundColor, With<GfHudOcCell>>,
        Query<&mut BackgroundColor, With<GfHudHurtOverlay>>,
        Query<&mut BackgroundColor, With<GfHudDodgeOverlay>>,
    )>,
    mut vis_set: ParamSet<(
        Query<&mut Visibility, With<GfHudComboWrap>>,
        Query<&mut Visibility, With<GfHudBossBanner>>,
        Query<&mut Visibility, With<GfHudOcAura>>,
    )>,
) {
    if s.mode != GameMode::Gatefront || s.library_open {
        return;
    }
    let gf = &s.gatefront;
    let hp_pct = ((gf.hp / gf.max_hp.max(1.0)).clamp(0.0, 1.0) * 100.0).round() as i32;
    let hp_txt = format!("{} / {}", gf.hp.ceil() as u32, gf.max_hp.ceil() as u32);
    let dist = gf.dist_traveled.round() as u32;
    let bosses = gf.bosses_defeated;
    let squad = gf.squad_count;
    let score = gf.score;
    let l_b = gf.left_breach;
    let r_b = gf.right_breach;
    let is_oc = gf.overdrive_timer > 0.05;
    let oc_key = if is_oc { -1 } else { gf.oc_kills as i32 };
    let combo = gf.combo;
    let air_pct = gf.airstrike_charge.round() as u32;
    let ready = air_pct >= 100;
    let boss_hp_pct = gf.boss.as_ref().map(|b| b.hp_percent()).unwrap_or(0);
    let banner_vis = gf.airstrike_banner_timer > 0.05 && gf.screen != GatefrontScreen::Cards;
    let hurt_q = (gf.hurt_flash * 20.0).round() as i32;
    let dodge_q = (gf.dodge_flash * 20.0).round() as i32;
    let wep_stats = format!(
        "威力 {}%  ·  射速 {}% · {:.1}/s  ·  射程 {}m",
        gf.total_damage_pct(),
        gf.total_fire_rate_pct(),
        gf.total_shots_per_sec(),
        gf.total_range_m()
    );
    let wep_name = format!("{}阶 {}", gf.gun_visual_tier() + 1, gf.active_weapon.name());
    let wep_sub = if let Some(&syn) = gf.active_synergies.last() {
        format!("共鸣 {} · ×{} {}", syn.name(), gf.current_bullets(), gf.ammo_kind.map(|(a, _)| a.name()).unwrap_or(gf.active_weapon.ammo_label()))
    } else if !gf.fused_modules.is_empty() {
        let names: Vec<&str> = gf.fused_modules.iter().take(2).map(|m| m.weapon.name()).collect();
        if let Some((ammo, r)) = gf.ammo_kind {
            format!("{} Lv.{r} · 副炮 {}", ammo.name(), names.join("/"))
        } else {
            format!("×{} · 融合 {}", gf.current_bullets(), names.join("/"))
        }
    } else if let Some((ammo, r)) = gf.ammo_kind {
        format!("×{} {} Lv.{r}", gf.current_bullets(), ammo.name())
    } else {
        format!("×{} {}", gf.current_bullets(), gf.active_weapon.ammo_label())
    };

    if cache.hp_pct != hp_pct {
        cache.hp_pct = hp_pct;
        for (mut n, mut bg) in &mut bars.p0() {
            n.width = Val::Percent(hp_pct as f32);
            bg.0 = if hp_pct < 30 { HP_LOW } else { HP_GREEN };
        }
    }
    if cache.boss_hp_pct != boss_hp_pct {
        cache.boss_hp_pct = boss_hp_pct;
        for mut n in &mut bars.p1() {
            n.width = Val::Percent(boss_hp_pct as f32);
        }
    }
    if cache.armor != gf.armor_pips {
        cache.armor = gf.armor_pips;
        for (pip, mut bg) in &mut bars.p2() {
            bg.0 = if pip.0 < gf.armor_pips {
                CYAN_BRIGHT
            } else {
                Color::srgba(1.0, 1.0, 1.0, 0.12)
            };
        }
    }
    if cache.air_pct != air_pct {
        cache.air_pct = air_pct;
        if let Some(ga) = gf_assets.as_ref() {
            if let Some(img) = images.get_mut(&ga.ico_air_ring) {
                *img = build_air_ring_image(air_pct);
            }
        }
        for (mut bg, mut bd) in &mut bars.p3() {
            *bg = BackgroundColor(if ready { Color::srgb(0.84, 0.34, 0.04) } else { NAVY_GLASS });
            *bd = BorderColor(Color::NONE);
        }
    }
    if cache.oc_key != oc_key {
        cache.oc_key = oc_key;
        for mut bg in &mut bars.p4() {
            bg.0 = if is_oc { GOLD_BTN } else { NAVY_ROW };
        }
    }
    if cache.oc_vis != is_oc {
        cache.oc_vis = is_oc;
        for mut vis in &mut vis_set.p2() {
            *vis = if is_oc { Visibility::Visible } else { Visibility::Hidden };
        }
    }
    if cache.hurt_q != hurt_q {
        cache.hurt_q = hurt_q;
        let alpha = (hurt_q as f32 / 20.0) * 0.35;
        for mut bg in &mut bars.p5() {
            bg.0 = Color::srgba(0.94, 0.22, 0.22, alpha);
        }
    }
    if cache.dodge_q != dodge_q {
        cache.dodge_q = dodge_q;
        let alpha = (dodge_q as f32 / 20.0) * 0.24;
        for mut bg in &mut bars.p6() {
            bg.0 = Color::srgba(0.22, 0.88, 1.0, alpha);
        }
    }
    if cache.combo != combo {
        cache.combo = combo;
        for mut vis in &mut vis_set.p0() {
            *vis = if combo > 1 { Visibility::Visible } else { Visibility::Hidden };
        }
    }
    if cache.banner_vis != banner_vis {
        cache.banner_vis = banner_vis;
        for mut vis in &mut vis_set.p1() {
            *vis = if banner_vis { Visibility::Visible } else { Visibility::Hidden };
        }
    }

    if cache.wep_stats != wep_stats || cache.wep_name != wep_name || cache.wep_sub != wep_sub {
        cache.wep_stats = wep_stats.clone();
        cache.wep_name = wep_name.clone();
        cache.wep_sub = wep_sub.clone();
        for (mut t, is_s, is_n, is_sub) in &mut texts.p1() {
            if is_s {
                **t = wep_stats.clone();
            } else if is_n {
                **t = wep_name.clone();
            } else if is_sub {
                **t = wep_sub.clone();
            }
        }
    }

    let need_text = cache.hp_txt != hp_txt
        || cache.dist != dist
        || cache.bosses != bosses
        || cache.squad != squad
        || cache.score != score
        || cache.l_breach != l_b
        || cache.r_breach != r_b
        || cache.sector != gf.sector
        || cache.hint != gf.hint_text
        || cache.banner_txt != gf.airstrike_banner_text;
    if !need_text {
        return;
    }
    cache.hp_txt = hp_txt.clone();
    cache.dist = dist;
    cache.bosses = bosses;
    cache.squad = squad;
    cache.score = score;
    cache.l_breach = l_b;
    cache.r_breach = r_b;
    cache.sector = gf.sector;
    cache.hint = gf.hint_text.clone();
    cache.banner_txt = gf.airstrike_banner_text.clone();

    for (
        mut t,
        is_hp,
        is_dist,
        is_bc,
        is_sq,
        is_sc,
        is_lb,
        is_rb,
        is_oc_t,
        is_cb,
        is_ht,
        is_as,
        is_al,
        is_bhp,
        is_bb,
    ) in &mut texts.p0()
    {
        if is_hp {
            **t = hp_txt.clone();
        } else if is_dist {
            **t = format!("{dist} m");
        } else if is_bc {
            **t = format!("首领 ×{bosses}");
        } else if is_sq {
            **t = if squad > 1 {
                format!("{} 士兵 · {} {}阶", squad - 1, gf.squad_rank_name(), gf.army_rank)
            } else {
                "单人作战".into()
            };
        } else if is_sc {
            **t = format!("★ {}", format_comma(score));
        } else if is_lb {
            **t = format!("左路 {l_b}/10");
        } else if is_rb {
            **t = format!("右路 {r_b}/10");
        } else if is_oc_t {
            **t = if is_oc { "超频 +1积分".into() } else { format!("击破 {}/30", gf.oc_kills) };
        } else if is_cb {
            **t = format!("{combo} 连击");
        } else if is_ht {
            **t = gf.hint_text.clone();
        } else if is_as {
            **t = format!("{air_pct}%");
        } else if is_al {
            **t = if ready { "点击释放!" } else { "火力支援" }.into();
        } else if is_bhp {
            **t = format!("{boss_hp_pct}%");
        } else if is_bb && !gf.airstrike_banner_text.is_empty() {
            **t = gf.airstrike_banner_text.clone();
        }
    }
}

#[allow(clippy::type_complexity)]
pub(super) fn animate_gatefront_hud_projections(
    s: Res<Session>,
    layout: Res<Layout>,
    ui_scale: Res<UiScale>,
    cam_q: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    mut node_set: ParamSet<(
        Query<(&mut Node, &mut Visibility), (With<GfHudTurretTag>, Without<GfHudPopup>)>,
        Query<(&mut Node, &mut Visibility), (With<GfHudTurretLine>, Without<GfHudPopup>)>,
        Query<&mut Node, (With<GfHudCoreReticle>, Without<GfHudPopup>)>,
        Query<&mut Node, (With<GfHudBossBanner>, Without<GfHudPopup>)>,
        Query<(&GfHudGateOverlay, &mut Node, &mut Visibility, &mut BackgroundColor, &mut BorderColor), Without<GfHudPopup>>,
        Query<(&GfHudGatePill, &mut BorderColor)>,
        Query<(&GfHudGatePip, &mut BackgroundColor)>,
        Query<(&GfHudGateUprightOnly, &mut Visibility), Without<GfHudPopup>>,
    )>,
    mut gate_txt: ParamSet<(
        Query<(&GfHudGateTitle, &mut Text, &mut TextFont), Without<GfHudPopup>>,
        Query<(&GfHudGateSub, &mut Text), Without<GfHudPopup>>,
    )>,
    mut popup_q: Query<
        (&GfHudPopup, &mut Node, &mut Text, &mut TextColor, &mut TextFont, &mut Visibility),
        (
            Without<GfHudTurretTag>,
            Without<GfHudTurretLine>,
            Without<GfHudCoreReticle>,
            Without<GfHudBossBanner>,
            Without<GfHudGateOverlay>,
            Without<GfHudGateUprightOnly>,
            Without<GfHudGateTitle>,
            Without<GfHudGateSub>,
        ),
    >,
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

    if let Some(boss) = gf.boss.as_ref() {
        let y0 = bridge_y(BOSS_Z);
        if let Some((gx, gy)) = to_design(Vec3::new(-2.28, y0 + 6.58, BOSS_Z + 0.94)) {
            let tag_x = (gx - 196.0).clamp(110.0, DESIGN_W - 260.0);
            let tag_y = (gy - 14.0).clamp(88.0, DESIGN_H - 120.0);
            for (mut n, mut vis) in &mut node_set.p0() {
                if boss.left_turret_hp > 0.0 {
                    n.left = px(tag_x, k);
                    n.top = px(tag_y, k);
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            for (mut n, mut vis) in &mut node_set.p1() {
                if boss.left_turret_hp > 0.0 {
                    let lx = tag_x + 108.0;
                    let lw = (gx - 12.0 - lx).max(16.0);
                    n.left = px(lx, k);
                    n.top = px(gy - 1.2, k);
                    n.width = px(lw, k);
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
        }
        if let Some((x, y)) = to_design(Vec3::new(0.0, y0 + 3.58, BOSS_Z + 1.34)) {
            for mut n in &mut node_set.p2() {
                n.left = px(x - 38.0, k);
                n.top = px(y - 38.0, k);
            }
        }
        if let Some((bx, by)) = to_design(Vec3::new(4.3, y0 + 2.4, BOSS_Z + 0.4)) {
            for mut n in &mut node_set.p3() {
                n.left = px((bx - 106.0).clamp(820.0, DESIGN_W - 240.0), k);
                n.top = px((by - 17.0).clamp(96.0, DESIGN_H - 160.0), k);
            }
        }
    }

    if gf.screen == GatefrontScreen::Battle {
        let mut active_gates: Vec<&crate::gatefront_game::GatePair> = gf
            .gates
            .iter()
            .filter(|g| g.z < SQUAD_Z - 0.8 && g.z > -38.0)
            .collect();
        active_gates.sort_by(|a, b| b.z.total_cmp(&a.z));
        active_gates.truncate(2);

        let mut used_slots = [false; 4];
        let mut floor_flags = [false; 4];
        for (pair_idx, g) in active_gates.iter().enumerate() {
            let gy = bridge_y(g.z);
            let is_floor = g.is_floor;
            for side in 0..2usize {
                let slot = pair_idx * 2 + side;
                used_slots[slot] = true;
                floor_flags[slot] = is_floor;
                let x0 = if side == 0 { -4.95 } else { 0.22 };
                let x1 = if side == 0 { -0.22 } else { 4.95 };
                let cx = (x0 + x1) * 0.5;
                let panel = if side == 0 { &g.left } else { &g.right };
                let is_red = !panel.is_blue();
                let is_blue_mult = panel.is_blue()
                    && panel.converted
                    && matches!(panel.effect, crate::gatefront_game::GateEffect::Multiply(_));
                let (fill_col, edge_col, pip_on) = if is_floor {
                    (Color::NONE, Color::NONE, Color::NONE)
                } else if is_red {
                    (Color::srgba(0.42, 0.06, 0.18, 0.78), CRIMSON, Color::srgb(0.99, 0.80, 0.84))
                } else if panel.is_weapon_gate() {
                    (Color::srgba(0.32, 0.18, 0.04, 0.82), GOLD_BRIGHT, Color::srgb(1.0, 0.94, 0.72))
                } else if panel.is_summon_gate() {
                    (Color::srgba(0.05, 0.34, 0.36, 0.84), EMERALD, Color::srgb(0.80, 1.0, 0.96))
                } else if panel.is_ammo_gate() {
                    (Color::srgba(0.18, 0.10, 0.36, 0.82), CYAN_BRIGHT, Color::srgb(0.88, 0.96, 1.0))
                } else if is_blue_mult {
                    (Color::srgba(0.05, 0.24, 0.44, 0.74), CYAN_BRIGHT, Color::srgb(0.88, 0.96, 1.0))
                } else {
                    (Color::srgba(0.04, 0.34, 0.26, 0.76), EMERALD, Color::srgb(0.82, 1.0, 0.92))
                };
                let pill_edge = if is_floor {
                    let active_lane = (side == 0 && gf.squad_x < 0.0) || (side == 1 && gf.squad_x >= 0.0);
                    if active_lane { EMERALD } else { CYAN_BRIGHT }
                } else {
                    edge_col
                };

                if is_floor {
                    let z_mid = g.z + 0.5;
                    if let (Some(cl), Some(cr), Some(cm)) = (
                        to_design(Vec3::new(x0, bridge_y(z_mid) + 0.08, z_mid)),
                        to_design(Vec3::new(x1, bridge_y(z_mid) + 0.08, z_mid)),
                        to_design(Vec3::new(cx, bridge_y(z_mid) + 0.35, z_mid)),
                    ) {
                        let gw = (cr.0 - cl.0).clamp(96.0, 340.0);
                        let gh = 92.0;
                        for (ov, mut n, mut vis, mut bg, mut bd) in &mut node_set.p4() {
                            if ov.0 == slot {
                                n.left = px(cm.0 - gw * 0.5, k);
                                n.top = px(cm.1 - gh * 0.62, k);
                                n.width = px(gw, k);
                                n.height = px(gh, k);
                                n.border = UiRect::all(px(0.0, k));
                                bg.0 = Color::NONE;
                                bd.0 = Color::NONE;
                                *vis = Visibility::Visible;
                            }
                        }
                    }
                } else if let (Some(tl), Some(tr), Some(bl)) = (
                    to_design(Vec3::new(x0, gy + 2.90, g.z)),
                    to_design(Vec3::new(x1, gy + 2.90, g.z)),
                    to_design(Vec3::new(x0, gy + 0.08, g.z)),
                ) {
                    let gw = (tr.0 - tl.0).clamp(80.0, 340.0);
                    let gh = (bl.1 - tl.1).clamp(62.0, 240.0);
                    for (ov, mut n, mut vis, mut bg, mut bd) in &mut node_set.p4() {
                        if ov.0 == slot {
                            n.left = px(tl.0, k);
                            n.top = px(tl.1, k);
                            n.width = px(gw, k);
                            n.height = px(gh, k);
                            n.border = UiRect::all(px(2.5, k));
                            bg.0 = fill_col;
                            bd.0 = edge_col;
                            *vis = Visibility::Visible;
                        }
                    }
                }

                for (pill, mut bd) in &mut node_set.p5() {
                    if pill.0 == slot {
                        bd.0 = pill_edge;
                    }
                }
                if !is_floor {
                    let ratio = panel.conversion_ratio();
                    let on_cnt = (ratio * 8.0).round() as u8;
                    for (pip, mut bg) in &mut node_set.p6() {
                        if pip.0 == slot {
                            bg.0 = if pip.1 < on_cnt { pip_on } else { Color::srgba(1.0, 1.0, 1.0, 0.22) };
                        }
                    }
                }
                let hl = panel.big_value_text();
                let hl_chars = hl.chars().count();
                let hl_size = if hl_chars >= 4 {
                    16.5 * k
                } else if hl_chars == 3 {
                    24.0 * k
                } else {
                    40.0 * k
                };
                for (tag, mut t, mut tf) in &mut gate_txt.p0() {
                    if tag.0 == slot {
                        if **t != hl {
                            **t = hl.clone();
                        }
                        tf.font_size = hl_size;
                    }
                }
                let sub = panel.badge_label_ctx(gf.gun_transformed, gf.active_weapon);
                for (tag, mut t) in &mut gate_txt.p1() {
                    if tag.0 == slot && **t != sub {
                        **t = sub.into();
                    }
                }
            }
        }
        for (ov, _, mut vis, _, _) in &mut node_set.p4() {
            if !used_slots[ov.0] && *vis != Visibility::Hidden {
                *vis = Visibility::Hidden;
            }
        }
        for (u, mut vis) in &mut node_set.p7() {
            let show = used_slots[u.0] && !floor_flags[u.0];
            let next = if show { Visibility::Inherited } else { Visibility::Hidden };
            if *vis != next {
                *vis = next;
            }
        }
    }

    // Update 10 pooled floating combat popups projected from 3D world coords
    for (tag, mut n, mut t, mut tc, mut tf, mut vis) in &mut popup_q {
        if let Some(p) = gf.popups.get(tag.0) {
            if let Some((sx, sy)) = to_design(Vec3::new(p.x, bridge_y(p.z) + p.y, p.z)) {
                let a = (p.life / p.max_life.max(0.01)).clamp(0.0, 1.0);
                let col = match p.tone {
                    PopupTone::Gold => Color::srgba(1.0, 0.90, 0.32, a),
                    PopupTone::Cyan => Color::srgba(0.45, 0.95, 1.0, a),
                    PopupTone::Green => Color::srgba(0.22, 0.98, 0.62, a),
                    PopupTone::Orange => Color::srgba(1.0, 0.62, 0.22, a),
                    PopupTone::Red => Color::srgba(1.0, 0.38, 0.44, a),
                };
                if **t != p.text {
                    **t = p.text.clone();
                }
                tc.0 = col;
                tf.font_size = (if p.big { 25.0 } else { 18.0 }) * k;
                n.left = px((sx - 56.0).clamp(40.0, DESIGN_W - 180.0), k);
                n.top = px((sy - 14.0).clamp(72.0, DESIGN_H - 96.0), k);
                *vis = Visibility::Visible;
                continue;
            }
        }
        if *vis != Visibility::Hidden {
            *vis = Visibility::Hidden;
        }
    }
}
