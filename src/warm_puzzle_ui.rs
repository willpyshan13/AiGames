use super::*;
use crate::app::retro::{
    Classic2048Game, ClassicBoard, KlotskiBoard, KlotskiGame, MagicSquareGame, MineDifficulty,
    MinesweeperGame, SudokuDifficulty, SudokuGame,
};
use crate::app::sokoban::{LEVELS as SOKOBAN_LEVELS, SokobanBoard, SokobanGame};

const WARM_PAPER: Color = Color::srgb_u8(246, 234, 212);
const WARM_CARD: Color = Color::srgb_u8(255, 253, 247);
const WARM_CARD_BORDER: Color = Color::srgb_u8(222, 196, 159);
const WARM_BTN_BG: Color = Color::srgb_u8(255, 249, 236);
const WARM_BTN_BORDER: Color = Color::srgb_u8(199, 163, 122);
const WARM_TRAY_BG: Color = Color::srgb_u8(215, 178, 134);
const WARM_TRAY_BORDER: Color = Color::srgb_u8(141, 95, 58);
const WARM_INK: Color = Color::srgb_u8(74, 46, 27);
const WARM_MUTED: Color = Color::srgb_u8(108, 75, 50);
const WARM_ORANGE: Color = Color::srgb_u8(242, 140, 56);
const WARM_ORANGE_DARK: Color = Color::srgb_u8(190, 98, 25);
const WARM_GREEN: Color = Color::srgb_u8(78, 159, 110);
const WARM_GREEN_DARK: Color = Color::srgb_u8(50, 112, 75);
const WARM_CORAL: Color = Color::srgb_u8(224, 100, 88);
const WARM_CORAL_DARK: Color = Color::srgb_u8(173, 64, 54);
const WARM_DISABLED_BG: Color = Color::srgb_u8(234, 224, 206);
const WARM_DISABLED_BORDER: Color = Color::srgb_u8(207, 192, 168);
const WARM_DISABLED_TEXT: Color = Color::srgb_u8(158, 139, 115);
const WARM_ACCENT_TEXT: Color = Color::srgb_u8(217, 93, 57);
const WARM_GREEN_TEXT: Color = Color::srgb_u8(47, 125, 85);
const WARM_SEG_BG: Color = Color::srgb_u8(233, 215, 186);
const WARM_SEG_BORDER: Color = Color::srgb_u8(206, 176, 137);

#[derive(Clone, Copy, PartialEq, Eq)]
enum ToyTone {
    Cream,
    Primary,
    Active,
    Danger,
    Disabled,
}

impl ToyTone {
    fn colors(self) -> (Color, Color, Color) {
        match self {
            Self::Cream => (WARM_BTN_BG, WARM_BTN_BORDER, WARM_INK),
            Self::Primary => (WARM_ORANGE, WARM_ORANGE_DARK, Color::WHITE),
            Self::Active => (WARM_GREEN, WARM_GREEN_DARK, Color::WHITE),
            Self::Danger => (WARM_CORAL, WARM_CORAL_DARK, Color::WHITE),
            Self::Disabled => (WARM_DISABLED_BG, WARM_DISABLED_BORDER, WARM_DISABLED_TEXT),
        }
    }
}

fn toy_border() -> UiRect {
    UiRect {
        left: Val::Px(2.),
        right: Val::Px(2.),
        top: Val::Px(2.),
        bottom: Val::Px(4.5),
    }
}

fn toy_tray_border() -> UiRect {
    UiRect {
        left: Val::Px(3.),
        right: Val::Px(3.),
        top: Val::Px(3.),
        bottom: Val::Px(7.),
    }
}

fn toy_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    action: Option<Action>,
    width: Val,
    height: f32,
    font_size: f32,
    tone: ToyTone,
) {
    let (bg, border, fg) = tone.colors();
    let node = Node {
        width,
        height: Val::Px(height),
        min_height: Val::Px(height),
        padding: UiRect::horizontal(Val::Px(8.)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border: toy_border(),
        flex_shrink: 0.,
        ..default()
    };
    let text_bundle = (
        Text::new(text.into()),
        TextFont {
            font: art.font.clone(),
            font_size,
            ..default()
        },
        TextColor(fg),
        TextLayout::new_with_justify(JustifyText::Center),
    );
    if let Some(act) = action {
        parent
            .spawn((
                Button,
                act,
                ButtonTone(bg),
                node,
                BackgroundColor(bg),
                BorderColor(border),
                BorderRadius::all(Val::Px(13.)),
            ))
            .with_children(|p| {
                p.spawn(text_bundle);
            });
    } else {
        parent
            .spawn((
                node,
                BackgroundColor(bg),
                BorderColor(border),
                BorderRadius::all(Val::Px(13.)),
            ))
            .with_children(|p| {
                p.spawn(text_bundle);
            });
    }
}

fn toy_back_button(parent: &mut ChildSpawnerCommands, art: &Art, compact: bool) {
    toy_button(
        parent,
        art,
        "← 游戏库",
        Some(Action::Library),
        Val::Px(if compact { 88. } else { 94. }),
        if compact { 36. } else { 38. },
        if compact { 13. } else { 14. },
        ToyTone::Cream,
    );
}

fn toy_title_pill(parent: &mut ChildSpawnerCommands, art: &Art, text: impl Into<String>, size: f32) {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(14.), Val::Px(6.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(2.)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(WARM_CARD),
            BorderColor(WARM_CARD_BORDER),
            BorderRadius::all(Val::Px(14.)),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new(text.into()),
                TextFont {
                    font: art.font.clone(),
                    font_size: size,
                    ..default()
                },
                TextColor(WARM_INK),
            ));
        });
}

fn toy_stat_pill(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    size: f32,
    color: Color,
    is_clock: bool,
) {
    parent
        .spawn((
            Node {
                padding: UiRect::axes(Val::Px(11.), Val::Px(6.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(2.)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(WARM_CARD),
            BorderColor(WARM_CARD_BORDER),
            BorderRadius::all(Val::Px(13.)),
        ))
        .with_children(|p| {
            let bundle = (
                Text::new(text.into()),
                TextFont {
                    font: art.font.clone(),
                    font_size: size,
                    ..default()
                },
                TextColor(color),
            );
            if is_clock {
                p.spawn((SudokuClockText, bundle));
            } else {
                p.spawn(bundle);
            }
        });
}

fn toy_stat_row(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    left: &str,
    right: impl Into<String>,
    right_color: Color,
    font_size: f32,
    is_clock: bool,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.),
                padding: UiRect::axes(Val::Px(12.), Val::Px(7.)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(2.)),
                ..row()
            },
            BackgroundColor(WARM_CARD),
            BorderColor(WARM_CARD_BORDER),
            BorderRadius::all(Val::Px(13.)),
        ))
        .with_children(|p| {
            label(p, art, left, font_size, WARM_MUTED);
            let bundle = (
                Text::new(right.into()),
                TextFont {
                    font: art.font.clone(),
                    font_size: font_size + 1.,
                    ..default()
                },
                TextColor(right_color),
            );
            if is_clock {
                p.spawn((SudokuClockText, bundle));
            } else {
                p.spawn(bundle);
            }
        });
}

fn toy_hint_strip(parent: &mut ChildSpawnerCommands, art: &Art, text: impl Into<String>, size: f32) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.),
                padding: UiRect::axes(Val::Px(10.), Val::Px(6.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(Color::srgba_u8(255, 253, 247, 232)),
            BorderColor(WARM_CARD_BORDER),
            BorderRadius::all(Val::Px(12.)),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new(text.into()),
                TextFont {
                    font: art.font.clone(),
                    font_size: size,
                    ..default()
                },
                TextColor(WARM_MUTED),
                TextLayout::new_with_justify(JustifyText::Center),
            ));
        });
}

