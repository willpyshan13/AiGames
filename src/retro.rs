use super::*;
use std::{collections::VecDeque, time::Duration};

const SNAKE_W: i8 = 18;
const SNAKE_H: i8 = 24;

pub(super) struct SnakeGame {
    pub(super) body: Vec<(i8, i8)>,
    previous_body: Vec<(i8, i8)>,
    pub(super) direction: (i8, i8),
    pending: (i8, i8),
    pub(super) fruit: (i8, i8),
    obstacles: Vec<(i8, i8)>,
    clock: f32,
    render_clock: f32,
    pub(super) move_progress: f32,
    pub(super) anim_time: f32,
    pub(super) eating_flash: f32,
    pub(super) score: u32,
    pub(super) best: u32,
    fruits_eaten: u32,
    pub(super) golden_fruit: bool,
    pub(super) running: bool,
    pub(super) started: bool,
    pub(super) over: bool,
}
impl SnakeGame {
    pub(super) fn new() -> Self {
        let mut game = Self {
            body: vec![],
            previous_body: vec![],
            direction: (1, 0),
            pending: (1, 0),
            fruit: (8, 6),
            obstacles: Vec::new(),
            clock: 0.,
            render_clock: 0.,
            move_progress: 0.,
            anim_time: 0.,
            eating_flash: 0.,
            score: 0,
            best: 0,
            fruits_eaten: 0,
            golden_fruit: false,
            running: false,
            started: false,
            over: false,
        };
        game.reset();
        game
    }
    pub(super) fn reset(&mut self) {
        let center = (SNAKE_W / 2 - 1, SNAKE_H / 2);
        self.body = vec![center, (center.0 - 1, center.1), (center.0 - 2, center.1)];
        self.previous_body = self.body.clone();
        self.direction = (1, 0);
        self.pending = (1, 0);
        self.fruit = (SNAKE_W / 2 + 2, SNAKE_H / 2);
        self.obstacles.clear();
        self.clock = 0.;
        self.render_clock = 0.;
        self.move_progress = 0.;
        self.anim_time = 0.;
        self.eating_flash = 0.;
        self.score = 0;
        self.fruits_eaten = 0;
        self.golden_fruit = false;
        self.running = false;
        self.started = false;
        self.over = false;
    }
    pub(super) fn turn(&mut self, dx: i8, dy: i8) -> bool {
        if self.over || (dx, dy) == (-self.direction.0, -self.direction.1) {
            return false;
        }
        self.pending = (dx, dy);
        self.running = true;
        self.started = true;
        true
    }
    pub(super) fn toggle(&mut self) {
        if self.over {
            self.reset();
        }
        self.running = !self.running;
        self.started = true;
    }
    fn next_fruit(&mut self) {
        let cells = SNAKE_W as usize * SNAKE_H as usize;
        let start = (self.fruits_eaten as usize * 37) % cells;
        for step in 0..cells {
            let index = (start + step * 37) % cells;
            let point = (
                (index % SNAKE_W as usize) as i8,
                (index / SNAKE_W as usize) as i8,
            );
            if !self.body.contains(&point) && !self.obstacles.contains(&point) {
                self.fruit = point;
                self.golden_fruit = (self.fruits_eaten + 1).is_multiple_of(4);
                return;
            }
        }
    }
    pub(super) fn advance(&mut self, dt: f32) -> bool {
        self.anim_time += dt;
        self.eating_flash = (self.eating_flash - dt).max(0.);
        if !self.running || self.over {
            return false;
        }
        self.clock += dt;
        let step_time = (0.28 - (self.fruits_eaten / 4) as f32 * 0.025).max(0.15);
        while self.clock >= step_time && !self.over {
            self.clock -= step_time;
            self.previous_body.clone_from(&self.body);
            self.direction = self.pending;
            let head = self.body[0];
            let next = (
                (head.0 + self.direction.0).rem_euclid(SNAKE_W),
                (head.1 + self.direction.1).rem_euclid(SNAKE_H),
            );
            let eating = next == self.fruit;
            let collision_len = if eating {
                self.body.len()
            } else {
                self.body.len().saturating_sub(1)
            };
            if self.body[..collision_len].contains(&next) || self.obstacles.contains(&next) {
                self.over = true;
                self.running = false;
                self.move_progress = 1.;
                return true;
            }
            self.body.insert(0, next);
            if eating {
                self.fruits_eaten += 1;
                self.score += if self.golden_fruit { 3 } else { 1 };
                self.best = self.best.max(self.score);
                self.eating_flash = 0.30;
                if self.fruits_eaten % 5 == 0 {
                    self.advance_course();
                }
                self.next_fruit();
            } else {
                self.body.pop();
            }
            self.move_progress = 0.;
        }
        self.move_progress = (self.clock / step_time).clamp(0., 1.);
        self.render_clock += dt;
        if self.render_clock >= 1. / 30. {
            self.render_clock %= 1. / 30.;
            true
        } else {
            false
        }
    }
    fn advance_course(&mut self) {
        let stage = (self.fruits_eaten / 5).min(3);
        let mut obstacles = Vec::new();
        if stage >= 1 {
            for y in 4..20 {
                if !(9..=12).contains(&y) {
                    obstacles.extend([(3, y), (14, y)]);
                }
            }
        }
        if stage >= 2 {
            for x in 6..12 {
                if x != 8 && x != 9 {
                    obstacles.extend([(x, 5), (x, 18)]);
                }
            }
        }
        if stage >= 3 {
            for y in 7..17 {
                if y != 11 && y != 12 {
                    obstacles.extend([(8, y), (9, y)]);
                }
            }
        }
        self.obstacles = obstacles
            .into_iter()
            .filter(|point| !self.body.contains(point) && *point != self.fruit)
            .collect();
    }
    fn interpolated_body(&self) -> Vec<Vec2> {
        self.body
            .iter()
            .enumerate()
            .map(|(index, &(x, y))| {
                let mut from = self.previous_body.get(index).copied().unwrap_or((x, y));
                if (from.0 - x).abs() > 1 || (from.1 - y).abs() > 1 {
                    from = (x, y);
                }
                Vec2::new(from.0 as f32, from.1 as f32)
                    .lerp(Vec2::new(x as f32, y as f32), self.move_progress)
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MineDifficulty {
    Easy,
    Normal,
    Hard,
}
impl MineDifficulty {
    pub(super) fn dimensions(self) -> (usize, usize, usize) {
        match self {
            Self::Easy => (9, 9, 10),
            Self::Normal => (16, 16, 40),
            Self::Hard => (30, 16, 99),
        }
    }
    fn time_limit(self) -> Option<f32> {
        (self == Self::Hard).then_some(600.)
    }
}
pub(super) struct MinesweeperGame {
    pub(super) mines: Vec<bool>,
    pub(super) revealed: Vec<bool>,
    pub(super) flagged: Vec<bool>,
    pub(super) flag_mode: bool,
    pub(super) lost: bool,
    pub(super) won: bool,
    pub(super) timed_out: bool,
    pub(super) difficulty: MineDifficulty,
    pub(super) elapsed: f32,
    round: u32,
    pub(super) width: usize,
    pub(super) height: usize,
}
impl MinesweeperGame {
    pub(super) fn new() -> Self {
        let mut game = Self {
            mines: Vec::new(),
            revealed: Vec::new(),
            flagged: Vec::new(),
            flag_mode: false,
            lost: false,
            won: false,
            timed_out: false,
            difficulty: MineDifficulty::Easy,
            elapsed: 0.,
            round: 0,
            width: 9,
            height: 9,
        };
        game.reset();
        game
    }
    pub(super) fn reset(&mut self) {
        let (width, height, _) = self.difficulty.dimensions();
        self.width = width;
        self.height = height;
        let cells = self.width * self.height;
        self.mines = vec![false; cells];
        self.round = self.round.wrapping_add(1);
        let time_mix = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u32)
            .unwrap_or(0);
        let mut seed = 0x6d2b_79f5u32
            .wrapping_add(self.difficulty.dimensions().2 as u32)
            .wrapping_add(self.round.wrapping_mul(0x9e37_79b9))
            ^ time_mix;
        let mut placed = 0;
        while placed < self.difficulty.dimensions().2 {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            let index = seed as usize % cells;
            if !self.mines[index] {
                self.mines[index] = true;
                placed += 1;
            }
        }
        self.revealed = vec![false; cells];
        self.flagged = vec![false; cells];
        self.flag_mode = false;
        self.lost = false;
        self.won = false;
        self.timed_out = false;
        self.elapsed = 0.;
    }
    pub(super) fn set_difficulty(&mut self, difficulty: MineDifficulty) {
        if self.difficulty != difficulty {
            self.difficulty = difficulty;
            self.reset();
        }
    }
    pub(super) fn tick(&mut self, dt: f32) {
        if self.revealed.iter().any(|&open| open) && !self.lost && !self.won {
            self.elapsed = (self.elapsed + dt.max(0.))
                .min(self.difficulty.time_limit().unwrap_or(f32::INFINITY));
            if self
                .difficulty
                .time_limit()
                .is_some_and(|limit| self.elapsed >= limit)
            {
                self.lost = true;
                self.timed_out = true;
            }
        }
    }
    pub(super) fn around(&self, index: usize) -> u8 {
        let x = (index % self.width) as isize;
        let y = (index / self.width) as isize;
        (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
            .filter(|(dx, dy)| !(*dx == 0 && *dy == 0))
            .filter_map(|(dx, dy)| {
                let nx = x + dx as isize;
                let ny = y + dy as isize;
                if nx >= 0 && ny >= 0 && nx < self.width as isize && ny < self.height as isize {
                    Some(ny as usize * self.width + nx as usize)
                } else {
                    None
                }
            })
            .filter(|&cell| self.mines[cell])
            .count() as u8
    }
    pub(super) fn toggle_flag(&mut self, index: usize) {
        if index < self.mines.len() && !self.revealed[index] && !self.lost && !self.won {
            self.flagged[index] = !self.flagged[index];
        }
    }
    fn neighbors(&self, index: usize) -> Vec<usize> {
        let x = (index % self.width) as isize;
        let y = (index / self.width) as isize;
        let mut list = Vec::with_capacity(8);
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = x + dx;
                let ny = y + dy;
                if nx >= 0 && ny >= 0 && nx < self.width as isize && ny < self.height as isize {
                    list.push(ny as usize * self.width + nx as usize);
                }
            }
        }
        list
    }
    pub(super) fn reveal(&mut self, index: usize) {
        if index >= self.mines.len() || self.lost || self.won {
            return;
        }
        if self.flag_mode && !self.revealed[index] {
            self.toggle_flag(index);
            return;
        }
        if self.flagged[index] {
            return;
        }
        // Chording: clicking an already-revealed number when adjacent flags match its count opens remaining neighbors.
        if self.revealed[index] {
            let need = self.around(index);
            if need == 0 {
                return;
            }
            let nbrs = self.neighbors(index);
            let flags = nbrs.iter().filter(|&&n| self.flagged[n]).count() as u8;
            if flags != need {
                return;
            }
            let mut queue = VecDeque::new();
            for n in nbrs {
                if !self.revealed[n] && !self.flagged[n] {
                    if self.mines[n] {
                        self.lost = true;
                        self.revealed[n] = true;
                        return;
                    }
                    queue.push_back(n);
                }
            }
            self.flood_open(queue);
            return;
        }
        // First move opens a guaranteed 3x3 safe zone.
        if !self.revealed.iter().any(|&revealed| revealed) {
            let mut safe_zone = self.neighbors(index);
            safe_zone.push(index);
            let mut to_move = Vec::new();
            for &cell in &safe_zone {
                if self.mines[cell] {
                    self.mines[cell] = false;
                    to_move.push(cell);
                }
            }
            for _ in to_move {
                if let Some(next) = (0..self.mines.len())
                    .find(|cell| !self.mines[*cell] && !safe_zone.contains(cell))
                {
                    self.mines[next] = true;
                }
            }
        }
        if self.mines[index] {
            self.lost = true;
            self.revealed[index] = true;
            return;
        }
        self.flood_open(VecDeque::from([index]));
    }
    fn flood_open(&mut self, mut queue: VecDeque<usize>) {
        while let Some(cell) = queue.pop_front() {
            if self.revealed[cell] || self.flagged[cell] || self.mines[cell] {
                continue;
            }
            self.revealed[cell] = true;
            if self.around(cell) == 0 {
                for n in self.neighbors(cell) {
                    if !self.revealed[n] && !self.flagged[n] {
                        queue.push_back(n);
                    }
                }
            }
        }
        self.won = (0..self.mines.len()).all(|cell| self.mines[cell] || self.revealed[cell]);
    }
}

pub(super) struct Classic2048Game {
    pub(super) cells: [u16; 16],
    pub(super) score: u32,
    pub(super) best: u32,
    seed: u32,
    previous: Option<ClassicTurn>,
    undo_used: bool,
    pub(super) over: bool,
    pub(super) won: bool,
    pub(super) moves: u32,
}
#[derive(Clone, Debug)]
struct ClassicTurn {
    cells: [u16; 16],
    score: u32,
    seed: u32,
    won: bool,
}
impl Classic2048Game {
    pub(super) fn new() -> Self {
        #[cfg(not(test))]
        let best = fs::read_to_string(save_directory().join("classic-2048-best.txt"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(0);
        #[cfg(test)]
        let best = 0;
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| (d.as_nanos() as u32) | 1)
            .unwrap_or(1);
        let mut game = Self {
            cells: [0; 16],
            score: 0,
            best,
            seed,
            previous: None,
            undo_used: false,
            over: false,
            won: false,
            moves: 0,
        };
        game.reset();
        game
    }
    pub(super) fn can_undo(&self) -> bool {
        self.previous.is_some()
    }
    pub(super) fn undo_remaining(&self) -> u8 {
        if self.undo_used { 0 } else { 1 }
    }
    fn persist_best(&self) {
        #[cfg(not(test))]
        {
            let dir = save_directory();
            let _ = fs::create_dir_all(&dir)
                .and_then(|_| fs::write(dir.join("classic-2048-best.txt"), self.best.to_string()));
        }
    }
    pub(super) fn reset(&mut self) {
        self.cells = [0; 16];
        self.previous = None;
        self.undo_used = false;
        self.score = 0;
        self.over = false;
        self.won = false;
        self.moves = 0;
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        self.spawn();
        self.spawn();
    }
    pub(super) fn undo(&mut self) {
        if let Some(turn) = self.previous.take() {
            self.cells = turn.cells;
            self.score = turn.score;
            self.seed = turn.seed;
            self.won = turn.won;
            self.moves = self.moves.saturating_sub(1);
            self.over = false;
            self.undo_used = true;
        }
    }
    fn spawn(&mut self) {
        let empty: Vec<_> = (0..16).filter(|&i| self.cells[i] == 0).collect();
        if empty.is_empty() {
            return;
        }
        let index = empty[self.seed as usize % empty.len()];
        self.cells[index] = if self.seed % 5 == 0 { 4 } else { 2 };
        self.seed = self.seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
    }
    pub(super) fn move_board(&mut self, dx: i8, dy: i8) -> bool {
        if self.over || !matches!((dx, dy), (-1, 0) | (1, 0) | (0, -1) | (0, 1)) {
            return false;
        }
        let before = ClassicTurn {
            cells: self.cells,
            score: self.score,
            seed: self.seed,
            won: self.won,
        };
        let mut changed = false;
        for lane in 0..4 {
            let indices: Vec<usize> = if dx != 0 {
                (0..4)
                    .map(|step| lane * 4 + if dx > 0 { 3 - step } else { step })
                    .collect()
            } else {
                (0..4)
                    .map(|step| (if dy > 0 { 3 - step } else { step }) * 4 + lane)
                    .collect()
            };
            let values: Vec<u16> = indices
                .iter()
                .map(|&i| self.cells[i])
                .filter(|&v| v > 0)
                .collect();
            let mut merged = Vec::new();
            let mut pos = 0;
            while pos < values.len() {
                if pos + 1 < values.len() && values[pos] == values[pos + 1] {
                    let v = values[pos].saturating_mul(2);
                    self.score += u32::from(v);
                    self.won |= v >= 2048;
                    merged.push(v);
                    pos += 2;
                } else {
                    merged.push(values[pos]);
                    pos += 1;
                }
            }
            for (slot, &index) in indices.iter().enumerate() {
                let next = merged.get(slot).copied().unwrap_or(0);
                changed |= self.cells[index] != next;
                self.cells[index] = next;
            }
        }
        if changed {
            if !self.undo_used {
                self.previous = Some(before);
            }
            self.moves += 1;
            if self.score > self.best {
            self.best = self.score;
            self.persist_best();
        }
            self.spawn();
        }
        self.over = !self.cells.contains(&0)
            && ![(1, 0), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|&(x, y)| self.can_move(x, y));
        changed
    }
    fn can_move(&self, dx: i8, dy: i8) -> bool {
        for y in 0..4_i8 {
            for x in 0..4_i8 {
                let nx = x + dx;
                let ny = y + dy;
                if nx >= 0 && ny >= 0 && nx < 4 && ny < 4 {
                    let a = self.cells[y as usize * 4 + x as usize];
                    let b = self.cells[ny as usize * 4 + nx as usize];
                    if a == 0 || a == b {
                        return true;
                    }
                }
            }
        }
        false
    }
}

#[derive(Clone)]
pub(super) struct KlotskiPiece {
    pub(super) x: i8,
    pub(super) y: i8,
    pub(super) w: i8,
    pub(super) h: i8,
    pub(super) label: &'static str,
}
pub(super) struct KlotskiGame {
    pub(super) pieces: Vec<KlotskiPiece>,
    pub(super) selected: usize,
    pub(super) won: bool,
    pub(super) variant: u8,
    pub(super) moves: u32,
    history: Vec<(usize, i8, i8)>,
    best_moves: [Option<u32>; 3],
    save_path: PathBuf,
}
#[derive(Serialize, Deserialize)]
struct KlotskiProgress {
    version: u8,
    best_moves: [Option<u32>; 3],
}
impl KlotskiGame {
    pub(super) fn new() -> Self {
        let save_path = save_directory().join("klotski-v1.json");
        let best_moves = fs::read(&save_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<KlotskiProgress>(&bytes).ok())
            .and_then(|progress| match progress.version {
                2 => Some(progress.best_moves),
                // The classic and 60-step starts changed from an eight-piece
                // board to the standard ten-piece board. Keep practice scores,
                // but discard records earned on the old layouts.
                1 => Some([progress.best_moves[0], None, None]),
                _ => None,
            })
            .unwrap_or([None; 3]);
        let mut game = Self {
            pieces: vec![],
            selected: 0,
            won: false,
            // Open on the full classic puzzle so the main play surface is
            // populated on first entry. The three-piece tutorial remains an
            // explicit mode for players who want the smaller warm-up.
            variant: 1,
            moves: 0,
            history: vec![],
            best_moves,
            save_path,
        };
        game.reset();
        game
    }
    pub(super) fn best_move(&self, variant: u8) -> Option<u32> {
        self.best_moves.get(usize::from(variant)).copied().flatten()
    }
    pub(super) fn reset(&mut self) {
        self.pieces = if self.variant == 0 {
            vec![
                KlotskiPiece {
                    x: 1,
                    y: 0,
                    w: 2,
                    h: 2,
                    label: "曹操",
                },
                KlotskiPiece {
                    x: 0,
                    y: 0,
                    w: 1,
                    h: 2,
                    label: "关羽",
                },
                KlotskiPiece {
                    x: 3,
                    y: 0,
                    w: 1,
                    h: 2,
                    label: "张飞",
                },
            ]
        } else {
            vec![
                KlotskiPiece {
                    x: 1,
                    y: 0,
                    w: 2,
                    h: 2,
                    label: "曹操",
                },
                KlotskiPiece {
                    x: 0,
                    y: 0,
                    w: 1,
                    h: 2,
                    label: "关羽",
                },
                KlotskiPiece {
                    x: 3,
                    y: 0,
                    w: 1,
                    h: 2,
                    label: "张飞",
                },
                KlotskiPiece {
                    x: 1,
                    y: 2,
                    w: 2,
                    h: 1,
                    label: "赵云",
                },
                KlotskiPiece {
                    x: 0,
                    y: 2,
                    w: 1,
                    h: 2,
                    label: "马超",
                },
                KlotskiPiece {
                    x: 3,
                    y: 2,
                    w: 1,
                    h: 2,
                    label: "黄忠",
                },
                KlotskiPiece {
                    x: 1,
                    y: 3,
                    w: 1,
                    h: 1,
                    label: "兵",
                },
                KlotskiPiece {
                    x: 2,
                    y: 3,
                    w: 1,
                    h: 1,
                    label: "兵",
                },
                KlotskiPiece {
                    x: 0,
                    y: 4,
                    w: 1,
                    h: 1,
                    label: "兵",
                },
                KlotskiPiece {
                    x: 3,
                    y: 4,
                    w: 1,
                    h: 1,
                    label: "兵",
                },
            ]
        };
        self.selected = 0;
        self.won = false;
        self.moves = 0;
        self.history.clear();
    }
    pub(super) fn can_undo(&self) -> bool {
        !self.history.is_empty() && !self.won
    }
    pub(super) fn undo(&mut self) -> bool {
        if self.won {
            return false;
        }
        let Some((idx, old_x, old_y)) = self.history.pop() else {
            return false;
        };
        if let Some(piece) = self.pieces.get_mut(idx) {
            piece.x = old_x;
            piece.y = old_y;
            self.selected = idx;
            self.moves = self.moves.saturating_sub(1);
            true
        } else {
            false
        }
    }
    pub(super) fn choose_variant(&mut self, variant: u8) {
        self.variant = variant.min(2);
        self.reset();
    }
    pub(super) fn move_selected(&mut self, dx: i8, dy: i8) -> bool {
        if self.won {
            return false;
        }
        let piece = &self.pieces[self.selected];
        let (nx, ny) = (piece.x + dx, piece.y + dy);
        if nx < 0 || ny < 0 || nx + piece.w > 4 || ny + piece.h > 5 {
            return false;
        }
        for (i, other) in self.pieces.iter().enumerate() {
            if i == self.selected {
                continue;
            }
            if nx < other.x + other.w
                && nx + piece.w > other.x
                && ny < other.y + other.h
                && ny + piece.h > other.y
            {
                return false;
            }
        }
        let (old_x, old_y) = (self.pieces[self.selected].x, self.pieces[self.selected].y);
        self.history.push((self.selected, old_x, old_y));
        self.pieces[self.selected].x = nx;
        self.pieces[self.selected].y = ny;
        self.moves = self.moves.saturating_add(1);
        self.won = self.pieces[0].x == 1 && self.pieces[0].y == 3;
        if self.won && (self.variant < 2 || self.moves <= 130) {
            let best = &mut self.best_moves[usize::from(self.variant)];
            if best.is_none_or(|previous| self.moves < previous) {
                *best = Some(self.moves);
                self.persist_best();
            }
        }
        true
    }

    fn persist_best(&self) {
        let progress = KlotskiProgress {
            version: 2,
            best_moves: self.best_moves,
        };
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            if let Some(parent) = self.save_path.parent() {
                fs::create_dir_all(parent)?;
            }
            let temporary = self.save_path.with_extension("tmp");
            fs::write(&temporary, serde_json::to_vec(&progress)?)?;
            fs::rename(temporary, &self.save_path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Cannot save Klotski records: {error}");
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum SudokuDifficulty {
    #[default]
    Medium,
    Advanced,
}

pub(super) struct SudokuGame {
    puzzle: [u8; 81],
    solution: [u8; 81],
    pub(super) cells: [u8; 81],
    pub(super) notes: [u16; 81],
    pub(super) selected: Option<usize>,
    pub(super) note_mode: bool,
    pub(super) failed: bool,
    pub(super) won: bool,
    pub(super) size: usize,
    pub(super) variant: u32,
    pub(super) difficulty: SudokuDifficulty,
    pub(super) elapsed: Option<Duration>,
}
impl SudokuGame {
    pub(super) fn new() -> Self {
        Self::with_size(9, 0, SudokuDifficulty::Medium)
    }
    fn with_size(size: usize, variant: u32, difficulty: SudokuDifficulty) -> Self {
        let classic_puzzle = [
            5, 3, 0, 0, 7, 0, 0, 0, 0, 6, 0, 0, 1, 9, 5, 0, 0, 0, 0, 9, 8, 0, 0, 0, 0, 6, 0, 8, 0,
            0, 0, 6, 0, 0, 0, 3, 4, 0, 0, 8, 0, 3, 0, 0, 1, 7, 0, 0, 0, 2, 0, 0, 0, 6, 0, 6, 0, 0,
            0, 0, 2, 8, 0, 0, 0, 0, 4, 1, 9, 0, 0, 5, 0, 0, 0, 0, 8, 0, 0, 7, 9,
        ];
        let classic_solution = [
            5, 3, 4, 6, 7, 8, 9, 1, 2, 6, 7, 2, 1, 9, 5, 3, 4, 8, 1, 9, 8, 3, 4, 2, 5, 6, 7, 8, 5,
            9, 7, 6, 1, 4, 2, 3, 4, 2, 6, 8, 5, 3, 7, 9, 1, 7, 1, 3, 9, 2, 4, 8, 5, 6, 9, 6, 1, 5,
            3, 7, 2, 8, 4, 2, 8, 7, 4, 1, 9, 6, 3, 5, 3, 4, 5, 2, 8, 6, 1, 7, 9,
        ];
        let beginner_puzzle = [1, 0, 0, 4, 0, 4, 0, 2, 2, 0, 4, 0, 4, 0, 0, 1];
        let beginner_solution = [1, 2, 3, 4, 3, 4, 1, 2, 2, 1, 4, 3, 4, 3, 2, 1];
        let six_medium = [
            0, 2, 0, 4, 0, 0, 0, 0, 6, 0, 0, 0, 2, 3, 0, 5, 6, 0, 0, 6, 1, 2, 0, 4, 3, 0, 0, 6, 0,
            2, 6, 0, 0, 0, 4, 0,
        ];
        let six_advanced = [
            1, 2, 0, 0, 0, 6, 0, 5, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 5, 6, 1, 0, 0, 0, 0, 0, 5, 0, 1,
            0, 6, 0, 0, 3, 0, 0,
        ];
        let six_solution: [u8; 36] = std::array::from_fn(|i| {
            let (row, col) = (i / 6, i % 6);
            (1 + (row * 3 + row / 2 + col) % 6) as u8
        });
        let (source_puzzle, source_solution): (&[u8], &[u8]) = match size {
            4 => (&beginner_puzzle, &beginner_solution),
            6 => (
                match difficulty {
                    SudokuDifficulty::Medium => &six_medium,
                    SudokuDifficulty::Advanced => &six_advanced,
                },
                &six_solution,
            ),
            _ => (&classic_puzzle, &classic_solution),
        };
        let mut puzzle = [0; 81];
        let mut solution = [0; 81];
        let (box_rows, box_cols) = Self::box_dimensions(size);
        let shift = variant as usize / 2;
        let digit_shift = ((variant / 3) as usize) % size;
        let remap = |value: u8| {
            if value == 0 {
                0
            } else {
                ((value as usize - 1 + digit_shift) % size + 1) as u8
            }
        };
        for row in 0..size {
            for col in 0..size {
                let mut source_row =
                    (row / box_rows) * box_rows + (row % box_rows + shift) % box_rows;
                let mut source_col =
                    (col / box_cols) * box_cols + (col % box_cols + shift) % box_cols;
                if variant % 2 == 1 {
                    if size == 6 {
                        source_row = size - 1 - source_row;
                        source_col = size - 1 - source_col;
                    } else {
                        std::mem::swap(&mut source_row, &mut source_col);
                    }
                }
                let source = source_row * size + source_col;
                let target = row * size + col;
                puzzle[target] = remap(source_puzzle[source]);
                solution[target] = remap(source_solution[source]);
            }
        }
        Self {
            cells: puzzle,
            notes: [0; 81],
            puzzle,
            solution,
            selected: None,
            note_mode: false,
            failed: false,
            won: false,
            size,
            variant,
            difficulty,
            elapsed: None,
        }
    }
    pub(super) fn box_dimensions(size: usize) -> (usize, usize) {
        match size {
            4 => (2, 2),
            6 => (2, 3),
            _ => (3, 3),
        }
    }
    pub(super) fn set_size(&mut self, size: usize) {
        if matches!(size, 4 | 6 | 9) && self.size != size {
            *self = Self::with_size(size, 0, SudokuDifficulty::Medium);
        }
    }
    pub(super) fn set_difficulty(&mut self, difficulty: SudokuDifficulty) {
        if self.size == 6 && self.difficulty != difficulty {
            *self = Self::with_size(6, 0, difficulty);
        }
    }
    pub(super) fn new_puzzle(&mut self) {
        let variant = self.variant.wrapping_add(1);
        let mut next = Self::with_size(self.size, variant, self.difficulty);
        if self.size == 6 {
            let previous = self.puzzle[..36].try_into().unwrap();
            if let Some((puzzle, solution)) =
                sudoku_six::generate(self.difficulty == SudokuDifficulty::Advanced, previous)
            {
                next.set_six_board(&puzzle, &solution);
            } else if next.puzzle == self.puzzle {
                // Keep the displayed round number even if generation uses the next template.
                let fallback = Self::with_size(6, variant.wrapping_add(1), self.difficulty);
                next.set_six_board(
                    fallback.puzzle[..36].try_into().unwrap(),
                    fallback.solution[..36].try_into().unwrap(),
                );
            }
        }
        *self = next;
    }
    fn set_six_board(&mut self, puzzle: &[u8; 36], solution: &[u8; 36]) {
        self.puzzle[..36].copy_from_slice(puzzle);
        self.cells[..36].copy_from_slice(puzzle);
        self.solution[..36].copy_from_slice(solution);
    }
    pub(super) fn tick_clock(&mut self, delta: Duration) {
        if let Some(elapsed) = self.elapsed.as_mut().filter(|_| !self.won) {
            *elapsed = elapsed.saturating_add(delta);
        }
    }
    pub(super) fn clock_label(&self) -> String {
        let seconds = self.elapsed.unwrap_or_default().as_secs();
        format!("用时  {:02}:{:02}", seconds / 60, seconds % 60)
    }

    pub(super) fn clock_mmss(&self) -> String {
        let seconds = self.elapsed.unwrap_or_default().as_secs();
        format!("{:02}:{:02}", seconds / 60, seconds % 60)
    }

    fn start_clock(&mut self) {
        if self.size == 6 {
            self.elapsed.get_or_insert(Duration::ZERO);
        }
    }
    pub(super) fn reset(&mut self) {
        self.cells = self.puzzle;
        self.notes = [0; 81];
        self.selected = None;
        self.note_mode = false;
        self.failed = false;
        self.won = false;
        self.elapsed = None;
    }
    pub(super) fn is_given(&self, index: usize) -> bool {
        self.puzzle[index] != 0
    }
    pub(super) fn select(&mut self, index: usize) {
        if index < self.size * self.size && !self.won {
            self.selected = Some(index);
        }
    }
    fn refresh(&mut self) {
        let cells = &self.cells[..self.size * self.size];
        let full = !cells.contains(&0);
        self.won = full && cells == &self.solution[..cells.len()];
        self.failed = full && !self.won;
    }
    pub(super) fn progress_label(&self) -> String {
        if self.won {
            "全部填对了！".into()
        } else if self.failed {
            "答案有误，请检查后重试".into()
        } else {
            let total = self.size * self.size;
            let filled = self.cells[..total]
                .iter()
                .filter(|&&value| value != 0)
                .count();
            format!(
                "已填 {filled}/{total} 格 · 第 {} 题",
                u64::from(self.variant) + 1
            )
        }
    }
    pub(super) fn set_selected(&mut self, value: u8) {
        if self.won || value == 0 {
            return;
        }
        if let Some(index) = self.selected.filter(|index| {
            !self.is_given(*index)
                && value <= self.size as u8
                && (!self.note_mode || self.cells[*index] == 0)
        }) {
            self.start_clock();
            if self.note_mode {
                self.notes[index] ^= 1 << (value - 1);
            } else {
                self.cells[index] = value;
                self.notes[index] = 0;
            }
            self.refresh();
        }
    }
    pub(super) fn clear_selected(&mut self) {
        if let Some(index) = self
            .selected
            .filter(|index| !self.won && !self.is_given(*index))
        {
            self.cells[index] = 0;
            self.notes[index] = 0;
            self.refresh();
        }
    }
    pub(super) fn hint(&mut self) {
        if self.won {
            return;
        }
        let index = self
            .selected
            .filter(|&i| !self.is_given(i) && (self.cells[i] == 0 || self.cells[i] != self.solution[i]))
            .or_else(|| {
                (0..self.size * self.size)
                    .find(|&i| !self.is_given(i) && self.cells[i] != 0 && self.cells[i] != self.solution[i])
            })
            .or_else(|| {
                (0..self.size * self.size)
                    .find(|&i| !self.is_given(i) && self.cells[i] == 0)
            });
        if let Some(index) = index {
            self.start_clock();
            self.cells[index] = self.solution[index];
            self.notes[index] = 0;
            self.selected = Some(index);
            self.refresh();
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(super) struct SudokuSave {
    version: u8,
    size: usize,
    variant: u32,
    cells: Vec<u8>,
    selected: Option<usize>,
    #[serde(default)]
    difficulty: SudokuDifficulty,
    #[serde(default)]
    elapsed: Option<Duration>,
    #[serde(default)]
    notes: Vec<u16>,
    #[serde(default)]
    note_mode: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    givens: Option<Vec<u8>>,
}
impl SudokuSave {
    pub(super) fn from_game(game: &SudokuGame) -> Self {
        Self {
            version: 1,
            size: game.size,
            variant: game.variant,
            cells: game.cells[..game.size * game.size].to_vec(),
            selected: game.selected,
            difficulty: game.difficulty,
            elapsed: game.elapsed,
            notes: game.notes[..game.size * game.size].to_vec(),
            note_mode: game.note_mode,
            givens: (game.size == 6).then(|| game.puzzle[..36].to_vec()),
        }
    }
    fn into_game(self) -> Option<SudokuGame> {
        if self.version != 1
            || !matches!(self.size, 4 | 6 | 9)
            || self.cells.len() != self.size * self.size
            || self.selected.is_some_and(|index| index >= self.cells.len())
        {
            return None;
        }
        let mut game = SudokuGame::with_size(self.size, self.variant, self.difficulty);
        if self.size == 6 {
            game.elapsed = self.elapsed;
            if let Some(givens) = self.givens {
                let puzzle = givens.as_slice().try_into().ok()?;
                let solution = sudoku_six::unique_solution(puzzle)?;
                game.set_six_board(puzzle, &solution);
            }
        } else if self.givens.is_some() {
            return None;
        }
        for (index, value) in self.cells.into_iter().enumerate() {
            if value > self.size as u8 || (game.is_given(index) && value != game.puzzle[index]) {
                return None;
            }
            game.cells[index] = value;
        }
        if !self.notes.is_empty() {
            if self.notes.len() != game.size * game.size {
                return None;
            }
            let valid_mask = (1u16 << game.size) - 1;
            for (index, notes) in self.notes.into_iter().enumerate() {
                if notes & !valid_mask != 0 || (game.cells[index] != 0 && notes != 0) {
                    return None;
                }
                game.notes[index] = notes;
            }
        }
        game.note_mode = self.note_mode;
        game.selected = self.selected;
        game.refresh();
        Some(game)
    }
}

pub(super) fn load_sudoku() -> SudokuGame {
    fs::read(save_directory().join("sudoku-v1.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<SudokuSave>(&bytes).ok())
        .and_then(SudokuSave::into_game)
        .unwrap_or_else(SudokuGame::new)
}

const MAGIC_SQUARE_GIVENS: [u8; 9] = [33, 0, 0, 0, 0, 29, 0, 37, 0];
const MAGIC_SQUARE_SOLUTION: [u8; 9] = [33, 5, 25, 13, 21, 29, 17, 37, 9];

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct MagicSquareGame {
    givens: [u8; 9],
    solution: [u8; 9],
    cells: [u8; 9],
    selected: Option<usize>,
    notes: [u16; 9],
    note_mode: bool,
    won: bool,
    failed: bool,
    variant: u32,
    elapsed: Duration,
    clock_started: bool,
    pending_digit: Option<u8>,
    pending_age: f32,
    feedback: String,
}

impl MagicSquareGame {
    pub(super) fn new() -> Self {
        Self {
            givens: MAGIC_SQUARE_GIVENS,
            solution: MAGIC_SQUARE_SOLUTION,
            cells: MAGIC_SQUARE_GIVENS,
            selected: None,
            notes: [0; 9],
            note_mode: false,
            won: false,
            failed: false,
            variant: 0,
            elapsed: Duration::ZERO,
            clock_started: false,
            pending_digit: None,
            pending_age: 0.,
            feedback: "每行、每列、两条对角线的和相同".into(),
        }
    }

    fn given(index: usize) -> bool {
        MAGIC_SQUARE_GIVENS[index] != 0
    }

    fn start_clock(&mut self) {
        self.clock_started = true;
    }

    fn commit_pending(&mut self) {
        let Some(digit) = self.pending_digit.take() else {
            return;
        };
        self.pending_age = 0.;
        if let Some(index) = self.selected.filter(|&i| !self.is_given(i)) {
            self.cells[index] = digit;
            self.notes[index] = 0;
        }
    }

    pub(super) fn tick(&mut self, delta: Duration) -> bool {
        let before = self.elapsed.as_secs();
        if self.clock_started && !self.won {
            self.elapsed = self.elapsed.saturating_add(delta);
        }
        let pending_before = self.pending_digit;
        if self.pending_digit.is_some() {
            self.pending_age += delta.as_secs_f32();
            if self.pending_age >= 0.72 {
                self.commit_pending();
            }
        }
        before != self.elapsed.as_secs() || pending_before != self.pending_digit
    }

    pub(super) fn clock_label(&self) -> String {
        let secs = self.elapsed.as_secs();
        format!("用时  {:02}:{:02}", secs / 60, secs % 60)
    }

    pub(super) fn clock_mmss(&self) -> String {
        let secs = self.elapsed.as_secs();
        format!("{:02}:{:02}", secs / 60, secs % 60)
    }

    pub(super) fn target_sum(&self) -> u32 {
        u32::from(self.solution[0]) + u32::from(self.solution[1]) + u32::from(self.solution[2])
    }

    pub(super) fn elapsed_secs(&self) -> u64 {
        self.elapsed.as_secs()
    }

    pub(super) fn select(&mut self, index: usize) {
        if self.won || index >= 9 {
            return;
        }
        if self.pending_digit.is_some() && self.selected != Some(index) {
            self.commit_pending();
        }
        self.selected = Some(index);
    }

    pub(super) fn enter_digit(&mut self, digit: u8) {
        if self.won || digit > 9 {
            return;
        }
        let Some(index) = self.selected.filter(|&i| !self.is_given(i)) else {
            return;
        };
        self.start_clock();
        if self.failed {
            self.feedback = "每行、每列、两条对角线的和相同".into();
        }
        self.failed = false;
        if self.note_mode {
            if digit > 0 && self.cells[index] == 0 {
                self.notes[index] ^= 1 << (digit - 1);
            }
            return;
        }
        if self.pending_digit.is_some() {
            let value = self.pending_digit.take().unwrap_or(0) * 10 + digit;
            self.cells[index] = value;
            self.pending_age = 0.;
        } else {
            self.cells[index] = digit;
            self.pending_digit = Some(digit);
            self.pending_age = 0.;
        }
        self.notes[index] = 0;
    }

    pub(super) fn clear_selected(&mut self) {
        self.pending_digit = None;
        self.pending_age = 0.;
        if let Some(index) = self.selected.filter(|&i| !self.is_given(i) && !self.won) {
            self.cells[index] = 0;
            self.notes[index] = 0;
            self.failed = false;
        }
    }

    pub(super) fn toggle_notes(&mut self) {
        if !self.won {
            self.commit_pending();
            self.note_mode = !self.note_mode;
        }
    }

    pub(super) fn hint(&mut self) {
        if self.won {
            return;
        }
        self.commit_pending();
        let index = self
            .selected
            .filter(|&i| !self.is_given(i))
            .or_else(|| (0..9).find(|&i| !self.is_given(i) && self.cells[i] == 0));
        if let Some(index) = index {
            self.start_clock();
            self.cells[index] = self.solution[index];
            self.notes[index] = 0;
            self.selected = Some(index);
        }
    }

    pub(super) fn check(&mut self) {
        self.commit_pending();
        if self.cells.contains(&0) {
            self.feedback = "还有空格，继续推理填写。".into();
            return;
        }
        let row_sum = |row: usize| {
            u16::from(self.cells[row * 3])
                + u16::from(self.cells[row * 3 + 1])
                + u16::from(self.cells[row * 3 + 2])
        };
        let target = row_sum(0);
        let rows_match = (1..3).all(|row| row_sum(row) == target);
        let columns_match = (0..3).all(|column| {
            u16::from(self.cells[column])
                + u16::from(self.cells[column + 3])
                + u16::from(self.cells[column + 6])
                == target
        });
        let diagonals_match =
            u16::from(self.cells[0]) + u16::from(self.cells[4]) + u16::from(self.cells[8])
                == target
                && u16::from(self.cells[2]) + u16::from(self.cells[4]) + u16::from(self.cells[6])
                    == target;
        self.won = rows_match && columns_match && diagonals_match;
        self.failed = !self.won;
        self.feedback = if self.won {
            format!("完成！八条线的和都是 {target}。")
        } else {
            "答案不正确，再检查一下。".into()
        };
    }

    pub(super) fn new_puzzle(&mut self) {
        self.variant = self.variant.wrapping_add(1);
        let turn_index = self.variant % 8;
        let turns = (turn_index % 4) as usize;
        let reflect = turn_index >= 4;
        let map = |index: usize| {
            let (mut row, mut col) = (index / 3, index % 3);
            if reflect {
                col = 2 - col;
            }
            for _ in 0..turns {
                (row, col) = (col, 2 - row);
            }
            row * 3 + col
        };
        let mut solution = [0; 9];
        let mut givens = [0; 9];
        for index in 0..9 {
            solution[map(index)] = MAGIC_SQUARE_SOLUTION[index];
            if Self::given(index) {
                givens[map(index)] = MAGIC_SQUARE_SOLUTION[index];
            }
        }
        self.solution = solution;
        self.givens = givens;
        self.cells = givens;
        // The clue pattern is transformed together with the solution. Keep a
        // per-round board so editing and checking use the same orientation.
        self.selected = None;
        self.notes = [0; 9];
        self.note_mode = false;
        self.won = false;
        self.failed = false;
        self.elapsed = Duration::ZERO;
        self.clock_started = false;
        self.pending_digit = None;
        self.pending_age = 0.;
        self.feedback = "每行、每列、两条对角线的和相同".into();
    }

    pub(super) fn reset(&mut self) {
        self.cells = self.givens;
        self.selected = None;
        self.notes = [0; 9];
        self.note_mode = false;
        self.won = false;
        self.failed = false;
        self.elapsed = Duration::ZERO;
        self.clock_started = false;
        self.pending_digit = None;
        self.pending_age = 0.;
        self.feedback = "每行、每列、两条对角线的和相同".into();
    }

    pub(super) fn cell(&self, index: usize) -> u8 {
        self.cells[index]
    }

    pub(super) fn note_mask(&self, index: usize) -> u16 {
        self.notes[index]
    }

    pub(super) fn selected(&self) -> Option<usize> {
        self.selected
    }

    pub(super) fn is_given(&self, index: usize) -> bool {
        self.givens[index] != 0
    }

    pub(super) fn note_mode(&self) -> bool {
        self.note_mode
    }

    pub(super) fn won(&self) -> bool {
        self.won
    }

    pub(super) fn feedback(&self) -> &str {
        &self.feedback
    }

    pub(super) fn progress_label(&self) -> String {
        if self.won {
            "全部填对了！".into()
        } else {
            let count = self.cells.iter().filter(|&&value| value != 0).count();
            format!("已填 {count}/9 格 · 第 {} 题", self.variant + 1)
        }
    }
}

pub(super) fn load_magic_square() -> MagicSquareGame {
    fs::read(save_directory().join("magic-square-v1.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<MagicSquareGame>(&bytes).ok())
        .unwrap_or_else(MagicSquareGame::new)
}

pub(super) fn retro_key_input(keys: Res<ButtonInput<KeyCode>>, mut s: ResMut<Session>) {
    if s.library_open || s.help_open {
        return;
    }
    if s.mode == GameMode::MagicSquare && keys.just_pressed(KeyCode::KeyR) {
        s.magic_square.reset();
        s.persist_magic_square();
        s.ui_dirty = true;
        return;
    }
    if s.mode == GameMode::Snake && keys.just_pressed(KeyCode::Space) {
        s.snake.toggle();
        s.ui_dirty = true;
        return;
    }
    let direction = if keys.just_pressed(KeyCode::ArrowUp) || keys.just_pressed(KeyCode::KeyW) {
        Some((0, -1))
    } else if keys.just_pressed(KeyCode::ArrowDown) || keys.just_pressed(KeyCode::KeyS) {
        Some((0, 1))
    } else if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
        Some((-1, 0))
    } else if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
        Some((1, 0))
    } else {
        None
    };
    let Some((dx, dy)) = direction else {
        return;
    };
    let changed = match s.mode {
        GameMode::Snake => s.snake.turn(dx, dy),
        GameMode::Classic2048 => s.classic_2048.move_board(dx, dy),
        GameMode::Klotski => s.klotski.move_selected(dx, dy),
        GameMode::Sokoban => s.sokoban.move_player(dx, dy),
        _ => false,
    };
    if changed {
        s.ui_dirty = true;
    }
}

// The board redraws as cells open. Raw hit testing keeps the first tap tied to
// its cell even while that redraw replaces the underlying UI button.
pub(super) fn mine_board_input(
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cells: Query<(&Action, &ComputedNode, &GlobalTransform), With<Button>>,
    mut gate: ResMut<PressGate>,
    mut s: ResMut<Session>,
) {
    if s.library_open || s.help_open || s.mode != GameMode::Minesweeper || gate.0 {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let points: Vec<(Vec2, bool)> = touches
        .iter_just_pressed()
        .map(|touch| (touch.position() * window.scale_factor(), false))
        .chain(
            mouse
                .just_pressed(MouseButton::Left)
                .then(|| window.cursor_position())
                .flatten()
                .map(|point| (point * window.scale_factor(), false)),
        )
        .chain(
            mouse
                .just_pressed(MouseButton::Right)
                .then(|| window.cursor_position())
                .flatten()
                .map(|point| (point * window.scale_factor(), true)),
        )
        .collect();
    for (point, flag) in points {
        for (action, node, transform) in &cells {
            let Action::MineReveal(index) = *action else {
                continue;
            };
            if Rect::from_center_size(transform.translation().truncate(), node.size())
                .contains(point)
            {
                if flag {
                    s.minesweeper.toggle_flag(index);
                } else {
                    s.minesweeper.reveal(index);
                }
                s.ui_dirty = true;
                gate.0 = true;
                return;
            }
        }
    }
}

pub(super) fn page(
    commands: &mut Commands,
    art: &Art,
    title: &str,
    subtitle: &str,
    reset: Action,
    body: impl FnOnce(&mut ChildSpawnerCommands),
) {
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(22.)),
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.),
                ..default()
            },
            BackgroundColor(Color::srgb(0.13, 0.27, 0.25)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    max_width: Val::Px(760.),
                    flex_shrink: 0.,
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(3.),
                    padding: UiRect::axes(Val::Px(18.), Val::Px(10.)),
                    border: UiRect::all(Val::Px(2.)),
                    ..default()
                },
                BackgroundColor(GARDEN_WOOD),
                BorderColor(GARDEN_WOOD_EDGE),
                BorderRadius::all(Val::Px(18.)),
            ))
            .with_children(|head| {
                label(head, art, title, 28., Color::srgb(1., 0.95, 0.79));
                label(head, art, subtitle, 14., Color::srgb(0.88, 0.81, 0.65));
            });
            body(root);
        });
    retro_shortcuts(commands, art, reset);
}

fn designed_page(
    commands: &mut Commands,
    art: &Art,
    title: &str,
    subtitle: &str,
    reset: Action,
    background: Color,
    header: Color,
    title_color: Color,
    subtitle_color: Color,
    backdrop: Option<&Handle<Image>>,
    compact_header: bool,
    viewport_width: f32,
    viewport_height: f32,
    body: impl FnOnce(&mut ChildSpawnerCommands),
) {
    // On narrow portrait pages, the floating reset/library shortcuts overlap
    // the centered title. Put both actions in the header until the page has
    // enough room for a separate shortcut row.
    let small_phone = !compact_header && viewport_width < 540.;
    let mut page = commands.spawn((
        UiRoot,
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            overflow: Overflow::clip(),
            padding: UiRect::all(Val::Px(if compact_header || small_phone {
                8.
            } else {
                22.
            })),
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            justify_content: if compact_header || small_phone {
                JustifyContent::Center
            } else {
                JustifyContent::FlexStart
            },
            row_gap: Val::Px(if compact_header || small_phone {
                6.
            } else {
                14.
            }),
            ..default()
        },
        BackgroundColor(background),
    ));
    if let Some(backdrop) = backdrop {
        let (left, top, width, height) =
            backdrop_cover_bounds(viewport_width, viewport_height, 1672., 941.);
        page.with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(left),
                    top: Val::Px(top),
                    width: Val::Px(width),
                    height: Val::Px(height),
                    ..default()
                },
                ImageNode::new(backdrop.clone()),
            ));
        });
    }
    page.with_children(|root| {
        root.spawn((
            Node {
                width: Val::Percent(if small_phone {
                    100.
                } else if compact_header {
                    40.
                } else {
                    100.
                }),
                max_width: if small_phone {
                    Val::Percent(100.)
                } else if compact_header {
                    Val::Percent(40.)
                } else {
                    Val::Px(760.)
                },
                flex_shrink: 0.,
                height: if small_phone {
                    Val::Px(44.)
                } else if compact_header {
                    Val::Px(38.)
                } else {
                    Val::Auto
                },
                flex_direction: if small_phone || compact_header {
                    FlexDirection::Row
                } else {
                    FlexDirection::Column
                },
                align_items: AlignItems::Center,
                justify_content: if small_phone || compact_header {
                    JustifyContent::SpaceBetween
                } else {
                    JustifyContent::FlexStart
                },
                row_gap: Val::Px(3.),
                padding: if small_phone {
                    UiRect::axes(Val::Px(4.), Val::Px(0.))
                } else if compact_header {
                    UiRect::axes(Val::Px(8.), Val::Px(4.))
                } else {
                    UiRect::axes(Val::Px(18.), Val::Px(10.))
                },
                ..default()
            },
            BackgroundColor(if compact_header {
                header.with_alpha(0.48)
            } else {
                header
            }),
            BorderRadius::all(Val::Px(if compact_header { 8. } else { 14. })),
        ))
        .with_children(|head| {
            if small_phone {
                head.spawn(Node {
                    min_width: Val::Px(0.),
                    flex_shrink: 1.,
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|title_group| {
                    label(title_group, art, title, 16., title_color);
                });
                head.spawn(Node {
                    column_gap: Val::Px(4.),
                    flex_shrink: 0.,
                    ..row()
                })
                .with_children(|actions| {
                    button(actions, art, "重", reset, 44., 44., header, title_color);
                    button(
                        actions,
                        art,
                        "库",
                        Action::Library,
                        44.,
                        44.,
                        header,
                        title_color,
                    );
                });
            } else {
                label(
                    head,
                    art,
                    title,
                    if compact_header { 20. } else { 27. },
                    title_color,
                );
                label(
                    head,
                    art,
                    subtitle,
                    if compact_header { 10. } else { 13. },
                    subtitle_color,
                );
            }
        });
        body(root);
    });
    if !small_phone {
        if compact_header {
            retro_shortcuts_at(commands, art, reset, 8.);
        } else {
            retro_shortcuts(commands, art, reset);
        }
    }
}

