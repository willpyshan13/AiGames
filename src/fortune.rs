//! Richman 4 ("大富翁4") 5-city connected board game with item cards, 2x speed,
//! AUTO play, animated 3D-style twin dice, cross-city steam train travel, and
//! full-bleed 2.5D isometric town visuals.
use super::*;

pub(super) const MAP_COUNT: usize = 5;
pub(super) const N: usize = 32;
pub(super) const PLAYER_COUNT: usize = 4;
const ROUNDS: usize = 20;

const MAP_W: f32 = 1280.;
const MAP_H: f32 = 720.;
const REF_W: f32 = 1344.;
const REF_H: f32 = 756.;

const PLAYER_NAMES: [&str; PLAYER_COUNT] = ["小美", "钱多多", "阿土伯", "小绿探"];
const PLAYER_COLORS: [Color; PLAYER_COUNT] = [
    Color::srgb(0.88, 0.29, 0.23), // Red: 小美
    Color::srgb(0.22, 0.51, 0.87), // Blue: 钱多多
    Color::srgb(0.89, 0.69, 0.19), // Gold: 阿土伯
    Color::srgb(0.32, 0.69, 0.33), // Green: 小绿探
];
const PLAYER_DARK_BORDERS: [Color; PLAYER_COUNT] = [
    Color::srgb(0.68, 0.18, 0.14),
    Color::srgb(0.15, 0.37, 0.68),
    Color::srgb(0.69, 0.50, 0.10),
    Color::srgb(0.21, 0.50, 0.22),
];
const PLAYER_LIGHT_BORDERS: [Color; PLAYER_COUNT] = [
    Color::srgb(1.0, 0.90, 0.66),
    Color::srgb(0.64, 0.84, 1.0),
    Color::srgb(1.0, 0.92, 0.62),
    Color::srgb(0.68, 0.95, 0.72),
];

const CARD_REMOTE: usize = 0;
const CARD_BARRIER: usize = 1;
const CARD_TURN: usize = 2;
const CARD_NAMES: [&str; 3] = ["遥控骰子", "路障卡", "转向卡"];
const CARD_PRICES: [i32; 3] = [140, 100, 100];

const CITY_NAMES: [&str; MAP_COUNT] = [
    "阳光海湾小镇",
    "樱花温泉乡",
    "雪国童话镇",
    "热带珊瑚岛",
    "盛唐灯火城",
];
const CITY_SHORTS: [&str; MAP_COUNT] = ["海湾", "樱花", "雪国", "珊瑚", "盛唐"];
const CITY_STATIONS: [&str; MAP_COUNT] = ["海湾站", "温泉站", "雪国站", "珊瑚站", "朱雀门"];
const CITY_BRIDGES: [&str; MAP_COUNT] = ["海湾石桥", "朱红拱桥", "雪顶石桥", "跨海栈桥", "玉带石桥"];
const CITY_PRICE_MULT: [i32; MAP_COUNT] = [10, 11, 12, 13, 14]; // tenths (1.0x .. 1.4x)

const CITY_STREETS: [[&str; N]; MAP_COUNT] = [
    [
        "起点广场", "海风街", "面包屋", "金色银行", "花花店", "果汁铺", "云朵街", "机会格",
        "蓝湾路", "糖果屋", "书香里", "海湾火车站", "月亮湾", "机会格", "奶茶铺", "道具商店",
        "彩虹路", "命运格", "玩具屋", "海湾石桥", "森林街", "幸运格", "冰淇淋屋", "港湾金库",
        "向日葵街", "幸运格", "贝壳街", "爱心医院", "棉花糖屋", "命运格", "星星街", "丰收广场",
    ],
    [
        "樱花起点", "抹茶巷", "温泉旅馆", "樱花钱庄", "团子铺", "竹林道", "风铃街", "机会格",
        "绯樱里", "锦鲤阁", "枫叶坡", "温泉车站", "汤泉湾", "机会格", "和果子铺", "道具商店",
        "御守大道", "命运格", "晴空街", "朱红拱桥", "垂樱巷", "幸运格", "千纸鹤屋", "锦鲤金库",
        "花见路", "幸运格", "茶道馆", "温泉医馆", "夕阳坂", "命运格", "灯笼街", "丰收广场",
    ],
    [
        "雪国起点", "铃铛街", "姜饼屋", "钟楼银行", "松林路", "极光街", "热可可屋", "机会格",
        "冰湖道", "驯鹿巷", "暖炉里", "雪国车站", "水晶屋", "机会格", "冰雕街", "道具商店",
        "雪橇湾", "命运格", "冬日大道", "雪顶石桥", "礼盒街", "幸运格", "松果屋", "冬日金库",
        "霜花巷", "幸运格", "壁炉馆", "雪镇医院", "星光坡", "命运格", "圣诞街", "丰收广场",
    ],
    [
        "珊瑚起点", "椰风街", "果汁吧", "海岛银行", "冲浪路", "贝壳街", "茅草屋", "机会格",
        "金沙道", "海星巷", "珊瑚里", "珊瑚车站", "帆板屋", "机会格", "泻湖街", "道具商店",
        "棕榈湾", "命运格", "阳光大道", "跨海栈桥", "芒果街", "幸运格", "游艇会", "珊瑚金库",
        "彩虹巷", "幸运格", "潜艇湾", "海岛医院", "珍珠铺", "命运格", "海豚街", "丰收广场",
    ],
    [
        "朱雀起点", "曲江坊", "茶楼馆", "大唐钱庄", "平康路", "金市坊", "丝绸铺", "机会格",
        "长乐道", "画舫巷", "芙蓉里", "朱雀城门", "霓裳阁", "机会格", "东市街", "道具商店",
        "曲水湾", "命运格", "御街大道", "玉带石桥", "灯笼街", "幸运格", "杏花坊", "大唐国库",
        "明月巷", "幸运格", "琵琶里", "回春医馆", "鼓楼街", "命运格", "飞檐坊", "丰收广场",
    ],
];

/// Loaded Richman 4 texture handles bundled cleanly in `Art`.
pub(super) struct FortuneArt {
    pub(super) maps: [Handle<Image>; MAP_COUNT],
    pub(super) chars: [Handle<Image>; PLAYER_COUNT],
    pub(super) portraits: [Handle<Image>; PLAYER_COUNT],
    pub(super) houses: [[Handle<Image>; 3]; PLAYER_COUNT],
    pub(super) roadblock: Handle<Image>,
    pub(super) train: Handle<Image>,
    pub(super) coin: Handle<Image>,
    pub(super) cards: [Handle<Image>; 3],
    pub(super) roll_btn: Handle<Image>,
}

