//! 《恐龙快打 · 铁血清版重制》V2 核心模拟：
//! 8 关战役、TIME 99 倒计时、受击顿帧(Hitstop)/震屏/弹地、四段拳打击节奏、
//! 抓领膝撞×2→无敌过肩摔、↓↑+A 无损招牌必杀、举蓝油桶/巨石投掷轰爆、
//! 绿恐龙红化暴走、包夹前摇 AI、8 大 Boss 专属招式与合成街机音效队列。

use serde::{Deserialize, Serialize};

use crate::cadillacs_dinosaurs_levels::{
    stage_def, CdBossKind, CdCrateKind, CdEnemyKind, CdFoodKind, CdHeroKind, CdPickupKind,
    CdStageDef, CdWeaponKind, CD_DESIGN_W, CD_LANE_BOT, CD_LANE_TOP, CD_TOTAL_STAGES,
};

const GRAVITY: f32 = 1650.0;
const JUMP_VEL: f32 = 660.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdScreen {
    Title,
    Playing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdOutcome {
    Playing,
    StageClear,
    CampaignVictory,
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdSfx {
    HitLight,
    HitHeavy,
    Gunshot,
    Explosion,
    Pickup,
    BossWarn,
    Jump,
    Dash,
    Slam,
    Phase2Roar,
    StageClear,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CdEnemyState {
    Approach,
    Windup,
    Attack,
    Charge,
    AirSlam,
}

fn default_cleared() -> Vec<bool> {
    vec![false; CD_TOTAL_STAGES]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CdSave {
    pub selected_hero: usize,
    pub selected_stage: usize,
    #[serde(default = "default_cleared")]
    pub cleared: Vec<bool>,
    pub high_score: u64,
    pub five_lives: bool,
}

impl Default for CdSave {
    fn default() -> Self {
        Self {
            selected_hero: 0,
            selected_stage: 0,
            cleared: default_cleared(),
            high_score: 0,
            five_lives: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CdInput {
    pub move_x: f32,
    pub move_y: f32,
    pub atk_pressed: bool,
    pub atk_held: bool,
    pub jump_pressed: bool,
    pub sp_pressed: bool,
    pub rising_pressed: bool,
    pub dash_held: bool,
}

#[derive(Clone, Debug)]
pub struct CdHero {
    pub kind: CdHeroKind,
    pub x: f32,
    pub y: f32, // depth lane (CD_LANE_TOP..CD_LANE_BOT)
    pub z: f32, // height above ground
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub facing: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub lives: u32,
    pub combo_step: u8,
    pub combo_reset_t: f32,
    pub atk_t: f32,
    pub atk_cd: f32,
    pub dash_atk_t: f32,
    pub air_kick_t: f32,
    pub knee_t: f32,
    pub rising_t: f32,
    pub rising_cd: f32,
    pub down_recent_t: f32,
    pub sp_t: f32,
    pub throw_t: f32,
    pub knocked_t: f32,
    pub invuln_t: f32,
    pub hit_flash: f32,
    pub dashing: bool,
    pub in_car: bool,
    pub car_hp: u8,
    pub car_max_hp: u8,
    pub weapon: Option<CdWeaponKind>,
    pub weapon_uses: u32,
    pub carrying: Option<CdCrateKind>,
    pub run_phase: f32,
    pub grappling: Option<usize>,
    pub grapple_hits: u8,
    pub grapple_t: f32,
    pub tap_dir: f32,
    pub tap_t: f32,
    pub prev_mx_sign: f32,
    pub double_tap_dash: bool,
    pub air_dash_boost: bool,
    pub muzzle_t: f32,
    pub slash_t: f32,
}

#[derive(Clone, Debug)]
pub struct CdEnemy {
    pub kind: CdEnemyKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub facing: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub atk_cd: f32,
    pub stun_t: f32,
    pub knocked_t: f32,
    pub hit_flash: f32,
    pub alive: bool,
    pub is_boss: bool,
    pub boss_kind: Option<CdBossKind>,
    pub enraged: bool,
    pub enrage_dir: f32,
    pub enrage_t: f32,
    pub phase2: bool,
    pub ai_state: CdEnemyState,
    pub state_t: f32,
    pub special_cd: f32,
    pub bounced: bool,
    pub flank_side: f32,
    pub slam_target_x: f32,
    pub slam_target_y: f32,
    pub pending_move: u8,
    pub corpse_t: f32,
    pub thrown_bowling: bool,
}

#[derive(Clone, Debug)]
pub struct CdCrate {
    pub x: f32,
    pub y: f32,
    pub kind: CdCrateKind,
    pub hp: f32,
    pub drop: CdPickupKind,
    pub alive: bool,
}

#[derive(Clone, Debug)]
pub struct CdPickup {
    pub x: f32,
    pub y: f32,
    pub kind: CdPickupKind,
    pub uses: u32,
    pub alive: bool,
}

#[derive(Clone, Debug)]
pub struct CdProjectile {
    pub from_player: bool,
    pub is_thrown_gun: bool,
    pub is_rocket: bool,
    pub is_pellet: bool,
    pub is_barrel: bool,
    pub is_boulder: bool,
    pub is_knife: bool,
    pub is_boomerang: bool,
    pub is_grenade: bool,
    pub is_acid: bool,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub dmg: f32,
    pub life: f32,
    pub age: f32,
    pub returned: bool,
}

#[derive(Clone, Debug)]
pub struct CdDustFx {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vz: f32,
    pub r: f32,
    pub age: f32,
    pub max_age: f32,
    pub color: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct CdBurstFx {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub r: f32,
    pub age: f32,
    pub max_age: f32,
    pub color: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct CdPopupFx {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub text: String,
    pub color: [u8; 3],
    pub age: f32,
    pub max_age: f32,
}

#[derive(Clone, Debug)]
pub struct CadillacsGame {
    pub save: CdSave,
    pub screen: CdScreen,
    pub outcome: CdOutcome,
    pub stage_idx: usize,
    pub def: CdStageDef,
    pub paused: bool,
    pub qa_freeze: bool,
    pub dirty_save: bool,
    pub time: f32,
    pub hitstop_t: f32,
    pub stage_timer: f32,
    pub stage_intro_t: f32,
    pub clear_time_bonus: u64,
    pub no_death_bonus: u64,
    pub deaths_in_stage: u32,
    pub max_combo: u32,
    pub stage1_zone: u8,
    pub cam_x: f32,
    pub wave_idx: usize,
    pub wave_locked: bool,
    pub boss_spawned: bool,
    pub boss_reinforce_done: bool,
    pub hazard_t: f32,
    pub parked_car: Option<(f32, f32, u8)>,
    pub go_arrow: bool,
    pub score: u64,
    pub combo_hits: u32,
    pub combo_timer: f32,
    pub screen_shake: f32,
    pub last_target_name: String,
    pub last_target_ratio: f32,
    pub last_target_bars: u8,
    pub last_target_is_boss: bool,
    pub jump_buf_t: f32,
    pub hero: CdHero,
    pub enemies: Vec<CdEnemy>,
    pub crates: Vec<CdCrate>,
    pub pickups: Vec<CdPickup>,
    pub projs: Vec<CdProjectile>,
    pub bursts: Vec<CdBurstFx>,
    pub dusts: Vec<CdDustFx>,
    pub popups: Vec<CdPopupFx>,
    pub sfx_queue: Vec<CdSfx>,
}

fn make_enemy(
    kind: CdEnemyKind,
    x: f32,
    y: f32,
    hp: f32,
    is_boss: bool,
    boss_kind: Option<CdBossKind>,
    idx: usize,
) -> CdEnemy {
    CdEnemy {
        kind,
        x,
        y,
        z: 0.0,
        vx: 0.0,
        vz: 0.0,
        facing: -1.0,
        hp,
        max_hp: hp,
        atk_cd: if is_boss { 1.1 } else { 0.85 },
        stun_t: 0.0,
        knocked_t: 0.0,
        hit_flash: 0.0,
        alive: true,
        is_boss,
        boss_kind,
        enraged: false,
        enrage_dir: -1.0,
        enrage_t: 0.0,
        phase2: false,
        ai_state: CdEnemyState::Approach,
        state_t: 0.0,
        special_cd: if is_boss { 1.35 } else { 1.4 + (idx % 3) as f32 * 0.45 },
        bounced: false,
        flank_side: if idx % 2 == 0 { 1.0 } else { -1.0 },
        slam_target_x: x,
        slam_target_y: y,
        pending_move: 0,
        corpse_t: 0.0,
        thrown_bowling: false,
    }
}

fn make_proj(from_player: bool, x: f32, y: f32, z: f32, vx: f32, dmg: f32, life: f32) -> CdProjectile {
    CdProjectile {
        from_player,
        is_thrown_gun: false,
        is_rocket: false,
        is_pellet: false,
        is_barrel: false,
        is_boulder: false,
        is_knife: false,
        is_boomerang: false,
        is_grenade: false,
        is_acid: false,
        x,
        y,
        z,
        vx,
        vz: 0.0,
        dmg,
        life,
        age: 0.0,
        returned: false,
    }
}

impl CadillacsGame {
    pub fn new(mut save: CdSave) -> Self {
        save.cleared.resize(CD_TOTAL_STAGES, false);
        save.selected_stage = save.selected_stage.min(CD_TOTAL_STAGES - 1);
        save.selected_hero = save.selected_hero.min(3);
        let stage_idx = save.selected_stage;
        let hero_kind = CdHeroKind::ALL[save.selected_hero];
        let def = stage_def(stage_idx);
        let lives = if save.five_lives { 5 } else { 3 };
        let hero = Self::make_hero(hero_kind, lives, def.has_cadillac);
        let mut g = Self {
            save,
            screen: CdScreen::Title,
            outcome: CdOutcome::Playing,
            stage_idx,
            def,
            paused: false,
            qa_freeze: false,
            dirty_save: false,
            time: 0.0,
            hitstop_t: 0.0,
            stage_timer: 99.0,
            stage_intro_t: 0.0,
            clear_time_bonus: 0,
            no_death_bonus: 0,
            deaths_in_stage: 0,
            max_combo: 0,
            stage1_zone: 0,
            cam_x: 0.0,
            wave_idx: 0,
            wave_locked: false,
            boss_spawned: false,
            boss_reinforce_done: false,
            hazard_t: 3.2,
            parked_car: None,
            go_arrow: false,
            score: 0,
            combo_hits: 0,
            combo_timer: 0.0,
            screen_shake: 0.0,
            last_target_name: String::new(),
            last_target_ratio: 0.0,
            last_target_bars: 1,
            last_target_is_boss: false,
            jump_buf_t: 0.0,
            hero,
            enemies: Vec::new(),
            crates: Vec::new(),
            pickups: Vec::new(),
            projs: Vec::new(),
            bursts: Vec::new(),
            dusts: Vec::new(),
            popups: Vec::new(),
            sfx_queue: Vec::new(),
        };
        g.reset_stage_entities();
        g
    }

    fn make_hero(kind: CdHeroKind, lives: u32, in_car: bool) -> CdHero {
        let max_hp = kind.max_hp();
        CdHero {
            kind,
            x: 240.0,
            y: 525.0,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            facing: 1.0,
            hp: max_hp,
            max_hp,
            lives,
            combo_step: 0,
            combo_reset_t: 0.0,
            atk_t: 0.0,
            atk_cd: 0.0,
            dash_atk_t: 0.0,
            air_kick_t: 0.0,
            knee_t: 0.0,
            rising_t: 0.0,
            rising_cd: 0.0,
            down_recent_t: 0.0,
            sp_t: 0.0,
            throw_t: 0.0,
            knocked_t: 0.0,
            invuln_t: 0.0,
            hit_flash: 0.0,
            dashing: false,
            in_car,
            car_hp: if in_car { if kind == CdHeroKind::Jack { 5 } else { 4 } } else { 0 },
            car_max_hp: if kind == CdHeroKind::Jack { 5 } else { 4 },
            weapon: None,
            weapon_uses: 0,
            carrying: None,
            run_phase: 0.0,
            grappling: None,
            grapple_hits: 0,
            grapple_t: 0.0,
            tap_dir: 0.0,
            tap_t: 0.0,
            prev_mx_sign: 0.0,
            double_tap_dash: false,
            air_dash_boost: false,
            muzzle_t: 0.0,
            slash_t: 0.0,
        }
    }

    fn reset_stage_entities(&mut self) {
        self.crates = self
            .def
            .crates
            .iter()
            .map(|c| CdCrate { x: c.x, y: c.y, kind: c.kind, hp: 20.0, drop: c.drop, alive: true })
            .collect();
        self.enemies.clear();
        self.pickups.clear();
        self.projs.clear();
        self.bursts.clear();
        self.dusts.clear();
        self.popups.clear();
        self.sfx_queue.clear();
        self.hitstop_t = 0.0;
        self.wave_idx = 0;
        self.wave_locked = false;
        self.boss_spawned = false;
        self.boss_reinforce_done = false;
        self.hazard_t = 3.2;
        self.parked_car = None;
        self.go_arrow = false;
        self.stage_timer = 99.0;
        self.stage1_zone = 0;
        self.spawn_next_wave();
    }

    fn spawn_next_wave(&mut self) {
        if self.wave_idx < self.def.waves.len() {
            let wave_num = self.wave_idx;
            let w = self.def.waves[wave_num].clone();
            if self.stage_idx == 0 {
                if wave_num == 1 && self.stage1_zone < 1 {
                    self.stage1_zone = 1;
                    self.spawn_popup(self.hero.x + 80.0, self.hero.y, 130.0, "乘电梯下楼!".to_string(), [132, 232, 255]);
                } else if wave_num >= 2 && self.stage1_zone < 2 {
                    self.stage1_zone = 2;
                    self.spawn_popup(self.hero.x + 80.0, self.hero.y, 130.0, "海中都市废墟!".to_string(), [255, 224, 92]);
                }
            }
            for (idx, (x, y, kind, hp)) in w.spawns.into_iter().enumerate() {
                self.enemies.push(make_enemy(kind, x, y, hp, false, None, idx));
            }
            self.wave_idx += 1;
            self.wave_locked = true;
            self.go_arrow = false;
            self.stage_timer = 99.0;
        } else if !self.boss_spawned {
            self.boss_spawned = true;
            self.wave_locked = true;
            self.go_arrow = false;
            self.stage_timer = 99.0;
            if self.stage_idx == 0 {
                self.stage1_zone = 2;
            }
            let bx = self.cam_x + CD_DESIGN_W - 220.0;
            self.enemies.push(make_enemy(
                CdEnemyKind::FatCharger,
                bx,
                525.0,
                self.def.boss_hp,
                true,
                Some(self.def.boss_kind),
                0,
            ));
            self.last_target_name = self.def.boss_kind.name().to_string();
            self.last_target_ratio = 1.0;
            self.last_target_bars = self.def.boss_bars;
            self.last_target_is_boss = true;
            self.sfx_queue.push(CdSfx::BossWarn);
            self.spawn_popup(bx - 120.0, 480.0, 128.0, "BOSS 登场!".to_string(), [255, 118, 56]);
        }
    }

    /// 返回原版多层血条的 (当前层索引 0=红/1=黄/2=绿/3=青, 当前层填充比例 0..=1)。
    pub fn target_bar_layer_and_fill(&self) -> (u8, f32) {
        let bars = self.last_target_bars.max(1);
        let ratio = self.last_target_ratio.clamp(0.0, 1.0);
        let scaled = ratio * bars as f32;
        if scaled <= 0.0001 {
            return (0, 0.0);
        }
        let layer = (scaled.ceil() as u8).saturating_sub(1);
        let fill = (scaled - layer as f32).clamp(0.0, 1.0);
        (layer, fill)
    }

    pub fn select_hero(&mut self, idx: usize) {
        self.save.selected_hero = idx.min(3);
        self.dirty_save = true;
    }

    pub fn select_stage(&mut self, idx: usize) {
        self.save.selected_stage = idx.min(CD_TOTAL_STAGES - 1);
        self.stage_idx = self.save.selected_stage;
        self.dirty_save = true;
    }

    pub fn set_five_lives(&mut self, enabled: bool) {
        self.save.five_lives = enabled;
        self.dirty_save = true;
    }

    pub fn stage_rank(&self) -> &'static str {
        if self.deaths_in_stage == 0 && self.max_combo >= 8 {
            "S"
        } else if self.deaths_in_stage <= 1 {
            "A"
        } else {
            "B"
        }
    }

    pub fn start_stage(&mut self, idx: usize) {
        self.stage_idx = idx.min(CD_TOTAL_STAGES - 1);
        self.save.selected_stage = self.stage_idx;
        self.def = stage_def(self.stage_idx);
        let hero_kind = CdHeroKind::ALL[self.save.selected_hero.min(3)];
        let lives = if self.save.five_lives { 5 } else { 3 };
        self.hero = Self::make_hero(hero_kind, lives, self.def.has_cadillac);
        self.score = 0;
        self.combo_hits = 0;
        self.combo_timer = 0.0;
        self.cam_x = 0.0;
        self.time = 0.0;
        self.hitstop_t = 0.0;
        self.stage_timer = 99.0;
        self.stage_intro_t = 2.0;
        self.clear_time_bonus = 0;
        self.no_death_bonus = 0;
        self.deaths_in_stage = 0;
        self.max_combo = 0;
        self.stage1_zone = 0;
        self.screen_shake = 0.0;
        self.last_target_name.clear();
        self.last_target_ratio = 0.0;
        self.last_target_bars = 1;
        self.last_target_is_boss = false;
        self.paused = false;
        self.qa_freeze = false;
        self.outcome = CdOutcome::Playing;
        self.screen = CdScreen::Playing;
        self.reset_stage_entities();
        self.dirty_save = true;
    }

    pub fn next_stage(&mut self) {
        let n = (self.stage_idx + 1).min(CD_TOTAL_STAGES - 1);
        self.start_stage(n);
    }

    pub fn back_to_title(&mut self) {
        self.screen = CdScreen::Title;
        self.paused = false;
        self.qa_freeze = false;
        self.outcome = CdOutcome::Playing;
    }

    pub fn toggle_pause(&mut self) {
        if self.screen == CdScreen::Playing && self.outcome == CdOutcome::Playing {
            self.paused = !self.paused;
        }
    }

    pub fn step(&mut self, dt_raw: f32, input: CdInput) {
        if self.screen != CdScreen::Playing || self.paused || self.qa_freeze || self.outcome != CdOutcome::Playing {
            return;
        }
        let dt = dt_raw.clamp(0.0, 0.05);
        self.time += dt;
        if self.screen_shake > 0.0 {
            self.screen_shake = (self.screen_shake - dt * 32.0).max(0.0);
        }
        if self.stage_intro_t > 0.0 {
            self.stage_intro_t = (self.stage_intro_t - dt).max(0.0);
        }
        self.update_fx(dt);

        // Authentic Capcom hitstop freeze-frame bite: briefly locks actor & projectile motion!
        if self.hitstop_t > 0.0 {
            self.hitstop_t = (self.hitstop_t - dt).max(0.0);
            return;
        }

        // Classic arcade TIME 99 countdown
        self.stage_timer -= dt * 0.75;
        if self.stage_timer <= 0.0 {
            self.stage_timer = 30.0;
            if self.hero.hp > 10.0 {
                self.hero.hp = (self.hero.hp - 10.0).max(4.0);
            }
            let (hx, hy) = (self.hero.x, self.hero.y);
            self.spawn_popup(hx, hy, 108.0, "时间紧迫!".to_string(), [255, 118, 68]);
        }
        if self.combo_timer > 0.0 {
            self.combo_timer -= dt;
            if self.combo_timer <= 0.0 {
                self.combo_hits = 0;
            }
        }
        // Stage 5 (烈焰深山) falling volcano rock hazard with warning ring
        if self.def.has_volcano_rocks && !self.qa_freeze {
            self.hazard_t -= dt;
            if self.hazard_t <= 0.0 {
                self.hazard_t = 4.5;
                let tx = (self.hero.x + ((self.time * 137.0).sin() * 240.0))
                    .clamp(self.cam_x + 90.0, (self.cam_x + CD_DESIGN_W - 90.0).min(self.def.world_w - 90.0));
                let ty = (CD_LANE_TOP + 35.0 + ((self.time * 91.0).cos().abs() * (CD_LANE_BOT - CD_LANE_TOP - 70.0)))
                    .clamp(CD_LANE_TOP, CD_LANE_BOT);
                let mut rock = make_proj(false, tx, ty, 360.0, 0.0, 16.0, 3.0);
                rock.is_grenade = true;
                rock.is_boulder = true;
                rock.vz = -180.0;
                self.projs.push(rock);
                self.sfx_queue.push(CdSfx::BossWarn);
            }
        }
        self.update_hero(dt, input);
        self.update_projs(dt);
        self.update_enemies(dt);
        self.update_wave_progression(dt);
    }

    fn update_hero(&mut self, dt: f32, input: CdInput) {
        let h = &mut self.hero;
        h.atk_t = (h.atk_t - dt).max(0.0);
        h.atk_cd = (h.atk_cd - dt).max(0.0);
        h.dash_atk_t = (h.dash_atk_t - dt).max(0.0);
        h.air_kick_t = (h.air_kick_t - dt).max(0.0);
        h.knee_t = (h.knee_t - dt).max(0.0);
        h.rising_t = (h.rising_t - dt).max(0.0);
        h.rising_cd = (h.rising_cd - dt).max(0.0);
        h.sp_t = (h.sp_t - dt).max(0.0);
        h.throw_t = (h.throw_t - dt).max(0.0);
        h.invuln_t = (h.invuln_t - dt).max(0.0);
        h.hit_flash = (h.hit_flash - dt * 6.0).max(0.0);
        h.tap_t = (h.tap_t - dt).max(0.0);
        h.muzzle_t = (h.muzzle_t - dt).max(0.0);
        h.slash_t = (h.slash_t - dt).max(0.0);
        h.combo_reset_t = (h.combo_reset_t - dt).max(0.0);
        if h.combo_reset_t <= 0.0 {
            h.combo_step = 0;
        }

        // Knockdown flight, landing wakeup & quick-recovery roll (受身!)
        if h.knocked_t > 0.0 {
            if h.knocked_t < 0.24 && h.z <= 2.0 && (input.jump_pressed || input.atk_pressed) {
                let (hx, hy) = (h.x, h.y);
                h.knocked_t = 0.0;
                h.invuln_t = h.invuln_t.max(0.85);
                self.spawn_dust(hx, hy, 4, [232, 224, 198], 55.0);
                self.spawn_popup(hx, hy, 96.0, "受身!".to_string(), [132, 242, 255]);
                return;
            }
            h.knocked_t = (h.knocked_t - dt).max(0.0);
            h.x = (h.x + h.vx * dt).clamp(self.cam_x + 48.0, (self.cam_x + CD_DESIGN_W - 48.0).min(self.def.world_w - 48.0));
            h.vx *= 0.90;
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

        let mx = input.move_x.clamp(-1.0, 1.0);
        let my = input.move_y.clamp(-1.0, 1.0);
        if my > 0.45 {
            h.down_recent_t = 0.35;
        } else {
            h.down_recent_t = (h.down_recent_t - dt).max(0.0);
        }
        if mx.abs() > 0.14 {
            h.facing = if mx > 0.0 { 1.0 } else { -1.0 };
        }
        let mut emit_dash = false;
        if h.prev_mx_sign.abs() <= 0.25 && mx.abs() > 0.55 {
            let dir = mx.signum();
            if dir == h.tap_dir && h.tap_t > 0.0 && h.carrying.is_none() && h.z <= 2.0 {
                h.double_tap_dash = true;
                emit_dash = true;
            } else {
                h.tap_dir = dir;
                h.tap_t = 0.26;
            }
        }
        if mx.abs() < 0.25 || h.z > 2.0 || h.carrying.is_some() {
            h.double_tap_dash = false;
        }
        h.prev_mx_sign = mx;
        h.dashing = (input.dash_held || h.double_tap_dash) && mx.abs() > 0.12 && h.carrying.is_none();
        if emit_dash {
            let (hx, hy) = (h.x, h.y);
            self.sfx_queue.push(CdSfx::Dash);
            self.spawn_dust(hx, hy, 3, [224, 214, 190], 42.0);
        }
        let h = &mut self.hero;

        // Car eject (Stage 3 Cadillac) — park vehicle so player can re-enter!
        if h.in_car && input.jump_pressed {
            let (hx, hy, chp) = (h.x, h.y, h.car_hp);
            h.in_car = false;
            h.z = 20.0;
            h.vz = 420.0;
            h.invuln_t = 1.0;
            self.parked_car = Some((hx, hy, chp));
            self.spawn_dust(hx, hy, 4, [226, 216, 192], 60.0);
            self.spawn_popup(hx, hy, 90.0, "跳车!".to_string(), [255, 224, 92]);
            return;
        }

        // Re-enter parked Stage 3 Cadillac if close on foot
        if !h.in_car && h.z <= 2.0 && h.carrying.is_none() && (input.jump_pressed || input.atk_pressed) {
            if let Some((cx, cy, chp)) = self.parked_car {
                if chp > 0 && (h.x - cx).abs() < 110.0 && (h.y - cy).abs() < 52.0 {
                    h.in_car = true;
                    h.car_hp = chp;
                    h.x = cx;
                    h.y = cy;
                    h.grappling = None;
                    h.grapple_hits = 0;
                    h.invuln_t = h.invuln_t.max(0.6);
                    self.parked_car = None;
                    self.sfx_queue.push(CdSfx::Pickup);
                    self.spawn_popup(cx, cy, 92.0, "重新上车!".to_string(), [132, 236, 255]);
                    return;
                }
            }
        }

        let speed_mul = if h.in_car {
            if input.dash_held { 1.85 } else { 1.35 }
        } else if h.carrying.is_some() {
            if h.kind == CdHeroKind::Mess { 1.0 } else { 0.85 }
        } else if h.z > 0.1 && h.air_dash_boost {
            1.38
        } else if h.dashing {
            1.48
        } else {
            1.0
        };
        let speed = h.kind.speed() * speed_mul;
        if h.sp_t <= 0.0 && h.throw_t <= 0.0 {
            h.vx = if mx.abs() > 0.12 { mx * speed } else { 0.0 };
            h.vy = if my.abs() > 0.12 { my * speed * 0.62 } else { 0.0 };
        }
        if h.vx.abs() > 20.0 || h.vy.abs() > 20.0 {
            h.run_phase += dt * if h.dashing { 18.0 } else { 12.0 };
        }

        // Jump buffer + preserve running-jump horizontal momentum
        if input.jump_pressed && !h.in_car {
            self.jump_buf_t = 0.14;
        }
        if self.jump_buf_t > 0.0 {
            self.jump_buf_t = (self.jump_buf_t - dt).max(0.0);
            if h.z <= 0.1 {
                let (hx, hy) = (h.x, h.y);
                h.vz = JUMP_VEL;
                h.air_dash_boost = h.dashing;
                self.jump_buf_t = 0.0;
                h.grappling = None;
                h.grapple_hits = 0;
                h.grapple_t = 0.0;
                self.sfx_queue.push(CdSfx::Jump);
                self.spawn_dust(hx, hy, 3, [224, 214, 190], 38.0);
            }
        }
        let h = &mut self.hero;

        // Vertical jump physics + landing dust puff
        h.x = (h.x + h.vx * dt).clamp(self.cam_x + 48.0, (self.cam_x + CD_DESIGN_W - 48.0).min(self.def.world_w - 48.0));
        h.y = (h.y + h.vy * dt).clamp(CD_LANE_TOP, CD_LANE_BOT);
        if h.z > 0.0 || h.vz > 0.0 {
            h.vz -= GRAVITY * dt;
            h.z += h.vz * dt;
            if h.z <= 0.0 {
                let (hx, hy) = (h.x, h.y);
                h.z = 0.0;
                h.vz = 0.0;
                h.air_dash_boost = false;
                self.spawn_dust(hx, hy, 3, [218, 206, 180], 40.0);
            }
        }

        // Stage 3 Cadillac ramming damage!
        if self.hero.in_car && (self.hero.vx.abs() > 140.0 || input.atk_pressed) {
            let hx = self.hero.x;
            let hy = self.hero.y;
            let dmg = if input.dash_held { 48.0 } else { 28.0 };
            for i in 0..self.enemies.len() {
                if self.enemies[i].alive
                    && self.enemies[i].knocked_t <= 0.0
                    && (self.enemies[i].x - hx).abs() < 120.0
                    && (self.enemies[i].y - hy).abs() < 52.0
                {
                    self.damage_enemy(i, dmg, true, "撞击 +500!");
                    self.add_score(500);
                }
            }
        }

        // Maintain active grapple lock or acquire auto-grapple on foot
        if let Some(ei) = self.hero.grappling {
            self.hero.grapple_t += dt;
            if ei >= self.enemies.len() || !self.enemies[ei].alive || self.hero.grapple_t > 2.2 || self.hero.z > 2.0 || self.hero.in_car {
                self.hero.grappling = None;
                self.hero.grapple_hits = 0;
                self.hero.grapple_t = 0.0;
            } else {
                self.enemies[ei].x = self.hero.x + self.hero.facing * 54.0;
                self.enemies[ei].y = self.hero.y;
                self.enemies[ei].stun_t = 0.25;
                self.enemies[ei].ai_state = CdEnemyState::Approach;
                self.enemies[ei].facing = -self.hero.facing;
            }
        } else if !self.hero.in_car && self.hero.z <= 1.0 && self.hero.carrying.is_none() {
            for (i, e) in self.enemies.iter().enumerate() {
                if e.alive && !e.is_boss && e.knocked_t <= 0.0 && !e.enraged
                    && (e.x - self.hero.x).abs() < 54.0 && (e.y - self.hero.y).abs() < 26.0
                {
                    self.hero.grappling = Some(i);
                    self.hero.grapple_hits = 0;
                    self.hero.grapple_t = 0.0;
                    break;
                }
            }
        }

        // Mega Crush (AB HP-cost invincible clear)
        if input.sp_pressed && self.hero.sp_t <= 0.0 {
            self.trigger_mega_crush();
        }

        // Zero-HP-cost signature rising special (↓↑ + ATK / ↑ + ATK / rising_pressed)
        let rising_trigger = !self.hero.in_car
            && self.hero.z <= 2.0
            && self.hero.grappling.is_none()
            && self.hero.carrying.is_none()
            && self.hero.rising_cd <= 0.0
            && (input.rising_pressed
                || (input.atk_pressed
                    && ((self.hero.down_recent_t > 0.0 && my < -0.35)
                        || (my < -0.62 && !self.hero.dashing))));
        if rising_trigger {
            self.trigger_rising_special();
            return;
        }

        // Attack / Throw Carried Prop / Pickup / Grapple Knee×2 -> Throw / Dash Kick / Air Kick
        if (input.atk_pressed || (input.atk_held && self.hero.atk_cd <= 0.0)) && self.hero.atk_cd <= 0.0 {
            if let Some(kind) = self.hero.carrying.take() {
                self.throw_carried_prop(kind);
                return;
            }
            if self.try_pickup_item() {
                return;
            }
            if !self.hero.in_car && self.hero.grappling.is_none() && self.hero.weapon.is_none() && input.atk_pressed {
                if self.try_pickup_throwable() {
                    return;
                }
            }
            if let Some(ei) = self.hero.grappling {
                if self.hero.grapple_hits < 2 && mx.abs() < 0.35 {
                    self.hero.knee_t = 0.16;
                    self.hero.atk_cd = 0.16;
                    self.hero.grapple_hits += 1;
                    let mess_mul = if self.hero.kind == CdHeroKind::Mess { 1.35 } else { 1.0 };
                    self.damage_enemy(ei, 20.0 * self.hero.kind.atk_mul() * mess_mul, false, "膝撞!");
                    if ei >= self.enemies.len() || !self.enemies[ei].alive {
                        self.hero.grappling = None;
                        self.hero.grapple_hits = 0;
                        self.hero.grapple_t = 0.0;
                    }
                    return;
                } else {
                    self.hero.grappling = None;
                    self.hero.grapple_hits = 0;
                    self.hero.grapple_t = 0.0;
                    self.perform_grapple_throw(ei, mx);
                    return;
                }
            }
            if self.hero.in_car {
                self.hero.atk_cd = 0.24;
                self.hero.atk_t = 0.16;
                return;
            }
            if self.hero.z > 6.0 {
                let extra = if self.hero.kind == CdHeroKind::Mustapha { 28.0 } else { 0.0 };
                self.perform_melee_attack(105.0 + extra, 28.0 * self.hero.kind.atk_mul(), true, "", 0.18);
                self.hero.air_kick_t = 0.24;
            } else if self.hero.dashing {
                let lbl = self.hero.kind.dash_move_name();
                let extra = if self.hero.kind == CdHeroKind::Mustapha { 28.0 } else { 0.0 };
                self.perform_melee_attack(135.0 + extra, 38.0 * self.hero.kind.atk_mul(), true, lbl, 0.24);
                self.hero.dash_atk_t = 0.28;
                self.hero.vx = self.hero.facing * self.hero.kind.speed() * 1.9;
                self.sfx_queue.push(CdSfx::Dash);
            } else if let Some(w) = self.hero.weapon {
                self.use_weapon(w);
            } else {
                // Distinct 4-hit unarmed Capcom combo cadence!
                self.hero.combo_step = (self.hero.combo_step % 4) + 1;
                self.hero.combo_reset_t = 0.65;
                let (dmg, cd, knock, lbl) = match self.hero.combo_step {
                    1 => (16.0, 0.14, false, ""),
                    2 => (18.0, 0.14, false, ""),
                    3 => (24.0, 0.17, false, "重肘!"),
                    _ => (36.0, 0.26, true, "终结重踢!"),
                };
                let cd = if self.hero.kind == CdHeroKind::Jack { cd * 0.88 } else { cd };
                self.perform_melee_attack(98.0, dmg * self.hero.kind.atk_mul(), knock, lbl, cd);
            }
        }
    }

    fn trigger_rising_special(&mut self) {
        let lbl = self.hero.kind.rising_move_name();
        let dmg = 42.0 * self.hero.kind.atk_mul();
        self.hero.vz = 540.0;
        self.hero.rising_t = 0.36;
        self.hero.rising_cd = 0.60;
        self.hero.down_recent_t = 0.0;
        self.hero.invuln_t = self.hero.invuln_t.max(0.28);
        let (hx, hy, f) = (self.hero.x, self.hero.y, self.hero.facing);
        self.sfx_queue.push(CdSfx::Dash);
        self.bursts.push(CdBurstFx { x: hx + f * 52.0, y: hy, z: 76.0, r: 84.0, age: 0.0, max_age: 0.28, color: [255, 224, 92] });
        self.perform_melee_attack(142.0, dmg, true, lbl, 0.28);
    }

    fn try_pickup_throwable(&mut self) -> bool {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let mut found = None;
        for (i, cr) in self.crates.iter().enumerate() {
            if cr.alive
                && matches!(cr.kind, CdCrateKind::BlueBarrel | CdCrateKind::Boulder)
                && (cr.x - hx).abs() < 68.0
                && (cr.y - hy).abs() < 44.0
            {
                found = Some(i);
                break;
            }
        }
        let Some(i) = found else { return false; };
        let cx = self.crates[i].x;
        let cy = self.crates[i].y;
        let kind = self.crates[i].kind;
        let drop = self.crates[i].drop;
        self.crates[i].alive = false;
        self.pickups.push(CdPickup { x: cx, y: cy, kind: drop, uses: 0, alive: true });
        self.hero.carrying = Some(kind);
        self.hero.atk_cd = 0.20;
        self.sfx_queue.push(CdSfx::Pickup);
        let msg = if kind == CdCrateKind::BlueBarrel { "举起油桶!" } else { "举起巨石!" };
        self.spawn_popup(hx, hy, 96.0, msg.to_string(), [142, 222, 255]);
        true
    }

    fn throw_carried_prop(&mut self, kind: CdCrateKind) {
        self.hero.atk_t = 0.18;
        self.hero.atk_cd = 0.24;
        let mut p = make_proj(
            true,
            self.hero.x + self.hero.facing * 44.0,
            self.hero.y,
            68.0,
            self.hero.facing * 640.0,
            74.0,
            1.0,
        );
        p.is_barrel = kind == CdCrateKind::BlueBarrel;
        p.is_boulder = kind == CdCrateKind::Boulder;
        self.projs.push(p);
        let (hx, hy) = (self.hero.x, self.hero.y);
        self.spawn_popup(hx, hy, 96.0, "投掷砸击!".to_string(), [255, 214, 88]);
    }

    fn try_pickup_item(&mut self) -> bool {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let mut found = None;
        for (i, pk) in self.pickups.iter().enumerate() {
            if pk.alive && (pk.x - hx).abs() < 64.0 && (pk.y - hy).abs() < 42.0 {
                found = Some(i);
                break;
            }
        }
        let Some(i) = found else { return false; };
        let pk = self.pickups[i].clone();
        self.pickups[i].alive = false;
        self.sfx_queue.push(CdSfx::Pickup);
        match pk.kind {
            CdPickupKind::Food(f) => {
                if self.hero.hp >= self.hero.max_hp - 0.5 {
                    let pts = match f {
                        CdFoodKind::Fries => 1000,
                        CdFoodKind::Burger => 2000,
                        CdFoodKind::RoastMeat => 3000,
                        CdFoodKind::Lobster => 5000,
                    };
                    self.add_score(pts);
                    self.spawn_popup(pk.x, pk.y, 68.0, format!("满血 {} +{}!", f.name(), pts), [255, 228, 72]);
                } else {
                    self.hero.hp = (self.hero.hp + self.hero.max_hp * f.heal_pct()).min(self.hero.max_hp);
                    self.spawn_popup(pk.x, pk.y, 60.0, format!("{} 回血!", f.name()), [118, 246, 152]);
                }
            }
            CdPickupKind::Weapon(w) => {
                if let Some(old_w) = self.hero.weapon.take() {
                    let old_uses = self.hero.weapon_uses;
                    if old_uses > 0 {
                        let drop_x = (pk.x - self.hero.facing * 32.0)
                            .clamp(self.cam_x + 48.0, (self.cam_x + CD_DESIGN_W - 48.0).min(self.def.world_w - 48.0));
                        self.pickups.push(CdPickup { x: drop_x, y: pk.y, kind: CdPickupKind::Weapon(old_w), uses: old_uses, alive: true });
                    }
                }
                self.hero.weapon = Some(w);
                let base_uses = if pk.uses > 0 { pk.uses } else { w.max_uses() };
                let bonus = if self.hero.kind == CdHeroKind::Hannah && w.is_gun() {
                    ((base_uses as f32 * 0.25).ceil() as u32).max(2)
                } else {
                    0
                };
                self.hero.weapon_uses = base_uses + bonus;
                self.spawn_popup(pk.x, pk.y, 60.0, format!("拾取 {}!", w.name()), [255, 224, 92]);
            }
            CdPickupKind::GoldBar => {
                self.add_score(1000);
                self.spawn_popup(pk.x, pk.y, 60.0, "金条 +1000!".to_string(), [255, 228, 72]);
            }
        }
        true
    }

    fn perform_grapple_throw(&mut self, ei: usize, mx: f32) {
        self.hero.throw_t = 0.35;
        self.hero.invuln_t = 0.60;
        self.hero.atk_cd = 0.32;
        self.sfx_queue.push(CdSfx::Slam);
        let dir = if mx.abs() > 0.2 { mx.signum() } else { -self.hero.facing };
        self.hero.facing = dir;
        if ei < self.enemies.len() && self.enemies[ei].alive {
            let mess_mul = if self.hero.kind == CdHeroKind::Mess { 1.35 } else { 1.0 };
            self.damage_enemy(ei, 36.0 * self.hero.kind.atk_mul() * mess_mul, true, "过肩摔!");
            self.enemies[ei].vx = dir * 520.0;
            self.enemies[ei].thrown_bowling = true;
        }
        for j in 0..self.enemies.len() {
            if j != ei && self.enemies[j].alive && (self.enemies[j].x - self.hero.x).abs() < 150.0 && (self.enemies[j].y - self.hero.y).abs() < 55.0 {
                self.damage_enemy(j, 24.0, true, "");
            }
        }
    }

    fn use_weapon(&mut self, w: CdWeaponKind) {
        let mul = self.hero.kind.weapon_mul();
        let cd = w.fire_cd();
        self.hero.atk_cd = cd;
        self.hero.atk_t = 0.16;
        if w.is_gun() {
            let last_shot = self.hero.weapon_uses <= 1;
            self.hero.muzzle_t = 0.10;
            if w == CdWeaponKind::Shotgun {
                // Authentic CPS-1 3-pellet fan spread with knockback!
                for off in [-26.0_f32, 0.0, 26.0] {
                    let mut pellet = make_proj(
                        true,
                        self.hero.x + self.hero.facing * 48.0,
                        (self.hero.y + off).clamp(CD_LANE_TOP, CD_LANE_BOT),
                        48.0,
                        self.hero.facing * 980.0,
                        w.damage() * mul * 0.58,
                        0.95,
                    );
                    pellet.is_pellet = true;
                    self.projs.push(pellet);
                }
            } else {
                let mut shot = make_proj(
                    true,
                    self.hero.x + self.hero.facing * 48.0,
                    self.hero.y,
                    48.0,
                    self.hero.facing * if w == CdWeaponKind::Rocket { 680.0 } else { 980.0 },
                    w.damage() * mul,
                    1.2,
                );
                shot.is_rocket = w == CdWeaponKind::Rocket;
                self.projs.push(shot);
            }
            self.sfx_queue.push(if w == CdWeaponKind::Rocket { CdSfx::Explosion } else { CdSfx::Gunshot });
            self.screen_shake = self.screen_shake.max(if w == CdWeaponKind::Rocket { 7.5 } else if w == CdWeaponKind::Shotgun { 6.5 } else { 2.4 });
            if last_shot {
                let mut thrown = make_proj(
                    true,
                    self.hero.x + self.hero.facing * 32.0,
                    self.hero.y,
                    44.0,
                    self.hero.facing * 520.0,
                    32.0,
                    0.9,
                );
                thrown.is_thrown_gun = true;
                self.projs.push(thrown);
                self.hero.weapon = None;
                self.hero.weapon_uses = 0;
                self.spawn_popup(self.hero.x, self.hero.y, 92.0, "甩空枪!".to_string(), [255, 200, 96]);
            } else {
                self.hero.weapon_uses -= 1;
            }
        } else {
            self.hero.slash_t = 0.14;
            let hannah_melee = if self.hero.kind == CdHeroKind::Hannah { 1.25 } else { 1.0 };
            self.perform_melee_attack(118.0, w.damage() * mul * hannah_melee, true, w.name(), cd);
            if self.hero.weapon_uses <= 1 {
                self.hero.weapon = None;
                self.hero.weapon_uses = 0;
            } else {
                self.hero.weapon_uses -= 1;
            }
        }
    }

    fn trigger_mega_crush(&mut self) {
        self.hero.sp_t = 0.45;
        self.hero.invuln_t = 0.65;
        self.screen_shake = 14.0;
        self.sfx_queue.push(CdSfx::Explosion);
        let mut hit_any = false;
        let hx = self.hero.x;
        let hy = self.hero.y;
        self.bursts.push(CdBurstFx { x: hx, y: hy, z: 48.0, r: 160.0, age: 0.0, max_age: 0.35, color: [255, 196, 62] });
        for i in 0..self.enemies.len() {
            if self.enemies[i].alive && (self.enemies[i].x - hx).abs() < 210.0 && (self.enemies[i].y - hy).abs() < 96.0 {
                self.damage_enemy(i, 46.0 * self.hero.kind.atk_mul(), true, "必杀!");
                hit_any = true;
            }
        }
        if hit_any && self.hero.hp > 10.0 {
            self.hero.hp = (self.hero.hp - self.hero.max_hp * 0.08).max(4.0);
        }
    }

    fn perform_melee_attack(&mut self, reach: f32, dmg: f32, knock: bool, label: &str, cd: f32) {
        self.hero.atk_t = 0.16;
        self.hero.atk_cd = cd;
        let hx = self.hero.x;
        let hy = self.hero.y;
        let f = self.hero.facing;

        // Knock down incoming enemy knives / boomerangs with melee strike!
        let mut deflected: Vec<(f32, f32)> = Vec::new();
        for p in &mut self.projs {
            if !p.from_player && !p.is_grenade && p.life > 0.0 {
                let dx = (p.x - hx) * f;
                if dx > -18.0 && dx < reach + 16.0 && (p.y - hy).abs() < 56.0 {
                    p.life = -1.0;
                    deflected.push((p.x, p.y));
                }
            }
        }
        for (px, py) in deflected {
            self.add_score(300);
            self.sfx_queue.push(CdSfx::HitLight);
            self.bursts.push(CdBurstFx { x: px, y: py, z: 42.0, r: 44.0, age: 0.0, max_age: 0.20, color: [132, 242, 255] });
            self.spawn_popup(px, py, 96.0, "击落! +300".to_string(), [132, 242, 255]);
        }

        for ci in 0..self.crates.len() {
            if self.crates[ci].alive {
                let dx = (self.crates[ci].x - hx) * f;
                if dx > -16.0 && dx < reach && (self.crates[ci].y - hy).abs() < 48.0 {
                    self.crates[ci].hp -= dmg;
                    if self.crates[ci].hp <= 0.0 {
                        let cx = self.crates[ci].x;
                        let cy = self.crates[ci].y;
                        let drop = self.crates[ci].drop;
                        self.crates[ci].alive = false;
                        self.pickups.push(CdPickup { x: cx, y: cy, kind: drop, uses: 0, alive: true });
                        self.spawn_dust(cx, cy, 5, [198, 146, 82], 70.0);
                        self.bursts.push(CdBurstFx { x: cx, y: cy, z: 28.0, r: 62.0, age: 0.0, max_age: 0.30, color: [228, 178, 86] });
                        self.sfx_queue.push(CdSfx::HitHeavy);
                        self.add_score(200);
                    }
                }
            }
        }
        for i in 0..self.enemies.len() {
            if !self.enemies[i].alive || self.enemies[i].knocked_t > 0.25 {
                continue;
            }
            let dx = (self.enemies[i].x - hx) * f;
            if dx > -16.0 && dx < reach && (self.enemies[i].y - hy).abs() < 46.0 {
                self.damage_enemy(i, dmg, knock, label);
            }
        }
    }

    fn damage_enemy(&mut self, i: usize, dmg: f32, knock: bool, label: &str) {
        if !self.enemies[i].alive {
            return;
        }
        let hero_facing = self.hero.facing;
        let was_windup = self.enemies[i].ai_state == CdEnemyState::Windup;
        let actual_dmg = if was_windup { dmg * 1.25 } else { dmg };
        let e = &mut self.enemies[i];
        e.hp = (e.hp - actual_dmg).max(0.0);
        e.hit_flash = 1.0;
        e.stun_t = if was_windup { 0.55 } else { 0.28 };
        // Player strikes interrupt non-AirSlam windups with counter bonus!
        let counter_break = was_windup && (!e.is_boss || knock);
        if counter_break {
            e.ai_state = CdEnemyState::Approach;
            e.state_t = 0.0;
        }
        let mut air_slam = false;
        let was_air = e.z > 24.0;
        if knock {
            e.knocked_t = 0.52;
            e.bounced = false;
            e.ai_state = CdEnemyState::Approach;
            e.vx = hero_facing * 260.0;
            if was_air {
                e.vz = -420.0;
                air_slam = true;
            } else {
                e.vz = 290.0;
            }
        }
        let ex = e.x;
        let ey = e.y;
        let ratio = (e.hp / e.max_hp.max(1.0)).clamp(0.0, 1.0);
        let name = if let Some(bk) = e.boss_kind { bk.name().to_string() } else { e.kind.name().to_string() };
        let is_boss = e.is_boss;
        let boss_bars = if is_boss { self.def.boss_bars } else { 1 };
        let became_enraged = !is_boss && e.kind == CdEnemyKind::Velociraptor && e.hp > 0.0 && !e.enraged;
        if became_enraged {
            e.enraged = true;
            e.enrage_t = 2.6;
            e.enrage_dir = hero_facing;
        }
        let became_phase2 = e.boss_kind == Some(CdBossKind::Morgan) && e.hp > 0.0 && ratio < 0.5 && !e.phase2;
        if became_phase2 {
            e.phase2 = true;
            e.special_cd = 0.4;
        }
        let should_reinforce = is_boss && e.hp > 0.0 && ratio < 0.55 && !self.boss_reinforce_done;
        if should_reinforce {
            self.boss_reinforce_done = true;
        }

        // Authentic Capcom hitstop freeze-frame + screen shake + punch SFX!
        self.hitstop_t = self.hitstop_t.max(if knock || counter_break { 0.068 } else { 0.038 });
        self.screen_shake = self.screen_shake.max(if knock || counter_break { 8.5 } else { 3.2 });
        self.sfx_queue.push(if knock || counter_break { CdSfx::HitHeavy } else { CdSfx::HitLight });

        self.last_target_name = name;
        self.last_target_ratio = ratio;
        self.last_target_bars = boss_bars;
        self.last_target_is_boss = is_boss;

        self.combo_hits += 1;
        self.max_combo = self.max_combo.max(self.combo_hits);
        self.combo_timer = 2.0;
        if air_slam {
            self.sfx_queue.push(CdSfx::Slam);
            self.screen_shake = self.screen_shake.max(8.0);
            self.spawn_popup(ex, ey, 118.0, "重砸!".to_string(), [255, 198, 72]);
        }
        if self.combo_hits == 10 {
            self.add_score(500);
            self.spawn_popup(ex, ey, 134.0, "10 HITS · 连击达人!".to_string(), [255, 232, 82]);
        } else if self.combo_hits == 15 {
            self.add_score(1500);
            self.spawn_popup(ex, ey, 134.0, "15 HITS · 街机无双!".to_string(), [255, 168, 52]);
        }
        self.bursts.push(CdBurstFx { x: ex, y: ey, z: 48.0, r: if knock { 58.0 } else { 42.0 }, age: 0.0, max_age: 0.22, color: [255, 224, 92] });
        if counter_break {
            self.add_score(500);
            self.spawn_popup(ex, ey, 114.0, "破招! +500".to_string(), [132, 242, 255]);
        }
        if should_reinforce {
            let rx = if self.hero.x > self.cam_x + CD_DESIGN_W * 0.5 {
                self.cam_x + 70.0
            } else {
                (self.cam_x + CD_DESIGN_W - 70.0).min(self.def.world_w - 70.0)
            };
            let ry = self.hero.y.clamp(CD_LANE_TOP, CD_LANE_BOT);
            let helper_kind = if self.stage_idx % 2 == 0 { CdEnemyKind::PunkThug } else { CdEnemyKind::KnifeHood };
            let hp = 56.0 * (1.0 + self.stage_idx as f32 * 0.14);
            self.enemies.push(make_enemy(helper_kind, rx, ry, hp, false, None, self.enemies.len()));
            self.spawn_popup(rx, ry, 118.0, "敌方增援!".to_string(), [255, 138, 68]);
        }
        if became_enraged {
            self.spawn_popup(ex, ey, 98.0, "恐龙暴走!".to_string(), [255, 92, 68]);
        } else if became_phase2 {
            self.sfx_queue.push(CdSfx::Phase2Roar);
            self.sfx_queue.push(CdSfx::BossWarn);
            self.spawn_dust(ex, ey, 8, [255, 152, 68], 96.0);
            self.spawn_popup(ex, ey, 118.0, "BOSS 狂暴!".to_string(), [255, 112, 52]);
        } else if !label.is_empty() && !counter_break {
            self.spawn_popup(ex, ey, 90.0, label.to_string(), [255, 224, 72]);
        }
        if self.enemies[i].hp <= 0.0 {
            self.enemies[i].alive = false;
            self.enemies[i].corpse_t = 0.48;
            self.add_score(if is_boss { 5000 } else { 300 });
            if is_boss {
                let bonus = self.stage_timer.ceil().max(0.0) as u64 * 100;
                self.clear_time_bonus = bonus;
                self.add_score(bonus);
                if self.deaths_in_stage == 0 {
                    self.no_death_bonus = 3000;
                    self.add_score(3000);
                }
                self.sfx_queue.push(CdSfx::Explosion);
                self.sfx_queue.push(CdSfx::StageClear);
                self.screen_shake = 16.0;
                self.save.cleared[self.stage_idx] = true;
                self.dirty_save = true;
                self.outcome = if self.stage_idx + 1 >= CD_TOTAL_STAGES {
                    CdOutcome::CampaignVictory
                } else {
                    CdOutcome::StageClear
                };
            }
        }
    }

    fn damage_hero(&mut self, dmg: f32, knock: bool, dir: f32) {
        if self.hero.invuln_t > 0.0 || dmg <= 0.0 {
            return;
        }
        if self.hero.in_car {
            self.hero.invuln_t = 0.7;
            self.hero.car_hp = self.hero.car_hp.saturating_sub(1);
            self.screen_shake = self.screen_shake.max(8.0);
            self.sfx_queue.push(CdSfx::HitHeavy);
            if self.hero.car_hp == 0 {
                self.hero.in_car = false;
                self.hero.vz = 320.0;
                self.hero.knocked_t = 0.42;
                self.sfx_queue.push(CdSfx::Explosion);
                self.spawn_popup(self.hero.x, self.hero.y, 90.0, "车辆损毁!".to_string(), [255, 132, 64]);
            }
            return;
        }
        self.hero.hp = (self.hero.hp - dmg).max(0.0);
        self.hero.hit_flash = 1.0;
        self.hero.grappling = None;
        self.hero.grapple_hits = 0;
        self.screen_shake = self.screen_shake.max(if knock { 9.5 } else { 4.5 });
        self.sfx_queue.push(if knock { CdSfx::HitHeavy } else { CdSfx::HitLight });
        if knock {
            if let Some(old_w) = self.hero.weapon.take() {
                let old_uses = self.hero.weapon_uses;
                self.hero.weapon_uses = 0;
                if old_uses > 0 {
                    let drop_x = (self.hero.x - dir * 40.0)
                        .clamp(self.cam_x + 48.0, (self.cam_x + CD_DESIGN_W - 48.0).min(self.def.world_w - 48.0));
                    self.pickups.push(CdPickup { x: drop_x, y: self.hero.y, kind: CdPickupKind::Weapon(old_w), uses: old_uses, alive: true });
                    self.spawn_popup(self.hero.x, self.hero.y, 96.0, "武器掉落!".to_string(), [255, 186, 86]);
                }
            }
            self.hero.knocked_t = 0.46;
            self.hero.vx = dir * 240.0;
            self.hero.vz = 320.0;
            self.hero.invuln_t = 1.25;
        } else {
            self.hero.invuln_t = 0.55;
        }
        if self.hero.hp <= 0.0 {
            self.deaths_in_stage += 1;
            if self.hero.lives <= 1 {
                self.hero.lives = 0;
                self.outcome = CdOutcome::GameOver;
            } else {
                self.hero.lives -= 1;
                self.hero.hp = self.hero.max_hp;
                self.hero.invuln_t = 1.6;
                self.hero.knocked_t = 0.0;
                self.hero.z = 0.0;
                self.hero.vz = 0.0;
            }
        }
    }

    fn update_projs(&mut self, dt: f32) {
        let mut p_hits: Vec<(usize, f32, bool, bool, f32, f32)> = Vec::new();
        let mut e_hits: Vec<(f32, bool, f32)> = Vec::new();
        let mut blasts: Vec<(f32, f32, f32, bool, bool)> = Vec::new(); // (x, y, dmg, enemy_owned, hurts_enemies)
        let hx = self.hero.x;
        let hy = self.hero.y;
        let hz = self.hero.z;

        for p in &mut self.projs {
            p.life -= dt;
            p.age += dt;
            p.x += p.vx * dt;

            if p.is_barrel || p.is_boulder {
                p.z = (p.z - 42.0 * dt).max(16.0);
            }
            if p.is_boomerang && !p.returned && p.age >= 0.45 {
                p.vx = -p.vx;
                p.returned = true;
            }
            if p.is_grenade {
                p.vz -= GRAVITY * 0.65 * dt;
                p.z += p.vz * dt;
                if p.z <= 2.0 {
                    p.life = -1.0;
                    blasts.push((p.x, p.y, p.dmg, !p.from_player, p.is_boulder));
                    continue;
                }
            }

            if p.from_player {
                let mut hit = false;
                for (i, e) in self.enemies.iter().enumerate() {
                    if e.alive && (e.x - p.x).abs() < 46.0 && (e.y - p.y).abs() < 46.0 {
                        p_hits.push((i, p.dmg, p.is_rocket || p.is_pellet || p.is_thrown_gun || p.is_barrel || p.is_boulder, p.is_barrel || p.is_rocket, p.x, p.y));
                        p.life = -1.0;
                        hit = true;
                        break;
                    }
                }
                if !hit && p.life <= 0.0 && (p.is_barrel || p.is_rocket) {
                    p_hits.push((usize::MAX, 0.0, true, true, p.x, p.y));
                }
            } else if !p.is_grenade {
                // Enemy knife / pistol bullet / boomerang / acid glob — dodgeable by jumping or changing Y-lane!
                if (hx - p.x).abs() < 40.0 && (hy - p.y).abs() < 34.0 && (hz - p.z).abs() < 48.0 {
                    let knock = p.is_boomerang || p.is_acid;
                    e_hits.push((p.dmg, knock, p.vx.signum()));
                    p.life = -1.0;
                }
            }
        }
        self.projs.retain(|p| p.life > 0.0);

        for (i, dmg, knock, explode, bx, by) in p_hits {
            if i != usize::MAX {
                self.damage_enemy(i, dmg, knock, if explode { "油桶轰爆!" } else { "" });
            }
            if explode {
                self.screen_shake = 13.0;
                self.sfx_queue.push(CdSfx::Explosion);
                self.bursts.push(CdBurstFx { x: bx, y: by, z: 42.0, r: 145.0, age: 0.0, max_age: 0.36, color: [255, 134, 42] });
                for j in 0..self.enemies.len() {
                    if j != i && self.enemies[j].alive && (self.enemies[j].x - bx).abs() < 145.0 && (self.enemies[j].y - by).abs() < 78.0 {
                        self.damage_enemy(j, 52.0, true, "");
                    }
                }
                // Chain-detonate nearby blue oil barrels!
                let mut chain_barrels: Vec<(f32, f32, CdPickupKind)> = Vec::new();
                for cr in &mut self.crates {
                    if cr.alive
                        && cr.kind == CdCrateKind::BlueBarrel
                        && (cr.x - bx).abs() < 170.0
                        && (cr.y - by).abs() < 92.0
                    {
                        cr.alive = false;
                        chain_barrels.push((cr.x, cr.y, cr.drop));
                    }
                }
                for (cx, cy, drop) in chain_barrels {
                    let uses = match drop {
                        CdPickupKind::Weapon(w) => w.max_uses(),
                        _ => 1,
                    };
                    self.pickups.push(CdPickup { x: cx, y: cy, kind: drop, uses, alive: true });
                    self.add_score(800);
                    self.screen_shake = self.screen_shake.max(11.0);
                    self.sfx_queue.push(CdSfx::Explosion);
                    self.bursts.push(CdBurstFx { x: cx, y: cy, z: 46.0, r: 155.0, age: 0.0, max_age: 0.38, color: [255, 108, 28] });
                    self.spawn_dust(cx, cy, 8, [255, 168, 72], 92.0);
                    self.spawn_popup(cx, cy, 114.0, "连锁引爆! +800".to_string(), [255, 224, 72]);
                    for j in 0..self.enemies.len() {
                        if self.enemies[j].alive && (self.enemies[j].x - cx).abs() < 155.0 && (self.enemies[j].y - cy).abs() < 84.0 {
                            self.damage_enemy(j, 42.0, true, "");
                        }
                    }
                }
            }
        }
        for (bx, by, dmg, enemy_owned, hurts_enemies) in blasts {
            self.screen_shake = self.screen_shake.max(10.5);
            self.sfx_queue.push(CdSfx::Explosion);
            self.bursts.push(CdBurstFx { x: bx, y: by, z: 36.0, r: 115.0, age: 0.0, max_age: 0.36, color: [255, 128, 38] });
            if enemy_owned && (hx - bx).abs() < 115.0 && (hy - by).abs() < 68.0 {
                let dir = if hx >= bx { 1.0 } else { -1.0 };
                self.damage_hero(dmg, true, dir);
            }
            if hurts_enemies {
                for j in 0..self.enemies.len() {
                    if self.enemies[j].alive && (self.enemies[j].x - bx).abs() < 115.0 && (self.enemies[j].y - by).abs() < 68.0 {
                        self.damage_enemy(j, 36.0, true, "落石砸伤!");
                    }
                }
            }
        }
        for (dmg, knock, dir) in e_hits {
            self.damage_hero(dmg, knock, dir);
        }
    }

    fn update_enemies(&mut self, dt: f32) {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let cam_left = self.cam_x + 30.0;
        let cam_right = self.cam_x + CD_DESIGN_W - 30.0;
        let mut hero_hits: Vec<(f32, bool, f32)> = Vec::new();
        let mut trample_hits: Vec<(usize, f32)> = Vec::new();
        let mut bowling_hits: Vec<(usize, f32)> = Vec::new();
        let mut dust_spawns: Vec<(f32, f32)> = Vec::new();
        let mut new_projs: Vec<CdProjectile> = Vec::new();
        let mut new_bursts: Vec<CdBurstFx> = Vec::new();
        let mut new_popups: Vec<(f32, f32, f32, &'static str, [u8; 3])> = Vec::new();
        let mut new_sfx: Vec<CdSfx> = Vec::new();
        let mut slam_shake = 0.0_f32;

        let snapshot: Vec<(usize, f32, f32, CdEnemyKind, bool)> = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.alive)
            .map(|(i, e)| (i, e.x, e.y, e.kind, e.is_boss))
            .collect();

        for (idx, e) in self.enemies.iter_mut().enumerate() {
            if !e.alive {
                continue;
            }
            e.hit_flash = (e.hit_flash - dt * 6.0).max(0.0);
            if e.z > 0.0 || e.vz > 0.0 {
                e.vz -= GRAVITY * dt;
                e.z += e.vz * dt;
                if e.z <= 0.0 {
                    e.z = 0.0;
                    // AirSlam impact shockwave for Butcher / Morgan P2 / Fessenden!
                    if e.ai_state == CdEnemyState::AirSlam {
                        e.vz = 0.0;
                        e.ai_state = CdEnemyState::Approach;
                        e.special_cd = 2.6;
                        e.atk_cd = 0.9;
                        slam_shake = slam_shake.max(14.0);
                        new_sfx.push(CdSfx::Slam);
                        new_sfx.push(CdSfx::Explosion);
                        new_bursts.push(CdBurstFx { x: e.x, y: e.y, z: 22.0, r: 145.0, age: 0.0, max_age: 0.36, color: [255, 162, 52] });
                        if (hx - e.x).abs() < 145.0 && (hy - e.y).abs() < 78.0 {
                            hero_hits.push((16.0, true, if hx >= e.x { 1.0 } else { -1.0 }));
                        }
                    } else if e.knocked_t > 0.14 && !e.bounced {
                        // Single crisp road bounce on knockdown!
                        e.vz = 155.0;
                        e.bounced = true;
                        new_sfx.push(CdSfx::Slam);
                        dust_spawns.push((e.x, e.y));
                        new_bursts.push(CdBurstFx { x: e.x, y: e.y, z: 6.0, r: 28.0, age: 0.0, max_age: 0.18, color: [216, 198, 164] });
                    } else {
                        e.vz = 0.0;
                    }
                }
            }
            if e.knocked_t > 0.0 {
                e.knocked_t = (e.knocked_t - dt).max(0.0);
                e.x = (e.x + e.vx * dt).clamp(cam_left, cam_right);
                e.vx *= 0.88;
                if e.thrown_bowling {
                    for &(j, ox, oy, _, _) in &snapshot {
                        if j != idx && (ox - e.x).abs() < 64.0 && (oy - e.y).abs() < 36.0 {
                            bowling_hits.push((j, 26.0));
                        }
                    }
                }
                if e.knocked_t <= 0.0 {
                    e.thrown_bowling = false;
                }
                continue;
            }
            if e.stun_t > 0.0 {
                e.stun_t = (e.stun_t - dt).max(0.0);
                continue;
            }

            // Enraged red Velociraptor stampedes horizontally, trampling enemies & player!
            if e.enraged && e.enrage_t > 0.0 {
                e.enrage_t = (e.enrage_t - dt).max(0.0);
                e.x += 360.0 * e.enrage_dir * dt;
                e.facing = e.enrage_dir;
                if e.x < cam_left {
                    e.x = cam_left;
                    e.enrage_dir = 1.0;
                } else if e.x > cam_right {
                    e.x = cam_right;
                    e.enrage_dir = -1.0;
                }
                for &(j, ox, oy, okind, oboss) in &snapshot {
                    if j != idx && (okind != CdEnemyKind::Velociraptor || oboss)
                        && (ox - e.x).abs() < 64.0 && (oy - e.y).abs() < 34.0
                    {
                        trample_hits.push((j, 35.0));
                    }
                }
                if (hx - e.x).abs() < 64.0 && (hy - e.y).abs() < 34.0 {
                    hero_hits.push((10.0, true, e.enrage_dir));
                }
                if e.enrage_t <= 0.0 {
                    e.enraged = false;
                }
                continue;
            }

            e.atk_cd = (e.atk_cd - dt).max(0.0);
            e.special_cd = (e.special_cd - dt).max(0.0);
            let dx = hx - e.x;
            let dy = hy - e.y;

            match e.ai_state {
                CdEnemyState::AirSlam => {
                    // Homing arc toward locked landing ring
                    e.x += (e.slam_target_x - e.x) * (dt * 4.0).min(1.0);
                    e.y += (e.slam_target_y - e.y) * (dt * 4.0).min(1.0);
                    continue;
                }
                CdEnemyState::Charge => {
                    e.state_t -= dt;
                    let spd = match e.boss_kind {
                        Some(CdBossKind::SliceMutation) => 580.0,
                        Some(CdBossKind::Slice) => 540.0,
                        Some(CdBossKind::Hogg) => 460.0,
                        Some(CdBossKind::Vice) => 420.0,
                        _ => if e.kind == CdEnemyKind::Biker { 450.0 } else { 380.0 },
                    };
                    e.x = (e.x + e.facing * spd * dt).clamp(cam_left, cam_right);
                    if (hx - e.x).abs() < 74.0 && (hy - e.y).abs() < 38.0 {
                        hero_hits.push((if e.is_boss { 15.0 } else { 11.0 }, true, e.facing));
                        e.state_t = 0.0;
                    }
                    if e.state_t <= 0.0 {
                        e.ai_state = CdEnemyState::Approach;
                        e.atk_cd = 1.1;
                        e.special_cd = if e.is_boss { 2.0 } else { 2.6 };
                    }
                    continue;
                }
                CdEnemyState::Windup => {
                    e.state_t -= dt;
                    if e.state_t > 0.0 {
                        continue;
                    }
                    // Execute telegraphed attack!
                    if let Some(bk) = e.boss_kind {
                        match (bk, e.pending_move) {
                            (CdBossKind::Vice, 0) => {
                                new_sfx.push(CdSfx::Gunshot);
                                new_projs.push(make_proj(false, e.x + e.facing * 42.0, e.y, 48.0, e.facing * 640.0, 11.0, 1.4));
                                new_projs.push(make_proj(false, e.x + e.facing * 120.0, e.y, 48.0, e.facing * 640.0, 11.0, 1.4));
                                e.ai_state = CdEnemyState::Approach;
                                e.special_cd = 2.3;
                            }
                            (CdBossKind::Butcher, 0) | (CdBossKind::Morgan, 1) | (CdBossKind::Fessenden, 1) => {
                                e.ai_state = CdEnemyState::AirSlam;
                                e.slam_target_x = hx.clamp(cam_left + 40.0, cam_right - 40.0);
                                e.slam_target_y = hy.clamp(CD_LANE_TOP, CD_LANE_BOT);
                                e.vz = 680.0;
                                new_sfx.push(CdSfx::BossWarn);
                                new_popups.push((e.x, e.y, 120.0, "泰山压顶!", [255, 112, 56]));
                            }
                            (CdBossKind::Hogg, 0) => {
                                let mut g = make_proj(false, e.x + e.facing * 36.0, e.y, 64.0, e.facing * 320.0, 14.0, 2.0);
                                g.is_grenade = true;
                                g.vz = 360.0;
                                new_projs.push(g);
                                e.ai_state = CdEnemyState::Charge;
                                e.state_t = 0.72;
                                new_popups.push((e.x, e.y, 116.0, "飙车抛雷!", [255, 178, 62]));
                            }
                            (CdBossKind::Morgan, 0) => {
                                let mut g = make_proj(false, e.x + e.facing * 36.0, e.y, 64.0, e.facing * 340.0, 14.0, 2.0);
                                g.is_grenade = true;
                                g.vz = 380.0;
                                new_projs.push(g);
                                e.ai_state = CdEnemyState::Approach;
                                e.special_cd = 2.2;
                                new_popups.push((e.x, e.y, 112.0, "投掷炸药!", [255, 168, 52]));
                            }
                            (CdBossKind::Slice, 0) => {
                                let mut b = make_proj(false, e.x + e.facing * 44.0, e.y, 50.0, e.facing * 520.0, 12.0, 1.3);
                                b.is_boomerang = true;
                                new_projs.push(b);
                                e.ai_state = CdEnemyState::Approach;
                                e.special_cd = 2.0;
                                new_popups.push((e.x, e.y, 110.0, "回旋飞刀!", [122, 232, 255]));
                            }
                            (CdBossKind::SliceMutation, 0) => {
                                for off in [-24.0_f32, 24.0] {
                                    let mut b = make_proj(false, e.x + e.facing * 44.0, (e.y + off).clamp(CD_LANE_TOP, CD_LANE_BOT), 50.0, e.facing * 560.0, 13.0, 1.3);
                                    b.is_boomerang = true;
                                    new_projs.push(b);
                                }
                                e.ai_state = CdEnemyState::Approach;
                                e.special_cd = 2.0;
                                new_popups.push((e.x, e.y, 112.0, "双回旋刃!", [122, 232, 255]));
                            }
                            (CdBossKind::Parasite, 0) | (CdBossKind::Fessenden, 0) => {
                                for off in [-46.0_f32, 0.0, 46.0] {
                                    let mut a = make_proj(false, e.x + e.facing * 46.0, (e.y + off).clamp(CD_LANE_TOP, CD_LANE_BOT), 48.0, e.facing * 440.0, 12.0, 1.5);
                                    a.is_acid = true;
                                    new_projs.push(a);
                                }
                                e.ai_state = CdEnemyState::Approach;
                                e.special_cd = 2.2;
                                new_popups.push((e.x, e.y, 116.0, if bk == CdBossKind::Fessenden { "毒焰三连发!" } else { "毒液喷射!" }, [132, 252, 86]));
                            }
                            _ => {
                                e.ai_state = CdEnemyState::Charge;
                                e.state_t = 0.65;
                            }
                        }
                    } else if e.kind == CdEnemyKind::KnifeHood && e.pending_move == 1 {
                        let mut k = make_proj(false, e.x + e.facing * 38.0, e.y, 46.0, e.facing * 480.0, 10.0, 1.4);
                        k.is_knife = true;
                        new_projs.push(k);
                        e.ai_state = CdEnemyState::Approach;
                        e.special_cd = 2.5;
                    } else if matches!(e.kind, CdEnemyKind::Biker | CdEnemyKind::FatCharger) && e.pending_move == 1 {
                        e.ai_state = CdEnemyState::Charge;
                        e.state_t = if e.kind == CdEnemyKind::Biker { 0.75 } else { 0.65 };
                    } else {
                        // Standard close melee hit
                        e.ai_state = CdEnemyState::Attack;
                        e.atk_cd = if e.is_boss { 1.15 } else { 1.55 };
                        if dx.abs() < 96.0 && dy.abs() < 38.0 {
                            let dmg = if e.is_boss { 14.0 } else { 8.0 };
                            hero_hits.push((dmg, e.is_boss, e.facing));
                        }
                        e.ai_state = CdEnemyState::Approach;
                    }
                    continue;
                }
                CdEnemyState::Attack | CdEnemyState::Approach => {
                    e.facing = if dx >= 0.0 { 1.0 } else { -1.0 };
                    // Trigger Boss signature moves!
                    if let Some(bk) = e.boss_kind {
                        if e.special_cd <= 0.0 && dx.abs() < 620.0 {
                            let move_idx = match bk {
                                CdBossKind::Fessenden => (e.pending_move + 1) % 3,
                                CdBossKind::Morgan => if e.phase2 { 1 } else { 0 },
                                _ => (e.pending_move + 1) % 2,
                            };
                            e.pending_move = move_idx;
                            e.ai_state = CdEnemyState::Windup;
                            e.state_t = 0.46;
                            new_sfx.push(CdSfx::BossWarn);
                            continue;
                        }
                    } else if e.kind == CdEnemyKind::KnifeHood && e.special_cd <= 0.0 && dx.abs() > 170.0 && dx.abs() < 420.0 && dy.abs() < 36.0 {
                        e.pending_move = 1;
                        e.ai_state = CdEnemyState::Windup;
                        e.state_t = 0.42;
                        continue;
                    } else if matches!(e.kind, CdEnemyKind::Biker | CdEnemyKind::FatCharger) && e.special_cd <= 0.0 && dx.abs() > 150.0 && dx.abs() < 460.0 && dy.abs() < 40.0 {
                        e.pending_move = 1;
                        e.ai_state = CdEnemyState::Windup;
                        e.state_t = 0.46;
                        continue;
                    }

                    // Flanking lane approach so mobs surround player instead of clumping
                    let goal_x = if e.kind == CdEnemyKind::KnifeHood {
                        hx + e.flank_side * 250.0
                    } else {
                        hx + e.flank_side * 96.0
                    };
                    let fdx = goal_x - e.x;
                    let base_spd = match e.kind {
                        CdEnemyKind::Velociraptor | CdEnemyKind::Biker => 185.0,
                        _ => 115.0,
                    };
                    let spd = if e.phase2 { base_spd * 1.35 } else { base_spd };
                    if fdx.abs() > 18.0 {
                        e.x += fdx.signum() * spd * dt;
                    }
                    if dy.abs() > 14.0 {
                        e.y = (e.y + dy.signum() * spd * 0.58 * dt).clamp(CD_LANE_TOP, CD_LANE_BOT);
                    }
                    if e.atk_cd <= 0.0 && dx.abs() < 92.0 && dy.abs() < 34.0 {
                        e.pending_move = 2; // standard melee windup
                        e.ai_state = CdEnemyState::Windup;
                        e.state_t = if e.is_boss { 0.34 } else { 0.38 };
                    }
                }
            }
        }

        if slam_shake > 0.0 {
            self.screen_shake = self.screen_shake.max(slam_shake);
        }
        self.projs.extend(new_projs);
        self.bursts.extend(new_bursts);
        self.sfx_queue.extend(new_sfx);
        for (x, y, z, txt, col) in new_popups {
            self.spawn_popup(x, y, z, txt.to_string(), col);
        }
        for (dx, dy) in dust_spawns {
            self.spawn_dust(dx, dy, 4, [218, 206, 180], 46.0);
        }
        for (j, dmg) in bowling_hits {
            if j < self.enemies.len() && self.enemies[j].alive && self.enemies[j].knocked_t <= 0.0 {
                self.add_score(300);
                self.damage_enemy(j, dmg, true, "保龄撞倒! +300");
            }
        }
        for (j, dmg) in trample_hits {
            if j < self.enemies.len() && self.enemies[j].alive && self.enemies[j].knocked_t <= 0.0 {
                self.damage_enemy(j, dmg, true, "恐龙践踏!");
            }
        }
        for (dmg, knock, dir) in hero_hits {
            self.damage_hero(dmg, knock, dir);
        }
    }

    fn update_wave_progression(&mut self, dt: f32) {
        let alive_any = self.enemies.iter().any(|e| e.alive);
        if !alive_any {
            if !self.boss_spawned {
                self.wave_locked = false;
                self.go_arrow = true;
                let max_cam = (self.def.world_w - CD_DESIGN_W).max(0.0);
                let target_cam = (self.hero.x - CD_DESIGN_W * 0.35).clamp(0.0, max_cam);
                if target_cam > self.cam_x {
                    self.cam_x += (target_cam - self.cam_x) * (dt * 6.0).min(1.0);
                }
                if self.wave_idx < self.def.waves.len() && self.cam_x >= self.def.waves[self.wave_idx].lock_x {
                    self.spawn_next_wave();
                } else if self.wave_idx >= self.def.waves.len() && self.cam_x >= max_cam - 120.0 {
                    self.spawn_next_wave();
                }
            }
        }
    }

    fn spawn_popup(&mut self, x: f32, y: f32, z: f32, text: String, color: [u8; 3]) {
        self.popups.push(CdPopupFx { x, y, z, text, color, age: 0.0, max_age: 1.05 });
    }

    fn spawn_dust(&mut self, x: f32, y: f32, count: usize, color: [u8; 3], spread: f32) {
        for k in 0..count {
            if self.dusts.len() >= 48 {
                self.dusts.remove(0);
            }
            let frac = if count <= 1 { 0.0 } else { k as f32 / (count - 1) as f32 * 2.0 - 1.0 };
            self.dusts.push(CdDustFx {
                x: x + frac * 16.0,
                y,
                z: 4.0 + (k % 2) as f32 * 4.0,
                vx: frac * spread,
                vz: 50.0 + (k % 3) as f32 * 35.0,
                r: 6.5 + (k % 2) as f32 * 3.0,
                age: 0.0,
                max_age: 0.34,
                color,
            });
        }
    }

    /// 返回当前主攻击键在情境下的中文动作提示。
    pub fn context_atk_label(&self) -> &'static str {
        let h = &self.hero;
        if h.in_car {
            return "撞击";
        }
        if h.carrying.is_some() {
            return "投掷";
        }
        if h.grappling.is_some() {
            return if h.grapple_hits >= 2 { "过肩摔" } else { "膝撞" };
        }
        if self.pickups.iter().any(|p| p.alive && (p.x - h.x).abs() < 64.0 && (p.y - h.y).abs() < 42.0) {
            return "拾取";
        }
        if h.weapon.is_none()
            && self.crates.iter().any(|c| {
                c.alive
                    && matches!(c.kind, CdCrateKind::BlueBarrel | CdCrateKind::Boulder)
                    && (c.x - h.x).abs() < 68.0
                    && (c.y - h.y).abs() < 44.0
            })
        {
            return "举起";
        }
        if let Some((cx, cy, chp)) = self.parked_car {
            if chp > 0 && (h.x - cx).abs() < 110.0 && (h.y - cy).abs() < 52.0 {
                return "上车";
            }
        }
        "拳脚"
    }

    fn update_fx(&mut self, dt: f32) {
        for e in &mut self.enemies {
            if !e.alive && e.corpse_t > 0.0 {
                e.corpse_t = (e.corpse_t - dt).max(0.0);
            }
        }
        for d in &mut self.dusts {
            d.age += dt;
            d.x += d.vx * dt;
            d.vz -= 240.0 * dt;
            d.z = (d.z + d.vz * dt).max(0.0);
        }
        self.dusts.retain(|d| d.age < d.max_age);
        for b in &mut self.bursts {
            b.age += dt;
        }
        self.bursts.retain(|b| b.age < b.max_age);
        for p in &mut self.popups {
            p.age += dt;
            p.z += 42.0 * dt;
        }
        self.popups.retain(|p| p.age < p.max_age);
    }

    fn add_score(&mut self, pts: u64) {
        self.score += pts;
        if self.score > self.save.high_score {
            self.save.high_score = self.score;
            self.dirty_save = true;
        }
    }

    pub fn qa_setup_street_showcase(&mut self) {
        self.start_stage(0);
        self.qa_freeze = true;
        self.stage_intro_t = 0.0;
        self.stage_timer = 99.0;
        self.score = 48_200;
        self.combo_hits = 8;
        self.combo_timer = 2.0;
        self.hero.x = 465.0;
        self.hero.y = 562.0;
        self.hero.z = 54.0;
        self.hero.dash_atk_t = 0.25;
        self.hero.weapon = Some(CdWeaponKind::Shotgun);
        self.hero.weapon_uses = 6;
        self.enemies.clear();
        let mut p1 = make_enemy(CdEnemyKind::PunkThug, 730.0, 566.0, 55.0, false, None, 0);
        p1.z = 16.0;
        p1.hp = 24.0;
        p1.stun_t = 0.35;
        p1.hit_flash = 0.12;
        self.enemies.push(p1);
        let mut p2 = make_enemy(CdEnemyKind::PunkThug, 842.0, 612.0, 55.0, false, None, 1);
        p2.hp = 38.0;
        p2.stun_t = 0.35;
        self.enemies.push(p2);
        let mut dino = make_enemy(CdEnemyKind::Velociraptor, 1110.0, 540.0, 70.0, false, None, 2);
        dino.hp = 65.0;
        self.enemies.push(dino);
        self.crates.clear();
        self.crates.push(CdCrate { x: 1015.0, y: 625.0, kind: CdCrateKind::BlueBarrel, hp: 30.0, drop: CdPickupKind::Food(CdFoodKind::RoastMeat), alive: true });
        self.pickups.clear();
        self.pickups.push(CdPickup { x: 960.0, y: 660.0, kind: CdPickupKind::Food(CdFoodKind::RoastMeat), uses: 0, alive: true });
        self.pickups.push(CdPickup { x: 1035.0, y: 690.0, kind: CdPickupKind::Weapon(CdWeaponKind::Shotgun), uses: 0, alive: true });
        self.last_target_name = "莫西干暴徒".to_string();
        self.last_target_ratio = 0.44;
        self.last_target_bars = 1;
        self.bursts.clear();
        self.bursts.push(CdBurstFx { x: 625.0, y: 558.0, z: 146.0, r: 88.0, age: 0.04, max_age: 0.35, color: [255, 184, 48] });
        self.popups.clear();
        self.spawn_popup(760.0, 415.0, 120.0, "8 COMBO!".to_string(), [255, 224, 62]);
        self.go_arrow = true;
    }

    pub fn qa_setup_highway_showcase(&mut self) {
        self.start_stage(2);
        self.qa_freeze = true;
        self.stage_intro_t = 0.0;
        self.stage_timer = 99.0;
        self.score = 82_600;
        self.cam_x = self.def.world_w - CD_DESIGN_W;
        self.hero.in_car = true;
        self.hero.car_hp = 4;
        self.hero.x = self.cam_x + 420.0;
        self.hero.y = 602.0;
        self.crates.clear();
        self.crates.push(CdCrate { x: self.cam_x + 760.0, y: 620.0, kind: CdCrateKind::WoodenCrate, hp: 30.0, drop: CdPickupKind::GoldBar, alive: true });
        self.enemies.clear();
        let mut p1 = make_enemy(CdEnemyKind::PunkThug, self.cam_x + 650.0, 545.0, 55.0, false, None, 0);
        p1.z = 185.0;
        p1.hp = 20.0;
        p1.stun_t = 0.4;
        p1.knocked_t = 0.45;
        self.enemies.push(p1);
        let mut p2 = make_enemy(CdEnemyKind::PunkThug, self.cam_x + 835.0, 545.0, 55.0, false, None, 1);
        p2.z = 155.0;
        p2.hp = 20.0;
        p2.stun_t = 0.4;
        p2.knocked_t = 0.45;
        self.enemies.push(p2);
        let mut hogg = make_enemy(CdEnemyKind::FatCharger, self.cam_x + 1065.0, 535.0, 640.0, true, Some(CdBossKind::Hogg), 2);
        hogg.hp = 460.0;
        self.enemies.push(hogg);
        self.bursts.clear();
        self.bursts.push(CdBurstFx { x: self.cam_x + 668.0, y: 590.0, z: 46.0, r: 84.0, age: 0.04, max_age: 0.35, color: [255, 178, 42] });
        self.last_target_name = CdBossKind::Hogg.name().to_string();
        self.last_target_ratio = 460.0 / 640.0;
        self.last_target_bars = self.def.boss_bars;
        self.last_target_is_boss = true;
        self.popups.clear();
        self.spawn_popup(self.cam_x + 775.0, 485.0, 110.0, "撞击 +500!".to_string(), [255, 224, 62]);
    }

    pub fn qa_force_clear(&mut self) {
        self.enemies.clear();
        self.boss_spawned = true;
        self.wave_idx = self.def.waves.len();
        let mut b = make_enemy(CdEnemyKind::FatCharger, self.hero.x + 60.0, self.hero.y, 400.0, true, Some(self.def.boss_kind), 0);
        b.hp = 1.0;
        b.atk_cd = 5.0;
        self.enemies.push(b);
        self.damage_enemy(0, 50.0, true, "KO!");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flush_hitstop(g: &mut CadillacsGame) {
        for _ in 0..8 {
            if g.hitstop_t <= 0.0 {
                break;
            }
            g.step(1.0 / 60.0, CdInput::default());
        }
    }

    #[test]
    fn all_8_stages_valid_and_legacy_6_save_loads_cleanly() {
        for h in 0..4 {
            assert!(CdHeroKind::ALL[h].max_hp() > 80.0);
        }
        assert_eq!(CD_TOTAL_STAGES, 8);
        for i in 0..CD_TOTAL_STAGES {
            let d = stage_def(i);
            assert_eq!(d.index, i);
            assert_eq!(d.waves.len(), 3);
            assert!(!d.crates.is_empty());
            assert!(d.boss_hp >= 400.0);
        }
        let legacy_json = r#"{"selected_hero":0,"selected_stage":2,"cleared":[true,true,false,false,false,false],"high_score":999,"five_lives":true}"#;
        let parsed: CdSave = serde_json::from_str(legacy_json).expect("legacy 6-stage save parses");
        let g = CadillacsGame::new(parsed);
        assert_eq!(g.save.cleared.len(), 8);
        assert!(g.save.cleared[0] && g.save.cleared[1] && !g.save.cleared[7]);
    }

    #[test]
    fn dash_flying_kick_and_mega_crush_work() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.enemies[0].x = g.hero.x + 95.0;
        g.enemies[0].y = g.hero.y;
        let hp0 = g.enemies[0].hp;
        g.step(1.0 / 60.0, CdInput { move_x: 1.0, dash_held: true, atk_pressed: true, ..Default::default() });
        assert!(g.enemies[0].hp < hp0);

        flush_hitstop(&mut g);
        let hero_hp0 = g.hero.hp;
        g.enemies[1].x = g.hero.x + 60.0;
        g.enemies[1].y = g.hero.y;
        g.step(1.0 / 60.0, CdInput { sp_pressed: true, ..Default::default() });
        assert!(g.hero.hp < hero_hp0, "Mega Crush should cost small HP when hitting enemies");
        assert!(g.hero.invuln_t > 0.4);
    }

    #[test]
    fn grapple_two_knees_then_invuln_suplex_throw() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.enemies[0].hp = 120.0;
        g.enemies[0].max_hp = 120.0;
        g.enemies[0].x = g.hero.x + 28.0;
        g.enemies[0].y = g.hero.y;
        g.step(1.0 / 60.0, CdInput::default());
        assert_eq!(g.hero.grappling, Some(0));

        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert_eq!(g.hero.grapple_hits, 1);
        assert_eq!(g.hero.grappling, Some(0));
        flush_hitstop(&mut g);
        g.hero.atk_cd = 0.0;

        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert_eq!(g.hero.grapple_hits, 2);
        assert_eq!(g.hero.grappling, Some(0));
        flush_hitstop(&mut g);
        g.hero.atk_cd = 0.0;

        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert!(g.hero.grappling.is_none());
        assert!(g.hero.invuln_t > 0.5);
        assert!(g.enemies[0].knocked_t > 0.2);
    }

    #[test]
    fn rising_special_deals_damage_with_zero_hp_cost() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.enemies[0].x = g.hero.x + 90.0;
        g.enemies[0].y = g.hero.y;
        let hp0 = g.hero.hp;
        let ehp0 = g.enemies[0].hp;
        g.step(1.0 / 60.0, CdInput { move_y: 1.0, ..Default::default() });
        g.step(1.0 / 60.0, CdInput { move_y: -1.0, atk_pressed: true, ..Default::default() });
        assert_eq!(g.hero.hp, hp0, "Rising special must not cost hero HP");
        assert!(g.enemies[0].hp < ehp0, "Rising special must damage enemy");
        assert!(g.hero.rising_t > 0.1 && g.hero.vz > 200.0);
    }

    #[test]
    fn carry_and_throw_blue_barrel_explodes_enemies() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        assert_eq!(g.crates[0].kind, CdCrateKind::BlueBarrel);
        g.hero.x = g.crates[0].x - 36.0;
        g.hero.y = g.crates[0].y;
        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert_eq!(g.hero.carrying, Some(CdCrateKind::BlueBarrel));
        assert!(!g.crates[0].alive);

        g.hero.atk_cd = 0.0;
        g.enemies[0].x = g.hero.x + 120.0;
        g.enemies[0].y = g.hero.y;
        let hp0 = g.enemies[0].hp;
        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert!(g.hero.carrying.is_none());
        assert!(g.projs.iter().any(|p| p.is_barrel));
        for _ in 0..25 {
            g.step(1.0 / 60.0, CdInput::default());
        }
        assert!(g.enemies[0].hp < hp0, "Thrown blue barrel should damage & explode enemy");
    }

    #[test]
    fn hit_velociraptor_enrages_and_tramples_other_enemies() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        assert_eq!(g.enemies[2].kind, CdEnemyKind::Velociraptor);
        g.enemies[2].hp = 100.0;
        g.enemies[2].max_hp = 100.0;
        g.enemies[2].x = g.hero.x + 70.0;
        g.enemies[2].y = g.hero.y;
        g.enemies[0].x = g.enemies[2].x + 90.0;
        g.enemies[0].y = g.hero.y;
        let thug_hp0 = g.enemies[0].hp;

        g.damage_enemy(2, 15.0, false, "");
        assert!(g.enemies[2].enraged, "Surviving Velociraptor should enrage red");
        g.enemies[2].stun_t = 0.0;
        for _ in 0..35 {
            g.step(1.0 / 60.0, CdInput::default());
        }
        assert!(g.enemies[0].hp < thug_hp0, "Enraged dino should trample nearby enemy");
    }

    #[test]
    fn hitstop_freezes_motion_briefly_then_resumes() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.enemies[0].x = g.hero.x + 80.0;
        g.enemies[0].y = g.hero.y;
        g.damage_enemy(0, 10.0, true, "");
        assert!(g.hitstop_t > 0.04);
        assert!(g.screen_shake > 5.0);
        let frozen_x = g.enemies[0].x;
        g.step(1.0 / 60.0, CdInput::default());
        assert_eq!(g.enemies[0].x, frozen_x, "Hitstop must freeze motion briefly");
        for _ in 0..10 {
            g.step(1.0 / 60.0, CdInput::default());
        }
        assert_eq!(g.hitstop_t, 0.0);
        assert!(g.enemies[0].x != frozen_x, "Motion must resume after hitstop");
    }

    #[test]
    fn knife_hood_winds_up_and_throws_enemy_knife() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.enemies.clear();
        let mut k = make_enemy(CdEnemyKind::KnifeHood, g.hero.x + 280.0, g.hero.y, 60.0, false, None, 0);
        k.special_cd = 0.0;
        g.enemies.push(k);
        g.step(1.0 / 60.0, CdInput::default());
        assert_eq!(g.enemies[0].ai_state, CdEnemyState::Windup);
        for _ in 0..36 {
            g.step(1.0 / 60.0, CdInput::default());
        }
        assert!(g.projs.iter().any(|p| !p.from_player && p.is_knife));
    }

    #[test]
    fn boss_signatures_fire_bullets_grenades_boomerangs_acid_and_air_slam() {
        let cases = [
            (0, CdBossKind::Vice, 0),
            (1, CdBossKind::Butcher, 0),
            (2, CdBossKind::Hogg, 0),
            (3, CdBossKind::Slice, 0),
            (5, CdBossKind::Parasite, 0),
        ];
        for (stage, bk, pending) in cases {
            let mut g = CadillacsGame::new(CdSave::default());
            g.start_stage(stage);
            g.enemies.clear();
            let mut b = make_enemy(CdEnemyKind::FatCharger, g.hero.x + 300.0, g.hero.y, 500.0, true, Some(bk), 0);
            b.ai_state = CdEnemyState::Windup;
            b.state_t = 0.01;
            b.pending_move = pending;
            g.enemies.push(b);
            g.step(1.0 / 60.0, CdInput::default());
            match bk {
                CdBossKind::Vice => assert!(g.projs.iter().any(|p| !p.from_player)),
                CdBossKind::Butcher => assert_eq!(g.enemies[0].ai_state, CdEnemyState::AirSlam),
                CdBossKind::Hogg => {
                    assert!(g.projs.iter().any(|p| p.is_grenade));
                    assert_eq!(g.enemies[0].ai_state, CdEnemyState::Charge);
                }
                CdBossKind::Slice => assert!(g.projs.iter().any(|p| p.is_boomerang)),
                CdBossKind::Parasite => assert_eq!(g.projs.iter().filter(|p| p.is_acid).count(), 3),
                _ => {}
            }
        }
    }

    #[test]
    fn combat_emits_sfx_events_for_hit_gun_boom_and_pickup() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.sfx_queue.clear();
        g.enemies[0].x = g.hero.x + 80.0;
        g.enemies[0].y = g.hero.y;
        g.damage_enemy(0, 10.0, false, "");
        assert!(g.sfx_queue.contains(&CdSfx::HitLight));

        g.hero.weapon = Some(CdWeaponKind::Shotgun);
        g.hero.weapon_uses = 4;
        g.hero.atk_cd = 0.0;
        g.hitstop_t = 0.0;
        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert!(g.sfx_queue.contains(&CdSfx::Gunshot));

        flush_hitstop(&mut g);
        g.step(1.0 / 60.0, CdInput { sp_pressed: true, ..Default::default() });
        assert!(g.sfx_queue.contains(&CdSfx::Explosion));
    }

    #[test]
    fn crate_drop_food_and_empty_gun_throw() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        assert_eq!(g.crates[1].kind, CdCrateKind::WoodenCrate);
        g.hero.x = g.crates[1].x - 50.0;
        g.hero.y = g.crates[1].y;
        g.crates[1].hp = 10.0;
        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert!(!g.crates[1].alive && !g.pickups.is_empty());

        g.pickups.clear();
        g.hero.weapon = Some(CdWeaponKind::Shotgun);
        g.hero.weapon_uses = 1;
        g.hero.atk_cd = 0.0;
        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert!(g.hero.weapon.is_none(), "last shot discards empty gun");
        assert!(g.projs.iter().any(|p| p.is_thrown_gun), "empty gun should be thrown forward");
    }

    #[test]
    fn stage_3_cadillac_rams_bikers_and_clears_boss() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(2);
        assert!(g.hero.in_car);
        g.enemies[0].x = g.hero.x + 70.0;
        g.enemies[0].y = g.hero.y;
        let s0 = g.score;
        g.step(1.0 / 60.0, CdInput { move_x: 1.0, dash_held: true, ..Default::default() });
        assert!(g.score >= s0 + 500);
        g.qa_force_clear();
        assert_eq!(g.outcome, CdOutcome::StageClear);
    }

    #[test]
    fn double_tap_forward_triggers_dash_and_dash_kick() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.sfx_queue.clear();
        g.step(1.0 / 60.0, CdInput { move_x: 1.0, ..Default::default() });
        assert!(!g.hero.dashing);
        g.step(1.0 / 60.0, CdInput { move_x: 0.0, ..Default::default() });
        g.step(1.0 / 60.0, CdInput { move_x: 1.0, ..Default::default() });
        assert!(g.hero.double_tap_dash && g.hero.dashing);
        assert!(g.sfx_queue.contains(&CdSfx::Dash));

        g.enemies[0].x = g.hero.x + 95.0;
        g.enemies[0].y = g.hero.y;
        g.step(1.0 / 60.0, CdInput { move_x: 1.0, atk_pressed: true, ..Default::default() });
        assert!(g.hero.dash_atk_t > 0.1, "Double-tap dash + ATK should execute dash kick");

        flush_hitstop(&mut g);
        g.step(1.0 / 60.0, CdInput { move_x: 0.0, ..Default::default() });
        assert!(!g.hero.double_tap_dash);
    }

    #[test]
    fn new_sfx_events_emitted_on_jump_throw_and_clear() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.sfx_queue.clear();
        g.step(1.0 / 60.0, CdInput { jump_pressed: true, ..Default::default() });
        assert!(g.sfx_queue.contains(&CdSfx::Jump));

        // Reset on ground and verify grapple throw emits Slam
        g.hero.z = 0.0;
        g.hero.vz = 0.0;
        g.enemies[0].hp = 120.0;
        g.enemies[0].max_hp = 120.0;
        g.enemies[0].x = g.hero.x + 28.0;
        g.enemies[0].y = g.hero.y;
        g.step(1.0 / 60.0, CdInput::default());
        assert_eq!(g.hero.grappling, Some(0));
        g.sfx_queue.clear();
        g.step(1.0 / 60.0, CdInput { move_x: 1.0, atk_pressed: true, ..Default::default() });
        assert!(g.sfx_queue.contains(&CdSfx::Slam));

        // Verify boss clear emits StageClear and awards time bonus
        let score_before = g.score;
        g.stage_timer = 50.0;
        g.sfx_queue.clear();
        g.qa_force_clear();
        assert_eq!(g.outcome, CdOutcome::StageClear);
        assert!(g.sfx_queue.contains(&CdSfx::StageClear));
        assert_eq!(g.clear_time_bonus, 5000);
        assert!(g.score >= score_before + 10_000);
    }

    #[test]
    fn shotgun_fires_three_pellet_spread_and_rocket_explodes_aoe() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.hero.weapon = Some(CdWeaponKind::Shotgun);
        g.hero.weapon_uses = 4;
        g.hero.atk_cd = 0.0;
        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert_eq!(g.projs.iter().filter(|p| p.is_pellet).count(), 3, "Shotgun must fire 3-pellet spread");

        g.projs.clear();
        g.enemies.clear();
        g.enemies.push(make_enemy(CdEnemyKind::PunkThug, g.hero.x + 120.0, g.hero.y, 120.0, false, None, 0));
        g.enemies.push(make_enemy(CdEnemyKind::PunkThug, g.hero.x + 180.0, g.hero.y + 30.0, 120.0, false, None, 1));
        let hp1 = g.enemies[1].hp;
        g.hero.weapon = Some(CdWeaponKind::Rocket);
        g.hero.weapon_uses = 2;
        g.hero.atk_cd = 0.0;
        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        for _ in 0..20 {
            g.step(1.0 / 60.0, CdInput::default());
        }
        assert!(g.enemies[1].hp < hp1, "Rocket AoE explosion should splash nearby enemy");
    }

    #[test]
    fn knockdown_drops_weapon_with_remaining_ammo_and_full_hp_food_gives_bonus() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.hero.weapon = Some(CdWeaponKind::M16);
        g.hero.weapon_uses = 17;
        g.damage_hero(10.0, true, -1.0);
        assert!(g.hero.weapon.is_none(), "Knockdown must drop held weapon");
        let dropped = g.pickups.iter().find(|p| p.alive && matches!(p.kind, CdPickupKind::Weapon(CdWeaponKind::M16))).unwrap();
        assert_eq!(dropped.uses, 17, "Dropped weapon must preserve remaining ammo");

        g.hero.knocked_t = 0.0;
        g.hero.x = dropped.x;
        g.hero.y = dropped.y;
        g.hero.atk_cd = 0.0;
        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert_eq!(g.hero.weapon, Some(CdWeaponKind::M16));
        assert_eq!(g.hero.weapon_uses, 17);

        // Full-HP food grants bonus score
        g.hero.hp = g.hero.max_hp;
        g.pickups.push(CdPickup { x: g.hero.x, y: g.hero.y, kind: CdPickupKind::Food(CdFoodKind::RoastMeat), uses: 0, alive: true });
        let s0 = g.score;
        g.hero.atk_cd = 0.0;
        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert_eq!(g.score, s0 + 3000, "Eating RoastMeat at full HP should award +3000 bonus");
    }

    #[test]
    fn stage_3_parked_car_persists_and_hero_can_reenter() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(2);
        assert!(g.hero.in_car);
        let (cx, cy) = (g.hero.x, g.hero.y);
        g.step(1.0 / 60.0, CdInput { jump_pressed: true, ..Default::default() });
        assert!(!g.hero.in_car);
        assert_eq!(g.parked_car, Some((cx, cy, 4)));
        assert_eq!(g.context_atk_label(), "上车");

        g.hero.z = 0.0;
        g.hero.vz = 0.0;
        g.hero.x = cx + 30.0;
        g.hero.y = cy;
        g.step(1.0 / 60.0, CdInput { atk_pressed: true, ..Default::default() });
        assert!(g.hero.in_car);
        assert!(g.parked_car.is_none());
        assert_eq!(g.hero.car_hp, 4);
    }

    #[test]
    fn windup_counter_interrupt_awards_bonus_and_dead_enemy_blinks() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.enemies.clear();
        let mut e = make_enemy(CdEnemyKind::PunkThug, g.hero.x + 80.0, g.hero.y, 100.0, false, None, 0);
        e.ai_state = CdEnemyState::Windup;
        e.state_t = 0.3;
        g.enemies.push(e);
        let s0 = g.score;
        g.damage_enemy(0, 20.0, false, "");
        assert_eq!(g.enemies[0].hp, 75.0, "Counter interrupt should deal +25% damage");
        assert!(g.score >= s0 + 500);
        assert_eq!(g.enemies[0].ai_state, CdEnemyState::Approach);

        g.damage_enemy(0, 99.0, true, "");
        assert!(!g.enemies[0].alive);
        assert!(g.enemies[0].corpse_t > 0.3, "Defeated enemy should blink before vanishing");
    }

    #[test]
    fn grapple_bowling_throw_knocks_down_other_enemies() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.enemies.clear();
        g.enemies.push(make_enemy(CdEnemyKind::PunkThug, g.hero.x + 40.0, g.hero.y, 120.0, false, None, 0));
        g.enemies.push(make_enemy(CdEnemyKind::PunkThug, g.hero.x + 210.0, g.hero.y, 120.0, false, None, 1));
        g.hero.grappling = Some(0);
        g.hero.grapple_hits = 2;
        g.step(1.0 / 60.0, CdInput { move_x: 1.0, atk_pressed: true, ..Default::default() });
        assert!(g.enemies[0].thrown_bowling);
        let hp1 = g.enemies[1].hp;
        for _ in 0..35 {
            g.step(1.0 / 60.0, CdInput::default());
        }
        assert!(g.enemies[1].hp < hp1, "Thrown enemy should bowl over other enemies");
    }

    #[test]
    fn barrel_explosion_chains_to_nearby_barrel_and_awards_bonus() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.enemies.clear();
        g.crates.clear();
        g.crates.push(CdCrate {
            x: 560.0,
            y: g.hero.y,
            kind: CdCrateKind::BlueBarrel,
            hp: 30.0,
            drop: CdPickupKind::Food(CdFoodKind::RoastMeat),
            alive: true,
        });
        g.enemies.push(make_enemy(CdEnemyKind::PunkThug, 640.0, g.hero.y, 120.0, false, None, 0));
        let mut p = make_proj(true, 470.0, g.hero.y, 38.0, 420.0, 50.0, 0.01);
        p.is_rocket = true;
        p.life = 0.01;
        g.projs.push(p);
        let s0 = g.score;
        g.step(1.0 / 60.0, CdInput::default());
        assert!(!g.crates[0].alive, "Nearby blue barrel should chain-detonate");
        assert!(g.score >= s0 + 800, "Chain detonation should award +800 bonus");
        assert!(g.enemies[0].hp < 120.0, "Chain explosion should damage enemy near barrel");
    }

    #[test]
    fn stage_clear_tracks_max_combo_no_death_bonus_and_s_rank() {
        let mut g = CadillacsGame::new(CdSave::default());
        g.start_stage(0);
        g.enemies.clear();
        let mut boss = make_enemy(CdEnemyKind::PunkThug, g.hero.x + 80.0, g.hero.y, 40.0, true, Some(CdBossKind::Vice), 0);
        boss.z = 40.0;
        g.enemies.push(boss);
        g.combo_hits = 7;
        g.max_combo = 7;
        g.damage_enemy(0, 50.0, true, "");
        assert_eq!(g.max_combo, 8);
        assert_eq!(g.no_death_bonus, 3000);
        assert_eq!(g.stage_rank(), "S");
        assert!(g.sfx_queue.contains(&CdSfx::Slam));
    }

    #[test]
    fn hero_perks_and_melee_deflect_enemy_knife_work() {
        // Hannah gun bonus rounds
        let mut save = CdSave::default();
        save.selected_hero = 2; // Hannah
        let mut g = CadillacsGame::new(save);
        g.start_stage(0);
        g.pickups.push(CdPickup { x: g.hero.x, y: g.hero.y, kind: CdPickupKind::Weapon(CdWeaponKind::Shotgun), uses: 6, alive: true });
        assert!(g.try_pickup_item());
        assert_eq!(g.hero.weapon_uses, 8, "Hannah should gain +25% bonus ammo on shotgun pickup");

        // Melee deflect knocks out enemy knife
        let mut knife = make_proj(false, g.hero.x + 60.0, g.hero.y, 44.0, -320.0, 14.0, 2.0);
        knife.life = 1.5;
        g.projs.push(knife);
        let s0 = g.score;
        g.perform_melee_attack(98.0, 18.0, false, "", 0.14);
        assert!(g.projs[0].life < 0.0, "Melee strike should knock out incoming enemy knife");
        assert!(g.score >= s0 + 300);

        // Jack extra Cadillac HP on stage 3
        let mut save_j = CdSave::default();
        save_j.selected_hero = 1; // Jack
        let mut gj = CadillacsGame::new(save_j);
        gj.start_stage(2);
        assert_eq!(gj.hero.car_hp, 5, "Jack should start stage 3 Cadillac with 5 HP");
    }
}
