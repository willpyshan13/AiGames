//! 《魂斗罗 · 铁血重制》1:1 高清现代街机 UI、8 关选关枢纽、虚拟摇杆/按键与实时精灵池渲染。

use super::*;
use crate::contra_canvas::{self, CT_CH, CT_CW};
use crate::contra_game::{ContraGame, ContraInput, ContraOutcome, ContraScreen};
use crate::contra_levels::{
    stage_def, EnemyKind, DESIGN_H, DESIGN_W, TOTAL_STAGES,
};
use bevy::image::ImageSampler;
use bevy::render::render_asset::RenderAssetUsages;

const MAX_ENEMIES: usize = 24;
const MAX_PODS: usize = 4;
const MAX_PICKUPS: usize = 4;
const MAX_POPUPS: usize = 12;

const BG_DARK: Color = Color::srgb(0.05, 0.07, 0.09);
const STEEL_BAR: Color = Color::srgba(0.09, 0.11, 0.14, 0.86);
const STEEL_BORDER: Color = Color::srgba(0.86, 0.64, 0.28, 0.45);
const GOLD_TEXT: Color = Color::srgb(1.0, 0.84, 0.42);
const ORANGE_BTN: Color = Color::srgb(0.92, 0.34, 0.14);
const ORANGE_RIM: Color = Color::srgb(1.0, 0.66, 0.26);
const CRIMSON_PILL: Color = Color::srgba(0.42, 0.10, 0.09, 0.90);
const GREEN_ON: Color = Color::srgba(0.14, 0.44, 0.28, 0.92);
const TEAL_BTN: Color = Color::srgba(0.12, 0.42, 0.48, 0.86);
const TEAL_BTN_PRESSED: Color = Color::srgba(0.24, 0.66, 0.74, 0.98);
const FIRE_BTN: Color = Color::srgba(0.84, 0.36, 0.12, 0.88);
const FIRE_BTN_PRESSED: Color = Color::srgba(1.0, 0.56, 0.24, 0.98);
const DROP_BTN: Color = Color::srgba(0.16, 0.19, 0.23, 0.82);
const DROP_BTN_PRESSED: Color = Color::srgba(0.32, 0.38, 0.46, 0.96);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ContraAction {
    BackToLibrary,
    SelectStage(usize),
    SetThirtyLives(bool),
    StartSelectedStage,
    ToggleAutoFire,
    TogglePause,
    RestartStage,
    RestartCampaign,
    NextStage,
    BackToTitle,
    #[allow(dead_code)]
    TouchFire(bool),
    #[allow(dead_code)]
    TouchJump,
    #[allow(dead_code)]
    TouchDrop,
    #[allow(dead_code)]
    QaSetupJungle,
    #[allow(dead_code)]
    QaJumpToBoss,
    #[allow(dead_code)]
    QaForceClear,
}

#[derive(Resource, Default)]
pub(super) struct ContraInputState {
    pub stick_x: f32,
    pub stick_y: f32,
    pub stick_touch: Option<u64>,
    pub stick_mouse: bool,
    pub stick_origin: Vec2,
    pub fire_touch: Option<u64>,
    pub jump_touch: Option<u64>,
    pub drop_touch: Option<u64>,
    pub fire_mouse: bool,
    pub jump_mouse: bool,
    pub drop_mouse: bool,
    pub fire_visual: bool,
    pub jump_visual: bool,
    pub drop_visual: bool,
}

pub(super) fn apply_contra_action(s: &mut Session, action: ContraAction) {
    let g = &mut s.contra;
    match action {
        ContraAction::BackToLibrary => {
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        ContraAction::SelectStage(idx) => {
            g.select_stage(idx);
        }
        ContraAction::SetThirtyLives(val) => {
            g.set_thirty_lives(val);
        }
        ContraAction::StartSelectedStage => {
            let idx = g.save.selected_stage;
            g.start_stage(idx);
        }
        ContraAction::ToggleAutoFire => {
            g.toggle_auto_fire();
        }
        ContraAction::TogglePause => {
            g.toggle_pause();
        }
        ContraAction::RestartStage => {
            let idx = g.stage_idx;
            g.start_stage(idx);
        }
        ContraAction::RestartCampaign => {
            g.start_stage(0);
        }
        ContraAction::NextStage => {
            g.next_stage();
        }
        ContraAction::BackToTitle => {
            g.back_to_title();
        }
        ContraAction::TouchFire(held) => {
            if held && g.screen == ContraScreen::Playing && !g.paused && !g.qa_showcase_freeze {
                s.contra_fire_timer = 0.28;
                if g.hero.fire_cd <= 0.0 {
                    g.fire_hero_weapon();
                }
            }
            return;
        }
        ContraAction::TouchJump => {
            s.contra_touch_jump = true;
            return;
        }
        ContraAction::TouchDrop => {
            s.contra_touch_drop = true;
            return;
        }
        ContraAction::QaSetupJungle => {
            g.qa_setup_jungle_showcase();
        }
        ContraAction::QaJumpToBoss => {
            g.qa_jump_to_boss();
        }
        ContraAction::QaForceClear => {
            g.qa_force_stage_clear();
        }
    }
    if g.dirty_save {
        g.dirty_save = false;
        s.persist_contra();
    }
    s.ui_dirty = true;
}

#[derive(Resource)]
pub(super) struct ContraAssets {
    bg_title: Handle<Image>,
    bg_stages: [Handle<Image>; TOTAL_STAGES],
    bg_stage_1_boss: Handle<Image>,
    hero_torso: Handle<Image>,
    hero_head: Handle<Image>,
    hero_rifle: Handle<Image>,
    hero_tuck: Handle<Image>,
    trooper_upper: Handle<Image>,
    enemy_turret: Handle<Image>,
    pod_wing: Handle<Image>,
    boss_fortress: Handle<Image>,
    boss_tank: Handle<Image>,
    boss_alien: Handle<Image>,
    battle_canvas: Handle<Image>,
    canvas_buf: Vec<u8>,
}

/// 0 = Torso, 1 = Head, 2 = Rifle, 3 = Tucked Somersault Ball, 4..7 = Ghost Afterimage 0..3
#[derive(Component)]
pub(super) struct CtHeroPart(u8);
#[derive(Component)]
pub(super) struct CtEnemySprite(usize);
#[derive(Component)]
pub(super) struct CtPodSprite(usize);
#[derive(Component)]
pub(super) struct CtPickupBadge(usize);
#[derive(Component)]
pub(super) struct CtPickupLabel(usize);
#[derive(Component)]
pub(super) struct CtBossSprite;
#[derive(Component)]
pub(super) struct CtPopupText(usize);
#[derive(Component)]
pub(super) struct CtScoreText;
#[derive(Component)]
pub(super) struct CtLivesText;
#[derive(Component)]
pub(super) struct CtWeaponText;
#[derive(Component)]
pub(super) struct CtProgressFill;
#[derive(Component)]
pub(super) struct CtBossPctText;
#[derive(Component)]
pub(super) struct CtFireBtn;
#[derive(Component)]
pub(super) struct CtJumpBtn;
#[derive(Component)]
pub(super) struct CtDropBtn;
#[derive(Component)]
pub(super) struct CtStickBase;
#[derive(Component)]
pub(super) struct CtStickKnob;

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

pub(super) fn setup_contra_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    let bg_title = asset_server.load("contra/bg_title.webp");
    let bg_stages = std::array::from_fn(|i| asset_server.load(stage_def(i).bg_asset));
    let bg_stage_1_boss = asset_server.load("contra/bg_stage_1_boss.webp");
    let hero_torso = asset_server.load("contra/hero_torso.webp");
    let hero_head = asset_server.load("contra/hero_head.webp");
    let hero_rifle = asset_server.load("contra/hero_rifle.webp");
    let hero_tuck = asset_server.load("contra/hero_tuck.webp");
    let trooper_upper = asset_server.load("contra/trooper_upper.webp");
    let enemy_turret = asset_server.load("contra/enemy_turret.webp");
    let pod_wing = asset_server.load("contra/pod_wing.webp");
    let boss_fortress = asset_server.load("contra/boss_fortress.webp");
    let boss_tank = asset_server.load("contra/boss_tank.webp");
    let boss_alien = asset_server.load("contra/boss_alien.webp");

    let canvas_buf = vec![0u8; (CT_CW * CT_CH * 4) as usize];
    let battle_canvas = images.add(make_rgba_image(CT_CW, CT_CH, canvas_buf.clone()));

    commands.insert_resource(ContraAssets {
        bg_title,
        bg_stages,
        bg_stage_1_boss,
        hero_torso,
        hero_head,
        hero_rifle,
        hero_tuck,
        trooper_upper,
        enemy_turret,
        pod_wing,
        boss_fortress,
        boss_tank,
        boss_alien,
        battle_canvas,
        canvas_buf,
    });
}

