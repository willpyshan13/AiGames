//! 《经典坦克大战 · Battle City 1985 / 90版》1:1 复刻 UI 与多点触控/键盘双输入系统：
//!   - 标题与模式选择（`design_tank_01_title.png`）
//!   - 核心战斗方案 A 对称双翼掌机布局（`design_tank_v2_optA_battle.png`）
//!   - FC 经典击破计分板过关页（`design_tank_03_stage_clear.png`）
//!   - 35 关自由选关 + 自建战场 26×26 地图编辑器 + 暂停/失败弹窗

use super::*;
use crate::battle_city_canvas::{self, BC_CH, BC_CW};
use crate::battle_city_game::{
    BattleCityGame, BcDir, BcEditorBrush, BcInput, BcScreen,
};
use crate::battle_city_levels::{build_stage, BcEnemyKind, GRID_HALF, TOTAL_STAGES};
use bevy::image::ImageSampler;
use bevy::render::render_asset::RenderAssetUsages;

pub(super) const BC_DESIGN_W: f32 = 1568.0;
pub(super) const BC_DESIGN_H: f32 = 720.0;

// Exact Option A Battle Layout Coordinates (1:1 design_tank_v2_optA_battle.png)
const BATTLE_X: f32 = 446.0;
const BATTLE_Y: f32 = 22.0;
const BATTLE_SZ: f32 = 676.0;
const DPAD_CX: f32 = 217.0;
const DPAD_CY: f32 = 496.0;
const DPAD_OUTER_R: f32 = 144.0;
const FIRE_CX: f32 = 1414.0;
const FIRE_CY: f32 = 518.0;
const FIRE_R: f32 = 96.0;

const CONSOLE_BG: Color = Color::srgb(0.114, 0.125, 0.153);
const TITLE_BG: Color = Color::srgb(0.047, 0.051, 0.071);
const PANEL_BG: Color = Color::srgb(0.157, 0.176, 0.220);
const PANEL_EDGE: Color = Color::srgb(0.424, 0.463, 0.525);
const STEEL_FRAME: Color = Color::srgb(0.361, 0.384, 0.424);
const STEEL_HI: Color = Color::srgb(0.604, 0.635, 0.682);
const GOLD_TEXT: Color = Color::srgb(1.0, 0.855, 0.337);
const AMBER_BTN: Color = Color::srgb(0.925, 0.596, 0.094);
const RED_FIRE: Color = Color::srgb(0.886, 0.188, 0.157);
const GREEN_CTA: Color = Color::srgb(0.18, 0.72, 0.32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BattleCityAction {
    BackToLibrary,
    BackToTitle,
    SelectMenu(usize),
    StartSelectedMode,
    OpenStageSelect,
    PickStage(usize),
    StartPickedStage,
    OpenEditor,
    EditorBrush(BcEditorBrush),
    EditorToggleSize,
    EditorClear,
    EditorResetDefault,
    EditorPlay,
    TogglePause,
    RestartStage,
    NextStage,
    ToggleControlMode,
    ToggleAutoFire,
    ToggleSound,
    #[allow(dead_code)]
    QaShowcaseBattle,
    #[allow(dead_code)]
    QaShowStageClear,
}

#[derive(Resource, Default)]
pub(super) struct BattleCityInputState {
    pub move_pointer: Option<u64>,
    pub move_dir: Option<BcDir>,
    pub stick_offset: Vec2,
    pub fire_pointer: Option<u64>,
    pub fire_held: bool,
    pub fire_edge: bool,
    pub editor_drawing: bool,
}

#[derive(Resource)]
pub(super) struct BattleCityAssets {
    battle_canvas: Handle<Image>,
    preview_canvas: Handle<Image>,
    preview_key: (BcScreen, usize, bool),
    brick_logo: Handle<Image>,
    player_tank: Handle<Image>,
    player_cursor: Handle<Image>,
    enemy_mini: Handle<Image>,
    enemy_icons: [Handle<Image>; 4],
    flag: Handle<Image>,
    star_lit: Handle<Image>,
    star_dim: Handle<Image>,
    shield: Handle<Image>,
    shovel: Handle<Image>,
    clock: Handle<Image>,
    eagle: Handle<Image>,
    speaker_on: Handle<Image>,
    speaker_off: Handle<Image>,
    swatches: [Handle<Image>; 6],
}

// Dynamic HUD / visual sync marker components
#[derive(Component)]
pub(super) struct BcScoreText;
#[derive(Component)]
pub(super) struct BcLivesText;
#[derive(Component)]
pub(super) struct BcTierText;
#[derive(Component)]
pub(super) struct BcRemainText;
#[derive(Component)]
pub(super) struct BcShieldText;
#[derive(Component)]
pub(super) struct BcShovelText;
#[derive(Component)]
pub(super) struct BcFreezeText;
#[derive(Component)]
pub(super) struct BcShieldPill;
#[derive(Component)]
pub(super) struct BcShovelPill;
#[derive(Component)]
pub(super) struct BcStarImg(usize);
#[derive(Component)]
pub(super) struct BcEnemySlot(usize);
#[derive(Component)]
pub(super) struct BcDpadArm(BcDir);
#[derive(Component)]
pub(super) struct BcJoyKnob;

fn make_nearest_image(w: usize, h: usize, data: Vec<u8>) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::nearest();
    img
}

pub(super) fn setup_battle_city_assets(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
) {
    let st0 = build_stage(0);
    let mut preview_buf = vec![0u8; BC_CW * BC_CH * 4];
    battle_city_canvas::render_tiles_preview(&mut preview_buf, &st0.tiles, 0.0, true);

    let (lw, lh, lbuf) = battle_city_canvas::render_brick_logo_rgba();
    let (pw, ph, pbuf) = battle_city_canvas::render_icon_tank(None, BcDir::Up);
    let (cw, ch, cbuf) = battle_city_canvas::render_icon_tank(None, BcDir::Right);
    let (mw, mh, mbuf) = battle_city_canvas::render_icon_enemy_mini();
    let (fw, fh, fbuf) = battle_city_canvas::render_icon_flag();
    let (slw, slh, slbuf) = battle_city_canvas::render_icon_star(true);
    let (sdw, sdh, sdbuf) = battle_city_canvas::render_icon_star(false);
    let (shw, shh, shbuf) = battle_city_canvas::render_icon_shield();
    let (svw, svh, svbuf) = battle_city_canvas::render_icon_shovel();
    let (clw, clh, clbuf) = battle_city_canvas::render_icon_clock();
    let (ew, eh, ebuf) = battle_city_canvas::render_icon_eagle();
    let (sonw, sonh, sonbuf) = battle_city_canvas::render_icon_speaker(true);
    let (soffw, soffh, soffbuf) = battle_city_canvas::render_icon_speaker(false);

    let enemy_icons = std::array::from_fn(|i| {
        let (w, h, b) = battle_city_canvas::render_icon_tank(Some(BcEnemyKind::ALL[i]), BcDir::Up);
        images.add(make_nearest_image(w, h, b))
    });
    let swatches = std::array::from_fn(|i| {
        let t = BcEditorBrush::ALL[i].tile();
        let (w, h, b) = battle_city_canvas::render_icon_tile_swatch(t);
        images.add(make_nearest_image(w, h, b))
    });

    commands.insert_resource(BattleCityAssets {
        battle_canvas: images.add(make_nearest_image(BC_CW, BC_CH, preview_buf.clone())),
        preview_canvas: images.add(make_nearest_image(BC_CW, BC_CH, preview_buf)),
        preview_key: (BcScreen::Title, 0, true),
        brick_logo: images.add(make_nearest_image(lw, lh, lbuf)),
        player_tank: images.add(make_nearest_image(pw, ph, pbuf)),
        player_cursor: images.add(make_nearest_image(cw, ch, cbuf)),
        enemy_mini: images.add(make_nearest_image(mw, mh, mbuf)),
        enemy_icons,
        flag: images.add(make_nearest_image(fw, fh, fbuf)),
        star_lit: images.add(make_nearest_image(slw, slh, slbuf)),
        star_dim: images.add(make_nearest_image(sdw, sdh, sdbuf)),
        shield: images.add(make_nearest_image(shw, shh, shbuf)),
        shovel: images.add(make_nearest_image(svw, svh, svbuf)),
        clock: images.add(make_nearest_image(clw, clh, clbuf)),
        eagle: images.add(make_nearest_image(ew, eh, ebuf)),
        speaker_on: images.add(make_nearest_image(sonw, sonh, sonbuf)),
        speaker_off: images.add(make_nearest_image(soffw, soffh, soffbuf)),
        swatches,
    });
}

