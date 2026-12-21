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

pub(super) struct PuzzleSciFiArt {
    pub(super) backdrop_matrix: Handle<Image>,
    pub(super) backdrop_arena: Handle<Image>,
    pub(super) scanline: Handle<Image>,
    pub(super) console_cyan: Handle<Image>,
    pub(super) console_emerald: Handle<Image>,
    pub(super) console_arena: Handle<Image>,
    pub(super) plaque: Handle<Image>,
    pub(super) track: Handle<Image>,
    pub(super) key_titanium: Handle<Image>,
    pub(super) key_slate: Handle<Image>,
    pub(super) key_amber: Handle<Image>,
    pub(super) key_emerald: Handle<Image>,
    pub(super) key_crimson: Handle<Image>,
    pub(super) key_indigo: Handle<Image>,
    pub(super) key_locked_em: Handle<Image>,
    pub(super) slot_socket: Handle<Image>,
    pub(super) card_active_cyan: Handle<Image>,
    pub(super) card_active_red: Handle<Image>,
    pub(super) card_used: Handle<Image>,
    pub(super) reticle_amber: Handle<Image>,
    pub(super) conduit_h: Handle<Image>,
    pub(super) conduit_v: Handle<Image>,
    pub(super) ico_arrow_left: Handle<Image>,
    pub(super) ico_arrow_right: Handle<Image>,
    pub(super) ico_clock: Handle<Image>,
    pub(super) ico_pencil: Handle<Image>,
    pub(super) ico_eraser: Handle<Image>,
    pub(super) ico_bulb: Handle<Image>,
    pub(super) ico_reset: Handle<Image>,
    pub(super) ico_refresh: Handle<Image>,
    pub(super) ico_check: Handle<Image>,
    pub(super) ico_backspace: Handle<Image>,
    pub(super) ico_clear: Handle<Image>,
    pub(super) emblem_sudoku: Handle<Image>,
    pub(super) emblem_magic: Handle<Image>,
    pub(super) emblem_cards: Handle<Image>,
    pub(super) suits: [Handle<Image>; 4],
}

pub(super) fn load_puzzle_scifi_art(
    assets: &AssetServer,
    image_path: fn(&str) -> String,
) -> PuzzleSciFiArt {
    let load = |rel: &str| {
        assets.load_with_settings(
            image_path(rel),
            |s: &mut bevy::image::ImageLoaderSettings| {
                s.sampler = bevy::image::ImageSampler::linear();
            },
        )
    };
    PuzzleSciFiArt {
        backdrop_matrix: load("puzzle_scifi/backdrop-matrix.png"),
        backdrop_arena: load("puzzle_scifi/backdrop-arena.png"),
        scanline: load("puzzle_scifi/scanline.png"),
        console_cyan: load("puzzle_scifi/hud-console-cyan.png"),
        console_emerald: load("puzzle_scifi/hud-console-emerald.png"),
        console_arena: load("puzzle_scifi/hud-console-arena.png"),
        plaque: load("puzzle_scifi/hud-plaque.png"),
        track: load("puzzle_scifi/hud-track.png"),
        key_titanium: load("puzzle_scifi/key-titanium.png"),
        key_slate: load("puzzle_scifi/key-slate.png"),
        key_amber: load("puzzle_scifi/key-amber.png"),
        key_emerald: load("puzzle_scifi/key-emerald.png"),
        key_crimson: load("puzzle_scifi/key-crimson.png"),
        key_indigo: load("puzzle_scifi/key-indigo.png"),
        key_locked_em: load("puzzle_scifi/key-locked-em.png"),
        slot_socket: load("puzzle_scifi/slot-socket.png"),
        card_active_cyan: load("puzzle_scifi/card-active-cyan.png"),
        card_active_red: load("puzzle_scifi/card-active-red.png"),
        card_used: load("puzzle_scifi/card-used.png"),
        reticle_amber: load("puzzle_scifi/reticle-amber.png"),
        conduit_h: load("puzzle_scifi/conduit-emerald.png"),
        conduit_v: load("puzzle_scifi/conduit-emerald-v.png"),
        ico_arrow_left: load("puzzle_scifi/ico-arrow-left.png"),
        ico_arrow_right: load("puzzle_scifi/ico-arrow-right.png"),
        ico_clock: load("puzzle_scifi/ico-clock.png"),
        ico_pencil: load("puzzle_scifi/ico-pencil.png"),
        ico_eraser: load("puzzle_scifi/ico-eraser.png"),
        ico_bulb: load("puzzle_scifi/ico-bulb.png"),
        ico_reset: load("puzzle_scifi/ico-reset.png"),
        ico_refresh: load("puzzle_scifi/ico-refresh.png"),
        ico_check: load("puzzle_scifi/ico-check.png"),
        ico_backspace: load("puzzle_scifi/ico-backspace.png"),
        ico_clear: load("puzzle_scifi/ico-clear.png"),
        emblem_sudoku: load("puzzle_scifi/emblem-sudoku.png"),
        emblem_magic: load("puzzle_scifi/emblem-magic.png"),
        emblem_cards: load("puzzle_scifi/emblem-cards.png"),
        suits: [
            load("puzzle_scifi/suit-spade.png"),
            load("puzzle_scifi/suit-heart.png"),
            load("puzzle_scifi/suit-club.png"),
            load("puzzle_scifi/suit-diamond.png"),
        ],
    }
}

#[derive(Component)]
pub(super) struct SciFiScanline;

#[derive(Component)]
pub(super) struct SciFiPulse {
    pub(super) base: f32,
    pub(super) amp: f32,
    pub(super) speed: f32,
    pub(super) phase: f32,
}

#[derive(Component)]
pub(super) struct SciFiCardFloat {
    pub(super) phase: f32,
}

#[derive(Component)]
pub(super) struct SciFiKeyTint;

pub(super) fn animate_puzzle_scifi_ui(
    time: Res<Time>,
    mut scanlines: Query<&mut Node, With<SciFiScanline>>,
    mut pulses: Query<(&SciFiPulse, Option<&mut ImageNode>, Option<&mut BackgroundColor>)>,
    mut cards: Query<(&SciFiCardFloat, &mut Node), Without<SciFiScanline>>,
) {
    let t = time.elapsed_secs();
    for mut node in &mut scanlines {
        let p = (t * 0.22) % 1.25 - 0.12;
        node.top = Val::Percent(p * 100.);
    }
    for (pulse, img, bg) in &mut pulses {
        let a = (pulse.base + pulse.amp * (t * pulse.speed + pulse.phase).sin()).clamp(0.1, 1.0);
        if let Some(mut img_node) = img {
            img_node.color = Color::srgba(1., 1., 1., a);
        } else if let Some(mut bg_node) = bg {
            let c = bg_node.0.to_srgba();
            bg_node.0 = Color::srgba(c.red, c.green, c.blue, a);
        }
    }
    for (cf, mut node) in &mut cards {
        let dy = ((t * 2.1 + cf.phase).sin() * 2.5).round();
        node.margin = UiRect::top(Val::Px(dy));
    }
}

