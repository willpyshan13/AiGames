use super::*;

const FIELD_W: f32 = 900.;
const FIELD_H: f32 = 500.;
const PADDLE_Y: f32 = 451.;
const BALL_R: f32 = 9.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum BonusKind {
    Wide,
    Multi,
    Laser,
}

impl BonusKind {
    fn label(self) -> &'static str {
        match self {
            Self::Wide => "宽",
            Self::Multi => "多",
            Self::Laser => "激",
        }
    }
    fn color(self) -> Color {
        match self {
            Self::Wide => Color::srgb(0.33, 0.82, 0.96),
            Self::Multi => Color::srgb(0.98, 0.70, 0.28),
            Self::Laser => Color::srgb(0.96, 0.36, 0.57),
        }
    }
}

#[derive(Clone)]
struct BreakoutBall {
    pos: Vec2,
    vel: Vec2,
    trail: Vec<Vec2>,
}

#[derive(Clone)]
struct BreakoutBrick {
    base_x: f32,
    pos: Vec2,
    size: Vec2,
    hp: u8,
    max_hp: u8,
    hue: usize,
    moving: bool,
    boss: bool,
    special: bool,
    flash: f32,
}

struct BreakoutDrop {
    pos: Vec2,
    kind: BonusKind,
}

struct BreakoutSpark {
    pos: Vec2,
    vel: Vec2,
    life: f32,
    color: Color,
}

struct BreakoutBeam {
    x: f32,
    end_y: f32,
    life: f32,
}

pub(super) struct BreakoutGame {
    pub(super) stage: u8,
    pub(super) score: u32,
    pub(super) lives: u8,
    pub(super) paddle_x: f32,
    balls: Vec<BreakoutBall>,
    bricks: Vec<BreakoutBrick>,
    drops: Vec<BreakoutDrop>,
    sparks: Vec<BreakoutSpark>,
    beams: Vec<BreakoutBeam>,
    wide_for: f32,
    laser_for: f32,
    laser_cooldown: f32,
    combo: u8,
    combo_for: f32,
    destroyed: u32,
    elapsed: f32,
    redraw: f32,
    pub(super) ready: bool,
    pub(super) paused: bool,
    pub(super) over: bool,
    pub(super) won: bool,
}

impl BreakoutGame {
    pub(super) fn new() -> Self {
        let mut game = Self {
            stage: 1,
            score: 0,
            lives: 3,
            paddle_x: FIELD_W * 0.5,
            balls: Vec::new(),
            bricks: Vec::new(),
            drops: Vec::new(),
            sparks: Vec::new(),
            beams: Vec::new(),
            wide_for: 0.,
            laser_for: 0.,
            laser_cooldown: 0.,
            combo: 0,
            combo_for: 0.,
            destroyed: 0,
            elapsed: 0.,
            redraw: 0.,
            ready: true,
            paused: false,
            over: false,
            won: false,
        };
        game.load_stage(1);
        game
    }

    pub(super) fn reset(&mut self) {
        *self = Self::new();
    }