pub(super) fn apply_battle_city_action(s: &mut Session, action: BattleCityAction) {
    let g = &mut s.battle_city;
    match action {
        BattleCityAction::BackToLibrary => {
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        BattleCityAction::BackToTitle => {
            g.screen = BcScreen::Title;
            g.paused = false;
            g.ui_dirty = true;
        }
        BattleCityAction::SelectMenu(idx) => {
            g.menu_cursor = idx.min(3);
            g.save.mode_90 = g.menu_cursor == 1;
            g.ui_dirty = true;
        }
        BattleCityAction::StartSelectedMode => match g.menu_cursor {
            0 => g.start_new_campaign(false, 0),
            1 => g.start_new_campaign(true, 0),
            2 => {
                g.screen = BcScreen::StageSelect;
                g.ui_dirty = true;
            }
            _ => {
                g.screen = BcScreen::Editor;
                g.ui_dirty = true;
            }
        },
        BattleCityAction::OpenStageSelect => {
            g.screen = BcScreen::StageSelect;
            g.ui_dirty = true;
        }
        BattleCityAction::PickStage(idx) => {
            g.selected_stage = idx.min(TOTAL_STAGES - 1);
            g.ui_dirty = true;
        }
        BattleCityAction::StartPickedStage => {
            let st = g.selected_stage;
            g.start_new_campaign(g.save.mode_90, st);
        }
        BattleCityAction::OpenEditor => {
            g.screen = BcScreen::Editor;
            g.ui_dirty = true;
        }
        BattleCityAction::EditorBrush(b) => {
            g.editor_brush = b;
            g.ui_dirty = true;
        }
        BattleCityAction::EditorToggleSize => {
            g.editor_big_brush = !g.editor_big_brush;
            g.ui_dirty = true;
        }
        BattleCityAction::EditorClear => {
            g.clear_editor_map();
            g.ui_dirty = true;
        }
        BattleCityAction::EditorResetDefault => {
            g.reset_editor_to_stage1();
            g.ui_dirty = true;
        }
        BattleCityAction::EditorPlay => {
            g.start_custom_map();
        }
        BattleCityAction::TogglePause => g.toggle_pause(),
        BattleCityAction::RestartStage => g.restart_stage(),
        BattleCityAction::NextStage => g.next_stage(),
        BattleCityAction::ToggleControlMode => {
            g.save.control_joystick = !g.save.control_joystick;
            g.save_dirty = true;
            g.ui_dirty = true;
        }
        BattleCityAction::ToggleAutoFire => {
            g.save.auto_fire = !g.save.auto_fire;
            g.save_dirty = true;
            g.ui_dirty = true;
        }
        BattleCityAction::ToggleSound => {
            g.save.sound_on = !g.save.sound_on;
            g.save_dirty = true;
            g.ui_dirty = true;
        }
        BattleCityAction::QaShowcaseBattle => {
            g.setup_qa_battle_showcase();
        }
        BattleCityAction::QaShowStageClear => {
            g.setup_qa_stage_clear();
        }
    }
    if g.save_dirty {
        g.save_dirty = false;
        s.persist_battle_city();
    }
    s.ui_dirty = true;
}

pub(super) fn update_battle_city_camera(
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
) {
    camera.viewport = None;
    camera.clear_color = ClearColorConfig::Custom(TITLE_BG);
    ambient.color = Color::WHITE;
    ambient.brightness = 400.0;
    *projection = Projection::Perspective(PerspectiveProjection {
        fov: 0.58,
        near: 0.5,
        far: 120.0,
        ..default()
    });
    *transform = Transform::from_xyz(0.0, 10.0, 22.0).looking_at(Vec3::ZERO, Vec3::Y);
}

fn layout_scale(win_w: f32, win_h: f32) -> (f32, f32, f32) {
    let k = (win_w / BC_DESIGN_W).min(win_h / BC_DESIGN_H).max(0.42);
    let ox = (win_w - BC_DESIGN_W * k) * 0.5;
    let oy = (win_h - BC_DESIGN_H * k) * 0.5;
    (k, ox, oy)
}

fn dir_from_offset(dx: f32, dy: f32, dead: f32) -> Option<BcDir> {
    if dx.hypot(dy) < dead {
        return None;
    }
    if dx.abs() >= dy.abs() {
        Some(if dx > 0.0 { BcDir::Right } else { BcDir::Left })
    } else {
        Some(if dy > 0.0 { BcDir::Down } else { BcDir::Up })
    }
}

pub(super) fn battle_city_input(
    mut s: ResMut<Session>,
    mut inp: ResMut<BattleCityInputState>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if s.mode != GameMode::BattleCity || s.library_open {
        return;
    }

    let (win_w, win_h) = windows
        .single()
        .map(|w| (w.width(), w.height()))
        .unwrap_or((BC_DESIGN_W, BC_DESIGN_H));
    let sc = ui_scale.0.max(0.2);
    let (k, ox, oy) = layout_scale(win_w / sc, win_h / sc);
    let to_design = |pos: Vec2| ((pos.x / sc - ox) / k, (pos.y / sc - oy) / k);

    let screen = s.battle_city.screen;

    // Keyboard shortcuts
    if screen == BcScreen::Playing {
        if keys.just_pressed(KeyCode::KeyP) {
            apply_battle_city_action(&mut s, BattleCityAction::TogglePause);
            return;
        }
        if keys.just_pressed(KeyCode::KeyR) {
            apply_battle_city_action(&mut s, BattleCityAction::RestartStage);
            return;
        }
    }

    // Map Editor painting via mouse/touch on central 676×676 canvas
    if screen == BcScreen::Editor {
        let mut draw_pt: Option<(f32, f32)> = None;
        if let Some(t) = touches.iter().next() {
            draw_pt = Some(to_design(t.position()));
        } else if mouse.pressed(MouseButton::Left) {
            if let Ok(win) = windows.single() {
                if let Some(pos) = win.cursor_position() {
                    draw_pt = Some(to_design(pos));
                }
            }
        }
        if let Some((dx, dy)) = draw_pt {
            if dx >= BATTLE_X && dx < BATTLE_X + BATTLE_SZ && dy >= BATTLE_Y && dy < BATTLE_Y + BATTLE_SZ {
                let hc = (((dx - BATTLE_X) / BATTLE_SZ) * GRID_HALF as f32).floor().clamp(0.0, 25.0) as usize;
                let hr = (((dy - BATTLE_Y) / BATTLE_SZ) * GRID_HALF as f32).floor().clamp(0.0, 25.0) as usize;
                s.battle_city.paint_editor_half(hc, hr);
                inp.editor_drawing = true;
            }
        } else {
            inp.editor_drawing = false;
        }
        return;
    }

    // Active Playing Controls (Multi-Touch D-Pad/Joystick + Fire + Keyboard)
    let mut touch_dir: Option<BcDir> = None;
    let mut stick_off = Vec2::ZERO;
    let mut touch_fire = false;

    for t in touches.iter() {
        let id = t.id();
        let (dx, dy) = to_design(t.position());
        let dpad_dist = (dx - DPAD_CX).hypot(dy - DPAD_CY);
        let fire_dist = (dx - FIRE_CX).hypot(dy - FIRE_CY);

        if touches.just_pressed(id) {
            if inp.move_pointer.is_none() && dpad_dist <= DPAD_OUTER_R + 28.0 && dx < 434.0 {
                inp.move_pointer = Some(id);
            } else if inp.fire_pointer.is_none() && fire_dist <= FIRE_R + 24.0 && dx > 1134.0 {
                inp.fire_pointer = Some(id);
                inp.fire_edge = true;
            }
        }

        if inp.move_pointer == Some(id) {
            let v = Vec2::new(dx - DPAD_CX, dy - DPAD_CY);
            let clamped = if v.length() > 54.0 { v.normalize() * 54.0 } else { v };
            stick_off = clamped;
            touch_dir = dir_from_offset(v.x, v.y, 18.0);
        }
        if inp.fire_pointer == Some(id) {
            touch_fire = true;
        }
    }
    if inp.move_pointer.is_some_and(|id| touches.get_pressed(id).is_none()) {
        inp.move_pointer = None;
    }
    if inp.fire_pointer.is_some_and(|id| touches.get_pressed(id).is_none()) {
        inp.fire_pointer = None;
    }

    // Mouse fallback for desktop testing
    if touches.iter().next().is_none() && mouse.pressed(MouseButton::Left) {
        if let Ok(win) = windows.single() {
            if let Some(pos) = win.cursor_position() {
                let (dx, dy) = to_design(pos);
                if (dx - DPAD_CX).hypot(dy - DPAD_CY) <= DPAD_OUTER_R + 14.0 && dx < 434.0 {
                    let v = Vec2::new(dx - DPAD_CX, dy - DPAD_CY);
                    stick_off = if v.length() > 54.0 { v.normalize() * 54.0 } else { v };
                    touch_dir = dir_from_offset(v.x, v.y, 18.0);
                } else if (dx - FIRE_CX).hypot(dy - FIRE_CY) <= FIRE_R + 10.0 && dx > 1134.0 {
                    touch_fire = true;
                    if mouse.just_pressed(MouseButton::Left) {
                        inp.fire_edge = true;
                    }
                }
            }
        }
    }

    // Keyboard directional + fire
    let mut kb_dir = None;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        kb_dir = Some(BcDir::Up);
    } else if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        kb_dir = Some(BcDir::Down);
    } else if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        kb_dir = Some(BcDir::Left);
    } else if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        kb_dir = Some(BcDir::Right);
    }
    let kb_fire = keys.pressed(KeyCode::Space) || keys.pressed(KeyCode::KeyJ);
    if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyJ) {
        inp.fire_edge = true;
    }

    let final_dir = touch_dir.or(kb_dir);
    inp.move_dir = final_dir;
    inp.stick_offset = if touch_dir.is_some() {
        stick_off
    } else if let Some(kd) = kb_dir {
        let (vx, vy) = kd.vec();
        Vec2::new(vx * 36.0, vy * 36.0)
    } else {
        Vec2::ZERO
    };
    inp.fire_held = touch_fire || kb_fire;
    let fire_pressed = std::mem::take(&mut inp.fire_edge);

    s.battle_city.tick(
        time.delta_secs(),
        BcInput {
            move_dir: final_dir,
            fire_held: inp.fire_held,
            fire_pressed,
        },
    );

    if s.battle_city.save_dirty {
        s.battle_city.save_dirty = false;
        s.persist_battle_city();
    }
    if s.battle_city.ui_dirty {
        s.battle_city.ui_dirty = false;
        s.ui_dirty = true;
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub(super) fn sync_battle_city_canvas(
    s: Res<Session>,
    inp: Res<BattleCityInputState>,
    assets: Option<ResMut<BattleCityAssets>>,
    mut images: ResMut<Assets<Image>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    ui_scale: Res<UiScale>,
    mut hud_texts: ParamSet<(
        Query<&mut Text, With<BcScoreText>>,
        Query<&mut Text, With<BcLivesText>>,
        Query<&mut Text, With<BcTierText>>,
        Query<&mut Text, With<BcRemainText>>,
        Query<&mut Text, With<BcShieldText>>,
        Query<&mut Text, With<BcShovelText>>,
        Query<&mut Text, With<BcFreezeText>>,
    )>,
    mut q_buff_pills: ParamSet<(
        Query<&mut Node, With<BcShieldPill>>,
        Query<&mut Node, With<BcShovelPill>>,
        Query<&mut Node, With<BcJoyKnob>>,
    )>,
    mut q_stars: Query<(&BcStarImg, &mut ImageNode), Without<BcEnemySlot>>,
    mut q_slots: Query<(&BcEnemySlot, &mut ImageNode, &mut BackgroundColor), Without<BcStarImg>>,
    mut q_arms: Query<(&BcDpadArm, &mut BackgroundColor), (Without<BcEnemySlot>, Without<BcStarImg>)>,
) {
    if s.mode != GameMode::BattleCity || s.library_open {
        return;
    }
    let Some(mut assets) = assets else {
        return;
    };
    let g = &s.battle_city;

    // Update Title / StageSelect / Editor preview canvas
    if matches!(g.screen, BcScreen::Title | BcScreen::StageSelect | BcScreen::Editor) {
        let key = (g.screen, g.selected_stage, g.save.mode_90);
        if assets.preview_key != key || g.screen == BcScreen::Editor {
            assets.preview_key = key;
            if let Some(img) = images.get_mut(&assets.preview_canvas) {
                if let Some(data) = img.data.as_mut() {
                    if data.len() == BC_CW * BC_CH * 4 {
                        if g.screen == BcScreen::Editor {
                            battle_city_canvas::render_tiles_preview(data, &g.editor_tiles, g.anim_time, false);
                        } else {
                            let st = build_stage(g.selected_stage);
                            battle_city_canvas::render_tiles_preview(data, &st.tiles, g.anim_time, true);
                        }
                    }
                }
            }
        }
        return;
    }

    if g.screen != BcScreen::Playing {
        return;
    }

    // 1. Live 416×416 integer pixel-art battle frame
    if let Some(img) = images.get_mut(&assets.battle_canvas) {
        if let Some(data) = img.data.as_mut() {
            if data.len() == BC_CW * BC_CH * 4 {
                battle_city_canvas::render_battle_frame(data, g);
            }
        }
    }

    let (win_w, win_h) = windows
        .single()
        .map(|w| (w.width(), w.height()))
        .unwrap_or((BC_DESIGN_W, BC_DESIGN_H));
    let sc = ui_scale.0.max(0.2);
    let (k, _, _) = layout_scale(win_w / sc, win_h / sc);

    // 2. Live HUD texts
    for mut t in &mut hud_texts.p0() {
        t.0 = format!("{:05}", g.score);
    }
    for mut t in &mut hud_texts.p1() {
        t.0 = format!("× {}", g.lives);
    }
    for mut t in &mut hud_texts.p2() {
        t.0 = match g.player.tier {
            0 => "Lv1 单发".into(),
            1 => "Lv1 疾射".into(),
            2 => "Lv2 双连".into(),
            _ => "Lv3 破钢".into(),
        };
    }
    let rem = g.remaining_enemies();
    for mut t in &mut hud_texts.p3() {
        t.0 = format!("剩余敌军  {rem:02} / 20");
    }
    for mut t in &mut hud_texts.p4() {
        t.0 = if g.player.shield_timer > 0.0 {
            format!("护盾 {}s", g.player.shield_timer.ceil() as u32)
        } else {
            "护盾 --".into()
        };
    }
    for mut t in &mut hud_texts.p5() {
        t.0 = if g.shovel_timer > 0.0 {
            format!("钢化 {}s", g.shovel_timer.ceil() as u32)
        } else if g.freeze_timer > 0.0 {
            format!("定身 {}s", g.freeze_timer.ceil() as u32)
        } else {
            "钢化 --".into()
        };
    }
    for mut t in &mut hud_texts.p6() {
        t.0 = format!("{}s", g.freeze_timer.ceil() as u32);
    }

    for mut n in &mut q_buff_pills.p0() {
        n.display = Display::Flex;
    }
    for mut n in &mut q_buff_pills.p1() {
        n.display = Display::Flex;
    }
    for mut knob in &mut q_buff_pills.p2() {
        knob.left = Val::Px((DPAD_CX + inp.stick_offset.x - 42.0) * k);
        knob.top = Val::Px((DPAD_CY + inp.stick_offset.y - 42.0) * k);
    }

    // 3. Stars lit/dim
    for (tag, mut img) in &mut q_stars {
        img.image = if (g.player.tier as usize) > tag.0 {
            assets.star_lit.clone()
        } else {
            assets.star_dim.clone()
        };
    }

    // 4. 5×4 enemy reserve tank slots
    for (tag, mut img, mut bg) in &mut q_slots {
        if tag.0 < rem {
            img.color = Color::WHITE;
            bg.0 = Color::NONE;
        } else {
            img.color = Color::NONE;
            bg.0 = Color::srgba(0.11, 0.13, 0.16, 0.85);
        }
    }

    // 5. D-pad pressed arm highlight
    for (arm, mut bg) in &mut q_arms {
        bg.0 = if inp.move_dir == Some(arm.0) {
            Color::srgb(0.973, 0.706, 0.188)
        } else {
            Color::srgb(0.28, 0.305, 0.36)
        };
    }
}

// ---------------------------------------------------------------------------
// UI Helper Constructors
// ---------------------------------------------------------------------------
fn abs_node(x: f32, y: f32, w: f32, h: f32, k: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x * k),
        top: Val::Px(y * k),
        width: Val::Px(w * k),
        height: Val::Px(h * k),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn spawn_text(
    c: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    size: f32,
    color: Color,
    k: f32,
) {
    c.spawn((
        Text::new(text),
        TextFont {
            font: art.font.clone(),
            font_size: size * k,
            ..default()
        },
        TextColor(color),
    ));
}

#[allow(clippy::too_many_arguments)]
fn retro_btn(
    c: &mut ChildSpawnerCommands,
    art: &Art,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    bg: Color,
    border: Color,
    label: &str,
    font_sz: f32,
    text_col: Color,
    action: BattleCityAction,
    k: f32,
) {
    c.spawn((
        Button,
        Action::BattleCity(action),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x * k),
            top: Val::Px(y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            border: UiRect {
                left: Val::Px(2.0 * k),
                right: Val::Px(2.0 * k),
                top: Val::Px(2.0 * k),
                bottom: Val::Px(4.5 * k),
            },
            overflow: Overflow::clip(),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderRadius::all(Val::Px(radius * k)),
        BackgroundColor(bg),
        BorderColor(border),
    ))
    .with_children(|b| {
        b.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px((radius * 0.48).max(8.0) * k),
                right: Val::Px((radius * 0.48).max(8.0) * k),
                top: Val::Px(2.0 * k),
                height: Val::Px((h * 0.34).max(7.0) * k),
                ..default()
            },
            BorderRadius::all(Val::Px((radius * 0.65).max(4.0) * k)),
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.20)),
        ));
        spawn_text(b, art, label, font_sz, text_col, k);
    });
}