impl FortuneArt {
    pub(super) fn load(assets: &AssetServer) -> Self {
        let img = |rel: &str| {
            assets.load_with_settings(
                image_asset_path(rel),
                |settings: &mut bevy::image::ImageLoaderSettings| {
                    settings.sampler = bevy::image::ImageSampler::linear();
                },
            )
        };
        Self {
            maps: [
                img("fortune/richman4/map_1_harbor.png"),
                img("fortune/richman4/map_2_sakura.png"),
                img("fortune/richman4/map_3_snow.png"),
                img("fortune/richman4/map_4_tropical.png"),
                img("fortune/richman4/map_5_changan.png"),
            ],
            chars: [
                img("fortune/richman4/char_0_xiaomei.png"),
                img("fortune/richman4/char_1_qianduoduo.png"),
                img("fortune/richman4/char_2_atubo.png"),
                img("fortune/richman4/char_3_xiaolvtan.png"),
            ],
            portraits: [
                img("fortune/richman4/portrait_0_xiaomei.png"),
                img("fortune/richman4/portrait_1_qianduoduo.png"),
                img("fortune/richman4/portrait_2_atubo.png"),
                img("fortune/richman4/portrait_3_xiaolvtan.png"),
            ],
            houses: [
                [
                    img("fortune/richman4/house_0_lv1.png"),
                    img("fortune/richman4/house_0_lv2.png"),
                    img("fortune/richman4/house_0_lv3.png"),
                ],
                [
                    img("fortune/richman4/house_1_lv1.png"),
                    img("fortune/richman4/house_1_lv2.png"),
                    img("fortune/richman4/house_1_lv3.png"),
                ],
                [
                    img("fortune/richman4/house_2_lv1.png"),
                    img("fortune/richman4/house_2_lv2.png"),
                    img("fortune/richman4/house_2_lv3.png"),
                ],
                [
                    img("fortune/richman4/house_3_lv1.png"),
                    img("fortune/richman4/house_3_lv2.png"),
                    img("fortune/richman4/house_3_lv3.png"),
                ],
            ],
            roadblock: img("fortune/richman4/prop_roadblock.png"),
            train: img("fortune/richman4/prop_train.png"),
            coin: img("fortune/richman4/prop_coin.png"),
            cards: [
                img("fortune/richman4/card_remote.png"),
                img("fortune/richman4/card_barrier.png"),
                img("fortune/richman4/card_turn.png"),
            ],
            roll_btn: img("fortune/richman4/btn_roll_dice.png"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Phase {
    Ready,
    Rolling,
    Moving,
    Choice,
    TravelChoice,
    Traveling,
    Shop,
    ChanceModal,
    Effect,
    BotWait,
    Finished,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TileKind {
    Start,
    Property,
    Bank,
    Station,
    Bridge,
    Shop,
    Treasury,
    Hospital,
    Harvest,
    Chance,
    Fate,
}

fn tile_kind(i: usize) -> TileKind {
    match i % N {
        0 => TileKind::Start,
        3 => TileKind::Bank,
        7 | 13 | 21 | 25 => TileKind::Chance,
        11 => TileKind::Station,
        15 => TileKind::Shop,
        17 | 29 => TileKind::Fate,
        19 => TileKind::Bridge,
        23 => TileKind::Treasury,
        27 => TileKind::Hospital,
        31 => TileKind::Harvest,
        _ => TileKind::Property,
    }
}

fn is_property(i: usize) -> bool {
    tile_kind(i) == TileKind::Property
}

fn tile_price(map: usize, tile: usize) -> i32 {
    let base = 160 + (tile % 4) as i32 * 30;
    (base * CITY_PRICE_MULT[map % MAP_COUNT]) / 10
}

fn upgrade_cost(map: usize, level: u8) -> i32 {
    let base = if level <= 1 { 140 } else { 200 };
    (base * CITY_PRICE_MULT[map % MAP_COUNT]) / 10
}

fn tile_rent(map: usize, level: u8) -> i32 {
    let base = match level {
        0 | 1 => 80,
        2 => 160,
        _ => 290,
    };
    (base * CITY_PRICE_MULT[map % MAP_COUNT]) / 10
}

/// Bilinear diamond UV (0..=8, 0..=8) for each of the 32 road tiles clockwise starting at Start (7, 8).
fn tile_uv(i: usize) -> Vec2 {
    let idx = i % N;
    match idx {
        0..=7 => Vec2::new((7 - idx) as f32, 8.),
        8..=15 => Vec2::new(0., (15 - idx) as f32),
        16..=23 => Vec2::new((idx - 15) as f32, 0.),
        _ => Vec2::new(8., (idx - 23) as f32),
    }
}

/// Exact normalized `[0..1] × [0..1]` position on the 16:9 town maps for a road tile UV coordinate.
fn uv_to_norm(uv: Vec2) -> Vec2 {
    let nu = uv.x / 8.;
    let nv = uv.y / 8.;
    let n = Vec2::new(668. / REF_W, 128. / REF_H);
    let e = Vec2::new(1110. / REF_W, 382. / REF_H);
    let s = Vec2::new(668. / REF_W, 641. / REF_H);
    let w = Vec2::new(212. / REF_W, 382. / REF_H);
    let top = n.lerp(e, nu);
    let bot = w.lerp(s, nu);
    top.lerp(bot, nv)
}

pub(super) fn point(i: usize) -> Vec2 {
    tile_uv(i)
}

/// Hand-calibrated outer buildable foundation pad centers (normalized `[0..1]`) for all 18 property tiles.
fn property_pad_norm(tile: usize) -> Option<Vec2> {
    let (px, py) = match tile % N {
        1 => (510., 650.),
        2 => (438., 608.),
        4 => (366., 566.),
        5 => (296., 526.),
        6 => (226., 484.),
        8 => (226., 304.),
        9 => (296., 264.),
        10 => (368., 222.),
        12 => (442., 180.),
        14 => (586., 100.),
        16 => (756., 102.),
        18 => (828., 144.),
        20 => (898., 184.),
        22 => (1048., 272.),
        24 => (1096., 480.),
        26 => (1024., 520.),
        28 => (884., 602.),
        30 => (804., 648.),
        _ => return None,
    };
    Some(Vec2::new(px / REF_W, py / REF_H))
}

fn format_money(amount: i32) -> String {
    let neg = amount < 0;
    let digits = amount.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + 4);
    if neg {
        out.push('-');
    }
    out.push('$');
    let len = digits.len();
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (len - idx) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

pub(super) struct FortuneGame {
    pan: Vec2,
    follow: bool,
    preview_autoplay: bool,
    preview_hold: bool,
    pub(super) phase: Phase,
    pub(super) cash: [i32; PLAYER_COUNT],
    pub(super) player_maps: [usize; PLAYER_COUNT],
    pub(super) positions: [usize; PLAYER_COUNT],
    directions: [i8; PLAYER_COUNT],
    owners: [[Option<usize>; N]; MAP_COUNT],
    levels: [[u8; N]; MAP_COUNT],
    roadblocks: [[bool; N]; MAP_COUNT],
    cards: [[u8; 3]; PLAYER_COUNT],
    pub(super) view_map: usize,
    pub(super) speed_2x: bool,
    pub(super) auto_play: bool,
    remote_picker_open: bool,
    active: usize,
    turns: usize,
    timer: f32,
    steps: u8,
    die1: u8,
    die2: u8,
    remote_locked: bool,
    seed: u64,
    age: f32,
    coin_age: f32,
    coin_delta: i32,
    coin_map: usize,
    coin_from_tile: usize,
    coin_to_tile: usize,
    build_loc: Option<(usize, usize)>,
    build_age: f32,
    barrier_loc: Option<(usize, usize)>,
    barrier_age: f32,
    barrier_hit_player: Option<usize>,
    barrier_hit_age: f32,
    facing_left: [bool; PLAYER_COUNT],
    step_seq: u32,
    last_step_loc: Option<(usize, usize)>,
    last_step_age: f32,
    turn_vortex_player: Option<usize>,
    turn_vortex_age: f32,
    travel_dest_map: usize,
    travel_dest_tile: usize,
    chance_title: String,
    chance_desc: String,
    chance_is_fate: bool,
    message: String,
    toast_age: f32,
}

impl FortuneGame {
    #[cfg(debug_assertions)]
    pub(super) fn qa_state(&self) -> serde_json::Value {
        serde_json::json!({
            "phase": format!("{:?}", self.phase),
            "active": self.active,
            "turns": self.turns,
            "positions": self.positions,
            "player_maps": self.player_maps,
            "view_map": self.view_map,
            "cash": self.cash,
            "cards": self.cards[0],
            "speed_2x": self.speed_2x,
            "auto_play": self.auto_play,
        })
    }

    pub(super) fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(7421)
            | 1;
        Self {
            pan: Vec2::ZERO,
            follow: true,
            preview_autoplay: false,
            preview_hold: false,
            phase: Phase::Ready,
            cash: [1500; PLAYER_COUNT],
            player_maps: [0; PLAYER_COUNT],
            positions: [0; PLAYER_COUNT],
            directions: [1; PLAYER_COUNT],
            owners: [[None; N]; MAP_COUNT],
            levels: [[0; N]; MAP_COUNT],
            roadblocks: [[false; N]; MAP_COUNT],
            cards: [[2, 2, 2]; PLAYER_COUNT],
            view_map: 0,
            speed_2x: false,
            auto_play: false,
            remote_picker_open: false,
            active: 0,
            turns: 0,
            timer: 0.,
            steps: 0,
            die1: 1,
            die2: 5,
            remote_locked: false,
            seed,
            age: 0.,
            coin_age: 5.,
            coin_delta: 0,
            coin_map: 0,
            coin_from_tile: 0,
            coin_to_tile: 0,
            build_loc: None,
            build_age: 5.,
            barrier_loc: None,
            barrier_age: 5.,
            barrier_hit_player: None,
            barrier_hit_age: 5.,
            facing_left: [true, false, false, false],
            step_seq: 0,
            last_step_loc: None,
            last_step_age: 5.,
            turn_vortex_player: None,
            turn_vortex_age: 5.,
            travel_dest_map: 1,
            travel_dest_tile: 11,
            chance_title: String::new(),
            chance_desc: String::new(),
            chance_is_fate: false,
            message: "轮到小美，点击右下角掷骰子出发！".into(),
            toast_age: 0.,
        }
    }

    fn populate_rich_showcase(&mut self, focus_map: usize) {
        self.seed = 42;
        self.view_map = focus_map % MAP_COUNT;
        self.cash = [1680, 1240, 980, 1420];
        // Spread characters on the focused map to mirror confirmed v3 composition
        self.player_maps = [self.view_map; PLAYER_COUNT];
        self.positions = [0, 5, 27, 19];
        self.cards = [[2, 2, 2]; PLAYER_COUNT];
        self.owners = [[None; N]; MAP_COUNT];
        self.levels = [[0; N]; MAP_COUNT];
        self.roadblocks = [[false; N]; MAP_COUNT];

        // Plant vibrant Lv.1-Lv.3 houses across all 5 connected maps matching confirmed v3 counts (3, 2, 1, 2)
        for m in 0..MAP_COUNT {
            if m == self.view_map {
                let sample = [
                    (1, 0, 1),
                    (8, 0, 2),
                    (14, 0, 1),
                    (10, 1, 2),
                    (12, 1, 2),
                    (16, 2, 3),
                    (20, 3, 2),
                    (28, 3, 1),
                ];
                for (tile, owner, lv) in sample {
                    self.owners[m][tile] = Some(owner);
                    self.levels[m][tile] = lv;
                }
                self.roadblocks[m][30] = true;
            }
        }
        self.active = 0;
        self.phase = Phase::Ready;
        self.toast_age = 9.0; // hide transient toast so showcase cleanly mirrors confirmed mockup
    }

    /// Used by automated visual acceptance captures (`MAGNET_FORTUNE_SCENE`).
    pub(super) fn prepare_preview(&mut self, scene: &str) {
        match scene {
            "v3" | "showcase" | "map1" => self.populate_rich_showcase(0),
            "map2" => self.populate_rich_showcase(1),
            "map3" => self.populate_rich_showcase(2),
            "map4" => self.populate_rich_showcase(3),
            "map5" => self.populate_rich_showcase(4),
            "rolling" | "roll_f4" => {
                self.populate_rich_showcase(0);
                self.speed_2x = true;
                self.die1 = 4;
                self.die2 = 3;
                self.phase = Phase::Rolling;
                self.timer = 0.90; // u ≈ 0.82: settled + starburst + badge pop!
                self.preview_hold = true;
                self.message = "小美掷出 7 点！".into();
                self.toast_age = 0.2;
            }
            "roll_f1" => {
                self.populate_rich_showcase(0);
                self.die1 = 4;
                self.die2 = 3;
                self.phase = Phase::Rolling;
                self.timer = 0.16; // u ≈ 0.145: button shaking + twin dice soaring out with ghost trails!
                self.preview_hold = true;
                self.message = "摇动骰子，抛向小镇！".into();
                self.toast_age = 0.2;
            }
            "roll_f2" => {
                self.populate_rich_showcase(0);
                self.die1 = 4;
                self.die2 = 3;
                self.phase = Phase::Rolling;
                self.timer = 0.41; // u ≈ 0.37: Bounce 1 high 3D tumble + shockwave ring!
                self.preview_hold = true;
                self.message = "双骰高空 3D 翻滚中…".into();
                self.toast_age = 0.2;
            }
            "roll_f3" => {
                self.populate_rich_showcase(0);
                self.die1 = 4;
                self.die2 = 3;
                self.phase = Phase::Rolling;
                self.timer = 0.67; // u ≈ 0.61: Bounce 2 elastic rebound + shockwave!
                self.preview_hold = true;
                self.message = "双骰落地二次弹跳…".into();
                self.toast_age = 0.2;
            }
            "walk_f1" => {
                self.populate_rich_showcase(0);
                self.positions[0] = 1;
                self.facing_left[0] = true;
                self.phase = Phase::Moving;
                self.steps = 5;
                self.step_seq = 1;
                self.timer = 0.025; // u ≈ 0.10: takeoff squash anticipation + previous tile dust ring!
                self.last_step_loc = Some((0, 1));
                self.last_step_age = 0.10;
                self.preview_hold = true;
                self.message = "小美蓄力起跳（剩余 5 步）".into();
                self.toast_age = 0.2;
            }
            "walk_f2" => {
                self.populate_rich_showcase(0);
                self.positions[0] = 2;
                self.facing_left[0] = true;
                self.phase = Phase::Moving;
                self.steps = 4;
                self.step_seq = 2;
                self.timer = 0.115; // u ≈ 0.48: peak airborne stretch + detached ground shadow + trail!
                self.last_step_loc = Some((0, 2));
                self.last_step_age = 0.16;
                self.preview_hold = true;
                self.message = "小美腾空前倾跨步（剩余 4 步）".into();
                self.toast_age = 0.2;
            }
            "walk_f3" => {
                self.populate_rich_showcase(0);
                self.positions[0] = 3;
                self.facing_left[0] = true;
                self.phase = Phase::Moving;
                self.steps = 3;
                self.step_seq = 3;
                self.timer = 0.215; // u ≈ 0.90: landing squish + expanding dust ripple + sparkles!
                self.last_step_loc = Some((0, 4));
                self.last_step_age = 0.07;
                self.preview_hold = true;
                self.message = "小美落地回弹激起星尘（剩余 3 步）".into();
                self.toast_age = 0.2;
            }
            "walk_f4" => {
                self.populate_rich_showcase(0);
                self.positions[0] = 9; // NW avenue walking UP-RIGHT -> auto-flipped facing RIGHT!
                self.facing_left[0] = false;
                self.phase = Phase::Moving;
                self.steps = 2;
                self.step_seq = 4;
                self.timer = 0.11; // u ≈ 0.46: turned right + hopping up-right along NW avenue!
                self.last_step_loc = Some((0, 9));
                self.last_step_age = 0.14;
                self.preview_hold = true;
                self.message = "拐弯自动转身面向前进方向（剩余 2 步）".into();
                self.toast_age = 0.2;
            }
            "choice" => {
                self.populate_rich_showcase(0);
                self.positions[0] = 2;
                self.phase = Phase::Choice;
                self.message = "到达面包屋，买地建起 Lv.1 小屋？".into();
                self.toast_age = 0.2;
            }
            "remote" => {
                self.populate_rich_showcase(0);
                self.remote_picker_open = true;
            }
            "travel" => {
                self.populate_rich_showcase(0);
                self.phase = Phase::Traveling;
                self.travel_dest_map = 1;
                self.travel_dest_tile = 11;
                self.timer = 0.56;
                self.preview_hold = true;
                self.message = "正乘坐跨城小火车前往：樱花温泉乡！".into();
                self.toast_age = 0.2;
            }
            "chance" => {
                self.populate_rich_showcase(1);
                self.phase = Phase::ChanceModal;
                self.chance_title = "小镇旅游大旺季！".into();
                self.chance_desc = "沿街商铺客流爆满，银行分红 +$260！".into();
                self.chance_is_fate = false;
            }
            "shop" => {
                self.populate_rich_showcase(2);
                self.positions[0] = 15;
                self.phase = Phase::Shop;
                self.message = "欢迎光临道具店，挑选心仪道具卡！".into();
                self.toast_age = 0.2;
            }
            "finished" => {
                self.populate_rich_showcase(0);
                self.cash = [2480, 1460, 1120, 1690];
                self.phase = Phase::Finished;
                self.message = "小美荣登五城世界首富！".into();
            }
            _ => self.populate_rich_showcase(0),
        }
    }

    fn random(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }

    fn set_toast(&mut self, msg: impl Into<String>) {
        self.message = msg.into();
        self.toast_age = 0.;
    }

    pub(super) fn house_count(&self, player: usize) -> usize {
        let mut count = 0;
        for m in 0..MAP_COUNT {
            for t in 0..N {
                if self.owners[m][t] == Some(player) {
                    count += 1;
                }
            }
        }
        count
    }

    pub(super) fn wealth(&self, player: usize) -> i32 {
        let mut total = self.cash[player];
        for m in 0..MAP_COUNT {
            for t in 0..N {
                if self.owners[m][t] == Some(player) {
                    let lv = self.levels[m][t];
                    total += tile_price(m, t);
                    if lv >= 2 {
                        total += upgrade_cost(m, 1);
                    }
                    if lv >= 3 {
                        total += upgrade_cost(m, 2);
                    }
                }
            }
        }
        total
    }

    pub(super) fn recenter(&mut self) {
        self.follow = true;
        self.view_map = self.player_maps[self.active];
    }

    pub(super) fn toggle_speed(&mut self) {
        self.speed_2x = !self.speed_2x;
        self.set_toast(if self.speed_2x {
            "已开启 2× 加速模式！"
        } else {
            "已恢复 1× 标准节奏"
        });
    }

    pub(super) fn toggle_auto(&mut self) {
        self.auto_play = !self.auto_play;
        self.remote_picker_open = false;
        self.set_toast(if self.auto_play {
            "AUTO 全自动托管已开启"
        } else {
            "已切换回手动操作"
        });
        if self.auto_play && self.active == 0 && self.phase == Phase::Ready {
            self.start_roll(None);
        }
    }

    pub(super) fn cycle_map(&mut self) {
        self.view_map = (self.view_map + 1) % MAP_COUNT;
        self.follow = false;
        self.set_toast(format!(
            "查看地图 {}/{}：{}",
            self.view_map + 1,
            MAP_COUNT,
            CITY_NAMES[self.view_map]
        ));
    }

    pub(super) fn toggle_remote_picker(&mut self) {
        if self.active != 0 || self.phase != Phase::Ready {
            return;
        }
        if self.cards[0][CARD_REMOTE] == 0 {
            self.set_toast("遥控骰子已用完，可在道具店补充！");
            return;
        }
        self.remote_picker_open = !self.remote_picker_open;
    }

    pub(super) fn use_remote_dice(&mut self, steps: u8) {
        if self.active != 0 || self.phase != Phase::Ready || self.cards[0][CARD_REMOTE] == 0 {
            return;
        }
        let s = steps.clamp(1, 6);
        self.cards[0][CARD_REMOTE] -= 1;
        self.remote_picker_open = false;
        self.start_roll(Some(s));
    }

    pub(super) fn use_barrier_card(&mut self) {
        if self.active != 0 || self.phase != Phase::Ready {
            return;
        }
        if self.cards[0][CARD_BARRIER] == 0 {
            self.set_toast("路障卡已用完，可在道具店补充！");
            return;
        }
        let m = self.player_maps[0];
        let pos = self.positions[0];
        let dir = self.directions[0];
        // Place roadblock 2 steps ahead (or nearest free tile 1..6 ahead)
        let mut placed = None;
        for dist in [2_i32, 3, 1, 4, 5, 6] {
            let t = (pos as i32 + dir as i32 * dist).rem_euclid(N as i32) as usize;
            if !self.roadblocks[m][t] {
                self.roadblocks[m][t] = true;
                placed = Some(t);
                break;
            }
        }
        if let Some(tile) = placed {
            self.cards[0][CARD_BARRIER] -= 1;
            self.remote_picker_open = false;
            self.view_map = m;
            self.barrier_loc = Some((m, tile));
            self.barrier_age = 0.;
            self.set_toast(format!("已在「{}」放置路障！", CITY_STREETS[m][tile]));
        } else {
            self.set_toast("前方道路已摆满路障！");
        }
    }

    pub(super) fn use_turn_card(&mut self) {
        if self.active != 0 || self.phase != Phase::Ready {
            return;
        }
        if self.cards[0][CARD_TURN] == 0 {
            self.set_toast("转向卡已用完，可在道具店补充！");
            return;
        }
        self.cards[0][CARD_TURN] -= 1;
        self.remote_picker_open = false;
        self.directions[0] = -self.directions[0];
        self.view_map = self.player_maps[0];
        self.turn_vortex_player = Some(0);
        self.turn_vortex_age = 0.;
        self.set_toast(if self.directions[0] > 0 {
            "小美使用转向卡，改为顺时针行进！"
        } else {
            "小美使用转向卡，改为逆时针行进！"
        });
    }

    fn start_roll(&mut self, forced_remote: Option<u8>) {
        self.follow = true;
        self.remote_picker_open = false;
        self.view_map = self.player_maps[self.active];
        if let Some(exact) = forced_remote {
            self.die1 = exact.clamp(1, 6);
            self.die2 = 0;
            self.remote_locked = true;
        } else {
            self.die1 = (self.random() % 6 + 1) as u8;
            self.die2 = (self.random() % 6 + 1) as u8;
            self.remote_locked = false;
        }
        self.phase = Phase::Rolling;
        self.timer = 0.;
        self.set_toast(if self.remote_locked {
            format!("遥控骰子锁定 {} 点！", self.die1)
        } else if self.active == 0 {
            "双骰抛掷翻滚中…".to_string()
        } else {
            format!("{} 正在掷骰子…", PLAYER_NAMES[self.active])
        });
    }

    pub(super) fn roll(&mut self) {
        if self.active == 0 && self.phase == Phase::Ready {
            self.start_roll(None);
        }
    }

    fn trigger_coin_fx(&mut self, map: usize, from_tile: usize, to_tile: usize, delta: i32) {
        self.coin_map = map;
        self.coin_from_tile = from_tile;
        self.coin_to_tile = to_tile;
        self.coin_delta = delta;
        self.coin_age = 0.;
    }

    fn effect(&mut self, msg: String, delta: i32) {
        let m = self.player_maps[self.active];
        let tile = self.positions[self.active];
        if delta != 0 {
            self.trigger_coin_fx(m, tile, tile, delta);
        }
        self.set_toast(msg);
        self.phase = Phase::Effect;
        self.timer = 0.;
    }

    fn next_tile_for(&self, player: usize) -> usize {
        (self.positions[player] as i32 + self.directions[player] as i32).rem_euclid(N as i32)
            as usize
    }

    fn land(&mut self) {
        let p = self.active;
        let m = self.player_maps[p];
        let tile = self.positions[p];
        self.view_map = m;

        match tile_kind(tile) {
            TileKind::Property => match self.owners[m][tile] {
                None => {
                    let cost = tile_price(m, tile);
                    if self.cash[p] >= cost {
                        self.phase = Phase::Choice;
                        self.timer = 0.;
                        self.set_toast(format!(
                            "到达 {} · {}，花 {} 买地建房？",
                            CITY_SHORTS[m],
                            CITY_STREETS[m][tile],
                            format_money(cost)
                        ));
                    } else {
                        self.effect(
                            format!("到达 {}，现金不足暂无法购地", CITY_STREETS[m][tile]),
                            0,
                        );
                    }
                }
                Some(owner) if owner == p => {
                    let lv = self.levels[m][tile];
                    let cost = upgrade_cost(m, lv);
                    if lv < 3 && self.cash[p] >= cost {
                        self.phase = Phase::Choice;
                        self.timer = 0.;
                        self.set_toast(format!(
                            "回到自家 {}（Lv.{}），花 {} 升级？",
                            CITY_STREETS[m][tile],
                            lv,
                            format_money(cost)
                        ));
                    } else {
                        self.effect(format!("巡视自家满级豪宅 {}！", CITY_STREETS[m][tile]), 0);
                    }
                }
                Some(owner) => {
                    let lv = self.levels[m][tile];
                    let rent_due = tile_rent(m, lv).min(self.cash[p]);
                    self.cash[p] -= rent_due;
                    self.cash[owner] += rent_due;
                    let cross = if self.player_maps[owner] != m {
                        "跨城"
                    } else {
                        ""
                    };
                    let owner_tile = if self.player_maps[owner] == m {
                        self.positions[owner]
                    } else {
                        tile
                    };
                    self.trigger_coin_fx(m, tile, owner_tile, -rent_due);
                    self.set_toast(format!(
                        "{} 踩中 {} 的 Lv.{} 地产，{}交租 {}",
                        PLAYER_NAMES[p],
                        PLAYER_NAMES[owner],
                        lv,
                        cross,
                        format_money(rent_due)
                    ));
                    self.phase = Phase::Effect;
                    self.timer = 0.;
                }
            },
            TileKind::Start => {
                self.cash[p] += 250;
                self.effect(format!("回到 {} 起点广场，领取奖金 $250！", CITY_SHORTS[m]), 250);
            }
            TileKind::Bank => {
                let bonus = 160 + (m as i32) * 20;
                self.cash[p] += bonus;
                self.effect(
                    format!("光临金色银行，领取存款分红 {}！", format_money(bonus)),
                    bonus,
                );
            }
            TileKind::Treasury => {
                let bonus = 180 + (m as i32) * 20;
                self.cash[p] += bonus;
                self.effect(
                    format!("打开城市金库，收获黄金 {}！", format_money(bonus)),
                    bonus,
                );
            }
            TileKind::Harvest => {
                self.cash[p] += 120;
                let gift = (self.random() % 3) as usize;
                self.cards[p][gift] = self.cards[p][gift].saturating_add(1).min(9);
                self.effect(
                    format!("丰收广场奖励 $120 + 获赠「{}」×1！", CARD_NAMES[gift]),
                    120,
                );
            }
            TileKind::Hospital => {
                if self.cash[p] < 400 {
                    self.cash[p] += 80;
                    self.effect("爱心医院赠送健康补贴 +$80！".into(), 80);
                } else {
                    let fee = 60.min(self.cash[p]);
                    self.cash[p] -= fee;
                    self.effect(format!("体检休养，支付医药费 {}", format_money(fee)), -fee);
                }
            }
            TileKind::Station | TileKind::Bridge => {
                let next_map = (m + 1) % MAP_COUNT;
                let dest_tile = if tile_kind(tile) == TileKind::Station {
                    11
                } else {
                    19
                };
                self.cash[p] += 80;
                self.trigger_coin_fx(m, tile, tile, 80);
                self.travel_dest_map = next_map;
                self.travel_dest_tile = dest_tile;
                self.phase = Phase::TravelChoice;
                self.timer = 0.;
                self.set_toast(format!(
                    "到达 {}（+$80）！可乘火车前往「{}」",
                    if tile_kind(tile) == TileKind::Station {
                        CITY_STATIONS[m]
                    } else {
                        CITY_BRIDGES[m]
                    },
                    CITY_NAMES[next_map]
                ));
            }
            TileKind::Shop => {
                self.phase = Phase::Shop;
                self.timer = 0.;
                self.set_toast("欢迎光临道具店，挑选强力道具卡！");
            }
            TileKind::Chance | TileKind::Fate => {
                let is_fate = tile_kind(tile) == TileKind::Fate;
                let roll = (self.random() % 5) as usize;
                let (title, desc, delta, card_gift) = match (is_fate, roll) {
                    (false, 0) => ("旅游大旺季！", "沿街商铺客流爆满，额外分红 +$260！", 260, None),
                    (false, 1) => ("拾获遥控骰子！", "路边礼盒开出「遥控骰子」×1 + $80！", 80, Some(CARD_REMOTE)),
                    (false, 2) => ("股市翻红！", "投资大赚一笔，进账 +$220！", 220, None),
                    (false, 3) => ("路障补给包！", "获得「路障卡」×1 + 奖励 $100！", 100, Some(CARD_BARRIER)),
                    (false, _) => ("幸运转向礼！", "获得「转向卡」×1 + 奖励 $100！", 100, Some(CARD_TURN)),
                    (true, 0) => ("全城收礼日！", "每位好友送上祝福红包，进账 +$240！", 240, None),
                    (true, 1) => ("修路维护费", "为小镇铺设新路灯，花费 -$90。", -90, None),
                    (true, 2) => ("意外中大奖！", "小镇抽奖抽中一等奖，获得 +$300！", 300, None),
                    (true, 3) => ("商店代金券", "获赠「遥控骰子」×1！", 0, Some(CARD_REMOTE)),
                    (true, _) => ("风雨修缮", "加固屋顶瓦片，花费 -$70。", -70, None),
                };
                let applied = delta.max(-self.cash[p]);
                self.cash[p] += applied;
                if let Some(c) = card_gift {
                    self.cards[p][c] = self.cards[p][c].saturating_add(1).min(9);
                }
                if applied != 0 {
                    self.trigger_coin_fx(m, tile, tile, applied);
                }
                self.chance_title = title.into();
                self.chance_desc = desc.into();
                self.chance_is_fate = is_fate;
                if p == 0 && !self.auto_play && !self.preview_autoplay {
                    self.phase = Phase::ChanceModal;
                    self.timer = 0.;
                    self.set_toast(format!("{}：{}", title, desc));
                } else {
                    self.effect(format!("{} · {}：{}", PLAYER_NAMES[p], title, desc), applied);
                }
            }
        }
    }

    pub(super) fn choose(&mut self, buy: bool) {
        if self.phase != Phase::Choice {
            return;
        }
        let p = self.active;
        let m = self.player_maps[p];
        let tile = self.positions[p];
        let upgrade = self.owners[m][tile] == Some(p);
        let cost = if upgrade {
            upgrade_cost(m, self.levels[m][tile])
        } else {
            tile_price(m, tile)
        };
        if buy
            && is_property(tile)
            && self.cash[p] >= cost
            && (self.owners[m][tile].is_none() || (upgrade && self.levels[m][tile] < 3))
        {
            self.cash[p] -= cost;
            if upgrade {
                self.levels[m][tile] += 1;
            } else {
                self.owners[m][tile] = Some(p);
                self.levels[m][tile] = 1;
            }
            self.build_loc = Some((m, tile));
            self.build_age = 0.;
            let lv = self.levels[m][tile];
            self.effect(
                if upgrade {
                    format!("{} 升级至 Lv.{}，过路费涨至 {}！", CITY_STREETS[m][tile], lv, format_money(tile_rent(m, lv)))
                } else {
                    format!("{} 买下「{}」并建成 Lv.1 小屋！", PLAYER_NAMES[p], CITY_STREETS[m][tile])
                },
                -cost,
            );
        } else {
            self.effect("暂不建设，保留现金继续前进。".into(), 0);
        }
    }

    pub(super) fn choose_travel(&mut self, go: bool) {
        if self.phase != Phase::TravelChoice {
            return;
        }
        if go {
            self.phase = Phase::Traveling;
            self.timer = 0.;
            self.set_toast(format!(
                "{} 乘跨城小火车前往「{}」！",
                PLAYER_NAMES[self.active],
                CITY_NAMES[self.travel_dest_map]
            ));
        } else {
            self.effect(
                format!("留在 {} 继续拓展地产！", CITY_NAMES[self.player_maps[self.active]]),
                0,
            );
        }
    }

    pub(super) fn shop_buy(&mut self, card_idx: usize) {
        if self.phase != Phase::Shop {
            return;
        }
        if card_idx >= 3 {
            self.effect("离开道具店，继续环游！".into(), 0);
            return;
        }
        let p = self.active;
        let cost = CARD_PRICES[card_idx];
        if self.cash[p] >= cost {
            self.cash[p] -= cost;
            self.cards[p][card_idx] = self.cards[p][card_idx].saturating_add(1).min(9);
            self.effect(
                format!("购入「{}」×1（-{}）！", CARD_NAMES[card_idx], format_money(cost)),
                -cost,
            );
        } else {
            self.set_toast("现金不足，无法购买该道具卡！");
        }
    }

    pub(super) fn ack_chance(&mut self) {
        if self.phase == Phase::ChanceModal {
            self.end_turn();
        }
    }

    fn end_turn(&mut self) {
        self.turns += 1;
        if self.turns >= ROUNDS * PLAYER_COUNT || self.cash.iter().any(|&c| c <= 0) {
            self.phase = Phase::Finished;
            let winner = (0..PLAYER_COUNT)
                .max_by_key(|&p| self.wealth(p))
                .unwrap_or(0);
            self.set_toast(format!(
                "{} 荣登五城世界首富（总资产 {}）！",
                PLAYER_NAMES[winner],
                format_money(self.wealth(winner))
            ));
            return;
        }
        self.active = (self.active + 1) % PLAYER_COUNT;
        self.timer = 0.;
        self.view_map = self.player_maps[self.active];
        self.remote_picker_open = false;
        if self.active == 0 && !self.auto_play {
            self.phase = Phase::Ready;
            self.set_toast(format!("轮到小美（{}）· 点击掷骰子！", CITY_SHORTS[self.view_map]));
        } else {
            self.phase = Phase::BotWait;
            self.set_toast(format!(
                "轮到 {}（{}）行动…",
                PLAYER_NAMES[self.active],
                CITY_SHORTS[self.view_map]
            ));
        }
    }

    pub(super) fn advance(&mut self, raw_dt: f32) -> bool {
        let raw_dt = raw_dt.clamp(0., 0.1);
        let mult = if self.speed_2x { 2.0 } else { 1.0 };
        let dt = raw_dt * mult;

        if self.preview_hold {
            self.age += raw_dt;
            return false;
        }
        self.age += raw_dt;
        self.toast_age += raw_dt;
        self.coin_age += raw_dt;
        self.build_age += raw_dt;
        self.barrier_age += raw_dt;
        self.barrier_hit_age += raw_dt;
        self.last_step_age += raw_dt;
        self.turn_vortex_age += raw_dt;
        self.timer += dt;

        let is_bot = self.active != 0 || self.auto_play;
        let roll_dur = if is_bot { 0.56 } else { 1.10 };
        let step_dur = if is_bot { 0.15 } else { 0.24 };
        let effect_dur = if is_bot { 0.42 } else { 0.95 };
        let travel_dur = if is_bot { 0.72 } else { 1.15 };

        match self.phase {
            Phase::Rolling if self.timer >= roll_dur => {
                self.phase = Phase::Moving;
                self.steps = self.die1 + self.die2;
                self.timer = 0.;
                let p = self.active;
                let dx = uv_to_norm(tile_uv(self.next_tile_for(p))).x
                    - uv_to_norm(tile_uv(self.positions[p])).x;
                if dx.abs() > 0.002 {
                    self.facing_left[p] = dx < 0.;
                }
                self.set_toast(format!("{} 掷出 {} 点，出发！", PLAYER_NAMES[self.active], self.steps));
                return true;
            }
            Phase::Moving if self.timer >= step_dur => {
                self.timer -= step_dur;
                let p = self.active;
                let m = self.player_maps[p];
                let prev = self.positions[p];
                let next = self.next_tile_for(p);
                let dx = uv_to_norm(tile_uv(next)).x - uv_to_norm(tile_uv(prev)).x;
                if dx.abs() > 0.002 {
                    self.facing_left[p] = dx < 0.;
                }
                self.positions[p] = next;
                self.step_seq = self.step_seq.wrapping_add(1);
                self.last_step_loc = Some((m, next));
                self.last_step_age = 0.;
                if next == 0 {
                    self.cash[p] += 200;
                    self.trigger_coin_fx(m, 0, 0, 200);
                }
                self.steps = self.steps.saturating_sub(1);

                // Update facing toward upcoming tile if still moving
                if self.steps > 0 {
                    let upcoming = self.next_tile_for(p);
                    let next_dx = uv_to_norm(tile_uv(upcoming)).x - uv_to_norm(tile_uv(next)).x;
                    if next_dx.abs() > 0.002 {
                        self.facing_left[p] = next_dx < 0.;
                    }
                }

                // Check roadblock interception!
                if self.roadblocks[m][next] {
                    self.roadblocks[m][next] = false;
                    self.steps = 0;
                    self.build_loc = Some((m, next));
                    self.build_age = 0.;
                    self.barrier_hit_player = Some(p);
                    self.barrier_hit_age = 0.;
                    self.set_toast(format!(
                        "{} 撞上木制路障，强制停在「{}」！",
                        PLAYER_NAMES[p],
                        CITY_STREETS[m][next]
                    ));
                    self.land();
                    return true;
                }
                if self.steps == 0 {
                    self.land();
                }
                return true;
            }
            Phase::Choice if (is_bot || self.preview_autoplay) && self.timer >= 0.30 => {
                let p = self.active;
                let m = self.player_maps[p];
                let tile = self.positions[p];
                let cost = if self.owners[m][tile].is_some() {
                    upgrade_cost(m, self.levels[m][tile])
                } else {
                    tile_price(m, tile)
                };
                self.choose(self.cash[p] - cost >= 180);
                return true;
            }
            Phase::TravelChoice if (is_bot || self.preview_autoplay) && self.timer >= 0.30 => {
                // Bots travel ~60% of the time so the 5 connected cities come alive organically!
                let go = (self.random() % 10) < 6;
                self.choose_travel(go);
                return true;
            }
            Phase::Traveling if self.timer >= travel_dur => {
                let p = self.active;
                self.player_maps[p] = self.travel_dest_map;
                self.positions[p] = self.travel_dest_tile;
                self.view_map = self.travel_dest_map;
                self.effect(
                    format!(
                        "{} 已抵达「{}」！",
                        PLAYER_NAMES[p],
                        CITY_NAMES[self.travel_dest_map]
                    ),
                    0,
                );
                return true;
            }
            Phase::Shop if (is_bot || self.preview_autoplay) && self.timer >= 0.30 => {
                let p = self.active;
                if self.cash[p] >= 350 {
                    let pick = (self.random() % 3) as usize;
                    self.shop_buy(pick);
                } else {
                    self.shop_buy(99);
                }
                return true;
            }
            Phase::ChanceModal if (is_bot || self.preview_autoplay) && self.timer >= 0.50 => {
                self.ack_chance();
                return true;
            }
            Phase::Effect if self.timer >= effect_dur => {
                self.end_turn();
                return true;
            }
            Phase::Ready if (self.auto_play || self.preview_autoplay) && self.timer >= 0.35 => {
                self.start_roll(None);
                return true;
            }
            Phase::BotWait if self.timer >= 0.24 => {
                self.start_roll(None);
                return true;
            }
            _ => {}
        }
        false
    }

    fn pawn_norm(&self, p: usize) -> Vec2 {
        let here = tile_uv(self.positions[p]);
        if self.active == p && self.phase == Phase::Moving {
            let step_dur = if self.active != 0 || self.auto_play {
                0.15
            } else {
                0.24
            };
            let u = (self.timer / step_dur).clamp(0., 1.);
            // Hold briefly during takeoff anticipation (0..0.14) and landing squish (0.86..1.0)
            let air = ((u - 0.14) / 0.72).clamp(0., 1.);
            let smooth = air * air * (3. - 2. * air);
            let next = tile_uv(self.next_tile_for(p));
            uv_to_norm(here.lerp(next, smooth))
        } else {
            uv_to_norm(here)
        }
    }
}

#[derive(Component)]
pub(super) struct FortuneViewport {
    map_left: f32,
    map_top: f32,
    map_w: f32,
    map_h: f32,
}

#[derive(Component)]
pub(super) enum FortuneMotion {
    MapLayer,
    Spotlight,
    Pawn(usize, f32, f32),
    PawnSprite(usize),
    PawnShadow(usize, f32),
    StepRing,
    StepDust(usize),
    StepBubble,
    HousePop(usize, usize, f32, f32),
    FlagWave(usize, usize, f32),
    RoadblockDrop(usize, usize, f32),
    RollButton,
    Die(usize, f32, f32),
    DieTrail(usize, usize, f32, f32),
    DiePip(usize, usize),
    DieShadow(usize, f32, f32),
    DieRing(usize, f32, f32),
    DieSpark(usize, f32, f32),
    DieBanner(f32, f32),
    Amount,
    Coin(usize),
    Spark(usize),
    Ambient(usize, usize),
    TrainSprite(f32),
    TurnVortex(f32, f32),
}

fn map_cover_rect(width: f32, height: f32) -> (f32, f32, f32, f32) {
    let cover = (width / MAP_W).max(height / MAP_H);
    let mw = MAP_W * cover;
    let mh = MAP_H * cover;
    let left = (width - mw) * 0.5;
    let top = (height - mh) * 0.5;
    (left, top, mw, mh)
}

fn spawn_mini_house_icon(parent: &mut ChildSpawnerCommands, color: Color) {
    parent
        .spawn(Node {
            width: Val::Px(12.),
            height: Val::Px(11.),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::End,
            ..default()
        })
        .with_children(|icon| {
            icon.spawn((
                Node {
                    width: Val::Px(6.),
                    height: Val::Px(2.),
                    ..default()
                },
                BackgroundColor(color),
            ));
            icon.spawn((
                Node {
                    width: Val::Px(11.),
                    height: Val::Px(3.),
                    ..default()
                },
                BackgroundColor(color),
                BorderRadius::top(Val::Px(2.)),
            ));
            icon.spawn((
                Node {
                    width: Val::Px(8.),
                    height: Val::Px(5.),
                    ..default()
                },
                BackgroundColor(color),
                BorderRadius::bottom(Val::Px(1.)),
            ));
        });
}

fn spawn_lightning_icon(parent: &mut ChildSpawnerCommands, color: Color) {
    parent
        .spawn(Node {
            width: Val::Px(11.),
            height: Val::Px(15.),
            ..default()
        })
        .with_children(|ico| {
            // Crisp upper-right slanted lightning bolt upper segment
            ico.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(3.5),
                    top: Val::Px(0.),
                    width: Val::Px(3.4),
                    height: Val::Px(8.5),
                    ..default()
                },
                BackgroundColor(color),
                BorderRadius::top(Val::Px(2.)),
                Transform::from_rotation(Quat::from_rotation_z(0.42)),
            ));
            // Horizontal zig bridge
            ico.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(1.5),
                    top: Val::Px(6.0),
                    width: Val::Px(8.0),
                    height: Val::Px(2.8),
                    ..default()
                },
                BackgroundColor(color),
            ));
            // Lower-left tapered lightning tip
            ico.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(4.2),
                    top: Val::Px(6.5),
                    width: Val::Px(3.0),
                    height: Val::Px(8.5),
                    ..default()
                },
                BackgroundColor(color),
                BorderRadius::bottom(Val::Px(2.)),
                Transform::from_rotation(Quat::from_rotation_z(0.42)),
            ));
        });
}