fn seg_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: &str,
    action: Action,
    active: bool,
    height: f32,
    font_size: f32,
) {
    let (bg, border, fg) = if active {
        (WARM_ORANGE, WARM_ORANGE_DARK, Color::WHITE)
    } else {
        (Color::NONE, Color::NONE, WARM_MUTED)
    };
    parent
        .spawn((
            Button,
            action,
            ButtonTone(bg),
            Node {
                flex_grow: 1.,
                flex_basis: Val::Px(0.),
                height: Val::Px(height),
                padding: UiRect::horizontal(Val::Px(6.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: if active {
                    UiRect {
                        left: Val::Px(1.),
                        right: Val::Px(1.),
                        top: Val::Px(1.),
                        bottom: Val::Px(2.5),
                    }
                } else {
                    UiRect::ZERO
                },
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(border),
            BorderRadius::all(Val::Px(10.)),
        ))
        .with_children(|p| {
            p.spawn((
                Text::new(text),
                TextFont {
                    font: art.font.clone(),
                    font_size,
                    ..default()
                },
                TextColor(fg),
            ));
        });
}

// ============================================================================
// 1. MINESWEEPER (Warm Storybook Toy)
// ============================================================================
fn mine_number_color(n: u8) -> Color {
    match n {
        1 => Color::srgb_u8(46, 110, 181),
        2 => Color::srgb_u8(54, 133, 78),
        3 => Color::srgb_u8(214, 80, 69),
        4 => Color::srgb_u8(110, 73, 158),
        5 => Color::srgb_u8(176, 68, 42),
        _ => WARM_INK,
    }
}

fn spawn_minesweeper_board(
    parent: &mut ChildSpawnerCommands,
    g: &MinesweeperGame,
    art: &Art,
    max_w: f32,
    max_h: f32,
    transpose: bool,
) {
    let vis_cols = if transpose { g.height } else { g.width };
    let vis_rows = if transpose { g.width } else { g.height };
    let gap = if vis_cols > 16 { 2. } else if vis_cols > 10 { 3. } else { 4. };
    let pad = if vis_cols > 16 { 6. } else { 9. };
    let inner_w = (max_w - pad * 2. - 6.).max(20.);
    let inner_h = (max_h - pad * 2. - 10.).max(20.);
    let cell = ((inner_w - gap * (vis_cols as f32 - 1.)) / vis_cols as f32)
        .min((inner_h - gap * (vis_rows as f32 - 1.)) / vis_rows as f32)
        .max(2.);
    let font_size = (cell * 0.56).clamp(9., 20.);
    let radius = (cell * 0.22).clamp(2., 8.);

    parent
        .spawn((
            Node {
                padding: UiRect::all(Val::Px(pad)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(gap),
                border: toy_tray_border(),
                ..default()
            },
            BackgroundColor(WARM_TRAY_BG),
            BorderColor(WARM_TRAY_BORDER),
            BorderRadius::all(Val::Px(18.)),
        ))
        .with_children(|tray| {
            for vr in 0..vis_rows {
                tray.spawn(Node {
                    column_gap: Val::Px(gap),
                    ..row()
                })
                .with_children(|r| {
                    for vc in 0..vis_cols {
                        let (cx, cy) = if transpose { (vr, vc) } else { (vc, vr) };
                        let idx = cy * g.width + cx;
                        let revealed = g.revealed[idx];
                        let flagged = g.flagged[idx];
                        let mine = g.mines[idx];
                        let show_mine = g.lost && mine;
                        let wrong_flag = g.lost && flagged && !mine;
                        let (bg, border, text, fg, lip) = if show_mine {
                            (
                                WARM_CORAL,
                                WARM_CORAL_DARK,
                                "雷".to_owned(),
                                Color::WHITE,
                                1.5,
                            )
                        } else if wrong_flag {
                            (
                                Color::srgb_u8(251, 212, 207),
                                WARM_CORAL,
                                "×".to_owned(),
                                WARM_CORAL_DARK,
                                1.5,
                            )
                        } else if revealed {
                            let n = g.around(idx);
                            (
                                Color::srgb_u8(250, 242, 225),
                                Color::srgb_u8(226, 209, 180),
                                if n > 0 { n.to_string() } else { String::new() },
                                mine_number_color(n),
                                1.5,
                            )
                        } else if flagged {
                            (
                                Color::srgb_u8(248, 204, 108),
                                Color::srgb_u8(200, 140, 40),
                                "旗".to_owned(),
                                Color::srgb_u8(184, 48, 36),
                                (cell * 0.1).clamp(1.5, 3.),
                            )
                        } else {
                            (
                                Color::srgb_u8(133, 188, 107),
                                Color::srgb_u8(89, 142, 67),
                                String::new(),
                                WARM_INK,
                                (cell * 0.1).clamp(1.5, 3.),
                            )
                        };
                        r.spawn((
                            Button,
                            Action::MineReveal(idx),
                            ButtonTone(bg),
                            Node {
                                width: Val::Px(cell),
                                height: Val::Px(cell),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect {
                                    left: Val::Px(1.5),
                                    right: Val::Px(1.5),
                                    top: Val::Px(1.5),
                                    bottom: Val::Px(lip),
                                },
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor(border),
                            BorderRadius::all(Val::Px(radius)),
                        ))
                        .with_children(|tile| {
                            if !text.is_empty() {
                                tile.spawn((
                                    Text::new(text),
                                    TextFont {
                                        font: art.font.clone(),
                                        font_size,
                                        ..default()
                                    },
                                    TextColor(fg),
                                ));
                            }
                        });
                    }
                });
            }
        });
}

pub(super) fn minesweeper_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let g = &s.minesweeper;
    let portrait = width <= height;
    let mines_total = g.difficulty.dimensions().2 as isize;
    let flags = g.flagged.iter().filter(|&&f| f).count() as isize;
    let remaining = (mines_total - flags).max(0);
    let secs = g.elapsed as u32;
    let time_str = format!("{:02}:{:02}", secs / 60, secs % 60);
    let status = if g.timed_out {
        "时间到！已标出雷位，× 为错旗"
    } else if g.lost {
        "踩到地雷啦！点重开再来一局"
    } else if g.won {
        "太棒了！全部安全格已找出"
    } else {
        "点数字可自动展开周围格 · 首击必开安全区"
    };

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(if portrait { 12. } else { 14. })),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(WARM_PAPER),
        ))
        .with_children(|root| {
            if portrait {
                root.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|top| {
                    toy_back_button(top, art, true);
                    toy_title_pill(top, art, "扫雷", 16.);
                    toy_stat_pill(
                        top,
                        art,
                        format!("雷 {} · {}", remaining, time_str),
                        13.,
                        WARM_ACCENT_TEXT,
                        false,
                    );
                });
                root.spawn((
                    Node {
                        width: Val::Percent(100.),
                        padding: UiRect::all(Val::Px(3.)),
                        column_gap: Val::Px(4.),
                        border: UiRect::all(Val::Px(2.)),
                        ..row()
                    },
                    BackgroundColor(WARM_SEG_BG),
                    BorderColor(WARM_SEG_BORDER),
                    BorderRadius::all(Val::Px(13.)),
                ))
                .with_children(|seg| {
                    for (diff, title) in [
                        (MineDifficulty::Easy, "初级 9×9"),
                        (MineDifficulty::Normal, "中级 16×16"),
                        (MineDifficulty::Hard, "高级 30×16"),
                    ] {
                        seg_button(
                            seg,
                            art,
                            title,
                            Action::MineDifficulty(diff),
                            g.difficulty == diff,
                            30.,
                            12.5,
                        );
                    }
                });
                let board_max_w = (width - 28.).max(60.);
                let board_max_h = (height - 235.).max(80.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|center| {
                    spawn_minesweeper_board(
                        center,
                        g,
                        art,
                        board_max_w,
                        board_max_h,
                        g.width > g.height,
                    );
                });
                toy_hint_strip(root, art, status, 12.5);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|bar| {
                    let reveal_action = if g.flag_mode {
                        Some(Action::MineToggleFlag)
                    } else {
                        None
                    };
                    let flag_action = if !g.flag_mode {
                        Some(Action::MineToggleFlag)
                    } else {
                        None
                    };
                    toy_button(
                        bar,
                        art,
                        "翻开模式",
                        reveal_action,
                        Val::Percent(37.),
                        44.,
                        14.,
                        if !g.flag_mode {
                            ToyTone::Active
                        } else {
                            ToyTone::Cream
                        },
                    );
                    toy_button(
                        bar,
                        art,
                        "插旗标记",
                        flag_action,
                        Val::Percent(37.),
                        44.,
                        14.,
                        if g.flag_mode {
                            ToyTone::Primary
                        } else {
                            ToyTone::Cream
                        },
                    );
                    toy_button(
                        bar,
                        art,
                        "重开",
                        Some(Action::MineReset),
                        Val::Percent(22.),
                        44.,
                        14.,
                        ToyTone::Danger,
                    );
                });
            } else {
                let left_w = (width * 0.24).clamp(175., 225.);
                let right_w = (width * 0.20).clamp(145., 185.);
                let board_w = (width - left_w - right_w - 56.).max(120.);
                let board_h = (height - 28.).max(120.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(14.),
                    ..row()
                })
                .with_children(|main| {
                    main.spawn(Node {
                        width: Val::Px(left_w),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(9.),
                        ..default()
                    })
                    .with_children(|left| {
                        left.spawn(Node {
                            width: Val::Percent(100.),
                            column_gap: Val::Px(8.),
                            align_items: AlignItems::Center,
                            ..row()
                        })
                        .with_children(|top| {
                            toy_back_button(top, art, false);
                            toy_title_pill(top, art, "扫雷", 16.);
                        });
                        toy_stat_row(
                            left,
                            art,
                            "剩余地雷",
                            format!("{} 颗", remaining),
                            WARM_ACCENT_TEXT,
                            13.,
                            false,
                        );
                        toy_stat_row(
                            left,
                            art,
                            "本局用时",
                            time_str.clone(),
                            WARM_GREEN_TEXT,
                            13.,
                            false,
                        );
                        left.spawn((
                            Node {
                                width: Val::Percent(100.),
                                padding: UiRect::all(Val::Px(4.)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.),
                                border: UiRect::all(Val::Px(2.)),
                                ..default()
                            },
                            BackgroundColor(WARM_SEG_BG),
                            BorderColor(WARM_SEG_BORDER),
                            BorderRadius::all(Val::Px(14.)),
                        ))
                        .with_children(|seg| {
                            for (diff, title) in [
                                (MineDifficulty::Easy, "初级 · 9×9 (10雷)"),
                                (MineDifficulty::Normal, "中级 · 16×16 (40雷)"),
                                (MineDifficulty::Hard, "高级 · 30×16 (99雷)"),
                            ] {
                                seg_button(
                                    seg,
                                    art,
                                    title,
                                    Action::MineDifficulty(diff),
                                    g.difficulty == diff,
                                    28.,
                                    12.,
                                );
                            }
                        });
                    });
                    spawn_minesweeper_board(main, g, art, board_w, board_h, false);
                    main.spawn(Node {
                        width: Val::Px(right_w),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.),
                        ..default()
                    })
                    .with_children(|right| {
                        let reveal_action = if g.flag_mode {
                            Some(Action::MineToggleFlag)
                        } else {
                            None
                        };
                        let flag_action = if !g.flag_mode {
                            Some(Action::MineToggleFlag)
                        } else {
                            None
                        };
                        toy_button(
                            right,
                            art,
                            "翻开模式",
                            reveal_action,
                            Val::Percent(100.),
                            44.,
                            14.,
                            if !g.flag_mode {
                                ToyTone::Active
                            } else {
                                ToyTone::Cream
                            },
                        );
                        toy_button(
                            right,
                            art,
                            "插旗标记",
                            flag_action,
                            Val::Percent(100.),
                            44.,
                            14.,
                            if g.flag_mode {
                                ToyTone::Primary
                            } else {
                                ToyTone::Cream
                            },
                        );
                        toy_button(
                            right,
                            art,
                            "重开本局",
                            Some(Action::MineReset),
                            Val::Percent(100.),
                            42.,
                            14.,
                            ToyTone::Danger,
                        );
                        toy_hint_strip(right, art, status, 11.5);
                    });
                });
            }
        });
}

