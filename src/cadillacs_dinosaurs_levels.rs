//! 《恐龙快打 · 铁血清版重制》V2 原版对标关卡、四大英雄、枪械、油桶/巨石与 8 大战役定义。

pub const CD_DESIGN_W: f32 = 1568.0;
pub const CD_DESIGN_H: f32 = 720.0;
pub const CD_LANE_TOP: f32 = 395.0;
pub const CD_LANE_BOT: f32 = 650.0;
pub const CD_TOTAL_STAGES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CdHeroKind {
    Mustapha,
    Jack,
    Hannah,
    Mess,
}

impl CdHeroKind {
    pub const ALL: [Self; 4] = [Self::Mustapha, Self::Jack, Self::Hannah, Self::Mess];

    pub fn name(self) -> &'static str {
        match self {
            Self::Mustapha => "黄帽",
            Self::Jack => "杰克",
            Self::Hannah => "汉娜",
            Self::Mess => "迈斯",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Mustapha => "速度 ★★★★★",
            Self::Jack => "均衡 ★★★★☆",
            Self::Hannah => "武器 ★★★★★",
            Self::Mess => "力量 ★★★★★",
        }
    }

    pub fn dash_move_name(self) -> &'static str {
        match self {
            Self::Mustapha => "疾风飞踢!",
            Self::Jack => "滑铲重肘!",
            Self::Hannah => "滑翔飞踢!",
            Self::Mess => "野牛冲撞!",
        }
    }

    pub fn rising_move_name(self) -> &'static str {
        match self {
            Self::Mustapha => "斜上回旋飞脚!",
            Self::Jack => "升龙上勾拳!",
            Self::Hannah => "旋风踢舞!",
            Self::Mess => "烈焰重炮拳!",
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            Self::Mustapha => 365.0,
            Self::Jack => 320.0,
            Self::Hannah => 345.0,
            Self::Mess => 275.0,
        }
    }

    pub fn atk_mul(self) -> f32 {
        match self {
            Self::Mustapha => 1.05,
            Self::Jack => 1.08,
            Self::Hannah => 0.90,
            Self::Mess => 1.32,
        }
    }

    pub fn weapon_mul(self) -> f32 {
        match self {
            Self::Hannah => 1.35,
            _ => 1.0,
        }
    }

    pub fn max_hp(self) -> f32 {
        match self {
            Self::Mess => 125.0,
            Self::Hannah => 96.0,
            _ => 105.0,
        }
    }

    /// 1993 Capcom CPS-1 原版四大主角服装配色 (cap/hair, top, pants)。
    pub fn colors(self) -> ([u8; 3], [u8; 3], [u8; 3]) {
        match self {
            Self::Mustapha => ([250, 214, 48], [46, 152, 82], [244, 210, 48]),
            Self::Jack => ([138, 92, 48], [238, 236, 228], [56, 102, 178]),
            Self::Hannah => ([214, 66, 48], [218, 56, 52], [242, 240, 234]),
            Self::Mess => ([72, 62, 54], [52, 148, 86], [52, 76, 128]),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CdWeaponKind {
    Knife,
    Pipe,
    Pistol,
    Uzi,
    Shotgun,
    M16,
    Rocket,
}

impl CdWeaponKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Knife => "匕首",
            Self::Pipe => "铁管",
            Self::Pistol => "手枪",
            Self::Uzi => "乌兹冲锋枪",
            Self::Shotgun => "霰弹枪",
            Self::M16 => "M16步枪",
            Self::Rocket => "火箭筒",
        }
    }

    pub fn max_uses(self) -> u32 {
        match self {
            Self::Knife => 10,
            Self::Pipe => 8,
            Self::Pistol => 8,
            Self::Uzi => 24,
            Self::Shotgun => 6,
            Self::M16 => 32,
            Self::Rocket => 4,
        }
    }

    pub fn is_gun(self) -> bool {
        matches!(self, Self::Pistol | Self::Uzi | Self::Shotgun | Self::M16 | Self::Rocket)
    }

    pub fn damage(self) -> f32 {
        match self {
            Self::Knife => 26.0,
            Self::Pipe => 32.0,
            Self::Pistol => 34.0,
            Self::Uzi => 24.0,
            Self::Shotgun => 68.0,
            Self::M16 => 40.0,
            Self::Rocket => 105.0,
        }
    }

    pub fn fire_cd(self) -> f32 {
        match self {
            Self::Uzi => 0.11,
            Self::M16 => 0.14,
            Self::Pistol | Self::Shotgun | Self::Rocket => 0.24,
            Self::Knife | Self::Pipe => 0.20,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdCrateKind {
    WoodenCrate,
    BlueBarrel,
    Boulder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdFoodKind {
    Fries,
    Burger,
    RoastMeat,
    Lobster,
}

impl CdFoodKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Fries => "薯条",
            Self::Burger => "汉堡",
            Self::RoastMeat => "烤肉",
            Self::Lobster => "大龙虾",
        }
    }

    pub fn heal_pct(self) -> f32 {
        match self {
            Self::Fries => 0.22,
            Self::Burger => 0.40,
            Self::RoastMeat => 0.72,
            Self::Lobster => 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdPickupKind {
    Weapon(CdWeaponKind),
    Food(CdFoodKind),
    GoldBar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdEnemyKind {
    PunkThug,
    KnifeHood,
    Biker,
    Velociraptor,
    FatCharger,
}

impl CdEnemyKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::PunkThug => "莫西干暴徒",
            Self::KnifeHood => "飞刀混混",
            Self::Biker => "暴走摩托党",
            Self::Velociraptor => "迅猛龙",
            Self::FatCharger => "重装胖汉",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdBossKind {
    Vice,
    Butcher,
    Hogg,
    Slice,
    Morgan,
    Parasite,
    SliceMutation,
    Fessenden,
}

impl CdBossKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Vice => "副官 · 维斯",
            Self::Butcher => "屠夫 · 布切尔",
            Self::Hogg => "机车头目 · 霍格",
            Self::Slice => "幻影 · 斯莱斯",
            Self::Morgan => "狂暴摩根",
            Self::Parasite => "寄生恐兽",
            Self::SliceMutation => "切片恐兽",
            Self::Fessenden => "天灾博士 · 费森登",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CdCrateSpawn {
    pub x: f32,
    pub y: f32,
    pub kind: CdCrateKind,
    pub drop: CdPickupKind,
}

#[derive(Clone, Debug)]
pub struct CdWaveDef {
    pub lock_x: f32,
    pub spawns: Vec<(f32, f32, CdEnemyKind, f32)>,
}

#[derive(Clone, Copy, Debug)]
pub struct CdPalette {
    pub sky_top: [u8; 3],
    pub sky_bot: [u8; 3],
    pub skyline: [u8; 3],
    pub road: [u8; 3],
    pub curb: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct CdStageDef {
    pub index: usize,
    pub code: &'static str,
    pub name: &'static str,
    pub has_cadillac: bool,
    pub has_volcano_rocks: bool,
    pub world_w: f32,
    pub boss_kind: CdBossKind,
    pub boss_hp: f32,
    pub boss_bars: u8,
    pub crates: Vec<CdCrateSpawn>,
    pub waves: Vec<CdWaveDef>,
    pub palette: CdPalette,
}

fn make_stage_content(index: usize) -> (f32, bool, Vec<CdCrateSpawn>, Vec<CdWaveDef>) {
    let m = 1.0 + index as f32 * 0.14;
    match index {
        // 01 海中都市：天台暴徒 → 电梯飞刀与油桶伏击(霰弹枪) → 废墟迅猛龙冲锋 → 维斯
        0 => (
            3680.0,
            false,
            vec![
                CdCrateSpawn { x: 600.0, y: 472.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Shotgun) },
                CdCrateSpawn { x: 1080.0, y: 590.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::RoastMeat) },
                CdCrateSpawn { x: 1680.0, y: 468.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Knife) },
                CdCrateSpawn { x: 2220.0, y: 575.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::Burger) },
                CdCrateSpawn { x: 2780.0, y: 495.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Weapon(CdWeaponKind::Pistol) },
                CdCrateSpawn { x: 3040.0, y: 608.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Food(CdFoodKind::RoastMeat) },
            ],
            vec![
                CdWaveDef {
                    lock_x: 0.0,
                    spawns: vec![
                        (800.0, 480.0, CdEnemyKind::PunkThug, 52.0 * m),
                        (930.0, 565.0, CdEnemyKind::PunkThug, 52.0 * m),
                        (1160.0, 515.0, CdEnemyKind::Velociraptor, 66.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 1120.0,
                    spawns: vec![
                        (1940.0, 462.0, CdEnemyKind::KnifeHood, 62.0 * m),
                        (2060.0, 595.0, CdEnemyKind::KnifeHood, 62.0 * m),
                        (1220.0, 540.0, CdEnemyKind::PunkThug, 56.0 * m),
                        (2200.0, 520.0, CdEnemyKind::FatCharger, 88.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 2040.0,
                    spawns: vec![
                        (2860.0, 470.0, CdEnemyKind::Velociraptor, 76.0 * m),
                        (2980.0, 590.0, CdEnemyKind::Velociraptor, 76.0 * m),
                        (2120.0, 515.0, CdEnemyKind::KnifeHood, 65.0 * m),
                    ],
                },
            ],
        ),
        // 02 迷雾沼泽：双迅猛龙伏击 + 巨石 + 乌兹 → 重装胖汉夹击 → 布切尔
        1 => (
            3820.0,
            false,
            vec![
                CdCrateSpawn { x: 640.0, y: 485.0, kind: CdCrateKind::Boulder, drop: CdPickupKind::Weapon(CdWeaponKind::Uzi) },
                CdCrateSpawn { x: 1160.0, y: 585.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::Burger) },
                CdCrateSpawn { x: 1780.0, y: 465.0, kind: CdCrateKind::Boulder, drop: CdPickupKind::Weapon(CdWeaponKind::Pipe) },
                CdCrateSpawn { x: 2360.0, y: 575.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Food(CdFoodKind::RoastMeat) },
                CdCrateSpawn { x: 2940.0, y: 495.0, kind: CdCrateKind::Boulder, drop: CdPickupKind::Weapon(CdWeaponKind::Shotgun) },
                CdCrateSpawn { x: 3200.0, y: 605.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::GoldBar },
            ],
            vec![
                CdWaveDef {
                    lock_x: 0.0,
                    spawns: vec![
                        (860.0, 468.0, CdEnemyKind::Velociraptor, 68.0 * m),
                        (1020.0, 592.0, CdEnemyKind::Velociraptor, 68.0 * m),
                        (1180.0, 520.0, CdEnemyKind::PunkThug, 55.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 1180.0,
                    spawns: vec![
                        (1980.0, 470.0, CdEnemyKind::FatCharger, 96.0 * m),
                        (1240.0, 575.0, CdEnemyKind::FatCharger, 96.0 * m),
                        (2160.0, 525.0, CdEnemyKind::KnifeHood, 65.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 2140.0,
                    spawns: vec![
                        (2920.0, 468.0, CdEnemyKind::Velociraptor, 78.0 * m),
                        (3080.0, 598.0, CdEnemyKind::FatCharger, 102.0 * m),
                        (2200.0, 520.0, CdEnemyKind::PunkThug, 60.0 * m),
                        (3180.0, 515.0, CdEnemyKind::KnifeHood, 68.0 * m),
                    ],
                },
            ],
        ),
        // 03 死亡沙漠：凯迪拉克公路飙车 + 暴走摩托编队 + 路边木箱/油桶 → 霍格
        2 => (
            4480.0,
            false,
            vec![
                CdCrateSpawn { x: 760.0, y: 490.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::GoldBar },
                CdCrateSpawn { x: 1380.0, y: 585.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Shotgun) },
                CdCrateSpawn { x: 2040.0, y: 472.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::RoastMeat) },
                CdCrateSpawn { x: 2680.0, y: 575.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Uzi) },
                CdCrateSpawn { x: 3320.0, y: 490.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::Burger) },
                CdCrateSpawn { x: 3780.0, y: 605.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Food(CdFoodKind::Lobster) },
            ],
            vec![
                CdWaveDef {
                    lock_x: 0.0,
                    spawns: vec![
                        (920.0, 480.0, CdEnemyKind::Biker, 64.0 * m),
                        (1080.0, 585.0, CdEnemyKind::Biker, 64.0 * m),
                        (1280.0, 525.0, CdEnemyKind::PunkThug, 55.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 1420.0,
                    spawns: vec![
                        (2120.0, 468.0, CdEnemyKind::Biker, 72.0 * m),
                        (2280.0, 595.0, CdEnemyKind::Biker, 72.0 * m),
                        (1540.0, 530.0, CdEnemyKind::KnifeHood, 66.0 * m),
                        (2420.0, 525.0, CdEnemyKind::Velociraptor, 76.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 2760.0,
                    spawns: vec![
                        (3480.0, 472.0, CdEnemyKind::Biker, 78.0 * m),
                        (3620.0, 595.0, CdEnemyKind::FatCharger, 102.0 * m),
                        (2840.0, 525.0, CdEnemyKind::Biker, 78.0 * m),
                        (3720.0, 515.0, CdEnemyKind::Velociraptor, 82.0 * m),
                    ],
                },
            ],
        ),
        // 04 杰克汽修厂：近身飞刀混混伏击 + M16 步枪 + 重装蓝油桶 → 斯莱斯
        3 => (
            3820.0,
            false,
            vec![
                CdCrateSpawn { x: 600.0, y: 472.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::M16) },
                CdCrateSpawn { x: 1140.0, y: 588.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::Fries) },
                CdCrateSpawn { x: 1760.0, y: 468.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Pipe) },
                CdCrateSpawn { x: 2340.0, y: 572.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::RoastMeat) },
                CdCrateSpawn { x: 2920.0, y: 492.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Shotgun) },
                CdCrateSpawn { x: 3180.0, y: 605.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::GoldBar },
            ],
            vec![
                CdWaveDef {
                    lock_x: 0.0,
                    spawns: vec![
                        (820.0, 472.0, CdEnemyKind::KnifeHood, 64.0 * m),
                        (960.0, 588.0, CdEnemyKind::KnifeHood, 64.0 * m),
                        (1140.0, 520.0, CdEnemyKind::PunkThug, 58.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 1180.0,
                    spawns: vec![
                        (1960.0, 468.0, CdEnemyKind::KnifeHood, 68.0 * m),
                        (1240.0, 540.0, CdEnemyKind::FatCharger, 98.0 * m),
                        (2140.0, 595.0, CdEnemyKind::PunkThug, 60.0 * m),
                        (2260.0, 515.0, CdEnemyKind::KnifeHood, 68.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 2140.0,
                    spawns: vec![
                        (2920.0, 465.0, CdEnemyKind::KnifeHood, 72.0 * m),
                        (3040.0, 592.0, CdEnemyKind::FatCharger, 108.0 * m),
                        (2220.0, 520.0, CdEnemyKind::KnifeHood, 72.0 * m),
                    ],
                },
            ],
        ),
        // 05 烈焰深山：峡谷伏击 + 火山落石危险 + 乌兹/火箭筒 → 狂暴摩根
        4 => (
            3960.0,
            true,
            vec![
                CdCrateSpawn { x: 640.0, y: 478.0, kind: CdCrateKind::Boulder, drop: CdPickupKind::Weapon(CdWeaponKind::Uzi) },
                CdCrateSpawn { x: 1180.0, y: 585.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::RoastMeat) },
                CdCrateSpawn { x: 1840.0, y: 470.0, kind: CdCrateKind::Boulder, drop: CdPickupKind::Weapon(CdWeaponKind::Rocket) },
                CdCrateSpawn { x: 2440.0, y: 572.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Food(CdFoodKind::Burger) },
                CdCrateSpawn { x: 3040.0, y: 492.0, kind: CdCrateKind::Boulder, drop: CdPickupKind::Weapon(CdWeaponKind::M16) },
                CdCrateSpawn { x: 3320.0, y: 605.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::Lobster) },
            ],
            vec![
                CdWaveDef {
                    lock_x: 0.0,
                    spawns: vec![
                        (840.0, 475.0, CdEnemyKind::PunkThug, 60.0 * m),
                        (980.0, 585.0, CdEnemyKind::Velociraptor, 76.0 * m),
                        (1200.0, 520.0, CdEnemyKind::KnifeHood, 66.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 1240.0,
                    spawns: vec![
                        (2040.0, 468.0, CdEnemyKind::FatCharger, 102.0 * m),
                        (2180.0, 592.0, CdEnemyKind::Velociraptor, 80.0 * m),
                        (1300.0, 540.0, CdEnemyKind::KnifeHood, 68.0 * m),
                        (2320.0, 518.0, CdEnemyKind::PunkThug, 62.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 2260.0,
                    spawns: vec![
                        (3040.0, 468.0, CdEnemyKind::Velociraptor, 82.0 * m),
                        (3180.0, 595.0, CdEnemyKind::Velociraptor, 82.0 * m),
                        (2340.0, 515.0, CdEnemyKind::FatCharger, 108.0 * m),
                    ],
                },
            ],
        ),
        // 06 地下反应堆：重装胖汉 + 迅猛龙钳形包围 + 高爆蓝油桶 + M16 → 寄生恐兽
        5 => (
            3960.0,
            false,
            vec![
                CdCrateSpawn { x: 620.0, y: 472.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::M16) },
                CdCrateSpawn { x: 1180.0, y: 585.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Food(CdFoodKind::RoastMeat) },
                CdCrateSpawn { x: 1840.0, y: 468.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Shotgun) },
                CdCrateSpawn { x: 2440.0, y: 572.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::Burger) },
                CdCrateSpawn { x: 3060.0, y: 492.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Rocket) },
                CdCrateSpawn { x: 3340.0, y: 605.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::Lobster) },
            ],
            vec![
                CdWaveDef {
                    lock_x: 0.0,
                    spawns: vec![
                        (860.0, 472.0, CdEnemyKind::FatCharger, 102.0 * m),
                        (1020.0, 588.0, CdEnemyKind::Velociraptor, 76.0 * m),
                        (1200.0, 520.0, CdEnemyKind::KnifeHood, 66.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 1240.0,
                    spawns: vec![
                        (2040.0, 465.0, CdEnemyKind::Velociraptor, 80.0 * m),
                        (1300.0, 540.0, CdEnemyKind::FatCharger, 106.0 * m),
                        (2180.0, 595.0, CdEnemyKind::FatCharger, 106.0 * m),
                        (2320.0, 515.0, CdEnemyKind::Velociraptor, 80.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 2260.0,
                    spawns: vec![
                        (3040.0, 468.0, CdEnemyKind::FatCharger, 112.0 * m),
                        (3180.0, 592.0, CdEnemyKind::KnifeHood, 72.0 * m),
                        (2340.0, 520.0, CdEnemyKind::Velociraptor, 84.0 * m),
                    ],
                },
            ],
        ),
        // 07 生化实验室：恐龙潮 + 火箭筒/M16 → 切片恐兽
        6 => (
            4100.0,
            false,
            vec![
                CdCrateSpawn { x: 620.0, y: 472.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Rocket) },
                CdCrateSpawn { x: 1220.0, y: 585.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::RoastMeat) },
                CdCrateSpawn { x: 1920.0, y: 468.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::M16) },
                CdCrateSpawn { x: 2560.0, y: 572.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::Burger) },
                CdCrateSpawn { x: 3180.0, y: 492.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Rocket) },
                CdCrateSpawn { x: 3480.0, y: 605.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::Lobster) },
            ],
            vec![
                CdWaveDef {
                    lock_x: 0.0,
                    spawns: vec![
                        (860.0, 468.0, CdEnemyKind::Velociraptor, 80.0 * m),
                        (1000.0, 588.0, CdEnemyKind::Velociraptor, 80.0 * m),
                        (1180.0, 520.0, CdEnemyKind::KnifeHood, 70.0 * m),
                        (1300.0, 485.0, CdEnemyKind::PunkThug, 62.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 1320.0,
                    spawns: vec![
                        (2120.0, 465.0, CdEnemyKind::Velociraptor, 84.0 * m),
                        (2240.0, 595.0, CdEnemyKind::FatCharger, 108.0 * m),
                        (1380.0, 540.0, CdEnemyKind::Velociraptor, 84.0 * m),
                        (2380.0, 515.0, CdEnemyKind::KnifeHood, 72.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 2380.0,
                    spawns: vec![
                        (3180.0, 468.0, CdEnemyKind::Velociraptor, 86.0 * m),
                        (3300.0, 592.0, CdEnemyKind::Velociraptor, 86.0 * m),
                        (2460.0, 520.0, CdEnemyKind::FatCharger, 114.0 * m),
                        (3400.0, 515.0, CdEnemyKind::KnifeHood, 74.0 * m),
                    ],
                },
            ],
        ),
        // 08 终极核心：全兵种精英车轮战 + 火箭筒 + 大龙虾 → 天灾博士·费森登(4血条)
        _ => (
            4280.0,
            false,
            vec![
                CdCrateSpawn { x: 620.0, y: 472.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Rocket) },
                CdCrateSpawn { x: 1260.0, y: 585.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::Lobster) },
                CdCrateSpawn { x: 1960.0, y: 468.0, kind: CdCrateKind::Boulder, drop: CdPickupKind::Weapon(CdWeaponKind::M16) },
                CdCrateSpawn { x: 2660.0, y: 572.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Food(CdFoodKind::RoastMeat) },
                CdCrateSpawn { x: 3320.0, y: 492.0, kind: CdCrateKind::BlueBarrel, drop: CdPickupKind::Weapon(CdWeaponKind::Rocket) },
                CdCrateSpawn { x: 3640.0, y: 605.0, kind: CdCrateKind::WoodenCrate, drop: CdPickupKind::Food(CdFoodKind::Lobster) },
            ],
            vec![
                CdWaveDef {
                    lock_x: 0.0,
                    spawns: vec![
                        (860.0, 472.0, CdEnemyKind::PunkThug, 64.0 * m),
                        (1000.0, 588.0, CdEnemyKind::KnifeHood, 72.0 * m),
                        (1180.0, 520.0, CdEnemyKind::Velociraptor, 84.0 * m),
                        (1300.0, 488.0, CdEnemyKind::FatCharger, 108.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 1380.0,
                    spawns: vec![
                        (2180.0, 465.0, CdEnemyKind::Velociraptor, 88.0 * m),
                        (2320.0, 595.0, CdEnemyKind::Velociraptor, 88.0 * m),
                        (1440.0, 535.0, CdEnemyKind::FatCharger, 114.0 * m),
                        (2460.0, 515.0, CdEnemyKind::KnifeHood, 74.0 * m),
                    ],
                },
                CdWaveDef {
                    lock_x: 2520.0,
                    spawns: vec![
                        (3320.0, 468.0, CdEnemyKind::FatCharger, 118.0 * m),
                        (3460.0, 592.0, CdEnemyKind::Velociraptor, 90.0 * m),
                        (2600.0, 520.0, CdEnemyKind::KnifeHood, 78.0 * m),
                        (3560.0, 515.0, CdEnemyKind::Velociraptor, 90.0 * m),
                    ],
                },
            ],
        ),
    }
}

fn build_stage(
    index: usize,
    code: &'static str,
    name: &'static str,
    has_cadillac: bool,
    boss_kind: CdBossKind,
    boss_hp: f32,
    boss_bars: u8,
    palette: CdPalette,
) -> CdStageDef {
    let (world_w, has_volcano_rocks, crates, waves) = make_stage_content(index);
    CdStageDef {
        index,
        code,
        name,
        has_cadillac,
        has_volcano_rocks,
        world_w,
        boss_kind,
        boss_hp,
        boss_bars,
        crates,
        waves,
        palette,
    }
}

pub fn stage_def(index: usize) -> CdStageDef {
    match index.min(CD_TOTAL_STAGES - 1) {
        0 => build_stage(
            0, "01", "海中都市", false, CdBossKind::Vice, 420.0, 2,
            CdPalette { sky_top: [54, 134, 214], sky_bot: [164, 218, 248], skyline: [74, 92, 114], road: [98, 96, 94], curb: [148, 144, 132] },
        ),
        1 => build_stage(
            1, "02", "迷雾沼泽", false, CdBossKind::Butcher, 520.0, 2,
            CdPalette { sky_top: [74, 128, 114], sky_bot: [182, 214, 168], skyline: [54, 88, 66], road: [108, 102, 74], curb: [78, 118, 66] },
        ),
        2 => build_stage(
            2, "03", "死亡沙漠", true, CdBossKind::Hogg, 640.0, 2,
            CdPalette { sky_top: [224, 134, 62], sky_bot: [248, 216, 138], skyline: [164, 92, 54], road: [82, 78, 76], curb: [186, 122, 68] },
        ),
        3 => build_stage(
            3, "04", "杰克汽修厂", false, CdBossKind::Slice, 740.0, 3,
            CdPalette { sky_top: [58, 74, 104], sky_bot: [166, 142, 128], skyline: [48, 56, 72], road: [88, 92, 98], curb: [152, 142, 122] },
        ),
        4 => build_stage(
            4, "05", "烈焰深山", false, CdBossKind::Morgan, 860.0, 3,
            CdPalette { sky_top: [148, 48, 36], sky_bot: [248, 166, 62], skyline: [92, 42, 36], road: [112, 86, 62], curb: [158, 102, 54] },
        ),
        5 => build_stage(
            5, "06", "地下反应堆", false, CdBossKind::Parasite, 980.0, 3,
            CdPalette { sky_top: [46, 56, 78], sky_bot: [112, 152, 138], skyline: [38, 46, 62], road: [72, 78, 84], curb: [104, 142, 128] },
        ),
        6 => build_stage(
            6, "07", "生化实验室", false, CdBossKind::SliceMutation, 1120.0, 3,
            CdPalette { sky_top: [38, 62, 86], sky_bot: [88, 168, 152], skyline: [42, 54, 68], road: [76, 86, 94], curb: [96, 178, 166] },
        ),
        _ => build_stage(
            7, "08", "终极核心", false, CdBossKind::Fessenden, 1360.0, 4,
            CdPalette { sky_top: [62, 28, 36], sky_bot: [154, 72, 68], skyline: [46, 22, 28], road: [66, 64, 72], curb: [148, 82, 74] },
        ),
    }
}
