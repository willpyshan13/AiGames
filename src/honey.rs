//! A warm, toy-like take on the classic hook-and-grab game.
//! The scene is all retained-mode UI so it scales cleanly on phones.
use super::*;

#[derive(Clone)]
struct Treasure {
    x: f32,
    y: f32,
    kind: u8,
}

pub(super) struct HoneyGame {
    treasures: Vec<Treasure>,
    pub(super) score: u32,
    pub(super) jars: u32,
    swing_phase: f32,
    angle: f32,
    hook: f32,
    flying: bool,
    pulling: bool,
    caught: Option<Treasure>,
    sparkle: f32,
    move_phase: f32,
    aim_offset: f32,
    redraw: f32,
    feedback: String,
}

impl HoneyGame {
    #[cfg(debug_assertions)]
    pub(super) fn qa_state(&self) -> serde_json::Value {
        serde_json::json!({"flying": self.flying, "pulling": self.pulling,
            "hook": self.hook, "score": self.score, "jars": self.jars, "aim_offset": self.aim_offset,
            "feedback": self.feedback})
    }
    pub(super) fn new() -> Self {
        Self {
            treasures: vec![
                Treasure {
                    x: 0.21,
                    y: 0.20,
                    kind: 0,
                },
                Treasure {
                    x: 0.32,
                    y: 0.26,
                    kind: 1,
                },
                Treasure {
                    x: 0.54,
                    y: 0.25,
                    kind: 2,
                },
                Treasure {
                    x: 0.45,
                    y: 0.37,
                    kind: 3,
                },
                Treasure {
                    x: 0.66,
                    y: 0.39,
                    kind: 3,
                },
            ],
            score: 0,
            jars: 0,
            swing_phase: 0.,
            angle: 0.,
            hook: 0.12,
            flying: false,
            pulling: false,
            caught: None,
            sparkle: 0.,
            move_phase: 0.,
            aim_offset: 0.,
            redraw: 0.,
            feedback: "等抓钩对准蜂蜜，轻点画面发射！".into(),
        }
    }
    pub(super) fn reset(&mut self) {
        *self = Self::new();
    }

    fn hook_pos(&self) -> Vec2 {
        // The pivot sits under the bear's little crane, near the centre top.
        Vec2::new(
            0.38 + self.angle.sin() * self.hook,
            0.42 - self.angle.cos() * self.hook,
        )
    }
    pub(super) fn adjust_angle(&mut self, delta: f32) {
        if self.flying || self.pulling {
            return;
        }
        self.aim_offset = (self.aim_offset + delta).clamp(-0.72, 0.72);
        self.angle = (self.swing_phase.sin() * 0.62 + self.aim_offset).clamp(-1.15, 1.15);
        self.feedback = "瞄准枝头的蜂蜜罐".into();
    }
    pub(super) fn launch(&mut self) {
        if self.flying || self.pulling {
            return;
        }
        self.flying = true;
        self.feedback = "抓钩出发！".into();
    }
    fn value(kind: u8) -> u32 {
        [20, 45, 90][kind as usize]
    }
    fn name(kind: u8) -> &'static str {
        ["蜂蜜罐", "金蜂蜜", "彩虹蜜"][kind as usize]
    }
    pub(super) fn advance(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0., 0.05);
        self.sparkle = (self.sparkle - dt).max(0.);
        if self.jars >= 3 {
            self.move_phase += dt * 1.1;
            let mut mover_index = 0usize;
            for treasure in &mut self.treasures {
                if treasure.kind == 0 {
                    let phase = self.move_phase + mover_index as f32 * 1.8;
                    treasure.x = (0.39 + phase.sin() * 0.16).clamp(0.18, 0.62);
                    treasure.y = (0.25 + phase.cos() * 0.025 + (mover_index % 2) as f32 * 0.05)
                        .clamp(0.18, 0.34);
                    mover_index += 1;
                }
            }
        }
        if !self.flying && !self.pulling {
            self.swing_phase += dt * 1.65;
            self.angle = (self.swing_phase.sin() * 0.62 + self.aim_offset).clamp(-1.15, 1.15);
        }
        if self.flying {
            self.hook += dt * 0.68;
            let p = self.hook_pos();
            if self
                .treasures
                .iter()
                .any(|t| t.kind == 3 && p.distance(Vec2::new(t.x, t.y)) < 0.085)
            {
                self.caught = None;
                self.pulling = true;
                self.flying = false;
                self.feedback = "勾到石头了！避开灰色障碍，再瞄准蜂蜜罐。".into();
            } else if let Some(index) = self
                .treasures
                .iter()
                .position(|t| t.kind < 3 && p.distance(Vec2::new(t.x, t.y)) < 0.075)
            {
                let t = self.treasures.remove(index);
                let kind = t.kind;
                self.caught = Some(t);
                self.pulling = true;
                self.flying = false;
                self.feedback = format!("抓到{}啦，快拉回来！", Self::name(kind));
            } else if self.hook > 0.95 {
                self.pulling = true;
                self.flying = false;
                self.feedback = "差一点点，再瞄准蜂蜜试试！".into();
            }
        }
        if self.pulling {
            self.hook -= dt * 0.92;
            if self.hook <= 0.12 {
                self.hook = 0.12;
                self.pulling = false;
                if let Some(t) = self.caught.take() {
                    let points = Self::value(t.kind);
                    self.score += points;
                    self.jars += 1;
                    let seed = self.jars.wrapping_mul(37);
                    self.treasures.push(Treasure {
                        x: 0.22 + (seed % 33) as f32 / 100.,
                        y: 0.20 + (seed % 11) as f32 / 100.,
                        kind: (self.jars % 3) as u8,
                    });
                    self.sparkle = 0.85;
                    self.feedback = if self.jars == 3 {
                        format!(
                            "太棒了！{} +{} 分。移动蜂蜜罐出现了！",
                            Self::name(t.kind),
                            points
                        )
                    } else {
                        format!("太棒了！{} +{} 蜂蜜分", Self::name(t.kind), points)
                    };
                }
            }
        }
        self.redraw += dt;
        if self.redraw >= 1. / 30. {
            self.redraw = 0.;
            true
        } else {
            self.flying || self.pulling || self.sparkle > 0.
        }
    }
}