// ============================================================================
// 2. SUDOKU (Warm Storybook Toy)
// ============================================================================
fn spawn_sudoku_board(
    parent: &mut ChildSpawnerCommands,
    g: &SudokuGame,
    art: &Art,
    board_side: f32,
) {
    let size = g.size;
    let (box_rows, box_cols) = SudokuGame::box_dimensions(size);
    let tray_pad = 8.;
    let grid_pad = 3.;
    let thin = 1.;
    let thick = 2.5;
    let extra_x = (size / box_cols - 1) as f32 * thick;
    let extra_y = (size / box_rows - 1) as f32 * thick;
    let avail = (board_side - tray_pad * 2. - grid_pad * 2. - 10.).max(40.);
    let cell = ((avail - (size - 1) as f32 * thin - extra_x.max(extra_y)) / size as f32).max(10.);
    let font_size = (cell * 0.56).clamp(11., 28.);
    let sel_rc = g.selected.map(|i| (i / size, i % size));

    parent
        .spawn((
            Node {
                padding: UiRect::all(Val::Px(tray_pad)),
                border: toy_tray_border(),
                ..default()
            },
            BackgroundColor(WARM_TRAY_BG),
            BorderColor(WARM_TRAY_BORDER),
            BorderRadius::all(Val::Px(18.)),
        ))
        .with_children(|tray| {
            tray.spawn((
                Node {
                    padding: UiRect::all(Val::Px(grid_pad)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(thin),
                    ..default()
                },
                BackgroundColor(WARM_TRAY_BORDER),
                BorderRadius::all(Val::Px(11.)),
            ))
            .with_children(|grid| {
                for r in 0..size {
                    let row_margin_b = if (r + 1) % box_rows == 0 && r + 1 < size {
                        thick
                    } else {
                        0.
                    };
                    grid.spawn(Node {
                        column_gap: Val::Px(thin),
                        margin: UiRect::bottom(Val::Px(row_margin_b)),
                        ..row()
                    })
                    .with_children(|line| {
                        for c in 0..size {
                            let idx = r * size + c;
                            let val = g.cells[idx];
                            let given = g.is_given(idx);
                            let selected = g.selected == Some(idx);
                            let box_alt = ((r / box_rows) + (c / box_cols)) % 2 == 1;
                            let peer = sel_rc.is_some_and(|(sr, sc)| {
                                sr == r
                                    || sc == c
                                    || (sr / box_rows == r / box_rows
                                        && sc / box_cols == c / box_cols)
                            });
                            let sel_val = g.selected.map(|si| g.cells[si]).filter(|&v| v > 0);
                            let same_num = val > 0 && sel_val == Some(val);
                            let bg = if selected {
                                WARM_ORANGE
                            } else if same_num {
                                Color::srgb_u8(248, 212, 140)
                            } else if peer {
                                Color::srgb_u8(252, 233, 197)
                            } else if box_alt {
                                Color::srgb_u8(247, 236, 218)
                            } else {
                                WARM_CARD
                            };
                            let fg = if selected {
                                Color::WHITE
                            } else if given {
                                WARM_INK
                            } else {
                                Color::srgb_u8(46, 110, 181)
                            };
                            let col_margin_r = if (c + 1) % box_cols == 0 && c + 1 < size {
                                thick
                            } else {
                                0.
                            };
                            line.spawn((
                                Button,
                                Action::SudokuSelect(idx),
                                ButtonTone(bg),
                                Node {
                                    width: Val::Px(cell),
                                    height: Val::Px(cell),
                                    margin: UiRect::right(Val::Px(col_margin_r)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(bg),
                                BorderRadius::all(Val::Px(if selected { 5. } else { 2. })),
                            ))
                            .with_children(|tile| {
                                if val > 0 {
                                    tile.spawn((
                                        Text::new(val.to_string()),
                                        TextFont {
                                            font: art.font.clone(),
                                            font_size,
                                            ..default()
                                        },
                                        TextColor(fg),
                                    ));
                                } else if g.notes[idx] != 0 {
                                    let picks: Vec<String> = (1..=size as u8)
                                        .filter(|&d| (g.notes[idx] & (1 << (d - 1))) != 0)
                                        .map(|d| d.to_string())
                                        .collect();
                                    let notes_txt = picks
                                        .chunks(3)
                                        .map(|chunk| chunk.join(""))
                                        .collect::<Vec<_>>()
                                        .join("\n");
                                    tile.spawn((
                                        Text::new(notes_txt),
                                        TextFont {
                                            font: art.font.clone(),
                                            font_size: (cell * 0.25).clamp(7.5, 11.),
                                            ..default()
                                        },
                                        TextColor(WARM_MUTED),
                                    ));
                                }
                            });
                        }
                    });
                }
            });
        });
}

fn spawn_sudoku_controls(
    parent: &mut ChildSpawnerCommands,
    g: &SudokuGame,
    art: &Art,
    key_h: f32,
    tool_h: f32,
) {
    let tool_fs = 15.;
    let key_fs = 22.;
    let new_fs = 15.5;
    parent
        .spawn(Node {
            width: Val::Percent(100.),
            column_gap: Val::Px(8.),
            ..row()
        })
        .with_children(|tools| {
            toy_button(
                tools,
                art,
                "笔记",
                Some(Action::SudokuToggleNotes),
                Val::Percent(23.5),
                tool_h,
                tool_fs,
                if g.note_mode {
                    ToyTone::Active
                } else {
                    ToyTone::Cream
                },
            );
            toy_button(
                tools,
                art,
                "清除",
                Some(Action::SudokuClear),
                Val::Percent(23.5),
                tool_h,
                tool_fs,
                ToyTone::Cream,
            );
            toy_button(
                tools,
                art,
                "提示",
                Some(Action::SudokuHint),
                Val::Percent(23.5),
                tool_h,
                tool_fs,
                ToyTone::Cream,
            );
            toy_button(
                tools,
                art,
                "重开",
                Some(Action::SudokuReset),
                Val::Percent(23.5),
                tool_h,
                tool_fs,
                ToyTone::Danger,
            );
        });
    let digits = g.size as u8;
    let row1_end = digits.min(5);
    parent
        .spawn(Node {
            width: Val::Percent(100.),
            column_gap: Val::Px(8.),
            ..row()
        })
        .with_children(|r1| {
            for d in 1..=row1_end {
                let done = g.cells.iter().filter(|&&v| v == d).count() >= g.size;
                toy_button(
                    r1,
                    art,
                    d.to_string(),
                    Some(Action::SudokuDigit(d)),
                    Val::Percent(18.6),
                    key_h,
                    key_fs,
                    if done { ToyTone::Disabled } else { ToyTone::Cream },
                );
            }
            if digits <= 4 {
                toy_button(
                    r1,
                    art,
                    "换题",
                    Some(Action::SudokuNew),
                    Val::Percent(18.6),
                    key_h,
                    new_fs,
                    ToyTone::Primary,
                );
            }
        });
    if digits > 5 {
        parent
            .spawn(Node {
                width: Val::Percent(100.),
                column_gap: Val::Px(8.),
                ..row()
            })
            .with_children(|r2| {
                for d in 6..=digits {
                    let done = g.cells.iter().filter(|&&v| v == d).count() >= g.size;
                    toy_button(
                        r2,
                        art,
                        d.to_string(),
                        Some(Action::SudokuDigit(d)),
                        Val::Percent(18.6),
                        key_h,
                        key_fs,
                        if done { ToyTone::Disabled } else { ToyTone::Cream },
                    );
                }
                toy_button(
                    r2,
                    art,
                    "换题",
                    Some(Action::SudokuNew),
                    Val::Percent(18.6),
                    key_h,
                    new_fs,
                    ToyTone::Primary,
                );
            });
    }
}

pub(super) fn sudoku_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let g = &s.sudoku;
    let portrait = width <= height;
    let clock = g.clock_label();
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(if portrait { 12. } else { 14. })),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(9.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(WARM_PAPER),
        ))
        .with_children(|root| {
            if portrait {
                root.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|top| {
                    toy_back_button(top, art, true);
                    toy_title_pill(top, art, "数独乐园", 16.);
                    toy_stat_pill(top, art, clock.clone(), 13., WARM_GREEN_TEXT, true);
                });
                root.spawn(Node {
                    width: Val::Percent(100.),
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|bar| {
                    bar.spawn((
                        Node {
                            flex_grow: 1.2,
                            flex_basis: Val::Px(0.),
                            padding: UiRect::all(Val::Px(3.)),
                            column_gap: Val::Px(3.),
                            border: UiRect::all(Val::Px(2.)),
                            ..row()
                        },
                        BackgroundColor(WARM_SEG_BG),
                        BorderColor(WARM_SEG_BORDER),
                        BorderRadius::all(Val::Px(13.)),
                    ))
                    .with_children(|seg| {
                        for (sz, txt) in [(4, "4×4"), (6, "6×6"), (9, "9×9")] {
                            seg_button(seg, art, txt, Action::SudokuSize(sz), g.size == sz, 28., 12.5);
                        }
                    });
                    bar.spawn((
                        Node {
                            flex_grow: 1.,
                            flex_basis: Val::Px(0.),
                            padding: UiRect::all(Val::Px(3.)),
                            column_gap: Val::Px(3.),
                            border: UiRect::all(Val::Px(2.)),
                            ..row()
                        },
                        BackgroundColor(WARM_SEG_BG),
                        BorderColor(WARM_SEG_BORDER),
                        BorderRadius::all(Val::Px(13.)),
                    ))
                    .with_children(|seg| {
                        seg_button(
                            seg,
                            art,
                            "标准",
                            Action::SudokuDifficulty(SudokuDifficulty::Medium),
                            g.difficulty == SudokuDifficulty::Medium,
                            28.,
                            12.5,
                        );
                        seg_button(
                            seg,
                            art,
                            "进阶",
                            Action::SudokuDifficulty(SudokuDifficulty::Advanced),
                            g.difficulty == SudokuDifficulty::Advanced,
                            28.,
                            12.5,
                        );
                    });
                });
                let side = (width - 28.).min(height - 320.).max(160.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|center| spawn_sudoku_board(center, g, art, side));
                if g.won || g.failed {
                    toy_hint_strip(root, art, g.progress_label(), 13.);
                }
                let p_key_h = ((height - 460.) * 0.16).clamp(48., 58.);
                let p_tool_h = (p_key_h - 8.).clamp(42., 48.);
                spawn_sudoku_controls(root, g, art, p_key_h, p_tool_h);
            } else {
                let side = (height - 26.).min(width * 0.45).max(160.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(18.),
                    ..row()
                })
                .with_children(|main| {
                    spawn_sudoku_board(main, g, art, side);
                    main.spawn(Node {
                        flex_grow: 1.,
                        flex_basis: Val::Px(0.),
                        min_width: Val::Px(0.),
                        height: Val::Px(side),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        row_gap: Val::Px(8.),
                        ..default()
                    })
                    .with_children(|right| {
                        right
                            .spawn(Node {
                                width: Val::Percent(100.),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.),
                                ..row()
                            })
                            .with_children(|top| {
                                toy_back_button(top, art, false);
                                toy_title_pill(top, art, "数独乐园", 16.);
                                toy_stat_pill(top, art, clock.clone(), 13., WARM_GREEN_TEXT, true);
                            });
                        right
                            .spawn(Node {
                                width: Val::Percent(100.),
                                column_gap: Val::Px(8.),
                                ..row()
                            })
                            .with_children(|bar| {
                                bar.spawn((
                                    Node {
                                        flex_grow: 1.2,
                                        flex_basis: Val::Px(0.),
                                        padding: UiRect::all(Val::Px(3.)),
                                        column_gap: Val::Px(3.),
                                        border: UiRect::all(Val::Px(2.)),
                                        ..row()
                                    },
                                    BackgroundColor(WARM_SEG_BG),
                                    BorderColor(WARM_SEG_BORDER),
                                    BorderRadius::all(Val::Px(13.)),
                                ))
                                .with_children(|seg| {
                                    for (sz, txt) in [(4, "4×4"), (6, "6×6"), (9, "9×9")] {
                                        seg_button(
                                            seg,
                                            art,
                                            txt,
                                            Action::SudokuSize(sz),
                                            g.size == sz,
                                            28.,
                                            12.5,
                                        );
                                    }
                                });
                                bar.spawn((
                                    Node {
                                        flex_grow: 1.,
                                        flex_basis: Val::Px(0.),
                                        padding: UiRect::all(Val::Px(3.)),
                                        column_gap: Val::Px(3.),
                                        border: UiRect::all(Val::Px(2.)),
                                        ..row()
                                    },
                                    BackgroundColor(WARM_SEG_BG),
                                    BorderColor(WARM_SEG_BORDER),
                                    BorderRadius::all(Val::Px(13.)),
                                ))
                                .with_children(|seg| {
                                    seg_button(
                                        seg,
                                        art,
                                        "标准",
                                        Action::SudokuDifficulty(SudokuDifficulty::Medium),
                                        g.difficulty == SudokuDifficulty::Medium,
                                        28.,
                                        12.5,
                                    );
                                    seg_button(
                                        seg,
                                        art,
                                        "进阶",
                                        Action::SudokuDifficulty(SudokuDifficulty::Advanced),
                                        g.difficulty == SudokuDifficulty::Advanced,
                                        28.,
                                        12.5,
                                    );
                                });
                            });
                        let l_key_h = ((side - 160.) / 3.1).clamp(44., 56.);
                        let l_tool_h = (l_key_h - 8.).clamp(38., 46.);
                        spawn_sudoku_controls(right, g, art, l_key_h, l_tool_h);
                        if g.won || g.failed {
                            toy_hint_strip(right, art, g.progress_label(), 12.5);
                        }
                    });
                });
            }
        });
}

