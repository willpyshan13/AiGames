//! Shared, uniformly scaled storybook canvases. Gameplay remains in its original models.
use super::*;

pub(super) struct StorybookArt {
    platform: Handle<Image>,
    assault: Handle<Image>,
    pub(super) breakout_atlas: Handle<Image>,
    pub(super) breakout_neon: Handle<Image>,
    actors: Handle<Image>,
    elements: Handle<Image>,
    restaurant: Handle<Image>,
    restaurant_island: Handle<Image>,
    restaurant_cafe: Handle<Image>,
    restaurant_path: Handle<Image>,
    restaurant_table: Handle<Image>,
    restaurant_guests: Handle<Image>,
    sudoku_nine: Handle<Image>,
    sudoku_six: Handle<Image>,
    sudoku_controls: Handle<Image>,
    classic: Handle<Image>,
    literacy_map: Handle<Image>,
    literacy_map_portrait: Handle<Image>,
    literacy_lesson: Handle<Image>,
    literacy_sea: Handle<Image>,
    literacy_words: Handle<Image>,
    pub(super) moon_dice: Handle<Image>,
    math: Handle<Image>,
    math_map: Handle<Image>,
    math_atlas: Handle<Image>,
    piano: Handle<Image>,
    klotski: Handle<Image>,
    pub(super) klotski_animals: Handle<Image>,
    sudoku: Handle<Image>,
}
pub(super) fn klotski_animal_source(index: usize) -> Rect {
    const CELL: f32 = 443.5;
    let col = (index % 4) as f32;
    let row = (index / 4).min(1) as f32;
    Rect::new(
        col * CELL + 6.,
        row * CELL + 6.,
        (col + 1.) * CELL - 6.,
        (row + 1.) * CELL - 6.,
    )
}
pub(super) fn load_storybook(assets: &AssetServer) -> StorybookArt {
    let load = |name: &str| {
        assets.load_with_settings(
            image_asset_path(name),
            |s: &mut bevy::image::ImageLoaderSettings| {
                s.sampler = bevy::image::ImageSampler::linear()
            },
        )
    };
    StorybookArt {
        platform: load("storybook/platform-plate.png"),
        assault: load("storybook/assault-plate.png"),
        breakout_atlas: load("storybook/breakout-atlas.png"),
        breakout_neon: load("storybook/breakout-neon-bg-v2.png"),
        actors: load("storybook/actor-atlas.png"),
        elements: load("storybook/elements-plate.png"),
        restaurant: load("storybook/restaurant-frame.png"),
        restaurant_island: load("storybook/restaurant-island-iso-v1.png"),
        restaurant_cafe: load("storybook/restaurant-cafe-building-v1.png"),
        restaurant_path: load("storybook/restaurant-stone-path-v1.png"),
        restaurant_table: load("storybook/restaurant-table-setting-v1.png"),
        restaurant_guests: load("storybook/restaurant-guests-v1.png"),
        sudoku_nine: load("storybook/sudoku-nine.png"),
        sudoku_six: load("storybook/sudoku-six.png"),
        sudoku_controls: load("storybook/sudoku-controls.png"),
        literacy_map: load("storybook/literacy-map.png"),
        literacy_map_portrait: load("storybook/literacy-map-portrait-approved-v1.png"),
        literacy_lesson: load("storybook/literacy-lesson.png"),
        literacy_sea: load("builders/island-sea-v3.png"),
        literacy_words: load("storybook/literacy-words.png"),
        moon_dice: load("storybook/moon-atlas.png"),
        math: load("storybook/math-plate.png"),
        math_map: load("storybook/math-map.png"),
        math_atlas: load("storybook/math-atlas.png"),
        piano: load("storybook/piano-plate.png"),
        classic: load("storybook/classic2048-plate.png"),
        klotski: load("storybook/klotski-plate.png"),
        klotski_animals: load("storybook/klotski-animals-atlas-v2.png"),
        sudoku: load("storybook/sudoku-plate.png"),
    }
}
pub(super) fn area(r: [f32; 4], k: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(r[0] * k),
        top: Val::Px(r[1] * k),
        width: Val::Px(r[2] * k),
        height: Val::Px(r[3] * k),
        ..default()
    }
}
pub(super) fn sample(
    p: &mut ChildSpawnerCommands,
    h: &Handle<Image>,
    r: [f32; 4],
    src: [f32; 4],
    k: f32,
) {
    p.spawn((
        ImageNode {
            rect: Some(Rect::new(src[0], src[1], src[2], src[3])),
            ..ImageNode::new(h.clone())
        },
        area(r, k),
    ));
}
pub(super) fn words(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    r: [f32; 4],
    text: impl Into<String>,
    size: f32,
    color: Color,
    k: f32,
) {
    p.spawn((
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(r, k)
        },
        ZIndex(3),
    ))
    .with_children(|p| {
        p.spawn((
            Text::new(text),
            TextFont {
                font: art.font.clone(),
                font_size: size * k,
                ..default()
            },
            TextColor(color),
            TextLayout::new_with_justify(JustifyText::Center),
        ));
    });
}
pub(super) fn hit(p: &mut ChildSpawnerCommands, r: [f32; 4], action: Action, k: f32) {
    p.spawn((
        Button,
        WorldInputBlocker,
        InvisibleHotspot,
        action,
        area(r, k),
        ZIndex(8),
    ));
}
fn klotski_tab(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    r: [f32; 4],
    title: &str,
    selected: bool,
    k: f32,
) {
    p.spawn((
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px(2. * k)),
            ..area(r, k)
        },
        BackgroundColor(if selected {
            Color::srgb(0.72, 0.40, 0.22)
        } else {
            Color::srgb(0.91, 0.83, 0.68)
        }),
        BorderColor(if selected {
            Color::srgb(0.98, 0.75, 0.39)
        } else {
            Color::srgb(0.51, 0.35, 0.21)
        }),
        BorderRadius::all(Val::Px(12. * k)),
        ZIndex(3),
    ))
    .with_children(|button| {
        button.spawn((
            Text::new(title),
            TextFont {
                font: art.font.clone(),
                font_size: 21. * k,
                ..default()
            },
            TextColor(if selected {
                Color::srgb(1., 0.96, 0.84)
            } else {
                Color::srgb(0.34, 0.25, 0.16)
            }),
            TextLayout::new_with_justify(JustifyText::Center),
        ));
    });
}
pub(super) fn outline(p: &mut ChildSpawnerCommands, r: [f32; 4], k: f32) {
    p.spawn((
        Node {
            border: UiRect::all(Val::Px(4. * k)),
            ..area(r, k)
        },
        BorderColor(Color::srgb(0.45, 0.60, 0.35)),
        BorderRadius::all(Val::Px(18. * k)),
        ZIndex(4),
    ));
}
pub(super) fn canvas(
    commands: &mut Commands,
    h: &Handle<Image>,
    w: f32,
    hh: f32,
    design: Vec2,
    f: impl FnOnce(&mut ChildSpawnerCommands, f32),
) {
    let k = (w / design.x).min(hh / design.y);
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
            BackgroundColor(Color::srgb(0.84, 0.85, 0.72)),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Px(design.x * k),
                height: Val::Px(design.y * k),
                flex_shrink: 0.,
                position_type: PositionType::Relative,
                ..default()
            })
            .with_children(|p| {
                p.spawn((
                    ImageNode::new(h.clone()),
                    area([0., 0., design.x, design.y], k),
                ));
                f(p, k);
            });
        });
}

fn cover_canvas(
    commands: &mut Commands,
    h: &Handle<Image>,
    w: f32,
    hh: f32,
    design: Vec2,
    f: impl FnOnce(&mut ChildSpawnerCommands, f32),
) {
    let k = (w / design.x).max(hh / design.y);
    let left = (w - design.x * k) * 0.5;
    let top = (hh - design.y * k) * 0.5;
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.03, 0.55, 0.75)),
        ))
        .with_children(|root| {
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(left),
                top: Val::Px(top),
                width: Val::Px(design.x * k),
                height: Val::Px(design.y * k),
                flex_shrink: 0.,
                ..default()
            })
            .with_children(|p| {
                p.spawn((
                    ImageNode::new(h.clone()),
                    area([0., 0., design.x, design.y], k),
                ));
                f(p, k);
            });
        });
}
pub(super) fn storybook_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    w: f32,
    h: f32,
) -> bool {
    // These three boards now use the confirmed full-screen gameplay layouts
    // in both orientations. Routing portrait through the tall storybook plate
    // had kept the actual playfield small and left the landscape layouts
    // unreachable on rotated devices.
    if matches!(
        s.mode,
        GameMode::Classic2048 | GameMode::Klotski | GameMode::Sudoku
    ) || (h > w && matches!(s.mode, GameMode::Math | GameMode::MushroomRun))
    {
        return false;
    }
    let b = &art.storybook;
    match s.mode {
        GameMode::MushroomRun => platform_book(commands, s, art, w, h),
        GameMode::CrystalGarden => restaurant_book(commands, s, art, w, h),
        GameMode::Literacy => literacy_book(commands, s, art, w, h),
        GameMode::Math => math_book(commands, s, art, w, h),
        GameMode::Classic2048 => canvas(
            commands,
            &b.classic,
            w,
            h,
            Vec2::new(941., 1672.),
            |p, k| {
                let g = &s.classic_2048;
                words(
                    p,
                    art,
                    [210., 338., 200., 65.],
                    g.score.to_string(),
                    55.,
                    INK,
                    k,
                );
                words(
                    p,
                    art,
                    [535., 338., 200., 65.],
                    g.best.to_string(),
                    55.,
                    INK,
                    k,
                );
                p.spawn((ClassicBoard, area([142., 501., 660., 660.], k)));
                for i in 0..16 {
                    let v = g.cells[i];
                    let r = [
                        145. + (i % 4) as f32 * 167.,
                        507. + (i / 4) as f32 * 167.,
                        153.,
                        153.,
                    ];
                    let source = match v {
                        0 => [145., 674., 298., 827.],
                        2 => [145., 507., 298., 660.],
                        4 => [478., 507., 631., 660.],
                        _ => [645., 507., 798., 660.],
                    };
                    sample(p, &b.classic, r, source, k);
                    if v > 0 {
                        words(
                            p,
                            art,
                            r,
                            v.to_string(),
                            if v < 100 {
                                76.
                            } else if v < 1000 {
                                64.
                            } else {
                                52.
                            },
                            INK,
                            k,
                        );
                    }
                }
                hit(p, [70., 80., 100., 110.], Action::Library, k);
                hit(p, [320., 1480., 300., 110.], Action::ClassicReset, k);
                for (i, (dx, dy)) in [(-1, 0), (0, -1), (0, 1), (1, 0)].into_iter().enumerate() {
                    hit(
                        p,
                        [145. + i as f32 * 167., 1330., 153., 120.],
                        Action::ClassicMove(dx, dy),
                        k,
                    );
                }
                if g.won || g.over {
                    sample(
                        p,
                        &b.classic,
                        [130., 1225., 680., 70.],
                        [170., 705., 280., 780.],
                        k,
                    );
                    words(
                        p,
                        art,
                        [130., 1225., 680., 70.],
                        if g.over {
                            "没有空位了，再试一次吧"
                        } else {
                            "合成 2048！继续挑战高分"
                        },
                        30.,
                        INK,
                        k,
                    );
                }
            },
        ),
        GameMode::Klotski => canvas(
            commands,
            &b.klotski,
            w,
            h,
            Vec2::new(941., 1672.),
            |p, k| {
                for (i, title) in ["三块练习", "经典布局", "60步挑战"].into_iter().enumerate()
                {
                    let r = [220. + i as f32 * 168., 282., 160., 48.];
                    klotski_tab(p, art, r, title, s.klotski.variant as usize == i, k);
                    hit(p, r, Action::KlotskiVariant(i as u8), k);
                }
                for (i, piece) in s.klotski.pieces.iter().enumerate() {
                    let r = [
                        145. + piece.x as f32 * 163.,
                        375. + piece.y as f32 * 155.,
                        piece.w as f32 * 163. - 7.,
                        piece.h as f32 * 155. - 7.,
                    ];
                    let src = klotski_animal_source(i);
                    let sprite_side = r[2].min(r[3]) * 0.94;
                    let sprite = [
                        r[0] + (r[2] - sprite_side) * 0.5,
                        r[1] + (r[3] - sprite_side) * 0.5,
                        sprite_side,
                        sprite_side,
                    ];
                    sample(
                        p,
                        &b.klotski_animals,
                        sprite,
                        [src.min.x, src.min.y, src.max.x, src.max.y],
                        k,
                    );
                    let label_box = if piece.w == 2 && piece.h == 1 {
                        [
                            r[0] + sprite_side + 5.,
                            r[1],
                            r[2] - sprite_side - 10.,
                            r[3],
                        ]
                    } else {
                        [r[0], r[1] + r[3] - 34., r[2], 30.]
                    };
                    words(p, art, label_box, piece.label, 24., INK, k);
                    hit(p, r, Action::KlotskiSelect(i), k);
                    if i == s.klotski.selected {
                        outline(p, r, k);
                    }
                }
                let best = s
                    .klotski
                    .best_move(s.klotski.variant)
                    .map(|moves| format!("最佳 {moves} 步"))
                    .unwrap_or_else(|| "尚无通关记录".to_owned());
                words(
                    p,
                    art,
                    [203., 1220., 535., 65.],
                    format!(
                        "{} · {best}",
                        if s.klotski.won {
                            "成功出阵！"
                        } else {
                            "先选棋子，再按方向移动"
                        }
                    ),
                    25.,
                    INK,
                    k,
                );
                hit(p, [45., 65., 105., 105.], Action::Library, k);
                hit(p, [400., 1298., 138., 110.], Action::KlotskiMove(0, -1), k);
                hit(p, [294., 1382., 142., 110.], Action::KlotskiMove(-1, 0), k);
                hit(p, [502., 1382., 142., 110.], Action::KlotskiMove(1, 0), k);
                hit(p, [402., 1470., 138., 110.], Action::KlotskiMove(0, 1), k);
                hit(p, [730., 1440., 120., 110.], Action::KlotskiReset, k);
            },
        ),
        GameMode::Sudoku if s.sudoku.size == 6 => sudoku_six_ui(commands, &s.sudoku, art, w, h),
        GameMode::Sudoku => canvas(
            commands,
            if s.sudoku.size == 9 {
                &b.sudoku_nine
            } else {
                &b.sudoku
            },
            w,
            h,
            Vec2::new(941., 1672.),
            |p, k| {
                let g = &s.sudoku;
                let n = g.size;
                let cell = 644. / n as f32;
                let boxn = if n == 4 { 2 } else { 3 };
                sample(
                    p,
                    &b.sudoku,
                    [149., 422., 644., 661.],
                    [163., 435., 290., 570.],
                    k,
                );
                for y in 0..n {
                    for x in 0..n {
                        let i = y * n + x;
                        let v = g.cells[i];
                        let r = [
                            149. + x as f32 * cell,
                            422. + y as f32 * 661. / n as f32,
                            cell,
                            661. / n as f32,
                        ];
                        if g.selected == Some(i) {
                            p.spawn((
                                area(r, k),
                                BackgroundColor(Color::srgba(0.5, 0.7, 0.45, 0.25)),
                            ));
                        }
                        if v > 0 {
                            words(
                                p,
                                art,
                                r,
                                v.to_string(),
                                if n == 4 { 78. } else { 43. },
                                if g.is_given(i) { INK } else { TEAL },
                                k,
                            );
                        } else if g.notes[i] != 0 {
                            let mini = if n == 4 { 2 } else { 3 };
                            for candidate in 1..=n {
                                if g.notes[i] & (1 << (candidate - 1)) == 0 {
                                    continue;
                                }
                                let mini_col = (candidate - 1) % mini;
                                let mini_row = (candidate - 1) / mini;
                                let mini_w = r[2] / mini as f32;
                                let mini_h = r[3] / mini as f32;
                                words(
                                    p,
                                    art,
                                    [
                                        r[0] + mini_col as f32 * mini_w,
                                        r[1] + mini_row as f32 * mini_h,
                                        mini_w,
                                        mini_h,
                                    ],
                                    candidate.to_string(),
                                    if n == 4 { 23. } else { 18. },
                                    Color::srgb_u8(91, 116, 124),
                                    k,
                                );
                            }
                        }
                        hit(p, r, Action::SudokuSelect(i), k);
                    }
                }
                for i in 0..=n {
                    let thick = if i % boxn == 0 { 4. } else { 1.5 };
                    p.spawn((
                        area([149. + i as f32 * cell, 422., thick, 661.], k),
                        BackgroundColor(Color::srgb(0.50, 0.43, 0.32)),
                    ));
                    p.spawn((
                        area([149., 422. + i as f32 * 661. / n as f32, 644., thick], k),
                        BackgroundColor(Color::srgb(0.50, 0.43, 0.32)),
                    ));
                }
                words(
                    p,
                    art,
                    [211., 1145., 518., 68.],
                    g.progress_label(),
                    30.,
                    INK,
                    k,
                );
                hit(p, [43., 80., 102., 110.], Action::Library, k);
                let scale = 941. / 720.;
                let strip_y = if n == 4 { 0. } else { 88. };
                sample(
                    p,
                    &b.sudoku_controls,
                    [111. * scale, 202. * scale, 500. * scale, 88. * scale],
                    [0., strip_y, 500., strip_y + 88.],
                    k,
                );
                sudoku_mode_hits(p, k * scale);
                if n == 4 {
                    for i in 0..4 {
                        hit(
                            p,
                            [177. + i as f32 * 151., 1240., 130., 135.],
                            Action::SudokuDigit((i + 1) as u8),
                            k,
                        );
                    }
                } else {
                    for i in 0..9 {
                        let r = if i < 5 {
                            [171. + i as f32 * 124., 1227., 110., 80.]
                        } else {
                            [224. + (i - 5) as f32 * 126., 1315., 110., 80.]
                        };
                        hit(p, r, Action::SudokuDigit((i + 1) as u8), k);
                    }
                }
                hit(p, [42., 1415., 185., 110.], Action::SudokuClear, k);
                p.spawn((
                    Node {
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(Val::Px(2. * k)),
                        ..area([150., 1545., 190., 70.], k)
                    },
                    BackgroundColor(Color::srgb(0.91, 0.83, 0.68)),
                    BorderColor(Color::srgb(0.51, 0.35, 0.21)),
                    BorderRadius::all(Val::Px(14. * k)),
                    ZIndex(3),
                ));
                words(
                    p,
                    art,
                    [150., 1545., 190., 70.],
                    if g.note_mode { "笔记✓" } else { "笔记" },
                    26.,
                    TEAL,
                    k,
                );
                hit(p, [150., 1545., 190., 70.], Action::SudokuToggleNotes, k);
                hit(p, [470., 1415., 170., 110.], Action::SudokuHint, k);
                hit(p, [685., 1415., 185., 110.], Action::SudokuNew, k);
                hit(p, [375., 1545., 190., 70.], Action::SudokuReset, k);
            },
        ),
        _ => return false,
    }
    true
}

