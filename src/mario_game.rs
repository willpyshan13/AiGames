//! 《超级玛丽》经典 FC 物理、问号砖、变大/火焰花/无敌星、踢龟壳、旗杆与库巴断桥核心模拟。

use serde::{Deserialize, Serialize};

use crate::mario_levels::{
    stage_def, MarioEnemyKind, MarioStageDef, MarioTile, MARIO_DESIGN_H, MARIO_DESIGN_W,
    MARIO_ROWS, MARIO_TILE, MARIO_TOTAL_STAGES,
};

const GRAVITY: f32 = 1780.0;
const WALK_MAX: f32 = 265.0;
const RUN_MAX: f32 = 425.0;
const GROUND_ACCEL: f32 = 1480.0;
const AIR_ACCEL: f32 = 960.0;
const FRICTION: f32 = 1320.0;
const HERO_HALF_W: f32 = 15.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarioScreen {
    Title,
    Playing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarioOutcome {
    Playing,
    StageClear,
    CampaignVictory,
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarioForm {
    Small,
    Big,
    Fire,
}

impl MarioForm {
    pub fn height(self, crouching: bool) -> f32 {
        match self {
            Self::Small => 40.0,
            Self::Big | Self::Fire => {
                if crouching {
                    42.0
                } else {
                    68.0
                }
            }
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Small => "小个子",
            Self::Big => "大个子",
            Self::Fire => "火焰形态",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarioSfx {
    Jump,
    Coin,
    Bump,
    BreakBrick,
    PowerUpAppear,
    PowerUp,
    Stomp,
    Kick,
    Fireball,
    Shrink,
    OneUp,
    FlagClear,
    BowserFall,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarioSave {
    pub selected_stage: usize,
    pub cleared: [bool; MARIO_TOTAL_STAGES],
    pub high_score: u64,
    pub five_lives: bool,
    #[serde(default)]
    pub auto_run: bool,
}

impl Default for MarioSave {
    fn default() -> Self {
        Self {
            selected_stage: 0,
            cleared: [false; MARIO_TOTAL_STAGES],
            high_score: 0,
            five_lives: true,
            auto_run: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MarioInput {
    pub move_x: f32,
    pub crouch: bool,
    pub run_held: bool,
    pub fire_pressed: bool,
    pub jump_pressed: bool,
    pub jump_held: bool,
}

#[derive(Clone, Debug)]
pub struct MarioHero {
    pub x: f32,
    pub y: f32, // foot center
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub form: MarioForm,
    pub grounded: bool,
    pub on_plat: Option<usize>,
    pub coyote_t: f32,
    pub jump_buf_t: f32,
    pub crouching: bool,
    pub skidding: bool,
    pub star_t: f32,
    pub invuln_t: f32,
    pub hit_flash: f32,
    pub fire_cd: f32,
    pub fire_anim_t: f32,
    pub lives: u32,
    pub run_phase: f32,
    pub flag_slide_t: f32,
    pub flag_done: bool,
    pub dead_t: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MarioEnemyState {
    Walk,
    Squashed(f32),
    ShellIdle,
    ShellMoving,
    Flipped,
}

#[derive(Clone, Debug)]
pub struct MarioEnemy {
    pub kind: MarioEnemyKind,
    pub x: f32,
    pub y: f32, // foot center
    pub base_y: f32,
    pub vx: f32,
    pub vy: f32,
    pub facing: f32,
    pub state: MarioEnemyState,
    pub hp: i32,
    pub fire_cd: f32,
    pub jump_cd: f32,
    pub plant_phase: f32,
    pub alive: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarioItemKind {
    SuperMushroom,
    FireFlower,
    SuperStar,
    OneUpMushroom,
}

#[derive(Clone, Debug)]
pub struct MarioItem {
    pub kind: MarioItemKind,
    pub x: f32,
    pub y: f32, // foot center
    pub vx: f32,
    pub vy: f32,
    pub emerge_t: f32,
    pub alive: bool,
}

#[derive(Clone, Debug)]
pub struct MarioFireball {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub friendly: bool,
    pub age: f32,
    pub alive: bool,
}

#[derive(Clone, Debug)]
pub struct MarioMovingPlat {
    pub x: f32,
    pub y: f32,
    pub prev_x: f32,
    pub prev_y: f32,
    pub w: f32,
    pub base_x: f32,
    pub base_y: f32,
    pub dx: f32,
    pub dy: f32,
    pub speed: f32,
    pub phase: f32,
}

#[derive(Clone, Debug)]
pub struct MarioBump {
    pub col: usize,
    pub row: usize,
    pub age: f32,
}

#[derive(Clone, Debug)]
pub struct MarioCoinPop {
    pub x: f32,
    pub y: f32,
    pub vy: f32,
    pub age: f32,
}

#[derive(Clone, Debug)]
pub struct MarioDebris {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub age: f32,
    pub color: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct MarioPopup {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: [u8; 3],
    pub age: f32,
    pub max_age: f32,
}

#[derive(Clone, Debug)]
pub struct MarioGame {
    pub save: MarioSave,
    pub screen: MarioScreen,
    pub outcome: MarioOutcome,
    pub stage_idx: usize,
    pub def: MarioStageDef,
    pub tiles: Vec<MarioTile>,
    pub paused: bool,
    pub qa_freeze: bool,
    pub dirty_save: bool,
    pub time: f32,
    pub hitstop_t: f32,
    pub screen_shake: f32,
    pub stage_timer: f32,
    pub cam_x: f32,
    pub score: u64,
    pub coins: u32,
    pub stomp_combo: u32,
    pub shell_combo: u32,
    pub checkpoint_hit: bool,
    pub warp_used: bool,
    pub clear_time_bonus: u64,
    pub clear_firework_bonus: u64,
    pub no_death_bonus: u64,
    pub deaths_in_stage: u32,
    pub low_time_warned: bool,
    pub multi_coins: Vec<(usize, usize, u8, f32)>,
    pub flag_y: f32,
    pub bridge_collapse_col: Option<usize>,
    pub bridge_collapse_t: f32,
    pub hero: MarioHero,
    pub enemies: Vec<MarioEnemy>,
    pub items: Vec<MarioItem>,
    pub fireballs: Vec<MarioFireball>,
    pub moving_plats: Vec<MarioMovingPlat>,
    pub bumps: Vec<MarioBump>,
    pub coin_pops: Vec<MarioCoinPop>,
    pub debris: Vec<MarioDebris>,
    pub popups: Vec<MarioPopup>,
    pub sfx_queue: Vec<MarioSfx>,
}

impl MarioGame {
    pub fn new(save: MarioSave) -> Self {
        let idx = save.selected_stage.min(MARIO_TOTAL_STAGES - 1);
        let def = stage_def(idx);
        let lives = if save.five_lives { 5 } else { 3 };
        let tiles = def.tiles.clone();
        let hero = Self::make_hero(&def, MarioForm::Small, lives);
        let mut g = Self {
            save,
            screen: MarioScreen::Title,
            outcome: MarioOutcome::Playing,
            stage_idx: idx,
            def,
            tiles,
            paused: false,
            qa_freeze: false,
            dirty_save: false,
            time: 0.0,
            hitstop_t: 0.0,
            screen_shake: 0.0,
            stage_timer: 400.0,
            cam_x: 0.0,
            score: 0,
            coins: 0,
            stomp_combo: 0,
            shell_combo: 0,
            checkpoint_hit: false,
            warp_used: false,
            clear_time_bonus: 0,
            clear_firework_bonus: 0,
            no_death_bonus: 0,
            deaths_in_stage: 0,
            low_time_warned: false,
            multi_coins: Vec::new(),
            flag_y: 4.0 * MARIO_TILE,
            bridge_collapse_col: None,
            bridge_collapse_t: 0.0,
            hero,
            enemies: Vec::new(),
            items: Vec::new(),
            fireballs: Vec::new(),
            moving_plats: Vec::new(),
            bumps: Vec::new(),
            coin_pops: Vec::new(),
            debris: Vec::new(),
            popups: Vec::new(),
            sfx_queue: Vec::new(),
        };
        g.populate_stage();
        g
    }

    fn make_hero(def: &MarioStageDef, form: MarioForm, lives: u32) -> MarioHero {
        MarioHero {
            x: (def.spawn_col + 0.5) * MARIO_TILE,
            y: (def.spawn_row + 1.0) * MARIO_TILE,
            vx: 0.0,
            vy: 0.0,
            facing: 1.0,
            form,
            grounded: true,
            on_plat: None,
            coyote_t: 0.10,
            jump_buf_t: 0.0,
            crouching: false,
            skidding: false,
            star_t: 0.0,
            invuln_t: 0.0,
            hit_flash: 0.0,
            fire_cd: 0.0,
            fire_anim_t: 0.0,
            lives,
            run_phase: 0.0,
            flag_slide_t: 0.0,
            flag_done: false,
            dead_t: 0.0,
        }
    }

    fn populate_stage(&mut self) {
        self.enemies.clear();
        self.items.clear();
        self.fireballs.clear();
        self.moving_plats.clear();
        self.bumps.clear();
        self.coin_pops.clear();
        self.debris.clear();
        self.popups.clear();
        self.flag_y = 4.0 * MARIO_TILE;
        self.bridge_collapse_col = None;
        self.bridge_collapse_t = 0.0;

        for sp in &self.def.enemies {
            let x = (sp.col as f32 + 0.5) * MARIO_TILE;
            let y = (sp.row as f32 + 1.0) * MARIO_TILE;
            let (vx, hp) = match sp.kind {
                MarioEnemyKind::Goomba => (-86.0, 1),
                MarioEnemyKind::GreenKoopa => (-82.0, 1),
                MarioEnemyKind::RedKoopa => (-88.0, 1),
                MarioEnemyKind::PiranhaPlant => (0.0, 1),
                MarioEnemyKind::Podoboo => (0.0, 99),
                MarioEnemyKind::Bowser => (-62.0, 12),
            };
            self.enemies.push(MarioEnemy {
                kind: sp.kind,
                x,
                y,
                base_y: y,
                vx,
                vy: 0.0,
                facing: -1.0,
                state: MarioEnemyState::Walk,
                hp,
                fire_cd: 1.5,
                jump_cd: 2.2,
                plant_phase: sp.col as f32 * 0.7,
                alive: true,
            });
        }
        for mp in &self.def.moving_plats {
            self.moving_plats.push(MarioMovingPlat {
                x: mp.x,
                y: mp.y,
                prev_x: mp.x,
                prev_y: mp.y,
                w: mp.w,
                base_x: mp.x,
                base_y: mp.y,
                dx: mp.dx,
                dy: mp.dy,
                speed: mp.speed,
                phase: mp.phase,
            });
        }
    }

    pub fn select_stage(&mut self, idx: usize) {
        self.save.selected_stage = idx.min(MARIO_TOTAL_STAGES - 1);
        self.stage_idx = self.save.selected_stage;
        self.def = stage_def(self.stage_idx);
        self.tiles = self.def.tiles.clone();
        self.dirty_save = true;
    }

    pub fn set_five_lives(&mut self, v: bool) {
        self.save.five_lives = v;
        self.dirty_save = true;
    }

    pub fn toggle_auto_run(&mut self) {
        self.save.auto_run = !self.save.auto_run;
        self.dirty_save = true;
    }

    pub fn stage_rank(&self) -> &'static str {
        if self.deaths_in_stage == 0 && self.stage_timer >= 200.0 {
            "S"
        } else if self.deaths_in_stage <= 1 {
            "A"
        } else {
            "B"
        }
    }

    pub fn start_stage(&mut self, idx: usize) {
        let keep_form = if self.outcome == MarioOutcome::StageClear {
            self.hero.form
        } else {
            MarioForm::Small
        };
        let lives = if self.outcome == MarioOutcome::StageClear && self.hero.lives > 0 {
            self.hero.lives
        } else if self.save.five_lives {
            5
        } else {
            3
        };
        self.stage_idx = idx.min(MARIO_TOTAL_STAGES - 1);
        self.save.selected_stage = self.stage_idx;
        self.def = stage_def(self.stage_idx);
        self.tiles = self.def.tiles.clone();
        self.hero = Self::make_hero(&self.def, keep_form, lives);
        if self.outcome != MarioOutcome::StageClear {
            self.score = 0;
            self.coins = 0;
        }
        self.stomp_combo = 0;
        self.shell_combo = 0;
        self.checkpoint_hit = false;
        self.warp_used = false;
        self.clear_time_bonus = 0;
        self.clear_firework_bonus = 0;
        self.no_death_bonus = 0;
        self.deaths_in_stage = 0;
        self.low_time_warned = false;
        self.multi_coins.clear();
        self.hitstop_t = 0.0;
        self.screen_shake = 0.0;
        self.stage_timer = 400.0;
        self.cam_x = 0.0;
        self.paused = false;
        self.qa_freeze = false;
        self.outcome = MarioOutcome::Playing;
        self.screen = MarioScreen::Playing;
        self.sfx_queue.clear();
        self.populate_stage();
        self.dirty_save = true;
    }

    pub fn restart_stage(&mut self) {
        self.outcome = MarioOutcome::Playing;
        self.start_stage(self.stage_idx);
    }

    pub fn next_stage(&mut self) {
        let n = (self.stage_idx + 1).min(MARIO_TOTAL_STAGES - 1);
        self.start_stage(n);
    }

    pub fn back_to_title(&mut self) {
        self.screen = MarioScreen::Title;
        self.paused = false;
        self.qa_freeze = false;
        self.outcome = MarioOutcome::Playing;
    }

    pub fn toggle_pause(&mut self) {
        if self.screen == MarioScreen::Playing && self.outcome == MarioOutcome::Playing {
            self.paused = !self.paused;
        }
    }

    #[inline]
    pub fn tile_at(&self, col: i32, row: i32) -> MarioTile {
        if col < 0 || row < 0 || col >= self.def.cols as i32 || row >= MARIO_ROWS as i32 {
            return MarioTile::Empty;
        }
        self.tiles[row as usize * self.def.cols + col as usize]
    }

    fn set_tile(&mut self, col: usize, row: usize, t: MarioTile) {
        if col < self.def.cols && row < MARIO_ROWS {
            self.tiles[row * self.def.cols + col] = t;
        }
    }

    fn emit_sfx(&mut self, sfx: MarioSfx) {
        if self.sfx_queue.len() < 12 {
            self.sfx_queue.push(sfx);
        }
    }

    fn add_score(&mut self, pts: u64) {
        self.score += pts;
        if self.score > self.save.high_score {
            self.save.high_score = self.score;
            self.dirty_save = true;
        }
    }

    fn popup(&mut self, x: f32, y: f32, text: String, color: [u8; 3]) {
        self.popups.push(MarioPopup {
            x,
            y,
            text,
            color,
            age: 0.0,
            max_age: 0.9,
        });
    }

    fn add_coin(&mut self, x: f32, y: f32) {
        self.coins += 1;
        self.add_score(200);
        self.emit_sfx(MarioSfx::Coin);
        if self.coins % 100 == 0 {
            self.hero.lives += 1;
            self.popup(x, y - 24.0, "1UP!".to_string(), [108, 248, 128]);
            self.emit_sfx(MarioSfx::OneUp);
        }
    }

    pub fn step(&mut self, dt_raw: f32, input: MarioInput) {
        if self.screen != MarioScreen::Playing
            || self.paused
            || self.qa_freeze
            || self.outcome != MarioOutcome::Playing
        {
            return;
        }
        let dt = dt_raw.clamp(0.0, 0.04);
        self.screen_shake = (self.screen_shake - dt * 34.0).max(0.0);

        if self.hitstop_t > 0.0 {
            self.hitstop_t = (self.hitstop_t - dt).max(0.0);
            self.time += dt * 0.25;
            return;
        }

        self.time += dt;

        // Bridge collapse cutscene in 1-4!
        if self.bridge_collapse_col.is_some() {
            self.update_bridge_collapse(dt);
            self.update_effects(dt);
            return;
        }

        // Flagpole slide cutscene!
        if self.hero.flag_slide_t > 0.0 {
            self.update_flag_slide(dt);
            self.update_effects(dt);
            return;
        }

        // Death hop pause!
        if self.hero.dead_t > 0.0 {
            self.hero.dead_t -= dt;
            self.hero.vy += GRAVITY * 0.85 * dt;
            self.hero.y += self.hero.vy * dt;
            if self.hero.dead_t <= 0.0 {
                self.finish_life_loss();
            }
            return;
        }

        self.stage_timer = (self.stage_timer - dt * 1.4).max(0.0);
        if self.stage_timer < 100.0 && !self.low_time_warned {
            self.low_time_warned = true;
            self.popup(self.hero.x, self.hero.y - 68.0, "时间紧迫!".to_string(), [255, 118, 62]);
            self.emit_sfx(MarioSfx::Bump);
        }
        if self.stage_timer <= 0.0 {
            self.trigger_death();
            return;
        }
        for (_, _, _, t) in &mut self.multi_coins {
            *t = (*t - dt).max(0.0);
        }

        self.update_moving_plats(dt);
        self.update_hero(dt, input);
        self.update_items(dt);
        self.update_enemies(dt, input.jump_held);
        self.update_fireballs(dt);
        self.update_firebars();
        self.update_effects(dt);
        self.update_camera();
    }

    fn update_moving_plats(&mut self, dt: f32) {
        let _ = dt;
        for mp in &mut self.moving_plats {
            mp.prev_x = mp.x;
            mp.prev_y = mp.y;
            let s = (self.time * mp.speed + mp.phase).sin();
            mp.x = mp.base_x + s * mp.dx;
            mp.y = mp.base_y + s * mp.dy;
        }
    }

    fn update_hero(&mut self, dt: f32, input: MarioInput) {
        let was_grounded = self.hero.grounded;
        let prev_vy = self.hero.vy;
        let h = &mut self.hero;
        h.star_t = (h.star_t - dt).max(0.0);
        h.invuln_t = (h.invuln_t - dt).max(0.0);
        h.hit_flash = (h.hit_flash - dt * 5.0).max(0.0);
        h.fire_cd = (h.fire_cd - dt).max(0.0);
        h.fire_anim_t = (h.fire_anim_t - dt).max(0.0);
        h.crouching = input.crouch && h.grounded && h.form != MarioForm::Small;

        // Carry hero on moving platform
        if let Some(pi) = h.on_plat {
            if let Some(mp) = self.moving_plats.get(pi) {
                h.x += mp.x - mp.prev_x;
                h.y = mp.y;
            }
        }

        // Horizontal accel, sprint, skid, friction
        let mx = if h.crouching { 0.0 } else { input.move_x.clamp(-1.0, 1.0) };
        let max_spd = if input.run_held { RUN_MAX } else { WALK_MAX }
            * if h.star_t > 0.0 { 1.16 } else { 1.0 };
        let accel = if h.grounded { GROUND_ACCEL } else { AIR_ACCEL };
        h.skidding = false;
        if mx.abs() > 0.1 {
            let dir = mx.signum();
            if h.vx.abs() > 40.0 && h.vx.signum() != dir {
                h.skidding = h.grounded;
                h.vx += dir * accel * 1.9 * dt;
            } else {
                h.vx = (h.vx + dir * accel * dt).clamp(-max_spd, max_spd);
            }
            if h.grounded {
                h.facing = dir;
            }
            h.run_phase += dt * (h.vx.abs() * 0.048);
        } else {
            let drag = if h.grounded { FRICTION } else { FRICTION * 0.25 } * dt;
            if h.vx.abs() <= drag {
                h.vx = 0.0;
            } else {
                h.vx -= h.vx.signum() * drag;
            }
        }

        // Coyote time & jump buffer
        if h.grounded {
            h.coyote_t = 0.10;
            self.stomp_combo = 0;
        } else {
            h.coyote_t = (h.coyote_t - dt).max(0.0);
        }
        if input.jump_pressed {
            h.jump_buf_t = 0.12;
        } else {
            h.jump_buf_t = (h.jump_buf_t - dt).max(0.0);
        }

        let mut jumped = false;
        if h.jump_buf_t > 0.0 && h.coyote_t > 0.0 {
            let speed_bonus = (h.vx.abs() / RUN_MAX).clamp(0.0, 1.0) * 75.0;
            h.vy = -(655.0 + speed_bonus);
            h.grounded = false;
            h.on_plat = None;
            h.coyote_t = 0.0;
            h.jump_buf_t = 0.0;
            jumped = true;
        }

        // Variable jump height gravity
        let g = if !input.jump_held && h.vy < -220.0 {
            GRAVITY * 2.1
        } else {
            GRAVITY
        };
        h.vy = (h.vy + g * dt).min(980.0);

        // Move X & resolve tile collisions
        let cols = self.def.cols as i32;
        let is_solid = |col: i32, row: i32| -> bool {
            col >= 0
                && row >= 0
                && col < cols
                && row < MARIO_ROWS as i32
                && self.tiles[row as usize * self.def.cols + col as usize].is_solid()
        };
        let hh = h.form.height(h.crouching);
        let max_x = self.def.cols as f32 * MARIO_TILE - HERO_HALF_W;
        let next_x = (h.x + h.vx * dt).clamp(self.cam_x + HERO_HALF_W, max_x);
        let mut resolved_x = next_x;
        let top_row = ((h.y - hh + 4.0) / MARIO_TILE).floor() as i32;
        let bot_row = ((h.y - 4.0) / MARIO_TILE).floor() as i32;
        if h.vx > 0.0 {
            let col = ((next_x + HERO_HALF_W) / MARIO_TILE).floor() as i32;
            for r in top_row..=bot_row {
                if is_solid(col, r) {
                    resolved_x = col as f32 * MARIO_TILE - HERO_HALF_W - 0.1;
                    h.vx = 0.0;
                    break;
                }
            }
        } else if h.vx < 0.0 {
            let col = ((next_x - HERO_HALF_W) / MARIO_TILE).floor() as i32;
            for r in top_row..=bot_row {
                if is_solid(col, r) {
                    resolved_x = (col + 1) as f32 * MARIO_TILE + HERO_HALF_W + 0.1;
                    h.vx = 0.0;
                    break;
                }
            }
        }
        h.x = resolved_x;

        // Move Y & resolve tile / moving-platform collisions
        let prev_y = h.y;
        let next_y = h.y + h.vy * dt;
        let left_col = ((h.x - HERO_HALF_W + 3.0) / MARIO_TILE).floor() as i32;
        let right_col = ((h.x + HERO_HALF_W - 3.0) / MARIO_TILE).floor() as i32;
        h.grounded = false;
        h.on_plat = None;
        let mut bumped_cell: Option<(usize, usize)> = None;
        let mut hidden_cell: Option<(usize, usize)> = None;

        if h.vy >= 0.0 {
            let foot_row = (next_y / MARIO_TILE).floor() as i32;
            let mut hit_floor = false;
            for c in left_col..=right_col {
                if is_solid(c, foot_row) && prev_y <= foot_row as f32 * MARIO_TILE + 12.0 {
                    h.y = foot_row as f32 * MARIO_TILE;
                    h.vy = 0.0;
                    h.grounded = true;
                    hit_floor = true;
                    break;
                }
            }
            if !hit_floor {
                for (pi, mp) in self.moving_plats.iter().enumerate() {
                    if h.x + HERO_HALF_W > mp.x && h.x - HERO_HALF_W < mp.x + mp.w {
                        if prev_y <= mp.prev_y + 10.0 && next_y >= mp.y {
                            h.y = mp.y;
                            h.vy = 0.0;
                            h.grounded = true;
                            h.on_plat = Some(pi);
                            hit_floor = true;
                            break;
                        }
                    }
                }
            }
            if !hit_floor {
                h.y = next_y;
            }
        } else {
            let head_row = ((next_y - hh) / MARIO_TILE).floor() as i32;
            let center_col = (h.x / MARIO_TILE).floor() as i32;
            let hit_hidden_1up = center_col >= 0
                && head_row >= 0
                && center_col < cols
                && head_row < MARIO_ROWS as i32
                && self.tiles[head_row as usize * self.def.cols + center_col as usize] == MarioTile::Hidden1Up
                && prev_y - hh >= (head_row + 1) as f32 * MARIO_TILE - 12.0;
            if hit_hidden_1up && head_row >= 0 && center_col >= 0 {
                let c_u = center_col as usize;
                let r_u = head_row as usize;
                self.tiles[r_u * self.def.cols + c_u] = MarioTile::Used;
                h.y = (head_row + 1) as f32 * MARIO_TILE + hh;
                h.vy = 40.0;
                hidden_cell = Some((c_u, r_u));
            } else {
            let lc_hit = is_solid(left_col, head_row);
            let rc_hit = is_solid(right_col, head_row);
            if lc_hit && !rc_hit {
                let overlap = (left_col + 1) as f32 * MARIO_TILE - (h.x - HERO_HALF_W);
                if overlap < 11.0 {
                    h.x += overlap + 0.5;
                    h.y = next_y;
                } else {
                    h.y = (head_row + 1) as f32 * MARIO_TILE + hh;
                    h.vy = 40.0;
                    if head_row >= 0 && left_col >= 0 {
                        bumped_cell = Some((left_col as usize, head_row as usize));
                    }
                }
            } else if rc_hit && !lc_hit {
                let overlap = (h.x + HERO_HALF_W) - right_col as f32 * MARIO_TILE;
                if overlap < 11.0 {
                    h.x -= overlap + 0.5;
                    h.y = next_y;
                } else {
                    h.y = (head_row + 1) as f32 * MARIO_TILE + hh;
                    h.vy = 40.0;
                    if head_row >= 0 && right_col >= 0 {
                        bumped_cell = Some((right_col as usize, head_row as usize));
                    }
                }
            } else if lc_hit || rc_hit {
                h.y = (head_row + 1) as f32 * MARIO_TILE + hh;
                h.vy = 40.0;
                let center_col = (h.x / MARIO_TILE).floor().max(0.0) as usize;
                let pick_col = if is_solid(center_col as i32, head_row) {
                    center_col
                } else {
                    left_col.max(0) as usize
                };
                if head_row >= 0 {
                    bumped_cell = Some((pick_col, head_row as usize));
                }
            } else {
                h.y = next_y;
            }
            }
        }

        // Secret green pipe warp shortcut (crouch on glowing pipe top!)
        let mut warp_dst: Option<(f32, f32)> = None;
        if !self.warp_used && input.crouch && h.grounded {
            if let Some((ec, er, dst_c, dst_r)) = self.def.warp_pipe {
                if h.x >= ec as f32 * MARIO_TILE - 4.0
                    && h.x <= (ec + 2) as f32 * MARIO_TILE + 4.0
                    && (h.y - er as f32 * MARIO_TILE).abs() < 10.0
                {
                    let tx = (dst_c as f32 + 1.0) * MARIO_TILE;
                    let ty = dst_r as f32 * MARIO_TILE;
                    h.x = tx;
                    h.y = ty;
                    h.vx = 0.0;
                    h.vy = -340.0;
                    h.grounded = false;
                    h.invuln_t = 1.2;
                    warp_dst = Some((tx, ty));
                }
            }
        }

        // Fireball shooting!
        let mut fire_shot: Option<(f32, f32, f32)> = None;
        if input.fire_pressed && h.form == MarioForm::Fire && h.fire_cd <= 0.0 {
            let active_friendly = self.fireballs.iter().filter(|f| f.alive && f.friendly).count();
            if active_friendly < 2 {
                h.fire_cd = 0.20;
                h.fire_anim_t = 0.18;
                fire_shot = Some((h.x + h.facing * 20.0, h.y - hh * 0.62, h.facing));
            }
        }

        // Check special tile touches: Lava, FlagPole, Axe!
        let hx = h.x;
        let hy = h.y;
        let landed_hard = !was_grounded && h.grounded && prev_vy > 340.0;
        let skidding_now = h.skidding;
        let skid_vx = h.vx;
        let h_col = (hx / MARIO_TILE).floor() as i32;
        if landed_hard && self.debris.len() < 48 {
            let dust_col = if self.stage_idx == 3 { [198, 186, 174] } else { [236, 232, 222] };
            for dir in [-1.0_f32, 1.0_f32] {
                self.debris.push(MarioDebris {
                    x: hx + dir * 10.0,
                    y: hy - 3.0,
                    vx: dir * 75.0,
                    vy: -110.0,
                    age: 0.42,
                    color: dust_col,
                });
            }
        }
        if skidding_now && self.debris.len() < 40 && (self.time * 30.0) as i32 % 3 == 0 {
            self.debris.push(MarioDebris {
                x: hx,
                y: hy - 4.0,
                vx: skid_vx * 0.25,
                vy: -90.0,
                age: 0.55,
                color: [242, 240, 232],
            });
        }
        if !self.checkpoint_hit && hx >= self.def.checkpoint_col as f32 * MARIO_TILE {
            self.checkpoint_hit = true;
            self.popup(hx, hy - 68.0, "存档点!".to_string(), [255, 224, 72]);
            self.emit_sfx(MarioSfx::OneUp);
        }
        let h_row_foot = ((hy - 6.0) / MARIO_TILE).floor() as i32;
        let h_row_mid = ((hy - hh * 0.5) / MARIO_TILE).floor() as i32;
        let touch_lava = self.tile_at(h_col, h_row_foot) == MarioTile::Lava;
        let touch_flag = matches!(
            self.tile_at(h_col, h_row_mid),
            MarioTile::FlagPole | MarioTile::FlagTop
        ) || matches!(
            self.tile_at(h_col, h_row_foot),
            MarioTile::FlagPole | MarioTile::FlagTop
        );
        let touch_axe = self.tile_at(h_col, h_row_mid) == MarioTile::Axe
            || self.tile_at(h_col, h_row_foot) == MarioTile::Axe;
        let axe_cell = (h_col.max(0) as usize, h_row_mid.max(0) as usize);

        if jumped {
            self.emit_sfx(MarioSfx::Jump);
        }
        if let Some((bc, br)) = bumped_cell {
            self.bump_tile(bc, br);
        }
        if let Some((hc, hr)) = hidden_cell {
            let cx = (hc as f32 + 0.5) * MARIO_TILE;
            let ty = hr as f32 * MARIO_TILE;
            self.bumps.push(MarioBump { col: hc, row: hr, age: 0.0 });
            self.items.push(MarioItem {
                kind: MarioItemKind::OneUpMushroom,
                x: cx,
                y: ty,
                vx: 112.0,
                vy: 0.0,
                emerge_t: 0.42,
                alive: true,
            });
            self.popup(cx, ty - 28.0, "隐藏 1UP砖!".to_string(), [108, 248, 128]);
            self.emit_sfx(MarioSfx::PowerUpAppear);
        }
        if let Some((fx, fy, dir)) = fire_shot {
            self.fireballs.push(MarioFireball {
                x: fx,
                y: fy,
                vx: dir * 560.0,
                vy: 140.0,
                friendly: true,
                age: 0.0,
                alive: true,
            });
            self.emit_sfx(MarioSfx::Fireball);
        }
        if let Some((tx, ty)) = warp_dst {
            self.warp_used = true;
            let max_cam = (self.def.cols as f32 * MARIO_TILE - MARIO_DESIGN_W).max(0.0);
            self.cam_x = (tx - MARIO_DESIGN_W * 0.35).clamp(0.0, max_cam);
            for _ in 0..10 {
                self.add_coin(tx, ty);
            }
            for k in 0..3 {
                self.coin_pops.push(MarioCoinPop {
                    x: tx + (k as f32 - 1.0) * 26.0,
                    y: ty - 20.0,
                    vy: -410.0,
                    age: 0.0,
                });
            }
            self.popup(tx, ty - 76.0, "密道大丰收! +10金币".to_string(), [255, 224, 68]);
            self.emit_sfx(MarioSfx::Shrink);
            return;
        }
        if touch_axe {
            self.trigger_axe_clear(axe_cell.0, axe_cell.1);
            return;
        }
        if touch_flag {
            self.trigger_flag_clear();
            return;
        }
        if touch_lava || self.hero.y > MARIO_DESIGN_H + 64.0 {
            self.trigger_death();
        }
    }

    fn bump_tile(&mut self, col: usize, row: usize) {
        let tile = self.tile_at(col as i32, row as i32);
        let cx = (col as f32 + 0.5) * MARIO_TILE;
        let top_y = row as f32 * MARIO_TILE;

        // Bump-kill enemies standing directly above the bumped tile!
        let mut bumped_kills = Vec::new();
        for (i, e) in self.enemies.iter_mut().enumerate() {
            if !e.alive || e.kind == MarioEnemyKind::Bowser || e.kind == MarioEnemyKind::PiranhaPlant || e.kind == MarioEnemyKind::Podoboo {
                continue;
            }
            if (e.x - cx).abs() < MARIO_TILE * 0.72 && (e.y - top_y).abs() < 18.0 {
                e.state = MarioEnemyState::Flipped;
                e.vy = -380.0;
                e.vx = if e.x >= cx { 120.0 } else { -120.0 };
                bumped_kills.push((e.x, e.y));
                let _ = i;
            }
        }
        for (ex, ey) in bumped_kills {
            self.add_score(200);
            self.popup(ex, ey - 28.0, "200".to_string(), [255, 240, 128]);
            self.emit_sfx(MarioSfx::Kick);
        }

        match tile {
            MarioTile::QuestionCoin => {
                self.set_tile(col, row, MarioTile::Used);
                self.bumps.push(MarioBump { col, row, age: 0.0 });
                self.coin_pops.push(MarioCoinPop {
                    x: cx,
                    y: top_y - 4.0,
                    vy: -420.0,
                    age: 0.0,
                });
                self.add_coin(cx, top_y);
            }
            MarioTile::QuestionPower => {
                self.set_tile(col, row, MarioTile::Used);
                self.bumps.push(MarioBump { col, row, age: 0.0 });
                let kind = if self.hero.form == MarioForm::Small {
                    MarioItemKind::SuperMushroom
                } else {
                    MarioItemKind::FireFlower
                };
                self.items.push(MarioItem {
                    kind,
                    x: cx,
                    y: top_y,
                    vx: 118.0,
                    vy: 0.0,
                    emerge_t: 0.42,
                    alive: true,
                });
                self.emit_sfx(MarioSfx::PowerUpAppear);
            }
            MarioTile::QuestionStar => {
                self.set_tile(col, row, MarioTile::Used);
                self.bumps.push(MarioBump { col, row, age: 0.0 });
                self.items.push(MarioItem {
                    kind: MarioItemKind::SuperStar,
                    x: cx,
                    y: top_y,
                    vx: 185.0,
                    vy: -360.0,
                    emerge_t: 0.36,
                    alive: true,
                });
                self.emit_sfx(MarioSfx::PowerUpAppear);
            }
            MarioTile::Question1Up => {
                self.set_tile(col, row, MarioTile::Used);
                self.bumps.push(MarioBump { col, row, age: 0.0 });
                self.items.push(MarioItem {
                    kind: MarioItemKind::OneUpMushroom,
                    x: cx,
                    y: top_y,
                    vx: 118.0,
                    vy: 0.0,
                    emerge_t: 0.42,
                    alive: true,
                });
                self.emit_sfx(MarioSfx::PowerUpAppear);
            }
            MarioTile::BrickMultiCoin => {
                self.bumps.push(MarioBump { col, row, age: 0.0 });
                let pos = self.multi_coins.iter().position(|e| e.0 == col && e.1 == row);
                let idx = match pos {
                    Some(i) => i,
                    None => {
                        self.multi_coins.push((col, row, 6, 4.0));
                        self.multi_coins.len() - 1
                    }
                };
                if self.multi_coins[idx].2 > 0 {
                    self.multi_coins[idx].2 -= 1;
                    self.coin_pops.push(MarioCoinPop {
                        x: cx,
                        y: top_y - 4.0,
                        vy: -420.0,
                        age: 0.0,
                    });
                    self.add_coin(cx, top_y);
                    if self.multi_coins[idx].2 == 0 || self.multi_coins[idx].3 <= 0.0 {
                        self.set_tile(col, row, MarioTile::Used);
                    }
                } else {
                    self.set_tile(col, row, MarioTile::Used);
                    self.emit_sfx(MarioSfx::Bump);
                }
            }
            MarioTile::Brick => {
                if self.hero.form != MarioForm::Small {
                    self.set_tile(col, row, MarioTile::Empty);
                    let bc = self.def.palette.brick;
                    for (vx, vy) in [(-150.0, -480.0), (150.0, -480.0), (-110.0, -280.0), (110.0, -280.0)] {
                        self.debris.push(MarioDebris {
                            x: cx,
                            y: top_y + 24.0,
                            vx,
                            vy,
                            age: 0.0,
                            color: bc,
                        });
                    }
                    self.hitstop_t = self.hitstop_t.max(0.032);
                    self.screen_shake = self.screen_shake.max(5.5);
                    self.add_score(50);
                    self.emit_sfx(MarioSfx::BreakBrick);
                } else {
                    self.bumps.push(MarioBump { col, row, age: 0.0 });
                    self.emit_sfx(MarioSfx::Bump);
                }
            }
            _ => {
                self.bumps.push(MarioBump { col, row, age: 0.0 });
                self.emit_sfx(MarioSfx::Bump);
            }
        }
    }

    fn update_items(&mut self, dt: f32) {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let hh = self.hero.form.height(self.hero.crouching);
        let mut collected = Vec::new();

        for it in &mut self.items {
            if !it.alive {
                continue;
            }
            if it.emerge_t > 0.0 {
                it.emerge_t = (it.emerge_t - dt).max(0.0);
                continue;
            }
            if it.kind != MarioItemKind::FireFlower {
                it.vy = (it.vy + GRAVITY * 0.85 * dt).min(650.0);
                let nx = it.x + it.vx * dt;
                let side_col = ((nx + it.vx.signum() * 14.0) / MARIO_TILE).floor() as i32;
                let mid_row = ((it.y - 16.0) / MARIO_TILE).floor() as i32;
                if self.tiles.get((mid_row.max(0) as usize) * self.def.cols + side_col.max(0) as usize).is_some_and(|t| t.is_solid()) && side_col >= 0 && side_col < self.def.cols as i32 {
                    it.vx = -it.vx;
                } else {
                    it.x = nx;
                }
                let ny = it.y + it.vy * dt;
                let foot_row = (ny / MARIO_TILE).floor() as i32;
                let col = (it.x / MARIO_TILE).floor() as i32;
                if col >= 0 && col < self.def.cols as i32 && foot_row >= 0 && foot_row < MARIO_ROWS as i32
                    && self.tiles[foot_row as usize * self.def.cols + col as usize].is_solid()
                {
                    it.y = foot_row as f32 * MARIO_TILE;
                    it.vy = if it.kind == MarioItemKind::SuperStar {
                        -460.0
                    } else {
                        0.0
                    };
                } else {
                    it.y = ny;
                }
                if it.y > MARIO_DESIGN_H + 80.0 {
                    it.alive = false;
                    continue;
                }
            }
            if (it.x - hx).abs() < 28.0 && it.y > hy - hh && it.y - 32.0 < hy {
                it.alive = false;
                collected.push((it.kind, it.x, it.y));
            }
        }
        self.items.retain(|it| it.alive);
        for (kind, ix, iy) in collected {
            match kind {
                MarioItemKind::SuperMushroom => {
                    if self.hero.form == MarioForm::Small {
                        self.hero.form = MarioForm::Big;
                        self.hitstop_t = self.hitstop_t.max(0.16);
                    }
                    self.add_score(1000);
                    self.popup(ix, iy - 32.0, "1000 变大!".to_string(), [255, 224, 72]);
                    self.emit_sfx(MarioSfx::PowerUp);
                }
                MarioItemKind::FireFlower => {
                    self.hero.form = MarioForm::Fire;
                    self.hitstop_t = self.hitstop_t.max(0.16);
                    self.add_score(1000);
                    self.popup(ix, iy - 32.0, "1000 火花!".to_string(), [255, 138, 48]);
                    self.emit_sfx(MarioSfx::PowerUp);
                }
                MarioItemKind::SuperStar => {
                    self.hero.star_t = 10.0;
                    self.add_score(1000);
                    self.popup(ix, iy - 32.0, "无敌星 10秒!".to_string(), [255, 240, 82]);
                    self.emit_sfx(MarioSfx::PowerUp);
                }
                MarioItemKind::OneUpMushroom => {
                    self.hero.lives += 1;
                    self.popup(ix, iy - 32.0, "1UP!".to_string(), [108, 248, 128]);
                    self.emit_sfx(MarioSfx::OneUp);
                }
            }
        }
    }

    fn update_enemies(&mut self, dt: f32, jump_held: bool) {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let hh = self.hero.form.height(self.hero.crouching);
        let h_vy = self.hero.vy;
        let star = self.hero.star_t > 0.0;
        let cols = self.def.cols as i32;
        let mut hero_bounce = false;
        let mut hero_hurt = false;
        let mut score_pops: Vec<(f32, f32, u64, String)> = Vec::new();
        let mut sfx_list: Vec<MarioSfx> = Vec::new();
        let mut bowser_shots: Vec<(f32, f32)> = Vec::new();
        let mut shell_hits: Vec<(usize, f32, f32)> = Vec::new();
        let mut lava_splashes: Vec<(f32, f32, usize)> = Vec::new();
        let mut req_hitstop = 0.0_f32;
        let mut req_shake = 0.0_f32;

        let active_left = self.cam_x - 160.0;
        let active_right = self.cam_x + MARIO_DESIGN_W + 240.0;

        for i in 0..self.enemies.len() {
            let e = &mut self.enemies[i];
            if !e.alive {
                continue;
            }
            if e.state == MarioEnemyState::Flipped {
                let prev_ey = e.y;
                e.vy += GRAVITY * dt;
                e.x += e.vx * dt;
                e.y += e.vy * dt;
                if e.kind == MarioEnemyKind::Bowser && prev_ey < 12.6 * MARIO_TILE && e.y >= 12.6 * MARIO_TILE {
                    lava_splashes.push((e.x, 12.8 * MARIO_TILE, 8));
                    req_shake = req_shake.max(6.5);
                }
                if e.y > MARIO_DESIGN_H + 120.0 {
                    e.alive = false;
                }
                continue;
            }
            if let MarioEnemyState::Squashed(t) = e.state {
                let nt = t - dt;
                if nt <= 0.0 {
                    e.alive = false;
                } else {
                    e.state = MarioEnemyState::Squashed(nt);
                }
                continue;
            }
            if e.x < active_left || e.x > active_right {
                continue;
            }

            match e.kind {
                MarioEnemyKind::PiranhaPlant => {
                    if (e.x - hx).abs() >= 68.0 || e.y < e.base_y - 4.0 {
                        e.plant_phase += dt * 1.9;
                    }
                    let lift = (e.plant_phase.sin() * 0.5 + 0.5) * 44.0;
                    e.y = e.base_y - lift;
                }
                MarioEnemyKind::Podoboo => {
                    let prev_py = e.y;
                    e.plant_phase += dt * 2.1;
                    let arc = e.plant_phase.sin().max(0.0);
                    e.y = e.base_y - arc * 265.0;
                    if prev_py >= 13.0 * MARIO_TILE && e.y < 13.0 * MARIO_TILE {
                        lava_splashes.push((e.x, 13.0 * MARIO_TILE, 3));
                    }
                }
                MarioEnemyKind::Bowser => {
                    e.facing = if hx < e.x { -1.0 } else { 1.0 };
                    e.x += e.vx * dt;
                    let min_bx = 93.0 * MARIO_TILE;
                    let max_bx = 105.0 * MARIO_TILE;
                    if e.x < min_bx || e.x > max_bx {
                        e.vx = -e.vx;
                        e.x = e.x.clamp(min_bx, max_bx);
                    }
                    e.jump_cd -= dt;
                    if e.jump_cd <= 0.0 && e.y >= e.base_y - 1.0 {
                        e.vy = -440.0;
                        e.jump_cd = if e.hp <= 6 { 1.9 } else { 2.6 };
                    }
                    if e.y < e.base_y || e.vy < 0.0 {
                        e.vy += GRAVITY * 0.85 * dt;
                        e.y += e.vy * dt;
                        if e.y >= e.base_y {
                            e.y = e.base_y;
                            e.vy = 0.0;
                            req_shake = req_shake.max(4.0);
                        }
                    }
                    e.fire_cd -= dt;
                    if e.fire_cd <= 0.0 {
                        e.fire_cd = if e.hp <= 6 { 1.35 } else { 1.9 };
                        bowser_shots.push((e.x - 42.0, e.y - 44.0));
                        sfx_list.push(MarioSfx::Fireball);
                    }
                }
                _ => {
                    if e.state != MarioEnemyState::ShellIdle {
                        let nx = e.x + e.vx * dt;
                        let side_col = ((nx + e.vx.signum() * 18.0) / MARIO_TILE).floor() as i32;
                        let mid_row = ((e.y - 20.0) / MARIO_TILE).floor() as i32;
                        let wall = side_col >= 0
                            && side_col < cols
                            && mid_row >= 0
                            && mid_row < MARIO_ROWS as i32
                            && self.tiles[mid_row as usize * self.def.cols + side_col as usize].is_solid();
                        let cliff = e.kind == MarioEnemyKind::RedKoopa
                            && e.state == MarioEnemyState::Walk
                            && side_col >= 0
                            && side_col < cols
                            && ((e.y + 4.0) / MARIO_TILE).floor() as i32 >= 0
                            && (((e.y + 4.0) / MARIO_TILE).floor() as usize) < MARIO_ROWS
                            && !self.tiles[((e.y + 4.0) / MARIO_TILE).floor() as usize * self.def.cols + side_col as usize].is_solid();
                        if wall || cliff {
                            if wall && e.state == MarioEnemyState::ShellMoving {
                                sfx_list.push(MarioSfx::Bump);
                                req_shake = req_shake.max(2.2);
                                lava_splashes.push((e.x + e.vx.signum() * 14.0, e.y - 16.0, 2));
                            }
                            e.vx = -e.vx;
                        } else {
                            e.x = nx;
                        }
                        e.facing = if e.vx >= 0.0 { 1.0 } else { -1.0 };
                    }
                    // Gravity for ground enemies
                    e.vy = (e.vy + GRAVITY * 0.9 * dt).min(680.0);
                    let ny = e.y + e.vy * dt;
                    let col = (e.x / MARIO_TILE).floor() as i32;
                    let foot_row = (ny / MARIO_TILE).floor() as i32;
                    if col >= 0
                        && col < cols
                        && foot_row >= 0
                        && foot_row < MARIO_ROWS as i32
                        && self.tiles[foot_row as usize * self.def.cols + col as usize].is_solid()
                    {
                        e.y = foot_row as f32 * MARIO_TILE;
                        e.vy = 0.0;
                    } else {
                        e.y = ny;
                    }
                    if e.y > MARIO_DESIGN_H + 80.0 {
                        e.alive = false;
                        continue;
                    }
                    if e.state == MarioEnemyState::ShellMoving {
                        shell_hits.push((i, e.x, e.y));
                    }
                }
            }

            // Hero vs Enemy collision
            let (ew, eh) = match e.kind {
                MarioEnemyKind::Bowser => (42.0, 74.0),
                MarioEnemyKind::GreenKoopa | MarioEnemyKind::RedKoopa => {
                    if matches!(e.state, MarioEnemyState::ShellIdle | MarioEnemyState::ShellMoving) {
                        (18.0, 30.0)
                    } else {
                        (18.0, 48.0)
                    }
                }
                _ => (18.0, 34.0),
            };
            if (hx - e.x).abs() < ew + HERO_HALF_W - 4.0 && hy > e.y - eh && hy - hh < e.y {
                if star && e.kind != MarioEnemyKind::Podoboo {
                    e.state = MarioEnemyState::Flipped;
                    e.vy = -420.0;
                    e.vx = if e.x >= hx { 180.0 } else { -180.0 };
                    score_pops.push((e.x, e.y - 36.0, 200, "200".to_string()));
                    sfx_list.push(MarioSfx::Kick);
                    req_shake = req_shake.max(4.0);
                    continue;
                }
                if e.state == MarioEnemyState::ShellIdle {
                    let dir = if hx <= e.x { 1.0 } else { -1.0 };
                    e.state = MarioEnemyState::ShellMoving;
                    e.vx = dir * 560.0;
                    e.x += dir * 16.0;
                    self.shell_combo = 0;
                    sfx_list.push(MarioSfx::Kick);
                    req_shake = req_shake.max(3.5);
                    score_pops.push((e.x, e.y - 32.0, 400, "400".to_string()));
                    continue;
                }
                let can_stomp = !matches!(e.kind, MarioEnemyKind::PiranhaPlant | MarioEnemyKind::Podoboo | MarioEnemyKind::Bowser)
                    && h_vy > 0.0
                    && hy < e.y - eh * 0.35;
                if can_stomp {
                    hero_bounce = true;
                    req_hitstop = req_hitstop.max(0.030);
                    req_shake = req_shake.max(3.0);
                    const LADDER: [u64; 10] = [100, 200, 400, 500, 800, 1000, 2000, 4000, 5000, 8000];
                    if (self.stomp_combo as usize) >= LADDER.len() {
                        self.hero.lives += 1;
                        score_pops.push((e.x, e.y - 34.0, 0, "1UP!".to_string()));
                        sfx_list.push(MarioSfx::OneUp);
                    } else {
                        let pts = LADDER[self.stomp_combo as usize];
                        score_pops.push((e.x, e.y - 34.0, pts, pts.to_string()));
                    }
                    self.stomp_combo += 1;
                    if matches!(e.kind, MarioEnemyKind::GreenKoopa | MarioEnemyKind::RedKoopa) {
                        if e.state == MarioEnemyState::Walk {
                            e.state = MarioEnemyState::ShellIdle;
                            e.vx = 0.0;
                        } else {
                            e.state = MarioEnemyState::ShellIdle;
                            e.vx = 0.0;
                        }
                    } else {
                        e.state = MarioEnemyState::Squashed(0.38);
                        e.vx = 0.0;
                    }
                    sfx_list.push(MarioSfx::Stomp);
                } else {
                    hero_hurt = true;
                }
            }
        }

        // Moving Koopa shell bowls through other enemies!
        for (si, sx, sy) in shell_hits {
            for j in 0..self.enemies.len() {
                if j == si || !self.enemies[j].alive {
                    continue;
                }
                if self.enemies[j].state == MarioEnemyState::Flipped
                    || matches!(self.enemies[j].state, MarioEnemyState::Squashed(_))
                    || matches!(self.enemies[j].kind, MarioEnemyKind::Podoboo | MarioEnemyKind::Bowser)
                {
                    continue;
                }
                if (self.enemies[j].x - sx).abs() < 34.0 && (self.enemies[j].y - sy).abs() < 36.0 {
                    let (ex, ey) = (self.enemies[j].x, self.enemies[j].y);
                    self.enemies[j].state = MarioEnemyState::Flipped;
                    self.enemies[j].vy = -420.0;
                    self.enemies[j].vx = if ex >= sx { 180.0 } else { -180.0 };
                    const LADDER: [u64; 10] = [100, 200, 400, 500, 800, 1000, 2000, 4000, 5000, 8000];
                    if (self.shell_combo as usize) >= LADDER.len() {
                        self.hero.lives += 1;
                        score_pops.push((ex, ey - 32.0, 0, "1UP!".to_string()));
                        sfx_list.push(MarioSfx::OneUp);
                    } else {
                        let pts = LADDER[self.shell_combo as usize];
                        score_pops.push((ex, ey - 32.0, pts, format!("{pts}!")));
                    }
                    self.shell_combo += 1;
                    sfx_list.push(MarioSfx::Kick);
                    req_hitstop = req_hitstop.max(0.025);
                    req_shake = req_shake.max(4.5);
                }
            }
        }

        for (bx, by) in bowser_shots {
            self.fireballs.push(MarioFireball {
                x: bx,
                y: by,
                vx: -340.0,
                vy: 0.0,
                friendly: false,
                age: 0.0,
                alive: true,
            });
        }
        for (lx, ly, count) in lava_splashes {
            for k in 0..count {
                let spread = (k as f32 - (count as f32 - 1.0) * 0.5) * 44.0;
                let col = if k % 2 == 0 { [255, 128, 28] } else { [255, 228, 72] };
                self.debris.push(MarioDebris {
                    x: lx + spread * 0.14,
                    y: ly,
                    vx: spread,
                    vy: -260.0 - (k % 3) as f32 * 55.0,
                    age: 0.05,
                    color: col,
                });
            }
        }
        for (px, py, pts, txt) in score_pops {
            self.add_score(pts);
            self.popup(px, py, txt, [255, 240, 128]);
        }
        for s in sfx_list {
            self.emit_sfx(s);
        }
        if req_hitstop > 0.0 {
            self.hitstop_t = self.hitstop_t.max(req_hitstop);
        }
        if req_shake > 0.0 {
            self.screen_shake = self.screen_shake.max(req_shake);
        }
        if hero_bounce {
            self.hero.vy = if jump_held { -610.0 } else { -420.0 };
            self.hero.grounded = false;
        } else if hero_hurt {
            self.damage_hero();
        }
    }

    fn update_fireballs(&mut self, dt: f32) {
        let hx = self.hero.x;
        let hy = self.hero.y;
        let hh = self.hero.form.height(self.hero.crouching);
        let cols = self.def.cols as i32;
        let mut hero_hurt = false;
        let mut hits: Vec<(f32, f32, u64, String)> = Vec::new();
        let mut sparks: Vec<(f32, f32)> = Vec::new();
        let mut bowser_enraged = false;
        let mut kick_sfx = false;

        for f in &mut self.fireballs {
            if !f.alive {
                continue;
            }
            f.age += dt;
            if f.age > 3.2 {
                f.alive = false;
                continue;
            }
            if f.friendly {
                f.vy = (f.vy + GRAVITY * 0.85 * dt).min(640.0);
                let nx = f.x + f.vx * dt;
                let ny = f.y + f.vy * dt;
                let sc = (nx / MARIO_TILE).floor() as i32;
                let sr = (ny / MARIO_TILE).floor() as i32;
                if sc >= 0 && sc < cols && sr >= 0 && sr < MARIO_ROWS as i32
                    && self.tiles[sr as usize * self.def.cols + sc as usize].is_solid()
                {
                    let prev_r = (f.y / MARIO_TILE).floor() as i32;
                    if prev_r < sr {
                        f.y = sr as f32 * MARIO_TILE - 6.0;
                        f.vy = -340.0;
                    } else {
                        sparks.push((f.x, f.y));
                        f.alive = false;
                        continue;
                    }
                } else {
                    f.x = nx;
                    f.y = ny;
                }
                for e in &mut self.enemies {
                    if !e.alive || matches!(e.state, MarioEnemyState::Flipped | MarioEnemyState::Squashed(_)) || e.kind == MarioEnemyKind::Podoboo {
                        continue;
                    }
                    let rad = if e.kind == MarioEnemyKind::Bowser { 46.0 } else { 26.0 };
                    if (e.x - f.x).abs() < rad && f.y > e.y - 68.0 && f.y < e.y + 8.0 {
                        sparks.push((f.x, f.y));
                        f.alive = false;
                        kick_sfx = true;
                        let prev_hp = e.hp;
                        e.hp -= 1;
                        if e.kind == MarioEnemyKind::Bowser && prev_hp > 6 && e.hp <= 6 && e.hp > 0 {
                            bowser_enraged = true;
                            hits.push((e.x, e.y - 88.0, 0, "库巴暴怒!".to_string()));
                        }
                        if e.hp <= 0 {
                            e.state = MarioEnemyState::Flipped;
                            e.vy = -420.0;
                            e.vx = f.vx.signum() * 160.0;
                            let pts = if e.kind == MarioEnemyKind::Bowser { 5000 } else { 200 };
                            hits.push((e.x, e.y - 36.0, pts, pts.to_string()));
                        } else {
                            hits.push((f.x, f.y - 14.0, 50, "50".to_string()));
                        }
                        break;
                    }
                }
            } else {
                f.x += f.vx * dt;
                if (f.x - hx).abs() < 28.0 && f.y > hy - hh && f.y < hy {
                    f.alive = false;
                    hero_hurt = true;
                }
            }
        }
        self.fireballs.retain(|f| f.alive);
        for (sx, sy) in sparks {
            for k in 0..3 {
                let ang = k as f32 * 2.1 + 0.5;
                self.debris.push(MarioDebris {
                    x: sx,
                    y: sy,
                    vx: ang.cos() * 150.0,
                    vy: -130.0 - k as f32 * 35.0,
                    age: 0.35,
                    color: if k % 2 == 0 { [255, 168, 42] } else { [255, 238, 112] },
                });
            }
        }
        for (x, y, pts, txt) in hits {
            self.add_score(pts);
            self.popup(x, y, txt, [255, 224, 96]);
        }
        if kick_sfx {
            self.emit_sfx(MarioSfx::Kick);
        }
        if bowser_enraged {
            self.screen_shake = self.screen_shake.max(6.5);
        }
        if hero_hurt && self.hero.star_t <= 0.0 {
            self.damage_hero();
        }
    }

    fn update_firebars(&mut self) {
        if self.hero.star_t > 0.0 || self.hero.invuln_t > 0.0 {
            return;
        }
        let hx = self.hero.x;
        let hy = self.hero.y - self.hero.form.height(self.hero.crouching) * 0.5;
        let mut hurt = false;
        for fb in &self.def.firebars {
            let cx = (fb.col as f32 + 0.5) * MARIO_TILE;
            let cy = (fb.row as f32 + 0.5) * MARIO_TILE;
            let ang = self.time * fb.speed;
            for k in 1..=fb.count {
                let r = k as f32 * 24.0;
                let bx = cx + ang.cos() * r;
                let by = cy + ang.sin() * r;
                if (bx - hx).hypot(by - hy) < 19.0 {
                    hurt = true;
                    break;
                }
            }
        }
        if hurt {
            self.damage_hero();
        }
    }

    fn damage_hero(&mut self) {
        if self.hero.invuln_t > 0.0 || self.hero.star_t > 0.0 {
            return;
        }
        if self.hero.form != MarioForm::Small {
            self.hero.form = MarioForm::Small;
            self.hero.invuln_t = 1.6;
            self.hero.hit_flash = 1.0;
            self.screen_shake = self.screen_shake.max(6.0);
            self.popup(self.hero.x, self.hero.y - 48.0, "缩小!".to_string(), [255, 168, 92]);
            self.emit_sfx(MarioSfx::Shrink);
        } else {
            self.trigger_death();
        }
    }

    fn trigger_death(&mut self) {
        if self.hero.dead_t > 0.0 {
            return;
        }
        self.hero.dead_t = 0.85;
        self.hero.vy = -560.0;
        self.hero.vx = 0.0;
        self.screen_shake = self.screen_shake.max(7.0);
        self.emit_sfx(MarioSfx::Shrink);
    }

    fn finish_life_loss(&mut self) {
        self.deaths_in_stage += 1;
        if self.hero.lives <= 1 {
            self.hero.lives = 0;
            self.outcome = MarioOutcome::GameOver;
        } else {
            let next_lives = self.hero.lives - 1;
            self.tiles = self.def.tiles.clone();
            self.multi_coins.clear();
            self.hero = Self::make_hero(&self.def, MarioForm::Small, next_lives);
            if self.checkpoint_hit {
                let cp_x = (self.def.checkpoint_col as f32 + 0.5) * MARIO_TILE;
                let cp_row = if self.stage_idx == 3 { 11.0 } else { 12.0 };
                self.hero.x = cp_x;
                self.hero.y = cp_row * MARIO_TILE;
                let max_cam = (self.def.cols as f32 * MARIO_TILE - MARIO_DESIGN_W).max(0.0);
                self.cam_x = (cp_x - MARIO_DESIGN_W * 0.25).clamp(0.0, max_cam);
            } else {
                self.cam_x = 0.0;
            }
            self.hero.invuln_t = 1.6;
            self.stage_timer = 400.0;
            self.low_time_warned = false;
            self.populate_stage();
        }
    }

    fn trigger_flag_clear(&mut self) {
        let ratio = ((12.0 * MARIO_TILE - self.hero.y) / (9.0 * MARIO_TILE)).clamp(0.0, 1.0);
        let bonus = if ratio >= 0.85 {
            5000
        } else if ratio >= 0.60 {
            2000
        } else if ratio >= 0.35 {
            800
        } else if ratio >= 0.15 {
            400
        } else {
            100
        };
        self.add_score(bonus);
        self.popup(self.hero.x, self.hero.y - 68.0, format!("+{bonus}!"), [255, 240, 96]);
        self.hero.flag_slide_t = 0.85;
        self.hero.vx = 0.0;
        self.hero.vy = 0.0;
        self.emit_sfx(MarioSfx::FlagClear);
    }

    fn update_flag_slide(&mut self, dt: f32) {
        self.hero.flag_slide_t -= dt;
        let pole_bottom = 12.0 * MARIO_TILE;
        self.hero.y = (self.hero.y + 320.0 * dt).min(pole_bottom);
        self.flag_y = (self.flag_y + 320.0 * dt).min(pole_bottom - 36.0);
        if self.hero.flag_slide_t <= 0.0 {
            self.complete_stage();
        }
    }

    fn trigger_axe_clear(&mut self, col: usize, row: usize) {
        self.set_tile(col, row, MarioTile::Empty);
        if let Some((b0, _)) = self.def.bridge_cols {
            self.bridge_collapse_col = Some(b0);
            self.bridge_collapse_t = 0.0;
        } else {
            self.complete_stage();
        }
        self.add_score(5000);
        self.popup(self.hero.x, self.hero.y - 64.0, "+5000 斩断铁桥!".to_string(), [255, 224, 72]);
        self.emit_sfx(MarioSfx::BowserFall);
        self.screen_shake = self.screen_shake.max(8.5);
    }

    fn update_bridge_collapse(&mut self, dt: f32) {
        let Some(mut cur) = self.bridge_collapse_col else {
            return;
        };
        let end = self.def.bridge_cols.map(|(_, b1)| b1).unwrap_or(cur);
        self.bridge_collapse_t -= dt;
        if self.bridge_collapse_t <= 0.0 {
            self.bridge_collapse_t = 0.065;
            if cur <= end {
                self.set_tile(cur, 10, MarioTile::Empty);
                self.debris.push(MarioDebris {
                    x: (cur as f32 + 0.5) * MARIO_TILE,
                    y: 10.5 * MARIO_TILE,
                    vx: -40.0,
                    vy: -120.0,
                    age: 0.0,
                    color: [176, 126, 62],
                });
                cur += 1;
                self.bridge_collapse_col = Some(cur);
                self.screen_shake = self.screen_shake.max(6.0);
                // Drop Bowser when bridge under him disappears!
                for e in &mut self.enemies {
                    if e.kind == MarioEnemyKind::Bowser && e.state != MarioEnemyState::Flipped {
                        if (e.x / MARIO_TILE).floor() as usize <= cur {
                            e.state = MarioEnemyState::Flipped;
                            e.vy = 180.0;
                            e.vx = 0.0;
                        }
                    }
                }
            } else {
                self.bridge_collapse_col = None;
                self.complete_stage();
            }
        }
    }

    fn complete_stage(&mut self) {
        let timer_int = self.stage_timer.ceil().max(0.0) as u32;
        let time_bonus = timer_int as u64 * 50;
        self.clear_time_bonus = time_bonus;
        self.no_death_bonus = if self.deaths_in_stage == 0 { 2000 } else { 0 };
        self.add_score(time_bonus + self.no_death_bonus);
        // Classic FC firework bonus when timer last digit is 1, 3, or 6!
        let last_digit = timer_int % 10;
        let fw_count = if matches!(last_digit, 1 | 3 | 6) { last_digit } else { 0 };
        self.clear_firework_bonus = fw_count as u64 * 500;
        if self.clear_firework_bonus > 0 {
            self.add_score(self.clear_firework_bonus);
            self.popup(
                self.hero.x,
                self.hero.y - 104.0,
                format!("烟花奖励 +{}!", self.clear_firework_bonus),
                [255, 232, 92],
            );
        }
        // Celebratory firework debris burst
        let colors = [[255, 224, 62], [255, 92, 62], [96, 238, 128], [96, 212, 255]];
        let burst_total = fw_count.max(4) as usize;
        for i in 0..burst_total {
            let col = colors[i % colors.len()];
            let ang = i as f32 * (std::f32::consts::TAU / burst_total as f32) + 0.4;
            self.debris.push(MarioDebris {
                x: self.hero.x + ang.cos() * 32.0,
                y: self.hero.y - 96.0,
                vx: ang.cos() * 140.0,
                vy: -320.0 + ang.sin() * 80.0,
                age: 0.0,
                color: col,
            });
        }
        self.save.cleared[self.stage_idx] = true;
        self.dirty_save = true;
        self.outcome = if self.stage_idx + 1 >= MARIO_TOTAL_STAGES {
            MarioOutcome::CampaignVictory
        } else {
            MarioOutcome::StageClear
        };
    }

    fn update_effects(&mut self, dt: f32) {
        for b in &mut self.bumps {
            b.age += dt;
        }
        self.bumps.retain(|b| b.age < 0.16);
        for c in &mut self.coin_pops {
            c.age += dt;
            c.vy += GRAVITY * 0.72 * dt;
            c.y += c.vy * dt;
        }
        self.coin_pops.retain(|c| c.age < 0.58);
        for d in &mut self.debris {
            d.age += dt;
            d.vy += GRAVITY * 0.9 * dt;
            d.x += d.vx * dt;
            d.y += d.vy * dt;
        }
        self.debris.retain(|d| d.age < 0.95);
        for p in &mut self.popups {
            p.age += dt;
            p.y -= 44.0 * dt;
        }
        self.popups.retain(|p| p.age < p.max_age);
    }

    fn update_camera(&mut self) {
        let max_cam = (self.def.cols as f32 * MARIO_TILE - MARIO_DESIGN_W).max(0.0);
        let desired = (self.hero.x - MARIO_DESIGN_W * 0.36).clamp(0.0, max_cam);
        if desired > self.cam_x {
            self.cam_x = desired;
        }
    }

    pub fn qa_setup_overworld_showcase(&mut self) {
        self.outcome = MarioOutcome::Playing;
        self.start_stage(0);
        self.qa_freeze = true;
        self.score = 12_400;
        self.coins = 18;
        self.stage_timer = 342.0;
        self.hero.form = MarioForm::Fire;
        self.hero.x = 12.5 * MARIO_TILE;
        self.hero.y = 10.6 * MARIO_TILE;
        self.hero.grounded = false;
        self.cam_x = 5.0 * MARIO_TILE;
        self.fireballs.push(MarioFireball {
            x: 15.2 * MARIO_TILE,
            y: 11.4 * MARIO_TILE,
            vx: 560.0,
            vy: -120.0,
            friendly: true,
            age: 0.1,
            alive: true,
        });
        self.coin_pops.push(MarioCoinPop {
            x: 14.5 * MARIO_TILE,
            y: 8.1 * MARIO_TILE,
            vy: -260.0,
            age: 0.12,
        });
        self.popup(14.5 * MARIO_TILE, 7.0 * MARIO_TILE, "200".to_string(), [255, 240, 128]);
    }

    pub fn qa_setup_castle_showcase(&mut self) {
        self.outcome = MarioOutcome::Playing;
        self.start_stage(3);
        self.qa_freeze = true;
        self.score = 38_600;
        self.coins = 42;
        self.stage_timer = 265.0;
        self.hero.form = MarioForm::Fire;
        self.hero.x = 93.5 * MARIO_TILE;
        self.hero.y = 10.0 * MARIO_TILE;
        self.cam_x = 80.5 * MARIO_TILE;
        self.fireballs.push(MarioFireball {
            x: 98.5 * MARIO_TILE,
            y: 8.9 * MARIO_TILE,
            vx: -340.0,
            vy: 0.0,
            friendly: false,
            age: 0.2,
            alive: true,
        });
        self.popup(101.5 * MARIO_TILE, 6.0 * MARIO_TILE, "库巴!".to_string(), [255, 168, 72]);
    }

    pub fn qa_force_clear(&mut self) {
        self.complete_stage();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_four_stages_valid_with_flag_or_bowser_axe() {
        for i in 0..MARIO_TOTAL_STAGES {
            let d = stage_def(i);
            assert_eq!(d.index, i);
            assert_eq!(d.tiles.len(), d.cols * MARIO_ROWS);
            assert!(d.flag_col.is_some() || d.axe_col.is_some());
        }
        assert!(stage_def(3).enemies.iter().any(|e| e.kind == MarioEnemyKind::Bowser));
    }

    #[test]
    fn variable_jump_and_coyote_time_work() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.hero.grounded = false;
        g.hero.coyote_t = 0.08;
        g.step(1.0 / 60.0, MarioInput { jump_pressed: true, jump_held: true, ..Default::default() });
        assert!(g.hero.vy < -500.0, "coyote jump should launch upward");
        assert!(g.sfx_queue.contains(&MarioSfx::Jump));

        let mut g_short = g.clone();
        for _ in 0..10 {
            g.step(1.0 / 60.0, MarioInput { jump_held: true, ..Default::default() });
            g_short.step(1.0 / 60.0, MarioInput { jump_held: false, ..Default::default() });
        }
        assert!(g.hero.y < g_short.hero.y, "holding jump should reach higher apex");
    }

    #[test]
    fn question_block_spawns_mushroom_and_powers_up_to_big_and_fire() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.bump_tile(14, 9); // QuestionPower
        assert_eq!(g.tile_at(14, 9), MarioTile::Used);
        assert_eq!(g.items[0].kind, MarioItemKind::SuperMushroom);
        g.items[0].emerge_t = 0.0;
        g.hero.x = g.items[0].x;
        g.hero.y = g.items[0].y;
        g.step(1.0 / 60.0, MarioInput::default());
        assert_eq!(g.hero.form, MarioForm::Big);

        g.bump_tile(86, 9); // second QuestionPower gives FireFlower when Big!
        assert_eq!(g.items[0].kind, MarioItemKind::FireFlower);
        g.hitstop_t = 0.0;
        g.items[0].emerge_t = 0.0;
        g.hero.x = g.items[0].x;
        g.hero.y = g.items[0].y;
        g.step(1.0 / 60.0, MarioInput::default());
        assert_eq!(g.hero.form, MarioForm::Fire);
    }

    #[test]
    fn big_mario_breaks_brick_and_bumping_defeats_enemy_above() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.hero.form = MarioForm::Big;
        g.enemies.clear();
        g.enemies.push(MarioEnemy {
            kind: MarioEnemyKind::Goomba,
            x: 13.5 * MARIO_TILE,
            y: 9.0 * MARIO_TILE,
            base_y: 9.0 * MARIO_TILE,
            vx: -80.0,
            vy: 0.0,
            facing: -1.0,
            state: MarioEnemyState::Walk,
            hp: 1,
            fire_cd: 0.0,
            jump_cd: 0.0,
            plant_phase: 0.0,
            alive: true,
        });
        g.bump_tile(13, 9);
        assert_eq!(g.tile_at(13, 9), MarioTile::Empty);
        assert_eq!(g.enemies[0].state, MarioEnemyState::Flipped);
        assert!(g.sfx_queue.contains(&MarioSfx::BreakBrick));
    }

    #[test]
    fn stomp_koopa_and_kick_shell_bowls_through_goomba() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.enemies.clear();
        g.enemies.push(MarioEnemy {
            kind: MarioEnemyKind::GreenKoopa,
            x: 200.0,
            y: 13.0 * MARIO_TILE,
            base_y: 13.0 * MARIO_TILE,
            vx: 0.0,
            vy: 0.0,
            facing: -1.0,
            state: MarioEnemyState::Walk,
            hp: 1,
            fire_cd: 0.0,
            jump_cd: 0.0,
            plant_phase: 0.0,
            alive: true,
        });
        g.enemies.push(MarioEnemy {
            kind: MarioEnemyKind::Goomba,
            x: 260.0,
            y: 13.0 * MARIO_TILE,
            base_y: 13.0 * MARIO_TILE,
            vx: 0.0,
            vy: 0.0,
            facing: -1.0,
            state: MarioEnemyState::Walk,
            hp: 1,
            fire_cd: 0.0,
            jump_cd: 0.0,
            plant_phase: 0.0,
            alive: true,
        });
        g.hero.x = 200.0;
        g.hero.y = 13.0 * MARIO_TILE - 34.0;
        g.hero.vy = 200.0;
        g.step(1.0 / 60.0, MarioInput::default());
        assert_eq!(g.enemies[0].state, MarioEnemyState::ShellIdle);

        // Kick shell right -> knocks Goomba!
        g.hitstop_t = 0.0;
        g.hero.x = 186.0;
        g.hero.y = 13.0 * MARIO_TILE;
        g.hero.vy = 0.0;
        g.step(1.0 / 60.0, MarioInput::default());
        assert_eq!(g.enemies[0].state, MarioEnemyState::ShellMoving);
        for _ in 0..10 {
            g.hitstop_t = 0.0;
            g.step(1.0 / 60.0, MarioInput::default());
        }
        assert_eq!(g.enemies[1].state, MarioEnemyState::Flipped);
    }

    #[test]
    fn fireball_defeats_enemy_and_star_grants_invincible_ko() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.hero.form = MarioForm::Fire;
        g.enemies.clear();
        g.enemies.push(MarioEnemy {
            kind: MarioEnemyKind::Goomba,
            x: g.hero.x + 120.0,
            y: g.hero.y,
            base_y: g.hero.y,
            vx: 0.0,
            vy: 0.0,
            facing: -1.0,
            state: MarioEnemyState::Walk,
            hp: 1,
            fire_cd: 0.0,
            jump_cd: 0.0,
            plant_phase: 0.0,
            alive: true,
        });
        g.step(1.0 / 60.0, MarioInput { fire_pressed: true, ..Default::default() });
        assert!(g.sfx_queue.contains(&MarioSfx::Fireball));
        for _ in 0..20 {
            g.step(1.0 / 60.0, MarioInput::default());
        }
        assert_eq!(g.enemies[0].state, MarioEnemyState::Flipped);

        g.hero.star_t = 5.0;
        g.enemies[0].state = MarioEnemyState::Walk;
        g.enemies[0].x = g.hero.x;
        g.enemies[0].y = g.hero.y;
        g.step(1.0 / 60.0, MarioInput::default());
        assert_eq!(g.enemies[0].state, MarioEnemyState::Flipped);
    }

    #[test]
    fn flagpole_clears_stage_and_bowser_axe_collapses_bridge() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        let fc = g.def.flag_col.unwrap();
        g.hero.x = (fc as f32 + 0.5) * MARIO_TILE;
        g.hero.y = 7.0 * MARIO_TILE;
        g.step(1.0 / 60.0, MarioInput::default());
        assert!(g.hero.flag_slide_t > 0.0);
        for _ in 0..70 {
            g.step(1.0 / 60.0, MarioInput::default());
        }
        assert_eq!(g.outcome, MarioOutcome::StageClear);

        g.start_stage(3); // 1-4 Bowser castle
        let ac = g.def.axe_col.unwrap();
        g.hero.x = (ac as f32 + 0.5) * MARIO_TILE;
        g.hero.y = 10.0 * MARIO_TILE;
        g.step(1.0 / 60.0, MarioInput::default());
        assert!(g.bridge_collapse_col.is_some());
        for _ in 0..100 {
            g.step(1.0 / 60.0, MarioInput::default());
        }
        assert_eq!(g.outcome, MarioOutcome::CampaignVictory);
    }

    #[test]
    fn combat_and_pickups_emit_chiptune_sfx_events() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.bump_tile(10, 9); // QuestionCoin
        assert!(g.sfx_queue.contains(&MarioSfx::Coin));
        assert_eq!(g.coins, 1);
    }

    #[test]
    fn checkpoint_respawns_mid_stage_after_life_loss() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        let cp_x = g.def.checkpoint_col as f32 * MARIO_TILE;
        g.hero.x = cp_x + 24.0;
        g.step(1.0 / 60.0, MarioInput::default());
        assert!(g.checkpoint_hit, "Crossing checkpoint column should activate checkpoint");

        g.finish_life_loss();
        assert!((g.hero.x - (cp_x + 24.0)).abs() < 2.0, "Respawn should happen at checkpoint");
        assert!(g.cam_x > 0.0);
    }

    #[test]
    fn multi_coin_brick_gives_multiple_coins_then_turns_used() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        assert_eq!(g.tile_at(72, 9), MarioTile::BrickMultiCoin);
        for k in 1..=6 {
            g.bump_tile(72, 9);
            assert_eq!(g.coins, k);
        }
        assert_eq!(g.tile_at(72, 9), MarioTile::Used);
    }

    #[test]
    fn stomp_combo_and_shell_ladder_award_escalating_points_and_time_bonus() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.enemies.clear();
        g.stomp_combo = 2; // next stomp awards 400
        g.enemies.push(MarioEnemy {
            kind: MarioEnemyKind::Goomba,
            x: 200.0,
            y: 13.0 * MARIO_TILE,
            base_y: 13.0 * MARIO_TILE,
            vx: 0.0,
            vy: 0.0,
            facing: -1.0,
            state: MarioEnemyState::Walk,
            hp: 1,
            fire_cd: 0.0,
            jump_cd: 0.0,
            plant_phase: 0.0,
            alive: true,
        });
        g.hero.x = 200.0;
        g.hero.y = 13.0 * MARIO_TILE - 34.0;
        g.hero.vy = 200.0;
        g.hero.grounded = false;
        let s0 = g.score;
        g.step(1.0 / 60.0, MarioInput::default());
        assert_eq!(g.score, s0 + 400);

        g.stage_timer = 100.0;
        g.complete_stage();
        assert_eq!(g.clear_time_bonus, 5000);
        assert!(g.score >= s0 + 5400);
    }

    #[test]
    fn jump_corner_forgiveness_nudges_past_brick_edge() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.enemies.clear();
        // Place hero slightly overlapping left edge of tile (10, 9) by ~6px while jumping upward
        g.hero.form = MarioForm::Small;
        g.hero.x = 10.0 * MARIO_TILE - HERO_HALF_W + 6.0;
        g.hero.y = 10.0 * MARIO_TILE + 40.0 + 2.0;
        g.hero.vy = -300.0;
        g.hero.grounded = false;
        let x0 = g.hero.x;
        g.step(1.0 / 60.0, MarioInput { jump_held: true, ..Default::default() });
        assert!(g.hero.x < x0, "Should nudge hero clear to the left of overhead brick edge");
        assert!(g.hero.vy < 0.0, "Should preserve upward momentum");
    }

    #[test]
    fn fireball_sets_throw_anim_and_spawns_impact_sparks() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.hero.form = MarioForm::Fire;
        g.enemies.clear();
        g.enemies.push(MarioEnemy {
            kind: MarioEnemyKind::Goomba,
            x: g.hero.x + 120.0,
            y: g.hero.y,
            base_y: g.hero.y,
            vx: 0.0,
            vy: 0.0,
            facing: -1.0,
            state: MarioEnemyState::Walk,
            hp: 1,
            fire_cd: 0.0,
            jump_cd: 0.0,
            plant_phase: 0.0,
            alive: true,
        });
        g.step(1.0 / 60.0, MarioInput { fire_pressed: true, ..Default::default() });
        assert!(g.hero.fire_anim_t > 0.0);
        for _ in 0..20 {
            g.step(1.0 / 60.0, MarioInput::default());
        }
        assert!(g.debris.iter().any(|d| d.color == [255, 168, 42] || d.color == [255, 238, 112]));
    }

    #[test]
    fn hidden_1up_block_is_passable_horizontally_and_reveals_on_upward_bump() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.enemies.clear();
        assert_eq!(g.tile_at(32, 9), MarioTile::Hidden1Up);
        assert!(!MarioTile::Hidden1Up.is_solid());

        // Walk right through col 32 at row 9 height — should not block horizontally
        g.hero.x = 31.6 * MARIO_TILE;
        g.hero.y = 10.0 * MARIO_TILE;
        g.hero.vy = 0.0;
        g.hero.vx = 200.0;
        g.step(1.0 / 60.0, MarioInput { move_x: 1.0, ..Default::default() });
        assert!(g.hero.x > 31.6 * MARIO_TILE);

        // Bump upward from underneath -> reveals Used block + OneUpMushroom!
        g.hero.form = MarioForm::Small;
        g.hero.x = 32.5 * MARIO_TILE;
        g.hero.y = 10.0 * MARIO_TILE + 40.0 + 2.0;
        g.hero.vy = -300.0;
        g.hero.grounded = false;
        g.step(1.0 / 60.0, MarioInput { jump_held: true, ..Default::default() });
        assert_eq!(g.tile_at(32, 9), MarioTile::Used);
        assert!(g.items.iter().any(|it| it.kind == MarioItemKind::OneUpMushroom));
    }

    #[test]
    fn flagpole_fireworks_award_bonus_on_fc_timer_digits() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.stage_timer = 123.0; // last digit 3 -> 3 fireworks * 500 = 1500
        g.complete_stage();
        assert_eq!(g.clear_firework_bonus, 1500);
        assert_eq!(g.clear_time_bonus, 6150);

        g.start_stage(0);
        g.stage_timer = 124.0; // last digit 4 -> 0 fireworks
        g.complete_stage();
        assert_eq!(g.clear_firework_bonus, 0);
    }

    #[test]
    fn moving_shell_wall_rebound_emits_bump_and_clear_awards_rank_and_no_death_bonus() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        g.enemies.clear();
        // Solid wall brick at col 20, row 12
        g.set_tile(20, 12, MarioTile::HardBlock);
        g.enemies.push(MarioEnemy {
            kind: MarioEnemyKind::GreenKoopa,
            x: 19.6 * MARIO_TILE,
            y: 13.0 * MARIO_TILE,
            base_y: 13.0 * MARIO_TILE,
            vx: 420.0,
            vy: 0.0,
            facing: 1.0,
            state: MarioEnemyState::ShellMoving,
            hp: 1,
            fire_cd: 0.0,
            jump_cd: 0.0,
            plant_phase: 0.0,
            alive: true,
        });
        g.hero.x = 12.0 * MARIO_TILE;
        g.cam_x = 8.0 * MARIO_TILE;
        g.step(1.0 / 60.0, MarioInput::default());
        assert!(g.enemies[0].vx < 0.0, "Shell should rebound off wall");
        assert!(g.sfx_queue.contains(&MarioSfx::Bump));

        g.stage_timer = 250.0;
        g.complete_stage();
        assert_eq!(g.no_death_bonus, 2000);
        assert_eq!(g.stage_rank(), "S");
    }

    #[test]
    fn crouching_on_secret_warp_pipe_teleports_and_awards_bonus_coins() {
        let mut g = MarioGame::new(MarioSave::default());
        g.start_stage(0);
        let (ec, er, dst_c, _) = g.def.warp_pipe.expect("1-1 must have secret warp pipe");
        g.hero.x = (ec as f32 + 1.0) * MARIO_TILE;
        g.hero.y = er as f32 * MARIO_TILE;
        g.hero.grounded = true;
        let c0 = g.coins;
        g.step(1.0 / 60.0, MarioInput { crouch: true, ..Default::default() });
        assert!(g.warp_used);
        assert_eq!(g.coins, c0 + 10);
        assert!((g.hero.x - (dst_c as f32 + 1.0) * MARIO_TILE).abs() < 4.0);
        assert!(g.popups.iter().any(|p| p.text.contains("密道")));
    }

    #[test]
    fn auto_run_toggle_and_legacy_save_deserialize() {
        let legacy = r#"{"selected_stage":1,"cleared":[true,false,false,false],"high_score":9900,"five_lives":true}"#;
        let save: MarioSave = serde_json::from_str(legacy).expect("legacy MarioSave must deserialize");
        assert!(!save.auto_run);
        let mut g = MarioGame::new(save);
        g.toggle_auto_run();
        assert!(g.save.auto_run && g.dirty_save);
    }
}