    fn stage_name(&self) -> &'static str {
        match self.stage {
            1 => "彩虹街区",
            2 => "移动砖墙",
            _ => "机械堡垒",
        }
    }

    fn paddle_width(&self) -> f32 {
        if self.wide_for > 0. { 164. } else { 112. }
    }

    fn load_stage(&mut self, stage: u8) {
        self.stage = stage;
        self.bricks.clear();
        self.drops.clear();
        self.beams.clear();
        self.balls.clear();
        self.ready = true;
        self.paused = false;
        self.wide_for = 0.;
        self.laser_for = 0.;
        self.combo = 0;
        self.combo_for = 0.;
        self.elapsed = 0.;
        if stage == 1 {
            // The approved opening layout has a readable 14-brick rainbow
            // cluster with one marked special brick, rather than a dense wall.
            for (row, columns) in [(0, 5), (1, 5), (2, 4)] {
                for col in 0..columns {
                    let x = 78. + col as f32 * 150.;
                    let y = 78. + row as f32 * 43.;
                    self.bricks.push(BreakoutBrick {
                        base_x: x,
                        pos: Vec2::new(x, y),
                        size: Vec2::new(132., 30.),
                        hp: 1,
                        max_hp: 1,
                        hue: (row + col) % 6,
                        moving: false,
                        boss: false,
                        special: row == 1 && col == 2,
                        flash: 0.,
                    });
                }
            }
        } else {
            let rows = if stage == 2 { 5 } else { 4 };
            for row in 0..rows {
                for col in 0..10 {
                    if stage == 3 && row == 0 && (3..=6).contains(&col) {
                        continue;
                    }
                    let x = 70. + col as f32 * 77.;
                    let y = 73. + row as f32 * 38.;
                    let hp = if (row + col) % 5 == 0 { 2 } else { 1 };
                    self.bricks.push(BreakoutBrick {
                        base_x: x,
                        pos: Vec2::new(x, y),
                        size: Vec2::new(70., 29.),
                        hp,
                        max_hp: hp,
                        hue: (row as usize + stage as usize - 1) % 6,
                        moving: row % 2 == 1,
                        boss: false,
                        special: false,
                        flash: 0.,
                    });
                }
            }
        }
        if stage == 3 {
            self.bricks.push(BreakoutBrick {
                base_x: 306.,
                pos: Vec2::new(306., 62.),
                size: Vec2::new(288., 42.),
                hp: 7,
                max_hp: 7,
                hue: 5,
                moving: true,
                boss: true,
                special: true,
                flash: 0.,
            });
        }
        self.attach_ball();
    }

    fn attach_ball(&mut self) {
        self.balls.clear();
        self.balls.push(BreakoutBall {
            pos: Vec2::new(self.paddle_x, PADDLE_Y - BALL_R - 2.),
            vel: Vec2::ZERO,
            trail: Vec::new(),
        });
        self.ready = true;
    }

    pub(super) fn launch(&mut self) {
        if self.over || self.won || self.paused || !self.ready {
            return;
        }
        self.ready = false;
        if let Some(ball) = self.balls.first_mut() {
            ball.vel = Vec2::new(195., -340.);
        }
    }

    pub(super) fn move_paddle(&mut self, x: f32) {
        let half = self.paddle_width() * 0.5;
        self.paddle_x = x.clamp(half + 12., FIELD_W - half - 12.);
        if self.ready {
            if let Some(ball) = self.balls.first_mut() {
                ball.pos.x = self.paddle_x;
            }
        }
    }

    fn brick_color(hue: usize) -> Color {
        match hue % 6 {
            0 => Color::srgb(0.12, 0.88, 1.),
            1 => Color::srgb(0.13, 0.62, 1.),
            2 => Color::srgb(0.10, 0.78, 0.92),
            3 => Color::srgb(0.38, 0.91, 1.),
            4 => Color::srgb(0.36, 0.52, 1.),
            _ => Color::srgb(0.81, 0.34, 1.),
        }
    }

    fn sparks_at(&mut self, center: Vec2, color: Color, count: usize) {
        for i in 0..count {
            let angle = i as f32 * std::f32::consts::TAU / count as f32;
            self.sparks.push(BreakoutSpark {
                pos: center,
                vel: Vec2::new(angle.cos(), angle.sin()) * (80. + (i % 3) as f32 * 35.),
                life: 0.38,
                color,
            });
        }
    }

    fn on_brick_hit(&mut self, center: Vec2, hue: usize, destroyed: bool, boss: bool, special: bool) {
        self.combo = if self.combo_for > 0. {
            self.combo.saturating_add(1).min(9)
        } else {
            1
        };
        self.combo_for = 2.3;
        self.score += (if boss { 60 } else { 35 }) * u32::from(self.combo);
        self.sparks_at(
            center,
            Self::brick_color(hue),
            if destroyed { 7 } else { 4 },
        );
        if destroyed {
            self.destroyed += 1;
            if special || self.destroyed % 6 == 0 {
                let kind = match (self.destroyed + u32::from(special)) % 3 {
                    1 => BonusKind::Wide,
                    2 => BonusKind::Multi,
                    _ => BonusKind::Laser,
                };
                self.drops.push(BreakoutDrop { pos: center, kind });
            }
        }
    }

    fn apply_bonus(&mut self, kind: BonusKind) {
        match kind {
            BonusKind::Wide => {
                self.wide_for = 12.;
                self.move_paddle(self.paddle_x);
            }
            BonusKind::Multi => {
                if self.ready {
                    self.launch();
                }
                if let Some(ball) = self.balls.first().cloned() {
                    for direction in [-1., 1.] {
                        let mut extra = ball.clone();
                        extra.vel = Vec2::new(direction * 270., -320.);
                        extra.trail.clear();
                        self.balls.push(extra);
                    }
                }
            }
            BonusKind::Laser => {
                self.laser_for = 10.;
                self.laser_cooldown = 0.;
            }
        }
        self.score += 100;
        self.sparks_at(Vec2::new(self.paddle_x, PADDLE_Y), kind.color(), 10);
    }

    fn fire_laser(&mut self) {
        let mut hits = Vec::new();
        for x in [self.paddle_x - 27., self.paddle_x + 27.] {
            let target = self
                .bricks
                .iter()
                .enumerate()
                .filter(|(_, brick)| {
                    brick.hp > 0 && x >= brick.pos.x && x <= brick.pos.x + brick.size.x
                })
                .max_by(|(_, a), (_, b)| a.pos.y.total_cmp(&b.pos.y))
                .map(|(index, _)| index);
            let end_y = if let Some(index) = target {
                let brick = &mut self.bricks[index];
                brick.hp -= 1;
                brick.flash = 0.18;
                hits.push((
                    brick.pos + brick.size * 0.5,
                    brick.hue,
                    brick.hp == 0,
                    brick.boss,
                    brick.special,
                ));
                brick.pos.y + brick.size.y
            } else {
                14.
            };
            self.beams.push(BreakoutBeam {
                x,
                end_y,
                life: 0.15,
            });
        }
        for (center, hue, destroyed, boss, special) in hits {
            self.on_brick_hit(center, hue, destroyed, boss, special);
        }
    }

    pub(super) fn advance(&mut self, dt: f32) -> bool {
        if self.paused || self.over || self.won {
            return false;
        }
        let dt = dt.min(0.05);
        self.elapsed += dt;
        self.wide_for = (self.wide_for - dt).max(0.);
        self.laser_for = (self.laser_for - dt).max(0.);
        self.combo_for = (self.combo_for - dt).max(0.);
        for brick in &mut self.bricks {
            brick.flash = (brick.flash - dt).max(0.);
            if brick.moving {
                brick.pos.x = brick.base_x + (self.elapsed * 1.7 + brick.pos.y * 0.07).sin() * 13.;
            }
        }
        for spark in &mut self.sparks {
            spark.pos += spark.vel * dt;
            spark.vel.y += 140. * dt;
            spark.life -= dt;
        }
        self.sparks.retain(|spark| spark.life > 0.);
        for beam in &mut self.beams {
            beam.life -= dt;
        }
        self.beams.retain(|beam| beam.life > 0.);
        let mut collected = Vec::new();
        let paddle_half = self.paddle_width() * 0.5;
        for drop in &mut self.drops {
            drop.pos.y += 130. * dt;
            if drop.pos.y >= PADDLE_Y - 12.
                && drop.pos.y <= PADDLE_Y + 20.
                && (drop.pos.x - self.paddle_x).abs() <= paddle_half + 14.
            {
                collected.push(drop.kind);
                drop.pos.y = FIELD_H + 100.;
            }
        }
        self.drops.retain(|drop| drop.pos.y < FIELD_H + 20.);
        for kind in collected {
            self.apply_bonus(kind);
        }
        if self.ready {
            self.balls[0].pos.x = self.paddle_x;
        } else {
            let steps = (dt / 0.009).ceil().max(1.) as usize;
            let step = dt / steps as f32;
            let mut hit_events = Vec::new();
            for _ in 0..steps {
                for ball in &mut self.balls {
                    ball.pos += ball.vel * step;
                    if ball.pos.x < BALL_R + 9. {
                        ball.pos.x = BALL_R + 9.;
                        ball.vel.x = ball.vel.x.abs();
                    } else if ball.pos.x > FIELD_W - BALL_R - 9. {
                        ball.pos.x = FIELD_W - BALL_R - 9.;
                        ball.vel.x = -ball.vel.x.abs();
                    }
                    if ball.pos.y < BALL_R + 9. {
                        ball.pos.y = BALL_R + 9.;
                        ball.vel.y = ball.vel.y.abs();
                    }
                    let half = paddle_half;
                    if ball.vel.y > 0.
                        && ball.pos.y + BALL_R >= PADDLE_Y
                        && ball.pos.y - BALL_R <= PADDLE_Y + 15.
                        && (ball.pos.x - self.paddle_x).abs() <= half + BALL_R
                    {
                        ball.pos.y = PADDLE_Y - BALL_R;
                        let offset = ((ball.pos.x - self.paddle_x) / half).clamp(-1., 1.);
                        ball.vel.x = (offset * 315. + ball.vel.x * 0.17).clamp(-380., 380.);
                        ball.vel.y = -(370. + self.stage as f32 * 24.);
                        self.combo_for = 0.;
                    }
                    for brick in &mut self.bricks {
                        if brick.hp == 0 {
                            continue;
                        }
                        let nearest = ball.pos.clamp(brick.pos, brick.pos + brick.size);
                        if ball.pos.distance_squared(nearest) > BALL_R * BALL_R {
                            continue;
                        }
                        let left = ball.pos.x + BALL_R - brick.pos.x;
                        let right = brick.pos.x + brick.size.x - (ball.pos.x - BALL_R);
                        let top = ball.pos.y + BALL_R - brick.pos.y;
                        let bottom = brick.pos.y + brick.size.y - (ball.pos.y - BALL_R);
                        if left.min(right) < top.min(bottom) {
                            if left < right {
                                ball.pos.x = brick.pos.x - BALL_R - 0.5;
                                ball.vel.x = -ball.vel.x.abs();
                            } else {
                                ball.pos.x = brick.pos.x + brick.size.x + BALL_R + 0.5;
                                ball.vel.x = ball.vel.x.abs();
                            }
                        } else if top < bottom {
                            ball.pos.y = brick.pos.y - BALL_R - 0.5;
                            ball.vel.y = -ball.vel.y.abs();
                        } else {
                            ball.pos.y = brick.pos.y + brick.size.y + BALL_R + 0.5;
                            ball.vel.y = ball.vel.y.abs();
                        }
                        brick.hp -= 1;
                        brick.flash = 0.18;
                        hit_events.push((
                            brick.pos + brick.size * 0.5,
                            brick.hue,
                            brick.hp == 0,
                            brick.boss,
                            brick.special,
                        ));
                        break;
                    }
                }
            }
            for (center, hue, destroyed, boss, special) in hit_events {
                self.on_brick_hit(center, hue, destroyed, boss, special);
            }
            for ball in &mut self.balls {
                ball.trail.push(ball.pos);
                if ball.trail.len() > 2 {
                    ball.trail.remove(0);
                }
            }
            self.balls.retain(|ball| ball.pos.y < FIELD_H + BALL_R);
            if self.balls.is_empty() {
                self.lives = self.lives.saturating_sub(1);
                self.combo = 0;
                if self.lives == 0 {
                    self.over = true;
                } else {
                    self.attach_ball();
                }
            }
        }
        if self.laser_for > 0. && !self.ready {
            self.laser_cooldown -= dt;
            if self.laser_cooldown <= 0. {
                self.fire_laser();
                self.laser_cooldown = 0.34;
            }
        }
        if self.bricks.iter().all(|brick| brick.hp == 0) {
            if self.stage == 3 {
                self.won = true;
                self.score += 1000 + u32::from(self.lives) * 250;
            } else {
                self.score += 400 * u32::from(self.stage);
                self.load_stage(self.stage + 1);
            }
        }
        self.redraw += dt;
        if self.redraw >= 0.033 {
            self.redraw = 0.;
            true
        } else {
            false
        }
    }
}

