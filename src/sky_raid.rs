use super::*;

// ============================================================================
// ART ASSETS & 9-SLICE HELPERS
// ============================================================================

pub(super) struct SkyRaidArt {
    pub backdrop: Handle<Image>,
    pub player: Handle<Image>,
    pub scout: Handle<Image>,
    pub cruiser: Handle<Image>,
    pub sniper: Handle<Image>,
    pub boss: Handle<Image>,
    pub asteroid: Handle<Image>,
    pub wingman: Handle<Image>,
    pub crystal: Handle<Image>,
    pub explosion: Handle<Image>,
    pub shield_ring: Handle<Image>,
    pub overdrive_ring: Handle<Image>,
    pub panel_cyan: Handle<Image>,
    pub panel_amber: Handle<Image>,
    pub panel_crimson: Handle<Image>,
    pub panel_emerald: Handle<Image>,
    pub panel_purple: Handle<Image>,
    pub pod_emp: Handle<Image>,
    pub pod_overdrive: Handle<Image>,
    pub pod_overdrive_active: Handle<Image>,
    pub ico_missile: Handle<Image>,
    pub ico_spread: Handle<Image>,
    pub ico_wingman: Handle<Image>,
    pub ico_shield: Handle<Image>,
    pub ico_emp: Handle<Image>,
    pub ico_overdrive: Handle<Image>,
    pub ico_refresh: Handle<Image>,
}

pub(super) fn load_sky_raid_art(assets: &AssetServer) -> SkyRaidArt {
    let p = |name: &str| assets.load(image_asset_path(&format!("sky/{name}")));
    SkyRaidArt {
        backdrop: p("orbital-backdrop-v2.png"),
        player: p("player-fighter-v1.png"),
        scout: p("enemy-fighter-v1.png"),
        cruiser: p("enemy-cruiser-v2.png"),
        sniper: p("enemy-sniper-v2.png"),
        boss: p("boss-mothership-v1.png"),
        asteroid: p("asteroid-v1.png"),
        wingman: p("wingman-drone.png"),
        crystal: p("crystal-star.png"),
        explosion: p("explosion-burst.png"),
        shield_ring: p("shield-ring.png"),
        overdrive_ring: p("overdrive-ring.png"),
        panel_cyan: p("hud-panel-cyan.png"),
        panel_amber: p("hud-panel-amber.png"),
        panel_crimson: p("hud-panel-crimson.png"),
        panel_emerald: p("hud-panel-emerald.png"),
        panel_purple: p("hud-panel-purple.png"),
        pod_emp: p("pod-emp.png"),
        pod_overdrive: p("pod-overdrive.png"),
        pod_overdrive_active: p("pod-overdrive-active.png"),
        ico_missile: p("ico-missile.png"),
        ico_spread: p("ico-spread.png"),
        ico_wingman: p("ico-wingman.png"),
        ico_shield: p("ico-shield.png"),
        ico_emp: p("ico-emp.png"),
        ico_overdrive: p("ico-overdrive.png"),
        ico_refresh: p("ico-refresh.png"),
    }
}

const SKY_CYAN: Color = Color::srgb_u8(0, 229, 255);
const SKY_CYAN_SOFT: Color = Color::srgb_u8(156, 232, 255);
const SKY_EMERALD: Color = Color::srgb_u8(0, 245, 160);
const SKY_AMBER: Color = Color::srgb_u8(255, 182, 42);
const SKY_GOLD: Color = Color::srgb_u8(255, 224, 96);
const SKY_CRIMSON: Color = Color::srgb_u8(255, 56, 92);
const SKY_MAGENTA: Color = Color::srgb_u8(255, 54, 148);
const SKY_CORAL: Color = Color::srgb_u8(255, 118, 52);
const SKY_PURPLE: Color = Color::srgb_u8(196, 120, 255);
const SKY_WHITE: Color = Color::srgb_u8(242, 249, 255);

fn sky_panel_image(img: Handle<Image>) -> ImageNode {
    ImageNode::new(img).with_mode(NodeImageMode::Sliced(TextureSlicer {
        border: BorderRect::all(28.),
        max_corner_scale: 0.45,
        ..default()
    }))
}

// ============================================================================
// CORE DATA TYPES
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SkyEnemyKind {
    Scout,
    Cruiser,
    Sniper,
}

#[derive(Clone)]
pub(super) struct SkyEnemy {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: u16,
    pub max_hp: u16,
    pub kind: SkyEnemyKind,
    pub fire_cd: f32,
    pub aim_timer: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SkyShotKind {
    Plasma,
    WingLaser,
    EnemyOrb,
    EnemyCoral,
    SniperBeam,
}

#[derive(Clone)]
pub(super) struct SkyShot {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub dmg: u16,
    pub friendly: bool,
    pub kind: SkyShotKind,
    pub grazed: bool,
}

#[derive(Clone)]
pub(super) struct SkyMissile {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub trail: Vec<(f32, f32)>,
}

#[derive(Clone)]
pub(super) struct SkyCrystal {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

#[derive(Clone)]
pub(super) struct SkyExplosion {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Clone)]
pub(super) struct SkyShockwave {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub max_radius: f32,
    pub life: f32,
    pub is_emp: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SkyPopupColor {
    Cyan,
    Gold,
    Emerald,
    Crimson,
}

#[derive(Clone)]
pub(super) struct SkyPopup {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub sub: Option<String>,
    pub color: SkyPopupColor,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Clone)]
pub(super) struct SkyBoss {
    pub x: f32,
    pub y: f32,
    pub hp: u16,
    pub max_hp: u16,
    pub phase: u8,
    pub move_phase: f32,
    pub left_turret_hp: u16,
    pub left_turret_max: u16,
    pub right_turret_hp: u16,
    pub right_turret_max: u16,
    pub fire_cd: f32,
    pub laser_state: u8, // 0 idle, 1 telegraph, 2 firing
    pub laser_timer: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SkyUpgrade {
    HomingMissiles,
    SpreadOverload,
    WingmanSquad,
    AegisShield,
    EmpReload,
    OverdriveCore,
}

impl SkyUpgrade {
    fn meta(self, g: &SkyGame) -> (Color, &'static str, String, &'static str, &'static str, &'static str, u8) {
        match self {
            Self::HomingMissiles => (
                SKY_PURPLE,
                "史诗",
                if g.missile_level == 0 {
                    "NEW".into()
                } else {
                    format!("LV.{}→{}", g.missile_level, g.missile_level + 1)
                },
                "追踪导弹荚舱",
                "自动发射寻的导弹，优先锁定高威胁狙击机与 Boss 翼炮台。",
                "导弹伤害 180%  ·  冷却缩短  ·  范围爆破",
                4,
            ),
            Self::SpreadOverload => (
                SKY_CYAN,
                "稀有",
                format!("LV.{}→{}", g.spread_level, (g.spread_level + 1).min(5)),
                "超载五联散射",
                "主炮弹道增加，射速 +18%；满级后拾取晶星加速触发暴走。",
                "火力覆盖 +45%  ·  弹速提升  ·  暴走联动",
                3,
            ),
            Self::WingmanSquad => (
                SKY_EMERALD,
                "战术",
                if g.wingmen == 0 {
                    "+2 僚机".into()
                } else {
                    "强化激光".into()
                },
                "双翼脉冲僚机",
                "部署 2 台护航浮游炮协同激光压制，并额外恢复 1 格护盾。",
                "护盾充能 +10%  ·  持续激光  ·  防弹护航",
                3,
            ),
            Self::AegisShield => (
                SKY_EMERALD,
                "防御",
                "满护盾".into(),
                "宙斯盾能源修复",
                "立即补满战机护盾，并扩大磁吸晶星的自动回收半径。",
                "护盾恢复  ·  磁吸 +35%  ·  无敌延长",
                3,
            ),
            Self::EmpReload => (
                SKY_CYAN,
                "战术",
                "EMP +2".into(),
                "脉冲清屏扩容",
                "立即补充 2 枚 EMP 电磁脉冲，释放时可清除全屏弹幕并转为晶星。",
                "清屏转分  ·  范围伤害  ·  紧急脱险",
                3,
            ),
            Self::OverdriveCore => (
                SKY_GOLD,
                "史诗",
                "充能 +45%".into(),
                "黄金过载核心",
                "大幅加快暴走能量积攒速度，激活期间持续发射贯穿黄金光束。",
                "暴走充能 +45%  ·  光束加粗  ·  射速暴涨",
                4,
            ),
        }
    }

    fn icon(self, art: &SkyRaidArt) -> Handle<Image> {
        match self {
            Self::HomingMissiles => art.ico_missile.clone(),
            Self::SpreadOverload => art.ico_spread.clone(),
            Self::WingmanSquad => art.ico_wingman.clone(),
            Self::AegisShield => art.ico_shield.clone(),
            Self::EmpReload => art.ico_emp.clone(),
            Self::OverdriveCore => art.ico_overdrive.clone(),
        }
    }
}

#[derive(Resource, Default)]
pub(super) struct SkyHold {
    pub active: bool,
    pub offset: Vec2,
    pub pointer_id: Option<u64>,
}

pub(super) struct SkyGame {
    pub x: f32,
    pub y: f32,
    pub target_x: f32,
    pub target_y: f32,
    pub score: u32,
    pub lives: u8,
    pub max_lives: u8,
    pub combo: u32,
    pub max_combo: u32,
    pub stage: u32,
    pub wave_in_stage: u8,
    pub sector_kills: u32,
    pub cooldown: f32,
    pub missile_cd: f32,
    pub invuln: f32,
    pub spawn_clock: f32,
    pub redraw: f32,
    pub star_scroll: f32,
    pub wave_counter: u32,
    pub enemies: Vec<SkyEnemy>,
    pub shots: Vec<SkyShot>,
    pub missiles: Vec<SkyMissile>,
    pub crystals: Vec<SkyCrystal>,
    pub explosions: Vec<SkyExplosion>,
    pub shockwaves: Vec<SkyShockwave>,
    pub popups: Vec<SkyPopup>,
    pub boss: Option<SkyBoss>,
    pub boss_round: u32,
    pub enemies_defeated: u32,
    pub bosses_defeated: u32,
    pub next_boss_score: u32,
    pub spread_level: u8,
    pub missile_level: u8,
    pub wingmen: u8,
    pub emp_count: u8,
    pub overdrive: f32,
    pub overdrive_timer: f32,
    pub overdrive_rate: f32,
    pub magnet_radius: f32,
    pub dragging: bool,
    pub has_interacted: bool,
    pub time_scale: f32,
    pub paused: bool,
    pub roguelike_choices: Option<[SkyUpgrade; 3]>,
    pub rerolls_left: u8,
    pub sector_cleared_label: String,
    pub feedback: String,
    pub failed: bool,
    pub rng_state: u32,
    pub demo_frozen: bool,
}

impl SkyGame {
    pub(super) fn new() -> Self {
        let mut g = Self {
            x: 0.5,
            y: 0.75,
            target_x: 0.5,
            target_y: 0.75,
            score: 0,
            lives: 3,
            max_lives: 3,
            combo: 0,
            max_combo: 0,
            stage: 1,
            wave_in_stage: 1,
            sector_kills: 0,
            cooldown: 0.,
            missile_cd: 0.6,
            invuln: 0.,
            spawn_clock: 0.3,
            redraw: 0.,
            star_scroll: 0.,
            wave_counter: 0,
            enemies: vec![],
            shots: vec![],
            missiles: vec![],
            crystals: vec![],
            explosions: vec![],
            shockwaves: vec![],
            popups: vec![],
            boss: None,
            boss_round: 0,
            enemies_defeated: 0,
            bosses_defeated: 0,
            next_boss_score: 680,
            spread_level: 2,
            missile_level: 0,
            wingmen: 2,
            emp_count: 2,
            overdrive: 0.25,
            overdrive_timer: 0.,
            overdrive_rate: 1.0,
            magnet_radius: 0.26,
            dragging: false,
            has_interacted: false,
            time_scale: 1.0,
            paused: false,
            roguelike_choices: None,
            rerolls_left: 1,
            sector_cleared_label: "SECTOR 01  //  星区清空".into(),
            feedback: "全屏任意拖动 2D 飞行，松开手指进入子弹时间。".into(),
            failed: false,
            rng_state: 0x2026_1221,
            demo_frozen: false,
        };
        g.spawn_wave();
        g
    }

