use super::*;

const BOARD: i8 = 7;
const LEVELS: [&[(i8, i8)]; 12] = [
    &[(0, 3), (2, 3), (2, 5), (6, 5)],
    &[(0, 2), (4, 2), (4, 4), (6, 4)],
    &[(0, 4), (1, 4), (1, 1), (5, 1), (5, 5), (6, 5)],
    &[(0, 3), (2, 3), (2, 1), (0, 1), (0, 5), (6, 5)],
    &[(0, 1), (3, 1), (3, 5), (1, 5), (1, 3), (6, 3)],
    &[(0, 5), (4, 5), (4, 1), (2, 1), (2, 3), (6, 3)],
    &[
        (0, 3),
        (5, 3),
        (5, 1),
        (1, 1),
        (1, 5),
        (4, 5),
        (4, 4),
        (6, 4),
    ],
    &[
        (0, 1),
        (2, 1),
        (2, 5),
        (5, 5),
        (5, 2),
        (3, 2),
        (3, 4),
        (6, 4),
    ],
    &[
        (0, 5),
        (1, 5),
        (1, 1),
        (5, 1),
        (5, 4),
        (3, 4),
        (3, 2),
        (6, 2),
    ],
    &[
        (0, 2),
        (4, 2),
        (4, 0),
        (1, 0),
        (1, 6),
        (5, 6),
        (5, 4),
        (6, 4),
    ],
    &[
        (0, 4),
        (2, 4),
        (2, 0),
        (5, 0),
        (5, 6),
        (1, 6),
        (1, 2),
        (6, 2),
    ],
    &[
        (0, 1),
        (6, 1),
        (6, 5),
        (4, 5),
        (4, 0),
        (1, 0),
        (1, 3),
        (5, 3),
    ],
];

#[derive(Serialize, Deserialize)]
struct LightPathProgress {
    version: u8,
    level: usize,
    completed: u16,
    mirrors: Vec<bool>,
    started: bool,
    won: bool,
}

pub(super) struct LightPathGame {
    level: usize,
    completed: u16,
    mirrors: Vec<bool>,
    path: Vec<Vec2>,
    split_path: Vec<Vec2>,
    reaches_crystal: bool,
    started: bool,
    elapsed: f32,
    complete: bool,
    won: bool,
    ui_clock: f32,
    pulse_time: f32,
    save_path: Option<PathBuf>,
}

fn solution(level: usize) -> Vec<bool> {
    LEVELS[level]
        .windows(3)
        .map(|points| {
            let incoming = (points[1].0 - points[0].0, points[1].1 - points[0].1);
            let outgoing = (points[2].0 - points[1].0, points[2].1 - points[1].1);
            (-incoming.1.signum(), -incoming.0.signum())
                == (outgoing.0.signum(), outgoing.1.signum())
        })
        .collect()
}

impl LightPathGame {
    #[cfg(debug_assertions)]
    pub(super) fn qa_state(&self) -> serde_json::Value {
        serde_json::json!({"level": self.level, "mirrors": self.mirrors,
            "solution": solution(self.level), "split_path": self.split_path,
            "targets": if has_splitter(self.level) { 2 } else { 1 },
            "won": self.won, "completed": self.completed})
    }
    pub(super) fn new() -> Self {
        Self::load(save_directory().join("lightpath-v1.json"))
    }

    fn fresh(save_path: Option<PathBuf>) -> Self {
        let mut game = Self {
            level: 0,
            completed: 0,
            mirrors: Vec::new(),
            path: Vec::new(),
            split_path: Vec::new(),
            reaches_crystal: false,
            started: false,
            elapsed: 0.,
            complete: false,
            won: false,
            ui_clock: 0.,
            pulse_time: 0.,
            save_path,
        };
        game.reset_board();
        game
    }

