use super::*;

pub(super) const LEVELS: [(&str, [&str; 8]); 6] = [
    (
        "仓库入门",
        [
            "########", "#@#  . #", "# #$ # #", "#      #", "# # $# #", "# #  . #", "#      #",
            "########",
        ],
    ),
    (
        "绕过货架",
        [
            "########", "#    . #", "# # # .#", "# #$   #", "# # $# #", "#@     #", "#      #",
            "########",
        ],
    ),
    (
        "转角搬运",
        [
            "########", "#..#   #", "#   $# #", "#      #", "## $ # #", "#    # #", "#     @#",
            "########",
        ],
    ),
    (
        "双箱协作",
        [
            "########", "#@#  # #", "# #  # #", "#  $$  #", "# #    #", "#  # ..#", "#      #",
            "########",
        ],
    ),
    (
        "窄道调度",
        [
            "########", "#     .#", "# #$## #", "# #    #", "# # $  #", "#   ##.#", "#@     #",
            "########",
        ],
    ),
    (
        "仓库挑战",
        [
            "########", "#@    .#", "# ## # #", "#  $   #", "# # $  #", "#  ##  #", "#.     #",
            "########",
        ],
    ),
];

type Position = (i8, i8);
#[derive(Clone)]
struct SokobanStep {
    player: Position,
    crates: Vec<Position>,
    moves: u32,
}

pub(super) struct SokobanGame {
    pub(super) player: Position,
    pub(super) crates: Vec<Position>,
    pub(super) moves: u32,
    pub(super) won: bool,
    pub(super) level: usize,
    pub(super) choosing: bool,
    completed: [bool; 6],
    history: Vec<SokobanStep>,
    pub(super) feedback: String,
}

