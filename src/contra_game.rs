//! 《魂斗罗 · 铁血重制》实时横版/纵向卷轴动作射击核心模拟。

use serde::{Deserialize, Serialize};

use crate::contra_levels::{
    stage_def, BossKind, ContraWeapon, EnemyKind, PickupKind, PlatformKind, StageDef, DESIGN_H,
    DESIGN_W, TOTAL_STAGES,
};

const GRAVITY: f32 = 1620.0;
const HERO_SPEED: f32 = 315.0;
const JUMP_VEL: f32 = -755.0;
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

pub const RIG_SCALE: f32 = 1.04;
const RIBBON_SEG_LEN: f32 = 15.0;

#[inline]
pub fn exp_smooth(cur: f32, target: f32, speed: f32, dt: f32) -> f32 {
    cur + (target - cur) * (1.0 - (-speed * dt).exp())
}

#[derive(Clone, Copy, Debug, Default)]
pub struct HeroAnchors {
    pub hip: (f32, f32),
    pub neck: (f32, f32),
    pub shoulder: (f32, f32),
    pub ribbon_anchor: (f32, f32),
}

#[derive(Clone, Debug)]
pub struct DustFx {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub age: f32,
    pub max_age: f32,
    pub dir_x: f32,
}

#[derive(Clone, Debug)]
pub struct ShellFx {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub age: f32,
    pub max_age: f32,
}

#[derive(Clone, Debug)]
pub struct BubbleFx {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    pub age: f32,
    pub max_age: f32,
}

#[derive(Clone, Debug)]
pub struct AfterimageFx {
    pub x: f32,
    pub y: f32,
    pub angle_rad: f32,
    pub facing: f32,
    pub alpha: f32,
}

pub fn leg_fk_world(hip: (f32, f32), thigh_deg: f32, knee_deg: f32, s: f32, facing: f32) -> ((f32, f32), (f32, f32)) {
    let a1 = thigh_deg.to_radians();
    let knee = (hip.0 + a1.sin() * 34.0 * s * facing, hip.1 + a1.cos() * 34.0 * s);
    let a2 = (thigh_deg + knee_deg).to_radians();
    let ankle = (knee.0 + a2.sin() * 35.0 * s * facing, knee.1 + a2.cos() * 35.0 * s);
    (knee, ankle)
}

fn boot_lowest_dy(hip_dy: f32, thigh_deg: f32, knee_deg: f32, boot_deg: f32, s: f32) -> f32 {
    let (_, ankle) = leg_fk_world((0.0, hip_dy * s), thigh_deg, knee_deg, s, 1.0);
    let rad = boot_deg.to_radians();
    let sa = rad.sin();
    let ca = rad.cos();
    let y0 = ankle.1 + (-9.0 * sa + 12.0 * ca) * s;
    let y1 = ankle.1 + (22.0 * sa + 12.0 * ca) * s;
    y0.max(y1)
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
    pub jump_buf_t: f32,
    pub drop_through_t: f32,
    pub prone: bool,
    pub in_water: bool,
    pub diving: bool,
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
    // V3 Articulated 60fps Rig State
    pub hip_dy: f32,
    pub torso_deg: f32,     // + = lean back (CCW facing right), - = lean forward (CW)
    pub rifle_deg: f32,     // + = aim UP (CCW facing right), - = aim DOWN (CW)
    pub head_deg: f32,
    pub torso_sx: f32,
    pub torso_sy: f32,
    pub b_leg: [f32; 3],    // [thigh_deg, knee_deg, boot_deg]
    pub f_leg: [f32; 3],
    pub prone_blend: f32,
    pub skid_t: f32,
    pub antic_t: f32,
    pub squash_t: f32,
    pub recoil: f32,
    pub hit_knock_t: f32,
    pub prev_vx: f32,
    pub was_grounded: bool,
    pub last_step_idx: i32,
    pub ribbon: [[f32; 2]; 4],
    pub ribbon_prev: [[f32; 2]; 4],
    pub ribbon_max_drift: f32,
}

impl HeroState {
    pub fn hitbox_height(&self) -> f32 {
        if self.diving {
            20.0
        } else if self.prone {
            HERO_PRONE_H
        } else {
            HERO_STAND_H
        }
    }

    pub fn center_y(&self) -> f32 {
        if self.diving {
            self.y + 8.0 // safely below horizontal surface tracers!
        } else {
            self.y - self.hitbox_height() * 0.5
        }
    }

    pub fn anchors(&self) -> HeroAnchors {
        let s = RIG_SCALE;
        let f = self.facing;
        if self.prone_blend > 0.55 {
            let by = self.y - 12.0 * s;
            return HeroAnchors {
                hip: (self.x - 6.0 * s * f, by - 4.0 * s),
                neck: (self.x + 34.0 * s * f, by - 16.0 * s),
                shoulder: (self.x + 28.0 * s * f, by - 12.0 * s),
                ribbon_anchor: (self.x + 26.0 * s * f, by - 30.0 * s),
            };
        }
        let hip = (self.x, self.y + self.hip_dy * s);
        let tr = -self.torso_deg.to_radians();
        let tf_t = |lx: f32, ly: f32| -> (f32, f32) {
            (
                hip.0 + (lx * tr.cos() - ly * tr.sin()) * s * f,
                hip.1 + (lx * tr.sin() + ly * tr.cos()) * s,
            )
        };
        let neck = tf_t(4.0, -60.0 * self.torso_sy);
        let shoulder = tf_t(-4.0, -44.0 * self.torso_sy);
        let ribbon_anchor = if self.diving {
            (self.x - 4.0 * f, self.y - 30.0)
        } else {
            (neck.0 - 11.0 * s * f, neck.1 - 16.0 * s)
        };
        HeroAnchors {
            hip,
            neck,
            shoulder,
            ribbon_anchor,
        }
    }

    pub fn muzzle_pos(&self) -> (f32, f32) {
        if self.jumping && !self.grounded {
            return (self.x + self.aim_x * 46.0, self.y - 46.0 + self.aim_y * 36.0);
        }
        let anc = self.anchors();
        let aim_rad = self.aim_y.atan2(self.aim_x);
        (
            anc.shoulder.0 + aim_rad.cos() * 78.0,
            anc.shoulder.1 + aim_rad.sin() * 78.0,
        )
    }

    pub fn reset_ribbon(&mut self) {
        let anc = self.anchors().ribbon_anchor;
        for i in 0..4 {
            let nx = anc.0 - i as f32 * RIBBON_SEG_LEN * self.facing;
            let ny = anc.1 + i as f32 * 0.8;
            self.ribbon[i] = [nx, ny];
            self.ribbon_prev[i] = [nx, ny];
        }
    }

