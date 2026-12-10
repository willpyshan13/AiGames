use super::*;

const RED: Color = Color::srgb(0.78, 0.08, 0.10);
const GOLD: Color = Color::srgb(1.00, 0.77, 0.30);
const CREAM: Color = Color::srgb(1.00, 0.94, 0.78);

pub(super) struct MoonFestivalGame {
    pub(super) dice: [u8; 6],
    pub(super) score: u32,
    pub(super) rolls_left: u8,
    pub(super) rolling: bool,
    roll_clock: f32,
    sparkle: f32,
    seed: u32,
    pub(super) collection: [u8; 3],
    pub(super) feedback: String,
}

impl MoonFestivalGame {
    pub(super) fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| (d.as_nanos() as u32) ^ 0xC0FF_EE12)
            .unwrap_or(0xC0FF_EE12);
        Self {
            dice: [1, 4, 2, 5, 2, 3],
            score: 0,
            rolls_left: 5,
            rolling: false,
            roll_clock: 0.,
            sparkle: 0.,
            seed,
            collection: [0; 3],
            feedback: "点「摇一摇」，让六颗骰子落进博饼盘！".into(),
        }
    }

    pub(super) fn reset(&mut self) {
        let next_seed = self.next().wrapping_add(0x9E37_79B9);
        *self = Self::new();
        self.seed = next_seed;
    }

    fn next(&mut self) -> u32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        self.seed
    }

    pub(super) fn shake(&mut self) {
        if self.rolling {
            return;
        }
        if self.rolls_left == 0 {
            self.feedback = "今天的博饼次数用完啦，点「再来一局」开启新的免费局。".into();
            return;
        }
        self.rolling = true;
        self.roll_clock = 0.;
        self.feedback = "月兔摇呀摇，福气要落下来啦…".into();
    }

    fn settle(&mut self) {
        let mut dice = [0; 6];
        for die in &mut dice {
            *die = (self.next() % 6 + 1) as u8;
        }
        self.dice = dice;
        self.rolls_left -= 1;
        let mut counts = [0usize; 7];
        for &die in &dice {
            counts[usize::from(die.clamp(1, 6))] += 1;
        }
        let red_fours = counts[4];
        let straight = (1..=6).all(|face| counts[face] == 1);
        let four_of_non_four = counts
            .iter()
            .enumerate()
            .any(|(face, &count)| face != 4 && count >= 4);
        let six_of_a_kind = counts.iter().any(|&count| count == 6);
        let (title, reward, badge) = if six_of_a_kind {
            ("六杯满福", 88, Some(2))
        } else if red_fours >= 4 {
            ("状元福", 66, Some(2))
        } else if straight {
            ("对堂", 48, Some(2))
        } else if red_fours == 3 {
            ("三红福", 36, Some(1))
        } else if four_of_non_four {
            ("四进", 28, Some(1))
        } else if red_fours == 2 {
            ("二举", 20, Some(0))
        } else if red_fours == 1 {
            ("一秀", 10, Some(0))
        } else {
            ("月光小福", 4, None)
        };
        self.score += reward;
        if let Some(slot) = badge {
            self.collection[slot] = self.collection[slot].saturating_add(1);
        }
        self.sparkle = if reward >= 36 { 0.8 } else { 0.38 };
        self.feedback = if self.rolls_left == 0 {
            format!("{}！+{} 福气 · 本局完成", title, reward)
        } else {
            format!(
                "{}！+{} 福气 · 还可摇 {} 次",
                title, reward, self.rolls_left
            )
        };
    }

    pub(super) fn advance(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0., 0.05);
        self.sparkle = (self.sparkle - dt).max(0.);
        if !self.rolling {
            return self.sparkle > 0.;
        }
        self.roll_clock += dt;
        // Rapid face changes sell the shake before the deterministic result is
        // revealed. It is an offline toy with no purchase or redemption path.
        for index in 0..self.dice.len() {
            let random = self.next();
            self.dice[index] = ((random >> 9) % 6 + 1) as u8;
        }
        if self.roll_clock >= 0.82 {
            self.rolling = false;
            self.settle();
        }
        true
    }
}