pub(super) fn battle_city_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    assets: Option<&BattleCityAssets>,
    win_w: f32,
    win_h: f32,
) {
    let (k, ox, oy) = layout_scale(win_w, win_h);
    let g = &s.battle_city;
    let root_bg = match g.screen {
        BcScreen::Playing => CONSOLE_BG,
        _ => TITLE_BG,
    };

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
            BackgroundColor(root_bg),
        ))
        .with_children(|root| {
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(ox),
                top: Val::Px(oy),
                width: Val::Px(BC_DESIGN_W * k),
                height: Val::Px(BC_DESIGN_H * k),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|stage| match g.screen {
                BcScreen::Title => spawn_title(stage, art, assets, g, k),
                BcScreen::StageSelect => spawn_stage_select(stage, art, assets, g, k),
                BcScreen::Editor => spawn_editor(stage, art, assets, g, k),
                BcScreen::Playing => spawn_battle(stage, art, assets, g, k),
                BcScreen::StageClear => spawn_stage_clear(stage, art, assets, g, k),
                BcScreen::GameOver => spawn_game_over(stage, art, assets, g, k),
            });
        });
}

// ---------------------------------------------------------------------------
// Screen 1: Title & Mode Select (1:1 design_tank_01_title.png)
// ---------------------------------------------------------------------------
fn spawn_title(
    stage: &mut ChildSpawnerCommands,
    art: &Art,
    assets: Option<&BattleCityAssets>,
    g: &BattleCityGame,
    k: f32,
) {
    // Top & bottom subtle steel arcade trim
    stage.spawn((abs_node(0.0, 0.0, BC_DESIGN_W, 10.0, k), BackgroundColor(Color::srgb(0.43, 0.45, 0.48))));
    stage.spawn((abs_node(0.0, BC_DESIGN_H - 10.0, BC_DESIGN_W, 10.0, k), BackgroundColor(Color::srgb(0.43, 0.45, 0.48))));

    retro_btn(
        stage, art, 26.0, 24.0, 152.0, 48.0, 14.0,
        Color::srgb(0.24, 0.27, 0.32), STEEL_HI,
        "< 返回游戏库", 19.0, Color::WHITE,
        BattleCityAction::BackToLibrary, k,
    );

    // Classic score strip
    stage.spawn(abs_node(410.0, 24.0, 220.0, 48.0, k))
        .with_children(|p| spawn_text(p, art, format!("I-  {:05}", g.score), 24.0, Color::srgb(0.95, 0.96, 0.98), k));
    stage.spawn(abs_node(740.0, 24.0, 240.0, 48.0, k))
        .with_children(|p| spawn_text(p, art, format!("HI-  {:05}", g.save.high_score), 24.0, GOLD_TEXT, k));
    stage.spawn(abs_node(1140.0, 24.0, 240.0, 48.0, k))
        .with_children(|p| spawn_text(p, art, format!("STAGE  01 - {TOTAL_STAGES}"), 22.0, Color::srgb(0.77, 0.81, 0.87), k));

    // Pixel-Brick Sculpted BATTLE CITY Logo!
    if let Some(a) = assets {
        stage.spawn((
            abs_node(180.0, 102.0, 580.0, 190.0, k),
            ImageNode::new(a.brick_logo.clone()),
        ));
    }
    stage.spawn(abs_node(170.0, 290.0, 600.0, 36.0, k))
        .with_children(|p| spawn_text(p, art, "经典坦克大战 · 1990 复刻版", 25.0, GOLD_TEXT, k));

    // 4 interactive mode rows with golden pixel tank cursor on selected row
    let items = [
        "经典闯关（1-35 关）",
        "90 加强版（手枪满级 + 渡河小船）",
        "自由选关（STAGE 01 - 35）",
        "自建战场（地图编辑器）",
    ];
    for (i, label) in items.iter().enumerate() {
        let active = g.menu_cursor == i;
        let y = 350.0 + i as f32 * 68.0;
        stage.spawn((
            Button,
            Action::BattleCity(BattleCityAction::SelectMenu(i)),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(152.0 * k),
                top: Val::Px(y * k),
                width: Val::Px(636.0 * k),
                height: Val::Px(50.0 * k),
                border: UiRect::all(Val::Px((if active { 3.0 } else { 2.0 }) * k)),
                align_items: AlignItems::Center,
                padding: UiRect::left(Val::Px(22.0 * k)),
                column_gap: Val::Px(14.0 * k),
                ..default()
            },
            BorderRadius::all(Val::Px(13.0 * k)),
            BackgroundColor(if active { Color::srgb(0.28, 0.20, 0.08) } else { Color::srgba(0.125, 0.133, 0.165, 0.86) }),
            BorderColor(if active { Color::srgb(0.97, 0.78, 0.26) } else { Color::srgba(0.35, 0.37, 0.42, 0.80) }),
        )).with_children(|row| {
            if active {
                if let Some(a) = assets {
                    row.spawn((
                        Node { width: Val::Px(38.0 * k), height: Val::Px(38.0 * k), ..default() },
                        ImageNode::new(a.player_cursor.clone()),
                    ));
                }
            } else {
                row.spawn(Node { width: Val::Px(38.0 * k), height: Val::Px(1.0), ..default() });
            }
            spawn_text(row, art, *label, if active { 23.0 } else { 21.0 }, if active { Color::srgb(1.0, 0.95, 0.66) } else { Color::srgb(0.81, 0.84, 0.89) }, k);
        });
    }

    // Right steel-bezel STAGE 01 live preview
    let bx = 930.0;
    let by = 122.0;
    let bs = 468.0;
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((bx - 22.0) * k),
            top: Val::Px((by - 22.0) * k),
            width: Val::Px((bs + 44.0) * k),
            height: Val::Px((bs + 44.0) * k),
            border: UiRect::all(Val::Px(4.0 * k)),
            ..default()
        },
        BorderRadius::all(Val::Px(18.0 * k)),
        BackgroundColor(STEEL_FRAME),
        BorderColor(STEEL_HI),
    ));
    if let Some(a) = assets {
        stage.spawn((
            abs_node(bx, by, bs, bs, k),
            ImageNode::new(a.preview_canvas.clone()),
            ZIndex(4),
        ));
    }
    // Top-bezel STAGE 01 预览 badge cleanly clearing the arena tanks
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((bx + bs * 0.5 - 88.0) * k),
            top: Val::Px((by - 36.0) * k),
            width: Val::Px(176.0 * k),
            height: Val::Px(34.0 * k),
            border: UiRect::all(Val::Px(2.0 * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderRadius::all(Val::Px(12.0 * k)),
        BackgroundColor(Color::srgb(0.18, 0.20, 0.24)),
        BorderColor(GOLD_TEXT),
        ZIndex(8),
    )).with_children(|t| spawn_text(t, art, "STAGE 01 预览", 16.0, GOLD_TEXT, k));

    // Glossy orange START button
    retro_btn(
        stage, art, 986.0, 622.0, 356.0, 62.0, 22.0,
        Color::srgb(0.94, 0.51, 0.12), Color::srgb(1.0, 0.94, 0.75),
        "开始战斗", 28.0, Color::WHITE,
        BattleCityAction::StartSelectedMode, k,
    );

    stage.spawn(abs_node(170.0, 654.0, 600.0, 28.0, k))
        .with_children(|p| spawn_text(p, art, "FC 1985 / 1990 CLASSIC ARCADE REMAKE · 触控 / 键盘双支持", 15.0, Color::srgb(0.49, 0.52, 0.58), k));
}

