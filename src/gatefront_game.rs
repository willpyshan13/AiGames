//! Pure-Rust core simulation for 「枪火军团 · 原生版」 (Gatefront Offline).
//! Parity target: offline WebGL2 engine (`assets/gatefront_web/engine.js`).
//! Endless bridge progression, alternating upright & floor gates, red-to-green flipping,
//! extreme dodge overdrive & slow-mo, airstrike jets, 3 Boss variants with weakpoints,
//! full 18-card roguelite pool with paid reroll & stacking, paused-run save/resume,
//! and aligned 5-track base upgrades + audio/gameplay settings.

use serde::{Deserialize, Serialize};

pub const BRIDGE_HALF_W: f32 = 5.4;
pub const SQUAD_MAX_X: f32 = 3.9;
pub const SQUAD_Z: f32 = 5.0;
pub const BOSS_Z: f32 = -12.0;
pub const STAGE_COUNT: usize = 8;
pub const REROLL_COST: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GatefrontScreen {
    #[default]
    Hangar,
    Battle,
    Boss,
    Cards,
    Victory,
    Defeat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GatefrontModal {
    #[default]
    None,
    Upgrades,
    Pause,
    Records,
    Settings,
    Help,
    Codex,
    Nick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GatefrontSfx {
    Shot,
    ShotFalcon,
    ShotShotgun,
    ShotVulcan,
    ShotLaser,
    Hit,
    Clang,
    Kill,
    Flip,
    Gate,
    Dodge,
    Airstrike,
    Boss,
    Bad,
    Hurt,
    Card,
    PreviewCombat,
    PreviewBgm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SparkKind {
    Gold,
    Red,
    Cyan,
    Brass,
    Smoke,
}

#[derive(Clone, Debug)]
pub struct SparkParticle {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub size: f32,
    pub kind: SparkKind,
    pub life: f32,
    pub max_life: f32,
    pub grav: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShockwaveTone {
    Gold,
    Cyan,
    Green,
    Orange,
}

#[derive(Clone, Debug)]
pub struct ShockwaveFx {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub radius: f32,
    pub color: ShockwaveTone,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Clone, Debug)]
pub struct LightningArc {
    pub x1: f32,
    pub z1: f32,
    pub x2: f32,
    pub z2: f32,
    pub life: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopupTone {
    Gold,
    Cyan,
    Green,
    Orange,
    Red,
}

#[derive(Clone, Debug)]
pub struct FloatingPopup {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub tone: PopupTone,
    pub big: bool,
    pub life: f32,
    pub max_life: f32,
}

fn default_true() -> bool {
    true
}

fn default_pct() -> u16 {
    100
}

fn default_gun_vol() -> u16 {
    75
}

fn default_hit_vol() -> u16 {
    85
}

fn default_bgm_vol() -> u16 {
    30
}

fn default_merits() -> u32 {
    360
}

fn default_one_usize() -> usize {
    1
}

fn default_unlocked_weapons() -> [bool; 4] {
    [true, true, true, false]
}

pub const DEFAULT_BOARD: &[(&str, u32)] = &[
    ("离线尖兵一号", 415118),
    ("蓝隼队长", 338785),
    ("铁轨爆破手", 322404),
    ("雷霆机炮手", 196416),
    ("破甲突击兵", 166899),
    ("蓝港突击队", 163053),
    ("无尽守夜人", 161740),
    ("星环射手", 158935),
    ("浮游盾机", 154768),
    ("红羽战甲", 137486),
];

pub const PRESET_CALLSIGNS: &[&str] = &[
    "蓝隼队长",
    "星环尖兵",
    "铁轨突击",
    "无尽突击",
    "雷霆机师",
    "红羽战甲",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GatefrontPlayMode {
    Campaign,
    #[default]
    Endless,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum BulletStyle {
    #[default]
    Falcon,
    Shotgun,
    Gatling,
    Rail,
    Arc,
    Nova,
    Prism,
    Seeker,
    Glacier,
    Fire,
    Ice,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GatefrontAmmo {
    Fire,
    Ice,
    Spark,
    Split,
    Through,
    Core,
}

impl GatefrontAmmo {
    pub const ALL: [Self; 6] = [
        Self::Fire,
        Self::Ice,
        Self::Spark,
        Self::Split,
        Self::Through,
        Self::Core,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Fire => "熔火弹",
            Self::Ice => "霜裂弹",
            Self::Spark => "电链弹",
            Self::Split => "分裂弹",
            Self::Through => "相位弹",
            Self::Core => "超载弹",
        }
    }

    pub fn short_tag(self) -> &'static str {
        match self {
            Self::Fire => "爆燃+22%",
            Self::Ice => "冰冻减速",
            Self::Spark => "电弧+2",
            Self::Split => "分裂散射",
            Self::Through => "贯穿+2",
            Self::Core => "暴击+18%",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GatefrontSynergy {
    HiveBarrage,
    FrostfireShatter,
    PrismShear,
    ClusterStar,
    StormFrost,
    OrbitalSeeker,
    OverloadGatling,
    FalconTwinStorm,
}

impl GatefrontSynergy {
    pub fn name(self) -> &'static str {
        match self {
            Self::HiveBarrage => "蜂暴弹幕",
            Self::FrostfireShatter => "霜火碎甲",
            Self::PrismShear => "双镜剪击",
            Self::ClusterStar => "集束星爆",
            Self::StormFrost => "雷霜电链",
            Self::OrbitalSeeker => "星轨追击",
            Self::OverloadGatling => "超载机炮",
            Self::FalconTwinStorm => "双隼风暴",
        }
    }

    pub fn short_desc(self) -> &'static str {
        match self {
            Self::HiveBarrage => "弹道+2 · 射速+18%",
            Self::FrostfireShatter => "减速目标伤害×2 · 碎甲爆破",
            Self::PrismShear => "贯穿+3 · 重甲/首领×1.35",
            Self::ClusterStar => "爆炸额外分裂4道破片",
            Self::StormFrost => "电弧连跳3目标并冰冻",
            Self::OrbitalSeeker => "追踪弹贯穿+3 · 威力+25%",
            Self::OverloadGatling => "暴击+25% · 暴击续超频",
            Self::FalconTwinStorm => "隔轮追加双发高速弹",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SummonKind {
    MechBeast,
    Gunship,
}

impl SummonKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::MechBeast => "机械战兽",
            Self::Gunship => "武装战机",
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::MechBeast => "战援 · 冲刺撕咬",
            Self::Gunship => "战援 · 盘旋扫射",
        }
    }
}

#[derive(Clone, Debug)]
pub struct BattlefieldSummon {
    pub kind: SummonKind,
    pub x: f32,
    pub z: f32,
    pub vx: f32,
    pub fire_cd: f32,
    pub lunge_cd: f32,
    pub life: f32,
    pub max_life: f32,
}

#[derive(Clone, Debug)]
pub struct RoadBarrier {
    pub x: f32,
    pub z: f32,
    pub half_w: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub flash: f32,
    pub grazed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FusedModule {
    pub weapon: GatefrontWeapon,
    pub rank: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GatefrontWeapon {
    #[default]
    FalconRifle,
    RiftShotgun,
    ThunderCannon,
    Railgun,
    StarRingLaser,
    NovaCannon,
    PrismTwin,
    SeekerPulse,
    GlacierBeam,
}

impl GatefrontWeapon {
    pub const ALL: [Self; 9] = [
        Self::FalconRifle,
        Self::RiftShotgun,
        Self::ThunderCannon,
        Self::Railgun,
        Self::StarRingLaser,
        Self::NovaCannon,
        Self::PrismTwin,
        Self::SeekerPulse,
        Self::GlacierBeam,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::FalconRifle => 0,
            Self::RiftShotgun => 1,
            Self::ThunderCannon => 2,
            Self::Railgun => 3,
            Self::StarRingLaser => 4,
            Self::NovaCannon => 5,
            Self::PrismTwin => 6,
            Self::SeekerPulse => 7,
            Self::GlacierBeam => 8,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::FalconRifle => "蓝隼步枪",
            Self::RiftShotgun => "裂光散枪",
            Self::ThunderCannon => "蜂群机炮",
            Self::Railgun => "贯星磁轨",
            Self::StarRingLaser => "雷暴电枪",
            Self::NovaCannon => "陨星重炮",
            Self::PrismTwin => "光镜双炮",
            Self::SeekerPulse => "群星脉冲",
            Self::GlacierBeam => "冰河光束",
        }
    }

    pub fn ammo_label(self) -> &'static str {
        match self {
            Self::FalconRifle => "双连射",
            Self::RiftShotgun => "扇形散射",
            Self::ThunderCannon => "密集连射",
            Self::Railgun => "贯穿光束",
            Self::StarRingLaser => "连锁电弧",
            Self::NovaCannon => "范围爆炸",
            Self::PrismTwin => "双束交射",
            Self::SeekerPulse => "追踪弹",
            Self::GlacierBeam => "冰冻穿透",
        }
    }

    pub fn tag(self) -> &'static str {
        self.ammo_label()
    }

    pub fn base_rate(self) -> f32 {
        match self {
            Self::FalconRifle => 4.13,
            Self::RiftShotgun => 2.38,
            Self::ThunderCannon => 8.06,
            Self::Railgun => 1.92,
            Self::StarRingLaser => 3.51,
            Self::NovaCannon => 1.45,
            Self::PrismTwin => 3.62,
            Self::SeekerPulse => 3.23,
            Self::GlacierBeam => 3.13,
        }
    }

    pub fn fire_interval(self) -> f32 {
        1.0 / self.base_rate()
    }

    pub fn dmg_mul(self) -> f32 {
        match self {
            Self::FalconRifle => 1.00,
            Self::RiftShotgun => 0.91,
            Self::ThunderCannon => 0.66,
            Self::Railgun => 2.66,
            Self::StarRingLaser => 1.24,
            Self::NovaCannon => 3.37,
            Self::PrismTwin => 0.86,
            Self::SeekerPulse => 1.27,
            Self::GlacierBeam => 1.56,
        }
    }

    pub fn base_damage(self) -> f32 {
        12.0 * self.dmg_mul()
    }

    pub fn spread(self) -> f32 {
        match self {
            Self::FalconRifle => 0.14,
            Self::RiftShotgun => 0.56,
            Self::ThunderCannon => 0.12,
            Self::Railgun => 0.04,
            Self::StarRingLaser => 0.16,
            Self::NovaCannon => 0.08,
            Self::PrismTwin => 0.24,
            Self::SeekerPulse => 0.22,
            Self::GlacierBeam => 0.06,
        }
    }

    pub fn bullet_speed(self) -> f32 {
        match self {
            Self::FalconRifle => 32.0,
            Self::RiftShotgun => 29.0,
            Self::ThunderCannon => 38.0,
            Self::Railgun => 50.0,
            Self::StarRingLaser => 34.0,
            Self::NovaCannon => 24.0,
            Self::PrismTwin => 40.0,
            Self::SeekerPulse => 27.0,
            Self::GlacierBeam => 46.0,
        }
    }

    pub fn range(self) -> f32 {
        match self {
            Self::FalconRifle => 17.0,
            Self::RiftShotgun => 15.0,
            Self::ThunderCannon => 18.0,
            Self::Railgun => 21.0,
            Self::StarRingLaser => 20.0,
            Self::NovaCannon => 19.0,
            Self::PrismTwin => 19.0,
            Self::SeekerPulse => 22.0,
            Self::GlacierBeam => 21.0,
        }
    }

    pub fn base_pierce(self) -> u8 {
        match self {
            Self::Railgun | Self::GlacierBeam => 6,
            Self::PrismTwin => 2,
            _ => 1,
        }
    }

    pub fn base_chain(self) -> u8 {
        match self {
            Self::StarRingLaser => 3,
            _ => 0,
        }
    }

    pub fn pellet_count(self) -> usize {
        match self {
            Self::RiftShotgun => 3,
            Self::PrismTwin => 2,
            _ => 1,
        }
    }

    pub fn builtin_aoe(self) -> f32 {
        if self == Self::NovaCannon { 2.8 } else { 0.0 }
    }

    pub fn builtin_homing(self) -> bool {
        self == Self::SeekerPulse
    }

    pub fn builtin_slow(self) -> bool {
        self == Self::GlacierBeam
    }

    pub fn color_kind(self) -> BulletStyle {
        match self {
            Self::FalconRifle => BulletStyle::Falcon,
            Self::RiftShotgun => BulletStyle::Shotgun,
            Self::ThunderCannon => BulletStyle::Gatling,
            Self::Railgun => BulletStyle::Rail,
            Self::StarRingLaser => BulletStyle::Arc,
            Self::NovaCannon => BulletStyle::Nova,
            Self::PrismTwin => BulletStyle::Prism,
            Self::SeekerPulse => BulletStyle::Seeker,
            Self::GlacierBeam => BulletStyle::Glacier,
        }
    }

    pub fn unlock_cost(self) -> u32 {
        0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpgradeKind {
    Ammo,
    Hp,
    Fire,
    Armor,
    Airstrike,
}

impl UpgradeKind {
    pub const ALL: [Self; 5] = [
        Self::Ammo,
        Self::Hp,
        Self::Fire,
        Self::Armor,
        Self::Airstrike,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Ammo => "起始弹量",
            Self::Hp => "队长生命",
            Self::Fire => "基础火力",
            Self::Armor => "初始装甲",
            Self::Airstrike => "支援充能",
        }
    }

    pub fn fmt_val(self, lv: u8) -> String {
        match self {
            Self::Ammo => format!("{} 发", 1 + u32::from(lv)),
            Self::Hp => format!("{} 点", 100 + u32::from(lv) * 12),
            Self::Fire => format!("{}%", 100 + u32::from(lv) * 8),
            Self::Armor => format!("{lv} 层"),
            Self::Airstrike => format!("{}%", 15 + u32::from(lv) * 12),
        }
    }
}

pub fn stage_name(stage: usize) -> &'static str {
    match stage {
        1 => "海湾前哨桥",
        2 => "钢缆断崖道",
        3 => "跨海高架桥",
        4 => "夕阳货运线",
        5 => "风暴铁轨桥",
        6 => "裂空防波堤",
        7 => "熔炉跨海段",
        _ => "末日堡垒终线",
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PausedRunSnapshot {
    pub hp: f32,
    pub max_hp: f32,
    pub armor_pips: u8,
    pub score: u32,
    pub dist_traveled: f32,
    pub run_time: f32,
    pub kills: u32,
    pub oc_kills: u32,
    pub bosses_defeated: u32,
    pub sector: u32,
    pub squad_count: u32,
    pub wingman_drones: u8,
    pub bonus_pellets: usize,
    pub bonus_damage_mult: f32,
    pub bonus_fire_rate: f32,
    pub bonus_pierce: u8,
    pub chain_bounces: u8,
    pub range_bonus: f32,
    pub aoe_radius: f32,
    pub crit_chance: f32,
    pub magnet_bonus: f32,
    pub shield_burst: bool,
    pub bullet_speed_mult: f32,
    pub oc_bonus: f32,
    pub active_weapon: GatefrontWeapon,
    pub airstrike_charge: f32,
    pub bonus_airstrike_charge_mult: f32,
    pub bonus_airstrike_mult: f32,
    pub pending_merits: u32,
    pub spent_reroll: u32,
    #[serde(default)]
    pub owned_card_indices: Vec<usize>,
    #[serde(default)]
    pub card_levels: Vec<u8>,
    #[serde(default)]
    pub gates_passed: u32,
    #[serde(default)]
    pub gun_transformed: bool,
    #[serde(default = "default_one_u8")]
    pub gun_level: u8,
    #[serde(default)]
    pub fused_modules: Vec<FusedModule>,
    #[serde(default)]
    pub ammo_kind: Option<(GatefrontAmmo, u8)>,
    #[serde(default)]
    pub army_rank: u8,
    #[serde(default)]
    pub army_xp: u8,
    #[serde(default)]
    pub active_synergies: Vec<GatefrontSynergy>,
}

fn default_one_u8() -> u8 {
    1
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GatefrontSave {
    #[serde(default = "default_merits")]
    pub merits: u32,
    #[serde(default)]
    pub ammo_lv: u8,
    #[serde(default)]
    pub hp_lv: u8,
    #[serde(default)]
    pub fire_lv: u8,
    #[serde(default)]
    pub armor_lv: u8,
    #[serde(default)]
    pub airstrike_lv: u8,
    // Legacy persisted fields kept with defaults for backward compatibility
    #[serde(default)]
    pub squad_lv: u8,
    #[serde(default)]
    pub score_lv: u8,
    #[serde(default = "default_unlocked_weapons")]
    pub unlocked_weapons: [bool; 4],
    #[serde(default)]
    pub primary_weapon: GatefrontWeapon,
    #[serde(default)]
    pub secondary_weapon: GatefrontWeapon,
    #[serde(default = "default_one_usize")]
    pub max_stage_unlocked: usize,
    #[serde(default = "default_one_usize")]
    pub selected_stage: usize,
    #[serde(default)]
    pub best_endless_score: u32,
    #[serde(default = "default_merits")]
    pub total_merits: u32,
    #[serde(default)]
    pub runs_played: u32,
    #[serde(default)]
    pub best_bosses: u32,
    #[serde(default)]
    pub best_dist: u32,
    #[serde(default)]
    pub best_time: u32,
    #[serde(default)]
    pub nick: String,
    #[serde(default)]
    pub local_scores: Vec<(String, u32)>,
    #[serde(default = "default_true")]
    pub sfx_enabled: bool,
    #[serde(default = "default_true")]
    pub bgm_enabled: bool,
    #[serde(default = "default_true")]
    pub auto_aim: bool,
    #[serde(default = "default_pct")]
    pub drag_sens: u16,
    #[serde(default = "default_pct")]
    pub cam_follow: u16,
    #[serde(default = "default_pct")]
    pub shake_pct: u16,
    #[serde(default = "default_gun_vol")]
    pub gun_vol: u16,
    #[serde(default = "default_hit_vol")]
    pub hit_vol: u16,
    #[serde(default = "default_bgm_vol")]
    pub bgm_vol: u16,
    #[serde(default)]
    pub paused_run: Option<PausedRunSnapshot>,
}

impl Default for GatefrontSave {
    fn default() -> Self {
        Self {
            merits: 360,
            ammo_lv: 0,
            hp_lv: 0,
            fire_lv: 0,
            armor_lv: 0,
            airstrike_lv: 0,
            squad_lv: 0,
            score_lv: 0,
            unlocked_weapons: default_unlocked_weapons(),
            primary_weapon: GatefrontWeapon::FalconRifle,
            secondary_weapon: GatefrontWeapon::RiftShotgun,
            max_stage_unlocked: 1,
            selected_stage: 1,
            best_endless_score: 0,
            total_merits: 360,
            runs_played: 0,
            best_bosses: 0,
            best_dist: 0,
            best_time: 0,
            nick: String::new(),
            local_scores: Vec::new(),
            sfx_enabled: true,
            bgm_enabled: true,
            auto_aim: true,
            drag_sens: 100,
            cam_follow: 100,
            shake_pct: 100,
            gun_vol: 75,
            hit_vol: 85,
            bgm_vol: 30,
            paused_run: None,
        }
    }
}

impl GatefrontSave {
    pub fn level_of(&self, kind: UpgradeKind) -> u8 {
        match kind {
            UpgradeKind::Ammo => self.ammo_lv,
            UpgradeKind::Hp => self.hp_lv,
            UpgradeKind::Fire => self.fire_lv,
            UpgradeKind::Armor => self.armor_lv,
            UpgradeKind::Airstrike => self.airstrike_lv,
        }
    }

    pub fn set_level(&mut self, kind: UpgradeKind, lv: u8) {
        let clamped = lv.min(6);
        match kind {
            UpgradeKind::Ammo => self.ammo_lv = clamped,
            UpgradeKind::Hp => self.hp_lv = clamped,
            UpgradeKind::Fire => self.fire_lv = clamped,
            UpgradeKind::Armor => self.armor_lv = clamped,
            UpgradeKind::Airstrike => self.airstrike_lv = clamped,
        }
    }

    pub fn upgrade_cost(&self, kind: UpgradeKind) -> u32 {
        let lv = u32::from(self.level_of(kind));
        match kind {
            UpgradeKind::Ammo => 175 + lv * 165,
            UpgradeKind::Hp => 55 + lv * 55,
            UpgradeKind::Fire => 55 + lv * 55,
            UpgradeKind::Armor => 80 + lv * 90,
            UpgradeKind::Airstrike => 55 + lv * 55,
        }
    }

    pub fn can_upgrade(&self, kind: UpgradeKind) -> bool {
        self.level_of(kind) < 6 && self.merits >= self.upgrade_cost(kind)
    }

    pub fn try_upgrade(&mut self, kind: UpgradeKind) -> bool {
        if !self.can_upgrade(kind) {
            return false;
        }
        let cost = self.upgrade_cost(kind);
        let lv = self.level_of(kind);
        self.merits -= cost;
        self.set_level(kind, lv + 1);
        true
    }

    pub fn display_nick(&self) -> &str {
        if self.nick.trim().is_empty() {
            "蓝隼队长"
        } else {
            self.nick.trim()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateEffect {
    Multiply(u32),
    Add(i32),
    FireRateBoost,
    BulletAdd(usize),
    BulletDivide(usize),
    BulletMultiply(usize),
    DamageBoost(i32),
    MaxHpBoost(u32),
    ArmorAdd(u8),
    AirstrikeAdd(u32),
    WeaponChoice(GatefrontWeapon),
    AmmoChoice(GatefrontAmmo),
    SummonChoice(SummonKind),
}

#[derive(Clone, Debug)]
pub struct GatePanel {
    pub effect: GateEffect,
    pub hits: u32,
    pub flip_hits_needed: u32,
    pub converted: bool,
}

impl GatePanel {
    pub fn blue_multiply(factor: u32) -> Self {
        Self {
            effect: GateEffect::Multiply(factor),
            hits: 0,
            flip_hits_needed: 8,
            converted: true,
        }
    }

    pub fn blue_add(amount: i32) -> Self {
        Self {
            effect: GateEffect::Add(amount.abs()),
            hits: 4,
            flip_hits_needed: 8,
            converted: true,
        }
    }

    pub fn positive(effect: GateEffect) -> Self {
        Self {
            effect,
            hits: 4,
            flip_hits_needed: 8,
            converted: true,
        }
    }

    pub fn red_flippable(initial_penalty: i32, flip_hits_needed: u32) -> Self {
        Self {
            effect: GateEffect::Add(-initial_penalty.abs()),
            hits: 0,
            flip_hits_needed: flip_hits_needed.max(1),
            converted: false,
        }
    }

    pub fn red_dmg_flippable(penalty_pct: i32, flip_hits_needed: u32) -> Self {
        Self {
            effect: GateEffect::DamageBoost(-penalty_pct.abs()),
            hits: 0,
            flip_hits_needed: flip_hits_needed.max(1),
            converted: false,
        }
    }

    pub fn red_bullet_div(div: usize, flip_hits_needed: u32) -> Self {
        Self {
            effect: GateEffect::BulletDivide(div.max(2)),
            hits: 0,
            flip_hits_needed: flip_hits_needed.max(1),
            converted: false,
        }
    }

    pub fn weapon_choice(weapon: GatefrontWeapon) -> Self {
        Self {
            effect: GateEffect::WeaponChoice(weapon),
            hits: 8,
            flip_hits_needed: 8,
            converted: true,
        }
    }

    pub fn ammo_choice(ammo: GatefrontAmmo) -> Self {
        Self {
            effect: GateEffect::AmmoChoice(ammo),
            hits: 8,
            flip_hits_needed: 8,
            converted: true,
        }
    }

    pub fn summon_choice(kind: SummonKind) -> Self {
        Self {
            effect: GateEffect::SummonChoice(kind),
            hits: 8,
            flip_hits_needed: 8,
            converted: true,
        }
    }

    pub fn conversion_ratio(&self) -> f32 {
        (self.hits as f32 / self.flip_hits_needed.max(1) as f32).clamp(0.0, 1.0)
    }

    pub fn is_blue(&self) -> bool {
        match self.effect {
            GateEffect::Multiply(_)
            | GateEffect::FireRateBoost
            | GateEffect::BulletAdd(_)
            | GateEffect::BulletMultiply(_)
            | GateEffect::MaxHpBoost(_)
            | GateEffect::ArmorAdd(_)
            | GateEffect::AirstrikeAdd(_)
            | GateEffect::WeaponChoice(_)
            | GateEffect::AmmoChoice(_)
            | GateEffect::SummonChoice(_) => true,
            GateEffect::BulletDivide(_) => false,
            GateEffect::Add(v) | GateEffect::DamageBoost(v) => v >= 0,
        }
    }

    pub fn is_weapon_gate(&self) -> bool {
        matches!(self.effect, GateEffect::WeaponChoice(_))
    }

    pub fn is_ammo_gate(&self) -> bool {
        matches!(self.effect, GateEffect::AmmoChoice(_))
    }

    pub fn is_summon_gate(&self) -> bool {
        matches!(self.effect, GateEffect::SummonChoice(_))
    }

    pub fn register_hit(&mut self) -> bool {
        if self.is_blue() {
            self.hits = (self.hits + 1).min(self.flip_hits_needed);
            return false;
        }
        self.hits = (self.hits + 1).min(self.flip_hits_needed);
        if self.hits >= self.flip_hits_needed {
            self.converted = true;
            match self.effect {
                GateEffect::Add(v) => self.effect = GateEffect::Add(v.abs().max(4)),
                GateEffect::DamageBoost(_) => self.effect = GateEffect::DamageBoost(25),
                GateEffect::BulletDivide(d) => self.effect = GateEffect::BulletMultiply(d.max(2)),
                _ => {}
            }
            return true;
        }
        false
    }

    pub fn badge_label(&self) -> &'static str {
        match self.effect {
            GateEffect::Multiply(_) => "兵力翻倍",
            GateEffect::Add(v) if v < 0 => "射击翻转",
            GateEffect::Add(_) => "士兵",
            GateEffect::FireRateBoost => "射速",
            GateEffect::BulletAdd(_) => "子弹",
            GateEffect::BulletDivide(_) => "子弹 ÷2 射击逆转",
            GateEffect::BulletMultiply(_) => "子弹倍增",
            GateEffect::DamageBoost(v) if v < 0 => "射击翻转",
            GateEffect::DamageBoost(_) => "威力",
            GateEffect::MaxHpBoost(_) => "生命上限",
            GateEffect::ArmorAdd(_) => "护甲",
            GateEffect::AirstrikeAdd(_) => "火力充能",
            GateEffect::WeaponChoice(_) => "主枪 · 融合",
            GateEffect::AmmoChoice(_) => "弹种改装",
            GateEffect::SummonChoice(k) => k.tag(),
        }
    }

    pub fn badge_label_ctx(&self, gun_transformed: bool, active_weapon: GatefrontWeapon) -> &'static str {
        match self.effect {
            GateEffect::WeaponChoice(w) => {
                if !gun_transformed {
                    "定型 · 主枪"
                } else if w == active_weapon {
                    "强化 · 主枪"
                } else {
                    "融合 · 副炮"
                }
            }
            GateEffect::AmmoChoice(a) => a.short_tag(),
            _ => self.badge_label(),
        }
    }

    pub fn big_value_text(&self) -> String {
        match self.effect {
            GateEffect::Multiply(m) => format!("×{m}"),
            GateEffect::Add(v) => {
                if v >= 0 {
                    format!("+{v}")
                } else {
                    format!("{v}")
                }
            }
            GateEffect::FireRateBoost => "+20%".into(),
            GateEffect::BulletAdd(b) => format!("+{b}"),
            GateEffect::BulletDivide(d) => format!("÷{d}"),
            GateEffect::BulletMultiply(m) => format!("×{m}"),
            GateEffect::DamageBoost(v) => {
                if v >= 0 {
                    format!("+{v}%")
                } else {
                    format!("{v}%")
                }
            }
            GateEffect::MaxHpBoost(v) => format!("+{v}"),
            GateEffect::ArmorAdd(v) => format!("+{v}"),
            GateEffect::AirstrikeAdd(v) => format!("+{v}%"),
            GateEffect::WeaponChoice(w) => w.name().into(),
            GateEffect::AmmoChoice(a) => a.name().into(),
            GateEffect::SummonChoice(k) => k.name().into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct GatePair {
    pub z: f32,
    pub left: GatePanel,
    pub right: GatePanel,
    pub resolved: bool,
    pub is_floor: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Spider,
    HeavyMech,
    SupplyBox,
    Charger,
    Drone,
}

#[derive(Clone, Debug)]
pub struct EnemyOrb {
    pub x: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
}

#[derive(Clone, Debug)]
pub struct FighterJet {
    pub x: f32,
    pub z: f32,
}

#[derive(Clone, Debug)]
pub struct EnemyUnit {
    pub x: f32,
    pub z: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub speed: f32,
    pub kind: EnemyKind,
    pub flash_timer: f32,
    pub slow_timer: f32,
}

#[derive(Clone, Debug)]
pub struct HazardRing {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
    pub timer: f32,
    pub max_timer: f32,
    pub dodged_awarded: bool,
}

#[derive(Clone, Debug)]
pub struct Bullet {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub damage: f32,
    pub pierce: u8,
    pub is_arc: bool,
    pub homing: bool,
    pub track_cone: f32,
    pub track_rate: f32,
    pub slow: bool,
    pub explode_r: f32,
    pub split_on_hit: bool,
    pub style: BulletStyle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneryKind {
    ContainerShip,
    HarborCrane,
    SkyscraperCluster,
    BridgeArchGantry,
    RadarDome,
    FuelDepot,
    MechaDock,
    BuoyBeacon,
    PatrolGunship,
    CoastalIsland,
    CloudBank,
}

#[derive(Clone, Debug)]
pub struct SceneryProp {
    pub kind: SceneryKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub scale: f32,
    pub yaw: f32,
    pub seed: u8,
}

#[derive(Clone, Debug)]
pub struct BossCore {
    pub angle: f32,
    pub x: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub flash: f32,
}

#[derive(Clone, Debug)]
pub struct ExplosionFx {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub age: f32,
    pub duration: f32,
    pub max_radius: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossLaserPhase {
    Idle,
    Telegraph(u32),
    Firing,
}

#[derive(Clone, Debug)]
pub struct BossState {
    pub name: &'static str,
    pub variant: u8,
    pub laser_lane: i8,
    pub hp: f32,
    pub max_hp: f32,
    pub left_turret_hp: f32,
    pub left_turret_max: f32,
    pub right_turret_hp: f32,
    pub right_turret_max: f32,
    pub laser_phase: BossLaserPhase,
    pub laser_timer: f32,
    pub attack_cooldown: f32,
    pub mortar_timer: f32,
    pub escort_timer: f32,
    pub hit_flash: f32,
    pub left_flash: f32,
    pub right_flash: f32,
    pub core_pulse: f32,
    pub shield_cores: Vec<BossCore>,
    pub shield_broken: bool,
}

impl BossState {
    pub fn variant_name(variant: u8) -> &'static str {
        match variant % 3 {
            0 => "重甲堡垒",
            1 => "蓝港炮台主舰 · 铁壁号",
            _ => "火穹机甲皇 · 断浪号",
        }
    }

    pub fn for_tier(tier: u32) -> Self {
        let t = tier.max(1);
        let variant = ((t - 1) % 3) as u8;
        let max_hp = (6850.0 * 1.48_f32.powi((t - 1) as i32)).round();
        let turret_max = (max_hp * 0.22).round();
        let core_cnt = if t >= 2 { 3usize } else { 2usize };
        let core_hp = (max_hp * if core_cnt == 2 { 0.194 } else { 0.15 }).round();
        let shield_cores = (0..core_cnt)
            .map(|i| {
                let angle = i as f32 * (std::f32::consts::TAU / core_cnt as f32);
                BossCore {
                    angle,
                    x: angle.sin() * 3.1,
                    hp: core_hp,
                    max_hp: core_hp,
                    flash: 0.0,
                }
            })
            .collect();
        Self {
            name: Self::variant_name(variant),
            variant,
            laser_lane: 0,
            hp: max_hp,
            max_hp,
            left_turret_hp: turret_max,
            left_turret_max: turret_max,
            right_turret_hp: turret_max,
            right_turret_max: turret_max,
            laser_phase: BossLaserPhase::Telegraph(0),
            laser_timer: 2.1,
            attack_cooldown: 4.5,
            mortar_timer: if variant >= 1 { 2.6 } else { 99.0 },
            escort_timer: 5.5,
            hit_flash: 0.0,
            left_flash: 0.0,
            right_flash: 0.0,
            core_pulse: 0.0,
            shield_cores,
            shield_broken: false,
        }
    }

    pub fn for_stage(stage: usize, endless_wave: u32) -> Self {
        Self::for_tier(stage.max(1) as u32 + endless_wave)
    }

    pub fn hp_ratio(&self) -> f32 {
        (self.hp / self.max_hp.max(1.0)).clamp(0.0, 1.0)
    }

    pub fn hp_percent(&self) -> u32 {
        (self.hp_ratio() * 100.0).ceil() as u32
    }

    pub fn turret_broken_bonus(&self) -> f32 {
        let mut mult = 1.0;
        if self.left_turret_hp <= 0.0 {
            mult += 0.25;
        }
        if self.right_turret_hp <= 0.0 {
            mult += 0.25;
        }
        mult
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardRarity {
    Rare,
    Epic,
    Legendary,
}

impl CardRarity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Rare => "稀有",
            Self::Epic => "史诗",
            Self::Legendary => "传说",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GatefrontCard {
    SplitSpread,
    ChainArc,
    WingmanPair,
    PiercingRay,
    OverclockCore,
    HeavyArmor,
    OrbitalPayload,
    CrimsonOverdrive,
    WepShotgun,
    WepArc,
    WepVulcan,
    EmergencyRepair,
    StarRailgun,
    BlastAmmo,
    MagnetPull,
    ShieldBurst,
    LethalCrit,
    RapidReload,
}

impl GatefrontCard {
    pub const ALL: [Self; 18] = [
        Self::SplitSpread,
        Self::ChainArc,
        Self::WingmanPair,
        Self::PiercingRay,
        Self::OverclockCore,
        Self::HeavyArmor,
        Self::OrbitalPayload,
        Self::CrimsonOverdrive,
        Self::WepShotgun,
        Self::WepArc,
        Self::WepVulcan,
        Self::EmergencyRepair,
        Self::StarRailgun,
        Self::BlastAmmo,
        Self::MagnetPull,
        Self::ShieldBurst,
        Self::LethalCrit,
        Self::RapidReload,
    ];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&c| c == self).unwrap_or(0)
    }

    pub fn rarity(self) -> CardRarity {
        match self {
            Self::ChainArc | Self::CrimsonOverdrive | Self::WepArc | Self::StarRailgun => {
                CardRarity::Legendary
            }
            Self::WingmanPair
            | Self::OverclockCore
            | Self::OrbitalPayload
            | Self::WepVulcan
            | Self::BlastAmmo
            | Self::ShieldBurst => CardRarity::Epic,
            _ => CardRarity::Rare,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::SplitSpread => "分裂散弹",
            Self::ChainArc => "连锁电弧",
            Self::WingmanPair => "浮游僚机 ×2",
            Self::PiercingRay => "贯穿弹匣",
            Self::OverclockCore => "超频核心",
            Self::HeavyArmor => "重装护盾",
            Self::OrbitalPayload => "空袭扩编",
            Self::CrimsonOverdrive => "红羽暴走",
            Self::WepShotgun => "裂空霰弹枪",
            Self::WepArc => "电弧射线炮",
            Self::WepVulcan => "重型火神炮",
            Self::EmergencyRepair => "紧急维修",
            Self::StarRailgun => "星环轨道炮",
            Self::BlastAmmo => "爆破弹头",
            Self::MagnetPull => "磁能吸附",
            Self::ShieldBurst => "护盾反击",
            Self::LethalCrit => "致命暴击",
            Self::RapidReload => "极速换弹",
        }
    }

    pub fn stats(self) -> [&'static str; 3] {
        match self {
            Self::SplitSpread => ["弹道 +2", "威力 +12%", "快速翻门"],
            Self::ChainArc => ["弹射 ×4", "暴击 +20%", "肩炮破甲"],
            Self::WingmanPair => ["僚机 +2", "自动集火", "护甲 +1"],
            Self::PiercingRay => ["穿透 +2", "射程 +4m", "破盾"],
            Self::OverclockCore => ["射速 +30%", "超频 +3秒", "弹速提升"],
            Self::HeavyArmor => ["护甲 +2", "生命 +30", "回满血"],
            Self::OrbitalPayload => ["充能 +45%", "伤害 +35%", "立即 +50%"],
            Self::CrimsonOverdrive => ["威力 +45%", "射速 +20%", "小队 +4"],
            Self::WepShotgun => ["新武器", "弹道 +2", "扇形爆发"],
            Self::WepArc => ["新武器", "电弧 ×3", "贯穿 +1"],
            Self::WepVulcan => ["新武器", "旋转三管", "贯穿 +1"],
            Self::EmergencyRepair => ["生命全满", "上限 +25", "护甲 +1"],
            Self::StarRailgun => ["威力 +55%", "穿透 +4", "射程 +6m"],
            Self::BlastAmmo => ["范围爆炸", "溅射 55%", "冲击环"],
            Self::MagnetPull => ["宽幅过门", "积分 +30%", "射程 +2m"],
            Self::ShieldBurst => ["破盾爆破", "护甲 +1", "清场脉冲"],
            Self::LethalCrit => ["暴击 +25%", "爆伤 1.8×", "金光特效"],
            Self::RapidReload => ["射速 +24%", "弹速 +20%", "充能 +15%"],
        }
    }

    pub fn desc_line1(self) -> &'static str {
        match self {
            Self::SplitSpread => "主武器每次射击额外分裂两道光束，",
            Self::ChainArc => "命中目标后自动跳跃 4 次高压电弧，",
            Self::WingmanPair => "增派两架球形盾机环绕小队作战，",
            Self::PiercingRay => "高能合金弹体可直线贯穿多名敌人，",
            Self::OverclockCore => "优化枪管散热回路，射速提升 30%，",
            Self::HeavyArmor => "立即加装两层复合护盾并提高生命，",
            Self::OrbitalPayload => "缩短火力支援冷却并增强航弹当量，",
            Self::CrimsonOverdrive => "队长与小队全员过载推进爆发火力，",
            Self::WepShotgun => "换装宽幅扇形霰弹枪横扫中近距离，",
            Self::WepArc => "换装高压电弧射线炮自动弹射群敌，",
            Self::WepVulcan => "换装旋转火神机炮持续倾泻弹幕，",
            Self::EmergencyRepair => "呼叫战场工程机紧急修复队长装甲，",
            Self::StarRailgun => "加装超导轨道加速段形成穿甲光束，",
            Self::BlastAmmo => "每次命中引爆微型高爆破片与冲击，",
            Self::MagnetPull => "扩宽正向能源门磁吸范围并提积分，",
            Self::ShieldBurst => "护甲碎裂时释放高压脉冲冲击清场，",
            Self::LethalCrit => "火控核心自动锁定装甲弱点缝隙，",
            Self::RapidReload => "双轨供弹系统全面提速 24%，",
        }
    }

    pub fn desc_line2(self) -> &'static str {
        match self {
            Self::SplitSpread => "高速翻转红门并压制两侧敌潮。",
            Self::ChainArc => "对重装机械兽与首领弱点伤害爆炸。",
            Self::WingmanPair => "自动激光补射并额外提供护甲保护。",
            Self::PiercingRay => "大幅提升直线清线与破盾效率。",
            Self::OverclockCore => "并延长每次超频持续时间 3 秒。",
            Self::HeavyArmor => "大幅提升高难首领战生存容错。",
            Self::OrbitalPayload => "并立即为战机编队补充 50% 能量。",
            Self::CrimsonOverdrive => "快速融化铁轨首领双肩重炮。",
            Self::WepShotgun => "翻转双侧红门速度极快。",
            Self::WepArc => "射程远且同时打击首领与护卫群。",
            Self::WepVulcan => "超频期间金属弹幕火力强大。",
            Self::EmergencyRepair => "回满生命并额外补充一层护甲。",
            Self::StarRailgun => "直线清穿敌阵与重盾步行机。",
            Self::BlastAmmo => "对密集机虫群造成连锁范围杀伤。",
            Self::MagnetPull => "提高每次击破与过门战功积分。",
            Self::ShieldBurst => "击破近身敌群缓解防线压力。",
            Self::LethalCrit => "触发金色暴击造成 1.8 倍伤害。",
            Self::RapidReload => "弹体更快命中远端目标与红门。",
        }
    }

    pub fn short_desc(self) -> String {
        format!("{}{}", self.desc_line1(), self.desc_line2())
    }
}

pub struct GatefrontGame {
    pub screen: GatefrontScreen,
    pub modal: GatefrontModal,
    pub play_mode: GatefrontPlayMode,
    pub save: GatefrontSave,
    pub paused: bool,
    pub preview_frozen: bool,
    pub pause_details_open: bool,

    // Battle runtime state
    pub squad_x: f32,
    pub target_x: f32,
    pub squad_vx: f32,
    pub squad_count: u32,
    pub hp: f32,
    pub max_hp: f32,
    pub armor_pips: u8,
    pub wingman_drones: u8,
    pub sector: u32,

    pub dist_traveled: f32,
    pub next_gate_dist: f32,
    pub next_wave_z: f32,
    pub next_boss_dist: f32,
    pub left_breach: u8,
    pub right_breach: u8,
    pub combo: u32,
    pub combo_timer: f32,
    pub kills: u32,
    pub oc_kills: u32,
    pub bosses_defeated: u32,
    pub score: u32,
    pub pending_merits: u32,
    pub spent_reroll: u32,
    pub last_merits_earned: u32,
    pub run_time: f32,
    pub scroll_offset: f32,

    pub fire_cooldown: f32,
    pub overdrive_timer: f32,
    pub airstrike_charge: f32,
    pub airstrike_banner_timer: f32,
    pub airstrike_banner_text: String,
    pub hint_text: String,
    pub hint_timer: f32,
    pub screen_shake: f32,
    pub muzzle_flash: f32,
    pub recoil_kick: f32,
    pub hurt_flash: f32,
    pub dodge_flash: f32,
    pub slow_mo_timer: f32,
    pub crit_chance: f32,
    pub pending_sfx: Vec<GatefrontSfx>,

    // Active roguelite bonuses & weapon
    pub active_weapon: GatefrontWeapon,
    pub gates_passed: u32,
    pub gates_spawned: u32,
    pub gun_transformed: bool,
    pub gun_level: u8,
    pub fused_modules: Vec<FusedModule>,
    pub ammo_kind: Option<(GatefrontAmmo, u8)>,
    pub active_synergies: Vec<GatefrontSynergy>,
    pub army_rank: u8,
    pub army_xp: u8,
    pub volley_counter: u32,
    pub sig_volley_count: u32,
    pub soldier_fire_cd: f32,
    pub summons: Vec<BattlefieldSummon>,
    pub barriers: Vec<RoadBarrier>,
    barrier_timer: f32,
    battle_hazard_timer: f32,
    pub bonus_pellets: usize,
    pub bonus_fire_rate: f32,
    pub bonus_damage_mult: f32,
    pub bonus_pierce: u8,
    pub chain_bounces: u8,
    pub range_bonus: f32,
    pub aoe_radius: f32,
    pub magnet_bonus: f32,
    pub shield_burst: bool,
    pub bullet_speed_mult: f32,
    pub oc_bonus: f32,
    pub bonus_airstrike_mult: f32,
    pub bonus_airstrike_charge_mult: f32,
    pub owned_cards: Vec<GatefrontCard>,
    pub card_levels: [u8; 18],

    pub gates: Vec<GatePair>,
    pub enemies: Vec<EnemyUnit>,
    pub enemy_orbs: Vec<EnemyOrb>,
    pub jets: Vec<FighterJet>,
    pub hazards: Vec<HazardRing>,
    pub bullets: Vec<Bullet>,
    pub scenery: Vec<SceneryProp>,
    pub next_scenery_dist: f32,
    scenery_cursor: u32,
    pub explosions: Vec<ExplosionFx>,
    pub sparks: Vec<SparkParticle>,
    pub shockwaves: Vec<ShockwaveFx>,
    pub arcs: Vec<LightningArc>,
    pub popups: Vec<FloatingPopup>,
    pub boss: Option<BossState>,

    pub card_choices: [GatefrontCard; 3],
    pub free_refresh_left: u8,
    pub card_return_screen: GatefrontScreen,
    pub rng_state: u64,

    drone_orb_timer: f32,
    drone_laser_timer: f32,
    gate_toggle: u32,
    save_dirty: bool,
    ui_rebuild: bool,
}

impl GatefrontGame {
    pub fn new(save: GatefrontSave) -> Self {
        Self {
            screen: GatefrontScreen::Hangar,
            modal: GatefrontModal::None,
            play_mode: GatefrontPlayMode::Endless,
            save,
            paused: false,
            preview_frozen: false,
            pause_details_open: false,
            squad_x: 0.0,
            target_x: 0.0,
            squad_vx: 0.0,
            squad_count: 1,
            hp: 100.0,
            max_hp: 100.0,
            armor_pips: 0,
            wingman_drones: 0,
            sector: 1,
            dist_traveled: 0.0,
            next_gate_dist: 22.0,
            next_wave_z: -18.0,
            next_boss_dist: 170.0,
            left_breach: 0,
            right_breach: 0,
            combo: 0,
            combo_timer: 0.0,
            kills: 0,
            oc_kills: 0,
            bosses_defeated: 0,
            score: 0,
            pending_merits: 0,
            spent_reroll: 0,
            last_merits_earned: 0,
            run_time: 0.0,
            scroll_offset: 0.0,
            fire_cooldown: 0.0,
            overdrive_timer: 0.0,
            airstrike_charge: 15.0,
            airstrike_banner_timer: 0.0,
            airstrike_banner_text: String::new(),
            hint_text: "每击破 30 个敌人，超频并获得 1 积分".into(),
            hint_timer: 0.0,
            screen_shake: 0.0,
            muzzle_flash: 0.0,
            recoil_kick: 0.0,
            hurt_flash: 0.0,
            dodge_flash: 0.0,
            slow_mo_timer: 0.0,
            crit_chance: 0.05,
            pending_sfx: Vec::new(),
            active_weapon: GatefrontWeapon::FalconRifle,
            gates_passed: 0,
            gates_spawned: 0,
            gun_transformed: false,
            gun_level: 1,
            fused_modules: Vec::new(),
            ammo_kind: None,
            active_synergies: Vec::new(),
            army_rank: 0,
            army_xp: 0,
            volley_counter: 0,
            sig_volley_count: 0,
            soldier_fire_cd: 0.55,
            summons: Vec::new(),
            barriers: Vec::new(),
            barrier_timer: 8.5,
            battle_hazard_timer: 11.5,
            bonus_pellets: 0,
            bonus_fire_rate: 0.0,
            bonus_damage_mult: 1.0,
            bonus_pierce: 0,
            chain_bounces: 0,
            range_bonus: 0.0,
            aoe_radius: 0.0,
            magnet_bonus: 0.0,
            shield_burst: false,
            bullet_speed_mult: 1.0,
            oc_bonus: 0.0,
            bonus_airstrike_mult: 1.0,
            bonus_airstrike_charge_mult: 1.0,
            owned_cards: Vec::new(),
            card_levels: [0; 18],
            gates: Vec::new(),
            enemies: Vec::new(),
            enemy_orbs: Vec::new(),
            jets: Vec::new(),
            hazards: Vec::new(),
            bullets: Vec::new(),
            scenery: Vec::new(),
            next_scenery_dist: 14.0,
            scenery_cursor: 0,
            explosions: Vec::new(),
            sparks: Vec::new(),
            shockwaves: Vec::new(),
            arcs: Vec::new(),
            popups: Vec::new(),
            boss: None,
            card_choices: [
                GatefrontCard::SplitSpread,
                GatefrontCard::ChainArc,
                GatefrontCard::WingmanPair,
            ],
            free_refresh_left: 1,
            card_return_screen: GatefrontScreen::Battle,
            rng_state: 0x9E37_79B9_7F4A_7C15,
            drone_orb_timer: 2.4,
            drone_laser_timer: 0.85,
            gate_toggle: 0,
            save_dirty: false,
            ui_rebuild: false,
        }
    }

    pub fn current_bullets(&self) -> usize {
        (1 + self.bonus_pellets).min(6)
    }

    pub fn gun_visual_tier(&self) -> u8 {
        match self.gun_level {
            0..=1 => 0,
            2 => 1,
            3..=4 => 2,
            5..=7 => 3,
            8..=11 => 4,
            _ => 5,
        }
    }

    pub fn squad_rank_name(&self) -> &'static str {
        const NAMES: [&str; 9] = ["新兵", "斥候", "先卫", "雷卫", "破阵", "火卫", "霜骑", "星卫", "天穹"];
        NAMES[self.army_rank.min(8) as usize]
    }

    pub fn add_soldiers(&mut self, add: u32) {
        let cap = 25u32; // 1 Captain + 24 soldiers
        let room = cap.saturating_sub(self.squad_count);
        let gain = add.min(room);
        self.squad_count += gain;
        let overflow = add.saturating_sub(gain);
        if overflow > 0 {
            let mut xp = u32::from(self.army_xp) + overflow;
            while xp >= 12 && self.army_rank < 8 {
                xp -= 12;
                self.army_rank += 1;
                self.push_popup(
                    format!("军团升阶 {} {}阶!", self.squad_rank_name(), self.army_rank),
                    self.squad_x,
                    2.85,
                    SQUAD_Z - 1.0,
                    PopupTone::Gold,
                    true,
                );
            }
            self.army_xp = xp.min(255) as u8;
        }
    }

    pub fn has_synergy(&self, s: GatefrontSynergy) -> bool {
        self.active_synergies.contains(&s)
    }

    fn has_weapon_anywhere(&self, w: GatefrontWeapon) -> bool {
        self.active_weapon == w || self.fused_modules.iter().any(|m| m.weapon == w)
    }

    fn has_ammo(&self, a: GatefrontAmmo) -> bool {
        matches!(self.ammo_kind, Some((cur, _)) if cur == a)
    }

    pub fn recompute_synergies(&mut self) {
        let checks = [
            (
                GatefrontSynergy::HiveBarrage,
                self.has_weapon_anywhere(GatefrontWeapon::ThunderCannon)
                    && self.has_weapon_anywhere(GatefrontWeapon::RiftShotgun),
            ),
            (
                GatefrontSynergy::FrostfireShatter,
                (self.has_weapon_anywhere(GatefrontWeapon::GlacierBeam) || self.has_ammo(GatefrontAmmo::Ice))
                    && (self.has_weapon_anywhere(GatefrontWeapon::NovaCannon) || self.has_ammo(GatefrontAmmo::Fire)),
            ),
            (
                GatefrontSynergy::PrismShear,
                self.has_weapon_anywhere(GatefrontWeapon::Railgun)
                    && self.has_weapon_anywhere(GatefrontWeapon::PrismTwin),
            ),
            (
                GatefrontSynergy::ClusterStar,
                (self.has_weapon_anywhere(GatefrontWeapon::NovaCannon) || self.has_ammo(GatefrontAmmo::Fire))
                    && self.has_ammo(GatefrontAmmo::Split),
            ),
            (
                GatefrontSynergy::StormFrost,
                (self.has_weapon_anywhere(GatefrontWeapon::StarRingLaser) || self.has_ammo(GatefrontAmmo::Spark))
                    && (self.has_weapon_anywhere(GatefrontWeapon::GlacierBeam) || self.has_ammo(GatefrontAmmo::Ice)),
            ),
            (
                GatefrontSynergy::OrbitalSeeker,
                (self.has_weapon_anywhere(GatefrontWeapon::SeekerPulse) || self.has_weapon_anywhere(GatefrontWeapon::Railgun))
                    && self.has_ammo(GatefrontAmmo::Through),
            ),
            (
                GatefrontSynergy::OverloadGatling,
                self.has_weapon_anywhere(GatefrontWeapon::ThunderCannon) && self.has_ammo(GatefrontAmmo::Core),
            ),
            (
                GatefrontSynergy::FalconTwinStorm,
                self.active_weapon == GatefrontWeapon::FalconRifle
                    && (!self.fused_modules.is_empty() || self.has_ammo(GatefrontAmmo::Split)),
            ),
        ];
        let mut newly_unlocked = Vec::new();
        for (syn, on) in checks {
            if on && !self.active_synergies.contains(&syn) {
                self.active_synergies.push(syn);
                newly_unlocked.push(syn);
            }
        }
        for syn in newly_unlocked {
            self.push_popup(
                format!("共鸣激活 · {}!", syn.name()),
                self.squad_x,
                3.1,
                SQUAD_Z - 1.2,
                PopupTone::Gold,
                true,
            );
            self.spawn_shockwave(self.squad_x, 0.2, SQUAD_Z, 3.2, ShockwaveTone::Gold, 0.45);
            self.set_hint(format!("组合共鸣达成「{}」· {}", syn.name(), syn.short_desc()), 3.4);
            self.push_sfx(GatefrontSfx::Card);
        }
    }

    pub fn spawn_summon(&mut self, kind: SummonKind) {
        let max_life = match kind {
            SummonKind::MechBeast => 24.0,
            SummonKind::Gunship => 26.0,
        };
        if self.summons.len() >= 3 {
            if let Some(s) = self.summons.iter_mut().find(|s| s.kind == kind) {
                s.life = max_life;
                self.push_popup(format!("{} 延长!", kind.name()), self.squad_x, 2.7, SQUAD_Z - 0.8, PopupTone::Cyan, true);
                return;
            }
            self.summons.remove(0);
        }
        let side = if self.summons.len() % 2 == 0 { -1.2_f32 } else { 1.2_f32 };
        let z = match kind {
            SummonKind::MechBeast => SQUAD_Z - 2.6,
            SummonKind::Gunship => SQUAD_Z - 1.8,
        };
        self.summons.push(BattlefieldSummon {
            kind,
            x: (self.squad_x + side).clamp(-SQUAD_MAX_X, SQUAD_MAX_X),
            z,
            vx: side * 2.2,
            fire_cd: 0.35,
            lunge_cd: 0.4,
            life: max_life,
            max_life,
        });
        self.push_popup(format!("战援部署 · {}!", kind.name()), self.squad_x, 2.8, SQUAD_Z - 0.8, PopupTone::Cyan, true);
        self.set_hint(format!("{}已加入战斗 · {}!", kind.name(), kind.tag()), 2.8);
        self.push_sfx(GatefrontSfx::Flip);
    }

    fn trigger_signature_skill(&mut self) {
        let tier = self.gun_visual_tier();
        let w = self.active_weapon;
        let base_dmg = w.base_damage() * self.bonus_damage_mult * (1.0 + 0.14 * f32::from(self.gun_level.saturating_sub(1)));
        match w {
            GatefrontWeapon::FalconRifle | GatefrontWeapon::ThunderCannon => {
                for i in 0..5usize {
                    let vx = (i as f32 - 2.0) * 2.4;
                    self.bullets.push(Bullet {
                        x: self.squad_x + (i as f32 - 2.0) * 0.25,
                        y: 1.15,
                        z: SQUAD_Z - 1.0,
                        vx,
                        vz: -40.0,
                        damage: base_dmg * 1.6,
                        pierce: 4,
                        is_arc: true,
                        homing: false,
                        track_cone: 4.5,
                        track_rate: 12.0,
                        slow: false,
                        explode_r: 0.0,
                        split_on_hit: false,
                        style: BulletStyle::Arc,
                    });
                }
                self.push_popup("招牌齐射!", self.squad_x, 2.8, SQUAD_Z - 0.8, PopupTone::Gold, true);
            }
            GatefrontWeapon::RiftShotgun => {
                for i in 0..7usize {
                    let vx = (i as f32 - 3.0) * 2.2;
                    self.bullets.push(Bullet {
                        x: self.squad_x + (i as f32 - 3.0) * 0.22,
                        y: 1.08,
                        z: SQUAD_Z - 1.0,
                        vx,
                        vz: -34.0,
                        damage: base_dmg * 1.4,
                        pierce: 3,
                        is_arc: false,
                        homing: false,
                        track_cone: 3.6,
                        track_rate: 11.5,
                        slow: false,
                        explode_r: 0.0,
                        split_on_hit: false,
                        style: BulletStyle::Shotgun,
                    });
                }
                self.spawn_shockwave(self.squad_x, 0.2, SQUAD_Z - 1.2, 3.0, ShockwaveTone::Cyan, 0.35);
            }
            GatefrontWeapon::Railgun | GatefrontWeapon::PrismTwin => {
                for off in [-0.65_f32, 0.65] {
                    self.bullets.push(Bullet {
                        x: self.squad_x + off,
                        y: 1.15,
                        z: SQUAD_Z - 1.1,
                        vx: 0.0,
                        vz: -54.0,
                        damage: base_dmg * 2.2,
                        pierce: 10,
                        is_arc: false,
                        homing: false,
                        track_cone: 4.5,
                        track_rate: 12.0,
                        slow: false,
                        explode_r: 0.0,
                        split_on_hit: false,
                        style: BulletStyle::Rail,
                    });
                }
                self.spawn_shockwave(self.squad_x, 0.2, SQUAD_Z - 1.2, 2.8, ShockwaveTone::Cyan, 0.35);
            }
            GatefrontWeapon::StarRingLaser => {
                let mut strikes: Vec<(usize, f32, f32)> = self
                    .enemies
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| e.hp > 0.0 && e.z < SQUAD_Z)
                    .map(|(i, e)| (i, e.x, e.z))
                    .take(4)
                    .collect();
                strikes.sort_by(|a, b| b.2.total_cmp(&a.2));
                let mut killed = Vec::new();
                for (idx, tx, tz) in strikes {
                    self.enemies[idx].hp -= base_dmg * 2.0;
                    self.enemies[idx].flash_timer = 0.14;
                    self.arcs.push(LightningArc { x1: self.squad_x, z1: SQUAD_Z - 0.8, x2: tx, z2: tz, life: 0.22 });
                    if self.enemies[idx].hp <= 0.0 {
                        let e = &self.enemies[idx];
                        killed.push((e.kind == EnemyKind::SupplyBox, e.kind == EnemyKind::HeavyMech, e.kind == EnemyKind::Drone, e.x, e.z));
                    }
                }
                self.enemies.retain(|e| e.hp > 0.0);
                for (s, h, d, ex, ez) in killed {
                    self.record_kill(s, h, d, ex, ez);
                }
                if self.screen == GatefrontScreen::Boss {
                    self.damage_boss(base_dmg * 2.0, false);
                    self.arcs.push(LightningArc { x1: self.squad_x, z1: SQUAD_Z - 0.8, x2: 0.0, z2: BOSS_Z + 1.5, life: 0.22 });
                }
            }
            GatefrontWeapon::NovaCannon => {
                self.bullets.push(Bullet {
                    x: self.squad_x,
                    y: 1.28,
                    z: SQUAD_Z - 1.1,
                    vx: 0.0,
                    vz: -26.0,
                    damage: base_dmg * 2.6,
                    pierce: 1,
                    is_arc: false,
                    homing: false,
                    track_cone: 4.5,
                    track_rate: 12.0,
                    slow: false,
                    explode_r: 4.2,
                    split_on_hit: false,
                    style: BulletStyle::Nova,
                });
                self.spawn_shockwave(self.squad_x, 0.2, SQUAD_Z - 1.0, 2.8, ShockwaveTone::Orange, 0.35);
            }
            GatefrontWeapon::SeekerPulse => {
                for i in 0..6usize {
                    let vx = (i as f32 - 2.5) * 2.8;
                    self.bullets.push(Bullet {
                        x: self.squad_x + (i as f32 - 2.5) * 0.22,
                        y: 1.15,
                        z: SQUAD_Z - 1.0,
                        vx,
                        vz: -30.0,
                        damage: base_dmg * 1.45,
                        pierce: 2,
                        is_arc: false,
                        homing: true,
                        track_cone: 12.0,
                        track_rate: 18.0,
                        slow: false,
                        explode_r: 0.0,
                        split_on_hit: false,
                        style: BulletStyle::Seeker,
                    });
                }
            }
            GatefrontWeapon::GlacierBeam => {
                for off in [-1.2_f32, 0.0, 1.2] {
                    self.bullets.push(Bullet {
                        x: self.squad_x + off,
                        y: 1.12,
                        z: SQUAD_Z - 1.0,
                        vx: 0.0,
                        vz: -46.0,
                        damage: base_dmg * 1.65,
                        pierce: 8,
                        is_arc: false,
                        homing: false,
                        track_cone: 3.6,
                        track_rate: 11.5,
                        slow: true,
                        explode_r: 0.0,
                        split_on_hit: false,
                        style: BulletStyle::Glacier,
                    });
                }
            }
        }
        // Tier 4–5 guns also drop an Orbital Meteor Strike!
        if tier >= 4 {
            if self.screen == GatefrontScreen::Boss {
                self.damage_boss(base_dmg * 2.2, true);
                self.explosions.push(ExplosionFx { x: 0.0, y: 2.8, z: BOSS_Z + 1.4, age: 0.0, duration: 0.7, max_radius: 3.4 });
                self.spawn_shockwave(0.0, 0.3, BOSS_Z + 1.4, 4.0, ShockwaveTone::Gold, 0.45);
                self.push_popup("流星轰炸!", 0.0, 4.2, BOSS_Z + 1.4, PopupTone::Gold, true);
            } else if let Some(t) = self.enemies.iter().filter(|e| e.hp > 0.0).max_by(|a, b| a.z.total_cmp(&b.z)) {
                let (mx, mz) = (t.x, t.z);
                let mut killed = Vec::new();
                for e in &mut self.enemies {
                    if (e.x - mx).hypot(e.z - mz) <= 3.8 {
                        e.hp -= base_dmg * 2.2;
                        e.flash_timer = 0.14;
                        if e.hp <= 0.0 {
                            killed.push((e.kind == EnemyKind::SupplyBox, e.kind == EnemyKind::HeavyMech, e.kind == EnemyKind::Drone, e.x, e.z));
                        }
                    }
                }
                self.enemies.retain(|e| e.hp > 0.0);
                for (s, h, d, ex, ez) in killed {
                    self.record_kill(s, h, d, ex, ez);
                }
                self.explosions.push(ExplosionFx { x: mx, y: 0.9, z: mz, age: 0.0, duration: 0.6, max_radius: 2.8 });
                self.spawn_shockwave(mx, 0.2, mz, 3.8, ShockwaveTone::Gold, 0.42);
                self.push_popup("流星轰炸!", mx, 2.5, mz, PopupTone::Gold, true);
            }
        }
    }

    fn tick_summons(&mut self, dt: f32) {
        let mut new_bullets = Vec::new();
        let mut killed = Vec::new();
        let mut new_explosions = Vec::new();
        let mut new_waves = Vec::new();
        let mut boss_dmg = 0.0_f32;
        let dmg_mul = self.bonus_damage_mult;
        let is_boss = self.screen == GatefrontScreen::Boss;

        for s in &mut self.summons {
            s.life -= dt;
            match s.kind {
                SummonKind::MechBeast => {
                    s.lunge_cd = (s.lunge_cd - dt).max(0.0);
                    let target = if is_boss {
                        self.boss.as_ref().map(|b| {
                            if !b.shield_broken {
                                b.shield_cores
                                    .iter()
                                    .filter(|c| c.hp > 0.0)
                                    .min_by(|a, c| (a.x - s.x).abs().total_cmp(&(c.x - s.x).abs()))
                                    .map(|c| (c.x, BOSS_Z + 2.5))
                                    .unwrap_or((0.0, BOSS_Z + 2.5))
                            } else {
                                (0.0, BOSS_Z + 2.5)
                            }
                        })
                    } else {
                        self.enemies
                            .iter()
                            .filter(|e| e.hp > 0.0 && e.z > -24.0 && e.z < SQUAD_Z)
                            .max_by(|a, b| a.z.total_cmp(&b.z))
                            .map(|e| (e.x, e.z))
                    };
                    let (tx, tz) = target.unwrap_or((self.squad_x + 1.2, SQUAD_Z - 3.6));
                    s.x += (tx - s.x) * (dt * 6.0).min(1.0);
                    s.z += (tz - s.z) * (dt * 5.2).min(1.0);
                    s.x = s.x.clamp(-SQUAD_MAX_X, SQUAD_MAX_X);
                    s.z = s.z.clamp(BOSS_Z + 2.0, SQUAD_Z - 1.2);
                    if s.lunge_cd <= 0.0 {
                        if is_boss && (s.z - (BOSS_Z + 2.5)).abs() < 2.2 {
                            s.lunge_cd = 0.65;
                            boss_dmg += 48.0 * dmg_mul;
                            new_waves.push((s.x, 0.25, s.z, 2.2, ShockwaveTone::Cyan, 0.3));
                            new_explosions.push(ExplosionFx { x: s.x, y: 1.4, z: s.z, age: 0.0, duration: 0.35, max_radius: 1.4 });
                        } else if !is_boss {
                            let mut hit_any = false;
                            for e in &mut self.enemies {
                                if e.hp > 0.0 && (e.x - s.x).hypot(e.z - s.z) < 2.2 {
                                    e.hp -= 48.0 * dmg_mul;
                                    e.flash_timer = 0.12;
                                    hit_any = true;
                                    if e.hp <= 0.0 {
                                        killed.push((e.kind == EnemyKind::SupplyBox, e.kind == EnemyKind::HeavyMech, e.kind == EnemyKind::Drone, e.x, e.z));
                                    }
                                }
                            }
                            if hit_any {
                                s.lunge_cd = 0.65;
                                new_waves.push((s.x, 0.2, s.z, 2.2, ShockwaveTone::Cyan, 0.28));
                                new_explosions.push(ExplosionFx { x: s.x, y: 0.85, z: s.z, age: 0.0, duration: 0.32, max_radius: 1.3 });
                            }
                        }
                    }
                }
                SummonKind::Gunship => {
                    s.x += s.vx * dt;
                    if s.x > 3.2 {
                        s.x = 3.2;
                        s.vx = -s.vx.abs().max(2.6);
                    } else if s.x < -3.2 {
                        s.x = -3.2;
                        s.vx = s.vx.abs().max(2.6);
                    }
                    s.z += ((SQUAD_Z - 2.2) - s.z) * (dt * 4.0).min(1.0);
                    s.fire_cd -= dt;
                    if s.fire_cd <= 0.0 {
                        s.fire_cd = 0.42;
                        for off in [-0.48_f32, 0.48] {
                            new_bullets.push(Bullet {
                                x: s.x + off,
                                y: 3.6,
                                z: s.z - 0.6,
                                vx: 0.0,
                                vz: -38.0,
                                damage: 16.0 * dmg_mul,
                                pierce: 2,
                                is_arc: false,
                                homing: true,
                                track_cone: 6.5,
                                track_rate: 14.0,
                                slow: false,
                                explode_r: 0.0,
                                split_on_hit: false,
                                style: BulletStyle::Shotgun,
                            });
                        }
                    }
                }
            }
        }
        self.summons.retain(|s| s.life > 0.0);
        self.bullets.extend(new_bullets);
        self.explosions.extend(new_explosions);
        for (x, y, z, r, c, d) in new_waves {
            self.spawn_shockwave(x, y, z, r, c, d);
        }
        self.enemies.retain(|e| e.hp > 0.0);
        for (sup, hvy, drn, ex, ez) in killed {
            self.record_kill(sup, hvy, drn, ex, ez);
        }
        if boss_dmg > 0.0 {
            self.damage_boss(boss_dmg, false);
        }
    }

    fn tick_barriers(&mut self, dt: f32, fwd_speed: f32) {
        let mut hit_dmg = 0.0_f32;
        let mut grazed_now = false;
        let sec_mul = if self.sector == 1 { 0.80 } else if self.sector == 2 { 0.90 } else { 1.0 };
        for b in &mut self.barriers {
            b.z += fwd_speed * dt;
            b.flash = (b.flash - dt).max(0.0);
            if b.hp <= 0.0 {
                continue;
            }
            let dx = (self.squad_x - b.x).abs();
            if (b.z - SQUAD_Z).abs() < 0.65 && dx < b.half_w + 0.42 {
                hit_dmg = hit_dmg.max((8.0 + self.sector as f32 * 2.0) * sec_mul);
                b.hp = 0.0;
                self.explosions.push(ExplosionFx { x: b.x, y: 0.8, z: b.z, age: 0.0, duration: 0.4, max_radius: 1.5 });
                continue;
            }
            if b.z >= SQUAD_Z + 0.55 && !b.grazed && dx <= b.half_w + 1.55 {
                b.grazed = true;
                grazed_now = true;
            }
        }
        self.barriers.retain(|b| b.z < SQUAD_Z + 6.0 && b.hp > 0.0);
        if hit_dmg > 0.0 {
            self.apply_squad_hit(hit_dmg);
        }
        if grazed_now {
            self.score += 180;
            self.airstrike_charge = (self.airstrike_charge + 10.0).min(100.0);
            self.overdrive_timer = self.overdrive_timer.max(2.0);
            self.slow_mo_timer = 0.18;
            self.dodge_flash = 0.55;
            self.push_popup("极限擦边 +180", self.squad_x, 2.5, SQUAD_Z, PopupTone::Cyan, true);
            self.set_hint("贴边躲过路障 · +180 分 +10%充能!", 1.8);
            self.push_sfx(GatefrontSfx::Dodge);
        }
    }

    pub fn apply_weapon_choice(&mut self, w: GatefrontWeapon) {
        if !self.gun_transformed {
            self.active_weapon = w;
            self.gun_transformed = true;
            self.gun_level = self.gun_level.max(2);
            self.push_popup(
                format!("主枪定型 · 2阶 {}!", w.name()),
                self.squad_x,
                2.7,
                SQUAD_Z - 0.8,
                PopupTone::Gold,
                true,
            );
            self.set_hint(format!("主枪定型为「{}」！后续同类门可强化/融合", w.name()), 3.2);
        } else if w == self.active_weapon {
            self.gun_level = (self.gun_level + 1).min(15);
            self.bonus_damage_mult += 0.08;
            self.push_popup(
                format!("主枪强化 · Lv.{}!", self.gun_level),
                self.squad_x,
                2.7,
                SQUAD_Z - 0.8,
                PopupTone::Cyan,
                true,
            );
            self.set_hint(format!("{} 升至 Lv.{} ({}阶)", w.name(), self.gun_level, self.gun_visual_tier() + 1), 2.8);
        } else if let Some(m) = self.fused_modules.iter_mut().find(|m| m.weapon == w) {
            m.rank = (m.rank + 1).min(5);
            let new_rank = m.rank;
            self.push_popup(
                format!("副炮增幅 · {} Lv.{new_rank}!", w.name()),
                self.squad_x,
                2.7,
                SQUAD_Z - 0.8,
                PopupTone::Gold,
                true,
            );
            self.set_hint(format!("融合副炮 {} 提升至 Lv.{new_rank}!", w.name()), 2.8);
        } else if self.fused_modules.len() < 3 {
            self.fused_modules.push(FusedModule { weapon: w, rank: 1 });
            self.push_popup(
                format!("武器融合 · {}!", w.name()),
                self.squad_x,
                2.7,
                SQUAD_Z - 0.8,
                PopupTone::Gold,
                true,
            );
            self.set_hint(format!("肩部已装载副炮「{}」协同开火!", w.name()), 3.2);
        } else {
            self.gun_level = (self.gun_level + 1).min(15);
            self.bonus_damage_mult += 0.20;
            self.push_popup("武器过载 +20%!", self.squad_x, 2.7, SQUAD_Z - 0.8, PopupTone::Gold, true);
        }
        self.recompute_synergies();
    }

    pub fn apply_ammo_choice(&mut self, ammo: GatefrontAmmo) {
        let new_rank = match self.ammo_kind {
            Some((cur, r)) if cur == ammo => (r + 1).min(5),
            _ => 1,
        };
        self.ammo_kind = Some((ammo, new_rank));
        match ammo {
            GatefrontAmmo::Fire => {
                self.aoe_radius = self.aoe_radius.max(2.0 + new_rank as f32 * 0.25);
                self.bonus_damage_mult += 0.08;
            }
            GatefrontAmmo::Spark => {
                self.chain_bounces = self.chain_bounces.max(2 + new_rank);
            }
            GatefrontAmmo::Through => {
                self.bonus_pierce = (self.bonus_pierce + 2).min(12);
            }
            GatefrontAmmo::Core => {
                self.crit_chance = (self.crit_chance + 0.12).min(0.85);
            }
            _ => {}
        }
        self.push_popup(
            format!("装填 {} Lv.{new_rank}!", ammo.name()),
            self.squad_x,
            2.6,
            SQUAD_Z - 0.8,
            PopupTone::Cyan,
            true,
        );
        self.set_hint(format!("弹种已切换：{} ({})", ammo.name(), ammo.short_tag()), 2.8);
        self.recompute_synergies();
    }

    pub fn total_damage_pct(&self) -> u32 {
        (self.bonus_damage_mult * (1.0 + 0.14 * f32::from(self.gun_level.saturating_sub(1))) * 100.0).round() as u32
    }

    pub fn total_fire_rate_pct(&self) -> u32 {
        let oc = if self.overdrive_timer > 0.05 { 1.42 } else { 1.0 };
        let syn = if self.has_synergy(GatefrontSynergy::HiveBarrage) { 0.18 } else { 0.0 };
        ((1.0 + self.bonus_fire_rate + syn) * oc * 100.0).round() as u32
    }

    pub fn total_shots_per_sec(&self) -> f32 {
        let oc = if self.overdrive_timer > 0.05 { 1.42 } else { 1.0 };
        let syn = if self.has_synergy(GatefrontSynergy::HiveBarrage) { 0.18 } else { 0.0 };
        self.active_weapon.base_rate() * (1.0 + self.bonus_fire_rate + syn) * oc
    }

    pub fn total_range_m(&self) -> u32 {
        (self.active_weapon.range() + self.range_bonus).round() as u32
    }

    pub fn env_zone(&self) -> u8 {
        if matches!(self.screen, GatefrontScreen::Boss | GatefrontScreen::Cards) {
            3
        } else {
            ((self.dist_traveled.max(0.0) as u32 / 160) % 4) as u8
        }
    }

    fn seed_initial_scenery(&mut self) {
        self.scenery.clear();
        self.next_scenery_dist = self.dist_traveled + 14.0;
        let start_zs = [-54.0_f32, -46.0, -38.0, -30.0, -22.0, -14.0, -6.0, 2.0];
        for z in start_zs {
            self.spawn_scenery_batch(z);
        }
    }

    fn spawn_scenery_batch(&mut self, z: f32) {
        let zone = self.env_zone();
        let cur = self.scenery_cursor;
        self.scenery_cursor = self.scenery_cursor.wrapping_add(1);
        let side = if cur % 2 == 0 { -1.0_f32 } else { 1.0_f32 };

        // Overhead steel gantry arches span the bridge every 3rd step
        if cur % 3 == 0 {
            self.scenery.push(SceneryProp {
                kind: SceneryKind::BridgeArchGantry,
                x: 0.0,
                y: 0.0,
                z,
                scale: 1.0,
                yaw: 0.0,
                seed: (cur % 8) as u8,
            });
            if cur % 6 == 0 {
                self.scenery.push(SceneryProp {
                    kind: SceneryKind::CloudBank,
                    x: -side * (12.0 + (cur % 5) as f32 * 2.4),
                    y: 15.0 + (cur % 4) as f32 * 1.4,
                    z: z - 8.0,
                    scale: 0.9 + (cur % 3) as f32 * 0.25,
                    yaw: 0.0,
                    seed: (cur % 4) as u8,
                });
            }
            return;
        }

        let palette: &[SceneryKind] = match zone {
            0 => &[
                SceneryKind::ContainerShip,
                SceneryKind::HarborCrane,
                SceneryKind::SkyscraperCluster,
                SceneryKind::BuoyBeacon,
                SceneryKind::CoastalIsland,
                SceneryKind::CloudBank,
            ],
            1 => &[
                SceneryKind::FuelDepot,
                SceneryKind::RadarDome,
                SceneryKind::ContainerShip,
                SceneryKind::HarborCrane,
                SceneryKind::PatrolGunship,
                SceneryKind::CloudBank,
            ],
            2 => &[
                SceneryKind::MechaDock,
                SceneryKind::RadarDome,
                SceneryKind::FuelDepot,
                SceneryKind::PatrolGunship,
                SceneryKind::SkyscraperCluster,
                SceneryKind::BuoyBeacon,
            ],
            _ => &[
                SceneryKind::MechaDock,
                SceneryKind::PatrolGunship,
                SceneryKind::RadarDome,
                SceneryKind::FuelDepot,
                SceneryKind::CoastalIsland,
                SceneryKind::HarborCrane,
            ],
        };
        let kind = palette[(cur as usize) % palette.len()];
        let (x, y, scale, yaw) = match kind {
            SceneryKind::ContainerShip => (side * (14.5 + (cur % 3) as f32 * 3.0), -5.4, 0.95 + (cur % 2) as f32 * 0.18, side * 0.18),
            SceneryKind::HarborCrane => (side * (11.5 + (cur % 2) as f32 * 2.5), -5.4, 1.0, if side < 0.0 { 0.0 } else { std::f32::consts::PI }),
            SceneryKind::SkyscraperCluster => (side * (19.0 + (cur % 3) as f32 * 3.5), -5.4, 0.95 + (cur % 3) as f32 * 0.15, 0.0),
            SceneryKind::RadarDome => (side * (12.8 + (cur % 2) as f32 * 2.6), -5.4, 0.95, 0.0),
            SceneryKind::FuelDepot => (side * (12.2 + (cur % 3) as f32 * 2.2), -5.4, 1.0, 0.0),
            SceneryKind::MechaDock => (side * (15.5 + (cur % 2) as f32 * 2.5), -5.4, 1.05, -side * 0.25),
            SceneryKind::BuoyBeacon => (side * (8.6 + (cur % 2) as f32 * 1.4), -5.4, 1.0, 0.0),
            SceneryKind::CoastalIsland => (side * (17.5 + (cur % 3) as f32 * 3.2), -5.4, 1.0 + (cur % 2) as f32 * 0.2, (cur % 6) as f32 * 0.5),
            SceneryKind::PatrolGunship => (side * (9.5 + (cur % 3) as f32 * 2.2), 10.2 + (cur % 3) as f32 * 1.6, 1.0, -side * 0.15),
            SceneryKind::CloudBank => (side * (11.0 + (cur % 4) as f32 * 3.2), 14.8 + (cur % 3) as f32 * 1.5, 1.0 + (cur % 2) as f32 * 0.3, 0.0),
            SceneryKind::BridgeArchGantry => (0.0, 0.0, 1.0, 0.0),
        };
        if self.scenery.len() < 26 {
            self.scenery.push(SceneryProp {
                kind,
                x,
                y,
                z,
                scale,
                yaw,
                seed: (cur % 8) as u8,
            });
        }
        // Pair opposite side with a smaller complementary prop for lush depth
        if cur % 2 == 1 && self.scenery.len() < 26 {
            let opp_kind = palette[((cur as usize) + 3) % palette.len()];
            if opp_kind != SceneryKind::BridgeArchGantry && opp_kind != kind {
                let opp_side = -side;
                let (ox, oy) = match opp_kind {
                    SceneryKind::CloudBank => (opp_side * 15.0, 16.0),
                    SceneryKind::PatrolGunship => (opp_side * 11.5, 11.8),
                    SceneryKind::BuoyBeacon => (opp_side * 9.0, -5.4),
                    SceneryKind::SkyscraperCluster => (opp_side * 22.0, -5.4),
                    SceneryKind::CoastalIsland => (opp_side * 19.0, -5.4),
                    _ => (opp_side * 13.8, -5.4),
                };
                self.scenery.push(SceneryProp {
                    kind: opp_kind,
                    x: ox,
                    y: oy,
                    z: z - 3.5,
                    scale: 0.92,
                    yaw: 0.0,
                    seed: ((cur + 3) % 8) as u8,
                });
            }
        }
    }

    fn tick_scenery(&mut self, dt: f32, fwd_speed: f32) {
        for p in &mut self.scenery {
            let par = match p.kind {
                SceneryKind::BridgeArchGantry | SceneryKind::BuoyBeacon => 1.0,
                SceneryKind::CloudBank | SceneryKind::PatrolGunship => 0.45,
                _ => 0.85,
            };
            p.z += fwd_speed * dt * par;
            if p.kind == SceneryKind::PatrolGunship {
                p.x += (if p.seed % 2 == 0 { 1.4 } else { -1.4 }) * dt;
            }
        }
        self.scenery.retain(|p| p.z < 18.0);
        if self.dist_traveled >= self.next_scenery_dist {
            self.next_scenery_dist = self.dist_traveled + 14.0;
            self.spawn_scenery_batch(-58.0);
        }
    }

    pub fn snapshot_run(&self) -> PausedRunSnapshot {
        PausedRunSnapshot {
            hp: self.hp,
            max_hp: self.max_hp,
            armor_pips: self.armor_pips,
            score: self.score,
            dist_traveled: self.dist_traveled,
            run_time: self.run_time,
            kills: self.kills,
            oc_kills: self.oc_kills,
            bosses_defeated: self.bosses_defeated,
            sector: self.sector,
            squad_count: self.squad_count,
            wingman_drones: self.wingman_drones,
            bonus_pellets: self.bonus_pellets,
            bonus_damage_mult: self.bonus_damage_mult,
            bonus_fire_rate: self.bonus_fire_rate,
            bonus_pierce: self.bonus_pierce,
            chain_bounces: self.chain_bounces,
            range_bonus: self.range_bonus,
            aoe_radius: self.aoe_radius,
            crit_chance: self.crit_chance,
            magnet_bonus: self.magnet_bonus,
            shield_burst: self.shield_burst,
            bullet_speed_mult: self.bullet_speed_mult,
            oc_bonus: self.oc_bonus,
            active_weapon: self.active_weapon,
            airstrike_charge: self.airstrike_charge,
            bonus_airstrike_charge_mult: self.bonus_airstrike_charge_mult,
            bonus_airstrike_mult: self.bonus_airstrike_mult,
            pending_merits: self.pending_merits,
            spent_reroll: self.spent_reroll,
            owned_card_indices: self.owned_cards.iter().map(|c| c.index()).collect(),
            card_levels: self.card_levels.to_vec(),
            gates_passed: self.gates_passed,
            gun_transformed: self.gun_transformed,
            gun_level: self.gun_level,
            fused_modules: self.fused_modules.clone(),
            ammo_kind: self.ammo_kind,
            army_rank: self.army_rank,
            army_xp: self.army_xp,
            active_synergies: self.active_synergies.clone(),
        }
    }

    pub fn save_and_exit(&mut self) {
        if matches!(self.screen, GatefrontScreen::Battle | GatefrontScreen::Boss | GatefrontScreen::Cards) {
            self.save.paused_run = Some(self.snapshot_run());
            self.save_dirty = true;
        }
        self.open_hangar();
    }

    pub fn resume_run(&mut self) -> bool {
        let Some(snap) = self.save.paused_run.take() else {
            return false;
        };
        self.save_dirty = true;
        self.paused = false;
        self.modal = GatefrontModal::None;
        self.pause_details_open = false;
        self.preview_frozen = false;
        self.screen = GatefrontScreen::Battle;

        self.hp = snap.hp.max(1.0);
        self.max_hp = snap.max_hp.max(1.0);
        self.armor_pips = snap.armor_pips.min(5);
        self.score = snap.score;
        self.dist_traveled = snap.dist_traveled;
        self.run_time = snap.run_time;
        self.kills = snap.kills;
        self.oc_kills = snap.oc_kills;
        self.bosses_defeated = snap.bosses_defeated;
        self.sector = snap.sector.max(1);
        self.squad_count = snap.squad_count.max(1);
        self.wingman_drones = snap.wingman_drones.min(4);
        self.bonus_pellets = snap.bonus_pellets;
        self.bonus_damage_mult = snap.bonus_damage_mult.max(0.5);
        self.bonus_fire_rate = snap.bonus_fire_rate;
        self.bonus_pierce = snap.bonus_pierce;
        self.chain_bounces = snap.chain_bounces;
        self.range_bonus = snap.range_bonus;
        self.aoe_radius = snap.aoe_radius;
        self.crit_chance = snap.crit_chance.clamp(0.0, 0.85);
        self.magnet_bonus = snap.magnet_bonus;
        self.shield_burst = snap.shield_burst;
        self.bullet_speed_mult = snap.bullet_speed_mult.max(0.5);
        self.oc_bonus = snap.oc_bonus;
        self.active_weapon = snap.active_weapon;
        self.gates_passed = snap.gates_passed;
        self.gun_transformed = snap.gun_transformed;
        self.gun_level = snap.gun_level.max(1);
        self.fused_modules = snap.fused_modules;
        self.ammo_kind = snap.ammo_kind;
        self.active_synergies = snap.active_synergies;
        self.army_rank = snap.army_rank;
        self.army_xp = snap.army_xp;
        self.gates_spawned = snap.gates_passed;
        self.volley_counter = 0;
        self.sig_volley_count = 0;
        self.soldier_fire_cd = 0.55;
        self.summons.clear();
        self.barriers.clear();
        self.barrier_timer = 8.5;
        self.battle_hazard_timer = 11.5;
        self.airstrike_charge = snap.airstrike_charge.clamp(0.0, 100.0);
        self.bonus_airstrike_charge_mult = snap.bonus_airstrike_charge_mult.max(0.5);
        self.bonus_airstrike_mult = snap.bonus_airstrike_mult.max(0.5);
        self.pending_merits = snap.pending_merits;
        self.spent_reroll = snap.spent_reroll;
        self.owned_cards = snap
            .owned_card_indices
            .into_iter()
            .filter_map(|i| GatefrontCard::ALL.get(i).copied())
            .collect();
        self.card_levels = [0; 18];
        for (i, &lv) in snap.card_levels.iter().take(18).enumerate() {
            self.card_levels[i] = lv;
        }

        self.squad_x = 0.0;
        self.target_x = 0.0;
        self.squad_vx = 0.0;
        self.left_breach = 0;
        self.right_breach = 0;
        self.combo = 0;
        self.combo_timer = 0.0;
        self.overdrive_timer = 0.0;
        self.fire_cooldown = 0.0;
        self.screen_shake = 0.0;
        self.muzzle_flash = 0.0;
        self.recoil_kick = 0.0;
        self.hurt_flash = 0.0;
        self.dodge_flash = 0.0;
        self.slow_mo_timer = 0.0;

        self.boss = None;
        self.gates.clear();
        self.enemies.clear();
        self.enemy_orbs.clear();
        self.jets.clear();
        self.hazards.clear();
        self.bullets.clear();
        self.explosions.clear();
        self.sparks.clear();
        self.shockwaves.clear();
        self.arcs.clear();
        self.popups.clear();

        self.gate_toggle = 0;
        self.next_gate_dist = self.dist_traveled + 22.0;
        self.next_wave_z = -18.0;
        self.next_boss_dist = (self.dist_traveled + 120.0).max(170.0 * self.sector as f32);
        self.spawn_dual_gate_pair(-20.0);
        self.spawn_enemy_wave(-29.0);
        self.seed_initial_scenery();
        self.set_hint("已恢复上次战局 · 继续推进!", 2.8);
        self.ui_rebuild = true;
        true
    }

    pub fn open_modal(&mut self, modal: GatefrontModal) {
        self.modal = modal;
        if modal == GatefrontModal::Pause {
            self.pause_details_open = false;
        }
        self.paused = matches!(
            modal,
            GatefrontModal::Pause | GatefrontModal::Settings | GatefrontModal::Help | GatefrontModal::Codex
        ) && matches!(self.screen, GatefrontScreen::Battle | GatefrontScreen::Boss);
        self.ui_rebuild = true;
    }

    pub fn close_modal(&mut self) {
        self.modal = GatefrontModal::None;
        self.paused = false;
        self.ui_rebuild = true;
    }

    pub fn set_hint(&mut self, text: impl Into<String>, dur: f32) {
        self.hint_text = text.into();
        self.hint_timer = dur;
    }

    pub fn push_sfx(&mut self, sfx: GatefrontSfx) {
        if (self.save.sfx_enabled || matches!(sfx, GatefrontSfx::PreviewBgm))
            && self.pending_sfx.len() < 10
        {
            self.pending_sfx.push(sfx);
        }
    }

    pub fn merged_leaderboard(&self) -> Vec<(String, u32, bool)> {
        let mut rows: Vec<(String, u32, bool)> = DEFAULT_BOARD
            .iter()
            .map(|&(name, sc)| (name.to_string(), sc, false))
            .collect();
        for (name, sc) in &self.save.local_scores {
            rows.push((name.clone(), *sc, true));
        }
        rows.sort_by(|a, b| b.1.cmp(&a.1));
        rows.truncate(10);
        rows
    }

    pub fn record_kill(&mut self, is_supply: bool, is_heavy: bool, is_drone: bool, ex: f32, ez: f32) {
        self.kills += 1;
        self.combo += 1;
        self.combo_timer = 3.0;
        let pts = if is_heavy {
            280.0
        } else if is_supply {
            180.0
        } else if is_drone {
            220.0
        } else {
            100.0
        };
        let mul = 1.0 + (self.combo.min(40) as f32) * 0.02 + self.magnet_bonus;
        self.score += (pts * mul).round() as u32;
        let air_gain = if is_heavy { 5.5 } else { 2.3 } * self.bonus_airstrike_charge_mult;
        self.airstrike_charge = (self.airstrike_charge + air_gain).min(100.0);

        self.oc_kills += 1;
        if self.oc_kills >= 30 {
            self.oc_kills -= 30;
            self.overdrive_timer = self.overdrive_timer.max(5.0 + self.oc_bonus);
            self.pending_merits += 1;
            self.push_popup("超频! +1积分", self.squad_x, 2.7, SQUAD_Z - 1.0, PopupTone::Gold, true);
            self.set_hint("超频启动！射速大幅提升 · +1 积分", 2.8);
            self.push_sfx(GatefrontSfx::Flip);
        }
        if is_supply {
            if self.rand_f32() < 0.65 && self.armor_pips < 5 {
                self.armor_pips += 1;
                self.push_popup("补给 +1护甲", ex, 1.8, ez, PopupTone::Cyan, false);
                self.set_hint("补给箱击破：护甲 +1 层!", 2.0);
            } else {
                self.hp = (self.hp + 20.0).min(self.max_hp);
                self.push_popup("补给 +20生命", ex, 1.8, ez, PopupTone::Green, false);
                self.set_hint("补给箱击破：生命 +20!", 2.0);
            }
        }
        self.push_sfx(GatefrontSfx::Kill);
    }

    pub fn push_popup(&mut self, text: impl Into<String>, x: f32, y: f32, z: f32, tone: PopupTone, big: bool) {
        if self.popups.len() >= 10 {
            self.popups.remove(0);
        }
        let max_life = if big { 1.1 } else { 0.88 };
        self.popups.push(FloatingPopup {
            text: text.into(),
            x,
            y,
            z,
            tone,
            big,
            life: max_life,
            max_life,
        });
    }

    pub fn spawn_shockwave(&mut self, x: f32, y: f32, z: f32, radius: f32, color: ShockwaveTone, dur: f32) {
        if self.shockwaves.len() >= 24 {
            self.shockwaves.remove(0);
        }
        self.shockwaves.push(ShockwaveFx {
            x,
            y,
            z,
            radius,
            color,
            life: dur,
            max_life: dur,
        });
    }

    pub fn spawn_sparks(&mut self, x: f32, y: f32, z: f32, kind: SparkKind, n: usize) {
        for _ in 0..n {
            if self.sparks.len() >= 84 {
                break;
            }
            let a = self.rand_f32() * std::f32::consts::TAU;
            let spd = 2.2 + self.rand_f32() * 4.2;
            let vy = 2.2 + self.rand_f32() * 3.8;
            let size = 0.14 + self.rand_f32() * 0.12;
            let life = 0.24 + self.rand_f32() * 0.22;
            self.sparks.push(SparkParticle {
                x,
                y,
                z,
                vx: a.cos() * spd,
                vy,
                vz: a.sin() * spd,
                size,
                kind,
                life,
                max_life: 0.46,
                grav: 11.0,
            });
        }
    }

    fn spawn_shell_casing(&mut self, x: f32, z: f32) {
        if self.sparks.len() >= 84 {
            return;
        }
        let vx = 2.2 + self.rand_f32() * 1.1;
        let vy = 2.4 + self.rand_f32() * 0.8;
        let vz = 0.8 + self.rand_f32() * 0.6;
        self.sparks.push(SparkParticle {
            x: x + 0.56,
            y: 1.05,
            z: z - 0.15,
            vx,
            vy,
            vz,
            size: 0.10,
            kind: SparkKind::Brass,
            life: 0.46,
            max_life: 0.46,
            grav: 12.0,
        });
    }

    fn trigger_extreme_dodge(&mut self, label: &str) {
        self.score += 250;
        self.overdrive_timer = self.overdrive_timer.max(2.5);
        self.airstrike_charge = (self.airstrike_charge + 12.0).min(100.0);
        self.combo += 2;
        self.combo_timer = 3.0;
        self.slow_mo_timer = 0.25;
        self.dodge_flash = 0.65;
        self.push_popup(label, self.squad_x, 2.5, SQUAD_Z, PopupTone::Cyan, true);
        self.set_hint("极限闪避！获得 +250 分", 1.8);
        self.push_sfx(GatefrontSfx::Dodge);
    }

    pub fn settle_defeat(&mut self) {
        let banked = self.pending_merits;
        self.save.merits += banked;
        self.save.total_merits += banked;
        self.save.runs_played += 1;
        self.save.best_endless_score = self.save.best_endless_score.max(self.score);
        self.save.best_bosses = self.save.best_bosses.max(self.bosses_defeated);
        self.save.best_dist = self.save.best_dist.max(self.dist_traveled.round() as u32);
        self.save.best_time = self.save.best_time.max(self.run_time.round() as u32);
        if self.score > 0 {
            let name = self.save.display_nick().to_string();
            self.save.local_scores.push((name, self.score));
            self.save.local_scores.sort_by(|a, b| b.1.cmp(&a.1));
            self.save.local_scores.truncate(10);
        }
        self.save.paused_run = None;
        self.last_merits_earned = banked;
        self.pending_merits = 0;
        self.modal = GatefrontModal::None;
        self.paused = false;
        self.save_dirty = true;
        self.screen = GatefrontScreen::Defeat;
        self.ui_rebuild = true;
    }

    pub fn take_save_dirty(&mut self) -> bool {
        let d = self.save_dirty;
        self.save_dirty = false;
        d
    }

    pub fn take_ui_rebuild(&mut self) -> bool {
        let d = self.ui_rebuild;
        self.ui_rebuild = false;
        d
    }

    fn next_rand(&mut self) -> u32 {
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

    pub fn open_hangar(&mut self) {
        self.screen = GatefrontScreen::Hangar;
        self.modal = GatefrontModal::None;
        self.paused = false;
        self.pause_details_open = false;
        self.preview_frozen = false;
        self.boss = None;
        self.bullets.clear();
        self.enemy_orbs.clear();
        self.jets.clear();
        self.explosions.clear();
        self.sparks.clear();
        self.shockwaves.clear();
        self.arcs.clear();
        self.popups.clear();
        self.hazards.clear();
        self.squad_x = 0.0;
        self.target_x = 0.0;
        self.squad_vx = 0.0;
        self.ui_rebuild = true;
    }

    pub fn upgrade(&mut self, kind: UpgradeKind) {
        if self.save.try_upgrade(kind) {
            self.save_dirty = true;
            self.ui_rebuild = true;
        }
    }

    pub fn set_nick(&mut self, nick: impl Into<String>) {
        self.save.nick = nick.into().trim().chars().take(12).collect();
        self.save_dirty = true;
        self.ui_rebuild = true;
    }

    pub fn toggle_pause(&mut self) {
        if matches!(self.screen, GatefrontScreen::Battle | GatefrontScreen::Boss) {
            self.paused = !self.paused;
            self.pause_details_open = false;
            self.modal = if self.paused {
                GatefrontModal::Pause
            } else {
                GatefrontModal::None
            };
            self.ui_rebuild = true;
        }
    }

    pub fn start_run(&mut self) {
        self.paused = false;
        self.modal = GatefrontModal::None;
        self.pause_details_open = false;
        self.preview_frozen = false;
        self.screen = GatefrontScreen::Battle;
        self.save.paused_run = None;
        self.save_dirty = true;

        self.squad_x = 0.0;
        self.target_x = 0.0;
        self.squad_vx = 0.0;
        self.squad_count = 1;
        self.max_hp = 100.0 + f32::from(self.save.hp_lv) * 12.0;
        self.hp = self.max_hp;
        self.armor_pips = self.save.armor_lv.min(5);
        self.wingman_drones = 0;
        self.sector = 1;

        self.dist_traveled = 0.0;
        self.next_gate_dist = 20.0;
        self.next_wave_z = -18.0;
        self.next_boss_dist = 680.0;
        self.left_breach = 0;
        self.right_breach = 0;
        self.combo = 0;
        self.combo_timer = 0.0;
        self.kills = 0;
        self.oc_kills = 0;
        self.bosses_defeated = 0;
        self.score = 0;
        self.pending_merits = 0;
        self.spent_reroll = 0;
        self.last_merits_earned = 0;
        self.run_time = 0.0;

        self.fire_cooldown = 0.0;
        self.overdrive_timer = 0.0;
        self.airstrike_charge = (15.0 + f32::from(self.save.airstrike_lv) * 12.0).min(100.0);
        self.airstrike_banner_timer = 0.0;
        self.airstrike_banner_text.clear();
        self.hint_text = "开场贯穿 · 射速提高 · 穿过蓝门触发超频!".into();
        self.hint_timer = 4.5;
        self.screen_shake = 0.0;
        self.muzzle_flash = 0.0;
        self.recoil_kick = 0.0;
        self.hurt_flash = 0.0;
        self.dodge_flash = 0.0;
        self.slow_mo_timer = 0.0;
        self.crit_chance = 0.05;

        self.active_weapon = GatefrontWeapon::FalconRifle;
        self.gates_passed = 0;
        self.gates_spawned = 0;
        self.gun_transformed = false;
        self.gun_level = 1;
        self.fused_modules.clear();
        self.ammo_kind = None;
        self.active_synergies.clear();
        self.army_rank = 0;
        self.army_xp = 0;
        self.volley_counter = 0;
        self.sig_volley_count = 0;
        self.soldier_fire_cd = 0.55;
        self.summons.clear();
        self.barriers.clear();
        self.barrier_timer = 8.5;
        self.battle_hazard_timer = 11.5;
        self.bonus_pellets = usize::from(self.save.ammo_lv);
        self.bonus_fire_rate = 0.0;
        self.bonus_damage_mult = 1.0 + f32::from(self.save.fire_lv) * 0.08;
        self.bonus_pierce = 0;
        self.chain_bounces = 0;
        self.range_bonus = 0.0;
        self.aoe_radius = 0.0;
        self.magnet_bonus = 0.0;
        self.shield_burst = false;
        self.bullet_speed_mult = 1.0;
        self.oc_bonus = 0.0;
        self.bonus_airstrike_mult = 1.0;
        self.bonus_airstrike_charge_mult = 1.0;
        self.owned_cards.clear();
        self.card_levels = [0; 18];

        self.bullets.clear();
        self.enemy_orbs.clear();
        self.jets.clear();
        self.explosions.clear();
        self.sparks.clear();
        self.shockwaves.clear();
        self.arcs.clear();
        self.popups.clear();
        self.hazards.clear();
        self.boss = None;
        self.gates.clear();
        self.enemies.clear();
        self.gate_toggle = 0;
        self.spawn_dual_gate_pair(-20.0);
        self.spawn_enemy_wave(-29.0);
        self.seed_initial_scenery();
        self.drone_orb_timer = 2.4;
        self.drone_laser_timer = 0.85;
        self.ui_rebuild = true;
    }

    pub fn set_squad_target_x(&mut self, target_x: f32, dt: f32) {
        let clamped = target_x.clamp(-SQUAD_MAX_X, SQUAD_MAX_X);
        if dt > 0.0001 {
            self.squad_vx = (clamped - self.target_x) / dt;
        }
        self.target_x = clamped;
        if self.preview_frozen {
            self.squad_x = clamped;
        }
    }

    pub fn steer(&mut self, dir: f32, dt: f32) {
        let speed = 7.8;
        let next = (self.target_x + dir * speed * dt).clamp(-SQUAD_MAX_X, SQUAD_MAX_X);
        self.squad_vx = if dt > 0.0001 {
            (next - self.target_x) / dt
        } else {
            0.0
        };
        self.target_x = next;
        if self.preview_frozen {
            self.squad_x = next;
        }
    }

    pub fn trigger_airstrike(&mut self) -> bool {
        if !matches!(self.screen, GatefrontScreen::Battle | GatefrontScreen::Boss)
            || self.paused
            || self.airstrike_charge < 100.0
        {
            return false;
        }
        self.airstrike_charge = 0.0;
        self.screen_shake = 0.52;
        self.jets.push(FighterJet { x: -2.1, z: 12.0 });
        self.jets.push(FighterJet { x: 2.1, z: 14.0 });
        self.enemy_orbs.clear();
        self.hazards.clear();
        self.push_sfx(GatefrontSfx::Airstrike);
        let dmg = (2400.0 * self.bonus_airstrike_mult).round();
        self.airstrike_banner_text = format!("火力支援命中 -{}!", format_comma(dmg as u32));
        self.airstrike_banner_timer = 2.4;

        if self.screen == GatefrontScreen::Boss {
            self.damage_boss(dmg, true);
            self.explosions.push(ExplosionFx { x: 0.0, y: 3.8, z: BOSS_Z + 1.0, age: 0.0, duration: 0.9, max_radius: 3.6 });
            self.explosions.push(ExplosionFx { x: -2.8, y: 4.2, z: BOSS_Z, age: 0.0, duration: 0.85, max_radius: 2.8 });
            self.explosions.push(ExplosionFx { x: 2.8, y: 4.0, z: BOSS_Z, age: 0.0, duration: 0.85, max_radius: 2.8 });
            self.spawn_shockwave(0.0, 3.6, BOSS_Z + 1.0, 3.4, ShockwaveTone::Gold, 0.5);
        } else {
            let dead: Vec<(bool, bool, bool, f32, f32)> = self
                .enemies
                .drain(..)
                .map(|e| (e.kind == EnemyKind::SupplyBox, e.kind == EnemyKind::HeavyMech, e.kind == EnemyKind::Drone, e.x, e.z))
                .collect();
            for (sup, hvy, drn, ex, ez) in dead {
                self.explosions.push(ExplosionFx { x: ex, y: 0.9, z: ez, age: 0.0, duration: 0.45, max_radius: 1.5 });
                self.spawn_shockwave(ex, 0.14, ez, 2.0, ShockwaveTone::Orange, 0.32);
                self.record_kill(sup, hvy, drn, ex, ez);
            }
        }
        self.set_hint("火力支援编队完成全面轰炸！", 2.4);
        true
    }

    pub fn open_card_chest(&mut self, return_screen: GatefrontScreen) {
        self.card_return_screen = return_screen;
        self.free_refresh_left = 1;
        self.roll_card_choices();
        self.screen = GatefrontScreen::Cards;
        self.save.paused_run = Some(self.snapshot_run());
        self.save_dirty = true;
        self.ui_rebuild = true;
    }

    pub fn roll_card_choices(&mut self) {
        let mut pool = GatefrontCard::ALL.to_vec();
        let mut picked = Vec::with_capacity(3);
        while picked.len() < 3 && !pool.is_empty() {
            let idx = (self.next_rand() as usize) % pool.len();
            picked.push(pool.swap_remove(idx));
        }
        self.card_choices = [picked[0], picked[1], picked[2]];
    }

    pub fn refresh_cards(&mut self) -> bool {
        if self.screen != GatefrontScreen::Cards {
            return false;
        }
        if self.free_refresh_left > 0 {
            self.free_refresh_left -= 1;
        } else if self.save.merits >= REROLL_COST {
            self.save.merits -= REROLL_COST;
            self.spent_reroll += REROLL_COST;
            self.save_dirty = true;
        } else {
            return false;
        }
        self.roll_card_choices();
        self.push_sfx(GatefrontSfx::Gate);
        self.ui_rebuild = true;
        true
    }

    pub fn pick_card(&mut self, index: usize) -> bool {
        if self.screen != GatefrontScreen::Cards || index >= 3 {
            return false;
        }
        let card = self.card_choices[index];
        self.apply_card(card);
        self.owned_cards.push(card);
        self.card_levels[card.index()] = self.card_levels[card.index()].saturating_add(1).min(3);
        self.push_sfx(GatefrontSfx::Card);

        self.screen = self.card_return_screen;
        if self.screen == GatefrontScreen::Battle {
            self.next_gate_dist = self.dist_traveled + 20.0;
            self.next_boss_dist = self.dist_traveled + 620.0;
            self.gates.clear();
            self.enemies.clear();
            self.spawn_dual_gate_pair(-24.0);
            self.spawn_enemy_wave(-33.0);
        }
        self.set_hint(format!("已装备「{}」· 进入第 {} 段战线", card.title(), self.sector), 3.2);
        self.save.paused_run = Some(self.snapshot_run());
        self.save_dirty = true;
        self.ui_rebuild = true;
        true
    }

    fn apply_card(&mut self, card: GatefrontCard) {
        match card {
            GatefrontCard::SplitSpread => {
                self.bonus_pellets = (self.bonus_pellets + 2).min(8);
                self.bonus_damage_mult += 0.12;
            }
            GatefrontCard::ChainArc => {
                self.chain_bounces = self.chain_bounces.saturating_add(4);
                self.bonus_damage_mult += 0.25;
                self.crit_chance = (self.crit_chance + 0.20).min(0.85);
            }
            GatefrontCard::WingmanPair => {
                self.wingman_drones = (self.wingman_drones + 2).min(4);
                self.armor_pips = (self.armor_pips + 1).min(5);
                self.spawn_summon(SummonKind::Gunship);
            }
            GatefrontCard::PiercingRay => {
                self.bonus_pierce = (self.bonus_pierce + 2).min(8);
                self.range_bonus += 4.0;
            }
            GatefrontCard::OverclockCore => {
                self.bonus_fire_rate += 0.30;
                self.oc_bonus += 3.0;
            }
            GatefrontCard::HeavyArmor => {
                self.armor_pips = (self.armor_pips + 2).min(5);
                self.max_hp += 30.0;
                self.hp = self.max_hp;
            }
            GatefrontCard::OrbitalPayload => {
                self.bonus_airstrike_charge_mult += 0.45;
                self.bonus_airstrike_mult += 0.35;
                self.airstrike_charge = (self.airstrike_charge + 50.0).min(100.0);
            }
            GatefrontCard::CrimsonOverdrive => {
                self.bonus_damage_mult += 0.45;
                self.bonus_fire_rate += 0.20;
                self.squad_count = (self.squad_count + 4).min(99);
            }
            GatefrontCard::WepShotgun => {
                self.apply_weapon_choice(GatefrontWeapon::RiftShotgun);
                self.bonus_pellets = (self.bonus_pellets + 1).min(5);
            }
            GatefrontCard::WepArc => {
                self.apply_weapon_choice(GatefrontWeapon::StarRingLaser);
                self.chain_bounces = self.chain_bounces.max(3);
            }
            GatefrontCard::WepVulcan => {
                self.apply_weapon_choice(GatefrontWeapon::ThunderCannon);
                self.bonus_fire_rate += 0.18;
            }
            GatefrontCard::EmergencyRepair => {
                self.max_hp += 25.0;
                self.hp = self.max_hp;
                self.armor_pips = (self.armor_pips + 1).min(5);
            }
            GatefrontCard::StarRailgun => {
                self.bonus_damage_mult += 0.55;
                self.bonus_pierce = (self.bonus_pierce + 4).min(10);
                self.range_bonus += 6.0;
            }
            GatefrontCard::BlastAmmo => {
                self.aoe_radius += 2.6;
                self.bonus_damage_mult += 0.14;
            }
            GatefrontCard::MagnetPull => {
                self.magnet_bonus += 0.30;
                self.range_bonus += 2.0;
            }
            GatefrontCard::ShieldBurst => {
                self.shield_burst = true;
                self.armor_pips = (self.armor_pips + 1).min(5);
            }
            GatefrontCard::LethalCrit => {
                self.crit_chance = (self.crit_chance + 0.25).min(0.85);
            }
            GatefrontCard::RapidReload => {
                self.bonus_fire_rate += 0.24;
                self.bullet_speed_mult += 0.20;
                self.bonus_airstrike_charge_mult += 0.15;
            }
        }
    }

    pub fn enter_boss(&mut self) {
        self.screen = GatefrontScreen::Boss;
        self.gates.clear();
        self.enemies.clear();
        self.enemy_orbs.clear();
        self.hazards.clear();
        let boss = BossState::for_tier(self.bosses_defeated + 1);
        self.set_hint("横移对准橙色护盾核心 · 击破护盾!", 4.5);
        self.airstrike_banner_text.clear();
        self.airstrike_banner_timer = 0.0;
        self.push_sfx(GatefrontSfx::Boss);
        self.boss = Some(boss);
        self.ui_rebuild = true;
    }

    fn damage_boss(&mut self, dmg: f32, is_air: bool) {
        let mut defeated = false;
        if let Some(boss) = self.boss.as_mut() {
            boss.hp = (boss.hp - dmg).max(0.0);
            boss.hit_flash = 0.10;
            self.score += (dmg * if is_air { 0.6 } else { 0.25 }).round() as u32;
            if boss.hp <= 0.0 {
                defeated = true;
            }
        }
        if defeated {
            self.handle_boss_defeated();
        }
    }

    fn handle_boss_defeated(&mut self) {
        self.bosses_defeated += 1;
        self.sector += 1;
        self.pending_merits += 15 + self.bosses_defeated * 5;
        self.score += 2500 * self.bosses_defeated;
        self.explosions.push(ExplosionFx { x: 0.0, y: 3.6, z: BOSS_Z, age: 0.0, duration: 1.0, max_radius: 4.2 });
        self.explosions.push(ExplosionFx { x: -3.0, y: 4.8, z: BOSS_Z + 1.0, age: 0.0, duration: 0.9, max_radius: 3.0 });
        self.explosions.push(ExplosionFx { x: 3.0, y: 4.5, z: BOSS_Z + 1.0, age: 0.0, duration: 0.9, max_radius: 3.0 });
        self.screen_shake = 0.72;
        self.boss = None;
        self.enemy_orbs.clear();
        self.hazards.clear();
        self.save.best_bosses = self.save.best_bosses.max(self.bosses_defeated);
        self.save.best_dist = self.save.best_dist.max(self.dist_traveled.round() as u32);
        self.save.best_endless_score = self.save.best_endless_score.max(self.score);
        self.open_card_chest(GatefrontScreen::Battle);
    }

    pub fn advance(&mut self, dt_raw: f32) {
        if self.paused || self.preview_frozen {
            return;
        }
        let dt = dt_raw.clamp(0.0, 0.05);
        let eff_dt = if self.slow_mo_timer > 0.0 { dt * 0.42 } else { dt };
        self.slow_mo_timer = (self.slow_mo_timer - dt).max(0.0);
        self.run_time += eff_dt;
        self.screen_shake = (self.screen_shake - dt * 1.7).max(0.0);
        self.muzzle_flash = (self.muzzle_flash - dt * 11.0).max(0.0);
        self.recoil_kick = (self.recoil_kick - dt * 6.5).max(0.0);
        self.hurt_flash = (self.hurt_flash - dt * 2.4).max(0.0);
        self.dodge_flash = (self.dodge_flash - dt * 2.6).max(0.0);
        self.airstrike_banner_timer = (self.airstrike_banner_timer - dt).max(0.0);
        if self.combo_timer > 0.0 {
            self.combo_timer -= dt;
            if self.combo_timer <= 0.0 {
                self.combo = 0;
            }
        }
        if self.hint_timer > 0.0 {
            self.hint_timer = (self.hint_timer - dt).max(0.0);
            if self.hint_timer <= 0.0 {
                self.hint_text = if self.boss.is_some() {
                    "避开红色激光轨与落点圈 · 集火首领弱点".into()
                } else {
                    "每击破 30 个敌人，超频并获得 1 积分".into()
                };
            }
        }
        for j in &mut self.jets {
            j.z -= eff_dt * 42.0;
        }
        self.jets.retain(|j| j.z > -44.0);
        self.tick_fx(dt);

        if self.screen == GatefrontScreen::Hangar {
            self.scroll_offset = (self.scroll_offset + dt * 2.2) % 40.0;
            return;
        }
        if !matches!(self.screen, GatefrontScreen::Battle | GatefrontScreen::Boss) {
            self.tick_explosions(dt);
            return;
        }

        // Smooth interpolation toward drag / keyboard target
        let prev_x = self.squad_x;
        self.squad_x += (self.target_x - self.squad_x) * (eff_dt * 14.0).min(1.0);
        self.squad_vx = if eff_dt > 0.0001 {
            (self.squad_x - prev_x) / eff_dt
        } else {
            self.squad_vx * 0.85
        };

        let fwd_speed = if self.screen == GatefrontScreen::Boss {
            1.6
        } else {
            6.4
        };
        self.scroll_offset = (self.scroll_offset + eff_dt * fwd_speed) % 40.0;
        self.dist_traveled += fwd_speed * eff_dt * 1.15;

        // Airstrike passive recharge
        self.airstrike_charge = (self.airstrike_charge + 1.8 * self.bonus_airstrike_charge_mult * eff_dt).min(100.0);

        // Overdrive countdown
        self.overdrive_timer = (self.overdrive_timer - dt).max(0.0);

        // Auto-fire weapon
        let weapon = self.active_weapon;
        let oc_mul = if self.overdrive_timer > 0.0 { 1.42 } else { 1.0 };
        let syn_rate = if self.has_synergy(GatefrontSynergy::HiveBarrage) { 0.18 } else { 0.0 };
        let rate = weapon.base_rate() * (1.0 + self.bonus_fire_rate + syn_rate) * oc_mul;
        self.fire_cooldown -= eff_dt;
        if self.fire_cooldown <= 0.0 {
            self.fire_cooldown = (1.0 / rate).max(0.05);
            self.volley_counter = self.volley_counter.wrapping_add(1);
            self.spawn_volley(weapon);
            self.fire_fused_modules();
            let tier = self.gun_visual_tier();
            if tier >= 1 {
                self.sig_volley_count = self.sig_volley_count.wrapping_add(1);
                let cadence = match tier {
                    1 => 9,
                    2..=3 => 7,
                    _ => 5,
                };
                if self.sig_volley_count % cadence == 0 {
                    self.trigger_signature_skill();
                }
            }
            self.muzzle_flash = 1.0;
            self.recoil_kick = 0.16;
            self.spawn_shell_casing(self.squad_x, SQUAD_Z);
            self.push_sfx(match weapon {
                GatefrontWeapon::FalconRifle => GatefrontSfx::ShotFalcon,
                GatefrontWeapon::RiftShotgun => GatefrontSfx::ShotShotgun,
                GatefrontWeapon::ThunderCannon => GatefrontSfx::ShotVulcan,
                _ => GatefrontSfx::ShotLaser,
            });
        }

        // Recruited soldiers fire auxiliary bolts scaling with army_rank
        if self.squad_count > 1 {
            self.soldier_fire_cd -= eff_dt;
            if self.soldier_fire_cd <= 0.0 {
                self.soldier_fire_cd = 0.52;
                self.fire_soldier_volley();
            }
        }

        // Orbiting wingman drones auto-lock laser every 0.85s
        if self.wingman_drones > 0 {
            self.drone_laser_timer -= eff_dt;
            if self.drone_laser_timer <= 0.0 {
                self.drone_laser_timer = 0.85;
                self.fire_wingman_lasers();
            }
        }

        self.tick_bullets(eff_dt);
        self.tick_summons(eff_dt);
        self.tick_explosions(dt);
        self.tick_enemy_orbs(eff_dt);
        self.tick_scenery(eff_dt, fwd_speed);

        if self.screen == GatefrontScreen::Battle {
            if self.dist_traveled >= self.next_boss_dist {
                self.enter_boss();
                return;
            }
            if self.dist_traveled >= self.next_gate_dist {
                self.spawn_dual_gate_pair(-36.0);
                self.next_gate_dist = self.dist_traveled + 26.0;
            }
            if self.dist_traveled > 55.0 {
                self.barrier_timer -= eff_dt;
                if self.barrier_timer <= 0.0 {
                    self.barrier_timer = 10.5;
                    let clear_of_gates = self.gates.iter().all(|g| (g.z - (-35.0)).abs() > 6.0);
                    if clear_of_gates && self.barriers.len() < 3 {
                        let bx = if self.rand_f32() < 0.5 { -2.4 } else { 2.4 };
                        let hp = 80.0 + self.sector as f32 * 35.0;
                        self.barriers.push(RoadBarrier {
                            x: bx,
                            z: -35.0,
                            half_w: 1.25,
                            hp,
                            max_hp: hp,
                            flash: 0.0,
                            grazed: false,
                        });
                    }
                }
            }
            if self.dist_traveled > 110.0 {
                self.battle_hazard_timer -= eff_dt;
                if self.battle_hazard_timer <= 0.0 {
                    self.battle_hazard_timer = 13.5;
                    let hx = (self.squad_x + (self.rand_f32() - 0.5) * 1.6).clamp(-3.4, 3.4);
                    self.hazards.push(HazardRing {
                        x: hx,
                        z: SQUAD_Z,
                        radius: 1.45,
                        timer: 1.85,
                        max_timer: 1.85,
                        dodged_awarded: false,
                    });
                }
            }
            self.next_wave_z += fwd_speed * eff_dt;
            if self.next_wave_z >= -11.0 {
                self.spawn_enemy_wave(-34.0);
                self.next_wave_z = -21.0;
            }

            self.tick_gates(eff_dt, fwd_speed);
            self.tick_barriers(eff_dt, fwd_speed);
            self.tick_enemies(eff_dt, fwd_speed);
            self.tick_hazards(eff_dt);
        } else if self.screen == GatefrontScreen::Boss {
            self.tick_boss(eff_dt);
            self.tick_enemies(eff_dt, fwd_speed);
            self.tick_hazards(eff_dt);
        }

        if self.hp <= 0.0 {
            self.settle_defeat();
        }
    }

    fn tick_fx(&mut self, dt: f32) {
        for sp in &mut self.sparks {
            sp.life -= dt;
            sp.x += sp.vx * dt;
            sp.y += sp.vy * dt;
            sp.z += sp.vz * dt;
            sp.vy -= sp.grav * dt;
            if sp.y < 0.08 && sp.vy < 0.0 && sp.kind != SparkKind::Smoke {
                sp.y = 0.08;
                sp.vy *= -0.35;
            }
        }
        self.sparks.retain(|sp| sp.life > 0.0);
        for sw in &mut self.shockwaves {
            sw.life -= dt;
        }
        self.shockwaves.retain(|sw| sw.life > 0.0);
        for a in &mut self.arcs {
            a.life -= dt;
        }
        self.arcs.retain(|a| a.life > 0.0);
        for p in &mut self.popups {
            p.life -= dt;
            p.y += dt * 1.4;
        }
        self.popups.retain(|p| p.life > 0.0);
    }

    fn fire_wingman_lasers(&mut self) {
        let d_dmg = 16.0 * self.bonus_damage_mult * self.wingman_drones as f32;
        if self.screen == GatefrontScreen::Boss {
            self.arcs.push(LightningArc {
                x1: self.squad_x - 2.1,
                z1: SQUAD_Z,
                x2: 0.0,
                z2: BOSS_Z + 1.1,
                life: 0.14,
            });
            self.damage_boss(d_dmg, false);
        } else if let Some((idx, tx, tz)) = self
            .enemies
            .iter()
            .enumerate()
            .max_by(|(_, a), (_, b)| a.z.total_cmp(&b.z))
            .map(|(i, e)| (i, e.x, e.z))
        {
            self.enemies[idx].hp -= d_dmg;
            self.enemies[idx].flash_timer = 0.08;
            self.arcs.push(LightningArc {
                x1: self.squad_x + 2.1,
                z1: SQUAD_Z,
                x2: tx,
                z2: tz,
                life: 0.14,
            });
            if self.enemies[idx].hp <= 0.0 {
                let e = self.enemies.remove(idx);
                self.explosions.push(ExplosionFx { x: e.x, y: 0.85, z: e.z, age: 0.0, duration: 0.36, max_radius: 1.35 });
                self.record_kill(
                    e.kind == EnemyKind::SupplyBox,
                    e.kind == EnemyKind::HeavyMech,
                    e.kind == EnemyKind::Drone,
                    e.x,
                    e.z,
                );
            }
        }
    }

    fn spawn_dual_gate_pair(&mut self, z: f32) {
        let g_idx = self.gates_spawned;
        self.gates_spawned = self.gates_spawned.wrapping_add(1);
        let is_floor = g_idx != 3 && (self.gate_toggle % 2) == 1;
        self.gate_toggle = self.gate_toggle.wrapping_add(1);

        // Gate #4 (g_idx == 3, ~110-130m): guaranteed upright 「定型 · 主枪」 weapon transformation gate!
        if g_idx == 3 {
            let pool = [
                GatefrontWeapon::ThunderCannon,
                GatefrontWeapon::RiftShotgun,
                GatefrontWeapon::Railgun,
                GatefrontWeapon::StarRingLaser,
                GatefrontWeapon::NovaCannon,
                GatefrontWeapon::PrismTwin,
                GatefrontWeapon::SeekerPulse,
                GatefrontWeapon::GlacierBeam,
            ];
            let li = (self.next_rand() as usize) % 2; // Guaranteed punchy early choice: 蜂群机炮 / 裂光散枪
            let left_w = pool[li];
            let mut right_w = pool[(self.next_rand() as usize) % pool.len()];
            if right_w == left_w {
                right_w = pool[(li + 1) % pool.len()];
            }
            self.gates.push(GatePair {
                z,
                left: GatePanel::weapon_choice(left_w),
                right: GatePanel::weapon_choice(right_w),
                resolved: false,
                is_floor: false,
            });
            return;
        }

        // Occasional Summon deployment gate pair (`机械战兽` vs `武装战机`)
        if g_idx > 3 && (g_idx % 5) == 2 {
            self.gates.push(GatePair {
                z,
                left: GatePanel::summon_choice(SummonKind::MechBeast),
                right: GatePanel::summon_choice(SummonKind::Gunship),
                resolved: false,
                is_floor: false,
            });
            return;
        }

        // After Gate #4, every 3rd gate offers Weapon Upgrade/Fusion or Elemental Ammo!
        if g_idx > 3 && (g_idx % 3) == 0 {
            if self.rand_f32() < 0.62 {
                let others: Vec<GatefrontWeapon> = GatefrontWeapon::ALL
                    .iter()
                    .copied()
                    .filter(|&w| w != self.active_weapon)
                    .collect();
                let alt = others[(self.next_rand() as usize) % others.len()];
                let (l_w, r_w) = if self.rand_f32() < 0.5 {
                    (self.active_weapon, alt)
                } else {
                    (alt, self.active_weapon)
                };
                self.gates.push(GatePair {
                    z,
                    left: GatePanel::weapon_choice(l_w),
                    right: GatePanel::weapon_choice(r_w),
                    resolved: false,
                    is_floor: false,
                });
                return;
            } else {
                let a1 = GatefrontAmmo::ALL[(self.next_rand() as usize) % GatefrontAmmo::ALL.len()];
                let mut a2 = GatefrontAmmo::ALL[(self.next_rand() as usize) % GatefrontAmmo::ALL.len()];
                if a2 == a1 {
                    a2 = GatefrontAmmo::ALL[(GatefrontAmmo::ALL.iter().position(|&x| x == a1).unwrap_or(0) + 1) % GatefrontAmmo::ALL.len()];
                }
                self.gates.push(GatePair {
                    z,
                    left: GatePanel::ammo_choice(a1),
                    right: GatePanel::ammo_choice(a2),
                    resolved: false,
                    is_floor: false,
                });
                return;
            }
        }

        let pos_pool = [
            GateEffect::Add(3 + (self.next_rand() % 4) as i32),
            GateEffect::BulletAdd(1),
            GateEffect::FireRateBoost,
            GateEffect::DamageBoost(25),
            GateEffect::MaxHpBoost(25),
            GateEffect::ArmorAdd(1),
            GateEffect::AirstrikeAdd(28),
        ];
        let roll = self.rand_f32();
        let left_neg = !is_floor && g_idx >= 1 && roll < 0.30;
        let right_neg = !is_floor && g_idx >= 1 && roll >= 0.30 && roll < 0.56;
        let pick_pos = |g: &mut Self| pos_pool[(g.next_rand() as usize) % pos_pool.len()];
        let make_red = |g: &mut Self| {
            let r = g.rand_f32();
            if r < 0.32 {
                GatePanel::red_bullet_div(2, 6)
            } else if r < 0.68 {
                GatePanel::red_flippable(4, 6)
            } else {
                GatePanel::red_dmg_flippable(15, 6)
            }
        };
        let left = if left_neg {
            make_red(self)
        } else {
            GatePanel::positive(pick_pos(self))
        };
        let right = if right_neg {
            make_red(self)
        } else {
            GatePanel::positive(pick_pos(self))
        };
        self.gates.push(GatePair {
            z,
            left,
            right,
            resolved: false,
            is_floor,
        });
    }

    fn spawn_enemy_wave(&mut self, z: f32) {
        if self.enemies.len() >= 32 {
            return;
        }
        let sec = self.sector as f32;
        let base_hp = if self.sector == 1 {
            12.0 + (self.dist_traveled / 120.0).floor() * 8.0
        } else {
            18.0 + (sec - 1.0) * 18.0 + (self.dist_traveled / 100.0).floor() * 7.0
        };
        let cols = if self.sector == 1 {
            (2 + ((self.next_rand() as usize) % 2) + usize::from(self.dist_traveled > 180.0)).min(4)
        } else {
            (3 + ((self.next_rand() as usize) % 2) + usize::from(self.sector > 1)).min(6)
        };
        let rows = if self.sector == 1 {
            if self.dist_traveled > 240.0 { 2 } else { 1 }
        } else {
            (2 + (self.sector as usize / 2)).min(4)
        };
        let span = (1.0 + cols as f32 * 0.62).min(3.7);
        for ri in 0..rows {
            for ci in 0..cols {
                let x = if cols <= 1 {
                    0.0
                } else {
                    -span + (span * 2.0 * ci as f32) / (cols as f32 - 1.0) + (self.rand_f32() - 0.5) * 0.35
                };
                let rz = z - ri as f32 * 2.2 + (self.rand_f32() - 0.5) * 0.3;
                let p = self.rand_f32();
                let (kind, hp, speed) = if p < 0.16 {
                    (EnemyKind::SupplyBox, base_hp * 1.35, 2.0)
                } else if p < 0.28 && ri == rows - 1 && self.dist_traveled > 90.0 {
                    (EnemyKind::Drone, base_hp * 1.2, -1.6)
                } else if p < 0.42 && ri == 0 && self.dist_traveled > 60.0 {
                    (EnemyKind::Charger, base_hp * 0.85, 4.6)
                } else if p < 0.56 && (self.sector >= 2 || self.dist_traveled > 220.0) {
                    (EnemyKind::HeavyMech, base_hp * 2.4, 2.0)
                } else {
                    (EnemyKind::Spider, base_hp, 2.0)
                };
                self.enemies.push(EnemyUnit {
                    x,
                    z: rz,
                    hp,
                    max_hp: hp,
                    speed,
                    kind,
                    flash_timer: 0.0,
                    slow_timer: 0.0,
                });
            }
        }
    }

    fn spawn_volley(&mut self, weapon: GatefrontWeapon) {
        let rounds = self.current_bullets();
        let pellets = weapon.pellet_count()
            + if self.has_synergy(GatefrontSynergy::HiveBarrage) { 2 } else { 0 };
        let total = (rounds + pellets - 1).min(9);
        let gun_lv_mul = 1.0 + 0.14 * f32::from(self.gun_level.saturating_sub(1));
        let combo_mul = 1.0 + ((self.combo / 10).min(4) as f32) * 0.25;
        let ammo_dmg_mul = match self.ammo_kind {
            Some((GatefrontAmmo::Fire, r)) => 1.15 + r as f32 * 0.07,
            Some((GatefrontAmmo::Ice, _)) => 1.08,
            _ => 1.0,
        };
        let seeker_mul = if weapon.builtin_homing() && self.has_synergy(GatefrontSynergy::OrbitalSeeker) {
            1.25
        } else {
            1.0
        };
        let base_dmg = weapon.base_damage() * self.bonus_damage_mult * gun_lv_mul * combo_mul * ammo_dmg_mul * seeker_mul;
        let track_cone = if weapon.builtin_homing() {
            10.5
        } else if self.save.auto_aim {
            3.6
        } else {
            0.0
        };
        let track_rate = if weapon.builtin_homing() { 17.0 } else { 11.5 };
        let aim_vx = if !self.save.auto_aim {
            0.0
        } else if self.screen == GatefrontScreen::Boss {
            if let Some(boss) = &self.boss {
                if !boss.shield_broken {
                    if let Some(c) = boss
                        .shield_cores
                        .iter()
                        .filter(|c| c.hp > 0.0)
                        .min_by(|a, b| (a.x - self.squad_x).abs().total_cmp(&(b.x - self.squad_x).abs()))
                    {
                        ((c.x - self.squad_x) * 2.2).clamp(-6.5, 6.5)
                    } else {
                        0.0
                    }
                } else {
                    (0.0 - self.squad_x) * 1.8
                }
            } else {
                0.0
            }
        } else if let Some(best) = self
            .enemies
            .iter()
            .filter(|e| e.hp > 0.0 && e.z < SQUAD_Z - 1.0 && (e.x - self.squad_x).abs() <= track_cone)
            .min_by(|a, b| {
                let da = (SQUAD_Z - a.z) + (a.x - self.squad_x).abs() * 1.6;
                let db = (SQUAD_Z - b.z) + (b.x - self.squad_x).abs() * 1.6;
                da.total_cmp(&db)
            })
        {
            ((best.x - self.squad_x) * 2.2).clamp(-6.0, 6.0)
        } else {
            0.0
        };
        let opening_pierce = if self.gates_passed < 3 { 1 } else { 0 };
        let ammo_pierce = match self.ammo_kind {
            Some((GatefrontAmmo::Through, r)) => r.saturating_mul(2),
            _ => 0,
        };
        let syn_pierce = if self.has_synergy(GatefrontSynergy::PrismShear)
            || (weapon.builtin_homing() && self.has_synergy(GatefrontSynergy::OrbitalSeeker))
        {
            3
        } else {
            0
        };
        let pierce = weapon.base_pierce() + self.bonus_pierce + opening_pierce + ammo_pierce + syn_pierce;
        let is_arc = self.chain_bounces > 0
            || weapon.base_chain() > 0
            || matches!(self.ammo_kind, Some((GatefrontAmmo::Spark, _)));
        let homing = weapon.builtin_homing();
        let slow = weapon.builtin_slow() || matches!(self.ammo_kind, Some((GatefrontAmmo::Ice, _)));
        let explode_r = weapon.builtin_aoe().max(self.aoe_radius).max(
            if matches!(self.ammo_kind, Some((GatefrontAmmo::Fire, _))) { 2.0 } else { 0.0 },
        );
        let split_on_hit = matches!(self.ammo_kind, Some((GatefrontAmmo::Split, _)));
        let style = match self.ammo_kind {
            Some((GatefrontAmmo::Fire, _)) if weapon == GatefrontWeapon::FalconRifle => BulletStyle::Fire,
            Some((GatefrontAmmo::Ice, _)) if weapon == GatefrontWeapon::FalconRifle => BulletStyle::Ice,
            _ => weapon.color_kind(),
        };
        let span = (0.28 * total as f32).min(1.6);
        let vz = -weapon.bullet_speed() * self.bullet_speed_mult;
        for i in 0..total {
            let off = if total <= 1 {
                0.0
            } else {
                (i as f32 / (total - 1) as f32 - 0.5) * span
            };
            let prism_cross = if weapon == GatefrontWeapon::PrismTwin {
                if i % 2 == 0 { 1.4 } else { -1.4 }
            } else {
                0.0
            };
            self.bullets.push(Bullet {
                x: self.squad_x + off * 0.55,
                y: 1.05,
                z: SQUAD_Z - 1.0,
                vx: off * weapon.spread() * 8.0 + aim_vx + prism_cross,
                vz,
                damage: base_dmg,
                pierce,
                is_arc,
                homing,
                track_cone,
                track_rate,
                slow,
                explode_r,
                split_on_hit,
                style,
            });
        }
        if self.has_synergy(GatefrontSynergy::FalconTwinStorm) && self.volley_counter % 2 == 0 {
            for off in [-0.72_f32, 0.72] {
                self.bullets.push(Bullet {
                    x: self.squad_x + off,
                    y: 1.12,
                    z: SQUAD_Z - 1.0,
                    vx: aim_vx * 0.9,
                    vz: vz * 1.15,
                    damage: base_dmg * 1.2,
                    pierce: pierce.max(2),
                    is_arc: false,
                    homing,
                    track_cone,
                    track_rate,
                    slow,
                    explode_r,
                    split_on_hit: false,
                    style: BulletStyle::Arc,
                });
            }
        }
    }

    fn fire_fused_modules(&mut self) {
        if self.fused_modules.is_empty() {
            return;
        }
        let vc = self.volley_counter;
        let mods = self.fused_modules.clone();
        for (mi, m) in mods.iter().enumerate() {
            let cadence = (4u32.saturating_sub(u32::from(m.rank.min(3)))).max(2);
            if vc % cadence != 0 {
                continue;
            }
            let side = if mi % 2 == 0 { -0.88_f32 } else { 0.88_f32 };
            let ox = self.squad_x + side;
            let dmg = m.weapon.base_damage() * self.bonus_damage_mult * (0.45 + 0.14 * f32::from(m.rank));
            let vz = -m.weapon.bullet_speed() * self.bullet_speed_mult;
            let cnt = match m.weapon {
                GatefrontWeapon::RiftShotgun => 3,
                GatefrontWeapon::PrismTwin | GatefrontWeapon::ThunderCannon => 2,
                _ => 1,
            };
            for j in 0..cnt {
                let off = if cnt == 1 { 0.0 } else { (j as f32 / (cnt - 1) as f32 - 0.5) * 1.4 };
                self.bullets.push(Bullet {
                    x: ox + off * 0.25,
                    y: 1.38,
                    z: SQUAD_Z - 0.75,
                    vx: off * 2.1,
                    vz,
                    damage: dmg,
                    pierce: m.weapon.base_pierce(),
                    is_arc: m.weapon.base_chain() > 0,
                    homing: m.weapon.builtin_homing(),
                    track_cone: if m.weapon.builtin_homing() { 10.5 } else if self.save.auto_aim { 3.6 } else { 0.0 },
                    track_rate: if m.weapon.builtin_homing() { 17.0 } else { 11.5 },
                    slow: m.weapon.builtin_slow(),
                    explode_r: m.weapon.builtin_aoe(),
                    split_on_hit: false,
                    style: m.weapon.color_kind(),
                });
            }
        }
    }

    fn fire_soldier_volley(&mut self) {
        let soldiers = self.squad_count.saturating_sub(1).min(8) as usize;
        let rank = self.army_rank;
        let (style, dmg, pierce, slow, homing) = match rank {
            0..=1 => (BulletStyle::Falcon, 6.0, 1, false, false),
            2..=3 => (BulletStyle::Arc, 8.5, 1, false, false),
            4..=5 => (BulletStyle::Rail, 11.5, 3, false, false),
            _ => (BulletStyle::Glacier, 14.0, 4, true, rank >= 7),
        };
        let total_dmg = dmg * self.bonus_damage_mult * (1.0 + f32::from(rank) * 0.12);
        let fire_cnt = soldiers.min(4);
        for i in 0..fire_cnt {
            let side = if i % 2 == 0 { -1.0_f32 } else { 1.0_f32 };
            let col = (i / 2 + 1) as f32;
            let sx = self.squad_x + side * (0.95 + col * 0.45);
            self.bullets.push(Bullet {
                x: sx,
                y: 0.92,
                z: SQUAD_Z + 0.5,
                vx: 0.0,
                vz: -32.0,
                damage: total_dmg,
                pierce,
                is_arc: rank >= 2 && rank <= 3,
                homing,
                track_cone: if homing { 10.5 } else if self.save.auto_aim { 3.6 } else { 0.0 },
                track_rate: if homing { 17.0 } else { 11.5 },
                slow,
                explode_r: 0.0,
                split_on_hit: false,
                style,
            });
        }
    }

    fn tick_bullets(&mut self, dt: f32) {
        let max_range_z = SQUAD_Z - (self.active_weapon.range() + self.range_bonus) * 1.4;
        let bullets = std::mem::take(&mut self.bullets);
        let mut keep = Vec::with_capacity(bullets.len());
        let mut new_explosions = Vec::new();
        let mut new_sparks: Vec<(f32, f32, f32, SparkKind, usize)> = Vec::new();
        let mut new_waves: Vec<(f32, f32, f32, f32, ShockwaveTone, f32)> = Vec::new();
        let mut new_popups: Vec<(String, f32, f32, f32, PopupTone, bool)> = Vec::new();
        let mut new_sfx: Vec<GatefrontSfx> = Vec::new();
        let mut new_arcs: Vec<LightningArc> = Vec::new();
        let mut killed: Vec<(bool, bool, bool, f32, f32)> = Vec::new();
        let mut boss_dmg_accum = 0.0_f32;
        let mut flipped_gate = false;
        let mut rng = self.rng_state;
        let mut next_u = || {
            rng = rng.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (rng >> 32) as f32 / u32::MAX as f32
        };
        let aoe_r = self.aoe_radius;
        let chain_on = self.chain_bounces > 0 || self.active_weapon.base_chain() > 0;

        let mut split_spawns: Vec<Bullet> = Vec::new();
        let mut barrier_broken: Vec<(f32, f32)> = Vec::new();
        let has_frostfire = self.has_synergy(GatefrontSynergy::FrostfireShatter);
        let has_prism = self.has_synergy(GatefrontSynergy::PrismShear);
        let has_cluster = self.has_synergy(GatefrontSynergy::ClusterStar);
        let has_storm_frost = self.has_synergy(GatefrontSynergy::StormFrost);
        let has_overload = self.has_synergy(GatefrontSynergy::OverloadGatling);
        let eff_crit_chance = (self.crit_chance + if has_overload { 0.25 } else { 0.0 }).min(0.95);
        let mut crit_oc_add = 0.0_f32;
        let crit_mult = if matches!(self.ammo_kind, Some((GatefrontAmmo::Core, _))) {
            2.1
        } else {
            1.8
        };

        for mut b in bullets {
            if b.track_cone > 0.0 || b.homing {
                let cone = if b.homing { b.track_cone.max(10.5) } else { b.track_cone };
                let rate = if b.homing { b.track_rate.max(17.0) } else { b.track_rate };
                let target: Option<(f32, f32)> = if self.screen == GatefrontScreen::Boss {
                    self.boss.as_ref().and_then(|bs| {
                        if !bs.shield_broken {
                            bs.shield_cores
                                .iter()
                                .filter(|c| c.hp > 0.0 && (c.x - b.x).abs() <= cone.max(5.5))
                                .min_by(|a, c| (a.x - b.x).abs().total_cmp(&(c.x - b.x).abs()))
                                .map(|c| (c.x, BOSS_Z + 2.1))
                        } else {
                            Some((0.0, BOSS_Z))
                        }
                    })
                } else {
                    let best_en = self
                        .enemies
                        .iter()
                        .filter(|e| e.hp > 0.0 && e.z < b.z && e.z > b.z - 22.0 && (e.x - b.x).abs() <= cone)
                        .min_by(|a, c| {
                            let da = (b.z - a.z) + (a.x - b.x).abs() * 1.6;
                            let db = (b.z - c.z) + (c.x - b.x).abs() * 1.6;
                            da.total_cmp(&db)
                        })
                        .map(|e| (e.x, e.z));
                    best_en.or_else(|| {
                        let mut best_g: Option<(f32, f32, f32)> = None;
                        for g in &self.gates {
                            if g.resolved || g.is_floor || g.z >= b.z || g.z < b.z - 18.0 {
                                continue;
                            }
                            for (cx, p) in [(-2.55_f32, &g.left), (2.55_f32, &g.right)] {
                                if !p.is_blue() && (cx - b.x).abs() <= cone {
                                    let sc = (b.z - g.z) + (cx - b.x).abs() * 1.4;
                                    if best_g.is_none_or(|(_, _, prev)| sc < prev) {
                                        best_g = Some((cx, g.z, sc));
                                    }
                                }
                            }
                        }
                        best_g.map(|(x, z, _)| (x, z))
                    })
                };
                if let Some((tx, tz)) = target {
                    let dz = (b.z - tz).max(0.5);
                    let t_hit = (dz / b.vz.abs().max(10.0)).clamp(0.08, 0.75);
                    let desired_vx = ((tx - b.x) / t_hit).clamp(-16.0, 16.0);
                    b.vx += (desired_vx - b.vx) * (dt * rate).min(1.0);
                }
            }
            b.x += b.vx * dt;
            b.z += b.vz * dt;
            if b.z < max_range_z || b.z > 12.0 || b.x.abs() > 7.5 {
                continue;
            }
            let mut consumed = false;

            // Gate flipping
            for g in &mut self.gates {
                if !g.resolved && !g.is_floor && (b.z - g.z).abs() < 0.85 {
                    let panel = if b.x < 0.0 { &mut g.left } else { &mut g.right };
                    if !panel.is_blue() {
                        new_sparks.push((b.x, 1.35, g.z, SparkKind::Red, 2));
                        if new_sfx.len() < 3 {
                            new_sfx.push(GatefrontSfx::Hit);
                        }
                        if panel.register_hit() {
                            flipped_gate = true;
                            let cx = if b.x < 0.0 { -2.6 } else { 2.6 };
                            let txt = format!("翻转成功 {}!", panel.big_value_text());
                            new_popups.push((txt, cx, 2.75, g.z, PopupTone::Green, true));
                            new_waves.push((cx, 0.16, g.z, 2.8, ShockwaveTone::Green, 0.36));
                            new_explosions.push(ExplosionFx { x: cx, y: 2.0, z: g.z, age: 0.0, duration: 0.45, max_radius: 1.8 });
                        }
                        consumed = true;
                        break;
                    } else if panel.hits < panel.flip_hits_needed {
                        panel.hits = (panel.hits + 1).min(panel.flip_hits_needed);
                    }
                }
            }

            // Road Barriers (shoot to shatter for +120 score & +6% air charge!)
            if !consumed && self.screen == GatefrontScreen::Battle {
                for br in &mut self.barriers {
                    if br.hp > 0.0 && (b.z - br.z).abs() < 0.85 && (b.x - br.x).abs() < br.half_w + 0.3 {
                        br.hp -= b.damage;
                        br.flash = 0.10;
                        new_sparks.push((b.x, 0.9, br.z, SparkKind::Gold, 2));
                        if br.hp <= 0.0 {
                            barrier_broken.push((br.x, br.z));
                            new_explosions.push(ExplosionFx { x: br.x, y: 0.9, z: br.z, age: 0.0, duration: 0.42, max_radius: 1.6 });
                            new_waves.push((br.x, 0.16, br.z, 2.2, ShockwaveTone::Orange, 0.3));
                            new_popups.push(("破障 +120".into(), br.x, 2.0, br.z, PopupTone::Gold, false));
                        }
                        if b.pierce > 1 {
                            b.pierce -= 1;
                        } else {
                            consumed = true;
                            break;
                        }
                    }
                }
            }

            // Enemies
            if !consumed {
                let mut chain_hit: Option<(usize, f32, f32, f32)> = None;
                let mut aoe_hit: Option<(usize, f32, f32, f32, f32)> = None;
                for (ei, e) in self.enemies.iter_mut().enumerate() {
                    if e.hp <= 0.0 {
                        continue;
                    }
                    let hit_r = if e.kind == EnemyKind::HeavyMech { 1.15 } else { 0.90 };
                    if (b.x - e.x).abs() < hit_r && (b.z - e.z).abs() < 1.15 {
                        let is_crit = next_u() < eff_crit_chance;
                        if is_crit && has_overload {
                            crit_oc_add += 0.15;
                        }
                        let ice_bonus = if e.slow_timer > 0.0 {
                            if has_frostfire { 2.0 } else { 1.15 }
                        } else {
                            1.0
                        };
                        let heavy_bonus = if has_prism && e.kind == EnemyKind::HeavyMech { 1.35 } else { 1.0 };
                        let dmg = (if is_crit { b.damage * crit_mult } else { b.damage }) * ice_bonus * heavy_bonus;
                        let was_shielded = e.kind == EnemyKind::HeavyMech && e.hp > e.max_hp * 0.5;
                        let triggered_shatter = has_frostfire && e.slow_timer > 0.0;
                        e.hp -= dmg;
                        e.flash_timer = 0.08;
                        if b.slow {
                            e.slow_timer = e.slow_timer.max(2.6);
                        }
                        new_sparks.push((b.x, 0.85, e.z, if b.slow { SparkKind::Cyan } else { SparkKind::Gold }, if is_crit { 4 } else { 2 }));
                        if new_sfx.len() < 3 {
                            new_sfx.push(if was_shielded { GatefrontSfx::Clang } else { GatefrontSfx::Hit });
                        }
                        if is_crit && next_u() < 0.40 && new_popups.len() < 3 {
                            new_popups.push((format!("暴击 {}", dmg.round() as u32), e.x, 1.55, e.z, PopupTone::Gold, false));
                        }
                        let eff_aoe = aoe_r.max(b.explode_r).max(if triggered_shatter { 2.4 } else { 0.0 });
                        if eff_aoe > 0.0 {
                            aoe_hit = Some((ei, e.x, e.z, dmg * 0.55, eff_aoe));
                        }
                        if has_cluster && eff_aoe > 0.0 && split_spawns.len() < 24 {
                            for svx in [-6.5_f32, -3.2, 3.2, 6.5] {
                                split_spawns.push(Bullet {
                                    x: e.x,
                                    y: 1.0,
                                    z: e.z - 0.5,
                                    vx: svx,
                                    vz: -28.0,
                                    damage: dmg * 0.42,
                                    pierce: 1,
                                    is_arc: false,
                                    homing: false,
                                    track_cone: 3.6,
                                    track_rate: 11.5,
                                    slow: false,
                                    explode_r: 0.0,
                                    split_on_hit: false,
                                    style: BulletStyle::Fire,
                                });
                            }
                        }
                        if chain_on || b.is_arc || has_storm_frost {
                            chain_hit = Some((ei, e.x, e.z, dmg * 0.55));
                        }
                        if b.split_on_hit && split_spawns.len() < 16 {
                            for svx in [-5.5_f32, 5.5_f32] {
                                split_spawns.push(Bullet {
                                    x: e.x,
                                    y: 1.0,
                                    z: e.z - 0.5,
                                    vx: svx,
                                    vz: -26.0,
                                    damage: dmg * 0.45,
                                    pierce: 1,
                                    is_arc: false,
                                    homing: false,
                                    track_cone: 3.6,
                                    track_rate: 11.5,
                                    slow: b.slow,
                                    explode_r: 0.0,
                                    split_on_hit: false,
                                    style: b.style,
                                });
                            }
                        }
                        if e.hp <= 0.0 {
                            killed.push((e.kind == EnemyKind::SupplyBox, e.kind == EnemyKind::HeavyMech, e.kind == EnemyKind::Drone, e.x, e.z));
                            new_explosions.push(ExplosionFx {
                                x: e.x,
                                y: 0.85,
                                z: e.z,
                                age: 0.0,
                                duration: 0.36,
                                max_radius: if e.kind == EnemyKind::HeavyMech { 1.65 } else { 1.2 },
                            });
                            new_waves.push((
                                e.x,
                                0.14,
                                e.z,
                                if e.kind == EnemyKind::HeavyMech { 2.4 } else { 1.6 },
                                if b.slow { ShockwaveTone::Cyan } else { ShockwaveTone::Gold },
                                0.28,
                            ));
                        }
                        if b.pierce > 1 {
                            b.pierce -= 1;
                        } else {
                            consumed = true;
                            break;
                        }
                    }
                }
                if let Some((src_i, ax, az, splash, rad)) = aoe_hit {
                    new_waves.push((ax, 0.14, az, rad, ShockwaveTone::Orange, 0.24));
                    for (oi, o) in self.enemies.iter_mut().enumerate() {
                        if oi != src_i && o.hp > 0.0 && (o.x - ax).hypot(o.z - az) < rad {
                            o.hp -= splash;
                            o.flash_timer = 0.06;
                            if o.hp <= 0.0 {
                                killed.push((o.kind == EnemyKind::SupplyBox, o.kind == EnemyKind::HeavyMech, o.kind == EnemyKind::Drone, o.x, o.z));
                            }
                        }
                    }
                }
                if let Some((src_i, sx, sz, arc_dmg)) = chain_hit {
                    let max_jumps = if has_storm_frost { 3usize } else { 1usize };
                    let mut targets = Vec::new();
                    for (i, o) in self.enemies.iter().enumerate() {
                        if i != src_i && o.hp > 0.0 && (o.x - sx).hypot(o.z - sz) < 5.0 {
                            targets.push((i, o.x, o.z));
                            if targets.len() >= max_jumps {
                                break;
                            }
                        }
                    }
                    for (ti, tx, tz) in targets {
                        self.enemies[ti].hp -= arc_dmg;
                        self.enemies[ti].flash_timer = 0.08;
                        if has_storm_frost {
                            self.enemies[ti].slow_timer = self.enemies[ti].slow_timer.max(2.6);
                        }
                        new_arcs.push(LightningArc { x1: sx, z1: sz, x2: tx, z2: tz, life: 0.14 });
                        if self.enemies[ti].hp <= 0.0 {
                            let o = &self.enemies[ti];
                            killed.push((o.kind == EnemyKind::SupplyBox, o.kind == EnemyKind::HeavyMech, o.kind == EnemyKind::Drone, o.x, o.z));
                        }
                    }
                }
            }

            // Boss orbiting shield cores & weakpoints
            if !consumed && self.screen == GatefrontScreen::Boss {
                if let Some(boss) = self.boss.as_mut() {
                    if b.z <= BOSS_Z + 2.8 && b.z >= BOSS_Z - 2.6 && b.x.abs() <= 4.35 {
                        let is_crit = next_u() < self.crit_chance;
                        let mut dmg = if is_crit { b.damage * crit_mult } else { b.damage };
                        if !boss.shield_broken && boss.shield_cores.iter().any(|c| c.hp > 0.0) {
                            if let Some(ci) = boss
                                .shield_cores
                                .iter()
                                .enumerate()
                                .filter(|(_, c)| c.hp > 0.0 && (b.x - c.x).abs() < 1.15)
                                .min_by(|(_, a), (_, c)| (b.x - a.x).abs().total_cmp(&(b.x - c.x).abs()))
                                .map(|(i, _)| i)
                            {
                                let core_dmg = dmg * 1.47;
                                boss.shield_cores[ci].hp = (boss.shield_cores[ci].hp - core_dmg).max(0.0);
                                boss.shield_cores[ci].flash = 0.12;
                                dmg *= 0.35;
                                new_sparks.push((boss.shield_cores[ci].x, 2.8, BOSS_Z + 2.0, SparkKind::Gold, 4));
                            } else {
                                // Off-axis: reduced Boss dmg, redirect 0.26x to nearest live core
                                if let Some(ci) = boss
                                    .shield_cores
                                    .iter()
                                    .enumerate()
                                    .filter(|(_, c)| c.hp > 0.0)
                                    .min_by(|(_, a), (_, c)| (b.x - a.x).abs().total_cmp(&(b.x - c.x).abs()))
                                    .map(|(i, _)| i)
                                {
                                    boss.shield_cores[ci].hp = (boss.shield_cores[ci].hp - dmg * 0.26).max(0.0);
                                    boss.shield_cores[ci].flash = 0.08;
                                }
                                dmg *= 0.36;
                                new_sparks.push((b.x, 3.0, BOSS_Z + 1.8, SparkKind::Cyan, 2));
                            }
                            if boss.shield_cores.iter().all(|c| c.hp <= 0.0) {
                                boss.shield_broken = true;
                                new_popups.push(("护盾击破! 全力输出!".into(), 0.0, 5.2, BOSS_Z + 1.5, PopupTone::Gold, true));
                                new_waves.push((0.0, 3.0, BOSS_Z + 1.5, 4.6, ShockwaveTone::Cyan, 0.55));
                                new_explosions.push(ExplosionFx { x: 0.0, y: 3.2, z: BOSS_Z + 1.8, age: 0.0, duration: 0.75, max_radius: 3.2 });
                            }
                        } else {
                            if b.x < -1.5 && boss.left_turret_hp > 0.0 {
                                boss.left_turret_hp = (boss.left_turret_hp - dmg).max(0.0);
                                boss.left_flash = 0.10;
                                dmg *= 1.35;
                                if boss.left_turret_hp <= 0.0 {
                                    new_popups.push(("左炮台摧毁!".into(), -2.3, 6.2, BOSS_Z, PopupTone::Gold, true));
                                    new_explosions.push(ExplosionFx { x: -2.3, y: 5.8, z: BOSS_Z, age: 0.0, duration: 0.75, max_radius: 2.2 });
                                }
                            } else if b.x > 1.5 && boss.right_turret_hp > 0.0 {
                                boss.right_turret_hp = (boss.right_turret_hp - dmg).max(0.0);
                                boss.right_flash = 0.10;
                                dmg *= 1.35;
                                if boss.right_turret_hp <= 0.0 {
                                    new_popups.push(("右炮台摧毁!".into(), 2.3, 6.2, BOSS_Z, PopupTone::Gold, true));
                                    new_explosions.push(ExplosionFx { x: 2.3, y: 5.8, z: BOSS_Z, age: 0.0, duration: 0.75, max_radius: 2.2 });
                                }
                            }
                            new_sparks.push((b.x, 3.3, BOSS_Z + 1.2, if is_crit { SparkKind::Gold } else { SparkKind::Cyan }, 3));
                        }
                        boss_dmg_accum += dmg;
                        if new_sfx.len() < 3 {
                            new_sfx.push(GatefrontSfx::Hit);
                        }
                        consumed = true;
                    }
                }
            }

            if !consumed {
                keep.push(b);
            }
        }
        keep.extend(split_spawns);
        self.rng_state = rng;
        self.bullets = keep;
        self.explosions.extend(new_explosions);
        self.arcs.extend(new_arcs);
        for (x, y, z, kind, n) in new_sparks {
            self.spawn_sparks(x, y, z, kind, n);
        }
        for (x, y, z, rad, col, dur) in new_waves {
            self.spawn_shockwave(x, y, z, rad, col, dur);
        }
        for (txt, x, y, z, tone, big) in new_popups {
            self.push_popup(txt, x, y, z, tone, big);
        }
        for sx in new_sfx {
            self.push_sfx(sx);
        }
        self.enemies.retain(|e| e.hp > 0.0);
        if flipped_gate {
            self.push_sfx(GatefrontSfx::Flip);
            self.set_hint("红门翻转成功！获得青绿增益门", 2.0);
        }
        for (sup, hvy, drn, ex, ez) in killed {
            self.record_kill(sup, hvy, drn, ex, ez);
        }
        if crit_oc_add > 0.0 {
            self.overdrive_timer = (self.overdrive_timer + crit_oc_add).min(6.0);
        }
        if !barrier_broken.is_empty() {
            let cnt = barrier_broken.len() as u32;
            self.score += 120 * cnt;
            self.airstrike_charge = (self.airstrike_charge + 6.0 * cnt as f32).min(100.0);
            self.barriers.retain(|br| br.hp > 0.0);
        }
        if boss_dmg_accum > 0.0 {
            let boss_mul = if has_prism { 1.35 } else { 1.0 };
            self.damage_boss(boss_dmg_accum * boss_mul, false);
        }
    }

    fn tick_gates(&mut self, dt: f32, fwd_speed: f32) {
        let mag_pad = if self.magnet_bonus > 0.0 { 0.55 } else { 0.0 };
        let mut applied: Vec<(GateEffect, bool, f32)> = Vec::new();
        for g in &mut self.gates {
            g.z += fwd_speed * dt;
            if !g.resolved && g.z >= SQUAD_Z - 0.15 {
                g.resolved = true;
                let left_in = self.squad_x < mag_pad;
                let lane_cx = if left_in { -2.55 } else { 2.55 };
                let chosen = if left_in { &g.left } else { &g.right };
                applied.push((chosen.effect, chosen.is_blue(), lane_cx));
            }
        }
        for (eff, positive, lane_cx) in applied {
            let prev_passed = self.gates_passed;
            self.gates_passed = self.gates_passed.saturating_add(1);
            if !positive {
                self.push_sfx(GatefrontSfx::Bad);
                match eff {
                    GateEffect::Add(v) => {
                        self.squad_count = self.squad_count.saturating_sub(v.unsigned_abs()).max(1);
                        self.push_popup(format!("士兵 {v}"), self.squad_x, 2.3, SQUAD_Z - 0.5, PopupTone::Red, false);
                    }
                    GateEffect::DamageBoost(v) => {
                        self.bonus_damage_mult = (self.bonus_damage_mult + v as f32 / 100.0).max(0.7);
                        self.push_popup(format!("威力 {v}%"), self.squad_x, 2.3, SQUAD_Z - 0.5, PopupTone::Red, false);
                    }
                    GateEffect::BulletDivide(d) => {
                        let cur = self.current_bullets().max(1);
                        let next = (cur / d.max(2)).max(1);
                        self.bonus_pellets = next.saturating_sub(1);
                        self.push_popup(format!("子弹 ÷{d}"), self.squad_x, 2.3, SQUAD_Z - 0.5, PopupTone::Red, false);
                    }
                    _ => {}
                }
                self.set_hint("触碰减益门！下次先对准射击逆转", 1.8);
                continue;
            }
            self.push_sfx(GatefrontSfx::Gate);
            self.score += (120.0 * (1.0 + self.magnet_bonus)).round() as u32;
            self.pending_merits += 1;
            self.combo += 1;
            self.combo_timer = 3.0;
            // Opening Empowerment: first 3 non-red gates trigger Overdrive + Air charge!
            if prev_passed < 3 {
                let oc_dur = if prev_passed == 0 { 5.4 } else { 3.7 };
                self.overdrive_timer = self.overdrive_timer.max(oc_dur);
                self.airstrike_charge = (self.airstrike_charge + 9.0).min(100.0);
            }
            // Perfect Center Pass bonus
            if (self.squad_x - lane_cx).abs() <= 0.89 {
                self.score += 100;
                self.airstrike_charge = (self.airstrike_charge + 7.0).min(100.0);
                self.push_popup("精准 +100", self.squad_x, 3.05, SQUAD_Z - 0.6, PopupTone::Gold, false);
            }
            self.spawn_shockwave(self.squad_x, 0.14, SQUAD_Z, 2.2, ShockwaveTone::Green, 0.35);
            match eff {
                GateEffect::Multiply(m) => {
                    let add = self.squad_count.saturating_mul(m.saturating_sub(1));
                    self.add_soldiers(add);
                    self.push_popup(format!("兵力 ×{m}!"), self.squad_x, 2.4, SQUAD_Z - 0.5, PopupTone::Cyan, true);
                    self.set_hint(format!("精准过门：兵力 ×{m} · 积分 +1"), 1.8);
                }
                GateEffect::Add(v) => {
                    self.add_soldiers(v.max(0) as u32);
                    self.push_popup(format!("士兵 +{v}"), self.squad_x, 2.3, SQUAD_Z - 0.5, PopupTone::Cyan, false);
                    self.set_hint(format!("精准过门：士兵 +{v} · 积分 +1"), 1.8);
                }
                GateEffect::FireRateBoost => {
                    self.overdrive_timer = self.overdrive_timer.max(3.2);
                    self.bonus_fire_rate += 0.20;
                    self.push_popup("射速 +20%", self.squad_x, 2.3, SQUAD_Z - 0.5, PopupTone::Gold, false);
                    self.set_hint("精准过门：射速 +20% · 积分 +1", 1.8);
                }
                GateEffect::BulletAdd(b) => {
                    self.bonus_pellets = (self.bonus_pellets + b).min(5);
                    self.push_popup(format!("子弹 +{b}"), self.squad_x, 2.3, SQUAD_Z - 0.5, PopupTone::Green, false);
                    self.set_hint(format!("精准过门：子弹 +{b} · 积分 +1"), 1.8);
                }
                GateEffect::BulletMultiply(m) => {
                    let cur = self.current_bullets();
                    self.bonus_pellets = (cur.saturating_mul(m)).saturating_sub(1).min(5);
                    self.push_popup(format!("子弹 ×{m}!"), self.squad_x, 2.4, SQUAD_Z - 0.5, PopupTone::Green, true);
                    self.set_hint(format!("红门逆转奖励：子弹 ×{m}!"), 2.0);
                }
                GateEffect::DamageBoost(v) => {
                    self.bonus_damage_mult += v as f32 / 100.0;
                    self.push_popup(format!("威力 +{v}%"), self.squad_x, 2.3, SQUAD_Z - 0.5, PopupTone::Orange, false);
                    self.set_hint(format!("精准过门：威力 +{v}% · 积分 +1"), 1.8);
                }
                GateEffect::MaxHpBoost(v) => {
                    self.max_hp += v as f32;
                    self.hp = (self.hp + v as f32).min(self.max_hp);
                    self.push_popup(format!("生命 +{v}"), self.squad_x, 2.3, SQUAD_Z - 0.5, PopupTone::Green, false);
                    self.set_hint(format!("精准过门：生命 +{v} · 积分 +1"), 1.8);
                }
                GateEffect::ArmorAdd(v) => {
                    self.armor_pips = (self.armor_pips + v).min(6);
                    self.push_popup(format!("护甲 +{v}"), self.squad_x, 2.3, SQUAD_Z - 0.5, PopupTone::Cyan, false);
                    self.set_hint(format!("精准过门：护甲 +{v} · 积分 +1"), 1.8);
                }
                GateEffect::AirstrikeAdd(v) => {
                    self.airstrike_charge = (self.airstrike_charge + v as f32).min(100.0);
                    self.push_popup(format!("充能 +{v}%"), self.squad_x, 2.3, SQUAD_Z - 0.5, PopupTone::Gold, false);
                    self.set_hint(format!("精准过门：空袭充能 +{v}% · 积分 +1"), 1.8);
                }
                GateEffect::WeaponChoice(w) => {
                    self.apply_weapon_choice(w);
                }
                GateEffect::AmmoChoice(a) => {
                    self.apply_ammo_choice(a);
                }
                GateEffect::SummonChoice(k) => {
                    self.spawn_summon(k);
                }
                GateEffect::BulletDivide(_) => {}
            }
        }
        self.gates.retain(|g| g.z < SQUAD_Z + 8.0);
    }

    fn tick_enemies(&mut self, dt: f32, fwd_speed: f32) {
        self.drone_orb_timer -= dt;
        let fire_drone = if self.drone_orb_timer <= 0.0 {
            self.drone_orb_timer = 2.6;
            true
        } else {
            false
        };
        let enemies = std::mem::take(&mut self.enemies);
        let mut keep = Vec::with_capacity(enemies.len());
        let mut new_orbs = Vec::new();
        let mut dodged_charger = false;
        let mut hit_amt = 0.0_f32;
        let mut breach_hit = false;
        let mut breach_msg: Option<&'static str> = None;

        for mut e in enemies {
            e.slow_timer = (e.slow_timer - dt).max(0.0);
            let slow_mul = if e.slow_timer > 0.0 { 0.55 } else { 1.0 };
            let spd = ((fwd_speed + e.speed) * slow_mul).max(1.2);
            e.z += spd * dt;
            e.flash_timer = (e.flash_timer - dt).max(0.0);
            if fire_drone && e.kind == EnemyKind::Drone && e.z > -26.0 && e.z < -4.0 {
                new_orbs.push(EnemyOrb {
                    x: e.x,
                    z: e.z + 0.6,
                    vx: (self.squad_x - e.x) * 0.15,
                    vz: 10.5,
                });
            }
            if e.z >= SQUAD_Z - 0.35 && (e.x - self.squad_x).abs() < 0.95 && e.z < SQUAD_Z + 0.6 {
                let raw = if e.kind == EnemyKind::HeavyMech { 24.0 } else { 14.0 };
                let sec_mul = if self.sector == 1 { 0.80 } else if self.sector == 2 { 0.90 } else { 1.0 };
                hit_amt = hit_amt.max(raw * sec_mul);
                self.explosions.push(ExplosionFx { x: e.x, y: 0.7, z: e.z, age: 0.0, duration: 0.32, max_radius: 1.0 });
                continue;
            }
            if e.z >= SQUAD_Z + 0.6 {
                let dist = (e.x - self.squad_x).abs();
                if e.kind == EnemyKind::Charger && dist < 2.4 {
                    dodged_charger = true;
                }
                if e.x < 0.0 {
                    self.left_breach += 1;
                    if self.left_breach >= 10 {
                        self.left_breach = 0;
                        breach_hit = true;
                        breach_msg = Some("左路突破！受到防线冲击");
                    }
                } else {
                    self.right_breach += 1;
                    if self.right_breach >= 10 {
                        self.right_breach = 0;
                        breach_hit = true;
                        breach_msg = Some("右路突破！受到防线冲击");
                    }
                }
                continue;
            }
            keep.push(e);
        }
        self.enemies = keep;
        self.enemy_orbs.extend(new_orbs);
        if hit_amt > 0.0 {
            self.apply_squad_hit(hit_amt);
        }
        if dodged_charger {
            self.trigger_extreme_dodge("极限闪避突击兽 +250");
        }
        if breach_hit {
            self.apply_squad_hit(22.0);
            if let Some(msg) = breach_msg {
                self.set_hint(msg, 2.0);
            }
        }
    }

    fn tick_enemy_orbs(&mut self, dt: f32) {
        let orbs = std::mem::take(&mut self.enemy_orbs);
        let mut keep = Vec::with_capacity(orbs.len());
        let mut hit = false;
        for mut o in orbs {
            o.x += o.vx * dt;
            o.z += o.vz * dt;
            if (o.z - SQUAD_Z).abs() < 0.7 && (o.x - self.squad_x).abs() < 0.9 {
                hit = true;
                continue;
            }
            if o.z < SQUAD_Z + 3.0 {
                keep.push(o);
            }
        }
        self.enemy_orbs = keep;
        if hit {
            self.apply_squad_hit(14.0);
        }
    }

    fn tick_hazards(&mut self, dt: f32) {
        let hazards = std::mem::take(&mut self.hazards);
        let mut keep = Vec::with_capacity(hazards.len());
        let mut hit_dmg = 0.0_f32;
        let mut dodged = false;
        for mut h in hazards {
            h.timer -= dt;
            if h.timer <= 0.0 {
                let dist = (self.squad_x - h.x).abs();
                if dist < h.radius {
                    hit_dmg = hit_dmg.max(22.0);
                    self.screen_shake = 0.30;
                } else if dist < h.radius + 1.85 && !h.dodged_awarded {
                    dodged = true;
                }
                self.explosions.push(ExplosionFx { x: h.x, y: 0.4, z: h.z, age: 0.0, duration: 0.55, max_radius: 2.2 });
                self.spawn_shockwave(h.x, 0.14, h.z, 2.6, ShockwaveTone::Orange, 0.35);
                continue;
            }
            keep.push(h);
        }
        self.hazards = keep;
        if hit_dmg > 0.0 {
            self.apply_squad_hit(hit_dmg);
        } else if dodged {
            self.trigger_extreme_dodge("极限闪避 +250");
        }
    }

    fn tick_boss(&mut self, dt: f32) {
        let mut hit_squad = false;
        let mut dodged_laser = false;
        let mut spawn_mortar = false;
        let mut spawn_escort = false;
        let mut smoke_pos: Option<f32> = None;
        let lane_roll = self.next_rand();

        if let Some(boss) = self.boss.as_mut() {
            boss.hit_flash = (boss.hit_flash - dt).max(0.0);
            boss.left_flash = (boss.left_flash - dt).max(0.0);
            boss.right_flash = (boss.right_flash - dt).max(0.0);
            boss.core_pulse += dt * 4.2;
            for c in &mut boss.shield_cores {
                c.angle += dt * 1.15;
                c.x = c.angle.sin() * 3.1;
                c.flash = (c.flash - dt).max(0.0);
            }

            let enrage = if boss.hp_ratio() < 0.4 { 1.35 } else { 1.0 };
            if (boss.left_turret_hp <= 0.0 || boss.right_turret_hp <= 0.0) && (lane_roll % 7 == 0) {
                smoke_pos = Some(if boss.left_turret_hp <= 0.0 { -2.28 } else { 2.28 });
            }

            let lane_x = boss.laser_lane as f32 * 2.35;
            boss.laser_timer -= dt * enrage;
            match boss.laser_phase {
                BossLaserPhase::Idle => {
                    if boss.laser_timer <= 0.0 {
                        boss.laser_lane = [-1_i8, 0, 1][(lane_roll as usize) % 3];
                        boss.laser_phase = BossLaserPhase::Telegraph(0);
                        boss.laser_timer = 1.65;
                    }
                }
                BossLaserPhase::Telegraph(_) => {
                    if boss.laser_timer <= 0.0 {
                        boss.laser_phase = BossLaserPhase::Firing;
                        boss.laser_timer = 1.55;
                        let dist = (self.squad_x - lane_x).abs();
                        if dist < 1.25 {
                            hit_squad = true;
                        } else if dist < 2.45 {
                            dodged_laser = true;
                        }
                    }
                }
                BossLaserPhase::Firing => {
                    if boss.laser_timer <= 0.0 {
                        boss.laser_phase = BossLaserPhase::Idle;
                        boss.laser_timer = 2.1;
                    }
                }
            }

            if boss.variant >= 1 {
                boss.mortar_timer -= dt * enrage;
                if boss.mortar_timer <= 0.0 {
                    boss.mortar_timer = if boss.variant >= 2 { 2.4 } else { 3.2 };
                    spawn_mortar = true;
                }
            }
            boss.escort_timer -= dt;
            if boss.escort_timer <= 0.0 {
                boss.escort_timer = 7.5;
                spawn_escort = true;
            }
        }
        if let Some(sx) = smoke_pos {
            if self.sparks.len() < 84 {
                let svx = (self.rand_f32() - 0.5) * 0.6;
                self.sparks.push(SparkParticle {
                    x: sx,
                    y: 6.1,
                    z: BOSS_Z,
                    vx: svx,
                    vy: 2.2,
                    vz: 0.0,
                    size: 0.34,
                    kind: SparkKind::Smoke,
                    life: 0.75,
                    max_life: 0.75,
                    grav: -1.5,
                });
            }
        }
        if spawn_mortar {
            let mx = (self.squad_x + (self.rand_f32() - 0.5) * 1.4).clamp(-3.6, 3.6);
            self.hazards.push(HazardRing {
                x: mx,
                z: SQUAD_Z,
                radius: 1.55,
                timer: 1.55,
                max_timer: 1.55,
                dodged_awarded: false,
            });
        }
        if spawn_escort && self.enemies.len() < 12 {
            for sx in [-2.5_f32, 2.5] {
                self.enemies.push(EnemyUnit {
                    x: sx,
                    z: BOSS_Z + 3.0,
                    hp: 28.0,
                    max_hp: 28.0,
                    speed: 3.5,
                    kind: EnemyKind::Spider,
                    flash_timer: 0.0,
                    slow_timer: 0.0,
                });
            }
        }
        if dodged_laser {
            self.trigger_extreme_dodge("极限闪避激光 +250");
        }
        if hit_squad {
            self.apply_squad_hit(26.0);
        }
    }

    fn tick_explosions(&mut self, dt: f32) {
        for fx in &mut self.explosions {
            fx.age += dt;
        }
        self.explosions.retain(|fx| fx.age < fx.duration);
    }

    /// Clean `armor_pips + hp` damage model matching `engine.js` (no hidden shield_hp).
    pub fn apply_squad_hit(&mut self, amount: f32) {
        if self.armor_pips > 0 {
            self.armor_pips -= 1;
            self.screen_shake = 0.28;
            self.hurt_flash = 0.52;
            self.push_popup("护盾抵伤!", self.squad_x, 2.2, SQUAD_Z, PopupTone::Cyan, false);
            self.push_sfx(GatefrontSfx::Clang);
            if self.shield_burst {
                self.spawn_shockwave(self.squad_x, 0.2, SQUAD_Z, 5.8, ShockwaveTone::Cyan, 0.45);
                let cleared: Vec<(bool, bool, bool, f32, f32)> = self
                    .enemies
                    .iter()
                    .filter(|e| e.z > SQUAD_Z - 6.0)
                    .map(|e| (e.kind == EnemyKind::SupplyBox, e.kind == EnemyKind::HeavyMech, e.kind == EnemyKind::Drone, e.x, e.z))
                    .collect();
                self.enemies.retain(|e| e.z <= SQUAD_Z - 6.0);
                for (sup, hvy, drn, ex, ez) in cleared {
                    self.record_kill(sup, hvy, drn, ex, ez);
                }
            }
            return;
        }
        self.hp = (self.hp - amount).max(0.0);
        self.screen_shake = 0.38;
        self.hurt_flash = 0.85;
        self.push_sfx(GatefrontSfx::Bad);
    }

    /// Populate exact showcase states matching the WebGL2 reference screenshots.
    pub fn prepare_preview_scene(&mut self, scene: &str) {
        self.preview_frozen = true;
        self.paused = false;
        self.save.merits = 3480;
        self.save.total_merits = 3480;
        self.save.runs_played = 3;
        self.save.best_endless_score = 33305;
        self.save.best_bosses = 3;
        self.save.best_time = 98;
        self.save.ammo_lv = 1;
        self.save.hp_lv = 2;
        self.save.fire_lv = 2;
        self.save.armor_lv = 5;
        self.save.airstrike_lv = 1;
        self.active_weapon = GatefrontWeapon::FalconRifle;

        match scene {
            "hangar" => {
                self.open_hangar();
                self.preview_frozen = true;
            }
            "battle" => {
                self.screen = GatefrontScreen::Battle;
                self.modal = GatefrontModal::None;
                self.squad_x = -0.15;
                self.target_x = -0.15;
                self.squad_vx = 0.0;
                self.squad_count = 1;
                self.sector = 1;
                self.hp = 124.0;
                self.max_hp = 124.0;
                self.armor_pips = 2;
                self.wingman_drones = 0;
                self.gates_passed = 2;
                self.gun_transformed = false;
                self.gun_level = 1;
                self.fused_modules.clear();
                self.ammo_kind = None;
                self.army_rank = 0;
                self.army_xp = 0;
                self.dist_traveled = 98.0;
                self.left_breach = 0;
                self.right_breach = 0;
                self.combo = 14;
                self.oc_kills = 14;
                self.score = 2640;
                self.overdrive_timer = 4.2;
                self.airstrike_charge = 38.0;
                self.muzzle_flash = 0.9;
                self.bonus_pellets = 1;
                self.bonus_fire_rate = 0.18;
                self.hint_text = "开场贯穿 · 穿过前方「定型 · 主枪」变形武器!".into();
                self.boss = None;
                self.jets.clear();
                self.enemy_orbs.clear();
                self.gates = vec![GatePair {
                    z: -14.5,
                    left: GatePanel::weapon_choice(GatefrontWeapon::ThunderCannon),
                    right: GatePanel::weapon_choice(GatefrontWeapon::RiftShotgun),
                    resolved: false,
                    is_floor: false,
                }];
                self.sparks = vec![
                    SparkParticle { x: 2.1, y: 1.0, z: -18.5, vx: 0.0, vy: 0.0, vz: 0.0, size: 0.22, kind: SparkKind::Gold, life: 0.4, max_life: 0.4, grav: 0.0 },
                    SparkParticle { x: -2.4, y: 1.2, z: -20.5, vx: 0.0, vy: 0.0, vz: 0.0, size: 0.20, kind: SparkKind::Red, life: 0.4, max_life: 0.4, grav: 0.0 },
                ];
                self.shockwaves = vec![ShockwaveFx { x: -0.1, y: 0.14, z: -18.5, radius: 1.85, color: ShockwaveTone::Gold, life: 0.5, max_life: 0.7 }];
                self.popups = vec![
                    FloatingPopup { text: "精准 +100".into(), x: -0.2, y: 2.35, z: SQUAD_Z + 0.5, tone: PopupTone::Gold, big: false, life: 0.9, max_life: 0.9 },
                ];
                self.enemies = vec![
                    EnemyUnit { x: -2.2, z: -21.0, hp: 60.0, max_hp: 60.0, speed: 0.0, kind: EnemyKind::Spider, flash_timer: 0.0, slow_timer: 0.0 },
                    EnemyUnit { x: 2.1, z: -19.5, hp: 70.0, max_hp: 90.0, speed: 0.0, kind: EnemyKind::SupplyBox, flash_timer: 0.12, slow_timer: 0.0 },
                    EnemyUnit { x: -0.6, z: -23.0, hp: 50.0, max_hp: 50.0, speed: 0.0, kind: EnemyKind::Charger, flash_timer: 0.0, slow_timer: 0.0 },
                ];
                self.hazards.clear();
                self.bullets = vec![
                    Bullet { x: -0.22, y: 1.05, z: -1.0, vx: -1.2, vz: -32.0, damage: 12.0, pierce: 2, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Falcon },
                    Bullet { x: 0.16, y: 1.05, z: -3.2, vx: 2.0, vz: -32.0, damage: 12.0, pierce: 2, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Falcon },
                    Bullet { x: -0.68, y: 1.05, z: -7.8, vx: -2.6, vz: -32.0, damage: 12.0, pierce: 2, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Falcon },
                    Bullet { x: 0.80, y: 1.05, z: -11.4, vx: 3.2, vz: -32.0, damage: 12.0, pierce: 2, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Falcon },
                ];
                self.scenery = vec![
                    SceneryProp { kind: SceneryKind::BridgeArchGantry, x: 0.0, y: 0.0, z: -26.0, scale: 1.0, yaw: 0.0, seed: 0 },
                    SceneryProp { kind: SceneryKind::ContainerShip, x: -16.5, y: -5.4, z: -20.0, scale: 1.05, yaw: 0.18, seed: 1 },
                    SceneryProp { kind: SceneryKind::HarborCrane, x: 12.5, y: -5.4, z: -18.0, scale: 1.0, yaw: std::f32::consts::PI, seed: 2 },
                    SceneryProp { kind: SceneryKind::SkyscraperCluster, x: 21.0, y: -5.4, z: -38.0, scale: 1.05, yaw: 0.0, seed: 3 },
                    SceneryProp { kind: SceneryKind::CoastalIsland, x: -19.5, y: -5.4, z: -40.0, scale: 1.1, yaw: 0.4, seed: 4 },
                    SceneryProp { kind: SceneryKind::BuoyBeacon, x: -8.6, y: -5.4, z: -9.0, scale: 1.0, yaw: 0.0, seed: 5 },
                    SceneryProp { kind: SceneryKind::CloudBank, x: -12.0, y: 15.5, z: -36.0, scale: 1.2, yaw: 0.0, seed: 0 },
                    SceneryProp { kind: SceneryKind::CloudBank, x: 14.0, y: 16.5, z: -46.0, scale: 1.3, yaw: 0.0, seed: 1 },
                ];
                self.explosions = vec![ExplosionFx { x: -0.1, y: 1.0, z: -18.5, age: 0.14, duration: 0.55, max_radius: 1.35 }];
            }
            "floorgate" => {
                self.screen = GatefrontScreen::Battle;
                self.modal = GatefrontModal::None;
                self.squad_x = 0.65;
                self.target_x = 0.65;
                self.squad_vx = 0.0;
                self.squad_count = 10;
                self.sector = 1;
                self.hp = 124.0;
                self.max_hp = 124.0;
                self.armor_pips = 2;
                self.wingman_drones = 2;
                self.gates_passed = 6;
                self.gun_transformed = true;
                self.gun_level = 4;
                self.fused_modules = vec![FusedModule { weapon: GatefrontWeapon::RiftShotgun, rank: 2 }];
                self.ammo_kind = Some((GatefrontAmmo::Fire, 2));
                self.active_synergies = vec![GatefrontSynergy::HiveBarrage];
                self.summons = vec![
                    BattlefieldSummon { kind: SummonKind::MechBeast, x: -1.8, z: -2.6, vx: 0.0, fire_cd: 0.5, lunge_cd: 0.4, life: 20.0, max_life: 24.0 },
                    BattlefieldSummon { kind: SummonKind::Gunship, x: 2.0, z: 2.4, vx: -2.4, fire_cd: 0.4, lunge_cd: 0.0, life: 22.0, max_life: 26.0 },
                ];
                self.barriers = vec![
                    RoadBarrier { x: -2.5, z: -9.5, half_w: 1.25, hp: 110.0, max_hp: 110.0, flash: 0.0, grazed: false },
                ];
                self.army_rank = 1;
                self.army_xp = 5;
                self.active_weapon = GatefrontWeapon::ThunderCannon;
                self.bonus_pellets = 2;
                self.bonus_fire_rate = 0.28;
                self.dist_traveled = 268.0;
                self.combo = 28;
                self.oc_kills = 24;
                self.overdrive_timer = 3.5;
                self.score = 12480;
                self.airstrike_charge = 64.0;
                self.muzzle_flash = 0.9;
                self.hint_text = "共鸣激活「蜂暴弹幕」· 战兽/战机协同 · 贴边擦过路障!".into();
                self.boss = None;
                self.jets.clear();
                self.enemy_orbs.clear();
                self.hazards.clear();
                self.gates = vec![GatePair {
                    z: -5.8,
                    left: GatePanel::ammo_choice(GatefrontAmmo::Ice),
                    right: GatePanel::red_bullet_div(2, 6),
                    resolved: false,
                    is_floor: false,
                }];
                self.enemies = vec![
                    EnemyUnit { x: -1.6, z: -13.0, hp: 40.0, max_hp: 60.0, speed: 0.0, kind: EnemyKind::HeavyMech, flash_timer: 0.0, slow_timer: 0.0 },
                    EnemyUnit { x: 0.0, z: -12.6, hp: 20.0, max_hp: 20.0, speed: 0.0, kind: EnemyKind::Charger, flash_timer: 0.0, slow_timer: 0.0 },
                    EnemyUnit { x: 1.7, z: -13.4, hp: 20.0, max_hp: 20.0, speed: 0.0, kind: EnemyKind::Spider, flash_timer: 0.0, slow_timer: 0.0 },
                    EnemyUnit { x: -0.9, z: -15.4, hp: 20.0, max_hp: 20.0, speed: 0.0, kind: EnemyKind::Spider, flash_timer: 0.0, slow_timer: 0.0 },
                    EnemyUnit { x: 1.0, z: -15.2, hp: 20.0, max_hp: 20.0, speed: 0.0, kind: EnemyKind::SupplyBox, flash_timer: 0.0, slow_timer: 0.0 },
                    EnemyUnit { x: 0.0, z: -14.2, hp: 25.0, max_hp: 25.0, speed: 0.0, kind: EnemyKind::Drone, flash_timer: 0.0, slow_timer: 0.0 },
                ];
                self.bullets = vec![
                    Bullet { x: 0.45, y: 1.05, z: -2.2, vx: 0.0, vz: -38.0, damage: 14.0, pierce: 2, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 2.0, split_on_hit: false, style: BulletStyle::Gatling },
                    Bullet { x: -0.25, y: 1.38, z: -4.2, vx: -1.8, vz: -29.0, damage: 12.0, pierce: 1, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Shotgun },
                    Bullet { x: 0.72, y: 1.05, z: -5.5, vx: 0.0, vz: -38.0, damage: 14.0, pierce: 2, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 2.0, split_on_hit: false, style: BulletStyle::Fire },
                    Bullet { x: 0.62, y: 1.05, z: -9.8, vx: 0.0, vz: -38.0, damage: 14.0, pierce: 2, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 2.0, split_on_hit: false, style: BulletStyle::Gatling },
                ];
                self.scenery = vec![
                    SceneryProp { kind: SceneryKind::BridgeArchGantry, x: 0.0, y: 0.0, z: -22.0, scale: 1.0, yaw: 0.0, seed: 2 },
                    SceneryProp { kind: SceneryKind::FuelDepot, x: -12.8, y: -5.4, z: -18.0, scale: 1.05, yaw: 0.0, seed: 1 },
                    SceneryProp { kind: SceneryKind::RadarDome, x: 13.0, y: -5.4, z: -20.0, scale: 1.0, yaw: 0.0, seed: 2 },
                    SceneryProp { kind: SceneryKind::ContainerShip, x: 17.5, y: -5.4, z: -38.0, scale: 1.0, yaw: -0.2, seed: 3 },
                    SceneryProp { kind: SceneryKind::HarborCrane, x: -14.0, y: -5.4, z: -36.0, scale: 1.05, yaw: 0.0, seed: 4 },
                    SceneryProp { kind: SceneryKind::PatrolGunship, x: -9.8, y: 10.6, z: -24.0, scale: 1.05, yaw: 0.16, seed: 0 },
                    SceneryProp { kind: SceneryKind::CloudBank, x: 12.0, y: 15.8, z: -42.0, scale: 1.25, yaw: 0.0, seed: 2 },
                ];
                self.explosions = vec![ExplosionFx { x: 0.0, y: 0.9, z: -12.2, age: 0.1, duration: 0.5, max_radius: 1.35 }];
                self.shockwaves = vec![ShockwaveFx { x: 0.0, y: 0.14, z: -12.2, radius: 1.9, color: ShockwaveTone::Orange, life: 0.45, max_life: 0.65 }];
            }
            "boss" => {
                self.screen = GatefrontScreen::Boss;
                self.modal = GatefrontModal::None;
                self.squad_x = -1.35;
                self.target_x = -1.35;
                self.squad_vx = 0.0;
                self.squad_count = 21;
                self.gates_passed = 14;
                self.gun_transformed = true;
                self.gun_level = 5;
                self.fused_modules = vec![
                    FusedModule { weapon: GatefrontWeapon::PrismTwin, rank: 2 },
                    FusedModule { weapon: GatefrontWeapon::Railgun, rank: 1 },
                ];
                self.ammo_kind = Some((GatefrontAmmo::Spark, 2));
                self.army_rank = 2;
                self.army_xp = 4;
                self.active_weapon = GatefrontWeapon::ThunderCannon;
                self.hp = 124.0;
                self.max_hp = 124.0;
                self.armor_pips = 2;
                self.wingman_drones = 2;
                self.dist_traveled = 682.0;
                self.score = 38420;
                self.airstrike_charge = 72.0;
                self.airstrike_banner_text.clear();
                self.airstrike_banner_timer = 0.0;
                self.hint_text = "横移对准橙色护盾核心 · 击破护盾!".into();
                self.muzzle_flash = 1.0;
                self.jets.clear();
                let mut boss = BossState::for_tier(1);
                boss.hp = boss.max_hp * 0.78;
                boss.laser_phase = BossLaserPhase::Telegraph(0);
                boss.laser_timer = 1.4;
                boss.core_pulse = 1.0;
                boss.shield_cores[0].angle = -0.9;
                boss.shield_cores[0].x = (-0.9_f32).sin() * 3.1;
                boss.shield_cores[1].angle = 0.9;
                boss.shield_cores[1].x = (0.9_f32).sin() * 3.1;
                self.boss = Some(boss);
                self.gates.clear();
                self.enemies.clear();
                self.hazards.clear();
                self.bullets = vec![
                    Bullet { x: -1.05, y: 1.4, z: 1.0, vx: 3.5, vz: -38.0, damage: 14.0, pierce: 2, is_arc: true, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Arc },
                    Bullet { x: -0.72, y: 1.8, z: -2.8, vx: 3.5, vz: -50.0, damage: 24.0, pierce: 6, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Rail },
                    Bullet { x: -0.42, y: 2.2, z: -6.5, vx: 3.5, vz: -40.0, damage: 14.0, pierce: 2, is_arc: true, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Prism },
                ];
                self.scenery = vec![
                    SceneryProp { kind: SceneryKind::BridgeArchGantry, x: 0.0, y: 0.0, z: -24.0, scale: 1.0, yaw: 0.0, seed: 5 },
                    SceneryProp { kind: SceneryKind::MechaDock, x: -15.5, y: -5.4, z: -22.0, scale: 1.1, yaw: 0.25, seed: 1 },
                    SceneryProp { kind: SceneryKind::RadarDome, x: 13.8, y: -5.4, z: -20.0, scale: 1.05, yaw: 0.0, seed: 2 },
                    SceneryProp { kind: SceneryKind::FuelDepot, x: 15.2, y: -5.4, z: -36.0, scale: 1.0, yaw: 0.0, seed: 3 },
                    SceneryProp { kind: SceneryKind::PatrolGunship, x: 10.2, y: 10.8, z: -18.0, scale: 1.05, yaw: -0.18, seed: 1 },
                    SceneryProp { kind: SceneryKind::PatrolGunship, x: -10.8, y: 11.6, z: -30.0, scale: 1.0, yaw: 0.14, seed: 0 },
                ];
                self.explosions = vec![ExplosionFx { x: 2.4, y: 3.2, z: BOSS_Z + 1.8, age: 0.25, duration: 0.8, max_radius: 2.2 }];
                self.shockwaves = vec![ShockwaveFx { x: 0.0, y: 3.2, z: BOSS_Z + 1.8, radius: 3.2, color: ShockwaveTone::Cyan, life: 0.5, max_life: 0.7 }];
            }
            "cards" => {
                self.prepare_preview_scene("boss");
                self.screen = GatefrontScreen::Cards;
                self.modal = GatefrontModal::None;
                self.card_return_screen = GatefrontScreen::Boss;
                self.free_refresh_left = 1;
                self.card_choices = [
                    GatefrontCard::SplitSpread,
                    GatefrontCard::ChainArc,
                    GatefrontCard::WingmanPair,
                ];
                self.card_levels = [0; 18];
                self.card_levels[GatefrontCard::SplitSpread.index()] = 1;
                self.card_levels[GatefrontCard::ChainArc.index()] = 2;
                self.card_levels[GatefrontCard::WingmanPair.index()] = 1;
                self.squad_count = 32;
                self.save.merits = 3480;
                self.save.total_merits = 3480;
            }
            "upgrades" => {
                self.prepare_preview_scene("hangar");
                self.modal = GatefrontModal::Upgrades;
            }
            "pause" => {
                self.prepare_preview_scene("battle");
                self.modal = GatefrontModal::Pause;
                self.paused = true;
            }
            "records" => {
                self.prepare_preview_scene("hangar");
                self.modal = GatefrontModal::Records;
            }
            "settings" => {
                self.prepare_preview_scene("hangar");
                self.modal = GatefrontModal::Settings;
            }
            "codex" => {
                self.prepare_preview_scene("hangar");
                self.modal = GatefrontModal::Codex;
            }
            _ => self.open_hangar(),
        }
        self.ui_rebuild = true;
    }
}

pub fn format_comma(n: u32) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_gate_flips_to_emerald_gain_after_required_hits() {
        let mut panel = GatePanel::red_flippable(4, 3);
        assert!(!panel.is_blue());
        assert!(!panel.converted);
        assert!(!panel.register_hit());
        assert!(!panel.register_hit());
        assert!((panel.conversion_ratio() - 2.0 / 3.0).abs() < 0.01);
        assert!(panel.register_hit());
        assert!(panel.converted);
        assert!(panel.is_blue());
        assert_eq!(panel.effect, GateEffect::Add(4));
    }

    #[test]
    fn blue_multiply_gate_doubles_squad_count() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        game.squad_count = 8;
        game.squad_x = -2.0;
        game.gates = vec![GatePair {
            z: SQUAD_Z - 0.2,
            left: GatePanel::blue_multiply(2),
            right: GatePanel::red_flippable(4, 8),
            resolved: false,
            is_floor: false,
        }];
        game.tick_gates(0.05, 6.4);
        assert_eq!(game.squad_count, 16);
    }

    #[test]
    fn extreme_dodge_mortar_triggers_slow_mo_flash_and_popup() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        game.airstrike_charge = 40.0;
        game.squad_x = 0.0;
        game.hazards = vec![HazardRing {
            x: 2.6,
            z: SQUAD_Z,
            radius: 1.55,
            timer: 0.02,
            max_timer: 1.55,
            dodged_awarded: false,
        }];
        game.tick_hazards(0.05);
        assert!((game.overdrive_timer - 2.5).abs() < 0.01);
        assert!(game.slow_mo_timer > 0.2);
        assert!(game.dodge_flash > 0.5);
        assert!(game.pending_sfx.contains(&GatefrontSfx::Dodge));
        assert!(!game.popups.is_empty());
    }

    #[test]
    fn armor_pips_absorb_hit_directly_without_hidden_shield() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        game.armor_pips = 1;
        game.hp = 50.0;
        game.apply_squad_hit(20.0);
        assert_eq!(game.armor_pips, 0);
        assert_eq!(game.hp, 50.0);
        game.apply_squad_hit(20.0);
        assert_eq!(game.hp, 30.0);
        game.apply_squad_hit(40.0);
        assert_eq!(game.hp, 0.0);
    }

    #[test]
    fn shield_burst_card_clears_nearby_enemies_when_armor_breaks() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        game.armor_pips = 1;
        game.apply_card(GatefrontCard::ShieldBurst);
        game.enemies = vec![
            EnemyUnit { x: 0.0, z: SQUAD_Z - 2.0, hp: 50.0, max_hp: 50.0, speed: 0.0, kind: EnemyKind::Spider, flash_timer: 0.0, slow_timer: 0.0 },
            EnemyUnit { x: 0.0, z: SQUAD_Z - 14.0, hp: 50.0, max_hp: 50.0, speed: 0.0, kind: EnemyKind::Spider, flash_timer: 0.0, slow_timer: 0.0 },
        ];
        game.apply_squad_hit(16.0);
        assert_eq!(game.enemies.len(), 1);
        assert!(!game.shockwaves.is_empty());
    }

    #[test]
    fn blast_ammo_deals_aoe_splash_damage() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        game.apply_card(GatefrontCard::BlastAmmo);
        game.enemies = vec![
            EnemyUnit { x: 0.0, z: -10.0, hp: 100.0, max_hp: 100.0, speed: 0.0, kind: EnemyKind::Spider, flash_timer: 0.0, slow_timer: 0.0 },
            EnemyUnit { x: 1.5, z: -10.0, hp: 100.0, max_hp: 100.0, speed: 0.0, kind: EnemyKind::Spider, flash_timer: 0.0, slow_timer: 0.0 },
        ];
        game.bullets = vec![Bullet { x: 0.0, y: 1.0, z: -9.8, vx: 0.0, vz: -30.0, damage: 20.0, pierce: 1, is_arc: false, homing: false, track_cone: 0.0, track_rate: 0.0, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Falcon }];
        game.tick_bullets(0.016);
        assert!(game.enemies[1].hp < 100.0);
        assert!(!game.shockwaves.is_empty());
    }

    #[test]
    fn weapon_cards_switch_weapon_and_paid_reroll_deducts_merits() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.save.merits = 100;
        game.start_run();
        game.open_card_chest(GatefrontScreen::Battle);
        assert_eq!(game.free_refresh_left, 1);
        assert!(game.refresh_cards());
        assert_eq!(game.free_refresh_left, 0);
        assert_eq!(game.save.merits, 100);
        assert!(game.refresh_cards());
        assert_eq!(game.save.merits, 80);
        assert_eq!(game.spent_reroll, 20);
        game.card_choices[0] = GatefrontCard::WepVulcan;
        assert!(game.pick_card(0));
        assert_eq!(game.active_weapon, GatefrontWeapon::ThunderCannon);
        assert_eq!(game.card_levels[GatefrontCard::WepVulcan.index()], 1);
    }

    #[test]
    fn save_and_exit_then_resume_restores_run_state() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        game.score = 4567;
        game.dist_traveled = 92.5;
        game.kills = 18;
        game.armor_pips = 3;
        game.active_weapon = GatefrontWeapon::RiftShotgun;
        game.save_and_exit();
        assert_eq!(game.screen, GatefrontScreen::Hangar);
        assert!(game.save.paused_run.is_some());
        assert!(game.resume_run());
        assert_eq!(game.screen, GatefrontScreen::Battle);
        assert_eq!(game.score, 4567);
        assert!((game.dist_traveled - 92.5).abs() < 0.01);
        assert_eq!(game.kills, 18);
        assert_eq!(game.armor_pips, 3);
        assert_eq!(game.active_weapon, GatefrontWeapon::RiftShotgun);
    }

    #[test]
    fn aligned_base_upgrades_deduct_merits_and_cap_at_six() {
        let mut save = GatefrontSave::default();
        save.merits = 5000;
        let cost = save.upgrade_cost(UpgradeKind::Ammo);
        assert_eq!(cost, 175);
        assert!(save.try_upgrade(UpgradeKind::Ammo));
        assert_eq!(save.ammo_lv, 1);
        assert_eq!(save.merits, 5000 - cost);
        for _ in 0..10 {
            save.try_upgrade(UpgradeKind::Ammo);
        }
        assert_eq!(save.ammo_lv, 6);
        assert!(!save.can_upgrade(UpgradeKind::Ammo));
    }

    #[test]
    fn airstrike_consumes_charge_and_damages_boss() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        game.enter_boss();
        game.airstrike_charge = 100.0;
        let hp_before = game.boss.as_ref().unwrap().hp;
        assert!(game.trigger_airstrike());
        assert_eq!(game.airstrike_charge, 0.0);
        assert!(game.boss.as_ref().unwrap().hp < hp_before);
        assert!(!game.trigger_airstrike());
    }

    #[test]
    fn overclock_triggers_every_thirty_kills() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        for _ in 0..29 {
            game.record_kill(false, false, false, 0.0, 0.0);
        }
        assert_eq!(game.oc_kills, 29);
        assert_eq!(game.pending_merits, 0);
        game.record_kill(false, false, false, 0.0, 0.0);
        assert_eq!(game.oc_kills, 0);
        assert_eq!(game.pending_merits, 1);
        assert!(game.overdrive_timer >= 4.9);
    }

    #[test]
    fn legacy_save_json_deserializes_with_defaults() {
        let legacy = r#"{"merits":888,"squad_lv":2,"fire_lv":2,"armor_lv":1,"airstrike_lv":1,"score_lv":1,"unlocked_weapons":[true,true,false,false],"primary_weapon":"FalconRifle","secondary_weapon":"RiftShotgun","max_stage_unlocked":2,"selected_stage":2,"best_endless_score":500}"#;
        let restored: GatefrontSave = serde_json::from_str(legacy).unwrap();
        assert_eq!(restored.merits, 888);
        assert_eq!(restored.fire_lv, 2);
        assert_eq!(restored.ammo_lv, 0);
        assert!(restored.sfx_enabled);
        assert!(restored.bgm_enabled);
        assert!(restored.auto_aim);
        assert_eq!(restored.drag_sens, 100);
        assert_eq!(restored.cam_follow, 100);
        assert_eq!(restored.gun_vol, 75);
        assert_eq!(restored.hit_vol, 85);
        assert_eq!(restored.bgm_vol, 30);
    }

    #[test]
    fn auto_aim_respects_setting() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        game.squad_x = -3.0;
        game.target_x = -3.0;
        game.enemies = vec![EnemyUnit {
            x: -0.2,
            z: -12.0,
            hp: 50.0,
            max_hp: 50.0,
            speed: 0.0,
            kind: EnemyKind::Spider,
            flash_timer: 0.0,
            slow_timer: 0.0,
        }];
        game.bullets.clear();
        game.save.auto_aim = true;
        game.spawn_volley(GatefrontWeapon::FalconRifle);
        assert!(game.bullets[0].vx > 2.0);
        game.bullets.clear();
        game.save.auto_aim = false;
        game.spawn_volley(GatefrontWeapon::FalconRifle);
        assert!((game.bullets[0].vx).abs() < 0.01);
    }

    #[test]
    fn ten_enemy_leaks_trigger_shield_impact_instead_of_instant_death() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        game.left_breach = 9;
        game.armor_pips = 2;
        game.enemies = vec![EnemyUnit {
            x: -2.0,
            z: SQUAD_Z + 0.7,
            hp: 10.0,
            max_hp: 10.0,
            speed: 5.0,
            kind: EnemyKind::Spider,
            flash_timer: 0.0,
            slow_timer: 0.0,
        }];
        game.tick_enemies(0.05, 6.4);
        assert_eq!(game.left_breach, 0);
        assert_eq!(game.armor_pips, 1);
        assert_eq!(game.screen, GatefrontScreen::Battle);
    }

    #[test]
    fn preview_scenes_configure_expected_screens() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.prepare_preview_scene("hangar");
        assert_eq!(game.screen, GatefrontScreen::Hangar);
        game.prepare_preview_scene("battle");
        assert_eq!(game.screen, GatefrontScreen::Battle);
        game.prepare_preview_scene("floorgate");
        assert!(game.gun_transformed);
        assert!(!game.fused_modules.is_empty());
        game.prepare_preview_scene("boss");
        assert_eq!(game.screen, GatefrontScreen::Boss);
        assert_eq!(game.boss.as_ref().unwrap().hp_percent(), 78);
        assert!(!game.boss.as_ref().unwrap().shield_broken);
        game.prepare_preview_scene("cards");
        assert_eq!(game.screen, GatefrontScreen::Cards);
        assert_eq!(game.card_choices[1], GatefrontCard::ChainArc);
    }

    #[test]
    fn solo_entry_opening_overdrive_and_gate4_weapon_transform_work() {
        let mut g = GatefrontGame::new(GatefrontSave::default());
        g.start_run();
        assert_eq!(g.squad_count, 1);
        assert!(!g.gun_transformed);
        assert_eq!(g.active_weapon, GatefrontWeapon::FalconRifle);
        // Opening bullets get +1 pierce
        g.spawn_volley(GatefrontWeapon::FalconRifle);
        assert_eq!(g.bullets[0].pierce, 2);
        // Gate 1 triggers Overdrive (5.4s)
        g.gates = vec![GatePair { z: SQUAD_Z - 0.1, left: GatePanel::blue_add(2), right: GatePanel::blue_add(2), resolved: false, is_floor: false }];
        g.tick_gates(0.05, 6.4);
        assert_eq!(g.gates_passed, 1);
        assert!(g.overdrive_timer >= 5.3);
        // Spawn gates until Gate #4 (gates_spawned == 3)
        g.gates_spawned = 3;
        g.gates.clear();
        g.spawn_dual_gate_pair(-20.0);
        assert!(g.gates[0].left.is_weapon_gate());
        assert!(g.gates[0].right.is_weapon_gate());
        // Cross left weapon gate -> transforms main gun!
        let lw = match g.gates[0].left.effect { GateEffect::WeaponChoice(w) => w, _ => panic!() };
        g.apply_weapon_choice(lw);
        assert!(g.gun_transformed);
        assert_eq!(g.active_weapon, lw);
        assert_eq!(g.gun_level, 2);
        // Same weapon upgrades gun_level
        g.apply_weapon_choice(lw);
        assert_eq!(g.gun_level, 3);
        assert_eq!(g.gun_visual_tier(), 2);
        // Different weapon fuses as auxiliary module
        g.apply_weapon_choice(GatefrontWeapon::Railgun);
        assert_eq!(g.fused_modules.len(), 1);
        assert_eq!(g.fused_modules[0].weapon, GatefrontWeapon::Railgun);
    }

    #[test]
    fn ammo_and_squad_rank_and_boss_shield_cores_work() {
        let mut g = GatefrontGame::new(GatefrontSave::default());
        g.start_run();
        g.apply_ammo_choice(GatefrontAmmo::Ice);
        g.enemies = vec![EnemyUnit { x: 0.0, z: -10.0, hp: 200.0, max_hp: 200.0, speed: 0.0, kind: EnemyKind::Spider, flash_timer: 0.0, slow_timer: 0.0 }];
        g.spawn_volley(GatefrontWeapon::FalconRifle);
        assert!(g.bullets[0].slow);
        g.bullets[0].z = -9.9;
        g.bullets[0].x = 0.0;
        g.tick_bullets(0.016);
        assert!(g.enemies[0].slow_timer > 2.0);
        // Overflow soldiers evolve army_rank
        g.add_soldiers(38);
        assert_eq!(g.squad_count, 25);
        assert!(g.army_rank >= 1);
        // Boss orbiting shield cores break shield
        g.enter_boss();
        assert_eq!(g.boss.as_ref().unwrap().shield_cores.len(), 2);
        assert!(!g.boss.as_ref().unwrap().shield_broken);
        for c in &mut g.boss.as_mut().unwrap().shield_cores {
            c.hp = 5.0;
            c.x = 0.0;
        }
        g.bullets = vec![
            Bullet { x: 0.0, y: 1.0, z: BOSS_Z + 2.0, vx: 0.0, vz: -30.0, damage: 50.0, pierce: 1, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Rail },
            Bullet { x: 0.0, y: 1.0, z: BOSS_Z + 2.0, vx: 0.0, vz: -30.0, damage: 50.0, pierce: 1, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Rail },
            Bullet { x: 0.0, y: 1.0, z: BOSS_Z + 2.0, vx: 0.0, vz: -30.0, damage: 50.0, pierce: 1, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Rail },
        ];
        g.tick_bullets(0.016);
        assert!(g.boss.as_ref().unwrap().shield_broken);
    }

    #[test]
    fn universal_bullet_tracking_curves_onto_offset_enemies_and_red_gates() {
        let mut g = GatefrontGame::new(GatefrontSave::default());
        g.start_run();
        g.save.auto_aim = true;
        g.enemies = vec![EnemyUnit { x: 2.2, z: -8.0, hp: 50.0, max_hp: 50.0, speed: 0.0, kind: EnemyKind::Spider, flash_timer: 0.0, slow_timer: 0.0 }];
        g.bullets = vec![Bullet { x: 0.0, y: 1.0, z: 3.0, vx: 0.0, vz: -32.0, damage: 20.0, pierce: 1, is_arc: false, homing: false, track_cone: 3.6, track_rate: 11.5, slow: false, explode_r: 0.0, split_on_hit: false, style: BulletStyle::Falcon }];
        for _ in 0..25 {
            g.tick_bullets(0.016);
        }
        assert!(g.enemies[0].hp < 50.0);

        // When auto_aim is false, Falcon stays straight while Seeker still curves!
        g.save.auto_aim = false;
        g.squad_x = 0.0;
        g.enemies = vec![EnemyUnit { x: 3.0, z: -10.0, hp: 50.0, max_hp: 50.0, speed: 0.0, kind: EnemyKind::Spider, flash_timer: 0.0, slow_timer: 0.0 }];
        g.bullets.clear();
        g.spawn_volley(GatefrontWeapon::FalconRifle);
        assert_eq!(g.bullets[0].track_cone, 0.0);
        g.bullets.clear();
        g.spawn_volley(GatefrontWeapon::SeekerPulse);
        assert!(g.bullets[0].track_cone >= 10.0);
    }

    #[test]
    fn scenery_scrolls_and_spawns_new_landmarks_across_zones() {
        let mut g = GatefrontGame::new(GatefrontSave::default());
        g.start_run();
        assert!(!g.scenery.is_empty());
        assert_eq!(g.env_zone(), 0);
        let init_z = g.scenery[0].z;
        g.tick_scenery(0.5, 6.4);
        assert!(g.scenery[0].z > init_z);
        g.dist_traveled = 200.0;
        assert_eq!(g.env_zone(), 1);
        g.dist_traveled = 380.0;
        assert_eq!(g.env_zone(), 2);
        g.dist_traveled = 560.0;
        assert_eq!(g.env_zone(), 3);
        let before = g.scenery_cursor;
        g.next_scenery_dist = 550.0;
        g.tick_scenery(0.05, 6.4);
        assert!(g.scenery_cursor > before);
    }

    #[test]
    fn synergies_signature_skills_barriers_and_summons_work() {
        let mut g = GatefrontGame::new(GatefrontSave::default());
        g.start_run();
        // HiveBarrage synergy activates on ThunderCannon + RiftShotgun
        g.apply_weapon_choice(GatefrontWeapon::ThunderCannon);
        g.apply_weapon_choice(GatefrontWeapon::RiftShotgun);
        assert!(g.has_synergy(GatefrontSynergy::HiveBarrage));

        // FrostfireShatter synergy deals bonus damage to slowed enemies
        g.apply_ammo_choice(GatefrontAmmo::Ice);
        g.fused_modules.push(FusedModule { weapon: GatefrontWeapon::NovaCannon, rank: 1 });
        g.recompute_synergies();
        assert!(g.has_synergy(GatefrontSynergy::FrostfireShatter));

        // High-tier signature skill fires extra bolts / meteor
        g.gun_level = 8;
        g.enemies = vec![EnemyUnit { x: 0.0, z: -10.0, hp: 500.0, max_hp: 500.0, speed: 0.0, kind: EnemyKind::HeavyMech, flash_timer: 0.0, slow_timer: 2.0 }];
        g.bullets.clear();
        g.trigger_signature_skill();
        assert!(!g.bullets.is_empty());
        assert!(g.enemies[0].hp < 500.0);

        // RoadBarrier graze-dodge reward
        g.squad_x = 0.0;
        g.barriers = vec![RoadBarrier { x: -2.0, z: SQUAD_Z + 0.6, half_w: 1.25, hp: 100.0, max_hp: 100.0, flash: 0.0, grazed: false }];
        let pre_score = g.score;
        g.tick_barriers(0.05, 6.4);
        assert!(g.score >= pre_score + 180);
        assert!(g.dodge_flash > 0.4);

        // Summons attack enemies autonomously
        g.spawn_summon(SummonKind::MechBeast);
        g.spawn_summon(SummonKind::Gunship);
        assert_eq!(g.summons.len(), 2);
        g.summons[0].x = 0.0;
        g.summons[0].z = -9.5;
        g.summons[0].lunge_cd = 0.0;
        g.summons[1].fire_cd = 0.0;
        let hp_before = g.enemies[0].hp;
        g.bullets.clear();
        g.tick_summons(0.05);
        assert!(g.enemies[0].hp < hp_before);
        assert!(!g.bullets.is_empty());
    }
}