    pub(super) fn reset(&mut self) {
        *self = Self::new();
    }

    fn rand_f32(&mut self) -> f32 {
        let mut x = self.rng_state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng_state = x;
        (x as f32) / (u32::MAX as f32)
    }

    pub(super) fn move_x(&mut self, delta: f32) {
        if !self.failed && !self.paused && self.roguelike_choices.is_none() {
            self.x = (self.x + delta).clamp(0.08, 0.92);
            self.target_x = self.x;
            self.has_interacted = true;
        }
    }

    pub(super) fn move_2d(&mut self, dx: f32, dy: f32) {
        if !self.failed && !self.paused && self.roguelike_choices.is_none() {
            self.x = (self.x + dx).clamp(0.07, 0.93);
            self.y = (self.y + dy).clamp(0.18, 0.87);
            self.target_x = self.x;
            self.target_y = self.y;
            self.has_interacted = true;
        }
    }

    pub(super) fn set_drag_target(&mut self, nx: f32, ny: f32) {
        if !self.failed && !self.paused && self.roguelike_choices.is_none() {
            self.target_x = nx.clamp(0.07, 0.93);
            self.target_y = ny.clamp(0.18, 0.87);
            self.has_interacted = true;
        }
    }

    pub(super) fn trigger_emp(&mut self) -> bool {
        if self.failed || self.paused || self.roguelike_choices.is_some() || self.emp_count == 0 {
            return false;
        }
        self.emp_count -= 1;
        self.shockwaves.push(SkyShockwave {
            x: self.x,
            y: self.y,
            radius: 0.04,
            max_radius: 0.95,
            life: 0.55,
            is_emp: true,
        });
        let mut converted = 0u32;
        let drained: Vec<SkyShot> = self.shots.drain(..).collect();
        let mut remaining_shots = Vec::with_capacity(drained.len());
        for s in drained {
            if s.friendly {
                remaining_shots.push(s);
            } else {
                converted += 1;
                if self.crystals.len() < 40 {
                    let vx = (self.rand_f32() - 0.5) * 0.14;
                    self.crystals.push(SkyCrystal {
                        x: s.x,
                        y: s.y,
                        vx,
                        vy: -0.08,
                    });
                }
            }
        }
        self.shots = remaining_shots;
        for en in &mut self.enemies {
            en.hp = en.hp.saturating_sub(2);
        }
        if let Some(boss) = &mut self.boss {
            boss.hp = boss.hp.saturating_sub(4);
            boss.left_turret_hp = boss.left_turret_hp.saturating_sub(3);
            boss.right_turret_hp = boss.right_turret_hp.saturating_sub(3);
        }
        self.score += converted * 15;
        self.popups.push(SkyPopup {
            x: self.x,
            y: (self.y - 0.09).max(0.15),
            text: format!("EMP 清屏! +{} 晶星", converted),
            sub: None,
            color: SkyPopupColor::Cyan,
            life: 1.0,
            max_life: 1.0,
        });
        self.feedback = "EMP 电磁脉冲已清空敌方弹幕！".into();
        true
    }

    pub(super) fn trigger_overdrive(&mut self) -> bool {
        if self.failed
            || self.paused
            || self.roguelike_choices.is_some()
            || self.overdrive_timer > 0.
            || self.overdrive < 0.99
        {
            return false;
        }
        self.overdrive = 1.0;
        self.overdrive_timer = 6.0;
        self.shockwaves.push(SkyShockwave {
            x: self.x,
            y: self.y,
            radius: 0.05,
            max_radius: 0.55,
            life: 0.45,
            is_emp: false,
        });
        self.popups.push(SkyPopup {
            x: self.x,
            y: (self.y - 0.10).max(0.15),
            text: "OVERDRIVE 暴走过载!".into(),
            sub: Some("黄金光束激活 6.0s".into()),
            color: SkyPopupColor::Gold,
            life: 1.15,
            max_life: 1.15,
        });
        self.feedback = "暴走过载激活！黄金光束穿透全屏。".into();
        true
    }

    pub(super) fn roll_upgrades(&mut self) -> [SkyUpgrade; 3] {
        let mut pool = vec![
            SkyUpgrade::HomingMissiles,
            SkyUpgrade::SpreadOverload,
            SkyUpgrade::WingmanSquad,
            SkyUpgrade::AegisShield,
            SkyUpgrade::EmpReload,
            SkyUpgrade::OverdriveCore,
        ];
        // Simple Fisher-Yates shuffle
        for i in (1..pool.len()).rev() {
            let j = (self.rand_f32() * (i + 1) as f32) as usize % (i + 1);
            pool.swap(i, j);
        }
        [pool[0], pool[1], pool[2]]
    }

    pub(super) fn open_upgrade_draft(&mut self) {
        self.sector_cleared_label = format!("SECTOR {:02}  //  星区清空", self.stage);
        let choices = [
            SkyUpgrade::HomingMissiles,
            SkyUpgrade::SpreadOverload,
            SkyUpgrade::WingmanSquad,
        ];
        self.roguelike_choices = Some(if self.stage == 1 {
            choices
        } else {
            self.roll_upgrades()
        });
        self.rerolls_left = 1;
        self.dragging = false;
    }

    pub(super) fn reroll_upgrades(&mut self) -> bool {
        if self.roguelike_choices.is_none() || self.rerolls_left == 0 {
            return false;
        }
        self.rerolls_left -= 1;
        self.roguelike_choices = Some(self.roll_upgrades());
        true
    }

    pub(super) fn pick_upgrade(&mut self, idx: usize) -> bool {
        let Some(choices) = self.roguelike_choices else {
            return false;
        };
        let pick = choices[idx.min(2)];
        match pick {
            SkyUpgrade::HomingMissiles => {
                self.missile_level = (self.missile_level + 1).min(3);
                self.missile_cd = 0.2;
            }
            SkyUpgrade::SpreadOverload => {
                self.spread_level = (self.spread_level + 1).min(5);
            }
            SkyUpgrade::WingmanSquad => {
                self.wingmen = 2;
                self.lives = (self.lives + 1).min(self.max_lives);
            }
            SkyUpgrade::AegisShield => {
                self.lives = self.max_lives;
                self.magnet_radius = (self.magnet_radius + 0.09).min(0.55);
            }
            SkyUpgrade::EmpReload => {
                self.emp_count = (self.emp_count + 2).min(5);
            }
            SkyUpgrade::OverdriveCore => {
                self.overdrive_rate += 0.45;
                self.overdrive = (self.overdrive + 0.45).min(1.0);
            }
        }
        self.roguelike_choices = None;
        self.invuln = self.invuln.max(1.2);
        self.stage += 1;
        self.wave_in_stage = 1;
        self.sector_kills = 0;
        self.popups.push(SkyPopup {
            x: self.x,
            y: (self.y - 0.10).max(0.18),
            text: "强化已装备!".into(),
            sub: None,
            color: SkyPopupColor::Emerald,
            life: 1.0,
            max_life: 1.0,
        });
        true
    }

    fn fire(&mut self) {
        if self.failed || self.cooldown > 0. {
            return;
        }
        let od = self.overdrive_timer > 0.;
        let count = if od {
            5
        } else {
            self.spread_level.clamp(2, 5)
        };
        let speed = -1.05;
        let step_angle = 0.10f32;
        for i in 0..count {
            let offset = i as f32 - (count as f32 - 1.) * 0.5;
            let vx = offset * step_angle;
            let spawn_x = (self.x + offset * 0.022).clamp(0.03, 0.97);
            self.shots.push(SkyShot {
                x: spawn_x,
                y: self.y - 0.05,
                vx,
                vy: speed,
                dmg: if od { 2 } else { 1 },
                friendly: true,
                kind: SkyShotKind::Plasma,
                grazed: false,
            });
        }
        if self.wingmen >= 2 {
            for ox in [-0.145f32, 0.145] {
                let wx = (self.x + ox).clamp(0.03, 0.97);
                self.shots.push(SkyShot {
                    x: wx,
                    y: self.y - 0.01,
                    vx: 0.,
                    vy: -1.18,
                    dmg: 1,
                    friendly: true,
                    kind: SkyShotKind::WingLaser,
                    grazed: false,
                });
            }
        }
        let rate_scale = if self.spread_level >= 4 { 0.85 } else { 1.0 };
        self.cooldown = if od { 0.10 } else { 0.16 * rate_scale };
    }

    fn fire_missiles(&mut self) {
        if self.missile_level == 0 {
            return;
        }
        for side in [-1.0f32, 1.0] {
            self.missiles.push(SkyMissile {
                x: self.x + side * 0.06,
                y: self.y - 0.01,
                vx: side * 0.28,
                vy: -0.22,
                trail: vec![(self.x + side * 0.06, self.y - 0.01)],
            });
        }
        self.missile_cd = (1.9 - self.missile_level as f32 * 0.25).max(1.0);
    }

    fn spawn_wave(&mut self) {
        let w = self.wave_counter;
        self.wave_counter += 1;
        match w % 3 {
            0 => {
                // V-formation scouts
                for (dx, dy) in [(-0.26f32, -0.06f32), (0., -0.14), (0.26, -0.06)] {
                    let fire_cd = 0.9 + self.rand_f32() * 0.8;
                    self.enemies.push(SkyEnemy {
                        x: (0.5 + dx).clamp(0.12, 0.88),
                        y: dy,
                        vx: dx * 0.08,
                        vy: 0.14 + self.stage as f32 * 0.012,
                        hp: 2,
                        max_hp: 2,
                        kind: SkyEnemyKind::Scout,
                        fire_cd,
                        aim_timer: 0.,
                    });
                }
            }
            1 => {
                // Heavy cruiser + escort sniper
                let cruiser_x = 0.30 + self.rand_f32() * 0.40;
                self.enemies.push(SkyEnemy {
                    x: cruiser_x,
                    y: -0.08,
                    vx: 0.,
                    vy: 0.09 + self.stage as f32 * 0.008,
                    hp: 8 + self.stage as u16 * 2,
                    max_hp: 8 + self.stage as u16 * 2,
                    kind: SkyEnemyKind::Cruiser,
                    fire_cd: 1.0,
                    aim_timer: 0.,
                });
                self.enemies.push(SkyEnemy {
                    x: if self.x > 0.5 { 0.22 } else { 0.78 },
                    y: -0.12,
                    vx: 0.,
                    vy: 0.07,
                    hp: 4,
                    max_hp: 4,
                    kind: SkyEnemyKind::Sniper,
                    fire_cd: 1.8,
                    aim_timer: 1.25,
                });
            }
            _ => {
                // Flanking interceptors + sniper
                self.enemies.push(SkyEnemy {
                    x: 0.20,
                    y: -0.06,
                    vx: 0.06,
                    vy: 0.15,
                    hp: 2,
                    max_hp: 2,
                    kind: SkyEnemyKind::Scout,
                    fire_cd: 1.1,
                    aim_timer: 0.,
                });
                self.enemies.push(SkyEnemy {
                    x: 0.80,
                    y: -0.10,
                    vx: -0.06,
                    vy: 0.15,
                    hp: 2,
                    max_hp: 2,
                    kind: SkyEnemyKind::Scout,
                    fire_cd: 1.3,
                    aim_timer: 0.,
                });
                self.enemies.push(SkyEnemy {
                    x: 0.50,
                    y: -0.15,
                    vx: 0.,
                    vy: 0.065,
                    hp: 4,
                    max_hp: 4,
                    kind: SkyEnemyKind::Sniper,
                    fire_cd: 2.0,
                    aim_timer: 1.25,
                });
            }
        }
        self.wave_in_stage = ((self.wave_in_stage) % 5) + 1;
    }

