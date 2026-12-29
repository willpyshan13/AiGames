//! 《魂斗罗 · 铁血重制》经典 8 关战役定义、6 种飞鹰胶囊武器与 Boss 参数。

pub const DESIGN_W: f32 = 1568.0;
pub const DESIGN_H: f32 = 720.0;
pub const TOTAL_STAGES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContraWeapon {
    Rifle,
    Spread,
    Machine,
    Laser,
    Fireball,
}

impl ContraWeapon {
    pub fn label(self) -> &'static str {
        match self {
            ContraWeapon::Rifle => "[R] 突击步枪",
            ContraWeapon::Spread => "[S] 五路散弹",
            ContraWeapon::Machine => "[M] 机关枪",
            ContraWeapon::Laser => "[L] 贯穿激光",
            ContraWeapon::Fireball => "[F] 旋转火球",
        }
    }

    pub fn base_interval(self) -> f32 {
        match self {
            ContraWeapon::Rifle => 0.19,
            ContraWeapon::Spread => 0.24,
            ContraWeapon::Machine => 0.11,
            ContraWeapon::Laser => 0.28,
            ContraWeapon::Fireball => 0.22,
        }
    }

    pub fn bullet_speed(self) -> f32 {
        match self {
            ContraWeapon::Rifle => 760.0,
            ContraWeapon::Spread => 720.0,
            ContraWeapon::Machine => 840.0,
            ContraWeapon::Laser => 1120.0,
            ContraWeapon::Fireball => 580.0,
        }
    }

    pub fn damage(self) -> f32 {
        match self {
            ContraWeapon::Rifle => 18.0,
            ContraWeapon::Spread => 19.0, // x5 orbs close-up = HUGE melt!
            ContraWeapon::Machine => 22.0,
            ContraWeapon::Laser => 42.0,
            ContraWeapon::Fireball => 34.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PickupKind {
    Spread,
    Machine,
    Laser,
    Fireball,
    Rapid,
    Barrier,
}

impl PickupKind {
    pub fn code(self) -> &'static str {
        match self {
            PickupKind::Spread => "S",
            PickupKind::Machine => "M",
            PickupKind::Laser => "L",
            PickupKind::Fireball => "F",
            PickupKind::Rapid => "R",
            PickupKind::Barrier => "B",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            PickupKind::Spread => "[S] 五路散弹",
            PickupKind::Machine => "[M] 机关枪",
            PickupKind::Laser => "[L] 贯穿激光",
            PickupKind::Fireball => "[F] 旋转火球",
            PickupKind::Rapid => "[R] 极速强化",
            PickupKind::Barrier => "[B] 无敌护盾",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformKind {
    SolidGround,
    OneWay,
    Water,
    ExplodingBridge,
    MovingSteel,
}

#[derive(Clone, Debug)]
pub struct PlatformDef {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: PlatformKind,
    pub bridge_group: Option<u8>,
    pub bridge_seg: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Runner,
    Sniper,
    Turret,
    Flier,
    AlienBug,
}

#[derive(Clone, Debug)]
pub struct EnemySpawn {
    pub x: f32,
    pub y: f32,
    pub kind: EnemyKind,
    pub hp: f32,
}

#[derive(Clone, Debug)]
pub struct PodSpawn {
    pub trigger_x: f32,
    pub trigger_y: f32,
    pub pickup: PickupKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossKind {
    FortressWall,
    LaserBarrier,
    TwinClawAlien,
    TwinCore,
    HoverShip,
    FlameMech,
    FortressTank,
    RedFalconHeart,
}

impl BossKind {
    pub fn name(self) -> &'static str {
        match self {
            BossKind::FortressWall => "防御要塞核心",
            BossKind::LaserBarrier => "铁壁激光壁垒",
            BossKind::TwinClawAlien => "巨型双钳头领",
            BossKind::TwinCore => "双子反应堆核心",
            BossKind::HoverShip => "悬浮冰霜飞船",
            BossKind::FlameMech => "重装烈焰机甲",
            BossKind::FortressTank => "重炮要塞战车",
            BossKind::RedFalconHeart => "红隼心脏 · 终极体",
        }
    }

    pub fn sprite_asset(self) -> &'static str {
        match self {
            BossKind::FortressWall | BossKind::LaserBarrier | BossKind::TwinCore => {
                "contra/boss_fortress.webp"
            }
            BossKind::HoverShip | BossKind::FlameMech | BossKind::FortressTank => {
                "contra/boss_tank.webp"
            }
            BossKind::TwinClawAlien | BossKind::RedFalconHeart => "contra/boss_alien.webp",
        }
    }
}

#[derive(Clone, Debug)]
pub struct StageDef {
    pub index: usize,
    pub code: &'static str,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub bg_asset: &'static str,
    pub is_vertical: bool,
    pub world_w: f32,
    pub world_h: f32,
    pub spawn_x: f32,
    pub spawn_y: f32,
    pub boss_kind: BossKind,
    pub boss_hp: f32,
    pub boss_x: f32,
    pub boss_y: f32,
    pub platforms: Vec<PlatformDef>,
    pub enemies: Vec<EnemySpawn>,
    pub pods: Vec<PodSpawn>,
    /// Theme colors for sculpted 2.5D terrain (top_rgb, rock_rgb, accent_rgb)
    pub palette: ([u8; 3], [u8; 3], [u8; 3]),
}

fn add_bridge(
    plats: &mut Vec<PlatformDef>,
    start_x: f32,
    y: f32,
    segments: u8,
    seg_w: f32,
    group_id: u8,
) {
    for i in 0..segments {
        plats.push(PlatformDef {
            x: start_x + i as f32 * seg_w,
            y,
            w: seg_w,
            h: 28.0,
            kind: PlatformKind::ExplodingBridge,
            bridge_group: Some(group_id),
            bridge_seg: i,
        });
    }
}

pub fn stage_def(index: usize) -> StageDef {
    let idx = index.min(TOTAL_STAGES - 1);
    match idx {
        0 => stage_1_jungle(),
        1 => stage_2_base(),
        2 => stage_3_waterfall(),
        3 => stage_4_hangar(),
        4 => stage_5_snowfield(),
        5 => stage_6_energy(),
        6 => stage_7_arsenal(),
        _ => stage_8_alien_hive(),
    }
}

fn stage_1_jungle() -> StageDef {
    let mut platforms = Vec::new();
    // Opening mossy cliff deck
    platforms.push(PlatformDef { x: 0.0, y: 470.0, w: 690.0, h: 250.0, kind: PlatformKind::SolidGround, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 240.0, y: 345.0, w: 220.0, h: 24.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
    // Iconic exploding suspension bridge #1
    add_bridge(&mut platforms, 690.0, 470.0, 5, 96.0, 0);
    // Mid jungle island + water trench below
    platforms.push(PlatformDef { x: 1170.0, y: 470.0, w: 540.0, h: 250.0, kind: PlatformKind::SolidGround, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 1260.0, y: 340.0, w: 240.0, h: 24.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 1520.0, y: 245.0, w: 180.0, h: 24.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 1710.0, y: 550.0, w: 340.0, h: 170.0, kind: PlatformKind::Water, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 1760.0, y: 430.0, w: 240.0, h: 24.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
    // Bridge #2
    platforms.push(PlatformDef { x: 2050.0, y: 470.0, w: 300.0, h: 250.0, kind: PlatformKind::SolidGround, bridge_group: None, bridge_seg: 0 });
    add_bridge(&mut platforms, 2350.0, 470.0, 4, 96.0, 1);
    // Boss Approach & Fortress Arena (matches design_contra_03_boss.png!)
    platforms.push(PlatformDef { x: 2734.0, y: 520.0, w: 1086.0, h: 200.0, kind: PlatformKind::SolidGround, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 2790.0, y: 390.0, w: 310.0, h: 26.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 2980.0, y: 270.0, w: 230.0, h: 24.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });

    let enemies = vec![
        EnemySpawn { x: 580.0, y: 470.0, kind: EnemyKind::Runner, hp: 20.0 },
        EnemySpawn { x: 860.0, y: 470.0, kind: EnemyKind::Runner, hp: 20.0 },
        EnemySpawn { x: 1080.0, y: 470.0, kind: EnemyKind::Runner, hp: 22.0 },
        EnemySpawn { x: 1380.0, y: 340.0, kind: EnemyKind::Turret, hp: 75.0 },
        EnemySpawn { x: 1580.0, y: 470.0, kind: EnemyKind::Sniper, hp: 32.0 },
        EnemySpawn { x: 1860.0, y: 430.0, kind: EnemyKind::Turret, hp: 80.0 },
        EnemySpawn { x: 2180.0, y: 470.0, kind: EnemyKind::Runner, hp: 24.0 },
        EnemySpawn { x: 2560.0, y: 470.0, kind: EnemyKind::Runner, hp: 24.0 },
        EnemySpawn { x: 2880.0, y: 390.0, kind: EnemyKind::Sniper, hp: 35.0 },
        EnemySpawn { x: 3100.0, y: 270.0, kind: EnemyKind::Turret, hp: 85.0 },
    ];

    let pods = vec![
        PodSpawn { trigger_x: 340.0, trigger_y: 200.0, pickup: PickupKind::Spread },
        PodSpawn { trigger_x: 1120.0, trigger_y: 185.0, pickup: PickupKind::Rapid },
        PodSpawn { trigger_x: 1920.0, trigger_y: 210.0, pickup: PickupKind::Laser },
        PodSpawn { trigger_x: 2620.0, trigger_y: 195.0, pickup: PickupKind::Barrier },
    ];

    StageDef {
        index: 0,
        code: "01",
        name: "热带丛林",
        subtitle: "爆炸吊桥",
        bg_asset: "contra/bg_stage_1.webp",
        is_vertical: false,
        world_w: 3820.0,
        world_h: DESIGN_H,
        spawn_x: 180.0,
        spawn_y: 430.0,
        boss_kind: BossKind::FortressWall,
        boss_hp: 950.0,
        boss_x: 3530.0,
        boss_y: 330.0,
        platforms,
        enemies,
        pods,
        palette: ([108, 168, 72], [96, 78, 56], [238, 146, 48]),
    }
}

fn build_horiz_stage(
    idx: usize,
    code: &'static str,
    name: &'static str,
    subtitle: &'static str,
    bg_asset: &'static str,
    boss_kind: BossKind,
    boss_hp: f32,
    palette: ([u8; 3], [u8; 3], [u8; 3]),
    weapon_seq: [PickupKind; 4],
) -> StageDef {
    let mut platforms = Vec::new();
    let world_w = 3680.0 + idx as f32 * 80.0;
    // Varied multi-tier run-and-gun stretches + exploding bridges + water/pit gaps
    platforms.push(PlatformDef { x: 0.0, y: 470.0, w: 720.0, h: 250.0, kind: PlatformKind::SolidGround, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 260.0, y: 350.0, w: 260.0, h: 24.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
    add_bridge(&mut platforms, 720.0, 470.0, 4, 100.0, 0);
    platforms.push(PlatformDef { x: 1120.0, y: 470.0, w: 680.0, h: 250.0, kind: PlatformKind::SolidGround, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 1240.0, y: 340.0, w: 240.0, h: 24.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 1510.0, y: 250.0, w: 220.0, h: 24.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 1800.0, y: 555.0, w: 300.0, h: 165.0, kind: PlatformKind::Water, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 1840.0, y: 430.0, w: 220.0, h: 24.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 2100.0, y: 490.0, w: 460.0, h: 230.0, kind: PlatformKind::SolidGround, bridge_group: None, bridge_seg: 0 });
    add_bridge(&mut platforms, 2560.0, 490.0, 3, 96.0, 1);
    platforms.push(PlatformDef { x: 2848.0, y: 520.0, w: world_w - 2848.0, h: 200.0, kind: PlatformKind::SolidGround, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 2920.0, y: 392.0, w: 290.0, h: 26.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
    platforms.push(PlatformDef { x: 3040.0, y: 274.0, w: 220.0, h: 24.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });

    let hp_m = 1.0 + idx as f32 * 0.16;
    let mut enemies = Vec::new();
    for i in 0..12 {
        let mut ex = 520.0 + i as f32 * 215.0;
        let kind = match (idx + i) % 4 {
            0 => EnemyKind::Runner,
            1 => EnemyKind::Turret,
            2 => EnemyKind::Sniper,
            _ => if idx >= 6 { EnemyKind::AlienBug } else { EnemyKind::Flier },
        };
        let ey = if kind == EnemyKind::Flier {
            220.0 + ((i % 3) as f32 * 60.0)
        } else {
            // Snap non-flier enemies strictly onto a real non-Water supporting platform.
            let prefer_upper = kind == EnemyKind::Turret && i % 2 == 0;
            let find_support = |x: f32, upper: bool| -> Option<f32> {
                let mut chosen: Option<f32> = None;
                for p in &platforms {
                    if p.kind == PlatformKind::Water {
                        continue;
                    }
                    if x >= p.x + 28.0 && x <= p.x + p.w - 28.0 {
                        chosen = match chosen {
                            None => Some(p.y),
                            Some(cur) => {
                                if upper {
                                    Some(cur.min(p.y))
                                } else {
                                    Some(cur.max(p.y))
                                }
                            }
                        };
                    }
                }
                chosen
            };
            match find_support(ex, prefer_upper) {
                Some(y) => y,
                None => {
                    // Nudge onto the nearest non-Water platform center within the stage.
                    let mut best: Option<(f32, f32, f32)> = None;
                    for p in &platforms {
                        if p.kind == PlatformKind::Water || p.w < 64.0 {
                            continue;
                        }
                        let cx = ex.clamp(p.x + 32.0, p.x + p.w - 32.0);
                        let dist = (cx - ex).abs();
                        if best.map_or(true, |b| dist < b.0) {
                            best = Some((dist, cx, p.y));
                        }
                    }
                    if let Some((_, cx, y)) = best {
                        ex = cx;
                        y
                    } else {
                        470.0
                    }
                }
            }
        };
        enemies.push(EnemySpawn { x: ex, y: ey, kind, hp: (26.0 + if kind == EnemyKind::Turret { 56.0 } else { 0.0 }) * hp_m });
    }

    let pods = vec![
        PodSpawn { trigger_x: 340.0, trigger_y: 200.0, pickup: weapon_seq[0] },
        PodSpawn { trigger_x: 1180.0, trigger_y: 190.0, pickup: weapon_seq[1] },
        PodSpawn { trigger_x: 1980.0, trigger_y: 190.0, pickup: weapon_seq[2] },
        PodSpawn { trigger_x: 2680.0, trigger_y: 200.0, pickup: weapon_seq[3] },
    ];

    StageDef {
        index: idx,
        code,
        name,
        subtitle,
        bg_asset,
        is_vertical: false,
        world_w,
        world_h: DESIGN_H,
        spawn_x: 170.0,
        spawn_y: 430.0,
        boss_kind,
        boss_hp,
        boss_x: world_w - 290.0,
        boss_y: 330.0,
        platforms,
        enemies,
        pods,
        palette,
    }
}

fn stage_2_base() -> StageDef {
    build_horiz_stage(
        1, "02", "军事基地", "重装防线", "contra/bg_stage_2.webp",
        BossKind::LaserBarrier, 1180.0,
        ([112, 134, 152], [64, 76, 92], [244, 128, 48]),
        [PickupKind::Spread, PickupKind::Machine, PickupKind::Rapid, PickupKind::Barrier],
    )
}

fn stage_3_waterfall() -> StageDef {
    // Classic vertical upward climbing stage!
    let world_h = 2020.0;
    let mut platforms = vec![
        PlatformDef { x: 0.0, y: 1880.0, w: DESIGN_W, h: 140.0, kind: PlatformKind::SolidGround, bridge_group: None, bridge_seg: 0 },
    ];
    for step in 0..11 {
        let y = 1760.0 - step as f32 * 119.0;
        let left_side = step % 2 == 0;
        if left_side {
            platforms.push(PlatformDef { x: 140.0, y, w: 580.0, h: 28.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
            platforms.push(PlatformDef { x: 860.0, y: y - 20.0, w: 560.0, h: 28.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
        } else {
            platforms.push(PlatformDef { x: 420.0, y, w: 720.0, h: 28.0, kind: PlatformKind::OneWay, bridge_group: None, bridge_seg: 0 });
        }
    }
    // Summit Boss Arena (full-width solid ledge so down-jump cannot drop through & edges cannot kill)
    platforms.push(PlatformDef { x: 0.0, y: 450.0, w: DESIGN_W, h: 36.0, kind: PlatformKind::SolidGround, bridge_group: None, bridge_seg: 0 });

    let mut enemies = Vec::new();
    for step in 1..10 {
        let y = 1760.0 - step as f32 * 119.0;
        enemies.push(EnemySpawn {
            x: if step % 2 == 0 { 420.0 } else { 920.0 },
            y,
            kind: if step % 3 == 0 { EnemyKind::Turret } else { EnemyKind::Sniper },
            hp: if step % 3 == 0 { 82.0 } else { 34.0 },
        });
    }
    let pods = vec![
        PodSpawn { trigger_x: 780.0, trigger_y: 1600.0, pickup: PickupKind::Spread },
        PodSpawn { trigger_x: 680.0, trigger_y: 1040.0, pickup: PickupKind::Fireball },
        PodSpawn { trigger_x: 760.0, trigger_y: 620.0, pickup: PickupKind::Rapid },
    ];
    StageDef {
        index: 2,
        code: "03",
        name: "激流瀑布",
        subtitle: "纵向上攀",
        bg_asset: "contra/bg_stage_3.webp",
        is_vertical: true,
        world_w: DESIGN_W,
        world_h,
        spawn_x: 340.0,
        spawn_y: 1830.0,
        boss_kind: BossKind::TwinClawAlien,
        boss_hp: 1380.0,
        boss_x: 1180.0,
        boss_y: 265.0,
        platforms,
        enemies,
        pods,
        palette: ([88, 174, 152], [68, 92, 108], [96, 224, 248]),
    }
}

fn stage_4_hangar() -> StageDef {
    build_horiz_stage(
        3, "04", "核心机库", "双子核心", "contra/bg_stage_4.webp",
        BossKind::TwinCore, 1480.0,
        ([116, 154, 168], [58, 74, 88], [255, 186, 62]),
        [PickupKind::Laser, PickupKind::Spread, PickupKind::Rapid, PickupKind::Barrier],
    )
}

fn stage_5_snowfield() -> StageDef {
    build_horiz_stage(
        4, "05", "极地雪原", "悬浮飞船", "contra/bg_stage_5.webp",
        BossKind::HoverShip, 1650.0,
        ([222, 236, 248], [116, 142, 168], [86, 204, 248]),
        [PickupKind::Spread, PickupKind::Fireball, PickupKind::Rapid, PickupKind::Barrier],
    )
}

fn stage_6_energy() -> StageDef {
    build_horiz_stage(
        5, "06", "能源核厂", "重装机甲", "contra/bg_stage_6.webp",
        BossKind::FlameMech, 1880.0,
        ([178, 128, 86], [76, 56, 48], [255, 134, 42]),
        [PickupKind::Machine, PickupKind::Laser, PickupKind::Spread, PickupKind::Barrier],
    )
}

fn stage_7_arsenal() -> StageDef {
    build_horiz_stage(
        6, "07", "钢铁军火", "矿车炮阵", "contra/bg_stage_7.webp",
        BossKind::FortressTank, 2120.0,
        ([138, 124, 114], [58, 52, 54], [255, 112, 48]),
        [PickupKind::Spread, PickupKind::Laser, PickupKind::Rapid, PickupKind::Barrier],
    )
}

fn stage_8_alien_hive() -> StageDef {
    build_horiz_stage(
        7, "08", "异形巢穴", "红隼心脏", "contra/bg_stage_8.webp",
        BossKind::RedFalconHeart, 2580.0,
        ([168, 72, 92], [68, 36, 52], [255, 68, 92]),
        [PickupKind::Spread, PickupKind::Rapid, PickupKind::Laser, PickupKind::Barrier],
    )
}
