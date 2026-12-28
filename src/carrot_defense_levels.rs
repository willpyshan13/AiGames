//! 《保卫萝卜 · 萌系塔防》5 大主题 × 12 关 = 60 关数据、8 种炮塔与障碍物定义。

pub const GRID_COLS: usize = 12;
pub const GRID_ROWS: usize = 7;
pub const TOTAL_CHAPTERS: usize = 5;
pub const LEVELS_PER_CHAPTER: usize = 12;
pub const TOTAL_LEVELS: usize = TOTAL_CHAPTERS * LEVELS_PER_CHAPTER;
pub const CARROT_MAX_HP: i32 = 10;

// Design-space 2.5D isometric battlefield grid coordinates (1568×720 mobile landscape, NO bottom bar!)
// Board corners for (col, row) in [0..12] × [0..7]:
//   (0, 0) = (78, 298)   (0, 7) = (596, 77.5)
//   (12,0) = (966, 676)  (12,7) = (1484, 455.5)
pub const DESIGN_W: f32 = 1568.0;
pub const DESIGN_H: f32 = 720.0;
pub const ISO_OX: f32 = 78.0;
pub const ISO_OY: f32 = 298.0;
pub const ISO_UX: f32 = 74.0;
pub const ISO_UY: f32 = 31.5;
pub const ISO_VX: f32 = 74.0;
pub const ISO_VY: f32 = -31.5;
/// Legacy logical cell reference used for HUD/popup height offsets.
pub const CELL_H: f32 = 63.0;
/// Ground-plane scale: 1 grid cell = 100.0 symmetric distance units.
pub const ISO_CELL_UNITS: f32 = 100.0;

#[inline]
pub fn grid_to_screen(cf: f32, rf: f32) -> (f32, f32) {
    (
        ISO_OX + cf * ISO_UX + rf * ISO_VX,
        ISO_OY + cf * ISO_UY + rf * ISO_VY,
    )
}

#[inline]
pub fn screen_to_grid(dx: f32, dy: f32) -> (f32, f32) {
    let rx = dx - ISO_OX;
    let ry = dy - ISO_OY;
    let det = ISO_UX * ISO_VY - ISO_VX * ISO_UY;
    let cf = (rx * ISO_VY - ry * ISO_VX) / det;
    let rf = (ISO_UX * ry - ISO_UY * rx) / det;
    (cf, rf)
}

#[inline]
pub fn cell_center(col: u8, row: u8) -> (f32, f32) {
    grid_to_screen(col as f32 + 0.5, row as f32 + 0.5)
}

#[inline]
pub fn point_to_cell(dx: f32, dy: f32) -> Option<(u8, u8)> {
    let (cf, rf) = screen_to_grid(dx, dy);
    if cf < 0.0 || rf < 0.0 {
        return None;
    }
    let c = cf.floor() as isize;
    let r = rf.floor() as isize;
    if (0..GRID_COLS as isize).contains(&c) && (0..GRID_ROWS as isize).contains(&r) {
        Some((c as u8, r as u8))
    } else {
        None
    }
}

/// Convert two screen-space points to symmetric ground-plane distance units (1 cell = 100.0).
#[inline]
pub fn iso_ground_dist(x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let (c0, r0) = screen_to_grid(x0, y0);
    let (c1, r1) = screen_to_grid(x1, y1);
    (c1 - c0).hypot(r1 - r0) * ISO_CELL_UNITS
}