fn sudoku_mode_hits(p: &mut ChildSpawnerCommands, k: f32) {
    for (i, size) in [4, 6, 9].into_iter().enumerate() {
        hit(
            p,
            [117. + i as f32 * 164., 211., 158., 66.],
            Action::SudokuSize(size),
            k,
        );
    }
}

#[derive(Component)]
pub(super) struct SudokuClockText;

fn sudoku_six_ui(commands: &mut Commands, game: &SudokuGame, art: &Art, w: f32, h: f32) {
    const X: [f32; 7] = [114., 196., 279., 362., 444., 526., 609.];
    const Y: [f32; 7] = [323., 408., 493., 578., 662., 747., 832.];
    let b = &art.storybook;
    canvas(
        commands,
        &b.sudoku_six,
        w,
        h,
        Vec2::new(720., 1280.),
        |p, k| {
            if game.difficulty == SudokuDifficulty::Advanced {
                sample(
                    p,
                    &b.sudoku_controls,
                    [139., 882., 207., 52.],
                    [0., 176., 207., 228.],
                    k,
                );
            }
            let (box_rows, box_cols) = SudokuGame::box_dimensions(6);
            for row in 0..6 {
                for col in 0..6 {
                    let i = row * 6 + col;
                    let rect = [X[col], Y[row], X[col + 1] - X[col], Y[row + 1] - Y[row]];
                    let selected = game.selected == Some(i);
                    let related = game.selected.is_some_and(|index| {
                        let (r, c) = (index / 6, index % 6);
                        row == r
                            || col == c
                            || (row / box_rows == r / box_rows && col / box_cols == c / box_cols)
                    });
                    let fill = if selected {
                        Some(Color::srgb_u8(170, 203, 135))
                    } else if related {
                        Some(Color::srgb_u8(229, 234, 208))
                    } else {
                        None
                    };
                    if let Some(fill) = fill {
                        // Inset the highlight by half the neighboring line width.
                        let left = if col % box_cols == 0 { 3. } else { 1. };
                        let right = if (col + 1) % box_cols == 0 { 2. } else { 0. };
                        let top = if row % box_rows == 0 { 3. } else { 1. };
                        let bottom = if (row + 1) % box_rows == 0 { 2. } else { 0. };
                        p.spawn((
                            area(
                                [
                                    rect[0] + left,
                                    rect[1] + top,
                                    rect[2] - left - right,
                                    rect[3] - top - bottom,
                                ],
                                k,
                            ),
                            BackgroundColor(fill),
                        ));
                    }
                    let value = game.cells[i];
                    if value != 0 {
                        let ink = if game.is_given(i) {
                            Color::srgb_u8(38, 59, 64)
                        } else {
                            TEAL
                        };
                        words(p, art, rect, value.to_string(), 42., ink, k);
                    } else if game.notes[i] != 0 {
                        let mut candidates = Vec::new();
                        for candidate in 1..=6u8 {
                            if game.notes[i] & (1 << (candidate - 1)) != 0 {
                                candidates.push(candidate.to_string());
                            }
                        }
                        words(
                            p,
                            art,
                            rect,
                            candidates.join(" "),
                            15.,
                            Color::srgb_u8(91, 116, 124),
                            k,
                        );
                    }
                    hit(p, rect, Action::SudokuSelect(i), k);
                }
            }
            p.spawn(Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..area([355., 884., 226., 51.], k)
            })
            .with_children(|p| {
                p.spawn((
                    SudokuClockText,
                    Text::new(game.clock_label()),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 25. * k,
                        ..default()
                    },
                    TextColor(Color::srgb_u8(83, 51, 21)),
                ));
            });
            words(
                p,
                art,
                [139., 938., 442., 44.],
                game.progress_label(),
                22.,
                Color::srgb_u8(255, 240, 204),
                k,
            );
            sudoku_mode_hits(p, k);
            hit(p, [31., 60., 82., 85.], Action::Library, k);
            hit(
                p,
                [141., 884., 97., 51.],
                Action::SudokuDifficulty(SudokuDifficulty::Medium),
                k,
            );
            hit(
                p,
                [246., 884., 97., 51.],
                Action::SudokuDifficulty(SudokuDifficulty::Advanced),
                k,
            );
            for digit in 1..=6 {
                let x = 141. + f32::from(digit - 1) * 74.;
                hit(p, [x, 984., 69., 72.], Action::SudokuDigit(digit), k);
            }
            hit(p, [40., 1081., 145., 81.], Action::SudokuClear, k);
            hit(p, [370., 1081., 145., 81.], Action::SudokuHint, k);
            hit(p, [535., 1081., 145., 81.], Action::SudokuNew, k);
            p.spawn((
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(2. * k)),
                    ..area([80., 1183., 175., 52.], k)
                },
                BackgroundColor(Color::srgb(0.91, 0.83, 0.68)),
                BorderColor(Color::srgb(0.51, 0.35, 0.21)),
                BorderRadius::all(Val::Px(12. * k)),
                ZIndex(3),
            ));
            words(
                p,
                art,
                [80., 1183., 175., 52.],
                if game.note_mode {
                    "笔记✓"
                } else {
                    "笔记"
                },
                21.,
                TEAL,
                k,
            );
            hit(p, [80., 1183., 175., 52.], Action::SudokuToggleNotes, k);
            hit(p, [289., 1183., 143., 52.], Action::SudokuReset, k);
        },
    );
}

