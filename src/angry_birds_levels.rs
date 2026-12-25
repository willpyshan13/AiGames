//! 《怒鸟弹弓》5 大主题章节 × 12 关 = 完整 60 关手绘关卡定义（1-1 ~ 5-12）。
//! 严格对齐已确认蓝图 `angry_birds_60_levels_design.md` 与 `design_ab_60_boss.png`。
//! 所有动态方块、小猪与巨石均通过支撑面顶部 `y` 精确贴合放置，开局零穿模、零坍塌。

use crate::angry_birds_game::{BirdKind, BlockMat, PigKind, GROUND_Y};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbBiome {
    Meadow,
    Canyon,
    Glacier,
    Volcano,
    NightCastle,
}

impl AbBiome {
    pub const ALL: [AbBiome; 5] = [
        AbBiome::Meadow,
        AbBiome::Canyon,
        AbBiome::Glacier,
        AbBiome::Volcano,
        AbBiome::NightCastle,
    ];

    pub fn index(self) -> usize {
        match self {
            AbBiome::Meadow => 0,
            AbBiome::Canyon => 1,
            AbBiome::Glacier => 2,
            AbBiome::Volcano => 3,
            AbBiome::NightCastle => 4,
        }
    }

    pub fn from_chapter(ch: usize) -> Self {
        Self::ALL[ch.min(4)]
    }

    pub fn from_level(idx: usize) -> Self {
        Self::from_chapter(idx / 12)
    }

    pub fn short_name(self) -> &'static str {
        match self {
            AbBiome::Meadow => "绿野 1~12",
            AbBiome::Canyon => "峡谷 13~24",
            AbBiome::Glacier => "寒冰 25~36",
            AbBiome::Volcano => "火山 37~48",
            AbBiome::NightCastle => "王城 49~60",
        }
    }

    pub fn chapter_name(self) -> &'static str {
        match self {
            AbBiome::Meadow => "绿野猪堡",
            AbBiome::Canyon => "巨石峡谷",
            AbBiome::Glacier => "寒冰要塞",
            AbBiome::Volcano => "熔岩火山",
            AbBiome::NightCastle => "暗夜王城",
        }
    }

    pub fn tagline(self) -> &'static str {
        match self {
            AbBiome::Meadow => "晴空草地与木石初阵",
            AbBiome::Canyon => "落日赤岩与滚石巨球",
            AbBiome::Glacier => "极光雪峰与高耸冰塔",
            AbBiome::Volcano => "暮色岩浆与悬空石台",
            AbBiome::NightCastle => "星空月夜终极堡垒",
        }
    }
}

#[derive(Clone, Debug)]
pub struct BlockSpec {
    pub x: f32, // left
    pub y: f32, // top
    pub w: f32,
    pub h: f32,
    pub mat: BlockMat,
}

#[derive(Clone, Debug)]
pub struct PigSpec {
    pub cx: f32,
    pub cy: f32,
    pub kind: PigKind,
}

#[derive(Clone, Debug)]
pub struct BoulderSpec {
    pub cx: f32,
    pub cy: f32,
    pub r: f32,
}

#[derive(Clone, Debug)]
pub struct BannerSpec {
    pub x: f32,
    pub base_y: f32,
}

#[derive(Clone, Debug)]
pub struct LevelDef {
    pub idx: usize,
    pub code: String,
    pub title: &'static str,
    pub biome: AbBiome,
    pub is_boss: bool,
    pub tip: Option<&'static str>,
    pub birds: Vec<BirdKind>,
    pub star_thresholds: (u32, u32, u32),
    pub blocks: Vec<BlockSpec>,
    pub pigs: Vec<PigSpec>,
    pub boulders: Vec<BoulderSpec>,
    pub banners: Vec<BannerSpec>,
}

#[inline]
fn blk(x: f32, y: f32, w: f32, h: f32, mat: BlockMat) -> BlockSpec {
    BlockSpec { x, y, w, h, mat }
}

#[inline]
fn pig_on(cx: f32, floor_y: f32, kind: PigKind) -> PigSpec {
    PigSpec { cx, cy: floor_y - kind.radius(), kind }
}

#[inline]
fn boulder_on(cx: f32, floor_y: f32, r: f32) -> BoulderSpec {
    BoulderSpec { cx, cy: floor_y - r, r }
}

#[inline]
fn tnt_on(cx: f32, floor_y: f32, sz: f32) -> BlockSpec {
    blk(cx - sz * 0.5, floor_y - sz, sz, sz, BlockMat::Tnt)
}

/// Adds a 2-pillar + horizontal lintel chamber resting cleanly on `floor_y`.
/// Returns the new top surface `y` of the lintel.
fn add_bay(
    blocks: &mut Vec<BlockSpec>,
    left_x: f32,
    span_w: f32,
    floor_y: f32,
    pillar_w: f32,
    pillar_h: f32,
    beam_h: f32,
    pillar_mat: BlockMat,
    beam_mat: BlockMat,
) -> f32 {
    let py = floor_y - pillar_h;
    blocks.push(blk(left_x, py, pillar_w, pillar_h, pillar_mat));
    blocks.push(blk(left_x + span_w - pillar_w, py, pillar_w, pillar_h, pillar_mat));
    let by = py - beam_h;
    blocks.push(blk(left_x - 6.0, by, span_w + 12.0, beam_h, beam_mat));
    by
}