/// Return exact screen-space ellipse radii (rx, ry) matching `iso_ground_dist <= range`.
#[inline]
pub fn iso_range_radii(range: f32) -> (f32, f32) {
    let cells = range / ISO_CELL_UNITS;
    let s2 = std::f32::consts::SQRT_2;
    (cells * ISO_UX * s2, cells * ISO_UY * s2)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CdTheme {
    Sky,
    Jungle,
    Desert,
    Glacier,
    Ocean,
}

impl CdTheme {
    pub const ALL: [CdTheme; TOTAL_CHAPTERS] = [
        CdTheme::Sky,
        CdTheme::Jungle,
        CdTheme::Desert,
        CdTheme::Glacier,
        CdTheme::Ocean,
    ];

    pub fn from_chapter(ch: usize) -> Self {
        Self::ALL[ch.min(TOTAL_CHAPTERS - 1)]
    }

    pub fn name(self) -> &'static str {
        match self {
            CdTheme::Sky => "天际草坪",
            CdTheme::Jungle => "童话丛林",
            CdTheme::Desert => "暖阳沙漠",
            CdTheme::Glacier => "晶莹冰川",
            CdTheme::Ocean => "奇幻深海",
        }
    }

    pub fn boss_name(self) -> &'static str {
        match self {
            CdTheme::Sky => "巨型云朵大怪",
            CdTheme::Jungle => "巨型藤蔓树妖",
            CdTheme::Desert => "巨型沙虫王",
            CdTheme::Glacier => "巨型冰晶雪怪",
            CdTheme::Ocean => "巨型章鱼船长",
        }
    }

    pub fn bg_asset(self) -> &'static str {
        match self {
            CdTheme::Sky => "carrot_defense/bg_sky.webp",
            CdTheme::Jungle => "carrot_defense/bg_jungle.webp",
            CdTheme::Desert => "carrot_defense/bg_desert.webp",
            CdTheme::Glacier => "carrot_defense/bg_glacier.webp",
            CdTheme::Ocean => "carrot_defense/bg_ocean.webp",
        }
    }

    /// (top_rgb, side_rgb, highlight_rgb, shadow_rgb) for 3D sculpted buildable clay tiles
    pub fn grass_palette(self) -> ([u8; 3], [u8; 3], [u8; 3], [u8; 3]) {
        match self {
            CdTheme::Sky => ([158, 208, 92], [116, 162, 62], [192, 232, 128], [62, 92, 34]),
            CdTheme::Jungle => ([98, 172, 92], [68, 128, 62], [136, 206, 122], [32, 72, 32]),
            CdTheme::Desert => ([232, 198, 118], [190, 148, 78], [248, 224, 158], [118, 86, 42]),
            CdTheme::Glacier => ([206, 232, 246], [156, 196, 222], [236, 248, 255], [96, 134, 164]),
            CdTheme::Ocean => ([88, 194, 186], [56, 148, 148], [134, 224, 214], [28, 86, 98]),
        }
    }

    /// (cobble_a, cobble_b, mortar, edge) for 3D rounded cobblestone road tiles
    pub fn path_palette(self) -> ([u8; 3], [u8; 3], [u8; 3], [u8; 3]) {
        match self {
            CdTheme::Sky => ([242, 222, 176], [232, 208, 156], [196, 164, 114], [166, 132, 86]),
            CdTheme::Jungle => ([218, 196, 154], [202, 178, 136], [148, 122, 86], [112, 90, 62]),
            CdTheme::Desert => ([248, 232, 198], [236, 214, 172], [196, 166, 118], [158, 124, 78]),
            CdTheme::Glacier => ([234, 242, 250], [216, 228, 244], [166, 188, 214], [126, 152, 186]),
            CdTheme::Ocean => ([238, 226, 198], [222, 208, 178], [168, 156, 132], [118, 120, 108]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TurretKind {
    Bottle,
    IceStar,
    Sunflower,
    Rocket,
    Fan,
    Poison,
    MagicBall,
    Octopus,
}

impl TurretKind {
    pub const ALL: [TurretKind; 8] = [
        TurretKind::Bottle,
        TurretKind::IceStar,
        TurretKind::Sunflower,
        TurretKind::Rocket,
        TurretKind::Fan,
        TurretKind::Poison,
        TurretKind::MagicBall,
        TurretKind::Octopus,
    ];

    pub fn index(self) -> usize {
        match self {
            TurretKind::Bottle => 0,
            TurretKind::IceStar => 1,
            TurretKind::Sunflower => 2,
            TurretKind::Rocket => 3,
            TurretKind::Fan => 4,
            TurretKind::Poison => 5,
            TurretKind::MagicBall => 6,
            TurretKind::Octopus => 7,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            TurretKind::Bottle => "瓶子炮",
            TurretKind::IceStar => "冰冻星",
            TurretKind::Sunflower => "太阳花",
            TurretKind::Rocket => "小火箭",
            TurretKind::Fan => "穿透风扇",
            TurretKind::Poison => "毒针塔",
            TurretKind::MagicBall => "魔法球",
            TurretKind::Octopus => "章鱼泡泡",
        }
    }

    pub fn asset_path(self) -> &'static str {
        match self {
            TurretKind::Bottle => "carrot_defense/turret_bottle.webp",
            TurretKind::IceStar => "carrot_defense/turret_ice.webp",
            TurretKind::Sunflower => "carrot_defense/turret_sunflower.webp",
            TurretKind::Rocket => "carrot_defense/turret_rocket.webp",
            TurretKind::Fan => "carrot_defense/turret_fan.webp",
            TurretKind::Poison => "carrot_defense/turret_poison.webp",
            TurretKind::MagicBall => "carrot_defense/turret_magic.webp",
            TurretKind::Octopus => "carrot_defense/turret_octopus.webp",
        }
    }

    /// Costs for [build Lv1, upgrade Lv2, upgrade Lv3]
    pub fn costs(self) -> [u32; 3] {
        match self {
            TurretKind::Bottle => [100, 180, 260],
            TurretKind::IceStar => [180, 260, 320],
            TurretKind::Sunflower => [180, 260, 320],
            TurretKind::Rocket => [220, 320, 380],
            TurretKind::Fan => [160, 240, 320],
            TurretKind::Poison => [160, 240, 300],
            TurretKind::MagicBall => [160, 240, 320],
            TurretKind::Octopus => [220, 320, 380],
        }
    }

    pub fn build_cost(self) -> u32 {
        self.costs()[0]
    }

    pub fn upgrade_cost(self, level: u8) -> Option<u32> {
        match level {
            1 => Some(self.costs()[1]),
            2 => Some(self.costs()[2]),
            _ => None,
        }
    }

    pub fn total_invested(self, level: u8) -> u32 {
        let c = self.costs();
        match level {
            1 => c[0],
            2 => c[0] + c[1],
            _ => c[0] + c[1] + c[2],
        }
    }

    pub fn sell_value(self, level: u8) -> u32 {
        (self.total_invested(level) * 8 + 5) / 10
    }

    /// Attack range in symmetric isometric ground-plane units (1 cell = 100.0).
    pub fn range(self, level: u8) -> f32 {
        let base = match self {
            TurretKind::Bottle => 210.0,
            TurretKind::IceStar => 185.0,
            TurretKind::Sunflower => 170.0,
            TurretKind::Rocket => 295.0,
            TurretKind::Fan => 235.0,
            TurretKind::Poison => 215.0,
            TurretKind::MagicBall => 230.0,
            TurretKind::Octopus => 195.0,
        };
        let bonus = match level {
            1 => 0.0,
            2 => 28.0,
            _ => 58.0,
        };
        base + bonus
    }

    /// Seconds between attacks
    pub fn fire_interval(self, level: u8) -> f32 {
        let base = match self {
            TurretKind::Bottle => 0.38,
            TurretKind::IceStar => 0.95,
            TurretKind::Sunflower => 0.92,
            TurretKind::Rocket => 1.15,
            TurretKind::Fan => 0.80,
            TurretKind::Poison => 0.72,
            TurretKind::MagicBall => 0.56,
            TurretKind::Octopus => 0.88,
        };
        match level {
            1 => base,
            2 => base * 0.88,
            _ => base * 0.76,
        }
    }

    pub fn damage(self, level: u8) -> f32 {
        let base = match self {
            TurretKind::Bottle => 18.0,
            TurretKind::IceStar => 22.0,
            TurretKind::Sunflower => 30.0,
            TurretKind::Rocket => 52.0,
            TurretKind::Fan => 28.0,
            TurretKind::Poison => 22.0,
            TurretKind::MagicBall => 26.0,
            TurretKind::Octopus => 28.0,
        };
        match level {
            1 => base,
            2 => base * 1.55,
            _ => base * 2.30,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropKind {
    Chest,
    Lollipop,
    IceCream,
    Pine,
    Mushroom,
    Crystal,
}

impl PropKind {
    pub fn index(self) -> usize {
        match self {
            PropKind::Chest => 0,
            PropKind::Lollipop => 1,
            PropKind::IceCream => 2,
            PropKind::Pine => 3,
            PropKind::Mushroom => 4,
            PropKind::Crystal => 5,
        }
    }

    pub fn base_hp(self) -> f32 {
        match self {
            PropKind::Chest => 190.0,
            PropKind::Lollipop => 110.0,
            PropKind::IceCream => 130.0,
            PropKind::Pine => 165.0,
            PropKind::Mushroom => 140.0,
            PropKind::Crystal => 210.0,
        }
    }

    pub fn gold_reward(self) -> u32 {
        match self {
            PropKind::Chest => 150,
            PropKind::Lollipop => 65,
            PropKind::IceCream => 80,
            PropKind::Pine => 110,
            PropKind::Mushroom => 95,
            PropKind::Crystal => 140,
        }
    }

    pub fn asset_path(self) -> &'static str {
        match self {
            PropKind::Chest => "carrot_defense/prop_chest.webp",
            PropKind::Lollipop => "carrot_defense/prop_lollipop.webp",
            PropKind::IceCream => "carrot_defense/prop_icecream.webp",
            PropKind::Pine => "carrot_defense/prop_pine.webp",
            PropKind::Mushroom => "carrot_defense/prop_mushroom.webp",
            PropKind::Crystal => "carrot_defense/prop_crystal.webp",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MonsterKind {
    Pink,
    Purple,
    BlueFast,
    Green,
    Boss,
}

impl MonsterKind {
    pub fn index(self) -> usize {
        match self {
            MonsterKind::Pink => 0,
            MonsterKind::Purple => 1,
            MonsterKind::BlueFast => 2,
            MonsterKind::Green => 3,
            MonsterKind::Boss => 4,
        }
    }

    pub fn speed_cells(self) -> f32 {
        match self {
            MonsterKind::Pink => 1.32,
            MonsterKind::Purple => 1.02,
            MonsterKind::BlueFast => 1.88,
            MonsterKind::Green => 1.46,
            MonsterKind::Boss => 0.62,
        }
    }

    pub fn hp_mult(self) -> f32 {
        match self {
            MonsterKind::Pink => 1.0,
            MonsterKind::Purple => 1.65,
            MonsterKind::BlueFast => 0.78,
            MonsterKind::Green => 1.25,
            MonsterKind::Boss => 9.5,
        }
    }

    pub fn gold_reward(self) -> u32 {
        match self {
            MonsterKind::Pink => 14,
            MonsterKind::Purple => 20,
            MonsterKind::BlueFast => 18,
            MonsterKind::Green => 16,
            MonsterKind::Boss => 220,
        }
    }

    pub fn asset_path(self) -> &'static str {
        match self {
            MonsterKind::Pink => "carrot_defense/monster_pink.webp",
            MonsterKind::Purple => "carrot_defense/monster_purple.webp",
            MonsterKind::BlueFast => "carrot_defense/monster_blue.webp",
            MonsterKind::Green => "carrot_defense/monster_green.webp",
            MonsterKind::Boss => "carrot_defense/monster_boss.webp",
        }
    }

    pub fn carrot_damage(self) -> i32 {
        match self {
            MonsterKind::Boss => 5,
            _ => 1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PropSpawn {
    pub col: u8,
    pub row: u8,
    pub kind: PropKind,
    pub hidden_turret: Option<TurretKind>,
}

#[derive(Clone, Debug)]
pub struct LevelDef {
    pub index: usize,
    pub chapter: usize,
    pub stage_in_chapter: usize,
    pub theme: CdTheme,
    pub title: &'static str,
    pub shape_desc: &'static str,
    pub path: Vec<(u8, u8)>,
    pub props: Vec<PropSpawn>,
    pub available_turrets: Vec<TurretKind>,
    pub start_gold: u32,
    pub total_waves: u32,
    pub is_boss_level: bool,
    pub base_monster_hp: f32,
}

impl LevelDef {
    pub fn is_path(&self, col: u8, row: u8) -> bool {
        self.path.iter().any(|&(c, r)| c == col && r == row)
    }

    pub fn spawn_cell(&self) -> (u8, u8) {
        self.path[0]
    }

    pub fn carrot_cell(&self) -> (u8, u8) {
        *self.path.last().unwrap_or(&(11, 3))
    }
}

const LEVEL_TITLES: [&str; 12] = [
    "嫩芽小径",
    "草坪转角",
    "双花弯道",
    "糖果广场",
    "花瓣弯道",
    "阳光草坪",
    "糖果小径",
    "宝箱迷宫",
    "螺旋花园",
    "星光回廊",
    "风车长坡",
    "魔王决战",
];

const SHAPE_DESCS: [&str; 12] = [
    "7×12 轻快 L 弯",
    "7×12 经典折线",
    "7×12 双拐角道",
    "7×12 回字围城",
    "7×12 花瓣 S 弯",
    "7×12 经典 S 弯 · 含隐藏宝箱",
    "7×12 连续折返",
    "7×12 寻宝双环",
    "7×12 螺旋阵地",
    "7×12 交错长廊",
    "7×12 蛇形大道",
    "7×12 终极 BOSS 弯道",
];

fn expand_corners(corners: &[(u8, u8)]) -> Vec<(u8, u8)> {
    let mut path = Vec::new();
    for pair in corners.windows(2) {
        let (mut c, mut r) = pair[0];
        let (tc, tr) = pair[1];
        if path.is_empty() {
            path.push((c, r));
        }
        while c != tc || r != tr {
            if c < tc {
                c += 1;
            } else if c > tc {
                c -= 1;
            } else if r < tr {
                r += 1;
            } else if r > tr {
                r -= 1;
            }
            path.push((c, r));
        }
    }
    path
}

fn path_template(template: usize, flip_y: bool) -> Vec<(u8, u8)> {
    let corners: &[(u8, u8)] = match template % 12 {
        // 0: Gentle L-bend
        0 => &[(0, 2), (4, 2), (4, 5), (8, 5), (8, 2), (11, 2)],
        // 1: Classic Z-fold
        1 => &[(0, 1), (9, 1), (9, 3), (2, 3), (2, 5), (11, 5)],
        // 2: Wide double corner
        2 => &[(0, 5), (3, 5), (3, 1), (7, 1), (7, 5), (11, 5)],
        // 3: U-bracket fort
        3 => &[(0, 1), (1, 1), (1, 5), (10, 5), (10, 1), (6, 1), (6, 3), (4, 3)],
        // 4: Petal S-curve
        4 => &[(0, 3), (2, 3), (2, 1), (6, 1), (6, 5), (9, 5), (9, 2), (11, 2)],
        // 5: Iconic Carrot Fantasy Level 6 classic S-bend (Arch left -> Carrot right)
        5 => &[(0, 1), (2, 1), (2, 5), (5, 5), (5, 1), (8, 1), (8, 5), (11, 5)],
        // 6: Triple zigzag
        6 => &[(0, 1), (1, 1), (1, 4), (4, 4), (4, 1), (7, 1), (7, 5), (10, 5), (10, 2), (11, 2)],
        // 7: Treasure loop
        7 => &[(0, 2), (2, 2), (2, 5), (9, 5), (9, 1), (5, 1), (5, 3), (3, 3)],
        // 8: Spiral garden
        8 => &[(0, 0), (11, 0), (11, 6), (1, 6), (1, 2), (9, 2), (9, 4), (4, 4)],
        // 9: Long corridor wave
        9 => &[(0, 5), (2, 5), (2, 2), (4, 2), (4, 5), (6, 5), (6, 2), (8, 2), (8, 5), (11, 5)],
        // 10: High-low serpentine
        10 => &[(0, 1), (3, 1), (3, 5), (6, 5), (6, 1), (9, 1), (9, 5), (11, 5)],
        // 11: Boss epic gauntlet
        _ => &[(0, 1), (10, 1), (10, 3), (1, 3), (1, 5), (11, 5)],
    };
    let mut p = expand_corners(corners);
    if flip_y {
        for &mut (_, ref mut r) in &mut p {
            *r = (GRID_ROWS as u8 - 1) - *r;
        }
    }
    p
}

fn turrets_for_level(chapter: usize, stage: usize) -> Vec<TurretKind> {
    match chapter {
        0 => {
            if stage < 2 {
                vec![TurretKind::Bottle, TurretKind::IceStar, TurretKind::Sunflower]
            } else {
                vec![TurretKind::Bottle, TurretKind::IceStar, TurretKind::Sunflower, TurretKind::Rocket]
            }
        }
        1 => vec![
            TurretKind::Bottle,
            TurretKind::IceStar,
            TurretKind::Sunflower,
            TurretKind::Fan,
            TurretKind::Poison,
        ],
        2 => vec![
            TurretKind::Bottle,
            TurretKind::IceStar,
            TurretKind::Sunflower,
            TurretKind::Rocket,
            TurretKind::MagicBall,
        ],
        3 => vec![
            TurretKind::Bottle,
            TurretKind::IceStar,
            TurretKind::Rocket,
            TurretKind::Poison,
            TurretKind::Octopus,
        ],
        _ => TurretKind::ALL.to_vec(),
    }
}

fn prop_pool_for_theme(theme: CdTheme) -> [PropKind; 5] {
    match theme {
        CdTheme::Sky => [PropKind::Lollipop, PropKind::IceCream, PropKind::Pine, PropKind::Chest, PropKind::Lollipop],
        CdTheme::Jungle => [PropKind::Mushroom, PropKind::Pine, PropKind::Chest, PropKind::Mushroom, PropKind::Pine],
        CdTheme::Desert => [PropKind::Chest, PropKind::Crystal, PropKind::Pine, PropKind::IceCream, PropKind::Chest],
        CdTheme::Glacier => [PropKind::Crystal, PropKind::Pine, PropKind::Chest, PropKind::IceCream, PropKind::Crystal],
        CdTheme::Ocean => [PropKind::Crystal, PropKind::Mushroom, PropKind::Chest, PropKind::Lollipop, PropKind::Crystal],
    }
}

pub fn level_def(index: usize) -> LevelDef {
    let idx = index.min(TOTAL_LEVELS - 1);
    let chapter = idx / LEVELS_PER_CHAPTER;
    let stage = idx % LEVELS_PER_CHAPTER;
    let theme = CdTheme::from_chapter(chapter);
    let flip_y = chapter % 2 == 1 && stage != 11;
    let path = path_template(stage, flip_y);
    let is_boss_level = stage == LEVELS_PER_CHAPTER - 1;
    let available_turrets = turrets_for_level(chapter, stage);

    // Build deterministic obstacle layout avoiding path tiles & keeping at least half of grass open
    let mut props: Vec<PropSpawn> = Vec::new();
    let pool = prop_pool_for_theme(theme);
    let target_props: usize = if idx == 5 {
        14
    } else {
        (10 + (stage % 5) + (chapter / 2)).min(15)
    };

    // Prioritize placing 1-2 golden chests at scenic open spots with hidden free turrets
    let mut chest_placed = 0usize;
    let mut hash = (idx as u32).wrapping_mul(2654435761).wrapping_add(1013904223);
    let mut candidates: Vec<(u8, u8)> = Vec::new();
    for r in 0..GRID_ROWS as u8 {
        for c in 0..GRID_COLS as u8 {
            if path.iter().any(|&(pc, pr)| pc == c && pr == r) {
                continue;
            }
            // Keep right-next-to-spawn cell empty for comfortable first tower
            let (sc, sr) = path[0];
            if c.abs_diff(sc) <= 1 && r.abs_diff(sr) <= 1 && c == sc + 1 {
                continue;
            }
            candidates.push((c, r));
        }
    }

    // Score & spread candidates across the map
    let mut used = vec![false; candidates.len()];
    let step = (candidates.len() / target_props.max(1)).max(2);
    let mut cursor = (idx * 3 + 1) % candidates.len().max(1);

    // Always place one iconic golden chest near top-right/mid if available (matches mockup!)
    if let Some(pos) = candidates.iter().position(|&(c, r)| c >= 8 && r <= 2) {
        used[pos] = true;
        let (c, r) = candidates[pos];
        props.push(PropSpawn {
            col: c,
            row: r,
            kind: PropKind::Chest,
            hidden_turret: Some(if available_turrets.len() >= 3 {
                available_turrets[2]
            } else {
                TurretKind::Bottle
            }),
        });
        chest_placed += 1;
    }

    let mut attempts = 0usize;
    while props.len() < target_props && attempts < candidates.len() * 2 {
        attempts += 1;
        hash = hash.wrapping_mul(1664525).wrapping_add(1013904223);
        let pick = (cursor + (hash as usize % 3)) % candidates.len();
        cursor = (cursor + step) % candidates.len();
        if used[pick] {
            continue;
        }
        let (c, r) = candidates[pick];
        // Avoid crowding adjacent obstacles directly over the best inner bend slots
        let neighbor_props = props.iter().filter(|p| p.col.abs_diff(c) + p.row.abs_diff(r) == 1).count();
        if neighbor_props >= 2 && attempts < candidates.len() {
            continue;
        }
        used[pick] = true;
        let kind = if chest_placed < 2 && props.len() == target_props / 2 {
            chest_placed += 1;
            PropKind::Chest
        } else {
            let k = pool[(props.len() + (hash as usize >> 8)) % pool.len()];
            if k == PropKind::Chest {
                chest_placed += 1;
            }
            k
        };
        let hidden_turret = if kind == PropKind::Chest && chest_placed == 2 {
            Some(available_turrets[props.len() % available_turrets.len()])
        } else {
            None
        };
        props.push(PropSpawn {
            col: c,
            row: r,
            kind,
            hidden_turret,
        });
    }

    // Match Level 6 mockup spec closely (680 start gold feels juicy & matches screenshot!)
    let start_gold = if idx == 5 {
        680
    } else {
        480 + (chapter as u32) * 80 + if is_boss_level { 220 } else { (stage as u32 % 4) * 40 }
    };

    let total_waves = if idx == 5 {
        15
    } else {
        (10 + chapter * 2 + (stage / 3) + if is_boss_level { 2 } else { 0 }).min(20) as u32
    };

    let base_monster_hp = 52.0 * (1.0 + chapter as f32 * 0.42 + stage as f32 * 0.085);

    LevelDef {
        index: idx,
        chapter,
        stage_in_chapter: stage,
        theme,
        title: LEVEL_TITLES[stage],
        shape_desc: SHAPE_DESCS[stage],
        path,
        props,
        available_turrets,
        start_gold,
        total_waves,
        is_boss_level,
        base_monster_hp,
    }
}

pub fn wave_composition(def: &LevelDef, wave_num: u32) -> Vec<(MonsterKind, f32)> {
    let w = wave_num.max(1);
    let hp_scale = 1.0 + (w - 1) as f32 * 0.16 + if w == def.total_waves { 0.25 } else { 0.0 };
    let base_hp = def.base_monster_hp * hp_scale;
    let mut out = Vec::new();

    if def.is_boss_level && w == def.total_waves {
        // Boss escort + mighty chapter boss!
        for _ in 0..4 {
            out.push((MonsterKind::BlueFast, base_hp * MonsterKind::BlueFast.hp_mult()));
        }
        out.push((MonsterKind::Boss, base_hp * MonsterKind::Boss.hp_mult()));
        for _ in 0..3 {
            out.push((MonsterKind::Purple, base_hp * MonsterKind::Purple.hp_mult()));
        }
        return out;
    }

    let count = (6 + (w as usize / 2) + def.chapter).min(12);
    for i in 0..count {
        let kind = match (w % 4, i % 4) {
            (_, 3) => MonsterKind::Green,
            (0, 0) => MonsterKind::Purple,
            (2, _) if i % 2 == 0 => MonsterKind::BlueFast,
            (3, 1) => MonsterKind::Purple,
            _ if i % 4 == 2 => MonsterKind::BlueFast,
            _ if i % 4 == 1 && w >= 2 => MonsterKind::Purple,
            _ => MonsterKind::Pink,
        };
        out.push((kind, base_hp * kind.hp_mult()));
    }
    out
}
