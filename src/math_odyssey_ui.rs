//! 《数形秘境》（MathGraph Odyssey）晴空绘本群岛地图 V4 + 数形结合矢量画板 + 举一反三 & 模型图鉴 UI。
//! 严格还原已确认设计稿（1568×720 手机横屏）：
//!   - `design_math_map_v4.png`（晴空绘本海域 + 一屏一年级大浮岛 + 立体几何教具风预览框 + 3D触感按键）
//!   - `design_math_visual_explain.png`（三年级阶梯周长平移法互动图解 + 3 步大白话 + 口诀）
//!   - `design_math_exercise_transfer.png`（鸡兔同笼 → 租船变式席位图 + 同源对照表 + 举一反三）
//!   - `design_math_codex.png`（120 模型图鉴 3×3 矢量卡片 + 和差倍线段图速查卡）

use super::*;
use crate::math_canvas::{self, Canvas2D, CanvasLabel, LabelAlign, Rgba, MAP_CH, MAP_CW, MAP_HERO_CH, MAP_HERO_CW, MAP_PREV_CH, MAP_PREV_CW};
use crate::math_odyssey_game::{
    lesson_def, GradeStage, LessonDef, LessonStep, MathOdysseyGame, MoScreen,
    ISLANDS, TOTAL_ISLANDS, TOTAL_LESSONS,
};
use bevy::image::ImageSampler;
use bevy::render::render_asset::RenderAssetUsages;

const LESSON_CW: usize = 898;
const LESSON_CH: usize = 526;
const QUIZ_CW: usize = 796;
const QUIZ_CH: usize = 304;
const CODEX_CW: usize = 508;
const CODEX_CH: usize = 210;
const MINI_CW: usize = 292;
const MINI_CH: usize = 106;

const DESIGN_W: f32 = 1568.0;
const DESIGN_H: f32 = 720.0;

// Bright modern academy palette matching approved mockups
const BG_PAPER: Color = Color::srgb(0.953, 0.969, 0.988);
const CARD_WHITE: Color = Color::srgba(1.0, 1.0, 1.0, 0.95);
const BOARD_BG: Color = Color::srgb(0.980, 0.984, 0.992);
const INK: Color = Color::srgb(0.086, 0.141, 0.227);
const MUTED: Color = Color::srgb(0.322, 0.400, 0.502);
const BORDER_SOFT: Color = Color::srgba(0.086, 0.141, 0.227, 0.11);

const BLUE: Color = Color::srgb(0.145, 0.388, 0.922);
const BLUE_SOFT: Color = Color::srgb(0.937, 0.965, 1.0);
const EMERALD: Color = Color::srgb(0.020, 0.588, 0.412);
const EMERALD_SOFT: Color = Color::srgb(0.925, 0.992, 0.961);
const AMBER: Color = Color::srgb(0.851, 0.467, 0.024);
const AMBER_BRIGHT: Color = Color::srgb(0.961, 0.620, 0.043);
const AMBER_SOFT: Color = Color::srgb(1.0, 0.984, 0.922);
const CORAL: Color = Color::srgb(0.882, 0.114, 0.282);
const CORAL_SOFT: Color = Color::srgb(1.0, 0.945, 0.949);
const VIOLET: Color = Color::srgb(0.486, 0.227, 0.929);
const VIOLET_SOFT: Color = Color::srgb(0.961, 0.953, 1.0);
const INDIGO: Color = Color::srgb(0.310, 0.275, 0.898);

const OCEAN_SKY: Color = Color::srgb(0.086, 0.408, 0.580);

