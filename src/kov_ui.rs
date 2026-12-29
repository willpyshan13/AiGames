//! 《三国战纪 · 风云再起（张辽版）》选将/7关UI、GPU精灵分层渲染、多层Boss血条、TIME 99、震屏与国风合成音效。

use super::*;
use crate::kov_canvas::{self, KOV_CH, KOV_CW};
use crate::kov_game::{
    KovEnemyAiState, KovGame, KovInput, KovOutcome, KovPickupKind, KovScreen, KovSfx,
};
use crate::kov_levels::{
    chapter_def, KovBossKind, KovEnemyKind, KovHeroKind, KovItemKind, KOV_DESIGN_H, KOV_DESIGN_W,
    KOV_TOTAL_CHAPTERS,
};
use bevy::image::ImageSampler;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::ui::FocusPolicy;

const MAX_POPUPS: usize = 8;
const MAX_ENEMIES: usize = 18;
const MAX_PICKUPS: usize = 12;

const BG_DARK: Color = Color::srgb(0.08, 0.04, 0.04);
const LACQUER_PANEL: Color = Color::srgba(0.14, 0.05, 0.05, 0.90);
const STEEL_BAR: Color = Color::srgba(0.16, 0.07, 0.07, 0.92);
const GOLD_RIM: Color = Color::srgba(0.95, 0.78, 0.30, 0.76);
const GOLD_TEXT: Color = Color::srgb(1.0, 0.87, 0.40);
const CRIMSON_BTN: Color = Color::srgb(0.80, 0.19, 0.13);

const BAR_TRACK: Color = Color::srgba(0.06, 0.03, 0.03, 0.82);
const BAR_CRIMSON: Color = Color::srgb(0.92, 0.24, 0.20);
const BAR_GOLD: Color = Color::srgb(0.98, 0.80, 0.22);
const BAR_GREEN: Color = Color::srgb(0.28, 0.86, 0.42);
const BAR_CYAN: Color = Color::srgb(0.24, 0.82, 0.96);