// ---------------------------------------------------------------------------
// Screen 2: Core Battle — Option A Symmetric Dual-Wing Handheld (1:1 design_tank_v2_optA_battle.png)
// ---------------------------------------------------------------------------
fn spawn_battle(
    stage: &mut ChildSpawnerCommands,
    art: &Art,
    assets: Option<&BattleCityAssets>,
    g: &BattleCityGame,
    k: f32,
) {
    // Center brushed-steel arcade frame + 676×676 pixel battlefield
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(434.0 * k),
            top: Val::Px(0.0),
            width: Val::Px(700.0 * k),
            height: Val::Px(BC_DESIGN_H * k),
            border: UiRect::horizontal(Val::Px(3.0 * k)),
            ..default()
        },
        BackgroundColor(STEEL_FRAME),
        BorderColor(STEEL_HI),
    ));
    stage.spawn((
        abs_node(BATTLE_X - 2.0, BATTLE_Y - 2.0, BATTLE_SZ + 4.0, BATTLE_SZ + 4.0, k),
        BackgroundColor(Color::srgb(0.16, 0.18, 0.21)),
    ));
    if let Some(a) = assets {
        stage.spawn((
            abs_node(BATTLE_X, BATTLE_Y, BATTLE_SZ, BATTLE_SZ, k),
            ImageNode::new(a.battle_canvas.clone()),
            ZIndex(5),
        ));
    }

    // ---------------- LEFT WING (Top Buttons + 1P Card + Buff Pills + Big D-Pad / Joystick) ----------------
    retro_btn(
        stage, art, 24.0, 20.0, 120.0, 48.0, 14.0,
        Color::srgb(0.22, 0.24, 0.29), PANEL_EDGE,
        "< 返回", 19.0, Color::WHITE,
        BattleCityAction::BackToTitle, k,
    );
    retro_btn(
        stage, art, 158.0, 20.0, 118.0, 48.0, 14.0,
        if g.paused { AMBER_BTN } else { Color::srgb(0.22, 0.24, 0.29) },
        if g.paused { Color::WHITE } else { PANEL_EDGE },
        if g.paused { "继续" } else { "暂停" }, 19.0, Color::WHITE,
        BattleCityAction::TogglePause, k,
    );
    retro_btn(
        stage, art, 290.0, 20.0, 120.0, 48.0, 14.0,
        Color::srgb(0.22, 0.24, 0.29), PANEL_EDGE,
        "重来", 19.0, Color::WHITE,
        BattleCityAction::RestartStage, k,
    );

    // Sleek 1P & Stage Card (x=24..410, y=86..226, aligns cleanly with right card!)
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(24.0 * k),
            top: Val::Px(86.0 * k),
            width: Val::Px(386.0 * k),
            height: Val::Px(140.0 * k),
            border: UiRect::all(Val::Px(2.0 * k)),
            ..default()
        },
        BorderRadius::all(Val::Px(16.0 * k)),
        BackgroundColor(PANEL_BG),
        BorderColor(PANEL_EDGE),
    )).with_children(|card| {
        if let Some(a) = assets {
            card.spawn((abs_node(20.0, 22.0, 34.0, 34.0, k), ImageNode::new(a.flag.clone())));
        }
        card.spawn(abs_node(58.0, 20.0, 140.0, 38.0, k))
            .with_children(|p| spawn_text(p, art, format!("STAGE {:02}", g.stage_number_display()), 22.0, Color::WHITE, k));
        card.spawn((abs_node(202.0, 18.0, 2.0, 44.0, k), BackgroundColor(Color::srgba(0.55, 0.60, 0.68, 0.55))));
        card.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(220.0 * k), top: Val::Px(16.0 * k), ..default() })
            .with_children(|p| spawn_text(p, art, "SCORE", 13.0, Color::srgb(0.65, 0.70, 0.77), k));
        card.spawn((
            BcScoreText,
            Node { position_type: PositionType::Absolute, left: Val::Px(220.0 * k), top: Val::Px(34.0 * k), ..default() },
            Text::new(format!("{:05}", g.score)),
            TextFont { font: art.font.clone(), font_size: 25.0 * k, ..default() },
            TextColor(GOLD_TEXT),
        ));
        // Inner horizontal divider
        card.spawn((abs_node(18.0, 72.0, 350.0, 2.0, k), BackgroundColor(Color::srgba(0.45, 0.50, 0.58, 0.55))));

        // Row 2: 1P golden tank lives + 3 Star icons + Tier label
        if let Some(a) = assets {
            card.spawn((abs_node(20.0, 91.0, 30.0, 30.0, k), ImageNode::new(a.player_tank.clone())));
        }
        card.spawn((
            BcLivesText,
            Node { position_type: PositionType::Absolute, left: Val::Px(60.0 * k), top: Val::Px(90.0 * k), ..default() },
            Text::new(format!("× {}", g.lives)),
            TextFont { font: art.font.clone(), font_size: 24.0 * k, ..default() },
            TextColor(Color::srgb(1.0, 0.94, 0.66)),
        ));
        if let Some(a) = assets {
            for si in 0..3 {
                card.spawn((
                    BcStarImg(si),
                    abs_node(192.0 + si as f32 * 28.0, 94.0, 24.0, 24.0, k),
                    ImageNode::new(if (g.player.tier as usize) > si { a.star_lit.clone() } else { a.star_dim.clone() }),
                ));
            }
        }
        card.spawn((
            BcTierText,
            Node { position_type: PositionType::Absolute, left: Val::Px(284.0 * k), top: Val::Px(95.0 * k), ..default() },
            Text::new("Lv1 单发"),
            TextFont { font: art.font.clone(), font_size: 16.0 * k, ..default() },
            TextColor(GOLD_TEXT),
        ));
    });

    // Active Buff Pills tucked neatly under 1P card (y=240..282)
    stage.spawn((
        BcShieldPill,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(24.0 * k),
            top: Val::Px(240.0 * k),
            width: Val::Px(184.0 * k),
            height: Val::Px(42.0 * k),
            border: UiRect::all(Val::Px(2.0 * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(8.0 * k),
            ..default()
        },
        BorderRadius::all(Val::Px(14.0 * k)),
        BackgroundColor(Color::srgb(0.12, 0.45, 0.72)),
        BorderColor(Color::srgb(0.75, 0.91, 1.0)),
    )).with_children(|p| {
        if let Some(a) = assets {
            p.spawn((Node { width: Val::Px(22.0 * k), height: Val::Px(22.0 * k), ..default() }, ImageNode::new(a.shield.clone())));
        }
        p.spawn((
            BcShieldText,
            Text::new("护盾 --"),
            TextFont { font: art.font.clone(), font_size: 17.0 * k, ..default() },
            TextColor(Color::WHITE),
        ));
    });

    stage.spawn((
        BcShovelPill,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(222.0 * k),
            top: Val::Px(240.0 * k),
            width: Val::Px(188.0 * k),
            height: Val::Px(42.0 * k),
            border: UiRect::all(Val::Px(2.0 * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(8.0 * k),
            ..default()
        },
        BorderRadius::all(Val::Px(14.0 * k)),
        BackgroundColor(Color::srgb(0.18, 0.50, 0.25)),
        BorderColor(Color::srgb(0.77, 0.97, 0.80)),
    )).with_children(|p| {
        if let Some(a) = assets {
            p.spawn((Node { width: Val::Px(22.0 * k), height: Val::Px(22.0 * k), ..default() }, ImageNode::new(a.shovel.clone())));
        }
        p.spawn((
            BcShovelText,
            Text::new("钢化 --"),
            TextFont { font: art.font.clone(), font_size: 17.0 * k, ..default() },
            TextColor(Color::WHITE),
        ));
    });

    // Lower-Left Spacious Thumb Control Cradle
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((DPAD_CX - DPAD_OUTER_R) * k),
            top: Val::Px((DPAD_CY - DPAD_OUTER_R) * k),
            width: Val::Px((DPAD_OUTER_R * 2.0) * k),
            height: Val::Px((DPAD_OUTER_R * 2.0) * k),
            border: UiRect::all(Val::Px(3.0 * k)),
            ..default()
        },
        BorderRadius::all(Val::Px(DPAD_OUTER_R * k)),
        BackgroundColor(Color::srgb(0.078, 0.090, 0.114)),
        BorderColor(Color::srgb(0.29, 0.32, 0.38)),
    ));

    if g.save.control_joystick {
        // Floating Thumbstick knob inside cradle
        stage.spawn((
            BcJoyKnob,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px((DPAD_CX - 42.0) * k),
                top: Val::Px((DPAD_CY - 42.0) * k),
                width: Val::Px(84.0 * k),
                height: Val::Px(84.0 * k),
                border: UiRect::all(Val::Px(3.0 * k)),
                ..default()
            },
            BorderRadius::all(Val::Px(42.0 * k)),
            BackgroundColor(AMBER_BTN),
            BorderColor(Color::srgb(1.0, 0.94, 0.72)),
            ZIndex(10),
        ));
    } else {
        // Concave 4-way D-Pad arms with live amber highlight
        let arms = [
            (BcDir::Up, DPAD_CX - 40.0, DPAD_CY - 120.0, 80.0, 88.0),
            (BcDir::Down, DPAD_CX - 40.0, DPAD_CY + 32.0, 80.0, 88.0),
            (BcDir::Left, DPAD_CX - 120.0, DPAD_CY - 40.0, 88.0, 80.0),
            (BcDir::Right, DPAD_CX + 32.0, DPAD_CY - 40.0, 88.0, 80.0),
        ];
        for (dir, ax, ay, aw, ah) in arms {
            stage.spawn((
                BcDpadArm(dir),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(ax * k),
                    top: Val::Px(ay * k),
                    width: Val::Px(aw * k),
                    height: Val::Px(ah * k),
                    border: UiRect::all(Val::Px(2.5 * k)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderRadius::all(Val::Px(14.0 * k)),
                BackgroundColor(Color::srgb(0.28, 0.305, 0.36)),
                BorderColor(Color::srgb(0.50, 0.54, 0.60)),
                ZIndex(8),
            )).with_children(|p| {
                let arrow = match dir {
                    BcDir::Up => "▲",
                    BcDir::Down => "▼",
                    BcDir::Left => "◀",
                    BcDir::Right => "▶",
                };
                spawn_text(p, art, arrow, 26.0, Color::srgb(0.88, 0.91, 0.96), k);
            });
        }
        // Center pivot disc
        stage.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px((DPAD_CX - 34.0) * k),
                top: Val::Px((DPAD_CY - 34.0) * k),
                width: Val::Px(68.0 * k),
                height: Val::Px(68.0 * k),
                border: UiRect::all(Val::Px(2.0 * k)),
                ..default()
            },
            BorderRadius::all(Val::Px(34.0 * k)),
            BackgroundColor(Color::srgb(0.18, 0.20, 0.24)),
            BorderColor(Color::srgb(0.40, 0.44, 0.50)),
            ZIndex(10),
        ));
    }

    // Bottom mode segmented toggle: 十字键 | 摇杆
    stage.spawn((
        Button,
        Action::BattleCity(BattleCityAction::ToggleControlMode),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(125.0 * k),
            top: Val::Px(658.0 * k),
            width: Val::Px(184.0 * k),
            height: Val::Px(38.0 * k),
            border: UiRect::all(Val::Px(2.0 * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceEvenly,
            padding: UiRect::all(Val::Px(3.0 * k)),
            ..default()
        },
        BorderRadius::all(Val::Px(19.0 * k)),
        BackgroundColor(Color::srgb(0.08, 0.09, 0.12)),
        BorderColor(Color::srgb(0.35, 0.38, 0.44)),
    )).with_children(|seg| {
        seg.spawn((
            Node {
                width: Val::Px(86.0 * k),
                height: Val::Px(28.0 * k),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BorderRadius::all(Val::Px(14.0 * k)),
            BackgroundColor(if !g.save.control_joystick { AMBER_BTN } else { Color::NONE }),
        )).with_children(|p| spawn_text(p, art, "十字键", 15.0, if !g.save.control_joystick { Color::srgb(0.20, 0.10, 0.02) } else { Color::srgb(0.73, 0.77, 0.83) }, k));
        seg.spawn((
            Node {
                width: Val::Px(86.0 * k),
                height: Val::Px(28.0 * k),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BorderRadius::all(Val::Px(14.0 * k)),
            BackgroundColor(if g.save.control_joystick { AMBER_BTN } else { Color::NONE }),
        )).with_children(|p| spawn_text(p, art, "摇杆", 15.0, if g.save.control_joystick { Color::srgb(0.20, 0.10, 0.02) } else { Color::srgb(0.73, 0.77, 0.83) }, k));
    });

    // ---------------- RIGHT WING (Enemy 5×4 Panel + Sound + Arcade Fire Arc) ----------------
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(1158.0 * k),
            top: Val::Px(20.0 * k),
            width: Val::Px(386.0 * k),
            height: Val::Px(206.0 * k),
            border: UiRect::all(Val::Px(2.0 * k)),
            ..default()
        },
        BorderRadius::all(Val::Px(16.0 * k)),
        BackgroundColor(PANEL_BG),
        BorderColor(PANEL_EDGE),
    )).with_children(|ep| {
        ep.spawn((
            BcRemainText,
            Node { position_type: PositionType::Absolute, left: Val::Px(22.0 * k), top: Val::Px(16.0 * k), ..default() },
            Text::new(format!("剩余敌军  {:02} / 20", g.remaining_enemies())),
            TextFont { font: art.font.clone(), font_size: 18.0 * k, ..default() },
            TextColor(Color::WHITE),
        ));
        ep.spawn((
            Button,
            Action::BattleCity(BattleCityAction::ToggleSound),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(284.0 * k),
                top: Val::Px(10.0 * k),
                width: Val::Px(84.0 * k),
                height: Val::Px(32.0 * k),
                border: UiRect::all(Val::Px(2.0 * k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(5.0 * k),
                ..default()
            },
            BorderRadius::all(Val::Px(10.0 * k)),
            BackgroundColor(Color::srgb(0.23, 0.25, 0.31)),
            BorderColor(PANEL_EDGE),
        )).with_children(|sp| {
            if let Some(a) = assets {
                sp.spawn((
                    Node { width: Val::Px(18.0 * k), height: Val::Px(18.0 * k), ..default() },
                    ImageNode::new(if g.save.sound_on { a.speaker_on.clone() } else { a.speaker_off.clone() }),
                ));
            }
            spawn_text(sp, art, "音效", 14.0, Color::WHITE, k);
        });

        // 5 cols × 4 rows = 20 Enemy Reserve Mini Tank Icons
        let rem = g.remaining_enemies();
        for i in 0..20 {
            let rr = i / 5;
            let cc = i % 5;
            ep.spawn((
                BcEnemySlot(i),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px((42.0 + cc as f32 * 64.0) * k),
                    top: Val::Px((56.0 + rr as f32 * 36.0) * k),
                    width: Val::Px(30.0 * k),
                    height: Val::Px(30.0 * k),
                    ..default()
                },
                BorderRadius::all(Val::Px(5.0 * k)),
                BackgroundColor(if i < rem { Color::NONE } else { Color::srgba(0.11, 0.13, 0.16, 0.85) }),
                ImageNode {
                    image: assets.map(|a| a.enemy_mini.clone()).unwrap_or_default(),
                    color: if i < rem { Color::WHITE } else { Color::NONE },
                    ..default()
                },
            ));
        }
    });

    // Lower-Right Recessed Cradles + AUTO & Oversized Crimson FIRE
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((1248.0 - 60.0) * k),
            top: Val::Px((586.0 - 60.0) * k),
            width: Val::Px(120.0 * k),
            height: Val::Px(120.0 * k),
            border: UiRect::all(Val::Px(3.0 * k)),
            ..default()
        },
        BorderRadius::all(Val::Px(60.0 * k)),
        BackgroundColor(Color::srgb(0.08, 0.09, 0.12)),
        BorderColor(Color::srgb(0.41, 0.33, 0.19)),
    ));
    stage.spawn((
        Button,
        Action::BattleCity(BattleCityAction::ToggleAutoFire),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((1248.0 - 50.0) * k),
            top: Val::Px((586.0 - 50.0) * k),
            width: Val::Px(100.0 * k),
            height: Val::Px(100.0 * k),
            border: UiRect::all(Val::Px(4.0 * k)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderRadius::all(Val::Px(50.0 * k)),
        BackgroundColor(if g.save.auto_fire { AMBER_BTN } else { Color::srgb(0.28, 0.24, 0.18) }),
        BorderColor(if g.save.auto_fire { Color::srgb(1.0, 0.94, 0.74) } else { Color::srgb(0.56, 0.48, 0.32) }),
        ZIndex(8),
    )).with_children(|ab| {
        spawn_text(ab, art, "连发", 21.0, Color::WHITE, k);
        spawn_text(ab, art, "AUTO", 13.0, Color::srgb(1.0, 0.96, 0.80), k);
    });

    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((FIRE_CX - FIRE_R) * k),
            top: Val::Px((FIRE_CY - FIRE_R) * k),
            width: Val::Px((FIRE_R * 2.0) * k),
            height: Val::Px((FIRE_R * 2.0) * k),
            border: UiRect::all(Val::Px(3.0 * k)),
            ..default()
        },
        BorderRadius::all(Val::Px(FIRE_R * k)),
        BackgroundColor(Color::srgb(0.08, 0.09, 0.12)),
        BorderColor(Color::srgb(0.35, 0.25, 0.25)),
    ));
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((FIRE_CX - 86.0) * k),
            top: Val::Px((FIRE_CY - 86.0) * k),
            width: Val::Px(172.0 * k),
            height: Val::Px(172.0 * k),
            border: UiRect::all(Val::Px(5.0 * k)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BorderRadius::all(Val::Px(86.0 * k)),
        BackgroundColor(RED_FIRE),
        BorderColor(Color::srgb(1.0, 0.89, 0.86)),
        ZIndex(8),
    )).with_children(|fb| {
        spawn_text(fb, art, "开火", 34.0, Color::WHITE, k);
        spawn_text(fb, art, "FIRE", 19.0, Color::srgb(1.0, 0.88, 0.84), k);
    });

    // Hidden placeholder for freeze timer query
    stage.spawn((
        BcFreezeText,
        Node { display: Display::None, ..default() },
        Text::new(""),
    ));

    // Pause Modal
    if g.paused {
        stage.spawn((
            abs_node(0.0, 0.0, BC_DESIGN_W, BC_DESIGN_H, k),
            BackgroundColor(Color::srgba(0.04, 0.05, 0.08, 0.72)),
            ZIndex(300),
        )).with_children(|scrim| {
            scrim.spawn((
                Node {
                    width: Val::Px(380.0 * k),
                    height: Val::Px(300.0 * k),
                    border: UiRect::all(Val::Px(4.0 * k)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceEvenly,
                    ..default()
                },
                BorderRadius::all(Val::Px(22.0 * k)),
                BackgroundColor(PANEL_BG),
                BorderColor(GOLD_TEXT),
            )).with_children(|m| {
                spawn_text(m, art, "游戏暂停", 30.0, GOLD_TEXT, k);
                for (lbl, bg, act) in [
                    ("继续战斗", GREEN_CTA, BattleCityAction::TogglePause),
                    ("重玩本关", AMBER_BTN, BattleCityAction::RestartStage),
                    ("返回标题", Color::srgb(0.32, 0.35, 0.41), BattleCityAction::BackToTitle),
                ] {
                    m.spawn((
                        Button,
                        Action::BattleCity(act),
                        Node {
                            width: Val::Px(240.0 * k),
                            height: Val::Px(50.0 * k),
                            border: UiRect::all(Val::Px(2.0 * k)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BorderRadius::all(Val::Px(14.0 * k)),
                        BackgroundColor(bg),
                        BorderColor(Color::WHITE),
                    )).with_children(|b| spawn_text(b, art, lbl, 21.0, Color::WHITE, k));
                }
            });
        });
    }
}

// ---------------------------------------------------------------------------
// Screen 3: Authentic FC Kill-Tally Stage Clear (1:1 design_tank_03_stage_clear.png)
// ---------------------------------------------------------------------------
fn spawn_stage_clear(
    stage: &mut ChildSpawnerCommands,
    art: &Art,
    assets: Option<&BattleCityAssets>,
    g: &BattleCityGame,
    k: f32,
) {
    stage.spawn((abs_node(0.0, 0.0, BC_DESIGN_W, 10.0, k), BackgroundColor(Color::srgb(0.43, 0.45, 0.48))));
    stage.spawn((abs_node(0.0, BC_DESIGN_H - 10.0, BC_DESIGN_W, 10.0, k), BackgroundColor(Color::srgb(0.43, 0.45, 0.48))));

    retro_btn(
        stage, art, 26.0, 24.0, 152.0, 48.0, 14.0,
        Color::srgb(0.24, 0.27, 0.32), STEEL_HI,
        "< 返回标题", 19.0, Color::WHITE,
        BattleCityAction::BackToTitle, k,
    );

    stage.spawn(abs_node(390.0, 38.0, 200.0, 44.0, k))
        .with_children(|p| spawn_text(p, art, "HI-SCORE", 28.0, Color::srgb(0.93, 0.36, 0.19), k));
    stage.spawn(abs_node(590.0, 38.0, 180.0, 44.0, k))
        .with_children(|p| spawn_text(p, art, format!("{:05}", g.save.high_score), 30.0, GOLD_TEXT, k));
    stage.spawn(abs_node(960.0, 38.0, 240.0, 44.0, k))
        .with_children(|p| spawn_text(p, art, format!("STAGE   {:02}", g.stage_number_display()), 32.0, Color::WHITE, k));

    stage.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(410.0 * k), top: Val::Px(118.0 * k), ..default() })
        .with_children(|p| spawn_text(p, art, "I-PLAYER", 28.0, Color::srgb(0.93, 0.36, 0.19), k));
    stage.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(410.0 * k), top: Val::Px(156.0 * k), ..default() })
        .with_children(|p| spawn_text(p, art, format!("{:05}", g.score), 32.0, GOLD_TEXT, k));

    // Eagle Intact Bonus badge
    if g.eagle_bonus > 0 {
        stage.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(896.0 * k),
                top: Val::Px(122.0 * k),
                width: Val::Px(318.0 * k),
                height: Val::Px(54.0 * k),
                border: UiRect::all(Val::Px(3.0 * k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(10.0 * k),
                ..default()
            },
            BorderRadius::all(Val::Px(27.0 * k)),
            BackgroundColor(GREEN_CTA),
            BorderColor(Color::srgb(0.85, 1.0, 0.88)),
        )).with_children(|b| {
            if let Some(a) = assets {
                b.spawn((Node { width: Val::Px(36.0 * k), height: Val::Px(36.0 * k), ..default() }, ImageNode::new(a.eagle.clone())));
            }
            spawn_text(b, art, format!("老鹰完好奖励 +{}", g.eagle_bonus), 20.0, Color::WHITE, k);
        });
    }

    // 4 Enemy Kill Tally Rows
    for (i, kind) in BcEnemyKind::ALL.iter().enumerate() {
        let cnt = g.kills_by_kind[kind.index()];
        let pts = cnt * kind.score();
        let ry = 224.0 + i as f32 * 74.0;
        stage.spawn(abs_node(410.0, ry, 180.0, 48.0, k))
            .with_children(|p| spawn_text(p, art, format!("{pts:4}  PTS"), 26.0, Color::WHITE, k));
        stage.spawn(abs_node(630.0, ry, 72.0, 48.0, k))
            .with_children(|p| spawn_text(p, art, format!("{cnt:2}"), 28.0, GOLD_TEXT, k));
        stage.spawn(abs_node(718.0, ry, 44.0, 48.0, k))
            .with_children(|p| spawn_text(p, art, "←", 26.0, Color::WHITE, k));
        if let Some(a) = assets {
            stage.spawn((
                abs_node(784.0, ry, 48.0, 48.0, k),
                ImageNode::new(a.enemy_icons[kind.index()].clone()),
            ));
        }
        stage.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(862.0 * k), top: Val::Px((ry + 10.0) * k), ..default() })
            .with_children(|p| spawn_text(p, art, kind.label(), 22.0, Color::srgb(0.78, 0.82, 0.87), k));
    }

    // Crisp divider + TOTAL
    stage.spawn((abs_node(448.0, 534.0, 672.0, 4.0, k), BackgroundColor(Color::WHITE)));
    stage.spawn(abs_node(450.0, 548.0, 140.0, 42.0, k))
        .with_children(|p| spawn_text(p, art, "TOTAL", 28.0, Color::WHITE, k));
    stage.spawn(abs_node(630.0, 548.0, 72.0, 42.0, k))
        .with_children(|p| spawn_text(p, art, format!("{}", g.total_stage_kills()), 30.0, GOLD_TEXT, k));
    stage.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(862.0 * k), top: Val::Px(554.0 * k), ..default() })
        .with_children(|p| spawn_text(p, art, "全部击退 · 完美防守!", 22.0, Color::srgb(0.49, 0.95, 0.58), k));

    // Bottom 3 buttons
    retro_btn(
        stage, art, 356.0, 616.0, 184.0, 64.0, 22.0,
        Color::srgb(0.28, 0.30, 0.35), Color::srgb(0.75, 0.78, 0.82),
        "选关", 24.0, Color::WHITE,
        BattleCityAction::OpenStageSelect, k,
    );
    retro_btn(
        stage, art, 568.0, 616.0, 212.0, 64.0, 22.0,
        AMBER_BTN, Color::srgb(1.0, 0.96, 0.80),
        "重玩本关", 24.0, Color::WHITE,
        BattleCityAction::RestartStage, k,
    );
    let next_num = (g.stage_idx + 2).min(TOTAL_STAGES);
    retro_btn(
        stage, art, 808.0, 616.0, 404.0, 64.0, 22.0,
        GREEN_CTA, Color::srgb(0.88, 1.0, 0.90),
        &format!("下一关 · STAGE {next_num:02} >"), 24.0, Color::WHITE,
        BattleCityAction::NextStage, k,
    );
}

