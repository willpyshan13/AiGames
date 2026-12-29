//! 《经典坦克大战 · Battle City 1985 / 90版》26×26 半格地图、6 种地形、4 种敌坦与 35 关关卡数据。

pub const GRID_HALF: usize = 26;
pub const GRID_CELLS: usize = GRID_HALF / 2; // 13×13 tank lanes
pub const TILE_PX: f32 = 8.0; // NES virtual half-tile size
pub const TANK_SIZE: f32 = 16.0; // 2×2 half-tiles
pub const WORLD_SIZE: f32 = GRID_HALF as f32 * TILE_PX; // 208.0 × 208.0
pub const TOTAL_STAGES: usize = 35;
pub const STAGE_ENEMIES: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum BcTile {
    Empty = 0,
    Brick = 1,
    Steel = 2,
    Bush = 3,
    Water = 4,
    Ice = 5,
    Eagle = 6,
    EagleDead = 7,
}

impl BcTile {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Brick,
            2 => Self::Steel,
            3 => Self::Bush,
            4 => Self::Water,
            5 => Self::Ice,
            6 => Self::Eagle,
            7 => Self::EagleDead,
            _ => Self::Empty,
        }
    }

    #[inline]
    pub fn to_u8(self) -> u8 {
        self as u8
    }

    #[inline]
    pub fn blocks_tank(self, has_boat: bool) -> bool {
        match self {
            Self::Brick | Self::Steel | Self::Eagle | Self::EagleDead => true,
            Self::Water => !has_boat,
            Self::Empty | Self::Bush | Self::Ice => false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BcEnemyKind {
    Basic,
    Fast,
    Rapid,
    Heavy,
}

impl BcEnemyKind {
    pub const ALL: [BcEnemyKind; 4] = [
        Self::Basic,
        Self::Fast,
        Self::Rapid,
        Self::Heavy,
    ];

    #[inline]
    pub fn index(self) -> usize {
        match self {
            Self::Basic => 0,
            Self::Fast => 1,
            Self::Rapid => 2,
            Self::Heavy => 3,
        }
    }

    #[inline]
    pub fn score(self) -> u32 {
        match self {
            Self::Basic => 100,
            Self::Fast => 200,
            Self::Rapid => 300,
            Self::Heavy => 400,
        }
    }

    #[inline]
    pub fn max_hp(self) -> u8 {
        match self {
            Self::Heavy => 4,
            _ => 1,
        }
    }

    #[inline]
    pub fn speed(self) -> f32 {
        match self {
            Self::Basic => 38.0,
            Self::Fast => 58.0,
            Self::Rapid => 42.0,
            Self::Heavy => 34.0,
        }
    }

    #[inline]
    pub fn bullet_speed(self) -> f32 {
        match self {
            Self::Basic => 96.0,
            Self::Fast => 108.0,
            Self::Rapid => 145.0,
            Self::Heavy => 112.0,
        }
    }

    #[inline]
    pub fn fire_interval(self) -> f32 {
        match self {
            Self::Basic => 1.65,
            Self::Fast => 1.35,
            Self::Rapid => 0.85,
            Self::Heavy => 1.25,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Basic => "普通灰坦",
            Self::Fast => "高速侦察",
            Self::Rapid => "快炮战车",
            Self::Heavy => "重型甲车",
        }
    }
}

#[derive(Clone, Debug)]
pub struct BcStageDef {
    pub stage: usize, // 0..35
    pub tiles: [BcTile; GRID_HALF * GRID_HALF],
    pub enemies: [BcEnemyKind; STAGE_ENEMIES],
}

#[inline]
pub fn tile_idx(c: usize, r: usize) -> usize {
    r * GRID_HALF + c
}

#[inline]
pub fn get_tile(tiles: &[BcTile; GRID_HALF * GRID_HALF], c: usize, r: usize) -> BcTile {
    if c < GRID_HALF && r < GRID_HALF {
        tiles[tile_idx(c, r)]
    } else {
        BcTile::Steel
    }
}

#[inline]
pub fn set_tile(tiles: &mut [BcTile; GRID_HALF * GRID_HALF], c: usize, r: usize, t: BcTile) {
    if c < GRID_HALF && r < GRID_HALF {
        tiles[tile_idx(c, r)] = t;
    }
}

fn fill_rect(
    tiles: &mut [BcTile; GRID_HALF * GRID_HALF],
    c0: usize,
    r0: usize,
    w: usize,
    h: usize,
    t: BcTile,
) {
    for r in r0..(r0 + h).min(GRID_HALF) {
        for c in c0..(c0 + w).min(GRID_HALF) {
            tiles[tile_idx(c, r)] = t;
        }
    }
}

/// Set Eagle HQ and fortress surround (used by stage generation, shovel power-up & editor safety).
pub fn set_hq_wall(tiles: &mut [BcTile; GRID_HALF * GRID_HALF], wall: BcTile) {
    for c in 11..15 {
        set_tile(tiles, c, 23, wall);
    }
    for r in 24..26 {
        set_tile(tiles, 11, r, wall);
        set_tile(tiles, 14, r, wall);
    }
}

/// Guarantee all 3 enemy spawns, player spawn, and Eagle HQ are always valid & unblocked.
pub fn enforce_hq_and_spawns(tiles: &mut [BcTile; GRID_HALF * GRID_HALF]) {
    // Top 3 enemy spawn gates
    fill_rect(tiles, 0, 0, 2, 2, BcTile::Empty);
    fill_rect(tiles, 12, 0, 2, 2, BcTile::Empty);
    fill_rect(tiles, 24, 0, 2, 2, BcTile::Empty);
    // Player spawn gate (bottom-left of Eagle)
    fill_rect(tiles, 8, 24, 2, 2, BcTile::Empty);
    // Eagle HQ 2×2 core
    fill_rect(tiles, 12, 24, 2, 2, BcTile::Eagle);
    // Keep narrow ring right above HQ open or wallable; never overwrite Eagle itself
}

/// Classic Stage 01 faithful to the approved `design_tank_01_title.png` & `design_tank_v2_optA_battle.png`!
fn build_stage_01(tiles: &mut [BcTile; GRID_HALF * GRID_HALF]) {
    for c in [2usize, 6, 18, 22] {
        fill_rect(tiles, c, 2, 2, 7, BcTile::Brick);
    }
    fill_rect(tiles, 10, 2, 2, 5, BcTile::Brick);
    fill_rect(tiles, 14, 2, 2, 5, BcTile::Brick);
    fill_rect(tiles, 12, 6, 2, 2, BcTile::Steel);

    fill_rect(tiles, 0, 12, 6, 2, BcTile::Water);
    fill_rect(tiles, 20, 12, 6, 2, BcTile::Water);
    fill_rect(tiles, 0, 10, 2, 2, BcTile::Steel);
    fill_rect(tiles, 24, 10, 2, 2, BcTile::Steel);
    fill_rect(tiles, 6, 12, 4, 2, BcTile::Ice);
    fill_rect(tiles, 16, 12, 4, 2, BcTile::Ice);

    fill_rect(tiles, 2, 16, 2, 6, BcTile::Brick);
    fill_rect(tiles, 6, 16, 2, 4, BcTile::Brick);
    fill_rect(tiles, 10, 14, 6, 2, BcTile::Brick);
    fill_rect(tiles, 18, 16, 2, 4, BcTile::Brick);
    fill_rect(tiles, 22, 16, 2, 6, BcTile::Brick);
    fill_rect(tiles, 10, 18, 2, 4, BcTile::Brick);
    fill_rect(tiles, 14, 18, 2, 4, BcTile::Brick);

    fill_rect(tiles, 16, 16, 2, 4, BcTile::Bush);
    fill_rect(tiles, 4, 9, 4, 2, BcTile::Bush);
    fill_rect(tiles, 18, 9, 4, 2, BcTile::Bush);

    set_hq_wall(tiles, BcTile::Brick);
}

fn mirror_fill(
    tiles: &mut [BcTile; GRID_HALF * GRID_HALF],
    c0: usize,
    r0: usize,
    w: usize,
    h: usize,
    t: BcTile,
) {
    fill_rect(tiles, c0, r0, w, h, t);
    let mc = GRID_HALF.saturating_sub(c0 + w);
    fill_rect(tiles, mc, r0, w, h, t);
}

fn build_procedural_stage(stage_idx: usize, tiles: &mut [BcTile; GRID_HALF * GRID_HALF]) {
    let mut seed = (stage_idx as u32)
        .wrapping_mul(2654435761)
        .wrapping_add(0x9E37_79B9);
    let mut next_u = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 16
    };

    let archetype = stage_idx % 7;
    match archetype {
        // 1: Fortress pillars with steel gates
        1 => {
            for r in [2usize, 8, 14] {
                mirror_fill(tiles, 2, r, 2, 4, BcTile::Brick);
                mirror_fill(tiles, 6, r + 1, 2, 3, if r == 8 { BcTile::Steel } else { BcTile::Brick });
                mirror_fill(tiles, 10, r, 2, 4, BcTile::Brick);
            }
            mirror_fill(tiles, 0, 12, 4, 2, BcTile::Steel);
            fill_rect(tiles, 12, 6, 2, 4, BcTile::Steel);
            mirror_fill(tiles, 4, 6, 2, 2, BcTile::Bush);
            mirror_fill(tiles, 8, 12, 2, 4, BcTile::Bush);
            fill_rect(tiles, 10, 16, 6, 2, BcTile::Brick);
        }
        // 2: River crossing islands
        2 => {
            mirror_fill(tiles, 0, 10, 8, 2, BcTile::Water);
            fill_rect(tiles, 8, 10, 2, 2, BcTile::Ice);
            fill_rect(tiles, 16, 10, 2, 2, BcTile::Ice);
            fill_rect(tiles, 12, 8, 2, 6, BcTile::Brick);
            mirror_fill(tiles, 2, 2, 2, 6, BcTile::Brick);
            mirror_fill(tiles, 6, 4, 2, 4, BcTile::Bush);
            mirror_fill(tiles, 2, 14, 2, 6, BcTile::Brick);
            mirror_fill(tiles, 6, 16, 4, 2, BcTile::Steel);
            mirror_fill(tiles, 6, 19, 2, 3, BcTile::Brick);
        }
        // 3: Jungle ambush
        3 => {
            mirror_fill(tiles, 2, 2, 4, 4, BcTile::Bush);
            mirror_fill(tiles, 8, 4, 2, 6, BcTile::Brick);
            fill_rect(tiles, 12, 10, 2, 4, BcTile::Steel);
            mirror_fill(tiles, 0, 8, 4, 4, BcTile::Bush);
            mirror_fill(tiles, 4, 12, 6, 2, BcTile::Brick);
            mirror_fill(tiles, 2, 16, 4, 4, BcTile::Bush);
            mirror_fill(tiles, 8, 16, 2, 5, BcTile::Brick);
            mirror_fill(tiles, 4, 6, 2, 2, BcTile::Steel);
        }
        // 4: Ice arena citadel
        4 => {
            fill_rect(tiles, 4, 6, 18, 10, BcTile::Ice);
            mirror_fill(tiles, 6, 6, 2, 4, BcTile::Steel);
            mirror_fill(tiles, 10, 10, 2, 2, BcTile::Brick);
            fill_rect(tiles, 12, 14, 2, 2, BcTile::Steel);
            mirror_fill(tiles, 2, 2, 2, 5, BcTile::Brick);
            mirror_fill(tiles, 0, 16, 4, 2, BcTile::Brick);
            mirror_fill(tiles, 6, 18, 2, 4, BcTile::Brick);
            mirror_fill(tiles, 10, 18, 2, 3, BcTile::Brick);
        }
        // 5: Twin steel corridors
        5 => {
            mirror_fill(tiles, 2, 2, 2, 18, BcTile::Brick);
            mirror_fill(tiles, 6, 2, 2, 6, BcTile::Steel);
            mirror_fill(tiles, 6, 12, 2, 8, BcTile::Brick);
            mirror_fill(tiles, 4, 8, 2, 2, BcTile::Water);
            mirror_fill(tiles, 10, 4, 2, 4, BcTile::Brick);
            fill_rect(tiles, 12, 10, 2, 2, BcTile::Steel);
            mirror_fill(tiles, 8, 14, 4, 2, BcTile::Bush);
            mirror_fill(tiles, 10, 18, 2, 3, BcTile::Brick);
        }
        // 6: Heavy armored bastion
        6 => {
            mirror_fill(tiles, 2, 4, 8, 2, BcTile::Brick);
            mirror_fill(tiles, 4, 6, 2, 4, BcTile::Steel);
            mirror_fill(tiles, 0, 12, 6, 2, BcTile::Water);
            mirror_fill(tiles, 8, 10, 2, 6, BcTile::Brick);
            fill_rect(tiles, 10, 12, 6, 2, BcTile::Steel);
            mirror_fill(tiles, 2, 16, 4, 2, BcTile::Brick);
            mirror_fill(tiles, 4, 18, 2, 4, BcTile::Bush);
            mirror_fill(tiles, 8, 18, 4, 2, BcTile::Brick);
        }
        // 0 (stages 7, 14, 21, 28): Symmetric maze
        _ => {
            for r in [2usize, 6, 10, 14, 18] {
                for c in [2usize, 6, 10] {
                    let pick = next_u() % 10;
                    let t = if pick < 5 {
                        BcTile::Brick
                    } else if pick < 7 {
                        BcTile::Steel
                    } else if pick < 8 {
                        BcTile::Bush
                    } else if pick < 9 && r >= 8 && r <= 14 {
                        BcTile::Water
                    } else {
                        BcTile::Ice
                    };
                    mirror_fill(tiles, c, r, 2, 2, t);
                }
            }
            mirror_fill(tiles, 0, 12, 2, 2, BcTile::Steel);
        }
    }

    // Add light deterministic variety across higher cycles
    let extra = (stage_idx / 7).min(4);
    for i in 0..extra {
        let c = 2 + ((next_u() as usize) % 4) * 2;
        let r = 4 + ((next_u() as usize + i * 3) % 7) * 2;
        let t = match next_u() % 4 {
            0 => BcTile::Brick,
            1 => BcTile::Bush,
            2 => BcTile::Ice,
            _ => BcTile::Steel,
        };
        mirror_fill(tiles, c, r, 2, 2, t);
    }

    set_hq_wall(tiles, BcTile::Brick);
}

fn build_enemies(stage_idx: usize) -> [BcEnemyKind; STAGE_ENEMIES] {
    let mut out = [BcEnemyKind::Basic; STAGE_ENEMIES];
    let (basic, fast, rapid, heavy) = if stage_idx == 0 {
        (6, 5, 5, 4)
    } else if stage_idx < 5 {
        (10 - stage_idx, 4, 3 + stage_idx / 2, 3 + stage_idx / 2)
    } else if stage_idx < 12 {
        (5, 5, 5, 5)
    } else if stage_idx < 22 {
        (3, 6, 5, 6)
    } else {
        (2, 5, 6, 7)
    };
    let mut pool = Vec::with_capacity(STAGE_ENEMIES);
    for _ in 0..basic {
        pool.push(BcEnemyKind::Basic);
    }
    for _ in 0..fast {
        pool.push(BcEnemyKind::Fast);
    }
    for _ in 0..rapid {
        pool.push(BcEnemyKind::Rapid);
    }
    for _ in 0..heavy {
        pool.push(BcEnemyKind::Heavy);
    }
    while pool.len() < STAGE_ENEMIES {
        pool.push(BcEnemyKind::Heavy);
    }
    // Interleave deterministically so waves feel lively from the first second!
    let step = 3usize;
    let mut used = [false; STAGE_ENEMIES];
    let mut cur = stage_idx % STAGE_ENEMIES;
    for slot in out.iter_mut() {
        while used[cur] {
            cur = (cur + 1) % STAGE_ENEMIES;
        }
        used[cur] = true;
        *slot = pool[cur];
        cur = (cur + step) % STAGE_ENEMIES;
    }
    out
}

pub fn build_stage(stage_idx: usize) -> BcStageDef {
    let idx = stage_idx.min(TOTAL_STAGES - 1);
    let mut tiles = [BcTile::Empty; GRID_HALF * GRID_HALF];
    if idx == 0 {
        build_stage_01(&mut tiles);
    } else {
        build_procedural_stage(idx, &mut tiles);
    }
    enforce_hq_and_spawns(&mut tiles);
    BcStageDef {
        stage: idx,
        tiles,
        enemies: build_enemies(idx),
    }
}