    fn load(path: PathBuf) -> Self {
        let mut game = Self::fresh(Some(path.clone()));
        if let Some(progress) = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<LightPathProgress>(&bytes).ok())
            .filter(Self::valid_progress)
        {
            game.level = progress.level;
            game.completed = progress.completed;
            game.mirrors = progress.mirrors;
            game.started = progress.started;
            game.retrace();
            if progress.won {
                game.elapsed = game.total_distance() / 10.;
                game.complete = true;
                game.won = true;
            }
        }
        game
    }

    fn valid_progress(progress: &LightPathProgress) -> bool {
        if progress.version != 1
            || progress.level >= LEVELS.len()
            || progress.mirrors.len() != LEVELS[progress.level].len() - 2
            || progress.completed >= (1 << LEVELS.len())
        {
            return false;
        }
        // Completion bits must form a continuous prefix; a save cannot unlock skipped levels.
        let count = progress.completed.count_ones() as usize;
        if progress.completed != ((1u16 << count) - 1)
            || progress.level > count.min(LEVELS.len() - 1)
        {
            return false;
        }
        !progress.won
            || (progress.started
                && progress.completed & (1 << progress.level) != 0
                && reaches_all_crystals(progress.level, &progress.mirrors))
    }

    fn persist(&self) {
        let Some(path) = &self.save_path else {
            return;
        };
        let progress = LightPathProgress {
            version: 1,
            level: self.level,
            completed: self.completed,
            mirrors: self.mirrors.clone(),
            started: self.started,
            won: self.won,
        };
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            let temporary = path.with_extension("tmp");
            fs::write(&temporary, serde_json::to_vec(&progress)?)?;
            fs::rename(temporary, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Cannot save light path progress: {error}");
        }
    }

    fn reset_board(&mut self) {
        self.mirrors = solution(self.level)
            .into_iter()
            .map(|slash| !slash)
            .collect();
        if has_splitter(self.level) {
            let index = splitter_index(self.level);
            self.mirrors[index] = solution(self.level)[index];
        }
        self.started = true;
        self.elapsed = 0.;
        self.complete = false;
        self.won = false;
        self.ui_clock = 0.;
        self.pulse_time = 0.;
        self.retrace();
    }

    pub(super) fn reset(&mut self) {
        self.reset_board();
        self.persist();
    }

    pub(super) fn next_level(&mut self) {
        if !self.won || self.level + 1 >= LEVELS.len() {
            return;
        }
        self.level += 1;
        self.reset_board();
        self.persist();
    }

    pub(super) fn rotate(&mut self, index: usize) {
        if index >= self.mirrors.len()
            || self.won
            || (has_splitter(self.level) && index == splitter_index(self.level))
        {
            return;
        }
        self.mirrors[index] = !self.mirrors[index];
        self.elapsed = 0.;
        self.started = true;
        self.complete = false;
        self.ui_clock = 0.;
        self.pulse_time = 0.;
        self.retrace();
        self.persist();
    }

    fn retrace(&mut self) {
        self.path = trace(self.level, &self.mirrors).0;
        self.split_path = split_trace(self.level, &self.mirrors);
        self.reaches_crystal = reaches_all_crystals(self.level, &self.mirrors);
    }

    pub(super) fn advance(&mut self, dt: f32) -> bool {
        if !self.started {
            return false;
        }
        self.ui_clock += dt;
        self.pulse_time += dt;
        if !self.complete {
            self.elapsed += dt * 3.5;
            let end_time = self.total_distance() / 10.;
            if self.elapsed >= end_time {
                self.elapsed = end_time;
                self.complete = true;
                self.won = self.reaches_crystal;
                if self.won {
                    self.completed |= 1 << self.level;
                    self.persist();
                    return true;
                }
            }
        }
        if self.ui_clock >= 1. / 30. {
            self.ui_clock %= 1. / 30.;
            true
        } else {
            false
        }
    }

    fn total_distance(&self) -> f32 {
        let primary = self
            .path
            .windows(2)
            .map(|pair| pair[0].distance(pair[1]))
            .sum::<f32>();
        let split = self
            .split_path
            .windows(2)
            .map(|pair| pair[0].distance(pair[1]))
            .sum::<f32>();
        primary
            .max(if has_splitter(self.level) {
                self.splitter_distance() + split
            } else {
                0.
            })
            .max(0.5)
    }

    fn splitter_distance(&self) -> f32 {
        if !has_splitter(self.level) {
            return 0.;
        }
        let splitter = splitter_position(self.level);
        let mut distance = 0.;
        for pair in self.path.windows(2) {
            distance += pair[0].distance(pair[1]);
            if pair[1] == splitter {
                return distance;
            }
        }
        0.
    }

    pub(super) fn is_solved(&self) -> bool {
        self.won
    }

    // Only the capture harness calls this; normal play never auto-solves a level.
    pub(super) fn capture_demo(&mut self, level: usize) {
        self.level = level.min(LEVELS.len() - 1);
        self.completed = (1 << self.level) - 1;
        self.reset_board();
        self.mirrors = solution(self.level);
        self.started = true;
        self.retrace();
    }
}

fn trace(level: usize, mirrors: &[bool]) -> (Vec<Vec2>, bool) {
    let route = LEVELS[level];
    let source = route[0];
    let target = route[route.len() - 1];
    let positions = &route[1..route.len() - 1];
    let mut path = vec![Vec2::new(source.0 as f32, source.1 as f32)];
    if mirrors.len() != positions.len() {
        return (path, false);
    }
    let (mut x, mut y) = source;
    let (mut dx, mut dy) = (1_i8, 0_i8);
    let mut visited = Vec::new();
    for _ in 0..(BOARD as usize * BOARD as usize * 4 + 1) {
        if (x, y) == target {
            return (path, true);
        }
        if visited.contains(&(x, y, dx, dy)) {
            return (path, false);
        }
        visited.push((x, y, dx, dy));
        if let Some(index) = positions.iter().position(|cell| *cell == (x, y)) {
            (dx, dy) = if mirrors[index] { (-dy, -dx) } else { (dy, dx) };
        }
        let next = (x + dx, y + dy);
        if next.0 < 0 || next.1 < 0 || next.0 >= BOARD || next.1 >= BOARD {
            path.push(Vec2::new(
                x as f32 + dx as f32 * 0.5,
                y as f32 + dy as f32 * 0.5,
            ));
            return (path, false);
        }
        (x, y) = next;
        path.push(Vec2::new(x as f32, y as f32));
    }
    (path, false)
}

fn has_splitter(level: usize) -> bool {
    level >= 8
}

fn splitter_index(level: usize) -> usize {
    1.min(LEVELS[level].len().saturating_sub(3))
}

fn splitter_position(level: usize) -> Vec2 {
    let (x, y) = LEVELS[level][1 + splitter_index(level)];
    Vec2::new(x as f32, y as f32)
}

fn split_trace(level: usize, mirrors: &[bool]) -> Vec<Vec2> {
    if !has_splitter(level) || mirrors.len() != LEVELS[level].len() - 2 {
        return Vec::new();
    }
    let route = LEVELS[level];
    let split_at = 1 + splitter_index(level);
    let splitter = route[split_at];
    let primary = trace(level, mirrors).0;
    let Some(pair) = primary
        .windows(2)
        .find(|pair| pair[1] == Vec2::new(splitter.0 as f32, splitter.1 as f32))
    else {
        return Vec::new();
    };
    let incoming = (
        (pair[1].x - pair[0].x).round() as i8,
        (pair[1].y - pair[0].y).round() as i8,
    );
    let mirror_index = split_at - 1;
    let (mut dx, mut dy) = incoming;
    let (mut x, mut y) = splitter;
    let mut path = vec![Vec2::new(x as f32, y as f32)];
    let mut visited = Vec::new();
    for _ in 0..(BOARD as usize * BOARD as usize * 4 + 1) {
        if visited.contains(&(x, y, dx, dy)) {
            return path;
        }
        visited.push((x, y, dx, dy));
        if let Some(index) = route[1..route.len() - 1]
            .iter()
            .position(|cell| *cell == (x, y))
            .filter(|index| *index != mirror_index)
        {
            (dx, dy) = if mirrors[index] { (-dy, -dx) } else { (dy, dx) };
        }
        let next = (x + dx, y + dy);
        if next.0 < 0 || next.1 < 0 || next.0 >= BOARD || next.1 >= BOARD {
            path.push(Vec2::new(
                x as f32 + dx as f32 * 0.5,
                y as f32 + dy as f32 * 0.5,
            ));
            return path;
        }
        (x, y) = next;
        path.push(Vec2::new(x as f32, y as f32));
    }
    path
}

