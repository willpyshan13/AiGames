//! Pure Rust simulation, XPBD truss physics engine, blueprint editor,
//! 12 handcrafted levels + free sandbox, and unit tests for
//! 「桥梁建筑师」(Poly Bridge Native).

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub const GRAVITY: f32 = -9.81;
pub const GRID_SNAP: f32 = 1.0;
pub const NODE_SNAP_RADIUS: f32 = 0.56;
pub const DELETE_RADIUS: f32 = 0.52;
pub const SPLIT_RADIUS: f32 = 0.65;
pub const MAX_SUBSTEPS: usize = 12;
pub const XPBD_ITERS: usize = 10;
pub const FIXED_DT: f32 = 1.0 / 60.0;
pub const LEVEL_COUNT: usize = 13; // 12 handcrafted levels + 1 sandbox (index 12)
pub const SANDBOX_INDEX: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MaterialKind {
    Road,
    Wood,
    Steel,
    Cable,
    Hydraulic,
}

impl MaterialKind {
    pub const ALL: [Self; 5] = [
        Self::Road,
        Self::Wood,
        Self::Steel,
        Self::Cable,
        Self::Hydraulic,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Road => "路面",
            Self::Wood => "木梁",
            Self::Steel => "钢梁",
            Self::Cable => "钢索",
            Self::Hydraulic => "升降杆",
        }
    }

    pub fn price_label(self) -> &'static str {
        match self {
            Self::Road => "120/m",
            Self::Wood => "70/m",
            Self::Steel => "180/m",
            Self::Cable => "90/m",
            Self::Hydraulic => "350",
        }
    }

    pub fn max_len(self) -> f32 {
        match self {
            Self::Road => 2.65,
            Self::Wood => 3.25,
            Self::Steel => 4.65,
            Self::Cable => 9.5,
            Self::Hydraulic => 4.5,
        }
    }

    pub fn mass_per_m(self) -> f32 {
        match self {
            Self::Road => 3.2,
            Self::Wood => 1.4,
            Self::Steel => 2.6,
            Self::Cable => 0.45,
            Self::Hydraulic => 2.2,
        }
    }

    pub fn compliance(self) -> f32 {
        match self {
            Self::Road => 2.0e-5,
            Self::Wood => 5.0e-5,
            Self::Steel => 8.0e-6,
            Self::Cable => 4.0e-5,
            Self::Hydraulic => 1.0e-5,
        }
    }

    /// Max tension force (in physics force units scaled for our masses/gravity).
    pub fn max_tension(self) -> f32 {
        match self {
            Self::Road => 1350.0,
            Self::Wood => 1280.0,
            Self::Steel => 2800.0,
            Self::Cable => 2200.0,
            Self::Hydraulic => 2400.0,
        }
    }

    /// Max compression force (Cable is tension-only).
    pub fn max_compression(self) -> f32 {
        match self {
            Self::Road => 1550.0,
            Self::Wood => 1180.0,
            Self::Steel => 2700.0,
            Self::Cable => 0.0,
            Self::Hydraulic => 2400.0,
        }
    }

    pub fn cost_for_len(self, len: f32) -> u32 {
        match self {
            Self::Road => (len * 120.0).round() as u32,
            Self::Wood => (len * 70.0).round() as u32,
            Self::Steel => (len * 180.0).round() as u32,
            Self::Cable => (len * 90.0).round() as u32,
            Self::Hydraulic => 350,
        }
    }

    pub fn is_tension_only(self) -> bool {
        matches!(self, Self::Cable)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildTool {
    Build,
    Delete,
    SplitJoint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum VehicleKind {
    Pickup,
    SportsCar,
    DoubleBus,
    HeavyTruck,
}

impl VehicleKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pickup => "皮卡",
            Self::SportsCar => "跑车",
            Self::DoubleBus => "巴士",
            Self::HeavyTruck => "重卡",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Pickup => Self::SportsCar,
            Self::SportsCar => Self::DoubleBus,
            Self::DoubleBus => Self::HeavyTruck,
            Self::HeavyTruck => Self::Pickup,
        }
    }

    pub fn mass(self) -> f32 {
        match self {
            Self::Pickup => 14.0,
            Self::SportsCar => 11.0,
            Self::DoubleBus => 24.0,
            Self::HeavyTruck => 30.0,
        }
    }

    pub fn wheelbase(self) -> f32 {
        match self {
            Self::Pickup => 1.65,
            Self::SportsCar => 1.70,
            Self::DoubleBus => 2.55,
            Self::HeavyTruck => 2.65,
        }
    }

    pub fn wheel_r(self) -> f32 {
        match self {
            Self::Pickup => 0.34,
            Self::SportsCar => 0.32,
            Self::DoubleBus => 0.40,
            Self::HeavyTruck => 0.42,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            Self::Pickup => 4.4,
            Self::SportsCar => 7.6,
            Self::DoubleBus => 3.7,
            Self::HeavyTruck => 3.4,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DeckSeg {
    pub x0: f32,
    pub x1: f32,
    pub y: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VehicleSpec {
    pub kind: VehicleKind,
    pub start_x: f32,
    pub start_y: f32,
    pub goal_x: f32,
    pub goal_y: f32,
    pub delay: f32,
    pub wait_for_hydraulic: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoatSpec {
    pub mast_height: f32,
    pub deck_y: f32,
    pub hull_width: f32,
    pub start_x: f32,
    pub end_x: f32,
    pub duration: f32,
}

#[derive(Clone, Debug)]
pub struct LevelDef {
    pub index: usize,
    pub name: &'static str,
    pub short_name: &'static str,
    pub hint: &'static str,
    pub budget: u32,
    pub world_half_w: f32,
    pub water_y: f32,
    pub left_decks: Vec<DeckSeg>,
    pub right_decks: Vec<DeckSeg>,
    /// Optional island pier segments inside the canyon (e.g. Level 12).
    pub center_piers: Vec<DeckSeg>,
    pub anchors: Vec<[f32; 2]>,
    pub vehicles: Vec<VehicleSpec>,
    pub boat: Option<BoatSpec>,
    pub allowed_mats: Vec<MaterialKind>,
    pub has_hydraulic_phase: bool,
}

impl LevelDef {
    pub fn has_boat(&self) -> bool {
        self.boat.is_some()
    }

    pub fn mat_allowed(&self, m: MaterialKind) -> bool {
        self.allowed_mats.contains(&m)
    }

    pub fn main_left_x(&self) -> f32 {
        self.left_decks.first().map(|d| d.x1).unwrap_or(-6.0)
    }

    pub fn main_right_x(&self) -> f32 {
        self.right_decks.first().map(|d| d.x0).unwrap_or(6.0)
    }

    pub fn main_y(&self) -> f32 {
        self.left_decks.first().map(|d| d.y).unwrap_or(0.0)
    }
}

pub fn build_levels() -> Vec<LevelDef> {
    let all_mats = MaterialKind::ALL.to_vec();
    let basic_mats = vec![MaterialKind::Road, MaterialKind::Wood];
    let arch_mats = vec![MaterialKind::Road, MaterialKind::Wood, MaterialKind::Steel];
    let cable_mats = vec![
        MaterialKind::Road,
        MaterialKind::Wood,
        MaterialKind::Steel,
        MaterialKind::Cable,
    ];

    vec![
        // 1. 第1关 · 峡谷溪流 (8m span, Pickup)
        LevelDef {
            index: 0,
            name: "第1关 · 峡谷溪流",
            short_name: "峡谷溪流",
            hint: "铺满路面并在下方搭木梁三角支架",
            budget: 3600,
            world_half_w: 11.5,
            water_y: -3.2,
            left_decks: vec![DeckSeg { x0: -13.0, x1: -4.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 4.0, x1: 13.0, y: 0.0 }],
            center_piers: vec![],
            anchors: vec![[-4.0, 0.0], [4.0, 0.0], [-4.0, -2.0], [4.0, -2.0]],
            vehicles: vec![VehicleSpec {
                kind: VehicleKind::Pickup,
                start_x: -7.5,
                start_y: 0.0,
                goal_x: 6.2,
                goal_y: 0.0,
                delay: 0.0,
                wait_for_hydraulic: false,
            }],
            boat: None,
            allowed_mats: basic_mats.clone(),
            has_hydraulic_phase: false,
        },
        // 2. 第2关 · 三角支架木桥 (12m span, Pickup)
        LevelDef {
            index: 1,
            name: "第2关 · 三角支架木桥",
            short_name: "三角支架木桥",
            hint: "从节点拖出木梁组成稳定三角形",
            budget: 5000,
            world_half_w: 13.5,
            water_y: -3.2,
            left_decks: vec![DeckSeg { x0: -15.0, x1: -6.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 6.0, x1: 15.0, y: 0.0 }],
            center_piers: vec![],
            anchors: vec![[-6.0, 0.0], [6.0, 0.0], [-6.0, -2.0], [6.0, -2.0]],
            vehicles: vec![VehicleSpec {
                kind: VehicleKind::Pickup,
                start_x: -9.2,
                start_y: 0.0,
                goal_x: 8.0,
                goal_y: 0.0,
                delay: 0.0,
                wait_for_hydraulic: false,
            }],
            boat: None,
            allowed_mats: basic_mats.clone(),
            has_hydraulic_phase: false,
        },
        // 3. 第3关 · 峡谷悬索桥 (14m span, upper anchors, Cable)
        LevelDef {
            index: 2,
            name: "第3关 · 峡谷悬索桥",
            short_name: "峡谷悬索桥",
            hint: "钢索只受拉力，拉住中跨桥面最省钱",
            budget: 9800,
            world_half_w: 14.5,
            water_y: -3.4,
            left_decks: vec![DeckSeg { x0: -16.0, x1: -7.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 7.0, x1: 16.0, y: 0.0 }],
            center_piers: vec![],
            anchors: vec![[-7.0, 0.0], [7.0, 0.0], [-7.0, -2.0], [7.0, -2.0]],
            vehicles: vec![VehicleSpec {
                kind: VehicleKind::Pickup,
                start_x: -10.0,
                start_y: 0.0,
                goal_x: 8.8,
                goal_y: 0.0,
                delay: 0.0,
                wait_for_hydraulic: false,
            }],
            boat: Some(BoatSpec {
                mast_height: 2.3,
                deck_y: -3.4,
                hull_width: 1.9,
                start_x: -1.8,
                end_x: 1.8,
                duration: 12.0,
            }),
            allowed_mats: cable_mats.clone(),
            has_hydraulic_phase: false,
        },
        // 4. 第4关 · 下撑拱桥 (12m span, DoubleBus)
        LevelDef {
            index: 3,
            name: "第4关 · 下撑拱桥",
            short_name: "下撑拱桥",
            hint: "利用下方锚点搭起拱形，托住双层巴士",
            budget: 6000,
            world_half_w: 13.5,
            water_y: -3.8,
            left_decks: vec![DeckSeg { x0: -15.0, x1: -6.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 6.0, x1: 15.0, y: 0.0 }],
            center_piers: vec![],
            anchors: vec![[-6.0, 0.0], [6.0, 0.0], [-6.0, -3.0], [6.0, -3.0]],
            vehicles: vec![VehicleSpec {
                kind: VehicleKind::DoubleBus,
                start_x: -9.5,
                start_y: 0.0,
                goal_x: 8.2,
                goal_y: 0.0,
                delay: 0.0,
                wait_for_hydraulic: false,
            }],
            boat: None,
            allowed_mats: arch_mats.clone(),
            has_hydraulic_phase: false,
        },
        // 5. 第5关 · 重卡过江 (14m span, HeavyTruck)
        LevelDef {
            index: 4,
            name: "第5关 · 重卡过江",
            short_name: "重卡过江",
            hint: "重卡自重很大，关键主梁建议换用钢梁",
            budget: 9600,
            world_half_w: 14.5,
            water_y: -3.5,
            left_decks: vec![DeckSeg { x0: -16.0, x1: -7.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 7.0, x1: 16.0, y: 0.0 }],
            center_piers: vec![],
            anchors: vec![[-7.0, 0.0], [7.0, 0.0], [-7.0, -2.5], [7.0, -2.5]],
            vehicles: vec![VehicleSpec {
                kind: VehicleKind::HeavyTruck,
                start_x: -10.4,
                start_y: 0.0,
                goal_x: 8.8,
                goal_y: 0.0,
                delay: 0.0,
                wait_for_hydraulic: false,
            }],
            boat: None,
            allowed_mats: cable_mats.clone(),
            has_hydraulic_phase: false,
        },
        // 6. 第6关 · 游船开合桥 (10m span, Hydraulic + Sailboat + HeavyTruck)
        LevelDef {
            index: 5,
            name: "第6关 · 游船开合桥",
            short_name: "游船开合桥",
            hint: "点拆点分开中央桥面，用升降杆拉起让帆船",
            budget: 6800,
            world_half_w: 12.8,
            water_y: -3.4,
            left_decks: vec![DeckSeg { x0: -15.0, x1: -5.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 5.0, x1: 15.0, y: 0.0 }],
            center_piers: vec![],
            anchors: vec![[-5.0, 0.0], [5.0, 0.0], [-5.0, -2.0], [5.0, -2.0]],
            vehicles: vec![VehicleSpec {
                kind: VehicleKind::HeavyTruck,
                start_x: -8.6,
                start_y: 0.0,
                goal_x: 7.4,
                goal_y: 0.0,
                delay: 0.0,
                wait_for_hydraulic: true,
            }],
            boat: Some(BoatSpec {
                mast_height: 4.3,
                deck_y: -3.4,
                hull_width: 1.9,
                start_x: -0.55,
                end_x: 0.55,
                duration: 2.8,
            }),
            allowed_mats: all_mats.clone(),
            has_hydraulic_phase: true,
        },
        // 7. 第7关 · 飞跃断崖 (14m gap, lower right deck, SportsCar jump)
        LevelDef {
            index: 6,
            name: "第7关 · 飞跃断崖",
            short_name: "飞跃断崖",
            hint: "左侧搭出上扬斜坡，跑车可直接飞过断口",
            budget: 4800,
            world_half_w: 14.5,
            water_y: -3.8,
            left_decks: vec![DeckSeg { x0: -16.0, x1: -7.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 7.0, x1: 16.0, y: -1.0 }],
            center_piers: vec![],
            anchors: vec![[-7.0, 0.0], [7.0, -1.0], [-7.0, -2.0], [7.0, -3.0]],
            vehicles: vec![VehicleSpec {
                kind: VehicleKind::SportsCar,
                start_x: -10.5,
                start_y: 0.0,
                goal_x: 9.0,
                goal_y: -1.0,
                delay: 0.0,
                wait_for_hydraulic: false,
            }],
            boat: None,
            allowed_mats: arch_mats.clone(),
            has_hydraulic_phase: false,
        },
        // 8. 第8关 · 双车并进 (14m span, Pickup + DoubleBus)
        LevelDef {
            index: 7,
            name: "第8关 · 双车并进",
            short_name: "双车并进",
            hint: "两车先后上桥，注意叠加重量与应力",
            budget: 7800,
            world_half_w: 14.5,
            water_y: -3.4,
            left_decks: vec![DeckSeg { x0: -16.0, x1: -7.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 7.0, x1: 16.0, y: 0.0 }],
            center_piers: vec![],
            anchors: vec![[-7.0, 0.0], [7.0, 0.0], [-7.0, -2.5], [7.0, -2.5]],
            vehicles: vec![
                VehicleSpec {
                    kind: VehicleKind::Pickup,
                    start_x: -9.5,
                    start_y: 0.0,
                    goal_x: 8.8,
                    goal_y: 0.0,
                    delay: 0.0,
                    wait_for_hydraulic: false,
                },
                VehicleSpec {
                    kind: VehicleKind::DoubleBus,
                    start_x: -10.2,
                    start_y: 0.0,
                    goal_x: 8.8,
                    goal_y: 0.0,
                    delay: 1.9,
                    wait_for_hydraulic: false,
                },
            ],
            boat: None,
            allowed_mats: cable_mats.clone(),
            has_hydraulic_phase: false,
        },
        // 9. 第9关 · 双层通途 (double-deck canyon)
        LevelDef {
            index: 8,
            name: "第9关 · 双层通途",
            short_name: "双层通途",
            hint: "上下两层互相撑住，能大幅降低钢梁花费",
            budget: 9600,
            world_half_w: 13.5,
            water_y: -4.2,
            left_decks: vec![
                DeckSeg { x0: -15.0, x1: -6.0, y: 1.0 },
                DeckSeg { x0: -15.0, x1: -6.0, y: -2.0 },
            ],
            right_decks: vec![
                DeckSeg { x0: 6.0, x1: 15.0, y: 1.0 },
                DeckSeg { x0: 6.0, x1: 15.0, y: -2.0 },
            ],
            center_piers: vec![],
            anchors: vec![[-6.0, 1.0], [6.0, 1.0], [-6.0, -2.0], [6.0, -2.0]],
            vehicles: vec![
                VehicleSpec {
                    kind: VehicleKind::Pickup,
                    start_x: -9.2,
                    start_y: 1.0,
                    goal_x: 8.2,
                    goal_y: 1.0,
                    delay: 0.0,
                    wait_for_hydraulic: false,
                },
                VehicleSpec {
                    kind: VehicleKind::HeavyTruck,
                    start_x: -9.8,
                    start_y: -2.0,
                    goal_x: 8.2,
                    goal_y: -2.0,
                    delay: 0.5,
                    wait_for_hydraulic: false,
                },
            ],
            boat: None,
            allowed_mats: arch_mats.clone(),
            has_hydraulic_phase: false,
        },
        // 10. 第10关 · 极限省钱 (10m span, tight budget)
        LevelDef {
            index: 9,
            name: "第10关 · 极限省钱",
            short_name: "极限省钱",
            hint: "用最少的木梁搭出最优三角结构",
            budget: 3400,
            world_half_w: 12.5,
            water_y: -3.2,
            left_decks: vec![DeckSeg { x0: -14.0, x1: -5.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 5.0, x1: 14.0, y: 0.0 }],
            center_piers: vec![],
            anchors: vec![[-5.0, 0.0], [5.0, 0.0], [-5.0, -2.0], [5.0, -2.0]],
            vehicles: vec![VehicleSpec {
                kind: VehicleKind::Pickup,
                start_x: -8.2,
                start_y: 0.0,
                goal_x: 7.2,
                goal_y: 0.0,
                delay: 0.0,
                wait_for_hydraulic: false,
            }],
            boat: None,
            allowed_mats: basic_mats.clone(),
            has_hydraulic_phase: false,
        },
        // 11. 第11关 · 双船升降 (16m span, Hydraulic + tall Boat + 2 vehicles)
        LevelDef {
            index: 10,
            name: "第11关 · 双船升降",
            short_name: "双船升降",
            hint: "先升起放行帆船，闭合后依次放行两车",
            budget: 9800,
            world_half_w: 15.5,
            water_y: -3.6,
            left_decks: vec![DeckSeg { x0: -17.0, x1: -8.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 8.0, x1: 17.0, y: 0.0 }],
            center_piers: vec![],
            anchors: vec![[-8.0, 0.0], [8.0, 0.0], [-8.0, -2.0], [8.0, -2.0]],
            vehicles: vec![
                VehicleSpec {
                    kind: VehicleKind::Pickup,
                    start_x: -11.0,
                    start_y: 0.0,
                    goal_x: 9.8,
                    goal_y: 0.0,
                    delay: 0.0,
                    wait_for_hydraulic: true,
                },
                VehicleSpec {
                    kind: VehicleKind::HeavyTruck,
                    start_x: -11.6,
                    start_y: 0.0,
                    goal_x: 9.8,
                    goal_y: 0.0,
                    delay: 2.2,
                    wait_for_hydraulic: true,
                },
            ],
            boat: Some(BoatSpec {
                mast_height: 4.8,
                deck_y: -3.6,
                hull_width: 2.2,
                start_x: -3.5,
                end_x: 3.5,
                duration: 3.6,
            }),
            allowed_mats: all_mats.clone(),
            has_hydraulic_phase: true,
        },
        // 12. 第12关 · 终极跨海 (18m span with center island pier)
        LevelDef {
            index: 11,
            name: "第12关 · 终极跨海",
            short_name: "终极跨海",
            hint: "借助中央锚点与钢索升降完成跨海大桥",
            budget: 12500,
            world_half_w: 16.5,
            water_y: -3.8,
            left_decks: vec![DeckSeg { x0: -18.0, x1: -9.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 9.0, x1: 18.0, y: 0.0 }],
            center_piers: vec![DeckSeg { x0: -1.0, x1: 1.0, y: -2.0 }],
            anchors: vec![
                [-9.0, 0.0],
                [9.0, 0.0],
                [-9.0, -2.5],
                [9.0, -2.5],
                [0.0, -2.0],
            ],
            vehicles: vec![
                VehicleSpec {
                    kind: VehicleKind::SportsCar,
                    start_x: -11.8,
                    start_y: 0.0,
                    goal_x: 10.6,
                    goal_y: 0.0,
                    delay: 0.0,
                    wait_for_hydraulic: true,
                },
                VehicleSpec {
                    kind: VehicleKind::HeavyTruck,
                    start_x: -12.4,
                    start_y: 0.0,
                    goal_x: 10.6,
                    goal_y: 0.0,
                    delay: 1.9,
                    wait_for_hydraulic: true,
                },
            ],
            boat: Some(BoatSpec {
                mast_height: 4.2,
                deck_y: -3.8,
                hull_width: 2.0,
                start_x: -5.5,
                end_x: -2.5,
                duration: 3.2,
            }),
            allowed_mats: all_mats.clone(),
            has_hydraulic_phase: true,
        },
        // 13. 自由沙盒 (index 12)
        LevelDef {
            index: SANDBOX_INDEX,
            name: "自由沙盒 · 无限创意",
            short_name: "自由沙盒",
            hint: "无预算上限，可自由切换车辆与帆船测试",
            budget: 99999,
            world_half_w: 15.5,
            water_y: -3.6,
            left_decks: vec![DeckSeg { x0: -17.0, x1: -8.0, y: 0.0 }],
            right_decks: vec![DeckSeg { x0: 8.0, x1: 17.0, y: 0.0 }],
            center_piers: vec![],
            anchors: vec![[-8.0, 0.0], [8.0, 0.0], [-8.0, -2.5], [8.0, -2.5]],
            vehicles: vec![VehicleSpec {
                kind: VehicleKind::Pickup,
                start_x: -11.0,
                start_y: 0.0,
                goal_x: 10.0,
                goal_y: 0.0,
                delay: 0.0,
                wait_for_hydraulic: false,
            }],
            boat: None,
            allowed_mats: all_mats,
            has_hydraulic_phase: false,
        },
    ]
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Joint {
    pub id: usize,
    pub pos: [f32; 2],
    pub anchor: bool,
    pub is_split: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Strut {
    pub id: usize,
    pub a: usize,
    pub b: usize,
    pub mat: MaterialKind,
    pub rest_len: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blueprint {
    pub joints: Vec<Joint>,
    pub struts: Vec<Strut>,
    pub next_joint_id: usize,
    pub next_strut_id: usize,
}

impl Blueprint {
    pub fn from_level(level: &LevelDef) -> Self {
        let mut joints = Vec::new();
        for (i, &pos) in level.anchors.iter().enumerate() {
            joints.push(Joint {
                id: i,
                pos,
                anchor: true,
                is_split: false,
            });
        }
        Self {
            next_joint_id: joints.len(),
            joints,
            struts: Vec::new(),
            next_strut_id: 0,
        }
    }

    pub fn joint_idx(&self, id: usize) -> Option<usize> {
        self.joints.iter().position(|j| j.id == id)
    }

    pub fn total_cost(&self) -> u32 {
        self.struts
            .iter()
            .map(|s| s.mat.cost_for_len(s.rest_len))
            .sum()
    }

    pub fn find_joint_near(&self, pos: [f32; 2], radius: f32) -> Option<usize> {
        let r2 = radius * radius;
        self.joints
            .iter()
            .filter_map(|j| {
                let d2 = dist2(j.pos, pos);
                if d2 <= r2 { Some((d2, j.id)) } else { None }
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id)
    }

    pub fn ensure_joint(&mut self, pos: [f32; 2], snap_radius: f32) -> usize {
        if let Some(id) = self.find_joint_near(pos, snap_radius) {
            return id;
        }
        let id = self.next_joint_id;
        self.next_joint_id += 1;
        self.joints.push(Joint {
            id,
            pos,
            anchor: false,
            is_split: false,
        });
        id
    }

    pub fn add_strut_between(&mut self, a_id: usize, b_id: usize, mat: MaterialKind) -> bool {
        if a_id == b_id {
            return false;
        }
        let (Some(ai), Some(bi)) = (self.joint_idx(a_id), self.joint_idx(b_id)) else {
            return false;
        };
        let len = dist(self.joints[ai].pos, self.joints[bi].pos);
        if len < 0.35 || len > mat.max_len() + 0.02 {
            return false;
        }
        // Prevent duplicate edge between same two joints
        if self
            .struts
            .iter()
            .any(|s| (s.a == a_id && s.b == b_id) || (s.a == b_id && s.b == a_id))
        {
            return false;
        }
        let id = self.next_strut_id;
        self.next_strut_id += 1;
        self.struts.push(Strut {
            id,
            a: a_id,
            b: b_id,
            mat,
            rest_len: len,
        });
        true
    }

    pub fn add_strut_pos(
        &mut self,
        p0: [f32; 2],
        p1: [f32; 2],
        mat: MaterialKind,
    ) -> Option<(usize, usize)> {
        let len = dist(p0, p1);
        if len < 0.35 || len > mat.max_len() + 0.02 {
            return None;
        }
        let a_id = self.ensure_joint(p0, 0.25);
        let b_id = self.ensure_joint(p1, 0.25);
        if self.add_strut_between(a_id, b_id, mat) {
            Some((a_id, b_id))
        } else {
            self.prune_orphans();
            None
        }
    }

    pub fn delete_strut_near(&mut self, pos: [f32; 2], radius: f32) -> bool {
        let mut best: Option<(f32, usize)> = None;
        for (idx, s) in self.struts.iter().enumerate() {
            let (Some(ai), Some(bi)) = (self.joint_idx(s.a), self.joint_idx(s.b)) else {
                continue;
            };
            let d = point_to_segment_dist(pos, self.joints[ai].pos, self.joints[bi].pos);
            if d <= radius && best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, idx));
            }
        }
        if let Some((_, idx)) = best {
            self.struts.remove(idx);
            self.prune_orphans();
            true
        } else {
            false
        }
    }

    pub fn toggle_split_near(&mut self, pos: [f32; 2], radius: f32) -> bool {
        let Some(id) = self.find_joint_near(pos, radius) else {
            return false;
        };
        let Some(idx) = self.joint_idx(id) else {
            return false;
        };
        if self.joints[idx].anchor {
            return false;
        }
        self.joints[idx].is_split = !self.joints[idx].is_split;
        true
    }

    pub fn prune_orphans(&mut self) {
        let used: Vec<usize> = self.struts.iter().flat_map(|s| [s.a, s.b]).collect();
        self.joints.retain(|j| j.anchor || used.contains(&j.id));
    }
}

#[derive(Clone, Debug)]
pub struct DragPreview {
    pub from_joint: usize,
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub snap_joint: Option<usize>,
    pub mat: MaterialKind,
    pub len: f32,
    pub cost: u32,
    pub valid: bool,
    pub reason: &'static str,
    pub snap_guides: Vec<([f32; 2], [f32; 2])>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimPhase {
    Drive,
    HydraulicOpen,
    BoatCross,
    HydraulicClose,
}

impl SimPhase {
    pub fn label(self) -> &'static str {
        match self {
            Self::Drive => "放行车辆",
            Self::HydraulicOpen => "升起让帆船",
            Self::BoatCross => "帆船通行中",
            Self::HydraulicClose => "闭合放行重卡",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailReason {
    Splash,
    BoatHit,
    Stuck,
}

impl FailReason {
    pub fn label(self) -> &'static str {
        match self {
            Self::Splash => "车辆落水了，请加固桥面！",
            Self::BoatHit => "帆船撞到桥体，请用升降杆升起！",
            Self::Stuck => "车辆未能通过终点，请优化坡度！",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimOutcome {
    Running,
    Victory,
    Failed(FailReason),
}

#[derive(Clone, Debug)]
pub struct SimNode {
    pub pos: [f32; 2],
    pub prev_pos: [f32; 2],
    pub inv_mass: f32,
    pub fixed: bool,
    pub is_split: bool,
    pub split_partner: Option<usize>,
    pub split_latched: bool,
    pub orig_joint_id: usize,
}

#[derive(Clone, Debug)]
pub struct SimStrut {
    pub id: usize,
    pub a: usize,
    pub b: usize,
    pub mat: MaterialKind,
    pub rest_len: f32,
    pub current_rest_len: f32,
    pub stress: f32,
    pub overload_timer: f32,
    pub broken: bool,
    pub lambda: f32,
}

#[derive(Clone, Debug)]
pub struct SimVehicle {
    pub kind: VehicleKind,
    pub rear_pos: [f32; 2],
    pub rear_prev: [f32; 2],
    pub front_pos: [f32; 2],
    pub front_prev: [f32; 2],
    pub wheel_r: f32,
    pub wheelbase: f32,
    pub mass: f32,
    pub target_speed: f32,
    pub goal_x: f32,
    pub goal_y: f32,
    pub delay: f32,
    pub wait_for_hydraulic: bool,
    pub active: bool,
    pub finished: bool,
    pub wheel_spin: f32,
    pub grounded: bool,
}

impl SimVehicle {
    pub fn center(&self) -> [f32; 2] {
        [
            0.5 * (self.rear_pos[0] + self.front_pos[0]),
            0.5 * (self.rear_pos[1] + self.front_pos[1]),
        ]
    }

    pub fn angle(&self) -> f32 {
        let dx = self.front_pos[0] - self.rear_pos[0];
        let dy = self.front_pos[1] - self.rear_pos[1];
        dy.atan2(dx)
    }
}

#[derive(Clone, Debug)]
pub struct SimBoat {
    pub spec: BoatSpec,
    pub x: f32,
    pub active: bool,
    pub finished: bool,
}

#[derive(Clone, Debug)]
pub struct DebrisParticle {
    pub pos: [f32; 2],
    pub vel: [f32; 2],
    pub rot: f32,
    pub vrot: f32,
    pub life: f32,
    pub max_life: f32,
    pub mat: MaterialKind,
}

#[derive(Clone, Debug)]
pub struct SimState {
    pub nodes: Vec<SimNode>,
    pub struts: Vec<SimStrut>,
    pub vehicles: Vec<SimVehicle>,
    pub boat: Option<SimBoat>,
    pub debris: Vec<DebrisParticle>,
    pub phase: SimPhase,
    pub phase_timer: f32,
    pub elapsed: f32,
    pub hydraulic_ratio: f32, // 1.0 = extended (closed), 0.62 = contracted (open)
    pub max_stress_seen: f32,
    pub current_max_stress: f32,
    pub broken_count: u32,
    pub outcome: SimOutcome,
    pub earned_stars: u8,
    pub cost: u32,
    pub budget: u32,
    pub hydraulic_completed: bool,
    pub has_hydraulic_phase: bool,
    split_pairs: Vec<(usize, usize)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraPreset {
    Cinema3D,
    Follow3D,
    SideBuild,
}

impl CameraPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cinema3D => "3D电影视角",
            Self::Follow3D => "3D跟车",
            Self::SideBuild => "工程侧视",
        }
    }

    pub fn params(self) -> (f32, f32, f32) {
        match self {
            Self::SideBuild => (0.0, 0.08, 1.0),
            Self::Cinema3D => (-0.54, 0.24, 0.86),
            Self::Follow3D => (-0.64, 0.22, 0.64),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PolyBridgeSfx {
    Place,
    Delete,
    Snap,
    Hydraulic,
    Splash,
    Victory,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PolyBridgeSave {
    pub stars: Vec<u8>,
    pub best_cost: Vec<u32>,
    pub unlocked: usize,
}

impl PolyBridgeSave {
    pub fn normalized(mut self) -> Self {
        if self.stars.len() < LEVEL_COUNT {
            self.stars.resize(LEVEL_COUNT, 0);
        }
        if self.best_cost.len() < LEVEL_COUNT {
            self.best_cost.resize(LEVEL_COUNT, 0);
        }
        if self.unlocked == 0 {
            self.unlocked = LEVEL_COUNT; // Allow trying any level directly in game library
        }
        self
    }
}

#[derive(Clone, Debug)]
pub struct PolyBridgeGame {
    pub levels: Vec<LevelDef>,
    pub level_idx: usize,
    pub blueprint: Blueprint,
    pub undo_stack: Vec<Blueprint>,
    pub redo_stack: Vec<Blueprint>,
    pub selected_mat: MaterialKind,
    pub tool: BuildTool,
    pub grid_snap: bool,
    pub sim: Option<SimState>,
    pub sim_speed: f32,
    pub drag: Option<DragPreview>,
    pub level_drawer_open: bool,
    pub sandbox_vehicle: VehicleKind,
    pub sandbox_boat: bool,
    pub save: PolyBridgeSave,
    pub save_dirty: bool,
    pub ui_dirty: bool,
    pub toast: Option<(String, f32)>,
    pub sfx_queue: VecDeque<PolyBridgeSfx>,
    pub anim_time: f32,
    pub cam_preset: CameraPreset,
    pub cam_yaw: f32,
    pub cam_pitch: f32,
    pub cam_zoom: f32,
    pub cam_target_yaw: f32,
    pub cam_target_pitch: f32,
    pub cam_target_zoom: f32,
    pub cam_follow_x: f32,
    pub cam_manual_orbit: bool,
    accumulator: f32,
}

impl PolyBridgeGame {
    pub fn new(save: PolyBridgeSave) -> Self {
        let levels = build_levels();
        let save = save.normalized();
        let blueprint = Blueprint::from_level(&levels[0]);
        let (yaw0, pitch0, zoom0) = CameraPreset::SideBuild.params();
        let mut game = Self {
            levels,
            level_idx: 0,
            blueprint,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            selected_mat: MaterialKind::Road,
            tool: BuildTool::Build,
            grid_snap: true,
            sim: None,
            sim_speed: 1.0,
            drag: None,
            level_drawer_open: false,
            sandbox_vehicle: VehicleKind::Pickup,
            sandbox_boat: false,
            save,
            save_dirty: false,
            ui_dirty: true,
            toast: None,
            sfx_queue: VecDeque::new(),
            anim_time: 0.0,
            cam_preset: CameraPreset::SideBuild,
            cam_yaw: yaw0,
            cam_pitch: pitch0,
            cam_zoom: zoom0,
            cam_target_yaw: yaw0,
            cam_target_pitch: pitch0,
            cam_target_zoom: zoom0,
            cam_follow_x: 0.0,
            cam_manual_orbit: false,
            accumulator: 0.0,
        };
        // Pre-seed a helpful partial road start on Level 1 so first play is immediately intuitive.
        game.seed_starter_hint(0);
        game
    }

    pub fn is_sunset_level(&self) -> bool {
        matches!(self.level_idx, 5 | 6 | 8 | 10 | 11)
    }

    pub fn set_camera_preset(&mut self, preset: CameraPreset) {
        self.cam_preset = preset;
        let (y, p, z) = preset.params();
        self.cam_target_yaw = y;
        self.cam_target_pitch = p;
        self.cam_target_zoom = z;
        self.cam_manual_orbit = false;
        self.ui_dirty = true;
    }

    pub fn orbit_by(&mut self, dyaw: f32, dpitch: f32) {
        let yaw_limit = if self.is_simulating() {
            std::f32::consts::PI
        } else {
            1.25
        };
        self.cam_target_yaw = (self.cam_target_yaw + dyaw).clamp(-yaw_limit, yaw_limit);
        self.cam_target_pitch = (self.cam_target_pitch + dpitch).clamp(0.04, 0.86);
        self.cam_manual_orbit = true;
    }

    pub fn zoom_by(&mut self, factor: f32) {
        self.cam_target_zoom = (self.cam_target_zoom * factor).clamp(0.50, 1.65);
    }

    pub fn reset_camera(&mut self) {
        let target = if self.is_simulating() {
            CameraPreset::Cinema3D
        } else {
            CameraPreset::SideBuild
        };
        self.set_camera_preset(target);
    }

    pub fn snap_camera_to_target(&mut self) {
        self.cam_yaw = self.cam_target_yaw;
        self.cam_pitch = self.cam_target_pitch;
        self.cam_zoom = self.cam_target_zoom;
    }

    pub fn level(&self) -> &LevelDef {
        &self.levels[self.level_idx]
    }

    pub fn is_simulating(&self) -> bool {
        self.sim.is_some()
    }

    pub fn is_sandbox(&self) -> bool {
        self.level_idx == SANDBOX_INDEX
    }

    pub fn active_budget(&self) -> u32 {
        self.level().budget
    }

    pub fn current_cost(&self) -> u32 {
        self.blueprint.total_cost()
    }

    pub fn load_level(&mut self, index: usize) {
        let idx = index.min(self.levels.len() - 1);
        self.level_idx = idx;
        self.sim = None;
        self.drag = None;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.tool = BuildTool::Build;
        self.level_drawer_open = false;
        self.blueprint = Blueprint::from_level(&self.levels[idx]);
        if self.levels[idx].mat_allowed(MaterialKind::Road) {
            self.selected_mat = MaterialKind::Road;
        } else if !self.levels[idx].mat_allowed(self.selected_mat) {
            self.selected_mat = self.levels[idx]
                .allowed_mats
                .first()
                .copied()
                .unwrap_or(MaterialKind::Road);
        }
        self.seed_starter_hint(idx);
        self.set_camera_preset(CameraPreset::SideBuild);
        self.snap_camera_to_target();
        self.ui_dirty = true;
    }

    fn seed_starter_hint(&mut self, idx: usize) {
        if idx == 0 {
            // Give a gentle two-segment starter road hint on the first level.
            let _ = self
                .blueprint
                .add_strut_pos([-4.0, 0.0], [-2.0, 0.0], MaterialKind::Road);
        }
    }

    pub fn push_undo(&mut self) {
        self.undo_stack.push(self.blueprint.clone());
        if self.undo_stack.len() > 64 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn undo(&mut self) -> bool {
        if self.is_simulating() {
            return false;
        }
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(self.blueprint.clone());
        self.blueprint = prev;
        self.drag = None;
        self.ui_dirty = true;
        true
    }

    pub fn redo(&mut self) -> bool {
        if self.is_simulating() {
            return false;
        }
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(self.blueprint.clone());
        self.blueprint = next;
        self.drag = None;
        self.ui_dirty = true;
        true
    }

    pub fn clear_bridge(&mut self) {
        if self.is_simulating() {
            return;
        }
        if !self.blueprint.struts.is_empty() {
            self.push_undo();
        }
        self.blueprint = Blueprint::from_level(self.level());
        self.drag = None;
        self.sfx_queue.push_back(PolyBridgeSfx::Delete);
        self.ui_dirty = true;
    }

    pub fn set_material(&mut self, mat: MaterialKind) {
        if !self.level().mat_allowed(mat) {
            self.set_toast("本关未开放该建材");
            return;
        }
        self.selected_mat = mat;
        self.tool = BuildTool::Build;
        self.drag = None;
        self.ui_dirty = true;
    }

    pub fn set_tool(&mut self, tool: BuildTool) {
        self.tool = if self.tool == tool && tool != BuildTool::Build {
            BuildTool::Build
        } else {
            tool
        };
        self.drag = None;
        self.ui_dirty = true;
    }

    pub fn toggle_grid(&mut self) {
        self.grid_snap = !self.grid_snap;
        self.ui_dirty = true;
    }

    pub fn cycle_sandbox_vehicle(&mut self) {
        self.sandbox_vehicle = self.sandbox_vehicle.next();
        self.ui_dirty = true;
    }

    pub fn toggle_sandbox_boat(&mut self) {
        self.sandbox_boat = !self.sandbox_boat;
        self.ui_dirty = true;
    }

    pub fn set_toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), 1.8));
        self.ui_dirty = true;
    }

    pub fn snap_point(&self, world_pos: [f32; 2]) -> ([f32; 2], Option<usize>) {
        if let Some(id) = self.blueprint.find_joint_near(world_pos, NODE_SNAP_RADIUS) {
            if let Some(idx) = self.blueprint.joint_idx(id) {
                return (self.blueprint.joints[idx].pos, Some(id));
            }
        }
        if self.grid_snap {
            let sx = (world_pos[0] / GRID_SNAP).round() * GRID_SNAP;
            let sy = (world_pos[1] / GRID_SNAP).round() * GRID_SNAP;
            ([sx, sy], None)
        } else {
            (world_pos, None)
        }
    }

    pub fn start_drag(&mut self, world_pos: [f32; 2]) {
        if self.is_simulating() || self.level_drawer_open {
            return;
        }
        match self.tool {
            BuildTool::Delete => {
                self.delete_at(world_pos);
                return;
            }
            BuildTool::SplitJoint => {
                self.toggle_split_at(world_pos);
                return;
            }
            BuildTool::Build => {}
        }
        let Some(joint_id) = self.blueprint.find_joint_near(world_pos, NODE_SNAP_RADIUS + 0.14)
        else {
            return;
        };
        let Some(idx) = self.blueprint.joint_idx(joint_id) else {
            return;
        };
        let from = self.blueprint.joints[idx].pos;
        self.drag = Some(DragPreview {
            from_joint: joint_id,
            from,
            to: from,
            snap_joint: None,
            mat: self.selected_mat,
            len: 0.0,
            cost: 0,
            valid: false,
            reason: "拖出杆件松手连接",
            snap_guides: Vec::new(),
        });
    }

    pub fn start_drag_from_joint(&mut self, joint_id: usize) -> bool {
        if self.is_simulating() || self.level_drawer_open || self.tool != BuildTool::Build {
            return false;
        }
        let Some(idx) = self.blueprint.joint_idx(joint_id) else {
            return false;
        };
        let from = self.blueprint.joints[idx].pos;
        self.drag = Some(DragPreview {
            from_joint: joint_id,
            from,
            to: from,
            snap_joint: None,
            mat: self.selected_mat,
            len: 0.0,
            cost: 0,
            valid: false,
            reason: "拖出杆件松手连接",
            snap_guides: Vec::new(),
        });
        true
    }

    pub fn update_drag(&mut self, world_pos: [f32; 2]) {
        self.update_drag_with_snap(world_pos, None);
    }

    pub fn update_drag_with_snap(
        &mut self,
        world_pos: [f32; 2],
        forced_snap_joint: Option<usize>,
    ) {
        if self.drag.is_none() || self.is_simulating() {
            return;
        }
        let Some(from_joint) = self.drag.as_ref().map(|d| d.from_joint) else {
            return;
        };
        let Some(from_idx) = self.blueprint.joint_idx(from_joint) else {
            self.drag = None;
            return;
        };
        let (to, snap_joint) = if let Some(sid) = forced_snap_joint.filter(|&sid| sid != from_joint) {
            if let Some(sidx) = self.blueprint.joint_idx(sid) {
                (self.blueprint.joints[sidx].pos, Some(sid))
            } else {
                self.snap_point(world_pos)
            }
        } else {
            self.snap_point(world_pos)
        };
        let from = self.blueprint.joints[from_idx].pos;
        let len = dist(from, to);
        let mat = self.selected_mat;
        let dup = snap_joint.is_some_and(|sid| {
            sid == from_joint
                || self
                    .blueprint
                    .struts
                    .iter()
                    .any(|s| (s.a == from_joint && s.b == sid) || (s.a == sid && s.b == from_joint))
        });
        let (valid, reason) = if len < 0.35 {
            (false, "拖动距离过短")
        } else if len > mat.max_len() + 0.02 {
            (false, "超出最大长度")
        } else if dup {
            (false, "节点已连接")
        } else {
            (true, "")
        };
        let mut snap_guides = Vec::new();
        if valid {
            for j in &self.blueprint.joints {
                if j.id == from_joint || Some(j.id) == snap_joint {
                    continue;
                }
                let d = dist(j.pos, to);
                if d >= 0.9 && d <= mat.max_len() * 0.95 && snap_guides.len() < 2 {
                    snap_guides.push((j.pos, to));
                }
            }
        }
        let cost = mat.cost_for_len(len);
        self.drag = Some(DragPreview {
            from_joint,
            from,
            to,
            snap_joint,
            mat,
            len,
            cost,
            valid,
            reason,
            snap_guides,
        });
    }

    pub fn finish_drag(&mut self) -> bool {
        let Some(preview) = self.drag.take() else {
            return false;
        };
        if !preview.valid {
            return false;
        }
        self.push_undo();
        let target_id = match preview.snap_joint {
            Some(id) => id,
            None => self.blueprint.ensure_joint(preview.to, 0.2),
        };
        let added = self
            .blueprint
            .add_strut_between(preview.from_joint, target_id, preview.mat);
        if added {
            self.sfx_queue.push_back(PolyBridgeSfx::Place);
            self.ui_dirty = true;
            true
        } else {
            self.undo_stack.pop();
            false
        }
    }

    pub fn delete_at(&mut self, world_pos: [f32; 2]) -> bool {
        if self.is_simulating() {
            return false;
        }
        let mut copy = self.blueprint.clone();
        if copy.delete_strut_near(world_pos, DELETE_RADIUS) {
            self.push_undo();
            self.blueprint = copy;
            self.sfx_queue.push_back(PolyBridgeSfx::Delete);
            self.ui_dirty = true;
            true
        } else {
            false
        }
    }

    pub fn delete_strut_by_id(&mut self, strut_id: usize) -> bool {
        if self.is_simulating() {
            return false;
        }
        let Some(pos) = self.blueprint.struts.iter().position(|s| s.id == strut_id) else {
            return false;
        };
        self.push_undo();
        self.blueprint.struts.remove(pos);
        self.blueprint.prune_orphans();
        self.sfx_queue.push_back(PolyBridgeSfx::Delete);
        self.ui_dirty = true;
        true
    }

    pub fn toggle_split_at(&mut self, world_pos: [f32; 2]) -> bool {
        if self.is_simulating() {
            return false;
        }
        if self.blueprint.toggle_split_near(world_pos, SPLIT_RADIUS) {
            self.sfx_queue.push_back(PolyBridgeSfx::Place);
            self.ui_dirty = true;
            true
        } else {
            false
        }
    }

    pub fn toggle_split_by_id(&mut self, joint_id: usize) -> bool {
        if self.is_simulating() {
            return false;
        }
        let Some(idx) = self.blueprint.joint_idx(joint_id) else {
            return false;
        };
        if self.blueprint.joints[idx].anchor {
            return false;
        }
        self.blueprint.joints[idx].is_split = !self.blueprint.joints[idx].is_split;
        self.sfx_queue.push_back(PolyBridgeSfx::Place);
        self.ui_dirty = true;
        true
    }

    pub fn start_sim(&mut self) {
        self.drag = None;
        self.level_drawer_open = false;
        let level = self.level();
        let mut nodes: Vec<SimNode> = self
            .blueprint
            .joints
            .iter()
            .map(|j| SimNode {
                pos: j.pos,
                prev_pos: j.pos,
                inv_mass: 0.0,
                fixed: j.anchor,
                is_split: j.is_split,
                split_partner: None,
                split_latched: true,
                orig_joint_id: j.id,
            })
            .collect();

        let id_to_idx = |id: usize, bp: &Blueprint| bp.joint_idx(id);
        let mut struts: Vec<SimStrut> = self
            .blueprint
            .struts
            .iter()
            .filter_map(|s| {
                let a = id_to_idx(s.a, &self.blueprint)?;
                let b = id_to_idx(s.b, &self.blueprint)?;
                Some(SimStrut {
                    id: s.id,
                    a,
                    b,
                    mat: s.mat,
                    rest_len: s.rest_len,
                    current_rest_len: s.rest_len,
                    stress: 0.0,
                    overload_timer: 0.0,
                    broken: false,
                    lambda: 0.0,
                })
            })
            .collect();

        // Pre-split marked joints around hydraulic drawbridge planes
        let mut split_pairs = Vec::new();
        let has_hydraulic = struts.iter().any(|s| s.mat == MaterialKind::Hydraulic);
        let level_budget = level.budget;
        let level_water_y = level.water_y;
        let level_vehicles = level.vehicles.clone();
        let level_boat = level.boat.clone();
        let level_has_hydraulic = level.has_hydraulic_phase;
        let effective_hydraulic_phase = level_has_hydraulic
            || (self.is_sandbox() && self.sandbox_boat && has_hydraulic);

        if effective_hydraulic_phase {
            let orig_len = nodes.len();
            for i in 0..orig_len {
                if !nodes[i].is_split || nodes[i].fixed {
                    continue;
                }
                let jx = nodes[i].pos[0];
                let mut right_struts = Vec::new();
                let mut has_left = false;
                for (si, st) in struts.iter().enumerate() {
                    if st.a == i {
                        if nodes[st.b].pos[0] >= jx {
                            right_struts.push((si, true));
                        } else {
                            has_left = true;
                        }
                    } else if st.b == i {
                        if nodes[st.a].pos[0] >= jx {
                            right_struts.push((si, false));
                        } else {
                            has_left = true;
                        }
                    }
                }
                if has_left && !right_struts.is_empty() {
                    let partner_idx = nodes.len();
                    let mut clone = nodes[i].clone();
                    clone.split_partner = Some(i);
                    clone.split_latched = false;
                    nodes[i].split_partner = Some(partner_idx);
                    nodes[i].split_latched = false;
                    nodes.push(clone);
                    for (si, is_a) in right_struts {
                        if is_a {
                            struts[si].a = partner_idx;
                        } else {
                            struts[si].b = partner_idx;
                        }
                    }
                    split_pairs.push((i, partner_idx));
                }
            }
        }

        // Compute nodal mass from attached struts (with sensible minimum mass).
        let mut masses = vec![0.0_f32; nodes.len()];
        for st in &struts {
            let half = 0.5 * st.mat.mass_per_m() * st.rest_len;
            masses[st.a] += half;
            masses[st.b] += half;
        }
        for (i, n) in nodes.iter_mut().enumerate() {
            if n.fixed {
                n.inv_mass = 0.0;
            } else {
                let m = masses[i].max(2.0);
                n.inv_mass = 1.0 / m;
            }
        }

        let vehicle_specs: Vec<VehicleSpec> = if self.is_sandbox() {
            vec![VehicleSpec {
                kind: self.sandbox_vehicle,
                start_x: -11.0,
                start_y: 0.0,
                goal_x: 10.0,
                goal_y: 0.0,
                delay: 0.0,
                wait_for_hydraulic: effective_hydraulic_phase,
            }]
        } else {
            level_vehicles
        };

        let vehicles = vehicle_specs
            .into_iter()
            .map(|spec| {
                let wr = spec.kind.wheel_r();
                let wb = spec.kind.wheelbase();
                let rear_pos = [spec.start_x - wb * 0.5, spec.start_y + wr];
                let front_pos = [spec.start_x + wb * 0.5, spec.start_y + wr];
                SimVehicle {
                    kind: spec.kind,
                    rear_pos,
                    rear_prev: rear_pos,
                    front_pos,
                    front_prev: front_pos,
                    wheel_r: wr,
                    wheelbase: wb,
                    mass: spec.kind.mass(),
                    target_speed: spec.kind.speed(),
                    goal_x: spec.goal_x,
                    goal_y: spec.goal_y,
                    delay: spec.delay,
                    wait_for_hydraulic: spec.wait_for_hydraulic && effective_hydraulic_phase,
                    active: false,
                    finished: false,
                    wheel_spin: 0.0,
                    grounded: true,
                }
            })
            .collect();

        let boat = if self.is_sandbox() && self.sandbox_boat {
            Some(SimBoat {
                spec: BoatSpec {
                    mast_height: 4.5,
                    deck_y: level_water_y,
                    hull_width: 2.0,
                    start_x: -3.2,
                    end_x: 3.2,
                    duration: 3.4,
                },
                x: -3.2,
                active: false,
                finished: false,
            })
        } else {
            level_boat.map(|spec| SimBoat {
                x: spec.start_x,
                spec,
                active: false,
                finished: false,
            })
        };

        let start_phase = if effective_hydraulic_phase {
            self.sfx_queue.push_back(PolyBridgeSfx::Hydraulic);
            SimPhase::HydraulicOpen
        } else {
            SimPhase::Drive
        };

        self.accumulator = 0.0;
        self.sim = Some(SimState {
            nodes,
            struts,
            vehicles,
            boat,
            debris: Vec::new(),
            phase: start_phase,
            phase_timer: 0.0,
            elapsed: 0.0,
            hydraulic_ratio: 1.0,
            max_stress_seen: 0.0,
            current_max_stress: 0.0,
            broken_count: 0,
            outcome: SimOutcome::Running,
            earned_stars: 0,
            cost: self.blueprint.total_cost(),
            budget: level_budget,
            hydraulic_completed: !effective_hydraulic_phase,
            has_hydraulic_phase: effective_hydraulic_phase,
            split_pairs,
        });
        self.set_camera_preset(CameraPreset::Cinema3D);
        self.ui_dirty = true;
    }

    pub fn stop_sim(&mut self) {
        self.sim = None;
        self.accumulator = 0.0;
        self.set_camera_preset(CameraPreset::SideBuild);
        self.ui_dirty = true;
    }

    pub fn set_sim_speed(&mut self, speed: f32) {
        self.sim_speed = speed.clamp(0.5, 2.0);
        self.ui_dirty = true;
    }

    pub fn advance(&mut self, dt_secs: f32) {
        self.anim_time += dt_secs;
        let k = 1.0 - (-8.0 * dt_secs).exp();
        self.cam_yaw += (self.cam_target_yaw - self.cam_yaw) * k;
        self.cam_pitch += (self.cam_target_pitch - self.cam_pitch) * k;
        self.cam_zoom += (self.cam_target_zoom - self.cam_zoom) * k;
        if let Some(sim) = &self.sim {
            if let Some(v) = sim.vehicles.iter().find(|v| v.active).or_else(|| sim.vehicles.first()) {
                let target_x = v.center()[0];
                self.cam_follow_x += (target_x - self.cam_follow_x) * (1.0 - (-6.0 * dt_secs).exp());
            }
        } else {
            self.cam_follow_x += (0.0 - self.cam_follow_x) * k;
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
        let scaled_dt = (dt_secs * self.sim_speed).min(0.1);
        self.accumulator += scaled_dt;
        while self.accumulator >= FIXED_DT {
            self.accumulator -= FIXED_DT;
            self.step_fixed(FIXED_DT);
        }
    }

    pub fn step_fixed(&mut self, dt: f32) {
        let level_idx = self.level_idx;
        let left_decks = self.levels[level_idx].left_decks.clone();
        let right_decks = self.levels[level_idx].right_decks.clone();
        let center_piers = self.levels[level_idx].center_piers.clone();
        let water_y = self.levels[level_idx].water_y;
        let world_half_w = self.levels[level_idx].world_half_w;
        let is_sandbox = self.is_sandbox();

        let Some(sim) = self.sim.as_mut() else {
            return;
        };

        // Keep particles falling even after outcome settles
        for p in &mut sim.debris {
            p.vel[1] += GRAVITY * dt;
            p.pos[0] += p.vel[0] * dt;
            p.pos[1] += p.vel[1] * dt;
            p.rot += p.vrot * dt;
            p.life += dt;
        }
        sim.debris.retain(|p| p.life < p.max_life && p.pos[1] > water_y - 3.0);

        if sim.outcome != SimOutcome::Running {
            return;
        }

        sim.elapsed += dt;
        sim.phase_timer += dt;

        // 1. Update hydraulic & boat phases
        if sim.has_hydraulic_phase {
            match sim.phase {
                SimPhase::HydraulicOpen => {
                    let t = (sim.phase_timer / 1.8).clamp(0.0, 1.0);
                    // Smooth ease-in-out
                    let ease = t * t * (3.0 - 2.0 * t);
                    sim.hydraulic_ratio = 1.0 - 0.55 * ease;
                    if t >= 1.0 {
                        sim.phase = SimPhase::BoatCross;
                        sim.phase_timer = 0.0;
                        if let Some(boat) = &mut sim.boat {
                            boat.active = true;
                        }
                    }
                }
                SimPhase::BoatCross => {
                    if let Some(boat) = &mut sim.boat {
                        let t = (sim.phase_timer / boat.spec.duration).clamp(0.0, 1.0);
                        boat.x = boat.spec.start_x + (boat.spec.end_x - boat.spec.start_x) * t;
                        if t >= 1.0 {
                            boat.finished = true;
                            boat.active = false;
                            sim.phase = SimPhase::HydraulicClose;
                            sim.phase_timer = 0.0;
                            self.sfx_queue.push_back(PolyBridgeSfx::Hydraulic);
                        }
                    } else {
                        sim.phase = SimPhase::HydraulicClose;
                        sim.phase_timer = 0.0;
                    }
                }
                SimPhase::HydraulicClose => {
                    let t = (sim.phase_timer / 1.8).clamp(0.0, 1.0);
                    let ease = t * t * (3.0 - 2.0 * t);
                    sim.hydraulic_ratio = 0.45 + 0.55 * ease;
                    if t >= 1.0 {
                        sim.hydraulic_ratio = 1.0;
                        for &(a, b) in &sim.split_pairs {
                            sim.nodes[a].split_latched = true;
                            sim.nodes[b].split_latched = true;
                        }
                        sim.hydraulic_completed = true;
                        sim.phase = SimPhase::Drive;
                        sim.phase_timer = 0.0;
                        self.ui_dirty = true;
                    }
                }
                SimPhase::Drive => {}
            }
        } else if let Some(boat) = &mut sim.boat {
            // Non-hydraulic scenic boat sails gently back and forth below the bridge.
            boat.active = true;
            let span = boat.spec.end_x - boat.spec.start_x;
            let wave = 0.5 + 0.5 * (sim.elapsed * 0.45).sin();
            boat.x = boat.spec.start_x + span * wave;
        }

        // Update hydraulic strut target lengths
        for st in &mut sim.struts {
            if st.mat == MaterialKind::Hydraulic {
                st.current_rest_len = st.rest_len * sim.hydraulic_ratio;
            }
        }

        // Activate vehicles when their delay and hydraulic wait condition are met
        for v in &mut sim.vehicles {
            if !v.active && !v.finished {
                let phase_ready = !v.wait_for_hydraulic || sim.hydraulic_completed;
                if phase_ready && sim.phase_timer >= v.delay {
                    v.active = true;
                }
            }
        }

        // Build static road segment list for wheel collisions
        let mut static_segs: Vec<([f32; 2], [f32; 2])> = Vec::with_capacity(6);
        for d in left_decks.iter().chain(right_decks.iter()).chain(center_piers.iter()) {
            static_segs.push(([d.x0, d.y], [d.x1, d.y]));
        }

        // 2. XPBD substeps
        let dt_sub = dt / MAX_SUBSTEPS as f32;
        let inv_dt2 = 1.0 / (dt_sub * dt_sub);
        let mut frame_max_stress = 0.0_f32;
        let mut snapped_any = false;

        for _sub in 0..MAX_SUBSTEPS {
            // Reset per-substep lambdas
            for st in &mut sim.struts {
                st.lambda = 0.0;
            }

            // Integrate bridge nodes
            for n in &mut sim.nodes {
                if n.fixed {
                    n.prev_pos = n.pos;
                    continue;
                }
                let vx = (n.pos[0] - n.prev_pos[0]) * 0.999;
                let vy = (n.pos[1] - n.prev_pos[1]) * 0.999;
                n.prev_pos = n.pos;
                n.pos[0] += vx;
                n.pos[1] += vy + GRAVITY * dt_sub * dt_sub;
            }

            // Integrate active vehicles
            for v in &mut sim.vehicles {
                if !v.active || v.finished {
                    continue;
                }
                for (p, prev) in [
                    (&mut v.rear_pos, &mut v.rear_prev),
                    (&mut v.front_pos, &mut v.front_prev),
                ] {
                    let vx = (p[0] - prev[0]) * 0.998;
                    let vy = (p[1] - prev[1]) * 0.998;
                    *prev = *p;
                    p[0] += vx;
                    p[1] += vy + GRAVITY * dt_sub * dt_sub;
                }
            }

            // XPBD constraint solve iterations
            for _iter in 0..XPBD_ITERS {
                // Strut distance constraints
                for st in &mut sim.struts {
                    if st.broken {
                        continue;
                    }
                    let pa = sim.nodes[st.a].pos;
                    let pb = sim.nodes[st.b].pos;
                    let dx = pb[0] - pa[0];
                    let dy = pb[1] - pa[1];
                    let d = (dx * dx + dy * dy).sqrt();
                    if d < 1e-5 {
                        continue;
                    }
                    let c = d - st.current_rest_len;
                    // Cable is tension-only: slack when compressed
                    if st.mat.is_tension_only() && c < 0.0 {
                        continue;
                    }
                    let wa = sim.nodes[st.a].inv_mass;
                    let wb = sim.nodes[st.b].inv_mass;
                    let w_sum = wa + wb;
                    if w_sum <= 1e-7 {
                        continue;
                    }
                    let alpha = st.mat.compliance() * inv_dt2;
                    let delta_lambda = (-c - alpha * st.lambda) / (w_sum + alpha);
                    st.lambda += delta_lambda;
                    let nx = dx / d;
                    let ny = dy / d;
                    if !sim.nodes[st.a].fixed {
                        sim.nodes[st.a].pos[0] -= wa * delta_lambda * nx;
                        sim.nodes[st.a].pos[1] -= wa * delta_lambda * ny;
                    }
                    if !sim.nodes[st.b].fixed {
                        sim.nodes[st.b].pos[0] += wb * delta_lambda * nx;
                        sim.nodes[st.b].pos[1] += wb * delta_lambda * ny;
                    }
                }

                // Re-latch split joint pairs during/after close
                for &(a, b) in &sim.split_pairs {
                    if !sim.nodes[a].split_latched && !sim.nodes[b].split_latched {
                        continue;
                    }
                    let pa = sim.nodes[a].pos;
                    let pb = sim.nodes[b].pos;
                    let dx = pb[0] - pa[0];
                    let dy = pb[1] - pa[1];
                    let d = (dx * dx + dy * dy).sqrt();
                    if d < 1e-5 {
                        continue;
                    }
                    let wa = sim.nodes[a].inv_mass;
                    let wb = sim.nodes[b].inv_mass;
                    let w_sum = wa + wb;
                    if w_sum <= 1e-7 {
                        continue;
                    }
                    let corr = d / w_sum;
                    let nx = dx / d;
                    let ny = dy / d;
                    if !sim.nodes[a].fixed {
                        sim.nodes[a].pos[0] += wa * corr * nx;
                        sim.nodes[a].pos[1] += wa * corr * ny;
                    }
                    if !sim.nodes[b].fixed {
                        sim.nodes[b].pos[0] -= wb * corr * nx;
                        sim.nodes[b].pos[1] -= wb * corr * ny;
                    }
                }

                // Vehicle wheelbase + road collisions
                for v in &mut sim.vehicles {
                    if !v.active || v.finished {
                        continue;
                    }
                    // Rigid wheelbase constraint
                    let dx = v.front_pos[0] - v.rear_pos[0];
                    let dy = v.front_pos[1] - v.rear_pos[1];
                    let d = (dx * dx + dy * dy).sqrt().max(1e-4);
                    let diff = (d - v.wheelbase) * 0.5 / d;
                    v.rear_pos[0] += dx * diff;
                    v.rear_pos[1] += dy * diff;
                    v.front_pos[0] -= dx * diff;
                    v.front_pos[1] -= dy * diff;

                    let wheel_inv_m = 2.0 / v.mass;
                    let wr = v.wheel_r;
                    let mut wheel_grounded = false;

                    for wheel in [&mut v.rear_pos, &mut v.front_pos] {
                        // Collide with static cliff decks
                        for &(s0, s1) in &static_segs {
                            if wheel[0] >= s0[0] - wr * 0.2 && wheel[0] <= s1[0] + wr * 0.2 {
                                let pen = (s0[1] + wr) - wheel[1];
                                if pen > 0.0 && pen < wr + 0.65 {
                                    wheel[1] += pen;
                                    wheel_grounded = true;
                                }
                            }
                        }

                        // Collide with unbroken Road struts (from above)
                        for st in &sim.struts {
                            if st.broken || st.mat != MaterialKind::Road {
                                continue;
                            }
                            let a = sim.nodes[st.a].pos;
                            let b = sim.nodes[st.b].pos;
                            let abx = b[0] - a[0];
                            let aby = b[1] - a[1];
                            let len2 = abx * abx + aby * aby;
                            if len2 < 1e-4 {
                                continue;
                            }
                            let t = (((wheel[0] - a[0]) * abx + (wheel[1] - a[1]) * aby) / len2)
                                .clamp(0.0, 1.0);
                            let closest_x = a[0] + abx * t;
                            let closest_y = a[1] + aby * t;
                            let sep_x = wheel[0] - closest_x;
                            let sep_y = wheel[1] - closest_y;
                            let dist_c = (sep_x * sep_x + sep_y * sep_y).sqrt();
                            if dist_c < wr && dist_c > 1e-5 && sep_y > -wr * 0.25 {
                                // Only resolve upward road deck support
                                let pen = wr - dist_c;
                                let nx = sep_x / dist_c;
                                let ny = (sep_y / dist_c).max(0.25);
                                let nlen = (nx * nx + ny * ny).sqrt();
                                let nx = nx / nlen;
                                let ny = ny / nlen;
                                let wa = sim.nodes[st.a].inv_mass * (1.0 - t);
                                let wb = sim.nodes[st.b].inv_mass * t;
                                let w_tot = wheel_inv_m + wa * (1.0 - t) + wb * t;
                                let k = pen / w_tot.max(1e-5);
                                wheel[0] += nx * k * wheel_inv_m;
                                wheel[1] += ny * k * wheel_inv_m;
                                if !sim.nodes[st.a].fixed {
                                    sim.nodes[st.a].pos[0] -= nx * k * wa;
                                    sim.nodes[st.a].pos[1] -= ny * k * wa;
                                }
                                if !sim.nodes[st.b].fixed {
                                    sim.nodes[st.b].pos[0] -= nx * k * wb;
                                    sim.nodes[st.b].pos[1] -= ny * k * wb;
                                }
                                wheel_grounded = true;
                            }
                        }
                    }
                    if wheel_grounded {
                        v.grounded = true;
                    }
                }
            }

            // Apply motor drive velocity along vehicle forward axis when grounded
            for v in &mut sim.vehicles {
                if !v.active || v.finished {
                    continue;
                }
                if v.grounded {
                    let dx = v.front_pos[0] - v.rear_pos[0];
                    let dy = v.front_pos[1] - v.rear_pos[1];
                    let len = (dx * dx + dy * dy).sqrt().max(1e-4);
                    let tx = (dx / len).max(0.25);
                    let ty = dy / len;
                    let tnorm = (tx * tx + ty * ty).sqrt();
                    let tx = tx / tnorm;
                    let ty = ty / tnorm;
                    let desired = v.target_speed * dt_sub;
                    for (p, prev) in [
                        (&mut v.rear_pos, &mut v.rear_prev),
                        (&mut v.front_pos, &mut v.front_prev),
                    ] {
                        let cur_x = p[0] - prev[0];
                        let cur_y = p[1] - prev[1];
                        let cur_proj = cur_x * tx + cur_y * ty;
                        let boost = (desired - cur_proj) * 0.28;
                        p[0] += tx * boost;
                        p[1] += ty * boost;
                    }
                    v.wheel_spin += v.target_speed * dt_sub / v.wheel_r;
                    v.grounded = false;
                } else {
                    v.wheel_spin += v.target_speed * dt_sub * 0.35 / v.wheel_r;
                }
            }

            // Measure stress from XPBD lambda (force = |lambda| / dt_sub^2)
            for st in &mut sim.struts {
                if st.broken {
                    st.stress = 0.0;
                    continue;
                }
                let force = st.lambda * inv_dt2;
                let limit = if force <= 0.0 {
                    // Tension (lambda < 0 pulls nodes together)
                    st.mat.max_tension()
                } else {
                    if st.mat.is_tension_only() {
                        0.0
                    } else {
                        st.mat.max_compression()
                    }
                };
                let ratio = if limit > 1.0 {
                    (force.abs() / limit).min(2.0)
                } else {
                    0.0
                };
                // Smooth stress for readable color transitions while keeping spikes responsive
                st.stress = st.stress * 0.72 + ratio * 0.28;
                frame_max_stress = frame_max_stress.max(st.stress);
                if st.stress >= 1.0 {
                    st.overload_timer += dt_sub;
                    if st.overload_timer > 0.075 {
                        st.broken = true;
                        snapped_any = true;
                        sim.broken_count += 1;
                        let mid = [
                            0.5 * (sim.nodes[st.a].pos[0] + sim.nodes[st.b].pos[0]),
                            0.5 * (sim.nodes[st.a].pos[1] + sim.nodes[st.b].pos[1]),
                        ];
                        for k in 0..4 {
                            let ang = (k as f32 * 1.57) + sim.elapsed * 3.0;
                            sim.debris.push(DebrisParticle {
                                pos: mid,
                                vel: [ang.cos() * 2.8, ang.sin().abs() * 3.4 + 1.2],
                                rot: ang,
                                vrot: (k as f32 - 1.5) * 6.0,
                                life: 0.0,
                                max_life: 2.2,
                                mat: st.mat,
                            });
                        }
                    }
                } else {
                    st.overload_timer = (st.overload_timer - dt_sub * 0.5).max(0.0);
                }
            }
        }

        if snapped_any {
            self.sfx_queue.push_back(PolyBridgeSfx::Snap);
            self.ui_dirty = true;
        }

        sim.current_max_stress = frame_max_stress.clamp(0.0, 1.5);
        sim.max_stress_seen = sim.max_stress_seen.max(sim.current_max_stress);

        // 3. Check boat mast collision (only during active BoatCross phase)
        if sim.phase == SimPhase::BoatCross {
            if let Some(boat) = &sim.boat {
                if boat.active {
                    let bx0 = boat.x - 0.35;
                    let bx1 = boat.x + 0.35;
                    let mast_top = boat.spec.deck_y + boat.spec.mast_height;
                    for st in &sim.struts {
                        if st.broken {
                            continue;
                        }
                        let a = sim.nodes[st.a].pos;
                        let b = sim.nodes[st.b].pos;
                        let seg_min_x = a[0].min(b[0]);
                        let seg_max_x = a[0].max(b[0]);
                        if seg_max_x >= bx0 && seg_min_x <= bx1 {
                            let sample_x = boat.x.clamp(seg_min_x, seg_max_x);
                            let dx = b[0] - a[0];
                            let seg_y = if dx.abs() > 1e-4 {
                                let t = ((sample_x - a[0]) / dx).clamp(0.0, 1.0);
                                a[1] + (b[1] - a[1]) * t
                            } else {
                                a[1].min(b[1])
                            };
                            if seg_y < mast_top - 0.12 {
                                sim.outcome = SimOutcome::Failed(FailReason::BoatHit);
                                self.sfx_queue.push_back(PolyBridgeSfx::Snap);
                                self.ui_dirty = true;
                                return;
                            }
                        }
                    }
                }
            }
        }

        // 4. Check vehicle splash / goal / timeout
        let mut all_finished = true;
        for v in &mut sim.vehicles {
            if v.finished {
                continue;
            }
            all_finished = false;
            let c = v.center();
            if c[1] < water_y + 0.18 {
                sim.outcome = SimOutcome::Failed(FailReason::Splash);
                self.sfx_queue.push_back(PolyBridgeSfx::Splash);
                self.ui_dirty = true;
                return;
            }
            if v.active && v.front_pos[0] >= v.goal_x && c[1] >= v.goal_y - 1.4 {
                v.finished = true;
            }
            if c[0] > world_half_w + 5.0 {
                v.finished = true;
            }
        }

        if all_finished && (!sim.has_hydraulic_phase || sim.hydraulic_completed) {
            let mut stars = 1u8;
            if sim.cost <= sim.budget {
                stars += 1;
            }
            if sim.broken_count == 0 {
                stars += 1;
            }
            sim.earned_stars = stars;
            sim.outcome = SimOutcome::Victory;
            self.sfx_queue.push_back(PolyBridgeSfx::Victory);
            if !is_sandbox {
                if self.save.stars[level_idx] < stars {
                    self.save.stars[level_idx] = stars;
                    self.save_dirty = true;
                }
                let prev_best = self.save.best_cost[level_idx];
                if prev_best == 0 || sim.cost < prev_best {
                    self.save.best_cost[level_idx] = sim.cost;
                    self.save_dirty = true;
                }
            }
            self.ui_dirty = true;
        } else if sim.elapsed > 28.0 {
            sim.outcome = SimOutcome::Failed(FailReason::Stuck);
            self.ui_dirty = true;
        }
    }

    // ---- Reference bridge builders (used by preview scenes & unit tests) ----

    pub fn build_reference_truss_level1(&mut self) {
        self.load_level(0);
        self.blueprint = Blueprint::from_level(self.level());
        // Deck (-4..4, y=0)
        let xs = [-4.0, -2.0, 0.0, 2.0, 4.0];
        for w in xs.windows(2) {
            self.blueprint.add_strut_pos([w[0], 0.0], [w[1], 0.0], MaterialKind::Road);
        }
        // Upper wooden truss + lower diagonal braces
        let tops = [[-3.0, 1.5], [-1.0, 1.5], [1.0, 1.5], [3.0, 1.5]];
        for w in tops.windows(2) {
            self.blueprint.add_strut_pos(w[0], w[1], MaterialKind::Wood);
        }
        let diagonals = [
            ([-4.0, 0.0], [-3.0, 1.5]),
            ([-3.0, 1.5], [-2.0, 0.0]),
            ([-2.0, 0.0], [-1.0, 1.5]),
            ([-1.0, 1.5], [0.0, 0.0]),
            ([0.0, 0.0], [1.0, 1.5]),
            ([1.0, 1.5], [2.0, 0.0]),
            ([2.0, 0.0], [3.0, 1.5]),
            ([3.0, 1.5], [4.0, 0.0]),
            ([-4.0, -2.0], [-2.0, 0.0]),
            ([4.0, -2.0], [2.0, 0.0]),
        ];
        for (a, b) in diagonals {
            self.blueprint.add_strut_pos(a, b, MaterialKind::Wood);
        }
        self.ui_dirty = true;
    }

    pub fn build_reference_suspension_level3(&mut self) {
        self.load_level(2);
        self.blueprint = Blueprint::from_level(self.level());
        let xs = [-7.0, -5.0, -3.0, -1.0, 1.0, 3.0, 5.0, 7.0];
        for w in xs.windows(2) {
            self.blueprint.add_strut_pos([w[0], 0.0], [w[1], 0.0], MaterialKind::Road);
        }
        // Twin towers (3.0m) anchored back to cliff abutments
        for sx in [-5.0, 5.0] {
            self.blueprint.add_strut_pos([sx, 0.0], [sx, 3.0], MaterialKind::Wood);
            self.blueprint.add_strut_pos([if sx < 0.0 { -7.0 } else { 7.0 }, 0.0], [sx, 3.0], MaterialKind::Steel);
            self.blueprint.add_strut_pos([if sx < 0.0 { -7.0 } else { 7.0 }, -2.0], [sx, 0.0], MaterialKind::Steel);
        }
        // Suspension cables from tower tops to mid-span deck
        for tx in [-3.0, -1.0, 1.0] {
            self.blueprint.add_strut_pos([-5.0, 3.0], [tx, 0.0], MaterialKind::Cable);
        }
        for tx in [-1.0, 1.0, 3.0] {
            self.blueprint.add_strut_pos([5.0, 3.0], [tx, 0.0], MaterialKind::Cable);
        }
        // Under-arch wooden ribs + diagonals (classic Poly Bridge canyon arch)
        let under = [
            ([-7.0, -2.0], [-5.0, -1.2]),
            ([-5.0, -1.2], [-3.0, -0.7]),
            ([-3.0, -0.7], [-1.0, -0.45]),
            ([-1.0, -0.45], [1.0, -0.45]),
            ([1.0, -0.45], [3.0, -0.7]),
            ([3.0, -0.7], [5.0, -1.2]),
            ([5.0, -1.2], [7.0, -2.0]),
        ];
        for (a, b) in under {
            self.blueprint.add_strut_pos(a, b, MaterialKind::Wood);
        }
        for (ux, uy, dx) in [
            (-5.0, -1.2, -5.0),
            (-3.0, -0.7, -3.0),
            (-1.0, -0.45, -1.0),
            (1.0, -0.45, 1.0),
            (3.0, -0.7, 3.0),
            (5.0, -1.2, 5.0),
        ] {
            self.blueprint.add_strut_pos([ux, uy], [dx, 0.0], MaterialKind::Wood);
        }
        for (a, b) in [
            ([-7.0, 0.0], [-5.0, -1.2]),
            ([7.0, 0.0], [5.0, -1.2]),
            ([-5.0, 0.0], [-3.0, -0.7]),
            ([5.0, 0.0], [3.0, -0.7]),
            ([-3.0, 0.0], [-1.0, -0.45]),
            ([3.0, 0.0], [1.0, -0.45]),
        ] {
            self.blueprint.add_strut_pos(a, b, MaterialKind::Wood);
        }
        self.ui_dirty = true;
    }

    pub fn build_reference_heavy_level5(&mut self) {
        self.load_level(4);
        self.blueprint = Blueprint::from_level(self.level());
        let xs = [-7.0, -5.0, -3.0, -1.0, 1.0, 3.0, 5.0, 7.0];
        for w in xs.windows(2) {
            self.blueprint.add_strut_pos([w[0], 0.0], [w[1], 0.0], MaterialKind::Road);
        }
        let tops = [[-5.0, 2.0], [-3.0, 2.0], [-1.0, 2.0], [1.0, 2.0], [3.0, 2.0], [5.0, 2.0]];
        for w in tops.windows(2) {
            self.blueprint.add_strut_pos(w[0], w[1], MaterialKind::Steel);
        }
        for sx in [-5.0, -3.0, -1.0, 1.0, 3.0, 5.0] {
            self.blueprint.add_strut_pos([sx, 0.0], [sx, 2.0], MaterialKind::Steel);
        }
        for (a, b) in [
            ([-7.0, 0.0], [-5.0, 2.0]),
            ([-5.0, 2.0], [-3.0, 0.0]),
            ([-3.0, 2.0], [-1.0, 0.0]),
            ([-1.0, 0.0], [1.0, 2.0]),
            ([1.0, 0.0], [3.0, 2.0]),
            ([3.0, 0.0], [5.0, 2.0]),
            ([5.0, 2.0], [7.0, 0.0]),
            ([-7.0, -2.5], [-5.0, 0.0]),
            ([7.0, -2.5], [5.0, 0.0]),
            ([-7.0, -2.5], [-3.0, 0.0]),
            ([7.0, -2.5], [3.0, 0.0]),
        ] {
            self.blueprint.add_strut_pos(a, b, MaterialKind::Steel);
        }
        self.ui_dirty = true;
    }

    pub fn build_reference_hydraulic_level6(&mut self) {
        self.load_level(5);
        self.blueprint = Blueprint::from_level(self.level());
        // Clean 10m drawbridge: rigid approaches to hinge pivots (-2.5,0) & (2.5,0),
        // split center joint at (0,0), hydraulic pistons pull both leaves cleanly upward.
        for (a, b) in [
            ([-5.0, 0.0], [-2.5, 0.0]),
            ([-2.5, 0.0], [0.0, 0.0]),
            ([0.0, 0.0], [2.5, 0.0]),
            ([2.5, 0.0], [5.0, 0.0]),
        ] {
            self.blueprint.add_strut_pos(a, b, MaterialKind::Road);
        }
        // Mark center joint (0, 0) as split hinge!
        if let Some(id) = self.blueprint.find_joint_near([0.0, 0.0], 0.2) {
            if let Some(idx) = self.blueprint.joint_idx(id) {
                self.blueprint.joints[idx].is_split = true;
            }
        }
        // Rigid steel towers & lower braces ONLY up to the fixed hinge pivots
        for (a, b) in [
            ([-5.0, 0.0], [-2.5, 2.5]),
            ([-2.5, 0.0], [-2.5, 2.5]),
            ([-5.0, -2.0], [-2.5, 0.0]),
            ([5.0, 0.0], [2.5, 2.5]),
            ([2.5, 0.0], [2.5, 2.5]),
            ([5.0, -2.0], [2.5, 0.0]),
        ] {
            self.blueprint.add_strut_pos(a, b, MaterialKind::Steel);
        }
        // Hydraulic pistons attached directly from tower tops to split leaf tips (3.54m <= 4.5m)
        self.blueprint.add_strut_pos([-2.5, 2.5], [0.0, 0.0], MaterialKind::Hydraulic);
        self.blueprint.add_strut_pos([2.5, 2.5], [0.0, 0.0], MaterialKind::Hydraulic);
        self.ui_dirty = true;
    }

    pub fn build_reference_ramp_level7(&mut self) {
        self.load_level(6);
        self.blueprint = Blueprint::from_level(self.level());
        // Left upward jump ramp
        let ramp = [[-7.0, 0.0], [-5.0, 0.4], [-3.0, 1.0], [-1.0, 1.8]];
        for w in ramp.windows(2) {
            self.blueprint.add_strut_pos(w[0], w[1], MaterialKind::Road);
        }
        for (a, b) in [
            ([-7.0, -2.0], [-5.0, 0.4]),
            ([-7.0, -2.0], [-3.0, -1.0]),
            ([-3.0, -1.0], [-5.0, 0.4]),
            ([-3.0, -1.0], [-3.0, 1.0]),
            ([-3.0, -1.0], [-1.0, 1.8]),
            ([-5.0, 0.4], [-3.0, -1.0]),
        ] {
            self.blueprint.add_strut_pos(a, b, MaterialKind::Steel);
        }
        // Short landing pad on right side
        self.blueprint.add_strut_pos([5.0, -1.0], [7.0, -1.0], MaterialKind::Road);
        self.blueprint.add_strut_pos([7.0, -3.0], [5.0, -1.0], MaterialKind::Steel);
        self.ui_dirty = true;
    }

    fn drag_place(&mut self, a: [f32; 2], b: [f32; 2], mat: MaterialKind) -> bool {
        self.set_material(mat);
        self.start_drag(a);
        self.update_drag(b);
        self.finish_drag()
    }

    fn build_level1_playtest_road(&mut self) {
        self.load_level(0);
        for &(a, b) in &[
            ([-2.0, 0.0], [0.0, 0.0]),
            ([0.0, 0.0], [2.0, 0.0]),
            ([2.0, 0.0], [4.0, 0.0]),
        ] {
            let _ = self.drag_place(a, b, MaterialKind::Road);
        }
        self.set_material(MaterialKind::Wood);
    }

    fn build_level1_playtest_truss(&mut self) {
        self.build_level1_playtest_road();
        for &(a, b) in &[
            ([-4.0, 0.0], [-3.0, 2.0]),
            ([-3.0, 2.0], [-2.0, 0.0]),
            ([-2.0, 0.0], [-1.0, 2.0]),
            ([-1.0, 2.0], [0.0, 0.0]),
            ([0.0, 0.0], [1.0, 2.0]),
            ([1.0, 2.0], [2.0, 0.0]),
            ([2.0, 0.0], [3.0, 2.0]),
            ([3.0, 2.0], [4.0, 0.0]),
            ([-3.0, 2.0], [-1.0, 2.0]),
            ([-1.0, 2.0], [1.0, 2.0]),
            ([1.0, 2.0], [3.0, 2.0]),
            ([-4.0, -2.0], [-2.0, 0.0]),
            ([4.0, -2.0], [2.0, 0.0]),
        ] {
            let _ = self.drag_place(a, b, MaterialKind::Wood);
        }
    }

    pub fn prepare_preview_scene(&mut self, scene: &str) {
        match scene {
            "pt1_start" => {
                self.load_level(0);
            }
            "pt2_road" => {
                self.build_level1_playtest_road();
            }
            "pt3_truss" => {
                self.build_level1_playtest_truss();
            }
            "pt4_crossing" => {
                self.build_level1_playtest_truss();
                self.start_sim();
                for _ in 0..15 {
                    self.step_fixed(FIXED_DT);
                }
                self.set_camera_preset(CameraPreset::Cinema3D);
                self.cam_target_yaw = -0.46;
                self.cam_target_pitch = 0.22;
                self.cam_target_zoom = 0.88;
                self.snap_camera_to_target();
            }
            "pt5_victory" => {
                self.build_level1_playtest_truss();
                self.start_sim();
                for _ in 0..1000 {
                    self.step_fixed(FIXED_DT);
                    if self.sim.as_ref().is_some_and(|s| s.outcome != SimOutcome::Running) {
                        break;
                    }
                }
                self.set_camera_preset(CameraPreset::Cinema3D);
                self.cam_target_yaw = -0.42;
                self.cam_target_pitch = 0.21;
                self.cam_target_zoom = 0.92;
                self.snap_camera_to_target();
            }
            "build" => {
                self.load_level(1);
                self.blueprint = Blueprint::from_level(self.level());
                for x in [-6.0, -4.0, -2.0, 0.0, 2.0] {
                    self.blueprint.add_strut_pos([x, 0.0], [x + 2.0, 0.0], MaterialKind::Road);
                }
                for (a, b) in [
                    ([-6.0, 0.0], [-5.0, 1.6]),
                    ([-5.0, 1.6], [-4.0, 0.0]),
                    ([-5.0, 1.6], [-3.0, 1.6]),
                    ([-4.0, 0.0], [-3.0, 1.6]),
                    ([-3.0, 1.6], [-2.0, 0.0]),
                    ([-3.0, 1.6], [-1.0, 1.6]),
                    ([-2.0, 0.0], [-1.0, 1.6]),
                    ([-1.0, 1.6], [0.0, 0.0]),
                    ([-6.0, -2.0], [-4.0, 0.0]),
                    ([-6.0, -2.0], [-4.0, -1.2]),
                    ([-4.0, -1.2], [-4.0, 0.0]),
                    ([-4.0, -1.2], [-2.0, 0.0]),
                ] {
                    self.blueprint.add_strut_pos(a, b, MaterialKind::Wood);
                }
                self.selected_mat = MaterialKind::Wood;
                self.tool = BuildTool::Build;
                self.grid_snap = true;
                self.sim = None;
                // Show active drag preview from top truss node to right
                if let Some(fid) = self.blueprint.find_joint_near([-1.0, 1.6], 0.25) {
                    let from = [-1.0, 1.6];
                    let to = [1.0, 1.6];
                    let len = dist(from, to);
                    self.drag = Some(DragPreview {
                        from_joint: fid,
                        from,
                        to,
                        snap_joint: None,
                        mat: MaterialKind::Wood,
                        len,
                        cost: MaterialKind::Wood.cost_for_len(len),
                        valid: true,
                        reason: "",
                        snap_guides: vec![([0.0, 0.0], to)],
                    });
                }
                self.cam_target_yaw = -0.14;
                self.cam_target_pitch = 0.14;
                self.cam_target_zoom = 0.96;
                self.snap_camera_to_target();
            }
            "sim" => {
                self.build_reference_suspension_level3();
                self.start_sim();
                // Stop earlier so after offscreen capture warmup frames the red pickup sits dead-center on the bridge
                for _ in 0..55 {
                    self.step_fixed(FIXED_DT);
                }
                self.set_camera_preset(CameraPreset::Cinema3D);
                self.cam_target_yaw = -0.56;
                self.cam_target_pitch = 0.24;
                self.cam_target_zoom = 0.86;
                self.snap_camera_to_target();
            }
            "hydraulic" => {
                self.build_reference_hydraulic_level6();
                self.start_sim();
                // Start at end of HydraulicOpen so after offscreen capture warmup the vessel sits dead-center under open leaves
                for _ in 0..108 {
                    self.step_fixed(FIXED_DT);
                }
                self.set_camera_preset(CameraPreset::Cinema3D);
                self.cam_target_yaw = -0.54;
                self.cam_target_pitch = 0.23;
                self.cam_target_zoom = 0.85;
                self.snap_camera_to_target();
            }
            "victory" => {
                self.build_reference_hydraulic_level6();
                self.start_sim();
                for _ in 0..1000 {
                    self.step_fixed(FIXED_DT);
                    if self.sim.as_ref().is_some_and(|s| s.outcome != SimOutcome::Running) {
                        break;
                    }
                }
                self.set_camera_preset(CameraPreset::Cinema3D);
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

#[inline]
pub fn dist2(a: [f32; 2], b: [f32; 2]) -> f32 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    dx * dx + dy * dy
}

#[inline]
pub fn dist(a: [f32; 2], b: [f32; 2]) -> f32 {
    dist2(a, b).sqrt()
}

pub fn point_to_segment_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let abx = b[0] - a[0];
    let aby = b[1] - a[1];
    let len2 = abx * abx + aby * aby;
    if len2 < 1e-6 {
        return dist(p, a);
    }
    let t = (((p[0] - a[0]) * abx + (p[1] - a[1]) * aby) / len2).clamp(0.0, 1.0);
    dist(p, [a[0] + abx * t, a[1] + aby * t])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_until_done(game: &mut PolyBridgeGame, max_secs: f32) -> SimOutcome {
        let steps = (max_secs / FIXED_DT) as usize;
        for _ in 0..steps {
            game.step_fixed(FIXED_DT);
            if let Some(sim) = &game.sim {
                if sim.outcome != SimOutcome::Running {
                    return sim.outcome;
                }
            }
        }
        game.sim.as_ref().map(|s| s.outcome).unwrap_or(SimOutcome::Running)
    }

    #[test]
    fn all_13_levels_valid() {
        let levels = build_levels();
        assert_eq!(levels.len(), 13);
        assert_eq!(levels[SANDBOX_INDEX].name, "自由沙盒 · 无限创意");
        for (i, lvl) in levels.iter().enumerate() {
            assert_eq!(lvl.index, i);
            assert!(lvl.budget > 0);
            assert!(!lvl.anchors.is_empty());
            assert!(!lvl.vehicles.is_empty());
            assert!(!lvl.allowed_mats.is_empty());
        }
    }

    #[test]
    fn blueprint_edit_undo_redo_and_cost() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.load_level(1);
        assert_eq!(g.current_cost(), 0);
        g.set_material(MaterialKind::Wood);
        g.start_drag([-6.0, 0.0]);
        g.update_drag([-4.0, 0.0]);
        assert!(g.finish_drag());
        assert_eq!(g.current_cost(), 140);
        assert_eq!(g.blueprint.struts.len(), 1);
        assert!(g.undo());
        assert_eq!(g.blueprint.struts.len(), 0);
        assert!(g.redo());
        assert_eq!(g.blueprint.struts.len(), 1);
        assert!(g.delete_at([-5.0, 0.0]));
        assert_eq!(g.blueprint.struts.len(), 0);
    }

    #[test]
    fn drag_rejects_over_max_length() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.load_level(1);
        g.set_material(MaterialKind::Wood);
        g.start_drag([-6.0, 0.0]);
        g.update_drag([0.0, 0.0]); // 6.0m > Wood max_len 3.25
        let preview = g.drag.as_ref().unwrap();
        assert!(!preview.valid);
        assert_eq!(preview.reason, "超出最大长度");
        assert!(!g.finish_drag());
    }

    #[test]
    fn cable_is_tension_only_and_slacks_under_compression() {
        assert!(MaterialKind::Cable.is_tension_only());
        assert_eq!(MaterialKind::Cable.max_compression(), 0.0);
        assert!(MaterialKind::Cable.max_tension() > 1500.0);
    }

    #[test]
    fn hydraulic_cost_is_flat() {
        assert_eq!(MaterialKind::Hydraulic.cost_for_len(1.0), 350);
        assert_eq!(MaterialKind::Hydraulic.cost_for_len(3.8), 350);
    }

    #[test]
    fn empty_bridge_causes_splash_fail() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.load_level(0);
        g.blueprint = Blueprint::from_level(g.level());
        g.start_sim();
        let outcome = run_until_done(&mut g, 8.0);
        assert_eq!(outcome, SimOutcome::Failed(FailReason::Splash));
    }

    #[test]
    fn level1_reference_truss_passes() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.build_reference_truss_level1();
        g.start_sim();
        let outcome = run_until_done(&mut g, 14.0);
        assert_eq!(outcome, SimOutcome::Victory, "sim: {:?}", g.sim.as_ref().map(|s| (s.vehicles[0].center(), s.broken_count, s.max_stress_seen)));
        let sim = g.sim.as_ref().unwrap();
        assert!(sim.earned_stars >= 2);
    }

    #[test]
    fn level3_suspension_bridge_passes() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.build_reference_suspension_level3();
        g.start_sim();
        let mut first_break = None;
        for step in 0..960 {
            g.step_fixed(FIXED_DT);
            if first_break.is_none() {
                if let Some(sim) = &g.sim {
                    if let Some(st) = sim.struts.iter().find(|s| s.broken) {
                        first_break = Some((step, st.mat, st.rest_len, sim.nodes[st.a].pos, sim.nodes[st.b].pos, sim.vehicles[0].center()));
                    }
                    if sim.outcome != SimOutcome::Running {
                        break;
                    }
                }
            } else if g.sim.as_ref().unwrap().outcome != SimOutcome::Running {
                break;
            }
        }
        let outcome = g.sim.as_ref().unwrap().outcome;
        assert_eq!(outcome, SimOutcome::Victory, "first_break: {:?}, sim: {:?}", first_break, g.sim.as_ref().map(|s| (s.vehicles[0].center(), s.broken_count, s.max_stress_seen)));
    }

    #[test]
    fn level5_heavy_truck_steel_bridge_passes() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.build_reference_heavy_level5();
        g.start_sim();
        let outcome = run_until_done(&mut g, 18.0);
        assert_eq!(outcome, SimOutcome::Victory, "sim: {:?}", g.sim.as_ref().map(|s| (s.vehicles[0].center(), s.broken_count, s.max_stress_seen)));
    }

    #[test]
    fn level6_hydraulic_drawbridge_phases_and_split() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.build_reference_hydraulic_level6();
        g.start_sim();
        assert_eq!(g.sim.as_ref().unwrap().phase, SimPhase::HydraulicOpen);
        assert!(!g.sim.as_ref().unwrap().split_pairs.is_empty());
        // Step into BoatCross
        for _ in 0..140 {
            g.step_fixed(FIXED_DT);
        }
        assert_eq!(g.sim.as_ref().unwrap().phase, SimPhase::BoatCross);
        assert!(g.sim.as_ref().unwrap().hydraulic_ratio < 0.7);
    }

    #[test]
    fn level6_hydraulic_full_victory_passes() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.build_reference_hydraulic_level6();
        g.start_sim();
        let outcome = run_until_done(&mut g, 20.0);
        let sim = g.sim.as_ref().unwrap();
        assert_eq!(
            outcome,
            SimOutcome::Victory,
            "phase: {:?}, broken: {}, cost: {}/{}, truck: {:?}, max_stress: {}",
            sim.phase,
            sim.broken_count,
            sim.cost,
            sim.budget,
            sim.vehicles[0].center(),
            sim.max_stress_seen
        );
        assert_eq!(sim.broken_count, 0);
        assert!(sim.cost <= sim.budget, "cost {} > budget {}", sim.cost, sim.budget);
        assert_eq!(sim.earned_stars, 3);
    }

    #[test]
    fn over_budget_caps_victory_at_two_stars() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.build_reference_truss_level1();
        g.start_sim();
        if let Some(sim) = &mut g.sim {
            sim.budget = 100; // force over-budget
            sim.cost = 2500;
            sim.broken_count = 0;
            if let Some(v) = sim.vehicles.first_mut() {
                v.finished = true;
            }
        }
        let outcome = run_until_done(&mut g, 1.0);
        assert_eq!(outcome, SimOutcome::Victory);
        assert_eq!(g.sim.as_ref().unwrap().earned_stars, 2);
    }

    #[test]
    fn toggle_split_ignores_anchors() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.load_level(5);
        assert!(!g.toggle_split_at([-6.0, 0.0]));
        g.blueprint.add_strut_pos([-6.0, 0.0], [-4.0, 0.0], MaterialKind::Road);
        assert!(g.toggle_split_at([-4.0, 0.0]));
    }

    #[test]
    fn camera_presets_orbit_and_zoom_clamp() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.set_camera_preset(CameraPreset::Cinema3D);
        assert!((g.cam_target_yaw - (-0.54)).abs() < 1e-4);
        assert!(!g.cam_manual_orbit);

        // Build mode clamps yaw to [-1.25, 1.25]
        g.orbit_by(5.0, 2.0);
        assert!(g.cam_manual_orbit);
        assert!((g.cam_target_yaw - 1.25).abs() < 1e-4);
        assert!((g.cam_target_pitch - 0.86).abs() < 1e-4);

        // Zoom clamping
        g.zoom_by(0.1);
        assert!((g.cam_target_zoom - 0.50).abs() < 1e-4);
        g.zoom_by(10.0);
        assert!((g.cam_target_zoom - 1.65).abs() < 1e-4);

        // Sim mode allows full 360 orbit [-PI, PI]
        g.start_sim();
        g.orbit_by(10.0, -5.0);
        assert!((g.cam_target_yaw - std::f32::consts::PI).abs() < 1e-4);
        assert!((g.cam_target_pitch - 0.04).abs() < 1e-4);
    }

    #[test]
    fn playtest_level1_integer_grid_full_run() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.load_level(0);
        assert_eq!(g.selected_mat, MaterialKind::Road);
        assert!(g.grid_snap);
        for &(a, b) in &[
            ([-2.0, 0.0], [0.0, 0.0]),
            ([0.0, 0.0], [2.0, 0.0]),
            ([2.0, 0.0], [4.0, 0.0]),
        ] {
            assert!(g.drag_place(a, b, MaterialKind::Road), "road {:?}->{:?}", a, b);
        }
        for &(a, b) in &[
            ([-4.0, 0.0], [-3.0, 2.0]),
            ([-3.0, 2.0], [-2.0, 0.0]),
            ([-2.0, 0.0], [-1.0, 2.0]),
            ([-1.0, 2.0], [0.0, 0.0]),
            ([0.0, 0.0], [1.0, 2.0]),
            ([1.0, 2.0], [2.0, 0.0]),
            ([2.0, 0.0], [3.0, 2.0]),
            ([3.0, 2.0], [4.0, 0.0]),
            ([-3.0, 2.0], [-1.0, 2.0]),
            ([-1.0, 2.0], [1.0, 2.0]),
            ([1.0, 2.0], [3.0, 2.0]),
            ([-4.0, -2.0], [-2.0, 0.0]),
            ([4.0, -2.0], [2.0, 0.0]),
        ] {
            assert!(g.drag_place(a, b, MaterialKind::Wood), "wood {:?}->{:?}", a, b);
        }
        g.start_sim();
        let outcome = run_until_done(&mut g, 16.0);
        let sim = g.sim.as_ref().unwrap();
        assert_eq!(
            outcome,
            SimOutcome::Victory,
            "broken: {}, cost: {}/{}, stress: {}, truck: {:?}",
            sim.broken_count,
            sim.cost,
            sim.budget,
            sim.max_stress_seen,
            sim.vehicles[0].center()
        );
        assert_eq!(sim.broken_count, 0);
        assert!(sim.cost <= sim.budget, "cost {} > budget {}", sim.cost, sim.budget);
        assert_eq!(sim.earned_stars, 3);
    }

    #[test]
    fn playtest_level1_road_only_collapses() {
        let mut g = PolyBridgeGame::new(PolyBridgeSave::default());
        g.build_level1_playtest_road();
        g.start_sim();
        let outcome = run_until_done(&mut g, 10.0);
        assert_eq!(outcome, SimOutcome::Failed(FailReason::Splash));
    }
}
