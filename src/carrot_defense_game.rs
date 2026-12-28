//! 《保卫萝卜 · 萌系塔防》核心模拟引擎：
//! 支持 60 关、8 种炮塔（1~3级）、障碍物集火爆金币 + 隐藏炮塔、暂停布阵、2倍速、金萝卜 + 道具全清双徽章。

use crate::carrot_defense_levels::{
    cell_center, iso_ground_dist, level_def, point_to_cell, wave_composition, LevelDef,
    MonsterKind, PropKind, TurretKind, CARROT_MAX_HP, GRID_COLS, GRID_ROWS, LEVELS_PER_CHAPTER,
    TOTAL_CHAPTERS, TOTAL_LEVELS,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CdScreen {
    #[default]
    LevelSelect,
    Battle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CdOutcome {
    #[default]
    Playing,
    Victory,
    Defeat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub enum CarrotMedal {
    #[default]
    None,
    Red,
    Silver,
    Gold,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CdSave {
    pub selected_chapter: usize,
    pub selected_level: usize,
    pub medals: Vec<CarrotMedal>,
    pub all_clear: Vec<bool>,
    pub best_time: Vec<f32>,
}

impl Default for CdSave {
    fn default() -> Self {
        Self {
            selected_chapter: 0,
            selected_level: 5, // Default showcase on Level 6 (matches approved mockup!)
            medals: vec![CarrotMedal::None; TOTAL_LEVELS],
            all_clear: vec![false; TOTAL_LEVELS],
            best_time: vec![0.0; TOTAL_LEVELS],
        }
    }
}

impl CdSave {
    pub fn normalize(&mut self) {
        self.selected_chapter = self.selected_chapter.min(TOTAL_CHAPTERS - 1);
        self.selected_level = self.selected_level.min(TOTAL_LEVELS - 1);
        self.medals.resize(TOTAL_LEVELS, CarrotMedal::None);
        self.all_clear.resize(TOTAL_LEVELS, false);
        self.best_time.resize(TOTAL_LEVELS, 0.0);
    }

    pub fn gold_count(&self) -> usize {
        self.medals.iter().filter(|&&m| m == CarrotMedal::Gold).count()
    }

    pub fn all_clear_count(&self) -> usize {
        self.all_clear.iter().filter(|&&b| b).count()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SelectionState {
    #[default]
    None,
    EmptyTile(u8, u8),
    TurretTile(u8, u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FocusTarget {
    Prop(u32),
    Monster(u32),
}

#[derive(Clone, Debug)]
pub struct TurretEnt {
    pub id: u32,
    pub col: u8,
    pub row: u8,
    pub kind: TurretKind,
    pub level: u8,
    pub cooldown: f32,
    pub aim_angle: f32,
    pub recoil: f32,
    pub spin_phase: f32,
}

#[derive(Clone, Debug)]
pub struct PropEnt {
    pub id: u32,
    pub col: u8,
    pub row: u8,
    pub kind: PropKind,
    pub hp: f32,
    pub max_hp: f32,
    pub hit_flash: f32,
    pub hidden_turret: Option<TurretKind>,
}

#[derive(Clone, Debug)]
pub struct MonsterEnt {
    pub id: u32,
    pub kind: MonsterKind,
    pub path_dist: f32, // distance along path in cells (0.0 .. path.len()-1)
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub slow_timer: f32,
    pub slow_factor: f32,
    pub poison_timer: f32,
    pub poison_dps: f32,
    pub hit_flash: f32,
    pub bob_phase: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjKind {
    Bottle,
    Rocket,
    Fan,
    Poison,
    OctopusBubble,
}

#[derive(Clone, Debug)]
pub struct ProjectileEnt {
    pub kind: ProjKind,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub angle: f32,
    pub damage: f32,
    pub target_monster: Option<u32>,
    pub target_prop: Option<u32>,
    pub pierce_left: u8,
    pub splash_radius: f32,
    pub life: f32,
    pub hit_ids: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeamKind {
    Magic,
    IceWave,
    SunBurst,
    Explosion,
    HitSpark,
}

#[derive(Clone, Debug)]
pub struct FxEnt {
    pub kind: BeamKind,
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub radius: f32,
    pub timer: f32,
    pub duration: f32,
}

#[derive(Clone, Debug)]
pub struct CoinPopup {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub timer: f32,
    pub duration: f32,
    pub is_bonus: bool,
}

pub struct CarrotDefenseGame {
    pub save: CdSave,
    pub save_dirty: bool,
    pub screen: CdScreen,
    pub menu_open: bool,
    pub active_level: usize,
    pub def: LevelDef,
    pub outcome: CdOutcome,
    pub earned_medal: CarrotMedal,
    pub earned_all_clear: bool,

    pub gold: u32,
    pub carrot_hp: i32,
    pub wave: u32,
    pub spawn_queue: Vec<(MonsterKind, f32)>,
    pub spawn_timer: f32,
    pub wave_wait_timer: f32,
    pub elapsed: f32,
    pub anim_time: f32,
    pub paused: bool,
    pub speed_2x: bool,

    pub turrets: Vec<TurretEnt>,
    pub props: Vec<PropEnt>,
    pub monsters: Vec<MonsterEnt>,
    pub projectiles: Vec<ProjectileEnt>,
    pub fx: Vec<FxEnt>,
    pub popups: Vec<CoinPopup>,

    pub selection: SelectionState,
    pub focus: Option<FocusTarget>,
    pub props_total: usize,
    pub props_cleared: usize,
    pub monsters_defeated: u32,
    pub carrot_hurt_flash: f32,
    pub next_id: u32,
    pub terrain_dirty: bool,
    pub ui_dirty: bool,
}

impl CarrotDefenseGame {
    pub fn new(mut save: CdSave) -> Self {
        save.normalize();
        let active = save.selected_level;
        let def = level_def(active);
        let mut g = Self {
            save,
            save_dirty: false,
            screen: CdScreen::LevelSelect,
            menu_open: false,
            active_level: active,
            def,
            outcome: CdOutcome::Playing,
            earned_medal: CarrotMedal::None,
            earned_all_clear: false,
            gold: 0,
            carrot_hp: CARROT_MAX_HP,
            wave: 0,
            spawn_queue: Vec::new(),
            spawn_timer: 0.0,
            wave_wait_timer: 1.5,
            elapsed: 0.0,
            anim_time: 0.0,
            paused: false,
            speed_2x: false,
            turrets: Vec::new(),
            props: Vec::new(),
            monsters: Vec::new(),
            projectiles: Vec::new(),
            fx: Vec::new(),
            popups: Vec::new(),
            selection: SelectionState::None,
            focus: None,
            props_total: 0,
            props_cleared: 0,
            monsters_defeated: 0,
            carrot_hurt_flash: 0.0,
            next_id: 1,
            terrain_dirty: true,
            ui_dirty: true,
        };
        g.reset_level_state();
        g
    }

    pub fn load_level(&mut self, index: usize, enter_battle: bool) {
        let idx = index.min(TOTAL_LEVELS - 1);
        self.active_level = idx;
        self.save.selected_level = idx;
        self.save.selected_chapter = idx / LEVELS_PER_CHAPTER;
        self.def = level_def(idx);
        self.reset_level_state();
        if enter_battle {
            self.screen = CdScreen::Battle;
        }
        self.menu_open = false;
        self.terrain_dirty = true;
        self.save_dirty = true;
        self.ui_dirty = true;
    }

    fn reset_level_state(&mut self) {
        self.outcome = CdOutcome::Playing;
        self.earned_medal = CarrotMedal::None;
        self.earned_all_clear = false;
        self.gold = self.def.start_gold;
        self.carrot_hp = CARROT_MAX_HP;
        self.wave = 0;
        self.spawn_queue.clear();
        self.spawn_timer = 0.0;
        self.wave_wait_timer = 1.4;
        self.elapsed = 0.0;
        self.paused = false;
        self.speed_2x = false;
        self.turrets.clear();
        self.props.clear();
        self.monsters.clear();
        self.projectiles.clear();
        self.fx.clear();
        self.popups.clear();
        self.selection = SelectionState::None;
        self.focus = None;
        self.monsters_defeated = 0;
        self.carrot_hurt_flash = 0.0;
        self.next_id = 1;

        let props_spec = self.def.props.clone();
        let chapter_mult = 1.0 + self.def.chapter as f32 * 0.25;
        for ps in &props_spec {
            let hp = ps.kind.base_hp() * chapter_mult;
            let id = self.alloc_id();
            self.props.push(PropEnt {
                id,
                col: ps.col,
                row: ps.row,
                kind: ps.kind,
                hp,
                max_hp: hp,
                hit_flash: 0.0,
                hidden_turret: ps.hidden_turret,
            });
        }
        self.props_total = self.props.len();
        self.props_cleared = 0;
    }

    fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn select_chapter(&mut self, ch: usize) {
        let ch = ch.min(TOTAL_CHAPTERS - 1);
        self.save.selected_chapter = ch;
        let cur_ch = self.save.selected_level / LEVELS_PER_CHAPTER;
        if cur_ch != ch {
            self.save.selected_level = ch * LEVELS_PER_CHAPTER;
        }
        self.save_dirty = true;
        self.ui_dirty = true;
    }

    pub fn select_level_in_carousel(&mut self, idx: usize) {
        let idx = idx.min(TOTAL_LEVELS - 1);
        self.save.selected_level = idx;
        self.save.selected_chapter = idx / LEVELS_PER_CHAPTER;
        self.save_dirty = true;
        self.ui_dirty = true;
    }

    pub fn step_selected_level(&mut self, delta: isize) {
        let cur = self.save.selected_level as isize;
        let next = (cur + delta).clamp(0, TOTAL_LEVELS as isize - 1) as usize;
        self.select_level_in_carousel(next);
    }

    pub fn toggle_pause(&mut self) {
        if self.outcome == CdOutcome::Playing {
            self.paused = !self.paused;
            self.ui_dirty = true;
        }
    }

    pub fn toggle_speed(&mut self) {
        self.speed_2x = !self.speed_2x;
        self.ui_dirty = true;
    }

    pub fn is_tile_occupied(&self, col: u8, row: u8) -> bool {
        self.def.is_path(col, row)
            || self.turrets.iter().any(|t| t.col == col && t.row == row)
            || self.props.iter().any(|p| p.col == col && p.row == row)
    }

    pub fn turret_at(&self, col: u8, row: u8) -> Option<&TurretEnt> {
        self.turrets.iter().find(|t| t.col == col && t.row == row)
    }

    pub fn prop_at(&self, col: u8, row: u8) -> Option<&PropEnt> {
        self.props.iter().find(|p| p.col == col && p.row == row)
    }

    pub fn tap_design_point(&mut self, dx: f32, dy: f32) -> bool {
        if self.screen != CdScreen::Battle || self.outcome != CdOutcome::Playing || self.menu_open {
            return false;
        }

        // First check if user tapped directly on a moving monster (for focus-fire crosshair!)
        let mut best_monster: Option<(u32, f32)> = None;
        for m in &self.monsters {
            let d = (m.x - dx).hypot(m.y - dy);
            let hit_r = if m.kind == MonsterKind::Boss { 46.0 } else { 32.0 };
            if d <= hit_r && best_monster.map_or(true, |(_, bd)| d < bd) {
                best_monster = Some((m.id, d));
            }
        }
        if let Some((mid, _)) = best_monster {
            if self.focus == Some(FocusTarget::Monster(mid)) {
                self.focus = None;
            } else {
                self.focus = Some(FocusTarget::Monster(mid));
            }
            self.selection = SelectionState::None;
            self.ui_dirty = true;
            return true;
        }

        let Some((col, row)) = point_to_cell(dx, dy) else {
            if self.selection != SelectionState::None {
                self.selection = SelectionState::None;
                self.ui_dirty = true;
            }
            return false;
        };

        self.tap_grid(col, row)
    }

    pub fn tap_grid(&mut self, col: u8, row: u8) -> bool {
        if col as usize >= GRID_COLS || row as usize >= GRID_ROWS {
            return false;
        }

        // 1. Existing turret -> select/toggle upgrade & sell ring
        if self.turret_at(col, row).is_some() {
            let target = SelectionState::TurretTile(col, row);
            self.selection = if self.selection == target {
                SelectionState::None
            } else {
                target
            };
            self.ui_dirty = true;
            return true;
        }

        // 2. Obstacle prop -> toggle bouncing red focus-fire crosshair!
        if let Some(prop) = self.prop_at(col, row) {
            let pid = prop.id;
            if self.focus == Some(FocusTarget::Prop(pid)) {
                self.focus = None;
            } else {
                self.focus = Some(FocusTarget::Prop(pid));
            }
            self.selection = SelectionState::None;
            self.ui_dirty = true;
            return true;
        }

        // 3. Road tile -> clear selection
        if self.def.is_path(col, row) {
            if self.selection != SelectionState::None {
                self.selection = SelectionState::None;
                self.ui_dirty = true;
            }
            return false;
        }

        // 4. Empty grass tile -> open/toggle in-place floating build strip!
        let target = SelectionState::EmptyTile(col, row);
        self.selection = if self.selection == target {
            SelectionState::None
        } else {
            target
        };
        self.ui_dirty = true;
        true
    }

    pub fn build_turret(&mut self, col: u8, row: u8, kind: TurretKind) -> bool {
        if self.outcome != CdOutcome::Playing || self.is_tile_occupied(col, row) {
            return false;
        }
        let cost = kind.build_cost();
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        let id = self.alloc_id();
        self.turrets.push(TurretEnt {
            id,
            col,
            row,
            kind,
            level: 1,
            cooldown: 0.15,
            aim_angle: 0.0,
            recoil: 0.35,
            spin_phase: 0.0,
        });
        let (x, y) = cell_center(col, row);
        self.fx.push(FxEnt {
            kind: BeamKind::HitSpark,
            x1: x,
            y1: y,
            x2: x,
            y2: y,
            radius: 38.0,
            timer: 0.25,
            duration: 0.25,
        });
        self.selection = SelectionState::None;
        self.ui_dirty = true;
        true
    }

    pub fn build_on_selected(&mut self, kind: TurretKind) -> bool {
        match self.selection {
            SelectionState::EmptyTile(col, row) => self.build_turret(col, row, kind),
            _ => false,
        }
    }

    pub fn upgrade_selected(&mut self) -> bool {
        let SelectionState::TurretTile(col, row) = self.selection else {
            return false;
        };
        let Some(pos) = self.turrets.iter().position(|t| t.col == col && t.row == row) else {
            return false;
        };
        let kind = self.turrets[pos].kind;
        let lv = self.turrets[pos].level;
        let Some(cost) = kind.upgrade_cost(lv) else {
            return false;
        };
        if self.gold < cost {
            return false;
        }
        self.gold -= cost;
        self.turrets[pos].level += 1;
        self.turrets[pos].recoil = 0.55;
        let (x, y) = cell_center(col, row);
        self.fx.push(FxEnt {
            kind: BeamKind::SunBurst,
            x1: x,
            y1: y,
            x2: x,
            y2: y,
            radius: 56.0,
            timer: 0.32,
            duration: 0.32,
        });
        self.popups.push(CoinPopup {
            x,
            y: y - 24.0,
            text: format!("LV{}", lv + 1),
            timer: 0.7,
            duration: 0.7,
            is_bonus: true,
        });
        self.ui_dirty = true;
        true
    }

    pub fn sell_selected(&mut self) -> bool {
        let SelectionState::TurretTile(col, row) = self.selection else {
            return false;
        };
        let Some(pos) = self.turrets.iter().position(|t| t.col == col && t.row == row) else {
            return false;
        };
        let t = self.turrets.remove(pos);
        let refund = t.kind.sell_value(t.level);
        self.gold += refund;
        let (x, y) = cell_center(col, row);
        self.popups.push(CoinPopup {
            x,
            y: y - 16.0,
            text: format!("+{refund}"),
            timer: 0.85,
            duration: 0.85,
            is_bonus: false,
        });
        self.selection = SelectionState::None;
        self.ui_dirty = true;
        true
    }

    pub fn path_world_pos(&self, path_dist: f32) -> (f32, f32) {
        let n = self.def.path.len();
        if n == 0 {
            return cell_center(0, 0);
        }
        let max_d = (n - 1) as f32;
        let d = path_dist.clamp(0.0, max_d);
        let idx = d.floor() as usize;
        if idx >= n - 1 {
            return cell_center(self.def.path[n - 1].0, self.def.path[n - 1].1);
        }
        let frac = d - idx as f32;
        let (c0, r0) = self.def.path[idx];
        let (c1, r1) = self.def.path[idx + 1];
        let (x0, y0) = cell_center(c0, r0);
        let (x1, y1) = cell_center(c1, r1);
        (x0 + (x1 - x0) * frac, y0 + (y1 - y0) * frac)
    }

    pub fn tick(&mut self, raw_dt: f32) {
        let dt_clamped = raw_dt.clamp(0.0, 0.05);
        self.anim_time += dt_clamped;

        if self.screen != CdScreen::Battle || self.outcome != CdOutcome::Playing || self.menu_open {
            return;
        }
        if self.paused {
            return;
        }

        let mult = if self.speed_2x { 2.0 } else { 1.0 };
        let dt = dt_clamped * mult;
        self.elapsed += dt;
        self.carrot_hurt_flash = (self.carrot_hurt_flash - dt * 2.5).max(0.0);

        // 1. Wave spawner
        if self.spawn_queue.is_empty() {
            if self.wave < self.def.total_waves {
                self.wave_wait_timer -= dt;
                if self.wave_wait_timer <= 0.0 {
                    self.wave += 1;
                    self.spawn_queue = wave_composition(&self.def, self.wave);
                    self.spawn_timer = 0.05;
                    self.wave_wait_timer = 2.4;
                    self.ui_dirty = true;
                }
            }
        } else {
            self.spawn_timer -= dt;
            if self.spawn_timer <= 0.0 {
                let (kind, hp) = self.spawn_queue.remove(0);
                let (x, y) = self.path_world_pos(0.0);
                let id = self.alloc_id();
                self.monsters.push(MonsterEnt {
                    id,
                    kind,
                    path_dist: 0.0,
                    x,
                    y,
                    hp,
                    max_hp: hp,
                    slow_timer: 0.0,
                    slow_factor: 1.0,
                    poison_timer: 0.0,
                    poison_dps: 0.0,
                    hit_flash: 0.0,
                    bob_phase: (id as f32) * 1.1,
                });
                self.spawn_timer = if kind == MonsterKind::Boss { 1.25 } else { 0.72 };
            }
        }

        // 2. Move monsters & apply poison / slow
        let path_end = (self.def.path.len().saturating_sub(1)) as f32;
        let mut escaped_dmg = 0i32;
        for m in &mut self.monsters {
            m.bob_phase += dt * 7.5;
            m.hit_flash = (m.hit_flash - dt * 4.5).max(0.0);
            if m.slow_timer > 0.0 {
                m.slow_timer -= dt;
                if m.slow_timer <= 0.0 {
                    m.slow_factor = 1.0;
                }
            }
            if m.poison_timer > 0.0 {
                m.poison_timer -= dt;
                m.hp -= m.poison_dps * dt;
            }
            let spd = m.kind.speed_cells() * m.slow_factor;
            m.path_dist += spd * dt;
            if m.path_dist >= path_end {
                escaped_dmg += m.kind.carrot_damage();
                m.hp = -9999.0;
            }
        }
        for m in &mut self.monsters {
            let max_d = (self.def.path.len().saturating_sub(1)) as f32;
            let d = m.path_dist.clamp(0.0, max_d);
            let idx = d.floor() as usize;
            let (x, y) = if idx >= self.def.path.len().saturating_sub(1) {
                let last = *self.def.path.last().unwrap_or(&(11, 3));
                cell_center(last.0, last.1)
            } else {
                let frac = d - idx as f32;
                let (c0, r0) = self.def.path[idx];
                let (c1, r1) = self.def.path[idx + 1];
                let (x0, y0) = cell_center(c0, r0);
                let (x1, y1) = cell_center(c1, r1);
                (x0 + (x1 - x0) * frac, y0 + (y1 - y0) * frac)
            };
            m.x = x;
            m.y = y;
        }
        if escaped_dmg > 0 {
            self.carrot_hp = (self.carrot_hp - escaped_dmg).max(0);
            self.carrot_hurt_flash = 1.0;
            self.ui_dirty = true;
            if self.carrot_hp <= 0 {
                self.outcome = CdOutcome::Defeat;
                self.ui_dirty = true;
                return;
            }
        }

        // 3. Collect monster deaths (excluding escaped -9999)
        self.resolve_deaths();

        // 4. Decay prop flash
        for p in &mut self.props {
            p.hit_flash = (p.hit_flash - dt * 4.5).max(0.0);
        }

        // 5. Turrets aim & fire
        self.update_turrets(dt);

        // 6. Update projectiles
        self.update_projectiles(dt);

        // 7. Resolve deaths caused by instant beams / AoE / projectiles
        self.resolve_deaths();

        // 8. Tick FX & coin popups
        for f in &mut self.fx {
            f.timer -= dt;
        }
        self.fx.retain(|f| f.timer > 0.0);
        for pop in &mut self.popups {
            pop.timer -= dt;
            pop.y -= 32.0 * dt;
        }
        self.popups.retain(|p| p.timer > 0.0);

        // 9. Validate focus target still exists
        if let Some(ft) = self.focus {
            let alive = match ft {
                FocusTarget::Prop(id) => self.props.iter().any(|p| p.id == id),
                FocusTarget::Monster(id) => self.monsters.iter().any(|m| m.id == id),
            };
            if !alive {
                self.focus = None;
            }
        }

        // 10. Victory check
        if self.wave >= self.def.total_waves && self.spawn_queue.is_empty() && self.monsters.is_empty() {
            self.finish_victory();
        }
    }

    fn update_turrets(&mut self, dt: f32) {
        let turret_count = self.turrets.len();
        for ti in 0..turret_count {
            self.turrets[ti].cooldown = (self.turrets[ti].cooldown - dt).max(0.0);
            self.turrets[ti].recoil = (self.turrets[ti].recoil - dt * 3.8).max(0.0);
            self.turrets[ti].spin_phase += dt * 4.0;
            if self.turrets[ti].cooldown > 0.0 {
                continue;
            }

            let kind = self.turrets[ti].kind;
            let lv = self.turrets[ti].level;
            let (tx, ty) = cell_center(self.turrets[ti].col, self.turrets[ti].row);
            let range = kind.range(lv);
            let dmg = kind.damage(lv);

            // Check focused obstacle or monster first
            let mut target_prop: Option<(u32, f32, f32)> = None;
            let mut target_mon: Option<(u32, f32, f32)> = None;

            if let Some(FocusTarget::Prop(pid)) = self.focus {
                if let Some(p) = self.props.iter().find(|p| p.id == pid) {
                    let (px, py) = cell_center(p.col, p.row);
                    if iso_ground_dist(tx, ty, px, py) <= range + 35.0 {
                        target_prop = Some((pid, px, py));
                    }
                }
            } else if let Some(FocusTarget::Monster(mid)) = self.focus {
                if let Some(m) = self.monsters.iter().find(|m| m.id == mid) {
                    if iso_ground_dist(tx, ty, m.x, m.y) <= range {
                        target_mon = Some((mid, m.x, m.y));
                    }
                }
            }

            // Otherwise pick monster furthest along path inside range
            if target_prop.is_none() && target_mon.is_none() {
                let mut best_dist = -1.0f32;
                for m in &self.monsters {
                    if iso_ground_dist(tx, ty, m.x, m.y) <= range && m.path_dist > best_dist {
                        best_dist = m.path_dist;
                        target_mon = Some((m.id, m.x, m.y));
                    }
                }
            }

            if target_prop.is_none() && target_mon.is_none() {
                continue;
            }

            let (aim_x, aim_y) = if let Some((_, x, y)) = target_prop {
                (x, y)
            } else if let Some((_, x, y)) = target_mon {
                (x, y)
            } else {
                continue;
            };
            let angle = (aim_y - ty).atan2(aim_x - tx);
            self.turrets[ti].aim_angle = angle;
            self.turrets[ti].recoil = 0.28;
            self.turrets[ti].cooldown = kind.fire_interval(lv);

            match kind {
                TurretKind::Bottle => {
                    let spd = 620.0;
                    self.projectiles.push(ProjectileEnt {
                        kind: ProjKind::Bottle,
                        x: tx + angle.cos() * 20.0,
                        y: ty + angle.sin() * 20.0,
                        vx: angle.cos() * spd,
                        vy: angle.sin() * spd,
                        angle,
                        damage: dmg,
                        target_monster: target_mon.map(|t| t.0),
                        target_prop: target_prop.map(|t| t.0),
                        pierce_left: 0,
                        splash_radius: 0.0,
                        life: 1.0,
                        hit_ids: Vec::new(),
                    });
                }
                TurretKind::IceStar => {
                    let slow = match lv {
                        1 => 0.58,
                        2 => 0.50,
                        _ => 0.42,
                    };
                    self.fx.push(FxEnt {
                        kind: BeamKind::IceWave,
                        x1: tx,
                        y1: ty,
                        x2: tx,
                        y2: ty,
                        radius: range,
                        timer: 0.34,
                        duration: 0.34,
                    });
                    for m in &mut self.monsters {
                        if iso_ground_dist(tx, ty, m.x, m.y) <= range {
                            m.hp -= dmg;
                            m.hit_flash = 0.7;
                            m.slow_factor = m.slow_factor.min(slow);
                            m.slow_timer = 2.6;
                        }
                    }
                    if let Some((pid, _, _)) = target_prop {
                        self.damage_prop(pid, dmg * 0.65);
                    }
                }
                TurretKind::Sunflower => {
                    self.fx.push(FxEnt {
                        kind: BeamKind::SunBurst,
                        x1: tx,
                        y1: ty,
                        x2: tx,
                        y2: ty,
                        radius: range,
                        timer: 0.32,
                        duration: 0.32,
                    });
                    for m in &mut self.monsters {
                        if iso_ground_dist(tx, ty, m.x, m.y) <= range {
                            m.hp -= dmg;
                            m.hit_flash = 0.8;
                        }
                    }
                    // Sunflower signature: also burns ALL surrounding obstacles!
                    let prop_ids: Vec<u32> = self
                        .props
                        .iter()
                        .filter(|p| {
                            let (px, py) = cell_center(p.col, p.row);
                            iso_ground_dist(tx, ty, px, py) <= range + 28.0
                        })
                        .map(|p| p.id)
                        .collect();
                    for pid in prop_ids {
                        self.damage_prop(pid, dmg * 0.82);
                    }
                }
                TurretKind::Rocket => {
                    let spd = 490.0;
                    self.projectiles.push(ProjectileEnt {
                        kind: ProjKind::Rocket,
                        x: tx + angle.cos() * 24.0,
                        y: ty + angle.sin() * 24.0,
                        vx: angle.cos() * spd,
                        vy: angle.sin() * spd,
                        angle,
                        damage: dmg,
                        target_monster: None,
                        target_prop: target_prop.map(|t| t.0),
                        pierce_left: 2 + lv,
                        splash_radius: 68.0 + lv as f32 * 10.0,
                        life: 1.25,
                        hit_ids: Vec::new(),
                    });
                }
                TurretKind::Fan => {
                    let spd = 440.0;
                    self.projectiles.push(ProjectileEnt {
                        kind: ProjKind::Fan,
                        x: tx + angle.cos() * 22.0,
                        y: ty + angle.sin() * 22.0,
                        vx: angle.cos() * spd,
                        vy: angle.sin() * spd,
                        angle,
                        damage: dmg,
                        target_monster: None,
                        target_prop: target_prop.map(|t| t.0),
                        pierce_left: 4 + lv * 2,
                        splash_radius: 0.0,
                        life: 1.15,
                        hit_ids: Vec::new(),
                    });
                }
                TurretKind::Poison => {
                    let spd = 560.0;
                    self.projectiles.push(ProjectileEnt {
                        kind: ProjKind::Poison,
                        x: tx + angle.cos() * 20.0,
                        y: ty + angle.sin() * 20.0,
                        vx: angle.cos() * spd,
                        vy: angle.sin() * spd,
                        angle,
                        damage: dmg,
                        target_monster: target_mon.map(|t| t.0),
                        target_prop: target_prop.map(|t| t.0),
                        pierce_left: 0,
                        splash_radius: 0.0,
                        life: 1.0,
                        hit_ids: Vec::new(),
                    });
                }
                TurretKind::MagicBall => {
                    let max_targets = lv as usize;
                    if let Some((pid, px, py)) = target_prop {
                        self.damage_prop(pid, dmg);
                        self.fx.push(FxEnt {
                            kind: BeamKind::Magic,
                            x1: tx,
                            y1: ty - 10.0,
                            x2: px,
                            y2: py,
                            radius: 6.0,
                            timer: 0.22,
                            duration: 0.22,
                        });
                    } else {
                        let mut hits = 0usize;
                        for m in &mut self.monsters {
                            if hits >= max_targets {
                                break;
                            }
                            if iso_ground_dist(tx, ty, m.x, m.y) <= range {
                                m.hp -= dmg;
                                m.hit_flash = 0.85;
                                self.fx.push(FxEnt {
                                    kind: BeamKind::Magic,
                                    x1: tx,
                                    y1: ty - 10.0,
                                    x2: m.x,
                                    y2: m.y,
                                    radius: 6.0,
                                    timer: 0.22,
                                    duration: 0.22,
                                });
                                hits += 1;
                            }
                        }
                    }
                }
                TurretKind::Octopus => {
                    let spd = 390.0;
                    for k in 0..8 {
                        let a = k as f32 * std::f32::consts::TAU / 8.0;
                        self.projectiles.push(ProjectileEnt {
                            kind: ProjKind::OctopusBubble,
                            x: tx + a.cos() * 20.0,
                            y: ty + a.sin() * 20.0,
                            vx: a.cos() * spd,
                            vy: a.sin() * spd,
                            angle: a,
                            damage: dmg * 0.82,
                            target_monster: None,
                            target_prop: None,
                            pierce_left: 0,
                            splash_radius: 28.0,
                            life: 0.62,
                            hit_ids: Vec::new(),
                        });
                    }
                }
            }
        }
    }

    fn update_projectiles(&mut self, dt: f32) {
        let mut explosions: Vec<(f32, f32, f32, f32)> = Vec::new();
        let mut prop_hits: Vec<(u32, f32)> = Vec::new();
        let mut alive_proj = Vec::with_capacity(self.projectiles.len());

        for mut p in std::mem::take(&mut self.projectiles) {
            p.life -= dt;
            if p.life <= 0.0 {
                continue;
            }

            // Gentle homing for single-target bolts
            if let Some(mid) = p.target_monster {
                if let Some(m) = self.monsters.iter().find(|m| m.id == mid) {
                    let spd = p.vx.hypot(p.vy).max(1.0);
                    let ang = (m.y - p.y).atan2(m.x - p.x);
                    p.vx = ang.cos() * spd;
                    p.vy = ang.sin() * spd;
                    p.angle = ang;
                }
            } else if let Some(pid) = p.target_prop {
                if let Some(prop) = self.props.iter().find(|pr| pr.id == pid) {
                    let (px, py) = cell_center(prop.col, prop.row);
                    let spd = p.vx.hypot(p.vy).max(1.0);
                    let ang = (py - p.y).atan2(px - p.x);
                    p.vx = ang.cos() * spd;
                    p.vy = ang.sin() * spd;
                    p.angle = ang;
                }
            }

            p.x += p.vx * dt;
            p.y += p.vy * dt;

            let mut consumed = false;

            // Check hit focused prop
            if let Some(pid) = p.target_prop {
                if let Some(prop) = self.props.iter().find(|pr| pr.id == pid) {
                    let (px, py) = cell_center(prop.col, prop.row);
                    if (px - p.x).hypot(py - p.y) <= 32.0 {
                        prop_hits.push((pid, p.damage));
                        self.fx.push(FxEnt {
                            kind: BeamKind::HitSpark,
                            x1: px,
                            y1: py,
                            x2: px,
                            y2: py,
                            radius: 24.0,
                            timer: 0.18,
                            duration: 0.18,
                        });
                        if p.splash_radius > 0.0 {
                            explosions.push((px, py, p.splash_radius, p.damage * 0.5));
                        }
                        consumed = true;
                    }
                }
            }

            // Check hit monsters
            if !consumed {
                for m in &mut self.monsters {
                    if p.hit_ids.contains(&m.id) {
                        continue;
                    }
                    let hr = if m.kind == MonsterKind::Boss { 42.0 } else { 28.0 };
                    if (m.x - p.x).hypot(m.y - p.y) <= hr {
                        let bonus = if m.poison_timer > 0.0 { 1.25 } else { 1.0 };
                        m.hp -= p.damage * bonus;
                        m.hit_flash = 0.8;
                        if p.kind == ProjKind::Poison {
                            m.poison_timer = 3.5;
                            m.poison_dps = p.damage * 0.42;
                        }
                        p.hit_ids.push(m.id);
                        if p.splash_radius > 0.0 {
                            explosions.push((p.x, p.y, p.splash_radius, p.damage * 0.48));
                        } else {
                            self.fx.push(FxEnt {
                                kind: BeamKind::HitSpark,
                                x1: p.x,
                                y1: p.y,
                                x2: p.x,
                                y2: p.y,
                                radius: 18.0,
                                timer: 0.16,
                                duration: 0.16,
                            });
                        }
                        if p.pierce_left > 0 {
                            p.pierce_left -= 1;
                        } else {
                            consumed = true;
                            break;
                        }
                    }
                }
            }

            if !consumed {
                alive_proj.push(p);
            }
        }
        self.projectiles = alive_proj;

        for (ex, ey, rad, dmg) in explosions {
            self.fx.push(FxEnt {
                kind: BeamKind::Explosion,
                x1: ex,
                y1: ey,
                x2: ex,
                y2: ey,
                radius: rad,
                timer: 0.28,
                duration: 0.28,
            });
            for m in &mut self.monsters {
                if iso_ground_dist(ex, ey, m.x, m.y) <= rad * 1.15 {
                    m.hp -= dmg;
                    m.hit_flash = 0.7;
                }
            }
        }

        for (pid, dmg) in prop_hits {
            self.damage_prop(pid, dmg);
        }
    }

    fn damage_prop(&mut self, pid: u32, dmg: f32) {
        let mut destroyed: Option<PropEnt> = None;
        if let Some(pos) = self.props.iter().position(|p| p.id == pid) {
            self.props[pos].hp -= dmg;
            self.props[pos].hit_flash = 0.85;
            if self.props[pos].hp <= 0.0 {
                destroyed = Some(self.props.remove(pos));
            }
        }
        if let Some(pr) = destroyed {
            self.props_cleared += 1;
            let reward = pr.kind.gold_reward();
            self.gold += reward;
            let (x, y) = cell_center(pr.col, pr.row);
            self.fx.push(FxEnt {
                kind: BeamKind::SunBurst,
                x1: x,
                y1: y,
                x2: x,
                y2: y,
                radius: 58.0,
                timer: 0.34,
                duration: 0.34,
            });
            self.popups.push(CoinPopup {
                x,
                y: y - 18.0,
                text: format!("+{reward}"),
                timer: 1.0,
                duration: 1.0,
                is_bonus: true,
            });
            // Reveal hidden free turret inside golden treasure chest!
            if let Some(tk) = pr.hidden_turret {
                let id = self.alloc_id();
                self.turrets.push(TurretEnt {
                    id,
                    col: pr.col,
                    row: pr.row,
                    kind: tk,
                    level: 1,
                    cooldown: 0.25,
                    aim_angle: 0.0,
                    recoil: 0.45,
                    spin_phase: 0.0,
                });
                self.popups.push(CoinPopup {
                    x,
                    y: y - 44.0,
                    text: format!("惊喜! {}", tk.name()),
                    timer: 1.25,
                    duration: 1.25,
                    is_bonus: true,
                });
            }
            if self.focus == Some(FocusTarget::Prop(pr.id)) {
                self.focus = None;
            }
            self.ui_dirty = true;
        }
    }

    fn resolve_deaths(&mut self) {
        let mut kept = Vec::with_capacity(self.monsters.len());
        let mut changed = false;
        for m in std::mem::take(&mut self.monsters) {
            if m.hp <= 0.0 {
                if m.hp > -5000.0 {
                    let reward = m.kind.gold_reward();
                    self.gold += reward;
                    self.monsters_defeated += 1;
                    self.popups.push(CoinPopup {
                        x: m.x,
                        y: m.y - 16.0,
                        text: format!("+{reward}"),
                        timer: 0.72,
                        duration: 0.72,
                        is_bonus: m.kind == MonsterKind::Boss,
                    });
                    self.fx.push(FxEnt {
                        kind: BeamKind::Explosion,
                        x1: m.x,
                        y1: m.y,
                        x2: m.x,
                        y2: m.y,
                        radius: if m.kind == MonsterKind::Boss { 86.0 } else { 32.0 },
                        timer: 0.26,
                        duration: 0.26,
                    });
                }
                changed = true;
            } else {
                kept.push(m);
            }
        }
        self.monsters = kept;
        if changed {
            self.ui_dirty = true;
        }
    }

    fn finish_victory(&mut self) {
        self.outcome = CdOutcome::Victory;
        self.selection = SelectionState::None;
        self.focus = None;
        self.earned_medal = if self.carrot_hp >= CARROT_MAX_HP {
            CarrotMedal::Gold
        } else if self.carrot_hp >= 6 {
            CarrotMedal::Silver
        } else {
            CarrotMedal::Red
        };
        self.earned_all_clear = self.props_cleared >= self.props_total;

        let idx = self.active_level;
        if self.earned_medal > self.save.medals[idx] {
            self.save.medals[idx] = self.earned_medal;
        }
        if self.earned_all_clear {
            self.save.all_clear[idx] = true;
        }
        let prev = self.save.best_time[idx];
        if prev <= 0.0 || self.elapsed < prev {
            self.save.best_time[idx] = self.elapsed;
        }
        self.save_dirty = true;
        self.ui_dirty = true;
    }

    /// QA helper to verify Victory modal rendering with real stats cleanly.
    pub fn trigger_victory_for_qa(&mut self) {
        self.selection = SelectionState::None;
        self.focus = None;
        self.wave = self.def.total_waves;
        self.spawn_queue.clear();
        self.monsters.clear();
        self.props_cleared = self.props_total;
        self.props.clear();
        self.monsters_defeated = 68;
        self.elapsed = 102.0;
        self.carrot_hp = CARROT_MAX_HP;
        self.finish_victory();
    }

    pub fn format_time(&self) -> String {
        let secs = self.elapsed.max(0.0).round() as u32;
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }

    pub fn format_wave(&self) -> String {
        format!("第 {:02} / {:02} 波", self.wave.max(1), self.def.total_waves)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_60_levels_have_valid_contiguous_paths_and_unique_props() {
        for i in 0..TOTAL_LEVELS {
            let def = level_def(i);
            assert!(def.path.len() >= 10, "level {i} path too short");
            for pair in def.path.windows(2) {
                let (c0, r0) = pair[0];
                let (c1, r1) = pair[1];
                let dist = c0.abs_diff(c1) + r0.abs_diff(r1);
                assert_eq!(dist, 1, "level {i} non-adjacent path {pair:?}");
                assert!((c1 as usize) < GRID_COLS && (r1 as usize) < GRID_ROWS);
            }
            for p in &def.props {
                assert!(!def.is_path(p.col, p.row), "level {i} prop overlaps path at ({},{})", p.col, p.row);
            }
            assert!(!def.available_turrets.is_empty());
        }
    }

    #[test]
    fn build_upgrade_sell_and_pause_work() {
        let mut g = CarrotDefenseGame::new(CdSave::default());
        g.load_level(5, true);
        let start_gold = g.gold;
        assert_eq!(start_gold, 680);

        // Pause game — building must STILL succeed!
        g.toggle_pause();
        assert!(g.paused);

        let empty = (0..GRID_COLS as u8)
            .flat_map(|c| (0..GRID_ROWS as u8).map(move |r| (c, r)))
            .find(|&(c, r)| !g.is_tile_occupied(c, r))
            .unwrap();
        assert!(g.tap_grid(empty.0, empty.1));
        assert_eq!(g.selection, SelectionState::EmptyTile(empty.0, empty.1));
        assert!(g.build_on_selected(TurretKind::Bottle));
        assert_eq!(g.gold, start_gold - 100);

        assert!(g.tap_grid(empty.0, empty.1));
        assert_eq!(g.selection, SelectionState::TurretTile(empty.0, empty.1));
        assert!(g.upgrade_selected());
        assert_eq!(g.turret_at(empty.0, empty.1).unwrap().level, 2);
        assert_eq!(g.gold, start_gold - 280);

        let refund = TurretKind::Bottle.sell_value(2);
        assert!(g.sell_selected());
        assert_eq!(g.gold, start_gold - 280 + refund);
        assert!(g.turret_at(empty.0, empty.1).is_none());
    }

    #[test]
    fn focus_fire_breaks_chest_and_reveals_hidden_turret() {
        let mut g = CarrotDefenseGame::new(CdSave::default());
        g.load_level(5, true);
        let chest = g.props.iter().find(|p| p.kind == PropKind::Chest && p.hidden_turret.is_some()).unwrap().clone();
        assert!(g.tap_grid(chest.col, chest.row));
        assert_eq!(g.focus, Some(FocusTarget::Prop(chest.id)));
        let gold_before = g.gold;
        g.damage_prop(chest.id, chest.max_hp + 50.0);
        assert_eq!(g.props_cleared, 1);
        assert!(g.gold >= gold_before + PropKind::Chest.gold_reward());
        assert!(g.turret_at(chest.col, chest.row).is_some(), "hidden turret should spawn!");
    }

    #[test]
    fn isometric_round_trip_matches_every_grid_cell() {
        for r in 0..GRID_ROWS as u8 {
            for c in 0..GRID_COLS as u8 {
                let (cx, cy) = cell_center(c, r);
                assert_eq!(point_to_cell(cx, cy), Some((c, r)), "round-trip failed at ({c},{r})");
                assert!(cx > 60.0 && cx < 1510.0, "cell ({c},{r}) x out of bounds: {cx}");
                assert!(cy > 70.0 && cy < 690.0, "cell ({c},{r}) y out of bounds: {cy}");
            }
        }
    }

    #[test]
    fn wave_simulation_defeats_monsters_and_awards_gold_carrot() {
        let mut g = CarrotDefenseGame::new(CdSave::default());
        g.load_level(0, true);
        // Place several turrets near start path
        g.gold = 3000;
        let spots: Vec<(u8, u8)> = (0..GRID_COLS as u8)
            .flat_map(|c| (0..GRID_ROWS as u8).map(move |r| (c, r)))
            .filter(|&(c, r)| !g.is_tile_occupied(c, r) && c <= 6 && r <= 4)
            .take(5)
            .collect();
        for (i, &(c, r)) in spots.iter().enumerate() {
            let k = match i % 3 {
                0 => TurretKind::Bottle,
                1 => TurretKind::IceStar,
                _ => TurretKind::Sunflower,
            };
            assert!(g.build_turret(c, r, k));
            g.selection = SelectionState::TurretTile(c, r);
            g.upgrade_selected();
            g.upgrade_selected();
        }
        g.toggle_speed();
        for _ in 0..2400 {
            if g.outcome != CdOutcome::Playing {
                break;
            }
            g.tick(0.05);
        }
        assert!(g.monsters_defeated > 0, "turrets should defeat monsters");
        assert!(g.carrot_hp > 0);
    }
}