    pub fn step_ribbon(&mut self, wind_x: f32, wind_y: f32, dt: f32, time_s: f32) {
        let anc = self.anchors().ribbon_anchor;
        let dx_j = anc.0 - self.ribbon[0][0];
        let dy_j = anc.1 - self.ribbon[0][1];
        if dx_j * dx_j + dy_j * dy_j > 38.0 * 38.0 {
            for i in 0..4 {
                self.ribbon[i][0] += dx_j;
                self.ribbon[i][1] += dy_j;
                self.ribbon_prev[i][0] += dx_j;
                self.ribbon_prev[i][1] += dy_j;
            }
        }
        self.ribbon[0] = [anc.0, anc.1];
        self.ribbon_prev[0] = [anc.0, anc.1];
        let drag = if self.diving { 0.78 } else { 0.82 };
        for i in 1..4 {
            let vx = ((self.ribbon[i][0] - self.ribbon_prev[i][0]) * drag).clamp(-10.0, 10.0);
            let vy = ((self.ribbon[i][1] - self.ribbon_prev[i][1]) * drag).clamp(-10.0, 10.0);
            self.ribbon_prev[i] = self.ribbon[i];
            let freq = if self.diving { 6.0 } else { 14.0 };
            let amp = if self.diving { 0.45 } else { 1.35 };
            let flutter = (time_s * freq - i as f32 * 1.15).sin() * amp;
            self.ribbon[i][0] += vx + wind_x * dt * dt * 210.0;
            self.ribbon[i][1] += vy + (wind_y + flutter * 3.0) * dt * dt * 210.0;
            if self.diving {
                self.ribbon[i][1] = self.ribbon[i][1].clamp(anc.1 - 3.5, anc.1 + 3.5);
            }
        }
        // Strict root-to-tip projection -> 0.000 px segment length drift!
        self.ribbon[0] = [anc.0, anc.1];
        for i in 0..3 {
            let p0 = self.ribbon[i];
            let mut dx = self.ribbon[i + 1][0] - p0[0];
            let mut dy = self.ribbon[i + 1][1] - p0[1];
            let mut dist = (dx * dx + dy * dy).sqrt();
            if dist < 0.001 {
                dx = -self.facing;
                dy = 0.0;
                dist = 1.0;
            }
            let sc = RIBBON_SEG_LEN / dist;
            self.ribbon[i + 1][0] = p0[0] + dx * sc;
            self.ribbon[i + 1][1] = p0[1] + dy * sc;
        }
        for i in 0..3 {
            let dx = self.ribbon[i + 1][0] - self.ribbon[i][0];
            let dy = self.ribbon[i + 1][1] - self.ribbon[i][1];
            let err = ((dx * dx + dy * dy).sqrt() - RIBBON_SEG_LEN).abs();
            if err > self.ribbon_max_drift {
                self.ribbon_max_drift = err;
            }
        }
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
    pub kneeling: bool,
    pub recoil: f32,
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
    pub bridge_rebuild_t: f32,
    pub boss: BossState,
    pub explosions: Vec<ExplosionFx>,
    pub popups: Vec<PopupFx>,
    pub dusts: Vec<DustFx>,
    pub shells: Vec<ShellFx>,
    pub bubbles: Vec<BubbleFx>,
    pub afterimages: Vec<AfterimageFx>,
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
            bridge_rebuild_t: 0.0,
            boss,
            explosions: Vec::new(),
            popups: Vec::new(),
            dusts: Vec::new(),
            shells: Vec::new(),
            bubbles: Vec::new(),
            afterimages: Vec::new(),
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
        let mut h = HeroState {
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
            jump_buf_t: 0.0,
            drop_through_t: 0.0,
            prone: false,
            in_water: false,
            diving: false,
            jumping: false,
            somersault_angle: 0.0,
            invuln_t: 0.0,
            barrier_t: 0.0,
            rapid_level: 0,
            weapon,
            fire_cd: 0.0,
            lives,
            run_phase: 0.0,
            muzzle_t: 0.0,
            hit_flash: 0.0,
            hip_dy: -68.0,
            torso_deg: 0.0,
            rifle_deg: 0.0,
            head_deg: 0.0,
            torso_sx: 1.0,
            torso_sy: 1.0,
            b_leg: [-16.0, -8.0, 0.0],
            f_leg: [20.0, -12.0, 0.0],
            prone_blend: 0.0,
            skid_t: 0.0,
            antic_t: 0.0,
            squash_t: 0.0,
            recoil: 0.0,
            hit_knock_t: 0.0,
            prev_vx: 0.0,
            was_grounded: false,
            last_step_idx: 0,
            ribbon: [[0.0; 2]; 4],
            ribbon_prev: [[0.0; 2]; 4],
            ribbon_max_drift: 0.0,
        };
        h.reset_ribbon();
        h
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
        self.bridge_rebuild_t = 0.0;
        self.explosions.clear();
        self.popups.clear();
        self.dusts.clear();
        self.shells.clear();
        self.bubbles.clear();
        self.afterimages.clear();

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
                kneeling: sp.kind == EnemyKind::Sniper,
                recoil: 0.0,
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
        let carried_score = self.score;
        let carried_weapon = self.hero.weapon;
        let carried_rapid = self.hero.rapid_level;
        let min_lives = if self.save.thirty_lives { 3 } else { 3 };
        let carried_lives = (self.hero.lives.max(min_lives) + 1).min(30);
        self.save.selected_stage = next;
        self.stage_idx = next;
        self.def = stage_def(next);
        self.hero = Self::make_hero(&self.def, carried_lives, carried_weapon);
        self.hero.rapid_level = carried_rapid;
        self.boss = Self::make_boss(&self.def);
        self.score = carried_score;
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
            self.bridge_group_timers.push((group, 0.40, 0));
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
        if h.jump_buf_t > 0.0 {
            h.jump_buf_t = (h.jump_buf_t - dt).max(0.0);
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

        // Prone only on ground when holding down & not moving briskly; Diving in water!
        h.diving = h.in_water && my > 0.55;
        h.prone = h.grounded && !h.in_water && my > 0.55 && mx.abs() < 0.35;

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
        let speed_mul = if h.diving {
            0.0
        } else if h.in_water {
            0.72
        } else if h.prone {
            0.0
        } else {
            1.0
        };
        h.prev_vx = h.vx;
        h.vx = if mx.abs() > 0.12 {
            mx * HERO_SPEED * speed_mul
        } else {
            0.0
        };
        // Detect sudden brake skid when releasing brisk sprint
        if h.grounded && !h.in_water && !h.prone && h.prev_vx.abs() > 180.0 && h.vx.abs() < 20.0 {
            h.skid_t = 0.14;
        }
        if h.skid_t > 0.0 {
            h.skid_t = (h.skid_t - dt).max(0.0);
        }
        if h.antic_t > 0.0 {
            h.antic_t = (h.antic_t - dt).max(0.0);
        }
        if h.squash_t > 0.0 {
            h.squash_t = (h.squash_t - dt).max(0.0);
        }
        if h.hit_knock_t > 0.0 {
            h.hit_knock_t = (h.hit_knock_t - dt).max(0.0);
        }
        if h.vx.abs() > 20.0 && h.grounded {
            h.run_phase += dt * 14.8; // ~0.42s full 8-phase stride cycle!
        }

        // Drop through one-way platform (buffered jump prevents dropped run+jump inputs)
        // Only trigger drop-through when actually standing on a OneWay platform;
        // prone on solid ground or diving in water should always allow immediate jumping!
        let want_drop = h.grounded
            && h.on_one_way
            && (input.drop_pressed || (input.jump_pressed && my > 0.55 && mx.abs() < 0.45));
        if input.jump_pressed && !want_drop {
            h.jump_buf_t = 0.14;
        }
        if want_drop && h.grounded && h.on_one_way {
            h.drop_through_t = 0.26;
            h.jump_buf_t = 0.0;
            h.grounded = false;
            h.on_one_way = false;
            h.y += 6.0;
            h.vy = 140.0;
        } else if h.jump_buf_t > 0.0 && (h.grounded || h.coyote_t > 0.0) {
            h.vy = JUMP_VEL;
            if mx.abs() > 0.12 {
                h.vx = mx * HERO_SPEED;
            }
            h.grounded = false;
            h.on_one_way = false;
            h.coyote_t = 0.0;
            h.jump_buf_t = 0.0;
            h.jumping = true;
            h.prone = false;
            h.diving = false;
            h.antic_t = 0.06;
            h.somersault_angle = -0.25 * h.facing; // Start tilting forward clockwise (facing right)!
        }

        if h.grounded {
            h.coyote_t = 0.11;
            h.jumping = false;
            h.somersault_angle = 0.0;
        } else {
            h.coyote_t = (h.coyote_t - dt).max(0.0);
            if h.jumping {
                // Classic Contra CLOCKWISE forward somersault when facing right (-rad = CW!)
                h.somersault_angle -= dt * 10.6 * h.facing;
            }
        }

        // Gravity
        h.vy = (h.vy + GRAVITY * dt).min(980.0);
        let prev_y = h.y;
        h.x += h.vx * dt;
        h.y += h.vy * dt;

        // Horizontal clamp to camera & world
        let min_x = (self.cam_x + 36.0).max(36.0);
        let max_x = if self.boss.active && (!self.def.is_vertical || h.y <= 475.0) {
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
        if landed && !h.was_grounded && !in_water {
            h.squash_t = 0.12;
            let lx = h.x;
            let ly = h.y;
            self.dusts.push(DustFx { x: lx - 28.0, y: ly - 4.0, radius: 14.0, age: 0.0, max_age: 0.34, dir_x: -1.0 });
            self.dusts.push(DustFx { x: lx + 28.0, y: ly - 4.0, radius: 14.0, age: 0.0, max_age: 0.34, dir_x: 1.0 });
        }
        self.hero.was_grounded = landed;

        // V3 Continuous 60fps Kinematics Rig Update (smooth spring/exp interpolation!)
        let t_now = self.time;
        let h = &mut self.hero;
        let aim_local_deg = (h.aim_y.atan2(h.aim_x * h.facing)).to_degrees();
        // Flip vertical sign so + = UP (CCW facing right)
        let tgt_rifle_deg = -aim_local_deg;
        let (tgt_hip, tgt_torso, tgt_head, tgt_b, tgt_f, tgt_sx, tgt_sy, tgt_prone) = if h.hit_knock_t > 0.0 {
            (-64.0, 22.0, 14.0, [-36.0, -26.0, 10.0], [44.0, -18.0, 22.0], 1.0, 1.0, 0.0)
        } else if h.prone {
            (-16.0, -78.0, -6.0, [-80.0, 0.0, 86.0], [-70.0, 20.0, 80.0], 1.0, 1.0, 1.0)
        } else if h.squash_t > 0.0 {
            let k = (h.squash_t / 0.12).clamp(0.0, 1.0);
            (-54.0, -14.0, 4.0, [-40.0, -68.0, 16.0], [44.0, -70.0, 12.0], 1.0 + 0.14 * k, 1.0 - 0.16 * k, 0.0)
        } else if h.skid_t > 0.0 {
            (-62.0, 12.0, -6.0, [-24.0, -22.0, -18.0], [42.0, -8.0, -28.0], 1.0, 1.0, 0.0)
        } else if h.vx.abs() > 20.0 && h.grounded {
            let s_p = h.run_phase.sin();
            let c_p = h.run_phase.cos();
            let bl = [-48.0 * s_p + 2.0, -34.0 - 26.0 * c_p.max(0.0), -24.0 * s_p + 8.0];
            let fl = [48.0 * s_p + 2.0, -34.0 - 26.0 * (-c_p).max(0.0), 24.0 * s_p + 8.0];
            (-69.0 - s_p.abs() * 7.0, -12.0 - s_p.abs() * 2.0, 2.0, bl, fl, 1.0, 1.0, 0.0)
        } else {
            let breath = (t_now * std::f32::consts::PI * 1.1).sin();
            let t_lean = if tgt_rifle_deg > 35.0 { 9.0 } else if tgt_rifle_deg < -25.0 { -11.0 } else { 0.0 };
            let h_tilt = if tgt_rifle_deg > 35.0 { 16.0 } else if tgt_rifle_deg < -25.0 { -12.0 } else { 0.0 };
            (-68.0 + breath * 2.0, t_lean, h_tilt, [-18.0, -8.0, 0.0], [22.0, -12.0, 0.0], 1.0, 1.0 + breath * 0.025, 0.0)
        };
        h.hip_dy = exp_smooth(h.hip_dy, tgt_hip, 18.0, dt);
        h.torso_deg = exp_smooth(h.torso_deg, tgt_torso, 18.0, dt);
        h.rifle_deg = exp_smooth(h.rifle_deg, tgt_rifle_deg, 24.0, dt);
        h.head_deg = exp_smooth(h.head_deg, tgt_head, 18.0, dt);
        h.torso_sx = exp_smooth(h.torso_sx, tgt_sx, 18.0, dt);
        h.torso_sy = exp_smooth(h.torso_sy, tgt_sy, 18.0, dt);
        h.prone_blend = exp_smooth(h.prone_blend, tgt_prone, 24.0, dt);
        h.recoil = exp_smooth(h.recoil, 0.0, 28.0, dt);
        for i in 0..3 {
            h.b_leg[i] = exp_smooth(h.b_leg[i], tgt_b[i], 22.0, dt);
            h.f_leg[i] = exp_smooth(h.f_leg[i], tgt_f[i], 22.0, dt);
        }
        // Exact stance-foot ground lock during stable grounded locomotion -> 0.00 px float/sink!
        if h.grounded && !h.in_water && !h.diving && h.prone_blend < 0.15 {
            let low_b = boot_lowest_dy(h.hip_dy, h.b_leg[0], h.b_leg[1], h.b_leg[2], RIG_SCALE);
            let low_f = boot_lowest_dy(h.hip_dy, h.f_leg[0], h.f_leg[1], h.f_leg[2], RIG_SCALE);
            h.hip_dy -= low_b.max(low_f) / RIG_SCALE;
        }

        // Step 4-node Verlet headband ribbon
        let wind_x = if h.skid_t > 0.0 {
            34.0 * h.facing
        } else {
            (-28.0 - h.vx.abs() * 0.22) * h.facing
        };
        let wind_y = if h.diving { 0.0 } else { 2.8 };
        h.step_ribbon(wind_x, wind_y, dt, t_now);

        // Emit step dust / skid smoke / water bubbles / somersault afterimages
        let step_idx = (self.hero.run_phase / std::f32::consts::PI) as i32;
        if self.hero.grounded && !self.hero.in_water && self.hero.vx.abs() > 80.0 && step_idx != self.hero.last_step_idx {
            self.hero.last_step_idx = step_idx;
            let fx = self.hero.x - 16.0 * self.hero.facing;
            let fy = self.hero.y - 4.0;
            let df = -self.hero.facing;
            self.dusts.push(DustFx { x: fx, y: fy, radius: 10.0, age: 0.0, max_age: 0.34, dir_x: df });
        }
        if self.hero.skid_t > 0.0 && ((t_now * 30.0) as i32) % 2 == 0 {
            let fx = self.hero.x + 24.0 * self.hero.facing;
            let fy = self.hero.y - 4.0;
            let df = self.hero.facing;
            self.dusts.push(DustFx { x: fx, y: fy, radius: 11.0, age: 0.0, max_age: 0.30, dir_x: df });
        }
        if self.hero.diving && ((t_now * 16.0) as i32) % 3 == 0 {
            let bx = self.hero.x + 12.0 * self.hero.facing;
            let by = self.hero.y - 32.0;
            self.bubbles.push(BubbleFx { x: bx, y: by, r: 4.0, age: 0.0, max_age: 0.72 });
        }
        if self.hero.jumping && !self.hero.grounded && ((t_now * 36.0) as i32) % 2 == 0 {
            let ax = self.hero.x;
            let ay = self.hero.y - 48.0;
            let aa = self.hero.somersault_angle;
            let af = self.hero.facing;
            if self.afterimages.len() < 4 {
                self.afterimages.push(AfterimageFx { x: ax, y: ay, angle_rad: aa, facing: af, alpha: 0.52 });
            }
        }

        if let Some(group) = touch_bridge {
            self.trigger_bridge_group(group);
        }

        // Fall into bottomless pit
        let pit_y = self.cam_y + DESIGN_H + 100.0;
        if self.hero.y > pit_y {
            self.kill_hero(true);
        }

        // Weapon firing (block invisible shots while diving underwater)
        let want_fire = input.fire || self.save.auto_fire;
        if !self.hero.diving && want_fire && self.hero.fire_cd <= 0.0 {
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
        self.hero.recoil = match w {
            ContraWeapon::Spread => 9.5,
            ContraWeapon::Laser => 7.0,
            ContraWeapon::Fireball => 6.0,
            ContraWeapon::Rifle => 4.2,
            ContraWeapon::Machine => 3.0,
        };
        let sh = self.hero.anchors().shoulder;
        let shell_n = if w == ContraWeapon::Spread { 2 } else { 1 };
        for k in 0..shell_n {
            let spread_x = (k as f32) * 18.0;
            self.shells.push(ShellFx {
                x: sh.0 - 6.0 * self.hero.facing,
                y: sh.1 - 10.0,
                vx: -(58.0 + spread_x) * self.hero.facing,
                vy: -155.0 - (k as f32) * 28.0,
                angle: 0.0,
                age: 0.0,
                max_age: 0.58,
            });
        }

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
                timer = 0.46;
                let mut found = false;
                for b in &mut self.bridges {
                    if b.group == grp && b.seg == next_seg && b.state == BridgeState::Intact {
                        b.state = BridgeState::Detonating(0.36);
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

        // Anti-soft-lock: if hero is stranded on the left side of a fully collapsed bridge, rebuild after 1.8s
        // even if the player keeps jumping or pacing on the left bank!
        let mut stranded_group: Option<(u8, f32, f32)> = None;
        for &grp in &self.triggered_bridge_groups {
            let mut segs = 0usize;
            let mut collapsed = 0usize;
            let mut b_min_x = f32::MAX;
            let mut b_max_x = f32::MIN;
            let mut b_y = 470.0f32;
            for b in &self.bridges {
                if b.group == grp {
                    segs += 1;
                    if b.state == BridgeState::Collapsed {
                        collapsed += 1;
                    }
                    let p = &self.def.platforms[b.plat_idx];
                    b_min_x = b_min_x.min(p.x);
                    b_max_x = b_max_x.max(p.x + p.w);
                    b_y = p.y;
                }
            }
            if segs > 0 && collapsed == segs && self.hero.x < b_min_x + 12.0 {
                stranded_group = Some((grp, (b_min_x + b_max_x) * 0.5, b_y));
                break;
            }
        }
        if let Some((grp, mid_x, b_y)) = stranded_group {
            self.bridge_rebuild_t += dt;
            if self.bridge_rebuild_t >= 1.8 {
                self.bridge_rebuild_t = 0.0;
                for b in &mut self.bridges {
                    if b.group == grp {
                        b.state = BridgeState::Intact;
                    }
                }
                self.triggered_bridge_groups.retain(|&g| g != grp);
                self.bridge_group_timers.retain(|&(g, _, _)| g != grp);
                self.spawn_popup(mid_x, b_y - 36.0, "吊桥已修复!".to_string(), [132, 242, 168], true);
            }
        } else {
            self.bridge_rebuild_t = 0.0;
        }
    }

    fn update_pods(&mut self, dt: f32) {
        for pod in &mut self.pods {
            if !pod.alive {
                continue;
            }
            if !pod.spawned {
                let near = if self.def.is_vertical {
                    self.hero.y <= pod.trigger_y + 210.0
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
        self.pickups.retain(|p| p.alive);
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
        let cam_x = self.cam_x;
        let cam_y = self.cam_y;
        let mut enemy_shots: Vec<(f32, f32, f32, f32, f32)> = Vec::new();

        let has_support_at = |x: f32, y: f32, platforms: &[crate::contra_levels::PlatformDef], bridges: &[BridgeSeg]| -> bool {
            for (i, p) in platforms.iter().enumerate() {
                if p.kind == PlatformKind::Water {
                    continue;
                }
                if p.kind == PlatformKind::ExplodingBridge {
                    if let Some(b) = bridges.iter().find(|b| b.plat_idx == i) {
                        if b.state == BridgeState::Collapsed {
                            continue;
                        }
                    }
                }
                if x >= p.x + 2.0 && x <= p.x + p.w - 2.0 && (y - p.y).abs() <= 14.0 {
                    return true;
                }
            }
            false
        };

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
            if e.recoil > 0.0 {
                e.recoil = (e.recoil - dt * 36.0).max(0.0);
            }
            let in_view = e.x > cam_x - 160.0
                && e.x < cam_x + DESIGN_W + 220.0
                && e.y > cam_y - 160.0
                && e.y < cam_y + DESIGN_H + 160.0;
            if !in_view {
                continue;
            }
            let dx_hero = hx - e.x;
            let is_chaser = matches!(e.kind, EnemyKind::Runner | EnemyKind::AlienBug);
            if !is_chaser || dx_hero.abs() > 42.0 {
                e.facing = if dx_hero < 0.0 { -1.0 } else { 1.0 };
            }
            e.phase += dt * 4.0;

            match e.kind {
                EnemyKind::Runner | EnemyKind::AlienBug => {
                    let spd = if e.kind == EnemyKind::Runner { 125.0 } else { 95.0 };
                    let grounded_now = has_support_at(e.x, e.y, &self.def.platforms, &self.bridges);
                    if grounded_now && dx_hero.abs() > 42.0 {
                        let next_x = e.x + e.facing * spd * dt;
                        // Stop at ledges/water trenches instead of walking off into mid-air.
                        if has_support_at(next_x, e.y, &self.def.platforms, &self.bridges) {
                            e.vx = e.facing * spd;
                            e.x = next_x;
                        } else {
                            e.vx = 0.0;
                        }
                    } else {
                        e.vx = 0.0;
                    }
                }
                EnemyKind::Flier => {
                    e.x -= 130.0 * dt;
                    e.y = e.base_y + e.phase.sin() * 38.0;
                }
                EnemyKind::Sniper | EnemyKind::Turret => {}
            }

            // Apply gravity to grounded enemy types when their support collapses (e.g. exploding bridge).
            if e.kind != EnemyKind::Flier {
                if has_support_at(e.x, e.y, &self.def.platforms, &self.bridges) && e.vy >= 0.0 {
                    // Snap gently onto supporting platform surface if slightly off
                    for (i, p) in self.def.platforms.iter().enumerate() {
                        if p.kind == PlatformKind::Water {
                            continue;
                        }
                        if p.kind == PlatformKind::ExplodingBridge {
                            if let Some(b) = self.bridges.iter().find(|b| b.plat_idx == i) {
                                if b.state == BridgeState::Collapsed {
                                    continue;
                                }
                            }
                        }
                        if e.x >= p.x + 2.0 && e.x <= p.x + p.w - 2.0 && (e.y - p.y).abs() <= 14.0 {
                            e.y = p.y;
                            e.vy = 0.0;
                            break;
                        }
                    }
                } else {
                    let prev_y = e.y;
                    e.vy = (e.vy + GRAVITY * dt).min(900.0);
                    e.y += e.vy * dt;
                    for (i, p) in self.def.platforms.iter().enumerate() {
                        if p.kind == PlatformKind::Water {
                            continue;
                        }
                        if p.kind == PlatformKind::ExplodingBridge {
                            if let Some(b) = self.bridges.iter().find(|b| b.plat_idx == i) {
                                if b.state == BridgeState::Collapsed {
                                    continue;
                                }
                            }
                        }
                        if e.x >= p.x + 2.0 && e.x <= p.x + p.w - 2.0 && e.vy >= 0.0 && prev_y <= p.y + 12.0 && e.y >= p.y {
                            e.y = p.y;
                            e.vy = 0.0;
                            break;
                        }
                    }
                    if e.y > cam_y + DESIGN_H + 120.0 {
                        e.alive = false;
                        continue;
                    }
                }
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
                e.recoil = if e.kind == EnemyKind::Turret { 8.0 } else { 4.0 };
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

    fn find_safe_respawn_point(&self) -> (f32, f32) {
        if self.def.is_vertical {
            let mut best: Option<(f32, f32, f32)> = None;
            let ideal_y = self.cam_y + DESIGN_H * 0.65;
            for p in &self.def.platforms {
                if !matches!(p.kind, PlatformKind::SolidGround | PlatformKind::OneWay) {
                    continue;
                }
                if p.y < self.cam_y + 160.0 || p.y > self.cam_y + DESIGN_H - 90.0 {
                    continue;
                }
                let rx = p.x + p.w * 0.5;
                let ry = p.y - 105.0;
                let score = (rx - self.hero.x).abs() * 0.6 + (p.y - ideal_y).abs();
                if best.map_or(true, |b| score < b.2) {
                    best = Some((rx, ry, score));
                }
            }
            return best
                .map(|(x, y, _)| (x, y))
                .unwrap_or((self.def.spawn_x, self.def.spawn_y - 40.0));
        }

        // 1. If hero fell inside a collapsed exploding bridge gap, drop onto the SolidGround island immediately to the right!
        for &grp in &self.triggered_bridge_groups {
            let mut any_collapsed = false;
            let mut b_min_x = f32::MAX;
            let mut b_max_x = f32::MIN;
            for b in &self.bridges {
                if b.group == grp {
                    if b.state == BridgeState::Collapsed {
                        any_collapsed = true;
                    }
                    let p = &self.def.platforms[b.plat_idx];
                    b_min_x = b_min_x.min(p.x);
                    b_max_x = b_max_x.max(p.x + p.w);
                }
            }
            if any_collapsed && self.hero.x >= b_min_x - 40.0 && self.hero.x <= b_max_x + 40.0 {
                let mut far_ground: Option<&crate::contra_levels::PlatformDef> = None;
                for p in &self.def.platforms {
                    if p.kind == PlatformKind::SolidGround && p.x >= b_max_x - 24.0 {
                        if far_ground.map_or(true, |fg| p.x < fg.x) {
                            far_ground = Some(p);
                        }
                    }
                }
                if let Some(fg) = far_ground {
                    let rx = (fg.x + 76.0).min(fg.x + fg.w - 48.0);
                    return (rx, fg.y - 105.0);
                }
            }
        }

        // 2. Otherwise pick nearest safe platform inside the visible viewport (strongly preferring SolidGround).
        let view_min = self.cam_x + 48.0;
        let view_max = self.cam_x + DESIGN_W - 120.0;
        let mut best: Option<(f32, f32, f32)> = None;
        for (i, p) in self.def.platforms.iter().enumerate() {
            if p.kind == PlatformKind::Water {
                continue;
            }
            if p.kind == PlatformKind::ExplodingBridge {
                if let Some(b) = self.bridges.iter().find(|b| b.plat_idx == i) {
                    if b.state == BridgeState::Collapsed {
                        continue;
                    }
                }
            }
            let ox0 = p.x.max(view_min);
            let ox1 = (p.x + p.w).min(view_max);
            if ox1 <= ox0 {
                continue;
            }
            let rx = if ox1 - ox0 >= 128.0 {
                self.hero.x.clamp(ox0 + 64.0, ox1 - 64.0)
            } else {
                (ox0 + ox1) * 0.5
            };
            let bonus = if p.kind == PlatformKind::SolidGround { -200.0 } else { 0.0 };
            let score = (rx - self.hero.x).abs() + bonus;
            if best.map_or(true, |b| score < b.2) {
                best = Some((rx, p.y - 105.0, score));
            }
        }
        if let Some((rx, ry, _)) = best {
            return (rx, ry);
        }

        // 3. Fallback across the entire stage: nearest SolidGround platform.
        let mut fallback: Option<(f32, f32, f32)> = None;
        for p in &self.def.platforms {
            if p.kind != PlatformKind::SolidGround {
                continue;
            }
            let rx = if p.w >= 128.0 {
                self.hero.x.clamp(p.x + 64.0, p.x + p.w - 64.0)
            } else {
                p.x + p.w * 0.5
            };
            let score = (rx - self.hero.x).abs();
            if fallback.map_or(true, |b| score < b.2) {
                fallback = Some((rx, p.y - 105.0, score));
            }
        }
        fallback
            .map(|(x, y, _)| (x, y))
            .unwrap_or((self.def.spawn_x, self.def.spawn_y - 40.0))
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
        self.hero.invuln_t = 1.6;
        self.hero.hit_flash = 1.0;
        if fell_in_pit {
            let (rx, ry) = self.find_safe_respawn_point();
            self.hero.x = rx;
            self.hero.y = ry;
            self.hero.vx = 0.0;
            self.hero.vy = 0.0;
            self.hero.jumping = false;
            self.hero.prone = false;
            self.hero.diving = false;
            self.hero.in_water = false;
            self.hero.grounded = false;
            self.hero.jump_buf_t = 0.0;
            if !self.def.is_vertical && (rx < self.cam_x + 64.0 || rx > self.cam_x + DESIGN_W - 180.0) {
                let max_world = (self.def.world_w - DESIGN_W).max(0.0);
                self.cam_x = (rx - DESIGN_W * 0.25).clamp(0.0, max_world);
                self.max_cam_x = self.max_cam_x.max(self.cam_x);
            }
            self.hero.reset_ribbon();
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
        for d in &mut self.dusts {
            d.age += dt;
            d.x += d.dir_x * 26.0 * dt;
        }
        self.dusts.retain(|d| d.age < d.max_age);
        for sh in &mut self.shells {
            sh.age += dt;
            sh.x += sh.vx * dt;
            sh.y += sh.vy * dt;
            sh.vy += 480.0 * dt;
            sh.angle += 19.0 * dt;
        }
        self.shells.retain(|sh| sh.age < sh.max_age);
        for bb in &mut self.bubbles {
            bb.age += dt;
            bb.y -= 48.0 * dt;
        }
        self.bubbles.retain(|bb| bb.age < bb.max_age);
        for ai in &mut self.afterimages {
            ai.alpha -= dt * 2.8;
        }
        self.afterimages.retain(|ai| ai.alpha > 0.0);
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
        self.hero.aim_x = 0.87;
        self.hero.aim_y = -0.50;
        self.hero.weapon = ContraWeapon::Spread;
        self.hero.muzzle_t = 0.1;
        // V3 live dynamic sprint pose: lifted front knee, rear push-off, forward lean, +30° up-right rifle, streaming ribbon!
        self.hero.hip_dy = -68.0;
        self.hero.torso_deg = -12.0;
        self.hero.rifle_deg = 28.0;
        self.hero.head_deg = -6.0;
        self.hero.b_leg = [-48.0, -38.0, -28.0];
        self.hero.f_leg = [52.0, -52.0, 12.0];
        let low = boot_lowest_dy(self.hero.hip_dy, self.hero.b_leg[0], self.hero.b_leg[1], self.hero.b_leg[2], RIG_SCALE)
            .max(boot_lowest_dy(self.hero.hip_dy, self.hero.f_leg[0], self.hero.f_leg[1], self.hero.f_leg[2], RIG_SCALE));
        self.hero.hip_dy -= low / RIG_SCALE;
        self.hero.recoil = 4.0;
        self.hero.reset_ribbon();
        self.hero.ribbon[1][1] -= 3.0;
        self.hero.ribbon[2][1] += 2.0;
        self.hero.ribbon[3][1] -= 4.0;
        self.dusts.clear();
        self.dusts.push(DustFx { x: 544.0, y: 465.0, radius: 16.0, age: 0.06, max_age: 0.34, dir_x: -1.0 });
        self.dusts.push(DustFx { x: 572.0, y: 466.0, radius: 11.0, age: 0.08, max_age: 0.34, dir_x: -1.0 });
        self.shells.clear();
        self.shells.push(ShellFx { x: 582.0, y: 342.0, vx: -50.0, vy: -120.0, angle: 0.6, age: 0.05, max_age: 0.58 });
        self.shells.push(ShellFx { x: 564.0, y: 332.0, vx: -68.0, vy: -140.0, angle: -0.5, age: 0.09, max_age: 0.58 });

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
                phase: (id as f32) * 1.4,
                muzzle_t: if kind == EnemyKind::Turret || id == 1 { 0.14 } else { 0.0 },
                kneeling: kind == EnemyKind::Sniper,
                recoil: if kind == EnemyKind::Turret { 5.0 } else { 0.0 },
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

        // Airborne hero curled into classic clockwise tucked-knee forward somersault with 2 fading afterimages!
        self.hero.lives = 28;
        self.hero.invuln_t = 0.0;
        self.hero.x = self.cam_x + 480.0;
        self.hero.y = 300.0;
        self.hero.grounded = false;
        self.hero.jumping = true;
        self.hero.somersault_angle = -1.05; // ~60° clockwise forward flip!
        self.hero.facing = 1.0;
        self.hero.aim_x = 0.88;
        self.hero.aim_y = 0.47;
        self.hero.weapon = ContraWeapon::Spread;
        self.hero.muzzle_t = 0.1;
        self.afterimages.clear();
        self.afterimages.push(AfterimageFx {
            x: self.hero.x - 68.0,
            y: self.hero.y - 16.0,
            angle_rad: -0.25,
            facing: 1.0,
            alpha: 0.45,
        });
        self.afterimages.push(AfterimageFx {
            x: self.hero.x - 34.0,
            y: self.hero.y - 32.0,
            angle_rad: -0.62,
            facing: 1.0,
            alpha: 0.65,
        });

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

    #[test]
    fn v3_ribbon_and_stance_foot_stability() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        for _ in 0..45 {
            g.step(
                1.0 / 60.0,
                ContraInput {
                    move_x: 1.0,
                    ..Default::default()
                },
            );
        }
        assert!(g.hero.ribbon_max_drift < 0.05, "ribbon drift {}", g.hero.ribbon_max_drift);
        let low = boot_lowest_dy(g.hero.hip_dy, g.hero.b_leg[0], g.hero.b_leg[1], g.hero.b_leg[2], RIG_SCALE)
            .max(boot_lowest_dy(g.hero.hip_dy, g.hero.f_leg[0], g.hero.f_leg[1], g.hero.f_leg[2], RIG_SCALE));
        assert!(low.abs() < 1.5, "foot ground offset {}", low);
    }

    #[test]
    fn stage_start_has_no_invuln_blink() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        assert_eq!(g.hero.invuln_t, 0.0);
    }

    #[test]
    fn pit_respawn_after_collapsed_bridge_lands_on_solid_ground() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        let start_lives = g.hero.lives;
        g.trigger_bridge_group(0);
        for b in &mut g.bridges {
            if b.group == 0 {
                b.state = BridgeState::Collapsed;
            }
        }
        g.cam_x = 680.0;
        g.max_cam_x = 680.0;
        g.hero.x = 900.0;
        g.hero.y = 470.0;
        g.hero.grounded = false;
        for _ in 0..120 {
            g.step(1.0 / 60.0, ContraInput::default());
        }
        assert!(g.hero.lives >= start_lives - 1, "death loop! lives={}", g.hero.lives);
        assert!(g.hero.grounded, "hero should land safely on solid ground");
        assert!(g.hero.x >= 1170.0, "hero should respawn on far solid island, got x={}", g.hero.x);
    }

    #[test]
    fn v3_water_dive_dodges_horizontal_bullets() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        g.hero.x = 1850.0;
        g.hero.y = 550.0 + 34.0;
        g.hero.in_water = true;
        g.hero.grounded = true;
        g.step(
            1.0 / 60.0,
            ContraInput {
                move_y: 1.0,
                ..Default::default()
            },
        );
        assert!(g.hero.diving);
        assert!(g.hero.center_y() > 550.0 + 30.0);
    }

    #[test]
    fn stage_3_waterfall_climb_is_fully_reachable() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(2);
        let target_xs = [
            420.0, 700.0, 420.0, 700.0, 420.0, 700.0, 420.0, 700.0, 420.0, 700.0, 420.0, 600.0,
        ];
        // Climb every tier from spawn ground (1880.0) up to summit boss arena (450.0).
        for step_idx in 0..=11 {
            let expected_y = if step_idx < 11 {
                1760.0 - step_idx as f32 * 119.0
            } else {
                450.0
            };
            let tx = target_xs[step_idx];
            // Wait until grounded if mid-air from previous step
            for _ in 0..20 {
                if g.hero.grounded {
                    break;
                }
                g.step(1.0 / 60.0, ContraInput::default());
            }
            assert!(g.hero.grounded, "step {step_idx}: hero not grounded at y={}", g.hero.y);
            let mut jumped = false;
            for _ in 0..120 {
                let dx = tx - g.hero.x;
                let mx = if dx.abs() > 16.0 { dx.signum() } else { 0.0 };
                let jp = !jumped && g.hero.grounded;
                if jp {
                    jumped = true;
                }
                g.step(
                    1.0 / 60.0,
                    ContraInput {
                        move_x: mx,
                        jump_pressed: jp,
                        jump_held: true,
                        ..Default::default()
                    },
                );
                if jumped && g.hero.grounded && (g.hero.y - expected_y).abs() < 2.0 {
                    break;
                }
            }
            assert!(
                (g.hero.y - expected_y).abs() < 2.0 && g.hero.grounded,
                "stage 3 step {step_idx} unreachable: expected y={expected_y}, got y={} x={} grounded={}",
                g.hero.y,
                g.hero.x,
                g.hero.grounded
            );
        }
        assert!(g.is_boss_zone(), "should reach boss zone at summit");
    }

    #[test]
    fn all_stages_water_pits_are_escapable() {
        for (stage_idx, water_x, water_y) in [(0, 1960.0, 550.0), (1, 2020.0, 555.0)] {
            let mut g = ContraGame::new(ContraSave::default());
            g.start_stage(stage_idx);
            g.cam_x = water_x - 700.0;
            g.max_cam_x = g.cam_x;
            g.hero.x = water_x;
            g.hero.y = water_y + 34.0;
            g.hero.in_water = true;
            g.hero.grounded = true;
            for frame in 0..80 {
                g.step(
                    1.0 / 60.0,
                    ContraInput {
                        move_x: 1.0,
                        jump_pressed: frame == 0,
                        jump_held: true,
                        ..Default::default()
                    },
                );
                if frame > 15 && g.hero.grounded && !g.hero.in_water {
                    break;
                }
            }
            assert!(
                !g.hero.in_water && g.hero.grounded && g.hero.y <= 490.0,
                "stage {stage_idx} trapped in water: x={} y={} in_water={} grounded={}",
                g.hero.x,
                g.hero.y,
                g.hero.in_water,
                g.hero.grounded
            );
        }
    }

    #[test]
    fn stage_2_bridge_1_runs_smoothly_onto_mid_island() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(1);
        g.cam_x = 400.0;
        g.max_cam_x = 400.0;
        g.hero.x = 700.0;
        g.hero.y = 470.0;
        g.hero.grounded = true;
        for _ in 0..110 {
            g.step(
                1.0 / 60.0,
                ContraInput {
                    move_x: 1.0,
                    ..Default::default()
                },
            );
        }
        assert!(
            g.hero.grounded && (g.hero.y - 470.0).abs() < 1.0 && g.hero.x >= 1150.0,
            "bridge 1 step-up failed: x={} y={} grounded={}",
            g.hero.x,
            g.hero.y,
            g.hero.grounded
        );
    }

    #[test]
    fn combined_run_jump_and_fire_work_simultaneously() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        g.hero.x = 200.0;
        g.hero.y = 470.0;
        g.hero.grounded = true;
        g.bullets.clear();
        let start_x = g.hero.x;
        let start_y = g.hero.y;
        for frame in 0..11 {
            g.step(
                1.0 / 60.0,
                ContraInput {
                    move_x: 1.0,
                    move_y: -0.5,
                    aim_dx: 1.0,
                    aim_dy: -0.5,
                    fire: true,
                    jump_pressed: frame == 0,
                    jump_held: true,
                    drop_pressed: false,
                },
            );
        }
        assert!(g.hero.vx > 250.0, "vx={}", g.hero.vx);
        assert!(g.hero.vy < 0.0, "vy={}", g.hero.vy);
        assert!(g.hero.jumping);
        assert!(g.hero.x > start_x + 40.0, "x={}", g.hero.x);
        assert!(g.hero.y < start_y - 40.0, "y={}", g.hero.y);
        assert!(!g.bullets.is_empty(), "should fire while running and jumping");

        // Jump buffer: tap jump 3 frames before landing while running right -> jumps immediately on touchdown.
        let mut g2 = ContraGame::new(ContraSave::default());
        g2.start_stage(0);
        g2.hero.x = 200.0;
        g2.hero.y = 452.0;
        g2.hero.vy = 260.0;
        g2.hero.grounded = false;
        g2.step(
            1.0 / 60.0,
            ContraInput {
                move_x: 1.0,
                jump_pressed: true,
                jump_held: true,
                ..Default::default()
            },
        );
        for _ in 0..6 {
            g2.step(
                1.0 / 60.0,
                ContraInput {
                    move_x: 1.0,
                    ..Default::default()
                },
            );
        }
        assert!(g2.hero.jumping && g2.hero.vy < 0.0 && g2.hero.vx > 250.0, "buffered run+jump failed: vy={} vx={} jumping={}", g2.hero.vy, g2.hero.vx, g2.hero.jumping);
    }

    #[test]
    fn stage_2_full_end_to_end_traversal_including_water_escape() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(1);
        g.enemies.clear();
        let start_lives = g.hero.lives;

        // 1. Run right across Opening Deck -> Bridge #1 -> Mid Island (without jumping!)
        for _ in 0..220 {
            g.step(
                1.0 / 60.0,
                ContraInput {
                    move_x: 1.0,
                    ..Default::default()
                },
            );
            if g.hero.x >= 1220.0 {
                break;
            }
        }
        assert!(g.hero.x >= 1220.0 && g.hero.grounded && (g.hero.y - 470.0).abs() < 1.0, "failed bridge #1 traversal: x={} y={} grounded={}", g.hero.x, g.hero.y, g.hero.grounded);

        // 2. Continue running right to drop into the water pit (~1800..2100)
        let mut entered_water = false;
        for _ in 0..200 {
            g.step(
                1.0 / 60.0,
                ContraInput {
                    move_x: 1.0,
                    ..Default::default()
                },
            );
            if g.hero.in_water && g.hero.grounded {
                entered_water = true;
                break;
            }
        }
        assert!(entered_water, "expected hero to land in stage 2 water pit, x={} y={} in_water={}", g.hero.x, g.hero.y, g.hero.in_water);

        // 3. Jump right out of the water pit onto Far Island (y=490)
        let mut jumped_out = false;
        let mut escaped_water = false;
        for _ in 0..220 {
            let need_jump = g.hero.in_water && g.hero.grounded && g.hero.x >= 1980.0 && !jumped_out;
            if need_jump {
                jumped_out = true;
            }
            g.step(
                1.0 / 60.0,
                ContraInput {
                    move_x: 1.0,
                    jump_pressed: need_jump,
                    jump_held: jumped_out,
                    ..Default::default()
                },
            );
            if jumped_out && g.hero.grounded && !g.hero.in_water && g.hero.x >= 2100.0 {
                escaped_water = true;
                break;
            }
        }
        assert!(escaped_water, "trapped in stage 2 water pit: x={} y={} in_water={} grounded={}", g.hero.x, g.hero.y, g.hero.in_water, g.hero.grounded);

        // 4. Run right across Bridge #2 into Boss Arena
        for _ in 0..260 {
            g.step(
                1.0 / 60.0,
                ContraInput {
                    move_x: 1.0,
                    ..Default::default()
                },
            );
            if g.is_boss_zone() && g.hero.x >= 2850.0 {
                break;
            }
        }
        assert_eq!(g.hero.lives, start_lives, "should not lose lives during stage 2 traversal");
        assert!(g.is_boss_zone() && g.hero.grounded && g.hero.x >= 2850.0, "did not reach stage 2 boss arena: x={} y={} boss_zone={} grounded={}", g.hero.x, g.hero.y, g.is_boss_zone(), g.hero.grounded);
    }

    #[test]
    fn prone_and_water_dive_allow_immediate_jump() {
        // 1. Prone on solid ground: Down + Jump must jump immediately instead of dropping through.
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        g.enemies.clear();
        g.hero.x = 200.0;
        g.hero.y = 470.0;
        g.hero.grounded = true;
        g.hero.on_one_way = false;
        g.step(
            1.0 / 60.0,
            ContraInput {
                move_y: 1.0,
                ..Default::default()
            },
        );
        assert!(g.hero.prone);
        g.step(
            1.0 / 60.0,
            ContraInput {
                move_y: 1.0,
                jump_pressed: true,
                jump_held: true,
                ..Default::default()
            },
        );
        assert!(g.hero.jumping && !g.hero.prone && g.hero.vy < -600.0, "prone jump swallowed: jumping={} prone={} vy={}", g.hero.jumping, g.hero.prone, g.hero.vy);

        // 2. Diving in water: Down + Jump must jump out immediately instead of dropping through.
        let mut gw = ContraGame::new(ContraSave::default());
        gw.start_stage(0);
        gw.enemies.clear();
        gw.cam_x = 1200.0;
        gw.max_cam_x = 1200.0;
        gw.hero.x = 1850.0;
        gw.hero.y = 550.0 + 34.0;
        gw.hero.in_water = true;
        gw.hero.grounded = true;
        gw.hero.on_one_way = false;
        gw.step(
            1.0 / 60.0,
            ContraInput {
                move_y: 1.0,
                ..Default::default()
            },
        );
        assert!(gw.hero.diving);
        gw.step(
            1.0 / 60.0,
            ContraInput {
                move_y: 1.0,
                jump_pressed: true,
                jump_held: true,
                ..Default::default()
            },
        );
        assert!(gw.hero.jumping && !gw.hero.diving && gw.hero.vy < -600.0, "water dive jump swallowed: jumping={} diving={} vy={}", gw.hero.jumping, gw.hero.diving, gw.hero.vy);
    }

    #[test]
    fn exploding_bridge_rebuilds_even_while_player_jumps_on_left_cliff() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        g.enemies.clear();
        g.trigger_bridge_group(0);
        for b in &mut g.bridges {
            if b.group == 0 {
                b.state = BridgeState::Collapsed;
            }
        }
        g.hero.x = 640.0;
        g.hero.y = 470.0;
        g.hero.grounded = true;
        // Repeatedly jump while waiting on the left cliff for 2.0s.
        for frame in 0..120 {
            let jp = g.hero.grounded && frame % 15 == 0;
            g.step(
                1.0 / 60.0,
                ContraInput {
                    jump_pressed: jp,
                    jump_held: jp,
                    ..Default::default()
                },
            );
        }
        let all_intact = g
            .bridges
            .iter()
            .filter(|b| b.group == 0)
            .all(|b| b.state == BridgeState::Intact);
        assert!(all_intact, "bridge should rebuild within 2s even if player keeps jumping");
    }

    #[test]
    fn stage_3_summit_is_solid_and_boss_cannot_be_walked_past() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(2);
        g.enemies.clear();
        g.cam_y = 0.0;
        g.min_cam_y = 0.0;
        g.hero.x = 500.0;
        g.hero.y = 450.0;
        g.hero.grounded = true;
        // Land once so on_one_way is updated from the actual platform definition.
        g.step(1.0 / 60.0, ContraInput::default());
        assert!(g.hero.grounded && !g.hero.on_one_way, "summit boss platform must be solid");

        // Pressing drop or down+jump must not drop through the summit arena.
        g.step(
            1.0 / 60.0,
            ContraInput {
                drop_pressed: true,
                move_y: 1.0,
                jump_pressed: true,
                ..Default::default()
            },
        );
        assert!(g.hero.y <= 452.0, "hero dropped through summit boss arena: y={}", g.hero.y);

        // Activate boss and try walking past boss_x.
        assert!(g.is_boss_zone());
        for _ in 0..180 {
            g.step(
                1.0 / 60.0,
                ContraInput {
                    move_x: 1.0,
                    ..Default::default()
                },
            );
        }
        assert!(g.boss.active);
        assert!(
            g.hero.x <= g.def.boss_x - 160.0,
            "hero walked past stage 3 boss: x={} boss_x={}",
            g.hero.x,
            g.def.boss_x
        );
    }

    #[test]
    fn stage_3_vertical_pods_spawn_below_top_hud() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(2);
        g.enemies.clear();
        let mut checked = 0usize;
        for i in 0..g.pods.len() {
            let ty = g.pods[i].trigger_y;
            g.cam_y = (ty - 200.0).clamp(0.0, (g.def.world_h - DESIGN_H).max(0.0));
            g.min_cam_y = g.cam_y;
            // Climb hero just into the trigger range
            g.hero.y = ty + 205.0;
            g.step(1.0 / 60.0, ContraInput::default());
            assert!(g.pods[i].spawned, "pod {i} failed to spawn near y={}", g.hero.y);
            let screen_y = g.pods[i].y - g.cam_y;
            assert!(
                screen_y >= 80.0 && screen_y <= DESIGN_H - 120.0,
                "pod {i} spawned off safe screen band: screen_y={screen_y}"
            );
            checked += 1;
        }
        assert_eq!(checked, 3);
    }

    #[test]
    fn all_eight_stages_enemies_stand_on_platforms_and_fall_on_bridge_collapse() {
        for idx in 0..TOTAL_STAGES {
            let d = stage_def(idx);
            for (ei, sp) in d.enemies.iter().enumerate() {
                if sp.kind == EnemyKind::Flier {
                    continue;
                }
                let on_plat = d.platforms.iter().any(|p| {
                    p.kind != PlatformKind::Water
                        && sp.x >= p.x + 2.0
                        && sp.x <= p.x + p.w - 2.0
                        && (sp.y - p.y).abs() <= 2.0
                });
                assert!(
                    on_plat,
                    "stage {idx} enemy {ei} ({:?}) floating at ({}, {})",
                    sp.kind, sp.x, sp.y
                );
            }
        }

        // Verify an enemy standing on Stage 1 bridge #1 falls to death when bridge collapses.
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        g.cam_x = 400.0;
        g.max_cam_x = 400.0;
        g.hero.x = 460.0;
        g.hero.y = 470.0;
        let bridge_enemy_idx = g
            .enemies
            .iter()
            .position(|e| e.x >= 700.0 && e.x <= 1160.0 && e.kind != EnemyKind::Flier)
            .expect("stage 1 should have a runner on bridge #1");
        g.enemies[bridge_enemy_idx].x = 900.0;
        g.enemies[bridge_enemy_idx].y = 470.0;
        for b in &mut g.bridges {
            if b.group == 0 {
                b.state = BridgeState::Collapsed;
            }
        }
        for _ in 0..120 {
            g.step(1.0 / 60.0, ContraInput::default());
        }
        assert!(
            !g.enemies[bridge_enemy_idx].alive,
            "enemy on collapsed bridge should fall and die, y={}",
            g.enemies[bridge_enemy_idx].y
        );
    }

    #[test]
    fn runner_no_jitter_and_diving_blocks_fire() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        g.save.auto_fire = false;
        g.enemies.truncate(1);
        g.enemies[0].kind = EnemyKind::Runner;
        g.enemies[0].x = 220.0;
        g.enemies[0].y = 470.0;
        g.enemies[0].facing = -1.0;
        g.hero.x = 200.0;
        g.hero.y = 470.0;
        g.hero.grounded = true;
        g.step(1.0 / 60.0, ContraInput::default());
        assert_eq!(g.enemies[0].vx, 0.0, "runner should stop inside deadzone instead of jittering");

        // Underwater diving must suppress firing even with fire/auto_fire enabled.
        g.save.auto_fire = true;
        g.cam_x = 1200.0;
        g.max_cam_x = 1200.0;
        g.hero.x = 1850.0;
        g.hero.y = 550.0 + 34.0;
        g.hero.in_water = true;
        g.hero.grounded = true;
        g.hero.fire_cd = 0.0;
        g.bullets.clear();
        g.step(
            1.0 / 60.0,
            ContraInput {
                move_y: 1.0,
                fire: true,
                ..Default::default()
            },
        );
        assert!(g.hero.diving);
        assert!(
            g.bullets.iter().all(|b| b.owner != BulletOwner::Player),
            "player should not fire invisible bullets while diving"
        );
    }