    pub(super) fn maybe_spawn_boss(&mut self) {
        if self.boss.is_some() || self.score < self.next_boss_score {
            return;
        }
        self.boss_round += 1;
        let hp = 48 + self.boss_round as u16 * 18;
        let t_hp = 16 + self.boss_round as u16 * 4;
        self.boss = Some(SkyBoss {
            x: 0.5,
            y: 0.26,
            hp,
            max_hp: hp,
            phase: 1,
            move_phase: 0.,
            left_turret_hp: t_hp,
            left_turret_max: t_hp,
            right_turret_hp: t_hp,
            right_turret_max: t_hp,
            fire_cd: 0.85,
            laser_state: 0,
            laser_timer: 3.4,
        });
        self.next_boss_score += 1400;
        self.enemies.clear();
        self.feedback = format!("警报！第 {} 艘毁灭者母舰正在接近！", self.boss_round);
    }

    fn lose_life(&mut self, msg: &'static str) {
        self.lives = self.lives.saturating_sub(1);
        self.combo = 0;
        self.invuln = 1.6;
        if self.lives == 0 {
            self.failed = true;
            self.dragging = false;
            self.feedback = "战机受损坠落！点击重新起飞再战。".into();
        } else {
            self.feedback = format!("{msg} 剩余 {} 格护盾。", self.lives);
            self.popups.push(SkyPopup {
                x: self.x,
                y: (self.y - 0.08).max(0.16),
                text: "护盾受损!".into(),
                sub: None,
                color: SkyPopupColor::Crimson,
                life: 0.85,
                max_life: 0.85,
            });
        }
    }

    fn spawn_kill_fx(&mut self, x: f32, y: f32, radius: f32, crystal_count: usize, label: Option<String>) {
        self.explosions.push(SkyExplosion {
            x,
            y,
            radius,
            life: 0.55,
            max_life: 0.55,
        });
        for _ in 0..crystal_count {
            if self.crystals.len() < 42 {
                let vx = (self.rand_f32() - 0.5) * 0.24;
                let vy = -0.08 - self.rand_f32() * 0.14;
                self.crystals.push(SkyCrystal { x, y, vx, vy });
            }
        }
        if let Some(text) = label {
            self.popups.push(SkyPopup {
                x,
                y: (y - 0.05).max(0.12),
                text,
                sub: None,
                color: SkyPopupColor::Gold,
                life: 0.9,
                max_life: 0.9,
            });
        }
    }