// V4 warm storybook ivory & tactile bevel tokens
const IVORY: Color = Color::srgba(1.0, 0.996, 0.976, 0.96);
const IVORY_LIP: Color = Color::srgba(0.776, 0.722, 0.604, 0.48);
const EMERALD_LIGHT: Color = Color::srgb(0.118, 0.780, 0.545);
const EMERALD_LIP: Color = Color::srgb(0.024, 0.451, 0.310);
const AMBER_LIP: Color = Color::srgb(0.706, 0.325, 0.035);
const STONE_BG: Color = Color::srgb(0.957, 0.969, 0.984);
const STONE_EDGE: Color = Color::srgb(0.835, 0.875, 0.914);
const STONE_LIP: Color = Color::srgb(0.761, 0.812, 0.863);
const GOLD_TEXT: Color = Color::srgb(0.420, 0.196, 0.027);
const MISTAKE_BG: Color = Color::srgb(1.0, 0.957, 0.965);
const MISTAKE_EDGE: Color = Color::srgba(0.957, 0.447, 0.565, 0.58);
const MISTAKE_LIP: Color = Color::srgba(0.882, 0.510, 0.596, 0.44);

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
    alt: bool,
    variation: u8,
    seed: u32,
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
    mut images: ResMut<Assets<Image>>,
) {
    // Pre-render initial V4 Grade 3 map, hero banner & teaching-aid preview so frame 1 is instant
    let mut mc = Canvas2D::new(MAP_CW, MAP_CH);
    math_canvas::render_archipelago_map(&mut mc, GradeStage::Grade3, 1);
    let map_canvas = images.add(make_image_from_rgba(MAP_CW, MAP_CH, mc.data));

    let mut hc = Canvas2D::new(MAP_HERO_CW, MAP_HERO_CH);
    math_canvas::render_map_hero_banner(&mut hc, GradeStage::Grade3);
    let map_hero_canvas = images.add(make_image_from_rgba(MAP_HERO_CW, MAP_HERO_CH, hc.data));

    let init_def = lesson_def(12);
    let init_prob = crate::math_odyssey_game::generate_problem(12, 0, 0);
    let mut pc = Canvas2D::new(MAP_PREV_CW, MAP_PREV_CH);
    let init_prev_labels = math_canvas::render_map_preview(&mut pc, &init_def, &init_prob);
    let map_preview_canvas = images.add(make_image_from_rgba(MAP_PREV_CW, MAP_PREV_CH, pc.data));

    let lesson_canvas = images.add(make_canvas_image(LESSON_CW, LESSON_CH));
    let quiz_canvas = images.add(make_canvas_image(QUIZ_CW, QUIZ_CH));
    let codex_canvas = images.add(make_canvas_image(CODEX_CW, CODEX_CH));
    let codex_mini_canvases = std::array::from_fn(|_| images.add(make_canvas_image(MINI_CW, MINI_CH)));

    commands.insert_resource(MathOdysseyAssets {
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
        if started {
            // Slider bar region inside board (board x=16..914, y=80..706, ctrl y=652..706)
            if dy >= 648.0 && dy <= 708.0 && dx >= 216.0 && dx <= 516.0 {
                st.drag_mode = MoDragMode::SliderScrub;
                s.math_odyssey.auto_animating = false;
                s.math_odyssey.visual_progress = ((dx - 236.0) / 260.0).clamp(0.0, 1.0);
                st.last_pos = pos;
            } else if dy >= 126.0 && dy <= 650.0 && dx >= 16.0 && dx <= 914.0 {
                st.drag_mode = MoDragMode::CanvasScrub;
                s.math_odyssey.auto_animating = false;
                st.last_pos = pos;
                st.drag_moved = 0.0;
            }
        } else if st.drag_mode == MoDragMode::SliderScrub {
            s.math_odyssey.auto_animating = false;
            s.math_odyssey.visual_progress = ((dx - 236.0) / 260.0).clamp(0.0, 1.0);
        } else if st.drag_mode == MoDragMode::CanvasScrub {
            let d = pos - st.last_pos;
            st.last_pos = pos;
            st.drag_moved += d.length();
            if d.x.abs() > 0.25 {
                s.math_odyssey.auto_animating = false;
                s.math_odyssey.visual_progress = (s.math_odyssey.visual_progress + d.x / (380.0 * k)).clamp(0.0, 1.0);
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
                let mut pc = Canvas2D::new(MAP_PREV_CW, MAP_PREV_CH);
                let labels = math_canvas::render_map_preview(&mut pc, &def, &sample);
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
            let q_prog = (g.visual_progress.clamp(0.0, 1.0) * 100.0).round() as u16;
            let key = LessonCanvasKey {
                screen: g.screen,
                lesson_id: g.active_lesson,
                step: g.step,
                q_prog,
                alt: g.alt_variant,
                variation: g.current_problem.variation_idx,
                seed: g.problem_seed,
            };
            if cache.last_lesson_key.as_ref() != Some(&key) {
                let def = lesson_def(g.active_lesson);
                let mut canvas = Canvas2D::new(LESSON_CW, LESSON_CH);
                let labels = math_canvas::render_model(&mut canvas, &def, &g.current_problem, g.visual_progress, g.alt_variant, false);
                if let Some(img) = images.get_mut(&a.lesson_canvas) {
                    img.data = Some(canvas.data);
                }
                cache.lesson_labels = labels;
                cache.last_lesson_key = Some(key);
                cache.lesson_labels_dirty = true;
            }
            // Live update slider bar & toolbar text in-place (zero full UI rebuild!)
            let t = g.visual_progress.clamp(0.0, 1.0);
            let def = lesson_def(g.active_lesson);
            let meta = math_canvas::visual_control_meta(&def, &g.current_problem, t, g.alt_variant, g.auto_animating);
            if let Ok((layer_e, layer)) = lesson_layers.single() {
                let k = layer.scale;
                for mut n in &mut slider_fills {
                    n.width = Val::Px(260.0 * t * k);
                }
                for mut n in &mut slider_thumbs {
                    n.left = Val::Px((236.0 + 260.0 * t - 9.0) * k);
                }
                for mut tx in &mut progress_txts {
                    tx.0 = format!("{}%", (t * 100.0).round() as i32);
                }
                for (pill, mut tx) in &mut toolbar_txts {
                    if let Some((lbl, _)) = meta.toolbar_pills.get(pill.0 as usize) {
                        tx.0 = lbl.clone();
                    }
                }
                if cache.lesson_labels_dirty {
                    commands.entity(layer_e).despawn_related::<Children>();
                    commands.entity(layer_e).with_children(|parent| {
                        spawn_canvas_labels(parent, &art, &cache.lesson_labels, k);
                    });
                    cache.lesson_labels_dirty = false;
                }
            }
        }
        MoScreen::Lesson if matches!(g.step, LessonStep::MotherPractice | LessonStep::TransferDrill) => {
            let key = LessonCanvasKey {
                screen: g.screen,
                lesson_id: g.active_lesson,
                step: g.step,
                q_prog: 100,
                alt: g.alt_variant,
                variation: g.current_problem.variation_idx,
                seed: g.problem_seed,
            };
            if cache.last_lesson_key.as_ref() != Some(&key) {
                let def = lesson_def(g.active_lesson);
                let mut canvas = Canvas2D::new(QUIZ_CW, QUIZ_CH);
                let labels = math_canvas::render_model(&mut canvas, &def, &g.current_problem, 1.0, g.alt_variant, false);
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

    // Full-viewport sunlit coastal diorama canvas
    if let Some(a) = mo_assets {
        c.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Px(DESIGN_W * k),
                height: Val::Px(DESIGN_H * k),
                ..default()
            },
            ImageNode::new(a.map_canvas.clone()),
            bevy::ui::FocusPolicy::Pass,
        ));
    }

    // 1. Floating Left Brand Cluster
    let brand = bevel_panel(c, 18.0, 14.0, 198.0, 58.0, k, IVORY, Color::WHITE, 1.5, IVORY_LIP, 3.0, 18.0);
    c.commands().entity(brand).with_children(|b| {
        rect(b, 8.0, 10.0, 44.0, 44.0, k, EMERALD_LIP, 13.0);
        b.spawn((
            Button,
            Action::MathOdyssey(MathOdysseyAction::BackToLibrary),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(8.0 * k),
                top: Val::Px(7.0 * k),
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
                TextFont { font: art.font.clone(), font_size: 19.0 * k, ..default() },
                TextColor(Color::WHITE),
            ));
        });
        txt(b, art, "数形秘境", 64.0, 9.0, 21.5, k, INK);
        txt(b, art, "返回游戏库", 65.0, 35.0, 12.2, k, Color::srgb(0.051, 0.549, 0.388));
    });

    // 2. Floating Center Tactile Grade Dock
    let dock = bevel_panel(c, 526.0, 14.0, 516.0, 58.0, k, IVORY, Color::WHITE, 1.5, IVORY_LIP, 3.0, 18.0);
    c.commands().entity(dock).with_children(|d| {
        let tabs: [(GradeStage, &str, f32); 5] = [
            (GradeStage::Grade3, "三年级", 104.0),
            (GradeStage::Grade4, "四年级", 104.0),
            (GradeStage::Grade5, "五年级", 104.0),
            (GradeStage::Grade6, "六年级", 104.0),
            (GradeStage::Bridge, "衔接", 76.0),
        ];
        let mut tx = 6.0;
        for (gr, lbl, tw) in tabs {
            let active = active_grade == gr;
            if active {
                let gcol = grade_color(gr);
                let glip = match gr {
                    GradeStage::Grade3 => EMERALD_LIP,
                    GradeStage::Grade4 => Color::srgb(0.08, 0.24, 0.65),
                    GradeStage::Grade5 => Color::srgb(0.20, 0.16, 0.62),
                    GradeStage::Grade6 => AMBER_LIP,
                    GradeStage::Bridge => Color::srgb(0.32, 0.12, 0.62),
                };
                rect(d, tx, 9.0, tw, 44.0, k, glip, 12.0);
                mo_btn(d, art, lbl, MathOdysseyAction::FilterMapGrade(Some(gr)), tx, 6.0, tw, 44.0, k, gcol, Color::srgba(1.0, 1.0, 1.0, 0.55), Color::WHITE, 16.5, 12.0);
            } else {
                mo_btn(d, art, lbl, MathOdysseyAction::FilterMapGrade(Some(gr)), tx, 6.0, tw, 44.0, k, Color::NONE, Color::NONE, Color::srgb(0.302, 0.384, 0.471), 16.5, 12.0);
            }
            tx += tw + 3.0;
        }
    });

    // 3. Floating Right Utility Pair (模型图鉴 + 错题本)
    let codex_lip = rect(c, 1238.0, 17.0, 140.0, 56.0, k, IVORY_LIP, 16.0);
    let _ = codex_lip;
    c.spawn((
        Button,
        Action::MathOdyssey(MathOdysseyAction::OpenCodex),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(1238.0 * k),
            top: Val::Px(14.0 * k),
            width: Val::Px(140.0 * k),
            height: Val::Px(56.0 * k),
            border: UiRect::all(Val::Px(1.5 * k)),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(IVORY),
        BorderColor(Color::WHITE),
        BorderRadius::all(Val::Px(16.0 * k)),
    ))
    .with_children(|b| {
        let ic = bordered_panel(b, 12.0, 12.0, 30.0, 30.0, 0.0, 0.0, k, BLUE_SOFT, Color::srgb(0.576, 0.773, 0.992), 1.2, 9.0);
        b.commands().entity(ic).with_children(|ci| {
            txt(ci, art, "图", 7.0, 5.0, 14.5, k, BLUE);
        });
        txt(b, art, "模型图鉴", 50.0, 17.0, 16.0, k, INK);
    });

    rect(c, 1388.0, 17.0, 162.0, 56.0, k, MISTAKE_LIP, 16.0);
    c.spawn((
        Button,
        Action::MathOdyssey(MathOdysseyAction::OpenMistakes),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(1388.0 * k),
            top: Val::Px(14.0 * k),
            width: Val::Px(162.0 * k),
            height: Val::Px(56.0 * k),
            border: UiRect::all(Val::Px(1.5 * k)),
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(MISTAKE_BG),
        BorderColor(MISTAKE_EDGE),
        BorderRadius::all(Val::Px(16.0 * k)),
    ))
    .with_children(|b| {
        let ic = bordered_panel(b, 12.0, 12.0, 30.0, 30.0, 0.0, 0.0, k, CORAL_SOFT, Color::srgb(0.992, 0.643, 0.686), 1.2, 9.0);
        b.commands().entity(ic).with_children(|ci| {
            txt(ci, art, "!", 11.5, 4.5, 16.0, k, CORAL);
        });
        txt(b, art, "错题本", 50.0, 17.0, 16.0, k, Color::srgb(0.784, 0.118, 0.275));
        let badge = bordered_panel(b, 114.0, 15.0, 32.0, 26.0, 0.0, 0.0, k, CORAL, CORAL, 0.0, 13.0);
        b.commands().entity(badge).with_children(|bd| {
            bd.spawn((
                Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            )).with_children(|cc| {
                cc.spawn((Text::new(format!("{}", g.save.mistakes.len())), TextFont { font: art.font.clone(), font_size: 13.5 * k, ..default() }, TextColor(Color::WHITE)));
            });
        });
    });

    // 4. Quiet Grade Summary Chip over top-left ocean
    let grade_cnt: usize = ISLANDS.iter().filter(|i| i.grade == active_grade).map(|i| i.count as usize).sum();
    let gc_w = 278.0;
    let gchip = bordered_panel(c, 20.0, 90.0, gc_w, 38.0, 0.0, 0.0, k, Color::srgba(1.0, 0.992, 0.965, 0.90), Color::WHITE, 1.5, 19.0);
    c.commands().entity(gchip).with_children(|gc| {
        rect(gc, 14.0, 13.5, 11.0, 11.0, k, grade_color(active_grade), 3.0);
        txt(gc, art, format!("{}海域 · 共 {} 岛 · {} 关", active_grade.label(), slots.len(), grade_cnt), 34.0, 9.0, 14.5, k, Color::srgb(0.071, 0.263, 0.220));
    });

    // 5. Spacious Tactile Island Plaques + Clickable Island Hit Regions
    for slot in &slots {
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
        let pw = if selected { 196.0 } else { 174.0 };
        let ph = if selected { 64.0 } else { 56.0 };
        let px = (slot.x - pw * 0.5).clamp(24.0, 1028.0 - pw);
        let py = (slot.pin_y - ph).max(134.0);

        // Invisible clickable hit area over the 3D island body itself
        c.spawn((
            Button,
            Action::MathOdyssey(MathOdysseyAction::SelectIsland(isl.id)),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px((slot.x - slot.r * 0.95) * k),
                top: Val::Px((slot.y - slot.r * 0.55) * k),
                width: Val::Px(slot.r * 1.9 * k),
                height: Val::Px((slot.r * 0.95 + slot.h) * k),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ));

        let (p_bg, p_bc, p_bw, p_lip, lip_h, title_c, meta_c) = if selected {
            (Color::srgb(1.0, 0.933, 0.761), AMBER_BRIGHT, 2.4, Color::srgb(0.851, 0.510, 0.043), 4.0, GOLD_TEXT, AMBER)
        } else {
            (IVORY, Color::WHITE, 1.8, IVORY_LIP, 3.0, INK, if done { EMERALD } else { MUTED })
        };
        rect(c, px, py + lip_h, pw, ph, k, p_lip, 16.0);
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
            BorderRadius::all(Val::Px(16.0 * k)),
        ))
        .with_children(|pl| {
            let b_sz = if selected { 36.0 } else { 32.0 };
            let (b_bg, b_bc, b_tc, b_txt) = if selected {
                (AMBER_BRIGHT, Color::srgb(1.0, 0.973, 0.863), Color::WHITE, "★".to_string())
            } else if done {
                (EMERALD_LIGHT, Color::srgb(0.431, 0.906, 0.718), Color::WHITE, "✓".to_string())
            } else {
                (EMERALD_SOFT, Color::srgb(0.431, 0.906, 0.718), EMERALD, format!("{}", slot.order_num))
            };
            let badge = bordered_panel(pl, 10.0, (ph - b_sz) * 0.5, b_sz, b_sz, 0.0, 0.0, k, b_bg, b_bc, 1.4, 10.0);
            pl.commands().entity(badge).with_children(|bd| {
                bd.spawn((
                    Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                )).with_children(|cc| {
                    cc.spawn((Text::new(b_txt), TextFont { font: art.font.clone(), font_size: (if selected { 18.0 } else { 15.5 }) * k, ..default() }, TextColor(b_tc)));
                });
            });
            let tx = 10.0 + b_sz + 10.0;
            txt(pl, art, isl.name, tx, if selected { 10.0 } else { 8.0 }, if selected { 18.5 } else { 16.2 }, k, title_c);
            txt(pl, art, status, tx, if selected { 35.0 } else { 30.0 }, if selected { 13.8 } else { 13.0 }, k, meta_c);
        });
    }

    // 6. Bottom-Left Warm Parchment How-To-Play Ribbon
    let howto = bevel_panel(c, 20.0, 644.0, 442.0, 54.0, k, IVORY, Color::WHITE, 1.5, IVORY_LIP, 3.0, 18.0);
    c.commands().entity(howto).with_children(|h| {
        rect(h, 10.0, 12.0, 74.0, 34.0, k, EMERALD_LIP, 11.0);
        let hb = bordered_panel(h, 10.0, 9.0, 74.0, 34.0, 0.0, 0.0, k, EMERALD_LIGHT, Color::srgba(1.0, 1.0, 1.0, 0.45), 1.0, 11.0);
        h.commands().entity(hb).with_children(|hc| {
            hc.spawn((
                Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
            )).with_children(|cc| {
                cc.spawn((Text::new("怎么玩"), TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() }, TextColor(Color::WHITE)));
            });
        });
        txt(h, art, "选一座岛", 96.0, 17.0, 15.2, k, INK);
        txt(h, art, "›", 168.0, 16.0, 17.0, k, AMBER_BRIGHT);
        txt(h, art, "玩动画悟理", 184.0, 17.0, 15.2, k, INK);
        txt(h, art, "›", 272.0, 16.0, 17.0, k, AMBER_BRIGHT);
        txt(h, art, "记口诀", 288.0, 17.0, 15.2, k, INK);
        txt(h, art, "›", 344.0, 16.0, 17.0, k, AMBER_BRIGHT);
        txt(h, art, "答题拿星", 360.0, 17.0, 15.2, k, INK);
    });

    // 7. Right Tactile Storybook Expedition Card (1054, 90, 496, 614)
    let isl = &ISLANDS[g.save.selected_island.min(TOTAL_ISLANDS - 1)];
    let sel_def = lesson_def(g.save.selected_lesson.clamp(isl.first_lesson, isl.first_lesson + isl.count - 1));
    let mastered = g.island_mastered(isl.id);
    let isl_order = slots.iter().position(|s| s.island_id == isl.id).map_or(1, |i| i + 1);
    let sel_local = (sel_def.id - isl.first_lesson + 1) as usize;
    let card_w = 496.0;
    let card_h = 614.0;

    let card = bevel_panel(c, 1054.0, 90.0, card_w, card_h, k, IVORY, Color::WHITE, 2.0, IVORY_LIP, 5.0, 26.0);
    c.commands().entity(card).with_children(|p| {
        // Hero Banner (emerald/grade gradient + geometric watermark ImageNode)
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
            pill(h, art, format!("{} · 第 {} 岛", isl.grade.label(), isl_order), 26.0, 20.0, 128.0, 28.0, k, Color::srgba(1.0, 1.0, 1.0, 0.94), Color::WHITE, grade_color(isl.grade), 13.2);
            pill(h, art, format!("★ {} / {} 关", mastered, isl.count), card_w - 134.0, 20.0, 108.0, 28.0, k, Color::srgb(1.0, 0.945, 0.698), Color::WHITE, Color::srgb(0.522, 0.255, 0.024), 13.5);
            txt(h, art, isl.name, 26.0, 56.0, 29.0, k, Color::WHITE);
            // Glossy golden-lime progress bar
            rect(h, 26.0, 99.0, card_w - 52.0, 11.0, k, Color::srgba(0.008, 0.227, 0.165, 0.30), 5.5);
            let frac = (mastered as f32 / isl.count.max(1) as f32).clamp(0.0, 1.0);
            if frac > 0.01 {
                rect(h, 26.0, 99.0, (card_w - 52.0) * frac, 11.0, k, Color::srgb(0.980, 0.800, 0.082), 5.5);
            }
        });

        // Tactile 3D-bevel Level Tiles (5 cols)
        let cols = 5usize;
        let rows = (isl.count as usize).div_ceil(cols);
        let tile_gap = 10.0;
        let tile_w = (card_w - 48.0 - (cols - 1) as f32 * tile_gap) / cols as f32;
        let tile_h = if rows >= 3 { 36.0 } else { 48.0 };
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
                (AMBER_BRIGHT, Color::srgb(1.0, 0.957, 0.808), AMBER_LIP, Color::WHITE, format!("{}", i + 1))
            } else if st > 0 {
                (Color::srgb(0.847, 0.969, 0.910), Color::srgb(0.431, 0.906, 0.718), Color::srgb(0.169, 0.706, 0.514), Color::srgb(0.024, 0.451, 0.314), format!("{}✓", i + 1))
            } else {
                (STONE_BG, STONE_EDGE, STONE_LIP, Color::srgb(0.322, 0.404, 0.494), format!("{}", i + 1))
            };
            rect(p, tx, ty + 3.5, tile_w, tile_h, k, lip, 13.0);
            mo_btn(p, art, lbl, MathOdysseyAction::SelectIslandLesson(lid), tx, ty, tile_w, tile_h, k, bg, bc, tc, if rows >= 3 { 15.5 } else { 18.0 }, 13.0);
        }

        // Framed 3D Geometric Teaching-Aid Preview Box
        let focus_y = if rows >= 3 { grid_y0 + 136.0 } else { grid_y0 + 122.0 };
        let focus_h = if rows >= 3 { 232.0 } else { 246.0 };
        let focus = bordered_panel(p, 24.0, focus_y, card_w - 48.0, focus_h, 0.0, 0.0, k, Color::srgb(0.976, 0.988, 1.0), Color::srgb(0.824, 0.878, 0.933), 1.6, 18.0);
        p.commands().entity(focus).with_children(|f| {
            let title_str = if sel_def.id == 12 {
                "第 2 关 · 巧求阶梯周长".to_string()
            } else {
                format!("第 {} 关 · {}", sel_local, sel_def.title)
            };
            let tag_str = if sel_def.id == 12 { "平移模型" } else { sel_def.model_name };
            txt_wrap(f, art, title_str, 16.0, 14.0, 300.0, 18.5, k, INK);
            let tag_w = (est_text_w(tag_str, 12.0) + 22.0).clamp(74.0, 128.0);
            pill(f, art, tag_str, card_w - 48.0 - 16.0 - tag_w, 13.0, tag_w, 26.0, k, BLUE_SOFT, Color::srgb(0.576, 0.773, 0.992), BLUE, 12.0);

            let prev_w = MAP_PREV_CW as f32;
            let prev_h = MAP_PREV_CH as f32;
            let prev_x = ((card_w - 48.0) - prev_w) * 0.5;
            let prev_y = 48.0;
            let pv = bordered_panel(f, prev_x, prev_y, prev_w, prev_h, 0.0, 0.0, k, Color::srgb(0.973, 0.984, 1.0), Color::srgb(0.824, 0.878, 0.933), 1.4, 14.0);
            f.commands().entity(pv).with_children(|v| {
                if let Some(a) = mo_assets {
                    v.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(1.0 * k),
                            top: Val::Px(1.0 * k),
                            width: Val::Px((prev_w - 2.0) * k),
                            height: Val::Px((prev_h - 2.0) * k),
                            ..default()
                        },
                        ImageNode::new(a.map_preview_canvas.clone()),
                        BorderRadius::all(Val::Px(12.5 * k)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                }
                let sample = crate::math_odyssey_game::generate_problem(sel_def.id, 0, 0);
                let init_labels = {
                    let mut tmp = Canvas2D::new(MAP_PREV_CW, MAP_PREV_CH);
                    math_canvas::render_map_preview(&mut tmp, &sel_def, &sample)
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

            let desc = if sel_def.id == 12 {
                "绿条上推、红条右推，直接拼出 12×8 完整长方形！"
            } else {
                sel_def.mnemonic
            };
            txt_wrap(f, art, desc, 16.0, prev_y + prev_h + 12.0, card_w - 80.0, 14.5, k, Color::srgb(0.275, 0.361, 0.455));
        });

        // Lush 3D Tactile Primary CTA Button
        let cta_y = card_h - 78.0;
        rect(p, 24.0, cta_y + 4.5, card_w - 48.0, 58.0, k, AMBER_LIP, 17.0);
        mo_btn(
            p,
            art,
            format!("▶ 开始第 {} 关 · 玩图悟理", sel_local),
            MathOdysseyAction::EnterLesson(sel_def.id),
            24.0,
            cta_y,
            card_w - 48.0,
            58.0,
            k,
            AMBER_BRIGHT,
            Color::srgba(1.0, 0.973, 0.863, 0.85),
            Color::WHITE,
            20.0,
            17.0,
        );
    });
}

