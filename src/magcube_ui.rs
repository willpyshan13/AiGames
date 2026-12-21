//! Bevy 3D renderer, raycast input, pinch/wheel/+/- zoom, and frosted-glass HUD
//! for 「磁力方块 3D 玩具工坊」 (Bridge, Island, Blueprint, Sandbox).

use crate::magcube_game::{
    MagCubeMode, MagCubeState, MagMat, SandboxTab, SkyMood, BRIDGE_LEVEL_COUNT,
    BLUEPRINT_MODEL_COUNT, SANDBOX_TEMPLATE_COUNT,
};
use super::*;
use bevy::render::render_asset::RenderAssetUsages;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MagCubeAction {
    SelectMat(MagMat),
    SetPlaceMode,
    ToggleRemove,
    ToggleFlip,
    Undo,
    ResetStage,
    RunBridge,
    PulseMagnet,
    ToggleExplode,
    ToggleAutoDemo,
    SelectLayer(Option<i32>),
    SetSky(SkyMood),
    SelectTab(SandboxTab),
    NextModelOrTemplate,
    SelectStage(usize),
    NextStage,
    ZoomIn,
    ZoomOut,
    ResetView,
}

#[derive(Component)]
pub(super) struct MagCube3d;

#[derive(Component)]
pub(super) struct MagCubeBlockTag;

#[derive(Component)]
pub(super) struct MagCubeTransient;

#[derive(Resource)]
pub(super) struct MagCubeAssets {
    pub cube_mesh: Handle<Mesh>,
    pub ghost_mesh: Handle<Mesh>,
    pub unit_mesh: Handle<Mesh>,
    pub ring_mesh: Handle<Mesh>,
    pub materials: HashMap<MagMat, Handle<StandardMaterial>>,
    pub ghost_cyan: Handle<StandardMaterial>,
    pub ghost_orange: Handle<StandardMaterial>,
    pub ghost_pink: Handle<StandardMaterial>,
    pub hover_mat: Handle<StandardMaterial>,
    pub robot_gold: Handle<StandardMaterial>,
    pub robot_blue: Handle<StandardMaterial>,
    pub robot_visor: Handle<StandardMaterial>,
    pub robot_cyan: Handle<StandardMaterial>,
    pub robot_red: Handle<StandardMaterial>,
    pub robot_iron: Handle<StandardMaterial>,
    pub cat_cream: Handle<StandardMaterial>,
    pub cat_coral: Handle<StandardMaterial>,
    pub cat_dark: Handle<StandardMaterial>,
    pub star_mat: Handle<StandardMaterial>,
    pub crystal_mat: Handle<StandardMaterial>,
    pub wind_mat: Handle<StandardMaterial>,
    pub sky_bridge: Handle<Image>,
    pub sky_island: Handle<Image>,
    pub sky_blueprint: Handle<Image>,
    pub sky_day: Handle<Image>,
    pub sky_sunset: Handle<Image>,
    pub sky_night: Handle<Image>,
}

#[derive(Resource, Default)]
pub(super) struct MagCubePointer {
    pub active_touch: Option<u64>,
    pub pinch_dist: Option<f32>,
    pub start: Option<Vec2>,
    pub last: Vec2,
    pub moved: bool,
    pub blocked_start: bool,
}

pub(super) fn is_magcube_mode(mode: GameMode) -> bool {
    matches!(
        mode,
        GameMode::CloudBridge | GameMode::Island | GameMode::CrystalGarden | GameMode::FreeBuild
    )
}

pub(super) fn magcube_mode_of(mode: GameMode) -> Option<MagCubeMode> {
    match mode {
        GameMode::CloudBridge => Some(MagCubeMode::Bridge),
        GameMode::Island => Some(MagCubeMode::Island),
        GameMode::CrystalGarden => Some(MagCubeMode::Blueprint),
        GameMode::FreeBuild => Some(MagCubeMode::Sandbox),
        _ => None,
    }
}

pub(super) fn setup_magcube_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let mut mat_map = HashMap::new();
    for m in MagMat::ALL {
        let img = images.add(build_voxel_texture(m));
        let alpha_mode = if m.is_translucent() {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        };
        let base_color = match m {
            MagMat::Glass => Color::srgba(1.0, 1.0, 1.0, 0.58),
            MagMat::Water => Color::srgba(1.0, 1.0, 1.0, 0.72),
            _ => Color::WHITE,
        };
        let emissive = match m {
            MagMat::Lamp => LinearRgba::new(2.2, 1.75, 0.65, 1.0),
            MagMat::SwitchOn => LinearRgba::new(0.25, 1.4, 0.85, 1.0),
            MagMat::Diamond => LinearRgba::new(0.10, 0.36, 0.44, 1.0),
            _ => LinearRgba::BLACK,
        };
        let handle = materials.add(StandardMaterial {
            base_color,
            base_color_texture: Some(img),
            perceptual_roughness: if m.is_translucent() || m.pole().is_some() {
                0.22
            } else {
                0.62
            },
            metallic: if matches!(m, MagMat::MagnetIron | MagMat::Gold) {
                0.42
            } else {
                0.04
            },
            alpha_mode,
            emissive,
            ..default()
        });
        mat_map.insert(m, handle);
    }

    let assets = MagCubeAssets {
        cube_mesh: meshes.add(Cuboid::new(0.955, 0.955, 0.955)),
        ghost_mesh: meshes.add(Cuboid::new(0.92, 0.92, 0.92)),
        unit_mesh: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        ring_mesh: meshes.add(Torus::new(0.50, 0.58)),
        materials: mat_map,
        ghost_cyan: materials.add(StandardMaterial {
            base_color: Color::srgba(0.26, 0.90, 1.0, 0.36),
            emissive: LinearRgba::new(0.24, 1.1, 1.35, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        ghost_orange: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.62, 0.22, 0.40),
            emissive: LinearRgba::new(1.3, 0.68, 0.14, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        ghost_pink: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.48, 0.72, 0.38),
            emissive: LinearRgba::new(1.2, 0.36, 0.72, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        hover_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 1.0, 1.0, 0.34),
            emissive: LinearRgba::new(0.9, 1.0, 1.0, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        robot_gold: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.26),
            perceptual_roughness: 0.35,
            ..default()
        }),
        robot_blue: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.56, 0.96),
            perceptual_roughness: 0.35,
            ..default()
        }),
        robot_visor: materials.add(StandardMaterial {
            base_color: Color::srgb(0.11, 0.15, 0.24),
            perceptual_roughness: 0.2,
            ..default()
        }),
        robot_cyan: materials.add(StandardMaterial {
            base_color: Color::srgb(0.36, 0.95, 1.0),
            emissive: LinearRgba::new(0.5, 2.2, 2.5, 1.0),
            unlit: true,
            ..default()
        }),
        robot_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.30, 0.31),
            perceptual_roughness: 0.35,
            ..default()
        }),
        robot_iron: materials.add(StandardMaterial {
            base_color: Color::srgb(0.78, 0.84, 0.91),
            metallic: 0.35,
            perceptual_roughness: 0.4,
            ..default()
        }),
        cat_cream: materials.add(StandardMaterial {
            base_color: Color::srgb(0.97, 0.93, 0.84),
            perceptual_roughness: 0.65,
            ..default()
        }),
        cat_coral: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.54, 0.46),
            perceptual_roughness: 0.55,
            ..default()
        }),
        cat_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.16, 0.14),
            perceptual_roughness: 0.5,
            ..default()
        }),
        star_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.86, 0.22),
            emissive: LinearRgba::new(1.8, 1.35, 0.2, 1.0),
            perceptual_roughness: 0.2,
            ..default()
        }),
        crystal_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.36, 0.92, 1.0, 0.88),
            emissive: LinearRgba::new(0.4, 1.8, 2.4, 1.0),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.15,
            ..default()
        }),
        wind_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.88, 0.97, 1.0, 0.58),
            emissive: LinearRgba::new(0.55, 0.88, 1.0, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        sky_bridge: images.add(build_gradient_backdrop(
            [64, 154, 242],
            [138, 210, 252],
            [228, 246, 255],
            false,
            true,
        )),
        sky_island: images.add(build_gradient_backdrop(
            [36, 86, 148],
            [58, 152, 198],
            [158, 224, 244],
            false,
            true,
        )),
        sky_blueprint: images.add(build_gradient_backdrop(
            [255, 236, 214],
            [255, 245, 236],
            [226, 240, 255],
            false,
            false,
        )),
        sky_day: images.add(build_gradient_backdrop(
            [74, 160, 242],
            [156, 218, 252],
            [228, 245, 255],
            false,
            true,
        )),
        sky_sunset: images.add(build_gradient_backdrop(
            [36, 46, 98],
            [132, 86, 148],
            [255, 178, 126],
            true,
            false,
        )),
        sky_night: images.add(build_gradient_backdrop(
            [14, 22, 48],
            [28, 44, 88],
            [58, 78, 132],
            true,
            false,
        )),
    };
    commands.insert_resource(assets);
    commands.init_resource::<MagCubePointer>();
}