fn retro_shortcuts(commands: &mut Commands, art: &Art, reset: Action) {
    retro_shortcuts_at(commands, art, reset, 22.);
}

fn retro_shortcuts_at(commands: &mut Commands, art: &Art, reset: Action, top: f32) {
    commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(22.),
                top: Val::Px(top),
                column_gap: Val::Px(8.),
                ..row()
            },
            ZIndex(20),
        ))
        .with_children(|p| {
            button(p, art, "重来", reset, 68., 36., GARDEN_PAPER, INK);
            button(
                p,
                art,
                "游戏库",
                Action::Library,
                82.,
                36.,
                GARDEN_GREEN,
                Color::WHITE,
            );
        });
}

pub(super) fn snake_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    _compact: bool,
    width: f32,
    height: f32,
) {
    // One approved renderer for every viewport. Resizing must never select a legacy theme.
    snake_ui_pixel(commands, s, art, width, height);
}

#[derive(Component)]
pub(super) struct SnakePhoneBoard;
fn snake_pixel_node(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x),
        top: Val::Px(y),
        width: Val::Px(w),
        height: Val::Px(h),
        ..default()
    }
}
fn snake_pixel_sample(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    source: [f32; 4],
    destination: [f32; 4],
) -> Entity {
    p.spawn((
        snake_pixel_node(
            destination[0],
            destination[1],
            destination[2],
            destination[3],
        ),
        ImageNode {
            image: art.snake_pixel.clone(),
            rect: Some(Rect::new(source[0], source[1], source[2], source[3])),
            ..default()
        },
    ))
    .id()
}
fn snake_pixel_number(p: &mut ChildSpawnerCommands, n: u32, x: f32, y: f32, scale: f32) {
    const DIGITS: [[u8; 7]; 10] = [
        [14, 17, 19, 21, 25, 17, 14],
        [4, 12, 4, 4, 4, 4, 14],
        [14, 17, 1, 2, 4, 8, 31],
        [30, 1, 1, 14, 1, 1, 30],
        [2, 6, 10, 18, 31, 2, 2],
        [31, 16, 16, 30, 1, 1, 30],
        [14, 16, 16, 30, 17, 17, 14],
        [31, 1, 2, 4, 8, 8, 8],
        [14, 17, 17, 14, 17, 17, 14],
        [14, 17, 17, 15, 1, 1, 14],
    ];
    let text = n.to_string();
    let pixel = 5. * scale;
    let start = x + (110. * scale - text.len() as f32 * pixel * 6.) * 0.5;
    for (i, ch) in text.bytes().enumerate() {
        for (r, bits) in DIGITS[(ch - b'0') as usize].iter().enumerate() {
            for c in 0..5 {
                if bits & (1 << (4 - c)) != 0 {
                    p.spawn((
                        snake_pixel_node(
                            start + (i * 6 + c) as f32 * pixel,
                            y + r as f32 * pixel,
                            pixel,
                            pixel,
                        ),
                        BackgroundColor(Color::srgb(1., 0.88, 0.08)),
                    ));
                }
            }
        }
    }
}

