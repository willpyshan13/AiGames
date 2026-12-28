//! 《魂斗罗 · 铁血重制》实时横版/纵向卷轴动作射击核心模拟。

use serde::{Deserialize, Serialize};

use crate::contra_levels::{
    stage_def, BossKind, ContraWeapon, EnemyKind, PickupKind, PlatformKind, StageDef, DESIGN_H,
    DESIGN_W, TOTAL_STAGES,
};

const GRAVITY: f32 = 1620.0;
const HERO_SPEED: f32 = 315.0;
const JUMP_VEL: f32 = -665.0;
const HERO_HALF_W: f32 = 22.0;
const HERO_STAND_H: f32 = 88.0;
const HERO_PRONE_H: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContraScreen {
    Title,
    Playing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContraOutcome {
    Playing,
    StageClear,
    CampaignVictory,
    GameOver,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContraSave {
    pub selected_stage: usize,
    pub cleared: [bool; TOTAL_STAGES],
    pub high_score: u64,
    pub thirty_lives: bool,
    pub auto_fire: bool,
}

impl Default for ContraSave {
    fn default() -> Self {
        Self {
            selected_stage: 0,
            cleared: [false; TOTAL_STAGES],
            high_score: 0,
            thirty_lives: true,
            auto_fire: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ContraInput {
    pub move_x: f32,
    pub move_y: f32,
    pub aim_dx: f32,
    pub aim_dy: f32,
    pub fire: bool,
    pub jump_pressed: bool,
    pub jump_held: bool,
    pub drop_pressed: bool,
}

#[derive(Clone, Debug)]
pub struct HeroState {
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
    pub drop_through_t: f32,
    pub prone: bool,
    pub in_water: bool,
    pub jumping: bool,
    pub somersault_angle: f32,
    pub invuln_t: f32,
    pub barrier_t: f32,
    pub rapid_level: u8,
    pub weapon: ContraWeapon,
    pub fire_cd: f32,
    pub lives: u32,
    pub run_phase: f32,
    pub muzzle_t: f32,
    pub hit_flash: f32,
}

impl HeroState {
    pub fn hitbox_height(&self) -> f32 {
        if self.prone {
            HERO_PRONE_H
        } else {
            HERO_STAND_H
        }
    }

    pub fn center_y(&self) -> f32 {
        self.y - self.hitbox_height() * 0.5
    }

    pub fn muzzle_pos(&self) -> (f32, f32) {
        let base_y = if self.prone {
            self.y - 24.0
        } else if self.jumping {
            self.y - 28.0
        } else {
            self.y - 84.0
        };
        let off_x = if self.jumping { 68.0 } else { 58.0 };
        (self.x + self.aim_x * off_x, base_y + self.aim_y * 18.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulletOwner {
    Player,
    Enemy,
}

#[derive(Clone, Debug)]
pub struct BulletEnt {
    pub owner: BulletOwner,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub weapon: ContraWeapon,
    pub radius: f32,
    pub damage: f32,
    pub life: f32,
    pub age: f32,
    pub pierce: u8,
    pub spiral_phase: f32,
    pub is_crit: bool,
}

#[derive(Clone, Debug)]
pub struct EnemyEnt {
    pub id: u32,
    pub kind: EnemyKind,
    pub x: f32,
    pub y: f32,
    pub base_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub fire_cd: f32,
    pub hit_flash: f32,
    pub facing: f32,
    pub alive: bool,
    pub phase: f32,
    pub muzzle_t: f32,
}

#[derive(Clone, Debug)]
pub struct PodEnt {
    pub id: u32,
    pub trigger_x: f32,
    pub trigger_y: f32,
    pub x: f32,
    pub y: f32,
    pub base_y: f32,
    pub vx: f32,
    pub pickup: PickupKind,
    pub spawned: bool,
    pub alive: bool,
    pub hp: f32,
    pub hit_flash: f32,
    pub phase: f32,
}

#[derive(Clone, Debug)]
pub struct PickupEnt {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub kind: PickupKind,
    pub life: f32,
    pub alive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BridgeState {
    Intact,
    Detonating(f32), // countdown seconds before collapse
    Collapsed,
}

#[derive(Clone, Debug)]
pub struct BridgeSeg {
    pub plat_idx: usize,
    pub group: u8,
    pub seg: u8,
    pub state: BridgeState,
}

#[derive(Clone, Debug)]
pub struct BossState {
    pub kind: BossKind,
    pub active: bool,
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub fire_cd: f32,
    pub cannon_phase: f32,
    pub hit_flash: f32,
    pub muzzle_t: f32,
    pub dying_t: f32,
    pub dead: bool,
    pub death_bursts: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplosionKind {
    Fire,
    BridgePlank,
    Sparks,
    PlasmaHit,
    Smoke,
}

#[derive(Clone, Debug)]
pub struct ExplosionFx {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub age: f32,
    pub max_age: f32,
    pub kind: ExplosionKind,
    pub seed: u32,
}

#[derive(Clone, Debug)]
pub struct PopupFx {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub text: String,
    pub color: [u8; 3],
    pub age: f32,
    pub max_age: f32,
    pub crit: bool,
}

pub struct ContraGame {
    pub save: ContraSave,
    pub screen: ContraScreen,
    pub outcome: ContraOutcome,
    pub paused: bool,
    pub stage_idx: usize,
    pub def: StageDef,
    pub hero: HeroState,
    pub cam_x: f32,
    pub cam_y: f32,
    pub max_cam_x: f32,
    pub min_cam_y: f32,
    pub score: u64,
    pub time: f32,
    pub hitstop_t: f32,
    pub screen_shake: f32,
    pub bullets: Vec<BulletEnt>,
    pub enemies: Vec<EnemyEnt>,
    pub pods: Vec<PodEnt>,
    pub pickups: Vec<PickupEnt>,
    pub bridges: Vec<BridgeSeg>,
    pub triggered_bridge_groups: Vec<u8>,
    pub bridge_group_timers: Vec<(u8, f32, u8)>, // (group, timer, next_seg)
    pub boss: BossState,
    pub explosions: Vec<ExplosionFx>,
    pub popups: Vec<PopupFx>,
    pub qa_showcase_freeze: bool,
    rng_state: u64,
    next_id: u32,
    pub dirty_save: bool,
}

impl ContraGame {
    pub fn new(save: ContraSave) -> Self {
        let stage_idx = save.selected_stage.min(TOTAL_STAGES - 1);
        let def = stage_def(stage_idx);
        let lives = if save.thirty_lives { 30 } else { 3 };
        let hero = Self::make_hero(&def, lives, ContraWeapon::Rifle);
        let boss = Self::make_boss(&def);
        let mut game = Self {
            save,
            screen: ContraScreen::Title,
            outcome: ContraOutcome::Playing,
            paused: false,
            stage_idx,
            def,
            hero,
            cam_x: 0.0,
            cam_y: 0.0,
            max_cam_x: 0.0,
            min_cam_y: 0.0,
            score: 0,
            time: 0.0,
            hitstop_t: 0.0,
            screen_shake: 0.0,
            bullets: Vec::new(),
            enemies: Vec::new(),
            pods: Vec::new(),
            pickups: Vec::new(),
            bridges: Vec::new(),
            triggered_bridge_groups: Vec::new(),
            bridge_group_timers: Vec::new(),
            boss,
            explosions: Vec::new(),
            popups: Vec::new(),
            qa_showcase_freeze: false,
            rng_state: 0xC047_8A11_55AA_1234,
            next_id: 1,
            dirty_save: false,
        };
        game.rebuild_stage_entities();
        game
    }

    fn rand_f32(&mut self) -> f32 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.rng_state >> 33) as f32) / ((1u64 << 31) as f32)
    }

    fn make_hero(def: &StageDef, lives: u32, weapon: ContraWeapon) -> HeroState {
        HeroState {
            x: def.spawn_x,
            y: def.spawn_y,
            vx: 0.0,
            vy: 0.0,
            facing: 1.0,
            aim_x: 1.0,
            aim_y: 0.0,
            grounded: false,
            on_one_way: false,
            coyote_t: 0.0,
            drop_through_t: 0.0,
            prone: false,
            in_water: false,
            jumping: false,
            somersault_angle: 0.0,
            invuln_t: 1.2,
            barrier_t: 0.0,
            rapid_level: 0,
            weapon,
            fire_cd: 0.0,
            lives,
            run_phase: 0.0,
            muzzle_t: 0.0,
            hit_flash: 0.0,
        }
    }

    fn make_boss(def: &StageDef) -> BossState {
        BossState {
            kind: def.boss_kind,
            active: false,
            x: def.boss_x,
            y: def.boss_y,
            hp: def.boss_hp,
            max_hp: def.boss_hp,
            fire_cd: 1.0,
            cannon_phase: 0.0,
            hit_flash: 0.0,
            muzzle_t: 0.0,
            dying_t: 0.0,
            dead: false,
            death_bursts: 0,
        }
    }

    fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    fn rebuild_stage_entities(&mut self) {
        self.bullets.clear();
        self.enemies.clear();
        self.pods.clear();
        self.pickups.clear();
        self.bridges.clear();
        self.triggered_bridge_groups.clear();
        self.bridge_group_timers.clear();
        self.explosions.clear();
        self.popups.clear();

        let enemy_spawns = self.def.enemies.clone();
        for sp in enemy_spawns {
            let id = self.alloc_id();
            let fire_cd = 0.9 + self.rand_f32() * 0.9;
            let phase = self.rand_f32() * 6.28;
            self.enemies.push(EnemyEnt {
                id,
                kind: sp.kind,
                x: sp.x,
                y: sp.y,
                base_y: sp.y,
                vx: 0.0,
                vy: 0.0,
                hp: sp.hp,
                max_hp: sp.hp,
                fire_cd,
                hit_flash: 0.0,
                facing: -1.0,
                alive: true,
                phase,
                muzzle_t: 0.0,
            });
        }

        let pod_spawns = self.def.pods.clone();
        for ps in pod_spawns {
            let id = self.alloc_id();
            self.pods.push(PodEnt {
                id,
                trigger_x: ps.trigger_x,
                trigger_y: ps.trigger_y,
                x: ps.trigger_x,
                y: ps.trigger_y,
                base_y: ps.trigger_y,
                vx: -175.0,
                pickup: ps.pickup,
                spawned: false,
                alive: true,
                hp: 16.0,
                hit_flash: 0.0,
                phase: 0.0,
            });
        }

        for (i, plat) in self.def.platforms.iter().enumerate() {
            if plat.kind == PlatformKind::ExplodingBridge {
                self.bridges.push(BridgeSeg {
                    plat_idx: i,
                    group: plat.bridge_group.unwrap_or(0),
                    seg: plat.bridge_seg,
                    state: BridgeState::Intact,
                });
            }
        }

        if self.def.is_vertical {
            self.cam_x = 0.0;
            self.cam_y = (self.def.world_h - DESIGN_H).max(0.0);
            self.min_cam_y = self.cam_y;
            self.max_cam_x = 0.0;
        } else {
            self.cam_x = 0.0;
            self.cam_y = 0.0;
            self.max_cam_x = 0.0;
            self.min_cam_y = 0.0;
        }
    }

    pub fn select_stage(&mut self, idx: usize) {
        let idx = idx.min(TOTAL_STAGES - 1);
        self.save.selected_stage = idx;
        self.stage_idx = idx;
        self.dirty_save = true;
    }

    pub fn set_thirty_lives(&mut self, enabled: bool) {
        self.save.thirty_lives = enabled;
        self.dirty_save = true;
    }

    pub fn toggle_auto_fire(&mut self) {
        self.save.auto_fire = !self.save.auto_fire;
        self.dirty_save = true;
    }

    pub fn start_stage(&mut self, idx: usize) {
        let idx = idx.min(TOTAL_STAGES - 1);
        self.save.selected_stage = idx;
        self.stage_idx = idx;
        self.def = stage_def(idx);
        let lives = if self.save.thirty_lives { 30 } else { 3 };
        self.hero = Self::make_hero(&self.def, lives, ContraWeapon::Rifle);
        self.boss = Self::make_boss(&self.def);
        self.score = 0;
        self.time = 0.0;
        self.hitstop_t = 0.0;
        self.screen_shake = 0.0;
        self.paused = false;
        self.qa_showcase_freeze = false;
        self.outcome = ContraOutcome::Playing;
        self.screen = ContraScreen::Playing;
        self.rebuild_stage_entities();
        self.dirty_save = true;
    }

    pub fn back_to_title(&mut self) {
        self.screen = ContraScreen::Title;
        self.paused = false;
        self.outcome = ContraOutcome::Playing;
        self.qa_showcase_freeze = false;
    }

    pub fn toggle_pause(&mut self) {
        if self.screen == ContraScreen::Playing && self.outcome == ContraOutcome::Playing {
            self.paused = !self.paused;
        }
    }

    pub fn next_stage(&mut self) {
        let next = (self.stage_idx + 1).min(TOTAL_STAGES - 1);
        self.start_stage(next);
    }

    pub fn stage_progress(&self) -> f32 {
        if self.def.is_vertical {
            let start = self.def.world_h - 190.0;
            let goal = 450.0;
            ((start - self.hero.y) / (start - goal)).clamp(0.0, 1.0)
        } else {
            let goal = (self.def.boss_x - 320.0).max(1.0);
            (self.hero.x / goal).clamp(0.0, 1.0)
        }
    }

    pub fn is_boss_zone(&self) -> bool {
        if self.boss.active || self.boss.dead {
            return true;
        }
        if self.def.is_vertical {
            self.cam_y <= 60.0
        } else {
            self.cam_x >= (self.def.world_w - DESIGN_W - 220.0).max(0.0)
        }
    }

    #[allow(dead_code)]
    fn platform_solid_at(&self, plat_idx: usize) -> bool {
        let p = &self.def.platforms[plat_idx];
        if p.kind == PlatformKind::Water {
            return false;
        }
        if p.kind == PlatformKind::ExplodingBridge {
            if let Some(b) = self.bridges.iter().find(|b| b.plat_idx == plat_idx) {
                return b.state != BridgeState::Collapsed;
            }
        }
        true
    }

    pub fn trigger_bridge_group(&mut self, group: u8) {
        if !self.triggered_bridge_groups.contains(&group) {
            self.triggered_bridge_groups.push(group);
            self.bridge_group_timers.push((group, 0.25, 0));
        }
    }

    pub fn step(&mut self, dt_raw: f32, input: ContraInput) {
        if self.screen != ContraScreen::Playing || self.paused || self.qa_showcase_freeze {
            return;
        }
        if self.outcome != ContraOutcome::Playing {
            return;
        }
        let dt = dt_raw.clamp(0.0, 0.05);
        self.time += dt;

        // Ambient decay
        if self.screen_shake > 0.0 {
            self.screen_shake = (self.screen_shake - dt * 28.0).max(0.0);
        }
        if self.hitstop_t > 0.0 {
            self.hitstop_t = (self.hitstop_t - dt).max(0.0);
            self.update_fx(dt * 0.45);
            return;
        }

        // Handle boss death sequence
        if self.boss.dying_t > 0.0 {
            self.update_boss_death(dt);
            self.update_fx(dt);
            return;
        }

        self.update_hero(dt, input);
        self.update_bridges(dt);
        self.update_pods(dt);
        self.update_pickups(dt);
        self.update_enemies(dt);
        self.update_boss(dt);
        self.update_bullets(dt);
        self.update_camera(dt);
        self.update_fx(dt);
    }

    fn update_hero(&mut self, dt: f32, input: ContraInput) {
        let h = &mut self.hero;
        if h.invuln_t > 0.0 {
            h.invuln_t = (h.invuln_t - dt).max(0.0);
        }
        if h.barrier_t > 0.0 {
            h.barrier_t = (h.barrier_t - dt).max(0.0);
        }
        if h.fire_cd > 0.0 {
            h.fire_cd = (h.fire_cd - dt).max(0.0);
        }
        if h.drop_through_t > 0.0 {
            h.drop_through_t = (h.drop_through_t - dt).max(0.0);
        }
        if h.muzzle_t > 0.0 {
            h.muzzle_t = (h.muzzle_t - dt).max(0.0);
        }
        if h.hit_flash > 0.0 {
            h.hit_flash = (h.hit_flash - dt * 5.0).max(0.0);
        }

        let mx = input.move_x.clamp(-1.0, 1.0);
        let my = input.move_y.clamp(-1.0, 1.0);

        if mx.abs() > 0.15 {
            h.facing = if mx > 0.0 { 1.0 } else { -1.0 };
        }

        // Prone only on ground when holding down & not moving briskly
        h.prone = h.grounded && my > 0.55 && mx.abs() < 0.35;

        // 8-direction aiming vector
        let mut ax = if input.aim_dx.abs() > 0.1 || input.aim_dy.abs() > 0.1 {
            input.aim_dx
        } else if mx.abs() > 0.18 || my.abs() > 0.18 {
            mx
        } else {
            h.facing
        };
        let mut ay = if input.aim_dx.abs() > 0.1 || input.aim_dy.abs() > 0.1 {
            input.aim_dy
        } else {
            my
        };
        // On ground, cannot aim straight down unless prone-forward
        if h.grounded && ay > 0.45 {
            if ax.abs() < 0.25 {
                ax = h.facing;
                ay = 0.0;
            }
        }
        let mag = (ax * ax + ay * ay).sqrt().max(0.001);
        // Snap cleanly to 8 directions for authentic Contra feel
        let ang = (ay / mag).atan2(ax / mag);
        let snapped = (ang / (std::f32::consts::FRAC_PI_4)).round() * std::f32::consts::FRAC_PI_4;
        h.aim_x = snapped.cos();
        h.aim_y = snapped.sin();

        // Horizontal movement
        let speed_mul = if h.in_water {
            0.72
        } else if h.prone {
            0.0
        } else {
            1.0
        };
        h.vx = if mx.abs() > 0.12 {
            mx * HERO_SPEED * speed_mul
        } else {
            0.0
        };
        if h.vx.abs() > 20.0 && h.grounded {
            h.run_phase += dt * 11.5;
        }

        // Drop through one-way platform
        if (input.drop_pressed || (input.jump_pressed && my > 0.55)) && h.grounded && h.on_one_way {
            h.drop_through_t = 0.26;
            h.grounded = false;
            h.on_one_way = false;
            h.y += 6.0;
            h.vy = 140.0;
        } else if input.jump_pressed && (h.grounded || h.coyote_t > 0.0) {
            h.vy = JUMP_VEL;
            h.grounded = false;
            h.on_one_way = false;
            h.coyote_t = 0.0;
            h.jumping = true;
            h.prone = false;
        }

        if h.grounded {
            h.coyote_t = 0.11;
            h.jumping = false;
            h.somersault_angle = 0.0;
        } else {
            h.coyote_t = (h.coyote_t - dt).max(0.0);
            if h.jumping {
                h.somersault_angle += dt * 11.5 * h.facing;
            }
        }

        // Gravity
        h.vy = (h.vy + GRAVITY * dt).min(980.0);
        let prev_y = h.y;
        h.x += h.vx * dt;
        h.y += h.vy * dt;

        // Horizontal clamp to camera & world
        let min_x = (self.cam_x + 36.0).max(36.0);
        let max_x = if self.boss.active && !self.def.is_vertical {
            (self.def.boss_x - 165.0).min(self.cam_x + DESIGN_W - 140.0)
        } else {
            (self.cam_x + DESIGN_W - 44.0).min(self.def.world_w - 44.0)
        };
        h.x = h.x.clamp(min_x, max_x.max(min_x));

        // Platform landing & water detection
        let mut landed = false;
        let mut landed_one_way = false;
        let mut in_water = false;
        let mut touch_bridge: Option<u8> = None;

        for i in 0..self.def.platforms.len() {
            let p = &self.def.platforms[i];
            if p.kind == PlatformKind::Water {
                if h.x + HERO_HALF_W > p.x && h.x - HERO_HALF_W < p.x + p.w && h.y > p.y + 4.0 {
                    in_water = true;
                    if h.y >= p.y + 34.0 && h.vy >= 0.0 {
                        h.y = p.y + 34.0;
                        h.vy = 0.0;
                        landed = true;
                        landed_one_way = false;
                    }
                }
                continue;
            }
            if p.kind == PlatformKind::ExplodingBridge {
                if let Some(b) = self.bridges.iter().find(|b| b.plat_idx == i) {
                    if b.state == BridgeState::Collapsed {
                        continue;
                    }
                }
            }
            let overlap_x = h.x + HERO_HALF_W > p.x && h.x - HERO_HALF_W < p.x + p.w;
            if !overlap_x {
                continue;
            }
            if p.kind == PlatformKind::OneWay && h.drop_through_t > 0.0 {
                continue;
            }
            if h.vy >= 0.0 && prev_y <= p.y + 18.0 && h.y >= p.y {
                h.y = p.y;
                h.vy = 0.0;
                landed = true;
                landed_one_way = p.kind == PlatformKind::OneWay;
                if p.kind == PlatformKind::ExplodingBridge {
                    touch_bridge = p.bridge_group;
                }
                break;
            }
        }
        h.grounded = landed;
        h.on_one_way = landed_one_way;
        h.in_water = in_water;

        if let Some(group) = touch_bridge {
            self.trigger_bridge_group(group);
        }

        // Fall into bottomless pit
        let pit_y = self.cam_y + DESIGN_H + 100.0;
        if self.hero.y > pit_y {
            self.kill_hero(true);
        }

        // Weapon firing
        let want_fire = input.fire || self.save.auto_fire;
        if want_fire && self.hero.fire_cd <= 0.0 {
            self.fire_hero_weapon();
        }
    }

    pub fn fire_hero_weapon(&mut self) {
        let w = self.hero.weapon;
        let rapid_mul = match self.hero.rapid_level {
            0 => 1.0,
            1 => 0.78,
            _ => 0.64,
        };
        self.hero.fire_cd = w.base_interval() * rapid_mul;
        self.hero.muzzle_t = 0.09;

        let (mx, my) = self.hero.muzzle_pos();
        let base_angle = self.hero.aim_y.atan2(self.hero.aim_x);
        let speed = w.bullet_speed();
        let dmg = w.damage();

        match w {
            ContraWeapon::Spread => {
                // Iconic 5-way fan!
                let offsets = [-0.42_f32, -0.21, 0.0, 0.21, 0.42];
                for off in offsets {
                    let a = base_angle + off;
                    self.bullets.push(BulletEnt {
                        owner: BulletOwner::Player,
                        x: mx,
                        y: my,
                        vx: a.cos() * speed,
                        vy: a.sin() * speed,
                        weapon: w,
                        radius: 13.0,
                        damage: dmg,
                        life: 1.4,
                        age: 0.0,
                        pierce: 1,
                        spiral_phase: 0.0,
                        is_crit: false,
                    });
                }
            }
            ContraWeapon::Laser => {
                self.bullets.push(BulletEnt {
                    owner: BulletOwner::Player,
                    x: mx,
                    y: my,
                    vx: base_angle.cos() * speed,
                    vy: base_angle.sin() * speed,
                    weapon: w,
                    radius: 11.0,
                    damage: dmg,
                    life: 1.25,
                    age: 0.0,
                    pierce: 4,
                    spiral_phase: 0.0,
                    is_crit: true,
                });
            }
            ContraWeapon::Fireball => {
                self.bullets.push(BulletEnt {
                    owner: BulletOwner::Player,
                    x: mx,
                    y: my,
                    vx: base_angle.cos() * speed,
                    vy: base_angle.sin() * speed,
                    weapon: w,
                    radius: 16.0,
                    damage: dmg,
                    life: 1.8,
                    age: 0.0,
                    pierce: 2,
                    spiral_phase: self.time * 12.0,
                    is_crit: false,
                });
            }
            _ => {
                self.bullets.push(BulletEnt {
                    owner: BulletOwner::Player,
                    x: mx,
                    y: my,
                    vx: base_angle.cos() * speed,
                    vy: base_angle.sin() * speed,
                    weapon: w,
                    radius: if w == ContraWeapon::Machine { 10.0 } else { 8.0 },
                    damage: dmg,
                    life: 1.4,
                    age: 0.0,
                    pierce: 1,
                    spiral_phase: 0.0,
                    is_crit: false,
                });
            }
        }
    }

    fn update_bridges(&mut self, dt: f32) {
        let mut active_timers = Vec::new();
        for (grp, mut timer, mut next_seg) in self.bridge_group_timers.drain(..) {
            timer -= dt;
            if timer <= 0.0 {
                timer = 0.30;
                let mut found = false;
                for b in &mut self.bridges {
                    if b.group == grp && b.seg == next_seg && b.state == BridgeState::Intact {
                        b.state = BridgeState::Detonating(0.28);
                        found = true;
                    }
                }
                if found {
                    next_seg += 1;
                    active_timers.push((grp, timer, next_seg));
                }
            } else {
                active_timers.push((grp, timer, next_seg));
            }
        }
        self.bridge_group_timers = active_timers;

        let mut blast_coords = Vec::new();
        for b in &mut self.bridges {
            if let BridgeState::Detonating(rem) = &mut b.state {
                *rem -= dt;
                if *rem <= 0.0 {
                    b.state = BridgeState::Collapsed;
                    let p = &self.def.platforms[b.plat_idx];
                    blast_coords.push((p.x + p.w * 0.5, p.y + 10.0));
                }
            }
        }
        for (bx, by) in blast_coords {
            self.spawn_explosion(bx, by, 78.0, ExplosionKind::BridgePlank);
            self.spawn_explosion(bx + 12.0, by - 8.0, 56.0, ExplosionKind::Fire);
            self.screen_shake = self.screen_shake.max(10.0);
        }
    }

    fn update_pods(&mut self, dt: f32) {
        for pod in &mut self.pods {
            if !pod.alive {
                continue;
            }
            if !pod.spawned {
                let near = if self.def.is_vertical {
                    self.hero.y <= pod.trigger_y + 380.0
                } else {
                    self.hero.x >= pod.trigger_x - 240.0
                };
                if near {
                    pod.spawned = true;
                    pod.x = self.cam_x + DESIGN_W + 70.0;
                    pod.y = pod.trigger_y;
                    pod.base_y = pod.trigger_y;
                }
                continue;
            }
            pod.phase += dt * 4.5;
            pod.x += pod.vx * dt;
            pod.y = pod.base_y + pod.phase.sin() * 44.0;
            if pod.hit_flash > 0.0 {
                pod.hit_flash = (pod.hit_flash - dt * 6.0).max(0.0);
            }
            if pod.x < self.cam_x - 160.0 {
                pod.alive = false;
            }
        }
    }

    fn update_pickups(&mut self, dt: f32) {
        let mut collected: Vec<(PickupKind, f32, f32)> = Vec::new();
        for pk in &mut self.pickups {
            if !pk.alive {
                continue;
            }
            pk.life -= dt;
            if pk.life <= 0.0 {
                pk.alive = false;
                continue;
            }
            pk.vy = (pk.vy + GRAVITY * 0.65 * dt).min(520.0);
            pk.x += pk.vx * dt;
            pk.y += pk.vy * dt;
            // Bounce once on ground platforms
            for i in 0..self.def.platforms.len() {
                let p = &self.def.platforms[i];
                let solid = if p.kind == PlatformKind::Water {
                    false
                } else if p.kind == PlatformKind::ExplodingBridge {
                    self.bridges
                        .iter()
                        .find(|b| b.plat_idx == i)
                        .map(|b| b.state != BridgeState::Collapsed)
                        .unwrap_or(true)
                } else {
                    true
                };
                if solid
                    && pk.x > p.x
                    && pk.x < p.x + p.w
                    && pk.vy > 0.0
                    && pk.y >= p.y - 16.0
                    && pk.y <= p.y + 20.0
                {
                    pk.y = p.y - 16.0;
                    pk.vy = -pk.vy * 0.35;
                    pk.vx *= 0.65;
                    break;
                }
            }
            // Collect by hero
            let dx = pk.x - self.hero.x;
            let dy = pk.y - self.hero.center_y();
            if dx * dx + dy * dy < 52.0 * 52.0 {
                pk.alive = false;
                collected.push((pk.kind, pk.x, pk.y));
            }
        }
        for (kind, x, y) in collected {
            self.apply_pickup(kind, x, y);
        }
    }

    fn apply_pickup(&mut self, kind: PickupKind, x: f32, y: f32) {
        self.add_score(500);
        match kind {
            PickupKind::Spread => self.hero.weapon = ContraWeapon::Spread,
            PickupKind::Machine => self.hero.weapon = ContraWeapon::Machine,
            PickupKind::Laser => self.hero.weapon = ContraWeapon::Laser,
            PickupKind::Fireball => self.hero.weapon = ContraWeapon::Fireball,
            PickupKind::Rapid => self.hero.rapid_level = (self.hero.rapid_level + 1).min(2),
            PickupKind::Barrier => self.hero.barrier_t = 12.0,
        }
        self.spawn_popup(x, y - 28.0, kind.name().to_string(), [255, 224, 96], true);
    }

    fn update_enemies(&mut self, dt: f32) {
        let hx = self.hero.x;
        let hy = self.hero.center_y();
        let mut enemy_shots: Vec<(f32, f32, f32, f32, f32)> = Vec::new();

        for e in &mut self.enemies {
            if !e.alive {
                continue;
            }
            if e.hit_flash > 0.0 {
                e.hit_flash = (e.hit_flash - dt * 6.0).max(0.0);
            }
            if e.muzzle_t > 0.0 {
                e.muzzle_t = (e.muzzle_t - dt).max(0.0);
            }
            let in_view = e.x > self.cam_x - 160.0
                && e.x < self.cam_x + DESIGN_W + 220.0
                && e.y > self.cam_y - 160.0
                && e.y < self.cam_y + DESIGN_H + 160.0;
            if !in_view {
                continue;
            }
            e.facing = if hx < e.x { -1.0 } else { 1.0 };
            e.phase += dt * 4.0;

            match e.kind {
                EnemyKind::Runner => {
                    e.vx = e.facing * 125.0;
                    e.x += e.vx * dt;
                }
                EnemyKind::Flier => {
                    e.x -= 130.0 * dt;
                    e.y = e.base_y + e.phase.sin() * 38.0;
                }
                EnemyKind::AlienBug => {
                    e.x += e.facing * 95.0 * dt;
                }
                EnemyKind::Sniper | EnemyKind::Turret => {}
            }

            e.fire_cd -= dt;
            if e.fire_cd <= 0.0 {
                e.fire_cd = match e.kind {
                    EnemyKind::Turret => 1.55,
                    EnemyKind::Sniper => 1.9,
                    EnemyKind::Flier => 2.2,
                    _ => 2.45,
                };
                e.muzzle_t = 0.14;
                let ey = e.y - if e.kind == EnemyKind::Turret { 48.0 } else { 52.0 };
                let dx = hx - e.x;
                let dy = hy - ey;
                let mag = (dx * dx + dy * dy).sqrt().max(1.0);
                let spd = if e.kind == EnemyKind::Turret { 340.0 } else { 290.0 };
                enemy_shots.push((e.x + e.facing * 26.0, ey, dx / mag * spd, dy / mag * spd, 8.0));
            }
        }

        for (x, y, vx, vy, r) in enemy_shots {
            self.bullets.push(BulletEnt {
                owner: BulletOwner::Enemy,
                x,
                y,
                vx,
                vy,
                weapon: ContraWeapon::Rifle,
                radius: r,
                damage: 1.0,
                life: 3.4,
                age: 0.0,
                pierce: 1,
                spiral_phase: 0.0,
                is_crit: false,
            });
        }
    }

    fn update_boss(&mut self, dt: f32) {
        if self.boss.dead {
            return;
        }
        if !self.boss.active && self.is_boss_zone() {
            self.boss.active = true;
            self.boss.fire_cd = 1.1;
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
        self.boss.cannon_phase += dt * 1.4;
        self.boss.fire_cd -= dt;

        // Slight menacing bob for mobile bosses
        if matches!(
            self.boss.kind,
            BossKind::HoverShip | BossKind::TwinClawAlien | BossKind::RedFalconHeart
        ) {
            self.boss.y = self.def.boss_y + (self.boss.cannon_phase * 1.2).sin() * 48.0;
        }

        if self.boss.fire_cd <= 0.0 {
            self.boss.muzzle_t = 0.22;
            let rage = if self.boss.hp < self.boss.max_hp * 0.45 {
                0.76
            } else {
                1.0
            };
            self.boss.fire_cd = 1.35 * rage;
            let bx = self.boss.x - 135.0;
            let by_top = self.boss.y - 36.0;
            let by_bot = self.boss.y + 8.0;
            // Dual cannon horizontal volley + aimed orb
            for y in [by_top, by_bot] {
                let jitter_y = (self.rand_f32() - 0.5) * 45.0;
                self.bullets.push(BulletEnt {
                    owner: BulletOwner::Enemy,
                    x: bx,
                    y,
                    vx: -430.0,
                    vy: jitter_y,
                    weapon: ContraWeapon::Rifle,
                    radius: 10.0,
                    damage: 1.0,
                    life: 3.5,
                    age: 0.0,
                    pierce: 1,
                    spiral_phase: 0.0,
                    is_crit: false,
                });
            }
            // Aimed glowing crimson energy orb
            let dx = self.hero.x - bx;
            let dy = self.hero.center_y() - (self.boss.y + 42.0);
            let mag = (dx * dx + dy * dy).sqrt().max(1.0);
            self.bullets.push(BulletEnt {
                owner: BulletOwner::Enemy,
                x: bx,
                y: self.boss.y + 42.0,
                vx: dx / mag * 320.0,
                vy: dy / mag * 320.0,
                weapon: ContraWeapon::Spread,
                radius: 13.0,
                damage: 1.0,
                life: 4.0,
                age: 0.0,
                pierce: 1,
                spiral_phase: 0.0,
                is_crit: false,
            });
        }
    }

    fn update_boss_death(&mut self, dt: f32) {
        self.boss.dying_t += dt;
        self.screen_shake = 14.0;
        let expected = (self.boss.dying_t / 0.16) as u32;
        while self.boss.death_bursts < expected {
            self.boss.death_bursts += 1;
            let ox = (self.rand_f32() - 0.5) * 210.0;
            let oy = (self.rand_f32() - 0.5) * 220.0;
            let rad = 68.0 + self.rand_f32() * 58.0;
            self.spawn_explosion(
                self.boss.x + ox,
                self.boss.y + oy,
                rad,
                ExplosionKind::Fire,
            );
        }
        if self.boss.dying_t >= 1.65 {
            self.boss.dead = true;
            self.boss.dying_t = 0.0;
            self.add_score(5000 + self.stage_idx as u64 * 1000);
            self.save.cleared[self.stage_idx] = true;
            self.dirty_save = true;
            self.outcome = if self.stage_idx + 1 >= TOTAL_STAGES {
                ContraOutcome::CampaignVictory
            } else {
                ContraOutcome::StageClear
            };
        }
    }

    fn update_bullets(&mut self, dt: f32) {
        let mut kill_enemy_ids: Vec<(u32, f32, f32, u64)> = Vec::new();
        let mut kill_pod_ids: Vec<(f32, f32, PickupKind)> = Vec::new();
        let mut boss_hits: Vec<(f32, f32, f32, bool)> = Vec::new();
        let mut hero_hit = false;

        let cam_x = self.cam_x;
        let cam_y = self.cam_y;
        let hx = self.hero.x;
        let hh = self.hero.hitbox_height();
        let hy = self.hero.y - hh * 0.5;

        for b in &mut self.bullets {
            b.age += dt;
            b.life -= dt;
            if b.weapon == ContraWeapon::Fireball && b.owner == BulletOwner::Player {
                b.spiral_phase += dt * 18.0;
                let perp_x = -b.vy / 580.0;
                let perp_y = b.vx / 580.0;
                b.x += b.vx * dt + perp_x * (b.spiral_phase.cos() * 170.0 * dt);
                b.y += b.vy * dt + perp_y * (b.spiral_phase.cos() * 170.0 * dt);
            } else {
                b.x += b.vx * dt;
                b.y += b.vy * dt;
            }
            if b.x < cam_x - 100.0
                || b.x > cam_x + DESIGN_W + 120.0
                || b.y < cam_y - 100.0
                || b.y > cam_y + DESIGN_H + 120.0
            {
                b.life = 0.0;
                continue;
            }

            if b.owner == BulletOwner::Enemy {
                if (b.x - hx).abs() < HERO_HALF_W + b.radius * 0.65
                    && (b.y - hy).abs() < hh * 0.45 + b.radius * 0.65
                {
                    b.life = 0.0;
                    hero_hit = true;
                }
                continue;
            }

            // Player bullets vs Enemies
            for e in &mut self.enemies {
                if !e.alive || b.life <= 0.0 {
                    continue;
                }
                let ey = e.y - 42.0;
                if (b.x - e.x).abs() < 36.0 + b.radius && (b.y - ey).abs() < 46.0 + b.radius {
                    e.hp -= b.damage;
                    e.hit_flash = 1.0;
                    b.pierce = b.pierce.saturating_sub(1);
                    if b.pierce == 0 {
                        b.life = 0.0;
                    }
                    if e.hp <= 0.0 {
                        e.alive = false;
                        let pts = match e.kind {
                            EnemyKind::Turret => 350,
                            EnemyKind::Flier | EnemyKind::AlienBug => 250,
                            _ => 150,
                        };
                        kill_enemy_ids.push((e.id, e.x, ey, pts));
                    }
                }
            }

            // Player bullets vs Flying Winged Pods
            for pod in &mut self.pods {
                if !pod.alive || !pod.spawned || b.life <= 0.0 {
                    continue;
                }
                if (b.x - pod.x).abs() < 52.0 + b.radius && (b.y - pod.y).abs() < 36.0 + b.radius {
                    pod.hp -= b.damage;
                    pod.hit_flash = 1.0;
                    b.life = 0.0;
                    if pod.hp <= 0.0 {
                        pod.alive = false;
                        kill_pod_ids.push((pod.x, pod.y, pod.pickup));
                    }
                }
            }

            // Player bullets vs Boss glowing weak-point core
            if self.boss.active && !self.boss.dead && self.boss.dying_t <= 0.0 && b.life > 0.0 {
                let core_x = self.boss.x - 10.0;
                let core_y = self.boss.y + 72.0;
                let dx_core = b.x - core_x;
                let dy_core = b.y - core_y;
                if dx_core * dx_core + dy_core * dy_core < 118.0 * 118.0 {
                    let crit = dx_core * dx_core + dy_core * dy_core < 78.0 * 78.0;
                    let dmg = if crit { b.damage * 1.45 } else { b.damage };
                    b.life = 0.0;
                    boss_hits.push((b.x, b.y, dmg, crit));
                }
            }
        }

        self.bullets.retain(|b| b.life > 0.0);

        for (_, x, y, pts) in kill_enemy_ids {
            self.add_score(pts);
            self.spawn_explosion(x, y, 52.0, ExplosionKind::Fire);
            self.screen_shake = self.screen_shake.max(4.5);
        }

        for (x, y, pickup) in kill_pod_ids {
            self.add_score(400);
            self.spawn_explosion(x, y, 48.0, ExplosionKind::Sparks);
            self.pickups.push(PickupEnt {
                x,
                y,
                vx: -40.0,
                vy: -240.0,
                kind: pickup,
                life: 14.0,
                alive: true,
            });
        }

        for (x, y, dmg, crit) in boss_hits {
            self.damage_boss(x, y, dmg, crit);
        }

        if hero_hit {
            self.kill_hero(false);
        }
    }

    pub fn damage_boss(&mut self, x: f32, y: f32, dmg: f32, crit: bool) {
        if !self.boss.active || self.boss.dead || self.boss.dying_t > 0.0 {
            return;
        }
        self.boss.hp = (self.boss.hp - dmg).max(0.0);
        self.boss.hit_flash = 1.0;
        self.spawn_explosion(x, y, if crit { 42.0 } else { 28.0 }, ExplosionKind::PlasmaHit);
        if crit {
            self.spawn_popup(
                x - 24.0,
                y - 26.0,
                format!("弱点暴击! -{}", dmg.round() as i32),
                [255, 224, 96],
                true,
            );
            self.screen_shake = self.screen_shake.max(5.0);
        } else {
            self.spawn_popup(x, y - 16.0, format!("-{}", dmg.round() as i32), [255, 168, 92], false);
        }
        if self.boss.hp <= 0.0 {
            self.boss.dying_t = 0.01;
            self.boss.death_bursts = 0;
            self.hitstop_t = 0.14;
            self.screen_shake = 18.0;
        }
    }

    fn kill_hero(&mut self, fell_in_pit: bool) {
        if !fell_in_pit && (self.hero.invuln_t > 0.0 || self.hero.barrier_t > 0.0) {
            return;
        }
        self.spawn_explosion(self.hero.x, self.hero.center_y(), 64.0, ExplosionKind::Fire);
        self.screen_shake = 12.0;
        if self.hero.lives <= 1 {
            self.hero.lives = 0;
            self.outcome = ContraOutcome::GameOver;
            return;
        }
        self.hero.lives -= 1;
        self.hero.invuln_t = 2.4;
        self.hero.hit_flash = 1.0;
        if fell_in_pit {
            self.hero.x = (self.cam_x + 180.0).max(120.0);
            self.hero.y = self.cam_y + 220.0;
            self.hero.vy = 0.0;
        }
    }

    fn update_camera(&mut self, dt: f32) {
        if self.def.is_vertical {
            let target_y = (self.hero.y - DESIGN_H * 0.56).clamp(0.0, self.min_cam_y);
            if target_y < self.min_cam_y {
                self.min_cam_y = target_y;
            }
            self.cam_y += (self.min_cam_y - self.cam_y) * (dt * 7.0).min(1.0);
        } else {
            let max_world = (self.def.world_w - DESIGN_W).max(0.0);
            let target_x = (self.hero.x - DESIGN_W * 0.34).clamp(0.0, max_world);
            if target_x > self.max_cam_x {
                self.max_cam_x = target_x;
            }
            self.cam_x += (self.max_cam_x - self.cam_x) * (dt * 6.5).min(1.0);
        }
    }

    fn spawn_explosion(&mut self, x: f32, y: f32, radius: f32, kind: ExplosionKind) {
        let seed = (self.rand_f32() * 10000.0) as u32;
        self.explosions.push(ExplosionFx {
            x,
            y,
            radius,
            age: 0.0,
            max_age: if kind == ExplosionKind::PlasmaHit { 0.24 } else { 0.52 },
            kind,
            seed,
        });
    }

    fn spawn_popup(&mut self, x: f32, y: f32, text: String, color: [u8; 3], crit: bool) {
        self.popups.push(PopupFx {
            x,
            y,
            vy: if crit { -58.0 } else { -42.0 },
            text,
            color,
            age: 0.0,
            max_age: if crit { 1.15 } else { 0.78 },
            crit,
        });
    }

    fn update_fx(&mut self, dt: f32) {
        for fx in &mut self.explosions {
            fx.age += dt;
        }
        self.explosions.retain(|fx| fx.age < fx.max_age);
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

    /// Deterministic showcase matching approved `design_contra_02_jungle.png`!
    pub fn qa_setup_jungle_showcase(&mut self) {
        self.start_stage(0);
        self.qa_showcase_freeze = true;
        self.score = 18_450;
        self.cam_x = 180.0;
        self.max_cam_x = 180.0;
        self.hero.x = 588.0;
        self.hero.y = 470.0;
        self.hero.grounded = true;
        self.hero.invuln_t = 0.0;
        self.hero.facing = 1.0;
        self.hero.aim_x = 0.90;
        self.hero.aim_y = -0.44;
        self.hero.weapon = ContraWeapon::Spread;
        self.hero.muzzle_t = 0.1;

        // 5-way blazing orange-white plasma Spread fan across the waterfall!
        self.bullets.clear();
        let fan: &[(f32, f32, f32, f32)] = &[
            (780.0, 228.0, 560.0, -450.0),
            (842.0, 258.0, 650.0, -330.0),
            (882.0, 298.0, 700.0, -195.0),
            (896.0, 344.0, 725.0, -70.0),
            (880.0, 390.0, 720.0, 65.0),
        ];
        for &(x, y, vx, vy) in fan {
            self.bullets.push(BulletEnt {
                owner: BulletOwner::Player,
                x,
                y,
                vx,
                vy,
                weapon: ContraWeapon::Spread,
                radius: 16.0,
                damage: 19.0,
                life: 1.0,
                age: 0.18,
                pierce: 1,
                spiral_phase: 0.0,
                is_crit: false,
            });
        }
        // Enemy turret incoming tracers
        for (x, y) in [(1060.0, 260.0), (1120.0, 232.0), (1095.0, 296.0)] {
            self.bullets.push(BulletEnt {
                owner: BulletOwner::Enemy,
                x,
                y,
                vx: -460.0,
                vy: 145.0,
                weapon: ContraWeapon::Rifle,
                radius: 8.0,
                damage: 1.0,
                life: 1.0,
                age: 0.15,
                pierce: 1,
                spiral_phase: 0.0,
                is_crit: false,
            });
        }

        // Flying winged pod overhead!
        if let Some(pod) = self.pods.first_mut() {
            pod.spawned = true;
            pod.alive = true;
            pod.x = 1098.0;
            pod.y = 148.0;
            pod.base_y = 148.0;
        }

        // Visible red troopers + right-cliff gatling turret!
        self.enemies.clear();
        let showcase_enemies = [
            (1, EnemyKind::Runner, 1210.0, 470.0, 22.0),
            (2, EnemyKind::Runner, 1480.0, 470.0, 22.0),
            (3, EnemyKind::Sniper, 1595.0, 470.0, 28.0),
            (4, EnemyKind::Turret, 1495.0, 340.0, 80.0),
        ];
        for (id, kind, x, y, hp) in showcase_enemies {
            self.enemies.push(EnemyEnt {
                id,
                kind,
                x,
                y,
                base_y: y,
                vx: 0.0,
                vy: 0.0,
                hp,
                max_hp: hp,
                fire_cd: 1.2,
                hit_flash: 0.0,
                facing: -1.0,
                alive: true,
                phase: 0.0,
                muzzle_t: if kind == EnemyKind::Turret || id == 1 { 0.14 } else { 0.0 },
            });
        }
        // Remove overlapping upper catwalk behind the turret perch so only one clean steel ledge shows!
        self.def.platforms.retain(|p| !(p.kind == PlatformKind::OneWay && p.x > 1450.0 && p.x < 1650.0));
        if let Some(p) = self.def.platforms.iter_mut().find(|p| p.kind == PlatformKind::OneWay && p.x > 1200.0 && p.x < 1400.0) {
            p.x = 1365.0;
            p.y = 340.0;
            p.w = 290.0;
        }

        // Dramatic detonating bridge planks (right ON the suspension bridge deck)!
        self.explosions.clear();
        self.spawn_explosion(928.0, 470.0, 88.0, ExplosionKind::BridgePlank);
        self.spawn_explosion(1126.0, 472.0, 76.0, ExplosionKind::BridgePlank);
        if let Some(b) = self.bridges.iter_mut().find(|b| b.seg == 2) {
            b.state = BridgeState::Detonating(0.14);
        }
        if let Some(b) = self.bridges.iter_mut().find(|b| b.seg == 4) {
            b.state = BridgeState::Detonating(0.20);
        }
    }

    /// Deterministic showcase matching approved `design_contra_03_boss.png`!
    pub fn qa_jump_to_boss(&mut self) {
        self.start_stage(0);
        self.qa_showcase_freeze = true;
        self.score = 42_800;
        self.cam_x = self.def.world_w - DESIGN_W;
        self.max_cam_x = self.cam_x;
        self.boss.active = true;
        self.boss.hp = self.boss.max_hp * 0.42;
        self.boss.x = self.def.world_w - 230.0;
        self.boss.y = 365.0;
        self.boss.muzzle_t = 0.22;

        // Airborne somersaulting hero firing S-Spread into glowing crimson core!
        self.hero.lives = 28;
        self.hero.invuln_t = 0.0;
        self.hero.x = self.cam_x + 480.0;
        self.hero.y = 292.0;
        self.hero.grounded = false;
        self.hero.jumping = true;
        self.hero.somersault_angle = -0.18;
        self.hero.facing = 1.0;
        self.hero.aim_x = 0.88;
        self.hero.aim_y = 0.47;
        self.hero.weapon = ContraWeapon::Spread;
        self.hero.muzzle_t = 0.1;

        self.enemies.clear();
        self.bullets.clear();
        let spread_orbs: &[(f32, f32)] = &[
            (self.cam_x + 690.0, 340.0),
            (self.cam_x + 775.0, 372.0),
            (self.cam_x + 860.0, 412.0),
            (self.cam_x + 960.0, 448.0),
            (self.cam_x + 735.0, 415.0),
            (self.cam_x + 845.0, 468.0),
            (self.cam_x + 955.0, 520.0),
        ];
        for &(x, y) in spread_orbs {
            self.bullets.push(BulletEnt {
                owner: BulletOwner::Player,
                x,
                y,
                vx: 680.0,
                vy: 300.0,
                weapon: ContraWeapon::Spread,
                radius: 14.0,
                damage: 45.0,
                life: 1.0,
                age: 0.2,
                pierce: 1,
                spiral_phase: 0.0,
                is_crit: true,
            });
        }
        // Boss dual cannon blasts
        for y in [296.0, 342.0] {
            self.bullets.push(BulletEnt {
                owner: BulletOwner::Enemy,
                x: self.cam_x + 820.0,
                y,
                vx: -460.0,
                vy: 0.0,
                weapon: ContraWeapon::Rifle,
                radius: 10.0,
                damage: 1.0,
                life: 1.0,
                age: 0.1,
                pierce: 1,
                spiral_phase: 0.0,
                is_crit: false,
            });
        }

        // Core impact explosions centered squarely inside the glowing crimson heart opening!
        self.explosions.clear();
        self.spawn_explosion(self.boss.x - 165.0, 412.0, 56.0, ExplosionKind::Fire);
        self.spawn_explosion(self.boss.x - 122.0, 456.0, 52.0, ExplosionKind::Fire);
        self.spawn_explosion(self.boss.x - 210.0, 448.0, 52.0, ExplosionKind::Fire);
        self.popups.clear();
        self.spawn_popup(self.boss.x - 295.0, 316.0, "弱点暴击! -45".to_string(), [255, 226, 98], true);
        self.spawn_popup(self.boss.x - 178.0, 388.0, "-38".to_string(), [255, 198, 112], false);
    }

    pub fn qa_force_stage_clear(&mut self) {
        self.screen = ContraScreen::Playing;
        self.paused = false;
        self.outcome = ContraOutcome::Playing;
        self.qa_showcase_freeze = false;
        self.boss.active = true;
        self.boss.hp = 1.0;
        self.damage_boss(self.boss.x, self.boss.y, 120.0, true);
        for _ in 0..45 {
            self.step(0.05, ContraInput::default());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_eight_stages_have_valid_boss_and_platforms() {
        for i in 0..TOTAL_STAGES {
            let d = stage_def(i);
            assert_eq!(d.index, i);
            assert!(!d.platforms.is_empty());
            assert!(!d.enemies.is_empty());
            assert!(d.boss_hp > 500.0);
        }
    }

    #[test]
    fn exploding_bridge_triggers_and_collapses() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        g.trigger_bridge_group(0);
        if let Some(b) = g.bridges.iter_mut().find(|b| b.group == 0 && b.seg == 0) {
            b.state = BridgeState::Detonating(0.15);
        }
        for _ in 0..10 {
            g.step(0.03, ContraInput::default());
        }
        let seg0 = g.bridges.iter().find(|b| b.group == 0 && b.seg == 0).unwrap();
        assert_eq!(seg0.state, BridgeState::Collapsed);
    }

    #[test]
    fn spread_laser_and_barrier_pickups_work() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        g.apply_pickup(PickupKind::Spread, 200.0, 200.0);
        assert_eq!(g.hero.weapon, ContraWeapon::Spread);
        g.bullets.clear();
        g.fire_hero_weapon();
        assert_eq!(g.bullets.len(), 5);

        g.apply_pickup(PickupKind::Laser, 200.0, 200.0);
        assert_eq!(g.hero.weapon, ContraWeapon::Laser);
        g.apply_pickup(PickupKind::Barrier, 200.0, 200.0);
        assert!(g.hero.barrier_t > 10.0);
    }

    #[test]
    fn prone_reduces_hitbox_and_drop_through_leaves_one_way() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        g.hero.x = 340.0;
        g.hero.y = 345.0;
        g.hero.grounded = true;
        g.hero.on_one_way = true;
        g.step(
            0.016,
            ContraInput {
                move_y: 1.0,
                ..Default::default()
            },
        );
        assert!(g.hero.prone);
        assert!(g.hero.hitbox_height() < HERO_STAND_H * 0.6);

        g.step(
            0.016,
            ContraInput {
                drop_pressed: true,
                ..Default::default()
            },
        );
        assert!(!g.hero.grounded);
        assert!(g.hero.y > 345.0);
    }

    #[test]
    fn boss_defeat_advances_to_stage_clear() {
        let mut g = ContraGame::new(ContraSave::default());
        g.qa_force_stage_clear();
        assert_eq!(g.outcome, ContraOutcome::StageClear);
        assert!(g.save.cleared[0]);
        assert!(g.score >= 5000);
    }
}
