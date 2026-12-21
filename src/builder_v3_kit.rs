//! Shared Nintendo-Switch-style warm sunlit cream & honey-oak HUD primitives
//! and v3 builder sprite handles used across CloudBridge, Island, Restaurant, and FreeBuild 2.0.

use super::builder_redesign::{bn, centered};
use super::*;

pub(super) struct BuilderV3Art {
    pub ico_coin: Handle<Image>,
    pub ico_gem: Handle<Image>,
    pub ico_star_on: Handle<Image>,
    pub ico_star_off: Handle<Image>,
    pub ico_camera: Handle<Image>,
    pub ico_plate: Handle<Image>,
    pub slot_normal: Handle<Image>,
    pub slot_wind: Handle<Image>,
    pub wind_ribbons: Handle<Image>,
    pub furn_dessert: Handle<Image>,
    pub furn_stove: Handle<Image>,
    pub furn_fountain: Handle<Image>,
    pub furn_lamp: Handle<Image>,
    pub fb_windmill_tower: Handle<Image>,
    pub fb_windmill_sails: Handle<Image>,
    pub fb_windmill_ico: Handle<Image>,
    pub fb_windmill_holo: Handle<Image>,
    pub fb_balloon: Handle<Image>,
    pub fb_pond_waterfall: Handle<Image>,
    pub fb_waterfall_ico: Handle<Image>,
    pub fb_rainbow_arc: Handle<Image>,
    pub fb_fireflies_ico: Handle<Image>,
    pub fb_moon: Handle<Image>,
    pub fb_glow_warm: Handle<Image>,
    pub vfx_heart: Handle<Image>,
    pub vfx_petal: Handle<Image>,
    pub vfx_sparkle: Handle<Image>,
    pub vfx_smoke: Handle<Image>,
    pub vfx_firework: Handle<Image>,
    // Shared high-res existing assets for FreeBuild 2.0 & Restaurant
    pub sky_sunset: Handle<Image>,
    pub sky_cloud: Handle<Image>,
    pub freebuild_island: Handle<Image>,
    pub house_red1: Handle<Image>,
    pub house_red2: Handle<Image>,
    pub house_blue3: Handle<Image>,
    pub treehouse: Handle<Image>,
    pub flower_arch: Handle<Image>,
    pub wildflowers: Handle<Image>,
    pub boulder: Handle<Image>,
    pub scenery_sheet: Handle<Image>,
    pub materials_sheet: Handle<Image>,
}

pub(super) fn load_builder_v3_art(assets: &AssetServer) -> BuilderV3Art {
    let load = |rel: &str| {
        assets.load_with_settings(
            image_asset_path(rel),
            |s: &mut bevy::image::ImageLoaderSettings| {
                s.sampler = bevy::image::ImageSampler::linear();
            },
        )
    };
    BuilderV3Art {
        ico_coin: load("builders/v3/ico_coin.png"),
        ico_gem: load("builders/v3/ico_gem.png"),
        ico_star_on: load("builders/v3/ico_star_on.png"),
        ico_star_off: load("builders/v3/ico_star_off.png"),
        ico_camera: load("builders/v3/ico_camera.png"),
        ico_plate: load("builders/v3/ico_plate.png"),
        slot_normal: load("builders/v3/slot_normal.png"),
        slot_wind: load("builders/v3/slot_wind.png"),
        wind_ribbons: load("builders/v3/wind_ribbons.png"),
        furn_dessert: load("builders/v3/furn_dessert.png"),
        furn_stove: load("builders/v3/furn_stove.png"),
        furn_fountain: load("builders/v3/furn_fountain.png"),
        furn_lamp: load("builders/v3/furn_lamp.png"),
        fb_windmill_tower: load("builders/v3/fb_windmill_tower.png"),
        fb_windmill_sails: load("builders/v3/fb_windmill_sails.png"),
        fb_windmill_ico: load("builders/v3/fb_windmill_ico.png"),
        fb_windmill_holo: load("builders/v3/fb_windmill_holo.png"),
        fb_balloon: load("builders/v3/fb_balloon.png"),
        fb_pond_waterfall: load("builders/v3/fb_pond_waterfall.png"),
        fb_waterfall_ico: load("builders/v3/fb_waterfall_ico.png"),
        fb_rainbow_arc: load("builders/v3/fb_rainbow_arc.png"),
        fb_fireflies_ico: load("builders/v3/fb_fireflies_ico.png"),
        fb_moon: load("builders/v3/fb_moon.png"),
        fb_glow_warm: load("builders/v3/fb_glow_warm.png"),
        vfx_heart: load("builders/v3/vfx_heart.png"),
        vfx_petal: load("builders/v3/vfx_petal.png"),
        vfx_sparkle: load("builders/v3/vfx_sparkle.png"),
        vfx_smoke: load("builders/v3/vfx_smoke.png"),
        vfx_firework: load("builders/v3/vfx_firework.png"),
        sky_sunset: load("builders/island-sky-v4.png"),
        sky_cloud: load("builders/cloud-bridge-sky-v1.png"),
        freebuild_island: load("builders/island-free-build-v1.png"),
        house_red1: load("fortune/richman4/house_0_lv1.png"),
        house_red2: load("fortune/richman4/house_0_lv2.png"),
        house_blue3: load("fortune/richman4/house_1_lv3.png"),
        treehouse: load("rabbit_3d/prop-treehouse.png"),
        flower_arch: load("rabbit_3d/prop-flower-arch.png"),
        wildflowers: load("rabbit_3d/prop-wildflowers.png"),
        boulder: load("rabbit_3d/prop-boulder-moss.png"),
        scenery_sheet: load("builders/redesign-v1/scenery.png"),
        materials_sheet: load("builders/island-materials-v2.png"),
    }
}