pub(super) fn backdrop_image_for(assets: &MagCubeAssets, mc: &MagCubeState) -> Handle<Image> {
    match mc.mode {
        MagCubeMode::Bridge => assets.sky_bridge.clone(),
        MagCubeMode::Island => assets.sky_island.clone(),
        MagCubeMode::Blueprint => assets.sky_blueprint.clone(),
        MagCubeMode::Sandbox => match mc.sky_mood {
            SkyMood::Day => assets.sky_day.clone(),
            SkyMood::Sunset => assets.sky_sunset.clone(),
            SkyMood::Night => assets.sky_night.clone(),
        },
    }
}

pub(super) fn update_magcube_camera(
    mc: &MagCubeState,
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
) {
    camera.viewport = None;
    camera.clear_color = ClearColorConfig::None;
    let radius = 32.0;
    let focus = Vec3::new(mc.focus[0], mc.focus[1], mc.focus[2]);
    let horizontal = radius * mc.pitch.cos();
    *transform = Transform::from_xyz(
        focus.x + mc.yaw.sin() * horizontal,
        focus.y + radius * mc.pitch.sin(),
        focus.z + mc.yaw.cos() * horizontal,
    )
    .looking_at(focus, Vec3::Y);
    let mut ortho = OrthographicProjection::default_3d();
    ortho.scaling_mode = ScalingMode::AutoMin {
        min_width: mc.zoom,
        min_height: mc.zoom * 0.56,
    };
    *projection = Projection::Orthographic(ortho);
}

// ============================================================================
// Procedural 64x64 Tactile Pixel-Craft Magnetic Cube Textures
// ============================================================================
fn hash2(x: u32, y: u32, seed: u32) -> f32 {
    let mut h = x
        .wrapping_mul(374761393)
        .wrapping_add(y.wrapping_mul(668265263))
        .wrapping_add(seed.wrapping_mul(1442695041));
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h = h ^ (h >> 16);
    (h & 255) as f32 / 255.0
}