// =========================================================================
// Screen 2: Lesson (4-Step Learning Loop)
// =========================================================================

fn spawn_lesson_ui(c: &mut ChildSpawnerCommands, art: &Art, mo_assets: Option<&MathOdysseyAssets>, g: &MathOdysseyGame, k: f32) {
    let def = lesson_def(g.active_lesson);
    // Top bar with 4-step stepper
    let top = bordered_panel(c, 16.0, 12.0, 1536.0, 56.0, 0.0, 0.0, k, CARD_WHITE, BORDER_SOFT, 1.4, 14.0);
    c.commands().entity(top).with_children(|t| {
        mo_btn(t, art, "← 返回群岛", MathOdysseyAction::GoMap, 12.0, 10.0, 106.0, 36.0, k, Color::WHITE, BORDER_SOFT, INK, 12.5, 10.0);
        txt(t, art, def.title, 132.0, 10.0, 15.0, k, INK);
        txt(t, art, def.subtitle, 132.0, 32.0, 11.0, k, grade_color(def.grade));

        let mut sx = 590.0;
        for (i, st) in LessonStep::ALL.into_iter().enumerate() {
            let active = g.step == st;
            let done = g.step_done[i] && !active;
            let bg = if active { BLUE } else if done { EMERALD_SOFT } else { Color::srgb(0.93, 0.95, 0.97) };
            let tc = if active { Color::WHITE } else if done { EMERALD } else { MUTED };
            let bc = if active { BLUE } else if done { EMERALD } else { Color::NONE };
            mo_btn(t, art, if done { format!("✓ {}", st.label()) } else { st.label().into() }, MathOdysseyAction::SetLessonStep(st), sx, 12.0, 108.0, 32.0, k, bg, bc, tc, 11.5, 16.0);
            if i < 3 {
                txt(t, art, "→", sx + 112.0, 19.0, 11.5, k, Color::srgb(0.68, 0.75, 0.84));
            }
            sx += 126.0;
        }

        if g.step == LessonStep::TransferDrill {
            let cnt = g.transfer_done.iter().filter(|&&b| b).count();
            pill(t, art, format!("变式连对 {cnt} / 3 ★"), 1384.0, 12.0, 138.0, 32.0, k, AMBER_SOFT, AMBER, AMBER, 12.0);
        } else {
            mo_btn(t, art, "模型图鉴", MathOdysseyAction::OpenCodex, 1418.0, 10.0, 104.0, 36.0, k, Color::WHITE, BORDER_SOFT, INK, 12.5, 10.0);
        }
    });

    match g.step {
        LessonStep::VisualDiscover => spawn_lesson_visual_step(c, art, mo_assets, g, &def, k),
        LessonStep::MnemonicCard => spawn_lesson_mnemonic_step(c, art, &def, k),
        LessonStep::MotherPractice | LessonStep::TransferDrill => spawn_lesson_quiz_step(c, art, mo_assets, g, &def, k),
    }
}

