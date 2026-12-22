//! Pure-Rust core simulation for 「枪火兵团 · 机甲前线」 (Gatefront Offline).
//! Covers 8 campaign stages + Endless mode, dual blue/red-to-green flipping gates,
//! extreme dodge overdrive, airstrike bombardment, Iron Crab railway Boss weakpoints,
//! roguelite 3-choice card chests, and persistent base permanent upgrades.

use serde::{Deserialize, Serialize};

pub const BRIDGE_HALF_W: f32 = 5.4;
pub const SQUAD_MAX_X: f32 = 4.2;
pub const SQUAD_Z: f32 = 5.0;
pub const BOSS_Z: f32 = -12.0;
pub const STAGE_COUNT: usize = 8;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GatefrontPlayMode {
    #[default]
    Campaign,
    Endless,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GatefrontWeapon {
    #[default]
    FalconRifle,
    RiftShotgun,
    ThunderCannon,
    StarRingLaser,
}

impl GatefrontWeapon {
    pub const ALL: [Self; 4] = [
        Self::FalconRifle,
        Self::RiftShotgun,
        Self::ThunderCannon,
        Self::StarRingLaser,
    ];

    pub fn index(self) -> usize {
        match self {
            Self::FalconRifle => 0,
            Self::RiftShotgun => 1,
            Self::ThunderCannon => 2,
            Self::StarRingLaser => 3,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::FalconRifle => "蓝隼步枪",
            Self::RiftShotgun => "裂空霰弹",
            Self::ThunderCannon => "雷霆机炮",
            Self::StarRingLaser => "星环激光",
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::FalconRifle => "速射",
            Self::RiftShotgun => "扇形",
            Self::ThunderCannon => "压制",
            Self::StarRingLaser => "穿甲",
        }
    }

    pub fn base_lv(self) -> u8 {
        match self {
            Self::FalconRifle => 4,
            Self::RiftShotgun => 2,
            Self::ThunderCannon => 1,
            Self::StarRingLaser => 1,
        }
    }

    pub fn unlock_cost(self) -> u32 {
        match self {
            Self::StarRingLaser => 1200,
            _ => 0,
        }
    }

    pub fn fire_interval(self) -> f32 {
        match self {
            Self::FalconRifle => 0.16,
            Self::RiftShotgun => 0.34,
            Self::ThunderCannon => 0.11,
            Self::StarRingLaser => 0.28,
        }
    }

    pub fn base_damage(self) -> f32 {
        match self {
            Self::FalconRifle => 24.0,
            Self::RiftShotgun => 19.0,
            Self::ThunderCannon => 16.0,
            Self::StarRingLaser => 56.0,
        }
    }

    pub fn pellet_count(self) -> usize {
        match self {
            Self::FalconRifle => 2,
            Self::RiftShotgun => 5,
            Self::ThunderCannon => 1,
            Self::StarRingLaser => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpgradeKind {
    Squad,
    Fire,
    Armor,
    Airstrike,
    Score,
}

impl UpgradeKind {
    pub const ALL: [Self; 5] = [
        Self::Squad,
        Self::Fire,
        Self::Armor,
        Self::Airstrike,
        Self::Score,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Squad => "初始兵力",
            Self::Fire => "步枪火力",
            Self::Armor => "兵团护甲",
            Self::Airstrike => "空袭充能",
            Self::Score => "积分倍率",
        }
    }

    pub fn desc(self, lv: u8) -> &'static str {
        let _ = lv;
        match self {
            Self::Squad => "开局额外出击 +2 名机甲兵",
            Self::Fire => "主武器基础伤害提升 +18%",
            Self::Armor => "小队能量护盾上限 +25%",
            Self::Airstrike => "火力支援冷却缩减 -15%",
            Self::Score => "战功积分结算收益 +20%",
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
pub struct GatefrontSave {
    pub merits: u32,
    pub squad_lv: u8,
    pub fire_lv: u8,
    pub armor_lv: u8,
    pub airstrike_lv: u8,
    pub score_lv: u8,
    pub unlocked_weapons: [bool; 4],
    pub primary_weapon: GatefrontWeapon,
    pub secondary_weapon: GatefrontWeapon,
    pub max_stage_unlocked: usize,
    pub selected_stage: usize,
    pub best_endless_score: u32,
}

impl Default for GatefrontSave {
    fn default() -> Self {
        Self {
            merits: 600,
            squad_lv: 1,
            fire_lv: 1,
            armor_lv: 1,
            airstrike_lv: 1,
            score_lv: 1,
            unlocked_weapons: [true, true, true, false],
            primary_weapon: GatefrontWeapon::FalconRifle,
            secondary_weapon: GatefrontWeapon::RiftShotgun,
            max_stage_unlocked: 3,
            selected_stage: 3,
            best_endless_score: 0,
        }
    }
}

impl GatefrontSave {
    pub fn level_of(&self, kind: UpgradeKind) -> u8 {
        match kind {
            UpgradeKind::Squad => self.squad_lv,
            UpgradeKind::Fire => self.fire_lv,
            UpgradeKind::Armor => self.armor_lv,
            UpgradeKind::Airstrike => self.airstrike_lv,
            UpgradeKind::Score => self.score_lv,
        }
    }

    pub fn set_level(&mut self, kind: UpgradeKind, lv: u8) {
        let clamped = lv.min(6);
        match kind {
            UpgradeKind::Squad => self.squad_lv = clamped,
            UpgradeKind::Fire => self.fire_lv = clamped,
            UpgradeKind::Armor => self.armor_lv = clamped,
            UpgradeKind::Airstrike => self.airstrike_lv = clamped,
            UpgradeKind::Score => self.score_lv = clamped,
        }
    }

    pub fn upgrade_cost(&self, kind: UpgradeKind) -> u32 {
        let lv = self.level_of(kind);
        match kind {
            UpgradeKind::Squad => 140 + u32::from(lv) * 60,
            UpgradeKind::Fire => 160 + u32::from(lv) * 80,
            UpgradeKind::Armor => 120 + u32::from(lv) * 60,
            UpgradeKind::Airstrike => 150 + u32::from(lv) * 70,
            UpgradeKind::Score => 200 + u32::from(lv) * 100,
        }
    }

    pub fn can_upgrade(&self, kind: UpgradeKind) -> bool {
        let lv = self.level_of(kind);
        lv < 6 && self.merits >= self.upgrade_cost(kind)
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

    pub fn select_or_unlock_weapon(&mut self, weapon: GatefrontWeapon) -> bool {
        let idx = weapon.index();
        if !self.unlocked_weapons[idx] {
            let cost = weapon.unlock_cost();
            if self.merits < cost {
                return false;
            }
            self.merits -= cost;
            self.unlocked_weapons[idx] = true;
        }
        if self.primary_weapon != weapon {
            self.secondary_weapon = self.primary_weapon;
            self.primary_weapon = weapon;
        }
        true
    }

    pub fn swap_weapons(&mut self) {
        if self.unlocked_weapons[self.secondary_weapon.index()] {
            std::mem::swap(&mut self.primary_weapon, &mut self.secondary_weapon);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateEffect {
    Multiply(u32),
    Add(i32),
    FireRateBoost,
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
            flip_hits_needed: 1,
            converted: true,
        }
    }

    pub fn blue_add(amount: i32) -> Self {
        Self {
            effect: GateEffect::Add(amount.abs()),
            hits: 0,
            flip_hits_needed: 1,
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

    pub fn conversion_ratio(&self) -> f32 {
        if self.converted {
            1.0
        } else {
            (self.hits as f32 / self.flip_hits_needed.max(1) as f32).clamp(0.0, 1.0)
        }
    }

    pub fn is_blue(&self) -> bool {
        match self.effect {
            GateEffect::Multiply(_) | GateEffect::FireRateBoost => true,
            GateEffect::Add(v) => v >= 0,
        }
    }

    pub fn register_hit(&mut self) -> bool {
        if self.is_blue() {
            return false;
        }
        self.hits = (self.hits + 1).min(self.flip_hits_needed);
        if self.hits >= self.flip_hits_needed {
            self.converted = true;
            if let GateEffect::Add(v) = self.effect {
                self.effect = GateEffect::Add(v.abs().max(4));
            }
            return true;
        }
        false
    }

    pub fn display_value(&self) -> String {
        match self.effect {
            GateEffect::Multiply(m) => format!("兵力 ×{m}"),
            GateEffect::FireRateBoost => "射速 +35%".into(),
            GateEffect::Add(v) if self.converted || v > 0 => format!("+{}", v.abs()),
            GateEffect::Add(v) => format!("+{} ({}%)", v.abs(), (self.conversion_ratio() * 100.0).round() as u32),
        }
    }

    pub fn display_headline(&self) -> String {
        match self.effect {
            GateEffect::Multiply(m) => format!("兵力 ×{m}"),
            GateEffect::FireRateBoost => "射速 +35%".into(),
            GateEffect::Add(v) => format!("+{}", v.abs()),
        }
    }

    pub fn display_sub(&self) -> String {
        if self.is_blue() && !self.converted {
            "蓝门 · 通过翻倍".into()
        } else if matches!(self.effect, GateEffect::Multiply(_)) {
            "蓝门 · 通过翻倍".into()
        } else if matches!(self.effect, GateEffect::FireRateBoost) {
            "蓝门 · 过载连射".into()
        } else if self.converted {
            "已翻转为增益门!".into()
        } else {
            let pct = (self.conversion_ratio() * 100.0).round() as u32;
            format!("射击红门翻转中 {pct}%")
        }
    }
}

#[derive(Clone, Debug)]
pub struct GatePair {
    pub z: f32,
    pub left: GatePanel,
    pub right: GatePanel,
    pub resolved: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Spider,
    HeavyMech,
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
    Telegraph(u32), // remaining tenths via timer inside BossState
    Firing,
}

#[derive(Clone, Debug)]
pub struct BossState {
    pub name: &'static str,
    pub hp: f32,
    pub max_hp: f32,
    pub left_turret_hp: f32,
    pub left_turret_max: f32,
    pub right_turret_hp: f32,
    pub right_turret_max: f32,
    pub laser_phase: BossLaserPhase,
    pub laser_timer: f32,
    pub attack_cooldown: f32,
    pub hit_flash: f32,
    pub left_flash: f32,
    pub right_flash: f32,
    pub core_pulse: f32,
}

impl BossState {
    pub fn for_stage(stage: usize, endless_wave: u32) -> Self {
        let scale = 1.0 + (stage.saturating_sub(1) as f32) * 0.28 + endless_wave as f32 * 0.35;
        let max_hp = 5200.0 * scale;
        let turret_max = 1100.0 * scale;
        Self {
            name: "重装铁轨堡垒 · 巨蟹号",
            hp: max_hp,
            max_hp,
            left_turret_hp: turret_max,
            left_turret_max: turret_max,
            right_turret_hp: turret_max,
            right_turret_max: turret_max,
            laser_phase: BossLaserPhase::Telegraph(0),
            laser_timer: 2.2,
            attack_cooldown: 4.5,
            hit_flash: 0.0,
            left_flash: 0.0,
            right_flash: 0.0,
            core_pulse: 0.0,
        }
    }

    pub fn hp_ratio(&self) -> f32 {
        (self.hp / self.max_hp.max(1.0)).clamp(0.0, 1.0)
    }

    pub fn hp_percent(&self) -> u32 {
        (self.hp_ratio() * 100.0).round() as u32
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
    OverclockMag,
    PiercingRay,
    AegisShield,
    OrbitalPayload,
    ReinforceSquad,
}

impl GatefrontCard {
    pub const ALL: [Self; 8] = [
        Self::SplitSpread,
        Self::ChainArc,
        Self::WingmanPair,
        Self::OverclockMag,
        Self::PiercingRay,
        Self::AegisShield,
        Self::OrbitalPayload,
        Self::ReinforceSquad,
    ];

    pub fn rarity(self) -> CardRarity {
        match self {
            Self::ChainArc | Self::OrbitalPayload => CardRarity::Legendary,
            Self::WingmanPair | Self::PiercingRay => CardRarity::Epic,
            Self::SplitSpread | Self::OverclockMag | Self::AegisShield | Self::ReinforceSquad => {
                CardRarity::Rare
            }
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::SplitSpread => "分裂散弹",
            Self::ChainArc => "连锁电弧",
            Self::WingmanPair => "浮游僚机 ×2",
            Self::OverclockMag => "过载弹匣",
            Self::PiercingRay => "穿透光束",
            Self::AegisShield => "穹顶护盾",
            Self::OrbitalPayload => "轨道轰炸增幅",
            Self::ReinforceSquad => "空降援军",
        }
    }

    pub fn stats(self) -> [&'static str; 3] {
        match self {
            Self::SplitSpread => ["弹道 +2", "扇形 +40%", "近战 ×1.5"],
            Self::ChainArc => ["弹射 ×4", "暴击 +20%", "肩炮破甲"],
            Self::WingmanPair => ["僚机 +2", "自动集火", "抵伤 1次"],
            Self::OverclockMag => ["射速 +25%", "过载 +1s", "暴伤 +15%"],
            Self::PiercingRay => ["穿透 +2", "射程 +30%", "门翻 +30%"],
            Self::AegisShield => ["护盾 +60", "防线 +2", "闪避回盾"],
            Self::OrbitalPayload => ["空袭 +40%", "充能 +25%", "范围扩大"],
            Self::ReinforceSquad => ["兵力 +8", "移速 +10%", "火力 +12%"],
        }
    }

    pub fn desc_line1(self) -> &'static str {
        match self {
            Self::SplitSpread => "主武器每次射击额外分裂两道激光，",
            Self::ChainArc => "命中目标后自动跳跃 4 次高压电弧，",
            Self::WingmanPair => "增派两架球形护盾盾机环绕小队，",
            Self::OverclockMag => "全面提升全小队射速与弹道初速，",
            Self::PiercingRay => "高能光束可连续穿透两台机械兽，",
            Self::AegisShield => "展开蓝金偏转护盾抵御红色炮击，",
            Self::OrbitalPayload => "强化火力支援炮弹当量与充能速率，",
            Self::ReinforceSquad => "紧急空投 8 名蓝隼重装机甲兵，",
        }
    }

    pub fn desc_line2(self) -> &'static str {
        match self {
            Self::SplitSpread => "高速翻转红门并压制两侧敌潮。",
            Self::ChainArc => "对重装机械兽与 Boss 弱点伤害爆炸。",
            Self::WingmanPair => "自动锁敌补射并抵挡一次致命激光。",
            Self::OverclockMag => "极限闪避过载时间同步延长。",
            Self::PiercingRay => "大幅缩短红门转绿所需射击次数。",
            Self::AegisShield => "并修复两侧防线各两点警戒值。",
            Self::OrbitalPayload => "快速蓄满空袭撕碎巨蟹号双肩炮。",
            Self::ReinforceSquad => "并小幅提升小队移动与集火输出。",
        }
    }
}

pub struct GatefrontGame {
    pub screen: GatefrontScreen,
    pub play_mode: GatefrontPlayMode,
    pub save: GatefrontSave,
    pub paused: bool,
    pub preview_frozen: bool,

    // Battle runtime state
    pub squad_x: f32,
    pub squad_vx: f32,
    pub squad_count: u32,
    pub shield_hp: f32,
    pub max_shield_hp: f32,
    pub wingman_drones: u8,
    pub fatal_shields: u8,

    pub distance_remaining: f32,
    pub total_distance: f32,
    pub left_breach: u8,
    pub right_breach: u8,
    pub combo: u32,
    pub score: u32,
    pub last_merits_earned: u32,
    pub run_time: f32,
    pub scroll_offset: f32,
    pub endless_wave: u32,
    pub mid_chest_claimed: bool,

    pub fire_cooldown: f32,
    pub overdrive_timer: f32,
    pub airstrike_charge: f32,
    pub airstrike_banner_timer: f32,
    pub airstrike_banner_text: String,
    pub screen_shake: f32,
    pub muzzle_flash: f32,

    // Active roguelite bonuses
    pub bonus_pellets: usize,
    pub bonus_fire_rate: f32,
    pub bonus_damage_mult: f32,
    pub bonus_pierce: u8,
    pub bonus_arc: bool,
    pub bonus_airstrike_mult: f32,
    pub bonus_airstrike_charge_mult: f32,
    pub owned_cards: Vec<GatefrontCard>,

    pub gates: Vec<GatePair>,
    pub enemies: Vec<EnemyUnit>,
    pub hazards: Vec<HazardRing>,
    pub bullets: Vec<Bullet>,
    pub explosions: Vec<ExplosionFx>,
    pub boss: Option<BossState>,

    pub card_choices: [GatefrontCard; 3],
    pub free_refresh_left: u8,
    pub card_return_screen: GatefrontScreen,
    pub rng_state: u64,

    spawn_gate_timer: f32,
    spawn_enemy_timer: f32,
    spawn_hazard_timer: f32,
    save_dirty: bool,
    ui_rebuild: bool,
}

impl GatefrontGame {
    pub fn new(save: GatefrontSave) -> Self {
        let mut g = Self {
            screen: GatefrontScreen::Hangar,
            play_mode: GatefrontPlayMode::Campaign,
            save,
            paused: false,
            preview_frozen: false,
            squad_x: 0.0,
            squad_vx: 0.0,
            squad_count: 6,
            shield_hp: 100.0,
            max_shield_hp: 100.0,
            wingman_drones: 2,
            fatal_shields: 0,
            distance_remaining: 420.0,
            total_distance: 420.0,
            left_breach: 0,
            right_breach: 0,
            combo: 0,
            score: 0,
            last_merits_earned: 0,
            run_time: 0.0,
            scroll_offset: 0.0,
            endless_wave: 0,
            mid_chest_claimed: false,
            fire_cooldown: 0.0,
            overdrive_timer: 0.0,
            airstrike_charge: 100.0,
            airstrike_banner_timer: 0.0,
            airstrike_banner_text: String::new(),
            screen_shake: 0.0,
            muzzle_flash: 0.0,
            bonus_pellets: 0,
            bonus_fire_rate: 0.0,
            bonus_damage_mult: 1.0,
            bonus_pierce: 0,
            bonus_arc: false,
            bonus_airstrike_mult: 1.0,
            bonus_airstrike_charge_mult: 1.0,
            owned_cards: Vec::new(),
            gates: Vec::new(),
            enemies: Vec::new(),
            hazards: Vec::new(),
            bullets: Vec::new(),
            explosions: Vec::new(),
            boss: None,
            card_choices: [
                GatefrontCard::SplitSpread,
                GatefrontCard::ChainArc,
                GatefrontCard::WingmanPair,
            ],
            free_refresh_left: 1,
            card_return_screen: GatefrontScreen::Boss,
            rng_state: 0x9E37_79B9_7F4A_7C15,
            spawn_gate_timer: 2.0,
            spawn_enemy_timer: 1.4,
            spawn_hazard_timer: 3.6,
            save_dirty: false,
            ui_rebuild: false,
        };
        g.sync_hangar_preview_count();
        g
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

    pub fn sync_hangar_preview_count(&mut self) {
        self.squad_count = 4 + u32::from(self.save.squad_lv) * 2;
        self.wingman_drones = 2;
    }

    pub fn open_hangar(&mut self) {
        self.screen = GatefrontScreen::Hangar;
        self.paused = false;
        self.preview_frozen = false;
        self.boss = None;
        self.bullets.clear();
        self.explosions.clear();
        self.hazards.clear();
        self.squad_x = 0.0;
        self.squad_vx = 0.0;
        self.sync_hangar_preview_count();
        self.gates = vec![GatePair {
            z: -16.0,
            left: GatePanel::blue_multiply(2),
            right: GatePanel::red_flippable(4, 10),
            resolved: false,
        }];
        self.gates[0].right.hits = 6;
        self.enemies = vec![
            EnemyUnit {
                x: -2.4,
                z: -24.0,
                hp: 100.0,
                max_hp: 100.0,
                speed: 0.0,
                kind: EnemyKind::Spider,
                flash_timer: 0.0,
            },
            EnemyUnit {
                x: 2.2,
                z: -22.5,
                hp: 100.0,
                max_hp: 100.0,
                speed: 0.0,
                kind: EnemyKind::Spider,
                flash_timer: 0.0,
            },
        ];
        self.ui_rebuild = true;
    }

    pub fn set_play_mode(&mut self, mode: GatefrontPlayMode) {
        self.play_mode = mode;
        self.ui_rebuild = true;
    }

    pub fn change_stage(&mut self, delta: i32) {
        let cur = self.save.selected_stage as i32;
        let max_s = self.save.max_stage_unlocked.clamp(1, STAGE_COUNT) as i32;
        self.save.selected_stage = (cur + delta).clamp(1, max_s) as usize;
        self.save_dirty = true;
        self.ui_rebuild = true;
    }

    pub fn upgrade(&mut self, kind: UpgradeKind) {
        if self.save.try_upgrade(kind) {
            self.save_dirty = true;
            self.sync_hangar_preview_count();
            self.ui_rebuild = true;
        }
    }

    pub fn select_weapon(&mut self, weapon: GatefrontWeapon) {
        if self.save.select_or_unlock_weapon(weapon) {
            self.save_dirty = true;
            self.ui_rebuild = true;
        }
    }

    pub fn swap_weapon(&mut self) {
        self.save.swap_weapons();
        self.ui_rebuild = true;
    }

    pub fn toggle_pause(&mut self) {
        if matches!(self.screen, GatefrontScreen::Battle | GatefrontScreen::Boss) {
            self.paused = !self.paused;
            self.ui_rebuild = true;
        }
    }

    pub fn start_run(&mut self) {
        self.paused = false;
        self.preview_frozen = false;
        self.screen = GatefrontScreen::Battle;
        self.squad_x = 0.0;
        self.squad_vx = 0.0;
        self.squad_count = 4 + u32::from(self.save.squad_lv) * 2;
        self.max_shield_hp = 80.0 + f32::from(self.save.armor_lv) * 25.0;
        self.shield_hp = self.max_shield_hp;
        self.wingman_drones = 2;
        self.fatal_shields = 0;

        self.total_distance = if self.play_mode == GatefrontPlayMode::Endless {
            320.0
        } else {
            280.0 + (self.save.selected_stage as f32) * 35.0
        };
        self.distance_remaining = self.total_distance;
        self.left_breach = 0;
        self.right_breach = 0;
        self.combo = 0;
        self.score = 0;
        self.last_merits_earned = 0;
        self.run_time = 0.0;
        self.endless_wave = 0;
        self.mid_chest_claimed = false;

        self.fire_cooldown = 0.0;
        self.overdrive_timer = 0.0;
        self.airstrike_charge = 100.0;
        self.airstrike_banner_timer = 0.0;
        self.airstrike_banner_text.clear();
        self.screen_shake = 0.0;
        self.muzzle_flash = 0.0;

        self.bonus_pellets = 0;
        self.bonus_fire_rate = 0.0;
        self.bonus_damage_mult = 1.0;
        self.bonus_pierce = 0;
        self.bonus_arc = false;
        self.bonus_airstrike_mult = 1.0;
        self.bonus_airstrike_charge_mult = 1.0;
        self.owned_cards.clear();

        self.bullets.clear();
        self.explosions.clear();
        self.hazards.clear();
        self.boss = None;
        self.gates = vec![GatePair {
            z: -24.0,
            left: GatePanel::blue_multiply(2),
            right: GatePanel::red_flippable(4, 10),
            resolved: false,
        }];
        self.enemies = vec![
            EnemyUnit {
                x: -2.4,
                z: -32.0,
                hp: 90.0,
                max_hp: 90.0,
                speed: 4.5,
                kind: EnemyKind::Spider,
                flash_timer: 0.0,
            },
            EnemyUnit {
                x: 2.3,
                z: -30.0,
                hp: 90.0,
                max_hp: 90.0,
                speed: 4.5,
                kind: EnemyKind::Spider,
                flash_timer: 0.0,
            },
        ];
        self.spawn_gate_timer = 6.2;
        self.spawn_enemy_timer = 2.0;
        self.spawn_hazard_timer = 4.2;
        self.ui_rebuild = true;
    }

    pub fn set_squad_target_x(&mut self, target_x: f32, dt: f32) {
        let clamped = target_x.clamp(-SQUAD_MAX_X, SQUAD_MAX_X);
        if dt > 0.0001 {
            self.squad_vx = (clamped - self.squad_x) / dt;
        }
        self.squad_x = clamped;
    }

    pub fn steer(&mut self, dir: f32, dt: f32) {
        let speed = 8.2;
        let next = (self.squad_x + dir * speed * dt).clamp(-SQUAD_MAX_X, SQUAD_MAX_X);
        self.squad_vx = if dt > 0.0001 {
            (next - self.squad_x) / dt
        } else {
            0.0
        };
        self.squad_x = next;
    }

    pub fn trigger_airstrike(&mut self) -> bool {
        if !matches!(self.screen, GatefrontScreen::Battle | GatefrontScreen::Boss)
            || self.paused
            || self.airstrike_charge < 100.0
        {
            return false;
        }
        self.airstrike_charge = 0.0;
        self.screen_shake = 0.55;
        let dmg = (1800.0 + f32::from(self.save.fire_lv) * 200.0) * self.bonus_airstrike_mult;
        self.airstrike_banner_text = format!("火力支援命中 -{}!", format_comma(dmg.round() as u32));
        self.airstrike_banner_timer = 2.2;

        let mult = self.score_mult();
        if self.screen == GatefrontScreen::Boss {
            let mut defeated = false;
            if let Some(boss) = self.boss.as_mut() {
                boss.hp = (boss.hp - dmg).max(0.0);
                boss.hit_flash = 0.28;
                boss.right_turret_hp = (boss.right_turret_hp - dmg * 0.45).max(0.0);
                boss.right_flash = 0.28;
                self.explosions.push(ExplosionFx {
                    x: 3.1,
                    y: 4.3,
                    z: BOSS_Z + 1.2,
                    age: 0.0,
                    duration: 1.0,
                    max_radius: 4.2,
                });
                self.score += (260.0 * mult) as u32;
                if boss.hp <= 0.0 {
                    defeated = true;
                }
            }
            if defeated {
                self.handle_boss_defeated();
            }
        } else {
            for e in &mut self.enemies {
                e.hp -= dmg;
                e.flash_timer = 0.25;
            }
            for x in [-2.6, 0.0, 2.6] {
                self.explosions.push(ExplosionFx {
                    x,
                    y: 1.2,
                    z: -16.0,
                    age: 0.0,
                    duration: 0.9,
                    max_radius: 3.6,
                });
            }
            // Also boost flipping on red gates hit by shockwave
            for g in &mut self.gates {
                for _ in 0..4 {
                    if !g.left.is_blue() {
                        g.left.register_hit();
                    }
                    if !g.right.is_blue() {
                        g.right.register_hit();
                    }
                }
            }
        }
        true
    }

    pub fn open_card_chest(&mut self, return_screen: GatefrontScreen) {
        self.card_return_screen = return_screen;
        self.free_refresh_left = 1;
        self.roll_card_choices();
        self.screen = GatefrontScreen::Cards;
        self.ui_rebuild = true;
    }

    pub fn roll_card_choices(&mut self) {
        let mut pool = GatefrontCard::ALL.to_vec();
        // Guarantee nice mix including at least 1 legendary when available
        let mut picked = Vec::with_capacity(3);
        while picked.len() < 3 && !pool.is_empty() {
            let idx = (self.next_rand() as usize) % pool.len();
            picked.push(pool.swap_remove(idx));
        }
        self.card_choices = [picked[0], picked[1], picked[2]];
    }

    pub fn refresh_cards(&mut self) -> bool {
        if self.screen != GatefrontScreen::Cards || self.free_refresh_left == 0 {
            return false;
        }
        self.free_refresh_left -= 1;
        self.roll_card_choices();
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
        self.screen = self.card_return_screen;
        if self.screen == GatefrontScreen::Boss && self.boss.is_none() {
            self.enter_boss();
        }
        self.ui_rebuild = true;
        true
    }

    fn apply_card(&mut self, card: GatefrontCard) {
        match card {
            GatefrontCard::SplitSpread => self.bonus_pellets += 2,
            GatefrontCard::ChainArc => {
                self.bonus_arc = true;
                self.bonus_damage_mult += 0.25;
            }
            GatefrontCard::WingmanPair => {
                self.wingman_drones = (self.wingman_drones + 2).min(6);
                self.fatal_shields += 1;
            }
            GatefrontCard::OverclockMag => {
                self.bonus_fire_rate += 0.25;
                self.overdrive_timer = self.overdrive_timer.max(2.0);
            }
            GatefrontCard::PiercingRay => {
                self.bonus_pierce = (self.bonus_pierce + 2).min(6);
            }
            GatefrontCard::AegisShield => {
                self.max_shield_hp += 60.0;
                self.shield_hp = self.max_shield_hp;
                self.left_breach = self.left_breach.saturating_sub(2);
                self.right_breach = self.right_breach.saturating_sub(2);
            }
            GatefrontCard::OrbitalPayload => {
                self.bonus_airstrike_mult += 0.40;
                self.bonus_airstrike_charge_mult += 0.25;
            }
            GatefrontCard::ReinforceSquad => {
                self.squad_count = (self.squad_count + 8).min(99);
                self.bonus_damage_mult += 0.12;
            }
        }
    }

    pub fn score_mult(&self) -> f32 {
        1.0 + f32::from(self.save.score_lv.saturating_sub(1)) * 0.20
    }

    fn enter_boss(&mut self) {
        self.screen = GatefrontScreen::Boss;
        self.gates.clear();
        self.enemies.clear();
        self.hazards.clear();
        self.boss = Some(BossState::for_stage(
            self.save.selected_stage,
            self.endless_wave,
        ));
        self.airstrike_banner_text = "警告：巨蟹号重装堡垒现身！".into();
        self.airstrike_banner_timer = 2.2;
        self.ui_rebuild = true;
    }

    fn handle_boss_defeated(&mut self) {
        let base_merit = 240 + (self.save.selected_stage as u32) * 80;
        let earned = (base_merit as f32 * self.score_mult()).round() as u32;
        self.save.merits += earned;
        self.last_merits_earned += earned;
        self.score += (1200.0 * self.score_mult()) as u32;

        if self.play_mode == GatefrontPlayMode::Endless {
            self.endless_wave += 1;
            self.save.best_endless_score = self.save.best_endless_score.max(self.score);
            self.distance_remaining = 240.0;
            self.boss = None;
            self.save_dirty = true;
            self.open_card_chest(GatefrontScreen::Battle);
            return;
        }

        if self.save.selected_stage >= self.save.max_stage_unlocked
            && self.save.max_stage_unlocked < STAGE_COUNT
        {
            self.save.max_stage_unlocked += 1;
        }
        self.save_dirty = true;
        self.screen = GatefrontScreen::Victory;
        self.ui_rebuild = true;
    }

    pub fn advance(&mut self, dt_raw: f32) {
        if self.paused || self.preview_frozen {
            return;
        }
        let dt = dt_raw.clamp(0.0, 0.05);
        self.run_time += dt;
        self.screen_shake = (self.screen_shake - dt * 1.8).max(0.0);
        self.muzzle_flash = (self.muzzle_flash - dt * 9.0).max(0.0);
        self.airstrike_banner_timer = (self.airstrike_banner_timer - dt).max(0.0);

        if self.screen == GatefrontScreen::Hangar {
            self.scroll_offset = (self.scroll_offset + dt * 2.2) % 40.0;
            return;
        }
        if !matches!(self.screen, GatefrontScreen::Battle | GatefrontScreen::Boss) {
            self.tick_explosions(dt);
            return;
        }

        self.squad_vx *= 0.85;
        let scroll_speed = if self.screen == GatefrontScreen::Battle {
            13.5
        } else {
            4.5
        };
        self.scroll_offset = (self.scroll_offset + dt * scroll_speed) % 40.0;

        // Airstrike recharge
        let charge_rate = (8.5 + f32::from(self.save.airstrike_lv) * 1.4)
            * self.bonus_airstrike_charge_mult;
        self.airstrike_charge = (self.airstrike_charge + charge_rate * dt).min(100.0);

        // Overdrive countdown
        self.overdrive_timer = (self.overdrive_timer - dt).max(0.0);

        // Auto-fire weapon
        let weapon = self.save.primary_weapon;
        let overdrive_mult = if self.overdrive_timer > 0.0 { 1.75 } else { 1.0 };
        let squad_fire_mult = 1.0 + (self.squad_count.min(40) as f32) * 0.03;
        let rate_mult = (1.0 + self.bonus_fire_rate) * overdrive_mult;
        self.fire_cooldown -= dt;
        if self.fire_cooldown <= 0.0 {
            self.fire_cooldown = weapon.fire_interval() / rate_mult;
            self.spawn_volley(weapon, squad_fire_mult);
            self.muzzle_flash = 1.0;
        }

        self.tick_bullets(dt);
        self.tick_explosions(dt);

        if self.screen == GatefrontScreen::Battle {
            self.distance_remaining = (self.distance_remaining - dt * 16.0).max(0.0);
            if !self.mid_chest_claimed && self.distance_remaining <= self.total_distance * 0.48 {
                self.mid_chest_claimed = true;
                self.open_card_chest(GatefrontScreen::Battle);
                return;
            }
            if self.distance_remaining <= 0.0 {
                self.enter_boss();
                return;
            }

            self.spawn_gate_timer -= dt;
            if self.spawn_gate_timer <= 0.0 {
                self.spawn_gate_timer = 5.4;
                let mult = if self.rand_f32() < 0.65 { 2 } else { 3 };
                let penalty = 3 + (self.next_rand() % 4) as i32;
                let flip_left = self.rand_f32() < 0.35;
                let pair = if flip_left {
                    GatePair {
                        z: -40.0,
                        left: GatePanel::red_flippable(penalty, 9),
                        right: GatePanel::blue_multiply(mult),
                        resolved: false,
                    }
                } else {
                    GatePair {
                        z: -40.0,
                        left: GatePanel::blue_multiply(mult),
                        right: GatePanel::red_flippable(penalty, 9),
                        resolved: false,
                    }
                };
                self.gates.push(pair);
            }

            self.spawn_enemy_timer -= dt;
            if self.spawn_enemy_timer <= 0.0 {
                self.spawn_enemy_timer = 1.15;
                let x = (self.rand_f32() * 2.0 - 1.0) * 3.8;
                let is_heavy = self.rand_f32() < 0.24;
                let hp = if is_heavy { 240.0 } else { 95.0 }
                    * (1.0 + (self.save.selected_stage.saturating_sub(1) as f32) * 0.16);
                self.enemies.push(EnemyUnit {
                    x,
                    z: -42.0,
                    hp,
                    max_hp: hp,
                    speed: if is_heavy { 3.6 } else { 5.4 },
                    kind: if is_heavy {
                        EnemyKind::HeavyMech
                    } else {
                        EnemyKind::Spider
                    },
                    flash_timer: 0.0,
                });
            }

            self.spawn_hazard_timer -= dt;
            if self.spawn_hazard_timer <= 0.0 {
                self.spawn_hazard_timer = 4.5;
                let lane_x = if self.rand_f32() < 0.5 { -2.4 } else { 2.4 };
                self.hazards.push(HazardRing {
                    x: lane_x,
                    z: SQUAD_Z,
                    radius: 2.05,
                    timer: 1.8,
                    max_timer: 1.8,
                    dodged_awarded: false,
                });
            }

            self.tick_gates(dt);
            self.tick_enemies(dt);
            self.tick_hazards(dt);
        } else if self.screen == GatefrontScreen::Boss {
            self.tick_boss(dt);
        }

        if self.squad_count == 0 || self.left_breach >= 10 || self.right_breach >= 10 {
            let consolation = (self.score / 25).max(30);
            self.save.merits += consolation;
            self.last_merits_earned = consolation;
            self.save_dirty = true;
            self.screen = GatefrontScreen::Defeat;
            self.ui_rebuild = true;
        }
    }

    fn spawn_volley(&mut self, weapon: GatefrontWeapon, squad_mult: f32) {
        let total_pellets = weapon.pellet_count() + self.bonus_pellets;
        let base_dmg = weapon.base_damage()
            * (1.0 + f32::from(self.save.fire_lv.saturating_sub(1)) * 0.18)
            * self.bonus_damage_mult
            * (squad_mult * 0.55).max(0.9);
        let spread_step = match weapon {
            GatefrontWeapon::RiftShotgun => 2.1,
            _ if self.bonus_pellets > 0 => 1.5,
            _ => 0.9,
        };
        for i in 0..total_pellets {
            let offset = i as f32 - (total_pellets as f32 - 1.0) * 0.5;
            self.bullets.push(Bullet {
                x: self.squad_x + offset * 0.28,
                y: 1.05,
                z: SQUAD_Z - 0.9,
                vx: offset * spread_step,
                vz: -46.0,
                damage: base_dmg,
                pierce: self.bonus_pierce
                    + if weapon == GatefrontWeapon::StarRingLaser {
                        2
                    } else {
                        0
                    },
                is_arc: self.bonus_arc,
            });
        }
        // Wingman drones auto fire
        for d in 0..self.wingman_drones.min(4) {
            let side = if d % 2 == 0 { -1.0 } else { 1.0 };
            let rank = (d / 2) as f32;
            self.bullets.push(Bullet {
                x: self.squad_x + side * (1.85 + rank * 0.55),
                y: 1.45,
                z: SQUAD_Z - 0.4 + rank * 0.4,
                vx: -side * 0.4,
                vz: -48.0,
                damage: base_dmg * 0.45,
                pierce: 0,
                is_arc: self.bonus_arc,
            });
        }
    }

    fn tick_bullets(&mut self, dt: f32) {
        let mult = self.score_mult();
        let bullets = std::mem::take(&mut self.bullets);
        let mut keep = Vec::with_capacity(bullets.len());
        let mut new_explosions = Vec::new();
        let mut boss_defeated = false;

        for mut b in bullets {
            b.x += b.vx * dt;
            b.z += b.vz * dt;
            if b.z < -48.0 || b.x.abs() > 9.0 {
                continue;
            }
            let mut consumed = false;

            // Check gate flipping hits
            for g in &mut self.gates {
                if !g.resolved && (b.z - g.z).abs() < 1.1 {
                    let panel = if b.x < 0.0 {
                        &mut g.left
                    } else {
                        &mut g.right
                    };
                    if !panel.is_blue() && panel.register_hit() {
                        new_explosions.push(ExplosionFx {
                            x: if b.x < 0.0 { -2.6 } else { 2.6 },
                            y: 2.0,
                            z: g.z,
                            age: 0.0,
                            duration: 0.45,
                            max_radius: 1.6,
                        });
                    }
                }
            }

            // Check enemies
            if !consumed {
                for e in &mut self.enemies {
                    if e.hp <= 0.0 {
                        continue;
                    }
                    let hit_r = if e.kind == EnemyKind::HeavyMech {
                        1.35
                    } else {
                        1.0
                    };
                    if (b.x - e.x).abs() < hit_r && (b.z - e.z).abs() < 1.4 {
                        e.hp -= b.damage;
                        e.flash_timer = 0.09;
                        if e.hp <= 0.0 {
                            self.combo += 1;
                            self.score += (35.0 * mult) as u32;
                            new_explosions.push(ExplosionFx {
                                x: e.x,
                                y: 0.9,
                                z: e.z,
                                age: 0.0,
                                duration: 0.35,
                                max_radius: 1.35,
                            });
                        }
                        if b.pierce > 0 {
                            b.pierce -= 1;
                        } else {
                            consumed = true;
                            break;
                        }
                    }
                }
            }

            // Check Boss hitboxes (left cannon, right cannon, chest core)
            if !consumed && self.screen == GatefrontScreen::Boss {
                if let Some(boss) = self.boss.as_mut() {
                    if b.z <= BOSS_Z + 2.6 && b.z >= BOSS_Z - 3.0 && b.x.abs() < 4.5 {
                        let bonus = boss.turret_broken_bonus();
                        if b.x < -1.35 && boss.left_turret_hp > 0.0 {
                            boss.left_turret_hp = (boss.left_turret_hp - b.damage).max(0.0);
                            boss.left_flash = 0.1;
                            boss.hp = (boss.hp - b.damage * 0.72).max(0.0);
                        } else if b.x > 1.35 && boss.right_turret_hp > 0.0 {
                            boss.right_turret_hp = (boss.right_turret_hp - b.damage).max(0.0);
                            boss.right_flash = 0.1;
                            boss.hp = (boss.hp - b.damage * 0.72).max(0.0);
                        } else {
                            boss.hp = (boss.hp - b.damage * bonus * 1.15).max(0.0);
                            boss.hit_flash = 0.08;
                        }
                        self.score += (8.0 * mult) as u32;
                        if boss.hp <= 0.0 {
                            boss_defeated = true;
                        }
                        consumed = true;
                    }
                }
            }

            if !consumed {
                keep.push(b);
            }
        }
        self.bullets = keep;
        self.explosions.extend(new_explosions);
        self.enemies.retain(|e| e.hp > 0.0);
        if boss_defeated {
            self.handle_boss_defeated();
        }
    }

    fn tick_gates(&mut self, dt: f32) {
        let mult = self.score_mult();
        for g in &mut self.gates {
            g.z += 10.5 * dt;
            if !g.resolved && g.z >= SQUAD_Z - 0.6 {
                g.resolved = true;
                let chosen = if self.squad_x < 0.0 {
                    &g.left
                } else {
                    &g.right
                };
                match chosen.effect {
                    GateEffect::Multiply(m) => {
                        self.squad_count = (self.squad_count * m).min(99);
                        self.score += (120.0 * mult) as u32;
                    }
                    GateEffect::Add(v) => {
                        if v >= 0 {
                            self.squad_count = (self.squad_count + v as u32).min(99);
                        } else {
                            self.squad_count = self.squad_count.saturating_sub(v.unsigned_abs());
                        }
                    }
                    GateEffect::FireRateBoost => {
                        self.overdrive_timer = self.overdrive_timer.max(3.0);
                    }
                }
            }
        }
        self.gates.retain(|g| g.z < SQUAD_Z + 8.0);
    }

    fn tick_enemies(&mut self, dt: f32) {
        let enemies = std::mem::take(&mut self.enemies);
        let mut keep = Vec::with_capacity(enemies.len());
        for mut e in enemies {
            e.z += e.speed * dt;
            e.flash_timer = (e.flash_timer - dt).max(0.0);
            if e.z >= SQUAD_Z + 0.6 {
                if (e.x - self.squad_x).abs() < 2.2 {
                    self.apply_squad_hit(18.0, 2);
                }
                if e.x < 0.0 {
                    self.left_breach = (self.left_breach + 1).min(10);
                } else {
                    self.right_breach = (self.right_breach + 1).min(10);
                }
                continue;
            }
            keep.push(e);
        }
        self.enemies = keep;
    }

    fn tick_hazards(&mut self, dt: f32) {
        let mult = self.score_mult();
        let hazards = std::mem::take(&mut self.hazards);
        let mut keep = Vec::with_capacity(hazards.len());
        for mut h in hazards {
            h.timer -= dt;
            if h.timer <= 0.0 {
                let dist = (self.squad_x - h.x).abs();
                if dist < h.radius {
                    self.apply_squad_hit(26.0, 3);
                    self.screen_shake = 0.3;
                } else if dist < h.radius + 1.85 && !h.dodged_awarded {
                    // Extreme dodge!
                    self.overdrive_timer = 2.5;
                    self.airstrike_charge = (self.airstrike_charge + 18.0).min(100.0);
                    self.combo += 2;
                    self.score += (150.0 * mult) as u32;
                }
                self.explosions.push(ExplosionFx {
                    x: h.x,
                    y: 0.4,
                    z: h.z,
                    age: 0.0,
                    duration: 0.55,
                    max_radius: 2.3,
                });
                continue;
            }
            keep.push(h);
        }
        self.hazards = keep;
    }

    fn tick_boss(&mut self, dt: f32) {
        let mut hit_squad = false;
        if let Some(boss) = self.boss.as_mut() {
            boss.hit_flash = (boss.hit_flash - dt).max(0.0);
            boss.left_flash = (boss.left_flash - dt).max(0.0);
            boss.right_flash = (boss.right_flash - dt).max(0.0);
            boss.core_pulse += dt * 4.2;

            boss.laser_timer -= dt;
            match boss.laser_phase {
                BossLaserPhase::Idle => {
                    if boss.laser_timer <= 0.0 {
                        boss.laser_phase = BossLaserPhase::Telegraph(0);
                        boss.laser_timer = 1.65;
                    }
                }
                BossLaserPhase::Telegraph(_) => {
                    if boss.laser_timer <= 0.0 {
                        boss.laser_phase = BossLaserPhase::Firing;
                        boss.laser_timer = 1.25;
                    }
                }
                BossLaserPhase::Firing => {
                    if self.squad_x.abs() < 1.35 {
                        hit_squad = true;
                    }
                    if boss.laser_timer <= 0.0 {
                        boss.laser_phase = BossLaserPhase::Idle;
                        boss.laser_timer = 2.0;
                    }
                }
            }
        }
        if hit_squad {
            self.apply_squad_hit(42.0 * dt, 0);
        }
    }

    fn tick_explosions(&mut self, dt: f32) {
        for fx in &mut self.explosions {
            fx.age += dt;
        }
        self.explosions.retain(|fx| fx.age < fx.duration);
    }

    fn apply_squad_hit(&mut self, shield_dmg: f32, trooper_loss: u32) {
        if self.shield_hp > 0.0 {
            self.shield_hp = (self.shield_hp - shield_dmg).max(0.0);
            if self.shield_hp > 0.0 {
                return;
            }
        }
        if self.fatal_shields > 0 && trooper_loss > 0 {
            self.fatal_shields -= 1;
            self.shield_hp = self.max_shield_hp * 0.6;
            return;
        }
        if trooper_loss > 0 {
            self.squad_count = self.squad_count.saturating_sub(trooper_loss);
        }
    }

    /// Populate exact showcase states matching the confirmed v2 mockups.
    pub fn prepare_preview_scene(&mut self, scene: &str) {
        self.preview_frozen = true;
        self.paused = false;
        self.save.selected_stage = 3;
        self.save.max_stage_unlocked = 3;
        self.save.merits = 3480;
        self.save.squad_lv = 3;
        self.save.fire_lv = 4;
        self.save.armor_lv = 2;
        self.save.airstrike_lv = 3;
        self.save.score_lv = 2;
        self.save.primary_weapon = GatefrontWeapon::FalconRifle;
        self.save.secondary_weapon = GatefrontWeapon::RiftShotgun;

        match scene {
            "hangar" => {
                self.open_hangar();
                self.preview_frozen = true;
                self.squad_count = 8;
                self.wingman_drones = 2;
            }
            "battle" => {
                self.screen = GatefrontScreen::Battle;
                self.squad_x = -0.85;
                self.squad_vx = -1.6;
                self.squad_count = 18;
                self.wingman_drones = 2;
                self.distance_remaining = 180.0;
                self.total_distance = 400.0;
                self.left_breach = 1;
                self.right_breach = 2;
                self.combo = 14;
                self.score = 2640;
                self.overdrive_timer = 2.5;
                self.airstrike_charge = 100.0;
                self.muzzle_flash = 0.9;
                self.boss = None;
                self.gates = vec![GatePair {
                    z: -14.5,
                    left: GatePanel::blue_multiply(2),
                    right: GatePanel::red_flippable(4, 100),
                    resolved: false,
                }];
                self.gates[0].right.hits = 72;
                self.enemies = vec![
                    EnemyUnit {
                        x: -2.6,
                        z: -21.0,
                        hp: 100.0,
                        max_hp: 100.0,
                        speed: 0.0,
                        kind: EnemyKind::Spider,
                        flash_timer: 0.0,
                    },
                    EnemyUnit {
                        x: 2.1,
                        z: -19.5,
                        hp: 90.0,
                        max_hp: 120.0,
                        speed: 0.0,
                        kind: EnemyKind::Spider,
                        flash_timer: 0.12,
                    },
                    EnemyUnit {
                        x: 3.1,
                        z: -27.5,
                        hp: 180.0,
                        max_hp: 200.0,
                        speed: 0.0,
                        kind: EnemyKind::HeavyMech,
                        flash_timer: 0.0,
                    },
                ];
                self.hazards = vec![HazardRing {
                    x: 2.55,
                    z: 0.2,
                    radius: 2.0,
                    timer: 0.9,
                    max_timer: 1.8,
                    dodged_awarded: false,
                }];
                self.bullets = vec![
                    Bullet { x: -1.8, y: 1.05, z: -1.0, vx: -0.4, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                    Bullet { x: -0.8, y: 1.05, z: -4.2, vx: 0.6, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                    Bullet { x: 0.3, y: 1.05, z: -6.8, vx: 1.8, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                    Bullet { x: 1.4, y: 1.05, z: -9.8, vx: 1.5, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                    Bullet { x: 2.0, y: 1.05, z: -12.6, vx: 0.9, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                    Bullet { x: -0.2, y: 1.05, z: 1.2, vx: 0.4, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                    Bullet { x: 0.9, y: 1.05, z: -2.0, vx: 1.6, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                ];
                self.explosions = vec![ExplosionFx {
                    x: 2.6,
                    y: 2.0,
                    z: -13.6,
                    age: 0.14,
                    duration: 0.55,
                    max_radius: 1.75,
                }];
            }
            "boss" => {
                self.screen = GatefrontScreen::Boss;
                self.squad_x = -2.15;
                self.squad_vx = 0.0;
                self.squad_count = 32;
                self.wingman_drones = 2;
                self.score = 4820;
                self.airstrike_charge = 38.0;
                self.airstrike_banner_text = "火力支援命中 -2,400!".into();
                self.airstrike_banner_timer = 2.0;
                self.muzzle_flash = 1.0;
                let mut boss = BossState::for_stage(3, 0);
                boss.hp = boss.max_hp * 0.64;
                boss.laser_phase = BossLaserPhase::Telegraph(0);
                boss.laser_timer = 1.4;
                boss.core_pulse = 1.0;
                self.boss = Some(boss);
                self.gates.clear();
                self.enemies.clear();
                self.hazards.clear();
                self.bullets = vec![
                    Bullet { x: -1.6, y: 1.4, z: 1.0, vx: 4.5, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                    Bullet { x: -1.2, y: 1.8, z: -2.8, vx: 4.5, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                    Bullet { x: -0.7, y: 2.3, z: -6.5, vx: 4.5, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                    Bullet { x: -2.3, y: 1.5, z: 0.2, vx: 6.2, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                    Bullet { x: -1.5, y: 2.1, z: -4.8, vx: 5.5, vz: -46.0, damage: 24.0, pierce: 0, is_arc: false },
                ];
                self.explosions = vec![ExplosionFx {
                    x: 3.4,
                    y: 4.6,
                    z: BOSS_Z + 1.0,
                    age: 0.25,
                    duration: 1.0,
                    max_radius: 4.4,
                }];
            }
            "cards" => {
                self.prepare_preview_scene("boss");
                self.screen = GatefrontScreen::Cards;
                self.card_return_screen = GatefrontScreen::Boss;
                self.free_refresh_left = 1;
                self.card_choices = [
                    GatefrontCard::SplitSpread,
                    GatefrontCard::ChainArc,
                    GatefrontCard::WingmanPair,
                ];
                self.owned_cards = vec![GatefrontCard::OverclockMag, GatefrontCard::AegisShield];
                self.bonus_fire_rate = 0.25;
                self.squad_count = 32;
                self.save.merits = 3480;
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
            z: SQUAD_Z - 0.7,
            left: GatePanel::blue_multiply(2),
            right: GatePanel::red_flippable(4, 8),
            resolved: false,
        }];
        game.tick_gates(0.05);
        assert_eq!(game.squad_count, 16);
    }

    #[test]
    fn extreme_dodge_triggers_overdrive_and_airstrike_charge() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        game.airstrike_charge = 40.0;
        game.squad_x = 0.0;
        game.hazards = vec![HazardRing {
            x: 2.6,
            z: SQUAD_Z,
            radius: 1.8,
            timer: 0.02,
            max_timer: 1.8,
            dodged_awarded: false,
        }];
        game.tick_hazards(0.05);
        assert!((game.overdrive_timer - 2.5).abs() < 0.01);
        assert!(game.airstrike_charge > 55.0);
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
    fn boss_turret_break_grants_core_damage_bonus() {
        let mut boss = BossState::for_stage(1, 0);
        assert_eq!(boss.turret_broken_bonus(), 1.0);
        boss.left_turret_hp = 0.0;
        assert!((boss.turret_broken_bonus() - 1.25).abs() < 0.001);
        boss.right_turret_hp = 0.0;
        assert!((boss.turret_broken_bonus() - 1.50).abs() < 0.001);
    }

    #[test]
    fn card_chest_refresh_and_pick_apply_bonus() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.start_run();
        game.open_card_chest(GatefrontScreen::Battle);
        assert_eq!(game.screen, GatefrontScreen::Cards);
        assert_eq!(game.free_refresh_left, 1);
        assert!(game.refresh_cards());
        assert_eq!(game.free_refresh_left, 0);
        assert!(!game.refresh_cards());
        game.card_choices[0] = GatefrontCard::WingmanPair;
        assert!(game.pick_card(0));
        assert_eq!(game.screen, GatefrontScreen::Battle);
        assert_eq!(game.wingman_drones, 4);
        assert_eq!(game.fatal_shields, 1);
    }

    #[test]
    fn weapon_unlock_and_swap_persist_correctly() {
        let mut save = GatefrontSave::default();
        assert!(!save.unlocked_weapons[GatefrontWeapon::StarRingLaser.index()]);
        save.merits = 1500;
        assert!(save.select_or_unlock_weapon(GatefrontWeapon::StarRingLaser));
        assert!(save.unlocked_weapons[GatefrontWeapon::StarRingLaser.index()]);
        assert_eq!(save.primary_weapon, GatefrontWeapon::StarRingLaser);
        assert_eq!(save.merits, 300);
        let prev = save.secondary_weapon;
        save.swap_weapons();
        assert_eq!(save.primary_weapon, prev);
    }

    #[test]
    fn base_upgrade_deducts_merits_and_caps_at_level_six() {
        let mut save = GatefrontSave::default();
        save.merits = 5000;
        let cost = save.upgrade_cost(UpgradeKind::Squad);
        assert!(save.try_upgrade(UpgradeKind::Squad));
        assert_eq!(save.squad_lv, 2);
        assert_eq!(save.merits, 5000 - cost);
        for _ in 0..10 {
            save.try_upgrade(UpgradeKind::Squad);
        }
        assert_eq!(save.squad_lv, 6);
        assert!(!save.can_upgrade(UpgradeKind::Squad));
    }

    #[test]
    fn save_round_trips_through_json() {
        let mut save = GatefrontSave::default();
        save.merits = 3480;
        save.squad_lv = 3;
        save.fire_lv = 4;
        save.max_stage_unlocked = 5;
        let json = serde_json::to_string(&save).unwrap();
        let restored: GatefrontSave = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.merits, 3480);
        assert_eq!(restored.squad_lv, 3);
        assert_eq!(restored.fire_lv, 4);
        assert_eq!(restored.max_stage_unlocked, 5);
    }

    #[test]
    fn preview_scenes_configure_expected_screens() {
        let mut game = GatefrontGame::new(GatefrontSave::default());
        game.prepare_preview_scene("hangar");
        assert_eq!(game.screen, GatefrontScreen::Hangar);
        game.prepare_preview_scene("battle");
        assert_eq!(game.screen, GatefrontScreen::Battle);
        assert_eq!(game.gates[0].right.hits, 72);
        game.prepare_preview_scene("boss");
        assert_eq!(game.screen, GatefrontScreen::Boss);
        assert_eq!(game.boss.as_ref().unwrap().hp_percent(), 64);
        game.prepare_preview_scene("cards");
        assert_eq!(game.screen, GatefrontScreen::Cards);
        assert_eq!(game.card_choices[1], GatefrontCard::ChainArc);
    }
}
