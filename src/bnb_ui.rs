use super::*;
use crate::bnb_game::{
    BnbActor, BnbBlastPiece, BnbChar, BnbGame, BnbItemKind, BnbPlayMode, BnbScreen,
    BnbTheme, BnbTile,
};

const SCENE_W: f32 = 1568.;
const SCENE_H: f32 = 720.;

pub(super) struct BnbArt {
    pub bazzi: Handle<Image>,
    pub dao: Handle<Image>,
    pub dizni: Handle<Image>,
    pub ethi: Handle<Image>,
    pub pirate: Handle<Image>,
    pub bomb_fresh: Handle<Image>,
    pub bomb_pulse: Handle<Image>,
    pub bomb_urgent: Handle<Image>,
    pub bomb_icon: Handle<Image>,
    pub blast_center: Handle<Image>,
    pub blast_mid_h: Handle<Image>,
    pub blast_mid_v: Handle<Image>,
    pub blast_tip_l: Handle<Image>,
    pub blast_tip_r: Handle<Image>,
    pub blast_tip_u: Handle<Image>,
    pub blast_tip_d: Handle<Image>,
    pub trap_bubble: Handle<Image>,
    pub house_red: Handle<Image>,
    pub house_yellow: Handle<Image>,
    pub house_blue: Handle<Image>,
    pub crate_orange: Handle<Image>,
    pub crate_red: Handle<Image>,
    pub bush: Handle<Image>,
    pub barrel: Handle<Image>,
    pub ice_block: Handle<Image>,
    pub ice_cube: Handle<Image>,
    pub candy_house: Handle<Image>,
    pub candy_box: Handle<Image>,
    pub item_potion: Handle<Image>,
    pub item_potion_gold: Handle<Image>,
    pub item_skate: Handle<Image>,
    pub item_kick: Handle<Image>,
    pub item_needle: Handle<Image>,
    pub item_dart: Handle<Image>,
    pub item_shield: Handle<Image>,
    pub item_ufo: Handle<Image>,
}

