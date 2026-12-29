//! 《恐龙快打 · 铁血清版重制》选人/选关 UI、2.5D Y-排序 GPU 精灵池与零重叠多点触控。

use super::*;
use crate::cadillacs_dinosaurs_canvas::{self, CD_CH, CD_CW};
use crate::cadillacs_dinosaurs_game::{CadillacsGame, CdEnemyState, CdInput, CdOutcome, CdScreen, CdSfx};
use crate::cadillacs_dinosaurs_levels::{
    stage_def, CdBossKind, CdCrateKind, CdEnemyKind, CdFoodKind, CdHeroKind, CdPickupKind,
    CdWeaponKind, CD_DESIGN_H, CD_DESIGN_W, CD_TOTAL_STAGES,
};
use bevy::image::ImageSampler;
use bevy::render::render_asset::RenderAssetUsages;

const MAX_CRATES: usize = 8;
const MAX_PICKUPS: usize = 10;
const MAX_ENEMIES: usize = 16;
const MAX_POPUPS: usize = 8;

const BG_DARK: Color = Color::srgb(0.06, 0.06, 0.08);
const PANEL_STEEL: Color = Color::srgba(0.10, 0.13, 0.16, 0.92);
const STEEL_BAR: Color = Color::srgba(0.10, 0.12, 0.16, 0.90);
const GOLD_FRAME: Color = Color::srgb(0.80, 0.63, 0.28);
const GOLD_RIM: Color = Color::srgba(0.95, 0.76, 0.28, 0.74);
const GOLD_TEXT: Color = Color::srgb(1.0, 0.86, 0.36);
const ORANGE_BTN: Color = Color::srgb(0.92, 0.42, 0.12);
const ORANGE_SEL: Color = Color::srgb(0.76, 0.36, 0.10);

const ATK_BTN: Color = Color::srgba(0.88, 0.40, 0.12, 0.90);
const ATK_BTN_ON: Color = Color::srgba(1.0, 0.58, 0.24, 0.98);
const JUMP_BTN: Color = Color::srgba(0.12, 0.48, 0.54, 0.88);
const JUMP_BTN_ON: Color = Color::srgba(0.24, 0.70, 0.78, 0.98);
const SP_BTN: Color = Color::srgba(0.76, 0.16, 0.18, 0.90);
const SP_BTN_ON: Color = Color::srgba(0.98, 0.30, 0.28, 0.98);
const DASH_BTN: Color = Color::srgba(0.82, 0.58, 0.12, 0.90);
const DASH_BTN_ON: Color = Color::srgba(1.0, 0.78, 0.26, 0.98);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CdinoAction {
    BackToLibrary,
    SelectHero(usize),
    SelectStage(usize),
    SetFiveLives(bool),
    StartSelectedStage,
    TogglePause,
    RestartStage,
    NextStage,
    BackToTitle,
    #[allow(dead_code)]
    QaShowcaseStreet,
    #[allow(dead_code)]
    QaShowcaseHighway,
    #[allow(dead_code)]
    QaForceClear,
}

#[derive(Resource, Default)]
pub(super) struct CdinoInputState {
    pub stick_x: f32,
    pub stick_y: f32,
    pub stick_touch: Option<u64>,
    pub stick_mouse: bool,
    pub stick_origin: Vec2,
    pub atk_touch: Option<u64>,
    pub jump_touch: Option<u64>,
    pub sp_touch: Option<u64>,
    pub dash_touch: Option<u64>,
    pub atk_mouse: bool,
    pub jump_mouse: bool,
    pub sp_mouse: bool,
    pub dash_mouse: bool,
    pub atk_visual: bool,
    pub jump_visual: bool,
    pub sp_visual: bool,
    pub dash_visual: bool,
}

#[derive(Resource)]
pub(super) struct CdinoAssets {
    bg_title: Handle<Image>,
    bg_stages: [Handle<Image>; 8],
    portraits: [Handle<Image>; 4],
    icon_fist: Handle<Image>,
    icon_jump: Handle<Image>,
    icon_dash: Handle<Image>,
    icon_sp: Handle<Image>,
    icon_shotgun: Handle<Image>,
    // Lifted CPS-1 comic sprites
    hero_mustapha_idle: Handle<Image>,
    hero_mustapha_walk: Handle<Image>,
    hero_mustapha_punch: Handle<Image>,
    hero_mustapha_kick: Handle<Image>,
    hero_jack_idle: Handle<Image>,
    hero_jack_punch: Handle<Image>,
    hero_hannah_idle: Handle<Image>,
    hero_hannah_punch: Handle<Image>,
    hero_mess_idle: Handle<Image>,
    hero_mess_punch: Handle<Image>,
    cadillac_car: Handle<Image>,
    enemy_punk_stand: Handle<Image>,
    enemy_punk_hit: Handle<Image>,
    enemy_punk_fly: Handle<Image>,
    enemy_punk_fly_b: Handle<Image>,
    enemy_raptor: Handle<Image>,
    boss_hogg: Handle<Image>,
    boss_trex: Handle<Image>,
    prop_crate: Handle<Image>,
    prop_barrel: Handle<Image>,
    item_roast_meat: Handle<Image>,
    item_shotgun_ground: Handle<Image>,
    // Dual transparent RGBA canvases
    shadow_canvas: Handle<Image>,
    shadow_buf: Vec<u8>,
    vfx_canvas: Handle<Image>,
    vfx_buf: Vec<u8>,
    // Synthesized Capcom-style arcade SFX (zero external files)
    sfx_hit_light: Handle<AudioSource>,
    sfx_hit_heavy: Handle<AudioSource>,
    sfx_gun: Handle<AudioSource>,
    sfx_boom: Handle<AudioSource>,
    sfx_pickup: Handle<AudioSource>,
    sfx_warn: Handle<AudioSource>,
    sfx_jump: Handle<AudioSource>,
    sfx_dash: Handle<AudioSource>,
    sfx_slam: Handle<AudioSource>,
    sfx_roar: Handle<AudioSource>,
    sfx_clear: Handle<AudioSource>,
}

#[derive(Component)] pub(super) struct CdArenaShake;
#[derive(Component)] pub(super) struct CdBgTile(usize);
#[derive(Component)] pub(super) struct CdCrateSprite(usize);
#[derive(Component)] pub(super) struct CdPickupSprite(usize);
#[derive(Component)] pub(super) struct CdHeroSprite;
#[derive(Component)] pub(super) struct CdParkedCarSprite;
#[derive(Component)] pub(super) struct CdCarriedProp;
#[derive(Component)] pub(super) struct CdAtkLabel;
#[derive(Component)] pub(super) struct CdEnemySprite(usize);
#[derive(Component)] pub(super) struct CdWeaponIcon;
#[derive(Component)] pub(super) struct CdStickBase;
#[derive(Component)] pub(super) struct CdStickKnob;
#[derive(Component)] pub(super) struct CdAtkBtn;
#[derive(Component)] pub(super) struct CdJumpBtn;
#[derive(Component)] pub(super) struct CdSpBtn;
#[derive(Component)] pub(super) struct CdDashBtn;
#[derive(Component)] pub(super) struct CdHeroHpFill;
#[derive(Component)] pub(super) struct CdTargetHpFill;
#[derive(Component)] pub(super) struct CdScoreText;
#[derive(Component)] pub(super) struct CdTimerText;
#[derive(Component)] pub(super) struct CdTargetText;
#[derive(Component)] pub(super) struct CdWeaponText;
#[derive(Component)] pub(super) struct CdGoArrow;
#[derive(Component)] pub(super) struct CdComboBadge;
#[derive(Component)] pub(super) struct CdComboText;
#[derive(Component)] pub(super) struct CdStageBanner;
#[derive(Component)] pub(super) struct CdStageBannerText;
#[derive(Component)] pub(super) struct CdPopupText(usize);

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

