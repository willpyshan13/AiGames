//! 《超级玛丽》V3 选关主页、单行顶栏 HUD、高清 GPU 精灵池、多指滑动组合触控与 8-bit 合成音效。

use super::*;
use crate::mario_canvas::{self, MARIO_CH, MARIO_CW};
use crate::mario_game::{
    MarioEnemyState, MarioForm, MarioGame, MarioInput, MarioItemKind, MarioOutcome, MarioScreen,
    MarioSfx,
};
use crate::mario_levels::{
    stage_def, MarioEnemyKind, MARIO_DESIGN_H, MARIO_DESIGN_W, MARIO_TOTAL_STAGES,
};
use bevy::image::ImageSampler;
use bevy::render::render_asset::RenderAssetUsages;

const MAX_POPUPS: usize = 8;
const MAX_ENEMY_SPRITES: usize = 24;
const MAX_ITEM_SPRITES: usize = 8;

const BG_DARK: Color = Color::srgb(0.06, 0.10, 0.18);
const BAR_BG: Color = Color::srgba(0.08, 0.13, 0.21, 0.90);
const PANEL_BG: Color = Color::srgba(0.08, 0.13, 0.22, 0.92);
const CARD_IDLE: Color = Color::srgba(0.14, 0.22, 0.34, 0.92);
const CARD_SEL: Color = Color::srgba(0.90, 0.46, 0.11, 0.96);
const GOLD_RIM: Color = Color::srgba(0.92, 0.74, 0.34, 0.92);
const SILVER_RIM: Color = Color::srgba(0.76, 0.83, 0.92, 0.92);
const GOLD_TEXT: Color = Color::srgb(1.0, 0.86, 0.32);
const RED_BTN: Color = Color::srgb(0.88, 0.24, 0.13);