// ============================================================================
// 3. CLASSIC 2048 (Warm Storybook Toy)
// ============================================================================
fn tile_2048_style(value: u16) -> (Color, Color, Color) {
    match value {
        0 => (
            Color::srgb_u8(231, 213, 185),
            Color::srgb_u8(211, 188, 154),
            WARM_MUTED,
        ),
        2 => (
            Color::srgb_u8(255, 253, 248),
            Color::srgb_u8(222, 199, 164),
            WARM_INK,
        ),
        4 => (
            Color::srgb_u8(253, 236, 200),
            Color::srgb_u8(223, 192, 134),
            WARM_INK,
        ),
        8 => (
            Color::srgb_u8(248, 184, 120),
            Color::srgb_u8(210, 138, 72),
            Color::WHITE,
        ),
        16 => (
            Color::srgb_u8(243, 146, 82),
            Color::srgb_u8(201, 106, 45),
            Color::WHITE,
        ),
        32 => (
            Color::srgb_u8(235, 110, 88),
            Color::srgb_u8(188, 72, 53),
            Color::WHITE,
        ),
        64 => (
            Color::srgb_u8(223, 80, 67),
            Color::srgb_u8(170, 46, 35),
            Color::WHITE,
        ),
        128 => (
            Color::srgb_u8(245, 202, 92),
            Color::srgb_u8(201, 154, 43),
            Color::WHITE,
        ),
        256 => (
            Color::srgb_u8(242, 188, 61),
            Color::srgb_u8(196, 141, 26),
            Color::WHITE,
        ),
        512 => (
            Color::srgb_u8(238, 170, 37),
            Color::srgb_u8(188, 125, 15),
            Color::WHITE,
        ),
        1024 => (
            Color::srgb_u8(92, 178, 123),
            Color::srgb_u8(58, 131, 84),
            Color::WHITE,
        ),
        _ => (
            Color::srgb_u8(75, 132, 184),
            Color::srgb_u8(47, 92, 134),
            Color::WHITE,
        ),
    }
}

fn spawn_2048_board(parent: &mut ChildSpawnerCommands, g: &Classic2048Game, art: &Art, side: f32) {
    let pad = 11.;
    let gap = 9.;
    let cell = ((side - pad * 2. - gap * 3. - 8.) / 4.).max(32.);
    parent
        .spawn((
            ClassicBoard,
            Node {
                padding: UiRect::all(Val::Px(pad)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(gap),
                border: toy_tray_border(),
                ..default()
            },
            BackgroundColor(WARM_TRAY_BG),
            BorderColor(WARM_TRAY_BORDER),
            BorderRadius::all(Val::Px(20.)),
        ))
        .with_children(|tray| {
            for r in 0..4 {
                tray.spawn(Node {
                    column_gap: Val::Px(gap),
                    ..row()
                })
                .with_children(|line| {
                    for c in 0..4 {
                        let v = g.cells[r * 4 + c];
                        let (bg, border, fg) = tile_2048_style(v);
                        let fs = cell
                            * if v < 100 {
                                0.42
                            } else if v < 1000 {
                                0.34
                            } else {
                                0.27
                            };
                        line.spawn((
                            Node {
                                width: Val::Px(cell),
                                height: Val::Px(cell),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect {
                                    left: Val::Px(1.5),
                                    right: Val::Px(1.5),
                                    top: Val::Px(1.5),
                                    bottom: Val::Px(if v > 0 { 4.5 } else { 1.5 }),
                                },
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor(border),
                            BorderRadius::all(Val::Px(13.)),
                        ))
                        .with_children(|tile| {
                            if v > 0 {
                                tile.spawn((
                                    Text::new(v.to_string()),
                                    TextFont {
                                        font: art.font.clone(),
                                        font_size: fs.clamp(14., 36.),
                                        ..default()
                                    },
                                    TextColor(fg),
                                ));
                            }
                        });
                    }
                });
            }
        });
}

pub(super) fn classic_2048_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let g = &s.classic_2048;
    let portrait = width <= height;
    let highest = g.cells.iter().copied().max().unwrap_or(0);
    let target = if highest < 128 {
        128
    } else if highest < 512 {
        512
    } else {
        2048
    };
    let hint = if g.over {
        "棋盘已满！点重开挑战更高分".to_owned()
    } else if g.won {
        "恭喜达成 2048！可继续冲刺更高分或重开".to_owned()
    } else {
        format!("滑动棋盘合并同色数字积木 · 当前目标 {}", target)
    };
    let undo_label = format!("撤销 ({}/1)", g.undo_remaining());
    let undo_action = g.can_undo().then_some(Action::ClassicUndo);
    let undo_tone = if g.can_undo() {
        ToyTone::Cream
    } else {
        ToyTone::Disabled
    };

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(if portrait { 14. } else { 16. })),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(12.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(WARM_PAPER),
        ))
        .with_children(|root| {
            if portrait {
                root.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|top| {
                    toy_back_button(top, art, true);
                    toy_title_pill(top, art, "经典 2048", 16.);
                    toy_stat_pill(top, art, format!("目标 {}", target), 13., WARM_ACCENT_TEXT, false);
                });
                root.spawn(Node {
                    width: Val::Percent(100.),
                    column_gap: Val::Px(10.),
                    ..row()
                })
                .with_children(|scores| {
                    for (title, val, color) in [
                        ("当前分数", g.score.to_string(), WARM_INK),
                        ("历史最高", g.best.to_string(), WARM_ACCENT_TEXT),
                    ] {
                        scores
                            .spawn((
                                Node {
                                    flex_grow: 1.,
                                    flex_basis: Val::Px(0.),
                                    padding: UiRect::axes(Val::Px(10.), Val::Px(8.)),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    row_gap: Val::Px(2.),
                                    border: UiRect::all(Val::Px(2.)),
                                    ..default()
                                },
                                BackgroundColor(WARM_CARD),
                                BorderColor(WARM_CARD_BORDER),
                                BorderRadius::all(Val::Px(14.)),
                            ))
                            .with_children(|card| {
                                label(card, art, title, 12., WARM_MUTED);
                                label(card, art, val, 22., color);
                            });
                    }
                });
                let side = (width - 32.).min(height - 290.).max(180.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|center| spawn_2048_board(center, g, art, side));
                toy_hint_strip(root, art, hint, 12.5);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    column_gap: Val::Px(12.),
                    ..row()
                })
                .with_children(|bar| {
                    toy_button(bar, art, undo_label, undo_action, Val::Percent(48.), 46., 14.5, undo_tone);
                    toy_button(
                        bar,
                        art,
                        "重开本局",
                        Some(Action::ClassicReset),
                        Val::Percent(48.),
                        46.,
                        14.5,
                        ToyTone::Danger,
                    );
                });
            } else {
                let side = (height - 32.).min(width * 0.46).max(200.);
                let left_w = (width * 0.24).clamp(170., 215.);
                let right_w = (width * 0.21).clamp(150., 185.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(20.),
                    ..row()
                })
                .with_children(|main| {
                    main.spawn(Node {
                        width: Val::Px(left_w),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(10.),
                        ..default()
                    })
                    .with_children(|left| {
                        toy_back_button(left, art, false);
                        toy_title_pill(left, art, "经典 2048", 18.);
                        toy_stat_row(left, art, "当前分数", g.score.to_string(), WARM_INK, 14., false);
                        toy_stat_row(left, art, "历史最高", g.best.to_string(), WARM_ACCENT_TEXT, 14., false);
                        toy_stat_row(left, art, "本局目标", target.to_string(), WARM_GREEN_TEXT, 14., false);
                    });
                    spawn_2048_board(main, g, art, side);
                    main.spawn(Node {
                        width: Val::Px(right_w),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.),
                        ..default()
                    })
                    .with_children(|right| {
                        toy_button(right, art, undo_label, undo_action, Val::Percent(100.), 48., 14., undo_tone);
                        toy_button(
                            right,
                            art,
                            "重开本局",
                            Some(Action::ClassicReset),
                            Val::Percent(100.),
                            48.,
                            14.,
                            ToyTone::Danger,
                        );
                        toy_hint_strip(right, art, hint, 12.);
                    });
                });
            }
        });
}

// ============================================================================
// 4. KLOTSKI (Warm Storybook Toy)
// ============================================================================
fn klotski_piece_colors(label: &str) -> (Color, Color) {
    match label {
        "曹操" => (Color::srgb_u8(224, 85, 71), Color::srgb_u8(169, 51, 39)),
        "关羽" => (Color::srgb_u8(78, 159, 110), Color::srgb_u8(49, 112, 74)),
        "张飞" => (Color::srgb_u8(75, 132, 184), Color::srgb_u8(47, 92, 134)),
        "赵云" => (Color::srgb_u8(233, 154, 59), Color::srgb_u8(184, 112, 29)),
        "马超" => (Color::srgb_u8(125, 108, 184), Color::srgb_u8(86, 71, 139)),
        "黄忠" => (Color::srgb_u8(90, 164, 164), Color::srgb_u8(56, 118, 118)),
        _ => (Color::srgb_u8(235, 196, 99), Color::srgb_u8(190, 148, 51)),
    }
}

fn spawn_klotski_board(parent: &mut ChildSpawnerCommands, g: &KlotskiGame, art: &Art, cell: f32) {
    let bw = cell * 4.;
    let bh = cell * 5.;
    parent
        .spawn((
            Node {
                padding: UiRect {
                    left: Val::Px(10.),
                    right: Val::Px(10.),
                    top: Val::Px(10.),
                    bottom: Val::Px(16.),
                },
                border: toy_tray_border(),
                ..default()
            },
            BackgroundColor(WARM_TRAY_BG),
            BorderColor(WARM_TRAY_BORDER),
            BorderRadius::all(Val::Px(20.)),
        ))
        .with_children(|tray| {
            tray.spawn((
                KlotskiBoard,
                Node {
                    width: Val::Px(bw),
                    height: Val::Px(bh),
                    position_type: PositionType::Relative,
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(239, 224, 194)),
                BorderRadius::all(Val::Px(12.)),
            ))
            .with_children(|board| {
                for (i, piece) in g.pieces.iter().enumerate() {
                    let (bg, dark) = klotski_piece_colors(piece.label);
                    let selected = i == g.selected;
                    let pad = 3.;
                    let fs = (cell * if piece.w == 2 { 0.36 } else { 0.28 }).clamp(12., 28.);
                    board
                        .spawn((
                            Button,
                            Action::KlotskiSelect(i),
                            ButtonTone(bg),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(piece.x as f32 * cell + pad),
                                top: Val::Px(piece.y as f32 * cell + pad),
                                width: Val::Px(piece.w as f32 * cell - pad * 2.),
                                height: Val::Px(piece.h as f32 * cell - pad * 2.),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect {
                                    left: Val::Px(if selected { 3. } else { 2. }),
                                    right: Val::Px(if selected { 3. } else { 2. }),
                                    top: Val::Px(if selected { 3. } else { 2. }),
                                    bottom: Val::Px(5.),
                                },
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor(if selected {
                                Color::srgb_u8(255, 226, 122)
                            } else {
                                dark
                            }),
                            BorderRadius::all(Val::Px(11.)),
                        ))
                        .with_children(|tile| {
                            tile.spawn((
                                Text::new(piece.label),
                                TextFont {
                                    font: art.font.clone(),
                                    font_size: fs,
                                    ..default()
                                },
                                TextColor(Color::srgb_u8(255, 253, 247)),
                            ));
                        });
                }
                board
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(cell),
                            bottom: Val::Px(-12.),
                            width: Val::Px(cell * 2.),
                            height: Val::Px(22.),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(2.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u8(242, 184, 48)),
                        BorderColor(Color::srgb_u8(168, 118, 17)),
                        BorderRadius::all(Val::Px(8.)),
                    ))
                    .with_children(|exit| {
                        label(exit, art, "▼ 出口 ▼", 12., WARM_INK);
                    });
            });
        });
}