// ---------------------------------------------------------------------------
// Screen 4: 35-Stage Selector & Custom 26×26 Map Editor & Game Over
// ---------------------------------------------------------------------------
fn spawn_stage_select(
    stage: &mut ChildSpawnerCommands,
    art: &Art,
    assets: Option<&BattleCityAssets>,
    g: &BattleCityGame,
    k: f32,
) {
    retro_btn(
        stage, art, 28.0, 22.0, 156.0, 48.0, 14.0,
        Color::srgb(0.24, 0.27, 0.32), STEEL_HI,
        "< 返回标题", 19.0, Color::WHITE,
        BattleCityAction::BackToTitle, k,
    );
    stage.spawn(abs_node(220.0, 22.0, 560.0, 48.0, k))
        .with_children(|p| spawn_text(p, art, "自由选关 · STAGE 01 - 35", 28.0, GOLD_TEXT, k));

    // 7 cols × 5 rows = 35 stages
    for i in 0..TOTAL_STAGES {
        let rr = i / 7;
        let cc = i % 7;
        let active = g.selected_stage == i;
        stage.spawn((
            Button,
            Action::BattleCity(BattleCityAction::PickStage(i)),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px((60.0 + cc as f32 * 116.0) * k),
                top: Val::Px((128.0 + rr as f32 * 102.0) * k),
                width: Val::Px(100.0 * k),
                height: Val::Px(82.0 * k),
                border: UiRect::all(Val::Px((if active { 4.0 } else { 2.0 }) * k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BorderRadius::all(Val::Px(14.0 * k)),
            BackgroundColor(if active { AMBER_BTN } else { PANEL_BG }),
            BorderColor(if active { Color::WHITE } else { PANEL_EDGE }),
        )).with_children(|b| {
            spawn_text(b, art, format!("{:02}", i + 1), 28.0, if active { Color::WHITE } else { Color::srgb(0.86, 0.90, 0.96) }, k);
        });
    }

    // Right preview + start CTA
    if let Some(a) = assets {
        stage.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(966.0 * k),
                top: Val::Px(112.0 * k),
                width: Val::Px(492.0 * k),
                height: Val::Px(492.0 * k),
                border: UiRect::all(Val::Px(4.0 * k)),
                ..default()
            },
            BackgroundColor(STEEL_FRAME),
            BorderColor(STEEL_HI),
        )).with_children(|f| {
            f.spawn((abs_node(8.0, 8.0, 468.0, 468.0, k), ImageNode::new(a.preview_canvas.clone())));
        });
    }
    retro_btn(
        stage, art, 1020.0, 626.0, 384.0, 62.0, 22.0,
        GREEN_CTA, Color::WHITE,
        &format!("进入 STAGE {:02}", g.selected_stage + 1), 26.0, Color::WHITE,
        BattleCityAction::StartPickedStage, k,
    );
}