pub(super) fn moon_festival_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    compact: bool,
    width: f32,
    height: f32,
) {
    let game = &s.moon;
    let landscape = width > height;
    let die_size = if landscape {
        if compact { 44. } else { 54. }
    } else {
        96.
    };
    let panel = Color::srgba(0.30, 0.025, 0.045, 0.90);
    let cream_panel = Color::srgba(0.99, 0.88, 0.66, 0.97);
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        super::backdrop_cover_bounds(width, height, 1672., 941.);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.22, 0.025, 0.045)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(backdrop_left),
                    top: Val::Px(backdrop_top),
                    width: Val::Px(backdrop_width),
                    height: Val::Px(backdrop_height),
                    ..default()
                },
                ImageNode::new(if landscape {
                    art.moon_festival_backdrop.clone()
                } else {
                    art.moon_festival_backdrop_portrait.clone()
                }),
            ));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.10, 0.008, 0.018, 0.22)),
            ));

            // Compact festival header: title and live counters remain separate.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(if landscape { 22. } else { 10. }),
                    right: Val::Px(if landscape { 22. } else { 10. }),
                    top: Val::Px(if landscape { 12. } else { 8. }),
                    height: Val::Px(if landscape { 58. } else { 56. }),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                },
                ZIndex(10),
            ))
            .with_children(|head| {
                head.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        padding: UiRect::axes(Val::Px(13.), Val::Px(6.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.28, 0.025, 0.045, 0.86)),
                    BorderColor(Color::srgba(1., 0.73, 0.27, 0.88)),
                    BorderRadius::all(Val::Px(12.)),
                ))
                .with_children(|title| {
                    label(
                        title,
                        art,
                        "中秋博饼会",
                        if landscape { 27. } else { 27. },
                        CREAM,
                    );
                    label(
                        title,
                        art,
                        "掷六骰 · 收集月兔福礼",
                        if landscape { 13. } else { 14. },
                        Color::srgb(1., 0.83, 0.54),
                    );
                });
                head.spawn(row()).with_children(|stats| {
                    for value in [
                        format!("福气 {}", game.score),
                        format!("剩余 {} 次", game.rolls_left),
                    ] {
                        stats
                            .spawn((
                                Node {
                                    height: Val::Px(if landscape { 36. } else { 30. }),
                                    padding: UiRect::axes(
                                        Val::Px(if landscape { 14. } else { 7. }),
                                        Val::Px(6.),
                                    ),
                                    align_items: AlignItems::Center,
                                    margin: UiRect::horizontal(Val::Px(4.)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.34, 0.055, 0.065, 0.88)),
                                BorderColor(GOLD),
                                BorderRadius::all(Val::Px(12.)),
                            ))
                            .with_children(|p| {
                                label(p, art, value, if landscape { 15. } else { 11. }, CREAM)
                            });
                    }
                    button(
                        stats,
                        art,
                        "游戏库",
                        Action::Library,
                        if landscape { 78. } else { 66. },
                        if landscape { 36. } else { 30. },
                        panel,
                        CREAM,
                    );
                });
            });

            // Left: fixed rules / prize key from the master concept.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(if landscape { 20. } else { 12. }),
                    right: if landscape { Val::Auto } else { Val::Px(12.) },
                    top: Val::Px(if landscape { 82. } else { 68. }),
                    bottom: if landscape { Val::Px(86.) } else { Val::Auto },
                    width: if landscape { Val::Px(205.) } else { Val::Auto },
                    height: if landscape { Val::Auto } else { Val::Px(34.) },
                    padding: UiRect::all(Val::Px(if landscape { 12. } else { 6. })),
                    flex_direction: if landscape {
                        FlexDirection::Column
                    } else {
                        FlexDirection::Row
                    },
                    row_gap: Val::Px(if landscape { 8. } else { 0. }),
                    ..default()
                },
                BackgroundColor(cream_panel),
                BorderColor(GOLD),
                BorderRadius::all(Val::Px(16.)),
            ))
            .with_children(|rules| {
                if !landscape {
                    label(
                        rules,
                        art,
                        "福礼榜：状元≥4红四 · 三红3 · 双福2 · 一秀1 · 其它组合也有福气",
                        11.,
                        RED,
                    );
                } else {
                    label(rules, art, "福礼榜", 19., RED);
                    label(
                        rules,
                        art,
                        "六颗骰子 · 看红四点数",
                        12.,
                        Color::srgb(0.42, 0.22, 0.17),
                    );
                    for (name, detail) in [
                        ("状元", "4个以上红四"),
                        ("三红", "三个红四"),
                        ("双福", "两个红四"),
                        ("一秀", "一个红四"),
                        ("六杯满福", "六颗骰子相同"),
                        ("月光小福", "其它组合也有福气"),
                    ] {
                        rules
                            .spawn(Node {
                                min_height: Val::Px(31.),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                border: UiRect::bottom(Val::Px(1.)),
                                ..row()
                            })
                            .with_children(|line| {
                                label(line, art, name, 14., RED);
                                label(line, art, detail, 14., Color::srgb(0.39, 0.28, 0.22));
                            });
                    }
                    label(
                        rules,
                        art,
                        "每局 5 次免费摇骰",
                        12.,
                        Color::srgb(0.46, 0.28, 0.19),
                    );
                }
            });

            // Center: live dice sit directly on the illustrated lacquer bowl.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(if landscape { 238. } else { 12. }),
                    right: Val::Px(if landscape { 218. } else { 12. }),
                    top: Val::Px(if landscape { 82. } else { 112. }),
                    bottom: Val::Px(if landscape { 112. } else { 220. }),
                    ..default()
                },
                BackgroundColor(if landscape {
                    Color::NONE
                } else {
                    Color::srgba(0.26, 0.018, 0.04, 0.10)
                }),
            ))
            .with_children(|tray| {
                let dice_positions = if landscape {
                    [
                        (28., 23.),
                        (48., 20.),
                        (66., 24.),
                        (32., 42.),
                        (51., 46.),
                        (65., 42.),
                    ]
                } else {
                    [
                        (22., 22.),
                        (51., 18.),
                        (71., 34.),
                        (26., 56.),
                        (52., 58.),
                        (68., 69.),
                    ]
                };
                for (index, (left, top)) in dice_positions.into_iter().enumerate() {
                    let wobble_x = if game.rolling {
                        (game.roll_clock * 22. + index as f32).sin() * 5.
                    } else {
                        0.
                    };
                    let wobble_y = if game.rolling {
                        (game.roll_clock * 18. + index as f32 * 2.).cos() * 4.
                    } else {
                        0.
                    };
                    let mut die_art = ImageNode::new(art.storybook.moon_dice.clone());
                    die_art.image_mode = NodeImageMode::Stretch;
                    die_art.rect = Some(Rect::new(270., 668., 401., 800.));
                    tray.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(left),
                            top: Val::Percent(top),
                            width: Val::Px(die_size),
                            height: Val::Px(die_size),
                            margin: UiRect {
                                left: Val::Px(wobble_x),
                                top: Val::Px(wobble_y),
                                ..default()
                            },
                            border: UiRect::all(Val::Px(if landscape { 2. } else { 3. })),
                            ..default()
                        },
                        die_art,
                        BackgroundColor(Color::NONE),
                        BorderColor(Color::srgb(1., 0.84, 0.45)),
                        BorderRadius::all(Val::Px(if landscape { 10. } else { 16. })),
                        BoxShadow::new(
                            Color::srgba(0.12, 0.01, 0.015, 0.45),
                            Val::Px(0.),
                            Val::Px(7.),
                            Val::Px(0.),
                            Val::Px(8.),
                        ),
                    ))
                    .with_children(|die| die_sprite(die, game.dice[index], die_size));
                }
            });

            // Right: current outcome and the three collectible tallies.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: if landscape { Val::Auto } else { Val::Px(12.) },
                    right: Val::Px(if landscape { 20. } else { 12. }),
                    top: if landscape { Val::Px(82.) } else { Val::Auto },
                    bottom: if landscape { Val::Auto } else { Val::Px(146.) },
                    width: if landscape { Val::Px(188.) } else { Val::Auto },
                    height: if landscape {
                        Val::Percent(36.)
                    } else {
                        Val::Px(104.)
                    },
                    padding: UiRect::all(Val::Px(if landscape { 13. } else { 6. })),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.),
                    ..default()
                },
                BackgroundColor(cream_panel),
                BorderColor(GOLD),
                BorderRadius::all(Val::Px(16.)),
            ))
            .with_children(|result| {
                if landscape {
                    label(result, art, "本轮结果", 18., RED);
                    label(
                        result,
                        art,
                        &game.feedback,
                        13.,
                        Color::srgb(0.39, 0.23, 0.18),
                    );
                } else {
                    label(
                        result,
                        art,
                        format!("本轮结果：{}", game.feedback),
                        16.,
                        Color::srgb(0.39, 0.23, 0.18),
                    );
                }
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: if landscape { Val::Auto } else { Val::Px(12.) },
                    right: Val::Px(if landscape { 20. } else { 12. }),
                    top: if landscape {
                        Val::Percent(54.)
                    } else {
                        Val::Auto
                    },
                    bottom: if landscape {
                        Val::Px(86.)
                    } else {
                        Val::Px(90.)
                    },
                    width: if landscape { Val::Px(188.) } else { Val::Auto },
                    height: if landscape { Val::Auto } else { Val::Px(52.) },
                    padding: UiRect::all(Val::Px(if landscape { 13. } else { 5. })),
                    flex_direction: if landscape {
                        FlexDirection::Column
                    } else {
                        FlexDirection::Row
                    },
                    row_gap: Val::Px(if landscape { 5. } else { 8. }),
                    ..default()
                },
                BackgroundColor(cream_panel),
                BorderColor(GOLD),
                BorderRadius::all(Val::Px(16.)),
            ))
            .with_children(|collection| {
                if !landscape {
                    label(
                        collection,
                        art,
                        format!(
                            "我的福礼：一秀×{} · 三红×{} · 状元×{}",
                            game.collection[0], game.collection[1], game.collection[2]
                        ),
                        15.,
                        RED,
                    );
                } else {
                    label(collection, art, "我的福礼", 18., RED);
                    for (index, name) in ["一秀", "三红", "状元"].into_iter().enumerate() {
                        collection
                            .spawn(Node {
                                min_height: Val::Px(31.),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::SpaceBetween,
                                ..row()
                            })
                            .with_children(|line| {
                                label(line, art, name, 14., RED);
                                label(
                                    line,
                                    art,
                                    format!("× {}", game.collection[index]),
                                    15.,
                                    Color::srgb(0.35, 0.25, 0.18),
                                );
                            });
                    }
                }
            });

            // Bottom action strip follows the concept's single prominent shake action.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(if landscape { 238. } else { 12. }),
                    right: Val::Px(if landscape { 218. } else { 12. }),
                    bottom: Val::Px(if landscape { 4. } else { 8. }),
                    height: Val::Px(if landscape { 52. } else { 68. }),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..row()
                },
                ZIndex(10),
            ))
            .with_children(|actions| {
                button(
                    actions,
                    art,
                    if game.rolling {
                        "骰子滚动中…"
                    } else if game.rolls_left > 0 {
                        "摇 一 摇"
                    } else {
                        "本局摇完 · 再来一局"
                    },
                    if game.rolls_left > 0 {
                        Action::MoonShake
                    } else {
                        Action::MoonReset
                    },
                    if landscape {
                        if compact { 210. } else { 248. }
                    } else {
                        350.
                    },
                    if landscape && compact { 48. } else { 52. },
                    Color::srgb(0.78, 0.075, 0.075),
                    CREAM,
                );
                button(
                    actions,
                    art,
                    "再来一局",
                    Action::MoonReset,
                    92.,
                    38.,
                    Color::srgba(0.37, 0.055, 0.07, 0.94),
                    CREAM,
                );
            });
        });
}