fn paper(p: &mut ChildSpawnerCommands, art: &Art, r: [f32; 4], k: f32) {
    sample(
        p,
        &art.storybook.literacy_lesson,
        r,
        [340., 270., 700., 600.],
        k,
    );
}
fn book_key(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    r: [f32; 4],
    text: impl Into<String>,
    action: Action,
    k: f32,
) {
    sample(
        p,
        &art.storybook.literacy_lesson,
        r,
        [1175., 313., 1420., 492.],
        k,
    );
    words(p, art, r, text, 34., INK, k);
    hit(p, r, action, k);
}
fn literacy_book(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    let b = &art.storybook;
    let g = &s.literacy;
    if g.map {
        if h > w {
            cover_canvas(
                commands,
                &b.literacy_map_portrait,
                w,
                h,
                Vec2::new(941., 1672.),
                |p, k| {
                    for (i, r) in [
                        [247., 342., 447., 174.],
                        [250., 753., 442., 174.],
                        [250., 1090., 442., 178.],
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        hit(p, r, Action::LiteracyStart(i), k);
                        if g.progress.completed[i] {
                            words(
                                p,
                                art,
                                [r[0] + 125., r[1] + 115., 205., 48.],
                                "✓ 已完成",
                                26.,
                                TEAL,
                                k,
                            );
                        }
                    }
                    hit(p, [485., 59., 203., 92.], Action::Help, k);
                    hit(p, [701., 59., 204., 92.], Action::Library, k);

                    // Replace the proposal's sample progress markers with the real save state.
                    for (i, x) in [237., 306., 375.].into_iter().enumerate() {
                        p.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px((x - 22.) * k),
                                top: Val::Px(1574. * k),
                                width: Val::Px(44. * k),
                                height: Val::Px(44. * k),
                                border: UiRect::all(Val::Px(4. * k)),
                                ..default()
                            },
                            BackgroundColor(if g.progress.completed[i] {
                                Color::srgb(0.28, 0.67, 0.22)
                            } else {
                                Color::srgb(0.98, 0.88, 0.68)
                            }),
                            BorderColor(Color::srgb(0.73, 0.48, 0.22)),
                            BorderRadius::all(Val::Percent(50.)),
                            ZIndex(4),
                        ));
                        if g.progress.completed[i] {
                            words(
                                p,
                                art,
                                [x - 20., 1573., 40., 42.],
                                "✓",
                                27.,
                                Color::WHITE,
                                k,
                            );
                        }
                    }
                },
            );
            return;
        }
        canvas(
            commands,
            &b.literacy_map,
            w,
            h,
            Vec2::new(1672., 941.),
            |p, k| {
                words(
                    p,
                    art,
                    [680., 63., 310., 61.],
                    format!(
                        "已完成 {}/3",
                        g.progress.completed.iter().filter(|&&v| v).count()
                    ),
                    36.,
                    INK,
                    k,
                );
                for (i, r) in [
                    [130., 185., 460., 430.],
                    [610., 190., 530., 480.],
                    [1160., 250., 460., 400.],
                ]
                .into_iter()
                .enumerate()
                {
                    hit(p, r, Action::LiteracyStart(i), k);
                    if g.progress.completed[i] {
                        words(
                            p,
                            art,
                            [r[0] + 100., r[1] + 30., 230., 60.],
                            "✓ 已完成",
                            32.,
                            TEAL,
                            k,
                        );
                    }
                }
                hit(p, [1220., 60., 198., 70.], Action::Help, k);
                hit(p, [1430., 60., 200., 70.], Action::Library, k);
            },
        );
        return;
    }
    if g.stage == 2 && w <= 1300. && h <= 1300. {
        let portrait = h > w;
        let (grid, clue, controls) = if portrait {
            (
                [40., 290., w - 80., h - 590.],
                [22., 92., w - 44., 132.],
                [18., h - 80., w - 36., 56.],
            )
        } else {
            (
                [w * 0.38, 94., w * 0.57, h - 150.],
                [28., 94., w * 0.30, h - 150.],
                [w * 0.38, h - 50., w * 0.57, 42.],
            )
        };
        commands
            .spawn((
                UiRoot,
                Node {
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.10, 0.48, 0.65)),
            ))
            .with_children(|root| {
                root.spawn((
                    ImageNode::new(b.literacy_sea.clone()),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        right: Val::Px(0.),
                        top: Val::Px(0.),
                        bottom: Val::Px(0.),
                        ..default()
                    },
                    ZIndex(-1),
                ));
                root.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(if portrait { 14. } else { 18. }),
                    right: Val::Px(if portrait { 14. } else { 18. }),
                    top: Val::Px(64.),
                    bottom: Val::Px(if portrait { 14. } else { 12. }),
                    border: UiRect::all(Val::Px(2.)),
                    ..default()
                })
                .insert((
                    BackgroundColor(Color::srgb(0.98, 0.95, 0.86)),
                    BorderColor(Color::srgb(0.55, 0.72, 0.63)),
                    BorderRadius::all(Val::Px(22.)),
                ));
                root.spawn(Node {
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                })
                .with_children(|p| {
                    let title = if portrait {
                        [126., 10., w - 246., 48.]
                    } else {
                        [142., 8., w - 284., 52.]
                    };
                    words(
                        p,
                        art,
                        title,
                        format!(
                            "{} · 第 {}/4 个字",
                            crate::literacy::UNITS[g.unit],
                            g.card + 1
                        ),
                        if portrait { 22. } else { 26. },
                        INK,
                        1.,
                    );
                    let map = [12., 12., 102., 42.];
                    p.spawn((
                        Node {
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..area(map, 1.)
                        },
                        BackgroundColor(Color::srgb(0.93, 0.84, 0.66)),
                        BorderRadius::all(Val::Px(14.)),
                    ));
                    words(p, art, map, "学习地图", 18., INK, 1.);
                    hit(p, map, Action::LiteracyMap, 1.);
                    let library = [w - 108., 12., 96., 42.];
                    p.spawn((
                        Node {
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..area(library, 1.)
                        },
                        BackgroundColor(Color::srgb(0.25, 0.54, 0.39)),
                        BorderRadius::all(Val::Px(14.)),
                    ));
                    words(p, art, library, "游戏库", 18., Color::WHITE, 1.);
                    hit(p, library, Action::Library, 1.);
                    p.spawn((
                        Node {
                            border: UiRect::all(Val::Px(2.)),
                            ..area(clue, 1.)
                        },
                        BackgroundColor(Color::srgba(1., 0.98, 0.89, 0.96)),
                        BorderColor(Color::srgb(0.75, 0.61, 0.39)),
                        BorderRadius::all(Val::Px(14.)),
                    ));
                    let picture = if portrait {
                        [clue[0] + 10., clue[1] + 10., 108., 108.]
                    } else {
                        [clue[0] + 10., clue[1] + 10., 210., 210.]
                    };
                    sample(
                        p,
                        &b.literacy_words,
                        picture,
                        [
                            ((g.word_index() % 4) as f32) * 362.,
                            ((g.word_index() / 4) as f32) * 362.,
                            ((g.word_index() % 4) as f32) * 362. + 362.,
                            ((g.word_index() / 4) as f32) * 362. + 362.,
                        ],
                        1.,
                    );
                    words(
                        p,
                        art,
                        if portrait {
                            [clue[0] + 130., clue[1] + 16., clue[2] - 146., 96.]
                        } else {
                            [clue[0] + 12., clue[1] + 228., clue[2] - 24., 70.]
                        },
                        format!("{}  {}", g.word().character, g.word().pinyin),
                        if portrait { 24. } else { 30. },
                        INK,
                        1.,
                    );
                    p.spawn((
                        Node {
                            border: UiRect::all(Val::Px(3.)),
                            ..area(grid, 1.)
                        },
                        BackgroundColor(Color::srgb(0.97, 0.92, 0.79)),
                        BorderColor(Color::srgb(0.73, 0.59, 0.38)),
                        BorderRadius::all(Val::Px(18.)),
                    ));
                    for fraction in [0.25, 0.50, 0.75] {
                        p.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(grid[0] + grid[2] * fraction),
                                top: Val::Px(grid[1]),
                                width: Val::Px(if fraction == 0.50 { 2. } else { 1. }),
                                height: Val::Px(grid[3]),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(
                                0.77,
                                0.59,
                                0.36,
                                if fraction == 0.50 { 0.58 } else { 0.30 },
                            )),
                        ));
                        p.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(grid[0]),
                                top: Val::Px(grid[1] + grid[3] * fraction),
                                width: Val::Px(grid[2]),
                                height: Val::Px(if fraction == 0.50 { 2. } else { 1. }),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(
                                0.77,
                                0.59,
                                0.36,
                                if fraction == 0.50 { 0.58 } else { 0.30 },
                            )),
                        ));
                    }
                    words(
                        p,
                        art,
                        grid,
                        g.word().character,
                        (grid[3] * 0.70).min(260.),
                        Color::srgb_u8(207, 197, 174),
                        1.,
                    );
                    let mut previous: Option<Vec2> = None;
                    for point in &g.trace_points {
                        let current =
                            Vec2::new(grid[0] + point.x * grid[2], grid[1] + point.y * grid[3]);
                        if let Some(start) = previous {
                            let delta = current - start;
                            let length = delta.length();
                            if length > 0.1 {
                                let mid = (start + current) * 0.5;
                                p.spawn((
                                    area([mid.x - length * 0.5, mid.y - 5., length, 10.], 1.),
                                    BackgroundColor(TEAL),
                                    BorderRadius::all(Val::Percent(50.)),
                                    Transform::from_rotation(Quat::from_rotation_z(
                                        delta.y.atan2(delta.x),
                                    )),
                                ));
                            }
                        } else {
                            p.spawn((
                                area([current.x - 5., current.y - 5., 10., 10.], 1.),
                                BackgroundColor(TEAL),
                                BorderRadius::all(Val::Percent(50.)),
                            ));
                        }
                        previous = Some(current);
                    }
                    let clear = [controls[0], controls[1], controls[2] * 0.45, controls[3]];
                    let next = [
                        controls[0] + controls[2] * 0.52,
                        controls[1],
                        controls[2] * 0.48,
                        controls[3],
                    ];
                    p.spawn((
                        Node {
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..area(clear, 1.)
                        },
                        BackgroundColor(Color::srgb(0.96, 0.88, 0.68)),
                        BorderRadius::all(Val::Px(12.)),
                    ));
                    hit(p, clear, Action::LiteracyTraceClear, 1.);
                    p.spawn((
                        Node {
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..area(next, 1.)
                        },
                        BackgroundColor(Color::srgb(0.27, 0.56, 0.38)),
                        BorderRadius::all(Val::Px(12.)),
                    ));
                    hit(p, next, Action::LiteracyNext, 1.);
                    words(p, art, clear, "重写", 22., INK, 1.);
                    words(p, art, next, "下一步 →", 22., Color::WHITE, 1.);
                });
            });
        return;
    }
    canvas(
        commands,
        &b.literacy_lesson,
        w,
        h,
        Vec2::new(1672., 941.),
        |p, k| {
            words(
                p,
                art,
                [590., 27., 505., 65.],
                format!(
                    "{} · 第 {}/4 个字",
                    crate::literacy::UNITS[g.unit],
                    g.card + 1
                ),
                38.,
                INK,
                k,
            );
            hit(p, [40., 25., 230., 65.], Action::LiteracyMap, k);
            hit(p, [1240., 25., 185., 65.], Action::Help, k);
            hit(p, [1440., 25., 190., 65.], Action::Library, k);
            words(
                p,
                art,
                [1240., 795., 180., 65.],
                if g.finished {
                    "返回地图"
                } else {
                    "下一步"
                },
                if g.finished { 38. } else { 44. },
                Color::WHITE,
                k,
            );
            for (i, (x, name)) in [
                (356., "认识汉字"),
                (610., "看图选字"),
                (888., "描摹写字"),
                (1150., "组词填空"),
            ]
            .into_iter()
            .enumerate()
            {
                let r = [x, 159., if i == 1 { 214. } else { 199. }, 53.];
                if i == g.stage {
                    outline(p, r, k);
                }
                words(
                    p,
                    art,
                    r,
                    name,
                    30.,
                    if i == g.stage { TEAL } else { INK },
                    k,
                );
            }
            let index = g.word_index();
            let x = (index % 4) as f32 * 362.;
            let y = (index / 4) as f32 * 362.;
            sample(
                p,
                &b.literacy_words,
                [280., 239., 548., 570.],
                [x, y, x + 362., y + 362.],
                k,
            );
            let word = g.word();
            if g.finished {
                paper(p, art, [890., 240., 548., 530.], k);
                words(
                    p,
                    art,
                    [900., 290., 520., 90.],
                    "这座小岛学完啦！",
                    46.,
                    TEAL,
                    k,
                );
                words(
                    p,
                    art,
                    [915., 410., 500., 160.],
                    format!(
                        "{}\n已收集 {} XP",
                        crate::literacy::UNITS[g.unit],
                        g.progress.xp
                    ),
                    38.,
                    INK,
                    k,
                );
                words(
                    p,
                    art,
                    [945., 610., 440., 95.],
                    "每天学一点，明天再来玩",
                    30.,
                    TEAL,
                    k,
                );
                hit(p, [1215., 779., 280., 90.], Action::LiteracyMap, k);
                return;
            }
            if g.stage == 0 {
                paper(p, art, [890., 240., 548., 530.], k);
                words(p, art, [940., 260., 450., 75.], word.pinyin, 52., TEAL, k);
                words(
                    p,
                    art,
                    [950., 340., 430., 200.],
                    word.character,
                    170.,
                    INK,
                    k,
                );
                words(p, art, [920., 545., 500., 100.], word.meaning, 36., INK, k);
                words(
                    p,
                    art,
                    [920., 650., 500., 65.],
                    format!("一起读：{}", word.phrase),
                    36.,
                    TEAL,
                    k,
                );
                #[cfg(target_os = "macos")]
                {
                    hit(p, [280., 239., 548., 570.], Action::LiteracySpeak, k);
                }
            } else {
                let prompt = match g.stage {
                    1 => "看看图片，选出对应的汉字".to_owned(),
                    2 => "沿着浅色字形描一遍".to_owned(),
                    _ => word.blank.to_owned(),
                };
                words(p, art, [896., 239., 540., 64.], prompt, 40., INK, k);
                if g.stage == 2 {
                    p.spawn((
                        Node {
                            border: UiRect::all(Val::Px(3. * k)),
                            ..area([936., 307., 460., 358.], k)
                        },
                        BackgroundColor(Color::srgb(0.97, 0.92, 0.79)),
                        BorderColor(Color::srgb(0.73, 0.59, 0.38)),
                        BorderRadius::all(Val::Px(20. * k)),
                        ZIndex(1),
                    ));
                    words(
                        p,
                        art,
                        [936., 307., 460., 358.],
                        word.character,
                        252.,
                        Color::srgb_u8(207, 197, 174),
                        k,
                    );
                    let mut previous: Option<Vec2> = None;
                    for point in &g.trace_points {
                        let current = Vec2::new(936. + point.x * 460., 307. + point.y * 358.);
                        if let Some(start) = previous {
                            let delta: Vec2 = current - start;
                            let length = delta.length();
                            if length > 0.1 {
                                let midpoint = (start + current) * 0.5;
                                p.spawn((
                                    area(
                                        [midpoint.x - length * 0.5, midpoint.y - 6., length, 12.],
                                        k,
                                    ),
                                    BackgroundColor(Color::srgb(0.06, 0.39, 0.36)),
                                    BorderRadius::all(Val::Percent(50.)),
                                    Transform::from_rotation(Quat::from_rotation_z(
                                        delta.y.atan2(delta.x),
                                    )),
                                    ZIndex(6),
                                ));
                            }
                        } else {
                            p.spawn((
                                area([current.x - 6., current.y - 6., 12., 12.], k),
                                BackgroundColor(Color::srgb(0.06, 0.39, 0.36)),
                                BorderRadius::all(Val::Percent(50.)),
                                ZIndex(6),
                            ));
                        }
                        previous = Some(current);
                    }
                    words(p, art, [930., 686., 145., 52.], "重写", 25., INK, k);
                    hit(p, [930., 686., 145., 52.], Action::LiteracyTraceClear, k);
                } else {
                    for (i, index) in g.options().into_iter().enumerate() {
                        let r = [
                            900. + (i % 2) as f32 * 275.,
                            313. + (i / 2) as f32 * 193.,
                            254.,
                            177.,
                        ];
                        if g.selected == Some(index) {
                            let color = if g.correct {
                                TEAL
                            } else {
                                Color::srgb(0.72, 0.3, 0.22)
                            };
                            p.spawn((
                                Node {
                                    border: UiRect::all(Val::Px(3. * k)),
                                    ..area(r, k)
                                },
                                BackgroundColor(if g.correct {
                                    Color::srgba(0.55, 0.78, 0.30, 0.2)
                                } else {
                                    Color::srgba(0.9, 0.5, 0.35, 0.15)
                                }),
                                BorderColor(color),
                                BorderRadius::all(Val::Px(25. * k)),
                            ));
                            if g.correct {
                                p.spawn((
                                    area([r[0] + r[2] - 52., r[1] + 13., 38., 38.], k),
                                    BackgroundColor(TEAL),
                                    BorderRadius::all(Val::Percent(50.)),
                                ));
                                words(
                                    p,
                                    art,
                                    [r[0] + r[2] - 52., r[1] + 13., 38., 38.],
                                    "✓",
                                    27.,
                                    Color::WHITE,
                                    k,
                                );
                            }
                        }
                        words(
                            p,
                            art,
                            r,
                            crate::literacy::WORDS[index].character,
                            120.,
                            if g.selected == Some(index) && g.correct {
                                TEAL
                            } else {
                                INK
                            },
                            k,
                        );
                        hit(p, r, Action::LiteracySelect(index), k);
                    }
                }
            }
            let feedback = if g.checked {
                if g.correct {
                    format!("答对啦！「{}」{}", word.character, word.meaning)
                } else {
                    "再看看图片，换一个试试吧".into()
                }
            } else if g.reviewing {
                "温习一下，再试一次吧".into()
            } else {
                "不计时，慢慢想也没关系".into()
            };
            if g.stage == 2 {
                words(
                    p,
                    art,
                    [1080., 686., 320., 52.],
                    if g.trace_complete() {
                        "描摹完成！可以下一步"
                    } else {
                        "按住并沿字形拖动"
                    },
                    26.,
                    TEAL,
                    k,
                );
            } else {
                words(
                    p,
                    art,
                    [966., 699., 458., 68.],
                    feedback,
                    28.,
                    if g.checked && !g.correct {
                        Color::srgb(0.65, 0.3, 0.2)
                    } else {
                        TEAL
                    },
                    k,
                );
            }
            if g.stage == 0 || g.checked || (g.stage == 2 && g.trace_complete()) {
                hit(p, [1215., 779., 280., 90.], Action::LiteracyNext, k);
            } else {
                p.spawn((
                    area([1215., 779., 280., 90.], k),
                    BackgroundColor(Color::srgba(1., 1., 1., 0.3)),
                ));
                hit(p, [1215., 779., 280., 90.], Action::LiteracyNext, k);
            }
        },
    );
}
fn math_book(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    let b = &art.storybook;
    let g = &s.math;
    canvas(
        commands,
        if g.choosing_level {
            &b.math_map
        } else {
            &b.math
        },
        w,
        h,
        Vec2::new(1672., 941.),
        |p, k| {
            words(
                p,
                art,
                [725., 34., 305., 75.],
                if g.choosing_level {
                    "数学学习地图".into()
                } else {
                    format!("{} · {}/8题", crate::math::LEVELS[g.level], g.index + 1)
                },
                36.,
                INK,
                k,
            );
            hit(p, [1140., 45., 240., 70.], Action::MathLevels, k);
            hit(p, [1410., 45., 220., 70.], Action::Library, k);
            if g.choosing_level {
                words(p, art, [345., 210., 450., 75.], "从这里开始", 42., INK, k);
                words(
                    p,
                    art,
                    [945., 230., 470., 75.],
                    "准备好挑战了吗？",
                    42.,
                    INK,
                    k,
                );
                for i in 0..5 {
                    let r = if i < 3 {
                        [355., 300. + i as f32 * 140., 420., 118.]
                    } else {
                        [960., 360. + (i - 3) as f32 * 170., 440., 130.]
                    };
                    book_key(
                        p,
                        art,
                        r,
                        format!("{} · 已完成 {}/8", crate::math::LEVELS[i], g.stars[i]),
                        Action::MathLevel(i),
                        k,
                    );
                }
                words(
                    p,
                    art,
                    [355., 732., 235., 111.],
                    "选择难度，\n慢慢练习吧",
                    29.,
                    INK,
                    k,
                );
                hit(p, [920., 786., 282., 106.], Action::MathResume, k);
                hit(p, [1250., 786., 340., 106.], Action::MathResume, k);
                return;
            }
            let q = g.question();
            words(p, art, [920., 203., 515., 106.], q.prompt, 34., INK, k);
            if g.level == 0 && g.index == 0 {
                sample(
                    p,
                    &b.math_atlas,
                    [315., 214., 523., 496.],
                    [315., 214., 838., 710.],
                    k,
                );
            } else {
                words(
                    p,
                    art,
                    [360., 240., 440., 160.],
                    format!("{} · 第{}题", crate::math::LEVELS[g.level], g.index + 1),
                    44.,
                    TEAL,
                    k,
                );
                words(
                    p,
                    art,
                    [355., 420., 450., 150.],
                    if g.solved {
                        q.explanation
                    } else if g.hinted {
                        q.hint
                    } else {
                        "读一读题目，\n用自己的方法算一算。"
                    },
                    36.,
                    INK,
                    k,
                );
            }
            if s.math_tools {
                paper(p, art, [330., 210., 510., 500.], k);
                words(
                    p,
                    art,
                    [365., 225., 435., 65.],
                    format!("摆一摆：已放 {} 个", g.placed),
                    36.,
                    TEAL,
                    k,
                );
                for i in 0..g.placed.min(30) {
                    let x = 380. + (i % 6) as f32 * 65.;
                    let y = 310. + (i / 6) as f32 * 42.;
                    p.spawn((
                        area([x, y, 30., 30.], k),
                        BackgroundColor(Color::srgb(0.86, 0.61, 0.28)),
                        BorderRadius::all(Val::Percent(50.)),
                    ));
                }
                for (i, (t, d)) in [("−1", -1), ("+1", 1), ("+10", 10)].into_iter().enumerate() {
                    book_key(
                        p,
                        art,
                        [355. + i as f32 * 150., 560., 135., 65.],
                        t,
                        Action::MathPlace(d),
                        k,
                    );
                }
                book_key(
                    p,
                    art,
                    [410., 630., 350., 65.],
                    "检查数量",
                    Action::MathCheck,
                    k,
                );
            }
            hit(p, [60., 650., 260., 260.], Action::MathTools, k);
            book_key(
                p,
                art,
                [350., 860., 260., 58.],
                if s.math_tools {
                    "收起实物"
                } else {
                    "摆实物"
                },
                Action::MathTools,
                k,
            );
            for (i, value) in g.choices().into_iter().enumerate() {
                let r = [
                    920. + (i % 2) as f32 * 255.,
                    323. + (i / 2) as f32 * 186.,
                    238.,
                    170.,
                ];
                words(
                    p,
                    art,
                    r,
                    value.to_string(),
                    110.,
                    if g.solved && value == q.answer {
                        TEAL
                    } else {
                        INK
                    },
                    k,
                );
                hit(p, r, Action::MathAnswer(value), k);
                if (g.solved && value == q.answer) || g.wrong == Some(value) {
                    outline(p, r, k);
                }
            }
            words(
                p,
                art,
                if g.hinted {
                    // Keep the long hint inside the speech bubble's leaf-free
                    // text area instead of running under its right decoration.
                    [392.5, 732., 160., 111.]
                } else {
                    [355., 732., 235., 111.]
                },
                if g.solved {
                    "答对啦！\n继续出发吧"
                } else if g.hinted {
                    q.hint
                } else if g.wrong.is_some() {
                    "再想一想，\n你可以的"
                } else {
                    "开动脑筋，\n一起数一数"
                },
                if g.hinted { 20. } else { 29. },
                INK,
                k,
            );
            hit(p, [920., 786., 282., 106.], Action::MathHint, k);
            if g.solved {
                hit(p, [1250., 786., 340., 106.], Action::MathNext, k);
            } else {
                p.spawn((
                    area([1250., 786., 340., 106.], k),
                    BackgroundColor(Color::srgba(1., 1., 1., 0.3)),
                ));
            }
        },
    );
}
fn piano_book(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    let b = &art.storybook;
    let g = &s.piano;
    canvas(commands, &b.piano, w, h, Vec2::new(1672., 941.), |p, k| {
        words(
            p,
            art,
            [690., 35., 430., 60.],
            format!(
                "第{}个音符 · {}连击",
                g.step % PIANO_NOTES.len() + 1,
                g.combo
            ),
            36.,
            INK,
            k,
        );
        words(
            p,
            art,
            [800., 114., 210., 40.],
            format!("得分 {}", g.score),
            28.,
            INK,
            k,
        );
        words(p, art, [1460., 55., 150., 70.], "游戏库", 38., INK, k);
        hit(p, [1400., 48., 220., 80.], Action::Library, k);
        words(p, art, [580., 838., 560., 68.], &g.feedback, 28., INK, k);
        let note = g.target();
        p.spawn(Node {
            overflow: Overflow::clip(),
            ..area([337., 209., 1100., 391.], k)
        })
        .with_children(|stage| {
            stage
                .spawn((
                    PianoNote,
                    Button,
                    Action::PianoKey(note),
                    Node {
                        left: Val::Percent(note as f32 * 100. / 7. + 1.2),
                        top: Val::Percent(8. + g.fall / 3.2 * 66.),
                        width: Val::Percent(100. / 7. - 2.4),
                        height: Val::Px(80. * k),
                        position_type: PositionType::Absolute,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.62, 0.85, 0.54)),
                    BorderRadius::all(Val::Px(18. * k)),
                ))
                .with_children(|n| {
                    words(
                        n,
                        art,
                        [0., 0., 138., 80.],
                        ["C", "D", "E", "F", "G", "A", "B"][note],
                        50.,
                        INK,
                        k,
                    )
                });
        });
        for key in 0..7 {
            let r = [300. + key as f32 * 162., 636., 158., 185.];
            hit(p, r, Action::PianoKey(key), k);
            if key == note || (g.last_key == Some(key) && g.flash > 0.) {
                outline(p, r, k);
            }
        }
        book_key(
            p,
            art,
            [1190., 48., 175., 75.],
            "重来",
            Action::PianoReset,
            k,
        );
    });
}

