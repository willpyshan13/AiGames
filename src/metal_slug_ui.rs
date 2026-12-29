//! 《合金弹头 · 铁血街机重制》UI、6 大战役选关与零重叠独立多点触控。

use super::*;
use crate::metal_slug_canvas::{self, MS_CH, MS_CW, MS_TITLE_CH, MS_TITLE_CW};
use crate::metal_slug_game::{MetalSlugGame, MsInput, MsOutcome, MsScreen, MsSfx};
use crate::metal_slug_levels::{mission_def, MS_DESIGN_H, MS_DESIGN_W, TOTAL_MISSIONS};
use bevy::image::ImageSampler;
use bevy::render::render_asset::RenderAssetUsages;

const MAX_POPUPS: usize = 10;

const BG_DARK: Color = Color::srgb(0.06, 0.07, 0.08);
const STEEL_BAR: Color = Color::srgba(0.10, 0.12, 0.14, 0.88);
const STEEL_BORDER: Color = Color::srgba(0.88, 0.66, 0.28, 0.52);
const GOLD_TEXT: Color = Color::srgb(1.0, 0.84, 0.40);
const ORANGE_BTN: Color = Color::srgb(0.92, 0.42, 0.14);
const ORANGE_RIM: Color = Color::srgb(1.0, 0.72, 0.30);
const CRIMSON_PILL: Color = Color::srgba(0.46, 0.12, 0.10, 0.92);
const GREEN_ON: Color = Color::srgba(0.16, 0.46, 0.28, 0.92);

const FIRE_BTN: Color = Color::srgba(0.88, 0.36, 0.12, 0.90);
const FIRE_BTN_PRESSED: Color = Color::srgba(1.0, 0.56, 0.24, 0.98);
const JUMP_BTN: Color = Color::srgba(0.12, 0.46, 0.52, 0.88);
const JUMP_BTN_PRESSED: Color = Color::srgba(0.24, 0.68, 0.76, 0.98);
const BOMB_BTN: Color = Color::srgba(0.76, 0.58, 0.14, 0.90);
const BOMB_BTN_PRESSED: Color = Color::srgba(0.98, 0.78, 0.28, 0.98);
const EJECT_BTN: Color = Color::srgba(0.58, 0.14, 0.14, 0.90);
const EJECT_BTN_PRESSED: Color = Color::srgba(0.86, 0.24, 0.24, 0.98);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MetalSlugAction {
    BackToLibrary,
    SelectMission(usize),
    SetTenLives(bool),
    StartSelectedMission,
    ToggleAutoFire,
    TogglePause,
    RestartMission,
    NextMission,
    BackToTitle,
    #[allow(dead_code)]
    QaShowcaseBattle,
    #[allow(dead_code)]
    QaShowcaseBoss,
    #[allow(dead_code)]
    QaForceClear,
}

#[derive(Resource, Default)]
pub(super) struct MetalSlugInputState {
    pub stick_x: f32,
    pub stick_y: f32,
    pub stick_touch: Option<u64>,
    pub stick_mouse: bool,
    pub stick_origin: Vec2,
    pub fire_touch: Option<u64>,
    pub jump_touch: Option<u64>,
    pub bomb_touch: Option<u64>,
    pub eject_touch: Option<u64>,
    pub fire_mouse: bool,
    pub jump_mouse: bool,
    pub bomb_mouse: bool,
    pub eject_mouse: bool,
    pub fire_visual: bool,
    pub jump_visual: bool,
    pub bomb_visual: bool,
    pub eject_visual: bool,
}

#[derive(Resource)]
pub(super) struct MetalSlugAssets {
    canvas: Handle<Image>,
    buf: Vec<u8>,
    title_canvas: Handle<Image>,
    title_buf: Vec<u8>,
    sfx_handgun: Handle<AudioSource>,
    sfx_hmg: Handle<AudioSource>,
    sfx_shotgun: Handle<AudioSource>,
    sfx_rocket: Handle<AudioSource>,
    sfx_flame: Handle<AudioSource>,
    sfx_knife: Handle<AudioSource>,
    sfx_explosion: Handle<AudioSource>,
    sfx_cannon: Handle<AudioSource>,
    sfx_pickup: Handle<AudioSource>,
    sfx_warn: Handle<AudioSource>,
}

#[derive(Component)]
pub(super) struct MsStickBase;
#[derive(Component)]
pub(super) struct MsFireBtn;
#[derive(Component)]
pub(super) struct MsJumpBtn;
#[derive(Component)]
pub(super) struct MsBombBtn;
#[derive(Component)]
pub(super) struct MsEjectBtn;
#[derive(Component)]
pub(super) struct MsPopupText(usize);

#[derive(Component, Clone, Copy, Debug)]
pub(super) enum MsHudText {
    Score,
    Lives,
    Ammo,
    Bombs,
    PowArmor,
    Weapon,
    BossPct,
}

#[derive(Component, Clone, Copy, Debug)]
pub(super) enum MsHudNode {
    ProgressFill,
    StickKnob,
    ArenaShake,
}

#[derive(Component, Clone, Copy, Debug)]
pub(super) enum MsHudBg {
    Btn(usize),
}