#[derive(Component)]
pub(super) struct BreakoutBoard;

#[derive(Resource, Default)]
pub(super) struct BreakoutPointer {
    touch: Option<u64>,
    mouse: bool,
}

pub(super) fn breakout_pointer_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    boards: Query<(&ComputedNode, &GlobalTransform), With<BreakoutBoard>>,
    mut pointer: ResMut<BreakoutPointer>,
    mut s: ResMut<Session>,
) {
    if s.mode != GameMode::Breakout || s.library_open || s.help_open {
        *pointer = BreakoutPointer::default();
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((node, transform)) = boards.single() else {
        return;
    };
    let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
    let scale = window.scale_factor();
    if pointer.touch.is_none() && !pointer.mouse {
        if let Some(touch) = touches
            .iter_just_pressed()
            .find(|touch| rect.contains(touch.position() * scale))
        {
            pointer.touch = Some(touch.id());
        } else if mouse.just_pressed(MouseButton::Left)
            && window
                .cursor_position()
                .is_some_and(|point| rect.contains(point * scale))
        {
            pointer.mouse = true;
        }
    }
    let point = if let Some(id) = pointer.touch {
        touches
            .get_pressed(id)
            .map(|touch| touch.position() * scale)
    } else if pointer.mouse && mouse.pressed(MouseButton::Left) {
        window.cursor_position().map(|point| point * scale)
    } else {
        None
    };
    if let Some(point) = point {
        let x = ((point.x - rect.min.x) / rect.width()).clamp(0., 1.) * FIELD_W;
        s.breakout.move_paddle(x);
        s.ui_dirty = true;
    } else if pointer.touch.is_some() || pointer.mouse {
        s.breakout.launch();
        s.ui_dirty = true;
        *pointer = BreakoutPointer::default();
    }
}

pub(super) fn breakout_key_input(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut s: ResMut<Session>,
) {
    if s.mode != GameMode::Breakout || s.library_open || s.help_open {
        return;
    }
    let left = keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft);
    let right = keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight);
    if left != right {
        let speed = if left { -520. } else { 520. };
        let x = s.breakout.paddle_x + speed * time.delta_secs();
        s.breakout.move_paddle(x);
        s.ui_dirty = true;
    }
    if keys.just_pressed(KeyCode::Space) {
        s.breakout.launch();
        s.ui_dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        s.breakout.paused = !s.breakout.paused;
        s.ui_dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        s.breakout.reset();
        s.ui_dirty = true;
    }
}

