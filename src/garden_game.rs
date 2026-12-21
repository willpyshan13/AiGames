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

#[derive(Clone, Debug)]
pub(super) struct GardenEnemy {
    pub(super) id: u32,
    pub(super) row: usize,
    pub(super) x: f32,
    pub(super) kind: GardenEnemyKind,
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
            &[1, 3]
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
                    15.
                } else if stage <= 3 {
                    12.
                } else if stage >= 12 {
                    8.5
                } else if stage >= 7 {
                    9.5
                } else {
                    10.5
                };
                let enemy_spacing = if stage == 1 {
                    2.7
                } else if stage <= 3 {
                    1.8
                } else {
                    1.35
                };
                spawn_plan.push(GardenSpawn {
                    at: 7. + f32::from(wave) * wave_spacing + i as f32 * enemy_spacing,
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
                "双路教学：先种向日葵和射手；敌人只走第 2、4 路，之后开放五路防守".into()
            } else {
                "点击种子卡种植或同格叠种融合 ★2；点击能量豆释放全屏大招".into()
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
        row < GARDEN_ROWS && (self.stage > 1 || self.endless || row == 1 || row == 3)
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
        let kind = self.plants[idx].kind;
        let pos = Vec2::new(col as f32 + 0.5, row as f32 + 0.5);
        match kind {
            GardenPlantKind::Sunflower => {
                for ox in [-0.45f32, 0., 0.45] {
                    self.make_sun_val(Vec2::new((pos.x + ox).clamp(0.4, 8.6), pos.y - 0.3), pos.y + 0.25, 50);
                }
                self.popup(pos, "阳光雨 +150!", true);
            }
            GardenPlantKind::Pea | GardenPlantKind::Threepeater => {
                self.plants[idx].ult_timer = 2.6;
                self.popup(pos, "加特林连射!", false);
            }
            GardenPlantKind::Frost => {
                self.plants[idx].ult_timer = 1.8;
                for en in &mut self.enemies {
                    if en.row == row {
                        en.slow = 4.5;
                        en.hp -= 140.;
                        en.flash = 0.25;
                    }
                }
                self.effect(Vec2::new(GARDEN_COLS as f32 * 0.5, row as f32 + 0.5), GardenEffectKind::Frost);
                self.popup(pos, "极寒冰暴!", false);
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
                for (r, c) in [(row, (col + 2).min(8)), ((row + 1) % GARDEN_ROWS, (col + 3).min(8))] {
                    if !self.plants.iter().any(|p| p.row == r && p.col == c) {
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
                for ti in targets {
                    let e = &mut self.enemies[ti];
                    e.hp -= 160.;
                    e.flash = 0.25;
                    pts.push(Vec2::new(e.x, e.row as f32 + 0.5));
                }
                if pts.len() > 1 {
                    self.arcs.push(GardenArc { points: pts, frost: true, age: 0. });
                }
                self.popup(pos, "雷暴云轰击!", false);
            }
            GardenPlantKind::Corn => {
                for en in &mut self.enemies {
                    if en.hp > 0. && en.kind != GardenEnemyKind::Balloon {
                        en.stun = 3.2;
                        en.hp -= 95.;
                        en.flash = 0.2;
                    }
                }
                self.effect(pos, GardenEffectKind::ButterRain);
                self.popup(pos, "全屏黄油雨!", true);
            }
            _ => {}
        }
        self.effect(pos, GardenEffectKind::Fuse);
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
        self.shots.push(GardenShot { row: 2, x: 4.7, frost: false, kind: GardenShotKind::Pea, dmg: 36. });
        self.shots.push(GardenShot { row: 4, x: 5.8, frost: true, kind: GardenShotKind::Frost, dmg: 23. });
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
                "怪物从右边进入第 2、4 路；射手同路输出，点或划过阳光自动收集".into()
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
            self.effect(
                Vec2::new(GARDEN_COLS as f32 * 0.5, row as f32 + 0.5),
                GardenEffectKind::Chili,
            );
            self.remove_defeated();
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
            self.effect(pos, GardenEffectKind::Boom);
            self.popup(pos, "BOOM! -300", true);
            self.remove_defeated();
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
            self.spawn_enemy(spawn.row, 9.7, spawn.kind);
            self.spawn_cursor += 1;
        }
        self.progress =
            (self.elapsed / self.spawn_plan.last().map_or(1., |s| s.at) * 0.94).min(0.94);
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
        self.plant_actions(dt);
        self.enemy_actions(dt);
        self.shot_actions(dt);
        self.guard_actions(dt);
        self.remove_defeated();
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

        for plant in &mut self.plants {
            plant.action_in -= dt;
            match plant.kind {
                GardenPlantKind::Sunflower if plant.action_in <= 0. => {
                    plant.action_in += 9.;
                    plant.recoil = 0.6;
                    let val = if plant.fusion == GardenFusion::TwinSunflower {
                        50
                    } else {
                        25
                    };
                    sunshine.push((Vec2::new(plant.col as f32 + 0.75, plant.row as f32 + 0.25), val));
                }
                GardenPlantKind::Pea | GardenPlantKind::Frost => {
                    let ahead = self.enemies.iter().any(|enemy| {
                        enemy.row == plant.row && enemy.hp > 0. && enemy.x > plant.col as f32 + 0.3
                    });
                    if (ahead || plant.ult_timer > 0.) && plant.action_in <= 0. {
                        let frost = plant.kind == GardenPlantKind::Frost;
                        let is_twin = matches!(plant.fusion, GardenFusion::DoublePea | GardenFusion::FrostTwin);
                        plant.action_in = if plant.ult_timer > 0. {
                            0.14
                        } else if frost {
                            1.35
                        } else if is_twin {
                            0.95
                        } else {
                            1.05
                        };
                        plant.recoil = 1.;
                        let count = if is_twin { 2 } else { 1 };
                        for i in 0..count {
                            self.shots.push(GardenShot {
                                row: plant.row,
                                x: plant.col as f32 + 0.85 + i as f32 * 0.22,
                                frost,
                                kind: if frost { GardenShotKind::Frost } else { GardenShotKind::Pea },
                                dmg: if frost { 23. } else { 36. },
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
                    });
                    if (ahead || plant.ult_timer > 0.) && plant.action_in <= 0. {
                        plant.action_in = if plant.ult_timer > 0. { 0.22 } else { 1.35 };
                        plant.recoil = 1.;
                        let rows_range = if plant.ult_timer > 0. { 0..GARDEN_ROWS } else { plant.row.saturating_sub(1)..(plant.row + 2).min(GARDEN_ROWS) };
                        for nr in rows_range {
                            self.shots.push(GardenShot {
                                row: nr,
                                x: plant.col as f32 + 0.85,
                                frost: false,
                                kind: GardenShotKind::Pea,
                                dmg: 28.,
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
                                && (e.x - ppos.x).abs() <= 5.2
                                && (e.row as f32 - plant.row as f32).abs() <= 2.2
                        })
                        .take(max_targets)
                        .map(|(i, _)| i)
                        .collect();
                    if !hits.is_empty() {
                        plant.action_in = 1.25;
                        plant.recoil = 0.8;
                        let is_storm = plant.fusion == GardenFusion::StormReed;
                        let mut pts = vec![ppos];
                        for ti in hits {
                            let e = &self.enemies[ti];
                            pts.push(Vec2::new(e.x, e.row as f32 + 0.5));
                            arc_hits.push((ti, if is_storm { 38. } else { 28. }, is_storm));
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
                        plant.action_in = if is_cannon { 1.05 } else { 1.45 };
                        plant.recoil = 1.;
                        let roll = ((plant.age * 73.17).sin() * 43758.5453).fract().abs();
                        let is_butter = roll < if is_cannon { 0.55 } else { 0.30 };
                        self.shots.push(GardenShot {
                            row: plant.row,
                            x: plant.col as f32 + 0.85,
                            frost: false,
                            kind: if is_butter { GardenShotKind::Butter } else { GardenShotKind::Kernel },
                            dmg: if is_butter { 48. } else { 32. },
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
        for (ti, dmg, frost) in arc_hits {
            if let Some(en) = self.enemies.get_mut(ti) {
                // Chain lightning bypasses screen-door shields & zaps balloons!
                en.hp -= dmg;
                en.flash = 0.2;
                if frost {
                    en.slow = 2.8;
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

    fn enemy_actions(&mut self, dt: f32) {
        let mut bite_effects = Vec::new();
        for enemy in &mut self.enemies {
            if enemy.hp <= 0. {
                continue;
            }
            if enemy.stun > 0. {
                enemy.stun = (enemy.stun - dt).max(0.);
                enemy.biting = false;
                continue;
            }
            let speed = enemy.kind.speed() * if enemy.slow > 0. { 0.42 } else { 1. };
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
        self.shots.retain_mut(|shot| {
            let old_x = shot.x;
            shot.x += 5.8 * dt;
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
                let lobbed = matches!(shot.kind, GardenShotKind::Kernel | GardenShotKind::Butter);
                if !lobbed && enemy.shield_hp > 0. {
                    let absorbed = enemy.shield_hp.min(shot.dmg);
                    enemy.shield_hp -= absorbed;
                    let overflow = shot.dmg - absorbed;
                    enemy.hp -= overflow;
                } else {
                    let mult = if enemy.kind == GardenEnemyKind::Balloon && lobbed {
                        0.4
                    } else {
                        1.0
                    };
                    enemy.hp -= shot.dmg * mult;
                }
                enemy.flash = 0.18;
                if shot.frost {
                    enemy.slow = 3.5;
                }
                if shot.kind == GardenShotKind::Butter {
                    enemy.stun = 3.0;
                    butter_pops.push(Vec2::new(enemy.x, enemy.row as f32 + 0.5));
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
        for (pos, kind) in impacts {
            self.effect(pos, kind);
        }
        for pos in butter_pops {
            self.popup(pos, "黄油定身 3s!", true);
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
            "night" => 15,
            "loadout" => 10,
            "chapters" => 10,
            _ => 4,
        };
        *self = Self::for_stage(base_stage, 0);
        self.demo_frozen = true;
        self.deck = Self::recommended_deck(10);
        // Swap balloon/shield/conehead/vaulter/brute preview for stage 10 loadout demo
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
            self.sunlight = 380;
            self.energy_leaves = 1;
            self.wave = 5;
            self.progress = 0.86;
            self.plants = vec![
                GardenPlant { row: 1, col: 1, kind: GardenPlantKind::Reed, fusion: GardenFusion::StormReed, hp: 185., max_hp: 185., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 2, col: 1, kind: GardenPlantKind::Corn, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
                GardenPlant { row: 3, col: 0, kind: GardenPlantKind::Sunflower, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 3. },
                GardenPlant { row: 3, col: 3, kind: GardenPlantKind::Nut, fusion: GardenFusion::None, hp: 620., max_hp: 620., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 0. },
                GardenPlant { row: 4, col: 1, kind: GardenPlantKind::Threepeater, fusion: GardenFusion::None, hp: 125., max_hp: 125., age: 3., recoil: 0., flash: 0., armed: false, arm_timer: 0., ult_timer: 0., action_in: 1. },
            ];
            self.spawn_enemy(1, 6.4, GardenEnemyKind::Shield);
            self.spawn_enemy(2, 7.2, GardenEnemyKind::Balloon);
            self.spawn_enemy(3, 6.6, GardenEnemyKind::Brute);
            self.enemies[2].hp = 952.;
            self.arcs.push(GardenArc {
                points: vec![Vec2::new(1.5, 1.5), Vec2::new(6.4, 1.5), Vec2::new(7.2, 2.5), Vec2::new(6.6, 3.5)],
                frost: true,
                age: 0.,
            });
            self.effect(Vec2::new(4.5, 2.5), GardenEffectKind::ButterRain);
            self.popup(Vec2::new(1.5, 2.9), "全屏黄油雨!", true);
            self.selected = GardenPlantKind::Corn;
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
                GardenShot { row: 0, x: 2.3, frost: false, kind: GardenShotKind::Pea, dmg: 28. },
                GardenShot { row: 1, x: 2.3, frost: false, kind: GardenShotKind::Pea, dmg: 28. },
                GardenShot { row: 1, x: 3.6, frost: false, kind: GardenShotKind::Pea, dmg: 28. },
                GardenShot { row: 2, x: 2.9, frost: false, kind: GardenShotKind::Pea, dmg: 28. },
            ];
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
            self.popup(Vec2::new(5.2, 3.85), "黄油定身 3s!", true);
            self.selected = GardenPlantKind::Reed;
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
        game.shots.push(GardenShot { row: 1, x: 1.0, frost: false, kind: GardenShotKind::Pea, dmg: 36. });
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
        game.shots.push(GardenShot { row: 1, x: 1.7, frost: true, kind: GardenShotKind::Frost, dmg: 23. });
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
}