pub(super) fn honey_ui(commands: &mut Commands, s: &Session, art: &Art, compact: bool) {
    let game = &s.honey;
    let px = if compact { 14. } else { 32. };
    let title = if compact { 22. } else { 28. };
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::BLACK),
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(art.honey_story.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
            ));
            for t in &game.treasures {
                let size = if compact { 54. } else { 72. };
                if t.kind == 3 {
                    root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(t.x * 100.),
                            top: Val::Percent(t.y * 100.),
                            width: Val::Px(if compact { 42. } else { 58. }),
                            height: Val::Px(if compact { 36. } else { 48. }),
                            margin: UiRect::all(Val::Px(if compact { -21. } else { -29. })),
                            border: UiRect::all(Val::Px(3.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.42, 0.39, 0.33)),
                        BorderColor(Color::srgb(0.72, 0.67, 0.54)),
                        BorderRadius::all(Val::Percent(50.)),
                        ZIndex(2),
                    ));
                    continue;
                }
                let mut jar = ImageNode::new(art.honey_jar.clone());
                jar.color = honey_tint(t.kind);
                root.spawn((
                    jar,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(t.x * 100.),
                        top: Val::Percent(t.y * 100.),
                        width: Val::Px(size),
                        height: Val::Px(size),
                        margin: UiRect::all(Val::Px(-size * 0.5)),
                        ..default()
                    },
                    ZIndex(2),
                ));
            }
            if game.caught.is_some() {
                let hook = game.hook_pos();
                let size = if compact { 52. } else { 68. };
                let mut jar = ImageNode::new(art.honey_jar.clone());
                jar.color = honey_tint(game.caught.as_ref().unwrap().kind);
                root.spawn((
                    jar,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(hook.x * 100.),
                        top: Val::Percent(hook.y * 100.),
                        width: Val::Px(size),
                        height: Val::Px(size),
                        margin: UiRect::all(Val::Px(-size * 0.5)),
                        ..default()
                    },
                    ZIndex(5),
                ));
            }
            // Rope and hook are recomposed every animation frame. Their endpoint is also the collision point.
            let hook = game.hook_pos();
            let pivot = Vec2::new(0.38, 0.42);
            let delta = hook - pivot;
            let aspect = if compact { 9. / 16. } else { 16. / 9. };
            let rope_len = ((delta.x * aspect).powi(2) + delta.y.powi(2)).sqrt() * 100.;
            // Center the strand between the bear's rod tip and the claw; its
            // rotation follows the same endpoints used for collision checks.
            let rope_top = (pivot.y + hook.y) * 50. - rope_len * 0.5;
            let rope_left = (pivot.x + hook.x) * 50.;
            let rope_rotation = (-delta.x * aspect).atan2(delta.y);
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(rope_left),
                    top: Val::Percent(rope_top),
                    width: Val::Px(6.),
                    height: Val::Percent(rope_len),
                    margin: UiRect::all(Val::Px(-3.)),
                    ..default()
                },
                Transform::from_rotation(Quat::from_rotation_z(rope_rotation)),
                BackgroundColor(Color::srgb(0.17, 0.10, 0.06)),
                BorderRadius::all(Val::Px(4.)),
                ZIndex(6),
            ));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(rope_left),
                    top: Val::Percent(rope_top),
                    width: Val::Px(2.),
                    height: Val::Percent(rope_len),
                    margin: UiRect::all(Val::Px(-1.)),
                    ..default()
                },
                Transform::from_rotation(Quat::from_rotation_z(rope_rotation)),
                BackgroundColor(Color::srgb(0.56, 0.34, 0.17)),
                BorderRadius::all(Val::Px(2.)),
                ZIndex(7),
            ));
            let claw_size = if compact { 58. } else { 76. };
            root.spawn((
                ImageNode::new(art.honey_claw.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(hook.x * 100.),
                    top: Val::Percent(hook.y * 100.),
                    width: Val::Px(claw_size),
                    height: Val::Px(claw_size),
                    margin: UiRect::all(Val::Px(-claw_size * 0.5)),
                    ..default()
                },
                ZIndex(7),
            ));
            if game.sparkle > 0. {
                for (x, y) in [(38., 34.), (62., 32.), (48., 44.), (56., 50.), (43., 52.)] {
                    root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(x),
                            top: Val::Percent(y),
                            ..default()
                        },
                        ZIndex(20),
                    ))
                    .with_children(|p| {
                        label(
                            p,
                            art,
                            "✦",
                            if compact { 22. } else { 30. },
                            Color::srgba(1., 0.94, 0.35, game.sparkle / 0.85),
                        )
                    });
                }
            }
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(px),
                    right: Val::Px(px),
                    top: Val::Px(if compact { 12. } else { 18. }),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                },
                ZIndex(30),
            ))
            .with_children(|top| {
                top.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::axes(Val::Px(14.), Val::Px(8.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.98, 0.88, 0.65, 0.92)),
                    BorderRadius::all(Val::Px(12.)),
                ))
                .with_children(|p| {
                    label(p, art, "小熊寻蜜", title, Color::srgb(0.34, 0.22, 0.11));
                    label(
                        p,
                        art,
                        "摇摇抓钩 · 收集甜甜蜂蜜",
                        if compact { 12. } else { 15. },
                        Color::srgb(0.42, 0.31, 0.16),
                    );
                });
                top.spawn((
                    Node {
                        padding: UiRect::all(Val::Px(8.)),
                        column_gap: Val::Px(8.),
                        ..row()
                    },
                    BackgroundColor(Color::srgba(0.98, 0.88, 0.65, 0.92)),
                    BorderRadius::all(Val::Px(12.)),
                ))
                .with_children(|p| {
                    label(
                        p,
                        art,
                        format!("蜂蜜分 {}", game.score),
                        if compact { 14. } else { 17. },
                        Color::srgb(0.33, 0.23, 0.08),
                    );
                    button(
                        p,
                        art,
                        "?",
                        Action::Help,
                        38.,
                        36.,
                        Color::srgb(0.46, 0.29, 0.15),
                        Color::WHITE,
                    );
                    button(
                        p,
                        art,
                        "游戏库",
                        Action::Library,
                        if compact { 70. } else { 86. },
                        36.,
                        Color::srgb(0.46, 0.29, 0.15),
                        Color::WHITE,
                    );
                });
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.),
                    top: Val::Px(if compact { 14. } else { 20. }),
                    padding: UiRect::axes(Val::Px(if compact { 10. } else { 18. }), Val::Px(8.)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..row()
                },
                BackgroundColor(Color::srgba(0.98, 0.88, 0.65, 0.94)),
                BorderRadius::all(Val::Px(18.)),
                ZIndex(31),
            ))
            .with_children(|status| {
                let stage = game.jars / 3 + 1;
                let stage_progress = game.jars % 3;
                label(
                    status,
                    art,
                    format!("第{}轮 · 蜂蜜 {}/3", stage, stage_progress),
                    if compact { 16. } else { 20. },
                    Color::srgb(0.42, 0.25, 0.08),
                )
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.),
                    top: Val::Percent(if compact { 61. } else { 68. }),
                    max_width: Val::Percent(72.),
                    justify_self: JustifySelf::Center,
                    ..default()
                },
                ZIndex(30),
            ))
            .with_children(|p| {
                label(
                    p,
                    art,
                    &game.feedback,
                    if compact { 14. } else { 17. },
                    Color::srgb(1., 0.96, 0.76),
                )
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(px),
                    right: Val::Px(px),
                    bottom: Val::Px(14.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                },
                ZIndex(30),
            ))
            .with_children(|bottom| {
                bottom
                    .spawn((
                        Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.),
                            padding: UiRect::axes(Val::Px(10.), Val::Px(6.)),
                            ..row()
                        },
                        BackgroundColor(Color::srgba(0.98, 0.88, 0.65, 0.94)),
                        BorderRadius::all(Val::Px(16.)),
                    ))
                    .with_children(|aim| {
                        button(
                            aim,
                            art,
                            "◀",
                            Action::HoneyAimLeft,
                            48.,
                            44.,
                            Color::srgb(0.88, 0.48, 0.13),
                            Color::WHITE,
                        );
                        label(
                            aim,
                            art,
                            "调整角度",
                            if compact { 13. } else { 16. },
                            Color::srgb(0.34, 0.22, 0.11),
                        );
                        button(
                            aim,
                            art,
                            "▶",
                            Action::HoneyAimRight,
                            48.,
                            44.,
                            Color::srgb(0.88, 0.48, 0.13),
                            Color::WHITE,
                        );
                    });
                button(
                    bottom,
                    art,
                    if game.flying || game.pulling {
                        "抓钩发射中"
                    } else {
                        "发射钩爪"
                    },
                    Action::HoneyLaunch,
                    if compact { 132. } else { 170. },
                    if compact { 50. } else { 62. },
                    Color::srgb(0.96, 0.56, 0.11),
                    Color::WHITE,
                );
                button(
                    bottom,
                    art,
                    "重来",
                    Action::HoneyReset,
                    62.,
                    34.,
                    Color::srgb(0.23, 0.45, 0.34),
                    Color::WHITE,
                );
            });
        });
}

