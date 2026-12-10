use super::*;

#[derive(Clone)]
struct Fish {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    kind: u8,
    phase: f32,
}

#[derive(Clone)]
struct NetBurst {
    x: f32,
    y: f32,
    life: f32,
    score: u32,
}

pub(super) struct FishingGame {
    fish: Vec<Fish>,
    nets: Vec<NetBurst>,
    pub(super) score: u32,
    pub(super) coins: u32,
    pub(super) catches: u32,
    pub(super) target_kind: u8,
    pub(super) target_caught: u8,
    pub(super) collection: [u32; 4],
    aim_x: f32,
    spawn_clock: f32,
    redraw: f32,
    seed: u32,
    feedback: String,
}

impl FishingGame {
    pub(super) fn new() -> Self {
        let mut game = Self {
            fish: vec![],
            nets: vec![],
            score: 0,
            // Four casts at two coins per net, matching the approved opening state.
            coins: 8,
            catches: 0,
            target_kind: 3,
            target_caught: 0,
            collection: [0; 4],
            aim_x: 0.5,
            spawn_clock: 0.15,
            redraw: 0.,
            seed: 7,
            feedback: "点水面撒网，网住游过的鱼！".into(),
        };
        for _ in 0..6 {
            game.spawn_fish();
        }
        for (index, fish) in game.fish.iter_mut().enumerate() {
            fish.x = 0.18 + (index % 3) as f32 * 0.29;
            fish.y = 0.28 + (index / 3) as f32 * 0.31;
        }
        game
    }

    pub(super) fn reset(&mut self) {
        *self = Self::new();
    }

    fn next(&mut self) -> u32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        self.seed
    }

    fn spawn_fish(&mut self) {
        let seed = self.next();
        let kind = match seed % 16 {
            0 => 3, // Gold fish: rare and immediately recognizable.
            1..=3 => 2,
            4..=7 => 1,
            _ => 0,
        };
        let from_left = seed & 1 == 0;
        let school = (self.catches / 6).min(8) as f32;
        let speed = (0.075 + ((seed >> 8) % 7) as f32 * 0.010) * (1. + school * 0.055);
        self.fish.push(Fish {
            x: if from_left { -0.08 } else { 1.08 },
            y: 0.23 + ((seed >> 16) % 58) as f32 / 100.,
            vx: if from_left { speed } else { -speed },
            vy: (((seed >> 24) % 9) as f32 - 4.) * 0.004,
            kind,
            phase: (seed % 628) as f32 / 100.,
        });
    }

    fn reward(kind: u8) -> u32 {
        [8, 14, 24, 50][kind as usize]
    }

    pub(super) fn move_aim(&mut self, direction: i8) {
        self.aim_x = (self.aim_x + direction as f32 * 0.08).clamp(0.06, 0.94);
    }

    pub(super) fn cast_at_aim(&mut self) {
        self.fire_at(Vec2::new(self.aim_x, 0.52));
    }

    fn species(kind: u8) -> &'static str {
        ["银鳞鱼", "小丑鱼", "蓝尾鱼", "金线鲤"][kind as usize]
    }

    pub(super) fn fire_at(&mut self, target: Vec2) {
        if self.coins < 2 {
            self.coins = 4;
            self.feedback = "触发应急补给！获赠 4 枚渔网金币，继续撒网吧。".into();
            return;
        }
        // Keep the play area clear of the HUD and the instruction strip.
        if !(0.16..=0.91).contains(&target.y) {
            return;
        }
        self.coins -= 2;
        let mut caught = 0;
        let mut reward = 0;
        let mut caught_by_kind = [0u8; 4];
        self.fish.retain(|fish| {
            let radius = match fish.kind {
                3 => 0.066,
                2 => 0.078,
                _ => 0.090,
            };
            let dx = (fish.x - target.x) * 1.15;
            let dy = fish.y - target.y;
            if dx.hypot(dy) < radius + 0.072 {
                caught += 1;
                reward += Self::reward(fish.kind);
                caught_by_kind[fish.kind as usize] =
                    caught_by_kind[fish.kind as usize].saturating_add(1);
                false
            } else {
                true
            }
        });
        self.nets.push(NetBurst {
            x: target.x,
            y: target.y,
            life: 0.54,
            score: reward,
        });
        if caught > 0 {
            self.score += reward;
            self.coins += (reward / 4).max(1);
            self.catches += caught;
            for (kind, count) in caught_by_kind.iter().copied().enumerate() {
                self.collection[kind] = self.collection[kind].saturating_add(u32::from(count));
            }
            let target_count = caught_by_kind[self.target_kind as usize];
            let target_complete = target_count > 0 && self.target_caught + target_count >= 3;
            if target_count > 0 {
                self.target_caught = self.target_caught.saturating_add(target_count).min(3);
            }
            self.feedback = if target_complete {
                self.target_kind = (self.target_kind + 1) % 4;
                self.target_caught = 0;
                format!(
                    "目标鱼已收集！下一目标：{}",
                    Self::species(self.target_kind)
                )
            } else if caught >= 2 {
                format!("一网 {} 条鱼！+{} 分", caught, reward)
            } else if reward >= 50 {
                format!("金鱼入网！+{} 分", reward)
            } else {
                format!("捕到鱼啦！+{} 分", reward)
            };
        } else {
            self.feedback = "渔网落空，跟着鱼群再试一次！".into();
        }
    }

    pub(super) fn advance(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0., 0.05);
        for net in &mut self.nets {
            net.life -= dt;
        }
        self.nets.retain(|net| net.life > 0.);
        for fish in &mut self.fish {
            fish.x += fish.vx * dt;
            fish.y += fish.vy * dt + (fish.phase + fish.x * 7.).sin() * dt * 0.012;
        }
        self.fish
            .retain(|fish| (-0.18..=1.18).contains(&fish.x) && (0.16..=0.91).contains(&fish.y));
        self.spawn_clock -= dt;
        if self.spawn_clock <= 0. && self.fish.len() < 9 {
            self.spawn_fish();
            self.spawn_clock = 0.48;
        }
        self.redraw += dt;
        if self.redraw >= 1. / 30. {
            self.redraw = 0.;
            true
        } else {
            !self.nets.is_empty()
        }
    }
}