fn synth_ms_wav(duration: f32, f0: f32, f1: f32, noise_mix: f32, gain: f32) -> AudioSource {
    const SR: u32 = 22_050;
    let count = (duration * SR as f32).round().max(1.0) as usize;
    let mut seed: u32 = 0x9C4A_2F17;
    let mut phase = 0.0_f32;
    let mut samples = Vec::with_capacity(count);
    for i in 0..count {
        let t = i as f32 / count as f32;
        let freq = f0 + (f1 - f0) * t;
        phase += std::f32::consts::TAU * freq / SR as f32;
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let noise = ((seed >> 16) as f32 / 32768.0) - 1.0;
        let env = (i as f32 / (0.004 * SR as f32)).min(1.0) * (1.0 - t).powf(1.45);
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

fn make_rgba_image(w: u32, h: u32, data: Vec<u8>) -> Image {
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
    img.sampler = ImageSampler::linear();
    img
}

fn synth_ms_melody(notes: &[(f32, f32)], gain: f32) -> AudioSource {
    const SR: u32 = 22_050;
    let total: usize = notes.iter().map(|(_, d)| (d * SR as f32).round().max(1.0) as usize).sum();
    let mut phase = 0.0_f32;
    let mut samples = Vec::with_capacity(total);
    for &(freq, dur) in notes {
        let count = (dur * SR as f32).round().max(1.0) as usize;
        for i in 0..count {
            let t = i as f32 / count as f32;
            phase += std::f32::consts::TAU * freq / SR as f32;
            let wave = phase.sin() * 0.7 + (phase * 2.0).sin() * 0.3;
            let env = (i as f32 / (0.005 * SR as f32)).min(1.0) * (1.0 - t * 0.65);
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

pub(super) fn setup_metal_slug_assets(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut audio: ResMut<Assets<AudioSource>>,
) {
    let buf = vec![0u8; (MS_CW * MS_CH * 4) as usize];
    let mut title_buf = vec![0u8; (MS_TITLE_CW * MS_TITLE_CH * 4) as usize];
    metal_slug_canvas::render_title_showcase(&mut title_buf, 0.0);
    let canvas = images.add(make_rgba_image(MS_CW, MS_CH, buf.clone()));
    let title_canvas = images.add(make_rgba_image(MS_TITLE_CW, MS_TITLE_CH, title_buf.clone()));
    commands.insert_resource(MetalSlugAssets {
        canvas,
        buf,
        title_canvas,
        title_buf,
        sfx_handgun: audio.add(synth_ms_wav(0.07, 460.0, 120.0, 0.62, 0.34)),
        sfx_hmg: audio.add(synth_ms_wav(0.06, 360.0, 95.0, 0.72, 0.34)),
        sfx_shotgun: audio.add(synth_ms_wav(0.18, 220.0, 52.0, 0.85, 0.56)),
        sfx_rocket: audio.add(synth_ms_wav(0.24, 310.0, 110.0, 0.76, 0.44)),
        sfx_flame: audio.add(synth_ms_wav(0.16, 190.0, 88.0, 0.90, 0.32)),
        sfx_knife: audio.add(synth_ms_wav(0.09, 780.0, 260.0, 0.45, 0.34)),
        sfx_explosion: audio.add(synth_ms_wav(0.36, 130.0, 30.0, 0.88, 0.60)),
        sfx_cannon: audio.add(synth_ms_wav(0.28, 165.0, 40.0, 0.78, 0.58)),
        sfx_pickup: audio.add(synth_ms_melody(&[(392.0, 0.06), (523.0, 0.06), (659.0, 0.06), (784.0, 0.12)], 0.32)),
        sfx_warn: audio.add(synth_ms_melody(&[(520.0, 0.10), (360.0, 0.10), (520.0, 0.10)], 0.34)),
    });
}

pub(super) fn apply_metal_slug_action(s: &mut Session, action: MetalSlugAction) {
    let g = &mut s.metal_slug;
    match action {
        MetalSlugAction::BackToLibrary => {
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        MetalSlugAction::SelectMission(idx) => g.select_mission(idx),
        MetalSlugAction::SetTenLives(v) => g.set_ten_lives(v),
        MetalSlugAction::StartSelectedMission => {
            let idx = g.save.selected_mission;
            g.start_mission(idx);
        }
        MetalSlugAction::ToggleAutoFire => g.toggle_auto_fire(),
        MetalSlugAction::TogglePause => g.toggle_pause(),
        MetalSlugAction::RestartMission => {
            let idx = g.mission_idx;
            g.start_mission(idx);
        }
        MetalSlugAction::NextMission => g.next_mission(),
        MetalSlugAction::BackToTitle => g.back_to_title(),
        MetalSlugAction::QaShowcaseBattle => g.qa_setup_battle_showcase(),
        MetalSlugAction::QaShowcaseBoss => g.qa_setup_boss_showcase(),
        MetalSlugAction::QaForceClear => g.qa_force_clear(),
    }
    if g.dirty_save {
        g.dirty_save = false;
        s.persist_metal_slug();
    }
    s.ui_dirty = true;
}

pub(super) fn update_metal_slug_camera(
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
) {
    camera.viewport = None;
    camera.clear_color = ClearColorConfig::Custom(BG_DARK);
    ambient.color = Color::WHITE;
    ambient.brightness = 320.0;
    *projection = Projection::Perspective(PerspectiveProjection {
        fov: 0.58,
        near: 0.5,
        far: 120.0,
        ..default()
    });
    *transform = Transform::from_xyz(0.0, 2.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn metal_slug_input(
    mut commands: Commands,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    stick_base_q: Query<(&ComputedNode, &GlobalTransform), With<MsStickBase>>,
    btns_q: Query<
        (Option<&MsFireBtn>, Option<&MsJumpBtn>, Option<&MsBombBtn>, Option<&MsEjectBtn>, &ComputedNode, &GlobalTransform),
        Or<(With<MsFireBtn>, With<MsJumpBtn>, With<MsBombBtn>, With<MsEjectBtn>)>,
    >,
    assets: Option<Res<MetalSlugAssets>>,
    mut st: ResMut<MetalSlugInputState>,
    mut session: ResMut<Session>,
) {
    if session.mode != GameMode::MetalSlug || session.library_open {
        *st = MetalSlugInputState::default();
        return;
    }
    let dt = time.delta_secs();
    if session.metal_slug.screen == MsScreen::Title {
        session.metal_slug.time += dt;
        *st = MetalSlugInputState::default();
        return;
    }

    let mut mx = 0.0_f32;
    let mut my = 0.0_f32;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        mx -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        mx += 1.0;
    }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        my -= 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        my += 1.0;
    }

    let playing = session.metal_slug.screen == MsScreen::Playing && !session.metal_slug.paused;
    let mut sx = 0.0_f32;
    let mut sy = 0.0_f32;
    let mut touch_jump = false;
    let mut touch_bomb = false;
    let mut touch_eject = false;

    let hit_circle = |phys_pos: Vec2, node: &ComputedNode, tf: &GlobalTransform| -> bool {
        let center = tf.translation().truncate();
        let radius = node.size().x.max(node.size().y) * 0.5;
        radius > 1.0 && (phys_pos - center).length() <= radius * 1.10
    };

    if playing {
        if let Ok(window) = windows.single() {
            let ww = window.width();
            let wh = window.height();
            let factor = window.scale_factor();

            if st.stick_touch.is_some_and(|id| touches.get_pressed(id).is_none()) {
                st.stick_touch = None;
            }
            if st.fire_touch.is_some_and(|id| touches.get_pressed(id).is_none()) {
                st.fire_touch = None;
            }
            if st.jump_touch.is_some_and(|id| touches.get_pressed(id).is_none()) {
                st.jump_touch = None;
            }
            if st.bomb_touch.is_some_and(|id| touches.get_pressed(id).is_none()) {
                st.bomb_touch = None;
            }
            if st.eject_touch.is_some_and(|id| touches.get_pressed(id).is_none()) {
                st.eject_touch = None;
            }

            let stick_base = stick_base_q
                .single()
                .ok()
                .map(|(n, tf)| (tf.translation().truncate(), n.size().x.max(n.size().y) * 0.5));

            for t in touches.iter_just_pressed() {
                let tid = t.id();
                let p = t.position();
                let pp = p * factor;
                let mut matched = false;
                for (f, j, b, e, n, tf) in &btns_q {
                    if Some(tid) != st.stick_touch && hit_circle(pp, n, tf) {
                        if f.is_some() { st.fire_touch = Some(tid); }
                        else if j.is_some() { st.jump_touch = Some(tid); touch_jump = true; }
                        else if b.is_some() { st.bomb_touch = Some(tid); touch_bomb = true; }
                        else if e.is_some() { st.eject_touch = Some(tid); touch_eject = true; }
                        matched = true;
                        break;
                    }
                }
                if !matched && p.x < ww * 0.48 && p.y > wh * 0.14 && st.stick_touch.is_none() {
                    st.stick_touch = Some(tid);
                    if let Some((center, radius)) = stick_base {
                        st.stick_origin = if (pp - center).length() <= radius * 1.25 {
                            center / factor
                        } else {
                            p
                        };
                    } else {
                        st.stick_origin = p;
                    }
                }
            }

            if let Some(tid) = st.stick_touch {
                if let Some(t) = touches.get_pressed(tid) {
                    let d = (t.position() - st.stick_origin).clamp_length_max(64.0) / 64.0;
                    if d.length() > 0.12 {
                        sx = d.x;
                        sy = d.y;
                    }
                }
            }

            if touches.iter().next().is_none() {
                if let Some(cursor) = window.cursor_position() {
                    if mouse.just_pressed(MouseButton::Left) {
                        let cp = cursor * factor;
                        let mut matched = false;
                        for (f, j, b, e, n, tf) in &btns_q {
                            if hit_circle(cp, n, tf) {
                                if f.is_some() { st.fire_mouse = true; }
                                else if j.is_some() { st.jump_mouse = true; touch_jump = true; }
                                else if b.is_some() { st.bomb_mouse = true; touch_bomb = true; }
                                else if e.is_some() { st.eject_mouse = true; touch_eject = true; }
                                matched = true;
                                break;
                            }
                        }
                        if !matched && cursor.x < ww * 0.48 && cursor.y > wh * 0.14 {
                            st.stick_mouse = true;
                            if let Some((center, radius)) = stick_base {
                                st.stick_origin = if (cp - center).length() <= radius * 1.25 {
                                    center / factor
                                } else {
                                    cursor
                                };
                            } else {
                                st.stick_origin = cursor;
                            }
                        }
                    }
                    if st.stick_mouse && mouse.pressed(MouseButton::Left) {
                        let d = (cursor - st.stick_origin).clamp_length_max(64.0) / 64.0;
                        if d.length() > 0.12 {
                            sx = d.x;
                            sy = d.y;
                        }
                    }
                }
                if !mouse.pressed(MouseButton::Left) {
                    st.stick_mouse = false;
                    st.fire_mouse = false;
                    st.jump_mouse = false;
                    st.bomb_mouse = false;
                    st.eject_mouse = false;
                }
            }
        }
    } else {
        *st = MetalSlugInputState::default();
    }

    st.stick_x = sx;
    st.stick_y = sy;
    st.fire_visual = st.fire_touch.is_some() || st.fire_mouse;
    st.jump_visual = st.jump_touch.is_some() || st.jump_mouse;
    st.bomb_visual = st.bomb_touch.is_some() || st.bomb_mouse;
    st.eject_visual = st.eject_touch.is_some() || st.eject_mouse;

    if mx.abs() < 0.01 && my.abs() < 0.01 {
        mx = sx;
        my = sy;
    }

    let fire = keys.pressed(KeyCode::KeyJ) || keys.pressed(KeyCode::KeyZ) || st.fire_visual;
    let jump_pressed = keys.just_pressed(KeyCode::KeyK)
        || keys.just_pressed(KeyCode::KeyX)
        || keys.just_pressed(KeyCode::Space)
        || touch_jump;
    let jump_held = keys.pressed(KeyCode::KeyK)
        || keys.pressed(KeyCode::KeyX)
        || keys.pressed(KeyCode::Space)
        || st.jump_visual;
    let bomb_pressed = keys.just_pressed(KeyCode::KeyU)
        || keys.just_pressed(KeyCode::KeyL)
        || keys.just_pressed(KeyCode::KeyC)
        || touch_bomb;
    let eject_pressed = keys.just_pressed(KeyCode::KeyE)
        || keys.just_pressed(KeyCode::ShiftLeft)
        || touch_eject;

    if keys.just_pressed(KeyCode::KeyP) && session.metal_slug.screen == MsScreen::Playing {
        apply_metal_slug_action(&mut session, MetalSlugAction::TogglePause);
        return;
    }

    let prev_outcome = session.metal_slug.outcome;
    let prev_boss = session.metal_slug.is_boss_zone();
    let prev_slug = session.metal_slug.hero.in_slug;

    session.metal_slug.step(
        dt,
        MsInput {
            move_x: mx,
            move_y: my,
            fire,
            jump_pressed,
            jump_held,
            bomb_pressed,
            eject_pressed,
        },
    );

    if let Some(ref a) = assets {
        let mut played = 0usize;
        for ev in session.metal_slug.sfx_queue.drain(..) {
            if played >= 3 {
                break;
            }
            let (h, vol) = match ev {
                MsSfx::Handgun => (a.sfx_handgun.clone(), 0.28),
                MsSfx::HeavyMg => (a.sfx_hmg.clone(), 0.26),
                MsSfx::Shotgun => (a.sfx_shotgun.clone(), 0.36),
                MsSfx::Rocket => (a.sfx_rocket.clone(), 0.34),
                MsSfx::Flame => (a.sfx_flame.clone(), 0.26),
                MsSfx::Knife => (a.sfx_knife.clone(), 0.28),
                MsSfx::Explosion => (a.sfx_explosion.clone(), 0.40),
                MsSfx::TankCannon => (a.sfx_cannon.clone(), 0.38),
                MsSfx::PickupPow => (a.sfx_pickup.clone(), 0.30),
                MsSfx::BossWarn => (a.sfx_warn.clone(), 0.32),
            };
            play_sound(&mut commands, h, vol);
            played += 1;
        }
    } else {
        session.metal_slug.sfx_queue.clear();
    }

    if session.metal_slug.dirty_save {
        session.metal_slug.dirty_save = false;
        session.persist_metal_slug();
    }
    if session.metal_slug.outcome != prev_outcome
        || session.metal_slug.is_boss_zone() != prev_boss
        || session.metal_slug.hero.in_slug != prev_slug
    {
        session.ui_dirty = true;
    }
}

pub(super) fn sync_metal_slug_canvas(
    session: Res<Session>,
    st: Res<MetalSlugInputState>,
    assets: Option<ResMut<MetalSlugAssets>>,
    mut images: ResMut<Assets<Image>>,
    mut ui_set: ParamSet<(
        Query<(&MsHudText, &mut Text)>,
        Query<(&MsHudNode, &mut Node)>,
        Query<(&MsHudBg, &mut BackgroundColor)>,
        Query<(&MsPopupText, &mut Node, &mut Text, &mut TextColor, &mut Visibility)>,
    )>,
) {
    if session.mode != GameMode::MetalSlug || session.library_open {
        return;
    }
    let Some(mut assets) = assets else {
        return;
    };
    let g = &session.metal_slug;
    if g.screen == MsScreen::Title {
        metal_slug_canvas::render_title_showcase(&mut assets.title_buf, g.time);
        if let Some(img) = images.get_mut(&assets.title_canvas) {
            if let Some(ref mut data) = img.data {
                if data.len() == assets.title_buf.len() {
                    data.copy_from_slice(&assets.title_buf);
                }
            }
        }
        return;
    } else {
        metal_slug_canvas::render_metal_slug_canvas(g, &mut assets.buf);
    }
    if let Some(img) = images.get_mut(&assets.canvas) {
        if let Some(ref mut data) = img.data {
            if data.len() == assets.buf.len() {
                data.copy_from_slice(&assets.buf);
            }
        }
    }

    let pct = ((g.boss.hp / g.boss.max_hp.max(1.0)) * 100.0).round().clamp(0.0, 100.0) as u32;
    for (tag, mut t) in &mut ui_set.p0() {
        match tag {
            MsHudText::Score => t.0 = format_score(g.score),
            MsHudText::Lives => t.0 = format!("1P ×{}", g.hero.lives),
            MsHudText::Ammo => {
                t.0 = if g.hero.in_slug {
                    format!("装甲 {}", "■".repeat(g.slug.armor as usize))
                } else if g.hero.weapon == crate::metal_slug_levels::MsWeapon::Handgun {
                    "弹药 ∞".to_string()
                } else {
                    format!("弹药 {}", g.hero.ammo)
                };
            }
            MsHudText::Bombs => {
                t.0 = if g.hero.in_slug {
                    format!("炮弹 {}", g.hero.bombs)
                } else {
                    format!("手雷 {}", g.hero.bombs)
                };
            }
            MsHudText::PowArmor => {
                t.0 = format!("人质 ×{}", g.pows_rescued);
            }
            MsHudText::Weapon => t.0 = g.hero.weapon.label().to_string(),
            MsHudText::BossPct => t.0 = format!("{pct}%"),
        }
    }
    let ratio = if g.boss.active && !g.boss.dead {
        (g.boss.hp / g.boss.max_hp.max(1.0)).clamp(0.0, 1.0)
    } else {
        g.stage_progress()
    };
    let (sh_x, sh_y) = if g.screen_shake > 0.2 {
        ((g.time * 72.0).sin() * g.screen_shake, (g.time * 96.0).cos() * g.screen_shake * 0.65)
    } else {
        (0.0, 0.0)
    };
    for (tag, mut n) in &mut ui_set.p1() {
        match tag {
            MsHudNode::ProgressFill => n.width = Val::Percent(ratio * 100.0),
            MsHudNode::StickKnob => {
                n.left = Val::Px(st.stick_x * 36.0);
                n.top = Val::Px(st.stick_y * 36.0);
            }
            MsHudNode::ArenaShake => {
                n.left = Val::Px(sh_x);
                n.top = Val::Px(sh_y);
            }
        }
    }
    for (tag, mut bg) in &mut ui_set.p2() {
        match *tag {
            MsHudBg::Btn(0) => bg.0 = if st.fire_visual { FIRE_BTN_PRESSED } else { FIRE_BTN },
            MsHudBg::Btn(1) => bg.0 = if st.jump_visual { JUMP_BTN_PRESSED } else { JUMP_BTN },
            MsHudBg::Btn(2) => bg.0 = if st.bomb_visual { BOMB_BTN_PRESSED } else { BOMB_BTN },
            MsHudBg::Btn(_) => bg.0 = if st.eject_visual { EJECT_BTN_PRESSED } else { EJECT_BTN },
        }
    }
    for (tag, mut node, mut txt, mut col, mut vis) in &mut ui_set.p3() {
        if let Some(p) = g.popups.get(tag.0) {
            node.left = Val::Percent(((p.x - g.cam_x) / MS_DESIGN_W * 100.0) - 6.0);
            node.top = Val::Percent((p.y / MS_DESIGN_H) * 100.0);
            txt.0 = p.text.clone();
            let a = (1.0 - (p.age / p.max_age).powi(2)).clamp(0.0, 1.0);
            col.0 = Color::srgba(p.color[0] as f32 / 255.0, p.color[1] as f32 / 255.0, p.color[2] as f32 / 255.0, a);
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

fn format_score(s: u64) -> String {
    let raw = format!("{s:06}");
    if raw.len() == 6 {
        format!("{},{}", &raw[..3], &raw[3..])
    } else {
        raw
    }
}

pub(super) fn metal_slug_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    assets: Option<&MetalSlugAssets>,
) {
    let g = &s.metal_slug;
    commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(BG_DARK),
        ))
        .with_children(|root| match g.screen {
            MsScreen::Title => build_title_hub(root, art, g, assets),
            MsScreen::Playing => build_battle_screen(root, art, g, assets),
        });
}

fn build_title_hub(
    root: &mut ChildSpawnerCommands,
    art: &Art,
    g: &MetalSlugGame,
    assets: Option<&MetalSlugAssets>,
) {
    root.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Row,
        ..default()
    })
    .with_children(|row| {
        // Left riveted steel control panel
        row.spawn((
            Node {
                width: Val::Percent(48.0),
                height: Val::Percent(100.0),
                padding: UiRect::all(Val::Px(20.0)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                border: UiRect::right(Val::Px(3.0)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.11, 0.13, 0.15)),
            BorderColor(STEEL_BORDER),
        ))
        .with_children(|p| {
            // Back pill
            p.spawn((
                Button,
                Action::MetalSlug(MetalSlugAction::BackToLibrary),
                Node {
                    align_self: AlignSelf::FlexStart,
                    height: Val::Px(38.0),
                    padding: UiRect::horizontal(Val::Px(14.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(1.6)),
                    ..default()
                },
                BackgroundColor(STEEL_BAR),
                BorderColor(Color::srgba(0.82, 0.86, 0.90, 0.45)),
                BorderRadius::all(Val::Px(19.0)),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("< 返回库"),
                    TextLayout::new_with_no_wrap(),
                    TextFont { font: art.font.clone(), font_size: 15.0, ..default() },
                    TextColor(Color::WHITE),
                ));
            });

            // Title & subtitle
            p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(4.0), ..default() })
                .with_children(|hdr| {
                    hdr.spawn((
                        Text::new("合金弹头"),
                        TextFont { font: art.font.clone(), font_size: 46.0, ..default() },
                        TextColor(GOLD_TEXT),
                    ));
                    hdr.spawn((
                        Text::new(if g.save.high_score > 0 {
                            format!("铁血街机重制 · 6大经典战役  |  最高分 {}", format_score(g.save.high_score))
                        } else {
                            "铁血街机重制 · 6大经典战役".to_string()
                        }),
                        TextFont { font: art.font.clone(), font_size: 15.0, ..default() },
                        TextColor(Color::srgb(0.86, 0.88, 0.90)),
                    ));
                });

            // 2x3 Mission grid
            p.spawn(Node {
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                column_gap: Val::Px(8.0),
                row_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|grid| {
                for i in 0..TOTAL_MISSIONS {
                    let md = mission_def(i);
                    let sel = g.save.selected_mission == i;
                    let clr = g.save.cleared[i];
                    grid.spawn((
                        Button,
                        Action::MetalSlug(MetalSlugAction::SelectMission(i)),
                        Node {
                            width: Val::Percent(31.5),
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(9.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.0),
                            border: UiRect::all(Val::Px(if sel { 2.4 } else { 1.4 })),
                            ..default()
                        },
                        BackgroundColor(if sel {
                            Color::srgba(0.86, 0.44, 0.14, 0.92)
                        } else {
                            STEEL_BAR
                        }),
                        BorderColor(if sel {
                            GOLD_TEXT
                        } else if clr {
                            Color::srgb(0.42, 0.86, 0.56)
                        } else {
                            Color::srgba(0.68, 0.72, 0.76, 0.35)
                        }),
                        BorderRadius::all(Val::Px(10.0)),
                    ))
                    .with_children(|c| {
                        c.spawn((
                            Text::new(if clr { format!("{} {}★", md.code, md.name) } else { format!("{} {}", md.code, md.name) }),
                            TextLayout::new_with_no_wrap(),
                            TextFont { font: art.font.clone(), font_size: 14.5, ..default() },
                            TextColor(Color::WHITE),
                        ));
                        c.spawn((
                            Text::new(if clr { format!("{} · 已通", md.subtitle) } else { md.subtitle.to_string() }),
                            TextLayout::new_with_no_wrap(),
                            TextFont { font: art.font.clone(), font_size: 11.5, ..default() },
                            TextColor(Color::srgb(0.95, 0.90, 0.78)),
                        ));
                    });
                }
            });

            // 3 lives / 10 lives toggles
            p.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(10.0), ..default() })
                .with_children(|row2| {
                    for (label, ten) in [("经典 3命", false), ("畅玩 10命", true)] {
                        let active = g.save.ten_lives == ten;
                        row2.spawn((
                            Button,
                            Action::MetalSlug(MetalSlugAction::SetTenLives(ten)),
                            Node {
                                flex_grow: 1.0,
                                height: Val::Px(38.0),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.8)),
                                ..default()
                            },
                            BackgroundColor(if active { ORANGE_BTN } else { STEEL_BAR }),
                            BorderColor(if active { GOLD_TEXT } else { Color::srgba(0.7, 0.75, 0.8, 0.4) }),
                            BorderRadius::all(Val::Px(19.0)),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(label),
                                TextLayout::new_with_no_wrap(),
                                TextFont { font: art.font.clone(), font_size: 15.0, ..default() },
                                TextColor(Color::WHITE),
                            ));
                        });
                    }
                });

            // CTA button
            p.spawn((
                Button,
                Action::MetalSlug(MetalSlugAction::StartSelectedMission),
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(52.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.4)),
                    ..default()
                },
                BackgroundColor(ORANGE_BTN),
                BorderColor(GOLD_TEXT),
                BorderRadius::all(Val::Px(14.0)),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new(format!("开始出击 · MISSION {} >", g.save.selected_mission + 1)),
                    TextLayout::new_with_no_wrap(),
                    TextFont { font: art.font.clone(), font_size: 21.0, ..default() },
                    TextColor(Color::WHITE),
                ));
            });
        });

        // Right live SV-001 animated canvas showcase
        row.spawn(Node { width: Val::Percent(52.0), height: Val::Percent(100.0), overflow: Overflow::clip(), ..default() })
            .with_children(|vp| {
                if let Some(a) = assets {
                    vp.spawn((
                        ImageNode::new(a.title_canvas.clone()),
                        Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() },
                    ));
                }
            });
    });
}