fn spawn_lesson_visual_step(c: &mut ChildSpawnerCommands, art: &Art, mo_assets: Option<&MathOdysseyAssets>, g: &MathOdysseyGame, def: &LessonDef, k: f32) {
    // Left 58.5% interactive anti-aliased vector drafting board
    let bw = LESSON_CW as f32;
    let bh = 626.0;
    let meta = math_canvas::visual_control_meta(def, &g.current_problem, g.visual_progress, g.alt_variant, g.auto_animating);
    let board = bordered_panel(c, 16.0, 80.0, bw, bh, 0.0, 0.0, k, BOARD_BG, BORDER_SOFT, 1.5, 16.0);
    c.commands().entity(board).with_children(|b| {
        // Dynamic contextual toolbar
        let tb = bordered_panel(b, 0.0, 0.0, bw, 46.0, 0.0, 0.0, k, Color::srgb(0.949, 0.965, 0.988), BORDER_SOFT, 0.8, 0.0);
        b.commands().entity(tb).with_children(|t| {
            let mut px = 14.0;
            for (idx, (lbl, tone)) in meta.toolbar_pills.iter().enumerate() {
                let (bg, bc, tc) = tone_colors(*tone);
                let pw = (est_text_w(lbl, 11.5) + 28.0).clamp(112.0, 290.0);
                let pid = bordered_panel(t, px, 9.0, pw, 28.0, 0.0, 0.0, k, bg, bc, 1.2, 14.0);
                t.commands().entity(pid).with_children(|pc| {
                    pc.spawn((
                        Node { width: Val::Percent(100.0), height: Val::Percent(100.0), justify_content: JustifyContent::Center, align_items: AlignItems::Center, ..default() },
                    )).with_children(|cc| {
                        cc.spawn((
                            MoToolbarPill(idx as u8),
                            Text::new(lbl.as_str()),
                            TextFont { font: art.font.clone(), font_size: 11.5 * k, ..default() },
                            TextColor(tc),
                        ));
                    });
                });
                px += pw + 8.0;
            }
        });

        // Main anti-aliased vector ImageNode canvas (y=46..572) + live MoLessonLabelLayer
        let canvas_id = bordered_panel(b, 0.0, 46.0, bw, LESSON_CH as f32, 0.0, 0.0, k, BOARD_BG, Color::NONE, 0.0, 0.0);
        b.commands().entity(canvas_id).with_children(|cv| {
            if let Some(a) = mo_assets {
                cv.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Px(bw * k),
                        height: Val::Px(LESSON_CH as f32 * k),
                        ..default()
                    },
                    ImageNode::new(a.lesson_canvas.clone()),
                    bevy::ui::FocusPolicy::Pass,
                ));
            }
            let init_labels = {
                let mut tmp = Canvas2D::new(LESSON_CW, LESSON_CH);
                math_canvas::render_model(&mut tmp, def, &g.current_problem, g.visual_progress, g.alt_variant, false)
            };
            cv.spawn((
                MoLessonLabelLayer { scale: k },
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Px(bw * k),
                    height: Val::Px(LESSON_CH as f32 * k),
                    ..default()
                },
                bevy::ui::FocusPolicy::Pass,
            )).with_children(|layer| {
                spawn_canvas_labels(layer, art, &init_labels, k);
            });
        });

        // Bottom continuous drag slider bar
        let ctrl = bordered_panel(b, 0.0, 572.0, bw, 54.0, 0.0, 0.0, k, Color::srgb(0.965, 0.976, 0.996), BORDER_SOFT, 0.8, 0.0);
        b.commands().entity(ctrl).with_children(|ct| {
            txt(ct, art, &meta.slider_prompt, 16.0, 18.0, 11.4, k, MUTED);
            let t_now = g.visual_progress.clamp(0.0, 1.0);
            let pct_now = (t_now * 100.0).round() as i32;
            // Track background
            rect(ct, 220.0, 23.0, 260.0, 8.0, k, Color::srgb(0.859, 0.898, 0.957), 4.0);
            // Live fill bar (mutated directly by sync_math_odyssey_canvas)
            ct.spawn((
                MoSliderFill,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(220.0 * k),
                    top: Val::Px(23.0 * k),
                    width: Val::Px(260.0 * t_now * k),
                    height: Val::Px(8.0 * k),
                    ..default()
                },
                BackgroundColor(AMBER_BRIGHT),
                BorderRadius::all(Val::Px(4.0 * k)),
            ));
            // Draggable amber thumb knob
            ct.spawn((
                MoSliderThumb,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px((220.0 + 260.0 * t_now - 9.0) * k),
                    top: Val::Px(18.0 * k),
                    width: Val::Px(18.0 * k),
                    height: Val::Px(18.0 * k),
                    border: UiRect::all(Val::Px(2.5 * k)),
                    ..default()
                },
                BackgroundColor(Color::WHITE),
                BorderColor(AMBER),
                BorderRadius::all(Val::Px(9.0 * k)),
            ));
            // Live percentage readout
            ct.spawn((
                MoProgressText,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(492.0 * k),
                    top: Val::Px(18.0 * k),
                    ..default()
                },
                Text::new(format!("{pct_now}%")),
                TextFont { font: art.font.clone(), font_size: 12.0 * k, ..default() },
                TextColor(AMBER),
            ));
            mo_btn(ct, art, &meta.play_label, MathOdysseyAction::ToggleAutoAnim, 578.0, 10.0, 152.0, 34.0, k, BLUE, BLUE, Color::WHITE, 12.0, 9.0);
            mo_btn(ct, art, &meta.alt_label, MathOdysseyAction::ToggleAltVariant, 740.0, 10.0, 142.0, 34.0, k, Color::WHITE, AMBER, AMBER, 12.0, 9.0);
        });
    });

    // Right 40% plain-language 3-step guide
    let rx = 930.0;
    let rw = 622.0;
    let step_colors = [BLUE, EMERALD, AMBER];
    for (i, (st_title, st_body)) in def.steps.iter().enumerate() {
        let box_id = bordered_panel(c, rx, 80.0 + i as f32 * 108.0, rw, 98.0, 0.0, 0.0, k, CARD_WHITE, BORDER_SOFT, 1.4, 14.0);
        c.commands().entity(box_id).with_children(|sb| {
            let num_id = bordered_panel(sb, 14.0, 16.0, 28.0, 28.0, 0.0, 0.0, k, step_colors[i], step_colors[i], 0.0, 9.0);
            sb.commands().entity(num_id).with_children(|nb| {
                txt(nb, art, format!("{}", i + 1), 9.5, 5.0, 13.5, k, Color::WHITE);
            });
            txt(sb, art, *st_title, 54.0, 14.0, 13.8, k, INK);
            txt_wrap(sb, art, *st_body, 54.0, 40.0, rw - 70.0, 12.0, k, Color::srgb(0.235, 0.310, 0.412));
        });
    }

    // Golden Mnemonic Box
    let mn = bordered_panel(c, rx, 406.0, rw, 138.0, 0.0, 0.0, k, AMBER_SOFT, AMBER_BRIGHT, 1.8, 14.0);
    c.commands().entity(mn).with_children(|m| {
        txt(m, art, "★ 一句话记住这个数学模型", 18.0, 14.0, 12.2, k, AMBER);
        txt_wrap(m, art, def.mnemonic, 18.0, 38.0, rw - 36.0, 15.0, k, Color::srgb(0.471, 0.208, 0.059));
        let mut tx = 18.0;
        for tg in def.triggers.iter().take(3) {
            let tw = (tg.chars().count() as f32 * 13.0 + 28.0).clamp(108.0, 185.0);
            if tx + tw > rw - 16.0 { break; }
            pill(m, art, format!("适用：{tg}"), tx, 98.0, tw, 24.0, k, Color::WHITE, AMBER_BRIGHT, AMBER, 10.2);
            tx += tw + 8.0;
        }
    });

    // Bottom CTAs
    mo_btn(c, art, "看模型口诀卡片", MathOdysseyAction::SetLessonStep(LessonStep::MnemonicCard), rx, 650.0, 224.0, 52.0, k, Color::WHITE, BORDER_SOFT, INK, 13.5, 12.0);
    mo_btn(c, art, "秒懂了！去练实战母题 →", MathOdysseyAction::NextStepOrVariation, rx + 236.0, 650.0, rw - 236.0, 52.0, k, AMBER_BRIGHT, AMBER, Color::WHITE, 14.5, 12.0);
}