pub(super) fn scifi_key_feedback(
    mut keys: Query<(&Interaction, &mut ImageNode), (Changed<Interaction>, With<SciFiKeyTint>)>,
) {
    for (interaction, mut img) in &mut keys {
        img.color = match interaction {
            Interaction::Pressed => Color::srgb(0.82, 0.90, 0.98),
            Interaction::Hovered => Color::srgb(1.12, 1.15, 1.18),
            Interaction::None => Color::WHITE,
        };
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SciFiTone {
    Titanium,
    Slate,
    Amber,
    Emerald,
    Crimson,
    Indigo,
    LockedEm,
}

impl SciFiTone {
    fn image(self, art: &Art) -> Handle<Image> {
        let s = &art.puzzle_scifi;
        match self {
            Self::Titanium => s.key_titanium.clone(),
            Self::Slate => s.key_slate.clone(),
            Self::Amber => s.key_amber.clone(),
            Self::Emerald => s.key_emerald.clone(),
            Self::Crimson => s.key_crimson.clone(),
            Self::Indigo => s.key_indigo.clone(),
            Self::LockedEm => s.key_locked_em.clone(),
        }
    }

    fn text_color(self) -> Color {
        match self {
            Self::Titanium | Self::Slate => Color::srgb_u8(240, 248, 255),
            Self::Amber | Self::Emerald | Self::Crimson => Color::WHITE,
            Self::Indigo => Color::srgb_u8(244, 246, 255),
            Self::LockedEm => Color::srgb_u8(122, 224, 192),
        }
    }
}

const SCIFI_CYAN: Color = Color::srgb_u8(0, 229, 255);
const SCIFI_EMERALD: Color = Color::srgb_u8(0, 245, 160);
const SCIFI_AMBER: Color = Color::srgb_u8(255, 176, 32);
const SCIFI_BG_DEEP: Color = Color::srgb_u8(5, 10, 20);

fn sliced_image(img: Handle<Image>, border: BorderRect, max_corner_scale: f32) -> ImageNode {
    ImageNode::new(img).with_mode(NodeImageMode::Sliced(TextureSlicer {
        border,
        max_corner_scale,
        ..default()
    }))
}

fn scifi_console_image(img: Handle<Image>) -> ImageNode {
    sliced_image(img, BorderRect::all(38.), 0.5)
}

fn scifi_plaque_image(art: &Art) -> ImageNode {
    sliced_image(art.puzzle_scifi.plaque.clone(), BorderRect::all(26.), 0.5)
}

fn scifi_track_image(art: &Art) -> ImageNode {
    sliced_image(art.puzzle_scifi.track.clone(), BorderRect::all(18.), 0.5)
}

fn scifi_key_image(art: &Art, tone: SciFiTone) -> ImageNode {
    sliced_image(
        tone.image(art),
        BorderRect {
            left: 24.,
            right: 24.,
            top: 22.,
            bottom: 28.,
        },
        0.5,
    )
}

fn scifi_socket_image(art: &Art) -> ImageNode {
    sliced_image(art.puzzle_scifi.slot_socket.clone(), BorderRect::all(34.), 0.5)
}

fn scifi_reticle_image(art: &Art) -> ImageNode {
    sliced_image(art.puzzle_scifi.reticle_amber.clone(), BorderRect::all(34.), 0.45)
}

fn scifi_card_image(art: &Art, red: bool, used: bool) -> ImageNode {
    let img = if used {
        art.puzzle_scifi.card_used.clone()
    } else if red {
        art.puzzle_scifi.card_active_red.clone()
    } else {
        art.puzzle_scifi.card_active_cyan.clone()
    };
    sliced_image(
        img,
        BorderRect {
            left: 34.,
            right: 34.,
            top: 34.,
            bottom: 40.,
        },
        0.48,
    )
}

fn spawn_scifi_backdrop(root: &mut ChildSpawnerCommands, art: &Art, card_arena: bool) {
    let bg = if card_arena {
        art.puzzle_scifi.backdrop_arena.clone()
    } else {
        art.puzzle_scifi.backdrop_matrix.clone()
    };
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.),
            top: Val::Px(0.),
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            ..default()
        },
        ImageNode::new(bg),
    ));
    root.spawn((
        SciFiScanline,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.),
            top: Val::Percent(18.),
            width: Val::Percent(100.),
            height: Val::Px(10.),
            ..default()
        },
        ImageNode::new(art.puzzle_scifi.scanline.clone()).with_color(Color::srgba(1., 1., 1., 0.55)),
    ));
}

fn spawn_console_tag(parent: &mut ChildSpawnerCommands, art: &Art, text: &str) {
    parent
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(26.),
                top: Val::Px(0.),
                padding: UiRect::axes(Val::Px(8.), Val::Px(1.5)),
                border: UiRect::all(Val::Px(1.)),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(5, 12, 26)),
            BorderColor(SCIFI_CYAN.with_alpha(0.82)),
        ))
        .with_children(|t| {
            label(t, art, text, 9.5, SCIFI_CYAN.with_alpha(0.98));
        });
}

fn scifi_back_button(parent: &mut ChildSpawnerCommands, art: &Art, width: f32, height: f32) {
    parent
        .spawn((
            Button,
            Action::Library,
            SciFiKeyTint,
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                padding: UiRect {
                    left: Val::Px(8.),
                    right: Val::Px(8.),
                    top: Val::Px(0.),
                    bottom: Val::Px(3.),
                },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(5.),
                flex_shrink: 0.,
                ..row()
            },
            BackgroundColor(Color::NONE),
            scifi_key_image(art, SciFiTone::Titanium),
        ))
        .with_children(|b| {
            b.spawn((
                Node {
                    width: Val::Px(14.),
                    height: Val::Px(14.),
                    ..default()
                },
                ImageNode::new(art.puzzle_scifi.ico_arrow_left.clone()),
            ));
            label(b, art, "游戏库", 13., SciFiTone::Titanium.text_color());
        });
}

fn scifi_title_console(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    title: &str,
    emblem: Handle<Image>,
    width: Val,
    height: f32,
    flank_bars: bool,
) {
    parent
        .spawn((
            Node {
                width,
                flex_grow: if width == Val::Auto { 1. } else { 0. },
                height: Val::Px(height),
                padding: UiRect {
                    left: Val::Px(12.),
                    right: Val::Px(12.),
                    top: Val::Px(0.),
                    bottom: Val::Px(3.),
                },
                align_items: AlignItems::Center,
                justify_content: if flank_bars {
                    JustifyContent::SpaceBetween
                } else {
                    JustifyContent::Center
                },
                column_gap: Val::Px(6.),
                ..row()
            },
            scifi_key_image(art, SciFiTone::Slate),
        ))
        .with_children(|p| {
            if flank_bars {
                p.spawn((
                    Node {
                        width: Val::Px(18.),
                        height: Val::Px(2.),
                        ..default()
                    },
                    BackgroundColor(SCIFI_CYAN.with_alpha(0.65)),
                ));
            }
            p.spawn(Node {
                align_items: AlignItems::Center,
                column_gap: Val::Px(6.),
                ..row()
            })
            .with_children(|mid| {
                mid.spawn((
                    Node {
                        width: Val::Px(17.),
                        height: Val::Px(17.),
                        ..default()
                    },
                    ImageNode::new(emblem),
                ));
                label(mid, art, title, 14.5, SciFiTone::Slate.text_color());
            });
            if flank_bars {
                p.spawn((
                    Node {
                        width: Val::Px(18.),
                        height: Val::Px(2.),
                        ..default()
                    },
                    BackgroundColor(SCIFI_CYAN.with_alpha(0.65)),
                ));
            }
        });
}

fn scifi_clock_pill(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    clock_mmss: String,
    width: f32,
    height: f32,
    is_sudoku_clock: bool,
) {
    parent
        .spawn((
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                padding: UiRect {
                    left: Val::Px(8.),
                    right: Val::Px(8.),
                    top: Val::Px(0.),
                    bottom: Val::Px(3.),
                },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(5.),
                flex_shrink: 0.,
                ..row()
            },
            scifi_key_image(art, SciFiTone::LockedEm),
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: Val::Px(14.),
                    height: Val::Px(14.),
                    ..default()
                },
                ImageNode::new(art.puzzle_scifi.ico_clock.clone()),
            ));
            let bundle = (
                Text::new(clock_mmss),
                TextFont {
                    font: art.font.clone(),
                    font_size: 13.5,
                    ..default()
                },
                TextColor(Color::srgb_u8(132, 255, 212)),
            );
            if is_sudoku_clock {
                p.spawn((SudokuClockText, bundle));
            } else {
                p.spawn(bundle);
            }
        });
}