fn snake_landscape_cell(
    width: f32,
    height: f32,
    scale: f32,
    header: f32,
    controls_width: f32,
) -> f32 {
    let columns = SNAKE_H as f32;
    let rows = SNAKE_W as f32;
    let horizontal = width - controls_width - 38. * scale;
    // Reserve the playfield frame, a narrow visual gap, and the D-pad rail.
    let vertical = height - header - 48. * scale;
    (horizontal / columns).min(vertical / rows).max(4.)
}

fn snake_ui_pixel(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    viewport_width: f32,
    height: f32,
) {
    let landscape = viewport_width > height;
    // Landscape gets a genuinely wide playfield. The grid is turned to 24×18
    // visually while game coordinates remain 18×24, so rules and saves stay intact.
    let width = if landscape {
        viewport_width
    } else {
        viewport_width.min(height * 0.64)
    };
    let g = &s.snake;
    let k = if landscape {
        (height / 900.).clamp(0.38, 1.18)
    } else {
        width / 941.
    };
    let landscape_key_w = (60. * k).clamp(44., 84.);
    let landscape_key_h = (45. * k).clamp(44., 60.);
    let landscape_key_gap = (6. * k).clamp(4., 10.);
    let landscape_controls_w = landscape_key_w * 3. + landscape_key_gap * 2.;
    let header = if landscape {
        (56. * k).max(48.)
    } else {
        212. * k
    };
    // In landscape, reserve a slim right-side lane for the D-pad and anchor it
    // to the bottom. This preserves the large board without leaving a dead gap
    // between the board and its controls.
    let controls_h = if landscape { 0. } else { 124. * k };
    let footer_h = 40. * k;
    let (columns, rows) = if landscape {
        (SNAKE_H, SNAKE_W)
    } else {
        (SNAKE_W, SNAKE_H)
    };
    let horizontal_space = if landscape {
        width - landscape_controls_w - 38. * k
    } else {
        width - 60. * k
    };
    let cell = if landscape {
        snake_landscape_cell(width, height, k, header, landscape_controls_w)
    } else {
        (horizontal_space / columns as f32)
            .min((height - header - controls_h - footer_h - 50. * k) / rows as f32)
            .max(4.)
    };
    let bw = cell * columns as f32;
    let bh = cell * rows as f32;
    let bx = if landscape {
        (width - bw - landscape_controls_w - 38. * k).max(0.) * 0.5 + 15. * k
    } else {
        (width - bw) * 0.5
    };
    let portrait_group_gap = 24. * k;
    let (by, keys_y) = if landscape {
        (header + 8. * k, 0.)
    } else {
        // Center the board and its D-pad together in the space between the
        // pixel header and the bottom stage label. Bottom-anchoring the keys
        // left a large empty band between board and controls on tall phones.
        let group_top = header
            + 8. * k
            + ((height
                - footer_h
                - 8. * k
                - header
                - 8. * k
                - bh
                - portrait_group_gap
                - controls_h)
                .max(0.)
                * 0.5);
        (group_top, group_top + bh + portrait_group_gap)
    };
    commands
        .spawn((
            UiRoot,
            WorldInputBlocker,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.025, 0.075, 0.075)),
        ))
        .with_children(|frame| {
            frame
                .spawn(Node {
                    width: Val::Px(width),
                    height: Val::Px(height),
                    flex_shrink: 0.,
                    position_type: PositionType::Relative,
                    ..default()
                })
                .with_children(|root| {
                    root.spawn((
                        snake_pixel_node(0., 0., width, height),
                        ImageNode {
                            image: art.snake_pixel.clone(),
                            rect: Some(Rect::new(0., 0., 32., 32.)),
                            image_mode: NodeImageMode::Tiled {
                                tile_x: true,
                                tile_y: true,
                                stretch_value: k,
                            },
                            ..default()
                        },
                    ));
                    if landscape {
                        root.spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(12. * k),
                            right: Val::Px(12. * k),
                            top: Val::Px(4. * k),
                            height: Val::Px(header),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: Val::Px(8. * k),
                            ..row()
                        })
                        .with_children(|hud| {
                            hud.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(1. * k),
                                ..default()
                            })
                            .with_children(|title| {
                                label(
                                    title,
                                    art,
                                    "贪吃蛇",
                                    (19. * k).max(14.),
                                    Color::srgb(0.91, 0.95, 0.82),
                                );
                                label(
                                    title,
                                    art,
                                    format!("本局 {} · 最佳 {}", g.score, g.best),
                                    (13. * k).max(11.),
                                    Color::srgb(0.62, 0.82, 0.72),
                                );
                            });
                            hud.spawn(Node {
                                column_gap: Val::Px(6. * k),
                                ..row()
                            })
                            .with_children(|actions| {
                                let fill = Color::srgba(0.025, 0.10, 0.095, 0.32);
                                let ink = Color::srgb(0.87, 0.94, 0.87);
                                button(actions, art, "重", Action::SnakeReset, 44., 44., fill, ink);
                                button(actions, art, "库", Action::Library, 44., 44., fill, ink);
                                button(
                                    actions,
                                    art,
                                    if g.over {
                                        "▶"
                                    } else if g.running {
                                        "Ⅱ"
                                    } else {
                                        "▶"
                                    },
                                    Action::SnakeToggle,
                                    44.,
                                    44.,
                                    fill,
                                    ink,
                                );
                            });
                        });
                    } else {
                        snake_pixel_sample(
                            root,
                            art,
                            [0., 0., 941., 212.],
                            [0., 0., width, header],
                        );
                        // Remove baked example digits while preserving the exact approved portrait header artwork.
                        snake_pixel_sample(
                            root,
                            art,
                            [54., 151., 76., 190.],
                            [210. * k, 150. * k, 118. * k, 40. * k],
                        );
                        snake_pixel_sample(
                            root,
                            art,
                            [54., 151., 76., 190.],
                            [561. * k, 150. * k, 116. * k, 40. * k],
                        );
                        snake_pixel_number(root, g.score, 213. * k, 153. * k, k);
                        snake_pixel_number(root, g.best, 564. * k, 153. * k, k);
                        for (action, rect) in [
                            (Action::SnakeReset, [578., 35., 148., 81.]),
                            (Action::Library, [747., 35., 174., 81.]),
                            (Action::SnakeToggle, [740., 137., 172., 66.]),
                        ] {
                            root.spawn((
                                Button,
                                WorldInputBlocker,
                                InvisibleHotspot,
                                action,
                                snake_pixel_node(
                                    rect[0] * k,
                                    rect[1] * k,
                                    rect[2] * k,
                                    rect[3] * k,
                                ),
                                ZIndex(10),
                            ));
                        }
                        if g.started || g.over {
                            snake_pixel_sample(
                                root,
                                art,
                                [754., 157., 767., 174.],
                                [777. * k, 147. * k, 107. * k, 42. * k],
                            );
                            root.spawn((
                                snake_pixel_node(767. * k, 143. * k, 122. * k, 51. * k),
                                Text::new(if g.over {
                                    "重开"
                                } else if g.running {
                                    "暂停"
                                } else if g.started {
                                    "继续"
                                } else {
                                    "开始"
                                }),
                                TextFont {
                                    font: art.font.clone(),
                                    font_size: 35. * k,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                                TextLayout::new_with_justify(JustifyText::Center),
                            ));
                        }
                    }
                    snake_pixel_sample(
                        root,
                        art,
                        [16., 221., 925., 1448.],
                        [bx - 15. * k, by - 15. * k, bw + 30. * k, bh + 30. * k],
                    );
                    root.spawn((
                        SnakePhoneBoard,
                        snake_pixel_node(bx, by, bw, bh),
                        BackgroundColor(Color::srgb(0.035, 0.12, 0.105)),
                    ))
                    .with_children(|board| {
                        for y in 0..rows {
                            for x in 0..columns {
                                let source = if (x + y) % 2 == 0 {
                                    [40., 246., 75., 279.]
                                } else {
                                    [90., 246., 125., 279.]
                                };
                                snake_pixel_sample(
                                    board,
                                    art,
                                    source,
                                    [x as f32 * cell, y as f32 * cell, cell - k, cell - k],
                                );
                            }
                        }
                        for &(x, y) in &g.obstacles {
                            let (screen_x, screen_y) = if landscape { (y, x) } else { (x, y) };
                            board.spawn((
                                snake_pixel_node(
                                    screen_x as f32 * cell + cell * 0.08,
                                    screen_y as f32 * cell + cell * 0.08,
                                    cell * 0.84,
                                    cell * 0.84,
                                ),
                                BackgroundColor(Color::srgb_u8(33, 65, 91)),
                                BorderColor(Color::srgb_u8(111, 152, 159)),
                                BorderRadius::all(Val::Px(2. * k)),
                            ));
                        }
                        let body = g.interpolated_body();
                        for point in body.iter().skip(1).rev() {
                            let (screen_x, screen_y) = if landscape {
                                (point.y, point.x)
                            } else {
                                (point.x, point.y)
                            };
                            snake_pixel_sample(
                                board,
                                art,
                                [371., 777., 424., 829.],
                                [screen_x * cell, screen_y * cell, cell, cell],
                            );
                        }
                        if let Some(point) = body.first() {
                            let (screen_x, screen_y) = if landscape {
                                (point.y, point.x)
                            } else {
                                (point.x, point.y)
                            };
                            let angle = if landscape {
                                match g.direction {
                                    (0, -1) => std::f32::consts::PI,
                                    (0, 1) => 0.,
                                    (-1, 0) => -std::f32::consts::FRAC_PI_2,
                                    (1, 0) => std::f32::consts::FRAC_PI_2,
                                    _ => 0.,
                                }
                            } else {
                                match g.direction {
                                    (0, -1) => -std::f32::consts::FRAC_PI_2,
                                    (0, 1) => std::f32::consts::FRAC_PI_2,
                                    (-1, 0) => std::f32::consts::PI,
                                    _ => 0.,
                                }
                            };
                            board.spawn((
                                snake_pixel_node(
                                    screen_x * cell - cell * 0.06,
                                    screen_y * cell - cell * 0.08,
                                    cell * if landscape { 1.14 } else { 1.5 },
                                    cell * if landscape { 1.5 } else { 1.14 },
                                ),
                                ImageNode {
                                    image: art.snake_pixel.clone(),
                                    rect: Some(Rect::new(562., 770., 645., 833.)),
                                    ..default()
                                },
                                Transform::from_rotation(Quat::from_rotation_z(angle)),
                            ));
                        }
                        let (fruit_x, fruit_y) = if landscape {
                            (g.fruit.1, g.fruit.0)
                        } else {
                            g.fruit
                        };
                        board.spawn((
                            snake_pixel_node(
                                fruit_x as f32 * cell - cell * 0.03,
                                fruit_y as f32 * cell - cell * 0.1,
                                cell * 1.06,
                                cell * 1.2,
                            ),
                            ImageNode {
                                image: if g.golden_fruit {
                                    art.snake_gold.clone()
                                } else {
                                    art.snake_pixel.clone()
                                },
                                rect: Some(if g.golden_fruit {
                                    Rect::new(407., 380., 849., 897.)
                                } else {
                                    Rect::new(731., 623., 793., 697.)
                                }),
                                ..default()
                            },
                        ));
                        if g.over || (!g.running && g.started) {
                            board
                                .spawn((
                                    snake_pixel_node(0., bh * 0.4, bw, cell * 2.2),
                                    BackgroundColor(Color::srgba(0.01, 0.04, 0.12, 0.9)),
                                ))
                                .with_children(|message| {
                                    label(
                                        message,
                                        art,
                                        if g.over {
                                            "撞到自己了 · 点重开再来"
                                        } else {
                                            "已暂停 · 点继续"
                                        },
                                        24. * k,
                                        Color::srgb(1., 0.86, 0.3),
                                    );
                                });
                        }
                    });
                    let sources = [
                        [94., 1465., 276., 1598.],
                        [286., 1465., 471., 1598.],
                        [477., 1465., 663., 1598.],
                        [670., 1465., 853., 1598.],
                    ];
                    let actions = if landscape {
                        [
                            Action::SnakeMove(0, -1),
                            Action::SnakeMove(-1, 0),
                            Action::SnakeMove(1, 0),
                            Action::SnakeMove(0, 1),
                        ]
                    } else {
                        [
                            Action::SnakeMove(-1, 0),
                            Action::SnakeMove(0, -1),
                            Action::SnakeMove(0, 1),
                            Action::SnakeMove(1, 0),
                        ]
                    };
                    if landscape {
                        let kw = landscape_key_w;
                        let kh = landscape_key_h;
                        let gap = landscape_key_gap;
                        let cluster_w = kw * 3. + gap * 2.;
                        let cluster_h = kh * 3. + gap * 2.;
                        let x = (bx + bw + 23. * k).min(width - cluster_w).max(0.);
                        let y = (height - cluster_h - 8. * k).max(0.);
                        // Match the arrow artwork's visual direction. The
                        // landscape board is transposed, so the logical
                        // actions above are rotated while the buttons remain
                        // in a conventional screen-space D-pad.
                        let positions = [
                            (x, y + kh + gap),
                            (x + kw + gap, y),
                            (x + kw + gap, y + 2. * (kh + gap)),
                            (x + 2. * (kw + gap), y + kh + gap),
                        ];
                        for i in 0..4 {
                            root.spawn((
                                Button,
                                actions[i],
                                snake_pixel_node(positions[i].0, positions[i].1, kw, kh),
                                ImageNode {
                                    image: art.snake_pixel.clone(),
                                    rect: Some(Rect::new(
                                        sources[i][0],
                                        sources[i][1],
                                        sources[i][2],
                                        sources[i][3],
                                    )),
                                    ..default()
                                },
                            ));
                        }
                    } else {
                        let kw = 174. * k;
                        let gap = 18. * k;
                        let kh = 124. * k;
                        let start = (width - kw * 4. - gap * 3.) * 0.5;
                        for i in 0..4 {
                            root.spawn((
                                Button,
                                actions[i],
                                snake_pixel_node(start + i as f32 * (kw + gap), keys_y, kw, kh),
                                ImageNode {
                                    image: art.snake_pixel.clone(),
                                    rect: Some(Rect::new(
                                        sources[i][0],
                                        sources[i][1],
                                        sources[i][2],
                                        sources[i][3],
                                    )),
                                    ..default()
                                },
                            ));
                        }
                    }
                    let stage = (g.fruits_eaten / 5).min(3) + 1;
                    let course = if stage == 1 {
                        "起步练习"
                    } else if stage == 2 {
                        "石墙出现"
                    } else if stage == 3 {
                        "窄道挑战"
                    } else {
                        "终段迷阵"
                    };
                    let footer_x = if landscape { 10. * k } else { 0. };
                    let footer_width = if landscape {
                        (width - landscape_controls_w - 24. * k).max(1.)
                    } else {
                        width
                    };
                    root.spawn((
                        snake_pixel_node(
                            footer_x,
                            height - if landscape { 25. * k } else { 45. * k },
                            footer_width,
                            if landscape { 20. * k } else { 40. * k },
                        ),
                        Text::new(if landscape {
                            format!("第 {stage}/4 段 · {course}")
                        } else {
                            format!("碰边穿行 · 第 {stage}/4 段 · {course}")
                        }),
                        TextFont {
                            font: art.font.clone(),
                            font_size: if landscape {
                                (13. * k).max(11.)
                            } else {
                                25. * k
                            },
                            ..default()
                        },
                        TextColor(Color::srgb(0.62, 0.8, 1.)),
                        TextLayout::new_with_justify(JustifyText::Center),
                    ));
                });
        });
}

