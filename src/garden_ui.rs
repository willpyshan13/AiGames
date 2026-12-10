use super::*;

const SCENE_W: f32 = 1600.;
const SCENE_H: f32 = 900.;
const LAWN_X: f32 = 184.;
const LAWN_Y: f32 = 145.;
const LAWN_W: f32 = 1280.;
const LAWN_H: f32 = 610.;
const CELL_W: f32 = LAWN_W / 9.;
const CELL_H: f32 = LAWN_H / 5.;
// Generated poses are not exact grid cells. Explicit alpha bounds prevent a
// neighbouring pose from leaking into a walking frame, and align every foot.
const PLANT_FRAMES: [[(f32, f32, f32, f32); 5]; 4] = [
    [
        (47., 37., 270., 294.),
        (321., 62., 559., 290.),
        (593., 29., 828., 293.),
        (871., 44., 1120., 294.),
        (1176., 35., 1364., 295.),
    ],
    [
        (40., 340., 280., 557.),
        (322., 365., 566., 555.),
        (596., 333., 837., 555.),
        (886., 334., 1142., 555.),
        (1180., 330., 1354., 552.),
    ],
    [
        (30., 573., 279., 834.),
        (310., 615., 583., 825.),
        (601., 580., 834., 833.),
        (869., 580., 1137., 834.),
        (1160., 583., 1374., 828.),
    ],
    [
        (39., 849., 274., 1093.),
        (333., 876., 567., 1092.),
        (608., 848., 839., 1091.),
        (877., 859., 1130., 1093.),
        (1165., 849., 1364., 1093.),
    ],
];
const ENEMY_FRAMES: [[(f32, f32, f32, f32); 4]; 4] = [
    [
        (24., 84., 249., 314.),
        (354., 115., 571., 314.),
        (628., 41., 847., 312.),
        (919., 14., 1248., 317.),
    ],
    [
        (34., 367., 260., 606.),
        (356., 390., 574., 597.),
        (624., 333., 847., 605.),
        (915., 322., 1248., 609.),
    ],
    [
        (33., 663., 253., 908.),
        (360., 684., 586., 892.),
        (624., 634., 852., 902.),
        (925., 621., 1246., 908.),
    ],
    [
        (36., 957., 261., 1202.),
        (352., 985., 581., 1204.),
        (635., 929., 858., 1206.),
        (926., 922., 1253., 1215.),
    ],
];

#[derive(Component)]
pub(super) struct GardenBoard;

const PORTRAIT_FIELD_TOP: f32 = 158.;

fn lawn_point(pos: Vec2) -> Vec2 {
    Vec2::new(LAWN_X + pos.x * CELL_W, LAWN_Y + pos.y * CELL_H)
}

fn portrait_lawn_point(pos: Vec2, cell_h: f32) -> Vec2 {
    // The portrait battlefield transposes the landscape 9×5 grid into five
    // lanes across and nine depth steps down. Sun positions are stored in the
    // original (column, lane) world coordinates, so rotate them with the same
    // mapping used by enemies and plants.
    Vec2::new(
        40. + pos.y * 164.,
        PORTRAIT_FIELD_TOP + (8.5 - pos.x.clamp(0., 8.)) * cell_h,
    )
}

fn portrait_garden_field_depth(height: f32, scale: f32) -> f32 {
    let card_height = (92. * scale).max(54.);
    let cards = 2. * card_height + 2. * scale;
    let actions = (76. * scale).max(44.);
    // Use all remaining portrait height for the nine planting depths. A
    // fixed 1060-unit cap left tall phones with unused space and made the
    // garden smaller than its approved 72% screen-height target.
    // Keep the board inside the space left by the header and bottom controls.
    // A 720-unit floor forced the action row off-screen on very short windows.
    ((height - PORTRAIT_FIELD_TOP * scale - cards - actions - 6. * scale - 12.) / scale).max(36.)
}

fn sun_point(pos: Vec2, age: f32) -> Vec2 {
    lawn_point(pos) + Vec2::new(0., (age * 3.).sin() * 4.)
}

fn garden_stage_name(stage: u8) -> &'static str {
    match stage {
        1 => "双路教学",
        2 => "五路迷雾",
        3 => "巨人",
        4 => "疾风",
        5 => "铁桶",
        6 => "猛攻",
        7 => "夜袭",
        _ => "终章",
    }
}

pub(super) fn garden_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    boards: Query<(&ComputedNode, &GlobalTransform), With<GardenBoard>>,
    mut s: ResMut<Session>,
) {
    if s.mode != GameMode::GardenDefense || s.library_open || s.help_open {
        return;
    }
    let Ok(window) = windows.single() else { return };
    let Ok((node, transform)) = boards.single() else {
        return;
    };
    let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
    let touch = touches.iter_just_pressed().next();
    let pressed = touch.is_some() || mouse.just_pressed(MouseButton::Left);
    let screen = touch
        .map(|v| v.position())
        .or_else(|| window.cursor_position());
    let portrait = window.height() > window.width();
    let portrait_scale = (window.width() / 900.).min(window.height() / 1600.);
    let portrait_cell_h = portrait_garden_field_depth(window.height(), portrait_scale) / 9.;
    let portrait_logical_height = window.height() / portrait_scale;
    let local = screen.map(|p| {
        let p = (p * window.scale_factor() - rect.min) / rect.size();
        if portrait {
            Vec2::new(p.x * 900., p.y * portrait_logical_height)
        } else {
            Vec2::new(p.x * SCENE_W, p.y * SCENE_H)
        }
    });
    let hover = local.and_then(|p| {
        if portrait {
            let x = 40.;
            let y = PORTRAIT_FIELD_TOP;
            let cw = 164.;
            let ch = portrait_cell_h;
            if p.x >= x && p.x < x + cw * 5. && p.y >= y && p.y < y + ch * 9. {
                let lane = ((p.x - x) / cw) as usize;
                let depth_from_spawn = ((p.y - y) / ch) as usize;
                return Some((lane, 8 - depth_from_spawn));
            }
            return None;
        }
        if p.x >= LAWN_X && p.x < LAWN_X + LAWN_W && p.y >= LAWN_Y && p.y < LAWN_Y + LAWN_H {
            Some((
                ((p.y - LAWN_Y) / CELL_H) as usize,
                ((p.x - LAWN_X) / CELL_W) as usize,
            ))
        } else {
            None
        }
    });
    if s.garden.hover != hover {
        s.garden.hover = hover;
        s.ui_dirty = true;
    }
    if !pressed || s.garden.paused || s.garden.over || s.garden.won {
        return;
    }
    let Some(point) = local else { return };
    // Collectables sit above the planting grid and must consume the click first.
    if let Some(id) = s
        .garden
        .suns
        .iter()
        .rev()
        .find(|sun| {
            let spot = if portrait {
                portrait_lawn_point(sun.pos, portrait_cell_h)
            } else {
                sun_point(sun.pos, sun.age)
            };
            spot.distance(point) < if portrait { 55. } else { 49. }
        })
        .map(|sun| sun.id)
    {
        s.garden.collect(id);
        s.ui_dirty = true;
        return;
    }
    if let Some((row, col)) = hover {
        s.garden.plant(row, col);
        s.ui_dirty = true;
    }
}