fn scifi_tool_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    label_txt: &str,
    icon: Handle<Image>,
    action: Action,
    tone: SciFiTone,
    height: f32,
) {
    parent
        .spawn((
            Button,
            action,
            SciFiKeyTint,
            Node {
                flex_grow: 1.,
                flex_basis: Val::Px(0.),
                height: Val::Px(height),
                padding: UiRect::bottom(Val::Px(3.)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(2.),
                ..default()
            },
            BackgroundColor(Color::NONE),
            scifi_key_image(art, tone),
        ))
        .with_children(|b| {
            let ico_sz = (height * 0.34).clamp(15., 22.);
            b.spawn((
                Node {
                    width: Val::Px(ico_sz),
                    height: Val::Px(ico_sz),
                    ..default()
                },
                ImageNode::new(icon),
            ));
            label(b, art, label_txt, (height * 0.24).clamp(12., 15.5), tone.text_color());
        });
}

fn scifi_seg_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: &str,
    action: Action,
    active: bool,
    active_tone: SciFiTone,
    height: f32,
) {
    let fg = if active {
        active_tone.text_color()
    } else {
        Color::srgb_u8(126, 174, 212)
    };
    let mut cmd = parent.spawn((
        Button,
        action,
        Node {
            flex_grow: 1.,
            flex_basis: Val::Px(0.),
            height: Val::Px(height),
            padding: UiRect::bottom(Val::Px(if active { 2. } else { 0. })),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));
    if active {
        cmd.insert((SciFiKeyTint, scifi_key_image(art, active_tone)));
    }
    cmd.with_children(|b| {
        label(b, art, text, 12.5, fg);
    });
}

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
// 2. SUDOKU (Sci-Fi Tactical Holographic HUD)
// ============================================================================
fn spawn_sudoku_board(
    parent: &mut ChildSpawnerCommands,
    g: &SudokuGame,
    art: &Art,
    board_side: f32,
) {
    let size = g.size;
    let (box_rows, box_cols) = SudokuGame::box_dimensions(size);
    let pad = 16.;
    let grid_pad = 2.;
    let thin = 1.2;
    let thick = 2.5;
    let extra_x = (size / box_cols - 1) as f32 * thick;
    let extra_y = (size / box_rows - 1) as f32 * thick;
    let avail = (board_side - pad * 2. - grid_pad * 2.).max(40.);
    let cell = ((avail - (size - 1) as f32 * thin - extra_x.max(extra_y)) / size as f32).max(10.);
    let font_size = (cell * 0.54).clamp(11., 28.);
    let sel_rc = g.selected.map(|i| (i / size, i % size));
    let tag_txt = format!("MATRIX // {}×{}", size, size);

    parent
        .spawn((
            Node {
                width: Val::Px(board_side),
                height: Val::Px(board_side),
                padding: UiRect::all(Val::Px(pad)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.,
                ..default()
            },
            scifi_console_image(art.puzzle_scifi.console_cyan.clone()),
        ))
        .with_children(|tray| {
            spawn_console_tag(tray, art, &tag_txt);
            tray.spawn((
                Node {
                    padding: UiRect::all(Val::Px(grid_pad)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(thin),
                    ..default()
                },
                BackgroundColor(Color::srgba_u8(0, 198, 232, 165)),
                BorderRadius::all(Val::Px(3.)),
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
                            let same_num = !selected && val > 0 && sel_val == Some(val);
                            let (bg, border_col, border_w) = if selected {
                                (
                                    Color::srgb_u8(218, 128, 20),
                                    Color::srgb_u8(255, 226, 128),
                                    1.5,
                                )
                            } else if same_num {
                                (
                                    Color::srgb_u8(22, 54, 86),
                                    Color::srgb_u8(255, 186, 48),
                                    1.8,
                                )
                            } else if peer {
                                (
                                    Color::srgb_u8(16, 42, 74),
                                    Color::srgba_u8(0, 229, 255, 110),
                                    1.,
                                )
                            } else if box_alt {
                                (
                                    Color::srgb_u8(16, 32, 58),
                                    Color::srgba_u8(48, 92, 142, 95),
                                    0.5,
                                )
                            } else {
                                (
                                    Color::srgb_u8(10, 20, 38),
                                    Color::srgba_u8(36, 72, 116, 95),
                                    0.5,
                                )
                            };
                            let fg = if selected {
                                Color::WHITE
                            } else if same_num {
                                Color::srgb_u8(255, 222, 118)
                            } else if given {
                                Color::srgb_u8(236, 245, 255)
                            } else {
                                Color::srgb_u8(56, 242, 255)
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
                                    border: UiRect::all(Val::Px(border_w)),
                                    ..default()
                                },
                                BackgroundColor(bg),
                                BorderColor(border_col),
                                BorderRadius::all(Val::Px(2.)),
                            ))
                            .with_children(|tile| {
                                if selected {
                                    tile.spawn((
                                        SciFiPulse {
                                            base: 0.85,
                                            amp: 0.15,
                                            speed: 4.2,
                                            phase: 0.,
                                        },
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(-2.),
                                            right: Val::Px(-2.),
                                            top: Val::Px(-2.),
                                            bottom: Val::Px(-2.),
                                            ..default()
                                        },
                                        scifi_reticle_image(art),
                                    ));
                                }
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
                                        .map(|chunk| chunk.join(" "))
                                        .collect::<Vec<_>>()
                                        .join("\n");
                                    tile.spawn((
                                        Text::new(notes_txt),
                                        TextFont {
                                            font: art.font.clone(),
                                            font_size: (cell * 0.23).clamp(7.0, 10.5),
                                            ..default()
                                        },
                                        TextColor(Color::srgb_u8(78, 226, 255)),
                                        TextLayout::new_with_justify(JustifyText::Center),
                                    ));
                                }
                            });
                        }
                    });
                }
            });
        });
}

fn spawn_sudoku_digit_key(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    d: u8,
    remaining: usize,
    height: f32,
) {
    let done = remaining == 0;
    let tone = if done {
        SciFiTone::LockedEm
    } else {
        SciFiTone::Titanium
    };
    parent
        .spawn((
            Button,
            Action::SudokuDigit(d),
            SciFiKeyTint,
            Node {
                flex_grow: 1.,
                flex_basis: Val::Px(0.),
                height: Val::Px(height),
                padding: UiRect::bottom(Val::Px(3.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
            scifi_key_image(art, tone),
        ))
        .with_children(|k| {
            k.spawn((
                Text::new(d.to_string()),
                TextFont {
                    font: art.font.clone(),
                    font_size: (height * 0.36).clamp(20., 30.),
                    ..default()
                },
                TextColor(tone.text_color()),
            ));
            if done {
                k.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(11.),
                        bottom: Val::Px(10.),
                        width: Val::Px(13.),
                        height: Val::Px(13.),
                        ..default()
                    },
                    ImageNode::new(art.puzzle_scifi.ico_check.clone()).with_color(SCIFI_EMERALD),
                ));
            } else {
                k.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(12.),
                        bottom: Val::Px(9.),
                        ..default()
                    },
                    Text::new(remaining.to_string()),
                    TextFont {
                        font: art.font.clone(),
                        font_size: 11.5,
                        ..default()
                    },
                    TextColor(SCIFI_CYAN),
                ));
            }
        });
}

