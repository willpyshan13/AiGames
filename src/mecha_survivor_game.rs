//! Pure core simulation, 6-weapon + 6-passive Super-Weapon evolution loop,
//! wave director, Boss 5-Draw chest, permanent meta talent tree & Endless mode
//! for 「机甲无双」(Mecha Survivor 3D PBR).

use bevy::math::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::f32::consts::PI;

pub const ARENA_HALF: f32 = 24.0;
pub const STANDARD_DURATION: f32 = 180.0;
pub const MAX_ENEMIES: usize = 165;
pub const MAX_PICKUPS: usize = 140;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum WeaponKind {
    Missile,
    Blade,
    Lightning,
    Bomb,
    Laser,
    Drone,
}

impl WeaponKind {
    pub fn idx(self) -> usize {
        match self {
            Self::Missile => 0,
            Self::Blade => 1,
            Self::Lightning => 2,
            Self::Bomb => 3,
            Self::Laser => 4,
            Self::Drone => 5,
        }
    }

    pub fn from_idx(i: usize) -> Self {
        match i {
            0 => Self::Missile,
            1 => Self::Blade,
            2 => Self::Lightning,
            3 => Self::Bomb,
            4 => Self::Laser,
            _ => Self::Drone,
        }
    }

    pub fn all() -> [Self; 6] {
        [
            Self::Missile,
            Self::Blade,
            Self::Lightning,
            Self::Bomb,
            Self::Laser,
            Self::Drone,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Missile => "追踪导弹",
            Self::Blade => "环绕光刀",
            Self::Lightning => "连锁闪电",
            Self::Bomb => "爆弹投射",
            Self::Laser => "穿透激光",
            Self::Drone => "浮游无人机",
        }
    }

