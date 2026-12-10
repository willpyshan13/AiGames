use super::*;
const GOLD: Color = Color::srgb(1., 0.79, 0.28);
const DARK: Color = Color::srgb(0.035, 0.065, 0.15);
const NAMES: [&str; 5] = ["樱桃", "柠檬", "葡萄", "橙子", "幸运 7"];
pub(super) struct ArcadeGame {
    pub(super) reels: [f32; 3],
    pub(super) stopped: [bool; 3],
    pub(super) target: [usize; 3],
    pub(super) spinning: bool,
    pub(super) won: bool,
    pub(super) attempts_left: u8,
    pub(super) rounds_won: u32,
    pub(super) round: u32,
    feedback: String,
    seed: u64,
}
impl ArcadeGame {
    #[cfg(debug_assertions)]
    pub(super) fn qa_state(&self) -> serde_json::Value {
        serde_json::json!({"spinning": self.spinning, "won": self.won, "stopped": self.stopped,
            "target": self.target, "attempts_left": self.attempts_left,
            "rounds_won": self.rounds_won, "round": self.round})
    }
    pub(super) fn new() -> Self {
        Self {
            reels: [0., 1.7, 3.2],
            stopped: [true; 3],
            target: [0, 4, 2],
            spinning: false,
            won: false,
            attempts_left: 3,
            rounds_won: 0,
            round: 1,
            feedback: "看清目标组合，按节奏逐列停轮。".into(),
            seed: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(7)
                | 1,
        }
    }
    fn next(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }
    pub(super) fn spin(&mut self) {
        if self.spinning || self.won || self.attempts_left == 0 {
            return;
        }
        for i in 0..3 {
            self.reels[i] = (self.next() % 500) as f32 / 100.;
        }
        self.stopped = [false; 3];
        self.spinning = true;
        self.feedback = "转轮启动！逐列按下停止键。".into();
    }
    pub(super) fn stop(&mut self, reel: usize) {
        if !self.spinning || reel >= 3 || self.stopped[reel] {
            return;
        }
        self.reels[reel] = self.reels[reel].round().rem_euclid(NAMES.len() as f32);
        self.stopped[reel] = true;
        if self.stopped.iter().all(|&stopped| stopped) {
            self.spinning = false;
            self.attempts_left = self.attempts_left.saturating_sub(1);
            let result = self
                .reels
                .map(|position| position.round() as usize % NAMES.len());
            if result == self.target {
                self.won = true;
                self.rounds_won += 1;
                self.feedback = "三列全中！目标组合完成。".into();
            } else if self.attempts_left == 0 {
                self.feedback = "本轮机会用完了，查看结果后再开新一轮。".into();
            } else {
                self.feedback = format!(
                    "本次 {} · 还剩 {} 次机会。",
                    Self::describe(result),
                    self.attempts_left
                );
            }
        }
    }
    fn describe(result: [usize; 3]) -> String {
        result
            .into_iter()
            .map(|symbol| NAMES[symbol])
            .collect::<Vec<_>>()
            .join(" · ")
    }
    pub(super) fn new_round(&mut self) {
        if self.spinning || (self.attempts_left > 0 && !self.won) {
            return;
        }
        self.round = self.round.wrapping_add(1);
        self.target = std::array::from_fn(|_| (self.next() % NAMES.len() as u64) as usize);
        self.attempts_left = 3;
        self.won = false;
        self.stopped = [true; 3];
        self.feedback = "新目标已准备好，找准节奏逐列停轮。".into();
    }
    pub(super) fn preview(&mut self) {
        self.target = [0, 4, 2];
        self.reels = [0., 4., 2.];
        self.attempts_left = 2;
        self.rounds_won = 1;
        self.won = true;
        self.stopped = [true; 3];
        self.feedback = "三列全中！目标组合完成。".into();
    }
    pub(super) fn advance(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0., 0.1);
        if self.spinning {
            for i in 0..3 {
                if !self.stopped[i] {
                    let speed = 2.4 + i as f32 * 0.32;
                    self.reels[i] = (self.reels[i] + dt * speed).rem_euclid(NAMES.len() as f32);
                }
            }
            true
        } else {
            false
        }
    }
}
fn rect(p: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, h: f32, c: Color, r: f32) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(x),
            top: Val::Percent(y),
            width: Val::Percent(w),
            height: Val::Percent(h),
            ..default()
        },
        BackgroundColor(c),
        BorderRadius::all(Val::Px(r)),
    ));
}
fn fruit(p: &mut ChildSpawnerCommands, symbol: usize) {
    match symbol {
        0 => {
            rect(p, 32., 10., 5., 35., TEAL, 3.);
            rect(p, 55., 13., 5., 30., TEAL, 3.);
            rect(p, 32., 8., 28., 7., TEAL, 3.);
            rect(p, 12., 35., 42., 42., Color::srgb(0.91, 0.22, 0.32), 25.);
            rect(p, 45., 39., 40., 40., Color::srgb(0.98, 0.34, 0.38), 25.);
            rect(p, 22., 41., 9., 13., Color::srgb(1., 0.68, 0.66), 8.);
            rect(p, 54., 46., 8., 10., Color::srgb(1., 0.73, 0.7), 8.);
        }
        1 => {
            rect(p, 8., 29., 78., 47., GOLD, 28.);
            rect(p, 3., 47., 18., 15., GOLD, 8.);
            rect(p, 77., 42., 16., 15., GOLD, 8.);
            rect(p, 24., 38., 36., 8., Color::srgb(1., 0.94, 0.61), 5.);
            rect(p, 51., 15., 29., 14., MINT, 10.);
        }
        2 => {
            rect(p, 43., 4., 5., 20., TEAL, 3.);
            rect(p, 46., 6., 28., 13., MINT, 10.);
            for (x, y) in [
                (20., 25.),
                (45., 25.),
                (12., 44.),
                (36., 44.),
                (60., 44.),
                (25., 63.),
                (48., 63.),
                (37., 79.),
            ] {
                rect(p, x, y, 23., 23., Color::srgb(0.57, 0.36, 0.81), 14.);
                rect(p, x + 4., y + 3., 7., 6., Color::srgb(0.79, 0.64, 0.94), 5.);
            }
        }
        3 => {
            rect(p, 16., 21., 65., 65., Color::srgb(1., 0.55, 0.17), 36.);
            rect(p, 49., 7., 29., 15., MINT, 10.);
            rect(p, 43., 13., 5., 14., TEAL, 3.);
            rect(p, 26., 33., 9., 18., Color::srgb(1., 0.78, 0.4), 7.);
        }
        _ => {
            rect(p, 13., 10., 73., 78., GOLD, 18.);
            rect(p, 27., 25., 43., 12., DARK, 3.);
            rect(p, 57., 35., 12., 13., DARK, 2.);
            rect(p, 48., 46., 12., 15., DARK, 2.);
            rect(p, 39., 59., 12., 16., DARK, 2.);
            rect(p, 20., 17., 35., 4., PAPER, 3.);
        }
    }
}

