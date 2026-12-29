//! 《数形秘境》（MathGraph Odyssey）晴空绘本群岛地图 V4 + 数形结合矢量画板 + 举一反三 & 模型图鉴 UI。
//! 严格还原已确认设计稿（1568×720 手机横屏）：
//!   - `design_math_map_v4.png`（晴空绘本海域 + 一屏一年级大浮岛 + 立体几何教具风预览框 + 3D触感按键）
//!   - `design_math_visual_explain.png`（三年级阶梯周长平移法互动图解 + 3 步大白话 + 口诀）
//!   - `design_math_exercise_transfer.png`（鸡兔同笼 → 租船变式席位图 + 同源对照表 + 举一反三）
//!   - `design_math_codex.png`（120 模型图鉴 3×3 矢量卡片 + 和差倍线段图速查卡）

use super::*;
use crate::math_canvas::{self, Canvas2D, CanvasLabel, LabelAlign, ModelRenderCtx, Rgba, MAP_CH, MAP_CW, MAP_HERO_CH, MAP_HERO_CW};
use crate::math_odyssey_game::{
    kid_challenge_analogy, kid_lesson_title, kid_owl_speech, kid_short_secret, kid_story_hook,
    lesson_def, GradeStage, LessonDef, LessonStep, MathOdysseyGame, MoScreen, VisualKind,
    ISLANDS, TOTAL_ISLANDS, TOTAL_LESSONS,
};
use bevy::image::ImageSampler;
use bevy::render::render_asset::RenderAssetUsages;

const LESSON_CW: usize = 988;
const LESSON_CH: usize = 592;
const QUIZ_CW: usize = 722;
const QUIZ_CH: usize = 492;
const V5_PREV_CW: usize = 414;
const V5_PREV_CH: usize = 128;
const CODEX_CW: usize = 508;
const CODEX_CH: usize = 210;
const MINI_CW: usize = 292;
const MINI_CH: usize = 106;

const DESIGN_W: f32 = 1568.0;
const DESIGN_H: f32 = 720.0;

// Warm sunny picture-book playground palette (matching approved V5 mockups)
const BG_PAPER: Color = Color::srgb(1.0, 0.992, 0.965);
const CARD_WHITE: Color = Color::srgba(1.0, 0.996, 0.980, 0.98);
const BOARD_BG: Color = Color::srgb(0.996, 0.992, 0.976);
const INK: Color = Color::srgb(0.118, 0.173, 0.267);
const MUTED: Color = Color::srgb(0.361, 0.431, 0.533);
const BORDER_SOFT: Color = Color::srgba(0.118, 0.173, 0.267, 0.11);

const BLUE: Color = Color::srgb(0.176, 0.549, 1.0);
const BLUE_LIP: Color = Color::srgb(0.094, 0.376, 0.776);
const BLUE_SOFT: Color = Color::srgb(0.910, 0.957, 1.0);
const EMERALD: Color = Color::srgb(0.078, 0.722, 0.478);
const EMERALD_SOFT: Color = Color::srgb(0.894, 0.984, 0.941);
const AMBER: Color = Color::srgb(0.851, 0.467, 0.024);
const AMBER_BRIGHT: Color = Color::srgb(1.0, 0.682, 0.102);
const AMBER_SOFT: Color = Color::srgb(1.0, 0.965, 0.855);
const CORAL: Color = Color::srgb(1.0, 0.353, 0.431);
const CORAL_LIP: Color = Color::srgb(0.776, 0.188, 0.282);
const CORAL_SOFT: Color = Color::srgb(1.0, 0.918, 0.933);
const VIOLET: Color = Color::srgb(0.486, 0.227, 0.929);
const VIOLET_SOFT: Color = Color::srgb(0.961, 0.953, 1.0);
const INDIGO: Color = Color::srgb(0.310, 0.275, 0.898);

const OCEAN_SKY: Color = Color::srgb(0.165, 0.635, 0.808);

// Tactile storybook ivory & bevel tokens
const IVORY: Color = Color::srgba(1.0, 0.996, 0.980, 0.97);
const IVORY_LIP: Color = Color::srgba(0.839, 0.792, 0.698, 0.75);
const EMERALD_LIGHT: Color = Color::srgb(0.251, 0.831, 0.596);
const EMERALD_LIP: Color = Color::srgb(0.047, 0.518, 0.337);
const AMBER_LIP: Color = Color::srgb(0.816, 0.486, 0.031);
const STONE_BG: Color = Color::srgb(0.961, 0.973, 0.988);
const STONE_EDGE: Color = Color::srgb(0.871, 0.894, 0.933);
const STONE_LIP: Color = Color::srgb(0.808, 0.839, 0.886);
const GOLD_TEXT: Color = Color::srgb(0.573, 0.282, 0.024);
const MISTAKE_BG: Color = Color::srgb(1.0, 0.918, 0.933);
const MISTAKE_EDGE: Color = Color::srgb(1.0, 0.659, 0.714);
const MISTAKE_LIP: Color = Color::srgb(0.886, 0.518, 0.580);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MathOdysseyAction {
    BackToLibrary,
    GoMap,
    OpenCodex,
    OpenMistakes,
    #[allow(dead_code)]
    OpenDaily,
    FilterMapGrade(Option<GradeStage>),
    SelectIsland(usize),
    SelectIslandLesson(u16),
    EnterLesson(u16),
    SetLessonStep(LessonStep),
    ToggleAutoAnim,
    ToggleAltVariant,
    StepVisualOnce,
    CompleteVisualInstant,
    ResetVisualToy,
    ToggleSecretModal,
    ChooseOption(usize),
    ToggleHint,
    RerollProblem,
    SelectVariation(u8),
    NextStepOrVariation,
    FilterCodexGrade(Option<GradeStage>),
    CodexPageDelta(i8),
    SelectCodexModel(u16),
    CodexReviewVisual(u16),
    CodexPracticeTransfer(u16),
    ChooseMistakeOption(usize),
    NextMistake,
    ChooseDailyOption(usize),
    NextDaily,
}