fn synth_arcade_wav(duration: f32, f0: f32, f1: f32, noise_mix: f32, gain: f32) -> AudioSource {
    const SR: u32 = 22_050;
    let count = (duration * SR as f32).round().max(1.0) as usize;
    let mut seed: u32 = 0x5A17_3C91;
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

fn synth_arcade_fanfare(notes: &[(f32, f32)], gain: f32) -> AudioSource {
    const SR: u32 = 22_050;
    let total: usize = notes.iter().map(|(_, d)| (d * SR as f32).round().max(1.0) as usize).sum();
    let mut phase = 0.0_f32;
    let mut samples = Vec::with_capacity(total);
    for &(freq, dur) in notes {
        let count = (dur * SR as f32).round().max(1.0) as usize;
        for i in 0..count {
            let t = i as f32 / count as f32;
            phase += std::f32::consts::TAU * freq / SR as f32;
            let wave = phase.sin() * 0.72 + (phase * 2.0).sin() * 0.28;
            let env = (i as f32 / (0.006 * SR as f32)).min(1.0) * (1.0 - t * 0.65);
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
    for s in samples {
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    AudioSource { bytes: bytes.into() }
}

pub(super) fn setup_cadillacs_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    let bg_title = asset_server.load("cadillacs/bg_title.webp");
    let bg_stages = [
        asset_server.load("cadillacs/bg_stage_1.webp"),
        asset_server.load("cadillacs/bg_stage_2.webp"),
        asset_server.load("cadillacs/bg_stage_3.webp"),
        asset_server.load("cadillacs/bg_stage_4.webp"),
        asset_server.load("cadillacs/bg_stage_5.webp"),
        asset_server.load("cadillacs/bg_stage_6.webp"),
        asset_server.load("cadillacs/bg_stage_7.webp"),
        asset_server.load("cadillacs/bg_stage_8.webp"),
    ];
    let portraits = [
        asset_server.load("cadillacs/portrait_mustapha.webp"),
        asset_server.load("cadillacs/portrait_jack.webp"),
        asset_server.load("cadillacs/portrait_hannah.webp"),
        asset_server.load("cadillacs/portrait_mess.webp"),
    ];
    let shadow_buf = vec![0u8; (CD_CW * CD_CH * 4) as usize];
    let vfx_buf = vec![0u8; (CD_CW * CD_CH * 4) as usize];
    let shadow_canvas = images.add(make_img(CD_CW, CD_CH, shadow_buf.clone()));
    let vfx_canvas = images.add(make_img(CD_CW, CD_CH, vfx_buf.clone()));

    commands.insert_resource(CdinoAssets {
        bg_title,
        bg_stages,
        portraits,
        icon_fist: asset_server.load("cadillacs/icon_fist.webp"),
        icon_jump: asset_server.load("cadillacs/icon_jump.webp"),
        icon_dash: asset_server.load("cadillacs/icon_dash.webp"),
        icon_sp: asset_server.load("cadillacs/icon_sp.webp"),
        icon_shotgun: asset_server.load("cadillacs/icon_shotgun.webp"),
        hero_mustapha_idle: asset_server.load("cadillacs/hero_mustapha_idle.webp"),
        hero_mustapha_walk: asset_server.load("cadillacs/hero_mustapha_walk.webp"),
        hero_mustapha_punch: asset_server.load("cadillacs/hero_mustapha_punch.webp"),
        hero_mustapha_kick: asset_server.load("cadillacs/hero_mustapha_kick.webp"),
        hero_jack_idle: asset_server.load("cadillacs/hero_jack_idle.webp"),
        hero_jack_punch: asset_server.load("cadillacs/hero_jack_punch.webp"),
        hero_hannah_idle: asset_server.load("cadillacs/hero_hannah_idle.webp"),
        hero_hannah_punch: asset_server.load("cadillacs/hero_hannah_punch.webp"),
        hero_mess_idle: asset_server.load("cadillacs/hero_mess_idle.webp"),
        hero_mess_punch: asset_server.load("cadillacs/hero_mess_punch.webp"),
        cadillac_car: asset_server.load("cadillacs/cadillac_car.webp"),
        enemy_punk_stand: asset_server.load("cadillacs/enemy_punk_stand.webp"),
        enemy_punk_hit: asset_server.load("cadillacs/enemy_punk_hit.webp"),
        enemy_punk_fly: asset_server.load("cadillacs/enemy_punk_fly.webp"),
        enemy_punk_fly_b: asset_server.load("cadillacs/enemy_punk_fly_b.webp"),
        enemy_raptor: asset_server.load("cadillacs/enemy_raptor.webp"),
        boss_hogg: asset_server.load("cadillacs/boss_hogg.webp"),
        boss_trex: asset_server.load("cadillacs/boss_trex.webp"),
        prop_crate: asset_server.load("cadillacs/prop_crate.webp"),
        prop_barrel: asset_server.load("cadillacs/prop_barrel.webp"),
        item_roast_meat: asset_server.load("cadillacs/item_roast_meat.webp"),
        item_shotgun_ground: asset_server.load("cadillacs/item_shotgun_ground.webp"),
        shadow_canvas,
        shadow_buf,
        vfx_canvas,
        vfx_buf,
        sfx_hit_light: audio.add(synth_arcade_wav(0.08, 220.0, 95.0, 0.35, 0.42)),
        sfx_hit_heavy: audio.add(synth_arcade_wav(0.16, 170.0, 48.0, 0.55, 0.58)),
        sfx_gun: audio.add(synth_arcade_wav(0.12, 420.0, 90.0, 0.78, 0.50)),
        sfx_boom: audio.add(synth_arcade_wav(0.32, 130.0, 32.0, 0.85, 0.62)),
        sfx_pickup: audio.add(synth_arcade_wav(0.15, 520.0, 880.0, 0.05, 0.34)),
        sfx_warn: audio.add(synth_arcade_wav(0.22, 340.0, 620.0, 0.12, 0.38)),
        sfx_jump: audio.add(synth_arcade_wav(0.11, 210.0, 490.0, 0.08, 0.28)),
        sfx_dash: audio.add(synth_arcade_wav(0.13, 320.0, 140.0, 0.45, 0.34)),
        sfx_slam: audio.add(synth_arcade_wav(0.20, 140.0, 42.0, 0.65, 0.56)),
        sfx_roar: audio.add(synth_arcade_wav(0.42, 165.0, 72.0, 0.72, 0.54)),
        sfx_clear: audio.add(synth_arcade_fanfare(&[(523.0, 0.11), (659.0, 0.11), (784.0, 0.11), (1046.0, 0.28)], 0.36)),
    });
}

pub(super) fn apply_cadillacs_action(s: &mut Session, act: CdinoAction) {
    let g = &mut s.cadillacs;
    match act {
        CdinoAction::BackToLibrary => {
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        CdinoAction::SelectHero(i) => g.select_hero(i),
        CdinoAction::SelectStage(i) => g.select_stage(i),
        CdinoAction::SetFiveLives(v) => g.set_five_lives(v),
        CdinoAction::StartSelectedStage => {
            let st = g.save.selected_stage;
            g.start_stage(st);
        }
        CdinoAction::TogglePause => g.toggle_pause(),
        CdinoAction::RestartStage => {
            let st = g.stage_idx;
            g.start_stage(st);
        }
        CdinoAction::NextStage => g.next_stage(),
        CdinoAction::BackToTitle => g.back_to_title(),
        CdinoAction::QaShowcaseStreet => g.qa_setup_street_showcase(),
        CdinoAction::QaShowcaseHighway => g.qa_setup_highway_showcase(),
        CdinoAction::QaForceClear => g.qa_force_clear(),
    }
    if g.dirty_save {
        g.dirty_save = false;
        s.persist_cadillacs();
    }
    s.ui_dirty = true;
}

pub(super) fn update_cadillacs_camera(
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
) {
    camera.viewport = None;
    camera.clear_color = ClearColorConfig::Custom(BG_DARK);
    ambient.color = Color::WHITE;
    ambient.brightness = 320.0;
    *projection = Projection::Perspective(PerspectiveProjection { fov: 0.58, near: 0.5, far: 120.0, ..default() });
    *transform = Transform::from_xyz(0.0, 2.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y);
}

pub(super) fn cadillacs_input(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    stick_base_q: Query<(&ComputedNode, &GlobalTransform), With<CdStickBase>>,
    atk_q: Query<(&ComputedNode, &GlobalTransform), (With<CdAtkBtn>, Without<CdJumpBtn>, Without<CdSpBtn>, Without<CdDashBtn>, Without<CdStickBase>)>,
    jump_q: Query<(&ComputedNode, &GlobalTransform), (With<CdJumpBtn>, Without<CdAtkBtn>, Without<CdSpBtn>, Without<CdDashBtn>, Without<CdStickBase>)>,
    sp_q: Query<(&ComputedNode, &GlobalTransform), (With<CdSpBtn>, Without<CdAtkBtn>, Without<CdJumpBtn>, Without<CdDashBtn>, Without<CdStickBase>)>,
    dash_q: Query<(&ComputedNode, &GlobalTransform), (With<CdDashBtn>, Without<CdAtkBtn>, Without<CdJumpBtn>, Without<CdSpBtn>, Without<CdStickBase>)>,
    mut commands: Commands,
    assets: Option<Res<CdinoAssets>>,
    mut st: ResMut<CdinoInputState>,
    mut session: ResMut<Session>,
) {
    if session.mode != GameMode::CadillacsDinosaurs || session.library_open {
        *st = CdinoInputState::default();
        return;
    }
    let dt = time.delta_secs();
    if session.cadillacs.screen == CdScreen::Title {
        session.cadillacs.time += dt;
        *st = CdinoInputState::default();
        return;
    }
    let mut mx = 0.0_f32;
    let mut my = 0.0_f32;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { mx -= 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { mx += 1.0; }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { my -= 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { my += 1.0; }

    let playing = session.cadillacs.screen == CdScreen::Playing && !session.cadillacs.paused;
    let mut sx = 0.0_f32;
    let mut sy = 0.0_f32;
    let mut t_atk = false;
    let mut t_jump = false;
    let mut t_sp = false;
    let hit = |p: Vec2, n: &ComputedNode, tf: &GlobalTransform| {
        let r = n.size().x.max(n.size().y) * 0.5;
        r > 1.0 && (p - tf.translation().truncate()).length() <= r * 1.10
    };

    if playing {
        if let Ok(window) = windows.single() {
            let ww = window.width();
            let wh = window.height();
            let factor = window.scale_factor();
            if st.stick_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.stick_touch = None; }
            if st.atk_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.atk_touch = None; }
            if st.jump_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.jump_touch = None; }
            if st.sp_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.sp_touch = None; }
            if st.dash_touch.is_some_and(|id| touches.get_pressed(id).is_none()) { st.dash_touch = None; }
            let base = stick_base_q.single().ok().map(|(n, tf)| (tf.translation().truncate(), n.size().x.max(n.size().y) * 0.5));
            for t in touches.iter_just_pressed() {
                let tid = t.id();
                let p = t.position();
                let pp = p * factor;
                if atk_q.iter().any(|(n, tf)| hit(pp, n, tf)) && Some(tid) != st.stick_touch {
                    st.atk_touch = Some(tid); t_atk = true;
                } else if jump_q.iter().any(|(n, tf)| hit(pp, n, tf)) && Some(tid) != st.stick_touch {
                    st.jump_touch = Some(tid); t_jump = true;
                } else if sp_q.iter().any(|(n, tf)| hit(pp, n, tf)) && Some(tid) != st.stick_touch {
                    st.sp_touch = Some(tid); t_sp = true;
                } else if dash_q.iter().any(|(n, tf)| hit(pp, n, tf)) && Some(tid) != st.stick_touch {
                    st.dash_touch = Some(tid);
                } else if p.x < ww * 0.48 && p.y > wh * 0.14 && st.stick_touch.is_none() {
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
                        if atk_q.iter().any(|(n, tf)| hit(cp, n, tf)) { st.atk_mouse = true; t_atk = true; }
                        else if jump_q.iter().any(|(n, tf)| hit(cp, n, tf)) { st.jump_mouse = true; t_jump = true; }
                        else if sp_q.iter().any(|(n, tf)| hit(cp, n, tf)) { st.sp_mouse = true; t_sp = true; }
                        else if dash_q.iter().any(|(n, tf)| hit(cp, n, tf)) { st.dash_mouse = true; }
                        else if cursor.x < ww * 0.48 && cursor.y > wh * 0.14 {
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
                    st.stick_mouse = false; st.atk_mouse = false; st.jump_mouse = false; st.sp_mouse = false; st.dash_mouse = false;
                }
            }
        }
    } else {
        *st = CdinoInputState::default();
    }

    st.stick_x = sx; st.stick_y = sy;
    st.atk_visual = st.atk_touch.is_some() || st.atk_mouse;
    st.jump_visual = st.jump_touch.is_some() || st.jump_mouse;
    st.sp_visual = st.sp_touch.is_some() || st.sp_mouse;
    st.dash_visual = st.dash_touch.is_some() || st.dash_mouse;
    if mx.abs() < 0.01 && my.abs() < 0.01 { mx = sx; my = sy; }
    if keys.just_pressed(KeyCode::KeyP) && session.cadillacs.screen == CdScreen::Playing {
        apply_cadillacs_action(&mut session, CdinoAction::TogglePause);
        return;
    }

    let prev_out = session.cadillacs.outcome;
    let prev_car = session.cadillacs.hero.in_car;
    session.cadillacs.step(dt, CdInput {
        move_x: mx,
        move_y: my,
        atk_pressed: keys.just_pressed(KeyCode::KeyJ) || keys.just_pressed(KeyCode::KeyZ) || t_atk,
        atk_held: keys.pressed(KeyCode::KeyJ) || keys.pressed(KeyCode::KeyZ) || st.atk_visual,
        jump_pressed: keys.just_pressed(KeyCode::KeyK) || keys.just_pressed(KeyCode::KeyX) || keys.just_pressed(KeyCode::Space) || t_jump,
        sp_pressed: keys.just_pressed(KeyCode::KeyU) || keys.just_pressed(KeyCode::KeyL) || t_sp,
        rising_pressed: keys.just_pressed(KeyCode::KeyI) || keys.just_pressed(KeyCode::KeyV),
        dash_held: keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::KeyC) || st.dash_visual,
    });
    if session.cadillacs.dirty_save {
        session.cadillacs.dirty_save = false;
        session.persist_cadillacs();
    }
    if let Some(ref a) = assets {
        let mut played = 0usize;
        for ev in session.cadillacs.sfx_queue.drain(..) {
            if played >= 3 {
                break;
            }
            let (h, vol) = match ev {
                CdSfx::HitLight => (a.sfx_hit_light.clone(), 0.28),
                CdSfx::HitHeavy => (a.sfx_hit_heavy.clone(), 0.36),
                CdSfx::Gunshot => (a.sfx_gun.clone(), 0.30),
                CdSfx::Explosion => (a.sfx_boom.clone(), 0.38),
                CdSfx::Pickup => (a.sfx_pickup.clone(), 0.28),
                CdSfx::BossWarn => (a.sfx_warn.clone(), 0.28),
                CdSfx::Jump => (a.sfx_jump.clone(), 0.24),
                CdSfx::Dash => (a.sfx_dash.clone(), 0.28),
                CdSfx::Slam => (a.sfx_slam.clone(), 0.38),
                CdSfx::Phase2Roar => (a.sfx_roar.clone(), 0.38),
                CdSfx::StageClear => (a.sfx_clear.clone(), 0.36),
            };
            play_sound(&mut commands, h, vol);
            played += 1;
        }
    } else {
        session.cadillacs.sfx_queue.clear();
    }
    if session.cadillacs.outcome != prev_out || session.cadillacs.hero.in_car != prev_car {
        session.ui_dirty = true;
    }
}

#[inline]
fn foot_place(node: &mut Node, wx: f32, wy: f32, cam_x: f32, w_px: f32, h_px: f32) {
    let wp = w_px / CD_DESIGN_W * 100.0;
    let hp = h_px / CD_DESIGN_H * 100.0;
    node.left = Val::Percent((wx - cam_x) / CD_DESIGN_W * 100.0 - wp * 0.5);
    node.top = Val::Percent(wy / CD_DESIGN_H * 100.0 - hp);
    node.width = Val::Percent(wp);
    node.height = Val::Percent(hp);
}

/// 同步阴影画布、顶层特效画布、视差背景、木箱/油桶/巨石、掉落物、武器图标与 TIME 99。
pub(super) fn sync_cadillacs_scene(
    session: Res<Session>,
    assets: Option<ResMut<CdinoAssets>>,
    mut images: ResMut<Assets<Image>>,
    mut scene_set: ParamSet<(
        Query<(&CdBgTile, &mut Node)>,
        Query<(&CdCrateSprite, &mut Node, &mut ImageNode, &mut Visibility, &mut ZIndex)>,
        Query<(&CdPickupSprite, &mut Node, &mut ImageNode, &mut Visibility, &mut ZIndex)>,
        Query<&mut Visibility, With<CdWeaponIcon>>,
        Query<&mut Text, With<CdTimerText>>,
        Query<&mut Node, With<CdArenaShake>>,
    )>,
) {
    if session.mode != GameMode::CadillacsDinosaurs || session.library_open { return; }
    let Some(mut assets) = assets else { return; };
    let g = &session.cadillacs;
    if g.screen != CdScreen::Playing { return; }

    let cam_x = g.cam_x;

    // 1. Update dual transparent canvases
    cadillacs_dinosaurs_canvas::render_cadillacs_shadows(g, &mut assets.shadow_buf);
    if let Some(img) = images.get_mut(&assets.shadow_canvas) {
        if let Some(ref mut d) = img.data {
            if d.len() == assets.shadow_buf.len() { d.copy_from_slice(&assets.shadow_buf); }
        }
    }
    cadillacs_dinosaurs_canvas::render_cadillacs_vfx(g, &mut assets.vfx_buf);
    if let Some(img) = images.get_mut(&assets.vfx_canvas) {
        if let Some(ref mut d) = img.data {
            if d.len() == assets.vfx_buf.len() { d.copy_from_slice(&assets.vfx_buf); }
        }
    }

    // 2. Seamless mirrored scrolling backdrop (aligned dynamically so Boss arena always lands on 0% with zero center seam!)
    let max_cam = (g.def.world_w - CD_DESIGN_W).max(1.0);
    let factor = (2.0 * CD_DESIGN_W) / max_cam;
    let scroll_pct = -((cam_x * factor) / CD_DESIGN_W * 100.0).rem_euclid(200.0);
    for (tile, mut node) in &mut scene_set.p0() {
        let mut left = scroll_pct + if tile.0 == 0 { 0.0 } else { 100.0 };
        if left < -100.0 { left += 200.0; }
        node.left = Val::Percent(left);
    }

    // 3. Pooled wooden crates / blue oil barrels / boulders (Y-sorted)
    let crate_h = assets.prop_crate.clone();
    let barrel_h = assets.prop_barrel.clone();
    for (tag, mut node, mut img, mut vis, mut zi) in &mut scene_set.p1() {
        if let Some(cr) = g.crates.get(tag.0).filter(|c| c.alive) {
            let sx = cr.x - cam_x;
            if sx < -180.0 || sx > CD_DESIGN_W + 180.0 {
                *vis = Visibility::Hidden;
                continue;
            }
            match cr.kind {
                CdCrateKind::BlueBarrel => {
                    img.image = barrel_h.clone();
                    img.color = Color::WHITE;
                    foot_place(&mut node, cr.x, cr.y + 8.0, cam_x, 86.0, 148.0);
                }
                CdCrateKind::Boulder => {
                    img.image = crate_h.clone();
                    img.color = Color::srgb(0.76, 0.78, 0.82);
                    foot_place(&mut node, cr.x, cr.y + 8.0, cam_x, 128.0, 114.0);
                }
                CdCrateKind::WoodenCrate => {
                    img.image = crate_h.clone();
                    img.color = Color::WHITE;
                    foot_place(&mut node, cr.x, cr.y + 8.0, cam_x, 128.0, 114.0);
                }
            }
            zi.0 = 100 + cr.y as i32;
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // 4. Pooled pickups (roast meat & pump shotgun, Y-sorted)
    let meat_h = assets.item_roast_meat.clone();
    let sg_h = assets.item_shotgun_ground.clone();
    for (tag, mut node, mut img, mut vis, mut zi) in &mut scene_set.p2() {
        if let Some(pk) = g.pickups.get(tag.0).filter(|p| p.alive) {
            let sx = pk.x - cam_x;
            if sx < -160.0 || sx > CD_DESIGN_W + 160.0 {
                *vis = Visibility::Hidden;
                continue;
            }
            let bob = (g.time * 5.0 + tag.0 as f32).sin() * 3.0;
            match pk.kind {
                CdPickupKind::Weapon(_) => {
                    img.image = sg_h.clone();
                    img.color = Color::WHITE;
                    foot_place(&mut node, pk.x, pk.y + 4.0 + bob, cam_x, 152.0, 48.0);
                }
                CdPickupKind::Food(CdFoodKind::Lobster) => {
                    img.image = meat_h.clone();
                    img.color = Color::srgb(1.18, 0.72, 0.62);
                    foot_place(&mut node, pk.x, pk.y + 6.0 + bob, cam_x, 106.0, 58.0);
                }
                CdPickupKind::GoldBar => {
                    img.image = meat_h.clone();
                    img.color = Color::srgb(1.4, 1.2, 0.3);
                    foot_place(&mut node, pk.x, pk.y + 6.0 + bob, cam_x, 90.0, 50.0);
                }
                _ => {
                    img.image = meat_h.clone();
                    img.color = Color::WHITE;
                    foot_place(&mut node, pk.x, pk.y + 6.0 + bob, cam_x, 98.0, 54.0);
                }
            }
            zi.0 = 100 + pk.y as i32;
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    let show_shotgun = !g.hero.in_car && matches!(g.hero.weapon, Some(CdWeaponKind::Shotgun | CdWeaponKind::Pistol | CdWeaponKind::Uzi | CdWeaponKind::M16 | CdWeaponKind::Rocket));
    for mut v in &mut scene_set.p3() {
        *v = if show_shotgun { Visibility::Visible } else { Visibility::Hidden };
    }
    let timer_int = g.stage_timer.ceil().clamp(0.0, 99.0) as u32;
    for mut t in &mut scene_set.p4() {
        t.0 = format!("TIME {:02}", timer_int);
    }
    // Real decaying camera screen shake on heavy punches, gunshots & explosions!
    let (sh_x, sh_y) = if g.screen_shake > 0.2 {
        ((g.time * 68.0).sin() * g.screen_shake, (g.time * 92.0).cos() * g.screen_shake * 0.65)
    } else {
        (0.0, 0.0)
    };
    for mut n in &mut scene_set.p5() {
        n.left = Val::Px(sh_x);
        n.top = Val::Px(sh_y);
    }
}

/// 同步 2.5D Y-排序主角 / 凯迪拉克 / 迅猛龙 / 暴徒 / Boss 精灵池。
pub(super) fn sync_cadillacs_actors(
    session: Res<Session>,
    assets: Option<Res<CdinoAssets>>,
    mut actors_set: ParamSet<(
        Query<(&mut Node, &mut ImageNode, &mut Transform, &mut Visibility, &mut ZIndex), With<CdHeroSprite>>,
        Query<(&CdEnemySprite, &mut Node, &mut ImageNode, &mut Transform, &mut Visibility, &mut ZIndex)>,
        Query<(&mut Node, &mut Visibility, &mut ZIndex), With<CdCarriedProp>>,
        Query<(&mut Node, &mut Visibility, &mut ZIndex), With<CdParkedCarSprite>>,
    )>,
) {
    if session.mode != GameMode::CadillacsDinosaurs || session.library_open { return; }
    let Some(assets) = assets else { return; };
    let g = &session.cadillacs;
    if g.screen != CdScreen::Playing { return; }

    let cam_x = g.cam_x;
    let h = &g.hero;
    let invuln_a = if h.invuln_t > 0.0 { 0.68 + 0.32 * (g.time * 18.0).sin().abs() } else { 1.0 };
    let hero_tint = if h.hit_flash > 0.08 {
        Color::srgba(1.9, 1.72, 1.48, invuln_a)
    } else {
        Color::srgba(1.0, 1.0, 1.0, invuln_a)
    };

    // 1. Hero / Cadillac sprite
    for (mut node, mut img, mut tf, mut vis, mut zi) in &mut actors_set.p0() {
        if h.in_car {
            let bounce = (g.time * 26.0).sin() * 2.5;
            img.image = assets.cadillac_car.clone();
            img.flip_x = h.facing < 0.0;
            img.color = hero_tint;
            foot_place(&mut node, h.x, h.y + 18.0 + bounce, cam_x, 484.0, 240.0);
            tf.rotation = Quat::IDENTITY;
        } else {
            let walking = h.vx.abs() > 20.0 || h.vy.abs() > 20.0;
            let bob = if walking && h.z <= 2.0 { (h.run_phase * 2.0).sin().abs() * -6.0 } else { 0.0 };
            let (tex, w, ht, rot) = match h.kind {
                CdHeroKind::Mustapha => {
                    if h.rising_t > 0.0 {
                        (assets.hero_mustapha_kick.clone(), 311.0, 240.0, 0.35 * h.facing)
                    } else if h.dash_atk_t > 0.0 || h.air_kick_t > 0.0 || h.sp_t > 0.0 {
                        let spin = if h.sp_t > 0.0 { g.time * 12.0 } else { 0.0 };
                        (assets.hero_mustapha_kick.clone(), 311.0, 240.0, spin)
                    } else if h.atk_t > 0.0 || h.knee_t > 0.0 {
                        (assets.hero_mustapha_punch.clone(), 203.0, 274.0, 0.0)
                    } else if walking && h.run_phase.sin() > 0.0 {
                        (assets.hero_mustapha_walk.clone(), 176.0, 274.0, 0.0)
                    } else {
                        (assets.hero_mustapha_idle.clone(), 168.0, 274.0, 0.0)
                    }
                }
                CdHeroKind::Jack => {
                    if h.rising_t > 0.0 || h.atk_t > 0.0 || h.knee_t > 0.0 || h.dash_atk_t > 0.0 {
                        let r = if h.rising_t > 0.0 { 0.28 * h.facing } else if h.dash_atk_t > 0.0 { -0.22 * h.facing } else { 0.0 };
                        (assets.hero_jack_punch.clone(), 204.0, 272.0, r)
                    } else {
                        (assets.hero_jack_idle.clone(), 156.0, 272.0, 0.0)
                    }
                }
                CdHeroKind::Hannah => {
                    if h.rising_t > 0.0 || h.atk_t > 0.0 || h.knee_t > 0.0 || h.dash_atk_t > 0.0 {
                        let r = if h.rising_t > 0.0 { 0.30 * h.facing } else if h.dash_atk_t > 0.0 { -0.24 * h.facing } else { 0.0 };
                        (assets.hero_hannah_punch.clone(), 202.0, 270.0, r)
                    } else {
                        (assets.hero_hannah_idle.clone(), 154.0, 270.0, 0.0)
                    }
                }
                CdHeroKind::Mess => {
                    if h.rising_t > 0.0 || h.atk_t > 0.0 || h.knee_t > 0.0 || h.dash_atk_t > 0.0 {
                        let r = if h.rising_t > 0.0 { 0.24 * h.facing } else if h.dash_atk_t > 0.0 { -0.18 * h.facing } else { 0.0 };
                        (assets.hero_mess_punch.clone(), 208.0, 278.0, r)
                    } else {
                        (assets.hero_mess_idle.clone(), 160.0, 278.0, 0.0)
                    }
                }
            };
            img.image = tex;
            img.flip_x = h.facing < 0.0;
            img.color = hero_tint;
            let stride_lean = if walking && h.z <= 2.0 && h.atk_t <= 0.0 && h.dash_atk_t <= 0.0 {
                h.run_phase.sin() * 0.045 * h.facing
            } else {
                0.0
            };
            let punch_lunge = if (h.atk_t > 0.0 || h.knee_t > 0.0) && h.rising_t <= 0.0 {
                -0.06 * h.facing
            } else {
                0.0
            };
            let kd_rot = if h.knocked_t > 0.0 { -0.38 * h.facing } else { rot + stride_lean + punch_lunge };
            foot_place(&mut node, h.x, h.y - h.z + bob + 6.0, cam_x, w, ht);
            tf.rotation = Quat::from_rotation_z(kd_rot);
        }
        zi.0 = 100 + h.y as i32;
        *vis = Visibility::Visible;
    }

    // 1b. Overhead carried BlueBarrel rendered as real GPU prop_barrel sprite
    for (mut node, mut vis, mut zi) in &mut actors_set.p2() {
        if !h.in_car && h.carrying == Some(CdCrateKind::BlueBarrel) {
            foot_place(&mut node, h.x, h.y - h.z - 216.0, cam_x, 74.0, 126.0);
            zi.0 = 101 + h.y as i32;
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // 1c. Parked Stage 3 Cadillac on the road when hero ejected
    for (mut node, mut vis, mut zi) in &mut actors_set.p3() {
        if let Some((cx, cy, chp)) = g.parked_car {
            if chp > 0 {
                foot_place(&mut node, cx, cy + 18.0, cam_x, 484.0, 240.0);
                zi.0 = 100 + cy as i32;
                *vis = Visibility::Visible;
                continue;
            }
        }
        *vis = Visibility::Hidden;
    }

    // 2. Pooled enemy / raptor / biker / boss sprites (all source art faces LEFT)
    for (tag, mut node, mut img, mut tf, mut vis, mut zi) in &mut actors_set.p1() {
        if let Some(e) = g.enemies.get(tag.0).filter(|e| e.alive || e.corpse_t > 0.0) {
            if !e.alive {
                // Classic CPS-1 defeat blink fade
                if (e.corpse_t * 36.0).sin() <= 0.0 {
                    *vis = Visibility::Hidden;
                    continue;
                }
                let tex = if e.kind == CdEnemyKind::Velociraptor {
                    assets.enemy_raptor.clone()
                } else if tag.0 % 2 == 0 {
                    assets.enemy_punk_fly.clone()
                } else {
                    assets.enemy_punk_hit.clone()
                };
                img.image = tex;
                img.flip_x = e.facing > 0.0;
                img.color = Color::srgba(1.0, 0.88, 0.78, (e.corpse_t / 0.48).clamp(0.25, 1.0));
                foot_place(&mut node, e.x, e.y - e.z + 6.0, cam_x, 198.0, 164.0);
                tf.rotation = Quat::from_rotation_z(-0.18 * e.facing);
                zi.0 = 96 + e.y as i32;
                *vis = Visibility::Visible;
                continue;
            }
            let sx = e.x - cam_x;
            if sx < -260.0 || sx > CD_DESIGN_W + 260.0 {
                *vis = Visibility::Hidden;
                continue;
            }
            let base_tint = if e.hit_flash > 0.08 {
                Color::srgb(2.0, 1.82, 1.56)
            } else if e.enraged {
                Color::srgb(1.48, 0.40, 0.34)
            } else if e.phase2 {
                Color::srgb(1.36, 0.62, 0.42)
            } else if e.ai_state == CdEnemyState::Windup {
                Color::srgb(1.22, 1.04, 0.84)
            } else {
                match (e.is_boss, e.boss_kind, e.kind) {
                    (false, _, CdEnemyKind::KnifeHood) => Color::srgb(0.84, 0.94, 0.88),
                    (false, _, CdEnemyKind::FatCharger) => Color::srgb(1.06, 0.88, 0.82),
                    (false, _, CdEnemyKind::Biker) => Color::srgb(0.82, 0.92, 1.08),
                    _ => Color::WHITE,
                }
            };
            let airborne = e.knocked_t > 0.0 || e.z > 24.0;
            let (tex, w, ht, rot, y_pad) = if e.boss_kind == Some(CdBossKind::Hogg) {
                let rmb = (g.time * 24.0).sin() * 2.5;
                (assets.boss_hogg.clone(), 338.0, 320.0, 0.0, 14.0 + rmb)
            } else if matches!(e.boss_kind, Some(CdBossKind::Parasite | CdBossKind::SliceMutation | CdBossKind::Fessenden)) || (e.boss_kind == Some(CdBossKind::Morgan) && e.phase2) {
                (assets.boss_trex.clone(), 286.0, 356.0, 0.0, 14.0)
            } else if e.kind == CdEnemyKind::Velociraptor && !e.is_boss {
                let bob = (g.time * 9.0 + tag.0 as f32).sin().abs() * -5.0;
                (assets.enemy_raptor.clone(), 316.0, 166.0, 0.0, 6.0 + bob)
            } else if e.kind == CdEnemyKind::Biker && !airborne {
                let rmb = (g.time * 22.0 + tag.0 as f32).sin() * 2.0;
                (assets.boss_hogg.clone(), 264.0, 250.0, 0.0, 10.0 + rmb)
            } else if airborne {
                let tex = if tag.0 % 2 == 0 {
                    assets.enemy_punk_fly.clone()
                } else {
                    assets.enemy_punk_fly_b.clone()
                };
                let tilt = (g.time * 2.0 + tag.0 as f32).sin() * 0.14;
                (tex, 198.0, 164.0, tilt, 4.0)
            } else if e.stun_t > 0.0 {
                (assets.enemy_punk_hit.clone(), 218.0, 248.0, 0.0, 8.0)
            } else {
                let sc = if e.is_boss || e.kind == CdEnemyKind::FatCharger { 1.18 } else { 1.0 };
                let bob = (g.time * 6.0 + tag.0 as f32).sin().abs() * -4.0;
                (assets.enemy_punk_stand.clone(), 174.0 * sc, 252.0 * sc, 0.0, 8.0 + bob)
            };

            let jitter_x = if e.hit_flash > 0.4 || (g.hitstop_t > 0.0 && e.stun_t > 0.15) {
                (g.time * 95.0).sin() * 7.0
            } else {
                0.0
            };
            let pose_rot = if e.ai_state == CdEnemyState::Windup {
                rot - 0.14 * e.facing
            } else if e.ai_state == CdEnemyState::Charge {
                rot + 0.18 * e.facing
            } else {
                rot
            };
            img.image = tex;
            img.flip_x = e.facing > 0.0;
            img.color = base_tint;
            foot_place(&mut node, e.x + jitter_x, e.y - e.z + y_pad, cam_x, w, ht);
            tf.rotation = Quat::from_rotation_z(pose_rot);
            zi.0 = 100 + e.y as i32;
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

/// 同步顶栏 HUD、血条、摇杆、漂浮漫画字、连击徽章、关卡横幅与按键高亮。
pub(super) fn sync_cadillacs_hud(
    session: Res<Session>,
    st: Res<CdinoInputState>,
    mut ui_set: ParamSet<(
        Query<&mut Text, (With<CdScoreText>, Without<CdComboText>, Without<CdStageBannerText>, Without<CdAtkLabel>)>,
        Query<&mut Text, (With<CdTargetText>, Without<CdComboText>, Without<CdStageBannerText>, Without<CdAtkLabel>)>,
        Query<&mut Text, (With<CdWeaponText>, Without<CdComboText>, Without<CdStageBannerText>, Without<CdAtkLabel>)>,
        Query<(&mut Node, &mut BackgroundColor), (With<CdHeroHpFill>, Without<CdTargetHpFill>, Without<CdAtkBtn>, Without<CdJumpBtn>, Without<CdSpBtn>, Without<CdDashBtn>)>,
        Query<(&mut Node, &mut BackgroundColor), (With<CdTargetHpFill>, Without<CdHeroHpFill>, Without<CdAtkBtn>, Without<CdJumpBtn>, Without<CdSpBtn>, Without<CdDashBtn>)>,
        Query<&mut Node, With<CdStickKnob>>,
        Query<(&CdPopupText, &mut Node, &mut Text, &mut TextColor, &mut Visibility), (Without<CdComboBadge>, Without<CdStageBanner>, Without<CdComboText>, Without<CdStageBannerText>, Without<CdAtkLabel>)>,
        Query<&mut Visibility, (With<CdGoArrow>, Without<CdComboBadge>, Without<CdStageBanner>)>,
    )>,
    mut badge_set: ParamSet<(
        Query<&mut Visibility, (With<CdComboBadge>, Without<CdGoArrow>, Without<CdStageBanner>, Without<CdPopupText>)>,
        Query<&mut Text, (With<CdComboText>, Without<CdScoreText>, Without<CdTargetText>, Without<CdWeaponText>, Without<CdPopupText>, Without<CdStageBannerText>, Without<CdAtkLabel>)>,
        Query<&mut Visibility, (With<CdStageBanner>, Without<CdGoArrow>, Without<CdComboBadge>, Without<CdPopupText>)>,
        Query<&mut Text, (With<CdStageBannerText>, Without<CdScoreText>, Without<CdTargetText>, Without<CdWeaponText>, Without<CdPopupText>, Without<CdComboText>, Without<CdAtkLabel>)>,
        Query<&mut Text, (With<CdAtkLabel>, Without<CdScoreText>, Without<CdTargetText>, Without<CdWeaponText>, Without<CdPopupText>, Without<CdComboText>, Without<CdStageBannerText>)>,
    )>,
    mut btn_bg: Query<
        (Option<&CdAtkBtn>, Option<&CdJumpBtn>, Option<&CdSpBtn>, Option<&CdDashBtn>, &mut BackgroundColor),
        (Or<(With<CdAtkBtn>, With<CdJumpBtn>, With<CdSpBtn>, With<CdDashBtn>)>, Without<CdTargetHpFill>, Without<CdHeroHpFill>),
    >,
) {
    if session.mode != GameMode::CadillacsDinosaurs || session.library_open { return; }
    let g = &session.cadillacs;
    if g.screen != CdScreen::Playing { return; }

    for mut t in &mut ui_set.p0() { t.0 = format!("1P  {:06}  ×{}", g.score, g.hero.lives); }
    for mut t in &mut ui_set.p1() {
        t.0 = if g.last_target_name.is_empty() { format!("{} {}", g.def.code, g.def.name) } else { g.last_target_name.clone() };
    }
    for mut t in &mut ui_set.p2() {
        t.0 = if g.hero.in_car {
            format!("凯迪拉克 {}", "■".repeat(g.hero.car_hp as usize))
        } else if let Some(w) = g.hero.weapon {
            format!("{} ×{}", w.name(), g.hero.weapon_uses)
        } else {
            "徒手连击".to_string()
        };
    }
    let hp_ratio = (g.hero.hp / g.hero.max_hp.max(1.0)).clamp(0.0, 1.0);
    let hp_col = if hp_ratio < 0.25 && (g.time * 12.0).sin() > 0.0 {
        Color::srgb(1.0, 0.36, 0.16)
    } else {
        Color::srgb(0.99, 0.88, 0.18)
    };
    for (mut n, mut bg) in &mut ui_set.p3() {
        n.width = Val::Percent(hp_ratio * 100.0);
        bg.0 = hp_col;
    }
    let (layer, fill) = g.target_bar_layer_and_fill();
    let layer_col = match layer {
        0 => Color::srgb(0.94, 0.28, 0.20),
        1 => Color::srgb(0.98, 0.84, 0.20),
        2 => Color::srgb(0.30, 0.88, 0.36),
        _ => Color::srgb(0.24, 0.84, 0.96),
    };
    for (mut n, mut bg) in &mut ui_set.p4() {
        n.width = Val::Percent((fill * 100.0).clamp(0.0, 100.0));
        bg.0 = layer_col;
    }
    for mut n in &mut ui_set.p5() { n.left = Val::Px(st.stick_x * 36.0); n.top = Val::Px(st.stick_y * 36.0); }
    for (tag, mut node, mut txt, mut col, mut vis) in &mut ui_set.p6() {
        if let Some(p) = g.popups.get(tag.0) {
            node.left = Val::Percent((p.x - g.cam_x) / CD_DESIGN_W * 100.0 - 4.0);
            node.top = Val::Percent((p.y - p.z) / CD_DESIGN_H * 100.0);
            txt.0 = p.text.clone();
            col.0 = Color::srgba(p.color[0] as f32 / 255.0, p.color[1] as f32 / 255.0, p.color[2] as f32 / 255.0, (1.0 - p.age / p.max_age).clamp(0.0, 1.0));
            *vis = Visibility::Visible;
        } else { *vis = Visibility::Hidden; }
    }
    for mut v in &mut ui_set.p7() {
        *v = if g.go_arrow && (g.time * 6.0).sin() > -0.2 { Visibility::Visible } else { Visibility::Hidden };
    }
    let show_combo = g.combo_hits >= 2;
    for mut v in &mut badge_set.p0() {
        *v = if show_combo { Visibility::Visible } else { Visibility::Hidden };
    }
    if show_combo {
        for mut t in &mut badge_set.p1() {
            t.0 = format!("{} HITS!", g.combo_hits);
        }
    }
    let show_banner = g.stage_intro_t > 0.0;
    for mut v in &mut badge_set.p2() {
        *v = if show_banner { Visibility::Visible } else { Visibility::Hidden };
    }
    if show_banner {
        for mut t in &mut badge_set.p3() {
            t.0 = format!("STAGE {} · {}", g.def.code, g.def.name);
        }
    }
    let atk_lbl = g.context_atk_label();
    for mut t in &mut badge_set.p4() {
        if t.0 != atk_lbl {
            t.0 = atk_lbl.to_string();
        }
    }
    for (a, j, sp, d, mut bg) in &mut btn_bg {
        if a.is_some() { bg.0 = if st.atk_visual { ATK_BTN_ON } else { ATK_BTN }; }
        else if j.is_some() { bg.0 = if st.jump_visual { JUMP_BTN_ON } else { JUMP_BTN }; }
        else if sp.is_some() { bg.0 = if st.sp_visual { SP_BTN_ON } else { SP_BTN }; }
        else if d.is_some() { bg.0 = if st.dash_visual { DASH_BTN_ON } else { DASH_BTN }; }
    }
}

pub(super) fn cadillacs_ui(commands: &mut Commands, s: &Session, art: &Art, assets: Option<&CdinoAssets>) {
    let g = &s.cadillacs;
    commands.spawn((UiRoot, Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), overflow: Overflow::clip(), ..default() }, BackgroundColor(BG_DARK)))
        .with_children(|root| match g.screen {
            CdScreen::Title => build_title(root, art, g, assets),
            CdScreen::Playing => build_battle(root, art, g, assets),
        });
}

fn spawn_rivet(p: &mut ChildSpawnerCommands, left: Option<f32>, right: Option<f32>, top: Option<f32>, bottom: Option<f32>) {
    let mut node = Node {
        position_type: PositionType::Absolute,
        width: Val::Px(8.0),
        height: Val::Px(8.0),
        border: UiRect::all(Val::Px(1.0)),
        ..default()
    };
    if let Some(v) = left { node.left = Val::Px(v); }
    if let Some(v) = right { node.right = Val::Px(v); }
    if let Some(v) = top { node.top = Val::Px(v); }
    if let Some(v) = bottom { node.bottom = Val::Px(v); }
    p.spawn((node, BackgroundColor(Color::srgb(0.56, 0.44, 0.22)), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(4.0))));
}

fn build_title(root: &mut ChildSpawnerCommands, art: &Art, g: &CadillacsGame, assets: Option<&CdinoAssets>) {
    if let Some(a) = assets {
        root.spawn((
            ImageNode::new(a.bg_title.clone()),
            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
            ZIndex(0),
        ));
    }

    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(20.0),
            top: Val::Px(18.0),
            bottom: Val::Px(18.0),
            width: Val::Percent(45.5),
            padding: UiRect::axes(Val::Px(20.0), Val::Px(16.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            border: UiRect::all(Val::Px(3.0)),
            ..default()
        },
        BackgroundColor(PANEL_STEEL),
        BorderColor(GOLD_FRAME),
        BorderRadius::all(Val::Px(14.0)),
        ZIndex(10),
    ))
    .with_children(|p| {
        spawn_rivet(p, Some(8.0), None, Some(8.0), None);
        spawn_rivet(p, None, Some(8.0), Some(8.0), None);
        spawn_rivet(p, Some(8.0), None, None, Some(8.0));
        spawn_rivet(p, None, Some(8.0), None, Some(8.0));

        p.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, align_items: AlignItems::Center, ..default() })
            .with_children(|top| {
                top.spawn((
                    Button,
                    Action::Cadillacs(CdinoAction::BackToLibrary),
                    Node { height: Val::Px(34.0), padding: UiRect::horizontal(Val::Px(14.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.8)), ..default() },
                    BackgroundColor(STEEL_BAR),
                    BorderColor(GOLD_RIM),
                    BorderRadius::all(Val::Px(17.0)),
                ))
                .with_children(|b| {
                    b.spawn((Text::new("< 返回库"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.5, ..default() }, TextColor(Color::WHITE)));
                });
                top.spawn((
                    Node { height: Val::Px(32.0), padding: UiRect::horizontal(Val::Px(12.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.4)), ..default() },
                    BackgroundColor(STEEL_BAR),
                    BorderColor(GOLD_RIM),
                    BorderRadius::all(Val::Px(16.0)),
                ))
                .with_children(|hs| {
                    hs.spawn((Text::new(format!("最高分 {:06}", g.save.high_score)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.0, ..default() }, TextColor(GOLD_TEXT)));
                });
            });

        p.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(2.0), ..default() })
            .with_children(|h| {
                h.spawn(Node { position_type: PositionType::Relative, justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
                    .with_children(|tw| {
                        tw.spawn((Text::new("恐龙快打"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 48.0, ..default() }, TextColor(Color::srgba(0.08, 0.04, 0.02, 0.92)), Node { position_type: PositionType::Absolute, left: Val::Px(3.0), top: Val::Px(4.0), ..default() }));
                        tw.spawn((Text::new("恐龙快打"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 48.0, ..default() }, TextColor(GOLD_TEXT)));
                    });
                h.spawn((Text::new("铁血清版重制 · 8大原版战役"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.5, ..default() }, TextColor(Color::srgb(0.92, 0.90, 0.84))));
            });

        p.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, column_gap: Val::Px(8.0), ..default() })
            .with_children(|hr| {
                for (i, hk) in CdHeroKind::ALL.iter().enumerate() {
                    let sel = g.save.selected_hero == i;
                    hr.spawn((
                        Button,
                        Action::Cadillacs(CdinoAction::SelectHero(i)),
                        Node {
                            flex_grow: 1.0,
                            flex_basis: Val::Px(0.0),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            overflow: Overflow::clip(),
                            border: UiRect::all(Val::Px(if sel { 3.0 } else { 1.6 })),
                            ..default()
                        },
                        BackgroundColor(if sel { ORANGE_SEL } else { Color::srgb(0.13, 0.15, 0.19) }),
                        BorderColor(if sel { GOLD_TEXT } else { Color::srgba(0.75, 0.72, 0.64, 0.55) }),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|c| {
                        if let Some(a) = assets {
                            c.spawn((
                                ImageNode::new(a.portraits[i].clone()),
                                Node { width: Val::Percent(100.0), height: Val::Px(96.0), ..default() },
                            ));
                        }
                        c.spawn(Node { width: Val::Percent(100.0), padding: UiRect::axes(Val::Px(4.0), Val::Px(6.0)), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(1.0), ..default() })
                            .with_children(|ft| {
                                ft.spawn((Text::new(hk.name()), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 16.0, ..default() }, TextColor(if sel { GOLD_TEXT } else { Color::WHITE })));
                                ft.spawn((Text::new(hk.title()), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 10.5, ..default() }, TextColor(Color::srgb(0.98, 0.90, 0.68))));
                            });
                    });
                }
            });

        let sel_hk = CdHeroKind::ALL[g.save.selected_hero.min(3)];
        p.spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.2)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.07, 0.09, 0.12, 0.78)),
            BorderColor(GOLD_RIM),
            BorderRadius::all(Val::Px(6.0)),
        ))
        .with_children(|sk| {
            sk.spawn((
                Text::new(format!("{} · 冲刺技: {} | 无损必杀: {}", sel_hk.name(), sel_hk.dash_move_name(), sel_hk.rising_move_name())),
                TextLayout::new_with_no_wrap(),
                TextFont { font: art.font.clone(), font_size: 11.5, ..default() },
                TextColor(GOLD_TEXT),
            ));
        });

        p.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::SpaceBetween, row_gap: Val::Px(5.0), ..default() })
            .with_children(|sr| {
                for i in 0..CD_TOTAL_STAGES {
                    let sd = stage_def(i);
                    let sel = g.save.selected_stage == i;
                    let cleared = g.save.cleared.get(i).copied().unwrap_or(false);
                    let st_txt = if cleared {
                        format!("{} {}★", sd.code, sd.name)
                    } else {
                        format!("{} {}", sd.code, sd.name)
                    };
                    sr.spawn((
                        Button,
                        Action::Cadillacs(CdinoAction::SelectStage(i)),
                        Node {
                            width: Val::Percent(23.8),
                            height: Val::Px(30.0),
                            padding: UiRect::horizontal(Val::Px(4.0)),
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            overflow: Overflow::clip(),
                            border: UiRect::all(Val::Px(if sel { 2.2 } else { 1.3 })),
                            ..default()
                        },
                        BackgroundColor(if sel { ORANGE_SEL } else { STEEL_BAR }),
                        BorderColor(if sel { GOLD_TEXT } else { Color::srgba(0.68, 0.72, 0.78, 0.45) }),
                        BorderRadius::all(Val::Px(6.0)),
                    ))
                    .with_children(|b| {
                        b.spawn((Text::new(st_txt), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 10.6, ..default() }, TextColor(if sel { GOLD_TEXT } else { Color::WHITE })));
                    });
                }
            });

        p.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, column_gap: Val::Px(10.0), ..default() })
            .with_children(|lr| {
                for (lbl, five) in [("经典 3命", false), ("畅玩 5命", true)] {
                    let on = g.save.five_lives == five;
                    lr.spawn((
                        Button,
                        Action::Cadillacs(CdinoAction::SetFiveLives(five)),
                        Node { flex_grow: 1.0, flex_basis: Val::Px(0.0), height: Val::Px(38.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(if on { 2.2 } else { 1.5 })), ..default() },
                        BackgroundColor(if on { ORANGE_BTN } else { STEEL_BAR }),
                        BorderColor(if on { GOLD_TEXT } else { GOLD_RIM }),
                        BorderRadius::all(Val::Px(8.0)),
                    ))
                    .with_children(|b| {
                        b.spawn((Text::new(lbl), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.5, ..default() }, TextColor(Color::WHITE)));
                    });
                }
            });

        p.spawn((
            Button,
            Action::Cadillacs(CdinoAction::StartSelectedStage),
            Node { width: Val::Percent(100.0), height: Val::Px(48.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.4)), ..default() },
            BackgroundColor(ORANGE_BTN),
            BorderColor(GOLD_TEXT),
            BorderRadius::all(Val::Px(10.0)),
        ))
        .with_children(|b| {
            b.spawn((Text::new("开始闯关 >"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 21.0, ..default() }, TextColor(Color::WHITE)));
        });
    });
}