pub(super) fn fishing_ui(commands: &mut Commands, s: &Session, art: &Art, compact: bool) {
    let game = &s.fishing;
    let fish_size = if compact { 76. } else { 138. };
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.025, 0.29, 0.53)),
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(art.fishing_aquarium.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
            ));
            // The aquarium artwork already carries volumetric sunbeams; keep
            // only thin currents here so overlays never obscure the fish.
            for (x, y, width) in [
                (4., 29., 22.),
                (46., 43., 18.),
                (72., 67., 16.),
                (16., 78., 25.),
            ] {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(x),
                        top: Val::Percent(y),
                        width: Val::Percent(width),
                        height: Val::Px(2.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.45, 0.87, 0.92, 0.24)),
                ));
            }
            for (x, y, size) in [
                (10., 53., 9.),
                (28., 34., 6.),
                (68., 25., 8.),
                (87., 57., 5.),
            ] {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(x),
                        top: Val::Percent(y),
                        width: Val::Px(size),
                        height: Val::Px(size),
                        border: UiRect::all(Val::Px(1.)),
                        ..default()
                    },
                    BorderColor(Color::srgba(0.72, 0.96, 1., 0.46)),
                    BorderRadius::all(Val::Px(size)),
                ));
            }
            for fish in &game.fish {
                let fw = fish_size * (1. + fish.kind as f32 * 0.08);
                let fh = fish_size * 0.62;
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(fish.x * 100.),
                        top: Val::Percent(fish.y * 100.),
                        width: Val::Px(fw),
                        height: Val::Px(fh),
                        margin: UiRect {
                            left: Val::Px(-fw * 0.5),
                            top: Val::Px(-fh * 0.5),
                            ..default()
                        },
                        ..default()
                    },
                    ZIndex(1),
                ))
                .with_children(|node| fish_sprite(node, art, fish));
            }
            let gallery_width = if compact { 112. } else { 148. };
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(if compact { 10. } else { 24. }),
                    top: Val::Px(if compact { 86. } else { 102. }),
                    width: Val::Px(gallery_width),
                    padding: UiRect::all(Val::Px(if compact { 5. } else { 9. })),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(if compact { 3. } else { 5. }),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.02, 0.14, 0.27, 0.82)),
                BorderColor(Color::srgb(0.34, 0.77, 0.82)),
                BorderRadius::all(Val::Px(14.)),
                ZIndex(5),
            ))
            .with_children(|card| {
                label(
                    card,
                    art,
                    "目 标 鱼",
                    if compact { 12. } else { 14. },
                    Color::srgb(0.71, 0.94, 0.91),
                );
                let preview = Fish {
                    x: 0.,
                    y: 0.,
                    vx: -1.,
                    vy: 0.,
                    kind: game.target_kind,
                    phase: 0.,
                };
                card.spawn((
                    Node {
                        width: Val::Px(if compact { 62. } else { 88. }),
                        height: Val::Px(if compact { 36. } else { 50. }),
                        align_self: AlignSelf::Center,
                        ..default()
                    },
                    ZIndex(6),
                ))
                .with_children(|fish| fish_sprite(fish, art, &preview));
                label(
                    card,
                    art,
                    FishingGame::species(game.target_kind),
                    if compact { 11. } else { 13. },
                    Color::srgb(1., 0.86, 0.42),
                );
                card.spawn(Node {
                    width: Val::Percent(100.),
                    column_gap: Val::Px(4.),
                    justify_content: JustifyContent::Center,
                    ..row()
                })
                .with_children(|progress| {
                    for step in 0..3 {
                        progress.spawn((
                            Node {
                                width: Val::Px(if compact { 19. } else { 25. }),
                                height: Val::Px(5.),
                                ..default()
                            },
                            BackgroundColor(if step < game.target_caught {
                                Color::srgb(1., 0.79, 0.27)
                            } else {
                                Color::srgba(0.65, 0.87, 0.90, 0.28)
                            }),
                            BorderRadius::all(Val::Px(4.)),
                        ));
                    }
                });
                label(
                    card,
                    art,
                    format!("收集 {}/3", game.target_caught),
                    if compact { 11. } else { 13. },
                    Color::WHITE,
                );
                card.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                })
                .with_children(|row| {
                    for kind in 0..4u8 {
                        let fish = Fish {
                            x: 0.,
                            y: 0.,
                            vx: -1.,
                            vy: 0.,
                            kind,
                            phase: 0.,
                        };
                        row.spawn((
                            Node {
                                width: Val::Px(if compact { 20. } else { 26. }),
                                height: Val::Px(if compact { 18. } else { 24. }),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            ZIndex(6),
                        ))
                        .with_children(|slot| {
                            fish_sprite(slot, art, &fish);
                            label(
                                slot,
                                art,
                                game.collection[kind as usize].to_string(),
                                if compact { 8. } else { 10. },
                                Color::WHITE,
                            );
                        });
                    }
                });
            });
            for net in &game.nets {
                let fade = (net.life / 0.54).clamp(0., 1.);
                let expansion = 1. - fade;
                let net_size = fish_size * (0.64 + expansion * 1.70);
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(net.x * 100.),
                        top: Val::Percent(net.y * 100.),
                        width: Val::Px(net_size),
                        height: Val::Px(net_size),
                        margin: UiRect::all(Val::Px(-net_size * 0.5)),
                        border: UiRect::all(Val::Px(3.)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor(Color::srgba(0.75, 0.98, 1., fade)),
                    BackgroundColor(Color::srgba(0.80, 0.96, 1., fade * 0.12)),
                    BorderRadius::all(Val::Px(net_size)),
                    ZIndex(3),
                ))
                .with_children(|burst| {
                    if net.score > 0 {
                        label(
                            burst,
                            art,
                            format!("+{}", net.score),
                            fish_size * 0.34,
                            Color::srgba(1., 0.93, 0.48, fade),
                        );
                    }
                });
            }
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(game.aim_x * 100.),
                    top: Val::Percent(52.),
                    width: Val::Px(if compact { 48. } else { 70. }),
                    height: Val::Px(if compact { 48. } else { 70. }),
                    margin: UiRect::all(Val::Px(if compact { -24. } else { -35. })),
                    ..default()
                },
                ZIndex(2),
            ))
            .with_children(|reticle| {
                let size: f32 = if compact { 48. } else { 70. };
                let arm: f32 = if compact { 15. } else { 22. };
                let line: f32 = if compact { 3. } else { 4. };
                let light = Color::srgb(0.83, 1., 1.);
                for (x, y, width, height) in [
                    (0., 0., arm, line),
                    (0., 0., line, arm),
                    (size - arm, 0., arm, line),
                    (size - line, 0., line, arm),
                    (0., size - line, arm, line),
                    (0., size - arm, line, arm),
                    (size - arm, size - line, arm, line),
                    (size - line, size - arm, line, arm),
                ] {
                    reticle.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x),
                            top: Val::Px(y),
                            width: Val::Px(width),
                            height: Val::Px(height),
                            ..default()
                        },
                        BackgroundColor(light),
                        BorderRadius::all(Val::Px(2.)),
                    ));
                }
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(if compact { 16. } else { 36. }),
                    right: Val::Px(if compact { 16. } else { 36. }),
                    top: Val::Px(if compact { 12. } else { 18. }),
                    padding: UiRect::axes(
                        Val::Px(if compact { 10. } else { 18. }),
                        Val::Px(if compact { 7. } else { 10. }),
                    ),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                },
                BackgroundColor(Color::srgba(0.025, 0.16, 0.31, 0.72)),
                BorderRadius::all(Val::Px(18.)),
                ZIndex(10),
            ))
            .with_children(|top| {
                top.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|p| {
                    label(
                        p,
                        art,
                        "捕鱼达人",
                        if compact { 22. } else { 28. },
                        Color::srgb(0.92, 0.98, 0.92),
                    );
                    label(
                        p,
                        art,
                        format!("得分 {} · 捕获 {} 条", game.score, game.catches),
                        if compact { 13. } else { 16. },
                        Color::srgb(0.58, 0.91, 0.88),
                    );
                });
                top.spawn(row()).with_children(|p| {
                    label(
                        p,
                        art,
                        format!("渔网 {}", game.coins / 2),
                        if compact { 14. } else { 17. },
                        Color::srgb(1., 0.88, 0.42),
                    );
                    button(
                        p,
                        art,
                        "?",
                        Action::Help,
                        38.,
                        36.,
                        Color::srgb(0.10, 0.37, 0.46),
                        Color::WHITE,
                    );
                    button(
                        p,
                        art,
                        "游戏库",
                        Action::Library,
                        if compact { 70. } else { 86. },
                        36.,
                        Color::srgb(0.10, 0.37, 0.46),
                        Color::WHITE,
                    );
                });
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.),
                    top: Val::Px(if compact { 66. } else { 80. }),
                    max_width: Val::Percent(74.),
                    justify_self: JustifySelf::Center,
                    ..default()
                },
                ZIndex(10),
            ))
            .with_children(|p| {
                label(
                    p,
                    art,
                    &game.feedback,
                    if compact { 14. } else { 17. },
                    Color::srgb(1., 0.90, 0.52),
                )
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(18.),
                    right: Val::Px(18.),
                    bottom: Val::Px(14.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                },
                ZIndex(10),
            ))
            .with_children(|bottom| {
                label(
                    bottom,
                    art,
                    "移动瞄准 · 对准目标鱼再撒网",
                    if compact { 13. } else { 16. },
                    Color::srgb(0.72, 0.94, 0.94),
                );
                button(
                    bottom,
                    art,
                    "◀",
                    Action::FishingAim(-1),
                    42.,
                    34.,
                    Color::srgb(0.08, 0.32, 0.47),
                    Color::WHITE,
                );
                button(
                    bottom,
                    art,
                    "▶",
                    Action::FishingAim(1),
                    42.,
                    34.,
                    Color::srgb(0.08, 0.32, 0.47),
                    Color::WHITE,
                );
                cast_button(bottom, art, compact);
                button(
                    bottom,
                    art,
                    "重来",
                    Action::FishingReset,
                    62.,
                    34.,
                    Color::srgb(0.12, 0.37, 0.46),
                    Color::WHITE,
                );
            });
        });
}

