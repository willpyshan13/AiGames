use super::*;

pub(super) struct GardenV2Art {
    pub cherry: Handle<Image>,
    pub mine: Handle<Image>,
    pub three: Handle<Image>,
    pub reed: Handle<Image>,
    pub corn: Handle<Image>,
    pub cone: Handle<Image>,
    pub shield: Handle<Image>,
    pub vault: Handle<Image>,
    pub balloon: Handle<Image>,
    pub butter: Handle<Image>,
    pub leaf: Handle<Image>,
    pub shovel: Handle<Image>,
    pub boom: Handle<Image>,
    pub fog_bank: Handle<Image>,
    pub tombstone: Handle<Image>,
    pub tile_diamond: Handle<Image>,
    pub wind_chevrons: Handle<Image>,
    pub slam_target: Handle<Image>,
}

fn make_rgba_image(w: u32, h: u32, data: Vec<u8>) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        bevy::render::render_asset::RenderAssetUsages::default(),
    );
    img.sampler = bevy::image::ImageSampler::linear();
    img
}

fn build_fog_bank_image() -> Image {
    let w = 256u32;
    let h = 128u32;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let v = y as f32 / (h - 1) as f32;
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            // Smooth rolling mist edge (no vertical stripes!)
            let wave = (v * 6.28318 * 1.6 + 0.4).sin() * 0.055
                + (v * 6.28318 * 3.1 + 1.7).cos() * 0.028;
            let edge = ((u + wave).clamp(0., 1.)).powf(1.35);
            let cloud = 0.88
                + 0.12
                    * ((u * 8.2 + v * 5.0).sin() * (v * 7.4 - u * 4.2).cos());
            let a = (edge * 0.80 * cloud).clamp(0., 0.86);
            // Soft twilight lavender-rose gradient
            let r = (212. + 24. * v).clamp(0., 255.) as u8;
            let g = (176. + 20. * (1. - u)).clamp(0., 255.) as u8;
            let b = (218. + 18. * u).clamp(0., 255.) as u8;
            data.extend_from_slice(&[r, g, b, (a * 255.).round() as u8]);
        }
    }
    make_rgba_image(w, h, data)
}

fn build_tombstone_image() -> Image {
    let w = 128u32;
    let h = 128u32;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let ny = y as f32 / (h - 1) as f32;
        for x in 0..w {
            let nx = x as f32 / (w - 1) as f32;
            let dx = nx - 0.5;
            // Arched headstone body
            let in_body = ny >= 0.40 && ny <= 0.86 && dx.abs() <= 0.30;
            let arch_dist = ((dx / 0.30).powi(2) + ((ny - 0.40) / 0.27).powi(2)).sqrt();
            let in_arch = ny < 0.40 && arch_dist <= 1.0;
            let in_base = ny >= 0.84 && ny <= 0.94 && dx.abs() <= 0.38;
            let inside = in_body || in_arch || in_base;
            if !inside {
                data.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            let border = (in_body && !in_base && dx.abs() > 0.26)
                || (in_arch && arch_dist > 0.87)
                || (in_base && (dx.abs() > 0.34 || ny > 0.91 || ny < 0.86));
            // Inner diamond rune
            let rune = dx.abs() / 0.11 + (ny - 0.50).abs() / 0.14;
            let is_rune = rune < 0.88;
            let is_rune_rim = rune >= 0.88 && rune < 1.12;
            let rgba = if border {
                [28, 30, 44, 255]
            } else if is_rune {
                [172, 118, 255, 255]
            } else if is_rune_rim {
                [238, 224, 255, 255]
            } else if in_base {
                [66, 72, 92, 255]
            } else {
                let shade = 1.0 - (ny - 0.15).clamp(0., 0.8) * 0.26 - dx.abs() * 0.32;
                [
                    (116. * shade).clamp(32., 220.) as u8,
                    (122. * shade).clamp(34., 220.) as u8,
                    (148. * shade).clamp(42., 235.) as u8,
                    255,
                ]
            };
            data.extend_from_slice(&rgba);
        }
    }
    make_rgba_image(w, h, data)
}

fn build_tile_diamond_image() -> Image {
    let w = 128u32;
    let h = 128u32;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let ny = (y as f32 / (h - 1) as f32 - 0.5).abs() * 2.0;
        for x in 0..w {
            let nx = (x as f32 / (w - 1) as f32 - 0.5).abs() * 2.0;
            let d = nx * 1.1 + ny * 1.1;
            let outer_ring = d >= 0.72 && d <= 0.88;
            let inner_ring = d >= 0.44 && d <= 0.56;
            let core = d < 0.36;
            let a: f32 = if outer_ring {
                0.92
            } else if inner_ring {
                0.65
            } else if core {
                0.28
            } else {
                0.0
            };
            data.extend_from_slice(&[255, 255, 255, (a * 255.).round() as u8]);
        }
    }
    make_rgba_image(w, h, data)
}

fn build_wind_chevrons_image() -> Image {
    let w = 128u32;
    let h = 128u32;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let ny = y as f32 / (h - 1) as f32 - 0.5;
        let ay = ny.abs();
        for x in 0..w {
            let nx = x as f32 / (w - 1) as f32;
            let mut hit = 0.0f32;
            if ay <= 0.28 {
                for cx in [0.24f32, 0.48, 0.72] {
                    let target_x = cx + (0.24 - ay) * 0.62;
                    let dist = (nx - target_x).abs();
                    if dist < 0.055 {
                        hit = hit.max(1.0 - dist / 0.055);
                    }
                }
            }
            let a = (hit * 1.35).clamp(0., 0.96);
            data.extend_from_slice(&[255, 255, 255, (a * 255.).round() as u8]);
        }
    }
    make_rgba_image(w, h, data)
}

fn build_slam_target_image() -> Image {
    let w = 128u32;
    let h = 128u32;
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        let ny = y as f32 / (h - 1) as f32;
        let dy = (ny - 0.5).abs();
        for x in 0..w {
            let nx = x as f32 / (w - 1) as f32;
            let dx = (nx - 0.5).abs();
            let outer = dx > 0.41 || dy > 0.41;
            let corner = outer && (dx > 0.26 && dy > 0.26);
            let ring = ((dx * dx + dy * dy).sqrt() - 0.27).abs() < 0.032;
            let cross = (dx < 0.025 && dy > 0.16 && dy < 0.36)
                || (dy < 0.025 && dx > 0.16 && dx < 0.36);
            let fill = if dx <= 0.41 && dy <= 0.41 { 0.22 } else { 0.0 };
            let a: f32 = if corner || ring || cross { 0.94 } else { fill };
            let r = if corner || ring || cross { 255 } else { 235 };
            let g = if corner || ring || cross { 72 } else { 32 };
            let b = if corner || ring || cross { 72 } else { 42 };
            data.extend_from_slice(&[r, g, b, (a * 255.).round() as u8]);
        }
    }
    make_rgba_image(w, h, data)
}

pub(super) fn load_garden_v2_art(assets: &AssetServer, images: &mut Assets<Image>) -> GardenV2Art {
    let p = |name: &str| assets.load(image_asset_path(&format!("garden/{name}")));
    GardenV2Art {
        cherry: p("plant-cherry-v2.png"),
        mine: p("plant-mine-v2.png"),
        three: p("plant-three-v2.png"),
        reed: p("plant-reed-v2.png"),
        corn: p("plant-corn-v2.png"),
        cone: p("enemy-cone-v2.png"),
        shield: p("enemy-shield-v2.png"),
        vault: p("enemy-vault-v2.png"),
        balloon: p("enemy-balloon-v2.png"),
        butter: p("prop-butter.png"),
        leaf: p("prop-leaf.png"),
        shovel: p("prop-shovel.png"),
        boom: p("prop-boom.png"),
        fog_bank: images.add(build_fog_bank_image()),
        tombstone: images.add(build_tombstone_image()),
        tile_diamond: images.add(build_tile_diamond_image()),
        wind_chevrons: images.add(build_wind_chevrons_image()),
        slam_target: images.add(build_slam_target_image()),
    }
}

const SCENE_W: f32 = 1568.;
const SCENE_H: f32 = 720.;
const LAWN_X: f32 = 180.;
const LAWN_Y: f32 = 126.;
const LAWN_W: f32 = 1246.;
const LAWN_H: f32 = 566.;
const CELL_W: f32 = LAWN_W / 9.;
const CELL_H: f32 = LAWN_H / 5.;

const PLANT_FRAMES: [(f32, f32, f32, f32); 5] = [
    (47., 37., 270., 294.),   // Sunflower
    (321., 62., 559., 290.),  // Pea
    (593., 29., 828., 293.),  // Nut
    (871., 44., 1120., 294.), // Frost
    (1176., 35., 1364., 295.), // Chili
];
const ENEMY_FRAMES: [(f32, f32, f32, f32); 4] = [
    (24., 84., 249., 314.),  // Sprout
    (354., 115., 571., 314.), // Runner
    (628., 41., 847., 312.),  // Bucket
    (919., 14., 1248., 317.), // Brute
];

const CREAM: Color = Color::srgb_u8(255, 246, 222);
const GOLD: Color = Color::srgb_u8(255, 214, 72);
const LIME: Color = Color::srgb_u8(146, 242, 66);
const EMERALD: Color = Color::srgb_u8(34, 232, 138);
const ICE: Color = Color::srgb_u8(72, 220, 255);
const CRIMSON: Color = Color::srgb_u8(255, 68, 72);
const ORANGE: Color = Color::srgb_u8(255, 132, 42);
const PURPLE: Color = Color::srgb_u8(186, 118, 255);
const INK: Color = Color::srgb_u8(46, 26, 12);

#[derive(Component)]
pub(super) struct GardenBoard;

fn cell_rect(r: usize, c: usize) -> (f32, f32) {
    (LAWN_X + (c as f32 + 0.5) * CELL_W, LAWN_Y + (r as f32 + 0.5) * CELL_H)
}