fn area(x: f32, y: f32, w: f32, h: f32, scale: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x * scale),
        top: Val::Px(y * scale),
        width: Val::Px(w * scale),
        height: Val::Px(h * scale),
        ..default()
    }
}

fn patch(
    p: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    k: f32,
    color: Color,
    radius: f32,
) {
    p.spawn((
        area(x, y, w, h, k),
        BackgroundColor(color),
        BorderRadius::all(Val::Px(radius * k)),
    ));
}

fn words(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    x: f32,
    y: f32,
    w: f32,
    size: f32,
    scale: f32,
    color: Color,
) {
    p.spawn((
        Text::new(text),
        TextFont {
            font: art.font.clone(),
            font_size: size * scale,
            ..default()
        },
        TextColor(color),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x * scale),
            top: Val::Px(y * scale),
            width: Val::Px(w * scale),
            ..default()
        },
    ));
}

fn sprite(
    p: &mut ChildSpawnerCommands,
    image: &Handle<Image>,
    cols: usize,
    rows: usize,
    col: usize,
    frame: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    k: f32,
    tint: Color,
) {
    debug_assert_eq!(rows, 4);
    let (bounds, neutral) = if cols == 5 {
        (PLANT_FRAMES[frame][col], PLANT_FRAMES[0][col])
    } else {
        (ENEMY_FRAMES[frame][col], ENEMY_FRAMES[0][col])
    };
    let fit = (w / (neutral.2 - neutral.0 + 6.)).min(h / (neutral.3 - neutral.1 + 6.));
    let sw = (bounds.2 - bounds.0 + 6.) * fit;
    let sh = (bounds.3 - bounds.1 + 6.) * fit;
    p.spawn((
        area(x + (w - sw) * 0.5, y + h - sh, sw, sh, k),
        ImageNode {
            image: image.clone(),
            color: tint,
            rect: Some(Rect::new(
                bounds.0 - 3.,
                bounds.1 - 3.,
                bounds.2 + 3.,
                bounds.3 + 3.,
            )),
            ..default()
        },
    ));
}