fn cast_button(parent: &mut ChildSpawnerCommands, art: &Art, compact: bool) {
    let width = if compact { 142. } else { 170. };
    let height = if compact { 44. } else { 50. };
    let background = Color::srgb(0.93, 0.57, 0.13);
    parent
        .spawn((
            Button,
            ButtonTone(background),
            Action::FishingCast,
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                min_height: Val::Px(height),
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(7.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(2.)),
                flex_shrink: 0.,
                padding: UiRect::horizontal(Val::Px(7.)),
                ..default()
            },
            BackgroundColor(background),
            BorderColor(Color::srgb(1., 0.83, 0.42)),
            BorderRadius::all(Val::Px(17.)),
        ))
        .with_children(|button| {
            button
                .spawn(Node {
                    position_type: PositionType::Relative,
                    width: Val::Px(if compact { 37. } else { 44. }),
                    height: Val::Px(if compact { 35. } else { 42. }),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|icon| {
                    let hoop = if compact { 25. } else { 30. };
                    icon.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(2.),
                            top: Val::Px(1.),
                            width: Val::Px(hoop),
                            height: Val::Px(hoop),
                            border: UiRect::all(Val::Px(2.)),
                            ..default()
                        },
                        BorderColor(Color::WHITE),
                        BackgroundColor(Color::srgba(0.96, 0.99, 1., 0.10)),
                        BorderRadius::all(Val::Percent(50.)),
                    ));
                    let mesh = Color::srgba(1., 0.98, 0.88, 0.78);
                    for split in [0.34, 0.67] {
                        icon.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(4.),
                                top: Val::Px(4. + hoop * split),
                                width: Val::Px(hoop - 4.),
                                height: Val::Px(1.2),
                                ..default()
                            },
                            BackgroundColor(mesh),
                        ));
                        icon.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(4. + hoop * split),
                                top: Val::Px(4.),
                                width: Val::Px(1.2),
                                height: Val::Px(hoop - 4.),
                                ..default()
                            },
                            BackgroundColor(mesh),
                        ));
                    }
                    icon.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(if compact { 25. } else { 30. }),
                            top: Val::Px(if compact { 24. } else { 29. }),
                            width: Val::Px(5.),
                            height: Val::Px(if compact { 12. } else { 15. }),
                            ..default()
                        },
                        BackgroundColor(Color::WHITE),
                        BorderRadius::all(Val::Px(3.)),
                        Transform::from_rotation(Quat::from_rotation_z(0.62)),
                    ));
                });
            label(
                button,
                art,
                "撒网捕捉",
                if compact { 15. } else { 18. },
                Color::WHITE,
            );
        });
}