pub(super) fn apply_math_odyssey_action(s: &mut Session, action: MathOdysseyAction) {
    let g = &mut s.math_odyssey;
    match action {
        MathOdysseyAction::BackToLibrary => {
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        MathOdysseyAction::GoMap => {
            g.screen = MoScreen::Map;
            g.ui_dirty = true;
        }
        MathOdysseyAction::OpenCodex => g.open_codex(),
        MathOdysseyAction::OpenMistakes => g.open_mistakes(),
        MathOdysseyAction::OpenDaily => g.open_daily(),
        MathOdysseyAction::FilterMapGrade(grade) => {
            g.map_grade_filter = grade;
            if let Some(gr) = grade {
                if let Some(isl) = ISLANDS.iter().find(|i| i.grade == gr) {
                    g.select_island(isl.id);
                }
            }
            g.ui_dirty = true;
        }
        MathOdysseyAction::SelectIsland(id) => g.select_island(id),
        MathOdysseyAction::SelectIslandLesson(id) => g.select_island_lesson(id),
        MathOdysseyAction::EnterLesson(id) => {
            g.enter_lesson(id, LessonStep::VisualDiscover, 1);
        }
        MathOdysseyAction::SetLessonStep(step) => g.set_lesson_step(step),
        MathOdysseyAction::ToggleAutoAnim => g.toggle_auto_anim(),
        MathOdysseyAction::ToggleAltVariant => g.toggle_alt_variant(),
        MathOdysseyAction::StepVisualOnce => g.step_visual_once(),
        MathOdysseyAction::CompleteVisualInstant => g.complete_visual_instant(),
        MathOdysseyAction::ResetVisualToy => g.reset_visual_toy(),
        MathOdysseyAction::ToggleSecretModal => {
            if g.step == LessonStep::MnemonicCard {
                g.step = LessonStep::VisualDiscover;
                g.show_secret_modal = false;
            } else {
                g.show_secret_modal = !g.show_secret_modal;
            }
            g.ui_dirty = true;
        }
        MathOdysseyAction::ChooseOption(idx) => g.choose_option(idx),
        MathOdysseyAction::ToggleHint => {
            g.show_hint = !g.show_hint;
            g.ui_dirty = true;
        }
        MathOdysseyAction::RerollProblem => g.reroll_problem(),
        MathOdysseyAction::SelectVariation(v) => g.select_variation(v),
        MathOdysseyAction::NextStepOrVariation => g.next_step_or_variation(),
        MathOdysseyAction::FilterCodexGrade(grade) => {
            g.codex_grade_filter = grade;
            g.codex_page = 0;
            let ids = g.codex_filtered_ids();
            if let Some(&first) = ids.first() {
                if !ids.contains(&g.codex_selected) {
                    g.codex_selected = first;
                }
            }
            g.ui_dirty = true;
        }
        MathOdysseyAction::CodexPageDelta(delta) => {
            let total = g.codex_filtered_ids().len();
            let pages = total.div_ceil(9).max(1);
            let cur = g.codex_page as isize + delta as isize;
            g.codex_page = cur.clamp(0, pages as isize - 1) as usize;
            g.ui_dirty = true;
        }
        MathOdysseyAction::SelectCodexModel(id) => {
            g.codex_selected = id;
            g.ui_dirty = true;
        }
        MathOdysseyAction::CodexReviewVisual(id) => {
            g.enter_lesson(id, LessonStep::VisualDiscover, 1);
        }
        MathOdysseyAction::CodexPracticeTransfer(id) => {
            g.enter_lesson(id, LessonStep::TransferDrill, 1);
        }
        MathOdysseyAction::ChooseMistakeOption(idx) => g.choose_mistake_option(idx),
        MathOdysseyAction::NextMistake => {
            if g.save.mistakes.is_empty() {
                g.mistake_problem = None;
                g.mistake_chosen = None;
            } else {
                g.mistake_idx %= g.save.mistakes.len();
                let (lid, v) = g.save.mistakes[g.mistake_idx];
                g.mistake_problem = Some(crate::math_odyssey_game::generate_problem(lid, v, 0));
                g.mistake_chosen = None;
            }
            g.ui_dirty = true;
        }
        MathOdysseyAction::ChooseDailyOption(idx) => g.choose_daily_option(idx),
        MathOdysseyAction::NextDaily => g.next_daily(),
    }
    if s.math_odyssey.save_dirty {
        s.math_odyssey.save_dirty = false;
        s.persist_math_odyssey();
    }
    if s.math_odyssey.ui_dirty {
        s.math_odyssey.ui_dirty = false;
        s.ui_dirty = true;
    }
}

#[derive(Component)]
pub(super) struct MathOdysseySceneRoot;

#[derive(Component)]
pub(super) struct MoLessonLabelLayer {
    scale: f32,
}

#[derive(Component)]
pub(super) struct MoCodexLabelLayer {
    scale: f32,
}

#[derive(Component)]
pub(super) struct MoMapPreviewLabelLayer {
    scale: f32,
}

#[derive(Component)]
pub(super) struct MoSliderFill;

#[derive(Component)]
pub(super) struct MoSliderThumb;

#[derive(Component)]
pub(super) struct MoProgressText;

#[derive(Component)]
pub(super) struct MoToolbarPill(u8);

#[derive(Resource)]
pub(super) struct MathOdysseyAssets {
    map_bg: Handle<Image>,
    farm_bg: Handle<Image>,
    garden_bg: Handle<Image>,
    owl_normal: Handle<Image>,
    owl_happy: Handle<Image>,
    map_canvas: Handle<Image>,
    map_hero_canvas: Handle<Image>,
    map_preview_canvas: Handle<Image>,
    lesson_canvas: Handle<Image>,
    quiz_canvas: Handle<Image>,
    codex_canvas: Handle<Image>,
    codex_mini_canvases: [Handle<Image>; 9],
}

#[derive(Clone, PartialEq, Eq)]
struct MapCanvasKey {
    grade: GradeStage,
    selected_island: usize,
}

#[derive(Clone, PartialEq, Eq)]
struct MapPreviewKey {
    lesson_id: u16,
}

#[derive(Clone, PartialEq, Eq)]
struct LessonCanvasKey {
    screen: MoScreen,
    lesson_id: u16,
    step: LessonStep,
    q_prog: u16,
    anim_tick: u32,
    alt: bool,
    variation: u8,
    seed: u32,
    chicks_mask: u16,
    pop_idx: Option<usize>,
    pop_bucket: u8,
    dog_bucket: u8,
}

#[derive(Clone, PartialEq, Eq)]
struct CodexCanvasKey {
    model_id: u16,
}

#[derive(Clone, PartialEq, Eq)]
struct MiniCanvasKey {
    ids: Vec<u16>,
}

#[derive(Resource, Default)]
pub(super) struct MathCanvasCache {
    last_map_key: Option<MapCanvasKey>,
    last_hero_grade: Option<GradeStage>,
    last_map_preview_key: Option<MapPreviewKey>,
    map_preview_labels: Vec<CanvasLabel>,
    map_preview_labels_dirty: bool,
    last_lesson_key: Option<LessonCanvasKey>,
    last_codex_key: Option<CodexCanvasKey>,
    last_mini_key: Option<MiniCanvasKey>,
    lesson_labels: Vec<CanvasLabel>,
    codex_labels: Vec<CanvasLabel>,
    lesson_labels_dirty: bool,
    codex_labels_dirty: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum MoDragMode {
    #[default]
    None,
    SliderScrub,
    CanvasScrub,
}

#[derive(Resource, Default)]
pub(super) struct MathOdysseyInputState {
    drag_mode: MoDragMode,
    last_pos: Vec2,
    drag_moved: f32,
}

fn make_canvas_image(w: usize, h: usize) -> Image {
    let mut img = Image::new_fill(
        Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[250, 251, 253, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    img
}

fn make_image_from_rgba(w: usize, h: usize, data: Vec<u8>) -> Image {
    let mut img = Image::new(
        Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    img
}

pub(super) fn setup_math_odyssey_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
) {
    let map_bg: Handle<Image> = asset_server.load("math_odyssey/map_bg.webp");
    let farm_bg: Handle<Image> = asset_server.load("math_odyssey/farm_bg.webp");
    let garden_bg: Handle<Image> = asset_server.load("math_odyssey/garden_bg.webp");

    let mut ow1 = Canvas2D::new(112, 112);
    math_canvas::render_owl_portrait(&mut ow1, false);
    let owl_normal = images.add(make_image_from_rgba(112, 112, ow1.data));
    let mut ow2 = Canvas2D::new(112, 112);
    math_canvas::render_owl_portrait(&mut ow2, true);
    let owl_happy = images.add(make_image_from_rgba(112, 112, ow2.data));

    let mut mc = Canvas2D::new(MAP_CW, MAP_CH);
    math_canvas::render_archipelago_map(&mut mc, GradeStage::Grade3, 1);
    let map_canvas = images.add(make_image_from_rgba(MAP_CW, MAP_CH, mc.data));

    let mut hc = Canvas2D::new(MAP_HERO_CW, MAP_HERO_CH);
    math_canvas::render_map_hero_banner(&mut hc, GradeStage::Grade3);
    let map_hero_canvas = images.add(make_image_from_rgba(MAP_HERO_CW, MAP_HERO_CH, hc.data));

    let init_def = lesson_def(12);
    let init_prob = crate::math_odyssey_game::generate_problem(12, 0, 0);
    let mut pc = Canvas2D::new(V5_PREV_CW, V5_PREV_CH);
    let init_prev_labels = math_canvas::render_map_preview_v5(&mut pc, &init_def, &init_prob);
    let map_preview_canvas = images.add(make_image_from_rgba(V5_PREV_CW, V5_PREV_CH, pc.data));

    let lesson_canvas = images.add(make_transparent_image(LESSON_CW, LESSON_CH));
    let quiz_canvas = images.add(make_canvas_image(QUIZ_CW, QUIZ_CH));
    let codex_canvas = images.add(make_canvas_image(CODEX_CW, CODEX_CH));
    let codex_mini_canvases = std::array::from_fn(|_| images.add(make_canvas_image(MINI_CW, MINI_CH)));

    commands.insert_resource(MathOdysseyAssets {
        map_bg,
        farm_bg,
        garden_bg,
        owl_normal,
        owl_happy,
        map_canvas,
        map_hero_canvas,
        map_preview_canvas,
        lesson_canvas,
        quiz_canvas,
        codex_canvas,
        codex_mini_canvases,
    });
    commands.insert_resource(MathCanvasCache {
        last_map_key: Some(MapCanvasKey { grade: GradeStage::Grade3, selected_island: 1 }),
        last_hero_grade: Some(GradeStage::Grade3),
        last_map_preview_key: Some(MapPreviewKey { lesson_id: 12 }),
        map_preview_labels: init_prev_labels,
        ..default()
    });
    commands.insert_resource(MathOdysseyInputState::default());
}

fn make_transparent_image(w: usize, h: usize) -> Image {
    let mut img = Image::new_fill(
        Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    img
}

fn active_map_grade(g: &MathOdysseyGame) -> GradeStage {
    g.map_grade_filter.unwrap_or_else(|| ISLANDS[g.save.selected_island.min(TOTAL_ISLANDS - 1)].grade)
}

pub(super) fn update_math_odyssey_camera(
    g: &MathOdysseyGame,
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
) {
    camera.viewport = None;
    camera.clear_color = ClearColorConfig::Custom(if g.screen == MoScreen::Map { OCEAN_SKY } else { BG_PAPER });
    ambient.color = Color::srgb(0.92, 0.96, 1.0);
    ambient.brightness = 420.0;
    *projection = Projection::Perspective(PerspectiveProjection {
        fov: 0.58,
        near: 0.5,
        far: 140.0,
        ..default()
    });
    *transform = Transform::from_xyz(0.0, 12.0, 24.0).looking_at(Vec3::ZERO, Vec3::Y);
}

pub(super) fn math_odyssey_input(
    mut s: ResMut<Session>,
    mut st: ResMut<MathOdysseyInputState>,
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
) {
    if s.mode != GameMode::MathOdyssey || s.library_open {
        st.drag_mode = MoDragMode::None;
        return;
    }
    let was_auto = s.math_odyssey.auto_animating;
    s.math_odyssey.tick(time.delta_secs());
    if was_auto && !s.math_odyssey.auto_animating {
        // Only rebuild full UI when play button flips back from "暂停演示"
        s.ui_dirty = true;
    }
    if s.math_odyssey.ui_dirty {
        // Keep smooth 60-FPS animation zero-flicker without rebuilding entire UI tree
        if was_auto && s.math_odyssey.auto_animating {
            s.math_odyssey.ui_dirty = false;
        } else {
            s.math_odyssey.ui_dirty = false;
            s.ui_dirty = true;
        }
    }

    let Ok(win) = windows.single() else { return };
    let mut active_pos: Option<Vec2> = None;
    let mut started = false;
    if let Some(t) = touches.iter().next() {
        active_pos = Some(t.position());
        if touches.any_just_pressed() {
            started = true;
        }
    } else if mouse.pressed(MouseButton::Left) {
        if let Some(c) = win.cursor_position() {
            active_pos = Some(c);
            if mouse.just_pressed(MouseButton::Left) {
                started = true;
            }
        }
    } else {
        st.drag_mode = MoDragMode::None;
    }

    let Some(pos) = active_pos else { return };

    if s.math_odyssey.screen == MoScreen::Map {
        st.drag_mode = MoDragMode::None;
        return;
    }

    if s.math_odyssey.screen == MoScreen::Lesson && s.math_odyssey.step == LessonStep::VisualDiscover {
        let k = (win.width() / DESIGN_W).min(win.height() / DESIGN_H).max(0.45);
        let ox = (win.width() - DESIGN_W * k) * 0.5;
        let oy = (win.height() - DESIGN_H * k) * 0.5;
        let dx = (pos.x - ox) / k;
        let dy = (pos.y - oy) / k;
        let stage_x0 = 30.0;
        let stage_y0 = 98.0;
        let stage_x1 = stage_x0 + LESSON_CW as f32;
        let stage_y1 = stage_y0 + LESSON_CH as f32 - 86.0; // leave bottom dock buttons free
        let def = lesson_def(s.math_odyssey.active_lesson);
        if started && !s.math_odyssey.show_secret_modal {
            if dx >= stage_x0 && dx <= stage_x1 && dy >= stage_y0 + 78.0 && dy <= stage_y1 {
                if def.visual_kind == VisualKind::SeatReplace {
                    // Direct tap on any bunny/chick to flip it!
                    let (total, _, _, _, _, _) = s.math_odyssey.seat_counts();
                    let lx = dx - stage_x0;
                    let ly = dy - stage_y0;
                    let mut best: Option<(usize, f32)> = None;
                    for idx in 0..total {
                        let (sx, sy) = math_canvas::seat_slot_center(idx, total, LESSON_CW as f32, LESSON_CH as f32);
                        let dist = ((lx - sx).powi(2) + (ly - sy).powi(2)).sqrt();
                        if dist <= 82.0 && best.map_or(true, |(_, bd)| dist < bd) {
                            best = Some((idx, dist));
                        }
                    }
                    if let Some((idx, _)) = best {
                        s.math_odyssey.toggle_seat_animal(idx);
                        s.ui_dirty = true;
                    }
                    st.drag_mode = MoDragMode::None;
                } else {
                    st.drag_mode = MoDragMode::CanvasScrub;
                    s.math_odyssey.auto_animating = false;
                    st.last_pos = pos;
                    st.drag_moved = 0.0;
                }
            }
        } else if st.drag_mode == MoDragMode::CanvasScrub && def.visual_kind != VisualKind::SeatReplace {
            let d = pos - st.last_pos;
            st.last_pos = pos;
            st.drag_moved += d.length();
            let delta = if def.visual_kind == VisualKind::PerimeterShift {
                // Pushing up (-d.y) or right (+d.x) both smoothly advance the fence puzzle!
                (-d.y + d.x) / (280.0 * k)
            } else {
                d.x / (360.0 * k)
            };
            if delta.abs() > 0.002 {
                s.math_odyssey.auto_animating = false;
                let prev_done = s.math_odyssey.visual_progress >= 0.96;
                s.math_odyssey.visual_progress = (s.math_odyssey.visual_progress + delta).clamp(0.0, 1.0);
                let now_done = s.math_odyssey.visual_progress >= 0.96;
                if now_done != prev_done || (s.math_odyssey.visual_progress >= 0.48) {
                    s.ui_dirty = true;
                }
            }
        }
    } else {
        st.drag_mode = MoDragMode::None;
    }
}

pub(super) fn sync_math_odyssey_canvas(
    mut commands: Commands,
    s: Res<Session>,
    art: Res<Art>,
    assets: Option<Res<MathOdysseyAssets>>,
    mut cache: Option<ResMut<MathCanvasCache>>,
    mut images: ResMut<Assets<Image>>,
    lesson_layers: Query<(Entity, &MoLessonLabelLayer)>,
    codex_layers: Query<(Entity, &MoCodexLabelLayer)>,
    map_preview_layers: Query<(Entity, &MoMapPreviewLabelLayer)>,
    mut slider_fills: Query<&mut Node, (With<MoSliderFill>, Without<MoSliderThumb>)>,
    mut slider_thumbs: Query<&mut Node, (With<MoSliderThumb>, Without<MoSliderFill>)>,
    mut progress_txts: Query<&mut Text, (With<MoProgressText>, Without<MoToolbarPill>)>,
    mut toolbar_txts: Query<(&MoToolbarPill, &mut Text), Without<MoProgressText>>,
) {
    if s.mode != GameMode::MathOdyssey || s.library_open {
        return;
    }
    let (Some(a), Some(cache)) = (assets, cache.as_mut()) else { return };
    let g = &s.math_odyssey;

    match g.screen {
        MoScreen::Map => {
            let grade = active_map_grade(g);
            let sel_isl = g.save.selected_island.min(TOTAL_ISLANDS - 1);
            let mkey = MapCanvasKey { grade, selected_island: sel_isl };
            if cache.last_map_key.as_ref() != Some(&mkey) {
                let mut mc = Canvas2D::new(MAP_CW, MAP_CH);
                math_canvas::render_archipelago_map(&mut mc, grade, sel_isl);
                if let Some(img) = images.get_mut(&a.map_canvas) {
                    img.data = Some(mc.data);
                }
                cache.last_map_key = Some(mkey);
            }
            if cache.last_hero_grade != Some(grade) {
                let mut hc = Canvas2D::new(MAP_HERO_CW, MAP_HERO_CH);
                math_canvas::render_map_hero_banner(&mut hc, grade);
                if let Some(img) = images.get_mut(&a.map_hero_canvas) {
                    img.data = Some(hc.data);
                }
                cache.last_hero_grade = Some(grade);
            }
            let isl = &ISLANDS[sel_isl];
            let sel_lid = g.save.selected_lesson.clamp(isl.first_lesson, isl.first_lesson + isl.count - 1);
            let pkey = MapPreviewKey { lesson_id: sel_lid };
            if cache.last_map_preview_key.as_ref() != Some(&pkey) {
                let def = lesson_def(sel_lid);
                let sample = crate::math_odyssey_game::generate_problem(sel_lid, 0, 0);
                let mut pc = Canvas2D::new(V5_PREV_CW, V5_PREV_CH);
                let labels = math_canvas::render_map_preview_v5(&mut pc, &def, &sample);
                if let Some(img) = images.get_mut(&a.map_preview_canvas) {
                    img.data = Some(pc.data);
                }
                cache.map_preview_labels = labels;
                cache.last_map_preview_key = Some(pkey);
                cache.map_preview_labels_dirty = true;
            }
            if cache.map_preview_labels_dirty {
                if let Ok((layer_e, layer)) = map_preview_layers.single() {
                    commands.entity(layer_e).despawn_related::<Children>();
                    commands.entity(layer_e).with_children(|parent| {
                        spawn_canvas_labels(parent, &art, &cache.map_preview_labels, layer.scale);
                    });
                    cache.map_preview_labels_dirty = false;
                }
            }
        }
        MoScreen::Lesson if g.step == LessonStep::VisualDiscover => {
            let def = lesson_def(g.active_lesson);
            let q_prog = (g.visual_progress.clamp(0.0, 1.0) * 100.0).round() as u16;
            let chicks_mask: u16 = g.seat_is_chick.iter().enumerate().fold(0u16, |acc, (i, &c)| if c { acc | (1 << i) } else { acc });
            let pop_bucket = (g.seat_pop_timer * 14.0).round() as u8;
            let dog_bucket = (g.dog_run_t * 30.0).round() as u8;
            let anim_tick = (g.clock * 12.0).floor() as u32;
            let key = LessonCanvasKey {
                screen: g.screen,
                lesson_id: g.active_lesson,
                step: g.step,
                q_prog,
                anim_tick,
                alt: g.alt_variant,
                variation: g.current_problem.variation_idx,
                seed: g.problem_seed,
                chicks_mask,
                pop_idx: g.seat_pop_idx,
                pop_bucket,
                dog_bucket,
            };
            if cache.last_lesson_key.as_ref() != Some(&key) {
                let mut canvas = Canvas2D::new(LESSON_CW, LESSON_CH);
                let transparent_bg = matches!(def.visual_kind, VisualKind::SeatReplace | VisualKind::PerimeterShift);
                let ctx = ModelRenderCtx {
                    prog: g.visual_progress,
                    clock: g.clock,
                    alt: g.alt_variant,
                    mini: false,
                    transparent_bg,
                    hide_answer: false,
                    seat_is_chick: &g.seat_is_chick,
                    seat_pop_idx: g.seat_pop_idx,
                    seat_pop_timer: g.seat_pop_timer,
                    seat_pop_delta: g.seat_pop_delta,
                    dog_run_t: g.dog_run_t,
                };
                let labels = math_canvas::render_model_v5(&mut canvas, &def, &g.current_problem, &ctx);
                if let Some(img) = images.get_mut(&a.lesson_canvas) {
                    img.data = Some(canvas.data);
                }
                cache.lesson_labels = labels;
                cache.last_lesson_key = Some(key);
                cache.lesson_labels_dirty = true;
            }
            if cache.lesson_labels_dirty {
                if let Ok((layer_e, layer)) = lesson_layers.single() {
                    commands.entity(layer_e).despawn_related::<Children>();
                    commands.entity(layer_e).with_children(|parent| {
                        spawn_canvas_labels(parent, &art, &cache.lesson_labels, layer.scale);
                    });
                    cache.lesson_labels_dirty = false;
                }
            }
            let _ = (&mut slider_fills, &mut slider_thumbs, &mut progress_txts, &mut toolbar_txts);
        }
        MoScreen::Lesson if matches!(g.step, LessonStep::MotherPractice | LessonStep::TransferDrill) => {
            let hide_answer = !g.show_hint && g.chosen_option.is_none();
            let anim_tick = (g.clock * 8.0).floor() as u32;
            let key = LessonCanvasKey {
                screen: g.screen,
                lesson_id: g.active_lesson,
                step: g.step,
                q_prog: if hide_answer { 60 } else { 100 },
                anim_tick,
                alt: g.alt_variant,
                variation: g.current_problem.variation_idx,
                seed: g.problem_seed,
                chicks_mask: 0,
                pop_idx: None,
                pop_bucket: 0,
                dog_bucket: 0,
            };
            if cache.last_lesson_key.as_ref() != Some(&key) {
                let def = lesson_def(g.active_lesson);
                let mut canvas = Canvas2D::new(QUIZ_CW, QUIZ_CH);
                let ctx = ModelRenderCtx {
                    prog: if hide_answer { 0.45 } else { 1.0 },
                    clock: g.clock,
                    alt: g.alt_variant,
                    mini: false,
                    transparent_bg: false,
                    hide_answer,
                    seat_is_chick: &g.seat_is_chick,
                    seat_pop_idx: None,
                    seat_pop_timer: 0.0,
                    seat_pop_delta: 0,
                    dog_run_t: 0.0,
                };
                let labels = math_canvas::render_model_v5(&mut canvas, &def, &g.current_problem, &ctx);
                if let Some(img) = images.get_mut(&a.quiz_canvas) {
                    img.data = Some(canvas.data);
                }
                cache.lesson_labels = labels;
                cache.last_lesson_key = Some(key);
                cache.lesson_labels_dirty = true;
            }
            if cache.lesson_labels_dirty {
                if let Ok((layer_e, layer)) = lesson_layers.single() {
                    commands.entity(layer_e).despawn_related::<Children>();
                    commands.entity(layer_e).with_children(|parent| {
                        spawn_canvas_labels(parent, &art, &cache.lesson_labels, layer.scale);
                    });
                    cache.lesson_labels_dirty = false;
                }
            }
        }
        MoScreen::Codex => {
            let ids: Vec<u16> = {
                let all_ids = g.codex_filtered_ids();
                let pages = all_ids.len().div_ceil(9).max(1);
                let page = g.codex_page.min(pages - 1);
                all_ids.into_iter().skip(page * 9).take(9).collect()
            };
            let mini_key = MiniCanvasKey { ids: ids.clone() };
            if cache.last_mini_key.as_ref() != Some(&mini_key) {
                for (slot, &lid) in ids.iter().enumerate() {
                    let def = lesson_def(lid);
                    let sample = crate::math_odyssey_game::generate_problem(lid, 0, 0);
                    let mut mc = Canvas2D::new(MINI_CW, MINI_CH);
                    let _ = math_canvas::render_model(&mut mc, &def, &sample, 0.78, false, true);
                    if let Some(img) = images.get_mut(&a.codex_mini_canvases[slot]) {
                        img.data = Some(mc.data);
                    }
                }
                cache.last_mini_key = Some(mini_key);
            }
            let ckey = CodexCanvasKey { model_id: g.codex_selected };
            if cache.last_codex_key.as_ref() != Some(&ckey) {
                let sdef = lesson_def(g.codex_selected);
                let sample = crate::math_odyssey_game::generate_problem(sdef.id, 0, 0);
                let mut cc = Canvas2D::new(CODEX_CW, CODEX_CH);
                let labels = math_canvas::render_model(&mut cc, &sdef, &sample, 0.80, false, false);
                if let Some(img) = images.get_mut(&a.codex_canvas) {
                    img.data = Some(cc.data);
                }
                cache.codex_labels = labels;
                cache.last_codex_key = Some(ckey);
                cache.codex_labels_dirty = true;
            }
            if cache.codex_labels_dirty {
                if let Ok((layer_e, layer)) = codex_layers.single() {
                    commands.entity(layer_e).despawn_related::<Children>();
                    commands.entity(layer_e).with_children(|parent| {
                        spawn_canvas_labels(parent, &art, &cache.codex_labels, layer.scale);
                    });
                    cache.codex_labels_dirty = false;
                }
            }
        }
        _ => {}
    }
}

fn rgba_to_color(c: Rgba) -> Color {
    Color::srgba(c.r as f32 / 255.0, c.g as f32 / 255.0, c.b as f32 / 255.0, c.a as f32 / 255.0)
}

fn est_text_w(s: &str, fs: f32) -> f32 {
    let mut w = 0.0;
    for ch in s.chars() {
        w += if ch.is_ascii() { fs * 0.60 } else { fs * 1.06 };
    }
    w
}

fn spawn_canvas_labels(parent: &mut ChildSpawnerCommands, art: &Art, labels: &[CanvasLabel], k: f32) {
    for lbl in labels {
        let tw = est_text_w(&lbl.text, lbl.size);
        let is_pill = lbl.bg.is_some();
        let pad_x = if is_pill { 16.0 } else { 4.0 };
        let bw = tw + pad_x;
        let bh = lbl.size + (if is_pill { 10.0 } else { 4.0 });
        let left = match lbl.align {
            LabelAlign::Left => lbl.x,
            LabelAlign::Center => lbl.x - bw * 0.5,
            LabelAlign::Right => lbl.x - bw,
        };
        let top = lbl.y - bh * 0.5;
        let mut node_cmd = parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(left * k),
                top: Val::Px(top * k),
                width: Val::Px(bw * k),
                height: Val::Px(bh * k),
                border: if lbl.border.is_some() { UiRect::all(Val::Px(1.2 * k)) } else { UiRect::ZERO },
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            bevy::ui::FocusPolicy::Pass,
        ));
        if let Some(bg) = lbl.bg {
            node_cmd.insert((BackgroundColor(rgba_to_color(bg)), BorderRadius::all(Val::Px(bh * 0.5 * k))));
        }
        if let Some(bc) = lbl.border {
            node_cmd.insert(BorderColor(rgba_to_color(bc)));
        }
        node_cmd.with_children(|nc| {
            nc.spawn((
                Text::new(&lbl.text),
                TextFont { font: art.font.clone(), font_size: lbl.size * k, ..default() },
                TextColor(rgba_to_color(lbl.color)),
            ));
        });
    }
}

fn tone_colors(tone: u8) -> (Color, Color, Color) {
    match tone {
        1 => (AMBER_SOFT, AMBER, AMBER),
        2 => (EMERALD_SOFT, EMERALD, EMERALD),
        3 => (BLUE_SOFT, BLUE, BLUE),
        4 => (CORAL_SOFT, CORAL, CORAL),
        5 => (VIOLET_SOFT, VIOLET, VIOLET),
        _ => (Color::WHITE, BORDER_SOFT, INK),
    }
}

pub(super) fn sync_math_odyssey_3d(
    mut commands: Commands,
    roots: Query<Entity, With<MathOdysseySceneRoot>>,
) {
    // V4 sunlit storybook archipelago renders directly via anti-aliased map_canvas ImageNode
    for e in &roots {
        commands.entity(e).despawn();
    }
}

// =========================================================================
// UI Primitive Helpers (Design Space 1568×720)
// =========================================================================

fn bordered_panel(
    p: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    ox: f32,
    oy: f32,
    k: f32,
    bg: Color,
    border: Color,
    bw: f32,
    rad: f32,
) -> Entity {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(ox + x * k),
            top: Val::Px(oy + y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            border: UiRect::all(Val::Px(bw * k)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor(border),
        BorderRadius::all(Val::Px(rad * k)),
    ))
    .id()
}

fn txt(p: &mut ChildSpawnerCommands, art: &Art, s: impl Into<String>, x: f32, y: f32, fs: f32, k: f32, color: Color) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x * k),
            top: Val::Px(y * k),
            ..default()
        },
        Text::new(s),
        TextFont { font: art.font.clone(), font_size: fs * k, ..default() },
        TextColor(color),
    ));
}