fn lawn_point(pos: Vec2) -> Vec2 {
    Vec2::new(LAWN_X + pos.x * CELL_W, LAWN_Y + pos.y * CELL_H)
}

fn area(x: f32, y: f32, w: f32, h: f32, k: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x * k),
        top: Val::Px(y * k),
        width: Val::Px(w * k),
        height: Val::Px(h * k),
        ..default()
    }
}

fn txt_at(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    size: f32,
    k: f32,
    color: Color,
    justify: JustifyText,
) {
    p.spawn(Node {
        align_items: AlignItems::Center,
        justify_content: match justify {
            JustifyText::Left => JustifyContent::FlexStart,
            JustifyText::Right => JustifyContent::FlexEnd,
            _ => JustifyContent::Center,
        },
        ..area(x, y, w, h, k)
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
            TextLayout::new_with_justify(justify),
        ));
    });
}

fn rounded_box(
    p: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    k: f32,
    fill: Color,
    border: Color,
    bw: f32,
    radius: f32,
) {
    p.spawn((
        Node {
            border: UiRect::all(Val::Px(bw * k)),
            ..area(x, y, w, h, k)
        },
        BackgroundColor(fill),
        BorderColor(border),
        BorderRadius::all(Val::Px(radius * k)),
    ));
}

fn spawn_plant_sprite(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    kind: GardenPlantKind,
    cx: f32,
    cy: f32,
    size: f32,
    k: f32,
    tint: Color,
) {
    let img = match kind {
        GardenPlantKind::Cherry => Some(art.garden_v2.cherry.clone()),
        GardenPlantKind::Mine => Some(art.garden_v2.mine.clone()),
        GardenPlantKind::Threepeater => Some(art.garden_v2.three.clone()),
        GardenPlantKind::Reed => Some(art.garden_v2.reed.clone()),
        GardenPlantKind::Corn => Some(art.garden_v2.corn.clone()),
        _ => None,
    };
    if let Some(handle) = img {
        p.spawn((
            area(cx - size * 0.5, cy - size * 0.5, size, size, k),
            ImageNode::new(handle).with_color(tint),
        ));
    } else {
        let (x0, y0, x1, y1) = PLANT_FRAMES[kind.index()];
        p.spawn((
            area(cx - size * 0.5, cy - size * 0.5, size, size, k),
            ImageNode {
                image: art.garden_plants.clone(),
                color: tint,
                rect: Some(Rect::new(x0, y0, x1, y1)),
                ..default()
            },
        ));
    }
}

fn spawn_enemy_sprite(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    kind: GardenEnemyKind,
    cx: f32,
    cy: f32,
    size: f32,
    k: f32,
    tint: Color,
) {
    let img = match kind {
        GardenEnemyKind::Conehead => Some(art.garden_v2.cone.clone()),
        GardenEnemyKind::Shield => Some(art.garden_v2.shield.clone()),
        GardenEnemyKind::Vaulter => Some(art.garden_v2.vault.clone()),
        GardenEnemyKind::Balloon => Some(art.garden_v2.balloon.clone()),
        _ => None,
    };
    if let Some(handle) = img {
        p.spawn((
            area(cx - size * 0.5, cy - size * 0.5, size, size, k),
            ImageNode::new(handle).with_color(tint),
        ));
    } else {
        let idx = match kind {
            GardenEnemyKind::Runner => 1,
            GardenEnemyKind::Bucket => 2,
            GardenEnemyKind::Brute => 3,
            _ => 0,
        };
        let (x0, y0, x1, y1) = ENEMY_FRAMES[idx];
        p.spawn((
            area(cx - size * 0.5, cy - size * 0.5, size, size, k),
            ImageNode {
                image: art.garden_enemies.clone(),
                color: tint,
                rect: Some(Rect::new(x0, y0, x1, y1)),
                ..default()
            },
        ));
    }
}

fn spawn_prop_rect(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    rect: Rect,
    cx: f32,
    cy: f32,
    size: f32,
    k: f32,
) {
    p.spawn((
        area(cx - size * 0.5, cy - size * 0.5, size, size, k),
        ImageNode {
            image: art.garden_props.clone(),
            rect: Some(rect),
            ..default()
        },
    ));
}

fn spawn_badge(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    cx: f32,
    cy: f32,
    w: f32,
    text: impl Into<String>,
    bg: Color,
    fg: Color,
    k: f32,
) {
    p.spawn((
        Node {
            border: UiRect::all(Val::Px(1.8 * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(cx - w * 0.5, cy - 12., w, 24., k)
        },
        BackgroundColor(bg),
        BorderColor(Color::srgba(1., 1., 1., 0.85)),
        BorderRadius::all(Val::Px(8. * k)),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(text),
            TextFont {
                font: art.font.clone(),
                font_size: (13.5 * k).max(7.),
                ..default()
            },
            TextColor(fg),
        ));
    });
}

fn spawn_hp_bar(p: &mut ChildSpawnerCommands, cx: f32, y: f32, w: f32, frac: f32, col: Color, k: f32) {
    let f = frac.clamp(0., 1.);
    p.spawn((
        Node {
            padding: UiRect::all(Val::Px(1.5 * k)),
            border: UiRect::all(Val::Px(1.2 * k)),
            ..area(cx - w * 0.5, y, w, 10., k)
        },
        BackgroundColor(Color::srgba_u8(22, 14, 12, 224)),
        BorderColor(Color::srgba_u8(255, 240, 220, 185)),
        BorderRadius::all(Val::Px(4. * k)),
    ))
    .with_children(|bar| {
        bar.spawn((
            Node {
                width: Val::Percent(f * 100.),
                height: Val::Percent(100.),
                ..default()
            },
            BackgroundColor(col),
            BorderRadius::all(Val::Px(3. * k)),
        ));
    });
}

fn spawn_arc_line(p: &mut ChildSpawnerCommands, p0: Vec2, p1: Vec2, frost: bool, k: f32) {
    let segments = 5usize;
    let dx = p1.x - p0.x;
    let dy = p1.y - p0.y;
    for i in 0..segments {
        let u0 = i as f32 / segments as f32;
        let u1 = (i + 1) as f32 / segments as f32;
        let mx = (u0 + u1) * 0.5;
        let jitter = if i % 2 == 0 { 10. } else { -10. };
        let ax = p0.x + dx * u0;
        let ay = p0.y + dy * u0 + if i == 0 { 0. } else { -jitter * 0.4 };
        let bx = p0.x + dx * u1;
        let by = p0.y + dy * u1 + if i + 1 == segments { 0. } else { jitter * 0.4 };
        let len = ((bx - ax).powi(2) + (by - ay).powi(2)).sqrt();
        let angle = (by - ay).atan2(bx - ax);
        let cx = (ax + bx) * 0.5;
        let cy = (ay + by) * 0.5;
        let _ = mx;
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px((cx - len * 0.5) * k),
                top: Val::Px((cy - 4.) * k),
                width: Val::Px(len * k),
                height: Val::Px(8. * k),
                ..default()
            },
            Transform::from_rotation(Quat::from_rotation_z(angle)),
            BackgroundColor(if frost { ICE.with_alpha(0.68) } else { ICE.with_alpha(0.62) }),
            BorderRadius::all(Val::Px(4. * k)),
        ));
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px((cx - len * 0.5) * k),
                top: Val::Px((cy - 1.6) * k),
                width: Val::Px(len * k),
                height: Val::Px(3.2 * k),
                ..default()
            },
            Transform::from_rotation(Quat::from_rotation_z(angle)),
            BackgroundColor(Color::srgb_u8(242, 255, 255)),
        ));
    }
}

pub(super) fn garden_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    boards: Query<(&ComputedNode, &GlobalTransform), With<GardenBoard>>,
    mut s: ResMut<Session>,
) {
    if s.mode != GameMode::GardenDefense
        || s.library_open
        || s.help_open
        || s.garden.screen != GardenScreen::Battle
    {
        return;
    }
    let Ok(window) = windows.single() else { return };
    let Ok((node, transform)) = boards.single() else { return };
    let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
    let touch = touches.iter_just_pressed().next();
    let pressed = touch.is_some() || mouse.just_pressed(MouseButton::Left);
    let screen = touch
        .map(|v| v.position())
        .or_else(|| window.cursor_position());
    let Some(pos) = screen else { return };
    let p_norm = (pos * window.scale_factor() - rect.min) / rect.size();
    let point = Vec2::new(p_norm.x * SCENE_W, p_norm.y * SCENE_H);

    // Magnetic hover pickup on floating suns!
    if !s.garden.paused && !s.garden.over {
        let near_ids: Vec<u32> = s
            .garden
            .suns
            .iter()
            .filter(|sun| lawn_point(sun.pos).distance(point) < 58.)
            .map(|sun| sun.id)
            .collect();
        for id in near_ids {
            s.garden.collect(id);
            s.ui_dirty = true;
        }
    }

    let hover = if point.x >= LAWN_X
        && point.x < LAWN_X + LAWN_W
        && point.y >= LAWN_Y
        && point.y < LAWN_Y + LAWN_H
    {
        Some((
            ((point.y - LAWN_Y) / CELL_H) as usize,
            ((point.x - LAWN_X) / CELL_W) as usize,
        ))
    } else {
        None
    };
    if s.garden.hover != hover {
        s.garden.hover = hover;
        s.ui_dirty = true;
    }
    if !pressed || s.garden.paused || s.garden.over || s.garden.won || s.garden.demo_frozen {
        return;
    }
    if let Some((row, col)) = hover {
        s.garden.plant(row, col);
        s.ui_dirty = true;
    }
}