#[derive(Component)]
pub(super) enum ArcadeMotion {
    Fruit(usize, usize, f32, f32),
}
pub(super) fn arcade_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    let g = &s.arcade;
    // Orientation follows the viewport ratio, not a fixed width breakpoint;
    // portrait tablets should keep the reel as the main stage too.
    let portrait = width < height;
    // Budget the lower target/controls panel first so a short portrait window
    // cannot push it below the viewport; then scale the cabinet into the rest.
    let compact_portrait = portrait && height < 420.;
    let cabinet_y = if compact_portrait { 56. } else { 78. };
    let cabinet_w = if portrait {
        (width - 24.).max(1.)
    } else {
        (width * 0.62).min(790.).max(520.)
    };
    let cabinet_h = if portrait {
        let panel_budget = if compact_portrait {
            (height * 0.32).clamp(90., 125.)
        } else {
            (height * 0.33).clamp(240., 300.)
        };
        (height - cabinet_y - 10. - panel_budget)
            .clamp(140., if compact_portrait { 410. } else { 590. })
            .min(height * if compact_portrait { 0.56 } else { 0.60 })
    } else {
        (height - 112.).clamp(250., 620.)
    };
    let cabinet_x = if portrait { 12. } else { 20. };
    let side_x = if portrait {
        12.
    } else {
        cabinet_x + cabinet_w + 28.
    };
    let side_y = if portrait {
        cabinet_y + cabinet_h + 10.
    } else {
        82.
    };
    let side_w = if portrait {
        (width - 24.).max(1.)
    } else {
        (width - side_x - 24.).max(220.)
    };
    let scale_floor = if portrait {
        let floor = if compact_portrait { 0.30 } else { 0.42 };
        ((height - side_y).max(0.) / 345.).clamp(floor, 0.58)
    } else {
        0.58
    };
    let scale = (cabinet_w / 790.)
        .min(cabinet_h / 620.)
        .clamp(scale_floor, 1.);
    let reel_w = if portrait {
        ((cabinet_w - 74. * scale) / 3.).max(40.)
    } else {
        ((cabinet_w - 74.) / 3.).max(72.)
    };
    let reel_min_h = if portrait && cabinet_h < 200. {
        60.
    } else {
        100.
    };
    let reel_h = (cabinet_h * 0.43).clamp(reel_min_h, 250.);
    let reel_top = cabinet_h * 0.25;
    let reel_gap = 8. * scale;
    let reel_step = reel_h / 3.;
    // Keep each fruit inside its own visible reel cell; the former fixed minimum
    // made neighboring symbols overlap on short portrait reels.
    let symbol_size = (reel_step * 0.72).clamp(18., 84.);
    let first_reel_x = (cabinet_w - reel_w * 3. - reel_gap * 2.) * 0.5;
    let berry = Color::srgb_u8(126, 25, 36);
    let cherry = Color::srgb_u8(209, 56, 47);
    let cream = Color::srgb_u8(255, 246, 222);
    let dark = Color::srgb_u8(54, 29, 30);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(32, 25, 32)),
        ))
        .with_children(|root| {
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(20.),
                right: Val::Px(20.),
                top: Val::Px(10.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..row()
            })
            .with_children(|header| {
                header
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|brand| {
                        label(brand, art, "经典水果机", 27. * scale, GOLD);
                        label(
                            brand,
                            art,
                            "节奏挑战 · 看目标组合逐列停轮",
                            13. * scale,
                            Color::srgb_u8(213, 195, 175),
                        );
                    });
                header
                    .spawn(Node {
                        column_gap: Val::Px(8. * scale),
                        flex_shrink: 0.,
                        ..row()
                    })
                    .with_children(|nav| {
                        button(
                            nav,
                            art,
                            "怎么玩",
                            Action::Help,
                            100. * scale,
                            38. * scale,
                            berry,
                            Color::WHITE,
                        );
                        button(
                            nav,
                            art,
                            "游戏库",
                            Action::Library,
                            100. * scale,
                            38. * scale,
                            berry,
                            Color::WHITE,
                        );
                    });
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(cabinet_x),
                    top: Val::Px(cabinet_y),
                    width: Val::Px(cabinet_w),
                    height: Val::Px(cabinet_h),
                    padding: UiRect::all(Val::Px(10. * scale)),
                    border: UiRect::all(Val::Px(5. * scale)),
                    ..default()
                },
                BackgroundColor(berry),
                BorderColor(GOLD),
                BorderRadius::all(Val::Px(24. * scale)),
            ))
            .with_children(|cab| {
                cab.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(16. * scale),
                        right: Val::Px(16. * scale),
                        top: Val::Px(12. * scale),
                        height: Val::Px(40. * scale),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        ..row()
                    },
                    BackgroundColor(Color::srgb_u8(43, 30, 31)),
                    BorderColor(GOLD),
                    BorderRadius::all(Val::Px(12. * scale)),
                ))
                .with_children(|marquee| {
                    label(
                        marquee,
                        art,
                        format!("第 {} 轮", g.round),
                        18. * scale,
                        GOLD,
                    );
                    label(
                        marquee,
                        art,
                        if g.won {
                            "目标达成"
                        } else {
                            "精准停下三列"
                        },
                        17. * scale,
                        Color::WHITE,
                    );
                });
                for i in 0..3 {
                    let x = first_reel_x + i as f32 * (reel_w + reel_gap);
                    cab.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x),
                            top: Val::Px(reel_top),
                            width: Val::Px(reel_w),
                            height: Val::Px(reel_h),
                            overflow: Overflow::clip(),
                            border: UiRect::all(Val::Px(4. * scale)),
                            ..default()
                        },
                        BackgroundColor(cream),
                        BorderColor(GOLD),
                        BorderRadius::all(Val::Px(14. * scale)),
                    ))
                    .with_children(|reel| {
                        let center_top = (reel_h - symbol_size) * 0.5;
                        for symbol in 0..NAMES.len() {
                            reel.spawn((
                                ArcadeMotion::Fruit(i, symbol, reel_step, center_top),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px((reel_w - symbol_size) * 0.5),
                                    top: Val::Px(center_top),
                                    width: Val::Px(symbol_size),
                                    height: Val::Px(symbol_size),
                                    ..default()
                                },
                            ))
                            .with_children(|icon| fruit(icon, symbol));
                        }
                        reel.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.),
                                right: Val::Px(0.),
                                top: Val::Px((reel_h - reel_step) * 0.5),
                                height: Val::Px(reel_step),
                                border: UiRect::vertical(Val::Px(2.)),
                                ..default()
                            },
                            BorderColor(Color::srgb_u8(235, 168, 58)),
                            BackgroundColor(Color::srgba(1., 0.81, 0.38, 0.12)),
                        ));
                    });
                    let control_y = reel_top + reel_h + 10. * scale;
                    if g.spinning && !g.stopped[i] {
                        cab.spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x),
                            top: Val::Px(control_y),
                            width: Val::Px(reel_w),
                            height: Val::Px(42. * scale),
                            ..default()
                        })
                        .with_children(|p| {
                            button(
                                p,
                                art,
                                format!("{}  停止", "丨".repeat(i + 1)),
                                Action::ArcadeStop(i),
                                reel_w,
                                42. * scale,
                                Color::srgb_u8(239, 166, 49),
                                dark,
                            )
                        });
                    } else {
                        let symbol = g.reels[i].round() as usize % NAMES.len();
                        cab.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(x),
                                top: Val::Px(control_y),
                                width: Val::Px(reel_w),
                                height: Val::Px(42. * scale),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb_u8(75, 30, 38)),
                            BorderColor(Color::srgb_u8(196, 105, 68)),
                            BorderRadius::all(Val::Px(9. * scale)),
                        ))
                        .with_children(|p| {
                            label(
                                p,
                                art,
                                if g.stopped[i] {
                                    format!("{}  {}  ✓", "丨".repeat(i + 1), NAMES[symbol])
                                } else {
                                    format!("第 {} 列转动中", i + 1)
                                },
                                14. * scale,
                                Color::WHITE,
                            )
                        });
                    }
                }
                cab.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(18. * scale),
                        right: Val::Px(18. * scale),
                        bottom: Val::Px(12. * scale),
                        height: Val::Px(42. * scale),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..row()
                    },
                    BackgroundColor(Color::srgb_u8(47, 30, 32)),
                    BorderRadius::all(Val::Px(12. * scale)),
                ))
                .with_children(|p| label(p, art, &g.feedback, 16. * scale, GOLD));
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(side_x),
                    top: Val::Px(side_y),
                    width: Val::Px(side_w),
                    height: if portrait {
                        Val::Px((height - side_y - 24.).max(180.))
                    } else {
                        Val::Auto
                    },
                    flex_direction: FlexDirection::Column,
                    justify_content: if portrait {
                        JustifyContent::SpaceBetween
                    } else {
                        JustifyContent::FlexStart
                    },
                    row_gap: Val::Px(12. * scale),
                    padding: UiRect::all(Val::Px(16. * scale)),
                    border: UiRect::all(Val::Px(2. * scale)),
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(54, 35, 37)),
                BorderColor(GOLD),
                BorderRadius::all(Val::Px(20. * scale)),
            ))
            .with_children(|panel| {
                label(panel, art, "本轮目标", 20. * scale, GOLD);
                panel
                    .spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::SpaceAround,
                        column_gap: Val::Px(4.),
                        ..row()
                    })
                    .with_children(|targets| {
                        for i in 0..3 {
                            targets
                                .spawn((
                                    Node {
                                        width: Val::Px((side_w - 70. * scale) / 3.),
                                        height: Val::Px(78. * scale),
                                        border: UiRect::all(Val::Px(if g.won {
                                            3. * scale
                                        } else {
                                            1. * scale
                                        })),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        row_gap: Val::Px(2.),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb_u8(75, 47, 47)),
                                    BorderColor(if g.won {
                                        Color::srgb_u8(145, 221, 174)
                                    } else {
                                        GOLD
                                    }),
                                    BorderRadius::all(Val::Px(12. * scale)),
                                ))
                                .with_children(|card| {
                                    card.spawn(Node {
                                        width: Val::Px(46. * scale),
                                        height: Val::Px(46. * scale),
                                        ..default()
                                    })
                                    .with_children(|icon| fruit(icon, g.target[i]));
                                    label(
                                        card,
                                        art,
                                        format!("第 {} 列", i + 1),
                                        12. * scale,
                                        Color::srgb_u8(231, 208, 179),
                                    );
                                });
                        }
                    });
                label(
                    panel,
                    art,
                    format!("机会  {}/3", g.attempts_left),
                    22. * scale,
                    Color::WHITE,
                );
                panel
                    .spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(8. * scale),
                        ..row()
                    })
                    .with_children(|p| {
                        for i in 0..3 {
                            p.spawn((
                                Node {
                                    width: Val::Px(34. * scale),
                                    height: Val::Px(10. * scale),
                                    ..default()
                                },
                                BackgroundColor(if g.attempts_left > i {
                                    GOLD
                                } else {
                                    Color::srgb_u8(91, 72, 69)
                                }),
                                BorderRadius::all(Val::Px(8. * scale)),
                            ));
                        }
                    });
                if !g.spinning && !g.won && g.attempts_left > 0 {
                    button(
                        panel,
                        art,
                        "开始转动",
                        Action::ArcadeSpin,
                        side_w - 56. * scale,
                        54. * scale,
                        cherry,
                        Color::WHITE,
                    );
                } else if !g.spinning && (g.won || g.attempts_left == 0) {
                    button(
                        panel,
                        art,
                        "再来一轮",
                        Action::ArcadeNewRound,
                        side_w - 56. * scale,
                        54. * scale,
                        Color::srgb_u8(227, 165, 61),
                        dark,
                    );
                } else {
                    label(panel, art, "正在转动 · 逐列停止", 17. * scale, Color::WHITE);
                }
                label(
                    panel,
                    art,
                    format!("已完成目标 {} 次", g.rounds_won),
                    16. * scale,
                    Color::srgb_u8(235, 213, 180),
                );
                label(
                    panel,
                    art,
                    &g.feedback,
                    14. * scale,
                    Color::srgb_u8(240, 221, 193),
                );
            });
        });
}