    #[test]
    fn all_eight_stages_bosses_are_defeatable_with_rifle() {
        for idx in 0..TOTAL_STAGES {
            let mut g = ContraGame::new(ContraSave::default());
            g.start_stage(idx);
            g.enemies.clear();
            if g.def.is_vertical {
                g.cam_y = 0.0;
                g.min_cam_y = 0.0;
                g.hero.x = 900.0;
                g.hero.y = 450.0;
            } else {
                g.cam_x = (g.def.world_w - DESIGN_W).max(0.0);
                g.max_cam_x = g.cam_x;
                g.hero.x = g.def.boss_x - 360.0;
                g.hero.y = 520.0;
            }
            g.hero.grounded = true;
            g.hero.weapon = ContraWeapon::Rifle;
            g.hero.barrier_t = 30.0;
            assert!(g.is_boss_zone(), "stage {idx} boss zone check failed");
            for _ in 0..3600 {
                if g.outcome != ContraOutcome::Playing {
                    break;
                }
                let aim_x = g.boss.x - 10.0 - g.hero.x;
                let aim_y = g.boss.y + 72.0 - g.hero.center_y();
                g.step(
                    1.0 / 60.0,
                    ContraInput {
                        aim_dx: aim_x,
                        aim_dy: aim_y,
                        fire: true,
                        ..Default::default()
                    },
                );
            }
            let expected = if idx + 1 >= TOTAL_STAGES {
                ContraOutcome::CampaignVictory
            } else {
                ContraOutcome::StageClear
            };
            assert_eq!(
                g.outcome, expected,
                "stage {idx} boss not defeatable with rifle: hp={}/{} active={} dead={} outcome={:?}",
                g.boss.hp, g.boss.max_hp, g.boss.active, g.boss.dead, g.outcome
            );
        }
    }

    #[test]
    fn next_stage_preserves_campaign_progress_and_restart_resets() {
        let mut g = ContraGame::new(ContraSave::default());
        g.start_stage(0);
        g.score = 12345;
        g.hero.weapon = ContraWeapon::Spread;
        g.hero.rapid_level = 2;
        g.hero.lives = 17;
        g.next_stage();
        assert_eq!(g.stage_idx, 1);
        assert_eq!(g.score, 12345);
        assert_eq!(g.hero.weapon, ContraWeapon::Spread);
        assert_eq!(g.hero.rapid_level, 2);
        assert_eq!(g.hero.lives, 18);

        g.start_stage(0);
        assert_eq!(g.stage_idx, 0);
        assert_eq!(g.score, 0);
        assert_eq!(g.hero.weapon, ContraWeapon::Rifle);
        assert_eq!(g.hero.rapid_level, 0);
    }
}