fn txt_wrap(p: &mut ChildSpawnerCommands, art: &Art, s: impl Into<String>, x: f32, y: f32, max_w: f32, fs: f32, k: f32, color: Color) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x * k),
            top: Val::Px(y * k),
            width: Val::Px(max_w * k),
            ..default()
        },
        Text::new(s),
        TextFont { font: art.font.clone(), font_size: fs * k, ..default() },
        TextColor(color),
    ));
}

fn mo_btn(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    label: impl Into<String>,
    action: MathOdysseyAction,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    k: f32,
    bg: Color,
    border: Color,
    tc: Color,
    fs: f32,
    rad: f32,
) {
    p.spawn((
        Button,
        Action::MathOdyssey(action),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x * k),
            top: Val::Px(y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            border: UiRect::all(Val::Px(1.5 * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(bg),
        BorderColor(border),
        BorderRadius::all(Val::Px(rad * k)),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(label),
            TextFont { font: art.font.clone(), font_size: fs * k, ..default() },
            TextColor(tc),
        ));
    });
}

fn pill(p: &mut ChildSpawnerCommands, art: &Art, label: impl Into<String>, x: f32, y: f32, w: f32, h: f32, k: f32, bg: Color, border: Color, tc: Color, fs: f32) {
    let id = bordered_panel(p, x, y, w, h, 0.0, 0.0, k, bg, border, 1.2, h * 0.5);
    p.commands().entity(id).with_children(|c| {
        c.spawn((
            Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
        )).with_children(|cc| {
            cc.spawn((Text::new(label), TextFont { font: art.font.clone(), font_size: fs * k, ..default() }, TextColor(tc)));
        });
    });
}

fn rect(p: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, h: f32, k: f32, bg: Color, rad: f32) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x * k),
            top: Val::Px(y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            ..default()
        },
        BackgroundColor(bg),
        BorderRadius::all(Val::Px(rad * k)),
    ));
}

fn grade_color(g: GradeStage) -> Color {
    match g {
        GradeStage::Grade3 => EMERALD,
        GradeStage::Grade4 => BLUE,
        GradeStage::Grade5 => INDIGO,
        GradeStage::Grade6 => AMBER,
        GradeStage::Bridge => VIOLET,
    }
}

fn grade_soft(g: GradeStage) -> Color {
    match g {
        GradeStage::Grade3 => EMERALD_SOFT,
        GradeStage::Grade4 => BLUE_SOFT,
        GradeStage::Grade5 => VIOLET_SOFT,
        GradeStage::Grade6 => AMBER_SOFT,
        GradeStage::Bridge => VIOLET_SOFT,
    }
}

// =========================================================================
// Main UI Entrypoint
// =========================================================================

pub(super) fn math_odyssey_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    mo_assets: Option<&MathOdysseyAssets>,
    width: f32,
    height: f32,
) {
    let g = &s.math_odyssey;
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
            // Non-map screens cover background with bright cream drafting paper
            if g.screen != MoScreen::Map {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(BG_PAPER),
                ));
            }
            let frame = root
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(ox),
                        top: Val::Px(oy),
                        width: Val::Px(DESIGN_W * k),
                        height: Val::Px(DESIGN_H * k),
                        ..default()
                    },
                    bevy::ui::FocusPolicy::Pass,
                ))
                .id();
            root.commands().entity(frame).with_children(|c| match g.screen {
                MoScreen::Map => spawn_map_ui(c, art, mo_assets, g, k),
                MoScreen::Lesson => spawn_lesson_ui(c, art, mo_assets, g, k),
                MoScreen::Codex => spawn_codex_ui(c, art, mo_assets, g, k),
                MoScreen::Mistakes => spawn_mistakes_ui(c, art, g, k),
                MoScreen::Daily => spawn_daily_ui(c, art, g, k),
            });
        });
}

// =========================================================================
// Screen 1: 3D Floating Archipelago Map
// =========================================================================

// =========================================================================
// Screen 1: V4 Sunlit Storybook Archipelago Map (1:1 design_math_map_v4.png)
// =========================================================================

fn bevel_panel(
    p: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    k: f32,
    bg: Color,
    border: Color,
    bw: f32,
    lip: Color,
    lip_h: f32,
    rad: f32,
) -> Entity {
    rect(p, x, y + lip_h, w, h, k, lip, rad);
    bordered_panel(p, x, y, w, h, 0.0, 0.0, k, bg, border, bw, rad)
}

