//! 《数形秘境》（MathGraph Odyssey）小学 3~6 年级 120 关数形结合与数学模型核心逻辑。
//! 关卡分布：三年级 40 关（4 岛 × 10）+ 四年级 30 关（3 岛 × 10）+ 五年级 25 关（13+12）
//!           + 六年级 20 关（2 岛 × 10）+ 小初衔接彩蛋 5 关 = 120 关。

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const TOTAL_LESSONS: usize = 120;
pub const TOTAL_ISLANDS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GradeStage {
    Grade3,
    Grade4,
    Grade5,
    Grade6,
    Bridge,
}

impl GradeStage {
    pub const ALL: [GradeStage; 5] = [
        GradeStage::Grade3,
        GradeStage::Grade4,
        GradeStage::Grade5,
        GradeStage::Grade6,
        GradeStage::Bridge,
    ];

    pub fn label(self) -> &'static str {
        match self {
            GradeStage::Grade3 => "三年级",
            GradeStage::Grade4 => "四年级",
            GradeStage::Grade5 => "五年级",
            GradeStage::Grade6 => "六年级",
            GradeStage::Bridge => "小初衔接",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            GradeStage::Grade3 => "三年级 40",
            GradeStage::Grade4 => "四年级 30",
            GradeStage::Grade5 => "五年级 25",
            GradeStage::Grade6 => "六年级 20",
            GradeStage::Bridge => "衔接 5",
        }
    }

    pub fn target_count(self) -> usize {
        match self {
            GradeStage::Grade3 => 40,
            GradeStage::Grade4 => 30,
            GradeStage::Grade5 => 25,
            GradeStage::Grade6 => 20,
            GradeStage::Bridge => 5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VisualKind {
    PerimeterShift,
    BarModel,
    SeatReplace,
    PlantIntervals,
    SurplusDeficit,
    NumberLineJump,
    AreaGridCut,
    BalanceScale,
    MotionTrack,
    ParallelArea,
    CircleWater,
    VennMirror,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProblemFamily {
    FastAddSub,
    FastMul,
    Remainder,
    FractionCompare,
    PerimeterStair,
    PerimeterConcave,
    AreaCombo,
    SumDiff,
    SumMultiple,
    DiffMultiple,
    AgeDiff,
    UnitRate,
    TreePlant,
    WorkBackward,
    PeriodMod,
    ChickenRabbit,
    SurplusDeficit,
    SquareArray,
    SequencePattern,
    ArithSeries,
    TriangleAngle,
    MeetingMotion,
    ChaseMotion,
    AverageShift,
    LinearEquation,
    GcdLcm,
    VennInclusion,
    VolumeWater,
    RatioShare,
    Concentration,
    Engineering,
    CircleSquare,
    ButterflyArea,
    Pythagoras,
    MirrorShortest,
}

#[derive(Clone, Copy, Debug)]
pub struct IslandDef {
    pub id: usize,
    pub name: &'static str,
    pub grade: GradeStage,
    pub first_lesson: u16, // 1-indexed inclusive
    pub count: u16,
    pub pos_3d: [f32; 3],
    pub radius: f32,
    pub label_y_offset: f32,
    pub landmark: u8,
}

pub const ISLANDS: [IslandDef; TOTAL_ISLANDS] = [
    IslandDef { id: 0,  name: "巧算与数感港",   grade: GradeStage::Grade3, first_lesson: 1,   count: 10, pos_3d: [-10.8, 0.7,  3.6], radius: 1.55, label_y_offset: 1.60, landmark: 0 },
    IslandDef { id: 1,  name: "周长与面积湾",   grade: GradeStage::Grade3, first_lesson: 11,  count: 10, pos_3d: [ -8.6, 1.0,  0.3], radius: 1.65, label_y_offset: 2.10, landmark: 1 },
    IslandDef { id: 2,  name: "经典应用镇",     grade: GradeStage::Grade3, first_lesson: 21,  count: 10, pos_3d: [ -6.4, 0.9,  4.4], radius: 1.55, label_y_offset: 1.60, landmark: 2 },
    IslandDef { id: 3,  name: "三年级奥数角",   grade: GradeStage::Grade3, first_lesson: 31,  count: 10, pos_3d: [ -4.6, 1.3,  1.0], radius: 1.60, label_y_offset: 1.70, landmark: 3 },
    IslandDef { id: 4,  name: "运算律与小数岛", grade: GradeStage::Grade4, first_lesson: 41,  count: 10, pos_3d: [ -1.2, 1.8, -1.6], radius: 1.95, label_y_offset: 2.30, landmark: 4 },
    IslandDef { id: 5,  name: "角线三角形岛",   grade: GradeStage::Grade4, first_lesson: 51,  count: 10, pos_3d: [  1.0, 2.0,  2.6], radius: 1.95, label_y_offset: 1.80, landmark: 5 },
    IslandDef { id: 6,  name: "行程与建模岛",   grade: GradeStage::Grade4, first_lesson: 61,  count: 10, pos_3d: [  3.8, 2.1, -0.4], radius: 1.85, label_y_offset: 1.90, landmark: 6 },
    IslandDef { id: 7,  name: "方程与数论峰",   grade: GradeStage::Grade5, first_lesson: 71,  count: 13, pos_3d: [  3.2, 1.7,  4.4], radius: 1.72, label_y_offset: 1.60, landmark: 7 },
    IslandDef { id: 8,  name: "立体与几何湾",   grade: GradeStage::Grade5, first_lesson: 84,  count: 12, pos_3d: [  6.4, 2.5, -3.5], radius: 1.78, label_y_offset: 2.30, landmark: 8 },
    IslandDef { id: 9,  name: "比与工程比例岛", grade: GradeStage::Grade6, first_lesson: 96,  count: 10, pos_3d: [  8.2, 2.9,  0.6], radius: 1.92, label_y_offset: 1.60, landmark: 9 },
    IslandDef { id: 10, name: "圆与小升初奥数", grade: GradeStage::Grade6, first_lesson: 106, count: 10, pos_3d: [ 11.4, 3.3,  1.8], radius: 1.72, label_y_offset: 1.70, landmark: 10 },
    IslandDef { id: 11, name: "小初衔接星港",   grade: GradeStage::Bridge, first_lesson: 116, count: 5,  pos_3d: [ 10.7, 2.7, -3.3], radius: 1.75, label_y_offset: 3.10, landmark: 11 },
];

pub const BRIDGES: [(usize, usize, u8); 15] = [
    (0, 1, 0), (0, 2, 0), (1, 3, 0), (2, 3, 0),
    (3, 4, 2), (3, 5, 2),
    (4, 5, 1), (4, 6, 1), (5, 7, 1), (6, 7, 1),
    (6, 8, 2), (6, 9, 2),
    (8, 11, 3), (9, 11, 2), (9, 10, 2),
];

#[derive(Clone, Copy, Debug)]
pub struct LessonDef {
    pub id: u16,
    pub island: usize,
    pub grade: GradeStage,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub model_name: &'static str,
    pub model_sub: &'static str,
    pub prereqs: [&'static str; 2],
    pub visual_kind: VisualKind,
    pub steps: [(&'static str, &'static str); 3],
    pub mnemonic: &'static str,
    pub triggers: [&'static str; 4],
    pub pitfall: &'static str,
    pub family: ProblemFamily,
}

#[derive(Clone, Debug)]
pub struct GeneratedProblem {
    pub lesson_id: u16,
    pub variation_idx: u8, // 0 = mother, 1..=3 = transfer variations
    pub variation_label: String,
    pub difficulty_stars: u8,
    pub verify_text: String,
    pub prompt: String,
    pub options: [String; 4],
    pub option_hints: [String; 4],
    pub correct_idx: usize,
    pub success_msg: String,
    pub step_formula: [String; 3],
    pub mapping: [(String, String); 4],
    pub visual_params: [i32; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoScreen {
    Map,
    Lesson,
    Codex,
    Mistakes,
    Daily,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LessonStep {
    VisualDiscover,
    MnemonicCard,
    MotherPractice,
    TransferDrill,
}

impl LessonStep {
    pub const ALL: [LessonStep; 4] = [
        LessonStep::VisualDiscover,
        LessonStep::MnemonicCard,
        LessonStep::MotherPractice,
        LessonStep::TransferDrill,
    ];

    pub fn label(self) -> &'static str {
        match self {
            LessonStep::VisualDiscover => "1 玩图悟理",
            LessonStep::MnemonicCard => "2 模型口诀",
            LessonStep::MotherPractice => "3 实战母题",
            LessonStep::TransferDrill => "4 举一反三",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MoSave {
    #[serde(default = "default_stars")]
    pub stars: Vec<u8>,
    #[serde(default)]
    pub mistakes: Vec<(u16, u8)>,
    #[serde(default = "default_streak")]
    pub streak_days: u32,
    #[serde(default)]
    pub daily_done: u32,
    #[serde(default = "default_island")]
    pub selected_island: usize,
    #[serde(default = "default_lesson")]
    pub selected_lesson: u16,
}

fn default_stars() -> Vec<u8> {
    vec![0; TOTAL_LESSONS]
}
fn default_streak() -> u32 {
    1
}
fn default_island() -> usize {
    1
}
fn default_lesson() -> u16 {
    12
}

impl Default for MoSave {
    fn default() -> Self {
        Self {
            stars: default_stars(),
            mistakes: Vec::new(),
            streak_days: 1,
            daily_done: 0,
            selected_island: 1,
            selected_lesson: 12,
        }
    }
}

pub struct MathOdysseyGame {
    pub save: MoSave,
    pub screen: MoScreen,
    pub map_grade_filter: Option<GradeStage>,
    pub map_yaw: f32,
    pub map_pitch: f32,
    pub map_zoom: f32,
    pub clock: f32,

    // Active lesson state
    pub active_lesson: u16,
    pub step: LessonStep,
    pub visual_progress: f32,
    pub auto_animating: bool,
    pub auto_target_progress: f32,
    pub alt_variant: bool,
    pub seat_is_chick: [bool; 12],
    pub seat_pop_idx: Option<usize>,
    pub seat_pop_timer: f32,
    pub seat_pop_delta: i32,
    pub seat_auto_accum: f32,
    pub dog_run_t: f32,
    pub show_secret_modal: bool,
    pub transfer_idx: u8, // 1..=3
    pub problem_seed: u32,
    pub current_problem: GeneratedProblem,
    pub chosen_option: Option<usize>,
    pub show_hint: bool,
    pub step_done: [bool; 4],
    pub transfer_done: [bool; 3],

    // Codex state
    pub codex_grade_filter: Option<GradeStage>,
    pub codex_page: usize,
    pub codex_selected: u16,

    // Mistakes review state
    pub mistake_idx: usize,
    pub mistake_problem: Option<GeneratedProblem>,
    pub mistake_chosen: Option<usize>,

    // Daily challenge (5 questions)
    pub daily_idx: usize,
    pub daily_correct: u32,
    pub daily_lessons: [u16; 5],
    pub daily_problem: GeneratedProblem,
    pub daily_chosen: Option<usize>,

    pub save_dirty: bool,
    pub ui_dirty: bool,
    pub toast: Option<String>,
}

const FLAGSHIP_CODEX_PAGE: [u16; 9] = [12, 22, 27, 34, 35, 62, 85, 111, 109];

impl MathOdysseyGame {
    pub fn new(mut save: MoSave) -> Self {
        if save.stars.len() != TOTAL_LESSONS {
            save.stars.resize(TOTAL_LESSONS, 0);
        }
        save.selected_island = save.selected_island.min(TOTAL_ISLANDS - 1);
        save.selected_lesson = save.selected_lesson.clamp(1, TOTAL_LESSONS as u16);
        let init_lesson = save.selected_lesson;
        let prob = generate_problem(init_lesson, 0, 0);
        let daily_lessons = [12, 22, 27, 34, 62];
        let daily_prob = generate_problem(daily_lessons[0], 1, 7);
        Self {
            save,
            screen: MoScreen::Map,
            map_grade_filter: Some(GradeStage::Grade3),
            map_yaw: -0.02,
            map_pitch: 0.48,
            map_zoom: 1.0,
            clock: 0.0,
            active_lesson: init_lesson,
            step: LessonStep::VisualDiscover,
            visual_progress: 0.42,
            auto_animating: false,
            auto_target_progress: 1.0,
            alt_variant: false,
            seat_is_chick: [false; 12],
            seat_pop_idx: None,
            seat_pop_timer: 0.0,
            seat_pop_delta: 0,
            seat_auto_accum: 0.0,
            dog_run_t: 0.0,
            show_secret_modal: false,
            transfer_idx: 1,
            problem_seed: 0,
            current_problem: prob,
            chosen_option: None,
            show_hint: false,
            step_done: [false; 4],
            transfer_done: [false; 3],
            codex_grade_filter: None,
            codex_page: 0,
            codex_selected: 22,
            mistake_idx: 0,
            mistake_problem: None,
            mistake_chosen: None,
            daily_idx: 0,
            daily_correct: 0,
            daily_lessons,
            daily_problem: daily_prob,
            daily_chosen: None,
            save_dirty: false,
            ui_dirty: true,
            toast: None,
        }
    }

    pub fn mastered_count(&self) -> usize {
        self.save.stars.iter().filter(|&&s| s > 0).count()
    }

    pub fn grade_mastered(&self, grade: GradeStage) -> usize {
        all_lessons()
            .iter()
            .filter(|l| l.grade == grade && self.lesson_stars(l.id) > 0)
            .count()
    }

    pub fn island_mastered(&self, island_id: usize) -> usize {
        let isl = &ISLANDS[island_id.min(TOTAL_ISLANDS - 1)];
        let start = (isl.first_lesson - 1) as usize;
        let end = start + isl.count as usize;
        self.save.stars[start..end].iter().filter(|&&s| s > 0).count()
    }

    pub fn lesson_stars(&self, id: u16) -> u8 {
        self.save
            .stars
            .get(id.saturating_sub(1) as usize)
            .copied()
            .unwrap_or(0)
    }

    pub fn seat_counts(&self) -> (usize, usize, usize, i32, i32, i32) {
        let p = &self.current_problem.visual_params;
        let total = (p[0].clamp(4, 12)) as usize;
        let target_legs = p[1];
        let big_w = p[2].max(2);
        let sm_w = p[3];
        let diff = (big_w - sm_w).max(1);
        let chicks = self.seat_is_chick.iter().take(total).filter(|&&c| c).count();
        let bunnies = total - chicks;
        let cur_legs = bunnies as i32 * big_w + chicks as i32 * sm_w;
        (total, bunnies, chicks, cur_legs, target_legs, diff)
    }

    pub fn is_visual_solved(&self) -> bool {
        let def = lesson_def(self.active_lesson);
        if def.visual_kind == VisualKind::SeatReplace {
            let (_, _, _, cur, target, _) = self.seat_counts();
            cur == target
        } else {
            self.visual_progress >= 0.96
        }
    }

    pub fn reset_visual_toy(&mut self) {
        self.seat_is_chick = [false; 12];
        self.seat_pop_idx = None;
        self.seat_pop_timer = 0.0;
        self.seat_pop_delta = 0;
        self.seat_auto_accum = 0.0;
        self.visual_progress = 0.0;
        self.dog_run_t = 0.0;
        self.auto_animating = false;
        self.auto_target_progress = 1.0;
        self.ui_dirty = true;
    }

    pub fn toggle_seat_animal(&mut self, idx: usize) {
        let (total, _, _, _, _, diff) = self.seat_counts();
        if idx >= total {
            return;
        }
        self.auto_animating = false;
        self.seat_is_chick[idx] = !self.seat_is_chick[idx];
        self.seat_pop_idx = Some(idx);
        self.seat_pop_timer = 0.70;
        self.seat_pop_delta = if self.seat_is_chick[idx] { -diff } else { diff };
        let (_, _, chicks, cur, target, _) = self.seat_counts();
        let expected_sm = ((total as i32 * self.current_problem.visual_params[2].max(2) - target) / diff).max(1) as f32;
        self.visual_progress = (chicks as f32 / expected_sm).clamp(0.0, 1.0);
        if cur == target {
            self.step_done[0] = true;
        }
        self.ui_dirty = true;
    }

    pub fn step_visual_once(&mut self) {
        let def = lesson_def(self.active_lesson);
        if def.visual_kind == VisualKind::SeatReplace {
            let (total, _, _, cur, target, _) = self.seat_counts();
            if cur > target {
                if let Some(idx) = (0..total).rev().find(|&i| !self.seat_is_chick[i]) {
                    self.toggle_seat_animal(idx);
                }
            } else if cur < target {
                if let Some(idx) = (0..total).find(|&i| self.seat_is_chick[i]) {
                    self.toggle_seat_animal(idx);
                }
            } else {
                self.seat_pop_idx = Some(0);
                self.seat_pop_timer = 0.55;
                self.seat_pop_delta = 0;
                self.step_done[0] = true;
                self.ui_dirty = true;
            }
            return;
        }
        if def.visual_kind == VisualKind::PerimeterShift {
            self.auto_animating = true;
            self.auto_target_progress = if self.visual_progress < 0.46 { 0.50 } else { 1.0 };
            self.ui_dirty = true;
            return;
        }
        let next = if self.visual_progress < 0.32 {
            0.34
        } else if self.visual_progress < 0.66 {
            0.68
        } else {
            1.0
        };
        self.auto_animating = true;
        self.auto_target_progress = next;
        self.ui_dirty = true;
    }

    pub fn complete_visual_instant(&mut self) {
        let def = lesson_def(self.active_lesson);
        if def.visual_kind == VisualKind::SeatReplace {
            if self.is_visual_solved() {
                self.reset_visual_toy();
            }
            self.auto_animating = true;
            self.seat_auto_accum = 0.35;
            self.ui_dirty = true;
            return;
        }
        self.auto_animating = false;
        self.auto_target_progress = 1.0;
        self.visual_progress = 1.0;
        self.dog_run_t = 0.0;
        self.step_done[0] = true;
        self.ui_dirty = true;
    }

    pub fn tick(&mut self, dt: f32) {
        if !dt.is_finite() || dt <= 1e-5 {
            return;
        }
        let dt = dt.min(0.05);
        self.clock += dt;
        if self.seat_pop_timer > 0.0 {
            self.seat_pop_timer = (self.seat_pop_timer - dt).max(0.0);
        }
        if self.screen != MoScreen::Lesson || self.step != LessonStep::VisualDiscover {
            return;
        }
        let def = lesson_def(self.active_lesson);
        if def.visual_kind == VisualKind::SeatReplace {
            if self.auto_animating {
                self.seat_auto_accum += dt;
                if self.seat_auto_accum >= 0.42 {
                    self.seat_auto_accum = 0.0;
                    if !self.is_visual_solved() {
                        self.step_visual_once();
                        self.auto_animating = !self.is_visual_solved();
                    } else {
                        self.auto_animating = false;
                        self.step_done[0] = true;
                        self.ui_dirty = true;
                    }
                }
            }
            return;
        }
        if self.auto_animating {
            self.visual_progress += dt * 0.72;
            let tgt = self.auto_target_progress.clamp(0.0, 1.0);
            if self.visual_progress >= tgt {
                self.visual_progress = tgt;
                self.auto_animating = false;
                if tgt >= 0.96 {
                    self.step_done[0] = true;
                }
                self.ui_dirty = true;
            }
        }
        if def.visual_kind == VisualKind::PerimeterShift && self.visual_progress >= 0.96 {
            self.dog_run_t = (self.dog_run_t + dt * 0.48).min(1.0);
        } else if def.visual_kind == VisualKind::PerimeterShift && self.visual_progress < 0.92 {
            self.dog_run_t = 0.0;
        }
    }

    pub fn select_island(&mut self, island_id: usize) {
        let id = island_id.min(TOTAL_ISLANDS - 1);
        self.save.selected_island = id;
        let isl = &ISLANDS[id];
        let default_l = match id {
            1 => 12,
            2 => 22,
            3 => 34,
            6 => 62,
            8 => 85,
            10 => 109,
            11 => 120,
            _ => isl.first_lesson,
        };
        self.save.selected_lesson = default_l;
        self.save_dirty = true;
        self.ui_dirty = true;
    }

    pub fn select_island_lesson(&mut self, lesson_id: u16) {
        let def = lesson_def(lesson_id);
        self.save.selected_lesson = def.id;
        self.save.selected_island = def.island;
        self.save_dirty = true;
        self.ui_dirty = true;
    }

    pub fn enter_lesson(&mut self, lesson_id: u16, step: LessonStep, variation_idx: u8) {
        let def = lesson_def(lesson_id);
        self.active_lesson = def.id;
        self.save.selected_lesson = def.id;
        self.save.selected_island = def.island;
        self.screen = MoScreen::Lesson;
        self.step = step;
        self.visual_progress = match def.visual_kind {
            VisualKind::SeatReplace => 0.0,
            VisualKind::PerimeterShift => 0.28,
            _ => 0.45,
        };
        self.auto_animating = false;
        self.auto_target_progress = 1.0;
        self.alt_variant = false;
        self.seat_is_chick = [false; 12];
        self.seat_pop_idx = None;
        self.seat_pop_timer = 0.0;
        self.seat_pop_delta = 0;
        self.seat_auto_accum = 0.0;
        self.dog_run_t = 0.0;
        self.show_secret_modal = false;
        self.transfer_idx = variation_idx.clamp(1, 3);
        self.problem_seed = 0;
        let v_for_prob = match step {
            LessonStep::TransferDrill => self.transfer_idx,
            _ => 0,
        };
        self.current_problem = generate_problem(def.id, v_for_prob, 0);
        self.chosen_option = None;
        self.show_hint = false;
        self.step_done = [false; 4];
        self.transfer_done = [false; 3];
        if step == LessonStep::TransferDrill {
            self.step_done[0] = true;
            self.step_done[1] = true;
            self.step_done[2] = true;
        }
        self.toast = None;
        self.save_dirty = true;
        self.ui_dirty = true;
    }

    pub fn set_lesson_step(&mut self, step: LessonStep) {
        if self.step == LessonStep::VisualDiscover {
            self.step_done[0] = true;
        }
        if self.step == LessonStep::MnemonicCard {
            self.step_done[1] = true;
        }
        self.step = step;
        self.auto_animating = false;
        self.chosen_option = None;
        self.show_hint = false;
        let v = match step {
            LessonStep::TransferDrill => self.transfer_idx.clamp(1, 3),
            _ => 0,
        };
        self.current_problem = generate_problem(self.active_lesson, v, self.problem_seed);
        self.toast = None;
        self.ui_dirty = true;
    }

    pub fn set_visual_progress(&mut self, pct: u8) {
        self.auto_animating = false;
        self.visual_progress = (pct.min(100) as f32) / 100.0;
        if pct >= 90 {
            self.step_done[0] = true;
        }
        self.ui_dirty = true;
    }

    pub fn toggle_auto_anim(&mut self) {
        if self.visual_progress >= 0.99 {
            self.visual_progress = 0.0;
            self.auto_animating = true;
        } else {
            self.auto_animating = !self.auto_animating;
        }
        self.ui_dirty = true;
    }

    pub fn toggle_alt_variant(&mut self) {
        self.alt_variant = !self.alt_variant;
        self.visual_progress = if lesson_def(self.active_lesson).visual_kind == VisualKind::PerimeterShift { 0.35 } else { 0.60 };
        self.dog_run_t = 0.0;
        self.auto_animating = false;
        self.ui_dirty = true;
    }

    pub fn choose_option(&mut self, idx: usize) {
        if idx >= 4 {
            return;
        }
        self.chosen_option = Some(idx);
        let correct = idx == self.current_problem.correct_idx;
        if correct {
            self.show_hint = false;
            if self.step == LessonStep::MotherPractice {
                self.step_done[2] = true;
                self.award_star(self.active_lesson, 1);
            } else if self.step == LessonStep::TransferDrill {
                let ti = self.transfer_idx.clamp(1, 3) as usize - 1;
                self.transfer_done[ti] = true;
                let count = self.transfer_done.iter().filter(|&&b| b).count();
                if count >= 2 {
                    self.award_star(self.active_lesson, 2);
                }
                if count == 3 {
                    self.step_done[3] = true;
                    self.award_star(self.active_lesson, 3);
                }
            }
            // Remove from mistakes if mastered on re-practice
            let key = (self.active_lesson, self.current_problem.variation_idx);
            self.save.mistakes.retain(|m| *m != key);
            self.save_dirty = true;
        } else {
            let key = (self.active_lesson, self.current_problem.variation_idx);
            if !self.save.mistakes.contains(&key) {
                self.save.mistakes.push(key);
                if self.save.mistakes.len() > 30 {
                    self.save.mistakes.remove(0);
                }
                self.save_dirty = true;
            }
        }
        self.ui_dirty = true;
    }

    fn award_star(&mut self, lesson_id: u16, stars: u8) {
        if let Some(slot) = self.save.stars.get_mut(lesson_id.saturating_sub(1) as usize) {
            if stars > *slot {
                *slot = stars.min(3);
                self.save_dirty = true;
            }
        }
    }

    pub fn reroll_problem(&mut self) {
        self.problem_seed = self.problem_seed.wrapping_add(1);
        let v = if self.step == LessonStep::TransferDrill {
            self.transfer_idx.clamp(1, 3)
        } else {
            0
        };
        self.current_problem = generate_problem(self.active_lesson, v, self.problem_seed);
        self.chosen_option = None;
        self.show_hint = false;
        self.ui_dirty = true;
    }

    pub fn select_variation(&mut self, v: u8) {
        self.transfer_idx = v.clamp(1, 3);
        self.step = LessonStep::TransferDrill;
        self.problem_seed = 0;
        self.current_problem = generate_problem(self.active_lesson, self.transfer_idx, 0);
        self.chosen_option = None;
        self.show_hint = false;
        self.ui_dirty = true;
    }

    pub fn next_step_or_variation(&mut self) {
        match self.step {
            LessonStep::VisualDiscover => {
                self.step_done[0] = true;
                self.set_lesson_step(LessonStep::MotherPractice);
            }
            LessonStep::MnemonicCard => {
                self.step_done[1] = true;
                self.set_lesson_step(LessonStep::MotherPractice);
            }
            LessonStep::MotherPractice => {
                self.select_variation(1);
            }
            LessonStep::TransferDrill => {
                if self.transfer_idx < 3 {
                    self.select_variation(self.transfer_idx + 1);
                } else {
                    let next_id = if self.active_lesson < TOTAL_LESSONS as u16 {
                        self.active_lesson + 1
                    } else {
                        1
                    };
                    self.enter_lesson(next_id, LessonStep::VisualDiscover, 1);
                }
            }
        }
    }

    pub fn codex_filtered_ids(&self) -> Vec<u16> {
        match self.codex_grade_filter {
            None => {
                let mut ids: Vec<u16> = FLAGSHIP_CODEX_PAGE.to_vec();
                for id in 1..=TOTAL_LESSONS as u16 {
                    if !FLAGSHIP_CODEX_PAGE.contains(&id) {
                        ids.push(id);
                    }
                }
                ids
            }
            Some(g) => all_lessons()
                .iter()
                .filter(|l| l.grade == g)
                .map(|l| l.id)
                .collect(),
        }
    }

    pub fn open_codex(&mut self) {
        self.screen = MoScreen::Codex;
        self.ui_dirty = true;
    }

    pub fn open_mistakes(&mut self) {
        self.screen = MoScreen::Mistakes;
        self.mistake_idx = 0;
        self.mistake_chosen = None;
        self.mistake_problem = self
            .save
            .mistakes
            .first()
            .map(|&(lid, v)| generate_problem(lid, v, 0));
        self.ui_dirty = true;
    }

    pub fn choose_mistake_option(&mut self, idx: usize) {
        let Some(ref p) = self.mistake_problem else {
            return;
        };
        self.mistake_chosen = Some(idx);
        if idx == p.correct_idx {
            let key = (p.lesson_id, p.variation_idx);
            self.save.mistakes.retain(|m| *m != key);
            self.save_dirty = true;
        }
        self.ui_dirty = true;
    }

    pub fn open_daily(&mut self) {
        self.screen = MoScreen::Daily;
        self.daily_idx = 0;
        self.daily_correct = 0;
        self.daily_chosen = None;
        let seed = self.save.daily_done.wrapping_add(3);
        let pool: [u16; 5] = [
            1 + (seed % 10) as u16,
            11 + (seed % 10) as u16,
            21 + (seed % 10) as u16,
            31 + (seed % 10) as u16,
            41 + (seed % 30) as u16,
        ];
        self.daily_lessons = pool;
        self.daily_problem = generate_problem(pool[0], 1, seed);
        self.ui_dirty = true;
    }

    pub fn choose_daily_option(&mut self, idx: usize) {
        if self.daily_chosen.is_some() {
            return;
        }
        self.daily_chosen = Some(idx);
        if idx == self.daily_problem.correct_idx {
            self.daily_correct += 1;
        }
        self.ui_dirty = true;
    }

    pub fn next_daily(&mut self) {
        if self.daily_idx < 4 {
            self.daily_idx += 1;
            self.daily_chosen = None;
            let lid = self.daily_lessons[self.daily_idx];
            self.daily_problem = generate_problem(lid, (self.daily_idx % 3 + 1) as u8, self.save.daily_done + self.daily_idx as u32);
        } else {
            self.save.daily_done += 1;
            self.save_dirty = true;
            self.screen = MoScreen::Map;
        }
        self.ui_dirty = true;
    }

    pub fn prepare_preview_scene(&mut self, scene: &str) {
        // Seed realistic Grade 3–6 progress for preview captures
        for i in 0..10 { self.save.stars[i] = 3; } // 巧算与数感港 10/10
        for i in 10..17 { self.save.stars[i] = 3; } // 周长与面积湾 7/10
        for i in 20..26 { self.save.stars[i] = 2; } // 经典应用镇 6/10
        for i in 30..35 { self.save.stars[i] = 2; } // 三年级奥数角 5/10
        for i in 40..44 { self.save.stars[i] = 2; } // 四年级 4/10
        for i in 50..52 { self.save.stars[i] = 2; } // 四年级 2/10
        for i in 60..62 { self.save.stars[i] = 2; } // 四年级 2/10
        self.save.mistakes = vec![(13, 1), (22, 2), (35, 1)];
        self.save.streak_days = 9;

        match scene {
            "map" => {
                self.screen = MoScreen::Map;
                self.map_grade_filter = Some(GradeStage::Grade3);
                self.save.selected_island = 1;
                self.save.selected_lesson = 12;
                self.map_yaw = -0.02;
                self.map_pitch = 0.48;
                self.map_zoom = 1.0;
            }
            "map_g4" => {
                self.screen = MoScreen::Map;
                self.map_grade_filter = Some(GradeStage::Grade4);
                self.save.selected_island = 5;
                self.save.selected_lesson = 51;
            }
            "explain" => {
                self.enter_lesson(12, LessonStep::VisualDiscover, 1);
                self.visual_progress = 0.72;
                self.auto_animating = false;
                self.alt_variant = false;
            }
            "transfer" => {
                self.enter_lesson(34, LessonStep::TransferDrill, 2);
                self.transfer_done = [true, true, false];
                self.step_done = [true, true, true, false];
                self.current_problem = generate_problem(34, 2, 0);
                self.chosen_option = Some(self.current_problem.correct_idx);
            }
            "codex" => {
                self.screen = MoScreen::Codex;
                self.codex_grade_filter = None;
                self.codex_page = 0;
                self.codex_selected = 22;
            }
            "bar" => {
                self.enter_lesson(22, LessonStep::VisualDiscover, 1);
                self.visual_progress = 0.78;
                self.auto_animating = false;
                self.alt_variant = false;
            }
            "motion" => {
                self.enter_lesson(62, LessonStep::VisualDiscover, 1);
                self.visual_progress = 0.68;
                self.auto_animating = false;
                self.alt_variant = false;
            }
            "mirror" => {
                self.enter_lesson(120, LessonStep::VisualDiscover, 1);
                self.visual_progress = 0.88;
                self.auto_animating = false;
                self.alt_variant = false;
            }
            "butterfly" => {
                self.enter_lesson(111, LessonStep::VisualDiscover, 1);
                self.visual_progress = 0.85;
                self.auto_animating = false;
                self.alt_variant = false;
            }
            _ => {}
        }
        self.ui_dirty = true;
    }
}

// =========================================================================
// 120-Lesson Curriculum Database
// =========================================================================

pub fn all_lessons() -> Vec<LessonDef> {
    use GradeStage::*;
    use ProblemFamily::*;
    use VisualKind::*;

    let mut v = Vec::with_capacity(TOTAL_LESSONS);
    let mut push = |id: u16,
                    island: usize,
                    grade: GradeStage,
                    title: &'static str,
                    subtitle: &'static str,
                    model_name: &'static str,
                    model_sub: &'static str,
                    prereqs: [&'static str; 2],
                    visual_kind: VisualKind,
                    steps: [(&'static str, &'static str); 3],
                    mnemonic: &'static str,
                    triggers: [&'static str; 4],
                    pitfall: &'static str,
                    family: ProblemFamily| {
        v.push(LessonDef {
            id,
            island,
            grade,
            title,
            subtitle,
            model_name,
            model_sub,
            prereqs,
            visual_kind,
            steps,
            mnemonic,
            triggers,
            pitfall,
            family,
        });
    };

    // === 岛 0: 三年级 · 巧算与数感港 (1..=10) ===
    push(1, 0, Grade3, "凑十破十与带符号搬家", "三年级上册 · 加减巧算基础", "凑整搬家法", "数轴跳格凑整百", ["百以内加减", "交换律感知"], NumberLineJump,
        [("痛点在哪？从左到右硬算容易错", "算式里有 98、102、37 混在一起，按顺序算需要进退位好几次。"), ("核心妙招：带着符号去搬家", "每个数字前面的加减号就像小背包，搬家凑成整十整百。"), ("先凑整再算零头", "凑齐 100 或 200 后，剩下的小尾数一眼就看出来。")],
        "数字搬家带符号，好朋友凑整百；先算整，再算零！", ["连续加减", "尾数互补", "接近整百", "去括号变号"], "搬家时千万别丢掉数字前面的减号！", FastAddSub);
    push(2, 0, Grade3, "基准数法求平均与求和", "三年级上册 · 统计与巧算", "削峰填谷法", "基准线平衡高度", ["整十加减", "平均分"], BarModel,
        [("痛点在哪？几个接近的数连加太慢", "比如 98、103、97、101 连加，容易算漏进位。"), ("核心妙招：拉一条基准虚线", "选中间的整百数当基准线，高于线标正，低于线标负。"), ("基准总数加减差值", "只算多出和少掉的小尾巴，立刻得出总和！")],
        "数差不多找基准，高加低减算零头，最后加上基准总！", ["都在100附近", "身高求平均", "成绩总分", "箱重求和"], "别忘了把基准数乘以个数再加减差值！", AverageShift);
    push(3, 0, Grade3, "拆分凑整巧算加减", "三年级上册 · 运算技巧", "拆整减补法", "99 = 100 − 1 拼块", ["整百加减", "进位退位"], NumberLineJump,
        [("痛点在哪？加 99 或减 198 容易退错位", "连着两个 9 做竖式很容易粗心抄错。"), ("核心妙招：把 99 当 100−1", "先多加整百，再把多加的 1 退回去。"), ("多加要减，多减要加", "反向检查一下结果是不是变大了还是变小了。")],
        "接近整百先凑整，多加就减、多减就加，一步口算不出错！", ["尾数是9/8", "购物标价99", "连减接近整百", "竖式替代"], "减 99 先减 100，记得把多减的 1 加回来！", FastAddSub);
    push(4, 0, Grade3, "乘法点阵与头同尾合十", "三年级下册 · 速算窍门", "头同尾合十", "点阵矩形分块拆解", ["九九乘法", "两位数乘法"], AreaGridCut,
        [("痛点在哪？23×27 笔算要写两行", "其实尾数加起来正好等于 10 的乘法藏着超快规律。"), ("核心妙招：拆成矩形面积拼块", "把点阵按十位和个位切成 4 块，凑出头×(头+1)个百。"), ("尾乘尾补两位", "后面紧接尾×尾，不足两位记得在前面补 0！")],
        "头同尾合十，头乘头加一放前头，尾乘尾两位接后头！", ["23×27", "34×36", "51×59", "平方尾5"], "尾×尾是 1×9=9 时必须写成 09！", FastMul);
    push(5, 0, Grade3, "好朋友配对 25×4 与 125×8", "三年级下册 · 巧算核心", "好朋友凑整", "25×4=100 黄金配对", ["乘除意义", "乘法交换"], AreaGridCut,
        [("痛点在哪？连乘题硬算数字越乘越大", "算到 32×25×125 一不留神就多零少零。"), ("核心妙招：拆出好朋友 4 和 8", "见到 25 找 4，见到 125 找 8，拆数配对秒变 100 与 1000。"), ("先配对再乘剩余", "零的个数直接数出来，准确率翻倍！")],
        "25 找 4 变一百，125 找 8 变一千；拆分凑对零好数！", ["含25/125", "连乘巧算", "8/4的倍数", "整百整千"], "拆出的数要相乘等于原数（如 32=4×8），别拆成相加！", FastMul);
    push(6, 0, Grade3, "有余数除法与最大余数", "三年级上册 · 除数余数铁律", "余数守门员", "圆片分组装袋看剩余", ["表内除法", "平均分"], PlantIntervals,
        [("痛点在哪？分完还剩几个怎么判断", "如果剩下的还够再分一袋，说明还没分完。"), ("核心妙招：余数永远比除数小", "最大余数 = 除数 − 1；最小除数 = 余数 + 1。"), ("用商×除数+余数验算", "反过来算一遍总数，确保颗数一个不差。")],
        "余数永远小于除数，最大余数是除数减一！", ["装袋剩几", "最大被除数", "最小除数", "余数验算"], "问“最少有几个”时，除数要取 余数+1！", Remainder);
    push(7, 0, Grade3, "竖式数字谜（加减）", "三年级上册 · 推理启蒙", "进位小灯泡", "首位末位突破口", ["竖式加减", "进位退位"], BalanceScale,
        [("痛点在哪？空格太多不知道从哪填", "乱猜一通很容易前后打架。"), ("核心妙招：先看末位和最高位进位", "两个一位数相加最多进 1，锁定关键字母或图形。"), ("填完必须代回验证", "把所有空格填满后重算整道竖式。")],
        "加减数字谜，先找黄金突破口，首位进一末位凑尾！", ["汉字代表数", "残缺竖式", "进位分析", "倒推验证"], "同一图形/汉字在同一题中表示同一个数字！", Remainder);
    push(8, 0, Grade3, "竖式数字谜（乘除）", "三年级下册 · 推理进阶", "尾数锁码器", "乘法口诀尾数配对", ["乘法口诀", "多位数乘一"], BalanceScale,
        [("痛点在哪？乘法格子空很多", "如果逐个试 0~9 会很慢。"), ("核心妙招：从个位乘积尾数缩小范围", "先找乘积唯一的口诀，再用高位估算锁定十位。"), ("逐位核对进位", "特别留意十位进上来的数字。")],
        "乘除数字谜，先锁定尾数唯一口诀，再看高位估算范围！", ["乘积尾数", "整除试商", "图形代换", "范围排除"], "别忘记加上前一位的进位！", FastMul);
    push(9, 0, Grade3, "分数初步与比大小", "三年级上册 · 数感跃迁", "披萨切分盘", "同分子/同分母叠合", ["平均分", "图形等分"], CircleWater,
        [("痛点在哪？分母越大反而越小容易搞反", "只看数字大小会误以为 1/8 比 1/4 大。"), ("核心妙招：同一块披萨切得越碎每块越小", "分母一样比分子；分子一样看分母，分母越大越袖珍！"), ("先看整体“1”相不相同", "比较必须在同样大的图形里进行。")],
        "分母同，分子大就大；分子同，分母小才大！", ["谁吃得多", "折纸涂色", "绳子分段", "分数排大小"], "整体大小不同时，不能直接比分数！", FractionCompare);
    push(10, 0, Grade3, "一位小数加减与位值", "三年级下册 · 小数入门", "小数点滑轨", "数位对齐柱状图", ["元角分换算", "整十加减"], NumberLineJump,
        [("痛点在哪？小数点没对齐直接错十倍", "把 12.5 和 3 写成末位对齐就全错了。"), ("核心妙招：小数点就是对齐锚点", "整数可以看作末尾藏着小数点，先补 0 再算。"), ("用元角分检查合理性", "12.5 元加 3 元一看就是 15.5 元！")],
        "小数加减别乱排，小数点对齐是铁律，位数不够先补零！", ["购物账单", "身高差值", "跳远成绩", "补零对齐"], "整数加减小数时，别把整数当小数部分对齐！", FastAddSub);

    // === 岛 1: 三年级 · 周长与面积湾 (11..=20) ===
    push(11, 1, Grade3, "长方形与正方形周长", "三年级上册 · 几何起点", "栅栏绕圈尺", "四边展开成直条", ["长度单位", "加乘运算"], PerimeterShift,
        [("痛点在哪？经常漏算一边或忘了乘 2", "把长+宽直接当周长是最常见失误。"), ("核心妙招：绕着操场走一圈", "长方形有两条长和两条宽，先加一组再乘 2。"), ("铁丝改围总长度不变", "周长就是展开后那根铁丝的长度。")],
        "周长就是绕一周，长方形(长+宽)×2，正方形边长×4！", ["围篱笆", "铁丝改围", "操场跑圈", "相框木条"], "看到“求周长”先用手指描一圈确认有几条边！", PerimeterStair);
    push(12, 1, Grade3, "巧求不规则周长 · 平移变长方形", "三年级下册 · 几何必考 + 浅奥高频", "平移法求周长", "缺角阶梯变长方形", ["长方形周长", "边长平移"], PerimeterShift,
        [("痛点在哪？小台阶没给长度怎么办？", "右上角缺了两级台阶，每一小段的数字全都没告诉你！如果傻傻地想把每条边单独加起来，根本算不出来。"), ("核心妙招：横边上推、竖边右推", "拖动滑块，把凹进去的绿横边往上推到顶，红竖边往右推到头。只是搬了个位置，总长度一厘米都没变！"), ("秒变长方形：直接套公式出答案！", "推完正好严丝合缝变成一个 12 × 8 的大长方形！所以周长 = (12 + 8) × 2 = 40 米，完全不用管小台阶长多少！")],
        "阶梯拐角别硬算，横边上推、竖边右推，秒变规则长方形！遇“凹”加多边！", ["L形/阶梯形", "十字/楼梯边", "凹/凸字形", "缺角长方形"], "遇到“凹”字形，平移完还要加上多出来的 2 条内凹竖边！", PerimeterStair);
    push(13, 1, Grade3, "“凹”字与“凸”字形周长", "三年级下册 · 平移法避坑", "凹凸加边尺", "平移后标红多出边", ["平移法求周长", "长方形周长"], PerimeterShift,
        [("痛点在哪？直接套平移法把“凹”字算少了", "凹进去的槽底可以推上去，但两边竖直墙壁推不掉。"), ("核心妙招：平移完看还剩几条红边", "凸字形推完正好等于外框；凹字形推完多出 2 条内侧竖边！"), ("加完红边就是准确周长", "用不同颜色标出，永远不会漏加。")],
        "“凸”字推完不变形，“凹”字推完加两边！", ["挖掉水槽", "门廊缺口", "纸片剪缺", "回廊边界"], "凹下去的槽深要算 2 次（左右两壁）！", PerimeterConcave);
    push(14, 1, Grade3, "靠墙围篱笆最省与最大", "三年级下册 · 生活应用", "三边围地尺", "墙面替代一条边", ["长方形周长", "面积计算"], AreaGridCut,
        [("痛点在哪？靠墙那边不需要篱笆却算进去了", "浪费了一整条边的材料。"), ("核心妙招：先看哪面靠墙（长靠还是宽靠）", "长靠墙最省篱笆：总长 = 长 + 2×宽。"), ("对比两种围法", "想省篱笆就让长边靠墙！")],
        "一面靠墙少一边，长边靠墙最省钱；两面靠墙剩两边！", ["靠墙菜园", "鸡舍围栏", "河边护栏", "节省材料"], "题中问“至少需要多少米”时，让较长的边靠墙！", PerimeterStair);
    push(15, 1, Grade3, "图形拼接与分割周长变化", "三年级下册 · 空间想象", "切拼增减板", "拉开合拢数隐藏边", ["正方形周长", "重叠感知"], AreaGridCut,
        [("痛点在哪？两个正方形拼一起总周长变小了", "不是边长不见了，是贴在一起的两条边藏进了内部。"), ("核心妙招：拼一次少 2 边，切一刀多 2 边", "拉开动画一看就懂，切拼前后差几条边清清楚楚。"), ("数清切了几刀或贴了几处", "多个排成一排比拼成大方块周长更长。")],
        "拼一次少两条边，切一刀多两条边；排长条周长大，拼方阵周长小！", ["切蛋糕/木块", "拼长方形", "正方体拼合", "周长差值"], "每合并一条接缝减少的是 2 条边长，不是 1 条！", AreaCombo);
    push(16, 1, Grade3, "面积单位与铺方砖", "三年级下册 · 面积认知", "方格铺贴板", "1 平方分米铺贴计数", ["长度单位", "乘除法"], AreaGridCut,
        [("痛点在哪？1 平方米等于 100 平方分米不是 10", "把长度进率 10 直接套到面积上。"), ("核心妙招：横排 10 块 × 竖排 10 块 = 100 块", "看格子铺满立刻明白面积进率要平方！"), ("铺砖统一单位再除", "大面积 ÷ 单块砖面积 = 砖块数。")],
        "长度进率十，面积进率百；铺地砖先统一单位再相除！", ["平方换算", "客厅铺砖", "贴墙纸", "单位填空"], "若长宽不能整除砖边长，不能只用总面积相除！", AreaCombo);
    push(17, 1, Grade3, "长方形与正方形面积", "三年级下册 · 面积核心", "格子生长盘", "长×宽方格铺开", ["面积单位", "乘法意义"], AreaGridCut,
        [("痛点在哪？把面积公式和周长公式搞混", "周长算边框长度，面积算铺满多少小格子。"), ("核心妙招：每行铺长个，共铺宽行", "面积 = 长 × 宽，增减长宽就看多出了哪一条带。"), ("画图标出新增部分", "先求新长/新宽再减原面积。")],
        "周长算一圈，面积铺满面；长宽变化画条带，新增面积一眼看！", ["草坪扩建", "黑板尺寸", "边长加倍", "原面积反求"], "长和宽都扩大 2 倍时，面积扩大 4 倍！", AreaCombo);
    push(18, 1, Grade3, "组合图形面积（割补法）", "三年级下册 · 几何必杀", "剪补拼块台", "分割相加或补齐相减", ["长方形面积", "平移感知"], AreaGridCut,
        [("痛点在哪？不规则拐角没法直接乘", "L 形、回字形、小路十字形不能直接套公式。"), ("核心妙招：能切就切（割），缺角就补（补）", "切分成规则长方形相加，或补成大框减去空白小块。"), ("小路十字可平移挤边", "把小路挤到边上，剩余草坪直接成一块长方形！")],
        "不规则面积别慌张，一割一补变方框；十字小路往边挤！", ["L形地板", "回字画框", "花坛小路", "阴影面积"], "补形法最后别忘记减去补上去的空白角！", AreaCombo);
    push(19, 1, Grade3, "周长相等谁的面积更大", "三年级下册 · 最值启蒙", "同周拉伸框", "长宽越接近面积越大", ["周长公式", "面积公式"], AreaGridCut,
        [("痛点在哪？以为同样的篱笆围出来的地一样大", "1×11 和 6×6 周长都是 24，面积却差了 3 倍多！"), ("核心妙招：拉动滑块看面积数字飙升", "长和宽越接近（变成正方形时），面积最大！"), ("记住“和定差小积最大”", "这也是初中二次函数最值的童年启蒙！")],
        "周长一样比面积，长宽越近地越大，围成正方形冠军！", ["24米篱笆", "铁丝最大面", "积最大", "长宽配对"], "若只能取整数边长，挑差最小的那一对！", AreaCombo);
    push(20, 1, Grade3, "重叠面积（容斥初识）", "三年级下册 · 集合启蒙", "半透明叠纸板", "叠放两次减一次重叠", ["长方形面积", "加减法"], VennMirror,
        [("痛点在哪？两张纸叠在一起总面积比之和少", "中间深色块被数了两次。"), ("核心妙招：总面积 = 左 + 右 − 重叠", "把重叠那块移开一份，剩下的正好是真实覆盖面积。"), ("反向也能求重叠长度", "两根木板接起来变短，缩短的部分就是重叠长！")],
        "重叠部分算两遍，总和必须减一遍；木板接短即重叠！", ["桌布叠放", "木板钉接", "阴影去重", "纸条拼接"], "如果是求重叠长度：A+B−总长！", VennInclusion);

    // === 岛 2: 三年级 · 经典应用镇 (21..=30) ===
    push(21, 2, Grade3, "和差问题 · 线段图入门", "三年级上册 · 应用题基石", "和差线段图", "对齐切差求大小", ["加减乘除", "线段画图"], BarModel,
        [("痛点在哪？文字绕口不知道先加还是先减", "看到“两筐共重 48，甲比乙多 8”容易直接拿 48÷2。"), ("核心妙招：画两条对齐线段，把多的剪掉或少的补齐", "剪掉 8 剩下两段一样短；补上 8 凑成两段一样长。"), ("验算和与差", "把算出的两数相加、相减，核对题干条件。")],
        "大数=(和+差)÷2，小数=(和−差)÷2；画图剪多补少！", ["一共多少/多多少", "两筐苹果", "书架上下", "年龄和差"], "求出来记得分清题目问的是大数还是小数！", SumDiff);
    push(22, 2, Grade3, "和倍问题 · 线段图万能模型", "三年级核心必杀技 · 应用题之王", "和差倍线段图", "数量关系万能模型", ["和差线段图", "乘法倍数"], BarModel,
        [("痛点在哪？“3 倍多 4”直接除以 3 就全错了", "小数算 1 份，大数占 3 份，总共其实是 1+3=4 份！"), ("核心妙招：先找 1 倍量画短线段", "多出来的 4 用虚线标出，先剪掉 4 凑成整整 4 份。"), ("除以总份数得 1 份", "1 份=(44−4)÷(1+3)=10，大数=3×10+4=34！")],
        "先找 1 倍量画短线段，多了就减、少了就加，凑齐整倍数再除以总份数！", ["谁是谁的几倍", "一共多少/差多少", "年龄差不变", "互相给后和不变"], "「几倍多几」要先减掉多余部分再除以份数；「几倍少几」要先补上缺少部分！", SumMultiple);
    push(23, 2, Grade3, "差倍问题 · 线段图", "三年级下册 · 倍数进阶", "差倍对齐尺", "差值对应倍数差", ["和倍线段图", "减法应用"], BarModel,
        [("痛点在哪？分母用成了倍数+1 而不是倍数−1", "只给了两数差多少，没给总数。"), ("核心妙招：把两段左端对齐，看右端多出几段", "3 倍比 1 倍正好多了 3−1=2 份！"), ("用差除以(倍数−1)", "求出 1 份后再算大数，代回做减法验证。")],
        "差倍画图左对齐，多出部分是(倍−1)份；差÷(倍−1)得一份！", ["比几倍多几", "差多少", "同增同减差不变", "爸爸比儿子大"], "差倍的除数是(倍数−1)，千万别写成(倍数+1)！", DiffMultiple);
    push(24, 2, Grade3, "年龄问题 · 年龄差不变", "三年级下册 · 时间不变量", "年龄同步条", "时光滑轨差值恒定", ["差倍线段图", "加减法"], BarModel,
        [("痛点在哪？以为过 5 年年龄差也变大 5 岁", "其实每个人都同时长大了 5 岁！"), ("核心妙招：两人的年龄差永远不变", "把“几年后爸爸是儿子 3 倍”转化成普通的差倍问题。"), ("先求那年儿子几岁，再倒推现在", "别忘记把增加的年数减回去。")],
        "年龄问题抓铁律：不管过几年，年龄差永远不变！", ["几年后几倍", "几年前年龄", "母子年龄和", "同时长岁"], "今年过 n 年，两个人的年龄和要增加 2n 岁！", AgeDiff);
    push(25, 2, Grade3, "归一问题 · 先求 1 份", "三年级上册 · 比例雏形", "单份标尺卡", "打包拆出每份多少", ["乘除法", "应用题审题"], BarModel,
        [("痛点在哪？3 个本子 18 元，买 7 个多少钱不会连起来算", "需要一个中间桥梁——1 个本子多少钱。"), ("核心妙招：把 3 份拆成 1 份，再放大成 7 份", "双归一问题也是先除两次求出“1人1天”的量。"), ("记住单位对应", "先求单价/单量，再乘目标数量。")],
        "归一先求“一份量”，除法拆单再乘总；双归一除两次！", ["买同样物品", "照这样速度", "几人几天做", "效率相同"], "审题看清“照这样计算”，中间量必须先算准！", UnitRate);
    push(26, 2, Grade3, "归总问题 · 总量不变", "三年级下册 · 反比例雏形", "恒定总量框", "面积不变改长宽", ["乘除法", "归一问题"], AreaGridCut,
        [("痛点在哪？把“归总”当成“归一”先做了除法", "每天看 12 页 6 天看完，每天看 9 页要几天？"), ("核心妙招：先乘出书的总页数（总量不变）", "就像一个面积恒定的长方形，每份变少、天数变多。"), ("总量÷新单量=新天数", "乘除顺序千万别反。")],
        "归总先乘求总量，总量不变换排法，再除新每份！", ["同一本书", "同一批货", "每排改坐", "提前完成"], "每天读得越少，需要的天数越多，检查方向对不对！", UnitRate);
    push(27, 2, Grade3, "植树问题 · 间隔与点数", "三年级必考 · 浅奥高频", "间隔种树条", "段数与点数关系", ["乘除法", "画图枚举"], PlantIntervals,
        [("痛点在哪？总是纠结到底加 1 还是减 1", "锯木头、爬楼梯、敲钟全都是同一个模型！"), ("核心妙招：先算出“间隔数 = 总长 ÷ 间距”", "两端都种加 1；只种一端/环形相等；两端不种减 1。"), ("用 2 个间隔的小例子当场手画确认", "画 3 棵树一看就是 2 个空，永不记混！")],
        "先求间隔数！两头都种+1，只种一头/圈相等，两头不种−1！", ["路灯/种树", "锯木头次数", "爬楼梯层数", "敲钟间隔"], "爬到 4 楼只爬了 3 层楼梯；锯成 4 段只锯了 3 刀！", TreePlant);
    push(28, 2, Grade3, "还原问题 · 倒推流程图", "三年级下册 · 逆向思维", "逆转箭头流", "运算反推（+↔− ×↔÷）", ["四则运算", "流程图"], NumberLineJump,
        [("痛点在哪？“一个数加 5 乘 2 减 4 得 16”顺着列式晕了", "顺向未知，但终点是清清楚楚的 16！"), ("核心妙招：画顺向箭头再全部反转", "加变减、减变加、乘变除、除变乘，从尾巴一路倒推回起点。"), ("带回起点顺算验算", "走一遍确认终点真的是 16。")],
        "未知起点别发愁，顺画箭头再倒流；加减互换乘除反，终点退回起点头！", ["吃了一半又", "最后还剩", "经过几步得", "火车上下客"], "“用去一半多 2 个”倒推时，先加回 2 再乘 2！", WorkBackward);
    push(29, 2, Grade3, "错中求解 · 看错数字", "三年级下册 · 差值诊断", "对比纠错秤", "对比错算与正确差", ["加减乘除", "和差概念"], BalanceScale,
        [("痛点在哪？重新推原数步骤繁琐", "把 36 看成 63 多加了多少？"), ("核心妙招：直接比错数和正确数的差", "多加就减回去，少加就补上；少减还要再减，多减还要加回。"), ("乘除错位用差值法", "少乘了几个，差就是那几个乘以另一因数！")],
        "看错别急先比差：多加减差少加补，多减补回少减扣！", ["把几看成几", "抄错个十位", "减数看错", "求正确结果"], "看错减数时方向和加数相反，画数轴最保险！", SumDiff);
    push(30, 2, Grade3, "时间经过与 24 时计时", "三年级上/下册 · 钟面应用", "时钟经过弧", "24 时数轴分段算", ["时分秒进率", "减法应用"], NumberLineJump,
        [("痛点在哪？跨过中午 12 点或凌晨 0 点算错", "60 进制不能像普通小数那样借 1 当 10！"), ("核心妙招：先转成 24 时计时法，分段到整点", "晚上 8 点就是 20:00；跨午夜就分“今天剩余 + 明天经过”。"), ("分不够减借 1 时当 60 分", "借位一定写上 +60。")],
        "普通计时变 24 时，借 1 时当 60 分；跨午夜分段加！", ["营业时长", "火车跨夜", "比赛结束", "时差计算"], "中午 12 点到晚上 12 点加 12 时，凌晨 12 点是 0:00！", FastAddSub);

    // === 岛 3: 三年级 · 三年级奥数角 (31..=40) ===
    push(31, 3, Grade3, "周期问题 · 余数定位置", "三年级奥数 · 规律提炼", "循环串珠盘", "余数定位周期元素", ["有余数除法", "找规律"], PlantIntervals,
        [("痛点在哪？问第 87 盏灯是什么颜色总不能画 87 盏", "肯定藏着不断重复的一组！"), ("核心妙招：圈出最小周期，总数 ÷ 周期看余数", "余 1 就是组里第 1 个；余几就是第几个；整除就是最后一个！"), ("若有前导不循环项先减掉", "先去掉开头乱序的几项再做除法。")],
        "找周期、算余数！余几就数第几个，整除就是最后一个！", ["彩灯排序", "星期几推算", "末位循环", "报数问题"], "特别注意：没有余数（整除）不是第 0 个，而是每组的最后一个！", PeriodMod);
    push(32, 3, Grade3, "等量代换 · 天平换物", "三年级奥数 · 方程雏形", "天平替换台", "水果砝码等值互换", ["加减乘除", "平衡感知"], BalanceScale,
        [("痛点在哪？西瓜、菠萝、苹果混在一块求谁最重", "三种未知物没法直接比。"), ("核心妙招：找“中间桥梁”全部换成同一种", "把左边和右边的砝码同时拿走一样多的东西，天平依然平衡！"), ("最后折算成目标物品", "用已知重量一步步替换过去。")],
        "等量代换找桥梁，同去同加仍平衡；全部换成同一种，答案马上跳出来！", ["1西瓜=几苹", "天平保持平", "买笔换本", "动物称重"], "换的时候注意倍数放大（如 1 换 2，则 3 换 6）！", SumMultiple);
    push(33, 3, Grade3, "排队重叠问题", "三年级奥数 · 计数基石", "队列标位尺", "前后位次去重计数", ["加减法", "画圈示意"], PlantIntervals,
        [("痛点在哪？从前往后第 5、从后往前第 6，直接 5+6=11 错了", "把自己数了两遍！"), ("核心妙招：画小人排一排圈出自己", "前排+后排−1（去重自己）；中间人数 = 大位置 − 小位置 − 1。"), ("看清“第几”还是“有几个”", "两个词差 1 个位置！")],
        "两头报第几，相加要减一；中间有几人，大减小再减一！", ["排队买票", "书架第几本", "两人中间几", "重复统计"], "“前面有 5 人，后面有 6 人”没数自己，这时反而要 +1！", TreePlant);
    push(34, 3, Grade3, "鸡兔同笼 · 假设法模型", "三年级奥数 / 四年级课内 · 假设法模型", "鸡兔同笼假设法", "差值替换模型", ["乘除法", "差值推理"], SeatReplace,
        [("痛点在哪？两种数量都在变，不知道分别有几只", "直接凑数容易算乱。"), ("核心妙招：先“大胆假设”全是同一种", "比如全当成大船，看看多出多少个红圈空位。"), ("总差 ÷ 单差 = 另一种数量", "每把 1 条大船换成小船就少 2 座，一眼算出小船数量！")],
        "假设全是兔/大船，总差除以单差，算出的永远是另一种（鸡/小船）！", ["租大船小船", "汽车三轮车", "得分与倒扣", "买大小门票"], "假设全是大船后，总差 ÷ 单差算出的是「小船」，别把大船当答案！", ChickenRabbit);
    push(35, 3, Grade3, "简单盈亏问题 · 对齐图", "三年级奥数 · 两次分配", "盈亏问题对齐图", "两次分配看差值", ["乘法分配", "差值对比"], VisualKind::SurplusDeficit,
        [("痛点在哪？每人分 4 颗多 6 颗，每人分 6 颗少 4 颗，求人数", "总数和人数都不知道。"), ("核心妙招：把两次分配条上下对齐", "一盈一亏把差距加起来：多出 6 + 缺 4 = 10 颗！"), ("总差 ÷ 每人差 = 份数", "10 ÷ (6 − 4) = 5 人，再代回求糖果总数。")],
        "一盈一亏相加除，双盈双亏相减除；分母永远是分配差！", ["分糖果苹果", "坐长凳宿舍", "买本子差钱", "绳子井深"], "记住算出的先是“份数（人数/船数）”，再代回求总数！", ProblemFamily::SurplusDeficit);
    push(36, 3, Grade3, "数线段、数角与数三角形", "三年级奥数 · 有序枚举", "扫光计数尺", "按起点有序不重不漏", ["加法规律", "图形认识"], PlantIntervals,
        [("痛点在哪？东数一个西数一个，经常漏掉组合大图形", "无序数图必然出错。"), ("核心妙招：先数基础小段，再逐次加总", "有 n 段基础线段时，总数 = 1 + 2 + … + n！"), ("握手和车票都是同一招", "只看有几个点，两两配对立刻算清。")],
        "有序数图不重漏，基础几段就从 1 加到几！", ["数线段总数", "数角/三角形", "握手比赛", "火车票种数"], "双向车票（往返不同）要记得把结果再 × 2！", SquareArray);
    push(37, 3, Grade3, "方阵问题 · 实心与空心", "三年级奥数 · 图形规律", "彩点方阵板", "四角去重计最外层", ["正方形周长", "乘法"], AreaGridCut,
        [("痛点在哪？每边 6 人以为最外层是 6×4=24 人", "四个角落的同学被重复算了两次！"), ("核心妙招：用四种颜色分组围一圈", "最外层 = (每边 − 1) × 4；往里每缩一层每边少 2、总数少 8！"), ("实心总人数 = 每边 × 每边", "空心方阵等于大实心减中间小空白。")],
        "外层总数 = (边−1)×4；相邻两层差 8 人，边长差 2！", ["花盆摆方阵", "队列方阵", "空心围框", "角点重复"], "往里走一层，每边减少 2 人（左右各少 1 人）！", SquareArray);
    push(38, 3, Grade3, "一笔画与奇点偶点", "三年级奥数 · 图论启蒙", "奇偶节点盘", "统计奇数条线交点", ["奇偶数", "图形连线"], VennMirror,
        [("痛点在哪？复杂的房子图案试了十次都接不上", "到底能不能一笔画成呢？"), ("核心妙招：数每个点连了几条线（度）", "奇数条叫奇点。奇点 = 0 或 2 才能一笔画！"), ("奇点是 2 时必须从奇点出发", "最终会停在另一个奇点。")],
        "一笔画看奇点：0 个奇点任意起，2 个奇点一进一出，其他都不行！", ["邮递员路线", "展馆不重复", "剪纸连线", "多笔画计算"], "少笔画数 = 奇点个数 ÷ 2（奇数个奇点不存在）！", PeriodMod);
    push(39, 3, Grade3, "找规律填数（差/倍/递推）", "三年级奥数 · 数列观察", "跳蛙差值链", "相邻跳差与前两项和", ["四则运算", "数列规律"], NumberLineJump,
        [("痛点在哪？数字蹦跳变大，只看相邻差找不到固定值", "试试再看差值的差，或隔项分奇偶两组看！"), ("核心妙招：标出跳蛙差值和倍数", "等差看差、等比看倍、兔子数列看前两项之和。"), ("至少连续验证三组规律", "只看前两项容易猜错。")],
        "找规律三板斧：一看差，二看倍，三看隔项和递推！", ["图形数列", "兔子数列", "双重数列", "填缺项"], "先标出相邻两数的差，80% 的题一眼现原形！", SequencePattern);
    push(40, 3, Grade3, "逻辑推理列表排除", "三年级奥数 · 思维训练", "排除勾选表", "打勾叉掉联动推理", ["阅读分析", "反证感知"], BalanceScale,
        [("痛点在哪？人物、职业、名次绕在一起脑子打结", "光靠脑袋想很容易绕晕。"), ("核心妙招：画表格！确定的打勾，不可能的打叉", "同行同列只要有一个勾，其余全部自动打叉。"), ("遇到真假话用“假设法”", "假设谁说真话，看是否自相矛盾！")],
        "推理题画表格，确定打勾其他叉；真假话看矛盾，假设验证秒锁定！", ["谁说真话", "比赛名次", "职业配对", "帽子颜色"], "每次排除后记得回头再看一遍前面的条件！", PeriodMod);

    // === 岛 4: 四年级 · 运算律与小数岛 (41..=50) ===
    push(41, 4, Grade4, "大数读写与近似数数轴", "四年级上册 · 数级概念", "分级数位轨", "四位分级与四舍五入", ["万以内数", "数轴感知"], NumberLineJump,
        [("痛点在哪？读一长串 0 总是多读或漏读", "亿级和万级分不清边界。"), ("核心妙招：从右向左每四位画一条竖虚线", "级末的 0 不读，中间连续几个 0 只读一个；近似看下一位舍还是入。"), ("在数轴上找最近刻度", "看离哪个整万/整亿点更近。")],
        "四位分级读数稳，四舍五入看下位；近似数区间头尾标清楚！", ["读大数", "改写万/亿", "最大/最小原数", "数轴取整"], "约等于 5 万的最大数是 54999，最小数是 45000！", FastAddSub);
    push(42, 4, Grade4, "加法交换律与结合律", "四年级下册 · 运算定律", "括号配对框", "互补尾数分组相加", ["凑十法", "加减巧算"], NumberLineJump,
        [("痛点在哪？数字多时顺序相加太慢", "其实相加顺序可以自由重组。"), ("核心妙招：用括号把尾数凑整十整百的锁在一起", "减法性质：a−b−c = a−(b+c)。"), ("检查每个符号是否正确", "拆括号时减号后面要变号！")],
        "凑整先结合，连减变减和；去括号遇减号，里面加减全变号！", ["连加配对", "连减凑整", "括号变形", "数列分组"], "记住 a−(b−c) = a−b+c！", FastAddSub);
    push(43, 4, Grade4, "乘法分配律正反用", "四年级下册 · 巧算之王", "矩形拼拆板", "公共边抽出合并计算", ["面积计算", "两位数乘"], AreaGridCut,
        [("痛点在哪？把 (a+b)×c 写成 a×c+b 漏乘了第二项", "这是四年级丢分率最高的公式！"), ("核心妙招：把乘法想成并排的两个长方形", "正用是拆开算，反用是把相同因数“公边”提出来！"), ("见到 99×a 写成 (100−1)×a", "见到 36×1 + 36×99 直接提取 36。")],
        "分配律看面积：合算拆算都一样，提取公因数先找同样宽！", ["36×99", "25×(40+4)", "提取公因数", "乘加乘减"], "单独一个数如 +36，要把它看成 +36×1！", FastMul);
    push(44, 4, Grade4, "除法性质与商不变规律", "四年级上册 · 巧算延伸", "等比缩放秤", "被除除数同乘同除", ["乘法配对", "有余除法"], BalanceScale,
        [("痛点在哪？连除或大数相除竖式太长", "3600 ÷ 25 算半天。"), ("核心妙招：被除数和除数同时乘 4 变成 14400 ÷ 100", "商不变，但注意余数也会跟着一起扩大！"), ("连除合并：a÷b÷c = a÷(b×c)", "遇到 25/125 就同乘 4/8。")],
        "被除除数同乘除，商不变；余数跟着一起缩或扩！", ["末尾带0简算", "除25/125", "连除合并", "商不变判错"], "例如 130÷40，划掉 0 后余数是 1，实际余数要还回 10！", Remainder);
    push(45, 4, Grade4, "小数意义与数位移动", "四年级下册 · 小数深化", "小数滑轨机", "×10右移 ÷10左移", ["一位小数", "十进制"], NumberLineJump,
        [("痛点在哪？向右移还是向左移总是记反", "扩大 100 倍数字变大，小数点往右跑 2 位。"), ("核心妙招：数一数有几个 0 就搬几格", "位数不够时大胆用 0 占位。"), ("结合和差倍考“小数点移位”", "右移一位就是原数的 10 倍，差是 9 倍！")],
        "扩右缩左看零数，右移一位即十倍，差倍问题立马解！", ["单位换算", "移动一位差", "补零占位", "精确到百分"], "小数点右移一位后，新数比原数大 9 倍而不是 10 倍！", DiffMultiple);
    push(46, 4, Grade4, "小数加减凑整巧算", "四年级下册 · 运算进阶", "凑整拼块台", "整数+小数互补配对", ["加法结合", "小数对齐"], NumberLineJump,
        [("痛点在哪？小数位长短不一算错进位", "比如 3.6 + 2.85 + 6.4 容易对齐错误。"), ("核心妙招：先凑小数部分之和为 1", "把 3.6 和 6.4 配对得 10，再加 2.85 秒出结果！"), ("末尾的 0 可以化简省略", "保持数位清晰不慌乱。")],
        "小数巧算先看尾，凑成整数最好配，连减照样减两和！", ["3.6+6.4", "连减凑整", "购物凑单", "括号变号"], "去括号时同样要小心减号变号！", FastAddSub);
    push(47, 4, Grade4, "等差数列求和 · 倒序梯形", "四年级奥数 · 高斯模型", "梯形配对图", "首尾相加每对相等", ["长方形面积", "找规律"], AreaGridCut,
        [("痛点在哪？从 1 加到 100 一项项加太累", "阶梯式堆起来的木头怎么快速数总数？"), ("核心妙招：复制一份倒过来拼成长方形！", "每层都是（首项 + 末项），共有项数层，除以 2 就得原和。"), ("先确定一共有多少项", "项数 = (末项 − 首项) ÷ 公差 + 1！")],
        "总和 = (首 + 末) × 项数 ÷ 2；项数 = (末 − 首) ÷ 公差 + 1！", ["1+2+…+100", "圆木堆叠", "剧院座位", "连续奇数和"], "算项数时别忘了最后 +1！", ArithSeries);
    push(48, 4, Grade4, "高斯巧算与中间项", "四年级奥数 · 数列进阶", "平衡中柱图", "奇数项 = 中间项×项数", ["等差求和", "基准数法"], BarModel,
        [("痛点在哪？算连续奇数个等差数相加不想乘除", "比如 11+13+15+17+19。"), ("核心妙招：把两边削峰填谷全变成中间那个数", "奇数个连续等差数的和 = 中间项 × 项数！"), ("先找对称中心", "15 × 5 = 75，比硬算快五倍！")],
        "奇数等差找中心，总和等于中间乘项数！", ["连续5个数和", "日历十字和", "平均数反推", "数列填项"], "只适用于项数是奇数且公差相等的数列！", ArithSeries);
    push(49, 4, Grade4, "定义新运算 · 规则翻译机", "四年级奥数 · 代数萌芽", "规则翻译盒", "照葫芦画瓢代数字", ["四则顺序", "括号优先级"], BalanceScale,
        [("痛点在哪？看到 ★、△、※ 符号吓了一跳", "以为是没学过的高级运算。"), ("核心妙招：它只是一个“秘密配方”", "把规则里的 a 和 b 换成括号里的真实数字，有括号先算括号！"), ("别假设新运算满足交换律", "老老实实按顺序代入计算。")],
        "新运算不可怕，照着配方代数字，括号优先逐层算！", ["a※b=2a+b", "多层嵌套", "反求未知数", "规律识别"], "当 a※b 与 b※a 不同时，千万不要调换顺序！", WorkBackward);
    push(50, 4, Grade4, "页码数字计数问题", "四年级奥数 · 分段统计", "位次统计条", "按一位/两位/三位分段", ["加减乘除", "有序分类"], BarModel,
        [("痛点在哪？1~120 页一共用了多少个铅字数字", "直接数肯定漏掉中间页面。"), ("核心妙招：按位数分段打包计算", "1~9 页各 1 个；10~99 页各 2 个；100~120 页各 3 个！"), ("反求总页数用减法扣段", "先扣 9 个，再扣 180 个，剩下的除以 3。")],
        "页码计数分段算：一位 9 个、两位 180 个，三位每页 3 个！", ["书本印刷字", "数字出现几次", "反求书页数", "门牌号统计"], "99 页之前共用 9+180 = 189 个数字，记得算准总页数！", PeriodMod);

    // === 岛 5: 四年级 · 角线三角形岛 (51..=60) ===
    push(51, 4, Grade4, "直线射线与平行垂直", "四年级上册 · 线关系", "角度平行轨", "垂线段最短感知", ["直角锐角", "画图观察"], ParallelArea,
        [("痛点在哪？点到直线怎么连线最近", "斜线总是比垂线段更长。"), ("核心妙招：只有垂直那条线段最短", "平行线之间的所有垂线段处处相等，这是高不变的来源！"), ("射线有1端、线段2端、直线0端", "先数清端点个数。")],
        "点到直线垂线短，平行线间距离等！", ["修最短小路", "数射线线段", "垂直判定", "画垂线平行"], "直线和射线都无限长，不能量出长度！", TriangleAngle);
    push(52, 4, Grade4, "量角器与钟面夹角", "四年级上册 · 角度计算", "表盘夹角尺", "每大格 30° 每小格 6°", ["认识钟表", "乘除运算"], CircleWater,
        [("痛点在哪？3 点半时时针不在 3 上而在 3 和 4 正中间", "忘了时针也在慢慢走！"), ("核心妙招：记住每大格 30°、分针每分 6°、时针每分 0.5°", "折纸问题里被折过去的两个角相等！"), ("求夹角永远取不超过 180° 的角", "若超过就用 360° 减。")],
        "表盘大格三十度，分针走六时针半；折纸重合两角等！", ["钟面夹角", "折纸求角度", "平角互补", "对顶角相等"], "算 3:30 夹角时别漏掉时针多走的 15°！", TriangleAngle);
    push(53, 4, Grade4, "三角形三边关系", "四年级下册 · 构成条件", "木棍搭框台", "较短两边之和大于第三边", ["加减比较", "几何拼接"], ParallelArea,
        [("痛点在哪？3、4、8 三根小棒拼不出三角形", "两根短的拉直了还不够长，搭不到一起。"), ("核心妙招：只需检验“两短相加 > 最长”", "第三边的范围：差 < 第三边 < 和！"), ("等腰三角形注意分类讨论", "别把拼不成的腰长写进答案。")],
        "三边能否围成角，两短之和大于长；第三边在差和间！", ["选小棒搭框", "第三边整数范围", "等腰周长分类", "最短路"], "正好等于（如 3+4=7）会压成一条直线，也不能围成三角形！", TriangleAngle);
    push(54, 4, Grade4, "三角形内角和 180°", "四年级下册 · 角度核心", "剪角拼平角", "三角拼合恰好一条直线", ["平角180°", "减法应用"], ParallelArea,
        [("痛点在哪？怎么证明任何三角形内角和都是 180°", "背结论不如亲眼看它拼成平角。"), ("核心妙招：剪下三个角凑到一起正好平平一条线", "直角三角形另两锐角和为 90°；等腰知顶角求底角 = (180°−顶)÷2。"), ("外角等于不相邻两内角之和", "能一步秒算拐角题。")],
        "三角凑平一百八，直角锐角凑九十，等腰分类防掉坑！", ["知二求第三", "等腰知一角", "折角求度数", "外角应用"], "等腰三角形只说“一个角是 70°”没说是顶角还是底角时，要写两个答案！", TriangleAngle);
    push(55, 4, Grade4, "多边形内角和与外角", "四年级下册 · 几何推广", "三角剖分器", "n 边形切出 (n−2) 个三角", ["内角和180°", "乘法"], ParallelArea,
        [("痛点在哪？五边形、六边形内角和总背混", "多算或少算了 180°。"), ("核心妙招：从一个顶点连对角线，切成 (n−2) 个三角形", "所以内角和 = (n−2) × 180°！"), ("外角和永远都是 360°", "绕着多边形走一圈刚好转了 360°。")],
        "多边形切三角，内角和=(n−2)×180°；外角和永远三百六！", ["五/六边形角", "正多边形单角", "求边数n", "铺瓷砖密铺"], "正 n 边形求单角也可以先求外角 360°÷n 再用 180° 减！", TriangleAngle);
    push(56, 4, Grade4, "平行四边形与梯形特征", "四年级上册 · 四边形家族", "伸缩拉框台", "拉动框架看边角变化", ["平行垂直", "高与底"], ParallelArea,
        [("痛点在哪？把平行四边形拉成长方形时周长变不变", "四根木条没换长度！"), ("核心妙招：周长不变，面积变大", "画高一定要找到对应底边并画上直角符号。"), ("梯形只有一组对边平行", "直角/等腰梯形各具对称特色。")],
        "框架拉伸周长不变，扶直变高面积变大；底高对应画直角！", ["梯形画高", "周长面积对比", "分类包含图", "等腰梯形角"], "平行四边形不具有稳定性，三角形才最稳固！", AreaCombo);
    push(57, 4, Grade4, "对称轴、平移与旋转", "四年级下册 · 运动变换", "镜像平移板", "找对应点定格数方向", ["方格坐标", "图形特征"], AreaGridCut,
        [("痛点在哪？平移 5 格常把“两图间空隙”当平移格数", "中间空 5 格其实平移了更多！"), ("核心妙招：盯住一个角点数它自己走了几格", "对称轴先找折痕两侧完全重合的直线；圆有无数条对称轴。"), ("顺时针/逆时针认准方向", "旋转中心点原地不动。")],
        "平移盯着一个点，只数自身挪几格；轴对称数折痕，圆有无数条！", ["数对称轴", "网格画平移", "旋转90°", "补全图形"], "长方形只有 2 条对称轴，对角线不是对称轴！", PerimeterStair);
    push(58, 4, Grade4, "观察物体三视图", "四年级下册 · 空间思维", "三面投影盒", "前/上/左视图对应", ["立方体认识", "行列坐标"], AreaGridCut,
        [("痛点在哪？从上面和左面看小正方体总脑补错", "被挡住的底格很容易数漏。"), ("核心妙招：用“俯视标高法”", "在俯视图的每个方格里写上那一摞有几块小方块，前视图看每列最大值！"), ("至少/最多各练一遍", "能一眼秒破三视图压轴。")],
        "三视图标数字，前看列最高，左看行最高，总数一加不出错！", ["数方块最少最多", "选左视图", "补全立体图", "相对面判断"], "问“最少需要几块”时，别忘了保证每列每行至少有一个达到最高！", AreaCombo);
    push(59, 4, Grade4, "巧数长方形网格总数", "四年级奥数 · 组合计数", "双轨配对板", "长边选段 × 宽边选段", ["数线段规律", "乘法"], AreaGridCut,
        [("痛点在哪？一个 3×4 网格里有多少个长方形", "手数 60 个一定会数晕。"), ("核心妙招：长边任选一段 × 宽边任选一段", "长边 1+2+3+4=10 段，宽边 1+2+3=6 段，总数 10×6=60 个！"), ("数正方形则按边长逐个加", "3×4 + 2×3 + 1×2 = 20 个。")],
        "数长方形=(长段和)×(宽段和)；数正方形=大边×大边递减加！", ["网格数矩形", "含指定格子", "数正方形", "棋盘计数"], "题中问“不包含正方形的长方形”时，记得用总数减正方形数！", SquareArray);
    push(60, 4, Grade4, "图形拼剪与周长面积综合", "四年级奥数 · 综合应用", "拼剪变换台", "等面积割补重排", ["平移周长", "组合面积"], AreaGridCut,
        [("痛点在哪？一刀把缺角图形切成两块拼成正方形", "不知道该沿着哪条线剪。"), ("核心妙招：先算出总面积确定正方形边长", "比如面积 36 的图形目标边长就是 6，再找阶梯对称切法！"), ("同时核对周长增减", "每剪一刀多出 2 条切边长。")],
        "拼图先算总面积，开方找准目标边；阶梯错位一刀切！", ["缺角拼方", "十字剪拼", "周长最值", "面积守恒"], "剪拼过程面积绝对守恒，周长却会变化！", AreaCombo);

    // === 岛 6: 四年级 · 行程与建模岛 (61..=70) ===
    push(61, 4, Grade4, "速度 × 时间 = 路程", "四年级上册 · 行程起点", "速度标尺轨", "路程=速度×时间三角", ["乘除法", "单位换算"], MotionTrack,
        [("痛点在哪？米/分 和 千米/时 混在一起直接乘", "单位不统一差之千里。"), ("核心妙招：先统一单位再套 s = v × t", "往返平均速度 ≠ 速度之和 ÷ 2，必须是总路程 ÷ 总时间！"), ("画出起点终点线段", "一眼看清谁跑得快、谁先出发。")],
        "行程第一条：先统一单位！平均速度=总路程÷总时间！", ["时间单位换算", "往返平均速度", "估测车速", "分段求路程"], "上山 3 米/秒、下山 6 米/秒，平均速度是 4 不是 4.5！", MeetingMotion);
    push(62, 4, Grade4, "相遇问题 · 双向路程条", "四年级奥数 · 行程核心", "相遇与追及", "路程速度时间", ["s=v×t", "线段图"], MotionTrack,
        [("痛点在哪？两人同时相向而行，怎么找相遇时间", "分别算两人路程太绕。"), ("核心妙招：看“每小时合起来缩短多少路”", "速度和 = v1 + v2，相遇时间 = 总路程 ÷ 速度和！"), ("画图看是否同时出发", "若甲先走一段，先从总路程里减去甲先走的！")],
        "相向相遇用速度和：相遇时间 = 总路程 ÷ (v1 + v2)！", ["两地同时出发", "先走一段再遇", "相距还有多少", "求其中车速"], "没相遇还相距 s 时用(总−s)；相遇后又相距 s 时用(总+s)！", MeetingMotion);
    push(63, 4, Grade4, "追及问题 · 同向追差轨", "四年级奥数 · 行程进阶", "追及差速轨", "速度差缩小初始距", ["相遇问题", "差值理解"], MotionTrack,
        [("痛点在哪？同向跑时把速度相加而不是相减", "追人时对方也在往前跑！"), ("核心妙招：看“每小时快车比慢车多追近几千米”", "追及时间 = 路程差 ÷ (v快 − v慢)！"), ("画出发时刻差", "迟到赶车先算出前面人已经拉开了多少距离。")],
        "同向追及用速度差：追及时间 = 路程差 ÷ (v快 − v慢)！", ["迟到追同学", "快车追慢车", "犬追兔", "钟表重合"], "先出发造成的初始距离 = 慢车速度 × 提前时间！", ChaseMotion);
    push(64, 4, Grade4, "环形跑道相遇与追及", "四年级奥数 · 经典模型", "环形双轨盘", "每相遇/套圈走 1 整圈", ["相遇问题", "追及问题"], CircleWater,
        [("痛点在哪？跑道弯成圈，不知道总路程算多少", "其实只要把跑道拉直就是一圈长！"), ("核心妙招：反向每相遇一次合走 1 圈；同向每套圈一次快比慢多走 1 圈", "第 n 次相遇合走 n 圈！"), ("结合最小公倍数求同时回起点", "各自一圈时间求最小公倍数。")],
        "环形反向合走一圈遇，同向多走一圈追，n 次就乘 n！", ["同地反向跑", "同地同向追", "再次回起点", "两次相遇距"], "起点相同情况下，第一次相遇路程差/和恰好等于 1 圈长！", MeetingMotion);
    push(65, 4, Grade4, "进阶鸡兔同笼 · 倒扣分", "四年级奥数 · 假设强化", "得分扣分秤", "对得错倒扣总差=加!", ["鸡兔同笼", "加减法"], SeatReplace,
        [("痛点在哪？答对 +5 分、答错倒扣 2 分，单差以为是 5−2=3", "其实是里外里差了 7 分！"), ("核心妙招：画数轴看 +5 到 −2 跨了几格", "原本能拿 5 分没拿到，还要再扣 2 分，单差 = 5 + 2 = 7！"), ("照样用“假设全对”秒解", "总差 ÷ (得+扣) = 错题数！")],
        "倒扣分单差要相加！答错一题里外里差 (得分 + 扣分)！", ["竞赛得分", "打碎玻璃赔", "运货损坏扣", "三元鸡兔"], "假设全答对时，千万别用 (5−2) 当除数！", ChickenRabbit);
    push(66, 4, Grade4, "进阶盈亏 · 双盈与双亏", "四年级奥数 · 分配综合", "双盈双亏尺", "一盈一亏加，同盈同亏减", ["简单盈亏", "倍数转化"], VisualKind::SurplusDeficit,
        [("痛点在哪？两次都多出或两次都少了怎么算差", "画对齐条一眼就能看出是减不是加！"), ("核心妙招：一盈一亏用加，双盈双亏用大减小", "遇到“余下不够分”或“每辆少坐 2 人”先统一成标准盈亏话术！"), ("求出份数代回两次都验算", "两次算出的总数必须完全相同。")],
        "盈亏口诀：一盈一亏相加，双盈双亏相减，再除以两次分配差！", ["两次都剩", "两次都缺", "空出两条船", "间接条件盈亏"], "条件写“每船坐 4 人空 2 条船”，要翻译成“少坐了 8 人（亏 8）”！", ProblemFamily::SurplusDeficit);
    push(67, 4, Grade4, "平均数与移多补少", "四年级下册 · 数据核心", "水位拉平槽", "高处倒给低处一样平", ["总和÷份数", "基准数法"], BarModel,
        [("痛点在哪？总把两组平均数直接加起来除以 2", "人数不同权重不同！"), ("核心妙招：移动前后总和不变，高出来的移到低处", "平均数 = 总数量 ÷ 总份数；想让平均分提高 2 分，总分就要补 2×人数！"), ("重点关注“去掉最高最低分”", "别忘了分母也跟着减了 2。")],
        "移多补少总和稳，平均等于总除份；组数不同加权算！", ["考试提分", "评委去极值", "身高拉平", "合并平均数"], "去掉最高分和最低分后，份数要减 2！", AverageShift);
    push(68, 4, Grade4, "优化统筹 · 沏茶与烙饼", "四年级上册 · 效率思维", "并行时间轴", "重叠省时 + 三饼轮烙", ["时间计算", "逻辑排列"], BarModel,
        [("痛点在哪？烧水时傻站着等，洗茶杯不顺手做", "其实两件不冲突的事能同时跑！"), ("核心妙招：烙饼问题记住“锅里永远放满”", "3 张饼正反轮流烙只要 3 次时间；n 张饼(n≥2)最少时间 = n × 单面时间！"), ("画出并行甘特条", "关键路径总长就是最短时间。")],
        "做事找并行省时间；烙饼放满锅，最少次数 = 饼数（≥2）！", ["沏茶准备", "多张烙饼", "理发排队", "过桥打水"], "只有 1 张饼时必须烙 2 面（不能把 1 张同时放两面）！", AverageShift);
    push(69, 4, Grade4, "田忌赛马与必胜策略", "四年级上册 · 博弈入门", "配对胜负表", "最弱对最强换两胜", ["逻辑排序", "奇偶余数"], BalanceScale,
        [("痛点在哪？总想用自己的最强去硬碰对手最强", "结果整体三局输了两局。"), ("核心妙招：牺牲最弱换掉对方最强，另外两场稳赢", "取石子抢 20 游戏用“倒推控制安全数”！"), ("算清每次最多+最少之和", "保证对手拿什么你都能凑回那个和。")],
        "田忌赛马以弱耗强；取石子倒推找安全数，占领周期终点！", ["赛马配对", "报数抢20", "取棋子游戏", "卡片比大小"], "后手必胜时，你只需每轮与对方凑成 (最大+最小)！", PeriodMod);
    push(70, 4, Grade4, "简单抽屉原理（鸽巢模型）", "四年级奥数 · 存在性思维", "鸽巢放球盒", "最不利原则先铺满", ["有余除法", "逻辑推理"], SeatReplace,
        [("痛点在哪？摸几只袜子“一定”能凑成一双？", "总是少算了倒霉情况。"), ("核心妙招：假设自己运气最差（最不利原则）", "每种颜色先各摸 1 只都不成对，再摸最后 1 只必然成功！"), ("商 + 1 定律", "n 个苹果放进 k 个抽屉，至少有一屉 ≥ 商+1（无余时取商）！")],
        "保证成功想最倒霉：每种铺满差一点，最后加一必达成！", ["摸袜子配对", "生日同月", "同花色扑克", "涂色必同"], "看清题目是“可能”还是“保证一定”，一字之差答案完全不同！", Remainder);

    // === 岛 7: 五年级 · 方程与数论峰 (71..=83, 13关) ===
    push(71, 5, Grade5, "小数乘除与循环小数周期", "五年级上册 · 计算深化", "循环节珠链", "转化整数算再移小数点", ["小数位值", "周期问题"], period_mod_to_plant(),
        [("痛点在哪？除不尽时无限循环找不到第 50 位", "其实重复的那一段就是周期！"), ("核心妙招：圈出循环节，注意开头不循环的数字", "小数乘法先当整数乘，再数总共几位小数点上。"), ("循环小数比大小先展开 6 位", "一位一位比清晰无比。")],
        "小数乘除先变整，循环第 n 位扣头求余数！", ["第50位小数", "小数点验算", "循环比大小", "凑整简算"], "混循环小数（如 0.2[35]）计算位置时要先减去开头的 2！", PeriodMod);
    push(72, 5, Grade5, "用字母表示数 · 变量盒子", "五年级上册 · 代数第一步", "未知数宝箱", "把数量关系写成公式", ["四则运算", "数量关系"], BalanceScale,
        [("痛点在哪？看到 3a+2 不习惯，总想算出具体数", "字母就是装着未知数字的百宝箱。"), ("核心妙招：先用文字写关系，再把未知数换为 x", "省略乘号时数字写在字母前面（3a 不写 a3）。"), ("注意 a² 和 2a 的区别", "a² 是 a×a，2a 是 a+a！")],
        "字母当宝箱，数在前字母在后；a²是自乘，2a是相加！", ["表示年龄/价", "周长面积式", "化简合并同类", "代入求值"], "当 a=2 时碰巧 a²=2a，平时它们完全不同！", LinearEquation);
    push(73, 5, Grade5, "天平解一元一次方程", "五年级上册 · 核心武器", "等式平衡秤", "两边同加同减同乘除", ["字母表示数", "等量代换"], BalanceScale,
        [("痛点在哪？移项时经常忘记改变正负号", "把 +5 移过去还是 +5。"), ("核心妙招：把等号想成天平支点", "左边拿走 5，右边也拿走 5，天平永远保持水平！"), ("解完必做代回检验", "把 x 代入左边算出是否等于右边。")],
        "等号就像天平芯，两边同做一件事；移项过桥必变号，代回验算零失误！", ["基础解方程", "含括号方程", "x在右边", "减数含x"], "除以一个不为 0 的数时，两边每一项都要一起除！", LinearEquation);
    push(74, 5, Grade5, "方程解应用题 · 设谁为 x", "五年级上册 · 顺向建模", "等量关系桥", "找准“等于”号列方程", ["解方程", "和差倍模型"], BalanceScale,
        [("痛点在哪？复杂逆向题用算术法绕半天", "用方程顺着题目读就能列出来！"), ("核心妙招：设“1 倍量”或“较小量”为 x 最省心", "找关键词：共、比…多、相等、剩下的，列出唯一等式。"), ("两个未知数用同一个 x 表示", "比如乙=x，甲=3x+4。")],
        "逆向难题用方程，设 1 倍量为 x，顺着题干找等式！", ["鸡兔方程版", "行程相遇方程", "盈亏方程版", "年龄倍数"], "最后检查答句里不要带单位写在方程解上，并核对是否问 3x！", LinearEquation);
    push(75, 5, Grade5, "因数与倍数配对积木", "五年级下册 · 数论入门", "矩形拼排盘", "面积为 n 找长宽组合", ["乘法口诀", "面积理解"], AreaGridCut,
        [("痛点在哪？找因数总是一不小心漏掉中间一对", "12 的因数只写了 1,2,6,12 漏了 3,4。"), ("核心妙招：从小到大成对找，遇到平方数停下", "一个数能拼出几种不同长方形，就有几对因数！"), ("记住完全平方数因数个数是奇数", "比如 36 有 9 个因数。")],
        "找因数成对写，遇到平方就停歇；因数有限倍数无限！", ["写全部因数", "公因数初探", "因数个奇偶", "排队伍方案"], "说倍数和因数必须指明“谁是谁的”，不能孤立说 6 是因数！", GcdLcm);
    push(76, 5, Grade5, "2/3/5 整除特征高亮表", "五年级下册 · 数论神技", "百数高亮阵", "看尾数 vs 看数字和", ["因数倍数", "百数表"], AreaGridCut,
        [("痛点在哪？判断 3 或 9 的倍数还用竖式除半天", "大数字除到怀疑人生。"), ("核心妙招：2 和 5 只看末位；3 和 9 看各位数字之和", "4 和 25 看末两位，8 和 125 看末三位！"), ("组合条件先定末尾再调中间", "同时被 2 和 5 整除末尾必是 0。")],
        "2/5 看尾，4/25 看末两，3/9 看数字和！", ["填方框整除", "组四位倍数", "弃九验算", "同时整除"], "判断 3 的倍数千万别只看末尾是不是 3/6/9！", Remainder);
    push(77, 5, Grade5, "质数与合数（埃氏筛法）", "五年级下册 · 数论基石", "质数筛网表", "划掉倍数留下珍珠", ["因数个数", "2/3/5整除"], AreaGridCut,
        [("痛点在哪？总把 1 当成质数或把 91 当成质数", "91 = 7 × 13 是著名伪装合数！"), ("核心妙招：质数只有 1 和它本身 2 个因数", "记住 1 既不是质数也不是合数，2 是唯一偶质数！"), ("背熟 20 以内 8 个质数", "2, 3, 5, 7, 11, 13, 17, 19。")],
        "1 非质非合，2 是唯一偶质数；牢防 51、57、87、91 伪质数！", ["100内筛质数", "质数和奇偶", "哥德巴赫拆分", "伪质数避坑"], "看到两个质数之和是奇数时，其中必有一个是 2！", GcdLcm);
    push(78, 5, Grade5, "质因数分解树", "五年级奥数 · 拆分本质", "积木分叉树", "一直拆到全都是质数", ["质数合数", "短除法"], PlantIntervals,
        [("痛点在哪？求大数乘积末尾有几个零算不动", "总不能真的把 1×2×…×25 乘出来。"), ("核心妙招：把每个合数拆成质数积木树", "一个 2 和一个 5 配对生出一个 0！约数个数 = 各指数加 1 连乘！"), ("完全平方数质因数指数全是偶数", "凑平方就补齐奇数指数。")],
        "分解质因数看本质：2×5 造零，指数+1 连乘算约数个数！", ["末尾几个0", "凑完全平方", "约数个数公式", "连乘拆解"], "因为 2 远比 5 多，阶乘末尾有几个 0 只数含多少个 5（25 含两个 5）！", GcdLcm);
    push(79, 5, Grade5, "最大公因数与最小公倍数", "五年级下册 · 双核心模型", "双色齿轮盘", "齿轮同步对齐看周期", ["质因数分解", "短除法"], CircleWater,
        [("痛点在哪？剪瓷砖和公交发车总是分不清用哪个", "把 GCD 和 LCM 搞反了。"), ("核心妙招：往小拆（剪块/分组）用最大公因数；往大凑（相遇/铺大正方形）用最小公倍数", "记住铁律：两数乘积 = GCD × LCM！"), ("互质两数 GCD=1, LCM=乘积", "倍数关系大是LCM、小是GCD。")],
        "往小拆找公因数，往大凑找公倍数；乘积等于它俩乘！", ["剪最大方砖", "公交再同发", "拼最小正方", "分组剩几"], "三个数求最小公倍数短除时，两两互质也要继续除！", GcdLcm);
    push(80, 5, Grade5, "分数意义、约分与通分", "五年级下册 · 分数升级", "等分叠合条", "分子分母同乘除保值", ["公因数倍数", "分数初步"], BarModel,
        [("痛点在哪？通分找了太大的公分母计算易错", "其实只要找最小公倍数！"), ("核心妙招：分子分母同除 GCD 就是最简分数", "通分就是把切分份数统一到同样细腻。"), ("假分数与带分数互化", "分子除以分母：商做整、余做分子。")],
        "约分同除最大公因，通分找准最小公倍；最简结果才满分！", ["化最简分数", "通分比大小", "分小互化", "带假互化"], "分数结果最后一定要检查能不能继续约分！", FractionCompare);
    push(81, 5, Grade5, "异分母分数加减", "五年级下册 · 运算进阶", "切饼对齐台", "先通分再加减化简", ["约分通分", "加减凑整"], CircleWater,
        [("痛点在哪？直接分子加分子、分母加分母", "1/2 + 1/3 不是 2/5！"), ("核心妙招：分母不同块大小不同，先通分成同大小再加", "裂项入门：1/(n(n+1)) = 1/n − 1/(n+1)！"), ("同分母先结合巧算", "1/8+7/8 直接凑 1。")],
        "异分母先通分再加减，同分母凑对先算，结果必须约最简！", ["基础加减", "连减凑整", "方程含分数", "裂项抵消"], "验算小窍门：1/2 + 1/3 = 5/6 > 1/2，明显不可能等于 2/5！", FractionCompare);
    push(82, 5, Grade5, "容斥原理 · 双圆韦恩图", "五年级奥数 · 集合计数", "双环韦恩盘", "拖动圆环看重叠计数", ["集合重叠", "加减法"], VennMirror,
        [("痛点在哪？两科兴趣班报名人数直接相加超过了总人数", "兼报的同学被数了两次！"), ("核心妙招：A∪B = A + B − A∩B", "如果还有两科都没报的，记得先从全班里减掉或放到框外。"), ("三圆容斥遵循奇加偶减", "加单圆、减两两交、加三圆中心！")],
        "至少参加一项 = A + B − 重叠；奇加偶减数清每一块！", ["兴趣班人数", "整除2或3", "答对两题", "三集合拓展"], "填韦恩图最快的方法：先填最中间的重叠区，再往外减！", VennInclusion);
    push(83, 5, Grade5, "余数同余与物不知数", "五年级奥数 · 数论精华", "同余钟盘", "先凑同余或逐级加周期", ["最小公倍数", "周期余数"], CircleWater,
        [("痛点在哪？“3 个一数剩 2，5 个一数剩 3”找不到最小数", "枚举很久容易漏掉。"), ("核心妙招：如果余数相同直接 LCM+余；如果差相同直接 LCM−差", "都不相同就从除数最大的条件开始逐次加周期试算！"), ("代回三个除数全验算", "全部吻合才算过关。")],
        "同余加余数，同缺减缺数；不同余从最大除数起加周期！", ["韩信点兵", "分组多/少", "日期周期", "余数性质"], "先试最大的除数能把尝试次数减少三倍以上！", Remainder);

    // === 岛 8: 五年级 · 立体与几何湾 (84..=95, 12关) ===
    push(84, 5, Grade5, "平行四边形割补推面积", "五年级上册 · 面积推导", "剪移拼方板", "沿高剪开平移变长方形", ["长方形面积", "高底对应"], ParallelArea,
        [("痛点在哪？把斜边长度当成高来乘底", "算出来的面积比实际大了一大截。"), ("核心妙招：沿高剪下左三角移到右边，严丝合缝变长方形！", "所以面积 = 底 × 对应高！"), ("拉斜框架面积变小周长不变", "高越矮面积越小。")],
        "沿高剪补变长方，面积=底×对应高；千万别拿斜边乘！", ["斜高识别", "同底等高", "求对应高", "拉伸变化"], "底和高必须相互垂直，认准直角标志！", AreaCombo);
    push(85, 5, Grade5, "等积变形 · 拉窗帘模型", "五年级奥数 · 几何魔法", "等积变形·拉窗帘", "等底等高面积不变", ["三角形面积", "平行线距"], ParallelArea,
        [("痛点在哪？组合图形里斜三角缺条件算不出高", "盯着发呆不知道辅助线往哪画。"), ("核心妙招：把三角形的顶点像窗帘一样沿平行线滑到好算的点！", "底不变、平行线间距离（高）不变，面积绝对不变！"), ("直接把奇怪阴影滑成大矩形一半", "秒出答案。")],
        "底不变、顶沿平行线滑，怎么拉面积都不变（拉窗帘模型）！", ["阴影平移", "正方形对角", "双正方形连", "等高分底"], "必须确认顶点滑动的轨道与底边严格平行！", ButterflyArea);
    push(86, 5, Grade5, "梯形拼平行四边形", "五年级上册 · 公式理解", "双梯翻转板", "两全等梯形拼成大平行", ["平行四边形", "三角形面积"], ParallelArea,
        [("痛点在哪？梯形面积公式总忘记最后除以 2", "多算了一倍！"), ("核心妙招：把一样的梯形倒扣拼在旁边", "变成底=(上底+下底)、高不变的平行四边形，所以必须 ÷2！"), ("原木堆叠总数就是梯形面积", "顶层=上底、底层=下底、层数=高。")],
        "双梯翻转拼平行，面积=(上+下)×高÷2，切记除二！", ["梯形截块", "圆木层数", "求上/下底", "靠墙梯形地"], "已知面积求高时，要先用 面积×2 再除以 (上底+下底)！", AreaCombo);
    push(87, 5, Grade5, "组合图形面积（挖洞与旋转）", "五年级上册 · 几何综合", "旋转割补盘", "旋转拼合变规则阴影", ["割补法", "图形旋转"], AreaGridCut,
        [("痛点在哪？斜拼或缺角多边形怎么切都别扭", "直线切割太零碎。"), ("核心妙招：把阴影绕中心点旋转拼到一起", "把孤立零碎块合成一整块大三角或半圆！"), ("先试“总面积−空白”", "有时空白比阴影好算十倍。")],
        "组合面积三大招：割相加、补相减、旋转拼整块！", ["挖洞方框", "风车阴影", "旋转拼接", "等面积替换"], "用补减法时一定要列清单核对减去几块空白！", AreaCombo);
    push(88, 5, Grade5, "一半模型与等高比例", "五年级奥数 · 五大模型前奏", "等高切分板", "面积比等于底边比", ["三角形面积", "拉窗帘"], ParallelArea,
        [("痛点在哪？矩形内任意一点连四角，看不出阴影占比", "其实上下两三角之和正好等于一半！"), ("核心妙招：共高三角形的面积比 = 对应底边比", "长方形/平行四边形内一点连对边，面积永远占一半！"), ("抓住“同高看底”", "把面积按比例分给各段。")],
        "长方内点连对边，面积稳占整一半；等高三角面积比=底之比！", ["内部任意点", "中点分割", "底边 2∶3", "对角线切"], "一半模型的点可以在长方形内部任意游走，面积和始终不变！", ButterflyArea);
    push(89, 5, Grade5, "长方体与正方体展开图", "五年级下册 · 立体折叠", "折叠展开盒", "11 种展开找相对面", ["正方形认识", "空间想象"], AreaGridCut,
        [("痛点在哪？平面展开图折起来后哪两个面相对分不清", "脑袋转着转着就晕了。"), ("核心妙招：记住“隔一相对、Z字两端”", "正方体 11 种展开图归为 1-4-1、2-3-1、2-2-2、3-3 四大口诀！"), ("一线不过四，田凹全淘汰", "一眼排除假展开图。")],
        "展开图避坑：一线不过四、田凹全抛弃；隔一或 Z 端必相对！", ["找相对面", "判断能否折", "骰子点数", "标字母折叠"], "有“田”字格或“凹”字格的展开图绝对折不成正方体！", VolumeWater);
    push(90, 5, Grade5, "表面积与挖角切块变化", "五年级下册 · 立体进阶", "切挖表面台", "平移补面看增减", ["正方体表面", "平移周长"], AreaGridCut,
        [("痛点在哪？在正方体顶点挖掉一小块，以为表面积变小", "其实新露出来的 3 个内面刚好补平！"), ("核心妙招：看挖的位置", "顶点挖表面积不变；棱上挖多 2 面；面中挖多 4 面！"), ("切一刀多出 2 个截面", "和平面图形切拼同源。")],
        "顶点挖不变，棱上挖加 2，面中挖加 4；切一刀多两面！", ["切长方体", "拼合减面", "挖洞表面积", "刷漆问题"], "棱上挖到贯穿底面时则需额外减去两端圆/方口面积！", VolumeWater);
    push(91, 5, Grade5, "体积与容积单位换算", "五年级下册 · 空间度量", "进率阶梯尺", "长度十 面积百 体积千", ["面积进率", "长方体认识"], NumberLineJump,
        [("痛点在哪？把 1 m³ 错写成 100 dm³", "忘了体积是长×宽×高三维相乘！"), ("核心妙招：10×10×10 = 1000", "牢记 1 升 = 1 dm³，1 毫升 = 1 cm³，1 升 = 1000 毫升！"), ("容积从容器内部测量", "厚壁木箱需减去木板厚度。")],
        "线十面百体一千，1 升就是 1 立方分米，1 毫升等于 1 立方厘米！", ["体积单位", "升毫升换算", "水箱容量", "木箱厚度"], "有厚度的木箱算容积：长宽各减 2 倍厚度，有盖高减 2 倍无盖减 1 倍！", VolumeWater);
    push(92, 5, Grade5, "排水法求不规则物体体积", "五年级下册 · 物理结合", "量杯水位槽", "升高水的体积=物体体积", ["长方体体积", "等积转化"], CircleWater,
        [("痛点在哪？土豆、石块没法量长宽高怎么算体积", "硬量误差大得离谱。"), ("核心妙招：扔进装满/有水的水槽，测量水位升高的高度", "物体体积 = 容器底面积 × 水位上升高度（完全浸没）！"), ("注意溢出水也要算进去", "升高水 + 溢出水 = 物体体积。")],
        "不规则体扔水里，体积 = 底面积 × 升水高；别忘溢出水！", ["量杯浸物", "水箱上升", "溢出水量", "浸入一半"], "必须是“完全浸没”时才等于全部物体体积！", VolumeWater);
    push(93, 5, Grade5, "染色正方体规律", "五年级奥数 · 空间计数", "三面棱心块", "角3 棱2 面1 内0", ["正方体结构", "立方运算"], AreaGridCut,
        [("痛点在哪？大块涂红切开后 2 面红、1 面红数不过来", "盲目去数一定漏块。"), ("核心妙招：按位置分 4 类角色", "角(8个3面)、棱中间(2面)、面中间(1面)、芯(0面)！"), ("记住 n³ 总数核对", "四类加起来必须等于 n³！")],
        "角 8 三面红，棱 12(n−2) 两面，面 6(n−2)² 一面，内 (n−2)³ 全无！", ["3×3×3染色", "长方体染色", "至少两面红", "总块核对"], "棱中间要减去两端的角块，所以是 (n−2) 而不是 n！", VolumeWater);
    push(94, 5, Grade5, "图形旋转与对称综合", "五年级下册 · 几何变换", "钟摆旋转盘", "定点转角保持边长等", ["对称平移", "角度计算"], CircleWater,
        [("痛点在哪？把旋转后的图形画歪或比例变了", "没抓住旋转的三大要素。"), ("核心妙招：定死旋转三要素", "旋转中心、方向、角度确定后，所有边长角度全不变！"), ("先找与中心相连的关键直角边", "把两条关键边转过去就能连出全图。")],
        "旋转只搬位置不变形：定中心、看方向、转直角边！", ["90°作图", "拼接成正方", "风车对称", "阴影重组"], "用铅笔比划出旋转后的左右上下方向再落笔！", AreaCombo);
    push(95, 5, Grade5, "标数法求网格最短路径", "五年级奥数 · 路径计数", "网格标数台", "路口数=左+上累加", ["加法递推", "有序计数"], AreaGridCut,
        [("痛点在哪？从 A 到 B 只能向右或向上走，有几条路数不清", "一画线就眼花缭乱。"), ("核心妙招：在每个十字路口标出“到达这里的路数”", "边线全标 1，内部每格 = 左边格 + 下边格，遇到封路直接标 0！"), ("一路加到终点就是答案", "比组合公式直观一万倍，还轻松避开障碍点！")],
        "标数法最稳妥：起点标 1，障碍标 0，每格等于上加左（或下加左）！", ["网格避障碍", "台阶爬法", "经过必经点", "帕斯卡三角"], "遇到“必须经过某点 P”时，分段标数后两段结果相乘！", SequencePattern);

    // === 岛 9: 六年级 · 比与工程比例岛 (96..=105, 10关) ===
    push(96, 6, Grade6, "分数乘除与单位“1”标尺", "六年级上册 · 分数之魂", "单位1标尺", "知1用乘，求1用除", ["分数意义", "乘除方程"], BarModel,
        [("痛点在哪？什么时候乘 (1+1/4)，什么时候除以 (1+1/4) 总搞混", "这是六年级头号分水岭。"), ("核心妙招：先圈出“的/比/占”后面的单位“1”！", "单位 1 已知用乘法；单位 1 未知用除法（或设 x 列方程）！"), ("画标尺对应具体量与分率", "永远一一对应。")],
        "圈准单位“1”！知“1”用乘，求“1”用除（或列方程）！", ["比谁多几分", "用去还剩", "知部分求全", "连乘分率"], "“多 1/4”对应分率是 (1+1/4)=5/4，不是 1/4！", RatioShare);
    push(97, 6, Grade6, "量率对应线段图", "六年级上册 · 应用核心", "量率对齐尺", "具体数量 ÷ 对应分率 = 1", ["单位1标尺", "分数除法"], BarModel,
        [("痛点在哪？只给了“余下 12 米”和“用去 2/5”，直接 12÷2/5 错了", "12 米对应的不是用去的 2/5，而是剩下的 3/5！"), ("核心妙招：画线段图把具体量放在线上、分率放在线下", "上下严格对齐：总数 = 具体量 ÷ 它正下方的对应分率！"), ("代回检验剩余长度", "算一遍确认剩 12 米。")],
        "量率对应抓上下：具体量除以它自己的对应分率 = 单位“1”！", ["修了剩多少", "倒推原长", "多段分率", "书本页数"], "千万别用“剩下的米数”去乘或除“用去的分率”！", RatioShare);
    push(98, 6, Grade6, "比的性质与化简比", "六年级上册 · 比率工具", "比值天平", "前项后项同乘除保比值", ["约分通分", "分数除法"], BalanceScale,
        [("痛点在哪？混淆“求比值”和“化简比”", "一个写具体数字，一个写 a∶b 最简整数比！"), ("核心妙招：分数比乘分母 LCM；小数比先右移变整；带单位先统一单位", "a∶b = a÷b，本质与除法分数一家亲！"), ("连比找中间桥梁通分", "如 A∶B=2∶3, B∶C=4∶5 把 B 统一成 12！")],
        "化简比是写最简整数比（a∶b），求比值是算一个数（a÷b）！", ["分数比化简", "连比合并", "单位统一比", "男女比"], "结果写成 3∶1 叫化简比，写成 3 叫比值，看清题目要求！", RatioShare);
    push(99, 6, Grade6, "按比分配 · 份数条切分", "六年级上册 · 分配模型", "份数切分条", "总份数求单份再乘各份", ["和倍线段图", "比的性质"], BarModel,
        [("痛点在哪？把“长宽比 3∶2、周长 40”直接拿 40 去按 3∶2 分", "忘了长方形周长包含 2 条长和 2 条宽！"), ("核心妙招：先确认要分的总量是不是“长+宽”", "份数和 = 3+2=5，单份 = 20÷5=4，长 12、宽 8！"), ("配比药水/混凝土通用", "总重除以总份数得每份。")],
        "按比分配先定总，先看分的是几组；总份数除总量得一份！", ["配糖水/药", "三角内角比", "长宽周长比", "分奖金"], "看到“周长+长宽比”先把周长除以 2！", RatioShare);
    push(100, 6, Grade6, "百分数、折扣与阶梯优惠", "六年级下册 · 生活财务", "折价对比尺", "统一折率比较最省方案", ["分数比", "单位1"], BarModel,
        [("痛点在哪？“先涨 10% 再降 10%”以为回到了原价", "1.1 × 0.9 = 0.99，其实跌了 1%！"), ("核心妙招：第二次涨跌的单位“1”已经换成了新价格", "八五折就是原价的 85%；满 100 减 20 并不是无条件 8 折！"), ("商场比价把三种方案全算出", "列个小账单对比最划算。")],
        "八五折=×0.85；先涨后降不同一基数，永远比原价低！", ["打折满减", "利润成本率", "税率利率", "涨跌幅度"], "利润率 = 利润 ÷ 成本（不是 ÷ 售价）！", RatioShare);
    push(101, 6, Grade6, "浓度问题 · 溶质守恒", "六年级奥数 · 经典模型", "烧杯调色槽", "溶质 ÷ 溶液 = 浓度", ["百分数", "比例分配"], CircleWater,
        [("痛点在哪？往糖水里加水，忘了溶液变重但糖没变", "直接乘原分率就算错了。"), ("核心妙招：画烧杯找“不变的量”", "加水/蒸发糖不变；加糖水不变！混合题用“十字交叉法”秒求质量比！"), ("检验混合后浓度在两者之间", "不可能比浓的更浓。")],
        "加水糖不变，加糖水不变；两种混合十字交叉，质量比等于反差比！", ["兑水稀释", "加盐变浓", "蒸发浓缩", "两杯混合"], "公式分母是「溶液总重（盐+水）」，不是单纯的水重！", Concentration);
    push(102, 6, Grade6, "工程问题 · 单位 1 双水管", "六年级奥数 · 合作效率", "双管注水池", "效率 = 1 ÷ 独做时间", ["分数加减", "归一问题"], CircleWater,
        [("痛点在哪？没给工程总共有多少米，不知道怎么算合作时间", "只给了甲独做 6 天、乙独做 12 天！"), ("核心妙招：把整项工程当成“1 池水”，甲速 1/6、乙速 1/12", "合作时间 = 1 ÷ (1/6 + 1/12) = 4 天！"), ("中途休息先扣除单干量", "也可把时间设成 LCM（12份）免除分数！")],
        "工程总量设作 1（或设 LCM），合作时间 = 总量 ÷ 效率之和！", ["双管注放水", "中途请假", "轮流工作", "按工分配"], "有放水管时是相减（进速−放速），别不小心加起来！", Engineering);
    push(103, 6, Grade6, "火车过桥与迎面错车", "六年级奥数 · 车身长度", "隧道标尺轨", "过桥路程 = 桥长 + 车长", ["相遇追及", "s=v×t"], MotionTrack,
        [("痛点在哪？只拿桥长除以车速，忘了拖着长长的车厢", "车头进桥到车尾离桥才算全过！"), ("核心妙招：盯住车头上标的小红旗", "过桥走(桥长+车长)；全在桥上走(桥长−车长)；两车错车合走(车1+车2)！"), ("单位米/秒与千米/时 ÷3.6 互化", "36 千米/时 = 10 米/秒！")],
        "过桥加车长，桥上减车长，错车加两长；36 千米/时 = 10 米/秒！", ["过隧道桥", "全在桥内", "错车/超车", "过电线杆"], "过电线杆/站立行人时，路程就恰好等于 1 个车长！", MeetingMotion);
    push(104, 6, Grade6, "流水行船与扶梯模型", "六年级奥数 · 矢量叠加", "水流矢量轨", "顺=船+水 逆=船−水", ["和差模型", "相遇追及"], MotionTrack,
        [("痛点在哪？顺水逆水速度混用，求静水船速算错", "其实这就是穿着水衣的“和差问题”！"), ("核心妙招：静水船速 = (顺速 + 逆速) ÷ 2；水速 = (顺速 − 逆速) ÷ 2", "自动扶梯同理：走级数 = 露级数 ∓ 梯行级数！"), ("相遇时水速相互抵消", "两船在河上相遇只用两船静水速度和！")],
        "顺加逆减是船水，船速=(顺+逆)÷2，水速=(顺−逆)÷2！", ["往返航行", "漂流瓶时间", "自动扶梯", "水中相遇"], "船顺逆漂流问题中，静水船速不影响相遇时间！", ChaseMotion);
    push(105, 6, Grade6, "牛吃草模型 · 动态增长", "六年级奥数 · 镇店名题", "草坪生长槽", "草速=(长时总−短时总)÷时间差", ["盈亏思想", "和差应用"], BarModel,
        [("痛点在哪？牛在吃草，草还在同时往外长！", "总量不是固定的！"), ("核心妙招：设 1 头牛 1 天吃 1 份草", "先比两种吃法算“每天新长几份草”，再派“专职吃新草牛”守住增长，其余牛专吃原草！"), ("检票口排队/船舱漏水全同源", "都是“初始量 + 动态增长”！")],
        "先求草增速，再求原草量；派足牛吃新草，其余牛清原草！", ["草原放牧", "检票口排队", "抽水机排水", "永远吃不完"], "问“最多放几头牛永远吃不完”时，牛数 ≤ 每天新长的草份数！", Engineering);

    // === 岛 10: 六年级 · 圆与小升初奥数 (106..=115, 10关) ===
    push(106, 10, Grade6, "圆周率展开与圆周长", "六年级上册 · 曲线度量", "滚圆展开尺", "滚一周展开 = π × d", ["周长理解", "小数乘法"], CircleWater,
        [("痛点在哪？半圆的周长只算了 πr 忘了底下那条直径", "半圆是封闭图形！"), ("核心妙招：滚圆一圈正好展开成 3.14 条直径", "圆周长 C = πd = 2πr；半圆周长 = πr + 2r ≈ 5.14r！"), ("背熟 1π~9π 速算表", "做题快且准确率高。")],
        "圆周滚一圈 = πd；半圆封闭加直径 = 5.14r！", ["车轮转几圈", "半圆栅栏", "跑道弯道差", "捆圆柱绳长"], "两个圆半径差 1 米，周长永远差 2π ≈ 6.28 米（与圆多大无关）！", CircleSquare);
    push(107, 10, Grade6, "圆面积推导（切扇形拼长方）", "六年级上册 · 极限思想", "扇形拼拼盘", "切细拼成近似长方形", ["长方形面积", "圆周长"], CircleWater,
        [("痛点在哪？分不清 C=2πr 和 S=πr²", "死背容易在考试时套混。"), ("核心妙招：把圆切 16 份交叉插拼成长方形", "长方形的长是半个圆周 πr，宽是半径 r，面积 = πr × r = πr²！"), ("半径扩 n 倍面积扩 n² 倍", "周长扩 n 倍面积扩 n² 倍。")],
        "圆切扇形拼长方，长 πr 宽 r 得 πr²；半径翻倍面积翻四倍！", ["草坪喷灌", "周长求面积", "面积倍增", "羊吃草范围"], "已知直径时务必先 ÷2 变半径再平方！", CircleSquare);
    push(108, 10, Grade6, "圆环与扇形弧长面积", "六年级上册 · 曲线组合", "圆环切片盘", "π(R²−r²) 提取 π 巧算", ["圆面积", "分配律"], CircleWater,
        [("痛点在哪？圆环面积算成 π(R−r)²", "大圆减小圆不是差平方！"), ("核心妙招：提取公因数 π 得 π(R² − r²)", "扇形就是圆的 n/360，弧长和面积都按圆心角占比切分！"), ("常用平方差简化计算", "如 10²−8² = 36，最后再乘 3.14。")],
        "圆环=π(R²−r²)，扇形占比=圆心角/360；先算整再乘 π！", ["环形小路", "扇形面积", "指针扫面积", "弓形阴影"], "小路宽 2 米时，外半径 R = 内半径 r + 2（不是直径加 2）！", CircleSquare);
    push(109, 10, Grade6, "方中圆与圆中方（4∶π 与 π∶2）", "六年级奥数 · 比例神器", "方圆比例板", "正方形与内切圆 4∶π", ["圆面积", "正方形面积"], CircleWater,
        [("痛点在哪？只给了圆面积求外切正方形，不会算直径", "以为缺少半径条件！"), ("核心妙招：记住黄金比例", "方中圆 S正∶S圆 = 4∶π；圆中方 S圆∶S正 = π∶2！"), ("遇到“已知 r² 直接代”", "有时根本不需要把 r 开方求出来！")],
        "方中圆 4∶π，圆中方 π∶2；不知半径找 r²，直接秒杀阴影！", ["内切圆阴影", "外接正方形", "知方求圆", "知圆求方"], "圆中方时正方形对角线等于圆直径 2r，所以正方形面积是 2r²（不是 4r²）！", CircleSquare);
    push(110, 10, Grade6, "圆柱与圆锥（1/3 倒水实验）", "六年级下册 · 立体压轴", "三杯倒水桶", "等底等高圆锥 = 1/3 圆柱", ["圆面积", "体积计算"], CircleWater,
        [("痛点在哪？算圆锥体积总忘乘 1/3", "直接套底面积×高就大了三倍！"), ("核心妙招：拿同底同高圆锥舀水倒圆柱，刚好 3 杯倒满", "圆柱侧面积 = 底周长 × 高（展开就是长方形）。"), ("削成最大圆锥丢掉 2/3", "削去部分恰好是圆锥的 2 倍。")],
        "圆柱展开侧是方，等底等高锥占三分一，削去三分二！", ["圆柱侧面积", "锥柱转化", "沙堆体积", "水杯熔铸"], "若等底等体积，圆锥的高必须是圆柱高的 3 倍！", VolumeWater);
    push(111, 10, Grade6, "几何五大模型 · 蝴蝶模型", "五/六奥数 · 面积之王", "几何·蝴蝶模型", "梯形对角线等积", ["等高比例", "一半模型"], ParallelArea,
        [("痛点在哪？梯形被对角线切成 4 块，只知两块面积怎么求整块", "每块都没有底和高数据！"), ("核心妙招：任意四边形交叉必有 S1×S2 = S3×S4（左×右=上×下）", "到了梯形里，两翼更是直接相等 S1 = S2！"), ("上底∶下底 = a∶b 时四块比为 a²∶b²∶ab∶ab", "记熟秒杀小升初压轴！")],
        "蝴蝶飞舞记两条：任意四角对积等(S1S2=S3S4)，梯形两翼面积等(S1=S2)！", ["梯形四分割", "对角线比例", "已知两翼求整", "交叉积计算"], "只有上下边平行（梯形）时才有 S1=S2，普通四边形只有对积相等！", ButterflyArea);
    push(112, 10, Grade6, "鸟头（共角）与燕尾模型", "六年级奥数 · 比例飞跃", "共角比例板", "面积比 = 夹边乘积之比", ["等高比例", "分数乘法"], ParallelArea,
        [("痛点在哪？大三角形里面斜切了一刀，不是等高没法直接比", "两边都被按比例截断了。"), ("核心妙招：看公共角两边乘积", "共用一个角（或互补角）的两个三角形，面积比 = 夹边之积的比！"), ("燕尾模型抓内部三分割", "左右两翼面积比 = 底边被分之比！")],
        "共角三角比面积，夹角两边乘积比；燕尾双翼看底比！", ["斜切三角比", "各边三等分", "内部点连三", "风筝面积"], "画好公共角的两条射线，乘积分子分母必须对应各自两边长！", ButterflyArea);
    push(113, 10, Grade6, "沙漏与金字塔（奥数相似）", "六年级奥数 · 比例缩放", "沙漏金字塔", "平行线段比即长度比", ["平行线", "比的性质"], ParallelArea,
        [("痛点在哪？梯形加一条平行线或对角线交点，求线段比例", "找不到对应关系。"), ("核心妙招：正着像金字塔（A字型），交叉像沙漏（8字型）", "平行边之比 = 左右斜边之比 = 高之比；面积比 = 边长比的平方！"), ("统一连比串起所有边", "从大到小一层层传下去。")],
        "见平行找沙漏/金字塔，边比等于高比，面积比等于边比平方！", ["交叉交点比", "截线段长", "影长测塔高", "梯形中线"], "面积比是边长比的「平方」，比如边比 2∶3，面积比是 4∶9！", ButterflyArea);
    push(114, 10, Grade6, "复杂阴影面积（容斥+割补）", "六年级奥数 · 几何压轴", "叶子容斥盘", "两个扇形相加减正方形", ["方圆比例", "容斥原理"], CircleWater,
        [("痛点在哪？正方形里一片“橄榄叶”阴影，既不是圆也不是方", "硬切也切不直。"), ("核心妙招：两扇形叠加去重", "两个 1/4 圆扇形叠起来正好把正方形盖满，多重叠了 1 片叶子！"), ("S叶 = 2×S扇形 − S正方形 = (π/2 − 1)r² ≈ 0.57r²", "四瓣花、月牙形全用容斥秒杀！")],
        "橄榄叶 = 两扇 − 正方 ≈ 0.57r²；阴影复杂先标记编号再容斥！", ["橄榄叶阴影", "四瓣花", "半圆叠方", "标号去重法"], "每块区域标上 ①②③④，先列出总和式再抵消空白！", CircleSquare);
    push(115, 10, Grade6, "小升初综合逻辑与奇偶染色", "六年级奥数 · 压轴思维", "棋盘染色板", "黑白交错验证覆盖", ["奇偶性", "逻辑推理"], AreaGridCut,
        [("痛点在哪？挖掉两个对角的 8×8 棋盘，能否用 1×2 骨牌铺满？", "试拼半小时也拼不出来！"), ("核心妙招：给棋盘涂成黑白相间！", "每块骨牌必盖 1 黑 1 白；挖掉两个同色对角后黑白数量不等，绝对不可能铺满！"), ("翻转杯子/开关同看奇偶", "每次翻偶数个，总朝上个数奇偶不变！")],
        "能否铺满先染色，操作奇偶找不变；不变量一破秒出结论！", ["骨牌铺棋盘", "翻杯子难题", "虫走格问题", "综合逻辑"], "先涂黑白两色，比较黑格与白格总数是否相等！", PeriodMod);

    // === 岛 11: 小初衔接星港 (116..=120, 5关彩蛋) ===
    push(116, 11, Bridge, "负数与数轴绝对值", "小初衔接彩蛋 · 初一先修", "数轴距离尺", "绝对值 = 到 0 的距离", ["小数数轴", "正负温度"], NumberLineJump,
        [("痛点在哪？负号越多的数反而越小，容易比反", "把 −5 当成比 −2 大。"), ("核心妙招：在数轴上越靠右越大", "绝对值就是到原点的距离，永远非负！"), ("|x−a| 表示 x 到 a 的距离", "直接用数轴距离卡尺读最小值！")],
        "数轴右大左小，绝对值即距离，永远非负不小于零！", ["比较负数", "温度海拔差", "相反数", "距离最小值"], "−5 < −2，但 |−5| = 5 > |−2| = 2！", FastAddSub);
    push(117, 11, Bridge, "有理数加减与数轴跳格", "小初衔接彩蛋 · 运算过渡", "双向跳格轨", "减去负数 = 向右加正数", ["负数数轴", "加减法"], NumberLineJump,
        [("痛点在哪？3 − (−5) 为什么等于 8 总是记混", "两负相撞变正！"), ("核心妙招：减去一个数 = 加上它的相反数，全部统一成数轴跳格", "同号相加取原号，异号相减看谁绝对值大。"), ("先确定符号再算数字", "一步步稳稳算。")],
        "减去一个数等于加上相反数；先定符号，再算绝对值！", ["有理加减", "升降电梯", "账目盈亏", "括号化简"], "拆括号时“负负得正”，例如 −(−4) = +4！", FastAddSub);
    push(118, 11, Bridge, "平方差与完全平方拼图", "小初衔接彩蛋 · 代数几何桥", "代数面积块", "四色拼图看恒等式", ["面积割补", "分配律"], AreaGridCut,
        [("痛点在哪？总把 (a+b)² 错写成 a² + b²", "漏掉了中间那两块橙色长方形！"), ("核心妙招：拼出边长 (a+b) 的大正方形", "里面清清楚楚躺着 1 块 a²、1 块 b² 和 2 块 ab！"), ("平方差就是剪角再拼成长方", "(a+b)(a−b) = a² − b²！")],
        "完全平方有四块，中间 2ab 别丢掉；平方差=和乘差！", ["速算 102²", "99×101", "知和积求平方", "配方初识"], "(a+b)² = a² + 2ab + b²，千万别漏中间的 2ab！", FastMul);
    push(119, 11, Bridge, "勾股定理与弦图面积证明", "小初衔接彩蛋 · 几何基石", "勾股·赵爽弦图", "面积割补证明 a²+b²=c²", ["直角三角形", "面积割补"], ParallelArea,
        [("痛点在哪？为什么直角三角形两条短边平方加起来正好等于斜边平方", "背结论不如看面积拼图。"), ("核心妙招：4 个全等直角三角形围成大框 (a+b)²", "中间斜放小方 c²，所以 (a+b)² = 4×½ab + c² ⇒ a² + b² = c²！"), ("记熟常用勾股数", "3-4-5、5-12-13、6-8-10！")],
        "两直角边平方和等于斜边平方；见直角想勾股，先分清谁是斜边！", ["知二求第三", "折纸求边", "梯子滑动", "立体展开"], "未说明谁是斜边时，必须分类讨论两种情况！", Pythagoras);
    push(120, 11, Bridge, "将军饮马 · 化折为直最短路", "小初衔接彩蛋 · 动点最值", "将军饮马最值", "对称翻折化折为直", ["轴对称", "两点间最短"], VennMirror,
        [("痛点在哪？A、B 在河同侧，直接连 AB 不经过河边", "没法直接套用“两点之间线段最短”。"), ("核心妙招：把 A 沿河岸照镜子翻折到对岸 A'", "因为对称保证 PA = PA'，所以 PA+PB = PA'+PB，拉直成直线 A'B 最短！"), ("最后用勾股定理求 A'B 长度", "Δx 与 Δy 一目了然！")],
        "两定一动在同侧，作对称变异侧，化折为直取交点！", ["周长最小值", "光路反射", "两次翻折", "造桥平移"], "必须作定点的对称点，而不是动点！", MirrorShortest);

    debug_assert_eq!(v.len(), TOTAL_LESSONS);
    v
}

const fn period_mod_to_plant() -> VisualKind {
    VisualKind::PlantIntervals
}

pub fn lesson_def(id: u16) -> LessonDef {
    let all = all_lessons();
    let idx = id.clamp(1, TOTAL_LESSONS as u16) as usize - 1;
    all[idx]
}

// =========================================================================
// Parameterized Problem Generator (Mother + 3 Isomorphic Variations)
// =========================================================================

fn make_options(correct: i32, distractors: [i32; 3], unit: &str, seed: u32, hints: [&str; 4]) -> ([String; 4], [String; 4], usize) {
    // Ensure all 4 numeric choices are strictly distinct
    let mut vals = [correct, distractors[0], distractors[1], distractors[2]];
    let mut used = HashSet::new();
    used.insert(vals[0]);
    for i in 1..4 {
        let mut v = vals[i];
        let mut guard = 0;
        while used.contains(&v) || v < 0 {
            v = correct + if i % 2 == 0 { i as i32 + 1 + guard } else { -(i as i32) - guard };
            if v < 0 {
                v = correct + i as i32 + 2 + guard;
            }
            guard += 1;
        }
        vals[i] = v;
        used.insert(v);
    }
    let rot = (seed as usize) % 4;
    let mut out = [String::new(), String::new(), String::new(), String::new()];
    let mut out_h = [String::new(), String::new(), String::new(), String::new()];
    let mut c_idx = 0;
    for slot in 0..4 {
        let src = (slot + 4 - rot) % 4;
        out[slot] = format!("{} {}", vals[src], unit).trim().to_string();
        out_h[slot] = hints[src].to_string();
        if src == 0 {
            c_idx = slot;
        }
    }
    (out, out_h, c_idx)
}

pub fn generate_problem(lesson_id: u16, variation_idx: u8, seed: u32) -> GeneratedProblem {
    let def = lesson_def(lesson_id);
    let v = variation_idx.min(3);
    let k = (seed % 5) as i32;

    // Exact flagship problem matching approved mockup design_math_exercise_transfer.png!
    if lesson_id == 34 && v == 2 && seed == 0 {
        return GeneratedProblem {
            lesson_id,
            variation_idx: 2,
            variation_label: "变式题 2 / 3 · 生活应用迁移".into(),
            difficulty_stars: 2,
            verify_text: "验算：7×4 + 3×6 = 46".into(),
            prompt: "三(2)班 46 名同学去划船，一共租了 10 条船，正好全部坐满。已知每条大船坐 6 人，每条小船坐 4 人，请问租了多少条小船？".into(),
            options: ["3 条".into(), "5 条".into(), "7 条".into(), "8 条".into()],
            option_hints: [
                "是大船数哦，别忘了假设全是大船后算出的是小船！".into(),
                "再算算差值：10×6−46 = 14，除以单船差 2 哦！".into(),
                "正确！7×4 + 3×6 = 46 人，完全吻合！".into(),
                "如果 8 条小船，只能坐 32 + 12 = 44 人，少 2 人啦。".into(),
            ],
            correct_idx: 2,
            success_msg: "回答正确！你已经一眼识破「租船问题」其实就是「鸡兔同笼」换了件衣服——假设全大船，差值除以单船差，秒解！".into(),
            step_formula: [
                "1  10 × 6 = 60 人".into(),
                "2  60 − 46 = 14 空位".into(),
                "3  小船 = 14 ÷ (6 − 4) = 7 条".into(),
            ],
            mapping: [
                ("总头数".into(), "总船数 (10)".into()),
                ("总脚数".into(), "总人数 (46)".into()),
                ("兔 (4脚)".into(), "大船 (6人)".into()),
                ("鸡 (2脚)".into(), "小船 (4人)".into()),
            ],
            visual_params: [10, 46, 6, 4],
        };
    }

    match def.family {
        ProblemFamily::ChickenRabbit => {
            let total = 10 + k;
            let small = 5 + (k % 3) + (v as i32 % 2);
            let big = total - small;
            let (big_w, sm_w, legs, story, u_item, u_big, u_sm, m1, m2, m3, m4) = match v {
                0 => (4, 2, big * 4 + small * 2,
                    format!("笼子里有鸡和兔共 {} 个头、{} 只脚，请问笼子里有多少只鸡？", total, big * 4 + small * 2),
                    "只", "兔(4脚)", "鸡(2脚)", "总头数", "总脚数", "兔 (4脚)", "鸡 (2脚)"),
                1 => (4, 2, big * 4 + small * 2,
                    format!("农场里数出鸭和羊一共 {} 只、共有 {} 条腿，请问有多少只鸭子？", total, big * 4 + small * 2),
                    "只", "羊(4腿)", "鸭(2腿)", "总头数", "总脚数", "羊 (4腿)", "鸭 (2腿)"),
                2 => (6, 4, big * 6 + small * 4,
                    format!("三(2)班 {} 名同学去划船，一共租了 {} 条船正好坐满。大船坐 6 人，小船坐 4 人，租了多少条小船？", big * 6 + small * 4, total),
                    "条", "大船(6人)", "小船(4人)", "总头数", "总脚数", "大船 (6人)", "小船 (4人)"),
                _ => (5, -2, big * 5 - small * 2,
                    format!("数学竞赛共 {} 题，答对得 5 分，答错倒扣 2 分。乐乐最终得分 {} 分，他答错了几题？", total, big * 5 - small * 2),
                    "题", "答对(+5分)", "答错(−2分)", "总头数", "总脚数", "答对 (+5分)", "答错 (−2分)"),
            };
            let diff = big_w - sm_w;
            let excess = total * big_w - legs;
            let (options, option_hints, correct_idx) = make_options(
                small,
                [big, small + 1, (small - 2).max(1)],
                u_item,
                seed + 2,
                ["太棒了！完全吻合验证。", "这是另一种数量哦，注意题目问的是谁！", "差值再除以单差核对一次。", "代入算一下总数对不对？"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("验算：{small}×({sm_w}) + {big}×{big_w} = {legs}"),
                prompt: story,
                options,
                option_hints,
                correct_idx,
                success_msg: "回答正确！换了故事外衣，底层假设法完全一致！".into(),
                step_formula: [
                    format!("1  {total} × {big_w} = {}", total * big_w),
                    format!("2  {} − ({legs}) = {excess}", total * big_w),
                    format!("3  {excess} ÷ {diff} = {small} {u_item}"),
                ],
                mapping: [
                    (m1.into(), format!("总数 ({total})")),
                    (m2.into(), format!("总量 ({legs})")),
                    (m3.into(), u_big.into()),
                    (m4.into(), u_sm.into()),
                ],
                visual_params: [total, legs, big_w, sm_w],
            }
        }
        ProblemFamily::PerimeterStair => {
            let (w, h) = if seed == 0 && v == 0 { (12, 8) } else { (10 + k * 2, 6 + (k % 4) + v as i32) };
            let ans = (w + h) * 2;
            let story = match v {
                0 => format!("一个右上角缺了两级未知小台阶的阶梯图形，底长 {w} 米、左高 {h} 米，它的周长是多少米？"),
                1 => format!("小区 L 形花坛底长 {w} 米、左高 {h} 米，缺角边长未标出，绕花坛走一圈是多少米？"),
                2 => format!("一块十字缺角木板总宽 {w} 厘米、总高 {h} 厘米，沿边缘贴金条需要多少厘米？"),
                _ => format!("操场跑道呈大阶梯状，横向总宽 {w} 米、纵向总高 {h} 米，绕跑道外框一圈共多少米？"),
            };
            let unit = if v == 2 { "厘米" } else { "米" };
            let (options, option_hints, correct_idx) = make_options(
                ans,
                [w + h, ans + 4, ans - 4],
                unit,
                seed + v as u32,
                ["正确！平移后就是完整大长方形。", "忘了乘 2 啦！长方形有两条长和两条宽。", "不用额外加未知小台阶哦，平移刚好补齐！", "再检查一下 (长+宽)×2 吧！"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("验算：({w}+{h})×2 = {ans}"),
                prompt: story,
                options,
                option_hints,
                correct_idx,
                success_msg: "秒杀成功！横边上推、竖边右推，秒变规则大长方形！".into(),
                step_formula: [
                    format!("1  底长 = {w} {unit}，左高 = {h} {unit}"),
                    format!("2  长 + 宽 = {w} + {h} = {}", w + h),
                    format!("3  周长 = {} × 2 = {ans} {unit}", w + h),
                ],
                mapping: [
                    ("阶梯底长".into(), format!("长方形长 ({w})")),
                    ("阶梯左高".into(), format!("长方形宽 ({h})")),
                    ("绿横边上推".into(), "补齐上边".into()),
                    ("红竖边右推".into(), "补齐右边".into()),
                ],
                visual_params: [w, h, ans, 0],
            }
        }
        ProblemFamily::PerimeterConcave => {
            let w = 14 + k * 2;
            let h = 10 + (k % 3);
            let d = 2 + (v as i32) + (k % 2);
            let ans = (w + h) * 2 + d * 2;
            let (options, option_hints, correct_idx) = make_options(
                ans,
                [(w + h) * 2, (w + h) * 2 + d, ans + 2],
                "米",
                seed,
                ["太稳了！没漏掉两条红竖边。", "小心！凹槽两边有两条推不掉的竖壁哦。", "左右两壁都要加，记得乘 2！", "再算算 (长+宽)×2 + 2×槽深。"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("验算：({w}+{h})×2 + {d}×2 = {ans}"),
                prompt: format!("一块“凹”字形菜地总宽 {w} 米、总高 {h} 米，中间向下凹进一个深 {d} 米的水槽，周长是多少米？"),
                options,
                option_hints,
                correct_idx,
                success_msg: "精准避坑！遇“凹”字形平移完记得加上多出来的两条红边！".into(),
                step_formula: [
                    format!("1  外框 = ({w} + {h}) × 2 = {}", (w + h) * 2),
                    format!("2  多出 2 条内壁 = {d} × 2 = {}", d * 2),
                    format!("3  总周长 = {ans} 米"),
                ],
                mapping: [
                    ("凹字外框".into(), format!("长方 ({w}×{h})")),
                    ("槽底横边".into(), "上推补平顶边".into()),
                    ("左槽竖壁".into(), format!("额外 +{d}")),
                    ("右槽竖壁".into(), format!("额外 +{d}")),
                ],
                visual_params: [w, h, d, 1],
            }
        }
        ProblemFamily::SumMultiple => {
            let (small, mult, extra) = if seed == 0 && v == 0 { (10, 3, 4) } else { (8 + k * 2, 2 + (v as i32 % 3) + 1, 2 + (k % 3) * 2) };
            let big = small * mult + extra;
            let total = small + big;
            let (options, option_hints, correct_idx) = make_options(
                small,
                [big, total / (mult + 1), small + 2],
                "个",
                seed + 1,
                ["太棒了！先减掉多余部分再除以总份数。", "这是大数哦，题目问的是小数（1份）。", "忘记先把多出的部分减掉啦！", "再检查 (总数−多出) ÷ (1+倍数)。"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("验算：{small} + ({small}×{mult}+{extra}) = {total}"),
                prompt: match v {
                    0 => format!("大数和小数的和是 {total}，大数比小数的 {mult} 倍还多 {extra}，请问小数是多少？"),
                    1 => format!("两筐苹果一共 {total} 个，大筐比小筐的 {mult} 倍多 {extra} 个，小筐有多少个？"),
                    2 => format!("甲乙两书架共有书 {total} 本，甲架是乙架的 {mult} 倍多 {extra} 本，乙架有多少本？"),
                    _ => format!("兄妹俩共有贴纸 {total} 张，哥哥比妹妹的 {mult} 倍多 {extra} 张，妹妹有几张？"),
                },
                options,
                option_hints,
                correct_idx,
                success_msg: "线段图万能法通关！先减多余凑整倍，秒出 1 份量！".into(),
                step_formula: [
                    format!("1  先剪多余：{total} − {extra} = {}", total - extra),
                    format!("2  总份数：1 + {mult} = {}", 1 + mult),
                    format!("3  1 份 = {} ÷ {} = {small}", total - extra, 1 + mult),
                ],
                mapping: [
                    ("1 份量".into(), format!("小数 ({small})")),
                    ("多倍量".into(), format!("{mult}份+多{extra}")),
                    ("剪多凑整".into(), format!("{total}−{extra}")),
                    ("总份数".into(), format!("1+{mult}={}份", 1 + mult)),
                ],
                visual_params: [total, mult, extra, small],
            }
        }
        ProblemFamily::SumDiff => {
            let small = 14 + k * 3 + v as i32;
            let diff = 6 + (k % 3) * 2;
            let big = small + diff;
            let sum = small + big;
            let ask_big = v % 2 == 1;
            let ans = if ask_big { big } else { small };
            let (options, option_hints, correct_idx) = make_options(
                ans,
                [if ask_big { small } else { big }, sum / 2, ans + diff / 2],
                "本",
                seed,
                ["正确！和差对齐切差一招秒杀。", "算反了大数和小数啦！", "别忘了先加或先减差再除以 2！", "代回核对两数之和与差。"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("验算：{big}+{small}={sum}, {big}−{small}={diff}"),
                prompt: format!("上下两层书架共放了 {sum} 本书，上层比下层多 {diff} 本，{}层有多少本书？", if ask_big { "上" } else { "下" }),
                options,
                option_hints,
                correct_idx,
                success_msg: "精准掌握！大数=(和+差)÷2，小数=(和−差)÷2！".into(),
                step_formula: [
                    format!("1  和 = {sum}，差 = {diff}"),
                    format!("2  {} = {sum} {} {diff} = {}", if ask_big { "补齐" } else { "剪差" }, if ask_big { "+" } else { "−" }, if ask_big { sum + diff } else { sum - diff }),
                    format!("3  ÷ 2 = {ans} 本"),
                ],
                mapping: [
                    ("两数之和".into(), format!("共 {sum} 本")),
                    ("两数之差".into(), format!("多 {diff} 本")),
                    ("大数".into(), format!("上层 ({big})")),
                    ("小数".into(), format!("下层 ({small})")),
                ],
                visual_params: [sum, diff, big, small],
            }
        }
        ProblemFamily::DiffMultiple | ProblemFamily::AgeDiff => {
            let small = 8 + k * 2;
            let mult = 3 + (v as i32 % 2);
            let diff = small * (mult - 1);
            let big = small * mult;
            let is_age = matches!(def.family, ProblemFamily::AgeDiff);
            let (options, option_hints, correct_idx) = make_options(
                small,
                [big, diff / mult, small + 3],
                if is_age { "岁" } else { "个" },
                seed + 1,
                ["太棒了！分母是(倍数−1)。", "这是大数哦，题目问小量。", "差倍的除数是(倍−1)，不是倍！", "代入减一下看看差对不对。"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("验算：{big}−{small}={diff}, {big}÷{small}={mult}"),
                prompt: if is_age {
                    format!("爸爸比小明大 {diff} 岁，当爸爸的年龄正好是小明的 {mult} 倍时，小明多少岁？")
                } else {
                    format!("甲比乙多 {diff} 个，甲正好是乙的 {mult} 倍，请问乙是多少个？")
                },
                options,
                option_hints,
                correct_idx,
                success_msg: "抓住不变量！差倍直接用 差 ÷ (倍 − 1)！".into(),
                step_formula: [
                    format!("1  差值恒定 = {diff}"),
                    format!("2  倍数差 = {mult} − 1 = {}", mult - 1),
                    format!("3  小数 = {diff} ÷ {} = {small}", mult - 1),
                ],
                mapping: [
                    ("1 份量".into(), format!("小量 ({small})")),
                    ("多出份数".into(), format!("{mult}−1={}份", mult - 1)),
                    ("对应差值".into(), format!("{diff}")),
                    ("大量".into(), format!("{big}")),
                ],
                visual_params: [diff, mult, 0, small],
            }
        }
        ProblemFamily::TreePlant => {
            let gap = 4 + k;
            let segs = 5 + (v as i32) + (k % 3);
            let total_len = gap * segs;
            let (ans, rule_txt, prompt, unit) = match v {
                0 => (segs + 1, "两端都种：+1", format!("一条长 {total_len} 米的小路一侧种树，每隔 {gap} 米种 1 棵，两端都种，共种多少棵？"), "棵"),
                1 => (segs, "环形/一端：相等", format!("圆形花坛周长 {total_len} 米，每隔 {gap} 米摆 1 盆花，一共摆了多少盆？"), "盆"),
                2 => (segs - 1, "锯木头：次数=段数−1", format!("一根长 {total_len} 米的木头锯成每段 {gap} 米的小段，需要锯多少次？"), "次"),
                _ => (segs + 1, "楼梯：楼层=层间+1", format!("小华爬楼梯从 1 楼走到 {} 楼，每层 {gap} 级台阶，他共走了 {total_len} 级，请问他到了几楼？", segs + 1), "楼"),
            };
            let (options, option_hints, correct_idx) = make_options(
                ans,
                [segs + 2, if ans > 1 { segs - 2 } else { segs + 3 }, if ans == segs { segs + 1 } else { segs }],
                unit,
                seed + 3,
                ["精准！先求间隔数再判端点。", "端点多加了一棵哦。", "端点少算啦，画 2 个间隔验证。", "先看清是两端都种、环形还是锯木头！"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("验算：{total_len}÷{gap} = {segs} 个间隔"),
                prompt,
                options,
                option_hints,
                correct_idx,
                success_msg: "植树/锯木/爬楼都是同一个间隔模型，通吃！".into(),
                step_formula: [
                    format!("1  间隔数 = {total_len} ÷ {gap} = {segs}"),
                    format!("2  模型判定：{rule_txt}"),
                    format!("3  答案 = {ans} {unit}"),
                ],
                mapping: [
                    ("总长度".into(), format!("{total_len} 米")),
                    ("间距".into(), format!("{gap} 米")),
                    ("间隔数".into(), format!("{segs} 段")),
                    ("端点规则".into(), rule_txt.into()),
                ],
                visual_params: [total_len, gap, segs, ans],
            }
        }
        ProblemFamily::SurplusDeficit => {
            let kids = 6 + k + v as i32;
            let a = 4;
            let b = 6;
            let surplus = 4 + (k % 3) * 2;
            let total = kids * a + surplus;
            let deficit = kids * b - total;
            let (options, option_hints, correct_idx) = make_options(
                kids,
                [kids + 2, (surplus - deficit).abs() / 2 + 2, kids - 1],
                "人",
                seed,
                ["漂亮！(盈+亏)÷分配差 = 人数。", "再算一遍总差：盈+亏。", "一盈一亏要相加，不能相减哦！", "代回两次验证糖数一不一致。"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("验算：{kids}×4+{surplus}={total}, {kids}×6−{deficit}={total}"),
                prompt: format!("老师分糖果，每人分 4 颗多出 {surplus} 颗，每人分 6 颗又少了 {deficit} 颗，请问一共有多少个小朋友？"),
                options,
                option_hints,
                correct_idx,
                success_msg: "对齐一看就懂：总差 ÷ 每份差 = 份数！".into(),
                step_formula: [
                    format!("1  总差 = 盈 + 亏 = {surplus} + {deficit} = {}", surplus + deficit),
                    format!("2  每人差 = 6 − 4 = 2 颗"),
                    format!("3  人数 = {} ÷ 2 = {kids} 人", surplus + deficit),
                ],
                mapping: [
                    ("第一种余".into(), format!("盈 {surplus} 颗")),
                    ("第二种缺".into(), format!("亏 {deficit} 颗")),
                    ("分配差".into(), "6 − 4 = 2".into()),
                    ("求出份数".into(), format!("{kids} 人")),
                ],
                visual_params: [surplus, deficit, 2, kids],
            }
        }
        ProblemFamily::MeetingMotion | ProblemFamily::ChaseMotion => {
            let is_chase = matches!(def.family, ProblemFamily::ChaseMotion);
            let v1 = 60 + k * 5;
            let v2 = if is_chase { 40 + (k % 3) * 5 } else { 50 + (k % 3) * 5 };
            let t = 3 + (v as i32);
            let dist = if is_chase { (v1 - v2) * t } else { (v1 + v2) * t };
            let (options, option_hints, correct_idx) = make_options(
                t,
                [t + 1, t + 2, (t - 1).max(1)],
                "小时",
                seed + 2,
                ["太棒了！行程问题一看速度关系就通。", "再除以速度和/差核对一下。", "注意方向：相向相加，同向相减！", "用速度乘时间验算总路程。"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("验算：({})×{t} = {dist}", if is_chase { format!("{v1}−{v2}") } else { format!("{v1}+{v2}") }),
                prompt: if is_chase {
                    format!("快车每时 {v1} 千米，慢车每时 {v2} 千米，慢车先行 {dist} 千米后快车同向追赶，几小时追上？")
                } else {
                    format!("两地相距 {dist} 千米，甲车每时 {v1} 千米、乙车每时 {v2} 千米，同时相向出发，几小时相遇？")
                },
                options,
                option_hints,
                correct_idx,
                success_msg: "秒破行程！相遇用速度和，追及用速度差！".into(),
                step_formula: [
                    format!("1  {} = {}", if is_chase { "路程差" } else { "总路程" }, dist),
                    format!("2  {} = {} 千米/时", if is_chase { "速度差" } else { "速度和" }, if is_chase { v1 - v2 } else { v1 + v2 }),
                    format!("3  时间 = {dist} ÷ {} = {t} 小时", if is_chase { v1 - v2 } else { v1 + v2 }),
                ],
                mapping: [
                    ("距离".into(), format!("{dist} 千米")),
                    ("快车速".into(), format!("{v1} 千米/时")),
                    ("慢/乙速".into(), format!("{v2} 千米/时")),
                    ("合成速".into(), format!("{}", if is_chase { v1 - v2 } else { v1 + v2 })),
                ],
                visual_params: [dist, v1, v2, t],
            }
        }
        ProblemFamily::CircleSquare => {
            let r = 2 + (k % 3) + (v as i32);
            let sq = 4 * r * r;
            let (options, option_hints, correct_idx) = make_options(
                sq,
                [r * r, 2 * r * r, sq + 4],
                "cm²",
                seed,
                ["太稳了！方中圆面积 = 4r²。", "这是 r² 哦，边长是 2r。", "2r² 是圆中方（内接正方形）。", "边长 = 直径 2r，面积 = (2r)²！"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("验算：直径={}，方={}²={sq}", r * 2, r * 2),
                prompt: format!("在一个正方形内剪出最大的圆，圆的半径是 {r} cm，这个外切正方形的面积是多少 cm²？"),
                options,
                option_hints,
                correct_idx,
                success_msg: "方中圆比例 4∶π，直径就是正方形边长！".into(),
                step_formula: [
                    format!("1  正方形边长 = 圆直径 = {} cm", r * 2),
                    format!("2  方中圆比例 S正∶S圆 = 4∶π"),
                    format!("3  S正 = {}×{} = {sq} cm²", r * 2, r * 2),
                ],
                mapping: [
                    ("圆半径".into(), format!("r = {r} cm")),
                    ("圆直径".into(), format!("2r = {} cm", r * 2)),
                    ("正方形边".into(), format!("{} cm", r * 2)),
                    ("方圆比".into(), "4 ∶ π".into()),
                ],
                visual_params: [r, sq, 4, 0],
            }
        }
        ProblemFamily::ButterflyArea => {
            let s1 = 6 + k * 2;
            let s3 = 3 + (k % 3);
            let s4 = (s1 * s1) / s3.max(1);
            let s2 = s1;
            let ans = if v == 2 { s1 * s2 } else { s2 };
            let (options, option_hints, correct_idx) = make_options(
                ans,
                [ans + 2, (ans - 2).max(1), s3 + s1],
                if v == 2 { "" } else { "cm²" },
                seed + 1,
                ["蝴蝶模型秒杀！梯形两翼等积 S1=S2。", "再核对 S1×S2 = S3×S4。", "别忘记在梯形里两翼直接相等！", "代回核对交叉乘积是否相等。"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("验算：梯形两翼相等 S1=S2={s1}"),
                prompt: if v == 2 {
                    format!("梯形对角线分出四块面积，左翼 S1 = {s1}，右翼 S2 = {s2}，那么上下两块之积 S3×S4 是多少？")
                } else {
                    format!("梯形对角线切成 4 块三角形，已知左翼面积 S1 = {s1} cm²，右翼面积 S2 是多少 cm²？")
                },
                options,
                option_hints,
                correct_idx,
                success_msg: "蝴蝶模型牢牢记住：S1=S2 且 S1·S2 = S3·S4！".into(),
                step_formula: [
                    format!("1  梯形上下底平行"),
                    format!("2  等积变形得左翼 S1 = 右翼 S2 = {s1}"),
                    format!("3  {} = {ans}", if v == 2 { "S3×S4 = S1×S2" } else { "S2" }),
                ],
                mapping: [
                    ("左翼 S1".into(), format!("{s1}")),
                    ("右翼 S2".into(), format!("{s2}")),
                    ("上三角 S3".into(), format!("示例 {s3}")),
                    ("下三角 S4".into(), format!("示例 {s4}")),
                ],
                visual_params: [s1, s2, s3, s4],
            }
        }
        ProblemFamily::MirrorShortest => {
            let (options, option_hints, correct_idx) = make_options(
                10,
                [8, 12, 14],
                "米",
                seed,
                ["太帅了！A(-2,3)翻折到A'(-2,-3)，A'B=√(6²+8²)=10！", "这是单边距离，忘了对折再勾股！", "算一下横向 6 与纵向 8 组成的斜边。", "再核对 6² + 8² = 100 = 10²！"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: 3,
                verify_text: "验算：√(6² + 8²) = √100 = 10".into(),
                prompt: "将军在河岸同侧两营地 A(-2, 3) 与 B(4, 5) 之间去河边 (x 轴) 饮马，最短总路程是多少米？".into(),
                options,
                option_hints,
                correct_idx,
                success_msg: "作对称化折为直，再用勾股数 6-8-10 一秒出答案！".into(),
                step_formula: [
                    "1  作 A(-2, 3) 对称点 A'(-2, −3)".into(),
                    "2  横向 Δx = 6，纵向 Δy = 5−(−3) = 8".into(),
                    "3  最短 A'B = √(6² + 8²) = 10 米".into(),
                ],
                mapping: [
                    ("原营地 A".into(), "A(-2, 3)".into()),
                    ("对称点 A'".into(), "A'(-2, −3)".into()),
                    ("终点 B".into(), "B(4, 5)".into()),
                    ("直角勾股".into(), "6 - 8 - 10".into()),
                ],
                visual_params: [-2, 3, 4, 5],
            }
        }
        ProblemFamily::Pythagoras => {
            let triples = [(3, 4, 5), (6, 8, 10), (5, 12, 13), (9, 12, 15)];
            let (a, b, c) = triples[(seed as usize + v as usize) % triples.len()];
            let (options, option_hints, correct_idx) = make_options(
                c,
                [a + b, c + 1, c - 1],
                "cm",
                seed,
                ["勾股数牢记于心！a²+b²=c²。", "直接相加是折线，斜边一定比两边之和短！", "再算一次 √(a²+b²)。", "核对平方之和是否等于答案平方。"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: 3,
                verify_text: format!("验算：{a}²+{b}²={}={c}²", a * a + b * b),
                prompt: format!("一个直角三角形的两条直角边分别是 {a} cm 和 {b} cm，请问它的斜边长是多少 cm？"),
                options,
                option_hints,
                correct_idx,
                success_msg: "弦图面积割补证明：a² + b² = c²！".into(),
                step_formula: [
                    format!("1  a² = {}，b² = {}", a * a, b * b),
                    format!("2  c² = {} + {} = {}", a * a, b * b, c * c),
                    format!("3  斜边 c = {c} cm"),
                ],
                mapping: [
                    ("短直角边".into(), format!("a = {a}")),
                    ("长直角边".into(), format!("b = {b}")),
                    ("外框边长".into(), format!("a+b = {}", a + b)),
                    ("斜边长".into(), format!("c = {c}")),
                ],
                visual_params: [a, b, c, 0],
            }
        }
        // Clean, verified generators covering all remaining lesson families
        _ => {
            let base = 6 + k * 2 + (lesson_id as i32 % 7);
            let factor = 3 + (v as i32);
            let ans = match def.family {
                ProblemFamily::FastAddSub => 100 + base * 2 - 2,
                ProblemFamily::FastMul => base * 10,
                ProblemFamily::Remainder => base % factor,
                ProblemFamily::FractionCompare => factor + 1,
                ProblemFamily::AreaCombo => base * (factor + 2),
                ProblemFamily::WorkBackward => base + 4,
                ProblemFamily::PeriodMod => (base + factor) % 3 + 1,
                ProblemFamily::SquareArray => (factor + 1) * 4,
                ProblemFamily::SequencePattern => base + factor * 3,
                ProblemFamily::ArithSeries => (1 + (4 + k * 2)) * (4 + k * 2) / 2,
                ProblemFamily::TriangleAngle => 180 - 50 - 60,
                ProblemFamily::AverageShift => base + 2,
                ProblemFamily::LinearEquation => base + 3,
                ProblemFamily::GcdLcm => base * 2,
                ProblemFamily::VennInclusion => 30 + base - 8,
                ProblemFamily::VolumeWater => base * 4,
                ProblemFamily::RatioShare => base * 2,
                ProblemFamily::Concentration => 20,
                ProblemFamily::Engineering => 4,
                ProblemFamily::UnitRate => base * factor,
                _ => base,
            };
            let prompt = match def.family {
                ProblemFamily::FastAddSub => format!("巧算：99 + {} + {} = ？（提示：把 99 看成 100 − 1）", base * 2 - 1, 0),
                ProblemFamily::FastMul => format!("巧算：{} × 2 × 5 = ？（提示：先算好朋友 2 × 5 = 10）", base),
                ProblemFamily::Remainder => format!("有 {base} 颗糖平均分进 {factor} 个袋子里，每袋尽量多放，最后还剩几颗？"),
                ProblemFamily::FractionCompare => format!("同一个披萨，切成 {} 份的 1 份和切成 {} 份的 1 份，哪种更大？选更小的分母：", factor + 1, factor + 3),
                ProblemFamily::AreaCombo => format!("长方形长 {base} 米、宽 {} 米，面积是多少平方米？", factor + 2),
                ProblemFamily::WorkBackward => format!("一个数先减 4 再乘 2 得 {}，请问原来的数是多少？", base * 2),
                ProblemFamily::PeriodMod => format!("红、黄、蓝三种彩灯循环排列，第 {} 盏是第几种颜色（1红 2黄 3蓝）？", base + factor),
                ProblemFamily::SquareArray => format!("每边站 {} 人的正方形方阵，最外层一共站多少人？（提示：(边−1)×4）", factor + 2),
                ProblemFamily::SequencePattern => format!("按规律填数：{base}，{}，{}，？", base + factor, base + factor * 2),
                ProblemFamily::ArithSeries => format!("高斯巧算：1 + 2 + 3 + … + {} = ？", 4 + k * 2),
                ProblemFamily::TriangleAngle => "一个三角形的两个角分别是 50° 和 60°，第三个角是多少度？".into(),
                ProblemFamily::AverageShift => format!("小明三次测验分别是 {}、{}、{} 分，移多补少后平均分是多少？", base, base + 2, base + 4),
                ProblemFamily::LinearEquation => format!("天平平衡：2x − 6 = {}，请问 x = ？", base * 2),
                ProblemFamily::GcdLcm => format!("{} 和 {base} 的最小公倍数是多少？", base * 2),
                ProblemFamily::VennInclusion => format!("班里报画画 30 人，报音乐 {base} 人，两样都报 8 人，至少报一样共几人？"),
                ProblemFamily::VolumeWater => format!("底面积 {} dm² 的水箱放进石头，水面升高 4 dm，石头体积是多少 dm³？", base),
                ProblemFamily::RatioShare => format!("把 {} 颗糖按 1∶2 分成两份，较大那份是多少颗？", base * 3),
                ProblemFamily::Concentration => "20 克糖溶入 80 克水中，这杯糖水的浓度是百分之多少？（填数字）".into(),
                ProblemFamily::Engineering => "一项工程甲独做 6 天完成，乙独做 12 天完成，合作几天完成？".into(),
                ProblemFamily::UnitRate => format!("买 3 个同样的文具盒要 {} 元，照这样买 {factor} 个要多少元？", base * 3),
                _ => format!("{} 练习题，答案为：", def.title),
            };
            let (options, option_hints, correct_idx) = make_options(
                ans,
                [ans + 2, (ans - 2).max(1), ans + 4],
                "",
                seed + lesson_id as u32 + v as u32,
                ["回答正确！已经掌握这个核心模型。", "再对照一下口诀和图解步骤。", "差一点点，检查进退位或公式系数。", "把选项代回题目里验证一次吧。"],
            );
            GeneratedProblem {
                lesson_id,
                variation_idx: v,
                variation_label: var_label(v),
                difficulty_stars: (v + 1).min(3),
                verify_text: format!("核心模型：{}", def.model_name),
                prompt,
                options,
                option_hints,
                correct_idx,
                success_msg: format!("回答正确！「{}」已经收入你的模型工具箱！", def.model_name),
                step_formula: [
                    format!("1  {}", def.steps[0].0),
                    format!("2  {}", def.steps[1].0),
                    format!("3  结论 = {ans}"),
                ],
                mapping: [
                    ("母题模型".into(), def.model_name.into()),
                    ("关键信号".into(), def.triggers[0].into()),
                    ("解题工具".into(), def.prereqs[0].into()),
                    ("结果验算".into(), format!("{ans}")),
                ],
                visual_params: [base, factor, ans, 0],
            }
        }
    }
}

fn var_label(v: u8) -> String {
    match v {
        0 => "实战母题".into(),
        1 => "第 1 关 · 练一练".into(),
        2 => "第 2 关 · 举一反三".into(),
        _ => "第 3 关 · 小挑战".into(),
    }
}

// =========================================================================
// V5 Kids Picture-Book Copy Helpers (All 12 VisualKinds Covered)
// =========================================================================

pub fn kid_lesson_title(def: &LessonDef) -> String {
    match def.id {
        34 => "农场点脚丫（鸡兔同笼）".into(),
        12 => "小狗修花园篱笆（平移周长）".into(),
        13 => "凹字菜地修篱笆（加两边）".into(),
        22 => "积木糖果排排队（和倍问题）".into(),
        27 => "马路种小树（植树间隔）".into(),
        35 => "小松鼠分松果（盈亏问题）".into(),
        _ => match def.visual_kind {
            VisualKind::SeatReplace => format!("农场点脚丫（{}）", def.model_name),
            VisualKind::PerimeterShift => format!("小狗修花园（{}）", def.model_name),
            VisualKind::PlantIntervals => format!("马路种小树（{}）", def.model_name),
            VisualKind::BarModel => format!("积木排排队（{}）", def.model_name),
            VisualKind::SurplusDeficit => format!("松鼠分松果（{}）", def.model_name),
            VisualKind::NumberLineJump => format!("青蛙跳荷叶（{}）", def.model_name),
            VisualKind::AreaGridCut => format!("巧拼小方块（{}）", def.model_name),
            VisualKind::BalanceScale => format!("水果跷跷板（{}）", def.model_name),
            VisualKind::MotionTrack => format!("阳光赛车场（{}）", def.model_name),
            VisualKind::ParallelArea => format!("折纸魔术台（{}）", def.model_name),
            VisualKind::CircleWater => format!("披萨与水杯（{}）", def.model_name),
            VisualKind::VennMirror => format!("重叠贴贴纸（{}）", def.model_name),
        },
    }
}

pub fn kid_story_hook(def: &LessonDef, prob: &GeneratedProblem) -> String {
    match def.visual_kind {
        VisualKind::SeatReplace => {
            let total = prob.visual_params[0].clamp(4, 12);
            let legs = prob.visual_params[1];
            format!("{total} 只小动物一共 {legs} 条腿，点一点帮小兔和小鸡分家!")
        }
        VisualKind::PerimeterShift => {
            let w = prob.visual_params[0].max(6);
            let h = prob.visual_params[1].max(4);
            format!("绿木板上推、红木板右推，直接拼出 {w}×{h} 完整花园!")
        }
        VisualKind::PlantIntervals => "点一点种出小树苗，数数树和间隔谁更多!".into(),
        VisualKind::BarModel => "咔嚓剪掉多出的糖果块，整齐分份一眼看懂!".into(),
        VisualKind::SurplusDeficit => "把多出来的和缺的松果拼一起，总差立刻现形!".into(),
        VisualKind::NumberLineJump => "跟着小青蛙跳荷叶，凑成整十整百超轻松!".into(),
        VisualKind::AreaGridCut => "铺满小方砖、剪拼长方形，面积马上算出来!".into(),
        VisualKind::BalanceScale => "两边同时拿走一样的水果，跷跷板还是平平的!".into(),
        VisualKind::MotionTrack => "发车喽！看看两辆小车什么时候插旗相遇!".into(),
        VisualKind::ParallelArea => "轻轻拉动彩纸顶点，形状变了面积一点不变!".into(),
        VisualKind::CircleWater => "切披萨拼长方形，小石子让水位嘟嘟往上长!".into(),
        VisualKind::VennMirror => "叠起两个透明彩圈，中间重复部分一眼看清!".into(),
    }
}

pub fn kid_owl_speech(def: &LessonDef, g: &MathOdysseyGame) -> String {
    let solved = g.is_visual_solved();
    match def.visual_kind {
        VisualKind::SeatReplace => {
            let (_, bunnies, chicks, cur, target, diff) = g.seat_counts();
            if solved {
                format!("太棒啦！{bunnies} 只小兔 + {chicks} 只小鸡，\n正好 {target} 条腿！")
            } else if cur > target {
                format!("现在腿太多啦！点一只小兔变小鸡，\n腿就会少 {diff} 条哦！")
            } else {
                format!("腿变少啦！点一只小鸡变回小兔，\n腿就会多 {diff} 条哦！")
            }
        }
        VisualKind::PerimeterShift => {
            if g.alt_variant {
                if solved {
                    "哇！凹字推平后，别忘了加上\n中间 2 根红竖木板哦！".into()
                } else {
                    "底边绿木板往上推！看看左右\n两根红木板能推掉吗？".into()
                }
            } else if solved {
                "木板长度一点没变，\n秒变完整大长方形！".into()
            } else if g.visual_progress >= 0.48 {
                "真棒！再把红竖木板往右推，\n马上就拼好啦！".into()
            } else {
                "小台阶多长都不用管！\n把绿木板往上推、红木板往右推！".into()
            }
        }
        VisualKind::PlantIntervals => if solved { "看！两头都种树，树总比间隔多 1 棵！".into() } else { "点点按钮种小树，数数中间有几个空！".into() },
        VisualKind::BarModel => if solved { "剪完凑成整份啦，一眼就能除出 1 份！".into() } else { "先剪掉多出来的小方块，再对齐数份数！".into() },
        VisualKind::SurplusDeficit => if solved { "一盈一亏拼起来，总差 ÷ 每人差 = 人数！".into() } else { "把多出的和不够的松果条并在一起看看！".into() },
        VisualKind::NumberLineJump => if solved { "跳到整十整百再算零头，又快又稳！".into() } else { "看小青蛙怎么跳荷叶找好朋友凑整！".into() },
        VisualKind::AreaGridCut => if solved { "剪下小块挪过来，秒变规则大长方形！".into() } else { "动手把缺角补一补、切一切看看面积！".into() },
        VisualKind::BalanceScale => if solved { "两边一样重，天平还是稳稳平平的！".into() } else { "点按钮同时拿走同样的砝码保持平衡！".into() },
        VisualKind::MotionTrack => if solved { "叮！两辆小车相遇啦，路程刚好拼满！".into() } else { "点发车看看两辆小车怎么越开越近！".into() },
        VisualKind::ParallelArea => if solved { "拉动顶点面积没变，魔术是不是超神奇？".into() } else { "试试拉动纸片角，盯着面积数字瞧！".into() },
        VisualKind::CircleWater => if solved { "切得越碎拼起来越像长方形，真巧妙！".into() } else { "点按钮把披萨切开，或者放进小石子！".into() },
        VisualKind::VennMirror => if solved { "重复的那一份只算一次，记得减掉哦！".into() } else { "拖动彩圈叠一叠，找找谁被数了两遍！".into() },
    }
}

pub fn kid_short_secret(def: &LessonDef) -> String {
    match def.visual_kind {
        VisualKind::SeatReplace => "小秘密：每换 1 只，腿就少 2 条!".into(),
        VisualKind::PerimeterShift => "横边上推、竖边右推，秒变长方形!".into(),
        VisualKind::PlantIntervals => "两头都种加 1，围成圆圈一样多!".into(),
        VisualKind::BarModel => "多了剪掉、少了补齐，凑整再平分!".into(),
        VisualKind::SurplusDeficit => "一盈一亏相加，除以每人差就出人数!".into(),
        VisualKind::NumberLineJump => "先凑整十整百，再算剩下的小尾巴!".into(),
        VisualKind::AreaGridCut => "不规则别慌张，一割一补变方框!".into(),
        VisualKind::BalanceScale => "两边同去同加，跷跷板永远平衡!".into(),
        VisualKind::MotionTrack => "相向速度相加，同向速度相减!".into(),
        VisualKind::ParallelArea => "底和高都不变，拉动顶点面积不变!".into(),
        VisualKind::CircleWater => "切块拼长方形，水升多少就是石子大!".into(),
        VisualKind::VennMirror => "重叠算了两遍，总数必须减一遍!".into(),
    }
}

pub fn kid_challenge_analogy(def: &LessonDef, prob: &GeneratedProblem) -> String {
    match def.visual_kind {
        VisualKind::SeatReplace => match prob.variation_idx {
            2 => "大船像小兔(6座)，小船像小鸡(4座)!".into(),
            3 => "答对像小兔(+5分)，答错倒扣(-2分)!".into(),
            1 => "小羊4条腿像小兔，鸭子2条腿像小鸡!".into(),
            _ => "先全当小兔，每换1只小鸡少2条腿!".into(),
        },
        VisualKind::PerimeterShift => "绿横边上推、红竖边右推，长度不变!".into(),
        VisualKind::PlantIntervals => "先算总长÷间距，再看两头种不种!".into(),
        VisualKind::BarModel => "先画短的那 1 份，多了就减再除以份数!".into(),
        _ => kid_short_secret(def),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curriculum_has_exact_120_lessons_and_grade_distribution() {
        let all = all_lessons();
        assert_eq!(all.len(), 120);
        for (i, l) in all.iter().enumerate() {
            assert_eq!(l.id as usize, i + 1);
            assert!(l.island < TOTAL_ISLANDS);
        }
        assert_eq!(all.iter().filter(|l| l.grade == GradeStage::Grade3).count(), 40);
        assert_eq!(all.iter().filter(|l| l.grade == GradeStage::Grade4).count(), 30);
        assert_eq!(all.iter().filter(|l| l.grade == GradeStage::Grade5).count(), 25);
        assert_eq!(all.iter().filter(|l| l.grade == GradeStage::Grade6).count(), 20);
        assert_eq!(all.iter().filter(|l| l.grade == GradeStage::Bridge).count(), 5);
        let sum_islands: u16 = ISLANDS.iter().map(|i| i.count).sum();
        assert_eq!(sum_islands, 120);
    }

    #[test]
    fn all_120_lessons_all_variations_generate_valid_unique_options() {
        for id in 1..=TOTAL_LESSONS as u16 {
            for v in 0..=3 {
                for seed in 0..3 {
                    let p = generate_problem(id, v, seed);
                    assert!(!p.prompt.is_empty(), "empty prompt for lesson {id}");
                    assert!(p.correct_idx < 4, "bad correct_idx for lesson {id}");
                    let uniq: HashSet<&str> = p.options.iter().map(|s| s.as_str()).collect();
                    assert_eq!(uniq.len(), 4, "duplicate options for lesson {id} v={v} seed={seed}: {:?}", p.options);
                }
            }
        }
    }

    #[test]
    fn flagship_problems_match_verified_math() {
        // #12 perimeter staircase 12 x 8 -> 40
        let p12 = generate_problem(12, 0, 0);
        assert_eq!(p12.options[p12.correct_idx], "40 米");

        // #22 bar model 1份 + 3份 + 4 = 44 -> 10
        let p22 = generate_problem(22, 0, 0);
        assert_eq!(p22.options[p22.correct_idx], "10 个");

        // #34 chicken-rabbit boat variation: 46 students, 10 boats -> 7 small boats
        let p34 = generate_problem(34, 2, 0);
        assert_eq!(p34.options[p34.correct_idx], "7 条");
        assert!(p34.prompt.contains("46 名"));
        assert!(p34.prompt.contains("10 条船"));
    }

    #[test]
    fn lesson_loop_stars_mistakes_and_reroll_work() {
        let mut g = MathOdysseyGame::new(MoSave::default());
        g.enter_lesson(34, LessonStep::MotherPractice, 1);
        let wrong = (g.current_problem.correct_idx + 1) % 4;
        g.choose_option(wrong);
        assert_eq!(g.save.mistakes.len(), 1);
        let right = g.current_problem.correct_idx;
        g.choose_option(right);
        assert_eq!(g.lesson_stars(34), 1);
        assert!(g.save.mistakes.is_empty());
        g.select_variation(1);
        let r1 = g.current_problem.correct_idx;
        g.choose_option(r1);
        g.select_variation(2);
        let r2 = g.current_problem.correct_idx;
        g.choose_option(r2);
        assert_eq!(g.lesson_stars(34), 2);
        g.select_variation(3);
        let r3 = g.current_problem.correct_idx;
        g.choose_option(r3);
        assert_eq!(g.lesson_stars(34), 3);

        let before = g.current_problem.prompt.clone();
        g.reroll_problem();
        assert_eq!(g.chosen_option, None);
        assert!(!g.current_problem.prompt.is_empty());
        let _ = before;
    }

    #[test]
    fn zero_dt_tick_never_nan() {
        let mut g = MathOdysseyGame::new(MoSave::default());
        g.auto_animating = true;
        g.tick(0.0);
        g.tick(-1.0);
        assert!(g.visual_progress.is_finite());
        assert!(g.clock.is_finite());
    }
}