fn fish_sprite(parent: &mut ChildSpawnerCommands, art: &Art, fish: &Fish) {
    let cell = 443.5;
    let inset = 7.;
    let column = fish.kind.min(3) as f32;
    let mut image = ImageNode::new(art.fishing_fish.clone());
    image.rect = Some(Rect::from_corners(
        Vec2::new(column * cell + inset, inset),
        Vec2::new((column + 1.) * cell - inset, cell - inset),
    ));
    image.flip_x = fish.vx < 0.;
    parent.spawn((
        image,
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            ..default()
        },
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn net_collects_fish_and_refunds_some_coins() {
        let mut game = FishingGame::new();
        game.fish = vec![Fish {
            x: 0.50,
            y: 0.50,
            vx: 0.,
            vy: 0.,
            kind: 3,
            phase: 0.,
        }];
        game.fire_at(Vec2::new(0.50, 0.50));
        assert!(game.fish.is_empty());
        assert_eq!(game.score, 50);
        assert!(game.coins > 8);
        assert_eq!(game.catches, 1);
        assert_eq!(game.nets.len(), 1);
    }

    #[test]
    fn net_ignores_hud_taps_without_spending() {
        let mut game = FishingGame::new();
        game.fire_at(Vec2::new(0.5, 0.08));
        assert_eq!(game.coins, 8);
        assert!(game.nets.is_empty());
    }

    #[test]
    fn aim_controls_clamp_and_cast_at_the_selected_position() {
        let mut game = FishingGame::new();
        for _ in 0..20 {
            game.move_aim(1);
        }
        assert!((game.aim_x - 0.94).abs() < f32::EPSILON);
        game.move_aim(-1);
        assert!((game.aim_x - 0.86).abs() < 0.001);
        game.fish = vec![Fish {
            x: game.aim_x,
            y: 0.52,
            vx: 0.,
            vy: 0.,
            kind: 3,
            phase: 0.,
        }];
        game.cast_at_aim();
        assert!(game.fish.is_empty());
        assert_eq!(game.score, 50);
        assert_eq!(game.nets.len(), 1);
    }
}