// Warm Switch sunlit palette
pub(super) const V3_INK: Color = Color::srgb(0.29, 0.18, 0.08);
pub(super) const V3_INK_SOFT: Color = Color::srgb(0.47, 0.31, 0.16);
pub(super) const V3_CREAM: Color = Color::srgba(0.996, 0.980, 0.941, 0.96);
pub(super) const V3_CREAM_CARD: Color = Color::srgb(0.985, 0.953, 0.892);
pub(super) const V3_CREAM_BORDER: Color = Color::srgb(0.84, 0.68, 0.44);
pub(super) const V3_CREAM_LIP: Color = Color::srgb(0.70, 0.50, 0.25);
pub(super) const V3_WOOD: Color = Color::srgb(0.85, 0.56, 0.22);
pub(super) const V3_WOOD_BORDER: Color = Color::srgb(0.99, 0.87, 0.64);
pub(super) const V3_WOOD_LIP: Color = Color::srgb(0.57, 0.33, 0.09);
pub(super) const V3_AMBER_FILL: Color = Color::srgb(1.0, 0.92, 0.66);
pub(super) const V3_AMBER_BORDER: Color = Color::srgb(0.90, 0.55, 0.07);
pub(super) const V3_AMBER_LIP: Color = Color::srgb(0.72, 0.41, 0.03);
pub(super) const V3_EMERALD: Color = Color::srgb(0.20, 0.72, 0.34);
pub(super) const V3_EMERALD_BORDER: Color = Color::srgb(0.84, 0.99, 0.87);
pub(super) const V3_EMERALD_LIP: Color = Color::srgb(0.08, 0.43, 0.17);
pub(super) const V3_GREEN_SOFT: Color = Color::srgb(0.84, 0.97, 0.87);
pub(super) const V3_GREEN_BORDER: Color = Color::srgb(0.22, 0.68, 0.34);
pub(super) const V3_BLUE_HELP: Color = Color::srgb(0.22, 0.58, 0.94);
pub(super) const V3_BLUE_BORDER: Color = Color::srgb(0.83, 0.93, 1.0);
pub(super) const V3_BLUE_LIP: Color = Color::srgb(0.10, 0.36, 0.68);
pub(super) const V3_DANGER_FILL: Color = Color::srgb(0.99, 0.89, 0.87);
pub(super) const V3_DANGER_BORDER: Color = Color::srgb(0.86, 0.52, 0.48);
pub(super) const V3_DANGER_INK: Color = Color::srgb(0.55, 0.16, 0.12);

/// Tactile 3D rounded box with subtle bottom lip shadow (non-interactive shell).
pub(super) fn v3_panel(
    p: &mut ChildSpawnerCommands,
    r: [f32; 4],
    fill: Color,
    border: Color,
    lip: Color,
    radius: f32,
    k: f32,
) {
    // Bottom 3D tactile lip
    p.spawn((
        bn(r[0], r[1] + 3.5, r[2], r[3], k),
        BackgroundColor(lip),
        BorderRadius::all(Val::Px(radius * k)),
    ));
    p.spawn((
        WorldInputBlocker,
        bn(r[0], r[1], r[2], r[3], k),
        BackgroundColor(fill),
        BorderColor(border),
        BorderRadius::all(Val::Px(radius * k)),
    ))
    .entry::<Node>()
    .and_modify(move |mut n| {
        n.border = UiRect::all(Val::Px((2.2 * k).max(1.2)));
    });
}