fn spawn_map_ui(
    c: &mut ChildSpawnerCommands,
    art: &Art,
    mo_assets: Option<&MathOdysseyAssets>,
    g: &MathOdysseyGame,
    k: f32,
) {
    let active_grade = active_map_grade(g);
    let slots = math_canvas::grade_map_layout(active_grade);
    let is_g3 = active_grade == GradeStage::Grade3;

    // Grade 3 uses the approved Pixar/Nintendo hand-painted 3D archipelago diorama!
    if let Some(a) = mo_assets {
        let tex = if is_g3 { a.map_bg.clone() } else { a.map_canvas.clone() };
        c.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(DESIGN_W * k),
                height: Val::Px(DESIGN_H * k),
                ..default()
            },
            ImageNode::new(tex),
            bevy::ui::FocusPolicy::Pass,
        ));
    }

    // 1. Floating Left Brand Cluster (entire capsule clickable back to Library)
    rect(c, 18.0, 18.0, 212.0, 60.0, k, IVORY_LIP, 20.0);
    c.spawn((
        Button,
        Action::MathOdyssey(MathOdysseyAction::BackToLibrary),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(18.0 * k),
            top: Val::Px(14.0 * k),
            width: Val::Px(212.0 * k),
            height: Val::Px(60.0 * k),
            border: UiRect::all(Val::Px(2.0 * k)),
            ..default()
        },
        BackgroundColor(IVORY),
        BorderColor(Color::WHITE),
        BorderRadius::all(Val::Px(20.0 * k)),
    ))
    .with_children(|b| {
        rect(b, 9.0, 11.0, 44.0, 44.0, k, EMERALD_LIP, 13.0);
        b.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(9.0 * k),
                top: Val::Px(8.0 * k),
                width: Val::Px(44.0 * k),
                height: Val::Px(44.0 * k),
                border: UiRect::all(Val::Px(1.5 * k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(EMERALD_LIGHT),
            BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.72)),
            BorderRadius::all(Val::Px(13.0 * k)),
        ))
        .with_children(|ic| {
            ic.spawn((
                Text::new("库"),
                TextFont { font: art.font.clone(), font_size: 19.5 * k, ..default() },
                TextColor(Color::WHITE),
            ));
        });
        txt(b, art, "数形秘境", 66.0, 8.0, 22.0, k, INK);
        txt(b, art, "返回游戏库", 67.0, 35.0, 13.0, k, EMERALD_LIP);
    });

    // 2. Floating Center Tactile Grade Dock
    let dock = bevel_panel(c, 498.0, 14.0, 520.0, 60.0, k, IVORY, Color::WHITE, 2.0, IVORY_LIP, 4.0, 20.0);
    c.commands().entity(dock).with_children(|d| {
        let tabs: [(GradeStage, &str, f32); 5] = [
            (GradeStage::Grade3, "三年级", 104.0),
            (GradeStage::Grade4, "四年级", 104.0),
            (GradeStage::Grade5, "五年级", 104.0),
            (GradeStage::Grade6, "六年级", 104.0),
            (GradeStage::Bridge, "衔接", 78.0),
        ];
        let mut tx = 9.0;
        for (gr, lbl, tw) in tabs {
            let active = active_grade == gr;
            if active {
                let gcol = grade_color(gr);
                let glip = match gr {
                    GradeStage::Grade3 => EMERALD_LIP,
                    GradeStage::Grade4 => BLUE_LIP,
                    GradeStage::Grade5 => Color::srgb(0.20, 0.16, 0.62),
                    GradeStage::Grade6 => AMBER_LIP,
                    GradeStage::Bridge => Color::srgb(0.32, 0.12, 0.62),
                };
                rect(d, tx, 10.5, tw, 44.0, k, glip, 14.0);
                mo_btn(d, art, lbl, MathOdysseyAction::FilterMapGrade(Some(gr)), tx, 7.0, tw, 44.0, k, gcol, Color::srgba(1.0, 1.0, 1.0, 0.60), Color::WHITE, 17.5, 14.0);
            } else {
                mo_btn(d, art, lbl, MathOdysseyAction::FilterMapGrade(Some(gr)), tx, 7.0, tw, 44.0, k, Color::NONE, Color::NONE, MUTED, 17.0, 14.0);
            }
            tx += tw + 2.0;
        }
    });

    // 3. Floating Right Utility Pair (模型图鉴 + 错题本)
    rect(c, 1226.0, 19.0, 148.0, 56.0, k, IVORY_LIP, 18.0);
    mo_btn(c, art, "模型图鉴", MathOdysseyAction::OpenCodex, 1226.0, 15.0, 148.0, 56.0, k, IVORY, Color::WHITE, INK, 17.5, 18.0);

    rect(c, 1388.0, 19.0, 162.0, 56.0, k, MISTAKE_LIP, 18.0);
    c.spawn((
        Button,
        Action::MathOdyssey(MathOdysseyAction::OpenMistakes),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(1388.0 * k),
            top: Val::Px(15.0 * k),
            width: Val::Px(162.0 * k),
            height: Val::Px(56.0 * k),
            border: UiRect::all(Val::Px(2.0 * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(MISTAKE_BG),
        BorderColor(MISTAKE_EDGE),
        BorderRadius::all(Val::Px(18.0 * k)),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(format!("错题本  {}", g.save.mistakes.len())),
            TextFont { font: art.font.clone(), font_size: 17.5 * k, ..default() },
            TextColor(CORAL_LIP),
        ));
    });

    // 4. Island Plaques (Grade 3 uses surgical coordinates matching art_mo_v5_map_bg!)
    let g3_coords: [(usize, f32, f32, f32, f32, f32, f32); 4] = [
        (0, 212.0, 368.0, 80.0, 390.0, 340.0, 250.0),
        (1, 462.0, 148.0, 300.0, 140.0, 300.0, 240.0),
        (2, 772.0, 682.0, 560.0, 380.0, 380.0, 260.0),
        (3, 914.0, 174.0, 740.0, 170.0, 290.0, 200.0),
    ];

    for (order_i, slot) in slots.iter().enumerate() {
        let isl = &ISLANDS[slot.island_id];
        let selected = g.save.selected_island == isl.id;
        let mastered = g.island_mastered(isl.id);
        let done = mastered >= isl.count as usize;
        let status = if selected {
            format!("正在学 · {}/{}", mastered, isl.count)
        } else if done {
            format!("已通关 · {}/{}", mastered, isl.count)
        } else {
            format!("进度 {}/{}", mastered, isl.count)
        };
        let pw = if selected { 206.0 } else { 188.0 };
        let ph = if selected { 64.0 } else { 58.0 };

        let (px_center, py_bottom, hx, hy, hw, hh) = if is_g3 && order_i < 4 {
            let (_, cx, by, x0, y0, w0, h0) = g3_coords[order_i];
            (cx, by, x0, y0, w0, h0)
        } else {
            (slot.x, slot.pin_y, slot.x - slot.r * 0.95, slot.y - slot.r * 0.55, slot.r * 1.9, slot.r * 0.95 + slot.h)
        };
        let px = (px_center - pw * 0.5).clamp(18.0, 1032.0 - pw);
        let py = (py_bottom - ph).max(86.0);

        // Soft glowing selection ring around painted G3 island
        if is_g3 && selected {
            let (rx, ry, rw_h, rh_h) = match isl.id {
                0 => (68.0, 384.0, 360.0, 240.0),
                1 => (284.0, 152.0, 336.0, 250.0),
                2 => (548.0, 392.0, 392.0, 236.0),
                _ => (754.0, 194.0, 294.0, 198.0),
            };
            c.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(rx * k),
                    top: Val::Px(ry * k),
                    width: Val::Px(rw_h * k),
                    height: Val::Px(rh_h * k),
                    border: UiRect::all(Val::Px(4.5 * k)),
                    ..default()
                },
                BackgroundColor(Color::srgba(1.0, 0.878, 0.361, 0.10)),
                BorderColor(Color::srgba(1.0, 0.839, 0.282, 0.86)),
                BorderRadius::all(Val::Px(rh_h * 0.5 * k)),
                bevy::ui::FocusPolicy::Pass,
            ));
        }

        // Invisible clickable hit area over the painted island
        c.spawn((
            Button,
            Action::MathOdyssey(MathOdysseyAction::SelectIsland(isl.id)),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(hx * k),
                top: Val::Px(hy * k),
                width: Val::Px(hw * k),
                height: Val::Px(hh * k),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ));

        let (p_bg, p_bc, p_bw, p_lip, lip_h, title_c, meta_c) = if selected {
            (AMBER_SOFT, AMBER_BRIGHT, 2.8, AMBER_LIP, 4.5, GOLD_TEXT, AMBER)
        } else {
            (IVORY, Color::WHITE, 2.0, IVORY_LIP, 3.5, INK, if done { EMERALD } else { MUTED })
        };
        rect(c, px, py + lip_h, pw, ph, k, p_lip, 18.0);
        c.spawn((
            Button,
            Action::MathOdyssey(MathOdysseyAction::SelectIsland(isl.id)),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(px * k),
                top: Val::Px(py * k),
                width: Val::Px(pw * k),
                height: Val::Px(ph * k),
                border: UiRect::all(Val::Px(p_bw * k)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(p_bg),
            BorderColor(p_bc),
            BorderRadius::all(Val::Px(18.0 * k)),
        ))
        .with_children(|pl| {
            let b_sz = if selected { 40.0 } else { 34.0 };
            let (b_bg, b_bc, b_tc, b_txt) = if selected {
                (AMBER_BRIGHT, Color::WHITE, Color::WHITE, "★".to_string())
            } else if done {
                (EMERALD, Color::WHITE, Color::WHITE, "✓".to_string())
            } else {
                (EMERALD_SOFT, EMERALD, EMERALD_LIP, format!("{}", slot.order_num))
            };
            let badge = bordered_panel(pl, 10.0, (ph - b_sz) * 0.5, b_sz, b_sz, 0.0, 0.0, k, b_bg, b_bc, 1.6, 12.0);
            pl.commands().entity(badge).with_children(|bd| {
                bd.spawn((
                    Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                )).with_children(|cc| {
                    cc.spawn((Text::new(b_txt), TextFont { font: art.font.clone(), font_size: (if selected { 19.0 } else { 16.5 }) * k, ..default() }, TextColor(b_tc)));
                });
            });
            let tx = 10.0 + b_sz + 10.0;
            txt(pl, art, isl.name, tx, if selected { 10.0 } else { 8.0 }, if selected { 18.5 } else { 16.8 }, k, title_c);
            txt(pl, art, status, tx, if selected { 35.0 } else { 32.0 }, if selected { 14.0 } else { 13.2 }, k, meta_c);
        });
    }

    // 5. Bottom-Left Clean How-To-Play Ribbon
    let howto = bevel_panel(c, 20.0, 642.0, 466.0, 56.0, k, IVORY, Color::WHITE, 2.0, IVORY_LIP, 4.0, 20.0);
    c.commands().entity(howto).with_children(|h| {
        rect(h, 10.0, 12.5, 82.0, 35.0, k, EMERALD_LIP, 12.0);
        let hb = bordered_panel(h, 10.0, 9.5, 82.0, 35.0, 0.0, 0.0, k, EMERALD_LIGHT, Color::srgba(1.0, 1.0, 1.0, 0.65), 1.2, 12.0);
        h.commands().entity(hb).with_children(|hc| {
            hc.spawn((
                Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            )).with_children(|cc| {
                cc.spawn((Text::new("怎么玩"), TextFont { font: art.font.clone(), font_size: 15.0 * k, ..default() }, TextColor(Color::WHITE)));
            });
        });
        txt(h, art, "选海岛", 118.0, 16.5, 17.5, k, INK);
        txt(h, art, ">", 190.0, 15.5, 19.0, k, AMBER_BRIGHT);
        txt(h, art, "动手玩", 220.0, 16.5, 17.5, k, INK);
        txt(h, art, ">", 292.0, 15.5, 19.0, k, AMBER_BRIGHT);
        txt(h, art, "闯三关拿星", 322.0, 16.5, 17.5, k, INK);
    });

    // 6. Right Tactile Storybook Expedition Card (1052, 88, 498, 614)
    let isl = &ISLANDS[g.save.selected_island.min(TOTAL_ISLANDS - 1)];
    let sel_def = lesson_def(g.save.selected_lesson.clamp(isl.first_lesson, isl.first_lesson + isl.count - 1));
    let mastered = g.island_mastered(isl.id);
    let isl_order = slots.iter().position(|s| s.island_id == isl.id).map_or(1, |i| i + 1);
    let sel_local = (sel_def.id - isl.first_lesson + 1) as usize;
    let card_w = 498.0;
    let card_h = 614.0;
    let sample = crate::math_odyssey_game::generate_problem(sel_def.id, 0, 0);

    let card = bevel_panel(c, 1052.0, 88.0, card_w, card_h, k, IVORY, Color::WHITE, 2.5, IVORY_LIP, 5.0, 26.0);
    c.commands().entity(card).with_children(|p| {
        // Hero Banner
        let hero_h = 126.0;
        let hero_holder = p
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Px(card_w * k),
                    height: Val::Px(hero_h * k),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(grade_color(isl.grade)),
                BorderRadius {
                    top_left: Val::Px(24.0 * k),
                    top_right: Val::Px(24.0 * k),
                    bottom_left: Val::Px(0.0),
                    bottom_right: Val::Px(0.0),
                },
            ))
            .id();
        p.commands().entity(hero_holder).with_children(|h| {
            if let Some(a) = mo_assets {
                h.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Px(card_w * k),
                        height: Val::Px(hero_h * k),
                        ..default()
                    },
                    ImageNode::new(a.map_hero_canvas.clone()),
                    bevy::ui::FocusPolicy::Pass,
                ));
            }
            pill(h, art, format!("{} · 第 {} 岛", isl.grade.label(), isl_order), 24.0, 18.0, 138.0, 28.0, k, Color::WHITE, Color::WHITE, grade_color(isl.grade), 14.0);
            pill(h, art, format!("{} / {} 关", mastered, isl.count), card_w - 134.0, 18.0, 112.0, 28.0, k, AMBER_SOFT, Color::WHITE, GOLD_TEXT, 14.2);
            txt(h, art, isl.name, 24.0, 56.0, 29.0, k, Color::WHITE);
            rect(h, 24.0, 99.0, card_w - 48.0, 11.0, k, Color::srgba(0.008, 0.227, 0.165, 0.32), 5.5);
            let frac = (mastered as f32 / isl.count.max(1) as f32).clamp(0.0, 1.0);
            if frac > 0.01 {
                rect(h, 24.0, 99.0, (card_w - 48.0) * frac, 11.0, k, Color::srgb(1.0, 0.839, 0.227), 5.5);
            }
        });

        // 3D-bevel Level Tiles (5 cols)
        let cols = 5usize;
        let rows = (isl.count as usize).div_ceil(cols);
        let tile_gap = 10.0;
        let tile_w = (card_w - 48.0 - (cols - 1) as f32 * tile_gap) / cols as f32;
        let tile_h = if rows >= 3 { 36.0 } else { 46.0 };
        let grid_y0 = hero_h + 18.0;
        for i in 0..isl.count {
            let lid = isl.first_lesson + i;
            let col = i as usize % cols;
            let row = i as usize / cols;
            let tx = 24.0 + col as f32 * (tile_w + tile_gap);
            let ty = grid_y0 + row as f32 * (tile_h + if rows >= 3 { 8.0 } else { 10.0 });
            let is_cur = lid == sel_def.id;
            let st = g.lesson_stars(lid);
            let (bg, bc, lip, tc, lbl) = if is_cur {
                (AMBER_BRIGHT, Color::srgb(1.0, 0.941, 0.753), AMBER_LIP, Color::WHITE, format!("{}", i + 1))
            } else if st > 0 {
                (EMERALD_SOFT, Color::srgb(0.431, 0.863, 0.686), Color::srgb(0.439, 0.808, 0.659), EMERALD_LIP, format!("{}✓", i + 1))
            } else {
                (STONE_BG, STONE_EDGE, STONE_LIP, MUTED, format!("{}", i + 1))
            };
            rect(p, tx, ty + 3.5, tile_w, tile_h, k, lip, 14.0);
            mo_btn(p, art, lbl, MathOdysseyAction::SelectIslandLesson(lid), tx, ty, tile_w, tile_h, k, bg, bc, tc, if rows >= 3 { 16.0 } else { 19.0 }, 14.0);
        }

        // Fresh V5 Picture-Book Preview Box (ZERO overlap!)
        let focus_y = if rows >= 3 { grid_y0 + 138.0 } else { grid_y0 + 122.0 };
        let focus_h = if rows >= 3 { 236.0 } else { 252.0 };
        let focus = bordered_panel(p, 24.0, focus_y, card_w - 48.0, focus_h, 0.0, 0.0, k, Color::srgb(0.973, 0.988, 1.0), Color::srgb(0.831, 0.886, 0.941), 2.0, 20.0);
        p.commands().entity(focus).with_children(|f| {
            let title_str = format!("第 {} 关 · {}", sel_local, kid_lesson_title(&sel_def).split('（').next().unwrap_or(sel_def.title));
            txt_wrap(f, art, title_str, 18.0, 14.0, 316.0, 19.5, k, INK);
            let tag_w = (est_text_w(sel_def.model_name, 12.5) + 22.0).clamp(80.0, 132.0);
            pill(f, art, sel_def.model_name, card_w - 48.0 - 18.0 - tag_w, 13.0, tag_w, 26.0, k, BLUE_SOFT, Color::srgb(0.690, 0.839, 1.0), BLUE, 12.2);

            let prev_w = V5_PREV_CW as f32;
            let prev_h = V5_PREV_CH as f32;
            let prev_x = ((card_w - 48.0) - prev_w) * 0.5;
            let prev_y = 50.0;
            let pv = f
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(prev_x * k),
                        top: Val::Px(prev_y * k),
                        width: Val::Px(prev_w * k),
                        height: Val::Px(prev_h * k),
                        border: UiRect::all(Val::Px(1.8 * k)),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.945, 0.980, 0.925)),
                    BorderColor(Color::srgb(0.714, 0.863, 0.596)),
                    BorderRadius::all(Val::Px(16.0 * k)),
                ))
                .id();
            f.commands().entity(pv).with_children(|v| {
                // Layer 1: matching painted WebP backdrop for SeatReplace / PerimeterShift
                if let Some(a) = mo_assets {
                    if sel_def.visual_kind == VisualKind::SeatReplace {
                        v.spawn((
                            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(prev_w * k), height: Val::Px(prev_h * k), ..default() },
                            ImageNode::new(a.farm_bg.clone()),
                            bevy::ui::FocusPolicy::Pass,
                        ));
                    } else if sel_def.visual_kind == VisualKind::PerimeterShift {
                        v.spawn((
                            Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(prev_w * k), height: Val::Px(prev_h * k), ..default() },
                            ImageNode::new(a.garden_bg.clone()),
                            bevy::ui::FocusPolicy::Pass,
                        ));
                    }
                    // Layer 2: foreground preview canvas
                    v.spawn((
                        Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(prev_w * k), height: Val::Px(prev_h * k), ..default() },
                        ImageNode::new(a.map_preview_canvas.clone()),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                }
                let init_labels = {
                    let mut tmp = Canvas2D::new(V5_PREV_CW, V5_PREV_CH);
                    math_canvas::render_map_preview_v5(&mut tmp, &sel_def, &sample)
                };
                v.spawn((
                    MoMapPreviewLabelLayer { scale: k },
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Px(prev_w * k),
                        height: Val::Px(prev_h * k),
                        ..default()
                    },
                    bevy::ui::FocusPolicy::Pass,
                ))
                .with_children(|layer| {
                    spawn_canvas_labels(layer, art, &init_labels, k);
                });
            });

            txt_wrap(f, art, kid_story_hook(&sel_def, &sample), 18.0, prev_y + prev_h + 14.0, card_w - 84.0, 15.8, k, MUTED);
        });

        // Giant Friendly Primary CTA Button
        let cta_y = card_h - 78.0;
        rect(p, 24.0, cta_y + 5.5, card_w - 48.0, 60.0, k, AMBER_LIP, 20.0);
        mo_btn(
            p,
            art,
            format!("▶ 开始玩第 {} 关！", sel_local),
            MathOdysseyAction::EnterLesson(sel_def.id),
            24.0,
            cta_y,
            card_w - 48.0,
            60.0,
            k,
            AMBER_BRIGHT,
            Color::srgba(1.0, 0.941, 0.769, 0.90),
            Color::WHITE,
            22.0,
            20.0,
        );
    });
}