pub(super) fn minesweeper_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    super::warm_puzzle_ui::minesweeper_ui(commands, s, art, width, height);
}

#[allow(dead_code)]
fn _legacy_minesweeper_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let g = &s.minesweeper;
    let (mine_count, _) = (g.difficulty.dimensions().2, g.width * g.height);
    // Layout direction follows orientation, not an arbitrary phone-width cutoff.
    // This keeps a narrow landscape phone from stacking its side controls under the board.
    let compact = width <= height;
    // Very short portrait previews need the board to keep a usable minimum
    // tap target. Compress the chrome before shrinking 30 expert rows to 1px.
    let ultra_short_portrait = compact && height < 360.;
    let tight_landscape = !compact && height < 500.;
    // The 30×16 expert field is landscape-shaped. In portrait, transpose its
    // presentation into 16×30 so the board uses the available screen height.
    let transpose = compact && g.width > g.height;
    let visual_columns = if transpose { g.height } else { g.width };
    let visual_rows = if transpose { g.width } else { g.height };
    let controls_w = if compact {
        118.
    } else {
        // Keep landscape controls as slim edge rails so the expert field can
        // use the center of the viewport instead of surrendering two panels.
        (width * 0.06).clamp(62., 78.)
    };
    let board_max_w = if compact {
        (width - 36.).max(1.)
    } else {
        // Landscape keeps slim difficulty/action rails at the edges. Reserve
        // both rails, their gaps, and root padding before sizing the 30×16 field.
        // In landscape the controls now live in the slim top strip instead of
        // two side panels, leaving nearly the full viewport for the board.
        (width - 32.).max(40.)
    };
    // Portrait controls are arranged in two compact rows, so reserve their real
    // height (plus header, status, padding, and gaps) rather than a guessed footer.
    let board_reserve = if ultra_short_portrait {
        132.
    } else if tight_landscape {
        // 844×390 landscape reclaims desktop margins while reserving the
        // 44px HUD, status line, two row gaps, and the compact root padding.
        88.
    } else if compact {
        // Portrait uses one 34px difficulty row and one 38px action row.
        // Include the 36px header, status, root padding/gaps, and a small
        // safety margin; the former 250px reserve left the 16×30 board too
        // short on phones even though the controls already fit in one row.
        170.
    } else {
        // Real landscape chrome is 28px page padding + a 44px top row +
        // a 16px status line + two 12px row gaps. Avoid reserving another
        // 28px that would unnecessarily shrink the 30×16 expert board.
        112.
    };
    let board_max_h = (height - board_reserve).max(1.);
    let board_w = board_max_w.min(board_max_h * visual_columns as f32 / visual_rows as f32);
    let gap = (board_w / (visual_columns as f32 * 48.)).clamp(1., 5.);
    // Keep fractional logical pixels so the board can use the full viewport
    // budget instead of losing up to one pixel per cell to rounding.
    // Flexbox includes the board border in its inner-width calculation and can
    // otherwise wrap the last tile into an extra row on high-DPI phones.
    let cell_by_width = (board_w - gap * (visual_columns as f32 + 1.) - 4.) / visual_columns as f32;
    let cell_by_height = (board_max_h - gap * (visual_rows as f32 + 1.)) / visual_rows as f32;
    // Keep short-screen cells at least 2px when the viewport allows it. The
    // ultra-short layout recovers space from the header and status first; on
    // physically smaller viewports the height budget remains the hard limit.
    let cell_floor = if ultra_short_portrait {
        cell_by_height.clamp(1., 2.)
    } else if tight_landscape {
        1.
    } else {
        3.
    };
    let cell = cell_by_width.min(cell_by_height).max(cell_floor);
    let board_h = cell * visual_rows as f32 + gap * (visual_rows as f32 + 1.);
    let difficulty_button_width = if compact {
        ((width - 16. - 28. - 18.) / 3.).clamp(1., 70.)
    } else {
        70.
    };
    // Muted blue-grey slate and satin silver lids follow the approved field-kit art.
    let slate = Color::srgb_u8(13, 30, 42);
    let panel = Color::srgb_u8(35, 67, 87);
    let pale = Color::srgb_u8(224, 232, 238);
    let ink = Color::srgb_u8(42, 56, 72);
    let hud_surface = Color::srgba(0.05, 0.14, 0.21, 0.30);
    let selected_surface = Color::srgba(0.78, 0.55, 0.25, 0.72);
    let flags = g.flagged.iter().filter(|&&flagged| flagged).count() as isize;
    let (background_left, background_top, background_width, background_height) =
        backdrop_cover_bounds(width, height, 1672., 941.);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                padding: if ultra_short_portrait {
                    UiRect::all(Val::Px(4.))
                } else if compact {
                    UiRect::all(Val::Px(8.))
                } else if tight_landscape {
                    UiRect::axes(Val::Px(4.), Val::Px(8.))
                } else {
                    UiRect::all(Val::Px(14.))
                },
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(if ultra_short_portrait {
                    3.
                } else if tight_landscape {
                    4.
                } else if compact {
                    6.
                } else {
                    12.
                }),
                ..default()
            },
            BackgroundColor(slate),
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(art.minesweeper_background.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(background_left),
                    top: Val::Px(background_top),
                    width: Val::Px(background_width),
                    height: Val::Px(background_height),
                    ..default()
                },
            ));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.04, 0.13, 0.19, 0.48)),
            ));
            root.spawn(Node {
                width: Val::Percent(100.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                flex_wrap: if tight_landscape {
                    FlexWrap::Wrap
                } else {
                    FlexWrap::NoWrap
                },
                ..row()
            })
            .with_children(|head| {
                label(
                    head,
                    art,
                    "扫雷",
                    if ultra_short_portrait {
                        17.
                    } else if compact {
                        22.
                    } else {
                        28.
                    },
                    Color::WHITE,
                );
                label(
                    head,
                    art,
                    if compact {
                        format!("雷 {}", (mine_count as isize - flags).max(0))
                    } else {
                        format!("剩余地雷 {}", (mine_count as isize - flags).max(0))
                    },
                    if ultra_short_portrait {
                        10.
                    } else if compact {
                        13.
                    } else {
                        18.
                    },
                    pale,
                );
                let seconds = g.elapsed as u32;
                let clock = if let Some(limit) = g.difficulty.time_limit() {
                    let remain = (limit as u32).saturating_sub(seconds);
                    format!("剩余 {:02}:{:02}", remain / 60, remain % 60)
                } else {
                    if compact {
                        format!("{:02}:{:02}", seconds / 60, seconds % 60)
                    } else {
                        format!("用时 {:02}:{:02}", seconds / 60, seconds % 60)
                    }
                };
                label(
                    head,
                    art,
                    clock,
                    if ultra_short_portrait {
                        10.
                    } else if compact {
                        13.
                    } else {
                        17.
                    },
                    pale,
                );
                if !compact {
                    head.spawn(Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(3.),
                        ..row()
                    })
                    .with_children(|controls| {
                        let button_width = if tight_landscape { 42. } else { 62. };
                        for (difficulty, title) in [
                            (MineDifficulty::Easy, "初级"),
                            (MineDifficulty::Normal, "中级"),
                            (MineDifficulty::Hard, "高级"),
                        ] {
                            button(
                                controls,
                                art,
                                if tight_landscape {
                                    match difficulty {
                                        MineDifficulty::Easy => "初",
                                        MineDifficulty::Normal => "中",
                                        MineDifficulty::Hard => "高",
                                    }
                                } else {
                                    title
                                },
                                Action::MineDifficulty(difficulty),
                                button_width,
                                if tight_landscape { 44. } else { 36. },
                                if g.difficulty == difficulty {
                                    selected_surface
                                } else {
                                    hud_surface
                                },
                                Color::WHITE,
                            );
                        }
                        button(
                            controls,
                            art,
                            if g.flag_mode { "翻开" } else { "插旗" },
                            Action::MineToggleFlag,
                            button_width,
                            if tight_landscape { 44. } else { 36. },
                            hud_surface,
                            Color::WHITE,
                        );
                        button(
                            controls,
                            art,
                            "重开",
                            Action::MineReset,
                            button_width,
                            if tight_landscape { 44. } else { 36. },
                            hud_surface,
                            Color::WHITE,
                        );
                    });
                }
                button(
                    head,
                    art,
                    if compact { "返回" } else { "游戏库" },
                    Action::Library,
                    if compact { 62. } else { 84. },
                    if ultra_short_portrait {
                        28.
                    } else if compact {
                        36.
                    } else {
                        44.
                    },
                    hud_surface,
                    Color::WHITE,
                );
            });
            root.spawn(Node {
                width: Val::Percent(100.),
                column_gap: Val::Px(12.),
                row_gap: Val::Px(if compact { 6. } else { 10. }),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                // Keep the playfield as the only landscape content row; the
                // difficulty and action controls are in the top HUD.
                flex_direction: FlexDirection::Column,
                ..row()
            })
            .with_children(|content| {
                if compact {
                    content
                        .spawn(Node {
                            width: Val::Percent(100.),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(6.),
                            ..row()
                        })
                        .with_children(|difficulty_row| {
                            label(difficulty_row, art, "难度", 14., pale);
                            for (difficulty, title) in [
                                (MineDifficulty::Easy, "初级"),
                                (MineDifficulty::Normal, "中级"),
                                (MineDifficulty::Hard, "高级"),
                            ] {
                                button(
                                    difficulty_row,
                                    art,
                                    title,
                                    Action::MineDifficulty(difficulty),
                                    difficulty_button_width,
                                    if ultra_short_portrait { 28. } else { 34. },
                                    if g.difficulty == difficulty {
                                        selected_surface
                                    } else {
                                        hud_surface
                                    },
                                    if g.difficulty == difficulty {
                                        ink
                                    } else {
                                        Color::WHITE
                                    },
                                );
                            }
                        });
                }
                if !compact {
                    content
                        .spawn((Node {
                            width: Val::Px(controls_w),
                            display: Display::None,
                            padding: UiRect::all(Val::Px(if tight_landscape { 2. } else { 4. })),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(if tight_landscape { 4. } else { 6. }),
                            align_items: AlignItems::Stretch,
                            ..default()
                        },))
                        .with_children(|controls| {
                            label(
                                controls,
                                art,
                                "难度",
                                if tight_landscape { 11. } else { 13. },
                                pale,
                            );
                            for (difficulty, title) in [
                                (
                                    MineDifficulty::Easy,
                                    if tight_landscape { "初" } else { "初级" },
                                ),
                                (
                                    MineDifficulty::Normal,
                                    if tight_landscape { "中" } else { "中级" },
                                ),
                                (
                                    MineDifficulty::Hard,
                                    if tight_landscape { "高" } else { "高级" },
                                ),
                            ] {
                                button(
                                    controls,
                                    art,
                                    title,
                                    Action::MineDifficulty(difficulty),
                                    controls_w - 8.,
                                    44.,
                                    if g.difficulty == difficulty {
                                        selected_surface
                                    } else {
                                        hud_surface
                                    },
                                    Color::WHITE,
                                );
                            }
                        });
                }
                content
                    .spawn((
                        Node {
                            width: Val::Px(board_w),
                            height: Val::Px(board_h),
                            padding: UiRect::all(Val::Px(gap)),
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(gap),
                            row_gap: Val::Px(gap),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u8(25, 48, 62)),
                        BorderColor(Color::srgb_u8(82, 132, 151)),
                        BorderRadius::all(Val::Px(5.)),
                    ))
                    .with_children(|board| {
                        for visual_i in 0..g.mines.len() {
                            let visual_x = visual_i % visual_columns;
                            let visual_y = visual_i / visual_columns;
                            let i = if transpose {
                                visual_x * g.width + visual_y
                            } else {
                                visual_i
                            };
                            let (text, fill, fg) = if g.lost && g.mines[i] {
                                ("雷".into(), Color::srgb_u8(153, 48, 56), Color::WHITE)
                            } else if g.lost && g.flagged[i] {
                                ("×".into(), pale, Color::srgb_u8(153, 48, 56))
                            } else if g.flagged[i] {
                                (String::new(), panel, Color::srgb_u8(255, 197, 129))
                            } else if g.revealed[i] {
                                let count = g.around(i);
                                let fg = match count {
                                    1 => Color::srgb_u8(41, 99, 176),
                                    2 => Color::srgb_u8(39, 117, 84),
                                    3..=8 => Color::srgb_u8(166, 57, 61),
                                    _ => ink,
                                };
                                (
                                    if count == 0 {
                                        String::new()
                                    } else {
                                        count.to_string()
                                    },
                                    pale,
                                    fg,
                                )
                            } else {
                                let covered = if (i / g.width + i % g.width) % 2 == 0 {
                                    Color::srgb_u8(82, 117, 138)
                                } else {
                                    Color::srgb_u8(69, 101, 122)
                                };
                                (String::new(), covered, Color::WHITE)
                            };
                            board
                                .spawn((
                                    Button,
                                    Action::MineReveal(i),
                                    Node {
                                        width: Val::Px(cell),
                                        height: Val::Px(cell),
                                        border: UiRect::all(Val::Px(1.)),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        flex_shrink: 0.,
                                        ..default()
                                    },
                                    BackgroundColor(fill),
                                    BorderColor(if g.revealed[i] {
                                        Color::srgb_u8(199, 211, 220)
                                    } else {
                                        Color::srgb_u8(99, 140, 158)
                                    }),
                                    BorderRadius::all(Val::Px(4.)),
                                ))
                                .with_children(|tile| {
                                    if !g.revealed[i] && !g.flagged[i] && !g.lost {
                                        // Raised slate lids catch a cool highlight at the top
                                        // and a narrow shadow along the lower edge.
                                        mine_bevel(
                                            tile,
                                            3.,
                                            2.,
                                            (cell - 6.).max(1.),
                                            Color::srgba(0.91, 0.96, 1., 0.30),
                                        );
                                        mine_bevel(
                                            tile,
                                            3.,
                                            (cell - 4.).max(0.),
                                            (cell - 6.).max(1.),
                                            Color::srgba(0.05, 0.14, 0.25, 0.24),
                                        );
                                    }
                                    if g.flagged[i] && !g.lost {
                                        tile.spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Px(cell * 0.48),
                                                top: Val::Px(cell * 0.32),
                                                width: Val::Px((cell * 0.035).max(2.)),
                                                height: Val::Px(cell * 0.42),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb_u8(227, 212, 184)),
                                            BorderRadius::all(Val::Px(2.)),
                                        ));
                                        tile.spawn(Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(cell * 0.24),
                                            top: Val::Px(cell * 0.12),
                                            width: Val::Px(cell * 0.50),
                                            height: Val::Px(cell * 0.38),
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            ..default()
                                        })
                                        .with_children(
                                            |flag| {
                                                label(
                                                    flag,
                                                    art,
                                                    "▲",
                                                    cell * 0.36,
                                                    Color::srgb_u8(198, 69, 70),
                                                );
                                            },
                                        );
                                    }
                                    label(tile, art, text, cell * 0.55, fg);
                                });
                        }
                    });
                content
                    .spawn((Node {
                        display: if compact {
                            Display::Flex
                        } else {
                            Display::None
                        },
                        width: if compact {
                            Val::Percent(100.)
                        } else {
                            Val::Px(controls_w)
                        },
                        padding: UiRect::all(Val::Px(if compact { 0. } else { 2. })),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(if tight_landscape { 6. } else { 8. }),
                        flex_wrap: if compact {
                            FlexWrap::Wrap
                        } else {
                            FlexWrap::NoWrap
                        },
                        justify_content: if compact {
                            JustifyContent::Center
                        } else {
                            JustifyContent::FlexStart
                        },
                        align_items: if compact {
                            AlignItems::Center
                        } else {
                            AlignItems::Stretch
                        },
                        ..default()
                    },))
                    .with_children(|controls| {
                        if compact {
                            controls
                                .spawn(Node {
                                    width: Val::Percent(100.),
                                    justify_content: JustifyContent::SpaceBetween,
                                    align_items: AlignItems::Center,
                                    column_gap: Val::Px(6.),
                                    ..row()
                                })
                                .with_children(|mode_row| {
                                    label(
                                        mode_row,
                                        art,
                                        if g.flag_mode { "标记" } else { "探索" },
                                        if ultra_short_portrait { 11. } else { 14. },
                                        pale,
                                    );
                                    button(
                                        mode_row,
                                        art,
                                        if g.flag_mode { "翻开" } else { "插旗" },
                                        Action::MineToggleFlag,
                                        76.,
                                        if ultra_short_portrait { 30. } else { 38. },
                                        hud_surface,
                                        Color::WHITE,
                                    );
                                    button(
                                        mode_row,
                                        art,
                                        "重开",
                                        Action::MineReset,
                                        76.,
                                        if ultra_short_portrait { 30. } else { 38. },
                                        hud_surface,
                                        Color::WHITE,
                                    );
                                });
                        } else {
                            label(
                                controls,
                                art,
                                if g.flag_mode { "标记" } else { "探索" },
                                11.,
                                pale,
                            );
                            button(
                                controls,
                                art,
                                if g.flag_mode { "翻开" } else { "插旗" },
                                Action::MineToggleFlag,
                                controls_w - 8.,
                                44.,
                                hud_surface,
                                Color::WHITE,
                            );
                            button(
                                controls,
                                art,
                                "重开",
                                Action::MineReset,
                                controls_w - 8.,
                                44.,
                                hud_surface,
                                Color::WHITE,
                            );
                        }
                    });
            });
            let status = if g.timed_out {
                "时间到！已显示雷位，× 表示错旗"
            } else if g.lost {
                "已显示雷位，× 表示错旗"
            } else if g.won {
                "找到所有安全格"
            } else {
                "首次翻开不会踩雷"
            };
            if !ultra_short_portrait {
                label(root, art, status, if compact { 13. } else { 16. }, pale);
            }
        });
}

fn mine_bevel(parent: &mut ChildSpawnerCommands, x: f32, y: f32, width: f32, color: Color) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x),
            top: Val::Px(y),
            width: Val::Px(width),
            height: Val::Px(2.),
            ..default()
        },
        BackgroundColor(color),
        BorderRadius::all(Val::Px(2.)),
    ));
}

#[derive(Component)]
pub(super) struct ClassicBoard;

fn classic_tile_color(value: u16) -> Color {
    match value {
        0 => Color::srgb_u8(187, 150, 113),
        2 => Color::srgb_u8(245, 230, 210),
        4 => Color::srgb_u8(239, 209, 168),
        8 => Color::srgb_u8(239, 170, 97),
        16 => Color::srgb_u8(237, 135, 61),
        32 => Color::srgb_u8(231, 109, 53),
        64 => Color::srgb_u8(201, 82, 40),
        128 => Color::srgb_u8(243, 185, 95),
        256 => Color::srgb_u8(231, 148, 51),
        512 => Color::srgb_u8(214, 124, 38),
        1024 => Color::srgb_u8(169, 83, 33),
        2048 => Color::srgb_u8(132, 67, 31),
        _ => Color::srgb_u8(106, 48, 27),
    }
}

fn classic_board(parent: &mut ChildSpawnerCommands, game: &Classic2048Game, art: &Art, side: f32) {
    let cell = (side - 30.) / 4.;
    parent
        .spawn((
            ClassicBoard,
            Node {
                width: Val::Px(side),
                height: Val::Px(side),
                padding: UiRect::all(Val::Px(5.)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.),
                flex_shrink: 0.,
                border: UiRect::all(Val::Px(2.)),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(103, 67, 45)),
            BorderColor(Color::srgb_u8(171, 126, 82)),
            BorderRadius::all(Val::Px(10.)),
        ))
        .with_children(|board| {
            for y in 0..4 {
                board
                    .spawn(Node {
                        height: Val::Px(cell),
                        column_gap: Val::Px(5.),
                        ..row()
                    })
                    .with_children(|line| {
                        for x in 0..4 {
                            let value = game.cells[y * 4 + x];
                            line.spawn((
                                Node {
                                    width: Val::Px(cell),
                                    height: Val::Px(cell),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border: UiRect::all(Val::Px(1.5)),
                                    ..default()
                                },
                                BackgroundColor(classic_tile_color(value)),
                                BorderColor(Color::srgba(
                                    1.,
                                    0.94,
                                    0.82,
                                    if value == 0 { 0.12 } else { 0.34 },
                                )),
                                BorderRadius::all(Val::Px(7.)),
                            ))
                            .with_children(|tile| {
                                if value != 0 {
                                    let size = match value {
                                        0..=64 => cell * 0.38,
                                        128..=512 => cell * 0.33,
                                        _ => cell * 0.27,
                                    };
                                    tile.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Percent(9.),
                                            top: Val::Percent(7.),
                                            width: Val::Percent(48.),
                                            height: Val::Percent(8.),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1., 1., 1., 0.62)),
                                        BorderRadius::all(Val::Percent(50.)),
                                    ));
                                    tile.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            right: Val::Percent(10.),
                                            bottom: Val::Percent(9.),
                                            width: Val::Percent(30.),
                                            height: Val::Percent(10.),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.25, 0.12, 0.04, 0.13)),
                                        BorderRadius::all(Val::Percent(50.)),
                                    ));
                                    label(
                                        tile,
                                        art,
                                        value.to_string(),
                                        size,
                                        if value <= 256 {
                                            Color::srgb(0.30, 0.16, 0.09)
                                        } else {
                                            Color::WHITE
                                        },
                                    );
                                }
                            });
                        }
                    });
            }
        });
}