impl SokobanGame {
    pub(super) fn new() -> Self {
        let completed = fs::read(save_directory().join("sokoban-v1.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<[bool; 6]>(&bytes).ok())
            .unwrap_or([false; 6]);
        let mut game = Self {
            player: (1, 1),
            crates: vec![],
            moves: 0,
            won: false,
            level: 0,
            choosing: false,
            completed,
            history: vec![],
            feedback: String::new(),
        };
        game.reset();
        game
    }
    pub(super) fn completed_levels(&self) -> &[bool; 6] {
        &self.completed
    }
    pub(super) fn is_dead_crate(&self, p: Position) -> bool {
        !self.target(p) && self.dead_corner(p)
    }
    fn persist_progress(&self) {
        if let Ok(bytes) = serde_json::to_vec(&self.completed) {
            let dir = save_directory();
            let _ = fs::create_dir_all(&dir)
                .and_then(|_| fs::write(dir.join("sokoban-v1.json"), bytes));
        }
    }
    pub(super) fn reset(&mut self) {
        self.crates.clear();
        for (y, row) in LEVELS[self.level].1.iter().enumerate() {
            for (x, tile) in row.bytes().enumerate() {
                match tile {
                    b'@' => self.player = (x as i8, y as i8),
                    b'$' => self.crates.push((x as i8, y as i8)),
                    _ => {}
                }
            }
        }
        self.moves = 0;
        self.won = false;
        self.choosing = false;
        self.history.clear();
        self.feedback.clear();
    }
    pub(super) fn select_level(&mut self, level: usize) {
        if level < LEVELS.len() {
            self.level = level;
            self.reset();
        }
    }
    #[cfg(debug_assertions)]
    pub(super) fn capture_demo(&mut self, state: &str) {
        if state == "selection" {
            self.choosing = true;
            return;
        }
        let route = if state == "last" {
            self.select_level(5);
            "DDRRDRLURRDDURUUDDDDLLLL"
        } else if state == "win" {
            "DDRRRUULDRDDLDDLLUUURRDDRUUULUR"
        } else if state == "playing" {
            "DDRRRUULDRDD"
        } else {
            return;
        };
        for c in route.bytes() {
            let (dx, dy) = match c {
                b'U' => (0, -1),
                b'D' => (0, 1),
                b'L' => (-1, 0),
                _ => (1, 0),
            };
            self.move_player(dx, dy);
        }
    }
    pub(super) fn next(&mut self) {
        if !self.won || self.choosing {
            return;
        }
        if self.level + 1 < LEVELS.len() {
            self.select_level(self.level + 1);
        } else {
            self.choosing = true;
        }
    }
    pub(super) fn undo(&mut self) -> bool {
        if self.choosing {
            return false;
        }
        if let Some(step) = self.history.pop() {
            self.player = step.player;
            self.crates = step.crates;
            self.moves = step.moves;
            self.won = false;
            self.feedback = "已撤回一步，重新规划路线。".into();
            return true;
        }
        false
    }
    pub(super) fn wall(&self, (x, y): Position) -> bool {
        !(0..8).contains(&x)
            || !(0..8).contains(&y)
            || LEVELS[self.level].1[y as usize].as_bytes()[x as usize] == b'#'
    }
    pub(super) fn target(&self, (x, y): Position) -> bool {
        (0..8).contains(&x)
            && (0..8).contains(&y)
            && LEVELS[self.level].1[y as usize].as_bytes()[x as usize] == b'.'
    }
    pub(super) fn delivered(&self) -> usize {
        self.crates.iter().filter(|&&p| self.target(p)).count()
    }
    pub(super) fn can_undo(&self) -> bool {
        !self.history.is_empty() && !self.won
    }
    fn dead_corner(&self, (x, y): Position) -> bool {
        if self.target((x, y)) {
            return false;
        }
        let vertical = self.wall((x, y - 1)) || self.wall((x, y + 1));
        let horizontal = self.wall((x - 1, y)) || self.wall((x + 1, y));
        vertical && horizontal
    }
    pub(super) fn move_player(&mut self, dx: i8, dy: i8) -> bool {
        if self.won || self.choosing || !matches!((dx, dy), (1, 0) | (-1, 0) | (0, 1) | (0, -1)) {
            return false;
        }
        let next = (self.player.0 + dx, self.player.1 + dy);
        if self.wall(next) {
            return false;
        }
        let index = self.crates.iter().position(|&p| p == next);
        let pushed = (next.0 + dx, next.1 + dy);
        if index.is_some() && (self.wall(pushed) || self.crates.contains(&pushed)) {
            return false;
        }
        self.history.push(SokobanStep {
            player: self.player,
            crates: self.crates.clone(),
            moves: self.moves,
        });
        if let Some(index) = index {
            self.crates[index] = pushed;
            self.feedback = if self.dead_corner(pushed) {
                "箱子进了死角！按撤销重排路线。".into()
            } else if self.target(pushed) {
                "箱子到达目标格！继续安排剩余路线。".into()
            } else {
                String::new()
            };
        } else {
            self.feedback.clear();
        }
        self.player = next;
        self.moves += 1;
        self.won = self.delivered() == self.crates.len();
        if self.won {
            self.completed[self.level] = true;
            self.persist_progress();
        }
        true
    }
}

// All artwork is sampled from the approved 1536×1024 design. The board is
// redrawn from independent wall, floor, worker, goal and crate tiles each turn.
// Shared coordinates keep rendered controls and their hit regions aligned.
fn sokoban_rect(rect: [f32; 4], scale: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(rect[0] * scale),
        top: Val::Px(rect[1] * scale),
        width: Val::Px(rect[2] * scale),
        height: Val::Px(rect[3] * scale),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn sokoban_landscape_board(stage_width: f32, scale: f32) -> (f32, f32, f32) {
    let button_side = (44. / scale).clamp(44., 220.);
    let controls_left = stage_width - 16. - button_side * 2. - 16.;
    // Target 86% of the stage height, shrinking only when the two compact
    // 44px edge targets would otherwise collide with the square playfield.
    let side = 880_f32.min((controls_left - 32.).max(1.));
    let x = ((stage_width - side) * 0.5).max(0.);
    (x, 132., side)
}
fn sokoban_image(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    source: [f32; 4],
    destination: [f32; 4],
    scale: f32,
) {
    let mut image = ImageNode::new(art.sokoban_atlas.clone());
    image.rect = Some(Rect::new(
        source[0],
        source[1],
        source[0] + source[2],
        source[1] + source[3],
    ));
    image.image_mode = NodeImageMode::Stretch;
    parent.spawn((
        sokoban_rect(destination, scale),
        image,
        bevy::ui::FocusPolicy::Pass,
    ));
}
fn sokoban_text(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    rect: [f32; 4],
    text: impl Into<String>,
    size: f32,
    scale: f32,
) {
    sokoban_text_with_color(
        parent,
        art,
        rect,
        text,
        size,
        scale,
        Color::srgb(0.055, 0.17, 0.27),
    );
}

fn sokoban_text_with_color(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    rect: [f32; 4],
    text: impl Into<String>,
    size: f32,
    scale: f32,
    color: Color,
) {
    parent
        .spawn((sokoban_rect(rect, scale), bevy::ui::FocusPolicy::Pass))
        .with_children(|p| label(p, art, text, size * scale, color));
}
#[derive(Component)]
pub(super) struct SokobanHotspot;

#[derive(Component)]
pub(super) struct SokobanBoard;

#[derive(Resource, Default)]
pub(super) struct SokobanSwipe {
    start: Option<(Option<u64>, Vec2)>,
}

fn sokoban_swipe_direction(delta: Vec2, tile_size: f32, scale: f32) -> Option<(i8, i8)> {
    if delta.length() < (tile_size * 0.22).max(18. * scale) {
        return None;
    }
    if delta.x.abs() >= delta.y.abs() {
        Some((if delta.x > 0. { 1 } else { -1 }, 0))
    } else {
        Some((0, if delta.y > 0. { 1 } else { -1 }))
    }
}

pub(super) fn sokoban_swipe_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    boards: Query<(&ComputedNode, &GlobalTransform), With<SokobanBoard>>,
    mut swipe: ResMut<SokobanSwipe>,
    mut session: ResMut<Session>,
) {
    if session.mode != GameMode::Sokoban
        || session.library_open
        || session.help_open
        || session.sokoban.choosing
        || session.sokoban.won
    {
        swipe.start = None;
        return;
    }
    let Ok(window) = windows.single() else {
        swipe.start = None;
        return;
    };
    let Ok((board, transform)) = boards.single() else {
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
            let bounds = Rect::from_center_size(transform.translation().truncate(), board.size());
            if bounds.contains(point) {
                swipe.start = Some((pointer_id, point));
            }
        }
    }
    let Some((pointer_id, start)) = swipe.start else {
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
    let current = if let Some(pointer_id) = pointer_id {
        touches
            .iter()
            .find(|touch| touch.id() == pointer_id)
            .map(|touch| touch.position() * scale)
            .or_else(|| {
                touches
                    .iter_just_released()
                    .find(|touch| touch.id() == pointer_id)
                    .map(|touch| touch.position() * scale)
            })
    } else if mouse.pressed(MouseButton::Left) || mouse.just_released(MouseButton::Left) {
        window.cursor_position().map(|point| point * scale)
    } else {
        None
    };
    let released = if let Some(pointer_id) = pointer_id {
        touches.iter_just_released().any(|t| t.id() == pointer_id)
    } else {
        mouse.just_released(MouseButton::Left)
    };
    if let Some(end) = current {
        let tile = (board.size().x.min(board.size().y) - 24.) / 8.;
        if let Some((dx, dy)) = sokoban_swipe_direction(end - start, tile, scale) {
            if session.sokoban.move_player(dx, dy) {
                session.ui_dirty = true;
            }
            swipe.start = if released {
                None
            } else {
                Some((pointer_id, end))
            };
            return;
        }
    }
    if released {
        swipe.start = None;
    }
}

fn sokoban_hotspot(parent: &mut ChildSpawnerCommands, action: Action, rect: [f32; 4], scale: f32) {
    parent.spawn((
        Button,
        action,
        SokobanHotspot,
        sokoban_rect(rect, scale),
        BackgroundColor(Color::NONE),
        BorderRadius::all(Val::Px(26. * scale)),
        ZIndex(5),
    ));
}

fn sokoban_overlay_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    rect: [f32; 4],
    text: &str,
    action: Action,
    scale: f32,
) {
    parent.spawn((
        sokoban_rect(rect, scale),
        BackgroundColor(Color::srgba(0.88, 0.76, 0.57, 0.88)),
        BorderColor(Color::srgba(0.36, 0.25, 0.16, 0.7)),
        BorderRadius::all(Val::Px(18. * scale)),
    ));
    sokoban_text(parent, art, rect, text, 34., scale);
    sokoban_hotspot(parent, action, rect, scale);
}
pub(super) fn sokoban_feedback(
    mut buttons: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<SokobanHotspot>),
    >,
) {
    for (interaction, mut color) in &mut buttons {
        color.0 = match interaction {
            Interaction::Pressed => Color::srgba(0., 0.08, 0.15, 0.20),
            Interaction::Hovered => Color::srgba(1., 1., 1., 0.12),
            Interaction::None => Color::NONE,
        };
    }
}
fn sokoban_panel_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    rect: [f32; 4],
    text: impl Into<String>,
    action: Action,
    scale: f32,
    active: bool,
) {
    let color = if active {
        Color::srgba(0.12, 0.47, 0.49, 0.66)
    } else {
        Color::srgba(0.24, 0.48, 0.66, 0.52)
    };
    parent
        .spawn((
            sokoban_rect(rect, scale),
            BackgroundColor(color),
            BorderRadius::all(Val::Px(12. * scale)),
            BorderColor(Color::srgba(0.62, 0.77, 0.76, 0.45)),
        ))
        .with_children(|p| {
            label(
                p,
                art,
                text,
                if matches!(action, Action::SokobanNext) {
                    42. * scale
                } else {
                    28. * scale
                },
                Color::WHITE,
            )
        });
    sokoban_hotspot(parent, action, rect, scale);
}

