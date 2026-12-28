//! Pure Rust simulation, destructible multi-cell XPBD vehicle physics,
//! blueprint workshop editor, 10 handcrafted levels + free sandbox, and tests
//! for 「造车大冒险」(Bad Piggies 3D Native).

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const GRID_W: usize = 5;
pub const GRID_H: usize = 3;
pub const CELL_SIZE: f32 = 1.0;
pub const GRAVITY: f32 = -12.5;
pub const FIXED_DT: f32 = 1.0 / 60.0;
pub const SUBSTEPS: usize = 8;
pub const XPBD_ITERS: usize = 8;
pub const LEVEL_COUNT: usize = 11;
pub const SANDBOX_INDEX: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PartKind {
    WoodCrate,
    IronCrate,
    Pilot,
    Wheel,
    PowerWheel,
    Motor,
    Rocket,
    Balloon,
    Fan,
    Wing,
}

impl PartKind {
    pub const ALL: [Self; 10] = [
        Self::WoodCrate,
        Self::IronCrate,
        Self::Pilot,
        Self::Wheel,
        Self::PowerWheel,
        Self::Motor,
        Self::Rocket,
        Self::Balloon,
        Self::Fan,
        Self::Wing,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::WoodCrate => "木箱",
            Self::IronCrate => "铁箱",
            Self::Pilot => "车手",
            Self::Wheel => "车轮",
            Self::PowerWheel => "动力轮",
            Self::Motor => "马达",
            Self::Rocket => "火箭",
            Self::Balloon => "气球",
            Self::Fan => "风扇",
            Self::Wing => "滑翔翼",
        }
    }

    pub fn mass(self) -> f32 {
        match self {
            Self::WoodCrate => 1.0,
            Self::IronCrate => 2.4,
            Self::Pilot => 0.85,
            Self::Wheel => 0.75,
            Self::PowerWheel => 1.15,
            Self::Motor => 1.45,
            Self::Rocket => 0.55,
            Self::Balloon => 0.14,
            Self::Fan => 0.90,
            Self::Wing => 0.42,
        }
    }

    pub fn max_hp(self) -> f32 {
        match self {
            Self::WoodCrate => 100.0,
            Self::IronCrate => 260.0,
            Self::Pilot => 85.0,
            Self::Wheel => 125.0,
            Self::PowerWheel => 145.0,
            Self::Motor => 150.0,
            Self::Rocket => 95.0,
            Self::Balloon => 45.0,
            Self::Fan => 115.0,
            Self::Wing => 78.0,
        }
    }

    pub fn rotatable(self) -> bool {
        matches!(self, Self::Rocket | Self::Fan)
    }

    pub fn is_wheel(self) -> bool {
        matches!(self, Self::Wheel | Self::PowerWheel)
    }

    pub fn is_structural(self) -> bool {
        matches!(self, Self::WoodCrate | Self::IronCrate | Self::Motor)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildTool {
    Place,
    Remove,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BpCameraPreset {
    Follow3D,
    Cinema3D,
    SideBuild,
}

impl BpCameraPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Follow3D => "3D跟车",
            Self::Cinema3D => "3D电影视角",
            Self::SideBuild => "工程侧视",
        }
    }

    pub fn params(self) -> (f32, f32, f32) {
        match self {
            Self::Follow3D => (-0.42, 0.22, 0.92),
            Self::Cinema3D => (-0.54, 0.26, 0.88),
            Self::SideBuild => (-0.22, 0.16, 0.96),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BpSfx {
    Place,
    Remove,
    Rocket,
    Motor,
    BalloonPop,
    Crack,
    Smash,
    Star,
    Victory,
    Fail,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BpSave {
    #[serde(default)]
    pub stars: Vec<u8>,
    #[serde(default)]
    pub best_time_ms: Vec<u32>,
}

impl Default for BpSave {
    fn default() -> Self {
        Self {
            stars: vec![0; LEVEL_COUNT],
            best_time_ms: vec![0; LEVEL_COUNT],
        }
    }
}

impl BpSave {
    pub fn normalized(mut self) -> Self {
        self.stars.resize(LEVEL_COUNT, 0);
        self.best_time_ms.resize(LEVEL_COUNT, 0);
        self
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlacedPart {
    pub col: usize,
    pub row: usize,
    pub kind: PartKind,
    /// 0 = +X right thrust, 1 = +Y up thrust, 2 = -X left, 3 = -Y down
    pub dir: u8,
}

impl PlacedPart {
    pub fn dir_vec(dir: u8) -> [f32; 2] {
        match dir % 4 {
            0 => [1.0, 0.0],
            1 => [0.0, 1.0],
            2 => [-1.0, 0.0],
            _ => [0.0, -1.0],
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct VehicleBlueprint {
    pub parts: Vec<PlacedPart>,
}

impl VehicleBlueprint {
    pub fn part_at(&self, col: usize, row: usize) -> Option<&PlacedPart> {
        self.parts.iter().find(|p| p.col == col && p.row == row)
    }

    pub fn part_at_mut(&mut self, col: usize, row: usize) -> Option<&mut PlacedPart> {
        self.parts.iter_mut().find(|p| p.col == col && p.row == row)
    }

    pub fn used_count(&self, kind: PartKind) -> u8 {
        self.parts.iter().filter(|p| p.kind == kind).count() as u8
    }

    pub fn has_pilot(&self) -> bool {
        self.parts.iter().any(|p| p.kind == PartKind::Pilot)
    }

    pub fn connected_ok(&self) -> bool {
        if self.parts.len() <= 1 {
            return !self.parts.is_empty();
        }
        let mut visited = vec![false; self.parts.len()];
        let mut queue = VecDeque::new();
        visited[0] = true;
        queue.push_back(0usize);
        let mut count = 1usize;
        while let Some(i) = queue.pop_front() {
            let a = &self.parts[i];
            for (j, b) in self.parts.iter().enumerate() {
                if visited[j] {
                    continue;
                }
                let dc = a.col.abs_diff(b.col);
                let dr = a.row.abs_diff(b.row);
                if dc <= 1 && dr <= 1 {
                    visited[j] = true;
                    count += 1;
                    queue.push_back(j);
                }
            }
        }
        count == self.parts.len()
    }
}

#[derive(Clone, Debug)]
pub struct RampSeg {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

#[derive(Clone, Debug)]
pub struct LevelDef {
    pub index: usize,
    pub name: &'static str,
    pub short_name: &'static str,
    pub hint: &'static str,
    pub terrain: Vec<[f32; 2]>,
    pub ramps: Vec<RampSeg>,
    pub start_x: f32,
    pub start_y: f32,
    pub water_y: f32,
    pub goal_x: f32,
    pub goal_y: f32,
    pub stars: Vec<[f32; 2]>,
    pub time_limit: f32,
    pub require_intact: bool,
    pub inventory: Vec<(PartKind, u8)>,
    pub sunset: bool,
}

impl LevelDef {
    pub fn max_count(&self, kind: PartKind) -> u8 {
        if self.index == SANDBOX_INDEX {
            return 99;
        }
        self.inventory
            .iter()
            .find(|(k, _)| *k == kind)
            .map(|(_, c)| *c)
            .unwrap_or(0)
    }
}

pub fn build_levels() -> Vec<LevelDef> {
    let all_inf: Vec<(PartKind, u8)> = PartKind::ALL.into_iter().map(|k| (k, 99)).collect();
    vec![
        // 1. 下坡起步
        LevelDef {
            index: 0,
            name: "第1关 · 下坡起步",
            short_name: "下坡起步",
            hint: "放上车手与前轮，顺坡冲过终点旗",
            terrain: vec![
                [-12.0, 6.2],
                [-4.0, 5.4],
                [2.0, 3.8],
                [10.0, 1.4],
                [18.0, 0.2],
                [28.0, 0.0],
                [36.0, 0.4],
            ],
            ramps: vec![],
            start_x: -0.5,
            start_y: 4.55,
            water_y: -4.2,
            goal_x: 23.0,
            goal_y: 0.1,
            stars: vec![[8.0, 2.9], [14.0, 1.8], [20.5, 1.2]],
            time_limit: 9.0,
            require_intact: false,
            inventory: vec![
                (PartKind::WoodCrate, 3),
                (PartKind::Pilot, 1),
                (PartKind::Wheel, 2),
            ],
            sunset: false,
        },
        // 2. 木桥飞跃
        LevelDef {
            index: 1,
            name: "第2关 · 木桥飞跃",
            short_name: "木桥飞跃",
            hint: "车尾装火箭，冲上木桥拿满三星",
            terrain: vec![
                [-12.0, 4.0],
                [2.0, 3.8],
                [10.0, 1.8],
                [14.5, 1.2],
                [16.0, -5.0],
                [20.5, -5.0],
                [21.8, 0.6],
                [32.0, 0.6],
                [40.0, 1.0],
            ],
            ramps: vec![RampSeg { x0: 13.0, y0: 1.2, x1: 17.2, y1: 2.3 }],
            start_x: -0.5,
            start_y: 3.9,
            water_y: -4.0,
            goal_x: 28.0,
            goal_y: 0.6,
            stars: vec![[9.5, 3.0], [18.2, 3.2], [24.0, 1.8]],
            time_limit: 10.0,
            require_intact: true,
            inventory: vec![
                (PartKind::WoodCrate, 4),
                (PartKind::Pilot, 1),
                (PartKind::Wheel, 2),
                (PartKind::Rocket, 2),
            ],
            sunset: false,
        },
        // 3. 双星峡谷
        LevelDef {
            index: 2,
            name: "第3关 · 双星峡谷",
            short_name: "双星峡谷",
            hint: "装上动力轮与马达，爬上前方土坡",
            terrain: vec![
                [-12.0, 3.0],
                [2.5, 2.8],
                [10.0, 0.8],
                [17.0, 0.8],
                [24.0, 2.8],
                [32.0, 2.8],
                [40.0, 3.0],
            ],
            ramps: vec![],
            start_x: -0.5,
            start_y: 2.9,
            water_y: -4.2,
            goal_x: 29.0,
            goal_y: 2.8,
            stars: vec![[9.0, 2.1], [16.5, 2.0], [23.0, 3.6]],
            time_limit: 11.5,
            require_intact: false,
            inventory: vec![
                (PartKind::WoodCrate, 4),
                (PartKind::Pilot, 1),
                (PartKind::Wheel, 2),
                (PartKind::PowerWheel, 2),
                (PartKind::Motor, 1),
            ],
            sunset: false,
        },
        // 4. 山谷冲刺 (Hero Showcase Level from approved 3D mockups!)
        LevelDef {
            index: 3,
            name: "第4关 · 山谷冲刺",
            short_name: "山谷冲刺",
            hint: "前装马达后装火箭，飞跃木桥拿三星",
            terrain: vec![
                [-12.0, 4.2],
                [2.5, 4.0],
                [9.5, 2.1],
                [14.2, 1.3],
                [16.0, -5.2],
                [20.2, -5.2],
                [21.6, 1.2],
                [27.0, 1.4],
                [34.0, 2.0],
                [42.0, 2.4],
            ],
            ramps: vec![RampSeg { x0: 12.6, y0: 1.4, x1: 16.8, y1: 2.7 }],
            start_x: -0.5,
            start_y: 4.1,
            water_y: -4.2,
            goal_x: 28.5,
            goal_y: 1.6,
            stars: vec![[11.0, 3.1], [18.4, 3.6], [23.8, 2.7]],
            time_limit: 11.0,
            require_intact: false,
            inventory: vec![
                (PartKind::WoodCrate, 4),
                (PartKind::IronCrate, 2),
                (PartKind::Pilot, 1),
                (PartKind::Wheel, 2),
                (PartKind::Motor, 1),
                (PartKind::Rocket, 2),
                (PartKind::Balloon, 1),
            ],
            sunset: false,
        },
        // 5. 火箭爬坡
        LevelDef {
            index: 4,
            name: "第5关 · 火箭爬坡",
            short_name: "火箭爬坡",
            hint: "动力轮配双火箭，一口气冲上高台",
            terrain: vec![
                [-12.0, 1.4],
                [3.0, 1.2],
                [10.0, 1.2],
                [18.0, 4.4],
                [26.0, 6.2],
                [36.0, 6.2],
            ],
            ramps: vec![],
            start_x: -0.5,
            start_y: 1.3,
            water_y: -4.5,
            goal_x: 29.5,
            goal_y: 6.2,
            stars: vec![[11.5, 2.8], [18.5, 5.5], [24.8, 7.2]],
            time_limit: 12.0,
            require_intact: false,
            inventory: vec![
                (PartKind::WoodCrate, 4),
                (PartKind::IronCrate, 1),
                (PartKind::Pilot, 1),
                (PartKind::PowerWheel, 2),
                (PartKind::Motor, 1),
                (PartKind::Rocket, 2),
            ],
            sunset: true,
        },
        // 6. 气球浮空
        LevelDef {
            index: 5,
            name: "第6关 · 气球浮空",
            short_name: "气球浮空",
            hint: "装上气球减重浮空，打开风扇飞过峡谷",
            terrain: vec![
                [-12.0, 3.8],
                [3.5, 3.6],
                [5.5, -5.8],
                [22.5, -5.8],
                [24.5, 1.6],
                [36.0, 1.6],
            ],
            ramps: vec![],
            start_x: -0.5,
            start_y: 3.7,
            water_y: -4.4,
            goal_x: 28.5,
            goal_y: 1.6,
            stars: vec![[10.0, 5.1], [15.5, 5.3], [21.5, 4.6]],
            time_limit: 16.0,
            require_intact: true,
            inventory: vec![
                (PartKind::WoodCrate, 3),
                (PartKind::Pilot, 1),
                (PartKind::Wheel, 2),
                (PartKind::Fan, 2),
                (PartKind::Balloon, 2),
            ],
            sunset: true,
        },
        // 7. 断崖滑翔
        LevelDef {
            index: 6,
            name: "第7关 · 断崖滑翔",
            short_name: "断崖滑翔",
            hint: "木板起跳后借滑翔翼稳稳飞过远崖",
            terrain: vec![
                [-12.0, 5.8],
                [4.0, 5.4],
                [10.0, 3.4],
                [12.0, -5.6],
                [18.8, -5.6],
                [20.4, 0.8],
                [30.0, 0.1],
                [36.0, 0.2],
            ],
            ramps: vec![RampSeg { x0: 8.2, y0: 4.0, x1: 12.8, y1: 5.2 }],
            start_x: -0.5,
            start_y: 5.5,
            water_y: -4.4,
            goal_x: 28.5,
            goal_y: 0.8,
            stars: vec![[14.5, 5.0], [18.4, 4.0], [25.0, 2.0]],
            time_limit: 11.0,
            require_intact: false,
            inventory: vec![
                (PartKind::WoodCrate, 3),
                (PartKind::Pilot, 1),
                (PartKind::Wheel, 2),
                (PartKind::Rocket, 2),
                (PartKind::Wing, 2),
            ],
            sunset: false,
        },
        // 8. 乱石险坡
        LevelDef {
            index: 7,
            name: "第8关 · 乱石险坡",
            short_name: "乱石险坡",
            hint: "铁箱护住底盘与车手，稳过起伏险坡",
            terrain: vec![
                [-12.0, 3.8],
                [3.0, 3.6],
                [7.0, 2.4],
                [10.0, 3.0],
                [13.0, 1.8],
                [16.0, 2.3],
                [19.5, 1.6],
                [23.0, 1.7],
                [27.0, 0.8],
                [36.0, 0.8],
            ],
            ramps: vec![],
            start_x: -0.5,
            start_y: 3.7,
            water_y: -4.4,
            goal_x: 30.5,
            goal_y: 0.8,
            stars: vec![[10.0, 4.1], [16.0, 3.7], [23.0, 2.9]],
            time_limit: 13.0,
            require_intact: true,
            inventory: vec![
                (PartKind::WoodCrate, 3),
                (PartKind::IronCrate, 3),
                (PartKind::Pilot, 1),
                (PartKind::PowerWheel, 2),
                (PartKind::Motor, 1),
                (PartKind::Rocket, 1),
            ],
            sunset: true,
        },
        // 9. 极限过谷
        LevelDef {
            index: 8,
            name: "第9关 · 极限过谷",
            short_name: "极限过谷",
            hint: "结合动力轮、火箭与气球穿越双段谷地",
            terrain: vec![
                [-12.0, 3.6],
                [3.0, 3.4],
                [9.0, 1.4],
                [11.0, -5.2],
                [15.0, -5.2],
                [16.6, 1.2],
                [21.0, 1.2],
                [27.0, 4.0],
                [37.0, 4.0],
            ],
            ramps: vec![RampSeg { x0: 7.4, y0: 1.6, x1: 11.4, y1: 2.7 }],
            start_x: -0.5,
            start_y: 3.5,
            water_y: -4.4,
            goal_x: 31.0,
            goal_y: 4.0,
            stars: vec![[13.2, 3.4], [19.5, 2.8], [26.8, 5.1]],
            time_limit: 14.0,
            require_intact: false,
            inventory: vec![
                (PartKind::WoodCrate, 4),
                (PartKind::IronCrate, 2),
                (PartKind::Pilot, 1),
                (PartKind::Wheel, 2),
                (PartKind::PowerWheel, 2),
                (PartKind::Motor, 1),
                (PartKind::Rocket, 2),
                (PartKind::Balloon, 1),
                (PartKind::Fan, 1),
                (PartKind::Wing, 1),
            ],
            sunset: true,
        },
        // 10. 终极飞跃
        LevelDef {
            index: 9,
            name: "第10关 · 终极飞跃",
            short_name: "终极飞跃",
            hint: "全零件开放，打造你的最强海岸战车",
            terrain: vec![
                [-12.0, 4.8],
                [3.0, 4.5],
                [10.0, 2.2],
                [14.0, 1.8],
                [16.0, -5.8],
                [24.5, -5.8],
                [26.2, 2.2],
                [32.0, 2.6],
                [41.0, 3.4],
            ],
            ramps: vec![RampSeg { x0: 11.8, y0: 1.9, x1: 16.4, y1: 3.5 }],
            start_x: -0.5,
            start_y: 4.6,
            water_y: -4.4,
            goal_x: 35.0,
            goal_y: 2.9,
            stars: vec![[15.0, 4.4], [21.2, 5.2], [29.2, 3.8]],
            time_limit: 14.0,
            require_intact: false,
            inventory: vec![
                (PartKind::WoodCrate, 5),
                (PartKind::IronCrate, 3),
                (PartKind::Pilot, 1),
                (PartKind::Wheel, 2),
                (PartKind::PowerWheel, 2),
                (PartKind::Motor, 1),
                (PartKind::Rocket, 2),
                (PartKind::Balloon, 2),
                (PartKind::Fan, 2),
                (PartKind::Wing, 2),
            ],
            sunset: false,
        },
        // 11. 自由沙盒
        LevelDef {
            index: SANDBOX_INDEX,
            name: "自由沙盒 · 无限拼装",
            short_name: "自由沙盒",
            hint: "全零件无限数量，自由测试推进与碰撞",
            terrain: vec![
                [-12.0, 3.8],
                [3.5, 3.6],
                [11.0, 1.4],
                [18.0, 1.4],
                [24.0, 3.0],
                [31.0, 1.4],
                [44.0, 1.4],
            ],
            ramps: vec![RampSeg { x0: 14.0, y0: 1.4, x1: 18.2, y1: 2.7 }],
            start_x: -0.5,
            start_y: 3.7,
            water_y: -4.2,
            goal_x: 38.0,
            goal_y: 1.4,
            stars: vec![[12.0, 3.0], [20.5, 3.9], [30.0, 2.9]],
            time_limit: 30.0,
            require_intact: false,
            inventory: all_inf,
            sunset: false,
        },
    ]
}

#[derive(Clone, Debug)]
pub struct SimCell {
    pub col: usize,
    pub row: usize,
    pub kind: PartKind,
    pub dir: u8,
    pub pos: [f32; 2],
    pub prev_pos: [f32; 2],
    pub inv_mass: f32,
    pub radius: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub damaged: bool,
    pub broken: bool,
    pub rot: f32,
    pub wheel_spin: f32,
    pub susp_compress: f32,
    pub rocket_fuel: f32,
    pub rocket_firing: bool,
    pub balloon_attached: bool,
    pub fan_on: bool,
    pub grounded: bool,
}

#[derive(Clone, Debug)]
pub struct SimLink {
    pub a: usize,
    pub b: usize,
    pub rest_len: f32,
    pub compliance: f32,
    pub broken: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BpParticleKind {
    Flame,
    Smoke,
    WoodChip,
    Spark,
    StarBurst,
    Dust,
}

#[derive(Clone, Debug)]
pub struct BpParticle {
    pub pos: [f32; 3],
    pub vel: [f32; 3],
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub kind: BpParticleKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BpFailReason {
    FellInValley,
    PilotLost,
    Stuck,
}

impl BpFailReason {
    pub fn label(self) -> &'static str {
        match self {
            Self::FellInValley => "载具掉进峡谷，再试一次",
            Self::PilotLost => "车手脱离坠落，加强保护",
            Self::Stuck => "未能抵达终点，检查动力",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimOutcome {
    Running,
    Victory,
    Failed(BpFailReason),
}

#[derive(Clone, Debug)]
pub struct BpSimState {
    pub cells: Vec<SimCell>,
    pub links: Vec<SimLink>,
    pub particles: Vec<BpParticle>,
    pub stars_collected: Vec<bool>,
    pub motor_dir: i8,
    pub fans_on: bool,
    pub rockets_started: bool,
    pub balloons_released: bool,
    pub elapsed: f32,
    pub broken_count: u32,
    pub outcome: SimOutcome,
    pub earned_stars: u8,
    pub time_ok: bool,
    pub intact_ok: bool,
    rng_state: u32,
}

impl BpSimState {
    fn next_rand(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x & 0xFFFF) as f32 / 65535.0
    }

    pub fn has_rockets(&self) -> bool {
        self.cells.iter().any(|c| c.kind == PartKind::Rocket)
    }

    pub fn rockets_ready(&self) -> bool {
        self.cells
            .iter()
            .any(|c| c.kind == PartKind::Rocket && !c.broken && c.rocket_fuel > 0.05 && !c.rocket_firing)
    }

    pub fn rockets_firing(&self) -> bool {
        self.cells
            .iter()
            .any(|c| c.kind == PartKind::Rocket && !c.broken && c.rocket_firing && c.rocket_fuel > 0.02)
    }

    pub fn has_motor_drive(&self) -> bool {
        let has_pw = self.cells.iter().any(|c| c.kind == PartKind::PowerWheel && !c.broken);
        let has_m = self.cells.iter().any(|c| c.kind == PartKind::Motor && !c.broken);
        let has_w = self.cells.iter().any(|c| c.kind.is_wheel() && !c.broken);
        has_pw || (has_m && has_w)
    }

    pub fn has_fans(&self) -> bool {
        self.cells.iter().any(|c| c.kind == PartKind::Fan && !c.broken)
    }

    pub fn has_balloons(&self) -> bool {
        self.cells
            .iter()
            .any(|c| c.kind == PartKind::Balloon && c.balloon_attached)
    }

    pub fn stars_count(&self) -> usize {
        self.stars_collected.iter().filter(|&&b| b).count()
    }

    pub fn vehicle_center(&self) -> [f32; 2] {
        if let Some(p) = self.cells.iter().find(|c| c.kind == PartKind::Pilot) {
            return p.pos;
        }
        let mut sx = 0.0;
        let mut sy = 0.0;
        let mut n = 0.0;
        for c in &self.cells {
            if !c.broken {
                sx += c.pos[0];
                sy += c.pos[1];
                n += 1.0;
            }
        }
        if n > 0.0 { [sx / n, sy / n] } else { [0.0, 4.0] }
    }

    /// Estimate primary vehicle pitch angle from horizontal grid pairs.
    pub fn vehicle_angle(&self) -> f32 {
        let mut sum_sin = 0.0;
        let mut sum_cos = 0.0;
        for i in 0..self.cells.len() {
            for j in (i + 1)..self.cells.len() {
                let a = &self.cells[i];
                let b = &self.cells[j];
                if a.row == b.row && a.col != b.col && !a.broken && !b.broken {
                    let sign = if b.col > a.col { 1.0 } else { -1.0 };
                    let dx = (b.pos[0] - a.pos[0]) * sign;
                    let dy = (b.pos[1] - a.pos[1]) * sign;
                    let len = (dx * dx + dy * dy).sqrt();
                    if len > 0.2 {
                        sum_cos += dx / len;
                        sum_sin += dy / len;
                    }
                }
            }
        }
        if sum_cos * sum_cos + sum_sin * sum_sin > 1e-4 {
            sum_sin.atan2(sum_cos)
        } else {
            0.0
        }
    }
}

pub struct BadPiggiesGame {
    pub levels: Vec<LevelDef>,
    pub level_idx: usize,
    pub blueprint: VehicleBlueprint,
    pub undo_stack: Vec<VehicleBlueprint>,
    pub selected_part: PartKind,
    pub selected_dir: u8,
    pub tool: BuildTool,
    pub sim: Option<BpSimState>,
    pub level_drawer_open: bool,
    pub hover_cell: Option<(usize, usize)>,
    pub save: BpSave,
    pub save_dirty: bool,
    pub ui_dirty: bool,
    pub toast: Option<(String, f32)>,
    pub sfx_queue: VecDeque<BpSfx>,
    pub anim_time: f32,
    pub cam_preset: BpCameraPreset,
    pub cam_yaw: f32,
    pub cam_pitch: f32,
    pub cam_zoom: f32,
    pub cam_target_yaw: f32,
    pub cam_target_pitch: f32,
    pub cam_target_zoom: f32,
    pub cam_follow_x: f32,
    pub cam_follow_y: f32,
    pub cam_manual_orbit: bool,
    accumulator: f32,
}

impl BadPiggiesGame {
    pub fn new(save: BpSave) -> Self {
        let levels = build_levels();
        let (y, p, z) = BpCameraPreset::SideBuild.params();
        let mut g = Self {
            levels,
            level_idx: 0,
            blueprint: VehicleBlueprint::default(),
            undo_stack: Vec::new(),
            selected_part: PartKind::Pilot,
            selected_dir: 0,
            tool: BuildTool::Place,
            sim: None,
            level_drawer_open: false,
            hover_cell: None,
            save: save.normalized(),
            save_dirty: false,
            ui_dirty: true,
            toast: None,
            sfx_queue: VecDeque::new(),
            anim_time: 0.0,
            cam_preset: BpCameraPreset::SideBuild,
            cam_yaw: y,
            cam_pitch: p,
            cam_zoom: z,
            cam_target_yaw: y,
            cam_target_pitch: p,
            cam_target_zoom: z,
            cam_follow_x: 2.0,
            cam_follow_y: 4.5,
            cam_manual_orbit: false,
            accumulator: 0.0,
        };
        g.load_level(0);
        g
    }

    pub fn level(&self) -> &LevelDef {
        &self.levels[self.level_idx]
    }

    pub fn is_simulating(&self) -> bool {
        self.sim.is_some()
    }

    pub fn is_sunset_level(&self) -> bool {
        self.level().sunset
    }

    pub fn remaining_count(&self, kind: PartKind) -> u8 {
        let max = self.level().max_count(kind);
        if max >= 99 {
            return 99;
        }
        max.saturating_sub(self.blueprint.used_count(kind))
    }

    pub fn terrain_y_at(&self, x: f32) -> f32 {
        let t = &self.level().terrain;
        for w in t.windows(2) {
            if x >= w[0][0] && x <= w[1][0] && (w[1][0] - w[0][0]).abs() > 1e-4 {
                let f = ((x - w[0][0]) / (w[1][0] - w[0][0])).clamp(0.0, 1.0);
                return w[0][1] + (w[1][1] - w[0][1]) * f;
            }
        }
        self.level().start_y
    }

    pub fn grid_origin(&self) -> [f32; 2] {
        let lvl = self.level();
        // Lift row 0 wheels cleanly above the highest slope point under the start pad so nothing clips into dirt!
        let left_y = self.terrain_y_at(lvl.start_x - 1.0);
        let right_y = self.terrain_y_at(lvl.start_x + 1.0);
        let base_y = lvl.start_y.max(left_y).max(right_y);
        [lvl.start_x - 2.0 * CELL_SIZE, base_y + 0.62]
    }

    pub fn cell_world_pos(&self, col: usize, row: usize) -> [f32; 2] {
        let o = self.grid_origin();
        [o[0] + col as f32 * CELL_SIZE, o[1] + row as f32 * CELL_SIZE]
    }

    pub fn load_level(&mut self, index: usize) {
        let idx = index.min(self.levels.len() - 1);
        self.level_idx = idx;
        self.sim = None;
        self.undo_stack.clear();
        self.blueprint = VehicleBlueprint::default();
        self.tool = BuildTool::Place;
        self.selected_dir = 0;
        self.level_drawer_open = false;
        self.hover_cell = None;
        self.seed_starter(idx);
        self.selected_part = self.pick_default_part();
        let lvl = &self.levels[idx];
        self.cam_follow_x = lvl.start_x + 2.6;
        self.cam_follow_y = lvl.start_y + 1.2;
        self.set_camera_preset(BpCameraPreset::SideBuild);
        self.snap_camera_to_target();
        self.ui_dirty = true;
    }

    fn seed_starter(&mut self, idx: usize) {
        if idx == 0 {
            self.blueprint.parts = vec![
                PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::Wheel, dir: 0 },
            ];
        } else if idx == 3 {
            // Level 4 hero showcase starts with compact frame ready for final customization
            self.blueprint.parts = vec![
                PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 3, row: 1, kind: PartKind::Motor, dir: 0 },
                PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::Wheel, dir: 0 },
                PlacedPart { col: 3, row: 0, kind: PartKind::Wheel, dir: 0 },
            ];
        }
    }

    fn pick_default_part(&self) -> PartKind {
        if self.remaining_count(PartKind::Pilot) > 0 {
            return PartKind::Pilot;
        }
        if self.remaining_count(PartKind::Wheel) > 0 {
            return PartKind::Wheel;
        }
        if self.remaining_count(PartKind::PowerWheel) > 0 {
            return PartKind::PowerWheel;
        }
        if self.remaining_count(PartKind::Rocket) > 0 {
            return PartKind::Rocket;
        }
        for &(k, _) in &self.level().inventory {
            if self.remaining_count(k) > 0 {
                return k;
            }
        }
        PartKind::WoodCrate
    }

    pub fn set_camera_preset(&mut self, preset: BpCameraPreset) {
        self.cam_preset = preset;
        let (y, p, z) = preset.params();
        self.cam_target_yaw = y;
        self.cam_target_pitch = p;
        self.cam_target_zoom = z;
        self.cam_manual_orbit = false;
        self.ui_dirty = true;
    }

    pub fn orbit_by(&mut self, dyaw: f32, dpitch: f32) {
        let lim = if self.is_simulating() { std::f32::consts::PI } else { 1.35 };
        self.cam_target_yaw = (self.cam_target_yaw + dyaw).clamp(-lim, lim);
        self.cam_target_pitch = (self.cam_target_pitch + dpitch).clamp(0.05, 0.88);
        self.cam_manual_orbit = true;
    }

    pub fn zoom_by(&mut self, factor: f32) {
        self.cam_target_zoom = (self.cam_target_zoom * factor).clamp(0.52, 1.65);
    }

    pub fn reset_camera(&mut self) {
        self.set_camera_preset(if self.is_simulating() {
            BpCameraPreset::Follow3D
        } else {
            BpCameraPreset::SideBuild
        });
    }

    pub fn snap_camera_to_target(&mut self) {
        self.cam_yaw = self.cam_target_yaw;
        self.cam_pitch = self.cam_target_pitch;
        self.cam_zoom = self.cam_target_zoom;
    }

    pub fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), 1.9));
        self.ui_dirty = true;
    }

    fn push_undo(&mut self) {
        self.undo_stack.push(self.blueprint.clone());
        if self.undo_stack.len() > 48 {
            self.undo_stack.remove(0);
        }
    }

    pub fn undo(&mut self) -> bool {
        if self.is_simulating() {
            return false;
        }
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.blueprint = prev;
        self.sfx_queue.push_back(BpSfx::Remove);
        self.ui_dirty = true;
        true
    }

    pub fn clear_blueprint(&mut self) {
        if self.is_simulating() || self.blueprint.parts.is_empty() {
            return;
        }
        self.push_undo();
        self.blueprint.parts.clear();
        self.sfx_queue.push_back(BpSfx::Remove);
        self.ui_dirty = true;
    }

    pub fn select_part(&mut self, kind: PartKind) {
        self.selected_part = kind;
        self.tool = BuildTool::Place;
        self.ui_dirty = true;
    }

    pub fn toggle_remove_tool(&mut self) {
        self.tool = if self.tool == BuildTool::Remove {
            BuildTool::Place
        } else {
            BuildTool::Remove
        };
        self.ui_dirty = true;
    }

    pub fn rotate_selected_dir(&mut self) {
        self.selected_dir = (self.selected_dir + 1) % 4;
        if let Some((c, r)) = self.hover_cell {
            let _ = self.rotate_at(c, r);
        }
        self.ui_dirty = true;
    }

    pub fn rotate_at(&mut self, col: usize, row: usize) -> bool {
        if self.is_simulating() {
            return false;
        }
        if let Some(p) = self.blueprint.part_at(col, row) {
            if !p.kind.rotatable() {
                return false;
            }
            self.push_undo();
            if let Some(pm) = self.blueprint.part_at_mut(col, row) {
                pm.dir = (pm.dir + 1) % 4;
            }
            self.sfx_queue.push_back(BpSfx::Place);
            self.ui_dirty = true;
            return true;
        }
        false
    }

    pub fn place_part(&mut self, col: usize, row: usize, kind: PartKind, dir: u8) -> bool {
        if self.is_simulating() || col >= GRID_W || row >= GRID_H {
            return false;
        }
        if let Some(existing) = self.blueprint.part_at(col, row) {
            if existing.kind == kind {
                if kind.rotatable() {
                    return self.rotate_at(col, row);
                }
                return false;
            }
        }
        if self.remaining_count(kind) == 0 {
            self.set_toast(format!("{}已用完", kind.label()));
            return false;
        }
        self.push_undo();
        self.blueprint.parts.retain(|p| !(p.col == col && p.row == row));
        self.blueprint.parts.push(PlacedPart {
            col,
            row,
            kind,
            dir: if kind.rotatable() { dir % 4 } else { 0 },
        });
        if self.remaining_count(kind) == 0 {
            self.selected_part = self.pick_default_part();
        }
        self.sfx_queue.push_back(BpSfx::Place);
        self.ui_dirty = true;
        true
    }

    /// Used when dragging a finger across the blueprint grid: paints empty cells without deleting already-placed parts.
    pub fn place_or_paint_cell(&mut self, col: usize, row: usize) -> bool {
        if self.is_simulating() || self.level_drawer_open || col >= GRID_W || row >= GRID_H {
            return false;
        }
        self.hover_cell = Some((col, row));
        match self.tool {
            BuildTool::Remove => self.remove_at(col, row),
            BuildTool::Place => {
                if self.blueprint.part_at(col, row).is_some() {
                    return false;
                }
                self.place_part(col, row, self.selected_part, self.selected_dir)
            }
        }
    }

    pub fn remove_at(&mut self, col: usize, row: usize) -> bool {
        if self.is_simulating() {
            return false;
        }
        let before = self.blueprint.parts.len();
        let copy = self.blueprint.clone();
        self.blueprint.parts.retain(|p| !(p.col == col && p.row == row));
        if self.blueprint.parts.len() != before {
            self.undo_stack.push(copy);
            if self.undo_stack.len() > 48 {
                self.undo_stack.remove(0);
            }
            self.sfx_queue.push_back(BpSfx::Remove);
            self.ui_dirty = true;
            true
        } else {
            false
        }
    }

    pub fn click_grid_cell(&mut self, col: usize, row: usize) {
        if self.is_simulating() || self.level_drawer_open {
            return;
        }
        self.hover_cell = Some((col, row));
        match self.tool {
            BuildTool::Remove => {
                self.remove_at(col, row);
            }
            BuildTool::Place => {
                if let Some(p) = self.blueprint.part_at(col, row) {
                    if p.kind == self.selected_part && p.kind.rotatable() {
                        self.rotate_at(col, row);
                        return;
                    }
                    if p.kind == self.selected_part {
                        self.remove_at(col, row);
                        return;
                    }
                }
                self.place_part(col, row, self.selected_part, self.selected_dir);
            }
        }
    }

    pub fn start_sim(&mut self) -> bool {
        if !self.blueprint.has_pilot() {
            self.set_toast("请先放上绿色车手");
            return false;
        }
        if !self.blueprint.connected_ok() {
            self.set_toast("零件必须相邻连接成车架");
            return false;
        }
        self.level_drawer_open = false;
        self.hover_cell = None;
        let lvl = self.level();
        let stars_collected = vec![false; lvl.stars.len()];

        let cells: Vec<SimCell> = self
            .blueprint
            .parts
            .iter()
            .map(|p| {
                let pos = self.cell_world_pos(p.col, p.row);
                let hp = p.kind.max_hp();
                SimCell {
                    col: p.col,
                    row: p.row,
                    kind: p.kind,
                    dir: p.dir,
                    pos,
                    prev_pos: pos,
                    inv_mass: 1.0 / p.kind.mass(),
                    radius: if p.kind.is_wheel() { 0.54 } else { 0.48 },
                    hp,
                    max_hp: hp,
                    damaged: false,
                    broken: false,
                    rot: 0.0,
                    wheel_spin: 0.0,
                    susp_compress: 0.0,
                    rocket_fuel: 3.6,
                    rocket_firing: false,
                    balloon_attached: p.kind == PartKind::Balloon,
                    fan_on: false,
                    grounded: false,
                }
            })
            .collect();

        // Build stiff multi-hop truss links between nearby cells in the 5x3 grid
        let mut links = Vec::new();
        for i in 0..cells.len() {
            for j in (i + 1)..cells.len() {
                let dc = cells[i].col.abs_diff(cells[j].col) as f32;
                let dr = cells[i].row.abs_diff(cells[j].row) as f32;
                let d2 = dc * dc + dr * dr;
                if d2 <= 4.1 {
                    let rest = d2.sqrt() * CELL_SIZE;
                    let is_soft = (cells[i].kind == PartKind::Balloon || cells[j].kind == PartKind::Balloon)
                        || (cells[i].kind.is_wheel() || cells[j].kind.is_wheel());
                    links.push(SimLink {
                        a: i,
                        b: j,
                        rest_len: rest,
                        compliance: if is_soft { 1.4e-4 } else { 2.0e-5 },
                        broken: false,
                    });
                }
            }
        }

        let center = cells
            .iter()
            .find(|c| c.kind == PartKind::Pilot)
            .map(|c| c.pos)
            .unwrap_or([lvl.start_x, lvl.start_y + 1.0]);
        self.cam_follow_x = center[0] + 1.5;
        self.cam_follow_y = center[1];
        self.accumulator = 0.0;
        let auto_motor = cells.iter().any(|c| c.kind == PartKind::Motor || c.kind == PartKind::PowerWheel);
        let auto_fan = cells.iter().any(|c| c.kind == PartKind::Fan);
        let mut cells = cells;
        if auto_fan {
            for c in &mut cells {
                if c.kind == PartKind::Fan {
                    c.fan_on = true;
                }
            }
        }
        self.sim = Some(BpSimState {
            cells,
            links,
            particles: Vec::new(),
            stars_collected,
            motor_dir: if auto_motor { 1 } else { 0 },
            fans_on: auto_fan,
            rockets_started: false,
            balloons_released: false,
            elapsed: 0.0,
            broken_count: 0,
            outcome: SimOutcome::Running,
            earned_stars: 0,
            time_ok: false,
            intact_ok: true,
            rng_state: 0x9E37_79B9,
        });
        self.set_camera_preset(BpCameraPreset::Follow3D);
        self.ui_dirty = true;
        true
    }

    pub fn stop_sim(&mut self) {
        self.sim = None;
        self.accumulator = 0.0;
        let (sx, sy) = {
            let lvl = self.level();
            (lvl.start_x + 2.6, lvl.start_y + 1.2)
        };
        self.cam_follow_x = sx;
        self.cam_follow_y = sy;
        self.set_camera_preset(BpCameraPreset::SideBuild);
        self.ui_dirty = true;
    }

    pub fn trigger_rockets(&mut self) {
        if let Some(sim) = &mut self.sim {
            let mut fired = false;
            for c in &mut sim.cells {
                if c.kind == PartKind::Rocket && !c.broken && c.rocket_fuel > 0.02 && !c.rocket_firing {
                    c.rocket_firing = true;
                    fired = true;
                }
            }
            if fired {
                sim.rockets_started = true;
                self.sfx_queue.push_back(BpSfx::Rocket);
                self.ui_dirty = true;
            }
        }
    }

    pub fn toggle_motor(&mut self) {
        if let Some(sim) = &mut self.sim {
            sim.motor_dir = if sim.motor_dir == 1 { 0 } else { 1 };
            if sim.motor_dir != 0 {
                self.sfx_queue.push_back(BpSfx::Motor);
            }
            self.ui_dirty = true;
        }
    }

    pub fn set_motor_drive(&mut self, dir: i8) {
        if let Some(sim) = &mut self.sim {
            if sim.motor_dir != dir {
                sim.motor_dir = dir;
                if dir != 0 {
                    self.sfx_queue.push_back(BpSfx::Motor);
                }
            }
        }
    }

    pub fn toggle_fans(&mut self) {
        if let Some(sim) = &mut self.sim {
            sim.fans_on = !sim.fans_on;
            let on = sim.fans_on;
            for c in &mut sim.cells {
                if c.kind == PartKind::Fan && !c.broken {
                    c.fan_on = on;
                }
            }
            if on {
                self.sfx_queue.push_back(BpSfx::Motor);
            }
            self.ui_dirty = true;
        }
    }

    pub fn release_balloons(&mut self) {
        if let Some(sim) = &mut self.sim {
            let mut released = false;
            for (ci, c) in sim.cells.iter_mut().enumerate() {
                if c.kind == PartKind::Balloon && c.balloon_attached {
                    c.balloon_attached = false;
                    released = true;
                    for link in &mut sim.links {
                        if link.a == ci || link.b == ci {
                            link.broken = true;
                        }
                    }
                }
            }
            if released {
                sim.balloons_released = true;
                self.sfx_queue.push_back(BpSfx::BalloonPop);
                self.ui_dirty = true;
            }
        }
    }

    pub fn advance(&mut self, dt_secs: f32) {
        self.anim_time += dt_secs;
        let k = 1.0 - (-8.0 * dt_secs).exp();
        self.cam_yaw += (self.cam_target_yaw - self.cam_yaw) * k;
        self.cam_pitch += (self.cam_target_pitch - self.cam_pitch) * k;
        self.cam_zoom += (self.cam_target_zoom - self.cam_zoom) * k;

        if let Some(sim) = &self.sim {
            let c = sim.vehicle_center();
            let look_ahead = if self.cam_preset == BpCameraPreset::Follow3D { 2.6 } else { 1.4 };
            self.cam_follow_x += (c[0] + look_ahead - self.cam_follow_x) * (1.0 - (-5.5 * dt_secs).exp());
            self.cam_follow_y += (c[1] + 0.5 - self.cam_follow_y) * (1.0 - (-4.5 * dt_secs).exp());
        } else {
            let lvl = self.level();
            let tx = lvl.start_x + 2.6;
            let ty = lvl.start_y + 1.2;
            self.cam_follow_x += (tx - self.cam_follow_x) * k;
            self.cam_follow_y += (ty - self.cam_follow_y) * k;
        }

        if let Some((_, timer)) = &mut self.toast {
            *timer -= dt_secs;
            if *timer <= 0.0 {
                self.toast = None;
                self.ui_dirty = true;
            }
        }
        if self.sim.is_none() {
            return;
        }
        self.accumulator += dt_secs.min(0.08);
        while self.accumulator >= FIXED_DT {
            self.accumulator -= FIXED_DT;
            self.step_fixed(FIXED_DT);
        }
    }

    pub fn step_fixed(&mut self, dt: f32) {
        let lvl_idx = self.level_idx;
        let terrain = self.levels[lvl_idx].terrain.clone();
        let ramps = self.levels[lvl_idx].ramps.clone();
        let water_y = self.levels[lvl_idx].water_y;
        let goal_x = self.levels[lvl_idx].goal_x;
        let goal_y = self.levels[lvl_idx].goal_y;
        let star_positions = self.levels[lvl_idx].stars.clone();
        let time_limit = self.levels[lvl_idx].time_limit;
        let require_intact = self.levels[lvl_idx].require_intact;

        let Some(sim) = self.sim.as_mut() else {
            return;
        };

        // Update particles even after victory/fail
        for p in &mut sim.particles {
            p.life += dt;
            if matches!(p.kind, BpParticleKind::WoodChip | BpParticleKind::Spark) {
                p.vel[1] += GRAVITY * 0.75 * dt;
            } else if matches!(p.kind, BpParticleKind::Smoke | BpParticleKind::Flame) {
                p.vel[1] += 2.2 * dt;
                p.size += 0.35 * dt;
            }
            p.pos[0] += p.vel[0] * dt;
            p.pos[1] += p.vel[1] * dt;
            p.pos[2] += p.vel[2] * dt;
        }
        sim.particles.retain(|p| p.life < p.max_life);

        if sim.outcome != SimOutcome::Running {
            return;
        }

        sim.elapsed += dt;
        let vehicle_angle = sim.vehicle_angle();
        let (ang_s, ang_c) = vehicle_angle.sin_cos();
        let has_motor = sim.cells.iter().any(|c| c.kind == PartKind::Motor && !c.broken);
        let dt_sub = dt / SUBSTEPS as f32;
        let inv_dt2 = 1.0 / (dt_sub * dt_sub);

        let mut cracked_any = false;
        let mut smashed_any = false;
        let mut spawn_fx: Vec<(BpParticleKind, [f32; 2], [f32; 2])> = Vec::new();

        for _sub in 0..SUBSTEPS {
            for c in &mut sim.cells {
                c.grounded = false;
                c.susp_compress *= 0.85;
            }

            // Integrate forces & positions
            for c in &mut sim.cells {
                let vx = (c.pos[0] - c.prev_pos[0]) * 0.9999;
                let vy = (c.pos[1] - c.prev_pos[1]) * 0.9999;
                let mut ax = 0.0_f32;
                let mut ay = GRAVITY;

                // Balloon continuous upward helium buoyancy with realistic air drag
                if c.kind == PartKind::Balloon {
                    let vy_cur = vy / dt_sub;
                    if c.balloon_attached {
                        let lift_force = 35.5;
                        ay += lift_force * c.inv_mass - vy_cur * 14.0;
                    } else {
                        ay = 6.5 - vy_cur * 2.0;
                    }
                }

                // Wing aerodynamic lift proportional to forward airspeed
                if c.kind == PartKind::Wing && !c.broken {
                    let speed_x = (vx / dt_sub).max(0.0);
                    let lift = (speed_x * 1.95).min(16.0);
                    ay += lift;
                    // Damp downward fall
                    let speed_y = vy / dt_sub;
                    if speed_y < 0.0 {
                        ay -= speed_y * 1.35;
                    }
                }

                // Rocket booster thrust along rotated direction
                if c.kind == PartKind::Rocket && !c.broken && c.rocket_firing && c.rocket_fuel > 0.0 {
                    c.rocket_fuel = (c.rocket_fuel - dt_sub).max(0.0);
                    let ld = PlacedPart::dir_vec(c.dir);
                    let wx = ld[0] * ang_c - ld[1] * ang_s;
                    let wy = ld[0] * ang_s + ld[1] * ang_c;
                    let thrust = 22.5;
                    ax += wx * thrust;
                    ay += wy * thrust;
                    if _sub == 0 {
                        spawn_fx.push((BpParticleKind::Flame, [c.pos[0] - wx * 0.52, c.pos[1] - wy * 0.52], [-wx * 6.5, -wy * 6.5]));
                        spawn_fx.push((BpParticleKind::Smoke, [c.pos[0] - wx * 0.68, c.pos[1] - wy * 0.68], [-wx * 3.0, -wy * 2.5 + 1.1]));
                    }
                    if c.rocket_fuel <= 0.0 {
                        c.rocket_firing = false;
                    }
                }

                // Fan continuous thrust
                if c.kind == PartKind::Fan && !c.broken && c.fan_on {
                    let ld = PlacedPart::dir_vec(c.dir);
                    let wx = ld[0] * ang_c - ld[1] * ang_s;
                    let wy = ld[0] * ang_s + ld[1] * ang_c;
                    let thrust = 14.5;
                    ax += wx * thrust;
                    ay += wy * thrust;
                }

                c.prev_pos = c.pos;
                c.pos[0] += vx + ax * dt_sub * dt_sub;
                c.pos[1] += vy + ay * dt_sub * dt_sub;
                c.rot = vehicle_angle;
            }

            // XPBD constraint solve
            for _iter in 0..XPBD_ITERS {
                for li in 0..sim.links.len() {
                    if sim.links[li].broken {
                        continue;
                    }
                    let a = sim.links[li].a;
                    let b = sim.links[li].b;
                    let pa = sim.cells[a].pos;
                    let pb = sim.cells[b].pos;
                    let dx = pb[0] - pa[0];
                    let dy = pb[1] - pa[1];
                    let d = (dx * dx + dy * dy).sqrt();
                    if d < 1e-5 {
                        continue;
                    }
                    let wa = sim.cells[a].inv_mass;
                    let wb = sim.cells[b].inv_mass;
                    let alpha = sim.links[li].compliance * inv_dt2;
                    let w_sum = wa + wb + alpha;
                    if w_sum <= 1e-7 {
                        continue;
                    }
                    let corr = (d - sim.links[li].rest_len) / w_sum;
                    let nx = dx / d;
                    let ny = dy / d;
                    sim.cells[a].pos[0] += wa * corr * nx;
                    sim.cells[a].pos[1] += wa * corr * ny;
                    sim.cells[b].pos[0] -= wb * corr * nx;
                    sim.cells[b].pos[1] -= wb * corr * ny;
                }

                // Terrain & Ramp collisions
                for ci in 0..sim.cells.len() {
                    if sim.cells[ci].kind == PartKind::Balloon {
                        continue;
                    }
                    let r = sim.cells[ci].radius;
                    let cx = sim.cells[ci].pos[0];
                    let cy = sim.cells[ci].pos[1];
                    let mut best_pen = 0.0_f32;
                    let mut best_n = [0.0_f32, 1.0_f32];
                    let mut best_t = [1.0_f32, 0.0_f32];

                    let mut check_seg = |s0: [f32; 2], s1: [f32; 2]| {
                        let abx = s1[0] - s0[0];
                        let aby = s1[1] - s0[1];
                        let len2 = abx * abx + aby * aby;
                        if len2 < 1e-5 {
                            return;
                        }
                        let t = (((cx - s0[0]) * abx + (cy - s0[1]) * aby) / len2).clamp(0.0, 1.0);
                        let px = s0[0] + abx * t;
                        let py = s0[1] + aby * t;
                        let sx = cx - px;
                        let sy = cy - py;
                        let d = (sx * sx + sy * sy).sqrt();
                        let len = len2.sqrt();
                        let seg_nx = -aby / len;
                        let seg_ny = abx / len;
                        if d < r && (sy >= -r * 0.35 || seg_ny > 0.3) {
                            let pen = r - d;
                            if pen > best_pen {
                                best_pen = pen;
                                best_n = if d > 1e-4 && sy > 0.0 {
                                    [sx / d, sy / d]
                                } else {
                                    [seg_nx, seg_ny.max(0.2)]
                                };
                                best_t = [abx / len, aby / len];
                            }
                        }
                    };

                    for w in terrain.windows(2) {
                        check_seg(w[0], w[1]);
                    }
                    for rm in &ramps {
                        check_seg([rm.x0, rm.y0], [rm.x1, rm.y1]);
                    }

                    if best_pen > 0.0 {
                        let c = &mut sim.cells[ci];
                        let vx = (c.pos[0] - c.prev_pos[0]) / dt_sub;
                        let vy = (c.pos[1] - c.prev_pos[1]) / dt_sub;
                        let vn = vx * best_n[0] + vy * best_n[1];
                        let vt = vx * best_t[0] + vy * best_t[1];
                        let impact_speed = -vn;
                        c.pos[0] += best_n[0] * best_pen;
                        c.pos[1] += best_n[1] * best_pen;
                        c.grounded = true;
                        if c.kind.is_wheel() {
                            c.susp_compress = (best_pen * 3.8).clamp(0.0, 0.24);
                            c.wheel_spin += vt * dt_sub / 0.44;
                        }

                        // Project out only inward normal velocity on the first iter so wheels roll freely downhill!
                        if _iter == 0 && vn < 0.0 {
                            let drag = if c.kind.is_wheel() { 0.99994 } else { 0.992 };
                            let nvt = vt * drag;
                            let nvn = if c.kind.is_wheel() { -vn * 0.08 } else { -vn * 0.14 };
                            let nvx = best_t[0] * nvt + best_n[0] * nvn;
                            let nvy = best_t[1] * nvt + best_n[1] * nvn;
                            c.prev_pos[0] = c.pos[0] - nvx * dt_sub;
                            c.prev_pos[1] = c.pos[1] - nvy * dt_sub;
                        }

                        // Impact damage for hard crashes (bouncy wood crates tolerate normal ramp landings)
                        let dmg_thresh = if c.kind.is_wheel() { 20.0 } else { 16.0 };
                        if _iter == 0 && impact_speed > dmg_thresh && !c.broken {
                            let dmg = (impact_speed - dmg_thresh) * 14.0;
                            c.hp -= dmg;
                            if c.hp <= 0.0 {
                                c.hp = 0.0;
                                c.broken = true;
                                sim.broken_count += 1;
                                smashed_any = true;
                                spawn_fx.push((BpParticleKind::WoodChip, c.pos, [0.0, 4.0]));
                                for link in &mut sim.links {
                                    if link.a == ci || link.b == ci {
                                        link.broken = true;
                                    }
                                }
                            } else if !c.damaged && c.hp < c.max_hp * 0.62 {
                                c.damaged = true;
                                cracked_any = true;
                                spawn_fx.push((BpParticleKind::Spark, c.pos, [0.0, 2.5]));
                            }
                        }

                        // Wheel motor drive along grounded slope (crisp hill-climbing torque!)
                        if _iter == 0 && c.grounded && sim.motor_dir != 0 {
                            let powered = c.kind == PartKind::PowerWheel || (c.kind == PartKind::Wheel && has_motor);
                            if powered {
                                let target_spd = sim.motor_dir as f32 * if c.kind == PartKind::PowerWheel { 13.5 } else { 11.5 };
                                let cur_vx = (c.pos[0] - c.prev_pos[0]) / dt_sub;
                                let cur_vy = (c.pos[1] - c.prev_pos[1]) / dt_sub;
                                let proj = cur_vx * best_t[0] + cur_vy * best_t[1];
                                let boost = (target_spd - proj) * 0.72;
                                c.pos[0] += best_t[0] * boost * dt_sub;
                                c.pos[1] += best_t[1] * boost * dt_sub;
                            }
                        }
                    }
                }
            }
        }

        // Spawn queued FX particles
        for (kind, pos, vel) in spawn_fx {
            let rx = (sim.next_rand() - 0.5) * 1.8;
            let ry = (sim.next_rand() - 0.5) * 1.4;
            let rz = (sim.next_rand() - 0.5) * 0.6;
            sim.particles.push(BpParticle {
                pos: [pos[0], pos[1], rz * 0.5],
                vel: [vel[0] + rx, vel[1] + ry, rz],
                life: 0.0,
                max_life: match kind {
                    BpParticleKind::Flame => 0.18,
                    BpParticleKind::Smoke => 0.72,
                    BpParticleKind::WoodChip => 0.95,
                    BpParticleKind::Spark => 0.40,
                    BpParticleKind::StarBurst => 0.55,
                    BpParticleKind::Dust => 0.42,
                },
                size: match kind {
                    BpParticleKind::Flame => 0.28,
                    BpParticleKind::Smoke => 0.34,
                    BpParticleKind::WoodChip => 0.16,
                    BpParticleKind::Spark => 0.10,
                    BpParticleKind::StarBurst => 0.22,
                    BpParticleKind::Dust => 0.20,
                },
                kind,
            });
        }
        if sim.particles.len() > 140 {
            let drop = sim.particles.len() - 140;
            sim.particles.drain(0..drop);
        }

        if smashed_any {
            self.sfx_queue.push_back(BpSfx::Smash);
            self.ui_dirty = true;
        } else if cracked_any {
            self.sfx_queue.push_back(BpSfx::Crack);
        }

        // Collect floating golden stars
        let mut got_star = false;
        for (si, &sp) in star_positions.iter().enumerate() {
            if sim.stars_collected[si] {
                continue;
            }
            let hit = sim.cells.iter().any(|c| {
                let dx = c.pos[0] - sp[0];
                let dy = c.pos[1] - sp[1];
                dx * dx + dy * dy <= 1.65 * 1.65
            });
            if hit {
                sim.stars_collected[si] = true;
                got_star = true;
                for k in 0..8 {
                    let a = k as f32 / 8.0 * std::f32::consts::TAU;
                    sim.particles.push(BpParticle {
                        pos: [sp[0], sp[1], 0.0],
                        vel: [a.cos() * 3.8, a.sin() * 3.8, 0.0],
                        life: 0.0,
                        max_life: 0.65,
                        size: 0.18,
                        kind: BpParticleKind::StarBurst,
                    });
                }
            }
        }
        if got_star {
            self.sfx_queue.push_back(BpSfx::Star);
            self.ui_dirty = true;
        }

        // Victory / Failure evaluation on Pilot
        let pilot = sim.cells.iter().find(|c| c.kind == PartKind::Pilot).map(|c| (c.pos, c.broken));
        let Some((ppos, pilot_broken)) = pilot else {
            sim.outcome = SimOutcome::Failed(BpFailReason::PilotLost);
            self.sfx_queue.push_back(BpSfx::Fail);
            self.ui_dirty = true;
            return;
        };

        if ppos[1] < water_y - 0.6 {
            sim.outcome = SimOutcome::Failed(if pilot_broken { BpFailReason::PilotLost } else { BpFailReason::FellInValley });
            self.sfx_queue.push_back(BpSfx::Fail);
            self.ui_dirty = true;
            return;
        }

        if ppos[0] >= goal_x - 0.6 && ppos[1] >= goal_y - 2.2 {
            let all_stars = sim.stars_collected.iter().all(|&b| b);
            let time_ok = sim.elapsed <= time_limit;
            let intact_ok = sim.broken_count == 0;
            let mut earned = 1u8;
            if all_stars {
                earned += 1;
            }
            if if require_intact { intact_ok } else { time_ok || intact_ok } {
                earned += 1;
            }
            sim.earned_stars = earned;
            sim.time_ok = time_ok;
            sim.intact_ok = intact_ok;
            sim.outcome = SimOutcome::Victory;
            self.sfx_queue.push_back(BpSfx::Victory);
            if lvl_idx != SANDBOX_INDEX {
                if self.save.stars[lvl_idx] < earned {
                    self.save.stars[lvl_idx] = earned;
                    self.save_dirty = true;
                }
                let ms = (sim.elapsed * 1000.0).round() as u32;
                let prev = self.save.best_time_ms[lvl_idx];
                if prev == 0 || ms < prev {
                    self.save.best_time_ms[lvl_idx] = ms;
                    self.save_dirty = true;
                }
            }
            self.ui_dirty = true;
            return;
        }

        if sim.elapsed > 25.0 {
            sim.outcome = SimOutcome::Failed(BpFailReason::Stuck);
            self.sfx_queue.push_back(BpSfx::Fail);
            self.ui_dirty = true;
        }
    }

    // ---- Reference Vehicles (for tests & live visual previews) ----

    pub fn build_reference_level1(&mut self) {
        self.load_level(0);
        self.blueprint.parts = vec![
            PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
            PlacedPart { col: 2, row: 1, kind: PartKind::WoodCrate, dir: 0 },
            PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
            PlacedPart { col: 1, row: 0, kind: PartKind::Wheel, dir: 0 },
            PlacedPart { col: 2, row: 0, kind: PartKind::Wheel, dir: 0 },
        ];
        self.ui_dirty = true;
    }

    pub fn build_reference_level4(&mut self) {
        self.load_level(3);
        self.blueprint.parts = vec![
            PlacedPart { col: 0, row: 1, kind: PartKind::Rocket, dir: 0 },
            PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
            PlacedPart { col: 2, row: 1, kind: PartKind::WoodCrate, dir: 0 },
            PlacedPart { col: 3, row: 1, kind: PartKind::Motor, dir: 0 },
            PlacedPart { col: 1, row: 2, kind: PartKind::WoodCrate, dir: 0 },
            PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
            PlacedPart { col: 1, row: 0, kind: PartKind::Wheel, dir: 0 },
            PlacedPart { col: 3, row: 0, kind: PartKind::Wheel, dir: 0 },
            PlacedPart { col: 0, row: 2, kind: PartKind::Rocket, dir: 0 },
            PlacedPart { col: 3, row: 2, kind: PartKind::Balloon, dir: 0 },
        ];
        self.ui_dirty = true;
    }

    pub fn build_reference_level6(&mut self) {
        self.load_level(5);
        self.blueprint.parts = vec![
            PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
            PlacedPart { col: 2, row: 1, kind: PartKind::Pilot, dir: 0 },
            PlacedPart { col: 3, row: 1, kind: PartKind::WoodCrate, dir: 0 },
            PlacedPart { col: 0, row: 1, kind: PartKind::Fan, dir: 0 },
            PlacedPart { col: 1, row: 2, kind: PartKind::Balloon, dir: 0 },
            PlacedPart { col: 3, row: 2, kind: PartKind::Balloon, dir: 0 },
            PlacedPart { col: 1, row: 0, kind: PartKind::Wheel, dir: 0 },
            PlacedPart { col: 3, row: 0, kind: PartKind::Wheel, dir: 0 },
        ];
        self.ui_dirty = true;
    }

    pub fn apply_reference_blueprint(&mut self) {
        if self.is_simulating() {
            return;
        }
        self.push_undo();
        let parts = match self.level_idx {
            // 1. 下坡起步
            0 => vec![
                PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::Wheel, dir: 0 },
                PlacedPart { col: 2, row: 0, kind: PartKind::Wheel, dir: 0 },
            ],
            // 2. 木桥飞跃
            1 => vec![
                PlacedPart { col: 0, row: 1, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 0, row: 2, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 3, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::Wheel, dir: 0 },
                PlacedPart { col: 3, row: 0, kind: PartKind::Wheel, dir: 0 },
            ],
            // 3. 双星峡谷
            2 => vec![
                PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 3, row: 1, kind: PartKind::Motor, dir: 0 },
                PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::PowerWheel, dir: 0 },
                PlacedPart { col: 3, row: 0, kind: PartKind::PowerWheel, dir: 0 },
            ],
            // 4. 山谷冲刺
            3 => vec![
                PlacedPart { col: 0, row: 1, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 3, row: 1, kind: PartKind::Motor, dir: 0 },
                PlacedPart { col: 1, row: 2, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::Wheel, dir: 0 },
                PlacedPart { col: 3, row: 0, kind: PartKind::Wheel, dir: 0 },
                PlacedPart { col: 0, row: 2, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 3, row: 2, kind: PartKind::Balloon, dir: 0 },
            ],
            // 5. 火箭爬坡
            4 => vec![
                PlacedPart { col: 0, row: 1, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 0, row: 2, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::IronCrate, dir: 0 },
                PlacedPart { col: 3, row: 1, kind: PartKind::Motor, dir: 0 },
                PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::PowerWheel, dir: 0 },
                PlacedPart { col: 3, row: 0, kind: PartKind::PowerWheel, dir: 0 },
            ],
            // 6. 气球浮空
            5 => vec![
                PlacedPart { col: 0, row: 1, kind: PartKind::Fan, dir: 0 },
                PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::Pilot, dir: 0 },
                PlacedPart { col: 3, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 4, row: 1, kind: PartKind::Fan, dir: 0 },
                PlacedPart { col: 1, row: 2, kind: PartKind::Balloon, dir: 0 },
                PlacedPart { col: 3, row: 2, kind: PartKind::Balloon, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::Wheel, dir: 0 },
                PlacedPart { col: 3, row: 0, kind: PartKind::Wheel, dir: 0 },
            ],
            // 7. 断崖滑翔
            6 => vec![
                PlacedPart { col: 0, row: 1, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 0, row: 2, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 3, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 1, row: 2, kind: PartKind::Wing, dir: 0 },
                PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
                PlacedPart { col: 3, row: 2, kind: PartKind::Wing, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::Wheel, dir: 0 },
                PlacedPart { col: 3, row: 0, kind: PartKind::Wheel, dir: 0 },
            ],
            // 8. 乱石险坡
            7 => vec![
                PlacedPart { col: 0, row: 1, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 1, row: 1, kind: PartKind::IronCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::IronCrate, dir: 0 },
                PlacedPart { col: 3, row: 1, kind: PartKind::Motor, dir: 0 },
                PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::PowerWheel, dir: 0 },
                PlacedPart { col: 3, row: 0, kind: PartKind::PowerWheel, dir: 0 },
            ],
            // 9. 极限过谷
            8 => vec![
                PlacedPart { col: 0, row: 1, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 0, row: 2, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::IronCrate, dir: 0 },
                PlacedPart { col: 3, row: 1, kind: PartKind::Motor, dir: 0 },
                PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
                PlacedPart { col: 1, row: 2, kind: PartKind::Wing, dir: 0 },
                PlacedPart { col: 3, row: 2, kind: PartKind::Balloon, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::PowerWheel, dir: 0 },
                PlacedPart { col: 3, row: 0, kind: PartKind::PowerWheel, dir: 0 },
            ],
            // 10. 终极飞跃 & 沙盒
            _ => vec![
                PlacedPart { col: 0, row: 1, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 0, row: 2, kind: PartKind::Rocket, dir: 0 },
                PlacedPart { col: 1, row: 1, kind: PartKind::WoodCrate, dir: 0 },
                PlacedPart { col: 2, row: 1, kind: PartKind::IronCrate, dir: 0 },
                PlacedPart { col: 3, row: 1, kind: PartKind::Motor, dir: 0 },
                PlacedPart { col: 4, row: 1, kind: PartKind::Fan, dir: 0 },
                PlacedPart { col: 1, row: 2, kind: PartKind::Wing, dir: 0 },
                PlacedPart { col: 2, row: 2, kind: PartKind::Pilot, dir: 0 },
                PlacedPart { col: 3, row: 2, kind: PartKind::Balloon, dir: 0 },
                PlacedPart { col: 1, row: 0, kind: PartKind::PowerWheel, dir: 0 },
                PlacedPart { col: 3, row: 0, kind: PartKind::PowerWheel, dir: 0 },
            ],
        };
        self.blueprint.parts = parts;
        self.tool = BuildTool::Place;
        self.hover_cell = None;
        self.set_toast("已载入本关参考车型，可直接发车或自由改装");
        self.sfx_queue.push_back(BpSfx::Place);
        self.ui_dirty = true;
    }

    pub fn prepare_preview_scene(&mut self, scene: &str) {
        match scene {
            "build" => {
                self.load_level(3);
                self.selected_part = PartKind::Rocket;
                self.selected_dir = 0;
                self.hover_cell = Some((0, 1));
                self.cam_target_yaw = -0.26;
                self.cam_target_pitch = 0.19;
                self.cam_target_zoom = 0.96;
                self.snap_camera_to_target();
            }
            "drive" => {
                self.build_reference_level4();
                self.start_sim();
                self.set_motor_drive(1);
                self.trigger_rockets();
                for _ in 0..42 {
                    self.step_fixed(FIXED_DT);
                }
                if let Some(sim) = &self.sim {
                    let c = sim.vehicle_center();
                    self.cam_follow_x = c[0] + 2.4;
                    self.cam_follow_y = c[1] + 0.7;
                }
                self.set_camera_preset(BpCameraPreset::Follow3D);
                self.cam_target_yaw = -0.44;
                self.cam_target_pitch = 0.21;
                self.cam_target_zoom = 0.88;
                self.snap_camera_to_target();
            }
            "victory" => {
                self.build_reference_level4();
                self.start_sim();
                self.set_motor_drive(1);
                self.trigger_rockets();
                for _ in 0..900 {
                    self.step_fixed(FIXED_DT);
                    if self.sim.as_ref().is_some_and(|s| s.outcome != SimOutcome::Running) {
                        break;
                    }
                }
                if let Some(sim) = &self.sim {
                    let c = sim.vehicle_center();
                    self.cam_follow_x = c[0] + 1.4;
                    self.cam_follow_y = c[1] + 0.6;
                }
                self.set_camera_preset(BpCameraPreset::Cinema3D);
                self.cam_target_yaw = -0.48;
                self.cam_target_pitch = 0.22;
                self.cam_target_zoom = 0.92;
                self.snap_camera_to_target();
            }
            _ => {}
        }
        self.ui_dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_sim(g: &mut BadPiggiesGame, max_secs: f32) -> SimOutcome {
        let steps = (max_secs / FIXED_DT) as usize;
        for _ in 0..steps {
            g.step_fixed(FIXED_DT);
            if let Some(s) = &g.sim {
                if s.outcome != SimOutcome::Running {
                    return s.outcome;
                }
            }
        }
        g.sim.as_ref().map(|s| s.outcome).unwrap_or(SimOutcome::Running)
    }

    #[test]
    fn all_11_levels_valid() {
        let levels = build_levels();
        assert_eq!(levels.len(), LEVEL_COUNT);
        assert_eq!(levels[SANDBOX_INDEX].name, "自由沙盒 · 无限拼装");
        for (i, lvl) in levels.iter().enumerate() {
            assert_eq!(lvl.index, i);
            assert!(lvl.terrain.len() >= 4);
            assert_eq!(lvl.stars.len(), 3);
            assert!(lvl.goal_x > lvl.start_x + 15.0);
        }
    }

    #[test]
    fn blueprint_place_rotate_remove_undo_and_inventory() {
        let mut g = BadPiggiesGame::new(BpSave::default());
        g.load_level(1); // WoodCrate×4, Pilot×1, Wheel×2, Rocket×2
        assert_eq!(g.remaining_count(PartKind::Rocket), 2);
        assert!(g.place_part(0, 1, PartKind::Rocket, 0));
        assert_eq!(g.remaining_count(PartKind::Rocket), 1);
        assert!(g.place_part(0, 2, PartKind::Rocket, 0));
        assert_eq!(g.remaining_count(PartKind::Rocket), 0);
        // Third rocket rejected due to inventory
        assert!(!g.place_part(1, 1, PartKind::Rocket, 0));
        // Rotate existing rocket
        assert!(g.rotate_at(0, 1));
        assert_eq!(g.blueprint.part_at(0, 1).unwrap().dir, 1);
        // Undo rotation
        assert!(g.undo());
        assert_eq!(g.blueprint.part_at(0, 1).unwrap().dir, 0);
        // Remove restores inventory
        assert!(g.remove_at(0, 1));
        assert_eq!(g.remaining_count(PartKind::Rocket), 1);
    }

    #[test]
    fn cannot_launch_without_pilot() {
        let mut g = BadPiggiesGame::new(BpSave::default());
        g.load_level(0);
        assert!(!g.start_sim());
        assert!(!g.is_simulating());
    }

    #[test]
    fn level1_gravity_cart_passes_3_stars() {
        let mut g = BadPiggiesGame::new(BpSave::default());
        g.build_reference_level1();
        assert!(g.start_sim());
        let outcome = run_sim(&mut g, 16.0);
        let sim = g.sim.as_ref().unwrap();
        assert_eq!(
            outcome,
            SimOutcome::Victory,
            "pilot: {:?}, stars: {}/3, t: {}",
            sim.vehicle_center(),
            sim.stars_count(),
            sim.elapsed
        );
        assert!(sim.earned_stars >= 2);
    }

    #[test]
    fn level4_rocket_motor_jump_passes() {
        let mut g = BadPiggiesGame::new(BpSave::default());
        g.build_reference_level4();
        assert!(g.start_sim());
        g.set_motor_drive(1);
        g.trigger_rockets();
        let outcome = run_sim(&mut g, 18.0);
        let sim = g.sim.as_ref().unwrap();
        assert_eq!(
            outcome,
            SimOutcome::Victory,
            "pilot: {:?}, stars: {}/3, broken: {}, t: {}",
            sim.vehicle_center(),
            sim.stars_count(),
            sim.broken_count,
            sim.elapsed
        );
        assert!(sim.earned_stars >= 2);
    }

    #[test]
    fn level6_balloon_fan_valley_crosses() {
        let mut g = BadPiggiesGame::new(BpSave::default());
        g.build_reference_level6();
        assert!(g.start_sim());
        assert!(g.sim.as_ref().unwrap().fans_on, "fans auto-start on launch");
        let outcome = run_sim(&mut g, 20.0);
        let sim = g.sim.as_ref().unwrap();
        assert!(
            sim.vehicle_center()[0] > 18.0 || outcome == SimOutcome::Victory,
            "balloon+fan stalled at {:?}, outcome: {:?}",
            sim.vehicle_center(),
            outcome
        );
    }

    #[test]
    fn all_10_levels_pass_physics_simulation() {
        let mut failures = Vec::new();
        for idx in 0..10 {
            let mut g = BadPiggiesGame::new(BpSave::default());
            g.load_level(idx);
            g.apply_reference_blueprint();
            if !g.start_sim() {
                failures.push(format!("L{} ({}) failed to start_sim", idx + 1, g.level().short_name));
                continue;
            }
            if g.sim.as_ref().unwrap().has_rockets() {
                g.trigger_rockets();
            }
            let outcome = run_sim(&mut g, 24.0);
            if outcome != SimOutcome::Victory {
                let sim = g.sim.as_ref().unwrap();
                failures.push(format!(
                    "L{} ({}) outcome={:?}, pos={:?}, stars={}/3, broken={}",
                    idx + 1,
                    g.level().short_name,
                    outcome,
                    sim.vehicle_center(),
                    sim.stars_count(),
                    sim.broken_count
                ));
            }
        }
        assert!(failures.is_empty(), "Failed levels:\n{}", failures.join("\n"));
    }

    #[test]
    fn balloon_release_detaches_all_balloons() {
        let mut g = BadPiggiesGame::new(BpSave::default());
        g.build_reference_level6();
        assert!(g.start_sim());
        assert!(g.sim.as_ref().unwrap().has_balloons());
        g.release_balloons();
        assert!(!g.sim.as_ref().unwrap().has_balloons());
    }

    #[test]
    fn camera_orbit_and_zoom_clamps() {
        let mut g = BadPiggiesGame::new(BpSave::default());
        g.orbit_by(5.0, 2.0);
        assert!((g.cam_target_yaw - 1.35).abs() < 1e-4);
        assert!((g.cam_target_pitch - 0.88).abs() < 1e-4);
        g.zoom_by(0.1);
        assert!((g.cam_target_zoom - 0.52).abs() < 1e-4);
        g.zoom_by(10.0);
        assert!((g.cam_target_zoom - 1.65).abs() < 1e-4);
    }
}