fn classic2048_backdrop_crop(image_width: f32, image_height: f32, width: f32, height: f32) -> Rect {
    let target_aspect = width.max(1.) / height.max(1.);
    let image_aspect = image_width / image_height;
    if target_aspect > image_aspect {
        let crop_height = (image_width / target_aspect).clamp(1., image_height);
        let top = (image_height - crop_height) * 0.5;
        Rect::new(0., top, image_width, top + crop_height)
    } else {
        let crop_width = (image_height * target_aspect).clamp(1., image_width);
        let left = (image_width - crop_width) * 0.5;
        Rect::new(left, 0., left + crop_width, image_height)
    }
}

fn classic_landscape_ui(
    commands: &mut Commands,
    game: &Classic2048Game,
    art: &Art,
    width: f32,
    height: f32,
) {
    let pad = (height * 0.035).clamp(10., 24.);
    let compact_hud = width < 640. || height < 400.;
    // Keep landscape actions comfortably tappable on phones too; the board
    // already derives its size from the remaining viewport height.
    let control_size = 44.;
    let side = classic_2048_landscape_board_side(width, height, pad)
        .min((height - pad * 2. - control_size).max(1.));
    let board_x = ((width - side) * 0.5).max(pad);
    let hud_h = control_size;
    let board_y = pad + hud_h + ((height - pad * 2. - hud_h - side).max(0.) * 0.5);
    let highest = game.cells.iter().copied().max().unwrap_or(0);
    let target = if highest < 128 {
        128
    } else if highest < 512 {
        512
    } else {
        2048
    };
    let backdrop_crop = classic2048_backdrop_crop(1672., 941., width, height);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(226, 207, 177)),
            ImageNode {
                rect: Some(backdrop_crop),
                image_mode: NodeImageMode::Stretch,
                ..ImageNode::new(art.classic2048_landscape_backdrop.clone())
            },
        ))
        .with_children(|root| {
            root.spawn((Node {
                position_type: PositionType::Absolute,
                left: Val::Px(board_x),
                top: Val::Px(board_y),
                ..default()
            },))
                .with_children(|board| classic_board(board, game, art, side));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(pad),
                    right: Val::Px(pad),
                    top: Val::Px(pad),
                    height: Val::Px(hud_h),
                    padding: UiRect::horizontal(Val::Px(8.)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                },
                BackgroundColor(Color::srgba_u8(255, 243, 220, 224)),
                BorderRadius::all(Val::Px(8.)),
            ))
            .with_children(|hud| {
                hud.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(if compact_hud { 6. } else { 10. }),
                    flex_shrink: 0.,
                    ..row()
                })
                .with_children(|identity| {
                    label(
                        identity,
                        art,
                        if compact_hud { "2048" } else { "经典 2048" },
                        if compact_hud { 14. } else { 20. },
                        Color::srgb_u8(82, 50, 29),
                    );
                    if compact_hud {
                        touch_icon_button(
                            identity,
                            art,
                            "回",
                            Action::Library,
                            control_size,
                            28.,
                            28.,
                            24.,
                            Color::srgba(0.42, 0.26, 0.13, 0.76),
                            Color::srgb_u8(255, 244, 220),
                        );
                    } else {
                        button(
                            identity,
                            art,
                            "回",
                            Action::Library,
                            control_size,
                            control_size,
                            Color::srgba(0.42, 0.26, 0.13, 0.76),
                            Color::srgb_u8(255, 244, 220),
                        );
                    }
                });
                hud.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(if compact_hud { 5. } else { 12. }),
                    flex_shrink: 0.,
                    ..row()
                })
                .with_children(|stats| {
                    stats
                        .spawn(Node {
                            width: Val::Px(if compact_hud { 70. } else { 154. }),
                            flex_shrink: 0.,
                            ..default()
                        })
                        .with_children(|value| {
                            label(
                                value,
                                art,
                                if compact_hud {
                                    format!("{} / {}", game.score, game.best)
                                } else {
                                    let status = if game.over {
                                        "满盘".to_owned()
                                    } else if game.won {
                                        "2048达成".to_owned()
                                    } else {
                                        format!("目标{target}")
                                    };
                                    format!("分{} · 高{} · {status}", game.score, game.best)
                                },
                                if compact_hud { 11. } else { 14. },
                                Color::srgb_u8(82, 50, 29),
                            );
                        });
                    if game.previous.is_some() {
                        if compact_hud {
                            touch_icon_button(
                                stats,
                                art,
                                "撤",
                                Action::ClassicUndo,
                                control_size,
                                28.,
                                28.,
                                24.,
                                Color::srgba(0.42, 0.26, 0.13, 0.76),
                                Color::srgb_u8(255, 244, 220),
                            );
                        } else {
                            button(
                                stats,
                                art,
                                "撤",
                                Action::ClassicUndo,
                                control_size,
                                control_size,
                                Color::srgba(0.42, 0.26, 0.13, 0.76),
                                Color::srgb_u8(255, 244, 220),
                            );
                        }
                    }
                    if compact_hud {
                        touch_icon_button(
                            stats,
                            art,
                            "重",
                            Action::ClassicReset,
                            control_size,
                            28.,
                            28.,
                            24.,
                            Color::srgba(0.42, 0.26, 0.13, 0.76),
                            Color::srgb_u8(255, 244, 220),
                        );
                    } else {
                        button(
                            stats,
                            art,
                            "重",
                            Action::ClassicReset,
                            control_size,
                            control_size,
                            Color::srgba(0.42, 0.26, 0.13, 0.76),
                            Color::srgb_u8(255, 244, 220),
                        );
                    }
                });
            });
        });
}

pub(super) fn classic_2048_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    viewport_width: f32,
    viewport_height: f32,
) {
    super::warm_puzzle_ui::classic_2048_ui(commands, s, art, viewport_width, viewport_height);
}

#[allow(dead_code)]
fn _legacy_classic_2048_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    viewport_width: f32,
    viewport_height: f32,
) {
    let g = &s.classic_2048;
    // The UI scale normalizes portrait phones to roughly 540 logical pixels.
    // Size the board from that usable width instead of a small fixed preset.
    let landscape = viewport_width > viewport_height;
    if landscape {
        classic_landscape_ui(commands, g, art, viewport_width, viewport_height);
        return;
    }
    let pad = (viewport_width * 0.04).clamp(10., 24.);
    let top = (viewport_height * 0.11).clamp(58., 92.);
    let bottom = (viewport_height * 0.10).clamp(54., 84.);
    let side = classic_2048_portrait_board_side(viewport_width, viewport_height, top, bottom);
    let board_top = classic_2048_portrait_board_top(viewport_height, top, bottom, side);
    let footer_top = board_top + side + 16.;
    let highest = g.cells.iter().copied().max().unwrap_or(0);
    let target = if highest < 128 {
        128
    } else if highest < 512 {
        512
    } else {
        2048
    };
    let backdrop_crop = classic2048_backdrop_crop(941., 1672., viewport_width, viewport_height);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(238, 226, 205)),
            ImageNode {
                rect: Some(backdrop_crop),
                image_mode: NodeImageMode::Stretch,
                ..ImageNode::new(art.classic2048_portrait_backdrop.clone())
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(pad),
                    right: Val::Px(pad),
                    top: Val::Px(12.),
                    height: Val::Px(top - 16.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(8.),
                    padding: UiRect::horizontal(Val::Px(8.)),
                    ..row()
                },
                BackgroundColor(Color::srgba_u8(255, 243, 220, 224)),
                BorderRadius::all(Val::Px(8.)),
            ))
            .with_children(|hud| {
                hud.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Start,
                    row_gap: Val::Px(4.),
                    ..default()
                })
                .with_children(|stats| {
                    label(stats, art, "经典 2048", 22., Color::srgb_u8(82, 50, 29));
                    label(
                        stats,
                        art,
                        format!("分数 {} · 最高 {}", g.score, g.best),
                        14.,
                        Color::srgb_u8(82, 50, 29),
                    );
                });
                button(
                    hud,
                    art,
                    "回",
                    Action::Library,
                    44.,
                    44.,
                    Color::srgba(0.42, 0.26, 0.13, 0.76),
                    Color::srgb_u8(255, 244, 220),
                );
            });
            root.spawn((Node {
                position_type: PositionType::Absolute,
                left: Val::Px((viewport_width - side) * 0.5),
                top: Val::Px(board_top),
                ..default()
            },))
                .with_children(|board| classic_board(board, g, art, side));
            root.spawn((Node {
                position_type: PositionType::Absolute,
                left: Val::Px(pad),
                right: Val::Px(pad),
                justify_content: JustifyContent::Center,
                top: Val::Px(footer_top),
                height: Val::Px(44.),
                align_items: AlignItems::Center,
                column_gap: Val::Px(12.),
                ..row()
            },))
                .with_children(|hud| {
                    label(
                        hud,
                        art,
                        if g.over {
                            "棋盘已满".to_owned()
                        } else if g.won {
                            "已达 2048".to_owned()
                        } else {
                            format!("目标 {target}")
                        },
                        12.,
                        Color::srgb_u8(82, 50, 29),
                    );
                    if g.previous.is_some() {
                        button(
                            hud,
                            art,
                            "撤销",
                            Action::ClassicUndo,
                            76.,
                            44.,
                            Color::srgba(0.42, 0.26, 0.13, 0.76),
                            Color::srgb_u8(255, 244, 220),
                        );
                    }
                    button(
                        hud,
                        art,
                        "重开",
                        Action::ClassicReset,
                        76.,
                        44.,
                        Color::srgba(0.42, 0.26, 0.13, 0.76),
                        Color::srgb_u8(255, 244, 220),
                    );
                });
        });
}

fn classic_2048_portrait_board_side(width: f32, height: f32, top: f32, bottom: f32) -> f32 {
    (width * 0.92).min(height - top - bottom - 60.).max(1.)
}

fn classic_2048_portrait_board_top(height: f32, top: f32, bottom: f32, side: f32) -> f32 {
    top + ((height - top - bottom - side - 60.).max(0.) * 0.5)
}

fn classic_2048_landscape_board_side(width: f32, height: f32, pad: f32) -> f32 {
    (height * 0.70).min((width - pad * 2.) * 0.72).max(1.)
}

fn klotski_portrait_cell(width: f32, height: f32, pad: f32, header: f32, footer: f32) -> f32 {
    (width * 0.90 / 4.)
        .min((height - header - footer - pad * 3.) / 5.)
        .max(1.)
}

#[derive(Resource, Default)]
pub(super) struct ClassicSwipe {
    start: Option<(Option<u64>, Vec2)>,
}

#[derive(Component)]
pub(super) struct KlotskiBoard;

#[derive(Resource, Default)]
pub(super) struct KlotskiSwipe {
    start: Option<(Option<u64>, usize, Vec2)>,
}

fn klotski_swipe_move(delta: Vec2, tile_size: f32, scale: f32) -> Option<(i8, i8, usize)> {
    if delta.length() < (tile_size * 0.22).max(18. * scale) {
        return None;
    }
    let (dx, dy, distance) = if delta.x.abs() >= delta.y.abs() {
        (if delta.x > 0. { 1 } else { -1 }, 0, delta.x.abs())
    } else {
        (0, if delta.y > 0. { 1 } else { -1 }, delta.y.abs())
    };
    let steps = (distance / tile_size).round().clamp(1., 4.) as usize;
    Some((dx, dy, steps))
}

pub(super) fn klotski_swipe_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    boards: Query<(&ComputedNode, &GlobalTransform), With<KlotskiBoard>>,
    pieces: Query<(&ComputedNode, &GlobalTransform, &Action), With<Button>>,
    mut swipe: ResMut<KlotskiSwipe>,
    mut session: ResMut<Session>,
) {
    if session.mode != GameMode::Klotski || session.library_open || session.help_open {
        swipe.start = None;
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((board, _)) = boards.single() else {
        swipe.start = None;
        return;
    };
    let scale = window.scale_factor();
    if swipe.start.is_none() {
        let pressed = if let Some(touch) = touches.iter_just_pressed().next() {
            Some((Some(touch.id()), touch.position() * scale))
        } else if mouse.just_pressed(MouseButton::Left) {
            window.cursor_position().map(|point| (None, point * scale))
        } else {
            None
        };
        if let Some((pointer_id, point)) = pressed {
            let piece = pieces.iter().find_map(|(node, transform, action)| {
                let Action::KlotskiSelect(index) = action else {
                    return None;
                };
                let bounds =
                    Rect::from_center_size(transform.translation().truncate(), node.size());
                bounds.contains(point).then_some(*index)
            });
            if let Some(piece) = piece {
                swipe.start = Some((pointer_id, piece, point));
            }
        }
    }
    let Some((pointer_id, piece, start)) = swipe.start else {
        return;
    };
    if pointer_id.is_some()
        && touches
            .iter_just_canceled()
            .any(|touch| Some(touch.id()) == pointer_id)
    {
        swipe.start = None;
        return;
    }
    let end = if let Some(pointer_id) = pointer_id {
        touches
            .iter_just_released()
            .find(|touch| touch.id() == pointer_id)
            .map(|touch| touch.position() * scale)
    } else if mouse.just_released(MouseButton::Left) {
        window.cursor_position().map(|point| point * scale)
    } else {
        None
    };
    if let Some(end) = end {
        swipe.start = None;
        let delta = end - start;
        let tile_size = (board.size().x / 4. + board.size().y / 5.) * 0.5;
        let Some((dx, dy, steps)) = klotski_swipe_move(delta, tile_size, scale) else {
            return;
        };
        session.klotski.selected = piece;
        for _ in 0..steps {
            if !session.klotski.move_selected(dx, dy) {
                break;
            }
        }
        session.ui_dirty = true;
    } else if (pointer_id.is_some()
        && touches
            .iter_just_released()
            .any(|t| Some(t.id()) == pointer_id))
        || (pointer_id.is_none() && mouse.just_released(MouseButton::Left))
    {
        swipe.start = None;
    }
}

pub(super) fn classic_swipe_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    boards: Query<(&ComputedNode, &GlobalTransform), With<ClassicBoard>>,
    mut swipe: ResMut<ClassicSwipe>,
    mut s: ResMut<Session>,
) {
    if s.mode != GameMode::Classic2048 || s.library_open || s.help_open {
        swipe.start = None;
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((node, transform)) = boards.single() else {
        return;
    };
    let bounds = Rect::from_center_size(transform.translation().truncate(), node.size());
    let scale = window.scale_factor();
    if swipe.start.is_none() {
        if let Some(touch) = touches.iter_just_pressed().next() {
            let point = touch.position() * scale;
            if bounds.contains(point) {
                swipe.start = Some((Some(touch.id()), point));
            }
        } else if mouse.just_pressed(MouseButton::Left) {
            if let Some(point) = window.cursor_position().map(|p| p * scale) {
                if bounds.contains(point) {
                    swipe.start = Some((None, point));
                }
            }
        }
    }
    let Some((id, start)) = swipe.start else {
        return;
    };
    if id.is_some()
        && touches
            .iter_just_canceled()
            .any(|touch| Some(touch.id()) == id)
    {
        swipe.start = None;
        return;
    }
    let current = if let Some(id) = id {
        touches
            .iter()
            .find(|touch| touch.id() == id)
            .map(|touch| touch.position() * scale)
            .or_else(|| {
                touches
                    .iter_just_released()
                    .find(|touch| touch.id() == id)
                    .map(|touch| touch.position() * scale)
            })
    } else if mouse.pressed(MouseButton::Left) || mouse.just_released(MouseButton::Left) {
        window.cursor_position().map(|p| p * scale)
    } else {
        None
    };
    let released = if let Some(id) = id {
        touches.iter_just_released().any(|touch| touch.id() == id)
    } else {
        mouse.just_released(MouseButton::Left)
    };
    if let Some(end) = current {
        let delta = end - start;
        if delta.length() >= 28. * scale {
            swipe.start = None;
            let direction = if delta.x.abs() > delta.y.abs() {
                (if delta.x > 0. { 1 } else { -1 }, 0)
            } else {
                (0, if delta.y > 0. { 1 } else { -1 })
            };
            if s.classic_2048.move_board(direction.0, direction.1) {
                s.ui_dirty = true;
            }
            return;
        }
    }
    if released {
        swipe.start = None;
    }
}

fn klotski_piece(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    index: usize,
    piece: &KlotskiPiece,
    selected: bool,
    cell: f32,
) {
    let atlas = &art.storybook.klotski_animals;
    let color = if index == 0 {
        Color::srgb_u8(176, 82, 61)
    } else if index >= 6 {
        Color::srgb_u8(224, 196, 145)
    } else {
        Color::srgb_u8(207, 174, 121)
    };
    let tile_w = piece.w as f32 * cell - 8.;
    let tile_h = piece.h as f32 * cell - 8.;
    let sprite_side = tile_w.min(tile_h) * 0.92;
    let name_h = (cell * 0.24).clamp(16., 30.);
    let sprite_left = if tile_w > tile_h {
        4.
    } else {
        (tile_w - sprite_side) * 0.5
    };
    let sprite_top = if piece.h > piece.w {
        4.
    } else {
        (tile_h - sprite_side) * 0.5
    };
    parent
        .spawn((
            Button,
            ButtonTone(color),
            Action::KlotskiSelect(index),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(piece.x as f32 * cell + 4.),
                top: Val::Px(piece.y as f32 * cell + 4.),
                width: Val::Px(piece.w as f32 * cell - 8.),
                height: Val::Px(piece.h as f32 * cell - 8.),
                min_height: Val::Px(piece.h as f32 * cell - 8.),
                border: UiRect::all(Val::Px(if selected { 4. } else { 2. })),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(color),
            BorderColor(if selected {
                Color::srgb(1.0, 0.76, 0.30)
            } else {
                Color::srgb_u8(119, 79, 45)
            }),
            BorderRadius::all(Val::Px(10.)),
        ))
        .with_children(|tile| {
            tile.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(sprite_left),
                    top: Val::Px(sprite_top),
                    width: Val::Px(sprite_side),
                    height: Val::Px(sprite_side),
                    ..default()
                },
                ImageNode {
                    image: atlas.clone(),
                    rect: Some(klotski_animal_source(if piece.label == "兵" {
                        6
                    } else {
                        index
                    })),
                    ..default()
                },
            ));
            let (label_left, label_width) = if tile_w > tile_h {
                (sprite_side + 4., (tile_w - sprite_side - 8.).max(0.))
            } else {
                (0., tile_w)
            };
            tile.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(label_left),
                    bottom: Val::Px(0.),
                    width: Val::Px(label_width),
                    height: Val::Px(name_h),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(1., 0.94, 0.78, 0.88)),
                BorderRadius::all(Val::Px(5.)),
            ))
            .with_children(|name| {
                name.spawn((
                    Text::new(piece.label),
                    TextFont {
                        font: art.font.clone(),
                        font_size: (cell * 0.20).clamp(11., 24.),
                        ..default()
                    },
                    TextColor(Color::srgb(0.31, 0.19, 0.10)),
                    TextLayout::new_with_justify(JustifyText::Center),
                ));
            });
        });
}

fn klotski_exit(board: &mut ChildSpawnerCommands, art: &Art, cell: f32) {
    board
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(cell),
                top: Val::Px(cell * 5. - 4.),
                width: Val::Px(cell * 2. - 6.),
                height: Val::Px(20.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb_u8(225, 198, 151)),
            BorderRadius::bottom(Val::Px(5.)),
            bevy::ui::FocusPolicy::Pass,
        ))
        .with_children(|exit| label(exit, art, "出口", 13., Color::srgb_u8(82, 50, 29)));
}

pub(super) fn klotski_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    viewport_width: f32,
    viewport_height: f32,
) {
    super::warm_puzzle_ui::klotski_ui(commands, s, art, viewport_width, viewport_height);
}