fn actor(p: &mut ChildSpawnerCommands, art: &Art, index: usize, r: [f32; 4], k: f32, flip: bool) {
    // The atlas uses equal square cells with generous transparent gutters.
    let side = 443.5;
    let x = (index % 4) as f32 * side;
    let y = (index / 4) as f32 * side;
    p.spawn((
        ImageNode {
            rect: Some(Rect::new(x, y, x + side, y + side)),
            flip_x: flip,
            ..ImageNode::new(art.storybook.actors.clone())
        },
        area(r, k),
    ));
}
fn platform_phone_landscape(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    let g = &s.platform;
    let sx = w / 960.;
    let sy = h / 444.;
    let hud_h = 58. * sy;
    let stage_top = 68. * sy;
    let stage_h = (h - stage_top).max(1.);
    let actor_size = (stage_h * 0.22).clamp(54. * sy, 76. * sy);
    let crop_h = 1672. / (w / h);
    let crop_top = (941. - crop_h) * 0.5;
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.24, 0.62, 0.84)),
        ))
        .with_children(|root| {
            let mut background = ImageNode::new(art.mushroom_backdrop.clone());
            background.image_mode = NodeImageMode::Stretch;
            background.rect = Some(Rect::new(0., crop_top, 1672., crop_top + crop_h));
            root.spawn((
                background,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.),
                    right: Val::Px(0.),
                    top: Val::Px(0.),
                    bottom: Val::Px(0.),
                    ..default()
                },
                ZIndex(-1),
            ));

            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(14. * sx),
                    right: Val::Px(14. * sx),
                    top: Val::Px(8. * sy),
                    height: Val::Px(hud_h),
                    padding: UiRect::horizontal(Val::Px(14. * sx)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10. * sx),
                    border: UiRect::all(Val::Px(2. * sy)),
                    ..row()
                },
                BackgroundColor(Color::srgba(0.015, 0.24, 0.17, 0.96)),
                BorderColor(Color::srgb(0.52, 0.78, 0.30)),
                BorderRadius::all(Val::Px(24. * sy)),
                ZIndex(5),
            ))
            .with_children(|hud| {
                label(hud, art, "🍄 蘑菇跳跳岛", 24. * sy, Color::WHITE);
                label(hud, art, "关卡 1", 18. * sy, Color::srgb(1., 0.92, 0.56));
                label(
                    hud,
                    art,
                    format!("🪙 金币 {}", g.coins),
                    18. * sy,
                    Color::WHITE,
                );
                label(
                    hud,
                    art,
                    format!("♥ 爱心 {}", g.lives),
                    18. * sy,
                    Color::srgb(1., 0.72, 0.72),
                );
                phone_hud_action(
                    hud,
                    art,
                    "⟳ 重来",
                    Action::PlatformReset,
                    92. * sx,
                    40. * sy,
                    Color::srgb(0.22, 0.58, 0.23),
                    sy,
                );
                phone_hud_action(
                    hud,
                    art,
                    "游戏库",
                    Action::Library,
                    112. * sx,
                    40. * sy,
                    Color::srgb(0.22, 0.58, 0.23),
                    sy,
                );
            });

            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.),
                right: Val::Px(0.),
                top: Val::Px(stage_top),
                bottom: Val::Px(0.),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|stage| {
                for thing in &g.things {
                    let screen_x = thing.x - g.camera_x();
                    if !(-0.2..=1.2).contains(&screen_x) {
                        continue;
                    }
                    let (kind, scale) = match thing.kind {
                        PlatformThingKind::Coin => (1, 0.13),
                        PlatformThingKind::Walker => (2, 0.19),
                        PlatformThingKind::Block | PlatformThingKind::MovingPlatform => (3, 0.19),
                        PlatformThingKind::BounceMushroom => (4, 0.19),
                    };
                    let size = stage_h * scale;
                    let y = stage_h * (0.78 - thing.y * 0.55) - size;
                    actor(stage, art, kind, [screen_x * w, y, size, size], 1., false);
                }
                let bob = if g.walk_timer > 0. {
                    g.walk_phase.sin().abs() * stage_h * 0.012
                } else {
                    0.
                };
                let player_left = (g.player_x * w - actor_size * 0.5).clamp(0., w - actor_size);
                actor(
                    stage,
                    art,
                    0,
                    [
                        player_left,
                        stage_h * (0.78 - g.player_y * 0.55) - actor_size - bob,
                        actor_size,
                        actor_size,
                    ],
                    1.,
                    g.walk_direction < 0,
                );
                stage.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(0.06 * w),
                        top: Val::Px(stage_h * 0.34),
                        width: Val::Px(5. * sx),
                        height: Val::Px(stage_h * 0.46),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.95, 0.95, 0.84)),
                ));
                stage.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(0.06 * w),
                        top: Val::Px(stage_h * 0.34),
                        width: Val::Px(42. * sx),
                        height: Val::Px(25. * sy),
                        ..default()
                    },
                    BackgroundColor(if g.finished {
                        Color::srgb(1., 0.76, 0.20)
                    } else {
                        Color::srgb(0.90, 0.27, 0.25)
                    }),
                    BorderRadius::all(Val::Px(4. * sy)),
                ));
                if g.failed || g.finished {
                    let message = if g.finished {
                        "抵达终点！再来一次"
                    } else {
                        "摔倒了，再试一次"
                    };
                    phone_positioned_action(
                        stage,
                        art,
                        [
                            w * 0.5 - 135. * sx,
                            stage_h * 0.5 - 27. * sy,
                            270. * sx,
                            54. * sy,
                        ],
                        message,
                        Action::PlatformReset,
                        Color::srgb(0.05, 0.27, 0.19),
                        sy,
                    );
                }
            });

            let (left, right) = (20. * sx, 20. * sx);
            let (bottom, gap) = (16. * sy, 16. * sx);
            let control_y = h - bottom - 64. * sy;
            // Place the two movement controls as a compact left cluster and the
            // jump control in the opposite corner, matching the approved phone frame.
            for (x, action, text) in [
                (left, Action::PlatformLeft, "←"),
                (left + 64. * sx + gap, Action::PlatformRight, "→"),
            ] {
                phone_positioned_action(
                    root,
                    art,
                    [x, control_y, 64. * sx, 64. * sy],
                    text,
                    action,
                    Color::srgb(0.12, 0.49, 0.22),
                    sy,
                );
            }
            phone_positioned_action(
                root,
                art,
                [
                    w - right - 108. * sx,
                    h - bottom - 72. * sy,
                    108. * sx,
                    72. * sy,
                ],
                "跳跃",
                Action::PlatformJump,
                Color::srgb(0.94, 0.51, 0.08),
                sy,
            );
        });
}