fn sokoban_modal_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    rect: [f32; 4],
    text: impl Into<String>,
    action: Action,
    active: bool,
) {
    let text = text.into();
    let font_size = (rect[2] * 0.82 / text.chars().count().max(1) as f32).clamp(15., 22.);
    let color = if active {
        Color::srgb(0.12, 0.47, 0.49)
    } else {
        Color::srgb(0.24, 0.48, 0.66)
    };
    parent
        .spawn((
            sokoban_rect(rect, 1.),
            BackgroundColor(color),
            BorderRadius::all(Val::Px(24.)),
            BorderColor(Color::srgb(0.62, 0.77, 0.76)),
            ZIndex(11),
        ))
        .with_children(|p| label(p, art, text, font_size, Color::WHITE));
    parent.spawn((
        Button,
        action,
        SokobanHotspot,
        sokoban_rect(rect, 1.),
        BackgroundColor(Color::NONE),
        BorderRadius::all(Val::Px(26.)),
        ZIndex(12),
    ));
}

fn sokoban_disabled_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    rect: [f32; 4],
    text: &str,
) {
    parent
        .spawn((
            sokoban_rect(rect, 1.),
            BackgroundColor(Color::srgb(0.46, 0.49, 0.52)),
            BorderColor(Color::srgb(0.66, 0.68, 0.69)),
            BorderRadius::all(Val::Px(16.)),
        ))
        .with_children(|button| {
            label(button, art, text, 16., Color::srgb(0.83, 0.85, 0.86));
        });
}