#[allow(dead_code)]
fn _legacy_klotski_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    viewport_width: f32,
    viewport_height: f32,
) {
    let g = &s.klotski;
    let compact = viewport_width <= viewport_height;
    if compact {
        klotski_portrait_fullscreen(commands, s, art, viewport_width, viewport_height);
        return;
    }
    if viewport_width >= viewport_height * 1.01 && viewport_height >= 680. {
        klotski_landscape_fullscreen(commands, s, art, viewport_width, viewport_height);
        return;
    }
    let short_landscape = !compact && viewport_height < 680.;
    let compact_panel = compact || short_landscape;
    let portrait_min_cell = if viewport_height < 220. {
        2.
    } else if viewport_height < 280. {
        4.
    } else if viewport_height < 320. {
        8.
    } else if viewport_height < 400. {
        28.
    } else if viewport_height < 720. {
        36.
    } else {
        58.
    };
    let cell = if short_landscape {
        // The compact page has 8px horizontal page insets, a 20px board/panel
        // gap, and enough side-panel width for two 44px touch keys per row.
        // Reserve 70px vertically so the 4×5 board can use the remaining height.
        ((viewport_height - 110.).max(120.) / 5.)
            .min(((viewport_width - 129.).max(96.)) / 4.)
            .clamp(24., 148.)
    } else if viewport_width > viewport_height {
        ((viewport_height - 130.).min((viewport_width - 280.) * 0.8) / 5.).max(54.)
    } else {
        ((viewport_width - 52.) / 4.)
            // Mobile controls are reduced to a single 44px direction row;
            // give the recovered height to the full 4×5 playfield.
            .min((viewport_height - 210.) / 5.)
            .max(portrait_min_cell)
    };
    let board_width = cell * 4.;
    let board_height = cell * 5.;
    let panel_padding = if compact { 8. } else { 0. };
    let panel_width = if compact {
        (viewport_width - 40.).min(460.).max(120.)
    } else if short_landscape {
        (viewport_width - board_width - 36.).clamp(84., 230.)
    } else {
        230.
    };
    let tiny_panel = panel_width < 180.;
    designed_page(
        commands,
        art,
        "华容道",
        if short_landscape {
            "方向移动"
        } else {
            "移开棋子，为曹操打开出口"
        },
        Action::KlotskiReset,
        Color::srgb(0.91, 0.88, 0.80),
        Color::srgb(0.28, 0.25, 0.20),
        Color::srgb(0.94, 0.89, 0.77),
        Color::srgb(0.78, 0.73, 0.62),
        Some(&art.klotski_landscape_backdrop),
        !compact,
        viewport_width,
        viewport_height,
        |root| {
            // Keep the board above the keypad while anchoring the controls to
            // the bottom edge on portrait phones, matching the approved v9.
            root.spawn(Node {
                flex_direction: if compact {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                column_gap: Val::Px(20.),
                row_gap: Val::Px(14.),
                align_items: AlignItems::Center,
                ..row()
            })
            .with_children(|layout| {
                layout
                    .spawn((
                        KlotskiBoard,
                        Node {
                            width: Val::Px(board_width),
                            height: Val::Px(board_height),
                            position_type: PositionType::Relative,
                            border: UiRect::all(Val::Px(5.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.90, 0.87, 0.78)),
                        BorderColor(Color::srgb(0.45, 0.39, 0.30)),
                        BorderRadius::all(Val::Px(10.)),
                    ))
                    .with_children(|board| {
                        klotski_exit(board, art, cell);
                        for (i, piece) in g.pieces.iter().enumerate() {
                            klotski_piece(board, art, i, piece, i == g.selected, cell);
                        }
                    });
                layout
                    .spawn((
                        Node {
                            width: Val::Px(panel_width),
                            min_height: Val::Px(if compact_panel { 128. } else { 390. }),
                            padding: UiRect::all(Val::Px(panel_padding)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(if compact_panel { 4. } else { 14. }),
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.)),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        BorderColor(Color::NONE),
                        BorderRadius::all(Val::Px(0.)),
                    ))
                    .with_children(|panel| {
                        panel
                            .spawn(Node {
                                width: Val::Percent(100.),
                                flex_direction: FlexDirection::Row,
                                column_gap: Val::Px(4.),
                                justify_content: JustifyContent::Center,
                                ..default()
                            })
                            .with_children(|tabs| {
                                for (i, title) in ["练习", "经典", "步数"].into_iter().enumerate()
                                {
                                    tabs.spawn((
                                        Button,
                                        Action::KlotskiVariant(i as u8),
                                        Node {
                                            width: Val::Px(
                                                ((panel_width - panel_padding * 2. - 8.) / 3.)
                                                    .max(22.),
                                            ),
                                            height: Val::Px(if compact_panel { 30. } else { 34. }),
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            ..default()
                                        },
                                        BackgroundColor(if g.variant as usize == i {
                                            Color::srgb(0.62, 0.35, 0.22)
                                        } else {
                                            Color::srgb(0.84, 0.79, 0.69)
                                        }),
                                        BorderRadius::all(Val::Px(8.)),
                                    ))
                                    .with_children(|button| {
                                        label(
                                            button,
                                            art,
                                            if tiny_panel {
                                                ["练", "经", "步"][i]
                                            } else {
                                                title
                                            },
                                            if compact_panel { 11. } else { 13. },
                                            Color::srgb(0.22, 0.20, 0.17),
                                        )
                                    });
                                }
                            });
                        if !compact_panel {
                            label(
                                panel,
                                art,
                                if g.variant == 0 {
                                    "三块练习 · 先移动曹操"
                                } else if g.variant == 1 {
                                    "经典布局 · 让出下方出口"
                                } else {
                                    "步数挑战 · 目标 130 步内出阵"
                                },
                                14.,
                                Color::srgb(0.50, 0.43, 0.34),
                            );
                        }
                        label(
                            panel,
                            art,
                            if g.won {
                                if g.variant == 2 && g.moves <= 130 {
                                    format!("{} 步 · 挑战达成！", g.moves)
                                } else {
                                    format!("{} 步 · 成功出阵！", g.moves)
                                }
                            } else if compact_panel {
                                format!(
                                    "{} 步 · {} · 最佳 {}",
                                    g.moves,
                                    g.pieces[g.selected].label,
                                    g.best_moves[g.variant as usize]
                                        .map_or("—".to_owned(), |best| format!("{best}"))
                                )
                            } else {
                                format!(
                                    "已移动 {} 步 · 当前：{}",
                                    g.moves, g.pieces[g.selected].label
                                )
                            },
                            if tiny_panel {
                                11.
                            } else if compact_panel {
                                14.
                            } else {
                                19.
                            },
                            Color::srgb(0.37, 0.31, 0.25),
                        );
                        if compact_panel {
                            let key_background = Color::srgb(0.86, 0.83, 0.74);
                            let key_foreground = Color::srgb(0.30, 0.33, 0.26);
                            if tiny_panel {
                                let key_width =
                                    ((panel_width - panel_padding * 2. - 5.) / 2.).max(44.);
                                for action_pair in [
                                    [
                                        (Action::KlotskiMove(-1, 0), "←"),
                                        (Action::KlotskiMove(0, -1), "↑"),
                                    ],
                                    [
                                        (Action::KlotskiMove(0, 1), "↓"),
                                        (Action::KlotskiMove(1, 0), "→"),
                                    ],
                                ] {
                                    panel
                                        .spawn(Node {
                                            column_gap: Val::Px(5.),
                                            justify_content: JustifyContent::Center,
                                            ..row()
                                        })
                                        .with_children(|keys| {
                                            for (action, icon) in action_pair {
                                                button(
                                                    keys,
                                                    art,
                                                    icon,
                                                    action,
                                                    key_width,
                                                    44.,
                                                    key_background,
                                                    key_foreground,
                                                );
                                            }
                                        });
                                }
                            } else {
                                let key_width =
                                    ((panel_width - panel_padding * 2. - 15.) / 4.).clamp(26., 52.);
                                panel
                                    .spawn(Node {
                                        column_gap: Val::Px(5.),
                                        justify_content: JustifyContent::Center,
                                        ..row()
                                    })
                                    .with_children(|keys| {
                                        for (action, icon) in [
                                            (Action::KlotskiMove(-1, 0), "←"),
                                            (Action::KlotskiMove(0, -1), "↑"),
                                            (Action::KlotskiMove(0, 1), "↓"),
                                            (Action::KlotskiMove(1, 0), "→"),
                                        ] {
                                            button(
                                                keys,
                                                art,
                                                icon,
                                                action,
                                                key_width,
                                                44.,
                                                key_background,
                                                key_foreground,
                                            );
                                        }
                                    });
                            }
                        } else {
                            label(
                                panel,
                                art,
                                match g.best_moves[g.variant as usize] {
                                    Some(best) if g.variant == 2 => {
                                        format!("最佳挑战：{best} 步 · 60 步内")
                                    }
                                    Some(best) => format!("最佳成绩：{best} 步"),
                                    None => "最佳成绩：尚未通关".to_owned(),
                                },
                                if short_landscape { 12. } else { 15. },
                                Color::srgb(0.43, 0.37, 0.28),
                            );
                            panel.spawn((
                                Node {
                                    height: Val::Px(1.),
                                    width: Val::Percent(100.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.83, 0.78, 0.67)),
                            ));
                            label(
                                panel,
                                art,
                                "点选棋子，再按方向移动",
                                if short_landscape { 11. } else { 13. },
                                Color::srgb(0.50, 0.45, 0.37),
                            );
                            themed_dpad(
                                panel,
                                art,
                                Action::KlotskiMove(0, -1),
                                Action::KlotskiMove(0, 1),
                                Action::KlotskiMove(-1, 0),
                                Action::KlotskiMove(1, 0),
                                Color::srgb(0.86, 0.83, 0.74),
                                Color::srgb(0.30, 0.33, 0.26),
                            );
                        }
                    });
            });
        },
    );
}

fn klotski_landscape_fullscreen(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let g = &s.klotski;
    let pad = (height * 0.025).clamp(8., 20.);
    let header_h = (height * 0.07).clamp(38., 58.);
    let footer_h = (height * 0.11).clamp(84., 100.);
    let cell = ((height - header_h - footer_h - pad * 3.) / 5.)
        .min((width * 0.78) / 4.)
        .max(1.);
    let board_w = cell * 4.;
    let board_h = cell * 5.;
    let board_x = (width - board_w) * 0.5;
    let board_y = header_h + (height - header_h - footer_h - board_h) * 0.5;
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(76, 57, 42)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                ImageNode {
                    rect: Some(Rect::new(0., 0., 1672., 941.)),
                    image_mode: NodeImageMode::Stretch,
                    ..ImageNode::new(art.klotski_landscape_backdrop.clone())
                },
            ));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.15, 0.09, 0.04, 0.32)),
            ));
            root.spawn((Node {
                position_type: PositionType::Absolute,
                left: Val::Px(pad),
                right: Val::Px(pad),
                top: Val::Px(4.),
                height: Val::Px(header_h - 4.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(8.),
                ..row()
            },))
                .with_children(|hud| {
                    button(
                        hud,
                        art,
                        "‹",
                        Action::Library,
                        44.,
                        40.,
                        Color::srgba(0.12, 0.08, 0.05, 0.36),
                        Color::WHITE,
                    );
                    label(
                        hud,
                        art,
                        format!("华容道 · {}步", g.moves),
                        18.,
                        Color::WHITE,
                    );
                    label(
                        hud,
                        art,
                        ["三块练习", "经典布局", "60步挑战"][g.variant as usize],
                        15.,
                        Color::srgb(1., 0.84, 0.56),
                    );
                    button(
                        hud,
                        art,
                        "重置",
                        Action::KlotskiReset,
                        58.,
                        40.,
                        Color::srgba(0.12, 0.08, 0.05, 0.36),
                        Color::WHITE,
                    );
                });
            root.spawn((Node {
                position_type: PositionType::Absolute,
                left: Val::Px(board_x),
                top: Val::Px(board_y),
                ..default()
            },))
                .with_children(|layout| {
                    layout
                        .spawn((
                            KlotskiBoard,
                            Node {
                                width: Val::Px(board_w),
                                height: Val::Px(board_h),
                                position_type: PositionType::Relative,
                                border: UiRect::all(Val::Px(3.)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb_u8(47, 33, 23)),
                            BorderColor(Color::srgb_u8(173, 133, 85)),
                            BorderRadius::all(Val::Px(7.)),
                        ))
                        .with_children(|board| {
                            klotski_exit(board, art, cell);
                            for (i, piece) in g.pieces.iter().enumerate() {
                                klotski_piece(board, art, i, piece, i == g.selected, cell);
                            }
                        });
                });
            root.spawn((Node {
                position_type: PositionType::Absolute,
                left: Val::Px(pad),
                right: Val::Px(pad),
                bottom: Val::Px(4.),
                height: Val::Px(footer_h - 4.),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                row_gap: Val::Px(4.),
                ..default()
            },))
                .with_children(|footer| {
                    footer
                        .spawn(Node {
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(6.),
                            ..row()
                        })
                        .with_children(|modes| {
                            for (i, title) in
                                ["三块练习", "经典布局", "60步挑战"].into_iter().enumerate()
                            {
                                button(
                                    modes,
                                    art,
                                    title,
                                    Action::KlotskiVariant(i as u8),
                                    (width * 0.12).clamp(86., 150.),
                                    34.,
                                    if g.variant as usize == i {
                                        Color::srgb_u8(187, 92, 62)
                                    } else {
                                        Color::srgba(0.12, 0.08, 0.05, 0.36)
                                    },
                                    Color::WHITE,
                                );
                            }
                        });
                    footer
                        .spawn(Node {
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(6.),
                            ..row()
                        })
                        .with_children(|keys| {
                            for (action, icon) in [
                                (Action::KlotskiMove(-1, 0), "←"),
                                (Action::KlotskiMove(0, -1), "↑"),
                                (Action::KlotskiMove(0, 1), "↓"),
                                (Action::KlotskiMove(1, 0), "→"),
                            ] {
                                button(
                                    keys,
                                    art,
                                    icon,
                                    action,
                                    46.,
                                    40.,
                                    Color::srgba(0.12, 0.08, 0.05, 0.36),
                                    Color::WHITE,
                                );
                            }
                        });
                });
            if g.won {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(board_x),
                        top: Val::Px(board_y + board_h * 0.46),
                        width: Val::Px(board_w),
                        height: Val::Px((cell * 0.5).max(44.)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.10, 0.34, 0.21, 0.86)),
                ))
                .with_children(|message| {
                    label(
                        message,
                        art,
                        format!("成功出阵 · {}步", g.moves),
                        18.,
                        Color::WHITE,
                    );
                });
            }
        });
}

fn klotski_portrait_fullscreen(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let g = &s.klotski;
    let pad = (width * 0.04).clamp(10., 22.);
    let header_h = (height * 0.12).clamp(38., 62.);
    // The mode row, selected-piece status, and 42px d-pad need about 104px;
    // a 144px fixed cap left needless empty footer space and reduced the board
    // on short portrait windows.
    let footer_h = (height * 0.16).clamp(104., 128.);
    let cell = klotski_portrait_cell(width, height, pad, header_h, footer_h);
    let board_w = cell * 4.;
    let board_h = cell * 5.;
    let board_x = (width - board_w) * 0.5;
    let board_y = header_h + (height - header_h - footer_h - board_h) * 0.5;
    // Keep the low-detail courtyard wall behind the board at its source
    // aspect ratio instead of stretching a landscape crop into portrait.
    let backdrop_crop_width = (941. * width / height.max(1.)).clamp(1., 941.);
    let backdrop_crop_left = (1672. - backdrop_crop_width) * 0.5;
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(76, 57, 42)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                ImageNode {
                    rect: Some(Rect::new(
                        backdrop_crop_left,
                        0.,
                        backdrop_crop_left + backdrop_crop_width,
                        941.,
                    )),
                    image_mode: NodeImageMode::Stretch,
                    ..ImageNode::new(art.klotski_landscape_backdrop.clone())
                },
            ));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.15, 0.09, 0.04, 0.47)),
            ));
            root.spawn((Node {
                position_type: PositionType::Absolute,
                left: Val::Px(pad),
                right: Val::Px(pad),
                top: Val::Px(8.),
                height: Val::Px(header_h - 8.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(4.),
                ..row()
            },))
                .with_children(|hud| {
                    button(
                        hud,
                        art,
                        "‹",
                        Action::Library,
                        44.,
                        44.,
                        Color::srgba(0.12, 0.08, 0.05, 0.42),
                        Color::WHITE,
                    );
                    label(
                        hud,
                        art,
                        format!("华容道 · {}步", g.moves),
                        15.,
                        Color::WHITE,
                    );
                    button(
                        hud,
                        art,
                        "重置",
                        Action::KlotskiReset,
                        50.,
                        40.,
                        Color::srgba(0.12, 0.08, 0.05, 0.42),
                        Color::WHITE,
                    );
                });
            root.spawn((Node {
                position_type: PositionType::Absolute,
                left: Val::Px(board_x),
                top: Val::Px(board_y),
                ..default()
            },))
                .with_children(|layout| {
                    layout
                        .spawn((
                            KlotskiBoard,
                            Node {
                                width: Val::Px(board_w),
                                height: Val::Px(board_h),
                                position_type: PositionType::Relative,
                                border: UiRect::all(Val::Px(3.)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb_u8(47, 33, 23)),
                            BorderColor(Color::srgb_u8(173, 133, 85)),
                            BorderRadius::all(Val::Px(7.)),
                        ))
                        .with_children(|board| {
                            klotski_exit(board, art, cell);
                            for (i, piece) in g.pieces.iter().enumerate() {
                                klotski_piece(board, art, i, piece, i == g.selected, cell);
                            }
                        });
                });
            root.spawn((Node {
                position_type: PositionType::Absolute,
                left: Val::Px(pad),
                right: Val::Px(pad),
                bottom: Val::Px(8.),
                height: Val::Px(footer_h),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                row_gap: Val::Px(5.),
                ..default()
            },))
                .with_children(|footer| {
                    footer
                        .spawn(Node {
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(5.),
                            ..row()
                        })
                        .with_children(|modes| {
                            for (i, title) in ["练习", "经典", "步数"].into_iter().enumerate()
                            {
                                button(
                                    modes,
                                    art,
                                    title,
                                    Action::KlotskiVariant(i as u8),
                                    ((width - pad * 2. - 10.) / 3.).max(44.),
                                    32.,
                                    if g.variant as usize == i {
                                        Color::srgb_u8(187, 92, 62)
                                    } else {
                                        Color::srgba(0.12, 0.08, 0.05, 0.40)
                                    },
                                    Color::WHITE,
                                );
                            }
                        });
                    label(
                        footer,
                        art,
                        if g.won {
                            format!("{}步 · 成功出阵！", g.moves)
                        } else {
                            format!(
                                "{} · 最佳 {}",
                                g.pieces[g.selected].label,
                                g.best_moves[g.variant as usize]
                                    .map_or("—".to_owned(), |best| best.to_string())
                            )
                        },
                        12.,
                        Color::WHITE,
                    );
                    footer
                        .spawn(Node {
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(4.),
                            ..row()
                        })
                        .with_children(|keys| {
                            for (action, icon) in [
                                (Action::KlotskiMove(-1, 0), "←"),
                                (Action::KlotskiMove(0, -1), "↑"),
                                (Action::KlotskiMove(0, 1), "↓"),
                                (Action::KlotskiMove(1, 0), "→"),
                            ] {
                                button(
                                    keys,
                                    art,
                                    icon,
                                    action,
                                    ((width - pad * 2. - 12.) / 4.).clamp(44., 88.),
                                    42.,
                                    Color::srgba(0.12, 0.08, 0.05, 0.40),
                                    Color::WHITE,
                                );
                            }
                        });
                });
        });
}

fn themed_dpad(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    up: Action,
    down: Action,
    left: Action,
    right: Action,
    background: Color,
    foreground: Color,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(5.),
            ..default()
        })
        .with_children(|pad| {
            button(pad, art, "↑", up, 58., 42., background, foreground);
            pad.spawn(Node {
                column_gap: Val::Px(5.),
                ..row()
            })
            .with_children(|line| {
                button(line, art, "←", left, 58., 42., background, foreground);
                button(line, art, "↓", down, 58., 42., background, foreground);
                button(line, art, "→", right, 58., 42., background, foreground);
            });
        });
}

pub(super) fn sudoku_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    viewport_width: f32,
    viewport_height: f32,
) {
    super::warm_puzzle_ui::sudoku_ui(commands, s, art, viewport_width, viewport_height);
}