pub(super) fn update_contra_camera(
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

pub(super) fn contra_input(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    stick_base_q: Query<(&ComputedNode, &GlobalTransform), With<CtStickBase>>,
    fire_btn_q: Query<
        (&ComputedNode, &GlobalTransform),
        (With<CtFireBtn>, Without<CtJumpBtn>, Without<CtDropBtn>, Without<CtStickBase>),
    >,
    jump_btn_q: Query<
        (&ComputedNode, &GlobalTransform),
        (With<CtJumpBtn>, Without<CtFireBtn>, Without<CtDropBtn>, Without<CtStickBase>),
    >,
    drop_btn_q: Query<
        (&ComputedNode, &GlobalTransform),
        (With<CtDropBtn>, Without<CtFireBtn>, Without<CtJumpBtn>, Without<CtStickBase>),
    >,
    mut st: ResMut<ContraInputState>,
    mut session: ResMut<Session>,
) {
    if session.mode != GameMode::Contra || session.library_open {
        *st = ContraInputState::default();
        return;
    }
    let dt = time.delta_secs();
    if session.contra_fire_timer > 0.0 {
        session.contra_fire_timer = (session.contra_fire_timer - dt).max(0.0);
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

    // Independent multi-touch virtual joystick + right-side arcade circles (FIRE / JUMP / DROP).
    // Screen Y down == positive move_y. ComputedNode & GlobalTransform are physical pixels.
    if keys.just_pressed(KeyCode::KeyP)
        && session.contra.screen == ContraScreen::Playing
        && session.contra.outcome == ContraOutcome::Playing
    {
        apply_contra_action(&mut session, ContraAction::TogglePause);
    }
    let playing = session.contra.screen == ContraScreen::Playing
        && !session.contra.paused
        && session.contra.outcome == ContraOutcome::Playing;
    let mut sx = 0.0_f32;
    let mut sy = 0.0_f32;
    let mut touch_jump_pressed = false;
    let mut touch_drop_pressed = false;

    let hit_circle = |phys_pos: Vec2, node: &ComputedNode, tf: &GlobalTransform, pad: f32| -> bool {
        let center = tf.translation().truncate();
        let radius = node.size().x.max(node.size().y) * 0.5;
        radius > 1.0 && (phys_pos - center).length() <= radius * pad
    };

    if playing {
        if let Ok(window) = windows.single() {
            let ww = window.width();
            let wh = window.height();
            let factor = window.scale_factor();

            // Release touch pointers that are no longer active
            if st.stick_touch.is_some_and(|id| touches.get_pressed(id).is_none()) {
                st.stick_touch = None;
            }
            if st.fire_touch.is_some_and(|id| touches.get_pressed(id).is_none()) {
                st.fire_touch = None;
            }
            if st.jump_touch.is_some_and(|id| touches.get_pressed(id).is_none()) {
                st.jump_touch = None;
            }
            if st.drop_touch.is_some_and(|id| touches.get_pressed(id).is_none()) {
                st.drop_touch = None;
            }

            let stick_base = stick_base_q
                .single()
                .ok()
                .map(|(n, tf)| (tf.translation().truncate(), n.size().x.max(n.size().y) * 0.5));

            for t in touches.iter_just_pressed() {
                let tid = t.id();
                let p = t.position();
                let pp = p * factor;
                let hit_fire = fire_btn_q
                    .iter()
                    .any(|(n, tf)| hit_circle(pp, n, tf, 1.10));
                let hit_jump = jump_btn_q
                    .iter()
                    .any(|(n, tf)| hit_circle(pp, n, tf, 1.10));
                let hit_drop = drop_btn_q
                    .iter()
                    .any(|(n, tf)| hit_circle(pp, n, tf, 1.10));

                if hit_fire && Some(tid) != st.stick_touch {
                    st.fire_touch = Some(tid);
                } else if hit_jump && Some(tid) != st.stick_touch {
                    st.jump_touch = Some(tid);
                    touch_jump_pressed = true;
                } else if hit_drop && Some(tid) != st.stick_touch {
                    st.drop_touch = Some(tid);
                    touch_drop_pressed = true;
                } else if p.x < ww * 0.48 && p.y > wh * 0.14 && st.stick_touch.is_none() {
                    st.stick_touch = Some(tid);
                    if let Some((center, radius)) = stick_base {
                        if (pp - center).length() <= radius * 1.25 {
                            st.stick_origin = center / factor;
                        } else {
                            st.stick_origin = p;
                        }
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
                } else {
                    st.stick_touch = None;
                }
            }

            // Mouse fallback for desktop testing (when no touch is active)
            if touches.iter().next().is_none() {
                if let Some(cursor) = window.cursor_position() {
                    if mouse.just_pressed(MouseButton::Left) {
                        let cp = cursor * factor;
                        let hit_fire = fire_btn_q
                            .iter()
                            .any(|(n, tf)| hit_circle(cp, n, tf, 1.10));
                        let hit_jump = jump_btn_q
                            .iter()
                            .any(|(n, tf)| hit_circle(cp, n, tf, 1.10));
                        let hit_drop = drop_btn_q
                            .iter()
                            .any(|(n, tf)| hit_circle(cp, n, tf, 1.10));
                        if hit_fire {
                            st.fire_mouse = true;
                        } else if hit_jump {
                            st.jump_mouse = true;
                            touch_jump_pressed = true;
                        } else if hit_drop {
                            st.drop_mouse = true;
                            touch_drop_pressed = true;
                        } else if cursor.x < ww * 0.48 && cursor.y > wh * 0.14 {
                            st.stick_mouse = true;
                            if let Some((center, radius)) = stick_base {
                                if (cp - center).length() <= radius * 1.25 {
                                    st.stick_origin = center / factor;
                                } else {
                                    st.stick_origin = cursor;
                                }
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
                    st.drop_mouse = false;
                }
            } else {
                st.stick_mouse = false;
                st.fire_mouse = false;
                st.jump_mouse = false;
                st.drop_mouse = false;
            }
        }
    } else {
        st.stick_mouse = false;
        st.stick_touch = None;
        st.fire_touch = None;
        st.jump_touch = None;
        st.drop_touch = None;
        st.fire_mouse = false;
        st.jump_mouse = false;
        st.drop_mouse = false;
    }
    st.stick_x = sx;
    st.stick_y = sy;
    st.fire_visual = st.fire_touch.is_some() || st.fire_mouse;
    st.jump_visual = st.jump_touch.is_some() || st.jump_mouse;
    st.drop_visual = st.drop_touch.is_some() || st.drop_mouse;
    if mx.abs() < 0.01 && my.abs() < 0.01 {
        mx = sx;
        my = sy;
    }

    let fire = keys.pressed(KeyCode::KeyJ)
        || keys.pressed(KeyCode::KeyZ)
        || st.fire_touch.is_some()
        || st.fire_mouse
        || session.contra_fire_timer > 0.0;
    let jump_pressed = keys.just_pressed(KeyCode::KeyK)
        || keys.just_pressed(KeyCode::KeyX)
        || keys.just_pressed(KeyCode::Space)
        || touch_jump_pressed
        || session.contra_touch_jump;
    let jump_held = keys.pressed(KeyCode::KeyK)
        || keys.pressed(KeyCode::KeyX)
        || keys.pressed(KeyCode::Space)
        || st.jump_touch.is_some()
        || st.jump_mouse;
    let drop_pressed = touch_drop_pressed || session.contra_touch_drop;
    session.contra_touch_jump = false;
    session.contra_touch_drop = false;

    let prev_outcome = session.contra.outcome;
    let prev_boss_zone = session.contra.is_boss_zone();

    session.contra.step(
        dt,
        ContraInput {
            move_x: mx,
            move_y: my,
            aim_dx: mx,
            aim_dy: my,
            fire,
            jump_pressed,
            jump_held,
            drop_pressed,
        },
    );

    if session.contra.dirty_save {
        session.contra.dirty_save = false;
        session.persist_contra();
    }
    if session.contra.outcome != prev_outcome || session.contra.is_boss_zone() != prev_boss_zone {
        session.ui_dirty = true;
    }
}

pub(super) fn sync_contra_canvas(
    session: Res<Session>,
    st: Res<ContraInputState>,
    assets: Option<ResMut<ContraAssets>>,
    mut images: ResMut<Assets<Image>>,
    mut hero_q: Query<(&CtHeroPart, &mut Node, &mut ImageNode, &mut Transform, &mut Visibility), (Without<CtEnemySprite>, Without<CtPodSprite>, Without<CtBossSprite>, Without<CtPickupBadge>, Without<CtPopupText>, Without<CtProgressFill>, Without<CtStickKnob>)>,
    mut enemy_q: Query<
        (&CtEnemySprite, &mut Node, &mut ImageNode, &mut Visibility),
        (Without<CtHeroPart>, Without<CtPodSprite>, Without<CtBossSprite>, Without<CtPickupBadge>, Without<CtPopupText>, Without<CtProgressFill>, Without<CtStickKnob>),
    >,
    mut pod_q: Query<
        (&CtPodSprite, &mut Node, &mut Visibility),
        (Without<CtHeroPart>, Without<CtEnemySprite>, Without<CtBossSprite>, Without<CtPickupBadge>, Without<CtPopupText>, Without<CtProgressFill>, Without<CtStickKnob>),
    >,
    mut pk_q: Query<
        (&CtPickupBadge, &mut Node, &mut Visibility),
        (Without<CtHeroPart>, Without<CtEnemySprite>, Without<CtPodSprite>, Without<CtBossSprite>, Without<CtPopupText>, Without<CtProgressFill>, Without<CtStickKnob>),
    >,
    mut hud_texts: ParamSet<(
        Query<&mut Text, With<CtScoreText>>,
        Query<&mut Text, With<CtLivesText>>,
        Query<&mut Text, With<CtWeaponText>>,
        Query<&mut Text, With<CtBossPctText>>,
        Query<
            (&CtPopupText, &mut Node, &mut Text, &mut TextColor, &mut Visibility),
            (Without<CtHeroPart>, Without<CtEnemySprite>, Without<CtPodSprite>, Without<CtBossSprite>, Without<CtPickupBadge>, Without<CtProgressFill>, Without<CtStickKnob>),
        >,
        Query<(&CtPickupLabel, &mut Text)>,
    )>,
    mut boss_q: Query<
        (&mut Node, &mut ImageNode, &mut Visibility),
        (With<CtBossSprite>, Without<CtHeroPart>, Without<CtEnemySprite>, Without<CtPodSprite>, Without<CtPickupBadge>, Without<CtPopupText>, Without<CtProgressFill>, Without<CtStickKnob>),
    >,
    mut nodes_aux: ParamSet<(
        Query<&mut Node, (With<CtProgressFill>, Without<CtHeroPart>, Without<CtEnemySprite>, Without<CtPodSprite>, Without<CtBossSprite>, Without<CtPickupBadge>, Without<CtPopupText>)>,
        Query<&mut Node, (With<CtStickKnob>, Without<CtHeroPart>, Without<CtEnemySprite>, Without<CtPodSprite>, Without<CtBossSprite>, Without<CtPickupBadge>, Without<CtPopupText>)>,
    )>,
    mut btn_bg_q: Query<
        (Option<&CtFireBtn>, Option<&CtJumpBtn>, Option<&CtDropBtn>, &mut BackgroundColor),
        Or<(With<CtFireBtn>, With<CtJumpBtn>, With<CtDropBtn>)>,
    >,
) {
    if session.mode != GameMode::Contra || session.library_open {
        return;
    }
    let Some(mut assets) = assets else {
        return;
    };
    let g = &session.contra;
    if g.screen != ContraScreen::Playing {
        return;
    }

    // 1. Render real-time VFX, Articulated Limbs, Ribbon, Dust, Shells & Terrain canvas
    contra_canvas::render_contra_canvas(g, &mut assets.canvas_buf);
    if let Some(img) = images.get_mut(&assets.battle_canvas) {
        if let Some(ref mut data) = img.data {
            if data.len() == assets.canvas_buf.len() {
                data.copy_from_slice(&assets.canvas_buf);
            }
        }
    }

    let cam_x = g.cam_x;
    let cam_y = g.cam_y;
    let hs = crate::contra_game::RIG_SCALE;
    let hf = g.hero.facing;
    let anc = g.hero.anchors();
    let is_jump = g.hero.jumping && !g.hero.grounded;
    let invuln_alpha = if g.hero.invuln_t > 0.0 {
        0.62 + 0.38 * (g.time * 16.0).sin().abs()
    } else {
        1.0
    };
    let flash_tint = if g.hero.hit_flash > 0.05 {
        Color::srgba(2.0, 1.85, 1.75, invuln_alpha)
    } else if g.hero.invuln_t > 0.0 {
        Color::srgba(1.15, 1.12, 1.0, invuln_alpha)
    } else {
        Color::WHITE
    };

    // 2. Sync V3 Centered-Pivot Articulated Hero GPU Parts
    for (part, mut node, mut img, mut tf, mut vis) in &mut hero_q {
        let place = |node: &mut Node, wx: f32, wy: f32, w_px: f32, h_px: f32| {
            let wp = w_px / DESIGN_W * 100.0;
            let hp = h_px / DESIGN_H * 100.0;
            node.left = Val::Percent((wx - cam_x) / DESIGN_W * 100.0 - wp * 0.5);
            node.top = Val::Percent((wy - cam_y) / DESIGN_H * 100.0 - hp * 0.5);
            node.width = Val::Percent(wp);
            node.height = Val::Percent(hp);
        };
        match part.0 {
            0 => {
                // Torso (hip pivot centered!)
                if is_jump || g.hero.diving {
                    *vis = Visibility::Hidden;
                } else {
                    place(&mut node, anc.hip.0, anc.hip.1, 180.0 * 0.86 * hs, 180.0 * 0.86 * hs);
                    img.image = assets.hero_torso.clone();
                    img.flip_x = hf < 0.0;
                    img.color = flash_tint;
                    tf.rotation = Quat::from_rotation_z((-g.hero.torso_deg * hf).to_radians());
                    tf.scale = Vec3::new(g.hero.torso_sx, g.hero.torso_sy, 1.0);
                    *vis = Visibility::Visible;
                }
            }
            1 => {
                // Head (neck pivot centered!)
                if is_jump || g.hero.diving {
                    *vis = Visibility::Hidden;
                } else {
                    place(&mut node, anc.neck.0, anc.neck.1, 120.0 * 0.90 * hs, 120.0 * 0.90 * hs);
                    img.image = assets.hero_head.clone();
                    img.flip_x = hf < 0.0;
                    img.color = flash_tint;
                    tf.rotation = Quat::from_rotation_z((-(g.hero.torso_deg * 0.4 + g.hero.head_deg) * hf).to_radians());
                    tf.scale = Vec3::ONE;
                    *vis = Visibility::Visible;
                }
            }
            2 => {
                // Rifle + Arms (shoulder pivot centered, barrel pre-leveled horizontal 0 deg!)
                if is_jump || g.hero.diving {
                    *vis = Visibility::Hidden;
                } else {
                    let rr = g.hero.rifle_deg.to_radians();
                    let rec_x = -rr.cos() * g.hero.recoil * hf;
                    let rec_y = rr.sin() * g.hero.recoil;
                    place(&mut node, anc.shoulder.0 + rec_x, anc.shoulder.1 + rec_y, 260.0 * 0.82 * hs, 260.0 * 0.82 * hs);
                    img.image = assets.hero_rifle.clone();
                    img.flip_x = hf < 0.0;
                    img.color = flash_tint;
                    tf.rotation = Quat::from_rotation_z((-g.hero.rifle_deg * hf).to_radians());
                    tf.scale = Vec3::ONE;
                    *vis = Visibility::Visible;
                }
            }
            3 => {
                // Classic Contra Tucked-Knee Forward Somersault Cannonball!
                // Note: in Bevy UI (Y-down), +rad rotates CLOCKWISE (forward when facing right)!
                if is_jump && !g.hero.diving {
                    place(&mut node, g.hero.x, g.hero.y - 46.0, 220.0 * 0.82 * hs, 220.0 * 0.82 * hs);
                    img.image = assets.hero_tuck.clone();
                    img.flip_x = hf < 0.0;
                    img.color = flash_tint;
                    tf.rotation = Quat::from_rotation_z(-g.hero.somersault_angle);
                    tf.scale = Vec3::ONE;
                    *vis = Visibility::Visible;
                } else {
                    *vis = Visibility::Hidden;
                }
            }
            g_i => {
                // Fading Tucked Somersault Ghost Afterimages (4..7)
                let idx = (g_i - 4) as usize;
                if is_jump && !g.hero.diving {
                    if let Some(ai) = g.afterimages.get(idx) {
                        place(&mut node, ai.x, ai.y, 220.0 * 0.80 * hs, 220.0 * 0.80 * hs);
                        img.image = assets.hero_tuck.clone();
                        img.flip_x = ai.facing < 0.0;
                        img.color = Color::srgba(1.0, 0.56, 0.34, ai.alpha * 0.72);
                        tf.rotation = Quat::from_rotation_z(-ai.angle_rad);
                        tf.scale = Vec3::ONE;
                        *vis = Visibility::Visible;
                    } else {
                        *vis = Visibility::Hidden;
                    }
                } else {
                    *vis = Visibility::Hidden;
                }
            }
        }
    }

    // 3. Sync Enemies Sprite Pool (Articulated Trooper Upper Bodies + Recoiling Cliff Turrets)
    for (tag, mut node, mut img, mut vis) in &mut enemy_q {
        if let Some(e) = g.enemies.get(tag.0).filter(|e| e.alive) {
            let sx = (e.x - cam_x) / DESIGN_W * 100.0;
            let sy_feet = (e.y - cam_y) / DESIGN_H * 100.0;
            if sx < -14.0 || sx > 114.0 || sy_feet < -14.0 || sy_feet > 114.0 {
                *vis = Visibility::Hidden;
                continue;
            }
            if e.kind == EnemyKind::Turret {
                let wp = 14.2;
                let hp = 23.0;
                let kick = e.recoil * 0.06;
                node.left = Val::Percent(sx - wp * 0.5 + kick);
                node.top = Val::Percent(sy_feet - hp + 1.0);
                node.width = Val::Percent(wp);
                node.height = Val::Percent(hp);
                img.image = assets.enemy_turret.clone();
                img.flip_x = false;
            } else {
                let s = hs * 0.86;
                let hip_y = if e.kneeling { e.y - 38.0 * s } else { e.y - 60.0 * s };
                let w_px = 200.0 * s * 0.96;
                let h_px = 200.0 * s * 0.96;
                let wp = w_px / DESIGN_W * 100.0;
                let hp = h_px / DESIGN_H * 100.0;
                node.left = Val::Percent((e.x - cam_x) / DESIGN_W * 100.0 - wp * 0.5);
                node.top = Val::Percent((hip_y - cam_y) / DESIGN_H * 100.0 - hp * 0.5);
                node.width = Val::Percent(wp);
                node.height = Val::Percent(hp);
                img.image = assets.trooper_upper.clone();
                img.flip_x = e.facing > 0.0;
            }
            img.color = if e.hit_flash > 0.05 {
                Color::srgb(2.0, 1.85, 1.75)
            } else {
                Color::WHITE
            };
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // 4. Sync Winged Weapon Pods
    for (tag, mut node, mut vis) in &mut pod_q {
        if let Some(pod) = g.pods.get(tag.0).filter(|p| p.alive && p.spawned) {
            let sx = (pod.x - cam_x) / DESIGN_W * 100.0;
            let sy = (pod.y - cam_y) / DESIGN_H * 100.0;
            node.left = Val::Percent(sx - 6.0);
            node.top = Val::Percent(sy - 7.5);
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // 5. Sync Falling/Bouncing Letter Pickups
    for (tag, mut node, mut vis) in &mut pk_q {
        if let Some(pk) = g.pickups.get(tag.0).filter(|p| p.alive) {
            let sx = (pk.x - cam_x) / DESIGN_W * 100.0;
            let sy = (pk.y - cam_y) / DESIGN_H * 100.0;
            node.left = Val::Percent(sx - 1.8);
            node.top = Val::Percent(sy - 3.6);
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
    for (tag, mut txt) in &mut hud_texts.p5() {
        if let Some(pk) = g.pickups.get(tag.0).filter(|p| p.alive) {
            txt.0 = pk.kind.code().to_string();
        }
    }

    // 6. Sync Boss Sprite (flush right edge, full bunker height matching design_contra_03_boss.png!)
    for (mut node, mut img, mut vis) in &mut boss_q {
        if g.boss.active && !g.boss.dead {
            let sx = (g.boss.x - cam_x) / DESIGN_W * 100.0;
            let sy = (g.boss.y - cam_y) / DESIGN_H * 100.0;
            let is_fort = g.boss.kind.sprite_asset() == "contra/boss_fortress.webp";
            if is_fort {
                let end_cam = (g.def.world_w - DESIGN_W).max(0.0);
                node.left = Val::Percent(64.5 + (end_cam - cam_x) / DESIGN_W * 100.0);
                node.top = Val::Percent(0.0);
                node.width = Val::Percent(36.0);
                node.height = Val::Percent(76.0);
            } else {
                node.left = Val::Percent(sx - 21.0);
                node.top = Val::Percent(sy - 32.0);
                node.width = Val::Percent(38.0);
                node.height = Val::Percent(78.0);
            }
            img.image = match g.boss.kind.sprite_asset() {
                "contra/boss_tank.webp" => assets.boss_tank.clone(),
                "contra/boss_alien.webp" => assets.boss_alien.clone(),
                _ => assets.boss_fortress.clone(),
            };
            img.color = if g.boss.hit_flash > 0.05 {
                Color::srgb(1.9, 1.75, 1.65)
            } else {
                Color::WHITE
            };
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // 7. Sync Floating Crit & Pickup Popups
    for (tag, mut node, mut txt, mut col, mut vis) in &mut hud_texts.p4() {
        if let Some(p) = g.popups.get(tag.0) {
            let sx = (p.x - cam_x) / DESIGN_W * 100.0;
            let sy = (p.y - cam_y) / DESIGN_H * 100.0;
            node.left = Val::Percent(sx - 6.0);
            node.top = Val::Percent(sy);
            txt.0 = p.text.clone();
            let alpha = (1.0 - (p.age / p.max_age).powi(2)).clamp(0.0, 1.0);
            col.0 = Color::srgba(
                p.color[0] as f32 / 255.0,
                p.color[1] as f32 / 255.0,
                p.color[2] as f32 / 255.0,
                alpha,
            );
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // 8. Sync HUD Text & Progress Bar
    for mut t in &mut hud_texts.p0() {
        t.0 = format_score(g.score);
    }
    for mut t in &mut hud_texts.p1() {
        t.0 = format!("1P ×{}", g.hero.lives);
    }
    for mut t in &mut hud_texts.p2() {
        t.0 = if g.hero.barrier_t > 0.1 {
            format!("{} · 盾{}s", g.hero.weapon.label(), g.hero.barrier_t.ceil() as u32)
        } else if g.hero.rapid_level > 0 {
            format!("{} · 速+{}", g.hero.weapon.label(), g.hero.rapid_level)
        } else {
            g.hero.weapon.label().to_string()
        };
    }
    for mut t in &mut hud_texts.p3() {
        let pct = ((g.boss.hp / g.boss.max_hp.max(1.0)) * 100.0).round().clamp(0.0, 100.0) as u32;
        t.0 = format!("{pct}%");
    }
    for mut node in &mut nodes_aux.p0() {
        let ratio = if g.boss.active && !g.boss.dead {
            (g.boss.hp / g.boss.max_hp.max(1.0)).clamp(0.0, 1.0)
        } else {
            g.stage_progress()
        };
        node.width = Val::Percent(ratio * 100.0);
    }
    for mut node in &mut nodes_aux.p1() {
        node.left = Val::Px(st.stick_x * 36.0);
        node.top = Val::Px(st.stick_y * 36.0);
    }
    for (is_fire, is_jump, is_drop, mut bg) in &mut btn_bg_q {
        if is_fire.is_some() {
            bg.0 = if st.fire_visual { FIRE_BTN_PRESSED } else { FIRE_BTN };
        } else if is_jump.is_some() {
            bg.0 = if st.jump_visual { TEAL_BTN_PRESSED } else { TEAL_BTN };
        } else if is_drop.is_some() {
            bg.0 = if st.drop_visual { DROP_BTN_PRESSED } else { DROP_BTN };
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

pub(super) fn contra_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    assets: Option<&ContraAssets>,
) {
    let g = &s.contra;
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
            ContraScreen::Title => build_title_hub(root, art, g, assets),
            ContraScreen::Playing => build_battle_screen(root, art, g, assets),
        });
}

fn build_title_hub(
    root: &mut ChildSpawnerCommands,
    art: &Art,
    g: &ContraGame,
    assets: Option<&ContraAssets>,
) {
    root.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Relative,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(BG_DARK),
    ))
    .with_children(|canvas| {
        // Full-bleed heroic Contra cover artwork
        if let Some(a) = assets {
            canvas.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                ImageNode::new(a.bg_title.clone()),
            ));
        }

        // Ultra-smooth seamless horizontal left vignette (12 fine steps!)
        canvas.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(36.0),
                height: Val::Percent(100.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.07, 0.10, 0.58)),
        ));
        for i in 0..12 {
            let x_pct = 36.0 + i as f32 * 2.5;
            let t = (i as f32 + 0.5) / 12.0;
            let a = 0.58 * (1.0 - t) * (1.0 - t);
            canvas.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(x_pct),
                    top: Val::Px(0.0),
                    width: Val::Percent(2.6),
                    height: Val::Percent(100.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.07, 0.10, a)),
            ));
        }

        // Left column content matching design_contra_01_title.png
        canvas
            .spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(3.2),
                top: Val::Percent(3.6),
                width: Val::Percent(58.0),
                height: Val::Percent(92.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(14.0),
                ..default()
            })
            .with_children(|col| {
                // Back to library pill
                col.spawn((
                    Button,
                    Action::Contra(ContraAction::BackToLibrary),
                    Node {
                        width: Val::Px(122.0),
                        height: Val::Px(40.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(1.5)),
                        ..default()
                    },
                    BackgroundColor(STEEL_BAR),
                    BorderColor(Color::srgba(0.85, 0.88, 0.92, 0.35)),
                    BorderRadius::all(Val::Px(20.0)),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("< 返回库"),
                        TextFont {
                            font: art.font.clone(),
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

                // Iconic fiery title row
                col.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Baseline,
                    column_gap: Val::Px(14.0),
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Text::new("魂斗罗"),
                        TextFont {
                            font: art.font.clone(),
                            font_size: 76.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.84, 0.30)),
                    ));
                    row.spawn((
                        Text::new("· 铁血重制"),
                        TextFont {
                            font: art.font.clone(),
                            font_size: 36.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 0.38, 0.24)),
                    ));
                });

                // Subtitle
                col.spawn((
                    Text::new("经典 8 关高清现代街机版  ｜  1P 红衣硬核单人闯关"),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 19.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.90, 0.92, 0.95)),
                ));

                // 2x4 Stage Selector Grid
                col.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(12.0),
                    margin: UiRect::top(Val::Px(6.0)),
                    ..default()
                })
                .with_children(|grid| {
                    for row_i in 0..2 {
                        grid.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(12.0),
                            ..default()
                        })
                        .with_children(|row| {
                            for col_i in 0..4 {
                                let idx = row_i * 4 + col_i;
                                let d = stage_def(idx);
                                let selected = g.save.selected_stage == idx;
                                let cleared = g.save.cleared[idx];
                                let bg = if selected {
                                    Color::srgba(0.84, 0.32, 0.14, 0.92)
                                } else {
                                    Color::srgba(0.11, 0.14, 0.18, 0.82)
                                };
                                let bc = if selected {
                                    ORANGE_RIM
                                } else if cleared {
                                    Color::srgba(0.32, 0.86, 0.54, 0.65)
                                } else {
                                    Color::srgba(0.65, 0.72, 0.80, 0.32)
                                };
                                row.spawn((
                                    Button,
                                    Action::Contra(ContraAction::SelectStage(idx)),
                                    Node {
                                        width: Val::Px(194.0),
                                        height: Val::Px(74.0),
                                        padding: UiRect::horizontal(Val::Px(14.0)),
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::Center,
                                        row_gap: Val::Px(4.0),
                                        border: UiRect::all(Val::Px(if selected { 2.5 } else { 1.4 })),
                                        ..default()
                                    },
                                    BackgroundColor(bg),
                                    BorderColor(bc),
                                    BorderRadius::all(Val::Px(12.0)),
                                ))
                                .with_children(|card| {
                                    let title_txt = if cleared {
                                        format!("{} {} ★", d.code, d.name)
                                    } else {
                                        format!("{} {}", d.code, d.name)
                                    };
                                    card.spawn((
                                        Text::new(title_txt),
                                        TextFont {
                                            font: art.font.clone(),
                                            font_size: 20.0,
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                    card.spawn((
                                        Text::new(d.subtitle),
                                        TextFont {
                                            font: art.font.clone(),
                                            font_size: 13.5,
                                            ..default()
                                        },
                                        TextColor(if selected {
                                            Color::srgb(1.0, 0.90, 0.72)
                                        } else {
                                            Color::srgb(0.68, 0.74, 0.80)
                                        }),
                                    ));
                                });
                            }
                        });
                    }
                });

                // 3-life vs 30-life Konami Code toggle row
                col.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: Val::Px(14.0),
                    margin: UiRect::top(Val::Px(10.0)),
                    ..default()
                })
                .with_children(|row| {
                    let is_30 = g.save.thirty_lives;
                    row.spawn((
                        Button,
                        Action::Contra(ContraAction::SetThirtyLives(false)),
                        Node {
                            width: Val::Px(260.0),
                            height: Val::Px(48.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(if !is_30 { 2.2 } else { 1.4 })),
                            ..default()
                        },
                        BackgroundColor(if !is_30 {
                            ORANGE_BTN
                        } else {
                            Color::srgba(0.11, 0.14, 0.18, 0.86)
                        }),
                        BorderColor(if !is_30 {
                            ORANGE_RIM
                        } else {
                            Color::srgba(0.7, 0.76, 0.84, 0.35)
                        }),
                        BorderRadius::all(Val::Px(24.0)),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new("经典 3 命街机模式"),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 17.5,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    row.spawn((
                        Button,
                        Action::Contra(ContraAction::SetThirtyLives(true)),
                        Node {
                            width: Val::Px(332.0),
                            height: Val::Px(48.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(if is_30 { 2.2 } else { 1.4 })),
                            ..default()
                        },
                        BackgroundColor(if is_30 {
                            ORANGE_BTN
                        } else {
                            Color::srgba(0.11, 0.14, 0.18, 0.86)
                        }),
                        BorderColor(if is_30 {
                            ORANGE_RIM
                        } else {
                            Color::srgba(0.7, 0.76, 0.84, 0.35)
                        }),
                        BorderRadius::all(Val::Px(24.0)),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(if is_30 {
                                "秘籍 30 命模式 · 已激活"
                            } else {
                                "秘籍 30 命模式"
                            }),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 17.5,
                                ..default()
                            },
                            TextColor(if is_30 { GOLD_TEXT } else { Color::WHITE }),
                        ));
                    });
                });

                // Giant Start CTA Button
                col.spawn((
                    Button,
                    Action::Contra(ContraAction::StartSelectedStage),
                    Node {
                        width: Val::Px(396.0),
                        height: Val::Px(68.0),
                        margin: UiRect::top(Val::Px(8.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(2.8)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.88, 0.25, 0.12)),
                    BorderColor(GOLD_TEXT),
                    BorderRadius::all(Val::Px(34.0)),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new(format!("开始突击 · 第 {} 关  >", g.save.selected_stage + 1)),
                        TextFont {
                            font: art.font.clone(),
                            font_size: 28.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

                // Bottom Weapon Strip Legend
                col.spawn((
                    Text::new(
                        "经典飞鹰胶囊武器： [S] 五路散弹  [M] 机关枪  [L] 贯穿激光  [F] 旋转火球  [R] 射速提升  [B] 无敌护盾",
                    ),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 14.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.84, 0.88, 0.90)),
                ));
            });
    });
}

