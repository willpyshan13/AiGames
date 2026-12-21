use super::*;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

const S2: f32 = std::f32::consts::SQRT_2;
pub(super) const TANGRAM_LEVEL_COUNT: usize = 120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PieceKind {
    LargeTri,
    MedTri,
    SmallTri,
    Square,
    Parallelogram,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PiecePose {
    pub(super) x: f32,
    pub(super) y: f32,
    /// Rotation in multiples of 45 degrees (0..8).
    pub(super) rot: u8,
    pub(super) flipped: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DifficultyTier {
    Starter,
    Intermediate,
    Master,
}

impl DifficultyTier {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Starter => "入门 ★",
            Self::Intermediate => "进阶 ★★",
            Self::Master => "大师 ★★★",
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct TangramLevel {
    pub(super) name: &'static str,
    pub(super) tier: DifficultyTier,
    pub(super) targets: [PiecePose; 7],
}

#[derive(Clone, Copy, Debug)]
pub(super) struct PieceState {
    pub(super) on_board: bool,
    pub(super) pose: PiecePose,
    pub(super) snapped_slot: Option<usize>,
}

pub(super) const PIECE_KINDS: [PieceKind; 7] = [
    PieceKind::LargeTri,
    PieceKind::LargeTri,
    PieceKind::MedTri,
    PieceKind::SmallTri,
    PieceKind::SmallTri,
    PieceKind::Square,
    PieceKind::Parallelogram,
];

pub(super) fn piece_colors(idx: usize) -> ([u8; 4], [u8; 4]) {
    match idx {
        0 => ([227, 101, 91, 255], [177, 61, 52, 255]),   // Coral Red (Large A)
        1 => ([240, 148, 70, 255], [190, 105, 30, 255]),  // Warm Orange (Large B)
        2 => ([99, 168, 122, 255], [61, 120, 81, 255]),   // Sage Green (Med)
        3 => ([94, 151, 209, 255], [45, 98, 153, 255]),   // Sky Blue (Small A)
        4 => ([140, 119, 201, 255], [90, 69, 150, 255]),  // Soft Purple (Small B)
        5 => ([242, 196, 77, 255], [189, 143, 28, 255]),  // Honey Gold (Square)
        _ => ([75, 168, 168, 255], [39, 115, 115, 255]),  // Teal (Parallelogram)
    }
}

/// Local polygon vertices centered near the piece's centroid so rotation feels natural.
pub(super) fn local_vertices(kind: PieceKind, flipped: bool) -> Vec<[f32; 2]> {
    let raw: Vec<[f32; 2]> = match kind {
        PieceKind::LargeTri => vec![[0.0, 0.0], [2.0 * S2, 0.0], [0.0, 2.0 * S2]],
        PieceKind::MedTri => vec![[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]],
        PieceKind::SmallTri => vec![[0.0, 0.0], [S2, 0.0], [0.0, S2]],
        PieceKind::Square => vec![[0.0, 0.0], [S2, 0.0], [S2, S2], [0.0, S2]],
        PieceKind::Parallelogram => vec![[0.0, 0.0], [2.0, 0.0], [3.0, 1.0], [1.0, 1.0]],
    };
    let n = raw.len() as f32;
    let cx = raw.iter().map(|p| p[0]).sum::<f32>() / n;
    let cy = raw.iter().map(|p| p[1]).sum::<f32>() / n;
    let mut centered: Vec<[f32; 2]> = raw
        .into_iter()
        .map(|[x, y]| {
            let fx = if flipped { -(x - cx) } else { x - cx };
            [fx, y - cy]
        })
        .collect();
    if flipped {
        centered.reverse();
    }
    centered
}

pub(super) fn world_vertices(kind: PieceKind, pose: PiecePose) -> Vec<[f32; 2]> {
    let angle = (pose.rot % 8) as f32 * std::f32::consts::FRAC_PI_4;
    let (s, c) = angle.sin_cos();
    local_vertices(kind, pose.flipped)
        .into_iter()
        .map(|[lx, ly]| [pose.x + lx * c - ly * s, pose.y + lx * s + ly * c])
        .collect()
}

/// Check if a piece's pose matches a target pose (accounting for symmetry).
fn poses_match(kind: PieceKind, a: PiecePose, b: PiecePose, pos_tol: f32) -> bool {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    if dx * dx + dy * dy > pos_tol * pos_tol {
        return false;
    }
    let ra = a.rot % 8;
    let rb = b.rot % 8;
    match kind {
        PieceKind::Square => (ra % 2) == (rb % 2),
        PieceKind::Parallelogram => a.flipped == b.flipped && (ra % 4) == (rb % 4),
        PieceKind::LargeTri | PieceKind::MedTri | PieceKind::SmallTri => {
            if !a.flipped && !b.flipped {
                ra == rb
            } else {
                // Triangles are mirror-symmetric, so compare polygon vertices directly
                let va = world_vertices(kind, PiecePose { x: 0.0, y: 0.0, ..a });
                let vb = world_vertices(kind, PiecePose { x: 0.0, y: 0.0, ..b });
                va.iter().all(|pa| {
                    vb.iter()
                        .any(|pb| (pa[0] - pb[0]).hypot(pa[1] - pb[1]) < 0.08)
                })
            }
        }
    }
}

fn polygons_overlap(a: &[[f32; 2]], b: &[[f32; 2]], eps: f32) -> bool {
    for poly in [a, b] {
        for i in 0..poly.len() {
            let p1 = poly[i];
            let p2 = poly[(i + 1) % poly.len()];
            let nx = -(p2[1] - p1[1]);
            let ny = p2[0] - p1[0];
            let len = nx.hypot(ny);
            if len < 1e-6 {
                continue;
            }
            let (nx, ny) = (nx / len, ny / len);
            let (mut min_a, mut max_a) = (f32::INFINITY, f32::NEG_INFINITY);
            for p in a {
                let d = p[0] * nx + p[1] * ny;
                min_a = min_a.min(d);
                max_a = max_a.max(d);
            }
            let (mut min_b, mut max_b) = (f32::INFINITY, f32::NEG_INFINITY);
            for p in b {
                let d = p[0] * nx + p[1] * ny;
                min_b = min_b.min(d);
                max_b = max_b.max(d);
            }
            if max_a <= min_b + eps || max_b <= min_a + eps {
                return false;
            }
        }
    }
    true
}

fn pose_from_placed_verts(kind: PieceKind, rot: u8, flipped: bool, corner_x: f32, corner_y: f32) -> PiecePose {
    // local_vertices shifts by -centroid; compute world position of vertex 0 when x=0,y=0
    let v0 = world_vertices(kind, PiecePose { x: 0.0, y: 0.0, rot, flipped })[0];
    PiecePose {
        x: corner_x - v0[0],
        y: corner_y - v0[1],
        rot: rot % 8,
        flipped,
    }
}

fn center_targets(mut targets: [PiecePose; 7]) -> [PiecePose; 7] {
    let (mut min_x, mut max_x) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut min_y, mut max_y) = (f32::INFINITY, f32::NEG_INFINITY);
    for (i, pose) in targets.iter().enumerate() {
        for [vx, vy] in world_vertices(PIECE_KINDS[i], *pose) {
            min_x = min_x.min(vx);
            max_x = max_x.max(vx);
            min_y = min_y.min(vy);
            max_y = max_y.max(vy);
        }
    }
    let cx = (min_x + max_x) * 0.5;
    let cy = (min_y + max_y) * 0.5;
    for pose in &mut targets {
        pose.x -= cx;
        pose.y -= cy;
    }
    targets
}

fn classic_square_level() -> TangramLevel {
    // Classic 4x4 square dissection: [0..4] x [0..4]
    // t0 (LargeTriA): (0,0)-(4,0)-(2,2) -> right-angle at (2,2), rot=5 (225 deg)
    let t0 = pose_from_placed_verts(PieceKind::LargeTri, 5, false, 2.0, 2.0);
    // t1 (LargeTriB): (0,0)-(0,4)-(2,2) -> right-angle at (2,2), rot=3 (135 deg)
    let t1 = pose_from_placed_verts(PieceKind::LargeTri, 3, false, 2.0, 2.0);
    // t2 (MedTri): (2,4)-(4,4)-(4,2) -> right-angle at (4,4), rot=4 (180 deg)
    let t2 = pose_from_placed_verts(PieceKind::MedTri, 4, false, 4.0, 4.0);
    // t3 (SmallTriA): (3,1)-(4,0)-(4,2) -> right-angle at (3,1), rot=7 (315 deg)
    let t3 = pose_from_placed_verts(PieceKind::SmallTri, 7, false, 3.0, 1.0);
    // t4 (SmallTriB): (2,2)-(3,3)-(1,3) -> right-angle at (2,2), rot=1 (45 deg)
    let t4 = pose_from_placed_verts(PieceKind::SmallTri, 1, false, 2.0, 2.0);
    // t5 (Square): (3,1)-(4,2)-(3,3)-(2,2) -> rot=1 (45 deg)
    let t5 = pose_from_placed_verts(PieceKind::Square, 1, false, 3.0, 1.0);
    // t6 (Parallelogram): (0,4)-(2,4)-(3,3)-(1,3), centroid (1.5, 3.5), rot=4, flipped=true
    let t6 = PiecePose {
        x: 1.5,
        y: 3.5,
        rot: 4,
        flipped: true,
    };
    TangramLevel {
        name: "经典正方形",
        tier: DifficultyTier::Starter,
        targets: center_targets([t0, t1, t2, t3, t4, t5, t6]),
    }
}

fn silhouette_signature(targets: &[PiecePose; 7]) -> u64 {
    // Rasterize onto a coarse 24x24 normalized grid to deduplicate congruent shapes
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    let polys: Vec<Vec<[f32; 2]>> = targets
        .iter()
        .enumerate()
        .map(|(i, p)| world_vertices(PIECE_KINDS[i], *p))
        .collect();
    for poly in &polys {
        for &[vx, vy] in poly {
            min_x = min_x.min(vx);
            max_x = max_x.max(vx);
            min_y = min_y.min(vy);
            max_y = max_y.max(vy);
        }
    }
    let span = (max_x - min_x).max(max_y - min_y).max(1.0);
    let mut hash: u64 = 0xcbf29ce484222325;
    for gy in 0..16 {
        for gx in 0..16 {
            let wx = min_x + (gx as f32 + 0.5) / 16.0 * span;
            let wy = min_y + (gy as f32 + 0.5) / 16.0 * span;
            let hit = polys.iter().any(|poly| point_in_poly(wx, wy, poly));
            hash ^= u64::from(hit);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    hash
}

fn point_in_poly(x: f32, y: f32, poly: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let [xi, yi] = poly[i];
        let [xj, yj] = poly[j];
        let intersect = ((yi > y) != (yj > y))
            && (x < (xj - xi) * (y - yi) / ((yj - yi).abs().max(1e-6) * (yj - yi).signum()) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn next_rng(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *seed
}

fn build_all_levels() -> Vec<TangramLevel> {
    const NAMES: [&str; 20] = [
        "经典正方形", "暖暖小房子", "扬帆小船", "冲天火箭", "俏皮小猫",
        "优雅天鹅", "机灵小狐狸", "胖胖茶壶", "风车转转", "奔跑小鹿",
        "振翅飞鸟", "小小蜡烛", "魔法箭矢", "山峰小屋", "海豚跃水",
        "宝剑出鞘", "双翼滑翔机", "森林松鼠", "灯塔守望", "皇冠宝石",
    ];
    let mut levels = Vec::with_capacity(TANGRAM_LEVEL_COUNT);
    let mut seen_sigs = Vec::with_capacity(TANGRAM_LEVEL_COUNT);
    let sq = classic_square_level();
    seen_sigs.push(silhouette_signature(&sq.targets));
    levels.push(sq);

    let mut seed: u64 = 0x2468_ACE1_3579_BDF1;
    let mut attempts = 0usize;
    while levels.len() < TANGRAM_LEVEL_COUNT && attempts < 25_000 {
        attempts += 1;
        if let Some(targets) = generate_connected_assembly(&mut seed) {
            let sig = silhouette_signature(&targets);
            if seen_sigs.contains(&sig) {
                continue;
            }
            seen_sigs.push(sig);
            let idx = levels.len();
            let tier = if idx < 30 {
                DifficultyTier::Starter
            } else if idx < 80 {
                DifficultyTier::Intermediate
            } else {
                DifficultyTier::Master
            };
            let name = if idx < NAMES.len() {
                NAMES[idx]
            } else {
                match tier {
                    DifficultyTier::Starter => "几何乐园",
                    DifficultyTier::Intermediate => "奇趣剪影",
                    DifficultyTier::Master => "大师幻影",
                }
            };
            levels.push(TangramLevel { name, tier, targets });
        }
    }
    levels
}

fn generate_connected_assembly(seed: &mut u64) -> Option<[PiecePose; 7]> {
    let mut placed_poses = [PiecePose { x: 0.0, y: 0.0, rot: 0, flipped: false }; 7];
    let mut placed_polys: Vec<Vec<[f32; 2]>> = Vec::with_capacity(7);
    let mut placed_flags = [false; 7];

    // Place piece 0 at origin with a random 45-deg orientation
    let r0 = (next_rng(seed) >> 32) as u8 % 8;
    placed_poses[0] = PiecePose { x: 0.0, y: 0.0, rot: r0, flipped: false };
    placed_polys.push(world_vertices(PIECE_KINDS[0], placed_poses[0]));
    placed_flags[0] = true;

    let order = [1usize, 2, 5, 3, 4, 6];
    for &pi in &order {
        let kind = PIECE_KINDS[pi];
        let mut candidates = Vec::new();
        let flip_opts: &[bool] = if kind == PieceKind::Parallelogram {
            &[false, true]
        } else {
            &[false]
        };
        // Collect candidate vertex-to-vertex or edge-midpoint snaps against existing placed polygons
        for existing in &placed_polys {
            for ei in 0..existing.len() {
                let a = existing[ei];
                let b = existing[(ei + 1) % existing.len()];
                let edge_mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
                for &anchor in &[a, edge_mid] {
                    for &flipped in flip_opts {
                        let rot_limit = if kind == PieceKind::Square { 2 } else { 8 };
                        for rot in 0..rot_limit {
                            let local = world_vertices(kind, PiecePose { x: 0.0, y: 0.0, rot, flipped });
                            for v in &local {
                                let pose = PiecePose {
                                    x: anchor[0] - v[0],
                                    y: anchor[1] - v[1],
                                    rot,
                                    flipped,
                                };
                                let poly = world_vertices(kind, pose);
                                if poly.iter().any(|p| p[0].abs() > 4.2 || p[1].abs() > 3.2) {
                                    continue;
                                }
                                if placed_polys.iter().any(|ex| polygons_overlap(&poly, ex, 0.04)) {
                                    continue;
                                }
                                // Ensure shared contact length / close edge
                                if shares_edge(&poly, &placed_polys) {
                                    candidates.push((pose, poly));
                                }
                            }
                        }
                    }
                }
            }
        }
        if candidates.is_empty() {
            return None;
        }
        let pick = (next_rng(seed) >> 32) as usize % candidates.len();
        let (chosen_pose, chosen_poly) = candidates.swap_remove(pick);
        placed_poses[pi] = chosen_pose;
        placed_polys.push(chosen_poly);
        placed_flags[pi] = true;
    }
    if placed_flags.iter().all(|&f| f) {
        Some(center_targets(placed_poses))
    } else {
        None
    }
}

fn shares_edge(poly: &[[f32; 2]], others: &[Vec<[f32; 2]>]) -> bool {
    for i in 0..poly.len() {
        let a1 = poly[i];
        let a2 = poly[(i + 1) % poly.len()];
        let mid_a = [(a1[0] + a2[0]) * 0.5, (a1[1] + a2[1]) * 0.5];
        for other in others {
            for j in 0..other.len() {
                let b1 = other[j];
                let b2 = other[(j + 1) % other.len()];
                if dist_point_to_seg(mid_a, b1, b2) < 0.05 {
                    return true;
                }
            }
        }
    }
    false
}

fn dist_point_to_seg(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let abx = b[0] - a[0];
    let aby = b[1] - a[1];
    let len2 = abx * abx + aby * aby;
    if len2 < 1e-6 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * abx + (p[1] - a[1]) * aby) / len2).clamp(0.0, 1.0);
    let px = a[0] + t * abx;
    let py = a[1] + t * aby;
    (p[0] - px).hypot(p[1] - py)
}

#[derive(Clone, Debug)]
pub(super) struct TangramGame {
    pub(super) levels: Vec<TangramLevel>,
    pub(super) level_idx: usize,
    pub(super) pieces: [PieceState; 7],
    pub(super) selected: Option<usize>,
    pub(super) assist_lines: bool,
    pub(super) hint_slot: Option<usize>,
    pub(super) solved_levels: Vec<bool>,
    pub(super) elapsed_secs: f32,
    pub(super) won: bool,
    pub(super) feedback: String,
    pub(super) render_dirty: bool,
    pub(super) tray_dirty: bool,
}

#[derive(Serialize, Deserialize)]
struct TangramSave {
    level_idx: usize,
    solved_levels: Vec<bool>,
}

impl TangramGame {
    fn save_path() -> PathBuf {
        save_directory().join("tangram-v1.json")
    }

    fn persist(&self) {
        if cfg!(test) {
            return;
        }
        let save = TangramSave {
            level_idx: self.level_idx,
            solved_levels: self.solved_levels.clone(),
        };
        if let Ok(bytes) = serde_json::to_vec(&save) {
            let _ = fs::create_dir_all(save_directory());
            let _ = fs::write(Self::save_path(), bytes);
        }
    }

    pub(super) fn new() -> Self {
        let levels = build_all_levels();
        let n = levels.len();
        let loaded = if cfg!(test) {
            None
        } else {
            fs::read(Self::save_path())
                .ok()
                .and_then(|b| serde_json::from_slice::<TangramSave>(&b).ok())
                .filter(|s| s.solved_levels.len() == n && s.level_idx < n)
        };
        let (start_idx, solved_levels) = match loaded {
            Some(s) => (s.level_idx, s.solved_levels),
            None => (0, vec![false; n]),
        };
        let mut g = Self {
            levels,
            level_idx: start_idx,
            pieces: [PieceState {
                on_board: false,
                pose: PiecePose { x: 0.0, y: 0.0, rot: 0, flipped: false },
                snapped_slot: None,
            }; 7],
            selected: Some(0),
            assist_lines: true,
            hint_slot: None,
            solved_levels,
            elapsed_secs: 0.0,
            won: false,
            feedback: "点击右侧木块放到左盘，或直接拖动对齐".to_owned(),
            render_dirty: true,
            tray_dirty: true,
        };
        g.load_level(start_idx);
        g
    }

    pub(super) fn level(&self) -> &TangramLevel {
        &self.levels[self.level_idx]
    }

    pub(super) fn load_level(&mut self, idx: usize) {
        self.level_idx = idx % self.levels.len();
        for p in &mut self.pieces {
            p.on_board = false;
            p.pose = PiecePose { x: 0.0, y: 0.0, rot: 0, flipped: false };
            p.snapped_slot = None;
        }
        self.selected = Some(0);
        self.assist_lines = self.levels[self.level_idx].tier == DifficultyTier::Starter;
        self.hint_slot = None;
        self.elapsed_secs = 0.0;
        self.won = false;
        self.feedback = format!(
            "第 {} 关「{}」· {}",
            self.level_idx + 1,
            self.levels[self.level_idx].name,
            self.levels[self.level_idx].tier.label()
        );
        self.render_dirty = true;
        self.tray_dirty = true;
    }

    pub(super) fn reset_level(&mut self) {
        self.load_level(self.level_idx);
    }

    pub(super) fn next_level(&mut self) {
        self.load_level((self.level_idx + 1) % self.levels.len());
    }

    pub(super) fn jump_tier(&mut self) {
        let next = match self.level().tier {
            DifficultyTier::Starter => 30.min(self.levels.len() - 1),
            DifficultyTier::Intermediate => 80.min(self.levels.len() - 1),
            DifficultyTier::Master => 0,
        };
        self.load_level(next);
    }

    pub(super) fn toggle_assist(&mut self) {
        self.assist_lines = !self.assist_lines;
        self.render_dirty = true;
    }

    pub(super) fn select_or_spawn_piece(&mut self, idx: usize) {
        if idx >= 7 || self.won {
            return;
        }
        if self.pieces[idx].on_board && self.selected == Some(idx) {
            self.pieces[idx].on_board = false;
            self.pieces[idx].snapped_slot = None;
            self.render_dirty = true;
            self.tray_dirty = true;
            return;
        }
        self.selected = Some(idx);
        if !self.pieces[idx].on_board {
            self.pieces[idx].on_board = true;
            let ox = ((idx as f32) - 3.0) * 0.45;
            let oy = if idx % 2 == 0 { 0.25 } else { -0.25 };
            self.pieces[idx].pose = PiecePose {
                x: ox,
                y: oy,
                rot: self.pieces[idx].pose.rot,
                flipped: self.pieces[idx].pose.flipped,
            };
            self.pieces[idx].snapped_slot = None;
            self.try_snap(idx);
        }
        self.render_dirty = true;
        self.tray_dirty = true;
    }

    pub(super) fn move_piece(&mut self, idx: usize, wx: f32, wy: f32) {
        if idx >= 7 || self.won {
            return;
        }
        self.selected = Some(idx);
        self.pieces[idx].on_board = true;
        self.pieces[idx].pose.x = wx.clamp(-4.8, 4.8);
        self.pieces[idx].pose.y = wy.clamp(-3.2, 3.2);
        self.pieces[idx].snapped_slot = None;
        self.render_dirty = true;
    }

    pub(super) fn release_piece(&mut self, idx: usize) {
        if idx >= 7 || self.won {
            return;
        }
        self.try_snap(idx);
        self.render_dirty = true;
    }

    pub(super) fn rotate_selected(&mut self, delta: i8) {
        let Some(idx) = self.selected else {
            return;
        };
        if self.won {
            return;
        }
        if !self.pieces[idx].on_board {
            self.select_or_spawn_piece(idx);
        }
        let r = self.pieces[idx].pose.rot as i8;
        self.pieces[idx].pose.rot = ((r + delta).rem_euclid(8)) as u8;
        self.pieces[idx].snapped_slot = None;
        self.try_snap(idx);
        self.render_dirty = true;
    }

    pub(super) fn flip_selected(&mut self) {
        let Some(idx) = self.selected else {
            return;
        };
        if self.won {
            return;
        }
        if !self.pieces[idx].on_board {
            self.select_or_spawn_piece(idx);
        }
        self.pieces[idx].pose.flipped = !self.pieces[idx].pose.flipped;
        self.pieces[idx].snapped_slot = None;
        self.try_snap(idx);
        self.render_dirty = true;
    }

    pub(super) fn hint_one(&mut self) {
        if self.won {
            return;
        }
        let used_slots: Vec<usize> = self.pieces.iter().filter_map(|p| p.snapped_slot).collect();
        if let Some(slot) = (0..7).find(|s| !used_slots.contains(s)) {
            self.hint_slot = Some(slot);
            self.feedback = "已用高亮虚线标出一块参考位置".to_owned();
            self.render_dirty = true;
        }
    }

    fn try_snap(&mut self, idx: usize) {
        let kind = PIECE_KINDS[idx];
        let pose = self.pieces[idx].pose;
        let used_slots: Vec<usize> = self
            .pieces
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != idx)
            .filter_map(|(_, p)| p.snapped_slot)
            .collect();
        let targets = &self.levels[self.level_idx].targets;
        let mut best: Option<(usize, f32)> = None;
        for (slot, &target) in targets.iter().enumerate() {
            if PIECE_KINDS[slot] != kind || used_slots.contains(&slot) {
                continue;
            }
            if poses_match(kind, pose, target, 0.52) {
                let d = (pose.x - target.x).hypot(pose.y - target.y);
                if best.is_none_or(|(_, bd)| d < bd) {
                    best = Some((slot, d));
                }
            }
        }
        if let Some((slot, _)) = best {
            self.pieces[idx].pose = targets[slot];
            self.pieces[idx].snapped_slot = Some(slot);
            if self.hint_slot == Some(slot) {
                self.hint_slot = None;
            }
            self.check_win();
        }
    }

    fn check_win(&mut self) {
        if self.pieces.iter().all(|p| p.on_board && p.snapped_slot.is_some()) {
            self.won = true;
            if let Some(flag) = self.solved_levels.get_mut(self.level_idx) {
                *flag = true;
            }
            self.feedback = format!(
                "太棒了！第 {} 关「{}」拼图成功！",
                self.level_idx + 1,
                self.levels[self.level_idx].name
            );
            self.persist();
        }
    }

    pub(super) fn snapped_count(&self) -> usize {
        self.pieces.iter().filter(|p| p.snapped_slot.is_some()).count()
    }

    pub(super) fn solved_total(&self) -> usize {
        self.solved_levels.iter().filter(|&&s| s).count()
    }

    pub(super) fn clock_label(&self) -> String {
        let secs = self.elapsed_secs.floor() as u32;
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }

    pub(super) fn tick(&mut self, dt: f32) -> bool {
        if self.won {
            return false;
        }
        let prev = self.elapsed_secs.floor() as u32;
        self.elapsed_secs += dt;
        (self.elapsed_secs.floor() as u32) != prev
    }

    pub(super) fn pick_board_piece(&self, wx: f32, wy: f32) -> Option<usize> {
        // Check selected piece first, then others in reverse draw order
        if let Some(sel) = self.selected {
            if self.pieces[sel].on_board {
                let poly = world_vertices(PIECE_KINDS[sel], self.pieces[sel].pose);
                if point_in_poly(wx, wy, &poly) {
                    return Some(sel);
                }
            }
        }
        for i in (0..7).rev() {
            if !self.pieces[i].on_board {
                continue;
            }
            let poly = world_vertices(PIECE_KINDS[i], self.pieces[i].pose);
            if point_in_poly(wx, wy, &poly) {
                return Some(i);
            }
        }
        // Touch-friendly proximity fallback so small triangles are easy to grab on phones
        let mut best: Option<(usize, f32)> = None;
        for i in 0..7 {
            if !self.pieces[i].on_board {
                continue;
            }
            let poly = world_vertices(PIECE_KINDS[i], self.pieces[i].pose);
            let mut min_d = (wx - self.pieces[i].pose.x).hypot(wy - self.pieces[i].pose.y);
            for e in 0..poly.len() {
                let d = dist_point_to_seg([wx, wy], poly[e], poly[(e + 1) % poly.len()]);
                min_d = min_d.min(d);
            }
            if min_d <= 0.48 && best.is_none_or(|(_, bd)| min_d < bd) {
                best = Some((i, min_d));
            }
        }
        best.map(|(i, _)| i)
    }
}

// ============================================================================
// CPU POLYGON RASTERIZER FOR CRISP BOARD & TRAY IMAGES
// ============================================================================
pub(super) const BOARD_IMG_W: u32 = 720;
pub(super) const BOARD_IMG_H: u32 = 440;
pub(super) const BOARD_SCALE: f32 = 56.0;

pub(super) fn board_uv_to_world(u: f32, v: f32) -> (f32, f32) {
    let px = u * BOARD_IMG_W as f32;
    let py = v * BOARD_IMG_H as f32;
    let wx = (px - BOARD_IMG_W as f32 * 0.5) / BOARD_SCALE;
    let wy = (BOARD_IMG_H as f32 * 0.5 - py) / BOARD_SCALE;
    (wx, wy)
}

fn world_to_board_px(wx: f32, wy: f32) -> [f32; 2] {
    [
        BOARD_IMG_W as f32 * 0.5 + wx * BOARD_SCALE,
        BOARD_IMG_H as f32 * 0.5 - wy * BOARD_SCALE,
    ]
}

fn blend_px(buf: &mut [u8], w: u32, h: u32, x: i32, y: i32, col: [u8; 4]) {
    if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
        return;
    }
    let idx = ((y as u32 * w + x as u32) * 4) as usize;
    let a = col[3] as f32 / 255.0;
    let inv = 1.0 - a;
    buf[idx] = (col[0] as f32 * a + buf[idx] as f32 * inv) as u8;
    buf[idx + 1] = (col[1] as f32 * a + buf[idx + 1] as f32 * inv) as u8;
    buf[idx + 2] = (col[2] as f32 * a + buf[idx + 2] as f32 * inv) as u8;
    buf[idx + 3] = 255;
}

fn fill_poly_aa(buf: &mut [u8], w: u32, h: u32, poly: &[[f32; 2]], col: [u8; 4]) {
    let (mut min_x, mut max_x) = (w as f32, 0.0_f32);
    let (mut min_y, mut max_y) = (h as f32, 0.0_f32);
    for &[px, py] in poly {
        min_x = min_x.min(px);
        max_x = max_x.max(px);
        min_y = min_y.min(py);
        max_y = max_y.max(py);
    }
    let x0 = (min_x.floor() as i32 - 1).max(0);
    let x1 = (max_x.ceil() as i32 + 1).min(w as i32 - 1);
    let y0 = (min_y.floor() as i32 - 1).max(0);
    let y1 = (max_y.ceil() as i32 + 1).min(h as i32 - 1);

    for py in y0..=y1 {
        for px in x0..=x1 {
            let mut hits = 0u8;
            for (sx, sy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                if point_in_poly(px as f32 + sx, py as f32 + sy, poly) {
                    hits += 1;
                }
            }
            if hits > 0 {
                let mut c = col;
                c[3] = ((col[3] as f32) * (hits as f32 / 4.0)) as u8;
                blend_px(buf, w, h, px, py, c);
            }
        }
    }
}

fn draw_line(buf: &mut [u8], w: u32, h: u32, a: [f32; 2], b: [f32; 2], col: [u8; 4], radius: f32, dashed: bool) {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len < 0.5 {
        return;
    }
    let steps = (len * 1.5).ceil() as i32;
    for s in 0..=steps {
        let t = s as f32 / steps as f32;
        if dashed && ((t * len) as i32 / 9) % 2 == 1 {
            continue;
        }
        let cx = a[0] + dx * t;
        let cy = a[1] + dy * t;
        let r_i = radius.ceil() as i32;
        for oy in -r_i..=r_i {
            for ox in -r_i..=r_i {
                let d = ((ox as f32).hypot(oy as f32)) - radius;
                if d <= 0.6 {
                    let cov = (0.6 - d).clamp(0.0, 1.0);
                    let mut c = col;
                    c[3] = (col[3] as f32 * cov) as u8;
                    blend_px(buf, w, h, cx.round() as i32 + ox, cy.round() as i32 + oy, c);
                }
            }
        }
    }
}

fn stroke_poly(buf: &mut [u8], w: u32, h: u32, poly: &[[f32; 2]], col: [u8; 4], radius: f32, dashed: bool) {
    for i in 0..poly.len() {
        draw_line(buf, w, h, poly[i], poly[(i + 1) % poly.len()], col, radius, dashed);
    }
}

pub(super) fn render_board_image(g: &TangramGame) -> Image {
    let w = BOARD_IMG_W;
    let h = BOARD_IMG_H;
    let mut buf = vec![0u8; (w * h * 4) as usize];
    for chunk in buf.chunks_exact_mut(4) {
        chunk.copy_from_slice(&[251, 244, 231, 255]);
    }
    // Subtle grid dots
    for gy in (24..h as i32).step_by(36) {
        for gx in (24..w as i32).step_by(36) {
            blend_px(&mut buf, w, h, gx, gy, [223, 206, 180, 255]);
            blend_px(&mut buf, w, h, gx + 1, gy, [223, 206, 180, 160]);
            blend_px(&mut buf, w, h, gx, gy + 1, [223, 206, 180, 160]);
        }
    }
    // Target silhouette
    let targets = &g.level().targets;
    for (i, pose) in targets.iter().enumerate() {
        let px_poly: Vec<[f32; 2]> = world_vertices(PIECE_KINDS[i], *pose)
            .into_iter()
            .map(|[wx, wy]| world_to_board_px(wx, wy))
            .collect();
        fill_poly_aa(&mut buf, w, h, &px_poly, [125, 94, 66, 60]);
        if g.assist_lines {
            stroke_poly(&mut buf, w, h, &px_poly, [154, 120, 86, 185], 1.2, true);
        }
    }
    if let Some(hint_slot) = g.hint_slot {
        let px_poly: Vec<[f32; 2]> = world_vertices(PIECE_KINDS[hint_slot], targets[hint_slot])
            .into_iter()
            .map(|[wx, wy]| world_to_board_px(wx, wy))
            .collect();
        fill_poly_aa(&mut buf, w, h, &px_poly, [234, 139, 59, 65]);
        stroke_poly(&mut buf, w, h, &px_poly, [215, 108, 28, 255], 2.0, true);
    }
    // Placed pieces (non-selected first, selected on top)
    let mut order: Vec<usize> = (0..7).filter(|&i| g.pieces[i].on_board).collect();
    if let Some(sel) = g.selected {
        order.sort_by_key(|&i| i == sel);
    }
    for i in order {
        let px_poly: Vec<[f32; 2]> = world_vertices(PIECE_KINDS[i], g.pieces[i].pose)
            .into_iter()
            .map(|[wx, wy]| world_to_board_px(wx, wy))
            .collect();
        let (fill, border) = piece_colors(i);
        fill_poly_aa(&mut buf, w, h, &px_poly, fill);
        if g.selected == Some(i) {
            stroke_poly(&mut buf, w, h, &px_poly, [255, 255, 255, 255], 2.4, false);
            stroke_poly(&mut buf, w, h, &px_poly, border, 1.1, false);
            let c = world_to_board_px(g.pieces[i].pose.x, g.pieces[i].pose.y);
            draw_line(&mut buf, w, h, c, [c[0] + 0.5, c[1]], [255, 255, 255, 255], 4.0, false);
        } else {
            stroke_poly(&mut buf, w, h, &px_poly, border, 1.5, false);
        }
    }

    Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        buf,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

pub(super) fn render_piece_icon_image(idx: usize, dim: u32, on_board: bool, selected: bool) -> Image {
    let mut buf = vec![0u8; (dim * dim * 4) as usize];
    let bg = if selected {
        [255, 244, 224, 255]
    } else if on_board {
        [235, 221, 198, 255]
    } else {
        [247, 237, 220, 255]
    };
    for chunk in buf.chunks_exact_mut(4) {
        chunk.copy_from_slice(&bg);
    }
    let scale = dim as f32 / 4.4;
    let cx = dim as f32 * 0.5;
    let cy = dim as f32 * 0.5;
    let px_poly: Vec<[f32; 2]> = local_vertices(PIECE_KINDS[idx], false)
        .into_iter()
        .map(|[lx, ly]| [cx + lx * scale, cy - ly * scale])
        .collect();
    if on_board {
        fill_poly_aa(&mut buf, dim, dim, &px_poly, [215, 196, 168, 255]);
        stroke_poly(&mut buf, dim, dim, &px_poly, [175, 152, 120, 255], 1.3, true);
    } else {
        let (fill, border) = piece_colors(idx);
        fill_poly_aa(&mut buf, dim, dim, &px_poly, fill);
        stroke_poly(&mut buf, dim, dim, &px_poly, border, 1.8, false);
    }
    Image::new(
        Extent3d {
            width: dim,
            height: dim,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        buf,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_120_distinct_solvable_levels() {
        let g = TangramGame::new();
        assert_eq!(g.levels.len(), TANGRAM_LEVEL_COUNT);
        for (idx, level) in g.levels.iter().enumerate() {
            let polys: Vec<Vec<[f32; 2]>> = level
                .targets
                .iter()
                .enumerate()
                .map(|(i, p)| world_vertices(PIECE_KINDS[i], *p))
                .collect();
            for i in 0..7 {
                for j in (i + 1)..7 {
                    assert!(
                        !polygons_overlap(&polys[i], &polys[j], 0.05),
                        "level {idx} pieces {i} and {j} overlap"
                    );
                }
            }
        }
    }

    #[test]
    fn classic_square_solves_and_swaps_identical_triangles() {
        let mut g = TangramGame::new();
        g.load_level(0);
        let targets = g.levels[0].targets;
        // Swap LargeTri 0 and 1, and SmallTri 3 and 4, and rotate Square by 90 deg!
        let perm = [1, 0, 2, 4, 3, 5, 6];
        for (piece_idx, &slot_idx) in perm.iter().enumerate() {
            let mut pose = targets[slot_idx];
            if PIECE_KINDS[piece_idx] == PieceKind::Square {
                pose.rot = (pose.rot + 2) % 8;
            }
            g.move_piece(piece_idx, pose.x + 0.1, pose.y - 0.1);
            g.pieces[piece_idx].pose.rot = pose.rot;
            g.pieces[piece_idx].pose.flipped = pose.flipped;
            g.release_piece(piece_idx);
        }
        assert!(g.won);
        assert_eq!(g.solved_total(), 1);
    }

    #[test]
    fn all_120_levels_fit_board_and_solve_via_player_controls() {
        let mut g = TangramGame::new();
        for idx in 0..g.levels.len() {
            g.load_level(idx);
            let targets = g.levels[idx].targets;
            for (i, target) in targets.iter().enumerate() {
                for [wx, wy] in world_vertices(PIECE_KINDS[i], *target) {
                    let [px, py] = world_to_board_px(wx, wy);
                    assert!(
                        px >= 12.0 && px <= BOARD_IMG_W as f32 - 12.0 && py >= 12.0 && py <= BOARD_IMG_H as f32 - 12.0,
                        "level {idx} piece {i} out of board bounds: ({px:.1}, {py:.1})"
                    );
                }
            }
            // Solve using only player actions: spawn, flip, rotate, move, release
            for (i, target) in targets.iter().enumerate() {
                g.select_or_spawn_piece(i);
                if g.pieces[i].pose.flipped != target.flipped {
                    g.flip_selected();
                }
                for _ in 0..8 {
                    if poses_match(PIECE_KINDS[i], PiecePose { x: 0.0, y: 0.0, ..g.pieces[i].pose }, PiecePose { x: 0.0, y: 0.0, ..*target }, 1.0) {
                        break;
                    }
                    g.rotate_selected(1);
                }
                g.move_piece(i, target.x + 0.15, target.y - 0.12);
                g.release_piece(i);
                assert!(
                    g.pieces[i].snapped_slot.is_some(),
                    "level {idx} piece {i} failed to snap"
                );
                // Verify board hit-testing can pick the placed piece at its centroid
                assert!(
                    g.pick_board_piece(target.x, target.y).is_some(),
                    "level {idx} piece {i} not pickable on board"
                );
            }
            assert!(g.won, "level {idx} did not win after placing all 7 pieces");
        }
        assert_eq!(g.solved_total(), TANGRAM_LEVEL_COUNT);
    }
}