#[allow(dead_code)]
fn _legacy_sudoku_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    viewport_width: f32,
    viewport_height: f32,
) {
    let g = &s.sudoku;
    let size = g.size;
    let (box_rows, box_cols) = SudokuGame::box_dimensions(size);
    let compact = viewport_width <= viewport_height;
    let short_portrait = compact && viewport_height < 820.;
    let micro_portrait = short_portrait && viewport_height < 440.;
    let short_landscape = !compact && viewport_height < 680.;
    let micro_board_min =
        (8. + (size - 1) as f32 * 2. + (size / box_cols - 1) as f32 * 4. + size as f32)
            .min((viewport_width - 34.).max(1.));
    let panel_width = if short_landscape {
        (viewport_width * 0.34).clamp(144., 188.)
    } else {
        188.
    };
    let panel_padding = if compact { 10. } else { 0. };
    let digit_columns = if panel_width >= 190. { 5. } else { 4. };
    let portrait_digit_width = ((viewport_width - 36. - 2. * 10. - 12.) / 3.).clamp(36., 112.);
    let mode_button_width = if !compact {
        ((panel_width - panel_padding * 2. - 10.) / 3.).max(34.)
    } else if micro_portrait {
        ((viewport_width - 36. - 8. - 10.) / 3.).clamp(24., 70.)
    } else {
        70.
    };
    let difficulty_button_width = if compact {
        ((viewport_width - 36. - panel_padding * 2. - 5.) * 0.5).clamp(48., 100.)
    } else {
        ((panel_width - panel_padding * 2. - 5.) * 0.5).clamp(48., 96.)
    };
    // The page has 8px side padding, an 18px board/panel gap and a 34px
    // board frame. Reserve those real dimensions so the 9×9 board can use
    // every remaining pixel without pushing the side controls off-screen.
    let board_side = if viewport_width > viewport_height {
        sudoku_landscape_board_side(
            viewport_width,
            viewport_height,
            panel_width,
            short_landscape,
        )
    } else {
        (viewport_width * 0.92)
            .min((viewport_width - if viewport_width < 540. { 16. } else { 44. }).max(1.))
            // Reserve real space for the portrait controls instead of
            // forcing a 300px board on short screens and clipping the footer.
            // Normal phone controls need about 416px including the page
            // header and gaps. Short portrait controls below are compacted to
            // a 362px total reserve before the board is sized.
            .min(
                viewport_height
                    - if micro_portrait {
                        239.
                    } else if short_portrait {
                        362.
                    } else {
                        416.
                    },
            )
            .max(if micro_portrait {
                micro_board_min
            } else if short_portrait {
                if viewport_height < 440. {
                    36.
                } else if viewport_height < 520. {
                    80.
                } else {
                    120.
                }
            } else if viewport_height < 720. {
                120.
            } else {
                300.
            })
    };
    let tile = (board_side - 8. - (size - 1) as f32 * 2. - (size / box_cols - 1) as f32 * 4.)
        / size as f32;
    let status = if g.note_mode {
        format!("笔记模式 · {}", g.progress_label())
    } else {
        g.progress_label()
    };
    designed_page(
        commands,
        art,
        "数独乐园",
        if short_landscape {
            "静心推理"
        } else {
            "静下心来，享受数字推理"
        },
        Action::SudokuReset,
        // Match the approved warm-paper and ink direction from revision v8.
        Color::srgb(0.91, 0.84, 0.73),
        Color::srgb(0.96, 0.91, 0.82),
        Color::srgb(0.20, 0.11, 0.07),
        Color::srgb(0.43, 0.29, 0.20),
        Some(&art.sudoku_washi_backdrop),
        !compact,
        viewport_width,
        viewport_height,
        |root| {
            root.spawn(Node {
                width: Val::Percent(100.),
                flex_direction: if compact {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                flex_grow: if compact { 1. } else { 0. },
                flex_shrink: 1.,
                justify_content: if compact {
                    JustifyContent::SpaceBetween
                } else {
                    JustifyContent::FlexStart
                },
                column_gap: Val::Px(18.),
                row_gap: Val::Px(if micro_portrait {
                    2.
                } else if compact {
                    8.
                } else {
                    12.
                }),
                align_items: AlignItems::Center,
                ..row()
            })
            .with_children(|layout| {
                layout
                    .spawn((
                        Node {
                            width: Val::Px(board_side),
                            height: Val::Px(board_side),
                            padding: UiRect::all(Val::Px(4.)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(2.),
                            border: UiRect::all(Val::Px(2.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.25, 0.15, 0.10)),
                        BorderColor(Color::srgb(0.25, 0.15, 0.10)),
                        BorderRadius::all(Val::Px(5.)),
                    ))
                    .with_children(|board| {
                        for y in 0..size {
                            board
                                .spawn(Node {
                                    height: Val::Px(tile),
                                    column_gap: Val::Px(2.),
                                    margin: UiRect::bottom(Val::Px(
                                        if (y + 1) % box_rows == 0 && y + 1 < size {
                                            4.
                                        } else {
                                            0.
                                        },
                                    )),
                                    ..row()
                                })
                                .with_children(|line| {
                                    for x in 0..size {
                                        let index = y * size + x;
                                        let value = g.cells[index];
                                        let related = g.selected.is_some_and(|selected| {
                                            let sx = selected % size;
                                            let sy = selected / size;
                                            sx == x
                                                || sy == y
                                                || (sx / box_cols == x / box_cols
                                                    && sy / box_rows == y / box_rows)
                                        });
                                        let background = if g.selected == Some(index) {
                                            Color::srgb(0.80, 0.87, 0.70)
                                        } else if related {
                                            Color::srgb(0.91, 0.85, 0.74)
                                        } else if g.is_given(index) {
                                            Color::srgb(0.96, 0.91, 0.82)
                                        } else {
                                            Color::srgb(0.99, 0.95, 0.87)
                                        };
                                        line.spawn((
                                            Button,
                                            ButtonTone(background),
                                            Action::SudokuSelect(index),
                                            Node {
                                                width: Val::Px(tile),
                                                height: Val::Px(tile),
                                                margin: UiRect::right(Val::Px(
                                                    if (x + 1) % box_cols == 0 && x + 1 < size {
                                                        4.
                                                    } else {
                                                        0.
                                                    },
                                                )),
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                border: UiRect::all(Val::Px(
                                                    if g.selected == Some(index) { 2. } else { 0. },
                                                )),
                                                ..default()
                                            },
                                            BackgroundColor(background),
                                            BorderColor(if g.selected == Some(index) {
                                                Color::srgb(0.48, 0.25, 0.13)
                                            } else {
                                                Color::srgb(0.63, 0.49, 0.35)
                                            }),
                                            BorderRadius::all(Val::Px(if size == 4 {
                                                7.
                                            } else {
                                                3.
                                            })),
                                        ))
                                        .with_children(
                                            |cell| {
                                                if value != 0 {
                                                    let color = if g.is_given(index) {
                                                        Color::srgb(0.16, 0.09, 0.06)
                                                    } else {
                                                        Color::srgb(0.44, 0.27, 0.17)
                                                    };
                                                    label(
                                                        cell,
                                                        art,
                                                        value.to_string(),
                                                        (tile * 0.68).clamp(
                                                            if micro_portrait {
                                                                (tile * 0.5).max(1.)
                                                            } else if short_landscape
                                                                || short_portrait
                                                            {
                                                                9.
                                                            } else {
                                                                20.
                                                            },
                                                            62.,
                                                        ),
                                                        color,
                                                    );
                                                } else if g.notes[index] != 0 {
                                                    cell.spawn(Node {
                                                        width: Val::Px(tile - 6.),
                                                        height: Val::Px(tile - 6.),
                                                        padding: UiRect::all(Val::Px(1.)),
                                                        flex_wrap: FlexWrap::Wrap,
                                                        align_content: AlignContent::Center,
                                                        ..default()
                                                    })
                                                    .with_children(|grid| {
                                                        for candidate in 1..=size as u8 {
                                                            if g.notes[index]
                                                                & (1 << (candidate - 1))
                                                                != 0
                                                            {
                                                                grid.spawn(Node {
                                                                    width: Val::Percent(33.3),
                                                                    height: Val::Percent(33.3),
                                                                    align_items: AlignItems::Center,
                                                                    justify_content:
                                                                        JustifyContent::Center,
                                                                    ..default()
                                                                })
                                                                .with_children(|mark| {
                                                                    label(
                                                                        mark,
                                                                        art,
                                                                        candidate.to_string(),
                                                                        (tile * 0.19).max(
                                                                            if micro_portrait {
                                                                                1.
                                                                            } else {
                                                                                8.
                                                                            },
                                                                        ),
                                                                        Color::srgb(
                                                                            0.38, 0.51, 0.59,
                                                                        ),
                                                                    )
                                                                });
                                                            }
                                                        }
                                                    });
                                                }
                                            },
                                        );
                                    }
                                });
                        }
                    });
                layout
                    .spawn((
                        Node {
                            width: Val::Px(if compact {
                                (viewport_width - 36.).max(1.)
                            } else {
                                panel_width
                            }),
                            min_height: Val::Px(if compact {
                                if micro_portrait { 0. } else { 220. }
                            } else if short_landscape {
                                (viewport_height - 90.).clamp(150., 280.)
                            } else {
                                0.
                            }),
                            padding: UiRect::all(Val::Px(if micro_portrait {
                                4.
                            } else {
                                panel_padding
                            })),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(if micro_portrait {
                                2.
                            } else if short_landscape {
                                5.
                            } else if short_portrait {
                                4.
                            } else if compact {
                                7.
                            } else {
                                12.
                            }),
                            border: UiRect::all(Val::Px(1.)),
                            ..default()
                        },
                        BackgroundColor(if compact {
                            Color::srgba(0.96, 0.91, 0.82, 0.68)
                        } else {
                            Color::NONE
                        }),
                        BorderColor(if compact {
                            Color::srgba(0.57, 0.39, 0.27, 0.34)
                        } else {
                            Color::NONE
                        }),
                        BorderRadius::all(Val::Px(if compact { 6. } else { 0. })),
                    ))
                    .with_children(|panel| {
                        panel
                            .spawn(Node {
                                justify_content: JustifyContent::SpaceBetween,
                                column_gap: Val::Px(5.),
                                flex_wrap: FlexWrap::Wrap,
                                row_gap: Val::Px(5.),
                                ..row()
                            })
                            .with_children(|modes| {
                                button(
                                    modes,
                                    art,
                                    "4×4",
                                    Action::SudokuSize(4),
                                    mode_button_width,
                                    if micro_portrait {
                                        22.
                                    } else if short_landscape {
                                        32.
                                    } else if short_portrait {
                                        30.
                                    } else {
                                        36.
                                    },
                                    if size == 4 {
                                        Color::srgb(0.42, 0.24, 0.14)
                                    } else {
                                        Color::srgb(0.93, 0.84, 0.70)
                                    },
                                    if size == 4 {
                                        Color::srgb(0.99, 0.95, 0.86)
                                    } else {
                                        Color::srgb(0.27, 0.15, 0.09)
                                    },
                                );
                                button(
                                    modes,
                                    art,
                                    "6×6",
                                    Action::SudokuSize(6),
                                    mode_button_width,
                                    if micro_portrait {
                                        22.
                                    } else if short_landscape {
                                        32.
                                    } else {
                                        36.
                                    },
                                    if size == 6 {
                                        Color::srgb(0.42, 0.24, 0.14)
                                    } else {
                                        Color::srgb(0.93, 0.84, 0.70)
                                    },
                                    if size == 6 {
                                        Color::srgb(0.99, 0.95, 0.86)
                                    } else {
                                        Color::srgb(0.27, 0.15, 0.09)
                                    },
                                );
                                button(
                                    modes,
                                    art,
                                    "9×9",
                                    Action::SudokuSize(9),
                                    mode_button_width,
                                    if micro_portrait {
                                        22.
                                    } else if short_landscape {
                                        32.
                                    } else {
                                        36.
                                    },
                                    if size == 9 {
                                        Color::srgb(0.42, 0.24, 0.14)
                                    } else {
                                        Color::srgb(0.93, 0.84, 0.70)
                                    },
                                    if size == 9 {
                                        Color::srgb(0.99, 0.95, 0.86)
                                    } else {
                                        Color::srgb(0.27, 0.15, 0.09)
                                    },
                                );
                                if size == 6 {
                                    for (difficulty, title) in [
                                        (SudokuDifficulty::Medium, "中级"),
                                        (SudokuDifficulty::Advanced, "高级"),
                                    ] {
                                        button(
                                            modes,
                                            art,
                                            title,
                                            Action::SudokuDifficulty(difficulty),
                                            difficulty_button_width,
                                            if micro_portrait {
                                                22.
                                            } else if short_landscape || short_portrait {
                                                28.
                                            } else {
                                                32.
                                            },
                                            if g.difficulty == difficulty {
                                                Color::srgb(0.42, 0.24, 0.14)
                                            } else {
                                                Color::srgb(0.93, 0.84, 0.70)
                                            },
                                            if g.difficulty == difficulty {
                                                Color::srgb(0.99, 0.95, 0.86)
                                            } else {
                                                Color::srgb(0.27, 0.15, 0.09)
                                            },
                                        );
                                    }
                                }
                            });
                        label(
                            panel,
                            art,
                            status,
                            if micro_portrait {
                                10.
                            } else if short_landscape {
                                12.
                            } else {
                                14.
                            },
                            if g.failed {
                                Color::srgb(0.68, 0.35, 0.30)
                            } else {
                                Color::srgb(0.35, 0.22, 0.14)
                            },
                        );
                        panel.spawn((
                            Node {
                                height: Val::Px(if micro_portrait {
                                    2.
                                } else if short_landscape {
                                    3.
                                } else {
                                    4.
                                }),
                                width: Val::Percent(100.),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.62, 0.45, 0.31)),
                            BorderRadius::all(Val::Px(2.)),
                        ));
                        if compact {
                            let digits_per_row = if size == 4 { 2_u8 } else { 3_u8 };
                            let key_width = if micro_portrait {
                                ((viewport_width - 36. - 12. - (digits_per_row as f32 - 1.) * 2.)
                                    / digits_per_row as f32)
                                    .clamp(22., 76.)
                            } else if size == 4 {
                                ((viewport_width - 36. - 20. - 6.) / 2.).clamp(36., 112.)
                            } else {
                                portrait_digit_width
                            };
                            for first in (1..=size as u8).step_by(digits_per_row as usize) {
                                panel
                                    .spawn(Node {
                                        width: Val::Percent(100.),
                                        justify_content: JustifyContent::Center,
                                        column_gap: Val::Px(6.),
                                        ..row()
                                    })
                                    .with_children(|keys| {
                                        for value in
                                            first..=(first + digits_per_row - 1).min(size as u8)
                                        {
                                            button(
                                                keys,
                                                art,
                                                value.to_string(),
                                                Action::SudokuDigit(value),
                                                key_width,
                                                if micro_portrait {
                                                    22.
                                                } else if short_portrait {
                                                    32.
                                                } else {
                                                    40.
                                                },
                                                Color::srgba(0.97, 0.90, 0.78, 0.96),
                                                Color::srgb(0.25, 0.14, 0.08),
                                            );
                                        }
                                    });
                            }
                        } else {
                            panel
                                .spawn(Node {
                                    width: Val::Percent(100.),
                                    justify_content: JustifyContent::Center,
                                    column_gap: Val::Px(5.),
                                    flex_wrap: FlexWrap::Wrap,
                                    row_gap: Val::Px(5.),
                                    ..row()
                                })
                                .with_children(|keys| {
                                    for value in 1..=size as u8 {
                                        button(
                                            keys,
                                            art,
                                            value.to_string(),
                                            Action::SudokuDigit(value),
                                            if short_landscape {
                                                ((panel_width
                                                    - panel_padding * 2.
                                                    - (digit_columns - 1.) * 5.)
                                                    / digit_columns)
                                                    .clamp(22., 46.)
                                            } else if size == 4 {
                                                82.
                                            } else {
                                                56.
                                            },
                                            if short_landscape { 28. } else { 40. },
                                            Color::srgba(0.97, 0.90, 0.78, 0.96),
                                            Color::srgb(0.25, 0.14, 0.08),
                                        );
                                    }
                                });
                        }
                        panel
                            .spawn(Node {
                                width: Val::Percent(100.),
                                column_gap: Val::Px(5.),
                                row_gap: Val::Px(5.),
                                justify_content: JustifyContent::Center,
                                flex_wrap: FlexWrap::Wrap,
                                ..row()
                            })
                            .with_children(|actions| {
                                let action_width = if compact {
                                    ((viewport_width - 36. - 20. - 18.) / 4.).clamp(34., 64.)
                                } else {
                                    ((panel_width - panel_padding * 2. - 5.) / 2.).clamp(38., 96.)
                                };
                                button(
                                    actions,
                                    art,
                                    "清除",
                                    Action::SudokuClear,
                                    action_width,
                                    if micro_portrait {
                                        22.
                                    } else if short_landscape || short_portrait {
                                        32.
                                    } else {
                                        38.
                                    },
                                    Color::srgba(0.97, 0.90, 0.78, 0.96),
                                    Color::srgb(0.25, 0.14, 0.08),
                                );
                                button(
                                    actions,
                                    art,
                                    if g.note_mode { "笔记✓" } else { "笔记" },
                                    Action::SudokuToggleNotes,
                                    action_width,
                                    if micro_portrait {
                                        22.
                                    } else if short_landscape || short_portrait {
                                        32.
                                    } else {
                                        38.
                                    },
                                    if g.note_mode {
                                        Color::srgb(0.55, 0.31, 0.18)
                                    } else {
                                        Color::srgba(0.97, 0.90, 0.78, 0.96)
                                    },
                                    if g.note_mode {
                                        Color::srgb(0.99, 0.95, 0.86)
                                    } else {
                                        Color::srgb(0.25, 0.14, 0.08)
                                    },
                                );
                                button(
                                    actions,
                                    art,
                                    "提示",
                                    Action::SudokuHint,
                                    action_width,
                                    if micro_portrait {
                                        22.
                                    } else if short_landscape || short_portrait {
                                        32.
                                    } else {
                                        38.
                                    },
                                    Color::srgba(0.84, 0.85, 0.68, 0.94),
                                    Color::srgb(0.33, 0.36, 0.20),
                                );
                                button(
                                    actions,
                                    art,
                                    "换题",
                                    Action::SudokuNew,
                                    action_width,
                                    if micro_portrait {
                                        22.
                                    } else if short_landscape || short_portrait {
                                        32.
                                    } else {
                                        38.
                                    },
                                    Color::srgba(0.97, 0.90, 0.78, 0.96),
                                    Color::srgb(0.25, 0.14, 0.08),
                                );
                            });
                        if !short_portrait {
                            label(
                                panel,
                                art,
                                if short_landscape {
                                    "选空格后填数；每行、每列和每个宫格不能重复。"
                                } else {
                                    "点选空格，再用数字键填写。每行、每列和每个宫格都不能重复。"
                                },
                                if short_landscape { 10. } else { 12. },
                                Color::srgb(0.48, 0.35, 0.25),
                            );
                        }
                    });
            });
        },
    );
}

fn sudoku_landscape_board_side(width: f32, height: f32, panel_width: f32, short: bool) -> f32 {
    let width_budget = (width - panel_width - 68.).max(40.);
    (height - if short { 120. } else { 210. })
        .min(width_budget)
        .max(if short {
            40.
        } else {
            260_f32.min(width_budget)
        })
}

fn magic_square_rose(parent: &mut ChildSpawnerCommands, size: f32, color: Color) {
    parent
        .spawn((
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                ..default()
            },
            BorderColor(color),
        ))
        .with_children(|rose| {
            for (inset, alpha) in [(size * 0.08, 0.56), (size * 0.22, 0.40)] {
                let diameter = size - inset * 2.;
                rose.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(inset),
                        top: Val::Px(inset),
                        width: Val::Px(diameter),
                        height: Val::Px(diameter),
                        border: UiRect::all(Val::Px(1.)),
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                    BorderColor(color.with_alpha(alpha)),
                    BorderRadius::all(Val::Percent(50.)),
                ));
            }
            for angle in [0_f32, 45., 90., 135.] {
                rose.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(size * 0.5 - 0.55),
                        top: Val::Px(size * 0.12),
                        width: Val::Px(1.1),
                        height: Val::Px(size * 0.76),
                        ..default()
                    },
                    BackgroundColor(color.with_alpha(if angle % 90. == 0. { 0.48 } else { 0.26 })),
                    Transform::from_rotation(Quat::from_rotation_z(angle.to_radians())),
                ));
            }
            for (x, y) in [
                (size * 0.5, size * 0.06),
                (size * 0.94, size * 0.5),
                (size * 0.5, size * 0.94),
                (size * 0.06, size * 0.5),
            ] {
                rose.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(x - 2.),
                        top: Val::Px(y - 2.),
                        width: Val::Px(4.),
                        height: Val::Px(4.),
                        ..default()
                    },
                    BackgroundColor(color.with_alpha(0.65)),
                    BorderRadius::all(Val::Percent(50.)),
                ));
            }
        });
}

pub(super) fn magic_square_ui(
    commands: &mut Commands,
    game: &MagicSquareGame,
    art: &Art,
    width: f32,
    height: f32,
) {
    super::warm_puzzle_ui::magic_square_ui(commands, game, art, width, height);
}