fn split_crystal_position(level: usize) -> Option<Vec2> {
    split_trace(level, &solution(level)).last().copied()
}

fn reaches_all_crystals(level: usize, mirrors: &[bool]) -> bool {
    let (primary_path, reaches_primary) = trace(level, mirrors);
    if !reaches_primary {
        return false;
    }
    if !has_splitter(level) {
        return true;
    }
    split_hits_crystal(level, mirrors) && primary_path.contains(&splitter_position(level))
}

fn split_hits_crystal(level: usize, mirrors: &[bool]) -> bool {
    let split_path = split_trace(level, mirrors);
    let Some(actual) = split_path.last().copied() else {
        return false;
    };
    let Some(target) = split_crystal_position(level) else {
        return false;
    };
    actual == target
        && (actual.x < 0.
            || actual.y < 0.
            || actual.x > BOARD as f32 - 1.
            || actual.y > BOARD as f32 - 1.)
}

// Landscape proportions follow the approved blue optical-board concept.
const DESIGN_SIZE: Vec2 = Vec2::new(1672., 941.);

fn light_path_portrait_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let scale = (width / 540.).min(height / 960.).max(0.1);
    let size = Vec2::new(540., 960.);
    let fill_narrow_phone_portrait = height / width > 960. / 540.;
    let game = &s.light_path;
    let route = LEVELS[game.level];
    let (_, primary_reached) = trace(game.level, &game.mirrors);
    let primary_lit = game.won || primary_reached;
    let split_lit =
        has_splitter(game.level) && (game.won || split_hits_crystal(game.level, &game.mirrors));
    let lit = usize::from(primary_lit) + usize::from(split_lit);
    let total = if has_splitter(game.level) { 2 } else { 1 };
    const BOARD_ORIGIN: Vec2 = Vec2::new(28., 158.);
    const BOARD_SIDE: f32 = 484.;
    let cell = BOARD_SIDE / BOARD as f32;

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.015, 0.045, 0.105)),
        ))
        .with_children(|root| {
            if fill_narrow_phone_portrait {
                let mut background = ImageNode::new(art.lightpath_background.clone());
                background.image_mode = NodeImageMode::Stretch;
                background.rect = Some(Rect::new(0., 56., 286., 941.));
                root.spawn((
                    background,
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    ZIndex(0),
                ));
            }
            root.spawn(Node {
                width: Val::Px(size.x * scale),
                height: Val::Px(size.y * scale),
                flex_shrink: 0.,
                ..default()
            })
            .with_children(|stage| {
                let mut background = ImageNode::new(art.lightpath_background.clone());
                background.image_mode = NodeImageMode::Stretch;
                background.rect = Some(Rect::new(0., 56., 286., 941.));
                stage.spawn((background, design_node(Vec2::ZERO, size, scale), ZIndex(0)));
                stage.spawn((
                    design_node(Vec2::ZERO, size, scale),
                    BackgroundColor(Color::srgba(0.01, 0.055, 0.12, 0.48)),
                    ZIndex(1),
                ));
                optical_portrait_panel(
                    stage,
                    Vec2::new(12., 12.),
                    Vec2::new(516., 102.),
                    scale,
                    2.5,
                );
                design_text_left(
                    stage,
                    art,
                    "光路小侦探",
                    Vec2::new(28., 22.),
                    Vec2::new(340., 38.),
                    27.,
                    Color::srgb(0.88, 0.96, 1.),
                    scale,
                );
                design_text_left(
                    stage,
                    art,
                    format!(
                        "第 {:02} / 12 关　·　点亮水晶 {lit} / {total}",
                        game.level + 1
                    ),
                    Vec2::new(28., 61.),
                    Vec2::new(360., 32.),
                    15.,
                    Color::srgb(0.67, 0.88, 0.98),
                    scale,
                );
                optical_panel(stage, Vec2::new(428., 29.), Vec2::new(82., 53.), scale);
                optical_hit(
                    stage,
                    Action::Library,
                    Vec2::new(428., 29.),
                    Vec2::new(82., 53.),
                    scale,
                );
                design_text(
                    stage,
                    art,
                    "返回",
                    Vec2::new(428., 29.),
                    Vec2::new(82., 53.),
                    19.,
                    Color::srgb(0.91, 0.98, 1.),
                    scale,
                );

                // Square touch board: same 7×7 route and hit targets, arranged for a phone.
                stage.spawn((
                    Node {
                        border: UiRect::all(Val::Px(3. * scale)),
                        ..design_node(
                            BOARD_ORIGIN - Vec2::splat(6.),
                            Vec2::splat(BOARD_SIDE + 12.),
                            scale,
                        )
                    },
                    BackgroundColor(Color::srgba(0.08, 0.24, 0.37, 0.96)),
                    BorderColor(Color::srgb(0.36, 0.79, 0.97)),
                    BorderRadius::all(Val::Px(13. * scale)),
                    ZIndex(1),
                ));
                stage.spawn((
                    Node {
                        border: UiRect::all(Val::Px(1.5 * scale)),
                        ..design_node(BOARD_ORIGIN, Vec2::splat(BOARD_SIDE), scale)
                    },
                    BackgroundColor(Color::srgba(0.015, 0.07, 0.15, 0.94)),
                    BorderColor(Color::srgb(0.31, 0.67, 0.86)),
                    BorderRadius::all(Val::Px(12. * scale)),
                    ZIndex(1),
                ));
                let frame_origin = BOARD_ORIGIN - Vec2::splat(6.);
                let frame_side = BOARD_SIDE + 12.;
                for (x, y) in [
                    (0., 0.),
                    (frame_side - 11., 0.),
                    (0., frame_side - 11.),
                    (frame_side - 11., frame_side - 11.),
                ] {
                    stage.spawn((
                        Node {
                            border: UiRect::all(Val::Px(1.5 * scale)),
                            ..design_node(frame_origin + Vec2::new(x, y), Vec2::splat(11.), scale)
                        },
                        BackgroundColor(Color::srgb(0.48, 0.72, 0.84)),
                        BorderColor(Color::srgb(0.18, 0.38, 0.54)),
                        BorderRadius::all(Val::Px(6. * scale)),
                        ZIndex(4),
                    ));
                }
                for n in 0..=BOARD {
                    stage.spawn((
                        design_node(
                            Vec2::new(BOARD_ORIGIN.x + n as f32 * cell, BOARD_ORIGIN.y),
                            Vec2::new(1.2, BOARD_SIDE),
                            scale,
                        ),
                        BackgroundColor(Color::srgba(0.28, 0.57, 0.76, 0.36)),
                        ZIndex(2),
                    ));
                    stage.spawn((
                        design_node(
                            BOARD_ORIGIN + Vec2::new(0., n as f32 * cell),
                            Vec2::new(BOARD_SIDE, 1.2),
                            scale,
                        ),
                        BackgroundColor(Color::srgba(0.28, 0.57, 0.76, 0.36)),
                        ZIndex(2),
                    ));
                }
                draw_portrait_beam(stage, game, scale, BOARD_ORIGIN, cell);
                let source = route[0];
                let target = *route.last().unwrap();
                let cell_center = |point: Vec2| {
                    BOARD_ORIGIN + Vec2::new((point.x + 0.5) * cell, (point.y + 0.5) * cell)
                };
                for (index, &(x, y)) in route[1..route.len() - 1].iter().enumerate() {
                    let center = cell_center(Vec2::new(x as f32, y as f32));
                    if has_splitter(game.level) && index == splitter_index(game.level) {
                        stage.spawn((
                            ImageNode::new(art.lightpath_splitter.clone()),
                            design_node(center - Vec2::new(25., 27.), Vec2::new(50., 54.), scale),
                            ZIndex(5),
                        ));
                    } else {
                        optical_object(
                            stage,
                            art,
                            if game.mirrors[index] { 0 } else { 1 },
                            center,
                            Vec2::new(48., 48.),
                            scale,
                            Color::WHITE,
                        );
                        optical_hit(
                            stage,
                            Action::LightRotate(index),
                            center - Vec2::splat(31.),
                            Vec2::splat(62.),
                            scale,
                        );
                    }
                }
                optical_object(
                    stage,
                    art,
                    2,
                    cell_center(Vec2::new(source.0 as f32, source.1 as f32)) - Vec2::new(23., 0.),
                    Vec2::new(56., 48.),
                    scale,
                    Color::WHITE,
                );
                if let Some(split_target) = split_crystal_position(game.level) {
                    optical_object(
                        stage,
                        art,
                        3,
                        cell_center(split_target),
                        Vec2::new(42., 54.),
                        scale,
                        if split_lit {
                            Color::WHITE
                        } else {
                            Color::srgb(0.72, 0.88, 0.95)
                        },
                    );
                }
                optical_object(
                    stage,
                    art,
                    3,
                    cell_center(Vec2::new(target.0 as f32, target.1 as f32)),
                    Vec2::new(42., 54.),
                    scale,
                    if primary_lit {
                        Color::WHITE
                    } else {
                        Color::srgb(0.72, 0.88, 0.95)
                    },
                );

                optical_portrait_panel(
                    stage,
                    Vec2::new(18., 670.),
                    Vec2::new(504., 268.),
                    scale,
                    2.,
                );
                design_text_left(
                    stage,
                    art,
                    format!("任务 · 让光线照到水晶 ({lit}/{total})"),
                    Vec2::new(34., 682.),
                    Vec2::new(472., 30.),
                    19.,
                    Color::srgb(0.88, 0.96, 1.),
                    scale,
                );
                design_text_left(
                    stage,
                    art,
                    if game.complete && !game.won {
                        "还有水晶未点亮，调整镜片再试"
                    } else {
                        "点按镜片旋转方向，观察光束变化。"
                    },
                    Vec2::new(34., 712.),
                    Vec2::new(472., 28.),
                    14.,
                    Color::srgb(0.66, 0.86, 0.97),
                    scale,
                );
                optical_portrait_panel(
                    stage,
                    Vec2::new(34., 749.),
                    Vec2::new(472., 68.),
                    scale,
                    1.5,
                );
                design_text_left(
                    stage,
                    art,
                    format!(
                        "◇   可旋转镜片 {} 枚",
                        game.mirrors.len() - if has_splitter(game.level) { 1 } else { 0 }
                    ),
                    Vec2::new(52., 755.),
                    Vec2::new(430., 28.),
                    17.,
                    Color::srgb(0.84, 0.96, 1.),
                    scale,
                );
                design_text_left(
                    stage,
                    art,
                    if has_splitter(game.level) {
                        "固定分光镜，同时点亮两枚水晶"
                    } else {
                        "逐次点击镜片，找到连接水晶的光路"
                    },
                    Vec2::new(52., 783.),
                    Vec2::new(430., 27.),
                    13.,
                    Color::srgb(0.68, 0.84, 0.96),
                    scale,
                );
                optical_portrait_panel(
                    stage,
                    Vec2::new(34., 833.),
                    Vec2::new(224., 78.),
                    scale,
                    1.5,
                );
                optical_hit(
                    stage,
                    Action::LightReset,
                    Vec2::new(34., 833.),
                    Vec2::new(224., 78.),
                    scale,
                );
                design_text(
                    stage,
                    art,
                    "重置镜片",
                    Vec2::new(34., 833.),
                    Vec2::new(224., 78.),
                    19.,
                    Color::WHITE,
                    scale,
                );
                optical_portrait_panel(
                    stage,
                    Vec2::new(282., 833.),
                    Vec2::new(224., 78.),
                    scale,
                    1.5,
                );
                if game.won {
                    optical_hit(
                        stage,
                        if game.level + 1 >= LEVELS.len() {
                            Action::Library
                        } else {
                            Action::LightNext
                        },
                        Vec2::new(282., 833.),
                        Vec2::new(224., 78.),
                        scale,
                    );
                }
                design_text(
                    stage,
                    art,
                    if game.won {
                        if game.level + 1 >= LEVELS.len() {
                            "返回游戏库"
                        } else {
                            "下一关  ›"
                        }
                    } else {
                        "关卡进度"
                    },
                    Vec2::new(282., 833.),
                    Vec2::new(224., 78.),
                    19.,
                    Color::WHITE,
                    scale,
                );
            });
        });
}