fn spawn_sudoku_new_key(parent: &mut ChildSpawnerCommands, art: &Art, height: f32) {
    parent
        .spawn((
            Button,
            Action::SudokuNew,
            SciFiKeyTint,
            Node {
                flex_grow: 1.,
                flex_basis: Val::Px(0.),
                height: Val::Px(height),
                padding: UiRect::bottom(Val::Px(3.)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(3.),
                ..default()
            },
            BackgroundColor(Color::NONE),
            scifi_key_image(art, SciFiTone::Amber),
        ))
        .with_children(|k| {
            k.spawn((
                Node {
                    width: Val::Px(20.),
                    height: Val::Px(20.),
                    ..default()
                },
                ImageNode::new(art.puzzle_scifi.ico_refresh.clone()),
            ));
            label(k, art, "换题", 15.5, Color::WHITE);
        });
}

fn spawn_sudoku_progress_bar(parent: &mut ChildSpawnerCommands, g: &SudokuGame, art: &Art) {
    let total = g.size * g.size;
    let filled = g.cells[..total].iter().filter(|&&v| v != 0).count();
    let pct = if total > 0 { (filled * 100) / total } else { 0 };
    let n_segs = 20usize;
    let lit = if total > 0 {
        ((filled * n_segs) + total / 2) / total
    } else {
        0
    };
    parent
        .spawn(Node {
            width: Val::Percent(100.),
            height: Val::Px(26.),
            align_items: AlignItems::Center,
            column_gap: Val::Px(10.),
            ..row()
        })
        .with_children(|bar| {
            label(
                bar,
                art,
                format!("解谜进度  {filled} / {total}"),
                12.5,
                Color::srgb_u8(156, 232, 255),
            );
            bar.spawn(Node {
                flex_grow: 1.,
                height: Val::Px(18.),
                column_gap: Val::Px(4.),
                align_items: AlignItems::Center,
                ..row()
            })
            .with_children(|segs| {
                for i in 0..n_segs {
                    let is_tip = lit > 0 && i == lit.saturating_sub(1);
                    let is_on = i + 1 < lit;
                    if is_tip {
                        segs.spawn((
                            SciFiPulse {
                                base: 0.80,
                                amp: 0.20,
                                speed: 5.0,
                                phase: 0.,
                            },
                            Node {
                                flex_grow: 1.,
                                height: Val::Px(18.),
                                ..default()
                            },
                            BackgroundColor(Color::srgb_u8(255, 210, 78)),
                            BorderRadius::all(Val::Px(4.)),
                        ));
                    } else if is_on {
                        let t = i as f32 / (lit.max(2) - 1) as f32;
                        let r = (0. * (1. - t) + 0. * t) as u8;
                        let gr = (220. * (1. - t) + 245. * t) as u8;
                        let b = (255. * (1. - t) + 160. * t) as u8;
                        segs.spawn((
                            Node {
                                flex_grow: 1.,
                                height: Val::Px(16.),
                                ..default()
                            },
                            BackgroundColor(Color::srgb_u8(r, gr, b)),
                            BorderRadius::all(Val::Px(4.)),
                        ));
                    } else {
                        segs.spawn((
                            Node {
                                flex_grow: 1.,
                                height: Val::Px(15.),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba_u8(20, 44, 72, 235)),
                            BorderColor(Color::srgba_u8(126, 182, 218, 170)),
                            BorderRadius::all(Val::Px(3.5)),
                        ));
                    }
                }
            });
            label(bar, art, format!("{pct}%"), 13., SCIFI_EMERALD);
        });
}

fn spawn_sudoku_controls(
    parent: &mut ChildSpawnerCommands,
    g: &SudokuGame,
    art: &Art,
    key_h: f32,
    tool_h: f32,
) {
    parent
        .spawn(Node {
            width: Val::Percent(100.),
            column_gap: Val::Px(7.),
            ..row()
        })
        .with_children(|tools| {
            scifi_tool_button(
                tools,
                art,
                "笔记",
                art.puzzle_scifi.ico_pencil.clone(),
                Action::SudokuToggleNotes,
                if g.note_mode {
                    SciFiTone::Emerald
                } else {
                    SciFiTone::Titanium
                },
                tool_h,
            );
            scifi_tool_button(
                tools,
                art,
                "清除",
                art.puzzle_scifi.ico_eraser.clone(),
                Action::SudokuClear,
                SciFiTone::Titanium,
                tool_h,
            );
            scifi_tool_button(
                tools,
                art,
                "提示",
                art.puzzle_scifi.ico_bulb.clone(),
                Action::SudokuHint,
                SciFiTone::Titanium,
                tool_h,
            );
            scifi_tool_button(
                tools,
                art,
                "重开",
                art.puzzle_scifi.ico_reset.clone(),
                Action::SudokuReset,
                SciFiTone::Crimson,
                tool_h,
            );
        });

    let total_cells = g.size * g.size;
    let remaining_for = |d: u8| -> usize {
        let count = g.cells[..total_cells].iter().filter(|&&v| v == d).count();
        g.size.saturating_sub(count)
    };
    let digits = g.size as u8;
    let row1_end = digits.min(5);
    parent
        .spawn(Node {
            width: Val::Percent(100.),
            column_gap: Val::Px(7.),
            ..row()
        })
        .with_children(|r1| {
            for d in 1..=row1_end {
                spawn_sudoku_digit_key(r1, art, d, remaining_for(d), key_h);
            }
            if digits <= 4 {
                spawn_sudoku_new_key(r1, art, key_h);
            }
        });
    if digits > 5 {
        parent
            .spawn(Node {
                width: Val::Percent(100.),
                column_gap: Val::Px(7.),
                ..row()
            })
            .with_children(|r2| {
                for d in 6..=digits {
                    spawn_sudoku_digit_key(r2, art, d, remaining_for(d), key_h);
                }
                spawn_sudoku_new_key(r2, art, key_h);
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
    let clock_mmss = g.clock_mmss();
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(if portrait { 12. } else { 13. })),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(SCIFI_BG_DEEP),
        ))
        .with_children(|root| {
            spawn_scifi_backdrop(root, art, false);
            if portrait {
                root.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|top| {
                    scifi_back_button(top, art, 90., 36.);
                    scifi_title_console(
                        top,
                        art,
                        "数独乐园",
                        art.puzzle_scifi.emblem_sudoku.clone(),
                        Val::Auto,
                        36.,
                        false,
                    );
                    scifi_clock_pill(top, art, clock_mmss.clone(), 88., 36., true);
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
                let p_key_h = ((height - 460.) * 0.16).clamp(48., 58.);
                let p_tool_h = (p_key_h - 8.).clamp(42., 48.);
                spawn_sudoku_controls(root, g, art, p_key_h, p_tool_h);
            } else {
                let side = (height - 26.).min(width * 0.45).max(160.);
                let top_h = (side * 0.095).clamp(36., 46.);
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(15.),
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
                        row_gap: Val::Px(9.),
                        ..default()
                    })
                    .with_children(|right| {
                        right
                            .spawn(Node {
                                width: Val::Percent(100.),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(7.),
                                ..row()
                            })
                            .with_children(|top| {
                                scifi_back_button(top, art, 98., top_h);
                                scifi_title_console(
                                    top,
                                    art,
                                    "数独乐园",
                                    art.puzzle_scifi.emblem_sudoku.clone(),
                                    Val::Auto,
                                    top_h,
                                    true,
                                );
                                scifi_clock_pill(top, art, clock_mmss.clone(), 92., top_h, true);
                            });

                        let dock_h = (side - top_h - 9.).max(200.);
                        let seg_h = (dock_h * 0.115).clamp(34., 46.);
                        let inner_h = (dock_h - 32. - 22. - seg_h - 36.).max(150.);
                        let tool_h = (inner_h * 0.25).clamp(42., 72.);
                        let key_h = ((inner_h - tool_h) * 0.49).clamp(52., 108.);

                        right
                            .spawn((
                                Node {
                                    width: Val::Percent(100.),
                                    flex_grow: 1.,
                                    padding: UiRect {
                                        left: Val::Px(16.),
                                        right: Val::Px(16.),
                                        top: Val::Px(15.),
                                        bottom: Val::Px(16.),
                                    },
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    row_gap: Val::Px(8.),
                                    ..default()
                                },
                                scifi_console_image(art.puzzle_scifi.console_emerald.clone()),
                            ))
                            .with_children(|dock| {
                                spawn_console_tag(dock, art, "CONTROL // HUD");
                                spawn_sudoku_progress_bar(dock, g, art);
                                dock.spawn(Node {
                                    width: Val::Percent(100.),
                                    column_gap: Val::Px(8.),
                                    ..row()
                                })
                                .with_children(|bar| {
                                    bar.spawn((
                                        Node {
                                            flex_grow: 1.35,
                                            flex_basis: Val::Px(0.),
                                            height: Val::Px(seg_h),
                                            padding: UiRect::all(Val::Px(3.)),
                                            column_gap: Val::Px(2.),
                                            align_items: AlignItems::Center,
                                            ..row()
                                        },
                                        scifi_track_image(art),
                                    ))
                                    .with_children(|seg| {
                                        for (sz, txt) in [(4, "4×4"), (6, "6×6"), (9, "9×9")] {
                                            scifi_seg_button(
                                                seg,
                                                art,
                                                txt,
                                                Action::SudokuSize(sz),
                                                g.size == sz,
                                                SciFiTone::Amber,
                                                seg_h - 6.,
                                            );
                                        }
                                    });
                                    bar.spawn((
                                        Node {
                                            flex_grow: 1.,
                                            flex_basis: Val::Px(0.),
                                            height: Val::Px(seg_h),
                                            padding: UiRect::all(Val::Px(3.)),
                                            column_gap: Val::Px(2.),
                                            align_items: AlignItems::Center,
                                            ..row()
                                        },
                                        scifi_track_image(art),
                                    ))
                                    .with_children(|seg| {
                                        scifi_seg_button(
                                            seg,
                                            art,
                                            "标准",
                                            Action::SudokuDifficulty(SudokuDifficulty::Medium),
                                            g.difficulty == SudokuDifficulty::Medium,
                                            SciFiTone::Emerald,
                                            seg_h - 6.,
                                        );
                                        scifi_seg_button(
                                            seg,
                                            art,
                                            "进阶",
                                            Action::SudokuDifficulty(SudokuDifficulty::Advanced),
                                            g.difficulty == SudokuDifficulty::Advanced,
                                            SciFiTone::Emerald,
                                            seg_h - 6.,
                                        );
                                    });
                                });

                                spawn_sudoku_controls(dock, g, art, key_h, tool_h);
                                if g.won || g.failed {
                                    let msg_col = if g.won { SCIFI_EMERALD } else { SCIFI_AMBER };
                                    dock.spawn(Node {
                                        width: Val::Percent(100.),
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    })
                                    .with_children(|m| label(m, art, g.progress_label(), 12.5, msg_col));
                                }
                            });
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
// 6. MAGIC SQUARE (Sci-Fi Quantum Core Matrix)
// ============================================================================
fn spawn_magic_square_board(
    parent: &mut ChildSpawnerCommands,
    g: &MagicSquareGame,
    art: &Art,
    board_side: f32,
) {
    let target = g.target_sum();
    let row_matched: [bool; 3] = std::array::from_fn(|r| {
        let full = (0..3).all(|c| g.cell(r * 3 + c) > 0);
        let sum: u32 = (0..3).map(|c| u32::from(g.cell(r * 3 + c))).sum();
        full && sum == target
    });
    let col_matched: [bool; 3] = std::array::from_fn(|c| {
        let full = (0..3).all(|r| g.cell(r * 3 + c) > 0);
        let sum: u32 = (0..3).map(|r| u32::from(g.cell(r * 3 + c))).sum();
        full && sum == target
    });

    let pad = 17.;
    let gap = 9.;
    let cell = ((board_side - pad * 2. - gap * 2.) / 3.).max(32.);
    let fs = (cell * 0.37).clamp(16., 36.);

    parent
        .spawn((
            Node {
                width: Val::Px(board_side),
                height: Val::Px(board_side),
                padding: UiRect::all(Val::Px(pad)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(gap),
                flex_shrink: 0.,
                ..default()
            },
            scifi_console_image(art.puzzle_scifi.console_emerald.clone()),
        ))
        .with_children(|tray| {
            spawn_console_tag(tray, art, "CORE // 3×3");
            // Twin-rail emerald laser conduits behind completed rows
            for r in 0..3 {
                if row_matched[r] {
                    let cy = pad + (r as f32) * (cell + gap) + cell * 0.5 - 12.;
                    tray.spawn((
                        SciFiPulse {
                            base: 0.78,
                            amp: 0.22,
                            speed: 3.6,
                            phase: r as f32,
                        },
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(8.),
                            right: Val::Px(8.),
                            top: Val::Px(cy),
                            height: Val::Px(24.),
                            ..default()
                        },
                        ImageNode::new(art.puzzle_scifi.conduit_h.clone()),
                    ));
                }
            }
            // Twin-rail emerald laser conduits behind completed columns
            for c in 0..3 {
                if col_matched[c] {
                    let cx = pad + (c as f32) * (cell + gap) + cell * 0.5 - 12.;
                    tray.spawn((
                        SciFiPulse {
                            base: 0.78,
                            amp: 0.22,
                            speed: 3.6,
                            phase: (c + 2) as f32,
                        },
                        Node {
                            position_type: PositionType::Absolute,
                            top: Val::Px(8.),
                            bottom: Val::Px(8.),
                            left: Val::Px(cx),
                            width: Val::Px(24.),
                            ..default()
                        },
                        ImageNode::new(art.puzzle_scifi.conduit_v.clone()),
                    ));
                }
            }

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
                        let empty = val == 0 && !selected;
                        let beam_hit = row_matched[r] || col_matched[c];

                        let img = if selected {
                            scifi_key_image(art, SciFiTone::Amber)
                        } else if given {
                            scifi_key_image(art, SciFiTone::Slate)
                        } else if empty {
                            scifi_socket_image(art)
                        } else {
                            scifi_key_image(art, SciFiTone::Titanium)
                        };
                        let fg = if selected {
                            Color::WHITE
                        } else if given {
                            Color::srgb_u8(242, 248, 255)
                        } else {
                            Color::srgb_u8(64, 242, 255)
                        };

                        let mut cmd = line.spawn((
                            Button,
                            Action::MagicSquareSelect(idx),
                            Node {
                                width: Val::Px(cell),
                                height: Val::Px(cell),
                                padding: UiRect::bottom(Val::Px(if empty { 0. } else { 3. })),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            img,
                        ));
                        if !empty {
                            cmd.insert(SciFiKeyTint);
                        }
                        cmd.with_children(|tile| {
                            if beam_hit && !selected {
                                tile.spawn((
                                    SciFiPulse {
                                        base: 0.72,
                                        amp: 0.28,
                                        speed: 4.0,
                                        phase: idx as f32 * 0.3,
                                    },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(1.),
                                        right: Val::Px(1.),
                                        top: Val::Px(1.),
                                        bottom: Val::Px(3.),
                                        border: UiRect::all(Val::Px(2.)),
                                        ..default()
                                    },
                                    BorderColor(SCIFI_EMERALD),
                                    BorderRadius::all(Val::Px(6.)),
                                ));
                            }
                            if selected {
                                tile.spawn((
                                    SciFiPulse {
                                        base: 0.85,
                                        amp: 0.15,
                                        speed: 4.2,
                                        phase: 0.,
                                    },
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(-2.),
                                        right: Val::Px(-2.),
                                        top: Val::Px(-2.),
                                        bottom: Val::Px(-1.),
                                        ..default()
                                    },
                                    scifi_reticle_image(art),
                                ));
                            }
                            if given && !selected {
                                for (l, r_in, t, b) in [
                                    (Some(11.), None, Some(11.), None),
                                    (None, Some(11.), Some(11.), None),
                                    (Some(11.), None, None, Some(13.)),
                                    (None, Some(11.), None, Some(13.)),
                                ] {
                                    tile.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: l.map(Val::Px).unwrap_or(Val::Auto),
                                            right: r_in.map(Val::Px).unwrap_or(Val::Auto),
                                            top: t.map(Val::Px).unwrap_or(Val::Auto),
                                            bottom: b.map(Val::Px).unwrap_or(Val::Auto),
                                            width: Val::Px(4.),
                                            height: Val::Px(4.),
                                            ..default()
                                        },
                                        BackgroundColor(SCIFI_CYAN.with_alpha(0.88)),
                                    ));
                                }
                            }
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
                                        font_size: (cell * 0.21).clamp(9., 13.),
                                        ..default()
                                    },
                                    TextColor(if selected {
                                        Color::WHITE
                                    } else {
                                        Color::srgb_u8(78, 226, 255)
                                    }),
                                    TextLayout::new_with_justify(JustifyText::Center),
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
            column_gap: Val::Px(7.),
            ..row()
        })
        .with_children(|tools| {
            scifi_tool_button(
                tools,
                art,
                "笔记",
                art.puzzle_scifi.ico_pencil.clone(),
                Action::MagicSquareNotes,
                if g.note_mode() {
                    SciFiTone::Emerald
                } else {
                    SciFiTone::Titanium
                },
                tool_h,
            );
            scifi_tool_button(
                tools,
                art,
                "清除",
                art.puzzle_scifi.ico_eraser.clone(),
                Action::MagicSquareClear,
                SciFiTone::Titanium,
                tool_h,
            );
            scifi_tool_button(
                tools,
                art,
                "提示",
                art.puzzle_scifi.ico_bulb.clone(),
                Action::MagicSquareHint,
                SciFiTone::Titanium,
                tool_h,
            );
            scifi_tool_button(
                tools,
                art,
                "重开",
                art.puzzle_scifi.ico_reset.clone(),
                Action::MagicSquareReset,
                SciFiTone::Crimson,
                tool_h,
            );
        });
    for row_digits in [[1u8, 2, 3, 4, 5], [6, 7, 8, 9, 0]] {
        parent
            .spawn(Node {
                width: Val::Percent(100.),
                column_gap: Val::Px(7.),
                ..row()
            })
            .with_children(|r| {
                for d in row_digits {
                    r.spawn((
                        Button,
                        Action::MagicSquareDigit(d),
                        SciFiKeyTint,
                        Node {
                            flex_grow: 1.,
                            flex_basis: Val::Px(0.),
                            height: Val::Px(key_h),
                            padding: UiRect::bottom(Val::Px(3.)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        scifi_key_image(art, SciFiTone::Titanium),
                    ))
                    .with_children(|k| {
                        label(
                            k,
                            art,
                            d.to_string(),
                            (key_h * 0.36).clamp(20., 30.),
                            SciFiTone::Titanium.text_color(),
                        );
                    });
                }
            });
    }
    parent
        .spawn(Node {
            width: Val::Percent(100.),
            column_gap: Val::Px(8.),
            ..row()
        })
        .with_children(|bottom| {
            bottom
                .spawn((
                    Button,
                    Action::MagicSquareNew,
                    SciFiKeyTint,
                    Node {
                        flex_grow: 0.37,
                        flex_basis: Val::Px(0.),
                        height: Val::Px(action_h),
                        padding: UiRect::bottom(Val::Px(3.)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(6.),
                        ..row()
                    },
                    BackgroundColor(Color::NONE),
                    scifi_key_image(art, SciFiTone::Amber),
                ))
                .with_children(|b| {
                    b.spawn((
                        Node {
                            width: Val::Px(17.),
                            height: Val::Px(17.),
                            ..default()
                        },
                        ImageNode::new(art.puzzle_scifi.ico_refresh.clone()),
                    ));
                    label(b, art, "换题", 15.5, Color::WHITE);
                });

            bottom
                .spawn((
                    Button,
                    Action::MagicSquareCheck,
                    SciFiKeyTint,
                    Node {
                        flex_grow: 0.63,
                        flex_basis: Val::Px(0.),
                        height: Val::Px(action_h),
                        padding: UiRect::bottom(Val::Px(3.)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(6.),
                        ..row()
                    },
                    BackgroundColor(Color::NONE),
                    scifi_key_image(art, SciFiTone::Emerald),
                ))
                .with_children(|b| {
                    b.spawn((
                        Node {
                            width: Val::Px(17.),
                            height: Val::Px(17.),
                            ..default()
                        },
                        ImageNode::new(art.puzzle_scifi.ico_check.clone()),
                    ));
                    label(b, art, "检查答案", 15.5, Color::WHITE);
                });
        });
}

fn spawn_magic_sum_chip(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: String,
    matched: bool,
) {
    let (bg, border, fg) = if matched {
        (
            Color::srgba_u8(8, 56, 44, 240),
            SCIFI_EMERALD,
            Color::srgb_u8(132, 255, 212),
        )
    } else {
        (
            Color::srgba_u8(58, 36, 14, 238),
            SCIFI_AMBER,
            Color::srgb_u8(255, 220, 128),
        )
    };
    parent
        .spawn((
            Node {
                height: Val::Px(29.),
                padding: UiRect::horizontal(Val::Px(11.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(5.),
                border: UiRect::all(Val::Px(1.2)),
                flex_shrink: 0.,
                ..row()
            },
            BackgroundColor(bg),
            BorderColor(border),
            BorderRadius::all(Val::Px(4.)),
        ))
        .with_children(|c| {
            label(c, art, text, 12.5, fg);
            if matched {
                c.spawn((
                    Node {
                        width: Val::Px(10.),
                        height: Val::Px(10.),
                        ..default()
                    },
                    ImageNode::new(art.puzzle_scifi.ico_check.clone()).with_color(SCIFI_EMERALD),
                ));
            }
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
    let clock_mmss = g.clock_mmss();
    let target = g.target_sum();
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(if portrait { 12. } else { 13. })),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(SCIFI_BG_DEEP),
        ))
        .with_children(|root| {
            spawn_scifi_backdrop(root, art, false);
            if portrait {
                root.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                })
                .with_children(|top| {
                    scifi_back_button(top, art, 90., 36.);
                    scifi_title_console(
                        top,
                        art,
                        "幻方",
                        art.puzzle_scifi.emblem_magic.clone(),
                        Val::Auto,
                        36.,
                        false,
                    );
                    scifi_clock_pill(top, art, clock_mmss.clone(), 88., 36., false);
                });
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
                let plaque_h = 50.;
                let side = (height - 26. - plaque_h - 8.).min(width * 0.41).max(160.);
                let right_h = side + plaque_h + 8.;
                let top_h = (right_h * 0.095).clamp(36., 46.);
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
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(8.),
                        ..default()
                    })
                    .with_children(|left| {
                        spawn_magic_square_board(left, g, art, side);
                        left.spawn((
                            Node {
                                width: Val::Px(side),
                                height: Val::Px(plaque_h),
                                padding: UiRect::horizontal(Val::Px(11.)),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(6.),
                                ..row()
                            },
                            scifi_plaque_image(art),
                        ))
                        .with_children(|plaque| {
                            if g.won()
                                || g.feedback().contains("不正确")
                                || g.feedback().contains("空格")
                            {
                                let msg_color = if g.won() {
                                    SCIFI_EMERALD
                                } else {
                                    Color::srgb_u8(255, 118, 138)
                                };
                                plaque
                                    .spawn(Node {
                                        width: Val::Percent(100.),
                                        justify_content: JustifyContent::Center,
                                        ..default()
                                    })
                                    .with_children(|c| {
                                        label(c, art, g.feedback(), 12., msg_color)
                                    });
                            } else {
                                plaque
                                    .spawn(Node {
                                        column_gap: Val::Px(6.),
                                        align_items: AlignItems::Center,
                                        ..row()
                                    })
                                    .with_children(|sums| {
                                        let (r, c) = g
                                            .selected()
                                            .map(|sel| (sel / 3, sel % 3))
                                            .unwrap_or((0, 0));
                                        let row_full = (0..3).all(|cc| g.cell(r * 3 + cc) > 0);
                                        let col_full = (0..3).all(|rr| g.cell(rr * 3 + c) > 0);
                                        let row_sum: u32 =
                                            (0..3).map(|cc| u32::from(g.cell(r * 3 + cc))).sum();
                                        let col_sum: u32 =
                                            (0..3).map(|rr| u32::from(g.cell(rr * 3 + c))).sum();
                                        spawn_magic_sum_chip(
                                            sums,
                                            art,
                                            format!("行和 {row_sum}"),
                                            row_full && row_sum == target,
                                        );
                                        spawn_magic_sum_chip(
                                            sums,
                                            art,
                                            format!("列和 {col_sum}"),
                                            col_full && col_sum == target,
                                        );
                                    });
                                label(
                                    plaque,
                                    art,
                                    "各行·列·对角线同和",
                                    11.,
                                    Color::srgb_u8(156, 210, 242),
                                );
                            }
                        });
                    });

                    main.spawn(Node {
                        flex_grow: 1.,
                        flex_basis: Val::Px(0.),
                        min_width: Val::Px(0.),
                        height: Val::Px(right_h),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceBetween,
                        row_gap: Val::Px(9.),
                        ..default()
                    })
                    .with_children(|right| {
                        right
                            .spawn(Node {
                                width: Val::Percent(100.),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                column_gap: Val::Px(7.),
                                ..row()
                            })
                            .with_children(|top| {
                                scifi_back_button(top, art, 98., top_h);
                                scifi_title_console(
                                    top,
                                    art,
                                    "幻方",
                                    art.puzzle_scifi.emblem_magic.clone(),
                                    Val::Auto,
                                    top_h,
                                    true,
                                );
                                scifi_clock_pill(top, art, clock_mmss.clone(), 92., top_h, false);
                            });

                        let dock_h = (right_h - top_h - 9.).max(200.);
                        let inner_h = (dock_h - 32. - 32.).max(160.);
                        let tool_h = (inner_h * 0.21).clamp(42., 74.);
                        let action_h = (inner_h * 0.22).clamp(46., 78.);
                        let key_h = ((inner_h - tool_h - action_h) * 0.50).clamp(52., 104.);

                        right
                            .spawn((
                                Node {
                                    width: Val::Percent(100.),
                                    flex_grow: 1.,
                                    padding: UiRect {
                                        left: Val::Px(16.),
                                        right: Val::Px(16.),
                                        top: Val::Px(15.),
                                        bottom: Val::Px(16.),
                                    },
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    row_gap: Val::Px(7.),
                                    ..default()
                                },
                                scifi_console_image(art.puzzle_scifi.console_emerald.clone()),
                            ))
                            .with_children(|dock| {
                                spawn_console_tag(dock, art, "CONTROL // HUD");
                                spawn_magic_square_controls(dock, g, art, tool_h, key_h, action_h);
                            });
                    });
                });
            }
        });
}

// ============================================================================
// 7. TWENTY-FOUR (Sci-Fi Holographic Data-Card Arena)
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
    let suit_idx = (suit % 4) as usize;
    let is_red = matches!(suit_idx, 1 | 3);
    let ink = if used {
        if is_red {
            Color::srgb_u8(255, 118, 146)
        } else {
            Color::srgb_u8(112, 206, 232)
        }
    } else if is_red {
        Color::srgb_u8(224, 34, 72)
    } else {
        Color::srgb_u8(12, 32, 68)
    };
    let wm_color = ink.with_alpha(if used { 0.10 } else { 0.11 });
    let corner_fs = (card_h * 0.115).clamp(13., 24.);
    let center_fs = (card_h * 0.36).clamp(36., 72.);
    let pip_sz = (card_h * 0.105).clamp(12., 21.);
    let wm_sz = (card_w * 0.58).clamp(52., 96.);
    let suit_handle = art.puzzle_scifi.suits[suit_idx].clone();

    let mut wrapper = parent.spawn(Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        margin: UiRect::top(Val::Px(if used { 8. } else { 0. })),
        ..default()
    });
    if !used {
        wrapper.insert(SciFiCardFloat {
            phase: idx as f32 * 0.9,
        });
    }
    wrapper.with_children(|slot| {
        slot.spawn((
            Button,
            Action::TwentyFourCard(idx),
            SciFiKeyTint,
            Node {
                width: Val::Px(card_w),
                height: Val::Px(card_h),
                padding: UiRect {
                    left: Val::Px(13.),
                    right: Val::Px(13.),
                    top: Val::Px(10.),
                    bottom: Val::Px(13.),
                },
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(Color::NONE),
            scifi_card_image(art, is_red, used),
        ))
        .with_children(|card| {
            // Centered suit watermark
            card.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.),
                    right: Val::Px(0.),
                    top: Val::Px(0.),
                    bottom: Val::Px(0.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .with_children(|wm| {
                wm.spawn((
                    Node {
                        width: Val::Px(wm_sz),
                        height: Val::Px(wm_sz),
                        ..default()
                    },
                    ImageNode::new(suit_handle.clone()).with_color(wm_color),
                ));
            });

            if used {
                card.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(11.),
                        top: Val::Px(11.),
                        padding: UiRect::axes(Val::Px(6.), Val::Px(1.5)),
                        border: UiRect::all(Val::Px(1.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba_u8(8, 68, 52, 240)),
                    BorderColor(SCIFI_EMERALD),
                    BorderRadius::all(Val::Px(3.)),
                ))
                .with_children(|badge| {
                    label(badge, art, "已用", 9.5, Color::srgb_u8(156, 255, 224));
                });
            }

            // Top-left corner pip
            card.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                align_self: AlignSelf::FlexStart,
                row_gap: Val::Px(1.),
                ..default()
            })
            .with_children(|tl| {
                label(tl, art, value.to_string(), corner_fs, ink);
                tl.spawn((
                    Node {
                        width: Val::Px(pip_sz),
                        height: Val::Px(pip_sz),
                        ..default()
                    },
                    ImageNode::new(suit_handle.clone()).with_color(ink),
                ));
            });

            // Center numeral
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

            // Bottom-right corner pip
            card.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                align_self: AlignSelf::FlexEnd,
                row_gap: Val::Px(1.),
                ..default()
            })
            .with_children(|br| {
                br.spawn((
                    Node {
                        width: Val::Px(pip_sz),
                        height: Val::Px(pip_sz),
                        ..default()
                    },
                    ImageNode::new(suit_handle).with_color(ink),
                ));
                label(br, art, value.to_string(), corner_fs, ink);
            });
        });

        // Dotted laser data-feed tick under used cards pointing to the formula console
        if used {
            slot.spawn((
                SciFiPulse {
                    base: 0.45,
                    amp: 0.45,
                    speed: 5.0,
                    phase: idx as f32,
                },
                Node {
                    width: Val::Px(2.),
                    height: Val::Px(12.),
                    margin: UiRect::top(Val::Px(2.)),
                    ..default()
                },
                BackgroundColor(SCIFI_EMERALD),
            ));
        }
    });
}