fn clamp_u8(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn build_voxel_texture(mat: MagMat) -> Image {
    const S: usize = 64;
    let mut data = vec![0u8; S * S * 4];
    let base = mat.swatch_rgb();
    let seed = mat as u32 + 11;

    for y in 0..S {
        for x in 0..S {
            let cx = x / 8;
            let cy = y / 8;
            let n = (hash2(cx as u32, cy as u32, seed) - 0.5) * 0.14;
            let mut r = base[0] + n;
            let mut g = base[1] + n;
            let mut b = base[2] + n;
            let mut a = 1.0f32;

            match mat {
                MagMat::Grass => {
                    // Grass emerald top feel with subtle bright flecks
                    r = 0.44 + n * 0.85;
                    g = 0.80 + n * 0.90;
                    b = 0.28 + n * 0.65;
                    if cy == 7 || cy == 6 && (cx % 2 == 0) {
                        r *= 0.92;
                        g *= 0.94;
                    }
                }
                MagMat::Plank => {
                    let seam = (y % 16 == 0) || (y % 16 == 15);
                    if seam {
                        r *= 0.72;
                        g *= 0.70;
                        b *= 0.68;
                    } else {
                        let grain = (hash2((x / 4) as u32, (y / 16) as u32, 31) - 0.5) * 0.10;
                        r += grain;
                        g += grain * 0.8;
                        b += grain * 0.5;
                    }
                }
                MagMat::OakLog => {
                    let stripe = (x % 8 == 0) || (x % 16 == 4);
                    if stripe {
                        r *= 0.76;
                        g *= 0.74;
                        b *= 0.72;
                    }
                }
                MagMat::Brick | MagMat::StoneBrick => {
                    let row = y / 16;
                    let off = if row % 2 == 1 { 16 } else { 0 };
                    let mortar = (y % 16 < 2) || ((x + off) % 32 < 2);
                    if mortar {
                        r = base[0] * 0.68;
                        g = base[1] * 0.68;
                        b = base[2] * 0.68;
                    }
                }
                MagMat::Glass => {
                    r = 0.62;
                    g = 0.90;
                    b = 1.00;
                    a = 0.56;
                    let diag = (x + y) as i32;
                    if (diag > 36 && diag < 50) || (diag > 76 && diag < 84) {
                        r = 0.98;
                        g = 1.0;
                        b = 1.0;
                        a = 0.88;
                    }
                    if x < 4 || y < 4 || x >= S - 4 || y >= S - 4 {
                        r = 0.88;
                        g = 0.97;
                        b = 1.0;
                        a = 0.95;
                    }
                }
                MagMat::Water => {
                    r = 0.28;
                    g = 0.76;
                    b = 0.97;
                    a = 0.72;
                    if (y == 16 && x > 10 && x < 48) || (y == 40 && x > 18 && x < 54) {
                        r = 0.88;
                        g = 0.98;
                        b = 1.0;
                        a = 0.90;
                    }
                }
                MagMat::Lamp => {
                    let dx = (x as f32 - 31.5).abs();
                    let dy = (y as f32 - 31.5).abs();
                    if dx > 24.0 || dy > 24.0 {
                        r = 0.88;
                        g = 0.68;
                        b = 0.28;
                    } else if dx < 14.0 && dy < 14.0 {
                        r = 1.0;
                        g = 1.0;
                        b = 0.92;
                    } else {
                        r = 1.0;
                        g = 0.94;
                        b = 0.62;
                    }
                }
                MagMat::Diamond => {
                    let is_gem = ((cx == 2 || cx == 3) && (cy == 2 || cy == 5))
                        || ((cx == 5) && (cy == 3 || cy == 4));
                    if is_gem {
                        r = 0.24;
                        g = 0.94;
                        b = 0.98;
                    } else {
                        r = 0.60 + n;
                        g = 0.65 + n;
                        b = 0.71 + n;
                    }
                }
                MagMat::Rail => {
                    if x >= 22 && x < 42 {
                        r = 0.20;
                        g = 0.25;
                        b = 0.34;
                        if x >= 29 && x < 35 {
                            r = 0.35;
                            g = 0.90;
                            b = 1.0;
                        }
                    }
                }
                MagMat::SwitchOff | MagMat::SwitchOn => {
                    let d = (x as i32 - 32).abs().max((y as i32 - 32).abs());
                    if d < 18 && d > 10 {
                        r = 0.98;
                        g = 0.98;
                        b = 1.0;
                    }
                }
                MagMat::MagnetN | MagMat::MagnetS => {
                    let border = x < 8 || y < 8 || x >= S - 8 || y >= S - 8;
                    if border {
                        r = (base[0] * 1.12).min(1.0);
                        g = (base[1] * 1.12).min(1.0);
                        b = (base[2] * 1.12).min(1.0);
                    }
                    let ring = (x == 9 || x == S - 10 || y == 9 || y == S - 10)
                        && x >= 9
                        && x <= S - 10
                        && y >= 9
                        && y <= S - 10;
                    if ring {
                        r = 0.94;
                        g = 0.97;
                        b = 1.0;
                    }
                    let glyph = if mat == MagMat::MagnetN {
                        draw_pixel_n(x, 63 - y)
                    } else {
                        draw_pixel_s(x, 63 - y)
                    };
                    if glyph {
                        r = 1.0;
                        g = 1.0;
                        b = 1.0;
                    }
                }
                MagMat::Tnt => {
                    if y >= 22 && y < 42 {
                        r = 0.97;
                        g = 0.96;
                        b = 0.94;
                        if draw_pixel_tnt(x, 63 - y) {
                            r = 0.16;
                            g = 0.12;
                            b = 0.12;
                        }
                    }
                }
                _ => {}
            }

            // Crisp chamfered toy bevel highlight (top/left) & shadow seam (bottom/right)
            if !mat.is_translucent() {
                if x < 3 || y < 3 {
                    r = (r + 0.16).min(1.0);
                    g = (g + 0.16).min(1.0);
                    b = (b + 0.16).min(1.0);
                } else if x >= S - 3 || y >= S - 3 {
                    r *= 0.72;
                    g *= 0.72;
                    b *= 0.72;
                }
                // Subtle corner magnetic stud dots!
                if mat.has_studs() {
                    for (sx, sy) in [(13i32, 13i32), (50, 13), (13, 50), (50, 50)] {
                        let d2 = (x as i32 - sx).pow(2) + (y as i32 - sy).pow(2);
                        if d2 <= 9 && d2 >= 3 {
                            r = (r + 0.18).min(1.0);
                            g = (g + 0.18).min(1.0);
                            b = (b + 0.18).min(1.0);
                        }
                    }
                }
            }

            let i = (y * S + x) * 4;
            data[i] = clamp_u8(r * 255.0);
            data[i + 1] = clamp_u8(g * 255.0);
            data[i + 2] = clamp_u8(b * 255.0);
            data[i + 3] = clamp_u8(a * 255.0);
        }
    }

    let mut image = Image::new(
        Extent3d {
            width: S as u32,
            height: S as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    image
}

fn draw_pixel_n(x: usize, y: usize) -> bool {
    if !(18..=45).contains(&y) {
        return false;
    }
    let lx = (20..=24).contains(&x);
    let rx = (39..=43).contains(&x);
    let diag = ((x as f32 - 22.0) / 19.0 - (y as f32 - 19.0) / 26.0).abs() < 0.12
        && (21..=42).contains(&x);
    lx || rx || diag
}

fn draw_pixel_s(x: usize, y: usize) -> bool {
    if !(18..=45).contains(&y) || !(21..=42).contains(&x) {
        return false;
    }
    let top = (18..=22).contains(&y);
    let mid = (29..=33).contains(&y);
    let bot = (41..=45).contains(&y);
    let upper_l = (21..=25).contains(&x) && (18..=32).contains(&y);
    let lower_r = (38..=42).contains(&x) && (30..=45).contains(&y);
    top || mid || bot || upper_l || lower_r
}

fn draw_pixel_tnt(x: usize, y: usize) -> bool {
    if !(26..=37).contains(&y) {
        return false;
    }
    let t1 = ((12..=22).contains(&x) && y <= 28) || ((16..=18).contains(&x));
    let n = ((26..=28).contains(&x))
        || ((35..=37).contains(&x))
        || (((x as i32 - 27) - ((y as i32 - 26) * 8 / 11)).abs() <= 1 && (26..=37).contains(&x));
    let t2 = ((41..=51).contains(&x) && y <= 28) || ((45..=47).contains(&x));
    t1 || n || t2
}

fn build_gradient_backdrop(
    top: [u8; 3],
    mid: [u8; 3],
    bot: [u8; 3],
    stars: bool,
    clouds: bool,
) -> Image {
    const W: usize = 256;
    const H: usize = 256;
    let mut data = vec![0u8; W * H * 4];
    for y in 0..H {
        let t = y as f32 / (H - 1) as f32;
        let (a, b, f) = if t < 0.55 {
            (top, mid, t / 0.55)
        } else {
            (mid, bot, (t - 0.55) / 0.45)
        };
        let r = a[0] as f32 + (b[0] as f32 - a[0] as f32) * f;
        let g = a[1] as f32 + (b[1] as f32 - a[1] as f32) * f;
        let bl = a[2] as f32 + (b[2] as f32 - a[2] as f32) * f;
        for x in 0..W {
            let mut cr = r;
            let mut cg = g;
            let mut cb = bl;
            if clouds && y > 136 {
                let wave = ((x as f32 * 0.055).sin() * 14.0
                    + (x as f32 * 0.13 + 1.2).cos() * 7.0)
                    + 170.0;
                if y as f32 > wave {
                    let cf = ((y as f32 - wave) / 36.0).clamp(0.0, 0.55);
                    cr = cr + (255.0 - cr) * cf;
                    cg = cg + (255.0 - cg) * cf;
                    cb = cb + (255.0 - cb) * cf;
                }
            }
            if stars && y < 140 && hash2(x as u32, y as u32, 77) > 0.996 {
                cr = 255.0;
                cg = 250.0;
                cb = 228.0;
            }
            let i = (y * W + x) * 4;
            data[i] = clamp_u8(cr);
            data[i + 1] = clamp_u8(cg);
            data[i + 2] = clamp_u8(cb);
            data[i + 3] = 255;
        }
    }
    let mut img = Image::new(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = bevy::image::ImageSampler::linear();
    img
}

// ============================================================================
// 3D Scene Sync & 60 FPS Animation
// ============================================================================
pub(super) fn sync_magcube_3d(
    mut commands: Commands,
    s: Res<Session>,
    assets: Res<MagCubeAssets>,
    existing: Query<Entity, With<MagCube3d>>,
) {
    let active = is_magcube_mode(s.mode) && !s.library_open;
    if !active {
        for e in &existing {
            commands.entity(e).despawn();
        }
        return;
    }

    // Re-sync 3D scene every frame cleanly for responsive animations, VFX arcs,
    // orbiting star/crystal, exploded physics, and hover highlight.
    // Cube counts are small (~50-160), so spawning cached mesh/material handles is ultra-fast.
    for e in &existing {
        commands.entity(e).despawn();
    }

    let mc = &s.magcube;

    // 1. Solid & translucent voxel cubes
    for b in mc.blocks.values() {
        let wp = b.world_pos();
        let mat_handle = assets
            .materials
            .get(&b.mat)
            .cloned()
            .unwrap_or_else(|| assets.robot_iron.clone());
        let scale = if b.anim_t < 1.0 && !mc.exploded {
            0.78 + 0.22 * b.anim_t
        } else {
            1.0
        };
        commands.spawn((
            Mesh3d(assets.cube_mesh.clone()),
            MeshMaterial3d(mat_handle),
            Transform::from_xyz(wp[0], wp[1], wp[2]).with_scale(Vec3::splat(scale)),
            MagCube3d,
            MagCubeBlockTag,
        ));
        // Subtle warm point light on lamp blocks in Sunset/Night or Blueprint
        if b.mat == MagMat::Lamp && (mc.sky_mood != SkyMood::Day || mc.mode == MagCubeMode::Blueprint)
        {
            commands.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.85, 0.48),
                    intensity: if mc.sky_mood == SkyMood::Night {
                        220_000.0
                    } else {
                        115_000.0
                    },
                    range: 9.0,
                    shadows_enabled: false,
                    ..default()
                },
                Transform::from_xyz(wp[0], wp[1] + 0.25, wp[2]),
                MagCube3d,
            ));
        }
    }

    // 2. Holographic translucent ghost slots (filtered by active layer in Blueprint)
    let pulse = 0.90 + 0.06 * (mc.clock * 4.0).sin();
    for g in &mc.ghosts {
        if mc.mode == MagCubeMode::Blueprint {
            if let Some(lv) = mc.active_layer {
                if g.layer != lv {
                    continue;
                }
            }
        }
        let mat = if g.wind_zone {
            assets.ghost_orange.clone()
        } else if g.layer >= 4 {
            assets.ghost_pink.clone()
        } else {
            assets.ghost_cyan.clone()
        };
        commands.spawn((
            Mesh3d(assets.ghost_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(g.pos[0] as f32, g.pos[1] as f32, g.pos[2] as f32)
                .with_scale(Vec3::splat(pulse)),
            MagCube3d,
            MagCubeTransient,
        ));
    }

    // 3. Hover placement highlight
    if !mc.remove_mode {
        if let (Some(hp), Some(hn)) = (mc.hover_pos, mc.hover_normal) {
            let tx = (hp[0] + hn[0]) as f32;
            let ty = (hp[1] + hn[1]) as f32;
            let tz = (hp[2] + hn[2]) as f32;
            commands.spawn((
                Mesh3d(assets.ghost_mesh.clone()),
                MeshMaterial3d(assets.hover_mat.clone()),
                Transform::from_xyz(tx, ty, tz).with_scale(Vec3::splat(0.98)),
                MagCube3d,
                MagCubeTransient,
            ));
        }
    }

    // 4. Wind-zone translucent flowing ribbons (Bridge mode)
    if mc.mode == MagCubeMode::Bridge {
        for (idx, wp) in mc.wind_zones.iter().enumerate() {
            let shift = ((mc.clock * 2.2 + idx as f32 * 0.6).sin()) * 0.65;
            commands.spawn((
                Mesh3d(assets.unit_mesh.clone()),
                MeshMaterial3d(assets.wind_mat.clone()),
                Transform::from_xyz(wp[0] as f32, wp[1] as f32 + 0.95, wp[2] as f32 + shift)
                    .with_scale(Vec3::new(0.08, 0.08, 1.85)),
                MagCube3d,
                MagCubeTransient,
            ));
        }
    }

    // 5. Glowing 3D magnetic field arcs (segmented emissive beam beads along Bezier curve)
    for arc in &mc.arcs {
        let a = Vec3::from_array(arc.from);
        let b = Vec3::from_array(arc.to);
        let mid = (a + b) * 0.5 + Vec3::Y * (0.95 + a.distance(b) * 0.22);
        let mat = if arc.color[0] > 0.85 && arc.color[2] < 0.72 {
            assets.ghost_orange.clone()
        } else if arc.color[2] > 0.65 && arc.color[0] > 0.85 {
            assets.ghost_pink.clone()
        } else {
            assets.robot_cyan.clone()
        };
        let steps = 9;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let p = a * (1.0 - t).powi(2) + mid * (2.0 * (1.0 - t) * t) + b * t.powi(2);
            let s = 0.13 + 0.05 * ((mc.clock * 8.0 + i as f32).sin());
            commands.spawn((
                Mesh3d(assets.unit_mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(p).with_scale(Vec3::splat(s)),
                MagCube3d,
                MagCubeTransient,
            ));
        }
    }

    // 6. Snap shockwave rings
    for ring in &mc.rings {
        let p = 1.0 - (ring.ttl / ring.max_ttl).clamp(0.0, 1.0);
        let scale = 0.75 + p * 1.15;
        let mat = if ring.color[0] > 0.85 && ring.color[2] > 0.6 {
            assets.ghost_pink.clone()
        } else {
            assets.robot_cyan.clone()
        };
        commands.spawn((
            Mesh3d(assets.ring_mesh.clone()),
            MeshMaterial3d(mat),
            Transform::from_xyz(ring.pos[0], ring.pos[1] + 0.35, ring.pos[2])
                .with_scale(Vec3::new(scale, 0.12, scale)),
            MagCube3d,
            MagCubeTransient,
        ));
    }

    // 7. Voxel Robot figurine (Bridge / Island / Sandbox cottage)
    if mc.show_robot {
        let rp = Vec3::from_array(mc.robot.pos);
        let bob = (mc.clock * 3.2).sin() * 0.04;
        let rot = Quat::from_rotation_y(mc.robot.facing_yaw);
        let spawn_part = |commands: &mut Commands, off: Vec3, sc: Vec3, mat: Handle<StandardMaterial>| {
            commands.spawn((
                Mesh3d(assets.unit_mesh.clone()),
                MeshMaterial3d(mat),
                Transform::from_translation(rp + Vec3::Y * bob + rot * off)
                    .with_rotation(rot)
                    .with_scale(sc),
                MagCube3d,
            ));
        };
        spawn_part(&mut commands, Vec3::new(-0.14, -0.34, 0.0), Vec3::new(0.20, 0.28, 0.22), assets.robot_iron.clone());
        spawn_part(&mut commands, Vec3::new(0.14, -0.34, 0.0), Vec3::new(0.20, 0.28, 0.22), assets.robot_iron.clone());
        spawn_part(&mut commands, Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.56, 0.44, 0.36), assets.robot_blue.clone());
        spawn_part(&mut commands, Vec3::new(0.0, 0.46, 0.0), Vec3::new(0.68, 0.50, 0.52), assets.robot_gold.clone());
        spawn_part(&mut commands, Vec3::new(0.0, 0.46, 0.27), Vec3::new(0.48, 0.20, 0.04), assets.robot_visor.clone());
        spawn_part(&mut commands, Vec3::new(-0.12, 0.46, 0.30), Vec3::new(0.11, 0.11, 0.03), assets.robot_cyan.clone());
        spawn_part(&mut commands, Vec3::new(0.12, 0.46, 0.30), Vec3::new(0.11, 0.11, 0.03), assets.robot_cyan.clone());
        spawn_part(&mut commands, Vec3::new(0.0, 0.80, 0.0), Vec3::new(0.10, 0.22, 0.10), assets.robot_red.clone());
    }

    // 8. Cute Voxel Cat mascot at Blueprint cafe door
    if mc.has_cat {
        let cp = Vec3::new(0.0, 0.90, 2.0);
        let spawn_cat = |commands: &mut Commands, off: Vec3, sc: Vec3, mat: Handle<StandardMaterial>| {
            commands.spawn((
                Mesh3d(assets.unit_mesh.clone()),
                MeshMaterial3d(mat),
                Transform::from_translation(cp + off).with_scale(sc),
                MagCube3d,
            ));
        };
        spawn_cat(&mut commands, Vec3::new(0.0, -0.22, 0.0), Vec3::new(0.52, 0.34, 0.44), assets.cat_cream.clone());
        spawn_cat(&mut commands, Vec3::new(0.0, 0.18, 0.04), Vec3::new(0.60, 0.46, 0.48), assets.cat_cream.clone());
        spawn_cat(&mut commands, Vec3::new(-0.20, 0.46, 0.04), Vec3::new(0.16, 0.16, 0.14), assets.cat_coral.clone());
        spawn_cat(&mut commands, Vec3::new(0.20, 0.46, 0.04), Vec3::new(0.16, 0.16, 0.14), assets.cat_coral.clone());
        spawn_cat(&mut commands, Vec3::new(0.26, -0.05, -0.14), Vec3::new(0.14, 0.42, 0.14), assets.cat_coral.clone());
        spawn_cat(&mut commands, Vec3::new(-0.12, 0.20, 0.29), Vec3::splat(0.08), assets.cat_dark.clone());
        spawn_cat(&mut commands, Vec3::new(0.12, 0.20, 0.29), Vec3::splat(0.08), assets.cat_dark.clone());
    }

    // 9. Spinning Goal Star & Floating Cyan Crystal
    if let Some(gp) = mc.goal {
        let spin = Quat::from_rotation_y(mc.clock * 1.9);
        let y = gp[1] as f32 + 0.18 + (mc.clock * 2.8).sin() * 0.12;
        for ang in [0.0, std::f32::consts::FRAC_PI_4] {
            commands.spawn((
                Mesh3d(assets.unit_mesh.clone()),
                MeshMaterial3d(assets.star_mat.clone()),
                Transform::from_xyz(gp[0] as f32, y, gp[2] as f32)
                    .with_rotation(spin * Quat::from_rotation_z(ang))
                    .with_scale(Vec3::new(0.62, 0.62, 0.20)),
                MagCube3d,
            ));
        }
    }
    if let Some(cp) = mc.crystal {
        if !mc.crystal_collected {
            let y = cp[1] as f32 + 0.15 + (mc.clock * 3.1).cos() * 0.12;
            commands.spawn((
                Mesh3d(assets.unit_mesh.clone()),
                MeshMaterial3d(assets.crystal_mat.clone()),
                Transform::from_xyz(cp[0] as f32, y, cp[2] as f32)
                    .with_rotation(
                        Quat::from_rotation_y(mc.clock * 1.5)
                            * Quat::from_rotation_x(0.78)
                            * Quat::from_rotation_z(0.78),
                    )
                    .with_scale(Vec3::splat(0.46)),
                MagCube3d,
            ));
        }
    }
}