pub(super) fn sokoban_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    super::warm_puzzle_ui::sokoban_ui(commands, s, art, width, height);
}

#[allow(dead_code)]
fn _legacy_sokoban_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    let g = &s.sokoban;
    if height > width {
        sokoban_portrait_ui(commands, s, art, width, height);
        return;
    }
    let scale = height / 1024.;
    let stage_width = width / scale;
    let button_side = (44. / scale).clamp(44., 220.);
    let left_button_x = 16.;
    let right_button_x = stage_width - 16. - button_side;
    let undo_button_x = right_button_x - button_side - 16.;
    let bottom_button_y = 1024. - 16. - button_side;
    let (board_x, board_y, board_side) = sokoban_landscape_board(stage_width, scale);
    let cell = board_side / 8.;
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.34, 0.22, 0.13)),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Px(stage_width * scale),
                height: Val::Px(1024. * scale),
                flex_shrink: 0.,
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|stage| {
                stage.spawn((
                    sokoban_rect([0., 0., stage_width, 1024.], scale),
                    BackgroundColor(Color::srgb(0.31, 0.22, 0.16)),
                ));
                for plank in 0..16 {
                    stage.spawn((
                        sokoban_rect([0., plank as f32 * 64., stage_width, 2.], scale),
                        BackgroundColor(Color::srgba(0.12, 0.075, 0.045, 0.18)),
                    ));
                }
                // Use only the edge-shelf crops from the former atlas. Its old
                // central board and large control panel are excluded from the
                // new full-bleed landscape composition.
                sokoban_image(
                    stage,
                    art,
                    [0., 120., 180., 904.],
                    [0., 0., 136., 1024.],
                    scale,
                );
                sokoban_image(
                    stage,
                    art,
                    [1450., 120., 86., 904.],
                    [stage_width - 136., 0., 136., 1024.],
                    scale,
                );
                stage.spawn((
                    SokobanBoard,
                    sokoban_rect(
                        [
                            board_x - 12.,
                            board_y - 12.,
                            board_side + 24.,
                            board_side + 24.,
                        ],
                        scale,
                    ),
                    BackgroundColor(Color::srgb(0.26, 0.18, 0.12)),
                    BorderColor(Color::srgb(0.58, 0.40, 0.25)),
                    BorderRadius::all(Val::Px(14. * scale)),
                ));
                for y in 0..8_i8 {
                    for x in 0..8_i8 {
                        let p = (x, y);
                        let tile = if g.wall(p) {
                            [400., 290., 96., 96.]
                        } else if g.crates.contains(&p) {
                            [496., 290., 96., 96.]
                        } else if g.player == p {
                            [305., 193., 95., 108.]
                        } else if g.target(p) {
                            [687., 193., 96., 96.]
                        } else {
                            [496., 386., 96., 96.]
                        };
                        let rect = [
                            board_x + x as f32 * cell,
                            board_y + y as f32 * cell,
                            cell,
                            cell,
                        ];
                        sokoban_image(stage, art, tile, rect, scale);
                        if g.target(p) && (g.crates.contains(&p) || g.player == p) {
                            let mut node = sokoban_rect(rect, scale);
                            node.border = UiRect::all(Val::Px(4. * scale));
                            stage.spawn((
                                node,
                                BorderColor(Color::srgb(1., 0.76, 0.18)),
                                BorderRadius::all(Val::Px(8. * scale)),
                                bevy::ui::FocusPolicy::Pass,
                            ));
                        }
                    }
                }
                sokoban_overlay_button(
                    stage,
                    art,
                    [left_button_x, 8., button_side, button_side],
                    "‹",
                    Action::Library,
                    scale,
                );
                let title_x = left_button_x + button_side + 16.;
                let title_width = (stage_width - title_x - button_side - 48.).max(1.);
                sokoban_text_with_color(
                    stage,
                    art,
                    [title_x, 20., title_width, 46.],
                    format!("推箱子 · 第{}关  {}", g.level + 1, LEVELS[g.level].0),
                    40.,
                    scale,
                    Color::srgb(0.99, 0.91, 0.77),
                );
                sokoban_text_with_color(
                    stage,
                    art,
                    [title_x, 66., title_width.min(560.), 32.],
                    format!(
                        "归位 {}/{} · 步数 {}",
                        g.delivered(),
                        g.crates.len(),
                        g.moves
                    ),
                    28.,
                    scale,
                    Color::srgb(0.91, 0.83, 0.70),
                );
                if !g.feedback.is_empty() {
                    sokoban_text_with_color(
                        stage,
                        art,
                        [title_x, 96., title_width, 24.],
                        &g.feedback,
                        22.,
                        scale,
                        Color::srgb(0.98, 0.87, 0.68),
                    );
                }
                sokoban_overlay_button(
                    stage,
                    art,
                    [right_button_x, 8., button_side, button_side],
                    "选关",
                    Action::SokobanChoose,
                    scale,
                );
                if g.choosing {
                    let modal_x = (stage_width - 361.) * 0.5;
                    stage.spawn((
                        sokoban_rect([modal_x, 132., 361., 809.], scale),
                        BackgroundColor(Color::srgb(0.99, 0.94, 0.82)),
                        BorderRadius::all(Val::Px(28. * scale)),
                    ));
                    sokoban_text(
                        stage,
                        art,
                        [modal_x + 16., 142., 330., 62.],
                        "选择关卡",
                        40.,
                        scale,
                    );
                    for (index, (name, _)) in LEVELS.iter().enumerate() {
                        let status = if g.completed[index] {
                            " · 已完成"
                        } else if index == g.level {
                            " · 当前"
                        } else {
                            ""
                        };
                        sokoban_panel_button(
                            stage,
                            art,
                            [modal_x + 16., 221. + index as f32 * 95., 330., 80.],
                            format!("{}  {}{}", index + 1, name, status),
                            Action::SokobanLevel(index),
                            scale,
                            index == g.level,
                        );
                    }
                    sokoban_panel_button(
                        stage,
                        art,
                        [modal_x + 16., 825., 330., 80.],
                        "返回当前关",
                        Action::SokobanChoose,
                        scale,
                        true,
                    );
                } else {
                    if !g.history.is_empty() {
                        sokoban_overlay_button(
                            stage,
                            art,
                            [undo_button_x, bottom_button_y, button_side, button_side],
                            "撤",
                            Action::SokobanUndo,
                            scale,
                        );
                    }
                    if g.won {
                        let last = g.level + 1 == LEVELS.len();
                        sokoban_overlay_button(
                            stage,
                            art,
                            [right_button_x, bottom_button_y, button_side, button_side],
                            if last { "选关" } else { "›" },
                            Action::SokobanNext,
                            scale,
                        );
                        sokoban_text(
                            stage,
                            art,
                            [title_x, 76., title_width, 32.],
                            if last {
                                "全部完成"
                            } else {
                                "全部到位 · 继续"
                            },
                            25.,
                            scale,
                        );
                    } else {
                        sokoban_overlay_button(
                            stage,
                            art,
                            [right_button_x, bottom_button_y, button_side, button_side],
                            "重",
                            Action::SokobanReset,
                            scale,
                        );
                    }
                }
            });
        });
}