fn spawn_twenty_four_tab(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    idx: usize,
    active: bool,
    solved: bool,
) {
    let text = format!("第 {} 题", idx + 1);
    let tone = if active {
        Some(SciFiTone::Amber)
    } else if solved {
        Some(SciFiTone::Emerald)
    } else {
        None
    };
    let fg = tone
        .map(SciFiTone::text_color)
        .unwrap_or(Color::srgb_u8(132, 182, 222));
    let mut cmd = parent.spawn((
        Button,
        Action::TwentyFourSelectPuzzle(idx),
        Node {
            flex_grow: 1.,
            flex_basis: Val::Px(0.),
            height: Val::Px(32.),
            padding: UiRect {
                left: Val::Px(8.),
                right: Val::Px(8.),
                top: Val::Px(0.),
                bottom: Val::Px(if tone.is_some() { 2. } else { 0. }),
            },
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(4.),
            ..row()
        },
        BackgroundColor(Color::NONE),
    ));
    if let Some(t) = tone {
        cmd.insert((SciFiKeyTint, scifi_key_image(art, t)));
    }
    cmd.with_children(|btn| {
        label(btn, art, text, 12.5, fg);
        if solved {
            btn.spawn((
                Node {
                    width: Val::Px(11.),
                    height: Val::Px(11.),
                    ..default()
                },
                ImageNode::new(art.puzzle_scifi.ico_check.clone()),
            ));
        }
    });
}