// =========================================================================
// Screen 2: Lesson (4-Step Learning Loop)
// =========================================================================

fn spawn_lesson_ui(c: &mut ChildSpawnerCommands, art: &Art, mo_assets: Option<&MathOdysseyAssets>, g: &MathOdysseyGame, k: f32) {
    let def = lesson_def(g.active_lesson);
    let isl = &ISLANDS[def.island];
    let local_no = (def.id - isl.first_lesson + 1) as usize;
    let is_play = matches!(g.step, LessonStep::VisualDiscover | LessonStep::MnemonicCard);

    // Ultra-clean V5 Kid-Friendly Top Bar (1536×60)
    let top = bevel_panel(c, 16.0, 12.0, 1536.0, 60.0, k, IVORY, Color::WHITE, 2.2, IVORY_LIP, 4.0, 20.0);
    c.commands().entity(top).with_children(|t| {
        rect(t, 12.0, 11.5, 146.0, 44.0, k, STONE_LIP, 14.0);
        mo_btn(t, art, "← 返回海岛", MathOdysseyAction::GoMap, 12.0, 8.0, 146.0, 44.0, k, STONE_BG, STONE_EDGE, INK, 17.0, 14.0);
        txt(t, art, format!("第 {} 关 · {}", local_no, kid_lesson_title(&def)), 178.0, 17.0, 20.5, k, INK);

        // Simplified 2-Beat Game Loop Pill Track
        let tx = 674.0;
        let track = bordered_panel(t, tx, 7.0, 396.0, 46.0, 0.0, 0.0, k, Color::srgb(0.949, 0.961, 0.976), Color::srgb(0.878, 0.902, 0.933), 1.6, 23.0);
        t.commands().entity(track).with_children(|tr| {
            if is_play {
                rect(tr, 4.0, 6.0, 184.0, 39.0, k, BLUE_LIP, 19.0);
                mo_btn(tr, art, "1 动手玩一玩", MathOdysseyAction::SetLessonStep(LessonStep::VisualDiscover), 4.0, 3.0, 184.0, 39.0, k, BLUE, Color::srgb(0.667, 0.831, 1.0), Color::WHITE, 17.0, 19.0);
                txt(tr, art, "→", 191.0, 11.5, 14.0, k, MUTED);
                mo_btn(tr, art, "2 闯关拿三星", MathOdysseyAction::SetLessonStep(LessonStep::TransferDrill), 206.0, 3.0, 184.0, 39.0, k, Color::NONE, Color::NONE, MUTED, 17.0, 19.0);
            } else {
                mo_btn(tr, art, "✓ 动手玩一玩", MathOdysseyAction::SetLessonStep(LessonStep::VisualDiscover), 4.0, 3.0, 184.0, 39.0, k, EMERALD_SOFT, EMERALD, EMERALD_LIP, 16.5, 19.0);
                txt(tr, art, "→", 191.0, 11.5, 14.0, k, MUTED);
                rect(tr, 206.0, 6.0, 184.0, 39.0, k, AMBER_LIP, 19.0);
                mo_btn(tr, art, "2 闯关拿三星", MathOdysseyAction::SetLessonStep(LessonStep::TransferDrill), 206.0, 3.0, 184.0, 39.0, k, AMBER_BRIGHT, Color::srgb(1.0, 0.910, 0.659), Color::WHITE, 17.0, 19.0);
            }
        });

        // Clickable 3-Stage Star Pills on Challenge screens
        if !is_play {
            let sp = bordered_panel(t, 1140.0, 9.0, 238.0, 42.0, 0.0, 0.0, k, AMBER_SOFT, Color::srgb(1.0, 0.824, 0.431), 1.8, 21.0);
            t.commands().entity(sp).with_children(|st| {
                let active_v = if g.step == LessonStep::MotherPractice { 1 } else { g.transfer_idx.clamp(1, 3) };
                for idx in 1u8..=3u8 {
                    let done = g.transfer_done[(idx - 1) as usize];
                    let active = active_v == idx;
                    let bx = 10.0 + (idx - 1) as f32 * 74.0;
                    let (bg, bc, tc, lbl) = if done {
                        (EMERALD, Color::WHITE, Color::WHITE, format!("★{idx}"))
                    } else if active {
                        (AMBER_BRIGHT, Color::WHITE, Color::WHITE, format!("第{idx}关"))
                    } else {
                        (STONE_BG, STONE_EDGE, MUTED, format!("第{idx}关"))
                    };
                    mo_btn(st, art, lbl, MathOdysseyAction::SelectVariation(idx), bx, 6.0, 68.0, 28.0, k, bg, bc, tc, 13.5, 14.0);
                }
            });
        }

        // Right Secret Tip Button
        rect(t, 1392.0, 11.5, 130.0, 44.0, k, Color::srgb(0.894, 0.745, 0.439), 14.0);
        mo_btn(t, art, "小秘诀", MathOdysseyAction::ToggleSecretModal, 1392.0, 8.0, 130.0, 44.0, k, AMBER_SOFT, AMBER_BRIGHT, GOLD_TEXT, 17.5, 14.0);
    });

    if is_play {
        spawn_lesson_visual_step(c, art, mo_assets, g, &def, k);
    } else {
        spawn_lesson_quiz_step(c, art, mo_assets, g, &def, k);
    }

    // Optional Lightweight Secret Tip Modal
    if g.show_secret_modal || g.step == LessonStep::MnemonicCard {
        spawn_secret_modal(c, art, &def, k);
    }
}

fn spawn_secret_modal(c: &mut ChildSpawnerCommands, art: &Art, def: &LessonDef, k: f32) {
    // Soft translucent backdrop
    c.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            width: Val::Px(DESIGN_W * k),
            height: Val::Px(DESIGN_H * k),
            ..default()
        },
        BackgroundColor(Color::srgba(0.118, 0.173, 0.267, 0.42)),
    ));
    let card = bevel_panel(c, 364.0, 148.0, 840.0, 424.0, k, IVORY, AMBER_BRIGHT, 3.0, AMBER_LIP, 7.0, 28.0);
    c.commands().entity(card).with_children(|p| {
        pill(p, art, format!("{} · 猫头鹰老师的小秘诀", def.grade.label()), 34.0, 28.0, 260.0, 32.0, k, AMBER_SOFT, AMBER_BRIGHT, GOLD_TEXT, 14.5);
        txt(p, art, def.model_name, 34.0, 76.0, 26.0, k, INK);

        let mn = bordered_panel(p, 34.0, 130.0, 772.0, 110.0, 0.0, 0.0, k, AMBER_SOFT, AMBER_BRIGHT, 2.2, 18.0);
        p.commands().entity(mn).with_children(|m| {
            txt_wrap(m, art, def.mnemonic, 26.0, 22.0, 720.0, 21.0, k, GOLD_TEXT);
        });

        let pf = bordered_panel(p, 34.0, 258.0, 772.0, 68.0, 0.0, 0.0, k, CORAL_SOFT, CORAL, 1.8, 16.0);
        p.commands().entity(pf).with_children(|m| {
            txt_wrap(m, art, format!("小心别踩坑：{}", def.pitfall), 24.0, 18.0, 724.0, 16.5, k, CORAL_LIP);
        });

        let close_action = MathOdysseyAction::ToggleSecretModal;
        rect(p, 240.0, 348.5, 360.0, 56.0, k, EMERALD_LIP, 18.0);
        mo_btn(p, art, "记住啦，继续玩！", close_action, 240.0, 343.0, 360.0, 56.0, k, EMERALD, Color::srgb(0.643, 0.941, 0.808), Color::WHITE, 20.5, 18.0);
    });
}

fn spawn_owl_bubble_card(c: &mut ChildSpawnerCommands, art: &Art, mo_assets: Option<&MathOdysseyAssets>, x: f32, y: f32, w: f32, h: f32, msg: String, happy: bool, k: f32) {
    let card = bevel_panel(c, x, y, w, h, k, IVORY, Color::WHITE, 2.4, IVORY_LIP, 5.0, 24.0);
    c.commands().entity(card).with_children(|p| {
        if let Some(a) = mo_assets {
            let tex = if happy { a.owl_happy.clone() } else { a.owl_normal.clone() };
            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(12.0 * k),
                    top: Val::Px(18.0 * k),
                    width: Val::Px(90.0 * k),
                    height: Val::Px(90.0 * k),
                    ..default()
                },
                ImageNode::new(tex),
                bevy::ui::FocusPolicy::Pass,
            ));
        }
        pill(p, art, "猫头鹰老师", 14.0, h - 34.0, 86.0, 24.0, k, AMBER_SOFT, AMBER_BRIGHT, GOLD_TEXT, 12.0);
        let bub = bordered_panel(p, 112.0, 18.0, w - 130.0, h - 36.0, 0.0, 0.0, k, BLUE_SOFT, Color::srgb(0.714, 0.855, 1.0), 2.0, 18.0);
        p.commands().entity(bub).with_children(|b| {
            txt_wrap(b, art, msg, 18.0, 18.0, w - 164.0, 18.8, k, INK);
        });
    });
}