const BTN_IDLE: [Color; 5] = [
    Color::srgba(0.22, 0.28, 0.36, 0.88), // Left
    Color::srgba(0.22, 0.28, 0.36, 0.88), // Right
    Color::srgba(0.12, 0.17, 0.25, 0.88), // Down
    Color::srgba(0.89, 0.38, 0.14, 0.92), // Run/Fire
    Color::srgba(0.18, 0.70, 0.34, 0.94), // Jump
];
const BTN_ON: [Color; 5] = [
    Color::srgba(0.38, 0.48, 0.62, 0.98),
    Color::srgba(0.38, 0.48, 0.62, 0.98),
    Color::srgba(0.28, 0.38, 0.52, 0.98),
    Color::srgba(1.0, 0.56, 0.24, 0.99),
    Color::srgba(0.32, 0.84, 0.46, 0.99),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MarioAction {
    BackToLibrary,
    SelectStage(usize),
    SetFiveLives(bool),
    ToggleAutoRun,
    StartSelectedStage,
    TogglePause,
    RestartStage,
    NextStage,
    BackToTitle,
    #[allow(dead_code)]
    QaShowcaseOverworld,
    #[allow(dead_code)]
    QaShowcaseCastle,
    #[allow(dead_code)]
    QaForceClear,
}

#[derive(Resource, Default)]
pub(super) struct MarioInputState {
    pub visual: [bool; 5], // left, right, down, run/fire, jump
    pub prev_run: bool,
    pub prev_jump: bool,
    pub run_slide_touch: Option<u64>,
}

#[derive(Resource)]
pub(super) struct MarioAssets {
    canvas: Handle<Image>,
    buf: Vec<u8>,
    title_scene: Handle<Image>,
    bg_stages: [Handle<Image>; 4],
    hero_big: [Handle<Image>; 6],   // idle, run1, run2, jump, crouch, skid
    hero_small: [Handle<Image>; 4], // idle, run1, run2, jump
    hero_fire: [Handle<Image>; 6],  // idle, run1, run2, jump, throw, crouch
    goomba: [Handle<Image>; 3],     // 1, 2, flat
    koopa_green: [Handle<Image>; 3],// 1, 2, shell
    koopa_red: [Handle<Image>; 3],  // 1, 2, shell
    piranha: [Handle<Image>; 2],    // open, closed
    bowser: [Handle<Image>; 2],     // walk, fire
    items: [Handle<Image>; 4],      // mushroom, 1up, fire_flower, star
    sfx_jump: Handle<AudioSource>,
    sfx_coin: Handle<AudioSource>,
    sfx_bump: Handle<AudioSource>,
    sfx_break: Handle<AudioSource>,
    sfx_appear: Handle<AudioSource>,
    sfx_powerup: Handle<AudioSource>,
    sfx_stomp: Handle<AudioSource>,
    sfx_kick: Handle<AudioSource>,
    sfx_fireball: Handle<AudioSource>,
    sfx_shrink: Handle<AudioSource>,
    sfx_oneup: Handle<AudioSource>,
    sfx_flag: Handle<AudioSource>,
    sfx_bowser: Handle<AudioSource>,
}

#[derive(Component)] pub(super) struct MarioLeftBtn;
#[derive(Component)] pub(super) struct MarioRightBtn;
#[derive(Component)] pub(super) struct MarioDownBtn;
#[derive(Component)] pub(super) struct MarioRunBtn;
#[derive(Component)] pub(super) struct MarioJumpBtn;
#[derive(Component)] pub(super) struct MarioPopupText(usize);
#[derive(Component)] pub(super) struct MarioBgLayer;
#[derive(Component)] pub(super) struct MarioHeroSprite;
#[derive(Component)] pub(super) struct MarioEnemySprite(usize);
#[derive(Component)] pub(super) struct MarioItemSprite(usize);

#[derive(Component, Clone, Copy, Debug)]
pub(super) enum MarioHudText {
    Score,
    Coins,
    World,
    Timer,
    LivesForm,
}

#[derive(Component, Clone, Copy, Debug)]
pub(super) enum MarioHudNode {
    ArenaShake,
}

#[derive(Component, Clone, Copy, Debug)]
pub(super) enum MarioHudBg {
    Btn(usize),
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

fn synth_chip_wav(duration: f32, f0: f32, f1: f32, square: bool, noise_mix: f32, gain: f32) -> AudioSource {
    const SR: u32 = 22_050;
    let count = (duration * SR as f32).round().max(1.0) as usize;
    let mut seed: u32 = 0x3F12_89AB;
    let mut phase = 0.0_f32;
    let mut samples = Vec::with_capacity(count);
    for i in 0..count {
        let t = i as f32 / count as f32;
        let freq = f0 + (f1 - f0) * t;
        phase += std::f32::consts::TAU * freq / SR as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        let tone = if square { if phase.sin() >= 0.0 { 0.85 } else { -0.85 } } else { phase.sin() };
        let env = (i as f32 / (0.004 * SR as f32)).min(1.0) * (1.0 - t).powf(1.3);
        let wave = tone * (1.0 - noise_mix) + noise * noise_mix;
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
    for s in samples { bytes.extend_from_slice(&s.to_le_bytes()); }
    AudioSource { bytes: bytes.into() }
}

fn synth_chip_melody(notes: &[(f32, f32)], square: bool, gain: f32) -> AudioSource {
    const SR: u32 = 22_050;
    let total: usize = notes.iter().map(|(_, d)| (d * SR as f32).round().max(1.0) as usize).sum();
    let mut phase = 0.0_f32;
    let mut samples = Vec::with_capacity(total);
    for &(freq, dur) in notes {
        let count = (dur * SR as f32).round().max(1.0) as usize;
        for i in 0..count {
            let t = i as f32 / count as f32;
            phase += std::f32::consts::TAU * freq / SR as f32;
            let tone = if square { if phase.sin() >= 0.0 { 0.85 } else { -0.85 } } else { phase.sin() };
            let env = (i as f32 / (0.004 * SR as f32)).min(1.0) * (1.0 - t * 0.72);
            samples.push((tone * env * gain * i16::MAX as f32) as i16);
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

pub(super) fn setup_mario_assets(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<Assets<AudioSource>>,
    asset_server: Res<AssetServer>,
) {
    let buf = vec![0u8; (MARIO_CW * MARIO_CH * 4) as usize];
    let canvas = images.add(make_img(MARIO_CW, MARIO_CH, buf.clone()));

    let ld = |p: &str| asset_server.load(p.to_string());
    commands.insert_resource(MarioAssets {
        canvas,
        buf,
        title_scene: ld("mario/title_scene.webp"),
        bg_stages: [
            ld("mario/bg_1_1.webp"),
            ld("mario/bg_1_2.webp"),
            ld("mario/bg_1_3.webp"),
            ld("mario/bg_1_4.webp"),
        ],
        hero_big: [
            ld("mario/hero_big_idle.webp"),
            ld("mario/hero_big_run1.webp"),
            ld("mario/hero_big_run2.webp"),
            ld("mario/hero_big_jump.webp"),
            ld("mario/hero_big_crouch.webp"),
            ld("mario/hero_big_skid.webp"),
        ],
        hero_small: [
            ld("mario/hero_small_idle.webp"),
            ld("mario/hero_small_run1.webp"),
            ld("mario/hero_small_run2.webp"),
            ld("mario/hero_small_jump.webp"),
        ],
        hero_fire: [
            ld("mario/hero_fire_idle.webp"),
            ld("mario/hero_fire_run1.webp"),
            ld("mario/hero_fire_run2.webp"),
            ld("mario/hero_fire_jump.webp"),
            ld("mario/hero_fire_throw.webp"),
            ld("mario/hero_fire_crouch.webp"),
        ],
        goomba: [
            ld("mario/enemy_goomba_1.webp"),
            ld("mario/enemy_goomba_2.webp"),
            ld("mario/enemy_goomba_flat.webp"),
        ],
        koopa_green: [
            ld("mario/enemy_koopa_green_1.webp"),
            ld("mario/enemy_koopa_green_2.webp"),
            ld("mario/enemy_koopa_green_shell.webp"),
        ],
        koopa_red: [
            ld("mario/enemy_koopa_red_1.webp"),
            ld("mario/enemy_koopa_red_2.webp"),
            ld("mario/enemy_koopa_red_shell.webp"),
        ],
        piranha: [
            ld("mario/enemy_piranha_1.webp"),
            ld("mario/enemy_piranha_2.webp"),
        ],
        bowser: [
            ld("mario/boss_bowser_1.webp"),
            ld("mario/boss_bowser_fire.webp"),
        ],
        items: [
            ld("mario/item_mushroom.webp"),
            ld("mario/item_1up.webp"),
            ld("mario/item_fire_flower.webp"),
            ld("mario/item_star.webp"),
        ],
        sfx_jump: audio.add(synth_chip_wav(0.14, 340.0, 740.0, true, 0.04, 0.28)),
        sfx_coin: audio.add(synth_chip_melody(&[(988.0, 0.07), (1319.0, 0.16)], true, 0.26)),
        sfx_bump: audio.add(synth_chip_wav(0.09, 180.0, 95.0, true, 0.25, 0.34)),
        sfx_break: audio.add(synth_chip_wav(0.16, 220.0, 70.0, false, 0.78, 0.42)),
        sfx_appear: audio.add(synth_chip_wav(0.22, 320.0, 680.0, true, 0.03, 0.26)),
        sfx_powerup: audio.add(synth_chip_melody(&[(523.0, 0.055), (659.0, 0.055), (784.0, 0.055), (659.0, 0.055), (784.0, 0.055), (1046.0, 0.10)], true, 0.27)),
        sfx_stomp: audio.add(synth_chip_wav(0.10, 420.0, 130.0, true, 0.18, 0.34)),
        sfx_kick: audio.add(synth_chip_wav(0.12, 260.0, 580.0, true, 0.22, 0.34)),
        sfx_fireball: audio.add(synth_chip_wav(0.09, 520.0, 210.0, true, 0.35, 0.28)),
        sfx_shrink: audio.add(synth_chip_wav(0.28, 520.0, 140.0, true, 0.10, 0.32)),
        sfx_oneup: audio.add(synth_chip_melody(&[(659.0, 0.065), (784.0, 0.065), (1319.0, 0.065), (1046.0, 0.065), (1175.0, 0.065), (1568.0, 0.11)], true, 0.27)),
        sfx_flag: audio.add(synth_chip_melody(&[(523.0, 0.08), (659.0, 0.08), (784.0, 0.08), (1046.0, 0.12), (1319.0, 0.18)], true, 0.29)),
        sfx_bowser: audio.add(synth_chip_wav(0.42, 160.0, 52.0, true, 0.45, 0.40)),
    });
}

pub(super) fn apply_mario_action(s: &mut Session, act: MarioAction) {
    let g = &mut s.mario;
    match act {
        MarioAction::BackToLibrary => { s.library_open = true; s.world_dirty = true; s.ui_dirty = true; return; }
        MarioAction::SelectStage(i) => g.select_stage(i),
        MarioAction::SetFiveLives(v) => g.set_five_lives(v),
        MarioAction::ToggleAutoRun => g.toggle_auto_run(),
        MarioAction::StartSelectedStage => { let st = g.save.selected_stage; g.start_stage(st); }
        MarioAction::TogglePause => g.toggle_pause(),
        MarioAction::RestartStage => g.restart_stage(),
        MarioAction::NextStage => g.next_stage(),
        MarioAction::BackToTitle => g.back_to_title(),
        MarioAction::QaShowcaseOverworld => g.qa_setup_overworld_showcase(),
        MarioAction::QaShowcaseCastle => g.qa_setup_castle_showcase(),
        MarioAction::QaForceClear => g.qa_force_clear(),
    }
    if g.dirty_save { g.dirty_save = false; s.persist_mario(); }
    s.ui_dirty = true;
}

pub(super) fn update_mario_camera(camera: &mut Camera, projection: &mut Projection, transform: &mut Transform, ambient: &mut AmbientLight) {
    camera.viewport = None;
    camera.clear_color = ClearColorConfig::Custom(BG_DARK);
    ambient.color = Color::WHITE;
    ambient.brightness = 320.0;
    *projection = Projection::Perspective(PerspectiveProjection { fov: 0.58, near: 0.5, far: 120.0, ..default() });
    *transform = Transform::from_xyz(0.0, 2.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn mario_input(
    mut commands: Commands,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    btns_q: Query<(Option<&MarioLeftBtn>, Option<&MarioRightBtn>, Option<&MarioDownBtn>, Option<&MarioRunBtn>, Option<&MarioJumpBtn>, &ComputedNode, &GlobalTransform), Or<(With<MarioLeftBtn>, With<MarioRightBtn>, With<MarioDownBtn>, With<MarioRunBtn>, With<MarioJumpBtn>)>>,
    assets: Option<Res<MarioAssets>>,
    mut st: ResMut<MarioInputState>,
    mut session: ResMut<Session>,
) {
    if session.mode != GameMode::MushroomRun || session.library_open {
        *st = MarioInputState::default();
        return;
    }
    let dt = time.delta_secs();
    if session.mario.screen == MarioScreen::Title {
        session.mario.time += dt;
        *st = MarioInputState::default();
        return;
    }
    if keys.just_pressed(KeyCode::KeyP) && session.mario.outcome == MarioOutcome::Playing {
        apply_mario_action(&mut session, MarioAction::TogglePause);
        return;
    }

    let mut held = [false; 5]; // left, right, down, run/fire, jump
    let playing = session.mario.screen == MarioScreen::Playing
        && !session.mario.paused
        && session.mario.outcome == MarioOutcome::Playing;
    if playing {
        // Release slide tracker when that finger lifts
        if st.run_slide_touch.is_some_and(|id| touches.get_pressed(id).is_none()) {
            st.run_slide_touch = None;
        }
        if let Ok(window) = windows.single() {
            let factor = window.scale_factor();
            let active_touches: Vec<(u64, Vec2)> = touches.iter().map(|t| (t.id(), t.position() * factor)).collect();
            let mut pts: Vec<Vec2> = active_touches.iter().map(|&(_, p)| p).collect();
            if active_touches.is_empty() && mouse.pressed(MouseButton::Left) {
                if let Some(c) = window.cursor_position() { pts.push(c * factor); }
            }
            for (l, r, d, ru, j, n, tf) in &btns_q {
                let rad = n.size().x.max(n.size().y) * 0.5 * 1.18;
                let center = tf.translation().truncate();
                if rad <= 1.0 {
                    continue;
                }
                for &(tid, p) in &active_touches {
                    if (p - center).length() <= rad {
                        if ru.is_some() && touches.just_pressed(tid) {
                            st.run_slide_touch = Some(tid);
                        }
                        if j.is_some() && st.run_slide_touch == Some(tid) {
                            // Sliding thumb from 冲/火 -> 跳跃 holds sprint AND triggers jump!
                            held[3] = true;
                        }
                    }
                }
                if pts.iter().any(|p| (*p - center).length() <= rad) {
                    if l.is_some() { held[0] = true; }
                    else if r.is_some() { held[1] = true; }
                    else if d.is_some() { held[2] = true; }
                    else if ru.is_some() { held[3] = true; }
                    else if j.is_some() { held[4] = true; }
                }
            }
        }
    } else {
        st.run_slide_touch = None;
    }

    let run_edge = held[3] && !st.prev_run;
    let jump_edge = held[4] && !st.prev_jump;
    st.prev_run = held[3];
    st.prev_jump = held[4];
    st.visual = held;

    let mut mx = 0.0_f32;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) || held[0] { mx -= 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) || held[1] { mx += 1.0; }
    let crouch = keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) || held[2];
    let auto_run_on = session.mario.save.auto_run && mx.abs() > 0.1;
    let run_held = auto_run_on || keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::KeyJ) || keys.pressed(KeyCode::KeyZ) || held[3];
    let fire_pressed = keys.just_pressed(KeyCode::KeyJ) || keys.just_pressed(KeyCode::KeyZ) || keys.just_pressed(KeyCode::KeyF) || run_edge;
    let jump_pressed = keys.just_pressed(KeyCode::KeyW) || keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyK) || keys.just_pressed(KeyCode::KeyX) || jump_edge;
    let jump_held = keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::Space) || keys.pressed(KeyCode::KeyK) || keys.pressed(KeyCode::KeyX) || held[4];

    let prev_out = session.mario.outcome;
    session.mario.step(dt, MarioInput { move_x: mx, crouch, run_held, fire_pressed, jump_pressed, jump_held });
    if let Some(ref a) = assets {
        let mut played = 0usize;
        for ev in session.mario.sfx_queue.drain(..) {
            if played >= 3 { break; }
            let (h, vol) = match ev {
                MarioSfx::Jump => (a.sfx_jump.clone(), 0.24),
                MarioSfx::Coin => (a.sfx_coin.clone(), 0.24),
                MarioSfx::Bump => (a.sfx_bump.clone(), 0.26),
                MarioSfx::BreakBrick => (a.sfx_break.clone(), 0.34),
                MarioSfx::PowerUpAppear => (a.sfx_appear.clone(), 0.24),
                MarioSfx::PowerUp => (a.sfx_powerup.clone(), 0.30),
                MarioSfx::Stomp => (a.sfx_stomp.clone(), 0.28),
                MarioSfx::Kick => (a.sfx_kick.clone(), 0.30),
                MarioSfx::Fireball => (a.sfx_fireball.clone(), 0.22),
                MarioSfx::Shrink => (a.sfx_shrink.clone(), 0.30),
                MarioSfx::OneUp => (a.sfx_oneup.clone(), 0.30),
                MarioSfx::FlagClear => (a.sfx_flag.clone(), 0.32),
                MarioSfx::BowserFall => (a.sfx_bowser.clone(), 0.36),
            };
            play_sound(&mut commands, h, vol);
            played += 1;
        }
    } else {
        session.mario.sfx_queue.clear();
    }
    if session.mario.dirty_save { session.mario.dirty_save = false; session.persist_mario(); }
    if session.mario.outcome != prev_out { session.ui_dirty = true; }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn sync_mario_canvas(
    session: Res<Session>,
    st: Res<MarioInputState>,
    assets: Option<ResMut<MarioAssets>>,
    mut images: ResMut<Assets<Image>>,
    mut ui_set: ParamSet<(
        Query<(&MarioHudText, &mut Text, &mut TextColor)>,
        Query<(&MarioHudNode, &mut Node)>,
        Query<(&MarioHudBg, &mut BackgroundColor)>,
        Query<(&MarioPopupText, &mut Node, &mut Text, &mut TextColor, &mut Visibility)>,
        Query<(&mut Node, &mut ImageNode, &mut Visibility), With<MarioHeroSprite>>,
        Query<(&MarioEnemySprite, &mut Node, &mut ImageNode, &mut Visibility)>,
        Query<(&MarioItemSprite, &mut Node, &mut ImageNode, &mut Visibility)>,
        Query<&mut ImageNode, With<MarioBgLayer>>,
    )>,
) {
    if session.mode != GameMode::MushroomRun || session.library_open { return; }
    let Some(mut assets) = assets else { return; };
    let g = &session.mario;
    if g.screen == MarioScreen::Title {
        return;
    }

    // Render transparent foreground terrain, bricks, pipes, lava, bridges, firechains & FX
    mario_canvas::render_mario_canvas_layered(g, &mut assets.buf, true);
    if let Some(img) = images.get_mut(&assets.canvas) {
        if let Some(ref mut d) = img.data { if d.len() == assets.buf.len() { d.copy_from_slice(&assets.buf); } }
    }

    // Update backdrop image for current stage
    let bg_h = assets.bg_stages[g.stage_idx.min(3)].clone();
    for mut img in &mut ui_set.p7() {
        img.image = bg_h.clone();
    }

    // Sync Hero GPU Sprite (bottom-center anchored at world foot coords!)
    let h = &g.hero;
    let blink_hide = h.invuln_t > 0.0 && (g.time * 22.0).sin() > 0.0;
    let run_idx = if ((h.run_phase * 2.0) as i32) % 2 == 0 { 1 } else { 2 };
    let hero_img = match h.form {
        MarioForm::Small => {
            if !h.grounded { assets.hero_small[3].clone() }
            else if h.vx.abs() > 18.0 { assets.hero_small[run_idx].clone() }
            else { assets.hero_small[0].clone() }
        }
        MarioForm::Big => {
            if h.crouching { assets.hero_big[4].clone() }
            else if h.skidding { assets.hero_big[5].clone() }
            else if !h.grounded { assets.hero_big[3].clone() }
            else if h.vx.abs() > 18.0 { assets.hero_big[run_idx].clone() }
            else { assets.hero_big[0].clone() }
        }
        MarioForm::Fire => {
            if h.crouching { assets.hero_fire[5].clone() }
            else if h.fire_anim_t > 0.02 { assets.hero_fire[4].clone() }
            else if !h.grounded { assets.hero_fire[3].clone() }
            else if h.vx.abs() > 18.0 { assets.hero_fire[run_idx].clone() }
            else { assets.hero_fire[0].clone() }
        }
    };
    let (hero_w_px, hero_h_px) = if h.form == MarioForm::Small { (92.0, 100.0) } else { (118.0, 128.0) };
    let hero_tint = if h.hit_flash > 0.08 {
        Color::srgb(2.0, 1.85, 1.75)
    } else if h.star_t > 0.0 {
        match ((g.time * 18.0) as usize) % 3 {
            0 => Color::srgb(1.4, 1.3, 0.7),
            1 => Color::srgb(0.7, 1.35, 1.5),
            _ => Color::srgb(1.45, 0.85, 1.2),
        }
    } else {
        Color::WHITE
    };
    let (sh_x, sh_y) = if g.screen_shake > 0.2 {
        ((g.time * 72.0).sin() * g.screen_shake, (g.time * 96.0).cos() * g.screen_shake * 0.65)
    } else {
        (0.0, 0.0)
    };
    let sh_x_pct = sh_x / MARIO_DESIGN_W * 100.0;
    let sh_y_pct = sh_y / MARIO_DESIGN_H * 100.0;

    for (mut node, mut img, mut vis) in &mut ui_set.p4() {
        if blink_hide {
            *vis = Visibility::Hidden;
        } else {
            let wp = hero_w_px / MARIO_DESIGN_W * 100.0;
            let hp = hero_h_px / MARIO_DESIGN_H * 100.0;
            node.left = Val::Percent((h.x - g.cam_x) / MARIO_DESIGN_W * 100.0 - wp * 0.5 + sh_x_pct);
            node.top = Val::Percent((h.y + 4.0) / MARIO_DESIGN_H * 100.0 - hp + sh_y_pct);
            node.width = Val::Percent(wp);
            node.height = Val::Percent(hp);
            img.image = hero_img.clone();
            img.flip_x = h.facing < 0.0;
            img.color = hero_tint;
            *vis = Visibility::Visible;
        }
    }

    // Sync Enemies GPU Sprite Pool (skip Podoboo lava orb rendered on dynamic canvas)
    let anim_f = if ((g.time * 7.5) as i32) % 2 == 0 { 0 } else { 1 };
    for (tag, mut node, mut img, mut vis) in &mut ui_set.p5() {
        if let Some(e) = g.enemies.get(tag.0).filter(|e| e.alive && e.kind != MarioEnemyKind::Podoboo) {
            let sx = (e.x - g.cam_x) / MARIO_DESIGN_W * 100.0;
            if sx < -14.0 || sx > 114.0 {
                *vis = Visibility::Hidden;
                continue;
            }
            let (handle, w_px, h_px, flip) = match e.kind {
                MarioEnemyKind::Goomba => {
                    let h = if matches!(e.state, MarioEnemyState::Squashed(_)) {
                        assets.goomba[2].clone()
                    } else {
                        assets.goomba[anim_f].clone()
                    };
                    (h, 74.0, 74.0, false)
                }
                MarioEnemyKind::GreenKoopa => {
                    let is_shell = matches!(e.state, MarioEnemyState::ShellIdle | MarioEnemyState::ShellMoving);
                    let h = if is_shell { assets.koopa_green[2].clone() } else { assets.koopa_green[anim_f].clone() };
                    (h, 82.0, 92.0, e.facing < 0.0)
                }
                MarioEnemyKind::RedKoopa => {
                    let is_shell = matches!(e.state, MarioEnemyState::ShellIdle | MarioEnemyState::ShellMoving);
                    let h = if is_shell { assets.koopa_red[2].clone() } else { assets.koopa_red[anim_f].clone() };
                    (h, 82.0, 92.0, e.facing < 0.0)
                }
                MarioEnemyKind::PiranhaPlant => {
                    let p_f = if (g.time * 6.0).sin() > 0.0 { 0 } else { 1 };
                    (assets.piranha[p_f].clone(), 70.0, 82.0, false)
                }
                MarioEnemyKind::Bowser => {
                    let b_f = if e.fire_cd < 0.55 { 1 } else { 0 };
                    (assets.bowser[b_f].clone(), 196.0, 196.0, e.facing > 0.0)
                }
                MarioEnemyKind::Podoboo => unreachable!(),
            };
            let (wp, hp) = (w_px / MARIO_DESIGN_W * 100.0, h_px / MARIO_DESIGN_H * 100.0);
            let y_pad = if e.kind == MarioEnemyKind::Goomba { 4.0 } else if e.kind == MarioEnemyKind::Bowser { 8.0 } else { 4.0 };
            node.left = Val::Percent(sx - wp * 0.5 + sh_x_pct);
            node.top = Val::Percent((e.y + y_pad) / MARIO_DESIGN_H * 100.0 - hp + sh_y_pct);
            node.width = Val::Percent(wp);
            node.height = Val::Percent(hp);
            img.image = handle;
            img.flip_x = flip;
            img.color = Color::WHITE;
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Sync Items GPU Sprite Pool
    for (tag, mut node, mut img, mut vis) in &mut ui_set.p6() {
        if let Some(it) = g.items.get(tag.0).filter(|it| it.alive) {
            let emerge = it.emerge_t / 0.42 * 32.0;
            let wp = 54.0 / MARIO_DESIGN_W * 100.0;
            let hp = 54.0 / MARIO_DESIGN_H * 100.0;
            node.left = Val::Percent((it.x - g.cam_x) / MARIO_DESIGN_W * 100.0 - wp * 0.5 + sh_x_pct);
            node.top = Val::Percent((it.y + emerge.max(0.0) + 2.0) / MARIO_DESIGN_H * 100.0 - hp + sh_y_pct);
            node.width = Val::Percent(wp);
            node.height = Val::Percent(hp);
            img.image = match it.kind {
                MarioItemKind::SuperMushroom => assets.items[0].clone(),
                MarioItemKind::OneUpMushroom => assets.items[1].clone(),
                MarioItemKind::FireFlower => assets.items[2].clone(),
                MarioItemKind::SuperStar => assets.items[3].clone(),
            };
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    let timer_int = g.stage_timer.ceil().clamp(0.0, 400.0) as u32;
    let low_time = g.stage_timer < 100.0 && (g.time * 8.0).sin() > 0.0;
    for (tag, mut t, mut col) in &mut ui_set.p0() {
        match tag {
            MarioHudText::Score => t.0 = format!("分数 {:06}", g.score),
            MarioHudText::Coins => t.0 = format!("金币 ×{:02}", g.coins),
            MarioHudText::World => t.0 = format!("{} {}", g.def.code, g.def.name),
            MarioHudText::Timer => {
                t.0 = format!("TIME {timer_int:03}");
                col.0 = if low_time { Color::srgb(1.0, 0.34, 0.24) } else { GOLD_TEXT };
            }
            MarioHudText::LivesForm => t.0 = format!("♥×{} {}", g.hero.lives, g.hero.form.label()),
        }
    }
    for (tag, mut n) in &mut ui_set.p1() {
        match tag {
            MarioHudNode::ArenaShake => { n.left = Val::Px(sh_x); n.top = Val::Px(sh_y); }
        }
    }
    for (tag, mut bg) in &mut ui_set.p2() {
        match *tag {
            MarioHudBg::Btn(i) => {
                let idx = i.min(4);
                bg.0 = if st.visual[idx] { BTN_ON[idx] } else { BTN_IDLE[idx] };
            }
        }
    }
    for (tag, mut node, mut txt, mut col, mut vis) in &mut ui_set.p3() {
        if let Some(p) = g.popups.get(tag.0) {
            node.left = Val::Percent((p.x - g.cam_x) / MARIO_DESIGN_W * 100.0 - 2.0);
            node.top = Val::Percent(p.y / MARIO_DESIGN_H * 100.0);
            txt.0 = p.text.clone();
            col.0 = Color::srgba(p.color[0] as f32 / 255.0, p.color[1] as f32 / 255.0, p.color[2] as f32 / 255.0, (1.0 - p.age / p.max_age).clamp(0.0, 1.0));
            *vis = Visibility::Visible;
        } else { *vis = Visibility::Hidden; }
    }
}

pub(super) fn mario_ui(commands: &mut Commands, s: &Session, art: &Art, assets: Option<&MarioAssets>) {
    let g = &s.mario;
    commands.spawn((UiRoot, Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), overflow: Overflow::clip(), ..default() }, BackgroundColor(BG_DARK)))
        .with_children(|root| match g.screen {
            MarioScreen::Title => build_title(root, art, g, assets),
            MarioScreen::Playing => build_battle(root, art, g, assets),
        });
}

fn build_title(root: &mut ChildSpawnerCommands, art: &Art, g: &MarioGame, assets: Option<&MarioAssets>) {
    root.spawn(Node { width: Val::Percent(100.0), height: Val::Percent(100.0), position_type: PositionType::Relative, overflow: Overflow::clip(), ..default() }).with_children(|stage| {
        // Full-bleed AI sunlit 16-bit meadow background + approved V3 foreground diorama!
        if let Some(a) = assets {
            stage.spawn((ImageNode::new(a.bg_stages[0].clone()), Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
            stage.spawn((ImageNode::new(a.title_scene.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
        }

        // Top-left floating back pill
        stage.spawn((Button, Action::Mario(MarioAction::BackToLibrary), Node { position_type: PositionType::Absolute, left: Val::Percent(2.6), top: Val::Percent(3.2), height: Val::Px(38.0), padding: UiRect::horizontal(Val::Px(18.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(BAR_BG), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(19.0))))
            .with_children(|b| { b.spawn((Text::new("< 返回库"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 16.0, ..default() }, TextColor(Color::WHITE))); });

        // Left floating deep-navy gold-framed hub panel matching design_mario_v3_01_title.png
        stage.spawn((Node { position_type: PositionType::Absolute, left: Val::Percent(3.2), top: Val::Percent(13.0), width: Val::Percent(47.2), height: Val::Percent(76.5), padding: UiRect::axes(Val::Px(22.0), Val::Px(20.0)), flex_direction: FlexDirection::Column, justify_content: JustifyContent::SpaceBetween, border: UiRect::all(Val::Px(3.0)), ..default() }, BackgroundColor(PANEL_BG), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(22.0))))
            .with_children(|p| {
                // Title + crimson badge row
                p.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(6.0), ..default() }).with_children(|hdr| {
                    hdr.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(12.0), ..default() }).with_children(|tr| {
                        tr.spawn((Text::new("超级玛丽"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 52.0, ..default() }, TextColor(GOLD_TEXT)));
                        tr.spawn((Node { padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)), border: UiRect::all(Val::Px(1.8)), ..default() }, BackgroundColor(RED_BTN), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(14.0))))
                            .with_children(|tag| { tag.spawn((Text::new("· 复古重制"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 16.0, ..default() }, TextColor(Color::WHITE))); });
                    });
                    hdr.spawn((Text::new("经典 4 大主题关 · 隐藏通道与火焰形态"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 15.5, ..default() }, TextColor(Color::srgb(0.90, 0.94, 1.0))));
                });

                // 2x2 Stage Selector Grid
                p.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, flex_wrap: FlexWrap::Wrap, justify_content: JustifyContent::SpaceBetween, row_gap: Val::Px(10.0), ..default() }).with_children(|cr| {
                    for i in 0..MARIO_TOTAL_STAGES {
                        let d = stage_def(i);
                        let sel = g.save.selected_stage == i;
                        let cleared = g.save.cleared[i];
                        cr.spawn((Button, Action::Mario(MarioAction::SelectStage(i)), Node { width: Val::Percent(48.2), height: Val::Px(64.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(if sel { 2.8 } else { 1.6 })), ..default() }, BackgroundColor(if sel { CARD_SEL } else { CARD_IDLE }), BorderColor(if sel { GOLD_TEXT } else { Color::srgba(0.62, 0.72, 0.86, 0.65) }), BorderRadius::all(Val::Px(14.0))))
                            .with_children(|b| {
                                let mark = if cleared { " ★" } else { "" };
                                b.spawn((Text::new(format!("{} {}{}", d.code, d.name, mark)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 19.5, ..default() }, TextColor(Color::WHITE)));
                            });
                    }
                });

                // Compact mode pills row (5 lives / 3 lives / auto-run / high score)
                p.spawn(Node { width: Val::Percent(100.0), flex_direction: FlexDirection::Row, justify_content: JustifyContent::Center, column_gap: Val::Px(8.0), align_items: AlignItems::Center, ..default() }).with_children(|lr| {
                    for (val, lbl) in [(true, "5命模式"), (false, "经典3命")] {
                        let on = g.save.five_lives == val;
                        lr.spawn((Button, Action::Mario(MarioAction::SetFiveLives(val)), Node { height: Val::Px(32.0), padding: UiRect::horizontal(Val::Px(12.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.5)), ..default() }, BackgroundColor(if on { Color::srgb(0.18, 0.56, 0.34) } else { BAR_BG }), BorderColor(if on { GOLD_TEXT } else { GOLD_RIM }), BorderRadius::all(Val::Px(16.0))))
                            .with_children(|b| { b.spawn((Text::new(lbl), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.0, ..default() }, TextColor(Color::WHITE))); });
                    }
                    let ar_on = g.save.auto_run;
                    lr.spawn((Button, Action::Mario(MarioAction::ToggleAutoRun), Node { height: Val::Px(32.0), padding: UiRect::horizontal(Val::Px(12.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.5)), ..default() }, BackgroundColor(if ar_on { Color::srgb(0.84, 0.44, 0.14) } else { BAR_BG }), BorderColor(if ar_on { GOLD_TEXT } else { GOLD_RIM }), BorderRadius::all(Val::Px(16.0))))
                        .with_children(|b| { b.spawn((Text::new(if ar_on { "自动加速: 开" } else { "自动加速: 关" }), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.0, ..default() }, TextColor(Color::WHITE))); });
                    lr.spawn((Node { height: Val::Px(32.0), padding: UiRect::horizontal(Val::Px(12.0)), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.4)), ..default() }, BackgroundColor(BAR_BG), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(16.0))))
                        .with_children(|b| { b.spawn((Text::new(format!("最高 {:06}", g.save.high_score)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 12.5, ..default() }, TextColor(GOLD_TEXT))); });
                });

                // Large Start CTA button
                p.spawn((Button, Action::Mario(MarioAction::StartSelectedStage), Node { align_self: AlignSelf::Center, width: Val::Percent(76.0), height: Val::Px(54.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(3.0)), ..default() }, BackgroundColor(RED_BTN), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(27.0))))
                    .with_children(|b| { b.spawn((Text::new(format!("开始冒险 · {} >", stage_def(g.save.selected_stage).code)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 23.0, ..default() }, TextColor(Color::WHITE))); });
            });
    });
}

