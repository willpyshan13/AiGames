//! Pure core state & procedural organic-grid rules for 「城镇叠叠乐」(Townscaper 3D).
//! Implements an irregular relaxed quad harbor basin, 9 Mediterranean stucco colors,
//! 4 lighting moods, undo/redo, persistence, and all 6 automatic architectural rules:
//!   1. Water click -> Stone quay foundation + white foam skirt
//!   2. Stack layers -> Colored cottage + hip/gable terracotta roof + warm windows
//!   3. Tall stack (>= 4) -> Pointed spire tower; alternating red/cream (>= 5) -> Coastal lighthouse
//!   4. Opposite banks across water -> Vaulted stone arch bridge
//!   5. Enclosed empty/terrace cell -> Lush courtyard garden with trees
//!   6. Height step of 1 -> Stone stairs + cross-alley bunting / clotheslines

use bevy::math::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::f32::consts::PI;

pub const GRID_N: usize = 13;
pub const VERT_N: usize = GRID_N + 1;
pub const CELL_SPACING: f32 = 1.42;
pub const HARBOR_RADIUS: f32 = 8.15;
pub const MAX_LAYERS: usize = 7;
pub const LAYER_HEIGHT: f32 = 1.05;
pub const QUAY_HEIGHT: f32 = 0.72;
pub const UNDO_LIMIT: usize = 64;

/// 9 approved Mediterranean colors (matching `design_townscaper_rules.png`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TsColorInfo {
    pub name: &'static str,
    pub wall: [f32; 3],
    pub roof: [f32; 3],
}