fn phone_hud_action(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: &str,
    action: Action,
    width: f32,
    height: f32,
    fill: Color,
    text_scale: f32,
) {
    parent
        .spawn((
            Button,
            WorldInputBlocker,
            action,
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(2. * text_scale)),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor(Color::WHITE),
            BorderRadius::all(Val::Px(height * 0.30)),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(text),
                TextFont {
                    font: art.font.clone(),
                    font_size: 15. * text_scale,
                    ..default()
                },
                TextColor(Color::WHITE),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
        });
}

fn phone_positioned_action(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    rect: [f32; 4],
    text: &str,
    action: Action,
    fill: Color,
    text_scale: f32,
) {
    parent
        .spawn((
            Button,
            WorldInputBlocker,
            action,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(rect[0]),
                top: Val::Px(rect[1]),
                width: Val::Px(rect[2]),
                height: Val::Px(rect[3]),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(2. * text_scale)),
                ..default()
            },
            BackgroundColor(fill),
            BorderColor(Color::WHITE),
            BorderRadius::all(Val::Px(rect[3] * 0.30)),
            ZIndex(8),
        ))
        .with_children(|button| {
            button.spawn((
                Text::new(text),
                TextFont {
                    font: art.font.clone(),
                    font_size: if text == "←" || text == "→" {
                        32. * text_scale
                    } else {
                        18. * text_scale
                    },
                    ..default()
                },
                TextColor(Color::WHITE),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
        });
}

fn platform_book(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    if w > h * 2.0 && h < 650. {
        platform_phone_landscape(commands, s, art, w, h);
        return;
    }
    let g = &s.platform;
    canvas(
        commands,
        &art.mushroom_backdrop,
        w,
        h,
        Vec2::new(1672., 941.),
        |p, k| {
            p.spawn((
                area([34., 28., 410., 78.], k),
                BackgroundColor(Color::srgba(1., 0.97, 0.87, 0.88)),
                BorderRadius::all(Val::Px(22. * k)),
                ZIndex(2),
            ));
            words(p, art, [48., 31., 380., 70.], "蘑菇跳跳岛", 42., INK, k);
            p.spawn((
                area([490., 30., 650., 74.], k),
                BackgroundColor(Color::srgba(1., 0.97, 0.87, 0.90)),
                BorderRadius::all(Val::Px(20. * k)),
                ZIndex(2),
            ));
            words(
                p,
                art,
                [500., 32., 630., 70.],
                format!(
                    "{}  ·  {}m  ·  金币 {}  ·  ♥ {}",
                    match (g.distance / 100.) as u8 {
                        0 => "固定跳台",
                        1 => "蘑菇弹跳链",
                        _ => "移动落点",
                    },
                    g.distance.min(300.).round(),
                    g.coins,
                    g.lives
                ),
                27.,
                INK,
                k,
            );
            book_key(
                p,
                art,
                [1195., 37., 170., 66.],
                "重来",
                Action::PlatformReset,
                k,
            );
            book_key(
                p,
                art,
                [1380., 37., 245., 66.],
                "游戏库",
                Action::Library,
                k,
            );
            p.spawn(Node {
                overflow: Overflow::clip(),
                ..area([92., 345., 1488., 515.], k)
            })
            .with_children(|stage| {
                for thing in &g.things {
                    let idx = match thing.kind {
                        PlatformThingKind::Coin => 1,
                        PlatformThingKind::Walker => 2,
                        PlatformThingKind::Block | PlatformThingKind::MovingPlatform => 3,
                        PlatformThingKind::BounceMushroom => 4,
                    };
                    let size = if idx == 1 {
                        60.
                    } else if thing.kind == PlatformThingKind::MovingPlatform {
                        126.
                    } else {
                        86.
                    };
                    let sx = (thing.x - g.camera_x()) * 1490.;
                    let sy = 396. - thing.y * 300. - size;
                    if thing.kind == PlatformThingKind::BounceMushroom {
                        stage.spawn((
                            area([sx + 24., sy + 42., 40., 38.], k),
                            BackgroundColor(Color::srgb(0.94, 0.79, 0.57)),
                            BorderRadius::all(Val::Px(11. * k)),
                        ));
                        stage.spawn((
                            area([sx + 7., sy + 12., 74., 46.], k),
                            BackgroundColor(Color::srgb(0.82, 0.19, 0.18)),
                            BorderRadius::all(Val::Percent(50.)),
                        ));
                        for (dx, dy) in [(24., 24.), (48., 19.), (60., 37.)] {
                            stage.spawn((
                                area([sx + dx, sy + dy, 9., 9.], k),
                                BackgroundColor(Color::srgb(1., 0.91, 0.74)),
                                BorderRadius::all(Val::Percent(50.)),
                            ));
                        }
                    } else {
                        actor(stage, art, idx, [sx, sy, size, size], k, false);
                    }
                }
                let bob = if g.walk_timer > 0. {
                    g.walk_phase.sin().abs() * 4.
                } else {
                    0.
                };
                actor(
                    stage,
                    art,
                    0,
                    [
                        g.player_x * 1488. - 10.,
                        396. - g.player_y * 300. - 110. - bob,
                        110.,
                        110.,
                    ],
                    k,
                    g.walk_direction < 0,
                );
                stage.spawn((
                    area([1410., 210., 7., 190.], k),
                    BackgroundColor(Color::srgb(0.5, 0.3, 0.15)),
                ));
                stage.spawn((
                    area([1416., 212., 58., 42.], k),
                    BackgroundColor(Color::srgb(0.84, 0.3, 0.2)),
                    BorderRadius::all(Val::Px(5. * k)),
                ));
                if g.failed || g.finished {
                    book_key(
                        stage,
                        art,
                        [370., 110., 730., 150.],
                        if g.finished {
                            "到达终点！再玩一次"
                        } else {
                            "再试一次，你可以的！"
                        },
                        Action::PlatformReset,
                        k,
                    );
                }
            });
            book_key(
                p,
                art,
                [55., 805., 140., 100.],
                "←",
                Action::PlatformLeft,
                k,
            );
            book_key(
                p,
                art,
                [210., 805., 140., 100.],
                "→",
                Action::PlatformRight,
                k,
            );
            p.spawn((
                area([440., 817., 760., 78.], k),
                BackgroundColor(Color::srgba(1., 0.97, 0.87, 0.91)),
                BorderRadius::all(Val::Px(20. * k)),
                ZIndex(2),
            ));
            words(p, art, [455., 820., 730., 72.], &g.feedback, 26., INK, k);
            book_key(
                p,
                art,
                [1320., 790., 290., 120.],
                "跳跃",
                Action::PlatformJump,
                k,
            );
        },
    );
}
fn assault_book(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    let g = &s.assault;
    canvas(
        commands,
        &art.storybook.assault,
        w,
        h,
        Vec2::new(1672., 941.),
        |p, k| {
            words(
                p,
                art,
                [580., 50., 510., 85.],
                format!("第{}关 · 得分{} · 护盾{}", g.stage + 1, g.score, g.lives),
                36.,
                INK,
                k,
            );
            words(p, art, [650., 790., 510., 85.], &g.feedback, 25., INK, k);
            hit(p, [1260., 55., 174., 75.], Action::AssaultReset, k);
            hit(p, [1455., 55., 190., 75.], Action::Library, k);
            p.spawn(Node {
                overflow: Overflow::clip(),
                ..area([120., 207., 1430., 539.], k)
            })
            .with_children(|stage| {
                let lane_y = |lane: i8| match lane {
                    0 => 539. * 0.25,
                    1 => 539. * 0.48,
                    _ => 539. * 0.67,
                };
                for (left, top, width) in [(35., 369., 24.), (71., 245., 19.), (4., 245., 20.)] {
                    let x = ((left - g.camera_x * 26.).rem_euclid(130.) - 15.) * 14.3;
                    sample(
                        stage,
                        &art.storybook.actors,
                        [x, top, width * 14.3, 75.],
                        [1333., 598., 1764., 785.],
                        k,
                    );
                }
                let bob = if g.moving { g.run_phase.sin() * 3. } else { 0. };
                actor(
                    stage,
                    art,
                    4,
                    [
                        (g.player_x - g.camera_x) * 1430.,
                        lane_y(g.lane) - g.jump * 183. + bob,
                        118.,
                        118.,
                    ],
                    k,
                    false,
                );
                for enemy in &g.enemies {
                    actor(
                        stage,
                        art,
                        if enemy.heavy { 6 } else { 5 },
                        [
                            (enemy.x - g.camera_x) * 1430.,
                            lane_y(enemy.lane),
                            if enemy.heavy { 112. } else { 100. },
                            if enemy.heavy { 112. } else { 100. },
                        ],
                        k,
                        false,
                    );
                }
                for b in &g.bullets {
                    stage.spawn((
                        area(
                            [(b.x - g.camera_x) * 1430., lane_y(b.lane) + 68., 30., 10.],
                            k,
                        ),
                        BackgroundColor(Color::srgb(1., 0.8, 0.3)),
                        BorderRadius::all(Val::Px(8. * k)),
                    ));
                }
                for spark in &g.sparks {
                    let size = if spark.large { 70. } else { 36. };
                    stage.spawn((
                        area(
                            [
                                (spark.x - g.camera_x) * 1430.,
                                lane_y(spark.lane) + 45.,
                                size,
                                size,
                            ],
                            k,
                        ),
                        BackgroundColor(Color::srgba(1., 0.8, 0.2, (spark.life * 3.).min(1.))),
                        BorderRadius::all(Val::Percent(50.)),
                    ));
                }
                if g.failed || g.finished {
                    book_key(
                        stage,
                        art,
                        [350., 130., 750., 150.],
                        if g.finished {
                            "三关通关！再玩一次"
                        } else {
                            "护盾用完了，重新出发"
                        },
                        Action::AssaultReset,
                        k,
                    );
                }
            });
            hit(p, [245., 790., 126., 100.], Action::AssaultLeft, k);
            hit(p, [372., 790., 88., 100.], Action::AssaultJump, k);
            hit(p, [463., 790., 126., 100.], Action::AssaultRight, k);
            hit(p, [1245., 785., 350., 108.], Action::AssaultFire, k);
        },
    );
}
fn elements_book(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    let g = &s.elements;
    let m = g.mission();
    canvas(
        commands,
        &art.storybook.elements,
        w,
        h,
        Vec2::new(1672., 941.),
        |p, k| {
            words(
                p,
                art,
                [600., 23., 470., 70.],
                format!("小实验 {} · {}", g.stage + 1, m.title),
                38.,
                INK,
                k,
            );
            hit(p, [1238., 23., 185., 70.], Action::Help, k);
            hit(p, [1440., 23., 195., 70.], Action::Library, k);
            for e in &elements::ELEMENTS {
                let r = [
                    216. + e.column as f32 * 54.5,
                    257. + e.period as f32 * 76.,
                    51.,
                    71.,
                ];
                let tint = match e.family {
                    1 => Color::srgb(0.94, 0.74, 0.72),
                    2 | 3 => Color::srgb(0.97, 0.84, 0.57),
                    4 | 6 | 7 => Color::srgb(0.75, 0.86, 0.64),
                    _ => Color::srgb(0.65, 0.85, 0.87),
                };
                p.spawn((
                    area(r, k),
                    BackgroundColor(tint),
                    BorderRadius::all(Val::Px(8. * k)),
                    BorderColor(Color::srgb(0.65, 0.60, 0.40)),
                ));
                words(
                    p,
                    art,
                    [r[0], r[1] + 2., r[2], 16.],
                    e.number.to_string(),
                    14.,
                    INK,
                    k,
                );
                words(p, art, [r[0], r[1] + 15., r[2], 33.], e.symbol, 28., INK, k);
                words(p, art, [r[0], r[1] + 48., r[2], 22.], e.name, 20., INK, k);
                hit(p, r, Action::ElementPick(e.number), k);
                if g.last_seen == Some(e.number) {
                    outline(p, r, k);
                }
            }
            let number = g.last_seen.unwrap_or(m.atoms[0]);
            let e = &elements::ELEMENTS[number as usize - 1];
            if g.observing {
                words(
                    p,
                    art,
                    [1270., 235., 320., 75.],
                    format!("{} · {}", e.symbol, e.name),
                    54.,
                    TEAL,
                    k,
                );
                let shells = elements::electron_shells(number)
                    .split(',')
                    .filter_map(|n| n.parse::<usize>().ok())
                    .collect::<Vec<_>>();
                let center = Vec2::new(1430., 450.);
                for (i, count) in shells.iter().enumerate() {
                    let radius = 36. + i as f32 * 19.;
                    p.spawn((
                        Node {
                            border: UiRect::all(Val::Px(2. * k)),
                            ..area(
                                [
                                    center.x - radius,
                                    center.y - radius,
                                    radius * 2.,
                                    radius * 2.,
                                ],
                                k,
                            )
                        },
                        BorderColor(Color::srgb(0.50, 0.65, 0.65)),
                        BorderRadius::all(Val::Percent(50.)),
                    ));
                    for j in 0..*count {
                        let angle =
                            j as f32 / *count as f32 * std::f32::consts::TAU + i as f32 * 0.4;
                        let point = center + Vec2::new(angle.cos(), angle.sin()) * radius;
                        p.spawn((
                            area([point.x - 5., point.y - 5., 10., 10.], k),
                            BackgroundColor(Color::srgb(0.3, 0.6, 0.8)),
                            BorderRadius::all(Val::Percent(50.)),
                        ));
                    }
                }
                p.spawn((
                    area([center.x - 22., center.y - 22., 44., 44.], k),
                    BackgroundColor(Color::srgb(0.83, 0.45, 0.32)),
                    BorderRadius::all(Val::Percent(50.)),
                ));
                words(
                    p,
                    art,
                    [center.x - 22., center.y - 22., 44., 44.],
                    format!("+{number}"),
                    19.,
                    Color::WHITE,
                    k,
                );
                words(
                    p,
                    art,
                    [1270., 585., 320., 75.],
                    format!(
                        "电子分布：{}
原子结构示意",
                        elements::electron_shells(number)
                    ),
                    25.,
                    INK,
                    k,
                );
            } else {
                words(p, art, [1270., 240., 320., 130.], e.symbol, 100., TEAL, k);
                words(p, art, [1270., 365., 320., 65.], e.name, 42., INK, k);
                words(
                    p,
                    art,
                    [1270., 440., 320., 120.],
                    format!(
                        "原子序数 {}\n{} · 相对原子质量 {}\n电子层 {}",
                        number,
                        elements::family_name(e.family),
                        elements::atomic_mass(number),
                        elements::electron_shells(number)
                    ),
                    24.,
                    INK,
                    k,
                );
                words(
                    p,
                    art,
                    [1270., 570., 320., 90.],
                    elements::element_fact(number),
                    27.,
                    TEAL,
                    k,
                );
            }
            // The task and collection contents are live, including recipes with more than three atoms.
            paper(p, art, [380., 278., 440., 170.], k);
            words(p, art, [390., 282., 420., 100.], m.clue, 30., INK, k);
            words(p, art, [390., 380., 420., 60.], m.formula, 43., TEAL, k);
            for (i, n) in g.picked.iter().enumerate() {
                let symbol = elements::ELEMENTS[*n as usize - 1].symbol;
                let r = [
                    407. + (i % 3) as f32 * 215.,
                    754. + (i / 3) as f32 * 48.,
                    150.,
                    45.,
                ];
                words(p, art, r, symbol, 35., TEAL, k);
            }
            paper(p, art, [365., 875., 1120., 35.], k);
            words(p, art, [365., 875., 1120., 35.], g.feedback, 23., TEAL, k);
            hit(p, [1070., 760., 145., 113.], Action::ElementObserve, k);
            if g.complete {
                p.spawn((
                    area([1244., 814., 112., 45.], k),
                    BackgroundColor(Color::srgb(0.16, 0.53, 0.82)),
                    BorderRadius::all(Val::Px(8. * k)),
                ));
                words(
                    p,
                    art,
                    [1244., 814., 112., 45.],
                    if g.finished { "再玩" } else { "下一关" },
                    30.,
                    Color::WHITE,
                    k,
                );
            } else {
                p.spawn((
                    area([1230., 760., 140., 113.], k),
                    BackgroundColor(Color::srgba(1., 1., 1., 0.3)),
                ));
            }
            hit(
                p,
                [1230., 760., 140., 113.],
                if g.finished {
                    Action::ElementReset
                } else {
                    Action::ElementNext
                },
                k,
            );
            hit(p, [1390., 760., 140., 113.], Action::ElementReset, k);
        },
    );
}
fn restaurant_book(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    if h > w {
        restaurant_portrait_book(commands, s, art, w, h);
        return;
    }
    let design = Vec2::new(1672., 941.);
    let k = (w / design.x).min(h / design.y);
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
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Px(design.x * k),
                height: Val::Px(design.y * k),
                flex_shrink: 0.,
                position_type: PositionType::Relative,
                ..default()
            })
            .with_children(|p| {
                p.spawn((
                    ImageNode::new(art.storybook.restaurant.clone()),
                    area([0., 0., 1672., 941.], k),
                ));
                for r in [
                    [0., 0., 1672., 125.],
                    [0., 125., 355., 655.],
                    [1317., 125., 355., 655.],
                    [0., 780., 1672., 161.],
                ] {
                    p.spawn((WorldInputBlocker, area(r, k)));
                }
                let (built, kinds) = s.work.creative_progress();
                let (_, route) = restaurant_route_status(&s.work);
                let service = &s.restaurant_service;
                let top_status = if service.has_run {
                    format!(
                        "客人 {}/4 · 排队 {} · {}",
                        service.served,
                        service.queue,
                        service.bottleneck_label()
                    )
                } else {
                    format!("家具 {built}/10 · 材料 {kinds}/3 · {route}")
                };
                words(p, art, [370., 28., 820., 65.], top_status, 22., INK, k);
                restaurant_floor_plan(p, art, s, 385., 184., 902., 532., k);
                if service.has_run {
                    paper(p, art, [632., 118., 463., 50.], k);
                    words(
                        p,
                        art,
                        [640., 120., 445., 46.],
                        service.status(),
                        18.,
                        INK,
                        k,
                    );
                    // The service route doubles as a live operations strip: guests move
                    // from the entrance toward the kitchen while the queue advances.
                    p.spawn((
                        area([660., 171., 400., 5.], k),
                        BackgroundColor(Color::srgb(0.68, 0.60, 0.47)),
                        BorderRadius::all(Val::Px(3. * k)),
                    ));
                    for guest in 0..4 {
                        if let Some(progress) = service.guest_progress.get(guest) {
                            let x = 652. + progress.clamp(0., 1.) * 392.;
                            p.spawn((
                                area([x, 159., 28., 28.], k),
                                BackgroundColor(Color::srgb(0.96, 0.70, 0.29)),
                                BorderRadius::all(Val::Percent(50.)),
                            ));
                        }
                    }
                }
                hit(p, [1240., 23., 185., 70.], Action::RestaurantCheck, k);
                hit(p, [1440., 23., 195., 70.], Action::Library, k);
                for (i, a) in [
                    Action::Build,
                    Action::Erase,
                    Action::Undo,
                    Action::RestaurantReset,
                ]
                .into_iter()
                .enumerate()
                {
                    let r = [52., 247. + i as f32 * 111., 269., 100.];
                    hit(p, r, a, k);
                    if (i == 0 && !s.erase) || (i == 1 && s.erase) {
                        outline(p, r, k);
                    }
                }
                for (i, m) in [
                    Material::Wood,
                    Material::Stone,
                    Material::Glass,
                    Material::Brick,
                    Material::Grass,
                    Material::Crystal,
                ]
                .into_iter()
                .enumerate()
                {
                    let r = [
                        1354. + (i % 2) as f32 * 142.,
                        257. + (i / 2) as f32 * 162.,
                        130.,
                        148.,
                    ];
                    hit(p, r, Action::Material(m), k);
                    if m == s.material {
                        outline(p, r, k);
                    }
                    let labels = ["餐桌", "厨房台", "隔断", "取餐柜", "绿植", "水槽"];
                    paper(p, art, [r[0] + 5., r[1] + 111., r[2] - 10., 28.], k);
                    words(
                        p,
                        art,
                        [r[0] + 5., r[1] + 111., r[2] - 10., 28.],
                        labels[i],
                        20.,
                        INK,
                        k,
                    );
                }
                hit(p, [355., 810., 230., 80.], Action::Rotate, k);
                hit(p, [605., 810., 225., 80.], Action::ZoomIn, k);
                hit(p, [850., 810., 225., 80.], Action::ZoomOut, k);
                hit(p, [1140., 795., 360., 110.], Action::RestaurantCheck, k);
                if s.message.contains("完成")
                    || s.message.contains("撤销")
                    || s.message.contains("布置")
                {
                    let feedback = [430., 726., 800., 48.];
                    paper(p, art, feedback, k);
                    words(p, art, feedback, &s.message, 18., INK, k);
                    hit(p, feedback, Action::Build, k);
                }
            });
        });
}