pub(super) fn klotski_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let g = &s.klotski;
    let portrait = width <= height;
    let best_str = g
        .best_move(g.variant)
        .map_or("未通关".to_owned(), |m| format!("{} 步", m));
    let undo_action = g.can_undo().then_some(Action::KlotskiUndo);
    let undo_tone = if g.can_undo() {
        ToyTone::Cream
    } else {
        ToyTone::Disabled
    };
    let status = if g.won {
        if g.variant == 2 && g.moves <= 130 {
            format!("{} 步成功出阵 · 达成 130 步挑战！", g.moves)
        } else {
            format!("{} 步成功出阵！", g.moves)
        }
    } else {
        "支持直接滑动棋子，让曹操从正中出口脱身".to_owned()
    };

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(if portrait { 12. } else { 14. })),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(WARM_PAPER),
        ))
        .with_children(|root| {
            if portrait {
                root.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|top| {
                    toy_back_button(top, art, true);
                    toy_title_pill(top, art, "华容道", 16.);
                    toy_stat_pill(top, art, format!("步数 {}", g.moves), 13., WARM_ACCENT_TEXT, false);
                });
                root.spawn((
                    Node {
                        width: Val::Percent(100.),
                        padding: UiRect::all(Val::Px(3.)),
                        column_gap: Val::Px(4.),
                        border: UiRect::all(Val::Px(2.)),
                        ..row()
                    },
                    BackgroundColor(WARM_SEG_BG),
                    BorderColor(WARM_SEG_BORDER),
                    BorderRadius::all(Val::Px(13.)),
                ))
                .with_children(|seg| {
                    for (i, title) in ["练习", "经典布局", "步数 ≤130"].into_iter().enumerate() {
                        seg_button(
                            seg,
                            art,
                            title,
                            Action::KlotskiVariant(i as u8),
                            g.variant == i as u8,
                            29.,
                            12.5,
                        );
                    }
                });
                let cell = ((width - 52.) / 4.).min((height - 275.) / 5.).clamp(34., 82.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|center| spawn_klotski_board(center, g, art, cell));
                if g.won {
                    toy_hint_strip(root, art, status, 13.);
                }
                root.spawn(Node {
                    width: Val::Percent(100.),
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|dirs| {
                    for (sym, dx, dy) in [("◀", -1, 0), ("▲", 0, -1), ("▼", 0, 1), ("▶", 1, 0)] {
                        toy_button(
                            dirs,
                            art,
                            sym,
                            Some(Action::KlotskiMove(dx, dy)),
                            Val::Percent(23.5),
                            42.,
                            16.,
                            ToyTone::Cream,
                        );
                    }
                });
                root.spawn(Node {
                    width: Val::Percent(100.),
                    column_gap: Val::Px(10.),
                    ..row()
                })
                .with_children(|bar| {
                    toy_button(bar, art, "撤销一步", undo_action, Val::Percent(48.5), 44., 14., undo_tone);
                    toy_button(
                        bar,
                        art,
                        "重开本局",
                        Some(Action::KlotskiReset),
                        Val::Percent(48.5),
                        44.,
                        14.,
                        ToyTone::Danger,
                    );
                });
            } else {
                let cell = ((height - 54.) / 5.).min((width - 420.) / 4.).clamp(36., 76.);
                let left_w = (width * 0.25).clamp(180., 220.);
                let right_w = (width * 0.22).clamp(160., 190.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(18.),
                    ..row()
                })
                .with_children(|main| {
                    main.spawn(Node {
                        width: Val::Px(left_w),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(9.),
                        ..default()
                    })
                    .with_children(|left| {
                        left.spawn(Node {
                            width: Val::Percent(100.),
                            column_gap: Val::Px(8.),
                            align_items: AlignItems::Center,
                            ..row()
                        })
                        .with_children(|top| {
                            toy_back_button(top, art, false);
                            toy_title_pill(top, art, "华容道", 16.);
                        });
                        left.spawn((
                            Node {
                                width: Val::Percent(100.),
                                padding: UiRect::all(Val::Px(4.)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(4.),
                                border: UiRect::all(Val::Px(2.)),
                                ..default()
                            },
                            BackgroundColor(WARM_SEG_BG),
                            BorderColor(WARM_SEG_BORDER),
                            BorderRadius::all(Val::Px(14.)),
                        ))
                        .with_children(|seg| {
                            for (i, title) in [
                                "三块练习",
                                "经典 · 横刀立马",
                                "步数挑战 · ≤130步",
                            ]
                            .into_iter()
                            .enumerate()
                            {
                                seg_button(
                                    seg,
                                    art,
                                    title,
                                    Action::KlotskiVariant(i as u8),
                                    g.variant == i as u8,
                                    28.,
                                    12.,
                                );
                            }
                        });
                        toy_stat_row(
                            left,
                            art,
                            "当前步数",
                            format!("{} 步", g.moves),
                            WARM_ACCENT_TEXT,
                            13.,
                            false,
                        );
                        toy_stat_row(left, art, "最佳纪录", best_str, WARM_GREEN_TEXT, 13., false);
                    });
                    spawn_klotski_board(main, g, art, cell);
                    main.spawn(Node {
                        width: Val::Px(right_w),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(9.),
                        ..default()
                    })
                    .with_children(|right| {
                        spawn_cross_dpad(
                            right,
                            art,
                            48.,
                            Action::KlotskiMove(0, -1),
                            Action::KlotskiMove(-1, 0),
                            Action::KlotskiMove(0, 1),
                            Action::KlotskiMove(1, 0),
                        );
                        toy_button(right, art, "撤销一步", undo_action, Val::Percent(100.), 40., 13.5, undo_tone);
                        toy_button(
                            right,
                            art,
                            "重开本局",
                            Some(Action::KlotskiReset),
                            Val::Percent(100.),
                            40.,
                            13.5,
                            ToyTone::Danger,
                        );
                        toy_hint_strip(right, art, status, 11.5);
                    });
                });
            }
        });
}

fn spawn_cross_dpad(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    btn: f32,
    up: Action,
    left: Action,
    down: Action,
    right: Action,
) {
    parent
        .spawn(Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(6.),
            ..default()
        })
        .with_children(|pad| {
            toy_button(pad, art, "▲", Some(up), Val::Px(btn), btn - 4., 15., ToyTone::Cream);
            pad.spawn(Node {
                column_gap: Val::Px(6.),
                ..row()
            })
            .with_children(|mid| {
                toy_button(mid, art, "◀", Some(left), Val::Px(btn), btn - 4., 15., ToyTone::Cream);
                toy_button(mid, art, "▼", Some(down), Val::Px(btn), btn - 4., 15., ToyTone::Cream);
                toy_button(mid, art, "▶", Some(right), Val::Px(btn), btn - 4., 15., ToyTone::Cream);
            });
        });
}