// ============================================================================
// Raycast Touch / Mouse / Pinch / Wheel Input
// ============================================================================
fn ray_aabb_hit(origin: Vec3, dir: Vec3, center: Vec3, half: f32) -> Option<(f32, [i32; 3])> {
    let min = center - Vec3::splat(half);
    let max = center + Vec3::splat(half);
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;
    let mut normal = [0i32, 0, 0];

    for axis in 0..3 {
        let o = origin[axis];
        let d = dir[axis];
        if d.abs() < 1e-6 {
            if o < min[axis] || o > max[axis] {
                return None;
            }
            continue;
        }
        let inv = 1.0 / d;
        let mut t1 = (min[axis] - o) * inv;
        let mut t2 = (max[axis] - o) * inv;
        let mut n = -1i32;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            n = 1;
        }
        if t1 > tmin {
            tmin = t1;
            normal = [0, 0, 0];
            normal[axis] = n;
        }
        tmax = tmax.min(t2);
        if tmin > tmax {
            return None;
        }
    }
    (tmax >= 0.0 && tmin >= 0.0).then_some((tmin, normal))
}

fn pick_magcube(
    ray: Ray3d,
    mc: &MagCubeState,
) -> Option<(bool, [i32; 3], [i32; 3])> {
    let origin = ray.origin;
    let dir = *ray.direction;
    let mut best: Option<(f32, bool, [i32; 3], [i32; 3])> = None;

    for g in &mc.ghosts {
        if mc.mode == MagCubeMode::Blueprint {
            if let Some(lv) = mc.active_layer {
                if g.layer != lv {
                    continue;
                }
            }
        }
        let c = Vec3::new(g.pos[0] as f32, g.pos[1] as f32, g.pos[2] as f32);
        if let Some((t, n)) = ray_aabb_hit(origin, dir, c, 0.5) {
            if best.is_none_or(|b| t < b.0) {
                best = Some((t, true, g.pos, n));
            }
        }
    }
    for b in mc.blocks.values() {
        let wp = b.world_pos();
        let c = Vec3::new(wp[0], wp[1], wp[2]);
        if let Some((t, n)) = ray_aabb_hit(origin, dir, c, 0.5) {
            if best.is_none_or(|prev| t < prev.0) {
                best = Some((t, false, b.pos, n));
            }
        }
    }
    best.map(|(_, is_ghost, pos, n)| (is_ghost, pos, n))
}