/// Tactile 3D interactive capsule/card button with bottom lip.
pub(super) fn v3_button(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    r: [f32; 4],
    label: impl Into<String>,
    size: f32,
    fg: Color,
    fill: Color,
    border: Color,
    lip: Color,
    radius: f32,
    action: Action,
    k: f32,
) {
    let text_str = label.into();
    p.spawn((
        bn(r[0], r[1] + 3.2, r[2], r[3], k),
        BackgroundColor(lip),
        BorderRadius::all(Val::Px(radius * k)),
    ));
    p.spawn((
        Button,
        ButtonTone(fill),
        action,
        bn(r[0], r[1], r[2], r[3], k),
        BackgroundColor(fill),
        BorderColor(border),
        BorderRadius::all(Val::Px(radius * k)),
    ))
    .entry::<Node>()
    .and_modify(move |mut n| {
        n.border = UiRect::all(Val::Px((2.2 * k).max(1.2)));
    });
    if !text_str.is_empty() {
        centered(p, art, text_str, r, size, fg, k);
    }
}

/// Warm sunlit wood title badge with leading icon.
pub(super) fn v3_wood_badge(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    r: [f32; 4],
    icon: Handle<Image>,
    icon_rect: Option<Rect>,
    title: &str,
    k: f32,
) {
    v3_panel(p, r, V3_WOOD, V3_WOOD_BORDER, V3_WOOD_LIP, r[3] * 0.5, k);
    let ico_s = (r[3] * 0.56).min(28.);
    p.spawn((
        bn(
            r[0] + 12.,
            r[1] + (r[3] - ico_s) * 0.5,
            ico_s,
            ico_s,
            k,
        ),
        ImageNode {
            image: icon,
            rect: icon_rect,
            ..default()
        },
    ));
    centered(
        p,
        art,
        title,
        [r[0] + 16. + ico_s, r[1], r[2] - 24. - ico_s, r[3]],
        19.,
        Color::srgb(1., 0.99, 0.95),
        k,
    );
}

/// Back circular button (`←`) in top-left.
pub(super) fn v3_back_button(p: &mut ChildSpawnerCommands, art: &Art, r: [f32; 4], k: f32) {
    v3_button(
        p,
        art,
        r,
        "←",
        24.,
        V3_INK,
        V3_CREAM,
        V3_CREAM_BORDER,
        V3_CREAM_LIP,
        r[3] * 0.5,
        Action::Library,
        k,
    );
}

/// Blue circular help button (`?`) in top-right.
pub(super) fn v3_help_button(p: &mut ChildSpawnerCommands, art: &Art, r: [f32; 4], k: f32) {
    v3_button(
        p,
        art,
        r,
        "?",
        22.,
        Color::WHITE,
        V3_BLUE_HELP,
        V3_BLUE_BORDER,
        V3_BLUE_LIP,
        r[3] * 0.5,
        Action::Help,
        k,
    );
}

/// Glossy emerald primary CTA button (`▶ 出发过桥`, `▶ 运行程序`, `开门营业`, `漫游欣赏`).
pub(super) fn v3_hero_green(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    r: [f32; 4],
    label: impl Into<String>,
    size: f32,
    action: Action,
    k: f32,
) {
    v3_button(
        p,
        art,
        r,
        label,
        size,
        Color::WHITE,
        V3_EMERALD,
        V3_EMERALD_BORDER,
        V3_EMERALD_LIP,
        18.,
        action,
        k,
    );
}

/// Star strip using crisp PNG star icons.
pub(super) fn v3_star_strip(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    x: f32,
    y: f32,
    size: f32,
    gap: f32,
    earned: u8,
    k: f32,
) {
    for i in 0..3u8 {
        p.spawn((
            bn(x + i as f32 * (size + gap), y, size, size, k),
            ImageNode::new(if earned > i {
                art.v3.ico_star_on.clone()
            } else {
                art.v3.ico_star_off.clone()
            }),
        ));
    }
}

/// Floating subtle cream hint bar (1 line) above the bottom dock.
pub(super) fn v3_toast_pill(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    r: [f32; 4],
    msg: impl Into<String>,
    size: f32,
    k: f32,
) {
    p.spawn((
        bn(r[0], r[1], r[2], r[3], k),
        BackgroundColor(Color::srgba(1.0, 0.985, 0.945, 0.92)),
        BorderColor(Color::srgba(0.84, 0.68, 0.44, 0.90)),
        BorderRadius::all(Val::Px(r[3] * 0.5 * k)),
    ))
    .entry::<Node>()
    .and_modify(move |mut n| {
        n.border = UiRect::all(Val::Px((1.6 * k).max(1.0)));
    });
    centered(p, art, msg, r, size, Color::srgb(0.41, 0.27, 0.12), k);
}