/// Every asset path uses a full literal string so scripts/android.sh bundles & converts all WebP files.
pub(super) fn load_bnb_art(assets: &AssetServer) -> BnbArt {
    BnbArt {
        bazzi: assets.load(image_asset_path("bomber/bnb-bazzi.png")),
        dao: assets.load(image_asset_path("bomber/bnb-dao.png")),
        dizni: assets.load(image_asset_path("bomber/bnb-dizni.png")),
        ethi: assets.load(image_asset_path("bomber/bnb-ethi.png")),
        pirate: assets.load(image_asset_path("bomber/bnb-pirate.png")),
        bomb_fresh: assets.load(image_asset_path("bomber/bnb-bomb-fresh.png")),
        bomb_pulse: assets.load(image_asset_path("bomber/bnb-bomb-pulse.png")),
        bomb_urgent: assets.load(image_asset_path("bomber/bnb-bomb-urgent.png")),
        bomb_icon: assets.load(image_asset_path("bomber/bnb-bomb-icon.png")),
        blast_center: assets.load(image_asset_path("bomber/bnb-blast-center.png")),
        blast_mid_h: assets.load(image_asset_path("bomber/bnb-blast-mid-h.png")),
        blast_mid_v: assets.load(image_asset_path("bomber/bnb-blast-mid-v.png")),
        blast_tip_l: assets.load(image_asset_path("bomber/bnb-blast-tip-l.png")),
        blast_tip_r: assets.load(image_asset_path("bomber/bnb-blast-tip-r.png")),
        blast_tip_u: assets.load(image_asset_path("bomber/bnb-blast-tip-u.png")),
        blast_tip_d: assets.load(image_asset_path("bomber/bnb-blast-tip-d.png")),
        trap_bubble: assets.load(image_asset_path("bomber/bnb-trap-bubble.png")),
        house_red: assets.load(image_asset_path("bomber/bnb-house-red.png")),
        house_yellow: assets.load(image_asset_path("bomber/bnb-house-yellow.png")),
        house_blue: assets.load(image_asset_path("bomber/bnb-house-blue.png")),
        crate_orange: assets.load(image_asset_path("bomber/bnb-crate-orange.png")),
        crate_red: assets.load(image_asset_path("bomber/bnb-crate-red.png")),
        bush: assets.load(image_asset_path("bomber/bnb-bush.png")),
        barrel: assets.load(image_asset_path("bomber/bnb-barrel.png")),
        ice_block: assets.load(image_asset_path("bomber/bnb-ice-block.png")),
        ice_cube: assets.load(image_asset_path("bomber/bnb-ice-cube.png")),
        candy_house: assets.load(image_asset_path("bomber/bnb-candy-house.png")),
        candy_box: assets.load(image_asset_path("bomber/bnb-candy-box.png")),
        item_potion: assets.load(image_asset_path("bomber/bnb-item-potion.png")),
        item_potion_gold: assets.load(image_asset_path("bomber/bnb-item-potion-gold.png")),
        item_skate: assets.load(image_asset_path("bomber/bnb-item-skate.png")),
        item_kick: assets.load(image_asset_path("bomber/bnb-item-kick.png")),
        item_needle: assets.load(image_asset_path("bomber/bnb-item-needle.png")),
        item_dart: assets.load(image_asset_path("bomber/bnb-item-dart.png")),
        item_shield: assets.load(image_asset_path("bomber/bnb-item-shield.png")),
        item_ufo: assets.load(image_asset_path("bomber/bnb-item-ufo.png")),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BnbAction {
    BackLobby,
    SelectMode(BnbPlayMode),
    SelectChar(BnbChar),
    SelectTheme(BnbTheme),
    StartMatch,
    TogglePause,
    Restart,
    NextLevel,
    PlaceBomb,
    UseNeedle,
    UseDart,
    UseShield,
}

pub(super) fn apply_bnb_action(s: &mut Session, action: BnbAction) {
    match action {
        BnbAction::BackLobby => s.bnb.open_lobby(),
        BnbAction::SelectMode(m) => s.bnb.select_mode(m),
        BnbAction::SelectChar(c) => s.bnb.select_char(c),
        BnbAction::SelectTheme(t) => s.bnb.select_theme(t),
        BnbAction::StartMatch => s.bnb.start_match(),
        BnbAction::TogglePause => s.bnb.toggle_pause(),
        BnbAction::Restart => s.bnb.restart(),
        BnbAction::NextLevel => s.bnb.next_level(),
        BnbAction::PlaceBomb => {
            s.bnb.place_bomb();
        }
        BnbAction::UseNeedle => {
            s.bnb.use_needle();
        }
        BnbAction::UseDart => {
            s.bnb.use_dart();
        }
        BnbAction::UseShield => {
            s.bnb.use_shield();
        }
    }
    s.ui_dirty = true;
}

fn char_handle(art: &BnbArt, ch: BnbChar) -> Handle<Image> {
    match ch {
        BnbChar::Bazzi => art.bazzi.clone(),
        BnbChar::Dao => art.dao.clone(),
        BnbChar::Dizni => art.dizni.clone(),
        BnbChar::Ethi => art.ethi.clone(),
        BnbChar::PirateBoss => art.pirate.clone(),
    }
}

fn item_handle(art: &BnbArt, kind: BnbItemKind) -> Handle<Image> {
    match kind {
        BnbItemKind::Bubble => art.bomb_icon.clone(),
        BnbItemKind::Potion => art.item_potion.clone(),
        BnbItemKind::PotionGold => art.item_potion_gold.clone(),
        BnbItemKind::Skate => art.item_skate.clone(),
        BnbItemKind::Kick => art.item_kick.clone(),
        BnbItemKind::Needle => art.item_needle.clone(),
        BnbItemKind::Dart => art.item_dart.clone(),
        BnbItemKind::Shield => art.item_shield.clone(),
        BnbItemKind::Ufo => art.item_ufo.clone(),
    }
}

fn area(x: f32, y: f32, w: f32, h: f32, ox: f32, oy: f32, k: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(ox + x * k),
        top: Val::Px(oy + y * k),
        width: Val::Px(w * k),
        height: Val::Px(h * k),
        ..default()
    }
}

fn glass_box(
    p: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    ox: f32,
    oy: f32,
    k: f32,
    fill: Color,
    border: Color,
    radius: f32,
    bw: f32,
) {
    p.spawn((
        Node {
            border: UiRect::all(Val::Px((bw * k).max(1.))),
            ..area(x, y, w, h, ox, oy, k)
        },
        BackgroundColor(fill),
        BorderColor(border),
        BorderRadius::all(Val::Px(radius * k)),
    ));
}

#[allow(clippy::too_many_arguments)]
fn glass_btn(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    ox: f32,
    oy: f32,
    k: f32,
    fill: Color,
    border: Color,
    radius: f32,
    bw: f32,
    label: &str,
    font_size: f32,
    text_color: Color,
    action: Action,
) {
    p.spawn((
        Button,
        action,
        Node {
            border: UiRect::all(Val::Px((bw * k).max(1.))),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(x, y, w, h, ox, oy, k)
        },
        BackgroundColor(fill),
        BorderColor(border),
        BorderRadius::all(Val::Px(radius * k)),
    ))
    .with_children(|b| {
        if !label.is_empty() {
            b.spawn((
                Text::new(label),
                TextFont {
                    font: art.font.clone(),
                    font_size: (font_size * k).max(8.),
                    ..default()
                },
                TextColor(text_color),
            ));
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn txt_at(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    ox: f32,
    oy: f32,
    k: f32,
    size: f32,
    color: Color,
) {
    p.spawn(Node {
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..area(x, y, w, h, ox, oy, k)
    })
    .with_children(|n| {
        n.spawn((
            Text::new(text),
            TextFont {
                font: art.font.clone(),
                font_size: (size * k).max(7.),
                ..default()
            },
            TextColor(color),
        ));
    });
}

fn tag_pill(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    text: &str,
    cx: f32,
    cy: f32,
    ox: f32,
    oy: f32,
    k: f32,
    bg: Color,
    size: f32,
) {
    let w = (text.chars().count() as f32 * size * 0.96 + 26.).max(64.);
    let h = size + 14.;
    p.spawn((
        Node {
            border: UiRect::all(Val::Px((2. * k).max(1.))),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(cx - w * 0.5, cy - h * 0.5, w, h, ox, oy, k)
        },
        BackgroundColor(bg),
        BorderColor(Color::srgba(1., 1., 1., 0.96)),
        BorderRadius::all(Val::Px(h * 0.5 * k)),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(text),
            TextFont {
                font: art.font.clone(),
                font_size: (size * k).max(7.),
                ..default()
            },
            TextColor(Color::WHITE),
        ));
    });
}

pub(super) fn bnb_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let k = (width / SCENE_W).min(height / SCENE_H);
    let ox = (width - SCENE_W * k) * 0.5;
    let oy = (height - SCENE_H * k) * 0.5;
    let g = &s.bnb;

    let bg = match g.screen {
        BnbScreen::Lobby => Color::srgb_u8(122, 206, 255),
        BnbScreen::Playing => match g.theme {
            BnbTheme::Village => Color::srgb_u8(94, 188, 108),
            BnbTheme::Pirate => Color::srgb_u8(34, 168, 224),
            BnbTheme::Ice => Color::srgb_u8(116, 206, 248),
            BnbTheme::Candy => Color::srgb_u8(255, 182, 212),
        },
    };

    commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.),
                top: Val::Px(0.),
                width: Val::Px(width),
                height: Val::Px(height),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(bg),
        ))
        .with_children(|root| match g.screen {
            BnbScreen::Lobby => build_lobby(root, g, art, ox, oy, k),
            BnbScreen::Playing => build_arena(root, g, art, ox, oy, k),
        });
}