fn spawn_lesson_mnemonic_step(c: &mut ChildSpawnerCommands, art: &Art, def: &LessonDef, k: f32) {
    let panel_id = bordered_panel(c, 224.0, 100.0, 1120.0, 588.0, 0.0, 0.0, k, CARD_WHITE, AMBER_BRIGHT, 2.2, 20.0);
    c.commands().entity(panel_id).with_children(|p| {
        pill(p, art, format!("{} · 核心模型口诀卡", def.grade.label()), 34.0, 28.0, 210.0, 30.0, k, AMBER_SOFT, AMBER, AMBER, 12.5);
        txt(p, art, def.model_name, 34.0, 72.0, 26.0, k, INK);
        txt(p, art, def.model_sub, 34.0, 110.0, 14.0, k, MUTED);

        let mn = bordered_panel(p, 34.0, 152.0, 1052.0, 118.0, 0.0, 0.0, k, AMBER_SOFT, AMBER_BRIGHT, 2.0, 16.0);
        p.commands().entity(mn).with_children(|m| {
            txt(m, art, "★ 万能口诀", 24.0, 18.0, 13.5, k, AMBER);
            txt_wrap(m, art, def.mnemonic, 24.0, 48.0, 1004.0, 21.0, k, Color::srgb(0.471, 0.208, 0.059));
        });

        let tr = bordered_panel(p, 34.0, 290.0, 514.0, 186.0, 0.0, 0.0, k, BLUE_SOFT, BLUE, 1.4, 14.0);
        p.commands().entity(tr).with_children(|t| {
            txt(t, art, "识别题眼（看到这些信号立刻调用）", 20.0, 18.0, 14.0, k, BLUE);
            for (i, tg) in def.triggers.iter().enumerate() {
                let col = i % 2;
                let row = i / 2;
                pill(t, art, *tg, 20.0 + col as f32 * 238.0, 62.0 + row as f32 * 52.0, 224.0, 38.0, k, Color::WHITE, BLUE, INK, 13.0);
            }
        });

        let pf = bordered_panel(p, 572.0, 290.0, 514.0, 186.0, 0.0, 0.0, k, CORAL_SOFT, CORAL, 1.4, 14.0);
        p.commands().entity(pf).with_children(|t| {
            txt(t, art, "易错避坑提醒", 20.0, 18.0, 14.0, k, CORAL);
            txt_wrap(t, art, def.pitfall, 20.0, 62.0, 474.0, 16.0, k, Color::srgb(0.624, 0.071, 0.224));
        });

        mo_btn(p, art, "← 返回玩图悟理", MathOdysseyAction::SetLessonStep(LessonStep::VisualDiscover), 34.0, 504.0, 240.0, 54.0, k, Color::WHITE, BORDER_SOFT, INK, 14.0, 12.0);
        mo_btn(p, art, "记牢口诀，开始做母题 →", MathOdysseyAction::SetLessonStep(LessonStep::MotherPractice), 294.0, 504.0, 792.0, 54.0, k, AMBER_BRIGHT, AMBER, Color::WHITE, 16.0, 12.0);
    });
}