fn build_battle_screen(
    root: &mut ChildSpawnerCommands,
    art: &Art,
    g: &MetalSlugGame,
    assets: Option<&MetalSlugAssets>,
) {
    let boss_zone = g.is_boss_zone();
    root.spawn(Node {
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        overflow: Overflow::clip(),
        ..default()
    })
    .with_children(|arena| {
        // 1. Live Arcade Canvas
        if let Some(a) = assets {
            arena.spawn((
                MsHudNode::ArenaShake,
                ImageNode::new(a.canvas.clone()),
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

        // 2. Floating Popup Pool
        for i in 0..MAX_POPUPS {
            arena.spawn((
                MsPopupText(i),
                Text::new(""),
                TextLayout::new_with_no_wrap(),
                TextFont { font: art.font.clone(), font_size: 20.0, ..default() },
                TextColor(GOLD_TEXT),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(-20.0),
                    top: Val::Percent(-20.0),
                    ..default()
                },
                Visibility::Hidden,
            ));
        }

        // 3. Single-Line Zero-Wrap Top HUD Bar
        arena
            .spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(12.0),
                right: Val::Px(12.0),
                top: Val::Px(10.0),
                height: Val::Px(44.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|hud| {
                // Back + Lives/Score
                hud.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: Val::Px(8.0), flex_shrink: 0.0, ..default() })
                    .with_children(|l| {
                        l.spawn((
                            Button,
                            Action::MetalSlug(MetalSlugAction::BackToTitle),
                            Node {
                                height: Val::Px(40.0),
                                padding: UiRect::horizontal(Val::Px(11.0)),
                                flex_shrink: 0.0,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.8)),
                                ..default()
                            },
                            BackgroundColor(STEEL_BAR),
                            BorderColor(STEEL_BORDER),
                            BorderRadius::all(Val::Px(12.0)),
                        ))
                        .with_children(|b| {
                            b.spawn((Text::new("< 返回"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.5, ..default() }, TextColor(Color::WHITE)));
                        });

                        l.spawn((
                            Node {
                                height: Val::Px(40.0),
                                padding: UiRect::horizontal(Val::Px(10.0)),
                                flex_shrink: 0.0,
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.0),
                                border: UiRect::all(Val::Px(1.8)),
                                ..default()
                            },
                            BackgroundColor(STEEL_BAR),
                            BorderColor(STEEL_BORDER),
                            BorderRadius::all(Val::Px(20.0)),
                        ))
                        .with_children(|pill| {
                            pill.spawn((MsHudText::Lives, Text::new(format!("1P ×{}", g.hero.lives)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 15.5, ..default() }, TextColor(GOLD_TEXT)));
                            pill.spawn((MsHudText::Score, Text::new(format_score(g.score)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 16.5, ..default() }, TextColor(Color::WHITE)));
                        });

                        l.spawn((
                            Node {
                                height: Val::Px(40.0),
                                padding: UiRect::horizontal(Val::Px(10.0)),
                                flex_shrink: 0.0,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.6)),
                                ..default()
                            },
                            BackgroundColor(STEEL_BAR),
                            BorderColor(Color::srgba(0.68, 0.78, 0.86, 0.45)),
                            BorderRadius::all(Val::Px(12.0)),
                        ))
                        .with_children(|am| {
                            am.spawn((MsHudText::Ammo, Text::new("弹药 ∞"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.5, ..default() }, TextColor(Color::srgb(0.68, 0.94, 0.98))));
                        });

                        l.spawn((
                            Node {
                                height: Val::Px(40.0),
                                padding: UiRect::horizontal(Val::Px(10.0)),
                                flex_shrink: 0.0,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.6)),
                                ..default()
                            },
                            BackgroundColor(STEEL_BAR),
                            BorderColor(Color::srgba(0.95, 0.78, 0.34, 0.55)),
                            BorderRadius::all(Val::Px(12.0)),
                        ))
                        .with_children(|bm| {
                            bm.spawn((MsHudText::Bombs, Text::new(format!("手雷 {}", g.hero.bombs)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.5, ..default() }, TextColor(GOLD_TEXT)));
                        });

                        l.spawn((
                            Node {
                                height: Val::Px(40.0),
                                padding: UiRect::horizontal(Val::Px(9.0)),
                                flex_shrink: 0.0,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.6)),
                                ..default()
                            },
                            BackgroundColor(STEEL_BAR),
                            BorderColor(Color::srgba(0.52, 0.90, 0.62, 0.52)),
                            BorderRadius::all(Val::Px(12.0)),
                        ))
                        .with_children(|pw| {
                            pw.spawn((MsHudText::PowArmor, Text::new(format!("人质 ×{}", g.pows_rescued)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.0, ..default() }, TextColor(Color::srgb(0.62, 0.96, 0.72))));
                        });
                    });

                // Center Mission Progress OR Boss HP Bar
                hud.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_shrink: 1.0,
                        min_width: Val::Px(160.0),
                        max_width: Val::Px(360.0),
                        height: Val::Px(40.0),
                        padding: UiRect::horizontal(Val::Px(12.0)),
                        flex_direction: if boss_zone { FlexDirection::Column } else { FlexDirection::Row },
                        align_items: if boss_zone { AlignItems::Stretch } else { AlignItems::Center },
                        justify_content: JustifyContent::Center,
                        row_gap: Val::Px(3.0),
                        column_gap: Val::Px(10.0),
                        border: UiRect::all(Val::Px(1.8)),
                        ..default()
                    },
                    BackgroundColor(STEEL_BAR),
                    BorderColor(if boss_zone { Color::srgba(0.95, 0.34, 0.24, 0.8) } else { STEEL_BORDER }),
                    BorderRadius::all(Val::Px(12.0)),
                ))
                .with_children(|mid| {
                    if boss_zone {
                        mid.spawn(Node { flex_direction: FlexDirection::Row, justify_content: JustifyContent::SpaceBetween, ..default() })
                            .with_children(|t| {
                                t.spawn((Text::new(format!("{} · BOSS", g.boss.kind.name())), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.0, ..default() }, TextColor(Color::WHITE)));
                                t.spawn((MsHudText::BossPct, Text::new("100%"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.0, ..default() }, TextColor(GOLD_TEXT)));
                            });
                        mid.spawn((
                            Node { width: Val::Percent(100.0), height: Val::Px(8.0), overflow: Overflow::clip(), ..default() },
                            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                            BorderRadius::all(Val::Px(4.0)),
                        ))
                        .with_children(|tr| {
                            tr.spawn((MsHudNode::ProgressFill, Node { width: Val::Percent(100.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(Color::srgb(0.95, 0.30, 0.20)), BorderRadius::all(Val::Px(4.0))));
                        });
                    } else {
                        mid.spawn((Text::new(format!("{} {}", g.def.code, g.def.name)), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.5, ..default() }, TextColor(Color::WHITE)));
                        mid.spawn((
                            Node { flex_grow: 1.0, min_width: Val::Px(56.0), max_width: Val::Px(120.0), height: Val::Px(8.0), overflow: Overflow::clip(), ..default() },
                            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
                            BorderRadius::all(Val::Px(4.0)),
                        ))
                        .with_children(|tr| {
                            tr.spawn((MsHudNode::ProgressFill, Node { width: Val::Percent(0.0), height: Val::Percent(100.0), ..default() }, BackgroundColor(ORANGE_RIM), BorderRadius::all(Val::Px(4.0))));
                        });
                    }
                });

                // Right: Weapon + AutoFire + Pause
                hud.spawn(Node { flex_direction: FlexDirection::Row, flex_shrink: 0.0, column_gap: Val::Px(8.0), ..default() })
                    .with_children(|r| {
                        r.spawn((
                            Node {
                                height: Val::Px(40.0),
                                padding: UiRect::horizontal(Val::Px(11.0)),
                                flex_shrink: 0.0,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.8)),
                                ..default()
                            },
                            BackgroundColor(CRIMSON_PILL),
                            BorderColor(STEEL_BORDER),
                            BorderRadius::all(Val::Px(12.0)),
                        ))
                        .with_children(|wp| {
                            wp.spawn((MsHudText::Weapon, Text::new(g.hero.weapon.label()), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.5, ..default() }, TextColor(GOLD_TEXT)));
                        });

                        r.spawn((
                            Button,
                            Action::MetalSlug(MetalSlugAction::ToggleAutoFire),
                            Node {
                                height: Val::Px(40.0),
                                padding: UiRect::horizontal(Val::Px(10.0)),
                                flex_shrink: 0.0,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.6)),
                                ..default()
                            },
                            BackgroundColor(if g.save.auto_fire { GREEN_ON } else { STEEL_BAR }),
                            BorderColor(Color::srgba(0.68, 0.90, 0.74, 0.55)),
                            BorderRadius::all(Val::Px(12.0)),
                        ))
                        .with_children(|b| {
                            b.spawn((Text::new(if g.save.auto_fire { "连射:开" } else { "连射:关" }), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.0, ..default() }, TextColor(Color::WHITE)));
                        });

                        r.spawn((
                            Button,
                            Action::MetalSlug(MetalSlugAction::TogglePause),
                            Node {
                                height: Val::Px(40.0),
                                padding: UiRect::horizontal(Val::Px(12.0)),
                                flex_shrink: 0.0,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.6)),
                                ..default()
                            },
                            BackgroundColor(STEEL_BAR),
                            BorderColor(Color::srgba(0.80, 0.84, 0.88, 0.45)),
                            BorderRadius::all(Val::Px(12.0)),
                        ))
                        .with_children(|b| {
                            b.spawn((Text::new("暂停"), TextLayout::new_with_no_wrap(), TextFont { font: art.font.clone(), font_size: 14.5, ..default() }, TextColor(Color::WHITE)));
                        });
                    });
            });

        // 4. Bottom-Left 8-Direction Arcade Virtual Joystick
        arena
            .spawn((
                MsStickBase,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(22.0),
                    bottom: Val::Px(22.0),
                    width: Val::Px(156.0),
                    height: Val::Px(156.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.5)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.08, 0.11, 0.14, 0.36)),
                BorderColor(Color::srgba(0.88, 0.92, 0.94, 0.55)),
                BorderRadius::all(Val::Px(78.0)),
            ))
            .with_children(|joy| {
                joy.spawn((
                    MsHudNode::StickKnob,
                    Node { width: Val::Px(64.0), height: Val::Px(64.0), border: UiRect::all(Val::Px(2.5)), ..default() },
                    BackgroundColor(Color::srgba(0.16, 0.20, 0.24, 0.62)),
                    BorderColor(GOLD_TEXT),
                    BorderRadius::all(Val::Px(32.0)),
                ));
            });

        // 5. Bottom-Right Zero-Overlap Arcade Buttons (开火 / 跳跃 / 手雷或主炮 / 弹射)
        arena
            .spawn((
                MsBombBtn,
                MsHudBg::Btn(2),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(36.0),
                    bottom: Val::Px(168.0),
                    width: Val::Px(84.0),
                    height: Val::Px(84.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(1.0),
                    border: UiRect::all(Val::Px(2.2)),
                    ..default()
                },
                BackgroundColor(BOMB_BTN),
                BorderColor(Color::srgba(1.0, 0.90, 0.52, 0.85)),
                BorderRadius::all(Val::Px(42.0)),
            ))
            .with_children(|b| {
                b.spawn((Text::new(if g.hero.in_slug { "主炮" } else { "手雷" }), TextFont { font: art.font.clone(), font_size: 19.0, ..default() }, TextColor(Color::WHITE)));
                b.spawn((Text::new("BOMB"), TextFont { font: art.font.clone(), font_size: 11.0, ..default() }, TextColor(Color::srgb(1.0, 0.94, 0.72))));
            });

        if g.hero.in_slug {
            arena
                .spawn((
                    MsEjectBtn,
                    MsHudBg::Btn(3),
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(168.0),
                        bottom: Val::Px(152.0),
                        width: Val::Px(68.0),
                        height: Val::Px(68.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(EJECT_BTN),
                    BorderColor(Color::srgba(1.0, 0.58, 0.54, 0.85)),
                    BorderRadius::all(Val::Px(34.0)),
                ))
                .with_children(|b| {
                    b.spawn((Text::new("弹射"), TextFont { font: art.font.clone(), font_size: 17.0, ..default() }, TextColor(Color::WHITE)));
                });
        }

        arena
            .spawn((
                MsJumpBtn,
                MsHudBg::Btn(1),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(170.0),
                    bottom: Val::Px(26.0),
                    width: Val::Px(104.0),
                    height: Val::Px(104.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(2.0),
                    border: UiRect::all(Val::Px(2.4)),
                    ..default()
                },
                BackgroundColor(JUMP_BTN),
                BorderColor(Color::srgba(0.58, 0.92, 0.96, 0.78)),
                BorderRadius::all(Val::Px(52.0)),
            ))
            .with_children(|b| {
                b.spawn((Text::new("跳跃"), TextFont { font: art.font.clone(), font_size: 22.0, ..default() }, TextColor(Color::WHITE)));
                b.spawn((Text::new("JUMP"), TextFont { font: art.font.clone(), font_size: 12.0, ..default() }, TextColor(Color::srgb(0.82, 0.96, 0.98))));
            });

        arena
            .spawn((
                MsFireBtn,
                MsHudBg::Btn(0),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(22.0),
                    bottom: Val::Px(22.0),
                    width: Val::Px(126.0),
                    height: Val::Px(126.0),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(2.0),
                    border: UiRect::all(Val::Px(3.0)),
                    ..default()
                },
                BackgroundColor(FIRE_BTN),
                BorderColor(GOLD_TEXT),
                BorderRadius::all(Val::Px(63.0)),
            ))
            .with_children(|b| {
                b.spawn((Text::new("开火"), TextFont { font: art.font.clone(), font_size: 28.0, ..default() }, TextColor(Color::WHITE)));
                b.spawn((Text::new("FIRE"), TextFont { font: art.font.clone(), font_size: 13.0, ..default() }, TextColor(GOLD_TEXT)));
            });

        // 6. Pause / Mission Clear / Victory / Game Over Modal
        if g.paused || g.outcome != MsOutcome::Playing {
            let (title, sub, primary_lbl, primary_act) = if g.paused {
                (
                    "战术暂停",
                    format!("MISSION {} · {}  |  得分 {}", g.mission_idx + 1, g.def.name, format_score(g.score)),
                    "继续出击",
                    MetalSlugAction::TogglePause,
                )
            } else {
                match g.outcome {
                    MsOutcome::MissionClear => {
                        let sl = if g.slug_clear_bonus > 0 { format!(" | 战车完好 +{}", format_score(g.slug_clear_bonus)) } else { String::new() };
                        let nd = if g.no_death_bonus > 0 { format!(" | 零阵亡 +{}", format_score(g.no_death_bonus)) } else { String::new() };
                        (
                            "任务完成！",
                            format!("评价 {} | 人质 ×{}{}{} | 得分 {}", g.mission_rank(), g.pows_rescued, sl, nd, format_score(g.score)),
                            "进入下一关 >",
                            MetalSlugAction::NextMission,
                        )
                    }
                    MsOutcome::CampaignVictory => {
                        let sl = if g.slug_clear_bonus > 0 { format!(" | 战车完好 +{}", format_score(g.slug_clear_bonus)) } else { String::new() };
                        let nd = if g.no_death_bonus > 0 { format!(" | 零阵亡 +{}", format_score(g.no_death_bonus)) } else { String::new() };
                        (
                            "全线通关！",
                            format!("评价 {} | 人质 ×{}{}{} | 总分 {}", g.mission_rank(), g.pows_rescued, sl, nd, format_score(g.score)),
                            "重战最终关",
                            MetalSlugAction::RestartMission,
                        )
                    }
                    _ => (
                        "任务失败",
                        format!("到达 MISSION {}  |  得分 {}", g.mission_idx + 1, format_score(g.score)),
                        "重新出击",
                        MetalSlugAction::RestartMission,
                    ),
                }
            };
            arena
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.58)),
                ))
                .with_children(|ov| {
                    ov.spawn((
                        Node {
                            width: Val::Px(420.0),
                            padding: UiRect::all(Val::Px(26.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(14.0),
                            border: UiRect::all(Val::Px(2.4)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.11, 0.13, 0.15)),
                        BorderColor(GOLD_TEXT),
                        BorderRadius::all(Val::Px(18.0)),
                    ))
                    .with_children(|m| {
                        m.spawn((Text::new(title), TextFont { font: art.font.clone(), font_size: 32.0, ..default() }, TextColor(GOLD_TEXT)));
                        m.spawn((Text::new(sub), TextFont { font: art.font.clone(), font_size: 15.5, ..default() }, TextColor(Color::WHITE)));
                        if g.paused {
                            m.spawn((Node { width: Val::Percent(100.0), padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)), flex_direction: FlexDirection::Column, row_gap: Val::Px(3.0), border: UiRect::all(Val::Px(1.2)), ..default() }, BackgroundColor(Color::srgba(0.06, 0.08, 0.10, 0.84)), BorderColor(STEEL_BORDER), BorderRadius::all(Val::Px(10.0))))
                                .with_children(|gl| {
                                    gl.spawn((Text::new("战地操作指南"), TextFont { font: art.font.clone(), font_size: 13.5, ..default() }, TextColor(GOLD_TEXT)));
                                    for line in [
                                        "• 摇杆 8 向瞄准射击，空中支持向下扫射",
                                        "• 贴近叛军/人质自动军刀斩，秒杀盾牌兵",
                                        "• 蹲下可躲高弹；连救人质倍率飙升至 10×",
                                        "• 驾驶 SV-001 可高速碾压步兵、下蹲躲避高弹",
                                    ] {
                                        gl.spawn((Text::new(line), TextFont { font: art.font.clone(), font_size: 12.0, ..default() }, TextColor(Color::srgb(0.90, 0.90, 0.86))));
                                    }
                                });
                        }
                        m.spawn((
                            Button,
                            Action::MetalSlug(primary_act),
                            Node { width: Val::Percent(100.0), height: Val::Px(46.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(2.0)), ..default() },
                            BackgroundColor(ORANGE_BTN),
                            BorderColor(GOLD_TEXT),
                            BorderRadius::all(Val::Px(12.0)),
                        ))
                        .with_children(|b| {
                            b.spawn((Text::new(primary_lbl), TextFont { font: art.font.clone(), font_size: 18.0, ..default() }, TextColor(Color::WHITE)));
                        });
                        m.spawn((
                            Button,
                            Action::MetalSlug(MetalSlugAction::BackToTitle),
                            Node { width: Val::Percent(100.0), height: Val::Px(42.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, border: UiRect::all(Val::Px(1.6)), ..default() },
                            BackgroundColor(STEEL_BAR),
                            BorderColor(STEEL_BORDER),
                            BorderRadius::all(Val::Px(12.0)),
                        ))
                        .with_children(|b| {
                            b.spawn((Text::new("返回选关主页"), TextFont { font: art.font.clone(), font_size: 16.0, ..default() }, TextColor(Color::WHITE)));
                        });
                    });
                });
        }
    });
}