    pub(super) fn advance(&mut self, raw_dt: f32) -> bool {
        if self.demo_frozen {
            return false;
        }
        if self.failed || self.paused || self.roguelike_choices.is_some() {
            return false;
        }
        let target_scale = if self.has_interacted && !self.dragging {
            0.30
        } else {
            1.0
        };
        self.time_scale += (target_scale - self.time_scale) * (raw_dt * 12.).clamp(0., 1.);
        let dt = raw_dt * self.time_scale;

        // Smooth drag-follow even slightly faster than world dt
        let follow = (raw_dt * 20.).clamp(0., 1.);
        self.x += (self.target_x - self.x) * follow;
        self.y += (self.target_y - self.y) * follow;

        let od_speed = if self.overdrive_timer > 0. { 1.75 } else { 1.0 };
        self.star_scroll = (self.star_scroll + dt * 0.22 * od_speed) % 1.;
        self.invuln = (self.invuln - raw_dt).max(0.);

        if self.overdrive_timer > 0. {
            self.overdrive_timer = (self.overdrive_timer - dt).max(0.);
            self.overdrive = (self.overdrive_timer / 6.0).clamp(0., 1.);
        }

        // Auto fire
        self.cooldown = (self.cooldown - dt).max(0.);
        if self.cooldown <= f32::EPSILON {
            self.fire();
        }
        self.missile_cd = (self.missile_cd - dt).max(0.);
        if self.missile_level > 0 && self.missile_cd <= 0. {
            self.fire_missiles();
        }

        // Overdrive hyper-beam damage tick
        if self.overdrive_timer > 0. && dt > 0. {
            let hit_boss = self
                .boss
                .as_ref()
                .is_some_and(|b| (b.x - self.x).abs() < 0.14 && self.y > b.y);
            let boss_roll = hit_boss && self.rand_f32() < dt * 10.;
            if boss_roll {
                if let Some(boss) = &mut self.boss {
                    boss.hp = boss.hp.saturating_sub(1);
                }
                self.score += 12;
            }
            let px = self.x;
            let py = self.y;
            let enemy_rolls: Vec<bool> = (0..self.enemies.len())
                .map(|_| self.rand_f32() < dt * 10.)
                .collect();
            for (en, roll) in self.enemies.iter_mut().zip(enemy_rolls) {
                if roll && (en.x - px).abs() < 0.08 && en.y < py {
                    en.hp = en.hp.saturating_sub(1);
                }
            }
        }

        // Spawn waves
        self.spawn_clock -= dt;
        if self.spawn_clock <= 0. && self.boss.is_none() && self.enemies.len() < 6 {
            self.spawn_wave();
            self.spawn_clock = (2.6 - self.stage as f32 * 0.15).max(1.55);
        }

        // Update enemies & enemy firing
        let mut new_shots = vec![];
        let mut player_hit = false;
        for en in &mut self.enemies {
            en.x += en.vx * dt;
            en.y += en.vy * dt;
            if en.x < 0.10 || en.x > 0.90 {
                en.vx = -en.vx;
                en.x = en.x.clamp(0.10, 0.90);
            }
            if en.kind == SkyEnemyKind::Sniper && en.y > 0.10 && en.y < 0.45 {
                en.aim_timer -= dt;
                if en.aim_timer <= 0. {
                    en.aim_timer = 2.6;
                    for k in 0..3 {
                        new_shots.push(SkyShot {
                            x: en.x,
                            y: en.y + 0.04 + k as f32 * 0.03,
                            vx: 0.,
                            vy: 0.68,
                            dmg: 1,
                            friendly: false,
                            kind: SkyShotKind::SniperBeam,
                            grazed: false,
                        });
                    }
                }
            } else if en.y > 0.08 && en.y < 0.72 {
                en.fire_cd -= dt;
                if en.fire_cd <= 0. {
                    en.fire_cd = if en.kind == SkyEnemyKind::Cruiser { 1.45 } else { 2.0 };
                    if en.kind == SkyEnemyKind::Cruiser {
                        for ang in [-0.24f32, 0., 0.24] {
                            new_shots.push(SkyShot {
                                x: en.x,
                                y: en.y + 0.05,
                                vx: ang.sin() * 0.34,
                                vy: ang.cos() * 0.34,
                                dmg: 1,
                                friendly: false,
                                kind: SkyShotKind::EnemyCoral,
                                grazed: false,
                            });
                        }
                    } else {
                        new_shots.push(SkyShot {
                            x: en.x,
                            y: en.y + 0.04,
                            vx: 0.,
                            vy: 0.36,
                            dmg: 1,
                            friendly: false,
                            kind: SkyShotKind::EnemyOrb,
                            grazed: false,
                        });
                    }
                }
            }
            if (en.x - self.x).abs() < 0.068 && (en.y - self.y).abs() < 0.068 {
                player_hit = true;
            }
        }
        self.shots.extend(new_shots);

        // Update boss
        let mut boss_shots = vec![];
        let mut boss_defeated = false;
        let mut turret_fx: Vec<(f32, f32, &'static str)> = vec![];
        if let Some(boss) = &mut self.boss {
            boss.move_phase += dt * (0.85 + boss.phase as f32 * 0.20);
            boss.x = 0.5 + boss.move_phase.sin() * 0.20;
            boss.phase = if boss.hp * 2 <= boss.max_hp { 2 } else { 1 };
            boss.fire_cd -= dt;
            if boss.fire_cd <= 0. {
                boss.fire_cd = if boss.phase == 2 { 0.72 } else { 0.96 };
                let turrets_alive = usize::from(boss.left_turret_hp > 0) + usize::from(boss.right_turret_hp > 0);
                let fan: i32 = if boss.phase == 2 { 3 + turrets_alive as i32 } else { 2 + turrets_alive as i32 };
                for i in -fan..=fan {
                    let a = i as f32 * 0.18 + (boss.move_phase * 2.).sin() * 0.08;
                    boss_shots.push(SkyShot {
                        x: boss.x,
                        y: boss.y + 0.07,
                        vx: a.sin() * 0.35,
                        vy: a.cos() * 0.35,
                        dmg: 1,
                        friendly: false,
                        kind: if i % 2 == 0 {
                            SkyShotKind::EnemyOrb
                        } else {
                            SkyShotKind::EnemyCoral
                        },
                        grazed: false,
                    });
                }
            }
            boss.laser_timer -= dt;
            if boss.laser_timer <= 0. {
                match boss.laser_state {
                    0 => {
                        boss.laser_state = 1;
                        boss.laser_timer = 1.2;
                    }
                    1 => {
                        boss.laser_state = 2;
                        boss.laser_timer = 0.85;
                    }
                    _ => {
                        boss.laser_state = 0;
                        boss.laser_timer = 3.1;
                    }
                }
            }
            if boss.laser_state == 2 && (self.x - boss.x).abs() < 0.055 && self.y > boss.y {
                player_hit = true;
            }
        }
        self.shots.extend(boss_shots);

        // Move shots & check collisions + GRAZE
        let mut remove_shots = vec![false; self.shots.len()];
        let mut graze_gains: Vec<(f32, f32)> = vec![];
        for (idx, shot) in self.shots.iter_mut().enumerate() {
            shot.x += shot.vx * dt;
            shot.y += shot.vy * dt;
            if shot.y < -0.06 || shot.y > 1.06 || shot.x < -0.06 || shot.x > 1.06 {
                remove_shots[idx] = true;
                continue;
            }
            if shot.friendly {
                let mut hit = false;
                if let Some(boss) = &mut self.boss {
                    // Destructible left turret
                    if boss.left_turret_hp > 0
                        && (shot.x - (boss.x - 0.25)).abs() < 0.08
                        && (shot.y - (boss.y + 0.02)).abs() < 0.075
                    {
                        boss.left_turret_hp = boss.left_turret_hp.saturating_sub(shot.dmg);
                        hit = true;
                        if boss.left_turret_hp == 0 {
                            turret_fx.push((boss.x - 0.25, boss.y + 0.02, "左翼炮台已摧毁!"));
                        }
                    } else if boss.right_turret_hp > 0
                        && (shot.x - (boss.x + 0.25)).abs() < 0.08
                        && (shot.y - (boss.y + 0.02)).abs() < 0.075
                    {
                        boss.right_turret_hp = boss.right_turret_hp.saturating_sub(shot.dmg);
                        hit = true;
                        if boss.right_turret_hp == 0 {
                            turret_fx.push((boss.x + 0.25, boss.y + 0.02, "右翼炮台已摧毁!"));
                        }
                    } else if (shot.x - boss.x).abs() < 0.14 && (shot.y - boss.y).abs() < 0.10 {
                        boss.hp = boss.hp.saturating_sub(shot.dmg);
                        hit = true;
                        if boss.hp == 0 {
                            boss_defeated = true;
                        }
                    }
                }
                if !hit {
                    for en in &mut self.enemies {
                        let hr = if en.kind == SkyEnemyKind::Cruiser {
                            0.085
                        } else {
                            0.062
                        };
                        if en.hp > 0
                            && (en.x - shot.x).abs() < hr
                            && (en.y - shot.y).abs() < hr
                        {
                            en.hp = en.hp.saturating_sub(shot.dmg);
                            hit = true;
                            break;
                        }
                    }
                }
                if hit {
                    remove_shots[idx] = true;
                }
            } else {
                let dist = ((shot.x - self.x).powi(2) + (shot.y - self.y).powi(2)).sqrt();
                if dist < 0.042 {
                    remove_shots[idx] = true;
                    player_hit = true;
                } else if !shot.grazed && dist < 0.098 {
                    shot.grazed = true;
                    graze_gains.push(((shot.x + self.x) * 0.5, (shot.y + self.y) * 0.5));
                }
            }
        }
        self.shots = self
            .shots
            .drain(..)
            .enumerate()
            .filter_map(|(i, s)| (!remove_shots[i]).then_some(s))
            .collect();

        for (gx, gy) in graze_gains {
            self.score += 40;
            self.overdrive = (self.overdrive + 0.06 * self.overdrive_rate).min(1.0);
            self.popups.push(SkyPopup {
                x: (gx - 0.09).clamp(0.16, 0.84),
                y: (gy - 0.03).clamp(0.15, 0.82),
                text: "+GRAZE 擦弹!".into(),
                sub: Some("暴走能量 +6%".into()),
                color: SkyPopupColor::Cyan,
                life: 0.75,
                max_life: 0.75,
            });
        }

        // Homing missiles
        let mut keep_missiles = vec![];
        for mut m in self.missiles.drain(..) {
            let target = if let Some(boss) = &self.boss {
                if boss.right_turret_hp > 0 {
                    Some((boss.x + 0.25, boss.y + 0.02))
                } else if boss.left_turret_hp > 0 {
                    Some((boss.x - 0.25, boss.y + 0.02))
                } else {
                    Some((boss.x, boss.y))
                }
            } else {
                self.enemies
                    .iter()
                    .filter(|e| e.hp > 0)
                    .min_by(|a, b| {
                        let pa = if a.kind == SkyEnemyKind::Sniper { 0 } else { 1 };
                        let pb = if b.kind == SkyEnemyKind::Sniper { 0 } else { 1 };
                        pa.cmp(&pb)
                    })
                    .map(|e| (e.x, e.y))
            };
            if let Some((tx, ty)) = target {
                let dx = tx - m.x;
                let dy = ty - m.y;
                let len = (dx * dx + dy * dy).sqrt().max(0.001);
                let steer = (dt * 7.5).clamp(0., 1.);
                m.vx += (dx / len * 0.78 - m.vx) * steer;
                m.vy += (dy / len * 0.78 - m.vy) * steer;
            }
            m.x += m.vx * dt;
            m.y += m.vy * dt;
            m.trail.push((m.x, m.y));
            if m.trail.len() > 8 {
                m.trail.remove(0);
            }
            let mut hit = false;
            if let Some(boss) = &mut self.boss {
                if (m.x - boss.x).abs() < 0.16 && (m.y - boss.y).abs() < 0.11 {
                    boss.hp = boss.hp.saturating_sub(2 + self.missile_level as u16);
                    if boss.hp == 0 {
                        boss_defeated = true;
                    }
                    hit = true;
                }
            }
            if !hit {
                for en in &mut self.enemies {
                    if en.hp > 0 && (en.x - m.x).abs() < 0.08 && (en.y - m.y).abs() < 0.08 {
                        en.hp = en.hp.saturating_sub(3 + self.missile_level as u16);
                        hit = true;
                        break;
                    }
                }
            }
            if hit {
                self.explosions.push(SkyExplosion {
                    x: m.x,
                    y: m.y,
                    radius: 0.11,
                    life: 0.4,
                    max_life: 0.4,
                });
            } else if m.y > -0.1 && m.y < 1.1 && m.x > -0.1 && m.x < 1.1 {
                keep_missiles.push(m);
            }
        }
        self.missiles = keep_missiles;

        for (tx, ty, txt) in turret_fx {
            self.score += 300;
            self.spawn_kill_fx(tx, ty, 0.16, 5, Some(txt.into()));
        }

        // Remove killed enemies
        let mut killed_fx = vec![];
        self.enemies.retain(|en| {
            if en.hp == 0 {
                killed_fx.push((en.x, en.y, en.kind));
                false
            } else {
                en.y <= 1.08
            }
        });
        for (kx, ky, kind) in killed_fx {
            self.enemies_defeated += 1;
            self.sector_kills += 1;
            self.combo += 1;
            self.max_combo = self.max_combo.max(self.combo);
            let pts = match kind {
                SkyEnemyKind::Scout => 30,
                SkyEnemyKind::Sniper => 90,
                SkyEnemyKind::Cruiser => 140,
            } + self.combo.min(15) * 4;
            self.score += pts;
            self.overdrive = (self.overdrive + 0.045 * self.overdrive_rate).min(1.0);
            let lbl = if self.combo >= 3 {
                Some(format!("+{pts} 连击!"))
            } else {
                None
            };
            self.spawn_kill_fx(
                kx,
                ky,
                if kind == SkyEnemyKind::Cruiser { 0.17 } else { 0.12 },
                if kind == SkyEnemyKind::Cruiser { 4 } else { 2 },
                lbl,
            );
        }

        // Boss destroyed
        if boss_defeated {
            if let Some(boss) = self.boss.take() {
                self.bosses_defeated += 1;
                let reward = 500 + self.boss_round * 150;
                self.score += reward;
                self.combo += 6;
                self.max_combo = self.max_combo.max(self.combo);
                self.shots.retain(|s| s.friendly);
                self.spawn_kill_fx(boss.x, boss.y, 0.28, 8, Some(format!("母舰击毁! +{reward}")));
                self.open_upgrade_draft();
            }
        } else if self.boss.is_none() && self.sector_kills >= 7 + self.stage * 2 {
            self.open_upgrade_draft();
        }

        // Magnetic crystals
        let mx = self.x;
        let my = self.y;
        let mag_r = self.magnet_radius;
        let mut crystal_pickups = 0u32;
        for c in &mut self.crystals {
            let dx = mx - c.x;
            let dy = my - c.y;
            let dist = (dx * dx + dy * dy).sqrt().max(0.001);
            if dist < mag_r {
                c.vx += dx / dist * 2.2 * dt;
                c.vy += dy / dist * 2.2 * dt;
            } else {
                c.vy += 0.18 * dt;
            }
            c.x += c.vx * dt;
            c.y += c.vy * dt;
            c.vx *= 0.94;
            c.vy *= 0.95;
        }
        self.crystals.retain(|c| {
            let dist = ((c.x - mx).powi(2) + (c.y - my).powi(2)).sqrt();
            if dist < 0.055 {
                crystal_pickups += 1;
                false
            } else {
                c.y < 1.08
            }
        });
        if crystal_pickups > 0 {
            self.score += crystal_pickups * 20;
            self.overdrive = (self.overdrive + crystal_pickups as f32 * 0.015 * self.overdrive_rate).min(1.0);
        }

        // FX timers
        for ex in &mut self.explosions {
            ex.life -= raw_dt;
        }
        self.explosions.retain(|ex| ex.life > 0.);
        for sw in &mut self.shockwaves {
            sw.life -= raw_dt;
            sw.radius += (sw.max_radius - sw.radius) * (raw_dt * 6.5).clamp(0., 1.);
        }
        self.shockwaves.retain(|sw| sw.life > 0.);
        for pop in &mut self.popups {
            pop.life -= raw_dt;
            pop.y -= raw_dt * 0.05;
        }
        self.popups.retain(|pop| pop.life > 0.);

        if player_hit && self.invuln <= 0. {
            self.lose_life("被敌方火力击中！");
        }

        self.maybe_spawn_boss();
        self.redraw += raw_dt;
        if self.redraw >= 0.032 {
            self.redraw = 0.;
            true
        } else {
            player_hit
        }
    }

    pub(super) fn apply_demo_state(&mut self, kind: &str) {
        self.reset();
        self.demo_frozen = true;
        self.dragging = true;
        self.has_interacted = true;
        self.time_scale = 1.0;
        self.score = 18_450;
        self.combo = 14;
        self.max_combo = 14;
        self.stage = 2;
        self.wave_in_stage = 3;
        self.spread_level = 4;
        self.missile_level = 2;
        self.wingmen = 2;
        self.emp_count = 2;
        self.overdrive = 0.84;
        self.x = 0.50;
        self.y = 0.74;
        self.target_x = 0.50;
        self.target_y = 0.74;
        self.enemies = vec![
            SkyEnemy { x: 0.18, y: 0.18, vx: 0., vy: 0., hp: 2, max_hp: 2, kind: SkyEnemyKind::Scout, fire_cd: 2., aim_timer: 0. },
            SkyEnemy { x: 0.34, y: 0.25, vx: 0., vy: 0., hp: 2, max_hp: 2, kind: SkyEnemyKind::Scout, fire_cd: 2., aim_timer: 0. },
            SkyEnemy { x: 0.64, y: 0.22, vx: 0., vy: 0., hp: 2, max_hp: 2, kind: SkyEnemyKind::Scout, fire_cd: 2., aim_timer: 0. },
            SkyEnemy { x: 0.79, y: 0.19, vx: 0., vy: 0., hp: 4, max_hp: 4, kind: SkyEnemyKind::Sniper, fire_cd: 2., aim_timer: 0.9 },
            SkyEnemy { x: 0.49, y: 0.33, vx: 0., vy: 0., hp: 8, max_hp: 12, kind: SkyEnemyKind::Cruiser, fire_cd: 2., aim_timer: 0. },
        ];
        self.shots = vec![
            SkyShot { x: 0.44, y: 0.60, vx: -0.05, vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::Plasma, grazed: false },
            SkyShot { x: 0.47, y: 0.59, vx: -0.02, vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::Plasma, grazed: false },
            SkyShot { x: 0.50, y: 0.58, vx: 0., vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::Plasma, grazed: false },
            SkyShot { x: 0.53, y: 0.59, vx: 0.02, vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::Plasma, grazed: false },
            SkyShot { x: 0.56, y: 0.60, vx: 0.05, vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::Plasma, grazed: false },
            SkyShot { x: 0.41, y: 0.50, vx: -0.05, vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::Plasma, grazed: false },
            SkyShot { x: 0.50, y: 0.49, vx: 0., vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::Plasma, grazed: false },
            SkyShot { x: 0.59, y: 0.50, vx: 0.05, vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::Plasma, grazed: false },
            SkyShot { x: 0.355, y: 0.56, vx: 0., vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::WingLaser, grazed: false },
            SkyShot { x: 0.645, y: 0.56, vx: 0., vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::WingLaser, grazed: false },
            SkyShot { x: 0.355, y: 0.43, vx: 0., vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::WingLaser, grazed: false },
            SkyShot { x: 0.645, y: 0.43, vx: 0., vy: -1., dmg: 1, friendly: true, kind: SkyShotKind::WingLaser, grazed: false },
            SkyShot { x: 0.49, y: 0.46, vx: 0., vy: 0.3, dmg: 1, friendly: false, kind: SkyShotKind::EnemyOrb, grazed: false },
            SkyShot { x: 0.43, y: 0.52, vx: -0.1, vy: 0.3, dmg: 1, friendly: false, kind: SkyShotKind::EnemyOrb, grazed: false },
            SkyShot { x: 0.56, y: 0.52, vx: 0.1, vy: 0.3, dmg: 1, friendly: false, kind: SkyShotKind::EnemyOrb, grazed: false },
            SkyShot { x: 0.39, y: 0.72, vx: 0., vy: 0.3, dmg: 1, friendly: false, kind: SkyShotKind::EnemyOrb, grazed: true },
        ];
        self.missiles = vec![
            SkyMissile {
                x: 0.44,
                y: 0.38,
                vx: 0.1,
                vy: -0.6,
                trail: vec![(0.41, 0.70), (0.31, 0.62), (0.29, 0.53), (0.34, 0.45), (0.44, 0.38)],
            },
            SkyMissile {
                x: 0.76,
                y: 0.28,
                vx: 0.05,
                vy: -0.6,
                trail: vec![(0.58, 0.70), (0.69, 0.61), (0.74, 0.49), (0.76, 0.38), (0.76, 0.28)],
            },
        ];
        self.explosions = vec![SkyExplosion {
            x: 0.29,
            y: 0.42,
            radius: 0.18,
            life: 0.45,
            max_life: 0.55,
        }];
        self.crystals = vec![
            SkyCrystal { x: 0.25, y: 0.45, vx: 0., vy: 0. },
            SkyCrystal { x: 0.33, y: 0.49, vx: 0., vy: 0. },
            SkyCrystal { x: 0.39, y: 0.57, vx: 0., vy: 0. },
            SkyCrystal { x: 0.45, y: 0.62, vx: 0., vy: 0. },
            SkyCrystal { x: 0.57, y: 0.56, vx: 0., vy: 0. },
        ];
        self.popups = vec![
            SkyPopup {
                x: 0.26,
                y: 0.69,
                text: "+GRAZE 擦弹!".into(),
                sub: Some("暴走能量 +6%".into()),
                color: SkyPopupColor::Cyan,
                life: 0.9,
                max_life: 1.0,
            },
            SkyPopup {
                x: 0.29,
                y: 0.34,
                text: "+320 连击!".into(),
                sub: None,
                color: SkyPopupColor::Gold,
                life: 0.9,
                max_life: 1.0,
            },
        ];
        if kind == "boss" {
            self.enemies.clear();
            self.missiles.clear();
            self.crystals.clear();
            self.popups.clear();
            self.score = 46_820;
            self.lives = 2;
            self.combo = 38;
            self.emp_count = 1;
            self.overdrive = 0.86;
            self.overdrive_timer = 5.2;
            self.boss = Some(SkyBoss {
                x: 0.5,
                y: 0.26,
                hp: 54,
                max_hp: 100,
                phase: 2,
                move_phase: 0.,
                left_turret_hp: 0,
                left_turret_max: 24,
                right_turret_hp: 10,
                right_turret_max: 24,
                fire_cd: 0.8,
                laser_state: 1,
                laser_timer: 1.0,
            });
            self.explosions = vec![
                SkyExplosion { x: 0.24, y: 0.28, radius: 0.14, life: 0.45, max_life: 0.55 },
                SkyExplosion { x: 0.50, y: 0.30, radius: 0.15, life: 0.45, max_life: 0.55 },
            ];
            let mut curtain = vec![];
            for (r_idx, rad) in [0.16f32, 0.25, 0.34, 0.43].iter().enumerate() {
                for i in 0..7 {
                    let ang = -0.95f32 + i as f32 * 0.315 + (r_idx % 2) as f32 * 0.08;
                    let ox = 0.5 + ang.sin() * rad;
                    let oy = 0.30 + ang.cos() * rad * 0.82;
                    if oy > 0.55 && (ox - 0.5).abs() < 0.12 {
                        continue;
                    }
                    curtain.push(SkyShot {
                        x: ox,
                        y: oy,
                        vx: 0.,
                        vy: 0.,
                        dmg: 1,
                        friendly: false,
                        kind: if r_idx % 2 == 0 {
                            SkyShotKind::EnemyOrb
                        } else {
                            SkyShotKind::EnemyCoral
                        },
                        grazed: false,
                    });
                }
            }
            self.shots = curtain;
        } else if kind == "roguelike" {
            self.spread_level = 3;
            self.missile_level = 0;
            self.lives = 2;
            self.wingmen = 1;
            self.combo = 14;
            self.rerolls_left = 1;
            self.sector_cleared_label = "SECTOR 02  //  星区清空".into();
            self.roguelike_choices = Some([
                SkyUpgrade::HomingMissiles,
                SkyUpgrade::SpreadOverload,
                SkyUpgrade::WingmanSquad,
            ]);
        }
    }
}

// ============================================================================
// INPUT SYSTEMS
// ============================================================================

pub(super) fn sky_key_input(keys: Res<ButtonInput<KeyCode>>, mut s: ResMut<Session>) {
    if s.library_open || s.help_open || s.mode != GameMode::SkyRaid {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
        if !s.sky.failed && s.sky.roguelike_choices.is_none() {
            s.sky.paused = !s.sky.paused;
            s.ui_dirty = true;
        }
        return;
    }
    if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyE) {
        if s.sky.trigger_emp() {
            s.ui_dirty = true;
        }
    }
    if keys.just_pressed(KeyCode::KeyQ) || keys.just_pressed(KeyCode::ShiftLeft) {
        if s.sky.trigger_overdrive() {
            s.ui_dirty = true;
        }
    }
    let mut dx = 0f32;
    let mut dy = 0f32;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        dx -= 0.025;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        dx += 0.025;
    }
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        dy -= 0.022;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        dy += 0.022;
    }
    if dx.abs() > 0. || dy.abs() > 0. {
        s.sky.move_2d(dx, dy);
        s.ui_dirty = true;
    }
}