#[derive(Clone, Copy)]
struct SokobanCompactPortraitLayout {
    dpad_y: f32,
    board: f32,
    board_y: f32,
    stats_y: f32,
    feedback_y: f32,
}

fn sokoban_compact_portrait_layout(
    width: f32,
    height: f32,
    has_feedback: bool,
) -> SokobanCompactPortraitLayout {
    let pad = (width * 0.035).clamp(12., 22.);
    let dpad_y = height - 44. - 24.;
    let board_top = 72.;
    let stats_h = 20.;
    let feedback_h = if has_feedback { 16. } else { 0. };
    let between = if has_feedback { 2. } else { 0. };
    let reserve = 8. + stats_h + between + feedback_h + 6.;
    let board_limit = (dpad_y - board_top - reserve).max(0.);
    let board = (width - pad * 2.).min(board_limit);
    let board_y = board_top + (board_limit - board).max(0.) * 0.5;
    let stats_y = board_y + board + 8.;
    SokobanCompactPortraitLayout {
        dpad_y,
        board,
        board_y,
        stats_y,
        feedback_y: stats_y + stats_h + between,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const ROUTES: [&str; 6] = [
        "DDRRRUULDRDDLDDLLUUURRDDRUUULUR",
        "RRUUUDDDLLUUUURRRLDDRDLDRRDRUUU",
        "UUUUULLDURRDDLLDLUDDLUUUDRRULLDLU",
        "DDDDDRRRUUULUURDDLDRURDLDDLLULUURRURDLDRRURD",
        "URRUUUDDRRURDLLLDLLUUUURRRR",
        "DDRRDRLURRDDURUUDDDDLLLL",
    ];
    fn solve(g: &mut SokobanGame) {
        for c in ROUTES[g.level].bytes() {
            let (dx, dy) = match c {
                b'U' => (0, -1),
                b'D' => (0, 1),
                b'L' => (-1, 0),
                _ => (1, 0),
            };
            assert!(
                g.move_player(dx, dy),
                "invalid move in level {}",
                g.level + 1
            );
        }
        assert!(g.won);
    }
    #[test]
    fn every_level_is_solvable_and_advances_only_after_completion() {
        let mut game = SokobanGame::new();
        for level in 0..6 {
            assert_eq!(game.level, level);
            game.next();
            assert_eq!(game.level, level);
            assert!(!game.choosing);
            solve(&mut game);
            assert_eq!(game.delivered(), 2);
            assert!(game.completed[level]);
            assert!(!game.move_player(0, 1));
            game.next();
        }
        assert!(game.choosing);
        assert_eq!(game.level, 5);
    }
    #[test]
    fn undo_restores_pushes_steps_and_win_state() {
        let mut game = SokobanGame::new();
        let initial = (game.player, game.crates.clone());
        solve(&mut game);
        assert!(game.undo());
        assert!(!game.won);
        assert_eq!(game.moves as usize, ROUTES[0].len() - 1);
        while game.undo() {}
        assert_eq!((game.player, game.crates.clone()), initial);
        assert_eq!(game.moves, 0);
    }
    #[test]
    fn blocked_moves_do_not_change_history_and_selection_is_bounded() {
        let mut game = SokobanGame::new();
        assert!(!game.move_player(1, 0));
        assert!(!game.move_player(2, 0));
        assert!(!game.undo());
        game.choosing = true;
        assert!(!game.move_player(0, 1));
        game.select_level(4);
        assert!(!game.choosing);
        assert_eq!(game.moves, 0);
        game.select_level(99);
        assert_eq!(game.level, 4);
        assert!(game.wall((-1, 3)));
        assert!(game.wall((8, 3)));
    }

    #[test]
    fn short_portrait_layout_keeps_board_and_feedback_clear_of_controls() {
        let layout = sokoban_compact_portrait_layout(320., 360., true);
        assert!(layout.board >= 150.);
        assert!(layout.board_y >= 72.);
        assert!(layout.board_y + layout.board + 8. <= layout.stats_y);
        assert!(layout.stats_y + 20. + 2. <= layout.feedback_y);
        assert!(layout.feedback_y + 16. + 6. <= layout.dpad_y);
        assert_eq!(layout.dpad_y, 292.);

        let without_feedback = sokoban_compact_portrait_layout(320., 360., false);
        assert!(without_feedback.board > layout.board);
    }

    #[test]
    fn landscape_board_matches_v7_scale_and_is_centered() {
        for (stage_width, scale) in [(1536., 1.), (2215., 0.381), (1126., 0.977), (1025., 1.)] {
            let (x, y, side) = sokoban_landscape_board(stage_width, scale);
            assert!(x >= 0. && x + side + 12. <= stage_width);
            assert!(((x + side * 0.5) - stage_width * 0.5).abs() < 0.01);
            assert!(y >= 0. && y + side + 12. <= 1024.);
            assert!(side <= 880.);
        }
        let (_, _, regular_side) = sokoban_landscape_board(1536., 1.);
        assert!((regular_side / 1024. - 0.86).abs() < 0.01);
    }

    #[test]
    fn landscape_board_swipe_maps_to_one_clear_grid_direction() {
        assert_eq!(
            sokoban_swipe_direction(Vec2::new(80., 10.), 100., 1.),
            Some((1, 0))
        );
        assert_eq!(
            sokoban_swipe_direction(Vec2::new(-80., 9.), 100., 1.),
            Some((-1, 0))
        );
        assert_eq!(
            sokoban_swipe_direction(Vec2::new(8., 90.), 100., 1.),
            Some((0, 1))
        );
        assert_eq!(
            sokoban_swipe_direction(Vec2::new(10., -90.), 100., 1.),
            Some((0, -1))
        );
        assert_eq!(sokoban_swipe_direction(Vec2::new(7., 7.), 100., 1.), None);
    }

    #[test]
    fn landscape_qa_swipe_distance_clears_the_threshold_on_hidpi_viewports() {
        for board_side in [320., 880.] {
            for scale in [1., 2., 3.] {
                // QA gestures begin 25% into a 30%-of-board segment.
                let delta = Vec2::new(board_side * 0.225, 0.);
                assert_eq!(
                    sokoban_swipe_direction(delta, board_side / 8., scale),
                    Some((1, 0)),
                    "board={board_side}, scale={scale}"
                );
            }
        }
    }
}

fn sokoban_portrait_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    let g = &s.sokoban;
    let pad = (width * 0.035).clamp(12., 22.);
    let key = ((width - pad * 2. - 15.) / 4.).min(86.);
    let compact_short = height < 480.;
    let key_h = if compact_short {
        44.
    } else {
        (key * 0.68).max(42.)
    };
    let short_layout = compact_short
        .then(|| sokoban_compact_portrait_layout(width, height, !g.feedback.is_empty()));
    let dpad_y = short_layout.map_or(height - key_h - 68., |layout| layout.dpad_y);
    let (board, board_y, stats_y, feedback_y) = if let Some(layout) = short_layout {
        (
            layout.board,
            layout.board_y,
            layout.stats_y,
            layout.feedback_y,
        )
    } else {
        // Size the warehouse from the space left above the d-pad and footer.
        // Reserve one line for the current move/dead-corner message.
        let feedback_reserve = if g.feedback.is_empty() { 53. } else { 85. };
        let board_limit = (dpad_y - 173.)
            .min(dpad_y - 51. - feedback_reserve * 2.)
            .max(0.);
        let cell = ((width - pad * 2.) / 8.).min(board_limit / 8.).max(0.);
        let board = cell * 8.;
        let board_y = 112. + (dpad_y - 61. - 112. - board).max(0.) * 0.5;
        (board, board_y, board_y + board + 17., board_y + board + 49.)
    };
    let cell = board / 8.;
    let board_x = (width - board) * 0.5;
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.34, 0.22, 0.13)),
        ))
        .with_children(|root| {
            // Warm warehouse wood stays full-bleed while the square 8×8 floor grows to the viewport.
            root.spawn((
                sokoban_rect([0., 0., width, height], 1.),
                BackgroundColor(Color::srgb(0.46, 0.30, 0.18)),
            ));
            for i in 0..12 {
                let y = i as f32 * height / 12.;
                root.spawn((
                    sokoban_rect([0., y, width, 2.], 1.),
                    BackgroundColor(Color::srgba(0.18, 0.10, 0.06, 0.24)),
                ));
            }
            // Carry the approved warehouse shelves into portrait instead of
            // leaving the playfield on a flat, striped brown canvas. These slim
            // edge crops keep the live 8×8 board unobstructed while restoring the
            // plants/crates on the left and the blue storage rack on the right.
            let rail_w = (width * 0.12).min(58.);
            sokoban_image(
                root,
                art,
                [0., 0., 64., 1024.],
                [0., 0., rail_w, height],
                1.,
            );
            sokoban_image(
                root,
                art,
                [1472., 0., 64., 1024.],
                [width - rail_w, 0., rail_w, height],
                1.,
            );
            if compact_short {
                root.spawn((
                    sokoban_rect([pad, 8., width - pad * 2., 52.], 1.),
                    BackgroundColor(Color::srgba(0.96, 0.83, 0.64, 0.78)),
                    BorderRadius::all(Val::Px(12.)),
                ));
                sokoban_hotspot(root, Action::Library, [pad + 3., 12., 46., 48.], 1.);
                sokoban_text(root, art, [pad + 3., 12., 46., 48.], "‹", 32., 1.);
                sokoban_text(
                    root,
                    art,
                    [pad + 53., 10., width - pad * 2. - 140., 27.],
                    "推箱子",
                    21.,
                    1.,
                );
                sokoban_text(
                    root,
                    art,
                    [pad + 53., 37., width - pad * 2. - 140., 20.],
                    format!("第{}关 · {}", g.level + 1, LEVELS[g.level].0),
                    12.,
                    1.,
                );
                sokoban_panel_button(
                    root,
                    art,
                    [width - pad - 72., 14., 64., 44.],
                    "选关",
                    Action::SokobanChoose,
                    1.,
                    false,
                );
            } else {
                root.spawn((
                    sokoban_rect([pad, 10., width - pad * 2., 82.], 1.),
                    BackgroundColor(Color::srgba(0.96, 0.83, 0.64, 0.78)),
                    BorderRadius::all(Val::Px(12.)),
                ));
                sokoban_hotspot(root, Action::Library, [pad + 4., 16., 58., 66.], 1.);
                sokoban_text(root, art, [pad + 4., 16., 58., 66.], "‹", 42., 1.);
                sokoban_text(
                    root,
                    art,
                    [pad + 65., 17., width - pad * 2. - 168., 32.],
                    "推箱子",
                    26.,
                    1.,
                );
                sokoban_text(
                    root,
                    art,
                    [pad + 65., 50., width - pad * 2. - 168., 29.],
                    format!("第 {} 关 · {}", g.level + 1, LEVELS[g.level].0),
                    15.,
                    1.,
                );
                sokoban_panel_button(
                    root,
                    art,
                    [width - pad - 85., 24., 76., 52.],
                    "选关",
                    Action::SokobanChoose,
                    1.,
                    false,
                );
            }

            root.spawn((
                sokoban_rect([board_x - 8., board_y - 8., board + 16., board + 16.], 1.),
                BackgroundColor(Color::srgb(0.29, 0.20, 0.14)),
                BorderColor(Color::srgb(0.73, 0.51, 0.30)),
                BorderRadius::all(Val::Px(16.)),
            ));
            for y in 0..8_i8 {
                for x in 0..8_i8 {
                    let pos = (x, y);
                    let tile = if g.wall(pos) {
                        [400., 290., 96., 96.]
                    } else if g.crates.contains(&pos) {
                        [496., 290., 96., 96.]
                    } else if g.player == pos {
                        [305., 193., 95., 108.]
                    } else if g.target(pos) {
                        [687., 193., 96., 96.]
                    } else {
                        [496., 386., 96., 96.]
                    };
                    let rect = [
                        board_x + x as f32 * cell,
                        board_y + y as f32 * cell,
                        cell,
                        cell,
                    ];
                    sokoban_image(root, art, tile, rect, 1.);
                    if g.target(pos) && (g.crates.contains(&pos) || g.player == pos) {
                        let mut node = sokoban_rect(rect, 1.);
                        node.border = UiRect::all(Val::Px(3.));
                        root.spawn((
                            node,
                            BorderColor(Color::srgb(1., 0.76, 0.18)),
                            BorderRadius::all(Val::Px(6.)),
                            bevy::ui::FocusPolicy::Pass,
                        ));
                    }
                }
            }
            let delivered = format!("归位 {}/{}", g.delivered(), g.crates.len());
            let step = format!("步数 {}", g.moves);
            let stats_height = if compact_short { 20. } else { 36. };
            sokoban_text_with_color(
                root,
                art,
                [pad, stats_y, width * 0.45, stats_height],
                delivered,
                if compact_short { 12. } else { 17. },
                1.,
                Color::srgb(1., 0.94, 0.82),
            );
            sokoban_text_with_color(
                root,
                art,
                [width * 0.54, stats_y, width * 0.42, stats_height],
                step,
                if compact_short { 12. } else { 17. },
                1.,
                Color::srgb(1., 0.94, 0.82),
            );
            if !g.feedback.is_empty() {
                let feedback = if compact_short {
                    let short: String = g.feedback.chars().take(18).collect();
                    if short.chars().count() < g.feedback.chars().count() {
                        format!("{short}…")
                    } else {
                        short
                    }
                } else {
                    g.feedback.clone()
                };
                sokoban_text_with_color(
                    root,
                    art,
                    [
                        pad,
                        feedback_y,
                        width - pad * 2.,
                        if compact_short { 16. } else { 32. },
                    ],
                    feedback,
                    if compact_short { 12. } else { 14. },
                    1.,
                    Color::srgb(1., 0.94, 0.82),
                );
            }

            if g.choosing {
                // The level list has six 42px touch rows. Its height must follow
                // that content, not the board size: on a smaller board the old
                // board-minus-80 panel clipped the last rows, while on a large
                // board it unnecessarily covered the score and controls.
                let panel_height = 344_f32.min((height - 16.).max(0.));
                let panel_y = (height - panel_height) * 0.5;
                let level_step = ((panel_height - 94.) / 5.).clamp(42., 48.);
                let panel = [pad, panel_y, width - pad * 2., panel_height];
                // Keep this modal above the main screen's hit regions while
                // placing every label and row above its paper background.
                root.spawn((
                    sokoban_rect(panel, 1.),
                    BackgroundColor(Color::srgb(0.99, 0.94, 0.82)),
                    BorderRadius::all(Val::Px(18.)),
                    ZIndex(10),
                ));
                root.spawn((
                    sokoban_rect([panel[0] + 10., panel[1] + 4., panel[2] - 20., 40.], 1.),
                    bevy::ui::FocusPolicy::Pass,
                    ZIndex(11),
                ))
                .with_children(|p| label(p, art, "选择关卡", 25., Color::srgb(0.055, 0.17, 0.27)));
                for (index, (name, _)) in LEVELS.iter().enumerate() {
                    let y = panel[1] + 52. + index as f32 * level_step;
                    sokoban_modal_button(
                        root,
                        art,
                        [panel[0] + 15., y, panel[2] - 30., 42.],
                        format!(
                            "{}  {}{}",
                            index + 1,
                            name,
                            if g.completed[index] {
                                " ✓"
                            } else if index == g.level {
                                " · 当前"
                            } else {
                                ""
                            }
                        ),
                        Action::SokobanLevel(index),
                        index == g.level,
                    );
                }
            } else {
                if !g.won {
                    let arrows = [
                        (Action::SokobanMove(0, -1), "↑"),
                        (Action::SokobanMove(-1, 0), "←"),
                        (Action::SokobanMove(0, 1), "↓"),
                        (Action::SokobanMove(1, 0), "→"),
                    ];
                    let gap = 5.;
                    let row_width = key * 4. + gap * 3.;
                    let start_x = (width - row_width) * 0.5;
                    for (i, (action, symbol)) in arrows.into_iter().enumerate() {
                        sokoban_panel_button(
                            root,
                            art,
                            [start_x + i as f32 * (key + gap), dpad_y, key, key_h],
                            symbol,
                            action,
                            1.,
                            true,
                        );
                    }
                }
                if !g.choosing {
                    let action_y = height - 58.;
                    let action_w = (width - pad * 2. - 16.) / 3.;
                    sokoban_panel_button(
                        root,
                        art,
                        [pad, action_y, action_w, 48.],
                        "撤回",
                        Action::SokobanUndo,
                        1.,
                        false,
                    );
                    sokoban_panel_button(
                        root,
                        art,
                        [pad + action_w + 8., action_y, action_w, 48.],
                        "重来",
                        Action::SokobanReset,
                        1.,
                        false,
                    );
                    let next_rect = [pad + (action_w + 8.) * 2., action_y, action_w, 48.];
                    if g.won {
                        sokoban_panel_button(
                            root,
                            art,
                            next_rect,
                            if g.level + 1 == LEVELS.len() {
                                "完成"
                            } else {
                                "下一关"
                            },
                            Action::SokobanNext,
                            1.,
                            true,
                        );
                    } else {
                        sokoban_disabled_button(root, art, next_rect, "下一关");
                    }
                    if g.won {
                        root.spawn((
                            sokoban_rect(
                                [
                                    board_x + board * 0.12,
                                    board_y + board * 0.4,
                                    board * 0.76,
                                    100.,
                                ],
                                1.,
                            ),
                            BackgroundColor(Color::srgba(0.08, 0.29, 0.34, 0.92)),
                            BorderRadius::all(Val::Px(16.)),
                            ZIndex(8),
                        ));
                        sokoban_text(
                            root,
                            art,
                            [
                                board_x + board * 0.14,
                                board_y + board * 0.42,
                                board * 0.72,
                                64.,
                            ],
                            "全部到位，可以继续",
                            19.,
                            1.,
                        );
                    }
                }
            }
        });
}