fn draw_portrait_beam(
    scene: &mut ChildSpawnerCommands,
    game: &LightPathGame,
    scale: f32,
    board_origin: Vec2,
    cell: f32,
) {
    if !game.started || game.path.len() < 2 {
        return;
    }
    let main = visible_beam_segments(&game.path, game.elapsed * 10.);
    let split = visible_beam_segments(
        &game.split_path,
        game.elapsed * 10. - game.splitter_distance(),
    );
    for (from, to) in main.iter().chain(split.iter()).copied() {
        let center =
            |point: Vec2| board_origin + Vec2::new((point.x + 0.5) * cell, (point.y + 0.5) * cell);
        let a = center(from);
        let b = center(to);
        let horizontal = (a.y - b.y).abs() < 0.01;
        for (thickness, color) in [
            (18., Color::srgba(1., 0.61, 0.02, 0.10)),
            (11., Color::srgba(1., 0.68, 0.02, 0.30)),
            (6., Color::srgb(1., 0.83, 0.10)),
            (3., Color::srgb(1., 0.98, 0.68)),
        ] {
            let (origin, size) = if horizontal {
                (
                    Vec2::new(a.x.min(b.x) - thickness * 0.5, a.y - thickness * 0.5),
                    Vec2::new((b.x - a.x).abs() + thickness, thickness),
                )
            } else {
                (
                    Vec2::new(a.x - thickness * 0.5, a.y.min(b.y) - thickness * 0.5),
                    Vec2::new(thickness, (b.y - a.y).abs() + thickness),
                )
            };
            scene.spawn((
                design_node(origin, size, scale),
                BackgroundColor(color),
                BorderRadius::all(Val::Px(thickness * scale * 0.5)),
                ZIndex(3),
            ));
        }
    }
}