fn spawn_editor(
    stage: &mut ChildSpawnerCommands,
    art: &Art,
    assets: Option<&BattleCityAssets>,
    g: &BattleCityGame,
    k: f32,
) {
    // Center interactive 676×676 pixel map canvas
    stage.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(434.0 * k),
            top: Val::Px(0.0),
            width: Val::Px(700.0 * k),
            height: Val::Px(BC_DESIGN_H * k),
            border: UiRect::horizontal(Val::Px(3.0 * k)),
            ..default()
        },
        BackgroundColor(STEEL_FRAME),
        BorderColor(STEEL_HI),
    ));
    if let Some(a) = assets {
        stage.spawn((
            abs_node(BATTLE_X, BATTLE_Y, BATTLE_SZ, BATTLE_SZ, k),
            ImageNode::new(a.preview_canvas.clone()),
            ZIndex(5),
        ));
    }

    // Left brush palette
    retro_btn(
        stage, art, 24.0, 24.0, 176.0, 48.0, 14.0,
        Color::srgb(0.24, 0.27, 0.32), STEEL_HI,
        "< 返回标题", 19.0, Color::WHITE,
        BattleCityAction::BackToTitle, k,
    );
    stage.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(32.0 * k), top: Val::Px(96.0 * k), ..default() })
        .with_children(|p| spawn_text(p, art, "自建战场 · 选择画笔", 21.0, GOLD_TEXT, k));

    for (i, brush) in BcEditorBrush::ALL.iter().enumerate() {
        let rr = i / 2;
        let cc = i % 2;
        let active = g.editor_brush == *brush;
        stage.spawn((
            Button,
            Action::BattleCity(BattleCityAction::EditorBrush(*brush)),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px((32.0 + cc as f32 * 188.0) * k),
                top: Val::Px((148.0 + rr as f32 * 96.0) * k),
                width: Val::Px(172.0 * k),
                height: Val::Px(78.0 * k),
                border: UiRect::all(Val::Px((if active { 4.0 } else { 2.0 }) * k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(12.0 * k),
                ..default()
            },
            BorderRadius::all(Val::Px(14.0 * k)),
            BackgroundColor(if active { Color::srgb(0.28, 0.22, 0.10) } else { PANEL_BG }),
            BorderColor(if active { GOLD_TEXT } else { PANEL_EDGE }),
        )).with_children(|b| {
            if let Some(a) = assets {
                b.spawn((Node { width: Val::Px(42.0 * k), height: Val::Px(42.0 * k), ..default() }, ImageNode::new(a.swatches[i].clone())));
            }
            spawn_text(b, art, brush.label(), 21.0, Color::WHITE, k);
        });
    }

    retro_btn(
        stage, art, 32.0, 466.0, 360.0, 54.0, 14.0,
        AMBER_BTN, Color::WHITE,
        if g.editor_big_brush { "画笔：整格（2×2 半格）" } else { "画笔：半格（精细修边）" }, 19.0, Color::WHITE,
        BattleCityAction::EditorToggleSize, k,
    );
    retro_btn(
        stage, art, 32.0, 540.0, 172.0, 52.0, 14.0,
        Color::srgb(0.32, 0.20, 0.20), PANEL_EDGE,
        "清空地图", 19.0, Color::WHITE,
        BattleCityAction::EditorClear, k,
    );
    retro_btn(
        stage, art, 220.0, 540.0, 172.0, 52.0, 14.0,
        Color::srgb(0.22, 0.26, 0.34), PANEL_EDGE,
        "恢复默认", 19.0, Color::WHITE,
        BattleCityAction::EditorResetDefault, k,
    );

    // Right instructions + Play button
    stage.spawn(Node { position_type: PositionType::Absolute, left: Val::Px(1166.0 * k), top: Val::Px(140.0 * k), width: Val::Px(360.0 * k), ..default() })
        .with_children(|p| spawn_text(p, art, "点按或拖动中间战场绘制地形\n老鹰基地与出生点自动受保护", 19.0, Color::srgb(0.82, 0.86, 0.92), k));
    retro_btn(
        stage, art, 1170.0, 540.0, 356.0, 72.0, 24.0,
        GREEN_CTA, Color::WHITE,
        "保存并试玩", 28.0, Color::WHITE,
        BattleCityAction::EditorPlay, k,
    );
}