fn spawn_map_icon(parent: &mut ChildSpawnerCommands, color: Color) {
    parent
        .spawn(Node {
            width: Val::Px(13.),
            height: Val::Px(11.),
            column_gap: Val::Px(1.5),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|ico| {
            for dy in [0., 1.5, 0.] {
                ico.spawn((
                    Node {
                        width: Val::Px(3.3),
                        height: Val::Px(9.),
                        margin: UiRect::top(Val::Px(dy)),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderRadius::all(Val::Px(1.)),
                ));
            }
        });
}

fn spawn_top_pill(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    action: Action,
    bg: Color,
    border: Color,
    text_color: Color,
    label_text: impl Into<String>,
    icon_kind: u8,
) {
    parent
        .spawn((
            Button,
            ButtonTone(bg),
            action,
            Node {
                height: Val::Px(34.),
                padding: UiRect::horizontal(Val::Px(12.)),
                column_gap: Val::Px(6.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(2.)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(border),
            BorderRadius::all(Val::Px(17.)),
        ))
        .with_children(|btn| {
            match icon_kind {
                1 => label(btn, art, "←", 15., text_color),
                2 => spawn_lightning_icon(btn, text_color),
                3 => spawn_map_icon(btn, text_color),
                _ => {}
            }
            label(btn, art, label_text, 13.5, text_color);
        });
}

pub(super) fn fortune_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    let g = &s.fortune;
    let fa = &art.fortune;
    let (map_left, map_top, map_w, map_h) = map_cover_rect(width, height);
    let m = g.view_map;
    let map_scale = map_w / MAP_W;

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.24, 0.56, 0.72)),
        ))
        .with_children(|root| {
            // ================= 1. FULL-BLEED 16:9 2.5D TOWN WORLD LAYER =================
            root.spawn((
                FortuneViewport {
                    map_left,
                    map_top,
                    map_w,
                    map_h,
                },
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.),
                    top: Val::Px(0.),
                    width: Val::Px(width),
                    height: Val::Px(height),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|viewport| {
                viewport
                    .spawn((
                        FortuneMotion::MapLayer,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(map_left - g.pan.x),
                            top: Val::Px(map_top - g.pan.y),
                            width: Val::Px(map_w),
                            height: Val::Px(map_h),
                            ..default()
                        },
                        ImageNode::new(fa.maps[m].clone()),
                    ))
                    .with_children(|board| {
                        // A) Active player golden spotlight tile glow + upward warm light pillar
                        if g.player_maps[g.active] == m {
                            let sp = g.pawn_norm(g.active);
                            let sx = sp.x * map_w;
                            let sy = sp.y * map_h;
                            board
                                .spawn((
                                    FortuneMotion::Spotlight,
                                    ZIndex(5),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(sx - 44. * map_scale),
                                        top: Val::Px(sy - 88. * map_scale),
                                        width: Val::Px(88. * map_scale),
                                        height: Val::Px(112. * map_scale),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::End,
                                        flex_direction: FlexDirection::Column,
                                        ..default()
                                    },
                                ))
                                .with_children(|spot| {
                                    // Soft wide outer golden aura
                                    spot.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(6. * map_scale),
                                            top: Val::Px(2. * map_scale),
                                            width: Val::Px(76. * map_scale),
                                            height: Val::Px(90. * map_scale),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1.0, 0.93, 0.48, 0.22)),
                                        BorderRadius::all(Val::Px(32. * map_scale)),
                                    ));
                                    // Bright inner golden light pillar
                                    spot.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(18. * map_scale),
                                            top: Val::Px(12. * map_scale),
                                            width: Val::Px(52. * map_scale),
                                            height: Val::Px(78. * map_scale),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1.0, 0.95, 0.62, 0.34)),
                                        BorderRadius::all(Val::Px(22. * map_scale)),
                                    ));
                                    // Glowing golden tile halo ring
                                    spot.spawn((
                                        Node {
                                            width: Val::Px(74. * map_scale),
                                            height: Val::Px(42. * map_scale),
                                            border: UiRect::all(Val::Px(3.5 * map_scale)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1.0, 0.91, 0.44, 0.64)),
                                        BorderColor(Color::srgba(1.0, 0.98, 0.82, 0.96)),
                                        BorderRadius::all(Val::Px(20. * map_scale)),
                                    ));
                                });
                        }

                        // B) Owned 2.5D Isometric Houses (Lv.1-3) + Waving Colored Owner Flags on Outer Pads
                        for tile in 0..N {
                            if let (Some(owner), Some(pad)) =
                                (g.owners[m][tile], property_pad_norm(tile))
                            {
                                let lv = g.levels[m][tile].clamp(1, 3) as usize;
                                let px = pad.x * map_w;
                                let py = pad.y * map_h;
                                let sz = (66. + lv as f32 * 8.) * map_scale;
                                let base_top = py - sz * 0.78;
                                let z = (10 + (pad.y * 40.) as i32).clamp(10, 55);

                                board
                                    .spawn((
                                        FortuneMotion::HousePop(m, tile, base_top, sz),
                                        ZIndex(z),
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(px - sz * 0.5),
                                            top: Val::Px(base_top),
                                            width: Val::Px(sz),
                                            height: Val::Px(sz),
                                            ..default()
                                        },
                                        ImageNode::new(fa.houses[owner][lv - 1].clone()),
                                    ))
                                    .with_children(|house| {
                                        // Crisp flagpole + animated waving owner flag at roof peak
                                        house.spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Px(sz * 0.49),
                                                top: Val::Px(-8. * map_scale),
                                                width: Val::Px(2.2 * map_scale),
                                                height: Val::Px(20. * map_scale),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb(0.38, 0.24, 0.14)),
                                        ));
                                        house.spawn((
                                            FortuneMotion::FlagWave(m, tile, sz * 0.51),
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Px(sz * 0.51),
                                                top: Val::Px(-8. * map_scale),
                                                width: Val::Px(15. * map_scale),
                                                height: Val::Px(9. * map_scale),
                                                border: UiRect::all(Val::Px(1.)),
                                                ..default()
                                            },
                                            BackgroundColor(PLAYER_COLORS[owner]),
                                            BorderColor(Color::srgba(1., 1., 1., 0.65)),
                                            BorderRadius::right(Val::Px(3.)),
                                        ));
                                    });
                            }
                        }

                        // C) Wooden Red-White Roadblocks placed on road tiles
                        for tile in 0..N {
                            if g.roadblocks[m][tile] {
                                let norm = uv_to_norm(tile_uv(tile));
                                let rx = norm.x * map_w;
                                let ry = norm.y * map_h;
                                let rsz = 52. * map_scale;
                                let base_top = ry - rsz * 0.72;
                                let z = (12 + (norm.y * 40.) as i32).clamp(12, 58);
                                board.spawn((
                                    FortuneMotion::RoadblockDrop(m, tile, base_top),
                                    ZIndex(z),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(rx - rsz * 0.5),
                                        top: Val::Px(base_top),
                                        width: Val::Px(rsz),
                                        height: Val::Px(rsz),
                                        ..default()
                                    },
                                    ImageNode::new(fa.roadblock.clone()),
                                ));
                            }
                        }

                        // D) Decoupled Ground Contact Shadows + Landing Dust Ring/Puffs + 4 Iconic Chibi Characters
                        board.spawn((
                            FortuneMotion::StepRing,
                            ZIndex(13),
                            Node {
                                position_type: PositionType::Absolute,
                                display: Display::None,
                                width: Val::Px(36. * map_scale),
                                height: Val::Px(20. * map_scale),
                                border: UiRect::all(Val::Px(3. * map_scale)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1.0, 0.96, 0.80, 0.16)),
                            BorderColor(Color::srgba(1.0, 0.94, 0.64, 0.82)),
                            BorderRadius::all(Val::Px(30.)),
                        ));
                        for dk in 0..6 {
                            let dust_col = if dk % 2 == 0 {
                                Color::srgba(1.0, 0.96, 0.84, 0.88)
                            } else {
                                Color::srgba(1.0, 0.88, 0.42, 0.92)
                            };
                            board.spawn((
                                FortuneMotion::StepDust(dk),
                                ZIndex(14),
                                Node {
                                    position_type: PositionType::Absolute,
                                    display: Display::None,
                                    width: Val::Px(8. * map_scale),
                                    height: Val::Px(8. * map_scale),
                                    ..default()
                                },
                                BackgroundColor(dust_col),
                                BorderRadius::all(Val::Px(6.)),
                            ));
                        }

                        for p in 0..PLAYER_COUNT {
                            if g.player_maps[p] != m {
                                continue;
                            }
                            let norm = g.pawn_norm(p);
                            let px = norm.x * map_w;
                            let py = norm.y * map_h;
                            let cw = 78. * map_scale;
                            let ch = 84. * map_scale;
                            let z = (16 + (norm.y * 40.) as i32 + if p == g.active { 6 } else { 0 })
                                .clamp(16, 68);
                            // Ground-pinned contact shadow (shrinks & fades when character hops high!)
                            board.spawn((
                                FortuneMotion::PawnShadow(p, cw),
                                ZIndex(15),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(px - cw * 0.28),
                                    top: Val::Px(py - 2. * map_scale),
                                    width: Val::Px(cw * 0.56),
                                    height: Val::Px(13. * map_scale),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.08, 0.06, 0.04, 0.34)),
                                BorderRadius::all(Val::Px(12. * map_scale)),
                            ));
                            board
                                .spawn((
                                    FortuneMotion::Pawn(p, cw, ch),
                                    ZIndex(z),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(px - cw * 0.5),
                                        top: Val::Px(py - ch * 0.84),
                                        width: Val::Px(cw),
                                        height: Val::Px(ch),
                                        ..default()
                                    },
                                ))
                                .with_children(|slot| {
                                    let mut img = ImageNode::new(fa.chars[p].clone());
                                    img.flip_x = g.facing_left[p];
                                    slot.spawn((
                                        FortuneMotion::PawnSprite(p),
                                        Node {
                                            width: Val::Percent(100.),
                                            height: Val::Percent(100.),
                                            ..default()
                                        },
                                        img,
                                    ));
                                });
                        }

                        // Overhead Remaining Steps Countdown Bubble during Phase::Moving
                        if g.phase == Phase::Moving
                            && g.steps > 0
                            && g.player_maps[g.active] == m
                        {
                            board
                                .spawn((
                                    FortuneMotion::StepBubble,
                                    ZIndex(71),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        width: Val::Px(30. * map_scale),
                                        height: Val::Px(30. * map_scale),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(Val::Px(2.5)),
                                        ..default()
                                    },
                                    BackgroundColor(PLAYER_COLORS[g.active]),
                                    BorderColor(Color::srgb(1.0, 0.96, 0.78)),
                                    BorderRadius::all(Val::Px(15. * map_scale)),
                                ))
                                .with_children(|bub| {
                                    label(bub, art, format!("{}", g.steps), 15., Color::WHITE);
                                });
                        }

                        // E) Turnaround 360° Vortex Ring
                        board.spawn((
                            FortuneMotion::TurnVortex(map_w, map_h),
                            ZIndex(70),
                            Node {
                                position_type: PositionType::Absolute,
                                display: Display::None,
                                width: Val::Px(74. * map_scale),
                                height: Val::Px(46. * map_scale),
                                border: UiRect::all(Val::Px(4. * map_scale)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.22, 0.74, 0.98, 0.16)),
                            BorderColor(Color::srgb(0.98, 0.82, 0.20)),
                            BorderRadius::all(Val::Px(36. * map_scale)),
                        ));

                        // F) Map-Specific Ambient Weather Particles (Sakura / Snow / Lanterns / Glints)
                        for i in 0..14 {
                            let (pw, ph, col, rad) = match m {
                                1 => (7., 4.5, Color::srgba(1.0, 0.72, 0.84, 0.85), 4.), // Sakura petals
                                2 => (5.5, 5.5, Color::srgba(1.0, 1.0, 1.0, 0.88), 4.),  // Snowflakes
                                4 => (8., 11., Color::srgba(1.0, 0.62, 0.20, 0.86), 3.), // Sky lanterns
                                _ => (5., 5., Color::srgba(1.0, 0.96, 0.76, 0.55), 4.),  // Harbor/Tropical glints
                            };
                            board.spawn((
                                FortuneMotion::Ambient(i, m),
                                ZIndex(72),
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: Val::Px(pw * map_scale),
                                    height: Val::Px(ph * map_scale),
                                    ..default()
                                },
                                BackgroundColor(col),
                                BorderRadius::all(Val::Px(rad * map_scale)),
                            ));
                        }

                        // G) 10 Parabolic Flying Gold Coins (prop_coin.png!)
                        for i in 0..10 {
                            board.spawn((
                                FortuneMotion::Coin(i),
                                ZIndex(76),
                                Node {
                                    position_type: PositionType::Absolute,
                                    display: Display::None,
                                    width: Val::Px(22. * map_scale),
                                    height: Val::Px(22. * map_scale),
                                    ..default()
                                },
                                ImageNode::new(fa.coin.clone()),
                            ));
                        }

                        // H) 18 Confetti & Celebration Sparks
                        let spark_cols = [
                            Color::srgb(0.96, 0.34, 0.30),
                            Color::srgb(1.0, 0.82, 0.22),
                            Color::srgb(0.28, 0.74, 0.96),
                            Color::srgb(0.38, 0.82, 0.42),
                        ];
                        for i in 0..18 {
                            board.spawn((
                                FortuneMotion::Spark(i),
                                ZIndex(77),
                                Node {
                                    position_type: PositionType::Absolute,
                                    display: Display::None,
                                    width: Val::Px(7. * map_scale),
                                    height: Val::Px(10. * map_scale),
                                    ..default()
                                },
                                BackgroundColor(spark_cols[i % 4]),
                                BorderRadius::all(Val::Px(3.)),
                            ));
                        }

                        // I) Floating Cash Delta Popup (+$250 / -$180)
                        board
                            .spawn((
                                FortuneMotion::Amount,
                                ZIndex(78),
                                Node {
                                    position_type: PositionType::Absolute,
                                    display: Display::None,
                                    padding: UiRect::axes(Val::Px(10.), Val::Px(4.)),
                                    border: UiRect::all(Val::Px(2.)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.18, 0.11, 0.06, 0.90)),
                                BorderColor(Color::srgb(0.98, 0.82, 0.34)),
                                BorderRadius::all(Val::Px(14.)),
                            ))
                            .with_children(|p| {
                                let txt = if g.coin_delta >= 0 {
                                    format!("+{}", format_money(g.coin_delta))
                                } else {
                                    format_money(g.coin_delta)
                                };
                                let col = if g.coin_delta >= 0 {
                                    Color::srgb(0.54, 0.96, 0.58)
                                } else {
                                    Color::srgb(1.0, 0.56, 0.50)
                                };
                                label(p, art, txt, 16., col);
                            });

                        // J) Twin 3D Launching, Bouncing & Tumbling Dice Overlay (Phase::Rolling)
                        let dcx = map_w * 0.50;
                        let dcy = map_h * 0.46;
                        // Per-die dynamic shadows + expanding bounce shockwave rings + ghost motion trails
                        for die_idx in 0..2 {
                            board.spawn((
                                FortuneMotion::DieShadow(die_idx, dcx, dcy),
                                ZIndex(79),
                                Node {
                                    position_type: PositionType::Absolute,
                                    display: Display::None,
                                    width: Val::Px(54. * map_scale),
                                    height: Val::Px(18. * map_scale),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.06, 0.06, 0.08, 0.34)),
                                BorderRadius::all(Val::Px(30.)),
                            ));
                            board.spawn((
                                FortuneMotion::DieRing(die_idx, dcx, dcy),
                                ZIndex(80),
                                Node {
                                    position_type: PositionType::Absolute,
                                    display: Display::None,
                                    width: Val::Px(54. * map_scale),
                                    height: Val::Px(28. * map_scale),
                                    border: UiRect::all(Val::Px(3.5 * map_scale)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(1.0, 0.94, 0.62, 0.14)),
                                BorderColor(Color::srgba(1.0, 0.92, 0.46, 0.85)),
                                BorderRadius::all(Val::Px(40.)),
                            ));
                            for trail_k in 0..3 {
                                let tsz = (50. - trail_k as f32 * 6.) * map_scale;
                                board.spawn((
                                    FortuneMotion::DieTrail(die_idx, trail_k, dcx, dcy),
                                    ZIndex(80),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        display: Display::None,
                                        width: Val::Px(tsz),
                                        height: Val::Px(tsz),
                                        border: UiRect::all(Val::Px(2.)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(
                                        1.0,
                                        0.96,
                                        0.84,
                                        0.34 - trail_k as f32 * 0.09,
                                    )),
                                    BorderColor(Color::srgba(
                                        1.0,
                                        0.86,
                                        0.36,
                                        0.40 - trail_k as f32 * 0.10,
                                    )),
                                    BorderRadius::all(Val::Px(12. * map_scale)),
                                ));
                            }
                        }
                        // Landing starburst sparks radiating from settled dice
                        let dice_spark_cols = [
                            Color::srgb(1.0, 0.88, 0.28),
                            Color::srgb(1.0, 0.46, 0.34),
                            Color::srgb(1.0, 0.98, 0.82),
                            Color::srgb(0.36, 0.82, 1.0),
                        ];
                        for sk in 0..12 {
                            board.spawn((
                                FortuneMotion::DieSpark(sk, dcx, dcy),
                                ZIndex(81),
                                Node {
                                    position_type: PositionType::Absolute,
                                    display: Display::None,
                                    width: Val::Px(9. * map_scale),
                                    height: Val::Px(9. * map_scale),
                                    ..default()
                                },
                                BackgroundColor(dice_spark_cols[sk % 4]),
                                BorderRadius::all(Val::Px(5.)),
                            ));
                        }
                        // Two chunky 3D-beveled glossy white dice
                        for die_idx in 0..2 {
                            let dsz = 58. * map_scale;
                            board
                                .spawn((
                                    FortuneMotion::Die(die_idx, dcx, dcy),
                                    ZIndex(82),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        display: Display::None,
                                        width: Val::Px(dsz),
                                        height: Val::Px(dsz),
                                        border: UiRect {
                                            left: Val::Px(2. * map_scale),
                                            right: Val::Px(3.5 * map_scale),
                                            top: Val::Px(2. * map_scale),
                                            bottom: Val::Px(8. * map_scale),
                                        },
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.99, 0.98, 0.95)),
                                    BorderColor(Color::srgb(0.74, 0.77, 0.83)),
                                    BorderRadius::all(Val::Px(14. * map_scale)),
                                ))
                                .with_children(|die| {
                                    // Subtle top glossy sheen strip for 3D ivory-ceramic polish
                                    die.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(6. * map_scale),
                                            right: Val::Px(6. * map_scale),
                                            top: Val::Px(3. * map_scale),
                                            height: Val::Px(7. * map_scale),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.72)),
                                        BorderRadius::all(Val::Px(4.)),
                                    ));
                                    for pip in 0..9 {
                                        let px = (9.5 + (pip % 3) as f32 * 13.5) * map_scale;
                                        let py = (7.5 + (pip / 3) as f32 * 13.5) * map_scale;
                                        die.spawn((
                                            FortuneMotion::DiePip(die_idx, pip),
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Px(px),
                                                top: Val::Px(py),
                                                width: Val::Px(9. * map_scale),
                                                height: Val::Px(9. * map_scale),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb(0.14, 0.18, 0.24)),
                                            BorderRadius::all(Val::Px(7.)),
                                        ));
                                    }
                                });
                        }
                        let banner_text = if g.remote_locked {
                            format!("遥控 {} 点!", g.die1)
                        } else if g.die2 > 0 && g.die1 == g.die2 {
                            format!("双{} · {} 点!", g.die1, g.die1 + g.die2)
                        } else {
                            format!("{} 点!", g.die1 + g.die2)
                        };
                        board
                            .spawn((
                                FortuneMotion::DieBanner(dcx, dcy),
                                ZIndex(83),
                                Node {
                                    position_type: PositionType::Absolute,
                                    display: Display::None,
                                    padding: UiRect::axes(Val::Px(15.), Val::Px(5.)),
                                    border: UiRect::all(Val::Px(2.5)),
                                    ..default()
                                },
                                BackgroundColor(if g.remote_locked {
                                    Color::srgb(0.18, 0.48, 0.88)
                                } else {
                                    Color::srgb(0.86, 0.23, 0.18)
                                }),
                                BorderColor(Color::srgb(0.99, 0.87, 0.38)),
                                BorderRadius::all(Val::Px(16.)),
                            ))
                            .with_children(|b| {
                                label(b, art, banner_text, 16.5, Color::WHITE);
                            });
                    });
            });

            // ================= 2. TOP-LEFT GLOSSY CREAM PILLS (EXACT v3 LAYOUT) =================
            root.spawn((
                ZIndex(90),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(16.),
                    top: Val::Px(14.),
                    column_gap: Val::Px(9.),
                    align_items: AlignItems::Center,
                    ..row()
                },
            ))
            .with_children(|bar| {
                let cream = Color::srgb(0.99, 0.96, 0.88);
                let cream_edge = Color::srgb(0.82, 0.72, 0.56);
                let ink = Color::srgb(0.30, 0.20, 0.11);
                spawn_top_pill(bar, art, Action::Library, cream, cream_edge, ink, "游戏库", 1);

                let speed_bg = if g.speed_2x {
                    Color::srgb(0.99, 0.83, 0.34)
                } else {
                    cream
                };
                let speed_edge = if g.speed_2x {
                    Color::srgb(0.98, 0.94, 0.68)
                } else {
                    cream_edge
                };
                spawn_top_pill(
                    bar,
                    art,
                    Action::FortuneSpeed,
                    speed_bg,
                    speed_edge,
                    ink,
                    if g.speed_2x { "2×加速中" } else { "2×加速" },
                    2,
                );
                spawn_top_pill(
                    bar,
                    art,
                    Action::FortuneMapCycle,
                    cream,
                    cream_edge,
                    ink,
                    format!("{} {}/{}", CITY_SHORTS[m], m + 1, MAP_COUNT),
                    3,
                );
            });

            // Subtle Top-Center Event Toast (only shown while fresh, never blocks tiles on showcase)
            if g.toast_age < 3.4 && !g.message.is_empty() {
                root.spawn((
                    ZIndex(91),
                    Node {
                        position_type: PositionType::Absolute,
                        top: Val::Px(15.),
                        left: Val::Px(width * 0.34),
                        right: Val::Px(width * 0.22),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                ))
                .with_children(|wrap| {
                    wrap.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(14.), Val::Px(5.)),
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.18, 0.11, 0.06, 0.86)),
                        BorderColor(Color::srgb(0.95, 0.78, 0.36)),
                        BorderRadius::all(Val::Px(15.)),
                    ))
                    .with_children(|pill| {
                        label(pill, art, &g.message, 12.5, Color::srgb(1.0, 0.96, 0.84));
                    });
                });
            }

            // ================= 3. RIGHT-SIDE VERTICAL 4-PLAYER PORTRAIT RAIL (EXACT v3) =================
            root.spawn((
                ZIndex(90),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(0.),
                    top: Val::Px(66.),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::End,
                    row_gap: Val::Px(8.),
                    ..default()
                },
            ))
            .with_children(|rail| {
                for player in 0..PLAYER_COUNT {
                    let is_active = player == g.active;
                    let card_w = if is_active { 162. } else { 144. };
                    let card_h = if is_active { 66. } else { 60. };
                    let port_sz = if is_active { 48. } else { 44. };
                    let border_col = if is_active {
                        Color::srgb(1.0, 0.94, 0.68)
                    } else {
                        PLAYER_LIGHT_BORDERS[player]
                    };

                    // Outer soft golden halo wrapper on active player
                    rail.spawn((
                        Node {
                            width: Val::Px(card_w),
                            height: Val::Px(card_h),
                            padding: UiRect {
                                left: Val::Px(7.),
                                right: Val::Px(10.),
                                top: Val::Px(4.),
                                bottom: Val::Px(4.),
                            },
                            column_gap: Val::Px(7.),
                            align_items: AlignItems::Center,
                            border: UiRect {
                                left: Val::Px(if is_active { 3.5 } else { 2. }),
                                top: Val::Px(if is_active { 3.5 } else { 2. }),
                                bottom: Val::Px(if is_active { 3.5 } else { 2. }),
                                right: Val::Px(0.),
                            },
                            ..row()
                        },
                        BackgroundColor(PLAYER_COLORS[player]),
                        BorderColor(border_col),
                        BorderRadius::left(Val::Px(33.)),
                    ))
                    .with_children(|card| {
                        // Circular illustrated portrait
                        card.spawn((
                            Node {
                                width: Val::Px(port_sz),
                                height: Val::Px(port_sz),
                                ..default()
                            },
                            ImageNode::new(fa.portraits[player].clone()),
                        ));
                        // Name + Cash + House count column
                        card.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::Center,
                            row_gap: Val::Px(1.),
                            ..default()
                        })
                        .with_children(|info| {
                            info.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(4.),
                                ..row()
                            })
                            .with_children(|top_row| {
                                label(top_row, art, PLAYER_NAMES[player], 13., Color::WHITE);
                                if g.player_maps[player] != m {
                                    top_row
                                        .spawn((
                                            Node {
                                                padding: UiRect::axes(Val::Px(4.), Val::Px(1.)),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(0.10, 0.08, 0.05, 0.42)),
                                            BorderRadius::all(Val::Px(6.)),
                                        ))
                                        .with_children(|tag| {
                                            label(
                                                tag,
                                                art,
                                                CITY_SHORTS[g.player_maps[player]],
                                                9.,
                                                Color::srgb(1.0, 0.94, 0.72),
                                            );
                                        });
                                }
                            });
                            label(
                                info,
                                art,
                                format_money(g.cash[player]),
                                13.5,
                                Color::srgb(1.0, 0.98, 0.88),
                            );
                            info.spawn(Node {
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(4.),
                                ..row()
                            })
                            .with_children(|hrow| {
                                spawn_mini_house_icon(hrow, Color::WHITE);
                                label(
                                    hrow,
                                    art,
                                    format!("{}", g.house_count(player)),
                                    12.,
                                    Color::WHITE,
                                );
                            });
                        });
                    });
                }
            });

            // ================= 4. BOTTOM-LEFT FANNED 3 ITEM CARDS (EXACT v3) =================
            if g.remote_picker_open && g.active == 0 && g.phase == Phase::Ready {
                root.spawn((
                    ZIndex(96),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(16.),
                        bottom: Val::Px(118.),
                        padding: UiRect::axes(Val::Px(10.), Val::Px(7.)),
                        column_gap: Val::Px(6.),
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(2.5)),
                        ..row()
                    },
                    BackgroundColor(Color::srgb(0.99, 0.96, 0.87)),
                    BorderColor(Color::srgb(0.24, 0.54, 0.88)),
                    BorderRadius::all(Val::Px(16.)),
                ))
                .with_children(|pop| {
                    label(pop, art, "遥控点数:", 12., Color::srgb(0.16, 0.34, 0.58));
                    for num in 1_u8..=6 {
                        pop.spawn((
                            Button,
                            ButtonTone(Color::srgb(0.24, 0.54, 0.88)),
                            Action::FortuneRemotePick(num),
                            Node {
                                width: Val::Px(28.),
                                height: Val::Px(28.),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.24, 0.54, 0.88)),
                            BorderRadius::all(Val::Px(8.)),
                        ))
                        .with_children(|b| label(b, art, format!("{}", num), 14., Color::WHITE));
                    }
                });
            }

            let card_actions = [
                Action::FortuneCardRemote,
                Action::FortuneCardBarrier,
                Action::FortuneCardTurn,
            ];
            let card_angles = [-0.09_f32, 0.0, 0.09];
            let card_x = [16., 95., 174.];
            let card_bottom = [6., 10., 5.];
            let badge_cols = [
                Color::srgb(0.18, 0.49, 0.85),
                Color::srgb(0.86, 0.43, 0.15),
                Color::srgb(0.84, 0.61, 0.10),
            ];
            for idx in 0..3 {
                let count = g.cards[0][idx];
                let can_use = g.active == 0 && g.phase == Phase::Ready && count > 0;
                let tint = if can_use {
                    Color::WHITE
                } else {
                    Color::srgba(0.82, 0.82, 0.82, 0.90)
                };
                root.spawn((
                    Button,
                    ButtonTone(Color::NONE),
                    card_actions[idx],
                    ZIndex(90 + idx as i32),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(card_x[idx]),
                        bottom: Val::Px(card_bottom[idx]),
                        width: Val::Px(80.),
                        height: Val::Px(106.),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::End,
                        padding: UiRect::bottom(Val::Px(14.5)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    ImageNode::new(fa.cards[idx].clone()).with_color(tint),
                    Transform::from_rotation(Quat::from_rotation_z(card_angles[idx])),
                ))
                .with_children(|card| {
                    // Crisp CJK card title inside the blank cream lower strip
                    label(card, art, CARD_NAMES[idx], 11.5, Color::srgb(0.22, 0.16, 0.10));
                    // Compact count badge top-right
                    card.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(-4.),
                            right: Val::Px(-3.),
                            padding: UiRect::axes(Val::Px(5.), Val::Px(1.)),
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(if count > 0 {
                            badge_cols[idx]
                        } else {
                            Color::srgb(0.45, 0.45, 0.48)
                        }),
                        BorderColor(Color::WHITE),
                        BorderRadius::all(Val::Px(9.)),
                    ))
                    .with_children(|b| label(b, art, format!("×{}", count), 9.5, Color::WHITE));
                });
            }

            // ================= 5. BOTTOM-RIGHT AUTO SWITCH & GIANT 3D ROLL BUTTON =================
            // AUTO pill switch (matching confirmed v3 bottom-right)
            root.spawn((
                Button,
                ButtonTone(if g.auto_play {
                    Color::srgb(0.26, 0.68, 0.36)
                } else {
                    Color::srgb(0.87, 0.64, 0.27)
                }),
                Action::FortuneAuto,
                ZIndex(92),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(144.),
                    bottom: Val::Px(22.),
                    width: Val::Px(70.),
                    height: Val::Px(26.),
                    padding: UiRect::horizontal(Val::Px(6.)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    border: UiRect::all(Val::Px(2.)),
                    ..row()
                },
                BackgroundColor(if g.auto_play {
                    Color::srgb(0.26, 0.68, 0.36)
                } else {
                    Color::srgb(0.87, 0.64, 0.27)
                }),
                BorderColor(Color::srgb(1.0, 0.94, 0.76)),
                BorderRadius::all(Val::Px(13.)),
            ))
            .with_children(|sw| {
                if g.auto_play {
                    sw.spawn((
                        Node {
                            width: Val::Px(15.),
                            height: Val::Px(15.),
                            ..default()
                        },
                        BackgroundColor(Color::WHITE),
                        BorderRadius::all(Val::Px(8.)),
                    ));
                    label(sw, art, "AUTO", 10.5, Color::WHITE);
                } else {
                    label(sw, art, "AUTO", 10.5, Color::srgb(0.32, 0.19, 0.06));
                    sw.spawn((
                        Node {
                            width: Val::Px(15.),
                            height: Val::Px(15.),
                            ..default()
                        },
                        BackgroundColor(Color::WHITE),
                        BorderRadius::all(Val::Px(8.)),
                    ));
                }
            });

            // Giant glossy 3D red-and-gold circular double-dice "掷骰子" button!
            let roll_ready = g.active == 0 && g.phase == Phase::Ready;
            root.spawn((
                Button,
                ButtonTone(Color::NONE),
                Action::FortuneRoll,
                FortuneMotion::RollButton,
                ZIndex(93),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(16.),
                    bottom: Val::Px(10.),
                    width: Val::Px(120.),
                    height: Val::Px(120.),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::End,
                    padding: UiRect::bottom(Val::Px(28.)),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                ImageNode::new(fa.roll_btn.clone()).with_color(if roll_ready {
                    Color::WHITE
                } else {
                    Color::srgba(0.88, 0.88, 0.88, 0.94)
                }),
            ))
            .with_children(|btn| {
                label(
                    btn,
                    art,
                    "掷骰子",
                    19.,
                    Color::srgb(1.0, 0.97, 0.86),
                );
            });

            // ================= 6. CONTEXTUAL INTERACTIVE POPUPS =================
            // A) Buy / Upgrade Property Choice Card
            if g.phase == Phase::Choice && g.active == 0 && !g.auto_play {
                let tile = g.positions[0];
                let cm = g.player_maps[0];
                let is_upgrade = g.owners[cm][tile] == Some(0);
                let lv = g.levels[cm][tile];
                let cost = if is_upgrade {
                    upgrade_cost(cm, lv)
                } else {
                    tile_price(cm, tile)
                };
                let next_lv = if is_upgrade { lv + 1 } else { 1 };
                let rent_after = tile_rent(cm, next_lv);
                spawn_bottom_modal(root, art, width, |box_ui| {
                    box_ui
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.),
                            ..default()
                        })
                        .with_children(|txt| {
                            label(
                                txt,
                                art,
                                format!("{} · {}", CITY_SHORTS[cm], CITY_STREETS[cm][tile]),
                                15.,
                                Color::srgb(0.28, 0.17, 0.08),
                            );
                            label(
                                txt,
                                art,
                                format!(
                                    "{}：{}  (Lv.{} 租金 {})",
                                    if is_upgrade { "升级豪宅" } else { "买地建房" },
                                    format_money(cost),
                                    next_lv,
                                    format_money(rent_after)
                                ),
                                12.,
                                Color::srgb(0.50, 0.34, 0.17),
                            );
                        });
                    spawn_modal_btn(
                        box_ui,
                        art,
                        if is_upgrade { "升级建筑" } else { "购买建房" },
                        Action::FortuneBuy,
                        Color::srgb(0.24, 0.68, 0.34),
                        Color::WHITE,
                    );
                    spawn_modal_btn(
                        box_ui,
                        art,
                        "暂不",
                        Action::FortuneSkip,
                        Color::srgb(0.92, 0.87, 0.76),
                        Color::srgb(0.35, 0.24, 0.14),
                    );
                });
            }

            // B) Cross-City Steam Train Travel Choice Card (Option 1!)
            if g.phase == Phase::TravelChoice && g.active == 0 && !g.auto_play {
                let dest = g.travel_dest_map;
                spawn_bottom_modal(root, art, width, |box_ui| {
                    box_ui
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.),
                            ..default()
                        })
                        .with_children(|txt| {
                            label(
                                txt,
                                art,
                                format!("跨城车站 · 前往「{}」？", CITY_NAMES[dest]),
                                15.,
                                Color::srgb(0.28, 0.17, 0.08),
                            );
                            label(
                                txt,
                                art,
                                "全地图房产与过路费互通，随时可乘车环游五城！",
                                11.5,
                                Color::srgb(0.50, 0.34, 0.17),
                            );
                        });
                    spawn_modal_btn(
                        box_ui,
                        art,
                        format!("出发去{}", CITY_SHORTS[dest]),
                        Action::FortuneTravelGo,
                        Color::srgb(0.86, 0.32, 0.22),
                        Color::WHITE,
                    );
                    spawn_modal_btn(
                        box_ui,
                        art,
                        "留在本城",
                        Action::FortuneTravelStay,
                        Color::srgb(0.92, 0.87, 0.76),
                        Color::srgb(0.35, 0.24, 0.14),
                    );
                });
            }

            // C) Card Shop Modal (道具商店)
            if g.phase == Phase::Shop && g.active == 0 && !g.auto_play {
                spawn_bottom_modal(root, art, width, |box_ui| {
                    label(box_ui, art, "道具店:", 14., Color::srgb(0.32, 0.18, 0.08));
                    for idx in 0..3 {
                        let afford = g.cash[0] >= CARD_PRICES[idx];
                        spawn_modal_btn(
                            box_ui,
                            art,
                            format!("{} ${}", CARD_NAMES[idx], CARD_PRICES[idx]),
                            Action::FortuneShopBuy(idx as u8),
                            if afford {
                                badge_cols[idx]
                            } else {
                                Color::srgb(0.62, 0.60, 0.56)
                            },
                            Color::WHITE,
                        );
                    }
                    spawn_modal_btn(
                        box_ui,
                        art,
                        "离开",
                        Action::FortuneShopBuy(99),
                        Color::srgb(0.92, 0.87, 0.76),
                        Color::srgb(0.35, 0.24, 0.14),
                    );
                });
            }

            // D) Chance / Fate Event Card Modal
            if g.phase == Phase::ChanceModal {
                root.spawn((
                    ZIndex(98),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        top: Val::Px(0.),
                        width: Val::Px(width),
                        height: Val::Px(height),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.04, 0.03, 0.42)),
                ))
                .with_children(|scrim| {
                    scrim
                        .spawn((
                            Node {
                                width: Val::Px(300.),
                                padding: UiRect::all(Val::Px(18.)),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(10.),
                                border: UiRect::all(Val::Px(3.5)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.99, 0.96, 0.86)),
                            BorderColor(Color::srgb(0.94, 0.74, 0.22)),
                            BorderRadius::all(Val::Px(22.)),
                        ))
                        .with_children(|card| {
                            card.spawn((
                                Node {
                                    padding: UiRect::axes(Val::Px(12.), Val::Px(3.)),
                                    ..default()
                                },
                                BackgroundColor(if g.chance_is_fate {
                                    Color::srgb(0.84, 0.30, 0.26)
                                } else {
                                    Color::srgb(0.22, 0.52, 0.86)
                                }),
                                BorderRadius::all(Val::Px(12.)),
                            ))
                            .with_children(|tag| {
                                label(
                                    tag,
                                    art,
                                    if g.chance_is_fate {
                                        "命运卡"
                                    } else {
                                        "机会卡"
                                    },
                                    12.,
                                    Color::WHITE,
                                );
                            });
                            label(card, art, &g.chance_title, 18., Color::srgb(0.28, 0.16, 0.08));
                            label(card, art, &g.chance_desc, 13., Color::srgb(0.46, 0.30, 0.16));
                            spawn_modal_btn(
                                card,
                                art,
                                "收下好运",
                                Action::FortuneChanceAck,
                                Color::srgb(0.88, 0.28, 0.20),
                                Color::WHITE,
                            );
                        });
                });
            }

            // E) Animated Steam Train Cross-City Transition Overlay!
            if g.phase == Phase::Traveling {
                root.spawn((
                    ZIndex(97),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        top: Val::Px(height * 0.34),
                        width: Val::Px(width),
                        height: Val::Px(148.),
                        padding: UiRect::top(Val::Px(12.)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Start,
                        flex_direction: FlexDirection::Column,
                        border: UiRect::vertical(Val::Px(3.5)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.14, 0.10, 0.07, 0.84)),
                    BorderColor(Color::srgb(0.96, 0.78, 0.30)),
                ))
                .with_children(|ribbon| {
                    label(
                        ribbon,
                        art,
                        format!(
                            "跨城专列出发 · 下一站：{}",
                            CITY_NAMES[g.travel_dest_map]
                        ),
                        18.,
                        Color::srgb(1.0, 0.94, 0.70),
                    );
                    ribbon.spawn((
                        FortuneMotion::TrainSprite(width),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(-180.),
                            bottom: Val::Px(6.),
                            width: Val::Px(170.),
                            height: Val::Px(102.),
                            ..default()
                        },
                        ImageNode::new(fa.train.clone()),
                    ));
                });
            }

            // F) Final World Tycoon Ranking Overlay
            if g.phase == Phase::Finished {
                let mut order: [usize; PLAYER_COUNT] = [0, 1, 2, 3];
                order.sort_by_key(|&p| std::cmp::Reverse(g.wealth(p)));
                root.spawn((
                    ZIndex(99),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        top: Val::Px(0.),
                        width: Val::Px(width),
                        height: Val::Px(height),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.05, 0.04, 0.03, 0.55)),
                ))
                .with_children(|scrim| {
                    scrim
                        .spawn((
                            Node {
                                width: Val::Px(370.),
                                padding: UiRect::all(Val::Px(18.)),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(8.),
                                border: UiRect::all(Val::Px(3.5)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.99, 0.96, 0.87)),
                            BorderColor(Color::srgb(0.94, 0.74, 0.22)),
                            BorderRadius::all(Val::Px(22.)),
                        ))
                        .with_children(|panel| {
                            label(
                                panel,
                                art,
                                format!("五城首富：{}！", PLAYER_NAMES[order[0]]),
                                20.,
                                Color::srgb(0.76, 0.22, 0.14),
                            );
                            for (rank, &p) in order.iter().enumerate() {
                                panel
                                    .spawn((
                                        Node {
                                            width: Val::Percent(100.),
                                            padding: UiRect::axes(Val::Px(10.), Val::Px(5.)),
                                            justify_content: JustifyContent::SpaceBetween,
                                            align_items: AlignItems::Center,
                                            border: UiRect::all(Val::Px(1.5)),
                                            ..row()
                                        },
                                        BackgroundColor(PLAYER_COLORS[p]),
                                        BorderColor(PLAYER_DARK_BORDERS[p]),
                                        BorderRadius::all(Val::Px(12.)),
                                    ))
                                    .with_children(|r| {
                                        label(
                                            r,
                                            art,
                                            format!("#{}  {}", rank + 1, PLAYER_NAMES[p]),
                                            14.,
                                            Color::WHITE,
                                        );
                                        label(
                                            r,
                                            art,
                                            format!(
                                                "总资产 {}  ({}房)",
                                                format_money(g.wealth(p)),
                                                g.house_count(p)
                                            ),
                                            13.,
                                            Color::srgb(1.0, 0.96, 0.82),
                                        );
                                    });
                            }
                            spawn_modal_btn(
                                panel,
                                art,
                                "再玩一局",
                                Action::FortuneReset,
                                Color::srgb(0.24, 0.68, 0.34),
                                Color::WHITE,
                            );
                        });
                });
            }
        });
}