// ============================================================================
// 5. SOKOBAN (Warm Storybook Toy)
// ============================================================================
fn spawn_sokoban_board(parent: &mut ChildSpawnerCommands, g: &SokobanGame, art: &Art, side: f32) {
    let pad = 9.;
    let gap = 3.;
    let cell = ((side - pad * 2. - gap * 7. - 8.) / 8.).max(20.);
    parent
        .spawn((
            SokobanBoard,
            Node {
                padding: UiRect::all(Val::Px(pad)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(gap),
                border: toy_tray_border(),
                ..default()
            },
            BackgroundColor(WARM_TRAY_BG),
            BorderColor(WARM_TRAY_BORDER),
            BorderRadius::all(Val::Px(20.)),
        ))
        .with_children(|tray| {
            for y in 0..8_i8 {
                tray.spawn(Node {
                    column_gap: Val::Px(gap),
                    ..row()
                })
                .with_children(|line| {
                    for x in 0..8_i8 {
                        let p = (x, y);
                        let is_wall = g.wall(p);
                        let is_crate = g.crates.contains(&p);
                        let is_player = g.player == p;
                        let is_target = g.target(p);
                        let is_dead = is_crate && g.is_dead_crate(p);
                        if is_wall {
                            line.spawn((
                                Node {
                                    width: Val::Px(cell),
                                    height: Val::Px(cell),
                                    border: UiRect {
                                        left: Val::Px(1.5),
                                        right: Val::Px(1.5),
                                        top: Val::Px(1.5),
                                        bottom: Val::Px(3.),
                                    },
                                    ..default()
                                },
                                BackgroundColor(Color::srgb_u8(154, 126, 96)),
                                BorderColor(Color::srgb_u8(99, 76, 53)),
                                BorderRadius::all(Val::Px(7.)),
                            ));
                        } else {
                            line.spawn((
                                Node {
                                    width: Val::Px(cell),
                                    height: Val::Px(cell),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgb_u8(243, 231, 206)),
                                BorderRadius::all(Val::Px(6.)),
                            ))
                            .with_children(|floor| {
                                if is_crate {
                                    let (bg, border, sym) = if is_target {
                                        (
                                            Color::srgb_u8(85, 166, 111),
                                            Color::srgb_u8(53, 118, 74),
                                            "✓",
                                        )
                                    } else if is_dead {
                                        (WARM_CORAL, WARM_CORAL_DARK, "!")
                                    } else {
                                        (
                                            Color::srgb_u8(233, 150, 61),
                                            Color::srgb_u8(176, 100, 25),
                                            "箱",
                                        )
                                    };
                                    floor
                                        .spawn((
                                            Node {
                                                width: Val::Px(cell - 5.),
                                                height: Val::Px(cell - 5.),
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                border: UiRect {
                                                    left: Val::Px(2.),
                                                    right: Val::Px(2.),
                                                    top: Val::Px(2.),
                                                    bottom: Val::Px(3.5),
                                                },
                                                ..default()
                                            },
                                            BackgroundColor(bg),
                                            BorderColor(border),
                                            BorderRadius::all(Val::Px(7.)),
                                        ))
                                        .with_children(|crate_box| {
                                            label(
                                                crate_box,
                                                art,
                                                sym,
                                                (cell * 0.44).clamp(11., 22.),
                                                Color::WHITE,
                                            );
                                        });
                                } else if is_player {
                                    floor
                                        .spawn((
                                            Node {
                                                width: Val::Px(cell - 5.),
                                                height: Val::Px(cell - 5.),
                                                align_items: AlignItems::Center,
                                                justify_content: JustifyContent::Center,
                                                border: UiRect {
                                                    left: Val::Px(2.),
                                                    right: Val::Px(2.),
                                                    top: Val::Px(2.),
                                                    bottom: Val::Px(3.5),
                                                },
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb_u8(75, 132, 184)),
                                            BorderColor(Color::srgb_u8(44, 89, 130)),
                                            BorderRadius::all(Val::Percent(50.)),
                                        ))
                                        .with_children(|worker| {
                                            label(
                                                worker,
                                                art,
                                                "我",
                                                (cell * 0.42).clamp(11., 20.),
                                                Color::WHITE,
                                            );
                                        });
                                } else if is_target {
                                    floor.spawn((
                                        Node {
                                            width: Val::Px((cell * 0.42).max(10.)),
                                            height: Val::Px((cell * 0.42).max(10.)),
                                            border: UiRect::all(Val::Px(2.)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb_u8(245, 200, 76)),
                                        BorderColor(Color::srgb_u8(201, 148, 25)),
                                        BorderRadius::all(Val::Percent(50.)),
                                    ));
                                }
                            });
                        }
                    }
                });
            }
        });
}

pub(super) fn sokoban_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let g = &s.sokoban;
    let portrait = width <= height;
    let level_title = format!("推箱子 · 第{}关", g.level + 1);
    let progress = format!("{} / {}", g.delivered(), g.crates.len());
    let undo_action = g.can_undo().then_some(Action::SokobanUndo);
    let undo_tone = if g.can_undo() {
        ToyTone::Cream
    } else {
        ToyTone::Disabled
    };
    let hint = if g.won {
        "太棒了！所有箱子都归位啦".to_owned()
    } else if !g.feedback.is_empty() {
        g.feedback.clone()
    } else {
        "滑动棋盘或点方向键推箱 · 归位箱子会变绿打勾".to_owned()
    };

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(if portrait { 12. } else { 14. })),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(WARM_PAPER),
        ))
        .with_children(|root| {
            if portrait {
                root.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|top| {
                    toy_back_button(top, art, true);
                    toy_title_pill(top, art, level_title.clone(), 15.5);
                    toy_stat_pill(top, art, format!("步数 {}", g.moves), 13., WARM_ACCENT_TEXT, false);
                });
                root.spawn(Node {
                    width: Val::Percent(100.),
                    column_gap: Val::Px(8.),
                    align_items: AlignItems::Center,
                    ..row()
                })
                .with_children(|sub| {
                    sub.spawn((
                        Node {
                            flex_grow: 1.,
                            flex_basis: Val::Px(0.),
                            min_width: Val::Px(0.),
                            padding: UiRect::axes(Val::Px(12.), Val::Px(7.)),
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(2.)),
                            ..default()
                        },
                        BackgroundColor(WARM_CARD),
                        BorderColor(WARM_CARD_BORDER),
                        BorderRadius::all(Val::Px(13.)),
                    ))
                    .with_children(|p| {
                        label(
                            p,
                            art,
                            format!("目标归位 {}", progress),
                            13.5,
                            WARM_GREEN_TEXT,
                        );
                    });
                    toy_button(
                        sub,
                        art,
                        format!("选关 ({}/6)", g.level + 1),
                        Some(Action::SokobanChoose),
                        Val::Px(108.),
                        36.,
                        13.,
                        ToyTone::Cream,
                    );
                });
                let side = (width - 28.).min(height - 300.).max(180.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|center| spawn_sokoban_board(center, g, art, side));
                toy_hint_strip(root, art, hint, 12.5);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(12.),
                    ..row()
                })
                .with_children(|bottom| {
                    spawn_cross_dpad(
                        bottom,
                        art,
                        50.,
                        Action::SokobanMove(0, -1),
                        Action::SokobanMove(-1, 0),
                        Action::SokobanMove(0, 1),
                        Action::SokobanMove(1, 0),
                    );
                    bottom
                        .spawn(Node {
                            flex_grow: 1.,
                            flex_basis: Val::Px(0.),
                            min_width: Val::Px(0.),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(8.),
                            ..default()
                        })
                        .with_children(|actions| {
                            if g.won {
                                toy_button(
                                    actions,
                                    art,
                                    if g.level + 1 < SOKOBAN_LEVELS.len() {
                                        "下一关"
                                    } else {
                                        "再来一遍"
                                    },
                                    Some(Action::SokobanNext),
                                    Val::Percent(100.),
                                    44.,
                                    14.5,
                                    ToyTone::Primary,
                                );
                            } else {
                                toy_button(
                                    actions,
                                    art,
                                    "撤销一步",
                                    undo_action,
                                    Val::Percent(100.),
                                    44.,
                                    14.,
                                    undo_tone,
                                );
                            }
                            toy_button(
                                actions,
                                art,
                                "重开本关",
                                Some(Action::SokobanReset),
                                Val::Percent(100.),
                                44.,
                                14.,
                                ToyTone::Danger,
                            );
                        });
                });
            } else {
                let side = (height - 28.).min(width * 0.45).max(180.);
                let left_w = (width * 0.24).clamp(175., 210.);
                let right_w = (width * 0.22).clamp(155., 185.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(18.),
                    ..row()
                })
                .with_children(|main| {
                    main.spawn(Node {
                        width: Val::Px(left_w),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(9.),
                        ..default()
                    })
                    .with_children(|left| {
                        toy_back_button(left, art, false);
                        toy_title_pill(left, art, level_title.clone(), 16.);
                        toy_stat_row(left, art, "箱子归位", progress.clone(), WARM_GREEN_TEXT, 13.5, false);
                        toy_stat_row(
                            left,
                            art,
                            "当前步数",
                            format!("{} 步", g.moves),
                            WARM_ACCENT_TEXT,
                            13.5,
                            false,
                        );
                        toy_button(
                            left,
                            art,
                            format!("切换关卡 ({}/6)", g.level + 1),
                            Some(Action::SokobanChoose),
                            Val::Percent(100.),
                            40.,
                            13.,
                            ToyTone::Cream,
                        );
                    });
                    spawn_sokoban_board(main, g, art, side);
                    main.spawn(Node {
                        width: Val::Px(right_w),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(9.),
                        ..default()
                    })
                    .with_children(|right| {
                        spawn_cross_dpad(
                            right,
                            art,
                            46.,
                            Action::SokobanMove(0, -1),
                            Action::SokobanMove(-1, 0),
                            Action::SokobanMove(0, 1),
                            Action::SokobanMove(1, 0),
                        );
                        if g.won {
                            toy_button(
                                right,
                                art,
                                if g.level + 1 < SOKOBAN_LEVELS.len() {
                                    "下一关"
                                } else {
                                    "再来一遍"
                                },
                                Some(Action::SokobanNext),
                                Val::Percent(100.),
                                40.,
                                14.,
                                ToyTone::Primary,
                            );
                        } else {
                            toy_button(
                                right,
                                art,
                                "撤销一步",
                                undo_action,
                                Val::Percent(100.),
                                40.,
                                13.5,
                                undo_tone,
                            );
                        }
                        toy_button(
                            right,
                            art,
                            "重开本关",
                            Some(Action::SokobanReset),
                            Val::Percent(100.),
                            40.,
                            13.5,
                            ToyTone::Danger,
                        );
                        toy_hint_strip(right, art, hint, 11.5);
                    });
                });
            }

            if g.choosing {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        top: Val::Px(0.),
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.16, 0.10, 0.06, 0.56)),
                    ZIndex(30),
                ))
                .with_children(|overlay| {
                    overlay
                        .spawn((
                            Node {
                                width: Val::Px((width - 48.).min(340.)),
                                padding: UiRect::all(Val::Px(16.)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(10.),
                                border: toy_tray_border(),
                                ..default()
                            },
                            BackgroundColor(WARM_PAPER),
                            BorderColor(WARM_TRAY_BORDER),
                            BorderRadius::all(Val::Px(20.)),
                        ))
                        .with_children(|card| {
                            label(card, art, "选择关卡", 18., WARM_INK);
                            for (i, (name, _)) in SOKOBAN_LEVELS.iter().enumerate() {
                                let done = g.completed_levels()[i];
                                let title = if done {
                                    format!("第{}关 · {}  ✓", i + 1, name)
                                } else {
                                    format!("第{}关 · {}", i + 1, name)
                                };
                                toy_button(
                                    card,
                                    art,
                                    title,
                                    Some(Action::SokobanLevel(i)),
                                    Val::Percent(100.),
                                    38.,
                                    13.5,
                                    if i == g.level {
                                        ToyTone::Primary
                                    } else if done {
                                        ToyTone::Active
                                    } else {
                                        ToyTone::Cream
                                    },
                                );
                            }
                            toy_button(
                                card,
                                art,
                                "返回本关",
                                Some(Action::SokobanChoose),
                                Val::Percent(100.),
                                38.,
                                13.5,
                                ToyTone::Cream,
                            );
                        });
                });
            }
        });
}