fn honey_tint(kind: u8) -> Color {
    match kind {
        1 => Color::srgb(1., 0.84, 0.35),
        2 => Color::srgb(0.78, 0.94, 1.),
        _ => Color::WHITE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn launch_moves_hook() {
        let mut game = HoneyGame::new();
        game.launch();
        for _ in 0..10 {
            game.advance(0.05);
        }
        assert!(game.hook > 0.05);
    }
    #[test]
    fn aim_buttons_change_the_hook_angle_within_limits() {
        let mut game = HoneyGame::new();
        game.adjust_angle(0.18);
        assert!(game.qa_state()["aim_offset"].as_f64().unwrap() > 0.0);
        for _ in 0..20 {
            game.adjust_angle(0.18);
        }
        assert!(game.aim_offset <= 0.72);
        game.launch();
        let locked = game.aim_offset;
        game.adjust_angle(-0.18);
        assert_eq!(game.aim_offset, locked);
    }
    #[test]
    fn reset_restores_honey() {
        let mut game = HoneyGame::new();
        game.score = 99;
        game.reset();
        assert_eq!(game.score, 0);
        assert_eq!(
            game.treasures.iter().filter(|item| item.kind < 3).count(),
            3
        );
        assert_eq!(
            game.treasures.iter().filter(|item| item.kind == 3).count(),
            2
        );
    }
}
