use bevy::prelude::Vec2;

pub const BNB_MAX_LEVELS: u8 = 12;
pub const BNB_TRAP_DURATION: f32 = 4.0;
pub const BNB_BOMB_FUSE: f32 = 2.35;
pub const BNB_BLAST_LIFE: f32 = 0.48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BnbScreen {
    Lobby,
    Playing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BnbPlayMode {
    Campaign,
    FreeForAll,
    Team2v2,
}

impl BnbPlayMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Campaign => "经典闯关",
            Self::FreeForAll => "1v3 乱斗",
            Self::Team2v2 => "2v2 组队",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BnbTheme {
    Village,
    Pirate,
    Ice,
    Candy,
}

impl BnbTheme {
    pub const ALL: [Self; 4] = [Self::Village, Self::Pirate, Self::Ice, Self::Candy];

    pub fn name(self) -> &'static str {
        match self {
            Self::Village => "经典小区",
            Self::Pirate => "海盗船",
            Self::Ice => "极地冰川",
            Self::Candy => "糖果工坊",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Village => "阳光洋房",
            Self::Pirate => "船长Boss",
            Self::Ice => "冰面滑行",
            Self::Candy => "加速传送",
        }
    }

    pub fn dims(self) -> (usize, usize) {
        match self {
            Self::Pirate => (11, 8),
            _ => (13, 9),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BnbChar {
    Bazzi,
    Dao,
    Dizni,
    Ethi,
    PirateBoss,
}

impl BnbChar {
    pub const PLAYABLE: [Self; 4] = [Self::Bazzi, Self::Dao, Self::Dizni, Self::Ethi];

    pub fn name(self) -> &'static str {
        match self {
            Self::Bazzi => "宝宝",
            Self::Dao => "皮蛋",
            Self::Dizni => "黑妞",
            Self::Ethi => "葱头",
            Self::PirateBoss => "海盗船长",
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::Bazzi => "瞌睡 · 送1针",
            Self::Dao => "高速 · 踢泡",
            Self::Dizni => "3泡 · 送飞镖",
            Self::Ethi => "强水柱 · 护盾",
            Self::PirateBoss => "船长首领",
        }
    }

    /// (bubble_stat 1..=5, power_stat 1..=5, speed_stat 1..=5)
    pub fn stats(self) -> (u8, u8, u8) {
        match self {
            Self::Bazzi => (3, 3, 3),
            Self::Dao => (2, 3, 5),
            Self::Dizni => (4, 3, 3),
            Self::Ethi => (2, 5, 3),
            Self::PirateBoss => (5, 4, 3),
        }
    }

    fn spawn_stats(self) -> (usize, i8, f32, u8, u8, u8, bool) {
        // (max_bombs, range, speed, needles, darts, shields, kick)
        match self {
            Self::Bazzi => (2, 2, 3.25, 2, 1, 1, false),
            Self::Dao => (2, 2, 3.95, 1, 1, 0, true),
            Self::Dizni => (3, 2, 3.25, 1, 2, 0, false),
            Self::Ethi => (2, 3, 3.20, 1, 1, 2, false),
            Self::PirateBoss => (4, 3, 2.35, 0, 0, 0, false),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BnbTile {
    Floor,
    Solid(u8),
    Crate(u8),
    Bush,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BnbItemKind {
    Bubble,
    Potion,
    PotionGold,
    Skate,
    Kick,
    Needle,
    Dart,
    Shield,
    Ufo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BnbBlastPiece {
    Center,
    MidH,
    MidV,
    TipL,
    TipR,
    TipU,
    TipD,
}

#[derive(Clone, Debug)]
pub struct BnbItem {
    pub c: usize,
    pub r: usize,
    pub kind: BnbItemKind,
    pub label: Option<&'static str>,
}

#[derive(Clone, Debug)]
pub struct BnbActor {
    pub id: u8,
    pub character: BnbChar,
    pub team: u8,
    pub is_player: bool,
    pub is_boss: bool,
    pub pos: Vec2,
    pub facing: (i8, i8),
    pub speed: f32,
    pub max_bombs: usize,
    pub range: i8,
    pub needles: u8,
    pub darts: u8,
    pub shields: u8,
    pub kick: bool,
    pub ufo_timer: f32,
    pub shield_timer: f32,
    pub trapped_timer: f32,
    pub hp: u8,
    pub max_hp: u8,
    pub alive: bool,
    pub ai_timer: f32,
    pub ai_dir: (i8, i8),
    pub hurt_flash: f32,
    pub status_tag: Option<(&'static str, u8)>, // (text, color_kind: 0 blue, 1 red, 2 green)
}

#[derive(Clone, Debug)]
pub struct BnbBomb {
    pub c: usize,
    pub r: usize,
    pub pos: Vec2,
    pub vel: Vec2,
    pub fuse: f32,
    pub max_fuse: f32,
    pub drop_age: f32,
    pub range: i8,
    pub owner_id: u8,
    pub owner_team: u8,
    pub pass_ids: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct BnbBlastCell {
    pub c: usize,
    pub r: usize,
    pub piece: BnbBlastPiece,
    pub life: f32,
    pub max_life: f32,
    pub owner_team: u8,
}

#[derive(Clone, Debug)]
pub struct BnbDart {
    pub pos: Vec2,
    pub vel: Vec2,
    pub owner_team: u8,
}

#[derive(Clone, Debug)]
pub struct BnbPopup {
    pub pos: Vec2,
    pub text: String,
    pub life: f32,
    pub color_kind: u8,
}

#[derive(Clone, Debug)]
pub struct BnbGame {
    pub screen: BnbScreen,
    pub mode: BnbPlayMode,
    pub theme: BnbTheme,
    pub selected_char: BnbChar,
    pub level: u8,
    pub cleared_levels: u8,
    pub cols: usize,
    pub rows: usize,
    pub grid: Vec<Vec<BnbTile>>,
    pub actors: Vec<BnbActor>,
    pub bombs: Vec<BnbBomb>,
    pub blasts: Vec<BnbBlastCell>,
    pub items: Vec<BnbItem>,
    pub darts: Vec<BnbDart>,
    pub popups: Vec<BnbPopup>,
    pub score: u32,
    pub lives: u8,
    pub time_left: f32,
    pub paused: bool,
    pub won: bool,
    pub failed: bool,
    pub clock: f32,
    pub rng_state: u64,
    pub feedback: String,
    pub boss_attack_timer: f32,
    pub preview_frozen: bool,
    pub show_bush_hint: bool,
}

impl Default for BnbGame {
    fn default() -> Self {
        Self::new()
    }
}

impl BnbGame {
    pub fn new() -> Self {
        let mut g = Self {
            screen: BnbScreen::Lobby,
            mode: BnbPlayMode::Campaign,
            theme: BnbTheme::Village,
            selected_char: BnbChar::Bazzi,
            level: 1,
            cleared_levels: 4,
            cols: 13,
            rows: 9,
            grid: vec![],
            actors: vec![],
            bombs: vec![],
            blasts: vec![],
            items: vec![],
            darts: vec![],
            popups: vec![],
            score: 0,
            lives: 3,
            time_left: 180.0,
            paused: false,
            won: false,
            failed: false,
            clock: 0.0,
            rng_state: 0x5A3C_91F7_D4B2_1234,
            feedback: "选择角色与地图，点击「开始对战」！".into(),
            boss_attack_timer: 2.6,
            preview_frozen: false,
            show_bush_hint: false,
        };
        g.setup_match_internal();
        g.screen = BnbScreen::Lobby;
        g
    }

    fn next_rand(&mut self) -> u32 {
        // Simple deterministic xorshift64 so zero extra deps needed
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng_state = x;
        (x >> 16) as u32
    }

    fn rand_f32(&mut self) -> f32 {
        (self.next_rand() % 10_000) as f32 / 10_000.0
    }

    pub fn open_lobby(&mut self) {
        self.screen = BnbScreen::Lobby;
        self.paused = false;
        self.preview_frozen = false;
    }

    pub fn select_mode(&mut self, mode: BnbPlayMode) {
        self.mode = mode;
    }

    pub fn select_char(&mut self, ch: BnbChar) {
        if matches!(ch, BnbChar::PirateBoss) {
            return;
        }
        self.selected_char = ch;
    }

    pub fn select_theme(&mut self, theme: BnbTheme) {
        self.theme = theme;
        if self.mode == BnbPlayMode::Campaign {
            self.level = match theme {
                BnbTheme::Village => 1,
                BnbTheme::Pirate => 6,
                BnbTheme::Ice => 4,
                BnbTheme::Candy => 8,
            };
        }
    }

    pub fn start_match(&mut self) {
        self.preview_frozen = false;
        self.screen = BnbScreen::Playing;
        self.setup_match_internal();
    }

    pub fn restart(&mut self) {
        self.preview_frozen = false;
        self.screen = BnbScreen::Playing;
        self.setup_match_internal();
    }

    pub fn next_level(&mut self) {
        if self.level < BNB_MAX_LEVELS {
            self.level += 1;
        } else {
            self.level = 1;
        }
        self.theme = match self.level {
            1..=3 => BnbTheme::Village,
            4..=5 => BnbTheme::Ice,
            6 => BnbTheme::Pirate,
            7..=9 => BnbTheme::Candy,
            10..=11 => BnbTheme::Ice,
            _ => BnbTheme::Pirate,
        };
        self.start_match();
    }

    pub fn is_boss_stage(&self) -> bool {
        self.theme == BnbTheme::Pirate
            && (self.mode != BnbPlayMode::Campaign || self.level == 6 || self.level == 12)
    }

    pub fn player(&self) -> Option<&BnbActor> {
        self.actors.iter().find(|a| a.is_player)
    }

    pub fn player_mut(&mut self) -> Option<&mut BnbActor> {
        self.actors.iter_mut().find(|a| a.is_player)
    }

    pub fn boss_hp_frac(&self) -> Option<f32> {
        self.actors
            .iter()
            .find(|a| a.is_boss && a.alive)
            .map(|b| (b.hp as f32 / b.max_hp.max(1) as f32).clamp(0.0, 1.0))
    }

    pub fn tile_at(&self, c: i32, r: i32) -> BnbTile {
        if c < 0 || r < 0 || c as usize >= self.cols || r as usize >= self.rows {
            return BnbTile::Solid(0);
        }
        self.grid[r as usize][c as usize]
    }

    fn setup_match_internal(&mut self) {
        let (cols, rows) = self.theme.dims();
        self.cols = cols;
        self.rows = rows;
        self.bombs.clear();
        self.blasts.clear();
        self.items.clear();
        self.darts.clear();
        self.popups.clear();
        self.actors.clear();
        self.score = 0;
        self.lives = 3;
        self.time_left = 180.0;
        self.paused = false;
        self.won = false;
        self.failed = false;
        self.boss_attack_timer = 2.6;
        self.show_bush_hint = false;

        let mut grid = vec![vec![BnbTile::Floor; cols]; rows];
        self.rng_state = 0x9E37_79B9_7F4A_7C15
            ^ (self.level as u64).wrapping_mul(131)
            ^ (self.theme as u64).wrapping_mul(997);

        let boss_stage = self.is_boss_stage();
        if boss_stage {
            // Pirate Ship symmetric deck (11x8)
            for &(c, r) in &[(1, 1), (9, 1), (1, 6), (9, 6), (2, 4), (8, 4)] {
                if c < cols && r < rows {
                    grid[r][c] = BnbTile::Solid(0);
                }
            }
            for &(c, r) in &[(2, 1), (8, 1), (3, 6), (7, 6), (4, 1), (6, 1)] {
                if c < cols && r < rows {
                    grid[r][c] = BnbTile::Crate(0);
                }
            }
            self.items.push(BnbItem {
                c: 1,
                r: 3,
                kind: BnbItemKind::Ufo,
                label: Some("飞碟坐骑"),
            });
            self.items.push(BnbItem {
                c: 9,
                r: 3,
                kind: BnbItemKind::PotionGold,
                label: None,
            });
        } else {
            // Classic BnB Arena (13x9) with solid houses/blocks & destructible crates
            for r in 0..rows {
                for c in 0..cols {
                    if r % 2 == 1 && c % 2 == 1 {
                        let variant = ((r + c) / 2) as u8 % 3;
                        grid[r][c] = BnbTile::Solid(variant);
                    }
                }
            }
            for r in 0..rows {
                for c in 0..cols {
                    if !matches!(grid[r][c], BnbTile::Floor) {
                        continue;
                    }
                    let spawn_clear = (c <= 2 && r <= 2)
                        || (c >= cols - 3 && r <= 2)
                        || (c <= 2 && r >= rows - 3)
                        || (c >= cols - 3 && r >= rows - 3);
                    if spawn_clear {
                        continue;
                    }
                    if (c == 0 || c == cols - 1) && r == rows / 2 {
                        grid[r][c] = BnbTile::Bush;
                        continue;
                    }
                    if self.theme == BnbTheme::Village
                        && (c == 1 || c == cols - 2)
                        && r == rows / 2
                    {
                        grid[r][c] = BnbTile::Bush;
                        continue;
                    }
                    if self.rand_f32() < 0.56 {
                        grid[r][c] = BnbTile::Crate(((c + r) % 2) as u8);
                    }
                }
            }
        }
        self.grid = grid;

        let make_actor = |id: u8,
                          ch: BnbChar,
                          team: u8,
                          is_player: bool,
                          is_boss: bool,
                          c: usize,
                          r: usize|
         -> BnbActor {
            let (mb, rng, spd, n, d, sh, kick) = ch.spawn_stats();
            let ai_spd = if is_player {
                spd
            } else if is_boss {
                2.25
            } else {
                (spd * 0.72).max(2.15)
            };
            let max_hp = if is_boss {
                if self.level >= 12 { 8 } else { 6 }
            } else {
                1
            };
            BnbActor {
                id,
                character: ch,
                team,
                is_player,
                is_boss,
                pos: Vec2::new(c as f32 + 0.5, r as f32 + 0.5),
                facing: (0, 1),
                speed: ai_spd,
                max_bombs: mb,
                range: rng,
                needles: n,
                darts: d,
                shields: sh,
                kick,
                ufo_timer: 0.0,
                shield_timer: if is_player { 1.4 } else { 0.0 },
                trapped_timer: 0.0,
                hp: max_hp,
                max_hp,
                alive: true,
                ai_timer: 0.35 + (id as f32) * 0.14,
                ai_dir: (0, 0),
                hurt_flash: 0.0,
                status_tag: if is_player { Some(("你", 0)) } else { None },
            }
        };

        let others: Vec<BnbChar> = BnbChar::PLAYABLE
            .into_iter()
            .filter(|c| *c != self.selected_char)
            .collect();

        if boss_stage {
            self.actors
                .push(make_actor(0, self.selected_char, 0, true, false, 1, rows - 2));
            self.actors
                .push(make_actor(1, BnbChar::PirateBoss, 1, false, true, cols / 2, 2));
            if self.mode == BnbPlayMode::Team2v2 {
                self.actors
                    .push(make_actor(2, others[0], 0, false, false, cols - 2, rows - 2));
            }
            self.feedback = "海盗船长来了！用十字水浪连环攻击船长，困泡后可按「针」自救！".into();
        } else {
            self.actors
                .push(make_actor(0, self.selected_char, 0, true, false, 0, 0));
            match self.mode {
                BnbPlayMode::Campaign => {
                    let count = (2 + (self.level as usize / 4)).min(3);
                    let spots = [(cols - 1, 0), (cols - 1, rows - 1), (0, rows - 1)];
                    for i in 0..count {
                        let (sc, sr) = spots[i];
                        self.actors
                            .push(make_actor((i + 1) as u8, others[i % others.len()], 1, false, false, sc, sr));
                    }
                    self.feedback = "放泡 → 困泡 4 秒 → 踩破 KO！炸开木箱收集强力道具！".into();
                }
                BnbPlayMode::FreeForAll => {
                    let spots = [(cols - 1, 0), (cols - 1, rows - 1), (0, rows - 1)];
                    for i in 0..3 {
                        let (sc, sr) = spots[i];
                        self.actors.push(make_actor(
                            (i + 1) as u8,
                            others[i],
                            (i + 1) as u8,
                            false,
                            false,
                            sc,
                            sr,
                        ));
                    }
                    self.feedback = "1v3 乱斗模式！灵活踢泡与用飞镖消灭所有对手！".into();
                }
                BnbPlayMode::Team2v2 => {
                    self.actors
                        .push(make_actor(1, others[0], 0, false, false, 0, rows - 1));
                    self.actors
                        .push(make_actor(2, others[1], 1, false, false, cols - 1, 0));
                    self.actors
                        .push(make_actor(3, others[2], 1, false, false, cols - 1, rows - 1));
                    self.feedback = "2v2 组队模式！碰触困泡中的队友即可立即解救！".into();
                }
            }
        }
    }

    /// Populate exact showcase states matching the approved v2/v4 mockups for live QA screenshots.
    pub fn prepare_preview_scene(&mut self, scene: &str) {
        self.preview_frozen = true;
        match scene {
            "select" => {
                self.mode = BnbPlayMode::Campaign;
                self.theme = BnbTheme::Village;
                self.selected_char = BnbChar::Bazzi;
                self.cleared_levels = 4;
                self.screen = BnbScreen::Lobby;
            }
            "pirate" => {
                self.mode = BnbPlayMode::Campaign;
                self.theme = BnbTheme::Pirate;
                self.selected_char = BnbChar::Bazzi;
                self.level = 6;
                self.screen = BnbScreen::Playing;
                self.setup_match_internal();
                self.lives = 2;
                self.grid = vec![vec![BnbTile::Floor; self.cols]; self.rows];
                for &(c, r) in &[(1, 1), (9, 1), (1, 6), (9, 6), (2, 4), (8, 4)] {
                    self.grid[r][c] = BnbTile::Solid(0);
                }
                for &(c, r) in &[(2, 1), (8, 1), (3, 6), (7, 6)] {
                    self.grid[r][c] = BnbTile::Crate(0);
                }
                self.items = vec![
                    BnbItem { c: 1, r: 3, kind: BnbItemKind::Ufo, label: Some("飞碟坐骑") },
                    BnbItem { c: 9, r: 3, kind: BnbItemKind::PotionGold, label: None },
                    BnbItem { c: 6, r: 6, kind: BnbItemKind::Needle, label: None },
                ];
                self.actors.clear();
                self.actors.push(BnbActor {
                    id: 0,
                    character: BnbChar::Bazzi,
                    team: 0,
                    is_player: true,
                    is_boss: false,
                    pos: Vec2::new(4.5, 5.5),
                    facing: (0, -1),
                    speed: 5.0,
                    max_bombs: 4,
                    range: 4,
                    needles: 2,
                    darts: 2,
                    shields: 1,
                    kick: true,
                    ufo_timer: 0.0,
                    shield_timer: 0.0,
                    trapped_timer: 3.1,
                    hp: 1,
                    max_hp: 1,
                    alive: true,
                    ai_timer: 0.0,
                    ai_dir: (0, 0),
                    hurt_flash: 0.0,
                    status_tag: Some(("困泡中！按「针」自救", 1)),
                });
                self.actors.push(BnbActor {
                    id: 1,
                    character: BnbChar::PirateBoss,
                    team: 1,
                    is_player: false,
                    is_boss: true,
                    pos: Vec2::new(5.5, 2.5),
                    facing: (0, 1),
                    speed: 2.3,
                    max_bombs: 4,
                    range: 3,
                    needles: 0,
                    darts: 0,
                    shields: 0,
                    kick: false,
                    ufo_timer: 0.0,
                    shield_timer: 0.0,
                    trapped_timer: 0.0,
                    hp: 4,
                    max_hp: 6,
                    alive: true,
                    ai_timer: 0.0,
                    ai_dir: (0, 0),
                    hurt_flash: 0.0,
                    status_tag: None,
                });
                self.actors.push(BnbActor {
                    id: 2,
                    character: BnbChar::Dizni,
                    team: 0,
                    is_player: false,
                    is_boss: false,
                    pos: Vec2::new(7.5, 5.5),
                    facing: (-1, 0),
                    speed: 3.4,
                    max_bombs: 3,
                    range: 2,
                    needles: 1,
                    darts: 1,
                    shields: 0,
                    kick: false,
                    ufo_timer: 0.0,
                    shield_timer: 0.0,
                    trapped_timer: 0.0,
                    hp: 1,
                    max_hp: 1,
                    alive: true,
                    ai_timer: 0.0,
                    ai_dir: (0, 0),
                    hurt_flash: 0.0,
                    status_tag: Some(("队友可碰你解救", 2)),
                });
                self.bombs = vec![
                    BnbBomb {
                        c: 3, r: 3, pos: Vec2::new(3.5, 3.5), vel: Vec2::ZERO,
                        fuse: 0.32, max_fuse: BNB_BOMB_FUSE, drop_age: 1.9,
                        range: 3, owner_id: 1, owner_team: 1, pass_ids: vec![],
                    },
                    BnbBomb {
                        c: 7, r: 3, pos: Vec2::new(7.5, 3.5), vel: Vec2::ZERO,
                        fuse: 1.35, max_fuse: BNB_BOMB_FUSE, drop_age: 1.0,
                        range: 3, owner_id: 1, owner_team: 1, pass_ids: vec![],
                    },
                ];
                self.blasts = vec![
                    BnbBlastCell { c: 5, r: 2, piece: BnbBlastPiece::Center, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 4, r: 2, piece: BnbBlastPiece::MidH, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 3, r: 2, piece: BnbBlastPiece::TipL, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 6, r: 2, piece: BnbBlastPiece::MidH, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 7, r: 2, piece: BnbBlastPiece::TipR, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 5, r: 1, piece: BnbBlastPiece::MidV, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 5, r: 0, piece: BnbBlastPiece::TipU, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 5, r: 3, piece: BnbBlastPiece::MidV, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 5, r: 4, piece: BnbBlastPiece::TipD, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                ];
            }
            _ => {
                // "village"
                self.mode = BnbPlayMode::Campaign;
                self.theme = BnbTheme::Village;
                self.selected_char = BnbChar::Bazzi;
                self.level = 1;
                self.screen = BnbScreen::Playing;
                self.setup_match_internal();
                self.score = 1280;
                self.time_left = 161.0;
                self.lives = 3;
                self.show_bush_hint = true;
                self.grid = vec![vec![BnbTile::Floor; self.cols]; self.rows];
                for &(c, r, v) in &[
                    (1, 1, 0u8), (3, 1, 1), (9, 1, 2), (11, 1, 0),
                    (1, 5, 1), (11, 5, 2), (3, 7, 2), (9, 7, 0),
                ] {
                    self.grid[r][c] = BnbTile::Solid(v);
                }
                for &(c, r) in &[
                    (2, 1), (4, 1), (8, 1), (10, 1), (2, 3), (3, 3), (9, 3), (10, 3),
                    (2, 5), (10, 5), (1, 7), (4, 7), (8, 7), (11, 7), (5, 0), (7, 0),
                ] {
                    self.grid[r][c] = BnbTile::Crate(((c + r) % 2) as u8);
                }
                for &(c, r) in &[(0, 4), (1, 4), (11, 4), (12, 4), (5, 8), (7, 8)] {
                    self.grid[r][c] = BnbTile::Bush;
                }
                self.items = vec![
                    BnbItem { c: 5, r: 2, kind: BnbItemKind::Skate, label: None },
                    BnbItem { c: 7, r: 2, kind: BnbItemKind::Potion, label: None },
                    BnbItem { c: 4, r: 6, kind: BnbItemKind::Bubble, label: None },
                    BnbItem { c: 8, r: 6, kind: BnbItemKind::Dart, label: None },
                    BnbItem { c: 6, r: 7, kind: BnbItemKind::Ufo, label: None },
                ];
                self.actors = vec![
                    BnbActor {
                        id: 0, character: BnbChar::Bazzi, team: 0, is_player: true, is_boss: false,
                        pos: Vec2::new(4.5, 5.5), facing: (-1, 0), speed: 4.0,
                        max_bombs: 3, range: 3, needles: 2, darts: 1, shields: 1, kick: true,
                        ufo_timer: 0.0, shield_timer: 0.0, trapped_timer: 0.0,
                        hp: 1, max_hp: 1, alive: true, ai_timer: 0.0, ai_dir: (0, 0),
                        hurt_flash: 0.0, status_tag: Some(("你 · 宝宝", 0)),
                    },
                    BnbActor {
                        id: 1, character: BnbChar::Dao, team: 1, is_player: false, is_boss: false,
                        pos: Vec2::new(8.5, 4.5), facing: (0, 1), speed: 3.0,
                        max_bombs: 2, range: 2, needles: 0, darts: 0, shields: 0, kick: false,
                        ufo_timer: 0.0, shield_timer: 0.0, trapped_timer: 3.2,
                        hp: 1, max_hp: 1, alive: true, ai_timer: 0.0, ai_dir: (0, 0),
                        hurt_flash: 0.0, status_tag: Some(("踩破 KO!", 1)),
                    },
                    BnbActor {
                        id: 2, character: BnbChar::Dizni, team: 1, is_player: false, is_boss: false,
                        pos: Vec2::new(10.5, 2.5), facing: (0, 1), speed: 2.8,
                        max_bombs: 3, range: 2, needles: 0, darts: 0, shields: 0, kick: false,
                        ufo_timer: 0.0, shield_timer: 0.0, trapped_timer: 0.0,
                        hp: 1, max_hp: 1, alive: true, ai_timer: 0.0, ai_dir: (0, 0),
                        hurt_flash: 0.0, status_tag: None,
                    },
                ];
                self.bombs = vec![
                    BnbBomb {
                        c: 3, r: 4, pos: Vec2::new(3.5, 4.5), vel: Vec2::ZERO,
                        fuse: 0.28, max_fuse: BNB_BOMB_FUSE, drop_age: 2.0,
                        range: 3, owner_id: 0, owner_team: 0, pass_ids: vec![],
                    },
                    BnbBomb {
                        c: 9, r: 5, pos: Vec2::new(9.5, 5.5), vel: Vec2::ZERO,
                        fuse: 2.18, max_fuse: BNB_BOMB_FUSE, drop_age: 0.08,
                        range: 2, owner_id: 2, owner_team: 1, pass_ids: vec![],
                    },
                ];
                self.blasts = vec![
                    BnbBlastCell { c: 6, r: 4, piece: BnbBlastPiece::Center, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 5, r: 4, piece: BnbBlastPiece::MidH, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 4, r: 4, piece: BnbBlastPiece::TipL, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 7, r: 4, piece: BnbBlastPiece::MidH, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 8, r: 4, piece: BnbBlastPiece::TipR, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 6, r: 3, piece: BnbBlastPiece::MidV, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 6, r: 2, piece: BnbBlastPiece::TipU, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 6, r: 5, piece: BnbBlastPiece::MidV, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                    BnbBlastCell { c: 6, r: 6, piece: BnbBlastPiece::TipD, life: 0.42, max_life: BNB_BLAST_LIFE, owner_team: 0 },
                ];
            }
        }
    }

    fn bomb_idx_at(&self, c: usize, r: usize) -> Option<usize> {
        self.bombs.iter().position(|b| b.c == c && b.r == r)
    }

    fn blocked_for(&self, actor_id: u8, nx: f32, ny: f32) -> bool {
        let pad = 0.27;
        let checks = [
            (nx - pad, ny - pad),
            (nx + pad, ny - pad),
            (nx - pad, ny + pad),
            (nx + pad, ny + pad),
        ];
        for (px, py) in checks {
            if px < 0.0 || py < 0.0 || px >= self.cols as f32 || py >= self.rows as f32 {
                return true;
            }
            let c = px.floor() as usize;
            let r = py.floor() as usize;
            if matches!(self.grid[r][c], BnbTile::Solid(_) | BnbTile::Crate(_)) {
                return true;
            }
            if let Some(bi) = self.bomb_idx_at(c, r) {
                if !self.bombs[bi].pass_ids.contains(&actor_id) {
                    return true;
                }
            }
        }
        false
    }

    pub fn move_actor_vec(&mut self, actor_id: u8, ix: f32, iy: f32, dt: f32) {
        if ix.abs() < 0.01 && iy.abs() < 0.01 {
            return;
        }
        let Some(idx) = self.actors.iter().position(|a| a.id == actor_id && a.alive) else {
            return;
        };
        let (trapped, base_spd, ufo_on, kick) = {
            let a = &mut self.actors[idx];
            if ix.abs() >= iy.abs() {
                a.facing = (if ix > 0.0 { 1 } else { -1 }, 0);
            } else {
                a.facing = (0, if iy > 0.0 { 1 } else { -1 });
            }
            (a.trapped_timer > 0.0, a.speed, a.ufo_timer > 0.0, a.kick)
        };
        let spd = if trapped {
            0.85
        } else if ufo_on {
            (base_spd + 1.15).min(5.6)
        } else {
            base_spd
        };
        let pos = self.actors[idx].pos;
        let mut nx = pos.x;
        let mut ny = pos.y;
        let step_x = ix * spd * dt;
        let step_y = iy * spd * dt;

        // Horizontal movement + Corner-Assist Auto-Slide + Kick Bomb
        if ix.abs() > 0.01 {
            if !self.blocked_for(actor_id, nx + step_x, ny) {
                nx += step_x;
            } else {
                let sgn = if ix > 0.0 { 1.0 } else { -1.0 };
                let tc = (nx + sgn * 0.56).floor() as i32;
                let tr = ny.floor() as i32;
                if kick && tc >= 0 && tr >= 0 && (tc as usize) < self.cols && (tr as usize) < self.rows {
                    if let Some(bi) = self.bomb_idx_at(tc as usize, tr as usize) {
                        if self.bombs[bi].vel.length_squared() < 0.01 {
                            self.bombs[bi].vel = Vec2::new(sgn * 7.8, 0.0);
                        }
                    }
                }
                let snap_y = ny.floor() + 0.5;
                if (snap_y - ny).abs() < 0.38 && !self.blocked_for(actor_id, nx + step_x, snap_y) {
                    let dy = (snap_y - ny).signum() * (snap_y - ny).abs().min(spd * dt * 1.35);
                    ny += dy;
                }
            }
        }
        // Vertical movement + Corner-Assist Auto-Slide + Kick Bomb
        if iy.abs() > 0.01 {
            if !self.blocked_for(actor_id, nx, ny + step_y) {
                ny += step_y;
            } else {
                let sgn = if iy > 0.0 { 1.0 } else { -1.0 };
                let tc = nx.floor() as i32;
                let tr = (ny + sgn * 0.56).floor() as i32;
                if kick && tc >= 0 && tr >= 0 && (tc as usize) < self.cols && (tr as usize) < self.rows {
                    if let Some(bi) = self.bomb_idx_at(tc as usize, tr as usize) {
                        if self.bombs[bi].vel.length_squared() < 0.01 {
                            self.bombs[bi].vel = Vec2::new(0.0, sgn * 7.8);
                        }
                    }
                }
                let snap_x = nx.floor() + 0.5;
                if (snap_x - nx).abs() < 0.38 && !self.blocked_for(actor_id, snap_x, ny + step_y) {
                    let dx = (snap_x - nx).signum() * (snap_x - nx).abs().min(spd * dt * 1.35);
                    nx += dx;
                }
            }
        }

        nx = nx.clamp(0.32, self.cols as f32 - 0.32);
        ny = ny.clamp(0.32, self.rows as f32 - 0.32);
        self.actors[idx].pos = Vec2::new(nx, ny);
    }

    pub fn move_player(&mut self, ix: f32, iy: f32, dt: f32) {
        if self.screen != BnbScreen::Playing || self.paused || self.won || self.failed || self.preview_frozen {
            return;
        }
        self.move_actor_vec(0, ix, iy, dt);
    }

    pub fn place_bomb_for(&mut self, actor_id: u8) -> bool {
        let Some(a) = self.actors.iter().find(|x| x.id == actor_id && x.alive) else {
            return false;
        };
        if a.trapped_timer > 0.0 {
            return false;
        }
        let c = a.pos.x.floor() as usize;
        let r = a.pos.y.floor() as usize;
        if c >= self.cols || r >= self.rows || self.bomb_idx_at(c, r).is_some() {
            return false;
        }
        let owned = self.bombs.iter().filter(|b| b.owner_id == actor_id).count();
        if owned >= a.max_bombs {
            return false;
        }
        let range = a.range;
        let team = a.team;
        let pass_ids: Vec<u8> = self
            .actors
            .iter()
            .filter(|o| o.alive && o.pos.x.floor() as usize == c && o.pos.y.floor() as usize == r)
            .map(|o| o.id)
            .collect();
        self.bombs.push(BnbBomb {
            c,
            r,
            pos: Vec2::new(c as f32 + 0.5, r as f32 + 0.5),
            vel: Vec2::ZERO,
            fuse: BNB_BOMB_FUSE,
            max_fuse: BNB_BOMB_FUSE,
            drop_age: 0.0,
            range,
            owner_id: actor_id,
            owner_team: team,
            pass_ids,
        });
        true
    }

    pub fn place_bomb(&mut self) -> bool {
        if self.screen != BnbScreen::Playing || self.paused || self.won || self.failed || self.preview_frozen {
            return false;
        }
        self.place_bomb_for(0)
    }

    pub fn use_needle(&mut self) -> bool {
        if self.screen != BnbScreen::Playing || self.paused || self.won || self.failed {
            return false;
        }
        let pos = {
            let Some(p) = self.player_mut() else {
                return false;
            };
            if !p.alive || p.trapped_timer <= 0.0 || p.needles == 0 {
                return false;
            }
            p.needles -= 1;
            p.trapped_timer = 0.0;
            p.shield_timer = 1.5;
            p.status_tag = Some(("你", 0));
            p.pos
        };
        self.popups.push(BnbPopup {
            pos,
            text: "扎破自救!".into(),
            life: 1.1,
            color_kind: 2,
        });
        self.feedback = "针扎破水泡，惊险自救成功！".into();
        true
    }

    pub fn use_dart(&mut self) -> bool {
        if self.screen != BnbScreen::Playing || self.paused || self.won || self.failed {
            return false;
        }
        let (pos, vel, team) = {
            let Some(p) = self.player_mut() else {
                return false;
            };
            if !p.alive || p.trapped_timer > 0.0 || p.darts == 0 {
                return false;
            }
            p.darts -= 1;
            let (dx, dy) = if p.facing == (0, 0) { (1, 0) } else { p.facing };
            (p.pos, Vec2::new(dx as f32 * 11.5, dy as f32 * 11.5), p.team)
        };
        self.darts.push(BnbDart {
            pos,
            vel,
            owner_team: team,
        });
        true
    }

    pub fn use_shield(&mut self) -> bool {
        if self.screen != BnbScreen::Playing || self.paused || self.won || self.failed {
            return false;
        }
        let pos = {
            let Some(p) = self.player_mut() else {
                return false;
            };
            if !p.alive || p.shields == 0 {
                return false;
            }
            p.shields -= 1;
            p.shield_timer = 3.5;
            p.pos
        };
        self.popups.push(BnbPopup {
            pos,
            text: "护盾开启!".into(),
            life: 1.0,
            color_kind: 0,
        });
        true
    }

    pub fn toggle_pause(&mut self) {
        if self.screen == BnbScreen::Playing && !self.won && !self.failed {
            self.paused = !self.paused;
        }
    }

    fn explode_bomb_at_idx(&mut self, idx: usize) {
        let b = self.bombs.remove(idx);
        self.blasts.push(BnbBlastCell {
            c: b.c,
            r: b.r,
            piece: BnbBlastPiece::Center,
            life: BNB_BLAST_LIFE,
            max_life: BNB_BLAST_LIFE,
            owner_team: b.owner_team,
        });
        let dirs = [
            (-1i32, 0i32, BnbBlastPiece::MidH, BnbBlastPiece::TipL),
            (1, 0, BnbBlastPiece::MidH, BnbBlastPiece::TipR),
            (0, -1, BnbBlastPiece::MidV, BnbBlastPiece::TipU),
            (0, 1, BnbBlastPiece::MidV, BnbBlastPiece::TipD),
        ];
        for (dx, dy, mid_p, tip_p) in dirs {
            let mut arm: Vec<(usize, usize)> = Vec::new();
            for step in 1..=b.range {
                let nc = b.c as i32 + dx * step as i32;
                let nr = b.r as i32 + dy * step as i32;
                if nc < 0 || nr < 0 || nc as usize >= self.cols || nr as usize >= self.rows {
                    break;
                }
                let (uc, ur) = (nc as usize, nr as usize);
                if matches!(self.grid[ur][uc], BnbTile::Solid(_)) {
                    break;
                }
                arm.push((uc, ur));
                // Chain blast any bomb hit by this arm
                if let Some(hit_b) = self.bomb_idx_at(uc, ur) {
                    self.bombs[hit_b].fuse = self.bombs[hit_b].fuse.min(0.04);
                    break;
                }
                if matches!(self.grid[ur][uc], BnbTile::Crate(_)) {
                    self.grid[ur][uc] = BnbTile::Floor;
                    if b.owner_team == 0 {
                        self.score += 20;
                    }
                    if self.rand_f32() < 0.62 {
                        let roll = self.rand_f32();
                        let kind = if roll < 0.24 {
                            BnbItemKind::Bubble
                        } else if roll < 0.45 {
                            BnbItemKind::Potion
                        } else if roll < 0.62 {
                            BnbItemKind::Skate
                        } else if roll < 0.74 {
                            BnbItemKind::Needle
                        } else if roll < 0.85 {
                            BnbItemKind::Dart
                        } else if roll < 0.92 {
                            BnbItemKind::Kick
                        } else if roll < 0.97 {
                            BnbItemKind::Shield
                        } else {
                            BnbItemKind::Ufo
                        };
                        self.items.push(BnbItem {
                            c: uc,
                            r: ur,
                            kind,
                            label: None,
                        });
                    }
                    break;
                }
            }
            let len = arm.len();
            for (i, (uc, ur)) in arm.into_iter().enumerate() {
                let piece = if i + 1 == len { tip_p } else { mid_p };
                self.blasts.push(BnbBlastCell {
                    c: uc,
                    r: ur,
                    piece,
                    life: BNB_BLAST_LIFE,
                    max_life: BNB_BLAST_LIFE,
                    owner_team: b.owner_team,
                });
            }
        }
    }

    fn danger_cell(&self, c: i32, r: i32) -> bool {
        if self.blasts.iter().any(|bl| bl.c as i32 == c && bl.r as i32 == r) {
            return true;
        }
        for b in &self.bombs {
            if b.c as i32 == c && b.r as i32 == r {
                return true;
            }
            if b.c as i32 == c && (b.r as i32 - r).abs() <= b.range as i32 {
                return true;
            }
            if b.r as i32 == r && (b.c as i32 - c).abs() <= b.range as i32 {
                return true;
            }
        }
        false
    }

    pub fn advance(&mut self, dt: f32) -> bool {
        let dt = dt.min(0.05);
        self.clock += dt;
        if self.screen != BnbScreen::Playing || self.paused || self.won || self.failed || self.preview_frozen {
            return false;
        }
        self.time_left = (self.time_left - dt).max(0.0);

        // 1. Bombs sliding & fuse
        let mut to_explode = Vec::new();
        for (i, b) in self.bombs.iter_mut().enumerate() {
            b.drop_age += dt;
            if b.vel.length_squared() > 0.01 {
                let next = b.pos + b.vel * dt;
                let nc = next.x.floor() as i32;
                let nr = next.y.floor() as i32;
                let hit_wall = nc < 0
                    || nr < 0
                    || nc as usize >= self.cols
                    || nr as usize >= self.rows
                    || matches!(self.grid[nr as usize][nc as usize], BnbTile::Solid(_) | BnbTile::Crate(_));
                if hit_wall {
                    b.vel = Vec2::ZERO;
                } else {
                    b.pos = next;
                    b.c = nc as usize;
                    b.r = nr as usize;
                }
            }
            let (bc, br) = (b.c, b.r);
            b.pass_ids.retain(|id| {
                self.actors
                    .iter()
                    .find(|a| a.id == *id && a.alive)
                    .is_some_and(|a| a.pos.x.floor() as usize == bc && a.pos.y.floor() as usize == br)
            });
            b.fuse -= dt;
            if b.fuse <= 0.0 {
                to_explode.push(i);
            }
        }
        for i in to_explode.into_iter().rev() {
            if i < self.bombs.len() {
                self.explode_bomb_at_idx(i);
            }
        }

        // 2. Darts
        let mut d_i = 0;
        while d_i < self.darts.len() {
            let vel = self.darts[d_i].vel;
            self.darts[d_i].pos += vel * dt;
            let p = self.darts[d_i].pos;
            let team = self.darts[d_i].owner_team;
            if p.x < 0.0 || p.y < 0.0 || p.x >= self.cols as f32 || p.y >= self.rows as f32 {
                self.darts.remove(d_i);
                continue;
            }
            let (c, r) = (p.x.floor() as usize, p.y.floor() as usize);
            if matches!(self.grid[r][c], BnbTile::Solid(_)) {
                self.darts.remove(d_i);
                continue;
            }
            if let Some(bi) = self.bomb_idx_at(c, r) {
                self.explode_bomb_at_idx(bi);
                self.darts.remove(d_i);
                continue;
            }
            if let Some(ai) = self.actors.iter().position(|a| {
                a.alive && a.team != team && a.trapped_timer > 0.0 && a.pos.distance(p) < 0.52
            }) {
                self.actors[ai].alive = false;
                let ep = self.actors[ai].pos;
                if team == 0 {
                    self.score += 300;
                }
                self.popups.push(BnbPopup {
                    pos: ep,
                    text: "飞镖 KO +300!".into(),
                    life: 1.2,
                    color_kind: 1,
                });
                self.darts.remove(d_i);
                continue;
            }
            d_i += 1;
        }

        // 3. Boss special attack
        if let Some(boss_id) = self.actors.iter().find(|a| a.is_boss && a.alive).map(|a| a.id) {
            self.boss_attack_timer -= dt;
            if self.boss_attack_timer <= 0.0 {
                self.boss_attack_timer = 3.2;
                let _ = self.place_bomb_for(boss_id);
            }
        }

        // 4. Simple smart AI for non-player actors
        let ai_ids: Vec<u8> = self
            .actors
            .iter()
            .filter(|a| !a.is_player && a.alive)
            .map(|a| a.id)
            .collect();
        for id in ai_ids {
            let Some((pos, trapped, team, is_boss, mut timer, mut dir)) = self
                .actors
                .iter()
                .find(|a| a.id == id && a.alive)
                .map(|a| (a.pos, a.trapped_timer > 0.0, a.team, a.is_boss, a.ai_timer, a.ai_dir))
            else {
                continue;
            };
            timer -= dt;
            let (cc, rr) = (pos.x.floor() as i32, pos.y.floor() as i32);
            if timer <= 0.0 || dir == (0, 0) {
                timer = if is_boss { 0.42 } else { 0.48 + self.rand_f32() * 0.42 };
                let candidates = [(1i8, 0i8), (-1, 0), (0, 1), (0, -1)];
                let safe: Vec<(i8, i8)> = candidates
                    .into_iter()
                    .filter(|&(dx, dy)| {
                        let nx = pos.x + dx as f32 * 0.65;
                        let ny = pos.y + dy as f32 * 0.65;
                        !self.blocked_for(id, nx, ny)
                            && !self.danger_cell(cc + dx as i32, rr + dy as i32)
                    })
                    .collect();
                if !safe.is_empty() {
                    // Chase trapped enemy or rescue trapped teammate if close
                    let target = self
                        .actors
                        .iter()
                        .filter(|o| o.alive && o.id != id && o.trapped_timer > 0.0)
                        .min_by(|a, b| {
                            a.pos
                                .distance_squared(pos)
                                .total_cmp(&b.pos.distance_squared(pos))
                        })
                        .map(|o| o.pos);
                    if let Some(tp) = target {
                        if !trapped && tp.distance(pos) < 5.0 {
                            let d = tp - pos;
                            let pref = if d.x.abs() >= d.y.abs() {
                                (d.x.signum() as i8, 0)
                            } else {
                                (0, d.y.signum() as i8)
                            };
                            dir = if safe.contains(&pref) { pref } else { safe[0] };
                        } else {
                            let pick = (self.next_rand() as usize) % safe.len();
                            dir = safe[pick];
                        }
                    } else {
                        let pick = (self.next_rand() as usize) % safe.len();
                        dir = safe[pick];
                    }
                } else {
                    let open: Vec<(i8, i8)> = candidates
                        .into_iter()
                        .filter(|&(dx, dy)| !self.blocked_for(id, pos.x + dx as f32 * 0.6, pos.y + dy as f32 * 0.6))
                        .collect();
                    if !open.is_empty() {
                        let pick = (self.next_rand() as usize) % open.len();
                        dir = open[pick];
                    }
                }
                if !trapped && !self.danger_cell(cc, rr) && self.rand_f32() < if is_boss { 0.45 } else { 0.28 } {
                    let _ = self.place_bomb_for(id);
                }
                if let Some(a) = self.actors.iter_mut().find(|x| x.id == id) {
                    a.ai_timer = timer;
                    a.ai_dir = dir;
                }
            } else if let Some(a) = self.actors.iter_mut().find(|x| x.id == id) {
                a.ai_timer = timer;
            }
            if dir != (0, 0) {
                self.move_actor_vec(id, dir.0 as f32, dir.1 as f32, dt);
            }
            let _ = team;
        }

        // 5. Blasts decay & hit detection
        for bl in &mut self.blasts {
            bl.life -= dt;
        }
        let active_blasts: Vec<(usize, usize)> = self.blasts.iter().map(|bl| (bl.c, bl.r)).collect();
        self.blasts.retain(|bl| bl.life > 0.0);

        let mut respawn_player = false;
        for a in &mut self.actors {
            if !a.alive {
                continue;
            }
            if a.shield_timer > 0.0 {
                a.shield_timer = (a.shield_timer - dt).max(0.0);
            }
            if a.ufo_timer > 0.0 {
                a.ufo_timer = (a.ufo_timer - dt).max(0.0);
            }
            if a.hurt_flash > 0.0 {
                a.hurt_flash = (a.hurt_flash - dt).max(0.0);
            }
            if a.trapped_timer > 0.0 {
                a.trapped_timer -= dt;
                a.status_tag = if a.is_player {
                    Some(("困泡中！按「针」自救", 1))
                } else {
                    Some(("踩破 KO!", 1))
                };
                if a.trapped_timer <= 0.0 {
                    if a.is_player {
                        if self.lives > 1 {
                            self.lives -= 1;
                            a.trapped_timer = 0.0;
                            a.shield_timer = 2.4;
                            a.status_tag = Some(("你", 0));
                            respawn_player = true;
                        } else {
                            self.lives = 0;
                            a.alive = false;
                            self.failed = true;
                            self.feedback = "水泡破裂啦！点击「重来」再战一局！".into();
                        }
                    } else {
                        a.alive = false;
                        self.score += 200;
                        self.popups.push(BnbPopup {
                            pos: a.pos,
                            text: "KO +200!".into(),
                            life: 1.2,
                            color_kind: 1,
                        });
                    }
                }
            } else if a.shield_timer <= 0.0 && a.hurt_flash <= 0.0 {
                let (ac, ar) = (a.pos.x.floor() as usize, a.pos.y.floor() as usize);
                if active_blasts.contains(&(ac, ar)) {
                    if a.ufo_timer > 0.0 {
                        a.ufo_timer = 0.0;
                        a.shield_timer = 1.6;
                        self.popups.push(BnbPopup {
                            pos: a.pos,
                            text: "飞碟抵挡!".into(),
                            life: 1.0,
                            color_kind: 0,
                        });
                    } else if a.is_boss {
                        a.hp = a.hp.saturating_sub(1);
                        a.hurt_flash = 1.05;
                        self.score += 150;
                        self.popups.push(BnbPopup {
                            pos: a.pos,
                            text: "命中船长 -1!".into(),
                            life: 1.1,
                            color_kind: 1,
                        });
                        if a.hp == 0 {
                            a.alive = false;
                            self.score += 1000;
                        }
                    } else {
                        a.trapped_timer = BNB_TRAP_DURATION;
                        a.status_tag = if a.is_player {
                            Some(("困泡中！按「针」自救", 1))
                        } else {
                            Some(("踩破 KO!", 1))
                        };
                    }
                }
            } else {
                a.status_tag = if a.is_player { Some(("你", 0)) } else { None };
            }
        }
        if respawn_player {
            let respawn_pos = if self.theme == BnbTheme::Pirate {
                Vec2::new(1.5, self.rows as f32 - 1.5)
            } else {
                Vec2::new(0.5, 0.5)
            };
            if let Some(p) = self.player_mut() {
                p.pos = respawn_pos;
            }
            self.feedback = "水泡破裂损失 1 颗爱心，已安全复活！".into();
        }

        // 6. Pop trapped enemy / Rescue trapped teammate on touch
        let snapshot: Vec<(u8, u8, Vec2, bool)> = self
            .actors
            .iter()
            .filter(|a| a.alive)
            .map(|a| (a.id, a.team, a.pos, a.trapped_timer > 0.0))
            .collect();
        for (aid, ateam, apos, atrapped) in &snapshot {
            if *atrapped {
                continue;
            }
            for (bid, bteam, bpos, btrapped) in &snapshot {
                if aid == bid || !*btrapped || apos.distance(*bpos) > 0.68 {
                    continue;
                }
                if ateam == bteam {
                    if let Some(b) = self.actors.iter_mut().find(|x| x.id == *bid) {
                        b.trapped_timer = 0.0;
                        b.shield_timer = 1.4;
                        b.status_tag = if b.is_player { Some(("你", 0)) } else { None };
                    }
                    self.popups.push(BnbPopup {
                        pos: *bpos,
                        text: "队友解救!".into(),
                        life: 1.1,
                        color_kind: 2,
                    });
                } else {
                    if let Some(b) = self.actors.iter_mut().find(|x| x.id == *bid && x.alive) {
                        b.alive = false;
                        if *ateam == 0 {
                            self.score += 300;
                        }
                        self.popups.push(BnbPopup {
                            pos: *bpos,
                            text: "踩破 KO +300!".into(),
                            life: 1.3,
                            color_kind: 1,
                        });
                    }
                }
            }
        }

        // 7. Pick up items
        for a in &mut self.actors {
            if !a.alive || a.trapped_timer > 0.0 {
                continue;
            }
            let (ac, ar) = (a.pos.x.floor() as usize, a.pos.y.floor() as usize);
            let mut picked = Vec::new();
            self.items.retain(|it| {
                if it.c == ac && it.r == ar {
                    picked.push(it.kind);
                    false
                } else {
                    true
                }
            });
            for k in picked {
                match k {
                    BnbItemKind::Bubble => a.max_bombs = (a.max_bombs + 1).min(8),
                    BnbItemKind::Potion => a.range = (a.range + 1).min(6),
                    BnbItemKind::PotionGold => a.range = 6,
                    BnbItemKind::Skate => a.speed = (a.speed + 0.55).min(5.2),
                    BnbItemKind::Kick => a.kick = true,
                    BnbItemKind::Needle => a.needles = a.needles.saturating_add(1),
                    BnbItemKind::Dart => a.darts = a.darts.saturating_add(1),
                    BnbItemKind::Shield => a.shields = a.shields.saturating_add(1),
                    BnbItemKind::Ufo => a.ufo_timer = 8.0,
                }
                if a.is_player {
                    self.score += 50;
                }
            }
        }

        // 8. Popups decay
        for q in &mut self.popups {
            q.life -= dt;
            q.pos.y -= dt * 0.65;
        }
        self.popups.retain(|q| q.life > 0.0);

        // 9. Win / Timeout check
        let enemies_alive = self.actors.iter().any(|a| a.team != 0 && a.alive);
        if !enemies_alive && !self.failed && !self.won {
            self.won = true;
            if self.mode == BnbPlayMode::Campaign && self.level > self.cleared_levels {
                self.cleared_levels = self.level;
            }
            self.feedback = "全灭对手，恭喜获胜！点击「下一关」继续挑战！".into();
        } else if self.time_left <= 0.0 && !self.won && !self.failed {
            self.failed = true;
            self.feedback = "时间到啦！点击「重来」再来一局！".into();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn empty_game() -> BnbGame {
        let mut g = BnbGame::new();
        g.screen = BnbScreen::Playing;
        g.theme = BnbTheme::Village;
        g.cols = 13;
        g.rows = 9;
        g.grid = vec![vec![BnbTile::Floor; 13]; 9];
        g.items.clear();
        g.bombs.clear();
        g.blasts.clear();
        g.darts.clear();
        g.actors.clear();
        g.actors.push(BnbActor {
            id: 0, character: BnbChar::Bazzi, team: 0, is_player: true, is_boss: false,
            pos: Vec2::new(2.5, 2.5), facing: (1, 0), speed: 3.5,
            max_bombs: 3, range: 2, needles: 1, darts: 1, shields: 1, kick: true,
            ufo_timer: 0.0, shield_timer: 0.0, trapped_timer: 0.0,
            hp: 1, max_hp: 1, alive: true, ai_timer: 0.0, ai_dir: (0, 0),
            hurt_flash: 0.0, status_tag: None,
        });
        g.actors.push(BnbActor {
            id: 1, character: BnbChar::Dao, team: 1, is_player: false, is_boss: false,
            pos: Vec2::new(4.5, 2.5), facing: (-1, 0), speed: 0.0,
            max_bombs: 1, range: 2, needles: 0, darts: 0, shields: 0, kick: false,
            ufo_timer: 0.0, shield_timer: 0.0, trapped_timer: 0.0,
            hp: 1, max_hp: 1, alive: true, ai_timer: 99.0, ai_dir: (0, 0),
            hurt_flash: 0.0, status_tag: None,
        });
        g
    }

    #[test]
    fn bomb_blast_traps_enemy_and_player_pops_ko() {
        let mut g = empty_game();
        assert!(g.place_bomb());
        assert_eq!(g.bombs.len(), 1);
        // Move player safely away so blast traps enemy only
        g.actors[0].pos = Vec2::new(0.5, 0.5);
        g.bombs[0].fuse = 0.01;
        g.advance(0.03);
        assert!(g.bombs.is_empty());
        assert!(!g.blasts.is_empty());
        assert!(g.actors[1].trapped_timer > 0.0);
        // Wait for water blast to fade, then dash into trapped enemy to pop KO!
        for _ in 0..12 {
            g.advance(0.05);
        }
        assert!(g.actors[1].trapped_timer > 0.0);
        g.actors[0].pos = Vec2::new(4.5, 2.5);
        g.advance(0.02);
        assert!(!g.actors[1].alive);
        assert!(g.score >= 300);
        assert!(g.won);
    }

    #[test]
    fn player_needle_rescues_from_trap_bubble() {
        let mut g = empty_game();
        g.actors[0].trapped_timer = 3.0;
        assert!(g.use_needle());
        assert_eq!(g.actors[0].trapped_timer, 0.0);
        assert_eq!(g.actors[0].needles, 0);
        assert!(g.actors[0].shield_timer > 0.5);
    }

    #[test]
    fn chain_detonation_breaks_crate_and_boss_takes_damage() {
        let mut g = empty_game();
        g.grid[2][5] = BnbTile::Crate(0);
        g.bombs.push(BnbBomb {
            c: 2, r: 2, pos: Vec2::new(2.5, 2.5), vel: Vec2::ZERO,
            fuse: 0.01, max_fuse: BNB_BOMB_FUSE, drop_age: 1.0,
            range: 2, owner_id: 0, owner_team: 0, pass_ids: vec![],
        });
        g.bombs.push(BnbBomb {
            c: 4, r: 2, pos: Vec2::new(4.5, 2.5), vel: Vec2::ZERO,
            fuse: 2.0, max_fuse: BNB_BOMB_FUSE, drop_age: 0.2,
            range: 2, owner_id: 0, owner_team: 0, pass_ids: vec![],
        });
        g.actors[0].pos = Vec2::new(0.5, 0.5);
        g.actors[1].is_boss = true;
        g.actors[1].hp = 6;
        g.actors[1].max_hp = 6;
        g.actors[1].pos = Vec2::new(4.5, 1.5);
        g.advance(0.03);
        assert!(g.bombs.len() == 1 && g.bombs[0].fuse <= 0.05);
        g.advance(0.05);
        assert!(g.bombs.is_empty());
        assert!(matches!(g.grid[2][5], BnbTile::Floor));
        assert_eq!(g.actors[1].hp, 5);
    }

    #[test]
    fn dart_pops_trapped_enemy_and_detonates_bomb() {
        let mut g = empty_game();
        g.actors[1].trapped_timer = 3.5;
        g.actors[0].facing = (1, 0);
        assert!(g.use_dart());
        for _ in 0..15 {
            g.advance(0.03);
        }
        assert!(!g.actors[1].alive);
        assert!(g.won);
    }
}