pub(super) fn animate_arcade(s: Res<Session>, mut nodes: Query<(&ArcadeMotion, &mut Node)>) {
    if s.mode != GameMode::FruitArcade || s.library_open {
        return;
    }
    for (motion, mut node) in &mut nodes {
        let ArcadeMotion::Fruit(reel, symbol, step, center_top) = *motion;
        let mut offset = (symbol as f32 - s.arcade.reels[reel]).rem_euclid(NAMES.len() as f32);
        if offset > 2.5 {
            offset -= NAMES.len() as f32;
        }
        node.top = Val::Px(center_top + offset * step);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reels_stop_independently_and_consume_one_chance_after_all_three_stop() {
        let mut g = ArcadeGame::new();
        g.spin();
        assert!(g.spinning);
        g.stop(0);
        assert!(g.stopped[0]);
        assert!(!g.stopped[1]);
        assert_eq!(g.attempts_left, 3);
        g.stop(1);
        g.stop(2);
        assert!(!g.spinning);
        assert_eq!(g.attempts_left, 2);
    }
    #[test]
    fn exact_target_match_wins_and_starts_a_fresh_round() {
        let mut g = ArcadeGame::new();
        g.target = [0, 1, 2];
        g.spin();
        g.reels = [0., 1., 2.];
        for reel in 0..3 {
            g.stop(reel);
        }
        assert!(g.won);
        assert_eq!(g.rounds_won, 1);
        assert_eq!(g.attempts_left, 2);
        g.new_round();
        assert_eq!(g.attempts_left, 3);
        assert_eq!(g.round, 2);
        assert!(!g.won);
    }
}
