//! 《三国战纪 · 风云再起（张辽版）》2.5D 动作 RPG 清版、四神剑、爆气超必杀、天书道具、7 大名将 Boss 战与街机打击感模拟。

use serde::{Deserialize, Serialize};

use crate::kov_levels::{
    chapter_def, KovBossKind, KovChapterDef, KovEnemyKind, KovHeroKind, KovItemKind,
    KovSwordKind, KOV_DESIGN_W, KOV_LANE_BOT, KOV_LANE_TOP, KOV_TOTAL_CHAPTERS,
};

const GRAVITY: f32 = 1620.0;
const JUMP_VEL: f32 = 650.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KovScreen {
    Title,
    Playing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KovOutcome {
    Playing,
    ChapterClear,
    CampaignVictory,
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KovSfx {
    SlashLight,
    SlashHeavy,
    SkillBurst,
    Elemental,
    TomeStorm,
    Pickup,
    BossWarn,
    LevelUp,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KovEnemyAiState {
    Approach,
    Windup,
    Charge,
    AirSlam,
    Projectile,
    Spin,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KovProjKind {
    Arrow,
    FireArrow,
    Chakram,
    HalberdBolt,
    SwordWave,
    ShockWave,
    FireBomb,
}

#[derive(Clone, Debug)]
pub struct KovProjectile {
    pub kind: KovProjKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub dmg: f32,
    pub color: [u8; 3],
    pub age: f32,
    pub max_age: f32,
    pub origin_x: f32,
    pub hit_hero: bool,
    pub alive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KovPickupKind {
    SteamedBun,
    RoastMeat,
    QiOrb,
    GoldIngot,
    RandomTome,
}

#[derive(Clone, Debug)]
pub struct KovPickup {
    pub kind: KovPickupKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vz: f32,
    pub age: f32,
    pub alive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KovFxKind {
    ImpactStar,
    SlashArc,
    ShockRing,
    LightningArc,
    DustPuff,
    FlamePillar,
    FullscreenFlash,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KovSave {
    pub selected_hero: usize,
    pub selected_chapter: usize,
    pub cleared: [bool; KOV_TOTAL_CHAPTERS],
    pub high_score: u64,
    pub unlocked_swords: [bool; 5],
}

impl Default for KovSave {
    fn default() -> Self {
        Self {
            selected_hero: 0, // 张辽默认!
            selected_chapter: 0,
            cleared: [false; KOV_TOTAL_CHAPTERS],
            high_score: 0,
            unlocked_swords: [true, false, false, false, false],
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct KovInput {
    pub move_x: f32,
    pub move_y: f32,
    pub atk_pressed: bool,
    pub atk_held: bool,
    pub skill_pressed: bool,
    pub jump_pressed: bool,
    pub super_pressed: bool,
    pub burst_pressed: bool,
    pub item_use_pressed: bool,
    pub item_cycle_pressed: bool,
    pub ally_summon_pressed: bool,
    pub sword_cycle_pressed: bool,
}

#[derive(Clone, Debug)]
pub struct KovHero {
    pub kind: KovHeroKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub facing: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub lives: u32,
    pub level: u32,
    pub xp: u32,
    pub qi: f32, // 0..400 (4 orbs)
    pub burst_t: f32,
    pub invis_t: f32,
    pub sword: KovSwordKind,
    pub combo_step: u8,
    pub combo_reset_t: f32,
    pub atk_t: f32,
    pub atk_cd: f32,
    pub skill_t: f32,
    pub super_t: f32,
    pub dash_skill_t: f32,
    pub dash_hit_cd: f32,
    pub knocked_t: f32,
    pub hit_jitter: f32,
    pub invuln_t: f32,
    pub hit_flash: f32,
    pub run_phase: f32,
    pub tap_dir: f32,
    pub tap_t: f32,
    pub prev_mx: f32,
    pub sprinting: bool,
    pub evade_t: f32,
    pub evade_cd: f32,
    pub air_jumps_left: u8,
}

#[derive(Clone, Debug)]
pub struct KovEnemy {
    pub kind: KovEnemyKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub facing: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub stun_t: f32,
    pub freeze_t: f32,
    pub burn_t: f32,
    pub shock_t: f32,
    pub atk_cd: f32,
    pub hit_flash: f32,
    pub hit_jitter: f32,
    pub bounced: bool,
    pub ai_state: KovEnemyAiState,
    pub state_t: f32,
    pub windup_max: f32,
    pub pending_move: u8,
    pub target_x: f32,
    pub target_y: f32,
    pub flank_slot: i8,
    pub phase2: bool,
    pub drop_hits: u8,
    pub spin_tick: f32,
    pub alive: bool,
    pub is_boss: bool,
    pub boss_kind: Option<KovBossKind>,
}

impl KovEnemy {
    pub fn new_soldier(
        kind: KovEnemyKind,
        x: f32,
        y: f32,
        hp: f32,
        flank_slot: i8,
        atk_cd: f32,
    ) -> Self {
        Self {
            kind,
            x,
            y,
            z: 0.0,
            vx: 0.0,
            vz: 0.0,
            facing: -1.0,
            hp,
            max_hp: hp,
            stun_t: 0.0,
            freeze_t: 0.0,
            burn_t: 0.0,
            shock_t: 0.0,
            atk_cd,
            hit_flash: 0.0,
            hit_jitter: 0.0,
            bounced: false,
            ai_state: KovEnemyAiState::Approach,
            state_t: 0.0,
            windup_max: 0.42,
            pending_move: 0,
            target_x: x,
            target_y: y,
            flank_slot,
            phase2: false,
            drop_hits: 0,
            spin_tick: 0.0,
            alive: true,
            is_boss: false,
            boss_kind: None,
        }
    }

    pub fn new_boss(boss_kind: KovBossKind, x: f32, y: f32, hp: f32) -> Self {
        Self {
            kind: KovEnemyKind::Boss,
            x,
            y,
            z: 0.0,
            vx: 0.0,
            vz: 0.0,
            facing: -1.0,
            hp,
            max_hp: hp,
            stun_t: 0.0,
            freeze_t: 0.0,
            burn_t: 0.0,
            shock_t: 0.0,
            atk_cd: 0.95,
            hit_flash: 0.0,
            hit_jitter: 0.0,
            bounced: false,
            ai_state: KovEnemyAiState::Approach,
            state_t: 0.0,
            windup_max: 0.42,
            pending_move: 0,
            target_x: x,
            target_y: y,
            flank_slot: 0,
            phase2: false,
            drop_hits: 0,
            spin_tick: 0.0,
            alive: true,
            is_boss: true,
            boss_kind: Some(boss_kind),
        }
    }
}

#[derive(Clone, Debug)]
pub struct KovFx {
    pub kind: KovFxKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub x2: f32,
    pub y2: f32,
    pub facing: f32,
    pub r: f32,
    pub color: [u8; 3],
    pub age: f32,
    pub max_age: f32,
    pub fullscreen: bool,
}

#[derive(Clone, Debug)]
pub struct KovPopup {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub text: String,
    pub color: [u8; 3],
    pub age: f32,
    pub max_age: f32,
}

#[derive(Clone, Debug)]
pub struct KovGame {
    pub save: KovSave,
    pub screen: KovScreen,
    pub outcome: KovOutcome,
    pub chapter_idx: usize,
    pub def: KovChapterDef,
    pub paused: bool,
    pub qa_freeze: bool,
    pub dirty_save: bool,
    pub time: f32,
    pub hitstop_t: f32,
    pub screen_shake: f32,
    pub stage_timer: f32,
    pub clear_time_bonus: u64,
    pub no_death_bonus: u64,
    pub deaths_in_chapter: u32,
    pub max_combo: u32,
    pub go_arrow_t: f32,
    pub cam_x: f32,
    pub wave_idx: usize,
    pub boss_spawned: bool,
    pub score: u64,
    pub hit_combo: u32,
    pub combo_timer: f32,
    pub soldiers_defeated: u32,
    pub secret_chest_open: bool,
    pub secret_chest_hp: f32,
    pub items: [u8; 7],
    pub active_item_idx: usize,
    pub ally: Option<KovBossKind>,
    pub ally_flash_t: f32,
    pub jump_buf_t: f32,
    pub hero: KovHero,
    pub enemies: Vec<KovEnemy>,
    pub projectiles: Vec<KovProjectile>,
    pub pickups: Vec<KovPickup>,
    pub fx: Vec<KovFx>,
    pub popups: Vec<KovPopup>,
    pub sfx_queue: Vec<KovSfx>,
    pub last_target_name: String,
    pub last_target_ratio: f32,
    pub last_target_bars: u8,
    pub last_target_is_boss: bool,
}

impl KovGame {
    pub fn new(save: KovSave) -> Self {
        let ch = save.selected_chapter.min(KOV_TOTAL_CHAPTERS - 1);
        let def = chapter_def(ch);
        let hk = KovHeroKind::ALL[save.selected_hero.min(4)];
        let mut g = Self {
            save,
            screen: KovScreen::Title,
            outcome: KovOutcome::Playing,
            chapter_idx: ch,
            def,
            paused: false,
            qa_freeze: false,
            dirty_save: false,
            time: 0.0,
            hitstop_t: 0.0,
            screen_shake: 0.0,
            stage_timer: 99.0,
            clear_time_bonus: 0,
            no_death_bonus: 0,
            deaths_in_chapter: 0,
            max_combo: 0,
            go_arrow_t: 0.0,
            cam_x: 0.0,
            wave_idx: 0,
            boss_spawned: false,
            score: 0,
            hit_combo: 0,
            combo_timer: 0.0,
            soldiers_defeated: 0,
            secret_chest_open: false,
            secret_chest_hp: 40.0,
            items: [2, 1, 1, 2, 1, 1, 2],
            active_item_idx: 0,
            ally: None,
            ally_flash_t: 0.0,
            jump_buf_t: 0.0,
            hero: Self::make_hero(hk),
            enemies: Vec::new(),
            projectiles: Vec::new(),
            pickups: Vec::new(),
            fx: Vec::new(),
            popups: Vec::new(),
            sfx_queue: Vec::new(),
            last_target_name: String::new(),
            last_target_ratio: 0.0,
            last_target_bars: 1,
            last_target_is_boss: false,
        };
        g.spawn_wave();
        g
    }

    fn make_hero(kind: KovHeroKind) -> KovHero {
        KovHero {
            kind,
            x: 240.0,
            y: 525.0,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            facing: 1.0,
            hp: 120.0,
            max_hp: 120.0,
            lives: 5,
            level: 1,
            xp: 0,
            qi: 150.0,
            burst_t: 0.0,
            invis_t: 0.0,
            sword: KovSwordKind::Normal,
            combo_step: 0,
            combo_reset_t: 0.0,
            atk_t: 0.0,
            atk_cd: 0.0,
            skill_t: 0.0,
            super_t: 0.0,
            dash_skill_t: 0.0,
            dash_hit_cd: 0.0,
            knocked_t: 0.0,
            hit_jitter: 0.0,
            invuln_t: 0.0,
            hit_flash: 0.0,
            run_phase: 0.0,
            tap_dir: 0.0,
            tap_t: 0.0,
            prev_mx: 0.0,
            sprinting: false,
            evade_t: 0.0,
            evade_cd: 0.0,
            air_jumps_left: if kind == KovHeroKind::DiaoChan { 1 } else { 0 },
        }
    }

    pub fn active_item(&self) -> KovItemKind {
        KovItemKind::ALL[self.active_item_idx.min(KovItemKind::ALL.len() - 1)]
    }

    pub fn active_item_count(&self) -> u8 {
        self.items[self.active_item_idx.min(self.items.len() - 1)]
    }

    pub fn target_bar_layer_and_fill(&self) -> (u8, f32) {
        let bars = self.last_target_bars.max(1);
        let r = self.last_target_ratio.clamp(0.0, 1.0);
        if r <= 0.0 {
            return (0, 0.0);
        }
        let scaled = r * bars as f32;
        let layer = (scaled.ceil() as u8).saturating_sub(1).min(bars - 1);
        let fill = (scaled - layer as f32).clamp(0.0, 1.0);
        (layer, fill)
    }

    pub fn select_hero(&mut self, idx: usize) {
        self.save.selected_hero = idx.min(4);
        self.dirty_save = true;
    }

    pub fn select_chapter(&mut self, idx: usize) {
        self.save.selected_chapter = idx.min(KOV_TOTAL_CHAPTERS - 1);
        self.chapter_idx = self.save.selected_chapter;
        self.dirty_save = true;
    }

    pub fn chapter_rank(&self) -> &'static str {
        if self.deaths_in_chapter == 0 && self.max_combo >= 12 {
            "S"
        } else if self.deaths_in_chapter <= 1 {
            "A"
        } else {
            "B"
        }
    }

    pub fn start_chapter(&mut self, idx: usize) {
        self.chapter_idx = idx.min(KOV_TOTAL_CHAPTERS - 1);
        self.save.selected_chapter = self.chapter_idx;
        self.def = chapter_def(self.chapter_idx);
        let hk = KovHeroKind::ALL[self.save.selected_hero.min(4)];
        self.hero = Self::make_hero(hk);
        self.score = 0;
        self.hit_combo = 0;
        self.combo_timer = 0.0;
        self.soldiers_defeated = 0;
        self.hitstop_t = 0.0;
        self.screen_shake = 0.0;
        self.stage_timer = 99.0;
        self.go_arrow_t = 0.0;
        self.cam_x = 0.0;
        self.wave_idx = 0;
        self.boss_spawned = false;
        self.secret_chest_open = false;
        self.secret_chest_hp = 40.0;
        self.items = [2, 1, 1, 2, 1, 1, 2];
        self.active_item_idx = 0;
        self.ally_flash_t = 0.0;
        self.jump_buf_t = 0.0;
        self.last_target_name.clear();
        self.last_target_ratio = 0.0;
        self.last_target_bars = 1;
        self.last_target_is_boss = false;
        self.clear_time_bonus = 0;
        self.no_death_bonus = 0;
        self.deaths_in_chapter = 0;
        self.max_combo = 0;
        self.enemies.clear();
        self.projectiles.clear();
        self.pickups.clear();
        self.fx.clear();
        self.popups.clear();
        self.sfx_queue.clear();
        self.paused = false;
        self.qa_freeze = false;
        self.outcome = KovOutcome::Playing;
        self.screen = KovScreen::Playing;
        self.spawn_wave();
        self.dirty_save = true;
    }

    pub fn next_chapter(&mut self) {
        let n = (self.chapter_idx + 1).min(KOV_TOTAL_CHAPTERS - 1);
        self.start_chapter(n);
    }

    pub fn back_to_title(&mut self) {
        self.screen = KovScreen::Title;
        self.paused = false;
        self.qa_freeze = false;
        self.outcome = KovOutcome::Playing;
    }

    pub fn toggle_pause(&mut self) {
        if self.screen == KovScreen::Playing && self.outcome == KovOutcome::Playing {
            self.paused = !self.paused;
        }
    }

    fn emit_sfx(&mut self, sfx: KovSfx) {
        if self.sfx_queue.len() < 12 {
            self.sfx_queue.push(sfx);
        }
    }

    fn spawn_fx(&mut self, kind: KovFxKind, x: f32, y: f32, z: f32, r: f32, color: [u8; 3], max_age: f32) {
        self.fx.push(KovFx {
            kind,
            x,
            y,
            z,
            x2: x,
            y2: y,
            facing: 1.0,
            r,
            color,
            age: 0.0,
            max_age,
            fullscreen: kind == KovFxKind::FullscreenFlash,
        });
    }

    fn spawn_slash_fx(&mut self, x: f32, y: f32, z: f32, r: f32, color: [u8; 3], facing: f32) {
        self.fx.push(KovFx {
            kind: KovFxKind::SlashArc,
            x,
            y,
            z,
            x2: x,
            y2: y,
            facing,
            r,
            color,
            age: 0.0,
            max_age: 0.22,
            fullscreen: false,
        });
    }

    fn spawn_lightning_arc(&mut self, x: f32, y: f32, z: f32, x2: f32, y2: f32) {
        self.fx.push(KovFx {
            kind: KovFxKind::LightningArc,
            x,
            y,
            z,
            x2,
            y2,
            facing: 1.0,
            r: 40.0,
            color: [255, 244, 88],
            age: 0.0,
            max_age: 0.24,
            fullscreen: false,
        });
    }

    fn spawn_pickup(&mut self, kind: KovPickupKind, x: f32, y: f32) {
        self.pickups.push(KovPickup {
            kind,
            x: x.clamp(self.cam_x + 60.0, (self.cam_x + KOV_DESIGN_W - 60.0).min(self.def.world_w - 60.0)),
            y: y.clamp(KOV_LANE_TOP + 12.0, KOV_LANE_BOT - 12.0),
            z: 28.0,
            vz: 240.0,
            age: 0.0,
            alive: true,
        });
    }

    fn spawn_wave(&mut self) {
        let m = 1.0 + self.chapter_idx as f32 * 0.16;
        self.go_arrow_t = 0.0;
        if self.wave_idx < 3 {
            let base = self.cam_x + 760.0;
            let roster: &[KovEnemyKind] = match self.wave_idx {
                0 => &[
                    KovEnemyKind::Infantry,
                    KovEnemyKind::Infantry,
                    KovEnemyKind::Spearman,
                    KovEnemyKind::Archer,
                ],
                1 => &[
                    KovEnemyKind::Infantry,
                    KovEnemyKind::Spearman,
                    KovEnemyKind::Archer,
                    KovEnemyKind::HeavyGuard,
                ],
                _ => {
                    if self.chapter_idx >= 3 {
                        &[
                            KovEnemyKind::Infantry,
                            KovEnemyKind::Spearman,
                            KovEnemyKind::Spearman,
                            KovEnemyKind::Archer,
                            KovEnemyKind::HeavyGuard,
                        ]
                    } else {
                        &[
                            KovEnemyKind::Infantry,
                            KovEnemyKind::Spearman,
                            KovEnemyKind::Archer,
                            KovEnemyKind::HeavyGuard,
                        ]
                    }
                }
            };
            for (i, &ek) in roster.iter().enumerate() {
                let hp = 68.0 * m * ek.hp_mul();
                let flank = if i % 2 == 0 { 1 } else { -1 };
                let x_off = if ek == KovEnemyKind::Archer {
                    i as f32 * 115.0 + 180.0
                } else {
                    i as f32 * 105.0
                };
                self.enemies.push(KovEnemy::new_soldier(
                    ek,
                    base + x_off,
                    445.0 + (i % 3) as f32 * 76.0,
                    hp,
                    flank,
                    0.9 + i as f32 * 0.25,
                ));
            }
            self.wave_idx += 1;
        } else if !self.boss_spawned {
            self.boss_spawned = true;
            self.stage_timer = 99.0;
            let bk = self.def.boss_kind;
            // Push Boss FIRST so self.enemies[0] is always the Boss.
            self.enemies.push(KovEnemy::new_boss(
                bk,
                self.cam_x + KOV_DESIGN_W - 260.0,
                525.0,
                self.def.boss_hp,
            ));
            if self.chapter_idx >= 2 {
                let ek = if self.chapter_idx >= 5 {
                    KovEnemyKind::HeavyGuard
                } else {
                    KovEnemyKind::Spearman
                };
                self.enemies.push(KovEnemy::new_soldier(
                    ek,
                    self.cam_x + KOV_DESIGN_W - 140.0,
                    460.0,
                    72.0 * m * ek.hp_mul(),
                    -1,
                    1.6,
                ));
            }
            self.last_target_name = bk.name().to_string();
            self.last_target_ratio = 1.0;
            self.last_target_bars = self.def.boss_bars;
            self.last_target_is_boss = true;
            self.popup(
                self.cam_x + KOV_DESIGN_W * 0.5,
                470.0,
                140.0,
                format!("强敌 {} 现身!", bk.name()),
                [255, 206, 72],
            );
            self.emit_sfx(KovSfx::BossWarn);
        }
    }

    pub fn step(&mut self, dt_raw: f32, input: KovInput) {
        if self.screen != KovScreen::Playing
            || self.paused
            || self.qa_freeze
            || self.outcome != KovOutcome::Playing
        {
            return;
        }
        let dt = dt_raw.clamp(0.0, 0.05);
        self.screen_shake = (self.screen_shake - dt * 36.0).max(0.0);

        if self.hitstop_t > 0.0 {
            self.hitstop_t = (self.hitstop_t - dt).max(0.0);
            self.time += dt * 0.25;
            self.hero.hit_jitter *= 0.88;
            for e in &mut self.enemies {
                e.hit_jitter *= 0.86;
                e.hit_flash = (e.hit_flash - dt * 2.5).max(0.0);
            }
            return;
        }

        self.time += dt;
        self.stage_timer = (self.stage_timer - dt * 0.45).max(0.0);
        if self.combo_timer > 0.0 {
            self.combo_timer -= dt;
            if self.combo_timer <= 0.0 {
                self.hit_combo = 0;
            }
        }
        if self.ally_flash_t > 0.0 {
            self.ally_flash_t = (self.ally_flash_t - dt).max(0.0);
        }

        if input.item_cycle_pressed {
            self.active_item_idx = (self.active_item_idx + 1) % KovItemKind::ALL.len();
        }
        if input.sword_cycle_pressed {
            self.cycle_sword();
        }
        if input.item_use_pressed {
            self.use_active_item();
        }
        if input.ally_summon_pressed {
            self.summon_ally();
        }

        self.update_hero(dt, input);
        self.update_enemies(dt);
        self.update_projectiles(dt);
        self.update_pickups(dt);
        self.update_fx(dt);
        self.update_progression(dt);
    }

    /// 主动在已解锁的四神剑之间切换。
    pub fn cycle_sword(&mut self) {
        let all = [
            KovSwordKind::Normal,
            KovSwordKind::Fire,
            KovSwordKind::Ice,
            KovSwordKind::Lightning,
            KovSwordKind::Explosive,
        ];
        let cur = all.iter().position(|&s| s == self.hero.sword).unwrap_or(0);
        for step in 1..=5 {
            let ni = (cur + step) % 5;
            if ni == 0 || self.save.unlocked_swords[ni] {
                if ni != cur {
                    self.hero.sword = all[ni];
                    self.popup(
                        self.hero.x,
                        self.hero.y,
                        118.0,
                        format!("切换 {}!", self.hero.sword.label()),
                        self.hero.sword.color(),
                    );
                    self.emit_sfx(KovSfx::Pickup);
                }
                break;
            }
        }
    }

    fn update_hero(&mut self, dt: f32, input: KovInput) {
        let h = &mut self.hero;
        h.atk_t = (h.atk_t - dt).max(0.0);
        h.atk_cd = (h.atk_cd - dt).max(0.0);
        h.skill_t = (h.skill_t - dt).max(0.0);
        h.super_t = (h.super_t - dt).max(0.0);
        h.invuln_t = (h.invuln_t - dt).max(0.0);
        h.hit_flash = (h.hit_flash - dt * 6.0).max(0.0);
        h.hit_jitter *= 0.80;
        h.burst_t = (h.burst_t - dt).max(0.0);
        h.invis_t = (h.invis_t - dt).max(0.0);
        h.tap_t = (h.tap_t - dt).max(0.0);
        h.evade_t = (h.evade_t - dt).max(0.0);
        h.evade_cd = (h.evade_cd - dt).max(0.0);
        h.combo_reset_t = (h.combo_reset_t - dt).max(0.0);
        if h.combo_reset_t <= 0.0 {
            h.combo_step = 0;
        }

        if h.knocked_t > 0.0 {
            if h.knocked_t < 0.24 && h.z <= 2.0 && (input.jump_pressed || input.atk_pressed) {
                let (hx, hy) = (h.x, h.y);
                h.knocked_t = 0.0;
                h.invuln_t = h.invuln_t.max(0.85);
                self.spawn_fx(KovFxKind::DustPuff, hx, hy, 6.0, 28.0, [224, 212, 184], 0.28);
                self.popup(hx, hy, 108.0, "受身!".to_string(), [132, 242, 255]);
                return;
            }
            h.knocked_t = (h.knocked_t - dt).max(0.0);
            h.x = (h.x + h.vx * dt).clamp(
                self.cam_x + 48.0,
                (self.cam_x + KOV_DESIGN_W - 48.0).min(self.def.world_w - 48.0),
            );
            h.vx *= 0.86;
            if h.z > 0.0 || h.vz > 0.0 {
                h.vz -= GRAVITY * dt;
                h.z += h.vz * dt;
                if h.z <= 0.0 {
                    h.z = 0.0;
                    h.vz = 0.0;
                }
            }
            return;
        }

        // Active forward Dash Skill (e.g. 张辽 追风腿 3-hit flurry)!
        if h.dash_skill_t > 0.0 {
            h.dash_skill_t = (h.dash_skill_t - dt).max(0.0);
            h.dash_hit_cd = (h.dash_hit_cd - dt).max(0.0);
            h.x = (h.x + h.facing * 430.0 * dt).clamp(
                self.cam_x + 48.0,
                (self.cam_x + KOV_DESIGN_W - 48.0).min(self.def.world_w - 48.0),
            );
            let hx = h.x;
            let hy = h.y;
            let hf = h.facing;
            let dmg = 22.0 * h.kind.atk_mul() * h.sword.dmg_bonus();
            let last_tick = h.dash_skill_t <= 0.08;
            let do_hit = h.dash_hit_cd <= 0.0;
            if do_hit {
                h.dash_hit_cd = 0.10;
            }
            if h.z > 0.0 || h.vz > 0.0 {
                h.vz -= GRAVITY * dt;
                h.z += h.vz * dt;
                if h.z <= 0.0 {
                    h.z = 0.0;
                    h.vz = 0.0;
                }
            }
            if do_hit {
                self.spawn_fx(KovFxKind::DustPuff, hx - hf * 18.0, hy, 8.0, 26.0, [218, 198, 168], 0.28);
                self.strike_front(142.0, dmg, last_tick, true, last_tick);
            }
            return;
        }

        let mx = input.move_x.clamp(-1.0, 1.0);
        let my = input.move_y.clamp(-1.0, 1.0);
        if mx.abs() > 0.14 {
            h.facing = if mx > 0.0 { 1.0 } else { -1.0 };
        }
        if h.prev_mx.abs() <= 0.25 && mx.abs() > 0.55 {
            let dir = mx.signum();
            if dir == h.tap_dir && h.tap_t > 0.0 && h.z <= 2.0 {
                h.sprinting = true;
            } else {
                h.tap_dir = dir;
                h.tap_t = 0.26;
            }
        }
        if mx.abs() < 0.25 || h.z > 2.0 {
            h.sprinting = false;
        }
        h.prev_mx = mx;
        // Emergency Evade Roll (↓ + Jump) with brief i-frames + DiaoChan double jump!
        let mut did_evade = None;
        let mut did_double_jump = None;
        if input.jump_pressed && my > 0.60 && h.z <= 0.1 && h.evade_cd <= 0.0 {
            h.evade_t = 0.24;
            h.evade_cd = 0.70;
            h.invuln_t = h.invuln_t.max(0.30);
            self.jump_buf_t = 0.0;
            did_evade = Some((h.x, h.y));
        } else if input.jump_pressed && h.z > 4.0 && h.air_jumps_left > 0 {
            h.air_jumps_left -= 1;
            h.vz = JUMP_VEL * 0.92;
            did_double_jump = Some((h.x, h.y));
        } else if input.jump_pressed {
            self.jump_buf_t = 0.14;
        }
        let spd = h.kind.speed()
            * if h.burst_t > 0.0 { 1.15 } else { 1.0 }
            * if h.sprinting { 1.42 } else { 1.0 };
        if h.evade_t > 0.0 {
            h.vx = h.facing * 480.0;
            h.vy = 0.0;
        } else {
            h.vx = if mx.abs() > 0.12 { mx * spd } else { 0.0 };
            h.vy = if my.abs() > 0.12 { my * spd * 0.62 } else { 0.0 };
        }
        if h.vx.abs() > 20.0 || h.vy.abs() > 20.0 {
            h.run_phase += dt * 13.0;
        }

        let mut jump_dust: Option<(f32, f32)> = None;
        if self.jump_buf_t > 0.0 {
            self.jump_buf_t = (self.jump_buf_t - dt).max(0.0);
            if h.z <= 0.1 {
                h.vz = JUMP_VEL;
                self.jump_buf_t = 0.0;
                jump_dust = Some((h.x, h.y));
            }
        }
        h.x = (h.x + h.vx * dt).clamp(
            self.cam_x + 48.0,
            (self.cam_x + KOV_DESIGN_W - 48.0).min(self.def.world_w - 48.0),
        );
        h.y = (h.y + h.vy * dt).clamp(KOV_LANE_TOP, KOV_LANE_BOT);
        if h.z > 0.0 || h.vz > 0.0 {
            h.vz -= GRAVITY * dt;
            h.z += h.vz * dt;
            if h.z <= 0.0 {
                h.z = 0.0;
                h.vz = 0.0;
                h.air_jumps_left = if h.kind == KovHeroKind::DiaoChan { 1 } else { 0 };
            }
        }
        if let Some((jx, jy)) = jump_dust {
            self.spawn_fx(KovFxKind::DustPuff, jx, jy, 4.0, 22.0, [210, 190, 160], 0.24);
        }
        if let Some((dx, dy)) = did_double_jump {
            self.spawn_fx(KovFxKind::DustPuff, dx, dy, 12.0, 28.0, [255, 198, 224], 0.26);
            self.popup(dx, dy, 122.0, "飞燕二段跳!".to_string(), [255, 198, 228]);
        }
        if let Some((ex, ey)) = did_evade {
            self.spawn_fx(KovFxKind::DustPuff, ex, ey, 8.0, 32.0, [132, 242, 255], 0.28);
            self.popup(ex, ey, 114.0, "闪避!".to_string(), [132, 242, 255]);
        }

        // Burst Mode (爆气)!
        if input.burst_pressed && self.hero.qi >= 100.0 && self.hero.burst_t <= 0.0 {
            self.hero.qi -= 100.0;
            self.hero.burst_t = 10.0;
            self.hero.invuln_t = 0.85;
            self.hitstop_t = self.hitstop_t.max(0.055);
            self.screen_shake = self.screen_shake.max(9.0);
            let (hx, hy) = (self.hero.x, self.hero.y);
            self.spawn_fx(KovFxKind::ShockRing, hx, hy, 18.0, 200.0, [255, 224, 72], 0.42);
            self.spawn_fx(KovFxKind::ImpactStar, hx, hy, 56.0, 150.0, [255, 240, 128], 0.34);
            self.popup(hx, hy, 120.0, "爆气!".to_string(), [255, 232, 82]);
            self.emit_sfx(KovSfx::SkillBurst);
            self.strike_area(215.0, 32.0, true, false);
        }

        // Super / Burst Super (翻雷滚天 / 风卷残云)!
        if input.super_pressed && (self.hero.qi >= 100.0 || self.hero.burst_t > 0.0) {
            let names = self.hero.kind.skill_names();
            let is_burst = self.hero.burst_t > 0.0;
            if !is_burst {
                self.hero.qi = (self.hero.qi - 100.0).max(0.0);
            }
            self.hero.super_t = 0.65;
            self.hero.invuln_t = 0.90;
            self.hitstop_t = self.hitstop_t.max(if is_burst { 0.088 } else { 0.068 });
            self.screen_shake = self.screen_shake.max(if is_burst { 14.0 } else { 10.5 });
            let dmg = if is_burst { 150.0 } else { 98.0 }
                * self.hero.kind.atk_mul()
                * self.hero.sword.dmg_bonus();
            let lbl = if is_burst { names.4 } else { names.3 };
            let col = if is_burst {
                [255, 212, 62]
            } else {
                self.hero.sword.color()
            };
            let (hx, hy, hf) = (self.hero.x, self.hero.y, self.hero.facing);
            if is_burst {
                self.spawn_fx(KovFxKind::FullscreenFlash, hx, hy, 60.0, 290.0, col, 0.52);
            }
            self.spawn_fx(KovFxKind::ShockRing, hx, hy, 20.0, if is_burst { 300.0 } else { 230.0 }, col, 0.5);
            self.spawn_slash_fx(hx + hf * 40.0, hy, 56.0, if is_burst { 180.0 } else { 140.0 }, col, hf);
            self.popup(hx, hy, 130.0, lbl.to_string(), col);
            self.emit_sfx(KovSfx::TomeStorm);
            self.strike_area(if is_burst { 430.0 } else { 270.0 }, dmg, true, true);
            return;
        }

        // Directional Skill (追风腿 / 霸王击鼎 / 秦王鞭石 / 杀手锏)!
        if input.skill_pressed && self.hero.atk_cd <= 0.0 {
            let names = self.hero.kind.skill_names();
            self.hero.skill_t = 0.38;
            self.hero.atk_cd = 0.28;
            let (hx, hy, hf) = (self.hero.x, self.hero.y, self.hero.facing);
            let sc = self.hero.sword.color();
            if self.hero.burst_t > 0.0 && my > 0.45 {
                let dmg = 30.0 * 2.3 * self.hero.kind.atk_mul() * self.hero.sword.dmg_bonus();
                self.screen_shake = self.screen_shake.max(10.0);
                self.spawn_fx(KovFxKind::ShockRing, hx + hf * 40.0, hy, 16.0, 145.0, [255, 224, 72], 0.36);
                self.spawn_slash_fx(hx + hf * 38.0, hy, 48.0, 128.0, sc, hf);
                self.popup(hx, hy, 112.0, "杀手锏!".to_string(), sc);
                self.emit_sfx(KovSfx::SkillBurst);
                self.strike_front(185.0, dmg, true, true, true);
            } else if mx.abs() > 0.35 {
                // Forward multi-hit dash rush (e.g. 张辽 追风腿!; 赵云 extended spear reach!).
                let is_zy = self.hero.kind == KovHeroKind::ZhaoYun;
                self.hero.dash_skill_t = if is_zy { 0.42 } else { 0.32 };
                self.hero.dash_hit_cd = 0.10;
                self.hero.invuln_t = self.hero.invuln_t.max(0.24);
                let dmg = 26.0 * self.hero.kind.atk_mul() * self.hero.sword.dmg_bonus();
                self.spawn_slash_fx(hx + hf * 36.0, hy, 44.0, if is_zy { 135.0 } else { 105.0 }, sc, hf);
                self.popup(hx, hy, 112.0, names.1.to_string(), sc);
                self.emit_sfx(KovSfx::SkillBurst);
                self.strike_front(if is_zy { 180.0 } else { 150.0 }, dmg, false, true, false);
            } else if my < -0.45 {
                // Rising launcher skill (e.g. 霸王击鼎!).
                self.hero.vz = 320.0;
                self.hero.invuln_t = self.hero.invuln_t.max(0.30);
                let dmg = 30.0 * 1.9 * self.hero.kind.atk_mul() * self.hero.sword.dmg_bonus();
                self.spawn_slash_fx(hx + hf * 24.0, hy, 72.0, 115.0, sc, hf);
                self.popup(hx, hy, 118.0, names.2.to_string(), sc);
                self.emit_sfx(KovSfx::SkillBurst);
                self.strike_front(148.0, dmg, true, true, true);
            } else {
                let dmg = 30.0 * 1.6 * self.hero.kind.atk_mul() * self.hero.sword.dmg_bonus();
                self.spawn_slash_fx(hx + hf * 32.0, hy, 48.0, 110.0, sc, hf);
                self.popup(hx, hy, 112.0, names.0.to_string(), sc);
                self.emit_sfx(KovSfx::SkillBurst);
                self.strike_front(155.0, dmg, true, true, false);
            }
            // ZhugeLiang bonus ranged elemental strike on any skill!
            if self.hero.kind == KovHeroKind::ZhugeLiang {
                let mut best: Option<(usize, f32)> = None;
                for (i, e) in self.enemies.iter().enumerate() {
                    if e.alive {
                        let d = (e.x - hx).hypot(e.y - hy);
                        if d <= 360.0 && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                            best = Some((i, d));
                        }
                    }
                }
                if let Some((ti, _)) = best {
                    let (tx, ty) = (self.enemies[ti].x, self.enemies[ti].y);
                    self.spawn_fx(KovFxKind::FlamePillar, tx, ty, 32.0, 68.0, [132, 232, 255], 0.34);
                    self.damage_enemy(ti, 24.0 * self.hero.kind.tome_mul(), false, false, true);
                }
            }
            return;
        }

        // Jump Slash or Basic 4-hit Sword Combo!
        if (input.atk_pressed || (input.atk_held && self.hero.atk_cd <= 0.0))
            && self.hero.atk_cd <= 0.0
        {
            let (hx, hy, hf) = (self.hero.x, self.hero.y, self.hero.facing);
            let sc = self.hero.sword.color();
            if self.hero.z > 14.0 {
                self.hero.atk_t = 0.20;
                self.hero.atk_cd = 0.20;
                self.hero.vz = self.hero.vz.max(95.0);
                let dmg = 28.0 * self.hero.kind.atk_mul() * self.hero.sword.dmg_bonus();
                self.spawn_slash_fx(hx + hf * 34.0, hy, self.hero.z + 42.0, 82.0, sc, hf);
                self.emit_sfx(KovSfx::SlashLight);
                self.strike_front(138.0, dmg, false, self.hero.sword != KovSwordKind::Normal, false);
                return;
            }
            if self.hero.sprinting && self.hero.z <= 2.0 {
                self.hero.atk_t = 0.20;
                self.hero.atk_cd = 0.24;
                self.hero.sprinting = false;
                self.hero.x = (self.hero.x + hf * 42.0).clamp(
                    self.cam_x + 48.0,
                    (self.cam_x + KOV_DESIGN_W - 48.0).min(self.def.world_w - 48.0),
                );
                let dmg = 34.0 * 1.35 * self.hero.kind.atk_mul() * self.hero.sword.dmg_bonus();
                self.spawn_fx(KovFxKind::DustPuff, hx, hy, 6.0, 30.0, [224, 206, 174], 0.28);
                self.spawn_slash_fx(hx + hf * 44.0, hy, 48.0, 118.0, sc, hf);
                self.popup(hx, hy, 116.0, "疾步斩!".to_string(), [255, 224, 86]);
                self.emit_sfx(KovSfx::SlashHeavy);
                self.strike_front(150.0, dmg, true, self.hero.sword != KovSwordKind::Normal, true);
                return;
            }
            self.hero.combo_step = (self.hero.combo_step % 4) + 1;
            self.hero.combo_reset_t = 0.68;
            let step = self.hero.combo_step;
            let (cd, base_dmg, launch, knock, heavy): (f32, f32, bool, bool, bool) = match step {
                1 => (0.14, 20.0, false, false, false),
                2 => (0.14, 24.0, false, false, false),
                3 => (0.17, 28.0, true, false, false),
                _ => (0.24, 42.0, false, true, true),
            };
            let cd = if self.hero.kind == KovHeroKind::ZhangLiao { cd * 0.85 } else { cd };
            self.hero.atk_t = cd.min(0.20);
            self.hero.atk_cd = cd;
            let dmg = base_dmg * self.hero.kind.atk_mul() * self.hero.sword.dmg_bonus();
            let arc_r = if heavy { 108.0 } else if launch { 88.0 } else { 70.0 };
            self.spawn_slash_fx(hx + hf * 30.0, hy, 46.0, arc_r, sc, hf);
            self.emit_sfx(if heavy {
                KovSfx::SlashHeavy
            } else {
                KovSfx::SlashLight
            });
            self.strike_front(
                if heavy { 138.0 } else { 126.0 },
                dmg,
                knock || launch,
                self.hero.sword != KovSwordKind::Normal,
                heavy,
            );
        }
    }

    pub fn use_active_item(&mut self) {
        let idx = self.active_item_idx;
        if self.items[idx] == 0 {
            return;
        }
        let item = KovItemKind::ALL[idx];
        self.items[idx] -= 1;
        let tm = self.hero.kind.tome_mul();
        let (hx, hy) = (self.hero.x, self.hero.y);
        match item {
            KovItemKind::FireTome => {
                self.spawn_fx(KovFxKind::FullscreenFlash, self.cam_x + 784.0, 360.0, 0.0, 420.0, [255, 102, 32], 0.65);
                self.screen_shake = self.screen_shake.max(11.0);
                self.popup(hx, hy, 130.0, "太平要术·火书!".to_string(), [255, 134, 48]);
                self.emit_sfx(KovSfx::TomeStorm);
                self.strike_area(1600.0, 120.0 * tm, true, true);
            }
            KovItemKind::RainTome => {
                self.spawn_fx(KovFxKind::FullscreenFlash, self.cam_x + 784.0, 360.0, 0.0, 420.0, [86, 208, 255], 0.65);
                self.screen_shake = self.screen_shake.max(8.0);
                self.popup(hx, hy, 130.0, "太平清领·雨书!".to_string(), [108, 224, 255]);
                self.emit_sfx(KovSfx::TomeStorm);
                for e in &mut self.enemies {
                    if e.alive {
                        e.freeze_t = 2.6;
                    }
                }
                self.strike_area(1600.0, 95.0 * tm, false, false);
            }
            KovItemKind::ThunderTome => {
                self.spawn_fx(KovFxKind::FullscreenFlash, self.cam_x + 784.0, 360.0, 0.0, 420.0, [255, 240, 72], 0.65);
                self.screen_shake = self.screen_shake.max(12.0);
                self.popup(hx, hy, 130.0, "遁甲天书·雷书!".to_string(), [255, 244, 96]);
                self.emit_sfx(KovSfx::TomeStorm);
                self.strike_area(1600.0, 135.0 * tm, true, true);
            }
            KovItemKind::InvisCloak => {
                self.hero.invis_t = 6.0;
                self.popup(hx, hy, 120.0, "隐身衣 6秒!".to_string(), [186, 224, 255]);
                self.emit_sfx(KovSfx::Pickup);
            }
            KovItemKind::ThunderHammer => {
                self.spawn_fx(KovFxKind::ShockRing, hx, hy, 22.0, 240.0, [255, 232, 92], 0.42);
                self.screen_shake = self.screen_shake.max(9.5);
                self.popup(hx, hy, 120.0, "雷神锤!".to_string(), [255, 232, 92]);
                self.emit_sfx(KovSfx::SkillBurst);
                self.strike_area(265.0, 110.0, true, true);
            }
            KovItemKind::RecruitScroll => {
                if let Some(boss) = self
                    .enemies
                    .iter()
                    .find(|e| e.alive && e.is_boss)
                    .and_then(|e| e.boss_kind)
                {
                    if boss.recruitable() {
                        self.ally = Some(boss);
                        self.popup(hx, hy, 130.0, format!("收服降将: {}!", boss.name()), [132, 248, 168]);
                        self.emit_sfx(KovSfx::LevelUp);
                        return;
                    }
                }
                self.popup(hx, hy, 120.0, "可降Boss战使用!".to_string(), [220, 220, 220]);
            }
            KovItemKind::SteamedBun => {
                self.hero.hp = (self.hero.hp + self.hero.max_hp * 0.55).min(self.hero.max_hp);
                self.popup(hx, hy, 115.0, "包子回血!".to_string(), [128, 246, 152]);
                self.emit_sfx(KovSfx::Pickup);
            }
        }
    }

    pub fn summon_ally(&mut self) {
        let Some(ally) = self.ally.take() else { return; };
        self.ally_flash_t = 0.9;
        self.screen_shake = self.screen_shake.max(12.0);
        self.spawn_fx(KovFxKind::FullscreenFlash, self.cam_x + 784.0, 360.0, 0.0, 360.0, [255, 224, 96], 0.6);
        self.popup(self.hero.x, self.hero.y, 140.0, format!("援军 {} 助阵!", ally.name()), [255, 228, 96]);
        self.emit_sfx(KovSfx::TomeStorm);
        self.strike_area(1600.0, 160.0, true, true);
    }

    fn strike_front(&mut self, reach: f32, dmg: f32, knock: bool, apply_sword: bool, heavy: bool) {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let f = self.hero.facing;

        // Sword deflection of enemy arrows!
        let mut deflected = Vec::new();
        for p in &mut self.projectiles {
            if !p.alive || !matches!(p.kind, KovProjKind::Arrow | KovProjKind::FireArrow) {
                continue;
            }
            let dx = (p.x - hx) * f;
            if dx > -10.0 && dx < reach + 20.0 && (p.y - hy).abs() < 52.0 {
                p.alive = false;
                deflected.push((p.x, p.y, p.z));
            }
        }
        for (px, py, pz) in deflected {
            self.hero.qi = (self.hero.qi + 10.0).min(400.0);
            self.spawn_fx(KovFxKind::ImpactStar, px, py, pz, 46.0, [255, 244, 188], 0.22);
            self.popup(px, py, pz + 28.0, "格挡!".to_string(), [255, 244, 178]);
            self.emit_sfx(KovSfx::SlashLight);
        }

        // Solo-friendly Secret Room Four-Sword Chest!
        if !self.secret_chest_open {
            if let Some(sw) = self.def.secret_sword {
                if (self.def.secret_x - hx).abs() < reach + 25.0 && (hy - 460.0).abs() < 95.0 {
                    self.secret_chest_hp -= dmg;
                    if self.secret_chest_hp <= 0.0 {
                        self.secret_chest_open = true;
                        self.hero.sword = sw;
                        let si = match sw {
                            KovSwordKind::Normal => 0,
                            KovSwordKind::Fire => 1,
                            KovSwordKind::Ice => 2,
                            KovSwordKind::Lightning => 3,
                            KovSwordKind::Explosive => 4,
                        };
                        self.save.unlocked_swords[si] = true;
                        self.dirty_save = true;
                        self.spawn_fx(KovFxKind::ShockRing, self.def.secret_x, 460.0, 20.0, 140.0, sw.color(), 0.5);
                        self.popup(self.def.secret_x, 460.0, 112.0, format!("获得 {}!", sw.label()), sw.color());
                        self.emit_sfx(KovSfx::LevelUp);
                    }
                }
            }
        }

        // Deflect incoming enemy projectiles with sword swing!
        let mut deflected: Vec<(f32, f32)> = Vec::new();
        for p in &mut self.projectiles {
            if !p.alive || p.hit_hero {
                continue;
            }
            let dx = (p.x - hx) * f;
            if dx > -28.0 && dx < reach + 20.0 && (p.y - hy).abs() < 64.0 {
                p.hit_hero = true; // marks alive projectile as hero-reflected
                p.vx = if p.vx.abs() > 20.0 { -p.vx * 1.35 } else { f * 520.0 };
                p.dmg *= 1.8;
                p.age = 0.0;
                p.max_age = 1.4;
                p.color = [132, 242, 255];
                deflected.push((p.x, p.y));
            }
        }
        for (px, py) in deflected {
            self.score += 300;
            self.hero.qi = (self.hero.qi + 18.0).min(400.0);
            self.popup(px, py, 108.0, "弹反! +300".to_string(), [132, 242, 255]);
            self.emit_sfx(KovSfx::Elemental);
        }

        let mut hit_any = false;
        for i in 0..self.enemies.len() {
            if !self.enemies[i].alive {
                continue;
            }
            let dx = (self.enemies[i].x - hx) * f;
            if dx > -18.0 && dx < reach && (self.enemies[i].y - hy).abs() < 58.0 {
                self.damage_enemy(i, dmg, knock, heavy, apply_sword || self.hero.sword != KovSwordKind::Normal);
                hit_any = true;
            }
        }
        if hit_any {
            if heavy {
                self.hitstop_t = self.hitstop_t.max(0.062);
                self.screen_shake = self.screen_shake.max(8.5);
            } else {
                self.hitstop_t = self.hitstop_t.max(0.032);
                self.screen_shake = self.screen_shake.max(3.0);
            }
        }
    }

    fn strike_area(&mut self, radius: f32, dmg: f32, knock: bool, apply_sword: bool) {
        let hx = self.hero.x;
        let hy = self.hero.y;
        for i in 0..self.enemies.len() {
            if self.enemies[i].alive
                && (self.enemies[i].x - hx).abs() < radius
                && (self.enemies[i].y - hy).abs() < radius
            {
                self.damage_enemy(i, dmg, knock, knock, apply_sword);
            }
        }
    }

    fn damage_enemy(&mut self, i: usize, dmg: f32, knock: bool, heavy: bool, trigger_sword: bool) {
        let sword = self.hero.sword;
        let burst_mul = if self.hero.burst_t > 0.0 { 1.3 } else { 1.0 };
        let was_air = self.enemies[i].z > 12.0;
        let was_frozen = self.enemies[i].freeze_t > 0.0;
        let was_windup = self.enemies[i].ai_state == KovEnemyAiState::Windup;
        let ice_bonus = if trigger_sword && sword == KovSwordKind::Ice && was_frozen {
            1.25
        } else {
            1.0
        };
        let air_bonus = if was_air { 1.15 } else { 1.0 };
        let counter_bonus = if was_windup { 1.25 } else { 1.0 };
        let gy_armor_bonus = if self.hero.kind == KovHeroKind::GuanYu && heavy && self.enemies[i].kind == KovEnemyKind::HeavyGuard {
            1.25
        } else {
            1.0
        };
        let final_dmg = dmg * burst_mul * ice_bonus * air_bonus * counter_bonus * gy_armor_bonus;

        let armored = self.enemies[i].kind == KovEnemyKind::HeavyGuard
            && self.enemies[i].ai_state == KovEnemyAiState::Charge
            && !heavy;

        let mut counter_break = false;
        let (ex, ey, ez, is_boss, bkind, e_kind) = {
            let e = &mut self.enemies[i];
            e.hp = (e.hp - final_dmg).max(0.0);
            e.hit_flash = 1.0;
            e.hit_jitter = if self.hero.facing > 0.0 { 12.0 } else { -12.0 };
            if e.is_boss && e.boss_kind == Some(KovBossKind::SunJi) {
                e.drop_hits = e.drop_hits.saturating_add(1);
            }
            if !armored {
                let break_hit = e.ai_state == KovEnemyAiState::Windup && (!e.is_boss || heavy);
                e.stun_t = if break_hit { 0.55 } else if heavy { 0.36 } else { 0.24 };
                if break_hit {
                    e.ai_state = KovEnemyAiState::Approach;
                    e.state_t = 0.0;
                    counter_break = true;
                }
            }
            if knock && !armored {
                e.vx = self.hero.facing * if heavy { 245.0 } else { 110.0 };
                e.vz = if heavy { 290.0 } else { 245.0 };
                e.bounced = false;
            } else if was_air {
                e.vz = e.vz.max(205.0);
            }
            if trigger_sword {
                match sword {
                    KovSwordKind::Fire => e.burn_t = 3.0,
                    KovSwordKind::Ice => e.freeze_t = 2.4,
                    KovSwordKind::Lightning => e.shock_t = 1.4,
                    KovSwordKind::Explosive | KovSwordKind::Normal => {}
                }
            }
            (e.x, e.y, e.z, e.is_boss, e.boss_kind, e.kind)
        };

        // SunJi classic arcade bonus item drop at 5 hits!
        if bkind == Some(KovBossKind::SunJi) && self.enemies[i].drop_hits == 5 {
            self.spawn_pickup(KovPickupKind::SteamedBun, ex, ey);
            self.popup(ex, ey, 118.0, "战利品!".to_string(), [138, 250, 168]);
        }
        if counter_break {
            self.score += 600;
            self.hero.qi = (self.hero.qi + 25.0).min(400.0);
            self.popup(ex, ey, 126.0, "破招! +600".to_string(), [132, 242, 255]);
        }

        // Authentic Four-Sword elemental reactions!
        if trigger_sword {
            match sword {
                KovSwordKind::Fire => {
                    self.spawn_fx(KovFxKind::FlamePillar, ex, ey, 28.0, 56.0, [255, 112, 32], 0.34);
                    self.emit_sfx(KovSfx::Elemental);
                }
                KovSwordKind::Ice => {
                    if was_frozen {
                        self.popup(ex, ey, 110.0, "破冰!".to_string(), [118, 238, 255]);
                        self.spawn_fx(KovFxKind::ImpactStar, ex, ey, ez + 42.0, 78.0, [142, 240, 255], 0.26);
                    }
                    self.emit_sfx(KovSfx::Elemental);
                }
                KovSwordKind::Lightning => {
                    // Chain lightning jumping up to 2 nearby enemies!
                    let mut chained = 0u8;
                    for j in 0..self.enemies.len() {
                        if j == i || !self.enemies[j].alive || chained >= 2 {
                            continue;
                        }
                        let dist = (self.enemies[j].x - ex).hypot(self.enemies[j].y - ey);
                        if dist <= 270.0 {
                            let (tx, ty) = (self.enemies[j].x, self.enemies[j].y);
                            self.enemies[j].hp = (self.enemies[j].hp - final_dmg * 0.55).max(0.0);
                            self.enemies[j].shock_t = 0.9;
                            self.enemies[j].hit_flash = 1.0;
                            self.spawn_lightning_arc(ex, ey, ez + 46.0, tx, ty);
                            if self.enemies[j].hp <= 0.0 {
                                self.handle_enemy_defeated(j);
                            }
                            chained += 1;
                        }
                    }
                    if chained > 0 {
                        self.popup(ex, ey, 118.0, "连锁落雷!".to_string(), [132, 232, 255]);
                    }
                    self.emit_sfx(KovSfx::Elemental);
                }
                KovSwordKind::Explosive => {
                    self.spawn_fx(KovFxKind::FlamePillar, ex, ey, 36.0, 125.0, [255, 76, 112], 0.36);
                    self.spawn_fx(KovFxKind::ShockRing, ex, ey, 16.0, 132.0, [255, 164, 72], 0.34);
                    self.popup(ex, ey, 118.0, "爆炎裂斩!".to_string(), [255, 128, 92]);
                    self.screen_shake = self.screen_shake.max(7.5);
                    for j in 0..self.enemies.len() {
                        if j == i || !self.enemies[j].alive {
                            continue;
                        }
                        let dist = (self.enemies[j].x - ex).hypot(self.enemies[j].y - ey);
                        if dist <= 135.0 {
                            self.enemies[j].hp = (self.enemies[j].hp - final_dmg * 0.45).max(0.0);
                            self.enemies[j].hit_flash = 1.0;
                            self.enemies[j].vz = 190.0;
                            self.enemies[j].vx = (self.enemies[j].x - ex).signum() * 140.0;
                            if self.enemies[j].hp <= 0.0 {
                                self.handle_enemy_defeated(j);
                            }
                        }
                    }
                    self.emit_sfx(KovSfx::Elemental);
                }
                KovSwordKind::Normal => {}
            }
        }

        // Boss Phase 2 enrage check!
        if self.enemies[i].alive
            && self.enemies[i].is_boss
            && !self.enemies[i].phase2
            && self.enemies[i].hp <= self.enemies[i].max_hp * 0.50
        {
            self.enemies[i].phase2 = true;
            self.enemies[i].atk_cd = 0.45;
            self.spawn_fx(KovFxKind::ShockRing, ex, ey, 18.0, 185.0, [255, 84, 52], 0.48);
            self.popup(ex, ey, 132.0, "狂暴!".to_string(), [255, 108, 62]);
            self.emit_sfx(KovSfx::BossWarn);
        }

        self.last_target_name = if let Some(bk) = bkind {
            bk.name().to_string()
        } else {
            e_kind.label().to_string()
        };
        self.last_target_ratio = (self.enemies[i].hp / self.enemies[i].max_hp.max(1.0)).clamp(0.0, 1.0);
        self.last_target_bars = if is_boss { self.def.boss_bars } else { 1 };
        self.last_target_is_boss = is_boss;

        self.hit_combo += 1;
        self.max_combo = self.max_combo.max(self.hit_combo);
        self.combo_timer = 2.4;
        self.hero.qi = (self.hero.qi + if was_air { 20.0 } else { 14.0 }).min(400.0);
        if self.hit_combo == 10 {
            self.hero.qi = (self.hero.qi + 20.0).min(400.0);
            self.popup(ex, ey, 140.0, "10 HIT · 连斩无双!".to_string(), [255, 232, 82]);
        } else if self.hit_combo == 20 {
            self.hero.qi = (self.hero.qi + 35.0).min(400.0);
            self.popup(ex, ey, 140.0, "20 HIT · 天下无敌!".to_string(), [255, 168, 52]);
        }
        self.score += 100 + self.hit_combo as u64 * 15;
        if self.score > self.save.high_score {
            self.save.high_score = self.score;
            self.dirty_save = true;
        }
        self.spawn_fx(
            KovFxKind::ImpactStar,
            ex,
            ey,
            ez + 48.0,
            if heavy { 68.0 } else { 44.0 },
            sword.color(),
            0.22,
        );

        if self.enemies[i].hp <= 0.0 && self.enemies[i].alive {
            self.handle_enemy_defeated(i);
        }
    }

    fn handle_enemy_defeated(&mut self, i: usize) {
        if !self.enemies[i].alive {
            return;
        }
        let (ex, ey, is_boss, bkind, e_kind) = {
            let e = &mut self.enemies[i];
            e.alive = false;
            (e.x, e.y, e.is_boss, e.boss_kind, e.kind)
        };
        self.hero.xp += if is_boss { 200 } else { 35 };
        if self.hero.xp >= 100 && self.hero.level < 10 {
            self.hero.xp -= 100;
            self.hero.level += 1;
            self.hero.max_hp += 14.0;
            self.hero.hp = (self.hero.hp + self.hero.max_hp * 0.35).min(self.hero.max_hp);
            self.popup(self.hero.x, self.hero.y, 130.0, format!("升级 Lv.{}! 气血恢复!", self.hero.level), [255, 232, 92]);
            self.emit_sfx(KovSfx::LevelUp);
        }
        if !is_boss {
            self.soldiers_defeated += 1;
            if e_kind == KovEnemyKind::HeavyGuard {
                let pk = if self.hero.hp < self.hero.max_hp * 0.75 {
                    KovPickupKind::SteamedBun
                } else {
                    KovPickupKind::QiOrb
                };
                self.spawn_pickup(pk, ex, ey);
            } else if self.soldiers_defeated % 4 == 0 {
                let pk = if (self.soldiers_defeated / 4) % 2 == 0 {
                    KovPickupKind::RandomTome
                } else {
                    KovPickupKind::GoldIngot
                };
                self.spawn_pickup(pk, ex, ey);
            }
        } else {
            if let Some(bk) = bkind {
                if bk.recruitable() && self.hit_combo >= 12 {
                    self.ally = Some(bk);
                }
            }
            let bonus = self.stage_timer.ceil().max(0.0) as u64 * 100;
            self.clear_time_bonus = bonus;
            self.no_death_bonus = if self.deaths_in_chapter == 0 { 5000 } else { 0 };
            self.score += bonus + self.no_death_bonus;
            if self.score > self.save.high_score {
                self.save.high_score = self.score;
            }
            self.save.cleared[self.chapter_idx] = true;
            self.dirty_save = true;
            self.outcome = if self.chapter_idx + 1 >= KOV_TOTAL_CHAPTERS {
                KovOutcome::CampaignVictory
            } else {
                KovOutcome::ChapterClear
            };
        }
    }

    fn update_enemies(&mut self, dt: f32) {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let cam_l = self.cam_x + 48.0;
        let cam_r = (self.cam_x + KOV_DESIGN_W - 48.0).min(self.def.world_w - 48.0);
        let mut hero_dmg = 0.0_f32;
        let mut hero_knock = false;
        let mut hero_knock_dir = -1.0_f32;
        let mut spawn_projs: Vec<KovProjectile> = Vec::new();
        let mut spawn_fxs: Vec<(KovFxKind, f32, f32, f32, f32, [u8; 3], f32)> = Vec::new();
        let mut spawn_pops: Vec<(f32, f32, f32, String, [u8; 3])> = Vec::new();
        let mut died_burn: Vec<usize> = Vec::new();
        let mut warn_sfx = false;
        let mut shake_req = 0.0_f32;

        for idx in 0..self.enemies.len() {
            let e = &mut self.enemies[idx];
            if !e.alive {
                continue;
            }
            e.hit_flash = (e.hit_flash - dt * 6.0).max(0.0);
            e.hit_jitter *= 0.80;

            if e.burn_t > 0.0 {
                e.burn_t = (e.burn_t - dt).max(0.0);
                e.hp = (e.hp - 20.0 * dt).max(0.0);
                if e.hp <= 0.0 {
                    died_burn.push(idx);
                    continue;
                }
            }
            if e.freeze_t > 0.0 {
                e.freeze_t = (e.freeze_t - dt).max(0.0);
                continue;
            }
            if e.shock_t > 0.0 {
                e.shock_t = (e.shock_t - dt).max(0.0);
                continue;
            }

            // Vertical arc & knockdown road bounce!
            if e.z > 0.0 || e.vz > 0.0 {
                e.vz -= GRAVITY * dt;
                e.z += e.vz * dt;
                if e.z <= 0.0 {
                    if e.ai_state == KovEnemyAiState::AirSlam {
                        e.z = 0.0;
                        e.vz = 0.0;
                        let r = match e.boss_kind {
                            Some(KovBossKind::LuBu) => 195.0,
                            Some(KovBossKind::ShaMoKe | KovBossKind::XuChu) => 185.0,
                            _ => 165.0,
                        };
                        spawn_fxs.push((KovFxKind::ShockRing, e.x, e.y, 14.0, r, [255, 168, 56], 0.44));
                        spawn_fxs.push((KovFxKind::DustPuff, e.x, e.y, 8.0, 90.0, [212, 188, 150], 0.36));
                        shake_req = shake_req.max(if e.boss_kind == Some(KovBossKind::LuBu) { 12.0 } else { 9.0 });
                        if (hx - e.x).hypot(hy - e.y) < r * 0.78 {
                            hero_dmg += if e.phase2 { 22.0 } else { 17.0 };
                            hero_knock = true;
                            hero_knock_dir = (hx - e.x).signum();
                        }
                        if e.boss_kind == Some(KovBossKind::XuChu) {
                            // 许褚 震地重锤 emits twin ground shockwaves!
                            for dir in [-1.0_f32, 1.0_f32] {
                                spawn_projs.push(KovProjectile {
                                    kind: KovProjKind::ShockWave,
                                    x: e.x + dir * 32.0,
                                    y: e.y,
                                    z: 18.0,
                                    vx: dir * 360.0,
                                    vy: 0.0,
                                    vz: 0.0,
                                    dmg: 14.0,
                                    color: [248, 198, 92],
                                    age: 0.0,
                                    max_age: 1.8,
                                    origin_x: e.x,
                                    hit_hero: false,
                                    alive: true,
                                });
                            }
                        }
                        e.ai_state = KovEnemyAiState::Approach;
                        e.atk_cd = if e.phase2 { 0.85 } else { 1.35 };
                    } else if e.vz < -160.0 && !e.bounced {
                        e.z = 0.0;
                        e.bounced = true;
                        e.vz = 150.0;
                        e.vx *= 0.55;
                        spawn_fxs.push((KovFxKind::DustPuff, e.x, e.y, 6.0, 42.0, [212, 192, 160], 0.30));
                        shake_req = shake_req.max(3.0);
                    } else {
                        e.z = 0.0;
                        e.vz = 0.0;
                        e.bounced = false;
                    }
                }
            }

            if e.stun_t > 0.0 && e.ai_state != KovEnemyAiState::AirSlam {
                e.stun_t = (e.stun_t - dt).max(0.0);
                e.x = (e.x + e.vx * dt).clamp(cam_l, cam_r);
                e.vx *= 0.85;
                continue;
            }

            let dx = hx - e.x;
            let dy = hy - e.y;
            let dist = dx.hypot(dy);
            let cd_mul = if e.phase2 { 0.72 } else { 1.0 };

            match e.ai_state {
                KovEnemyAiState::Windup => {
                    e.state_t -= dt;
                    if e.state_t <= 0.0 {
                        if let Some(bk) = e.boss_kind {
                            match bk {
                                KovBossKind::SunJi => {
                                    if e.pending_move == 0 {
                                        spawn_projs.push(KovProjectile {
                                            kind: KovProjKind::Chakram,
                                            x: e.x + e.facing * 26.0,
                                            y: e.y,
                                            z: 44.0,
                                            vx: e.facing * 390.0,
                                            vy: 0.0,
                                            vz: 0.0,
                                            dmg: 12.0,
                                            color: [255, 198, 92],
                                            age: 0.0,
                                            max_age: 1.5,
                                            origin_x: e.x,
                                            hit_hero: false,
                                            alive: true,
                                        });
                                        e.ai_state = KovEnemyAiState::Approach;
                                        e.atk_cd = 1.45 * cd_mul;
                                    } else {
                                        e.ai_state = KovEnemyAiState::Charge;
                                        e.state_t = 0.38;
                                        e.vx = e.facing * 440.0;
                                    }
                                }
                                KovBossKind::XiahouYuan => {
                                    if e.pending_move == 0 {
                                        for vy in [-75.0_f32, 0.0, 75.0] {
                                            spawn_projs.push(KovProjectile {
                                                kind: KovProjKind::FireArrow,
                                                x: e.x + e.facing * 30.0,
                                                y: e.y,
                                                z: 48.0,
                                                vx: e.facing * 460.0,
                                                vy,
                                                vz: 0.0,
                                                dmg: 13.0,
                                                color: [255, 118, 36],
                                                age: 0.0,
                                                max_age: 2.0,
                                                origin_x: e.x,
                                                hit_hero: false,
                                                alive: true,
                                            });
                                        }
                                        e.ai_state = KovEnemyAiState::Approach;
                                        e.atk_cd = 1.6 * cd_mul;
                                    } else {
                                        e.ai_state = KovEnemyAiState::AirSlam;
                                        e.target_x = hx;
                                        e.target_y = hy;
                                        e.vz = 540.0;
                                        e.z = 8.0;
                                    }
                                }
                                KovBossKind::CaoZhang => {
                                    if e.pending_move == 0 {
                                        e.ai_state = KovEnemyAiState::Charge;
                                        e.state_t = 0.48;
                                        e.vx = e.facing * 440.0;
                                    } else {
                                        e.ai_state = KovEnemyAiState::Spin;
                                        e.state_t = 0.55;
                                        e.spin_tick = 0.0;
                                        spawn_fxs.push((KovFxKind::ShockRing, e.x, e.y, 24.0, 165.0, [242, 198, 72], 0.4));
                                    }
                                }
                                KovBossKind::LuBu => {
                                    match e.pending_move {
                                        0 => {
                                            let spread: &[f32] = if e.phase2 {
                                                &[-110.0, -55.0, 0.0, 55.0, 110.0]
                                            } else {
                                                &[-75.0, 0.0, 75.0]
                                            };
                                            for &vy in spread {
                                                spawn_projs.push(KovProjectile {
                                                    kind: KovProjKind::HalberdBolt,
                                                    x: e.x + e.facing * 32.0,
                                                    y: e.y,
                                                    z: 48.0,
                                                    vx: e.facing * 420.0,
                                                    vy,
                                                    vz: 0.0,
                                                    dmg: 14.0,
                                                    color: [255, 88, 48],
                                                    age: 0.0,
                                                    max_age: 2.2,
                                                    origin_x: e.x,
                                                    hit_hero: false,
                                                    alive: true,
                                                });
                                            }
                                            e.ai_state = KovEnemyAiState::Approach;
                                            e.atk_cd = 1.45 * cd_mul;
                                        }
                                        1 => {
                                            e.ai_state = KovEnemyAiState::Charge;
                                            e.state_t = 0.40;
                                            e.vx = e.facing * 510.0;
                                        }
                                        _ => {
                                            e.ai_state = KovEnemyAiState::AirSlam;
                                            e.target_x = hx;
                                            e.target_y = hy;
                                            e.vz = 590.0;
                                            e.z = 8.0;
                                        }
                                    }
                                }
                                KovBossKind::ShaMoKe => {
                                    if e.pending_move == 0 {
                                        e.ai_state = KovEnemyAiState::AirSlam;
                                        e.target_x = hx;
                                        e.target_y = hy;
                                        e.vz = 550.0;
                                        e.z = 8.0;
                                    } else {
                                        e.ai_state = KovEnemyAiState::Spin;
                                        e.state_t = 0.85;
                                        e.spin_tick = 0.0;
                                    }
                                }
                                KovBossKind::XuChu => {
                                    if e.pending_move == 0 {
                                        e.ai_state = KovEnemyAiState::Charge;
                                        e.state_t = 0.52;
                                        e.vx = e.facing * 460.0;
                                    } else {
                                        e.ai_state = KovEnemyAiState::AirSlam;
                                        e.target_x = hx;
                                        e.target_y = hy;
                                        e.vz = 560.0;
                                        e.z = 8.0;
                                    }
                                }
                                KovBossKind::CaoCao => {
                                    match e.pending_move {
                                        0 => {
                                            let spread: &[f32] = if e.phase2 {
                                                &[-115.0, -58.0, 0.0, 58.0, 115.0]
                                            } else {
                                                &[-72.0, 0.0, 72.0]
                                            };
                                            for &vy in spread {
                                                spawn_projs.push(KovProjectile {
                                                    kind: KovProjKind::SwordWave,
                                                    x: e.x + e.facing * 32.0,
                                                    y: e.y,
                                                    z: 46.0,
                                                    vx: e.facing * 440.0,
                                                    vy,
                                                    vz: 0.0,
                                                    dmg: 15.0,
                                                    color: [255, 212, 68],
                                                    age: 0.0,
                                                    max_age: 2.3,
                                                    origin_x: e.x,
                                                    hit_hero: false,
                                                    alive: true,
                                                });
                                            }
                                            e.ai_state = KovEnemyAiState::Approach;
                                            e.atk_cd = 1.5 * cd_mul;
                                        }
                                        1 => {
                                            let offs: &[f32] = if e.phase2 {
                                                &[-110.0, 0.0, 110.0]
                                            } else {
                                                &[-85.0, 85.0]
                                            };
                                            for &ox in offs {
                                                let tx = (hx + ox).clamp(cam_l, cam_r);
                                                spawn_projs.push(KovProjectile {
                                                    kind: KovProjKind::FireBomb,
                                                    x: e.x,
                                                    y: e.y,
                                                    z: 68.0,
                                                    vx: (tx - e.x) * 1.1,
                                                    vy: (hy - e.y) * 1.1,
                                                    vz: 540.0,
                                                    dmg: 16.0,
                                                    color: [255, 96, 36],
                                                    age: 0.0,
                                                    max_age: 2.2,
                                                    origin_x: tx,
                                                    hit_hero: false,
                                                    alive: true,
                                                });
                                            }
                                            e.ai_state = KovEnemyAiState::Approach;
                                            e.atk_cd = 1.65 * cd_mul;
                                        }
                                        _ => {
                                            e.ai_state = KovEnemyAiState::Spin;
                                            e.state_t = 0.65;
                                            e.spin_tick = 0.0;
                                            spawn_fxs.push((KovFxKind::ShockRing, e.x, e.y, 26.0, 175.0, [255, 212, 68], 0.4));
                                        }
                                    }
                                }
                            }
                        } else {
                            match e.kind {
                                KovEnemyKind::Archer => {
                                    spawn_projs.push(KovProjectile {
                                        kind: KovProjKind::Arrow,
                                        x: e.x + e.facing * 24.0,
                                        y: e.y,
                                        z: 44.0,
                                        vx: e.facing * 470.0,
                                        vy: 0.0,
                                        vz: 0.0,
                                        dmg: 9.0,
                                        color: [244, 224, 152],
                                        age: 0.0,
                                        max_age: 2.2,
                                        origin_x: e.x,
                                        hit_hero: false,
                                        alive: true,
                                    });
                                    e.ai_state = KovEnemyAiState::Approach;
                                    e.atk_cd = 2.0;
                                }
                                KovEnemyKind::Spearman => {
                                    e.ai_state = KovEnemyAiState::Charge;
                                    e.state_t = 0.26;
                                    e.vx = e.facing * 340.0;
                                }
                                KovEnemyKind::HeavyGuard => {
                                    e.ai_state = KovEnemyAiState::Charge;
                                    e.state_t = 0.44;
                                    e.vx = e.facing * 285.0;
                                }
                                _ => {
                                    if dx.abs() < 105.0 && dy.abs() < 42.0 {
                                        hero_dmg += 8.0;
                                    }
                                    e.ai_state = KovEnemyAiState::Approach;
                                    e.atk_cd = 1.65;
                                }
                            }
                        }
                    }
                }
                KovEnemyAiState::Charge => {
                    e.state_t -= dt;
                    e.x = (e.x + e.vx * dt).clamp(cam_l, cam_r);
                    if (e.state_t * 20.0) as i32 % 3 == 0 {
                        spawn_fxs.push((KovFxKind::DustPuff, e.x - e.facing * 18.0, e.y, 6.0, 26.0, [212, 190, 156], 0.22));
                    }
                    if dx.abs() < 68.0 && dy.abs() < 42.0 {
                        let dmg = if e.is_boss {
                            if e.phase2 { 19.0 } else { 15.0 }
                        } else if e.kind == KovEnemyKind::HeavyGuard {
                            13.0
                        } else {
                            10.0
                        };
                        hero_dmg += dmg;
                        if e.is_boss {
                            hero_knock = true;
                            hero_knock_dir = e.facing;
                        }
                        e.state_t = 0.0;
                    }
                    if e.state_t <= 0.0 {
                        e.ai_state = KovEnemyAiState::Approach;
                        e.atk_cd = (if e.is_boss { 1.35 } else { 1.75 }) * cd_mul;
                    }
                }
                KovEnemyAiState::AirSlam => {
                    e.x = (e.x + (e.target_x - e.x) * (dt * 4.5).min(1.0)).clamp(cam_l, cam_r);
                    e.y = (e.y + (e.target_y - e.y) * (dt * 4.5).min(1.0)).clamp(KOV_LANE_TOP, KOV_LANE_BOT);
                }
                KovEnemyAiState::Spin => {
                    e.state_t -= dt;
                    e.spin_tick -= dt;
                    let spd = if e.boss_kind == Some(KovBossKind::ShaMoKe) { 165.0 } else { 95.0 };
                    if dist > 12.0 {
                        e.x = (e.x + (dx / dist) * spd * dt).clamp(cam_l, cam_r);
                        e.y = (e.y + (dy / dist) * spd * 0.65 * dt).clamp(KOV_LANE_TOP, KOV_LANE_BOT);
                    }
                    if e.spin_tick <= 0.0 {
                        e.spin_tick = 0.24;
                        if dist < 130.0 {
                            hero_dmg += if e.phase2 { 14.0 } else { 11.0 };
                            hero_knock = true;
                            hero_knock_dir = (hx - e.x).signum();
                        }
                    }
                    if e.state_t <= 0.0 {
                        e.ai_state = KovEnemyAiState::Approach;
                        e.atk_cd = 1.4 * cd_mul;
                    }
                }
                KovEnemyAiState::Approach | KovEnemyAiState::Projectile => {
                    e.facing = if dx >= 0.0 { 1.0 } else { -1.0 };
                    let spd = e.kind.speed() * if e.phase2 { 1.2 } else { 1.0 };
                    let (goal_x, goal_y) = match e.kind {
                        KovEnemyKind::Archer => {
                            let desired = if dx.abs() < 250.0 {
                                hx - e.facing * 320.0
                            } else if dx.abs() > 420.0 {
                                hx - e.facing * 340.0
                            } else {
                                e.x
                            };
                            (desired, hy)
                        }
                        KovEnemyKind::Spearman => (hx + e.flank_slot as f32 * 124.0, hy),
                        KovEnemyKind::Infantry => (hx + e.flank_slot as f32 * 76.0, hy),
                        KovEnemyKind::HeavyGuard | KovEnemyKind::Boss => (hx - e.facing * 86.0, hy),
                    };
                    let gx = goal_x - e.x;
                    let gy = goal_y - e.y;
                    if gx.abs() > 14.0 {
                        e.x = (e.x + gx.signum() * spd * dt).clamp(cam_l, cam_r);
                    }
                    if gy.abs() > 12.0 {
                        e.y = (e.y + gy.signum() * spd * 0.60 * dt).clamp(KOV_LANE_TOP, KOV_LANE_BOT);
                    }
                    e.atk_cd -= dt;
                    if e.atk_cd <= 0.0 {
                        if let Some(bk) = e.boss_kind {
                            let (mv, lbl, wmax) = match bk {
                                KovBossKind::SunJi => {
                                    if dx.abs() > 135.0 {
                                        (0, "回旋飞轮!", 0.40)
                                    } else {
                                        (1, "燕返突刺!", 0.38)
                                    }
                                }
                                KovBossKind::XiahouYuan => {
                                    if dx.abs() > 150.0 {
                                        (0, "连珠火矢!", 0.42)
                                    } else {
                                        (1, "崩山重劈!", 0.44)
                                    }
                                }
                                KovBossKind::CaoZhang => {
                                    if dx.abs() > 130.0 {
                                        (0, "黄须铁骑冲!", 0.44)
                                    } else {
                                        (1, "狮子吼!", 0.40)
                                    }
                                }
                                KovBossKind::LuBu => {
                                    if dx.abs() > 240.0 {
                                        (0, "赤炎连弹!", 0.42)
                                    } else if (e.drop_hits as i32 + (self.time * 2.0) as i32) % 2 == 0 {
                                        (1, "方天突刺!", 0.38)
                                    } else {
                                        (2, "天下无双!", 0.46)
                                    }
                                }
                                KovBossKind::ShaMoKe => {
                                    if dx.abs() > 140.0 {
                                        (0, "铁蒺藜骨朵!", 0.44)
                                    } else {
                                        (1, "旋风乱舞!", 0.42)
                                    }
                                }
                                KovBossKind::XuChu => {
                                    if dx.abs() > 145.0 {
                                        (0, "裸衣狂奔!", 0.44)
                                    } else {
                                        (1, "震地重锤!", 0.46)
                                    }
                                }
                                KovBossKind::CaoCao => {
                                    if dx.abs() > 250.0 {
                                        (0, "霸王剑气!", 0.42)
                                    } else if dx.abs() > 135.0 {
                                        (1, "倚天火柱!", 0.44)
                                    } else {
                                        (2, "护体霸气!", 0.40)
                                    }
                                }
                            };
                            e.pending_move = mv;
                            e.ai_state = KovEnemyAiState::Windup;
                            e.windup_max = wmax;
                            e.state_t = wmax;
                            spawn_pops.push((e.x, e.y, 124.0, lbl.to_string(), [255, 198, 72]));
                            warn_sfx = true;
                        } else {
                            let ready = match e.kind {
                                KovEnemyKind::Archer => dx.abs() > 140.0 && dx.abs() < 560.0 && dy.abs() < 52.0,
                                KovEnemyKind::Spearman => dx.abs() < 210.0 && dy.abs() < 42.0,
                                KovEnemyKind::HeavyGuard => dx.abs() < 240.0 && dy.abs() < 50.0,
                                _ => dx.abs() < 100.0 && dy.abs() < 38.0,
                            };
                            if ready {
                                let wmax = match e.kind {
                                    KovEnemyKind::Archer => 0.46,
                                    KovEnemyKind::Spearman => 0.44,
                                    KovEnemyKind::HeavyGuard => 0.48,
                                    _ => 0.40,
                                };
                                e.ai_state = KovEnemyAiState::Windup;
                                e.windup_max = wmax;
                                e.state_t = wmax;
                            }
                        }
                    }
                }
            }
        }

        for idx in died_burn {
            self.handle_enemy_defeated(idx);
        }
        for p in spawn_projs {
            self.projectiles.push(p);
        }
        for (k, x, y, z, r, col, ma) in spawn_fxs {
            self.spawn_fx(k, x, y, z, r, col, ma);
        }
        for (x, y, z, t, col) in spawn_pops {
            self.popup(x, y, z, t, col);
        }
        if warn_sfx {
            self.emit_sfx(KovSfx::BossWarn);
        }
        if shake_req > 0.0 {
            self.screen_shake = self.screen_shake.max(shake_req);
        }
        if hero_dmg > 0.0 {
            self.apply_hero_damage(hero_dmg, hero_knock, hero_knock_dir);
        }
    }

    fn apply_hero_damage(&mut self, dmg: f32, knock: bool, dir: f32) {
        if self.hero.invuln_t > 0.0 || self.hero.invis_t > 0.0 {
            return;
        }
        let in_burst = self.hero.burst_t > 0.0;
        let final_dmg = if in_burst { dmg * 0.60 } else { dmg };
        self.hero.hp = (self.hero.hp - final_dmg).max(0.0);
        self.hero.hit_flash = 1.0;
        self.hero.hit_jitter = if dir >= 0.0 { 10.0 } else { -10.0 };
        self.hero.qi = (self.hero.qi + 18.0).min(400.0);
        if !in_burst && (knock || final_dmg >= 14.0) {
            self.hero.knocked_t = 0.34;
            self.hero.invuln_t = 0.85;
            self.hero.vx = dir * 210.0;
            self.hero.vz = 175.0;
            self.screen_shake = self.screen_shake.max(8.0);
            self.emit_sfx(KovSfx::SlashHeavy);
        } else {
            self.hero.invuln_t = 0.48;
            self.screen_shake = self.screen_shake.max(4.0);
            self.emit_sfx(KovSfx::SlashLight);
        }
        if self.hero.hp <= 0.0 {
            self.deaths_in_chapter += 1;
            if self.hero.lives <= 1 {
                self.hero.lives = 0;
                self.outcome = KovOutcome::GameOver;
            } else {
                self.hero.lives -= 1;
                self.hero.hp = self.hero.max_hp;
                self.hero.invuln_t = 1.8;
                self.hero.knocked_t = 0.0;
                self.popup(self.hero.x, self.hero.y, 128.0, "再起!".to_string(), [255, 224, 96]);
            }
        }
    }

    fn update_projectiles(&mut self, dt: f32) {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let hz = self.hero.z;
        let mut hero_dmg = 0.0_f32;
        let mut hero_knock = false;
        let mut hero_dir = -1.0_f32;
        let mut booms: Vec<(f32, f32, [u8; 3])> = Vec::new();
        let mut defeated_by_reflect: Vec<usize> = Vec::new();

        for p in &mut self.projectiles {
            if !p.alive {
                continue;
            }
            p.age += dt;
            if p.age >= p.max_age {
                p.alive = false;
                continue;
            }
            match p.kind {
                KovProjKind::Chakram => {
                    if p.age > 0.55 {
                        let back = (p.origin_x - p.x).signum();
                        p.vx += back * 1400.0 * dt;
                    }
                    p.x += p.vx * dt;
                    p.y += p.vy * dt;
                }
                KovProjKind::FireBomb => {
                    p.vz -= GRAVITY * 0.72 * dt;
                    p.x += p.vx * dt;
                    p.y += p.vy * dt;
                    p.z += p.vz * dt;
                    if p.z <= 0.0 {
                        p.alive = false;
                        booms.push((p.x, p.y, p.color));
                        if (hx - p.x).hypot(hy - p.y) < 105.0 {
                            hero_dmg += p.dmg;
                            hero_knock = true;
                            hero_dir = (hx - p.x).signum();
                        }
                        continue;
                    }
                }
                _ => {
                    p.x += p.vx * dt;
                    p.y += p.vy * dt;
                }
            }
            if p.hit_hero {
                // Reflected projectile damages enemies!
                for ei in 0..self.enemies.len() {
                    if self.enemies[ei].alive
                        && (p.x - self.enemies[ei].x).abs() < 48.0
                        && (p.y - self.enemies[ei].y).abs() < 44.0
                    {
                        self.enemies[ei].hp = (self.enemies[ei].hp - p.dmg).max(0.0);
                        self.enemies[ei].hit_flash = 1.0;
                        p.alive = false;
                        if self.enemies[ei].hp <= 0.0 {
                            defeated_by_reflect.push(ei);
                        }
                        break;
                    }
                }
            } else if (p.x - hx).abs() < 34.0
                && (p.y - hy).abs() < 32.0
                && (p.z - (hz + 42.0)).abs() < 52.0
            {
                p.hit_hero = true;
                p.alive = false;
                hero_dmg += p.dmg;
                if matches!(p.kind, KovProjKind::ShockWave | KovProjKind::HalberdBolt | KovProjKind::SwordWave) {
                    hero_knock = true;
                }
                hero_dir = p.vx.signum();
            }
        }
        self.projectiles.retain(|p| p.alive);
        for ei in defeated_by_reflect {
            self.handle_enemy_defeated(ei);
        }
        for (bx, by, col) in booms {
            self.spawn_fx(KovFxKind::FlamePillar, bx, by, 30.0, 110.0, col, 0.42);
            self.spawn_fx(KovFxKind::ShockRing, bx, by, 14.0, 115.0, [255, 212, 72], 0.36);
            self.screen_shake = self.screen_shake.max(8.0);
        }
        if hero_dmg > 0.0 {
            self.apply_hero_damage(hero_dmg, hero_knock, hero_dir);
        }
    }

    fn update_pickups(&mut self, dt: f32) {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let mut collected = Vec::new();
        for pk in &mut self.pickups {
            if !pk.alive {
                continue;
            }
            pk.age += dt;
            if pk.z > 0.0 || pk.vz > 0.0 {
                pk.vz -= GRAVITY * 0.78 * dt;
                pk.z += pk.vz * dt;
                if pk.z <= 0.0 {
                    pk.z = 0.0;
                    pk.vz = 0.0;
                }
            }
            if (pk.x - hx).abs() < 52.0 && (pk.y - hy).abs() < 42.0 && pk.z < 40.0 {
                pk.alive = false;
                collected.push((pk.kind, pk.x, pk.y));
            }
        }
        self.pickups.retain(|pk| pk.alive);
        for (kind, px, py) in collected {
            match kind {
                KovPickupKind::SteamedBun => {
                    if self.hero.hp >= self.hero.max_hp - 0.5 {
                        self.score += 1500;
                        self.popup(px, py, 95.0, "满血大补 +1500!".to_string(), [255, 228, 72]);
                    } else {
                        self.hero.hp = (self.hero.hp + self.hero.max_hp * 0.45).min(self.hero.max_hp);
                        self.popup(px, py, 95.0, "包子回血!".to_string(), [128, 246, 152]);
                    }
                }
                KovPickupKind::RoastMeat => {
                    if self.hero.hp >= self.hero.max_hp - 0.5 {
                        self.score += 3000;
                        self.popup(px, py, 95.0, "满血大补 +3000!".to_string(), [255, 228, 72]);
                    } else {
                        self.hero.hp = (self.hero.hp + self.hero.max_hp * 0.75).min(self.hero.max_hp);
                        self.popup(px, py, 95.0, "肉块回血!".to_string(), [138, 252, 162]);
                    }
                }
                KovPickupKind::QiOrb => {
                    self.hero.qi = (self.hero.qi + 100.0).min(400.0);
                    self.popup(px, py, 95.0, "真气珠!".to_string(), [255, 232, 82]);
                }
                KovPickupKind::GoldIngot => {
                    self.score += 2500;
                    if self.score > self.save.high_score {
                        self.save.high_score = self.score;
                        self.dirty_save = true;
                    }
                    self.popup(px, py, 95.0, "元宝 +2500!".to_string(), [255, 218, 72]);
                }
                KovPickupKind::RandomTome => {
                    let ti = (self.soldiers_defeated as usize) % 3;
                    self.items[ti] = self.items[ti].saturating_add(1);
                    self.popup(px, py, 95.0, "获天书!".to_string(), [128, 224, 255]);
                }
            }
            self.emit_sfx(KovSfx::Pickup);
        }
    }

    fn update_progression(&mut self, dt: f32) {
        if !self.enemies.iter().any(|e| e.alive) && !self.boss_spawned {
            self.go_arrow_t = (self.go_arrow_t + dt).max(0.1);
            let max_cam = (self.def.world_w - KOV_DESIGN_W).max(0.0);
            let tgt = (self.hero.x - KOV_DESIGN_W * 0.35).clamp(0.0, max_cam);
            if tgt > self.cam_x {
                self.cam_x += (tgt - self.cam_x) * (dt * 6.0).min(1.0);
            }
            if self.cam_x >= (self.wave_idx as f32 * 700.0).min(max_cam - 120.0) {
                self.spawn_wave();
            }
        } else {
            self.go_arrow_t = 0.0;
        }
    }

    fn popup(&mut self, x: f32, y: f32, z: f32, text: String, color: [u8; 3]) {
        self.popups.push(KovPopup {
            x,
            y,
            z,
            text,
            color,
            age: 0.0,
            max_age: 1.05,
        });
    }

    fn update_fx(&mut self, dt: f32) {
        for f in &mut self.fx {
            f.age += dt;
        }
        self.fx.retain(|f| f.age < f.max_age);
        for p in &mut self.popups {
            p.age += dt;
            p.z += 40.0 * dt;
        }
        self.popups.retain(|p| p.age < p.max_age);
    }

    pub fn qa_setup_battle_showcase(&mut self) {
        self.start_chapter(1); // 定军斩夏侯 with Fire Sword secret room!
        self.qa_freeze = true;
        self.score = 68_400;
        self.hit_combo = 24;
        self.stage_timer = 86.0;
        self.hero.level = 4;
        self.hero.sword = KovSwordKind::Fire;
        self.hero.qi = 320.0;
        self.hero.x = 680.0;
        self.hero.y = 525.0;
        self.hero.skill_t = 0.3;
        self.hero.dash_skill_t = 0.2;
        self.cam_x = 180.0;
        self.enemies.clear();
        self.enemies.push(KovEnemy::new_soldier(KovEnemyKind::Infantry, 845.0, 520.0, 90.0, 1, 1.2));
        self.enemies.push(KovEnemy::new_soldier(KovEnemyKind::Spearman, 980.0, 470.0, 90.0, 1, 0.8));
        self.enemies[1].ai_state = KovEnemyAiState::Windup;
        self.enemies[1].state_t = 0.28;
        self.enemies.push(KovEnemy::new_soldier(KovEnemyKind::HeavyGuard, 1080.0, 575.0, 140.0, -1, 1.1));
        self.enemies.push(KovEnemy::new_soldier(KovEnemyKind::Archer, 1260.0, 505.0, 70.0, 1, 1.4));
        self.enemies[0].hit_flash = 0.85;
        self.enemies[0].burn_t = 2.0;
        self.last_target_name = "曹军刀兵".to_string();
        self.last_target_ratio = 0.56;
        self.last_target_bars = 1;
        self.last_target_is_boss = false;
        self.spawn_pickup(KovPickupKind::QiOrb, 540.0, 585.0);
        self.spawn_slash_fx(755.0, 522.0, 50.0, 118.0, [255, 112, 36], 1.0);
        self.spawn_fx(KovFxKind::ImpactStar, 845.0, 522.0, 50.0, 78.0, [255, 178, 56], 0.35);
        self.spawn_fx(KovFxKind::FlamePillar, 845.0, 520.0, 28.0, 58.0, [255, 102, 32], 0.38);
        self.popup(740.0, 500.0, 128.0, "追风腿 · 火剑连斩!".to_string(), [255, 224, 72]);
    }

    pub fn qa_setup_boss_showcase(&mut self) {
        self.start_chapter(3); // 大意失荆州 vs 吕布!
        self.qa_freeze = true;
        self.score = 124_800;
        self.hit_combo = 18;
        self.hero.level = 6;
        self.hero.sword = KovSwordKind::Ice;
        self.hero.burst_t = 8.0;
        self.hero.qi = 280.0;
        self.ally = Some(KovBossKind::XiahouYuan);
        self.ally_flash_t = 0.72;
        self.cam_x = self.def.world_w - KOV_DESIGN_W;
        self.hero.x = self.cam_x + 560.0;
        self.hero.y = 525.0;
        self.wave_idx = 3;
        self.enemies.clear();
        self.spawn_wave(); // spawns 吕布 Boss at enemies[0]!
        self.stage_timer = 74.0;
        self.enemies[0].hp = self.enemies[0].max_hp * 0.42;
        self.enemies[0].x = self.cam_x + 980.0;
        self.enemies[0].phase2 = true;
        self.enemies[0].ai_state = KovEnemyAiState::Windup;
        self.enemies[0].state_t = 0.25;
        self.last_target_ratio = 0.42;
        self.last_target_bars = self.def.boss_bars; // 3 bars!
        self.last_target_is_boss = true;
        self.spawn_fx(KovFxKind::ShockRing, self.hero.x, 525.0, 20.0, 210.0, [255, 212, 62], 0.5);
        self.spawn_slash_fx(self.hero.x + 52.0, 525.0, 56.0, 148.0, [96, 224, 255], 1.0);
        self.spawn_lightning_arc(self.hero.x + 70.0, 525.0, 62.0, self.enemies[0].x, 525.0);
        self.popup(self.hero.x + 80.0, 480.0, 130.0, "风卷残云!".to_string(), [255, 224, 72]);
    }

    pub fn qa_force_clear(&mut self) {
        self.enemies.clear();
        self.boss_spawned = true;
        self.wave_idx = 3;
        let mut boss = KovEnemy::new_boss(self.def.boss_kind, self.hero.x + 60.0, self.hero.y, 500.0);
        boss.hp = 1.0;
        self.enemies.push(boss);
        self.damage_enemy(0, 60.0, true, true, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flush_hitstop(g: &mut KovGame) {
        g.hitstop_t = 0.0;
    }

    #[test]
    fn all_seven_chapters_and_five_heroes_valid() {
        assert_eq!(KovHeroKind::ALL[0], KovHeroKind::ZhangLiao);
        for i in 0..KOV_TOTAL_CHAPTERS {
            let d = chapter_def(i);
            assert_eq!(d.index, i);
            assert!(d.boss_hp >= 400.0);
            assert!(d.boss_bars >= 2);
        }
    }

    #[test]
    fn zhang_liao_burst_and_wind_sweep_super_work() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(0);
        g.hero.qi = 200.0;
        g.enemies[0].x = g.hero.x + 120.0;
        g.enemies[0].y = g.hero.y;
        let hp0 = g.enemies[0].hp;
        g.step(1.0 / 60.0, KovInput { burst_pressed: true, ..Default::default() });
        assert!(g.hero.burst_t > 8.0);
        flush_hitstop(&mut g);
        g.step(1.0 / 60.0, KovInput { super_pressed: true, ..Default::default() });
        assert!(g.enemies[0].hp < hp0 || !g.enemies[0].alive);
        assert!(g.popups.iter().any(|p| p.text.contains("风卷残云")));
    }

    #[test]
    fn four_swords_secret_chest_and_ice_freeze_work() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(1); // 定军斩夏侯 has Fire Sword
        g.hero.x = g.def.secret_x - 40.0;
        g.hero.y = 460.0;
        g.secret_chest_hp = 10.0;
        g.step(1.0 / 60.0, KovInput { atk_pressed: true, ..Default::default() });
        assert!(g.secret_chest_open && g.hero.sword == KovSwordKind::Fire);

        flush_hitstop(&mut g);
        g.hero.sword = KovSwordKind::Ice;
        g.enemies[0].x = g.hero.x + 60.0;
        g.enemies[0].y = g.hero.y;
        g.enemies[0].hp = 500.0;
        g.hero.atk_cd = 0.0;
        g.step(1.0 / 60.0, KovInput { atk_pressed: true, ..Default::default() });
        assert!(g.enemies[0].freeze_t > 1.0, "Ice Sword must freeze target");
    }

    #[test]
    fn tomes_invis_cloak_and_defected_general_summon_work() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(1);
        let hp0 = g.enemies[0].hp;
        g.active_item_idx = 0; // FireTome
        g.use_active_item();
        assert!(g.enemies[0].hp < hp0 || !g.enemies[0].alive);

        g.active_item_idx = 3; // InvisCloak
        g.use_active_item();
        assert!(g.hero.invis_t > 5.0);

        g.ally = Some(KovBossKind::XiahouYuan);
        g.summon_ally();
        assert!(g.ally.is_none() && g.ally_flash_t > 0.5);
    }

    #[test]
    fn recruit_scroll_captures_boss_and_clears_chapter() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(1);
        g.enemies.clear();
        g.wave_idx = 3;
        g.spawn_wave(); // XiahouYuan
        g.active_item_idx = 5; // RecruitScroll
        g.use_active_item();
        assert_eq!(g.ally, Some(KovBossKind::XiahouYuan));
        g.qa_force_clear();
        assert_eq!(g.outcome, KovOutcome::ChapterClear);
    }

    #[test]
    fn hitstop_and_screen_shake_trigger_on_heavy_combo_finisher() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(0);
        g.enemies[0].x = g.hero.x + 70.0;
        g.enemies[0].y = g.hero.y;
        g.enemies[0].hp = 500.0;
        g.hero.combo_step = 3;
        g.hero.combo_reset_t = 0.6;
        g.hero.atk_cd = 0.0;
        g.step(1.0 / 60.0, KovInput { atk_pressed: true, ..Default::default() });
        assert!(g.hitstop_t >= 0.055, "finisher should trigger heavy hitstop");
        assert!(g.screen_shake >= 7.0, "finisher should trigger camera shake");
    }

    #[test]
    fn lightning_chain_and_explosive_sword_aoe_hit_nearby_enemies() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(0);
        g.hero.sword = KovSwordKind::Lightning;
        g.enemies[0].x = g.hero.x + 70.0;
        g.enemies[0].y = g.hero.y;
        g.enemies[0].hp = 300.0;
        g.enemies[1].x = g.enemies[0].x + 160.0;
        g.enemies[1].y = g.hero.y;
        g.enemies[1].hp = 300.0;
        let hp1 = g.enemies[1].hp;
        g.step(1.0 / 60.0, KovInput { atk_pressed: true, ..Default::default() });
        assert!(g.enemies[1].hp < hp1, "Lightning Sword must chain to nearby enemy");
        assert!(g.fx.iter().any(|f| f.kind == KovFxKind::LightningArc));

        flush_hitstop(&mut g);
        g.hero.sword = KovSwordKind::Explosive;
        g.hero.atk_cd = 0.0;
        g.enemies[1].x = g.enemies[0].x + 75.0;
        let hp1_b = g.enemies[1].hp;
        g.step(1.0 / 60.0, KovInput { atk_pressed: true, ..Default::default() });
        assert!(g.enemies[1].hp < hp1_b, "Explosive Sword must splash nearby enemy");
    }

    #[test]
    fn archer_fires_arrow_and_hero_sword_can_deflect_it() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(0);
        g.enemies.clear();
        let mut archer = KovEnemy::new_soldier(KovEnemyKind::Archer, g.hero.x + 300.0, g.hero.y, 80.0, 1, 0.0);
        archer.facing = -1.0;
        archer.ai_state = KovEnemyAiState::Windup;
        archer.state_t = 0.01;
        g.enemies.push(archer);
        g.step(1.0 / 60.0, KovInput::default());
        assert_eq!(g.projectiles.len(), 1);
        assert_eq!(g.projectiles[0].kind, KovProjKind::Arrow);

        // Move arrow in front of hero sword and deflect it!
        g.projectiles[0].x = g.hero.x + 65.0;
        g.projectiles[0].y = g.hero.y;
        let qi0 = g.hero.qi;
        g.step(1.0 / 60.0, KovInput { atk_pressed: true, ..Default::default() });
        assert!(g.projectiles.is_empty(), "Hero slash should deflect arrow");
        assert!(g.hero.qi > qi0);
    }

    #[test]
    fn all_seven_bosses_execute_signature_moves_and_multi_bar_hp() {
        for ch in 0..KOV_TOTAL_CHAPTERS {
            let mut g = KovGame::new(KovSave::default());
            g.start_chapter(ch);
            g.enemies.clear();
            g.wave_idx = 3;
            g.spawn_wave();
            assert!(g.enemies[0].is_boss);
            assert_eq!(g.last_target_bars, g.def.boss_bars);
            g.last_target_ratio = 0.6;
            let (layer, fill) = g.target_bar_layer_and_fill();
            assert!(layer < g.def.boss_bars && fill >= 0.0 && fill <= 1.0);

            // Force Windup -> Signature Move execution
            g.enemies[0].x = g.hero.x + 300.0;
            g.enemies[0].atk_cd = 0.0;
            g.step(1.0 / 60.0, KovInput::default());
            assert_eq!(
                g.enemies[0].ai_state,
                KovEnemyAiState::Windup,
                "Boss chapter {} must telegraph signature move",
                ch
            );
            g.enemies[0].state_t = 0.01;
            g.step(1.0 / 60.0, KovInput::default());
            let triggered = g.enemies[0].ai_state != KovEnemyAiState::Windup
                || !g.projectiles.is_empty()
                || !g.fx.is_empty();
            assert!(triggered, "Boss chapter {} must fire signature move after windup", ch);
        }
    }

    #[test]
    fn pickups_auto_collect_and_combat_emits_sfx_events() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(0);
        g.hero.hp = 60.0;
        g.spawn_pickup(KovPickupKind::SteamedBun, g.hero.x, g.hero.y);
        g.pickups[0].z = 0.0;
        g.pickups[0].vz = 0.0;
        g.step(1.0 / 60.0, KovInput::default());
        assert!(g.hero.hp > 60.0 && g.pickups.is_empty());
        assert!(g.sfx_queue.contains(&KovSfx::Pickup));

        g.enemies[0].x = g.hero.x + 70.0;
        g.enemies[0].y = g.hero.y;
        g.enemies[0].hp = 300.0;
        g.step(1.0 / 60.0, KovInput { atk_pressed: true, ..Default::default() });
        assert!(g.sfx_queue.contains(&KovSfx::SlashLight));
    }

    #[test]
    fn double_tap_sprint_dash_slash_and_counter_interrupt_work() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(0);
        g.step(1.0 / 60.0, KovInput { move_x: 1.0, ..Default::default() });
        assert!(!g.hero.sprinting);
        g.step(1.0 / 60.0, KovInput { move_x: 0.0, ..Default::default() });
        g.step(1.0 / 60.0, KovInput { move_x: 1.0, ..Default::default() });
        assert!(g.hero.sprinting);

        g.enemies[0].x = g.hero.x + 110.0;
        g.enemies[0].y = g.hero.y;
        g.enemies[0].hp = 200.0;
        g.enemies[0].ai_state = KovEnemyAiState::Windup;
        g.enemies[0].state_t = 0.35;
        let s0 = g.score;
        g.step(1.0 / 60.0, KovInput { move_x: 1.0, atk_pressed: true, ..Default::default() });
        assert!(g.popups.iter().any(|p| p.text.contains("疾步斩")));
        assert!(g.popups.iter().any(|p| p.text.contains("破招")));
        assert!(g.score >= s0 + 600);
        assert_eq!(g.enemies[0].ai_state, KovEnemyAiState::Approach);
    }

    #[test]
    fn cycle_unlocked_swords_full_hp_food_bonus_and_burst_armor() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(0);
        g.save.unlocked_swords = [true, true, true, false, false];
        g.cycle_sword();
        assert_eq!(g.hero.sword, KovSwordKind::Fire);
        g.cycle_sword();
        assert_eq!(g.hero.sword, KovSwordKind::Ice);
        g.cycle_sword();
        assert_eq!(g.hero.sword, KovSwordKind::Normal);

        // Full-HP RoastMeat grants +3000 bonus
        g.hero.hp = g.hero.max_hp;
        let s0 = g.score;
        g.spawn_pickup(KovPickupKind::RoastMeat, g.hero.x, g.hero.y);
        g.pickups[0].z = 0.0;
        g.pickups[0].vz = 0.0;
        g.step(1.0 / 60.0, KovInput::default());
        assert_eq!(g.score, s0 + 3000);

        // Burst super-armor reduces damage by 40% and prevents knockdown
        g.hero.burst_t = 5.0;
        g.hero.invuln_t = 0.0;
        let hp0 = g.hero.hp;
        g.apply_hero_damage(20.0, true, -1.0);
        assert!((hp0 - g.hero.hp - 12.0).abs() < 0.05);
        assert_eq!(g.hero.knocked_t, 0.0);
    }

    #[test]
    fn lightning_sword_chains_and_combo_milestone_grants_qi() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(0);
        g.hero.sword = KovSwordKind::Lightning;
        g.enemies[0].x = g.hero.x + 80.0;
        g.enemies[0].y = g.hero.y;
        g.enemies[0].hp = 300.0;
        g.enemies[1].x = g.hero.x + 210.0;
        g.enemies[1].y = g.hero.y;
        g.enemies[1].hp = 300.0;
        g.hit_combo = 9;
        g.hero.qi = 100.0;
        g.damage_enemy(0, 40.0, false, false, true);
        assert!(g.enemies[1].hp < 300.0, "Lightning sword should chain to nearby enemy");
        assert!(g.popups.iter().any(|p| p.text.contains("连锁落雷")));
        assert!(g.popups.iter().any(|p| p.text.contains("10 HIT")));
        assert!(g.hero.qi >= 134.0, "10-hit milestone should award bonus Qi");
    }

    #[test]
    fn evade_roll_grants_iframes_and_chapter_clear_awards_rank_and_no_death_bonus() {
        let mut g = KovGame::new(KovSave::default());
        g.start_chapter(0);
        let x0 = g.hero.x;
        g.step(1.0 / 60.0, KovInput { move_y: 0.9, jump_pressed: true, ..Default::default() });
        assert!(g.hero.evade_t > 0.0);
        assert!(g.hero.invuln_t >= 0.25);
        assert!(g.hero.x > x0, "Evade roll should dash hero forward");
        assert!(g.popups.iter().any(|p| p.text.contains("闪避")));

        g.hit_combo = 12;
        g.max_combo = 12;
        g.qa_force_clear();
        assert_eq!(g.no_death_bonus, 5000);
        assert_eq!(g.chapter_rank(), "S");
    }

    #[test]
    fn sword_swing_deflects_enemy_projectile_and_diaochan_can_double_jump() {
        let mut save = KovSave::default();
        save.selected_hero = 4; // DiaoChan
        let mut g = KovGame::new(save);
        g.start_chapter(0);
        g.projectiles.push(KovProjectile {
            kind: KovProjKind::SwordWave,
            x: g.hero.x + 60.0,
            y: g.hero.y,
            z: 40.0,
            vx: -300.0,
            vy: 0.0,
            vz: 0.0,
            dmg: 20.0,
            color: [255, 180, 60],
            age: 0.0,
            max_age: 2.0,
            origin_x: g.hero.x + 200.0,
            hit_hero: false,
            alive: true,
        });
        let s0 = g.score;
        g.strike_front(120.0, 20.0, false, false, false);
        assert!(g.projectiles[0].hit_hero, "Deflected projectile should flip to player-friendly");
        assert!(g.projectiles[0].vx > 0.0, "Deflected projectile should reverse velocity");
        assert!(g.score >= s0 + 300);

        // DiaoChan double jump mid-air
        g.hero.z = 50.0;
        g.hero.vz = 0.0;
        g.hero.air_jumps_left = 1;
        g.step(1.0 / 60.0, KovInput { jump_pressed: true, ..Default::default() });
        assert_eq!(g.hero.air_jumps_left, 0);
        assert!(g.hero.vz > 100.0, "DiaoChan should get a second upward boost mid-air");
    }
}