pub const PALETTE: [TsColorInfo; 9] = [
    TsColorInfo {
        name: "砖红",
        wall: [0.76, 0.30, 0.24],
        roof: [0.64, 0.24, 0.16],
    },
    TsColorInfo {
        name: "奶油",
        wall: [0.92, 0.87, 0.77],
        roof: [0.75, 0.34, 0.21],
    },
    TsColorInfo {
        name: "暖黄",
        wall: [0.90, 0.71, 0.31],
        roof: [0.72, 0.32, 0.19],
    },
    TsColorInfo {
        name: "珊瑚",
        wall: [0.87, 0.49, 0.41],
        roof: [0.68, 0.29, 0.18],
    },
    TsColorInfo {
        name: "青绿",
        wall: [0.29, 0.65, 0.66],
        roof: [0.62, 0.30, 0.20],
    },
    TsColorInfo {
        name: "灰蓝",
        wall: [0.42, 0.56, 0.69],
        roof: [0.35, 0.40, 0.48],
    },
    TsColorInfo {
        name: "草绿",
        wall: [0.49, 0.65, 0.44],
        roof: [0.66, 0.32, 0.20],
    },
    TsColorInfo {
        name: "灰紫",
        wall: [0.61, 0.55, 0.72],
        roof: [0.38, 0.35, 0.48],
    },
    TsColorInfo {
        name: "深灰",
        wall: [0.35, 0.38, 0.42],
        roof: [0.24, 0.27, 0.32],
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TimeMood {
    Sunrise,
    #[default]
    Day,
    Sunset,
    Night,
}

impl TimeMood {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sunrise => "日出",
            Self::Day => "白天",
            Self::Sunset => "落日",
            Self::Night => "夜晚",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Sunrise => Self::Day,
            Self::Day => Self::Sunset,
            Self::Sunset => Self::Night,
            Self::Night => Self::Sunrise,
        }
    }

    pub fn windows_lit(self) -> bool {
        matches!(self, Self::Sunset | Self::Night)
    }

    pub fn beacon_on(self) -> bool {
        matches!(self, Self::Sunset | Self::Night)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TsSfx {
    PlaceStone,
    PlaceHouse,
    PlaceTower,
    Remove,
    MoodSwitch,
    Undo,
    Clear,
    Preset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoverTarget {
    pub gx: usize,
    pub gz: usize,
    /// Layer index where a click would add a block (0 = water foundation).
    pub target_layer: usize,
    /// True if hovering an occupied cell's top or wall (used for subtle outline highlight).
    pub is_occupied: bool,
    /// Actual occupied cell hit by the ray (for right-click / long-press demolish when aiming at a side wall).
    pub remove_cell: Option<(usize, usize)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AxisDir {
    X, // connects (gx-1, gz) and (gx+1, gz)
    Z, // connects (gx, gz-1) and (gx, gz+1)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CanalArchSpan {
    pub gx: usize,
    pub gz: usize,
    pub axis: AxisDir,
    pub color_idx: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StairsEdge {
    pub from_gx: usize,
    pub from_gz: usize,
    pub from_layer: usize,
    pub to_gx: usize,
    pub to_gz: usize,
    /// 0 = -X, 1 = +X, 2 = -Z, 3 = +Z relative to `from`
    pub dir: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClotheslinePair {
    pub a: (usize, usize),
    pub b: (usize, usize),
    /// Shared layer index (above ground) where the line hangs.
    pub layer: usize,
}

/// Persisted town layout (`townscaper-v1.json`).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TownSave {
    /// Map key: `gz * GRID_N + gx`, value: bottom-to-top palette indices (len 1..=MAX_LAYERS).
    #[serde(default)]
    pub cells: BTreeMap<usize, Vec<u8>>,
    #[serde(default)]
    pub mood: TimeMood,
    #[serde(default)]
    pub selected_color: u8,
    #[serde(default = "default_true")]
    pub show_grid: bool,
    /// True once starter preset has been loaded or player has explicitly cleared/edited.
    #[serde(default)]
    pub initialized: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug)]
pub struct OrganicGrid {
    /// Vertex positions on XZ plane, indexed `vz * VERT_N + vx`.
    pub verts: Vec<Vec2>,
    /// Precomputed active mask for cells `gz * GRID_N + gx`.
    pub active: Vec<bool>,
}

impl OrganicGrid {
    pub fn build() -> Self {
        let half = GRID_N as f32 * 0.5 * CELL_SPACING;
        let mut verts = Vec::with_capacity(VERT_N * VERT_N);
        for vz in 0..VERT_N {
            for vx in 0..VERT_N {
                let bx = vx as f32 * CELL_SPACING - half;
                let bz = vz as f32 * CELL_SPACING - half;
                let r = (bx * bx + bz * bz).sqrt();
                let angle = bz.atan2(bx);
                // Smooth radial swirl + harmonic wobble so quads look hand-relaxed like Townscaper
                let radial_fade = (1.0 - (r / (half * 1.18)).clamp(0.0, 1.0)).max(0.0);
                let is_border = vx == 0 || vz == 0 || vx == GRID_N || vz == GRID_N;
                if is_border {
                    verts.push(Vec2::new(bx, bz));
                } else {
                    let swirl = 0.085 * radial_fade;
                    let sx = bx * swirl.cos() - bz * swirl.sin();
                    let sz = bx * swirl.sin() + bz * swirl.cos();
                    let h1 = (vx as f32 * 1.73 + vz as f32 * 2.11).sin();
                    let h2 = (vx as f32 * 2.37 - vz as f32 * 1.49).cos();
                    let h3 = (angle * 3.0 + r * 0.45).sin();
                    let jx = (h1 * 0.22 + h3 * 0.14) * radial_fade;
                    let jz = (h2 * 0.22 - h3 * 0.12) * radial_fade;
                    verts.push(Vec2::new(sx + jx, sz + jz));
                }
            }
        }
        // 3 gentle Laplacian relaxation passes to guarantee smooth organic convex quads
        let mut next = verts.clone();
        for _ in 0..3 {
            for vz in 1..GRID_N {
                for vx in 1..GRID_N {
                    let idx = vz * VERT_N + vx;
                    let sum = verts[idx - 1]
                        + verts[idx + 1]
                        + verts[idx - VERT_N]
                        + verts[idx + VERT_N];
                    next[idx] = verts[idx].lerp(sum * 0.25, 0.38);
                }
            }
            verts.copy_from_slice(&next);
        }

        let mut active = Vec::with_capacity(GRID_N * GRID_N);
        for gz in 0..GRID_N {
            for gx in 0..GRID_N {
                let c = Self::quad_center_from(&verts, gx, gz);
                active.push(c.length() <= HARBOR_RADIUS);
            }
        }
        Self { verts, active }
    }

    fn quad_center_from(verts: &[Vec2], gx: usize, gz: usize) -> Vec2 {
        let p0 = verts[gz * VERT_N + gx];
        let p1 = verts[gz * VERT_N + gx + 1];
        let p2 = verts[(gz + 1) * VERT_N + gx + 1];
        let p3 = verts[(gz + 1) * VERT_N + gx];
        (p0 + p1 + p2 + p3) * 0.25
    }

    pub fn is_active(&self, gx: usize, gz: usize) -> bool {
        gx < GRID_N && gz < GRID_N && self.active[gz * GRID_N + gx]
    }

    /// Returns corners `[p00, p10, p11, p01]` on the XZ plane.
    pub fn quad_corners(&self, gx: usize, gz: usize) -> [Vec2; 4] {
        [
            self.verts[gz * VERT_N + gx],
            self.verts[gz * VERT_N + gx + 1],
            self.verts[(gz + 1) * VERT_N + gx + 1],
            self.verts[(gz + 1) * VERT_N + gx],
        ]
    }

    pub fn quad_center(&self, gx: usize, gz: usize) -> Vec2 {
        let [a, b, c, d] = self.quad_corners(gx, gz);
        (a + b + c + d) * 0.25
    }

    /// Point-in-convex-quad test on the XZ plane (winding-independent).
    pub fn point_in_quad(&self, p: Vec2, gx: usize, gz: usize) -> bool {
        let q = self.quad_corners(gx, gz);
        point_in_quad_2d(p, q)
    }

    /// Finds the active water cell containing XZ point `p`.
    pub fn pick_water_cell(&self, p: Vec2) -> Option<(usize, usize)> {
        for gz in 0..GRID_N {
            for gx in 0..GRID_N {
                if self.is_active(gx, gz) && self.point_in_quad(p, gx, gz) {
                    return Some((gx, gz));
                }
            }
        }
        None
    }

    /// Top Y elevation for a given stack height (`h == 0` -> water surface at 0.0).
    pub fn top_y_for_height(h: usize) -> f32 {
        if h == 0 {
            0.0
        } else if h == 1 {
            QUAY_HEIGHT
        } else {
            QUAY_HEIGHT + (h - 1) as f32 * LAYER_HEIGHT
        }
    }

    /// Bottom/top Y elevation for a specific layer index `layer` (`0` = stone quay).
    pub fn layer_y_range(layer: usize) -> (f32, f32) {
        if layer == 0 {
            (0.0, QUAY_HEIGHT)
        } else {
            let y0 = QUAY_HEIGHT + (layer - 1) as f32 * LAYER_HEIGHT;
            (y0, y0 + LAYER_HEIGHT)
        }
    }
}

pub fn point_in_quad_2d(p: Vec2, q: [Vec2; 4]) -> bool {
    let mut pos = 0;
    let mut neg = 0;
    for i in 0..4 {
        let a = q[i];
        let b = q[(i + 1) % 4];
        let e = b - a;
        let v = p - a;
        let cross = e.x * v.y - e.y * v.x;
        if cross > 1e-6 {
            pos += 1;
        } else if cross < -1e-6 {
            neg += 1;
        }
    }
    pos == 0 || neg == 0
}

pub fn quad_is_convex(q: [Vec2; 4]) -> bool {
    let mut pos = 0;
    let mut neg = 0;
    for i in 0..4 {
        let a = q[i];
        let b = q[(i + 1) % 4];
        let c = q[(i + 2) % 4];
        let e1 = b - a;
        let e2 = c - b;
        let cross = e1.x * e2.y - e1.y * e2.x;
        if cross > 1e-5 {
            pos += 1;
        } else if cross < -1e-5 {
            neg += 1;
        }
    }
    (pos == 4) || (neg == 4)
}

#[derive(Clone, Debug)]
pub struct TownscaperGame {
    pub grid: OrganicGrid,
    pub save: TownSave,
    pub undo_stack: Vec<BTreeMap<usize, Vec<u8>>>,
    pub redo_stack: Vec<BTreeMap<usize, Vec<u8>>>,
    pub photo_mode: bool,
    pub hover_target: Option<HoverTarget>,
    /// Pop-in spring timers per cell `(gx, gz)` counting down from `1.0` to `0.0`.
    pub pop_timers: BTreeMap<(usize, usize), f32>,
    /// Animated elapsed clock for waves, seagulls, lighthouse beam, clouds.
    pub clock: f32,
    /// Orbit camera state around origin.
    pub cam_yaw: f32,
    pub cam_pitch: f32,
    pub cam_zoom: f32,
    pub cam_yaw_target: f32,
    pub cam_pitch_target: f32,
    pub cam_zoom_target: f32,
    pub cam_target_y: f32,
    pub save_dirty: bool,
    pub ui_dirty: bool,
    pub mesh_dirty: bool,
    pub sfx_queue: Vec<TsSfx>,
}

impl TownscaperGame {
    pub fn new(mut save: TownSave) -> Self {
        let grid = OrganicGrid::build();
        save.selected_color = save.selected_color.min((PALETTE.len() - 1) as u8);
        let load_default = !save.initialized && save.cells.is_empty();
        let mut game = Self {
            grid,
            save,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            photo_mode: false,
            hover_target: None,
            pop_timers: BTreeMap::new(),
            clock: 0.0,
            cam_yaw: 0.06,
            cam_pitch: 0.23,
            cam_zoom: 19.2,
            cam_yaw_target: 0.06,
            cam_pitch_target: 0.23,
            cam_zoom_target: 19.2,
            cam_target_y: 2.35,
            save_dirty: false,
            ui_dirty: true,
            mesh_dirty: true,
            sfx_queue: Vec::new(),
        };
        if load_default {
            game.populate_preset_cells();
            game.save.mood = TimeMood::Day;
            game.save.show_grid = true;
            game.save.selected_color = 4; // 青绿 highlighted on starter mockup
            game.save.initialized = true;
        }
        game
    }

    pub fn key(gx: usize, gz: usize) -> usize {
        gz * GRID_N + gx
    }

    pub fn unkey(k: usize) -> (usize, usize) {
        (k % GRID_N, k / GRID_N)
    }

    pub fn cell_stack(&self, gx: usize, gz: usize) -> &[u8] {
        if gx >= GRID_N || gz >= GRID_N {
            return &[];
        }
        self.save
            .cells
            .get(&Self::key(gx, gz))
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn cell_height(&self, gx: usize, gz: usize) -> usize {
        self.cell_stack(gx, gz).len()
    }

    pub fn total_blocks(&self) -> usize {
        self.save.cells.values().map(|v| v.len()).sum()
    }

    fn push_undo(&mut self) {
        self.undo_stack.push(self.save.cells.clone());
        if self.undo_stack.len() > UNDO_LIMIT {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    pub fn select_color(&mut self, idx: u8) {
        let clamped = idx.min((PALETTE.len() - 1) as u8);
        if self.save.selected_color != clamped {
            self.save.selected_color = clamped;
            self.save_dirty = true;
            self.ui_dirty = true;
        }
    }

    pub fn place_block(&mut self, gx: usize, gz: usize) -> bool {
        if !self.grid.is_active(gx, gz) {
            return false;
        }
        let k = Self::key(gx, gz);
        let current_len = self.save.cells.get(&k).map(Vec::len).unwrap_or(0);
        if current_len >= MAX_LAYERS {
            return false;
        }
        self.push_undo();
        let color = self.save.selected_color;
        self.save.cells.entry(k).or_default().push(color);
        let new_len = current_len + 1;
        self.save.initialized = true;
        self.pop_timers.insert((gx, gz), 1.0);
        self.mesh_dirty = true;
        self.save_dirty = true;
        self.ui_dirty = true;
        self.sfx_queue.push(if new_len == 1 {
            TsSfx::PlaceStone
        } else if new_len >= 4 {
            TsSfx::PlaceTower
        } else {
            TsSfx::PlaceHouse
        });
        true
    }

    pub fn remove_top_block(&mut self, gx: usize, gz: usize) -> bool {
        if gx >= GRID_N || gz >= GRID_N {
            return false;
        }
        let k = Self::key(gx, gz);
        if !self.save.cells.get(&k).is_some_and(|v| !v.is_empty()) {
            return false;
        }
        self.push_undo();
        if let Some(stack) = self.save.cells.get_mut(&k) {
            stack.pop();
            if stack.is_empty() {
                self.save.cells.remove(&k);
            }
        }
        self.pop_timers.insert((gx, gz), 0.72);
        self.mesh_dirty = true;
        self.save_dirty = true;
        self.ui_dirty = true;
        self.sfx_queue.push(TsSfx::Remove);
        true
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(self.save.cells.clone());
        self.save.cells = prev;
        self.mesh_dirty = true;
        self.save_dirty = true;
        self.ui_dirty = true;
        self.sfx_queue.push(TsSfx::Undo);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(self.save.cells.clone());
        self.save.cells = next;
        self.mesh_dirty = true;
        self.save_dirty = true;
        self.ui_dirty = true;
        self.sfx_queue.push(TsSfx::Undo);
        true
    }

    pub fn cycle_mood(&mut self) {
        self.save.mood = self.save.mood.next();
        self.save_dirty = true;
        self.ui_dirty = true;
        self.mesh_dirty = true;
        self.sfx_queue.push(TsSfx::MoodSwitch);
    }

    pub fn set_mood(&mut self, mood: TimeMood) {
        if self.save.mood != mood {
            self.save.mood = mood;
            self.save_dirty = true;
            self.ui_dirty = true;
            self.mesh_dirty = true;
        }
    }

    pub fn toggle_grid(&mut self) {
        self.save.show_grid = !self.save.show_grid;
        self.save_dirty = true;
        self.ui_dirty = true;
        self.mesh_dirty = true;
    }

    pub fn toggle_photo_mode(&mut self) {
        self.photo_mode = !self.photo_mode;
        self.ui_dirty = true;
    }

    pub fn clear_town(&mut self) {
        if !self.save.cells.is_empty() || !self.save.initialized {
            self.push_undo();
            self.save.cells.clear();
            self.save.initialized = true;
            self.pop_timers.clear();
            self.mesh_dirty = true;
            self.save_dirty = true;
            self.ui_dirty = true;
            self.sfx_queue.push(TsSfx::Clear);
        }
    }

    pub fn load_preset_town(&mut self) {
        self.push_undo();
        self.populate_preset_cells();
        self.save.initialized = true;
        for &k in self.save.cells.keys() {
            self.pop_timers.insert(Self::unkey(k), 1.0);
        }
        self.mesh_dirty = true;
        self.save_dirty = true;
        self.ui_dirty = true;
        self.sfx_queue.push(TsSfx::Preset);
    }

    /// Handcrafted harbor starter island mirroring `design_townscaper_3d_1798098033339.jpg`:
    /// - Front center canal with vaulted stone arch bridge
    /// - Front-right enclosed courtyard garden with trees
    /// - Back-right 5-story red-white striped lighthouse
    /// - Clustered colorful Mediterranean cottages, spire tower, stone stairs & clotheslines
    fn populate_preset_cells(&mut self) {
        self.save.cells.clear();
        let mut put = |gx: usize, gz: usize, layers: &[u8]| {
            if self.grid.is_active(gx, gz) {
                self.save.cells.insert(Self::key(gx, gz), layers.to_vec());
            }
        };
        // Color indices: 0砖红 1奶油 2暖黄 3珊瑚 4青绿 5灰蓝 6草绿 7灰紫 8深灰

        // --- Left peninsula (quay + cottages stepping up toward center) ---
        put(2, 6, &[1]); // outer stone quay tip
        put(2, 7, &[1]); // outer stone quay tip
        put(3, 5, &[1, 1, 1]); // cream cottage
        put(3, 6, &[0, 0, 0]); // front terracotta red cottage
        put(3, 7, &[1]); // front-left sea terrace
        put(4, 4, &[5, 5, 5]); // slate-blue back-left house
        put(4, 5, &[3, 3, 3]); // coral cottage
        put(4, 6, &[1, 1, 1, 1]); // cream 4-story spire corner house
        put(4, 7, &[1]); // stone stairs landing by canal

        // --- Back-center hill ridge ---
        put(5, 3, &[2, 2, 2]); // warm yellow back cottage
        put(5, 4, &[1, 1, 1, 1, 1]); // tall cream central spire tower (no red so spire, not lighthouse)
        put(6, 3, &[0, 0, 0, 0]); // terracotta hall behind bridge
        put(6, 4, &[2, 2, 2]); // warm yellow house facing inner canal
        put(7, 3, &[5, 5, 5]); // slate-blue gabled house
        put(7, 4, &[1, 1, 1]); // cream cottage across arch

        // --- Canal gap along gx == 5, gz == 5..8 (auto stone arch bridge spans here!) ---
        // Leave (5, 5) open between (4,5) coral and (6,5) warm-yellow -> inner arch bridge!
        // Leave (5, 6) open between (4,6) cream-4 and (6,6) coral -> iconic front arch bridge!
        // Leave (5, 7) and (5, 8) open as turquoise canal water mouth!

        // --- Center-right peninsula around the courtyard garden ---
        put(6, 5, &[2, 2, 2]); // warm yellow cottage overlooking front arch
        put(6, 6, &[3, 3]); // coral house flanking courtyard west side
        put(6, 7, &[1]); // front-center quay terrace right of canal mouth
        put(7, 5, &[5, 5, 5]); // slate-blue house flanking courtyard north side
        // (7, 6) = stone terrace surrounded on W(6,6), N(7,5), E(8,6) -> AUTO COURTYARD GARDEN!
        put(7, 6, &[1]);
        put(7, 7, &[1]); // low stone quay framing courtyard south wall
        put(8, 5, &[4, 4, 4]); // teal cottage behind garden
        put(8, 6, &[2, 2, 2]); // warm yellow house flanking courtyard east side
        put(8, 7, &[1]); // outer quay promenade

        // --- Far-right headland & iconic 5-story Red/White Lighthouse ---
        put(9, 4, &[1, 1, 1]); // cream lighthouse keeper cottage
        put(9, 5, &[0, 1, 0, 1, 0, 1]); // 6-layer alternating red-white LIGHTHOUSE!
        put(9, 6, &[6, 6]); // sage-green coastal cottage
        put(10, 5, &[1]); // lighthouse stone jetty
    }

    // -------------------------------------------------------------------------
    // 6 PURE ARCHITECTURAL AUTO-RULE QUERIES
    // -------------------------------------------------------------------------

    /// Rule 1: Cell has at least a stone quay foundation (`height >= 1`).
    pub fn is_stone_quay(&self, gx: usize, gz: usize) -> bool {
        self.cell_height(gx, gz) >= 1
    }

    /// Rule 3a: Lighthouse column (`height >= 5` with both brick-red `0` and cream `1`,
    /// or alternating colors in top 4 layers).
    pub fn is_lighthouse_column(&self, gx: usize, gz: usize) -> bool {
        let s = self.cell_stack(gx, gz);
        if s.len() < 5 {
            return false;
        }
        let has_red = s.iter().any(|&c| c == 0);
        let has_cream = s.iter().any(|&c| c == 1);
        let mut transitions = 0;
        for w in s.windows(2) {
            if w[0] != w[1] {
                transitions += 1;
            }
        }
        (has_red && has_cream) || transitions >= 2
    }

    /// Rule 3b: Pointed spire tower (`height >= 5`, not lighthouse, rising above at least 3 neighbors).
    pub fn is_spire_tower(&self, gx: usize, gz: usize) -> bool {
        let h = self.cell_height(gx, gz);
        if h < 5 || self.is_lighthouse_column(gx, gz) {
            return false;
        }
        let taller_or_eq = self
            .orth_neighbors(gx, gz)
            .into_iter()
            .filter(|&(nx, nz)| self.cell_height(nx, nz) >= h)
            .count();
        taller_or_eq <= 1
    }

    /// Rule 5: Enclosed courtyard garden — either empty active cell or `height == 1` stone terrace
    /// surrounded on at least 3 orthogonal sides by buildings (`height >= 2`).
    pub fn is_courtyard_garden(&self, gx: usize, gz: usize) -> bool {
        if !self.grid.is_active(gx, gz) {
            return false;
        }
        let h = self.cell_height(gx, gz);
        if h > 1 {
            return false;
        }
        let wall_sides = self
            .orth_neighbors(gx, gz)
            .into_iter()
            .filter(|&(nx, nz)| self.cell_height(nx, nz) >= 2)
            .count();
        wall_sides >= 3
    }

    /// Rule 4: Vaulted stone arch bridge spanning a water cell (`height == 0`) between
    /// two opposite orthogonal built cells (`height >= 2`).
    pub fn canal_arch_spans(&self) -> Vec<CanalArchSpan> {
        let mut out = Vec::new();
        for gz in 1..(GRID_N - 1) {
            for gx in 1..(GRID_N - 1) {
                if !self.grid.is_active(gx, gz) || self.cell_height(gx, gz) != 0 {
                    continue;
                }
                let west = self.cell_height(gx - 1, gz);
                let east = self.cell_height(gx + 1, gz);
                let north = self.cell_height(gx, gz - 1);
                let south = self.cell_height(gx, gz + 1);
                if west >= 2 && east >= 2 {
                    let c = self.cell_stack(gx - 1, gz).first().copied().unwrap_or(1);
                    out.push(CanalArchSpan {
                        gx,
                        gz,
                        axis: AxisDir::X,
                        color_idx: c,
                    });
                } else if north >= 2 && south >= 2 {
                    let c = self.cell_stack(gx, gz - 1).first().copied().unwrap_or(1);
                    out.push(CanalArchSpan {
                        gx,
                        gz,
                        axis: AxisDir::Z,
                        color_idx: c,
                    });
                }
            }
        }
        out
    }

    /// Rule 6a: Stone stairs connecting adjacent terraces/quays differing in height by exactly 1.
    pub fn stairs_edges(&self) -> Vec<StairsEdge> {
        let mut out = Vec::new();
        let dirs: [(isize, isize, usize); 4] = [(-1, 0, 0), (1, 0, 1), (0, -1, 2), (0, 1, 3)];
        for gz in 0..GRID_N {
            for gx in 0..GRID_N {
                let h = self.cell_height(gx, gz);
                if h == 0 || h >= 3 {
                    continue;
                }
                for (dx, dz, dir) in dirs {
                    let nx = gx as isize + dx;
                    let nz = gz as isize + dz;
                    if nx < 0 || nz < 0 || nx >= GRID_N as isize || nz >= GRID_N as isize {
                        continue;
                    }
                    let (nx, nz) = (nx as usize, nz as usize);
                    if self.cell_height(nx, nz) == h + 1 && !self.is_courtyard_garden(nx, nz) {
                        out.push(StairsEdge {
                            from_gx: gx,
                            from_gz: gz,
                            from_layer: h,
                            to_gx: nx,
                            to_gz: nz,
                            dir,
                        });
                    }
                }
            }
        }
        out
    }

    /// Rule 6b: Festive laundry / bunting clotheslines stretched across narrow 1-cell gaps
    /// between opposing buildings (`height >= 2`).
    pub fn clothesline_pairs(&self) -> Vec<ClotheslinePair> {
        let mut out = Vec::new();
        for gz in 0..GRID_N {
            for gx in 0..GRID_N {
                if gx + 2 < GRID_N {
                    let h1 = self.cell_height(gx, gz);
                    let hm = self.cell_height(gx + 1, gz);
                    let h2 = self.cell_height(gx + 2, gz);
                    if h1 >= 2 && h2 >= 2 && hm <= 1 && (gx + gz) % 2 == 0 {
                        out.push(ClotheslinePair {
                            a: (gx, gz),
                            b: (gx + 2, gz),
                            layer: h1.min(h2).min(3) - 1,
                        });
                    }
                }
                if gz + 2 < GRID_N {
                    let h1 = self.cell_height(gx, gz);
                    let hm = self.cell_height(gx, gz + 1);
                    let h2 = self.cell_height(gx, gz + 2);
                    if h1 >= 2 && h2 >= 2 && hm <= 1 && (gx + gz) % 3 == 1 {
                        out.push(ClotheslinePair {
                            a: (gx, gz),
                            b: (gx, gz + 2),
                            layer: h1.min(h2).min(3) - 1,
                        });
                    }
                }
            }
        }
        out
    }

    fn orth_neighbors(&self, gx: usize, gz: usize) -> Vec<(usize, usize)> {
        let mut n = Vec::with_capacity(4);
        if gx > 0 {
            n.push((gx - 1, gz));
        }
        if gx + 1 < GRID_N {
            n.push((gx + 1, gz));
        }
        if gz > 0 {
            n.push((gx, gz - 1));
        }
        if gz + 1 < GRID_N {
            n.push((gx, gz + 1));
        }
        n
    }

    pub fn has_neighbor_at_layer(&self, gx: usize, gz: usize, layer: usize) -> bool {
        self.orth_neighbors(gx, gz)
            .into_iter()
            .any(|(nx, nz)| self.cell_height(nx, nz) > layer)
    }

    /// True if side edge `i` (`0`: `(p00->p10)` i.e. `-Z`, `1`: `(p10->p11)` i.e. `+X`,
    /// `2`: `(p11->p01)` i.e. `+Z`, `3`: `(p01->p00)` i.e. `-X`) faces open air/water at `layer`.
    pub fn edge_is_exposed(&self, gx: usize, gz: usize, layer: usize, edge: usize) -> bool {
        let (nx, nz) = match edge {
            0 => {
                if gz == 0 {
                    return true;
                }
                (gx, gz - 1)
            }
            1 => {
                if gx + 1 >= GRID_N {
                    return true;
                }
                (gx + 1, gz)
            }
            2 => {
                if gz + 1 >= GRID_N {
                    return true;
                }
                (gx, gz + 1)
            }
            _ => {
                if gx == 0 {
                    return true;
                }
                (gx - 1, gz)
            }
        };
        self.cell_height(nx, nz) <= layer
    }

    // -------------------------------------------------------------------------
    // Camera Controls & Tick
    // -------------------------------------------------------------------------

    pub fn orbit_by(&mut self, dyaw: f32, dpitch: f32) {
        self.cam_yaw_target += dyaw;
        self.cam_pitch_target = (self.cam_pitch_target + dpitch).clamp(0.18, 1.18);
    }

    pub fn zoom_by(&mut self, factor: f32) {
        self.cam_zoom_target = (self.cam_zoom_target * factor).clamp(9.5, 30.0);
    }

    pub fn reset_camera(&mut self) {
        self.cam_yaw_target = 0.06;
        self.cam_pitch_target = 0.23;
        self.cam_zoom_target = 19.2;
        self.cam_target_y = 2.35;
    }

    pub fn advance(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.clock += dt;

        // Smooth orbit damping
        let lerp = (1.0 - (-dt * 10.0).exp()).clamp(0.0, 1.0);
        self.cam_yaw += (self.cam_yaw_target - self.cam_yaw) * lerp;
        self.cam_pitch += (self.cam_pitch_target - self.cam_pitch) * lerp;
        self.cam_zoom += (self.cam_zoom_target - self.cam_zoom) * lerp;

        // Pop-in spring animations
        if !self.pop_timers.is_empty() {
            let mut done = Vec::new();
            for (&k, v) in self.pop_timers.iter_mut() {
                *v -= dt * 3.8;
                if *v <= 0.0 {
                    done.push(k);
                }
            }
            for k in done {
                self.pop_timers.remove(&k);
            }
        }
    }

    pub fn pop_scale_for(&self, gx: usize, gz: usize) -> f32 {
        let Some(&t) = self.pop_timers.get(&(gx, gz)) else {
            return 1.0;
        };
        let p = 1.0 - t.clamp(0.0, 1.0);
        // Elastic overshoot settle
        1.0 + (p * PI).sin() * 0.14 * (1.0 - p) - (1.0 - p).powi(3) * 0.32
    }

    /// Configures deterministic preview scenes for automated captures.
    pub fn prepare_preview_scene(&mut self, scene: &str) {
        self.populate_preset_cells();
        self.pop_timers.clear();
        self.cam_yaw = 0.06;
        self.cam_yaw_target = 0.06;
        self.cam_pitch = 0.23;
        self.cam_pitch_target = 0.23;
        self.cam_zoom = 19.2;
        self.cam_zoom_target = 19.2;
        self.cam_target_y = 2.35;
        self.photo_mode = false;
        self.save.show_grid = true;
        match scene {
            "sunrise" => {
                self.save.mood = TimeMood::Sunrise;
                self.save.selected_color = 3;
                self.hover_target = None;
            }
            "sunset" => {
                self.save.mood = TimeMood::Sunset;
                self.save.selected_color = 2;
                self.hover_target = None;
            }
            "night" => {
                self.save.mood = TimeMood::Night;
                self.save.selected_color = 0;
                self.hover_target = None;
            }
            "orbit_back" => {
                self.save.mood = TimeMood::Night;
                self.save.selected_color = 5;
                self.cam_yaw = PI + 0.35;
                self.cam_yaw_target = PI + 0.35;
                self.cam_pitch = 0.28;
                self.cam_pitch_target = 0.28;
                self.hover_target = None;
            }
            "photo" => {
                self.save.mood = TimeMood::Day;
                self.photo_mode = true;
                self.save.show_grid = false;
                self.hover_target = None;
            }
            _ => {
                self.save.mood = TimeMood::Day;
                self.save.selected_color = 4;
                self.hover_target = Some(HoverTarget {
                    gx: 5,
                    gz: 8,
                    target_layer: 0,
                    is_occupied: false,
                    remove_cell: None,
                });
            }
        }
        self.mesh_dirty = true;
        self.ui_dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn organic_grid_quads_convex_and_seamless() {
        let g = OrganicGrid::build();
        let mut active_count = 0;
        for gz in 0..GRID_N {
            for gx in 0..GRID_N {
                let q = g.quad_corners(gx, gz);
                assert!(
                    quad_is_convex(q),
                    "quad ({gx},{gz}) must stay strictly convex: {q:?}"
                );
                if g.is_active(gx, gz) {
                    active_count += 1;
                    let c = g.quad_center(gx, gz);
                    assert!(g.point_in_quad(c, gx, gz));
                }
            }
        }
        assert!(active_count > 75 && active_count < 140);
    }

    #[test]
    fn place_stack_remove_undo_redo() {
        let mut g = TownscaperGame::new(TownSave::default());
        g.clear_town();
        assert_eq!(g.total_blocks(), 0);
        g.select_color(0);
        assert!(g.place_block(6, 6));
        assert!(g.place_block(6, 6));
        assert_eq!(g.cell_height(6, 6), 2);
        assert!(g.remove_top_block(6, 6));
        assert_eq!(g.cell_height(6, 6), 1);
        assert!(g.undo());
        assert_eq!(g.cell_height(6, 6), 2);
        assert!(g.redo());
        assert_eq!(g.cell_height(6, 6), 1);
    }

    #[test]
    fn courtyard_garden_rule_triggers_when_enclosed() {
        let mut g = TownscaperGame::new(TownSave::default());
        g.clear_town();
        g.select_color(2);
        // Enclose (6,6) on N, W, E
        g.place_block(6, 5);
        g.place_block(6, 5);
        g.place_block(5, 6);
        g.place_block(5, 6);
        g.place_block(7, 6);
        g.place_block(7, 6);
        assert!(g.is_courtyard_garden(6, 6));
        g.place_block(6, 6); // stone terrace inside courtyard stays garden!
        assert!(g.is_courtyard_garden(6, 6));
        g.place_block(6, 6); // building inside stops being garden
        assert!(!g.is_courtyard_garden(6, 6));
    }

    #[test]
    fn canal_arch_rule_triggers_over_water() {
        let mut g = TownscaperGame::new(TownSave::default());
        g.clear_town();
        g.select_color(1);
        for _ in 0..2 {
            g.place_block(4, 6);
            g.place_block(6, 6);
        }
        let spans = g.canal_arch_spans();
        assert_eq!(spans.len(), 1);
        assert_eq!((spans[0].gx, spans[0].gz), (5, 6));
        assert_eq!(spans[0].axis, AxisDir::X);
    }

    #[test]
    fn lighthouse_rule_triggers_on_tall_tower() {
        let mut g = TownscaperGame::new(TownSave::default());
        g.clear_town();
        for i in 0..5 {
            g.select_color(if i % 2 == 0 { 0 } else { 1 });
            g.place_block(6, 6);
        }
        assert!(g.is_lighthouse_column(6, 6));
        assert!(!g.is_spire_tower(6, 6));
    }

    #[test]
    fn preset_town_has_all_architectural_features() {
        let g = TownscaperGame::new(TownSave::default());
        assert!(g.total_blocks() > 50);
        assert!(!g.canal_arch_spans().is_empty(), "preset needs arch bridges");
        let has_garden = (0..GRID_N)
            .flat_map(|gz| (0..GRID_N).map(move |gx| (gx, gz)))
            .any(|(gx, gz)| g.is_courtyard_garden(gx, gz));
        assert!(has_garden, "preset needs courtyard garden");
        let has_lighthouse = (0..GRID_N)
            .flat_map(|gz| (0..GRID_N).map(move |gx| (gx, gz)))
            .any(|(gx, gz)| g.is_lighthouse_column(gx, gz));
        assert!(has_lighthouse, "preset needs lighthouse");
        assert!(!g.stairs_edges().is_empty(), "preset needs stone stairs");
        assert!(!g.clothesline_pairs().is_empty(), "preset needs clotheslines");
    }

    #[test]
    fn time_mood_cycles_all_four() {
        let mut g = TownscaperGame::new(TownSave::default());
        g.set_mood(TimeMood::Sunrise);
        assert_eq!(g.save.mood.label(), "日出");
        g.cycle_mood();
        assert_eq!(g.save.mood, TimeMood::Day);
        g.cycle_mood();
        assert_eq!(g.save.mood, TimeMood::Sunset);
        assert!(g.save.mood.windows_lit());
        g.cycle_mood();
        assert_eq!(g.save.mood, TimeMood::Night);
        assert!(g.save.mood.beacon_on());
        g.cycle_mood();
        assert_eq!(g.save.mood, TimeMood::Sunrise);
    }

    #[test]
    fn camera_orbit_and_zoom_clamps() {
        let mut g = TownscaperGame::new(TownSave::default());
        g.orbit_by(1.2, 5.0);
        assert!((g.cam_pitch_target - 1.18).abs() < 1e-4);
        g.orbit_by(-0.4, -10.0);
        assert!((g.cam_pitch_target - 0.18).abs() < 1e-4);
        g.zoom_by(0.01);
        assert!((g.cam_zoom_target - 9.5).abs() < 1e-4);
        g.zoom_by(100.0);
        assert!((g.cam_zoom_target - 30.0).abs() < 1e-4);
        g.reset_camera();
        assert!((g.cam_zoom_target - 19.2).abs() < 1e-4);
    }

    #[test]
    fn cleared_town_persists_after_reload() {
        let mut g = TownscaperGame::new(TownSave::default());
        assert!(g.total_blocks() > 50);
        g.clear_town();
        assert_eq!(g.total_blocks(), 0);
        assert!(g.save.initialized);
        let json = serde_json::to_string(&g.save).unwrap();
        let reloaded_save: TownSave = serde_json::from_str(&json).unwrap();
        let g2 = TownscaperGame::new(reloaded_save);
        assert_eq!(g2.total_blocks(), 0, "cleared town must stay empty on reload");
    }

    #[test]
    fn max_layers_cap_and_demolish() {
        let mut g = TownscaperGame::new(TownSave::default());
        g.clear_town();
        g.select_color(4);
        for i in 0..MAX_LAYERS {
            assert!(g.place_block(6, 6), "layer {i} should succeed");
        }
        assert_eq!(g.cell_height(6, 6), MAX_LAYERS);
        assert!(!g.place_block(6, 6), "must cap at MAX_LAYERS");
        for _ in 0..MAX_LAYERS {
            assert!(g.remove_top_block(6, 6));
        }
        assert_eq!(g.cell_height(6, 6), 0);
        assert!(!g.remove_top_block(6, 6));
    }

    #[test]
    fn step_by_step_all_six_rules_from_empty_sea() {
        let mut g = TownscaperGame::new(TownSave::default());
        g.clear_town();
        // Rule 1: water click -> stone quay
        g.select_color(1);
        assert!(g.place_block(4, 6));
        assert!(g.is_stone_quay(4, 6));
        // Rule 2: stack layer -> cottage
        assert!(g.place_block(4, 6));
        assert_eq!(g.cell_height(4, 6), 2);
        // Rule 4: opposite banks across water -> vaulted arch bridge
        assert!(g.place_block(6, 6));
        assert!(g.place_block(6, 6));
        assert_eq!(g.canal_arch_spans().len(), 1);
        // Rule 5: enclose (5,5) on W(4,5), N(5,4), E(6,5) -> courtyard garden
        g.place_block(4, 5);
        g.place_block(4, 5);
        g.place_block(5, 4);
        g.place_block(5, 4);
        g.place_block(6, 5);
        g.place_block(6, 5);
        assert!(g.is_courtyard_garden(5, 5));
        // Rule 6: height step of 1 -> stone stairs + cross-alley clothesline
        g.place_block(4, 7); // h=1 adjacent to (4,6) h=2
        assert!(!g.stairs_edges().is_empty());
        assert!(!g.clothesline_pairs().is_empty());
        // Rule 3: tall alternating red/cream -> lighthouse
        for i in 0..5 {
            g.select_color(if i % 2 == 0 { 0 } else { 1 });
            g.place_block(8, 5);
        }
        assert!(g.is_lighthouse_column(8, 5));
    }
}