fn spawn_lesson_quiz_step(c: &mut ChildSpawnerCommands, art: &Art, mo_assets: Option<&MathOdysseyAssets>, g: &MathOdysseyGame, def: &LessonDef, k: f32) {
    let p = &g.current_problem;
    let lw = QUIZ_CW as f32;
    // Left upper: visual model proof board
    let upper = bordered_panel(c, 16.0, 80.0, lw, 412.0, 0.0, 0.0, k, BOARD_BG, BORDER_SOFT, 1.5, 16.0);
    c.commands().entity(upper).with_children(|b| {
        let tb = bordered_panel(b, 0.0, 0.0, lw, 44.0, 0.0, 0.0, k, Color::srgb(0.949, 0.965, 0.988), BORDER_SOFT, 0.8, 0.0);
        b.commands().entity(tb).with_children(|t| {
            txt(t, art, "数形图解 · 一眼看穿底层结构", 16.0, 13.0, 12.5, k, INK);
            let hint_pill = if def.id == 34 && p.variation_idx == 2 {
                "假设全大船，多出 14 个红圈空位"
            } else {
                def.model_name
            };
            pill(t, art, hint_pill, lw - 246.0, 8.0, 232.0, 28.0, k, CORAL_SOFT, CORAL, CORAL, 11.2);
        });

        let cv = bordered_panel(b, 0.0, 44.0, lw, QUIZ_CH as f32, 0.0, 0.0, k, BOARD_BG, Color::NONE, 0.0, 0.0);
        b.commands().entity(cv).with_children(|v| {
            if let Some(a) = mo_assets {
                v.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.0),
                        top: Val::Px(0.0),
                        width: Val::Px(lw * k),
                        height: Val::Px(QUIZ_CH as f32 * k),
                        ..default()
                    },
                    ImageNode::new(a.quiz_canvas.clone()),
                    bevy::ui::FocusPolicy::Pass,
                ));
            }
            let init_labels = {
                let mut tmp = Canvas2D::new(QUIZ_CW, QUIZ_CH);
                math_canvas::render_model(&mut tmp, def, p, 1.0, g.alt_variant, false)
            };
            v.spawn((
                MoLessonLabelLayer { scale: k },
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    top: Val::Px(0.0),
                    width: Val::Px(lw * k),
                    height: Val::Px(QUIZ_CH as f32 * k),
                    ..default()
                },
                bevy::ui::FocusPolicy::Pass,
            )).with_children(|layer| {
                spawn_canvas_labels(layer, art, &init_labels, k);
            });
        });

        // 3-step formula strip
        let fb = bordered_panel(b, 14.0, 354.0, lw - 28.0, 44.0, 0.0, 0.0, k, BLUE_SOFT, BLUE, 1.1, 10.0);
        b.commands().entity(fb).with_children(|f| {
            txt(f, art, &p.step_formula[0], 18.0, 13.0, 12.0, k, INK);
            txt(f, art, "→", 220.0, 13.0, 12.0, k, MUTED);
            txt(f, art, &p.step_formula[1], 246.0, 13.0, 12.0, k, CORAL);
            txt(f, art, "→", 464.0, 13.0, 12.0, k, MUTED);
            txt(f, art, &p.step_formula[2], 490.0, 13.0, 12.0, k, EMERALD);
        });
    });

    // Left lower: Isomorphic Model Mapping Table
    let lower = bordered_panel(c, 16.0, 506.0, lw, 200.0, 0.0, 0.0, k, CARD_WHITE, BORDER_SOFT, 1.5, 16.0);
    c.commands().entity(lower).with_children(|l| {
        txt(l, art, "举一反三 · 同源模型对照表", 18.0, 16.0, 14.0, k, INK);
        txt(l, art, "换了故事外衣，数学结构 100% 相同！", lw - 246.0, 18.0, 11.5, k, BLUE);
        for (i, (lhs, rhs)) in p.mapping.iter().enumerate() {
            let mw = (lw - 36.0 - 30.0) * 0.25;
            let mc = bordered_panel(l, 18.0 + i as f32 * (mw + 10.0), 54.0, mw, 124.0, 0.0, 0.0, k, Color::srgb(0.965, 0.976, 0.996), BLUE, 1.2, 12.0);
            l.commands().entity(mc).with_children(|m| {
                txt(m, art, format!("母题：{}", def.model_name.chars().take(4).collect::<String>()), 12.0, 12.0, 10.5, k, MUTED);
                txt(m, art, lhs, 12.0, 38.0, 13.0, k, INK);
                txt(m, art, "对应", 12.0, 66.0, 10.5, k, BLUE);
                txt(m, art, rhs, 12.0, 90.0, 13.0, k, if i == 3 { EMERALD } else { BLUE });
            });
        }
    });

    // Right column: Interactive problem + options + variation strip
    let rx = 828.0;
    let rw = 724.0;
    let right = bordered_panel(c, rx, 80.0, rw, 626.0, 0.0, 0.0, k, CARD_WHITE, BORDER_SOFT, 1.5, 16.0);
    c.commands().entity(right).with_children(|r| {
        pill(r, art, &p.variation_label, 22.0, 20.0, 228.0, 28.0, k, BLUE_SOFT, BLUE, BLUE, 11.5);
        txt(r, art, format!("难度 {} · {}", "★".repeat(p.difficulty_stars as usize), p.verify_text), 270.0, 26.0, 11.5, k, MUTED);

        let pb = bordered_panel(r, 22.0, 64.0, rw - 44.0, 116.0, 0.0, 0.0, k, Color::srgb(0.969, 0.980, 1.0), BLUE, 1.2, 14.0);
        r.commands().entity(pb).with_children(|q| {
            txt_wrap(q, art, &p.prompt, 18.0, 18.0, rw - 80.0, 17.5, k, INK);
        });

        let letters = ["A", "B", "C", "D"];
        let ow = (rw - 44.0 - 12.0) * 0.5;
        for (i, opt) in p.options.iter().enumerate() {
            let col = i % 2;
            let row = i / 2;
            let picked = g.chosen_option == Some(i);
            let is_right = i == p.correct_idx;
            let (bg, bc, tc) = if picked && is_right {
                (EMERALD_SOFT, EMERALD, Color::srgb(0.024, 0.373, 0.275))
            } else if picked && !is_right {
                (CORAL_SOFT, CORAL, Color::srgb(0.624, 0.071, 0.224))
            } else {
                (Color::WHITE, BORDER_SOFT, INK)
            };
            let suffix = if picked && is_right { "   ✓" } else if picked { "   ×" } else { "" };
            mo_btn(r, art, format!("{}. {}{}", letters[i], opt, suffix), MathOdysseyAction::ChooseOption(i), 22.0 + col as f32 * (ow + 12.0), 198.0 + row as f32 * 68.0, ow, 56.0, k, bg, bc, tc, 15.5, 12.0);
        }

        // Feedback banner
        let (fb_bg, fb_bc, fb_tc, fb_txt) = match g.chosen_option {
            Some(i) if i == p.correct_idx => (EMERALD_SOFT, EMERALD, Color::srgb(0.024, 0.373, 0.275), format!("✓ {}", p.success_msg)),
            Some(i) => (CORAL_SOFT, CORAL, Color::srgb(0.624, 0.071, 0.224), format!("提示：{}", p.option_hints[i])),
            None if g.show_hint => (AMBER_SOFT, AMBER_BRIGHT, Color::srgb(0.471, 0.208, 0.059), format!("解题口诀：{}", def.mnemonic)),
            None => (Color::srgb(0.96, 0.97, 0.99), BORDER_SOFT, MUTED, "观察左侧图解模型，选出正确答案吧！".into()),
        };
        let fb = bordered_panel(r, 22.0, 344.0, rw - 44.0, 74.0, 0.0, 0.0, k, fb_bg, fb_bc, 1.5, 12.0);
        r.commands().entity(fb).with_children(|f| {
            txt_wrap(f, art, fb_txt, 16.0, 14.0, rw - 76.0, 13.0, k, fb_tc);
        });

        let half = (rw - 44.0 - 12.0) * 0.5;
        mo_btn(r, art, if g.show_hint { "隐藏口诀提示" } else { "看分步口诀提示" }, MathOdysseyAction::ToggleHint, 22.0, 434.0, half, 42.0, k, Color::WHITE, BLUE, BLUE, 13.0, 10.0);
        mo_btn(r, art, "换数再练一题", MathOdysseyAction::RerollProblem, 22.0 + half + 12.0, 434.0, half, 42.0, k, Color::WHITE, AMBER, AMBER, 13.0, 10.0);

        // 3-Variation Progress Strip
        txt(r, art, "举一反三进度（全部通关解锁 ★★★）", 22.0, 496.0, 12.0, k, MUTED);
        let vw = (rw - 44.0 - 16.0) / 3.0;
        let v_titles = [
            "变式 1 · 基础巩固",
            "变式 2 · 应用迁移",
            "变式 3 · 进阶挑战",
        ];
        for i in 0..3 {
            let done = g.transfer_done[i];
            let cur = g.step == LessonStep::TransferDrill && g.transfer_idx as usize == i + 1;
            let bg = if done { EMERALD_SOFT } else if cur { AMBER_SOFT } else { Color::srgb(0.95, 0.96, 0.98) };
            let bc = if done { EMERALD } else if cur { AMBER_BRIGHT } else { BORDER_SOFT };
            let tc = if done { EMERALD } else if cur { AMBER } else { MUTED };
            let prefix = if done { "✓ " } else if cur { "● " } else { "○ " };
            mo_btn(r, art, format!("{prefix}{}", v_titles[i]), MathOdysseyAction::SelectVariation((i + 1) as u8), 22.0 + i as f32 * (vw + 8.0), 518.0, vw, 38.0, k, bg, bc, tc, 11.2, 9.0);
        }

        let cta_lbl = match g.step {
            LessonStep::MotherPractice => "进入变式 1：举一反三 →",
            LessonStep::TransferDrill if g.transfer_idx < 3 => {
                if g.transfer_idx == 1 { "挑战变式 2：生活应用迁移 →" } else { "挑战变式 3：得分倒扣难题 →" }
            }
            _ => "通关本关！进入下一关 →",
        };
        mo_btn(r, art, cta_lbl, MathOdysseyAction::NextStepOrVariation, 22.0, 566.0, rw - 44.0, 48.0, k, EMERALD, EMERALD, Color::WHITE, 14.5, 12.0);
    });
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