pub(super) fn sky_pointer_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut hold: ResMut<SkyHold>,
    mut s: ResMut<Session>,
) {
    if s.library_open
        || s.help_open
        || s.mode != GameMode::SkyRaid
        || s.sky.failed
        || s.sky.paused
        || s.sky.roguelike_choices.is_some()
        || s.sky.demo_frozen
    {
        hold.active = false;
        hold.pointer_id = None;
        s.sky.dragging = false;
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let w = window.width().max(1.);
    let h = window.height().max(1.);
    let active_touch = touches.iter().next();
    let active_pos = active_touch
        .map(|t| (t.position(), Some(t.id())))
        .or_else(|| mouse.pressed(MouseButton::Left).then(|| window.cursor_position()).flatten().map(|p| (p, None)));

    let Some((pos, tid)) = active_pos else {
        if hold.active {
            hold.active = false;
            hold.pointer_id = None;
            s.sky.dragging = false;
        }
        return;
    };
    let nx = pos.x / w;
    let ny = pos.y / h;
    if !hold.active {
        // Leave top HUD bar and bottom-right tactical pods clickable.
        if ny < 0.11 || (nx > 0.62 && ny > 0.82) {
            return;
        }
        hold.active = true;
        hold.pointer_id = tid;
        hold.offset = Vec2::new(s.sky.x - nx, s.sky.y - ny);
        s.sky.dragging = true;
        s.sky.has_interacted = true;
    } else if hold.pointer_id.is_none() || hold.pointer_id == tid {
        s.sky.set_drag_target(nx + hold.offset.x, ny + hold.offset.y);
        s.sky.dragging = true;
    }
}

// ============================================================================
// UI RENDERER (Full-Bleed Sci-Fi Tactical Vertical Shooter)
// ============================================================================

fn spawn_bullet(field: &mut ChildSpawnerCommands, shot: &SkyShot, width: f32) {
    let (w, h, glow, core) = match shot.kind {
        SkyShotKind::Plasma => (
            (width * 0.022).clamp(6., 10.),
            (width * 0.078).clamp(22., 34.),
            SKY_CYAN.with_alpha(0.38),
            SKY_CYAN,
        ),
        SkyShotKind::WingLaser => (
            (width * 0.016).clamp(5., 8.),
            (width * 0.095).clamp(28., 40.),
            SKY_EMERALD.with_alpha(0.38),
            SKY_EMERALD,
        ),
        SkyShotKind::EnemyOrb => (
            (width * 0.044).clamp(14., 20.),
            (width * 0.044).clamp(14., 20.),
            SKY_MAGENTA.with_alpha(0.42),
            SKY_MAGENTA,
        ),
        SkyShotKind::EnemyCoral => (
            (width * 0.044).clamp(14., 20.),
            (width * 0.044).clamp(14., 20.),
            SKY_CORAL.with_alpha(0.42),
            SKY_CORAL,
        ),
        SkyShotKind::SniperBeam => (
            (width * 0.024).clamp(7., 11.),
            (width * 0.11).clamp(32., 46.),
            SKY_CRIMSON.with_alpha(0.48),
            SKY_CRIMSON,
        ),
    };
    let is_orb = matches!(shot.kind, SkyShotKind::EnemyOrb | SkyShotKind::EnemyCoral);
    field
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(shot.x * 100.),
                top: Val::Percent(shot.y * 100.),
                margin: UiRect {
                    left: Val::Px(-w * 0.65),
                    top: Val::Px(-h * 0.65),
                    ..default()
                },
                width: Val::Px(w * 1.3),
                height: Val::Px(h * 1.3),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(glow),
            BorderRadius::all(Val::Px(if is_orb { w } else { w * 0.5 })),
        ))
        .with_children(|inner| {
            inner.spawn((
                Node {
                    width: Val::Px(w * 0.72),
                    height: Val::Px(h * 0.72),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(core),
                BorderRadius::all(Val::Px(if is_orb { w } else { w * 0.4 })),
            ))
            .with_children(|hot| {
                hot.spawn((
                    Node {
                        width: Val::Px(w * 0.36),
                        height: Val::Px(if is_orb { w * 0.36 } else { h * 0.48 }),
                        ..default()
                    },
                    BackgroundColor(Color::WHITE),
                    BorderRadius::all(Val::Px(w)),
                ));
            });
        });
}

fn spawn_sky_pod(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    action: Action,
    img: Handle<Image>,
    size: f32,
    top_txt: &str,
    bot_txt: String,
    bot_col: Color,
) {
    parent
        .spawn((
            Button,
            action,
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(1.),
                ..default()
            },
            BackgroundColor(Color::NONE),
            ImageNode::new(img),
        ))
        .with_children(|pod| {
            label(pod, art, top_txt, (size * 0.19).clamp(10., 13.), SKY_WHITE);
            label(pod, art, bot_txt, (size * 0.18).clamp(9.5, 12.5), bot_col);
        });
}

fn spawn_upgrade_card(
    parent: &mut ChildSpawnerCommands,
    s: &SkyGame,
    art: &Art,
    idx: usize,
    up: SkyUpgrade,
    width: f32,
) {
    let sky_art = &art.sky_raid;
    let (col, rarity_lbl, badge_txt, title, desc, meta, stars) = up.meta(s);
    let panel_img = if col == SKY_PURPLE {
        sky_art.panel_purple.clone()
    } else if col == SKY_EMERALD {
        sky_art.panel_emerald.clone()
    } else if col == SKY_GOLD {
        sky_art.panel_amber.clone()
    } else {
        sky_art.panel_cyan.clone()
    };
    let card_w = (width - 28.).min(390.);
    parent
        .spawn((
            Button,
            Action::SkyPickUpgrade(idx),
            Node {
                width: Val::Px(card_w),
                padding: UiRect {
                    left: Val::Px(14.),
                    right: Val::Px(14.),
                    top: Val::Px(13.),
                    bottom: Val::Px(13.),
                },
                column_gap: Val::Px(12.),
                align_items: AlignItems::Center,
                ..row()
            },
            BackgroundColor(Color::NONE),
            sky_panel_image(panel_img.clone()),
        ))
        .with_children(|card| {
            card.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.),
                flex_shrink: 0.,
                ..default()
            })
            .with_children(|left| {
                left.spawn((
                    Node {
                        width: Val::Px(56.),
                        height: Val::Px(56.),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    sky_panel_image(panel_img),
                ))
                .with_children(|sock| {
                    sock.spawn((
                        Node {
                            width: Val::Px(36.),
                            height: Val::Px(36.),
                            ..default()
                        },
                        ImageNode::new(up.icon(sky_art)),
                    ));
                });
                let star_str: String = (0..stars).map(|_| "★").collect();
                label(left, art, star_str, 11., SKY_GOLD);
            });

            card.spawn(Node {
                flex_grow: 1.,
                flex_basis: Val::Px(0.),
                min_width: Val::Px(0.),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.),
                ..default()
            })
            .with_children(|body| {
                body.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.),
                    ..row()
                })
                .with_children(|head| {
                    label(head, art, title, 15.5, SKY_WHITE);
                    head.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(6.), Val::Px(2.)),
                            border: UiRect::all(Val::Px(1.)),
                            flex_shrink: 0.,
                            ..default()
                        },
                        BackgroundColor(col.with_alpha(0.18)),
                        BorderColor(col),
                        BorderRadius::all(Val::Px(3.)),
                    ))
                    .with_children(|tag| {
                        label(tag, art, format!("{rarity_lbl} · {badge_txt}"), 9.5, col);
                    });
                });
                label(body, art, desc, 10.5, Color::srgb_u8(214, 236, 252));
                body.spawn((
                    Node {
                        width: Val::Percent(100.),
                        height: Val::Px(1.),
                        ..default()
                    },
                    BackgroundColor(col.with_alpha(0.35)),
                ));
                label(body, art, meta, 9.5, col);
            });
        });
}