fn spawn_lesson_visual_step(c: &mut ChildSpawnerCommands, art: &Art, mo_assets: Option<&MathOdysseyAssets>, g: &MathOdysseyGame, def: &LessonDef, k: f32) {
    let solved = g.is_visual_solved();
    let is_seat = def.visual_kind == VisualKind::SeatReplace;
    let is_peri = def.visual_kind == VisualKind::PerimeterShift;

    // Left 66% Storybook Interactive Stage (20, 88, 1008, 612)
    let sx = 20.0;
    let sy = 88.0;
    let sw = 1008.0;
    let sh = 612.0;
    let frame = bevel_panel(c, sx, sy, sw, sh, k, IVORY, Color::WHITE, 3.0, IVORY_LIP, 6.0, 28.0);
    c.commands().entity(frame).with_children(|f| {
        let inner = f
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(10.0 * k),
                    top: Val::Px(10.0 * k),
                    width: Val::Px(LESSON_CW as f32 * k),
                    height: Val::Px(LESSON_CH as f32 * k),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.957, 0.980, 0.922)),
                BorderRadius::all(Val::Px(22.0 * k)),
            ))
            .id();
        f.commands().entity(inner).with_children(|st| {
            // Layer 1: Approved Pixar hand-painted WebP backdrop (farm / garden)
            if let Some(a) = mo_assets {
                if is_seat {
                    st.spawn((
                        Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(LESSON_CW as f32 * k), height: Val::Px(LESSON_CH as f32 * k), ..default() },
                        ImageNode::new(a.farm_bg.clone()),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                    // Gentle sunlit meadow veil so foreground bunnies & chicks pop crisply
                    st.spawn((
                        Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(LESSON_CH as f32 * 0.34 * k), width: Val::Px(LESSON_CW as f32 * k), height: Val::Px(LESSON_CH as f32 * 0.66 * k), ..default() },
                        BackgroundColor(Color::srgba(1.0, 1.0, 0.94, 0.10)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                } else if is_peri {
                    st.spawn((
                        Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(LESSON_CW as f32 * k), height: Val::Px(LESSON_CH as f32 * k), ..default() },
                        ImageNode::new(a.garden_bg.clone()),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                }

                // Layer 2: Live anti-aliased dynamic foreground canvas
                st.spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(LESSON_CW as f32 * k), height: Val::Px(LESSON_CH as f32 * k), ..default() },
                    ImageNode::new(a.lesson_canvas.clone()),
                    bevy::ui::FocusPolicy::Pass,
                ));
            }

            // Layer 3: Live Canvas Labels
            let init_labels = {
                let mut tmp = Canvas2D::new(LESSON_CW, LESSON_CH);
                let ctx = ModelRenderCtx {
                    prog: g.visual_progress,
                    clock: g.clock,
                    alt: g.alt_variant,
                    mini: false,
                    transparent_bg: is_seat || is_peri,
                    hide_answer: false,
                    seat_is_chick: &g.seat_is_chick,
                    seat_pop_idx: g.seat_pop_idx,
                    seat_pop_timer: g.seat_pop_timer,
                    seat_pop_delta: g.seat_pop_delta,
                    dog_run_t: g.dog_run_t,
                };
                math_canvas::render_model_v5(&mut tmp, def, &g.current_problem, &ctx)
            };
            st.spawn((
                MoLessonLabelLayer { scale: k },
                Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(LESSON_CW as f32 * k), height: Val::Px(LESSON_CH as f32 * k), ..default() },
                bevy::ui::FocusPolicy::Pass,
            ))
            .with_children(|layer| {
                spawn_canvas_labels(layer, art, &init_labels, k);
            });

            // Top Goal Banner inside Stage
            let goal_txt = if is_seat {
                let (total, _, _, _, target, _) = g.seat_counts();
                format!("目标：{total} 只小动物，一共 {target} 条腿")
            } else if is_peri {
                if g.alt_variant {
                    "推推绿底板，数数多出哪 2 根红竖木板！".into()
                } else {
                    "拖动绿木板和红木板，拼成完整花园！".into()
                }
            } else {
                format!("动手试试：{}", kid_story_hook(def, &g.current_problem))
            };
            let gb_col = if is_peri { EMERALD } else { AMBER_BRIGHT };
            let gb = bordered_panel(st, 198.0, 18.0, 592.0, 54.0, 0.0, 0.0, k, IVORY, gb_col, 3.0, 27.0);
            st.commands().entity(gb).with_children(|gbox| {
                gbox.spawn(Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() })
                    .with_children(|cc| {
                        cc.spawn((Text::new(goal_txt), TextFont { font: art.font.clone(), font_size: 22.0 * k, ..default() }, TextColor(INK)));
                    });
            });

            // Bottom Tactile 3-Button Control Dock inside Stage
            let dock = bordered_panel(st, 48.0, LESSON_CH as f32 - 80.0, LESSON_CW as f32 - 96.0, 66.0, 0.0, 0.0, k, Color::srgba(1.0, 0.996, 0.973, 0.95), Color::WHITE, 2.2, 22.0);
            st.commands().entity(dock).with_children(|dk| {
                if is_seat {
                    rect(dk, 14.0, 14.0, 198.0, 44.0, k, STONE_LIP, 15.0);
                    mo_btn(dk, art, "全变小兔", MathOdysseyAction::ResetVisualToy, 14.0, 10.0, 198.0, 44.0, k, IVORY, STONE_EDGE, INK, 18.5, 15.0);
                    rect(dk, 228.0, 13.5, 434.0, 46.0, k, BLUE_LIP, 16.0);
                    mo_btn(dk, art, "帮我点一只（小兔变小鸡 -2腿）", MathOdysseyAction::StepVisualOnce, 228.0, 9.0, 434.0, 46.0, k, BLUE, Color::srgb(0.690, 0.839, 1.0), Color::WHITE, 18.8, 16.0);
                    rect(dk, 678.0, 14.0, 200.0, 44.0, k, STONE_LIP, 15.0);
                    mo_btn(dk, art, "重来一次", MathOdysseyAction::ResetVisualToy, 678.0, 10.0, 200.0, 44.0, k, IVORY, STONE_EDGE, INK, 18.5, 15.0);
                } else if is_peri {
                    rect(dk, 14.0, 13.5, 260.0, 46.0, k, BLUE_LIP, 16.0);
                    mo_btn(dk, art, "一步步帮我推", MathOdysseyAction::StepVisualOnce, 14.0, 9.0, 260.0, 46.0, k, BLUE, Color::srgb(0.690, 0.839, 1.0), Color::WHITE, 19.0, 16.0);
                    rect(dk, 292.0, 13.5, 300.0, 46.0, k, EMERALD_LIP, 16.0);
                    mo_btn(dk, art, "一键拼完整长方形", MathOdysseyAction::CompleteVisualInstant, 292.0, 9.0, 300.0, 46.0, k, EMERALD, Color::srgb(0.596, 0.910, 0.776), Color::WHITE, 19.0, 16.0);
                    rect(dk, 610.0, 14.0, 268.0, 44.0, k, STONE_LIP, 16.0);
                    mo_btn(dk, art, if g.alt_variant { "切回阶梯花园" } else { "看看凹字花园" }, MathOdysseyAction::ToggleAltVariant, 610.0, 10.0, 268.0, 44.0, k, IVORY, STONE_EDGE, INK, 18.5, 16.0);
                } else {
                    rect(dk, 14.0, 13.5, 260.0, 46.0, k, BLUE_LIP, 16.0);
                    mo_btn(dk, art, "一步步演示", MathOdysseyAction::StepVisualOnce, 14.0, 9.0, 260.0, 46.0, k, BLUE, Color::srgb(0.690, 0.839, 1.0), Color::WHITE, 19.0, 16.0);
                    rect(dk, 292.0, 13.5, 300.0, 46.0, k, EMERALD_LIP, 16.0);
                    mo_btn(dk, art, "一键看完结果", MathOdysseyAction::CompleteVisualInstant, 292.0, 9.0, 300.0, 46.0, k, EMERALD, Color::srgb(0.596, 0.910, 0.776), Color::WHITE, 19.0, 16.0);
                    rect(dk, 610.0, 14.0, 268.0, 44.0, k, STONE_LIP, 16.0);
                    mo_btn(dk, art, "换一种玩法", MathOdysseyAction::ToggleAltVariant, 610.0, 10.0, 268.0, 44.0, k, IVORY, STONE_EDGE, INK, 18.5, 16.0);
                }
            });
        });
    });

    // Right 32% Minimal Kid-Friendly Guidance Column (ONLY 3 CLEAN CARDS!)
    let rx = 1048.0;
    let rw = 500.0;

    // Card 1: Owl Teacher + 1 Short Friendly Bubble
    spawn_owl_bubble_card(c, art, mo_assets, rx, 88.0, rw, 154.0, kid_owl_speech(def, g), solved, k);

    // Card 2: Giant Live Visual Counter Card
    let dash = bevel_panel(c, rx, 260.0, rw, 272.0, k, IVORY, Color::WHITE, 2.4, IVORY_LIP, 5.0, 24.0);
    c.commands().entity(dash).with_children(|p| {
        if is_seat {
            let (total, bunnies, chicks, cur, target, diff) = g.seat_counts();
            txt(p, art, "脚丫计数器", 24.0, 18.0, 21.0, k, INK);
            pill(p, art, format!("一共 {total} 只"), rw - 134.0, 14.0, 110.0, 28.0, k, BLUE_SOFT, Color::srgb(0.714, 0.855, 1.0), BLUE, 14.0);

            let bb = bordered_panel(p, 22.0, 56.0, 220.0, 82.0, 0.0, 0.0, k, BLUE_SOFT, Color::srgb(0.659, 0.831, 1.0), 2.2, 18.0);
            p.commands().entity(bb).with_children(|b| {
                txt(b, art, "小兔", 26.0, 14.0, 17.5, k, MUTED);
                txt(b, art, format!("{bunnies} 只"), 26.0, 40.0, 28.5, k, BLUE);
                txt(b, art, "4条腿", 142.0, 26.0, 14.0, k, BLUE);
            });
            let cb = bordered_panel(p, 258.0, 56.0, 220.0, 82.0, 0.0, 0.0, k, EMERALD_SOFT, Color::srgb(0.573, 0.886, 0.753), 2.2, 18.0);
            p.commands().entity(cb).with_children(|b| {
                txt(b, art, "小鸡", 26.0, 14.0, 17.5, k, MUTED);
                txt(b, art, format!("{chicks} 只"), 26.0, 40.0, 28.5, k, EMERALD_LIP);
                txt(b, art, "2条腿", 142.0, 26.0, 14.0, k, EMERALD_LIP);
            });

            p.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(24.0 * k),
                    top: Val::Px(150.0 * k),
                    width: Val::Px((rw - 48.0) * k),
                    height: Val::Px(28.0 * k),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            )).with_children(|cc| {
                cc.spawn((
                    Text::new(format!("现在 {cur} 条腿  /  目标 {target} 条腿")),
                    TextFont { font: art.font.clone(), font_size: 18.8 * k, ..default() },
                    TextColor(if solved { EMERALD_LIP } else { INK }),
                ));
            });
            let bar_w = rw - 48.0;
            let max_legs = (total as f32 * g.current_problem.visual_params[2].max(4) as f32).max(1.0);
            let goal_f = (target as f32 / max_legs).clamp(0.05, 0.95);
            let cur_f = (cur as f32 / max_legs).clamp(0.0, 1.0);
            rect(p, 24.0, 186.0, bar_w, 26.0, k, Color::srgb(0.925, 0.941, 0.965), 13.0);
            if cur_f > goal_f {
                rect(p, 24.0, 186.0, bar_w * cur_f, 26.0, k, CORAL, 13.0);
            }
            rect(p, 24.0, 186.0, bar_w * cur_f.min(goal_f), 26.0, k, EMERALD, 13.0);
            rect(p, 24.0 + bar_w * goal_f - 2.0, 180.0, 4.0, 38.0, k, INK, 2.0);

            let (s_bg, s_bc, s_tc, s_txt) = if solved {
                (EMERALD_SOFT, EMERALD, EMERALD_LIP, format!("刚刚好 {target} 条腿！找到答案啦!"))
            } else if cur > target {
                let ex = cur - target;
                (CORAL_SOFT, Color::srgb(1.0, 0.659, 0.698), CORAL_LIP, format!("还多 {ex} 条腿，再点 {} 只小兔!", ex / diff))
            } else {
                let sh = target - cur;
                (BLUE_SOFT, BLUE, BLUE_LIP, format!("少了 {sh} 条腿，点 {} 只小鸡变回小兔!", sh / diff))
            };
            pill(p, art, s_txt, 24.0, 222.0, bar_w, 40.0, k, s_bg, s_bc, s_tc, 18.0);
        } else if is_peri {
            let pw = g.current_problem.visual_params[0].max(8);
            let ph = g.current_problem.visual_params[1].max(6);
            let tg = (g.visual_progress * 2.0).clamp(0.0, 1.0);
            let tr = ((g.visual_progress - 0.5) * 2.0).clamp(0.0, 1.0);
            txt(p, art, "花园一圈有多长", 24.0, 18.0, 21.0, k, INK);
            pill(p, art, "木板长度一点没变", rw - 178.0, 14.0, 154.0, 28.0, k, EMERALD_SOFT, EMERALD, EMERALD_LIP, 14.0);

            txt(p, art, "顶 + 底", 26.0, 68.0, 18.0, k, INK);
            rect(p, 118.0, 66.0, 210.0, 26.0, k, EMERALD_SOFT, 13.0);
            rect(p, 118.0, 66.0, 100.0, 26.0, k, EMERALD, 12.0);
            if tg > 0.05 {
                rect(p, 224.0, 66.0, (100.0 * tg).max(12.0), 26.0, k, EMERALD, 12.0);
            }
            txt(p, art, if tg >= 0.85 { format!("{pw} + {pw}") } else { format!("{pw} + ?") }, 344.0, 66.0, 19.5, k, EMERALD_LIP);

            txt(p, art, "左 + 右", 26.0, 124.0, 18.0, k, INK);
            rect(p, 118.0, 122.0, 210.0, 26.0, k, CORAL_SOFT, 13.0);
            rect(p, 118.0, 122.0, 74.0, 26.0, k, CORAL, 12.0);
            if tr > 0.05 {
                rect(p, 198.0, 122.0, (74.0 * tr).max(12.0), 26.0, k, CORAL, 12.0);
            }
            txt(p, art, if tr >= 0.85 { format!("{ph} + {ph}") } else { format!("{ph} + ?") }, 344.0, 122.0, 19.5, k, CORAL_LIP);

            let extra = if g.alt_variant { (ph / 3).max(2) * 2 } else { 0 };
            let ans = (pw + ph) * 2 + extra;
            let eq = bordered_panel(p, 22.0, 174.0, rw - 44.0, 80.0, 0.0, 0.0, k, EMERALD_SOFT, EMERALD, 2.4, 18.0);
            p.commands().entity(eq).with_children(|e| {
                txt(e, art, if solved { "拼成完整长方形，一圈是：" } else { "把台阶推出去看看变成什么？" }, 118.0, 12.0, 16.0, k, EMERALD_LIP);
                let formula = if solved {
                    if extra > 0 { format!("({pw} + {ph}) × 2 + {extra} = {ans} 米") } else { format!("({pw} + {ph}) × 2 = {ans} 米") }
                } else {
                    format!("({pw} + {ph}) × 2 = ?")
                };
                txt(e, art, formula, if extra > 0 && solved { 62.0 } else { 104.0 }, 39.0, 24.0, k, Color::srgb(0.031, 0.424, 0.275));
            });
        } else {
            txt(p, art, def.model_name, 24.0, 20.0, 21.0, k, INK);
            pill(p, art, def.grade.label(), rw - 110.0, 16.0, 86.0, 28.0, k, grade_soft(def.grade), grade_color(def.grade), grade_color(def.grade), 14.0);
            txt(p, art, format!("探索进度：{}%", (g.visual_progress * 100.0).round() as i32), 24.0, 74.0, 18.5, k, MUTED);
            let bar_w = rw - 48.0;
            rect(p, 24.0, 112.0, bar_w, 26.0, k, Color::srgb(0.925, 0.941, 0.965), 13.0);
            rect(p, 24.0, 112.0, (bar_w * g.visual_progress).max(16.0), 26.0, k, if solved { EMERALD } else { BLUE }, 13.0);
            let eq = bordered_panel(p, 22.0, 166.0, rw - 44.0, 86.0, 0.0, 0.0, k, EMERALD_SOFT, EMERALD, 2.2, 18.0);
            p.commands().entity(eq).with_children(|e| {
                txt_wrap(e, art, if solved { format!("发现啦：{}", def.mnemonic) } else { "点左边的「一步步演示」看看秘密怎么变出来！".into() }, 18.0, 16.0, rw - 80.0, 16.5, k, EMERALD_LIP);
            });
        }
    });

    // Card 3: One-line Golden Secret + Giant 3D CTA
    let cta_card = bevel_panel(c, rx, 550.0, rw, 150.0, k, AMBER_SOFT, AMBER_BRIGHT, 2.4, Color::srgb(0.886, 0.698, 0.337), 5.0, 24.0);
    c.commands().entity(cta_card).with_children(|p| {
        txt(p, art, format!("★ {}", kid_short_secret(def)), 22.0, 20.0, 18.5, k, GOLD_TEXT);
        let (btn_bg, btn_lip, btn_bc, btn_lbl) = if solved {
            (EMERALD, EMERALD_LIP, Color::srgb(0.643, 0.941, 0.808), "我玩懂啦！去闯三关  →")
        } else {
            (AMBER_BRIGHT, AMBER_LIP, Color::srgb(1.0, 0.941, 0.769), if is_peri { "太神奇了！去闯三关  →" } else { "我玩懂啦！去闯三关  →" })
        };
        rect(p, 20.0, 70.0, rw - 40.0, 66.0, k, btn_lip, 20.0);
        mo_btn(p, art, btn_lbl, MathOdysseyAction::NextStepOrVariation, 20.0, 64.0, rw - 40.0, 66.0, k, btn_bg, btn_bc, Color::WHITE, 22.0, 20.0);
    });
}