pub(super) fn light_path_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let portrait = width < height;
    if portrait {
        light_path_portrait_ui(commands, s, art, width, height);
        return;
    }
    let (fit_width, fit_height) = if portrait {
        (height, width)
    } else {
        (width, height)
    };
    let scale = (fit_width / DESIGN_SIZE.x).min(fit_height / DESIGN_SIZE.y);
    let size = DESIGN_SIZE * scale;
    let game = &s.light_path;
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.015, 0.045, 0.105)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(size.x),
                    height: Val::Px(size.y),
                    flex_shrink: 0.,
                    position_type: PositionType::Relative,
                    ..default()
                },
                Transform::from_rotation(Quat::from_rotation_z(if portrait {
                    std::f32::consts::FRAC_PI_2
                } else {
                    0.
                })),
            ))
            .with_children(|scene| {
                scene.spawn((
                    ImageNode::new(art.lightpath_background.clone()),
                    design_node(Vec2::ZERO, DESIGN_SIZE, scale),
                    ZIndex(0),
                ));
                design_text(
                    scene,
                    art,
                    "光路小侦探",
                    Vec2::new(24., 8.),
                    Vec2::new(320., 44.),
                    30.,
                    Color::srgb(0.80, 0.93, 1.),
                    scale,
                );
                let primary_reached = game.won || trace(game.level, &game.mirrors).1;
                let split_reached = has_splitter(game.level)
                    && (game.won || split_hits_crystal(game.level, &game.mirrors));
                let lit_crystals = usize::from(primary_reached) + usize::from(split_reached);
                let crystal_total = if has_splitter(game.level) { 2 } else { 1 };
                design_text(
                    scene,
                    art,
                    format!("任务：点亮水晶  ({lit_crystals}/{crystal_total})"),
                    Vec2::new(370., 8.),
                    Vec2::new(600., 44.),
                    21.,
                    Color::srgb(0.78, 0.90, 1.),
                    scale,
                );
                design_text(
                    scene,
                    art,
                    format!("关卡 {:02} / 12", game.level + 1),
                    Vec2::new(1050., 8.),
                    Vec2::new(190., 44.),
                    20.,
                    Color::srgb(0.82, 0.92, 1.),
                    scale,
                );
                let route = LEVELS[game.level];
                let source = route[0];
                let target = route[route.len() - 1];
                let primary_lit = game.won || (game.complete && trace(game.level, &game.mirrors).1);
                let split_lit =
                    game.won || (game.complete && split_hits_crystal(game.level, &game.mirrors));
                optical_panel(scene, Vec2::new(1288., 126.), Vec2::new(360., 76.), scale);
                optical_panel(scene, Vec2::new(1288., 216.), Vec2::new(360., 76.), scale);
                optical_panel(scene, Vec2::new(1288., 306.), Vec2::new(360., 112.), scale);
                optical_object(
                    scene,
                    art,
                    0,
                    Vec2::new(1330., 164.),
                    Vec2::new(48., 48.),
                    scale,
                    Color::WHITE,
                );
                if has_splitter(game.level) {
                    scene.spawn((
                        ImageNode::new(art.lightpath_splitter.clone()),
                        design_node(Vec2::new(1308., 224.), Vec2::new(46., 60.), scale),
                        ZIndex(4),
                    ));
                } else {
                    optical_object(
                        scene,
                        art,
                        3,
                        Vec2::new(1330., 254.),
                        Vec2::new(38., 52.),
                        scale,
                        Color::WHITE,
                    );
                }
                if has_splitter(game.level) {
                    design_text(
                        scene,
                        art,
                        "固定分光镜 · 同时点亮两枚水晶",
                        Vec2::new(1288., 435.),
                        Vec2::new(360., 50.),
                        20.,
                        Color::srgb(0.76, 0.91, 1.),
                        scale,
                    );
                }
                design_text(
                    scene,
                    art,
                    "光学元件",
                    Vec2::new(1305., 72.),
                    Vec2::new(330., 44.),
                    26.,
                    Color::srgb(0.83, 0.94, 1.),
                    scale,
                );
                design_text(
                    scene,
                    art,
                    format!(
                        "可转镜片 {} 枚\n点击旋转反射方向",
                        game.mirrors.len() - if has_splitter(game.level) { 1 } else { 0 }
                    ),
                    Vec2::new(1370., 137.),
                    Vec2::new(264., 54.),
                    19.,
                    Color::srgb(0.75, 0.89, 1.),
                    scale,
                );
                design_text(
                    scene,
                    art,
                    if has_splitter(game.level) {
                        "分光镜 · 固定分出第二束光"
                    } else {
                        "先把光路接到目标水晶"
                    },
                    Vec2::new(1370., 225.),
                    Vec2::new(264., 54.),
                    18.,
                    Color::srgb(0.62, 0.82, 1.),
                    scale,
                );
                design_text(
                    scene,
                    art,
                    if game.complete && !game.won {
                        "重新摆镜片，让两条光路都接上水晶"
                    } else {
                        "观察光线方向，再点击镜片改变路径"
                    },
                    Vec2::new(1300., 326.),
                    Vec2::new(335., 76.),
                    18.,
                    Color::srgb(0.68, 0.83, 0.98),
                    scale,
                );
                draw_beam(scene, game, scale);
                for (index, &(x, y)) in route[1..route.len() - 1].iter().enumerate() {
                    let center = cell_px(Vec2::new(x as f32, y as f32));
                    if has_splitter(game.level) && index == splitter_index(game.level) {
                        scene.spawn((
                            ImageNode::new(art.lightpath_splitter.clone()),
                            design_node(center - Vec2::new(39., 42.), Vec2::new(78., 84.), scale),
                            ZIndex(4),
                        ));
                    } else {
                        optical_object(
                            scene,
                            art,
                            if game.mirrors[index] { 0 } else { 1 },
                            center,
                            Vec2::new(70., 74.),
                            scale,
                            Color::WHITE,
                        );
                    }
                    if !has_splitter(game.level) || index != splitter_index(game.level) {
                        optical_hit(
                            scene,
                            Action::LightRotate(index),
                            center - Vec2::new(46., 44.),
                            Vec2::new(92., 88.),
                            scale,
                        );
                    }
                }
                optical_object(
                    scene,
                    art,
                    2,
                    cell_px(Vec2::new(source.0 as f32, source.1 as f32)) - Vec2::new(41., 0.),
                    Vec2::new(86., 70.),
                    scale,
                    Color::WHITE,
                );
                if let Some(target) = split_crystal_position(game.level) {
                    optical_object(
                        scene,
                        art,
                        3,
                        cell_px(target),
                        Vec2::new(62., 82.),
                        scale,
                        if split_lit {
                            Color::WHITE
                        } else {
                            Color::srgb(0.78, 0.90, 0.91)
                        },
                    );
                }
                optical_object(
                    scene,
                    art,
                    3,
                    cell_px(Vec2::new(target.0 as f32, target.1 as f32)),
                    Vec2::new(62., 82.),
                    scale,
                    if primary_lit {
                        Color::WHITE
                    } else {
                        Color::srgb(0.78, 0.90, 0.91)
                    },
                );
                optical_hit(
                    scene,
                    Action::Library,
                    Vec2::new(24., 875.),
                    Vec2::new(140., 50.),
                    scale,
                );
                design_text(
                    scene,
                    art,
                    "‹ 返回",
                    Vec2::new(24., 875.),
                    Vec2::new(140., 50.),
                    20.,
                    Color::srgb(0.88, 0.95, 1.),
                    scale,
                );
                optical_hit(
                    scene,
                    Action::Help,
                    Vec2::new(322., 875.),
                    Vec2::new(140., 50.),
                    scale,
                );
                design_text(
                    scene,
                    art,
                    "? 玩法说明",
                    Vec2::new(322., 875.),
                    Vec2::new(140., 50.),
                    17.,
                    Color::srgb(0.88, 0.95, 1.),
                    scale,
                );
                if game.won {
                    let last = game.level + 1 == LEVELS.len();
                    let subtitle = if last {
                        "12 关全部完成".to_owned()
                    } else {
                        format!("第 {} 关已解锁", game.level + 2)
                    };
                    design_text(
                        scene,
                        art,
                        subtitle,
                        Vec2::new(515., 875.),
                        Vec2::new(400., 46.),
                        23.,
                        Color::srgb(0.75, 0.95, 1.),
                        scale,
                    );
                    design_text(
                        scene,
                        art,
                        if last {
                            "返回游戏库"
                        } else {
                            "下一关  ›"
                        },
                        Vec2::new(1450., 865.),
                        Vec2::new(180., 58.),
                        if last { 24. } else { 27. },
                        Color::srgb(0.91, 0.97, 1.),
                        scale,
                    );
                    optical_hit(
                        scene,
                        Action::LightReset,
                        Vec2::new(1275., 865.),
                        Vec2::new(165., 58.),
                        scale,
                    );
                    design_text(
                        scene,
                        art,
                        "重置",
                        Vec2::new(1275., 865.),
                        Vec2::new(165., 58.),
                        20.,
                        Color::srgb(0.85, 0.93, 1.),
                        scale,
                    );
                    optical_hit(
                        scene,
                        if last {
                            Action::Library
                        } else {
                            Action::LightNext
                        },
                        Vec2::new(1450., 865.),
                        Vec2::new(180., 58.),
                        scale,
                    );
                } else {
                    if game.complete {
                        design_text(
                            scene,
                            art,
                            "还有水晶未点亮，调整镜片再试",
                            Vec2::new(1288., 640.),
                            Vec2::new(360., 70.),
                            19.,
                            Color::srgb(0.95, 0.75, 0.68),
                            scale,
                        );
                    }
                    optical_hit(
                        scene,
                        Action::LightReset,
                        Vec2::new(166., 875.),
                        Vec2::new(140., 50.),
                        scale,
                    );
                    design_text(
                        scene,
                        art,
                        "重置",
                        Vec2::new(166., 875.),
                        Vec2::new(140., 50.),
                        20.,
                        Color::srgb(0.88, 0.95, 1.),
                        scale,
                    );
                }
            });
        });
}