    pub fn evolved_label(self) -> &'static str {
        match self {
            Self::Missile => "蜂群灭世弹幕",
            Self::Blade => "风暴光刀环",
            Self::Lightning => "雷神天雷电链",
            Self::Bomb => "末日火海陨石",
            Self::Laser => "星河贯穿光束",
            Self::Drone => "双子毁灭炮",
        }
    }

    pub fn pair_passive(self) -> PassiveKind {
        match self {
            Self::Missile => PassiveKind::Reload,
            Self::Blade => PassiveKind::Cooldown,
            Self::Lightning => PassiveKind::Magnet,
            Self::Bomb => PassiveKind::Area,
            Self::Laser => PassiveKind::Pierce,
            Self::Drone => PassiveKind::Crit,
        }
    }

    pub fn desc(self) -> [&'static str; 3] {
        match self {
            Self::Missile => ["发射追踪导弹轰炸", "范围爆炸溅射伤害", "升级增加导弹数量"],
            Self::Blade => ["能量光刀环绕护身", "近身击退冲来怪潮", "升级提高转速范围"],
            Self::Lightning => ["紫电在怪群间弹射", "附带感电减速效果", "升级增加弹射次数"],
            Self::Bomb => ["抛射爆弹留火圈", "范围持续灼烧跳字", "升级扩大火海半径"],
            Self::Laser => ["高能光束横扫直线", "贯穿整排装甲敌军", "升级加宽光束伤害"],
            Self::Drone => ["自动巡航浮游僚机", "优先追杀首领精英", "升级提升射速火力"],
        }
    }

    pub fn evolved_desc(self) -> [&'static str; 3] {
        match self {
            Self::Missile => ["满屏拐弯自动追击", "爆炸范围翻倍", "伤害提升 +120%"],
            Self::Blade => ["6把一直旋转光刀", "超大护身扫击范围", "伤害提升 +110%"],
            Self::Lightning => ["天雷弹射至12目标", "强力感电减速控制", "暴击伤害 +80%"],
            Self::Bomb => ["陨石连环引爆火海", "持续高伤大范围圈", "灼烧速度翻倍"],
            Self::Laser => ["星河宽束贯穿全屏", "冷却大幅缩短", "对首领增伤 +90%"],
            Self::Drone => ["双子浮游高速连射", "追踪高能暴击光弹", "秒杀精英首领"],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PassiveKind {
    Reload,
    Cooldown,
    Magnet,
    Area,
    Pierce,
    Crit,
}

impl PassiveKind {
    pub fn idx(self) -> usize {
        match self {
            Self::Reload => 0,
            Self::Cooldown => 1,
            Self::Magnet => 2,
            Self::Area => 3,
            Self::Pierce => 4,
            Self::Crit => 5,
        }
    }

    pub fn from_idx(i: usize) -> Self {
        match i {
            0 => Self::Reload,
            1 => Self::Cooldown,
            2 => Self::Magnet,
            3 => Self::Area,
            4 => Self::Pierce,
            _ => Self::Crit,
        }
    }

    pub fn all() -> [Self; 6] {
        [
            Self::Reload,
            Self::Cooldown,
            Self::Magnet,
            Self::Area,
            Self::Pierce,
            Self::Crit,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Reload => "装弹核",
            Self::Cooldown => "冷却核",
            Self::Magnet => "磁力增幅圈",
            Self::Area => "范围核",
            Self::Pierce => "穿透核",
            Self::Crit => "暴击核",
        }
    }

    pub fn desc(self) -> [&'static str; 3] {
        match self {
            Self::Reload => ["弹药装填速度 +18%", "导弹连发更密集", "配对：追踪导弹"],
            Self::Cooldown => ["全部冷却缩减 +12%", "光刀激光高频触发", "配对：环绕光刀"],
            Self::Magnet => ["拾取范围 +35%", "经验吸取速度 +50%", "配对：连锁闪电"],
            Self::Area => ["攻击范围半径 +20%", "火海爆炸更大", "配对：爆弹投射"],
            Self::Pierce => ["光束穿透伤害 +22%", "横扫成排怪潮", "配对：穿透激光"],
            Self::Crit => ["暴击几率 +10%", "暴击伤害 +25%", "配对：浮游无人机"],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetaTalent {
    Firepower,
    Armor,
    Speed,
    MagnetMeta,
    Greed,
    Revive,
}

impl MetaTalent {
    pub fn all() -> [Self; 6] {
        [
            Self::Firepower,
            Self::Armor,
            Self::Speed,
            Self::MagnetMeta,
            Self::Greed,
            Self::Revive,
        ]
    }

    pub fn idx(self) -> usize {
        match self {
            Self::Firepower => 0,
            Self::Armor => 1,
            Self::Speed => 2,
            Self::MagnetMeta => 3,
            Self::Greed => 4,
            Self::Revive => 5,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Firepower => "火力增幅",
            Self::Armor => "重甲生命",
            Self::Speed => "推进移速",
            Self::MagnetMeta => "磁吸范围",
            Self::Greed => "金币加成",
            Self::Revive => "复活核心",
        }
    }

    pub fn max_level(self) -> u8 {
        match self {
            Self::Revive => 2,
            _ => 5,
        }
    }

    pub fn cost_for(self, cur_lv: u8) -> u32 {
        match self {
            Self::Revive => 1200 + cur_lv as u32 * 800,
            _ => 200 + cur_lv as u32 * 200,
        }
    }

    pub fn effect_text(self, lv: u8) -> String {
        match self {
            Self::Firepower => format!("+{}% 基础攻击", lv as u32 * 12),
            Self::Armor => format!("+{}% 最大生命", lv as u32 * 20),
            Self::Speed => format!("+{}% 移动速度", lv as u32 * 8),
            Self::MagnetMeta => format!("+{}% 拾取半径", lv as u32 * 20),
            Self::Greed => format!("+{}% 掉率收益", lv as u32 * 15),
            Self::Revive => format!("满血复活 {lv} 次"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum MsRunMode {
    #[default]
    Standard,
    Endless,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsScreen {
    Playing,
    LevelUp,
    BossChest,
    Hangar,
    Paused,
    GameOver { victory: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpgradeChoice {
    Weapon(WeaponKind),
    Passive(PassiveKind),
    Evolve(WeaponKind),
}

#[derive(Clone, Debug)]
pub struct ChestReward {
    pub title: &'static str,
    pub tier: &'static str,
    pub is_gold: bool,
    pub is_epic: bool,
    pub kind: ChestRewardKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChestRewardKind {
    Evolve(WeaponKind),
    Weapon(WeaponKind),
    Passive(PassiveKind),
    Coins(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Swarmer,
    Spider,
    Tank,
    Elite,
    Boss,
}

#[derive(Clone, Debug)]
pub struct Hero {
    pub pos: Vec2,
    pub facing: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub xp: f32,
    pub xp_next: f32,
    pub level: u32,
    pub invuln: f32,
    pub revives_left: u8,
    pub walk_phase: f32,
    pub weapons: [u8; 6],
    pub evolved: [bool; 6],
    pub passives: [u8; 6],
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub id: u64,
    pub kind: EnemyKind,
    pub pos: Vec2,
    pub hp: f32,
    pub max_hp: f32,
    pub radius: f32,
    pub speed: f32,
    pub dmg: f32,
    pub hit_flash: f32,
    pub slow_timer: f32,
    pub shoot_cd: f32,
    pub walk_phase: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjKind {
    Missile,
    DroneBolt,
    BombShell,
    EnemyOrb,
}

#[derive(Clone, Debug)]
pub struct Projectile {
    pub kind: ProjKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub dmg: f32,
    pub radius: f32,
    pub life: f32,
    pub target_id: Option<u64>,
    pub trail: Vec<Vec2>,
    pub is_evolved: bool,
}

#[derive(Clone, Debug)]
pub struct LightningArc {
    pub pts: Vec<Vec2>,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Clone, Debug)]
pub struct FirePool {
    pub pos: Vec2,
    pub radius: f32,
    pub life: f32,
    pub dmg: f32,
    pub tick_cd: f32,
}

#[derive(Clone, Debug)]
pub struct LaserBeam {
    pub origin: Vec2,
    pub angle: f32,
    pub len: f32,
    pub width: f32,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickupKind {
    XpCyan,
    XpGreen,
    XpGold,
    Coin,
    MagnetGlobe,
    Medkit,
    BossChest,
}

#[derive(Clone, Debug)]
pub struct Pickup {
    pub kind: PickupKind,
    pub pos: Vec2,
    pub magnetized: bool,
    pub phase: f32,
}

#[derive(Clone, Debug)]
pub struct ExplosionFx {
    pub pos: Vec2,
    pub radius: f32,
    pub life: f32,
    pub max_life: f32,
    pub is_crit: bool,
}

#[derive(Clone, Debug)]
pub struct DamagePop {
    pub pos: Vec2,
    pub text: String,
    /// 0=normal white, 1=crit gold, 2=magnet cyan, 3=heal green
    pub color_kind: u8,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsSfx {
    Missile,
    BladeHit,
    Lightning,
    Laser,
    Explosion,
    XpGem(u8),
    Magnet,
    LevelUp,
    ChestOpen,
    Hit,
    Victory,
    Defeat,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MsSave {
    #[serde(default)]
    pub coins: u32,
    #[serde(default)]
    pub talents: [u8; 6],
    #[serde(default)]
    pub best_kills: u32,
    #[serde(default)]
    pub best_time: f32,
    #[serde(default)]
    pub standard_cleared: bool,
}

pub struct MechaSurvivorGame {
    pub save: MsSave,
    pub screen: MsScreen,
    pub run_mode: MsRunMode,
    pub hero: Hero,
    pub enemies: Vec<Enemy>,
    pub projectiles: Vec<Projectile>,
    pub lightnings: Vec<LightningArc>,
    pub fire_pools: Vec<FirePool>,
    pub lasers: Vec<LaserBeam>,
    pub pickups: Vec<Pickup>,
    pub explosions: Vec<ExplosionFx>,
    pub popups: Vec<DamagePop>,
    pub choices: Vec<UpgradeChoice>,
    pub chest_rewards: Vec<ChestReward>,
    pub elapsed: f32,
    pub clock: f32,
    pub kills: u32,
    pub run_coins: u32,
    pub blade_angle: f32,
    pub screen_shake: f32,
    pub preview_frozen: bool,
    pub preview_show_chest: bool,
    pub save_dirty: bool,
    pub ui_dirty: bool,
    pub sfx_queue: VecDeque<MsSfx>,
    next_enemy_id: u64,
    rng_state: u64,
    spawn_cd: f32,
    elite_idx: usize,
    boss_idx: usize,
    weapon_cds: [f32; 6],
    blade_hit_cd: f32,
    gem_streak: u8,
    gem_streak_timer: f32,
    rerolls_left: u8,
}

impl MechaSurvivorGame {
    pub fn new(save: MsSave) -> Self {
        let mut g = Self {
            save,
            screen: MsScreen::Playing,
            run_mode: MsRunMode::Standard,
            hero: Self::fresh_hero([0; 6]),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            lightnings: Vec::new(),
            fire_pools: Vec::new(),
            lasers: Vec::new(),
            pickups: Vec::new(),
            explosions: Vec::new(),
            popups: Vec::new(),
            choices: Vec::new(),
            chest_rewards: Vec::new(),
            elapsed: 0.0,
            clock: 0.0,
            kills: 0,
            run_coins: 0,
            blade_angle: 0.0,
            screen_shake: 0.0,
            preview_frozen: false,
            preview_show_chest: false,
            save_dirty: false,
            ui_dirty: true,
            sfx_queue: VecDeque::new(),
            next_enemy_id: 1,
            rng_state: 0x9E37_79B9_7F4A_7C15,
            spawn_cd: 0.4,
            elite_idx: 0,
            boss_idx: 0,
            weapon_cds: [0.0; 6],
            blade_hit_cd: 0.0,
            gem_streak: 0,
            gem_streak_timer: 0.0,
            rerolls_left: 2,
        };
        g.start_run(MsRunMode::Standard);
        g
    }

    fn fresh_hero(talents: [u8; 6]) -> Hero {
        let max_hp = 120.0 * (1.0 + talents[MetaTalent::Armor.idx()] as f32 * 0.20);
        let mut weapons = [0u8; 6];
        weapons[WeaponKind::Missile.idx()] = 1;
        weapons[WeaponKind::Blade.idx()] = 1;
        Hero {
            pos: Vec2::ZERO,
            facing: Vec2::new(0.25, -0.96).normalize(),
            hp: max_hp,
            max_hp,
            xp: 0.0,
            xp_next: 24.0,
            level: 1,
            invuln: 0.0,
            revives_left: talents[MetaTalent::Revive.idx()],
            walk_phase: 0.0,
            weapons,
            evolved: [false; 6],
            passives: [0; 6],
        }
    }

    fn next_f32(&mut self) -> f32 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.rng_state >> 40) as f32) / ((1u64 << 24) as f32)
    }

    pub fn dmg_mult(&self) -> f32 {
        1.0 + self.save.talents[MetaTalent::Firepower.idx()] as f32 * 0.12
    }

    pub fn move_speed(&self) -> f32 {
        6.8 * (1.0 + self.save.talents[MetaTalent::Speed.idx()] as f32 * 0.08)
    }

    pub fn magnet_radius(&self) -> f32 {
        3.4 * (1.0 + self.save.talents[MetaTalent::MagnetMeta.idx()] as f32 * 0.20)
            * (1.0 + self.hero.passives[PassiveKind::Magnet.idx()] as f32 * 0.35)
    }

    pub fn area_mult(&self) -> f32 {
        1.0 + self.hero.passives[PassiveKind::Area.idx()] as f32 * 0.20
    }

    pub fn cd_mult(&self) -> f32 {
        let p_cd = self.hero.passives[PassiveKind::Cooldown.idx()] as f32 * 0.12;
        let p_rel = self.hero.passives[PassiveKind::Reload.idx()] as f32 * 0.08;
        (1.0 - p_cd - p_rel).clamp(0.32, 1.0)
    }

    pub fn crit_chance(&self) -> f32 {
        (0.14 + self.hero.passives[PassiveKind::Crit.idx()] as f32 * 0.10).clamp(0.0, 0.85)
    }

    pub fn start_run(&mut self, mode: MsRunMode) {
        self.run_mode = mode;
        self.screen = MsScreen::Playing;
        self.preview_frozen = false;
        self.preview_show_chest = false;
        self.hero = Self::fresh_hero(self.save.talents);
        self.enemies.clear();
        self.projectiles.clear();
        self.lightnings.clear();
        self.fire_pools.clear();
        self.lasers.clear();
        self.pickups.clear();
        self.explosions.clear();
        self.popups.clear();
        self.choices.clear();
        self.chest_rewards.clear();
        self.elapsed = 0.0;
        self.kills = 0;
        self.run_coins = 0;
        self.spawn_cd = 0.25;
        self.elite_idx = 0;
        self.boss_idx = 0;
        self.weapon_cds = [0.0; 6];
        self.screen_shake = 0.0;
        self.rerolls_left = 2;

        // Spawn an exciting opening ring of cyber-bugs far enough for calm entry!
        for i in 0..10 {
            let ang = (i as f32 / 10.0) * 2.0 * PI;
            let pos = Vec2::new(ang.cos() * 13.0, ang.sin() * 11.0);
            self.spawn_enemy(if i % 3 == 0 { EnemyKind::Spider } else { EnemyKind::Swarmer }, pos);
        }
        self.ui_dirty = true;
    }

    pub fn open_hangar(&mut self) {
        self.screen = MsScreen::Hangar;
        self.preview_show_chest = false;
        self.ui_dirty = true;
    }

    pub fn toggle_pause(&mut self) {
        self.screen = match self.screen {
            MsScreen::Playing => MsScreen::Paused,
            MsScreen::Paused => MsScreen::Playing,
            other => other,
        };
        self.ui_dirty = true;
    }

    pub fn buy_talent(&mut self, t: MetaTalent) -> bool {
        let idx = t.idx();
        let lv = self.save.talents[idx];
        if lv >= t.max_level() {
            return false;
        }
        let cost = t.cost_for(lv);
        if self.save.coins < cost {
            return false;
        }
        self.save.coins -= cost;
        self.save.talents[idx] = lv + 1;
        self.save_dirty = true;
        self.ui_dirty = true;
        self.sfx_queue.push_back(MsSfx::LevelUp);
        true
    }

    pub fn active_boss(&self) -> Option<&Enemy> {
        self.enemies.iter().find(|e| e.kind == EnemyKind::Boss)
    }

    fn spawn_enemy(&mut self, kind: EnemyKind, pos: Vec2) {
        if self.enemies.len() >= MAX_ENEMIES && kind != EnemyKind::Boss {
            return;
        }
        let t_scale = 1.0 + (self.elapsed / 45.0) * 0.42;
        let (hp, rad, spd, dmg) = match kind {
            EnemyKind::Swarmer => (22.0 * t_scale, 0.50, 2.7, 9.0),
            EnemyKind::Spider => (46.0 * t_scale, 0.64, 2.25, 13.0),
            EnemyKind::Tank => (115.0 * t_scale, 0.85, 1.55, 18.0),
            EnemyKind::Elite => (360.0 * t_scale, 1.15, 2.0, 22.0),
            EnemyKind::Boss => (1650.0 * t_scale, 1.85, 1.35, 30.0),
        };
        let id = self.next_enemy_id;
        self.next_enemy_id += 1;
        self.enemies.push(Enemy {
            id,
            kind,
            pos,
            hp,
            max_hp: hp,
            radius: rad,
            speed: spd,
            dmg,
            hit_flash: 0.0,
            slow_timer: 0.0,
            shoot_cd: 2.2,
            walk_phase: (id as f32) * 0.73,
        });
    }

    pub fn advance(&mut self, dt: f32, move_input: Vec2) {
        if dt <= 1e-5 {
            return;
        }
        let dt = dt.clamp(0.0, 0.05);
        self.clock += dt;
        self.blade_angle += dt * (3.4 + if self.hero.evolved[WeaponKind::Blade.idx()] { 2.2 } else { 0.0 });
        self.screen_shake = (self.screen_shake - dt * 3.5).max(0.0);

        if self.preview_frozen {
            return;
        }
        if self.screen != MsScreen::Playing {
            return;
        }

        self.elapsed += dt;
        self.hero.invuln = (self.hero.invuln - dt).max(0.0);
        self.gem_streak_timer = (self.gem_streak_timer - dt).max(0.0);
        if self.gem_streak_timer <= 0.0 {
            self.gem_streak = 0;
        }

        // 1. Move hero smoothly inside arena
        let mv = if move_input.length_squared() > 0.001 {
            move_input.clamp_length_max(1.0)
        } else {
            Vec2::ZERO
        };
        if mv.length_squared() > 0.01 {
            self.hero.facing = mv.normalize();
            self.hero.walk_phase += dt * 11.0;
        }
        self.hero.pos = (self.hero.pos + mv * self.move_speed() * dt)
            .clamp(Vec2::splat(-ARENA_HALF + 1.2), Vec2::splat(ARENA_HALF - 1.2));

        // 2. Wave Director (Standard ramps 0..180s; Endless ramps forever!)
        self.spawn_cd -= dt;
        if self.spawn_cd <= 0.0 {
            let rate = (0.95 - (self.elapsed / 180.0) * 0.68).clamp(0.18, 0.95);
            self.spawn_cd = rate;
            let batch = if self.elapsed > 110.0 { 4 } else if self.elapsed > 45.0 { 3 } else { 2 };
            for _ in 0..batch {
                let ang = self.next_f32() * 2.0 * PI;
                let dist = 15.0 + self.next_f32() * 5.0;
                let p = (self.hero.pos + Vec2::new(ang.cos() * dist, ang.sin() * dist))
                    .clamp(Vec2::splat(-ARENA_HALF + 1.0), Vec2::splat(ARENA_HALF - 1.0));
                let r = self.next_f32();
                let kind = if self.elapsed > 60.0 && r > 0.80 {
                    EnemyKind::Tank
                } else if r > 0.42 {
                    EnemyKind::Spider
                } else {
                    EnemyKind::Swarmer
                };
                self.spawn_enemy(kind, p);
            }
        }
        let elite_marks = [35.0, 80.0, 125.0, 165.0];
        if self.elite_idx < elite_marks.len() && self.elapsed >= elite_marks[self.elite_idx] {
            self.elite_idx += 1;
            let ang = self.next_f32() * 2.0 * PI;
            self.spawn_enemy(EnemyKind::Elite, self.hero.pos + Vec2::new(ang.cos() * 14.0, ang.sin() * 11.0));
        }
        let boss_time = 55.0 + self.boss_idx as f32 * 55.0;
        if self.elapsed >= boss_time && self.active_boss().is_none() {
            self.boss_idx += 1;
            let ang = self.next_f32() * 2.0 * PI;
            self.spawn_enemy(EnemyKind::Boss, self.hero.pos + Vec2::new(ang.cos() * 13.0, ang.sin() * 10.0));
            self.ui_dirty = true;
        }

        // 3. Fire All Owned Automatic Weapons
        self.fire_weapons(dt);

        // 4. Update Orbiting Plasma Blades Damage
        self.blade_hit_cd -= dt;
        if self.hero.weapons[WeaponKind::Blade.idx()] > 0 && self.blade_hit_cd <= 0.0 {
            self.blade_hit_cd = 0.16;
            let lv = self.hero.weapons[WeaponKind::Blade.idx()];
            let evo = self.hero.evolved[WeaponKind::Blade.idx()];
            let count = if evo { 6 } else { (1 + lv as usize).min(5) };
            let orbit_r = (if evo { 3.9 } else { 3.0 }) * self.area_mult();
            let dmg = (28.0 + lv as f32 * 10.0) * if evo { 2.1 } else { 1.0 } * self.dmg_mult();
            for bi in 0..count {
                let ang = self.blade_angle + (bi as f32 / count as f32) * 2.0 * PI;
                let bp = self.hero.pos + Vec2::new(ang.cos() * orbit_r, ang.sin() * orbit_r);
                self.damage_enemies_in_radius(bp, 1.05, dmg, true);
            }
        }

        // 5. Update Projectiles
        let mut new_explosions = Vec::new();
        let mut hit_events: Vec<(Vec2, f32, f32)> = Vec::new();
        let mut fire_spawns: Vec<(Vec2, f32, f32)> = Vec::new();
        let mut i = 0;
        while i < self.projectiles.len() {
            self.projectiles[i].life -= dt;
            if self.projectiles[i].kind == ProjKind::Missile {
                // Smooth homing turn toward closest alive enemy
                if let Some(target_pos) = self.nearest_enemy_pos(self.projectiles[i].pos, 18.0) {
                    let desired = (target_pos - self.projectiles[i].pos).normalize_or_zero();
                    let cur_spd = self.projectiles[i].vel.length().max(11.0);
                    let turn = if self.projectiles[i].is_evolved { 9.0 } else { 5.8 };
                    let nv = (self.projectiles[i].vel.normalize_or_zero() + desired * turn * dt).normalize_or_zero();
                    self.projectiles[i].vel = nv * cur_spd;
                }
                let p_pos = self.projectiles[i].pos;
                self.projectiles[i].trail.push(p_pos);
                if self.projectiles[i].trail.len() > 8 {
                    self.projectiles[i].trail.remove(0);
                }
            }
            let vel = self.projectiles[i].vel;
            self.projectiles[i].pos += vel * dt;

            let p = self.projectiles[i].pos;
            let pr = self.projectiles[i].radius;
            let pd = self.projectiles[i].dmg;
            let pk = self.projectiles[i].kind;
            let evo = self.projectiles[i].is_evolved;

            let mut consumed = self.projectiles[i].life <= 0.0;
            if pk == ProjKind::EnemyOrb {
                if p.distance(self.hero.pos) < 0.95 {
                    self.damage_hero(pd);
                    consumed = true;
                }
            } else if !consumed {
                let hit = self.enemies.iter().any(|e| e.pos.distance(p) < e.radius + pr);
                if hit || (pk == ProjKind::BombShell && self.projectiles[i].life <= 0.05) {
                    if pk == ProjKind::Missile {
                        let rad = (if evo { 3.1 } else { 1.85 }) * self.area_mult();
                        hit_events.push((p, rad, pd));
                        new_explosions.push((p, rad));
                    } else if pk == ProjKind::BombShell {
                        let rad = (if evo { 3.6 } else { 2.4 }) * self.area_mult();
                        hit_events.push((p, rad, pd));
                        fire_spawns.push((p, rad, if evo { 4.8 } else { 3.2 }));
                        new_explosions.push((p, rad));
                    } else {
                        hit_events.push((p, 0.9, pd));
                    }
                    consumed = true;
                }
            }
            if consumed {
                self.projectiles.swap_remove(i);
            } else {
                i += 1;
            }
        }
        for (p, rad, dmg) in hit_events {
            self.damage_enemies_in_radius(p, rad, dmg, false);
        }
        for (p, rad) in new_explosions {
            self.explosions.push(ExplosionFx { pos: p, radius: rad, life: 0.34, max_life: 0.34, is_crit: rad > 2.2 });
            self.sfx_queue.push_back(MsSfx::Explosion);
            self.screen_shake = (self.screen_shake + 0.14).min(0.65);
        }
        for (p, rad, life) in fire_spawns {
            self.fire_pools.push(FirePool { pos: p, radius: rad, life, dmg: 18.0 * self.dmg_mult(), tick_cd: 0.1 });
        }

        // 6. Update Fire Pools
        let mut pool_hits = Vec::new();
        self.fire_pools.retain_mut(|fp| {
            fp.life -= dt;
            fp.tick_cd -= dt;
            if fp.tick_cd <= 0.0 {
                fp.tick_cd = 0.28;
                pool_hits.push((fp.pos, fp.radius, fp.dmg));
            }
            fp.life > 0.0
        });
        for (p, rad, dmg) in pool_hits {
            self.damage_enemies_in_radius(p, rad, dmg, false);
        }

        // 7. Decay transient VFX
        self.lightnings.retain_mut(|l| { l.life -= dt; l.life > 0.0 });
        self.lasers.retain_mut(|l| { l.life -= dt; l.life > 0.0 });
        self.explosions.retain_mut(|e| { e.life -= dt; e.life > 0.0 });
        self.popups.retain_mut(|p| { p.life -= dt; p.pos.y += dt * 1.45; p.life > 0.0 });

        // 8. Update Enemies & Contact Damage
        let hero_pos = self.hero.pos;
        let mut hero_dmg = 0.0;
        let mut enemy_orbs = Vec::new();
        for e in &mut self.enemies {
            e.hit_flash = (e.hit_flash - dt * 5.0).max(0.0);
            e.slow_timer = (e.slow_timer - dt).max(0.0);
            let dir = (hero_pos - e.pos).normalize_or_zero();
            let spd_mult = if e.slow_timer > 0.0 { 0.45 } else { 1.0 };
            e.pos += dir * e.speed * spd_mult * dt;
            e.walk_phase += dt * 7.5;
            if e.pos.distance(hero_pos) < e.radius + 0.72 {
                hero_dmg += e.dmg;
            }
            if matches!(e.kind, EnemyKind::Boss | EnemyKind::Elite) {
                e.shoot_cd -= dt;
                if e.shoot_cd <= 0.0 {
                    e.shoot_cd = if e.kind == EnemyKind::Boss { 2.4 } else { 3.5 };
                    enemy_orbs.push((e.pos, dir * 6.4, e.dmg * 0.8));
                }
            }
        }
        for (p, v, d) in enemy_orbs {
            self.projectiles.push(Projectile {
                kind: ProjKind::EnemyOrb,
                pos: p,
                vel: v,
                dmg: d,
                radius: 0.42,
                life: 4.5,
                target_id: None,
                trail: Vec::new(),
                is_evolved: false,
            });
        }
        if hero_dmg > 0.0 {
            self.damage_hero(hero_dmg);
        }

        // 9. Remove Dead Enemies & Spawn Loot
        let mut loot_drops = Vec::new();
        let mut killed_boss = false;
        self.enemies.retain(|e| {
            if e.hp <= 0.0 {
                loot_drops.push((e.kind, e.pos));
                if e.kind == EnemyKind::Boss {
                    killed_boss = true;
                }
                false
            } else {
                true
            }
        });
        for (kind, pos) in loot_drops {
            self.kills += 1;
            if self.pickups.len() < MAX_PICKUPS || matches!(kind, EnemyKind::Boss | EnemyKind::Elite) {
                let pkind = match kind {
                    EnemyKind::Boss => PickupKind::BossChest,
                    EnemyKind::Elite => PickupKind::XpGold,
                    EnemyKind::Tank => PickupKind::XpGreen,
                    EnemyKind::Spider if self.next_f32() < 0.25 => PickupKind::Coin,
                    _ if self.next_f32() < 0.035 => PickupKind::MagnetGlobe,
                    _ if self.next_f32() < 0.015 => PickupKind::Medkit,
                    _ if self.next_f32() < 0.30 => PickupKind::XpGreen,
                    _ => PickupKind::XpCyan,
                };
                self.pickups.push(Pickup { kind: pkind, pos, magnetized: false, phase: self.clock });
            }
        }
        if killed_boss && self.run_mode == MsRunMode::Standard && self.elapsed >= STANDARD_DURATION - 25.0 {
            self.finish_run(true);
            return;
        }

        // 10. Magnet & Collect Pickups
        let mrad = self.magnet_radius();
        let mut i = 0;
        let mut hit_magnet = false;
        let mut hit_chest = false;
        while i < self.pickups.len() {
            self.pickups[i].phase += dt * 4.0;
            let d = self.pickups[i].pos.distance(hero_pos);
            if d < mrad && !matches!(self.pickups[i].kind, PickupKind::BossChest) {
                self.pickups[i].magnetized = true;
            }
            if self.pickups[i].magnetized {
                let dir = (hero_pos - self.pickups[i].pos).normalize_or_zero();
                self.pickups[i].pos += dir * 18.5 * dt;
            }
            if d < 0.92 {
                let pk = self.pickups.swap_remove(i).kind;
                match pk {
                    PickupKind::XpCyan => self.gain_xp(8.0),
                    PickupKind::XpGreen => self.gain_xp(18.0),
                    PickupKind::XpGold => self.gain_xp(55.0),
                    PickupKind::Coin => {
                        let greed = 1.0 + self.save.talents[MetaTalent::Greed.idx()] as f32 * 0.15;
                        let amt = (15.0 * greed) as u32;
                        self.run_coins += amt;
                    }
                    PickupKind::MagnetGlobe => hit_magnet = true,
                    PickupKind::Medkit => {
                        self.hero.hp = (self.hero.hp + self.hero.max_hp * 0.35).min(self.hero.max_hp);
                        self.spawn_pop(self.hero.pos + Vec2::new(0.0, 1.2), "+HP".into(), 3);
                    }
                    PickupKind::BossChest => hit_chest = true,
                }
            } else {
                i += 1;
            }
        }
        if hit_magnet {
            self.trigger_magnet_globe();
        }
        if hit_chest {
            self.open_boss_chest();
        }
    }

    pub fn trigger_magnet_globe(&mut self) {
        for p in &mut self.pickups {
            if matches!(p.kind, PickupKind::XpCyan | PickupKind::XpGreen | PickupKind::XpGold | PickupKind::Coin) {
                p.magnetized = true;
            }
        }
        self.spawn_pop(self.hero.pos + Vec2::new(0.0, 1.6), "全屏磁铁!".into(), 2);
        self.sfx_queue.push_back(MsSfx::Magnet);
    }

    fn gain_xp(&mut self, amt: f32) {
        self.hero.xp += amt;
        self.gem_streak = self.gem_streak.saturating_add(1).min(12);
        self.gem_streak_timer = 0.65;
        self.sfx_queue.push_back(MsSfx::XpGem(self.gem_streak));
        if self.hero.xp >= self.hero.xp_next && self.screen == MsScreen::Playing {
            self.hero.xp -= self.hero.xp_next;
            self.hero.level += 1;
            self.hero.xp_next = 24.0 + self.hero.level as f32 * 16.0;
            self.roll_level_up_choices();
            self.screen = MsScreen::LevelUp;
            self.ui_dirty = true;
            self.sfx_queue.push_back(MsSfx::LevelUp);
        }
    }

    fn fire_weapons(&mut self, dt: f32) {
        let cd_m = self.cd_mult();
        let hero_pos = self.hero.pos;

        // 0: Homing Missiles
        if self.hero.weapons[0] > 0 {
            self.weapon_cds[0] -= dt;
            if self.weapon_cds[0] <= 0.0 {
                let lv = self.hero.weapons[0];
                let evo = self.hero.evolved[0];
                self.weapon_cds[0] = (if evo { 0.42 } else { 0.92 }) * cd_m;
                let count = if evo { 5 } else { (1 + lv as usize / 2).min(4) };
                for mi in 0..count {
                    let ang = self.hero.facing.y.atan2(self.hero.facing.x)
                        + (mi as f32 - (count as f32 - 1.0) * 0.5) * 0.45;
                    self.projectiles.push(Projectile {
                        kind: ProjKind::Missile,
                        pos: hero_pos + Vec2::new(ang.cos() * 0.6, ang.sin() * 0.6),
                        vel: Vec2::new(ang.cos() * 12.5, ang.sin() * 12.5),
                        dmg: (36.0 + lv as f32 * 14.0) * if evo { 2.2 } else { 1.0 } * self.dmg_mult(),
                        radius: 0.45,
                        life: 2.6,
                        target_id: None,
                        trail: Vec::new(),
                        is_evolved: evo,
                    });
                }
                self.sfx_queue.push_back(MsSfx::Missile);
            }
        }

        // 2: Chain Lightning
        if self.hero.weapons[2] > 0 {
            self.weapon_cds[2] -= dt;
            if self.weapon_cds[2] <= 0.0 && !self.enemies.is_empty() {
                let lv = self.hero.weapons[2];
                let evo = self.hero.evolved[2];
                self.weapon_cds[2] = (if evo { 0.72 } else { 1.35 }) * cd_m;
                let jumps = if evo { 12 } else { 3 + lv as usize };
                let dmg = (30.0 + lv as f32 * 12.0) * if evo { 1.8 } else { 1.0 } * self.dmg_mult();
                let mut pts = vec![hero_pos];
                let mut cur = hero_pos;
                let mut hit_ids = Vec::new();
                for _ in 0..jumps {
                    let next = self
                        .enemies
                        .iter()
                        .filter(|e| !hit_ids.contains(&e.id) && e.pos.distance(cur) < 7.5)
                        .min_by(|a, b| a.pos.distance(cur).partial_cmp(&b.pos.distance(cur)).unwrap_or(std::cmp::Ordering::Equal))
                        .map(|e| (e.id, e.pos));
                    let Some((eid, epos)) = next else { break };
                    hit_ids.push(eid);
                    pts.push(epos);
                    cur = epos;
                }
                if pts.len() > 1 {
                    for eid in &hit_ids {
                        if let Some(e) = self.enemies.iter_mut().find(|x| x.id == *eid) {
                            e.hp -= dmg;
                            e.hit_flash = 1.0;
                            e.slow_timer = if evo { 1.8 } else { 0.85 };
                        }
                    }
                    self.lightnings.push(LightningArc { pts, life: 0.22, max_life: 0.22 });
                    self.sfx_queue.push_back(MsSfx::Lightning);
                }
            }
        }

        // 3: Bomb Shells -> Fire Pools
        if self.hero.weapons[3] > 0 {
            self.weapon_cds[3] -= dt;
            if self.weapon_cds[3] <= 0.0 {
                let lv = self.hero.weapons[3];
                let evo = self.hero.evolved[3];
                self.weapon_cds[3] = (if evo { 1.2 } else { 2.1 }) * cd_m;
                let target = self.nearest_enemy_pos(hero_pos, 16.0).unwrap_or(hero_pos + Vec2::new(5.0, 2.0));
                let dir = (target - hero_pos).normalize_or_zero();
                self.projectiles.push(Projectile {
                    kind: ProjKind::BombShell,
                    pos: hero_pos,
                    vel: dir * 9.5,
                    dmg: (42.0 + lv as f32 * 18.0) * if evo { 1.9 } else { 1.0 } * self.dmg_mult(),
                    radius: 0.55,
                    life: 0.72,
                    target_id: None,
                    trail: Vec::new(),
                    is_evolved: evo,
                });
            }
        }

        // 4: Piercing Laser Beam
        if self.hero.weapons[4] > 0 {
            self.weapon_cds[4] -= dt;
            if self.weapon_cds[4] <= 0.0 {
                let lv = self.hero.weapons[4];
                let evo = self.hero.evolved[4];
                self.weapon_cds[4] = (if evo { 0.95 } else { 1.85 }) * cd_m;
                let target = self.nearest_enemy_pos(hero_pos, 20.0).unwrap_or(hero_pos + self.hero.facing * 12.0);
                let dir = (target - hero_pos).normalize_or_zero();
                let ang = dir.y.atan2(dir.x);
                let len = 18.0;
                let w = (if evo { 1.25 } else { 0.72 }) * self.area_mult();
                let dmg = (56.0 + lv as f32 * 22.0) * (1.0 + self.hero.passives[PassiveKind::Pierce.idx()] as f32 * 0.22) * if evo { 1.9 } else { 1.0 } * self.dmg_mult();
                self.lasers.push(LaserBeam { origin: hero_pos, angle: ang, len, width: w, life: 0.22, max_life: 0.22 });
                let end = hero_pos + dir * len;
                let mut pops = Vec::new();
                for e in &mut self.enemies {
                    if dist_to_segment(e.pos, hero_pos, end) < e.radius + w * 0.65 {
                        e.hp -= dmg;
                        e.hit_flash = 1.0;
                        pops.push((e.pos, dmg));
                    }
                }
                for (p, d) in pops.into_iter().take(4) {
                    self.spawn_pop(p, format!("{d:.0}"), 2);
                }
                self.sfx_queue.push_back(MsSfx::Laser);
            }
        }

        // 5: Flanking Combat Drones
        if self.hero.weapons[5] > 0 {
            self.weapon_cds[5] -= dt;
            if self.weapon_cds[5] <= 0.0 && !self.enemies.is_empty() {
                let lv = self.hero.weapons[5];
                let evo = self.hero.evolved[5];
                self.weapon_cds[5] = (if evo { 0.28 } else { 0.56 }) * cd_m;
                let target = self
                    .active_boss()
                    .map(|b| b.pos)
                    .or_else(|| self.nearest_enemy_pos(hero_pos, 18.0))
                    .unwrap_or(hero_pos + Vec2::X * 5.0);
                for side in [-1.0f32, 1.0] {
                    let dp = hero_pos + Vec2::new(side * 1.65, 0.25);
                    let dir = (target - dp).normalize_or_zero();
                    self.projectiles.push(Projectile {
                        kind: ProjKind::DroneBolt,
                        pos: dp,
                        vel: dir * 18.0,
                        dmg: (24.0 + lv as f32 * 9.0) * if evo { 1.85 } else { 1.0 } * self.dmg_mult(),
                        radius: 0.35,
                        life: 1.4,
                        target_id: None,
                        trail: Vec::new(),
                        is_evolved: evo,
                    });
                }
            }
        }
    }

    fn nearest_enemy_pos(&self, from: Vec2, max_d: f32) -> Option<Vec2> {
        self.enemies
            .iter()
            .filter(|e| e.hp > 0.0 && e.pos.distance(from) <= max_d)
            .min_by(|a, b| a.pos.distance(from).partial_cmp(&b.pos.distance(from)).unwrap_or(std::cmp::Ordering::Equal))
            .map(|e| e.pos)
    }

    fn damage_enemies_in_radius(&mut self, center: Vec2, rad: f32, base_dmg: f32, knockback: bool) {
        let crit_c = self.crit_chance();
        let mut pops = Vec::new();
        let roll = self.next_f32();
        let is_crit = roll < crit_c;
        let dmg = base_dmg * if is_crit { 1.85 } else { 1.0 };
        for e in &mut self.enemies {
            if e.pos.distance(center) <= rad + e.radius {
                e.hp -= dmg;
                e.hit_flash = 1.0;
                if knockback && e.kind != EnemyKind::Boss {
                    let push = (e.pos - center).normalize_or_zero();
                    e.pos += push * 0.48;
                }
                if pops.len() < 3 {
                    pops.push((e.pos, dmg, is_crit));
                }
            }
        }
        for (p, d, c) in pops {
            if self.popups.len() < 26 {
                let txt = if c { format!("暴击 {:.0}!", d) } else { format!("{d:.0}") };
                self.spawn_pop(p + Vec2::new(0.0, 0.7), txt, if c { 1 } else { 0 });
            }
        }
    }

    fn damage_hero(&mut self, dmg: f32) {
        if self.hero.invuln > 0.0 || self.screen != MsScreen::Playing {
            return;
        }
        self.hero.hp -= dmg;
        self.hero.invuln = 0.55;
        self.screen_shake = 0.42;
        self.sfx_queue.push_back(MsSfx::Hit);
        if self.hero.hp <= 0.0 {
            if self.hero.revives_left > 0 {
                self.hero.revives_left -= 1;
                self.hero.hp = self.hero.max_hp;
                self.hero.invuln = 2.0;
                self.spawn_pop(self.hero.pos + Vec2::new(0.0, 1.5), "复活!".into(), 3);
            } else {
                self.finish_run(false);
            }
        }
    }

    fn finish_run(&mut self, victory: bool) {
        self.save.coins += self.run_coins + if victory { 500 } else { 100 };
        if self.kills > self.save.best_kills {
            self.save.best_kills = self.kills;
        }
        if self.elapsed > self.save.best_time {
            self.save.best_time = self.elapsed;
        }
        if victory && self.run_mode == MsRunMode::Standard {
            self.save.standard_cleared = true;
        }
        self.screen = MsScreen::GameOver { victory };
        self.save_dirty = true;
        self.ui_dirty = true;
        self.sfx_queue.push_back(if victory { MsSfx::Victory } else { MsSfx::Defeat });
    }

    fn spawn_pop(&mut self, pos: Vec2, text: String, color_kind: u8) {
        self.popups.push(DamagePop { pos, text, color_kind, life: 0.72, max_life: 0.72 });
    }

    // -------------------------------------------------------------------------
    // Level-Up 3-Choice & Boss Golden Chest 5-Draw
    // -------------------------------------------------------------------------

    pub fn ready_evolution(&self) -> Option<WeaponKind> {
        WeaponKind::all().into_iter().find(|&w| {
            self.hero.weapons[w.idx()] >= 5
                && self.hero.passives[w.pair_passive().idx()] >= 1
                && !self.hero.evolved[w.idx()]
        })
    }

    pub fn roll_level_up_choices(&mut self) {
        self.choices.clear();
        if let Some(evo) = self.ready_evolution() {
            self.choices.push(UpgradeChoice::Evolve(evo));
        }
        let mut pool = Vec::new();
        for w in WeaponKind::all() {
            if self.hero.weapons[w.idx()] < 5 && !self.hero.evolved[w.idx()] {
                pool.push(UpgradeChoice::Weapon(w));
            }
        }
        for p in PassiveKind::all() {
            if self.hero.passives[p.idx()] < 5 {
                pool.push(UpgradeChoice::Passive(p));
            }
        }
        while self.choices.len() < 3 && !pool.is_empty() {
            let idx = (self.next_f32() * pool.len() as f32) as usize % pool.len();
            self.choices.push(pool.swap_remove(idx));
        }
    }

    pub fn reroll_choices(&mut self) {
        if self.rerolls_left > 0 && self.screen == MsScreen::LevelUp {
            self.rerolls_left -= 1;
            self.roll_level_up_choices();
            self.ui_dirty = true;
        }
    }

    pub fn pick_upgrade(&mut self, slot: usize) {
        let Some(&choice) = self.choices.get(slot) else { return };
        match choice {
            UpgradeChoice::Weapon(w) => {
                self.hero.weapons[w.idx()] = (self.hero.weapons[w.idx()] + 1).min(5);
            }
            UpgradeChoice::Passive(p) => {
                self.hero.passives[p.idx()] = (self.hero.passives[p.idx()] + 1).min(5);
            }
            UpgradeChoice::Evolve(w) => {
                self.hero.evolved[w.idx()] = true;
                self.hero.weapons[w.idx()] = 5;
            }
        }
        self.choices.clear();
        self.screen = MsScreen::Playing;
        self.ui_dirty = true;
        self.sfx_queue.push_back(MsSfx::LevelUp);
    }

    pub fn open_boss_chest(&mut self) {
        self.chest_rewards.clear();
        if let Some(evo) = self.ready_evolution() {
            self.chest_rewards.push(ChestReward {
                title: evo.evolved_label(),
                tier: "超武",
                is_gold: true,
                is_epic: false,
                kind: ChestRewardKind::Evolve(evo),
            });
        }
        let w_all = WeaponKind::all();
        let p_all = PassiveKind::all();
        while self.chest_rewards.len() < 4 {
            if self.chest_rewards.len() % 2 == 0 {
                let w = w_all[(self.next_f32() * 6.0) as usize % 6];
                self.chest_rewards.push(ChestReward {
                    title: w.label(),
                    tier: "史诗",
                    is_gold: false,
                    is_epic: true,
                    kind: ChestRewardKind::Weapon(w),
                });
            } else {
                let p = p_all[(self.next_f32() * 6.0) as usize % 6];
                self.chest_rewards.push(ChestReward {
                    title: p.label(),
                    tier: "史诗",
                    is_gold: false,
                    is_epic: true,
                    kind: ChestRewardKind::Passive(p),
                });
            }
        }
        self.chest_rewards.push(ChestReward {
            title: "金币大奖 +800",
            tier: "资源",
            is_gold: false,
            is_epic: false,
            kind: ChestRewardKind::Coins(800),
        });
        self.screen = MsScreen::BossChest;
        self.ui_dirty = true;
        self.sfx_queue.push_back(MsSfx::ChestOpen);
    }

    pub fn claim_boss_chest(&mut self) {
        let rewards = std::mem::take(&mut self.chest_rewards);
        for r in rewards {
            match r.kind {
                ChestRewardKind::Evolve(w) => {
                    self.hero.evolved[w.idx()] = true;
                    self.hero.weapons[w.idx()] = 5;
                }
                ChestRewardKind::Weapon(w) => {
                    self.hero.weapons[w.idx()] = (self.hero.weapons[w.idx()] + 1).min(5);
                }
                ChestRewardKind::Passive(p) => {
                    self.hero.passives[p.idx()] = (self.hero.passives[p.idx()] + 1).min(5);
                }
                ChestRewardKind::Coins(c) => {
                    self.run_coins += c;
                    self.save.coins += c;
                }
            }
        }
        self.preview_show_chest = false;
        self.screen = MsScreen::Playing;
        self.save_dirty = true;
        self.ui_dirty = true;
    }

    // -------------------------------------------------------------------------
    // Deterministic Preview Scenes Matching Approved Mockups
    // -------------------------------------------------------------------------

    pub fn prepare_preview_scene(&mut self, scene: &str) {
        self.start_run(MsRunMode::Standard);
        self.preview_frozen = true;
        self.enemies.clear();
        self.projectiles.clear();
        self.lightnings.clear();
        self.pickups.clear();
        self.explosions.clear();
        self.popups.clear();

        self.hero.pos = Vec2::ZERO;
        self.hero.level = 14;
        self.hero.xp = 178.0;
        self.hero.xp_next = 248.0;
        self.hero.weapons = [5, 5, 3, 2, 1, 2];
        self.hero.evolved = [true, true, false, false, false, false];
        self.hero.passives = [2, 2, 2, 1, 1, 1];
        self.elapsed = 138.0; // 02:18
        self.kills = 642;
        self.run_coins = 1280;

        // Swarm of ~32 menacing spider-mechs & cyber-bugs closing in
        for i in 0..32 {
            let ang = (i as f32 / 32.0) * 2.0 * PI + (i % 3) as f32 * 0.08;
            let dist = 5.4 + (i % 4) as f32 * 1.45;
            let p = Vec2::new(ang.cos() * dist * 1.25, ang.sin() * dist * 0.85);
            let k = if i % 4 == 0 { EnemyKind::Spider } else { EnemyKind::Swarmer };
            self.spawn_enemy(k, p);
        }
        // Towering crimson Siege Boss mech in upper-right quadrant!
        self.spawn_enemy(EnemyKind::Boss, Vec2::new(5.6, 3.3));
        if let Some(b) = self.enemies.last_mut() {
            b.hp = b.max_hp * 0.62;
        }
        // Curving orange homing missiles with trails
        for (ang, dist) in [(-2.45f32, 4.8), (2.25, 4.2), (0.85, 5.2), (-0.42, 4.9)] {
            let mp = Vec2::new(ang.cos() * dist, ang.sin() * dist * 0.78);
            self.projectiles.push(Projectile {
                kind: ProjKind::Missile,
                pos: mp,
                vel: Vec2::new(ang.cos() * 12.0, ang.sin() * 10.0),
                dmg: 120.0,
                radius: 0.45,
                life: 2.0,
                target_id: None,
                trail: (1..=6).map(|k| mp * (k as f32 / 7.0)).collect(),
                is_evolved: true,
            });
            self.explosions.push(ExplosionFx { pos: mp * 1.15, radius: 1.85, life: 0.24, max_life: 0.34, is_crit: true });
        }
        // Violet chain lightning arcs leaping outward (cleanly spaced away from crit popups!)
        self.lightnings.push(LightningArc {
            pts: vec![Vec2::ZERO, Vec2::new(-3.1, -1.6), Vec2::new(-5.8, -0.5), Vec2::new(-8.4, -2.1)],
            life: 0.22,
            max_life: 0.22,
        });
        self.lightnings.push(LightningArc {
            pts: vec![Vec2::ZERO, Vec2::new(3.8, 1.4), Vec2::new(6.8, 0.2), Vec2::new(9.2, 1.8)],
            life: 0.22,
            max_life: 0.22,
        });
        // Scattered glowing cyan & emerald XP crystals streaking inward
        for i in 0..24 {
            let ang = (i as f32 / 24.0) * 2.0 * PI + 0.14;
            let dist = 3.2 + (i % 3) as f32 * 1.65;
            self.pickups.push(Pickup {
                kind: if i % 3 == 0 { PickupKind::XpGreen } else { PickupKind::XpCyan },
                pos: Vec2::new(ang.cos() * dist * 1.2, ang.sin() * dist * 0.8),
                magnetized: true,
                phase: i as f32 * 0.5,
            });
        }
        // Crisp battlefield floating damage popups
        self.spawn_pop(Vec2::new(-5.2, 2.6), "暴击 1260!".into(), 1);
        self.spawn_pop(Vec2::new(5.6, -2.5), "暴击 980!".into(), 1);
        self.spawn_pop(Vec2::new(-0.3, 1.8), "全屏磁铁!".into(), 2);

        match scene {
            "upgrade" => {
                self.screen = MsScreen::LevelUp;
                self.choices = vec![
                    UpgradeChoice::Evolve(WeaponKind::Missile),
                    UpgradeChoice::Weapon(WeaponKind::Lightning),
                    UpgradeChoice::Passive(PassiveKind::Magnet),
                ];
            }
            "meta" => {
                self.screen = MsScreen::Hangar;
                self.preview_show_chest = true;
                self.save.coins = 3420;
                self.save.talents = [4, 3, 2, 4, 3, 1];
                self.chest_rewards = vec![
                    ChestReward { title: "蜂群灭世弹幕", tier: "超武", is_gold: true, is_epic: false, kind: ChestRewardKind::Evolve(WeaponKind::Missile) },
                    ChestReward { title: "风暴光刀环", tier: "超武", is_gold: true, is_epic: false, kind: ChestRewardKind::Evolve(WeaponKind::Blade) },
                    ChestReward { title: "星河贯穿光束", tier: "史诗", is_gold: false, is_epic: true, kind: ChestRewardKind::Weapon(WeaponKind::Laser) },
                    ChestReward { title: "双子毁灭炮", tier: "史诗", is_gold: false, is_epic: true, kind: ChestRewardKind::Weapon(WeaponKind::Drone) },
                    ChestReward { title: "金币大奖 +800", tier: "资源", is_gold: false, is_epic: false, kind: ChestRewardKind::Coins(800) },
                ];
            }
            _ => {
                self.screen = MsScreen::Playing;
            }
        }
        self.ui_dirty = true;
    }
}

fn dist_to_segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let l2 = ab.length_squared();
    if l2 < 1e-6 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hero_moves_and_clamps_to_arena() {
        let mut g = MechaSurvivorGame::new(MsSave::default());
        for _ in 0..120 {
            g.advance(0.05, Vec2::new(1.0, 0.0));
        }
        assert!(g.hero.pos.x <= ARENA_HALF - 1.19);
        assert!(g.hero.pos.x > 10.0);
    }

    #[test]
    fn zero_dt_never_produces_nan() {
        let mut g = MechaSurvivorGame::new(MsSave::default());
        g.advance(0.0, Vec2::new(1.0, 1.0));
        assert!(g.hero.pos.is_finite());
        assert!(g.hero.hp.is_finite());
    }

    #[test]
    fn all_weapons_damage_enemies() {
        let mut g = MechaSurvivorGame::new(MsSave::default());
        g.enemies.clear();
        g.hero.weapons = [3, 3, 3, 3, 3, 3];
        g.spawn_enemy(EnemyKind::Tank, Vec2::new(3.2, 0.0));
        let hp0 = g.enemies[0].hp;
        for _ in 0..60 {
            g.advance(1.0 / 30.0, Vec2::ZERO);
        }
        assert!(g.enemies.is_empty() || g.enemies[0].hp < hp0);
    }

    #[test]
    fn evolution_eligibility_and_activation() {
        let mut g = MechaSurvivorGame::new(MsSave::default());
        g.hero.weapons[WeaponKind::Missile.idx()] = 5;
        assert!(g.ready_evolution().is_none());
        g.hero.passives[PassiveKind::Reload.idx()] = 1;
        assert_eq!(g.ready_evolution(), Some(WeaponKind::Missile));
        g.roll_level_up_choices();
        assert_eq!(g.choices[0], UpgradeChoice::Evolve(WeaponKind::Missile));
        g.pick_upgrade(0);
        assert!(g.hero.evolved[WeaponKind::Missile.idx()]);
    }

    #[test]
    fn magnet_globe_pulls_all_pickups() {
        let mut g = MechaSurvivorGame::new(MsSave::default());
        g.pickups.push(Pickup { kind: PickupKind::XpCyan, pos: Vec2::new(14.0, 12.0), magnetized: false, phase: 0.0 });
        g.pickups.push(Pickup { kind: PickupKind::XpGold, pos: Vec2::new(-15.0, -9.0), magnetized: false, phase: 0.0 });
        g.trigger_magnet_globe();
        assert!(g.pickups.iter().all(|p| p.magnetized));
    }

    #[test]
    fn boss_spawns_and_chest_five_draw_claims() {
        let mut g = MechaSurvivorGame::new(MsSave::default());
        g.elapsed = 55.5;
        g.advance(0.02, Vec2::ZERO);
        assert!(g.active_boss().is_some());
        g.open_boss_chest();
        assert_eq!(g.screen, MsScreen::BossChest);
        assert_eq!(g.chest_rewards.len(), 5);
        let c0 = g.save.coins;
        g.claim_boss_chest();
        assert_eq!(g.screen, MsScreen::Playing);
        assert!(g.save.coins >= c0 + 800);
    }

    #[test]
    fn revive_core_saves_from_fatal_hit() {
        let mut save = MsSave::default();
        save.talents[MetaTalent::Revive.idx()] = 1;
        let mut g = MechaSurvivorGame::new(save);
        g.damage_hero(9999.0);
        assert_eq!(g.screen, MsScreen::Playing);
        assert_eq!(g.hero.revives_left, 0);
        assert!((g.hero.hp - g.hero.max_hp).abs() < 1e-3);
    }

    #[test]
    fn meta_talent_purchase_and_save_roundtrip() {
        let mut save = MsSave::default();
        save.coins = 1000;
        let mut g = MechaSurvivorGame::new(save);
        assert!(g.buy_talent(MetaTalent::Firepower));
        assert_eq!(g.save.talents[MetaTalent::Firepower.idx()], 1);
        assert_eq!(g.save.coins, 800);
        let json = serde_json::to_string(&g.save).unwrap();
        let loaded: MsSave = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.talents[MetaTalent::Firepower.idx()], 1);
        assert_eq!(loaded.coins, 800);
    }

    #[test]
    fn preview_scenes_populate_cleanly() {
        let mut g = MechaSurvivorGame::new(MsSave::default());
        g.prepare_preview_scene("battle");
        assert_eq!(g.screen, MsScreen::Playing);
        assert!(g.active_boss().is_some());
        g.prepare_preview_scene("upgrade");
        assert_eq!(g.screen, MsScreen::LevelUp);
        assert_eq!(g.choices.len(), 3);
        g.prepare_preview_scene("meta");
        assert_eq!(g.screen, MsScreen::Hangar);
        assert_eq!(g.chest_rewards.len(), 5);
    }

    #[test]
    fn endless_mode_scales_past_standard_duration() {
        let mut g = MechaSurvivorGame::new(MsSave::default());
        g.start_run(MsRunMode::Endless);
        g.elapsed = 200.0;
        g.advance(0.02, Vec2::ZERO);
        assert_eq!(g.screen, MsScreen::Playing);
    }
}