const BTN_IDLE: [Color; 6] = [
    Color::srgba(0.88, 0.34, 0.12, 0.90),
    Color::srgba(0.20, 0.44, 0.82, 0.90),
    Color::srgba(0.14, 0.52, 0.48, 0.88),
    Color::srgba(0.82, 0.16, 0.20, 0.92),
    Color::srgba(0.84, 0.62, 0.10, 0.92),
    Color::srgba(0.42, 0.24, 0.62, 0.90),
];
const BTN_ACTIVE: [Color; 6] = [
    Color::srgba(1.0, 0.54, 0.24, 0.98),
    Color::srgba(0.36, 0.62, 0.98, 0.98),
    Color::srgba(0.26, 0.74, 0.68, 0.98),
    Color::srgba(1.0, 0.32, 0.30, 0.98),
    Color::srgba(1.0, 0.84, 0.26, 0.98),
    Color::srgba(0.62, 0.38, 0.86, 0.98),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum KovAction {
    BackToLibrary,
    SelectHero(usize),
    SelectChapter(usize),
    StartSelectedChapter,
    TogglePause,
    RestartChapter,
    NextChapter,
    BackToTitle,
    CycleItem,
    CycleSword,
    SummonAlly,
    #[allow(dead_code)]
    QaShowcaseBattle,
    #[allow(dead_code)]
    QaShowcaseBoss,
    #[allow(dead_code)]
    QaForceClear,
}

#[derive(Resource, Default)]
pub(super) struct KovInputState {
    pub stick_x: f32,
    pub stick_y: f32,
    pub stick_touch: Option<u64>,
    pub stick_mouse: bool,
    pub stick_origin: Vec2,
    pub atk_touch: Option<u64>,
    pub skill_touch: Option<u64>,
    pub jump_touch: Option<u64>,
    pub super_touch: Option<u64>,
    pub burst_touch: Option<u64>,
    pub item_touch: Option<u64>,
    pub atk_mouse: bool,
    pub skill_mouse: bool,
    pub jump_mouse: bool,
    pub super_mouse: bool,
    pub burst_mouse: bool,
    pub item_mouse: bool,
    pub visual: [bool; 6], // atk, skill, jump, super, burst, item
}

#[derive(Resource)]
pub(super) struct KovAssets {
    canvas: Handle<Image>,
    buf: Vec<u8>,
    bg_title: Handle<Image>,
    bg_chapters: [Handle<Image>; 7],
    portraits: [Handle<Image>; 5],
    boss_portraits: [Handle<Image>; 7],
    // Hero sprites: [idle, attack], plus Zhang Liao walk & kick
    hero_zl_idle: Handle<Image>,
    hero_zl_walk: Handle<Image>,
    hero_zl_attack: Handle<Image>,
    hero_zl_kick: Handle<Image>,
    hero_zg_idle: Handle<Image>,
    hero_zg_attack: Handle<Image>,
    hero_zy_idle: Handle<Image>,
    hero_zy_attack: Handle<Image>,
    hero_gy_idle: Handle<Image>,
    hero_gy_attack: Handle<Image>,
    hero_dc_idle: Handle<Image>,
    hero_dc_attack: Handle<Image>,
    // Boss sprites
    boss_sunji: Handle<Image>,
    boss_xiahouyuan: Handle<Image>,
    boss_caozhang: Handle<Image>,
    boss_lubu_1: Handle<Image>,
    boss_lubu_2: Handle<Image>,
    boss_shamoke: Handle<Image>,
    boss_xuchu: Handle<Image>,
    boss_caocao: Handle<Image>,
    // Soldiers
    enemy_infantry: Handle<Image>,
    enemy_spearman: Handle<Image>,
    enemy_archer: Handle<Image>,
    enemy_heavy: Handle<Image>,
    // Ally phantoms
    ally_xiahouyuan: Handle<Image>,
    ally_lubu: Handle<Image>,
    ally_shamoke: Handle<Image>,
    // Chest & items
    chest_closed: Handle<Image>,
    item_bun: Handle<Image>,
    item_meat: Handle<Image>,
    item_qi: Handle<Image>,
    item_gold: Handle<Image>,
    item_tome: Handle<Image>,
    // Audio
    sfx_slash_light: Handle<AudioSource>,
    sfx_slash_heavy: Handle<AudioSource>,
    sfx_skill_burst: Handle<AudioSource>,
    sfx_elemental: Handle<AudioSource>,
    sfx_tome_storm: Handle<AudioSource>,
    sfx_pickup: Handle<AudioSource>,
    sfx_boss_warn: Handle<AudioSource>,
    sfx_level_up: Handle<AudioSource>,
}

#[derive(Component)] pub(super) struct KovStickBase;
#[derive(Component)] pub(super) struct KovAtkBtn;
#[derive(Component)] pub(super) struct KovSkillBtn;
#[derive(Component)] pub(super) struct KovJumpBtn;
#[derive(Component)] pub(super) struct KovSuperBtn;
#[derive(Component)] pub(super) struct KovBurstBtn;
#[derive(Component)] pub(super) struct KovItemBtn;
#[derive(Component)] pub(super) struct KovGoArrow;
#[derive(Component)] pub(super) struct KovPopupNode(usize);
#[derive(Component)] pub(super) struct KovPopupText(usize);

#[derive(Component, Clone, Copy, Debug)]
pub(super) enum KovSpriteSlot {
    Bg,
    Chest,
    Ally,
    Hero,
    Enemy(usize),
    Pickup(usize),
    TargetPortrait,
    ItemIcon,
}

#[derive(Component, Clone, Copy, Debug)]
pub(super) enum KovHudText {
    Hero,
    SwordQi,
    Target,
    Item,
    Timer,
    Combo,
}

#[derive(Component, Clone, Copy, Debug)]
pub(super) enum KovHudNode {
    HeroHpFill,
    TargetHpFill,
    StickKnob,
    ArenaShake,
}

#[derive(Component, Clone, Copy, Debug)]
pub(super) enum KovHudBg {
    HeroHpFill,
    TargetHpFill,
    TargetHpUnder,
    Btn(usize),
}

fn hero_idx(h: KovHeroKind) -> usize {
    match h {
        KovHeroKind::ZhangLiao => 0,
        KovHeroKind::ZhugeLiang => 1,
        KovHeroKind::ZhaoYun => 2,
        KovHeroKind::GuanYu => 3,
        KovHeroKind::DiaoChan => 4,
    }
}

fn boss_idx(b: KovBossKind) -> usize {
    match b {
        KovBossKind::SunJi => 0,
        KovBossKind::XiahouYuan => 1,
        KovBossKind::CaoZhang => 2,
        KovBossKind::LuBu => 3,
        KovBossKind::ShaMoKe => 4,
        KovBossKind::XuChu => 5,
        KovBossKind::CaoCao => 6,
    }
}

fn make_img(w: u32, h: u32, data: Vec<u8>) -> Image {
    let mut img = Image::new(
        Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    img
}

fn synth_kov_wav(duration: f32, f0: f32, f1: f32, noise_mix: f32, gain: f32) -> AudioSource {
    const SR: u32 = 22_050;
    let count = (duration * SR as f32).round().max(1.0) as usize;
    let mut seed: u32 = 0x7B21_4D93;
    let mut phase = 0.0_f32;
    let mut samples = Vec::with_capacity(count);
    for i in 0..count {
        let t = i as f32 / count as f32;
        let freq = f0 + (f1 - f0) * t;
        phase += std::f32::consts::TAU * freq / SR as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        let env = (i as f32 / (0.005 * SR as f32)).min(1.0) * (1.0 - t).powf(1.45);
        let wave = phase.sin() * (1.0 - noise_mix) + noise * noise_mix;
        samples.push((wave * env * gain * i16::MAX as f32) as i16);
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
    for s in samples {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    AudioSource { bytes: bytes.into() }
}

fn synth_kov_melody(notes: &[(f32, f32)], gain: f32) -> AudioSource {
    const SR: u32 = 22_050;
    let total: usize = notes.iter().map(|(_, d)| (d * SR as f32).round().max(1.0) as usize).sum();
    let mut phase = 0.0_f32;
    let mut samples = Vec::with_capacity(total);
    for &(freq, dur) in notes {
        let count = (dur * SR as f32).round().max(1.0) as usize;
        for i in 0..count {
            let t = i as f32 / count as f32;
            phase += std::f32::consts::TAU * freq / SR as f32;
            let wave = phase.sin() * 0.78 + (phase * 2.0).sin() * 0.22;
            let env = (i as f32 / (0.005 * SR as f32)).min(1.0) * (1.0 - t * 0.70);
            samples.push((wave * env * gain * i16::MAX as f32) as i16);
        }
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
    for s in samples { bytes.extend_from_slice(&s.to_le_bytes()); }
    AudioSource { bytes: bytes.into() }
}

pub(super) fn setup_kov_assets(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<Assets<AudioSource>>,
    asset_server: Res<AssetServer>,
) {
    let buf = vec![0u8; (KOV_CW * KOV_CH * 4) as usize];
    let canvas = images.add(make_img(KOV_CW, KOV_CH, buf.clone()));
    let ld = |p: &str| asset_server.load(p.to_string());
    commands.insert_resource(KovAssets {
        canvas,
        buf,
        bg_title: ld("kov/bg_title.webp"),
        bg_chapters: [
            ld("kov/bg_ch_1.webp"),
            ld("kov/bg_ch_2.webp"),
            ld("kov/bg_ch_3.webp"),
            ld("kov/bg_ch_4.webp"),
            ld("kov/bg_ch_5.webp"),
            ld("kov/bg_ch_6.webp"),
            ld("kov/bg_ch_7.webp"),
        ],
        portraits: [
            ld("kov/portrait_zhangliao.webp"),
            ld("kov/portrait_zhugeliang.webp"),
            ld("kov/portrait_zhaoyun.webp"),
            ld("kov/portrait_guanyu.webp"),
            ld("kov/portrait_diaochan.webp"),
        ],
        boss_portraits: [
            ld("kov/portrait_boss_sunji.webp"),
            ld("kov/portrait_boss_xiahouyuan.webp"),
            ld("kov/portrait_boss_caozhang.webp"),
            ld("kov/portrait_boss_lubu.webp"),
            ld("kov/portrait_boss_shamoke.webp"),
            ld("kov/portrait_boss_xuchu.webp"),
            ld("kov/portrait_boss_caocao.webp"),
        ],
        hero_zl_idle: ld("kov/hero_zhangliao_idle.webp"),
        hero_zl_walk: ld("kov/hero_zhangliao_walk.webp"),
        hero_zl_attack: ld("kov/hero_zhangliao_attack.webp"),
        hero_zl_kick: ld("kov/hero_zhangliao_kick.webp"),
        hero_zg_idle: ld("kov/hero_zhugeliang_idle.webp"),
        hero_zg_attack: ld("kov/hero_zhugeliang_attack.webp"),
        hero_zy_idle: ld("kov/hero_zhaoyun_idle.webp"),
        hero_zy_attack: ld("kov/hero_zhaoyun_attack.webp"),
        hero_gy_idle: ld("kov/hero_guanyu_idle.webp"),
        hero_gy_attack: ld("kov/hero_guanyu_attack.webp"),
        hero_dc_idle: ld("kov/hero_diaochan_idle.webp"),
        hero_dc_attack: ld("kov/hero_diaochan_attack.webp"),
        boss_sunji: ld("kov/boss_sunji_1.webp"),
        boss_xiahouyuan: ld("kov/boss_xiahouyuan_1.webp"),
        boss_caozhang: ld("kov/boss_caozhang_1.webp"),
        boss_lubu_1: ld("kov/boss_lubu_1.webp"),
        boss_lubu_2: ld("kov/boss_lubu_2.webp"),
        boss_shamoke: ld("kov/boss_shamoke_1.webp"),
        boss_xuchu: ld("kov/boss_xuchu_1.webp"),
        boss_caocao: ld("kov/boss_caocao_1.webp"),
        enemy_infantry: ld("kov/enemy_infantry_1.webp"),
        enemy_spearman: ld("kov/enemy_spearman_1.webp"),
        enemy_archer: ld("kov/enemy_archer_1.webp"),
        enemy_heavy: ld("kov/enemy_heavy_1.webp"),
        ally_xiahouyuan: ld("kov/ally_xiahouyuan.webp"),
        ally_lubu: ld("kov/ally_lubu.webp"),
        ally_shamoke: ld("kov/ally_shamoke.webp"),
        chest_closed: ld("kov/chest_closed.webp"),
        item_bun: ld("kov/item_bun.webp"),
        item_meat: ld("kov/item_meat.webp"),
        item_qi: ld("kov/item_qi.webp"),
        item_gold: ld("kov/item_gold.webp"),
        item_tome: ld("kov/item_tome.webp"),
        sfx_slash_light: audio.add(synth_kov_wav(0.08, 620.0, 220.0, 0.42, 0.36)),
        sfx_slash_heavy: audio.add(synth_kov_wav(0.18, 260.0, 62.0, 0.58, 0.54)),
        sfx_skill_burst: audio.add(synth_kov_melody(&[(523.0, 0.055), (587.0, 0.055), (659.0, 0.055), (784.0, 0.09)], 0.36)),
        sfx_elemental: audio.add(synth_kov_wav(0.16, 860.0, 310.0, 0.48, 0.40)),
        sfx_tome_storm: audio.add(synth_kov_wav(0.38, 180.0, 48.0, 0.80, 0.60)),
        sfx_pickup: audio.add(synth_kov_wav(0.16, 520.0, 980.0, 0.06, 0.36)),
        sfx_boss_warn: audio.add(synth_kov_wav(0.26, 220.0, 165.0, 0.16, 0.46)),
        sfx_level_up: audio.add(synth_kov_melody(&[(523.0, 0.07), (587.0, 0.07), (659.0, 0.07), (784.0, 0.07), (880.0, 0.14)], 0.34)),
    });
}

fn item_icon(a: &KovAssets, kind: KovItemKind) -> Handle<Image> {
    match kind {
        KovItemKind::SteamedBun => a.item_bun.clone(),
        KovItemKind::FireTome | KovItemKind::RainTome | KovItemKind::ThunderTome => a.item_tome.clone(),
        KovItemKind::InvisCloak | KovItemKind::ThunderHammer | KovItemKind::RecruitScroll => a.item_qi.clone(),
    }
}

fn hero_sprite_spec(a: &KovAssets, g: &KovGame) -> (Handle<Image>, f32, f32, f32) {
    // Returns (handle, disp_w, disp_h, foot_frac) in design coordinates (1568x720)
    let h = &g.hero;
    let attacking = h.atk_t > 0.0 || h.skill_t > 0.0 || h.super_t > 0.0;
    let kicking = h.dash_skill_t > 0.0 || (h.z > 12.0 && h.skill_t > 0.0);
    let moving = h.vx.abs() > 20.0 || h.vy.abs() > 20.0;
    let stride = moving && ((g.time * 10.0).sin() > 0.0);
    match h.kind {
        KovHeroKind::ZhangLiao => {
            if kicking {
                (a.hero_zl_kick.clone(), 272.0, 238.0, 16.0 / 210.0)
            } else if attacking {
                (a.hero_zl_attack.clone(), 272.0, 238.0, 12.0 / 210.0)
            } else if stride {
                (a.hero_zl_walk.clone(), 272.0, 238.0, 12.0 / 210.0)
            } else {
                (a.hero_zl_idle.clone(), 272.0, 238.0, 12.0 / 210.0)
            }
        }
        KovHeroKind::ZhugeLiang => {
            if attacking {
                (a.hero_zg_attack.clone(), 268.0, 234.0, 12.0 / 210.0)
            } else {
                (a.hero_zg_idle.clone(), 268.0, 234.0, 12.0 / 210.0)
            }
        }
        KovHeroKind::ZhaoYun => {
            if attacking {
                (a.hero_zy_attack.clone(), 300.0, 236.0, 12.0 / 210.0)
            } else {
                (a.hero_zy_idle.clone(), 290.0, 236.0, 12.0 / 210.0)
            }
        }
        KovHeroKind::GuanYu => {
            if attacking {
                (a.hero_gy_attack.clone(), 306.0, 254.0, 12.0 / 224.0)
            } else {
                (a.hero_gy_idle.clone(), 280.0, 254.0, 12.0 / 224.0)
            }
        }
        KovHeroKind::DiaoChan => {
            if attacking || kicking {
                (a.hero_dc_attack.clone(), 278.0, 234.0, 14.0 / 210.0)
            } else {
                (a.hero_dc_idle.clone(), 268.0, 234.0, 12.0 / 210.0)
            }
        }
    }
}

fn enemy_sprite_spec(a: &KovAssets, kind: KovEnemyKind, boss: Option<KovBossKind>, ai: KovEnemyAiState) -> (Handle<Image>, f32, f32, f32) {
    match boss {
        Some(KovBossKind::SunJi) => (a.boss_sunji.clone(), 312.0, 278.0, 12.0 / 240.0),
        Some(KovBossKind::XiahouYuan) => (a.boss_xiahouyuan.clone(), 338.0, 290.0, 12.0 / 240.0),
        Some(KovBossKind::CaoZhang) => (a.boss_caozhang.clone(), 342.0, 292.0, 12.0 / 240.0),
        Some(KovBossKind::LuBu) => {
            let active = matches!(ai, KovEnemyAiState::Windup | KovEnemyAiState::Charge | KovEnemyAiState::AirSlam | KovEnemyAiState::Spin);
            let h = if active { a.boss_lubu_2.clone() } else { a.boss_lubu_1.clone() };
            (h, 382.0, 318.0, 12.0 / 250.0)
        }
        Some(KovBossKind::ShaMoKe) => (a.boss_shamoke.clone(), 356.0, 300.0, 12.0 / 244.0),
        Some(KovBossKind::XuChu) => (a.boss_xuchu.clone(), 376.0, 308.0, 12.0 / 246.0),
        Some(KovBossKind::CaoCao) => (a.boss_caocao.clone(), 348.0, 302.0, 12.0 / 244.0),
        None => match kind {
            KovEnemyKind::Infantry => (a.enemy_infantry.clone(), 250.0, 214.0, 12.0 / 196.0),
            KovEnemyKind::Spearman => (a.enemy_spearman.clone(), 272.0, 214.0, 12.0 / 196.0),
            KovEnemyKind::Archer => (a.enemy_archer.clone(), 258.0, 214.0, 12.0 / 196.0),
            KovEnemyKind::HeavyGuard => (a.enemy_heavy.clone(), 278.0, 232.0, 12.0 / 204.0),
            KovEnemyKind::Boss => (a.boss_lubu_1.clone(), 382.0, 318.0, 12.0 / 250.0),
        },
    }
}

fn ally_sprite(a: &KovAssets, bk: KovBossKind) -> Handle<Image> {
    match bk {
        KovBossKind::LuBu => a.ally_lubu.clone(),
        KovBossKind::ShaMoKe => a.ally_shamoke.clone(),
        _ => a.ally_xiahouyuan.clone(),
    }
}

fn pickup_sprite(a: &KovAssets, kind: KovPickupKind) -> Handle<Image> {
    match kind {
        KovPickupKind::SteamedBun => a.item_bun.clone(),
        KovPickupKind::RoastMeat => a.item_meat.clone(),
        KovPickupKind::QiOrb => a.item_qi.clone(),
        KovPickupKind::GoldIngot => a.item_gold.clone(),
        KovPickupKind::RandomTome => a.item_tome.clone(),
    }
}

pub(super) fn apply_kov_action(s: &mut Session, act: KovAction) {
    let g = &mut s.kov;
    match act {
        KovAction::BackToLibrary => { s.library_open = true; s.world_dirty = true; s.ui_dirty = true; return; }
        KovAction::SelectHero(i) => g.select_hero(i),
        KovAction::SelectChapter(i) => g.select_chapter(i),
        KovAction::StartSelectedChapter => { let ch = g.save.selected_chapter; g.start_chapter(ch); }
        KovAction::TogglePause => g.toggle_pause(),
        KovAction::RestartChapter => { let ch = g.chapter_idx; g.start_chapter(ch); }
        KovAction::NextChapter => g.next_chapter(),
        KovAction::BackToTitle => g.back_to_title(),
        KovAction::CycleItem => {
            g.active_item_idx = (g.active_item_idx + 1) % KovItemKind::ALL.len();
            return;
        }
        KovAction::CycleSword => {
            g.cycle_sword();
            return;
        }
        KovAction::SummonAlly => {
            g.summon_ally();
            return;
        }
        KovAction::QaShowcaseBattle => g.qa_setup_battle_showcase(),
        KovAction::QaShowcaseBoss => g.qa_setup_boss_showcase(),
        KovAction::QaForceClear => g.qa_force_clear(),
    }
    if g.dirty_save { g.dirty_save = false; s.persist_kov(); }
    s.ui_dirty = true;
}

pub(super) fn update_kov_camera(camera: &mut Camera, projection: &mut Projection, transform: &mut Transform, ambient: &mut AmbientLight) {
    camera.viewport = None;
    camera.clear_color = ClearColorConfig::Custom(BG_DARK);
    ambient.color = Color::WHITE;
    ambient.brightness = 320.0;
    *projection = Projection::Perspective(PerspectiveProjection { fov: 0.58, near: 0.5, far: 120.0, ..default() });
    *transform = Transform::from_xyz(0.0, 2.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn kov_input(
    mut commands: Commands,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    stick_base_q: Query<(&ComputedNode, &GlobalTransform), With<KovStickBase>>,
    btns_q: Query<(Option<&KovAtkBtn>, Option<&KovSkillBtn>, Option<&KovJumpBtn>, Option<&KovSuperBtn>, Option<&KovBurstBtn>, Option<&KovItemBtn>, &ComputedNode, &GlobalTransform), Or<(With<KovAtkBtn>, With<KovSkillBtn>, With<KovJumpBtn>, With<KovSuperBtn>, With<KovBurstBtn>, With<KovItemBtn>)>>,
    assets: Option<Res<KovAssets>>,
    mut st: ResMut<KovInputState>,
    mut session: ResMut<Session>,
) {
    if session.mode != GameMode::KnightsOfValour || session.library_open {
        *st = KovInputState::default();
        return;
    }
    let dt = time.delta_secs();
    if session.kov.screen == KovScreen::Title {
        session.kov.time += dt;
        *st = KovInputState::default();
        return;
    }
    let mut mx = 0.0_f32;
    let mut my = 0.0_f32;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { mx -= 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { mx += 1.0; }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { my -= 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { my += 1.0; }

    let playing = session.kov.screen == KovScreen::Playing && !session.kov.paused;
    let mut sx = 0.0_f32; let mut sy = 0.0_f32;
    let mut edge = [false; 6];
    let hit = |p: Vec2, n: &ComputedNode, tf: &GlobalTransform| {
        let r = n.size().x.max(n.size().y) * 0.5;
        r > 1.0 && (p - tf.translation().truncate()).length() <= r * 1.10
    };
    if playing {
        if let Ok(window) = windows.single() {
            let ww = window.width(); let wh = window.height(); let factor = window.scale_factor();
            if st.stick_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.stick_touch = None; }
            if st.atk_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.atk_touch = None; }
            if st.skill_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.skill_touch = None; }
            if st.jump_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.jump_touch = None; }
            if st.super_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.super_touch = None; }
            if st.burst_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.burst_touch = None; }
            if st.item_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.item_touch = None; }
            let base = stick_base_q.single().ok().map(|(n, tf)| (tf.translation().truncate(), n.size().x.max(n.size().y) * 0.5));
            for t in touches.iter_just_pressed() {
                let tid = t.id(); let p = t.position(); let pp = p * factor;
                let mut matched = false;
                for (a, sk, j, sp, bu, it, n, tf) in &btns_q {
                    if Some(tid) != st.stick_touch && hit(pp, n, tf) {
                        if a.is_some() { st.atk_touch = Some(tid); edge[0] = true; }
                        else if sk.is_some() { st.skill_touch = Some(tid); edge[1] = true; }
                        else if j.is_some() { st.jump_touch = Some(tid); edge[2] = true; }
                        else if sp.is_some() { st.super_touch = Some(tid); edge[3] = true; }
                        else if bu.is_some() { st.burst_touch = Some(tid); edge[4] = true; }
                        else if it.is_some() { st.item_touch = Some(tid); edge[5] = true; }
                        matched = true;
                        break;
                    }
                }
                if !matched && p.x < ww * 0.45 && p.y > wh * 0.14 && st.stick_touch.is_none() {
                    st.stick_touch = Some(tid);
                    st.stick_origin = base.filter(|(c, r)| (pp - *c).length() <= *r * 1.25).map(|(c, _)| c / factor).unwrap_or(p);
                }
            }
            if let Some(tid) = st.stick_touch {
                if let Some(t) = touches.get_pressed(tid) {
                    let d = (t.position() - st.stick_origin).clamp_length_max(64.0) / 64.0;
                    if d.length() > 0.12 { sx = d.x; sy = d.y; }
                }
            }
            if touches.iter().next().is_none() {
                if let Some(cursor) = window.cursor_position() {
                    if mouse.just_pressed(MouseButton::Left) {
                        let cp = cursor * factor;
                        let mut matched = false;
                        for (a, sk, j, sp, bu, it, n, tf) in &btns_q {
                            if hit(cp, n, tf) {
                                if a.is_some() { st.atk_mouse = true; edge[0] = true; }
                                else if sk.is_some() { st.skill_mouse = true; edge[1] = true; }
                                else if j.is_some() { st.jump_mouse = true; edge[2] = true; }
                                else if sp.is_some() { st.super_mouse = true; edge[3] = true; }
                                else if bu.is_some() { st.burst_mouse = true; edge[4] = true; }
                                else if it.is_some() { st.item_mouse = true; edge[5] = true; }
                                matched = true;
                                break;
                            }
                        }
                        if !matched && cursor.x < ww * 0.45 && cursor.y > wh * 0.14 {
                            st.stick_mouse = true;
                            st.stick_origin = base.filter(|(c, r)| (cp - *c).length() <= *r * 1.25).map(|(c, _)| c / factor).unwrap_or(cursor);
                        }
                    }
                    if st.stick_mouse && mouse.pressed(MouseButton::Left) {
                        let d = (cursor - st.stick_origin).clamp_length_max(64.0) / 64.0;
                        if d.length() > 0.12 { sx = d.x; sy = d.y; }
                    }
                }
                if !mouse.pressed(MouseButton::Left) {
                    st.stick_mouse = false; st.atk_mouse = false; st.skill_mouse = false; st.jump_mouse = false; st.super_mouse = false; st.burst_mouse = false; st.item_mouse = false;
                }
            }
        }
    } else {
        *st = KovInputState::default();
    }
    st.stick_x = sx; st.stick_y = sy;
    st.visual = [
        st.atk_touch.is_some() || st.atk_mouse,
        st.skill_touch.is_some() || st.skill_mouse,
        st.jump_touch.is_some() || st.jump_mouse,
        st.super_touch.is_some() || st.super_mouse,
        st.burst_touch.is_some() || st.burst_mouse,
        st.item_touch.is_some() || st.item_mouse,
    ];
    if mx.abs() < 0.01 && my.abs() < 0.01 { mx = sx; my = sy; }
    if keys.just_pressed(KeyCode::KeyP) && session.kov.screen == KovScreen::Playing {
        apply_kov_action(&mut session, KovAction::TogglePause);
        return;
    }

    let prev_out = session.kov.outcome;
    let prev_ally = session.kov.ally;
    session.kov.step(dt, KovInput {
        move_x: mx,
        move_y: my,
        atk_pressed: keys.just_pressed(KeyCode::KeyJ) || keys.just_pressed(KeyCode::KeyZ) || edge[0],
        atk_held: keys.pressed(KeyCode::KeyJ) || keys.pressed(KeyCode::KeyZ) || st.visual[0],
        skill_pressed: keys.just_pressed(KeyCode::KeyI) || keys.just_pressed(KeyCode::KeyC) || edge[1],
        jump_pressed: keys.just_pressed(KeyCode::KeyK) || keys.just_pressed(KeyCode::KeyX) || keys.just_pressed(KeyCode::Space) || edge[2],
        super_pressed: keys.just_pressed(KeyCode::KeyU) || keys.just_pressed(KeyCode::KeyL) || edge[3],
        burst_pressed: keys.just_pressed(KeyCode::KeyO) || keys.just_pressed(KeyCode::KeyB) || edge[4],
        item_use_pressed: keys.just_pressed(KeyCode::KeyE) || edge[5],
        item_cycle_pressed: keys.just_pressed(KeyCode::KeyQ),
        ally_summon_pressed: keys.just_pressed(KeyCode::KeyR),
        sword_cycle_pressed: keys.just_pressed(KeyCode::KeyT) || keys.just_pressed(KeyCode::Tab),
    });
    if let Some(ref a) = assets {
        let mut played = 0usize;
        for ev in session.kov.sfx_queue.drain(..) {
            if played >= 3 {
                break;
            }
            let (h, vol) = match ev {
                KovSfx::SlashLight => (a.sfx_slash_light.clone(), 0.28),
                KovSfx::SlashHeavy => (a.sfx_slash_heavy.clone(), 0.36),
                KovSfx::SkillBurst => (a.sfx_skill_burst.clone(), 0.34),
                KovSfx::Elemental => (a.sfx_elemental.clone(), 0.30),
                KovSfx::TomeStorm => (a.sfx_tome_storm.clone(), 0.40),
                KovSfx::Pickup => (a.sfx_pickup.clone(), 0.28),
                KovSfx::BossWarn => (a.sfx_boss_warn.clone(), 0.34),
                KovSfx::LevelUp => (a.sfx_level_up.clone(), 0.34),
            };
            play_sound(&mut commands, h, vol);
            played += 1;
        }
    } else {
        session.kov.sfx_queue.clear();
    }
    if session.kov.dirty_save { session.kov.dirty_save = false; session.persist_kov(); }
    if session.kov.outcome != prev_out || session.kov.ally != prev_ally { session.ui_dirty = true; }
}

fn bar_layer_colors(layer: u8) -> (Color, Color) {
    match layer {
        0 => (BAR_CRIMSON, BAR_TRACK),
        1 => (BAR_GOLD, BAR_CRIMSON),
        2 => (BAR_GREEN, BAR_GOLD),
        _ => (BAR_CYAN, BAR_GREEN),
    }
}

fn y_z_index(y: f32) -> ZIndex {
    ZIndex((y.clamp(0.0, 800.0) as i32) + 20)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync_kov_canvas(
    session: Res<Session>,
    st: Res<KovInputState>,
    assets: Option<ResMut<KovAssets>>,
    mut images: ResMut<Assets<Image>>,
    mut ui_set: ParamSet<(
        Query<(&KovHudText, &mut Text, &mut Visibility)>,
        Query<(&KovHudNode, &mut Node), (Without<KovSpriteSlot>, Without<KovPopupNode>)>,
        Query<(&KovHudBg, &mut BackgroundColor)>,
        Query<(&KovPopupNode, &mut Node, &mut Visibility), (Without<KovSpriteSlot>, Without<KovHudNode>)>,
        Query<(&KovPopupText, &mut Text, &mut TextColor), Without<KovHudText>>,
        Query<&mut Visibility, (With<KovGoArrow>, Without<KovHudText>, Without<KovPopupNode>, Without<KovSpriteSlot>)>,
        Query<(&KovSpriteSlot, &mut Node, &mut ImageNode, &mut Visibility, &mut ZIndex)>,
    )>,
) {
    if session.mode != GameMode::KnightsOfValour || session.library_open { return; }
    let Some(mut assets) = assets else { return; };
    let g = &session.kov;
    if g.screen == KovScreen::Title {
        return;
    }

    kov_canvas::render_kov_canvas_layered(g, &mut assets.buf, true);
    if let Some(img) = images.get_mut(&assets.canvas) {
        if let Some(ref mut d) = img.data {
            if d.len() == assets.buf.len() { d.copy_from_slice(&assets.buf); }
        }
    }

    let orbs = (g.hero.qi / 100.0).floor().clamp(0.0, 4.0) as usize;
    let qi_str = format!("{}{}", "●".repeat(orbs), "○".repeat(4 - orbs));
    let timer_int = g.stage_timer.ceil().clamp(0.0, 99.0) as u32;
    let (layer, fill) = g.target_bar_layer_and_fill();
    let (fill_col, under_col) = bar_layer_colors(layer);
    let target_label = if g.last_target_name.is_empty() {
        format!("{} {}", g.def.code, g.def.name)
    } else if g.last_target_is_boss && g.last_target_ratio > 0.0 {
        format!("{} ×{}", g.last_target_name, layer + 1)
    } else {
        g.last_target_name.clone()
    };

    for (tag, mut t, mut vis) in &mut ui_set.p0() {
        match tag {
            KovHudText::Hero => t.0 = format!("{} Lv.{} ×{}", g.hero.kind.name(), g.hero.level, g.hero.lives),
            KovHudText::SwordQi => t.0 = format!("{} 気{qi_str}", g.hero.sword.label()),
            KovHudText::Target => t.0 = target_label.clone(),
            KovHudText::Item => t.0 = format!("{}×{}", g.active_item().label(), g.active_item_count()),
            KovHudText::Timer => t.0 = format!("TIME {timer_int:02}"),
            KovHudText::Combo => {
                if g.hit_combo >= 2 {
                    t.0 = format!("{} HIT!", g.hit_combo);
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }

    let (sh_x, sh_y) = if g.screen_shake > 0.2 {
        ((g.time * 68.0).sin() * g.screen_shake, (g.time * 92.0).cos() * g.screen_shake * 0.65)
    } else {
        (0.0, 0.0)
    };
    let hp_pct = (g.hero.hp / g.hero.max_hp.max(1.0) * 100.0).clamp(0.0, 100.0);
    let tgt_pct = (fill * 100.0).clamp(0.0, 100.0);
    for (tag, mut n) in &mut ui_set.p1() {
        match tag {
            KovHudNode::HeroHpFill => n.width = Val::Percent(hp_pct),
            KovHudNode::TargetHpFill => n.width = Val::Percent(tgt_pct),
            KovHudNode::StickKnob => { n.left = Val::Px(st.stick_x * 36.0); n.top = Val::Px(st.stick_y * 36.0); }
            KovHudNode::ArenaShake => { n.left = Val::Px(sh_x); n.top = Val::Px(sh_y); }
        }
    }

    let low_hp = g.hero.hp / g.hero.max_hp.max(1.0) < 0.25 && (g.time * 12.0).sin() > 0.0;
    for (tag, mut bg) in &mut ui_set.p2() {
        match *tag {
            KovHudBg::HeroHpFill => bg.0 = if low_hp { Color::srgb(1.0, 0.36, 0.16) } else { BAR_GREEN },
            KovHudBg::TargetHpFill => bg.0 = fill_col,
            KovHudBg::TargetHpUnder => bg.0 = under_col,
            KovHudBg::Btn(i) => {
                let idx = i.min(5);
                bg.0 = if st.visual[idx] { BTN_ACTIVE[idx] } else { BTN_IDLE[idx] };
            }
        }
    }

    for (tag, mut node, mut vis) in &mut ui_set.p3() {
        if let Some(p) = g.popups.get(tag.0) {
            node.left = Val::Percent(((p.x - g.cam_x) / KOV_DESIGN_W * 100.0 - 7.5).clamp(2.0, 74.0));
            node.top = Val::Percent(((p.y - p.z - 84.0) / KOV_DESIGN_H * 100.0).clamp(11.0, 78.0));
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for (tag, mut txt, mut col) in &mut ui_set.p4() {
        if let Some(p) = g.popups.get(tag.0) {
            txt.0 = p.text.clone();
            col.0 = Color::srgba(
                p.color[0] as f32 / 255.0,
                p.color[1] as f32 / 255.0,
                p.color[2] as f32 / 255.0,
                (1.0 - p.age / p.max_age).clamp(0.18, 1.0),
            );
        }
    }

    let show_go = g.go_arrow_t > 0.0 && (g.time * 6.0).sin() > -0.2;
    for mut v in &mut ui_set.p5() {
        *v = if show_go { Visibility::Visible } else { Visibility::Hidden };
    }

    // Update unified GPU Sprite layer pool
    let max_scroll = (g.def.world_w - KOV_DESIGN_W).max(1.0);
    let scroll_pct = (g.cam_x / max_scroll).clamp(0.0, 1.0) * 14.0;
    let live_enemies: Vec<_> = g.enemies.iter().filter(|e| e.alive).collect();
    let live_pickups: Vec<_> = g.pickups.iter().filter(|p| p.alive).collect();

    for (slot, mut node, mut img, mut vis, mut zidx) in &mut ui_set.p6() {
        match *slot {
            KovSpriteSlot::Bg => {
                img.image = assets.bg_chapters[g.chapter_idx.min(6)].clone();
                node.left = Val::Percent(-scroll_pct);
                node.width = Val::Percent(116.0);
                *vis = Visibility::Visible;
                *zidx = ZIndex(0);
            }
            KovSpriteSlot::Chest => {
                if g.def.secret_sword.is_some() && !g.secret_chest_open {
                    let sx = g.def.secret_x - g.cam_x;
                    if sx > -120.0 && sx < KOV_DESIGN_W + 120.0 {
                        let cw = 104.0;
                        let ch = 84.0;
                        node.left = Val::Percent((sx - cw * 0.5) / KOV_DESIGN_W * 100.0);
                        node.top = Val::Percent((460.0 - ch * 0.88) / KOV_DESIGN_H * 100.0);
                        node.width = Val::Percent(cw / KOV_DESIGN_W * 100.0);
                        node.height = Val::Percent(ch / KOV_DESIGN_H * 100.0);
                        img.image = assets.chest_closed.clone();
                        img.color = Color::WHITE;
                        *vis = Visibility::Visible;
                        *zidx = y_z_index(456.0);
                    } else {
                        *vis = Visibility::Hidden;
                    }
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            KovSpriteSlot::Ally => {
                if let (Some(bk), true) = (g.ally, g.ally_flash_t > 0.0) {
                    let ax = g.hero.x - g.hero.facing * 196.0 - g.cam_x;
                    let ay = g.hero.y - 10.0;
                    let aw = 318.0;
                    let ah = 280.0;
                    let bob = (g.time * 4.8).sin() * 6.0;
                    node.left = Val::Percent((ax - aw * 0.5) / KOV_DESIGN_W * 100.0);
                    node.top = Val::Percent((ay - ah * (1.0 - 14.0 / 230.0) + bob) / KOV_DESIGN_H * 100.0);
                    node.width = Val::Percent(aw / KOV_DESIGN_W * 100.0);
                    node.height = Val::Percent(ah / KOV_DESIGN_H * 100.0);
                    img.image = ally_sprite(&assets, bk);
                    img.flip_x = g.hero.facing < 0.0;
                    img.color = Color::srgba(0.95, 1.0, 0.90, 0.86);
                    *vis = Visibility::Visible;
                    *zidx = y_z_index(ay - 6.0);
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            KovSpriteSlot::Hero => {
                let (tex, dw, dh, foot_frac) = hero_sprite_spec(&assets, g);
                let h = &g.hero;
                let bob = if h.z <= 1.0 && (h.vx.abs() > 20.0 || h.vy.abs() > 20.0) {
                    (g.time * 16.0).sin().abs() * -5.0
                } else {
                    0.0
                };
                let sx = h.x - g.cam_x + h.hit_jitter;
                let sy = h.y - h.z + bob;
                node.left = Val::Percent((sx - dw * 0.5) / KOV_DESIGN_W * 100.0);
                node.top = Val::Percent((sy - dh * (1.0 - foot_frac)) / KOV_DESIGN_H * 100.0);
                node.width = Val::Percent(dw / KOV_DESIGN_W * 100.0);
                node.height = Val::Percent(dh / KOV_DESIGN_H * 100.0);
                img.image = tex;
                img.flip_x = h.facing < 0.0;
                img.color = if h.invis_t > 0.0 {
                    Color::srgba(1.0, 1.0, 1.0, 0.45)
                } else if h.hit_flash > 0.15 {
                    Color::srgb(1.35, 1.15, 0.95)
                } else if h.burst_t > 0.0 {
                    Color::srgb(1.12, 1.06, 0.86)
                } else {
                    Color::WHITE
                };
                *vis = Visibility::Visible;
                *zidx = y_z_index(h.y);
            }
            KovSpriteSlot::Enemy(i) => {
                if let Some(e) = live_enemies.get(i) {
                    let sx = e.x - g.cam_x + e.hit_jitter;
                    if sx > -200.0 && sx < KOV_DESIGN_W + 200.0 {
                        let (tex, dw, dh, foot_frac) = enemy_sprite_spec(&assets, e.kind, e.boss_kind, e.ai_state);
                        let sy = e.y - e.z;
                        node.left = Val::Percent((sx - dw * 0.5) / KOV_DESIGN_W * 100.0);
                        node.top = Val::Percent((sy - dh * (1.0 - foot_frac)) / KOV_DESIGN_H * 100.0);
                        node.width = Val::Percent(dw / KOV_DESIGN_W * 100.0);
                        node.height = Val::Percent(dh / KOV_DESIGN_H * 100.0);
                        img.image = tex;
                        img.flip_x = e.facing < 0.0;
                        img.color = if e.freeze_t > 0.0 {
                            Color::srgb(0.60, 0.92, 1.15)
                        } else if e.hit_flash > 0.1 {
                            Color::srgb(1.45, 1.25, 1.05)
                        } else if e.phase2 {
                            Color::srgb(1.14, 0.90, 0.86)
                        } else {
                            Color::WHITE
                        };
                        *vis = Visibility::Visible;
                        *zidx = y_z_index(e.y);
                    } else {
                        *vis = Visibility::Hidden;
                    }
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            KovSpriteSlot::Pickup(i) => {
                if let Some(pk) = live_pickups.get(i) {
                    let sx = pk.x - g.cam_x;
                    if sx > -60.0 && sx < KOV_DESIGN_W + 60.0 {
                        let bob = (g.time * 6.0 + pk.x * 0.04).sin() * 5.0;
                        let sz = 46.0;
                        node.left = Val::Percent((sx - sz * 0.5) / KOV_DESIGN_W * 100.0);
                        node.top = Val::Percent((pk.y - pk.z - sz * 0.92 + bob) / KOV_DESIGN_H * 100.0);
                        node.width = Val::Percent(sz / KOV_DESIGN_W * 100.0);
                        node.height = Val::Percent(sz / KOV_DESIGN_H * 100.0);
                        img.image = pickup_sprite(&assets, pk.kind);
                        img.flip_x = false;
                        img.color = Color::WHITE;
                        *vis = Visibility::Visible;
                        *zidx = y_z_index(pk.y - 2.0);
                    } else {
                        *vis = Visibility::Hidden;
                    }
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            KovSpriteSlot::TargetPortrait => {
                if g.last_target_is_boss && g.last_target_ratio > 0.0 {
                    img.image = assets.boss_portraits[boss_idx(g.def.boss_kind)].clone();
                    img.flip_x = false;
                    img.color = Color::WHITE;
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            KovSpriteSlot::ItemIcon => {
                img.image = item_icon(&assets, g.active_item());
                img.flip_x = false;
                img.color = Color::WHITE;
                *vis = Visibility::Visible;
            }
        }
    }
}

pub(super) fn kov_ui(commands: &mut Commands, s: &Session, art: &Art, assets: Option<&KovAssets>) {
    let g = &s.kov;
    commands.spawn((UiRoot, Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), overflow: Overflow::clip(), ..default() }, BackgroundColor(BG_DARK)))
        .with_children(|root| match g.screen {
            KovScreen::Title => build_title(root, art, g, assets),
            KovScreen::Playing => build_battle(root, art, g, assets),
        });
}

fn build_title(root: &mut ChildSpawnerCommands, art: &Art, g: &KovGame, assets: Option<&KovAssets>) {
    // Full-bleed epic burning-fortress Zhang Liao key art!
    if let Some(a) = assets {
        root.spawn((
            ImageNode::new(a.bg_title.clone()),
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

    // Left framed crimson-lacquer selection hub matching design_kov_01_select!
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(2.4),
            top: Val::Percent(4.2),
            bottom: Val::Percent(4.2),
            width: Val::Percent(46.2),
            padding: UiRect::axes(Val::Px(18.0), Val::Px(14.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            border: UiRect::all(Val::Px(2.4)),
            ..default()
        },
        BackgroundColor(LACQUER_PANEL),
        BorderColor(GOLD_RIM),
        BorderRadius::all(Val::Px(12.0)),
    ))
    .with_children(|p| {
        // Top row: Back + High score
        p.spawn(Node {
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::SpaceBetween,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|top| {
            top.spawn((
                Button,
                Action::Kov(KovAction::BackToLibrary),
                Node {
                    height: Val::Px(32.0),
                    padding: UiRect::horizontal(Val::Px(12.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.5)),
                    ..default()
                },
                BackgroundColor(STEEL_BAR),
                BorderColor(GOLD_RIM),
                BorderRadius::all(Val::Px(16.0)),
            ))
            .with_children(|b| {
                b.spawn((Text::new("< 返回库"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.5, ..default() }, TextColor(Color::WHITE)));
            });
            top.spawn((
                Node {
                    height: Val::Px(30.0),
                    padding: UiRect::horizontal(Val::Px(12.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.3)),
                    ..default()
                },
                BackgroundColor(STEEL_BAR),
                BorderColor(GOLD_RIM),
                BorderRadius::all(Val::Px(15.0)),
            ))
            .with_children(|hs| {
                hs.spawn((Text::new(format!("最高分 {:06}", g.save.high_score)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 12.5, ..default() }, TextColor(GOLD_TEXT)));
            });
        });

        // Title calligraphy block
        p.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(2.0), ..default() })
            .with_children(|h| {
                h.spawn((Text::new("三国战纪"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 40.0, ..default() }, TextColor(GOLD_TEXT)));
                h.spawn((Text::new("风云再起（张辽版）· 四神剑 · 天书 · 降将"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.5, ..default() }, TextColor(Color::srgb(0.96, 0.89, 0.78))));
            });

        // 5 Hand-painted Hero Portrait Cards
        p.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, column_gap: Val::Px(6.0), ..default() })
            .with_children(|hr| {
                for (i, hk) in KovHeroKind::ALL.iter().enumerate() {
                    let sel = g.save.selected_hero == i;
                    hr.spawn((
                        Button,
                        Action::Kov(KovAction::SelectHero(i)),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            padding: UiRect::all(Val::Px(3.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(2.0),
                            border: UiRect::all(Val::Px(if sel { 2.6 } else { 1.4 })),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        BackgroundColor(if sel { Color::srgba(0.68, 0.16, 0.10, 0.96) } else { STEEL_BAR }),
                        BorderColor(if sel { GOLD_TEXT } else { GOLD_RIM }),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|c| {
                        if let Some(a) = assets {
                            c.spawn((
                                ImageNode::new(a.portraits[i].clone()),
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(82.0),
                                    ..default()
                                },
                            ));
                        }
                        c.spawn((Text::new(hk.name()), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.5, ..default() }, TextColor(if sel { GOLD_TEXT } else { Color::WHITE })));
                        c.spawn((Text::new(hk.role()), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 9.5, ..default() }, TextColor(Color::srgb(0.95, 0.86, 0.68))));
                    });
                }
            });

        // Selected hero skill preview strip
        let sel_hk = KovHeroKind::ALL[g.save.selected_hero.min(4)];
        let sk = sel_hk.skill_names();
        p.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.2)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.03, 0.03, 0.80)),
            BorderColor(GOLD_RIM),
            BorderRadius::all(Val::Px(7.0)),
        ))
        .with_children(|s| {
            s.spawn((Text::new(format!("{} · 绝技: {} | 超必杀: {}", sel_hk.name(), sk.1, sk.3)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 12.0, ..default() }, TextColor(GOLD_TEXT)));
        });

        // 3 + 3 + 1 Chapter grid matching approved mockup!
        p.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, column_gap: Val::Percent(2.0), row_gap: Val::Px(6.0), ..default() })
            .with_children(|cr| {
                for i in 0..KOV_TOTAL_CHAPTERS {
                    let cd = chapter_def(i);
                    let sel = g.save.selected_chapter == i;
                    let mark = if g.save.cleared[i] { "★" } else { "" };
                    cr.spawn((
                        Button,
                        Action::Kov(KovAction::SelectChapter(i)),
                        Node {
                            width: Val::Percent(31.8),
                            height: Val::Px(34.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(if sel { 2.2 } else { 1.3 })),
                            ..default()
                        },
                        BackgroundColor(if sel { Color::srgb(0.86, 0.56, 0.14) } else { STEEL_BAR }),
                        BorderColor(if sel { Color::srgb(1.0, 0.94, 0.62) } else { Color::srgba(0.85, 0.72, 0.42, 0.45) }),
                        BorderRadius::all(Val::Px(17.0)),
                    ))
                    .with_children(|b| {
                        b.spawn((Text::new(format!("{} {}{}", cd.code, cd.name, mark)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 11.5, ..default() }, TextColor(if sel { Color::srgb(0.18, 0.08, 0.04) } else { Color::WHITE })));
                    });
                }
            });

        // Primary crimson-gold CTA button
        p.spawn((
            Button,
            Action::Kov(KovAction::StartSelectedChapter),
            Node {
                width: Val::Percent(76.0),
                align_self: AlignSelf::Center,
                height: Val::Px(46.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.4)),
                ..default()
            },
            BackgroundColor(CRIMSON_BTN),
            BorderColor(GOLD_TEXT),
            BorderRadius::all(Val::Px(23.0)),
        ))
        .with_children(|b| {
            b.spawn((Text::new(format!("挥军出征 · 第{}关 >", g.save.selected_chapter + 1)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 19.0, ..default() }, TextColor(Color::WHITE)));
        });
    });
}

fn build_battle(root: &mut ChildSpawnerCommands, art: &Art, g: &KovGame, assets: Option<&KovAssets>) {
    root.spawn(Node { width: Val::Percent(100.0), height: Val::Percent(100.0), overflow: Overflow::clip(), ..default() }).with_children(|arena| {
        // Shakeable stage container holding BG + GPU sprite pool + transparent FX overlay
        arena.spawn((
            KovHudNode::ArenaShake,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|stage| {
            if let Some(a) = assets {
                // Full-bleed parallax chapter backdrop
                stage.spawn((
                    KovSpriteSlot::Bg,
                    ImageNode::new(a.bg_chapters[g.chapter_idx.min(6)].clone()),
                    Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(116.0), height: Val::Percent(100.0), ..default() },
                    ZIndex(0),
                ));
                // Secret chest
                stage.spawn((
                    KovSpriteSlot::Chest,
                    ImageNode::new(a.chest_closed.clone()),
                    Node { position_type: PositionType::Absolute, ..default() },
                    Visibility::Hidden,
                    ZIndex(10),
                ));
                // Pickup pool
                for i in 0..MAX_PICKUPS {
                    stage.spawn((
                        KovSpriteSlot::Pickup(i),
                        ImageNode::new(a.item_qi.clone()),
                        Node { position_type: PositionType::Absolute, ..default() },
                        Visibility::Hidden,
                        ZIndex(15),
                    ));
                }
                // Emerald-gold summoned ally phantom
                stage.spawn((
                    KovSpriteSlot::Ally,
                    ImageNode::new(a.ally_xiahouyuan.clone()),
                    Node { position_type: PositionType::Absolute, ..default() },
                    Visibility::Hidden,
                    ZIndex(20),
                ));
                // Hero sprite
                stage.spawn((
                    KovSpriteSlot::Hero,
                    ImageNode::new(a.hero_zl_idle.clone()),
                    Node { position_type: PositionType::Absolute, ..default() },
                    Visibility::Visible,
                    ZIndex(50),
                ));
                // Enemy & Boss sprite pool
                for i in 0..MAX_ENEMIES {
                    stage.spawn((
                        KovSpriteSlot::Enemy(i),
                        ImageNode::new(a.enemy_infantry.clone()),
                        Node { position_type: PositionType::Absolute, ..default() },
                        Visibility::Hidden,
                        ZIndex(40),
                    ));
                }
                // Transparent FX overlay canvas above sprites!
                stage.spawn((
                    ImageNode::new(a.canvas.clone()),
                    Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                    ZIndex(900),
                ));
            }
        });

        // Floating combat callout popups with dark lacquer pill backing for sharp legibility
        for i in 0..MAX_POPUPS {
            arena.spawn((
                KovPopupNode(i),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(-25.0),
                    top: Val::Percent(-25.0),
                    padding: UiRect::axes(Val::Px(9.0), Val::Px(3.0)),
                    border: UiRect::all(Val::Px(1.2)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.12, 0.04, 0.04, 0.72)),
                BorderColor(Color::srgba(0.95, 0.78, 0.30, 0.55)),
                BorderRadius::all(Val::Px(8.0)),
                Visibility::Hidden,
                ZIndex(1020),
            ))
            .with_children(|p| {
                p.spawn((KovPopupText(i), Text::new(""), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 19.0, ..default() }, TextColor(GOLD_TEXT)));
            });
        }

        // Top HUD bar (single-line zero-wrap, portrait avatars matching approved mockups!)
        arena.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(8.0),
                right: Val::Px(8.0),
                top: Val::Px(8.0),
                height: Val::Px(46.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(5.0),
                ..default()
            },
            ZIndex(1050),
        ))
        .with_children(|hud| {
            // Back
            hud.spawn((Button, Action::Kov(KovAction::BackToTitle), Node { height: Val::Px(42.0), padding: UiRect::horizontal(Val::Px(9.0)), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.6)), ..default() }, BackgroundColor(STEEL_BAR), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(12.0))))
                .with_children(|b| { b.spawn((Text::new("< 返回"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.0, ..default() }, TextColor(Color::WHITE))); });

            // Hero portrait + name + HP bar
            hud.spawn((Node { height: Val::Px(44.0), padding: UiRect::axes(Val::Px(5.0), Val::Px(3.0)), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(6.0), border: UiRect::all(Val::Px(1.6)), ..default() }, BackgroundColor(STEEL_BAR), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(12.0))))
                .with_children(|hp| {
                    if let Some(a) = assets {
                        hp.spawn((
                            Node { width: Val::Px(34.0), height: Val::Px(34.0), overflow: Overflow::clip(), border: UiRect::all(Val::Px(1.3)), ..default() },
                            BorderColor(GOLD_TEXT),
                            BorderRadius::all(Val::Px(17.0)),
                        ))
                        .with_children(|av| {
                            av.spawn((ImageNode::new(a.portraits[hero_idx(g.hero.kind)].clone()), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
                        });
                    }
                    hp.spawn(Node { flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, row_gap: Val::Px(3.0), padding: UiRect::right(Val::Px(4.0)), ..default() })
                        .with_children(|col| {
                            col.spawn((KovHudText::Hero, Text::new(format!("{} Lv.{} ×{}", g.hero.kind.name(), g.hero.level, g.hero.lives)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 12.5, ..default() }, TextColor(GOLD_TEXT)));
                            col.spawn((Node { width: Val::Px(116.0), height: Val::Px(8.0), overflow: Overflow::clip(), ..default() }, BackgroundColor(BAR_TRACK), BorderRadius::all(Val::Px(4.0))))
                                .with_children(|tr| { tr.spawn((KovHudNode::HeroHpFill, KovHudBg::HeroHpFill, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(BAR_GREEN), BorderRadius::all(Val::Px(4.0)))); });
                        });
                });

            // Four-Sword + Qi pill
            hud.spawn((Button, Action::Kov(KovAction::CycleSword), Node { height: Val::Px(42.0), padding: UiRect::horizontal(Val::Px(9.0)), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.6)), ..default() }, BackgroundColor(Color::srgba(0.28, 0.13, 0.08, 0.92)), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(12.0))))
                .with_children(|sq| { sq.spawn((KovHudText::SwordQi, Text::new("百炼剑 気●○○○"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 12.5, ..default() }, TextColor(GOLD_TEXT))); });

            // TIME 99
            hud.spawn((Node { height: Val::Px(42.0), padding: UiRect::horizontal(Val::Px(8.0)), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.6)), ..default() }, BackgroundColor(Color::srgba(0.24, 0.08, 0.08, 0.92)), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(12.0))))
                .with_children(|tm| { tm.spawn((KovHudText::Timer, Text::new("TIME 99"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 12.5, ..default() }, TextColor(GOLD_TEXT))); });

            // Target / Boss HP bar with Boss face portrait
            hud.spawn((Node { flex_grow: 1.0, flex_shrink: 1.0, min_width: Val::Px(112.0), max_width: Val::Px(236.0), height: Val::Px(44.0), padding: UiRect::axes(Val::Px(6.0), Val::Px(3.0)), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(6.0), border: UiRect::all(Val::Px(1.6)), ..default() }, BackgroundColor(STEEL_BAR), BorderColor(Color::srgba(0.95, 0.34, 0.24, 0.78)), BorderRadius::all(Val::Px(12.0))))
                .with_children(|t| {
                    if let Some(a) = assets {
                        t.spawn((
                            KovSpriteSlot::TargetPortrait,
                            ImageNode::new(a.boss_portraits[boss_idx(g.def.boss_kind)].clone()),
                            Node { width: Val::Px(34.0), height: Val::Px(34.0), flex_shrink: 0.0, border: UiRect::all(Val::Px(1.2)), ..default() },
                            BorderColor(GOLD_RIM),
                            BorderRadius::all(Val::Px(17.0)),
                            Visibility::Hidden,
                            ZIndex(1051),
                        ));
                    }
                    t.spawn(Node { flex_grow: 1.0, flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, row_gap: Val::Px(3.0), ..default() })
                        .with_children(|col| {
                            col.spawn((KovHudText::Target, Text::new(format!("{} {}", g.def.code, g.def.name)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 12.5, ..default() }, TextColor(Color::WHITE)));
                            col.spawn((KovHudBg::TargetHpUnder, Node { width: Val::Percent(100.0), height: Val::Px(8.0), overflow: Overflow::clip(), ..default() }, BackgroundColor(BAR_TRACK), BorderRadius::all(Val::Px(4.0))))
                                .with_children(|tr| { tr.spawn((KovHudNode::TargetHpFill, KovHudBg::TargetHpFill, Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(BAR_CRIMSON), BorderRadius::all(Val::Px(4.0)))); });
                        });
                });

            // Item pill with icon
            hud.spawn((Button, Action::Kov(KovAction::CycleItem), Node { height: Val::Px(42.0), padding: UiRect::horizontal(Val::Px(8.0)), flex_shrink: 0.0, flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(4.0), border: UiRect::all(Val::Px(1.6)), ..default() }, BackgroundColor(BTN_IDLE[5]), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(12.0))))
                .with_children(|it| {
                    if let Some(a) = assets {
                        it.spawn((
                            KovSpriteSlot::ItemIcon,
                            ImageNode::new(item_icon(a, g.active_item())),
                            Node { width: Val::Px(22.0), height: Val::Px(22.0), ..default() },
                            Visibility::Visible,
                            ZIndex(1051),
                        ));
                    }
                    it.spawn((KovHudText::Item, Text::new("火书×2"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 12.5, ..default() }, TextColor(Color::WHITE)));
                });

            // Pause
            hud.spawn((Button, Action::Kov(KovAction::TogglePause), Node { height: Val::Px(42.0), padding: UiRect::horizontal(Val::Px(10.0)), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.6)), ..default() }, BackgroundColor(STEEL_BAR), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(12.0))))
                .with_children(|b| { b.spawn((Text::new("暂停"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.0, ..default() }, TextColor(Color::WHITE))); });
        });

        // Floating Combo badge & pulsing Go arrow
        arena.spawn((KovHudText::Combo, Text::new(""), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 28.0, ..default() }, TextColor(GOLD_TEXT), Node { position_type: PositionType::Absolute, right: Val::Px(22.0), top: Val::Px(64.0), ..default() }, Visibility::Hidden, ZIndex(1040)));
        arena.spawn((KovGoArrow, Node { position_type: PositionType::Absolute, right: Val::Px(26.0), top: Val::Px(150.0), padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)), border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(Color::srgba(0.86, 0.22, 0.14, 0.92)), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(12.0)), Visibility::Hidden, ZIndex(1040)))
            .with_children(|b| { b.spawn((Text::new("前进 >>"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 18.0, ..default() }, TextColor(Color::WHITE))); });

        // Bottom-left joystick
        arena.spawn((KovStickBase, Node { position_type: PositionType::Absolute, left: Val::Px(22.0), bottom: Val::Px(22.0), width: Val::Px(156.0), height: Val::Px(156.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.5)), ..default() }, BackgroundColor(Color::srgba(0.10, 0.08, 0.08, 0.36)), BorderColor(Color::srgba(0.95, 0.86, 0.56, 0.62)), BorderRadius::all(Val::Px(78.0)), ZIndex(1060)))
            .with_children(|j| { j.spawn((KovHudNode::StickKnob, Node { width: Val::Px(64.0), height: Val::Px(64.0), border: UiRect::all(Val::Px(2.5)), ..default() }, BackgroundColor(Color::srgba(0.22, 0.14, 0.14, 0.65)), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(32.0)))); });

        // Bottom-right arcade controls (降将 button sits directly above 道具 matching design_kov_03_boss!)
        if g.ally.is_some() {
            arena.spawn((Button, Action::Kov(KovAction::SummonAlly), Node { position_type: PositionType::Absolute, right: Val::Px(24.0), bottom: Val::Px(242.0), width: Val::Px(68.0), height: Val::Px(54.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(Color::srgba(0.18, 0.58, 0.32, 0.94)), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(12.0)), ZIndex(1060)))
                .with_children(|b| { b.spawn((Text::new("降将"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 16.0, ..default() }, TextColor(Color::WHITE))); });
        }
        arena.spawn((KovItemBtn, KovHudBg::Btn(5), Node { position_type: PositionType::Absolute, right: Val::Px(24.0), bottom: Val::Px(164.0), width: Val::Px(68.0), height: Val::Px(68.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(BTN_IDLE[5]), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(34.0)), ZIndex(1060)))
            .with_children(|b| { b.spawn((Text::new("道具"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 16.0, ..default() }, TextColor(Color::WHITE))); });
        arena.spawn((KovSuperBtn, KovHudBg::Btn(3), Node { position_type: PositionType::Absolute, right: Val::Px(106.0), bottom: Val::Px(134.0), width: Val::Px(74.0), height: Val::Px(74.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.2)), ..default() }, BackgroundColor(BTN_IDLE[3]), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(37.0)), ZIndex(1060)))
            .with_children(|b| { b.spawn((Text::new("超必杀"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 15.0, ..default() }, TextColor(Color::WHITE))); });
        arena.spawn((KovBurstBtn, KovHudBg::Btn(4), Node { position_type: PositionType::Absolute, right: Val::Px(194.0), bottom: Val::Px(126.0), width: Val::Px(66.0), height: Val::Px(66.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(BTN_IDLE[4]), BorderColor(Color::WHITE), BorderRadius::all(Val::Px(33.0)), ZIndex(1060)))
            .with_children(|b| { b.spawn((Text::new("爆气"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 16.0, ..default() }, TextColor(Color::WHITE))); });
        arena.spawn((KovJumpBtn, KovHudBg::Btn(2), Node { position_type: PositionType::Absolute, right: Val::Px(246.0), bottom: Val::Px(24.0), width: Val::Px(82.0), height: Val::Px(82.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.2)), ..default() }, BackgroundColor(BTN_IDLE[2]), BorderColor(Color::srgba(0.62, 0.94, 0.92, 0.85)), BorderRadius::all(Val::Px(41.0)), ZIndex(1060)))
            .with_children(|b| { b.spawn((Text::new("跳跃"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 18.0, ..default() }, TextColor(Color::WHITE))); });
        arena.spawn((KovSkillBtn, KovHudBg::Btn(1), Node { position_type: PositionType::Absolute, right: Val::Px(148.0), bottom: Val::Px(24.0), width: Val::Px(84.0), height: Val::Px(84.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.2)), ..default() }, BackgroundColor(BTN_IDLE[1]), BorderColor(Color::srgba(0.72, 0.88, 1.0, 0.85)), BorderRadius::all(Val::Px(42.0)), ZIndex(1060)))
            .with_children(|b| { b.spawn((Text::new("技能"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 18.5, ..default() }, TextColor(Color::WHITE))); });
        arena.spawn((KovAtkBtn, KovHudBg::Btn(0), Node { position_type: PositionType::Absolute, right: Val::Px(20.0), bottom: Val::Px(20.0), width: Val::Px(114.0), height: Val::Px(114.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.8)), ..default() }, BackgroundColor(BTN_IDLE[0]), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(57.0)), ZIndex(1060)))
            .with_children(|b| { b.spawn((Text::new("攻击"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 24.0, ..default() }, TextColor(Color::WHITE))); });

        // Modal overlays with FocusPolicy::Block touch guard
        if g.paused || g.outcome != KovOutcome::Playing {
            let (title, sub, p_lbl, p_act) = if g.paused {
                ("暂停", format!("第 {} 关 · {} | 得分 {}", g.chapter_idx + 1, g.def.name, g.score), "继续征战", KovAction::TogglePause)
            } else {
                match g.outcome {
                    KovOutcome::ChapterClear => {
                        let nd = if g.no_death_bonus > 0 { format!(" | 零阵亡 +{}", g.no_death_bonus) } else { String::new() };
                        ("大捷通关！", format!("评价 {} | 最高连击 {} | 时间 +{}{}", g.chapter_rank(), g.max_combo, g.clear_time_bonus, nd), "下一战役 >", KovAction::NextChapter)
                    }
                    KovOutcome::CampaignVictory => {
                        let nd = if g.no_death_bonus > 0 { format!(" | 零阵亡 +{}", g.no_death_bonus) } else { String::new() };
                        ("一统天下！", format!("评价 {} | 总分 {} | 时间 +{}{}", g.chapter_rank(), g.score, g.clear_time_bonus, nd), "重战最终关", KovAction::RestartChapter)
                    }
                    _ => ("折戟沉沙", format!("得分 {}", g.score), "重新出征", KovAction::RestartChapter),
                }
            };
            arena.spawn((
                Interaction::default(),
                FocusPolicy::Block,
                Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.62)),
                ZIndex(1200),
            ))
            .with_children(|ov| {
                ov.spawn((Node { width: Val::Px(420.0), padding: UiRect::all(Val::Px(24.0)), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(12.0), border: UiRect::all(Val::Px(2.4)), ..default() }, BackgroundColor(Color::srgb(0.14, 0.07, 0.07)), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(18.0))))
                    .with_children(|m| {
                        m.spawn((Text::new(title), TextFont { font: art.font.clone(), font_size: 30.0, ..default() }, TextColor(GOLD_TEXT)));
                        m.spawn((Text::new(sub), TextFont { font: art.font.clone(), font_size: 15.0, ..default() }, TextColor(Color::WHITE)));
                        if g.paused {
                            m.spawn((Node { width: Val::Percent(100.0), padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)), flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), border: UiRect::all(Val::Px(1.2)), ..default() }, BackgroundColor(Color::srgba(0.08, 0.04, 0.04, 0.80)), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(10.0))))
                                .with_children(|gl| {
                                    gl.spawn((Text::new("风云出招指南"), TextFont { font: art.font.clone(), font_size: 13.5, ..default() }, TextColor(GOLD_TEXT)));
                                    for line in [
                                        "• 双击前方向+攻击疾步斩；↓+跳跃紧急闪避",
                                        "• 点击顶栏剑槽 / T键：切换已获四神剑",
                                        "• 爆气霸体减伤40%；挥剑可弹反飞刀/箭矢",
                                        "• 道具槽切换天书/包子；收服降将可召唤",
                                    ] {
                                        gl.spawn((Text::new(line), TextFont { font: art.font.clone(), font_size: 12.0, ..default() }, TextColor(Color::srgb(0.92, 0.88, 0.80))));
                                    }
                                });
                        }
                        m.spawn((Button, Action::Kov(p_act), Node { width: Val::Percent(100.0), height: Val::Px(44.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(CRIMSON_BTN), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(12.0))))
                            .with_children(|b| { b.spawn((Text::new(p_lbl), TextFont { font: art.font.clone(), font_size: 17.5, ..default() }, TextColor(Color::WHITE))); });
                        m.spawn((Button, Action::Kov(KovAction::BackToTitle), Node { width: Val::Percent(100.0), height: Val::Px(40.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.6)), ..default() }, BackgroundColor(STEEL_BAR), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(12.0))))
                            .with_children(|b| { b.spawn((Text::new("返回选将主页"), TextFont { font: art.font.clone(), font_size: 15.5, ..default() }, TextColor(Color::WHITE))); });
                    });
            });
        }
    });
}