fn spawn_lesson_quiz_step(c: &mut ChildSpawnerCommands, art: &Art, mo_assets: Option<&MathOdysseyAssets>, g: &MathOdysseyGame, def: &LessonDef, k: f32) {
    let p = &g.current_problem;
    let hide_answer = !g.show_hint && g.chosen_option.is_none();

    // Left 48% Story Picture Stage (20, 88, 742, 612)
    let lw = 742.0;
    let lh = 612.0;
    let lcard = bevel_panel(c, 20.0, 88.0, lw, lh, k, IVORY, Color::WHITE, 3.0, IVORY_LIP, 6.0, 28.0);
    c.commands().entity(lcard).with_children(|b| {
        let stage = b
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(10.0 * k),
                    top: Val::Px(10.0 * k),
                    width: Val::Px(QUIZ_CW as f32 * k),
                    height: Val::Px(QUIZ_CH as f32 * k),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.369, 0.776, 0.910)),
                BorderRadius::all(Val::Px(22.0 * k)),
            ))
            .id();
        b.commands().entity(stage).with_children(|v| {
            if let Some(a) = mo_assets {
                v.spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(QUIZ_CW as f32 * k), height: Val::Px(QUIZ_CH as f32 * k), ..default() },
                    ImageNode::new(a.quiz_canvas.clone()),
                    bevy::ui::FocusPolicy::Pass,
                ));
            }
            let init_labels = {
                let mut tmp = Canvas2D::new(QUIZ_CW, QUIZ_CH);
                let ctx = ModelRenderCtx {
                    prog: if hide_answer { 0.45 } else { 1.0 },
                    clock: g.clock,
                    alt: g.alt_variant,
                    mini: false,
                    transparent_bg: false,
                    hide_answer,
                    seat_is_chick: &g.seat_is_chick,
                    seat_pop_idx: None,
                    seat_pop_timer: 0.0,
                    seat_pop_delta: 0,
                    dog_run_t: 0.0,
                };
                math_canvas::render_model_v5(&mut tmp, def, p, &ctx)
            };
            v.spawn((
                MoLessonLabelLayer { scale: k },
                Node { position_type: PositionType::Absolute, left: Val::Px(0.0), top: Val::Px(0.0), width: Val::Px(QUIZ_CW as f32 * k), height: Val::Px(QUIZ_CH as f32 * k), ..default() },
                bevy::ui::FocusPolicy::Pass,
            ))
            .with_children(|layer| {
                spawn_canvas_labels(layer, art, &init_labels, k);
            });

            let tag = if def.visual_kind == VisualKind::SeatReplace && p.variation_idx == 2 {
                "★ 举一反三 · 公园划船".to_string()
            } else {
                format!("★ {}", p.variation_label)
            };
            pill(v, art, tag, (QUIZ_CW as f32 - 310.0) * 0.5, 16.0, 310.0, 42.0, k, IVORY, BLUE, BLUE_LIP, 18.0);
        });

        // Bottom Helper Strip inside Left Card
        let hbar = bordered_panel(b, 26.0, lh - 92.0, lw - 52.0, 72.0, 0.0, 0.0, k, Color::srgba(1.0, 0.996, 0.973, 0.97), Color::WHITE, 2.2, 20.0);
        b.commands().entity(hbar).with_children(|hb| {
            rect(hb, 12.0, 16.0, 214.0, 44.0, k, Color::srgb(0.886, 0.714, 0.361), 15.0);
            mo_btn(hb, art, if g.show_hint { "收起提示" } else { "画图帮我想一想" }, MathOdysseyAction::ToggleHint, 12.0, 12.0, 214.0, 44.0, k, AMBER_SOFT, AMBER_BRIGHT, GOLD_TEXT, 17.5, 15.0);
            if let Some(a) = mo_assets {
                hb.spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Px(240.0 * k), top: Val::Px(11.0 * k), width: Val::Px(50.0 * k), height: Val::Px(50.0 * k), ..default() },
                    ImageNode::new(a.owl_normal.clone()),
                    bevy::ui::FocusPolicy::Pass,
                ));
            }
            txt_wrap(hb, art, kid_challenge_analogy(def, p), 300.0, 22.0, lw - 372.0, 16.5, k, INK);
        });
    });

    // Right 48% Big Clear Challenge Panel (782, 88, 766, 612)
    let rx = 782.0;
    let rw = 766.0;

    // Question Card
    let qcard = bevel_panel(c, rx, 88.0, rw, 170.0, k, IVORY, Color::WHITE, 2.8, IVORY_LIP, 5.0, 26.0);
    c.commands().entity(qcard).with_children(|q| {
        let vl_w = (est_text_w(&p.variation_label, 14.5) + 34.0).clamp(180.0, 320.0);
        pill(q, art, &p.variation_label, 26.0, 18.0, vl_w, 30.0, k, BLUE_SOFT, Color::srgb(0.667, 0.831, 1.0), BLUE, 14.5);
        txt_wrap(q, art, &p.prompt, 26.0, 62.0, rw - 52.0, 21.5, k, INK);
    });

    // 2×2 Giant 3D Candy Option Buttons
    let letters = ["A", "B", "C", "D"];
    let ow = 372.0;
    let oh = 84.0;
    let gap = 22.0;
    let oy0 = 280.0;
    for (i, opt) in p.options.iter().enumerate() {
        let col = i % 2;
        let row = i / 2;
        let ox = rx + col as f32 * (ow + gap);
        let oy = oy0 + row as f32 * (oh + 20.0);
        let picked = g.chosen_option == Some(i);
        let is_right = i == p.correct_idx;
        let (bg, lip, bc, tc, suffix) = if picked && is_right {
            (EMERALD, EMERALD_LIP, Color::srgb(0.643, 0.941, 0.808), Color::WHITE, "  ✓")
        } else if picked {
            (CORAL_SOFT, CORAL_LIP, CORAL, CORAL_LIP, "  ×")
        } else {
            (IVORY, STONE_LIP, STONE_EDGE, INK, "")
        };
        rect(c, ox, oy + 5.5, ow, oh, k, lip, 22.0);
        mo_btn(c, art, format!("{}.  {}{}", letters[i], opt, suffix), MathOdysseyAction::ChooseOption(i), ox, oy, ow, oh, k, bg, bc, tc, 23.0, 22.0);
    }

    // Happy / Encouraging Owl Feedback Card
    let (fb_bg, fb_bc, fb_lip, badge_col, badge_txt, fb_tc, fb_txt, owl_happy) = match g.chosen_option {
        Some(i) if i == p.correct_idx => (EMERALD_SOFT, EMERALD, Color::srgb(0.478, 0.839, 0.682), EMERALD, "答对啦!", Color::srgb(0.047, 0.361, 0.243), format!("{} {}", p.step_formula[0], p.step_formula[2]), true),
        Some(i) => (CORAL_SOFT, CORAL, Color::srgb(0.898, 0.565, 0.620), CORAL, "再试试!", CORAL_LIP, p.option_hints[i].clone(), false),
        None if g.show_hint => (AMBER_SOFT, AMBER_BRIGHT, Color::srgb(0.886, 0.698, 0.337), AMBER_BRIGHT, "小提示", GOLD_TEXT, kid_short_secret(def), false),
        None => (BLUE_SOFT, Color::srgb(0.667, 0.831, 1.0), Color::srgb(0.580, 0.761, 0.945), BLUE, "加油!", BLUE_LIP, "看看左边的图，选出你觉得对的答案吧！".into(), false),
    };
    let fb = bevel_panel(c, rx, 488.0, rw, 120.0, k, fb_bg, fb_bc, 2.4, fb_lip, 4.0, 24.0);
    c.commands().entity(fb).with_children(|f| {
        if let Some(a) = mo_assets {
            f.spawn((
                Node { position_type: PositionType::Absolute, left: Val::Px(18.0 * k), top: Val::Px(18.0 * k), width: Val::Px(82.0 * k), height: Val::Px(82.0 * k), ..default() },
                ImageNode::new(if owl_happy { a.owl_happy.clone() } else { a.owl_normal.clone() }),
                bevy::ui::FocusPolicy::Pass,
            ));
        }
        pill(f, art, badge_txt, 114.0, 18.0, 108.0, 30.0, k, badge_col, Color::WHITE, Color::WHITE, 16.5);
        txt_wrap(f, art, fb_txt, 114.0, 56.0, rw - 138.0, 18.0, k, fb_tc);
    });

    // Bottom Action Row
    rect(c, rx, 631.0, 228.0, 68.0, k, STONE_LIP, 20.0);
    mo_btn(c, art, "换个数再练", MathOdysseyAction::RerollProblem, rx, 626.0, 228.0, 68.0, k, IVORY, STONE_EDGE, INK, 20.0, 20.0);

    let cta_lbl = match g.step {
        LessonStep::MotherPractice => "太棒了！挑战第 2 题  →",
        LessonStep::TransferDrill if g.transfer_idx < 3 => {
            if g.transfer_idx == 1 { "太棒了！挑战第 2 题  →" } else { "太棒了！挑战第 3 题  →" }
        }
        _ => "三星通关！去下一关  →",
    };
    rect(c, rx + 246.0, 632.0, rw - 246.0, 68.0, k, EMERALD_LIP, 20.0);
    mo_btn(c, art, cta_lbl, MathOdysseyAction::NextStepOrVariation, rx + 246.0, 626.0, rw - 246.0, 68.0, k, EMERALD, Color::srgb(0.643, 0.941, 0.808), Color::WHITE, 22.0, 20.0);
}

// =========================================================================
// Screen 3: 120-Model Codex
// =========================================================================