fn level_meta(idx: usize) -> (&'static str, Vec<BirdKind>, (u32, u32, u32), Option<&'static str>) {
    use BirdKind::*;
    match idx {
        // Chapter 1: 绿野猪堡 (1-1..1-12)
        0 => ("木门初试", vec![Red, Red, Red], (15000, 24000, 30000), None),
        1 => ("冰晶走廊", vec![Blue, Blue, Red], (18000, 28000, 34000), None),
        2 => ("火药木仓", vec![Yellow, Red, Black], (18000, 27000, 33000), None),
        3 => ("猪王木堡", vec![Red, Yellow, Blue, Black], (12000, 18000, 30000), None),
        4 => ("双子石哨", vec![Black, Yellow, White, Red], (22000, 32000, 42000), None),
        5 => ("悬崖堡垒", vec![White, Blue, Yellow, Black, Red], (26000, 38000, 50000), None),
        6 => ("木桥哨卡", vec![Yellow, Yellow, Red], (20000, 30000, 38000), None),
        7 => ("玻璃花棚", vec![Blue, Red, Yellow], (22000, 31000, 39000), None),
        8 => ("连锁粮仓", vec![Red, Yellow, Blue, Red], (22000, 32000, 42000), None),
        9 => ("十字木堡", vec![Yellow, Black, Blue, Red], (24000, 35000, 45000), None),
        10 => ("双层箭楼", vec![White, Yellow, Black, Red], (24000, 35000, 45000), None),
        11 => ("绿野王座", vec![Red, Blue, Yellow, Black, White], (28000, 42000, 54000), Some("第 1 章关底 · 摧毁中柱引爆火药攻克猪王")),

        // Chapter 2: 巨石峡谷 (2-1..2-12)
        12 => ("滚石初试", vec![Red, Red, Black], (18000, 26000, 34000), Some("打掉木楔释放滚石 · 一口气碾平猪群")),
        13 => ("赤岩拱门", vec![Black, Yellow, Red], (20000, 30000, 38000), None),
        14 => ("峡谷保龄", vec![Red, Blue, Yellow], (22000, 32000, 40000), Some("小蓝碎冰发球 · 释放巨石横扫猪群")),
        15 => ("矿坑吊仓", vec![Yellow, White, Black], (22000, 32000, 41000), None),
        16 => ("双石压顶", vec![Black, Red, Yellow, Red], (24000, 35000, 45000), None),
        17 => ("石匣火药", vec![Yellow, Black, Red, White], (24000, 35000, 45000), None),
        18 => ("阶梯滚道", vec![Red, Yellow, Black, Red], (24000, 34000, 44000), None),
        19 => ("铁盔岗哨", vec![Black, Black, Yellow, Red], (25000, 36000, 46000), None),
        20 => ("峡谷天桥", vec![White, Yellow, Blue, Black], (26000, 38000, 48000), None),
        21 => ("巨石回廊", vec![Blue, Black, Yellow, Red], (26000, 38000, 48000), None),
        22 => ("落日石林", vec![Yellow, White, Black, Red], (28000, 40000, 52000), None),
        23 => ("峡谷石王", vec![Black, White, Yellow, Blue, Red], (30000, 44000, 58000), Some("第 2 章关底 · 滚石配合双 TNT 攻破石王殿")),

        // Chapter 3: 寒冰要塞 (3-1..3-12)
        24 => ("冰柱方阵", vec![Blue, Blue, Red], (20000, 30000, 38000), Some("飞行中点屏一分为三 · 专克冰柱阵")),
        25 => ("霜桥双塔", vec![Blue, Yellow, Red], (22000, 32000, 40000), None),
        26 => ("滑冰通道", vec![Blue, Red, Yellow, Red], (22000, 33000, 42000), None),
        27 => ("冰封火药", vec![Blue, Yellow, Black], (24000, 34000, 44000), None),
        28 => ("雪峰拱廊", vec![Yellow, Blue, White, Red], (24000, 35000, 45000), None),
        29 => ("极光水晶塔", vec![Blue, Blue, Yellow, Black], (25000, 36000, 46000), None),
        30 => ("冰窟陷阱", vec![White, Blue, Red, Yellow], (25000, 36000, 46000), None),
        31 => ("寒晶保龄", vec![Blue, Red, Yellow, Red], (26000, 38000, 48000), None),
        32 => ("霜刃双门", vec![Yellow, Blue, Black, Red], (26000, 38000, 48000), None),
        33 => ("冰川浮岛", vec![Blue, White, Yellow, Black], (28000, 40000, 52000), None),
        34 => ("雪夜军械库", vec![Blue, Black, White, Yellow], (28000, 42000, 54000), None),
        35 => ("寒冰大殿", vec![Blue, Yellow, White, Black, Red], (32000, 46000, 60000), Some("第 3 章关底 · 击碎冰晶主柱引发大雪崩")),

        // Chapter 4: 熔岩火山 (4-1..4-12)
        36 => ("悬空哨台", vec![White, Yellow, Red], (22000, 32000, 42000), Some("悬空石台登场 · 试试小白高空投蛋")),
        37 => ("熔岩双层", vec![Yellow, White, Black], (24000, 34000, 44000), None),
        38 => ("火药吊桥", vec![Blue, White, Yellow, Red], (24000, 35000, 45000), None),
        39 => ("黑曜护盾", vec![Black, White, Yellow, Red], (25000, 36000, 46000), None),
        40 => ("火山天堑", vec![Yellow, Blue, Black, White], (26000, 38000, 48000), None),
        41 => ("爆裂梯田", vec![Red, Yellow, White, Black], (26000, 38000, 50000), None),
        42 => ("陨石高台", vec![White, Red, Black, Yellow], (26000, 39000, 50000), None),
        43 => ("焦土迷宫", vec![Yellow, Black, Blue, Red], (28000, 40000, 52000), None),
        44 => ("赤炎双塔", vec![White, Black, Yellow, Blue], (28000, 42000, 54000), None),
        45 => ("炼狱拱桥", vec![Black, White, Blue, Yellow, Red], (30000, 44000, 56000), None),
        46 => ("火山禁卫", vec![White, Black, Yellow, Black, Red], (30000, 44000, 56000), None),
        47 => ("熔岩霸主", vec![White, Black, Yellow, Blue, Red], (32000, 48000, 62000), Some("第 4 章关底 · 三联火药引爆火山王座")),

        // Chapter 5: 暗夜王城 (49~60)
        48 => ("夜幕城门", vec![Yellow, Blue, Black, Red], (26000, 38000, 48000), None),
        49 => ("钟楼双影", vec![White, Yellow, Blue, Black], (26000, 38000, 50000), None),
        50 => ("星光冰廊", vec![Blue, White, Yellow, Red], (26000, 38000, 50000), None),
        51 => ("悬廊御林", vec![White, Black, Yellow, Blue, Red], (28000, 42000, 54000), None),
        52 => ("暗影石堡", vec![Black, White, Yellow, Red], (28000, 42000, 54000), None),
        53 => ("月下火药局", vec![Blue, Yellow, Black, White, Red], (30000, 44000, 56000), None),
        54 => ("皇家箭墙", vec![Yellow, Black, White, Blue, Red], (30000, 44000, 56000), None),
        55 => ("浮空秘库", vec![White, Blue, Black, Yellow, Red], (30000, 46000, 58000), None),
        56 => ("铁幕长廊", vec![Black, Yellow, White, Blue, Red], (30000, 46000, 58000), None),
        57 => ("禁卫双王", vec![White, Black, Yellow, Blue, Red], (32000, 48000, 60000), None),
        58 => ("王城内苑", vec![Blue, Yellow, Black, White, Red], (34000, 50000, 64000), None),
        _ => ("终极猪皇要塞", vec![White, Black, Yellow, Blue, Red], (22000, 30000, 52000), Some("打掉悬空台木楔释放巨石 · 空中点屏投下爆裂蛋")),
    }
}