pub(super) fn magcube_world_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut wheels: EventReader<MouseWheel>,
    mut ptr: ResMut<MagCubePointer>,
    mut s: ResMut<Session>,
    blockers: Query<(&ComputedNode, &GlobalTransform), Or<(With<WorldInputBlocker>, With<Button>)>>,
) {
    if !is_magcube_mode(s.mode) || s.library_open {
        *ptr = MagCubePointer::default();
        wheels.clear();
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let blocked = |p: Vec2| {
        let physical = p * window.scale_factor();
        blockers.iter().any(|(node, transform)| {
            Rect::from_center_size(transform.translation().truncate(), node.size())
                .contains(physical)
        })
    };

    // Mouse wheel zoom
    for wheel in wheels.read() {
        let d = match wheel.unit {
            MouseScrollUnit::Line => wheel.y,
            MouseScrollUnit::Pixel => wheel.y * 0.02,
        };
        let factor = if d > 0.0 { 0.90 } else { 1.11 };
        s.magcube.apply_zoom_delta(factor);
    }

    // Two-finger pinch zoom on mobile touch
    let ts: Vec<_> = touches.iter().collect();
    if ts.len() >= 2 {
        let dist = ts[0].position().distance(ts[1].position()).max(1.0);
        if let Some(prev) = ptr.pinch_dist {
            s.magcube.apply_zoom_delta((prev / dist).clamp(0.75, 1.35));
        }
        ptr.pinch_dist = Some(dist);
        ptr.moved = true;
        return;
    } else {
        ptr.pinch_dist = None;
    }

    let pos = ts
        .first()
        .map(|t| t.position())
        .or_else(|| window.cursor_position());
    let down = mouse.pressed(MouseButton::Left) || !ts.is_empty();

    if let (Some(p), Ok((camera, cam_xf))) = (pos, cameras.single()) {
        if !down && !blocked(p) {
            if let Ok(ray) = camera.viewport_to_world(cam_xf, p) {
                match pick_magcube(ray, &s.magcube) {
                    Some((false, bp, bn)) => {
                        s.magcube.hover_pos = Some(bp);
                        s.magcube.hover_normal = Some(bn);
                    }
                    _ => {
                        s.magcube.hover_pos = None;
                        s.magcube.hover_normal = None;
                    }
                }
            }
        }
    }

    if down {
        if let Some(p) = pos {
            if ptr.start.is_none() {
                ptr.start = Some(p);
                ptr.last = p;
                ptr.moved = false;
                ptr.blocked_start = blocked(p);
                ptr.active_touch = ts.first().map(|t| t.id());
            } else if !ptr.blocked_start {
                let d = p - ptr.last;
                if p.distance(ptr.start.unwrap_or(p)) > 8.0 {
                    ptr.moved = true;
                }
                if ptr.moved {
                    s.magcube.target_yaw -= d.x * 0.0085;
                    s.magcube.target_pitch = (s.magcube.target_pitch + d.y * 0.0075).clamp(0.22, 1.24);
                }
                ptr.last = p;
            }
        }
    } else if ptr.start.take().is_some() {
        let was_tap = !ptr.moved && !ptr.blocked_start;
        let release_pos = ptr.last;
        ptr.active_touch = None;
        ptr.blocked_start = false;
        if was_tap {
            if let Ok((camera, cam_xf)) = cameras.single() {
                if let Ok(ray) = camera.viewport_to_world(cam_xf, release_pos) {
                    if let Some((is_ghost, bp, bn)) = pick_magcube(ray, &s.magcube) {
                        if s.magcube.remove_mode && !is_ghost {
                            s.magcube.remove_at(bp);
                        } else if s.magcube.flip_mode && !is_ghost {
                            s.magcube.flip_polarity_at(bp);
                        } else if is_ghost {
                            s.magcube.place_or_snap(bp, false);
                        } else {
                            let target = [bp[0] + bn[0], bp[1] + bn[1], bp[2] + bn[2]];
                            s.magcube.place_or_snap(target, false);
                        }
                        s.ui_dirty = true;
                    }
                }
            }
        }
    }
}

pub(super) fn apply_magcube_action(s: &mut Session, act: MagCubeAction) {
    let mc = &mut s.magcube;
    match act {
        MagCubeAction::SelectMat(m) => {
            mc.selected_mat = m;
            mc.remove_mode = false;
            mc.flip_mode = false;
        }
        MagCubeAction::SetPlaceMode => {
            mc.remove_mode = false;
            mc.flip_mode = false;
        }
        MagCubeAction::ToggleRemove => {
            mc.remove_mode = !mc.remove_mode;
            mc.flip_mode = false;
        }
        MagCubeAction::ToggleFlip => {
            mc.flip_mode = !mc.flip_mode;
            mc.remove_mode = false;
            if mc.flip_mode {
                mc.set_toast("点可移动红/蓝磁块即可翻转 N/S 极性！", 2.0);
            }
        }
        MagCubeAction::Undo => {
            mc.undo_last();
        }
        MagCubeAction::ResetStage => match mc.mode {
            MagCubeMode::Bridge => mc.load_bridge_level(mc.bridge_level),
            MagCubeMode::Island => mc.load_island_level(mc.island_level),
            MagCubeMode::Blueprint => mc.load_blueprint_model(mc.blueprint_model),
            MagCubeMode::Sandbox => mc.load_sandbox_template(mc.sandbox_template),
        },
        MagCubeAction::RunBridge => {
            mc.run_bridge_test();
        }
        MagCubeAction::PulseMagnet => {
            mc.trigger_magnetic_pulse();
        }
        MagCubeAction::ToggleExplode => {
            mc.toggle_explode();
        }
        MagCubeAction::ToggleAutoDemo => {
            if mc.ghosts.is_empty() {
                mc.load_blueprint_model(mc.blueprint_model);
            } else {
                mc.auto_demo = !mc.auto_demo;
                mc.auto_demo_timer = 0.0;
            }
        }
        MagCubeAction::SelectLayer(lv) => {
            mc.active_layer = lv;
        }
        MagCubeAction::SetSky(mood) => {
            mc.sky_mood = mood;
        }
        MagCubeAction::SelectTab(tab) => {
            mc.sandbox_tab = tab;
            mc.selected_mat = tab.palette()[0];
            mc.remove_mode = false;
        }
        MagCubeAction::NextModelOrTemplate => {
            mc.next_stage();
        }
        MagCubeAction::SelectStage(i) => match mc.mode {
            MagCubeMode::Bridge => mc.load_bridge_level(i),
            MagCubeMode::Island => mc.load_island_level(i),
            _ => {}
        },
        MagCubeAction::NextStage => {
            mc.next_stage();
        }
        MagCubeAction::ZoomIn => mc.zoom_in(),
        MagCubeAction::ZoomOut => mc.zoom_out(),
        MagCubeAction::ResetView => mc.reset_camera(),
    }
    s.ui_dirty = true;
}

// ============================================================================
// Frosted-Glass Mobile-Landscape HUD (with right-side + / - / 回正 buttons!)
// ============================================================================
fn mc_btn(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    label: &str,
    action: MagCubeAction,
    w: f32,
    h: f32,
    bg: Color,
    fg: Color,
    border: Color,
    font_size: f32,
    radius: f32,
) {
    p.spawn((
        Button,
        WorldInputBlocker,
        Action::MagCube(action),
        Node {
            width: Val::Px(w),
            height: Val::Px(h),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: UiRect::all(Val::Px(1.5)),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor(border),
        BorderRadius::all(Val::Px(radius)),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(label),
            TextFont {
                font: art.font.clone(),
                font_size,
                ..default()
            },
            TextColor(fg),
        ));
    });
}

fn mc_text(p: &mut ChildSpawnerCommands, art: &Art, txt: &str, size: f32, color: Color) {
    p.spawn((
        Text::new(txt),
        TextFont {
            font: art.font.clone(),
            font_size: size,
            ..default()
        },
        TextColor(color),
    ));
}