fn build_lobby(
    root: &mut ChildSpawnerCommands,
    g: &BnbGame,
    art: &Art,
    ox: f32,
    oy: f32,
    k: f32,
) {
    // Soft bright sunny gradient bands + floating bubble rings
    glass_box(
        root, 0., 0., SCENE_W, 380., ox, oy, k,
        Color::srgb_u8(88, 188, 255), Color::NONE, 0., 0.,
    );
    glass_box(
        root, 0., 360., SCENE_W, 360., ox, oy, k,
        Color::srgb_u8(222, 242, 232), Color::NONE, 0., 0.,
    );
    for &(bx, by, br) in &[(72., 210., 40.), (1456., 156., 48.), (1380., 626., 36.), (180., 630., 44.)] {
        glass_box(
            root, bx - br, by - br, br * 2., br * 2., ox, oy, k,
            Color::srgba(1., 1., 1., 0.28), Color::srgba(1., 1., 1., 0.72), br, 2.,
        );
    }

    // Top Bar
    glass_btn(
        root, art, 26., 20., 54., 54., ox, oy, k,
        Color::srgba(1., 1., 1., 0.90), Color::WHITE, 27., 2.,
        "←", 24., Color::srgb_u8(36, 56, 86), Action::Library,
    );
    glass_box(
        root, 96., 20., 308., 54., ox, oy, k,
        Color::srgb_u8(42, 154, 252), Color::srgb_u8(222, 246, 255), 27., 2.,
    );
    root.spawn((
        area(116., 28., 38., 38., ox, oy, k),
        ImageNode::new(art.bnb.bomb_icon.clone()),
    ));
    txt_at(root, art, "泡泡爆破王 · 泡泡堂", 156., 20., 238., 54., ox, oy, k, 21., Color::WHITE);

    let mut mx = 602.;
    for mode in [BnbPlayMode::Campaign, BnbPlayMode::FreeForAll, BnbPlayMode::Team2v2] {
        let active = g.mode == mode;
        glass_btn(
            root, art, mx, 22., 128., 50., ox, oy, k,
            if active { Color::srgb_u8(255, 152, 42) } else { Color::srgba(1., 1., 1., 0.88) },
            Color::srgb_u8(255, 244, 204), 25., 2.,
            mode.label(), 18.,
            if active { Color::WHITE } else { Color::srgb_u8(42, 72, 114) },
            Action::Bnb(BnbAction::SelectMode(mode)),
        );
        mx += 140.;
    }

    glass_box(
        root, 1338., 22., 204., 50., ox, oy, k,
        Color::srgba(1., 1., 1., 0.90), Color::WHITE, 25., 2.,
    );
    txt_at(
        root, art, format!("★ 已通关 {}/12", g.cleared_levels),
        1346., 22., 188., 50., ox, oy, k, 17., Color::srgb_u8(44, 68, 108),
    );

    // Character selection row
    txt_at(root, art, "选择经典角色", 64., 94., 180., 36., ox, oy, k, 22., Color::srgb_u8(24, 56, 108));
    let mut cx = 64.;
    for ch in BnbChar::PLAYABLE {
        let active = g.selected_char == ch;
        let fill = if active { Color::srgb_u8(238, 249, 255) } else { Color::srgba(1., 1., 1., 0.92) };
        let border = if active { Color::srgb_u8(42, 156, 252) } else { Color::WHITE };
        root.spawn((
            Button,
            Action::Bnb(BnbAction::SelectChar(ch)),
            Node {
                border: UiRect::all(Val::Px(((if active { 5. } else { 2. }) * k).max(1.))),
                ..area(cx, 148., 336., 256., ox, oy, k)
            },
            BackgroundColor(fill),
            BorderColor(border),
            BorderRadius::all(Val::Px(28. * k)),
        ))
        .with_children(|card| {
            card.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(18. * k),
                    top: Val::Px(22. * k),
                    width: Val::Px(140. * k),
                    height: Val::Px(206. * k),
                    ..default()
                },
                ImageNode::new(char_handle(&art.bnb, ch)),
            ));
            card.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(168. * k),
                    top: Val::Px(32. * k),
                    width: Val::Px(144. * k),
                    height: Val::Px(40. * k),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .with_children(|t| {
                t.spawn((
                    Text::new(ch.name()),
                    TextFont { font: art.font.clone(), font_size: 27. * k, ..default() },
                    TextColor(Color::srgb_u8(32, 54, 88)),
                ));
            });
            card.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(166. * k),
                    top: Val::Px(78. * k),
                    width: Val::Px(148. * k),
                    height: Val::Px(30. * k),
                    border: UiRect::all(Val::Px((1.5 * k).max(1.))),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(255, 238, 202)),
                BorderColor(Color::srgb_u8(246, 196, 98)),
                BorderRadius::all(Val::Px(15. * k)),
            ))
            .with_children(|t| {
                t.spawn((
                    Text::new(ch.tag()),
                    TextFont { font: art.font.clone(), font_size: 13.5 * k, ..default() },
                    TextColor(Color::srgb_u8(162, 92, 18)),
                ));
            });

            let (b_st, p_st, s_st) = ch.stats();
            for (si, (sname, sval, scol)) in [
                ("水泡", b_st, Color::srgb_u8(56, 168, 252)),
                ("威力", p_st, Color::srgb_u8(255, 118, 86)),
                ("速度", s_st, Color::srgb_u8(52, 204, 128)),
            ]
            .into_iter()
            .enumerate()
            {
                let sy = 128. + si as f32 * 34.;
                card.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(166. * k),
                        top: Val::Px((sy - 4.) * k),
                        width: Val::Px(44. * k),
                        height: Val::Px(22. * k),
                        ..default()
                    },
                    Text::new(sname),
                    TextFont { font: art.font.clone(), font_size: 14. * k, ..default() },
                    TextColor(Color::srgb_u8(72, 92, 118)),
                ));
                card.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(214. * k),
                        top: Val::Px(sy * k),
                        width: Val::Px(98. * k),
                        height: Val::Px(15. * k),
                        ..default()
                    },
                    BackgroundColor(Color::srgb_u8(224, 234, 246)),
                    BorderRadius::all(Val::Px(7.5 * k)),
                ));
                card.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(214. * k),
                        top: Val::Px(sy * k),
                        width: Val::Px((98. * sval as f32 / 5.) * k),
                        height: Val::Px(15. * k),
                        ..default()
                    },
                    BackgroundColor(scol),
                    BorderRadius::all(Val::Px(7.5 * k)),
                ));
            }
        });
        if active {
            tag_pill(root, art, "已出战", cx + 276., 152., ox, oy, k, Color::srgb_u8(42, 156, 252), 14.);
        }
        cx += 368.;
    }

    // Theme Map selection row
    txt_at(root, art, "选择经典主题地图", 64., 420., 220., 36., ox, oy, k, 22., Color::srgb_u8(24, 56, 108));
    let mut tx = 64.;
    for theme in BnbTheme::ALL {
        let active = g.theme == theme;
        let bgc = match theme {
            BnbTheme::Village => Color::srgb_u8(134, 214, 124),
            BnbTheme::Pirate => Color::srgb_u8(64, 184, 224),
            BnbTheme::Ice => Color::srgb_u8(152, 222, 255),
            BnbTheme::Candy => Color::srgb_u8(255, 186, 214),
        };
        root.spawn((
            Button,
            Action::Bnb(BnbAction::SelectTheme(theme)),
            Node {
                border: UiRect::all(Val::Px(((if active { 5. } else { 2. }) * k).max(1.))),
                ..area(tx, 466., 286., 154., ox, oy, k)
            },
            BackgroundColor(bgc),
            BorderColor(if active { Color::srgb_u8(255, 198, 48) } else { Color::WHITE }),
            BorderRadius::all(Val::Px(24. * k)),
        ))
        .with_children(|card| {
            match theme {
                BnbTheme::Village => {
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(18. * k), top: Val::Px(24. * k), width: Val::Px(64. * k), height: Val::Px(64. * k), ..default() }, ImageNode::new(art.bnb.house_red.clone())));
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(88. * k), top: Val::Px(36. * k), width: Val::Px(50. * k), height: Val::Px(50. * k), ..default() }, ImageNode::new(art.bnb.crate_orange.clone())));
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(144. * k), top: Val::Px(34. * k), width: Val::Px(52. * k), height: Val::Px(52. * k), ..default() }, ImageNode::new(art.bnb.bush.clone())));
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(206. * k), top: Val::Px(10. * k), width: Val::Px(58. * k), height: Val::Px(84. * k), ..default() }, ImageNode::new(art.bnb.bazzi.clone())));
                }
                BnbTheme::Pirate => {
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(22. * k), top: Val::Px(32. * k), width: Val::Px(52. * k), height: Val::Px(58. * k), ..default() }, ImageNode::new(art.bnb.barrel.clone())));
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(82. * k), top: Val::Px(36. * k), width: Val::Px(52. * k), height: Val::Px(52. * k), ..default() }, ImageNode::new(art.bnb.crate_orange.clone())));
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(156. * k), top: Val::Px(4. * k), width: Val::Px(96. * k), height: Val::Px(94. * k), ..default() }, ImageNode::new(art.bnb.pirate.clone())));
                }
                BnbTheme::Ice => {
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(24. * k), top: Val::Px(28. * k), width: Val::Px(62. * k), height: Val::Px(62. * k), ..default() }, ImageNode::new(art.bnb.ice_block.clone())));
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(106. * k), top: Val::Px(26. * k), width: Val::Px(64. * k), height: Val::Px(64. * k), ..default() }, ImageNode::new(art.bnb.bomb_icon.clone())));
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(190. * k), top: Val::Px(32. * k), width: Val::Px(56. * k), height: Val::Px(56. * k), ..default() }, ImageNode::new(art.bnb.item_skate.clone())));
                }
                BnbTheme::Candy => {
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(20. * k), top: Val::Px(26. * k), width: Val::Px(64. * k), height: Val::Px(64. * k), ..default() }, ImageNode::new(art.bnb.candy_house.clone())));
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(102. * k), top: Val::Px(30. * k), width: Val::Px(58. * k), height: Val::Px(58. * k), ..default() }, ImageNode::new(art.bnb.candy_box.clone())));
                    card.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(188. * k), top: Val::Px(30. * k), width: Val::Px(58. * k), height: Val::Px(58. * k), ..default() }, ImageNode::new(art.bnb.item_ufo.clone())));
                }
            }
            card.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(10. * k),
                    top: Val::Px(96. * k),
                    width: Val::Px(258. * k),
                    height: Val::Px(44. * k),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceAround,
                    ..default()
                },
                BackgroundColor(Color::srgba(1., 1., 1., 0.90)),
                BorderRadius::all(Val::Px(15. * k)),
            ))
            .with_children(|bar| {
                bar.spawn((
                    Text::new(theme.name()),
                    TextFont { font: art.font.clone(), font_size: 17.5 * k, ..default() },
                    TextColor(Color::srgb_u8(30, 54, 88)),
                ));
                bar.spawn((
                    Text::new(theme.subtitle()),
                    TextFont { font: art.font.clone(), font_size: 13.5 * k, ..default() },
                    TextColor(Color::srgb_u8(82, 104, 132)),
                ));
            });
        });
        tx += 304.;
    }

    // Start CTA button
    root.spawn((
        Button,
        Action::Bnb(BnbAction::StartMatch),
        Node {
            border: UiRect::all(Val::Px((4. * k).max(1.))),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(1288., 490., 222., 108., ox, oy, k)
        },
        BackgroundColor(Color::srgb_u8(36, 206, 114)),
        BorderColor(Color::srgb_u8(216, 255, 232)),
        BorderRadius::all(Val::Px(34. * k)),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new("开始对战"),
            TextFont { font: art.font.clone(), font_size: 29. * k, ..default() },
            TextColor(Color::WHITE),
        ));
        b.spawn((
            Text::new(format!("{} · {}", g.selected_char.name(), g.theme.name())),
            TextFont { font: art.font.clone(), font_size: 15. * k, ..default() },
            TextColor(Color::srgb_u8(226, 255, 238)),
        ));
    });
}