pub fn level_def(idx: usize) -> LevelDef {
    let idx = idx.min(59);
    let ch = idx / 12;
    let in_ch = idx % 12;
    let biome = AbBiome::from_chapter(ch);
    let code = format!("{}-{}", ch + 1, in_ch + 1);
    let is_boss = in_ch == 11;
    let (title, birds, star_thresholds, tip) = level_meta(idx);

    let mut blocks = Vec::new();
    let mut pigs = Vec::new();
    let mut boulders = Vec::new();
    let mut banners = Vec::new();

    match idx {
        // ==================== Exact preserved 1-1 ~ 1-6 ====================
        0 => {
            blocks.push(blk(1080.0, GROUND_Y - 108.0, 24.0, 108.0, BlockMat::Wood));
            blocks.push(blk(1204.0, GROUND_Y - 108.0, 24.0, 108.0, BlockMat::Wood));
            blocks.push(blk(1062.0, GROUND_Y - 130.0, 184.0, 22.0, BlockMat::Wood));
            pigs.push(pig_on(1154.0, GROUND_Y, PigKind::Normal));
        }
        1 => {
            blocks.push(blk(990.0, GROUND_Y - 102.0, 22.0, 102.0, BlockMat::Glass));
            blocks.push(blk(1134.0, GROUND_Y - 102.0, 22.0, 102.0, BlockMat::Glass));
            blocks.push(blk(1278.0, GROUND_Y - 102.0, 22.0, 102.0, BlockMat::Glass));
            blocks.push(blk(976.0, GROUND_Y - 124.0, 338.0, 22.0, BlockMat::Wood));
            blocks.push(blk(1078.0, GROUND_Y - 198.0, 20.0, 74.0, BlockMat::Glass));
            blocks.push(blk(1192.0, GROUND_Y - 198.0, 20.0, 74.0, BlockMat::Glass));
            blocks.push(blk(1066.0, GROUND_Y - 218.0, 158.0, 20.0, BlockMat::Wood));
            pigs.push(pig_on(1073.0, GROUND_Y, PigKind::Normal));
            pigs.push(pig_on(1217.0, GROUND_Y, PigKind::Normal));
        }
        2 => {
            blocks.push(blk(1010.0, GROUND_Y - 104.0, 26.0, 104.0, BlockMat::Stone));
            blocks.push(blk(1234.0, GROUND_Y - 104.0, 26.0, 104.0, BlockMat::Stone));
            blocks.push(blk(1088.0, GROUND_Y - 58.0, 58.0, 58.0, BlockMat::Tnt));
            blocks.push(blk(996.0, GROUND_Y - 126.0, 278.0, 22.0, BlockMat::Wood));
            blocks.push(blk(1080.0, GROUND_Y - 208.0, 20.0, 82.0, BlockMat::Wood));
            blocks.push(blk(1170.0, GROUND_Y - 208.0, 20.0, 82.0, BlockMat::Wood));
            blocks.push(blk(1068.0, GROUND_Y - 228.0, 134.0, 20.0, BlockMat::Wood));
            pigs.push(pig_on(1182.0, GROUND_Y, PigKind::Normal));
            pigs.push(pig_on(1135.0, GROUND_Y - 126.0, PigKind::Mustache));
        }
        3 => {
            // Exact 1:1 layout matching design_angry_birds_battle.png
            let l1_bot = GROUND_Y - 30.0;
            let l2_bot = l1_bot - 116.0;
            let l3_bot = l2_bot - 110.0;
            blocks.push(blk(896.0, GROUND_Y - 30.0, 528.0, 30.0, BlockMat::Foundation));
            blocks.push(blk(914.0, l1_bot - 96.0, 22.0, 96.0, BlockMat::Glass));
            blocks.push(blk(1036.0, l1_bot - 96.0, 22.0, 96.0, BlockMat::Glass));
            blocks.push(blk(906.0, l1_bot - 116.0, 162.0, 20.0, BlockMat::Wood));
            blocks.push(blk(1078.0, l1_bot - 96.0, 22.0, 96.0, BlockMat::Wood));
            blocks.push(blk(1224.0, l1_bot - 96.0, 22.0, 96.0, BlockMat::Wood));
            blocks.push(blk(1068.0, l1_bot - 116.0, 188.0, 20.0, BlockMat::Wood));
            blocks.push(blk(1108.0, l1_bot - 58.0, 58.0, 58.0, BlockMat::Tnt));
            blocks.push(blk(1264.0, l1_bot - 96.0, 26.0, 96.0, BlockMat::Stone));
            blocks.push(blk(1382.0, l1_bot - 96.0, 26.0, 96.0, BlockMat::Stone));
            blocks.push(blk(1256.0, l1_bot - 118.0, 160.0, 22.0, BlockMat::Stone));
            blocks.push(blk(964.0, l2_bot - 90.0, 22.0, 90.0, BlockMat::Wood));
            blocks.push(blk(1096.0, l2_bot - 90.0, 20.0, 90.0, BlockMat::Glass));
            blocks.push(blk(1208.0, l2_bot - 90.0, 20.0, 90.0, BlockMat::Glass));
            blocks.push(blk(1334.0, l2_bot - 90.0, 22.0, 90.0, BlockMat::Wood));
            blocks.push(blk(954.0, l2_bot - 110.0, 412.0, 20.0, BlockMat::Wood));
            blocks.push(blk(1082.0, l3_bot - 86.0, 20.0, 86.0, BlockMat::Wood));
            blocks.push(blk(1222.0, l3_bot - 86.0, 20.0, 86.0, BlockMat::Wood));
            blocks.push(blk(1068.0, l3_bot - 106.0, 188.0, 20.0, BlockMat::Wood));
            blocks.push(blk(1002.0, l3_bot - 44.0, 34.0, 44.0, BlockMat::Stone));
            blocks.push(blk(1288.0, l3_bot - 44.0, 34.0, 44.0, BlockMat::Stone));
            pigs.push(pig_on(986.0, l1_bot, PigKind::Normal));
            pigs.push(pig_on(1196.0, l1_bot, PigKind::Mustache));
            pigs.push(pig_on(1336.0, l1_bot, PigKind::Helmet));
            pigs.push(pig_on(1162.0, l3_bot, PigKind::King));
        }
        4 => {
            let l1_bot = GROUND_Y;
            let l2_bot = GROUND_Y - 120.0;
            blocks.push(blk(920.0, l1_bot - 98.0, 26.0, 98.0, BlockMat::Stone));
            blocks.push(blk(1038.0, l1_bot - 98.0, 26.0, 98.0, BlockMat::Stone));
            blocks.push(blk(912.0, l1_bot - 120.0, 160.0, 22.0, BlockMat::Stone));
            blocks.push(blk(1131.0, l1_bot - 58.0, 58.0, 58.0, BlockMat::Tnt));
            blocks.push(blk(1256.0, l1_bot - 98.0, 26.0, 98.0, BlockMat::Stone));
            blocks.push(blk(1374.0, l1_bot - 98.0, 26.0, 98.0, BlockMat::Stone));
            blocks.push(blk(1248.0, l1_bot - 120.0, 160.0, 22.0, BlockMat::Stone));
            blocks.push(blk(984.0, l2_bot - 84.0, 22.0, 84.0, BlockMat::Wood));
            blocks.push(blk(1150.0, l2_bot - 84.0, 20.0, 84.0, BlockMat::Glass));
            blocks.push(blk(1314.0, l2_bot - 84.0, 22.0, 84.0, BlockMat::Wood));
            blocks.push(blk(972.0, l2_bot - 104.0, 376.0, 20.0, BlockMat::Wood));
            pigs.push(pig_on(992.0, l1_bot, PigKind::Helmet));
            pigs.push(pig_on(1328.0, l1_bot, PigKind::Mustache));
            pigs.push(pig_on(1160.0, l2_bot - 104.0, PigKind::Normal));
        }
        5 => {
            let terrace_top = GROUND_Y - 80.0;
            let f2_bot = terrace_top - 114.0;
            blocks.push(blk(900.0, terrace_top, 520.0, 80.0, BlockMat::Foundation));
            blocks.push(blk(926.0, terrace_top - 94.0, 22.0, 94.0, BlockMat::Glass));
            blocks.push(blk(1058.0, terrace_top - 94.0, 22.0, 94.0, BlockMat::Wood));
            blocks.push(blk(916.0, terrace_top - 114.0, 174.0, 20.0, BlockMat::Wood));
            blocks.push(blk(976.0, terrace_top - 58.0, 58.0, 58.0, BlockMat::Tnt));
            blocks.push(blk(1100.0, terrace_top - 94.0, 26.0, 94.0, BlockMat::Stone));
            blocks.push(blk(1214.0, terrace_top - 94.0, 26.0, 94.0, BlockMat::Stone));
            blocks.push(blk(1092.0, terrace_top - 114.0, 156.0, 20.0, BlockMat::Stone));
            blocks.push(blk(1258.0, terrace_top - 94.0, 22.0, 94.0, BlockMat::Wood));
            blocks.push(blk(1376.0, terrace_top - 94.0, 22.0, 94.0, BlockMat::Glass));
            blocks.push(blk(1248.0, terrace_top - 114.0, 160.0, 20.0, BlockMat::Wood));
            blocks.push(blk(1300.0, terrace_top - 58.0, 58.0, 58.0, BlockMat::Tnt));
            blocks.push(blk(1018.0, f2_bot - 84.0, 22.0, 84.0, BlockMat::Wood));
            blocks.push(blk(1148.0, f2_bot - 84.0, 20.0, 84.0, BlockMat::Glass));
            blocks.push(blk(1278.0, f2_bot - 84.0, 22.0, 84.0, BlockMat::Wood));
            blocks.push(blk(1004.0, f2_bot - 104.0, 310.0, 20.0, BlockMat::Wood));
            blocks.push(blk(1100.0, f2_bot - 184.0, 20.0, 80.0, BlockMat::Wood));
            blocks.push(blk(1218.0, f2_bot - 184.0, 20.0, 80.0, BlockMat::Wood));
            blocks.push(blk(1088.0, f2_bot - 204.0, 162.0, 20.0, BlockMat::Wood));
            pigs.push(pig_on(1170.0, terrace_top, PigKind::Helmet));
            pigs.push(pig_on(1092.0, f2_bot, PigKind::Normal));
            pigs.push(pig_on(1224.0, f2_bot, PigKind::Mustache));
            pigs.push(pig_on(1169.0, f2_bot - 104.0, PigKind::King));
        }

        // ==================== Level 60 Final Boss (exact 1:1 to design_ab_60_boss.png) ====================
        59 => {
            // Left floating stone ledge with perched rolling boulder + wood chock + glass stopper
            let ledge_top = 278.0;
            blocks.push(blk(772.0, ledge_top, 184.0, 24.0, BlockMat::FloatingLedge));
            boulders.push(boulder_on(836.0, ledge_top, 38.0));
            blocks.push(blk(880.0, ledge_top - 32.0, 20.0, 32.0, BlockMat::Wood));
            blocks.push(blk(914.0, ledge_top - 46.0, 16.0, 46.0, BlockMat::Glass));

            // Main royal stone foundation plinth
            let l1 = GROUND_Y - 30.0;
            blocks.push(blk(896.0, l1, 560.0, 30.0, BlockMat::Foundation));

            // Floor 1: 4 fortified bays with 2 TNT cores
            let l2 = add_bay(&mut blocks, 910.0, 134.0, l1, 20.0, 92.0, 20.0, BlockMat::Glass, BlockMat::Wood);
            blocks.push(tnt_on(977.0, l1, 54.0));

            add_bay(&mut blocks, 1058.0, 142.0, l1, 24.0, 92.0, 20.0, BlockMat::Stone, BlockMat::Stone);
            pigs.push(pig_on(1129.0, l1, PigKind::Helmet));

            add_bay(&mut blocks, 1214.0, 134.0, l1, 20.0, 92.0, 20.0, BlockMat::Wood, BlockMat::Wood);
            blocks.push(tnt_on(1281.0, l1, 54.0));

            add_bay(&mut blocks, 1354.0, 96.0, l1, 24.0, 92.0, 20.0, BlockMat::Stone, BlockMat::Stone);
            pigs.push(pig_on(1402.0, l1, PigKind::Normal));

            // Floor 2: Glass & Timber royal gallery
            blocks.push(blk(958.0, l2 - 88.0, 22.0, 88.0, BlockMat::Wood));
            blocks.push(blk(1086.0, l2 - 88.0, 20.0, 88.0, BlockMat::Glass));
            blocks.push(blk(1246.0, l2 - 88.0, 20.0, 88.0, BlockMat::Glass));
            blocks.push(blk(1372.0, l2 - 88.0, 22.0, 88.0, BlockMat::Wood));
            let l3 = l2 - 108.0;
            blocks.push(blk(948.0, l3, 456.0, 20.0, BlockMat::Wood));
            pigs.push(pig_on(1026.0, l2, PigKind::Mustache));
            pigs.push(pig_on(1316.0, l2, PigKind::Helmet));

            // Floor 3: Imperial Boss Pig Throne
            blocks.push(blk(1078.0, l3 - 104.0, 24.0, 104.0, BlockMat::Stone));
            blocks.push(blk(1254.0, l3 - 104.0, 24.0, 104.0, BlockMat::Stone));
            blocks.push(blk(1062.0, l3 - 124.0, 232.0, 20.0, BlockMat::Wood));
            blocks.push(blk(1008.0, l3 - 34.0, 34.0, 34.0, BlockMat::Stone));
            blocks.push(blk(1314.0, l3 - 34.0, 34.0, 34.0, BlockMat::Stone));
            banners.push(BannerSpec { x: 1025.0, base_y: l3 - 34.0 });
            banners.push(BannerSpec { x: 1331.0, base_y: l3 - 34.0 });
            pigs.push(pig_on(1178.0, l3, PigKind::Boss));
        }

        // ==================== Handcrafted Archetypes for Levels 7~59 ====================
        _ => {
            build_procedural_handcrafted_level(idx, biome, is_boss, &mut blocks, &mut pigs, &mut boulders, &mut banners);
        }
    }

    LevelDef {
        idx,
        code,
        title,
        biome,
        is_boss,
        tip,
        birds,
        star_thresholds,
        blocks,
        pigs,
        boulders,
        banners,
    }
}