pub(super) fn magcube_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    view_w: f32,
    view_h: f32,
) {
    let mc = &s.magcube;
    let sc = (view_w / 1568.0).min(view_h / 720.0).clamp(0.46, 1.35);
    let px = |v: f32| v * sc;
    let dark = matches!(mc.mode, MagCubeMode::Island)
        || (mc.mode == MagCubeMode::Sandbox && mc.sky_mood != SkyMood::Day);

    let pill_bg = if dark {
        Color::srgba(0.08, 0.13, 0.24, 0.84)
    } else {
        Color::srgba(1.0, 1.0, 1.0, 0.88)
    };
    let pill_bd = if dark {
        Color::srgba(0.46, 0.72, 1.0, 0.62)
    } else {
        Color::srgba(1.0, 1.0, 1.0, 0.96)
    };
    let ink = if dark {
        Color::srgb(0.95, 0.97, 1.0)
    } else {
        Color::srgb(0.12, 0.19, 0.30)
    };
    let muted = if dark {
        Color::srgb(0.70, 0.80, 0.94)
    } else {
        Color::srgb(0.36, 0.45, 0.56)
    };
    let title_str = match mc.mode {
        MagCubeMode::Bridge => "磁力云桥",
        MagCubeMode::Island => "磁力极性岛",
        MagCubeMode::Blueprint => "磁力蓝图",
        MagCubeMode::Sandbox => "磁力方块沙盒",
    };
    let sub_str = match mc.mode {
        MagCubeMode::Bridge => format!("第{}关 · {}", mc.bridge_level + 1, mc.level_title()),
        MagCubeMode::Island => format!("第{}关 · {}", mc.island_level + 1, mc.level_title()),
        MagCubeMode::Blueprint => format!(
            "模型 {}/{} · {}",
            mc.blueprint_model + 1,
            BLUEPRINT_MODEL_COUNT,
            mc.level_title()
        ),
        MagCubeMode::Sandbox => "16×16×12 自由拼搭".to_string(),
    };
    let metric_str = match mc.mode {
        MagCubeMode::Bridge => {
            if mc.crystal.is_some() {
                format!("星晶 {}/1", usize::from(mc.crystal_collected))
            } else {
                format!("关卡 {}/{}", mc.bridge_level + 1, BRIDGE_LEVEL_COUNT)
            }
        }
        MagCubeMode::Island => format!("脉冲 {}/{}", mc.pulses_left, mc.pulse_budget),
        MagCubeMode::Blueprint => format!("连击 ×{}", mc.blueprint_combo),
        MagCubeMode::Sandbox => format!("方块 {} 颗", mc.blocks.len()),
    };

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .with_children(|root| {
            // ---------------- TOP BAR ----------------
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(px(24.0)),
                    right: Val::Px(px(24.0)),
                    top: Val::Px(px(18.0)),
                    height: Val::Px(px(56.0)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_children(|top| {
                // Left cluster
                top.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(px(12.0)),
                    ..default()
                })
                .with_children(|l| {
                    l.spawn((
                        Button,
                        WorldInputBlocker,
                        Action::Library,
                        Node {
                            width: Val::Px(px(54.0)),
                            height: Val::Px(px(54.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(pill_bg),
                        BorderColor(pill_bd),
                        BorderRadius::all(Val::Px(px(27.0))),
                    ))
                    .with_children(|b| mc_text(b, art, "←", px(26.0), ink));

                    l.spawn((
                        Node {
                            height: Val::Px(px(54.0)),
                            padding: UiRect::horizontal(Val::Px(px(24.0))),
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.16, 0.53, 0.96)),
                        BorderColor(Color::srgba(0.76, 0.90, 1.0, 0.95)),
                        BorderRadius::all(Val::Px(px(27.0))),
                    ))
                    .with_children(|b| mc_text(b, art, title_str, px(22.0), Color::WHITE));

                    l.spawn((
                        Node {
                            height: Val::Px(px(54.0)),
                            padding: UiRect::horizontal(Val::Px(px(20.0))),
                            align_items: AlignItems::Center,
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(pill_bg),
                        BorderColor(pill_bd),
                        BorderRadius::all(Val::Px(px(27.0))),
                    ))
                    .with_children(|b| mc_text(b, art, &sub_str, px(18.0), ink));
                });

                // Center stage progress dots (Bridge / Island)
                if matches!(mc.mode, MagCubeMode::Bridge | MagCubeMode::Island) {
                    let cur = if mc.mode == MagCubeMode::Bridge {
                        mc.bridge_level
                    } else {
                        mc.island_level
                    };
                    let start = cur.saturating_sub(2).min(6);
                    top.spawn((
                        Node {
                            height: Val::Px(px(54.0)),
                            padding: UiRect::horizontal(Val::Px(px(18.0))),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(px(10.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(pill_bg),
                        BorderColor(pill_bd),
                        BorderRadius::all(Val::Px(px(27.0))),
                    ))
                    .with_children(|dots| {
                        for idx in start..(start + 6) {
                            let active = idx == cur;
                            let stars = if mc.mode == MagCubeMode::Bridge {
                                mc.progress.bridge_stars[idx]
                            } else {
                                mc.progress.island_stars[idx]
                            };
                            let dbg = if active {
                                Color::srgb(1.0, 0.58, 0.17)
                            } else if stars > 0 {
                                Color::srgb(0.18, 0.78, 0.49)
                            } else {
                                Color::srgba(0.80, 0.85, 0.92, 0.92)
                            };
                            let dfg = if active || stars > 0 {
                                Color::WHITE
                            } else {
                                Color::srgb(0.32, 0.38, 0.48)
                            };
                            mc_btn(
                                dots,
                                art,
                                &(idx + 1).to_string(),
                                MagCubeAction::SelectStage(idx),
                                px(if active { 34.0 } else { 28.0 }),
                                px(if active { 34.0 } else { 28.0 }),
                                dbg,
                                dfg,
                                Color::srgba(1.0, 1.0, 1.0, 0.9),
                                px(15.0),
                                px(17.0),
                            );
                        }
                    });
                }

                // Right status metric pill
                top.spawn((
                    Node {
                        height: Val::Px(px(54.0)),
                        padding: UiRect::horizontal(Val::Px(px(22.0))),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(px(10.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        ..default()
                    },
                    BackgroundColor(pill_bg),
                    BorderColor(pill_bd),
                    BorderRadius::all(Val::Px(px(27.0))),
                ))
                .with_children(|r| {
                    mc_text(r, art, &metric_str, px(18.0), ink);
                    if mc.mode != MagCubeMode::Sandbox {
                        let stars = if mc.won { mc.earned_stars } else { 0 };
                        let star_text = format!(
                            "{}{}",
                            "★".repeat(stars as usize),
                            "☆".repeat(3 - stars as usize)
                        );
                        mc_text(
                            r,
                            art,
                            &star_text,
                            px(19.0),
                            Color::srgb(1.0, 0.80, 0.18),
                        );
                    }
                });
            });

            // ---------------- TOAST ----------------
            if !mc.toast.is_empty() {
                root.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.0),
                    right: Val::Px(0.0),
                    top: Val::Px(px(88.0)),
                    justify_content: JustifyContent::Center,
                    ..default()
                })
                .with_children(|row| {
                    row.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(px(20.0)), Val::Px(px(8.0))),
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(if mc.won {
                            Color::srgba(0.14, 0.72, 0.42, 0.94)
                        } else {
                            Color::srgba(0.10, 0.18, 0.32, 0.82)
                        }),
                        BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.82)),
                        BorderRadius::all(Val::Px(px(20.0))),
                    ))
                    .with_children(|t| {
                        mc_text(t, art, &mc.toast, px(17.0), Color::WHITE);
                    });
                });
            }

            // ---------------- LEFT SIDE RAIL (Blueprint / Sandbox) ----------------
            if mc.mode == MagCubeMode::Blueprint {
                root.spawn((
                    WorldInputBlocker,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(px(24.0)),
                        top: Val::Px(px(124.0)),
                        padding: UiRect::all(Val::Px(px(12.0))),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(px(8.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        ..default()
                    },
                    BackgroundColor(pill_bg),
                    BorderColor(pill_bd),
                    BorderRadius::all(Val::Px(px(24.0))),
                ))
                .with_children(|rail| {
                    mc_text(rail, art, "蓝图分层", px(16.0), ink);
                    mc_btn(
                        rail,
                        art,
                        "全层",
                        MagCubeAction::SelectLayer(None),
                        px(90.0),
                        px(38.0),
                        if mc.active_layer.is_none() {
                            Color::srgb(0.16, 0.58, 0.96)
                        } else {
                            Color::srgba(0.90, 0.93, 0.98, 0.92)
                        },
                        if mc.active_layer.is_none() {
                            Color::WHITE
                        } else {
                            ink
                        },
                        pill_bd,
                        px(15.0),
                        px(14.0),
                    );
                    for lv in (1..=mc.max_layer.min(5)).rev() {
                        let act = mc.active_layer == Some(lv);
                        let lbl = format!("L{lv}");
                        mc_btn(
                            rail,
                            art,
                            &lbl,
                            MagCubeAction::SelectLayer(Some(lv)),
                            px(90.0),
                            px(38.0),
                            if act {
                                Color::srgb(0.16, 0.58, 0.96)
                            } else {
                                Color::srgba(0.90, 0.93, 0.98, 0.92)
                            },
                            if act { Color::WHITE } else { ink },
                            pill_bd,
                            px(16.0),
                            px(14.0),
                        );
                    }
                });
            } else if mc.mode == MagCubeMode::Sandbox {
                root.spawn((
                    WorldInputBlocker,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(px(24.0)),
                        top: Val::Px(px(124.0)),
                        padding: UiRect::all(Val::Px(px(12.0))),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(px(8.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        ..default()
                    },
                    BackgroundColor(pill_bg),
                    BorderColor(pill_bd),
                    BorderRadius::all(Val::Px(px(24.0))),
                ))
                .with_children(|rail| {
                    mc_text(rail, art, "环境与解压", px(16.0), ink);
                    for mood in [SkyMood::Day, SkyMood::Sunset, SkyMood::Night] {
                        let act = mc.sky_mood == mood;
                        mc_btn(
                            rail,
                            art,
                            mood.label(),
                            MagCubeAction::SetSky(mood),
                            px(110.0),
                            px(40.0),
                            if act {
                                Color::srgb(1.0, 0.58, 0.28)
                            } else {
                                Color::srgba(0.24, 0.30, 0.46, 0.82)
                            },
                            Color::WHITE,
                            pill_bd,
                            px(15.0),
                            px(14.0),
                        );
                    }
                    mc_btn(
                        rail,
                        art,
                        if mc.exploded {
                            "一键吸回"
                        } else {
                            "震散·吸回"
                        },
                        MagCubeAction::ToggleExplode,
                        px(110.0),
                        px(44.0),
                        Color::srgb(0.91, 0.30, 0.34),
                        Color::WHITE,
                        Color::srgba(1.0, 0.82, 0.84, 0.9),
                        px(15.0),
                        px(16.0),
                    );
                });
            }

            // ---------------- RIGHT SIDE: MODEL CARD + ZOOM (+/- / 回正) ----------------
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(px(24.0)),
                    top: Val::Px(px(124.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexEnd,
                    row_gap: Val::Px(px(12.0)),
                    ..default()
                },
            ))
            .with_children(|right| {
                if mc.mode == MagCubeMode::Blueprint {
                    let done = mc.blueprint_total.saturating_sub(mc.ghosts.len());
                    right
                        .spawn((
                            Node {
                                width: Val::Px(px(206.0)),
                                padding: UiRect::all(Val::Px(px(14.0))),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(px(8.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(pill_bg),
                            BorderColor(pill_bd),
                            BorderRadius::all(Val::Px(px(24.0))),
                        ))
                        .with_children(|card| {
                            mc_text(card, art, mc.level_title(), px(18.0), ink);
                            mc_text(
                                card,
                                art,
                                &format!("已吸附 {done}/{} 块", mc.blueprint_total),
                                px(15.0),
                                muted,
                            );
                            let frac = (done as f32 / mc.blueprint_total.max(1) as f32)
                                .clamp(0.0, 1.0);
                            card.spawn((
                                Node {
                                    width: Val::Px(px(174.0)),
                                    height: Val::Px(px(14.0)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.88, 0.91, 0.96)),
                                BorderRadius::all(Val::Px(px(7.0))),
                            ))
                            .with_children(|bar| {
                                bar.spawn((
                                    Node {
                                        width: Val::Percent(frac * 100.0),
                                        height: Val::Percent(100.0),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(1.0, 0.44, 0.62)),
                                    BorderRadius::all(Val::Px(px(7.0))),
                                ));
                            });
                            mc_btn(
                                card,
                                art,
                                &format!(
                                    "换模型 ({}/{})",
                                    mc.blueprint_model + 1,
                                    BLUEPRINT_MODEL_COUNT
                                ),
                                MagCubeAction::NextModelOrTemplate,
                                px(174.0),
                                px(38.0),
                                Color::srgb(1.0, 0.92, 0.95),
                                Color::srgb(0.78, 0.26, 0.42),
                                Color::srgba(1.0, 0.66, 0.78, 0.9),
                                px(15.0),
                                px(14.0),
                            );
                        });
                } else if mc.mode == MagCubeMode::Sandbox {
                    right
                        .spawn((
                            Node {
                                width: Val::Px(px(196.0)),
                                padding: UiRect::all(Val::Px(px(14.0))),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(px(8.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BackgroundColor(pill_bg),
                            BorderColor(pill_bd),
                            BorderRadius::all(Val::Px(px(24.0))),
                        ))
                        .with_children(|card| {
                            mc_text(card, art, "体素示范世界", px(16.0), ink);
                            mc_text(
                                card,
                                art,
                                &format!("{} · {}块", mc.level_title(), mc.blocks.len()),
                                px(14.0),
                                Color::srgb(1.0, 0.82, 0.56),
                            );
                            mc_btn(
                                card,
                                art,
                                &format!(
                                    "换模板 ({}/{})",
                                    mc.sandbox_template + 1,
                                    SANDBOX_TEMPLATE_COUNT
                                ),
                                MagCubeAction::NextModelOrTemplate,
                                px(166.0),
                                px(38.0),
                                Color::srgb(0.28, 0.38, 0.62),
                                Color::WHITE,
                                Color::srgba(0.62, 0.78, 1.0, 0.75),
                                px(15.0),
                                px(14.0),
                            );
                        });
                }

                // Always-visible Zoom + / - / 回正 pill across ALL 4 modes!
                right
                    .spawn((
                        Node {
                            padding: UiRect::all(Val::Px(px(8.0))),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: Val::Px(px(8.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(pill_bg),
                        BorderColor(pill_bd),
                        BorderRadius::all(Val::Px(px(24.0))),
                    ))
                    .with_children(|zc| {
                        mc_btn(
                            zc,
                            art,
                            "+",
                            MagCubeAction::ZoomIn,
                            px(52.0),
                            px(48.0),
                            if dark {
                                Color::srgb(0.20, 0.32, 0.54)
                            } else {
                                Color::srgb(0.92, 0.96, 1.0)
                            },
                            ink,
                            pill_bd,
                            px(26.0),
                            px(16.0),
                        );
                        mc_btn(
                            zc,
                            art,
                            "-",
                            MagCubeAction::ZoomOut,
                            px(52.0),
                            px(48.0),
                            if dark {
                                Color::srgb(0.20, 0.32, 0.54)
                            } else {
                                Color::srgb(0.92, 0.96, 1.0)
                            },
                            ink,
                            pill_bd,
                            px(26.0),
                            px(16.0),
                        );
                        mc_btn(
                            zc,
                            art,
                            "回正",
                            MagCubeAction::ResetView,
                            px(56.0),
                            px(38.0),
                            Color::srgb(0.20, 0.56, 0.96),
                            Color::WHITE,
                            Color::srgba(0.8, 0.92, 1.0, 0.9),
                            px(15.0),
                            px(14.0),
                        );
                    });
            });

            // ---------------- BOTTOM FROSTED DOCK ----------------
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(px(20.0)),
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|wrap| {
                wrap.spawn((
                    WorldInputBlocker,
                    Node {
                        height: Val::Px(px(94.0)),
                        padding: UiRect::horizontal(Val::Px(px(20.0))),
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(px(12.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        ..default()
                    },
                    BackgroundColor(pill_bg),
                    BorderColor(pill_bd),
                    BorderRadius::all(Val::Px(px(34.0))),
                ))
                .with_children(|dock| match mc.mode {
                    MagCubeMode::Bridge => {
                        for (m, lbl, qty) in [
                            (MagMat::Plank, "木板磁块", mc.inv_plank),
                            (MagMat::StoneBrick, "抗风石块", mc.inv_stone),
                            (MagMat::MagnetS, "强磁锚点", mc.inv_magnet_s),
                        ] {
                            let active = !mc.remove_mode && mc.selected_mat == m;
                            mc_swatch_card(dock, art, m, lbl, &format!("剩 {qty}"), active, dark, px);
                        }
                        mc_btn(
                            dock, art, "撤销", MagCubeAction::Undo, px(86.0), px(58.0),
                            Color::srgb(0.94, 0.96, 0.99), ink, pill_bd, px(17.0), px(18.0),
                        );
                        mc_btn(
                            dock,
                            art,
                            if mc.remove_mode { "拆块中" } else { "拆块" },
                            MagCubeAction::ToggleRemove,
                            px(90.0),
                            px(58.0),
                            if mc.remove_mode {
                                Color::srgb(0.94, 0.42, 0.42)
                            } else {
                                Color::srgb(0.94, 0.96, 0.99)
                            },
                            if mc.remove_mode { Color::WHITE } else { ink },
                            pill_bd,
                            px(17.0),
                            px(18.0),
                        );
                        mc_btn(
                            dock, art, "重置", MagCubeAction::ResetStage, px(86.0), px(58.0),
                            Color::srgb(0.94, 0.96, 0.99), ink, pill_bd, px(17.0), px(18.0),
                        );
                        if mc.won {
                            mc_btn(
                                dock, art, "下一关", MagCubeAction::NextStage, px(214.0), px(68.0),
                                Color::srgb(0.16, 0.62, 0.96), Color::WHITE,
                                Color::srgba(0.80, 0.94, 1.0, 0.95), px(22.0), px(24.0),
                            );
                        } else {
                            mc_btn(
                                dock, art, "试跑过桥", MagCubeAction::RunBridge, px(214.0), px(68.0),
                                Color::srgb(0.14, 0.78, 0.46), Color::WHITE,
                                Color::srgba(0.72, 0.98, 0.84, 0.95), px(22.0), px(24.0),
                            );
                        }
                    }
                    MagCubeMode::Island => {
                        for (m, lbl, qty) in [
                            (MagMat::MagnetN, "N极红磁块", mc.inv_magnet_n),
                            (MagMat::MagnetS, "S极蓝磁块", mc.inv_magnet_s),
                            (MagMat::MagnetIron, "导磁铁方块", mc.inv_iron),
                        ] {
                            let active = !mc.flip_mode && mc.selected_mat == m;
                            mc_swatch_card(dock, art, m, lbl, &format!("剩 {qty}"), active, dark, px);
                        }
                        mc_btn(
                            dock,
                            art,
                            if mc.flip_mode { "点块翻转" } else { "翻转极性" },
                            MagCubeAction::ToggleFlip,
                            px(116.0),
                            px(58.0),
                            if mc.flip_mode {
                                Color::srgb(0.28, 0.62, 0.96)
                            } else {
                                Color::srgba(0.18, 0.26, 0.44, 0.92)
                            },
                            Color::WHITE,
                            pill_bd,
                            px(16.0),
                            px(18.0),
                        );
                        mc_btn(
                            dock, art, "重置", MagCubeAction::ResetStage, px(84.0), px(58.0),
                            Color::srgba(0.18, 0.26, 0.44, 0.92), Color::WHITE, pill_bd, px(16.0), px(18.0),
                        );
                        if mc.won {
                            mc_btn(
                                dock, art, "下一关", MagCubeAction::NextStage, px(228.0), px(68.0),
                                Color::srgb(0.16, 0.78, 0.48), Color::WHITE,
                                Color::srgba(0.76, 1.0, 0.88, 0.95), px(22.0), px(24.0),
                            );
                        } else {
                            mc_btn(
                                dock, art, "释放磁力脉冲", MagCubeAction::PulseMagnet, px(228.0), px(68.0),
                                Color::srgb(1.0, 0.46, 0.22), Color::WHITE,
                                Color::srgba(1.0, 0.88, 0.64, 0.95), px(21.0), px(24.0),
                            );
                        }
                    }
                    MagCubeMode::Blueprint => {
                        let counts = mc.remaining_blueprint_counts();
                        for (m, qty) in counts.iter().take(5) {
                            mc_swatch_card(
                                dock, art, *m, m.label(), &format!("×{qty}"),
                                mc.selected_mat == *m, dark, px,
                            );
                        }
                        if counts.is_empty() {
                            mc_text(dock, art, "全部方块已吸附完成！", px(20.0), Color::srgb(0.18, 0.68, 0.40));
                        }
                        mc_btn(
                            dock,
                            art,
                            if mc.exploded { "一键吸回" } else { "震散重拼" },
                            MagCubeAction::ToggleExplode,
                            px(140.0),
                            px(64.0),
                            Color::srgb(1.0, 0.94, 0.84),
                            Color::srgb(0.66, 0.38, 0.10),
                            Color::srgba(0.96, 0.74, 0.36, 0.9),
                            px(17.0),
                            px(20.0),
                        );
                        mc_btn(
                            dock,
                            art,
                            if mc.ghosts.is_empty() {
                                "重新拼搭"
                            } else if mc.auto_demo {
                                "暂停演示"
                            } else {
                                "自动演示"
                            },
                            MagCubeAction::ToggleAutoDemo,
                            px(166.0),
                            px(66.0),
                            Color::srgb(0.24, 0.65, 0.97),
                            Color::WHITE,
                            Color::srgba(0.76, 0.92, 1.0, 0.95),
                            px(19.0),
                            px(22.0),
                        );
                    }
                    MagCubeMode::Sandbox => {
                        // Left 3 stacked tabs
                        dock.spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(px(3.0)),
                            ..default()
                        })
                        .with_children(|tabs| {
                            for tab in [SandboxTab::Terrain, SandboxTab::Build, SandboxTab::Fun] {
                                let act = mc.sandbox_tab == tab;
                                mc_btn(
                                    tabs,
                                    art,
                                    tab.label(),
                                    MagCubeAction::SelectTab(tab),
                                    px(70.0),
                                    px(21.0),
                                    if act {
                                        Color::srgb(1.0, 0.61, 0.28)
                                    } else {
                                        Color::srgba(0.22, 0.28, 0.44, 0.9)
                                    },
                                    Color::WHITE,
                                    pill_bd,
                                    px(13.0),
                                    px(10.0),
                                );
                            }
                        });
                        // 8 voxel swatches
                        for m in mc.sandbox_tab.palette() {
                            let active = !mc.remove_mode && mc.selected_mat == m;
                            let rgb = m.swatch_rgb();
                            dock.spawn((
                                Button,
                                WorldInputBlocker,
                                Action::MagCube(MagCubeAction::SelectMat(m)),
                                Node {
                                    width: Val::Px(px(88.0)),
                                    height: Val::Px(px(72.0)),
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    row_gap: Val::Px(px(6.0)),
                                    border: UiRect::all(Val::Px(if active { 2.5 } else { 1.2 })),
                                    ..default()
                                },
                                BackgroundColor(if active {
                                    Color::srgba(0.32, 0.26, 0.42, 0.96)
                                } else {
                                    Color::srgba(0.18, 0.24, 0.40, 0.88)
                                }),
                                BorderColor(if active {
                                    Color::srgb(1.0, 0.74, 0.38)
                                } else {
                                    Color::srgba(0.5, 0.62, 0.82, 0.5)
                                }),
                                BorderRadius::all(Val::Px(px(16.0))),
                            ))
                            .with_children(|sw| {
                                sw.spawn((
                                    Node {
                                        width: Val::Px(px(30.0)),
                                        height: Val::Px(px(30.0)),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        border: UiRect::all(Val::Px(1.5)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(rgb[0], rgb[1], rgb[2])),
                                    BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.75)),
                                    BorderRadius::all(Val::Px(px(7.0))),
                                ))
                                .with_children(|box_el| {
                                    if m == MagMat::MagnetN {
                                        mc_text(box_el, art, "N", px(15.0), Color::WHITE);
                                    } else if m == MagMat::MagnetS {
                                        mc_text(box_el, art, "S", px(15.0), Color::WHITE);
                                    }
                                });
                                mc_text(sw, art, m.short_label(), px(13.0), Color::WHITE);
                            });
                        }
                        mc_btn(
                            dock,
                            art,
                            "点面吸附",
                            MagCubeAction::SetPlaceMode,
                            px(108.0),
                            px(58.0),
                            if !mc.remove_mode {
                                Color::srgb(0.18, 0.70, 0.48)
                            } else {
                                Color::srgba(0.24, 0.30, 0.48, 0.9)
                            },
                            Color::WHITE,
                            pill_bd,
                            px(16.0),
                            px(18.0),
                        );
                        mc_btn(
                            dock,
                            art,
                            if mc.remove_mode { "拆块中" } else { "点块拆下" },
                            MagCubeAction::ToggleRemove,
                            px(108.0),
                            px(58.0),
                            if mc.remove_mode {
                                Color::srgb(0.92, 0.34, 0.36)
                            } else {
                                Color::srgba(0.24, 0.30, 0.48, 0.9)
                            },
                            Color::WHITE,
                            pill_bd,
                            px(16.0),
                            px(18.0),
                        );
                        mc_btn(
                            dock, art, "撤销", MagCubeAction::Undo, px(84.0), px(58.0),
                            Color::srgba(0.24, 0.30, 0.48, 0.9), Color::WHITE, pill_bd, px(16.0), px(18.0),
                        );
                    }
                });
            });
        });
}

fn mc_swatch_card(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    m: MagMat,
    name: &str,
    sub: &str,
    active: bool,
    dark: bool,
    px: impl Fn(f32) -> f32,
) {
    let rgb = m.swatch_rgb();
    let bg = if active {
        if dark {
            Color::srgba(0.28, 0.18, 0.26, 0.96)
        } else {
            Color::srgb(0.88, 0.96, 1.0)
        }
    } else if dark {
        Color::srgba(0.14, 0.22, 0.36, 0.92)
    } else {
        Color::srgb(0.96, 0.98, 1.0)
    };
    let bd = if active {
        if dark {
            Color::srgb(1.0, 0.44, 0.46)
        } else {
            Color::srgb(0.16, 0.58, 0.97)
        }
    } else if dark {
        Color::srgba(0.45, 0.62, 0.84, 0.65)
    } else {
        Color::srgb(0.82, 0.87, 0.94)
    };
    let fg = if dark {
        Color::WHITE
    } else {
        Color::srgb(0.12, 0.19, 0.30)
    };
    let sub_fg = if active {
        if dark {
            Color::srgb(1.0, 0.74, 0.76)
        } else {
            Color::srgb(0.22, 0.50, 0.84)
        }
    } else if dark {
        Color::srgb(0.68, 0.80, 0.94)
    } else {
        Color::srgb(0.40, 0.48, 0.58)
    };

    p.spawn((
        Button,
        WorldInputBlocker,
        Action::MagCube(MagCubeAction::SelectMat(m)),
        Node {
            height: Val::Px(px(70.0)),
            padding: UiRect::horizontal(Val::Px(px(16.0))),
            align_items: AlignItems::Center,
            column_gap: Val::Px(px(12.0)),
            border: UiRect::all(Val::Px(if active { 2.5 } else { 1.5 })),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor(bd),
        BorderRadius::all(Val::Px(px(20.0))),
    ))
    .with_children(|card| {
        card.spawn((
            Node {
                width: Val::Px(px(36.0)),
                height: Val::Px(px(36.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BackgroundColor(Color::srgb(rgb[0], rgb[1], rgb[2])),
            BorderColor(Color::srgba(1.0, 1.0, 1.0, 0.85)),
            BorderRadius::all(Val::Px(px(8.0))),
        ))
        .with_children(|sw| {
            if m == MagMat::MagnetN {
                mc_text(sw, art, "N", px(18.0), Color::WHITE);
            } else if m == MagMat::MagnetS {
                mc_text(sw, art, "S", px(18.0), Color::WHITE);
            }
        });
        card.spawn(Node {
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(px(2.0)),
            ..default()
        })
        .with_children(|col| {
            mc_text(col, art, name, px(17.0), fg);
            mc_text(col, art, sub, px(14.0), sub_fg);
        });
    });
}
