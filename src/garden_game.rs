use super::*;

pub(super) const GARDEN_ROWS: usize = 5;
pub(super) const GARDEN_COLS: usize = 9;
pub(super) const GARDEN_TOTAL_STAGES: u8 = 18;
const GARDEN_STEP: f32 = 1. / 120.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GardenScreen {
    Battle,
    Chapters,
    Loadout,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GardenChapter {
    Sunlight,
    SunsetFog,
    MoonlightNight,
}

impl GardenChapter {
    pub(super) fn from_stage(stage: u8) -> Self {
        match stage {
            1..=6 => Self::Sunlight,
            7..=12 => Self::SunsetFog,
            _ => Self::MoonlightNight,
        }
    }

    pub(super) fn index(self) -> u8 {
        match self {
            Self::Sunlight => 0,
            Self::SunsetFog => 1,
            Self::MoonlightNight => 2,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Sunlight => "阳光前院",
            Self::SunsetFog => "黄昏迷雾",
            Self::MoonlightNight => "月夜后院",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GardenPlantKind {
    Sunflower,
    Pea,
    Nut,
    Frost,
    Chili,
    Cherry,
    Mine,
    Threepeater,
    Reed,
    Corn,
}

impl GardenPlantKind {
    pub(super) const ALL: [Self; 10] = [
        Self::Sunflower,
        Self::Pea,
        Self::Nut,
        Self::Frost,
        Self::Chili,
        Self::Cherry,
        Self::Mine,
        Self::Threepeater,
        Self::Reed,
        Self::Corn,
    ];

    pub(super) fn index(self) -> usize {
        match self {
            Self::Sunflower => 0,
            Self::Pea => 1,
            Self::Nut => 2,
            Self::Frost => 3,
            Self::Chili => 4,
            Self::Cherry => 5,
            Self::Mine => 6,
            Self::Threepeater => 7,
            Self::Reed => 8,
            Self::Corn => 9,
        }
    }

    pub(super) fn cost(self) -> u32 {
        [50, 100, 75, 125, 150, 150, 25, 225, 175, 125][self.index()]
    }

    pub(super) fn cooldown(self) -> f32 {
        [1.5, 1., 3., 2.5, 14., 14., 4., 3.5, 3., 2.5][self.index()]
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Sunflower => "向日葵",
            Self::Pea => "豌豆射手",
            Self::Nut => "坚果卫士",
            Self::Frost => "冰霜花",
            Self::Chili => "火爆辣椒",
            Self::Cherry => "樱桃炸弹",
            Self::Mine => "土豆地雷",
            Self::Threepeater => "三线射手",
            Self::Reed => "闪电芦苇",
            Self::Corn => "玉米投手",
        }
    }

    pub(super) fn short_name(self) -> &'static str {
        match self {
            Self::Sunflower => "向日",
            Self::Pea => "豌豆",
            Self::Nut => "坚果",
            Self::Frost => "冰霜",
            Self::Chili => "辣椒",
            Self::Cherry => "樱桃",
            Self::Mine => "土豆",
            Self::Threepeater => "三线",
            Self::Reed => "闪电",
            Self::Corn => "玉米",
        }
    }

    pub(super) fn hint(self) -> &'static str {
        match self {
            Self::Sunflower => "稳定产阳光；同格叠种升阶双子向日葵",
            Self::Pea => "直线射手；可与豌豆/冰霜/玉米融合升级",
            Self::Nut => "高血量拦截；叠种辣椒升阶熔岩反伤坚果",
            Self::Frost => "冰弹减速；可与豌豆/闪电芦苇融合升级",
            Self::Chili => "清空整条草地；种在坚果上变熔岩坚果",
            Self::Cherry => "瞬发 3×3 范围爆破清场",
            Self::Mine => "低费潜伏，就绪后秒杀地面重甲敌人",
            Self::Threepeater => "同时覆盖上中下三路齐射，克制气球",
            Self::Reed => "连锁电弧跳跃 4 目标，破盾且打气球",
            Self::Corn => "越盾抛射玉米，概率丢黄油定身 3 秒",
        }
    }

    pub(super) fn is_fusible(self) -> bool {
        matches!(
            self,
            Self::Sunflower
                | Self::Pea
                | Self::Nut
                | Self::Frost
                | Self::Chili
                | Self::Reed
                | Self::Corn
        )
    }

    fn health(self) -> f32 {
        match self {
            Self::Nut => 620.,
            Self::Mine => 95.,
            _ => 125.,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GardenFusion {
    None,
    TwinSunflower,
    DoublePea,
    FrostTwin,
    LavaNut,
    StormReed,
    ButterCannon,
}

impl GardenFusion {
    pub(super) fn badge(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::TwinSunflower => Some("★2 双子"),
            Self::DoublePea => Some("★2 双发"),
            Self::FrostTwin => Some("★2 冰双"),
            Self::LavaNut => Some("★2 熔岩坚果"),
            Self::StormReed => Some("★2 雷霜风暴苇"),
            Self::ButterCannon => Some("★2 爆裂玉米"),
        }
    }

    pub(super) fn desc(self) -> &'static str {
        match self {
            Self::None => "",
            Self::TwinSunflower => "双倍产阳光 · 每次 +50",
            Self::DoublePea => "双发高速压制 · 火力翻倍",
            Self::FrostTwin => "双发冰弹 · 减速 50%",
            Self::LavaNut => "高血量 + 啃咬持续反伤灼烧",
            Self::StormReed => "5目标冰电连锁 · 穿透迷雾",
            Self::ButterCannon => "高频抛射 · 黄油定身翻倍",
        }
    }
}

pub(super) fn fusion_recipe(
    existing: &GardenPlant,
    incoming: GardenPlantKind,
) -> Option<(GardenFusion, GardenPlantKind, &'static str)> {
    if existing.fusion != GardenFusion::None {
        return None;
    }
    match (existing.kind, incoming) {
        (GardenPlantKind::Sunflower, GardenPlantKind::Sunflower) => {
            Some((GardenFusion::TwinSunflower, GardenPlantKind::Sunflower, "★2 双子向日葵"))
        }
        (GardenPlantKind::Pea, GardenPlantKind::Pea) => {
            Some((GardenFusion::DoublePea, GardenPlantKind::Pea, "★2 双发机枪豌豆"))
        }
        (GardenPlantKind::Pea, GardenPlantKind::Frost)
        | (GardenPlantKind::Frost, GardenPlantKind::Pea) => {
            Some((GardenFusion::FrostTwin, GardenPlantKind::Frost, "★2 寒冰双联射手"))
        }
        (GardenPlantKind::Nut, GardenPlantKind::Chili) => {
            Some((GardenFusion::LavaNut, GardenPlantKind::Nut, "★2 熔岩反伤坚果"))
        }
        (GardenPlantKind::Reed, GardenPlantKind::Frost)
        | (GardenPlantKind::Frost, GardenPlantKind::Reed) => {
            Some((GardenFusion::StormReed, GardenPlantKind::Reed, "★2 雷霜风暴苇"))
        }
        (GardenPlantKind::Corn, GardenPlantKind::Pea)
        | (GardenPlantKind::Pea, GardenPlantKind::Corn) => {
            Some((GardenFusion::ButterCannon, GardenPlantKind::Corn, "★2 爆裂玉米加农"))
        }
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GardenEnemyKind {
    Sprout,
    Runner,
    Bucket,
    Brute,
    LeafCarrier,
    Conehead,
    Shield,
    Vaulter,
    Balloon,
}

impl GardenEnemyKind {
    pub(super) fn index(self) -> usize {
        match self {
            Self::Sprout => 0,
            Self::Runner => 1,
            Self::Bucket => 2,
            Self::Brute => 3,
            Self::LeafCarrier => 4,
            Self::Conehead => 5,
            Self::Shield => 6,
            Self::Vaulter => 7,
            Self::Balloon => 8,
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Sprout => "草丛僵尸",
            Self::Runner => "疾跑萝卜",
            Self::Bucket => "铁桶装甲",
            Self::Brute => "原木统领",
            Self::LeafCarrier => "能量豆僵尸",
            Self::Conehead => "路障僵尸",
            Self::Shield => "门板盾牌",
            Self::Vaulter => "撑杆跳高",
            Self::Balloon => "气球空降",
        }
    }

    pub(super) fn tag(self) -> &'static str {
        match self {
            Self::Sprout => "基础推进",
            Self::Runner => "高速突袭",
            Self::Bucket => "重甲防弹",
            Self::Brute => "章节Boss",
            Self::LeafCarrier => "掉能量豆",
            Self::Conehead => "中甲防弹",
            Self::Shield => "挡直射手",
            Self::Vaulter => "跳过前排",
            Self::Balloon => "无视地雷",
        }
    }

    fn health(self) -> f32 {
        [105., 78., 750., 1400., 145., 340., 280., 190., 130.][self.index()]
    }

    fn shield_max(self) -> f32 {
        if self == Self::Shield { 260. } else { 0. }
    }

    fn speed(self) -> f32 {
        [0.205, 0.345, 0.205, 0.17, 0.20, 0.20, 0.185, 0.38, 0.24][self.index()]
    }

    fn bite(self) -> f32 {
        [19., 17., 25., 44., 18., 22., 22., 20., 16.][self.index()]
    }

    fn score(self) -> u32 {
        [100, 130, 200, 350, 160, 150, 180, 190, 210][self.index()]
    }

    fn radius(self) -> f32 {
        if self == Self::Brute { 0.34 } else { 0.22 }
    }
}

#[derive(Clone, Debug)]
pub(super) struct GardenPlant {
    pub(super) row: usize,
    pub(super) col: usize,
    pub(super) kind: GardenPlantKind,
    pub(super) fusion: GardenFusion,
    pub(super) hp: f32,
    pub(super) max_hp: f32,
    pub(super) age: f32,
    pub(super) recoil: f32,
    pub(super) flash: f32,
    pub(super) armed: bool,
    pub(super) arm_timer: f32,
    pub(super) ult_timer: f32,
    action_in: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GardenTileKind {
    None,
    PowerCyan,
    PowerPurple,
    SunFertile,
    WindBoost,
    FrostChill,
}

#[derive(Clone, Debug)]
pub(super) struct GardenLinkArc {
    pub(super) from: Vec2,
    pub(super) to: Vec2,
    pub(super) purple: bool,
    pub(super) age: f32,
}

#[derive(Clone, Debug)]
pub(super) struct GardenFogClear {
    pub(super) center: Vec2,
    pub(super) radius: f32,
    pub(super) remaining: f32,
}

#[derive(Clone, Debug)]
pub(super) struct GardenTombstone {
    pub(super) row: usize,
    pub(super) col: usize,
    pub(super) hp: f32,
    pub(super) max_hp: f32,
    pub(super) ambush_in: f32,
    pub(super) flash: f32,
}

#[derive(Clone, Debug)]
pub(super) struct GardenEnemy {
    pub(super) id: u32,
    pub(super) row: usize,
    pub(super) x: f32,
    pub(super) kind: GardenEnemyKind,
    pub(super) is_boss: bool,
    pub(super) hp: f32,
    pub(super) max_hp: f32,
    pub(super) shield_hp: f32,
    pub(super) age: f32,
    pub(super) flash: f32,
    pub(super) slow: f32,
    pub(super) stun: f32,
    pub(super) vaulted: bool,
    pub(super) biting: bool,
    attack_in: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GardenShotKind {
    Pea,
    Frost,
    Kernel,
    Butter,
}

#[derive(Clone, Debug)]
pub(super) struct GardenShot {
    pub(super) row: usize,
    pub(super) x: f32,
    pub(super) frost: bool,
    pub(super) boosted: bool,
    pub(super) frost_chill: bool,
    pub(super) kind: GardenShotKind,
    pub(super) dmg: f32,
}

#[derive(Clone, Debug)]
pub(super) struct GardenSun {
    pub(super) id: u32,
    pub(super) pos: Vec2,
    pub(super) age: f32,
    pub(super) value: u32,
    target_y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GardenEffectKind {
    Hit,
    Frost,
    Chili,
    Boom,
    Plant,
    Collect,
    Death,
    Fuse,
    ButterRain,
}

impl GardenEffectKind {
    pub(super) fn duration(self) -> f32 {
        match self {
            Self::Hit => 0.42,
            Self::Frost => 0.65,
            Self::Chili | Self::Boom => 1.0,
            Self::Plant | Self::Fuse => 0.7,
            Self::Collect => 0.65,
            Self::Death => 0.9,
            Self::ButterRain => 1.2,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct GardenEffect {
    pub(super) pos: Vec2,
    pub(super) age: f32,
    pub(super) kind: GardenEffectKind,
}

#[derive(Clone, Debug)]
pub(super) struct GardenArc {
    pub(super) points: Vec<Vec2>,
    pub(super) frost: bool,
    pub(super) age: f32,
}

#[derive(Clone, Debug)]
pub(super) struct GardenPopup {
    pub(super) pos: Vec2,
    pub(super) text: String,
    pub(super) age: f32,
    pub(super) gold: bool,
}

#[derive(Clone, Copy)]
struct GardenSpawn {
    at: f32,
    wave: u8,
    row: usize,
    kind: GardenEnemyKind,
}

pub(super) struct GardenGame {
    pub(super) screen: GardenScreen,
    pub(super) stage: u8,
    pub(super) chapter_view: u8,
    pub(super) score: u32,
    pub(super) sunlight: u32,
    pub(super) selected: GardenPlantKind,
    pub(super) deck: [GardenPlantKind; 8],
    pub(super) shovel: bool,
    pub(super) energy_leaves: u8,
    pub(super) plant_food_armed: bool,
    pub(super) speed_2x: bool,
    pub(super) endless: bool,
    pub(super) endless_best_wave: u32,
    pub(super) stage_stars: [u8; GARDEN_TOTAL_STAGES as usize],
    pub(super) hover: Option<(usize, usize)>,
    pub(super) plants: Vec<GardenPlant>,
    pub(super) enemies: Vec<GardenEnemy>,
    pub(super) shots: Vec<GardenShot>,
    pub(super) suns: Vec<GardenSun>,
    pub(super) effects: Vec<GardenEffect>,
    pub(super) arcs: Vec<GardenArc>,
    pub(super) popups: Vec<GardenPopup>,
    pub(super) tiles: [[GardenTileKind; GARDEN_COLS]; GARDEN_ROWS],
    pub(super) link_arcs: Vec<GardenLinkArc>,
    pub(super) fog_clears: Vec<GardenFogClear>,
    pub(super) tombstones: Vec<GardenTombstone>,
    pub(super) sunstorm_timer: f32,
    next_sunstorm_at: f32,
    sunstorm_orbs_left: u8,
    sunstorm_orb_in: f32,
    pub(super) boss_phase: u8,
    pub(super) boss_skill_cd: f32,
    pub(super) boss_slam_timer: f32,
    pub(super) boss_slam_targets: Vec<(usize, usize)>,
    pub(super) boss_charge_timer: f32,
    pub(super) boss_banner: String,
    pub(super) elapsed: f32,
    pub(super) cooldowns: [f32; 10],
    pub(super) wave: u8,
    pub(super) total_waves: u8,
    pub(super) progress: f32,
    pub(super) ready: bool,
    pub(super) paused: bool,
    pub(super) over: bool,
    pub(super) won: bool,
    pub(super) guards: [bool; GARDEN_ROWS],
    pub(super) guard_x: [Option<f32>; GARDEN_ROWS],
    pub(super) hint: String,
    pub(super) demo_frozen: bool,
    stage_start_score: u32,
    accumulator: f32,
    redraw_clock: f32,
    sun_in: f32,
    rng: u32,
    next_id: u32,
    spawn_plan: Vec<GardenSpawn>,
    spawn_cursor: usize,
}

impl GardenGame {
    pub(super) fn new() -> Self {
        Self::for_stage(1, 0)
    }

    pub(super) fn recommended_deck(stage: u8) -> [GardenPlantKind; 8] {
        if stage <= 6 {
            [
                GardenPlantKind::Sunflower,
                GardenPlantKind::Pea,
                GardenPlantKind::Nut,
                GardenPlantKind::Frost,
                GardenPlantKind::Cherry,
                GardenPlantKind::Chili,
                GardenPlantKind::Mine,
                GardenPlantKind::Threepeater,
            ]
        } else {
            [
                GardenPlantKind::Sunflower,
                GardenPlantKind::Pea,
                GardenPlantKind::Nut,
                GardenPlantKind::Frost,
                GardenPlantKind::Mine,
                GardenPlantKind::Threepeater,
                GardenPlantKind::Reed,
                GardenPlantKind::Corn,
            ]
        }
    }

    pub(super) fn stage_threats(stage: u8) -> Vec<GardenEnemyKind> {
        if stage >= 7 {
            let mut out = vec![
                GardenEnemyKind::Conehead,
                GardenEnemyKind::Shield,
                GardenEnemyKind::Vaulter,
                GardenEnemyKind::Balloon,
                GardenEnemyKind::Brute,
            ];
            if stage < 9 {
                out.retain(|&k| k != GardenEnemyKind::Balloon);
            }
            if stage < 8 {
                out.retain(|&k| k != GardenEnemyKind::Vaulter);
            }
            return out;
        }
        let mut out = vec![GardenEnemyKind::Sprout, GardenEnemyKind::LeafCarrier];
        if stage >= 2 {
            out.push(GardenEnemyKind::Runner);
            out.push(GardenEnemyKind::Bucket);
        }
        if stage >= 3 {
            out.push(GardenEnemyKind::Conehead);
        }
        if stage >= 6 {
            out.push(GardenEnemyKind::Brute);
        }
        out.truncate(5);
        out
    }

    pub(super) fn chapter(&self) -> GardenChapter {
        GardenChapter::from_stage(self.stage)
    }

    pub(super) fn for_stage(stage: u8, score: u32) -> Self {
        let stage = stage.clamp(1, GARDEN_TOTAL_STAGES);
        let total_waves = (stage.min(8) + 3).min(8);
        let mut spawn_plan = Vec::new();
        let rows = [2, 1, 3, 0, 4, 2, 4, 0, 3, 1];
        let active_rows: &[usize] = if stage == 1 {
            &[1, 2, 3]
        } else {
            &[0, 1, 2, 3, 4]
        };
        for wave in 0..total_waves {
            let count = if stage <= 3 {
                2 + usize::from(stage) + usize::from(wave / 2)
            } else {
                (4 + usize::from((stage - 4).min(5)) + usize::from(wave / 3)).min(7)
            };
            for i in 0..count {
                let kind = if stage >= 13 && wave >= 2 && i == 0 {
                    GardenEnemyKind::Balloon
                } else if stage >= 12 && wave + 1 == total_waves && i < 2 {
                    GardenEnemyKind::Brute
                } else if stage >= 8 && wave >= 2 && i % 4 == 0 {
                    GardenEnemyKind::Brute
                } else if stage == 6 && wave + 1 == total_waves && i == 0 {
                    GardenEnemyKind::Brute
                } else if stage >= 9 && wave >= 1 && i % 5 == 3 {
                    GardenEnemyKind::Balloon
                } else if stage >= 8 && wave >= 1 && i % 5 == 2 {
                    GardenEnemyKind::Vaulter
                } else if stage >= 7 && wave >= 1 && i % 4 == 1 {
                    GardenEnemyKind::Shield
                } else if stage >= 3 && wave >= 1 && i % 5 == 4 {
                    GardenEnemyKind::LeafCarrier
                } else if stage >= 3 && wave >= 2 && i % 5 == 0 {
                    GardenEnemyKind::Brute
                } else if stage >= 5 && wave >= 1 && i % 3 == 0 {
                    GardenEnemyKind::Bucket
                } else if stage >= 3 && i % 4 == 2 {
                    GardenEnemyKind::Conehead
                } else if stage >= 2 && wave >= 1 && i % 2 == 0 {
                    GardenEnemyKind::Bucket
                } else if (stage >= 2 || wave >= 2) && i % 3 == 1 {
                    GardenEnemyKind::Runner
                } else {
                    GardenEnemyKind::Sprout
                };
                let wave_spacing = if stage == 1 {
                    9.5
                } else if stage <= 3 {
                    10.5
                } else if stage >= 12 {
                    8.5
                } else if stage >= 7 {
                    9.5
                } else {
                    10.5
                };
                let enemy_spacing = if stage == 1 {
                    1.9
                } else if stage <= 3 {
                    1.6
                } else {
                    1.35
                };
                let first_at = if stage == 1 { 4.5 } else { 7.0 };
                spawn_plan.push(GardenSpawn {
                    at: first_at + f32::from(wave) * wave_spacing + i as f32 * enemy_spacing,
                    wave: wave + 1,
                    row: if stage == 1 {
                        active_rows[(usize::from(wave) + i) % active_rows.len()]
                    } else {
                        rows[(usize::from(wave) * 3 + i + usize::from(stage.saturating_sub(3)))
                            % rows.len()]
                    },
                    kind,
                });
            }
        }
        spawn_plan.sort_by(|a, b| a.at.total_cmp(&b.at));
        let mut tiles = [[GardenTileKind::None; GARDEN_COLS]; GARDEN_ROWS];
        let mut tombstones = Vec::new();
        match GardenChapter::from_stage(stage) {
            GardenChapter::Sunlight => {
                if stage == 1 {
                    tiles[1][0] = GardenTileKind::SunFertile;
                    tiles[3][0] = GardenTileKind::SunFertile;
                } else {
                    tiles[0][0] = GardenTileKind::SunFertile;
                    tiles[4][0] = GardenTileKind::SunFertile;
                }
                tiles[1][1] = GardenTileKind::PowerCyan;
                tiles[2][2] = GardenTileKind::PowerCyan;
                tiles[3][1] = GardenTileKind::PowerCyan;
            }
            GardenChapter::SunsetFog => {
                tiles[1][3] = GardenTileKind::WindBoost;
                tiles[3][3] = GardenTileKind::WindBoost;
                tiles[1][1] = GardenTileKind::PowerCyan;
                tiles[3][1] = GardenTileKind::PowerCyan;
                if stage >= 10 {
                    tiles[2][2] = GardenTileKind::PowerCyan;
                }
            }
            GardenChapter::MoonlightNight => {
                tiles[1][1] = GardenTileKind::PowerPurple;
                tiles[3][1] = GardenTileKind::PowerPurple;
                tiles[1][2] = GardenTileKind::FrostChill;
                tiles[3][2] = GardenTileKind::FrostChill;
                for (i, (r, c)) in [(0usize, 6usize), (2, 5), (4, 5)].into_iter().enumerate() {
                    tombstones.push(GardenTombstone {
                        row: r,
                        col: c,
                        hp: 260.,
                        max_hp: 260.,
                        ambush_in: 18. + i as f32 * 6.,
                        flash: 0.,
                    });
                }
            }
        }
        Self {
            screen: GardenScreen::Battle,
            stage,
            chapter_view: GardenChapter::from_stage(stage).index(),
            score,
            sunlight: if stage <= 3 {
                300 + u32::from(stage - 1) * 50
            } else {
                400 + u32::from((stage - 3).min(6)) * 35
            },
            selected: GardenPlantKind::Pea,
            deck: Self::recommended_deck(stage),
            shovel: false,
            energy_leaves: if stage <= 2 { 1 } else { 2 },
            plant_food_armed: false,
            speed_2x: false,
            endless: false,
            endless_best_wave: 0,
            stage_stars: [0; GARDEN_TOTAL_STAGES as usize],
            hover: None,
            plants: Vec::new(),
            enemies: Vec::new(),
            shots: Vec::new(),
            suns: Vec::new(),
            effects: Vec::new(),
            arcs: Vec::new(),
            popups: Vec::new(),
            tiles,
            link_arcs: Vec::new(),
            fog_clears: Vec::new(),
            tombstones,
            sunstorm_timer: 0.,
            next_sunstorm_at: 22.,
            sunstorm_orbs_left: 0,
            sunstorm_orb_in: 0.,
            boss_phase: 0,
            boss_skill_cd: 8.5,
            boss_slam_timer: 0.,
            boss_slam_targets: Vec::new(),
            boss_charge_timer: 0.,
            boss_banner: String::new(),
            elapsed: 0.,
            cooldowns: [0.; 10],
            wave: 0,
            total_waves,
            progress: 0.,
            ready: true,
            paused: false,
            over: false,
            won: false,
            guards: [true; GARDEN_ROWS],
            guard_x: [None; GARDEN_ROWS],
            hint: if stage == 1 {
                "三路快开局：先在增产格种向日葵，能量地砖同色全开大！".into()
            } else {
                "点击种子卡种植或同格叠种融合 ★2；能量地砖同色联动全开大".into()
            },
            demo_frozen: false,
            stage_start_score: score,
            accumulator: 0.,
            redraw_clock: 0.,
            sun_in: 3.,
            rng: 0x729c_0b61 ^ u32::from(stage),
            next_id: 1,
            spawn_plan,
            spawn_cursor: 0,
        }
    }

    pub(super) fn lane_active(&self, row: usize) -> bool {
        row < GARDEN_ROWS && (self.stage > 1 || self.endless || row == 1 || row == 2 || row == 3)
    }

    pub(super) fn tile_at(&self, row: usize, col: usize) -> GardenTileKind {
        if row < GARDEN_ROWS && col < GARDEN_COLS {
            self.tiles[row][col]
        } else {
            GardenTileKind::None
        }
    }

    pub(super) fn is_in_fog(&self, row: usize, x: f32) -> bool {
        if self.chapter() != GardenChapter::SunsetFog || x < 5.0 {
            return false;
        }
        let p = Vec2::new(x, row as f32 + 0.5);
        !self
            .fog_clears
            .iter()
            .any(|fc| fc.remaining > 0. && fc.center.distance(p) <= fc.radius)
    }

    pub(super) fn add_fog_clear(&mut self, center: Vec2, radius: f32, duration: f32) {
        if self.chapter() != GardenChapter::SunsetFog {
            return;
        }
        if let Some(existing) = self
            .fog_clears
            .iter_mut()
            .find(|fc| fc.center.distance(center) < 1.1)
        {
            existing.radius = existing.radius.max(radius);
            existing.remaining = existing.remaining.max(duration);
        } else {
            self.fog_clears.push(GardenFogClear {
                center,
                radius,
                remaining: duration,
            });
        }
    }

    pub(super) fn active_boss(&self) -> Option<&GardenEnemy> {
        self.enemies.iter().find(|e| e.is_boss && e.hp > 0.)
    }

    fn trigger_plant_ult(&mut self, idx: usize) {
        let row = self.plants[idx].row;
        let col = self.plants[idx].col;
        let kind = self.plants[idx].kind;
        let pos = Vec2::new(col as f32 + 0.5, row as f32 + 0.5);
        match kind {
            GardenPlantKind::Sunflower => {
                for ox in [-0.45f32, 0., 0.45] {
                    self.make_sun_val(
                        Vec2::new((pos.x + ox).clamp(0.4, 8.6), pos.y - 0.3),
                        pos.y + 0.25,
                        50,
                    );
                }
                self.popup(pos, "阳光雨 +150!", true);
            }
            GardenPlantKind::Pea | GardenPlantKind::Threepeater => {
                self.plants[idx].ult_timer = 2.6;
                self.popup(pos, "加特林连射!", false);
            }
            GardenPlantKind::Frost => {
                self.plants[idx].ult_timer = 1.8;
                let mut interrupted = false;
                for en in &mut self.enemies {
                    if en.row == row || en.is_boss {
                        en.slow = 4.5;
                        en.hp -= 140.;
                        en.flash = 0.25;
                        if en.is_boss && self.boss_slam_timer > 0. {
                            en.stun = 1.5;
                            interrupted = true;
                        }
                    }
                }
                if interrupted {
                    self.boss_slam_timer = 0.;
                    self.boss_slam_targets.clear();
                    self.boss_skill_cd = 6.5;
                    self.popup(pos, "大招已打断!", true);
                } else {
                    self.popup(pos, "极寒冰暴!", false);
                }
                self.add_fog_clear(Vec2::new(pos.x + 3.5, pos.y), 2.8, 9.0);
                self.effect(
                    Vec2::new(GARDEN_COLS as f32 * 0.5, row as f32 + 0.5),
                    GardenEffectKind::Frost,
                );
            }
            GardenPlantKind::Nut => {
                self.plants[idx].max_hp = self.plants[idx].max_hp.max(1200.);
                self.plants[idx].hp = self.plants[idx].max_hp;
                for en in &mut self.enemies {
                    if en.row == row && en.x < col as f32 + 3.0 {
                        en.x += 1.4;
                        en.stun = 1.5;
                    }
                }
                self.popup(pos, "熔岩铁壁!", true);
            }
            GardenPlantKind::Mine => {
                let mut planted = 0;
                for (r, c) in [
                    (row, (col + 2).min(8)),
                    ((row + 1) % GARDEN_ROWS, (col + 3).min(8)),
                ] {
                    if !self.plants.iter().any(|p| p.row == r && p.col == c)
                        && !self.tombstones.iter().any(|t| t.row == r && t.col == c)
                    {
                        self.plants.push(GardenPlant {
                            row: r,
                            col: c,
                            kind: GardenPlantKind::Mine,
                            fusion: GardenFusion::None,
                            hp: GardenPlantKind::Mine.health(),
                            max_hp: GardenPlantKind::Mine.health(),
                            age: 0.,
                            recoil: 0.,
                            flash: 0.,
                            armed: true,
                            arm_timer: 0.,
                            ult_timer: 0.,
                            action_in: 0.,
                        });
                        planted += 1;
                    }
                }
                self.popup(pos, format!("增投地雷 +{planted}!"), true);
            }
            GardenPlantKind::Reed => {
                let targets: Vec<usize> = self
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.hp > 0.)
                    .take(6)
                    .map(|(i, _)| i)
                    .collect();
                let mut pts = vec![pos];
                let mut clear_pt = None;
                for ti in targets {
                    let e = &mut self.enemies[ti];
                    e.hp -= 160.;
                    e.flash = 0.25;
                    let ep = Vec2::new(e.x, e.row as f32 + 0.5);
                    if clear_pt.is_none() && e.x >= 4.8 {
                        clear_pt = Some(ep);
                    }
                    pts.push(ep);
                }
                if let Some(cp) = clear_pt {
                    self.add_fog_clear(cp, 2.8, 9.0);
                } else {
                    self.add_fog_clear(Vec2::new(6.8, pos.y), 2.8, 9.0);
                }
                if pts.len() > 1 {
                    self.arcs.push(GardenArc {
                        points: pts,
                        frost: true,
                        age: 0.,
                    });
                }
                self.popup(pos, "雷暴云轰击!", false);
            }
            GardenPlantKind::Corn => {
                let mut interrupted = false;
                for en in &mut self.enemies {
                    if en.hp > 0. && en.kind != GardenEnemyKind::Balloon {
                        en.stun = 3.2;
                        en.hp -= 95.;
                        en.flash = 0.2;
                        if en.is_boss && self.boss_slam_timer > 0. {
                            interrupted = true;
                        }
                    }
                }
                if interrupted {
                    self.boss_slam_timer = 0.;
                    self.boss_slam_targets.clear();
                    self.boss_skill_cd = 6.5;
                    self.popup(pos, "大招已打断!", true);
                } else {
                    self.popup(pos, "全屏黄油雨!", true);
                }
                self.add_fog_clear(Vec2::new(6.8, pos.y), 2.8, 9.0);
                self.effect(pos, GardenEffectKind::ButterRain);
            }
            _ => {}
        }
        self.effect(pos, GardenEffectKind::Fuse);
    }

    pub(super) fn reset(&mut self) {
        let stars = self.stage_stars;
        let best = self.endless_best_wave;
        let deck = self.deck;
        *self = Self::for_stage(self.stage, self.stage_start_score);
        self.stage_stars = stars;
        self.endless_best_wave = best;
        self.deck = deck;
    }

    pub(super) fn open_chapters(&mut self) {
        self.screen = GardenScreen::Chapters;
        self.chapter_view = self.chapter().index();
        self.paused = true;
    }

    pub(super) fn open_loadout(&mut self) {
        self.screen = GardenScreen::Loadout;
        self.paused = true;
    }

    pub(super) fn close_overlay(&mut self) {
        self.screen = GardenScreen::Battle;
        self.paused = false;
    }

    pub(super) fn select_chapter(&mut self, ch: u8) {
        self.chapter_view = ch.min(2);
    }

    pub(super) fn select_stage(&mut self, stage: u8) {
        let stars = self.stage_stars;
        let best = self.endless_best_wave;
        *self = Self::for_stage(stage.clamp(1, GARDEN_TOTAL_STAGES), 0);
        self.stage_stars = stars;
        self.endless_best_wave = best;
        self.screen = GardenScreen::Loadout;
    }

    pub(super) fn start_endless(&mut self) {
        let stars = self.stage_stars;
        let best = self.endless_best_wave;
        *self = Self::for_stage(18, 0);
        self.stage_stars = stars;
        self.endless_best_wave = best;
        self.endless = true;
        self.sunlight = 550;
        self.energy_leaves = 2;
        self.total_waves = 24;
        self.screen = GardenScreen::Battle;
        self.start();
    }

    pub(super) fn toggle_deck_plant(&mut self, kind_idx: usize) {
        let Some(&kind) = GardenPlantKind::ALL.get(kind_idx) else {
            return;
        };
        if self.deck.contains(&kind) {
            return;
        }
        // Replace the last slot or any non-Sunflower slot to keep economy safe.
        let pos = self
            .deck
            .iter()
            .position(|&p| p == self.selected && p != GardenPlantKind::Sunflower)
            .unwrap_or(7);
        self.deck[pos] = kind;
        self.selected = kind;
    }

    pub(super) fn apply_recommended_deck(&mut self) {
        self.deck = Self::recommended_deck(self.stage);
    }

    pub(super) fn toggle_speed(&mut self) {
        self.speed_2x = !self.speed_2x;
    }

    pub(super) fn toggle_plant_food(&mut self) {
        if self.energy_leaves > 0 {
            self.plant_food_armed = !self.plant_food_armed;
            if self.plant_food_armed {
                self.shovel = false;
                self.hint = "点击草坪上的任意植物释放能量豆大招！".into();
            }
        }
    }

    pub(super) fn use_plant_food(&mut self, row: usize, col: usize) -> bool {
        if self.energy_leaves == 0 {
            return false;
        }
        let Some(idx) = self.plants.iter().position(|p| p.row == row && p.col == col) else {
            return false;
        };
        self.energy_leaves -= 1;
        self.plant_food_armed = false;

        let tile = self.tile_at(row, col);
        let linked_indices: Vec<usize> = if matches!(tile, GardenTileKind::PowerCyan | GardenTileKind::PowerPurple) {
            let mut v = vec![idx];
            for (i, p) in self.plants.iter().enumerate() {
                if i != idx && p.hp > 0. && self.tile_at(p.row, p.col) == tile {
                    v.push(i);
                }
            }
            v
        } else {
            vec![idx]
        };

        let purple = tile == GardenTileKind::PowerPurple;
        let origin = Vec2::new(col as f32 + 0.5, row as f32 + 0.5);
        for &li in &linked_indices {
            if li != idx {
                let to = Vec2::new(self.plants[li].col as f32 + 0.5, self.plants[li].row as f32 + 0.5);
                self.link_arcs.push(GardenLinkArc {
                    from: origin,
                    to,
                    purple,
                    age: 0.,
                });
            }
        }
        if linked_indices.len() >= 2 {
            let n = linked_indices.len();
            self.popup(Vec2::new(origin.x + 0.6, origin.y - 0.55), format!("{n}连动大招触发!"), true);
        }
        for li in linked_indices {
            if li < self.plants.len() && self.plants[li].hp > 0. {
                self.trigger_plant_ult(li);
            }
        }
        self.remove_defeated();
        true
    }

    #[cfg(debug_assertions)]
    pub(super) fn qa_force_defeat(&mut self) {
        self.ready = false;
        self.paused = false;
        self.over = false;
        self.won = false;
        self.guards[1] = false;
        self.guard_x[1] = None;
        self.enemies.clear();
        self.spawn_enemy(1, 0.01, GardenEnemyKind::Sprout);
        self.guard_actions(1. / 30.);
    }

    #[cfg(debug_assertions)]
    pub(super) fn qa_force_late_wave_showcase(&mut self) {
        *self = Self::for_stage(4, 0);
        self.start();
        self.wave = 4;
        self.progress = 0.58;
        self.elapsed = 33.;
        self.sunlight = 850;
        for (row, col, kind) in [
            (0, 0, GardenPlantKind::Sunflower),
            (0, 2, GardenPlantKind::Pea),
            (1, 0, GardenPlantKind::Sunflower),
            (1, 2, GardenPlantKind::Frost),
            (1, 4, GardenPlantKind::Nut),
            (2, 1, GardenPlantKind::Pea),
            (2, 3, GardenPlantKind::Pea),
            (3, 0, GardenPlantKind::Sunflower),
            (3, 2, GardenPlantKind::Pea),
            (3, 5, GardenPlantKind::Nut),
            (4, 1, GardenPlantKind::Frost),
            (4, 3, GardenPlantKind::Pea),
        ] {
            self.select(kind.index());
            self.plant(row, col);
        }
        self.cooldowns = [0.; 10];
        self.selected = GardenPlantKind::Pea;
        self.spawn_enemy(0, 7.8, GardenEnemyKind::Sprout);
        self.spawn_enemy(2, 7.0, GardenEnemyKind::Runner);
        self.spawn_enemy(4, 7.5, GardenEnemyKind::Bucket);
        self.shots.push(GardenShot { row: 2, x: 4.7, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Pea, dmg: 36. });
        self.shots.push(GardenShot { row: 4, x: 5.8, frost: true, boosted: false, frost_chill: false, kind: GardenShotKind::Frost, dmg: 23. });
        self.make_sun(Vec2::new(4.4, 2.5), 2.5);
    }

    pub(super) fn next_stage(&mut self) {
        if !self.won {
            return;
        }
        let stars = self.stage_stars;
        let best = self.endless_best_wave;
        *self = if self.stage < GARDEN_TOTAL_STAGES {
            Self::for_stage(self.stage + 1, self.score)
        } else {
            Self::for_stage(1, 0)
        };
        self.stage_stars = stars;
        self.endless_best_wave = best;
    }

    pub(super) fn select(&mut self, index: usize) {
        if let Some(kind) = GardenPlantKind::ALL.get(index).copied() {
            self.selected = kind;
            self.shovel = false;
            self.plant_food_armed = false;
            self.hint = format!("{}：{}", kind.name(), kind.hint());
        }
    }

    pub(super) fn toggle_shovel(&mut self) {
        self.shovel = !self.shovel;
        self.plant_food_armed = false;
        self.hint = if self.shovel {
            "点一下植物把它移走，返还一半阳光；再点铲子取消".into()
        } else {
            self.selected.hint().into()
        };
    }

    pub(super) fn toggle_pause(&mut self) {
        if !self.ready && !self.over {
            self.paused = !self.paused;
        }
    }

    pub(super) fn start(&mut self) {
        if self.ready && !self.over {
            self.ready = false;
            self.screen = GardenScreen::Battle;
            self.wave = 1;
            self.hint = if self.stage == 1 {
                "敌人已进第 2、3、4 路！能量地砖同色联动可齐开大招".into()
            } else {
                "五路防御开始！可同格叠种融合 ★2，击杀闪光僵尸掉能量豆".into()
            };
        }
    }

    pub(super) fn plant(&mut self, row: usize, col: usize) -> bool {
        if row >= GARDEN_ROWS || col >= GARDEN_COLS || self.over || self.paused {
            return false;
        }
        let occupied = self
            .plants
            .iter()
            .position(|p| p.row == row && p.col == col);
        if self.plant_food_armed {
            return self.use_plant_food(row, col);
        }
        if self.shovel {
            let Some(index) = occupied else {
                self.hint = "这格没有植物，点铲子可以取消".into();
                return false;
            };
            let plant = self.plants.remove(index);
            self.sunlight += plant.kind.cost() / 2;
            self.effect(
                Vec2::new(col as f32 + 0.5, row as f32 + 0.5),
                GardenEffectKind::Death,
            );
            self.hint = "腾出一格啦，返还了一半阳光".into();
            return true;
        }
        if !self.lane_active(row) {
            self.hint = "这两路教学关暂未开放这一行，下一关会开放五路防守".into();
            return false;
        }
        if self.tombstones.iter().any(|t| t.row == row && t.col == col && t.hp > 0.) {
            self.hint = "石碑挡住了这格，先用射手或樱桃辣椒击碎它！".into();
            return false;
        }
        let kind = self.selected;
        // Same-tile ★2 Fusion check
        if let Some(idx) = occupied {
            let maybe_recipe = fusion_recipe(&self.plants[idx], kind);
            let Some((fusion, new_kind, name)) = maybe_recipe else {
                self.hint = "这一格已经有植物啦，可以用铲子移走".into();
                return false;
            };
            if self.cooldowns[kind.index()] > 0.001 {
                self.hint = format!("{}正在休息，等卡片亮起来再融合", kind.name());
                return false;
            }
            if self.sunlight < kind.cost() {
                self.hint = "阳光不够融合啦，收集更多阳光试试".into();
                return false;
            }
            self.sunlight -= kind.cost();
            self.cooldowns[kind.index()] = if self.ready { 0. } else { kind.cooldown() };
            let p = &mut self.plants[idx];
            p.fusion = fusion;
            p.kind = new_kind;
            p.max_hp = if fusion == GardenFusion::LavaNut { 920. } else { p.max_hp + 60. };
            p.hp = p.max_hp;
            p.action_in = 0.2;
            let pos = Vec2::new(col as f32 + 0.5, row as f32 + 0.5);
            self.effect(pos, GardenEffectKind::Fuse);
            self.popup(pos, format!("融合 {name}"), true);
            self.hint = format!("同格融合成功：{name}！");
            return true;
        }
        if self.cooldowns[kind.index()] > 0.001 {
            self.hint = format!("{}正在休息，等卡片亮起来再种", kind.name());
            return false;
        }
        if self.sunlight < kind.cost() {
            self.hint = "阳光不够啦，点金色阳光收集，或多种一朵向日葵".into();
            return false;
        }
        if kind == GardenPlantKind::Chili
            && !self
                .enemies
                .iter()
                .any(|enemy| enemy.row == row && enemy.hp > 0.)
        {
            self.hint = "这一条草地很安全，等怪物来了再用辣椒，不浪费阳光".into();
            return false;
        }
        self.sunlight -= kind.cost();
        self.cooldowns[kind.index()] = if self.ready { 0. } else { kind.cooldown() };
        let pos = Vec2::new(col as f32 + 0.5, row as f32 + 0.5);
        if kind == GardenPlantKind::Chili {
            for enemy in &mut self.enemies {
                if enemy.row == row {
                    enemy.hp = 0.;
                }
            }
            for tomb in &mut self.tombstones {
                if tomb.row == row {
                    tomb.hp = 0.;
                }
            }
            self.add_fog_clear(Vec2::new(6.5, row as f32 + 0.5), 3.2, 9.0);
            self.effect(
                Vec2::new(GARDEN_COLS as f32 * 0.5, row as f32 + 0.5),
                GardenEffectKind::Chili,
            );
            self.remove_defeated();
            self.remove_shattered_tombstones();
            self.hint = "呼！这一整条草地都安全啦".into();
        } else if kind == GardenPlantKind::Cherry {
            for enemy in &mut self.enemies {
                let dr = (enemy.row as i32 - row as i32).abs();
                let dc = (enemy.x - (col as f32 + 0.5)).abs();
                if dr <= 1 && dc <= 1.8 {
                    enemy.hp -= 360.;
                    enemy.flash = 0.25;
                }
            }
            for tomb in &mut self.tombstones {
                let dr = (tomb.row as i32 - row as i32).abs();
                let dc = (tomb.col as i32 - col as i32).abs();
                if dr <= 1 && dc <= 1 {
                    tomb.hp = 0.;
                }
            }
            self.add_fog_clear(pos, 2.6, 8.5);
            self.effect(pos, GardenEffectKind::Boom);
            self.popup(pos, "BOOM! -300", true);
            self.remove_defeated();
            self.remove_shattered_tombstones();
            self.hint = "樱桃炸弹 3×3 范围爆破！".into();
        } else {
            self.plants.push(GardenPlant {
                row,
                col,
                kind,
                fusion: GardenFusion::None,
                hp: kind.health(),
                max_hp: kind.health(),
                age: 0.,
                recoil: 0.,
                flash: 0.,
                armed: false,
                arm_timer: if kind == GardenPlantKind::Mine { 3.5 } else { 0. },
                ult_timer: 0.,
                action_in: if kind == GardenPlantKind::Sunflower {
                    4.
                } else {
                    0.15
                },
            });
            self.effect(pos, GardenEffectKind::Plant);
            self.hint = format!("{}准备好啦！{}", kind.name(), kind.hint());
        }
        true
    }

    pub(super) fn collect(&mut self, id: u32) -> bool {
        if self.paused || self.over {
            return false;
        }
        let Some(index) = self.suns.iter().position(|sun| sun.id == id) else {
            return false;
        };
        let sun = self.suns.remove(index);
        self.sunlight += sun.value;
        self.effect(sun.pos, GardenEffectKind::Collect);
        true
    }

    pub(super) fn collect_all(&mut self) -> usize {
        if self.paused || self.over || self.suns.is_empty() {
            return 0;
        }
        let ids: Vec<u32> = self.suns.iter().map(|sun| sun.id).collect();
        let mut collected = 0;
        for id in ids {
            if self.collect(id) {
                collected += 1;
            }
        }
        self.hint = if collected == 1 {
            "收集到 1 份阳光！".into()
        } else {
            format!("一次收集了 {collected} 份阳光！")
        };
        collected
    }

    pub(super) fn advance(&mut self, dt: f32) -> bool {
        if self.demo_frozen || self.paused || !dt.is_finite() || dt <= 0. {
            return false;
        }
        let dt = dt.min(1.) * if self.speed_2x { 2.0 } else { 1.0 };
        self.accumulator += dt;
        self.redraw_clock += dt;
        while self.accumulator + 0.000001 >= GARDEN_STEP {
            self.accumulator -= GARDEN_STEP;
            self.step(GARDEN_STEP);
        }
        if self.redraw_clock >= 1. / 30. {
            self.redraw_clock %= 1. / 30.;
            true
        } else {
            false
        }
    }

    fn step(&mut self, dt: f32) {
        for plant in &mut self.plants {
            plant.age += dt;
            plant.recoil = (plant.recoil - dt * 5.).max(0.);
            plant.flash = (plant.flash - dt).max(0.);
            plant.ult_timer = (plant.ult_timer - dt).max(0.);
            if plant.kind == GardenPlantKind::Mine && !plant.armed {
                plant.arm_timer = (plant.arm_timer - dt).max(0.);
                if plant.arm_timer <= 0. {
                    plant.armed = true;
                }
            }
        }
        for enemy in &mut self.enemies {
            enemy.age += dt;
            enemy.flash = (enemy.flash - dt).max(0.);
        }
        for sun in &mut self.suns {
            sun.age += dt;
            sun.pos.y = (sun.pos.y + dt * 0.65).min(sun.target_y);
        }
        self.suns.retain(|sun| sun.age < 20.);
        for effect in &mut self.effects {
            effect.age += dt;
        }
        self.effects.retain(|effect| effect.age < effect.kind.duration());
        for arc in &mut self.arcs {
            arc.age += dt;
        }
        self.arcs.retain(|a| a.age < 0.35);
        for la in &mut self.link_arcs {
            la.age += dt;
        }
        self.link_arcs.retain(|la| la.age < 1.1);
        for fc in &mut self.fog_clears {
            fc.remaining -= dt;
        }
        self.fog_clears.retain(|fc| fc.remaining > 0.);
        for tomb in &mut self.tombstones {
            tomb.flash = (tomb.flash - dt).max(0.);
        }
        for pop in &mut self.popups {
            pop.age += dt;
            pop.pos.y -= dt * 0.45;
        }
        self.popups.retain(|p| p.age < 0.95);
        for cooldown in &mut self.cooldowns {
            *cooldown = (*cooldown - dt).max(0.);
        }
        if self.ready || self.over {
            return;
        }
        self.elapsed += dt;
        while self.spawn_cursor < self.spawn_plan.len()
            && self.elapsed >= self.spawn_plan[self.spawn_cursor].at
        {
            let spawn = self.spawn_plan[self.spawn_cursor];
            self.wave = self.wave.max(spawn.wave);
            let is_boss = spawn.kind == GardenEnemyKind::Brute
                && ((self.stage == 6 || self.stage == 12 || self.stage == 18)
                    && spawn.wave == self.total_waves
                    && self.active_boss().is_none()
                    || (self.endless && spawn.wave % 6 == 0 && self.active_boss().is_none()));
            if is_boss {
                self.spawn_boss(spawn.row, 9.5);
            } else {
                self.spawn_enemy(spawn.row, 9.7, spawn.kind);
            }
            self.spawn_cursor += 1;
        }
        self.progress =
            (self.elapsed / self.spawn_plan.last().map_or(1., |s| s.at) * 0.94).min(0.94);
        // Chapter 1 Sunstorm dynamic event: extra +75 sunlight!
        if self.chapter() == GardenChapter::Sunlight {
            if self.sunstorm_timer > 0. {
                self.sunstorm_timer = (self.sunstorm_timer - dt).max(0.);
                if self.sunstorm_orbs_left > 0 {
                    self.sunstorm_orb_in -= dt;
                    if self.sunstorm_orb_in <= 0. {
                        self.sunstorm_orb_in += 1.7;
                        self.sunstorm_orbs_left -= 1;
                        let x = 1.2 + self.random() * 6.8;
                        let y = 0.8 + self.random() * 3.4;
                        self.make_sun_val(Vec2::new(x, 0.1), y, 25);
                    }
                }
            } else if self.elapsed >= self.next_sunstorm_at {
                self.sunstorm_timer = 6.5;
                self.next_sunstorm_at += 34.;
                self.sunstorm_orbs_left = 3;
                self.sunstorm_orb_in = 0.3;
                self.hint = "阳光暴雨来袭 · 全场额外掉落 +75 阳光！".into();
            }
        }
        // Moonlit Night yields sky sun at half frequency (encouraging Sunflowers).
        let sun_interval = if self.chapter() == GardenChapter::MoonlightNight {
            9.0
        } else {
            4.5
        };
        self.sun_in -= dt;
        if self.sun_in <= 0. {
            self.sun_in += sun_interval;
            let x = 0.75 + self.random() * 7.5;
            let y = 0.65 + self.random() * 3.8;
            self.make_sun(Vec2::new(x, 0.1), y);
        }
        self.tombstone_actions(dt);
        self.boss_actions(dt);
        self.plant_actions(dt);
        self.enemy_actions(dt);
        self.shot_actions(dt);
        self.guard_actions(dt);
        self.remove_defeated();
        self.remove_shattered_tombstones();
        self.plants.retain(|plant| plant.hp > 0.);
        if self.over {
            return;
        }
        if self.spawn_cursor == self.spawn_plan.len()
            && self.enemies.is_empty()
            && self.guard_x.iter().all(Option::is_none)
        {
            if self.endless {
                self.endless_best_wave = self.endless_best_wave.max(self.wave as u32);
            }
            self.won = true;
            self.over = true;
            self.progress = 1.;
            let lost_guards = self.guards.iter().filter(|g| !**g).count();
            let stars = if lost_guards == 0 {
                3
            } else if lost_guards <= 2 {
                2
            } else {
                1
            };
            let sidx = (self.stage as usize).saturating_sub(1);
            if sidx < self.stage_stars.len() {
                self.stage_stars[sidx] = self.stage_stars[sidx].max(stars);
            }
            self.score += 500 * u32::from(self.stage);
            self.hint = if self.stage < GARDEN_TOTAL_STAGES {
                "守住花园啦！下一关会有新的植物与怪物挑战".into()
            } else {
                "18 座花园全部通关，无尽守卫模式已解锁！".into()
            };
        }
    }

    fn plant_actions(&mut self, dt: f32) {
        let mut sunshine: Vec<(Vec2, u32)> = Vec::new();
        let mut mine_pops: Vec<(usize, usize)> = Vec::new();
        let mut new_arcs: Vec<GardenArc> = Vec::new();
        let mut arc_hits: Vec<(usize, f32, bool)> = Vec::new();
        let mut fog_clear_pts: Vec<Vec2> = Vec::new();
        let chapter = self.chapter();
        let tiles = self.tiles;
        let fog_clears = self.fog_clears.clone();

        let visible_in_fog = |row: usize, x: f32| -> bool {
            if chapter != GardenChapter::SunsetFog || x < 5.4 {
                return true;
            }
            let p = Vec2::new(x, row as f32 + 0.5);
            fog_clears
                .iter()
                .any(|fc| fc.remaining > 0. && fc.center.distance(p) <= fc.radius)
        };

        for plant in &mut self.plants {
            let tile = tiles[plant.row][plant.col];
            let on_fertile = tile == GardenTileKind::SunFertile;
            let on_wind = tile == GardenTileKind::WindBoost;
            let on_frost = tile == GardenTileKind::FrostChill;
            let rate_mult = if on_fertile { 0.85 } else { 1.0 };
            plant.action_in -= dt;
            match plant.kind {
                GardenPlantKind::Sunflower if plant.action_in <= 0. => {
                    plant.action_in += 9.;
                    plant.recoil = 0.6;
                    let val = if plant.fusion == GardenFusion::TwinSunflower {
                        if on_fertile { 65 } else { 50 }
                    } else if on_fertile {
                        32
                    } else {
                        25
                    };
                    sunshine.push((Vec2::new(plant.col as f32 + 0.75, plant.row as f32 + 0.25), val));
                }
                GardenPlantKind::Pea | GardenPlantKind::Frost => {
                    let ahead = self.enemies.iter().any(|enemy| {
                        enemy.row == plant.row
                            && enemy.hp > 0.
                            && enemy.x > plant.col as f32 + 0.3
                            && visible_in_fog(enemy.row, enemy.x)
                    }) || self.tombstones.iter().any(|t| {
                        t.row == plant.row && t.hp > 0. && t.col > plant.col
                    });
                    if (ahead || plant.ult_timer > 0.) && plant.action_in <= 0. {
                        let frost = plant.kind == GardenPlantKind::Frost;
                        let is_twin = matches!(plant.fusion, GardenFusion::DoublePea | GardenFusion::FrostTwin);
                        plant.action_in = (if plant.ult_timer > 0. {
                            0.14
                        } else if frost {
                            1.35
                        } else if is_twin {
                            0.95
                        } else {
                            1.05
                        }) * rate_mult;
                        plant.recoil = 1.;
                        let count = if is_twin { 2 } else { 1 };
                        let base_dmg = if frost { 23. } else { 36. };
                        for i in 0..count {
                            self.shots.push(GardenShot {
                                row: plant.row,
                                x: plant.col as f32 + 0.85 + i as f32 * 0.22,
                                frost,
                                boosted: on_wind,
                                frost_chill: on_frost,
                                kind: if frost { GardenShotKind::Frost } else { GardenShotKind::Pea },
                                dmg: base_dmg * if on_wind { 1.25 } else { 1.0 },
                            });
                        }
                    } else if !ahead && plant.ult_timer <= 0. {
                        plant.action_in = plant.action_in.max(0.08);
                    }
                }
                GardenPlantKind::Threepeater => {
                    let ahead = self.enemies.iter().any(|enemy| {
                        enemy.hp > 0.
                            && (enemy.row as i32 - plant.row as i32).abs() <= 1
                            && enemy.x > plant.col as f32 + 0.3
                            && visible_in_fog(enemy.row, enemy.x)
                    });
                    if (ahead || plant.ult_timer > 0.) && plant.action_in <= 0. {
                        plant.action_in = (if plant.ult_timer > 0. { 0.22 } else { 1.35 }) * rate_mult;
                        plant.recoil = 1.;
                        let rows_range = if plant.ult_timer > 0. { 0..GARDEN_ROWS } else { plant.row.saturating_sub(1)..(plant.row + 2).min(GARDEN_ROWS) };
                        for nr in rows_range {
                            self.shots.push(GardenShot {
                                row: nr,
                                x: plant.col as f32 + 0.85,
                                frost: false,
                                boosted: on_wind,
                                frost_chill: on_frost,
                                kind: GardenShotKind::Pea,
                                dmg: 28. * if on_wind { 1.25 } else { 1.0 },
                            });
                        }
                    }
                }
                GardenPlantKind::Reed if plant.action_in <= 0. => {
                    let ppos = Vec2::new(plant.col as f32 + 0.5, plant.row as f32 + 0.5);
                    let max_targets = if plant.fusion == GardenFusion::StormReed { 5 } else { 4 };
                    let hits: Vec<usize> = self
                        .enemies
                        .iter()
                        .enumerate()
                        .filter(|(_, e)| {
                            e.hp > 0.
                                && e.x >= plant.col as f32
                                && (e.x - ppos.x).abs() <= 5.6
                                && (e.row as f32 - plant.row as f32).abs() <= 2.2
                        })
                        .take(max_targets)
                        .map(|(i, _)| i)
                        .collect();
                    if !hits.is_empty() {
                        plant.action_in = 1.25 * rate_mult;
                        plant.recoil = 0.8;
                        let is_storm = plant.fusion == GardenFusion::StormReed;
                        let mut pts = vec![ppos];
                        for ti in hits {
                            let e = &self.enemies[ti];
                            let ep = Vec2::new(e.x, e.row as f32 + 0.5);
                            if e.x >= 5.0 {
                                fog_clear_pts.push(ep);
                            }
                            pts.push(ep);
                            arc_hits.push((ti, if is_storm { 38. } else { 28. } * if on_wind { 1.25 } else { 1.0 }, is_storm || on_frost));
                        }
                        new_arcs.push(GardenArc { points: pts, frost: is_storm, age: 0. });
                    } else {
                        plant.action_in = 0.1;
                    }
                }
                GardenPlantKind::Corn => {
                    let ahead = self.enemies.iter().any(|e| e.row == plant.row && e.hp > 0. && e.x > plant.col as f32 + 0.3);
                    if ahead && plant.action_in <= 0. {
                        let is_cannon = plant.fusion == GardenFusion::ButterCannon;
                        plant.action_in = (if is_cannon { 1.05 } else { 1.45 }) * rate_mult;
                        plant.recoil = 1.;
                        let roll = ((plant.age * 73.17).sin() * 43758.5453).fract().abs();
                        let is_butter = roll < if is_cannon { 0.55 } else { 0.30 };
                        let base_dmg = if is_butter { 48. } else { 32. };
                        self.shots.push(GardenShot {
                            row: plant.row,
                            x: plant.col as f32 + 0.85,
                            frost: false,
                            boosted: on_wind,
                            frost_chill: on_frost,
                            kind: if is_butter { GardenShotKind::Butter } else { GardenShotKind::Kernel },
                            dmg: base_dmg * if on_wind { 1.25 } else { 1.0 },
                        });
                    }
                }
                GardenPlantKind::Mine if plant.armed => {
                    let hit = self.enemies.iter().any(|e| {
                        e.row == plant.row
                            && e.hp > 0.
                            && e.kind != GardenEnemyKind::Balloon
                            && (e.x - (plant.col as f32 + 0.5)).abs() < 0.72
                    });
                    if hit {
                        mine_pops.push((plant.row, plant.col));
                        plant.hp = 0.;
                    }
                }
                _ => {}
            }
        }
        for cp in fog_clear_pts {
            self.add_fog_clear(cp, 1.9, 7.5);
        }
        for (ti, dmg, frost) in arc_hits {
            if let Some(en) = self.enemies.get_mut(ti) {
                // Chain lightning bypasses screen-door shields & zaps balloons!
                let mult = if frost && en.slow > 0. { 1.15 } else { 1.0 };
                en.hp -= dmg * mult;
                en.flash = 0.2;
                if frost {
                    en.slow = en.slow.max(5.0);
                }
            }
        }
        self.arcs.extend(new_arcs);
        for (r, c) in mine_pops {
            for e in &mut self.enemies {
                if e.row == r && e.kind != GardenEnemyKind::Balloon && (e.x - (c as f32 + 0.5)).abs() < 1.25 {
                    e.hp -= 900.;
                }
            }
            let pos = Vec2::new(c as f32 + 0.5, r as f32 + 0.5);
            self.effect(pos, GardenEffectKind::Boom);
            self.popup(pos, "SPUDOW!", true);
        }
        for (pos, val) in sunshine {
            self.make_sun_val(pos, pos.y + 0.35, val);
        }
    }

    fn rng_peek_f32(&self, seed: f32) -> f32 {
        ((seed * 73.17).sin() * 43758.5453).fract().abs()
    }

    fn tombstone_actions(&mut self, dt: f32) {
        let mut ambushes = Vec::new();
        for tomb in &mut self.tombstones {
            if tomb.hp <= 0. {
                continue;
            }
            tomb.ambush_in -= dt;
            if tomb.ambush_in <= 0. {
                tomb.ambush_in = 22.;
                ambushes.push((tomb.row, tomb.col as f32 + 0.6));
            }
        }
        for (i, (r, x)) in ambushes.into_iter().enumerate() {
            let kind = if i % 2 == 0 {
                GardenEnemyKind::Sprout
            } else {
                GardenEnemyKind::Conehead
            };
            self.spawn_enemy(r, x.min(8.9), kind);
            self.popup(Vec2::new(x, r as f32 + 0.35), "石碑伏击!", true);
            self.effect(Vec2::new(x, r as f32 + 0.5), GardenEffectKind::Death);
        }
    }

    fn remove_shattered_tombstones(&mut self) {
        let mut shattered = Vec::new();
        self.tombstones.retain(|t| {
            if t.hp > 0. {
                true
            } else {
                shattered.push(Vec2::new(t.col as f32 + 0.5, t.row as f32 + 0.5));
                false
            }
        });
        for pos in shattered {
            self.sunlight += 50;
            self.popup(pos, "击碎 +50阳光", true);
            self.effect(pos, GardenEffectKind::Collect);
            if self.energy_leaves < 3 && self.random() < 0.25 {
                self.energy_leaves += 1;
                self.popup(Vec2::new(pos.x, pos.y - 0.35), "能量豆 +1!", false);
            }
        }
    }

    fn boss_actions(&mut self, dt: f32) {
        let Some(bi) = self.enemies.iter().position(|e| e.is_boss && e.hp > 0.) else {
            self.boss_phase = 0;
            self.boss_slam_timer = 0.;
            self.boss_slam_targets.clear();
            self.boss_charge_timer = 0.;
            self.boss_banner.clear();
            return;
        };
        let frac = (self.enemies[bi].hp / self.enemies[bi].max_hp.max(1.)).clamp(0., 1.);
        let boss_stunned = self.enemies[bi].stun > 0.;
        let boss_row = self.enemies[bi].row;
        let boss_x = self.enemies[bi].x;
        let prev_phase = self.boss_phase;
        let new_phase = if frac > 0.66 {
            1
        } else if frac > 0.33 {
            2
        } else {
            3
        };
        if new_phase != prev_phase {
            self.boss_phase = new_phase;
            if new_phase == 2 {
                self.boss_banner = "P2 狂暴 · 66%/33% 触发震地与召怪".into();
                self.spawn_enemy((boss_row + 4) % GARDEN_ROWS, (boss_x + 0.6).min(9.0), GardenEnemyKind::Sprout);
                self.spawn_enemy((boss_row + 1) % GARDEN_ROWS, (boss_x + 0.8).min(9.0), GardenEnemyKind::Conehead);
                if self.chapter() == GardenChapter::MoonlightNight
                    && !self.tombstones.iter().any(|t| t.row == boss_row && t.col == 6)
                {
                    self.tombstones.push(GardenTombstone {
                        row: boss_row,
                        col: 6,
                        hp: 260.,
                        max_hp: 260.,
                        ambush_in: 18.,
                        flash: 0.,
                    });
                }
            } else if new_phase == 3 {
                self.boss_charge_timer = 3.0;
                self.boss_skill_cd = self.boss_skill_cd.min(1.5);
                self.boss_banner = "P3 终极狂暴 · 加速冲刺!".into();
            }
        }
        if self.boss_charge_timer > 0. {
            self.boss_charge_timer = (self.boss_charge_timer - dt).max(0.);
        }
        if self.boss_slam_timer > 0. {
            if boss_stunned {
                self.boss_slam_timer = 0.;
                self.boss_slam_targets.clear();
                self.boss_skill_cd = if self.boss_phase >= 3 { 6.5 } else { 8.5 };
                self.popup(Vec2::new(boss_x, boss_row as f32 + 0.25), "大招已打断!", true);
                return;
            }
            self.boss_slam_timer = (self.boss_slam_timer - dt).max(0.);
            if self.boss_slam_timer <= 0. {
                let targets = std::mem::take(&mut self.boss_slam_targets);
                for (tr, tc) in targets {
                    if let Some(pl) = self.plants.iter_mut().find(|p| p.row == tr && p.col == tc && p.hp > 0.) {
                        pl.hp -= 380.;
                        pl.flash = 0.3;
                    }
                    self.effect(Vec2::new(tc as f32 + 0.5, tr as f32 + 0.5), GardenEffectKind::Boom);
                }
                self.popup(Vec2::new(boss_x - 0.6, boss_row as f32 + 0.3), "重击震地!", true);
                self.boss_skill_cd = if self.boss_phase >= 3 { 6.5 } else { 8.5 };
            }
        } else {
            self.boss_skill_cd -= dt;
            if self.boss_skill_cd <= 0. && !boss_stunned {
                let mut candidates: Vec<(usize, usize)> = self
                    .plants
                    .iter()
                    .filter(|p| p.hp > 0.)
                    .map(|p| (p.row, p.col))
                    .collect();
                candidates.sort_by_key(|&(r, c)| std::cmp::Reverse(c * 10 + (5 - (r as i32 - boss_row as i32).abs() as usize)));
                candidates.truncate(2);
                if !candidates.is_empty() {
                    self.boss_slam_targets = candidates;
                    self.boss_slam_timer = 2.0;
                } else {
                    self.boss_skill_cd = 4.0;
                }
            }
        }
    }

    fn enemy_actions(&mut self, dt: f32) {
        let mut bite_effects = Vec::new();
        let charge_active = self.boss_charge_timer > 0.;
        for enemy in &mut self.enemies {
            if enemy.hp <= 0. {
                continue;
            }
            if enemy.stun > 0. {
                enemy.stun = (enemy.stun - dt).max(0.);
                enemy.biting = false;
                continue;
            }
            let base_speed = enemy.kind.speed() * if enemy.is_boss && charge_active { 1.45 } else { 1.0 };
            let speed = base_speed * if enemy.slow > 0. { 0.38 } else { 1. };
            enemy.slow = (enemy.slow - dt).max(0.);
            // Balloon zombie floats right over ground plants & mines!
            if enemy.kind == GardenEnemyKind::Balloon {
                enemy.x -= speed * dt;
                enemy.biting = false;
                continue;
            }
            let target = self
                .plants
                .iter()
                .enumerate()
                .filter(|(_, plant)| {
                    plant.row == enemy.row
                        && plant.hp > 0.
                        && plant.kind != GardenPlantKind::Mine
                        && plant.col as f32 + 0.5 <= enemy.x + 0.15
                })
                .max_by_key(|(_, plant)| plant.col)
                .map(|(index, _)| index);
            if let Some(index) = target {
                let stop = self.plants[index].col as f32 + 1.25;
                enemy.x = (enemy.x - speed * dt).max(stop.min(enemy.x));
                enemy.biting = enemy.x <= stop + 0.015;
                if enemy.biting && enemy.kind == GardenEnemyKind::Vaulter && !enemy.vaulted {
                    enemy.vaulted = true;
                    enemy.x = (self.plants[index].col as f32 - 0.55).max(0.2);
                    enemy.biting = false;
                    bite_effects.push((Vec2::new(enemy.x, enemy.row as f32 + 0.5), GardenEffectKind::Hit));
                    continue;
                }
                if enemy.biting {
                    enemy.attack_in -= dt;
                    if enemy.attack_in <= 0. {
                        enemy.attack_in += 0.65;
                        let plant = &mut self.plants[index];
                        plant.hp -= enemy.kind.bite();
                        plant.flash = 0.2;
                        if plant.fusion == GardenFusion::LavaNut {
                            enemy.hp -= 28.;
                            enemy.flash = 0.18;
                        }
                        bite_effects.push((
                            Vec2::new(plant.col as f32 + 0.5, plant.row as f32 + 0.5),
                            if plant.hp <= 0. { GardenEffectKind::Death } else { GardenEffectKind::Hit },
                        ));
                    }
                } else {
                    enemy.attack_in = 0.3;
                }
            } else {
                enemy.x -= speed * dt;
                enemy.biting = false;
                enemy.attack_in = 0.3;
            }
        }
        for (pos, kind) in bite_effects {
            self.effect(pos, kind);
        }
    }

    fn shot_actions(&mut self, dt: f32) {
        let mut impacts = Vec::new();
        let mut butter_pops = Vec::new();
        let mut interrupt_pops = Vec::new();
        let tiles = self.tiles;
        let tombstones = &mut self.tombstones;
        let mut interrupted_boss = false;
        self.shots.retain_mut(|shot| {
            let old_x = shot.x;
            let col_now = shot.x.clamp(0., (GARDEN_COLS - 1) as f32) as usize;
            if !shot.boosted && tiles[shot.row][col_now] == GardenTileKind::WindBoost {
                shot.boosted = true;
                shot.dmg *= 1.25;
            }
            let speed = if shot.boosted { 7.25 } else { 5.8 };
            shot.x += speed * dt;
            let lobbed = matches!(shot.kind, GardenShotKind::Kernel | GardenShotKind::Butter);
            // Tombstones block straight-line shots (lobbed shots bypass them!)
            if !lobbed {
                if let Some(ti) = tombstones.iter().position(|t| {
                    t.row == shot.row
                        && t.hp > 0.
                        && (t.col as f32 + 0.5) >= old_x - 0.1
                        && (t.col as f32 + 0.25) <= shot.x
                }) {
                    tombstones[ti].hp -= shot.dmg;
                    tombstones[ti].flash = 0.18;
                    impacts.push((
                        Vec2::new(tombstones[ti].col as f32 + 0.5, shot.row as f32 + 0.5),
                        GardenEffectKind::Hit,
                    ));
                    return false;
                }
            }
            let target = self
                .enemies
                .iter()
                .enumerate()
                .filter(|(_, enemy)| {
                    enemy.row == shot.row
                        && enemy.hp > 0.
                        && enemy.x + enemy.kind.radius() >= old_x
                        && enemy.x - enemy.kind.radius() <= shot.x
                })
                .min_by(|(_, a), (_, b)| a.x.total_cmp(&b.x))
                .map(|(index, _)| index);
            if let Some(index) = target {
                let enemy = &mut self.enemies[index];
                let slow_bonus = if (shot.frost || shot.frost_chill) && enemy.slow > 0. {
                    1.15
                } else {
                    1.0
                };
                if !lobbed && enemy.shield_hp > 0. {
                    let absorbed = enemy.shield_hp.min(shot.dmg);
                    enemy.shield_hp -= absorbed;
                    let overflow = shot.dmg - absorbed;
                    enemy.hp -= overflow * slow_bonus;
                } else {
                    let mult = if enemy.kind == GardenEnemyKind::Balloon && lobbed {
                        0.4
                    } else {
                        1.0
                    };
                    enemy.hp -= shot.dmg * mult * slow_bonus;
                }
                enemy.flash = 0.18;
                if shot.frost || shot.frost_chill {
                    enemy.slow = if shot.frost_chill { 5.0 } else { 3.5 };
                }
                if shot.kind == GardenShotKind::Butter {
                    enemy.stun = 3.0;
                    if enemy.is_boss && self.boss_slam_timer > 0. {
                        interrupted_boss = true;
                        interrupt_pops.push(Vec2::new(enemy.x, enemy.row as f32 + 0.2));
                    } else {
                        butter_pops.push(Vec2::new(enemy.x, enemy.row as f32 + 0.5));
                    }
                }
                impacts.push((
                    Vec2::new(enemy.x, enemy.row as f32 + 0.5),
                    if shot.frost { GardenEffectKind::Frost } else { GardenEffectKind::Hit },
                ));
                false
            } else {
                shot.x < 10.4
            }
        });
        if interrupted_boss {
            self.boss_slam_timer = 0.;
            self.boss_slam_targets.clear();
            self.boss_skill_cd = if self.boss_phase >= 3 { 6.5 } else { 8.5 };
        }
        for (pos, kind) in impacts {
            self.effect(pos, kind);
        }
        for pos in butter_pops {
            self.popup(pos, "黄油定身 3s!", true);
        }
        for pos in interrupt_pops {
            self.popup(pos, "大招已打断!", true);
        }
    }

    fn guard_actions(&mut self, dt: f32) {
        for row in 0..GARDEN_ROWS {
            if self
                .enemies
                .iter()
                .any(|enemy| enemy.row == row && enemy.hp > 0. && enemy.x < 0.05)
            {
                if self.guards[row] {
                    self.guards[row] = false;
                    self.guard_x[row] = Some(-0.2);
                    self.hint = "小推车帮你守住了这一条草地，快补上射手！".into();
                } else if self.guard_x[row].is_none() {
                    self.over = true;
                    self.won = false;
                    self.hint = "有小怪物溜进花园了，再来一次，把射手分到每一条草地".into();
                }
            }
            if let Some(x) = &mut self.guard_x[row] {
                *x += dt * 7.;
                for enemy in &mut self.enemies {
                    if enemy.row == row && enemy.hp > 0. && enemy.x <= *x + 0.38 {
                        enemy.hp = 0.;
                    }
                }
                if *x > 10.4 {
                    self.guard_x[row] = None;
                }
            }
        }
    }

    fn spawn_enemy(&mut self, row: usize, x: f32, kind: GardenEnemyKind) {
        let id = self.take_id();
        self.enemies.push(GardenEnemy {
            id,
            row,
            x,
            kind,
            is_boss: false,
            hp: kind.health(),
            max_hp: kind.health(),
            shield_hp: kind.shield_max(),
            age: 0.,
            flash: 0.,
            slow: 0.,
            stun: 0.,
            vaulted: false,
            biting: false,
            attack_in: 0.3,
        });
    }

    fn spawn_boss(&mut self, row: usize, x: f32) {
        let id = self.take_id();
        let max_hp = match self.chapter() {
            GardenChapter::Sunlight => 2200.,
            GardenChapter::SunsetFog => 2800.,
            GardenChapter::MoonlightNight => 3400.,
        };
        self.enemies.push(GardenEnemy {
            id,
            row,
            x,
            kind: GardenEnemyKind::Brute,
            is_boss: true,
            hp: max_hp,
            max_hp,
            shield_hp: 0.,
            age: 0.,
            flash: 0.,
            slow: 0.,
            stun: 0.,
            vaulted: false,
            biting: false,
            attack_in: 0.3,
        });
        self.boss_phase = 1;
        self.boss_skill_cd = 6.5;
        self.boss_slam_timer = 0.;
        self.boss_slam_targets.clear();
        self.boss_banner = "66%/33% 触发震地与召怪".into();
    }

    fn make_sun(&mut self, pos: Vec2, target_y: f32) {
        self.make_sun_val(pos, target_y, 25);
    }

    fn make_sun_val(&mut self, pos: Vec2, target_y: f32, value: u32) {
        let id = self.take_id();
        self.suns.push(GardenSun {
            id,
            pos,
            target_y,
            age: 0.,
            value,
        });
    }

    fn effect(&mut self, pos: Vec2, kind: GardenEffectKind) {
        self.effects.push(GardenEffect { pos, age: 0., kind });
    }

    fn popup(&mut self, pos: Vec2, text: impl Into<String>, gold: bool) {
        self.popups.push(GardenPopup {
            pos,
            text: text.into(),
            age: 0.,
            gold,
        });
    }

    fn remove_defeated(&mut self) {
        let mut deaths = Vec::new();
        let mut dropped_leaf = false;
        self.enemies.retain(|enemy| {
            if enemy.hp > 0. {
                true
            } else {
                self.score += enemy.kind.score();
                if enemy.kind == GardenEnemyKind::LeafCarrier {
                    dropped_leaf = true;
                }
                deaths.push(Vec2::new(enemy.x, enemy.row as f32 + 0.5));
                false
            }
        });
        if dropped_leaf && self.energy_leaves < 3 {
            self.energy_leaves += 1;
            if let Some(pos) = deaths.first() {
                self.popup(*pos, "能量豆 +1!", false);
            }
        }
        for pos in deaths {
            self.effect(pos, GardenEffectKind::Death);
        }
    }

    fn random(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng & 0x00ff_ffff) as f32 / 0x0100_0000u32 as f32
    }

    fn take_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub(super) fn demo(&mut self) {
        self.apply_demo_state("day");
    }

    pub(super) fn apply_demo_state(&mut self, mode: &str) {
        let base_stage = match mode {
            "sunset" => 12,
            "night" => 18,
            "loadout" => 10,
            "chapters" => 10,
            _ => 4,
        };
        *self = Self::for_stage(base_stage, 0);
        self.demo_frozen = true;
        self.deck = Self::recommended_deck(10);
        self.stage_stars = [3, 3, 3, 3, 3, 3, 3, 3, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0];
        if mode == "chapters" {
            self.screen = GardenScreen::Chapters;
            self.chapter_view = 1;
            return;
        }
        if mode == "loadout" {
            self.screen = GardenScreen::Loadout;
            return;
        }
        self.sunlight = 475;
        self.speed_2x = true;
        self.ready = false;
        self.wave = 3;
        self.progress = 0.62;
        self.energy_leaves = 2;
        if mode == "sunset" {
            self.wave = 5;
            self.progress = 0.72;
            self.plants = vec![
                GardenPlant { row: 0, col: 0, kind: GardenPlantKind::Sunflower, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 3. },
                GardenPlant { row: 0, col: 3, kind: GardenPlantKind::Mine, fusion: GardenFusion::None, hp: 95., max_hp: 95., age: 4., recoil: 0., flash: 0., armed: false, arm_timer: 1., ult_timer: 0., action_in: 0. },
                GardenPlant { row: 1, col: 1, kind: GardenPlantKind::Threepeater, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 2, col: 2, kind: GardenPlantKind::Reed, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 3, col: 0, kind: GardenPlantKind::Sunflower, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 3. },
                GardenPlant { row: 3, col: 1, kind: GardenPlantKind::Corn, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 4, col: 3, kind: GardenPlantKind::Nut, fusion: GardenFusion::None, hp: 620., max_hp: 620., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 0. },
            ];
            self.shots = vec![
                GardenShot { row: 1, x: 2.9, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Pea, dmg: 28. },
                GardenShot { row: 1, x: 4.6, frost: false, boosted: true, frost_chill: false, kind: GardenShotKind::Pea, dmg: 35. },
            ];
            self.spawn_enemy(0, 7.6, GardenEnemyKind::Conehead);
            self.spawn_enemy(1, 6.9, GardenEnemyKind::Balloon);
            self.spawn_enemy(2, 6.1, GardenEnemyKind::Shield);
            self.spawn_enemy(3, 4.55, GardenEnemyKind::Runner);
            self.spawn_enemy(4, 7.8, GardenEnemyKind::Vaulter);
            self.fog_clears = vec![GardenFogClear {
                center: Vec2::new(6.6, 2.0),
                radius: 1.45,
                remaining: 7.5,
            }];
            self.arcs.push(GardenArc {
                points: vec![Vec2::new(2.5, 2.5), Vec2::new(6.1, 2.5), Vec2::new(6.9, 1.5)],
                frost: true,
                age: 0.,
            });
            self.selected = GardenPlantKind::Reed;
        } else if mode == "night" {
            self.wave = 6;
            self.progress = 0.85;
            self.plants = vec![
                GardenPlant { row: 0, col: 0, kind: GardenPlantKind::Sunflower, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 2. },
                GardenPlant { row: 1, col: 1, kind: GardenPlantKind::Reed, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 1, col: 2, kind: GardenPlantKind::Frost, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 2, col: 3, kind: GardenPlantKind::Nut, fusion: GardenFusion::None, hp: 620., max_hp: 620., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 0. },
                GardenPlant { row: 3, col: 1, kind: GardenPlantKind::Corn, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 3, col: 2, kind: GardenPlantKind::Frost, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 3, col: 3, kind: GardenPlantKind::Nut, fusion: GardenFusion::None, hp: 620., max_hp: 620., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 0. },
                GardenPlant { row: 4, col: 0, kind: GardenPlantKind::Sunflower, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 2. },
            ];
            self.shots = vec![
                GardenShot { row: 1, x: 4.1, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Pea, dmg: 28. },
                GardenShot { row: 3, x: 4.5, frost: true, boosted: false, frost_chill: true, kind: GardenShotKind::Frost, dmg: 23. },
            ];
            self.link_arcs = vec![GardenLinkArc {
                from: Vec2::new(1.5, 1.5),
                to: Vec2::new(1.5, 3.5),
                purple: true,
                age: 0.,
            }];
            if let Some(t) = self.tombstones.iter_mut().find(|t| t.row == 2 && t.col == 5) {
                t.ambush_in = 3.0;
            }
            self.spawn_boss(2, 6.85);
            if let Some(b) = self.enemies.iter_mut().find(|e| e.is_boss) {
                b.hp = b.max_hp * 0.52;
            }
            self.boss_phase = 2;
            self.boss_slam_targets = vec![(2, 3), (3, 3)];
            self.boss_slam_timer = 1.6;
            self.boss_banner = "P2 狂暴 · 66%/33% 触发震地与召怪".into();
            self.selected = GardenPlantKind::Reed;
        } else {
            self.plants = vec![
                GardenPlant { row: 0, col: 0, kind: GardenPlantKind::Sunflower, fusion: GardenFusion::TwinSunflower, hp: 185., max_hp: 185., age: 2., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 2. },
                GardenPlant { row: 0, col: 3, kind: GardenPlantKind::Mine, fusion: GardenFusion::None, hp: 95., max_hp: 95., age: 4., recoil: 0., flash: 0., armed: true, arm_timer: 0., ult_timer: 0., action_in: 0. },
                GardenPlant { row: 1, col: 1, kind: GardenPlantKind::Threepeater, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 2., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 2, col: 2, kind: GardenPlantKind::Reed, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 2., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 3, col: 1, kind: GardenPlantKind::Corn, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 2., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 4, col: 3, kind: GardenPlantKind::Nut, fusion: GardenFusion::LavaNut, hp: 920., max_hp: 920., age: 2., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 0. },
            ];
            self.shots = vec![
                GardenShot { row: 0, x: 2.3, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Pea, dmg: 28. },
                GardenShot { row: 1, x: 2.3, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Pea, dmg: 28. },
                GardenShot { row: 1, x: 3.6, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Pea, dmg: 28. },
                GardenShot { row: 2, x: 2.9, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Pea, dmg: 28. },
            ];
            self.link_arcs = vec![
                GardenLinkArc { from: Vec2::new(1.5, 1.5), to: Vec2::new(2.5, 2.5), purple: false, age: 0. },
                GardenLinkArc { from: Vec2::new(2.5, 2.5), to: Vec2::new(1.5, 3.5), purple: false, age: 0. },
            ];
            self.suns = vec![
                GardenSun { id: 901, pos: Vec2::new(2.8, 1.4), target_y: 2.0, age: 1., value: 25 },
                GardenSun { id: 902, pos: Vec2::new(5.1, 0.9), target_y: 1.8, age: 1., value: 25 },
                GardenSun { id: 903, pos: Vec2::new(6.9, 1.9), target_y: 2.2, age: 1., value: 25 },
            ];
            self.sunstorm_timer = 6.0;
            self.spawn_enemy(0, 5.7, GardenEnemyKind::Conehead);
            self.spawn_enemy(1, 6.9, GardenEnemyKind::Balloon);
            self.spawn_enemy(2, 5.8, GardenEnemyKind::Shield);
            self.spawn_enemy(3, 5.2, GardenEnemyKind::Vaulter);
            self.enemies[3].stun = 3.0;
            self.spawn_enemy(4, 7.4, GardenEnemyKind::LeafCarrier);
            self.arcs.push(GardenArc {
                points: vec![Vec2::new(2.5, 2.5), Vec2::new(5.8, 2.5), Vec2::new(6.9, 1.5)],
                frost: false,
                age: 0.,
            });
            self.popup(Vec2::new(2.5, 1.85), "3连动大招触发!", true);
            self.popup(Vec2::new(5.2, 3.85), "黄油定身 3s!", true);
            self.selected = GardenPlantKind::Pea;
        }
    }
}

#[cfg(test)]
mod garden_tests {
    use super::*;

    fn running() -> GardenGame {
        let mut game = GardenGame::new();
        game.start();
        game.spawn_plan.clear();
        game.spawn_plan.push(GardenSpawn {
            at: 999.,
            row: 0,
            wave: 1,
            kind: GardenEnemyKind::Sprout,
        });
        game
    }

    #[test]
    fn planting_validates_price_occupancy_bounds_and_cooldown() {
        let mut game = running();
        assert!(game.plant(1, 1));
        assert_eq!(game.sunlight, 200);
        // Same-tile Pea + Pea fuses into ★2 DoublePea when cooldown is ready; busy cooldown rejects!
        assert!(!game.plant(1, 1));
        assert!(!game.plant(3, 1));
        assert!(!game.plant(5, 0));
        game.advance(1.);
        assert!(game.plant(3, 1));
        game.sunlight = 99;
        game.advance(1.);
        assert!(!game.plant(1, 2));
        assert_eq!(game.sunlight, 99);
    }

    #[test]
    fn same_tile_fusion_upgrades_six_recipes() {
        let mut g = GardenGame::for_stage(8, 0);
        g.sunlight = 2000;
        g.select(GardenPlantKind::Sunflower.index());
        assert!(g.plant(0, 0));
        assert!(g.plant(0, 0));
        assert_eq!(g.plants[0].fusion, GardenFusion::TwinSunflower);

        g.select(GardenPlantKind::Pea.index());
        assert!(g.plant(1, 0));
        g.select(GardenPlantKind::Frost.index());
        assert!(g.plant(1, 0));
        assert_eq!(g.plants[1].fusion, GardenFusion::FrostTwin);

        g.select(GardenPlantKind::Nut.index());
        assert!(g.plant(2, 0));
        g.spawn_enemy(2, 7.0, GardenEnemyKind::Sprout);
        g.select(GardenPlantKind::Chili.index());
        assert!(g.plant(2, 0));
        assert_eq!(g.plants[2].fusion, GardenFusion::LavaNut);

        g.select(GardenPlantKind::Reed.index());
        assert!(g.plant(3, 0));
        g.select(GardenPlantKind::Frost.index());
        assert!(g.plant(3, 0));
        assert_eq!(g.plants[3].fusion, GardenFusion::StormReed);

        g.select(GardenPlantKind::Corn.index());
        assert!(g.plant(4, 0));
        g.select(GardenPlantKind::Pea.index());
        assert!(g.plant(4, 0));
        assert_eq!(g.plants[4].fusion, GardenFusion::ButterCannon);
    }

    #[test]
    fn plant_food_and_new_zombies_behave_properly() {
        let mut g = GardenGame::for_stage(10, 0);
        g.sunlight = 1000;
        g.energy_leaves = 2;
        g.select(GardenPlantKind::Reed.index());
        assert!(g.plant(2, 1));
        g.spawn_enemy(2, 6.0, GardenEnemyKind::Shield);
        g.spawn_enemy(1, 6.0, GardenEnemyKind::Balloon);
        g.toggle_plant_food();
        assert!(g.use_plant_food(2, 1));
        assert_eq!(g.energy_leaves, 1);
        assert!(g.enemies.iter().all(|e| e.hp < e.max_hp));
    }

    #[test]
    fn preparation_allows_unhurried_repeated_planting() {
        let mut game = GardenGame::new();
        assert!(game.plant(1, 0));
        assert!(game.plant(3, 0));
        game.advance(1.);
        assert_eq!(game.elapsed, 0.);
        assert!(game.enemies.is_empty());
    }

    #[test]
    fn shot_hits_nearest_enemy_in_its_lane_without_tunneling() {
        let mut game = running();
        game.spawn_enemy(0, 2.0, GardenEnemyKind::Sprout);
        game.spawn_enemy(1, 2.5, GardenEnemyKind::Sprout);
        game.spawn_enemy(1, 3.0, GardenEnemyKind::Sprout);
        game.shots.push(GardenShot { row: 1, x: 1.0, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Pea, dmg: 36. });
        game.advance(0.5);
        assert_eq!(game.enemies[0].hp, 105.);
        assert_eq!(game.enemies[1].hp, 69.);
        assert_eq!(game.enemies[2].hp, 105.);
        assert!(game.shots.is_empty());
    }

    #[test]
    fn frost_projectile_slows_only_the_hit_enemy() {
        let mut game = running();
        game.spawn_enemy(1, 2., GardenEnemyKind::Runner);
        game.spawn_enemy(2, 2., GardenEnemyKind::Runner);
        game.shots.push(GardenShot { row: 1, x: 1.7, frost: true, boosted: false, frost_chill: false, kind: GardenShotKind::Frost, dmg: 23. });
        game.advance(0.1);
        assert!(game.enemies[0].slow > 3.);
        assert_eq!(game.enemies[1].slow, 0.);
        let slow_x = game.enemies[0].x;
        let normal_x = game.enemies[1].x;
        game.advance(1.);
        assert!(slow_x - game.enemies[0].x < (normal_x - game.enemies[1].x) * 0.5);
    }

    #[test]
    fn chili_clears_only_its_lane_and_has_a_cooldown() {
        let mut game = running();
        game.sunlight = 400;
        game.select(GardenPlantKind::Chili.index());
        game.spawn_enemy(1, 7., GardenEnemyKind::Brute);
        game.spawn_enemy(1, 8., GardenEnemyKind::Bucket);
        game.spawn_enemy(2, 7., GardenEnemyKind::Sprout);
        assert!(game.plant(1, 2));
        assert_eq!(game.enemies.len(), 1);
        assert_eq!(game.enemies[0].row, 2);
        assert_eq!(game.sunlight, 250);
        assert!(!game.plant(2, 2));
        assert_eq!(game.score, 550);
    }

    #[test]
    fn chili_does_not_waste_sunlight_on_an_empty_lane() {
        let mut game = GardenGame::new();
        game.select(GardenPlantKind::Chili.index());
        assert!(!game.plant(2, 3));
        assert_eq!(game.sunlight, 300);
        game.start();
        assert!(!game.plant(2, 3));
        assert_eq!(game.sunlight, 300);
        assert_eq!(game.cooldowns[GardenPlantKind::Chili.index()], 0.);
        assert!(game.effects.is_empty());
    }

    #[test]
    fn pause_freezes_combat_resources_and_input() {
        let mut game = running();
        game.spawn_enemy(2, 6., GardenEnemyKind::Sprout);
        game.make_sun(Vec2::new(1., 1.), 1.);
        let id = game.suns[0].id;
        game.toggle_pause();
        assert!(!game.advance(1.));
        assert!(!game.plant(2, 0));
        assert!(!game.collect(id));
        assert_eq!(game.enemies[0].x, 6.);
    }

    #[test]
    fn campaign_advances_through_eighteen_stages_and_restarts() {
        let mut game = GardenGame::new();
        for stage in 1..=GARDEN_TOTAL_STAGES {
            assert_eq!(game.stage, stage);
            let initial_score = game.score;
            game.start();
            for _ in 0..1800 {
                for enemy in &mut game.enemies {
                    enemy.hp = 0.;
                }
                game.advance(0.1);
                if game.over {
                    break;
                }
            }
            assert!(game.won, "garden {stage} never finished");
            assert!(game.score > initial_score);
            game.next_stage();
            assert!(game.ready);
        }
        assert_eq!(game.stage, 1);
    }

    #[test]
    fn loadout_swap_and_speed_toggle_work() {
        let mut g = GardenGame::new();
        g.toggle_speed();
        assert!(g.speed_2x);
        g.toggle_deck_plant(GardenPlantKind::Corn.index());
        assert!(g.deck.contains(&GardenPlantKind::Corn));
    }

    #[test]
    fn stage_one_opens_three_lanes_and_blocks_outer_rows() {
        let g = GardenGame::new();
        assert!(!g.lane_active(0));
        assert!(g.lane_active(1));
        assert!(g.lane_active(2));
        assert!(g.lane_active(3));
        assert!(!g.lane_active(4));
        assert_eq!(g.sunlight, 300);
        assert_eq!(g.tile_at(1, 0), GardenTileKind::SunFertile);
        assert_eq!(g.tile_at(3, 0), GardenTileKind::SunFertile);
        assert_eq!(g.tile_at(1, 1), GardenTileKind::PowerCyan);
        assert_eq!(g.tile_at(2, 2), GardenTileKind::PowerCyan);
        assert_eq!(g.tile_at(3, 1), GardenTileKind::PowerCyan);
    }

    #[test]
    fn power_tiles_trigger_linked_ultimates_together() {
        let mut g = GardenGame::for_stage(4, 0);
        g.start();
        g.sunlight = 1000;
        g.energy_leaves = 1;
        g.select(GardenPlantKind::Pea.index());
        assert!(g.plant(1, 1));
        g.advance(1.2);
        assert!(g.plant(2, 2));
        g.advance(1.2);
        assert!(g.plant(3, 1));
        assert!(g.use_plant_food(1, 1));
        assert_eq!(g.energy_leaves, 0);
        assert!(g.plants.iter().all(|p| p.ult_timer > 0.));
        assert_eq!(g.link_arcs.len(), 2);
        assert!(g.popups.iter().any(|p| p.text.contains("3连动大招触发")));
    }

    #[test]
    fn sun_fertile_and_wind_boost_and_frost_chill_work() {
        let mut g = GardenGame::for_stage(4, 0);
        g.start();
        g.spawn_plan = vec![GardenSpawn { at: 999., wave: 1, row: 0, kind: GardenEnemyKind::Sprout }];
        g.sunlight = 500;
        g.select(GardenPlantKind::Sunflower.index());
        assert!(g.plant(0, 0));
        g.plants[0].action_in = 0.01;
        g.advance(0.1);
        assert_eq!(g.suns.last().unwrap().value, 32);

        let mut g2 = GardenGame::for_stage(10, 0);
        g2.start();
        g2.spawn_plan = vec![GardenSpawn { at: 999., wave: 1, row: 0, kind: GardenEnemyKind::Sprout }];
        g2.shots.push(GardenShot { row: 1, x: 3.1, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Pea, dmg: 36. });
        g2.advance(0.05);
        assert!(g2.shots[0].boosted);
        assert!((g2.shots[0].dmg - 45.).abs() < 0.01);

        let mut g3 = GardenGame::for_stage(15, 0);
        g3.start();
        g3.spawn_plan = vec![GardenSpawn { at: 999., wave: 1, row: 0, kind: GardenEnemyKind::Sprout }];
        g3.spawn_enemy(1, 2.6, GardenEnemyKind::Bucket);
        g3.shots.push(GardenShot { row: 1, x: 2.0, frost: true, boosted: false, frost_chill: true, kind: GardenShotKind::Frost, dmg: 23. });
        g3.advance(0.2);
        assert!(g3.enemies[0].slow >= 4.5);
    }

    #[test]
    fn chapter_two_fog_hides_and_clearing_reveals() {
        let mut g = GardenGame::for_stage(10, 0);
        g.start();
        assert!(!g.is_in_fog(1, 4.2));
        assert!(g.is_in_fog(1, 6.5));
        g.add_fog_clear(Vec2::new(6.5, 1.5), 1.9, 7.5);
        assert!(!g.is_in_fog(1, 6.5));
        for _ in 0..9 {
            g.advance(1.0);
        }
        assert!(g.is_in_fog(1, 6.5));
    }

    #[test]
    fn night_tombstones_block_planting_and_straight_shots_shatter_and_ambush() {
        let mut g = GardenGame::for_stage(15, 0);
        g.start();
        g.spawn_plan = vec![GardenSpawn { at: 999., wave: 1, row: 0, kind: GardenEnemyKind::Sprout }];
        assert_eq!(g.tombstones.len(), 3);
        assert!(!g.plant(0, 6));
        assert!(g.hint.contains("石碑"));
        g.sunlight = 500;
        let pre_sun = g.sunlight;
        g.shots.push(GardenShot { row: 0, x: 5.9, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Pea, dmg: 300. });
        g.advance(0.3);
        assert_eq!(g.tombstones.len(), 2);
        assert_eq!(g.sunlight, pre_sun + 50);
        // Lobbed shots bypass tombstones
        g.spawn_enemy(2, 6.2, GardenEnemyKind::Sprout);
        g.shots.push(GardenShot { row: 2, x: 4.9, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Kernel, dmg: 32. });
        g.advance(0.4);
        assert!(g.enemies[0].hp < g.enemies[0].max_hp);
        assert!(g.tombstones.iter().any(|t| t.row == 2 && t.col == 5));
        // Ambush spawn when timer expires
        let t = g.tombstones.iter_mut().find(|t| t.row == 2 && t.col == 5).unwrap();
        t.ambush_in = 0.05;
        let pre_en = g.enemies.len();
        g.advance(0.2);
        assert!(g.enemies.len() > pre_en);
    }

    #[test]
    fn boss_phases_slam_and_butter_interrupt_work() {
        let mut g = GardenGame::for_stage(18, 0);
        g.start();
        g.spawn_plan.clear();
        g.sunlight = 1000;
        g.select(GardenPlantKind::Nut.index());
        assert!(g.plant(2, 3));
        g.spawn_boss(2, 7.0);
        assert_eq!(g.boss_phase, 1);
        // Drop to P2
        g.enemies[0].hp = g.enemies[0].max_hp * 0.55;
        g.advance(0.1);
        assert_eq!(g.boss_phase, 2);
        assert!(g.enemies.len() >= 3);
        // Trigger slam warning
        g.boss_skill_cd = 0.05;
        g.advance(0.2);
        assert!(g.boss_slam_timer > 0.);
        assert!(!g.boss_slam_targets.is_empty());
        // Interrupt with Butter shot
        g.shots.push(GardenShot { row: 2, x: 6.4, frost: false, boosted: false, frost_chill: false, kind: GardenShotKind::Butter, dmg: 48. });
        g.advance(0.2);
        assert_eq!(g.boss_slam_timer, 0.);
        assert!(g.boss_slam_targets.is_empty());
        assert!(g.popups.iter().any(|p| p.text.contains("大招已打断")));
        // Drop to P3
        g.enemies[0].hp = g.enemies[0].max_hp * 0.25;
        g.advance(0.1);
        assert_eq!(g.boss_phase, 3);
        assert!(g.boss_charge_timer > 0.);
    }
}