// ============================================================================
// 6. MAGIC SQUARE (Warm Storybook Toy)
// ============================================================================
fn spawn_magic_square_board(
    parent: &mut ChildSpawnerCommands,
    g: &MagicSquareGame,
    art: &Art,
    board_side: f32,
) {
    let pad = 10.;
    let gap = 8.;
    let cell = ((board_side - pad * 2. - gap * 2. - 8.) / 3.).max(32.);
    let fs = (cell * 0.36).clamp(16., 36.);

    parent
        .spawn((
            Node {
                padding: UiRect::all(Val::Px(pad)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(gap),
                border: toy_tray_border(),
                ..default()
            },
            BackgroundColor(WARM_TRAY_BG),
            BorderColor(WARM_TRAY_BORDER),
            BorderRadius::all(Val::Px(20.)),
        ))
        .with_children(|tray| {
            for r in 0..3 {
                tray.spawn(Node {
                    column_gap: Val::Px(gap),
                    ..row()
                })
                .with_children(|line| {
                    for c in 0..3 {
                        let idx = r * 3 + c;
                        let val = g.cell(idx);
                        let given = g.is_given(idx);
                        let selected = g.selected() == Some(idx);
                        let notes = g.note_mask(idx);
                        let (bg, border, fg) = if selected {
                            (WARM_ORANGE, WARM_ORANGE_DARK, Color::WHITE)
                        } else if given {
                            (
                                Color::srgb_u8(239, 224, 198),
                                Color::srgb_u8(198, 167, 125),
                                WARM_INK,
                            )
                        } else {
                            (
                                WARM_CARD,
                                Color::srgb_u8(212, 181, 141),
                                Color::srgb_u8(46, 110, 181),
                            )
                        };
                        line.spawn((
                            Button,
                            Action::MagicSquareSelect(idx),
                            ButtonTone(bg),
                            Node {
                                width: Val::Px(cell),
                                height: Val::Px(cell),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect {
                                    left: Val::Px(2.),
                                    right: Val::Px(2.),
                                    top: Val::Px(2.),
                                    bottom: Val::Px(4.5),
                                },
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor(border),
                            BorderRadius::all(Val::Px(14.)),
                        ))
                        .with_children(|tile| {
                            if val > 0 {
                                tile.spawn((
                                    Text::new(val.to_string()),
                                    TextFont {
                                        font: art.font.clone(),
                                        font_size: fs,
                                        ..default()
                                    },
                                    TextColor(fg),
                                ));
                            } else if notes != 0 {
                                let notes_txt: String = (1..=9u8)
                                    .filter(|&d| (notes & (1 << (d - 1))) != 0)
                                    .map(|d| d.to_string())
                                    .collect::<Vec<_>>()
                                    .join(" ");
                                tile.spawn((
                                    Text::new(notes_txt),
                                    TextFont {
                                        font: art.font.clone(),
                                        font_size: (cell * 0.22).clamp(9., 14.),
                                        ..default()
                                    },
                                    TextColor(if selected { Color::WHITE } else { WARM_MUTED }),
                                ));
                            }
                        });
                    }
                });
            }
        });
}

fn spawn_magic_square_controls(
    parent: &mut ChildSpawnerCommands,
    g: &MagicSquareGame,
    art: &Art,
    tool_h: f32,
    key_h: f32,
    action_h: f32,
) {
    parent
        .spawn(Node {
            width: Val::Percent(100.),
            column_gap: Val::Px(8.),
            ..row()
        })
        .with_children(|tools| {
            toy_button(
                tools,
                art,
                "笔记",
                Some(Action::MagicSquareNotes),
                Val::Percent(23.5),
                tool_h,
                15.,
                if g.note_mode() {
                    ToyTone::Active
                } else {
                    ToyTone::Cream
                },
            );
            toy_button(
                tools,
                art,
                "清除",
                Some(Action::MagicSquareClear),
                Val::Percent(23.5),
                tool_h,
                15.,
                ToyTone::Cream,
            );
            toy_button(
                tools,
                art,
                "提示",
                Some(Action::MagicSquareHint),
                Val::Percent(23.5),
                tool_h,
                15.,
                ToyTone::Cream,
            );
            toy_button(
                tools,
                art,
                "重开",
                Some(Action::MagicSquareReset),
                Val::Percent(23.5),
                tool_h,
                15.,
                ToyTone::Danger,
            );
        });
    for row_digits in [[1u8, 2, 3, 4, 5], [6, 7, 8, 9, 0]] {
        parent
            .spawn(Node {
                width: Val::Percent(100.),
                column_gap: Val::Px(8.),
                ..row()
            })
            .with_children(|r| {
                for d in row_digits {
                    toy_button(
                        r,
                        art,
                        d.to_string(),
                        Some(Action::MagicSquareDigit(d)),
                        Val::Percent(18.6),
                        key_h,
                        22.,
                        ToyTone::Cream,
                    );
                }
            });
    }
    parent
        .spawn(Node {
            width: Val::Percent(100.),
            column_gap: Val::Px(10.),
            ..row()
        })
        .with_children(|bottom| {
            toy_button(
                bottom,
                art,
                "换题",
                Some(Action::MagicSquareNew),
                Val::Percent(37.),
                action_h,
                15.5,
                ToyTone::Primary,
            );
            toy_button(
                bottom,
                art,
                "检查答案",
                Some(Action::MagicSquareCheck),
                Val::Percent(60.),
                action_h,
                15.5,
                ToyTone::Active,
            );
        });
}

pub(super) fn magic_square_ui(
    commands: &mut Commands,
    g: &MagicSquareGame,
    art: &Art,
    width: f32,
    height: f32,
) {
    let portrait = width <= height;
    let clock = g.clock_label();
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(if portrait { 12. } else { 14. })),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(9.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(WARM_PAPER),
        ))
        .with_children(|root| {
            if portrait {
                root.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|top| {
                    toy_back_button(top, art, true);
                    toy_title_pill(top, art, "幻方", 16.);
                    toy_stat_pill(top, art, clock.clone(), 13., WARM_GREEN_TEXT, false);
                });
                toy_hint_strip(root, art, g.feedback(), 12.5);
                let side = (width - 36.).min(height - 350.).max(150.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|center| spawn_magic_square_board(center, g, art, side));
                spawn_magic_square_controls(root, g, art, 46., 54., 48.);
            } else {
                let side = (height - 76.).min(width * 0.42).max(160.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(20.),
                    ..row()
                })
                .with_children(|main| {
                    main.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(10.),
                        ..default()
                    })
                    .with_children(|left| {
                        spawn_magic_square_board(left, g, art, side);
                        left.spawn(Node {
                            width: Val::Px(side),
                            ..default()
                        })
                        .with_children(|strip| {
                            let mut strip_text = g.feedback().to_owned();
                            if !g.won() {
                                if let Some(sel) = g.selected() {
                                    let r = sel / 3;
                                    let c = sel % 3;
                                    let row_sum: u32 = (0..3).map(|cc| u32::from(g.cell(r * 3 + cc))).sum();
                                    let col_sum: u32 = (0..3).map(|rr| u32::from(g.cell(rr * 3 + c))).sum();
                                    if row_sum > 0 || col_sum > 0 {
                                        strip_text = format!("当前行和 {} · 当前列和 {}", row_sum, col_sum);
                                    }
                                }
                            }
                            toy_hint_strip(strip, art, strip_text, 12.5);
                        });
                    });
                    main.spawn(Node {
                        flex_grow: 1.,
                        flex_basis: Val::Px(0.),
                        min_width: Val::Px(0.),
                        height: Val::Px((height - 28.).min(340.).max(side)),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        row_gap: Val::Px(8.),
                        ..default()
                    })
                    .with_children(|right| {
                        right
                            .spawn(Node {
                                width: Val::Percent(100.),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(8.),
                                ..row()
                            })
                            .with_children(|top| {
                                toy_back_button(top, art, false);
                                toy_title_pill(top, art, "幻方", 16.);
                                toy_stat_pill(top, art, clock.clone(), 13., WARM_GREEN_TEXT, false);
                            });
                        let avail = (height - 28.).max(260.);
                        let key_h = ((avail - 165.) / 3.2).clamp(40., 54.);
                        let tool_h = (key_h - 6.).clamp(36., 46.);
                        let action_h = (key_h - 4.).clamp(38., 48.);
                        spawn_magic_square_controls(right, g, art, tool_h, key_h, action_h);
                    });
                });
            }
        });
}

// ============================================================================
// 7. TWENTY-FOUR (Warm Storybook Poker Tabletop)
// ============================================================================
fn spawn_poker_card(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    idx: usize,
    value: u8,
    suit: u8,
    used: bool,
    card_w: f32,
    card_h: f32,
) {
    let suit_sym = match suit % 4 {
        0 => "♠",
        1 => "♥",
        2 => "♣",
        _ => "♦",
    };
    let is_red = matches!(suit % 4, 1 | 3);
    let ink = if used {
        if is_red {
            Color::srgb_u8(194, 134, 126)
        } else {
            Color::srgb_u8(134, 118, 102)
        }
    } else if is_red {
        Color::srgb_u8(201, 69, 59)
    } else {
        Color::srgb_u8(46, 36, 28)
    };
    let (bg, border, bottom_b) = if used {
        (Color::srgb_u8(239, 228, 210), Color::srgb_u8(199, 174, 139), 2.5)
    } else {
        (Color::srgb_u8(255, 253, 249), Color::srgb_u8(212, 181, 141), 5.5)
    };
    let corner_fs = (card_h * 0.115).clamp(11., 16.);
    let center_fs = (card_h * 0.34).clamp(28., 44.);

    parent
        .spawn((
            Button,
            Action::TwentyFourCard(idx),
            ButtonTone(bg),
            Node {
                width: Val::Px(card_w),
                height: Val::Px(card_h),
                padding: UiRect::axes(Val::Px(9.), Val::Px(7.)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                border: UiRect {
                    left: Val::Px(2.),
                    right: Val::Px(2.),
                    top: Val::Px(2.),
                    bottom: Val::Px(bottom_b),
                },
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(border),
            BorderRadius::all(Val::Px(15.)),
        ))
        .with_children(|card| {
            card.spawn(Node {
                width: Val::Percent(100.),
                justify_content: JustifyContent::FlexStart,
                ..row()
            })
            .with_children(|top| {
                label(top, art, format!("{value} {suit_sym}"), corner_fs, ink);
            });
            card.spawn(Node {
                width: Val::Percent(100.),
                flex_grow: 1.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|mid| {
                label(mid, art, value.to_string(), center_fs, ink);
            });
            card.spawn(Node {
                width: Val::Percent(100.),
                justify_content: JustifyContent::FlexEnd,
                ..row()
            })
            .with_children(|bot| {
                label(bot, art, format!("{suit_sym} {value}"), corner_fs, ink);
            });
        });
}

fn spawn_twenty_four_tab(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    idx: usize,
    active: bool,
    solved: bool,
) {
    let text = if solved {
        format!("第 {} 题 ✓", idx + 1)
    } else {
        format!("第 {} 题", idx + 1)
    };
    let (bg, border, fg) = if active {
        (WARM_ORANGE, WARM_ORANGE_DARK, Color::WHITE)
    } else if solved {
        (
            Color::srgb_u8(227, 243, 231),
            Color::srgb_u8(130, 193, 151),
            Color::srgb_u8(45, 122, 77),
        )
    } else {
        (Color::NONE, Color::NONE, WARM_MUTED)
    };
    parent
        .spawn((
            Button,
            Action::TwentyFourSelectPuzzle(idx),
            ButtonTone(bg),
            Node {
                height: Val::Px(30.),
                padding: UiRect::horizontal(Val::Px(12.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(if active || solved { 1.5 } else { 0. })),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(border),
            BorderRadius::all(Val::Px(9.)),
        ))
        .with_children(|btn| {
            label(btn, art, text, 13., fg);
        });
}

pub(super) fn twenty_four_ui(
    commands: &mut Commands,
    g: &TwentyFourGame,
    art: &Art,
    width: f32,
    height: f32,
) {
    let p = g.active();
    let clock = g.clock_label();
    let eval = p.eval();
    let (res_bg, res_border, res_fg, res_text) = if g.feedback_priority {
        (
            Color::srgb_u8(255, 241, 222),
            WARM_ORANGE,
            WARM_ACCENT_TEXT,
            g.feedback.clone(),
        )
    } else if p.solved {
        (
            Color::srgb_u8(227, 243, 231),
            Color::srgb_u8(130, 193, 151),
            Color::srgb_u8(45, 122, 77),
            "= 24 ✓".to_owned(),
        )
    } else if let Some(val) = eval {
        (
            Color::srgb_u8(250, 238, 218),
            Color::srgb_u8(214, 184, 140),
            WARM_INK,
            format!("= {}", val.format_value()),
        )
    } else {
        (
            Color::srgb_u8(250, 244, 234),
            Color::srgb_u8(223, 203, 176),
            WARM_MUTED,
            g.feedback.clone(),
        )
    };

    let card_h = (height - 196.).clamp(104., 152.);
    let card_w = (card_h * 0.74).clamp(78., 112.);
    let card_gap = ((width - 120. - card_w * 4.) / 3.).clamp(12., 28.);
    let btn_h = (height * 0.12).clamp(40., 48.);
    let op_w = ((width - 420.) / 6.8).clamp(42., 56.);
    let next_label = if g.all_solved() {
        "再来 3 题".to_owned()
    } else {
        format!("下一题 ({}/3)", g.solved_count())
    };

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::axes(Val::Px(16.), Val::Px(12.)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                row_gap: Val::Px(10.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(WARM_PAPER),
        ))
        .with_children(|root| {
            // Top bar
            root.spawn(Node {
                width: Val::Percent(100.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.),
                ..row()
            })
            .with_children(|top| {
                top.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|left| {
                    toy_back_button(left, art, false);
                    toy_title_pill(left, art, "24点挑战", 15.);
                    left.spawn((
                        Node {
                            padding: UiRect::all(Val::Px(3.)),
                            column_gap: Val::Px(4.),
                            border: UiRect::all(Val::Px(2.)),
                            ..row()
                        },
                        BackgroundColor(WARM_SEG_BG),
                        BorderColor(WARM_SEG_BORDER),
                        BorderRadius::all(Val::Px(13.)),
                    ))
                    .with_children(|tabs| {
                        for idx in 0..3 {
                            spawn_twenty_four_tab(
                                tabs,
                                art,
                                idx,
                                g.active_idx == idx,
                                g.puzzles[idx].solved,
                            );
                        }
                    });
                });
                top.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|right| {
                    toy_stat_pill(right, art, clock, 13., WARM_GREEN_TEXT, false);
                    toy_button(
                        right,
                        art,
                        "换 3 题",
                        Some(Action::TwentyFourNewRound),
                        Val::Px(82.),
                        34.,
                        13.5,
                        ToyTone::Primary,
                    );
                });
            });

            // Oak tabletop mat
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    padding: UiRect::axes(Val::Px(18.), Val::Px(12.)),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(10.),
                    border: toy_tray_border(),
                    ..default()
                },
                BackgroundColor(WARM_TRAY_BG),
                BorderColor(WARM_TRAY_BORDER),
                BorderRadius::all(Val::Px(22.)),
            ))
            .with_children(|mat| {
                mat.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(card_gap),
                    ..row()
                })
                .with_children(|cards| {
                    for idx in 0..4 {
                        spawn_poker_card(
                            cards,
                            art,
                            idx,
                            p.cards[idx],
                            p.suits[idx],
                            p.is_card_used(idx),
                            card_w,
                            card_h,
                        );
                    }
                });

                mat.spawn((
                    Node {
                        width: Val::Percent(100.),
                        height: Val::Px(46.),
                        padding: UiRect::horizontal(Val::Px(14.)),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.),
                        border: UiRect::all(Val::Px(2.)),
                        ..row()
                    },
                    BackgroundColor(WARM_CARD),
                    BorderColor(Color::srgb_u8(201, 173, 134)),
                    BorderRadius::all(Val::Px(14.)),
                ))
                .with_children(|expr| {
                    let expr_fs = if p.tokens.is_empty() { 13.5 } else { 20. };
                    let expr_color = if p.tokens.is_empty() { WARM_MUTED } else { WARM_INK };
                    label(expr, art, p.expr_text(), expr_fs, expr_color);
                    expr.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(12.), Val::Px(5.)),
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(res_bg),
                        BorderColor(res_border),
                        BorderRadius::all(Val::Px(10.)),
                    ))
                    .with_children(|res| {
                        label(res, art, res_text, 14., res_fg);
                    });
                });
            });

            // Bottom controls bar
            root.spawn(Node {
                width: Val::Percent(100.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.),
                ..row()
            })
            .with_children(|bar| {
                bar.spawn(Node {
                    column_gap: Val::Px(7.),
                    ..row()
                })
                .with_children(|ops| {
                    for op in [OpKind::Add, OpKind::Sub, OpKind::Mul, OpKind::Div] {
                        toy_button(
                            ops,
                            art,
                            op.symbol(),
                            Some(Action::TwentyFourOp(op)),
                            Val::Px(op_w),
                            btn_h,
                            22.,
                            ToyTone::Cream,
                        );
                    }
                    toy_button(
                        ops,
                        art,
                        "(",
                        Some(Action::TwentyFourParen(true)),
                        Val::Px(op_w),
                        btn_h,
                        20.,
                        ToyTone::Cream,
                    );
                    toy_button(
                        ops,
                        art,
                        ")",
                        Some(Action::TwentyFourParen(false)),
                        Val::Px(op_w),
                        btn_h,
                        20.,
                        ToyTone::Cream,
                    );
                });

                bar.spawn(Node {
                    column_gap: Val::Px(7.),
                    ..row()
                })
                .with_children(|tools| {
                    toy_button(
                        tools,
                        art,
                        "退格",
                        Some(Action::TwentyFourBackspace),
                        Val::Px(64.),
                        btn_h,
                        14.,
                        ToyTone::Cream,
                    );
                    toy_button(
                        tools,
                        art,
                        "提示",
                        Some(Action::TwentyFourHint),
                        Val::Px(64.),
                        btn_h,
                        14.,
                        ToyTone::Cream,
                    );
                    toy_button(
                        tools,
                        art,
                        "清空",
                        Some(Action::TwentyFourClear),
                        Val::Px(64.),
                        btn_h,
                        14.,
                        ToyTone::Danger,
                    );
                    toy_button(
                        tools,
                        art,
                        next_label,
                        Some(Action::TwentyFourNext),
                        Val::Px(116.),
                        btn_h,
                        14.,
                        ToyTone::Active,
                    );
                });
            });
        });
}