fn spawn_bottom_modal(
    root: &mut ChildSpawnerCommands,
    _art: &Art,
    width: f32,
    content: impl FnOnce(&mut ChildSpawnerCommands),
) {
    root.spawn((
        ZIndex(95),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(16.),
            left: Val::Px(width * 0.24),
            right: Val::Px(width * 0.22),
            justify_content: JustifyContent::Center,
            ..default()
        },
    ))
    .with_children(|wrap| {
        wrap.spawn((
            Node {
                padding: UiRect::axes(Val::Px(14.), Val::Px(10.)),
                column_gap: Val::Px(10.),
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.5)),
                ..row()
            },
            BackgroundColor(Color::srgb(0.99, 0.96, 0.88)),
            BorderColor(Color::srgb(0.86, 0.65, 0.24)),
            BorderRadius::all(Val::Px(18.)),
        ))
        .with_children(content);
    });
}

fn spawn_modal_btn(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    action: Action,
    bg: Color,
    fg: Color,
) {
    parent
        .spawn((
            Button,
            ButtonTone(bg),
            action,
            Node {
                padding: UiRect::axes(Val::Px(14.), Val::Px(8.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(Color::srgba(1., 1., 1., 0.45)),
            BorderRadius::all(Val::Px(12.)),
        ))
        .with_children(|b| label(b, art, text, 13.5, fg));
}

fn pan_limit(view: Vec2, board_size: Vec2) -> Vec2 {
    (board_size - view).max(Vec2::ZERO)
}

pub(super) fn fortune_camera(
    time: Res<Time>,
    windows: Query<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    viewport: Query<(&FortuneViewport, &ComputedNode, &GlobalTransform)>,
    mut last: Local<Option<Vec2>>,
    mut s: ResMut<Session>,
) {
    if s.mode != GameMode::Fortune || s.library_open || s.help_open {
        *last = None;
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((vp, node, transform)) = viewport.single() else {
        return;
    };
    let factor = window.scale_factor() * scale.0;
    let view = node.size() / factor;
    if view.x <= 0. || view.y <= 0. {
        return;
    }
    let board_size = Vec2::new(vp.map_w, vp.map_h);
    let max_pan = pan_limit(view, board_size) * 0.5;
    let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
    let pressed =
        mouse.just_pressed(MouseButton::Left) || touches.iter_just_pressed().next().is_some();
    let held = mouse.pressed(MouseButton::Left) || touches.iter().next().is_some();
    let pt = touches
        .iter()
        .next()
        .map(|t| t.position())
        .or_else(|| window.cursor_position())
        .map(|p| p * window.scale_factor());
    let cancelled = touches.iter_just_canceled().next().is_some();
    if !held || cancelled {
        *last = None;
    } else if let Some(pt) = pt {
        if pressed && rect.contains(pt) {
            *last = Some(pt);
            s.fortune.follow = false;
        }
        if let Some(old) = *last {
            s.fortune.pan = (s.fortune.pan - (pt - old) / factor).clamp(-max_pan, max_pan);
            *last = Some(pt);
        }
    }
    if s.fortune.follow && last.is_none() {
        s.fortune.pan = s
            .fortune
            .pan
            .lerp(Vec2::ZERO, 1. - (-time.delta_secs() * 8.).exp());
    }
    s.fortune.pan = s.fortune.pan.clamp(-max_pan, max_pan);
}

fn bounce_out(t: f32) -> f32 {
    let n = 7.5625;
    let d = 2.75;
    if t < 1. / d {
        n * t * t
    } else if t < 2. / d {
        let t = t - 1.5 / d;
        n * t * t + 0.75
    } else if t < 2.5 / d {
        let t = t - 2.25 / d;
        n * t * t + 0.9375
    } else {
        let t = t - 2.625 / d;
        n * t * t + 0.984375
    }
}

struct DiePose {
    x: f32,
    y: f32,
    ground_y: f32,
    lift: f32,
    rot: f32,
    scale_x: f32,
    scale_y: f32,
}

/// Physical 4-stage dice roll trajectory:
/// 1) Launch arc from the bottom-right dice button (0.00..0.30)
/// 2) First high bounce & 3D cube tumble (0.30..0.56)
/// 3) Second crisp elastic bounce (0.56..0.74)
/// 4) Elastic spring settle with playful resting angle (0.74..1.00)
fn dice_kinematics(
    die_idx: usize,
    u: f32,
    single: bool,
    cx: f32,
    cy: f32,
    map_w: f32,
    map_h: f32,
    scale: f32,
) -> DiePose {
    let u = u.clamp(0., 1.);
    let dir = if die_idx == 0 { -1. } else { 1. };
    let rest_x = if single { cx } else { cx + dir * 40. * scale };
    let rest_y = cy + if die_idx == 0 { 4. } else { -4. } * scale;
    let start_x = map_w * 0.87 + dir * 16. * scale;
    let start_y = map_h * 0.78;
    let bounce1_x = rest_x + dir * 34. * scale + 28. * scale;
    let bounce1_y = rest_y + 18. * scale;
    let bounce2_x = rest_x + dir * 12. * scale;
    let bounce2_y = rest_y + 6. * scale;

    let (x, ground_y, lift, rot, mut sx, mut sy) = if u < 0.30 {
        let s = u / 0.30;
        let ease = 1. - (1. - s).powi(2);
        let x = start_x + (bounce1_x - start_x) * ease;
        let gy = start_y + (bounce1_y - start_y) * ease;
        let lift = (s * std::f32::consts::PI).sin() * 142. * scale;
        let rot = dir * s * std::f32::consts::TAU * 1.45;
        // 3D cube tumble foreshortening while flying
        let sx = 0.78 + 0.30 * (s * std::f32::consts::PI * 4. + die_idx as f32).cos().abs();
        let sy = 0.80 + 0.28 * (s * std::f32::consts::PI * 4. + 1.2).sin().abs();
        (x, gy, lift, rot, sx, sy)
    } else if u < 0.56 {
        let s = (u - 0.30) / 0.26;
        let x = bounce1_x + (bounce2_x - bounce1_x) * s;
        let gy = bounce1_y + (bounce2_y - bounce1_y) * s;
        let lift = (s * std::f32::consts::PI).sin() * 88. * scale;
        let rot = dir * (1.45 + s * 1.05) * std::f32::consts::TAU;
        let sx = 0.76 + 0.32 * (s * std::f32::consts::PI * 3. + die_idx as f32).cos().abs();
        let sy = 0.80 + 0.26 * (s * std::f32::consts::PI * 3. + 0.8).sin().abs();
        (x, gy, lift, rot, sx, sy)
    } else if u < 0.74 {
        let s = (u - 0.56) / 0.18;
        let x = bounce2_x + (rest_x - bounce2_x) * s;
        let gy = bounce2_y + (rest_y - bounce2_y) * s;
        let lift = (s * std::f32::consts::PI).sin() * 34. * scale;
        let rot = dir * (2.50 + s * 0.48) * std::f32::consts::TAU;
        let sx = 0.86 + 0.18 * (s * std::f32::consts::PI * 2.).cos().abs();
        let sy = 0.88 + 0.16 * (s * std::f32::consts::PI * 2.).sin().abs();
        (x, gy, lift, rot, sx, sy)
    } else {
        let s = (u - 0.74) / 0.26;
        let spring = (s * std::f32::consts::PI * 2.5).sin() * (1. - s) * 0.18;
        let rest_rot = dir * 0.08;
        (rest_x, rest_y, 0., rest_rot, 1. + spring, 1. - spring * 0.85)
    };

    // Crisp squash-and-stretch impulse right at each bounce impact!
    for &(hit_u, amp) in &[(0.30_f32, 0.26_f32), (0.56, 0.18), (0.74, 0.14)] {
        let d = (u - hit_u).abs();
        if d < 0.045 {
            let imp = 1. - d / 0.045;
            sx += imp * amp;
            sy -= imp * amp * 0.82;
        }
    }

    DiePose {
        x,
        y: ground_y - lift,
        ground_y,
        lift,
        rot,
        scale_x: sx.clamp(0.65, 1.32),
        scale_y: sy.clamp(0.65, 1.32),
    }
}

/// Shared character hop kinematics (takeoff squash -> parabolic airborne stretch -> landing squish).
fn pawn_hop_kinematics(g: &FortuneGame, p: usize, step_dur: f32, map_scale: f32) -> (f32, f32, f32, f32) {
    // Returns (hop_px, scale_x, scale_y, tilt_rad)
    if p == g.active && g.phase == Phase::Moving {
        let u = (g.timer / step_dur).clamp(0., 1.);
        let dir_sign = if g.facing_left[p] { -1. } else { 1. };
        let swagger = if g.step_seq % 2 == 0 { 1. } else { -1. };
        if u < 0.14 {
            // Takeoff anticipation squash
            let s = (u / 0.14 * std::f32::consts::PI).sin();
            (0., 1. + s * 0.20, 1. - s * 0.20, dir_sign * 0.06 * s)
        } else if u < 0.86 {
            // Parabolic leap + vertical stretch + forward lean swagger
            let air = (u - 0.14) / 0.72;
            let arc = (air * std::f32::consts::PI).sin();
            let hop = arc * 36. * map_scale;
            let stretch = (air * std::f32::consts::PI).sin() * 0.14;
            let tilt = dir_sign * (0.14 * arc) + swagger * 0.05 * (air * std::f32::consts::TAU).sin();
            (hop, 1. - stretch * 0.82, 1. + stretch, tilt)
        } else {
            // Landing squish cushion
            let s = ((u - 0.86) / 0.14 * std::f32::consts::PI).sin();
            (0., 1. + s * 0.22, 1. - s * 0.21, -dir_sign * 0.05 * s)
        }
    } else if g.barrier_hit_player == Some(p) && g.barrier_hit_age < 0.55 {
        // Dramatic elastic roadblock collision shudder!
        let u = g.barrier_hit_age / 0.55;
        let decay = 1. - u;
        let shudder = (u * 36.).sin() * 0.24 * decay;
        let hop = (u * std::f32::consts::PI).sin() * 14. * map_scale * decay;
        (hop, 1. + shudder.abs() * 0.45, 1. - shudder.abs() * 0.35, shudder)
    } else {
        // Gentle cheerful breathing bob when standing
        let b = (g.age * 3.4 + p as f32 * 1.4).sin();
        (b.max(0.) * 2.4 * map_scale, 1. - b * 0.022, 1. + b * 0.032, b * 0.02)
    }
}

fn pawn_shared_offset(g: &FortuneGame, p: usize, map_scale: f32) -> Vec2 {
    let shared = (0..PLAYER_COUNT)
        .filter(|&o| o != p && g.player_maps[o] == g.player_maps[p] && g.positions[o] == g.positions[p])
        .count()
        > 0;
    if shared {
        (match p {
            0 => Vec2::new(-12., -6.),
            1 => Vec2::new(12., -6.),
            2 => Vec2::new(-10., 8.),
            _ => Vec2::new(10., 8.),
        }) * map_scale
    } else {
        Vec2::ZERO
    }
}

pub(super) fn animate_fortune(
    s: Res<Session>,
    sounds: Res<SoundBank>,
    mut commands: Commands,
    mut roll_sfx_stage: Local<u8>,
    mut last_step_seq: Local<u32>,
    mut last_barrier_hit: Local<bool>,
    viewports: Query<&FortuneViewport>,
    mut nodes: Query<(
        &FortuneMotion,
        &mut Node,
        Option<&mut BackgroundColor>,
        Option<&mut BorderColor>,
        Option<&mut Transform>,
        Option<&mut ImageNode>,
    )>,
) {
    if s.mode != GameMode::Fortune || s.library_open {
        *roll_sfx_stage = 0;
        *last_step_seq = s.fortune.step_seq;
        return;
    }
    let Ok(vp) = viewports.single() else {
        return;
    };
    let g = &s.fortune;
    let map_scale = vp.map_w / MAP_W;
    let roll_dur = if g.active != 0 || g.auto_play { 0.56 } else { 1.10 };
    let step_dur = if g.active != 0 || g.auto_play { 0.15 } else { 0.24 };
    let travel_dur = if g.active != 0 || g.auto_play { 0.72 } else { 1.15 };

    // Synchronized crisp dice launch, table clacks, and settle chime!
    if g.phase == Phase::Rolling && !g.preview_hold {
        let u = (g.timer / roll_dur).clamp(0., 1.);
        if *roll_sfx_stage == 0 {
            play_sound(&mut commands, sounds.start.clone(), 0.20);
            *roll_sfx_stage = 1;
        } else if *roll_sfx_stage == 1 && u >= 0.30 {
            play_sound(&mut commands, sounds.tap.clone(), 0.30);
            *roll_sfx_stage = 2;
        } else if *roll_sfx_stage == 2 && u >= 0.56 {
            play_sound(&mut commands, sounds.tap.clone(), 0.24);
            *roll_sfx_stage = 3;
        } else if *roll_sfx_stage == 3 && u >= 0.74 {
            play_sound(&mut commands, sounds.success.clone(), 0.22);
            *roll_sfx_stage = 4;
        }
    } else if g.phase != Phase::Rolling {
        *roll_sfx_stage = 0;
    }

    // Crisp playful footstep click on every landed tile + roadblock thud!
    if !g.preview_hold {
        if g.step_seq != *last_step_seq {
            *last_step_seq = g.step_seq;
            play_sound(&mut commands, sounds.tap.clone(), 0.22);
        }
        let hit_now = g.barrier_hit_player.is_some() && g.barrier_hit_age < 0.12;
        if hit_now && !*last_barrier_hit {
            play_sound(&mut commands, sounds.danger.clone(), 0.28);
        }
        *last_barrier_hit = hit_now;
    }

    for (motion, mut node, color, border_color, transform, image_node) in &mut nodes {
        match *motion {
            FortuneMotion::MapLayer => {
                node.left = Val::Px(vp.map_left - g.pan.x);
                node.top = Val::Px(vp.map_top - g.pan.y);
            }
            FortuneMotion::RollButton => {
                if let Some(mut tf) = transform {
                    if g.phase == Phase::Rolling {
                        let u = (g.timer / roll_dur).clamp(0., 1.);
                        if u < 0.32 {
                            let decay = 1. - u / 0.32;
                            let rattle = (u * 56.).sin() * 0.15 * decay;
                            let squish = 1. - (u / 0.32 * std::f32::consts::PI).sin() * 0.12;
                            tf.rotation = Quat::from_rotation_z(rattle);
                            tf.scale = Vec3::new(squish + (1. - squish) * 1.4, squish, 1.);
                        } else {
                            tf.rotation = Quat::IDENTITY;
                            tf.scale = Vec3::ONE;
                        }
                    } else if g.active == 0 && g.phase == Phase::Ready {
                        let pulse = 1. + (g.age * 3.8).sin() * 0.032;
                        tf.rotation = Quat::from_rotation_z((g.age * 2.4).sin() * 0.025);
                        tf.scale = Vec3::new(pulse, pulse, 1.);
                    } else {
                        tf.rotation = Quat::IDENTITY;
                        tf.scale = Vec3::ONE;
                    }
                }
            }
            FortuneMotion::Spotlight => {
                let sp = g.pawn_norm(g.active);
                let sx = sp.x * vp.map_w;
                let sy = sp.y * vp.map_h;
                node.left = Val::Px(sx - 44. * map_scale);
                node.top = Val::Px(sy - 88. * map_scale);
            }
            FortuneMotion::Pawn(p, cw, ch) => {
                let norm = g.pawn_norm(p);
                let off = pawn_shared_offset(g, p, map_scale);
                let (hop, sx, sy, tilt) = pawn_hop_kinematics(g, p, step_dur, map_scale);
                // Keep feet grounded during vertical squash/stretch!
                let squash_foot_shift = (1. - sy) * ch * 0.42;
                node.left = Val::Px(norm.x * vp.map_w + off.x - cw * 0.5);
                node.top = Val::Px(norm.y * vp.map_h + off.y - ch * 0.84 - hop + squash_foot_shift);
                if let Some(mut tf) = transform {
                    tf.rotation = Quat::from_rotation_z(tilt);
                    tf.scale = Vec3::new(sx, sy, 1.);
                }
            }
            FortuneMotion::PawnSprite(p) => {
                if let Some(mut img) = image_node {
                    img.flip_x = g.facing_left[p];
                }
            }
            FortuneMotion::PawnShadow(p, cw) => {
                let norm = g.pawn_norm(p);
                let off = pawn_shared_offset(g, p, map_scale);
                let (hop, _, _, _) = pawn_hop_kinematics(g, p, step_dur, map_scale);
                let h_ratio = (hop / (36. * map_scale)).clamp(0., 1.);
                let sw = cw * (0.56 - h_ratio * 0.24);
                let sh = (13. - h_ratio * 5.5) * map_scale;
                node.width = Val::Px(sw);
                node.height = Val::Px(sh);
                node.left = Val::Px(norm.x * vp.map_w + off.x - sw * 0.5);
                node.top = Val::Px(norm.y * vp.map_h + off.y - sh * 0.25);
                if let Some(mut bg) = color {
                    bg.0 = Color::srgba(0.08, 0.06, 0.04, 0.34 - h_ratio * 0.18);
                }
            }
            FortuneMotion::StepRing => {
                let active_ring = g
                    .last_step_loc
                    .filter(|&(lm, _)| lm == g.view_map && g.last_step_age < 0.38);
                node.display = if active_ring.is_some() {
                    Display::Flex
                } else {
                    Display::None
                };
                if let Some((_, tile)) = active_ring {
                    let prog = (g.last_step_age / 0.38).clamp(0., 1.);
                    let pos = uv_to_norm(tile_uv(tile));
                    let rw = (26. + prog * 48.) * map_scale;
                    let rh = (14. + prog * 26.) * map_scale;
                    let alpha = (1. - prog).powf(1.3);
                    node.width = Val::Px(rw);
                    node.height = Val::Px(rh);
                    node.left = Val::Px(pos.x * vp.map_w - rw * 0.5);
                    node.top = Val::Px(pos.y * vp.map_h + 2. * map_scale - rh * 0.5);
                    if let Some(mut bg) = color {
                        bg.0 = Color::srgba(1.0, 0.96, 0.80, 0.18 * alpha);
                    }
                    if let Some(mut bc) = border_color {
                        bc.0 = Color::srgba(1.0, 0.93, 0.55, 0.92 * alpha);
                    }
                }
            }
            FortuneMotion::StepDust(dk) => {
                let active_dust = g
                    .last_step_loc
                    .filter(|&(lm, _)| lm == g.view_map && g.last_step_age < 0.36);
                node.display = if active_dust.is_some() {
                    Display::Flex
                } else {
                    Display::None
                };
                if let Some((_, tile)) = active_dust {
                    let prog = (g.last_step_age / 0.36).clamp(0., 1.);
                    let pos = uv_to_norm(tile_uv(tile));
                    let angle = (dk as f32 / 6.) * std::f32::consts::TAU + 0.4;
                    let radius = (10. + prog * 28.) * map_scale;
                    let lift = (prog * std::f32::consts::PI).sin() * 14. * map_scale;
                    let sz = (8.5 * (1. - prog * 0.65)) * map_scale;
                    node.width = Val::Px(sz);
                    node.height = Val::Px(sz);
                    node.left = Val::Px(pos.x * vp.map_w + angle.cos() * radius - sz * 0.5);
                    node.top = Val::Px(pos.y * vp.map_h + angle.sin() * radius * 0.55 - lift - sz * 0.5);
                    if let Some(mut bg) = color {
                        let a = (1. - prog) * 0.9;
                        bg.0 = if dk % 2 == 0 {
                            Color::srgba(1.0, 0.97, 0.88, a)
                        } else {
                            Color::srgba(1.0, 0.88, 0.38, a)
                        };
                    }
                }
            }
            FortuneMotion::StepBubble => {
                let p = g.active;
                let show = g.phase == Phase::Moving && g.steps > 0 && g.player_maps[p] == g.view_map;
                node.display = if show { Display::Flex } else { Display::None };
                if show {
                    let norm = g.pawn_norm(p);
                    let off = pawn_shared_offset(g, p, map_scale);
                    let (hop, _, _, _) = pawn_hop_kinematics(g, p, step_dur, map_scale);
                    let u = (g.timer / step_dur).clamp(0., 1.);
                    let pop = 1. + (1. - (u / 0.25).min(1.)) * 0.22;
                    let bsz = 30. * map_scale;
                    node.left = Val::Px(norm.x * vp.map_w + off.x - bsz * 0.5);
                    node.top = Val::Px(norm.y * vp.map_h + off.y - 102. * map_scale - hop);
                    if let Some(mut tf) = transform {
                        tf.scale = Vec3::new(pop, pop, 1.);
                    }
                }
            }
            FortuneMotion::HousePop(m, tile, base_top, _sz) => {
                let lift = if g.build_loc == Some((m, tile)) && g.build_age < 0.75 {
                    (1. - bounce_out((g.build_age / 0.75).clamp(0., 1.))) * -44. * map_scale
                } else {
                    0.
                };
                node.top = Val::Px(base_top + lift);
            }
            FortuneMotion::FlagWave(_m, tile, base_left) => {
                let sway = (g.age * 5.2 + tile as f32).sin() * 1.6 * map_scale;
                node.left = Val::Px(base_left + sway * 0.35);
                if let Some(mut tf) = transform {
                    tf.rotation = Quat::from_rotation_z(sway * 0.05);
                }
            }
            FortuneMotion::RoadblockDrop(m, tile, base_top) => {
                let drop = if g.barrier_loc == Some((m, tile)) && g.barrier_age < 0.45 {
                    (1. - bounce_out((g.barrier_age / 0.45).clamp(0., 1.))) * -76. * map_scale
                } else {
                    0.
                };
                node.top = Val::Px(base_top + drop);
            }
            FortuneMotion::TurnVortex(mw, mh) => {
                if let Some(p) = g.turn_vortex_player {
                    if g.turn_vortex_age < 0.85 && g.player_maps[p] == g.view_map {
                        let norm = g.pawn_norm(p);
                        let u = g.turn_vortex_age / 0.85;
                        node.display = Display::Flex;
                        node.left = Val::Px(norm.x * mw - 37. * map_scale);
                        node.top = Val::Px(norm.y * mh - 36. * map_scale);
                        if let Some(mut tf) = transform {
                            tf.rotation = Quat::from_rotation_z(u * std::f32::consts::TAU * 2.5);
                        }
                    } else {
                        node.display = Display::None;
                    }
                } else {
                    node.display = Display::None;
                }
            }
            FortuneMotion::Die(die_idx, cx, cy) => {
                let show = g.phase == Phase::Rolling && (die_idx == 0 || g.die2 > 0);
                node.display = if show { Display::Flex } else { Display::None };
                if show {
                    let u = (g.timer / roll_dur).clamp(0., 1.);
                    let pose = dice_kinematics(
                        die_idx,
                        u,
                        g.die2 == 0,
                        cx,
                        cy,
                        vp.map_w,
                        vp.map_h,
                        map_scale,
                    );
                    let dsz = 58. * map_scale;
                    node.left = Val::Px(pose.x - dsz * 0.5);
                    node.top = Val::Px(pose.y - dsz * 0.5);
                    if let Some(mut tf) = transform {
                        tf.rotation = Quat::from_rotation_z(pose.rot);
                        tf.scale = Vec3::new(pose.scale_x, pose.scale_y, 1.);
                    }
                }
            }
            FortuneMotion::DieTrail(die_idx, trail_k, cx, cy) => {
                let u = (g.timer / roll_dur).clamp(0., 1.);
                let lag = (trail_k + 1) as f32 * 0.036;
                let show = g.phase == Phase::Rolling
                    && (die_idx == 0 || g.die2 > 0)
                    && u > lag
                    && u < 0.72;
                node.display = if show { Display::Flex } else { Display::None };
                if show {
                    let pose = dice_kinematics(
                        die_idx,
                        u - lag,
                        g.die2 == 0,
                        cx,
                        cy,
                        vp.map_w,
                        vp.map_h,
                        map_scale,
                    );
                    let tsz = (50. - trail_k as f32 * 6.) * map_scale;
                    node.left = Val::Px(pose.x - tsz * 0.5);
                    node.top = Val::Px(pose.y - tsz * 0.5);
                    if let Some(mut tf) = transform {
                        tf.rotation = Quat::from_rotation_z(pose.rot);
                        tf.scale = Vec3::new(pose.scale_x * 0.92, pose.scale_y * 0.92, 1.);
                    }
                }
            }
            FortuneMotion::DieShadow(die_idx, cx, cy) => {
                let show = g.phase == Phase::Rolling && (die_idx == 0 || g.die2 > 0);
                node.display = if show { Display::Flex } else { Display::None };
                if show {
                    let u = (g.timer / roll_dur).clamp(0., 1.);
                    let pose = dice_kinematics(
                        die_idx,
                        u,
                        g.die2 == 0,
                        cx,
                        cy,
                        vp.map_w,
                        vp.map_h,
                        map_scale,
                    );
                    let h_ratio = (pose.lift / (145. * map_scale)).clamp(0., 1.);
                    let w = (58. - h_ratio * 24.) * map_scale;
                    let h = (18. - h_ratio * 7.) * map_scale;
                    node.width = Val::Px(w);
                    node.height = Val::Px(h);
                    node.left = Val::Px(pose.x - w * 0.5);
                    node.top = Val::Px(pose.ground_y + 22. * map_scale);
                    if let Some(mut bg) = color {
                        bg.0 = Color::srgba(0.05, 0.05, 0.08, 0.38 - h_ratio * 0.22);
                    }
                }
            }
            FortuneMotion::DieRing(die_idx, cx, cy) => {
                let u = (g.timer / roll_dur).clamp(0., 1.);
                let hit_info = if u >= 0.74 && u < 0.98 {
                    Some((0.74_f32, (u - 0.74) / 0.24, 1.15_f32))
                } else if u >= 0.56 && u < 0.73 {
                    Some((0.56, (u - 0.56) / 0.17, 0.90))
                } else if u >= 0.30 && u < 0.52 {
                    Some((0.30, (u - 0.30) / 0.22, 1.05))
                } else {
                    None
                };
                let show = g.phase == Phase::Rolling
                    && (die_idx == 0 || g.die2 > 0)
                    && hit_info.is_some();
                node.display = if show { Display::Flex } else { Display::None };
                if let Some((hit_u, prog, max_mult)) = hit_info.filter(|_| show) {
                    let pose = dice_kinematics(
                        die_idx,
                        hit_u,
                        g.die2 == 0,
                        cx,
                        cy,
                        vp.map_w,
                        vp.map_h,
                        map_scale,
                    );
                    let rw = (36. + prog * 68. * max_mult) * map_scale;
                    let rh = (18. + prog * 34. * max_mult) * map_scale;
                    node.width = Val::Px(rw);
                    node.height = Val::Px(rh);
                    node.left = Val::Px(pose.x - rw * 0.5);
                    node.top = Val::Px(pose.ground_y + 18. * map_scale - rh * 0.5);
                    let alpha = (1. - prog).powf(1.4);
                    if let Some(mut bg) = color {
                        bg.0 = Color::srgba(1.0, 0.95, 0.65, 0.16 * alpha);
                    }
                    if let Some(mut bc) = border_color {
                        bc.0 = Color::srgba(1.0, 0.92, 0.44, 0.92 * alpha);
                    }
                }
            }
            FortuneMotion::DieSpark(sk, cx, cy) => {
                let u = (g.timer / roll_dur).clamp(0., 1.);
                let show = g.phase == Phase::Rolling && u >= 0.72;
                node.display = if show { Display::Flex } else { Display::None };
                if show {
                    let prog = ((u - 0.72) / 0.28).clamp(0., 1.);
                    let angle = (sk as f32 / 12.) * std::f32::consts::TAU + 0.25;
                    let dist = (26. + prog * 76. * (1. - prog * 0.25)) * map_scale;
                    let sz = (10. * (1. - prog * 0.65)) * map_scale;
                    node.width = Val::Px(sz);
                    node.height = Val::Px(sz);
                    node.left = Val::Px(cx + angle.cos() * dist - sz * 0.5);
                    node.top = Val::Px(cy + angle.sin() * dist * 0.72 - sz * 0.5);
                    if let Some(mut tf) = transform {
                        tf.rotation = Quat::from_rotation_z(angle + prog * 3.0);
                    }
                }
            }
            FortuneMotion::DieBanner(cx, cy) => {
                let u = (g.timer / roll_dur).clamp(0., 1.);
                let show = g.phase == Phase::Rolling && u >= 0.72;
                node.display = if show { Display::Flex } else { Display::None };
                if show {
                    let p = ((u - 0.72) / 0.18).clamp(0., 1.);
                    let sc = 0.50 + bounce_out(p) * 0.54;
                    node.left = Val::Px(cx - 46. * map_scale);
                    node.top = Val::Px(cy - 76. * map_scale - (1. - p) * 14. * map_scale);
                    if let Some(mut tf) = transform {
                        tf.scale = Vec3::new(sc, sc, 1.);
                    }
                }
            }
            FortuneMotion::DiePip(die_idx, pip) => {
                let u = (g.timer / roll_dur).clamp(0., 1.);
                let target = if die_idx == 0 { g.die1 } else { g.die2.max(1) };
                let face = if g.phase == Phase::Rolling && u < 0.73 {
                    (((g.timer * 22.) as u8 + die_idx as u8 * 3) % 6) + 1
                } else {
                    target
                };
                let on = match face {
                    1 => pip == 4,
                    2 => [0, 8].contains(&pip),
                    3 => [0, 4, 8].contains(&pip),
                    4 => [0, 2, 6, 8].contains(&pip),
                    5 => [0, 2, 4, 6, 8].contains(&pip),
                    _ => [0, 2, 3, 5, 6, 8].contains(&pip),
                };
                node.display = if on { Display::Flex } else { Display::None };
                // Classic oversized crimson pip for 1, red pips for 4, dark navy for 2/3/5/6!
                let pip_sz = if face == 1 { 14.0 } else { 9.0 } * map_scale;
                let offset = if face == 1 { -2.5 * map_scale } else { 0. };
                let px = (9.5 + (pip % 3) as f32 * 13.5) * map_scale + offset;
                let py = (7.5 + (pip / 3) as f32 * 13.5) * map_scale + offset;
                node.width = Val::Px(pip_sz);
                node.height = Val::Px(pip_sz);
                node.left = Val::Px(px);
                node.top = Val::Px(py);
                if let Some(mut bg) = color {
                    bg.0 = if face == 1 || face == 4 {
                        Color::srgb(0.86, 0.17, 0.14)
                    } else {
                        Color::srgb(0.14, 0.18, 0.24)
                    };
                }
            }
            FortuneMotion::Amount => {
                let show = g.coin_delta != 0 && g.coin_age < 1.35 && g.coin_map == g.view_map;
                node.display = if show { Display::Flex } else { Display::None };
                if show {
                    let norm = uv_to_norm(tile_uv(g.coin_from_tile));
                    node.left = Val::Px(norm.x * vp.map_w - 34. * map_scale);
                    node.top =
                        Val::Px(norm.y * vp.map_h - 62. * map_scale - g.coin_age * 28. * map_scale);
                }
            }
            FortuneMotion::Coin(i) => {
                let t = ((g.coin_age - i as f32 * 0.04) / 0.72).clamp(0., 1.);
                let show =
                    g.coin_delta != 0 && g.coin_map == g.view_map && t > 0. && t < 1.;
                node.display = if show { Display::Flex } else { Display::None };
                if show {
                    let center = Vec2::new(vp.map_w * 0.5, vp.map_h * 0.44);
                    let a_pos = uv_to_norm(tile_uv(g.coin_from_tile)) * Vec2::new(vp.map_w, vp.map_h);
                    let b_pos = if g.coin_from_tile != g.coin_to_tile {
                        uv_to_norm(tile_uv(g.coin_to_tile)) * Vec2::new(vp.map_w, vp.map_h)
                    } else if g.coin_delta > 0 {
                        a_pos
                    } else {
                        center
                    };
                    let start = if g.coin_from_tile == g.coin_to_tile && g.coin_delta > 0 {
                        center
                    } else {
                        a_pos
                    };
                    let pos = start.lerp(b_pos, t)
                        + Vec2::new(
                            (i as f32 - 4.5) * 4. * map_scale,
                            -(t * std::f32::consts::PI).sin() * 72. * map_scale,
                        );
                    node.left = Val::Px(pos.x - 11. * map_scale);
                    node.top = Val::Px(pos.y - 11. * map_scale);
                }
            }
            FortuneMotion::Spark(i) => {
                let active_build = g
                    .build_loc
                    .is_some_and(|(bm, _)| bm == g.view_map && g.build_age < 1.15);
                let show = active_build || g.phase == Phase::Finished;
                node.display = if show { Display::Flex } else { Display::None };
                if show {
                    let age = if g.phase == Phase::Finished {
                        g.age % 1.4
                    } else {
                        g.build_age
                    };
                    let center = if let Some((_, tile)) = g.build_loc.filter(|_| active_build) {
                        let norm = property_pad_norm(tile).unwrap_or_else(|| uv_to_norm(tile_uv(tile)));
                        Vec2::new(norm.x * vp.map_w, norm.y * vp.map_h - 18. * map_scale)
                    } else {
                        Vec2::new(vp.map_w * 0.5, vp.map_h * 0.42)
                    };
                    let angle = i as f32 * 2.399;
                    let r = age * 78. * map_scale;
                    node.left = Val::Px(center.x + angle.cos() * r);
                    node.top = Val::Px(center.y + angle.sin() * r * 0.72 + age * age * 40. * map_scale);
                }
            }
            FortuneMotion::Ambient(i, m) => {
                let f = i as f32;
                let seed_x = (f * 97.3) % 100. / 100.;
                let seed_y = (f * 61.7) % 100. / 100.;
                match m {
                    1 | 2 => {
                        // Falling Sakura petals / Snowflakes drifting diagonally
                        let x = ((seed_x - g.age * 0.035 + (g.age * 1.4 + f).sin() * 0.015)
                            .rem_euclid(1.0))
                            * vp.map_w;
                        let y = ((seed_y + g.age * (0.06 + (i % 3) as f32 * 0.015)).rem_euclid(1.0))
                            * vp.map_h;
                        node.left = Val::Px(x);
                        node.top = Val::Px(y);
                        if let Some(mut tf) = transform {
                            tf.rotation = Quat::from_rotation_z(g.age * 2.2 + f);
                        }
                    }
                    4 => {
                        // Rising warm golden sky lanterns in Tang Lantern City
                        let x = ((seed_x + (g.age * 0.9 + f).sin() * 0.012).rem_euclid(1.0)) * vp.map_w;
                        let y = ((seed_y - g.age * (0.03 + (i % 3) as f32 * 0.008)).rem_euclid(1.0))
                            * vp.map_h;
                        node.left = Val::Px(x);
                        node.top = Val::Px(y);
                    }
                    _ => {
                        // Subtle sparkling harbor / lagoon sun glints on right water
                        let x = (0.72 + (seed_x * 0.25)) * vp.map_w;
                        let y = (0.06 + seed_y * 0.88) * vp.map_h;
                        node.left = Val::Px(x);
                        node.top = Val::Px(y);
                        if let Some(mut bg) = color {
                            let pulse = ((g.age * 3.0 + f * 1.7).sin() * 0.5 + 0.5).powi(2);
                            bg.0 = Color::srgba(1.0, 0.98, 0.84, pulse * 0.65);
                        }
                    }
                }
            }
            FortuneMotion::TrainSprite(w) => {
                let u = (g.timer / travel_dur).clamp(0., 1.);
                let x = -170. + u * (w + 340.);
                let chug = (g.age * 16.).sin().abs() * 3.5;
                node.left = Val::Px(x);
                node.bottom = Val::Px(6. + chug);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_is_a_continuous_thirty_two_tile_loop() {
        for i in 0..N {
            assert_eq!(point(i).distance(point((i + 1) % N)), 1.);
        }
    }

    #[test]
    fn all_eighteen_property_tiles_have_calibrated_outer_pads() {
        let mut props = 0;
        for t in 0..N {
            if is_property(t) {
                assert!(property_pad_norm(t).is_some(), "missing pad for property tile {t}");
                props += 1;
            }
        }
        assert_eq!(props, 18);
    }

    #[test]
    fn buy_upgrade_and_cross_map_rent_transfer_real_money() {
        let mut g = FortuneGame::new();
        g.positions[0] = 1;
        g.land();
        g.choose(true);
        assert_eq!(g.owners[0][1], Some(0));
        assert_eq!(g.levels[0][1], 1);
        assert_eq!(g.house_count(0), 1);

        // Upgrade to Lv.2
        g.land();
        g.choose(true);
        assert_eq!(g.levels[0][1], 2);

        // Move 小美 to Map 2 (Snow) while 钱多多 steps on 小美's Map 0 Lv.2 property!
        g.player_maps[0] = 2;
        let xiaomei_before = g.cash[0];
        let qian_before = g.cash[1];
        g.active = 1;
        g.player_maps[1] = 0;
        g.positions[1] = 1;
        g.land();
        let expected_rent = tile_rent(0, 2);
        assert_eq!(g.cash[0], xiaomei_before + expected_rent);
        assert_eq!(g.cash[1], qian_before - expected_rent);
    }

    #[test]
    fn item_cards_remote_barrier_and_turn_work() {
        let mut g = FortuneGame::new();
        // Turnaround flips direction from +1 to -1
        g.use_turn_card();
        assert_eq!(g.directions[0], -1);
        assert_eq!(g.cards[0][CARD_TURN], 1);
        g.use_turn_card();
        assert_eq!(g.directions[0], 1);

        // Barrier places roadblock ahead and stops player early
        g.use_barrier_card();
        assert!(g.roadblocks[0][2]);
        g.use_remote_dice(5);
        assert_eq!(g.phase, Phase::Rolling);
        assert_eq!(g.die1, 5);
        assert_eq!(g.die2, 0);
        for _ in 0..40 {
            g.advance(0.08);
            if g.phase != Phase::Rolling && g.phase != Phase::Moving {
                break;
            }
        }
        // Forced stop at tile 2 due to roadblock!
        assert_eq!(g.positions[0], 2);
        assert!(!g.roadblocks[0][2]);
    }

    #[test]
    fn cross_city_station_travels_to_next_map() {
        let mut g = FortuneGame::new();
        g.positions[0] = 11;
        g.land();
        assert_eq!(g.phase, Phase::TravelChoice);
        g.choose_travel(true);
        assert_eq!(g.phase, Phase::Traveling);
        for _ in 0..30 {
            g.advance(0.08);
            if g.phase == Phase::Effect {
                break;
            }
        }
        assert_eq!(g.player_maps[0], 1);
        assert_eq!(g.view_map, 1);
    }

    #[test]
    fn complete_games_finish_across_connected_cities() {
        for seed in 1..=16 {
            let mut g = FortuneGame::new();
            g.seed = seed;
            g.speed_2x = true;
            for _ in 0..6000 {
                match g.phase {
                    Phase::Ready => g.roll(),
                    Phase::Choice if g.active == 0 => g.choose(true),
                    Phase::TravelChoice if g.active == 0 => g.choose_travel(true),
                    Phase::Shop if g.active == 0 => g.shop_buy(99),
                    Phase::ChanceModal => g.ack_chance(),
                    _ => {}
                }
                g.advance(0.1);
                assert!(g.cash.iter().all(|&c| c >= 0));
                assert!(g.positions.iter().all(|&p| p < N));
                assert!(g.player_maps.iter().all(|&m| m < MAP_COUNT));
                if g.phase == Phase::Finished {
                    break;
                }
            }
            assert_eq!(g.phase, Phase::Finished, "seed {seed} stalled at {:?}", g.phase);
        }
    }

    #[test]
    fn computer_finishes_turns_and_returns_control_to_human() {
        for seed in 1..=16 {
            let mut g = FortuneGame::new();
            g.seed = seed;
            g.active = 1;
            g.phase = Phase::BotWait;
            for _ in 0..450 {
                g.advance(0.1);
                if g.active == 0 {
                    break;
                }
            }
            assert_eq!(g.active, 0, "seed {seed} stalled at {:?}", g.phase);
            assert_eq!(g.phase, Phase::Ready);
            assert_eq!(g.turns, PLAYER_COUNT - 1);
        }
    }
}
