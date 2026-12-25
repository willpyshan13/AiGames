//! Pure core XPBD spring-mass physics, 5 Goo Ball types, 4 hazards, 12 handcrafted levels
//! + Level 13 (`自由冲天塔`) sandbox for 「胶球世界」(World of Goo 3D PBR).

use bevy::math::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::f32::consts::PI;

pub const SANDBOX_INDEX: usize = 12;
pub const UNDO_LIMIT: usize = 32;
pub const GRAVITY: f32 = -12.5;
pub const BALLOON_LIFT: f32 = 24.5;
pub const NODE_RADIUS: f32 = 0.42;
pub const PIPE_PULL_RADIUS: f32 = 2.85;
pub const PIPE_CAPTURE_DIST: f32 = 0.72;
pub const MAX_STRUT_STRETCH: f32 = 3.4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GooKind {
    Black,
    Green,
    Balloon,
    Drop,
    Iron,
}

impl GooKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Black => "黑胶球",
            Self::Green => "绿活球",
            Self::Balloon => "粉气球",
            Self::Drop => "水滴球",
            Self::Iron => "灰铁球",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Self::Black => "黑球",
            Self::Green => "绿球",
            Self::Balloon => "气球",
            Self::Drop => "水滴",
            Self::Iron => "铁球",
        }
    }

    pub fn attach_range(self) -> f32 {
        match self {
            Self::Black => 2.55,
            Self::Green => 2.75,
            Self::Balloon => 2.20,
            Self::Drop => 2.95,
            Self::Iron => 2.55,
        }
    }

    pub fn min_attach(self) -> usize {
        match self {
            Self::Black | Self::Green | Self::Iron => 2,
            Self::Balloon | Self::Drop => 1,
        }
    }

    pub fn max_attach(self) -> usize {
        match self {
            Self::Black => 3,
            Self::Green => 4,
            Self::Balloon => 1,
            Self::Drop => 1,
            Self::Iron => 3,
        }
    }

    pub fn inv_mass(self) -> f32 {
        match self {
            Self::Black => 1.0,
            Self::Green => 1.05,
            Self::Balloon => 1.4,
            Self::Drop => 1.25,
            Self::Iron => 0.36,
        }
    }

    pub fn compliance(self) -> f32 {
        match self {
            Self::Black => 0.0018,
            Self::Green => 0.0024,
            Self::Balloon => 0.0008,
            Self::Drop => 0.0055,
            Self::Iron => 0.0005,
        }
    }

    pub fn detachable(self) -> bool {
        matches!(self, Self::Green | Self::Balloon)
    }

    pub fn saw_immune(self) -> bool {
        matches!(self, Self::Iron)
    }

    pub fn can_enter_pipe(self) -> bool {
        matches!(self, Self::Black | Self::Green | Self::Drop | Self::Iron)
    }

    pub fn all() -> [Self; 5] {
        [
            Self::Black,
            Self::Green,
            Self::Balloon,
            Self::Drop,
            Self::Iron,
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum GooState {
    Structural { fixed: bool },
    Crawling { target_node: usize, hop_phase: f32 },
    Grabbed,
    Suction { progress: f32, start_pos: Vec2, swirl: f32 },
    Popped,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GooNode {
    pub kind: GooKind,
    pub pos: Vec2,
    pub prev_pos: Vec2,
    pub vel: Vec2,
    pub state: GooState,
    pub blink_phase: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GooStrut {
    pub a: usize,
    pub b: usize,
    pub rest_len: f32,
    pub compliance: f32,
    pub strain: f32,
    pub broken: bool,
    pub is_balloon_line: bool,
    pub is_drop_line: bool,
}

#[derive(Clone, Debug)]
pub struct TerrainBox {
    pub center: Vec2,
    pub half: Vec2,
    pub is_grass: bool,
}

impl TerrainBox {
    pub fn new(cx: f32, cy: f32, hx: f32, hy: f32, is_grass: bool) -> Self {
        Self {
            center: Vec2::new(cx, cy),
            half: Vec2::new(hx, hy),
            is_grass,
        }
    }
}

#[derive(Clone, Debug)]
pub struct SawHazard {
    pub center: Vec2,
    pub radius: f32,
    pub speed: f32,
    pub phase: f32,
    pub patrol_amp: Vec2,
}

#[derive(Clone, Debug)]
pub struct SpikeHazard {
    pub pos: Vec2,
    pub half_w: f32,
    pub height: f32,
}

#[derive(Clone, Debug)]
pub struct WindZone {
    pub x_min: f32,
    pub x_max: f32,
    pub force: Vec2,
    pub gust_freq: f32,
}

#[derive(Clone, Debug)]
pub struct PipeGoal {
    pub pos: Vec2,
    pub pull_radius: f32,
    pub target: u32,
}

#[derive(Clone, Debug)]
pub struct LevelDef {
    pub name: &'static str,
    pub hint: &'static str,
    pub sign_text: &'static str,
    pub mood: WogMood,
    pub has_windmill: bool,
    pub pipe: PipeGoal,
    pub terrain: Vec<TerrainBox>,
    pub saws: Vec<SawHazard>,
    pub spikes: Vec<SpikeHazard>,
    pub wind: Vec<WindZone>,
    pub init_nodes: Vec<(GooKind, Vec2, bool)>,
    pub init_struts: Vec<(usize, usize)>,
    pub reserve: Vec<(GooKind, usize)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WogMood {
    Sunset,
    Morning,
    Dusk,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WogCameraPreset {
    #[default]
    Depth3D,
    SideEng,
    FreeOrbit,
}

impl WogCameraPreset {
    pub fn label(self) -> &'static str {
        match self {
            Self::Depth3D => "3D景深视角",
            Self::SideEng => "工程侧视",
            Self::FreeOrbit => "自由环视",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WogOutcome {
    Playing,
    Victory { stars: u8, extra: u32, elapsed: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WogSfx {
    Grab,
    Attach,
    Detach,
    Suction,
    Pop,
    Undo,
    Victory,
}

#[derive(Clone, Debug)]
pub struct GooParticle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub color_idx: u8,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct WogSnapshot {
    nodes: Vec<GooNode>,
    struts: Vec<GooStrut>,
    collected: u32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct WogSave {
    #[serde(default)]
    pub level_stars: [u8; 12],
    #[serde(default)]
    pub best_extra: [u32; 12],
    #[serde(default)]
    pub sandbox_max_height: f32,
    #[serde(default)]
    pub unlocked_level: usize,
}

#[derive(Clone, Debug)]
pub struct WorldOfGooGame {
    pub levels: Vec<LevelDef>,
    pub level_idx: usize,
    pub save: WogSave,
    pub nodes: Vec<GooNode>,
    pub struts: Vec<GooStrut>,
    pub particles: Vec<GooParticle>,
    pub grabbed_idx: Option<usize>,
    pub drag_pos: Vec2,
    pub preview_anchors: Vec<usize>,
    pub collected: u32,
    pub pipe_active: bool,
    pub elapsed: f32,
    pub clock: f32,
    pub outcome: WogOutcome,
    pub level_drawer_open: bool,
    undo_stack: Vec<WogSnapshot>,
    pub cam_preset: WogCameraPreset,
    pub cam_yaw: f32,
    pub cam_pitch: f32,
    pub cam_zoom: f32,
    pub cam_yaw_target: f32,
    pub cam_pitch_target: f32,
    pub cam_zoom_target: f32,
    pub cam_focus: Vec2,
    pub save_dirty: bool,
    pub ui_dirty: bool,
    pub sfx_queue: VecDeque<WogSfx>,
    pub sandbox_height: f32,
    pub freeze_suction_count: bool,
}

impl WorldOfGooGame {
    pub fn new(mut save: WogSave) -> Self {
        let levels = build_levels();
        save.unlocked_level = save.unlocked_level.min(levels.len() - 1);
        let mut g = Self {
            levels,
            level_idx: 4, // Default showcase: Level 5 风车峡谷 matching approved mockup!
            save,
            nodes: Vec::new(),
            struts: Vec::new(),
            particles: Vec::new(),
            grabbed_idx: None,
            drag_pos: Vec2::ZERO,
            preview_anchors: Vec::new(),
            collected: 0,
            pipe_active: false,
            elapsed: 0.0,
            clock: 0.0,
            outcome: WogOutcome::Playing,
            level_drawer_open: false,
            undo_stack: Vec::new(),
            cam_preset: WogCameraPreset::Depth3D,
            cam_yaw: -0.06,
            cam_pitch: 0.14,
            cam_zoom: 17.8,
            cam_yaw_target: -0.06,
            cam_pitch_target: 0.14,
            cam_zoom_target: 17.8,
            cam_focus: Vec2::new(0.0, 1.35),
            save_dirty: false,
            ui_dirty: true,
            sfx_queue: VecDeque::new(),
            sandbox_height: 0.0,
            freeze_suction_count: false,
        };
        g.load_level(4);
        g
    }

    pub fn level(&self) -> &LevelDef {
        &self.levels[self.level_idx]
    }

    pub fn is_sandbox(&self) -> bool {
        self.level_idx == SANDBOX_INDEX
    }

    pub fn load_level(&mut self, idx: usize) {
        self.level_idx = idx.min(self.levels.len() - 1);
        self.level_drawer_open = false;
        self.reset_level();
    }

    pub fn reset_level(&mut self) {
        let lvl = self.levels[self.level_idx].clone();
        self.nodes.clear();
        self.struts.clear();
        self.particles.clear();
        self.undo_stack.clear();
        self.grabbed_idx = None;
        self.preview_anchors.clear();
        self.collected = 0;
        self.pipe_active = false;
        self.elapsed = 0.0;
        self.outcome = WogOutcome::Playing;
        self.sandbox_height = 0.0;
        self.freeze_suction_count = false;

        for (i, (kind, pos, fixed)) in lvl.init_nodes.iter().enumerate() {
            self.nodes.push(GooNode {
                kind: *kind,
                pos: *pos,
                prev_pos: *pos,
                vel: Vec2::ZERO,
                state: GooState::Structural { fixed: *fixed },
                blink_phase: i as f32 * 0.73,
            });
        }
        for (a, b) in lvl.init_struts {
            self.add_strut(a, b);
        }

        // Spawn reserve crawling goo balls near the first structural node
        let spawn_origin = self
            .nodes
            .first()
            .map(|n| n.pos)
            .unwrap_or(Vec2::new(-5.0, 0.5));
        let mut s_idx = 0usize;
        for (kind, count) in lvl.reserve {
            for _ in 0..count {
                let offset_x = (s_idx % 5) as f32 * 0.52 - 0.8;
                let pos = spawn_origin + Vec2::new(offset_x, 0.55 + (s_idx / 5) as f32 * 0.42);
                self.nodes.push(GooNode {
                    kind,
                    pos,
                    prev_pos: pos,
                    vel: Vec2::ZERO,
                    state: GooState::Crawling {
                        target_node: s_idx % self.levels[self.level_idx].init_nodes.len().max(1),
                        hop_phase: s_idx as f32 * 0.91,
                    },
                    blink_phase: s_idx as f32 * 1.13 + 0.4,
                });
                s_idx += 1;
            }
        }
        self.apply_camera_preset(self.cam_preset);
        self.ui_dirty = true;
    }

    pub fn add_strut(&mut self, a: usize, b: usize) -> Option<usize> {
        if a == b || a >= self.nodes.len() || b >= self.nodes.len() {
            return None;
        }
        if self
            .struts
            .iter()
            .any(|s| !s.broken && ((s.a == a && s.b == b) || (s.a == b && s.b == a)))
        {
            return None;
        }
        let na = &self.nodes[a];
        let nb = &self.nodes[b];
        let is_balloon_line = na.kind == GooKind::Balloon || nb.kind == GooKind::Balloon;
        let is_drop_line = na.kind == GooKind::Drop || nb.kind == GooKind::Drop;
        let rest_len = na.pos.distance(nb.pos).clamp(0.85, 3.2);
        let compliance = na.kind.compliance().max(nb.kind.compliance());
        let id = self.struts.len();
        self.struts.push(GooStrut {
            a,
            b,
            rest_len,
            compliance,
            strain: 0.0,
            broken: false,
            is_balloon_line,
            is_drop_line,
        });
        Some(id)
    }

    fn push_undo(&mut self) {
        self.undo_stack.push(WogSnapshot {
            nodes: self.nodes.clone(),
            struts: self.struts.clone(),
            collected: self.collected,
        });
        if self.undo_stack.len() > UNDO_LIMIT {
            self.undo_stack.remove(0);
        }
    }

    pub fn undo(&mut self) -> bool {
        let Some(snap) = self.undo_stack.pop() else {
            return false;
        };
        self.nodes = snap.nodes;
        self.struts = snap.struts;
        self.collected = snap.collected;
        self.grabbed_idx = None;
        self.preview_anchors.clear();
        self.outcome = WogOutcome::Playing;
        self.ui_dirty = true;
        self.sfx_queue.push_back(WogSfx::Undo);
        true
    }

    pub fn spawn_sandbox_ball(&mut self, kind: GooKind) {
        let base = Vec2::new(-0.8 + ((self.nodes.len() % 5) as f32) * 0.4, 0.8);
        self.nodes.push(GooNode {
            kind,
            pos: base,
            prev_pos: base,
            vel: Vec2::ZERO,
            state: GooState::Crawling {
                target_node: 0,
                hop_phase: self.clock,
            },
            blink_phase: self.nodes.len() as f32 * 0.65,
        });
        self.ui_dirty = true;
        self.sfx_queue.push_back(WogSfx::Grab);
    }

    pub fn try_grab(&mut self, world_pos: Vec2) -> bool {
        if self.outcome != WogOutcome::Playing {
            return false;
        }
        let mut best: Option<(usize, f32, bool)> = None; // (idx, dist, detachable_structural)
        for (i, n) in self.nodes.iter().enumerate() {
            let d = n.pos.distance(world_pos);
            if d > 1.05 {
                continue;
            }
            match n.state {
                GooState::Crawling { .. } => {
                    let score = d - 0.25; // prioritize free balls slightly
                    if best.is_none_or(|b| score < b.1) {
                        best = Some((i, score, false));
                    }
                }
                GooState::Structural { fixed: false } if n.kind.detachable() => {
                    if best.is_none_or(|b| d < b.1) {
                        best = Some((i, d, true));
                    }
                }
                _ => {}
            }
        }
        let Some((idx, _, detach)) = best else {
            return false;
        };
        self.push_undo();
        if detach {
            for s in &mut self.struts {
                if s.a == idx || s.b == idx {
                    s.broken = true;
                }
            }
            self.sfx_queue.push_back(WogSfx::Detach);
        } else {
            self.sfx_queue.push_back(WogSfx::Grab);
        }
        self.nodes[idx].state = GooState::Grabbed;
        self.nodes[idx].vel = Vec2::ZERO;
        self.grabbed_idx = Some(idx);
        self.drag_pos = world_pos;
        self.recompute_preview_anchors();
        self.ui_dirty = true;
        true
    }

    pub fn update_drag(&mut self, world_pos: Vec2) {
        let Some(idx) = self.grabbed_idx else {
            return;
        };
        self.drag_pos = world_pos;
        self.nodes[idx].pos = world_pos;
        self.nodes[idx].prev_pos = world_pos;
        self.nodes[idx].vel = Vec2::ZERO;
        self.recompute_preview_anchors();
    }

    fn recompute_preview_anchors(&mut self) {
        self.preview_anchors.clear();
        let Some(idx) = self.grabbed_idx else {
            return;
        };
        let kind = self.nodes[idx].kind;
        let range = kind.attach_range();
        let mut cands: Vec<(usize, f32)> = Vec::new();
        for (i, n) in self.nodes.iter().enumerate() {
            if i == idx {
                continue;
            }
            if !matches!(n.state, GooState::Structural { .. }) {
                continue;
            }
            let d = n.pos.distance(self.drag_pos);
            if d <= range && d >= 0.35 {
                cands.push((i, d));
            }
        }
        cands.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        for (i, _) in cands.into_iter().take(kind.max_attach()) {
            self.preview_anchors.push(i);
        }
    }

    pub fn release_drag(&mut self) -> bool {
        let Some(idx) = self.grabbed_idx.take() else {
            return false;
        };
        let kind = self.nodes[idx].kind;
        let anchors = std::mem::take(&mut self.preview_anchors);
        if anchors.len() >= kind.min_attach() {
            self.nodes[idx].state = GooState::Structural { fixed: false };
            for a in anchors {
                self.add_strut(idx, a);
            }
            self.spawn_burst(self.nodes[idx].pos, 6, kind_color_idx(kind));
            self.sfx_queue.push_back(WogSfx::Attach);
            self.ui_dirty = true;
            true
        } else {
            // Return smoothly to crawling state toward nearest structural node
            let nearest = self
                .nodes
                .iter()
                .enumerate()
                .filter(|(i, n)| *i != idx && matches!(n.state, GooState::Structural { .. }))
                .min_by(|a, b| {
                    a.1.pos
                        .distance(self.nodes[idx].pos)
                        .partial_cmp(&b.1.pos.distance(self.nodes[idx].pos))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.nodes[idx].state = GooState::Crawling {
                target_node: nearest,
                hop_phase: self.clock,
            };
            self.ui_dirty = true;
            false
        }
    }

    fn spawn_burst(&mut self, pos: Vec2, count: usize, color_idx: u8) {
        for i in 0..count {
            let ang = (i as f32 / count as f32) * 2.0 * PI + self.clock * 1.3;
            let spd = 1.6 + (i % 3) as f32 * 0.9;
            self.particles.push(GooParticle {
                pos,
                vel: Vec2::new(ang.cos() * spd, ang.sin() * spd + 1.2),
                life: 0.42,
                max_life: 0.42,
                color_idx,
            });
        }
    }

    pub fn advance(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.04);
        self.clock += dt;

        // Update particles even on Victory screen
        self.particles.retain_mut(|p| {
            p.life -= dt;
            p.vel.y += GRAVITY * 0.45 * dt;
            p.pos += p.vel * dt;
            p.life > 0.0
        });

        if self.outcome == WogOutcome::Playing {
            self.elapsed += dt;
        }

        // Advance XPBD spring-mass physics (4 substeps × 6 iterations)
        let substeps = 4;
        let sub_dt = dt / substeps as f32;
        for _ in 0..substeps {
            self.step_physics(sub_dt);
        }

        // Check suction pipe activation & pull eligible balls
        let pipe = self.levels[self.level_idx].pipe.clone();
        if !self.is_sandbox() && !self.freeze_suction_count {
            let any_close = self.nodes.iter().any(|n| {
                matches!(n.state, GooState::Structural { .. } | GooState::Crawling { .. })
                    && n.pos.distance(pipe.pos) <= pipe.pull_radius
            });
            self.pipe_active = any_close || self.outcome != WogOutcome::Playing;

            let mut sucked_any = false;
            for i in 0..self.nodes.len() {
                match self.nodes[i].state {
                    GooState::Crawling { .. }
                        if self.pipe_active
                            && self.nodes[i].kind.can_enter_pipe()
                            && self.nodes[i].pos.distance(pipe.pos) <= pipe.pull_radius * 1.18 =>
                    {
                        self.nodes[i].state = GooState::Suction {
                            progress: 0.0,
                            start_pos: self.nodes[i].pos,
                            swirl: i as f32 * 0.85,
                        };
                        sucked_any = true;
                    }
                    GooState::Suction {
                        progress,
                        start_pos,
                        swirl,
                    } => {
                        let np = progress + dt * 0.92;
                        if np >= 1.0 {
                            self.nodes[i].state = GooState::Popped;
                            if self.outcome == WogOutcome::Playing {
                                self.collected += 1;
                                self.spawn_burst(pipe.pos, 7, 4);
                                self.sfx_queue.push_back(WogSfx::Suction);
                                self.ui_dirty = true;
                                if self.collected >= pipe.target {
                                    let extra = self.collected.saturating_sub(pipe.target);
                                    let stars = if extra >= 2 {
                                        3
                                    } else if extra >= 1 {
                                        2
                                    } else {
                                        1
                                    };
                                    self.outcome = WogOutcome::Victory {
                                        stars,
                                        extra,
                                        elapsed: self.elapsed,
                                    };
                                    if stars > self.save.level_stars[self.level_idx] {
                                        self.save.level_stars[self.level_idx] = stars;
                                    }
                                    if extra > self.save.best_extra[self.level_idx] {
                                        self.save.best_extra[self.level_idx] = extra;
                                    }
                                    if self.level_idx + 1 < self.levels.len()
                                        && self.save.unlocked_level < self.level_idx + 1
                                    {
                                        self.save.unlocked_level = self.level_idx + 1;
                                    }
                                    self.save_dirty = true;
                                    self.sfx_queue.push_back(WogSfx::Victory);
                                }
                            }
                        } else {
                            let ease = np * np;
                            let spiral = Vec2::new(
                                (swirl + np * 7.5).cos(),
                                (swirl + np * 7.5).sin() * 0.45,
                            ) * (1.0 - np)
                                * 0.55;
                            self.nodes[i].pos = start_pos.lerp(pipe.pos, ease) + spiral;
                            self.nodes[i].state = GooState::Suction {
                                progress: np,
                                start_pos,
                                swirl,
                            };
                        }
                    }
                    _ => {}
                }
            }
            if sucked_any {
                self.sfx_queue.push_back(WogSfx::Suction);
            }
        } else {
            let max_y = self
                .nodes
                .iter()
                .filter(|n| matches!(n.state, GooState::Structural { .. }))
                .map(|n| n.pos.y)
                .fold(0.0f32, f32::max);
            self.sandbox_height = max_y.max(0.0);
            if self.sandbox_height > self.save.sandbox_max_height {
                self.save.sandbox_max_height = self.sandbox_height;
                self.save_dirty = true;
            }
        }

        // Smooth camera damping
        let lerp = (1.0 - (-dt * 8.5).exp()).clamp(0.0, 1.0);
        self.cam_yaw += (self.cam_yaw_target - self.cam_yaw) * lerp;
        self.cam_pitch += (self.cam_pitch_target - self.cam_pitch) * lerp;
        self.cam_zoom += (self.cam_zoom_target - self.cam_zoom) * lerp;
    }

    fn step_physics(&mut self, dt: f32) {
        if dt <= 1e-5 {
            return;
        }
        let lvl = self.level_idx;
        let pipe_pos = self.levels[lvl].pipe.pos;

        // 1. Predict dynamic structural & crawling nodes
        for i in 0..self.nodes.len() {
            match self.nodes[i].state {
                GooState::Structural { fixed: false } => {
                    let kind = self.nodes[i].kind;
                    let mut acc = Vec2::new(0.0, GRAVITY);
                    if kind == GooKind::Balloon {
                        acc.y += BALLOON_LIFT;
                    }
                    for w in &self.levels[lvl].wind {
                        if self.nodes[i].pos.x >= w.x_min && self.nodes[i].pos.x <= w.x_max {
                            let gust = 0.65 + 0.35 * (self.clock * w.gust_freq).sin();
                            acc += w.force * gust * kind.inv_mass();
                        }
                    }
                    self.nodes[i].prev_pos = self.nodes[i].pos;
                    let v = (self.nodes[i].vel + acc * dt) * 0.992;
                    self.nodes[i].vel = v;
                    self.nodes[i].pos += v * dt;
                }
                GooState::Crawling {
                    target_node,
                    hop_phase,
                } => {
                    let target_pos = self
                        .nodes
                        .get(target_node)
                        .filter(|n| matches!(n.state, GooState::Structural { .. }))
                        .map(|n| n.pos)
                        .unwrap_or_else(|| {
                            self.nodes
                                .iter()
                                .find(|n| matches!(n.state, GooState::Structural { .. }))
                                .map(|n| n.pos)
                                .unwrap_or(self.nodes[i].pos)
                        });
                    let diff = target_pos - self.nodes[i].pos;
                    let dist = diff.length();
                    let new_hop = hop_phase + dt * 5.2;
                    let bob = (new_hop.sin().abs()) * 0.08;
                    if dist > 0.25 {
                        let step = diff / dist * (1.85 * dt).min(dist);
                        self.nodes[i].pos += step + Vec2::new(0.0, bob * dt * 6.0);
                    } else {
                        // Hop to another structural node closer to the pipe!
                        let next_best = self
                            .nodes
                            .iter()
                            .enumerate()
                            .filter(|(idx, n)| {
                                *idx != target_node
                                    && matches!(n.state, GooState::Structural { .. })
                                    && n.pos.distance(target_pos) <= 3.1
                            })
                            .min_by(|a, b| {
                                a.1.pos
                                    .distance(pipe_pos)
                                    .partial_cmp(&b.1.pos.distance(pipe_pos))
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            })
                            .map(|(idx, _)| idx);
                        if let Some(nb) = next_best {
                            if self.nodes[nb].pos.distance(pipe_pos)
                                < target_pos.distance(pipe_pos) + 0.15
                            {
                                self.nodes[i].state = GooState::Crawling {
                                    target_node: nb,
                                    hop_phase: new_hop,
                                };
                                continue;
                            }
                        }
                    }
                    self.nodes[i].state = GooState::Crawling {
                        target_node,
                        hop_phase: new_hop,
                    };
                }
                _ => {}
            }
        }

        // 2. Solve XPBD distance constraints (6 iterations)
        let iters = 6;
        for iter in 0..iters {
            for si in 0..self.struts.len() {
                if self.struts[si].broken {
                    continue;
                }
                let a = self.struts[si].a;
                let b = self.struts[si].b;
                let w_a = match self.nodes[a].state {
                    GooState::Structural { fixed: false } => self.nodes[a].kind.inv_mass(),
                    _ => 0.0,
                };
                let w_b = match self.nodes[b].state {
                    GooState::Structural { fixed: false } => self.nodes[b].kind.inv_mass(),
                    _ => 0.0,
                };
                let w_sum = w_a + w_b;
                if w_sum <= 1e-6 {
                    continue;
                }
                let delta = self.nodes[b].pos - self.nodes[a].pos;
                let len = delta.length().max(1e-5);
                let rest = self.struts[si].rest_len;
                let c = len - rest;
                let alpha = self.struts[si].compliance / (dt * dt);
                let corr = -c / (w_sum + alpha);
                let dir = delta / len;
                if w_a > 0.0 {
                    self.nodes[a].pos -= dir * (corr * w_a);
                }
                if w_b > 0.0 {
                    self.nodes[b].pos += dir * (corr * w_b);
                }
                if iter == iters - 1 {
                    let stretch = (len / rest).abs();
                    self.struts[si].strain = ((stretch - 1.0).abs() * 2.1).clamp(0.0, 1.0);
                    if !self.freeze_suction_count
                        && stretch > MAX_STRUT_STRETCH
                        && !self.struts[si].is_drop_line
                        && !self.struts[si].is_balloon_line
                    {
                        self.struts[si].broken = true;
                        let mid = (self.nodes[a].pos + self.nodes[b].pos) * 0.5;
                        self.spawn_burst(mid, 5, 0);
                        self.sfx_queue.push_back(WogSfx::Pop);
                    }
                }
            }
        }

        // 3. Derive velocities + collide with solid terrain boxes
        for n in &mut self.nodes {
            if let GooState::Structural { fixed: false } = n.state {
                n.vel = ((n.pos - n.prev_pos) / dt).clamp_length_max(11.0);
                for tb in &self.levels[lvl].terrain {
                    let local = n.pos - tb.center;
                    let ex = tb.half.x + NODE_RADIUS;
                    let ey = tb.half.y + NODE_RADIUS;
                    if local.x.abs() < ex && local.y.abs() < ey {
                        let ox = ex - local.x.abs();
                        let oy = ey - local.y.abs();
                        if oy < ox {
                            n.pos.y = tb.center.y + if local.y >= 0.0 { ey } else { -ey };
                            n.vel.y = 0.0;
                            n.vel.x *= 0.82;
                        } else {
                            n.pos.x = tb.center.x + if local.x >= 0.0 { ex } else { -ex };
                            n.vel.x = 0.0;
                        }
                    }
                }
                if n.pos.y < -9.5 {
                    n.pos.y = -9.5;
                    n.vel *= 0.4;
                }
            }
        }

        // 4. Hazards: Rotating Sawblades & Cliff Spikes (sparing Iron!)
        let mut popped_events: Vec<(Vec2, u8)> = Vec::new();
        if !self.freeze_suction_count {
            for saw in &self.levels[lvl].saws {
                let sc = saw.center + saw.patrol_amp * (self.clock * 1.15 + saw.phase).sin();
                for s in &mut self.struts {
                    if s.broken {
                        continue;
                    }
                    if self.nodes[s.a].kind.saw_immune() && self.nodes[s.b].kind.saw_immune() {
                        continue;
                    }
                    let d = point_to_segment_dist(sc, self.nodes[s.a].pos, self.nodes[s.b].pos);
                    if d < saw.radius {
                        s.broken = true;
                        popped_events.push(((self.nodes[s.a].pos + self.nodes[s.b].pos) * 0.5, 0));
                    }
                }
                for n in &mut self.nodes {
                    if matches!(n.state, GooState::Structural { fixed: false })
                        && !n.kind.saw_immune()
                        && n.pos.distance(sc) < saw.radius + NODE_RADIUS * 0.4
                    {
                        n.state = GooState::Popped;
                        popped_events.push((n.pos, kind_color_idx(n.kind)));
                    }
                }
            }

            for sp in &self.levels[lvl].spikes {
                for n in &mut self.nodes {
                    if matches!(n.state, GooState::Structural { fixed: false })
                        && !n.kind.saw_immune()
                        && (n.pos.x - sp.pos.x).abs() < sp.half_w + NODE_RADIUS * 0.45
                        && n.pos.y > sp.pos.y - 0.1
                        && n.pos.y < sp.pos.y + sp.height + NODE_RADIUS * 0.55
                    {
                        n.state = GooState::Popped;
                        popped_events.push((n.pos, kind_color_idx(n.kind)));
                    }
                }
            }
        }

        for (pos, ci) in popped_events {
            self.spawn_burst(pos, 6, ci);
            self.sfx_queue.push_back(WogSfx::Pop);
        }
    }

    // -------------------------------------------------------------------------
    // Camera Presets & Orbit Controls
    // -------------------------------------------------------------------------

    pub fn apply_camera_preset(&mut self, p: WogCameraPreset) {
        self.cam_preset = p;
        match p {
            WogCameraPreset::Depth3D => {
                self.cam_yaw_target = -0.06;
                self.cam_pitch_target = 0.14;
                self.cam_zoom_target = 17.8;
                self.cam_focus = Vec2::new(0.0, 1.35);
            }
            WogCameraPreset::SideEng => {
                self.cam_yaw_target = 0.0;
                self.cam_pitch_target = 0.02;
                self.cam_zoom_target = 18.4;
                self.cam_focus = Vec2::new(0.0, 1.35);
            }
            WogCameraPreset::FreeOrbit => {
                self.cam_yaw_target = 0.34;
                self.cam_pitch_target = 0.24;
                self.cam_zoom_target = 19.6;
                self.cam_focus = Vec2::new(0.0, 1.35);
            }
        }
        self.ui_dirty = true;
    }

    pub fn orbit_by(&mut self, dyaw: f32, dpitch: f32) {
        self.cam_yaw_target = (self.cam_yaw_target + dyaw).clamp(-1.35, 1.35);
        self.cam_pitch_target = (self.cam_pitch_target + dpitch).clamp(-0.12, 0.72);
    }

    pub fn zoom_by(&mut self, factor: f32) {
        self.cam_zoom_target = (self.cam_zoom_target * factor).clamp(9.5, 28.0);
    }

    pub fn reset_camera(&mut self) {
        self.apply_camera_preset(self.cam_preset);
    }

    // -------------------------------------------------------------------------
    // Deterministic Capture Scenes Matching the Approved Mockups
    // -------------------------------------------------------------------------

    pub fn prepare_preview_scene(&mut self, scene: &str) {
        match scene {
            "victory" => {
                self.load_level(4);
                // Move pipe cleanly left-of-center & higher so vortex & 5 swirling balls shine clearly above bridge!
                self.levels[4].pipe.pos = Vec2::new(-1.1, 4.95);
                self.build_showcase_bridge();
                let pipe_pos = self.levels[4].pipe.pos;
                for i in 0..5 {
                    let t = 0.14 + i as f32 * 0.16;
                    let start = Vec2::new(-1.9 + (i as f32) * 0.42, 2.35 + (i % 2) as f32 * 0.35);
                    self.nodes.push(GooNode {
                        kind: GooKind::Black,
                        pos: start.lerp(pipe_pos, t)
                            + Vec2::new((i as f32 * 1.4).sin() * 0.52, 0.0),
                        prev_pos: start,
                        vel: Vec2::ZERO,
                        state: GooState::Suction {
                            progress: t,
                            start_pos: start,
                            swirl: i as f32 * 0.9,
                        },
                        blink_phase: i as f32,
                    });
                }
                self.pipe_active = true;
                self.freeze_suction_count = true;
                self.collected = 15;
                self.elapsed = 28.4;
                self.outcome = WogOutcome::Victory {
                    stars: 3,
                    extra: 3,
                    elapsed: 28.4,
                };
                self.cam_yaw = -0.05;
                self.cam_yaw_target = -0.05;
                self.cam_pitch = 0.10;
                self.cam_pitch_target = 0.10;
                self.cam_zoom = 17.8;
                self.cam_zoom_target = 17.8;
            }
            "hazards" => {
                self.load_level(9); // Level 10: Iron counterweight + sawblades + cliff spikes!
                self.build_hazard_showcase();
                self.freeze_suction_count = true;
                self.cam_yaw = -0.04;
                self.cam_yaw_target = -0.04;
                self.cam_pitch = 0.10;
                self.cam_pitch_target = 0.10;
                self.cam_zoom = 18.2;
                self.cam_zoom_target = 18.2;
            }
            _ => {
                // "gameplay": Level 5 风车峡谷 matching `design_world_of_goo_3d.png`
                self.load_level(4);
                self.build_showcase_bridge();
                // Add 1 grabbed black ball hovering with dashed white triangle preview!
                let grab_pos = Vec2::new(2.25, 2.75);
                let g_idx = self.nodes.len();
                self.nodes.push(GooNode {
                    kind: GooKind::Black,
                    pos: grab_pos,
                    prev_pos: grab_pos,
                    vel: Vec2::ZERO,
                    state: GooState::Grabbed,
                    blink_phase: 0.2,
                });
                self.grabbed_idx = Some(g_idx);
                self.drag_pos = grab_pos;
                self.recompute_preview_anchors();
                // 2 balls mid-suction under the giant brass pipe
                let pipe_pos = self.levels[4].pipe.pos;
                for (i, t) in [0.28f32, 0.56].into_iter().enumerate() {
                    let start = Vec2::new(5.1 + i as f32 * 0.45, 0.2);
                    self.nodes.push(GooNode {
                        kind: GooKind::Black,
                        pos: start.lerp(pipe_pos, t) + Vec2::new(if i == 0 { -0.45 } else { 0.45 }, 0.0),
                        prev_pos: start,
                        vel: Vec2::ZERO,
                        state: GooState::Suction {
                            progress: t,
                            start_pos: start,
                            swirl: i as f32 * 1.4,
                        },
                        blink_phase: i as f32 * 0.8,
                    });
                }
                self.pipe_active = true;
                self.freeze_suction_count = true;
                self.collected = 8;
                self.cam_yaw = -0.05;
                self.cam_yaw_target = -0.05;
                self.cam_pitch = 0.10;
                self.cam_pitch_target = 0.10;
                self.cam_zoom = 17.8;
                self.cam_zoom_target = 17.8;
            }
        }
        self.ui_dirty = true;
    }

    fn build_showcase_bridge(&mut self) {
        self.nodes.clear();
        self.struts.clear();
        let pts: [(GooKind, Vec2, bool); 16] = [
            // Bottom chord anchored cleanly ON TOP of left (-0.60) & right (-1.70) mossy cliffs!
            (GooKind::Black, Vec2::new(-5.7, -0.02), true),
            (GooKind::Black, Vec2::new(-4.0, -0.02), true),
            (GooKind::Black, Vec2::new(-2.1, -0.18), false),
            (GooKind::Black, Vec2::new(-0.2, -0.16), false),
            (GooKind::Black, Vec2::new(1.6, -0.22), false),
            (GooKind::Black, Vec2::new(3.1, -0.78), false),
            (GooKind::Black, Vec2::new(4.3, -1.12), true),
            // Mid chord with gleaming emerald-green reusable goo balls!
            (GooKind::Black, Vec2::new(-4.7, 1.35), false),
            (GooKind::Green, Vec2::new(-3.0, 1.25), false),
            (GooKind::Black, Vec2::new(-1.2, 1.30), false),
            (GooKind::Green, Vec2::new(0.6, 1.38), false),
            (GooKind::Green, Vec2::new(2.2, 1.28), false),
            (GooKind::Black, Vec2::new(3.6, 0.55), false),
            // Top chord + left tower turret
            (GooKind::Black, Vec2::new(-3.6, 2.75), false),
            (GooKind::Black, Vec2::new(-1.7, 2.50), false),
            (GooKind::Black, Vec2::new(0.8, 2.55), false),
        ];
        for (i, (k, p, fx)) in pts.into_iter().enumerate() {
            self.nodes.push(GooNode {
                kind: k,
                pos: p,
                prev_pos: p,
                vel: Vec2::ZERO,
                state: GooState::Structural { fixed: fx },
                blink_phase: i as f32 * 0.61,
            });
        }
        let edges = [
            (0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6),
            (0, 7), (7, 1), (1, 8), (8, 2), (2, 9), (9, 3), (3, 10), (10, 4), (4, 11), (11, 5), (5, 12), (12, 6),
            (7, 8), (8, 9), (9, 10), (10, 11), (11, 12),
            (7, 13), (8, 13), (8, 14), (9, 14), (10, 14), (10, 15), (11, 15), (13, 14), (14, 15),
        ];
        for (a, b) in edges {
            self.add_strut(a, b);
        }
        // 2 Pink helium balloons gently lifting mid-span & right-span!
        for (anchor, bx, by) in [(14usize, -1.7, 4.35), (15usize, 0.8, 4.45)] {
            let bi = self.nodes.len();
            self.nodes.push(GooNode {
                kind: GooKind::Balloon,
                pos: Vec2::new(bx, by),
                prev_pos: Vec2::new(bx, by),
                vel: Vec2::ZERO,
                state: GooState::Structural { fixed: false },
                blink_phase: 0.0,
            });
            self.add_strut(anchor, bi);
        }
    }

    fn build_hazard_showcase(&mut self) {
        self.nodes.clear();
        self.struts.clear();
        let pts = [
            (GooKind::Iron, Vec2::new(-4.8, 0.02), true),
            (GooKind::Iron, Vec2::new(-2.8, 0.02), false),
            (GooKind::Iron, Vec2::new(-0.8, 0.02), false),
            (GooKind::Black, Vec2::new(1.2, 0.42), false),
            (GooKind::Green, Vec2::new(3.2, 0.42), false),
            (GooKind::Iron, Vec2::new(-3.8, 1.85), false),
            (GooKind::Iron, Vec2::new(-1.8, 1.85), false),
            (GooKind::Black, Vec2::new(0.2, 1.95), false),
            (GooKind::Black, Vec2::new(2.2, 1.95), false),
            (GooKind::Drop, Vec2::new(-0.8, -1.65), false),
        ];
        for (i, (k, p, fx)) in pts.into_iter().enumerate() {
            self.nodes.push(GooNode {
                kind: k,
                pos: p,
                prev_pos: p,
                vel: Vec2::ZERO,
                state: GooState::Structural { fixed: fx },
                blink_phase: i as f32 * 0.7,
            });
        }
        for (a, b) in [
            (0, 1), (1, 2), (2, 3), (3, 4),
            (0, 5), (5, 1), (1, 6), (6, 2), (2, 7), (7, 3), (3, 8), (8, 4),
            (5, 6), (6, 7), (7, 8), (2, 9),
        ] {
            self.add_strut(a, b);
        }
    }
}

fn kind_color_idx(k: GooKind) -> u8 {
    match k {
        GooKind::Black => 0,
        GooKind::Green => 1,
        GooKind::Balloon => 2,
        GooKind::Drop => 3,
        GooKind::Iron => 4,
    }
}

fn point_to_segment_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len2 = ab.length_squared();
    if len2 < 1e-6 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len2).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

fn build_levels() -> Vec<LevelDef> {
    let base_starter = vec![
        (GooKind::Black, Vec2::new(-5.5, -0.35), true),
        (GooKind::Black, Vec2::new(-3.8, -0.35), true),
        (GooKind::Black, Vec2::new(-4.65, 1.05), false),
    ];
    let starter_edges = vec![(0, 1), (0, 2), (1, 2)];

    vec![
        // 1
        LevelDef {
            name: "第1关 · 初遇吸管",
            hint: "拖球搭桥到吸管",
            sign_text: "拖球搭桥到吸管",
            mood: WogMood::Morning,
            has_windmill: false,
            pipe: PipeGoal { pos: Vec2::new(4.8, 3.0), pull_radius: PIPE_PULL_RADIUS, target: 6 },
            terrain: vec![
                TerrainBox::new(-5.8, -3.4, 3.6, 2.8, true),
                TerrainBox::new(5.8, -3.4, 3.2, 2.8, true),
            ],
            saws: vec![],
            spikes: vec![],
            wind: vec![],
            init_nodes: base_starter.clone(),
            init_struts: starter_edges.clone(),
            reserve: vec![(GooKind::Black, 10)],
        },
        // 2
        LevelDef {
            name: "第2关 · 小小高塔",
            hint: "用三角形稳稳向上搭",
            sign_text: "三角形最稳固",
            mood: WogMood::Morning,
            has_windmill: false,
            pipe: PipeGoal { pos: Vec2::new(0.0, 5.2), pull_radius: PIPE_PULL_RADIUS, target: 8 },
            terrain: vec![TerrainBox::new(0.0, -3.8, 8.6, 2.8, true)],
            saws: vec![],
            spikes: vec![],
            wind: vec![],
            init_nodes: vec![
                (GooKind::Black, Vec2::new(-1.1, -0.65), true),
                (GooKind::Black, Vec2::new(1.1, -0.65), true),
                (GooKind::Black, Vec2::new(0.0, 0.85), false),
            ],
            init_struts: vec![(0, 1), (0, 2), (1, 2)],
            reserve: vec![(GooKind::Black, 13)],
        },
        // 3
        LevelDef {
            name: "第3关 · 断崖飞桥",
            hint: "跨过深谷连接对岸",
            sign_text: "向对岸搭桥",
            mood: WogMood::Sunset,
            has_windmill: false,
            pipe: PipeGoal { pos: Vec2::new(6.0, 2.8), pull_radius: PIPE_PULL_RADIUS, target: 8 },
            terrain: vec![
                TerrainBox::new(-6.6, -3.4, 3.2, 2.8, true),
                TerrainBox::new(6.6, -3.4, 3.0, 2.8, true),
            ],
            saws: vec![],
            spikes: vec![],
            wind: vec![],
            init_nodes: base_starter.clone(),
            init_struts: starter_edges.clone(),
            reserve: vec![(GooKind::Black, 14)],
        },
        // 4
        LevelDef {
            name: "第4关 · 绿球重装",
            hint: "绿活球可拆下重新搭",
            sign_text: "绿球可拆下搬动",
            mood: WogMood::Morning,
            has_windmill: true,
            pipe: PipeGoal { pos: Vec2::new(5.8, 3.2), pull_radius: PIPE_PULL_RADIUS, target: 10 },
            terrain: vec![
                TerrainBox::new(-6.4, -3.5, 3.4, 2.8, true),
                TerrainBox::new(6.2, -3.5, 3.2, 2.8, true),
            ],
            saws: vec![],
            spikes: vec![],
            wind: vec![],
            init_nodes: vec![
                (GooKind::Black, Vec2::new(-5.5, -0.35), true),
                (GooKind::Black, Vec2::new(-3.8, -0.35), true),
                (GooKind::Green, Vec2::new(-4.65, 1.05), false),
            ],
            init_struts: vec![(0, 1), (0, 2), (1, 2)],
            reserve: vec![(GooKind::Green, 8), (GooKind::Black, 8)],
        },
        // 5 — Showcase Level: 风车峡谷 (matches `design_world_of_goo_3d.png`!)
        LevelDef {
            name: "第5关 · 风车峡谷",
            hint: "拖球搭桥到吸管",
            sign_text: "拖球搭桥到吸管",
            mood: WogMood::Sunset,
            has_windmill: true,
            pipe: PipeGoal { pos: Vec2::new(5.35, 3.05), pull_radius: PIPE_PULL_RADIUS, target: 12 },
            terrain: vec![
                TerrainBox::new(-6.2, -3.6, 3.4, 3.0, true),
                TerrainBox::new(6.4, -4.4, 3.2, 2.7, true),
            ],
            saws: vec![],
            spikes: vec![],
            wind: vec![WindZone { x_min: -3.0, x_max: 3.5, force: Vec2::new(1.4, 0.0), gust_freq: 1.6 }],
            init_nodes: vec![
                (GooKind::Black, Vec2::new(-5.6, -0.02), true),
                (GooKind::Black, Vec2::new(-3.8, -0.02), true),
                (GooKind::Green, Vec2::new(-4.7, 1.35), false),
            ],
            init_struts: vec![(0, 1), (0, 2), (1, 2)],
            reserve: vec![(GooKind::Black, 10), (GooKind::Green, 6), (GooKind::Balloon, 2)],
        },
        // 6
        LevelDef {
            name: "第6关 · 气球浮桥",
            hint: "粉气球提拉桥身对抗重力",
            sign_text: "气球向上提拉",
            mood: WogMood::Dusk,
            has_windmill: true,
            pipe: PipeGoal { pos: Vec2::new(6.1, 4.1), pull_radius: PIPE_PULL_RADIUS, target: 10 },
            terrain: vec![
                TerrainBox::new(-6.6, -3.4, 3.2, 2.8, true),
                TerrainBox::new(6.8, -3.2, 2.8, 2.8, true),
            ],
            saws: vec![],
            spikes: vec![],
            wind: vec![WindZone { x_min: -4.0, x_max: 4.0, force: Vec2::new(-1.8, 0.0), gust_freq: 2.0 }],
            init_nodes: base_starter.clone(),
            init_struts: starter_edges.clone(),
            reserve: vec![(GooKind::Black, 9), (GooKind::Green, 5), (GooKind::Balloon, 3)],
        },
        // 7
        LevelDef {
            name: "第7关 · 尖刺深谷",
            hint: "水滴球垂降越过尖刺",
            sign_text: "小心底部尖刺",
            mood: WogMood::Dusk,
            has_windmill: false,
            pipe: PipeGoal { pos: Vec2::new(5.8, 2.4), pull_radius: PIPE_PULL_RADIUS, target: 9 },
            terrain: vec![
                TerrainBox::new(-6.2, -3.6, 3.4, 3.0, true),
                TerrainBox::new(6.2, -3.6, 3.2, 3.0, true),
                TerrainBox::new(0.0, -4.6, 3.0, 1.4, false),
            ],
            saws: vec![],
            spikes: vec![
                SpikeHazard { pos: Vec2::new(-1.6, -3.2), half_w: 0.48, height: 1.05 },
                SpikeHazard { pos: Vec2::new(0.0, -3.2), half_w: 0.48, height: 1.05 },
                SpikeHazard { pos: Vec2::new(1.6, -3.2), half_w: 0.48, height: 1.05 },
            ],
            wind: vec![],
            init_nodes: base_starter.clone(),
            init_struts: starter_edges.clone(),
            reserve: vec![(GooKind::Black, 8), (GooKind::Drop, 5), (GooKind::Green, 4)],
        },
        // 8
        LevelDef {
            name: "第8关 · 刀轮窄道",
            hint: "搭拱桥绕开旋转刀轮",
            sign_text: "绕开旋转刀轮",
            mood: WogMood::Dusk,
            has_windmill: false,
            pipe: PipeGoal { pos: Vec2::new(6.0, 3.5), pull_radius: PIPE_PULL_RADIUS, target: 10 },
            terrain: vec![
                TerrainBox::new(-6.4, -3.4, 3.2, 2.8, true),
                TerrainBox::new(6.4, -3.4, 3.0, 2.8, true),
            ],
            saws: vec![SawHazard { center: Vec2::new(0.2, 0.9), radius: 0.92, speed: 5.5, phase: 0.0, patrol_amp: Vec2::new(0.0, 1.1) }],
            spikes: vec![],
            wind: vec![],
            init_nodes: base_starter.clone(),
            init_struts: starter_edges.clone(),
            reserve: vec![(GooKind::Black, 10), (GooKind::Green, 5), (GooKind::Balloon, 2)],
        },
        // 9
        LevelDef {
            name: "第9关 · 强风斜拉",
            hint: "迎风加斜撑稳住桥身",
            sign_text: "侧风吹动桥梁",
            mood: WogMood::Sunset,
            has_windmill: true,
            pipe: PipeGoal { pos: Vec2::new(6.1, 4.4), pull_radius: PIPE_PULL_RADIUS, target: 11 },
            terrain: vec![
                TerrainBox::new(-6.4, -3.6, 3.2, 2.8, true),
                TerrainBox::new(6.5, -3.6, 3.0, 2.8, true),
            ],
            saws: vec![],
            spikes: vec![SpikeHazard { pos: Vec2::new(0.0, -3.2), half_w: 0.7, height: 1.1 }],
            wind: vec![WindZone { x_min: -4.5, x_max: 4.5, force: Vec2::new(3.2, 0.4), gust_freq: 2.2 }],
            init_nodes: base_starter.clone(),
            init_struts: starter_edges.clone(),
            reserve: vec![(GooKind::Black, 10), (GooKind::Green, 6), (GooKind::Balloon, 3)],
        },
        // 10 — Hazard Showcase: 铁球护卫
        LevelDef {
            name: "第10关 · 铁球护卫",
            hint: "灰铁球耐撞击抵御刀轮",
            sign_text: "灰铁球防切断",
            mood: WogMood::Dusk,
            has_windmill: true,
            pipe: PipeGoal { pos: Vec2::new(5.9, 3.4), pull_radius: PIPE_PULL_RADIUS, target: 10 },
            terrain: vec![
                TerrainBox::new(-5.8, -3.5, 3.4, 2.9, true),
                TerrainBox::new(6.2, -3.5, 3.0, 2.9, true),
            ],
            saws: vec![
                SawHazard { center: Vec2::new(-1.8, -1.35), radius: 0.88, speed: 6.2, phase: 0.0, patrol_amp: Vec2::new(0.9, 0.0) },
                SawHazard { center: Vec2::new(2.3, 3.25), radius: 0.78, speed: -5.4, phase: 1.5, patrol_amp: Vec2::new(0.0, 0.65) },
            ],
            spikes: vec![
                SpikeHazard { pos: Vec2::new(-0.2, -3.2), half_w: 0.55, height: 1.05 },
                SpikeHazard { pos: Vec2::new(1.3, -3.2), half_w: 0.55, height: 1.05 },
            ],
            wind: vec![],
            init_nodes: vec![
                (GooKind::Iron, Vec2::new(-5.0, -0.25), true),
                (GooKind::Iron, Vec2::new(-3.2, -0.25), true),
                (GooKind::Iron, Vec2::new(-4.1, 1.25), false),
            ],
            init_struts: vec![(0, 1), (0, 2), (1, 2)],
            reserve: vec![(GooKind::Iron, 6), (GooKind::Black, 8), (GooKind::Drop, 3)],
        },
        // 11
        LevelDef {
            name: "第11关 · 双险峡谷",
            hint: "气球配合铁球过双刀轮",
            sign_text: "组合运用胶球",
            mood: WogMood::Sunset,
            has_windmill: true,
            pipe: PipeGoal { pos: Vec2::new(6.2, 4.2), pull_radius: PIPE_PULL_RADIUS, target: 12 },
            terrain: vec![
                TerrainBox::new(-6.6, -3.5, 3.0, 2.9, true),
                TerrainBox::new(6.6, -3.5, 3.0, 2.9, true),
            ],
            saws: vec![
                SawHazard { center: Vec2::new(-1.8, 0.6), radius: 0.80, speed: 6.0, phase: 0.0, patrol_amp: Vec2::new(0.0, 0.8) },
                SawHazard { center: Vec2::new(2.1, 1.8), radius: 0.80, speed: -6.0, phase: 1.2, patrol_amp: Vec2::new(0.0, 0.8) },
            ],
            spikes: vec![SpikeHazard { pos: Vec2::new(0.0, -3.4), half_w: 0.65, height: 1.1 }],
            wind: vec![WindZone { x_min: -3.5, x_max: 3.5, force: Vec2::new(2.1, 0.0), gust_freq: 1.8 }],
            init_nodes: base_starter.clone(),
            init_struts: starter_edges.clone(),
            reserve: vec![(GooKind::Iron, 5), (GooKind::Green, 6), (GooKind::Black, 8), (GooKind::Balloon, 3)],
        },
        // 12
        LevelDef {
            name: "第12关 · 终章云端管",
            hint: "冲上云端达成终章通关",
            sign_text: "终章云端吸管",
            mood: WogMood::Sunset,
            has_windmill: true,
            pipe: PipeGoal { pos: Vec2::new(5.8, 5.1), pull_radius: PIPE_PULL_RADIUS, target: 14 },
            terrain: vec![
                TerrainBox::new(-6.4, -3.6, 3.2, 2.8, true),
                TerrainBox::new(6.4, -4.1, 2.8, 2.4, true),
            ],
            saws: vec![SawHazard { center: Vec2::new(0.0, 1.6), radius: 0.90, speed: 6.4, phase: 0.4, patrol_amp: Vec2::new(1.2, 0.4) }],
            spikes: vec![
                SpikeHazard { pos: Vec2::new(-1.8, -3.4), half_w: 0.52, height: 1.05 },
                SpikeHazard { pos: Vec2::new(1.8, -3.4), half_w: 0.52, height: 1.05 },
            ],
            wind: vec![WindZone { x_min: -4.0, x_max: 4.0, force: Vec2::new(-2.4, 0.5), gust_freq: 2.1 }],
            init_nodes: vec![
                (GooKind::Iron, Vec2::new(-5.4, -0.35), true),
                (GooKind::Iron, Vec2::new(-3.6, -0.35), true),
                (GooKind::Green, Vec2::new(-4.5, 1.05), false),
            ],
            init_struts: vec![(0, 1), (0, 2), (1, 2)],
            reserve: vec![(GooKind::Black, 10), (GooKind::Green, 6), (GooKind::Iron, 4), (GooKind::Balloon, 3), (GooKind::Drop, 2)],
        },
        // 13 — Sandbox: 自由冲天塔
        LevelDef {
            name: "自由冲天塔",
            hint: "无限胶球挑战最高纪录",
            sign_text: "自由冲天塔",
            mood: WogMood::Sunset,
            has_windmill: true,
            pipe: PipeGoal { pos: Vec2::new(0.0, 24.0), pull_radius: 1.2, target: 999 },
            terrain: vec![TerrainBox::new(0.0, -3.8, 9.6, 2.8, true)],
            saws: vec![],
            spikes: vec![],
            wind: vec![],
            init_nodes: vec![
                (GooKind::Iron, Vec2::new(-1.3, -0.6), true),
                (GooKind::Iron, Vec2::new(1.3, -0.6), true),
                (GooKind::Black, Vec2::new(0.0, 0.9), false),
            ],
            init_struts: vec![(0, 1), (0, 2), (1, 2)],
            reserve: vec![(GooKind::Black, 8), (GooKind::Green, 4), (GooKind::Balloon, 2)],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_13_levels_are_valid() {
        let g = WorldOfGooGame::new(WogSave::default());
        assert_eq!(g.levels.len(), 13);
        for (i, lvl) in g.levels.iter().enumerate() {
            assert!(!lvl.init_nodes.is_empty(), "level {i} needs init_nodes");
            assert!(!lvl.terrain.is_empty(), "level {i} needs terrain");
            assert!(lvl.pipe.target > 0, "level {i} needs pipe target");
        }
    }

    #[test]
    fn xpbd_bridge_settles_without_nan() {
        let mut g = WorldOfGooGame::new(WogSave::default());
        g.prepare_preview_scene("gameplay");
        let _ = g.release_drag();
        for _ in 0..180 {
            g.advance(1.0 / 60.0);
        }
        for n in &g.nodes {
            assert!(n.pos.is_finite(), "node pos became non-finite: {:?}", n.pos);
            assert!(n.vel.is_finite(), "node vel became non-finite: {:?}", n.vel);
        }
    }

    #[test]
    fn grab_drag_attach_black_ball() {
        let mut g = WorldOfGooGame::new(WogSave::default());
        g.load_level(0);
        let crawl_idx = g
            .nodes
            .iter()
            .position(|n| matches!(n.state, GooState::Crawling { .. }))
            .unwrap();
        let start_pos = g.nodes[crawl_idx].pos;
        assert!(g.try_grab(start_pos));
        g.update_drag(Vec2::new(-3.0, 1.4));
        assert!(g.preview_anchors.len() >= 2);
        let struts_before = g.struts.len();
        assert!(g.release_drag());
        assert!(g.struts.len() >= struts_before + 2);
        assert!(matches!(g.nodes[crawl_idx].state, GooState::Structural { .. }));
    }

    #[test]
    fn detach_green_and_balloon_nodes() {
        let mut g = WorldOfGooGame::new(WogSave::default());
        g.prepare_preview_scene("gameplay");
        let _ = g.release_drag();
        let green_idx = g
            .nodes
            .iter()
            .position(|n| n.kind == GooKind::Green && matches!(n.state, GooState::Structural { fixed: false }))
            .unwrap();
        let gp = g.nodes[green_idx].pos;
        assert!(g.try_grab(gp));
        assert!(matches!(g.nodes[green_idx].state, GooState::Grabbed));
        assert!(g.struts.iter().filter(|s| s.a == green_idx || s.b == green_idx).all(|s| s.broken));
    }

    #[test]
    fn balloon_lifts_node_upward() {
        let mut g = WorldOfGooGame::new(WogSave::default());
        g.load_level(4);
        let bi = g.nodes.len();
        g.nodes.push(GooNode {
            kind: GooKind::Balloon,
            pos: Vec2::new(0.0, 0.0),
            prev_pos: Vec2::new(0.0, 0.0),
            vel: Vec2::ZERO,
            state: GooState::Structural { fixed: false },
            blink_phase: 0.0,
        });
        let y0 = g.nodes[bi].pos.y;
        for _ in 0..30 {
            g.advance(1.0 / 60.0);
        }
        assert!(g.nodes[bi].pos.y > y0 + 0.5, "balloon should float upward");
    }

    #[test]
    fn sawblade_cuts_black_but_spares_iron() {
        let mut g = WorldOfGooGame::new(WogSave::default());
        g.load_level(9); // Level 10 has sawblade near (-1.8, -1.35)
        let saw_pos = g.levels[9].saws[0].center;
        let iron_i = g.nodes.len();
        g.nodes.push(GooNode {
            kind: GooKind::Iron,
            pos: saw_pos,
            prev_pos: saw_pos,
            vel: Vec2::ZERO,
            state: GooState::Structural { fixed: false },
            blink_phase: 0.0,
        });
        let black_i = g.nodes.len();
        g.nodes.push(GooNode {
            kind: GooKind::Black,
            pos: saw_pos,
            prev_pos: saw_pos,
            vel: Vec2::ZERO,
            state: GooState::Structural { fixed: false },
            blink_phase: 0.0,
        });
        g.advance(1.0 / 60.0);
        assert!(!matches!(g.nodes[iron_i].state, GooState::Popped), "iron must survive saw");
        assert!(matches!(g.nodes[black_i].state, GooState::Popped), "black must pop on saw");
    }

    #[test]
    fn spikes_pop_black_ball() {
        let mut g = WorldOfGooGame::new(WogSave::default());
        g.load_level(6); // Level 7 has spike at (0.0, -3.2)
        let sp = g.levels[6].spikes[1].pos + Vec2::new(0.0, 0.35);
        let bi = g.nodes.len();
        g.nodes.push(GooNode {
            kind: GooKind::Black,
            pos: sp,
            prev_pos: sp,
            vel: Vec2::ZERO,
            state: GooState::Structural { fixed: false },
            blink_phase: 0.0,
        });
        g.advance(1.0 / 60.0);
        assert!(matches!(g.nodes[bi].state, GooState::Popped));
    }

    #[test]
    fn pipe_suction_triggers_victory_and_stars() {
        let mut g = WorldOfGooGame::new(WogSave::default());
        g.load_level(0); // target = 6
        let pipe = g.levels[0].pipe.pos;
        g.collected = 5;
        g.nodes.push(GooNode {
            kind: GooKind::Black,
            pos: pipe,
            prev_pos: pipe,
            vel: Vec2::ZERO,
            state: GooState::Crawling { target_node: 0, hop_phase: 0.0 },
            blink_phase: 0.0,
        });
        for _ in 0..80 {
            g.advance(1.0 / 60.0);
        }
        assert!(matches!(g.outcome, WogOutcome::Victory { .. }));
        assert!(g.save.level_stars[0] >= 1);
    }

    #[test]
    fn undo_restores_prior_graph() {
        let mut g = WorldOfGooGame::new(WogSave::default());
        g.load_level(0);
        let struts_initial = g.struts.len();
        let crawl_idx = g
            .nodes
            .iter()
            .position(|n| matches!(n.state, GooState::Crawling { .. }))
            .unwrap();
        let p = g.nodes[crawl_idx].pos;
        assert!(g.try_grab(p));
        g.update_drag(Vec2::new(-3.0, 1.4));
        assert!(g.release_drag());
        assert!(g.struts.len() > struts_initial);
        assert!(g.undo());
        assert_eq!(g.struts.len(), struts_initial);
    }

    #[test]
    fn zero_dt_frame_never_produces_nan() {
        let mut g = WorldOfGooGame::new(WogSave::default());
        g.prepare_preview_scene("gameplay");
        g.advance(0.0);
        g.advance(0.0);
        for n in &g.nodes {
            assert!(n.pos.is_finite(), "node pos NaN on dt=0: {:?}", n.pos);
            assert!(n.vel.is_finite(), "node vel NaN on dt=0: {:?}", n.vel);
        }
    }

    #[test]
    fn save_round_trips_cleanly() {
        let mut g = WorldOfGooGame::new(WogSave::default());
        g.save.level_stars[4] = 3;
        g.save.best_extra[4] = 3;
        g.save.sandbox_max_height = 14.5;
        let json = serde_json::to_string(&g.save).unwrap();
        let loaded: WogSave = serde_json::from_str(&json).unwrap();
        assert_eq!(loaded.level_stars[4], 3);
        assert_eq!(loaded.best_extra[4], 3);
        assert!((loaded.sandbox_max_height - 14.5).abs() < 1e-4);
    }
}