fn spawn_codex_ui(c: &mut ChildSpawnerCommands, art: &Art, mo_assets: Option<&MathOdysseyAssets>, g: &MathOdysseyGame, k: f32) {
    let ids = g.codex_filtered_ids();
    let pages = ids.len().div_ceil(9).max(1);
    let page = g.codex_page.min(pages - 1);

    // Top bar
    let top = bordered_panel(c, 16.0, 12.0, 1536.0, 56.0, 0.0, 0.0, k, CARD_WHITE, BORDER_SOFT, 1.4, 14.0);
    c.commands().entity(top).with_children(|t| {
        let ic = bordered_panel(t, 14.0, 10.0, 36.0, 36.0, 0.0, 0.0, k, EMERALD, EMERALD, 0.0, 10.0);
        t.commands().entity(ic).with_children(|b| {
            txt(b, art, "图", 9.0, 8.0, 16.0, k, Color::WHITE);
        });
        txt(t, art, "数学模型图鉴 · 小学 3~6 年级 120 大核心模型", 60.0, 10.0, 14.0, k, INK);
        txt(t, art, format!("已收录 {} / {} 个模型 · 第 {}/{} 页", g.mastered_count(), TOTAL_LESSONS, page + 1, pages), 60.0, 32.0, 11.0, k, MUTED);

        let tab_bg = bordered_panel(t, 520.0, 10.0, 560.0, 36.0, 0.0, 0.0, k, Color::srgb(0.918, 0.941, 0.973), BORDER_SOFT, 0.5, 10.0);
        t.commands().entity(tab_bg).with_children(|tg| {
            let tabs: [(Option<GradeStage>, &str, f32); 6] = [
                (None, "全部 120", 88.0),
                (Some(GradeStage::Grade3), "三年级 40", 96.0),
                (Some(GradeStage::Grade4), "四年级 30", 96.0),
                (Some(GradeStage::Grade5), "五年级 25", 96.0),
                (Some(GradeStage::Grade6), "六年级 20", 96.0),
                (Some(GradeStage::Bridge), "衔接 5", 72.0),
            ];
            let mut tx = 4.0;
            for (gr, lbl, tw) in tabs {
                let active = g.codex_grade_filter == gr;
                mo_btn(tg, art, lbl, MathOdysseyAction::FilterCodexGrade(gr), tx, 3.0, tw, 30.0, k, if active { Color::WHITE } else { Color::NONE }, if active { BORDER_SOFT } else { Color::NONE }, if active { BLUE } else { MUTED }, 12.0, 8.0);
                tx += tw + 2.0;
            }
        });

        mo_btn(t, art, "‹ 上页", MathOdysseyAction::CodexPageDelta(-1), 1244.0, 10.0, 78.0, 36.0, k, Color::WHITE, BORDER_SOFT, INK, 12.0, 10.0);
        mo_btn(t, art, "下页 ›", MathOdysseyAction::CodexPageDelta(1), 1330.0, 10.0, 78.0, 36.0, k, Color::WHITE, BORDER_SOFT, INK, 12.0, 10.0);
        mo_btn(t, art, "返回地图 ×", MathOdysseyAction::GoMap, 1418.0, 10.0, 106.0, 36.0, k, Color::WHITE, BORDER_SOFT, INK, 12.5, 10.0);
    });

    // Left 3x3 card grid
    let gw = 972.0;
    let cw = (gw - 24.0) / 3.0;
    let ch = (626.0 - 24.0) / 3.0;
    for (slot, &lid) in ids.iter().skip(page * 9).take(9).enumerate() {
        let def = lesson_def(lid);
        let col = slot % 3;
        let row = slot / 3;
        let sel = g.codex_selected == lid;
        let x = 16.0 + col as f32 * (cw + 12.0);
        let y = 80.0 + row as f32 * (ch + 12.0);
        let card = c
            .spawn((
                Button,
                Action::MathOdyssey(MathOdysseyAction::SelectCodexModel(lid)),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(x * k),
                    top: Val::Px(y * k),
                    width: Val::Px(cw * k),
                    height: Val::Px(ch * k),
                    border: UiRect::all(Val::Px((if sel { 2.6 } else { 1.4 }) * k)),
                    ..default()
                },
                BackgroundColor(if sel { Color::srgb(1.0, 0.992, 0.965) } else { CARD_WHITE }),
                BorderColor(if sel { AMBER_BRIGHT } else { BORDER_SOFT }),
                BorderRadius::all(Val::Px(14.0 * k)),
            ))
            .id();
        c.commands().entity(card).with_children(|mc| {
            pill(mc, art, def.grade.label(), 12.0, 10.0, 68.0, 22.0, k, grade_soft(def.grade), grade_color(def.grade), grade_color(def.grade), 10.2);
            let st = g.lesson_stars(lid);
            let st_txt = if st > 0 { "★".repeat(st as usize) } else { "待解锁".into() };
            txt(mc, art, st_txt, cw - 62.0, 13.0, 11.0, k, if st > 0 { AMBER_BRIGHT } else { MUTED });

            // Mini anti-aliased vector preview box
            let mb = bordered_panel(mc, 12.0, 38.0, cw - 24.0, 106.0, 0.0, 0.0, k, Color::srgb(0.961, 0.973, 0.992), BORDER_SOFT, 0.8, 10.0);
            mc.commands().entity(mb).with_children(|mv| {
                if let Some(a) = mo_assets {
                    mv.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.8 * k),
                            top: Val::Px(0.8 * k),
                            width: Val::Px((cw - 25.6) * k),
                            height: Val::Px(104.4 * k),
                            ..default()
                        },
                        ImageNode::new(a.codex_mini_canvases[slot].clone()),
                        BorderRadius::all(Val::Px(9.0 * k)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                }
            });

            txt(mc, art, if sel { format!("★ {}", def.model_name) } else { def.model_name.into() }, 12.0, 152.0, 13.5, k, INK);
            txt(mc, art, def.model_sub, 12.0, 174.0, 10.8, k, MUTED);
        });
    }

    // Right Quick-Reference Card
    let sdef = lesson_def(g.codex_selected);
    let sample_p = crate::math_odyssey_game::generate_problem(sdef.id, 0, 0);
    let rx = 1004.0;
    let rw = 548.0;
    let right = bordered_panel(c, rx, 80.0, rw, 626.0, 0.0, 0.0, k, CARD_WHITE, BORDER_SOFT, 1.5, 16.0);
    c.commands().entity(right).with_children(|r| {
        pill(r, art, format!("{}核心 · {}", sdef.grade.label(), sdef.model_sub), 20.0, 18.0, 226.0, 24.0, k, grade_soft(sdef.grade), grade_color(sdef.grade), grade_color(sdef.grade), 10.8);
        txt(r, art, format!("{} · 速查卡", sdef.model_name), 20.0, 50.0, 20.0, k, INK);
        txt(r, art, "★★★", rw - 76.0, 22.0, 14.0, k, AMBER_BRIGHT);

        // Large anti-aliased visual proof box
        let vb = bordered_panel(r, 20.0, 90.0, rw - 40.0, 210.0, 0.0, 0.0, k, Color::srgb(0.973, 0.984, 1.0), BLUE, 1.2, 14.0);
        r.commands().entity(vb).with_children(|v| {
            if let Some(a) = mo_assets {
                v.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(1.2 * k),
                        top: Val::Px(1.2 * k),
                        width: Val::Px((rw - 42.4) * k),
                        height: Val::Px(207.6 * k),
                        ..default()
                    },
                    ImageNode::new(a.codex_canvas.clone()),
                    BorderRadius::all(Val::Px(12.5 * k)),
                    bevy::ui::FocusPolicy::Pass,
                ));
            }
            let init_labels = {
                let mut tmp = Canvas2D::new(CODEX_CW, CODEX_CH);
                math_canvas::render_model(&mut tmp, &sdef, &sample_p, 0.80, false, false)
            };
            v.spawn((
                MoCodexLabelLayer { scale: k },
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Px((rw - 40.0) * k),
                    height: Val::Px(210.0 * k),
                    ..default()
                },
                bevy::ui::FocusPolicy::Pass,
            )).with_children(|layer| {
                spawn_canvas_labels(layer, art, &init_labels, k);
            });
        });

        let mn = bordered_panel(r, 20.0, 316.0, rw - 40.0, 86.0, 0.0, 0.0, k, AMBER_SOFT, AMBER_BRIGHT, 1.6, 12.0);
        r.commands().entity(mn).with_children(|m| {
            txt(m, art, "★ 一句话口诀", 14.0, 10.0, 11.2, k, AMBER);
            txt_wrap(m, art, sdef.mnemonic, 14.0, 32.0, rw - 68.0, 13.0, k, Color::srgb(0.471, 0.208, 0.059));
        });

        txt(r, art, "识别题眼（看到这些信号立刻画图调用）", 20.0, 418.0, 12.0, k, INK);
        for (i, tg) in sdef.triggers.iter().enumerate() {
            let col = i % 2;
            let row = i / 2;
            pill(r, art, *tg, 20.0 + col as f32 * 256.0, 444.0 + row as f32 * 32.0, 244.0, 26.0, k, BLUE_SOFT, BORDER_SOFT, INK, 11.0);
        }

        let pf = bordered_panel(r, 20.0, 514.0, rw - 40.0, 46.0, 0.0, 0.0, k, CORAL_SOFT, CORAL, 1.1, 10.0);
        r.commands().entity(pf).with_children(|f| {
            txt_wrap(f, art, format!("避坑：{}", sdef.pitfall), 12.0, 8.0, rw - 64.0, 11.2, k, Color::srgb(0.624, 0.071, 0.224));
        });

        mo_btn(r, art, "互动玩图复习", MathOdysseyAction::CodexReviewVisual(sdef.id), 20.0, 570.0, 210.0, 44.0, k, Color::WHITE, BORDER_SOFT, INK, 13.5, 11.0);
        mo_btn(r, art, "刷 3 道举一反三 →", MathOdysseyAction::CodexPracticeTransfer(sdef.id), 242.0, 570.0, rw - 262.0, 44.0, k, AMBER_BRIGHT, AMBER, Color::WHITE, 14.0, 11.0);
    });
}

// =========================================================================
// Screen 4 & 5: Mistakes Notebook & Daily Challenge
// =========================================================================

fn spawn_mistakes_ui(c: &mut ChildSpawnerCommands, art: &Art, g: &MathOdysseyGame, k: f32) {
    let top = bordered_panel(c, 16.0, 12.0, 1536.0, 56.0, 0.0, 0.0, k, CARD_WHITE, BORDER_SOFT, 1.4, 14.0);
    c.commands().entity(top).with_children(|t| {
        mo_btn(t, art, "← 返回群岛", MathOdysseyAction::GoMap, 12.0, 10.0, 106.0, 36.0, k, Color::WHITE, BORDER_SOFT, INK, 12.5, 10.0);
        txt(t, art, format!("错题本 · 当前待巩固 {} 题", g.save.mistakes.len()), 134.0, 17.0, 16.0, k, CORAL);
    });
    let box_id = bordered_panel(c, 284.0, 110.0, 1000.0, 560.0, 0.0, 0.0, k, CARD_WHITE, BORDER_SOFT, 1.6, 18.0);
    c.commands().entity(box_id).with_children(|p| {
        let Some(ref prob) = g.mistake_problem else {
            txt(p, art, "太棒了！目前错题本已经清空啦！", 330.0, 220.0, 22.0, k, EMERALD);
            mo_btn(p, art, "返回群岛继续闯关 →", MathOdysseyAction::GoMap, 340.0, 300.0, 320.0, 52.0, k, EMERALD, EMERALD, Color::WHITE, 16.0, 12.0);
            return;
        };
        let def = lesson_def(prob.lesson_id);
        pill(p, art, format!("{} · {}", def.grade.label(), def.model_name), 36.0, 30.0, 260.0, 30.0, k, CORAL_SOFT, CORAL, CORAL, 12.5);
        txt_wrap(p, art, &prob.prompt, 36.0, 86.0, 928.0, 20.0, k, INK);
        let letters = ["A", "B", "C", "D"];
        for (i, opt) in prob.options.iter().enumerate() {
            let col = i % 2;
            let row = i / 2;
            let picked = g.mistake_chosen == Some(i);
            let ok = i == prob.correct_idx;
            let (bg, bc, tc) = if picked && ok { (EMERALD_SOFT, EMERALD, EMERALD) } else if picked { (CORAL_SOFT, CORAL, CORAL) } else { (Color::WHITE, BORDER_SOFT, INK) };
            mo_btn(p, art, format!("{}. {}", letters[i], opt), MathOdysseyAction::ChooseMistakeOption(i), 36.0 + col as f32 * 474.0, 210.0 + row as f32 * 78.0, 454.0, 62.0, k, bg, bc, tc, 16.5, 12.0);
        }
        if let Some(i) = g.mistake_chosen {
            let msg = if i == prob.correct_idx { "✓ 已掌握！本题已自动移出错题本。" } else { &prob.option_hints[i] };
            txt_wrap(p, art, msg, 36.0, 390.0, 928.0, 14.5, k, if i == prob.correct_idx { EMERALD } else { CORAL });
            mo_btn(p, art, "下一道错题 →", MathOdysseyAction::NextMistake, 36.0, 468.0, 928.0, 52.0, k, AMBER_BRIGHT, AMBER, Color::WHITE, 16.0, 12.0);
        }
    });
}

fn spawn_daily_ui(c: &mut ChildSpawnerCommands, art: &Art, g: &MathOdysseyGame, k: f32) {
    let top = bordered_panel(c, 16.0, 12.0, 1536.0, 56.0, 0.0, 0.0, k, CARD_WHITE, BORDER_SOFT, 1.4, 14.0);
    c.commands().entity(top).with_children(|t| {
        mo_btn(t, art, "← 返回群岛", MathOdysseyAction::GoMap, 12.0, 10.0, 106.0, 36.0, k, Color::WHITE, BORDER_SOFT, INK, 12.5, 10.0);
        txt(t, art, format!("每日五题试炼 · 第 {} / 5 题 · 已答对 {} 题", g.daily_idx + 1, g.daily_correct), 134.0, 17.0, 16.0, k, BLUE);
    });
    let prob = &g.daily_problem;
    let def = lesson_def(prob.lesson_id);
    let box_id = bordered_panel(c, 284.0, 110.0, 1000.0, 560.0, 0.0, 0.0, k, CARD_WHITE, BORDER_SOFT, 1.6, 18.0);
    c.commands().entity(box_id).with_children(|p| {
        pill(p, art, format!("{} · {}", def.grade.label(), def.model_name), 36.0, 30.0, 260.0, 30.0, k, BLUE_SOFT, BLUE, BLUE, 12.5);
        txt_wrap(p, art, &prob.prompt, 36.0, 86.0, 928.0, 20.0, k, INK);
        let letters = ["A", "B", "C", "D"];
        for (i, opt) in prob.options.iter().enumerate() {
            let col = i % 2;
            let row = i / 2;
            let picked = g.daily_chosen == Some(i);
            let ok = i == prob.correct_idx;
            let (bg, bc, tc) = if picked && ok { (EMERALD_SOFT, EMERALD, EMERALD) } else if picked { (CORAL_SOFT, CORAL, CORAL) } else { (Color::WHITE, BORDER_SOFT, INK) };
            mo_btn(p, art, format!("{}. {}", letters[i], opt), MathOdysseyAction::ChooseDailyOption(i), 36.0 + col as f32 * 474.0, 210.0 + row as f32 * 78.0, 454.0, 62.0, k, bg, bc, tc, 16.5, 12.0);
        }
        if let Some(i) = g.daily_chosen {
            txt_wrap(p, art, if i == prob.correct_idx { format!("✓ {}", prob.success_msg) } else { format!("正确答案：{}。{}", prob.options[prob.correct_idx], def.mnemonic) }, 36.0, 390.0, 928.0, 14.5, k, if i == prob.correct_idx { EMERALD } else { CORAL });
            mo_btn(p, art, if g.daily_idx < 4 { "下一题 →" } else { "完成今日试炼并返回群岛 →" }, MathOdysseyAction::NextDaily, 36.0, 468.0, 928.0, 52.0, k, BLUE, BLUE, Color::WHITE, 16.0, 12.0);
        }
    });
}