fn restaurant_portrait_book(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    let header_h = 52.;
    let tray_h = (h * 0.22).clamp(144., 190.);
    let material_button_h = if tray_h < 170. { 29. } else { 34. };
    let material_icon_side = if tray_h < 170. { 16. } else { 21. };
    let stage_top = header_h + 5.;
    let stage_h = (h - stage_top - tray_h - 10.).max(110.);
    // Rotate the isometric island as a single camera layer. The map, furniture,
    // guest sprites, and touch targets share the same transform, so all 99 cells
    // remain visible and interactive in portrait instead of shrinking a 16:9 page.
    let k = ((w - 16.).max(1.) / 532.).min(stage_h / 902.).max(0.01);
    let layer_w = 902. * k;
    let layer_h = 532. * k;
    let service = &s.restaurant_service;
    let (built, kinds) = s.work.creative_progress();
    let (_, route) = restaurant_route_status(&s.work);
    let status = if service.has_run {
        format!(
            "客人 {}/4 · 排队 {} · {}",
            service.served,
            service.queue,
            service.bottleneck_label()
        )
    } else {
        format!("家具 {built}/10 · 材料 {kinds}/3 · {route}")
    };
    let warm = Color::srgb(0.96, 0.83, 0.64);
    let ink = Color::srgb(0.27, 0.17, 0.10);
    let button = |parent: &mut ChildSpawnerCommands,
                  text: &str,
                  action: Action,
                  width: f32,
                  height: f32,
                  selected: bool| {
        let fill = if selected {
            Color::srgb(0.39, 0.61, 0.25)
        } else {
            warm
        };
        parent
            .spawn((
                Button,
                ButtonTone(fill),
                action,
                Node {
                    width: Val::Px(width),
                    height: Val::Px(height),
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    border: UiRect::all(Val::Px(1.5)),
                    ..default()
                },
                BackgroundColor(fill),
                BorderColor(if selected {
                    Color::srgb(0.94, 0.77, 0.31)
                } else {
                    Color::srgb(0.72, 0.48, 0.27)
                }),
                BorderRadius::all(Val::Px(9.)),
            ))
            .with_children(|body| label(body, art, text, if width < 70. { 11. } else { 13. }, ink));
    };

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.45, 0.73, 0.82)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(8.),
                    right: Val::Px(8.),
                    top: Val::Px(5.),
                    height: Val::Px(header_h - 5.),
                    padding: UiRect::horizontal(Val::Px(8.)),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(6.),
                    ..row()
                },
                BackgroundColor(warm),
                BorderColor(Color::srgb(0.72, 0.48, 0.27)),
                BorderRadius::all(Val::Px(12.)),
                ZIndex(4),
            ))
            .with_children(|head| {
                head.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.,
                    min_width: Val::Px(0.),
                    ..default()
                })
                .with_children(|title| {
                    label(title, art, "小小动物餐厅", 15., ink);
                    label(title, art, status, 10., ink);
                    if !s.message.is_empty() {
                        label(title, art, &s.message, 9., ink);
                    }
                });
                button(head, "检查", Action::RestaurantCheck, 48., 34., false);
                button(head, "游戏库", Action::Library, 54., 34., false);
            });

            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px((w - layer_w) * 0.5),
                    top: Val::Px(stage_top + (stage_h - layer_h) * 0.5),
                    width: Val::Px(layer_w),
                    height: Val::Px(layer_h),
                    flex_shrink: 0.,
                    overflow: Overflow::visible(),
                    ..default()
                },
                Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
                ZIndex(1),
            ))
            .with_children(|scene| restaurant_floor_plan(scene, art, s, 0., 0., 902., 532., k));

            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(6.),
                    right: Val::Px(6.),
                    bottom: Val::Px(5.),
                    height: Val::Px(tray_h),
                    padding: UiRect::all(Val::Px(6.)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(4.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.99, 0.91, 0.76, 0.97)),
                BorderColor(Color::srgb(0.72, 0.48, 0.27)),
                BorderRadius::all(Val::Px(13.)),
                ZIndex(4),
            ))
            .with_children(|tray| {
                tray.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(4.),
                    ..row()
                })
                .with_children(|tools| {
                    for (text, action, selected) in [
                        ("搭建", Action::Build, !s.erase),
                        ("拆除", Action::Erase, s.erase),
                        ("撤销", Action::Undo, false),
                        ("重置", Action::RestaurantReset, false),
                    ] {
                        button(
                            tools,
                            text,
                            action,
                            ((w - 34.) / 4.).max(38.),
                            32.,
                            selected,
                        );
                    }
                });
                let material_defs = [
                    (Material::Wood, "木头", Rect::new(1377., 268., 1463., 353.)),
                    (Material::Stone, "石头", Rect::new(1519., 268., 1605., 353.)),
                    (Material::Glass, "玻璃", Rect::new(1377., 430., 1463., 515.)),
                    (Material::Brick, "砖块", Rect::new(1519., 430., 1605., 515.)),
                    (Material::Grass, "草地", Rect::new(1377., 592., 1463., 677.)),
                    (
                        Material::Crystal,
                        "水槽",
                        Rect::new(1519., 592., 1605., 677.),
                    ),
                ];
                for row_index in 0..2 {
                    tray.spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(4.),
                        ..row()
                    })
                    .with_children(|material_row| {
                        for (material, name, icon_rect) in
                            material_defs.iter().copied().skip(row_index * 3).take(3)
                        {
                            let selected = s.material == material;
                            let fill = if selected {
                                Color::srgb(0.39, 0.61, 0.25)
                            } else {
                                warm
                            };
                            material_row
                                .spawn((
                                    Button,
                                    ButtonTone(fill),
                                    Action::Material(material),
                                    Node {
                                        width: Val::Px(((w - 34.) / 3.).max(48.)),
                                        height: Val::Px(material_button_h),
                                        flex_shrink: 0.,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        column_gap: Val::Px(3.),
                                        border: UiRect::all(Val::Px(1.5)),
                                        ..row()
                                    },
                                    BackgroundColor(fill),
                                    BorderColor(if selected {
                                        Color::srgb(0.94, 0.77, 0.31)
                                    } else {
                                        Color::srgb(0.72, 0.48, 0.27)
                                    }),
                                    BorderRadius::all(Val::Px(9.)),
                                ))
                                .with_children(|card| {
                                    card.spawn((
                                        Node {
                                            width: Val::Px(material_icon_side),
                                            height: Val::Px(material_icon_side),
                                            ..default()
                                        },
                                        ImageNode {
                                            rect: Some(icon_rect),
                                            image_mode: NodeImageMode::Stretch,
                                            ..ImageNode::new(art.storybook.restaurant.clone())
                                        },
                                    ));
                                    label(
                                        card,
                                        art,
                                        name,
                                        if material_button_h < 32. { 9. } else { 11. },
                                        ink,
                                    );
                                });
                        }
                    });
                }
                tray.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(4.),
                    ..row()
                })
                .with_children(|view| {
                    button(
                        view,
                        "旋转",
                        Action::Rotate,
                        ((w - 34.) / 3.).max(48.),
                        30.,
                        false,
                    );
                    button(
                        view,
                        "拉近",
                        Action::ZoomIn,
                        ((w - 34.) / 3.).max(48.),
                        30.,
                        false,
                    );
                    button(
                        view,
                        "拉远",
                        Action::ZoomOut,
                        ((w - 34.) / 3.).max(48.),
                        30.,
                        false,
                    );
                });
            });
        });
}