#[allow(dead_code)]
fn _legacy_magic_square_ui(
    commands: &mut Commands,
    game: &MagicSquareGame,
    art: &Art,
    width: f32,
    height: f32,
) {
    let compact = width <= height;
    let compact_tight = compact && height < 700.;
    let micro_portrait = compact && height < 344.;
    // Compact device windows are normalized through UiScale to a 960×540
    // canvas, so a physical 390px landscape arrives here at about 540px high.
    let dense_landscape = !compact && height < 600.;
    let dense_controls = compact_tight || dense_landscape;
    let controls_width = if dense_landscape {
        (width * 0.40).clamp(150., 220.)
    } else {
        260.
    };
    let board_side = if compact {
        if micro_portrait {
            let key_height = ((height - 120.) / 6.).clamp(12., 20.);
            (width - 22.).min(height - 86. - key_height * 6.).max(1.)
        } else if compact_tight {
            // In a compact portrait layout the header, board card and dense
            // keypad use about 344px together. Subtract that real chrome
            // budget; the old 430px reserve shrank 600px phones unnecessarily,
            // while its 150px floor still overflowed shorter screens.
            (width - 36.).min(height - 344.).max(1.)
        } else {
            // Reserve the full header, board caption, nine digit keys, utility
            // row, action row and answer button. The previous 500px budget
            // clipped the bottom answer button on 960px portrait captures.
            (width - 36.).min(height - 530.).max(150.)
        }
    } else if dense_landscape {
        // Reserve the header, title, board-card caption, gaps and page inset
        // before sizing the board. A height-only reserve clipped the bottom
        // of the board card in short landscape screenshots.
        (height - 155.).min(width - controls_width - 94.).max(120.)
    } else {
        // The square playfield is the point of this game. Keep it near 80% of
        // the viewport while reserving the header and board-card caption.
        (height - 160.).min(width - 380.).max(260.)
    };
    let digit_width = if micro_portrait {
        ((width - 38.) / 3.).clamp(22., 66.)
    } else if dense_landscape {
        (((controls_width - 40.) / 3.).min(66.)).max(40.)
    } else {
        66.
    };
    let utility_width = if micro_portrait || dense_landscape {
        digit_width
    } else {
        70.
    };
    let micro_key_height = ((height - 120.) / 6.).clamp(12., 20.);
    let digit_height = if micro_portrait {
        micro_key_height
    } else if compact_tight {
        24.
    } else if dense_landscape {
        28.
    } else {
        40.
    };
    let utility_height = if micro_portrait {
        micro_key_height
    } else if compact_tight {
        24.
    } else if dense_landscape {
        28.
    } else {
        38.
    };
    let portrait_panel_padding = if micro_portrait {
        10.
    } else if dense_controls {
        14.
    } else {
        26.
    };
    let portrait_page_padding = if micro_portrait {
        12.
    } else if compact_tight {
        24.
    } else {
        44.
    };
    let portrait_inner_width =
        ((width - portrait_page_padding).min(520.) - portrait_panel_padding).max(1.);
    let check_width = if compact {
        portrait_inner_width
    } else if dense_landscape {
        controls_width - 24.
    } else {
        228.
    };
    let check_height = if micro_portrait {
        micro_key_height
    } else if compact_tight {
        28.
    } else if dense_landscape {
        32.
    } else {
        42.
    };
    let cell = (board_side - 12.) / 3.;
    let ink = Color::srgb(0.05, 0.15, 0.24);
    let slate = Color::srgb(0.055, 0.18, 0.28);
    let tile = Color::srgb(0.99, 0.975, 0.94);
    let accent = Color::srgb(0.72, 0.39, 0.30);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(if micro_portrait {
                    6.
                } else if dense_landscape {
                    10.
                } else if compact_tight {
                    12.
                } else {
                    22.
                })),
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(if micro_portrait {
                    4.
                } else if compact_tight {
                    6.
                } else {
                    12.
                }),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.96, 0.93, 0.86)),
        ))
        .with_children(|root| {
            let rose_size = if micro_portrait {
                38.
            } else if compact {
                66.
            } else {
                92.
            };
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(if compact { 8. } else { 18. }),
                top: Val::Px(if compact { 54. } else { 42. }),
                width: Val::Px(rose_size),
                height: Val::Px(rose_size),
                ..default()
            })
            .with_children(|rose| magic_square_rose(rose, rose_size, accent));
            root.spawn(Node {
                position_type: PositionType::Absolute,
                right: Val::Px(if compact { 8. } else { 22. }),
                bottom: Val::Px(if compact { 6. } else { 18. }),
                width: Val::Px(rose_size * 0.72),
                height: Val::Px(rose_size * 0.72),
                ..default()
            })
            .with_children(|rose| magic_square_rose(rose, rose_size * 0.72, accent));
            root.spawn(Node {
                width: Val::Percent(100.),
                max_width: Val::Px(1020.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.),
                ..row()
            })
            .with_children(|header| {
                header
                    .spawn(Node {
                        column_gap: Val::Px(10.),
                        align_items: AlignItems::Center,
                        flex_shrink: 0.,
                        ..row()
                    })
                    .with_children(|left| {
                        button(
                            left,
                            art,
                            "游戏库",
                            Action::Library,
                            if micro_portrait { 54. } else { 72. },
                            if micro_portrait { 26. } else { 36. },
                            slate,
                            Color::WHITE,
                        );
                        left.spawn(Node {
                            width: Val::Px(if micro_portrait { 48. } else { 60. }),
                            min_width: Val::Px(if micro_portrait { 48. } else { 60. }),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(0.),
                            ..row()
                        })
                        .with_children(|name| {
                            label(name, art, "幻", if micro_portrait { 20. } else { 25. }, ink);
                            label(name, art, "方", if micro_portrait { 20. } else { 25. }, ink);
                        });
                        if !micro_portrait {
                            label(
                                left,
                                art,
                                "高级 · 静心推理",
                                12.,
                                Color::srgb(0.45, 0.49, 0.51),
                            );
                        }
                    });
                label(
                    header,
                    art,
                    game.clock_label(),
                    if micro_portrait {
                        11.
                    } else if compact {
                        15.
                    } else {
                        20.
                    },
                    ink,
                );
            });
            root.spawn(Node {
                width: Val::Percent(100.),
                max_width: Val::Px(1020.),
                flex_direction: if compact {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                column_gap: Val::Px(if dense_landscape { 10. } else { 16. }),
                row_gap: Val::Px(if micro_portrait || compact_tight {
                    4.
                } else {
                    10.
                }),
                align_items: if compact {
                    AlignItems::Center
                } else {
                    AlignItems::FlexStart
                },
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|layout| {
                layout
                    .spawn((
                        Node {
                            width: if compact {
                                Val::Percent(100.)
                            } else {
                                Val::Px(board_side + 34.)
                            },
                            max_width: Val::Px(board_side + if micro_portrait { 10. } else { 34. }),
                            padding: UiRect::all(Val::Px(if micro_portrait {
                                4.
                            } else if compact_tight {
                                10.
                            } else {
                                16.
                            })),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(if micro_portrait {
                                0.
                            } else if compact_tight {
                                6.
                            } else {
                                12.
                            }),
                            border: UiRect::all(Val::Px(1.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(1., 0.995, 0.97)),
                        BorderColor(Color::srgb(0.88, 0.86, 0.80)),
                        BorderRadius::all(Val::Px(12.)),
                    ))
                    .with_children(|board_panel| {
                        if !micro_portrait {
                            label(board_panel, art, "共同的和  ？", 20., slate);
                        }
                        board_panel
                            .spawn((
                                Node {
                                    width: Val::Px(board_side),
                                    height: Val::Px(board_side),
                                    padding: UiRect::all(Val::Px(4.)),
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(2.),
                                    border: UiRect::all(Val::Px(2.)),
                                    ..default()
                                },
                                BackgroundColor(slate),
                                BorderColor(slate),
                                BorderRadius::all(Val::Px(6.)),
                            ))
                            .with_children(|grid| {
                                for row_index in 0..3 {
                                    grid.spawn(Node {
                                        height: Val::Px(cell),
                                        column_gap: Val::Px(2.),
                                        ..row()
                                    })
                                    .with_children(|row| {
                                        for col in 0..3 {
                                            let index = row_index * 3 + col;
                                            let selected = game.selected() == Some(index);
                                            let value = game.cell(index);
                                            let background = if selected {
                                                Color::srgb(0.96, 0.86, 0.80)
                                            } else if game.is_given(index) {
                                                Color::srgb(0.98, 0.94, 0.83)
                                            } else {
                                                tile
                                            };
                                            row.spawn((
                                                Button,
                                                ButtonTone(background),
                                                Action::MagicSquareSelect(index),
                                                Node {
                                                    width: Val::Px(cell),
                                                    height: Val::Px(cell),
                                                    align_items: AlignItems::Center,
                                                    justify_content: JustifyContent::Center,
                                                    border: UiRect::all(Val::Px(if selected {
                                                        2.
                                                    } else {
                                                        0.
                                                    })),
                                                    ..default()
                                                },
                                                BackgroundColor(background),
                                                BorderColor(if selected {
                                                    accent
                                                } else {
                                                    Color::srgb(0.72, 0.76, 0.76)
                                                }),
                                                BorderRadius::all(Val::Px(5.)),
                                            ))
                                            .with_children(|slot| {
                                                if value != 0 {
                                                    label(
                                                        slot,
                                                        art,
                                                        value.to_string(),
                                                        (cell * 0.48).clamp(20., 48.),
                                                        if game.is_given(index) {
                                                            ink
                                                        } else {
                                                            slate
                                                        },
                                                    );
                                                } else if game.note_mask(index) != 0 {
                                                    let notes = (1..=9)
                                                        .filter(|digit| {
                                                            game.note_mask(index)
                                                                & (1 << (digit - 1))
                                                                != 0
                                                        })
                                                        .map(|digit| digit.to_string())
                                                        .collect::<Vec<_>>()
                                                        .join(" ");
                                                    label(
                                                        slot,
                                                        art,
                                                        notes,
                                                        (cell * 0.16).max(9.),
                                                        slate,
                                                    );
                                                } else {
                                                    label(
                                                        slot,
                                                        art,
                                                        "·",
                                                        22.,
                                                        Color::srgb(0.68, 0.72, 0.72),
                                                    );
                                                }
                                            });
                                        }
                                    });
                                }
                            });
                        if !micro_portrait {
                            label(
                                board_panel,
                                art,
                                game.feedback(),
                                12.,
                                if game.won() {
                                    Color::srgb(0.25, 0.47, 0.36)
                                } else {
                                    slate
                                },
                            );
                        }
                    });

                layout
                    .spawn((
                        Node {
                            width: if compact {
                                Val::Percent(100.)
                            } else {
                                Val::Px(controls_width)
                            },
                            max_width: Val::Px(if compact { 520. } else { controls_width }),
                            padding: UiRect::all(Val::Px(if micro_portrait {
                                4.
                            } else if dense_controls {
                                6.
                            } else {
                                12.
                            })),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(if micro_portrait {
                                2.
                            } else if dense_controls {
                                4.
                            } else {
                                8.
                            }),
                            border: UiRect::all(Val::Px(1.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(1., 0.995, 0.97)),
                        BorderColor(Color::srgb(0.88, 0.86, 0.80)),
                        BorderRadius::all(Val::Px(12.)),
                    ))
                    .with_children(|panel| {
                        if !micro_portrait {
                            label(
                                panel,
                                art,
                                game.progress_label(),
                                if dense_controls { 12. } else { 13. },
                                ink,
                            );
                        }
                        for row_digits in [[1, 2, 3], [4, 5, 6], [7, 8, 9]] {
                            panel
                                .spawn(Node {
                                    width: Val::Percent(100.),
                                    column_gap: Val::Px(if micro_portrait { 2. } else { 6. }),
                                    ..row()
                                })
                                .with_children(|keys| {
                                    for digit in row_digits {
                                        button(
                                            keys,
                                            art,
                                            digit.to_string(),
                                            Action::MagicSquareDigit(digit),
                                            digit_width,
                                            digit_height,
                                            Color::srgb(0.91, 0.92, 0.89),
                                            ink,
                                        );
                                    }
                                });
                        }
                        panel
                            .spawn(Node {
                                width: Val::Percent(100.),
                                column_gap: Val::Px(if micro_portrait { 2. } else { 6. }),
                                ..row()
                            })
                            .with_children(|keys| {
                                button(
                                    keys,
                                    art,
                                    "清除",
                                    Action::MagicSquareClear,
                                    utility_width,
                                    utility_height,
                                    Color::srgb(0.91, 0.92, 0.89),
                                    ink,
                                );
                                button(
                                    keys,
                                    art,
                                    "0",
                                    Action::MagicSquareDigit(0),
                                    utility_width,
                                    utility_height,
                                    Color::srgb(0.91, 0.92, 0.89),
                                    ink,
                                );
                                button(
                                    keys,
                                    art,
                                    if game.note_mode() {
                                        "笔记✓"
                                    } else {
                                        "笔记"
                                    },
                                    Action::MagicSquareNotes,
                                    utility_width,
                                    utility_height,
                                    if game.note_mode() {
                                        slate
                                    } else {
                                        Color::srgb(0.91, 0.92, 0.89)
                                    },
                                    if game.note_mode() { Color::WHITE } else { ink },
                                );
                            });
                        panel
                            .spawn(Node {
                                width: Val::Percent(100.),
                                column_gap: Val::Px(if micro_portrait { 2. } else { 6. }),
                                ..row()
                            })
                            .with_children(|actions| {
                                button(
                                    actions,
                                    art,
                                    "提示",
                                    Action::MagicSquareHint,
                                    if micro_portrait {
                                        (width - 46.) * 0.44
                                    } else if dense_landscape {
                                        digit_width * 1.28
                                    } else {
                                        88.
                                    },
                                    utility_height,
                                    Color::srgb(0.78, 0.84, 0.76),
                                    ink,
                                );
                                button(
                                    actions,
                                    art,
                                    "换题",
                                    Action::MagicSquareNew,
                                    if micro_portrait {
                                        (width - 46.) * 0.44
                                    } else if dense_landscape {
                                        digit_width * 1.55
                                    } else {
                                        110.
                                    },
                                    utility_height,
                                    Color::srgb(0.91, 0.92, 0.89),
                                    ink,
                                );
                            });
                        button(
                            panel,
                            art,
                            "检查答案",
                            Action::MagicSquareCheck,
                            check_width,
                            check_height,
                            accent,
                            Color::WHITE,
                        );
                    });
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_grows_only_after_eating_a_fruit() {
        let mut snake = SnakeGame::new();
        let start = snake.body[0];
        snake.fruit = (start.0 + 1, start.1);
        assert!(!snake.advance(0.3));
        assert_eq!(snake.body[0], start);
        snake.turn(1, 0);
        snake.advance(0.28);
        assert_eq!((snake.score, snake.body.len()), (1, 4));
        snake.fruit = (0, 0);
        snake.advance(0.28);
        assert_eq!(snake.body[0], (start.0 + 2, start.1));
        snake.toggle();
        let stopped = snake.body[0];
        assert!(!snake.advance(1.));
        assert_eq!(snake.body[0], stopped);
    }
    #[test]
    fn snake_wraps_all_four_edges_without_ending() {
        for (head, dir, expected) in [
            ((SNAKE_W - 1, 8), (1, 0), (0, 8)),
            ((0, 8), (-1, 0), (SNAKE_W - 1, 8)),
            ((8, 0), (0, -1), (8, SNAKE_H - 1)),
            ((8, SNAKE_H - 1), (0, 1), (8, 0)),
        ] {
            let mut g = SnakeGame::new();
            g.body = vec![head];
            g.previous_body = g.body.clone();
            g.direction = dir;
            g.pending = dir;
            g.running = true;
            g.fruit = (2, 2);
            g.advance(0.29);
            assert_eq!(g.body[0], expected);
            assert!(!g.over);
            let p = g.interpolated_body()[0];
            assert!(p.distance(Vec2::new(expected.0 as f32, expected.1 as f32)) < 0.0001);
        }
    }
    #[test]
    fn snake_still_ends_on_self_collision() {
        let mut g = SnakeGame::new();
        g.body = vec![(2, 2), (2, 3), (3, 3), (3, 2), (3, 1)];
        g.running = true;
        g.advance(0.28);
        assert!(g.over);
        assert!(!g.running);
    }
    #[test]
    fn snake_starts_slow_and_golden_scores_do_not_accelerate_it() {
        let mut g = SnakeGame::new();
        let start = g.body[0];
        g.score = 999;
        g.turn(1, 0);
        g.advance(0.16);
        assert_eq!(g.body[0], start);
        g.advance(0.12);
        assert_eq!(g.body[0], (start.0 + 1, start.1));
        g.fruits_eaten = 1000;
        let before = g.body[0];
        g.advance(0.14);
        assert_eq!(g.body[0], before);
        g.advance(0.02);
        assert_eq!(g.body[0], (before.0 + 1, before.1));
    }
    #[test]
    fn snake_fruit_search_covers_the_entire_large_board() {
        let mut g = SnakeGame::new();
        g.body = (0..SNAKE_H)
            .flat_map(|y| (0..SNAKE_W).map(move |x| (x, y)))
            .collect();
        let free = g.body.pop().unwrap();
        g.next_fruit();
        assert_eq!(g.fruit, free);
    }

    #[test]
    fn minesweeper_flags_and_reveals_safe_cells() {
        let mut mines = MinesweeperGame::new();
        mines.toggle_flag(1);
        assert!(mines.flagged[1]);
        mines.reveal(0);
        assert!(mines.revealed[0]);
        assert!(!mines.lost);
    }

    #[test]
    fn minesweeper_first_reveal_is_safe() {
        let mut mines = MinesweeperGame::new();
        mines.reveal(2);
        assert!(mines.revealed[2]);
        assert!(!mines.lost);
        assert_eq!(mines.mines.iter().filter(|&&mine| mine).count(), 10);
    }

    #[test]
    fn classic_2048_merges_once_per_pair() {
        let mut game = Classic2048Game::new();
        game.cells = [2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        game.score = 0;
        assert!(game.move_board(-1, 0));
        assert_eq!(&game.cells[..4], &[4, 2, 0, 0]);
        assert_eq!(game.score, 4);
    }

    #[test]
    fn classic_2048_portrait_board_uses_viewport_width_without_large_screen_cap() {
        let width = 1080.;
        let side = classic_2048_portrait_board_side(width, 1920., 92., 84.);
        assert!((side - width * 0.92).abs() < 0.01);
        let short = classic_2048_portrait_board_side(500., 600., 66., 60.);
        assert!((short - (600. - 66. - 60. - 60.)).abs() < 0.01);
    }

    #[test]
    fn classic_2048_landscape_board_scales_with_height_and_available_width() {
        assert!((classic_2048_landscape_board_side(1920., 1080., 24.) - 756.).abs() < 0.01);
        assert!((classic_2048_landscape_board_side(800., 480., 16.) - 336.).abs() < 0.01);
        assert!((classic_2048_landscape_board_side(520., 480., 16.) - 336.).abs() < 0.01);
    }

    #[test]
    fn klotski_portrait_board_scales_to_ninety_percent_without_fixed_cell_cap() {
        let cell = klotski_portrait_cell(1080., 1920., 22., 62., 144.);
        assert!((cell * 4. - 1080. * 0.90).abs() < 0.01);
        let short = klotski_portrait_cell(500., 600., 20., 52., 132.);
        assert!((short * 5. - (600. - 52. - 132. - 60.)).abs() < 0.01);
    }

    #[test]
    fn klotski_opens_on_the_full_classic_board() {
        let game = KlotskiGame::new();
        assert_eq!(game.variant, 1);
        assert_eq!(game.pieces.len(), 10);
        assert_eq!(game.pieces[0].label, "曹操");
        assert_eq!((game.pieces[0].x, game.pieces[0].y), (1, 0));
        assert_eq!((game.pieces[0].w, game.pieces[0].h), (2, 2));
        assert!(
            game.pieces
                .iter()
                .any(|piece| { piece.label == "兵" && piece.x == 0 && piece.y == 4 })
        );
    }

    #[test]
    fn snake_landscape_board_uses_most_of_view_height_and_keeps_hud_clear() {
        for (width, height) in [(800_f32, 480_f32), (1280., 720.), (1920., 1080.)] {
            let scale = (height / 900.).clamp(0.38, 1.18);
            let header = (56. * scale).max(48.);
            let key_w = (60. * scale).clamp(44., 84.);
            let key_h = (45. * scale).clamp(44., 60.);
            let key_gap = (6. * scale).clamp(4., 10.);
            let controls = key_w * 3. + key_gap * 2.;
            let cell = snake_landscape_cell(width, height, scale, header, controls);
            assert!(header >= 44.);
            assert!(key_w >= 44. && key_h >= 44.);
            assert!(cell * SNAKE_W as f32 / height >= 0.80);
        }
    }

    #[test]
    fn classic_2048_scores_two_pairs_and_keeps_best_after_restart() {
        let mut game = Classic2048Game::new();
        game.cells = [2, 2, 2, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert!(game.move_board(-1, 0));
        assert_eq!(&game.cells[..2], &[4, 4]);
        assert_eq!((game.score, game.best, game.moves), (8, 8, 1));
        game.reset();
        assert_eq!((game.score, game.best, game.moves), (0, 8, 0));
        assert_eq!(game.cells.iter().filter(|&&v| v != 0).count(), 2);
    }

    #[test]
    fn classic_2048_recognizes_goal_and_ignores_invalid_moves() {
        let mut game = Classic2048Game::new();
        game.cells = [1024, 1024, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        assert!(!game.move_board(0, 0));
        assert_eq!(game.cells[0], 1024);
        assert!(game.move_board(-1, 0));
        assert!(game.won);
        assert_eq!(game.cells[0], 2048);
        assert_eq!(game.score, 2048);
    }

    #[test]
    fn klotski_moves_a_selected_soldier_into_an_open_cell() {
        let mut game = KlotskiGame::new();
        game.choose_variant(1);
        game.selected = 6;
        assert!(game.move_selected(0, 1));
        assert_eq!(game.pieces[6].y, 4);
    }

    #[test]
    fn klotski_swipes_map_axis_and_tile_distance_to_moves() {
        assert_eq!(
            klotski_swipe_move(Vec2::new(100., 12.), 100., 1.),
            Some((1, 0, 1))
        );
        assert_eq!(
            klotski_swipe_move(Vec2::new(-205., 40.), 100., 1.),
            Some((-1, 0, 2))
        );
        assert_eq!(
            klotski_swipe_move(Vec2::new(8., 125.), 100., 1.),
            Some((0, 1, 1))
        );
        assert_eq!(
            klotski_swipe_move(Vec2::new(3., -150.), 100., 1.),
            Some((0, -1, 2))
        );
        assert_eq!(klotski_swipe_move(Vec2::new(4., 6.), 100., 1.), None);
    }

    #[test]
    fn sokoban_blocks_walls_but_allows_open_moves() {
        let mut game = SokobanGame::new();
        assert!(!game.move_player(1, 0));
        assert!(game.move_player(0, 1));
        assert_eq!(game.player, (1, 2));
    }

    #[test]
    fn sudoku_checks_only_full_boards_and_can_retry() {
        for size in [4, 6, 9] {
            let mut game = SudokuGame::with_size(size, 0, SudokuDifficulty::Medium);
            let blanks: Vec<_> = (0..size * size).filter(|&i| !game.is_given(i)).collect();
            let wrong = blanks[0];
            game.select(wrong);
            game.set_selected(game.solution[wrong] % size as u8 + 1);
            for &index in &blanks[1..] {
                assert!(!game.failed && !game.won);
                game.select(index);
                game.set_selected(game.solution[index]);
            }
            assert!(game.failed && !game.won);
            assert_eq!(game.progress_label(), "答案有误，请检查后重试");
            game.select(wrong);
            game.clear_selected();
            assert!(!game.failed && !game.won);
            game.set_selected(game.solution[wrong]);
            assert!(game.won && !game.failed);
        }
    }

    #[test]
    fn sudoku_landscape_board_budget_keeps_controls_inside_viewport() {
        for (width, height, panel, short) in [
            (520., 480., 176.8, true),
            (480., 320., 163.2, true),
            (800., 700., 188., false),
            (1920., 1080., 188., false),
        ] {
            let side = sudoku_landscape_board_side(width, height, panel, short);
            // 34px board frame + 18px gap + 16px page padding.
            assert!(side + panel + 68. <= width + 0.01);
        }
        assert!((sudoku_landscape_board_side(520., 480., 176.8, true) - 275.2).abs() < 0.01);
    }

    #[test]
    fn sudoku_six_puzzles_have_one_solution_and_different_difficulty() {
        fn candidates(board: &[u8; 36], index: usize) -> Vec<u8> {
            let (row, col) = (index / 6, index % 6);
            (1..=6)
                .filter(|digit| {
                    !board.iter().enumerate().any(|(i, value)| {
                        *value == *digit
                            && (i / 6 == row
                                || i % 6 == col
                                || (i / 12 == row / 2 && i % 6 / 3 == col / 3))
                    })
                })
                .collect()
        }
        fn count_solutions(board: &mut [u8; 36]) -> u8 {
            let Some((index, options)) = board
                .iter()
                .enumerate()
                .filter(|(_, value)| **value == 0)
                .map(|(i, _)| (i, candidates(board, i)))
                .min_by_key(|(_, options)| options.len())
            else {
                return 1;
            };
            let mut count = 0;
            for digit in options {
                board[index] = digit;
                count += count_solutions(board);
                board[index] = 0;
                if count >= 2 {
                    break;
                }
            }
            count
        }

        for difficulty in [SudokuDifficulty::Medium, SudokuDifficulty::Advanced] {
            for variant in 0..36 {
                let game = SudokuGame::with_size(6, variant, difficulty);
                let mut board: [u8; 36] = game.cells[..36].try_into().unwrap();
                assert_eq!(count_solutions(&mut board), 1);
                while let Some((index, digit)) = (0..36).filter(|&i| board[i] == 0).find_map(|i| {
                    match candidates(&board, i).as_slice() {
                        [digit] => Some((i, *digit)),
                        _ => None,
                    }
                }) {
                    assert_eq!(digit, game.solution[index]);
                    board[index] = digit;
                }
                assert_eq!(board.contains(&0), difficulty == SudokuDifficulty::Advanced);
                for i in 0..36 {
                    let mut solved: [u8; 36] = game.solution[..36].try_into().unwrap();
                    solved[i] = 0;
                    assert_eq!(candidates(&solved, i), [game.solution[i]]);
                }
            }
        }
    }

    #[test]
    fn sudoku_six_clock_stops_on_completion_and_round_trips_through_save() {
        let mut game = SudokuGame::with_size(6, 0, SudokuDifficulty::Advanced);
        let second = Duration::from_secs(1);
        game.select(0);
        game.set_selected(3);
        game.tick_clock(second);
        assert!(game.elapsed.is_none());

        game.select(13);
        game.set_selected(7);
        assert!(game.elapsed.is_none());
        game.set_selected(3);
        game.tick_clock(second);
        let saved = serde_json::to_vec(&SudokuSave::from_game(&game)).unwrap();
        let mut game = serde_json::from_slice::<SudokuSave>(&saved)
            .unwrap()
            .into_game()
            .unwrap();
        assert_eq!(game.difficulty, SudokuDifficulty::Advanced);
        assert_eq!(game.elapsed, Some(second));
        assert_eq!(game.cells[13], 3);

        for i in 0..36 {
            game.select(i);
            game.set_selected(game.solution[i]);
        }
        assert!(game.won);
        game.tick_clock(second);
        assert_eq!(game.elapsed, Some(second));
        game.reset();
        assert!(!game.won);
        assert!(game.elapsed.is_none());
    }

    #[test]
    fn sudoku_random_round_restores_its_own_clues_and_solution() {
        let mut game = SudokuGame::with_size(6, 0, SudokuDifficulty::Advanced);
        let initial = game.puzzle;
        game.new_puzzle();
        assert_ne!(game.puzzle, initial);
        game.hint();
        game.tick_clock(Duration::from_secs(12));

        let saved = serde_json::to_vec(&SudokuSave::from_game(&game)).unwrap();
        let mut restored = serde_json::from_slice::<SudokuSave>(&saved)
            .unwrap()
            .into_game()
            .unwrap();
        assert_eq!(restored.puzzle, game.puzzle);
        assert_eq!(restored.solution, game.solution);
        assert_eq!(restored.cells, game.cells);
        assert_eq!(restored.elapsed, game.elapsed);
        assert_eq!(restored.selected, game.selected);
        restored.reset();
        assert_eq!(restored.cells, game.puzzle);
        assert_eq!(restored.elapsed, None);
    }

    #[test]
    fn sudoku_accepts_six_cell_saves_without_stored_clues() {
        let mut game = SudokuGame::with_size(6, 27, SudokuDifficulty::Advanced);
        game.hint();
        let mut old_save = serde_json::to_value(SudokuSave::from_game(&game)).unwrap();
        old_save.as_object_mut().unwrap().remove("givens");
        let restored = serde_json::from_value::<SudokuSave>(old_save)
            .unwrap()
            .into_game()
            .unwrap();
        assert_eq!(restored.puzzle, game.puzzle);
        assert_eq!(restored.cells, game.cells);
        assert_eq!(restored.difficulty, game.difficulty);
    }

    #[test]
    fn sudoku_accepts_saves_created_before_timed_challenges() {
        let game = SudokuGame::with_size(4, 3, SudokuDifficulty::Medium);
        let old_save = serde_json::json!({
            "version": 1, "size": 4, "variant": 3, "cells": &game.cells[..16], "selected": 1
        });
        let restored = serde_json::from_value::<SudokuSave>(old_save)
            .unwrap()
            .into_game()
            .unwrap();
        assert_eq!(restored.cells, game.cells);
        assert_eq!(restored.selected, Some(1));
        assert!(restored.elapsed.is_none());
    }
}