fn spawn_top_bar_8(p: &mut ChildSpawnerCommands, game: &GardenGame, art: &Art, k: f32) {
    let ch = game.chapter();
    let (bar_fill, bar_rim) = match ch {
        GardenChapter::Sunlight => (Color::srgba_u8(86, 50, 22, 245), Color::srgb_u8(216, 168, 92)),
        GardenChapter::SunsetFog => (Color::srgba_u8(68, 34, 46, 245), Color::srgb_u8(242, 168, 118)),
        GardenChapter::MoonlightNight => (Color::srgba_u8(32, 42, 74, 245), Color::srgb_u8(118, 168, 228)),
    };
    rounded_box(p, 12., 8., SCENE_W - 24., 100., k, bar_fill, bar_rim, 4., 18.);

    // Back button
    p.spawn((
        Button,
        Action::Library,
        Node {
            border: UiRect::all(Val::Px(3. * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(22., 28., 54., 56., k)
        },
        BackgroundColor(Color::srgb_u8(52, 30, 14)),
        BorderColor(bar_rim),
        BorderRadius::all(Val::Px(28. * k)),
    ))
    .with_children(|b| {
        b.spawn((Text::new("←"), TextFont { font: art.font.clone(), font_size: (26. * k).max(11.), ..default() }, TextColor(CREAM)));
    });

    // Sun bank
    rounded_box(p, 86., 20., 136., 74., k, Color::srgb_u8(48, 26, 10), GOLD, 3., 14.);
    spawn_prop_rect(p, art, Rect::new(76., 137., 522., 584.), 120., 57., 50., k);
    txt_at(p, art, "阳光", 146., 28., 66., 22., 14., k, Color::srgb_u8(255, 228, 152), JustifyText::Center);
    txt_at(p, art, game.sunlight.to_string(), 144., 50., 72., 34., 26., k, GOLD, JustifyText::Center);

    // 8 deck seed cards
    let cw = 104.;
    let ch_h = 80.;
    let gap = 7.;
    let sx0 = 234.;
    for (i, &kind) in game.deck.iter().enumerate() {
        let sel = game.selected == kind && !game.shovel && !game.plant_food_armed;
        let cd = game.cooldowns[kind.index()];
        let ready = game.sunlight >= kind.cost() && cd <= 0.001;
        let cx0 = sx0 + i as f32 * (cw + gap);
        let cy0 = if sel { 12. } else { 18. };
        let bg = if sel {
            Color::srgb_u8(224, 252, 168)
        } else {
            Color::srgb_u8(246, 234, 202)
        };
        let rim = if sel {
            Color::srgb_u8(128, 238, 38)
        } else {
            Color::srgb_u8(132, 86, 40)
        };
        p.spawn((
            Button,
            Action::GardenSelect(kind.index()),
            Node {
                border: UiRect::all(Val::Px((if sel { 4. } else { 2. }) * k)),
                overflow: Overflow::clip(),
                ..area(cx0, cy0, cw, ch_h, k)
            },
            BackgroundColor(bg),
            BorderColor(rim),
            BorderRadius::all(Val::Px(11. * k)),
        ))
        .with_children(|card| {
            spawn_plant_sprite(card, art, kind, cw * 0.5, 28., 44., k, Color::WHITE);
            rounded_box(
                card,
                4.,
                ch_h - 27.,
                cw - 8.,
                22.,
                k,
                if sel {
                    Color::srgb_u8(46, 106, 22)
                } else {
                    Color::srgb_u8(68, 40, 16)
                },
                Color::NONE,
                0.,
                6.,
            );
            txt_at(card, art, kind.short_name(), 6., ch_h - 27., 50., 22., 12.5, k, CREAM, JustifyText::Center);
            txt_at(card, art, kind.cost().to_string(), 54., ch_h - 27., 44., 22., 13.5, k, GOLD, JustifyText::Center);
            if kind.is_fusible() && !sel {
                rounded_box(card, cw - 25., 3., 21., 16., k, Color::srgb_u8(22, 168, 128), Color::NONE, 0., 5.);
                txt_at(card, art, "融", cw - 25., 3., 21., 16., 10., k, Color::WHITE, JustifyText::Center);
            }
            if !ready {
                rounded_box(card, 0., 0., cw, ch_h, k, Color::srgba_u8(20, 24, 18, 145), Color::NONE, 0., 9.);
                if cd > 0.001 {
                    txt_at(card, art, format!("{:.0}s", cd.ceil()), 0., 16., cw, 40., 24., k, CREAM, JustifyText::Center);
                }
            }
        });
    }

    // Shovel button
    p.spawn((
        Button,
        Action::GardenShovel,
        Node {
            border: UiRect::all(Val::Px(3. * k)),
            ..area(1126., 20., 62., 74., k)
        },
        BackgroundColor(if game.shovel { Color::srgb_u8(168, 86, 24) } else { Color::srgb_u8(62, 38, 18) }),
        BorderColor(if game.shovel { GOLD } else { Color::srgb_u8(190, 152, 92) }),
        BorderRadius::all(Val::Px(12. * k)),
    ))
    .with_children(|b| {
        b.spawn((area(11., 6., 40., 40., k), ImageNode::new(art.garden_v2.shovel.clone())));
        txt_at(b, art, "铲子", 2., 48., 58., 20., 11.5, k, CREAM, JustifyText::Center);
    });

    // Wave progress bar (tap to open 18-stage map!)
    p.spawn((
        Button,
        Action::GardenOpenChapters,
        Node {
            border: UiRect::all(Val::Px(2. * k)),
            ..area(1198., 20., 220., 74., k)
        },
        BackgroundColor(Color::srgb_u8(44, 24, 10)),
        BorderColor(bar_rim),
        BorderRadius::all(Val::Px(12. * k)),
    ))
    .with_children(|wb| {
        let lbl = match ch {
            GardenChapter::SunsetFog => format!("黄昏 · 第 {}/{} 关", game.stage, GARDEN_TOTAL_STAGES),
            GardenChapter::MoonlightNight => format!("月夜 · 第 {}/{} 关", game.stage, GARDEN_TOTAL_STAGES),
            GardenChapter::Sunlight => format!("第 {} / {} 关", game.stage, GARDEN_TOTAL_STAGES),
        };
        txt_at(wb, art, lbl, 6., 8., 208., 26., 16., k, CREAM, JustifyText::Center);
        rounded_box(wb, 18., 40., 184., 16., k, Color::srgb_u8(24, 14, 6), Color::srgb_u8(146, 118, 68), 2., 7.);
        let fw = (180. * game.progress.clamp(0., 1.)).max(6.);
        rounded_box(wb, 20., 42., fw, 12., k, LIME, Color::NONE, 0., 6.);
        for fx in [110., 196.] {
            rounded_box(wb, fx, 33., 3., 23., k, CREAM, Color::NONE, 0., 1.);
            rounded_box(wb, fx + 2., 33., 11., 9., k, CRIMSON, Color::NONE, 0., 2.);
        }
        rounded_box(wb, 12. + fw, 38., 18., 18., k, Color::srgb_u8(255, 112, 68), CREAM, 2., 9.);
    });

    // 1x/2x Speed button
    p.spawn((
        Button,
        Action::GardenToggleSpeed,
        Node {
            border: UiRect::all(Val::Px(3. * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(1428., 22., 58., 70., k)
        },
        BackgroundColor(if game.speed_2x { Color::srgb_u8(224, 126, 24) } else { Color::srgb_u8(62, 38, 18) }),
        BorderColor(if game.speed_2x { GOLD } else { bar_rim }),
        BorderRadius::all(Val::Px(12. * k)),
    ))
    .with_children(|b| {
        b.spawn((Text::new(if game.speed_2x { "2×" } else { "1×" }), TextFont { font: art.font.clone(), font_size: (21. * k).max(10.), ..default() }, TextColor(Color::WHITE)));
    });

    // Pause button
    p.spawn((
        Button,
        Action::GardenPause,
        Node {
            border: UiRect::all(Val::Px(3. * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(1494., 22., 56., 70., k)
        },
        BackgroundColor(Color::srgb_u8(62, 38, 18)),
        BorderColor(bar_rim),
        BorderRadius::all(Val::Px(12. * k)),
    ))
    .with_children(|b| {
        b.spawn((Text::new("Ⅱ"), TextFont { font: art.font.clone(), font_size: (21. * k).max(10.), ..default() }, TextColor(CREAM)));
    });
}

fn spawn_chapters_screen(p: &mut ChildSpawnerCommands, game: &GardenGame, art: &Art, k: f32) {
    rounded_box(p, 0., 0., SCENE_W, SCENE_H, k, Color::srgba_u8(22, 16, 12, 185), Color::NONE, 0., 0.);
    rounded_box(p, 22., 16., SCENE_W - 44., 76., k, Color::srgb_u8(76, 44, 18), GOLD, 4., 18.);

    p.spawn((
        Button,
        Action::GardenCloseOverlay,
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(34., 28., 54., 52., k)
        },
        BackgroundColor(Color::srgb_u8(54, 30, 14)),
        BorderRadius::all(Val::Px(12. * k)),
    ))
    .with_children(|b| { b.spawn((Text::new("←"), TextFont { font: art.font.clone(), font_size: (26. * k).max(10.), ..default() }, TextColor(CREAM))); });

    let total_stars: u32 = game.stage_stars.iter().map(|&s| u32::from(s)).sum();
    txt_at(p, art, "花园守卫 · 18 关三大章节", 110., 22., 620., 64., 30., k, GOLD, JustifyText::Left);
    txt_at(p, art, format!("总星数  {total_stars} / 54  ★"), 1140., 22., 380., 64., 22., k, CREAM, JustifyText::Right);

    let chapters: [(u8, &str, &str, Color, Color, &str, GardenPlantKind); 3] = [
        (0, "第一章 · 阳光前院", "第 1 – 6 关", Color::srgb_u8(64, 134, 42), LIME, "阳光充沛", GardenPlantKind::Sunflower),
        (1, "第二章 · 黄昏迷雾", "第 7 – 12 关", Color::srgb_u8(142, 62, 48), GOLD, "挑战中", GardenPlantKind::Reed),
        (2, "第三章 · 月夜后院", "第 13 – 18 关", Color::srgb_u8(34, 48, 98), ICE, "高难终章", GardenPlantKind::Frost),
    ];
    for (i, (cid, title, sub, fill, rim, badge, sp)) in chapters.into_iter().enumerate() {
        let active = game.chapter_view == cid;
        let x0 = 40. + i as f32 * 498.;
        p.spawn((
            Button,
            Action::GardenSelectChapter(cid),
            Node {
                border: UiRect::all(Val::Px((if active { 5. } else { 3. }) * k)),
                ..area(x0, 114., 474., 134., k)
            },
            BackgroundColor(fill),
            BorderColor(rim),
            BorderRadius::all(Val::Px(18. * k)),
        ))
        .with_children(|card| {
            spawn_plant_sprite(card, art, sp, 76., 67., 90., k, Color::WHITE);
            txt_at(card, art, title, 136., 40., 280., 36., 23., k, CREAM, JustifyText::Left);
            txt_at(card, art, sub, 136., 78., 220., 30., 18., k, Color::srgb_u8(255, 240, 202), JustifyText::Left);
            rounded_box(card, 376., 10., 84., 30., k, Color::srgba_u8(24, 16, 12, 220), rim, 2., 8.);
            txt_at(card, art, badge, 376., 10., 84., 30., 13., k, rim, JustifyText::Center);
        });
    }

    // Winding 6-stage path (rendered BEHIND circular stage nodes)
    rounded_box(p, 40., 272., SCENE_W - 80., 336., k, Color::srgba_u8(52, 28, 36, 238), Color::srgb_u8(242, 168, 118), 3., 20.);
    let base_stage = game.chapter_view * 6 + 1;
    let ch_desc = match game.chapter_view {
        0 => "当前章节：第一章 · 阳光前院（解锁 土豆地雷 / 三线射手 · 第 6 关 Boss 战）",
        1 => "当前章节：第二章 · 黄昏迷雾（新增 门板盾牌 / 撑杆跳 / 气球空降僵尸）",
        _ => "当前章节：第三章 · 月夜后院（阳光减半 · 萤火氛围 · 全 9 种僵尸终战）",
    };
    txt_at(p, art, ch_desc, 72., 286., 1380., 34., 21., k, GOLD, JustifyText::Left);

    let nodes: [(f32, f32); 6] = [(190., 480.), (420., 404.), (660., 496.), (900., 404.), (1140., 490.), (1370., 424.)];
    for w in nodes.windows(2) {
        let (x0, y0) = w[0];
        let (x1, y1) = w[1];
        let len = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
        let angle = (y1 - y0).atan2(x1 - x0);
        p.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(((x0 + x1) * 0.5 - len * 0.5) * k),
                top: Val::Px(((y0 + y1) * 0.5 - 5.) * k),
                width: Val::Px(len * k),
                height: Val::Px(10. * k),
                ..default()
            },
            Transform::from_rotation(Quat::from_rotation_z(angle)),
            BackgroundColor(Color::srgba_u8(255, 218, 152, 185)),
        ));
    }

    let sub_labels = [
        ["初入花园", "双线齐发", "路障登场", "地雷反击", "狂潮预警", "原木Boss"],
        ["迷雾初现", "路障阵线", "盾牌突击", "空降来袭", "撑杆狂潮", "双Boss"],
        ["月色初临", "萤火阵线", "夜袭盾墙", "空军压境", "全员集结", "终章Boss"],
    ];
    for (i, &(nx, ny)) in nodes.iter().enumerate() {
        let st = base_stage + i as u8;
        let stars = game.stage_stars[(st - 1) as usize];
        let is_boss = i == 5;
        let is_cur = st == game.stage;
        let (bg, rim) = if is_cur {
            (Color::srgb_u8(218, 126, 24), GOLD)
        } else if stars > 0 {
            (Color::srgb_u8(46, 134, 58), LIME)
        } else if is_boss {
            (Color::srgb_u8(146, 24, 38), CRIMSON)
        } else {
            (Color::srgb_u8(56, 48, 62), Color::srgb_u8(168, 162, 184))
        };
        p.spawn((
            Button,
            Action::GardenSelectStage(st),
            Node {
                border: UiRect::all(Val::Px((if is_cur { 5. } else { 3. }) * k)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(2. * k),
                ..area(nx - 58., ny - 58., 116., 116., k)
            },
            BackgroundColor(bg),
            BorderColor(rim),
            BorderRadius::all(Val::Px(58. * k)),
        ))
        .with_children(|node| {
            node.spawn((Text::new(format!("第{st}关")), TextFont { font: art.font.clone(), font_size: (22. * k).max(10.), ..default() }, TextColor(CREAM)));
            node.spawn((Text::new(sub_labels[game.chapter_view as usize][i]), TextFont { font: art.font.clone(), font_size: (13.5 * k).max(7.), ..default() }, TextColor(Color::srgb_u8(255, 240, 212))));
        });
        let st_txt: String = (0..3).map(|s| if s < stars { "★ " } else { "☆ " }).collect();
        txt_at(p, art, st_txt, nx - 58., ny + 62., 116., 28., 20., k, if stars > 0 { GOLD } else { Color::srgb_u8(180, 175, 192) }, JustifyText::Center);
        if is_boss {
            spawn_badge(p, art, nx, ny - 70., 84., "BOSS战", CRIMSON, Color::WHITE, k);
        }
    }

    // Bottom Almanac & Endless CTA
    rounded_box(p, 40., 626., 356., 72., k, Color::srgb_u8(38, 76, 48), LIME, 3., 14.);
    txt_at(p, art, "植物图鉴  10 / 10  (含6融合)", 40., 626., 356., 72., 20., k, CREAM, JustifyText::Center);
    rounded_box(p, 418., 626., 356., 72., k, Color::srgb_u8(82, 42, 42), ORANGE, 3., 14.);
    txt_at(p, art, "僵尸图鉴  9 / 9  (含Boss)", 418., 626., 356., 72., 20., k, CREAM, JustifyText::Center);

    p.spawn((
        Button,
        Action::GardenStartEndless,
        Node {
            border: UiRect::all(Val::Px(4. * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(1080., 624., 448., 76., k)
        },
        BackgroundColor(Color::srgb_u8(96, 38, 126)),
        BorderColor(PURPLE),
        BorderRadius::all(Val::Px(16. * k)),
    ))
    .with_children(|b| {
        b.spawn((Text::new(format!("无尽守卫模式 · 最高 {} 波 →", game.endless_best_wave.max(24))), TextFont { font: art.font.clone(), font_size: (21. * k).max(10.), ..default() }, TextColor(GOLD)));
    });
}

fn spawn_loadout_screen(p: &mut ChildSpawnerCommands, game: &GardenGame, art: &Art, k: f32) {
    rounded_box(p, 22., 124., 960., 574., k, Color::srgba_u8(74, 42, 24, 244), GOLD, 4., 18.);
    txt_at(p, art, "选择出战植物（已装备 8 / 8）· 点击卡片替换", 52., 138., 860., 40., 24., k, GOLD, JustifyText::Left);

    let cw = 172.;
    let ch = 186.;
    let gx = 14.;
    let gy = 16.;
    for (idx, &kind) in GardenPlantKind::ALL.iter().enumerate() {
        let r = idx / 5;
        let c = idx % 5;
        let x0 = 46. + c as f32 * (cw + gx);
        let y0 = 192. + r as f32 * (ch + gy);
        let eq = game.deck.contains(&kind);
        p.spawn((
            Button,
            Action::GardenToggleDeck(idx),
            Node {
                border: UiRect::all(Val::Px((if eq { 4. } else { 2. }) * k)),
                ..area(x0, y0, cw, ch, k)
            },
            BackgroundColor(if eq { Color::srgb_u8(224, 250, 174) } else { Color::srgb_u8(240, 226, 196) }),
            BorderColor(if eq { LIME } else { Color::srgb_u8(138, 92, 48) }),
            BorderRadius::all(Val::Px(14. * k)),
        ))
        .with_children(|card| {
            spawn_plant_sprite(card, art, kind, cw * 0.5, 76., 98., k, Color::WHITE);
            txt_at(card, art, kind.name(), 6., 124., cw - 12., 26., 19., k, INK, JustifyText::Center);
            rounded_box(card, 18., 153., cw - 36., 24., k, Color::srgb_u8(68, 40, 16), Color::NONE, 0., 7.);
            txt_at(card, art, format!("阳光 {}", kind.cost()), 18., 153., cw - 36., 24., 14., k, GOLD, JustifyText::Center);
            if eq {
                rounded_box(card, 8., 8., 60., 22., k, Color::srgb_u8(28, 152, 54), Color::NONE, 0., 6.);
                txt_at(card, art, "已上阵", 8., 8., 60., 22., 11.5, k, Color::WHITE, JustifyText::Center);
            }
            if kind.is_fusible() {
                rounded_box(card, cw - 36., 8., 28., 22., k, Color::srgb_u8(22, 168, 128), Color::NONE, 0., 6.);
                txt_at(card, art, "融", cw - 36., 8., 28., 22., 12., k, Color::WHITE, JustifyText::Center);
            }
        });
    }

    p.spawn((
        Button,
        Action::GardenRecommendDeck,
        Node {
            border: UiRect::all(Val::Px(3. * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(46., 608., 290., 70., k)
        },
        BackgroundColor(Color::srgb_u8(62, 108, 168)),
        BorderColor(ICE),
        BorderRadius::all(Val::Px(14. * k)),
    ))
    .with_children(|b| { b.spawn((Text::new("一键推荐针对卡组"), TextFont { font: art.font.clone(), font_size: (21. * k).max(10.), ..default() }, TextColor(CREAM))); });

    p.spawn((
        Button,
        Action::GardenCloseOverlay,
        Node {
            border: UiRect::all(Val::Px(4. * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(362., 604., 592., 76., k)
        },
        BackgroundColor(Color::srgb_u8(54, 178, 48)),
        BorderColor(LIME),
        BorderRadius::all(Val::Px(16. * k)),
    ))
    .with_children(|b| { b.spawn((Text::new(format!("开始守卫 · 第 {} 关!", game.stage)), TextFont { font: art.font.clone(), font_size: (28. * k).max(12.), ..default() }, TextColor(Color::WHITE))); });

    // Right: Enemy Intel Panel
    rounded_box(p, 1004., 124., 542., 574., k, Color::srgba_u8(48, 24, 34, 244), ORANGE, 4., 18.);
    let threats = GardenGame::stage_threats(game.stage);
    txt_at(p, art, format!("本关敌情预览（共 {} 种威胁）", threats.len()), 1034., 138., 490., 40., 22., k, GOLD, JustifyText::Left);
    for (i, kind) in threats.into_iter().enumerate() {
        let ry = 198. + i as f32 * 82.;
        let col = match kind {
            GardenEnemyKind::Conehead => ORANGE,
            GardenEnemyKind::Shield => ICE,
            GardenEnemyKind::Vaulter => PURPLE,
            GardenEnemyKind::Balloon => CRIMSON,
            GardenEnemyKind::Brute => GOLD,
            GardenEnemyKind::LeafCarrier => EMERALD,
            _ => LIME,
        };
        rounded_box(p, 1026., ry, 498., 70., k, Color::srgb_u8(72, 38, 48), col, 2., 12.);
        spawn_enemy_sprite(p, art, kind, 1084., ry + 35., 58., k, Color::WHITE);
        txt_at(p, art, kind.name(), 1138., ry, 220., 70., 21., k, CREAM, JustifyText::Left);
        rounded_box(p, 1382., ry + 18., 124., 34., k, col, Color::NONE, 0., 8.);
        txt_at(p, art, kind.tag(), 1382., ry + 18., 124., 34., 14.5, k, Color::WHITE, JustifyText::Center);
    }
    txt_at(p, art, "战术提示：气球可越过坚果与地雷，", 1034., 620., 480., 28., 16.5, k, CREAM, JustifyText::Left);
    txt_at(p, art, "建议携带 闪电芦苇 + 玉米投手 克制！", 1034., 650., 480., 28., 16.5, k, LIME, JustifyText::Left);
}

fn spawn_link_line(p: &mut ChildSpawnerCommands, p0: Vec2, p1: Vec2, purple: bool, k: f32) {
    let len = p0.distance(p1);
    let angle = (p1.y - p0.y).atan2(p1.x - p0.x);
    let cx = (p0.x + p1.x) * 0.5;
    let cy = (p0.y + p1.y) * 0.5;
    let glow = if purple {
        PURPLE.with_alpha(0.72)
    } else {
        ICE.with_alpha(0.72)
    };
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((cx - len * 0.5) * k),
            top: Val::Px((cy - 5.) * k),
            width: Val::Px(len * k),
            height: Val::Px(10. * k),
            ..default()
        },
        Transform::from_rotation(Quat::from_rotation_z(angle)),
        BackgroundColor(glow),
        BorderRadius::all(Val::Px(5. * k)),
    ));
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px((cx - len * 0.5) * k),
            top: Val::Px((cy - 1.8) * k),
            width: Val::Px(len * k),
            height: Val::Px(3.6 * k),
            ..default()
        },
        Transform::from_rotation(Quat::from_rotation_z(angle)),
        BackgroundColor(Color::srgb_u8(248, 255, 255)),
    ));
}

fn spawn_special_tile_base(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    kind: GardenTileKind,
    r: usize,
    c: usize,
    k: f32,
) {
    if kind == GardenTileKind::None {
        return;
    }
    let tx = LAWN_X + c as f32 * CELL_W + 6.;
    let ty = LAWN_Y + r as f32 * CELL_H + 6.;
    let tw = CELL_W - 12.;
    let th = CELL_H - 12.;
    let (fill, border, icon, icon_col) = match kind {
        GardenTileKind::PowerCyan => (
            ICE.with_alpha(0.22),
            ICE.with_alpha(0.92),
            art.garden_v2.tile_diamond.clone(),
            ICE.with_alpha(0.92),
        ),
        GardenTileKind::PowerPurple => (
            PURPLE.with_alpha(0.26),
            PURPLE.with_alpha(0.95),
            art.garden_v2.tile_diamond.clone(),
            PURPLE.with_alpha(0.95),
        ),
        GardenTileKind::SunFertile => (
            GOLD.with_alpha(0.22),
            GOLD.with_alpha(0.95),
            art.garden_v2.tile_diamond.clone(),
            GOLD.with_alpha(0.92),
        ),
        GardenTileKind::WindBoost => (
            EMERALD.with_alpha(0.20),
            ICE.with_alpha(0.92),
            art.garden_v2.wind_chevrons.clone(),
            Color::srgba(1., 1., 1., 0.90),
        ),
        GardenTileKind::FrostChill => (
            Color::srgba_u8(62, 184, 255, 64),
            ICE.with_alpha(0.95),
            art.garden_v2.tile_diamond.clone(),
            Color::srgba_u8(168, 238, 255, 225),
        ),
        GardenTileKind::None => return,
    };
    rounded_box(p, tx, ty, tw, th, k, fill, border, 3.2, 12.);
    let isz = if kind == GardenTileKind::WindBoost { 74. } else { 78. };
    p.spawn((
        area(tx + (tw - isz) * 0.5, ty + (th - isz) * 0.5, isz, isz, k),
        ImageNode::new(icon).with_color(icon_col),
    ));
}

fn spawn_special_tile_badges(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    kind: GardenTileKind,
    r: usize,
    c: usize,
    k: f32,
) {
    if kind == GardenTileKind::None {
        return;
    }
    let tx = LAWN_X + c as f32 * CELL_W;
    let ty = LAWN_Y + r as f32 * CELL_H;
    let cx = tx + CELL_W * 0.5;
    let (top_lbl, bot_lbl, col) = match kind {
        GardenTileKind::PowerCyan => (Some("联动"), "同色全开大", Color::srgb_u8(14, 138, 178)),
        GardenTileKind::PowerPurple => (Some("联动"), "紫砖双开大", Color::srgb_u8(118, 48, 188)),
        GardenTileKind::SunFertile => (Some("增产"), "阳光 +25%", Color::srgb_u8(186, 122, 14)),
        GardenTileKind::WindBoost => (None, "顺风 +25%", Color::srgb_u8(14, 148, 118)),
        GardenTileKind::FrostChill => (Some("寒潮"), "减速强化", Color::srgb_u8(20, 118, 192)),
        GardenTileKind::None => return,
    };
    if let Some(tl) = top_lbl {
        p.spawn((
            Node {
                border: UiRect::all(Val::Px(1.5 * k)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..area(tx + 8., ty + 4., 46., 20., k)
            },
            BackgroundColor(Color::srgba_u8(18, 22, 34, 225)),
            BorderColor(col),
            BorderRadius::all(Val::Px(6. * k)),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(tl),
                TextFont { font: art.font.clone(), font_size: (11.5 * k).max(6.5), ..default() },
                TextColor(CREAM),
            ));
        });
    }
    let bw = if bot_lbl.chars().count() >= 5 { 96. } else { 82. };
    p.spawn((
        Node {
            border: UiRect::all(Val::Px(1.4 * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(cx - bw * 0.5, ty + CELL_H - 22., bw, 20., k)
        },
        BackgroundColor(Color::srgba_u8(18, 22, 34, 230)),
        BorderColor(col),
        BorderRadius::all(Val::Px(6. * k)),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(bot_lbl),
            TextFont { font: art.font.clone(), font_size: (11.5 * k).max(6.5), ..default() },
            TextColor(CREAM),
        ));
    });
}

fn spawn_single_enemy(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    en: &GardenEnemy,
    boss_banner: &str,
    k: f32,
) {
    let pt = lawn_point(Vec2::new(en.x, en.row as f32 + 0.5));
    let sz = if en.is_boss {
        172.
    } else if en.kind == GardenEnemyKind::Brute {
        156.
    } else if en.kind == GardenEnemyKind::Balloon {
        116.
    } else {
        98.
    };
    let y_off = if en.kind == GardenEnemyKind::Balloon { -18. } else { 0. };
    let tint = if en.slow > 0. {
        Color::srgb(0.68, 0.90, 1.0)
    } else {
        Color::WHITE
    };
    if en.is_boss {
        rounded_box(
            p,
            pt.x - 86.,
            pt.y - 82.,
            172.,
            164.,
            k,
            CRIMSON.with_alpha(0.20),
            CRIMSON.with_alpha(0.82),
            3.,
            86.,
        );
    } else if en.kind == GardenEnemyKind::LeafCarrier {
        rounded_box(
            p,
            pt.x - 46.,
            pt.y - 46.,
            92.,
            92.,
            k,
            EMERALD.with_alpha(0.24),
            EMERALD,
            2.,
            46.,
        );
    }
    spawn_enemy_sprite(p, art, en.kind, pt.x, pt.y + y_off, sz, k, tint);
    if !en.is_boss {
        let hp_col = if en.kind == GardenEnemyKind::LeafCarrier {
            EMERALD
        } else if en.kind == GardenEnemyKind::Shield {
            ICE
        } else if en.kind == GardenEnemyKind::Conehead {
            ORANGE
        } else {
            CRIMSON
        };
        spawn_hp_bar(
            p,
            pt.x,
            pt.y + y_off - sz * 0.54,
            if en.kind == GardenEnemyKind::Brute { 108. } else { 62. },
            en.hp / en.max_hp.max(1.),
            hp_col,
            k,
        );
    }
    if en.stun > 0. {
        p.spawn((
            area(pt.x - 20., pt.y - 48., 40., 28., k),
            ImageNode::new(art.garden_v2.butter.clone()),
        ));
    }
    if en.kind == GardenEnemyKind::LeafCarrier {
        spawn_badge(p, art, pt.x, pt.y + 42., 92., "掉能量豆!", Color::srgb_u8(18, 152, 92), Color::WHITE, k);
    } else if en.kind == GardenEnemyKind::Balloon {
        spawn_badge(p, art, pt.x, pt.y - 74., 86., "气球空降", Color::srgb_u8(214, 42, 62), Color::WHITE, k);
    } else if en.is_boss {
        let label = if boss_banner.is_empty() {
            "66%/33% 触发震地与召怪"
        } else {
            boss_banner
        };
        spawn_badge(p, art, pt.x, pt.y + 82., 268., label, Color::srgba_u8(96, 18, 28, 238), CREAM, k);
    } else if en.kind == GardenEnemyKind::Brute && en.slow > 0. {
        spawn_badge(p, art, pt.x, pt.y + 68., 184., "巨型原木统领 · 减速", Color::srgb_u8(18, 128, 198), Color::WHITE, k);
    } else if en.kind == GardenEnemyKind::Brute {
        spawn_badge(p, art, pt.x, pt.y + 68., 196., "巨型原木统领 · 麻痹减速", Color::srgb_u8(18, 128, 198), Color::WHITE, k);
    }
}

fn spawn_fogged_enemy(p: &mut ChildSpawnerCommands, art: &Art, en: &GardenEnemy, k: f32) {
    let pt = lawn_point(Vec2::new(en.x, en.row as f32 + 0.5));
    let sz = if en.kind == GardenEnemyKind::Brute { 142. } else { 94. };
    spawn_enemy_sprite(p, art, en.kind, pt.x, pt.y, sz, k, Color::srgba(0.68, 0.72, 0.88, 0.24));
    // Glowing crimson eyes peeking through the fog
    for ex in [-9., 7.] {
        rounded_box(p, pt.x + ex - 4.5, pt.y - 16., 9., 9., k, CRIMSON, Color::NONE, 0., 5.);
    }
    p.spawn((
        Node {
            border: UiRect::all(Val::Px(1.2 * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..area(pt.x - 42., pt.y + 30., 84., 20., k)
        },
        BackgroundColor(Color::srgba_u8(74, 24, 52, 226)),
        BorderColor(Color::srgba_u8(255, 168, 198, 220)),
        BorderRadius::all(Val::Px(6. * k)),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new("迷雾潜伏 ?"),
            TextFont { font: art.font.clone(), font_size: (11.5 * k).max(6.5), ..default() },
            TextColor(CREAM),
        ));
    });
}

fn spawn_boss_top_bar(p: &mut ChildSpawnerCommands, game: &GardenGame, boss: &GardenEnemy, art: &Art, k: f32) {
    let bw = 500.;
    let bx = (SCENE_W - bw) * 0.5;
    let by = 112.;
    rounded_box(p, bx, by, bw, 56., k, Color::srgba_u8(28, 18, 28, 242), GOLD, 3., 14.);
    let title = match game.chapter() {
        GardenChapter::MoonlightNight => format!("月夜原木统领 · P{}阶段", game.boss_phase.max(1)),
        GardenChapter::SunsetFog => format!("黄昏原木统领 · P{}阶段", game.boss_phase.max(1)),
        GardenChapter::Sunlight => format!("原木统领 · P{}阶段", game.boss_phase.max(1)),
    };
    txt_at(p, art, title, bx + 16., by + 5., 290., 22., 16.5, k, GOLD, JustifyText::Left);
    let (pill_txt, pill_bg) = if game.boss_slam_timer > 0. {
        (format!("重击震地 {:.1}s!", game.boss_slam_timer), Color::srgb_u8(192, 34, 42))
    } else if game.boss_charge_timer > 0. {
        ("狂暴冲刺!".to_string(), Color::srgb_u8(186, 86, 18))
    } else {
        (format!("蓄力 {:.0}s", game.boss_skill_cd.max(0.)), Color::srgb_u8(62, 48, 86))
    };
    rounded_box(p, bx + bw - 144., by + 5., 130., 22., k, pill_bg, CREAM, 1.5, 10.);
    txt_at(p, art, pill_txt, bx + bw - 144., by + 5., 130., 22., 12.5, k, CREAM, JustifyText::Center);

    // HP track with 33% and 66% phase tick dividers
    let tx = bx + 16.;
    let ty = by + 32.;
    let tw = bw - 32.;
    let th = 15.;
    rounded_box(p, tx, ty, tw, th, k, Color::srgb_u8(20, 12, 16), CREAM.with_alpha(0.75), 1.5, 7.);
    let frac = (boss.hp / boss.max_hp.max(1.)).clamp(0., 1.);
    rounded_box(p, tx + 2., ty + 2., ((tw - 4.) * frac).max(4.), th - 4., k, CRIMSON, Color::NONE, 0., 5.);
    for mark in [0.33f32, 0.66f32] {
        p.spawn((
            area(tx + tw * mark - 1., ty - 1., 2.5, th + 2., k),
            BackgroundColor(CREAM),
        ));
    }
}

pub(super) fn garden_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    width: f32,
    height: f32,
) {
    let g = &s.garden;
    let k = (width / SCENE_W).min(height / SCENE_H);
    let ch = g.chapter();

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
            BackgroundColor(Color::srgb_u8(20, 34, 16)),
        ))
        .with_children(|root| {
            root.spawn((
                GardenBoard,
                Node {
                    width: Val::Px(SCENE_W * k),
                    height: Val::Px(SCENE_H * k),
                    overflow: Overflow::clip(),
                    ..default()
                },
            ))
            .with_children(|p| {
                // Full-bleed carved courtyard lawn backdrop
                p.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        top: Val::Px(-32. * k),
                        width: Val::Px(SCENE_W * k),
                        height: Val::Px((SCENE_H + 162.) * k),
                        ..default()
                    },
                    ImageNode::new(art.garden_backdrop.clone()),
                ));

                // Crisp 5x9 checkerboard tint
                for r in 0..GARDEN_ROWS {
                    for c in 0..GARDEN_COLS {
                        let col = if (r + c) % 2 == 0 {
                            Color::srgba_u8(146, 224, 82, 34)
                        } else {
                            Color::srgba_u8(42, 112, 34, 42)
                        };
                        p.spawn((area(LAWN_X + c as f32 * CELL_W, LAWN_Y + r as f32 * CELL_H, CELL_W, CELL_H, k), BackgroundColor(col)));
                    }
                }

                // Chapter atmosphere tint
                if ch == GardenChapter::SunsetFog {
                    p.spawn((area(0., 0., SCENE_W, SCENE_H, k), BackgroundColor(Color::srgba_u8(152, 58, 48, 86))));
                } else if ch == GardenChapter::MoonlightNight {
                    p.spawn((area(0., 0., SCENE_W, SCENE_H, k), BackgroundColor(Color::srgba_u8(14, 28, 76, 132))));
                }

                // Special tiles BASE (Power Tiles, Sun Fertile, Wind Boost, Frost Chill)
                for r in 0..GARDEN_ROWS {
                    for c in 0..GARDEN_COLS {
                        spawn_special_tile_base(p, art, g.tile_at(r, c), r, c, k);
                    }
                }

                // Lawnmowers
                for r in 0..GARDEN_ROWS {
                    let cy = LAWN_Y + (r as f32 + 0.5) * CELL_H;
                    if g.guards[r] {
                        spawn_prop_rect(p, art, Rect::new(588., 152., 1127., 592.), LAWN_X - 42., cy + 4., 66., k);
                    } else if let Some(gx) = g.guard_x[r] {
                        spawn_prop_rect(p, art, Rect::new(588., 152., 1127., 592.), LAWN_X + gx * CELL_W, cy + 4., 66., k);
                    }
                }

                // Power-tile link energy arcs (rendered behind plants)
                for la in &g.link_arcs {
                    spawn_link_line(p, lawn_point(la.from), lawn_point(la.to), la.purple, k);
                }

                // Fusion Highlight Rings under plants matching selected card
                let show_fusion_hints = g.screen == GardenScreen::Battle
                    && !g.shovel
                    && !g.plant_food_armed
                    && !g.paused
                    && !g.over;
                if show_fusion_hints {
                    for pl in &g.plants {
                        if fusion_recipe(pl, g.selected).is_some() {
                            let (cx, cy) = cell_rect(pl.row, pl.col);
                            rounded_box(p, cx - 50., cy - 50., 100., 100., k, GOLD.with_alpha(0.14), GOLD, 3.5, 50.);
                        }
                    }
                }

                // Plants + ★2 Fusion Badges + Ready Mine Indicator
                for pl in &g.plants {
                    let (cx, cy) = cell_rect(pl.row, pl.col);
                    let aura = if pl.ult_timer > 0. {
                        Some(EMERALD)
                    } else if pl.fusion == GardenFusion::LavaNut {
                        Some(ORANGE)
                    } else if matches!(pl.fusion, GardenFusion::StormReed | GardenFusion::FrostTwin) {
                        Some(ICE)
                    } else if pl.fusion != GardenFusion::None {
                        Some(GOLD)
                    } else {
                        None
                    };
                    if let Some(ac) = aura {
                        rounded_box(p, cx - 48., cy - 48., 96., 96., k, ac.with_alpha(0.16), ac, 3., 48.);
                    }
                    spawn_plant_sprite(p, art, pl.kind, cx, cy, 88., k, Color::WHITE);
                    if let Some(badge) = pl.fusion.badge() {
                        let bc = match pl.fusion {
                            GardenFusion::TwinSunflower => Color::srgb_u8(212, 134, 18),
                            GardenFusion::LavaNut => Color::srgb_u8(216, 86, 20),
                            GardenFusion::StormReed | GardenFusion::FrostTwin => Color::srgb_u8(24, 134, 198),
                            _ => Color::srgb_u8(42, 152, 48),
                        };
                        let by = if pl.row == 4 { cy + 20. } else { cy + 40. };
                        spawn_badge(p, art, cx, by, 110., badge, bc, Color::WHITE, k);
                    } else if pl.kind == GardenPlantKind::Mine && pl.armed {
                        spawn_badge(p, art, cx, cy + 38., 82., "已就绪!", Color::srgb_u8(202, 48, 42), Color::WHITE, k);
                    } else if show_fusion_hints && fusion_recipe(pl, g.selected).is_some() {
                        let has_top_badge = matches!(
                            g.tile_at(pl.row, pl.col),
                            GardenTileKind::PowerCyan
                                | GardenTileKind::PowerPurple
                                | GardenTileKind::SunFertile
                                | GardenTileKind::FrostChill
                        );
                        let fx = if has_top_badge {
                            LAWN_X + (pl.col as f32 + 1.) * CELL_W - 80.
                        } else {
                            cx - 42.
                        };
                        let fy = LAWN_Y + pl.row as f32 * CELL_H + 4.;
                        p.spawn((
                            Node {
                                border: UiRect::all(Val::Px(1.5 * k)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..area(fx, fy, 74., 20., k)
                            },
                            BackgroundColor(Color::srgba_u8(168, 114, 12, 235)),
                            BorderColor(CREAM),
                            BorderRadius::all(Val::Px(6. * k)),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new("可融合★2"),
                                TextFont { font: art.font.clone(), font_size: (11. * k).max(6.5), ..default() },
                                TextColor(CREAM),
                            ));
                        });
                    }
                }

                // Special tile micro-badges drawn AFTER plants so labels stay readable
                for r in 0..GARDEN_ROWS {
                    for c in 0..GARDEN_COLS {
                        spawn_special_tile_badges(p, art, g.tile_at(r, c), r, c, k);
                    }
                }

                // Hover cell & Fusion Preview card
                if g.screen == GardenScreen::Battle && !g.paused && !g.over {
                    if let Some((hr, hc)) = g.hover {
                        let hx = LAWN_X + hc as f32 * CELL_W;
                        let hy = LAWN_Y + hr as f32 * CELL_H;
                        let fusion_hit = g.plants.iter().find(|pl| pl.row == hr && pl.col == hc).and_then(|pl| fusion_recipe(pl, g.selected));
                        let border_col = if g.plant_food_armed {
                            EMERALD
                        } else if fusion_hit.is_some() {
                            ICE
                        } else {
                            Color::srgba(1., 1., 1., 0.65)
                        };
                        rounded_box(p, hx + 2., hy + 2., CELL_W - 4., CELL_H - 4., k, border_col.with_alpha(0.14), border_col, 3.5, 10.);
                        if let Some((fu, _, fname)) = fusion_hit {
                            let px = (hx + CELL_W + 6.).min(SCENE_W - 350.);
                            rounded_box(p, px, hy - 8., 336., 76., k, Color::srgba_u8(10, 26, 48, 242), ICE, 3., 12.);
                            spawn_badge(p, art, px + 54., hy + 18., 86., "同格融合", Color::srgb_u8(22, 168, 128), Color::WHITE, k);
                            txt_at(p, art, format!("→ {fname}"), px + 104., hy + 4., 224., 28., 17., k, GOLD, JustifyText::Left);
                            txt_at(p, art, fu.desc(), px + 14., hy + 38., 308., 28., 15., k, Color::srgb_u8(214, 242, 255), JustifyText::Left);
                        }
                    }
                }

                // Shots (peas / frost / butter)
                for shot in &g.shots {
                    let pt = lawn_point(Vec2::new(shot.x, shot.row as f32 + 0.5));
                    if shot.boosted {
                        rounded_box(p, pt.x - 18., pt.y - 24., 36., 36., k, ICE.with_alpha(0.28), Color::NONE, 0., 18.);
                    }
                    match shot.kind {
                        GardenShotKind::Frost => spawn_prop_rect(p, art, Rect::new(1713., 229., 2087., 565.), pt.x, pt.y - 6., 30., k),
                        GardenShotKind::Butter => {
                            p.spawn((area(pt.x - 16., pt.y - 24., 32., 26., k), ImageNode::new(art.garden_v2.butter.clone())));
                        }
                        GardenShotKind::Kernel => {
                            rounded_box(p, pt.x - 8., pt.y - 16., 16., 16., k, GOLD, INK, 2., 8.);
                        }
                        GardenShotKind::Pea => spawn_prop_rect(p, art, Rect::new(1206., 251., 1528., 568.), pt.x, pt.y - 6., 28., k),
                    }
                }

                // Moonlit Night Tombstones
                for tomb in &g.tombstones {
                    let (cx, cy) = cell_rect(tomb.row, tomb.col);
                    let warning = tomb.ambush_in <= 4.0;
                    if warning {
                        rounded_box(p, cx - 50., cy - 50., 100., 100., k, PURPLE.with_alpha(0.32), PURPLE, 2.5, 50.);
                    }
                    let tint = if tomb.flash > 0. {
                        Color::srgb(1.0, 0.85, 0.85)
                    } else {
                        Color::WHITE
                    };
                    p.spawn((
                        area(cx - 44., cy - 44., 88., 88., k),
                        ImageNode::new(art.garden_v2.tombstone.clone()).with_color(tint),
                    ));
                    spawn_hp_bar(p, cx, cy - 48., 64., tomb.hp / tomb.max_hp.max(1.), PURPLE, k);
                    let by = if tomb.row == 4 { cy + 18. } else { cy + 42. };
                    if warning {
                        spawn_badge(p, art, cx, by, 76., format!("伏击 {:.0}s", tomb.ambush_in.max(1.).ceil()), Color::srgb_u8(116, 48, 178), CREAM, k);
                    } else {
                        spawn_badge(p, art, cx, by, 98., "石碑 +50阳光", Color::srgba_u8(40, 34, 58, 232), CREAM, k);
                    }
                }

                // Enemies + smooth Chapter 2 true fog
                if ch == GardenChapter::SunsetFog && g.screen == GardenScreen::Battle {
                    // 1) Visible left-side enemies (x < 5.0)
                    for en in &g.enemies {
                        if en.x < 5.0 {
                            spawn_single_enemy(p, art, en, &g.boss_banner, k);
                        }
                    }
                    // 2) Smooth gradient fog bank (ZERO vertical stripes!)
                    let fog_x = LAWN_X + 4.55 * CELL_W;
                    p.spawn((
                        area(fog_x, LAWN_Y, SCENE_W - fog_x, LAWN_H, k),
                        ImageNode::new(art.garden_v2.fog_bank.clone()),
                    ));
                    // 3) Fogged enemies peeking with crimson eyes
                    for en in &g.enemies {
                        if en.x >= 5.0 && g.is_in_fog(en.row, en.x) {
                            spawn_fogged_enemy(p, art, en, k);
                        }
                    }
                    // 4) Circular Fog Clear rings + revealed enemies ON TOP
                    for fc in &g.fog_clears {
                        let c_pt = lawn_point(fc.center);
                        let r_px = fc.radius * CELL_W;
                        rounded_box(
                            p,
                            c_pt.x - r_px,
                            c_pt.y - r_px,
                            r_px * 2.,
                            r_px * 2.,
                            k,
                            Color::srgba_u8(116, 178, 108, 72),
                            ICE.with_alpha(0.92),
                            3.,
                            r_px,
                        );
                        let badge_y = (c_pt.y - r_px + 2.).max(LAWN_Y + 18.);
                        spawn_badge(p, art, c_pt.x, badge_y, 126., format!("清雾视野 {:.1}s", fc.remaining), Color::srgba_u8(14, 62, 92, 238), CREAM, k);
                    }
                    for en in &g.enemies {
                        if en.x >= 5.0 && !g.is_in_fog(en.row, en.x) {
                            spawn_single_enemy(p, art, en, &g.boss_banner, k);
                        }
                    }
                } else {
                    for en in &g.enemies {
                        spawn_single_enemy(p, art, en, &g.boss_banner, k);
                    }
                }

                // Chain lightning arcs
                for arc in &g.arcs {
                    for w in arc.points.windows(2) {
                        spawn_arc_line(p, lawn_point(w[0]), lawn_point(w[1]), arc.frost, k);
                    }
                }

                // Boss Heavy Slam target overlays + countdown badges ON TOP of plants
                if g.boss_slam_timer > 0. {
                    for &(tr, tc) in &g.boss_slam_targets {
                        let (cx, cy) = cell_rect(tr, tc);
                        p.spawn((
                            area(cx - CELL_W * 0.46, cy - CELL_H * 0.46, CELL_W * 0.92, CELL_H * 0.92, k),
                            ImageNode::new(art.garden_v2.slam_target.clone()),
                        ));
                        spawn_badge(p, art, cx, cy - 42., 92., format!("震地 {:.1}s!", g.boss_slam_timer), Color::srgb_u8(198, 28, 38), CREAM, k);
                    }
                }

                // Effects (Boom / Chili / ButterRain)
                for ef in &g.effects {
                    let pt = lawn_point(ef.pos);
                    match ef.kind {
                        GardenEffectKind::Boom => {
                            p.spawn((area(pt.x - 120., pt.y - 120., 240., 240., k), ImageNode::new(art.garden_v2.boom.clone())));
                        }
                        GardenEffectKind::Chili => {
                            p.spawn((area(LAWN_X, pt.y - CELL_H * 0.45, LAWN_W, CELL_H * 0.9, k), BackgroundColor(Color::srgba_u8(255, 86, 28, 175))));
                        }
                        GardenEffectKind::ButterRain => {
                            for (bx, by) in [(610., 230.), (760., 185.), (930., 270.), (1080., 210.), (840., 390.), (1010., 500.)] {
                                p.spawn((area(bx - 16., by - 12., 32., 24., k), ImageNode::new(art.garden_v2.butter.clone())));
                            }
                        }
                        _ => {}
                    }
                }

                // Collectible Suns
                for sun in &g.suns {
                    let pt = lawn_point(sun.pos);
                    spawn_prop_rect(p, art, Rect::new(76., 137., 522., 584.), pt.x, pt.y, 58., k);
                }

                // Floating popups
                for pop in &g.popups {
                    let pt = lawn_point(pop.pos);
                    let w = (pop.text.chars().count() as f32 * 16. + 28.).max(122.);
                    spawn_badge(
                        p,
                        art,
                        pt.x,
                        pt.y,
                        w,
                        pop.text.clone(),
                        if pop.gold { Color::srgb_u8(202, 134, 18) } else { Color::srgb_u8(18, 138, 92) },
                        Color::WHITE,
                        k,
                    );
                }

                // Real Top Boss HP Bar or Chapter 2 Fog Alert Banner
                if g.screen == GardenScreen::Battle {
                    if let Some(boss) = g.active_boss() {
                        spawn_boss_top_bar(p, g, boss, art, k);
                    } else if ch == GardenChapter::SunsetFog {
                        rounded_box(p, 504., 116., 560., 40., k, Color::srgba_u8(62, 24, 46, 238), Color::srgba_u8(242, 186, 138, 220), 2.5, 14.);
                        txt_at(p, art, "第二章 · 真浓雾遮挡右半场 · 闪电 / 辣椒 / 樱桃可清雾", 504., 116., 560., 40., 16.5, k, CREAM, JustifyText::Center);
                    }
                }

                // Bottom-center Dynamic Event / Boss Interrupt Hint Pill
                if g.screen == GardenScreen::Battle {
                    if g.active_boss().is_some() {
                        rounded_box(p, 534., 676., 500., 34., k, Color::srgba_u8(18, 42, 74, 240), ICE, 2., 11.);
                        txt_at(p, art, "提示：震地前用「玉米黄油 / 冰霜能量豆」可打断 Boss 招式！", 534., 676., 500., 34., 13.8, k, CREAM, JustifyText::Center);
                    } else if g.sunstorm_timer > 0. {
                        rounded_box(p, 550., 676., 468., 34., k, Color::srgba_u8(62, 38, 14, 240), GOLD, 2., 11.);
                        txt_at(p, art, format!("阳光暴雨来袭 · 全场额外掉落 +75 阳光 (剩余 {:.0}s)", g.sunstorm_timer.ceil()), 550., 676., 468., 34., 13.8, k, GOLD, JustifyText::Center);
                    }
                }

                // Top 8-Slot Carved-Wood Seed Bar (shown on Battle & Loadout)
                spawn_top_bar_8(p, g, art, k);

                // Bottom-left Energy Leaf Pod (3 slots) & Quick Prep buttons
                if g.screen == GardenScreen::Battle {
                    p.spawn((
                        Button,
                        Action::GardenTogglePlantFood,
                        Node {
                            border: UiRect::all(Val::Px(3. * k)),
                            align_items: AlignItems::Center,
                            padding: UiRect::horizontal(Val::Px(14. * k)),
                            column_gap: Val::Px(10. * k),
                            ..area(18., 654., 274., 56., k)
                        },
                        BackgroundColor(if g.plant_food_armed { Color::srgb_u8(18, 66, 40) } else { Color::srgb_u8(54, 34, 16) }),
                        BorderColor(if g.plant_food_armed { EMERALD } else { Color::srgb_u8(138, 212, 82) }),
                        BorderRadius::all(Val::Px(16. * k)),
                    ))
                    .with_children(|pod| {
                        pod.spawn((Text::new(format!("能量豆 {}/3", g.energy_leaves)), TextFont { font: art.font.clone(), font_size: (18. * k).max(9.), ..default() }, TextColor(Color::srgb_u8(228, 255, 218))));
                        for i in 0..3u8 {
                            pod.spawn((
                                Node {
                                    width: Val::Px(34. * k),
                                    height: Val::Px(34. * k),
                                    border: UiRect::all(Val::Px(2. * k)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BackgroundColor(if i < g.energy_leaves { Color::srgb_u8(18, 86, 52) } else { Color::srgba_u8(12, 34, 22, 220) }),
                                BorderColor(if i < g.energy_leaves { EMERALD } else { Color::srgba_u8(160, 200, 175, 110) }),
                                BorderRadius::all(Val::Px(17. * k)),
                            ))
                            .with_children(|slot| {
                                if i < g.energy_leaves {
                                    slot.spawn((Node { width: Val::Px(24. * k), height: Val::Px(24. * k), ..default() }, ImageNode::new(art.garden_v2.leaf.clone())));
                                }
                            });
                        }
                    });

                    if g.ready {
                        p.spawn((
                            Button,
                            Action::GardenOpenLoadout,
                            Node {
                                border: UiRect::all(Val::Px(3. * k)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..area(306., 654., 160., 56., k)
                            },
                            BackgroundColor(Color::srgb_u8(62, 108, 168)),
                            BorderColor(ICE),
                            BorderRadius::all(Val::Px(14. * k)),
                        ))
                        .with_children(|b| { b.spawn((Text::new("配卡 10选8"), TextFont { font: art.font.clone(), font_size: (18. * k).max(9.), ..default() }, TextColor(CREAM))); });

                        p.spawn((
                            Button,
                            Action::GardenStart,
                            Node {
                                border: UiRect::all(Val::Px(4. * k)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..area(1290., 646., 254., 64., k)
                            },
                            BackgroundColor(Color::srgb_u8(54, 178, 48)),
                            BorderColor(LIME),
                            BorderRadius::all(Val::Px(16. * k)),
                        ))
                        .with_children(|b| { b.spawn((Text::new("开始守卫!"), TextFont { font: art.font.clone(), font_size: (25. * k).max(11.), ..default() }, TextColor(Color::WHITE))); });
                    }
                }

                // Overlay screens
                match g.screen {
                    GardenScreen::Chapters => spawn_chapters_screen(p, g, art, k),
                    GardenScreen::Loadout => spawn_loadout_screen(p, g, art, k),
                    GardenScreen::Battle if (g.over || g.won || g.paused) && !g.demo_frozen => {
                        rounded_box(p, 0., 0., SCENE_W, SCENE_H, k, Color::srgba_u8(16, 12, 8, 175), Color::NONE, 0., 0.);
                        rounded_box(p, 520., 164., 528., 400., k, Color::srgb_u8(76, 44, 18), if g.won { LIME } else { GOLD }, 4., 22.);
                        txt_at(p, art, if g.won { "守卫胜利!" } else if g.over { "防线失守" } else { "战斗暂停" }, 520., 208., 528., 52., 34., k, if g.won { LIME } else { GOLD }, JustifyText::Center);
                        txt_at(p, art, format!("当前关卡：第 {}/{} 关 · 得分 {}", g.stage, GARDEN_TOTAL_STAGES, g.score), 520., 274., 528., 34., 20., k, CREAM, JustifyText::Center);
                        if g.won {
                            p.spawn((
                                Button,
                                Action::GardenNext,
                                Node { border: UiRect::all(Val::Px(3. * k)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..area(614., 336., 340., 60., k) },
                                BackgroundColor(Color::srgb_u8(54, 178, 48)),
                                BorderColor(LIME),
                                BorderRadius::all(Val::Px(14. * k)),
                            )).with_children(|b| { b.spawn((Text::new("下一关"), TextFont { font: art.font.clone(), font_size: (24. * k).max(10.), ..default() }, TextColor(Color::WHITE))); });
                        } else if g.paused {
                            p.spawn((
                                Button,
                                Action::GardenPause,
                                Node { border: UiRect::all(Val::Px(3. * k)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..area(614., 336., 340., 60., k) },
                                BackgroundColor(Color::srgb_u8(54, 178, 48)),
                                BorderColor(LIME),
                                BorderRadius::all(Val::Px(14. * k)),
                            )).with_children(|b| { b.spawn((Text::new("继续战斗"), TextFont { font: art.font.clone(), font_size: (24. * k).max(10.), ..default() }, TextColor(Color::WHITE))); });
                        }
                        p.spawn((
                            Button,
                            Action::GardenReset,
                            Node { border: UiRect::all(Val::Px(3. * k)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..area(614., 414., 162., 54., k) },
                            BackgroundColor(Color::srgb_u8(168, 92, 24)),
                            BorderColor(GOLD),
                            BorderRadius::all(Val::Px(12. * k)),
                        )).with_children(|b| { b.spawn((Text::new("重新开始"), TextFont { font: art.font.clone(), font_size: (19. * k).max(9.), ..default() }, TextColor(CREAM))); });
                        p.spawn((
                            Button,
                            Action::GardenOpenChapters,
                            Node { border: UiRect::all(Val::Px(3. * k)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..area(792., 414., 162., 54., k) },
                            BackgroundColor(Color::srgb_u8(62, 108, 168)),
                            BorderColor(ICE),
                            BorderRadius::all(Val::Px(12. * k)),
                        )).with_children(|b| { b.spawn((Text::new("18关地图"), TextFont { font: art.font.clone(), font_size: (19. * k).max(9.), ..default() }, TextColor(CREAM))); });
                        p.spawn((
                            Button,
                            Action::Library,
                            Node { border: UiRect::all(Val::Px(3. * k)), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..area(614., 484., 340., 52., k) },
                            BackgroundColor(Color::srgb_u8(94, 72, 54)),
                            BorderColor(Color::srgb_u8(210, 184, 144)),
                            BorderRadius::all(Val::Px(12. * k)),
                        )).with_children(|b| { b.spawn((Text::new("返回游戏库"), TextFont { font: art.font.clone(), font_size: (19. * k).max(9.), ..default() }, TextColor(CREAM))); });
                    }
                    _ => {}
                }
            });
        });
}