fn build_battle(root: &mut ChildSpawnerCommands, art: &Art, g: &MarioGame, assets: Option<&MarioAssets>) {
    root.spawn(Node { width: Val::Percent(100.0), height: Val::Percent(100.0), overflow: Overflow::clip(), ..default() }).with_children(|arena| {
        if let Some(a) = assets {
            // 1. Hand-painted AI scenic stage backdrop
            arena.spawn((MarioBgLayer, ImageNode::new(a.bg_stages[g.stage_idx.min(3)].clone()), Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
            // 2. Transparent dynamic foreground canvas (bricks, pipes, turf, lava, bridges, firechains, fireballs, FX)
            arena.spawn((MarioHudNode::ArenaShake, ImageNode::new(a.canvas.clone()), Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }));
            // 3. GPU Item Sprites Pool
            for i in 0..MAX_ITEM_SPRITES {
                arena.spawn((MarioItemSprite(i), ImageNode::new(a.items[0].clone()), Node { position_type: PositionType::Absolute, width: Val::Px(54.0), height: Val::Px(54.0), ..default() }, Visibility::Hidden));
            }
            // 4. GPU Enemy & Bowser Boss Sprites Pool (in front of turf so boots sit flush on ground!)
            for i in 0..MAX_ENEMY_SPRITES {
                arena.spawn((MarioEnemySprite(i), ImageNode::new(a.goomba[0].clone()), Node { position_type: PositionType::Absolute, width: Val::Px(74.0), height: Val::Px(74.0), ..default() }, Visibility::Hidden));
            }
            // 5. GPU Hero Sprite
            arena.spawn((MarioHeroSprite, ImageNode::new(a.hero_big[0].clone()), Node { position_type: PositionType::Absolute, width: Val::Px(118.0), height: Val::Px(128.0), ..default() }, Visibility::Visible));
        }

        for i in 0..MAX_POPUPS {
            arena.spawn((MarioPopupText(i), Node { position_type: PositionType::Absolute, left: Val::Percent(-20.0), top: Val::Percent(-20.0), padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)), ..default() }, BackgroundColor(Color::srgba(0.06, 0.09, 0.16, 0.68)), BorderRadius::all(Val::Px(6.0)), Text::new(""), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 18.0, ..default() }, TextColor(GOLD_TEXT), Visibility::Hidden));
        }

        // Single-line zero-wrap top HUD (1:1 aligned to design_mario_v3_02_overworld & 1-4 mockup)
        arena.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(10.0), right: Val::Px(10.0), top: Val::Px(8.0), height: Val::Px(42.0), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, justify_content: JustifyContent::SpaceBetween, column_gap: Val::Px(6.0), ..default() })
            .with_children(|hud| {
                hud.spawn((Button, Action::Mario(MarioAction::BackToTitle), Node { height: Val::Px(38.0), padding: UiRect::horizontal(Val::Px(14.0)), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.8)), ..default() }, BackgroundColor(BAR_BG), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(19.0))))
                    .with_children(|b| { b.spawn((Text::new("< 返回"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.5, ..default() }, TextColor(Color::WHITE))); });
                for (tag, txt, col) in [
                    (MarioHudText::Score, format!("分数 {:06}", g.score), GOLD_TEXT),
                    (MarioHudText::Coins, format!("金币 ×{:02}", g.coins), GOLD_TEXT),
                    (MarioHudText::World, format!("{} {}", g.def.code, g.def.name), Color::WHITE),
                    (MarioHudText::Timer, format!("TIME {:03}", g.stage_timer.ceil() as u32), GOLD_TEXT),
                    (MarioHudText::LivesForm, format!("♥×{} {}", g.hero.lives, g.hero.form.label()), Color::srgb(1.0, 0.84, 0.78)),
                ] {
                    hud.spawn((Node { height: Val::Px(38.0), padding: UiRect::horizontal(Val::Px(14.0)), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.8)), ..default() }, BackgroundColor(BAR_BG), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(19.0))))
                        .with_children(|p| { p.spawn((tag, Text::new(txt), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.5, ..default() }, TextColor(col))); });
                }
                hud.spawn((Button, Action::Mario(MarioAction::TogglePause), Node { height: Val::Px(38.0), padding: UiRect::horizontal(Val::Px(14.0)), flex_shrink: 0.0, justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.8)), ..default() }, BackgroundColor(BAR_BG), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(19.0))))
                    .with_children(|b| { b.spawn((Text::new("暂停"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 13.5, ..default() }, TextColor(Color::WHITE))); });
            });

        // Bottom-left tactile D-pad (1:1 aligned to approved 1-1 & 1-4 mockups)
        arena.spawn((MarioLeftBtn, MarioHudBg::Btn(0), Node { position_type: PositionType::Absolute, left: Val::Px(22.0), bottom: Val::Px(24.0), width: Val::Px(82.0), height: Val::Px(82.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.8)), ..default() }, BackgroundColor(BTN_IDLE[0]), BorderColor(SILVER_RIM), BorderRadius::all(Val::Px(41.0))))
            .with_children(|b| { b.spawn((Text::new("◀"), TextFont { font: art.font.clone(), font_size: 28.0, ..default() }, TextColor(Color::WHITE))); });
        arena.spawn((MarioRightBtn, MarioHudBg::Btn(1), Node { position_type: PositionType::Absolute, left: Val::Px(118.0), bottom: Val::Px(24.0), width: Val::Px(82.0), height: Val::Px(82.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.8)), ..default() }, BackgroundColor(BTN_IDLE[1]), BorderColor(SILVER_RIM), BorderRadius::all(Val::Px(41.0))))
            .with_children(|b| { b.spawn((Text::new("▶"), TextFont { font: art.font.clone(), font_size: 28.0, ..default() }, TextColor(Color::WHITE))); });
        arena.spawn((MarioDownBtn, MarioHudBg::Btn(2), Node { position_type: PositionType::Absolute, left: Val::Px(72.0), bottom: Val::Px(118.0), width: Val::Px(78.0), height: Val::Px(42.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.2)), ..default() }, BackgroundColor(BTN_IDLE[2]), BorderColor(SILVER_RIM), BorderRadius::all(Val::Px(21.0))))
            .with_children(|b| { b.spawn((Text::new("蹲"), TextFont { font: art.font.clone(), font_size: 19.0, ..default() }, TextColor(Color::WHITE))); });

        // Bottom-right orange Run/Fire + larger emerald Jump (thumb-slide friendly!)
        arena.spawn((MarioRunBtn, MarioHudBg::Btn(3), Node { position_type: PositionType::Absolute, right: Val::Px(148.0), bottom: Val::Px(26.0), width: Val::Px(92.0), height: Val::Px(92.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(3.0)), ..default() }, BackgroundColor(BTN_IDLE[3]), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(46.0))))
            .with_children(|b| { b.spawn((Text::new("冲/火"), TextFont { font: art.font.clone(), font_size: 20.0, ..default() }, TextColor(Color::WHITE))); });
        arena.spawn((MarioJumpBtn, MarioHudBg::Btn(4), Node { position_type: PositionType::Absolute, right: Val::Px(24.0), bottom: Val::Px(22.0), width: Val::Px(112.0), height: Val::Px(112.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(3.2)), ..default() }, BackgroundColor(BTN_IDLE[4]), BorderColor(Color::srgb(0.84, 1.0, 0.88)), BorderRadius::all(Val::Px(56.0))))
            .with_children(|b| { b.spawn((Text::new("跳跃"), TextFont { font: art.font.clone(), font_size: 25.0, ..default() }, TextColor(Color::WHITE))); });

        if g.paused || g.outcome != MarioOutcome::Playing {
            let (title, sub, p_lbl, p_act) = if g.paused {
                ("暂停", format!("{} {} | 分数 {} | 金币 {}", g.def.code, g.def.name, g.score, g.coins), "继续闯关", MarioAction::TogglePause)
            } else {
                match g.outcome {
                    MarioOutcome::StageClear => {
                        let nd = if g.no_death_bonus > 0 { format!(" | 零阵亡 +{}", g.no_death_bonus) } else { String::new() };
                        let fw = if g.clear_firework_bonus > 0 { format!(" | 烟花 +{}", g.clear_firework_bonus) } else { String::new() };
                        ("过关拉旗！", format!("评价 {} | 分数 {} | 时间 +{}{}{}", g.stage_rank(), g.score, g.clear_time_bonus, nd, fw), "下一关 >", MarioAction::NextStage)
                    }
                    MarioOutcome::CampaignVictory => {
                        let nd = if g.no_death_bonus > 0 { format!(" | 零阵亡 +{}", g.no_death_bonus) } else { String::new() };
                        ("拯救公主！", format!("评价 {} | 总分 {} | 时间 +{}{}", g.stage_rank(), g.score, g.clear_time_bonus, nd), "重玩城堡关", MarioAction::RestartStage)
                    }
                    _ => ("冒险失败", format!("分数 {} | 金币 {}", g.score, g.coins), "重新挑战", MarioAction::RestartStage),
                }
            };
            arena.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() }, BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.56))))
                .with_children(|ov| {
                    ov.spawn((Node { width: Val::Px(420.0), padding: UiRect::all(Val::Px(24.0)), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: Val::Px(12.0), border: UiRect::all(Val::Px(2.4)), ..default() }, BackgroundColor(PANEL_BG), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(18.0))))
                        .with_children(|m| {
                            m.spawn((Text::new(title), TextFont { font: art.font.clone(), font_size: 30.0, ..default() }, TextColor(GOLD_TEXT)));
                            m.spawn((Text::new(sub), TextFont { font: art.font.clone(), font_size: 15.0, ..default() }, TextColor(Color::WHITE)));
                            if g.paused {
                                m.spawn((Node { width: Val::Percent(100.0), padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)), flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), border: UiRect::all(Val::Px(1.2)), ..default() }, BackgroundColor(Color::srgba(0.06, 0.08, 0.14, 0.82)), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(10.0))))
                                    .with_children(|gl| {
                                        gl.spawn((Text::new("操作提示"), TextFont { font: art.font.clone(), font_size: 13.5, ..default() }, TextColor(GOLD_TEXT)));
                                        for line in [
                                            "• 大拇指从「冲/火」滑向「跳跃」可单手助跑大跳",
                                            "• 顶砖块可击飞上方敌人；多币砖可连顶 6 枚金币",
                                            "• 连续踩踏或踢龟壳连撞可按 FC 阶梯奖 1UP",
                                            "• 站闪光绿水管按「蹲」进密道拿 10 金币",
                                        ] {
                                            gl.spawn((Text::new(line), TextFont { font: art.font.clone(), font_size: 12.0, ..default() }, TextColor(Color::srgb(0.90, 0.92, 0.96))));
                                        }
                                    });
                                let ar_on = g.save.auto_run;
                                m.spawn((Button, Action::Mario(MarioAction::ToggleAutoRun), Node { width: Val::Percent(100.0), height: Val::Px(38.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.6)), ..default() }, BackgroundColor(if ar_on { Color::srgb(0.84, 0.44, 0.14) } else { BAR_BG }), BorderColor(if ar_on { GOLD_TEXT } else { GOLD_RIM }), BorderRadius::all(Val::Px(10.0))))
                                    .with_children(|b| { b.spawn((Text::new(if ar_on { "自动加速: 开" } else { "自动加速: 关" }), TextFont { font: art.font.clone(), font_size: 15.0, ..default() }, TextColor(Color::WHITE))); });
                            }
                            m.spawn((Button, Action::Mario(p_act), Node { width: Val::Percent(100.0), height: Val::Px(44.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.0)), ..default() }, BackgroundColor(RED_BTN), BorderColor(GOLD_TEXT), BorderRadius::all(Val::Px(12.0))))
                                .with_children(|b| { b.spawn((Text::new(p_lbl), TextFont { font: art.font.clone(), font_size: 17.5, ..default() }, TextColor(Color::WHITE))); });
                            m.spawn((Button, Action::Mario(MarioAction::BackToTitle), Node { width: Val::Percent(100.0), height: Val::Px(40.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.6)), ..default() }, BackgroundColor(BAR_BG), BorderColor(GOLD_RIM), BorderRadius::all(Val::Px(12.0))))
                                .with_children(|b| { b.spawn((Text::new("返回选关主页"), TextFont { font: art.font.clone(), font_size: 15.5, ..default() }, TextColor(Color::WHITE))); });
                        });
                });
        }
    });
}