fn spawn_tf_op_key(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    sym: &str,
    action: Action,
    tone: SciFiTone,
    width: f32,
    height: f32,
) {
    parent
        .spawn((
            Button,
            action,
            SciFiKeyTint,
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                padding: UiRect::bottom(Val::Px(3.)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
            scifi_key_image(art, tone),
        ))
        .with_children(|k| {
            label(k, art, sym, (height * 0.42).clamp(20., 28.), tone.text_color());
        });
}

fn spawn_tf_action_key(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    lbl: String,
    icon: Handle<Image>,
    action: Action,
    tone: SciFiTone,
    width: Val,
    height: f32,
    icon_after: bool,
) {
    parent
        .spawn((
            Button,
            action,
            SciFiKeyTint,
            Node {
                width,
                flex_grow: if width == Val::Auto { 1. } else { 0. },
                height: Val::Px(height),
                padding: UiRect {
                    left: Val::Px(8.),
                    right: Val::Px(8.),
                    top: Val::Px(0.),
                    bottom: Val::Px(3.),
                },
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(5.),
                ..row()
            },
            BackgroundColor(Color::NONE),
            scifi_key_image(art, tone),
        ))
        .with_children(|b| {
            if !icon_after {
                let ico_sz = (height * 0.32).clamp(15., 20.);
                b.spawn((
                    Node {
                        width: Val::Px(ico_sz),
                        height: Val::Px(ico_sz),
                        ..default()
                    },
                    ImageNode::new(icon.clone()),
                ));
            }
            label(b, art, lbl, (height * 0.28).clamp(13., 17.), tone.text_color());
            if icon_after {
                let ico_sz = (height * 0.30).clamp(14., 19.);
                b.spawn((
                    Node {
                        width: Val::Px(ico_sz),
                        height: Val::Px(ico_sz),
                        ..default()
                    },
                    ImageNode::new(icon),
                ));
            }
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
            Color::srgba_u8(64, 34, 12, 240),
            SCIFI_AMBER,
            Color::srgb_u8(255, 226, 132),
            g.feedback.clone(),
        )
    } else if p.solved {
        (
            Color::srgba_u8(8, 56, 44, 242),
            SCIFI_EMERALD,
            Color::srgb_u8(132, 255, 212),
            "= 24 ✓".to_owned(),
        )
    } else if let Some(val) = eval {
        (
            Color::srgba_u8(64, 34, 12, 242),
            SCIFI_AMBER,
            Color::srgb_u8(255, 226, 132),
            format!("当前 = {}", val.format_value()),
        )
    } else if !p.tokens.is_empty() {
        (
            Color::srgba_u8(18, 42, 74, 235),
            SCIFI_CYAN,
            Color::srgb_u8(148, 236, 255),
            "待补全".to_owned(),
        )
    } else {
        (
            Color::srgba_u8(12, 34, 62, 235),
            SCIFI_CYAN.with_alpha(0.75),
            Color::srgb_u8(148, 236, 255),
            "拼出 24".to_owned(),
        )
    };

    let card_h = (height - 216.).clamp(112., 224.);
    let card_w = (card_h * 0.78).clamp(86., 174.);
    let card_gap = ((width - 140. - card_w * 4.) / 3.).clamp(16., 38.);
    let btn_h = (height * 0.13).clamp(42., 62.);
    let op_w = ((width - 420.) / 7.2).clamp(44., 76.);
    let act_sm_w = ((width - 120. - op_w * 6. - 60.) * 0.215).clamp(72., 112.);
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
                padding: UiRect::axes(Val::Px(13.), Val::Px(11.)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                row_gap: Val::Px(8.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(SCIFI_BG_DEEP),
        ))
        .with_children(|root| {
            spawn_scifi_backdrop(root, art, true);

            // Top HUD Bar
            root.spawn(Node {
                width: Val::Percent(100.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(7.),
                ..row()
            })
            .with_children(|top| {
                scifi_back_button(top, art, 92., 38.);
                scifi_title_console(
                    top,
                    art,
                    "24点挑战",
                    art.puzzle_scifi.emblem_cards.clone(),
                    Val::Px(118.),
                    38.,
                    false,
                );
                top.spawn((
                    Node {
                        flex_grow: 1.,
                        flex_basis: Val::Px(0.),
                        height: Val::Px(38.),
                        padding: UiRect::all(Val::Px(2.5)),
                        column_gap: Val::Px(3.),
                        align_items: AlignItems::Center,
                        ..row()
                    },
                    scifi_track_image(art),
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
                scifi_clock_pill(top, art, clock, 86., 38., false);
                top.spawn((
                    Button,
                    Action::TwentyFourNewRound,
                    SciFiKeyTint,
                    Node {
                        width: Val::Px(96.),
                        height: Val::Px(38.),
                        padding: UiRect {
                            left: Val::Px(8.),
                            right: Val::Px(8.),
                            top: Val::Px(0.),
                            bottom: Val::Px(3.),
                        },
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(4.),
                        flex_shrink: 0.,
                        ..row()
                    },
                    BackgroundColor(Color::NONE),
                    scifi_key_image(art, SciFiTone::Amber),
                ))
                .with_children(|b| {
                    b.spawn((
                        Node {
                            width: Val::Px(14.),
                            height: Val::Px(14.),
                            ..default()
                        },
                        ImageNode::new(art.puzzle_scifi.ico_refresh.clone()),
                    ));
                    label(b, art, "换 3 题", 13., Color::WHITE);
                });
            });

            // Holographic Tactical Card Viewport
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    padding: UiRect {
                        left: Val::Px(18.),
                        right: Val::Px(18.),
                        top: Val::Px(14.),
                        bottom: Val::Px(14.),
                    },
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(8.),
                    ..default()
                },
                scifi_console_image(art.puzzle_scifi.console_arena.clone()),
            ))
            .with_children(|arena| {
                spawn_console_tag(arena, art, "ARENA // TARGET 24");

                // 4 Floating Chamfered Holographic Data-Cards
                arena
                    .spawn(Node {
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

                // Formula Processor Console
                arena
                    .spawn((
                        Node {
                            width: Val::Percent(100.),
                            height: Val::Px(56.),
                            padding: UiRect::horizontal(Val::Px(16.)),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.),
                            ..row()
                        },
                        scifi_plaque_image(art),
                    ))
                    .with_children(|expr| {
                        expr.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.),
                            ..row()
                        })
                        .with_children(|left| {
                            let expr_fs = if p.tokens.is_empty() { 15. } else { 22. };
                            let expr_color = if p.tokens.is_empty() {
                                Color::srgb_u8(148, 204, 236)
                            } else {
                                Color::srgb_u8(238, 248, 255)
                            };
                            label(left, art, p.expr_text(), expr_fs, expr_color);
                            if !p.solved && !p.tokens.is_empty() && p.used_cards_count() < 4 {
                                left.spawn((
                                    SciFiPulse {
                                        base: 0.72,
                                        amp: 0.28,
                                        speed: 4.5,
                                        phase: 0.,
                                    },
                                    Node {
                                        width: Val::Px(34.),
                                        height: Val::Px(28.),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(Val::Px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba_u8(68, 38, 12, 230)),
                                    BorderColor(SCIFI_AMBER),
                                    BorderRadius::all(Val::Px(3.)),
                                ))
                                .with_children(|slot| {
                                    label(slot, art, "?", 15.5, Color::srgb_u8(255, 226, 132));
                                });
                            }
                        });

                        expr.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.),
                            ..row()
                        })
                        .with_children(|right| {
                            right
                                .spawn((
                                    Node {
                                        height: Val::Px(34.),
                                        padding: UiRect::horizontal(Val::Px(12.)),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(Val::Px(1.2)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba_u8(12, 34, 62, 238)),
                                    BorderColor(SCIFI_CYAN.with_alpha(0.85)),
                                    BorderRadius::all(Val::Px(4.)),
                                ))
                                .with_children(|t| {
                                    label(t, art, "目标 24", 13., Color::srgb_u8(132, 238, 255));
                                });

                            right
                                .spawn((
                                    Node {
                                        height: Val::Px(36.),
                                        padding: UiRect::horizontal(Val::Px(14.)),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(Val::Px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(res_bg),
                                    BorderColor(res_border),
                                    BorderRadius::all(Val::Px(4.)),
                                ))
                                .with_children(|res| {
                                    label(res, art, res_text, 14.5, res_fg);
                                });
                        });
                    });
            });

            // Bottom Tactical Operator & Action Bar
            root.spawn(Node {
                width: Val::Percent(100.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(8.),
                ..row()
            })
            .with_children(|bar| {
                bar.spawn(Node {
                    column_gap: Val::Px(6.5),
                    ..row()
                })
                .with_children(|ops| {
                    for op in [OpKind::Add, OpKind::Sub, OpKind::Mul, OpKind::Div] {
                        spawn_tf_op_key(
                            ops,
                            art,
                            op.symbol(),
                            Action::TwentyFourOp(op),
                            SciFiTone::Titanium,
                            op_w,
                            btn_h,
                        );
                    }
                    spawn_tf_op_key(
                        ops,
                        art,
                        "(",
                        Action::TwentyFourParen(true),
                        SciFiTone::Indigo,
                        op_w,
                        btn_h,
                    );
                    spawn_tf_op_key(
                        ops,
                        art,
                        ")",
                        Action::TwentyFourParen(false),
                        SciFiTone::Indigo,
                        op_w,
                        btn_h,
                    );
                });

                bar.spawn(Node {
                    flex_grow: 1.,
                    justify_content: JustifyContent::FlexEnd,
                    column_gap: Val::Px(6.5),
                    ..row()
                })
                .with_children(|tools| {
                    spawn_tf_action_key(
                        tools,
                        art,
                        "退格".to_owned(),
                        art.puzzle_scifi.ico_backspace.clone(),
                        Action::TwentyFourBackspace,
                        SciFiTone::Titanium,
                        Val::Px(act_sm_w),
                        btn_h,
                        false,
                    );
                    spawn_tf_action_key(
                        tools,
                        art,
                        "提示".to_owned(),
                        art.puzzle_scifi.ico_bulb.clone(),
                        Action::TwentyFourHint,
                        SciFiTone::Titanium,
                        Val::Px(act_sm_w),
                        btn_h,
                        false,
                    );
                    spawn_tf_action_key(
                        tools,
                        art,
                        "清空".to_owned(),
                        art.puzzle_scifi.ico_clear.clone(),
                        Action::TwentyFourClear,
                        SciFiTone::Crimson,
                        Val::Px(act_sm_w),
                        btn_h,
                        false,
                    );
                    spawn_tf_action_key(
                        tools,
                        art,
                        next_label,
                        art.puzzle_scifi.ico_arrow_right.clone(),
                        Action::TwentyFourNext,
                        SciFiTone::Emerald,
                        Val::Auto,
                        btn_h,
                        true,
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