fn die_sprite(parent: &mut ChildSpawnerCommands, value: u8, size: f32) {
    let pips = match value {
        1 => &[(50., 50.)][..],
        2 => &[(27., 27.), (73., 73.)][..],
        3 => &[(27., 27.), (50., 50.), (73., 73.)][..],
        4 => &[(27., 27.), (73., 27.), (27., 73.), (73., 73.)][..],
        5 => &[(27., 27.), (73., 27.), (50., 50.), (27., 73.), (73., 73.)][..],
        _ => &[
            (27., 23.),
            (73., 23.),
            (27., 50.),
            (73., 50.),
            (27., 77.),
            (73., 77.),
        ][..],
    };
    for &(left, top) in pips {
        parent.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(left - 8.),
                top: Val::Percent(top - 8.),
                width: Val::Px(size * 0.16),
                height: Val::Px(size * 0.16),
                ..default()
            },
            BackgroundColor(if value == 4 {
                RED
            } else {
                Color::srgb(0.12, 0.13, 0.17)
            }),
            BorderRadius::all(Val::Px(size)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shake_spends_one_free_turn_and_awards_a_virtual_collectible() {
        let mut game = MoonFestivalGame::new();
        game.shake();
        for _ in 0..20 {
            game.advance(0.05);
        }
        assert!(!game.rolling);
        assert_eq!(game.rolls_left, 4);
        assert!(game.score >= 4);
        let expected_badges = if game.score >= 10 { 1 } else { 0 };
        assert_eq!(game.collection.iter().sum::<u8>(), expected_badges);
    }

    #[test]
    fn finished_day_does_not_start_another_roll() {
        let mut game = MoonFestivalGame::new();
        game.rolls_left = 0;
        game.shake();
        assert!(!game.rolling);
        assert_eq!(game.score, 0);
    }
}