fn build_arena(
    root: &mut ChildSpawnerCommands,
    g: &BnbGame,
    art: &Art,
    ox: f32,
    oy: f32,
    k: f32,
) {
    // 1. Subtle decorative backdrop accents
    match g.theme {
        BnbTheme::Village => {
            for &(gx, gy) in &[(72., 150.), (140., 290.), (1430., 180.), (1480., 340.), (210., 660.), (1340., 665.)] {
                glass_box(root, gx, gy, 14., 9., ox, oy, k, Color::srgb_u8(134, 222, 124), Color::NONE, 5., 0.);
            }
        }
        BnbTheme::Pirate => {
            for wy in [140., 240., 360., 480., 600.] {
                for wx in [48., 170., 1360., 1460.] {
                    glass_box(root, wx, wy, 68., 7., ox, oy, k, Color::srgba(0.88, 0.98, 1., 0.36), Color::NONE, 4., 0.);
                }
            }
        }
        _ => {}
    }

    // 2. Arena geometry (matches approved v4 mockups 1:1!)
    let (tw, th, ay, frame_fill, frame_border) = match g.theme {
        BnbTheme::Pirate => (
            84.,
            62.,
            112.,
            Color::srgb_u8(116, 68, 32),
            Color::srgb_u8(224, 166, 94),
        ),
        BnbTheme::Ice => (
            74.,
            58.,
            104.,
            Color::srgb_u8(94, 174, 228),
            Color::srgb_u8(236, 250, 255),
        ),
        BnbTheme::Candy => (
            74.,
            58.,
            104.,
            Color::srgb_u8(234, 118, 168),
            Color::srgb_u8(255, 240, 248),
        ),
        BnbTheme::Village => (
            74.,
            58.,
            104.,
            Color::srgb_u8(116, 186, 94),
            Color::srgb_u8(255, 248, 222),
        ),
    };
    let board_w = g.cols as f32 * tw;
    let board_h = g.rows as f32 * th;
    let ax = (SCENE_W - board_w) * 0.5;
    let pad = if g.theme == BnbTheme::Pirate { 20. } else { 14. };
    glass_box(
        root, ax - pad, ay - pad, board_w + pad * 2., board_h + pad * 2.,
        ox, oy, k, frame_fill, frame_border, 26., 5.,
    );

    // 3. Checkerboard tiles
    let (t1, t2) = match g.theme {
        BnbTheme::Village => (Color::srgb_u8(248, 244, 228), Color::srgb_u8(234, 238, 218)),
        BnbTheme::Pirate => (Color::srgb_u8(232, 186, 122), Color::srgb_u8(218, 170, 108)),
        BnbTheme::Ice => (Color::srgb_u8(238, 249, 255), Color::srgb_u8(216, 240, 255)),
        BnbTheme::Candy => (Color::srgb_u8(255, 242, 248), Color::srgb_u8(255, 224, 238)),
    };
    for r in 0..g.rows {
        for c in 0..g.cols {
            glass_box(
                root,
                ax + c as f32 * tw,
                ay + r as f32 * th,
                tw + 0.5,
                th + 0.5,
                ox, oy, k,
                if (r + c) % 2 == 0 { t1 } else { t2 },
                Color::srgba(0., 0., 0., 0.06),
                0., 1.,
            );
        }
    }

    // 4. Modular v3 billowing water explosions (drawn cleanly under props/characters!)
    for bl in &g.blasts {
        let bx = ax + bl.c as f32 * tw;
        let by = ay + bl.r as f32 * th;
        let alpha = (bl.life / 0.18).clamp(0.0, 1.0);
        let (img, rx, ry, rw, rh) = match bl.piece {
            BnbBlastPiece::Center => (art.bnb.blast_center.clone(), bx - tw * 0.42, by - th * 0.56, tw * 1.84, th * 2.12),
            BnbBlastPiece::MidH => (art.bnb.blast_mid_h.clone(), bx - 2., by - th * 0.16, tw + 4., th * 1.32),
            BnbBlastPiece::MidV => (art.bnb.blast_mid_v.clone(), bx - tw * 0.16, by - 2., tw * 1.32, th + 4.),
            BnbBlastPiece::TipR => (art.bnb.blast_tip_r.clone(), bx - 2., by - th * 0.16, tw * 1.34, th * 1.32),
            BnbBlastPiece::TipL => (art.bnb.blast_tip_l.clone(), bx - tw * 0.34, by - th * 0.16, tw * 1.34, th * 1.32),
            BnbBlastPiece::TipU => (art.bnb.blast_tip_u.clone(), bx - tw * 0.16, by - th * 0.34, tw * 1.32, th * 1.34),
            BnbBlastPiece::TipD => (art.bnb.blast_tip_d.clone(), bx - tw * 0.16, by - 2., tw * 1.32, th * 1.34),
        };
        root.spawn((
            area(rx, ry, rw, rh, ox, oy, k),
            ImageNode::new(img).with_color(Color::srgba(1., 1., 1., alpha)),
        ));
    }

    // 5. Solid walls & breakable crates
    for r in 0..g.rows {
        for c in 0..g.cols {
            let x = ax + c as f32 * tw;
            let y = ay + r as f32 * th;
            match g.grid[r][c] {
                BnbTile::Solid(v) => {
                    let img = match g.theme {
                        BnbTheme::Village => match v % 3 {
                            0 => art.bnb.house_red.clone(),
                            1 => art.bnb.house_yellow.clone(),
                            _ => art.bnb.house_blue.clone(),
                        },
                        BnbTheme::Pirate => art.bnb.barrel.clone(),
                        BnbTheme::Ice => art.bnb.ice_block.clone(),
                        BnbTheme::Candy => art.bnb.candy_house.clone(),
                    };
                    root.spawn((
                        area(x - 2., y - th * 0.22, tw + 4., th * 1.24, ox, oy, k),
                        ImageNode::new(img),
                    ));
                }
                BnbTile::Crate(v) => {
                    let img = match g.theme {
                        BnbTheme::Village => {
                            if v % 2 == 0 { art.bnb.crate_orange.clone() } else { art.bnb.crate_red.clone() }
                        }
                        BnbTheme::Pirate => art.bnb.crate_orange.clone(),
                        BnbTheme::Ice => art.bnb.ice_cube.clone(),
                        BnbTheme::Candy => art.bnb.candy_box.clone(),
                    };
                    root.spawn((
                        area(x + 1., y - th * 0.08, tw - 2., th * 1.08, ox, oy, k),
                        ImageNode::new(img),
                    ));
                }
                _ => {}
            }
        }
    }

    // 6. Pickups
    for it in &g.items {
        let cx = ax + (it.c as f32 + 0.5) * tw;
        let cy = ay + (it.r as f32 + 0.5) * th;
        glass_box(
            root, cx - 22., cy - 22., 44., 44., ox, oy, k,
            Color::srgba(1., 1., 1., 0.92), Color::srgb_u8(255, 202, 58), 22., 2.5,
        );
        root.spawn((
            area(cx - 17., cy - 17., 34., 34., ox, oy, k),
            ImageNode::new(item_handle(&art.bnb, it.kind)),
        ));
        if let Some(lbl) = it.label {
            tag_pill(root, art, lbl, cx, cy + 32., ox, oy, k, Color::srgb_u8(238, 154, 34), 12.5);
        }
    }

    // 7. Placed Q-elastic water bombs (approved v4 3-stage visuals!)
    for b in &g.bombs {
        let urgency = (1.0 - b.fuse / b.max_fuse).clamp(0.0, 1.0);
        let wobble = 1.0 + (g.clock * (8. + urgency * 16.)).sin() * (0.04 + urgency * 0.06);
        let shudder = if b.fuse < 0.75 { (g.clock * 46.).sin() * 2.2 } else { 0.0 };
        let sprite = if b.fuse < 0.75 {
            art.bnb.bomb_urgent.clone()
        } else if b.drop_age < 0.35 {
            art.bnb.bomb_fresh.clone()
        } else {
            art.bnb.bomb_pulse.clone()
        };
        let sz = if b.fuse < 0.75 { 88. } else { 80. };
        let bw = sz * wobble;
        let bh = sz / wobble;
        let cx = ax + b.pos.x * tw + shudder;
        let cy = ay + b.pos.y * th;
        root.spawn((
            area(cx - bw * 0.5, cy - bh * 0.56, bw, bh, ox, oy, k),
            ImageNode::new(sprite),
        ));
    }

    // 8. Flying Darts
    for d in &g.darts {
        let cx = ax + d.pos.x * tw;
        let cy = ay + d.pos.y * th;
        root.spawn((
            area(cx - 16., cy - 16., 32., 32., ox, oy, k),
            ImageNode::new(art.bnb.item_dart.clone()),
        ));
    }

    // 9. Characters sorted back-to-front by Y
    let mut order: Vec<&BnbActor> = g.actors.iter().filter(|a| a.alive).collect();
    order.sort_by(|a, b| a.pos.y.total_cmp(&b.pos.y));
    for a in order {
        let cx = ax + a.pos.x * tw;
        let cy = ay + a.pos.y * th - 12.;
        let (sw, sh) = if a.is_boss { (126., 144.) } else { (66., 84.) };
        // Soft ground shadow
        glass_box(
            root, cx - sw * 0.30, cy + sh * 0.36, sw * 0.60, 14., ox, oy, k,
            Color::srgba(0.08, 0.16, 0.28, 0.30), Color::NONE, 7., 0.,
        );
        let tint = if a.hurt_flash > 0.0 && (a.hurt_flash * 16.).sin() > 0. {
            Color::srgb(1.0, 0.65, 0.65)
        } else if a.shield_timer > 0.0 {
            Color::srgba(0.86, 1.0, 1.0, 0.94)
        } else {
            Color::WHITE
        };
        root.spawn((
            area(cx - sw * 0.5, cy - sh * 0.5, sw, sh, ox, oy, k),
            ImageNode::new(char_handle(&art.bnb, a.character)).with_color(tint),
        ));
        if a.shield_timer > 0.0 {
            glass_box(
                root, cx - sw * 0.58, cy - sh * 0.52, sw * 1.16, sh * 1.04, ox, oy, k,
                Color::srgba(0.32, 0.92, 0.78, 0.16), Color::srgba(0.34, 0.95, 0.80, 0.90),
                sw * 0.58, 3.,
            );
        }
        if a.trapped_timer > 0.0 {
            let bsz = sw.max(sh) * 1.24;
            root.spawn((
                area(cx - bsz * 0.5, cy - bsz * 0.5, bsz, bsz, ox, oy, k),
                ImageNode::new(art.bnb.trap_bubble.clone()),
            ));
        }
        if let Some((tag_txt, ckind)) = a.status_tag {
            let bgc = match ckind {
                1 => Color::srgb_u8(255, 84, 70),
                2 => Color::srgb_u8(48, 198, 118),
                _ => Color::srgb_u8(42, 154, 252),
            };
            let ty = if a.trapped_timer > 0.0 { cy - 64. } else { cy - 52. };
            tag_pill(root, art, tag_txt, cx, ty, ox, oy, k, bgc, 13.5);
        }
    }

    // 10. Bushes drawn on top (authentic hiding spots!)
    for r in 0..g.rows {
        for c in 0..g.cols {
            if matches!(g.grid[r][c], BnbTile::Bush) {
                root.spawn((
                    area(ax + c as f32 * tw - 2., ay + r as f32 * th - th * 0.12, tw + 4., th * 1.12, ox, oy, k),
                    ImageNode::new(art.bnb.bush.clone()),
                ));
            }
        }
    }
    if g.show_bush_hint {
        tag_pill(root, art, "草丛可藏身", ax + 1.0 * tw + 20., ay + 4.0 * th - 14., ox, oy, k, Color::srgb_u8(46, 158, 72), 12.5);
    }

    // 11. Floating popups
    for q in &g.popups {
        let col = match q.color_kind {
            1 => Color::srgb_u8(255, 76, 68),
            2 => Color::srgb_u8(42, 186, 108),
            _ => Color::srgb_u8(36, 142, 248),
        };
        tag_pill(root, art, &q.text, ax + q.pos.x * tw, ay + q.pos.y * th - 30., ox, oy, k, col, 13.5);
    }

    // 12. Top glass HUD bar
    glass_btn(
        root, art, 24., 16., 54., 54., ox, oy, k,
        Color::srgba(1., 1., 1., 0.90), Color::WHITE, 27., 2.,
        "←", 24., Color::srgb_u8(36, 56, 86), Action::Bnb(BnbAction::BackLobby),
    );
    let title = if g.is_boss_stage() { "海盗船 Boss" } else { "泡泡爆破王" };
    glass_box(root, 94., 16., 220., 54., ox, oy, k, Color::srgb_u8(42, 156, 252), Color::srgb_u8(222, 246, 255), 27., 2.);
    txt_at(root, art, title, 94., 16., 220., 54., ox, oy, k, 21., Color::WHITE);

    let sub = if g.is_boss_stage() {
        format!("第 {} 关 · 船长对决", g.level)
    } else {
        format!("{} · 第 {} 关", g.theme.name(), g.level)
    };
    glass_box(root, 330., 16., 196., 54., ox, oy, k, Color::srgba(1., 1., 1., 0.90), Color::WHITE, 27., 2.);
    txt_at(root, art, sub, 330., 16., 196., 54., ox, oy, k, 16.5, Color::srgb_u8(34, 62, 102));

    if let Some(hp) = g.boss_hp_frac() {
        glass_box(root, 566., 16., 470., 54., ox, oy, k, Color::srgba(1., 0.95, 0.95, 0.95), Color::srgb_u8(255, 118, 118), 27., 2.);
        txt_at(root, art, "海盗船长", 582., 16., 112., 54., ox, oy, k, 16.5, Color::srgb_u8(182, 38, 42));
        glass_box(root, 704., 31., 302., 24., ox, oy, k, Color::srgb_u8(228, 204, 204), Color::NONE, 12., 0.);
        glass_box(root, 704., 31., (302. * hp).max(16.), 24., ox, oy, k, Color::srgb_u8(242, 68, 72), Color::NONE, 12., 0.);
        txt_at(root, art, format!("{}%", (hp * 100.).round() as i32), 704., 31., 302., 24., ox, oy, k, 13.5, Color::WHITE);
    } else {
        glass_box(root, 640., 16., 286., 54., ox, oy, k, Color::srgba(1., 1., 1., 0.90), Color::WHITE, 27., 2.);
        let secs = g.time_left.ceil() as i32;
        txt_at(root, art, format!("{:02}:{:02}", secs / 60, secs % 60), 656., 16., 96., 54., ox, oy, k, 19., Color::srgb_u8(32, 64, 112));
        txt_at(root, art, format!("积分 {:04}", g.score), 758., 16., 154., 54., ox, oy, k, 17., Color::srgb_u8(218, 106, 22));
    }

    glass_box(root, 1278., 16., 168., 54., ox, oy, k, Color::srgba(1., 1., 1., 0.90), Color::WHITE, 27., 2.);
    for i in 0..3u8 {
        txt_at(
            root, art, "♥", 1304. + i as f32 * 38., 16., 38., 54., ox, oy, k, 24.,
            if i < g.lives { Color::srgb_u8(255, 76, 98) } else { Color::srgb_u8(206, 214, 224) },
        );
    }
    glass_btn(
        root, art, 1462., 16., 82., 54., ox, oy, k,
        Color::srgba(1., 1., 1., 0.90), Color::WHITE, 27., 2.,
        "暂停", 17., Color::srgb_u8(34, 62, 102), Action::Bnb(BnbAction::TogglePause),
    );

    // 13. Bottom-center stat strip
    if let Some(p) = g.player() {
        glass_box(root, 526., 652., 516., 52., ox, oy, k, Color::srgba(1., 1., 1., 0.90), Color::WHITE, 26., 2.);
        let mut sx = 574.;
        for (icon, val) in [
            (art.bnb.bomb_icon.clone(), format!("×{}", p.max_bombs)),
            (art.bnb.item_potion.clone(), format!("×{}", p.range)),
            (art.bnb.item_skate.clone(), format!("×{}", p.speed.round() as i32)),
        ] {
            root.spawn((area(sx, 662., 32., 32., ox, oy, k), ImageNode::new(icon)));
            txt_at(root, art, val, sx + 32., 652., 52., 52., ox, oy, k, 16.5, Color::srgb_u8(30, 58, 98));
            sx += 108.;
        }
        glass_box(
            root, 908., 662., 114., 32., ox, oy, k,
            if p.kick { Color::srgb_u8(255, 232, 178) } else { Color::srgb_u8(232, 238, 246) },
            if p.kick { Color::srgb_u8(246, 174, 52) } else { Color::srgb_u8(204, 214, 224) },
            16., 1.5,
        );
        txt_at(
            root, art, if p.kick { "踢泡 已解锁" } else { "踢泡 未解锁" },
            908., 662., 114., 32., ox, oy, k, 13.5,
            if p.kick { Color::srgb_u8(164, 88, 12) } else { Color::srgb_u8(102, 118, 138) },
        );
    }

    // 14. Left soft translucent multi-touch joystick
    let jx = 108.;
    let jy = 584.;
    let jr = 68.;
    root.spawn((
        BomberJoystick,
        Node {
            border: UiRect::all(Val::Px((3. * k).max(1.))),
            ..area(jx - jr, jy - jr, jr * 2., jr * 2., ox, oy, k)
        },
        BackgroundColor(Color::srgba(1., 1., 1., 0.42)),
        BorderColor(Color::srgba(1., 1., 1., 0.92)),
        BorderRadius::all(Val::Px(jr * k)),
    ))
    .with_children(|pad| {
        for (dx, dy) in [(0., -44.), (0., 44.), (-44., 0.), (44., 0.)] {
            pad.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px((jr + dx - 5.) * k),
                    top: Val::Px((jr + dy - 5.) * k),
                    width: Val::Px(10. * k),
                    height: Val::Px(10. * k),
                    ..default()
                },
                BackgroundColor(Color::srgba(1., 1., 1., 0.85)),
                BorderRadius::all(Val::Px(5. * k)),
            ));
        }
        pad.spawn((
            BomberJoystickKnob,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(27.),
                top: Val::Percent(27.),
                width: Val::Percent(46.),
                height: Val::Percent(46.),
                border: UiRect::all(Val::Px((3. * k).max(1.))),
                ..default()
            },
            BackgroundColor(Color::srgba(1., 1., 1., 0.92)),
            BorderColor(Color::srgb_u8(72, 158, 248)),
            BorderRadius::all(Val::Px(32. * k)),
        ));
    });

    // 15. Right large Place Bomb button + arc quick-item buttons
    let (needle_cnt, dart_cnt, shield_cnt, trapped) = g
        .player()
        .map(|p| (p.needles, p.darts, p.shields, p.trapped_timer > 0.0))
        .unwrap_or((0, 0, 0, false));
    let bx = 1456.;
    let by = 594.;
    let br = 62.;
    root.spawn((
        BomberTouchPlace,
        Node {
            border: UiRect::all(Val::Px((4. * k).max(1.))),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(bx - br, by - br, br * 2., br * 2., ox, oy, k)
        },
        BackgroundColor(Color::srgb_u8(36, 160, 252)),
        BorderColor(Color::WHITE),
        BorderRadius::all(Val::Px(br * k)),
    ))
    .with_children(|b| {
        b.spawn((
            Node { width: Val::Px(64. * k), height: Val::Px(64. * k), ..default() },
            ImageNode::new(art.bnb.bomb_icon.clone()),
        ));
        b.spawn((
            Text::new("放泡"),
            TextFont { font: art.font.clone(), font_size: 18. * k, ..default() },
            TextColor(Color::WHITE),
        ));
    });

    let items_arc = [
        (art.bnb.item_needle.clone(), 1344., 616., needle_cnt, Color::srgb_u8(255, 86, 94), trapped && needle_cnt > 0, "针", BnbAction::UseNeedle),
        (art.bnb.item_dart.clone(), 1374., 514., dart_cnt, Color::srgb_u8(56, 196, 242), false, "飞镖", BnbAction::UseDart),
        (art.bnb.item_shield.clone(), 1472., 474., shield_cnt, Color::srgb_u8(68, 210, 142), false, "护盾", BnbAction::UseShield),
    ];
    for (icon, ix, iy, cnt, col, urgent, lbl, act) in items_arc {
        let ir = if urgent { 34. } else { 28. };
        if urgent {
            glass_box(
                root, ix - ir - 12., iy - ir - 12., (ir + 12.) * 2., (ir + 12.) * 2.,
                ox, oy, k, Color::srgba(1., 0.84, 0.19, 0.56), Color::NONE, ir + 12., 0.,
            );
            tag_pill(root, art, "快扎破自救!", ix - 102., iy + 2., ox, oy, k, Color::srgb_u8(255, 148, 28), 14.);
        }
        let btn_bg = match act {
            BnbAction::UseNeedle => if urgent { Color::srgb_u8(255, 246, 206) } else { Color::srgb_u8(255, 240, 242) },
            BnbAction::UseDart => Color::srgb_u8(232, 246, 255),
            _ => Color::srgb_u8(232, 252, 242),
        };
        root.spawn((
            Button,
            Action::Bnb(act),
            Node {
                border: UiRect::all(Val::Px(((if urgent { 4. } else { 3. }) * k).max(1.))),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..area(ix - ir, iy - ir, ir * 2., ir * 2., ox, oy, k)
            },
            BackgroundColor(btn_bg),
            BorderColor(if urgent { Color::srgb_u8(255, 192, 36) } else { col }),
            BorderRadius::all(Val::Px(ir * k)),
        ))
        .with_children(|b| {
            b.spawn((
                Node { width: Val::Px((ir * 1.18) * k), height: Val::Px((ir * 1.18) * k), ..default() },
                ImageNode::new(icon),
            ));
            b.spawn((
                Text::new(lbl),
                TextFont { font: art.font.clone(), font_size: 11.5 * k, ..default() },
                TextColor(Color::srgb_u8(36, 56, 86)),
            ));
        });
        // Count badge
        glass_box(root, ix + ir - 14., iy - ir - 4., 22., 22., ox, oy, k, col, Color::WHITE, 11., 2.);
        txt_at(root, art, cnt.to_string(), ix + ir - 14., iy - ir - 4., 22., 22., ox, oy, k, 12.5, Color::WHITE);
    }

    // 16. Pause / Victory / Defeat modal
    if g.paused || g.won || g.failed {
        glass_box(
            root, 0., 0., SCENE_W, SCENE_H, ox, oy, k,
            Color::srgba(0.06, 0.14, 0.24, 0.56), Color::NONE, 0., 0.,
        );
        glass_box(
            root, 504., 184., 560., 340., ox, oy, k,
            Color::srgba(1., 1., 1., 0.96), Color::srgb_u8(62, 168, 252), 34., 4.,
        );
        let (heading, sub_txt) = if g.won {
            ("恭喜获胜！", format!("积分 {:04} · 全灭对手通关！", g.score))
        } else if g.failed {
            ("挑战结束", g.feedback.clone())
        } else {
            ("已暂停", format!("第 {} 关 · {}", g.level, g.theme.name()))
        };
        txt_at(root, art, heading, 504., 224., 560., 56., ox, oy, k, 32., Color::srgb_u8(28, 56, 98));
        txt_at(root, art, sub_txt, 544., 290., 480., 48., ox, oy, k, 18., Color::srgb_u8(78, 102, 134));
        if g.won {
            glass_btn(
                root, art, 574., 386., 186., 64., ox, oy, k,
                Color::srgb_u8(36, 206, 114), Color::WHITE, 26., 2.,
                "下一关", 22., Color::WHITE, Action::Bnb(BnbAction::NextLevel),
            );
        } else if g.paused {
            glass_btn(
                root, art, 574., 386., 186., 64., ox, oy, k,
                Color::srgb_u8(42, 156, 252), Color::WHITE, 26., 2.,
                "继续游戏", 22., Color::WHITE, Action::Bnb(BnbAction::TogglePause),
            );
        } else {
            glass_btn(
                root, art, 574., 386., 186., 64., ox, oy, k,
                Color::srgb_u8(255, 148, 42), Color::WHITE, 26., 2.,
                "再战一局", 22., Color::WHITE, Action::Bnb(BnbAction::Restart),
            );
        }
        glass_btn(
            root, art, 808., 386., 186., 64., ox, oy, k,
            Color::srgb_u8(232, 240, 248), Color::srgb_u8(168, 188, 212), 26., 2.,
            "返回选角", 21., Color::srgb_u8(38, 62, 98), Action::Bnb(BnbAction::BackLobby),
        );
    }
}