// ============================================================================
// 8. TANGRAM (Warm Storybook Wooden Tangram)
// ============================================================================
#[derive(Component)]
pub(super) struct TangramBoard;

pub(super) fn tangram_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    _width: f32,
    height: f32,
) {
    let g = &s.tangram;
    let level = g.level();
    let title_pill = format!(
        "第 {} / {} 关 · {}",
        g.level_idx + 1,
        g.levels.len(),
        level.name
    );
    let assist_label = if g.assist_lines {
        "辅助线：开"
    } else {
        "辅助线：关"
    };
    let status_pill = format!("已通关 {}/{} · {}", g.solved_total(), g.levels.len(), g.clock_label());
    let tip_text = if g.won {
        g.feedback.clone()
    } else {
        format!(
            "拖动木块放入剪影 · 靠近目标位置自动磁吸对齐（已归位 {} / 7 块）",
            g.snapped_count()
        )
    };
    let btn_h = (height * 0.115).clamp(36., 44.);

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::axes(Val::Px(14.), Val::Px(10.)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                row_gap: Val::Px(8.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(WARM_PAPER),
        ))
        .with_children(|root| {
            // Top bar
            root.spawn(Node {
                width: Val::Percent(100.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.),
                ..row()
            })
            .with_children(|top| {
                top.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(7.),
                    ..row()
                })
                .with_children(|left| {
                    toy_back_button(left, art, false);
                    toy_title_pill(left, art, "七巧板", 15.);
                    toy_stat_pill(left, art, title_pill, 13., WARM_ACCENT_TEXT, false);
                    toy_button(
                        left,
                        art,
                        level.tier.label(),
                        Some(Action::TangramJumpTier),
                        Val::Px(84.),
                        32.,
                        12.5,
                        ToyTone::Cream,
                    );
                });
                top.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(7.),
                    ..row()
                })
                .with_children(|right| {
                    toy_button(
                        right,
                        art,
                        assist_label,
                        Some(Action::TangramToggleAssist),
                        Val::Px(96.),
                        32.,
                        12.5,
                        if g.assist_lines { ToyTone::Primary } else { ToyTone::Cream },
                    );
                    toy_stat_pill(right, art, status_pill, 12.5, WARM_GREEN_TEXT, false);
                });
            });

            // Main workspace (left board + right tray/controls)
            root.spawn(Node {
                width: Val::Percent(100.),
                flex_grow: 1.,
                min_height: Val::Px(0.),
                column_gap: Val::Px(14.),
                ..row()
            })
            .with_children(|ws| {
                // Left board tray
                ws.spawn((
                    Node {
                        flex_grow: 1.28,
                        flex_basis: Val::Px(0.),
                        height: Val::Percent(100.),
                        padding: UiRect::all(Val::Px(10.)),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        row_gap: Val::Px(6.),
                        border: toy_tray_border(),
                        ..default()
                    },
                    BackgroundColor(WARM_TRAY_BG),
                    BorderColor(WARM_TRAY_BORDER),
                    BorderRadius::all(Val::Px(20.)),
                ))
                .with_children(|tray| {
                    tray.spawn((
                        TangramBoard,
                        Node {
                            width: Val::Percent(100.),
                            flex_grow: 1.,
                            min_height: Val::Px(0.),
                            border: UiRect::all(Val::Px(2.)),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        ImageNode::new(s.tangram_board_img.clone()),
                        BorderColor(Color::srgb_u8(198, 164, 121)),
                        BorderRadius::all(Val::Px(14.)),
                    ));
                    tray.spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::Center,
                        ..row()
                    })
                    .with_children(|tip| {
                        label(tip, art, tip_text, 12., WARM_INK);
                    });
                });

                // Right panel: piece tray + 2x3 control buttons
                ws.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: Val::Px(0.),
                    height: Val::Percent(100.),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(8.),
                    ..default()
                })
                .with_children(|side| {
                    let remaining = g.pieces.iter().filter(|p| !p.on_board).count();
                    side.spawn((
                        Node {
                            width: Val::Percent(100.),
                            flex_grow: 1.,
                            min_height: Val::Px(0.),
                            padding: UiRect::axes(Val::Px(10.), Val::Px(8.)),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            row_gap: Val::Px(6.),
                            border: UiRect::all(Val::Px(2.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u8(239, 225, 202)),
                        BorderColor(Color::srgb_u8(201, 173, 134)),
                        BorderRadius::all(Val::Px(16.)),
                    ))
                    .with_children(|box_tray| {
                        box_tray
                            .spawn(Node {
                                width: Val::Percent(100.),
                                justify_content: JustifyContent::SpaceBetween,
                                ..row()
                            })
                            .with_children(|hdr| {
                                label(hdr, art, "待摆木块（点击放上画板）", 12., WARM_MUTED);
                                label(hdr, art, format!("剩余 {} 块", remaining), 12., WARM_MUTED);
                            });
                        let icon_sz = (height * 0.145).clamp(44., 62.);
                        for row_indices in [[0usize, 1, 2, 3], [4, 5, 6, 99]] {
                            box_tray
                                .spawn(Node {
                                    width: Val::Percent(100.),
                                    justify_content: JustifyContent::SpaceEvenly,
                                    align_items: AlignItems::Center,
                                    ..row()
                                })
                                .with_children(|r| {
                                    for i in row_indices {
                                        if i >= 7 {
                                            r.spawn(Node {
                                                width: Val::Px(icon_sz),
                                                height: Val::Px(icon_sz),
                                                ..default()
                                            });
                                            continue;
                                        }
                                        let is_sel = g.selected == Some(i);
                                        r.spawn((
                                            Button,
                                            Action::TangramSelectPiece(i),
                                            ButtonTone(Color::WHITE),
                                            Node {
                                                width: Val::Px(icon_sz),
                                                height: Val::Px(icon_sz),
                                                border: UiRect::all(Val::Px(if is_sel { 2.5 } else { 1.5 })),
                                                overflow: Overflow::clip(),
                                                ..default()
                                            },
                                            ImageNode::new(s.tangram_piece_imgs[i].clone()),
                                            BorderColor(if is_sel {
                                                WARM_ORANGE
                                            } else {
                                                Color::srgb_u8(212, 185, 148)
                                            }),
                                            BorderRadius::all(Val::Px(11.)),
                                        ));
                                    }
                                });
                        }
                    });

                    // 2x3 controls
                    side.spawn(Node {
                        width: Val::Percent(100.),
                        column_gap: Val::Px(7.),
                        ..row()
                    })
                    .with_children(|r1| {
                        toy_button(r1, art, "左转 45°", Some(Action::TangramRotate(1)), Val::Percent(32.), btn_h, 13.5, ToyTone::Cream);
                        toy_button(r1, art, "右转 45°", Some(Action::TangramRotate(-1)), Val::Percent(32.), btn_h, 13.5, ToyTone::Cream);
                        toy_button(r1, art, "翻转", Some(Action::TangramFlip), Val::Percent(32.), btn_h, 13.5, ToyTone::Cream);
                    });
                    side.spawn(Node {
                        width: Val::Percent(100.),
                        column_gap: Val::Px(7.),
                        ..row()
                    })
                    .with_children(|r2| {
                        toy_button(r2, art, "提示一块", Some(Action::TangramHint), Val::Percent(32.), btn_h, 13.5, ToyTone::Primary);
                        toy_button(r2, art, "重开本关", Some(Action::TangramReset), Val::Percent(32.), btn_h, 13.5, ToyTone::Danger);
                        toy_button(r2, art, "下一关", Some(Action::TangramNext), Val::Percent(32.), btn_h, 13.5, ToyTone::Active);
                    });
                });
            });
        });
}