fn design_text(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    origin: Vec2,
    size: Vec2,
    font_size: f32,
    color: Color,
    scale: f32,
) {
    parent
        .spawn((design_node(origin, size, scale), ZIndex(5)))
        .insert(Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..design_node(origin, size, scale)
        })
        .with_children(|container| {
            label(container, art, text, font_size * scale, color);
        });
}

fn design_text_left(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    origin: Vec2,
    size: Vec2,
    font_size: f32,
    color: Color,
    scale: f32,
) {
    parent
        .spawn((design_node(origin, size, scale), ZIndex(5)))
        .insert(Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::FlexStart,
            ..design_node(origin, size, scale)
        })
        .with_children(|container| {
            label(container, art, text, font_size * scale, color);
        });
}

fn design_node(origin: Vec2, size: Vec2, scale: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(origin.x * scale),
        top: Val::Px(origin.y * scale),
        width: Val::Px(size.x * scale),
        height: Val::Px(size.y * scale),
        ..default()
    }
}

fn optical_hit(
    parent: &mut ChildSpawnerCommands,
    action: Action,
    origin: Vec2,
    size: Vec2,
    scale: f32,
) {
    parent.spawn((
        Button,
        action,
        design_node(origin, size, scale),
        BackgroundColor(Color::NONE),
        ZIndex(10),
    ));
}