pub(super) fn bnb_key_input(keys: Res<ButtonInput<KeyCode>>, mut s: ResMut<Session>) {
    if s.mode != GameMode::BubbleBomber || s.library_open || s.help_open {
        return;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        s.bnb.toggle_pause();
        s.ui_dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyR) && s.bnb.screen == BnbScreen::Playing {
        s.bnb.restart();
        s.ui_dirty = true;
    }
    if s.bnb.screen != BnbScreen::Playing || s.bnb.paused || s.bnb.won || s.bnb.failed {
        return;
    }
    if keys.just_pressed(KeyCode::Space) {
        s.bnb.place_bomb();
        s.ui_dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyE) || keys.just_pressed(KeyCode::KeyJ) {
        s.bnb.use_needle();
        s.ui_dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyF) || keys.just_pressed(KeyCode::KeyK) {
        s.bnb.use_dart();
        s.ui_dirty = true;
    }
    if keys.just_pressed(KeyCode::KeyQ) {
        s.bnb.use_shield();
        s.ui_dirty = true;
    }
}

pub(super) fn bnb_joystick_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    pads: Query<(&ComputedNode, &GlobalTransform), With<BomberJoystick>>,
    actions: Query<(&ComputedNode, &GlobalTransform), With<BomberTouchPlace>>,
    mut knobs: Query<&mut Node, With<BomberJoystickKnob>>,
    mut hold: ResMut<BomberHold>,
    mut s: ResMut<Session>,
) {
    if s.mode != GameMode::BubbleBomber
        || s.library_open
        || s.help_open
        || s.bnb.screen != BnbScreen::Playing
        || s.bnb.paused
        || s.bnb.won
        || s.bnb.failed
    {
        *hold = BomberHold::default();
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let factor = window.scale_factor();
    let mut jvec = Vec2::ZERO;

    if let Ok((node, transform)) = pads.single() {
        let center = transform.translation().truncate();
        let radius = node.size().x * 0.5;
        if hold
            .touch_id
            .is_some_and(|id| touches.get_pressed(id).is_none())
        {
            hold.touch_id = None;
        }
        if hold.touch_id.is_none() {
            hold.touch_id = touches
                .iter_just_pressed()
                .find(|t| (t.position() * factor - center).length() <= radius * 1.15)
                .map(|t| t.id());
        }
        if mouse.just_pressed(MouseButton::Left) && touches.iter().next().is_none() {
            hold.mouse_active = window
                .cursor_position()
                .is_some_and(|p| (p * factor - center).length() <= radius * 1.15);
        }
        if !mouse.pressed(MouseButton::Left) {
            hold.mouse_active = false;
        }
        let point = hold
            .touch_id
            .and_then(|id| touches.get_pressed(id))
            .map(|t| t.position())
            .or_else(|| {
                if hold.mouse_active {
                    window.cursor_position()
                } else {
                    None
                }
            });
        let offset = point.map(|p| p * factor - center).unwrap_or(Vec2::ZERO);
        let visual = offset.clamp_length_max(radius * 0.54) / radius.max(1.) * 50.;
        for mut knob in &mut knobs {
            knob.left = Val::Percent(27. + visual.x);
            knob.top = Val::Percent(27. + visual.y);
        }
        if offset.length() > radius * 0.14 {
            jvec = offset.clamp_length_max(radius * 0.72) / (radius * 0.72).max(1.);
        }
    }

    // Keyboard override (WASD / Arrow keys)
    let mut ix = jvec.x;
    let mut iy = jvec.y;
    if keys.pressed(KeyCode::ArrowLeft) || keys.pressed(KeyCode::KeyA) {
        ix = -1.;
    } else if keys.pressed(KeyCode::ArrowRight) || keys.pressed(KeyCode::KeyD) {
        ix = 1.;
    }
    if keys.pressed(KeyCode::ArrowUp) || keys.pressed(KeyCode::KeyW) {
        iy = -1.;
    } else if keys.pressed(KeyCode::ArrowDown) || keys.pressed(KeyCode::KeyS) {
        iy = 1.;
    }
    if ix.abs() > 0.01 || iy.abs() > 0.01 {
        s.bnb.move_player(ix, iy, time.delta_secs());
        s.ui_dirty = true;
    }

    // Multi-touch Place Bomb button (independent of joystick finger!)
    for (node, transform) in &actions {
        let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
        let touch_press = touches
            .iter_just_pressed()
            .any(|t| Some(t.id()) != hold.touch_id && rect.contains(t.position() * factor));
        let mouse_press = touches.iter().next().is_none()
            && mouse.just_pressed(MouseButton::Left)
            && window
                .cursor_position()
                .is_some_and(|p| rect.contains(p * factor));
        if touch_press || mouse_press {
            s.bnb.place_bomb();
            s.ui_dirty = true;
        }
    }
}