pub(super) fn sky_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    _compact: bool,
    width: f32,
    height: f32,
) {
    let g = &s.sky;
    let sa = &art.sky_raid;
    let boss_mode = g.boss.is_some();
    let (bg_left, bg_top, bg_w, bg_h) = backdrop_cover_bounds(width, height, 720., 1560.);
    let ship_w = (width * 0.21).clamp(68., 96.);
    let ship_h = ship_w * 1.42;
    let scout_w = (width * 0.16).clamp(52., 76.);
    let cruiser_w = (width * 0.27).clamp(88., 124.);
    let sniper_w = (width * 0.18).clamp(58., 84.);
    let od_active = g.overdrive_timer > 0.;

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(3, 8, 20)),
        ))
        .with_children(|root| {
            // 1. Full-bleed orbital planet horizon backdrop
            root.spawn((
                ImageNode::new(sa.backdrop.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(bg_left),
                    top: Val::Px(bg_top),
                    width: Val::Px(bg_w),
                    height: Val::Px(bg_h),
                    ..default()
                },
            ));

            // Boss smooth vertical crimson atmosphere fade (zero hard seam)
            if boss_mode {
                let bands = 14usize;
                for i in 0..bands {
                    let t = i as f32 / bands as f32;
                    let a = ((1.0 - t) * (1.0 - t) * 92.) as u8;
                    if a == 0 {
                        continue;
                    }
                    let y0 = t * 82.;
                    let h_pct = (82. / bands as f32) + 0.5;
                    root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.),
                            top: Val::Percent(y0),
                            width: Val::Percent(100.),
                            height: Val::Percent(h_pct),
                            ..default()
                        },
                        BackgroundColor(Color::srgba_u8(152, 14, 46, a)),
                    ));
                }
            }

            // 2. Parallax star streaks
            for (x, y, len, spd) in [
                (8., 6., 18., 85.),
                (19., 22., 14., 65.),
                (31., 48., 22., 105.),
                (44., 12., 16., 75.),
                (58., 38., 24., 112.),
                (72., 19., 15., 72.),
                (84., 64., 20., 94.),
                (92., 29., 16., 82.),
                (14., 74., 22., 98.),
                (66., 81., 18., 88.),
            ] {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(x),
                        top: Val::Percent((y + g.star_scroll * spd) % 100.),
                        width: Val::Px(1.5),
                        height: Val::Px(if od_active { len * 1.6 } else { len }),
                        ..default()
                    },
                    BackgroundColor(Color::srgba_u8(152, 232, 255, 92)),
                ));
            }

            // 3. Sniper dashed warning laser sightlines & Boss charging core telegraph
            for en in &g.enemies {
                if en.kind == SkyEnemyKind::Sniper && en.aim_timer > 0. && en.aim_timer < 1.25 {
                    let start_y = en.y * 100. + 2.5;
                    let mut cur_y = start_y;
                    while cur_y < 99. {
                        root.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(en.x * 100.),
                                margin: UiRect::left(Val::Px(-1.5)),
                                top: Val::Percent(cur_y),
                                width: Val::Px(3.),
                                height: Val::Percent(2.4),
                                ..default()
                            },
                            BackgroundColor(SKY_CRIMSON.with_alpha(0.78)),
                        ));
                        cur_y += 4.2;
                    }
                    root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(en.x * 100.),
                            margin: UiRect::left(Val::Px(-28.)),
                            top: Val::Percent((en.y * 100. - 8.5).max(11.)),
                            padding: UiRect::axes(Val::Px(5.), Val::Px(1.5)),
                            border: UiRect::all(Val::Px(1.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba_u8(68, 16, 22, 232)),
                        BorderColor(SKY_AMBER),
                        BorderRadius::all(Val::Px(3.)),
                    ))
                    .with_children(|t| label(t, art, "激光锁定!", 8.5, SKY_GOLD));
                }
            }
            if let Some(boss) = &g.boss {
                if boss.laser_state == 1 {
                    root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(boss.x * 100.),
                            margin: UiRect::left(Val::Px(-14.)),
                            top: Val::Percent((boss.y + 0.06) * 100.),
                            bottom: Val::Px(0.),
                            width: Val::Px(28.),
                            border: UiRect::horizontal(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(SKY_CRIMSON.with_alpha(0.18)),
                        BorderColor(SKY_CRIMSON.with_alpha(0.68)),
                    ));
                } else if boss.laser_state == 2 {
                    root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(boss.x * 100.),
                            margin: UiRect::left(Val::Px(-18.)),
                            top: Val::Percent((boss.y + 0.06) * 100.),
                            bottom: Val::Px(0.),
                            width: Val::Px(36.),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(SKY_CRIMSON.with_alpha(0.75)),
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Node {
                                width: Val::Px(14.),
                                height: Val::Percent(100.),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                        ));
                    });
                }
            }

            // 4. Boss Mothership & Turret Status Badges
            if let Some(boss) = &g.boss {
                let bw = (width * 0.86).clamp(270., 360.);
                let bh = bw * 0.50;
                root.spawn((
                    ImageNode::new(sa.boss.clone()),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(boss.x * 100.),
                        top: Val::Percent(boss.y * 100.),
                        margin: UiRect {
                            left: Val::Px(-bw * 0.5),
                            top: Val::Px(-bh * 0.5),
                            ..default()
                        },
                        width: Val::Px(bw),
                        height: Val::Px(bh),
                        ..default()
                    },
                ));
                // Left turret badge
                let l_alive = boss.left_turret_hp > 0;
                let l_pct = (boss.left_turret_hp as f32 / boss.left_turret_max.max(1) as f32 * 100.) as u16;
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent((boss.x - 0.27) * 100.),
                        margin: UiRect::left(Val::Px(-34.)),
                        top: Val::Percent((boss.y - 0.085) * 100.),
                        padding: UiRect::axes(Val::Px(5.), Val::Px(2.)),
                        border: UiRect::all(Val::Px(1.)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(2.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba_u8(36, 14, 22, 232)),
                    BorderColor(if l_alive { SKY_AMBER } else { Color::srgb_u8(170, 180, 196) }),
                    BorderRadius::all(Val::Px(3.)),
                ))
                .with_children(|t| {
                    label(
                        t,
                        art,
                        if l_alive {
                            format!("左翼 {l_pct}%")
                        } else {
                            "左翼 · 已摧毁".into()
                        },
                        8.5,
                        if l_alive { SKY_GOLD } else { Color::srgb_u8(210, 218, 232) },
                    );
                });
                // Right turret badge
                let r_alive = boss.right_turret_hp > 0;
                let r_pct = (boss.right_turret_hp as f32 / boss.right_turret_max.max(1) as f32 * 100.) as u16;
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent((boss.x + 0.25) * 100.),
                        margin: UiRect::left(Val::Px(-36.)),
                        top: Val::Percent((boss.y - 0.085) * 100.),
                        padding: UiRect::axes(Val::Px(5.), Val::Px(2.)),
                        border: UiRect::all(Val::Px(1.)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(2.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba_u8(46, 12, 22, 234)),
                    BorderColor(if r_alive { SKY_AMBER } else { Color::srgb_u8(170, 180, 196) }),
                    BorderRadius::all(Val::Px(3.)),
                ))
                .with_children(|t| {
                    label(
                        t,
                        art,
                        if r_alive {
                            format!("右翼炮台 {r_pct}%")
                        } else {
                            "右翼 · 已摧毁".into()
                        },
                        8.5,
                        if r_alive { SKY_GOLD } else { Color::srgb_u8(210, 218, 232) },
                    );
                    if r_alive {
                        t.spawn((
                            Node {
                                width: Val::Px(56.),
                                height: Val::Px(3.5),
                                ..default()
                            },
                            BackgroundColor(Color::srgb_u8(24, 14, 18)),
                        ))
                        .with_children(|bar| {
                            bar.spawn((
                                Node {
                                    width: Val::Percent(r_pct as f32),
                                    height: Val::Percent(100.),
                                    ..default()
                                },
                                BackgroundColor(SKY_AMBER),
                            ));
                        });
                    }
                });
            }

            // 5. Enemies
            for en in &g.enemies {
                let (img, sz) = match en.kind {
                    SkyEnemyKind::Scout => (sa.scout.clone(), scout_w),
                    SkyEnemyKind::Cruiser => (sa.cruiser.clone(), cruiser_w),
                    SkyEnemyKind::Sniper => (sa.sniper.clone(), sniper_w),
                };
                root.spawn((
                    ImageNode::new(img),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(en.x * 100.),
                        top: Val::Percent(en.y * 100.),
                        margin: UiRect {
                            left: Val::Px(-sz * 0.5),
                            top: Val::Px(-sz * 0.5),
                            ..default()
                        },
                        width: Val::Px(sz),
                        height: Val::Px(sz),
                        ..default()
                    },
                ));
                if en.kind == SkyEnemyKind::Cruiser || en.hp < en.max_hp {
                    let bar_w = if en.kind == SkyEnemyKind::Cruiser { 62. } else { 36. };
                    let frac = (en.hp as f32 / en.max_hp.max(1) as f32 * 100.).clamp(0., 100.);
                    root.spawn(Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(en.x * 100.),
                        margin: UiRect::left(Val::Px(-bar_w * 0.5)),
                        top: Val::Percent(en.y * 100.),
                        ..default()
                    })
                    .with_children(|wrap| {
                        wrap.spawn(Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(-sz * 0.5 - 24.),
                            width: Val::Px(bar_w + 18.),
                            margin: UiRect::left(Val::Px(-9.)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(2.),
                            ..default()
                        })
                        .with_children(|col| {
                            if en.kind == SkyEnemyKind::Cruiser {
                                label(col, art, "重型巡洋舰", 9., Color::srgb_u8(255, 200, 214));
                            }
                            col.spawn((
                                Node {
                                    width: Val::Px(bar_w),
                                    height: Val::Px(4.),
                                    border: UiRect::all(Val::Px(0.8)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba_u8(12, 14, 24, 225)),
                                BorderColor(SKY_CRIMSON.with_alpha(0.75)),
                            ))
                            .with_children(|hp_bar| {
                                hp_bar.spawn((
                                    Node {
                                        width: Val::Percent(frac),
                                        height: Val::Percent(100.),
                                        ..default()
                                    },
                                    BackgroundColor(SKY_CRIMSON),
                                ));
                            });
                        });
                    });
                }
            }

            // 6. Explosions & EMP / Overdrive Shockwaves
            for sw in &g.shockwaves {
                let d = sw.radius * width * 1.4;
                let alpha = (sw.life / 0.55).clamp(0., 1.);
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(sw.x * 100.),
                        top: Val::Percent(sw.y * 100.),
                        margin: UiRect {
                            left: Val::Px(-d * 0.5),
                            top: Val::Px(-d * 0.5),
                            ..default()
                        },
                        width: Val::Px(d),
                        height: Val::Px(d),
                        border: UiRect::all(Val::Px(if sw.is_emp { 4. } else { 3. })),
                        ..default()
                    },
                    BorderColor(if sw.is_emp {
                        SKY_CYAN.with_alpha(alpha)
                    } else {
                        SKY_GOLD.with_alpha(alpha)
                    }),
                    BorderRadius::all(Val::Px(d)),
                ));
            }
            for ex in &g.explosions {
                let d = ex.radius * width;
                let alpha = (ex.life / ex.max_life.max(0.01)).clamp(0.25, 1.);
                root.spawn((
                    ImageNode::new(sa.explosion.clone()).with_color(Color::srgba(1., 1., 1., alpha)),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(ex.x * 100.),
                        top: Val::Percent(ex.y * 100.),
                        margin: UiRect {
                            left: Val::Px(-d * 0.5),
                            top: Val::Px(-d * 0.5),
                            ..default()
                        },
                        width: Val::Px(d),
                        height: Val::Px(d),
                        ..default()
                    },
                ));
            }

            // 7. Magnetic gold crystals
            for c in &g.crystals {
                let sz = (width * 0.055).clamp(16., 24.);
                root.spawn((
                    ImageNode::new(sa.crystal.clone()),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(c.x * 100.),
                        top: Val::Percent(c.y * 100.),
                        margin: UiRect {
                            left: Val::Px(-sz * 0.5),
                            top: Val::Px(-sz * 0.5),
                            ..default()
                        },
                        width: Val::Px(sz),
                        height: Val::Px(sz),
                        ..default()
                    },
                ));
            }

            // 8. Homing missile trails (interpolated smooth glowing ribbon)
            for m in &g.missiles {
                let n = m.trail.len();
                for i in 0..n.saturating_sub(1) {
                    let (x0, y0) = m.trail[i];
                    let (x1, y1) = m.trail[i + 1];
                    let steps = 6usize;
                    for st in 0..steps {
                        let u = st as f32 / steps as f32;
                        let frac = ((i as f32 + u) / (n.max(2) - 1) as f32).clamp(0.1, 1.0);
                        let sx = x0 + (x1 - x0) * u;
                        let sy = y0 + (y1 - y0) * u;
                        let sz = 3.5 + frac * 4.5;
                        root.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(sx * 100.),
                                top: Val::Percent(sy * 100.),
                                margin: UiRect {
                                    left: Val::Px(-sz * 0.5),
                                    top: Val::Px(-sz * 0.5),
                                    ..default()
                                },
                                width: Val::Px(sz),
                                height: Val::Px(sz),
                                ..default()
                            },
                            BackgroundColor(SKY_AMBER.with_alpha(frac * 0.85)),
                            BorderRadius::all(Val::Px(sz)),
                        ));
                    }
                }
                if let Some(&(hx, hy)) = m.trail.last() {
                    root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(hx * 100.),
                            top: Val::Percent(hy * 100.),
                            margin: UiRect {
                                left: Val::Px(-5.),
                                top: Val::Px(-5.),
                                ..default()
                            },
                            width: Val::Px(10.),
                            height: Val::Px(10.),
                            ..default()
                        },
                        BackgroundColor(Color::WHITE),
                        BorderRadius::all(Val::Px(6.)),
                    ));
                }
            }

            // 9. Bullets & Overdrive golden hyper-beam
            if od_active {
                let beam_top = g.boss.as_ref().map(|b| b.y * 100.).unwrap_or(0.);
                let beam_h = (g.y * 100. - beam_top - 4.).max(0.);
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(g.x * 100.),
                        margin: UiRect::left(Val::Px(-22.)),
                        top: Val::Percent(beam_top),
                        height: Val::Percent(beam_h),
                        width: Val::Px(44.),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(SKY_AMBER.with_alpha(0.55)),
                ))
                .with_children(|mid| {
                    mid.spawn((
                        Node {
                            width: Val::Px(22.),
                            height: Val::Percent(100.),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(SKY_GOLD),
                    ))
                    .with_children(|hot| {
                        hot.spawn((
                            Node {
                                width: Val::Px(10.),
                                height: Val::Percent(100.),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                        ));
                    });
                });
                // Twin emerald wingman beams during Overdrive
                for ox in [-0.145f32, 0.145] {
                    root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent((g.x + ox) * 100.),
                            margin: UiRect::left(Val::Px(-5.)),
                            top: Val::Percent(beam_top),
                            height: Val::Percent((g.y * 100. - beam_top).max(0.)),
                            width: Val::Px(10.),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(SKY_EMERALD.with_alpha(0.65)),
                    ))
                    .with_children(|wb| {
                        wb.spawn((
                            Node {
                                width: Val::Px(4.),
                                height: Val::Percent(100.),
                                ..default()
                            },
                            BackgroundColor(Color::srgb_u8(228, 255, 245)),
                        ));
                    });
                }
            }
            for shot in &g.shots {
                spawn_bullet(root, shot, width);
            }

            // 10. Player fighter, energy shield / overdrive halo, thrusters & wingmen
            let halo_sz = ship_w * 1.48;
            root.spawn((
                ImageNode::new(if od_active {
                    sa.overdrive_ring.clone()
                } else {
                    sa.shield_ring.clone()
                }),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(g.x * 100.),
                    top: Val::Percent(g.y * 100.),
                    margin: UiRect {
                        left: Val::Px(-halo_sz * 0.5),
                        top: Val::Px(-halo_sz * 0.5),
                        ..default()
                    },
                    width: Val::Px(halo_sz),
                    height: Val::Px(halo_sz),
                    ..default()
                },
            ));
            // Sleek tapered thruster plumes
            for ox in [-12.0f32, 12.0] {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(g.x * 100.),
                        top: Val::Percent(g.y * 100.),
                        margin: UiRect {
                            left: Val::Px(ox - 2.5),
                            top: Val::Px(ship_h * 0.34),
                            ..default()
                        },
                        width: Val::Px(5.),
                        height: Val::Px(if od_active { 26. } else { 17. }),
                        align_items: AlignItems::FlexStart,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(if od_active { SKY_GOLD.with_alpha(0.85) } else { SKY_CYAN.with_alpha(0.85) }),
                    BorderRadius::all(Val::Px(3.)),
                ))
                .with_children(|core| {
                    core.spawn((
                        Node {
                            width: Val::Px(2.5),
                            height: Val::Percent(60.),
                            ..default()
                        },
                        BackgroundColor(Color::WHITE),
                        BorderRadius::all(Val::Px(2.)),
                    ));
                });
            }
            let player_alpha = if g.invuln > 0. && (g.invuln * 16.) as i32 % 2 == 0 {
                0.45
            } else {
                1.0
            };
            root.spawn((
                ImageNode::new(sa.player.clone()).with_color(Color::srgba(1., 1., 1., player_alpha)),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(g.x * 100.),
                    top: Val::Percent(g.y * 100.),
                    margin: UiRect {
                        left: Val::Px(-ship_w * 0.5),
                        top: Val::Px(-ship_h * 0.5),
                        ..default()
                    },
                    width: Val::Px(ship_w),
                    height: Val::Px(ship_h),
                    ..default()
                },
            ));
            if g.wingmen >= 2 {
                let wm_sz = (width * 0.088).clamp(24., 36.);
                for ox in [-0.145f32, 0.145] {
                    root.spawn((
                        ImageNode::new(sa.wingman.clone()),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent((g.x + ox) * 100.),
                            top: Val::Percent((g.y + 0.015) * 100.),
                            margin: UiRect {
                                left: Val::Px(-wm_sz * 0.5),
                                top: Val::Px(-wm_sz * 0.5),
                                ..default()
                            },
                            width: Val::Px(wm_sz),
                            height: Val::Px(wm_sz),
                            ..default()
                        },
                    ));
                }
            }

            // 11. Floating tactical popups
            for pop in &g.popups {
                let col = match pop.color {
                    SkyPopupColor::Cyan => SKY_CYAN,
                    SkyPopupColor::Gold => SKY_GOLD,
                    SkyPopupColor::Emerald => SKY_EMERALD,
                    SkyPopupColor::Crimson => SKY_CRIMSON,
                };
                root.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(pop.x * 100.),
                    margin: UiRect::left(Val::Px(-52.)),
                    top: Val::Percent(pop.y * 100.),
                    width: Val::Px(104.),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(1.),
                    ..default()
                })
                .with_children(|p| {
                    label(p, art, pop.text.clone(), 11., col);
                    if let Some(sub) = &pop.sub {
                        label(p, art, sub.clone(), 8.5, SKY_GOLD);
                    }
                });
            }

            // 12. Bullet-Time Vignette border
            if g.has_interacted && !g.dragging && !g.paused && g.roguelike_choices.is_none() && !g.failed {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        right: Val::Px(0.),
                        top: Val::Px(0.),
                        bottom: Val::Px(0.),
                        border: UiRect::all(Val::Px(4.)),
                        ..default()
                    },
                    BorderColor(SKY_CYAN.with_alpha(0.32)),
                ));
            }

            // 13. Minimalist Chamfered Top HUD
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(8.),
                right: Val::Px(8.),
                top: Val::Px(8.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                column_gap: Val::Px(6.),
                ..row()
            })
            .with_children(|top| {
                // Top-left: back + score + 3 shields
                top.spawn((
                    Node {
                        height: Val::Px(44.),
                        padding: UiRect::axes(Val::Px(7.), Val::Px(4.)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(7.),
                        ..row()
                    },
                    sky_panel_image(sa.panel_cyan.clone()),
                ))
                .with_children(|tl| {
                    tl.spawn((
                        Button,
                        Action::Library,
                        Node {
                            width: Val::Px(26.),
                            height: Val::Px(28.),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(1.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba_u8(12, 34, 66, 232)),
                        BorderColor(SKY_CYAN.with_alpha(0.65)),
                        BorderRadius::all(Val::Px(4.)),
                    ))
                    .with_children(|b| label(b, art, "←", 14., SKY_CYAN_SOFT));

                    tl.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(3.),
                        ..default()
                    })
                    .with_children(|info| {
                        label(info, art, format!("{:06}", g.score), 14., SKY_CYAN);
                        info.spawn(Node {
                            column_gap: Val::Px(4.),
                            ..row()
                        })
                        .with_children(|sh| {
                            for i in 0..g.max_lives {
                                sh.spawn((
                                    Node {
                                        width: Val::Px(17.),
                                        height: Val::Px(6.),
                                        ..default()
                                    },
                                    BackgroundColor(if i < g.lives {
                                        SKY_EMERALD
                                    } else {
                                        Color::srgba_u8(70, 96, 128, 120)
                                    }),
                                    BorderRadius::all(Val::Px(2.)),
                                ));
                            }
                        });
                    });
                });

                // Top-center: slim wave pill
                top.spawn((
                    Node {
                        height: Val::Px(34.),
                        padding: UiRect::horizontal(Val::Px(14.)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        flex_shrink: 0.,
                        ..row()
                    },
                    sky_panel_image(if boss_mode {
                        sa.panel_crimson.clone()
                    } else {
                        sa.panel_cyan.clone()
                    }),
                ))
                .with_children(|mid| {
                    let txt = if boss_mode {
                        "WARNING // 首领战".to_owned()
                    } else {
                        format!("星区 {} · 第 {}/5 波", g.stage, g.wave_in_stage)
                    };
                    label(
                        mid,
                        art,
                        txt,
                        10.5,
                        if boss_mode {
                            Color::srgb_u8(255, 204, 218)
                        } else {
                            SKY_WHITE
                        },
                    );
                });

                // Top-right: combo + pause
                top.spawn((
                    Node {
                        height: Val::Px(44.),
                        padding: UiRect::axes(Val::Px(8.), Val::Px(4.)),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(7.),
                        ..row()
                    },
                    sky_panel_image(sa.panel_amber.clone()),
                ))
                .with_children(|tr| {
                    tr.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|cb| {
                        label(cb, art, format!("×{}", g.combo), 13.5, SKY_AMBER);
                        label(cb, art, "连击倍率", 7.5, SKY_CYAN_SOFT);
                    });
                    tr.spawn((
                        Button,
                        Action::SkyPause,
                        Node {
                            width: Val::Px(26.),
                            height: Val::Px(28.),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(1.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba_u8(12, 34, 66, 232)),
                        BorderColor(SKY_CYAN.with_alpha(0.65)),
                        BorderRadius::all(Val::Px(4.)),
                    ))
                    .with_children(|b| label(b, art, "Ⅱ", 12., SKY_WHITE));
                });
            });

            // Boss Dual-Segment HP Bar
            if let Some(boss) = &g.boss {
                let pct = (boss.hp as f32 / boss.max_hp.max(1) as f32 * 100.).clamp(0., 100.);
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(10.),
                        right: Val::Px(10.),
                        top: Val::Px(58.),
                        padding: UiRect::axes(Val::Px(12.), Val::Px(7.)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(4.),
                        ..default()
                    },
                    sky_panel_image(sa.panel_crimson.clone()),
                ))
                .with_children(|bhp| {
                    bhp.spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..row()
                    })
                    .with_children(|hdr| {
                        label(
                            hdr,
                            art,
                            format!("毁灭者母舰 MK-II · PHASE {}/2", boss.phase),
                            10.5,
                            Color::srgb_u8(255, 212, 222),
                        );
                        label(hdr, art, format!("{:.0}%", pct), 11., SKY_GOLD);
                    });
                    bhp.spawn((
                        Node {
                            width: Val::Percent(100.),
                            height: Val::Px(9.),
                            padding: UiRect::all(Val::Px(1.)),
                            border: UiRect::all(Val::Px(1.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u8(22, 12, 24)),
                        BorderColor(SKY_CRIMSON.with_alpha(0.75)),
                    ))
                    .with_children(|track| {
                        track.spawn((
                            Node {
                                width: Val::Percent(pct),
                                height: Val::Percent(100.),
                                ..default()
                            },
                            BackgroundColor(SKY_CRIMSON),
                        ));
                        // 50% Phase Divider notch
                        track.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(50.),
                                top: Val::Px(-1.),
                                bottom: Val::Px(-1.),
                                width: Val::Px(2.),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                        ));
                    });
                });
            }

            // 14. Bottom Telemetry + Circular Tactical Pods (EMP / Overdrive)
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(10.),
                right: Val::Px(10.),
                bottom: Val::Px(26.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexEnd,
                ..row()
            })
            .with_children(|bot| {
                if od_active {
                    let od_pct = (g.overdrive_timer / 6.0 * 100.).clamp(0., 100.);
                    bot.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(12.), Val::Px(8.)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(4.),
                            ..default()
                        },
                        sky_panel_image(sa.panel_amber.clone()),
                    ))
                    .with_children(|bl| {
                        label(bl, art, "OVERDRIVE 暴走过载中", 10.5, SKY_GOLD);
                        bl.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.),
                            ..row()
                        })
                        .with_children(|row_bar| {
                            row_bar
                                .spawn((
                                    Node {
                                        width: Val::Px(106.),
                                        height: Val::Px(8.),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb_u8(30, 18, 8)),
                                ))
                                .with_children(|fill| {
                                    fill.spawn((
                                        Node {
                                            width: Val::Percent(od_pct),
                                            height: Val::Percent(100.),
                                            ..default()
                                        },
                                        BackgroundColor(SKY_AMBER),
                                    ));
                                });
                            label(row_bar, art, format!("{:.1}s", g.overdrive_timer), 9.5, SKY_WHITE);
                        });
                    });
                } else {
                    let sub_txt = match (g.missile_level > 0, g.wingmen >= 2) {
                        (true, true) => "副武器：追踪导弹 + 双翼僚机",
                        (true, false) => "副武器：追踪导弹荚舱",
                        (false, true) => "副武器：双翼脉冲僚机",
                        (false, false) => "待升级副武器",
                    };
                    bot.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(11.), Val::Px(7.)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.),
                            ..default()
                        },
                        sky_panel_image(sa.panel_cyan.clone()),
                    ))
                    .with_children(|bl| {
                        label(
                            bl,
                            art,
                            format!("主炮 LV.{} · {}联散射", g.spread_level, g.spread_level.clamp(2, 5)),
                            10.,
                            SKY_WHITE,
                        );
                        label(bl, art, sub_txt, 8.5, SKY_EMERALD);
                    });
                }

                bot.spawn(Node {
                    align_items: AlignItems::FlexEnd,
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|pods| {
                    spawn_sky_pod(
                        pods,
                        art,
                        Action::SkyEmp,
                        sa.pod_emp.clone(),
                        52.,
                        "EMP",
                        format!("×{}", g.emp_count),
                        SKY_CYAN,
                    );
                    spawn_sky_pod(
                        pods,
                        art,
                        Action::SkyOverdrive,
                        if od_active {
                            sa.pod_overdrive_active.clone()
                        } else {
                            sa.pod_overdrive.clone()
                        },
                        62.,
                        if od_active { "激活" } else { "暴走" },
                        if od_active {
                            format!("{:.1}s", g.overdrive_timer)
                        } else {
                            format!("{:.0}%", g.overdrive * 100.)
                        },
                        if od_active { SKY_GOLD } else { SKY_AMBER },
                    );
                });
            });

            // Bottom micro-hint
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(8.),
                right: Val::Px(8.),
                bottom: Val::Px(7.),
                justify_content: JustifyContent::Center,
                ..row()
            })
            .with_children(|mh| {
                let txt = if boss_mode {
                    "优先击毁双翼炮台削弱弹幕 · 红光预警线提前 1.2s 提示"
                } else {
                    "全屏任意拖动 2D 飞行 · 松手进入子弹时间 (0.3×)"
                };
                label(mh, art, txt, 9., Color::srgba_u8(190, 228, 252, 220));
            });

            // 15. Roguelike 3-Pick Tactical Upgrade Modal
            if let Some(choices) = g.roguelike_choices {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        right: Val::Px(0.),
                        top: Val::Px(0.),
                        bottom: Val::Px(0.),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        row_gap: Val::Px(12.),
                        padding: UiRect::horizontal(Val::Px(12.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba_u8(4, 14, 32, 236)),
                ))
                .with_children(|ov| {
                    ov.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(14.), Val::Px(5.)),
                            ..default()
                        },
                        sky_panel_image(sa.panel_emerald.clone()),
                    ))
                    .with_children(|kicker| {
                        label(kicker, art, g.sector_cleared_label.clone(), 10., SKY_EMERALD);
                    });
                    label(ov, art, "选择 1 项战机强化", 21., SKY_WHITE);
                    label(
                        ov,
                        art,
                        format!(
                            "当前配置：主炮 LV.{} · 护盾 {}/{} · 僚机 ×{} · 连击 ×{}",
                            g.spread_level, g.lives, g.max_lives, g.wingmen, g.combo
                        ),
                        10.,
                        SKY_CYAN_SOFT,
                    );
                    for (idx, up) in choices.into_iter().enumerate() {
                        spawn_upgrade_card(ov, g, art, idx, up, width);
                    }
                    ov.spawn((
                        Button,
                        Action::SkyRerollUpgrades,
                        Node {
                            padding: UiRect::axes(Val::Px(18.), Val::Px(10.)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(7.),
                            ..row()
                        },
                        sky_panel_image(sa.panel_amber.clone()),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Node {
                                width: Val::Px(15.),
                                height: Val::Px(15.),
                                ..default()
                            },
                            ImageNode::new(sa.ico_refresh.clone()),
                        ));
                        label(
                            btn,
                            art,
                            format!("刷新强化词条 ({}/1)", g.rerolls_left),
                            12.,
                            SKY_GOLD,
                        );
                    });
                    label(
                        ov,
                        art,
                        "点击任意强化卡片立即装备并恢复战斗",
                        10.,
                        SKY_CYAN_SOFT,
                    );
                });
            }

            // 16. Pause / Defeat Overlay
            if g.paused || g.failed {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        right: Val::Px(0.),
                        top: Val::Px(0.),
                        bottom: Val::Px(0.),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba_u8(4, 12, 26, 200)),
                ))
                .with_children(|ov| {
                    ov.spawn((
                        Node {
                            width: Val::Px((width - 48.).min(300.)),
                            padding: UiRect::all(Val::Px(20.)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(12.),
                            ..default()
                        },
                        sky_panel_image(if g.failed {
                            sa.panel_crimson.clone()
                        } else {
                            sa.panel_cyan.clone()
                        }),
                    ))
                    .with_children(|card| {
                        label(
                            card,
                            art,
                            if g.failed { "战机受损坠落" } else { "战斗已暂停" },
                            20.,
                            if g.failed { SKY_CRIMSON } else { SKY_CYAN },
                        );
                        label(
                            card,
                            art,
                            format!(
                                "得分 {}  ·  击落 {}  ·  首领 {}",
                                g.score, g.enemies_defeated, g.bosses_defeated
                            ),
                            11.5,
                            SKY_WHITE,
                        );
                        if !g.failed {
                            card.spawn((
                                Button,
                                Action::SkyPause,
                                Node {
                                    width: Val::Px(180.),
                                    height: Val::Px(42.),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                sky_panel_image(sa.panel_emerald.clone()),
                            ))
                            .with_children(|b| label(b, art, "继续战斗", 13.5, SKY_EMERALD));
                        }
                        card.spawn((
                            Button,
                            Action::SkyReset,
                            Node {
                                width: Val::Px(180.),
                                height: Val::Px(42.),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            sky_panel_image(sa.panel_amber.clone()),
                        ))
                        .with_children(|b| label(b, art, "重新起飞", 13.5, SKY_GOLD));
                        card.spawn((
                            Button,
                            Action::Library,
                            Node {
                                width: Val::Px(180.),
                                height: Val::Px(40.),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            sky_panel_image(sa.panel_cyan.clone()),
                        ))
                        .with_children(|b| label(b, art, "返回游戏库", 12.5, SKY_CYAN_SOFT));
                    });
                });
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sky_drag_clamps_within_arena_bounds() {
        let mut g = SkyGame::new();
        g.set_drag_target(-0.5, 1.5);
        assert!(g.target_x >= 0.07 && g.target_y <= 0.87);
        g.move_2d(2.0, -2.0);
        assert!(g.x <= 0.93 && g.y >= 0.18);
    }

    #[test]
    fn sky_emp_converts_enemy_bullets_to_crystals() {
        let mut g = SkyGame::new();
        g.shots = vec![
            SkyShot { x: 0.5, y: 0.4, vx: 0., vy: 0.3, dmg: 1, friendly: false, kind: SkyShotKind::EnemyOrb, grazed: false },
            SkyShot { x: 0.3, y: 0.5, vx: 0., vy: 0.3, dmg: 1, friendly: false, kind: SkyShotKind::EnemyCoral, grazed: false },
        ];
        let emp_before = g.emp_count;
        assert!(g.trigger_emp());
        assert_eq!(g.emp_count, emp_before - 1);
        assert!(g.shots.iter().all(|s| s.friendly));
        assert_eq!(g.crystals.len(), 2);
    }

    #[test]
    fn sky_overdrive_activates_when_full() {
        let mut g = SkyGame::new();
        g.overdrive = 0.5;
        assert!(!g.trigger_overdrive());
        g.overdrive = 1.0;
        assert!(g.trigger_overdrive());
        assert!(g.overdrive_timer >= 5.9);
    }

    #[test]
    fn sky_graze_charges_overdrive_without_taking_damage() {
        let mut g = SkyGame::new();
        g.enemies.clear();
        g.overdrive = 0.2;
        g.shots = vec![SkyShot {
            x: g.x + 0.065,
            y: g.y,
            vx: 0.,
            vy: 0.,
            dmg: 1,
            friendly: false,
            kind: SkyShotKind::EnemyOrb,
            grazed: false,
        }];
        g.advance(0.);
        assert_eq!(g.lives, 3);
        assert!(g.overdrive > 0.2);
        assert!(g.score >= 40);
    }

    #[test]
    fn sky_roguelike_draft_pick_and_reroll() {
        let mut g = SkyGame::new();
        g.open_upgrade_draft();
        assert!(g.roguelike_choices.is_some());
        assert!(g.reroll_upgrades());
        assert_eq!(g.rerolls_left, 0);
        assert!(!g.reroll_upgrades());
        assert!(g.pick_upgrade(0));
        assert!(g.roguelike_choices.is_none());
        assert_eq!(g.stage, 2);
    }
}