fn spawn_touch_btn<M: Component>(
    parent: &mut ChildSpawnerCommands,
    font: &Handle<Font>,
    marker: M,
    icon: Option<Handle<Image>>,
    icon_sz: f32,
    cn: &str,
    en: &str,
    right: f32,
    bottom: f32,
    size: f32,
    bg: Color,
    rim: Color,
    cn_size: f32,
    en_size: f32,
    is_atk_label: bool,
) {
    parent
        .spawn((
            marker,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(right),
                bottom: Val::Px(bottom),
                width: Val::Px(size),
                height: Val::Px(size),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(1.0),
                border: UiRect::all(Val::Px(if size >= 115.0 { 3.0 } else { 2.2 })),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(rim),
            BorderRadius::all(Val::Px(size * 0.5)),
            ZIndex(2000),
        ))
        .with_children(|b| {
            if let Some(h) = icon {
                b.spawn((ImageNode::new(h), Node { width: Val::Px(icon_sz), height: Val::Px(icon_sz), ..default() }));
            }
            if is_atk_label {
                b.spawn((CdAtkLabel, Text::new(cn), TextLayout::new_with_no_wrap(), TextFont { font: font.clone(), font_size: cn_size, ..default() }, TextColor(Color::WHITE)));
            } else {
                b.spawn((Text::new(cn), TextLayout::new_with_no_wrap(), TextFont { font: font.clone(), font_size: cn_size, ..default() }, TextColor(Color::WHITE)));
            }
            b.spawn((Text::new(en), TextLayout::new_with_no_wrap(), TextFont { font: font.clone(), font_size: en_size, ..default() }, TextColor(GOLD_TEXT)));
        });
}