fn restaurant_floor_plan(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    s: &Session,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    k: f32,
) {
    let cols = 11;
    let rows = 9;
    p.spawn((
        ImageNode::new(art.storybook.restaurant_island.clone()),
        area([x, y, width, height], k),
        ZIndex(1),
    ));
    // The confirmed concept has a cozy greenhouse café at the far edge of the
    // island. Keep it behind all editable furniture and tile hit targets.
    p.spawn((
        ImageNode::new(art.storybook.restaurant_cafe.clone()),
        area(
            [
                x + width * 0.20,
                y + height * 0.02,
                width * 0.66,
                height * 0.52,
            ],
            k,
        ),
        ZIndex(2),
    ));
    let project = |gx: i32, gz: i32| {
        (
            x + width * 0.5 + (gx - gz) as f32 * (width * 0.0387),
            y + height * 0.46 + (gx + gz) as f32 * (height * 0.0339),
        )
    };
    let mut cells: Vec<_> = (-4..rows - 4)
        .flat_map(|gz| (-5..cols - 5).map(move |gx| (gx, gz)))
        .collect();
    // Draw raised props from the far edge toward the camera so nearer tables
    // and guests naturally overlap the rows behind them.
    cells.sort_by_key(|(gx, gz)| gx + gz);
    for (gx, gz) in cells {
        let (cx, cy) = project(gx, gz);
        if gz == 0 {
            // A warm stone service path connects both terminals and follows
            // the same isometric diamond as the island's editable cells.
            p.spawn((
                ImageNode::new(art.storybook.restaurant_path.clone()),
                area([cx - 31., cy - 20., 62., 40.], k),
                ZIndex(3),
            ));
        }
        let is_entry = (gx, gz) == (-5, 0);
        let is_kitchen = (gx, gz) == (5, 0);
        if is_entry || is_kitchen {
            words(
                p,
                art,
                [cx - 29., cy - 12., 58., 24.],
                if is_entry { "入口" } else { "厨房" },
                16.,
                INK,
                k,
            );
        } else if let Some(block) = s
            .work
            .world
            .blocks
            .iter()
            .find(|block| block.pos[1] > 0 && block.pos[0] == gx && block.pos[2] == gz)
        {
            if block.material == Material::Wood {
                p.spawn((
                    ImageNode::new(art.storybook.restaurant_table.clone()),
                    area([cx - 60., cy - 68., 120., 90.], k),
                    ZIndex(6),
                ));
            } else {
                restaurant_furniture(p, block.material, [cx - 38., cy - 42., 76., 60.], k);
            }
        }
        // The isometric cells are about 70×40 design units. A 44×30 hit target
        // covers more of each tile while leaving the neighboring cell centers
        // unambiguous for touch input.
        hit(
            p,
            [cx - 22., cy - 15., 44., 30.],
            Action::RestaurantTile(gx, gz),
            k,
        );
    }
    for (index, (gx, gz)) in s.restaurant_service.guest_cells().iter().enumerate() {
        let gx = gx.round().clamp(-5., 5.) as i32;
        let gz = gz.round().clamp(-4., 4.) as i32;
        let (cx, cy) = project(gx, gz);
        let species = (s.restaurant_service.served as usize + index) % 4;
        let sx = (species % 2) as f32 * 627.;
        let sy = (species / 2) as f32 * 627.;
        p.spawn((
            ImageNode {
                rect: Some(Rect::new(sx, sy, sx + 627., sy + 627.)),
                ..ImageNode::new(art.storybook.restaurant_guests.clone())
            },
            area([cx - 25., cy - 50., 50., 54.], k),
            ZIndex(5),
        ));
    }
}

fn restaurant_furniture(p: &mut ChildSpawnerCommands, material: Material, r: [f32; 4], k: f32) {
    let [x, y, w, h] = r;
    let tile = |left: f32, top: f32, width: f32, height: f32| {
        area([x + left * w, y + top * h, width * w, height * h], k)
    };
    let rounded = Val::Px(4. * k);
    match material {
        Material::Wood => {
            // A walnut table with four brick-red upholstered chairs.
            for (cx, cy) in [(0.15, 0.18), (0.72, 0.18), (0.15, 0.66), (0.72, 0.66)] {
                p.spawn((
                    tile(cx, cy, 0.14, 0.20),
                    BackgroundColor(Color::srgb(0.66, 0.28, 0.22)),
                    BorderRadius::all(rounded),
                    ZIndex(4),
                ));
            }
            p.spawn((
                tile(0.30, 0.22, 0.40, 0.60),
                BackgroundColor(Color::srgb(0.51, 0.31, 0.17)),
                BorderColor(Color::srgb(0.78, 0.57, 0.34)),
                BorderRadius::all(rounded),
                ZIndex(5),
            ));
            p.spawn((
                tile(0.36, 0.30, 0.28, 0.44),
                BackgroundColor(Color::srgb(0.77, 0.58, 0.35)),
                BorderRadius::all(Val::Px(2. * k)),
                ZIndex(6),
            ));
        }
        Material::Stone => {
            p.spawn((
                tile(0.12, 0.22, 0.76, 0.58),
                BackgroundColor(Color::srgb(0.55, 0.57, 0.54)),
                BorderColor(Color::srgb(0.80, 0.78, 0.68)),
                BorderRadius::all(rounded),
                ZIndex(5),
            ));
            for cx in [0.28, 0.58] {
                p.spawn((
                    tile(cx, 0.34, 0.18, 0.30),
                    BackgroundColor(Color::srgb(0.30, 0.35, 0.34)),
                    BorderColor(Color::srgb(0.88, 0.77, 0.56)),
                    BorderRadius::all(Val::Percent(50.)),
                    ZIndex(6),
                ));
            }
        }
        Material::Glass => {
            p.spawn((
                tile(0.46, 0.08, 0.10, 0.84),
                BackgroundColor(Color::srgba(0.53, 0.80, 0.84, 0.82)),
                BorderColor(Color::srgb(0.86, 0.96, 0.94)),
                ZIndex(5),
            ));
            for cy in [0.18, 0.48, 0.78] {
                p.spawn((
                    tile(0.42, cy, 0.18, 0.04),
                    BackgroundColor(Color::srgb(0.94, 0.98, 0.93)),
                    ZIndex(6),
                ));
            }
        }
        Material::Brick => {
            p.spawn((
                tile(0.18, 0.14, 0.64, 0.72),
                BackgroundColor(Color::srgb(0.65, 0.30, 0.23)),
                BorderColor(Color::srgb(0.84, 0.58, 0.43)),
                BorderRadius::all(rounded),
                ZIndex(5),
            ));
            for cy in [0.36, 0.60] {
                p.spawn((
                    tile(0.24, cy, 0.52, 0.035),
                    BackgroundColor(Color::srgb(0.93, 0.73, 0.57)),
                    ZIndex(6),
                ));
            }
        }
        Material::Grass | Material::Leaf => {
            p.spawn((
                tile(0.31, 0.57, 0.38, 0.26),
                BackgroundColor(Color::srgb(0.63, 0.35, 0.23)),
                BorderRadius::all(Val::Px(3. * k)),
                ZIndex(4),
            ));
            for (cx, cy, size, green) in [
                (0.25, 0.25, 0.36, Color::srgb(0.25, 0.52, 0.31)),
                (0.42, 0.15, 0.38, Color::srgb(0.39, 0.66, 0.37)),
                (0.48, 0.34, 0.35, Color::srgb(0.19, 0.43, 0.28)),
            ] {
                p.spawn((
                    tile(cx, cy, size, 0.42),
                    BackgroundColor(green),
                    BorderRadius::all(Val::Percent(50.)),
                    ZIndex(5),
                ));
            }
        }
        Material::Crystal => {
            p.spawn((
                tile(0.14, 0.18, 0.72, 0.66),
                BackgroundColor(Color::srgb(0.41, 0.69, 0.72)),
                BorderColor(Color::srgb(0.75, 0.90, 0.86)),
                BorderRadius::all(rounded),
                ZIndex(5),
            ));
            p.spawn((
                tile(0.25, 0.28, 0.50, 0.46),
                BackgroundColor(Color::srgb(0.77, 0.89, 0.82)),
                BorderRadius::all(Val::Px(8. * k)),
                ZIndex(6),
            ));
            p.spawn((
                tile(0.57, 0.20, 0.08, 0.20),
                BackgroundColor(Color::srgb(0.87, 0.91, 0.84)),
                BorderRadius::all(Val::Px(4. * k)),
                ZIndex(7),
            ));
        }
        Material::Sand | Material::Snow | Material::Lamp => {
            p.spawn((
                tile(0.22, 0.18, 0.56, 0.64),
                BackgroundColor(Color::srgb(0.86, 0.70, 0.46)),
                BorderColor(Color::srgb(0.98, 0.87, 0.65)),
                BorderRadius::all(rounded),
                ZIndex(5),
            ));
        }
    }
}

pub(super) fn restaurant_route_status(work: &Work) -> (bool, String) {
    use std::collections::{BTreeSet, VecDeque};
    let occupied: BTreeSet<(i32, i32)> = work
        .world
        .blocks
        .iter()
        .filter(|block| block.pos[1] > 0)
        .map(|block| (block.pos[0], block.pos[2]))
        .collect();
    let start = (-5, 0);
    let kitchen = (5, 0);
    let mut queue = VecDeque::from([start]);
    let mut seen = BTreeSet::from([start]);
    let directions = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    while let Some((x, z)) = queue.pop_front() {
        if (x, z) == kitchen {
            return (true, "通道畅通：入口到厨房可达".into());
        }
        for (dx, dz) in directions {
            let next = (x + dx, z + dz);
            if (-5..=5).contains(&next.0)
                && (-4..=4).contains(&next.1)
                && !occupied.contains(&next)
                && seen.insert(next)
            {
                queue.push_back(next);
            }
        }
    }
    let pinch = seen
        .iter()
        .flat_map(|&(x, z)| directions.iter().map(move |&(dx, dz)| (x + dx, z + dz)))
        .find(|&(x, z)| occupied.contains(&(x, z)));
    let message = pinch.map_or_else(
        || "通道不通：请给入口和厨房之间留出空格".to_string(),
        |(x, z)| format!("通道堵在 ({x},{z})：移动这件家具，让员工通过"),
    );
    (false, message)
}

pub(super) fn restaurant_path(work: &Work) -> Option<Vec<(i32, i32)>> {
    use std::collections::{BTreeSet, VecDeque};
    let occupied: BTreeSet<(i32, i32)> = work
        .world
        .blocks
        .iter()
        .filter(|block| block.pos[1] > 0)
        .map(|block| (block.pos[0], block.pos[2]))
        .collect();
    let start = (-5, 0);
    let kitchen = (5, 0);
    let directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];
    let mut queue = VecDeque::from([start]);
    let mut previous = std::collections::BTreeMap::from([(start, start)]);
    while let Some((x, z)) = queue.pop_front() {
        if (x, z) == kitchen {
            let mut path = vec![kitchen];
            let mut at = kitchen;
            while at != start {
                at = *previous.get(&at)?;
                path.push(at);
            }
            path.reverse();
            return Some(path);
        }
        for (dx, dz) in directions {
            let next = (x + dx, z + dz);
            if (-5..=5).contains(&next.0)
                && (-4..=4).contains(&next.1)
                && !occupied.contains(&next)
                && !previous.contains_key(&next)
            {
                previous.insert(next, (x, z));
                queue.push_back(next);
            }
        }
    }
    None
}

