//! 《怒鸟弹弓》纯 Rust 2D 刚体物理引擎、60 关扩展（5 大章节 × 12 关）、滚石/悬空石台机关与存档。
//! 设计坐标系：1568 × 720（手机横屏）。

pub use crate::angry_birds_levels::{
    level_def, AbBiome, BannerSpec, BlockSpec, BoulderSpec, LevelDef, PigSpec,
};
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

pub const DESIGN_W: f32 = 1568.0;
pub const DESIGN_H: f32 = 720.0;
pub const GROUND_Y: f32 = 602.0;

pub const SLING_X: f32 = 246.0;
pub const SLING_Y: f32 = 476.0;
pub const MAX_PULL: f32 = 116.0;
pub const LAUNCH_SPEED_SCALE: f32 = 10.6;
pub const GRAVITY: f32 = 920.0;

pub const TOTAL_CHAPTERS: usize = 5;
pub const LEVELS_PER_CHAPTER: usize = 12;
pub const LEVELS_PER_PAGE: usize = 6;
pub const TOTAL_LEVELS: usize = 60;
const SUBSTEPS: usize = 4;
const VELOCITY_ITERS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbScreen {
    LevelSelect,
    Battle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BirdKind {
    Red,
    Blue,
    Yellow,
    Black,
    White,
}

impl BirdKind {
    pub const ALL: [BirdKind; 5] = [
        BirdKind::Red,
        BirdKind::Blue,
        BirdKind::Yellow,
        BirdKind::Black,
        BirdKind::White,
    ];

    pub fn index(self) -> usize {
        match self {
            BirdKind::Red => 0,
            BirdKind::Blue => 1,
            BirdKind::Yellow => 2,
            BirdKind::Black => 3,
            BirdKind::White => 4,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            BirdKind::Red => "小红",
            BirdKind::Blue => "小蓝",
            BirdKind::Yellow => "小黄",
            BirdKind::Black => "小黑",
            BirdKind::White => "小白",
        }
    }

    pub fn short_char(self) -> &'static str {
        match self {
            BirdKind::Red => "红",
            BirdKind::Blue => "蓝",
            BirdKind::Yellow => "黄",
            BirdKind::Black => "黑",
            BirdKind::White => "白",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            BirdKind::Red => "小红 · 冲击鸟",
            BirdKind::Blue => "小蓝 · 分裂鸟",
            BirdKind::Yellow => "小黄 · 加速鸟",
            BirdKind::Black => "小黑 · 炸弹鸟",
            BirdKind::White => "小白 · 下蛋鸟",
        }
    }

    pub fn skill_title(self) -> &'static str {
        match self {
            BirdKind::Red => "强力冲击",
            BirdKind::Blue => "一分三裂",
            BirdKind::Yellow => "极速冲刺",
            BirdKind::Black => "爆裂引信",
            BirdKind::White => "高空投蛋",
        }
    }

    pub fn counter_tag(self) -> &'static str {
        match self {
            BirdKind::Red => "均衡冲击",
            BirdKind::Blue => "专克冰块",
            BirdKind::Yellow => "专破木板",
            BirdKind::Black => "粉碎石块",
            BirdKind::White => "高空轰炸",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            BirdKind::Red => "撞击瞬间震飞周围木块与小猪，稳打基础结构",
            BirdKind::Blue => "空中点屏一分为三呈扇形齐射，碎冰穿透力翻倍",
            BirdKind::Yellow => "空中点屏高速直线冲刺，一口气贯穿多层木梁",
            BirdKind::Black => "点屏或撞击后猛烈引爆，大范围炸飞石头与堡垒",
            BirdKind::White => "飞到堡垒上方投下爆裂蛋，自身向上反冲撞击",
        }
    }

    pub fn radius(self) -> f32 {
        match self {
            BirdKind::Red => 25.0,
            BirdKind::Blue => 17.5,
            BirdKind::Yellow => 23.0,
            BirdKind::Black => 24.5,
            BirdKind::White => 25.0,
        }
    }

    pub fn mass(self) -> f32 {
        match self {
            BirdKind::Red => 3.2,
            BirdKind::Blue => 1.8,
            BirdKind::Yellow => 2.5,
            BirdKind::Black => 4.4,
            BirdKind::White => 3.5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PigKind {
    Normal,
    Mustache,
    Helmet,
    King,
    Boss,
}

impl PigKind {
    pub fn radius(self) -> f32 {
        match self {
            PigKind::Normal => 23.0,
            PigKind::Mustache => 23.0,
            PigKind::Helmet => 24.0,
            PigKind::King => 31.0,
            PigKind::Boss => 36.0,
        }
    }

    pub fn max_hp(self) -> f32 {
        match self {
            PigKind::Normal => 48.0,
            PigKind::Mustache => 92.0,
            PigKind::Helmet => 165.0,
            PigKind::King => 195.0,
            PigKind::Boss => 240.0,
        }
    }

    pub fn mass(self) -> f32 {
        match self {
            PigKind::Normal => 1.6,
            PigKind::Mustache => 2.0,
            PigKind::Helmet => 2.6,
            PigKind::King => 3.8,
            PigKind::Boss => 5.0,
        }
    }

    pub fn score_value(self) -> u32 {
        match self {
            PigKind::Boss => 12000,
            PigKind::King => 8000,
            _ => 5000,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockMat {
    Wood,
    Glass,
    Stone,
    Tnt,
    Foundation,
    FloatingLedge,
}

impl BlockMat {
    pub fn is_static(self) -> bool {
        matches!(self, BlockMat::Foundation | BlockMat::FloatingLedge)
    }

    pub fn max_hp(self) -> f32 {
        match self {
            BlockMat::Wood => 128.0,
            BlockMat::Glass => 54.0,
            BlockMat::Stone => 265.0,
            BlockMat::Tnt => 24.0,
            BlockMat::Foundation | BlockMat::FloatingLedge => 1.0e9,
        }
    }

    pub fn density(self) -> f32 {
        match self {
            BlockMat::Wood => 1.0,
            BlockMat::Glass => 0.65,
            BlockMat::Stone => 2.2,
            BlockMat::Tnt => 0.9,
            BlockMat::Foundation | BlockMat::FloatingLedge => 0.0,
        }
    }

    pub fn friction(self) -> f32 {
        match self {
            BlockMat::Wood => 0.55,
            BlockMat::Glass => 0.25,
            BlockMat::Stone => 0.65,
            BlockMat::Tnt => 0.55,
            BlockMat::Foundation | BlockMat::FloatingLedge => 0.68,
        }
    }

    pub fn score_value(self) -> u32 {
        match self {
            BlockMat::Wood => 500,
            BlockMat::Glass => 500,
            BlockMat::Stone => 800,
            BlockMat::Tnt => 1000,
            BlockMat::Foundation | BlockMat::FloatingLedge => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AbOutcome {
    Playing,
    Victory {
        stars: u8,
        bird_bonus: u32,
        total_score: u32,
    },
    Defeat,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TurnPhase {
    ReadyToAim,
    Aiming,
    InFlight,
    Settling { timer: f32 },
    NextBirdHop { timer: f32 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AbSave {
    #[serde(default)]
    pub selected_level: usize,
    #[serde(default)]
    pub stars: Vec<u8>,
    #[serde(default)]
    pub best_scores: Vec<u32>,
    #[serde(default)]
    pub selected_chapter: usize,
    #[serde(default)]
    pub selected_page: usize,
}

impl Default for AbSave {
    fn default() -> Self {
        Self {
            selected_level: 0,
            stars: vec![0; TOTAL_LEVELS],
            best_scores: vec![0; TOTAL_LEVELS],
            selected_chapter: 0,
            selected_page: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct BoulderBody {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub omega: f32,
    pub mass: f32,
    pub inv_mass: f32,
    pub sleeping: bool,
    pub sleep_timer: f32,
    pub spawn_x: f32,
    pub spawn_y: f32,
    pub alive: bool,
}

#[derive(Clone, Debug)]
pub struct BlockBody {
    pub x: f32, // center x
    pub y: f32, // center y
    pub w: f32,
    pub h: f32,
    pub angle: f32,
    pub vx: f32,
    pub vy: f32,
    pub omega: f32,
    pub mat: BlockMat,
    pub hp: f32,
    pub max_hp: f32,
    pub mass: f32,
    pub inv_mass: f32,
    pub inv_inertia: f32,
    pub sleeping: bool,
    pub sleep_timer: f32,
    pub spawn_x: f32,
    pub spawn_y: f32,
    pub alive: bool,
    pub crack_seed: u32,
}

#[derive(Clone, Debug)]
pub struct PigBody {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub omega: f32,
    pub kind: PigKind,
    pub hp: f32,
    pub max_hp: f32,
    pub mass: f32,
    pub inv_mass: f32,
    pub sleeping: bool,
    pub sleep_timer: f32,
    pub spawn_x: f32,
    pub spawn_y: f32,
    pub alive: bool,
    pub blink_phase: f32,
}

#[derive(Clone, Debug)]
pub struct BirdBody {
    pub kind: BirdKind,
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub omega: f32,
    pub mass: f32,
    pub inv_mass: f32,
    pub alive: bool,
    pub skill_used: bool,
    pub boost_timer: f32,
    pub impacted: bool,
    pub bomb_timer: Option<f32>,
    pub trail: Vec<(f32, f32)>,
    pub trail_accum: f32,
}

#[derive(Clone, Debug)]
pub struct EggProjectile {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub r: f32,
    pub alive: bool,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub size: f32,
    pub rot: f32,
    pub vrot: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: [u8; 4],
    pub kind: ParticleKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleKind {
    Debris,
    Smoke,
    Spark,
    Feather,
}

#[derive(Clone, Debug)]
pub struct Shockwave {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub max_radius: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct FloatPopup {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub life: f32,
    pub max_life: f32,
    pub value: u32,
    pub color: [u8; 3],
}

pub struct AngryBirdsGame {
    pub save: AbSave,
    pub screen: AbScreen,
    pub active_level: usize,
    pub phase: TurnPhase,
    pub outcome: AbOutcome,
    pub pull: (f32, f32),
    pub queue: Vec<BirdKind>,
    pub active_bird: Option<BirdKind>,
    pub birds: Vec<BirdBody>,
    pub eggs: Vec<EggProjectile>,
    pub blocks: Vec<BlockBody>,
    pub pigs: Vec<PigBody>,
    pub boulders: Vec<BoulderBody>,
    pub banners: Vec<BannerSpec>,
    pub particles: Vec<Particle>,
    pub shockwaves: Vec<Shockwave>,
    pub popups: Vec<FloatPopup>,
    pub score: u32,
    pub time: f32,
    pub camera_zoom: f32,
    pub target_zoom: f32,
    pub camera_pan_x: f32,
    pub camera_shake: f32,
    pub chapter_notice: Option<&'static str>,
    pub chapter_notice_timer: f32,
    pub preview_lock_last: bool,
    pub thumbs_dirty: bool,
    pub ui_dirty: bool,
    pub save_dirty: bool,
    rng_state: u32,
}

impl AngryBirdsGame {
    pub fn new(mut save: AbSave) -> Self {
        save.stars.resize(TOTAL_LEVELS, 0);
        save.best_scores.resize(TOTAL_LEVELS, 0);
        save.selected_level = save.selected_level.min(TOTAL_LEVELS - 1);
        save.selected_chapter = save.selected_chapter.min(TOTAL_CHAPTERS - 1);
        save.selected_page = save.selected_page.min(1);
        let active_level = save.selected_level;
        let mut g = Self {
            save,
            screen: AbScreen::LevelSelect,
            active_level,
            phase: TurnPhase::ReadyToAim,
            outcome: AbOutcome::Playing,
            pull: (0.0, 0.0),
            queue: Vec::new(),
            active_bird: None,
            birds: Vec::new(),
            eggs: Vec::new(),
            blocks: Vec::new(),
            pigs: Vec::new(),
            boulders: Vec::new(),
            banners: Vec::new(),
            particles: Vec::new(),
            shockwaves: Vec::new(),
            popups: Vec::new(),
            score: 0,
            time: 0.0,
            camera_zoom: 1.0,
            target_zoom: 1.0,
            camera_pan_x: 0.0,
            camera_shake: 0.0,
            chapter_notice: None,
            chapter_notice_timer: 0.0,
            preview_lock_last: false,
            thumbs_dirty: false,
            ui_dirty: true,
            save_dirty: false,
            rng_state: 0x9E37_79B9,
        };
        g.load_level(active_level, false);
        g
    }

    fn next_rand(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x as f32) / (u32::MAX as f32)
    }

    pub fn earned_stars(&self) -> u32 {
        self.save.stars.iter().map(|&s| s as u32).sum()
    }

    pub fn max_stars(&self) -> u32 {
        (TOTAL_LEVELS as u32) * 3
    }

    pub fn alive_pigs(&self) -> usize {
        self.pigs.iter().filter(|p| p.alive).count()
    }

    pub fn remaining_birds_count(&self) -> usize {
        self.queue.len()
    }

    pub fn load_level(&mut self, idx: usize, open_battle: bool) {
        let idx = idx.min(TOTAL_LEVELS - 1);
        let def = level_def(idx);
        self.active_level = idx;
        self.save.selected_level = idx;
        self.outcome = AbOutcome::Playing;
        self.pull = (0.0, 0.0);
        self.birds.clear();
        self.eggs.clear();
        self.particles.clear();
        self.shockwaves.clear();
        self.popups.clear();
        self.score = 0;
        self.camera_shake = 0.0;
        self.camera_pan_x = 0.0;
        self.target_zoom = 1.0;
        self.camera_zoom = 1.0;

        self.blocks = def
            .blocks
            .iter()
            .enumerate()
            .map(|(i, b)| {
                let cx = b.x + b.w * 0.5;
                let cy = b.y + b.h * 0.5;
                let (mass, inv_mass, inv_inertia) = if b.mat.is_static() {
                    (0.0, 0.0, 0.0)
                } else {
                    let m = (b.w * b.h * b.mat.density() / 900.0).max(0.8);
                    let inertia = m * (b.w * b.w + b.h * b.h) / 12.0;
                    (m, 1.0 / m, 1.0 / inertia.max(1.0))
                };
                BlockBody {
                    x: cx,
                    y: cy,
                    w: b.w,
                    h: b.h,
                    angle: 0.0,
                    vx: 0.0,
                    vy: 0.0,
                    omega: 0.0,
                    mat: b.mat,
                    hp: b.mat.max_hp(),
                    max_hp: b.mat.max_hp(),
                    mass,
                    inv_mass,
                    inv_inertia,
                    sleeping: true,
                    sleep_timer: 0.0,
                    spawn_x: cx,
                    spawn_y: cy,
                    alive: true,
                    crack_seed: (i as u32).wrapping_mul(2654435761) ^ (idx as u32 + 17),
                }
            })
            .collect();

        self.pigs = def
            .pigs
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let r = p.kind.radius();
                let m = p.kind.mass();
                PigBody {
                    x: p.cx,
                    y: p.cy,
                    r,
                    vx: 0.0,
                    vy: 0.0,
                    angle: 0.0,
                    omega: 0.0,
                    kind: p.kind,
                    hp: p.kind.max_hp(),
                    max_hp: p.kind.max_hp(),
                    mass: m,
                    inv_mass: 1.0 / m,
                    sleeping: true,
                    sleep_timer: 0.0,
                    spawn_x: p.cx,
                    spawn_y: p.cy,
                    alive: true,
                    blink_phase: i as f32 * 1.7,
                }
            })
            .collect();

        self.boulders = def
            .boulders
            .iter()
            .map(|bo| {
                let m = (bo.r * bo.r / 200.0).max(5.5);
                BoulderBody {
                    x: bo.cx,
                    y: bo.cy,
                    r: bo.r,
                    vx: 0.0,
                    vy: 0.0,
                    angle: 0.0,
                    omega: 0.0,
                    mass: m,
                    inv_mass: 1.0 / m,
                    sleeping: true,
                    sleep_timer: 0.0,
                    spawn_x: bo.cx,
                    spawn_y: bo.cy,
                    alive: true,
                }
            })
            .collect();
        self.banners = def.banners;

        self.active_bird = def.birds.first().copied();
        self.queue = if def.birds.len() > 1 {
            def.birds[1..].to_vec()
        } else {
            Vec::new()
        };
        self.phase = TurnPhase::ReadyToAim;
        if open_battle {
            self.screen = AbScreen::Battle;
        }
        self.ui_dirty = true;
    }

    pub fn prepare_preview_scene(&mut self, scene: &str) {
        self.save.stars.resize(TOTAL_LEVELS, 0);
        self.save.best_scores.resize(TOTAL_LEVELS, 0);
        match scene {
            "levels" => {
                self.screen = AbScreen::LevelSelect;
                self.save.selected_chapter = 0;
                self.save.selected_page = 0;
                for (i, &st) in [3, 3, 2, 2, 0, 0].iter().enumerate() {
                    self.save.stars[i] = st;
                }
                for (i, &sc) in [28400, 34200, 29800, 32000, 0, 0].iter().enumerate() {
                    self.save.best_scores[i] = sc;
                }
                self.save.selected_level = 3;
                self.preview_lock_last = true;
                self.thumbs_dirty = true;
                self.ui_dirty = true;
            }
            "levels_60" => {
                self.screen = AbScreen::LevelSelect;
                self.save.selected_chapter = 4;
                self.save.selected_page = 1;
                self.preview_lock_last = false;
                for i in 0..TOTAL_LEVELS {
                    self.save.stars[i] = if i < 42 { 3 } else { 2 };
                    self.save.best_scores[i] = 28000 + (i as u32) * 500;
                }
                let p2_stars = [3, 3, 2, 2, 2, 2];
                let p2_scores = [44200, 48600, 42900, 51400, 53800, 58000];
                for i in 0..6 {
                    self.save.stars[54 + i] = p2_stars[i];
                    self.save.best_scores[54 + i] = p2_scores[i];
                }
                self.save.selected_level = 59;
                self.thumbs_dirty = true;
                self.ui_dirty = true;
            }
            "boss_60" => {
                self.preview_lock_last = false;
                self.save.selected_chapter = 4;
                self.save.selected_page = 1;
                self.save.best_scores[59] = 58000;
                self.load_level(59, true);
                self.score = 28600;
                self.pull = (-67.51, 61.49);
                self.phase = TurnPhase::Aiming;
                self.ui_dirty = true;
            }
            "canyon" => {
                self.preview_lock_last = false;
                self.load_level(12, true);
                self.pull = (-72.0, 56.0);
                self.phase = TurnPhase::Aiming;
                self.ui_dirty = true;
            }
            "glacier" => {
                self.preview_lock_last = false;
                self.load_level(24, true);
                self.pull = (-70.0, 52.0);
                self.phase = TurnPhase::Aiming;
                self.ui_dirty = true;
            }
            "volcano" => {
                self.preview_lock_last = false;
                self.load_level(36, true);
                self.pull = (-74.0, 58.0);
                self.phase = TurnPhase::Aiming;
                self.ui_dirty = true;
            }
            "battle" | "battle_1_4" => {
                for (i, &st) in [3, 3, 2, 2, 0, 0].iter().enumerate() {
                    self.save.stars[i] = st;
                }
                for (i, &sc) in [28400, 34200, 29800, 32000, 0, 0].iter().enumerate() {
                    self.save.best_scores[i] = sc;
                }
                self.preview_lock_last = false;
                self.load_level(3, true);
                self.score = 18450;
                self.pull = (-74.75, 65.87);
                self.phase = TurnPhase::Aiming;
                self.ui_dirty = true;
            }
            "action" => {
                for (i, &st) in [3, 3, 2, 2, 0, 0].iter().enumerate() {
                    self.save.stars[i] = st;
                }
                for (i, &sc) in [28400, 34200, 29800, 32000, 0, 0].iter().enumerate() {
                    self.save.best_scores[i] = sc;
                }
                self.load_level(3, true);
                self.pull = (-82.0, 56.0);
                self.release_launch();
                for _ in 0..70 {
                    self.tick(1.0 / 60.0);
                }
                self.ui_dirty = true;
            }
            _ => {}
        }
    }

    pub fn set_pull(&mut self, dx: f32, dy: f32) {
        if self.outcome != AbOutcome::Playing {
            return;
        }
        let len = (dx * dx + dy * dy).sqrt();
        let (mut px, mut py) = if len > MAX_PULL && len > 0.001 {
            (dx / len * MAX_PULL, dy / len * MAX_PULL)
        } else {
            (dx, dy)
        };
        // Keep pull above ground so the bird never clips into dirt
        if SLING_Y + py > GROUND_Y - 28.0 {
            py = GROUND_Y - 28.0 - SLING_Y;
        }
        // Clamp slight forward drag so shots always travel rightward
        if px > 24.0 {
            px = 24.0;
        }
        self.pull = (px, py);
        self.phase = TurnPhase::Aiming;
    }

    pub fn cancel_aim(&mut self) {
        self.pull = (0.0, 0.0);
        if matches!(self.phase, TurnPhase::Aiming) {
            self.phase = TurnPhase::ReadyToAim;
        }
    }

    pub fn launch_velocity(&self) -> (f32, f32) {
        (-self.pull.0 * LAUNCH_SPEED_SCALE, -self.pull.1 * LAUNCH_SPEED_SCALE)
    }

    pub fn release_launch(&mut self) -> bool {
        if !matches!(self.phase, TurnPhase::Aiming | TurnPhase::ReadyToAim) {
            return false;
        }
        let len = (self.pull.0 * self.pull.0 + self.pull.1 * self.pull.1).sqrt();
        if len < 16.0 {
            self.cancel_aim();
            return false;
        }
        let Some(kind) = self.active_bird.take() else {
            return false;
        };
        let (vx, vy) = self.launch_velocity();
        self.birds.push(BirdBody {
            kind,
            x: SLING_X,
            y: SLING_Y,
            r: kind.radius(),
            vx,
            vy,
            angle: vy.atan2(vx),
            omega: 0.0,
            mass: kind.mass(),
            inv_mass: 1.0 / kind.mass(),
            alive: true,
            skill_used: false,
            boost_timer: 0.0,
            impacted: false,
            bomb_timer: None,
            trail: vec![(SLING_X, SLING_Y)],
            trail_accum: 0.0,
        });
        self.pull = (0.0, 0.0);
        self.phase = TurnPhase::InFlight;
        self.ui_dirty = true;
        true
    }

    /// Predicts parabolic dotted aim points from SLING_X/Y until first block/pig/ground hit.
    pub fn predict_aim_points(&self) -> (Vec<(f32, f32)>, Option<(f32, f32)>) {
        let len = (self.pull.0 * self.pull.0 + self.pull.1 * self.pull.1).sqrt();
        if len < 14.0 || !matches!(self.phase, TurnPhase::Aiming) {
            return (Vec::new(), None);
        }
        let (vx, vy) = self.launch_velocity();
        let mut pts = Vec::with_capacity(20);
        let mut impact = None;
        let dt_sample = 0.055;
        for i in 1..=36 {
            let t = i as f32 * dt_sample;
            let px = SLING_X + vx * t;
            let py = SLING_Y + vy * t + 0.5 * GRAVITY * t * t;
            if py >= GROUND_Y - 6.0 || px > DESIGN_W + 40.0 {
                impact = Some((px.min(DESIGN_W - 20.0), py.min(GROUND_Y - 6.0)));
                break;
            }
            let hit_block = self.blocks.iter().any(|b| {
                b.alive
                    && px >= b.x - b.w * 0.5 - 4.0
                    && px <= b.x + b.w * 0.5 + 4.0
                    && py >= b.y - b.h * 0.5 - 4.0
                    && py <= b.y + b.h * 0.5 + 4.0
            });
            let hit_pig = self
                .pigs
                .iter()
                .any(|p| p.alive && (px - p.x).powi(2) + (py - p.y).powi(2) <= (p.r + 6.0).powi(2));
            if hit_block || hit_pig {
                impact = Some((px, py));
                break;
            }
            pts.push((px, py));
            if pts.len() >= 26 {
                break;
            }
        }
        (pts, impact)
    }

    pub fn trigger_skill(&mut self) -> bool {
        if self.phase != TurnPhase::InFlight {
            return false;
        }
        let Some(idx) = self.birds.iter().position(|b| b.alive && !b.skill_used && !b.impacted) else {
            return false;
        };
        let kind = self.birds[idx].kind;
        let bx = self.birds[idx].x;
        let by = self.birds[idx].y;
        let vx = self.birds[idx].vx;
        let vy = self.birds[idx].vy;
        self.birds[idx].skill_used = true;

        match kind {
            BirdKind::Red => {
                self.shockwaves.push(Shockwave {
                    x: bx,
                    y: by,
                    radius: 16.0,
                    max_radius: 135.0,
                    life: 0.34,
                    max_life: 0.34,
                    color: [244, 63, 94],
                });
                self.apply_radial_blast(bx, by, 135.0, 520.0, 55.0, false);
                self.spawn_burst(bx, by, 12, [255, 110, 130, 230], ParticleKind::Feather, 240.0);
                self.camera_shake = self.camera_shake.max(6.0);
            }
            BirdKind::Blue => {
                let speed = (vx * vx + vy * vy).sqrt().max(260.0);
                let base_ang = vy.atan2(vx);
                let mut clones = Vec::new();
                for delta in [-0.24_f32, 0.24_f32] {
                    let ang = base_ang + delta;
                    clones.push(BirdBody {
                        kind: BirdKind::Blue,
                        x: bx,
                        y: by,
                        r: BirdKind::Blue.radius(),
                        vx: ang.cos() * speed * 1.05,
                        vy: ang.sin() * speed * 1.05,
                        angle: ang,
                        omega: 0.0,
                        mass: BirdKind::Blue.mass(),
                        inv_mass: 1.0 / BirdKind::Blue.mass(),
                        alive: true,
                        skill_used: true,
                        boost_timer: 0.0,
                        impacted: false,
                        bomb_timer: None,
                        trail: vec![(bx, by)],
                        trail_accum: 0.0,
                    });
                }
                self.birds.extend(clones);
                self.shockwaves.push(Shockwave {
                    x: bx,
                    y: by,
                    radius: 12.0,
                    max_radius: 78.0,
                    life: 0.25,
                    max_life: 0.25,
                    color: [56, 189, 248],
                });
                self.spawn_burst(bx, by, 14, [96, 195, 255, 240], ParticleKind::Feather, 220.0);
            }
            BirdKind::Yellow => {
                let speed = (vx * vx + vy * vy).sqrt().max(1.0);
                let new_speed = (speed * 1.95).max(1150.0);
                self.birds[idx].vx = vx / speed * new_speed;
                self.birds[idx].vy = vy / speed * new_speed;
                self.birds[idx].boost_timer = 0.35;
                self.shockwaves.push(Shockwave {
                    x: bx,
                    y: by,
                    radius: 12.0,
                    max_radius: 90.0,
                    life: 0.24,
                    max_life: 0.24,
                    color: [250, 204, 21],
                });
                self.spawn_burst(bx, by, 14, [254, 240, 138, 245], ParticleKind::Spark, 290.0);
                self.camera_shake = self.camera_shake.max(4.5);
            }
            BirdKind::Black => {
                self.birds[idx].alive = false;
                self.birds[idx].bomb_timer = None;
                self.trigger_explosion(bx, by, 215.0, 980.0, 240.0);
            }
            BirdKind::White => {
                self.eggs.push(EggProjectile {
                    x: bx,
                    y: by + 18.0,
                    vx: vx * 0.14,
                    vy: 540.0,
                    r: 15.0,
                    alive: true,
                });
                self.birds[idx].vx = vx.max(260.0) * 1.15;
                self.birds[idx].vy = -480.0;
                self.spawn_burst(bx, by + 10.0, 10, [255, 253, 245, 235], ParticleKind::Feather, 190.0);
            }
        }
        true
    }

    pub fn toggle_zoom(&mut self) {
        self.target_zoom = if self.target_zoom > 1.15 { 1.0 } else { 1.34 };
    }

    pub fn trigger_explosion(&mut self, cx: f32, cy: f32, radius: f32, impulse: f32, damage: f32) {
        self.camera_shake = self.camera_shake.max(13.0);
        self.shockwaves.push(Shockwave {
            x: cx,
            y: cy,
            radius: 18.0,
            max_radius: radius,
            life: 0.42,
            max_life: 0.42,
            color: [251, 146, 60],
        });
        self.spawn_burst(cx, cy, 24, [255, 224, 92, 255], ParticleKind::Spark, 460.0);
        self.spawn_burst(cx, cy, 18, [239, 68, 68, 240], ParticleKind::Debris, 390.0);
        self.spawn_burst(cx, cy, 14, [71, 85, 105, 210], ParticleKind::Smoke, 180.0);
        self.apply_radial_blast(cx, cy, radius, impulse, damage, true);
    }

    fn apply_radial_blast(
        &mut self,
        cx: f32,
        cy: f32,
        radius: f32,
        impulse: f32,
        damage: f32,
        chain_tnt: bool,
    ) {
        let mut chain_positions = Vec::new();

        for b in &mut self.blocks {
            if !b.alive || b.mat.is_static() {
                continue;
            }
            let dx = b.x - cx;
            let dy = b.y - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= radius + b.w.max(b.h) * 0.45 {
                let falloff = (1.0 - dist / (radius + b.w.max(b.h) * 0.45)).clamp(0.18, 1.0);
                let (nx, ny) = if dist > 0.001 {
                    (dx / dist, dy / dist)
                } else {
                    (0.0, -1.0)
                };
                b.sleeping = false;
                b.sleep_timer = 0.0;
                b.vx += nx * impulse * falloff * b.inv_mass;
                b.vy += (ny * impulse * falloff - 140.0 * falloff) * b.inv_mass;
                b.omega += (nx * 4.5 - ny * 1.5) * falloff * b.inv_mass;
                let mat_mul = match b.mat {
                    BlockMat::Glass => 1.6,
                    BlockMat::Wood => 1.15,
                    BlockMat::Stone => 0.95,
                    BlockMat::Tnt => 2.5,
                    BlockMat::Foundation | BlockMat::FloatingLedge => 0.0,
                };
                b.hp -= damage * falloff * mat_mul;
                if b.hp <= 0.0 {
                    b.alive = false;
                    if self.outcome == AbOutcome::Playing {
                        self.score += b.mat.score_value();
                    }
                    if b.mat == BlockMat::Tnt && chain_tnt {
                        chain_positions.push((b.x, b.y));
                    }
                    let col = block_particle_color(b.mat);
                    let bx = b.x;
                    let by = b.y;
                    let n = if b.mat == BlockMat::Stone { 12 } else { 9 };
                    let mut p_rng = b.crack_seed.wrapping_add(1337);
                    for _ in 0..n {
                        p_rng = p_rng.wrapping_mul(1664525).wrapping_add(1013904223);
                        let a = (p_rng as f32 / u32::MAX as f32) * PI * 2.0;
                        p_rng = p_rng.wrapping_mul(1664525).wrapping_add(1013904223);
                        let spd = 80.0 + (p_rng as f32 / u32::MAX as f32) * 260.0;
                        self.particles.push(Particle {
                            x: bx,
                            y: by,
                            vx: a.cos() * spd,
                            vy: a.sin() * spd - 90.0,
                            size: 6.0 + (p_rng % 7) as f32,
                            rot: a,
                            vrot: (a - PI) * 2.5,
                            life: 0.65,
                            max_life: 0.65,
                            color: col,
                            kind: ParticleKind::Debris,
                        });
                    }
                }
            }
        }

        for p in &mut self.pigs {
            if !p.alive {
                continue;
            }
            let dx = p.x - cx;
            let dy = p.y - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= radius + p.r {
                let falloff = (1.0 - dist / (radius + p.r)).clamp(0.18, 1.0);
                let (nx, ny) = if dist > 0.001 {
                    (dx / dist, dy / dist)
                } else {
                    (0.0, -1.0)
                };
                p.sleeping = false;
                p.sleep_timer = 0.0;
                p.vx += nx * impulse * 0.72 * falloff * p.inv_mass;
                p.vy += (ny * impulse * 0.72 * falloff - 160.0 * falloff) * p.inv_mass;
                p.hp -= damage * 1.15 * falloff;
                if p.hp <= 0.0 {
                    p.alive = false;
                    let val = p.kind.score_value();
                    if self.outcome == AbOutcome::Playing {
                        self.score += val;
                    }
                    self.popups.push(FloatPopup {
                        x: p.x,
                        y: p.y - 16.0,
                        vy: -68.0,
                        life: 0.95,
                        max_life: 0.95,
                        value: val,
                        color: [101, 201, 53],
                    });
                    let px = p.x;
                    let py = p.y;
                    self.particles.push(Particle {
                        x: px,
                        y: py,
                        vx: 0.0,
                        vy: -20.0,
                        size: p.r * 1.25,
                        rot: 0.0,
                        vrot: 0.0,
                        life: 0.35,
                        max_life: 0.35,
                        color: [220, 252, 210, 230],
                        kind: ParticleKind::Smoke,
                    });
                }
            }
        }

        for bo in &mut self.boulders {
            if !bo.alive {
                continue;
            }
            let dx = bo.x - cx;
            let dy = bo.y - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= radius + bo.r {
                let falloff = (1.0 - dist / (radius + bo.r)).clamp(0.18, 1.0);
                let (nx, ny) = if dist > 0.001 {
                    (dx / dist, dy / dist)
                } else {
                    (0.0, -1.0)
                };
                bo.sleeping = false;
                bo.sleep_timer = 0.0;
                bo.vx += nx * impulse * 0.55 * falloff * bo.inv_mass;
                bo.vy += (ny * impulse * 0.55 * falloff - 90.0 * falloff) * bo.inv_mass;
                bo.omega += (nx * 3.0) * falloff;
            }
        }

        // Propagate wake upward from displaced/destroyed area
        self.wake_near(cx, cy, radius + 120.0);

        for (tx, ty) in chain_positions {
            self.trigger_explosion(tx, ty, 190.0, 920.0, 220.0);
        }
    }

    fn wake_near(&mut self, cx: f32, cy: f32, radius: f32) {
        let r2 = radius * radius;
        for b in &mut self.blocks {
            if b.alive && !b.mat.is_static() {
                let d2 = (b.x - cx).powi(2) + (b.y - cy).powi(2);
                if d2 <= r2 {
                    b.sleeping = false;
                    b.sleep_timer = 0.0;
                }
            }
        }
        for p in &mut self.pigs {
            if p.alive {
                let d2 = (p.x - cx).powi(2) + (p.y - cy).powi(2);
                if d2 <= r2 {
                    p.sleeping = false;
                    p.sleep_timer = 0.0;
                }
            }
        }
        for bo in &mut self.boulders {
            if bo.alive {
                let d2 = (bo.x - cx).powi(2) + (bo.y - cy).powi(2);
                if d2 <= r2 {
                    bo.sleeping = false;
                    bo.sleep_timer = 0.0;
                }
            }
        }
    }

    fn wake_above(&mut self, support_x: f32, support_y: f32, support_w: f32) {
        let half = support_w * 0.62 + 34.0;
        for b in &mut self.blocks {
            if b.alive && !b.mat.is_static() && b.sleeping {
                if (b.x - support_x).abs() <= half + b.w * 0.5 && b.y <= support_y + 12.0 {
                    b.sleeping = false;
                    b.sleep_timer = 0.0;
                }
            }
        }
        for p in &mut self.pigs {
            if p.alive && p.sleeping {
                if (p.x - support_x).abs() <= half + p.r && p.y <= support_y + 14.0 {
                    p.sleeping = false;
                    p.sleep_timer = 0.0;
                }
            }
        }
        for bo in &mut self.boulders {
            if bo.alive && bo.sleeping {
                if (bo.x - support_x).abs() <= bo.r + support_w * 0.5 + 48.0
                    && (bo.y - support_y).abs() <= bo.r + 64.0
                {
                    bo.sleeping = false;
                    bo.sleep_timer = 0.0;
                    let dir = if support_x >= bo.x { 1.0 } else { -1.0 };
                    bo.vx += dir * 68.0;
                }
            }
        }
    }

    fn spawn_burst(
        &mut self,
        x: f32,
        y: f32,
        count: usize,
        color: [u8; 4],
        kind: ParticleKind,
        max_spd: f32,
    ) {
        for _ in 0..count {
            let a = self.next_rand() * PI * 2.0;
            let spd = 45.0 + self.next_rand() * max_spd;
            let size = match kind {
                ParticleKind::Smoke => 12.0 + self.next_rand() * 14.0,
                ParticleKind::Spark => 3.5 + self.next_rand() * 5.0,
                ParticleKind::Feather => 5.0 + self.next_rand() * 5.0,
                ParticleKind::Debris => 5.0 + self.next_rand() * 8.0,
            };
            let max_life = match kind {
                ParticleKind::Smoke => 0.55 + self.next_rand() * 0.35,
                ParticleKind::Spark => 0.28 + self.next_rand() * 0.28,
                _ => 0.45 + self.next_rand() * 0.45,
            };
            let vrot = (self.next_rand() - 0.5) * 10.0;
            self.particles.push(Particle {
                x,
                y,
                vx: a.cos() * spd,
                vy: a.sin() * spd - 65.0,
                size,
                rot: a,
                vrot,
                life: max_life,
                max_life,
                color,
                kind,
            });
        }
    }

    pub fn tick(&mut self, raw_dt: f32) {
        let dt = raw_dt.clamp(0.0, 0.05);
        self.time += dt;

        if self.chapter_notice_timer > 0.0 {
            self.chapter_notice_timer = (self.chapter_notice_timer - dt).max(0.0);
            if self.chapter_notice_timer <= 0.0 {
                self.chapter_notice = None;
                self.ui_dirty = true;
            }
        }

        if self.screen != AbScreen::Battle {
            return;
        }

        self.camera_shake = (self.camera_shake - dt * 28.0).max(0.0);
        self.camera_zoom += (self.target_zoom - self.camera_zoom) * (dt * 7.5).min(1.0);

        // Gently follow flying bird if zoomed in
        let desired_pan = if self.camera_zoom > 1.03 {
            if let Some(b) = self.birds.iter().find(|b| b.alive) {
                (b.x - DESIGN_W * 0.5).clamp(-260.0, 320.0)
            } else {
                180.0
            }
        } else {
            0.0
        };
        self.camera_pan_x += (desired_pan - self.camera_pan_x) * (dt * 4.5).min(1.0);

        // Update VFX
        for p in &mut self.particles {
            p.life -= dt;
            if p.kind != ParticleKind::Smoke {
                p.vy += GRAVITY * 0.55 * dt;
            } else {
                p.vx *= 0.94;
                p.vy *= 0.94;
                p.vy -= 28.0 * dt;
            }
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.rot += p.vrot * dt;
        }
        self.particles.retain(|p| p.life > 0.0);

        for sw in &mut self.shockwaves {
            sw.life -= dt;
            let k = 1.0 - (sw.life / sw.max_life).clamp(0.0, 1.0);
            sw.radius = sw.max_radius * (0.12 + 0.88 * (1.0 - (1.0 - k).powi(3)));
        }
        self.shockwaves.retain(|sw| sw.life > 0.0);

        for pop in &mut self.popups {
            pop.life -= dt;
            pop.y += pop.vy * dt;
            pop.vy *= 0.94;
        }
        self.popups.retain(|p| p.life > 0.0);

        // Sub-stepped rigid-body physics
        let sub_dt = dt / SUBSTEPS as f32;
        for _ in 0..SUBSTEPS {
            self.step_physics(sub_dt);
        }

        // Update bomb timers & bird trails
        let mut bomb_detonations = Vec::new();
        for b in &mut self.birds {
            if !b.alive {
                continue;
            }
            if let Some(t) = b.bomb_timer.as_mut() {
                *t -= dt;
                if *t <= 0.0 {
                    b.alive = false;
                    bomb_detonations.push((b.x, b.y));
                }
            }
            b.trail_accum += dt;
            if b.trail_accum >= 0.035 {
                b.trail_accum = 0.0;
                if b.trail.len() < 42 {
                    b.trail.push((b.x, b.y));
                }
            }
            if b.x > DESIGN_W + 260.0 || b.x < -160.0 || b.y > GROUND_Y + 80.0 {
                b.alive = false;
            }
        }
        for (bx, by) in bomb_detonations {
            self.trigger_explosion(bx, by, 215.0, 980.0, 240.0);
        }

        // Out-of-bounds pigs pop
        let mut oob_popups = Vec::new();
        for p in &mut self.pigs {
            if p.alive && (p.x > DESIGN_W + 180.0 || p.x < -120.0 || p.y > GROUND_Y + 60.0) {
                p.alive = false;
                let v = p.kind.score_value();
                if self.outcome == AbOutcome::Playing {
                    self.score += v;
                }
                oob_popups.push((p.x.clamp(80.0, DESIGN_W - 80.0), GROUND_Y - 40.0, v));
            }
        }
        for (px, py, v) in oob_popups {
            self.popups.push(FloatPopup {
                x: px,
                y: py,
                vy: -60.0,
                life: 0.9,
                max_life: 0.9,
                value: v,
                color: [101, 201, 53],
            });
        }

        // Handle turn progression & win/loss detection
        if self.outcome == AbOutcome::Playing {
            match self.phase {
                TurnPhase::InFlight => {
                    let any_fast = self.birds.iter().any(|b| {
                        b.alive && (b.vx.hypot(b.vy) > 62.0 || b.bomb_timer.is_some())
                    });
                    if !any_fast {
                        self.phase = TurnPhase::Settling { timer: 1.15 };
                    }
                }
                TurnPhase::Settling { mut timer } => {
                    timer -= dt;
                    let moving = self.blocks.iter().any(|b| {
                        b.alive && !b.sleeping && b.vx.hypot(b.vy) > 38.0
                    }) || self.pigs.iter().any(|p| {
                        p.alive && !p.sleeping && p.vx.hypot(p.vy) > 38.0
                    });
                    if moving && timer < 0.45 {
                        timer = 0.45;
                    }
                    if timer <= 0.0 || self.alive_pigs() == 0 {
                        if self.alive_pigs() == 0 {
                            self.finish_victory();
                        } else if !self.queue.is_empty() {
                            self.birds.clear();
                            self.active_bird = Some(self.queue.remove(0));
                            self.phase = TurnPhase::NextBirdHop { timer: 0.36 };
                            self.ui_dirty = true;
                        } else {
                            self.outcome = AbOutcome::Defeat;
                            self.ui_dirty = true;
                        }
                    } else {
                        self.phase = TurnPhase::Settling { timer };
                    }
                }
                TurnPhase::NextBirdHop { mut timer } => {
                    timer -= dt;
                    if timer <= 0.0 {
                        self.phase = TurnPhase::ReadyToAim;
                        self.ui_dirty = true;
                    } else {
                        self.phase = TurnPhase::NextBirdHop { timer };
                    }
                }
                _ => {}
            }
        }
    }

    fn finish_victory(&mut self) {
        let bonus = (self.queue.len() as u32) * 5000;
        let total = self.score + bonus;
        self.score = total;
        let (s1, s2, s3) = level_def(self.active_level).star_thresholds;
        let stars = if total >= s3 {
            3
        } else if total >= s2 {
            2
        } else if total >= s1 {
            1
        } else {
            1
        };
        if stars > self.save.stars[self.active_level] {
            self.save.stars[self.active_level] = stars;
            self.save_dirty = true;
        }
        if total > self.save.best_scores[self.active_level] {
            self.save.best_scores[self.active_level] = total;
            self.save_dirty = true;
        }
        self.outcome = AbOutcome::Victory {
            stars,
            bird_bonus: bonus,
            total_score: total,
        };
        self.ui_dirty = true;
    }

    fn step_physics(&mut self, dt: f32) {
        let mut explosions = Vec::new();
        let mut wakes = Vec::new();
        let mut dead_blocks = Vec::new();
        let mut dead_pigs = Vec::new();

        // 1. Integrate velocities
        for b in &mut self.blocks {
            if !b.alive || b.mat.is_static() || b.sleeping {
                continue;
            }
            b.vy += GRAVITY * dt;
            b.vx *= 0.9992;
            b.vy *= 0.9995;
            b.omega *= 0.992;
        }
        for bo in &mut self.boulders {
            if !bo.alive || bo.sleeping {
                continue;
            }
            bo.vy += GRAVITY * dt;
            bo.vx *= 0.999;
            bo.omega = bo.vx / bo.r.max(1.0);
        }
        for p in &mut self.pigs {
            if !p.alive || p.sleeping {
                continue;
            }
            p.vy += GRAVITY * dt;
            p.vx *= 0.9985;
            p.omega *= 0.985;
        }
        for bird in &mut self.birds {
            if !bird.alive {
                continue;
            }
            let g_mul = if bird.boost_timer > 0.0 {
                bird.boost_timer = (bird.boost_timer - dt).max(0.0);
                0.22
            } else {
                1.0
            };
            bird.vy += GRAVITY * g_mul * dt;
            if bird.vx.hypot(bird.vy) > 40.0 && !bird.impacted {
                bird.angle = bird.vy.atan2(bird.vx);
            } else {
                bird.angle += bird.omega * dt;
            }
        }
        for egg in &mut self.eggs {
            if !egg.alive {
                continue;
            }
            egg.vy += GRAVITY * dt;
        }

        // 2. Integrate positions
        for b in &mut self.blocks {
            if !b.alive || b.mat.is_static() || b.sleeping {
                continue;
            }
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            b.angle += b.omega * dt;
            if (b.x - b.spawn_x).hypot(b.y - b.spawn_y) > 2.2 {
                wakes.push((b.spawn_x, b.spawn_y, b.w));
            }
        }
        for bo in &mut self.boulders {
            if !bo.alive || bo.sleeping {
                continue;
            }
            bo.x += bo.vx * dt;
            bo.y += bo.vy * dt;
            bo.angle += bo.omega * dt;
        }
        for p in &mut self.pigs {
            if !p.alive || p.sleeping {
                continue;
            }
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.angle += p.omega * dt;
        }
        for bird in &mut self.birds {
            if !bird.alive {
                continue;
            }
            bird.x += bird.vx * dt;
            bird.y += bird.vy * dt;
        }
        for egg in &mut self.eggs {
            if !egg.alive {
                continue;
            }
            egg.x += egg.vx * dt;
            egg.y += egg.vy * dt;
        }

        // 3. Velocity & positional collision solver
        let n_blocks = self.blocks.len();
        let n_pigs = self.pigs.len();
        let n_birds = self.birds.len();

        for iter in 0..VELOCITY_ITERS {
            let record_dmg = iter == 0;

            // Blocks vs Ground
            for i in 0..n_blocks {
                if !self.blocks[i].alive
                    || self.blocks[i].mat.is_static()
                    || self.blocks[i].sleeping
                {
                    continue;
                }
                let corners = obb_corners(&self.blocks[i]);
                let fric = self.blocks[i].mat.friction();
                for (cx, cy) in corners {
                    let pen = cy - GROUND_Y;
                    if pen > 0.0 {
                        let rx = cx - self.blocks[i].x;
                        let ry = cy - self.blocks[i].y;
                        let vpx = self.blocks[i].vx - self.blocks[i].omega * ry;
                        let vpy = self.blocks[i].vy + self.blocks[i].omega * rx;
                        let vn = vpy; // normal (0, -1) => dot = -vpy, so closing speed is vpy
                        if vn > 0.0 {
                            if record_dmg && vn > 135.0 {
                                let dmg = (vn - 115.0) * 0.28 * self.blocks[i].mass.sqrt();
                                self.blocks[i].hp -= dmg;
                            }
                            let e = if vn > 90.0 { 0.14 } else { 0.0 };
                            let rn = rx; // cross(r, n) where n=(0,-1) => -rx
                            let denom = self.blocks[i].inv_mass + rn * rn * self.blocks[i].inv_inertia;
                            let j = (1.0 + e) * vn / denom.max(1e-5);
                            self.blocks[i].vy -= j * self.blocks[i].inv_mass;
                            self.blocks[i].omega -= rx * j * self.blocks[i].inv_inertia;

                            // Coulomb friction along (1, 0)
                            let rt = ry;
                            let denom_t = self.blocks[i].inv_mass + rt * rt * self.blocks[i].inv_inertia;
                            let jt = (-vpx / denom_t.max(1e-5)).clamp(-j * fric, j * fric);
                            self.blocks[i].vx += jt * self.blocks[i].inv_mass;
                            self.blocks[i].omega -= ry * jt * self.blocks[i].inv_inertia;
                        }
                        if pen > 0.35 {
                            self.blocks[i].y -= (pen - 0.35) * 0.22;
                        }
                    }
                }
            }

            // OBB vs OBB
            for i in 0..n_blocks {
                if !self.blocks[i].alive {
                    continue;
                }
                for j in (i + 1)..n_blocks {
                    if !self.blocks[j].alive {
                        continue;
                    }
                    if (self.blocks[i].sleeping || self.blocks[i].mat.is_static())
                        && (self.blocks[j].sleeping || self.blocks[j].mat.is_static())
                    {
                        continue;
                    }
                    // Quick bounding circle cull
                    let r_sum = (self.blocks[i].w + self.blocks[i].h + self.blocks[j].w + self.blocks[j].h) * 0.38;
                    let dx = self.blocks[j].x - self.blocks[i].x;
                    let dy = self.blocks[j].y - self.blocks[i].y;
                    if dx * dx + dy * dy > r_sum * r_sum {
                        continue;
                    }
                    if let Some((nx, ny, pen, cx, cy)) = sat_obb_obb(&self.blocks[i], &self.blocks[j]) {
                        let a_inv = if self.blocks[i].sleeping { 0.0 } else { self.blocks[i].inv_mass };
                        let b_inv = if self.blocks[j].sleeping { 0.0 } else { self.blocks[j].inv_mass };
                        let a_ii = if self.blocks[i].sleeping { 0.0 } else { self.blocks[i].inv_inertia };
                        let b_ii = if self.blocks[j].sleeping { 0.0 } else { self.blocks[j].inv_inertia };

                        let rvx = (self.blocks[j].vx - self.blocks[j].omega * (cy - self.blocks[j].y))
                            - (self.blocks[i].vx - self.blocks[i].omega * (cy - self.blocks[i].y));
                        let rvy = (self.blocks[j].vy + self.blocks[j].omega * (cx - self.blocks[j].x))
                            - (self.blocks[i].vy + self.blocks[i].omega * (cx - self.blocks[i].x));
                        let rel_vn = rvx * nx + rvy * ny;

                        if rel_vn.abs() > 22.0 {
                            if !self.blocks[i].mat.is_static() {
                                self.blocks[i].sleeping = false;
                            }
                            if !self.blocks[j].mat.is_static() {
                                self.blocks[j].sleeping = false;
                            }
                        }

                        if a_inv + b_inv <= 1e-6 {
                            continue;
                        }
                        let rax = cx - self.blocks[i].x;
                        let ray = cy - self.blocks[i].y;
                        let rbx = cx - self.blocks[j].x;
                        let rby = cy - self.blocks[j].y;

                        if rel_vn < 0.0 {
                            let speed = -rel_vn;
                            if record_dmg && speed > 110.0 {
                                let base = (speed - 95.0) * 0.24;
                                self.blocks[i].hp -= base * self.blocks[j].mass.max(1.2).sqrt() * 0.85;
                                self.blocks[j].hp -= base * self.blocks[i].mass.max(1.2).sqrt() * 0.85;
                            }
                            let e = if speed > 90.0 { 0.12 } else { 0.0 };
                            let ra_cross_n = rax * ny - ray * nx;
                            let rb_cross_n = rbx * ny - rby * nx;
                            let denom = a_inv
                                + b_inv
                                + ra_cross_n * ra_cross_n * a_ii
                                + rb_cross_n * rb_cross_n * b_ii;
                            let j_imp = -(1.0 + e) * rel_vn / denom.max(1e-5);
                            let ix = j_imp * nx;
                            let iy = j_imp * ny;
                            self.blocks[i].vx -= ix * a_inv;
                            self.blocks[i].vy -= iy * a_inv;
                            self.blocks[i].omega -= ra_cross_n * j_imp * a_ii;
                            self.blocks[j].vx += ix * b_inv;
                            self.blocks[j].vy += iy * b_inv;
                            self.blocks[j].omega += rb_cross_n * j_imp * b_ii;

                            // Friction
                            let tx = -ny;
                            let ty = nx;
                            let vt = rvx * tx + rvy * ty;
                            let ra_cross_t = rax * ty - ray * tx;
                            let rb_cross_t = rbx * ty - rby * tx;
                            let denom_t = a_inv
                                + b_inv
                                + ra_cross_t * ra_cross_t * a_ii
                                + rb_cross_t * rb_cross_t * b_ii;
                            let mu = (self.blocks[i].mat.friction() + self.blocks[j].mat.friction()) * 0.5;
                            let jt = (-vt / denom_t.max(1e-5)).clamp(-j_imp * mu, j_imp * mu);
                            self.blocks[i].vx -= jt * tx * a_inv;
                            self.blocks[i].vy -= jt * ty * a_inv;
                            self.blocks[i].omega -= ra_cross_t * jt * a_ii;
                            self.blocks[j].vx += jt * tx * b_inv;
                            self.blocks[j].vy += jt * ty * b_inv;
                            self.blocks[j].omega += rb_cross_t * jt * b_ii;
                        }

                        if pen > 0.35 {
                            let corr = (pen - 0.35) * 0.22 / (a_inv + b_inv);
                            self.blocks[i].x -= nx * corr * a_inv;
                            self.blocks[i].y -= ny * corr * a_inv;
                            self.blocks[j].x += nx * corr * b_inv;
                            self.blocks[j].y += ny * corr * b_inv;
                        }
                    }
                }
            }

            // Pigs vs Ground
            for p in &mut self.pigs {
                if !p.alive || p.sleeping {
                    continue;
                }
                let pen = p.y + p.r - GROUND_Y;
                if pen > 0.0 {
                    if record_dmg && p.vy > 130.0 {
                        p.hp -= (p.vy - 105.0) * 0.36;
                    }
                    if p.vy > 0.0 {
                        p.vy = -p.vy * 0.18;
                        p.vx *= 0.88;
                        p.omega = p.vx / p.r.max(1.0);
                    }
                    p.y -= pen;
                }
            }

            // Pigs vs Blocks
            for pi in 0..n_pigs {
                if !self.pigs[pi].alive {
                    continue;
                }
                for bi in 0..n_blocks {
                    if !self.blocks[bi].alive {
                        continue;
                    }
                    if self.pigs[pi].sleeping
                        && (self.blocks[bi].sleeping || self.blocks[bi].mat.is_static())
                    {
                        continue;
                    }
                    if let Some((nx, ny, pen, cx, cy)) =
                        circle_obb(self.pigs[pi].x, self.pigs[pi].y, self.pigs[pi].r, &self.blocks[bi])
                    {
                        let p_inv = if self.pigs[pi].sleeping { 0.0 } else { self.pigs[pi].inv_mass };
                        let b_inv = if self.blocks[bi].sleeping { 0.0 } else { self.blocks[bi].inv_mass };
                        let b_ii = if self.blocks[bi].sleeping { 0.0 } else { self.blocks[bi].inv_inertia };
                        let rvx = self.pigs[pi].vx
                            - (self.blocks[bi].vx - self.blocks[bi].omega * (cy - self.blocks[bi].y));
                        let rvy = self.pigs[pi].vy
                            - (self.blocks[bi].vy + self.blocks[bi].omega * (cx - self.blocks[bi].x));
                        let rel_vn = rvx * nx + rvy * ny;
                        if rel_vn.abs() > 22.0 {
                            self.pigs[pi].sleeping = false;
                            if !self.blocks[bi].mat.is_static() {
                                self.blocks[bi].sleeping = false;
                            }
                        }
                        if p_inv + b_inv <= 1e-6 {
                            continue;
                        }
                        if rel_vn < 0.0 {
                            let speed = -rel_vn;
                            if record_dmg && speed > 105.0 {
                                self.pigs[pi].hp -= (speed - 90.0) * 0.28 * self.blocks[bi].mass.max(1.0).sqrt();
                                self.blocks[bi].hp -= (speed - 110.0) * 0.12;
                            }
                            let rbx = cx - self.blocks[bi].x;
                            let rby = cy - self.blocks[bi].y;
                            let rb_cn = rbx * ny - rby * nx;
                            let denom = p_inv + b_inv + rb_cn * rb_cn * b_ii;
                            let j_imp = -1.16 * rel_vn / denom.max(1e-5);
                            self.pigs[pi].vx += nx * j_imp * p_inv;
                            self.pigs[pi].vy += ny * j_imp * p_inv;
                            self.blocks[bi].vx -= nx * j_imp * b_inv;
                            self.blocks[bi].vy -= ny * j_imp * b_inv;
                            self.blocks[bi].omega -= rb_cn * j_imp * b_ii;
                        }
                        if pen > 0.3 {
                            let corr = (pen - 0.3) * 0.25 / (p_inv + b_inv);
                            self.pigs[pi].x += nx * corr * p_inv;
                            self.pigs[pi].y += ny * corr * p_inv;
                            self.blocks[bi].x -= nx * corr * b_inv;
                            self.blocks[bi].y -= ny * corr * b_inv;
                        }
                    }
                }
            }

            // Pigs vs Pigs
            for i in 0..n_pigs {
                if !self.pigs[i].alive {
                    continue;
                }
                for j in (i + 1)..n_pigs {
                    if !self.pigs[j].alive {
                        continue;
                    }
                    if self.pigs[i].sleeping && self.pigs[j].sleeping {
                        continue;
                    }
                    let dx = self.pigs[j].x - self.pigs[i].x;
                    let dy = self.pigs[j].y - self.pigs[i].y;
                    let dist = dx.hypot(dy);
                    let min_d = self.pigs[i].r + self.pigs[j].r;
                    if dist < min_d && dist > 1e-4 {
                        let nx = dx / dist;
                        let ny = dy / dist;
                        let pen = min_d - dist;
                        let rvx = self.pigs[j].vx - self.pigs[i].vx;
                        let rvy = self.pigs[j].vy - self.pigs[i].vy;
                        let rel_vn = rvx * nx + rvy * ny;
                        if rel_vn.abs() > 22.0 {
                            self.pigs[i].sleeping = false;
                            self.pigs[j].sleeping = false;
                        }
                        let inv_sum = self.pigs[i].inv_mass + self.pigs[j].inv_mass;
                        if rel_vn < 0.0 {
                            let j_imp = -1.15 * rel_vn / inv_sum;
                            self.pigs[i].vx -= nx * j_imp * self.pigs[i].inv_mass;
                            self.pigs[i].vy -= ny * j_imp * self.pigs[i].inv_mass;
                            self.pigs[j].vx += nx * j_imp * self.pigs[j].inv_mass;
                            self.pigs[j].vy += ny * j_imp * self.pigs[j].inv_mass;
                        }
                        let corr = pen * 0.35 / inv_sum;
                        self.pigs[i].x -= nx * corr * self.pigs[i].inv_mass;
                        self.pigs[i].y -= ny * corr * self.pigs[i].inv_mass;
                        self.pigs[j].x += nx * corr * self.pigs[j].inv_mass;
                        self.pigs[j].y += ny * corr * self.pigs[j].inv_mass;
                    }
                }
            }

            // Birds vs Ground
            for bird in &mut self.birds {
                if !bird.alive {
                    continue;
                }
                let pen = bird.y + bird.r - GROUND_Y;
                if pen > 0.0 {
                    bird.impacted = true;
                    if bird.kind == BirdKind::Black && bird.bomb_timer.is_none() && !bird.skill_used {
                        bird.bomb_timer = Some(0.85);
                    }
                    if bird.vy > 0.0 {
                        bird.vy = -bird.vy * 0.38;
                        bird.vx *= 0.78;
                        bird.omega = bird.vx / bird.r.max(1.0);
                    }
                    bird.y -= pen;
                }
            }

            // Birds vs Blocks
            for bi in 0..n_birds {
                if !self.birds[bi].alive {
                    continue;
                }
                for ki in 0..n_blocks {
                    if !self.blocks[ki].alive {
                        continue;
                    }
                    if let Some((nx, ny, pen, cx, cy)) = circle_obb(
                        self.birds[bi].x,
                        self.birds[bi].y,
                        self.birds[bi].r,
                        &self.blocks[ki],
                    ) {
                        self.birds[bi].impacted = true;
                        if self.birds[bi].kind == BirdKind::Black
                            && self.birds[bi].bomb_timer.is_none()
                            && !self.birds[bi].skill_used
                        {
                            self.birds[bi].bomb_timer = Some(0.85);
                        }
                        if !self.blocks[ki].mat.is_static() {
                            self.blocks[ki].sleeping = false;
                            self.blocks[ki].sleep_timer = 0.0;
                            wakes.push((self.blocks[ki].x, self.blocks[ki].y, self.blocks[ki].w));
                        }
                        let a_inv = self.birds[bi].inv_mass;
                        let b_inv = self.blocks[ki].inv_mass;
                        let b_ii = self.blocks[ki].inv_inertia;
                        let rvx = self.birds[bi].vx
                            - (self.blocks[ki].vx - self.blocks[ki].omega * (cy - self.blocks[ki].y));
                        let rvy = self.birds[bi].vy
                            - (self.blocks[ki].vy + self.blocks[ki].omega * (cx - self.blocks[ki].x));
                        let rel_vn = rvx * nx + rvy * ny;
                        if rel_vn < 0.0 {
                            let speed = -rel_vn;
                            if record_dmg && speed > 75.0 {
                                let counter = bird_vs_mat_mul(self.birds[bi].kind, self.blocks[ki].mat);
                                let boost = if self.birds[bi].boost_timer > 0.0 { 1.45 } else { 1.0 };
                                let dmg = (speed - 60.0) * 0.25 * self.birds[bi].mass * counter * boost;
                                self.blocks[ki].hp -= dmg;
                                if speed > 180.0 {
                                    self.camera_shake = self.camera_shake.max((speed / 180.0).min(8.0));
                                }
                            }
                            let was_pierced = self.blocks[ki].hp <= 0.0 && !self.blocks[ki].mat.is_static();
                            let rbx = cx - self.blocks[ki].x;
                            let rby = cy - self.blocks[ki].y;
                            let rb_cn = rbx * ny - rby * nx;
                            let denom = a_inv + b_inv + rb_cn * rb_cn * b_ii;
                            let j_imp = -(if was_pierced { 0.45 } else { 1.28 }) * rel_vn / denom.max(1e-5);
                            self.birds[bi].vx += nx * j_imp * a_inv * if was_pierced { 0.32 } else { 1.0 };
                            self.birds[bi].vy += ny * j_imp * a_inv * if was_pierced { 0.32 } else { 1.0 };
                            self.birds[bi].omega += (nx * 2.5) * (speed / 250.0);
                            self.blocks[ki].vx -= nx * j_imp * b_inv;
                            self.blocks[ki].vy -= ny * j_imp * b_inv;
                            self.blocks[ki].omega -= rb_cn * j_imp * b_ii;
                        }
                        if pen > 0.25 && self.blocks[ki].hp > 0.0 {
                            let corr = (pen - 0.25) * 0.45 / (a_inv + b_inv);
                            self.birds[bi].x += nx * corr * a_inv;
                            self.birds[bi].y += ny * corr * a_inv;
                            self.blocks[ki].x -= nx * corr * b_inv;
                            self.blocks[ki].y -= ny * corr * b_inv;
                        }
                    }
                }
            }

            // Birds vs Pigs
            for bi in 0..n_birds {
                if !self.birds[bi].alive {
                    continue;
                }
                for pi in 0..n_pigs {
                    if !self.pigs[pi].alive {
                        continue;
                    }
                    let dx = self.pigs[pi].x - self.birds[bi].x;
                    let dy = self.pigs[pi].y - self.birds[bi].y;
                    let dist = dx.hypot(dy);
                    let min_d = self.pigs[pi].r + self.birds[bi].r;
                    if dist < min_d && dist > 1e-4 {
                        self.birds[bi].impacted = true;
                        self.pigs[pi].sleeping = false;
                        let nx = dx / dist;
                        let ny = dy / dist;
                        let rvx = self.pigs[pi].vx - self.birds[bi].vx;
                        let rvy = self.pigs[pi].vy - self.birds[bi].vy;
                        let rel_vn = rvx * nx + rvy * ny;
                        if rel_vn < 0.0 {
                            let speed = -rel_vn;
                            if record_dmg && speed > 55.0 {
                                self.pigs[pi].hp -= (speed - 30.0) * 0.65 * self.birds[bi].mass;
                            }
                            let inv_sum = self.birds[bi].inv_mass + self.pigs[pi].inv_mass;
                            let j_imp = -1.25 * rel_vn / inv_sum;
                            self.birds[bi].vx -= nx * j_imp * self.birds[bi].inv_mass;
                            self.birds[bi].vy -= ny * j_imp * self.birds[bi].inv_mass;
                            self.pigs[pi].vx += nx * j_imp * self.pigs[pi].inv_mass;
                            self.pigs[pi].vy += ny * j_imp * self.pigs[pi].inv_mass;
                        }
                    }
                }
            }

            // Eggs vs Ground / Blocks / Pigs
            for egg in &mut self.eggs {
                if !egg.alive {
                    continue;
                }
                let mut hit = egg.y + egg.r >= GROUND_Y;
                if !hit {
                    for b in &self.blocks {
                        if b.alive && circle_obb(egg.x, egg.y, egg.r, b).is_some() {
                            hit = true;
                            break;
                        }
                    }
                }
                if !hit {
                    for p in &self.pigs {
                        if p.alive && (egg.x - p.x).hypot(egg.y - p.y) <= egg.r + p.r {
                            hit = true;
                            break;
                        }
                    }
                }
                if hit {
                    egg.alive = false;
                    explosions.push((egg.x, egg.y.min(GROUND_Y - 8.0), 185.0, 920.0, 220.0));
                }
            }

            // Boulders vs Ground, Blocks, Pigs & Birds
            let n_boulders = self.boulders.len();
            for oi in 0..n_boulders {
                if !self.boulders[oi].alive || self.boulders[oi].sleeping {
                    continue;
                }
                let pen_g = self.boulders[oi].y + self.boulders[oi].r - GROUND_Y;
                if pen_g > 0.0 {
                    if self.boulders[oi].vy > 180.0 {
                        self.camera_shake = self.camera_shake.max((self.boulders[oi].vy / 150.0).min(7.0));
                    }
                    if self.boulders[oi].vy > 0.0 {
                        self.boulders[oi].vy = -self.boulders[oi].vy * 0.22;
                        self.boulders[oi].vx *= 0.996;
                    }
                    self.boulders[oi].y -= pen_g;
                }
                for ki in 0..n_blocks {
                    if !self.blocks[ki].alive {
                        continue;
                    }
                    if let Some((nx, ny, pen, cx, cy)) = circle_obb(
                        self.boulders[oi].x,
                        self.boulders[oi].y,
                        self.boulders[oi].r,
                        &self.blocks[ki],
                    ) {
                        if !self.blocks[ki].mat.is_static() {
                            self.blocks[ki].sleeping = false;
                            self.blocks[ki].sleep_timer = 0.0;
                        }
                        let a_inv = self.boulders[oi].inv_mass;
                        let b_inv = self.blocks[ki].inv_mass;
                        let b_ii = self.blocks[ki].inv_inertia;
                        let rvx = self.boulders[oi].vx
                            - (self.blocks[ki].vx - self.blocks[ki].omega * (cy - self.blocks[ki].y));
                        let rvy = self.boulders[oi].vy
                            - (self.blocks[ki].vy + self.blocks[ki].omega * (cx - self.blocks[ki].x));
                        let rel_vn = rvx * nx + rvy * ny;
                        if rel_vn < 0.0 {
                            let speed = -rel_vn;
                            if record_dmg && speed > 55.0 && !self.blocks[ki].mat.is_static() {
                                self.blocks[ki].hp -= (speed - 45.0) * 0.48 * self.boulders[oi].mass;
                            }
                            let denom = a_inv + b_inv;
                            let j_imp = -1.10 * rel_vn / denom.max(1e-5);
                            self.boulders[oi].vx += nx * j_imp * a_inv;
                            self.boulders[oi].vy += ny * j_imp * a_inv;
                            self.blocks[ki].vx -= nx * j_imp * b_inv;
                            self.blocks[ki].vy -= ny * j_imp * b_inv;
                            let rbx = cx - self.blocks[ki].x;
                            let rby = cy - self.blocks[ki].y;
                            self.blocks[ki].omega -= (rbx * ny - rby * nx) * j_imp * b_ii;
                        }
                        if pen > 0.25 && self.blocks[ki].hp > 0.0 {
                            let corr = (pen - 0.25) * 0.42 / (a_inv + b_inv);
                            self.boulders[oi].x += nx * corr * a_inv;
                            self.boulders[oi].y += ny * corr * a_inv;
                            self.blocks[ki].x -= nx * corr * b_inv;
                            self.blocks[ki].y -= ny * corr * b_inv;
                        }
                    }
                }
                for pi in 0..n_pigs {
                    if !self.pigs[pi].alive {
                        continue;
                    }
                    let dx = self.pigs[pi].x - self.boulders[oi].x;
                    let dy = self.pigs[pi].y - self.boulders[oi].y;
                    let dist = dx.hypot(dy);
                    let min_d = self.pigs[pi].r + self.boulders[oi].r;
                    if dist < min_d && dist > 1e-4 {
                        self.pigs[pi].sleeping = false;
                        let nx = dx / dist;
                        let ny = dy / dist;
                        let rvx = self.pigs[pi].vx - self.boulders[oi].vx;
                        let rvy = self.pigs[pi].vy - self.boulders[oi].vy;
                        let rel_vn = rvx * nx + rvy * ny;
                        if rel_vn < 0.0 && record_dmg && -rel_vn > 40.0 {
                            self.pigs[pi].hp -= (-rel_vn - 30.0) * 0.85 * self.boulders[oi].mass;
                        }
                        let inv_sum = self.boulders[oi].inv_mass + self.pigs[pi].inv_mass;
                        if rel_vn < 0.0 {
                            let j_imp = -1.18 * rel_vn / inv_sum;
                            self.boulders[oi].vx -= nx * j_imp * self.boulders[oi].inv_mass;
                            self.boulders[oi].vy -= ny * j_imp * self.boulders[oi].inv_mass;
                            self.pigs[pi].vx += nx * j_imp * self.pigs[pi].inv_mass;
                            self.pigs[pi].vy += ny * j_imp * self.pigs[pi].inv_mass;
                        }
                    }
                }
            }
            for bi in 0..n_birds {
                if !self.birds[bi].alive {
                    continue;
                }
                for oi in 0..self.boulders.len() {
                    if !self.boulders[oi].alive {
                        continue;
                    }
                    let dx = self.boulders[oi].x - self.birds[bi].x;
                    let dy = self.boulders[oi].y - self.birds[bi].y;
                    let dist = dx.hypot(dy);
                    let min_d = self.boulders[oi].r + self.birds[bi].r;
                    if dist < min_d && dist > 1e-4 {
                        self.birds[bi].impacted = true;
                        self.boulders[oi].sleeping = false;
                        self.boulders[oi].sleep_timer = 0.0;
                        let nx = dx / dist;
                        let ny = dy / dist;
                        let rvx = self.boulders[oi].vx - self.birds[bi].vx;
                        let rvy = self.boulders[oi].vy - self.birds[bi].vy;
                        let rel_vn = rvx * nx + rvy * ny;
                        if rel_vn < 0.0 {
                            let inv_sum = self.birds[bi].inv_mass + self.boulders[oi].inv_mass;
                            let j_imp = -1.25 * rel_vn / inv_sum;
                            self.birds[bi].vx -= nx * j_imp * self.birds[bi].inv_mass;
                            self.birds[bi].vy -= ny * j_imp * self.birds[bi].inv_mass;
                            self.boulders[oi].vx += nx * j_imp * self.boulders[oi].inv_mass;
                            self.boulders[oi].vy += ny * j_imp * self.boulders[oi].inv_mass;
                        }
                    }
                }
            }
        }

        // 4. Collect destroyed blocks/pigs and sleep slow bodies
        for b in &mut self.blocks {
            if !b.alive || b.mat.is_static() {
                continue;
            }
            if b.hp <= 0.0 {
                b.alive = false;
                wakes.push((b.x, b.y, b.w));
                if b.mat == BlockMat::Tnt {
                    explosions.push((b.x, b.y, 190.0, 920.0, 220.0));
                }
                dead_blocks.push((b.x, b.y, b.mat, b.crack_seed));
                if self.outcome == AbOutcome::Playing {
                    self.score += b.mat.score_value();
                }
            } else if !b.sleeping {
                if b.vx.hypot(b.vy) < 16.0 && b.omega.abs() < 0.25 {
                    b.sleep_timer += dt;
                    if b.sleep_timer > 0.6 {
                        b.sleeping = true;
                        b.vx = 0.0;
                        b.vy = 0.0;
                        b.omega = 0.0;
                    }
                } else {
                    b.sleep_timer = 0.0;
                }
            }
        }

        for p in &mut self.pigs {
            if !p.alive {
                continue;
            }
            if p.hp <= 0.0 {
                p.alive = false;
                let v = p.kind.score_value();
                if self.outcome == AbOutcome::Playing {
                    self.score += v;
                }
                dead_pigs.push((p.x, p.y, p.r, v));
            } else if !p.sleeping {
                if p.vx.hypot(p.vy) < 18.0 {
                    p.sleep_timer += dt;
                    if p.sleep_timer > 0.55 {
                        p.sleeping = true;
                        p.vx = 0.0;
                        p.vy = 0.0;
                        p.omega = 0.0;
                    }
                } else {
                    p.sleep_timer = 0.0;
                }
            }
        }

        for (wx, wy, ww) in wakes {
            self.wake_above(wx, wy, ww);
        }
        for (bx, by, mat, seed) in dead_blocks {
            let col = block_particle_color(mat);
            let mut r = seed ^ 0x5A5A_1234;
            for _ in 0..9 {
                r = r.wrapping_mul(1664525).wrapping_add(1013904223);
                let a = (r as f32 / u32::MAX as f32) * PI * 2.0;
                r = r.wrapping_mul(1664525).wrapping_add(1013904223);
                let spd = 60.0 + (r as f32 / u32::MAX as f32) * 210.0;
                self.particles.push(Particle {
                    x: bx,
                    y: by,
                    vx: a.cos() * spd,
                    vy: a.sin() * spd - 60.0,
                    size: 5.5 + (r % 6) as f32,
                    rot: a,
                    vrot: (a - PI) * 2.8,
                    life: 0.62,
                    max_life: 0.62,
                    color: col,
                    kind: ParticleKind::Debris,
                });
            }
        }
        for (px, py, pr, val) in dead_pigs {
            self.popups.push(FloatPopup {
                x: px,
                y: py - 14.0,
                vy: -65.0,
                life: 0.95,
                max_life: 0.95,
                value: val,
                color: [101, 201, 53],
            });
            self.particles.push(Particle {
                x: px,
                y: py,
                vx: 0.0,
                vy: -18.0,
                size: pr * 1.25,
                rot: 0.0,
                vrot: 0.0,
                life: 0.36,
                max_life: 0.36,
                color: [220, 252, 210, 235],
                kind: ParticleKind::Smoke,
            });
            self.spawn_burst(px, py, 8, [130, 235, 85, 235], ParticleKind::Feather, 175.0);
        }
        for (ex, ey, rad, imp, dmg) in explosions {
            self.trigger_explosion(ex, ey, rad, imp, dmg);
        }
    }
}

fn bird_vs_mat_mul(bird: BirdKind, mat: BlockMat) -> f32 {
    match (bird, mat) {
        (BirdKind::Blue, BlockMat::Glass) => 3.2,
        (BirdKind::Yellow, BlockMat::Wood) => 2.6,
        (BirdKind::Black, BlockMat::Stone) => 2.8,
        (BirdKind::Red, BlockMat::Wood) => 1.25,
        (BirdKind::Red, BlockMat::Glass) => 1.45,
        (_, BlockMat::Tnt) => 3.0,
        _ => 1.0,
    }
}

fn block_particle_color(mat: BlockMat) -> [u8; 4] {
    match mat {
        BlockMat::Wood => [200, 125, 50, 255],
        BlockMat::Glass => [125, 226, 255, 220],
        BlockMat::Stone => [148, 163, 184, 255],
        BlockMat::Tnt => [220, 38, 38, 255],
        BlockMat::Foundation | BlockMat::FloatingLedge => [100, 116, 139, 255],
    }
}

fn obb_axes(angle: f32) -> ((f32, f32), (f32, f32)) {
    let (s, c) = angle.sin_cos();
    ((c, s), (-s, c))
}

fn obb_corners(b: &BlockBody) -> [(f32, f32); 4] {
    let ((ux, uy), (vx, vy)) = obb_axes(b.angle);
    let hw = b.w * 0.5;
    let hh = b.h * 0.5;
    [
        (b.x - ux * hw - vx * hh, b.y - uy * hw - vy * hh),
        (b.x + ux * hw - vx * hh, b.y + uy * hw - vy * hh),
        (b.x + ux * hw + vx * hh, b.y + uy * hw + vy * hh),
        (b.x - ux * hw + vx * hh, b.y - uy * hw + vy * hh),
    ]
}

fn project_corners(corners: &[(f32, f32); 4], ax: f32, ay: f32) -> (f32, f32) {
    let mut min_v = corners[0].0 * ax + corners[0].1 * ay;
    let mut max_v = min_v;
    for &(x, y) in &corners[1..] {
        let p = x * ax + y * ay;
        if p < min_v {
            min_v = p;
        }
        if p > max_v {
            max_v = p;
        }
    }
    (min_v, max_v)
}

/// 2D SAT between two OBBs. Returns (nx, ny pointing A->B, penetration, contact_x, contact_y).
fn sat_obb_obb(a: &BlockBody, b: &BlockBody) -> Option<(f32, f32, f32, f32, f32)> {
    let ca = obb_corners(a);
    let cb = obb_corners(b);
    let (ax1, ax2) = obb_axes(a.angle);
    let (bx1, bx2) = obb_axes(b.angle);
    let axes = [ax1, ax2, bx1, bx2];

    let mut min_pen = f32::MAX;
    let mut best_nx = 0.0;
    let mut best_ny = 0.0;
    let dx = b.x - a.x;
    let dy = b.y - a.y;

    for (ax, ay) in axes {
        let (amin, amax) = project_corners(&ca, ax, ay);
        let (bmin, bmax) = project_corners(&cb, ax, ay);
        let overlap = amax.min(bmax) - amin.max(bmin);
        if overlap <= 0.0 {
            return None;
        }
        if overlap < min_pen {
            min_pen = overlap;
            if dx * ax + dy * ay >= 0.0 {
                best_nx = ax;
                best_ny = ay;
            } else {
                best_nx = -ax;
                best_ny = -ay;
            }
        }
    }

    // Approximate contact point as average of deepest vertex of B into A & A into B
    let mut best_b = cb[0];
    let mut best_bd = cb[0].0 * best_nx + cb[0].1 * best_ny;
    for &c in &cb[1..] {
        let d = c.0 * best_nx + c.1 * best_ny;
        if d < best_bd {
            best_bd = d;
            best_b = c;
        }
    }
    let mut best_a = ca[0];
    let mut best_ad = ca[0].0 * best_nx + ca[0].1 * best_ny;
    for &c in &ca[1..] {
        let d = c.0 * best_nx + c.1 * best_ny;
        if d > best_ad {
            best_ad = d;
            best_a = c;
        }
    }
    let cx = (best_a.0 + best_b.0) * 0.5;
    let cy = (best_a.1 + best_b.1) * 0.5;
    Some((best_nx, best_ny, min_pen, cx, cy))
}

/// Circle vs OBB. Returns (nx, ny pointing B->Circle, penetration, contact_x, contact_y).
fn circle_obb(cx: f32, cy: f32, r: f32, b: &BlockBody) -> Option<(f32, f32, f32, f32, f32)> {
    let (s, c) = b.angle.sin_cos();
    let dx = cx - b.x;
    let dy = cy - b.y;
    let lx = dx * c + dy * s;
    let ly = -dx * s + dy * c;
    let hw = b.w * 0.5;
    let hh = b.h * 0.5;
    let qx = lx.clamp(-hw, hw);
    let qy = ly.clamp(-hh, hh);
    let dlx = lx - qx;
    let dly = ly - qy;
    let dist2 = dlx * dlx + dly * dly;
    if dist2 >= r * r {
        return None;
    }
    let (nlx, nly, pen) = if dist2 > 1e-6 {
        let dist = dist2.sqrt();
        (dlx / dist, dly / dist, r - dist)
    } else {
        let pen_x = hw - lx.abs();
        let pen_y = hh - ly.abs();
        if pen_x < pen_y {
            (if lx >= 0.0 { 1.0 } else { -1.0 }, 0.0, r + pen_x)
        } else {
            (0.0, if ly >= 0.0 { 1.0 } else { -1.0 }, r + pen_y)
        }
    };
    let nx = nlx * c - nly * s;
    let ny = nlx * s + nly * c;
    let wx = b.x + qx * c - qy * s;
    let wy = b.y + qx * s + qy * c;
    Some((nx, ny, pen, wx, wy))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_sixty_levels_stable_at_rest() {
        for idx in 0..TOTAL_LEVELS {
            let mut g = AngryBirdsGame::new(AbSave::default());
            g.load_level(idx, true);
            let init_blocks = g.blocks.len();
            let init_pigs = g.pigs.len();
            for _ in 0..150 {
                g.tick(1.0 / 60.0);
            }
            assert_eq!(
                g.blocks.iter().filter(|b| b.alive).count(),
                init_blocks,
                "level {} blocks collapsed at rest",
                idx + 1
            );
            assert_eq!(
                g.pigs.iter().filter(|p| p.alive).count(),
                init_pigs,
                "level {} pigs died at rest",
                idx + 1
            );
            for p in &g.pigs {
                assert!((p.y - p.spawn_y).abs() < 4.0, "level {} pig drifted", idx + 1);
            }
            for bo in &g.boulders {
                assert!((bo.y - bo.spawn_y).abs() < 4.0, "level {} boulder drifted", idx + 1);
            }
        }
    }

    #[test]
    fn boulder_rolls_and_damages_when_chock_broken() {
        for idx in [12usize, 59usize] {
            let mut g = AngryBirdsGame::new(AbSave::default());
            g.load_level(idx, true);
            assert!(!g.boulders.is_empty(), "expected boulder on level {}", idx + 1);
            let bo_x = g.boulders[0].x;
            let bo_y = g.boulders[0].y;
            let chock_idx = g
                .blocks
                .iter()
                .position(|b| !b.mat.is_static() && (b.x - bo_x).abs() < 90.0 && (b.y - bo_y).abs() < 50.0)
                .expect("expected chock near boulder");
            g.blocks[chock_idx].hp = 0.0;
            for _ in 0..150 {
                g.tick(1.0 / 60.0);
            }
            assert!(
                g.boulders[0].x > bo_x + 25.0 || g.boulders[0].y > bo_y + 25.0,
                "expected boulder on level {} to roll/fall after chock broke",
                idx + 1
            );
        }
    }

    #[test]
    fn save_backwards_compatible_with_6_level_json() {
        let legacy = r#"{"selected_level":3,"stars":[3,3,2,2,0,0],"best_scores":[28400,34200,29800,32000,0,0],"selected_chapter":0}"#;
        let save: AbSave = serde_json::from_str(legacy).expect("legacy save should deserialize");
        let g = AngryBirdsGame::new(save);
        assert_eq!(g.save.stars.len(), TOTAL_LEVELS);
        assert_eq!(g.save.best_scores.len(), TOTAL_LEVELS);
        assert_eq!(g.save.stars[0], 3);
        assert_eq!(g.save.best_scores[3], 32000);
        assert_eq!(g.save.selected_level, 3);
    }

    #[test]
    fn slingshot_launch_hits_and_damages_level_1() {
        let mut g = AngryBirdsGame::new(AbSave::default());
        g.load_level(0, true);
        // Compute exact pull to hit Pig 1 at (1154, 579)
        let dx = 1154.0 - SLING_X;
        let dy = 579.0 - SLING_Y;
        let t = 1.0_f32;
        let vx = dx / t;
        let vy = (dy - 0.5 * GRAVITY * t * t) / t;
        g.set_pull(-vx / LAUNCH_SPEED_SCALE, -vy / LAUNCH_SPEED_SCALE);
        assert!(g.release_launch());
        for _ in 0..180 {
            g.tick(1.0 / 60.0);
        }
        assert!(g.score > 0 || g.blocks.iter().any(|b| b.hp < b.max_hp), "expected hit damage on level 1");
    }

    #[test]
    fn all_five_bird_skills_work() {
        // Red shockwave
        let mut g = AngryBirdsGame::new(AbSave::default());
        g.load_level(0, true);
        g.active_bird = Some(BirdKind::Red);
        g.set_pull(-70.0, 40.0);
        g.release_launch();
        g.tick(0.1);
        assert!(g.trigger_skill());
        assert!(!g.shockwaves.is_empty());

        // Blue splits into 3
        g.load_level(1, true);
        g.active_bird = Some(BirdKind::Blue);
        g.set_pull(-70.0, 40.0);
        g.release_launch();
        g.tick(0.1);
        assert!(g.trigger_skill());
        assert_eq!(g.birds.len(), 3);

        // Yellow boosts speed
        g.load_level(0, true);
        g.active_bird = Some(BirdKind::Yellow);
        g.set_pull(-60.0, 30.0);
        g.release_launch();
        let before = g.birds[0].vx.hypot(g.birds[0].vy);
        assert!(g.trigger_skill());
        let after = g.birds[0].vx.hypot(g.birds[0].vy);
        assert!(after > before * 1.5);

        // Black detonates
        g.load_level(2, true);
        g.active_bird = Some(BirdKind::Black);
        g.set_pull(-70.0, 40.0);
        g.release_launch();
        assert!(g.trigger_skill());
        assert!(!g.birds[0].alive);
        assert!(!g.shockwaves.is_empty());

        // White drops egg & recoils up
        g.load_level(3, true);
        g.active_bird = Some(BirdKind::White);
        g.set_pull(-70.0, 40.0);
        g.release_launch();
        assert!(g.trigger_skill());
        assert_eq!(g.eggs.len(), 1);
        assert!(g.birds[0].vy < -400.0);
    }

    #[test]
    fn tnt_explosion_damages_neighbors_and_wins() {
        let mut g = AngryBirdsGame::new(AbSave::default());
        g.load_level(2, true);
        let tnt_pos = g
            .blocks
            .iter()
            .find(|b| b.mat == BlockMat::Tnt)
            .map(|b| (b.x, b.y))
            .unwrap();
        g.trigger_explosion(tnt_pos.0, tnt_pos.1, 210.0, 950.0, 240.0);
        for _ in 0..120 {
            g.tick(1.0 / 60.0);
        }
        assert!(g.score >= 5000, "expected TNT blast to score heavily, got {}", g.score);
        assert!(g.alive_pigs() < 2);
    }
}