fn place(
    parent: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scale: f32,
    color: Color,
    radius: f32,
) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x * scale),
            top: Val::Px(y * scale),
            width: Val::Px(w * scale),
            height: Val::Px(h * scale),
            ..default()
        },
        BackgroundColor(color),
        BorderRadius::all(Val::Px(radius * scale)),
    ));
}

pub(super) fn breakout_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    viewport_width: f32,
    viewport_height: f32,
) {
    let game = &s.breakout;
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        super::backdrop_cover_bounds(viewport_width, viewport_height, 1672., 941.);
    let portrait = viewport_height >= viewport_width;
    let side_w = if !portrait && viewport_width < 600. {
        (viewport_width * 0.28).clamp(88., 142.)
    } else if viewport_width < 900. {
        142.
    } else {
        188.
    };
    let narrow_portrait_controls = portrait && viewport_width < 320.;
    let portrait_control_scale = if narrow_portrait_controls {
        (viewport_width / 394.).clamp(0.68, 1.)
    } else {
        ((viewport_width - 14.) / 380.6).clamp(0.68, 1.)
    };
    let board_left = if portrait { 12. } else { side_w + 34. };
    let board_top = if portrait { 72. } else { 18. };
    let board_w = if portrait {
        (viewport_width - 24.).max(1.)
    } else {
        let landscape_chrome_h = if viewport_height < 500. { 70. } else { 112. };
        (viewport_width - side_w - 54.)
            .max(120.)
            .min((viewport_height - landscape_chrome_h).max(120.) * 1.8)
            .max(120.)
    };
    let board_h = if portrait {
        // Keep the playfield above the controls even on very short portrait
        // windows. A 120px floor used to push the paddle under the button row.
        (viewport_height - board_top - if narrow_portrait_controls { 110. } else { 76. }).max(1.)
    } else {
        board_w * FIELD_H / FIELD_W
    };
    let landscape_button_scale = if portrait {
        1.
    } else {
        ((board_w - 16.) / 206.).clamp(0.55, 1.)
    };
    let scale = board_w / FIELD_W;
    let scale_y = board_h / FIELD_H;
    let ball_scale = (scale * scale_y).sqrt();
    let small = viewport_height < 680. || viewport_width < 1000.;
    let remaining = game.bricks.iter().filter(|brick| brick.hp > 0).count();
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.025, 0.035, 0.09)),
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(art.storybook.breakout_neon.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(backdrop_left),
                    top: Val::Px(backdrop_top),
                    width: Val::Px(backdrop_width),
                    height: Val::Px(backdrop_height),
                    ..default()
                },
            ));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    display: if portrait {
                        Display::None
                    } else {
                        Display::Flex
                    },
                    left: Val::Px(16.),
                    top: Val::Px(18.),
                    width: Val::Px(side_w),
                    height: Val::Px(if small { 48. } else { 60. }),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(2.)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.09, 0.22, 0.94)),
                BorderColor(Color::srgb(0.22, 0.83, 1.)),
                BorderRadius::all(Val::Px(14.)),
            ))
            .with_children(|title| {
                label(
                    title,
                    art,
                    "霓虹打砖块",
                    if small { 18. } else { 23. },
                    Color::srgb(0.62, 0.96, 1.),
                );
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    display: if portrait {
                        Display::None
                    } else {
                        Display::Flex
                    },
                    left: Val::Px(16.),
                    top: Val::Px(if small { 76. } else { 90. }),
                    width: Val::Px(side_w),
                    height: Val::Px(if small { 178. } else { 212. }),
                    padding: UiRect::all(Val::Px(if small { 9. } else { 13. })),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(if small { 7. } else { 11. }),
                    border: UiRect::all(Val::Px(1.5)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.025, 0.055, 0.15, 0.91)),
                BorderColor(Color::srgba(0.24, 0.72, 1., 0.86)),
                BorderRadius::all(Val::Px(12.)),
            ))
            .with_children(|panel| {
                label(
                    panel,
                    art,
                    format!("第 {} 关", game.stage),
                    if small { 15. } else { 19. },
                    Color::srgb(0.39, 0.91, 1.),
                );
                label(
                    panel,
                    art,
                    format!("得分  {:>6}", game.score),
                    if small { 13. } else { 16. },
                    Color::WHITE,
                );
                label(
                    panel,
                    art,
                    format!("生命  {} ♥", game.lives),
                    if small { 13. } else { 16. },
                    Color::srgb(1., 0.45, 0.72),
                );
                label(
                    panel,
                    art,
                    format!("剩余砖块  {remaining}"),
                    if small { 12. } else { 15. },
                    Color::srgb(1., 0.81, 0.42),
                );
                label(
                    panel,
                    art,
                    game.stage_name(),
                    if small { 11. } else { 13. },
                    Color::srgb(0.71, 0.78, 0.96),
                );
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    display: if portrait {
                        Display::None
                    } else {
                        Display::Flex
                    },
                    left: Val::Px(16.),
                    top: Val::Px(if small { 264. } else { 320. }),
                    width: Val::Px(side_w),
                    height: Val::Px(if small { 58. } else { 72. }),
                    padding: UiRect::all(Val::Px(8.)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.035, 0.065, 0.16, 0.86)),
                BorderColor(Color::srgba(0.58, 0.31, 1., 0.78)),
                BorderRadius::all(Val::Px(10.)),
            ))
            .with_children(|hint| {
                label(
                    hint,
                    art,
                    "点击场地发球\n拖动挡板瞄准",
                    if small { 10. } else { 12. },
                    Color::srgb(0.79, 0.81, 0.96),
                );
            });
            if portrait {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(12.),
                        right: Val::Px(12.),
                        top: Val::Px(8.),
                        height: Val::Px(54.),
                        padding: UiRect::horizontal(Val::Px(10.)),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..row()
                    },
                    BackgroundColor(Color::srgba(0.025, 0.055, 0.15, 0.94)),
                    BorderColor(Color::srgba(0.24, 0.72, 1., 0.86)),
                    BorderRadius::all(Val::Px(12.)),
                ))
                .with_children(|header| {
                    label(header, art, "霓虹打砖块", 20., Color::srgb(0.62, 0.96, 1.));
                    label(
                        header,
                        art,
                        format!(
                            "第{}关 · {}分 · {}♥ · {}砖",
                            game.stage, game.score, game.lives, remaining
                        ),
                        13.,
                        Color::WHITE,
                    );
                    button(
                        header,
                        art,
                        "库",
                        Action::Library,
                        44.,
                        34.,
                        Color::srgb(0.07, 0.12, 0.28),
                        Color::WHITE,
                    );
                });
            }
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(board_left),
                top: Val::Px(board_top),
                width: Val::Px(board_w),
                height: Val::Px(board_h),
                ..default()
            })
            .with_children(|slot| {
                slot.spawn((
                    BreakoutBoard,
                    WorldInputBlocker,
                    Node {
                        width: Val::Px(board_w),
                        height: Val::Px(board_h),
                        position_type: PositionType::Relative,
                        overflow: Overflow::clip(),
                        border: UiRect::all(Val::Px(3.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.025, 0.045, 0.13)),
                    BorderColor(Color::srgb(0.24, 0.88, 1.)),
                    BorderRadius::all(Val::Px(10.)),
                ))
                .with_children(|board| {
                    // Fine grid lines repeat the perspective grid in the cabinet art.
                    for column in 1..12 {
                        place(
                            board,
                            column as f32 * 75. * scale,
                            0.,
                            1.2 * scale,
                            board_h,
                            1.,
                            Color::srgba(0.12, 0.58, 0.96, 0.24),
                            0.,
                        );
                    }
                    for row in 1..8 {
                        place(
                            board,
                            0.,
                            row as f32 * 62.5 * scale_y,
                            board_w,
                            1.2 * scale_y,
                            1.,
                            Color::srgba(0.12, 0.58, 0.96, 0.24),
                            0.,
                        );
                    }
                    for brick in game.bricks.iter().filter(|brick| brick.hp > 0) {
                        let color = if brick.flash > 0. {
                            Color::WHITE
                        } else if brick.boss {
                            Color::srgb(0.55, 0.23, 0.95)
                        } else {
                            BreakoutGame::brick_color(brick.hue)
                        };
                        let x = brick.pos.x * scale;
                        let y = brick.pos.y * scale_y;
                        let w = brick.size.x * scale;
                        let h = brick.size.y * scale_y;
                        board
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(x),
                                    top: Val::Px(y),
                                    width: Val::Px(w),
                                    height: Val::Px(h),
                                    border: UiRect::all(Val::Px(if brick.max_hp > 1 {
                                        2.
                                    } else {
                                        0.
                                    })),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(color),
                                BorderColor(Color::srgba(0.62, 0.98, 1., 0.95)),
                                BorderRadius::all(Val::Px(4. * scale)),
                            ))
                            .with_children(|tile| {
                                if brick.special {
                                    tile.spawn((
                                        Node {
                                            width: Val::Px(12. * scale),
                                            height: Val::Px(12. * scale),
                                            border: UiRect::all(Val::Px(1.5 * scale)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(0.84, 0.96, 1.)),
                                        BorderColor(Color::srgb(0.14, 0.93, 1.)),
                                        BorderRadius::all(Val::Px(1. * scale)),
                                        Transform::from_rotation(Quat::from_rotation_z(
                                            std::f32::consts::FRAC_PI_4,
                                        )),
                                    ));
                                }
                                if brick.boss {
                                    label(
                                        tile,
                                        art,
                                        format!("核心  ♥ {}", brick.hp),
                                        17. * scale.max(0.8),
                                        Color::WHITE,
                                    );
                                }
                                tile.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Percent(8.),
                                        right: Val::Percent(8.),
                                        top: Val::Px(4. * scale_y),
                                        height: Val::Px(3. * scale_y),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.78, 1., 1., 0.65)),
                                    BorderRadius::all(Val::Px(2.)),
                                ));
                            });
                    }
                    for beam in &game.beams {
                        place(
                            board,
                            (beam.x - 3.) * scale,
                            beam.end_y * scale_y,
                            6. * scale,
                            (PADDLE_Y - beam.end_y) * scale_y,
                            1.,
                            Color::srgba(0.48, 0.96, 1., (beam.life / 0.15).clamp(0., 1.)),
                            3.,
                        );
                    }
                    for drop in &game.drops {
                        let color = drop.kind.color();
                        board
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(drop.pos.x * scale - 17. * ball_scale),
                                    top: Val::Px(drop.pos.y * scale_y - 17. * ball_scale),
                                    width: Val::Px(34. * ball_scale),
                                    height: Val::Px(34. * ball_scale),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(color),
                                BorderRadius::all(Val::Percent(50.)),
                            ))
                            .with_children(|p| {
                                label(p, art, drop.kind.label(), 17. * scale.max(0.8), NAVY)
                            });
                    }
                    for spark in &game.sparks {
                        let alpha = (spark.life / 0.38).clamp(0., 1.);
                        place(
                            board,
                            spark.pos.x * scale - 3. * ball_scale,
                            spark.pos.y * scale_y - 3. * ball_scale,
                            6. * ball_scale,
                            6. * ball_scale,
                            1.,
                            spark.color.with_alpha(alpha),
                            3.,
                        );
                    }
                    for ball in &game.balls {
                        for (index, point) in ball.trail.iter().enumerate() {
                            let alpha = (index as f32 + 1.) / (ball.trail.len() as f32 + 1.) * 0.19;
                            place(
                                board,
                                point.x * scale - BALL_R * ball_scale,
                                point.y * scale_y - BALL_R * ball_scale,
                                BALL_R * 2. * ball_scale,
                                BALL_R * 2. * ball_scale,
                                1.,
                                Color::srgba(1., 0.78, 0.37, alpha),
                                BALL_R,
                            );
                        }
                        place(
                            board,
                            ball.pos.x * scale - 13. * ball_scale,
                            ball.pos.y * scale_y - 13. * ball_scale,
                            26. * ball_scale,
                            26. * ball_scale,
                            1.,
                            Color::srgba(1., 0.68, 0.24, 0.30),
                            13.,
                        );
                        place(
                            board,
                            ball.pos.x * scale - BALL_R * ball_scale,
                            ball.pos.y * scale_y - BALL_R * ball_scale,
                            BALL_R * 2. * ball_scale,
                            BALL_R * 2. * ball_scale,
                            1.,
                            Color::srgb(1., 0.93, 0.65),
                            BALL_R,
                        );
                    }
                    let width = game.paddle_width();
                    place(
                        board,
                        game.paddle_x * scale - (width * 0.5 + 6.) * scale,
                        board_h - 49. * scale_y - 4. * scale_y,
                        (width + 12.) * scale,
                        24. * scale_y,
                        1.,
                        Color::srgba(0.20, 0.84, 0.96, 0.22),
                        11.,
                    );
                    place(
                        board,
                        game.paddle_x * scale - width * 0.5 * scale,
                        board_h - 49. * scale_y,
                        width * scale,
                        15. * scale_y,
                        1.,
                        Color::srgb(0.27, 0.82, 0.96),
                        8.,
                    );
                    place(
                        board,
                        game.paddle_x * scale - width * 0.39 * scale,
                        board_h - 46. * scale_y,
                        width * 0.78 * scale,
                        3. * scale_y,
                        1.,
                        Color::srgba(1., 1., 1., 0.65),
                        2.,
                    );
                    if game.ready || game.paused || game.over || game.won {
                        let title = if game.won {
                            "全部通关！"
                        } else if game.over {
                            "游戏结束"
                        } else if game.paused {
                            "已暂停"
                        } else {
                            "准备发球"
                        };
                        let hint = if game.won {
                            "好厉害！再玩一次刷新纪录"
                        } else if game.over {
                            "点击重来，再试一次"
                        } else if game.paused {
                            "点继续或按 P 回到战场"
                        } else {
                            "点击棋盘或按空格开始"
                        };
                        board
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Percent(30.),
                                    top: Val::Percent(51.),
                                    width: Val::Percent(40.),
                                    padding: UiRect::all(Val::Px(10.)),
                                    align_items: AlignItems::Center,
                                    flex_direction: FlexDirection::Column,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.05, 0.12, 0.22, 0.78)),
                                BorderRadius::all(Val::Px(12.)),
                            ))
                            .with_children(|p| {
                                label(
                                    p,
                                    art,
                                    title,
                                    if small { 22. } else { 28. },
                                    Color::srgb(1., 0.84, 0.53),
                                );
                                label(p, art, hint, if small { 12. } else { 15. }, Color::WHITE);
                            });
                    }
                });
            });
            let controls_top = if portrait {
                viewport_height - if narrow_portrait_controls { 102. } else { 56. }
            } else {
                (board_top + board_h + 12.)
                    .min(viewport_height - 50.)
                    .max(0.)
            };
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(if portrait { 14. } else { 16. }),
                top: Val::Px(controls_top),
                width: Val::Px(if portrait {
                    142. * portrait_control_scale
                } else {
                    side_w
                }),
                column_gap: Val::Px(8. * if portrait { portrait_control_scale } else { 1. }),
                ..row()
            })
            .with_children(|controls| {
                button(
                    controls,
                    art,
                    "◀",
                    Action::BreakoutNudge(-1),
                    if portrait {
                        side_w * 0.46 * portrait_control_scale
                    } else {
                        ((side_w - 8.) / 2.).max(32.)
                    },
                    42.,
                    Color::srgb(0.06, 0.22, 0.48),
                    Color::WHITE,
                );
                button(
                    controls,
                    art,
                    "▶",
                    Action::BreakoutNudge(1),
                    if portrait {
                        side_w * 0.46 * portrait_control_scale
                    } else {
                        ((side_w - 8.) / 2.).max(32.)
                    },
                    42.,
                    Color::srgb(0.06, 0.22, 0.48),
                    Color::WHITE,
                );
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(if portrait {
                    if narrow_portrait_controls {
                        14.
                    } else {
                        viewport_width - 256. * portrait_control_scale
                    }
                } else {
                    board_left
                }),
                top: Val::Px(controls_top + if narrow_portrait_controls { 50. } else { 0. }),
                width: Val::Px(if portrait {
                    if narrow_portrait_controls {
                        (viewport_width - 28.).max(120.)
                    } else {
                        244. * portrait_control_scale
                    }
                } else {
                    board_w
                }),
                justify_content: if narrow_portrait_controls {
                    JustifyContent::Center
                } else {
                    JustifyContent::FlexEnd
                },
                column_gap: Val::Px(
                    8. * if portrait {
                        portrait_control_scale
                    } else {
                        landscape_button_scale
                    },
                ),
                ..row()
            })
            .with_children(|controls| {
                button(
                    controls,
                    art,
                    if game.ready {
                        "发球"
                    } else if game.paused {
                        "继续"
                    } else {
                        "暂停"
                    },
                    Action::BreakoutToggle,
                    (if small { 70. } else { 88. })
                        * if portrait {
                            portrait_control_scale
                        } else {
                            landscape_button_scale
                        },
                    42.,
                    Color::srgb(0.12, 0.30, 0.78),
                    Color::WHITE,
                );
                button(
                    controls,
                    art,
                    "重来",
                    Action::BreakoutReset,
                    (if small { 64. } else { 78. })
                        * if portrait {
                            portrait_control_scale
                        } else {
                            landscape_button_scale
                        },
                    42.,
                    Color::srgb(0.18, 0.17, 0.47),
                    Color::WHITE,
                );
                button(
                    controls,
                    art,
                    "游戏库",
                    Action::Library,
                    (if small { 72. } else { 84. })
                        * if portrait {
                            portrait_control_scale
                        } else {
                            landscape_button_scale
                        },
                    42.,
                    Color::srgb(0.07, 0.12, 0.28),
                    Color::WHITE,
                );
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_has_bricks_and_serve_ball_tracks_paddle() {
        let mut game = BreakoutGame::new();
        assert_eq!(game.stage, 1);
        assert_eq!(game.bricks.len(), 14);
        assert!(game.bricks.iter().any(|brick| brick.special));
        game.move_paddle(700.);
        assert_eq!(game.balls[0].pos.x, 700.);
        game.launch();
        assert!(!game.ready);
        assert!(game.balls[0].vel.y < 0.);
    }

    #[test]
    fn ball_trail_keeps_two_points_for_neon_afterimage() {
        let mut game = BreakoutGame::new();
        game.launch();
        for _ in 0..8 {
            game.advance(0.02);
        }
        assert_eq!(game.balls[0].trail.len(), 2);
    }

    #[test]
    fn missing_last_ball_costs_one_life_and_reserves() {
        let mut game = BreakoutGame::new();
        game.launch();
        game.balls[0].pos.y = FIELD_H + BALL_R + 20.;
        game.advance(0.01);
        assert_eq!(game.lives, 2);
        assert!(game.ready);
        assert_eq!(game.balls.len(), 1);
    }

    #[test]
    fn clearing_each_stage_reaches_victory() {
        let mut game = BreakoutGame::new();
        for expected in 2..=3 {
            for brick in &mut game.bricks {
                brick.hp = 0;
            }
            game.advance(0.01);
            assert_eq!(game.stage, expected);
            assert!(game.ready);
        }
        for brick in &mut game.bricks {
            brick.hp = 0;
        }
        game.advance(0.01);
        assert!(game.won);
    }

    #[test]
    fn powerups_change_paddle_and_create_multiple_balls() {
        let mut game = BreakoutGame::new();
        game.apply_bonus(BonusKind::Wide);
        assert!(game.paddle_width() > 112.);
        game.apply_bonus(BonusKind::Multi);
        assert_eq!(game.balls.len(), 3);
        game.apply_bonus(BonusKind::Laser);
        assert!(game.laser_for > 0.);
    }

    #[test]
    fn ball_breaks_a_brick_and_scores() {
        let mut game = BreakoutGame::new();
        game.launch();
        let brick_index = game
            .bricks
            .iter()
            .position(|brick| !brick.special)
            .expect("stage 1 has ordinary bricks");
        let brick = &game.bricks[brick_index];
        game.balls[0].pos = Vec2::new(
            brick.pos.x + brick.size.x * 0.5,
            brick.pos.y + brick.size.y + 11.,
        );
        game.balls[0].vel = Vec2::new(0., -360.);
        // One integration step isolates a single brick contact. Longer frames
        // can advance the ball through the one-cell row gap after its bounce.
        game.advance(0.009);
        assert_eq!(game.bricks[brick_index].hp, 0);
        assert!(game.score > 0);
        assert!(game.balls[0].vel.y > 0.);
    }

    #[test]
    fn paddle_bounces_ball_back_up() {
        let mut game = BreakoutGame::new();
        game.launch();
        game.balls[0].pos = Vec2::new(game.paddle_x + 20., PADDLE_Y - 20.);
        game.balls[0].vel = Vec2::new(0., 370.);
        game.advance(0.05);
        assert!(game.balls[0].vel.y < 0.);
        assert!(game.balls[0].vel.x > 0.);
    }
}

/// The playfield keeps the model's 900:500 aspect and its original pointer mapping.
pub(super) fn storybook_board(p: &mut ChildSpawnerCommands, s: &Session, art: &Art, k: f32) {
    let game = &s.breakout;
    let z = 1.02;
    let a = &art.storybook.breakout_atlas;
    p.spawn((
        BreakoutBoard,
        WorldInputBlocker,
        Node {
            overflow: Overflow::clip(),
            ..storybook::area([382., 195., FIELD_W * z, FIELD_H * z], k)
        },
    ))
    .with_children(|board| {
        for brick in game.bricks.iter().filter(|b| b.hp > 0) {
            let y = 228. + (brick.hue % 4) as f32 * 50.;
            let r = [
                brick.pos.x * z,
                brick.pos.y * z,
                brick.size.x * z,
                brick.size.y * z,
            ];
            storybook::sample(board, a, r, [268., y, 369., y + 43.], k);
            if brick.flash > 0. {
                board.spawn((
                    storybook::area(r, k),
                    BackgroundColor(Color::srgba(1., 1., 1., 0.6)),
                ));
            }
            if brick.max_hp > 1 {
                storybook::words(
                    board,
                    art,
                    r,
                    if brick.boss {
                        format!("核心 {}", brick.hp)
                    } else {
                        brick.hp.to_string()
                    },
                    18.,
                    INK,
                    k,
                );
            }
        }
        for ball in &game.balls {
            for (i, point) in ball.trail.iter().enumerate() {
                place(
                    board,
                    (point.x - 2.) * z,
                    (point.y - 2.) * z,
                    4. * z,
                    4. * z,
                    k,
                    Color::srgba(
                        0.75,
                        0.58,
                        0.16,
                        i as f32 / ball.trail.len().max(1) as f32 * 0.3,
                    ),
                    3.,
                );
            }
            storybook::sample(
                board,
                a,
                [
                    (ball.pos.x - BALL_R) * z,
                    (ball.pos.y - BALL_R) * z,
                    BALL_R * 2. * z,
                    BALL_R * 2. * z,
                ],
                [820., 597., 855., 633.],
                k,
            );
        }
        let pw = game.paddle_width();
        storybook::sample(
            board,
            a,
            [(game.paddle_x - pw / 2.) * z, PADDLE_Y * z, pw * z, 18. * z],
            [710., 654., 965., 695.],
            k,
        );
        for drop in &game.drops {
            board
                .spawn((
                    Node {
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..storybook::area(
                            [
                                (drop.pos.x - 17.) * z,
                                (drop.pos.y - 17.) * z,
                                34. * z,
                                34. * z,
                            ],
                            k,
                        )
                    },
                    BackgroundColor(drop.kind.color()),
                    BorderRadius::all(Val::Percent(50.)),
                ))
                .with_children(|p| label(p, art, drop.kind.label(), 18. * k, INK));
        }
        for beam in &game.beams {
            place(
                board,
                (beam.x - 3.) * z,
                beam.end_y * z,
                6. * z,
                (PADDLE_Y - beam.end_y) * z,
                k,
                Color::srgba(0.4, 0.8, 0.75, (beam.life / 0.15).clamp(0., 1.)),
                3.,
            );
        }
        for spark in &game.sparks {
            place(
                board,
                (spark.pos.x - 3.) * z,
                (spark.pos.y - 3.) * z,
                6. * z,
                6. * z,
                k,
                spark.color.with_alpha((spark.life / 0.38).clamp(0., 1.)),
                3.,
            );
        }
    });
}