fn optical_panel(parent: &mut ChildSpawnerCommands, origin: Vec2, size: Vec2, scale: f32) {
    parent.spawn((
        design_node(origin, size, scale),
        BackgroundColor(Color::srgba(0.025, 0.13, 0.24, 0.82)),
        BorderColor(Color::srgba(0.22, 0.66, 0.92, 0.82)),
        BorderRadius::all(Val::Px(14. * scale)),
        ZIndex(1),
    ));
}

fn optical_portrait_panel(
    parent: &mut ChildSpawnerCommands,
    origin: Vec2,
    size: Vec2,
    scale: f32,
    border_width: f32,
) {
    parent.spawn((
        Node {
            border: UiRect::all(Val::Px(border_width * scale)),
            ..design_node(origin, size, scale)
        },
        BackgroundColor(Color::srgba(0.025, 0.13, 0.24, 0.82)),
        BorderColor(Color::srgb(0.22, 0.73, 0.94)),
        BorderRadius::all(Val::Px(14. * scale)),
        ZIndex(1),
    ));
}

fn optical_object(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    index: usize,
    center: Vec2,
    size: Vec2,
    scale: f32,
    tint: Color,
) {
    // Tight sprite sampling preserves transparent padding without changing the source atlas.
    let bounds = [
        (50., 70., 540., 585.),
        (690., 70., 1180., 585.),
        (70., 815., 530., 1170.),
        (760., 680., 1090., 1200.),
    ];
    let (x0, y0, x1, y1) = bounds[index];
    let mut image = ImageNode::new(art.lightpath_objects.clone());
    image.rect = Some(Rect::new(x0, y0, x1, y1));
    image.color = tint;
    parent.spawn((
        image,
        design_node(center - size * 0.5, size, scale),
        ZIndex(4),
    ));
}

fn draw_beam(scene: &mut ChildSpawnerCommands, game: &LightPathGame, scale: f32) {
    if !game.started || game.path.len() < 2 {
        return;
    }
    let segments = visible_beam_segments(&game.path, game.elapsed * 10.);
    let split_segments = visible_beam_segments(
        &game.split_path,
        game.elapsed * 10. - game.splitter_distance(),
    );
    let head = segments
        .last()
        .map(|segment| segment.1)
        .unwrap_or(game.path[0]);
    for (from, end) in segments.iter().chain(split_segments.iter()).copied() {
        let a = cell_px(from);
        let b = cell_px(end);
        for (thickness, color) in [
            (32., Color::srgba(1., 0.61, 0.02, 0.08)),
            (24., Color::srgba(1., 0.61, 0.02, 0.12)),
            (16., Color::srgba(1., 0.65, 0.02, 0.25)),
            (9., Color::srgba(1., 0.74, 0.02, 0.55)),
            (5., Color::srgb(1., 0.86, 0.12)),
            (3., Color::srgb(1., 0.98, 0.65)),
        ] {
            let thickness = thickness * 0.70;
            let horizontal = (a.y - b.y).abs() < 0.01;
            let (origin, size) = if horizontal {
                (
                    Vec2::new(a.x.min(b.x) - thickness * 0.5, a.y - thickness * 0.5),
                    Vec2::new((b.x - a.x).abs() + thickness, thickness),
                )
            } else {
                (
                    Vec2::new(a.x - thickness * 0.5, a.y.min(b.y) - thickness * 0.5),
                    Vec2::new(thickness, (b.y - a.y).abs() + thickness),
                )
            };
            scene.spawn((
                design_node(origin, size, scale),
                BackgroundColor(color),
                BorderRadius::all(Val::Px(thickness * scale * 0.5)),
                ZIndex(2),
            ));
        }
    }
    if game.won {
        let center = cell_px(head);
        let diameter = 35. + (game.pulse_time * 4.).sin() * 6.;
        scene.spawn((
            design_node(
                center - Vec2::splat(diameter * 0.5),
                Vec2::splat(diameter),
                scale,
            ),
            BackgroundColor(Color::srgba(0.31, 1., 0.89, 0.15)),
            BorderRadius::all(Val::Percent(50.)),
            ZIndex(3),
        ));
    }
}