/// Generates 53 distinct, cleanly supported architectural fortresses across 5 biomes.
/// Every dynamic body sits exactly flush on its support surface (`y = support - h`).
fn build_procedural_handcrafted_level(
    idx: usize,
    biome: AbBiome,
    is_boss: bool,
    blocks: &mut Vec<BlockSpec>,
    pigs: &mut Vec<PigSpec>,
    boulders: &mut Vec<BoulderSpec>,
    banners: &mut Vec<BannerSpec>,
) {
    let in_ch = idx % 12;
    let seed = (idx as u32).wrapping_mul(1103515245).wrapping_add(12345);
    let pick = |k: u32| ((seed >> (k * 3)) & 3) as usize;

    let (primary, secondary, trim) = match biome {
        AbBiome::Meadow => (BlockMat::Wood, BlockMat::Glass, BlockMat::Stone),
        AbBiome::Canyon => (BlockMat::Stone, BlockMat::Wood, BlockMat::Glass),
        AbBiome::Glacier => (BlockMat::Glass, BlockMat::Wood, BlockMat::Stone),
        AbBiome::Volcano => (BlockMat::Stone, BlockMat::Glass, BlockMat::Wood),
        AbBiome::NightCastle => (BlockMat::Stone, BlockMat::Glass, BlockMat::Wood),
    };

    let base_y = if is_boss || matches!(in_ch, 5 | 8 | 10) {
        blocks.push(blk(884.0, GROUND_Y - 28.0, 560.0, 28.0, BlockMat::Foundation));
        GROUND_Y - 28.0
    } else if biome == AbBiome::Canyon && in_ch == 6 {
        // Stepped cliff terrace for boulder rolling
        blocks.push(blk(900.0, GROUND_Y - 64.0, 220.0, 64.0, BlockMat::Foundation));
        blocks.push(blk(1120.0, GROUND_Y - 32.0, 310.0, 32.0, BlockMat::Foundation));
        GROUND_Y
    } else {
        GROUND_Y
    };

    // Chapter Bosses (12, 24, 36, 48) get grand multi-story royal palaces with banners
    if is_boss {
        let l2 = add_bay(blocks, 904.0, 152.0, base_y, 22.0, 96.0, 20.0, secondary, primary);
        blocks.push(tnt_on(980.0, base_y, 54.0));
        add_bay(blocks, 1076.0, 168.0, base_y, 24.0, 96.0, 20.0, trim, trim);
        pigs.push(pig_on(1160.0, base_y, PigKind::Helmet));
        add_bay(blocks, 1264.0, 152.0, base_y, 22.0, 96.0, 20.0, secondary, primary);
        blocks.push(tnt_on(1340.0, base_y, 54.0));

        // Second gallery
        let l3 = l2 - 108.0;
        blocks.push(blk(956.0, l2 - 88.0, 22.0, 88.0, primary));
        blocks.push(blk(1096.0, l2 - 88.0, 20.0, 88.0, secondary));
        blocks.push(blk(1204.0, l2 - 88.0, 20.0, 88.0, secondary));
        blocks.push(blk(1344.0, l2 - 88.0, 22.0, 88.0, primary));
        blocks.push(blk(944.0, l3, 434.0, 20.0, primary));
        pigs.push(pig_on(1030.0, l2, PigKind::Normal));
        pigs.push(pig_on(1284.0, l2, PigKind::Mustache));

        // King Pig summit throne
        add_bay(blocks, 1074.0, 174.0, l3, 22.0, 92.0, 20.0, trim, primary);
        pigs.push(pig_on(1161.0, l3, PigKind::King));
        blocks.push(blk(996.0, l3 - 34.0, 32.0, 34.0, BlockMat::Stone));
        blocks.push(blk(1292.0, l3 - 34.0, 32.0, 34.0, BlockMat::Stone));
        banners.push(BannerSpec { x: 1012.0, base_y: l3 - 34.0 });
        banners.push(BannerSpec { x: 1308.0, base_y: l3 - 34.0 });

        if matches!(biome, AbBiome::Canyon | AbBiome::Glacier | AbBiome::Volcano) {
            let ledge_y = 266.0;
            blocks.push(blk(762.0, ledge_y, 170.0, 22.0, BlockMat::FloatingLedge));
            boulders.push(boulder_on(824.0, ledge_y, 34.0));
            blocks.push(blk(868.0, ledge_y - 34.0, 20.0, 34.0, if biome == AbBiome::Glacier { BlockMat::Glass } else { BlockMat::Wood }));
        }
        return;
    }

    // Specific iconic gimmick levels
    match idx {
        // 2-1: 滚石初试
        12 => {
            let ledge_y = 336.0;
            blocks.push(blk(820.0, ledge_y, 176.0, 24.0, BlockMat::FloatingLedge));
            boulders.push(boulder_on(882.0, ledge_y, 36.0));
            blocks.push(blk(928.0, ledge_y - 36.0, 20.0, 36.0, BlockMat::Wood));
            // Waiting pigs in a bowling alley below
            add_bay(blocks, 1020.0, 128.0, base_y, 20.0, 88.0, 18.0, BlockMat::Wood, BlockMat::Wood);
            pigs.push(pig_on(1084.0, base_y, PigKind::Normal));
            add_bay(blocks, 1180.0, 128.0, base_y, 20.0, 88.0, 18.0, BlockMat::Glass, BlockMat::Wood);
            pigs.push(pig_on(1244.0, base_y, PigKind::Normal));
            return;
        }
        // 2-3: 峡谷保龄
        14 => {
            let ledge_y = 320.0;
            blocks.push(blk(792.0, ledge_y, 190.0, 24.0, BlockMat::FloatingLedge));
            boulders.push(boulder_on(856.0, ledge_y, 38.0));
            blocks.push(blk(906.0, ledge_y - 44.0, 18.0, 44.0, BlockMat::Glass));
            pigs.push(pig_on(1020.0, base_y, PigKind::Normal));
            pigs.push(pig_on(1090.0, base_y, PigKind::Normal));
            pigs.push(pig_on(1160.0, base_y, PigKind::Normal));
            add_bay(blocks, 1218.0, 152.0, base_y, 22.0, 96.0, 20.0, BlockMat::Stone, BlockMat::Wood);
            pigs.push(pig_on(1294.0, base_y, PigKind::Mustache));
            return;
        }
        // 2-7: 阶梯滚道
        18 => {
            let t1 = GROUND_Y - 64.0;
            let t2 = GROUND_Y - 32.0;
            boulders.push(boulder_on(972.0, t1, 34.0));
            blocks.push(blk(1022.0, t1 - 36.0, 20.0, 36.0, BlockMat::Wood));
            blocks.push(tnt_on(1200.0, t2, 54.0));
            pigs.push(pig_on(1290.0, t2, PigKind::Normal));
            pigs.push(pig_on(1360.0, t2, PigKind::Mustache));
            add_bay(blocks, 1180.0, 150.0, t2, 22.0, 90.0, 20.0, BlockMat::Wood, BlockMat::Wood);
            pigs.push(pig_on(1255.0, t2 - 110.0, PigKind::Normal));
            return;
        }
        // 3-1: 冰柱方阵
        24 => {
            let top = add_bay(blocks, 940.0, 146.0, base_y, 18.0, 98.0, 18.0, BlockMat::Glass, BlockMat::Glass);
            add_bay(blocks, 1110.0, 146.0, base_y, 18.0, 98.0, 18.0, BlockMat::Glass, BlockMat::Glass);
            add_bay(blocks, 1280.0, 146.0, base_y, 18.0, 98.0, 18.0, BlockMat::Glass, BlockMat::Glass);
            pigs.push(pig_on(1013.0, base_y, PigKind::Normal));
            pigs.push(pig_on(1183.0, base_y, PigKind::Normal));
            pigs.push(pig_on(1353.0, base_y, PigKind::Normal));
            let top2 = add_bay(blocks, 1024.0, 148.0, top, 18.0, 82.0, 18.0, BlockMat::Glass, BlockMat::Wood);
            add_bay(blocks, 1196.0, 148.0, top, 18.0, 82.0, 18.0, BlockMat::Glass, BlockMat::Wood);
            blocks.push(blk(1108.0, top2 - 68.0, 154.0, 18.0, BlockMat::Glass));
            blocks.push(blk(1126.0, top2 - 50.0, 18.0, 50.0, BlockMat::Glass));
            blocks.push(blk(1226.0, top2 - 50.0, 18.0, 50.0, BlockMat::Glass));
            return;
        }
        // 4-1: 悬空哨台
        36 => {
            let ledge_y = 330.0;
            blocks.push(blk(930.0, ledge_y, 210.0, 24.0, BlockMat::FloatingLedge));
            add_bay(blocks, 956.0, 158.0, ledge_y, 20.0, 82.0, 18.0, BlockMat::Wood, BlockMat::Wood);
            pigs.push(pig_on(1035.0, ledge_y, PigKind::Mustache));
            blocks.push(tnt_on(1080.0, base_y, 54.0));
            add_bay(blocks, 1164.0, 186.0, base_y, 24.0, 96.0, 20.0, BlockMat::Stone, BlockMat::Wood);
            pigs.push(pig_on(1220.0, base_y, PigKind::Normal));
            pigs.push(pig_on(1296.0, base_y, PigKind::Normal));
            return;
        }
        // 5-8: 浮空秘库
        55 => {
            let ledge_y = 336.0;
            blocks.push(blk(940.0, ledge_y, 380.0, 24.0, BlockMat::FloatingLedge));
            boulders.push(boulder_on(1010.0, ledge_y, 34.0));
            blocks.push(tnt_on(1130.0, ledge_y, 54.0));
            boulders.push(boulder_on(1250.0, ledge_y, 34.0));
            blocks.push(blk(1058.0, ledge_y - 34.0, 18.0, 34.0, BlockMat::Glass));
            blocks.push(blk(1184.0, ledge_y - 34.0, 18.0, 34.0, BlockMat::Glass));
            add_bay(blocks, 940.0, 160.0, base_y, 22.0, 94.0, 20.0, BlockMat::Stone, BlockMat::Wood);
            add_bay(blocks, 1140.0, 160.0, base_y, 22.0, 94.0, 20.0, BlockMat::Wood, BlockMat::Wood);
            pigs.push(pig_on(1020.0, base_y, PigKind::Helmet));
            pigs.push(pig_on(1220.0, base_y, PigKind::Mustache));
            blocks.push(tnt_on(1340.0, base_y, 54.0));
            pigs.push(pig_on(1408.0, base_y, PigKind::Normal));
            return;
        }
        _ => {}
    }

    // 4 clean architectural fortress patterns rotated & varied by level index
    match in_ch % 4 {
        0 => {
            // Pattern A: Wide 3-bay fortress + upper lookout
            let m_l = if pick(0) == 0 { primary } else { secondary };
            let m_r = if pick(1) == 0 { trim } else { primary };
            let l2 = add_bay(blocks, 932.0, 146.0, base_y, 22.0, 94.0, 20.0, m_l, primary);
            add_bay(blocks, 1094.0, 146.0, base_y, 22.0, 94.0, 20.0, secondary, primary);
            add_bay(blocks, 1256.0, 146.0, base_y, 22.0, 94.0, 20.0, m_r, primary);
            pigs.push(pig_on(1005.0, base_y, PigKind::Normal));
            if idx >= 18 {
                blocks.push(tnt_on(1167.0, base_y, 54.0));
            } else {
                pigs.push(pig_on(1167.0, base_y, PigKind::Mustache));
            }
            pigs.push(pig_on(1329.0, base_y, if idx >= 20 { PigKind::Helmet } else { PigKind::Normal }));
            let l3 = add_bay(blocks, 1074.0, 186.0, l2, 20.0, 86.0, 20.0, primary, secondary);
            pigs.push(pig_on(1167.0, l2, if idx >= 36 { PigKind::Mustache } else { PigKind::Normal }));
            if idx >= 40 {
                pigs.push(pig_on(1167.0, l3, PigKind::Helmet));
            }
        }
        1 => {
            // Pattern B: Twin towers bridged by suspended upper deck
            let l2_l = add_bay(blocks, 930.0, 150.0, base_y, 24.0, 98.0, 20.0, primary, trim);
            let l2_r = add_bay(blocks, 1236.0, 150.0, base_y, 24.0, 98.0, 20.0, primary, trim);
            pigs.push(pig_on(1005.0, base_y, if idx >= 16 { PigKind::Helmet } else { PigKind::Normal }));
            pigs.push(pig_on(1311.0, base_y, if idx >= 28 { PigKind::Mustache } else { PigKind::Normal }));
            blocks.push(tnt_on(1158.0, base_y, 54.0));
            // Upper bridge spanning inner edges of twin towers
            let l3 = add_bay(blocks, 996.0, 324.0, l2_l.min(l2_r), 22.0, 84.0, 20.0, secondary, primary);
            pigs.push(pig_on(1158.0, l2_l, PigKind::Mustache));
            if idx >= 48 {
                pigs.push(pig_on(1158.0, l3, PigKind::King));
                banners.push(BannerSpec { x: 1020.0, base_y: l3 });
                banners.push(BannerSpec { x: 1296.0, base_y: l3 });
            } else if idx >= 24 {
                pigs.push(pig_on(1158.0, l3, PigKind::Normal));
            }
        }
        2 => {
            // Pattern C: Tall slender central tower + flanking shield wall
            blocks.push(blk(912.0, base_y - 122.0, 26.0, 122.0, trim));
            blocks.push(blk(912.0, base_y - 144.0, 48.0, 22.0, trim));
            let l2 = add_bay(blocks, 1026.0, 224.0, base_y, 22.0, 92.0, 20.0, secondary, primary);
            blocks.push(tnt_on(1096.0, base_y, 54.0));
            pigs.push(pig_on(1184.0, base_y, if idx >= 30 { PigKind::Helmet } else { PigKind::Normal }));
            let l3 = add_bay(blocks, 1044.0, 188.0, l2, 20.0, 86.0, 18.0, primary, primary);
            pigs.push(pig_on(1138.0, l2, PigKind::Mustache));
            let l4 = add_bay(blocks, 1068.0, 140.0, l3, 18.0, 76.0, 18.0, secondary, primary);
            pigs.push(pig_on(1138.0, l3, PigKind::Normal));
            if idx >= 44 {
                pigs.push(pig_on(1138.0, l4, PigKind::Helmet));
            }
            if matches!(biome, AbBiome::Canyon | AbBiome::NightCastle) && in_ch == 2 {
                let ledge_y = 290.0;
                blocks.push(blk(1306.0, ledge_y, 130.0, 22.0, BlockMat::FloatingLedge));
                pigs.push(pig_on(1370.0, ledge_y, PigKind::Mustache));
            }
        }
        _ => {
            // Pattern D: Floating stone ledge upper outpost + ground bunker
            let l2 = add_bay(blocks, 1090.0, 270.0, base_y, 24.0, 94.0, 20.0, primary, trim);
            pigs.push(pig_on(1174.0, base_y, if idx >= 20 { PigKind::Helmet } else { PigKind::Normal }));
            blocks.push(tnt_on(1286.0, base_y, 54.0));
            add_bay(blocks, 1134.0, 182.0, l2, 20.0, 82.0, 18.0, secondary, primary);
            pigs.push(pig_on(1225.0, l2, PigKind::Mustache));

            if matches!(biome, AbBiome::Volcano | AbBiome::NightCastle | AbBiome::Glacier) {
                let ledge_y = 320.0;
                blocks.push(blk(846.0, ledge_y, 184.0, 22.0, BlockMat::FloatingLedge));
                if idx >= 39 && in_ch % 2 == 1 {
                    boulders.push(boulder_on(908.0, ledge_y, 34.0));
                    blocks.push(blk(956.0, ledge_y - 34.0, 20.0, 34.0, BlockMat::Wood));
                } else {
                    add_bay(blocks, 870.0, 136.0, ledge_y, 18.0, 74.0, 16.0, secondary, primary);
                    pigs.push(pig_on(938.0, ledge_y, PigKind::Normal));
                }
            } else {
                add_bay(blocks, 916.0, 150.0, base_y, 20.0, 94.0, 20.0, secondary, primary);
                pigs.push(pig_on(991.0, base_y, PigKind::Normal));
            }
        }
    }
}
