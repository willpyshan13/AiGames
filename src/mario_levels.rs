//! 《超级玛丽》经典 FC 4 大关卡（1-1 ~ 1-4）瓦片地图、移动平台、旋转火棒与配色定义。

pub const MARIO_TILE: f32 = 48.0;
pub const MARIO_ROWS: usize = 15; // 15 * 48 = 720
pub const MARIO_DESIGN_W: f32 = 1568.0;
pub const MARIO_DESIGN_H: f32 = 720.0;
pub const MARIO_TOTAL_STAGES: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarioTheme {
    Overworld,
    Underground,
    Athletic,
    Castle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarioTile {
    Empty,
    Ground,
    Brick,
    BrickMultiCoin,
    QuestionCoin,
    QuestionPower,
    QuestionStar,
    Question1Up,
    Hidden1Up,
    Used,
    HardBlock,
    PipeTL,
    PipeTR,
    PipeBL,
    PipeBR,
    Bridge,
    Lava,
    FlagPole,
    FlagTop,
    Axe,
    CastleWall,
}

impl MarioTile {
    pub fn is_solid(self) -> bool {
        matches!(
            self,
            Self::Ground
                | Self::Brick
                | Self::BrickMultiCoin
                | Self::QuestionCoin
                | Self::QuestionPower
                | Self::QuestionStar
                | Self::Question1Up
                | Self::Used
                | Self::HardBlock
                | Self::PipeTL
                | Self::PipeTR
                | Self::PipeBL
                | Self::PipeBR
                | Self::Bridge
        )
    }

    pub fn is_question(self) -> bool {
        matches!(
            self,
            Self::QuestionCoin | Self::QuestionPower | Self::QuestionStar | Self::Question1Up
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarioEnemyKind {
    Goomba,
    GreenKoopa,
    RedKoopa,
    PiranhaPlant,
    Podoboo,
    Bowser,
}

#[derive(Clone, Copy, Debug)]
pub struct MarioEnemySpawn {
    pub kind: MarioEnemyKind,
    pub col: usize,
    pub row: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct MarioMovingPlatDef {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub dx: f32,
    pub dy: f32,
    pub speed: f32,
    pub phase: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct MarioFirebarDef {
    pub col: usize,
    pub row: usize,
    pub count: usize,
    pub speed: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct MarioPalette {
    pub sky_top: [u8; 3],
    pub sky_bot: [u8; 3],
    pub hill: [u8; 3],
    pub brick: [u8; 3],
    pub ground: [u8; 3],
    pub accent: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct MarioStageDef {
    pub index: usize,
    pub code: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub theme: MarioTheme,
    pub cols: usize,
    pub tiles: Vec<MarioTile>,
    pub spawn_col: f32,
    pub spawn_row: f32,
    pub checkpoint_col: usize,
    pub warp_pipe: Option<(usize, usize, usize, usize)>,
    pub flag_col: Option<usize>,
    pub axe_col: Option<usize>,
    pub bridge_cols: Option<(usize, usize)>,
    pub enemies: Vec<MarioEnemySpawn>,
    pub moving_plats: Vec<MarioMovingPlatDef>,
    pub firebars: Vec<MarioFirebarDef>,
    pub palette: MarioPalette,
}

impl MarioStageDef {
    #[inline]
    pub fn tile_at(&self, col: i32, row: i32) -> MarioTile {
        if col < 0 || row < 0 || col >= self.cols as i32 || row >= MARIO_ROWS as i32 {
            return MarioTile::Empty;
        }
        self.tiles[row as usize * self.cols + col as usize]
    }
}

struct Grid {
    cols: usize,
    tiles: Vec<MarioTile>,
}

impl Grid {
    fn new(cols: usize) -> Self {
        Self {
            cols,
            tiles: vec![MarioTile::Empty; cols * MARIO_ROWS],
        }
    }

    fn set(&mut self, col: usize, row: usize, t: MarioTile) {
        if col < self.cols && row < MARIO_ROWS {
            self.tiles[row * self.cols + col] = t;
        }
    }

    fn fill(&mut self, c0: usize, c1: usize, r0: usize, r1: usize, t: MarioTile) {
        for r in r0..=r1 {
            for c in c0..=c1 {
                self.set(c, r, t);
            }
        }
    }

    fn pipe(&mut self, left_col: usize, top_row: usize, bottom_row: usize) {
        self.set(left_col, top_row, MarioTile::PipeTL);
        self.set(left_col + 1, top_row, MarioTile::PipeTR);
        for r in (top_row + 1)..=bottom_row {
            self.set(left_col, r, MarioTile::PipeBL);
            self.set(left_col + 1, r, MarioTile::PipeBR);
        }
    }

    fn stairs(&mut self, start_col: usize, base_row: usize, height: usize, ascending: bool) {
        for step in 0..height {
            let c = start_col + step;
            let h = if ascending { step + 1 } else { height - step };
            for dy in 0..h {
                self.set(c, base_row - dy, MarioTile::HardBlock);
            }
        }
    }

    fn flag_and_castle(&mut self, flag_col: usize) {
        self.set(flag_col, 12, MarioTile::HardBlock);
        for r in 4..=11 {
            self.set(flag_col, r, MarioTile::FlagPole);
        }
        self.set(flag_col, 3, MarioTile::FlagTop);
        // Goal brick castle backdrop
        self.fill(flag_col + 5, flag_col + 9, 9, 12, MarioTile::CastleWall);
        self.fill(flag_col + 6, flag_col + 8, 7, 8, MarioTile::CastleWall);
    }
}

pub fn stage_def(index: usize) -> MarioStageDef {
    match index.min(MARIO_TOTAL_STAGES - 1) {
        0 => build_stage_1_1(),
        1 => build_stage_1_2(),
        2 => build_stage_1_3(),
        _ => build_stage_1_4(),
    }
}

fn build_stage_1_1() -> MarioStageDef {
    let cols = 138;
    let mut g = Grid::new(cols);
    g.fill(0, cols - 1, 13, 14, MarioTile::Ground);
    // Two classic jumpable pits
    g.fill(46, 48, 13, 14, MarioTile::Empty);
    g.fill(78, 80, 13, 14, MarioTile::Empty);

    // Classic opening ? block cluster
    g.set(10, 9, MarioTile::QuestionCoin);
    g.set(13, 9, MarioTile::Brick);
    g.set(14, 9, MarioTile::QuestionPower);
    g.set(15, 9, MarioTile::Brick);
    g.set(16, 9, MarioTile::QuestionCoin);
    g.set(17, 9, MarioTile::Brick);
    g.set(15, 5, MarioTile::QuestionCoin);

    // 4 ascending green pipes
    g.pipe(21, 11, 12);
    g.pipe(29, 10, 12);
    g.set(32, 9, MarioTile::Hidden1Up);
    g.pipe(37, 9, 12);
    g.pipe(52, 9, 12);

    // Mid-stage rewards & bricks
    g.set(56, 5, MarioTile::Question1Up);
    g.fill(57, 61, 9, 9, MarioTile::Brick);
    g.set(59, 9, MarioTile::QuestionCoin);
    g.fill(62, 66, 5, 5, MarioTile::Brick);
    g.set(64, 9, MarioTile::QuestionStar);

    g.set(70, 9, MarioTile::Brick);
    g.set(71, 9, MarioTile::QuestionCoin);
    g.set(72, 9, MarioTile::BrickMultiCoin);

    g.set(85, 9, MarioTile::Brick);
    g.set(86, 9, MarioTile::QuestionPower);
    g.set(87, 9, MarioTile::Brick);
    g.set(88, 9, MarioTile::QuestionCoin);
    g.set(89, 9, MarioTile::Brick);

    g.pipe(95, 10, 12);
    g.fill(101, 104, 9, 9, MarioTile::Brick);
    g.set(102, 9, MarioTile::QuestionCoin);

    // Classic pyramid stairs + Flagpole
    g.stairs(112, 12, 8, true);
    g.flag_and_castle(125);

    let enemies = vec![
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 15, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 26, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::PiranhaPlant, col: 30, row: 10 },
        MarioEnemySpawn { kind: MarioEnemyKind::GreenKoopa, col: 34, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::PiranhaPlant, col: 38, row: 9 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 42, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 44, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::PiranhaPlant, col: 53, row: 9 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 60, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::GreenKoopa, col: 66, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 73, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 75, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::RedKoopa, col: 88, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 103, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 106, row: 12 },
    ];

    MarioStageDef {
        index: 0,
        code: "1-1",
        name: "晴空草原",
        subtitle: "问号砖·绿水管·旗杆",
        theme: MarioTheme::Overworld,
        cols,
        tiles: g.tiles,
        spawn_col: 3.0,
        spawn_row: 12.0,
        checkpoint_col: 68,
        warp_pipe: Some((52, 9, 95, 10)),
        flag_col: Some(125),
        axe_col: None,
        bridge_cols: None,
        enemies,
        moving_plats: vec![],
        firebars: vec![],
        palette: MarioPalette {
            sky_top: [72, 148, 238],
            sky_bot: [148, 206, 252],
            hill: [46, 152, 68],
            brick: [198, 92, 42],
            ground: [188, 94, 48],
            accent: [252, 206, 62],
        },
    }
}

fn build_stage_1_2() -> MarioStageDef {
    let cols = 132;
    let mut g = Grid::new(cols);
    g.fill(0, cols - 1, 13, 14, MarioTile::Ground);
    // Cavern stone ceiling
    g.fill(6, 106, 1, 1, MarioTile::Brick);
    g.fill(0, 1, 0, 12, MarioTile::Brick);

    // Pits with vertical moving lifts
    g.fill(44, 48, 13, 14, MarioTile::Empty);
    g.fill(78, 83, 13, 14, MarioTile::Empty);

    // Opening ? row
    g.set(10, 9, MarioTile::QuestionPower);
    g.set(11, 9, MarioTile::QuestionCoin);
    g.set(12, 9, MarioTile::QuestionCoin);
    g.set(13, 9, MarioTile::QuestionCoin);
    g.set(14, 9, MarioTile::QuestionCoin);

    // Brick alcove
    g.fill(20, 26, 9, 9, MarioTile::Brick);
    g.fill(22, 24, 6, 6, MarioTile::Brick);
    g.set(23, 9, MarioTile::QuestionStar);

    g.pipe(31, 10, 12);
    g.pipe(37, 9, 12);
    g.set(44, 8, MarioTile::Hidden1Up);

    g.fill(53, 59, 8, 8, MarioTile::Brick);
    g.set(56, 8, MarioTile::QuestionPower);
    g.set(58, 8, MarioTile::BrickMultiCoin);
    g.fill(62, 67, 10, 10, MarioTile::HardBlock);
    g.set(64, 6, MarioTile::Question1Up);
    g.pipe(70, 10, 12);

    g.fill(88, 95, 9, 9, MarioTile::Brick);
    g.set(90, 9, MarioTile::QuestionCoin);
    g.set(92, 9, MarioTile::QuestionCoin);
    g.set(94, 9, MarioTile::QuestionPower);

    g.stairs(107, 12, 7, true);
    g.flag_and_castle(119);

    let enemies = vec![
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 16, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 18, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::RedKoopa, col: 25, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::PiranhaPlant, col: 32, row: 10 },
        MarioEnemySpawn { kind: MarioEnemyKind::PiranhaPlant, col: 38, row: 9 },
        MarioEnemySpawn { kind: MarioEnemyKind::GreenKoopa, col: 55, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 58, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::RedKoopa, col: 64, row: 9 },
        MarioEnemySpawn { kind: MarioEnemyKind::PiranhaPlant, col: 71, row: 10 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 90, row: 12 },
        MarioEnemySpawn { kind: MarioEnemyKind::GreenKoopa, col: 96, row: 12 },
    ];

    let moving_plats = vec![
        MarioMovingPlatDef {
            x: 45.5 * MARIO_TILE,
            y: 10.5 * MARIO_TILE,
            w: 132.0,
            dx: 0.0,
            dy: 120.0,
            speed: 1.8,
            phase: 0.0,
        },
        MarioMovingPlatDef {
            x: 80.0 * MARIO_TILE,
            y: 9.5 * MARIO_TILE,
            w: 138.0,
            dx: 0.0,
            dy: 130.0,
            speed: 2.1,
            phase: 1.4,
        },
    ];

    MarioStageDef {
        index: 1,
        code: "1-2",
        name: "地下洞穴",
        subtitle: "暗蓝砖壁·升降台·无敌星",
        theme: MarioTheme::Underground,
        cols,
        tiles: g.tiles,
        spawn_col: 3.0,
        spawn_row: 12.0,
        checkpoint_col: 65,
        warp_pipe: Some((70, 10, 98, 12)),
        flag_col: Some(119),
        axe_col: None,
        bridge_cols: None,
        enemies,
        moving_plats,
        firebars: vec![],
        palette: MarioPalette {
            sky_top: [10, 14, 24],
            sky_bot: [20, 28, 44],
            hill: [26, 48, 72],
            brick: [56, 114, 168],
            ground: [48, 108, 146],
            accent: [98, 224, 252],
        },
    }
}

fn build_stage_1_3() -> MarioStageDef {
    let cols = 128;
    let mut g = Grid::new(cols);
    // Starting and ending ground islands with sky chasms in between!
    g.fill(0, 16, 13, 14, MarioTile::Ground);
    g.fill(104, cols - 1, 13, 14, MarioTile::Ground);

    // Elevated tree-top / cloud islands
    g.fill(19, 28, 11, 11, MarioTile::HardBlock);
    g.set(23, 7, MarioTile::QuestionPower);
    g.fill(32, 41, 9, 9, MarioTile::HardBlock);
    g.set(35, 5, MarioTile::QuestionCoin);
    g.set(37, 5, MarioTile::QuestionCoin);

    g.fill(46, 53, 10, 10, MarioTile::HardBlock);
    g.set(49, 6, MarioTile::QuestionStar);

    g.fill(61, 70, 8, 8, MarioTile::HardBlock);
    g.set(64, 4, MarioTile::Question1Up);
    g.set(67, 4, MarioTile::QuestionCoin);

    g.fill(78, 86, 10, 10, MarioTile::HardBlock);
    g.set(81, 6, MarioTile::QuestionPower);
    g.set(83, 6, MarioTile::BrickMultiCoin);

    g.fill(92, 99, 11, 11, MarioTile::HardBlock);

    g.stairs(106, 12, 6, true);
    g.flag_and_castle(116);

    let enemies = vec![
        MarioEnemySpawn { kind: MarioEnemyKind::RedKoopa, col: 24, row: 10 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 36, row: 8 },
        MarioEnemySpawn { kind: MarioEnemyKind::RedKoopa, col: 49, row: 9 },
        MarioEnemySpawn { kind: MarioEnemyKind::RedKoopa, col: 65, row: 7 },
        MarioEnemySpawn { kind: MarioEnemyKind::Goomba, col: 82, row: 9 },
        MarioEnemySpawn { kind: MarioEnemyKind::GreenKoopa, col: 95, row: 10 },
    ];

    let moving_plats = vec![
        MarioMovingPlatDef {
            x: 42.5 * MARIO_TILE,
            y: 10.5 * MARIO_TILE,
            w: 132.0,
            dx: 48.0,
            dy: 0.0,
            speed: 1.9,
            phase: 0.0,
        },
        MarioMovingPlatDef {
            x: 56.5 * MARIO_TILE,
            y: 9.0 * MARIO_TILE,
            w: 132.0,
            dx: 0.0,
            dy: 92.0,
            speed: 2.0,
            phase: 0.8,
        },
        MarioMovingPlatDef {
            x: 73.5 * MARIO_TILE,
            y: 9.5 * MARIO_TILE,
            w: 132.0,
            dx: 56.0,
            dy: 0.0,
            speed: 2.1,
            phase: 1.9,
        },
        MarioMovingPlatDef {
            x: 101.0 * MARIO_TILE,
            y: 11.0 * MARIO_TILE,
            w: 128.0,
            dx: 0.0,
            dy: 78.0,
            speed: 2.2,
            phase: 0.4,
        },
    ];

    MarioStageDef {
        index: 2,
        code: "1-3",
        name: "云端跳台",
        subtitle: "悬空断崖·移动平台·红龟",
        theme: MarioTheme::Athletic,
        cols,
        tiles: g.tiles,
        spawn_col: 3.0,
        spawn_row: 12.0,
        checkpoint_col: 61,
        warp_pipe: None,
        flag_col: Some(116),
        axe_col: None,
        bridge_cols: None,
        enemies,
        moving_plats,
        firebars: vec![],
        palette: MarioPalette {
            sky_top: [62, 134, 232],
            sky_bot: [182, 224, 255],
            hill: [68, 174, 96],
            brick: [212, 128, 52],
            ground: [192, 108, 48],
            accent: [255, 228, 88],
        },
    }
}

fn build_stage_1_4() -> MarioStageDef {
    let cols = 124;
    let mut g = Grid::new(cols);
    // Stone fortress ceiling & floor
    g.fill(0, cols - 1, 1, 1, MarioTile::HardBlock);
    g.fill(0, cols - 1, 12, 14, MarioTile::HardBlock);
    g.fill(0, 1, 0, 14, MarioTile::HardBlock);

    // Lava pits with leaping Podoboos
    g.fill(18, 22, 12, 12, MarioTile::Empty);
    g.fill(18, 22, 13, 14, MarioTile::Lava);

    g.fill(44, 48, 12, 12, MarioTile::Empty);
    g.fill(44, 48, 13, 14, MarioTile::Lava);

    g.fill(70, 74, 12, 12, MarioTile::Empty);
    g.fill(70, 74, 13, 14, MarioTile::Lava);

    // Stepping stones & Firebar hubs
    g.set(30, 8, MarioTile::QuestionPower);
    g.set(34, 9, MarioTile::HardBlock);
    g.set(57, 9, MarioTile::HardBlock);
    g.set(62, 8, MarioTile::QuestionPower);
    g.set(82, 9, MarioTile::HardBlock);

    // Low ceiling corridor
    g.fill(76, 86, 2, 4, MarioTile::HardBlock);

    // Iconic Bowser Bridge over Lava + Golden Axe + Goal Chamber!
    g.fill(92, 106, 11, 12, MarioTile::Empty);
    g.fill(92, 106, 13, 14, MarioTile::Lava);
    g.fill(92, 106, 10, 10, MarioTile::Bridge);
    // Goal wall & Axe pedestal
    g.fill(107, cols - 1, 10, 14, MarioTile::HardBlock);
    g.set(108, 9, MarioTile::Axe);
    g.fill(116, 120, 6, 9, MarioTile::CastleWall);

    let enemies = vec![
        MarioEnemySpawn { kind: MarioEnemyKind::Podoboo, col: 20, row: 13 },
        MarioEnemySpawn { kind: MarioEnemyKind::Podoboo, col: 46, row: 13 },
        MarioEnemySpawn { kind: MarioEnemyKind::Podoboo, col: 72, row: 13 },
        MarioEnemySpawn { kind: MarioEnemyKind::Bowser, col: 101, row: 9 },
    ];

    let firebars = vec![
        MarioFirebarDef { col: 34, row: 9, count: 5, speed: 2.2 },
        MarioFirebarDef { col: 57, row: 9, count: 5, speed: -2.4 },
        MarioFirebarDef { col: 82, row: 9, count: 5, speed: 2.5 },
    ];

    MarioStageDef {
        index: 3,
        code: "1-4",
        name: "熔岩城堡",
        subtitle: "旋转火棒·库巴断桥·金斧",
        theme: MarioTheme::Castle,
        cols,
        tiles: g.tiles,
        spawn_col: 3.0,
        spawn_row: 11.0,
        checkpoint_col: 58,
        warp_pipe: None,
        flag_col: None,
        axe_col: Some(108),
        bridge_cols: Some((92, 106)),
        enemies,
        moving_plats: vec![],
        firebars,
        palette: MarioPalette {
            sky_top: [26, 12, 14],
            sky_bot: [68, 22, 18],
            hill: [52, 34, 34],
            brick: [128, 122, 126],
            ground: [112, 106, 110],
            accent: [255, 112, 36],
        },
    }
}