pub(super) struct RestaurantService {
    pub(super) has_run: bool,
    pub(super) open: bool,
    pub(super) served: u8,
    pub(super) queue: u8,
    arrival_clock: f32,
    pub(super) guest_progress: Vec<f32>,
    path: Vec<(i32, i32)>,
    pub(super) bottleneck: Option<(i32, i32)>,
}

impl Default for RestaurantService {
    fn default() -> Self {
        Self {
            has_run: false,
            open: false,
            served: 0,
            queue: 0,
            arrival_clock: 0.,
            guest_progress: Vec::new(),
            path: Vec::new(),
            bottleneck: None,
        }
    }
}

impl RestaurantService {
    pub(super) fn start(&mut self, work: &Work) -> bool {
        let Some(path) = restaurant_path(work) else {
            return false;
        };
        let occupied: std::collections::BTreeSet<(i32, i32)> = work
            .world
            .blocks
            .iter()
            .filter(|block| block.pos[1] > 0)
            .map(|block| (block.pos[0], block.pos[2]))
            .collect();
        let directions = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        let pinch = path
            .iter()
            .skip(1)
            .take(path.len().saturating_sub(2))
            .copied()
            .map(|point @ (x, z)| {
                (
                    point,
                    directions
                        .iter()
                        .filter(|&&(dx, dz)| {
                            let p = (x + dx, z + dz);
                            (-5..=5).contains(&p.0)
                                && (-4..=4).contains(&p.1)
                                && !occupied.contains(&p)
                        })
                        .count(),
                )
            })
            .min_by_key(|(_, width)| *width);
        self.bottleneck = pinch
            .filter(|(_, width)| *width <= 2)
            .map(|(point, _)| point);
        self.path = path;
        self.has_run = true;
        self.open = true;
        self.served = 0;
        self.queue = 0;
        self.arrival_clock = 0.;
        self.guest_progress.clear();
        true
    }

    pub(super) fn guest_cells(&self) -> Vec<(f32, f32)> {
        self.guest_progress
            .iter()
            .map(|progress| {
                let steps = self.path.len().saturating_sub(1);
                if steps == 0 {
                    return (-5., 0.);
                }
                let distance = progress.clamp(0., 1.) * steps as f32;
                let index = distance.floor() as usize;
                let fraction = distance.fract();
                let current = self.path[index.min(steps)];
                let next = self.path[(index + 1).min(steps)];
                (
                    current.0 as f32 + (next.0 - current.0) as f32 * fraction,
                    current.1 as f32 + (next.1 - current.1) as f32 * fraction,
                )
            })
            .collect()
    }

    pub(super) fn advance(&mut self, dt: f32) -> bool {
        if !self.open {
            return false;
        }
        self.arrival_clock += dt;
        let mut changed = false;
        if self.served + self.queue < 4 && self.arrival_clock >= 2.0 {
            self.arrival_clock -= 2.0;
            self.queue = self.queue.saturating_add(1);
            self.guest_progress.push(0.);
            changed = true;
        }
        let speed = if self.bottleneck.is_some() {
            0.20
        } else {
            0.30
        };
        for progress in &mut self.guest_progress {
            *progress = (*progress + dt * speed).min(1.);
        }
        let completed = self
            .guest_progress
            .iter()
            .take_while(|&&progress| progress >= 1.)
            .count();
        if completed > 0 {
            self.guest_progress.drain(..completed);
            self.queue = self.queue.saturating_sub(completed as u8);
            self.served = self.served.saturating_add(completed as u8);
            changed = true;
        }
        if self.served >= 4 {
            self.open = false;
            changed = true;
        }
        changed
    }

    pub(super) fn bottleneck_label(&self) -> String {
        self.bottleneck
            .map_or_else(|| "通行 OK".into(), |(x, z)| format!("窄道 {x},{z}"))
    }

    pub(super) fn status(&self) -> String {
        if self.open {
            format!("营业中 · 排队 {} · {}", self.queue, self.bottleneck_label())
        } else if self.served >= 4 {
            "试营业完成 · 已服务 4 位客人".into()
        } else {
            "试营业已结束".into()
        }
    }
}

pub(super) fn restaurant_starter() -> Work {
    let mut work = Work::default();
    work.choose_level(5);
    work.program.clear();
    work.world = game::World {
        blocks: vec![],
        robot: [0, 0],
        facing: 0,
        goal: [0, 0],
        crystals: vec![],
        free_build: true,
    };
    for x in -5..=5 {
        for z in -4..=4 {
            work.world.put([x, 0, z], Material::Grass);
        }
    }
    // Match the confirmed opening scene while keeping both café tables as
    // ordinary editable blocks in the shared build grid.
    work.world.put([4, 1, 2], Material::Wood);
    work.world.put([2, 1, 4], Material::Wood);
    work
}
pub(super) fn load_restaurant_work() -> Work {
    fs::read(save_directory().join("restaurant-v1.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Work>(&b).ok())
        .filter(|w| w.valid() && w.level == 5 && w.world.free_build)
        .unwrap_or_else(restaurant_starter)
}

/// Opt-in real UI hit-testing for the capture workflow; never active in normal play.
pub(super) fn smoke_input(
    mut frame: Local<u32>,
    mut active_touch: Local<Option<Vec2>>,
    s: Res<Session>,
    windows: Query<(Entity, &Window), With<PrimaryWindow>>,
    controls: Query<(&Action, &ComputedNode, &GlobalTransform), With<Button>>,
    mut touch_events: EventWriter<bevy::input::touch::TouchInput>,
) {
    if std::env::var_os("MAGNET_STORYBOOK_SMOKE").is_none()
        || std::env::var_os("MAGNET_CAPTURE").is_none()
    {
        return;
    }
    *frame += 1;
    let f = *frame;
    let mut raw: Option<Vec2> = None;
    let wanted = match s.mode {
        GameMode::Literacy => match f {
            20 => Some(Action::LiteracyStart(0)),
            40 | 80 => Some(Action::LiteracyNext),
            60 => Some(Action::LiteracySelect(s.literacy.word_index())),
            _ => None,
        },
        GameMode::Math => match f {
            20 => Some(Action::MathAnswer(s.math.question().answer)),
            40 => Some(Action::MathNext),
            60 => Some(Action::MathLevels),
            80 => Some(Action::MathLevel(2)),
            _ => None,
        },
        GameMode::MusicFactory if [20, 40, 60, 80].contains(&f) => {
            Some(Action::PianoKey(s.piano.target()))
        }
        GameMode::Classic2048 => match f {
            20 => Some(Action::ClassicMove(-1, 0)),
            40 => Some(Action::ClassicMove(0, -1)),
            60 => Some(Action::ClassicMove(1, 0)),
            80 => Some(Action::ClassicMove(0, 1)),
            _ => None,
        },
        GameMode::Klotski => match f {
            20 => Some(Action::KlotskiSelect(6)),
            40 => Some(Action::KlotskiMove(0, 1)),
            _ => None,
        },
        GameMode::Sudoku => match f {
            20 => Some(Action::SudokuSize(4)),
            40 => Some(Action::SudokuSelect(1)),
            60 => Some(Action::SudokuDigit(2)),
            80 => Some(Action::SudokuHint),
            _ => None,
        },
        GameMode::MushroomRun if (20..=70).contains(&f) => Some(Action::PlatformRight),
        GameMode::MushroomRun if f == 80 => Some(Action::PlatformJump),
        GameMode::PixelAssault if (20..=60).contains(&f) => Some(Action::AssaultFire),
        GameMode::PixelAssault if (80..=100).contains(&f) => Some(Action::AssaultRight),
        GameMode::Breakout => match f {
            20 => Some(Action::BreakoutLaunch),
            30 => {
                raw = Some(Vec2::new(1100., 620.));
                None
            }
            60 => Some(Action::BreakoutToggle),
            _ => None,
        },
        GameMode::ElementLab => match f {
            20 | 40 => Some(Action::ElementPick(1)),
            60 => Some(Action::ElementPick(8)),
            80 => Some(Action::ElementNext),
            100 => Some(Action::ElementObserve),
            _ => None,
        },
        GameMode::CrystalGarden => match f {
            20 => Some(Action::Material(Material::Stone)),
            40 => {
                raw = Some(Vec2::new(836., 445.));
                None
            }
            60 => Some(Action::Material(Material::Wood)),
            80 => {
                raw = Some(Vec2::new(880., 460.));
                None
            }
            100 => Some(Action::RestaurantCheck),
            _ => None,
        },
        _ => None,
    };
    if let Ok((window_entity, window)) = windows.single() {
        let point = wanted
            .and_then(|wanted| {
                controls
                    .iter()
                    .find(|(a, _, _)| same_action(**a, wanted))
                    .map(|(_, _, t)| t.translation().truncate() / window.scale_factor())
            })
            .or_else(|| {
                raw.map(|r| {
                    let size = Vec2::new(window.width(), window.height());
                    let k = (size.x / 1672.).min(size.y / 941.);
                    (size - Vec2::new(1672., 941.) * k) * 0.5 + r * k
                })
            });
        use bevy::input::touch::TouchPhase;
        if let Some(point) = point {
            touch_events.write(bevy::input::touch::TouchInput {
                phase: if active_touch.is_some() {
                    TouchPhase::Moved
                } else {
                    TouchPhase::Started
                },
                position: point,
                force: None,
                id: 91,
                window: window_entity,
            });
            *active_touch = Some(point);
        } else if let Some(point) = active_touch.take() {
            touch_events.write(bevy::input::touch::TouchInput {
                phase: TouchPhase::Ended,
                position: point,
                force: None,
                id: 91,
                window: window_entity,
            });
        }
    }
    if f == 120 {
        let valid = match s.mode {
            GameMode::Literacy => s.literacy.stage == 2 && !s.literacy.map,
            GameMode::Math => s.math.level == 2 && !s.math.choosing_level,
            GameMode::MusicFactory => s.piano.step == 4,
            GameMode::Classic2048 => s.classic_2048.score >= 4,
            GameMode::Klotski => s.klotski.pieces[6].y == 4,
            GameMode::Sudoku => s.sudoku.size == 4 && s.sudoku.selected.is_some(),
            GameMode::MushroomRun => s.platform.distance > 0.,
            GameMode::PixelAssault => s.assault.distance > 18.,
            GameMode::Breakout => s.breakout.paused && s.breakout.paddle_x > 500.,
            GameMode::ElementLab => s.elements.stage == 1 && s.elements.observing,
            GameMode::CrystalGarden => s.work.creative_progress().0 > 0,
            _ => false,
        };
        eprintln!(
            "STORYBOOK_SMOKE {} {}",
            s.mode.title(),
            if valid { "PASS" } else { "FAIL" }
        );
        assert!(valid, "storybook UI interaction smoke failed");
    }
}
fn same_action(a: Action, b: Action) -> bool {
    match (a, b) {
        (Action::LiteracyStart(x), Action::LiteracyStart(y))
        | (Action::LiteracySelect(x), Action::LiteracySelect(y))
        | (Action::MathLevel(x), Action::MathLevel(y))
        | (Action::PianoKey(x), Action::PianoKey(y))
        | (Action::KlotskiSelect(x), Action::KlotskiSelect(y))
        | (Action::SudokuSize(x), Action::SudokuSize(y))
        | (Action::SudokuSelect(x), Action::SudokuSelect(y)) => x == y,
        (Action::MathAnswer(x), Action::MathAnswer(y)) => x == y,
        (Action::SudokuDifficulty(x), Action::SudokuDifficulty(y)) => x == y,
        (Action::SudokuDigit(x), Action::SudokuDigit(y))
        | (Action::ElementPick(x), Action::ElementPick(y)) => x == y,
        (Action::ClassicMove(x, y), Action::ClassicMove(xx, yy))
        | (Action::KlotskiMove(x, y), Action::KlotskiMove(xx, yy)) => x == xx && y == yy,
        (Action::Material(x), Action::Material(y)) => x == y,
        _ => std::mem::discriminant(&a) == std::mem::discriminant(&b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn restaurant_starts_on_a_valid_editable_cafe_island() {
        let w = restaurant_starter();
        assert!(w.valid());
        assert!(w.world.free_build);
        assert_eq!(w.creative_progress(), (2, 1));
        assert_eq!(w.world.blocks.len(), 101);
    }
    #[test]
    fn restaurant_round_trip_preserves_placed_materials() {
        let mut w = restaurant_starter();
        w.world.edit([0, 1, 0], Material::Wood, false).unwrap();
        w.world.edit([1, 1, 0], Material::Stone, false).unwrap();
        let saved = serde_json::to_vec(&w).unwrap();
        let loaded: Work = serde_json::from_slice(&saved).unwrap();
        assert!(loaded.valid());
        assert_eq!(loaded.creative_progress(), (4, 2));
    }
    #[test]
    fn restaurant_guests_follow_route_and_finish_trial_service() {
        let work = restaurant_starter();
        let mut service = RestaurantService::default();
        assert!(service.start(&work));
        assert!(service.guest_cells().is_empty());
        service.advance(2.0);
        let guests = service.guest_cells();
        assert_eq!(guests.len(), 1);
        assert!(guests[0].0 > -5.0 && guests[0].0 < 5.0);
        for _ in 0..16 {
            service.advance(2.0);
        }
        assert!(!service.open);
        assert_eq!(service.served, 4);
        assert!(service.status().contains("已服务 4 位客人"));
    }
}
