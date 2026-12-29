//! 《合金弹头 · 铁血街机重制》6 大经典战役关卡、武器、道具、人质与 Boss 定义。

pub const MS_DESIGN_W: f32 = 1568.0;
pub const MS_DESIGN_H: f32 = 720.0;
pub const MS_GROUND_Y: f32 = 560.0;
pub const TOTAL_MISSIONS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MsWeapon {
    Handgun,
    HeavyMachineGun,
    Shotgun,
    RocketLauncher,
    FlameShot,
}

impl MsWeapon {
    pub fn code(self) -> &'static str {
        match self {
            Self::Handgun => "P",
            Self::HeavyMachineGun => "H",
            Self::Shotgun => "S",
            Self::RocketLauncher => "R",
            Self::FlameShot => "F",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Handgun => "[P] 手枪",
            Self::HeavyMachineGun => "[H] 重机枪",
            Self::Shotgun => "[S] 霰弹枪",
            Self::RocketLauncher => "[R] 火箭筒",
            Self::FlameShot => "[F] 喷火器",
        }
    }

    pub fn base_interval(self) -> f32 {
        match self {
            Self::Handgun => 0.18,
            Self::HeavyMachineGun => 0.085,
            Self::Shotgun => 0.42,
            Self::RocketLauncher => 0.36,
            Self::FlameShot => 0.16,
        }
    }

    pub fn bullet_speed(self) -> f32 {
        match self {
            Self::Handgun => 780.0,
            Self::HeavyMachineGun => 900.0,
            Self::Shotgun => 860.0,
            Self::RocketLauncher => 640.0,
            Self::FlameShot => 420.0,
        }
    }

    pub fn damage(self) -> f32 {
        match self {
            Self::Handgun => 18.0,
            Self::HeavyMachineGun => 22.0,
            Self::Shotgun => 115.0,
            Self::RocketLauncher => 95.0,
            Self::FlameShot => 46.0,
        }
    }

    pub fn pickup_ammo(self) -> u32 {
        match self {
            Self::Handgun => 0,
            Self::HeavyMachineGun => 180,
            Self::Shotgun => 30,
            Self::RocketLauncher => 30,
            Self::FlameShot => 45,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MsPickupKind {
    HeavyMachineGun,
    Shotgun,
    RocketLauncher,
    FlameShot,
    BombBox,
    SlugRepair,
    Treasure,
}

impl MsPickupKind {
    pub fn code(self) -> &'static str {
        match self {
            Self::HeavyMachineGun => "H",
            Self::Shotgun => "S",
            Self::RocketLauncher => "R",
            Self::FlameShot => "F",
            Self::BombBox => "B",
            Self::SlugRepair => "G",
            Self::Treasure => "$",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::HeavyMachineGun => "[H] 重机枪!",
            Self::Shotgun => "[S] 霰弹枪!",
            Self::RocketLauncher => "[R] 火箭筒!",
            Self::FlameShot => "[F] 喷火器!",
            Self::BombBox => "手雷 +10!",
            Self::SlugRepair => "战车装甲修复!",
            Self::Treasure => "黄金宝石 +1000!",
        }
    }
}

#[derive(Clone, Debug)]
pub struct MsPlatformDef {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub one_way: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsPropKind {
    Watchtower,
    SandbagBunker,
    AmmoCrate,
}

#[derive(Clone, Debug)]
pub struct MsPropSpawn {
    pub x: f32,
    pub y: f32,
    pub kind: MsPropKind,
    pub hp: f32,
    pub drop: Option<MsPickupKind>,
}

#[derive(Clone, Debug)]
pub struct MsPowSpawn {
    pub x: f32,
    pub y: f32,
    pub drop: MsPickupKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsEnemyKind {
    RebelRifle,
    RebelGrenadier,
    ShieldTrooper,
    RebelTank,
    Chopper,
}

#[derive(Clone, Debug)]
pub struct MsEnemySpawn {
    pub x: f32,
    pub y: f32,
    pub kind: MsEnemyKind,
    pub hp: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsBossKind {
    IronBeastT2B,
    SandstormCrawler,
    ArcticBomber,
    SteelTitanMech,
    DeepLeviathan,
    MordenFlagship,
}

impl MsBossKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::IronBeastT2B => "钢铁巨兽 T-2B",
            Self::SandstormCrawler => "沙暴重炮履带车",
            Self::ArcticBomber => "极地重装飞艇",
            Self::SteelTitanMech => "双足重装机甲",
            Self::DeepLeviathan => "巨型铁甲潜艇",
            Self::MordenFlagship => "摩登指挥巨舰",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MsPalette {
    pub sky_top: [u8; 3],
    pub sky_bot: [u8; 3],
    pub far_mtn: [u8; 3],
    pub mid_bg: [u8; 3],
    pub ground_top: [u8; 3],
    pub ground_rock: [u8; 3],
    pub accent: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct MsMissionDef {
    pub index: usize,
    pub code: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub world_w: f32,
    pub spawn_x: f32,
    pub sv001_spawn_x: f32,
    pub boss_kind: MsBossKind,
    pub boss_hp: f32,
    pub boss_x: f32,
    pub boss_y: f32,
    pub platforms: Vec<MsPlatformDef>,
    pub props: Vec<MsPropSpawn>,
    pub pows: Vec<MsPowSpawn>,
    pub enemies: Vec<MsEnemySpawn>,
    pub palette: MsPalette,
}

fn build_mission(
    index: usize,
    code: &'static str,
    name: &'static str,
    subtitle: &'static str,
    boss_kind: MsBossKind,
    boss_hp: f32,
    palette: MsPalette,
    weapon_drops: [MsPickupKind; 4],
) -> MsMissionDef {
    let world_w = 4080.0 + index as f32 * 160.0;
    let g = MS_GROUND_Y;
    let platforms = vec![
        MsPlatformDef { x: 0.0, y: g, w: world_w, h: MS_DESIGN_H - g, one_way: false },
        MsPlatformDef { x: 520.0, y: g - 125.0, w: 280.0, h: 24.0, one_way: true },
        MsPlatformDef { x: 1180.0, y: g - 125.0, w: 300.0, h: 24.0, one_way: true },
        MsPlatformDef { x: 1740.0, y: g - 125.0, w: 260.0, h: 24.0, one_way: true },
        MsPlatformDef { x: 2380.0, y: g - 125.0, w: 290.0, h: 24.0, one_way: true },
        MsPlatformDef { x: world_w - 1180.0, y: g - 125.0, w: 280.0, h: 24.0, one_way: true },
    ];

    let props = vec![
        MsPropSpawn { x: 760.0, y: g, kind: MsPropKind::AmmoCrate, hp: 28.0, drop: Some(weapon_drops[0]) },
        MsPropSpawn { x: 1020.0, y: g, kind: MsPropKind::Watchtower, hp: 90.0, drop: Some(MsPickupKind::BombBox) },
        MsPropSpawn { x: 1520.0, y: g, kind: MsPropKind::SandbagBunker, hp: 55.0, drop: None },
        MsPropSpawn { x: 1960.0, y: g, kind: MsPropKind::AmmoCrate, hp: 28.0, drop: Some(weapon_drops[1]) },
        MsPropSpawn { x: 2220.0, y: g, kind: MsPropKind::Watchtower, hp: 105.0, drop: Some(MsPickupKind::Treasure) },
        MsPropSpawn { x: 2680.0, y: g, kind: MsPropKind::SandbagBunker, hp: 60.0, drop: Some(MsPickupKind::SlugRepair) },
        MsPropSpawn { x: world_w - 1260.0, y: g, kind: MsPropKind::AmmoCrate, hp: 28.0, drop: Some(weapon_drops[3]) },
    ];

    let pows = vec![
        MsPowSpawn { x: 640.0, y: g, drop: weapon_drops[0] },
        MsPowSpawn { x: 1320.0, y: g - 125.0, drop: MsPickupKind::BombBox },
        MsPowSpawn { x: 2100.0, y: g, drop: weapon_drops[2] },
        MsPowSpawn { x: 2940.0, y: g, drop: MsPickupKind::Treasure },
        MsPowSpawn { x: world_w - 1040.0, y: g - 125.0, drop: MsPickupKind::SlugRepair },
    ];

    let hp_mul = 1.0 + index as f32 * 0.14;
    let enemies = vec![
        MsEnemySpawn { x: 560.0, y: g, kind: MsEnemyKind::RebelRifle, hp: 24.0 * hp_mul },
        MsEnemySpawn { x: 860.0, y: g, kind: MsEnemyKind::RebelRifle, hp: 24.0 * hp_mul },
        MsEnemySpawn { x: 1020.0, y: g - 130.0, kind: MsEnemyKind::RebelGrenadier, hp: 32.0 * hp_mul },
        MsEnemySpawn { x: 1290.0, y: g, kind: MsEnemyKind::ShieldTrooper, hp: 58.0 * hp_mul },
        MsEnemySpawn { x: 1620.0, y: g, kind: MsEnemyKind::RebelRifle, hp: 24.0 * hp_mul },
        MsEnemySpawn { x: 1850.0, y: g - 125.0, kind: MsEnemyKind::RebelGrenadier, hp: 34.0 * hp_mul },
        MsEnemySpawn { x: 2140.0, y: g, kind: MsEnemyKind::RebelTank, hp: 160.0 * hp_mul },
        MsEnemySpawn { x: 2420.0, y: 210.0, kind: MsEnemyKind::Chopper, hp: 140.0 * hp_mul },
        MsEnemySpawn { x: 2560.0, y: g, kind: MsEnemyKind::ShieldTrooper, hp: 62.0 * hp_mul },
        MsEnemySpawn { x: 2820.0, y: g, kind: MsEnemyKind::RebelRifle, hp: 26.0 * hp_mul },
        MsEnemySpawn { x: 3060.0, y: g, kind: MsEnemyKind::RebelTank, hp: 175.0 * hp_mul },
        MsEnemySpawn { x: world_w - 1320.0, y: 205.0, kind: MsEnemyKind::Chopper, hp: 150.0 * hp_mul },
    ];

    MsMissionDef {
        index,
        code,
        name,
        subtitle,
        world_w,
        spawn_x: 180.0,
        sv001_spawn_x: 430.0,
        boss_kind,
        boss_hp,
        boss_x: world_w - 290.0,
        boss_y: g,
        platforms,
        props,
        pows,
        enemies,
        palette,
    }
}

pub fn mission_def(index: usize) -> MsMissionDef {
    match index.min(TOTAL_MISSIONS - 1) {
        0 => build_mission(
            0,
            "01",
            "丛林村寨",
            "营救人质",
            MsBossKind::IronBeastT2B,
            1350.0,
            MsPalette {
                sky_top: [98, 174, 214],
                sky_bot: [238, 224, 172],
                far_mtn: [76, 128, 102],
                mid_bg: [58, 104, 68],
                ground_top: [188, 168, 118],
                ground_rock: [122, 98, 66],
                accent: [244, 152, 44],
            },
            [
                MsPickupKind::HeavyMachineGun,
                MsPickupKind::Shotgun,
                MsPickupKind::RocketLauncher,
                MsPickupKind::HeavyMachineGun,
            ],
        ),
        1 => build_mission(
            1,
            "02",
            "沙漠遗址",
            "坦克突围",
            MsBossKind::SandstormCrawler,
            1650.0,
            MsPalette {
                sky_top: [232, 166, 86],
                sky_bot: [248, 226, 168],
                far_mtn: [186, 132, 82],
                mid_bg: [164, 112, 62],
                ground_top: [224, 190, 128],
                ground_rock: [148, 106, 62],
                accent: [242, 116, 42],
            },
            [
                MsPickupKind::HeavyMachineGun,
                MsPickupKind::FlameShot,
                MsPickupKind::Shotgun,
                MsPickupKind::RocketLauncher,
            ],
        ),
        2 => build_mission(
            2,
            "03",
            "极地雪原",
            "重装飞艇",
            MsBossKind::ArcticBomber,
            1900.0,
            MsPalette {
                sky_top: [104, 146, 196],
                sky_bot: [220, 236, 248],
                far_mtn: [146, 174, 206],
                mid_bg: [118, 148, 176],
                ground_top: [232, 242, 250],
                ground_rock: [112, 134, 156],
                accent: [82, 208, 248],
            },
            [
                MsPickupKind::FlameShot,
                MsPickupKind::HeavyMachineGun,
                MsPickupKind::RocketLauncher,
                MsPickupKind::Shotgun,
            ],
        ),
        3 => build_mission(
            3,
            "04",
            "钢铁都市",
            "巷战机甲",
            MsBossKind::SteelTitanMech,
            2150.0,
            MsPalette {
                sky_top: [122, 114, 132],
                sky_bot: [236, 168, 112],
                far_mtn: [76, 78, 92],
                mid_bg: [58, 62, 74],
                ground_top: [146, 146, 152],
                ground_rock: [82, 82, 90],
                accent: [248, 194, 58],
            },
            [
                MsPickupKind::HeavyMachineGun,
                MsPickupKind::Shotgun,
                MsPickupKind::FlameShot,
                MsPickupKind::RocketLauncher,
            ],
        ),
        4 => build_mission(
            4,
            "05",
            "港湾战舰",
            "巨型潜艇",
            MsBossKind::DeepLeviathan,
            2450.0,
            MsPalette {
                sky_top: [62, 108, 148],
                sky_bot: [192, 198, 204],
                far_mtn: [58, 86, 106],
                mid_bg: [48, 72, 92],
                ground_top: [118, 132, 142],
                ground_rock: [66, 76, 86],
                accent: [244, 112, 52],
            },
            [
                MsPickupKind::RocketLauncher,
                MsPickupKind::HeavyMachineGun,
                MsPickupKind::Shotgun,
                MsPickupKind::RocketLauncher,
            ],
        ),
        _ => build_mission(
            5,
            "06",
            "摩登要塞",
            "最终决战",
            MsBossKind::MordenFlagship,
            2900.0,
            MsPalette {
                sky_top: [118, 46, 42],
                sky_bot: [242, 136, 56],
                far_mtn: [78, 44, 46],
                mid_bg: [58, 38, 42],
                ground_top: [134, 122, 112],
                ground_rock: [74, 66, 62],
                accent: [255, 204, 64],
            },
            [
                MsPickupKind::HeavyMachineGun,
                MsPickupKind::Shotgun,
                MsPickupKind::RocketLauncher,
                MsPickupKind::FlameShot,
            ],
        ),
    }
}