fn spawn_game_over(
    stage: &mut ChildSpawnerCommands,
    art: &Art,
    assets: Option<&BattleCityAssets>,
    g: &BattleCityGame,
    k: f32,
) {
    stage.spawn((abs_node(0.0, 0.0, BC_DESIGN_W, 10.0, k), BackgroundColor(Color::srgb(0.43, 0.45, 0.48))));
    stage.spawn((abs_node(0.0, BC_DESIGN_H - 10.0, BC_DESIGN_W, 10.0, k), BackgroundColor(Color::srgb(0.43, 0.45, 0.48))));

    if let Some(a) = assets {
        stage.spawn((abs_node(BC_DESIGN_W * 0.5 - 48.0, 130.0, 96.0, 96.0, k), ImageNode::new(a.eagle.clone())));
    }
    stage.spawn(abs_node(0.0, 246.0, BC_DESIGN_W, 84.0, k))
        .with_children(|p| spawn_text(p, art, "GAME OVER", 68.0, Color::srgb(0.94, 0.24, 0.20), k));
    stage.spawn(abs_node(0.0, 344.0, BC_DESIGN_W, 44.0, k))
        .with_children(|p| spawn_text(p, art, format!("STAGE {:02}  ·  得分 {:05}  ·  最高 {:05}", g.stage_number_display(), g.score, g.save.high_score), 26.0, GOLD_TEXT, k));

    retro_btn(
        stage, art, 420.0, 448.0, 210.0, 66.0, 22.0,
        AMBER_BTN, Color::WHITE,
        "重玩本关", 25.0, Color::WHITE,
        BattleCityAction::RestartStage, k,
    );
    retro_btn(
        stage, art, 664.0, 448.0, 210.0, 66.0, 22.0,
        Color::srgb(0.28, 0.30, 0.35), STEEL_HI,
        "自由选关", 25.0, Color::WHITE,
        BattleCityAction::OpenStageSelect, k,
    );
    retro_btn(
        stage, art, 908.0, 448.0, 240.0, 66.0, 22.0,
        Color::srgb(0.22, 0.24, 0.29), STEEL_HI,
        "返回标题", 25.0, Color::WHITE,
        BattleCityAction::BackToTitle, k,
    );
}
