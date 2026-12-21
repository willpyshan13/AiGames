//! Pure deterministic simulation & level data for 「磁力方块 3D 玩具工坊」.
//! Powers four unified 3D magnetic-cube modes:
//! - `Bridge`    (`GameMode::CloudBridge`): 3D 磁力云桥（12 关）
//! - `Island`    (`GameMode::Island`):      3D 磁力极性岛 N/S 吸斥解谜（12 关）
//! - `Blueprint` (`GameMode::CrystalGarden`): 3D 分层亚克力全息照图拼搭（12 款模型）
//! - `Sandbox`   (`GameMode::FreeBuild`):   3D 16×16×12 自由磁吸沙盒（4 套模板）

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

pub const ZOOM_MIN: f32 = 7.5;
pub const ZOOM_MAX: f32 = 26.0;
pub const BRIDGE_LEVEL_COUNT: usize = 12;
pub const ISLAND_LEVEL_COUNT: usize = 12;
pub const BLUEPRINT_MODEL_COUNT: usize = 12;
pub const SANDBOX_TEMPLATE_COUNT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MagCubeMode {
    Bridge,
    Island,
    Blueprint,
    Sandbox,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Pole {
    North,
    South,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MagMat {
    Grass,
    Dirt,
    Stone,
    StoneBrick,
    Plank,
    OakLog,
    Brick,
    Cream,
    AwningRed,
    AwningWhite,
    RoofBerry,
    Glass,
    Lamp,
    Water,
    Sakura,
    Leaf,
    Diamond,
    MagnetN,
    MagnetS,
    MagnetIron,
    Rail,
    SwitchOff,
    SwitchOn,
    Gold,
    Tnt,
}

impl MagMat {
    pub const ALL: [Self; 25] = [
        Self::Grass,
        Self::Dirt,
        Self::Stone,
        Self::StoneBrick,
        Self::Plank,
        Self::OakLog,
        Self::Brick,
        Self::Cream,
        Self::AwningRed,
        Self::AwningWhite,
        Self::RoofBerry,
        Self::Glass,
        Self::Lamp,
        Self::Water,
        Self::Sakura,
        Self::Leaf,
        Self::Diamond,
        Self::MagnetN,
        Self::MagnetS,
        Self::MagnetIron,
        Self::Rail,
        Self::SwitchOff,
        Self::SwitchOn,
        Self::Gold,
        Self::Tnt,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Grass => "草地",
            Self::Dirt => "泥土",
            Self::Stone => "石头",
            Self::StoneBrick => "抗风石",
            Self::Plank => "木板",
            Self::OakLog => "原木",
            Self::Brick => "红砖",
            Self::Cream => "奶油墙",
            Self::AwningRed => "红雨棚",
            Self::AwningWhite => "白雨棚",
            Self::RoofBerry => "莓果瓦",
            Self::Glass => "透玻璃",
            Self::Lamp => "发光灯",
            Self::Water => "流水",
            Self::Sakura => "樱花",
            Self::Leaf => "树叶",
            Self::Diamond => "钻石矿",
            Self::MagnetN => "N极红磁",
            Self::MagnetS => "S极蓝磁",
            Self::MagnetIron => "导磁铁",
            Self::Rail => "磁轨",
            Self::SwitchOff => "开关",
            Self::SwitchOn => "已触发",
            Self::Gold => "金块",
            Self::Tnt => "TNT块",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::StoneBrick => "石砖",
            Self::MagnetN => "N磁核",
            Self::MagnetS => "S磁核",
            Self::MagnetIron => "铁块",
            Self::AwningRed => "红棚",
            Self::AwningWhite => "白棚",
            Self::RoofBerry => "屋瓦",
            Self::Cream => "奶油",
            Self::SwitchOff => "开关",
            Self::SwitchOn => "激活",
            other => other.label(),
        }
    }

    pub fn is_translucent(self) -> bool {
        matches!(self, Self::Glass | Self::Water)
    }

    pub fn is_emissive(self) -> bool {
        matches!(self, Self::Lamp | Self::SwitchOn)
    }

    pub fn has_studs(self) -> bool {
        matches!(
            self,
            Self::Plank
                | Self::StoneBrick
                | Self::Cream
                | Self::RoofBerry
                | Self::Gold
                | Self::MagnetIron
                | Self::AwningRed
                | Self::AwningWhite
        )
    }

    pub fn pole(self) -> Option<Pole> {
        match self {
            Self::MagnetN => Some(Pole::North),
            Self::MagnetS => Some(Pole::South),
            _ => None,
        }
    }

    pub fn is_magnetic(self) -> bool {
        matches!(self, Self::MagnetN | Self::MagnetS | Self::MagnetIron)
    }

    pub fn swatch_rgb(self) -> [f32; 3] {
        match self {
            Self::Grass => [0.46, 0.81, 0.30],
            Self::Dirt => [0.62, 0.42, 0.27],
            Self::Stone => [0.69, 0.73, 0.78],
            Self::StoneBrick => [0.72, 0.76, 0.81],
            Self::Plank => [0.87, 0.65, 0.38],
            Self::OakLog => [0.56, 0.38, 0.23],
            Self::Brick => [0.84, 0.41, 0.31],
            Self::Cream => [0.97, 0.93, 0.83],
            Self::AwningRed => [0.93, 0.34, 0.34],
            Self::AwningWhite => [0.98, 0.96, 0.93],
            Self::RoofBerry => [0.84, 0.38, 0.46],
            Self::Glass => [0.60, 0.89, 1.00],
            Self::Lamp => [1.00, 0.92, 0.56],
            Self::Water => [0.30, 0.77, 0.96],
            Self::Sakura => [1.00, 0.71, 0.81],
            Self::Leaf => [0.36, 0.76, 0.35],
            Self::Diamond => [0.33, 0.92, 0.96],
            Self::MagnetN => [0.95, 0.30, 0.31],
            Self::MagnetS => [0.22, 0.56, 0.96],
            Self::MagnetIron => [0.81, 0.85, 0.91],
            Self::Rail => [0.44, 0.49, 0.57],
            Self::SwitchOff => [0.96, 0.75, 0.26],
            Self::SwitchOn => [0.32, 0.91, 0.66],
            Self::Gold => [1.00, 0.85, 0.28],
            Self::Tnt => [0.91, 0.28, 0.26],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkyMood {
    Day,
    Sunset,
    Night,
}

impl SkyMood {
    pub fn label(self) -> &'static str {
        match self {
            Self::Day => "晴空白昼",
            Self::Sunset => "晚霞黄昏",
            Self::Night => "星夜点灯",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SandboxTab {
    Terrain,
    Build,
    Fun,
}

impl SandboxTab {
    pub fn label(self) -> &'static str {
        match self {
            Self::Terrain => "地形",
            Self::Build => "建筑",
            Self::Fun => "趣味",
        }
    }

    pub fn palette(self) -> [MagMat; 8] {
        match self {
            Self::Terrain => [
                MagMat::Grass,
                MagMat::Dirt,
                MagMat::Stone,
                MagMat::Water,
                MagMat::OakLog,
                MagMat::Leaf,
                MagMat::Sakura,
                MagMat::Diamond,
            ],
            Self::Build => [
                MagMat::Plank,
                MagMat::Brick,
                MagMat::StoneBrick,
                MagMat::Cream,
                MagMat::RoofBerry,
                MagMat::Glass,
                MagMat::Lamp,
                MagMat::Gold,
            ],
            Self::Fun => [
                MagMat::MagnetN,
                MagMat::MagnetS,
                MagMat::MagnetIron,
                MagMat::Tnt,
                MagMat::AwningRed,
                MagMat::AwningWhite,
                MagMat::Lamp,
                MagMat::Diamond,
            ],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VoxelBlock {
    pub pos: [i32; 3],
    pub mat: MagMat,
    pub fixed: bool,
    #[serde(skip)]
    pub anim_from: [f32; 3],
    #[serde(skip, default = "one_f32")]
    pub anim_t: f32,
    #[serde(skip)]
    pub offset: [f32; 3],
    #[serde(skip)]
    pub vel: [f32; 3],
}

fn one_f32() -> f32 {
    1.0
}

impl VoxelBlock {
    pub fn solid(pos: [i32; 3], mat: MagMat, fixed: bool) -> Self {
        Self {
            pos,
            mat,
            fixed,
            anim_from: [pos[0] as f32, pos[1] as f32, pos[2] as f32],
            anim_t: 1.0,
            offset: [0.0, 0.0, 0.0],
            vel: [0.0, 0.0, 0.0],
        }
    }

    pub fn fly_in(pos: [i32; 3], mat: MagMat, fixed: bool, from: [f32; 3]) -> Self {
        Self {
            pos,
            mat,
            fixed,
            anim_from: from,
            anim_t: 0.0,
            offset: [0.0, 0.0, 0.0],
            vel: [0.0, 0.0, 0.0],
        }
    }

    pub fn world_pos(&self) -> [f32; 3] {
        let ease = 1.0 - (1.0 - self.anim_t.clamp(0.0, 1.0)).powi(3);
        [
            self.anim_from[0] + (self.pos[0] as f32 - self.anim_from[0]) * ease + self.offset[0],
            self.anim_from[1] + (self.pos[1] as f32 - self.anim_from[1]) * ease + self.offset[1],
            self.anim_from[2] + (self.pos[2] as f32 - self.anim_from[2]) * ease + self.offset[2],
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GhostSlot {
    pub pos: [i32; 3],
    pub expected: Option<MagMat>,
    pub color: [f32; 3],
    pub layer: i32,
    pub wind_zone: bool,
}

#[derive(Clone, Debug)]
pub struct MagArcVfx {
    pub from: [f32; 3],
    pub to: [f32; 3],
    pub color: [f32; 3],
    pub ttl: f32,
    pub max_ttl: f32,
}

#[derive(Clone, Debug)]
pub struct MagRingVfx {
    pub pos: [f32; 3],
    pub color: [f32; 3],
    pub ttl: f32,
    pub max_ttl: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MagSound {
    Snap,
    Remove,
    PulseAttract,
    PulseRepel,
    Explode,
    Reassemble,
    Win,
    Fail,
}

#[derive(Clone, Debug)]
pub struct RobotActor {
    pub start: [i32; 3],
    pub pos: [f32; 3],
    pub facing_yaw: f32,
    pub path: Vec<[i32; 3]>,
    pub step_idx: usize,
    pub step_t: f32,
    pub running: bool,
    pub reached: bool,
}

impl Default for RobotActor {
    fn default() -> Self {
        Self {
            start: [0, 1, 0],
            pos: [0.0, 1.0, 0.0],
            facing_yaw: 0.0,
            path: Vec::new(),
            step_idx: 0,
            step_t: 0.0,
            running: false,
            reached: false,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MagCubeProgress {
    pub bridge_stars: [u8; BRIDGE_LEVEL_COUNT],
    pub bridge_unlocked: usize,
    pub island_stars: [u8; ISLAND_LEVEL_COUNT],
    pub island_unlocked: usize,
    pub blueprint_done: [bool; BLUEPRINT_MODEL_COUNT],
}

#[derive(Clone, Debug)]
pub struct BridgeSpec {
    pub title: &'static str,
    pub cubes: Vec<([i32; 3], MagMat)>,
    pub gaps: Vec<([i32; 3], bool)>, // (pos, wind_zone)
    pub robot: [i32; 3],
    pub goal: [i32; 3],
    pub crystal: Option<[i32; 3]>,
    pub plank_qty: usize,
    pub stone_qty: usize,
    pub magnet_qty: usize,
}

#[derive(Clone, Debug)]
pub struct IslandSpec {
    pub title: &'static str,
    pub base: Vec<([i32; 3], MagMat)>,
    pub pieces: Vec<([i32; 3], MagMat, bool)>, // (pos, mat, fixed)
    pub gap_slots: Vec<[i32; 3]>,
    pub switches: Vec<[i32; 3]>,
    pub robot: [i32; 3],
    pub goal: [i32; 3],
    pub n_qty: usize,
    pub s_qty: usize,
    pub iron_qty: usize,
    pub pulse_budget: usize,
}

#[derive(Clone, Debug)]
pub struct BlueprintSpec {
    pub title: &'static str,
    pub base_radius: i32,
    pub has_cat: bool,
    pub blocks: Vec<([i32; 3], MagMat, i32)>, // (pos, mat, layer 1..=5)
}

#[derive(Clone, Debug)]
pub struct MagCubeState {
    pub mode: MagCubeMode,
    pub bridge_level: usize,
    pub island_level: usize,
    pub blueprint_model: usize,
    pub sandbox_template: usize,

    pub yaw: f32,
    pub pitch: f32,
    pub zoom: f32,
    pub target_yaw: f32,
    pub target_pitch: f32,
    pub target_zoom: f32,
    pub focus: [f32; 3],

    pub blocks: BTreeMap<[i32; 3], VoxelBlock>,
    pub ghosts: Vec<GhostSlot>,
    pub undo: Vec<BTreeMap<[i32; 3], VoxelBlock>>,

    pub selected_mat: MagMat,
    pub remove_mode: bool,
    pub flip_mode: bool,
    pub sandbox_tab: SandboxTab,
    pub sky_mood: SkyMood,
    pub exploded: bool,
    pub auto_demo: bool,
    pub auto_demo_timer: f32,

    pub active_layer: Option<i32>,
    pub max_layer: i32,
    pub blueprint_total: usize,
    pub blueprint_combo: usize,
    pub has_cat: bool,

    pub inv_plank: usize,
    pub inv_stone: usize,
    pub inv_magnet_n: usize,
    pub inv_magnet_s: usize,
    pub inv_iron: usize,
    pub pulses_left: usize,
    pub pulse_budget: usize,

    pub goal: Option<[i32; 3]>,
    pub crystal: Option<[i32; 3]>,
    pub crystal_collected: bool,
    pub wind_zones: Vec<[i32; 3]>,
    pub switch_pads: Vec<[i32; 3]>,
    pub robot: RobotActor,
    pub show_robot: bool,

    pub arcs: Vec<MagArcVfx>,
    pub rings: Vec<MagRingVfx>,
    pub sounds: Vec<MagSound>,

    pub hover_pos: Option<[i32; 3]>,
    pub hover_normal: Option<[i32; 3]>,
    pub won: bool,
    pub earned_stars: u8,
    pub toast: String,
    pub toast_timer: f32,
    pub clock: f32,
    pub scene_dirty: bool,
    pub ui_dirty: bool,
    pub progress: MagCubeProgress,
}

impl Default for MagCubeState {
    fn default() -> Self {
        let mut s = Self {
            mode: MagCubeMode::Bridge,
            bridge_level: 0,
            island_level: 0,
            blueprint_model: 0,
            sandbox_template: 0,
            yaw: 0.60,
            pitch: 0.50,
            zoom: 13.8,
            target_yaw: 0.60,
            target_pitch: 0.50,
            target_zoom: 13.8,
            focus: [0.0, 0.5, 0.0],
            blocks: BTreeMap::new(),
            ghosts: Vec::new(),
            undo: Vec::new(),
            selected_mat: MagMat::Plank,
            remove_mode: false,
            flip_mode: false,
            sandbox_tab: SandboxTab::Build,
            sky_mood: SkyMood::Sunset,
            exploded: false,
            auto_demo: false,
            auto_demo_timer: 0.0,
            active_layer: None,
            max_layer: 5,
            blueprint_total: 0,
            blueprint_combo: 0,
            has_cat: false,
            inv_plank: 0,
            inv_stone: 0,
            inv_magnet_n: 0,
            inv_magnet_s: 0,
            inv_iron: 0,
            pulses_left: 3,
            pulse_budget: 3,
            goal: None,
            crystal: None,
            crystal_collected: false,
            wind_zones: Vec::new(),
            switch_pads: Vec::new(),
            robot: RobotActor::default(),
            show_robot: false,
            arcs: Vec::new(),
            rings: Vec::new(),
            sounds: Vec::new(),
            hover_pos: None,
            hover_normal: None,
            won: false,
            earned_stars: 0,
            toast: String::new(),
            toast_timer: 0.0,
            clock: 0.0,
            scene_dirty: true,
            ui_dirty: true,
            progress: MagCubeProgress::default(),
        };
        s.load_bridge_level(0);
        s
    }
}

impl MagCubeState {
    pub fn drain_sounds(&mut self) -> Vec<MagSound> {
        std::mem::take(&mut self.sounds)
    }

    pub fn set_toast(&mut self, msg: impl Into<String>, secs: f32) {
        self.toast = msg.into();
        self.toast_timer = secs;
        self.ui_dirty = true;
    }

    pub fn zoom_in(&mut self) {
        self.target_zoom = (self.target_zoom * 0.84).clamp(ZOOM_MIN, ZOOM_MAX);
        self.ui_dirty = true;
    }

    pub fn zoom_out(&mut self) {
        self.target_zoom = (self.target_zoom * 1.18).clamp(ZOOM_MIN, ZOOM_MAX);
        self.ui_dirty = true;
    }

    pub fn apply_zoom_delta(&mut self, factor: f32) {
        self.target_zoom = (self.target_zoom * factor).clamp(ZOOM_MIN, ZOOM_MAX);
    }

    pub fn reset_camera(&mut self) {
        let (yaw, pitch, zoom, focus) = match self.mode {
            MagCubeMode::Bridge => (0.58, 0.49, 18.2, [0.3, 0.45, 0.3]),
            MagCubeMode::Island => (0.62, 0.52, 16.0, [0.0, 0.45, 0.0]),
            MagCubeMode::Blueprint => (0.66, 0.46, 16.4, [0.0, 1.55, 0.1]),
            MagCubeMode::Sandbox => (0.62, 0.48, 22.0, [0.0, 1.25, 0.1]),
        };
        self.target_yaw = yaw;
        self.target_pitch = pitch;
        self.target_zoom = zoom;
        self.focus = focus;
        self.ui_dirty = true;
    }

    pub fn enter_mode(&mut self, mode: MagCubeMode) {
        self.mode = mode;
        self.exploded = false;
        self.auto_demo = false;
        self.remove_mode = false;
        self.flip_mode = false;
        self.arcs.clear();
        self.rings.clear();
        self.hover_pos = None;
        self.hover_normal = None;
        match mode {
            MagCubeMode::Bridge => self.load_bridge_level(self.bridge_level),
            MagCubeMode::Island => self.load_island_level(self.island_level),
            MagCubeMode::Blueprint => self.load_blueprint_model(self.blueprint_model),
            MagCubeMode::Sandbox => self.load_sandbox_template(self.sandbox_template),
        }
        self.reset_camera();
        self.yaw = self.target_yaw;
        self.pitch = self.target_pitch;
        self.zoom = self.target_zoom;
        self.scene_dirty = true;
        self.ui_dirty = true;
    }

    pub fn level_title(&self) -> &'static str {
        match self.mode {
            MagCubeMode::Bridge => bridge_spec(self.bridge_level).title,
            MagCubeMode::Island => island_spec(self.island_level).title,
            MagCubeMode::Blueprint => blueprint_spec(self.blueprint_model).title,
            MagCubeMode::Sandbox => match self.sandbox_template {
                0 => "溪畔木屋",
                1 => "樱花茶亭",
                2 => "海港灯塔",
                _ => "空白底座",
            },
        }
    }

    pub fn load_bridge_level(&mut self, index: usize) {
        self.bridge_level = index.min(BRIDGE_LEVEL_COUNT - 1);
        let spec = bridge_spec(self.bridge_level);
        self.blocks.clear();
        self.ghosts.clear();
        self.undo.clear();
        self.arcs.clear();
        self.rings.clear();
        self.wind_zones.clear();
        self.switch_pads.clear();
        self.won = false;
        self.earned_stars = 0;
        self.exploded = false;
        self.auto_demo = false;
        self.remove_mode = false;
        self.flip_mode = false;
        self.has_cat = false;

        for (p, m) in spec.cubes {
            self.blocks.insert(p, VoxelBlock::solid(p, m, true));
        }
        for (p, wind) in spec.gaps {
            if wind {
                self.wind_zones.push(p);
            }
            self.ghosts.push(GhostSlot {
                pos: p,
                expected: None,
                color: if wind {
                    [1.0, 0.62, 0.22]
                } else {
                    [0.32, 0.90, 1.0]
                },
                layer: 1,
                wind_zone: wind,
            });
        }
        self.inv_plank = spec.plank_qty;
        self.inv_stone = spec.stone_qty;
        self.inv_magnet_s = spec.magnet_qty;
        self.inv_magnet_n = 0;
        self.inv_iron = 0;
        self.selected_mat = if self.inv_plank > 0 {
            MagMat::Plank
        } else {
            MagMat::StoneBrick
        };
        self.goal = Some(spec.goal);
        self.crystal = spec.crystal;
        self.crystal_collected = false;
        self.show_robot = true;
        self.robot = RobotActor {
            start: spec.robot,
            pos: [
                spec.robot[0] as f32,
                spec.robot[1] as f32,
                spec.robot[2] as f32,
            ],
            facing_yaw: 1.57,
            ..Default::default()
        };
        self.set_toast("点发光虚影吸附磁块，风口需石块或强磁。", 3.0);
        self.scene_dirty = true;
        self.ui_dirty = true;
    }

    pub fn load_island_level(&mut self, index: usize) {
        self.island_level = index.min(ISLAND_LEVEL_COUNT - 1);
        let spec = island_spec(self.island_level);
        self.blocks.clear();
        self.ghosts.clear();
        self.undo.clear();
        self.arcs.clear();
        self.rings.clear();
        self.wind_zones.clear();
        self.switch_pads = spec.switches.clone();
        self.won = false;
        self.earned_stars = 0;
        self.exploded = false;
        self.auto_demo = false;
        self.remove_mode = false;
        self.flip_mode = false;
        self.has_cat = false;
        self.crystal = None;
        self.crystal_collected = false;

        for (p, m) in spec.base {
            self.blocks.insert(p, VoxelBlock::solid(p, m, true));
        }
        for (p, m, fixed) in spec.pieces {
            self.blocks.insert(p, VoxelBlock::solid(p, m, fixed));
        }
        for p in spec.gap_slots {
            self.ghosts.push(GhostSlot {
                pos: p,
                expected: Some(MagMat::MagnetIron),
                color: [0.35, 0.90, 1.0],
                layer: 1,
                wind_zone: false,
            });
        }
        self.inv_magnet_n = spec.n_qty;
        self.inv_magnet_s = spec.s_qty;
        self.inv_iron = spec.iron_qty;
        self.inv_plank = 0;
        self.inv_stone = 0;
        self.pulses_left = spec.pulse_budget;
        self.pulse_budget = spec.pulse_budget;
        self.selected_mat = if self.inv_magnet_n > 0 {
            MagMat::MagnetN
        } else if self.inv_magnet_s > 0 {
            MagMat::MagnetS
        } else {
            MagMat::MagnetIron
        };
        self.goal = Some(spec.goal);
        self.show_robot = true;
        self.robot = RobotActor {
            start: spec.robot,
            pos: [
                spec.robot[0] as f32,
                spec.robot[1] as f32,
                spec.robot[2] as f32,
            ],
            facing_yaw: 1.57,
            ..Default::default()
        };
        self.set_toast("N↔S 异极相吸，同极相斥！摆好后释放磁力脉冲。", 3.2);
        self.scene_dirty = true;
        self.ui_dirty = true;
    }

    pub fn load_blueprint_model(&mut self, index: usize) {
        self.blueprint_model = index.min(BLUEPRINT_MODEL_COUNT - 1);
        let spec = blueprint_spec(self.blueprint_model);
        self.blocks.clear();
        self.ghosts.clear();
        self.undo.clear();
        self.arcs.clear();
        self.rings.clear();
        self.wind_zones.clear();
        self.switch_pads.clear();
        self.goal = None;
        self.crystal = None;
        self.show_robot = false;
        self.won = false;
        self.earned_stars = 0;
        self.exploded = false;
        self.auto_demo = false;
        self.remove_mode = false;
        self.flip_mode = false;
        self.blueprint_combo = 0;
        self.has_cat = spec.has_cat;
        self.active_layer = None;

        // Turntable base rim
        let r = spec.base_radius;
        for x in -r..=r {
            for z in -r..=r {
                let mat = if x.abs() == r || z.abs() == r {
                    MagMat::Plank
                } else {
                    MagMat::Cream
                };
                self.blocks
                    .insert([x, -1, z], VoxelBlock::solid([x, -1, z], mat, true));
            }
        }

        self.max_layer = spec.blocks.iter().map(|(_, _, l)| *l).max().unwrap_or(1);
        self.blueprint_total = spec.blocks.len();
        for (p, m, layer) in spec.blocks {
            // Keep L1 base pre-snapped for instant welcoming look
            if layer <= 1 {
                self.blocks.insert(p, VoxelBlock::solid(p, m, false));
            } else {
                let col = if layer >= 4 {
                    [1.0, 0.48, 0.68]
                } else {
                    [0.32, 0.88, 1.0]
                };
                self.ghosts.push(GhostSlot {
                    pos: p,
                    expected: Some(m),
                    color: col,
                    layer,
                    wind_zone: false,
                });
            }
        }
        self.selected_mat = self
            .ghosts
            .first()
            .and_then(|g| g.expected)
            .unwrap_or(MagMat::RoofBerry);
        self.set_toast("点选半透明全息虚影，磁吸拼搭 3D 模型！", 3.0);
        self.scene_dirty = true;
        self.ui_dirty = true;
    }

    pub fn load_sandbox_template(&mut self, index: usize) {
        self.sandbox_template = index.min(SANDBOX_TEMPLATE_COUNT - 1);
        self.blocks.clear();
        self.ghosts.clear();
        self.undo.clear();
        self.arcs.clear();
        self.rings.clear();
        self.wind_zones.clear();
        self.switch_pads.clear();
        self.goal = None;
        self.crystal = None;
        self.won = false;
        self.exploded = false;
        self.auto_demo = false;
        self.remove_mode = false;
        self.flip_mode = false;
        self.has_cat = false;

        match self.sandbox_template {
            0 => build_sandbox_cottage(&mut self.blocks),
            1 => build_sandbox_sakura(&mut self.blocks),
            2 => build_sandbox_lighthouse(&mut self.blocks),
            _ => {
                for x in -4..=4 {
                    for z in -4..=4 {
                        self.blocks
                            .insert([x, -1, z], VoxelBlock::solid([x, -1, z], MagMat::Stone, true));
                        self.blocks
                            .insert([x, 0, z], VoxelBlock::solid([x, 0, z], MagMat::Grass, false));
                    }
                }
            }
        }
        self.show_robot = self.sandbox_template == 0;
        if self.show_robot {
            self.robot = RobotActor {
                start: [1, 1, 0],
                pos: [1.0, 1.0, 0.0],
                facing_yaw: 0.4,
                ..Default::default()
            };
        }
        self.selected_mat = MagMat::Brick;
        self.sandbox_tab = SandboxTab::Build;
        self.set_toast("点击任意方块面 6 向磁吸！可随时震散再吸回。", 3.0);
        self.scene_dirty = true;
        self.ui_dirty = true;
    }

    pub fn apply_capture_showcase(&mut self) {
        match self.mode {
            MagCubeMode::Bridge => {
                self.load_bridge_level(3); // 第 4 关 · 风口阶梯
                self.progress.bridge_stars[0] = 3;
                self.progress.bridge_stars[1] = 3;
                self.progress.bridge_stars[2] = 3;
                self.progress.bridge_unlocked = 3;
                // Snap 2 plank cubes on first span
                self.selected_mat = MagMat::Plank;
                self.place_or_snap([-2, 0, 0], true);
                self.place_or_snap([-1, 0, 0], true);
                // Place strong magnet anchor near wind edge
                self.selected_mat = MagMat::MagnetS;
                self.place_or_snap([2, 0, 0], true);
                // Show active magnetic arc onto the wind gap
                self.arcs.push(MagArcVfx {
                    from: [2.0, 0.3, 0.0],
                    to: [3.0, 0.3, 0.0],
                    color: [0.35, 0.88, 1.0],
                    ttl: 99.0,
                    max_ttl: 99.0,
                });
                self.rings.push(MagRingVfx {
                    pos: [3.0, 0.1, 0.0],
                    color: [0.35, 0.96, 1.0],
                    ttl: 99.0,
                    max_ttl: 99.0,
                });
                self.selected_mat = MagMat::StoneBrick;
                self.yaw = 0.56;
                self.pitch = 0.48;
                self.zoom = 18.0;
                self.target_yaw = self.yaw;
                self.target_pitch = self.pitch;
                self.target_zoom = self.zoom;
                self.focus = [0.2, 0.65, 0.2];
                self.set_toast("风口需抗风石或强磁锚点加固！", 99.0);
            }
            MagCubeMode::Island => {
                self.load_island_level(2); // 第 3 关 · 吸斥搭桥
                self.progress.island_stars[0] = 3;
                self.progress.island_stars[1] = 3;
                self.progress.island_unlocked = 2;
                self.arcs.push(MagArcVfx {
                    from: [-3.0, 1.3, 0.0],
                    to: [-1.0, 1.3, 0.0],
                    color: [0.98, 0.38, 0.42],
                    ttl: 99.0,
                    max_ttl: 99.0,
                });
                self.arcs.push(MagArcVfx {
                    from: [2.0, 1.3, 0.0],
                    to: [1.0, 0.4, 0.0],
                    color: [0.36, 0.92, 1.0],
                    ttl: 99.0,
                    max_ttl: 99.0,
                });
                self.arcs.push(MagArcVfx {
                    from: [-1.0, 1.3, 1.5],
                    to: [1.0, 1.3, 1.5],
                    color: [1.0, 0.68, 0.24],
                    ttl: 99.0,
                    max_ttl: 99.0,
                });
                self.rings.push(MagRingVfx {
                    pos: [1.0, 0.2, 0.0],
                    color: [0.35, 0.96, 1.0],
                    ttl: 99.0,
                    max_ttl: 99.0,
                });
                self.yaw = 0.60;
                self.pitch = 0.51;
                self.zoom = 15.8;
                self.target_yaw = self.yaw;
                self.target_pitch = self.pitch;
                self.target_zoom = self.zoom;
                self.focus = [0.0, 0.45, 0.0];
                self.set_toast("N↔S 异极相吸拉铁块 · S↔S 同极相斥", 99.0);
            }
            MagCubeMode::Blueprint => {
                self.load_blueprint_model(0); // 奶油小猫咖啡屋
                // Snap L2-L3 leaving L4/L5 translucent holographic ghosts!
                let to_snap: Vec<[i32; 3]> = self
                    .ghosts
                    .iter()
                    .filter(|g| g.layer <= 3 && !(g.layer == 3 && g.pos[0] >= 1))
                    .map(|g| g.pos)
                    .collect();
                for p in to_snap {
                    self.snap_blueprint_ghost(p, true);
                }
                self.blueprint_combo = 6;
                self.arcs.push(MagArcVfx {
                    from: [3.2, 4.8, 1.2],
                    to: [1.0, 3.0, 0.0],
                    color: [1.0, 0.48, 0.68],
                    ttl: 99.0,
                    max_ttl: 99.0,
                });
                self.rings.push(MagRingVfx {
                    pos: [1.0, 3.0, 0.0],
                    color: [1.0, 0.48, 0.68],
                    ttl: 99.0,
                    max_ttl: 99.0,
                });
                self.yaw = 0.66;
                self.pitch = 0.44;
                self.zoom = 16.4;
                self.target_yaw = self.yaw;
                self.target_pitch = self.pitch;
                self.target_zoom = self.zoom;
                self.focus = [0.0, 1.55, 0.1];
                self.set_toast("点半透明蓝图虚影即飞入吸附！", 99.0);
            }
            MagCubeMode::Sandbox => {
                self.sky_mood = SkyMood::Sunset;
                self.load_sandbox_template(0);
                self.yaw = 0.62;
                self.pitch = 0.46;
                self.zoom = 22.0;
                self.target_yaw = self.yaw;
                self.target_pitch = self.pitch;
                self.target_zoom = self.zoom;
                self.focus = [0.0, 1.25, 0.1];
                self.set_toast("TNT 炸散 · 一键磁吸复原", 99.0);
            }
        }
        // Finish animations immediately for crisp still capture
        for b in self.blocks.values_mut() {
            b.anim_t = 1.0;
            b.offset = [0.0, 0.0, 0.0];
        }
        self.scene_dirty = true;
        self.ui_dirty = true;
    }

    pub fn push_undo(&mut self) {
        if self.undo.len() >= 24 {
            self.undo.remove(0);
        }
        self.undo.push(self.blocks.clone());
    }

    pub fn undo_last(&mut self) -> bool {
        let Some(prev) = self.undo.pop() else {
            self.set_toast("没有可撤销的步骤啦。", 1.6);
            return false;
        };
        if self.mode == MagCubeMode::Bridge {
            // Recompute remaining inventory from diff
            let refunded: Vec<([i32; 3], MagMat)> = self
                .blocks
                .iter()
                .filter(|(pos, b)| !b.fixed && !prev.contains_key(*pos))
                .map(|(pos, b)| (*pos, b.mat))
                .collect();
            for (pos, mat) in refunded {
                self.refund_inventory(mat);
                let wind = self.wind_zones.contains(&pos);
                self.ghosts.push(GhostSlot {
                    pos,
                    expected: None,
                    color: if wind {
                        [1.0, 0.62, 0.22]
                    } else {
                        [0.32, 0.90, 1.0]
                    },
                    layer: 1,
                    wind_zone: wind,
                });
            }
        } else if self.mode == MagCubeMode::Island {
            let refunded: Vec<MagMat> = self
                .blocks
                .iter()
                .filter(|(pos, b)| !b.fixed && !prev.contains_key(*pos))
                .map(|(_, b)| b.mat)
                .collect();
            for mat in refunded {
                self.refund_inventory(mat);
            }
        }
        self.blocks = prev;
        self.exploded = false;
        self.sounds.push(MagSound::Remove);
        self.scene_dirty = true;
        self.ui_dirty = true;
        true
    }

    fn refund_inventory(&mut self, mat: MagMat) {
        match mat {
            MagMat::Plank => self.inv_plank += 1,
            MagMat::StoneBrick => self.inv_stone += 1,
            MagMat::MagnetN => self.inv_magnet_n += 1,
            MagMat::MagnetS => self.inv_magnet_s += 1,
            MagMat::MagnetIron => self.inv_iron += 1,
            _ => {}
        }
    }

    fn consume_inventory(&mut self, mat: MagMat) -> bool {
        if self.mode == MagCubeMode::Sandbox || self.mode == MagCubeMode::Blueprint {
            return true;
        }
        match mat {
            MagMat::Plank if self.inv_plank > 0 => {
                self.inv_plank -= 1;
                true
            }
            MagMat::StoneBrick if self.inv_stone > 0 => {
                self.inv_stone -= 1;
                true
            }
            MagMat::MagnetN if self.inv_magnet_n > 0 => {
                self.inv_magnet_n -= 1;
                true
            }
            MagMat::MagnetS if self.inv_magnet_s > 0 => {
                self.inv_magnet_s -= 1;
                true
            }
            MagMat::MagnetIron if self.inv_iron > 0 => {
                self.inv_iron -= 1;
                true
            }
            _ => false,
        }
    }

    pub fn place_or_snap(&mut self, pos: [i32; 3], silent: bool) -> bool {
        if self.exploded {
            self.set_toast("先点「一键吸回」再继续拼搭！", 1.8);
            return false;
        }
        if self.mode == MagCubeMode::Blueprint {
            return self.snap_blueprint_ghost(pos, silent);
        }
        if self.blocks.contains_key(&pos) {
            return false;
        }
        if pos[0].abs() > 8 || pos[2].abs() > 8 || pos[1] < -2 || pos[1] > 10 {
            return false;
        }
        if !self.consume_inventory(self.selected_mat) {
            if !silent {
                self.set_toast("这种磁力方块用完啦，换一种试试！", 1.8);
                self.sounds.push(MagSound::Fail);
            }
            return false;
        }
        self.push_undo();
        let from = [pos[0] as f32, pos[1] as f32 + 2.6, pos[2] as f32];
        let b = VoxelBlock::fly_in(pos, self.selected_mat, false, from);
        self.blocks.insert(pos, b);
        self.ghosts.retain(|g| g.pos != pos);
        self.rings.push(MagRingVfx {
            pos: [pos[0] as f32, pos[1] as f32, pos[2] as f32],
            color: self.selected_mat.swatch_rgb(),
            ttl: 0.55,
            max_ttl: 0.55,
        });
        if !silent {
            self.arcs.push(MagArcVfx {
                from,
                to: [pos[0] as f32, pos[1] as f32, pos[2] as f32],
                color: [0.35, 0.92, 1.0],
                ttl: 0.35,
                max_ttl: 0.35,
            });
            self.sounds.push(MagSound::Snap);
        }
        self.scene_dirty = true;
        self.ui_dirty = true;
        true
    }

    pub fn snap_blueprint_ghost(&mut self, pos: [i32; 3], silent: bool) -> bool {
        let Some(idx) = self.ghosts.iter().position(|g| g.pos == pos) else {
            return false;
        };
        let slot = self.ghosts.remove(idx);
        let mat = slot.expected.unwrap_or(self.selected_mat);
        let from = [
            pos[0] as f32 + (pos[0] as f32 * 0.4).sin() * 2.0,
            pos[1] as f32 + 3.0,
            pos[2] as f32 + 1.4,
        ];
        self.blocks
            .insert(pos, VoxelBlock::fly_in(pos, mat, false, from));
        self.blueprint_combo += 1;
        if !silent {
            self.arcs.push(MagArcVfx {
                from,
                to: [pos[0] as f32, pos[1] as f32, pos[2] as f32],
                color: [1.0, 0.48, 0.72],
                ttl: 0.42,
                max_ttl: 0.42,
            });
            self.rings.push(MagRingVfx {
                pos: [pos[0] as f32, pos[1] as f32, pos[2] as f32],
                color: [1.0, 0.56, 0.78],
                ttl: 0.52,
                max_ttl: 0.52,
            });
            self.sounds.push(MagSound::Snap);
        }
        if self.ghosts.is_empty() && !self.won {
            self.won = true;
            self.earned_stars = 3;
            self.progress.blueprint_done[self.blueprint_model] = true;
            if !silent {
                self.sounds.push(MagSound::Win);
                self.set_toast(format!("「{}」拼搭完成！", self.level_title()), 4.0);
            }
        }
        self.scene_dirty = true;
        self.ui_dirty = true;
        true
    }

    pub fn remove_at(&mut self, pos: [i32; 3]) -> bool {
        if self.exploded {
            return false;
        }
        let Some(blk) = self.blocks.get(&pos).cloned() else {
            return false;
        };
        if blk.fixed {
            self.set_toast("底座/固定磁块不能拆哦！", 1.5);
            return false;
        }
        self.push_undo();
        self.blocks.remove(&pos);
        if self.mode == MagCubeMode::Bridge {
            let wind = self.wind_zones.contains(&pos);
            self.refund_inventory(blk.mat);
            self.ghosts.push(GhostSlot {
                pos,
                expected: None,
                color: if wind {
                    [1.0, 0.62, 0.22]
                } else {
                    [0.32, 0.90, 1.0]
                },
                layer: 1,
                wind_zone: wind,
            });
        } else if self.mode == MagCubeMode::Island {
            self.refund_inventory(blk.mat);
        } else if self.mode == MagCubeMode::Blueprint {
            self.ghosts.push(GhostSlot {
                pos,
                expected: Some(blk.mat),
                color: [0.32, 0.88, 1.0],
                layer: pos[1].max(1),
                wind_zone: false,
            });
            self.won = false;
        }
        self.rings.push(MagRingVfx {
            pos: [pos[0] as f32, pos[1] as f32, pos[2] as f32],
            color: [1.0, 1.0, 1.0],
            ttl: 0.35,
            max_ttl: 0.35,
        });
        self.sounds.push(MagSound::Remove);
        self.scene_dirty = true;
        self.ui_dirty = true;
        true
    }

    pub fn flip_polarity_at(&mut self, pos: [i32; 3]) -> bool {
        let Some(b) = self.blocks.get_mut(&pos) else {
            return false;
        };
        if b.fixed {
            self.set_toast("固定磁极不能翻转，试着翻可移动磁块！", 1.6);
            return false;
        }
        match b.mat {
            MagMat::MagnetN => b.mat = MagMat::MagnetS,
            MagMat::MagnetS => b.mat = MagMat::MagnetN,
            _ => return false,
        }
        let col = b.mat.swatch_rgb();
        self.rings.push(MagRingVfx {
            pos: [pos[0] as f32, pos[1] as f32, pos[2] as f32],
            color: col,
            ttl: 0.45,
            max_ttl: 0.45,
        });
        self.sounds.push(MagSound::Snap);
        self.set_toast("已翻转磁极！", 1.2);
        self.scene_dirty = true;
        self.ui_dirty = true;
        true
    }

    pub fn run_bridge_test(&mut self) -> bool {
        if self.mode != MagCubeMode::Bridge {
            return false;
        }
        // Check wind zones: Plank without adjacent magnet anchor blows away!
        let mut blown = Vec::new();
        for &wp in &self.wind_zones {
            if let Some(b) = self.blocks.get(&wp) {
                if b.mat == MagMat::Plank && !self.has_adjacent_magnet(wp) {
                    blown.push(wp);
                }
            }
        }
        if !blown.is_empty() {
            for p in blown {
                self.blocks.remove(&p);
                self.refund_inventory(MagMat::Plank);
                self.ghosts.push(GhostSlot {
                    pos: p,
                    expected: None,
                    color: [1.0, 0.56, 0.18],
                    layer: 1,
                    wind_zone: true,
                });
                self.rings.push(MagRingVfx {
                    pos: [p[0] as f32, p[1] as f32, p[2] as f32],
                    color: [1.0, 0.72, 0.34],
                    ttl: 0.6,
                    max_ttl: 0.6,
                });
            }
            self.sounds.push(MagSound::Fail);
            self.set_toast("风口吹飞了木板！换成抗风石块或紧挨强磁锚点。", 2.8);
            self.scene_dirty = true;
            self.ui_dirty = true;
            return false;
        }
        let Some(goal) = self.goal else {
            return false;
        };
        let Some(path) = self.find_walk_path(self.robot.start, goal) else {
            self.sounds.push(MagSound::Fail);
            self.set_toast("桥还没接通到星星终点！再吸附几块试试。", 2.4);
            return false;
        };
        // Check optional crystal detour reachable
        if let Some(cp) = self.crystal {
            if self.find_walk_path(self.robot.start, cp).is_some() {
                self.crystal_collected = true;
            }
        }
        self.robot.path = path;
        self.robot.step_idx = 0;
        self.robot.step_t = 0.0;
        self.robot.running = true;
        self.robot.reached = false;
        self.earned_stars = if self.crystal_collected || self.crystal.is_none() {
            3
        } else {
            2
        };
        self.sounds.push(MagSound::PulseAttract);
        self.set_toast("稳固抗风！小机器人出发过桥！", 2.4);
        self.ui_dirty = true;
        true
    }

    fn has_adjacent_magnet(&self, pos: [i32; 3]) -> bool {
        for d in [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 0, 1],
            [0, 0, -1],
            [0, -1, 0],
            [0, 1, 0],
        ] {
            let np = [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]];
            if let Some(b) = self.blocks.get(&np) {
                if matches!(b.mat, MagMat::MagnetN | MagMat::MagnetS) {
                    return true;
                }
            }
        }
        false
    }

    pub fn trigger_magnetic_pulse(&mut self) -> bool {
        if self.mode != MagCubeMode::Island {
            return false;
        }
        if self.pulses_left == 0 && !self.won {
            self.set_toast("脉冲次数用完啦，点重置再试！", 2.0);
            self.sounds.push(MagSound::Fail);
            return false;
        }
        if self.pulses_left > 0 {
            self.pulses_left -= 1;
        }
        let mut any_attract = false;
        let mut any_repel = false;

        // Collect all magnetic emitters
        let magnets: Vec<([i32; 3], MagMat)> = self
            .blocks
            .iter()
            .filter_map(|(p, b)| {
                matches!(b.mat, MagMat::MagnetN | MagMat::MagnetS).then_some((*p, b.mat))
            })
            .collect();

        let mut moves: Vec<([i32; 3], [i32; 3], [f32; 3])> = Vec::new();
        for (mp, mmat) in &magnets {
            let Some(mpole) = mmat.pole() else { continue };
            for dir in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]] {
                for dist in 1..=5 {
                    let tp = [mp[0] + dir[0] * dist, mp[1], mp[2] + dir[2] * dist];
                    if let Some(tb) = self.blocks.get(&tp) {
                        if !tb.mat.is_magnetic() {
                            break;
                        }
                        if tb.fixed {
                            continue;
                        }
                        let (attract, col) = match tb.mat.pole() {
                            None => (true, [0.35, 0.92, 1.0]), // MagnetIron attracted!
                            Some(tpole) if tpole != mpole => (true, [0.98, 0.42, 0.56]),
                            Some(_) => (false, [1.0, 0.66, 0.22]),
                        };
                        let dest = if attract {
                            // If a bridge gap slot sits between mp and tp, drop iron cleanly into gap!
                            let gap_hit = self
                                .ghosts
                                .iter()
                                .find(|g| {
                                    g.pos[1] == mp[1] - 1
                                        && (g.pos[0] - mp[0]) * dir[0] >= 0
                                        && (g.pos[2] - mp[2]) * dir[2] >= 0
                                        && (g.pos[0] - tp[0]).abs() + (g.pos[2] - tp[2]).abs() <= 2
                                })
                                .map(|g| g.pos);
                            if let Some(gp) = gap_hit {
                                gp
                            } else {
                                [tp[0] - dir[0], tp[1], tp[2] - dir[2]]
                            }
                        } else {
                            [tp[0] + dir[0], tp[1], tp[2] + dir[2]]
                        };
                        if dest != tp && !self.blocks.contains_key(&dest) {
                            moves.push((tp, dest, col));
                            if attract {
                                any_attract = true;
                            } else {
                                any_repel = true;
                            }
                        }
                        break;
                    }
                }
            }
        }

        // Apply non-conflicting moves
        for (src, dst, col) in moves {
            if let Some(mut blk) = self.blocks.remove(&src) {
                if self.blocks.contains_key(&dst) {
                    self.blocks.insert(src, blk);
                    continue;
                }
                blk.anim_from = [src[0] as f32, src[1] as f32, src[2] as f32];
                blk.pos = dst;
                blk.anim_t = 0.0;
                self.blocks.insert(dst, blk);
                self.ghosts.retain(|g| g.pos != dst);
                self.arcs.push(MagArcVfx {
                    from: [src[0] as f32, src[1] as f32, src[2] as f32],
                    to: [dst[0] as f32, dst[1] as f32, dst[2] as f32],
                    color: col,
                    ttl: 0.9,
                    max_ttl: 0.9,
                });
                self.rings.push(MagRingVfx {
                    pos: [dst[0] as f32, dst[1] as f32, dst[2] as f32],
                    color: col,
                    ttl: 0.65,
                    max_ttl: 0.65,
                });
            }
        }

        // Update pressure switch visuals
        for &sp in &self.switch_pads {
            let pressed = self.blocks.contains_key(&[sp[0], sp[1] + 1, sp[2]]);
            if let Some(sb) = self.blocks.get_mut(&sp) {
                sb.mat = if pressed {
                    MagMat::SwitchOn
                } else {
                    MagMat::SwitchOff
                };
            }
        }

        if any_attract {
            self.sounds.push(MagSound::PulseAttract);
        } else if any_repel {
            self.sounds.push(MagSound::PulseRepel);
        } else {
            self.sounds.push(MagSound::Snap);
        }

        // Check if path to goal is now open!
        let all_switches = self
            .switch_pads
            .iter()
            .all(|sp| self.blocks.contains_key(&[sp[0], sp[1] + 1, sp[2]]));
        if all_switches {
            if let Some(goal) = self.goal {
                if let Some(path) = self.find_walk_path(self.robot.start, goal) {
                    self.robot.path = path;
                    self.robot.step_idx = 0;
                    self.robot.step_t = 0.0;
                    self.robot.running = true;
                    self.robot.reached = false;
                    self.earned_stars = if self.pulses_left + 1 >= self.pulse_budget {
                        3
                    } else {
                        2
                    };
                    self.set_toast("磁力搭桥成功！小机器人前往终点！", 2.6);
                    self.scene_dirty = true;
                    self.ui_dirty = true;
                    return true;
                }
            }
        }
        self.set_toast(
            if any_attract || any_repel {
                "磁力脉冲已触发！继续调整磁块位置。"
            } else {
                "范围内没有可吸斥的磁块，再靠近些摆放！"
            },
            2.2,
        );
        self.scene_dirty = true;
        self.ui_dirty = true;
        false
    }

    pub fn toggle_explode(&mut self) {
        if !self.exploded {
            self.exploded = true;
            for (idx, b) in self.blocks.values_mut().enumerate() {
                if b.fixed {
                    continue;
                }
                let ang = idx as f32 * 2.39996;
                let spd = 3.2 + (idx % 5) as f32 * 0.7;
                b.vel = [
                    ang.cos() * spd + b.pos[0] as f32 * 0.4,
                    4.2 + (idx % 4) as f32 * 0.9,
                    ang.sin() * spd + b.pos[2] as f32 * 0.4,
                ];
            }
            self.sounds.push(MagSound::Explode);
            self.set_toast("啪！震散啦！再点一次即可磁吸复原！", 2.6);
        } else {
            self.exploded = false;
            for b in self.blocks.values_mut() {
                if b.fixed {
                    continue;
                }
                b.anim_from = [
                    b.pos[0] as f32 + b.offset[0],
                    b.pos[1] as f32 + b.offset[1],
                    b.pos[2] as f32 + b.offset[2],
                ];
                b.offset = [0.0, 0.0, 0.0];
                b.vel = [0.0, 0.0, 0.0];
                b.anim_t = 0.0;
            }
            self.sounds.push(MagSound::Reassemble);
            self.set_toast("咔哒！全部磁力方块已精准吸回！", 2.2);
        }
        self.scene_dirty = true;
        self.ui_dirty = true;
    }

    pub fn find_walk_path(&self, start: [i32; 3], goal: [i32; 3]) -> Option<Vec<[i32; 3]>> {
        let mut q = VecDeque::from([start]);
        let mut prev = BTreeMap::<[i32; 3], [i32; 3]>::new();
        prev.insert(start, start);
        let walkable = |p: [i32; 3]| -> bool {
            let floor = [p[0], p[1] - 1, p[2]];
            self.blocks.contains_key(&floor) && !self.blocks.contains_key(&p)
        };
        if !walkable(start) {
            return None;
        }
        while let Some(cur) = q.pop_front() {
            if cur == goal {
                let mut out = vec![goal];
                let mut at = goal;
                while at != start {
                    at = *prev.get(&at)?;
                    out.push(at);
                }
                out.reverse();
                return Some(out);
            }
            for [dx, dz] in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                for dy in [0, 1, -1] {
                    let next = [cur[0] + dx, cur[1] + dy, cur[2] + dz];
                    if prev.contains_key(&next) {
                        continue;
                    }
                    if walkable(next) {
                        prev.insert(next, cur);
                        q.push_back(next);
                        break;
                    }
                }
            }
        }
        None
    }

    pub fn tick(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.05);
        self.clock += dt;

        // Smooth camera damping
        let lerp = (dt * 10.0).min(1.0);
        self.yaw += (self.target_yaw - self.yaw) * lerp;
        self.pitch += (self.target_pitch - self.pitch) * lerp;
        self.zoom += (self.target_zoom - self.zoom) * lerp;

        if self.toast_timer > 0.0 {
            self.toast_timer = (self.toast_timer - dt).max(0.0);
            if self.toast_timer == 0.0 {
                self.toast.clear();
                self.ui_dirty = true;
            }
        }

        // Update block spring animations
        for b in self.blocks.values_mut() {
            if self.exploded && !b.fixed {
                b.vel[1] -= 14.0 * dt;
                b.offset[0] += b.vel[0] * dt;
                b.offset[1] += b.vel[1] * dt;
                b.offset[2] += b.vel[2] * dt;
                if b.pos[1] as f32 + b.offset[1] < -2.6 {
                    b.offset[1] = -2.6 - b.pos[1] as f32;
                    b.vel[1] *= -0.35;
                    b.vel[0] *= 0.78;
                    b.vel[2] *= 0.78;
                }
            } else if b.anim_t < 1.0 {
                b.anim_t = (b.anim_t + dt * 5.2).min(1.0);
            }
        }

        // Blueprint auto-demo cascading magnetic snap
        if self.mode == MagCubeMode::Blueprint && self.auto_demo {
            self.auto_demo_timer -= dt;
            if self.auto_demo_timer <= 0.0 {
                self.auto_demo_timer = 0.14;
                if let Some(next_pos) = self
                    .ghosts
                    .iter()
                    .min_by_key(|g| (g.layer, g.pos[1], g.pos[0], g.pos[2]))
                    .map(|g| g.pos)
                {
                    self.snap_blueprint_ghost(next_pos, false);
                } else {
                    self.auto_demo = false;
                    self.ui_dirty = true;
                }
            }
        }

        // Robot walking animation
        if self.robot.running && self.robot.path.len() > 1 {
            self.robot.step_t += dt * 3.4;
            if self.robot.step_t >= 1.0 {
                self.robot.step_t = 0.0;
                self.robot.step_idx += 1;
                if self.robot.step_idx >= self.robot.path.len() - 1 {
                    self.robot.running = false;
                    self.robot.reached = true;
                    let last = *self.robot.path.last().unwrap();
                    self.robot.pos = [last[0] as f32, last[1] as f32, last[2] as f32];
                    if !self.won {
                        self.won = true;
                        let stars = self.earned_stars.max(2);
                        self.earned_stars = stars;
                        match self.mode {
                            MagCubeMode::Bridge => {
                                self.progress.bridge_stars[self.bridge_level] =
                                    self.progress.bridge_stars[self.bridge_level].max(stars);
                                self.progress.bridge_unlocked = self
                                    .progress
                                    .bridge_unlocked
                                    .max((self.bridge_level + 1).min(BRIDGE_LEVEL_COUNT - 1));
                            }
                            MagCubeMode::Island => {
                                self.progress.island_stars[self.island_level] =
                                    self.progress.island_stars[self.island_level].max(stars);
                                self.progress.island_unlocked = self
                                    .progress
                                    .island_unlocked
                                    .max((self.island_level + 1).min(ISLAND_LEVEL_COUNT - 1));
                            }
                            _ => {}
                        }
                        self.sounds.push(MagSound::Win);
                        self.set_toast("过关啦！星星已收入囊中。", 4.0);
                        self.ui_dirty = true;
                    }
                }
            }
            if self.robot.running {
                let a = self.robot.path[self.robot.step_idx];
                let b = self.robot.path[(self.robot.step_idx + 1).min(self.robot.path.len() - 1)];
                let t = self.robot.step_t;
                self.robot.pos = [
                    a[0] as f32 + (b[0] - a[0]) as f32 * t,
                    a[1] as f32 + (b[1] - a[1]) as f32 * t + (t * std::f32::consts::PI).sin() * 0.16,
                    a[2] as f32 + (b[2] - a[2]) as f32 * t,
                ];
                let dx = (b[0] - a[0]) as f32;
                let dz = (b[2] - a[2]) as f32;
                if dx.abs() + dz.abs() > 0.01 {
                    self.robot.facing_yaw = dx.atan2(dz);
                }
            }
        }

        // Decay VFX
        self.arcs.retain_mut(|a| {
            a.ttl -= dt;
            a.ttl > 0.0
        });
        self.rings.retain_mut(|r| {
            r.ttl -= dt;
            r.ttl > 0.0
        });
    }

    pub fn next_stage(&mut self) {
        match self.mode {
            MagCubeMode::Bridge => self.load_bridge_level((self.bridge_level + 1) % BRIDGE_LEVEL_COUNT),
            MagCubeMode::Island => self.load_island_level((self.island_level + 1) % ISLAND_LEVEL_COUNT),
            MagCubeMode::Blueprint => self.load_blueprint_model((self.blueprint_model + 1) % BLUEPRINT_MODEL_COUNT),
            MagCubeMode::Sandbox => self.load_sandbox_template((self.sandbox_template + 1) % SANDBOX_TEMPLATE_COUNT),
        }
    }

    pub fn remaining_blueprint_counts(&self) -> Vec<(MagMat, usize)> {
        let mut counts = BTreeMap::<MagMat, usize>::new();
        for g in &self.ghosts {
            if let Some(m) = g.expected {
                *counts.entry(m).or_default() += 1;
            }
        }
        counts.into_iter().collect()
    }
}

// ============================================================================
// 12 Bridge Levels
// ============================================================================
pub fn bridge_spec(index: usize) -> BridgeSpec {
    let mut cubes = Vec::new();
    let mut gaps = Vec::new();
    let add_island = |cubes: &mut Vec<([i32; 3], MagMat)>, x0: i32, x1: i32, y: i32, z0: i32, z1: i32| {
        for x in x0..=x1 {
            for z in z0..=z1 {
                cubes.push(([x, y, z], MagMat::Grass));
                cubes.push(([x, y - 1, z], MagMat::Dirt));
                if (x + z) % 2 == 0 {
                    cubes.push(([x, y - 2, z], MagMat::Stone));
                }
            }
        }
    };

    let idx = index.min(BRIDGE_LEVEL_COUNT - 1);
    match idx {
        0 => {
            add_island(&mut cubes, -4, -2, 0, -1, 1);
            add_island(&mut cubes, 1, 3, 0, -1, 1);
            gaps.push(([-1, 0, 0], false));
            gaps.push(([0, 0, 0], false));
            BridgeSpec {
                title: "初遇磁力桥",
                cubes,
                gaps,
                robot: [-3, 1, 0],
                goal: [2, 1, 0],
                crystal: None,
                plank_qty: 4,
                stone_qty: 0,
                magnet_qty: 0,
            }
        }
        1 => {
            add_island(&mut cubes, -4, -2, 0, -1, 1);
            add_island(&mut cubes, 2, 4, 0, -1, 1);
            for x in -1..=1 {
                gaps.push(([x, 0, 0], x == 0));
            }
            BridgeSpec {
                title: "轻风初试",
                cubes,
                gaps,
                robot: [-3, 1, 0],
                goal: [3, 1, 0],
                crystal: None,
                plank_qty: 3,
                stone_qty: 2,
                magnet_qty: 0,
            }
        }
        2 => {
            add_island(&mut cubes, -4, -2, 0, -1, 1);
            add_island(&mut cubes, 1, 3, 1, -1, 1);
            gaps.push(([-1, 0, 0], false));
            gaps.push(([0, 0, 0], false));
            BridgeSpec {
                title: "爬升阶梯",
                cubes,
                gaps,
                robot: [-3, 1, 0],
                goal: [2, 2, 0],
                crystal: None,
                plank_qty: 4,
                stone_qty: 1,
                magnet_qty: 0,
            }
        }
        3 => {
            // Showcase Lv4: 风口阶梯 (matching mockup-magcube-bridge-v1!)
            add_island(&mut cubes, -5, -3, 0, -1, 1);
            // Tree on left island
            cubes.push(([-5, 1, -1], MagMat::OakLog));
            cubes.push(([-5, 2, -1], MagMat::Leaf));
            cubes.push(([-4, 2, -1], MagMat::Leaf));
            cubes.push(([-5, 2, 0], MagMat::Leaf));
            cubes.push(([-5, 3, -1], MagMat::Leaf));
            // Middle hub island
            add_island(&mut cubes, 0, 1, 0, -1, 1);
            // Right higher island
            add_island(&mut cubes, 4, 5, 1, -1, 1);
            // Side optional crystal island
            for x in 0..=1 {
                for z in 3..=4 {
                    cubes.push(([x, 0, z], MagMat::Grass));
                    cubes.push(([x, -1, z], MagMat::Stone));
                }
            }
            gaps.push(([-2, 0, 0], false));
            gaps.push(([-1, 0, 0], false));
            gaps.push(([2, 0, 0], true));
            gaps.push(([3, 0, 0], true));
            gaps.push(([0, 0, 2], false));
            BridgeSpec {
                title: "风口阶梯",
                cubes,
                gaps,
                robot: [-3, 1, 0],
                goal: [5, 2, 0],
                crystal: Some([0, 1, 3]),
                plank_qty: 6,
                stone_qty: 2,
                magnet_qty: 1,
            }
        }
        _ => {
            let extra = (idx % 3) as i32;
            let title = match idx {
                4 => "双岛星晶",
                5 => "强磁悬臂",
                6 => "迎风跨谷",
                7 => "Z字空中廊",
                8 => "高低三叠",
                9 => "磁力长虹",
                10 => "风暴峡湾",
                _ => "云端终章",
            };
            add_island(&mut cubes, -4, -3, 0, -1, 1);
            add_island(&mut cubes, -1, 0, if idx >= 8 { 1 } else { 0 }, -1, 1);
            add_island(&mut cubes, 3 + extra.min(1), 5, if idx >= 6 { 1 } else { 0 }, -1, 1);
            gaps.push(([-2, 0, 0], idx % 2 == 0));
            gaps.push(([1, if idx >= 8 { 1 } else { 0 }, 0], true));
            gaps.push(([2, if idx >= 8 { 1 } else { 0 }, 0], idx >= 7));
            if extra == 1 {
                gaps.push(([3, 0, 0], true));
            }
            BridgeSpec {
                title,
                cubes,
                gaps,
                robot: [-4, 1, 0],
                goal: [4, if idx >= 6 { 2 } else { 1 }, 0],
                crystal: (idx % 2 == 0).then_some([0, if idx >= 8 { 2 } else { 1 }, 1]),
                plank_qty: 4,
                stone_qty: 3,
                magnet_qty: 2,
            }
        }
    }
}

// ============================================================================
// 12 Island Polarity Levels (NO programming cards!)
// ============================================================================
pub fn island_spec(index: usize) -> IslandSpec {
    let mut base = Vec::new();
    let mut pieces = Vec::new();
    let mut gap_slots = Vec::new();
    let mut switches = Vec::new();
    let idx = index.min(ISLAND_LEVEL_COUNT - 1);

    for x in -3..=3 {
        for z in -2..=2 {
            let is_gap = x == 1 && z == 0;
            if is_gap {
                gap_slots.push([x, 0, z]);
                continue;
            }
            let mat = if z == 0 && (-2..=2).contains(&x) {
                MagMat::Rail
            } else {
                MagMat::Grass
            };
            base.push(([x, 0, z], mat));
            base.push(([x, -1, z], MagMat::Stone));
        }
    }

    match idx {
        0 => {
            pieces.push(([-2, 1, 0], MagMat::MagnetN, true));
            pieces.push(([0, 1, 0], MagMat::MagnetS, false));
            pieces.push(([1, 1, 1], MagMat::MagnetIron, false));
            pieces.push(([2, 1, 0], MagMat::MagnetN, true));
            IslandSpec {
                title: "初识磁极",
                base,
                pieces,
                gap_slots,
                switches,
                robot: [-3, 1, -1],
                goal: [3, 1, 0],
                n_qty: 1,
                s_qty: 1,
                iron_qty: 1,
                pulse_budget: 3,
            }
        }
        1 => {
            pieces.push(([-2, 1, 0], MagMat::MagnetS, true));
            pieces.push(([1, 1, -1], MagMat::MagnetIron, false));
            pieces.push(([2, 1, 0], MagMat::MagnetN, true));
            switches.push([2, 0, -2]);
            IslandSpec {
                title: "同斥弹射",
                base,
                pieces,
                gap_slots,
                switches,
                robot: [-3, 1, -1],
                goal: [3, 1, 0],
                n_qty: 2,
                s_qty: 2,
                iron_qty: 1,
                pulse_budget: 3,
            }
        }
        2 => {
            // Showcase Lv3: 吸斥搭桥 (matching mockup-magcube-island-v1!)
            pieces.push(([-3, 1, 0], MagMat::MagnetN, true));
            pieces.push(([-1, 1, 0], MagMat::MagnetS, false));
            pieces.push(([2, 1, 0], MagMat::MagnetN, true));
            pieces.push(([1, 1, 1], MagMat::MagnetIron, false));
            pieces.push(([-1, 1, 2], MagMat::MagnetS, false));
            pieces.push(([1, 1, 2], MagMat::MagnetS, false));
            // Switch pad glowing back-right
            for (p, m) in &mut base {
                if *p == [2, 0, -2] {
                    *m = MagMat::SwitchOff;
                }
            }
            switches.push([2, 0, -2]);
            IslandSpec {
                title: "吸斥搭桥",
                base,
                pieces,
                gap_slots,
                switches,
                robot: [-3, 1, -1],
                goal: [3, 1, -1],
                n_qty: 2,
                s_qty: 2,
                iron_qty: 1,
                pulse_budget: 3,
            }
        }
        _ => {
            let title = match idx {
                3 => "双铁连桥",
                4 => "极性翻转",
                5 => "轨道交错",
                6 => "开关共鸣",
                7 => "反向推进",
                8 => "三磁矩阵",
                9 => "隔空借力",
                10 => "精密磁锁",
                _ => "磁极大师",
            };
            pieces.push(([-3, 1, 0], if idx % 2 == 0 { MagMat::MagnetN } else { MagMat::MagnetS }, true));
            pieces.push(([2, 1, 0], MagMat::MagnetN, true));
            pieces.push(([1, 1, if idx % 2 == 0 { 1 } else { -1 }], MagMat::MagnetIron, false));
            if idx >= 6 {
                pieces.push(([0, 1, 1], MagMat::MagnetS, false));
            }
            IslandSpec {
                title,
                base,
                pieces,
                gap_slots,
                switches,
                robot: [-3, 1, -1],
                goal: [3, 1, 0],
                n_qty: 2,
                s_qty: 2,
                iron_qty: 2,
                pulse_budget: 4,
            }
        }
    }
}

// ============================================================================
// 12 Blueprint Models (PIXIO / BuildKit 3D layered voxel kits)
// ============================================================================
pub fn blueprint_spec(index: usize) -> BlueprintSpec {
    let idx = index.min(BLUEPRINT_MODEL_COUNT - 1);
    let mut b = Vec::new();
    match idx {
        0 => {
            // 旗舰：奶油小猫咖啡屋 (matching mockup-magcube-blueprint-v1!)
            for x in -2i32..=2 {
                for z in -2i32..=2 {
                    let m = if z == 2 && x.abs() <= 1 {
                        MagMat::StoneBrick
                    } else {
                        MagMat::Grass
                    };
                    b.push(([x, 0, z], m, 1));
                }
            }
            // Walls L2-L3
            for y in 1i32..=2 {
                for x in -2i32..=2 {
                    for z in -2i32..=1 {
                        if x.abs() == 2 || z == -2 || z == 1 {
                            if y == 1 && z == 1 && x == 0 {
                                continue;
                            }
                            let m = if y == 2 && z == 1 && x.abs() == 1 {
                                MagMat::Glass
                            } else if y == 1 && z == 1 && x.abs() == 1 {
                                MagMat::Brick
                            } else {
                                MagMat::Cream
                            };
                            b.push(([x, y, z], m, y + 1));
                        }
                    }
                }
            }
            b.push(([0, 1, 0], MagMat::Lamp, 2));
            b.push(([2, 1, 2], MagMat::Lamp, 2));
            // Awning overhang
            for x in -2..=2 {
                let m = if x % 2 == 0 {
                    MagMat::AwningRed
                } else {
                    MagMat::AwningWhite
                };
                b.push(([x, 2, 2], m, 3));
            }
            // Berry roof L4-L5
            for x in -2..=2 {
                for z in -2..=0 {
                    b.push(([x, 3, z], MagMat::RoofBerry, 4));
                }
            }
            for x in -1..=1 {
                b.push(([x, 4, -1], MagMat::RoofBerry, 5));
            }
            // Mini sakura tree
            b.push(([-3, 0, 2], MagMat::OakLog, 1));
            b.push(([-3, 1, 2], MagMat::OakLog, 2));
            b.push(([-3, 2, 2], MagMat::Sakura, 3));
            BlueprintSpec {
                title: "奶油小猫咖啡屋",
                base_radius: 3,
                has_cat: true,
                blocks: b,
            }
        }
        1 => {
            // 像素小狐狸
            for x in -1..=1 {
                b.push(([x, 0, 0], MagMat::Brick, 1));
                b.push(([x, 0, 1], MagMat::Cream, 1));
                b.push(([x, 1, 0], MagMat::Brick, 2));
                b.push(([x, 1, 1], MagMat::Brick, 2));
            }
            for x in -1..=1 {
                for z in 0..=1 {
                    b.push(([x, 2, z], MagMat::Brick, 3));
                }
            }
            b.push(([-1, 3, 0], MagMat::Brick, 4));
            b.push(([1, 3, 0], MagMat::Brick, 4));
            b.push(([0, 2, -1], MagMat::Cream, 3));
            BlueprintSpec {
                title: "像素小狐狸",
                base_radius: 2,
                has_cat: false,
                blocks: b,
            }
        }
        2 => {
            // 樱花茶屋
            for x in -2..=2 {
                for z in -2..=2 {
                    b.push(([x, 0, z], MagMat::Grass, 1));
                }
            }
            for [x, z] in [[-2, -2], [2, -2], [-2, 2], [2, 2]] {
                b.push(([x, 1, z], MagMat::OakLog, 2));
                b.push(([x, 2, z], MagMat::OakLog, 3));
            }
            b.push(([0, 1, 0], MagMat::Lamp, 2));
            for x in -2..=2 {
                for z in -2..=2 {
                    b.push(([x, 3, z], MagMat::Sakura, 4));
                }
            }
            b.push(([0, 4, 0], MagMat::Gold, 5));
            BlueprintSpec {
                title: "樱花茶屋",
                base_radius: 2,
                has_cat: false,
                blocks: b,
            }
        }
        _ => {
            let titles = [
                "迷你红砖城堡",
                "企鹅冰屋",
                "矿洞小火车",
                "彩虹灯塔",
                "蘑菇小屋",
                "向日葵风车",
                "太空小火箭",
                "蓝鲸喷泉",
                "云端树屋",
            ];
            let primary = match idx % 4 {
                0 => MagMat::Brick,
                1 => MagMat::Glass,
                2 => MagMat::StoneBrick,
                _ => MagMat::RoofBerry,
            };
            let accent = match idx % 3 {
                0 => MagMat::Gold,
                1 => MagMat::Lamp,
                _ => MagMat::Sakura,
            };
            for x in -2..=2 {
                for z in -2..=2 {
                    b.push(([x, 0, z], MagMat::StoneBrick, 1));
                }
            }
            for y in 1i32..=2 {
                for x in -1i32..=1 {
                    for z in -1i32..=1 {
                        if x.abs() == 1 || z.abs() == 1 {
                            b.push(([x, y, z], primary, y + 1));
                        }
                    }
                }
            }
            for x in -1..=1 {
                for z in -1..=1 {
                    b.push(([x, 3, z], if x == 0 && z == 0 { accent } else { primary }, 4));
                }
            }
            b.push(([0, 4, 0], accent, 5));
            BlueprintSpec {
                title: titles[(idx - 3).min(titles.len() - 1)],
                base_radius: 2,
                has_cat: idx == 7,
                blocks: b,
            }
        }
    }
}

// ============================================================================
// Sandbox Templates
// ============================================================================
fn build_sandbox_cottage(blocks: &mut BTreeMap<[i32; 3], VoxelBlock>) {
    // Rich 9x9 diorama matching mockup-magcube-sandbox-v1!
    for x in -4..=4 {
        for z in -4..=4 {
            if x >= 2 && z >= 1 {
                blocks.insert([x, 0, z], VoxelBlock::solid([x, 0, z], MagMat::Water, false));
                blocks.insert([x, -1, z], VoxelBlock::solid([x, -1, z], MagMat::Dirt, true));
            } else {
                blocks.insert([x, 0, z], VoxelBlock::solid([x, 0, z], MagMat::Grass, false));
                blocks.insert([x, -1, z], VoxelBlock::solid([x, -1, z], MagMat::Dirt, true));
            }
            let base = if x == -2 && z == 4 {
                MagMat::Diamond
            } else {
                MagMat::Stone
            };
            blocks.insert([x, -2, z], VoxelBlock::solid([x, -2, z], base, true));
        }
    }
    // Cascading waterfall down front-right edge
    for wy in -3..=-1 {
        blocks.insert([3, wy, 4], VoxelBlock::solid([3, wy, 4], MagMat::Water, false));
        blocks.insert([4, wy, 3], VoxelBlock::solid([4, wy, 3], MagMat::Water, false));
    }
    // Cozy cottage walls
    for y in 1..=2 {
        for x in -3..=-1 {
            for z in -3..=-1 {
                if x == -3 || x == -1 || z == -3 || z == -1 {
                    if y == 1 && x == -2 && z == -1 {
                        continue;
                    }
                    let m = if y == 2 && z == -1 && (x == -3 || x == -1) {
                        MagMat::Glass
                    } else if y == 1 && (x == -3 || x == -1) && (z == -3 || z == -1) {
                        MagMat::OakLog
                    } else {
                        MagMat::Plank
                    };
                    blocks.insert([x, y, z], VoxelBlock::solid([x, y, z], m, false));
                }
            }
        }
    }
    blocks.insert([-2, 2, -2], VoxelBlock::solid([-2, 2, -2], MagMat::Lamp, false));
    for x in -3..=-1 {
        for z in -3..=-1 {
            blocks.insert([x, 3, z], VoxelBlock::solid([x, 3, z], MagMat::Brick, false));
        }
    }
    blocks.insert([-2, 4, -2], VoxelBlock::solid([-2, 4, -2], MagMat::Brick, false));
    blocks.insert([-1, 4, -2], VoxelBlock::solid([-1, 4, -2], MagMat::Brick, false));
    blocks.insert([-3, 4, -3], VoxelBlock::solid([-3, 4, -3], MagMat::StoneBrick, false));
    blocks.insert([-3, 5, -3], VoxelBlock::solid([-3, 5, -3], MagMat::StoneBrick, false));

    // Sakura voxel tree
    blocks.insert([2, 1, -2], VoxelBlock::solid([2, 1, -2], MagMat::OakLog, false));
    blocks.insert([2, 2, -2], VoxelBlock::solid([2, 2, -2], MagMat::OakLog, false));
    for dx in -1i32..=1 {
        for dz in -1i32..=1 {
            if dx.abs() + dz.abs() <= 1 || (dx, dz) == (1, -1) {
                let p = [2 + dx, 3, -2 + dz];
                blocks.insert(p, VoxelBlock::solid(p, MagMat::Sakura, false));
            }
        }
    }
    blocks.insert([2, 4, -2], VoxelBlock::solid([2, 4, -2], MagMat::Sakura, false));
    blocks.insert([3, 4, -2], VoxelBlock::solid([3, 4, -2], MagMat::Sakura, false));

    // Lamp post & magnet playground
    blocks.insert([0, 1, 2], VoxelBlock::solid([0, 1, 2], MagMat::OakLog, false));
    blocks.insert([0, 2, 2], VoxelBlock::solid([0, 2, 2], MagMat::Lamp, false));
    blocks.insert([-3, 1, 2], VoxelBlock::solid([-3, 1, 2], MagMat::Tnt, false));
    blocks.insert([-2, 1, 2], VoxelBlock::solid([-2, 1, 2], MagMat::MagnetN, false));
    blocks.insert([-1, 1, 2], VoxelBlock::solid([-1, 1, 2], MagMat::MagnetS, false));
}

fn build_sandbox_sakura(blocks: &mut BTreeMap<[i32; 3], VoxelBlock>) {
    for x in -4i32..=4 {
        for z in -4i32..=4 {
            let mat = if x.abs() <= 1 && z.abs() <= 1 {
                MagMat::StoneBrick
            } else {
                MagMat::Grass
            };
            blocks.insert([x, 0, z], VoxelBlock::solid([x, 0, z], mat, false));
            blocks.insert([x, -1, z], VoxelBlock::solid([x, -1, z], MagMat::Stone, true));
        }
    }
    for [x, z] in [[-2, -2], [2, -2], [-2, 2], [2, 2]] {
        blocks.insert([x, 1, z], VoxelBlock::solid([x, 1, z], MagMat::OakLog, false));
        blocks.insert([x, 2, z], VoxelBlock::solid([x, 2, z], MagMat::OakLog, false));
        for dx in -1..=1 {
            for dz in -1..=1 {
                let p = [x + dx, 3, z + dz];
                blocks.insert(p, VoxelBlock::solid(p, MagMat::Sakura, false));
            }
        }
    }
    blocks.insert([0, 1, 0], VoxelBlock::solid([0, 1, 0], MagMat::Lamp, false));
}

fn build_sandbox_lighthouse(blocks: &mut BTreeMap<[i32; 3], VoxelBlock>) {
    for x in -4i32..=4 {
        for z in -4i32..=4 {
            let shore = x.abs() <= 2 && z.abs() <= 2;
            blocks.insert(
                [x, 0, z],
                VoxelBlock::solid([x, 0, z], if shore { MagMat::StoneBrick } else { MagMat::Water }, false),
            );
            blocks.insert([x, -1, z], VoxelBlock::solid([x, -1, z], MagMat::Stone, true));
        }
    }
    for y in 1..=5 {
        let m = if y % 2 == 1 {
            MagMat::AwningWhite
        } else {
            MagMat::AwningRed
        };
        blocks.insert([0, y, 0], VoxelBlock::solid([0, y, 0], m, false));
    }
    blocks.insert([0, 6, 0], VoxelBlock::solid([0, 6, 0], MagMat::Lamp, false));
    blocks.insert([0, 7, 0], VoxelBlock::solid([0, 7, 0], MagMat::Glass, false));
}

// ============================================================================
// Unit Tests
// ============================================================================
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_levels_and_models_generate() {
        for i in 0..BRIDGE_LEVEL_COUNT {
            let spec = bridge_spec(i);
            assert!(!spec.cubes.is_empty(), "bridge level {i} empty");
            assert!(!spec.gaps.is_empty(), "bridge level {i} has no gaps");
        }
        for i in 0..ISLAND_LEVEL_COUNT {
            let spec = island_spec(i);
            assert!(!spec.base.is_empty(), "island level {i} empty");
        }
        for i in 0..BLUEPRINT_MODEL_COUNT {
            let spec = blueprint_spec(i);
            assert!(!spec.blocks.is_empty(), "blueprint {i} empty");
        }
    }

    #[test]
    fn bridge_wind_blows_plank_but_keeps_stone() {
        let mut s = MagCubeState::default();
        s.load_bridge_level(3); // Lv4 with wind zone at [2,0,0], [3,0,0]
        s.selected_mat = MagMat::Plank;
        assert!(s.place_or_snap([-2, 0, 0], true));
        assert!(s.place_or_snap([-1, 0, 0], true));
        assert!(s.place_or_snap([2, 0, 0], true));
        assert!(s.place_or_snap([3, 0, 0], true));
        assert!(!s.run_bridge_test(), "unanchored plank in wind should fail");
        assert!(!s.blocks.contains_key(&[2, 0, 0]));

        s.selected_mat = MagMat::StoneBrick;
        assert!(s.place_or_snap([2, 0, 0], true));
        assert!(s.place_or_snap([3, 0, 0], true));
        assert!(s.run_bridge_test(), "stone bridge in wind should pass");
        assert!(s.robot.running);
    }

    #[test]
    fn island_polarity_pulse_attracts_iron_into_gap() {
        let mut s = MagCubeState::default();
        s.enter_mode(MagCubeMode::Island);
        s.load_island_level(0);
        assert!(s.blocks.contains_key(&[1, 1, 1]));
        let _ = s.trigger_magnetic_pulse();
        assert!(!s.arcs.is_empty() || s.blocks.contains_key(&[1, 0, 0]));
    }

    #[test]
    fn blueprint_snap_completes_model_and_tracks_combo() {
        let mut s = MagCubeState::default();
        s.enter_mode(MagCubeMode::Blueprint);
        s.load_blueprint_model(1); // 像素小狐狸
        let positions: Vec<[i32; 3]> = s.ghosts.iter().map(|g| g.pos).collect();
        assert!(!positions.is_empty());
        for p in positions {
            assert!(s.snap_blueprint_ghost(p, true));
        }
        assert!(s.won);
        assert!(s.progress.blueprint_done[1]);
        assert!(s.blueprint_combo > 0);
    }

    #[test]
    fn sandbox_place_remove_undo_explode_and_zoom() {
        let mut s = MagCubeState::default();
        s.enter_mode(MagCubeMode::Sandbox);
        let initial = s.blocks.len();
        s.selected_mat = MagMat::Brick;
        assert!(s.place_or_snap([0, 4, 0], true));
        assert_eq!(s.blocks.len(), initial + 1);
        assert!(s.remove_at([0, 4, 0]));
        assert_eq!(s.blocks.len(), initial);
        assert!(s.undo_last());
        assert_eq!(s.blocks.len(), initial + 1);

        // Scatter & reassemble restores positions
        s.toggle_explode();
        assert!(s.exploded);
        s.tick(0.2);
        s.toggle_explode();
        assert!(!s.exploded);
        assert_eq!(s.blocks.len(), initial + 1);

        // Zoom bounds check
        for _ in 0..20 {
            s.zoom_in();
        }
        assert!((s.target_zoom - ZOOM_MIN).abs() < 0.01);
        for _ in 0..20 {
            s.zoom_out();
        }
        assert!((s.target_zoom - ZOOM_MAX).abs() < 0.01);
    }
}