fn build_battle(root: &mut ChildSpawnerCommands, art: &Art, g: &CadillacsGame, assets: Option<&CdinoAssets>) {
    let hero_idx = g.save.selected_hero.min(3);
    root.spawn((
        CdArenaShake,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            overflow: Overflow::clip(),
            ..default()
        },
    )).with_children(|arena| {
        if let Some(a) = assets {
            // 1. Mirrored scrolling comic backdrops (ZIndex 0) — dedicated 8-stage slots
            let bg = a.bg_stages[g.stage_idx.min(7)].clone();
            for i in 0..2 {
                let mut img = ImageNode::new(bg.clone());
                if i == 1 { img.flip_x = true; }
                arena.spawn((
                    CdBgTile(i),
                    img,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(if i == 0 { 0.0 } else { 100.0 }),
                        top: Val::Px(0.0),
                        width: Val::Percent(100.5),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    ZIndex(0),
                ));
            }
            // 2. Transparent ground contact shadow canvas (ZIndex 2)
            arena.spawn((
                ImageNode::new(a.shadow_canvas.clone()),
                Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                ZIndex(2),
            ));
            // 3. Pooled 2.5D Y-sorted GPU sprites (ZIndex 100..900)
            for i in 0..MAX_CRATES {
                arena.spawn((
                    CdCrateSprite(i),
                    ImageNode::new(a.prop_crate.clone()),
                    Node { position_type: PositionType::Absolute, left: Val::Percent(-25.0), top: Val::Percent(-25.0), width: Val::Percent(8.0), height: Val::Percent(16.0), ..default() },
                    Visibility::Hidden,
                    ZIndex(100),
                ));
            }
            for i in 0..MAX_PICKUPS {
                arena.spawn((
                    CdPickupSprite(i),
                    ImageNode::new(a.item_roast_meat.clone()),
                    Node { position_type: PositionType::Absolute, left: Val::Percent(-25.0), top: Val::Percent(-25.0), width: Val::Percent(7.0), height: Val::Percent(8.0), ..default() },
                    Visibility::Hidden,
                    ZIndex(100),
                ));
            }
            arena.spawn((
                CdParkedCarSprite,
                ImageNode::new(a.cadillac_car.clone()),
                Node { position_type: PositionType::Absolute, left: Val::Percent(-40.0), top: Val::Percent(-40.0), width: Val::Percent(30.0), height: Val::Percent(32.0), ..default() },
                Visibility::Hidden,
                ZIndex(490),
            ));
            arena.spawn((
                CdHeroSprite,
                ImageNode::new(a.hero_mustapha_idle.clone()),
                Node { position_type: PositionType::Absolute, left: Val::Percent(-25.0), top: Val::Percent(-25.0), width: Val::Percent(12.0), height: Val::Percent(36.0), ..default() },
                Transform::default(),
                Visibility::Hidden,
                ZIndex(500),
            ));
            arena.spawn((
                CdCarriedProp,
                ImageNode::new(a.prop_barrel.clone()),
                Node { position_type: PositionType::Absolute, left: Val::Percent(-25.0), top: Val::Percent(-25.0), width: Val::Percent(5.0), height: Val::Percent(18.0), ..default() },
                Visibility::Hidden,
                ZIndex(505),
            ));
            for i in 0..MAX_ENEMIES {
                arena.spawn((
                    CdEnemySprite(i),
                    ImageNode::new(a.enemy_punk_stand.clone()),
                    Node { position_type: PositionType::Absolute, left: Val::Percent(-25.0), top: Val::Percent(-25.0), width: Val::Percent(12.0), height: Val::Percent(32.0), ..default() },
                    Transform::default(),
                    Visibility::Hidden,
                    ZIndex(500),
                ));
            }
            // 4. Transparent comic starburst / speed-line VFX overlay (ZIndex 1800)
            arena.spawn((
                ImageNode::new(a.vfx_canvas.clone()),
                Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                ZIndex(1800),
            ));
        }

        // 5. Comic popups inside shaking arena (ZIndex 1900)
        for i in 0..MAX_POPUPS {
            arena.spawn((
                CdPopupText(i),
                Text::new(""),
                TextLayout::new_with_no_wrap(),
                TextFont { font: art.font.clone(), font_size: 28.0, ..default() },
                TextColor(GOLD_TEXT),
                Node { position_type: PositionType::Absolute, left: Val::Percent(-20.0), top: Val::Percent(-20.0), ..default() },
                Visibility::Hidden,
                ZIndex(1900),
            ));
        }
    });

    // Rock-steady HUD & touch controls placed directly on `root` (outside CdArenaShake!)
    root.spawn((
        CdGoArrow,
        Node { position_type: PositionType::Absolute, right: Val::Px(26.0), top: Val::Px(132.0), ..default() },
        Visibility::Hidden,
        ZIndex(1950),
    ))
    .with_children(|gw| {
        for (ox, oy) in [(-2.0_f32, -2.0_f32), (2.0, -2.0), (-2.0, 2.0), (2.5, 3.0)] {
            gw.spawn((
                Text::new("GO! >>>"),
                TextLayout::new_with_no_wrap(),
                TextFont { font: art.font.clone(), font_size: 36.0, ..default() },
                TextColor(Color::srgba(0.08, 0.04, 0.02, 0.92)),
                Node { position_type: PositionType::Absolute, left: Val::Px(ox), top: Val::Px(oy), ..default() },
            ));
        }
        gw.spawn((
            Text::new("GO! >>>"),
            TextLayout::new_with_no_wrap(),
            TextFont { font: art.font.clone(), font_size: 36.0, ..default() },
            TextColor(Color::srgb(1.0, 0.84, 0.22)),
        ));
    });

    // Top-left compact hero portrait + score/lives + red-backed yellow HP bar (matches V2 02_rooftop)
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(14.0),
            top: Val::Px(10.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
            border: UiRect::all(Val::Px(1.8)),
            ..default()
        },
        BackgroundColor(STEEL_BAR),
        BorderColor(GOLD_RIM),
        BorderRadius::all(Val::Px(10.0)),
        ZIndex(2000),
    ))
    .with_children(|pl| {
        if let Some(a) = assets {
            pl.spawn((
                Node { width: Val::Px(48.0), height: Val::Px(48.0), overflow: Overflow::clip(), border: UiRect::all(Val::Px(2.0)), ..default() },
                BorderColor(GOLD_TEXT),
                BorderRadius::all(Val::Px(6.0)),
            ))
            .with_children(|fr| {
                fr.spawn((ImageNode::new(a.portraits[hero_idx].clone()), Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
            });
        }
        pl.spawn(Node { flex_direction: FlexDirection::Column, justify_content: JustifyContent::Center, row_gap: Val::Px(4.0), padding: UiRect::right(Val::Px(4.0)), ..default() })
            .with_children(|hp| {
                hp.spawn((CdScoreText, Text::new(format!("1P  {:06}  ×{}", g.score, g.hero.lives)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 15.0, ..default() }, TextColor(GOLD_TEXT)));
                hp.spawn((
                    Node { width: Val::Px(196.0), height: Val::Px(14.0), overflow: Overflow::clip(), border: UiRect::all(Val::Px(1.5)), ..default() },
                    BackgroundColor(Color::srgb(0.76, 0.14, 0.14)),
                    BorderColor(Color::srgba(1.0, 0.92, 0.56, 0.85)),
                    BorderRadius::all(Val::Px(4.0)),
                ))
                .with_children(|tr| {
                    tr.spawn((CdHeroHpFill, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgb(0.99, 0.88, 0.18)), BorderRadius::all(Val::Px(3.0))));
                });
            });
    });

    // Directly beneath hero block: compact enemy / Boss HP bar
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(14.0),
            top: Val::Px(74.0),
            width: Val::Px(188.0),
            padding: UiRect::axes(Val::Px(10.0), Val::Px(5.0)),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(3.0),
            border: UiRect::all(Val::Px(1.6)),
            ..default()
        },
        BackgroundColor(STEEL_BAR),
        BorderColor(Color::srgba(0.95, 0.34, 0.24, 0.82)),
        BorderRadius::all(Val::Px(8.0)),
        ZIndex(2000),
    ))
    .with_children(|t| {
        t.spawn((CdTargetText, Text::new(format!("{} {}", g.def.code, g.def.name)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.0, ..default() }, TextColor(Color::WHITE)));
        t.spawn((Node { width: Val::Px(168.0), height: Val::Px(10.0), overflow: Overflow::clip(), ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.68)), BorderRadius::all(Val::Px(3.5))))
            .with_children(|tr| { tr.spawn((CdTargetHpFill, Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgb(0.94, 0.30, 0.22)), BorderRadius::all(Val::Px(3.5)))); });
    });

    // Top-right combo hit badge (shown when combo_hits >= 2)
    root.spawn((
        CdComboBadge,
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(14.0),
            top: Val::Px(58.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
            border: UiRect::all(Val::Px(1.8)),
            ..default()
        },
        BackgroundColor(STEEL_BAR),
        BorderColor(GOLD_TEXT),
        BorderRadius::all(Val::Px(10.0)),
        Visibility::Hidden,
        ZIndex(2000),
    ))
    .with_children(|cb| {
        cb.spawn((
            CdComboText,
            Text::new("2 HITS!"),
            TextLayout::new_with_no_wrap(),
            TextFont { font: art.font.clone(), font_size: 16.0, ..default() },
            TextColor(GOLD_TEXT),
        ));
    });

    // Top-center transient stage intro banner (visible while stage_intro_t > 0.0)
    root.spawn((
        CdStageBanner,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Px(62.0),
            width: Val::Px(260.0),
            margin: UiRect::left(Val::Px(-130.0)),
            padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.08, 0.10, 0.14, 0.86)),
        BorderColor(GOLD_TEXT),
        BorderRadius::all(Val::Px(10.0)),
        Visibility::Hidden,
        ZIndex(2000),
    ))
    .with_children(|sb| {
        sb.spawn((
            CdStageBannerText,
            Text::new(format!("STAGE {} · {}", g.def.code, g.def.name)),
            TextLayout::new_with_no_wrap(),
            TextFont { font: art.font.clone(), font_size: 17.0, ..default() },
            TextColor(GOLD_TEXT),
        ));
    });

    // Top-center bold yellow TIME 99 arcade countdown badge
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(50.0),
            top: Val::Px(10.0),
            width: Val::Px(112.0),
            height: Val::Px(42.0),
            margin: UiRect::left(Val::Px(-56.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(2.0)),
            ..default()
        },
        BackgroundColor(STEEL_BAR),
        BorderColor(GOLD_TEXT),
        BorderRadius::all(Val::Px(10.0)),
        ZIndex(2000),
    ))
    .with_children(|tm| {
        tm.spawn((CdTimerText, Text::new("TIME 99"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 19.0, ..default() }, TextColor(GOLD_TEXT)));
    });

    // Top-right cluster: weapon badge + < 返回 + 暂停
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(14.0),
            top: Val::Px(10.0),
            height: Val::Px(42.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: Val::Px(8.0),
            ..default()
        },
        ZIndex(2000),
    ))
    .with_children(|rhs| {
        rhs.spawn((Node { height: Val::Px(40.0), padding: UiRect::horizontal(Val::Px(11.0)), flex_shrink: 0.0, flex_direction: FlexDirection::Row, justify_content: JustifyContent::Center, align_items: AlignItems::Center, column_gap: Val::Px(6.0), border: UiRect::all(Val::Px(1.8)), ..default() }, BackgroundColor(STEEL_BAR), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(10.0))))
            .with_children(|w| {
                w.spawn((CdWeaponText, Text::new("徒手连击"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.5, ..default() }, TextColor(GOLD_TEXT)));
                if let Some(a) = assets {
                    w.spawn((
                        CdWeaponIcon,
                        ImageNode::new(a.icon_shotgun.clone()),
                        Node { width: Val::Px(54.0), height: Val::Px(21.0), ..default() },
                        Visibility::Hidden,
                    ));
                }
            });
        rhs.spawn((Button, Action::Cadillacs(CdinoAction::BackToTitle), Node { height: Val::Px(40.0), padding: UiRect::horizontal(Val::Px(12.0)), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.8)), ..default() }, BackgroundColor(STEEL_BAR), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(20.0))))
            .with_children(|b| { b.spawn((Text::new("< 返回"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.0, ..default() }, TextColor(Color::WHITE))); });
        rhs.spawn((Button, Action::Cadillacs(CdinoAction::TogglePause), Node { height: Val::Px(40.0), padding: UiRect::horizontal(Val::Px(12.0)), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.8)), ..default() }, BackgroundColor(STEEL_BAR), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(20.0))))
            .with_children(|b| { b.spawn((Text::new("暂停"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.0, ..default() }, TextColor(Color::WHITE))); });
    });

    // Bottom-left joystick & zero-overlap 4-button arc (locked to V2 02_rooftop ergonomics)
    root.spawn((CdStickBase, Node { position_type: PositionType::Absolute, left: Val::Px(22.0), bottom: Val::Px(22.0), width: Val::Px(156.0), height: Val::Px(156.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.5)), ..default() }, BackgroundColor(Color::srgba(0.08, 0.10, 0.14, 0.36)), BorderColor(Color::srgba(0.92, 0.94, 0.96, 0.58)), BorderRadius::all(Val::Px(78.0)), ZIndex(2000)))
        .with_children(|j| { j.spawn((CdStickKnob, Node { width: Val::Px(64.0), height: Val::Px(64.0), border: UiRect::all(Val::Px(2.5)), ..default() }, BackgroundColor(Color::srgba(0.18, 0.22, 0.26, 0.68)), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(32.0)))); });

    spawn_touch_btn(root, &art.font, CdDashBtn, assets.map(|a| a.icon_dash.clone()), 24.0, if g.hero.in_car { "加速" } else { "冲刺" }, "DASH", 162.0, 26.0, 78.0, DASH_BTN, GOLD_TEXT, 14.0, 9.0, false);
    spawn_touch_btn(root, &art.font, CdSpBtn, assets.map(|a| a.icon_sp.clone()), 26.0, "必杀", "SP", 26.0, 162.0, 86.0, SP_BTN, GOLD_TEXT, 15.0, 10.0, false);
    spawn_touch_btn(root, &art.font, CdJumpBtn, assets.map(|a| a.icon_jump.clone()), 30.0, if g.hero.in_car { "下车" } else { "跳跃" }, "JUMP", 140.0, 118.0, 94.0, JUMP_BTN, Color::srgba(0.62, 0.94, 0.96, 0.85), 17.0, 10.0, false);
    spawn_touch_btn(root, &art.font, CdAtkBtn, assets.map(|a| a.icon_fist.clone()), 40.0, g.context_atk_label(), "ATK", 22.0, 22.0, 126.0, ATK_BTN, GOLD_TEXT, 22.0, 11.5, true);

    if g.paused || g.outcome != CdOutcome::Playing {
        let (title, sub, p_lbl, p_act) = if g.paused {
            ("暂停", format!("第 {} 关 · {} | 得分 {}", g.stage_idx + 1, g.def.name, g.score), "继续闯关", CdinoAction::TogglePause)
        } else {
            match g.outcome {
                CdOutcome::StageClear => {
                    let nd = if g.no_death_bonus > 0 { format!(" | 零阵亡 +{}", g.no_death_bonus) } else { String::new() };
                    ("关卡清除！", format!("评价 {} | 最高连击 {} | 时间 +{}{}", g.stage_rank(), g.max_combo, g.clear_time_bonus, nd), "进入下一关 >", CdinoAction::NextStage)
                }
                CdOutcome::CampaignVictory => {
                    let nd = if g.no_death_bonus > 0 { format!(" | 零阵亡 +{}", g.no_death_bonus) } else { String::new() };
                    ("全线通关！", format!("评价 {} | 总分 {} | 时间 +{}{}", g.stage_rank(), g.score, g.clear_time_bonus, nd), "重战最终关", CdinoAction::RestartStage)
                }
                _ => ("闯关失败", format!("得分 {}", g.score), "重新挑战", CdinoAction::RestartStage),
            }
        };
        root.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.58)), ZIndex(2500)))
            .with_children(|ov| {
                ov.spawn((Node { width: Val::Px(400.0), padding: UiRect::all(Val::Px(24.0)), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(14.0), border: UiRect::all(Val::Px(2.4)), ..default() }, BackgroundColor(Color::srgb(0.11, 0.12, 0.14)), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(18.0))))
                    .with_children(|m| {
                        m.spawn((Text::new(title), TextFont { font: art.font.clone(), font_size: 30.0, ..default() }, TextColor(GOLD_TEXT)));
                        m.spawn((Text::new(sub), TextFont { font: art.font.clone(), font_size: 16.0, ..default() }, TextColor(Color::WHITE)));
                        if g.paused {
                            m.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(3.0),
                                    border: UiRect::all(Val::Px(1.2)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.06, 0.08, 0.11, 0.82)),
                                BorderColor(GOLD_RIM),
                                BorderRadius::all(Val::Px(10.0)),
                            ))
                            .with_children(|gl| {
                                gl.spawn((Text::new("出招指南"), TextFont { font: art.font.clone(), font_size: 13.5, ..default() }, TextColor(GOLD_TEXT)));
                                for line in [
                                    "• 双击前方向 / 冲刺 + 拳：疾风冲刺飞踢",
                                    "• 贴身抓领：拳×2 膝撞 → 推方向+拳 过肩摔",
                                    "• ↓↑ + 拳（或 I 键）：无损招牌升龙技",
                                    "• 蓝油桶/巨石举起投掷；满血吃肉额外加分",
                                ] {
                                    gl.spawn((Text::new(line), TextFont { font: art.font.clone(), font_size: 12.0, ..default() }, TextColor(Color::srgb(0.90, 0.90, 0.86))));
                                }
                            });
                        }
                        m.spawn((Button, Action::Cadillacs(p_act), Node { width: Val::Percent(100.0), height: Val::Px(44.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(ORANGE_BTN), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(12.0))))
                            .with_children(|b| { b.spawn((Text::new(p_lbl), TextFont { font: art.font.clone(), font_size: 17.5, ..default() }, TextColor(Color::WHITE))); });
                        m.spawn((Button, Action::Cadillacs(CdinoAction::BackToTitle), Node { width: Val::Percent(100.0), height: Val::Px(40.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.6)), ..default() }, BackgroundColor(STEEL_BAR), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(12.0))))
                            .with_children(|b| { b.spawn((Text::new("返回选人主页"), TextFont { font: art.font.clone(), font_size: 15.5, ..default() }, TextColor(Color::WHITE))); });
                    });
            });
    }
}
