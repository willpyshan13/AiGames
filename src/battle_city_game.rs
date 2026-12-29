//! 《经典坦克大战 · Battle City 1985 / 90版》60 FPS 平滑移动、转角吸附、半格碎砖、
//! 4 类敌坦 + 红闪道具车、8 种道具（含 90 版手枪与渡河小船）、自由选关与自建地图编辑器核心引擎。

use crate::battle_city_levels::{
    build_stage, enforce_hq_and_spawns, get_tile, set_hq_wall, set_tile, BcEnemyKind, BcTile,
    GRID_HALF, STAGE_ENEMIES, TANK_SIZE, TILE_PX, TOTAL_STAGES, WORLD_SIZE,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum BcScreen {
    #[default]
    Title,
    StageSelect,
    Editor,
    Playing,
    StageClear,
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BcDir {
    Up,
    Down,
    Left,
    Right,
}

impl BcDir {
    #[inline]
    pub fn vec(self) -> (f32, f32) {
        match self {
            Self::Up => (0.0, -1.0),
            Self::Down => (0.0, 1.0),
            Self::Left => (-1.0, 0.0),
            Self::Right => (1.0, 0.0),
        }
    }

    #[inline]
    pub fn is_horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    #[inline]
    pub fn all() -> [BcDir; 4] {
        [Self::Up, Self::Down, Self::Left, Self::Right]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BcPowerUpKind {
    Star,
    Helmet,
    Shovel,
    Clock,
    Bomb,
    ExtraLife,
    Pistol,
    Boat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BcEditorBrush {
    Brick,
    Steel,
    Bush,
    Water,
    Ice,
    Erase,
}

impl BcEditorBrush {
    pub const ALL: [BcEditorBrush; 6] = [
        Self::Brick,
        Self::Steel,
        Self::Bush,
        Self::Water,
        Self::Ice,
        Self::Erase,
    ];

    pub fn tile(self) -> BcTile {
        match self {
            Self::Brick => BcTile::Brick,
            Self::Steel => BcTile::Steel,
            Self::Bush => BcTile::Bush,
            Self::Water => BcTile::Water,
            Self::Ice => BcTile::Ice,
            Self::Erase => BcTile::Empty,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Brick => "砖墙",
            Self::Steel => "钢墙",
            Self::Bush => "丛林",
            Self::Water => "河流",
            Self::Ice => "冰面",
            Self::Erase => "橡皮",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BattleCitySave {
    pub high_score: u32,
    pub unlocked_stage: usize,
    pub mode_90: bool,
    pub control_joystick: bool,
    pub auto_fire: bool,
    pub sound_on: bool,
    pub custom_map: Vec<u8>,
}

impl Default for BattleCitySave {
    fn default() -> Self {
        Self {
            high_score: 20000,
            unlocked_stage: 1,
            mode_90: false,
            control_joystick: false,
            auto_fire: false,
            sound_on: true,
            custom_map: Vec::new(),
        }
    }
}

impl BattleCitySave {
    pub fn normalize(&mut self) {
        self.high_score = self.high_score.max(20000);
        self.unlocked_stage = self.unlocked_stage.clamp(1, TOTAL_STAGES);
        if self.custom_map.len() != GRID_HALF * GRID_HALF {
            self.custom_map.clear();
        }
    }
}

#[derive(Clone, Debug)]
pub struct BcPlayer {
    pub alive: bool,
    pub x: f32, // top-left corner in NES 208×208 space
    pub y: f32,
    pub dir: BcDir,
    pub tier: u8, // 0..=3 (3 = Lv3 double-shot + breaks steel!)
    pub shield_timer: f32,
    pub boat_shield: bool,
    pub tread_phase: f32,
    pub fire_cooldown: f32,
    pub respawn_timer: f32,
    pub ice_dir: Option<BcDir>,
    pub ice_slide_timer: f32,
}

impl Default for BcPlayer {
    fn default() -> Self {
        Self {
            alive: true,
            x: 8.0 * TILE_PX,
            y: 24.0 * TILE_PX,
            dir: BcDir::Up,
            tier: 0,
            shield_timer: 3.0,
            boat_shield: false,
            tread_phase: 0.0,
            fire_cooldown: 0.0,
            respawn_timer: 0.0,
            ice_dir: None,
            ice_slide_timer: 0.0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct BcEnemy {
    pub id: u32,
    pub kind: BcEnemyKind,
    pub x: f32,
    pub y: f32,
    pub dir: BcDir,
    pub hp: u8,
    pub is_bonus: bool,
    pub bonus_dropped: bool,
    pub fire_timer: f32,
    pub turn_timer: f32,
    pub tread_phase: f32,
}

#[derive(Clone, Debug)]
pub struct BcBullet {
    pub x: f32, // center point
    pub y: f32,
    pub dir: BcDir,
    pub speed: f32,
    pub friendly: bool,
    pub can_break_steel: bool,
}

#[derive(Clone, Debug)]
pub struct BcExplosion {
    pub x: f32, // center point
    pub y: f32,
    pub timer: f32,
    pub duration: f32,
    pub large: bool,
}

#[derive(Clone, Debug)]
pub struct BcPowerUp {
    pub kind: BcPowerUpKind,
    pub x: f32, // top-left corner of 16×16 icon
    pub y: f32,
    pub timer: f32,
}

#[derive(Clone, Debug)]
pub struct BcScorePopup {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub timer: f32,
    pub duration: f32,
}

#[derive(Clone, Debug)]
pub struct BcSpawnStar {
    pub x: f32,
    pub y: f32,
    pub timer: f32,
    pub kind: BcEnemyKind,
    pub is_bonus: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BcInput {
    pub move_dir: Option<BcDir>,
    pub fire_held: bool,
    pub fire_pressed: bool,
}

pub struct BattleCityGame {
    pub save: BattleCitySave,
    pub save_dirty: bool,
    pub screen: BcScreen,
    pub menu_cursor: usize,
    pub selected_stage: usize, // 0..35
    pub stage_idx: usize,      // 0..35
    pub playing_custom: bool,
    pub paused: bool,

    pub tiles: [BcTile; GRID_HALF * GRID_HALF],
    pub editor_tiles: [BcTile; GRID_HALF * GRID_HALF],
    pub editor_brush: BcEditorBrush,
    pub editor_big_brush: bool,

    pub player: BcPlayer,
    pub lives: u8,
    pub score: u32,
    pub eagle_destroyed: bool,
    pub eagle_bonus: u32,
    pub game_over_delay: f32,

    pub enemy_queue: Vec<(BcEnemyKind, bool)>,
    pub enemies: Vec<BcEnemy>,
    pub spawn_stars: Vec<BcSpawnStar>,
    pub spawn_gate_idx: usize,
    pub spawn_timer: f32,
    pub kills_by_kind: [u32; 4],

    pub bullets: Vec<BcBullet>,
    pub explosions: Vec<BcExplosion>,
    pub powerups: Vec<BcPowerUp>,
    pub popups: Vec<BcScorePopup>,

    pub shovel_timer: f32,
    pub freeze_timer: f32,
    pub anim_time: f32,
    pub next_id: u32,
    pub rng_state: u32,
    pub ui_dirty: bool,
}

impl BattleCityGame {
    pub fn new(mut save: BattleCitySave) -> Self {
        save.normalize();
        let st = build_stage(0);
        let editor_tiles = if save.custom_map.len() == GRID_HALF * GRID_HALF {
            let mut arr = [BcTile::Empty; GRID_HALF * GRID_HALF];
            for (i, &b) in save.custom_map.iter().enumerate() {
                arr[i] = BcTile::from_u8(b);
            }
            enforce_hq_and_spawns(&mut arr);
            arr
        } else {
            let mut arr = st.tiles;
            enforce_hq_and_spawns(&mut arr);
            arr
        };
        let mut g = Self {
            save,
            save_dirty: false,
            screen: BcScreen::Title,
            menu_cursor: 0,
            selected_stage: 0,
            stage_idx: 0,
            playing_custom: false,
            paused: false,
            tiles: st.tiles,
            editor_tiles,
            editor_brush: BcEditorBrush::Brick,
            editor_big_brush: true,
            player: BcPlayer::default(),
            lives: 3,
            score: 0,
            eagle_destroyed: false,
            eagle_bonus: 0,
            game_over_delay: 0.0,
            enemy_queue: Vec::new(),
            enemies: Vec::new(),
            spawn_stars: Vec::new(),
            spawn_gate_idx: 0,
            spawn_timer: 0.4,
            kills_by_kind: [0; 4],
            bullets: Vec::new(),
            explosions: Vec::new(),
            powerups: Vec::new(),
            popups: Vec::new(),
            shovel_timer: 0.0,
            freeze_timer: 0.0,
            anim_time: 0.0,
            next_id: 1,
            rng_state: 0x1357_9BDF,
            ui_dirty: true,
        };
        g.load_stage_internal(0, false, false);
        g
    }

    fn next_rand(&mut self) -> u32 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(1664525)
            .wrapping_add(1013904223);
        self.rng_state >> 16
    }

    pub fn start_new_campaign(&mut self, mode_90: bool, stage_idx: usize) {
        self.save.mode_90 = mode_90;
        self.save_dirty = true;
        self.lives = 3;
        self.score = 0;
        self.player.tier = if mode_90 { 1 } else { 0 };
        self.player.boat_shield = mode_90;
        self.load_stage_internal(stage_idx, false, true);
    }

    pub fn start_custom_map(&mut self) {
        self.save.custom_map = self.editor_tiles.iter().map(|t| t.to_u8()).collect();
        self.save_dirty = true;
        self.lives = 3;
        self.score = 0;
        self.player.tier = if self.save.mode_90 { 1 } else { 0 };
        self.player.boat_shield = self.save.mode_90;
        self.load_stage_internal(0, true, true);
    }

    pub fn restart_stage(&mut self) {
        let tier_keep = if self.save.mode_90 { 1 } else { 0 };
        let boat_keep = self.save.mode_90;
        self.lives = 3;
        self.player.tier = tier_keep;
        self.player.boat_shield = boat_keep;
        self.load_stage_internal(self.stage_idx, self.playing_custom, true);
    }

    pub fn next_stage(&mut self) {
        let next = if self.playing_custom {
            0
        } else {
            (self.stage_idx + 1) % TOTAL_STAGES
        };
        self.load_stage_internal(next, false, true);
    }

    fn load_stage_internal(&mut self, stage_idx: usize, custom: bool, enter_playing: bool) {
        let idx = stage_idx.min(TOTAL_STAGES - 1);
        let def = build_stage(idx);
        self.stage_idx = idx;
        self.selected_stage = idx;
        self.playing_custom = custom;
        self.tiles = if custom {
            let mut t = self.editor_tiles;
            enforce_hq_and_spawns(&mut t);
            t
        } else {
            def.tiles
        };
        self.paused = false;
        self.eagle_destroyed = false;
        self.eagle_bonus = 0;
        self.game_over_delay = 0.0;
        self.bullets.clear();
        self.explosions.clear();
        self.powerups.clear();
        self.popups.clear();
        self.enemies.clear();
        self.spawn_stars.clear();
        self.kills_by_kind = [0; 4];
        self.shovel_timer = 0.0;
        self.freeze_timer = 0.0;
        self.spawn_gate_idx = 0;
        self.spawn_timer = 0.35;

        let carry_tier = self.player.tier;
        let carry_boat = self.player.boat_shield;
        self.player = BcPlayer {
            tier: carry_tier,
            boat_shield: carry_boat,
            shield_timer: 3.0,
            ..BcPlayer::default()
        };

        self.enemy_queue = def
            .enemies
            .iter()
            .enumerate()
            .map(|(i, &k)| (k, matches!(i, 3 | 10 | 17)))
            .collect();

        if enter_playing {
            self.screen = BcScreen::Playing;
            // Start with 3 lively spawn stars immediately
            for _ in 0..3 {
                self.try_queue_spawn_star();
            }
        }
        self.ui_dirty = true;
    }

    pub fn remaining_enemies(&self) -> usize {
        self.enemy_queue.len() + self.enemies.len() + self.spawn_stars.len()
    }

    pub fn toggle_pause(&mut self) {
        if self.screen == BcScreen::Playing {
            self.paused = !self.paused;
            self.ui_dirty = true;
        }
    }

    pub fn paint_editor_half(&mut self, hc: usize, hr: usize) {
        let tile = self.editor_brush.tile();
        let (c0, r0, sz) = if self.editor_big_brush {
            ((hc / 2) * 2, (hr / 2) * 2, 2usize)
        } else {
            (hc, hr, 1usize)
        };
        for dr in 0..sz {
            for dc in 0..sz {
                set_tile(&mut self.editor_tiles, c0 + dc, r0 + dr, tile);
            }
        }
        enforce_hq_and_spawns(&mut self.editor_tiles);
    }

    pub fn clear_editor_map(&mut self) {
        self.editor_tiles = [BcTile::Empty; GRID_HALF * GRID_HALF];
        set_hq_wall(&mut self.editor_tiles, BcTile::Brick);
        enforce_hq_and_spawns(&mut self.editor_tiles);
    }

    pub fn reset_editor_to_stage1(&mut self) {
        self.editor_tiles = build_stage(0).tiles;
        enforce_hq_and_spawns(&mut self.editor_tiles);
    }

    pub fn setup_qa_battle_showcase(&mut self) {
        self.load_stage_internal(0, false, true);
        self.score = 4800;
        self.lives = 3;
        self.shovel_timer = 10.0;
        self.freeze_timer = 0.0;
        set_hq_wall(&mut self.tiles, BcTile::Steel);

        // Chipped bricks matching visual battle tension
        set_tile(&mut self.tiles, 10, 6, BcTile::Empty);
        set_tile(&mut self.tiles, 11, 6, BcTile::Empty);
        set_tile(&mut self.tiles, 6, 16, BcTile::Empty);
        set_tile(&mut self.tiles, 7, 16, BcTile::Empty);

        // Player Lv3 golden tank firing upward with cyan shield ring
        self.player = BcPlayer {
            alive: true,
            x: 8.0 * TILE_PX,
            y: 20.0 * TILE_PX,
            dir: BcDir::Up,
            tier: 3,
            shield_timer: 6.0,
            boat_shield: false,
            tread_phase: 0.0,
            fire_cooldown: 0.1,
            respawn_timer: 0.0,
            ice_dir: None,
            ice_slide_timer: 0.0,
        };

        // 5 active enemy tanks + 1 twinkle star + 8 queued = 14 remaining!
        self.enemies = vec![
            BcEnemy {
                id: 1,
                kind: BcEnemyKind::Basic,
                x: 0.0 * TILE_PX,
                y: 2.0 * TILE_PX,
                dir: BcDir::Down,
                hp: 1,
                is_bonus: false,
                bonus_dropped: false,
                fire_timer: 1.5,
                turn_timer: 2.0,
                tread_phase: 0.0,
            },
            BcEnemy {
                id: 2,
                kind: BcEnemyKind::Fast,
                x: 20.0 * TILE_PX,
                y: 4.0 * TILE_PX,
                dir: BcDir::Left,
                hp: 1,
                is_bonus: false,
                bonus_dropped: false,
                fire_timer: 1.2,
                turn_timer: 2.0,
                tread_phase: 0.2,
            },
            BcEnemy {
                id: 3,
                kind: BcEnemyKind::Rapid,
                x: 12.0 * TILE_PX,
                y: 9.0 * TILE_PX,
                dir: BcDir::Down,
                hp: 1,
                is_bonus: false,
                bonus_dropped: false,
                fire_timer: 1.0,
                turn_timer: 2.0,
                tread_phase: 0.4,
            },
            BcEnemy {
                id: 4,
                kind: BcEnemyKind::Heavy,
                x: 4.0 * TILE_PX,
                y: 15.0 * TILE_PX,
                dir: BcDir::Down,
                hp: 4,
                is_bonus: false,
                bonus_dropped: false,
                fire_timer: 1.3,
                turn_timer: 2.0,
                tread_phase: 0.1,
            },
            BcEnemy {
                id: 5,
                kind: BcEnemyKind::Basic,
                x: 16.0 * TILE_PX,
                y: 16.0 * TILE_PX,
                dir: BcDir::Right,
                hp: 1,
                is_bonus: true,
                bonus_dropped: false,
                fire_timer: 1.8,
                turn_timer: 2.0,
                tread_phase: 0.3,
            },
        ];
        self.spawn_stars = vec![BcSpawnStar {
            x: 12.0 * TILE_PX,
            y: 0.0,
            timer: 0.5,
            kind: BcEnemyKind::Basic,
            is_bonus: false,
        }];
        self.enemy_queue.truncate(8);

        self.bullets = vec![
            BcBullet {
                x: 9.0 * TILE_PX,
                y: 17.5 * TILE_PX,
                dir: BcDir::Up,
                speed: 195.0,
                friendly: true,
                can_break_steel: true,
            },
            BcBullet {
                x: 13.0 * TILE_PX,
                y: 12.5 * TILE_PX,
                dir: BcDir::Down,
                speed: 145.0,
                friendly: false,
                can_break_steel: false,
            },
        ];
        self.explosions = vec![BcExplosion {
            x: 17.0 * TILE_PX,
            y: 9.0 * TILE_PX,
            timer: 0.30,
            duration: 0.42,
            large: true,
        }];
        self.popups = vec![BcScorePopup {
            x: 17.0 * TILE_PX,
            y: 7.4 * TILE_PX,
            text: "+400".into(),
            timer: 0.9,
            duration: 1.0,
        }];
        self.powerups = vec![BcPowerUp {
            kind: BcPowerUpKind::Star,
            x: 15.0 * TILE_PX,
            y: 20.0 * TILE_PX,
            timer: 14.0,
        }];
        self.ui_dirty = true;
    }

    pub fn setup_qa_stage_clear(&mut self) {
        self.stage_idx = 0;
        self.kills_by_kind = [6, 5, 5, 4];
        self.score = 6800;
        self.save.high_score = 20000;
        self.eagle_destroyed = false;
        self.eagle_bonus = 1000;
        self.screen = BcScreen::StageClear;
        self.ui_dirty = true;
    }

    pub fn tick(&mut self, raw_dt: f32, input: BcInput) {
        let dt = raw_dt.clamp(0.0, 0.05);
        self.anim_time += dt;

        if self.screen != BcScreen::Playing || self.paused {
            return;
        }

        // Update shovel HQ steel reinforcement timer
        if self.shovel_timer > 0.0 {
            self.shovel_timer = (self.shovel_timer - dt).max(0.0);
            if self.shovel_timer <= 0.0 {
                set_hq_wall(&mut self.tiles, BcTile::Brick);
            } else if self.shovel_timer < 3.0 {
                let flash_steel = ((self.anim_time * 8.0) as i32) % 2 == 0;
                set_hq_wall(
                    &mut self.tiles,
                    if flash_steel {
                        BcTile::Steel
                    } else {
                        BcTile::Brick
                    },
                );
            }
        }

        if self.freeze_timer > 0.0 {
            self.freeze_timer = (self.freeze_timer - dt).max(0.0);
        }

        // Tick explosions & score popups always
        for ex in &mut self.explosions {
            ex.timer -= dt;
        }
        self.explosions.retain(|e| e.timer > 0.0);
        for pop in &mut self.popups {
            pop.timer -= dt;
            pop.y -= 10.0 * dt;
        }
        self.popups.retain(|p| p.timer > 0.0);
        for pu in &mut self.powerups {
            pu.timer -= dt;
        }
        self.powerups.retain(|p| p.timer > 0.0);

        // If Eagle was destroyed, play explosion briefly then transition to GameOver
        if self.eagle_destroyed {
            self.game_over_delay -= dt;
            if self.game_over_delay <= 0.0 {
                if self.score > self.save.high_score {
                    self.save.high_score = self.score;
                    self.save_dirty = true;
                }
                self.screen = BcScreen::GameOver;
                self.ui_dirty = true;
            }
            return;
        }

        // 1. Player respawn / timers / movement / firing
        self.update_player(dt, input);

        // 2. Spawn stars & enemy queue
        self.update_spawns(dt);

        // 3. Enemy AI movement & firing
        if self.freeze_timer <= 0.0 {
            self.update_enemies(dt);
        }

        // 4. Bullets movement, cancellation, terrain chipping, tank hits
        self.update_bullets(dt);

        // 5. Power-up collection
        self.update_powerups();

        // 6. Stage clear check
        if self.enemy_queue.is_empty() && self.enemies.is_empty() && self.spawn_stars.is_empty() {
            if !self.eagle_destroyed {
                self.eagle_bonus = 1000;
                self.add_score(self.eagle_bonus);
            }
            if !self.playing_custom && self.stage_idx + 2 > self.save.unlocked_stage {
                self.save.unlocked_stage = (self.stage_idx + 2).min(TOTAL_STAGES);
                self.save_dirty = true;
            }
            self.screen = BcScreen::StageClear;
            self.ui_dirty = true;
        }
    }

    fn add_score(&mut self, pts: u32) {
        self.score += pts;
        if self.score > self.save.high_score {
            self.save.high_score = self.score;
            self.save_dirty = true;
        }
    }

    fn update_player(&mut self, dt: f32, input: BcInput) {
        if !self.player.alive {
            if self.lives > 0 {
                self.player.respawn_timer -= dt;
                if self.player.respawn_timer <= 0.0 {
                    let keep_boat = self.save.mode_90;
                    self.player = BcPlayer {
                        alive: true,
                        x: 8.0 * TILE_PX,
                        y: 24.0 * TILE_PX,
                        dir: BcDir::Up,
                        tier: if self.save.mode_90 { 1 } else { 0 },
                        shield_timer: 3.0,
                        boat_shield: keep_boat,
                        ..BcPlayer::default()
                    };
                    self.ui_dirty = true;
                }
            } else {
                self.screen = BcScreen::GameOver;
                self.ui_dirty = true;
            }
            return;
        }

        if self.player.shield_timer > 0.0 {
            self.player.shield_timer = (self.player.shield_timer - dt).max(0.0);
        }
        if self.player.fire_cooldown > 0.0 {
            self.player.fire_cooldown = (self.player.fire_cooldown - dt).max(0.0);
        }

        let speed = 56.0 + self.player.tier as f32 * 3.0;
        let on_ice = self.is_tank_on_ice(self.player.x, self.player.y);

        let effective_dir = if let Some(d) = input.move_dir {
            if d.is_horizontal() != self.player.dir.is_horizontal() {
                self.snap_perpendicular_axis(d);
            }
            self.player.dir = d;
            if on_ice {
                self.player.ice_dir = Some(d);
                self.player.ice_slide_timer = 0.28;
            } else {
                self.player.ice_dir = None;
                self.player.ice_slide_timer = 0.0;
            }
            Some(d)
        } else if self.player.ice_slide_timer > 0.0 {
            self.player.ice_slide_timer = (self.player.ice_slide_timer - dt).max(0.0);
            self.player.ice_dir
        } else {
            None
        };

        if let Some(d) = effective_dir {
            let (vx, vy) = d.vec();
            let nx = (self.player.x + vx * speed * dt).clamp(0.0, WORLD_SIZE - TANK_SIZE);
            let ny = (self.player.y + vy * speed * dt).clamp(0.0, WORLD_SIZE - TANK_SIZE);
            if self.can_tank_stand_player(nx, ny) {
                self.player.x = nx;
                self.player.y = ny;
                self.player.tread_phase += dt * 14.0;
            }
        }

        // Firing
        let wants_fire = input.fire_pressed || input.fire_held || self.save.auto_fire;
        if wants_fire && self.player.fire_cooldown <= 0.0 {
            let max_shells = if self.player.tier >= 2 { 2 } else { 1 };
            let active_shells = self.bullets.iter().filter(|b| b.friendly).count();
            if active_shells < max_shells {
                let (vx, vy) = self.player.dir.vec();
                let b_speed = match self.player.tier {
                    0 => 132.0,
                    1 => 176.0,
                    2 => 186.0,
                    _ => 198.0,
                };
                self.bullets.push(BcBullet {
                    x: self.player.x + TANK_SIZE * 0.5 + vx * 8.0,
                    y: self.player.y + TANK_SIZE * 0.5 + vy * 8.0,
                    dir: self.player.dir,
                    speed: b_speed,
                    friendly: true,
                    can_break_steel: self.player.tier >= 3,
                });
                self.player.fire_cooldown = if self.player.tier >= 2 { 0.14 } else { 0.18 };
            }
        }
    }

    fn snap_perpendicular_axis(&mut self, new_dir: BcDir) {
        if new_dir.is_horizontal() {
            // Turning to horizontal: align Y smoothly to nearest 8px half-tile line
            let snapped = (self.player.y / TILE_PX).round() * TILE_PX;
            let clamped = snapped.clamp(0.0, WORLD_SIZE - TANK_SIZE);
            if (snapped - self.player.y).abs() <= 4.2
                && self.can_tank_stand_player(self.player.x, clamped)
            {
                self.player.y = clamped;
            }
        } else {
            let snapped = (self.player.x / TILE_PX).round() * TILE_PX;
            let clamped = snapped.clamp(0.0, WORLD_SIZE - TANK_SIZE);
            if (snapped - self.player.x).abs() <= 4.2
                && self.can_tank_stand_player(clamped, self.player.y)
            {
                self.player.x = clamped;
            }
        }
    }

    fn is_tank_on_ice(&self, x: f32, y: f32) -> bool {
        let cx = ((x + TANK_SIZE * 0.5) / TILE_PX) as usize;
        let cy = ((y + TANK_SIZE * 0.5) / TILE_PX) as usize;
        get_tile(&self.tiles, cx, cy) == BcTile::Ice
    }

    fn rect_blocked_by_terrain(&self, x: f32, y: f32, has_boat: bool) -> bool {
        if x < -0.01 || y < -0.01 || x > WORLD_SIZE - TANK_SIZE + 0.01 || y > WORLD_SIZE - TANK_SIZE + 0.01 {
            return true;
        }
        let eps = 0.6;
        let c0 = ((x + eps) / TILE_PX).floor().max(0.0) as usize;
        let r0 = ((y + eps) / TILE_PX).floor().max(0.0) as usize;
        let c1 = ((x + TANK_SIZE - eps) / TILE_PX).floor().max(0.0) as usize;
        let r1 = ((y + TANK_SIZE - eps) / TILE_PX).floor().max(0.0) as usize;
        for r in r0..=r1.min(GRID_HALF - 1) {
            for c in c0..=c1.min(GRID_HALF - 1) {
                if get_tile(&self.tiles, c, r).blocks_tank(has_boat) {
                    return true;
                }
            }
        }
        false
    }

    fn overlap_tank(x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
        let pad = 1.2;
        x0 + pad < x1 + TANK_SIZE - pad
            && x0 + TANK_SIZE - pad > x1 + pad
            && y0 + pad < y1 + TANK_SIZE - pad
            && y0 + TANK_SIZE - pad > y1 + pad
    }

    fn can_tank_stand_player(&self, x: f32, y: f32) -> bool {
        if self.rect_blocked_by_terrain(x, y, self.player.boat_shield) {
            return false;
        }
        for e in &self.enemies {
            // Allow moving away if already touching
            if Self::overlap_tank(x, y, e.x, e.y) && !Self::overlap_tank(self.player.x, self.player.y, e.x, e.y) {
                return false;
            }
        }
        true
    }

    fn can_tank_stand_enemy(&self, my_id: u32, cur_x: f32, cur_y: f32, x: f32, y: f32) -> bool {
        if self.rect_blocked_by_terrain(x, y, false) {
            return false;
        }
        if self.player.alive
            && Self::overlap_tank(x, y, self.player.x, self.player.y)
            && !Self::overlap_tank(cur_x, cur_y, self.player.x, self.player.y)
        {
            return false;
        }
        for e in &self.enemies {
            if e.id == my_id {
                continue;
            }
            if Self::overlap_tank(x, y, e.x, e.y) && !Self::overlap_tank(cur_x, cur_y, e.x, e.y) {
                return false;
            }
        }
        true
    }

    fn try_queue_spawn_star(&mut self) -> bool {
        let max_active = if self.stage_idx >= 18 { 5 } else { 4 };
        if self.enemy_queue.is_empty() || self.enemies.len() + self.spawn_stars.len() >= max_active {
            return false;
        }
        let gates = [(0.0, 0.0), (12.0 * TILE_PX, 0.0), (24.0 * TILE_PX, 0.0)];
        let (gx, gy) = gates[self.spawn_gate_idx % gates.len()];
        self.spawn_gate_idx = (self.spawn_gate_idx + 1) % gates.len();
        let (kind, is_bonus) = self.enemy_queue.remove(0);
        self.spawn_stars.push(BcSpawnStar {
            x: gx,
            y: gy,
            timer: 0.72,
            kind,
            is_bonus,
        });
        true
    }

    fn update_spawns(&mut self, dt: f32) {
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            if self.try_queue_spawn_star() {
                self.spawn_timer = 1.9;
            } else {
                self.spawn_timer = 0.45;
            }
        }
        let mut ready = Vec::new();
        let mut kept = Vec::new();
        for mut st in std::mem::take(&mut self.spawn_stars) {
            st.timer -= dt;
            if st.timer <= 0.0 {
                ready.push(st);
            } else {
                kept.push(st);
            }
        }
        self.spawn_stars = kept;
        for st in ready {
            let id = self.next_id;
            self.next_id += 1;
            let fire_timer = 0.7 + ((self.next_rand() % 60) as f32) / 100.0;
            let turn_timer = 1.4 + ((self.next_rand() % 160) as f32) / 100.0;
            self.enemies.push(BcEnemy {
                id,
                kind: st.kind,
                x: st.x,
                y: st.y,
                dir: BcDir::Down,
                hp: st.kind.max_hp(),
                is_bonus: st.is_bonus,
                bonus_dropped: false,
                fire_timer,
                turn_timer,
                tread_phase: 0.0,
            });
        }
    }

    fn pick_enemy_dir(&mut self, prefer_down: bool) -> BcDir {
        let r = self.next_rand() % 10;
        if prefer_down && r < 4 {
            BcDir::Down
        } else if r < 6 {
            BcDir::Left
        } else if r < 8 {
            BcDir::Right
        } else if r < 9 {
            BcDir::Down
        } else {
            BcDir::Up
        }
    }

    fn update_enemies(&mut self, dt: f32) {
        let n = self.enemies.len();
        for i in 0..n {
            let id = self.enemies[i].id;
            let kind = self.enemies[i].kind;
            let cur_x = self.enemies[i].x;
            let cur_y = self.enemies[i].y;
            let dir = self.enemies[i].dir;
            let spd = kind.speed();
            let (vx, vy) = dir.vec();
            let nx = cur_x + vx * spd * dt;
            let ny = cur_y + vy * spd * dt;

            self.enemies[i].turn_timer -= dt;
            if self.can_tank_stand_enemy(id, cur_x, cur_y, nx, ny) {
                self.enemies[i].x = nx;
                self.enemies[i].y = ny;
                self.enemies[i].tread_phase += dt * 11.0;
                if self.enemies[i].turn_timer <= 0.0 {
                    let nd = self.pick_enemy_dir(cur_y < 18.0 * TILE_PX);
                    self.enemies[i].dir = nd;
                    self.enemies[i].turn_timer = 1.2 + ((self.next_rand() % 180) as f32) / 100.0;
                }
            } else {
                let nd = self.pick_enemy_dir(cur_y < 18.0 * TILE_PX);
                self.enemies[i].dir = nd;
                self.enemies[i].turn_timer = 0.8 + ((self.next_rand() % 100) as f32) / 100.0;
            }

            self.enemies[i].fire_timer -= dt;
            if self.enemies[i].fire_timer <= 0.0 {
                let ex = self.enemies[i].x;
                let ey = self.enemies[i].y;
                let edir = self.enemies[i].dir;
                let (evx, evy) = edir.vec();
                self.bullets.push(BcBullet {
                    x: ex + TANK_SIZE * 0.5 + evx * 8.0,
                    y: ey + TANK_SIZE * 0.5 + evy * 8.0,
                    dir: edir,
                    speed: kind.bullet_speed(),
                    friendly: false,
                    can_break_steel: false,
                });
                self.enemies[i].fire_timer =
                    kind.fire_interval() + ((self.next_rand() % 65) as f32) / 100.0;
            }
        }
    }

    fn update_bullets(&mut self, dt: f32) {
        #[inline]
        fn is_bullet_solid(t: BcTile) -> bool {
            matches!(t, BcTile::Brick | BcTile::Steel | BcTile::Eagle)
        }

        let max_step = self
            .bullets
            .iter()
            .map(|b| b.speed * dt)
            .fold(0.0f32, f32::max);
        let substeps = (max_step / 4.0).ceil().max(1.0) as usize;
        let sub_dt = dt / substeps as f32;

        for _ in 0..substeps {
            if self.bullets.is_empty() {
                break;
            }
            for b in &mut self.bullets {
                let (vx, vy) = b.dir.vec();
                b.x += vx * b.speed * sub_dt;
                b.y += vy * b.speed * sub_dt;
            }

            let mut dead = vec![false; self.bullets.len()];

            // 1. Bullet vs Bullet cancellation
            for i in 0..self.bullets.len() {
                if dead[i] {
                    continue;
                }
                for j in (i + 1)..self.bullets.len() {
                    if dead[j] || self.bullets[i].friendly == self.bullets[j].friendly {
                        continue;
                    }
                    if (self.bullets[i].x - self.bullets[j].x).abs() < 4.5
                        && (self.bullets[i].y - self.bullets[j].y).abs() < 4.5
                    {
                        dead[i] = true;
                        dead[j] = true;
                        self.explosions.push(BcExplosion {
                            x: (self.bullets[i].x + self.bullets[j].x) * 0.5,
                            y: (self.bullets[i].y + self.bullets[j].y) * 0.5,
                            timer: 0.16,
                            duration: 0.16,
                            large: false,
                        });
                    }
                }
            }

            // 2. Bounds, terrain, Eagle HQ & tanks
            let mut spawn_pu_flag = false;
            let mut eagle_hit = false;
            let mut enemy_kills: Vec<(usize, BcEnemyKind, f32, f32)> = Vec::new();
            let mut hit_player = false;

            for (i, b) in self.bullets.iter().enumerate() {
                if dead[i] {
                    continue;
                }
                if b.x < 1.0 || b.y < 1.0 || b.x > WORLD_SIZE - 1.0 || b.y > WORLD_SIZE - 1.0 {
                    dead[i] = true;
                    self.explosions.push(BcExplosion {
                        x: b.x.clamp(2.0, WORLD_SIZE - 2.0),
                        y: b.y.clamp(2.0, WORLD_SIZE - 2.0),
                        timer: 0.16,
                        duration: 0.16,
                        large: false,
                    });
                    continue;
                }

                // Terrain chipping (26×26 half-tile corridor face with ±4.5px seam-safe probe)
                let terrain_hit = if b.dir.is_horizontal() {
                    let bc = (b.x / TILE_PX)
                        .floor()
                        .clamp(0.0, (GRID_HALF - 1) as f32) as usize;
                    let r_lo = ((b.y - 4.5) / TILE_PX)
                        .floor()
                        .clamp(0.0, (GRID_HALF - 1) as f32) as usize;
                    let r_hi = ((b.y + 4.5) / TILE_PX)
                        .floor()
                        .clamp(0.0, (GRID_HALF - 1) as f32) as usize;
                    if (r_lo..=r_hi).any(|rr| is_bullet_solid(get_tile(&self.tiles, bc, rr))) {
                        if (r_lo..=r_hi).any(|rr| get_tile(&self.tiles, bc, rr) == BcTile::Eagle) {
                            eagle_hit = true;
                        } else {
                            let (blast_lo, blast_hi) = if r_hi - r_lo <= 1 {
                                (r_lo, r_hi)
                            } else if (b.y % TILE_PX) < TILE_PX * 0.5
                                || (is_bullet_solid(get_tile(&self.tiles, bc, r_lo))
                                    && !is_bullet_solid(get_tile(&self.tiles, bc, r_hi)))
                            {
                                (r_lo, r_lo + 1)
                            } else {
                                (r_lo + 1, r_hi)
                            };
                            for rr in blast_lo..=blast_hi {
                                match get_tile(&self.tiles, bc, rr) {
                                    BcTile::Brick => {
                                        set_tile(&mut self.tiles, bc, rr, BcTile::Empty)
                                    }
                                    BcTile::Steel if b.can_break_steel => {
                                        set_tile(&mut self.tiles, bc, rr, BcTile::Empty)
                                    }
                                    _ => {}
                                }
                            }
                            self.explosions.push(BcExplosion {
                                x: b.x,
                                y: b.y,
                                timer: 0.18,
                                duration: 0.18,
                                large: false,
                            });
                        }
                        true
                    } else {
                        false
                    }
                } else {
                    let br = (b.y / TILE_PX)
                        .floor()
                        .clamp(0.0, (GRID_HALF - 1) as f32) as usize;
                    let c_lo = ((b.x - 4.5) / TILE_PX)
                        .floor()
                        .clamp(0.0, (GRID_HALF - 1) as f32) as usize;
                    let c_hi = ((b.x + 4.5) / TILE_PX)
                        .floor()
                        .clamp(0.0, (GRID_HALF - 1) as f32) as usize;
                    if (c_lo..=c_hi).any(|cc| is_bullet_solid(get_tile(&self.tiles, cc, br))) {
                        if (c_lo..=c_hi).any(|cc| get_tile(&self.tiles, cc, br) == BcTile::Eagle) {
                            eagle_hit = true;
                        } else {
                            let (blast_lo, blast_hi) = if c_hi - c_lo <= 1 {
                                (c_lo, c_hi)
                            } else if (b.x % TILE_PX) < TILE_PX * 0.5
                                || (is_bullet_solid(get_tile(&self.tiles, c_lo, br))
                                    && !is_bullet_solid(get_tile(&self.tiles, c_hi, br)))
                            {
                                (c_lo, c_lo + 1)
                            } else {
                                (c_lo + 1, c_hi)
                            };
                            for cc in blast_lo..=blast_hi {
                                match get_tile(&self.tiles, cc, br) {
                                    BcTile::Brick => {
                                        set_tile(&mut self.tiles, cc, br, BcTile::Empty)
                                    }
                                    BcTile::Steel if b.can_break_steel => {
                                        set_tile(&mut self.tiles, cc, br, BcTile::Empty)
                                    }
                                    _ => {}
                                }
                            }
                            self.explosions.push(BcExplosion {
                                x: b.x,
                                y: b.y,
                                timer: 0.18,
                                duration: 0.18,
                                large: false,
                            });
                        }
                        true
                    } else {
                        false
                    }
                };
                if terrain_hit {
                    dead[i] = true;
                    continue;
                }

                if b.friendly {
                    // Player bullet vs Enemy tanks
                    for ei in 0..self.enemies.len() {
                        let e = &mut self.enemies[ei];
                        if b.x >= e.x - 1.0
                            && b.x <= e.x + TANK_SIZE + 1.0
                            && b.y >= e.y - 1.0
                            && b.y <= e.y + TANK_SIZE + 1.0
                        {
                            dead[i] = true;
                            if e.is_bonus && !e.bonus_dropped {
                                e.bonus_dropped = true;
                                e.is_bonus = false;
                                spawn_pu_flag = true;
                            }
                            if e.hp > 1 {
                                e.hp -= 1;
                                self.explosions.push(BcExplosion {
                                    x: b.x,
                                    y: b.y,
                                    timer: 0.16,
                                    duration: 0.16,
                                    large: false,
                                });
                            } else {
                                let ex = e.x + TANK_SIZE * 0.5;
                                let ey = e.y + TANK_SIZE * 0.5;
                                let kind = e.kind;
                                if !enemy_kills.iter().any(|&(k, _, _, _)| k == ei) {
                                    enemy_kills.push((ei, kind, ex, ey));
                                }
                            }
                            break;
                        }
                    }
                } else if self.player.alive
                    && b.x >= self.player.x + 1.0
                    && b.x <= self.player.x + TANK_SIZE - 1.0
                    && b.y >= self.player.y + 1.0
                    && b.y <= self.player.y + TANK_SIZE - 1.0
                {
                    dead[i] = true;
                    if self.player.shield_timer <= 0.0 {
                        if self.player.boat_shield {
                            self.player.boat_shield = false;
                            self.explosions.push(BcExplosion {
                                x: b.x,
                                y: b.y,
                                timer: 0.22,
                                duration: 0.22,
                                large: false,
                            });
                        } else {
                            hit_player = true;
                        }
                    }
                }
            }

            // Remove dead bullets
            let mut kept_b = Vec::with_capacity(self.bullets.len());
            for (i, b) in std::mem::take(&mut self.bullets).into_iter().enumerate() {
                if !dead[i] {
                    kept_b.push(b);
                }
            }
            self.bullets = kept_b;

            // Remove defeated enemies (reverse order)
            enemy_kills.sort_by(|a, b| b.0.cmp(&a.0));
            for (ei, kind, ex, ey) in enemy_kills {
                if ei < self.enemies.len() {
                    self.enemies.remove(ei);
                    let pts = kind.score();
                    self.add_score(pts);
                    self.kills_by_kind[kind.index()] += 1;
                    self.explosions.push(BcExplosion {
                        x: ex,
                        y: ey,
                        timer: 0.42,
                        duration: 0.42,
                        large: true,
                    });
                    self.popups.push(BcScorePopup {
                        x: ex,
                        y: ey - 6.0,
                        text: format!("+{pts}"),
                        timer: 0.85,
                        duration: 0.85,
                    });
                    self.ui_dirty = true;
                }
            }

            if eagle_hit {
                self.destroy_eagle();
            }
            if spawn_pu_flag {
                self.spawn_random_powerup();
            }

            if hit_player && self.player.alive {
                let px = self.player.x + TANK_SIZE * 0.5;
                let py = self.player.y + TANK_SIZE * 0.5;
                self.explosions.push(BcExplosion {
                    x: px,
                    y: py,
                    timer: 0.52,
                    duration: 0.52,
                    large: true,
                });
                self.player.alive = false;
                self.player.respawn_timer = 1.05;
                if self.lives > 0 {
                    self.lives -= 1;
                }
                self.ui_dirty = true;
            }
            if eagle_hit {
                break;
            }
        }
    }

    fn destroy_eagle(&mut self) {
        if self.eagle_destroyed {
            return;
        }
        self.eagle_destroyed = true;
        self.game_over_delay = 1.25;
        for r in 24..26 {
            for c in 12..14 {
                set_tile(&mut self.tiles, c, r, BcTile::EagleDead);
            }
        }
        self.explosions.push(BcExplosion {
            x: 13.0 * TILE_PX,
            y: 25.0 * TILE_PX,
            timer: 0.65,
            duration: 0.65,
            large: true,
        });
    }

    fn spawn_random_powerup(&mut self) {
        let pool_len = if self.save.mode_90 { 8 } else { 6 };
        let kind = match self.next_rand() % pool_len {
            0 => BcPowerUpKind::Star,
            1 => BcPowerUpKind::Helmet,
            2 => BcPowerUpKind::Shovel,
            3 => BcPowerUpKind::Clock,
            4 => BcPowerUpKind::Bomb,
            5 => BcPowerUpKind::ExtraLife,
            6 => BcPowerUpKind::Pistol,
            _ => BcPowerUpKind::Boat,
        };
        let mut sx = 12.0 * TILE_PX;
        let mut sy = 14.0 * TILE_PX;
        for _ in 0..24 {
            let c = (1 + (self.next_rand() as usize % 11)) * 2;
            let r = (2 + (self.next_rand() as usize % 9)) * 2;
            let px = c as f32 * TILE_PX;
            let py = r as f32 * TILE_PX;
            if !self.rect_blocked_by_terrain(px, py, false) {
                sx = px;
                sy = py;
                break;
            }
        }
        self.powerups.push(BcPowerUp {
            kind,
            x: sx,
            y: sy,
            timer: 15.0,
        });
    }

    fn update_powerups(&mut self) {
        if !self.player.alive {
            return;
        }
        let mut collected = Vec::new();
        let mut kept = Vec::new();
        for pu in std::mem::take(&mut self.powerups) {
            if Self::overlap_tank(self.player.x, self.player.y, pu.x, pu.y) {
                collected.push(pu);
            } else {
                kept.push(pu);
            }
        }
        self.powerups = kept;
        for pu in collected {
            self.add_score(500);
            self.popups.push(BcScorePopup {
                x: pu.x + 8.0,
                y: pu.y,
                text: "+500".into(),
                timer: 0.9,
                duration: 0.9,
            });
            match pu.kind {
                BcPowerUpKind::Star => {
                    self.player.tier = (self.player.tier + 1).min(3);
                }
                BcPowerUpKind::Helmet => {
                    self.player.shield_timer = 10.0;
                }
                BcPowerUpKind::Shovel => {
                    self.shovel_timer = 15.0;
                    set_hq_wall(&mut self.tiles, BcTile::Steel);
                }
                BcPowerUpKind::Clock => {
                    self.freeze_timer = 10.0;
                }
                BcPowerUpKind::Bomb => {
                    let wiped = std::mem::take(&mut self.enemies);
                    for e in wiped {
                        self.add_score(e.kind.score());
                        self.kills_by_kind[e.kind.index()] += 1;
                        self.explosions.push(BcExplosion {
                            x: e.x + TANK_SIZE * 0.5,
                            y: e.y + TANK_SIZE * 0.5,
                            timer: 0.45,
                            duration: 0.45,
                            large: true,
                        });
                    }
                }
                BcPowerUpKind::ExtraLife => {
                    self.lives = (self.lives + 1).min(9);
                }
                BcPowerUpKind::Pistol => {
                    self.player.tier = 3;
                }
                BcPowerUpKind::Boat => {
                    self.player.boat_shield = true;
                }
            }
            self.ui_dirty = true;
        }
    }

    pub fn stage_number_display(&self) -> usize {
        self.stage_idx + 1
    }

    pub fn total_stage_kills(&self) -> u32 {
        self.kills_by_kind.iter().sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_35_stages_keep_hq_and_spawns_clear() {
        for i in 0..TOTAL_STAGES {
            let st = build_stage(i);
            assert_eq!(st.enemies.len(), STAGE_ENEMIES);
            assert_eq!(get_tile(&st.tiles, 12, 24), BcTile::Eagle);
            assert_eq!(get_tile(&st.tiles, 13, 25), BcTile::Eagle);
            assert_eq!(get_tile(&st.tiles, 0, 0), BcTile::Empty);
            assert_eq!(get_tile(&st.tiles, 12, 0), BcTile::Empty);
            assert_eq!(get_tile(&st.tiles, 24, 0), BcTile::Empty);
            assert_eq!(get_tile(&st.tiles, 8, 24), BcTile::Empty);
        }
    }

    #[test]
    fn smooth_movement_and_corner_snap_work() {
        let mut g = BattleCityGame::new(BattleCitySave::default());
        g.start_new_campaign(false, 0);
        g.tiles = [BcTile::Empty; GRID_HALF * GRID_HALF];
        enforce_hq_and_spawns(&mut g.tiles);
        g.enemies.clear();
        g.spawn_stars.clear();
        g.player.x = 64.0;
        g.player.y = 123.0; // slightly off 8px lane
        g.player.dir = BcDir::Up;
        g.tick(0.05, BcInput { move_dir: Some(BcDir::Right), ..Default::default() });
        assert_eq!(g.player.y, 120.0, "perpendicular turn should snap to nearest 8px lane");
        assert!(g.player.x > 64.0, "player should move smoothly right");
    }

    #[test]
    fn brick_chips_half_tile_and_lv3_breaks_steel() {
        let mut g = BattleCityGame::new(BattleCitySave::default());
        g.start_new_campaign(false, 0);
        g.tiles = [BcTile::Empty; GRID_HALF * GRID_HALF];
        enforce_hq_and_spawns(&mut g.tiles);
        g.enemies.clear();
        g.spawn_stars.clear();
        // Place a 2×2 steel block at (10..12, 10..12) and brick at (10..12, 14..16)
        set_tile(&mut g.tiles, 10, 14, BcTile::Brick);
        set_tile(&mut g.tiles, 11, 14, BcTile::Brick);
        set_tile(&mut g.tiles, 10, 15, BcTile::Brick);
        set_tile(&mut g.tiles, 11, 15, BcTile::Brick);
        set_tile(&mut g.tiles, 10, 10, BcTile::Steel);
        set_tile(&mut g.tiles, 11, 10, BcTile::Steel);

        g.player.tier = 0;
        g.bullets.push(BcBullet {
            x: 10.6 * TILE_PX,
            y: 15.8 * TILE_PX,
            dir: BcDir::Up,
            speed: 140.0,
            friendly: true,
            can_break_steel: false,
        });
        g.tick(0.01, BcInput::default());
        assert_eq!(get_tile(&g.tiles, 10, 15), BcTile::Empty);
        assert_eq!(get_tile(&g.tiles, 11, 15), BcTile::Empty);
        assert_eq!(get_tile(&g.tiles, 10, 14), BcTile::Brick, "top half remains!");

        // Normal bullet does NOT break steel
        g.bullets.push(BcBullet {
            x: 10.6 * TILE_PX,
            y: 10.9 * TILE_PX,
            dir: BcDir::Up,
            speed: 140.0,
            friendly: true,
            can_break_steel: false,
        });
        g.tick(0.01, BcInput::default());
        assert_eq!(get_tile(&g.tiles, 10, 10), BcTile::Steel);

        // Lv3 bullet breaks steel!
        g.bullets.push(BcBullet {
            x: 10.6 * TILE_PX,
            y: 10.9 * TILE_PX,
            dir: BcDir::Up,
            speed: 190.0,
            friendly: true,
            can_break_steel: true,
        });
        g.tick(0.01, BcInput::default());
        assert_eq!(get_tile(&g.tiles, 10, 10), BcTile::Empty);
    }

    #[test]
    fn heavy_tank_absorbs_four_hits_and_bonus_drops_powerup() {
        let mut g = BattleCityGame::new(BattleCitySave::default());
        g.start_new_campaign(false, 0);
        g.tiles = [BcTile::Empty; GRID_HALF * GRID_HALF];
        enforce_hq_and_spawns(&mut g.tiles);
        g.spawn_stars.clear();
        g.enemy_queue.clear();
        g.enemies = vec![BcEnemy {
            id: 99,
            kind: BcEnemyKind::Heavy,
            x: 80.0,
            y: 80.0,
            dir: BcDir::Down,
            hp: 4,
            is_bonus: true,
            bonus_dropped: false,
            fire_timer: 99.0,
            turn_timer: 99.0,
            tread_phase: 0.0,
        }];
        for hit in 0..4 {
            g.bullets.push(BcBullet {
                x: 88.0,
                y: 88.0,
                dir: BcDir::Up,
                speed: 0.0,
                friendly: true,
                can_break_steel: false,
            });
            g.tick(0.01, BcInput::default());
            if hit == 0 {
                assert_eq!(g.powerups.len(), 1, "first hit on bonus tank drops power-up");
                assert_eq!(g.enemies.len(), 1);
            }
        }
        assert!(g.enemies.is_empty());
        assert_eq!(g.kills_by_kind[BcEnemyKind::Heavy.index()], 1);
    }

    #[test]
    fn shovel_reinforces_hq_and_eagle_hit_triggers_game_over() {
        let mut g = BattleCityGame::new(BattleCitySave::default());
        g.start_new_campaign(false, 0);
        g.powerups.push(BcPowerUp {
            kind: BcPowerUpKind::Shovel,
            x: g.player.x,
            y: g.player.y,
            timer: 10.0,
        });
        g.tick(0.01, BcInput::default());
        assert_eq!(get_tile(&g.tiles, 11, 23), BcTile::Steel);

        g.bullets.push(BcBullet {
            x: 12.5 * TILE_PX,
            y: 24.5 * TILE_PX,
            dir: BcDir::Down,
            speed: 0.0,
            friendly: false,
            can_break_steel: false,
        });
        g.tick(0.01, BcInput::default());
        assert!(g.eagle_destroyed);
        assert_eq!(get_tile(&g.tiles, 12, 24), BcTile::EagleDead);
        for _ in 0..35 {
            g.tick(0.05, BcInput::default());
        }
        assert_eq!(g.screen, BcScreen::GameOver);
    }

    #[test]
    fn half_aligned_bullet_breaks_left_and_top_bricks() {
        let mut g = BattleCityGame::new(BattleCitySave::default());
        g.start_new_campaign(false, 0);
        g.tiles = [BcTile::Empty; GRID_HALF * GRID_HALF];
        enforce_hq_and_spawns(&mut g.tiles);
        g.enemies.clear();
        g.spawn_stars.clear();

        // Vertical shot from player.x = 56.0 (b.x = 64.0) hits brick at (7, 19) when (8, 19) is empty
        set_tile(&mut g.tiles, 7, 19, BcTile::Brick);
        g.bullets.push(BcBullet {
            x: 64.0,
            y: 20.2 * TILE_PX,
            dir: BcDir::Up,
            speed: 140.0,
            friendly: true,
            can_break_steel: false,
        });
        g.tick(0.05, BcInput::default());
        assert_eq!(get_tile(&g.tiles, 7, 19), BcTile::Empty, "half-aligned left brick must break");

        // Horizontal shot from player.y = 168.0 (b.y = 176.0) hits brick at (10, 21) when (10, 22) is empty
        set_tile(&mut g.tiles, 10, 21, BcTile::Brick);
        g.bullets.push(BcBullet {
            x: 9.8 * TILE_PX,
            y: 176.0,
            dir: BcDir::Right,
            speed: 140.0,
            friendly: true,
            can_break_steel: false,
        });
        g.tick(0.05, BcInput::default());
        assert_eq!(get_tile(&g.tiles, 10, 21), BcTile::Empty, "half-aligned top brick must break");

        // Corridor shot from player.x = 64.0 (b.x = 72.0) between (7, 19) and (10, 19) passes cleanly
        set_tile(&mut g.tiles, 7, 19, BcTile::Brick);
        set_tile(&mut g.tiles, 10, 19, BcTile::Brick);
        g.bullets.push(BcBullet {
            x: 72.0,
            y: 21.0 * TILE_PX,
            dir: BcDir::Up,
            speed: 140.0,
            friendly: true,
            can_break_steel: false,
        });
        for _ in 0..5 {
            g.tick(0.05, BcInput::default());
        }
        assert_eq!(get_tile(&g.tiles, 7, 19), BcTile::Brick, "left corridor wall must stay intact");
        assert_eq!(get_tile(&g.tiles, 10, 19), BcTile::Brick, "right corridor wall must stay intact");
    }

    #[test]
    fn custom_editor_paint_and_play_work() {
        let mut g = BattleCityGame::new(BattleCitySave::default());
        g.clear_editor_map();
        g.editor_brush = BcEditorBrush::Water;
        g.editor_big_brush = true;
        g.paint_editor_half(4, 6);
        assert_eq!(get_tile(&g.editor_tiles, 4, 6), BcTile::Water);
        assert_eq!(get_tile(&g.editor_tiles, 5, 7), BcTile::Water);
        // Editor refuses to overwrite Eagle HQ!
        g.paint_editor_half(12, 24);
        assert_eq!(get_tile(&g.editor_tiles, 12, 24), BcTile::Eagle);
        g.start_custom_map();
        assert_eq!(g.screen, BcScreen::Playing);
        assert_eq!(get_tile(&g.tiles, 4, 6), BcTile::Water);
    }
}