fn build_battle_screen(
    root: &mut ChildSpawnerCommands,
    art: &Art,
    g: &ContraGame,
    assets: Option<&ContraAssets>,
) {
    let boss_zone = g.is_boss_zone();
    root.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            position_type: PositionType::Relative,
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(BG_DARK),
    ))
    .with_children(|arena| {
        // 1. Stage Parallax Backdrop (switches to dramatic sunset in Stage 1 Boss Arena!)
        if let Some(a) = assets {
            let bg_handle = if g.stage_idx == 0 && boss_zone {
                a.bg_stage_1_boss.clone()
            } else {
                a.bg_stages[g.stage_idx.min(TOTAL_STAGES - 1)].clone()
            };
            arena.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                ImageNode::new(bg_handle),
            ));

            // 2. Boss GPU Sprite (behind foreground VFX flames/smoke)
            arena.spawn((
                CtBossSprite,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(70.0),
                    top: Val::Percent(18.0),
                    width: Val::Percent(40.0),
                    height: Val::Percent(86.0),
                    ..default()
                },
                ImageNode::new(a.boss_fortress.clone()),
                Visibility::Hidden,
            ));

            // 3. Dynamic Real-Time Terrain, Exploding Bridges, 5-Way Plasma Orbs & Explosions Canvas
            arena.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    ..default()
                },
                ImageNode::new(a.battle_canvas.clone()),
            ));

            // 4. Flying Winged Weapon Pods Pool
            for i in 0..MAX_PODS {
                arena.spawn((
                    CtPodSprite(i),
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(12.2),
                        height: Val::Percent(15.2),
                        ..default()
                    },
                    ImageNode::new(a.pod_wing.clone()),
                    Visibility::Hidden,
                ));
            }

            // 5. Bouncing Letter Pickups Pool
            for i in 0..MAX_PICKUPS {
                arena
                    .spawn((
                        CtPickupBadge(i),
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Px(46.0),
                            height: Val::Px(46.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.86, 0.22, 0.14)),
                        BorderColor(GOLD_TEXT),
                        BorderRadius::all(Val::Px(23.0)),
                        Visibility::Hidden,
                    ))
                    .with_children(|b| {
                        b.spawn((
                            CtPickupLabel(i),
                            Text::new("S"),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 24.0,
                                ..default()
                            },
                            TextColor(GOLD_TEXT),
                        ));
                    });
            }

            // 6. Enemies Sprite Pool (Trooper Upper Bodies & Recoiling Cliff Turrets)
            for i in 0..MAX_ENEMIES {
                arena.spawn((
                    CtEnemySprite(i),
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(10.0),
                        height: Val::Percent(20.0),
                        ..default()
                    },
                    ImageNode::new(a.trooper_upper.clone()),
                    Visibility::Hidden,
                ));
            }

            // 7. V3 Articulated Hero GPU Upper-Body Parts + Somersault Ghost Afterimages
            for gi in 0..4u8 {
                arena.spawn((
                    CtHeroPart(4 + gi),
                    Node {
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                    ImageNode::new(a.hero_tuck.clone()),
                    Visibility::Hidden,
                ));
            }
            arena.spawn((
                CtHeroPart(0), // Torso
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                ImageNode::new(a.hero_torso.clone()),
                Visibility::Visible,
            ));
            arena.spawn((
                CtHeroPart(1), // Head
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                ImageNode::new(a.hero_head.clone()),
                Visibility::Visible,
            ));
            arena.spawn((
                CtHeroPart(2), // Arms + Rifle (independent 8-dir rotation!)
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                ImageNode::new(a.hero_rifle.clone()),
                Visibility::Visible,
            ));
            arena.spawn((
                CtHeroPart(3), // Tucked Clockwise Forward Somersault Cannonball
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
                ImageNode::new(a.hero_tuck.clone()),
                Visibility::Hidden,
            ));

            // 8. Floating Crit & Pickup Popups Pool (crisp dark pill backing for readability!)
            for i in 0..MAX_POPUPS {
                arena.spawn((
                    CtPopupText(i),
                    Node {
                        position_type: PositionType::Absolute,
                        padding: UiRect::axes(Val::Px(10.0), Val::Px(4.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.08, 0.04, 0.02, 0.72)),
                    BorderRadius::all(Val::Px(8.0)),
                    Text::new(""),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 24.0,
                        ..default()
                    },
                    TextColor(GOLD_TEXT),
                    Visibility::Hidden,
                ));
            }
        }

        // 9. Top Translucent Dark-Steel Arcade HUD Bar
        arena
            .spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(12.0),
                right: Val::Px(12.0),
                top: Val::Px(10.0),
                height: Val::Px(46.0),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(8.0),
                ..default()
            })
            .with_children(|hud| {
                // Left: Back + Lives & Score pill
                hud.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.0),
                    flex_shrink: 0.0,
                    ..default()
                })
                .with_children(|left| {
                    left.spawn((
                        Button,
                        Action::Contra(ContraAction::BackToTitle),
                        Node {
                            height: Val::Px(42.0),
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
                        b.spawn((
                            Text::new("< 返回"),
                            TextLayout::new_with_no_wrap(),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 15.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    left.spawn((
                        Node {
                            height: Val::Px(42.0),
                            padding: UiRect::horizontal(Val::Px(10.0)),
                            flex_direction: FlexDirection::Row,
                            flex_shrink: 0.0,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.0),
                            border: UiRect::all(Val::Px(1.8)),
                            ..default()
                        },
                        BackgroundColor(STEEL_BAR),
                        BorderColor(STEEL_BORDER),
                        BorderRadius::all(Val::Px(21.0)),
                    ))
                    .with_children(|pill| {
                        // Red chevron badge
                        pill.spawn((
                            Node {
                                width: Val::Px(24.0),
                                height: Val::Px(24.0),
                                flex_shrink: 0.0,
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.84, 0.22, 0.14)),
                            BorderColor(GOLD_TEXT),
                            BorderRadius::all(Val::Px(12.0)),
                        ))
                        .with_children(|ic| {
                            ic.spawn((
                                Text::new("▲"),
                                TextLayout::new_with_no_wrap(),
                                TextFont {
                                    font: art.font.clone(),
                                    font_size: 12.0,
                                    ..default()
                                },
                                TextColor(GOLD_TEXT),
                            ));
                        });
                        pill.spawn((
                            CtLivesText,
                            Text::new(format!("1P ×{}", g.hero.lives)),
                            TextLayout::new_with_no_wrap(),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 16.5,
                                ..default()
                            },
                            TextColor(GOLD_TEXT),
                        ));
                        pill.spawn((
                            CtScoreText,
                            Text::new(format_score(g.score)),
                            TextLayout::new_with_no_wrap(),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 17.5,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                });

                // Center: Stage Progress OR Boss HP Bar
                hud.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_shrink: 1.0,
                        min_width: Val::Px(180.0),
                        max_width: Val::Px(400.0),
                        height: Val::Px(42.0),
                        padding: UiRect::horizontal(Val::Px(12.0)),
                        flex_direction: if boss_zone {
                            FlexDirection::Column
                        } else {
                            FlexDirection::Row
                        },
                        align_items: if boss_zone {
                            AlignItems::Stretch
                        } else {
                            AlignItems::Center
                        },
                        justify_content: JustifyContent::Center,
                        row_gap: Val::Px(4.0),
                        column_gap: Val::Px(10.0),
                        border: UiRect::all(Val::Px(1.8)),
                        ..default()
                    },
                    BackgroundColor(STEEL_BAR),
                    BorderColor(if boss_zone {
                        Color::srgba(0.95, 0.34, 0.24, 0.78)
                    } else {
                        Color::srgba(0.68, 0.74, 0.80, 0.38)
                    }),
                    BorderRadius::all(Val::Px(12.0)),
                ))
                .with_children(|mid| {
                    if boss_zone {
                        mid.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|top| {
                            top.spawn((
                                Text::new(format!("{} · BOSS", g.boss.kind.name())),
                                TextLayout::new_with_no_wrap(),
                                TextFont {
                                    font: art.font.clone(),
                                    font_size: 14.5,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                            let pct = ((g.boss.hp / g.boss.max_hp.max(1.0)) * 100.0)
                                .round()
                                .clamp(0.0, 100.0) as u32;
                            top.spawn((
                                CtBossPctText,
                                Text::new(format!("{pct}%")),
                                TextLayout::new_with_no_wrap(),
                                TextFont {
                                    font: art.font.clone(),
                                    font_size: 14.5,
                                    ..default()
                                },
                                TextColor(GOLD_TEXT),
                            ));
                        });
                        mid.spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Px(9.0),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
                            BorderRadius::all(Val::Px(4.5)),
                        ))
                        .with_children(|track| {
                            track.spawn((
                                CtProgressFill,
                                Node {
                                    width: Val::Percent(
                                        (g.boss.hp / g.boss.max_hp.max(1.0) * 100.0)
                                            .clamp(0.0, 100.0),
                                    ),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.95, 0.30, 0.20)),
                                BorderRadius::all(Val::Px(4.5)),
                            ));
                        });
                    } else {
                        mid.spawn((
                            Text::new(format!("第 {} 关 · {}", g.stage_idx + 1, g.def.name)),
                            TextLayout::new_with_no_wrap(),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 15.5,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                        mid.spawn((
                            Node {
                                flex_grow: 1.0,
                                min_width: Val::Px(70.0),
                                max_width: Val::Px(140.0),
                                height: Val::Px(9.0),
                                overflow: Overflow::clip(),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
                            BorderRadius::all(Val::Px(4.5)),
                        ))
                        .with_children(|track| {
                            track.spawn((
                                CtProgressFill,
                                Node {
                                    width: Val::Percent((g.stage_progress() * 100.0).clamp(0.0, 100.0)),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(ORANGE_RIM),
                                BorderRadius::all(Val::Px(4.5)),
                            ));
                        });
                    }
                });

                // Weapon Pill
                hud.spawn((
                    Node {
                        height: Val::Px(42.0),
                        padding: UiRect::horizontal(Val::Px(12.0)),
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
                    wp.spawn((
                        CtWeaponText,
                        Text::new(g.hero.weapon.label()),
                        TextLayout::new_with_no_wrap(),
                        TextFont {
                            font: art.font.clone(),
                            font_size: 15.5,
                            ..default()
                        },
                        TextColor(GOLD_TEXT),
                    ));
                });

                // Right Controls: Auto-fire + Pause
                hud.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    flex_shrink: 0.0,
                    column_gap: Val::Px(8.0),
                    ..default()
                })
                .with_children(|r| {
                    r.spawn((
                        Button,
                        Action::Contra(ContraAction::ToggleAutoFire),
                        Node {
                            height: Val::Px(42.0),
                            padding: UiRect::horizontal(Val::Px(11.0)),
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
                        b.spawn((
                            Text::new(if g.save.auto_fire {
                                "连射: 开"
                            } else {
                                "连射: 关"
                            }),
                            TextLayout::new_with_no_wrap(),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 15.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });

                    r.spawn((
                        Button,
                        Action::Contra(ContraAction::TogglePause),
                        Node {
                            height: Val::Px(42.0),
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
                        b.spawn((
                            Text::new("暂停"),
                            TextLayout::new_with_no_wrap(),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 15.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                    });
                });
            });

        // 10. Bottom-Left 8-Direction Arcade Virtual Joystick
        arena
            .spawn((
                CtStickBase,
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
                    CtStickKnob,
                    Node {
                        width: Val::Px(64.0),
                        height: Val::Px(64.0),
                        border: UiRect::all(Val::Px(2.5)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.16, 0.20, 0.24, 0.62)),
                    BorderColor(GOLD_TEXT),
                    BorderRadius::all(Val::Px(32.0)),
                ));
            });

        // 11. Bottom-Right Arcade Buttons (下跳 / 跳跃 JUMP / 开火 FIRE)
        // Use Val::Px offsets paired with Val::Px diameters so buttons never overlap at any aspect ratio.
        // Use marker components instead of Button+Action so multi-touch never hits PressGate or rebuild_ui.
        arena
            .spawn((
                CtDropBtn,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(134.0),
                    bottom: Val::Px(150.0),
                    width: Val::Px(72.0),
                    height: Val::Px(72.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(DROP_BTN),
                BorderColor(Color::srgba(0.82, 0.86, 0.90, 0.52)),
                BorderRadius::all(Val::Px(36.0)),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("下跳"),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
            });

        arena
            .spawn((
                CtJumpBtn,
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
                BackgroundColor(TEAL_BTN),
                BorderColor(Color::srgba(0.58, 0.92, 0.96, 0.78)),
                BorderRadius::all(Val::Px(52.0)),
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new("跳跃"),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 22.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
                b.spawn((
                    Text::new("JUMP"),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(Color::srgb(0.82, 0.96, 0.98)),
                ));
            });

        arena
            .spawn((
                CtFireBtn,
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
                b.spawn((
                    Text::new("开火"),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 28.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
                b.spawn((
                    Text::new("FIRE"),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 13.0,
                        ..default()
                    },
                    TextColor(GOLD_TEXT),
                ));
            });

        // 12. Pause / Stage Clear / Campaign Victory / Game Over Modal
        if g.paused || g.outcome != ContraOutcome::Playing {
            let (title, sub, primary_lbl, primary_act) = if g.paused {
                (
                    "战术暂停",
                    format!("第 {} 关 · {}  |  得分 {}", g.stage_idx + 1, g.def.name, format_score(g.score)),
                    "继续突击",
                    ContraAction::TogglePause,
                )
            } else {
                match g.outcome {
                    ContraOutcome::StageClear => (
                        "任务完成！",
                        format!("{} 已被摧毁  |  得分 {}", g.boss.kind.name(), format_score(g.score)),
                        "进入下一关 >",
                        ContraAction::NextStage,
                    ),
                    ContraOutcome::CampaignVictory => (
                        "全线通关！",
                        format!("红隼心脏已被消灭  |  总分 {}", format_score(g.score)),
                        "重玩战役",
                        ContraAction::RestartCampaign,
                    ),
                    ContraOutcome::GameOver => (
                        "任务失败",
                        format!("第 {} 关 · {}  |  得分 {}", g.stage_idx + 1, g.def.name, format_score(g.score)),
                        "再次挑战",
                        ContraAction::RestartStage,
                    ),
                    ContraOutcome::Playing => ("", String::new(), "", ContraAction::TogglePause),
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
                    BackgroundColor(Color::srgba(0.02, 0.04, 0.06, 0.68)),
                ))
                .with_children(|dim| {
                    dim.spawn((
                        Node {
                            width: Val::Px(520.0),
                            padding: UiRect::all(Val::Px(32.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(18.0),
                            border: UiRect::all(Val::Px(2.5)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.09, 0.12, 0.16, 0.96)),
                        BorderColor(GOLD_TEXT),
                        BorderRadius::all(Val::Px(22.0)),
                    ))
                    .with_children(|card| {
                        card.spawn((
                            Text::new(title),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 42.0,
                                ..default()
                            },
                            TextColor(GOLD_TEXT),
                        ));
                        card.spawn((
                            Text::new(sub),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 19.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        ));
                        card.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(14.0),
                            margin: UiRect::top(Val::Px(8.0)),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                Button,
                                Action::Contra(primary_act),
                                Node {
                                    width: Val::Px(190.0),
                                    height: Val::Px(52.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(Val::Px(2.0)),
                                    ..default()
                                },
                                BackgroundColor(ORANGE_BTN),
                                BorderColor(GOLD_TEXT),
                                BorderRadius::all(Val::Px(26.0)),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(primary_lbl),
                                    TextFont {
                                        font: art.font.clone(),
                                        font_size: 20.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                            if g.paused || g.outcome == ContraOutcome::StageClear {
                                row.spawn((
                                    Button,
                                    Action::Contra(ContraAction::RestartStage),
                                    Node {
                                        width: Val::Px(120.0),
                                        height: Val::Px(52.0),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(1.6)),
                                        ..default()
                                    },
                                    BackgroundColor(STEEL_BAR),
                                    BorderColor(Color::srgba(0.75, 0.80, 0.86, 0.5)),
                                    BorderRadius::all(Val::Px(26.0)),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Text::new("重来"),
                                        TextFont {
                                            font: art.font.clone(),
                                            font_size: 18.0,
                                            ..default()
                                        },
                                        TextColor(Color::WHITE),
                                    ));
                                });
                            }
                            row.spawn((
                                Button,
                                Action::Contra(ContraAction::BackToTitle),
                                Node {
                                    width: Val::Px(130.0),
                                    height: Val::Px(52.0),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    border: UiRect::all(Val::Px(1.6)),
                                    ..default()
                                },
                                BackgroundColor(STEEL_BAR),
                                BorderColor(Color::srgba(0.75, 0.80, 0.86, 0.5)),
                                BorderRadius::all(Val::Px(26.0)),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("选关主页"),
                                    TextFont {
                                        font: art.font.clone(),
                                        font_size: 18.0,
                                        ..default()
                                    },
                                    TextColor(Color::WHITE),
                                ));
                            });
                        });
                    });
                });
        }
    });
}