fn wood_button(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    title: &str,
    action: Action,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    k: f32,
    active: bool,
) {
    let color = if active {
        Color::srgb(0.32, 0.51, 0.16)
    } else {
        Color::srgb(0.48, 0.27, 0.12)
    };
    p.spawn((
        Button,
        action,
        ButtonTone(color),
        Node {
            border: UiRect::all(Val::Px(3. * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(x, y, w, h, k)
        },
        BackgroundColor(color),
        BorderColor(Color::srgb(0.91, 0.69, 0.35)),
        BorderRadius::all(Val::Px(14. * k)),
    ))
    .with_children(|b| label(b, art, title, 22. * k, Color::srgb(1., 0.95, 0.77)));
}

fn prop(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    index: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    k: f32,
    alpha: f32,
) {
    let bounds = [
        (25., 82., 570., 636.),
        (579., 138., 1137., 604.),
        (1200., 245., 1535., 575.),
        (1692., 199., 2128., 597.),
    ][index];
    p.spawn((
        area(x, y, w, h, k),
        ImageNode {
            image: art.garden_props.clone(),
            color: Color::srgba(1., 1., 1., alpha),
            rect: Some(Rect::new(bounds.0, bounds.1, bounds.2, bounds.3)),
            ..default()
        },
    ));
}

fn prop_rotated(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    index: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    k: f32,
    angle: f32,
    alpha: f32,
) {
    let bounds = [
        (25., 82., 570., 636.),
        (579., 138., 1137., 604.),
        (1200., 245., 1535., 575.),
        (1692., 199., 2128., 597.),
    ][index];
    p.spawn((
        area(x, y, w, h, k),
        ImageNode {
            image: art.garden_props.clone(),
            color: Color::srgba(1., 1., 1., alpha),
            rect: Some(Rect::new(bounds.0, bounds.1, bounds.2, bounds.3)),
            ..default()
        },
        Transform::from_rotation(Quat::from_rotation_z(angle)),
    ));
}

fn glow_sun(p: &mut ChildSpawnerCommands, art: &Art, center: Vec2, r: f32, k: f32, alpha: f32) {
    patch(
        p,
        center.x - r * 1.7,
        center.y - r * 1.7,
        r * 3.4,
        r * 3.4,
        k,
        Color::srgba(1., 0.85, 0.25, 0.12 * alpha),
        r * 2.,
    );
    prop(
        p,
        art,
        0,
        center.x - r * 1.45,
        center.y - r * 1.45,
        r * 2.9,
        r * 2.9,
        k,
        alpha,
    );
}

pub(super) fn garden_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    viewport_width: f32,
    viewport_height: f32,
) {
    if viewport_height > viewport_width {
        garden_portrait_ui(commands, s, art, viewport_width, viewport_height);
        return;
    }
    let game = &s.garden;
    let k = (viewport_width / SCENE_W).min(viewport_height / SCENE_H);
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        super::backdrop_cover_bounds(viewport_width, viewport_height, 1672., 941.);
    let cream = Color::srgb(1., 0.95, 0.77);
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
            BackgroundColor(Color::srgb(0.09, 0.17, 0.08)),
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(art.garden_backdrop.clone()),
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
                GardenBoard,
                WorldInputBlocker,
                Node {
                    width: Val::Px(SCENE_W * k),
                    height: Val::Px(SCENE_H * k),
                    position_type: PositionType::Relative,
                    flex_shrink: 0.,
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|p| {
                p.spawn((
                    area(0., 0., SCENE_W, SCENE_H, k),
                    ImageNode::new(art.garden_backdrop.clone()),
                ));

                for row in 0..5 {
                    if !game.lane_active(row) {
                        let top = LAWN_Y + row as f32 * CELL_H;
                        p.spawn((
                            area(LAWN_X, top, LAWN_W, CELL_H, k),
                            BackgroundColor(Color::srgba(0.08, 0.14, 0.07, 0.52)),
                            BorderRadius::all(Val::Px(5. * k)),
                        ));
                    }
                }
                // A preview shows the exact cell that will be planted, not a detached cursor.
                if let Some((row, col)) = game.hover {
                    if !game.paused && !game.over && !game.won {
                        let occupied = game
                            .plants
                            .iter()
                            .any(|plant| plant.row == row && plant.col == col);
                        let okay = game.shovel
                            || (game.lane_active(row)
                                && !occupied
                                && game.sunlight >= game.selected.cost()
                                && game.cooldowns[game.selected.index()] <= 0.);
                        let color = if okay {
                            Color::srgba(0.62, 1., 0.24, 0.25)
                        } else {
                            Color::srgba(1., 0.24, 0.16, 0.23)
                        };
                        p.spawn((
                            Node {
                                border: UiRect::all(Val::Px(3. * k)),
                                ..area(
                                    LAWN_X + col as f32 * CELL_W + 4.,
                                    LAWN_Y + row as f32 * CELL_H + 3.,
                                    CELL_W - 8.,
                                    CELL_H - 6.,
                                    k,
                                )
                            },
                            BackgroundColor(color),
                            BorderColor(if okay {
                                Color::srgb(0.76, 1., 0.43)
                            } else {
                                Color::srgb(1., 0.50, 0.32)
                            }),
                            BorderRadius::all(Val::Px(12. * k)),
                        ));
                        if game.lane_active(row) && !occupied && !game.shovel {
                            let v = lawn_point(Vec2::new(col as f32 + 0.5, row as f32 + 0.5));
                            sprite(
                                p,
                                &art.garden_plants,
                                5,
                                4,
                                game.selected.index(),
                                0,
                                v.x - 66.,
                                v.y - 63.,
                                132.,
                                132.,
                                k,
                                Color::srgba(1., 1., 1., 0.36),
                            );
                        }
                    }
                }

                for row in 0..5 {
                    let y = LAWN_Y + (row as f32 + 0.5) * CELL_H;
                    if game.guards[row] || game.guard_x[row].is_some() {
                        let x = game.guard_x[row]
                            .map(|x| LAWN_X + x * CELL_W)
                            .unwrap_or(LAWN_X - 45.);
                        if game.guard_x[row].is_some() {
                            patch(
                                p,
                                x - 100.,
                                y - 30.,
                                115.,
                                68.,
                                k,
                                Color::srgba(0.95, 0.86, 0.28, 0.32),
                                34.,
                            );
                        }
                        patch(
                            p,
                            x - 26.,
                            y + 31.,
                            56.,
                            12.,
                            k,
                            Color::srgba(0.10, 0.25, 0.04, 0.22),
                            8.,
                        );
                        prop(p, art, 1, x - 38., y - 26., 80., 67., k, 1.);
                    }
                }
                // Render back-to-front per lane, so feet stay grounded and rows never cross.
                for row in 0..5 {
                    for plant in game.plants.iter().filter(|plant| plant.row == row) {
                        let v = lawn_point(Vec2::new(plant.col as f32 + 0.5, row as f32 + 0.5));
                        let sway = (plant.age * 2.8 + plant.col as f32).sin();
                        let recoil = plant.recoil.clamp(0., 0.3) / 0.3;
                        let frame = if recoil > 0.65 {
                            2
                        } else if recoil > 0.15 {
                            1
                        } else if (plant.age * 1.6) as usize % 4 == 3 {
                            3
                        } else {
                            0
                        };
                        let lane_scale = CELL_H / 125.6;
                        let w = 132. * lane_scale + sway * 2. - recoil * 9.;
                        let h = 132. * lane_scale - sway * 2. + recoil * 4.;
                        patch(
                            p,
                            v.x - 39.,
                            v.y + CELL_H * 0.34,
                            80.,
                            17.,
                            k,
                            Color::srgba(0.10, 0.23, 0.03, 0.20),
                            10.,
                        );
                        sprite(
                            p,
                            &art.garden_plants,
                            5,
                            4,
                            plant.kind.index(),
                            frame,
                            v.x - w * 0.5 - recoil * 7.,
                            v.y + CELL_H * 0.5 + 4. - h,
                            w,
                            h,
                            k,
                            if plant.flash > 0. {
                                Color::srgb(1.8, 1.5, 1.3)
                            } else {
                                Color::WHITE
                            },
                        );
                        if plant.hp < plant.max_hp * 0.94 {
                            patch(
                                p,
                                v.x - 36. * lane_scale,
                                v.y - h * 0.5 - 6.,
                                72.,
                                9.,
                                k,
                                Color::srgba(0.14, 0.18, 0.06, 0.8),
                                5.,
                            );
                            patch(
                                p,
                                v.x - 34. * lane_scale,
                                v.y - h * 0.5 - 4.,
                                68. * lane_scale * (plant.hp / plant.max_hp).clamp(0., 1.),
                                5.,
                                k,
                                Color::srgb(0.89, 0.83, 0.26),
                                3.,
                            );
                        }
                    }
                    for enemy in game.enemies.iter().filter(|enemy| enemy.row == row) {
                        let v = lawn_point(Vec2::new(enemy.x, row as f32 + 0.5));
                        let big = enemy.kind == GardenEnemyKind::Brute;
                        let frame =
                            (enemy.age * if enemy.slow > 0. { 3. } else { 7. }) as usize % 4;
                        let bob = (enemy.age * if enemy.slow > 0. { 6. } else { 14. }).sin()
                            * if enemy.biting { 2. } else { 4. };
                        let lunge = if enemy.biting {
                            (enemy.age * 12.).sin().max(0.) * 8.
                        } else {
                            0.
                        };
                        let lane_scale = CELL_H / 125.6;
                        let w = (if big { 175. } else { 140. }) * lane_scale;
                        let h = (if big { 167. } else { 140. }) * lane_scale;
                        patch(
                            p,
                            v.x - w * 0.29,
                            v.y + CELL_H * 0.36,
                            w * 0.64,
                            19.,
                            k,
                            Color::srgba(0.10, 0.19, 0.03, 0.27),
                            12.,
                        );
                        sprite(
                            p,
                            &art.garden_enemies,
                            4,
                            4,
                            enemy.kind.index(),
                            frame,
                            v.x - w * 0.5 - lunge,
                            v.y + CELL_H * 0.5 + 4. - h + bob,
                            w,
                            h,
                            k,
                            if enemy.flash > 0. {
                                Color::srgb(2., 1.7, 1.5)
                            } else if enemy.slow > 0. {
                                Color::srgb(0.60, 0.87, 1.)
                            } else {
                                Color::WHITE
                            },
                        );
                        if enemy.slow > 0. {
                            patch(
                                p,
                                v.x - 47.,
                                v.y + CELL_H * 0.32,
                                94.,
                                22.,
                                k,
                                Color::srgba(0.54, 0.88, 1., 0.42),
                                14.,
                            );
                            for i in 0..3 {
                                let t = enemy.age * 2. + i as f32 * 2.;
                                words(
                                    p,
                                    art,
                                    "✦",
                                    v.x + t.cos() * 43. - 8.,
                                    v.y - h * 0.15 + t.sin() * 31. * lane_scale,
                                    22.,
                                    20.,
                                    k,
                                    Color::srgb(0.78, 0.99, 1.),
                                );
                            }
                        }
                        patch(
                            p,
                            v.x - 40.,
                            v.y + CELL_H * 0.38 - h + bob,
                            80.,
                            10.,
                            k,
                            Color::srgb(0.18, 0.20, 0.08),
                            5.,
                        );
                        patch(
                            p,
                            v.x - 38.,
                            v.y + CELL_H * 0.40 - h + bob,
                            76. * (enemy.hp / enemy.max_hp).clamp(0., 1.),
                            6.,
                            k,
                            Color::srgb(0.98, 0.36, 0.21),
                            3.,
                        );
                    }
                }
                for shot in &game.shots {
                    let v =
                        lawn_point(Vec2::new(shot.x, shot.row as f32 + 0.5)) + Vec2::new(0., -9.);
                    let c = if shot.frost {
                        Color::srgb(0.35, 0.85, 1.)
                    } else {
                        Color::srgb(0.64, 0.89, 0.17)
                    };
                    for n in 1..4 {
                        patch(
                            p,
                            v.x - 15. - n as f32 * 10.,
                            v.y - 8. + n as f32,
                            18.,
                            14.,
                            k,
                            c.with_alpha(0.18 / n as f32),
                            9.,
                        );
                    }
                    prop(
                        p,
                        art,
                        if shot.frost { 3 } else { 2 },
                        v.x - 15.,
                        v.y - 15.,
                        30.,
                        30.,
                        k,
                        1.,
                    );
                }
                for effect in &game.effects {
                    let v = lawn_point(effect.pos);
                    let t = effect.age / effect.kind.duration();
                    let alpha = (1. - t).clamp(0., 1.);
                    match effect.kind {
                        GardenEffectKind::Chili => {
                            patch(
                                p,
                                LAWN_X,
                                v.y - 32.,
                                LAWN_W,
                                64.,
                                k,
                                Color::srgba(1., 0.48, 0.09, alpha * 0.45),
                                32.,
                            );
                            for i in 0..24 {
                                let x = LAWN_X + i as f32 * LAWN_W / 24.;
                                let y = v.y - 12. - (i as f32 * 2.7).sin() * 32. - t * 55.;
                                patch(
                                    p,
                                    x,
                                    y,
                                    28. * alpha,
                                    48. * alpha,
                                    k,
                                    Color::srgba(1., 0.82, 0.22, alpha),
                                    18.,
                                );
                            }
                        }
                        GardenEffectKind::Collect => {
                            let target = Vec2::new(316., 95.);
                            let a = t * t;
                            let point = v.lerp(target, a)
                                - Vec2::new(0., (t * std::f32::consts::PI).sin() * 100.);
                            glow_sun(p, art, point, 19. * (1. - t * 0.5), k, alpha);
                            words(
                                p,
                                art,
                                "+25",
                                v.x - 25.,
                                v.y - 45. - t * 40.,
                                90.,
                                24.,
                                k,
                                cream.with_alpha(alpha),
                            );
                        }
                        _ => {
                            let frost = effect.kind == GardenEffectKind::Frost;
                            let color = if frost {
                                Color::srgba(0.70, 0.96, 1., alpha)
                            } else {
                                Color::srgba(1., 0.92, 0.44, alpha)
                            };
                            for i in 0..8 {
                                let angle = i as f32 * std::f32::consts::TAU / 8.;
                                let r = 8. + t * 48.;
                                let x = v.x + angle.cos() * r;
                                let y = v.y - 10. + angle.sin() * r + t * t * 20.;
                                patch(
                                    p,
                                    x - 4.,
                                    y - 4.,
                                    8. * alpha + 2.,
                                    8. * alpha + 2.,
                                    k,
                                    color,
                                    6.,
                                );
                            }
                        }
                    }
                }
                for sun in &game.suns {
                    let v = sun_point(sun.pos, sun.age);
                    let pulse = 1. + (sun.age * 3.).sin() * 0.05;
                    glow_sun(p, art, v, 28. * pulse, k, 1.);
                }

                // The toolbar is assembled over painted wood, keeping text sharp at all sizes.
                words(
                    p,
                    art,
                    "花园守卫",
                    30.,
                    52.,
                    280.,
                    52.,
                    k,
                    Color::srgb(0.23, 0.12, 0.04),
                );
                words(
                    p,
                    art,
                    "花园守卫",
                    27.,
                    47.,
                    280.,
                    52.,
                    k,
                    Color::srgb(1., 0.82, 0.29),
                );
                patch(
                    p,
                    284.,
                    43.,
                    174.,
                    102.,
                    k,
                    Color::srgba(0.30, 0.16, 0.04, 0.76),
                    19.,
                );
                glow_sun(p, art, Vec2::new(319., 96.), 25., k, 1.);
                words(p, art, "阳光", 354., 55., 92., 20., k, cream);
                words(
                    p,
                    art,
                    format!("{}", game.sunlight),
                    351.,
                    82.,
                    98.,
                    35.,
                    k,
                    Color::srgb(1., 0.86, 0.34),
                );
                wood_button(
                    p,
                    art,
                    "收集阳光 · C",
                    Action::GardenCollectAll,
                    306.,
                    120.,
                    150.,
                    42.,
                    k,
                    !game.suns.is_empty() && !game.paused && !game.over,
                );
                // The approved landscape layout keeps seeds in a compact row
                // below the five-lane battlefield, never in a vertical rail.
                let plant_card_width = 185.;
                let plant_card_height = 88.;
                let plant_card_gap = 8.;
                let plant_strip_width = plant_card_width * 5. + plant_card_gap * 4.;
                let plant_strip_left = LAWN_X + (LAWN_W - plant_strip_width) * 0.5;
                for (index, kind) in GardenPlantKind::ALL.into_iter().enumerate() {
                    let selected = game.selected == kind && !game.shovel;
                    let available = game.sunlight >= kind.cost() && game.cooldowns[index] <= 0.;
                    let background = if selected {
                        Color::srgb(0.77, 0.91, 0.48)
                    } else {
                        Color::srgba(0.17, 0.30, 0.12, 0.90)
                    };
                    let card_x =
                        plant_strip_left + index as f32 * (plant_card_width + plant_card_gap);
                    p.spawn((
                        Button,
                        Action::GardenSelect(index),
                        ButtonTone(background),
                        Node {
                            border: UiRect::all(Val::Px(if selected { 4. * k } else { 3. * k })),
                            ..area(card_x, 758., plant_card_width, plant_card_height, k)
                        },
                        BackgroundColor(background),
                        BorderColor(if selected {
                            Color::srgb(0.81, 0.98, 0.43)
                        } else {
                            Color::srgba(0.74, 0.88, 0.55, 0.66)
                        }),
                        BorderRadius::all(Val::Px(18. * k)),
                    ))
                    .with_children(|card| {
                        sprite(
                            card,
                            &art.garden_plants,
                            5,
                            4,
                            index,
                            0,
                            4.,
                            5.,
                            70.,
                            76.,
                            k,
                            Color::WHITE,
                        );
                        words(card, art, kind.name(), 78., 20., 100., 26., k, Color::WHITE);
                        words(
                            card,
                            art,
                            format!("☀ {}", kind.cost()),
                            78.,
                            54.,
                            100.,
                            24.,
                            k,
                            Color::srgb(1., 0.86, 0.40),
                        );
                        if !available {
                            patch(
                                card,
                                0.,
                                0.,
                                plant_card_width - 6.,
                                plant_card_height - 6.,
                                k,
                                Color::srgba(0.20, 0.19, 0.10, 0.37),
                                14.,
                            );
                            if game.cooldowns[index] > 0. {
                                let ratio = (game.cooldowns[index] / kind.cooldown()).clamp(0., 1.);
                                patch(
                                    card,
                                    0.,
                                    (plant_card_height - 6.) * (1. - ratio),
                                    plant_card_width - 6.,
                                    (plant_card_height - 6.) * ratio,
                                    k,
                                    Color::srgba(0.10, 0.17, 0.05, 0.32),
                                    12.,
                                );
                                words(
                                    card,
                                    art,
                                    format!("{:.0}s", game.cooldowns[index].ceil()),
                                    78.,
                                    54.,
                                    100.,
                                    26.,
                                    k,
                                    cream,
                                );
                            }
                        }
                    });
                }
                words(
                    p,
                    art,
                    format!("第{}关 · {}", game.stage, garden_stage_name(game.stage)),
                    1100.,
                    32.,
                    260.,
                    32.,
                    k,
                    cream,
                );
                words(
                    p,
                    art,
                    if game.ready {
                        "准备布阵".to_owned()
                    } else {
                        format!("第 {} / {} 波", game.wave, game.total_waves)
                    },
                    1100.,
                    73.,
                    260.,
                    25.,
                    k,
                    cream,
                );
                patch(
                    p,
                    1096.,
                    111.,
                    268.,
                    17.,
                    k,
                    Color::srgb(0.21, 0.14, 0.04),
                    9.,
                );
                patch(
                    p,
                    1100.,
                    115.,
                    260. * game.progress.clamp(0., 1.),
                    9.,
                    k,
                    Color::srgb(0.58, 0.86, 0.17),
                    6.,
                );
                wood_button(
                    p,
                    art,
                    if game.ready {
                        "开始守卫"
                    } else if game.paused {
                        "继续"
                    } else {
                        "暂停"
                    },
                    if game.ready {
                        Action::GardenStart
                    } else {
                        Action::GardenPause
                    },
                    1380.,
                    50.,
                    160.,
                    78.,
                    k,
                    game.ready,
                );

                wood_button(
                    p,
                    art,
                    "游戏库",
                    Action::Library,
                    25.,
                    848.,
                    148.,
                    48.,
                    k,
                    false,
                );
                wood_button(
                    p,
                    art,
                    "重来",
                    Action::GardenReset,
                    188.,
                    848.,
                    115.,
                    48.,
                    k,
                    false,
                );
                wood_button(
                    p,
                    art,
                    if game.shovel {
                        "铲子已选"
                    } else {
                        "铲除植物"
                    },
                    Action::GardenShovel,
                    1325.,
                    848.,
                    166.,
                    48.,
                    k,
                    game.shovel,
                );
                let hint = if game.shovel {
                    "点击植物铲除 · 返还一半阳光".to_owned()
                } else if game.ready {
                    "先在第 2、4 路种植向日葵和射手，准备好后开始".to_owned()
                } else {
                    let compact: String = game.hint.chars().take(27).collect();
                    if compact.chars().count() < game.hint.chars().count() {
                        format!("{compact}…")
                    } else {
                        compact
                    }
                };
                patch(
                    p,
                    320.,
                    848.,
                    980.,
                    44.,
                    k,
                    Color::srgba(0.24, 0.14, 0.06, 0.84),
                    14.,
                );
                words(p, art, hint, 340., 858., 940., 20., k, cream);
                words(
                    p,
                    art,
                    format!("{} 分", game.score),
                    1504.,
                    852.,
                    88.,
                    21.,
                    k,
                    cream,
                );

                if game.over || game.won || game.paused {
                    patch(
                        p,
                        0.,
                        174.,
                        1600.,
                        650.,
                        k,
                        Color::srgba(0.09, 0.17, 0.05, 0.49),
                        0.,
                    );
                    p.spawn((
                        Node {
                            border: UiRect::all(Val::Px(5. * k)),
                            ..area(477., 315., 646., 280., k)
                        },
                        BackgroundColor(Color::srgb(0.34, 0.23, 0.09)),
                        BorderColor(Color::srgb(0.92, 0.76, 0.40)),
                        BorderRadius::all(Val::Px(28. * k)),
                    ))
                    .with_children(|panel| {
                        let title = if game.won {
                            if game.stage >= 8 {
                                "终极大胜利！"
                            } else {
                                "守住花园啦！"
                            }
                        } else if game.over {
                            "再试一次吧"
                        } else {
                            "休息一下"
                        };
                        words(
                            panel,
                            art,
                            title,
                            165.,
                            24.,
                            425.,
                            42.,
                            k,
                            Color::srgb(1., 0.85, 0.32),
                        );
                        words(
                            panel,
                            art,
                            if game.won {
                                "植物们为你欢呼，新的挑战在前面"
                            } else if game.over {
                                "多种向日葵，用坚果挡住怪物"
                            } else {
                                "你的花园在这里等你回来"
                            },
                            108.,
                            100.,
                            480.,
                            24.,
                            k,
                            cream,
                        );
                        let (text, action) = if game.won && game.stage < 8 {
                            ("下一关", Action::GardenNext)
                        } else if game.paused {
                            ("继续守卫", Action::GardenPause)
                        } else {
                            ("重新挑战", Action::GardenReset)
                        };
                        wood_button(panel, art, text, action, 204., 179., 235., 66., k, true);
                    });
                }
            });
        });
}

