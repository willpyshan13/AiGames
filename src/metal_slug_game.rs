//! 《合金弹头 · 铁血街机重制》核心动作射击、SV-001 战车、人质营救、手雷与破坏模拟。

use serde::{Deserialize, Serialize};

use crate::metal_slug_levels::{
    mission_def, MsBossKind, MsEnemyKind, MsMissionDef, MsPickupKind, MsPropKind, MsWeapon,
    MS_DESIGN_W, MS_GROUND_Y, TOTAL_MISSIONS,
};

const GRAVITY: f32 = 1620.0;
const HERO_SPEED: f32 = 310.0;
const TANK_SPEED: f32 = 270.0;
const HERO_JUMP_VEL: f32 = -760.0;
const TANK_JUMP_VEL: f32 = -620.0;
const HERO_HALF_W: f32 = 22.0;
const TANK_HALF_W: f32 = 54.0;
const MAX_BOMBS: u32 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsScreen {
    Title,
    Playing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsOutcome {
    Playing,
    MissionClear,
    CampaignVictory,
    GameOver,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MsSave {
    pub selected_mission: usize,
    pub cleared: [bool; TOTAL_MISSIONS],
    pub high_score: u64,
    pub ten_lives: bool,
    pub auto_fire: bool,
}

impl Default for MsSave {
    fn default() -> Self {
        Self {
            selected_mission: 0,
            cleared: [false; TOTAL_MISSIONS],
            high_score: 0,
            ten_lives: true,
            auto_fire: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MsInput {
    pub move_x: f32,
    pub move_y: f32,
    pub fire: bool,
    pub jump_pressed: bool,
    pub jump_held: bool,
    pub bomb_pressed: bool,
    pub eject_pressed: bool,
}

#[derive(Clone, Debug)]
pub struct MsHero {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub aim_x: f32,
    pub aim_y: f32,
    pub grounded: bool,
    pub on_one_way: bool,
    pub coyote_t: f32,
    pub jump_buf_t: f32,
    pub drop_through_t: f32,
    pub crouching: bool,
    pub in_slug: bool,
    pub weapon: MsWeapon,
    pub ammo: u32,
    pub bombs: u32,
    pub fire_cd: f32,
    pub bomb_cd: f32,
    pub knife_t: f32,
    pub muzzle_t: f32,
    pub invuln_t: f32,
    pub hit_flash: f32,
    pub lives: u32,
    pub run_phase: f32,
}

#[derive(Clone, Debug)]
pub struct MsSlugTank {
    pub exists: bool,
    pub alive: bool,
    pub boarded: bool,
    pub active_kamikaze: bool,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub grounded: bool,
    pub armor: u8,
    pub max_armor: u8,
    pub cannon_recoil: f32,
    pub vulcan_angle: f32,
    pub hit_flash: f32,
    pub tread_phase: f32,
}

#[derive(Clone, Debug)]
pub struct MsPropEnt {
    pub x: f32,
    pub y: f32,
    pub kind: MsPropKind,
    pub hp: f32,
    pub max_hp: f32,
    pub drop: Option<MsPickupKind>,
    pub hit_flash: f32,
    pub alive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsPowState {
    Tied,
    FreedSalute,
    RunningAway,
    Gone,
}

#[derive(Clone, Debug)]
pub struct MsPowEnt {
    pub x: f32,
    pub y: f32,
    pub drop: MsPickupKind,
    pub state: MsPowState,
    pub timer: f32,
    pub phase: f32,
}

#[derive(Clone, Debug)]
pub struct MsPickupEnt {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub kind: MsPickupKind,
    pub age: f32,
    pub alive: bool,
}

#[derive(Clone, Debug)]
pub struct MsEnemyEnt {
    pub x: f32,
    pub y: f32,
    pub base_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub kind: MsEnemyKind,
    pub hp: f32,
    pub max_hp: f32,
    pub facing: f32,
    pub fire_cd: f32,
    pub panic_t: f32,
    pub hit_flash: f32,
    pub phase: f32,
    pub alive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsSfx {
    Handgun,
    HeavyMg,
    Shotgun,
    Rocket,
    Flame,
    Knife,
    Explosion,
    TankCannon,
    PickupPow,
    BossWarn,
}

#[derive(Clone, Debug)]
pub struct MsBossEnt {
    pub kind: MsBossKind,
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub fire_cd: f32,
    pub windup_t: f32,
    pub phase2: bool,
    pub salvo_idx: u8,
    pub phase: f32,
    pub hit_flash: f32,
    pub muzzle_t: f32,
    pub dying_t: f32,
    pub dead: bool,
    pub death_bursts: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MsBulletOwner {
    Player,
    Enemy,
}

#[derive(Clone, Debug)]
pub struct MsBullet {
    pub owner: MsBulletOwner,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub weapon: MsWeapon,
    pub is_tank_cannon: bool,
    pub radius: f32,
    pub damage: f32,
    pub life: f32,
    pub pierce: u8,
}

#[derive(Clone, Debug)]
pub struct MsGrenade {
    pub from_player: bool,
    pub is_cannon_shell: bool,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub bounces: u8,
    pub life: f32,
    pub damage: f32,
    pub radius: f32,
}

#[derive(Clone, Debug)]
pub struct MsExplosionFx {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub age: f32,
    pub max_age: f32,
    pub kind: u8, // 0=fireball, 1=plasma/spark, 2=big mushroom
}

#[derive(Clone, Debug)]
pub struct MsDebrisFx {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub age: f32,
    pub max_age: f32,
    pub color: [u8; 3],
    pub w: f32,
}

#[derive(Clone, Debug)]
pub struct MsShellFx {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub max_age: f32,
}

#[derive(Clone, Debug)]
pub struct MsPopupFx {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub text: String,
    pub color: [u8; 3],
    pub age: f32,
    pub max_age: f32,
    pub big: bool,
}

#[derive(Clone, Debug)]
pub struct MetalSlugGame {
    pub save: MsSave,
    pub screen: MsScreen,
    pub outcome: MsOutcome,
    pub mission_idx: usize,
    pub def: MsMissionDef,
    pub paused: bool,
    pub qa_freeze: bool,
    pub dirty_save: bool,
    pub time: f32,
    pub cam_x: f32,
    pub max_cam_x: f32,
    pub screen_shake: f32,
    pub hitstop_t: f32,
    pub score: u64,
    pub pows_rescued: u32,
    pub pow_chain: u32,
    pub pow_clear_bonus: u64,
    pub slug_clear_bonus: u64,
    pub no_death_bonus: u64,
    pub deaths_in_mission: u32,
    pub low_ammo_warned: bool,
    pub kill_streak: u32,
    pub kill_streak_t: f32,
    pub hero: MsHero,
    pub slug: MsSlugTank,
    pub props: Vec<MsPropEnt>,
    pub pows: Vec<MsPowEnt>,
    pub pickups: Vec<MsPickupEnt>,
    pub enemies: Vec<MsEnemyEnt>,
    pub boss: MsBossEnt,
    pub bullets: Vec<MsBullet>,
    pub grenades: Vec<MsGrenade>,
    pub explosions: Vec<MsExplosionFx>,
    pub debris: Vec<MsDebrisFx>,
    pub shells: Vec<MsShellFx>,
    pub popups: Vec<MsPopupFx>,
    pub sfx_queue: Vec<MsSfx>,
    rng_state: u32,
}

impl MetalSlugGame {
    pub fn new(save: MsSave) -> Self {
        let idx = save.selected_mission.min(TOTAL_MISSIONS - 1);
        let def = mission_def(idx);
        let lives = if save.ten_lives { 10 } else { 3 };
        let hero = Self::make_hero(&def, lives);
        let slug = Self::make_slug(&def);
        let boss = Self::make_boss(&def);
        let mut g = Self {
            save,
            screen: MsScreen::Title,
            outcome: MsOutcome::Playing,
            mission_idx: idx,
            def,
            paused: false,
            qa_freeze: false,
            dirty_save: false,
            time: 0.0,
            cam_x: 0.0,
            max_cam_x: 0.0,
            screen_shake: 0.0,
            hitstop_t: 0.0,
            score: 0,
            pows_rescued: 0,
            pow_chain: 0,
            pow_clear_bonus: 0,
            slug_clear_bonus: 0,
            no_death_bonus: 0,
            deaths_in_mission: 0,
            low_ammo_warned: false,
            kill_streak: 0,
            kill_streak_t: 0.0,
            hero,
            slug,
            props: Vec::new(),
            pows: Vec::new(),
            pickups: Vec::new(),
            enemies: Vec::new(),
            boss,
            bullets: Vec::new(),
            grenades: Vec::new(),
            explosions: Vec::new(),
            debris: Vec::new(),
            shells: Vec::new(),
            popups: Vec::new(),
            sfx_queue: Vec::new(),
            rng_state: 0x51A9_2D13,
        };
        g.rebuild_entities();
        g
    }

    fn rand_f32(&mut self) -> f32 {
        self.rng_state = self.rng_state.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.rng_state >> 8) as f32 / (1u32 << 24) as f32
    }

    fn make_hero(def: &MsMissionDef, lives: u32) -> MsHero {
        MsHero {
            x: def.spawn_x,
            y: MS_GROUND_Y,
            vx: 0.0,
            vy: 0.0,
            facing: 1.0,
            aim_x: 1.0,
            aim_y: 0.0,
            grounded: true,
            on_one_way: false,
            coyote_t: 0.12,
            jump_buf_t: 0.0,
            drop_through_t: 0.0,
            crouching: false,
            in_slug: false,
            weapon: MsWeapon::Handgun,
            ammo: 0,
            bombs: 10,
            fire_cd: 0.0,
            bomb_cd: 0.0,
            knife_t: 0.0,
            muzzle_t: 0.0,
            invuln_t: 0.0,
            hit_flash: 0.0,
            lives,
            run_phase: 0.0,
        }
    }

    fn make_slug(def: &MsMissionDef) -> MsSlugTank {
        MsSlugTank {
            exists: true,
            alive: true,
            boarded: false,
            active_kamikaze: false,
            x: def.sv001_spawn_x,
            y: MS_GROUND_Y,
            vx: 0.0,
            vy: 0.0,
            facing: 1.0,
            grounded: true,
            armor: 3,
            max_armor: 3,
            cannon_recoil: 0.0,
            vulcan_angle: 0.0,
            hit_flash: 0.0,
            tread_phase: 0.0,
        }
    }

    fn emit_sfx(&mut self, sfx: MsSfx) {
        if self.sfx_queue.len() < 12 {
            self.sfx_queue.push(sfx);
        }
    }

    fn make_boss(def: &MsMissionDef) -> MsBossEnt {
        MsBossEnt {
            kind: def.boss_kind,
            active: false,
            x: def.boss_x,
            y: def.boss_y,
            hp: def.boss_hp,
            max_hp: def.boss_hp,
            fire_cd: 1.2,
            windup_t: 0.0,
            phase2: false,
            salvo_idx: 0,
            phase: 0.0,
            hit_flash: 0.0,
            muzzle_t: 0.0,
            dying_t: 0.0,
            dead: false,
            death_bursts: 0,
        }
    }

    fn rebuild_entities(&mut self) {
        self.props = self
            .def
            .props
            .iter()
            .map(|p| MsPropEnt {
                x: p.x,
                y: p.y,
                kind: p.kind,
                hp: p.hp,
                max_hp: p.hp,
                drop: p.drop,
                hit_flash: 0.0,
                alive: true,
            })
            .collect();
        self.pows = self
            .def
            .pows
            .iter()
            .map(|p| MsPowEnt {
                x: p.x,
                y: p.y,
                drop: p.drop,
                state: MsPowState::Tied,
                timer: 0.0,
                phase: 0.0,
            })
            .collect();
        self.enemies = self
            .def
            .enemies
            .iter()
            .enumerate()
            .map(|(i, e)| MsEnemyEnt {
                x: e.x,
                y: e.y,
                base_y: e.y,
                vx: 0.0,
                vy: 0.0,
                kind: e.kind,
                hp: e.hp,
                max_hp: e.hp,
                facing: -1.0,
                fire_cd: 0.8 + (i as f32 * 0.27) % 1.1,
                panic_t: 0.0,
                hit_flash: 0.0,
                phase: i as f32 * 0.9,
                alive: true,
            })
            .collect();
        self.pickups.clear();
        self.bullets.clear();
        self.grenades.clear();
        self.explosions.clear();
        self.debris.clear();
        self.shells.clear();
        self.popups.clear();
    }

    pub fn select_mission(&mut self, idx: usize) {
        let i = idx.min(TOTAL_MISSIONS - 1);
        self.save.selected_mission = i;
        self.mission_idx = i;
        self.dirty_save = true;
    }

    pub fn set_ten_lives(&mut self, enabled: bool) {
        self.save.ten_lives = enabled;
        self.dirty_save = true;
    }

    pub fn toggle_auto_fire(&mut self) {
        self.save.auto_fire = !self.save.auto_fire;
        self.dirty_save = true;
    }

    pub fn mission_rank(&self) -> &'static str {
        if self.deaths_in_mission == 0 && (self.pows_rescued >= 2 || self.slug_clear_bonus > 0) {
            "S"
        } else if self.deaths_in_mission <= 1 {
            "A"
        } else {
            "B"
        }
    }

    pub fn start_mission(&mut self, idx: usize) {
        let i = idx.min(TOTAL_MISSIONS - 1);
        self.save.selected_mission = i;
        self.mission_idx = i;
        self.def = mission_def(i);
        let lives = if self.save.ten_lives { 10 } else { 3 };
        self.hero = Self::make_hero(&self.def, lives);
        self.slug = Self::make_slug(&self.def);
        self.boss = Self::make_boss(&self.def);
        self.score = 0;
        self.pows_rescued = 0;
        self.pow_chain = 0;
        self.pow_clear_bonus = 0;
        self.slug_clear_bonus = 0;
        self.no_death_bonus = 0;
        self.deaths_in_mission = 0;
        self.low_ammo_warned = false;
        self.kill_streak = 0;
        self.kill_streak_t = 0.0;
        self.time = 0.0;
        self.cam_x = 0.0;
        self.max_cam_x = 0.0;
        self.screen_shake = 0.0;
        self.hitstop_t = 0.0;
        self.paused = false;
        self.qa_freeze = false;
        self.outcome = MsOutcome::Playing;
        self.screen = MsScreen::Playing;
        self.sfx_queue.clear();
        self.rebuild_entities();
        self.dirty_save = true;
    }

    pub fn next_mission(&mut self) {
        let next = (self.mission_idx + 1).min(TOTAL_MISSIONS - 1);
        self.start_mission(next);
    }

    pub fn back_to_title(&mut self) {
        self.screen = MsScreen::Title;
        self.paused = false;
        self.qa_freeze = false;
        self.outcome = MsOutcome::Playing;
    }

    pub fn toggle_pause(&mut self) {
        if self.screen == MsScreen::Playing && self.outcome == MsOutcome::Playing {
            self.paused = !self.paused;
        }
    }

    pub fn stage_progress(&self) -> f32 {
        let goal = (self.def.boss_x - 360.0).max(1.0);
        (self.hero.x / goal).clamp(0.0, 1.0)
    }

    pub fn is_boss_zone(&self) -> bool {
        self.boss.active
            || self.boss.dead
            || self.cam_x >= (self.def.world_w - MS_DESIGN_W - 220.0).max(0.0)
    }

    pub fn can_board_slug(&self) -> bool {
        !self.hero.in_slug
            && self.slug.exists
            && self.slug.alive
            && !self.slug.active_kamikaze
            && (self.hero.x - self.slug.x).abs() < 105.0
            && (self.hero.y - self.slug.y).abs() < 96.0
    }

    pub fn step(&mut self, dt_raw: f32, input: MsInput) {
        if self.screen != MsScreen::Playing || self.paused || self.qa_freeze {
            return;
        }
        if self.outcome != MsOutcome::Playing {
            return;
        }
        let dt = dt_raw.clamp(0.0, 0.05);
        self.time += dt;

        if self.screen_shake > 0.0 {
            self.screen_shake = (self.screen_shake - dt * 30.0).max(0.0);
        }
        if self.kill_streak_t > 0.0 {
            self.kill_streak_t = (self.kill_streak_t - dt).max(0.0);
            if self.kill_streak_t <= 0.0 {
                self.kill_streak = 0;
            }
        }
        if self.hitstop_t > 0.0 {
            self.hitstop_t = (self.hitstop_t - dt).max(0.0);
            self.update_fx(dt * 0.45);
            return;
        }
        if self.boss.dying_t > 0.0 {
            self.update_boss_death(dt);
            self.update_fx(dt);
            return;
        }

        self.update_hero(dt, input);
        self.update_slug(dt);
        self.update_props(dt);
        self.update_pows(dt);
        self.update_pickups(dt);
        self.update_enemies(dt);
        self.update_boss(dt);
        self.update_bullets(dt);
        self.update_grenades(dt);
        self.update_camera(dt);
        self.update_fx(dt);
    }

    fn update_hero(&mut self, dt: f32, input: MsInput) {
        let can_board = self.can_board_slug();
        let h = &mut self.hero;
        if h.invuln_t > 0.0 {
            h.invuln_t = (h.invuln_t - dt).max(0.0);
        }
        if h.fire_cd > 0.0 {
            h.fire_cd = (h.fire_cd - dt).max(0.0);
        }
        if h.bomb_cd > 0.0 {
            h.bomb_cd = (h.bomb_cd - dt).max(0.0);
        }
        if h.knife_t > 0.0 {
            h.knife_t = (h.knife_t - dt).max(0.0);
        }
        if h.muzzle_t > 0.0 {
            h.muzzle_t = (h.muzzle_t - dt).max(0.0);
        }
        if h.hit_flash > 0.0 {
            h.hit_flash = (h.hit_flash - dt * 6.0).max(0.0);
        }
        if h.jump_buf_t > 0.0 {
            h.jump_buf_t = (h.jump_buf_t - dt).max(0.0);
        }
        if h.drop_through_t > 0.0 {
            h.drop_through_t = (h.drop_through_t - dt).max(0.0);
        }

        let mx = input.move_x.clamp(-1.0, 1.0);
        let my = input.move_y.clamp(-1.0, 1.0);
        if mx.abs() > 0.14 {
            h.facing = if mx > 0.0 { 1.0 } else { -1.0 };
        }
        h.crouching = h.grounded && my > 0.55 && mx.abs() < 0.35;

        // 8-way aiming
        let mut ax = if mx.abs() > 0.15 || my.abs() > 0.15 { mx } else { h.facing };
        let mut ay = if mx.abs() > 0.15 || my.abs() > 0.15 { my } else { 0.0 };
        if h.grounded && ay > 0.45 && ax.abs() < 0.25 {
            ax = h.facing;
            ay = 0.0;
        }
        let mag = (ax * ax + ay * ay).sqrt().max(0.001);
        let ang = (ay / mag).atan2(ax / mag);
        let snapped = (ang / std::f32::consts::FRAC_PI_4).round() * std::f32::consts::FRAC_PI_4;
        h.aim_x = snapped.cos();
        h.aim_y = snapped.sin();

        // Boarding SV-001 mini-tank!
        if can_board && input.jump_pressed && my < 0.4 {
            h.in_slug = true;
            h.invuln_t = 1.5;
            h.bombs = h.bombs.max(10);
            h.x = self.slug.x;
            h.y = self.slug.y;
            self.slug.boarded = true;
            self.slug.facing = h.facing;
            self.spawn_popup(self.slug.x, self.slug.y - 108.0, "登车 SV-001!".to_string(), [255, 224, 96], true);
            return;
        }

        // Eject & Slug Attack (kamikaze tank bomb)!
        if h.in_slug && (input.eject_pressed || (input.jump_pressed && my > 0.55 && h.grounded)) {
            let dir = h.facing;
            h.in_slug = false;
            h.invuln_t = 1.6;
            h.vy = -560.0;
            h.vx = -dir * 90.0;
            h.grounded = false;
            self.slug.boarded = false;
            self.slug.active_kamikaze = true;
            self.slug.facing = dir;
            self.slug.vx = dir * 560.0;
            self.slug.vy = -120.0;
            self.spawn_popup(self.slug.x, self.slug.y - 100.0, "弹射突击!".to_string(), [255, 168, 72], true);
            return;
        }

        let speed = if h.in_slug {
            TANK_SPEED
        } else if h.crouching {
            HERO_SPEED * 0.45
        } else {
            HERO_SPEED
        };
        h.vx = if mx.abs() > 0.12 { mx * speed } else { 0.0 };
        if h.vx.abs() > 20.0 && h.grounded {
            h.run_phase += dt * 14.0;
            if h.in_slug {
                self.slug.tread_phase += dt * 16.0;
            }
        }

        let want_drop = !h.in_slug && input.jump_pressed && my > 0.55 && mx.abs() < 0.45 && h.on_one_way;
        if input.jump_pressed && !want_drop {
            h.jump_buf_t = 0.14;
        }
        if want_drop && h.grounded && h.on_one_way {
            h.drop_through_t = 0.26;
            h.jump_buf_t = 0.0;
            h.grounded = false;
            h.on_one_way = false;
            h.y += 6.0;
            h.vy = 130.0;
        } else if h.jump_buf_t > 0.0 && (h.grounded || h.coyote_t > 0.0) {
            h.vy = if h.in_slug { TANK_JUMP_VEL } else { HERO_JUMP_VEL };
            if mx.abs() > 0.12 {
                h.vx = mx * speed;
            }
            h.grounded = false;
            h.on_one_way = false;
            h.coyote_t = 0.0;
            h.jump_buf_t = 0.0;
            h.crouching = false;
        }
        if h.grounded {
            h.coyote_t = 0.12;
        } else {
            h.coyote_t = (h.coyote_t - dt).max(0.0);
        }

        h.vy = (h.vy + GRAVITY * dt).min(980.0);
        let prev_y = h.y;
        h.x += h.vx * dt;
        h.y += h.vy * dt;

        let hw = if h.in_slug { TANK_HALF_W } else { HERO_HALF_W };
        let min_x = (self.cam_x + hw + 12.0).max(hw + 12.0);
        let max_x = if self.boss.active {
            (self.def.boss_x - 190.0).min(self.cam_x + MS_DESIGN_W - 160.0)
        } else {
            (self.cam_x + MS_DESIGN_W - hw - 12.0).min(self.def.world_w - hw - 12.0)
        };
        h.x = h.x.clamp(min_x, max_x.max(min_x));

        let mut landed = false;
        let mut landed_one_way = false;
        for p in &self.def.platforms {
            if p.one_way && h.drop_through_t > 0.0 {
                continue;
            }
            if h.x + hw > p.x && h.x - hw < p.x + p.w {
                if h.vy >= 0.0 && prev_y <= p.y + 18.0 && h.y >= p.y {
                    h.y = p.y;
                    h.vy = 0.0;
                    landed = true;
                    landed_one_way = p.one_way;
                    break;
                }
            }
        }
        h.grounded = landed;
        h.on_one_way = landed_one_way;
        if h.in_slug {
            self.slug.x = h.x;
            self.slug.y = h.y;
            self.slug.vx = h.vx;
            self.slug.vy = h.vy;
            self.slug.grounded = h.grounded;
            self.slug.facing = h.facing;
            self.slug.vulcan_angle = h.aim_y.atan2(h.aim_x);
        }

        // Fire / Auto-Knife
        if (input.fire || self.save.auto_fire) && h.fire_cd <= 0.0 {
            if !h.in_slug && self.try_auto_knife() {
                // Knife slash executed!
            } else {
                self.fire_player_weapon();
            }
        }

        // Grenade / SV-001 Main Cannon
        if input.bomb_pressed && self.hero.bomb_cd <= 0.0 && self.hero.bombs > 0 {
            self.throw_bomb_or_cannon();
        }
    }

    fn try_auto_knife(&mut self) -> bool {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let f = self.hero.facing;

        // 1. Cut tied POW ropes first for bonus score!
        let mut freed_pow = None;
        for (i, pow) in self.pows.iter().enumerate() {
            if pow.state == MsPowState::Tied {
                let dx = (pow.x - hx) * f;
                if dx > -16.0 && dx < 84.0 && (pow.y - hy).abs() < 70.0 {
                    freed_pow = Some(i);
                    break;
                }
            }
        }
        if let Some(i) = freed_pow {
            self.hero.knife_t = 0.20;
            self.hero.fire_cd = 0.20;
            self.emit_sfx(MsSfx::Knife);
            self.free_pow(i, true);
            return true;
        }

        // 2. Melee knife infantry (instakills ShieldTrooper too!)
        let mut target_enemy = None;
        for (i, e) in self.enemies.iter().enumerate() {
            if !e.alive || matches!(e.kind, MsEnemyKind::RebelTank | MsEnemyKind::Chopper) {
                continue;
            }
            let dx = (e.x - hx) * f;
            if dx > -12.0 && dx < 84.0 && (e.y - hy).abs() < 72.0 {
                target_enemy = Some(i);
                break;
            }
        }
        if let Some(i) = target_enemy {
            self.hero.knife_t = 0.20;
            self.hero.fire_cd = 0.22;
            let ex = self.enemies[i].x;
            let ey = self.enemies[i].y - 36.0;
            self.enemies[i].alive = false;
            self.add_score(500);
            self.record_enemy_kill(ex, ey);
            self.hitstop_t = self.hitstop_t.max(0.032);
            self.screen_shake = self.screen_shake.max(4.5);
            self.emit_sfx(MsSfx::Knife);
            self.spawn_explosion(ex, ey, 34.0, 1);
            self.spawn_popup(ex, ey - 28.0, "军刀斩! +500".to_string(), [255, 240, 128], true);
            return true;
        }
        false
    }

    pub fn fire_player_weapon(&mut self) {
        if self.hero.in_slug {
            // SV-001 rapid twin Vulcan!
            self.hero.fire_cd = 0.085;
            self.hero.muzzle_t = 0.07;
            let ang = self.hero.aim_y.atan2(self.hero.aim_x);
            let mx = self.slug.x + ang.cos() * 44.0;
            let my = self.slug.y - 54.0 + ang.sin() * 44.0;
            self.bullets.push(MsBullet {
                owner: MsBulletOwner::Player,
                x: mx,
                y: my,
                vx: ang.cos() * 940.0,
                vy: ang.sin() * 940.0,
                weapon: MsWeapon::HeavyMachineGun,
                is_tank_cannon: true,
                radius: 9.0,
                damage: 24.0,
                life: 1.2,
                pierce: 1,
            });
            let sh_vx = -self.hero.facing * (70.0 + self.rand_f32() * 40.0);
            self.shells.push(MsShellFx {
                x: self.slug.x - self.hero.facing * 10.0,
                y: self.slug.y - 68.0,
                vx: sh_vx,
                vy: -175.0,
                age: 0.0,
                max_age: 0.55,
            });
            self.screen_shake = self.screen_shake.max(1.8);
            self.emit_sfx(MsSfx::HeavyMg);
            return;
        }

        let w = self.hero.weapon;
        if w != MsWeapon::Handgun {
            if self.hero.ammo == 0 {
                self.hero.weapon = MsWeapon::Handgun;
            } else {
                self.hero.ammo -= 1;
                if self.hero.ammo == 0 {
                    self.hero.weapon = MsWeapon::Handgun;
                } else if self.hero.ammo <= 12 && !self.low_ammo_warned {
                    self.low_ammo_warned = true;
                    let (hx, hy) = (self.hero.x, self.hero.y - 84.0);
                    self.spawn_popup(hx, hy, "弹药告急!".to_string(), [255, 168, 72], true);
                }
            }
        }
        self.hero.fire_cd = w.base_interval();
        self.hero.muzzle_t = 0.08;
        let ang = self.hero.aim_y.atan2(self.hero.aim_x);
        let speed = w.bullet_speed();
        let dmg = w.damage();
        let body_y = if self.hero.crouching { self.hero.y - 30.0 } else { self.hero.y - 50.0 };
        let mx = self.hero.x + ang.cos() * 38.0;
        let my = body_y + ang.sin() * 38.0;

        let sh_vx = -self.hero.facing * (55.0 + self.rand_f32() * 35.0);
        self.shells.push(MsShellFx {
            x: self.hero.x - self.hero.facing * 6.0,
            y: body_y - 6.0,
            vx: sh_vx,
            vy: -145.0,
            age: 0.0,
            max_age: 0.48,
        });

        match w {
            MsWeapon::Shotgun => {
                // Wide devastating blast cone!
                for off in [-0.18_f32, 0.0, 0.18] {
                    let a = ang + off;
                    self.bullets.push(MsBullet {
                        owner: MsBulletOwner::Player,
                        x: mx,
                        y: my,
                        vx: a.cos() * speed,
                        vy: a.sin() * speed,
                        weapon: w,
                        is_tank_cannon: false,
                        radius: 26.0,
                        damage: dmg * 0.6,
                        life: 0.34,
                        pierce: 4,
                    });
                }
                self.screen_shake = self.screen_shake.max(6.0);
                self.hitstop_t = self.hitstop_t.max(0.022);
                self.emit_sfx(MsSfx::Shotgun);
            }
            MsWeapon::FlameShot => {
                self.bullets.push(MsBullet {
                    owner: MsBulletOwner::Player,
                    x: mx,
                    y: my,
                    vx: ang.cos() * speed,
                    vy: ang.sin() * speed,
                    weapon: w,
                    is_tank_cannon: false,
                    radius: 28.0,
                    damage: dmg,
                    life: 0.56,
                    pierce: 5,
                });
                self.emit_sfx(MsSfx::Flame);
            }
            MsWeapon::RocketLauncher => {
                self.bullets.push(MsBullet {
                    owner: MsBulletOwner::Player,
                    x: mx,
                    y: my,
                    vx: ang.cos() * speed,
                    vy: ang.sin() * speed,
                    weapon: w,
                    is_tank_cannon: false,
                    radius: 16.0,
                    damage: dmg,
                    life: 1.8,
                    pierce: 1,
                });
                self.screen_shake = self.screen_shake.max(4.5);
                self.emit_sfx(MsSfx::Rocket);
            }
            _ => {
                self.bullets.push(MsBullet {
                    owner: MsBulletOwner::Player,
                    x: mx,
                    y: my,
                    vx: ang.cos() * speed,
                    vy: ang.sin() * speed,
                    weapon: w,
                    is_tank_cannon: false,
                    radius: if w == MsWeapon::HeavyMachineGun { 10.0 } else { 8.0 },
                    damage: dmg,
                    life: 1.35,
                    pierce: 1,
                });
                if w == MsWeapon::HeavyMachineGun {
                    self.screen_shake = self.screen_shake.max(1.6);
                    self.emit_sfx(MsSfx::HeavyMg);
                } else {
                    self.emit_sfx(MsSfx::Handgun);
                }
            }
        }
    }

    pub fn throw_bomb_or_cannon(&mut self) {
        if self.hero.bombs == 0 {
            return;
        }
        self.hero.bombs -= 1;
        if self.hero.in_slug {
            self.hero.bomb_cd = 0.42;
            self.slug.cannon_recoil = 14.0;
            self.screen_shake = self.screen_shake.max(8.5);
            self.emit_sfx(MsSfx::TankCannon);
            self.grenades.push(MsGrenade {
                from_player: true,
                is_cannon_shell: true,
                x: self.slug.x + self.hero.facing * 56.0,
                y: self.slug.y - 54.0,
                vx: self.hero.facing * 760.0,
                vy: -135.0,
                bounces: 0,
                life: 2.0,
                damage: 210.0,
                radius: 120.0,
            });
        } else {
            self.hero.bomb_cd = 0.36;
            self.emit_sfx(MsSfx::Knife);
            self.grenades.push(MsGrenade {
                from_player: true,
                is_cannon_shell: false,
                x: self.hero.x + self.hero.facing * 20.0,
                y: self.hero.y - 52.0,
                vx: self.hero.facing * 430.0,
                vy: -420.0,
                bounces: 1,
                life: 1.9,
                damage: 140.0,
                radius: 105.0,
            });
        }
    }

    fn update_slug(&mut self, dt: f32) {
        if !self.slug.exists || !self.slug.alive {
            return;
        }
        if self.slug.cannon_recoil > 0.0 {
            self.slug.cannon_recoil = (self.slug.cannon_recoil - dt * 36.0).max(0.0);
        }
        if self.slug.hit_flash > 0.0 {
            self.slug.hit_flash = (self.slug.hit_flash - dt * 5.0).max(0.0);
        }
        if self.slug.active_kamikaze {
            self.slug.vy = (self.slug.vy + GRAVITY * dt).min(980.0);
            self.slug.x += self.slug.vx * dt;
            self.slug.y += self.slug.vy * dt;
            self.slug.tread_phase += dt * 34.0;
            if self.slug.y >= MS_GROUND_Y {
                self.slug.y = MS_GROUND_Y;
                self.slug.vy = 0.0;
            }
            let hit_enemy = self.enemies.iter().any(|e| e.alive && (e.x - self.slug.x).abs() < 64.0 && (e.y - self.slug.y).abs() < 78.0);
            let hit_prop = self.props.iter().any(|p| p.alive && (p.x - self.slug.x).abs() < 64.0);
            let hit_boss = self.boss.active && !self.boss.dead && (self.boss.x - self.slug.x).abs() < 155.0;
            let off_cam = self.slug.x > self.cam_x + MS_DESIGN_W + 40.0 || self.slug.x < self.cam_x - 40.0;
            if hit_enemy || hit_prop || hit_boss || off_cam {
                let bx = self.slug.x;
                let by = self.slug.y - 36.0;
                self.slug.alive = false;
                self.slug.exists = false;
                self.slug.active_kamikaze = false;
                self.detonate_aoe(bx, by, 185.0, 380.0, true, "战车自爆!");
                self.spawn_explosion(bx, by, 128.0, 2);
                self.screen_shake = 16.0;
            }
        } else if self.hero.in_slug && (self.hero.vx.abs() > 45.0 || self.hero.vy > 80.0) {
            // SV-001 tread-crush infantry!
            let (sx, sy) = (self.slug.x, self.slug.y);
            let mut crushed: Vec<(f32, f32)> = Vec::new();
            for e in &mut self.enemies {
                if !e.alive
                    || !matches!(
                        e.kind,
                        MsEnemyKind::RebelRifle | MsEnemyKind::RebelGrenadier | MsEnemyKind::ShieldTrooper
                    )
                {
                    continue;
                }
                if (e.x - sx).abs() < 56.0 && (e.y - sy).abs() < 46.0 {
                    e.alive = false;
                    crushed.push((e.x, e.y - 26.0));
                }
            }
            for (ex, ey) in crushed {
                self.add_score(400);
                self.record_enemy_kill(ex, ey);
                self.spawn_explosion(ex, ey, 38.0, 1);
                self.spawn_popup(ex, ey - 28.0, "战车碾压! +400".to_string(), [255, 224, 92], true);
                self.screen_shake = self.screen_shake.max(4.5);
                self.emit_sfx(MsSfx::Explosion);
            }
        }
    }

    fn update_props(&mut self, dt: f32) {
        for p in &mut self.props {
            if p.hit_flash > 0.0 {
                p.hit_flash = (p.hit_flash - dt * 6.0).max(0.0);
            }
        }
    }

    fn damage_prop(&mut self, idx: usize, dmg: f32) {
        if !self.props[idx].alive {
            return;
        }
        self.props[idx].hp -= dmg;
        self.props[idx].hit_flash = 1.0;
        if self.props[idx].hp <= 0.0 {
            let px = self.props[idx].x;
            let py = self.props[idx].y;
            let kind = self.props[idx].kind;
            let drop = self.props[idx].drop;
            self.props[idx].alive = false;
            self.add_score(300);
            self.spawn_explosion(px, py - 48.0, 76.0, 2);
            self.hitstop_t = self.hitstop_t.max(0.028);
            self.screen_shake = self.screen_shake.max(6.0);
            self.emit_sfx(MsSfx::Explosion);
            // Flying wood planks / sandbag debris
            let col = if kind == MsPropKind::Watchtower { [156, 108, 62] } else { [178, 162, 124] };
            for _ in 0..8 {
                let vx = (self.rand_f32() - 0.5) * 440.0;
                let vy = -180.0 - self.rand_f32() * 300.0;
                let ang = self.rand_f32() * 6.28;
                let dw = 18.0 + self.rand_f32() * 14.0;
                self.debris.push(MsDebrisFx {
                    x: px,
                    y: py - 50.0,
                    vx,
                    vy,
                    angle: ang,
                    age: 0.0,
                    max_age: 0.85,
                    color: col,
                    w: dw,
                });
            }
            if let Some(d) = drop {
                self.spawn_pickup(px, py - 40.0, d);
            }
        }
    }

    fn free_pow(&mut self, idx: usize, by_knife: bool) {
        if self.pows[idx].state != MsPowState::Tied {
            return;
        }
        self.pows[idx].state = MsPowState::FreedSalute;
        self.pows[idx].timer = 1.3;
        let px = self.pows[idx].x;
        let py = self.pows[idx].y;
        let drop = self.pows[idx].drop;
        self.pows_rescued += 1;
        self.pow_chain += 1;
        let chain_pts = (self.pow_chain.min(10) as u64) * 1000;
        let base_pts = if by_knife { chain_pts } else { chain_pts.max(500) };
        self.add_score(base_pts);
        self.spawn_pickup(px + 28.0, py - 32.0, drop);
        let msg = if self.pow_chain >= 2 {
            format!("人质×{} +{}!", self.pow_chain, base_pts)
        } else {
            format!("人质获救! +{base_pts}")
        };
        self.spawn_popup(px, py - 78.0, msg, [134, 248, 168], true);
        self.emit_sfx(MsSfx::PickupPow);
    }

    fn record_enemy_kill(&mut self, x: f32, y: f32) {
        self.kill_streak += 1;
        self.kill_streak_t = 2.0;
        if self.kill_streak >= 3 {
            self.add_score(1000);
            self.spawn_popup(x, y - 42.0, format!("{}连杀! +1000", self.kill_streak), [255, 224, 88], true);
        }
    }

    fn update_pows(&mut self, dt: f32) {
        for pow in &mut self.pows {
            pow.phase += dt * 6.0;
            match pow.state {
                MsPowState::FreedSalute => {
                    pow.timer -= dt;
                    if pow.timer <= 0.0 {
                        pow.state = MsPowState::RunningAway;
                    }
                }
                MsPowState::RunningAway => {
                    pow.x -= 240.0 * dt;
                    if pow.x < self.cam_x - 100.0 {
                        pow.state = MsPowState::Gone;
                    }
                }
                _ => {}
            }
        }
    }

    fn spawn_pickup(&mut self, x: f32, y: f32, kind: MsPickupKind) {
        self.pickups.push(MsPickupEnt {
            x,
            y,
            vx: 20.0,
            vy: -240.0,
            kind,
            age: 0.0,
            alive: true,
        });
    }

    fn update_pickups(&mut self, dt: f32) {
        let hx = self.hero.x;
        let hy = self.hero.y - 36.0;
        let mut collected = Vec::new();
        for pk in self.pickups.iter_mut() {
            if !pk.alive {
                continue;
            }
            pk.age += dt;
            pk.vy = (pk.vy + GRAVITY * 0.65 * dt).min(520.0);
            let prev_y = pk.y;
            pk.x += pk.vx * dt;
            pk.y += pk.vy * dt;
            for p in &self.def.platforms {
                if pk.x > p.x && pk.x < p.x + p.w && pk.vy >= 0.0 && prev_y <= p.y + 16.0 && pk.y >= p.y {
                    pk.y = p.y;
                    pk.vy = 0.0;
                    pk.vx *= 0.8;
                }
            }
            if (pk.x - hx).abs() < 56.0 && (pk.y - 18.0 - hy).abs() < 64.0 {
                pk.alive = false;
                collected.push((pk.x, pk.y, pk.kind));
            }
        }
        for (x, y, kind) in collected {
            match kind {
                MsPickupKind::HeavyMachineGun => {
                    self.hero.weapon = MsWeapon::HeavyMachineGun;
                    self.hero.ammo = MsWeapon::HeavyMachineGun.pickup_ammo();
                    self.low_ammo_warned = false;
                }
                MsPickupKind::Shotgun => {
                    self.hero.weapon = MsWeapon::Shotgun;
                    self.hero.ammo = MsWeapon::Shotgun.pickup_ammo();
                    self.low_ammo_warned = false;
                }
                MsPickupKind::RocketLauncher => {
                    self.hero.weapon = MsWeapon::RocketLauncher;
                    self.hero.ammo = MsWeapon::RocketLauncher.pickup_ammo();
                    self.low_ammo_warned = false;
                }
                MsPickupKind::FlameShot => {
                    self.hero.weapon = MsWeapon::FlameShot;
                    self.hero.ammo = MsWeapon::FlameShot.pickup_ammo();
                    self.low_ammo_warned = false;
                }
                MsPickupKind::BombBox => {
                    self.hero.bombs = (self.hero.bombs + 10).min(MAX_BOMBS);
                }
                MsPickupKind::SlugRepair => {
                    if self.slug.alive {
                        self.slug.armor = self.slug.max_armor;
                    }
                    self.hero.bombs = (self.hero.bombs + 5).min(MAX_BOMBS);
                }
                MsPickupKind::Treasure => {
                    self.add_score(1000);
                }
            }
            let mut repaired = false;
            if self.hero.in_slug && self.slug.alive {
                self.hero.bombs = (self.hero.bombs + 5).min(MAX_BOMBS);
                if self.slug.armor < self.slug.max_armor {
                    self.slug.armor += 1;
                    repaired = true;
                }
            }
            self.add_score(200);
            let txt = if repaired {
                "装甲修复! 炮弹+5".to_string()
            } else {
                match kind {
                    MsPickupKind::HeavyMachineGun => "HEAVY MACHINE GUN!".to_string(),
                    MsPickupKind::Shotgun => "SHOTGUN!".to_string(),
                    MsPickupKind::RocketLauncher => "ROCKET LAUNCHER!".to_string(),
                    MsPickupKind::FlameShot => "FLAME SHOT!".to_string(),
                    _ => kind.name().to_string(),
                }
            };
            self.spawn_popup(x, y - 52.0, txt, [255, 232, 108], true);
            self.emit_sfx(MsSfx::PickupPow);
        }
        self.pickups.retain(|p| p.alive);
    }

    fn update_enemies(&mut self, dt: f32) {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let cam_x = self.cam_x;
        let mut shots = Vec::new();
        let mut nades = Vec::new();

        for e in &mut self.enemies {
            if !e.alive {
                continue;
            }
            if e.hit_flash > 0.0 {
                e.hit_flash = (e.hit_flash - dt * 6.0).max(0.0);
            }
            e.phase += dt * 4.0;
            let dist = (e.x - hx).abs();
            if e.x > cam_x + MS_DESIGN_W + 140.0 || e.x < cam_x - 160.0 {
                continue;
            }
            e.facing = if hx < e.x { -1.0 } else { 1.0 };

            // Classic Metal Slug comedic panic hop when player gets close!
            if matches!(e.kind, MsEnemyKind::RebelRifle | MsEnemyKind::RebelGrenadier) && dist < 165.0 && e.panic_t <= 0.0 {
                e.panic_t = 0.7;
            }
            if e.panic_t > 0.0 {
                e.panic_t = (e.panic_t - dt).max(0.0);
            }

            if e.kind == MsEnemyKind::Chopper {
                e.y = e.base_y + (e.phase * 0.85).sin() * 34.0;
                e.x += (hx + 280.0 - e.x).clamp(-1.0, 1.0) * 65.0 * dt;
            } else if e.kind == MsEnemyKind::RebelTank {
                if dist > 300.0 && dist < 760.0 {
                    e.x += e.facing * 52.0 * dt;
                }
            }

            e.fire_cd -= dt;
            if e.fire_cd <= 0.0 && dist < 860.0 {
                match e.kind {
                    MsEnemyKind::RebelRifle => {
                        e.fire_cd = 1.9;
                        shots.push((e.x + e.facing * 26.0, e.y - 44.0, e.facing * 360.0, 0.0, 8.0));
                    }
                    MsEnemyKind::ShieldTrooper => {
                        e.fire_cd = 2.1;
                        shots.push((e.x + e.facing * 26.0, e.y - 38.0, e.facing * 340.0, 0.0, 8.0));
                    }
                    MsEnemyKind::RebelGrenadier => {
                        e.fire_cd = 2.8;
                        nades.push((e.x + e.facing * 12.0, e.y - 52.0, e.facing * 310.0, -340.0));
                    }
                    MsEnemyKind::RebelTank => {
                        e.fire_cd = 2.4;
                        shots.push((e.x + e.facing * 48.0, e.y - 44.0, e.facing * 390.0, -25.0, 12.0));
                    }
                    MsEnemyKind::Chopper => {
                        e.fire_cd = 1.8;
                        let dx = hx - e.x;
                        let dy = hy - 36.0 - (e.y + 18.0);
                        let m = (dx * dx + dy * dy).sqrt().max(1.0);
                        shots.push((e.x, e.y + 22.0, dx / m * 360.0, dy / m * 360.0, 10.0));
                    }
                }
            }
        }

        for (x, y, vx, vy, r) in shots {
            self.bullets.push(MsBullet {
                owner: MsBulletOwner::Enemy,
                x,
                y,
                vx,
                vy,
                weapon: MsWeapon::Handgun,
                is_tank_cannon: false,
                radius: r,
                damage: 1.0,
                life: 3.0,
                pierce: 1,
            });
        }
        for (x, y, vx, vy) in nades {
            self.grenades.push(MsGrenade {
                from_player: false,
                is_cannon_shell: false,
                x,
                y,
                vx,
                vy,
                bounces: 1,
                life: 2.0,
                damage: 1.0,
                radius: 72.0,
            });
        }
    }

    fn update_boss(&mut self, dt: f32) {
        if self.boss.dead {
            return;
        }
        if !self.boss.active && self.is_boss_zone() {
            self.boss.active = true;
            self.boss.fire_cd = 0.85;
            let msg = format!("警告: {}!", self.boss.kind.name());
            let (bx, by) = (self.boss.x - 120.0, self.boss.y - 240.0);
            self.spawn_popup(bx, by, msg, [255, 198, 72], true);
            self.emit_sfx(MsSfx::BossWarn);
        }
        if !self.boss.active {
            return;
        }
        if self.boss.hit_flash > 0.0 {
            self.boss.hit_flash = (self.boss.hit_flash - dt * 6.0).max(0.0);
        }
        if self.boss.muzzle_t > 0.0 {
            self.boss.muzzle_t = (self.boss.muzzle_t - dt).max(0.0);
        }
        self.boss.phase += dt * 1.5;
        if self.boss.kind == MsBossKind::ArcticBomber {
            self.boss.y = self.def.boss_y - 36.0 + (self.boss.phase * 1.4).sin() * 28.0;
        }

        if self.boss.windup_t > 0.0 {
            self.boss.windup_t -= dt;
            if self.boss.windup_t <= 0.0 {
                let rage = self.boss.phase2;
                let alt = self.boss.salvo_idx % 2 == 1;
                self.boss.salvo_idx = self.boss.salvo_idx.wrapping_add(1);
                self.boss.fire_cd = if rage { 1.12 } else { 1.52 };
                self.boss.muzzle_t = 0.28;
                let bx = self.boss.x - 135.0;
                let by_top = self.boss.y - 190.0;
                let by_mid = self.boss.y - 115.0;
                let bkind = self.boss.kind;

                match bkind {
                    MsBossKind::IronBeastT2B => {
                        let ys: &[f32] = if rage {
                            &[by_top, by_mid, self.boss.y - 68.0]
                        } else {
                            &[by_top, by_mid]
                        };
                        for &y in ys {
                            let jitter = (self.rand_f32() - 0.5) * 40.0;
                            self.bullets.push(MsBullet {
                                owner: MsBulletOwner::Enemy,
                                x: bx, y, vx: -430.0, vy: jitter,
                                weapon: MsWeapon::Handgun, is_tank_cannon: false,
                                radius: 10.0, damage: 1.0, life: 3.6, pierce: 1,
                            });
                        }
                        let m_vx = -340.0 - self.rand_f32() * 140.0;
                        self.grenades.push(MsGrenade {
                            from_player: false, is_cannon_shell: false,
                            x: bx, y: by_top - 40.0, vx: m_vx, vy: -430.0,
                            bounces: 0, life: 3.0, damage: 1.0, radius: 82.0,
                        });
                        self.emit_sfx(MsSfx::TankCannon);
                    }
                    MsBossKind::SandstormCrawler => {
                        for k in 0..3 {
                            self.bullets.push(MsBullet {
                                owner: MsBulletOwner::Enemy,
                                x: bx - k as f32 * 24.0, y: MS_GROUND_Y - 52.0 - k as f32 * 22.0,
                                vx: -490.0, vy: 0.0,
                                weapon: MsWeapon::Handgun, is_tank_cannon: false,
                                radius: 11.0, damage: 1.0, life: 3.4, pierce: 1,
                            });
                        }
                        for vx in [-290.0_f32, -420.0_f32] {
                            self.grenades.push(MsGrenade {
                                from_player: false, is_cannon_shell: false,
                                x: bx, y: by_mid - 24.0, vx, vy: -340.0,
                                bounces: 1, life: 3.2, damage: 1.0, radius: 78.0,
                            });
                        }
                        self.emit_sfx(MsSfx::Shotgun);
                    }
                    MsBossKind::ArcticBomber => {
                        if alt {
                            for vy in [-115.0_f32, 0.0, 115.0] {
                                self.bullets.push(MsBullet {
                                    owner: MsBulletOwner::Enemy,
                                    x: bx, y: by_mid, vx: -420.0, vy,
                                    weapon: MsWeapon::Handgun, is_tank_cannon: false,
                                    radius: 12.0, damage: 1.0, life: 3.6, pierce: 1,
                                });
                            }
                            self.emit_sfx(MsSfx::Rocket);
                        } else {
                            for vx in [-180.0_f32, -290.0, -400.0, -510.0] {
                                self.grenades.push(MsGrenade {
                                    from_player: false, is_cannon_shell: false,
                                    x: bx, y: by_mid + 12.0, vx, vy: -120.0,
                                    bounces: 0, life: 3.2, damage: 1.0, radius: 76.0,
                                });
                            }
                            self.emit_sfx(MsSfx::TankCannon);
                        }
                    }
                    MsBossKind::SteelTitanMech => {
                        let fan: &[f32] = if rage {
                            &[-160.0, -80.0, 0.0, 80.0, 160.0]
                        } else {
                            &[-100.0, 0.0, 100.0]
                        };
                        for &vy in fan {
                            self.bullets.push(MsBullet {
                                owner: MsBulletOwner::Enemy,
                                x: bx, y: by_mid, vx: -450.0, vy,
                                weapon: MsWeapon::Handgun, is_tank_cannon: false,
                                radius: 11.0, damage: 1.0, life: 3.4, pierce: 1,
                            });
                        }
                        self.bullets.push(MsBullet {
                            owner: MsBulletOwner::Enemy,
                            x: bx, y: MS_GROUND_Y - 24.0, vx: -520.0, vy: 0.0,
                            weapon: MsWeapon::Handgun, is_tank_cannon: false,
                            radius: 16.0, damage: 1.0, life: 3.4, pierce: 1,
                        });
                        self.screen_shake = self.screen_shake.max(8.0);
                        self.emit_sfx(MsSfx::Rocket);
                    }
                    MsBossKind::DeepLeviathan => {
                        let vxs: &[f32] = if rage {
                            &[-220.0, -320.0, -420.0, -520.0]
                        } else {
                            &[-260.0, -380.0, -500.0]
                        };
                        for &vx in vxs {
                            self.grenades.push(MsGrenade {
                                from_player: false, is_cannon_shell: false,
                                x: bx, y: by_top - 10.0, vx, vy: -480.0,
                                bounces: 0, life: 3.4, damage: 1.0, radius: 84.0,
                            });
                        }
                        for y in [by_mid, by_mid + 34.0] {
                            self.bullets.push(MsBullet {
                                owner: MsBulletOwner::Enemy,
                                x: bx, y, vx: -420.0, vy: 0.0,
                                weapon: MsWeapon::Handgun, is_tank_cannon: false,
                                radius: 10.0, damage: 1.0, life: 3.6, pierce: 1,
                            });
                        }
                        self.emit_sfx(MsSfx::TankCannon);
                    }
                    MsBossKind::MordenFlagship => {
                        for vy in [-165.0_f32, -82.0, 0.0, 82.0, 165.0] {
                            self.bullets.push(MsBullet {
                                owner: MsBulletOwner::Enemy,
                                x: bx, y: by_mid, vx: -460.0, vy,
                                weapon: MsWeapon::Handgun, is_tank_cannon: false,
                                radius: 11.0, damage: 1.0, life: 3.6, pierce: 1,
                            });
                        }
                        for vx in [-260.0_f32, -390.0, -520.0] {
                            self.grenades.push(MsGrenade {
                                from_player: false, is_cannon_shell: false,
                                x: bx, y: by_top - 32.0, vx, vy: -450.0,
                                bounces: 0, life: 3.4, damage: 1.0, radius: 84.0,
                            });
                        }
                        if rage {
                            self.bullets.push(MsBullet {
                                owner: MsBulletOwner::Enemy,
                                x: bx, y: self.hero.y - 38.0, vx: -620.0, vy: 0.0,
                                weapon: MsWeapon::Handgun, is_tank_cannon: false,
                                radius: 14.0, damage: 1.0, life: 3.2, pierce: 1,
                            });
                        }
                        self.screen_shake = self.screen_shake.max(8.5);
                        self.emit_sfx(MsSfx::TankCannon);
                    }
                }
            }
            return;
        }

        self.boss.fire_cd -= dt;
        if self.boss.fire_cd <= 0.0 {
            self.boss.windup_t = if self.boss.phase2 { 0.34 } else { 0.42 };
            self.emit_sfx(MsSfx::BossWarn);
        }
    }

    fn update_boss_death(&mut self, dt: f32) {
        self.boss.dying_t += dt;
        self.screen_shake = 15.0;
        let expected = (self.boss.dying_t / 0.16) as u32;
        while self.boss.death_bursts < expected {
            self.boss.death_bursts += 1;
            let ox = (self.rand_f32() - 0.5) * 200.0;
            let oy = -self.rand_f32() * 260.0;
            let rad = 64.0 + self.rand_f32() * 58.0;
            self.spawn_explosion(self.boss.x + ox, self.boss.y + oy, rad, 2);
            self.emit_sfx(MsSfx::Explosion);
        }
        if self.boss.dying_t >= 1.6 {
            self.boss.dead = true;
            self.boss.dying_t = 0.0;
            let pow_bonus = self.pows_rescued as u64 * 10_000;
            self.pow_clear_bonus = pow_bonus;
            self.slug_clear_bonus = if self.slug.alive && (self.hero.in_slug || self.slug.exists) { 10_000 } else { 0 };
            self.no_death_bonus = if self.deaths_in_mission == 0 { 20_000 } else { 0 };
            self.add_score(5000 + pow_bonus + self.slug_clear_bonus + self.no_death_bonus);
            self.save.cleared[self.mission_idx] = true;
            self.dirty_save = true;
            self.outcome = if self.mission_idx + 1 >= TOTAL_MISSIONS {
                MsOutcome::CampaignVictory
            } else {
                MsOutcome::MissionClear
            };
        }
    }

    fn damage_boss(&mut self, x: f32, y: f32, dmg: f32, is_weak_point: bool) {
        if !self.boss.active || self.boss.dead || self.boss.dying_t > 0.0 {
            return;
        }
        let mult = if is_weak_point { 1.35 } else { 1.0 };
        let final_dmg = dmg * mult;
        self.boss.hp = (self.boss.hp - final_dmg).max(0.0);
        self.boss.hit_flash = 1.0;
        self.spawn_explosion(x, y, if is_weak_point { 42.0 } else { 26.0 }, 1);
        if is_weak_point {
            self.spawn_popup(
                x - 24.0,
                y - 26.0,
                format!("弱点命中! -{}", final_dmg.round() as i32),
                [255, 224, 92],
                true,
            );
            self.hitstop_t = self.hitstop_t.max(0.024);
            self.screen_shake = self.screen_shake.max(5.5);
        }
        if self.boss.hp > 0.0 && !self.boss.phase2 && self.boss.hp <= self.boss.max_hp * 0.50 {
            self.boss.phase2 = true;
            self.screen_shake = self.screen_shake.max(9.0);
            self.spawn_popup(self.boss.x - 160.0, self.boss.y - 230.0, "重装过载!".to_string(), [255, 118, 48], true);
            self.emit_sfx(MsSfx::BossWarn);
        }
        if self.boss.hp <= 0.0 {
            self.boss.dying_t = 0.01;
            self.boss.death_bursts = 0;
            self.hitstop_t = 0.14;
            self.screen_shake = 18.0;
        }
    }

    fn detonate_aoe(&mut self, cx: f32, cy: f32, radius: f32, dmg: f32, from_player: bool, label: &str) {
        self.spawn_explosion(cx, cy, radius * 0.72, 2);
        self.hitstop_t = self.hitstop_t.max(0.036);
        self.screen_shake = self.screen_shake.max(11.0);
        self.emit_sfx(MsSfx::Explosion);
        if !from_player {
            if (self.hero.x - cx).abs() < radius && (self.hero.y - 36.0 - cy).abs() < radius {
                self.hit_hero();
            }
            return;
        }
        for i in 0..self.pows.len() {
            if self.pows[i].state == MsPowState::Tied
                && (self.pows[i].x - cx).hypot(self.pows[i].y - 32.0 - cy) < radius
            {
                self.free_pow(i, false);
            }
        }
        for i in 0..self.props.len() {
            if self.props[i].alive
                && (self.props[i].x - cx).hypot(self.props[i].y - 45.0 - cy) < radius + 35.0
            {
                self.damage_prop(i, dmg);
            }
        }
        for i in 0..self.enemies.len() {
            if self.enemies[i].alive
                && (self.enemies[i].x - cx).hypot(self.enemies[i].y - 36.0 - cy) < radius + 24.0
            {
                self.enemies[i].hp -= dmg;
                self.enemies[i].hit_flash = 1.0;
                if self.enemies[i].hp <= 0.0 {
                    let ex = self.enemies[i].x;
                    let ey = self.enemies[i].y - 32.0;
                    self.enemies[i].alive = false;
                    self.add_score(400);
                    self.record_enemy_kill(ex, ey);
                    self.spawn_explosion(ex, ey, 46.0, 0);
                }
            }
        }
        if self.boss.active && !self.boss.dead {
            if (self.boss.x - 60.0 - cx).abs() < radius + 110.0 && (self.boss.y - 120.0 - cy).abs() < radius + 140.0 {
                let weak = (cy - (self.boss.y - 95.0)).abs() < 90.0;
                self.damage_boss(cx, cy, dmg, weak);
                if !label.is_empty() {
                    self.spawn_popup(cx, cy - 42.0, format!("{label} -{}", dmg.round() as i32), [255, 200, 72], true);
                }
            }
        }
    }

    fn update_grenades(&mut self, dt: f32) {
        let mut blasts = Vec::new();
        for g in &mut self.grenades {
            g.life -= dt;
            if g.is_cannon_shell {
                g.vy += GRAVITY * 0.18 * dt;
            } else {
                g.vy += GRAVITY * 0.72 * dt;
            }
            g.x += g.vx * dt;
            g.y += g.vy * dt;
            let mut hit = g.life <= 0.0;

            if g.y >= MS_GROUND_Y - 6.0 {
                if g.bounces > 0 && !g.is_cannon_shell {
                    g.y = MS_GROUND_Y - 6.0;
                    g.vy = -g.vy.abs() * 0.48;
                    g.vx *= 0.72;
                    g.bounces -= 1;
                } else {
                    g.y = MS_GROUND_Y - 6.0;
                    hit = true;
                }
            }
            if g.from_player {
                if self.enemies.iter().any(|e| e.alive && (e.x - g.x).abs() < 34.0 && (e.y - 36.0 - g.y).abs() < 42.0)
                    || self.props.iter().any(|p| p.alive && (p.x - g.x).abs() < 46.0 && (p.y - 50.0 - g.y).abs() < 60.0)
                    || (self.boss.active && !self.boss.dead && g.x >= self.boss.x - 165.0)
                {
                    hit = true;
                }
            }
            if hit {
                blasts.push((g.x, g.y, g.radius, g.damage, g.from_player, g.is_cannon_shell));
                g.life = -1.0;
            }
        }
        self.grenades.retain(|g| g.life > 0.0);
        for (x, y, rad, dmg, fp, is_cannon) in blasts {
            let lbl = if is_cannon { "主炮轰击!" } else { "" };
            self.detonate_aoe(x, y, rad, dmg, fp, lbl);
        }
    }

    fn update_bullets(&mut self, dt: f32) {
        let mut aoe_blasts = Vec::new();
        let mut hero_hit = false;
        let cam_x = self.cam_x;
        let hero_x = self.hero.x;
        let hero_y = if self.hero.in_slug {
            if self.hero.crouching { self.hero.y - 23.0 } else { self.hero.y - 34.0 }
        } else if self.hero.crouching {
            self.hero.y - 18.0
        } else {
            self.hero.y - 34.0
        };
        let hero_hw = if self.hero.in_slug { TANK_HALF_W } else { 18.0 };
        let hero_hh = if self.hero.in_slug {
            if self.hero.crouching { 23.0 } else { 34.0 }
        } else if self.hero.crouching {
            18.0
        } else {
            34.0
        };

        for i in 0..self.bullets.len() {
            let b = &mut self.bullets[i];
            b.life -= dt;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            if b.x < cam_x - 80.0 || b.x > cam_x + MS_DESIGN_W + 100.0 || b.y < -60.0 || b.y > MS_GROUND_Y + 20.0 {
                b.life = -1.0;
                continue;
            }
            if b.owner == MsBulletOwner::Enemy {
                if (b.x - hero_x).abs() < hero_hw + b.radius && (b.y - hero_y).abs() < hero_hh + b.radius {
                    b.life = -1.0;
                    hero_hit = true;
                }
                continue;
            }

            // Player bullets: POWs, Props, Enemies, Boss!
            let bx = b.x;
            let by = b.y;
            let br = b.radius;
            let bd = b.damage;
            let bw = b.weapon;
            let is_rocket = bw == MsWeapon::RocketLauncher;
            let pierce_shield = matches!(bw, MsWeapon::Shotgun | MsWeapon::RocketLauncher | MsWeapon::FlameShot) || b.is_tank_cannon;

            let mut consumed = false;
            // Free tied POWs
            for pi in 0..self.pows.len() {
                if self.pows[pi].state == MsPowState::Tied
                    && (self.pows[pi].x - bx).abs() < 26.0 + br
                    && (self.pows[pi].y - 32.0 - by).abs() < 42.0 + br
                {
                    self.free_pow(pi, false);
                    break;
                }
            }
            // Hit destructible props
            for pi in 0..self.props.len() {
                if !self.props[pi].alive {
                    continue;
                }
                let pw = if self.props[pi].kind == MsPropKind::Watchtower { 44.0 } else { 32.0 };
                let ph = if self.props[pi].kind == MsPropKind::Watchtower { 112.0 } else { 46.0 };
                if (self.props[pi].x - bx).abs() < pw + br && by > self.props[pi].y - ph && by < self.props[pi].y + 8.0 {
                    if is_rocket {
                        aoe_blasts.push((bx, by, 96.0, bd));
                    } else {
                        self.damage_prop(pi, bd);
                    }
                    self.bullets[i].pierce = self.bullets[i].pierce.saturating_sub(1);
                    if self.bullets[i].pierce == 0 {
                        consumed = true;
                    }
                    break;
                }
            }
            // Hit enemies
            if !consumed {
                for ei in 0..self.enemies.len() {
                    if !self.enemies[ei].alive {
                        continue;
                    }
                    let eh = match self.enemies[ei].kind {
                        MsEnemyKind::RebelTank => 56.0,
                        MsEnemyKind::Chopper => 42.0,
                        _ => 58.0,
                    };
                    let ew = match self.enemies[ei].kind {
                        MsEnemyKind::RebelTank => 48.0,
                        MsEnemyKind::Chopper => 58.0,
                        _ => 24.0,
                    };
                    if (self.enemies[ei].x - bx).abs() < ew + br && (self.enemies[ei].y - eh * 0.5 - by).abs() < eh * 0.5 + br {
                        if self.enemies[ei].kind == MsEnemyKind::ShieldTrooper && !pierce_shield && self.bullets[i].vx * self.enemies[ei].facing < 0.0 {
                            // Front shield clangs handgun/HMG!
                            self.spawn_explosion(bx, by, 14.0, 1);
                            self.emit_sfx(MsSfx::BossWarn);
                            consumed = true;
                        } else if is_rocket {
                            aoe_blasts.push((bx, by, 108.0, bd));
                            consumed = true;
                        } else {
                            self.enemies[ei].hp -= bd;
                            self.enemies[ei].hit_flash = 1.0;
                            if self.enemies[ei].hp <= 0.0 {
                                let ex = self.enemies[ei].x;
                                let ey = self.enemies[ei].y - 32.0;
                                let pts = match self.enemies[ei].kind {
                                    MsEnemyKind::RebelTank | MsEnemyKind::Chopper => 800,
                                    MsEnemyKind::ShieldTrooper => 300,
                                    _ => 150,
                                };
                                self.enemies[ei].alive = false;
                                self.add_score(pts);
                                self.record_enemy_kill(ex, ey);
                                self.spawn_explosion(ex, ey, if pts >= 800 { 70.0 } else { 38.0 }, if pts >= 800 { 2 } else { 0 });
                                if pts >= 800 {
                                    self.hitstop_t = self.hitstop_t.max(0.038);
                                    self.screen_shake = self.screen_shake.max(8.0);
                                    self.emit_sfx(MsSfx::Explosion);
                                }
                            }
                            self.bullets[i].pierce = self.bullets[i].pierce.saturating_sub(1);
                            if self.bullets[i].pierce == 0 {
                                consumed = true;
                            }
                        }
                        break;
                    }
                }
            }
            // Hit Boss
            if !consumed && self.boss.active && !self.boss.dead && bx >= self.boss.x - 165.0 && by >= self.boss.y - 300.0 && by <= self.boss.y + 8.0 {
                if is_rocket {
                    aoe_blasts.push((bx, by, 110.0, bd));
                } else {
                    let weak = (by - (self.boss.y - 95.0)).abs() < 86.0;
                    self.damage_boss(bx, by, bd, weak);
                }
                consumed = true;
            }
            if consumed {
                self.bullets[i].life = -1.0;
            }
        }
        self.bullets.retain(|b| b.life > 0.0);
        for (x, y, rad, dmg) in aoe_blasts {
            self.detonate_aoe(x, y, rad, dmg, true, "");
        }
        if hero_hit {
            self.hit_hero();
        }
    }

    fn hit_hero(&mut self) {
        if self.hero.invuln_t > 0.0 {
            return;
        }
        if self.hero.in_slug {
            self.slug.hit_flash = 1.0;
            self.hitstop_t = self.hitstop_t.max(0.045);
            self.screen_shake = self.screen_shake.max(8.0);
            self.emit_sfx(MsSfx::Explosion);
            self.hero.invuln_t = 0.85;
            if self.slug.armor > 1 {
                self.slug.armor -= 1;
                self.spawn_explosion(self.slug.x, self.slug.y - 44.0, 42.0, 0);
            } else {
                // Auto-eject safely when tank armor hits 0!
                let tx = self.slug.x;
                let ty = self.slug.y - 44.0;
                self.slug.armor = 0;
                self.slug.alive = false;
                self.slug.exists = false;
                self.slug.boarded = false;
                self.hero.in_slug = false;
                self.hero.vy = -560.0;
                self.hero.grounded = false;
                self.hero.invuln_t = 1.6;
                self.spawn_explosion(tx, ty, 110.0, 2);
                self.spawn_popup(tx, ty - 48.0, "战车损毁! 安全弹射".to_string(), [255, 168, 86], true);
            }
            return;
        }
        self.hero.hit_flash = 1.0;
        self.hitstop_t = self.hitstop_t.max(0.045);
        self.screen_shake = 12.0;
        self.emit_sfx(MsSfx::Explosion);
        self.spawn_explosion(self.hero.x, self.hero.y - 38.0, 56.0, 0);
        self.deaths_in_mission += 1;
        if self.hero.lives <= 1 {
            self.hero.lives = 0;
            self.outcome = MsOutcome::GameOver;
            return;
        }
        self.hero.lives -= 1;
        self.pow_chain = 0;
        self.hero.invuln_t = 1.8;
        self.hero.weapon = MsWeapon::Handgun;
        self.hero.ammo = 0;
    }

    fn update_camera(&mut self, dt: f32) {
        let max_world = (self.def.world_w - MS_DESIGN_W).max(0.0);
        let target_x = (self.hero.x - MS_DESIGN_W * 0.30).clamp(0.0, max_world);
        if target_x > self.max_cam_x {
            self.max_cam_x = target_x;
        }
        self.cam_x += (self.max_cam_x - self.cam_x) * (dt * 6.5).min(1.0);
    }

    fn spawn_explosion(&mut self, x: f32, y: f32, radius: f32, kind: u8) {
        self.explosions.push(MsExplosionFx {
            x,
            y,
            radius,
            age: 0.0,
            max_age: match kind {
                1 => 0.22,
                2 => 0.62,
                _ => 0.44,
            },
            kind,
        });
    }

    fn spawn_popup(&mut self, x: f32, y: f32, text: String, color: [u8; 3], big: bool) {
        self.popups.push(MsPopupFx {
            x,
            y,
            vy: if big { -56.0 } else { -38.0 },
            text,
            color,
            age: 0.0,
            max_age: if big { 1.15 } else { 0.8 },
            big,
        });
    }

    fn update_fx(&mut self, dt: f32) {
        for fx in &mut self.explosions {
            fx.age += dt;
        }
        self.explosions.retain(|f| f.age < f.max_age);
        for d in &mut self.debris {
            d.age += dt;
            d.x += d.vx * dt;
            d.y += d.vy * dt;
            d.vy += 680.0 * dt;
            d.angle += 10.0 * dt;
        }
        self.debris.retain(|d| d.age < d.max_age);
        for s in &mut self.shells {
            s.age += dt;
            s.x += s.vx * dt;
            s.y += s.vy * dt;
            s.vy += 520.0 * dt;
        }
        self.shells.retain(|s| s.age < s.max_age);
        for p in &mut self.popups {
            p.age += dt;
            p.y += p.vy * dt;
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

    pub fn qa_setup_battle_showcase(&mut self) {
        self.start_mission(0);
        self.qa_freeze = true;
        self.score = 18_450;
        self.cam_x = 180.0;
        self.max_cam_x = 180.0;
        self.slug.x = 460.0;
        self.slug.y = MS_GROUND_Y;
        self.slug.boarded = false;
        self.hero.x = 640.0;
        self.hero.y = MS_GROUND_Y;
        self.hero.weapon = MsWeapon::HeavyMachineGun;
        self.hero.ammo = 180;
        self.hero.bombs = 10;
        self.hero.muzzle_t = 0.12;
        self.pows[0].x = 1220.0;
        self.pows[0].y = MS_GROUND_Y;
        self.pows[0].state = MsPowState::FreedSalute;
        self.spawn_pickup(1320.0, MS_GROUND_Y - 12.0, MsPickupKind::HeavyMachineGun);
        self.grenades.push(MsGrenade {
            from_player: true,
            is_cannon_shell: false,
            x: 880.0,
            y: 350.0,
            vx: 260.0,
            vy: -120.0,
            bounces: 1,
            life: 1.2,
            damage: 140.0,
            radius: 100.0,
        });
        for i in 0..5 {
            self.bullets.push(MsBullet {
                owner: MsBulletOwner::Player,
                x: 720.0 + i as f32 * 56.0,
                y: 500.0 - (i as f32 * 9.0),
                vx: 900.0,
                vy: -40.0,
                weapon: MsWeapon::HeavyMachineGun,
                is_tank_cannon: false,
                radius: 9.0,
                damage: 22.0,
                life: 1.0,
                pierce: 1,
            });
        }
        self.spawn_explosion(1020.0, 440.0, 74.0, 2);
        self.spawn_popup(1220.0, 460.0, "人质获救! +1000".to_string(), [134, 248, 168], true);
        self.enemies[0].x = 960.0;
        self.enemies[0].y = MS_GROUND_Y;
        self.enemies[0].panic_t = 0.6;
    }

    pub fn qa_setup_boss_showcase(&mut self) {
        self.start_mission(0);
        self.qa_freeze = true;
        self.score = 56_200;
        self.cam_x = self.def.world_w - MS_DESIGN_W;
        self.max_cam_x = self.cam_x;
        self.boss.active = true;
        self.boss.phase2 = true;
        self.boss.windup_t = 0.25;
        self.boss.hp = self.boss.max_hp * 0.48;
        self.hero.in_slug = true;
        self.hero.bombs = 12;
        self.hero.x = self.cam_x + 480.0;
        self.hero.y = MS_GROUND_Y - 58.0;
        self.slug.boarded = true;
        self.slug.x = self.hero.x;
        self.slug.y = self.hero.y;
        self.slug.armor = 3;
        self.grenades.push(MsGrenade {
            from_player: true,
            is_cannon_shell: true,
            x: self.cam_x + 760.0,
            y: 380.0,
            vx: 700.0,
            vy: -60.0,
            bounces: 0,
            life: 1.5,
            damage: 210.0,
            radius: 120.0,
        });
        for i in 0..4 {
            self.bullets.push(MsBullet {
                owner: MsBulletOwner::Player,
                x: self.cam_x + 560.0 + i as f32 * 70.0,
                y: 440.0 - i as f32 * 14.0,
                vx: 920.0,
                vy: -80.0,
                weapon: MsWeapon::HeavyMachineGun,
                is_tank_cannon: true,
                radius: 9.0,
                damage: 24.0,
                life: 1.0,
                pierce: 1,
            });
        }
        self.spawn_explosion(self.boss.x - 125.0, self.boss.y - 98.0, 68.0, 2);
        self.spawn_popup(self.boss.x - 210.0, self.boss.y - 250.0, "弱点命中!".to_string(), [255, 224, 92], true);
    }

    pub fn qa_force_clear(&mut self) {
        self.screen = MsScreen::Playing;
        self.paused = false;
        self.qa_freeze = false;
        self.outcome = MsOutcome::Playing;
        self.boss.active = true;
        self.boss.hp = 1.0;
        self.damage_boss(self.boss.x - 80.0, self.boss.y - 96.0, 200.0, true);
        for _ in 0..45 {
            self.step(0.05, MsInput::default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_missions_valid_and_platforms_reachable() {
        for i in 0..TOTAL_MISSIONS {
            let d = mission_def(i);
            assert_eq!(d.index, i);
            assert!(!d.platforms.is_empty());
            assert!(!d.enemies.is_empty());
            assert!(!d.pows.is_empty());
            assert!(d.boss_hp > 1000.0);
            for p in &d.platforms {
                if p.one_way {
                    assert!(MS_GROUND_Y - p.y <= 140.0, "mission {i} ledge too high: {}", MS_GROUND_Y - p.y);
                }
            }
        }
    }

    #[test]
    fn auto_knife_kills_shield_trooper_and_frees_pow_without_spending_ammo() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        g.hero.weapon = MsWeapon::HeavyMachineGun;
        g.hero.ammo = 50;
        // Put ShieldTrooper right in front of hero
        g.enemies[0].kind = MsEnemyKind::ShieldTrooper;
        g.enemies[0].x = g.hero.x + 52.0;
        g.enemies[0].y = MS_GROUND_Y;
        g.enemies[0].hp = 999.0;
        g.pows[0].x = 2000.0;
        g.step(1.0 / 60.0, MsInput { fire: true, ..Default::default() });
        assert!(!g.enemies[0].alive, "knife should instakill ShieldTrooper");
        assert_eq!(g.hero.ammo, 50, "auto-knife must not spend ammo");

        // Now free tied POW by knife
        g.hitstop_t = 0.0;
        g.hero.fire_cd = 0.0;
        g.pows[0].x = g.hero.x + 50.0;
        g.pows[0].y = MS_GROUND_Y;
        g.pows[0].state = MsPowState::Tied;
        g.step(1.0 / 60.0, MsInput { fire: true, ..Default::default() });
        assert_eq!(g.pows[0].state, MsPowState::FreedSalute);
        assert_eq!(g.pows_rescued, 1);
        assert_eq!(g.hero.ammo, 50);
    }

    #[test]
    fn grenade_destroys_watchtower_and_spawns_pickup() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        g.enemies.clear();
        let wt_idx = g.props.iter().position(|p| p.kind == MsPropKind::Watchtower).unwrap();
        let wt_x = g.props[wt_idx].x;
        g.hero.x = wt_x - 220.0;
        g.cam_x = wt_x - 500.0;
        g.max_cam_x = g.cam_x;
        let bombs_before = g.hero.bombs;
        g.step(1.0 / 60.0, MsInput { bomb_pressed: true, ..Default::default() });
        assert_eq!(g.hero.bombs, bombs_before - 1);
        for _ in 0..80 {
            g.step(1.0 / 60.0, MsInput::default());
        }
        assert!(!g.props[wt_idx].alive, "watchtower should be destroyed by grenade");
        assert!(!g.pickups.is_empty(), "destroyed watchtower should drop pickup");
    }

    #[test]
    fn sv001_board_fire_cannon_take_hits_and_kamikaze_eject_work() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        g.enemies.clear();
        g.hero.x = g.slug.x - 20.0;
        assert!(g.can_board_slug());
        g.step(1.0 / 60.0, MsInput { jump_pressed: true, ..Default::default() });
        assert!(g.hero.in_slug && g.slug.boarded);

        // Fire main cannon
        let b0 = g.hero.bombs;
        g.step(1.0 / 60.0, MsInput { bomb_pressed: true, ..Default::default() });
        assert_eq!(g.hero.bombs, b0 - 1);
        assert!(g.grenades.iter().any(|gr| gr.is_cannon_shell));

        // Tank absorbs damage before ejecting
        g.hero.invuln_t = 0.0;
        g.hit_hero();
        assert!(g.hero.in_slug && g.slug.armor == 2);

        // Kamikaze eject against boss!
        g.hitstop_t = 0.0;
        g.boss.active = true;
        g.boss.x = g.slug.x + 220.0;
        let boss_hp_before = g.boss.hp;
        g.step(1.0 / 60.0, MsInput { move_x: 1.0, eject_pressed: true, ..Default::default() });
        assert!(!g.hero.in_slug && g.slug.active_kamikaze);
        for _ in 0..50 {
            g.step(1.0 / 60.0, MsInput::default());
        }
        assert!(g.boss.hp < boss_hp_before, "kamikaze SV-001 should damage boss");
        assert!(!g.slug.alive);
    }

    #[test]
    fn combined_run_jump_fire_and_grenade_work_simultaneously() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        g.enemies.clear();
        g.pows.clear();
        g.slug.exists = false;
        g.hero.x = 200.0;
        g.hero.y = MS_GROUND_Y;
        g.hero.grounded = true;
        g.step(
            1.0 / 60.0,
            MsInput {
                move_x: 1.0,
                fire: true,
                jump_pressed: true,
                jump_held: true,
                bomb_pressed: true,
                eject_pressed: false,
                move_y: 0.0,
            },
        );
        assert!(g.hero.vx > 250.0);
        assert!(g.hero.vy < -600.0);
        assert!(!g.bullets.is_empty());
        assert!(!g.grenades.is_empty());
    }

    #[test]
    fn mission_1_boss_defeat_awards_pow_bonus_and_clears() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        g.pows_rescued = 3;
        g.qa_force_clear();
        assert_eq!(g.outcome, MsOutcome::MissionClear);
        assert!(g.save.cleared[0]);
        assert!(g.score >= 5000);
    }

    #[test]
    fn all_six_bosses_telegraph_windup_and_fire_distinct_salvos() {
        for m in 0..TOTAL_MISSIONS {
            let mut g = MetalSlugGame::new(MsSave::default());
            g.start_mission(m);
            g.enemies.clear();
            g.boss.active = true;
            g.boss.fire_cd = 0.0;
            g.step(1.0 / 60.0, MsInput::default());
            assert!(g.boss.windup_t > 0.2, "boss {m} should enter windup telegraph");
            assert!(g.sfx_queue.contains(&MsSfx::BossWarn));
            g.boss.windup_t = 0.01;
            g.step(1.0 / 60.0, MsInput::default());
            assert!(
                !g.bullets.is_empty() || !g.grenades.is_empty(),
                "boss {m} should fire salvo after windup"
            );
        }
    }

    #[test]
    fn boss_enters_phase2_overload_at_half_hp_and_emits_warn_sfx() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        g.boss.active = true;
        g.boss.hp = g.boss.max_hp * 0.55;
        g.damage_boss(g.boss.x - 80.0, g.boss.y - 95.0, g.boss.max_hp * 0.12, true);
        assert!(g.boss.phase2, "boss should trigger phase 2 overload below 50% hp");
        assert!(g.sfx_queue.contains(&MsSfx::BossWarn));
        assert!(g.popups.iter().any(|p| p.text.contains("重装过载")));
    }

    #[test]
    fn weapons_knife_explosions_and_pickups_emit_sfx_and_hitstop() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        g.enemies.clear();
        g.pows.clear();
        g.hero.weapon = MsWeapon::Shotgun;
        g.hero.ammo = 10;
        g.step(1.0 / 60.0, MsInput { fire: true, ..Default::default() });
        assert!(g.sfx_queue.contains(&MsSfx::Shotgun));
        assert!(g.hitstop_t > 0.01 && g.screen_shake >= 5.0);

        g.hitstop_t = 0.0;
        g.spawn_pickup(g.hero.x, g.hero.y, MsPickupKind::BombBox);
        g.step(1.0 / 60.0, MsInput::default());
        assert!(g.sfx_queue.contains(&MsSfx::PickupPow));

        g.detonate_aoe(g.hero.x + 200.0, g.hero.y, 120.0, 100.0, true, "");
        assert!(g.sfx_queue.contains(&MsSfx::Explosion));
    }

    #[test]
    fn crouching_dodges_high_enemy_bullets() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        g.enemies.clear();
        g.pows.clear();
        g.hero.x = 240.0;
        g.hero.y = MS_GROUND_Y;
        g.hero.grounded = true;
        g.hero.crouching = true;
        let lives0 = g.hero.lives;
        g.bullets.push(MsBullet {
            owner: MsBulletOwner::Enemy,
            x: g.hero.x + 4.0,
            y: MS_GROUND_Y - 52.0, // chest-high shot that hits standing hero but clears crouch
            vx: -300.0,
            vy: 0.0,
            weapon: MsWeapon::Handgun,
            is_tank_cannon: false,
            radius: 6.0,
            damage: 1.0,
            life: 2.0,
            pierce: 1,
        });
        g.update_bullets(1.0 / 60.0);
        assert_eq!(g.hero.lives, lives0, "Crouching must dodge chest-high enemy bullets");

        g.hero.crouching = false;
        g.bullets.push(MsBullet {
            owner: MsBulletOwner::Enemy,
            x: g.hero.x + 4.0,
            y: MS_GROUND_Y - 52.0,
            vx: -300.0,
            vy: 0.0,
            weapon: MsWeapon::Handgun,
            is_tank_cannon: false,
            radius: 6.0,
            damage: 1.0,
            life: 2.0,
            pierce: 1,
        });
        g.update_bullets(1.0 / 60.0);
        assert_eq!(g.hero.lives, lives0 - 1, "Standing hero must be hit by chest-high bullet");
    }

    #[test]
    fn pow_chain_escalates_resets_on_death_and_awards_clear_bonus() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        let s0 = g.score;
        g.free_pow(0, true);
        assert_eq!(g.pow_chain, 1);
        assert_eq!(g.score, s0 + 1000);
        g.free_pow(1, true);
        assert_eq!(g.pow_chain, 2);
        assert_eq!(g.score, s0 + 3000);

        g.hit_hero();
        assert_eq!(g.pow_chain, 0, "Losing a life must reset POW chain");

        g.qa_force_clear();
        assert_eq!(g.pow_clear_bonus, 20_000, "2 rescued POWs should grant +20,000 clear bonus");
    }

    #[test]
    fn slug_pickup_repairs_armor_and_multi_kill_awards_bonus() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        g.hero.in_slug = true;
        g.slug.boarded = true;
        g.slug.armor = 1;
        g.hero.bombs = 2;
        g.spawn_pickup(g.hero.x, g.hero.y, MsPickupKind::HeavyMachineGun);
        g.step(1.0 / 60.0, MsInput::default());
        assert_eq!(g.slug.armor, 2, "Picking up crate in SV-001 should repair +1 armor");
        assert_eq!(g.hero.bombs, 7, "Picking up crate in SV-001 should add +5 cannon shells");

        let s0 = g.score;
        g.record_enemy_kill(300.0, 500.0);
        g.record_enemy_kill(320.0, 500.0);
        g.record_enemy_kill(340.0, 500.0);
        assert_eq!(g.score, s0 + 1000, "3-kill streak should grant +1000 bonus");
    }

    #[test]
    fn low_ammo_warning_and_mission_clear_slug_and_no_death_rank_bonuses() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        g.hero.in_slug = false;
        g.hero.weapon = MsWeapon::HeavyMachineGun;
        g.hero.ammo = 13;
        g.fire_player_weapon();
        assert!(g.low_ammo_warned);
        assert!(g.popups.iter().any(|p| p.text.contains("弹药告急")));

        g.slug.exists = true;
        g.slug.alive = true;
        g.qa_force_clear();
        assert_eq!(g.slug_clear_bonus, 10_000);
        assert_eq!(g.no_death_bonus, 20_000);
        assert_eq!(g.mission_rank(), "S");
    }

    #[test]
    fn sv001_crushes_infantry_and_tank_crouch_dodges_high_bullets() {
        let mut g = MetalSlugGame::new(MsSave::default());
        g.start_mission(0);
        g.enemies.clear();
        g.pows.clear();
        g.hero.in_slug = true;
        g.hero.x = 300.0;
        g.hero.y = MS_GROUND_Y;
        g.hero.vx = 200.0;
        g.slug.exists = true;
        g.slug.alive = true;
        g.slug.boarded = true;
        g.slug.x = 300.0;
        g.slug.y = MS_GROUND_Y;
        g.enemies.push(MsEnemyEnt {
            kind: MsEnemyKind::RebelRifle,
            x: 320.0,
            y: MS_GROUND_Y,
            vx: 0.0,
            vy: 0.0,
            hp: 40.0,
            max_hp: 40.0,
            fire_cd: 2.0,
            hit_flash: 0.0,
            base_y: MS_GROUND_Y,
            facing: -1.0,
            panic_t: 0.0,
            phase: 0.0,
            alive: true,
        });
        let s0 = g.score;
        g.update_slug(1.0 / 60.0);
        assert!(!g.enemies[0].alive, "Driving SV-001 over infantry should crush them");
        assert!(g.score >= s0 + 400);

        // Tank crouch dodges high horizontal bullet at y = MS_GROUND_Y - 56
        g.slug.armor = 3;
        g.hero.crouching = true;
        g.hero.invuln_t = 0.0;
        g.bullets.push(MsBullet {
            owner: MsBulletOwner::Enemy,
            x: g.hero.x,
            y: MS_GROUND_Y - 56.0,
            vx: -300.0,
            vy: 0.0,
            weapon: MsWeapon::Handgun,
            is_tank_cannon: false,
            radius: 6.0,
            damage: 1.0,
            life: 2.0,
            pierce: 1,
        });
        g.update_bullets(1.0 / 60.0);
        assert_eq!(g.slug.armor, 3, "Crouching SV-001 should dodge high bullets");
    }
}