fn visible_beam_segments(path: &[Vec2], mut remaining: f32) -> Vec<(Vec2, Vec2)> {
    let mut segments: Vec<(Vec2, Vec2)> = Vec::new();
    for pair in path.windows(2) {
        let distance = pair[0].distance(pair[1]);
        if distance <= 0.0001 {
            continue;
        }
        let shown = remaining.clamp(0., distance);
        let end = pair[0].lerp(pair[1], shown / distance);
        if shown > 0.001 {
            // Draw one continuous stroke between reflections: per-cell strokes
            // would stack their halos into bright dots at every grid boundary.
            if let Some(last) = segments.last_mut().filter(|last| {
                last.1.distance(pair[0]) < 0.001
                    && (last.1 - last.0)
                        .normalize()
                        .distance((end - pair[0]).normalize())
                        < 0.001
            }) {
                last.1 = end;
            } else {
                segments.push((pair[0], end));
            }
        }
        if remaining <= distance {
            break;
        }
        remaining -= distance;
    }
    segments
}

fn cell_px(point: Vec2) -> Vec2 {
    // Cell centers match the 7×7 inset grid in blue-optics-board-v2.
    Vec2::new(368. + point.x * 105., 170. + point.y * 105.)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solve(game: &mut LightPathGame) {
        for (index, desired) in solution(game.level).into_iter().enumerate() {
            if game.mirrors[index] != desired {
                game.rotate(index);
            }
        }
        assert!(game.reaches_crystal);
        assert!(!game.won, "unlock must wait for the beam animation");
        game.advance(100.);
        assert!(game.won);
    }

    #[test]
    fn all_twelve_levels_have_one_solution_using_every_mirror() {
        let mut layouts = std::collections::HashSet::new();
        for (level, route) in LEVELS.iter().enumerate() {
            assert!(layouts.insert(route.to_vec()));
            let count = route.len() - 2;
            let expected = if level < 2 {
                2
            } else if level < 6 {
                4
            } else {
                6
            };
            assert_eq!(count, expected);
            assert!(
                route
                    .iter()
                    .all(|&(x, y)| (0..BOARD).contains(&x) && (0..BOARD).contains(&y))
            );
            let mut solutions = Vec::new();
            for mask in 0..(1 << count) {
                let mirrors: Vec<_> = (0..count).map(|i| mask & (1 << i) != 0).collect();
                let (path, reaches) = trace(level, &mirrors);
                assert!(path.len() <= BOARD as usize * BOARD as usize * 4 + 2);
                if reaches {
                    for &(x, y) in &route[1..route.len() - 1] {
                        assert!(
                            path.contains(&Vec2::new(x as f32, y as f32)),
                            "level {} has a shortcut",
                            level + 1
                        );
                    }
                    solutions.push(mirrors);
                }
            }
            assert_eq!(solutions, vec![solution(level)], "level {}", level + 1);
            let initial: Vec<_> = solution(level).into_iter().map(|v| !v).collect();
            assert!(!trace(level, &initial).1);
        }
    }

    #[test]
    fn campaign_cannot_skip_and_replay_does_not_clear_unlocks() {
        let mut game = LightPathGame::fresh(None);
        for level in 0..LEVELS.len() {
            assert_eq!(game.level, level);
            assert!(!game.won);
            game.next_level();
            assert_eq!(game.level, level);
            solve(&mut game);
            let completed = game.completed;
            assert_eq!(completed, (1 << (level + 1)) - 1);
            game.reset();
            assert_eq!(game.level, level);
            assert_eq!(game.completed, completed);
            assert!(!game.won);
            solve(&mut game);
            game.next_level();
        }
        assert_eq!(game.level, 11);
        assert!(game.won);
        assert_eq!(game.completed, 4095);
    }

    #[test]
    fn saved_mid_puzzle_completed_and_next_level_states_restore() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let directory =
            std::env::temp_dir().join(format!("lightpath-test-{}-{unique}", std::process::id()));
        let path = directory.join("progress.json");
        let mut game = LightPathGame::load(path.clone());
        assert_eq!(game.level, 0);
        game.rotate(0);
        let resumed = LightPathGame::load(path.clone());
        assert_eq!(resumed.mirrors, game.mirrors);
        assert_eq!(resumed.level, 0);
        assert!(!resumed.won);
        solve(&mut game);
        let mut resumed = LightPathGame::load(path.clone());
        assert!(resumed.won);
        assert_eq!(resumed.completed, 1);
        resumed.next_level();
        let resumed = LightPathGame::load(path.clone());
        assert_eq!(resumed.level, 1);
        assert_eq!(resumed.completed, 1);
        assert!(!resumed.won);
        fs::write(&path, b"{truncated").unwrap();
        assert_eq!(LightPathGame::load(path.clone()).level, 0);
        let invalid = LightPathProgress {
            version: 1,
            level: 11,
            completed: 0,
            mirrors: solution(11),
            started: true,
            won: false,
        };
        fs::write(&path, serde_json::to_vec(&invalid).unwrap()).unwrap();
        assert_eq!(LightPathGame::load(path).level, 0);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn visible_rays_are_continuous_and_only_turn_on_mirrors() {
        let mut game = LightPathGame::fresh(None);
        for level in 0..LEVELS.len() {
            game.level = level;
            game.reset_board();
            solve(&mut game);
            let segments = visible_beam_segments(&game.path, game.elapsed * 10.);
            assert_eq!(segments.len(), game.mirrors.len() + 1);
            for (index, &(from, to)) in segments.iter().enumerate() {
                let a = cell_px(from);
                let b = cell_px(to);
                assert!((a.x - b.x).abs() < 0.001 || (a.y - b.y).abs() < 0.001);
                if index + 1 < segments.len() {
                    assert_eq!(to, segments[index + 1].0);
                }
            }
            let saved = game.mirrors.clone();
            game.rotate(0);
            assert_eq!(
                game.mirrors, saved,
                "completed board is frozen until replay"
            );
        }
    }
}