fn garden_portrait_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    let game = &s.garden;
    let k = (width / 900.).min(height / 1600.);
    let field_depth = portrait_garden_field_depth(height, k);
    let logical_height = height / k;
    let field_cell_h = field_depth / 9.;
    let plant_card_height = (92. * k).max(54.);
    let plant_cards_height = 2. * plant_card_height + 2. * k;
    let action_height = (76. * k).max(44.);
    // Start the five-card selector immediately after the nine-cell field.
    // Keeping the selected-plant caption out of this narrow bottom strip
    // leaves room for two rows of 54px plant cards, 44px actions, and a
    // 12px bottom safety margin; selection stays visible on the card itself.
    let plant_cards_y = (PORTRAIT_FIELD_TOP + field_depth + 2.) * k;
    let actions_y = (height - action_height - 12.).max(plant_cards_y + plant_cards_height + 4. * k);
    let dark = Color::srgb(0.10, 0.19, 0.11);
    let cream = Color::srgb(1., 0.95, 0.77);
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        super::backdrop_cover_bounds(width, height, 992., 1586.);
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
            BackgroundColor(dark),
        ))
        .with_children(|root| {
            // The authored playfield keeps its designed aspect ratio, while this
            // full-bleed layer carries the garden art to every phone shape.
            root.spawn((
                ImageNode::new(art.garden_portrait_backdrop.clone()),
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
                GardenBoard,
                WorldInputBlocker,
                Node {
                    width: Val::Px(900. * k),
                    height: Val::Px(logical_height * k),
                    position_type: PositionType::Relative,
                    flex_shrink: 0.,
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|p| {
                p.spawn((
                    area(0., 0., 900., logical_height, k),
                    ImageNode::new(art.garden_portrait_backdrop.clone()),
                ));
                words(
                    p,
                    art,
                    "花园守卫",
                    132.,
                    46.,
                    300.,
                    54.,
                    k,
                    Color::srgb(0.19, 0.12, 0.07),
                );
                words(
                    p,
                    art,
                    "花园守卫",
                    129.,
                    42.,
                    300.,
                    54.,
                    k,
                    Color::srgb(1., 0.83, 0.34),
                );
                wood_button(
                    p,
                    art,
                    "返回",
                    Action::Library,
                    12.,
                    30.,
                    108.,
                    92.,
                    k,
                    false,
                );
                words(
                    p,
                    art,
                    format!("☀ {}   ·   第{}关", game.sunlight, game.stage),
                    485.,
                    47.,
                    340.,
                    38.,
                    k,
                    Color::srgb(1., 0.91, 0.62),
                );
                words(
                    p,
                    art,
                    format!(
                        "{} · {}",
                        garden_stage_name(game.stage),
                        if game.paused {
                            "已暂停"
                        } else if game.over {
                            "花园失守"
                        } else if game.won {
                            "挑战完成"
                        } else {
                            "守住花园"
                        }
                    ),
                    485.,
                    91.,
                    340.,
                    34.,
                    k,
                    Color::srgb(0.99, 0.92, 0.75),
                );
                p.spawn((
                    area(485., 139., 340., 12., k),
                    BackgroundColor(Color::srgba(0.06, 0.16, 0.06, 0.86)),
                    BorderRadius::all(Val::Px(6. * k)),
                ));
                p.spawn((
                    area(485., 139., 340. * game.progress.clamp(0., 1.), 12., k),
                    BackgroundColor(Color::srgb(0.77, 0.88, 0.24)),
                    BorderRadius::all(Val::Px(6. * k)),
                ));
                // The portrait board turns the five lanes into five columns and the
                // nine planting positions into a deep vertical defense route.
                for col in 0..5 {
                    for depth in 0..9 {
                        let x = 40. + col as f32 * 164.;
                        let y = PORTRAIT_FIELD_TOP + depth as f32 * field_cell_h;
                        let closed = !game.lane_active(col);
                        p.spawn((
                            Node {
                                border: UiRect::all(Val::Px(1. * k)),
                                ..area(x + 2., y + 2., 160., field_cell_h - 4., k)
                            },
                            BackgroundColor(if closed {
                                Color::srgba(0.02, 0.08, 0.02, 0.57)
                            } else {
                                Color::srgba(
                                    if (col + depth) % 2 == 0 { 0.15 } else { 0.05 },
                                    if (col + depth) % 2 == 0 { 0.34 } else { 0.22 },
                                    0.04,
                                    0.10,
                                )
                            }),
                            BorderColor(Color::srgba(
                                0.91,
                                1.,
                                0.67,
                                if closed { 0.10 } else { 0.25 },
                            )),
                            BorderRadius::all(Val::Px(7. * k)),
                        ));
                    }
                }
                if let Some((lane, depth)) = game.hover {
                    let x = 40. + lane as f32 * 164.;
                    let y = PORTRAIT_FIELD_TOP + (8 - depth) as f32 * field_cell_h;
                    let occupied = game
                        .plants
                        .iter()
                        .any(|plant| plant.row == lane && plant.col == depth);
                    let valid = game.lane_active(lane)
                        && !occupied
                        && game.sunlight >= game.selected.cost()
                        && game.cooldowns[game.selected.index()] <= 0.
                        && !game.shovel
                        && !game.paused
                        && !game.over
                        && !game.won;
                    p.spawn((
                        Node {
                            border: UiRect::all(Val::Px(3. * k)),
                            ..area(x + 4., y + 4., 156., field_cell_h - 8., k)
                        },
                        BackgroundColor(if valid {
                            Color::srgba(0.80, 1., 0.48, 0.18)
                        } else {
                            Color::srgba(1., 0.35, 0.18, 0.16)
                        }),
                        BorderColor(if valid {
                            Color::srgb(0.79, 1., 0.45)
                        } else {
                            Color::srgb(1., 0.58, 0.38)
                        }),
                        BorderRadius::all(Val::Px(8. * k)),
                    ));
                    if valid {
                        sprite(
                            p,
                            &art.garden_plants,
                            5,
                            4,
                            game.selected.index(),
                            0,
                            x + 24.,
                            y + 8.,
                            116.,
                            100.,
                            k,
                            Color::srgba(1., 1., 1., 0.45),
                        );
                    }
                }
                for lane in 0..5 {
                    if game.guards[lane] || game.guard_x[lane].is_some() {
                        let world_x = game.guard_x[lane].unwrap_or(-0.2);
                        let point = portrait_lawn_point(
                            Vec2::new(world_x, lane as f32 + 0.5),
                            field_cell_h,
                        );
                        if game.guard_x[lane].is_some() {
                            patch(
                                p,
                                point.x - 37.,
                                point.y + 24.,
                                74.,
                                48.,
                                k,
                                Color::srgba(0.95, 0.86, 0.28, 0.30),
                                24.,
                            );
                        }
                        patch(
                            p,
                            point.x - 8.,
                            point.y + 25.,
                            16.,
                            64.,
                            k,
                            Color::srgba(0.10, 0.25, 0.04, 0.24),
                            8.,
                        );
                        prop_rotated(
                            p,
                            art,
                            1,
                            point.x - 40.,
                            point.y - 34.,
                            80.,
                            68.,
                            k,
                            -std::f32::consts::FRAC_PI_2,
                            1.,
                        );
                    }
                }
                for plant in &game.plants {
                    let x = 40. + plant.row as f32 * 164.;
                    let y = PORTRAIT_FIELD_TOP + (8 - plant.col) as f32 * field_cell_h;
                    sprite(
                        p,
                        &art.garden_plants,
                        5,
                        4,
                        plant.kind.index(),
                        (plant.age * 1.6) as usize % 4,
                        x + 16.,
                        y + 8.,
                        128.,
                        100.,
                        k,
                        Color::WHITE,
                    );
                }
                for enemy in &game.enemies {
                    let x = 40. + enemy.row as f32 * 164.;
                    let y = PORTRAIT_FIELD_TOP + (8. - enemy.x.clamp(0., 8.)) * field_cell_h;
                    sprite(
                        p,
                        &art.garden_enemies,
                        4,
                        4,
                        enemy.kind.index(),
                        (enemy.age * 5.) as usize % 4,
                        x + 20.,
                        y + 10.,
                        120.,
                        96.,
                        k,
                        if enemy.slow > 0. {
                            Color::srgb(0.65, 0.88, 1.)
                        } else {
                            Color::WHITE
                        },
                    );
                }
                for shot in &game.shots {
                    let point =
                        portrait_lawn_point(Vec2::new(shot.x, shot.row as f32 + 0.5), field_cell_h);
                    let color = if shot.frost {
                        Color::srgb(0.35, 0.85, 1.)
                    } else {
                        Color::srgb(0.64, 0.89, 0.17)
                    };
                    for n in 1..4 {
                        patch(
                            p,
                            point.x - 8.,
                            point.y + n as f32 * 9.,
                            16.,
                            12.,
                            k,
                            color.with_alpha(0.18 / n as f32),
                            7.,
                        );
                    }
                    prop(
                        p,
                        art,
                        if shot.frost { 3 } else { 2 },
                        point.x - 15.,
                        point.y - 15.,
                        30.,
                        30.,
                        k,
                        1.,
                    );
                }
                for effect in &game.effects {
                    let point = portrait_lawn_point(effect.pos, field_cell_h);
                    let t = effect.age / effect.kind.duration();
                    let alpha = (1. - t).clamp(0., 1.);
                    match effect.kind {
                        GardenEffectKind::Chili => {
                            let x = 40. + (effect.pos.y + 0.5) * 164.;
                            patch(
                                p,
                                x - 30.,
                                PORTRAIT_FIELD_TOP,
                                60.,
                                field_depth,
                                k,
                                Color::srgba(1., 0.48, 0.09, alpha * 0.32),
                                26.,
                            );
                            for i in 0..18 {
                                let y = PORTRAIT_FIELD_TOP + i as f32 * field_depth / 18. - t * 44.;
                                patch(
                                    p,
                                    x - 12.,
                                    y,
                                    24. * alpha,
                                    38. * alpha,
                                    k,
                                    Color::srgba(1., 0.82, 0.22, alpha),
                                    14.,
                                );
                            }
                        }
                        GardenEffectKind::Collect => {
                            let target = Vec2::new(520., 66.);
                            let a = t * t;
                            let moving = point.lerp(target, a)
                                - Vec2::new(0., (t * std::f32::consts::PI).sin() * 74.);
                            glow_sun(p, art, moving, 19. * (1. - t * 0.5), k, alpha);
                            words(
                                p,
                                art,
                                "+25",
                                point.x - 25.,
                                point.y - 45. - t * 40.,
                                90.,
                                24.,
                                k,
                                Color::srgba(1., 0.95, 0.77, alpha),
                            );
                        }
                        _ => {
                            let color = if effect.kind == GardenEffectKind::Frost {
                                Color::srgba(0.70, 0.96, 1., alpha)
                            } else {
                                Color::srgba(1., 0.92, 0.44, alpha)
                            };
                            for i in 0..8 {
                                let angle = i as f32 * std::f32::consts::TAU / 8.;
                                let radius = 8. + t * 48.;
                                let x = point.x + angle.cos() * radius;
                                let y = point.y + angle.sin() * radius;
                                patch(
                                    p,
                                    x - 4.,
                                    y - 4.,
                                    8. * alpha + 2.,
                                    8. * alpha + 2.,
                                    k,
                                    color,
                                    6.,
                                );
                            }
                        }
                    }
                }
                for sun in &game.suns {
                    let point = portrait_lawn_point(sun.pos, field_cell_h);
                    glow_sun(p, art, point, 25., k, 1.);
                }
                for (i, plant) in GardenPlantKind::ALL.into_iter().enumerate() {
                    let card_width = (900. - 68. - 24.) / 3.;
                    let (row, left) = if i < 3 {
                        (0., 34. + i as f32 * (card_width + 12.))
                    } else {
                        (
                            1.,
                            (900. - (2. * card_width + 12.)) * 0.5
                                + (i - 3) as f32 * (card_width + 12.),
                        )
                    };
                    let top = plant_cards_y + row * (plant_card_height + 4. * k);
                    p.spawn((
                        Button,
                        Action::GardenSelect(i),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(left * k),
                            top: Val::Px(top),
                            width: Val::Px(card_width * k),
                            height: Val::Px(plant_card_height),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            flex_direction: FlexDirection::Column,
                            border: UiRect::all(Val::Px(if game.selected == plant {
                                2. * k
                            } else {
                                0.
                            })),
                            ..default()
                        },
                        BackgroundColor(if game.selected == plant {
                            Color::srgba(0.74, 0.60, 0.23, 0.78)
                        } else {
                            Color::srgba(0.12, 0.23, 0.12, 0.46)
                        }),
                        BorderColor(Color::srgb(0.98, 0.88, 0.54)),
                        BorderRadius::all(Val::Px(10. * k)),
                    ))
                    .with_children(|card| {
                        // Match the approved vertical card hierarchy: readable
                        // plant art first, then its name and sunlight cost.
                        sprite(
                            card,
                            &art.garden_plants,
                            5,
                            4,
                            plant.index(),
                            0,
                            18.,
                            0.,
                            72.,
                            42.,
                            k,
                            Color::WHITE,
                        );
                        let text_width = (card_width * k - 8.).max(52.);
                        words(card, art, plant.name(), 2., 25., text_width, 12., 1., cream);
                        words(
                            card,
                            art,
                            format!("☀{}", plant.cost()),
                            2.,
                            39.,
                            text_width,
                            11.,
                            1.,
                            Color::srgb(1., 0.86, 0.42),
                        );
                    });
                }
                let actions = [
                    ("铲子", Action::GardenShovel),
                    ("收集", Action::GardenCollectAll),
                    if game.ready {
                        ("开始", Action::GardenStart)
                    } else {
                        (
                            if game.paused { "继续" } else { "暂停" },
                            Action::GardenPause,
                        )
                    },
                    ("重开", Action::GardenReset),
                ];
                for (i, (text, action)) in actions.into_iter().enumerate() {
                    let x = 34. + i as f32 * 210.;
                    p.spawn((
                        Button,
                        action,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x * k),
                            top: Val::Px(actions_y),
                            width: Val::Px(198. * k),
                            height: Val::Px(action_height),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.12, 0.26, 0.17, 0.54)),
                        BorderRadius::all(Val::Px(10. * k)),
                    ))
                    .with_children(|button| label(button, art, text, (20. * k).max(12.), cream));
                }
                if game.over || game.won {
                    patch(
                        p,
                        174.,
                        655.,
                        552.,
                        250.,
                        k,
                        Color::srgba(0.07, 0.14, 0.08, 0.94),
                        30.,
                    );
                    words(
                        p,
                        art,
                        if game.won {
                            "花园守住了！"
                        } else {
                            "花园失守"
                        },
                        240.,
                        700.,
                        430.,
                        54.,
                        k,
                        cream,
                    );
                    let (btn_text, btn_action) = if game.won && game.stage < 8 {
                        ("下一关", Action::GardenNext)
                    } else {
                        ("重新挑战", Action::GardenReset)
                    };
                    wood_button(
                        p, art, btn_text, btn_action, 315., 790., 270., 76., k, true,
                    );
                }
            });
        });
}
