//! V3 True-3D Realistic Industrial Harbor renderer for 「桥梁建筑师」(Poly Bridge Native).
//! Features: Gatefront-grade `coast_day.webp`/`coast_boss.webp` camera-tracked panoramas,
//! real PBR textures (wet tarmac, yellow-black hazard curbs, brushed riveted steel,
//! weathered concrete quays, riveted oak wood, smooth harbor water), overhead 3D steel
//! portal X-bracing, free 3D orbit rotation, pinch/wheel/button zoom, 3 camera presets
//! (`3D电影视角` / `3D跟车` / `工程侧视`), exact `z=0` ray-plane picking, and Navy-Glass HUD.

use super::*;
use crate::poly_bridge_game::{
    CameraPreset, BuildTool, DeckSeg, FailReason, MaterialKind, PolyBridgeGame, PolyBridgeSfx,
    SimOutcome, SimPhase, VehicleKind, SANDBOX_INDEX,
};
use bevy::image::{
    ImageAddressMode, ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor,
};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use std::f32::consts::PI;

const DESIGN_W: f32 = 1568.0;
const DESIGN_H: f32 = 720.0;
const TRUSS_HALF_Z: f32 = 1.72;
const DECK_DEPTH_Z: f32 = 3.55;

// Gatefront-grade deep steel-navy glass palette (matches V3 mockups)
const HUD_NAVY: Color = Color::srgba(0.043, 0.098, 0.184, 0.88);
const HUD_DEEP: Color = Color::srgba(0.027, 0.062, 0.125, 0.94);
const HUD_ROW: Color = Color::srgba(0.065, 0.135, 0.235, 0.88);
const HUD_BORDER: Color = Color::srgba(0.541, 0.729, 0.925, 0.50);
const CYAN_GLOW: Color = Color::srgb(0.22, 0.78, 0.97);
const BLUE_ACTIVE: Color = Color::srgb(0.13, 0.52, 0.84);
const GREEN_BTN: Color = Color::srgb(0.14, 0.72, 0.36);
const GREEN_DARK: Color = Color::srgb(0.56, 0.96, 0.70);
const RED_BTN: Color = Color::srgb(0.84, 0.24, 0.23);
const RED_BORDER: Color = Color::srgb(1.0, 0.58, 0.56);
const GOLD_STAR: Color = Color::srgb(0.98, 0.75, 0.14);
const TEXT_WHITE: Color = Color::srgb(0.96, 0.98, 1.0);
const TEXT_MUTED: Color = Color::srgb(0.68, 0.80, 0.90);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PolyBridgeAction {
    BackToLibrary,
    SelectMat(MaterialKind),
    SetTool(BuildTool),
    ToggleGrid,
    ToggleLevels,
    SelectLevel(usize),
    Undo,
    Redo,
    Clear,
    StartSim,
    StopSim,
    RetrySim,
    NextLevel,
    SetSpeed(u8),
    SetCameraPreset(CameraPreset),
    ZoomIn,
    ZoomOut,
    ResetCamera,
    CycleSandboxVehicle,
    ToggleSandboxBoat,
}

pub(super) fn apply_poly_bridge_action(s: &mut Session, action: PolyBridgeAction) {
    match action {
        PolyBridgeAction::BackToLibrary => {
            s.poly_bridge.stop_sim();
            s.poly_bridge.level_drawer_open = false;
            s.library_open = true;
            s.world_dirty = true;
            s.ui_dirty = true;
            return;
        }
        PolyBridgeAction::SelectMat(m) => s.poly_bridge.set_material(m),
        PolyBridgeAction::SetTool(t) => s.poly_bridge.set_tool(t),
        PolyBridgeAction::ToggleGrid => s.poly_bridge.toggle_grid(),
        PolyBridgeAction::ToggleLevels => {
            s.poly_bridge.level_drawer_open = !s.poly_bridge.level_drawer_open;
            s.poly_bridge.drag = None;
            s.poly_bridge.ui_dirty = true;
        }
        PolyBridgeAction::SelectLevel(idx) => s.poly_bridge.load_level(idx),
        PolyBridgeAction::Undo => {
            if s.poly_bridge.undo() {
                s.poly_bridge.sfx_queue.push_back(PolyBridgeSfx::Delete);
            }
        }
        PolyBridgeAction::Redo => {
            if s.poly_bridge.redo() {
                s.poly_bridge.sfx_queue.push_back(PolyBridgeSfx::Place);
            }
        }
        PolyBridgeAction::Clear => s.poly_bridge.clear_bridge(),
        PolyBridgeAction::StartSim => s.poly_bridge.start_sim(),
        PolyBridgeAction::StopSim => s.poly_bridge.stop_sim(),
        PolyBridgeAction::RetrySim => {
            s.poly_bridge.stop_sim();
            s.poly_bridge.start_sim();
        }
        PolyBridgeAction::NextLevel => {
            let next = (s.poly_bridge.level_idx + 1) % s.poly_bridge.levels.len();
            s.poly_bridge.load_level(next);
        }
        PolyBridgeAction::SetSpeed(s10) => {
            s.poly_bridge.set_sim_speed(s10 as f32 / 10.0);
        }
        PolyBridgeAction::SetCameraPreset(p) => s.poly_bridge.set_camera_preset(p),
        PolyBridgeAction::ZoomIn => s.poly_bridge.zoom_by(0.84),
        PolyBridgeAction::ZoomOut => s.poly_bridge.zoom_by(1.18),
        PolyBridgeAction::ResetCamera => s.poly_bridge.reset_camera(),
        PolyBridgeAction::CycleSandboxVehicle => s.poly_bridge.cycle_sandbox_vehicle(),
        PolyBridgeAction::ToggleSandboxBoat => s.poly_bridge.toggle_sandbox_boat(),
    }
    if s.poly_bridge.ui_dirty {
        s.poly_bridge.ui_dirty = false;
        s.ui_dirty = true;
    }
}

#[derive(Resource)]
pub(super) struct PolyBridgeAssets {
    ico_road: Handle<Image>,
    ico_wood: Handle<Image>,
    ico_steel: Handle<Image>,
    ico_cable: Handle<Image>,
    ico_hydraulic: Handle<Image>,
    ico_star: Handle<Image>,
    quad: Handle<Mesh>,
    cube: Handle<Mesh>,
    cyl: Handle<Mesh>,
    disc: Handle<Mesh>,
    ring: Handle<Mesh>,
    water_mesh: Handle<Mesh>,
    // Sky & Panorama Backdrops
    mat_sky_day: Handle<StandardMaterial>,
    mat_sky_sunset: Handle<StandardMaterial>,
    // Realistic Textured PBR Materials
    mat_water_day: Handle<StandardMaterial>,
    mat_water_sunset: Handle<StandardMaterial>,
    mat_foam: Handle<StandardMaterial>,
    mat_concrete: Handle<StandardMaterial>,
    mat_concrete_top: Handle<StandardMaterial>,
    mat_concrete_wet: Handle<StandardMaterial>,
    mat_piling: Handle<StandardMaterial>,
    mat_asphalt: Handle<StandardMaterial>,
    mat_asphalt_side: Handle<StandardMaterial>,
    mat_hazard_yellow: Handle<StandardMaterial>,
    mat_hazard_dark: Handle<StandardMaterial>,
    mat_dash: Handle<StandardMaterial>,
    mat_wood: Handle<StandardMaterial>,
    mat_steel: Handle<StandardMaterial>,
    mat_steel_dark: Handle<StandardMaterial>,
    mat_cable: Handle<StandardMaterial>,
    mat_hyd_barrel: Handle<StandardMaterial>,
    mat_hyd_rod: Handle<StandardMaterial>,
    mat_anchor_red: Handle<StandardMaterial>,
    mat_anchor_cream: Handle<StandardMaterial>,
    mat_joint_white: Handle<StandardMaterial>,
    mat_joint_ring: Handle<StandardMaterial>,
    mat_split_amber: Handle<StandardMaterial>,
    mat_stress_green: Handle<StandardMaterial>,
    mat_stress_yellow: Handle<StandardMaterial>,
    mat_stress_orange: Handle<StandardMaterial>,
    mat_stress_red: Handle<StandardMaterial>,
    mat_grid_minor: Handle<StandardMaterial>,
    mat_grid_major: Handle<StandardMaterial>,
    mat_grid_dot: Handle<StandardMaterial>,
    mat_ghost_fill: Handle<StandardMaterial>,
    mat_ghost_line: Handle<StandardMaterial>,
    mat_range_fill: Handle<StandardMaterial>,
    mat_range_edge: Handle<StandardMaterial>,
    mat_invalid_fill: Handle<StandardMaterial>,
    // Detailed 3D Vehicles & Harbor Vessel
    mat_pickup: Handle<StandardMaterial>,
    mat_truck_box: Handle<StandardMaterial>,
    mat_truck_rib: Handle<StandardMaterial>,
    mat_truck_cab: Handle<StandardMaterial>,
    mat_bus_red: Handle<StandardMaterial>,
    mat_bus_cream: Handle<StandardMaterial>,
    mat_sports: Handle<StandardMaterial>,
    mat_glass: Handle<StandardMaterial>,
    mat_chrome: Handle<StandardMaterial>,
    mat_headlight: Handle<StandardMaterial>,
    mat_tire: Handle<StandardMaterial>,
    mat_rim: Handle<StandardMaterial>,
    mat_hull_white: Handle<StandardMaterial>,
    mat_hull_red: Handle<StandardMaterial>,
    mat_flag_green: Handle<StandardMaterial>,
    mat_flag_gold: Handle<StandardMaterial>,
    mat_flag_red: Handle<StandardMaterial>,
    mat_shadow: Handle<StandardMaterial>,
}

#[derive(Resource)]
pub(super) struct PolyBridgeSfxBank {
    place: Handle<AudioSource>,
    delete: Handle<AudioSource>,
    snap: Handle<AudioSource>,
    hydraulic: Handle<AudioSource>,
    splash: Handle<AudioSource>,
    victory: Handle<AudioSource>,
}

#[derive(Resource, Default)]
pub(super) struct PolyBridgeSceneState {
    built_level: Option<usize>,
    built_grid: Option<(bool, bool)>,
    active_touch: Option<u64>,
    pinch_dist: Option<f32>,
    pointer_mode: PointerMode,
    last_cursor: Vec2,
    right_dragged: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum PointerMode {
    #[default]
    None,
    BuildDrag,
    OrbitDrag,
}

#[derive(Component)]
pub(super) struct PbStaticRoot;

#[derive(Component)]
pub(super) struct PbDynRoot;

#[derive(Component)]
pub(super) struct PbSkyBackdrop;

// Zero-flicker HUD markers
#[derive(Component)]
pub(super) struct PbHudStressText;
#[derive(Component)]
pub(super) struct PbHudStressSeg(usize);
#[derive(Component)]
pub(super) struct PbHudDragTip;
#[derive(Component)]
pub(super) struct PbHudDragTipText;

// ---- Dynamic 3D Orbit / Zoom / Follow Camera ----

pub(super) fn update_poly_bridge_camera(
    game: &PolyBridgeGame,
    camera: &mut Camera,
    projection: &mut Projection,
    transform: &mut Transform,
    ambient: &mut AmbientLight,
) {
    camera.viewport = None;
    let sunset = game.is_sunset_level();
    camera.clear_color = ClearColorConfig::Custom(if sunset {
        Color::srgb(0.68, 0.44, 0.36)
    } else {
        Color::srgb(0.38, 0.68, 0.88)
    });
    ambient.color = if sunset {
        Color::srgb(1.0, 0.78, 0.62)
    } else {
        Color::srgb(0.80, 0.90, 1.0)
    };
    ambient.brightness = if sunset { 260.0 } else { 280.0 };

    let fov = 34.0_f32.to_radians();
    *projection = Projection::Perspective(PerspectiveProjection {
        fov,
        near: 0.4,
        far: 240.0,
        ..default()
    });

    let lvl = game.level();
    let deck_y = lvl.main_y();
    let base_r = (lvl.world_half_w * 1.48 + 4.8) * game.cam_zoom;
    let focus_x = if game.cam_preset == CameraPreset::Follow3D && !game.cam_manual_orbit {
        game.cam_follow_x
    } else {
        0.35
    };
    let look_at = Vec3::new(focus_x, deck_y + 0.30, 0.0);
    let pitch = game.cam_pitch;
    let yaw = game.cam_yaw;
    let cam_pos = look_at
        + Vec3::new(
            base_r * pitch.cos() * yaw.sin(),
            base_r * pitch.sin() + 0.85,
            base_r * pitch.cos() * yaw.cos(),
        );
    *transform = Transform::from_translation(cam_pos).looking_at(look_at, Vec3::Y);
}

fn cursor_to_bridge_plane(
    camera: &Camera,
    cam_xf: &GlobalTransform,
    cursor_px: Vec2,
    plane_z: f32,
) -> Option<[f32; 2]> {
    let ray = camera.viewport_to_world(cam_xf, cursor_px).ok()?;
    let dz = ray.direction.z;
    if dz.abs() < 1e-4 {
        return None;
    }
    let t = (plane_z - ray.origin.z) / dz;
    if t <= 0.0 {
        return None;
    }
    Some([
        ray.origin.x + ray.direction.x * t,
        ray.origin.y + ray.direction.y * t,
    ])
}

fn pick_joint_screen(
    game: &PolyBridgeGame,
    camera: &Camera,
    cam_xf: &GlobalTransform,
    cursor_px: Vec2,
    max_px: f32,
) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for j in &game.blueprint.joints {
        for z in [TRUSS_HALF_Z + 0.10, -(TRUSS_HALF_Z + 0.10)] {
            if let Ok(sp) = camera.world_to_viewport(cam_xf, Vec3::new(j.pos[0], j.pos[1], z)) {
                let d = sp.distance(cursor_px);
                if d <= max_px && best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, j.id));
                }
            }
        }
    }
    best.map(|(_, id)| id)
}

fn pick_strut_screen(
    game: &PolyBridgeGame,
    camera: &Camera,
    cam_xf: &GlobalTransform,
    cursor_px: Vec2,
    max_px: f32,
) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for st in &game.blueprint.struts {
        let (Some(ai), Some(bi)) = (game.blueprint.joint_idx(st.a), game.blueprint.joint_idx(st.b)) else {
            continue;
        };
        let pa = game.blueprint.joints[ai].pos;
        let pb = game.blueprint.joints[bi].pos;
        for z in [TRUSS_HALF_Z, -TRUSS_HALF_Z] {
            if let (Ok(sa), Ok(sb)) = (
                camera.world_to_viewport(cam_xf, Vec3::new(pa[0], pa[1], z)),
                camera.world_to_viewport(cam_xf, Vec3::new(pb[0], pb[1], z)),
            ) {
                let d = crate::poly_bridge_game::point_to_segment_dist(
                    [cursor_px.x, cursor_px.y],
                    [sa.x, sa.y],
                    [sb.x, sb.y],
                );
                if d <= max_px && best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, st.id));
                }
            }
        }
    }
    best.map(|(_, id)| id)
}

// ---- Procedural PBR Texture Generators (Gatefront-grade surface grain!) ----

fn linear_sampler(repeat: bool) -> ImageSampler {
    let mode = if repeat {
        ImageAddressMode::Repeat
    } else {
        ImageAddressMode::ClampToEdge
    };
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        address_mode_w: mode,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        ..default()
    })
}

fn load_linear_tex(asset_server: &AssetServer, path: &'static str, repeat: bool) -> Handle<Image> {
    asset_server.load_with_settings(path, move |s: &mut ImageLoaderSettings| {
        s.sampler = linear_sampler(repeat);
    })
}

fn hash2(x: u32, y: u32) -> f32 {
    let mut n = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}

fn rgba_repeat_image(w: u32, h: u32, data: Vec<u8>) -> Image {
    let mut img = Image::new(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = linear_sampler(true);
    img
}

fn build_wet_asphalt_image() -> Image {
    let s = 256u32;
    let mut data = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let n1 = hash2(x, y);
            let n2 = hash2(x / 3, y / 3);
            let lane_wear = 1.0 - 0.14 * ((y as f32 / s as f32 * PI * 2.0).sin().abs());
            let base = (46.0 + n1 * 18.0 + n2 * 14.0) * lane_wear;
            data.push(base as u8);
            data.push((base + 4.0) as u8);
            data.push((base + 11.0) as u8);
            data.push(255);
        }
    }
    rgba_repeat_image(s, s, data)
}

fn build_riveted_steel_image() -> Image {
    let s = 256u32;
    let mut data = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let brush = (hash2(x / 8, y) - 0.5) * 20.0;
            let grit = (hash2(x, y) - 0.5) * 8.0;
            // Subtle top/bottom flange highlight & recessed web
            let v = y as f32 / s as f32;
            let flange = if v < 0.18 || v > 0.82 { 22.0 } else { -8.0 };
            // Subtle rivets spaced along beam
            let rx = (x % 48) as f32 - 24.0;
            let ry1 = y as f32 - 42.0;
            let ry2 = y as f32 - 214.0;
            let r_d = (rx * rx + ry1 * ry1).sqrt().min((rx * rx + ry2 * ry2).sqrt());
            let rivet = if r_d < 5.5 { 34.0 } else if r_d < 8.0 { -22.0 } else { 0.0 };
            let b = (168.0 + brush + grit + flange + rivet).clamp(40.0, 245.0);
            data.push((b * 0.94) as u8);
            data.push((b * 0.98) as u8);
            data.push((b * 1.03).min(255.0) as u8);
            data.push(255);
        }
    }
    rgba_repeat_image(s, s, data)
}

fn build_concrete_quay_image() -> Image {
    let s = 256u32;
    let mut data = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let n1 = (hash2(x, y) - 0.5) * 22.0;
            let n2 = (hash2(x / 4, y / 4) - 0.5) * 18.0;
            let seam = if y % 64 < 3 || x % 128 < 2 { -26.0 } else { 0.0 };
            let damp = 1.0 - 0.24 * (y as f32 / s as f32).powf(2.0);
            let b = ((146.0 + n1 + n2 + seam) * damp).clamp(32.0, 220.0);
            data.push(b as u8);
            data.push((b * 1.02).min(255.0) as u8);
            data.push((b * 1.05).min(255.0) as u8);
            data.push(255);
        }
    }
    rgba_repeat_image(s, s, data)
}

fn build_harbor_water_image(sunset: bool) -> Image {
    let s = 256u32;
    let mut data = Vec::with_capacity((s * s * 4) as usize);
    for y in 0..s {
        for x in 0..s {
            let u = x as f32 / s as f32 * PI * 2.0;
            let v = y as f32 / s as f32 * PI * 2.0;
            let ripple = (u * 4.0 + (v * 3.0).sin() * 1.4).sin() * 0.45
                + (v * 7.0 - (u * 3.0).cos() * 1.1).cos() * 0.35
                + (u * 9.0 + v * 5.0).sin() * 0.15
                + (hash2(x / 2, y) - 0.5) * 0.18;
            let k = (ripple * 0.5 + 0.5).clamp(0.0, 1.0);
            let foam_fleck = if k > 0.88 { (k - 0.88) * 1.8 } else { 0.0 };
            let (r, g, b) = if sunset {
                (
                    0.22 + k * 0.20 + foam_fleck * 0.22,
                    0.27 + k * 0.16 + foam_fleck * 0.16,
                    0.28 + k * 0.10 + foam_fleck * 0.10,
                )
            } else {
                (
                    0.06 + k * 0.12 + foam_fleck * 0.30,
                    0.44 + k * 0.18 + foam_fleck * 0.24,
                    0.56 + k * 0.16 + foam_fleck * 0.20,
                )
            };
            data.push((r.clamp(0.0, 1.0) * 255.0) as u8);
            data.push((g.clamp(0.0, 1.0) * 255.0) as u8);
            data.push((b.clamp(0.0, 1.0) * 255.0) as u8);
            data.push(255);
        }
    }
    rgba_repeat_image(s, s, data)
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Subdivided horizontal water surface (in XZ plane, local Y=0) that stays solid
/// around the bridge/piers/vessel and smoothly fades into the WebP harbor panorama.
fn build_faded_water_mesh() -> Mesh {
    let nx = 36usize;
    let nz = 24usize;
    let x_min = -42.0_f32;
    let x_max = 42.0_f32;
    let z_min = -18.0_f32;
    let z_max = 26.0_f32;

    let mut positions = Vec::with_capacity((nx + 1) * (nz + 1));
    let mut normals = Vec::with_capacity((nx + 1) * (nz + 1));
    let mut uvs = Vec::with_capacity((nx + 1) * (nz + 1));
    let mut colors = Vec::with_capacity((nx + 1) * (nz + 1));
    let mut indices = Vec::with_capacity(nx * nz * 6);

    for iz in 0..=nz {
        let vz = iz as f32 / nz as f32;
        let z = z_min + (z_max - z_min) * vz;
        // Solid through bridge & piers (z >= -4.5), smooth fade into panorama behind cranes (z = -4.5 -> -18)
        let alpha_back = smoothstep(-18.0, -4.5, z);
        let alpha_front = 1.0 - smoothstep(16.0, 26.0, z);
        for ix in 0..=nx {
            let vx = ix as f32 / nx as f32;
            let x = x_min + (x_max - x_min) * vx;
            let alpha_side = 1.0 - smoothstep(20.0, 42.0, x.abs());
            let a = (alpha_back * alpha_front * alpha_side * 0.94).clamp(0.0, 0.94);
            positions.push([x, 0.0, z]);
            normals.push([0.0, 1.0, 0.0]);
            uvs.push([(x - x_min) / 14.0, (z - z_min) / 14.0]);
            colors.push([1.0, 1.0, 1.0, a]);
        }
    }
    let stride = (nx + 1) as u32;
    for iz in 0..nz {
        for ix in 0..nx {
            let i0 = iz as u32 * stride + ix as u32;
            indices.extend_from_slice(&[i0, i0 + stride, i0 + 1, i0 + 1, i0 + stride, i0 + stride + 1]);
        }
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

// ---- 128×128 Shaded Material Icons & Star Icon ----

fn set_px(buf: &mut [u8], size: usize, x: i32, y: i32, col: [u8; 4]) {
    if x < 0 || y < 0 || x >= size as i32 || y >= size as i32 {
        return;
    }
    let idx = (y as usize * size + x as usize) * 4;
    let a = col[3] as f32 / 255.0;
    for c in 0..3 {
        buf[idx + c] = (buf[idx + c] as f32 * (1.0 - a) + col[c] as f32 * a) as u8;
    }
    buf[idx + 3] = (buf[idx + 3] as f32 + col[3] as f32 * (1.0 - buf[idx + 3] as f32 / 255.0))
        .min(255.0) as u8;
}

fn draw_line_px(buf: &mut [u8], size: usize, p0: [f32; 2], p1: [f32; 2], r: f32, col: [u8; 4]) {
    let abx = p1[0] - p0[0];
    let aby = p1[1] - p0[1];
    let len2 = abx * abx + aby * aby;
    for y in 0..size {
        for x in 0..size {
            let t = if len2 > 1e-4 {
                (((x as f32 - p0[0]) * abx + (y as f32 - p0[1]) * aby) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = ((x as f32 - (p0[0] + abx * t)).powi(2) + (y as f32 - (p0[1] + aby * t)).powi(2)).sqrt();
            if d <= r + 1.0 {
                let aa = ((r + 1.0 - d) / 1.4).clamp(0.0, 1.0);
                set_px(buf, size, x as i32, y as i32, [col[0], col[1], col[2], (col[3] as f32 * aa) as u8]);
            }
        }
    }
}

fn draw_circle_px(buf: &mut [u8], size: usize, cx: f32, cy: f32, r: f32, col: [u8; 4]) {
    for y in 0..size {
        for x in 0..size {
            let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt();
            if d <= r + 1.0 {
                let aa = ((r + 1.0 - d) / 1.4).clamp(0.0, 1.0);
                set_px(buf, size, x as i32, y as i32, [col[0], col[1], col[2], (col[3] as f32 * aa) as u8]);
            }
        }
    }
}

fn build_mat_icon(kind: MaterialKind) -> Image {
    let s = 128usize;
    let mut buf = vec![0u8; s * s * 4];
    match kind {
        MaterialKind::Road => {
            for y in 36..102 {
                let t = (y - 36) as f32 / 65.0;
                let half = 28.0 + t * 26.0;
                for x in (64.0 - half - 4.0) as i32..=(64.0 + half + 4.0) as i32 {
                    let curb = (x as f32 - 64.0).abs() > half - 4.5;
                    let col = if curb {
                        if (y / 10) % 2 == 0 { [244, 194, 42, 255] } else { [34, 38, 46, 255] }
                    } else {
                        [56 + (t * 14.0) as u8, 64 + (t * 12.0) as u8, 76 + (t * 10.0) as u8, 255]
                    };
                    set_px(&mut buf, s, x, y as i32, col);
                }
            }
            draw_line_px(&mut buf, s, [64.0, 46.0], [64.0, 62.0], 3.2, [252, 238, 198, 255]);
            draw_line_px(&mut buf, s, [64.0, 74.0], [64.0, 89.0], 3.6, [252, 238, 198, 255]);
        }
        MaterialKind::Wood => {
            draw_line_px(&mut buf, s, [26.0, 94.0], [104.0, 46.0], 17.0, [98, 60, 28, 255]);
            draw_line_px(&mut buf, s, [24.0, 86.0], [102.0, 38.0], 15.0, [196, 136, 72, 255]);
            draw_line_px(&mut buf, s, [24.0, 80.0], [100.0, 33.0], 7.5, [224, 168, 102, 255]);
            draw_circle_px(&mut buf, s, 32.0, 80.0, 4.5, [198, 208, 218, 255]);
            draw_circle_px(&mut buf, s, 96.0, 41.0, 4.5, [198, 208, 218, 255]);
        }
        MaterialKind::Steel => {
            draw_line_px(&mut buf, s, [28.0, 94.0], [102.0, 42.0], 18.0, [64, 78, 94, 255]);
            draw_line_px(&mut buf, s, [24.0, 88.0], [98.0, 36.0], 15.0, [138, 158, 178, 255]);
            draw_line_px(&mut buf, s, [24.0, 82.0], [94.0, 33.0], 6.0, [192, 212, 230, 255]);
            draw_circle_px(&mut buf, s, 38.0, 78.0, 3.8, [224, 236, 246, 255]);
            draw_circle_px(&mut buf, s, 64.0, 60.0, 3.8, [224, 236, 246, 255]);
            draw_circle_px(&mut buf, s, 90.0, 42.0, 3.8, [224, 236, 246, 255]);
        }
        MaterialKind::Cable => {
            for r_loop in [34.0_f32, 23.0, 13.0] {
                for i in 0..56 {
                    let a0 = (i as f32 / 56.0) * PI * 2.0;
                    let a1 = ((i + 1) as f32 / 56.0) * PI * 2.0;
                    draw_line_px(&mut buf, s, [64.0 + a0.cos() * r_loop, 66.0 + a0.sin() * (r_loop * 0.72)], [64.0 + a1.cos() * r_loop, 66.0 + a1.sin() * (r_loop * 0.72)], 5.2, [66, 78, 92, 255]);
                    draw_line_px(&mut buf, s, [64.0 + a0.cos() * r_loop, 64.0 + a0.sin() * (r_loop * 0.72)], [64.0 + a1.cos() * r_loop, 64.0 + a1.sin() * (r_loop * 0.72)], 2.6, [168, 186, 204, 255]);
                }
            }
        }
        MaterialKind::Hydraulic => {
            draw_line_px(&mut buf, s, [28.0, 96.0], [100.0, 32.0], 7.0, [74, 88, 104, 255]);
            draw_line_px(&mut buf, s, [28.0, 96.0], [100.0, 32.0], 4.2, [226, 238, 248, 255]);
            draw_line_px(&mut buf, s, [28.0, 96.0], [68.0, 60.0], 13.5, [28, 98, 148, 255]);
            draw_line_px(&mut buf, s, [28.0, 95.0], [68.0, 59.0], 10.5, [48, 166, 234, 255]);
            draw_line_px(&mut buf, s, [28.0, 91.0], [66.0, 57.0], 4.0, [138, 218, 255, 255]);
            draw_circle_px(&mut buf, s, 28.0, 96.0, 10.0, [238, 245, 250, 255]);
            draw_circle_px(&mut buf, s, 28.0, 96.0, 4.5, [62, 76, 92, 255]);
            draw_circle_px(&mut buf, s, 100.0, 32.0, 10.0, [238, 245, 250, 255]);
            draw_circle_px(&mut buf, s, 100.0, 32.0, 4.5, [62, 76, 92, 255]);
        }
    }
    rgba_repeat_image(s as u32, s as u32, buf)
}

fn build_star_icon() -> Image {
    let s = 128usize;
    let mut buf = vec![0u8; s * s * 4];
    for y in 0..s {
        for x in 0..s {
            let dx = x as f32 - 64.0;
            let dy = y as f32 - 64.0;
            let ang = dy.atan2(dx) + PI * 0.5;
            let sector = ((ang.rem_euclid(PI * 2.0 / 5.0)) - PI / 5.0).abs();
            let r = (dx * dx + dy * dy).sqrt();
            let r_edge = 23.0 / ((sector * 1.45).cos().max(0.38));
            if r <= r_edge + 1.0 {
                let fill = if r <= r_edge - 4.0 {
                    if dy < -4.0 { [255, 232, 104, 255] } else { [252, 198, 52, 255] }
                } else {
                    [196, 128, 22, 255]
                };
                set_px(&mut buf, s, x as i32, y as i32, fill);
            }
        }
    }
    rgba_repeat_image(s as u32, s as u32, buf)
}

fn build_ring_mesh(segments: usize, inner: f32, outer: f32) -> Mesh {
    let mut positions = Vec::with_capacity((segments + 1) * 2);
    let mut normals = Vec::with_capacity((segments + 1) * 2);
    let mut uvs = Vec::with_capacity((segments + 1) * 2);
    let mut indices = Vec::with_capacity(segments * 6);
    for i in 0..=segments {
        let a = (i as f32 / segments as f32) * PI * 2.0;
        let (sa, ca) = a.sin_cos();
        positions.push([ca * inner, sa * inner, 0.0]);
        positions.push([ca * outer, sa * outer, 0.0]);
        normals.push([0.0, 0.0, 1.0]);
        normals.push([0.0, 0.0, 1.0]);
        uvs.push([i as f32 / segments as f32, 0.0]);
        uvs.push([i as f32 / segments as f32, 1.0]);
        if i < segments {
            let b = (i * 2) as u32;
            indices.extend_from_slice(&[b, b + 1, b + 2, b + 2, b + 1, b + 3]);
        }
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn synth_wav(dur_s: f32, mut f: impl FnMut(f32, f32) -> f32) -> AudioSource {
    let sr = 22050u32;
    let count = (dur_s * sr as f32) as usize;
    let mut bytes = Vec::with_capacity(44 + count * 2);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&((36 + count * 2) as u32).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&sr.to_le_bytes());
    bytes.extend_from_slice(&(sr * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&((count * 2) as u32).to_le_bytes());
    for i in 0..count {
        let t = i as f32 / sr as f32;
        let s = (f(t, t / dur_s).clamp(-1.0, 1.0) * 32000.0) as i16;
        bytes.extend_from_slice(&s.to_le_bytes());
    }
    AudioSource { bytes: bytes.into() }
}

pub(super) fn setup_poly_bridge_assets(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
) {
    // Load real Gatefront WebP panoramas & riveted oak wood grain texture!
    let coast_day = load_linear_tex(&asset_server, "gatefront_web/coast_day.webp", false);
    let coast_sunset = load_linear_tex(&asset_server, "gatefront_web/coast_boss.webp", false);
    let wood_tex = load_linear_tex(&asset_server, "builders/island-wood-v3.png", true);

    let asphalt_tex = images.add(build_wet_asphalt_image());
    let steel_tex = images.add(build_riveted_steel_image());
    let concrete_tex = images.add(build_concrete_quay_image());
    let water_day_tex = images.add(build_harbor_water_image(false));
    let water_sun_tex = images.add(build_harbor_water_image(true));

    let pbr = |color: Color, rough: f32, metal: f32| StandardMaterial {
        base_color: color,
        perceptual_roughness: rough,
        metallic: metal,
        ..default()
    };
    let unlit_alpha = |color: Color| StandardMaterial {
        base_color: color,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        ..default()
    };

    commands.insert_resource(PolyBridgeAssets {
        ico_road: images.add(build_mat_icon(MaterialKind::Road)),
        ico_wood: images.add(build_mat_icon(MaterialKind::Wood)),
        ico_steel: images.add(build_mat_icon(MaterialKind::Steel)),
        ico_cable: images.add(build_mat_icon(MaterialKind::Cable)),
        ico_hydraulic: images.add(build_mat_icon(MaterialKind::Hydraulic)),
        ico_star: images.add(build_star_icon()),
        quad: meshes.add(Rectangle::new(1.0, 1.0)),
        cube: meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
        cyl: meshes.add(Cylinder::new(0.5, 1.0).mesh().resolution(16)),
        disc: meshes.add(build_ring_mesh(28, 0.0, 1.0)),
        ring: meshes.add(build_ring_mesh(64, 0.96, 1.0)),
        water_mesh: meshes.add(build_faded_water_mesh()),
        mat_sky_day: materials.add(StandardMaterial {
            base_color_texture: Some(coast_day),
            unlit: true,
            ..default()
        }),
        mat_sky_sunset: materials.add(StandardMaterial {
            base_color_texture: Some(coast_sunset),
            unlit: true,
            ..default()
        }),
        mat_water_day: materials.add(StandardMaterial {
            base_color: Color::srgba(0.92, 0.98, 1.0, 0.96),
            base_color_texture: Some(water_day_tex),
            perceptual_roughness: 0.90,
            reflectance: 0.04,
            metallic: 0.0,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        mat_water_sunset: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.90, 0.80, 0.94),
            base_color_texture: Some(water_sun_tex),
            perceptual_roughness: 0.92,
            reflectance: 0.04,
            metallic: 0.0,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        mat_foam: materials.add(unlit_alpha(Color::srgba(0.86, 0.97, 1.0, 0.48))),
        mat_concrete: materials.add(StandardMaterial {
            base_color: Color::srgb(0.82, 0.84, 0.86),
            base_color_texture: Some(concrete_tex.clone()),
            perceptual_roughness: 0.82,
            metallic: 0.06,
            ..default()
        }),
        mat_concrete_top: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.95, 0.96),
            base_color_texture: Some(concrete_tex.clone()),
            perceptual_roughness: 0.76,
            metallic: 0.08,
            ..default()
        }),
        mat_concrete_wet: materials.add(StandardMaterial {
            base_color: Color::srgb(0.46, 0.50, 0.54),
            base_color_texture: Some(concrete_tex),
            perceptual_roughness: 0.48,
            metallic: 0.12,
            ..default()
        }),
        mat_piling: materials.add(pbr(Color::srgb(0.32, 0.36, 0.41), 0.68, 0.24)),
        mat_asphalt: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(asphalt_tex),
            perceptual_roughness: 0.42,
            metallic: 0.16,
            ..default()
        }),
        mat_asphalt_side: materials.add(pbr(Color::srgb(0.14, 0.17, 0.21), 0.52, 0.48)),
        mat_hazard_yellow: materials.add(pbr(Color::srgb(0.96, 0.76, 0.14), 0.44, 0.12)),
        mat_hazard_dark: materials.add(pbr(Color::srgb(0.14, 0.16, 0.20), 0.56, 0.18)),
        mat_dash: materials.add(unlit_alpha(Color::srgba(0.96, 0.94, 0.86, 0.92))),
        mat_wood: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.88, 0.78),
            base_color_texture: Some(wood_tex),
            perceptual_roughness: 0.72,
            metallic: 0.04,
            ..default()
        }),
        mat_steel: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.84, 0.92),
            base_color_texture: Some(steel_tex.clone()),
            perceptual_roughness: 0.34,
            metallic: 0.62,
            ..default()
        }),
        mat_steel_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.36, 0.42, 0.49),
            base_color_texture: Some(steel_tex.clone()),
            perceptual_roughness: 0.42,
            metallic: 0.58,
            ..default()
        }),
        mat_cable: materials.add(pbr(Color::srgb(0.70, 0.76, 0.84), 0.24, 0.84)),
        mat_hyd_barrel: materials.add(pbr(Color::srgb(0.14, 0.56, 0.88), 0.26, 0.48)),
        mat_hyd_rod: materials.add(pbr(Color::srgb(0.86, 0.90, 0.94), 0.14, 0.92)),
        mat_anchor_red: materials.add(pbr(Color::srgb(0.86, 0.22, 0.17), 0.36, 0.32)),
        mat_anchor_cream: materials.add(pbr(Color::srgb(0.98, 0.92, 0.86), 0.45, 0.12)),
        mat_joint_white: materials.add(pbr(Color::srgb(0.92, 0.94, 0.97), 0.38, 0.24)),
        mat_joint_ring: materials.add(pbr(Color::srgb(0.18, 0.23, 0.29), 0.40, 0.56)),
        mat_split_amber: materials.add(pbr(Color::srgb(0.96, 0.68, 0.14), 0.32, 0.38)),
        // Stress PBR materials retain brushed steel rivet texture!
        mat_stress_green: materials.add(StandardMaterial {
            base_color: Color::srgb(0.26, 0.80, 0.36),
            base_color_texture: Some(steel_tex.clone()),
            perceptual_roughness: 0.40,
            metallic: 0.38,
            ..default()
        }),
        mat_stress_yellow: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.76, 0.18),
            base_color_texture: Some(steel_tex.clone()),
            perceptual_roughness: 0.38,
            metallic: 0.36,
            ..default()
        }),
        mat_stress_orange: materials.add(StandardMaterial {
            base_color: Color::srgb(0.98, 0.44, 0.14),
            base_color_texture: Some(steel_tex.clone()),
            emissive: Color::srgb(0.16, 0.05, 0.01).into(),
            perceptual_roughness: 0.36,
            metallic: 0.36,
            ..default()
        }),
        mat_stress_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.18, 0.15),
            base_color_texture: Some(steel_tex),
            emissive: Color::srgb(0.32, 0.04, 0.03).into(),
            perceptual_roughness: 0.34,
            metallic: 0.36,
            ..default()
        }),
        mat_grid_minor: materials.add(unlit_alpha(Color::srgba(0.92, 0.97, 1.0, 0.18))),
        mat_grid_major: materials.add(unlit_alpha(Color::srgba(0.92, 0.97, 1.0, 0.34))),
        mat_grid_dot: materials.add(unlit_alpha(Color::srgba(0.95, 0.99, 1.0, 0.34))),
        mat_ghost_fill: materials.add(unlit_alpha(Color::srgba(0.22, 0.86, 0.98, 0.84))),
        mat_ghost_line: materials.add(unlit_alpha(Color::srgba(1.0, 1.0, 1.0, 0.88))),
        mat_range_fill: materials.add(unlit_alpha(Color::srgba(0.22, 0.84, 0.98, 0.11))),
        mat_range_edge: materials.add(unlit_alpha(Color::srgba(0.18, 0.78, 0.96, 0.90))),
        mat_invalid_fill: materials.add(unlit_alpha(Color::srgba(0.94, 0.25, 0.22, 0.82))),
        mat_pickup: materials.add(pbr(Color::srgb(0.82, 0.19, 0.15), 0.26, 0.34)),
        mat_truck_box: materials.add(pbr(Color::srgb(0.90, 0.64, 0.16), 0.44, 0.22)),
        mat_truck_rib: materials.add(pbr(Color::srgb(0.70, 0.48, 0.11), 0.48, 0.28)),
        mat_truck_cab: materials.add(pbr(Color::srgb(0.14, 0.46, 0.80), 0.26, 0.42)),
        mat_bus_red: materials.add(pbr(Color::srgb(0.78, 0.17, 0.15), 0.28, 0.32)),
        mat_bus_cream: materials.add(pbr(Color::srgb(0.92, 0.90, 0.84), 0.46, 0.10)),
        mat_sports: materials.add(pbr(Color::srgb(0.08, 0.68, 0.88), 0.18, 0.56)),
        mat_glass: materials.add(pbr(Color::srgb(0.42, 0.72, 0.90), 0.08, 0.65)),
        mat_chrome: materials.add(pbr(Color::srgb(0.84, 0.88, 0.92), 0.16, 0.92)),
        mat_headlight: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.96, 0.76),
            emissive: Color::srgb(0.85, 0.76, 0.40).into(),
            ..default()
        }),
        mat_tire: materials.add(pbr(Color::srgb(0.11, 0.13, 0.16), 0.88, 0.0)),
        mat_rim: materials.add(pbr(Color::srgb(0.78, 0.82, 0.86), 0.22, 0.84)),
        mat_hull_white: materials.add(pbr(Color::srgb(0.92, 0.95, 0.98), 0.34, 0.16)),
        mat_hull_red: materials.add(pbr(Color::srgb(0.80, 0.19, 0.16), 0.42, 0.14)),
        mat_flag_green: materials.add(pbr(Color::srgb(0.18, 0.72, 0.32), 0.62, 0.0)),
        mat_flag_gold: materials.add(pbr(Color::srgb(0.94, 0.70, 0.16), 0.55, 0.10)),
        mat_flag_red: materials.add(pbr(Color::srgb(0.88, 0.22, 0.18), 0.52, 0.0)),
        mat_shadow: materials.add(unlit_alpha(Color::srgba(0.03, 0.06, 0.10, 0.36))),
    });

    commands.insert_resource(PolyBridgeSfxBank {
        place: audio_sources.add(synth_wav(0.08, |t, u| (1.0 - u) * (t * 620.0 * PI * 2.0).sin() * 0.32)),
        delete: audio_sources.add(synth_wav(0.09, |t, u| (1.0 - u) * (t * (380.0 - 180.0 * u) * PI * 2.0).sin() * 0.25)),
        snap: audio_sources.add(synth_wav(0.18, |t, u| (1.0 - u).powf(2.0) * ((t * 1450.0).sin() * (t * 310.0).cos()).signum() * 0.42)),
        hydraulic: audio_sources.add(synth_wav(0.32, |t, u| (u * PI).sin() * (t * (140.0 + 35.0 * u) * PI * 2.0).sin() * 0.16)),
        splash: audio_sources.add(synth_wav(0.45, |t, u| (1.0 - u).powf(1.5) * (((t * 9123.7).sin() * 43758.5).fract() * 2.0 - 1.0) * 0.30)),
        victory: audio_sources.add(synth_wav(0.55, |t, u| {
            let freq = if u < 0.33 { 523.25 } else if u < 0.66 { 659.25 } else { 783.99 };
            (1.0 - u * 0.7) * (t * freq * PI * 2.0).sin() * 0.28
        })),
    });

    commands.init_resource::<PolyBridgeSceneState>();
}

// ---- 3D Mesh Spawning Helpers ----

fn spawn_box(
    p: &mut ChildSpawnerCommands,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    pos: Vec3,
    scale: Vec3,
    rot_z: f32,
) {
    p.spawn((
        Mesh3d(mesh.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation(pos)
            .with_rotation(Quat::from_rotation_z(rot_z))
            .with_scale(scale),
    ));
}

fn spawn_beam_3d_any(
    p: &mut ChildSpawnerCommands,
    cube: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    a: Vec3,
    b: Vec3,
    thick_y: f32,
    thick_z: f32,
) {
    let d = b - a;
    let len = d.length();
    if len < 1e-4 {
        return;
    }
    let dir = d / len;
    let rot = Quat::from_rotation_arc(Vec3::X, dir);
    p.spawn((
        Mesh3d(cube.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation((a + b) * 0.5)
            .with_rotation(rot)
            .with_scale(Vec3::new(len, thick_y, thick_z)),
    ));
}

fn spawn_cyl_z(
    p: &mut ChildSpawnerCommands,
    cyl: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    pos: Vec3,
    diameter: f32,
    depth_z: f32,
) {
    p.spawn((
        Mesh3d(cyl.clone()),
        MeshMaterial3d(mat.clone()),
        Transform::from_translation(pos)
            .with_rotation(Quat::from_rotation_x(PI * 0.5))
            .with_scale(Vec3::new(diameter, depth_z, diameter)),
    ));
}

fn spawn_hazard_curbs_3d(
    p: &mut ChildSpawnerCommands,
    a: &PolyBridgeAssets,
    cx: f32,
    y: f32,
    len: f32,
    ang: f32,
    half_z: f32,
) {
    let seg_len = 0.54_f32;
    let count = ((len / seg_len).round() as usize).max(2);
    let step = len / count as f32;
    let (sa, ca) = ang.sin_cos();
    for i in 0..count {
        let local_x = -len * 0.5 + (i as f32 + 0.5) * step;
        let mat = if i % 2 == 0 { &a.mat_hazard_yellow } else { &a.mat_hazard_dark };
        for sz in [-half_z, half_z] {
            let pos = Vec3::new(cx + local_x * ca, y + local_x * sa, sz);
            spawn_box(p, &a.cube, mat, pos, Vec3::new(step + 0.004, 0.16, 0.24), ang);
        }
    }
}

fn spawn_deck_approach_3d(p: &mut ChildSpawnerCommands, a: &PolyBridgeAssets, seg: &DeckSeg, is_left: bool) {
    let w = (seg.x1 - seg.x0).abs();
    let cx = 0.5 * (seg.x0 + seg.x1);
    spawn_box(p, &a.cube, &a.mat_asphalt, Vec3::new(cx, seg.y - 0.14, 0.0), Vec3::new(w, 0.28, DECK_DEPTH_Z), 0.0);
    spawn_box(p, &a.cube, &a.mat_asphalt_side, Vec3::new(cx, seg.y - 0.34, 0.0), Vec3::new(w, 0.14, DECK_DEPTH_Z + 0.08), 0.0);
    // Crisp 3D alternating yellow-black hazard curb blocks along both edges
    spawn_hazard_curbs_3d(p, a, cx, seg.y + 0.06, w, 0.0, DECK_DEPTH_Z * 0.47);
    let mut dx = seg.x0 + 0.65;
    while dx < seg.x1 - 0.5 {
        p.spawn((
            Mesh3d(a.quad.clone()),
            MeshMaterial3d(a.mat_dash.clone()),
            Transform::from_xyz(dx, seg.y + 0.018, 0.0)
                .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                .with_scale(Vec3::new(0.76, 0.14, 1.0)),
        ));
        dx += 1.48;
    }
    // Steel flagpole pennant
    let fx = if is_left { seg.x1 - 0.42 } else { seg.x0 + 0.42 };
    p.spawn((
        Mesh3d(a.cyl.clone()),
        MeshMaterial3d(a.mat_chrome.clone()),
        Transform::from_xyz(fx, seg.y + 0.78, -DECK_DEPTH_Z * 0.46).with_scale(Vec3::new(0.08, 1.56, 0.08)),
    ));
    spawn_box(
        p,
        &a.cube,
        if is_left { &a.mat_flag_green } else { &a.mat_flag_gold },
        Vec3::new(fx + 0.32, seg.y + 1.32, -DECK_DEPTH_Z * 0.46),
        Vec3::new(0.64, 0.32, 0.04),
        0.0,
    );
}

// ---- Sync True 3D Industrial Harbor World ----

pub(super) fn sync_poly_bridge_3d(
    mut commands: Commands,
    s: Res<Session>,
    assets: Option<Res<PolyBridgeAssets>>,
    cameras: Query<&GlobalTransform, With<Camera3d>>,
    mut state: ResMut<PolyBridgeSceneState>,
    static_q: Query<Entity, With<PbStaticRoot>>,
    dyn_q: Query<Entity, With<PbDynRoot>>,
    mut sky_q: Query<&mut Transform, With<PbSkyBackdrop>>,
) {
    let Some(a) = assets else {
        return;
    };
    if s.mode != GameMode::PolyBridge || s.library_open {
        for e in &static_q {
            commands.entity(e).despawn();
        }
        for e in &dyn_q {
            commands.entity(e).despawn();
        }
        state.built_level = None;
        state.built_grid = None;
        return;
    }

    let g = &s.poly_bridge;
    let lvl = g.level();
    let grid_key = (g.grid_snap, g.is_simulating());
    let sunset = g.is_sunset_level();

    if state.built_level != Some(g.level_idx) || state.built_grid != Some(grid_key) {
        for e in &static_q {
            commands.entity(e).despawn();
        }
        state.built_level = Some(g.level_idx);
        state.built_grid = Some(grid_key);

        let wy = lvl.water_y;
        let lx = lvl.main_left_x();
        let rx = lvl.main_right_x();
        let deck_y = lvl.main_y();

        commands
            .spawn((PbStaticRoot, Transform::default(), Visibility::Visible))
            .with_children(|p| {
                // Balanced outdoor industrial lighting (matched to daylight/sunset panorama!)
                let (key_col, key_lux, fill_col, fill_lux) = if sunset {
                    (Color::srgb(1.0, 0.72, 0.44), 4_800.0, Color::srgb(0.68, 0.56, 0.76), 1_450.0)
                } else {
                    (Color::srgb(1.0, 0.96, 0.88), 5_400.0, Color::srgb(0.62, 0.84, 1.0), 1_650.0)
                };
                p.spawn((
                    DirectionalLight {
                        color: key_col,
                        illuminance: key_lux,
                        shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(-16.0, 22.0, 18.0).looking_at(Vec3::ZERO, Vec3::Y),
                ));
                p.spawn((
                    DirectionalLight {
                        color: fill_col,
                        illuminance: fill_lux,
                        shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(18.0, 10.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
                ));
                p.spawn((
                    DirectionalLight {
                        color: Color::srgb(1.0, 0.90, 0.78),
                        illuminance: 950.0,
                        shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.0, 8.0, -24.0).looking_at(Vec3::ZERO, Vec3::Y),
                ));

                // Camera-tracked seamless WebP harbor panorama (updated every frame!)
                p.spawn((
                    PbSkyBackdrop,
                    Mesh3d(a.quad.clone()),
                    MeshMaterial3d(if sunset { a.mat_sky_sunset.clone() } else { a.mat_sky_day.clone() }),
                    Transform::from_xyz(0.0, 0.0, -90.0).with_scale(Vec3::new(196.0, 96.0, 1.0)),
                ));

                // Horizon-faded textured harbor water plane (solid under bridge/piers, fades smoothly into panorama!)
                let water_mat = if sunset { &a.mat_water_sunset } else { &a.mat_water_day };
                p.spawn((
                    Mesh3d(a.water_mesh.clone()),
                    MeshMaterial3d(water_mat.clone()),
                    Transform::from_xyz(0.0, wy, 0.0),
                ));

                // Left & Right 3D weathered concrete harbor bulkheads cleanly seated at the waterline!
                for &(sign, edge_x) in &[(-1.0_f32, lx), (1.0_f32, rx)] {
                    let quay_w = 13.0;
                    let quay_cx = edge_x + sign * (quay_w * 0.5);
                    let base_y = wy - 0.06;
                    let total_h = (deck_y - 0.30 - base_y).max(2.6);
                    let body_cy = base_y + total_h * 0.5;
                    // Main concrete bulkhead stopping cleanly at waterline (no ghostly underwater cube!)
                    spawn_box(p, &a.cube, &a.mat_concrete, Vec3::new(quay_cx, body_cy, 0.0), Vec3::new(quay_w, total_h, 7.6), 0.0);
                    // Top concrete promenade deck apron seated cleanly BELOW the wet asphalt approach road
                    spawn_box(p, &a.cube, &a.mat_concrete_top, Vec3::new(quay_cx, deck_y - 0.21, 0.0), Vec3::new(quay_w + 0.35, 0.26, 8.0), 0.0);
                    // Damp dark concrete waterline band + crisp white sea foam skirt
                    spawn_box(p, &a.cube, &a.mat_concrete_wet, Vec3::new(quay_cx, wy + 0.30, 0.0), Vec3::new(quay_w + 0.14, 0.72, 7.72), 0.0);
                    p.spawn((
                        Mesh3d(a.quad.clone()),
                        MeshMaterial3d(a.mat_foam.clone()),
                        Transform::from_xyz(quay_cx, wy + 0.04, 0.0)
                            .with_rotation(Quat::from_rotation_x(-PI * 0.5))
                            .with_scale(Vec3::new(quay_w + 1.5, 9.2, 1.0)),
                    ));
                    // Vertical ribbed concrete structural pilings along front & back quay walls
                    let piling_h = (deck_y - 0.14 - base_y).max(2.8);
                    let piling_cy = base_y + piling_h * 0.5;
                    for ox in [0.55, 2.8, 5.2, 7.6] {
                        for pz in [-3.82, 3.82] {
                            spawn_box(p, &a.cube, &a.mat_piling, Vec3::new(edge_x + sign * ox, piling_cy, pz), Vec3::new(0.58, piling_h, 0.36), 0.0);
                        }
                    }
                    // Heavy inner pier seats directly supporting the bridge anchor brackets
                    for pz in [-TRUSS_HALF_Z, TRUSS_HALF_Z] {
                        spawn_box(p, &a.cube, &a.mat_piling, Vec3::new(edge_x - sign * 0.12, piling_cy, pz), Vec3::new(1.36, piling_h, 1.02), 0.0);
                    }
                }

                // Concrete center island pier (Level 12)
                for pier in &lvl.center_piers {
                    let cx = 0.5 * (pier.x0 + pier.x1);
                    let w = pier.x1 - pier.x0;
                    let base_y = wy - 0.06;
                    let ph = (pier.y - 0.08 - base_y).max(1.5);
                    spawn_box(p, &a.cube, &a.mat_concrete, Vec3::new(cx, base_y + ph * 0.5, 0.0), Vec3::new(w + 0.5, ph, 5.4), 0.0);
                    spawn_box(p, &a.cube, &a.mat_concrete_top, Vec3::new(cx, pier.y - 0.04, 0.0), Vec3::new(w + 0.7, 0.22, 5.7), 0.0);
                }

                // Approach highways on both bulkheads
                for seg in &lvl.left_decks {
                    spawn_deck_approach_3d(p, &a, seg, true);
                }
                for seg in &lvl.right_decks {
                    spawn_deck_approach_3d(p, &a, seg, false);
                }

                // Subtle blueprint grid across buildable canyon span (in Build mode only for clean 3D Sim view!)
                if g.grid_snap && !g.is_simulating() {
                    let gx0 = (lx - 1.0).floor() as i32;
                    let gx1 = (rx + 1.0).ceil() as i32;
                    let gy0 = (wy + 0.4).floor() as i32;
                    let gy1 = (deck_y + 5.0).ceil() as i32;
                    let span_h = (gy1 - gy0) as f32;
                    let span_w = (gx1 - gx0) as f32;
                    let mid_x = 0.5 * (gx0 + gx1) as f32;
                    let mid_y = 0.5 * (gy0 + gy1) as f32;
                    for gx in gx0..=gx1 {
                        let mat = if gx % 2 == 0 { &a.mat_grid_major } else { &a.mat_grid_minor };
                        spawn_box(p, &a.quad, mat, Vec3::new(gx as f32, mid_y, -1.95), Vec3::new(if gx % 2 == 0 { 0.04 } else { 0.022 }, span_h, 1.0), 0.0);
                    }
                    for gy in gy0..=gy1 {
                        let mat = if gy % 2 == 0 { &a.mat_grid_major } else { &a.mat_grid_minor };
                        spawn_box(p, &a.quad, mat, Vec3::new(mid_x, gy as f32, -1.95), Vec3::new(span_w, if gy % 2 == 0 { 0.04 } else { 0.022 }, 1.0), 0.0);
                    }
                    for gx in gx0..=gx1 {
                        for gy in gy0..=gy1 {
                            spawn_box(p, &a.disc, &a.mat_grid_dot, Vec3::new(gx as f32, gy as f32, -1.92), Vec3::splat(0.06), 0.0);
                        }
                    }
                }
            });
    }

    // Keep panorama billboard seamlessly locked behind camera at all orbit angles & zooms!
    if let Ok(cam_xf) = cameras.single() {
        let cam_pos = cam_xf.translation();
        let cam_fwd = cam_xf.forward().as_vec3();
        let cam_rot = cam_xf.to_scale_rotation_translation().1;
        for mut sky_tf in &mut sky_q {
            sky_tf.translation = cam_pos + cam_fwd * 92.0 + Vec3::new(0.0, 4.2, 0.0);
            sky_tf.rotation = cam_rot;
            sky_tf.scale = Vec3::new(152.0, 68.0, 1.0);
        }
    }

    // Rebuild dynamic frame entities (dual-plane 3D bridge, X-bracing portals, joints, drag, vehicles, vessel)
    for e in &dyn_q {
        commands.entity(e).despawn();
    }

    commands
        .spawn((PbDynRoot, Transform::default(), Visibility::Visible))
        .with_children(|p| {
            let deck_y = lvl.main_y();

            let draw_strut_3d = |p: &mut ChildSpawnerCommands, pa: [f32; 2], pb: [f32; 2], mat: MaterialKind, stress: Option<f32>| {
                let dx = pb[0] - pa[0];
                let dy = pb[1] - pa[1];
                let len = (dx * dx + dy * dy).sqrt();
                if len < 1e-4 {
                    return;
                }
                let ang = dy.atan2(dx);
                let mx = 0.5 * (pa[0] + pb[0]);
                let my = 0.5 * (pa[1] + pb[1]);
                let stress_mat = stress.map(|st| {
                    if st < 0.45 {
                        &a.mat_stress_green
                    } else if st < 0.72 {
                        &a.mat_stress_yellow
                    } else if st < 0.88 {
                        &a.mat_stress_orange
                    } else {
                        &a.mat_stress_red
                    }
                });

                match mat {
                    MaterialKind::Road => {
                        let (sa, ca) = ang.sin_cos();
                        spawn_box(p, &a.cube, &a.mat_asphalt, Vec3::new(mx, my - 0.14, 0.0), Vec3::new(len, 0.28, DECK_DEPTH_Z), ang);
                        spawn_box(p, &a.cube, stress_mat.unwrap_or(&a.mat_asphalt_side), Vec3::new(mx, my - 0.34, 0.0), Vec3::new(len, 0.14, DECK_DEPTH_Z + 0.06), ang);
                        spawn_hazard_curbs_3d(p, &a, mx - sa * 0.06, my + ca * 0.06, len, ang, TRUSS_HALF_Z);
                        p.spawn((
                            Mesh3d(a.quad.clone()),
                            MeshMaterial3d(a.mat_dash.clone()),
                            Transform::from_xyz(mx - sa * 0.018, my + ca * 0.018, 0.0)
                                .with_rotation(Quat::from_rotation_z(ang) * Quat::from_rotation_x(-PI * 0.5))
                                .with_scale(Vec3::new((len * 0.50).min(0.85), 0.14, 1.0)),
                        ));
                    }
                    MaterialKind::Wood => {
                        let bm = stress_mat.unwrap_or(&a.mat_wood);
                        for sz in [-TRUSS_HALF_Z, TRUSS_HALF_Z] {
                            spawn_beam_3d_any(p, &a.cube, bm, Vec3::new(pa[0], pa[1], sz), Vec3::new(pb[0], pb[1], sz), 0.26, 0.24);
                        }
                        spawn_box(p, &a.cube, bm, Vec3::new(mx, my, 0.0), Vec3::new(0.14, 0.14, TRUSS_HALF_Z * 1.95), ang);
                    }
                    MaterialKind::Steel => {
                        let bm = stress_mat.unwrap_or(&a.mat_steel);
                        for sz in [-TRUSS_HALF_Z, TRUSS_HALF_Z] {
                            spawn_beam_3d_any(p, &a.cube, bm, Vec3::new(pa[0], pa[1], sz), Vec3::new(pb[0], pb[1], sz), 0.30, 0.28);
                        }
                        spawn_box(p, &a.cube, stress_mat.unwrap_or(&a.mat_steel_dark), Vec3::new(mx, my, 0.0), Vec3::new(0.16, 0.16, TRUSS_HALF_Z * 1.95), ang);
                    }
                    MaterialKind::Cable => {
                        let cm = stress_mat.unwrap_or(&a.mat_cable);
                        for sz in [-TRUSS_HALF_Z, TRUSS_HALF_Z] {
                            spawn_beam_3d_any(p, &a.cube, cm, Vec3::new(pa[0], pa[1], sz), Vec3::new(pb[0], pb[1], sz), 0.09, 0.09);
                        }
                    }
                    MaterialKind::Hydraulic => {
                        let mid = [pa[0] + dx * 0.56, pa[1] + dy * 0.56];
                        for sz in [-TRUSS_HALF_Z, TRUSS_HALF_Z] {
                            spawn_beam_3d_any(p, &a.cube, &a.mat_hyd_rod, Vec3::new(mid[0], mid[1], sz), Vec3::new(pb[0], pb[1], sz), 0.13, 0.13);
                            spawn_beam_3d_any(p, &a.cube, &a.mat_hyd_barrel, Vec3::new(pa[0], pa[1], sz), Vec3::new(mid[0], mid[1], sz), 0.28, 0.28);
                        }
                    }
                }
            };

            let draw_joint_3d = |p: &mut ChildSpawnerCommands, pos: [f32; 2], anchor: bool, split: bool| {
                // True 3D overhead portal cross-beams & X-bracing on tall tower nodes!
                if pos[1] >= deck_y + 1.8 && !anchor {
                    let top_y = pos[1] - 0.05;
                    let low_y = (pos[1] - 1.25).max(deck_y + 2.2);
                    spawn_beam_3d_any(p, &a.cube, &a.mat_steel_dark, Vec3::new(pos[0], top_y, -TRUSS_HALF_Z), Vec3::new(pos[0], top_y, TRUSS_HALF_Z), 0.26, 0.26);
                    if top_y - low_y > 0.45 {
                        spawn_beam_3d_any(p, &a.cube, &a.mat_steel_dark, Vec3::new(pos[0], low_y, -TRUSS_HALF_Z), Vec3::new(pos[0], low_y, TRUSS_HALF_Z), 0.18, 0.18);
                        spawn_beam_3d_any(p, &a.cube, &a.mat_steel, Vec3::new(pos[0], top_y - 0.05, -TRUSS_HALF_Z), Vec3::new(pos[0], low_y + 0.05, TRUSS_HALF_Z), 0.12, 0.12);
                        spawn_beam_3d_any(p, &a.cube, &a.mat_steel, Vec3::new(pos[0], low_y + 0.05, -TRUSS_HALF_Z), Vec3::new(pos[0], top_y - 0.05, TRUSS_HALF_Z), 0.12, 0.12);
                    }
                }
                for side in [-1.0_f32, 1.0_f32] {
                    let z = side * (TRUSS_HALF_Z + 0.10);
                    let zo = side * (TRUSS_HALF_Z + 0.15);
                    if anchor {
                        spawn_box(p, &a.cube, &a.mat_anchor_red, Vec3::new(pos[0], pos[1], z), Vec3::new(0.46, 0.46, 0.36), 0.0);
                        spawn_cyl_z(p, &a.cyl, &a.mat_anchor_cream, Vec3::new(pos[0], pos[1], zo + side * 0.08), 0.18, 0.10);
                    } else if split {
                        spawn_box(p, &a.cube, &a.mat_split_amber, Vec3::new(pos[0], pos[1], z), Vec3::new(0.38, 0.38, 0.32), 0.0);
                        spawn_box(p, &a.cube, &a.mat_joint_ring, Vec3::new(pos[0], pos[1], zo + side * 0.06), Vec3::new(0.06, 0.30, 0.10), 0.0);
                    } else {
                        spawn_cyl_z(p, &a.cyl, &a.mat_joint_ring, Vec3::new(pos[0], pos[1], z), 0.38, 0.14);
                        spawn_cyl_z(p, &a.cyl, &a.mat_joint_white, Vec3::new(pos[0], pos[1], zo), 0.22, 0.12);
                    }
                }
            };

            if let Some(sim) = &g.sim {
                for st in &sim.struts {
                    if st.broken {
                        continue;
                    }
                    draw_strut_3d(p, sim.nodes[st.a].pos, sim.nodes[st.b].pos, st.mat, Some(st.stress));
                }
                for n in &sim.nodes {
                    draw_joint_3d(p, n.pos, n.fixed, n.is_split);
                }
                if let Some(boat) = &sim.boat {
                    if boat.active {
                        draw_harbor_vessel_3d(p, &a, boat.x, boat.spec.deck_y, boat.spec.mast_height, g.anim_time);
                    }
                }
                for v in &sim.vehicles {
                    if (!v.active && !v.finished && v.wait_for_hydraulic && sim.has_hydraulic_phase)
                        || v.active
                        || v.finished
                    {
                        draw_vehicle_3d(p, &a, v.kind, v.center(), v.angle(), v.wheel_r, v.wheelbase);
                    }
                }
                for d in &sim.debris {
                    let mat = match d.mat {
                        MaterialKind::Road => &a.mat_asphalt,
                        MaterialKind::Wood => &a.mat_wood,
                        MaterialKind::Steel => &a.mat_steel,
                        MaterialKind::Cable => &a.mat_cable,
                        MaterialKind::Hydraulic => &a.mat_hyd_barrel,
                    };
                    spawn_box(p, &a.cube, mat, Vec3::new(d.pos[0], d.pos[1], TRUSS_HALF_Z), Vec3::new(0.45, 0.18, 0.18), d.rot);
                }
            } else {
                for st in &g.blueprint.struts {
                    let (Some(ai), Some(bi)) = (g.blueprint.joint_idx(st.a), g.blueprint.joint_idx(st.b)) else {
                        continue;
                    };
                    draw_strut_3d(p, g.blueprint.joints[ai].pos, g.blueprint.joints[bi].pos, st.mat, None);
                }
                for j in &g.blueprint.joints {
                    draw_joint_3d(p, j.pos, j.anchor, j.is_split);
                }
                let preview_vehicles: Vec<(VehicleKind, f32, f32)> = if g.is_sandbox() {
                    vec![(g.sandbox_vehicle, -11.0, 0.0)]
                } else {
                    lvl.vehicles.iter().map(|v| (v.kind, v.start_x, v.start_y)).collect()
                };
                for (vk, sx, sy) in preview_vehicles {
                    draw_vehicle_3d(p, &a, vk, [sx, sy + vk.wheel_r()], 0.0, vk.wheel_r(), vk.wheelbase());
                }
                if g.sandbox_boat && g.is_sandbox() {
                    draw_harbor_vessel_3d(p, &a, 0.0, lvl.water_y, 4.3, g.anim_time);
                } else if let Some(b) = &lvl.boat {
                    draw_harbor_vessel_3d(p, &a, 0.5 * (b.start_x + b.end_x), b.deck_y, b.mast_height, g.anim_time);
                }

                if let Some(drag) = &g.drag {
                    let max_r = drag.mat.max_len();
                    let dz = TRUSS_HALF_Z + 0.30;
                    spawn_box(p, &a.disc, &a.mat_range_fill, Vec3::new(drag.from[0], drag.from[1], dz), Vec3::splat(max_r), 0.0);
                    spawn_box(p, &a.ring, &a.mat_range_edge, Vec3::new(drag.from[0], drag.from[1], dz + 0.02), Vec3::splat(max_r), 0.0);

                    let lm = if drag.valid { &a.mat_ghost_fill } else { &a.mat_invalid_fill };
                    spawn_beam_3d_any(p, &a.cube, lm, Vec3::new(drag.from[0], drag.from[1], dz + 0.05), Vec3::new(drag.to[0], drag.to[1], dz + 0.05), 0.16, 0.16);
                    spawn_beam_3d_any(p, &a.cube, &a.mat_ghost_line, Vec3::new(drag.from[0], drag.from[1], dz + 0.07), Vec3::new(drag.to[0], drag.to[1], dz + 0.07), 0.055, 0.055);
                    spawn_cyl_z(p, &a.cyl, lm, Vec3::new(drag.to[0], drag.to[1], dz + 0.08), 0.42, 0.10);
                    spawn_cyl_z(p, &a.cyl, &a.mat_joint_white, Vec3::new(drag.to[0], drag.to[1], dz + 0.10), 0.22, 0.10);
                    for &(gp, tp) in &drag.snap_guides {
                        for k in 0..5 {
                            let t0 = k as f32 / 5.0;
                            let t1 = t0 + 0.11;
                            let p0 = Vec3::new(gp[0] + (tp[0] - gp[0]) * t0, gp[1] + (tp[1] - gp[1]) * t0, dz + 0.04);
                            let p1 = Vec3::new(gp[0] + (tp[0] - gp[0]) * t1, gp[1] + (tp[1] - gp[1]) * t1, dz + 0.04);
                            spawn_beam_3d_any(p, &a.cube, &a.mat_ghost_line, p0, p1, 0.045, 0.045);
                        }
                    }
                }
            }
        });
}

fn draw_vehicle_3d(
    p: &mut ChildSpawnerCommands,
    a: &PolyBridgeAssets,
    kind: VehicleKind,
    center: [f32; 2],
    angle: f32,
    wheel_r: f32,
    wheelbase: f32,
) {
    let (sa, ca) = angle.sin_cos();
    let local = |lx: f32, ly: f32, lz: f32| -> Vec3 {
        Vec3::new(center[0] + lx * ca - ly * sa, center[1] + lx * sa + ly * ca, lz)
    };
    let wheel_z = match kind {
        VehicleKind::HeavyTruck | VehicleKind::DoubleBus => 0.92,
        _ => 0.72,
    };

    p.spawn((
        Mesh3d(a.quad.clone()),
        MeshMaterial3d(a.mat_shadow.clone()),
        Transform::from_translation(local(0.0, -wheel_r + 0.03, 0.0))
            .with_rotation(Quat::from_rotation_z(angle) * Quat::from_rotation_x(-PI * 0.5))
            .with_scale(Vec3::new(wheelbase * 1.65, 2.0, 1.0)),
    ));

    let axles: &[f32] = if matches!(kind, VehicleKind::HeavyTruck | VehicleKind::DoubleBus) {
        &[-wheelbase * 0.52, -wheelbase * 0.14, wheelbase * 0.52]
    } else {
        &[-wheelbase * 0.5, wheelbase * 0.5]
    };
    for &wx in axles {
        for side in [-1.0_f32, 1.0_f32] {
            let wz = side * wheel_z;
            spawn_cyl_z(p, &a.cyl, &a.mat_tire, local(wx, 0.0, wz), wheel_r * 2.0, 0.30);
            spawn_cyl_z(p, &a.cyl, &a.mat_rim, local(wx, 0.0, wz + side * 0.14), wheel_r * 1.06, 0.08);
        }
    }

    match kind {
        VehicleKind::Pickup => {
            spawn_box(p, &a.cube, &a.mat_pickup, local(0.0, 0.38, 0.0), Vec3::new(2.75, 0.56, 1.48), angle);
            spawn_box(p, &a.cube, &a.mat_wood, local(-0.78, 0.80, 0.0), Vec3::new(0.92, 0.36, 1.16), angle);
            spawn_box(p, &a.cube, &a.mat_pickup, local(0.32, 0.86, 0.0), Vec3::new(1.18, 0.52, 1.40), angle);
            spawn_box(p, &a.cube, &a.mat_glass, local(0.38, 0.88, 0.0), Vec3::new(0.92, 0.34, 1.44), angle);
            spawn_box(p, &a.cube, &a.mat_chrome, local(1.38, 0.20, 0.0), Vec3::new(0.14, 0.20, 1.52), angle);
            for hz in [-0.48, 0.48] {
                spawn_box(p, &a.cube, &a.mat_headlight, local(1.38, 0.44, hz), Vec3::new(0.10, 0.14, 0.26), angle);
            }
        }
        VehicleKind::HeavyTruck => {
            // Industrial chassis + corrugated gold cargo container + silver roof frame + cobalt cab
            spawn_box(p, &a.cube, &a.mat_steel_dark, local(-0.18, 0.12, 0.0), Vec3::new(4.2, 0.24, 1.58), angle);
            spawn_box(p, &a.cube, &a.mat_truck_box, local(-0.88, 1.06, 0.0), Vec3::new(2.95, 1.58, 1.88), angle);
            spawn_box(p, &a.cube, &a.mat_chrome, local(-0.88, 1.88, 0.0), Vec3::new(3.00, 0.10, 1.94), angle);
            for rx in [-1.95, -1.25, -0.55, 0.15] {
                spawn_box(p, &a.cube, &a.mat_truck_rib, local(rx, 1.06, 0.0), Vec3::new(0.10, 1.56, 1.94), angle);
            }
            spawn_box(p, &a.cube, &a.mat_truck_cab, local(1.26, 0.84, 0.0), Vec3::new(1.28, 1.24, 1.80), angle);
            spawn_box(p, &a.cube, &a.mat_truck_cab, local(2.02, 0.56, 0.0), Vec3::new(0.58, 0.66, 1.70), angle);
            spawn_box(p, &a.cube, &a.mat_glass, local(1.58, 1.08, 0.0), Vec3::new(0.68, 0.48, 1.84), angle);
            spawn_box(p, &a.cube, &a.mat_chrome, local(2.32, 0.48, 0.0), Vec3::new(0.10, 0.40, 1.28), angle);
            spawn_box(p, &a.cube, &a.mat_chrome, local(2.32, 0.20, 0.0), Vec3::new(0.16, 0.20, 1.84), angle);
            for hz in [-0.62, 0.62] {
                spawn_box(p, &a.cube, &a.mat_headlight, local(2.34, 0.46, hz), Vec3::new(0.10, 0.16, 0.26), angle);
            }
        }
        VehicleKind::DoubleBus => {
            spawn_box(p, &a.cube, &a.mat_bus_red, local(0.0, 0.60, 0.0), Vec3::new(3.9, 0.78, 1.72), angle);
            spawn_box(p, &a.cube, &a.mat_bus_cream, local(0.0, 1.00, 0.0), Vec3::new(3.94, 0.16, 1.76), angle);
            spawn_box(p, &a.cube, &a.mat_bus_red, local(0.0, 1.36, 0.0), Vec3::new(3.82, 0.66, 1.70), angle);
            for wx in [-1.2, -0.4, 0.4, 1.2] {
                spawn_box(p, &a.cube, &a.mat_glass, local(wx, 0.64, 0.0), Vec3::new(0.60, 0.30, 1.78), angle);
                spawn_box(p, &a.cube, &a.mat_glass, local(wx, 1.38, 0.0), Vec3::new(0.60, 0.30, 1.76), angle);
            }
        }
        VehicleKind::SportsCar => {
            spawn_box(p, &a.cube, &a.mat_sports, local(0.0, 0.26, 0.0), Vec3::new(2.75, 0.38, 1.46), angle);
            spawn_box(p, &a.cube, &a.mat_sports, local(-0.08, 0.56, 0.0), Vec3::new(1.24, 0.32, 1.32), angle);
            spawn_box(p, &a.cube, &a.mat_glass, local(0.04, 0.56, 0.0), Vec3::new(0.84, 0.22, 1.36), angle);
            spawn_box(p, &a.cube, &a.mat_steel_dark, local(-1.22, 0.58, 0.0), Vec3::new(0.32, 0.08, 1.44), angle);
        }
    }
}

fn draw_harbor_vessel_3d(
    p: &mut ChildSpawnerCommands,
    a: &PolyBridgeAssets,
    x: f32,
    water_y: f32,
    mast_h: f32,
    anim_t: f32,
) {
    let bob = (anim_t * 2.0).sin() * 0.05;
    let y = water_y + bob;
    // White sea wake foam pad around hull
    p.spawn((
        Mesh3d(a.quad.clone()),
        MeshMaterial3d(a.mat_foam.clone()),
        Transform::from_xyz(x, water_y + 0.04, -0.3)
            .with_rotation(Quat::from_rotation_x(-PI * 0.5))
            .with_scale(Vec3::new(4.2, 1.8, 1.0)),
    ));
    // Modern 3D harbor vessel hull, red waterline, bridge cabin & tall radar mast
    spawn_box(p, &a.cube, &a.mat_hull_white, Vec3::new(x, y + 0.26, -0.3), Vec3::new(3.4, 0.48, 1.28), 0.0);
    spawn_box(p, &a.cube, &a.mat_hull_red, Vec3::new(x, y + 0.08, -0.3), Vec3::new(3.2, 0.20, 1.22), 0.0);
    spawn_box(p, &a.cube, &a.mat_hull_white, Vec3::new(x - 0.25, y + 0.78, -0.3), Vec3::new(1.38, 0.62, 0.96), 0.0);
    spawn_box(p, &a.cube, &a.mat_glass, Vec3::new(x + 0.08, y + 0.84, -0.3), Vec3::new(0.86, 0.28, 1.00), 0.0);
    // Tall steel mast + radar cross-arm + red pennant
    spawn_box(p, &a.cube, &a.mat_chrome, Vec3::new(x, y + mast_h * 0.5, -0.3), Vec3::new(0.14, mast_h, 0.14), 0.0);
    spawn_box(p, &a.cube, &a.mat_chrome, Vec3::new(x, y + mast_h * 0.76, -0.3), Vec3::new(0.08, 0.08, 0.95), 0.0);
    spawn_box(p, &a.cube, &a.mat_flag_red, Vec3::new(x + 0.34, y + mast_h - 0.16, -0.3), Vec3::new(0.66, 0.24, 0.06), 0.0);
}

// ---- Free 3D Orbit + Pinch/Wheel Zoom + Exact Ray-Plane Build Input ----

pub(super) fn poly_bridge_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut wheels: EventReader<MouseWheel>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    btn_q: Query<&Interaction, With<Button>>,
    mut state: ResMut<PolyBridgeSceneState>,
    mut s: ResMut<Session>,
) {
    if s.mode != GameMode::PolyBridge || s.library_open || s.help_open {
        state.pointer_mode = PointerMode::None;
        state.active_touch = None;
        state.pinch_dist = None;
        wheels.clear();
        return;
    }

    // Keyboard shortcuts
    if keys.just_pressed(KeyCode::Space) {
        if s.poly_bridge.is_simulating() {
            s.poly_bridge.stop_sim();
        } else {
            s.poly_bridge.start_sim();
        }
        s.ui_dirty = true;
        return;
    }
    if keys.just_pressed(KeyCode::Digit1) {
        apply_poly_bridge_action(&mut s, PolyBridgeAction::SelectMat(MaterialKind::Road));
    } else if keys.just_pressed(KeyCode::Digit2) {
        apply_poly_bridge_action(&mut s, PolyBridgeAction::SelectMat(MaterialKind::Wood));
    } else if keys.just_pressed(KeyCode::Digit3) {
        apply_poly_bridge_action(&mut s, PolyBridgeAction::SelectMat(MaterialKind::Steel));
    } else if keys.just_pressed(KeyCode::Digit4) {
        apply_poly_bridge_action(&mut s, PolyBridgeAction::SelectMat(MaterialKind::Cable));
    } else if keys.just_pressed(KeyCode::Digit5) {
        apply_poly_bridge_action(&mut s, PolyBridgeAction::SelectMat(MaterialKind::Hydraulic));
    } else if keys.just_pressed(KeyCode::KeyZ) {
        apply_poly_bridge_action(&mut s, PolyBridgeAction::Undo);
    } else if keys.just_pressed(KeyCode::KeyY) {
        apply_poly_bridge_action(&mut s, PolyBridgeAction::Redo);
    } else if keys.just_pressed(KeyCode::KeyG) {
        apply_poly_bridge_action(&mut s, PolyBridgeAction::ToggleGrid);
    } else if keys.just_pressed(KeyCode::KeyX) {
        apply_poly_bridge_action(&mut s, PolyBridgeAction::SetTool(BuildTool::Delete));
    } else if keys.just_pressed(KeyCode::KeyR) && s.poly_bridge.is_simulating() {
        apply_poly_bridge_action(&mut s, PolyBridgeAction::RetrySim);
    } else if keys.just_pressed(KeyCode::Equal) || keys.just_pressed(KeyCode::NumpadAdd) {
        s.poly_bridge.zoom_by(0.84);
    } else if keys.just_pressed(KeyCode::Minus) || keys.just_pressed(KeyCode::NumpadSubtract) {
        s.poly_bridge.zoom_by(1.18);
    }

    // Smooth keyboard orbit with arrow keys
    let mut k_yaw = 0.0;
    let mut k_pitch = 0.0;
    if keys.pressed(KeyCode::ArrowLeft) {
        k_yaw += 0.032;
    }
    if keys.pressed(KeyCode::ArrowRight) {
        k_yaw -= 0.032;
    }
    if keys.pressed(KeyCode::ArrowUp) {
        k_pitch += 0.022;
    }
    if keys.pressed(KeyCode::ArrowDown) {
        k_pitch -= 0.022;
    }
    if k_yaw != 0.0 || k_pitch != 0.0 {
        s.poly_bridge.orbit_by(k_yaw, k_pitch);
    }

    // Mouse wheel / macOS trackpad zoom
    for ev in wheels.read() {
        let delta = match ev.unit {
            MouseScrollUnit::Line => ev.y,
            MouseScrollUnit::Pixel => ev.y * 0.04,
        };
        if delta.abs() > 0.001 {
            s.poly_bridge.zoom_by((1.0 - delta * 0.12).clamp(0.75, 1.32));
        }
    }

    let (Ok(window), Ok((camera, cam_xf))) = (windows.single(), cameras.single()) else {
        return;
    };
    let over_ui = btn_q.iter().any(|i| *i != Interaction::None);
    let k = (window.width() / DESIGN_W).min(window.height() / DESIGN_H);
    let joint_px = (34.0 * k).max(22.0);
    let strut_px = (24.0 * k).max(16.0);

    // 2-finger touch pinch-to-zoom!
    let pressed_touches: Vec<_> = touches.iter().collect();
    if pressed_touches.len() >= 2 {
        let d = pressed_touches[0].position().distance(pressed_touches[1].position());
        if let Some(prev) = state.pinch_dist {
            if d > 10.0 && prev > 10.0 {
                s.poly_bridge.zoom_by((prev / d).clamp(0.85, 1.18));
            }
        }
        state.pinch_dist = Some(d);
        state.active_touch = None;
        s.poly_bridge.drag = None;
        return;
    } else {
        state.pinch_dist = None;
    }

    // 1-finger touch: drag from node = build; drag on blank space (or Sim) = 3D orbit!
    if let Some(tid) = state.active_touch {
        if let Some(t) = touches.get_pressed(tid) {
            let cur = t.position();
            if state.pointer_mode == PointerMode::OrbitDrag {
                let delta = cur - state.last_cursor;
                state.last_cursor = cur;
                s.poly_bridge.orbit_by(-delta.x * 0.0075, delta.y * 0.0055);
            } else {
                let hovered = pick_joint_screen(&s.poly_bridge, camera, cam_xf, cur, joint_px);
                let wp = cursor_to_bridge_plane(camera, cam_xf, cur, TRUSS_HALF_Z);
                if let Some(p) = wp {
                    s.poly_bridge.update_drag_with_snap(p, hovered);
                } else if hovered.is_some() {
                    s.poly_bridge.update_drag_with_snap([0.0, 0.0], hovered);
                }
            }
        } else {
            if state.pointer_mode == PointerMode::BuildDrag {
                s.poly_bridge.finish_drag();
            }
            state.active_touch = None;
            state.pointer_mode = PointerMode::None;
            if s.poly_bridge.ui_dirty {
                s.poly_bridge.ui_dirty = false;
                s.ui_dirty = true;
            }
        }
        return;
    }
    if !over_ui {
        if let Some(t) = touches.iter_just_pressed().next() {
            let p = t.position();
            state.last_cursor = p;
            state.active_touch = Some(t.id());
            if !s.poly_bridge.is_simulating() && !s.poly_bridge.level_drawer_open {
                match s.poly_bridge.tool {
                    BuildTool::Delete => {
                        if let Some(sid) = pick_strut_screen(&s.poly_bridge, camera, cam_xf, p, strut_px) {
                            s.poly_bridge.delete_strut_by_id(sid);
                            if s.poly_bridge.ui_dirty {
                                s.poly_bridge.ui_dirty = false;
                                s.ui_dirty = true;
                            }
                            state.active_touch = None;
                            return;
                        }
                    }
                    BuildTool::SplitJoint => {
                        if let Some(jid) = pick_joint_screen(&s.poly_bridge, camera, cam_xf, p, joint_px) {
                            s.poly_bridge.toggle_split_by_id(jid);
                            if s.poly_bridge.ui_dirty {
                                s.poly_bridge.ui_dirty = false;
                                s.ui_dirty = true;
                            }
                            state.active_touch = None;
                            return;
                        }
                    }
                    BuildTool::Build => {
                        if let Some(jid) = pick_joint_screen(&s.poly_bridge, camera, cam_xf, p, joint_px) {
                            if s.poly_bridge.start_drag_from_joint(jid) {
                                state.pointer_mode = PointerMode::BuildDrag;
                                return;
                            }
                        }
                    }
                }
            }
            state.pointer_mode = PointerMode::OrbitDrag;
            return;
        }
    }

    // Mouse: Left from node = build; Left on empty space OR Right-drag = 3D orbit; Right-click = delete
    let Some(cursor) = window.cursor_position() else {
        if state.pointer_mode == PointerMode::BuildDrag && !mouse.pressed(MouseButton::Left) {
            s.poly_bridge.finish_drag();
            state.pointer_mode = PointerMode::None;
            if s.poly_bridge.ui_dirty {
                s.poly_bridge.ui_dirty = false;
                s.ui_dirty = true;
            }
        }
        return;
    };

    if mouse.just_pressed(MouseButton::Right) && !over_ui {
        state.last_cursor = cursor;
        state.right_dragged = false;
        state.pointer_mode = PointerMode::OrbitDrag;
        return;
    }
    if mouse.pressed(MouseButton::Right) && state.pointer_mode == PointerMode::OrbitDrag {
        let delta = cursor - state.last_cursor;
        if delta.length() > 1.5 {
            state.right_dragged = true;
            s.poly_bridge.orbit_by(-delta.x * 0.0075, delta.y * 0.0055);
        }
        state.last_cursor = cursor;
        return;
    }
    if mouse.just_released(MouseButton::Right) {
        if !state.right_dragged && !over_ui && !s.poly_bridge.is_simulating() && !s.poly_bridge.level_drawer_open {
            if let Some(sid) = pick_strut_screen(&s.poly_bridge, camera, cam_xf, cursor, strut_px) {
                s.poly_bridge.delete_strut_by_id(sid);
                if s.poly_bridge.ui_dirty {
                    s.poly_bridge.ui_dirty = false;
                    s.ui_dirty = true;
                }
            }
        }
        state.pointer_mode = PointerMode::None;
        return;
    }

    if mouse.just_pressed(MouseButton::Left) && !over_ui {
        state.last_cursor = cursor;
        if !s.poly_bridge.is_simulating() && !s.poly_bridge.level_drawer_open {
            match s.poly_bridge.tool {
                BuildTool::Delete => {
                    if let Some(sid) = pick_strut_screen(&s.poly_bridge, camera, cam_xf, cursor, strut_px) {
                        s.poly_bridge.delete_strut_by_id(sid);
                        if s.poly_bridge.ui_dirty {
                            s.poly_bridge.ui_dirty = false;
                            s.ui_dirty = true;
                        }
                        return;
                    }
                }
                BuildTool::SplitJoint => {
                    if let Some(jid) = pick_joint_screen(&s.poly_bridge, camera, cam_xf, cursor, joint_px) {
                        s.poly_bridge.toggle_split_by_id(jid);
                        if s.poly_bridge.ui_dirty {
                            s.poly_bridge.ui_dirty = false;
                            s.ui_dirty = true;
                        }
                        return;
                    }
                }
                BuildTool::Build => {
                    if let Some(jid) = pick_joint_screen(&s.poly_bridge, camera, cam_xf, cursor, joint_px) {
                        if s.poly_bridge.start_drag_from_joint(jid) {
                            state.pointer_mode = PointerMode::BuildDrag;
                            return;
                        }
                    }
                }
            }
        }
        state.pointer_mode = PointerMode::OrbitDrag;
    } else if state.pointer_mode == PointerMode::BuildDrag && mouse.pressed(MouseButton::Left) {
        let hovered = pick_joint_screen(&s.poly_bridge, camera, cam_xf, cursor, joint_px);
        let wp = cursor_to_bridge_plane(camera, cam_xf, cursor, TRUSS_HALF_Z);
        if let Some(p) = wp {
            s.poly_bridge.update_drag_with_snap(p, hovered);
        } else if hovered.is_some() {
            s.poly_bridge.update_drag_with_snap([0.0, 0.0], hovered);
        }
    } else if state.pointer_mode == PointerMode::OrbitDrag && mouse.pressed(MouseButton::Left) {
        let delta = cursor - state.last_cursor;
        state.last_cursor = cursor;
        s.poly_bridge.orbit_by(-delta.x * 0.0075, delta.y * 0.0055);
    } else if mouse.just_released(MouseButton::Left) && state.pointer_mode != PointerMode::None {
        if state.pointer_mode == PointerMode::BuildDrag {
            s.poly_bridge.finish_drag();
            if s.poly_bridge.ui_dirty {
                s.poly_bridge.ui_dirty = false;
                s.ui_dirty = true;
            }
        }
        state.pointer_mode = PointerMode::None;
    }
}

pub(super) fn poly_bridge_sfx_system(
    mut s: ResMut<Session>,
    bank: Option<Res<PolyBridgeSfxBank>>,
    mut commands: Commands,
) {
    let Some(bank) = bank else {
        return;
    };
    while let Some(sfx) = s.poly_bridge.sfx_queue.pop_front() {
        let clip = match sfx {
            PolyBridgeSfx::Place => bank.place.clone(),
            PolyBridgeSfx::Delete => bank.delete.clone(),
            PolyBridgeSfx::Snap => bank.snap.clone(),
            PolyBridgeSfx::Hydraulic => bank.hydraulic.clone(),
            PolyBridgeSfx::Splash => bank.splash.clone(),
            PolyBridgeSfx::Victory => bank.victory.clone(),
        };
        commands.spawn((
            AudioPlayer::new(clip),
            PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.55)),
        ));
    }
}

// ---- Gatefront-Grade Deep Steel-Navy Glass HUD ----

fn mat_icon(a: &PolyBridgeAssets, m: MaterialKind) -> Handle<Image> {
    match m {
        MaterialKind::Road => a.ico_road.clone(),
        MaterialKind::Wood => a.ico_wood.clone(),
        MaterialKind::Steel => a.ico_steel.clone(),
        MaterialKind::Cable => a.ico_cable.clone(),
        MaterialKind::Hydraulic => a.ico_hydraulic.clone(),
    }
}

fn hud_btn(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    txt: &str,
    action: PolyBridgeAction,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    ox: f32,
    oy: f32,
    k: f32,
    bg: Color,
    border: Color,
    fg: Color,
    fs: f32,
) {
    p.spawn((
        Button,
        ButtonTone(bg),
        Action::PolyBridge(action),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(ox + x * k),
            top: Val::Px(oy + y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(Val::Px((1.8 * k).max(1.0))),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor(border),
        BorderRadius::all(Val::Px(13.0 * k)),
    ))
    .with_children(|b| {
        b.spawn((
            Text::new(txt),
            TextFont { font: art.font.clone(), font_size: fs * k, ..default() },
            TextColor(fg),
            TextLayout::new_with_justify(JustifyText::Center),
        ));
    });
}

fn panel(
    p: &mut ChildSpawnerCommands,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    ox: f32,
    oy: f32,
    k: f32,
    bg: Color,
    border: Color,
    rad: f32,
) -> Entity {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(ox + x * k),
            top: Val::Px(oy + y * k),
            width: Val::Px(w * k),
            height: Val::Px(h * k),
            border: UiRect::all(Val::Px((1.6 * k).max(1.0))),
            ..default()
        },
        BackgroundColor(bg),
        BorderColor(border),
        BorderRadius::all(Val::Px(rad * k)),
    ))
    .id()
}

pub(super) fn poly_bridge_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    pb_assets: Option<&PolyBridgeAssets>,
    view_w: f32,
    view_h: f32,
) {
    let k = (view_w / DESIGN_W).min(view_h / DESIGN_H);
    let ox = (view_w - DESIGN_W * k) * 0.5;
    let oy = (view_h - DESIGN_H * k) * 0.5;
    let g = &s.poly_bridge;
    let lvl = g.level();
    let is_sim = g.is_simulating();
    let cost = g.current_cost();
    let budget = g.active_budget();

    commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
        ))
        .with_children(|root| {
            // Top-Left: Back + Navy-Glass Title & Budget Bar
            hud_btn(root, art, "<", PolyBridgeAction::BackToLibrary, 24.0, 18.0, 50.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 22.0);
            let card_tl = panel(root, 86.0, 18.0, 294.0, 68.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 14.0);
            let ratio = if g.is_sandbox() { 0.35 } else { (cost as f32 / budget.max(1) as f32).clamp(0.0, 1.0) };
            let fill_col = if cost <= budget || g.is_sandbox() { Color::srgb(0.15, 0.78, 0.45) } else { RED_BTN };
            root.commands().entity(card_tl).with_children(|tl| {
                tl.spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Px(14.0 * k), top: Val::Px(8.0 * k), ..default() },
                    Text::new(lvl.name),
                    TextFont { font: art.font.clone(), font_size: 16.5 * k, ..default() },
                    TextColor(TEXT_WHITE),
                ));
                tl.spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Px(14.0 * k), top: Val::Px(37.0 * k), width: Val::Px(264.0 * k), height: Val::Px(20.0 * k), ..default() },
                    BackgroundColor(Color::srgb(0.08, 0.15, 0.24)),
                    BorderRadius::all(Val::Px(7.0 * k)),
                ));
                tl.spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Px(16.0 * k), top: Val::Px(39.0 * k), width: Val::Px((260.0 * ratio) * k), height: Val::Px(16.0 * k), ..default() },
                    BackgroundColor(fill_col),
                    BorderRadius::all(Val::Px(5.0 * k)),
                ));
                let btxt = if g.is_sandbox() {
                    format!("花费 {} · 无限预算", cost)
                } else {
                    format!("预算 {} / {} · {}", cost, budget, if cost <= budget { "达标" } else { "超支" })
                };
                tl.spawn((
                    Node { position_type: PositionType::Absolute, left: Val::Px(22.0 * k), top: Val::Px(39.0 * k), ..default() },
                    Text::new(btxt),
                    TextFont { font: art.font.clone(), font_size: 12.5 * k, ..default() },
                    TextColor(TEXT_WHITE),
                ));
            });

            // Top-Center: Two-Stage Hydraulic Bar / Live Stress Telemetry Bar (Sim) OR Level Hint Pill (Build)!
            if !is_sim {
                let hint_ent = panel(root, 414.0, 18.0, 636.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 14.0);
                root.commands().entity(hint_ent).with_children(|h| {
                    h.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            display: Display::Flex,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                    ))
                    .with_children(|c| {
                        c.spawn((
                            Text::new(format!("关卡提示：{}", lvl.hint)),
                            TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() },
                            TextColor(TEXT_WHITE),
                            TextLayout::new_with_justify(JustifyText::Center),
                        ));
                    });
                });
            } else if let Some(sim) = &g.sim {
                if sim.has_hydraulic_phase {
                    let ph_ent = panel(root, 430.0, 18.0, 524.0, 50.0, ox, oy, k, HUD_NAVY, CYAN_GLOW, 14.0);
                    let open_active = matches!(sim.phase, SimPhase::HydraulicOpen | SimPhase::BoatCross);
                    root.commands().entity(ph_ent).with_children(|ph| {
                        ph.spawn((
                            Node { position_type: PositionType::Absolute, left: Val::Px(8.0 * k), top: Val::Px(7.0 * k), width: Val::Px(232.0 * k), height: Val::Px(36.0 * k), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                            BackgroundColor(if open_active { BLUE_ACTIVE } else { HUD_ROW }),
                            BorderRadius::all(Val::Px(10.0 * k)),
                        ))
                        .with_children(|c| {
                            c.spawn((Text::new("阶段1 · 升起让帆船"), TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() }, TextColor(TEXT_WHITE)));
                        });
                        ph.spawn((
                            Node { position_type: PositionType::Absolute, left: Val::Px(252.0 * k), top: Val::Px(12.0 * k), ..default() },
                            Text::new("→"),
                            TextFont { font: art.font.clone(), font_size: 18.0 * k, ..default() },
                            TextColor(CYAN_GLOW),
                        ));
                        ph.spawn((
                            Node { position_type: PositionType::Absolute, left: Val::Px(284.0 * k), top: Val::Px(7.0 * k), width: Val::Px(232.0 * k), height: Val::Px(36.0 * k), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                            BackgroundColor(if !open_active { GREEN_BTN } else { HUD_ROW }),
                            BorderRadius::all(Val::Px(10.0 * k)),
                        ))
                        .with_children(|c| {
                            c.spawn((Text::new("阶段2 · 闭合放行重卡"), TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() }, TextColor(TEXT_WHITE)));
                        });
                    });
                } else {
                    let sg = panel(root, 480.0, 18.0, 480.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 14.0);
                    root.commands().entity(sg).with_children(|st| {
                        st.spawn((
                            PbHudStressText,
                            Node { position_type: PositionType::Absolute, left: Val::Px(18.0 * k), top: Val::Px(14.0 * k), ..default() },
                            Text::new("实时峰值应力  0%"),
                            TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() },
                            TextColor(GOLD_STAR),
                        ));
                        for idx in 0..16usize {
                            st.spawn((
                                PbHudStressSeg(idx),
                                Node { position_type: PositionType::Absolute, left: Val::Px((208.0 + idx as f32 * 16.0) * k), top: Val::Px(16.0 * k), width: Val::Px(12.0 * k), height: Val::Px(18.0 * k), ..default() },
                                BackgroundColor(HUD_ROW),
                                BorderRadius::all(Val::Px(3.0 * k)),
                            ));
                        }
                    });
                }
            }

            // Top-Right Controls
            if !is_sim {
                hud_btn(root, art, "撤销", PolyBridgeAction::Undo, 1084.0, 18.0, 62.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 14.5);
                hud_btn(root, art, "重做", PolyBridgeAction::Redo, 1154.0, 18.0, 62.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 14.5);
                hud_btn(root, art, "清空", PolyBridgeAction::Clear, 1224.0, 18.0, 62.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 14.5);
                hud_btn(root, art, "▶ 发车测试", PolyBridgeAction::StartSim, 1296.0, 18.0, 246.0, 52.0, ox, oy, k, GREEN_BTN, GREEN_DARK, TEXT_WHITE, 20.5);
            } else {
                for (i, (lab, spd10)) in [("0.5x", 5u8), ("1x", 10), ("2x", 20)].into_iter().enumerate() {
                    let act = (g.sim_speed * 10.0).round() as u8 == spd10;
                    hud_btn(root, art, lab, PolyBridgeAction::SetSpeed(spd10), 1072.0 + i as f32 * 68.0, 18.0, 60.0, 50.0, ox, oy, k, if act { BLUE_ACTIVE } else { HUD_NAVY }, if act { CYAN_GLOW } else { HUD_BORDER }, TEXT_WHITE, 14.5);
                }
                hud_btn(root, art, "返回建造", PolyBridgeAction::StopSim, 1288.0, 18.0, 254.0, 52.0, ox, oy, k, RED_BTN, RED_BORDER, TEXT_WHITE, 20.0);
            }

            // Right-edge compact Zoom / Reset rail (hidden while Victory/Failed modal is visible)
            let modal_open = g.sim.as_ref().is_some_and(|sim| sim.outcome != SimOutcome::Running);
            if !modal_open {
                hud_btn(root, art, "+", PolyBridgeAction::ZoomIn, 1492.0, 260.0, 48.0, 48.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 24.0);
                hud_btn(root, art, "-", PolyBridgeAction::ZoomOut, 1492.0, 316.0, 48.0, 48.0, ox, oy, k, HUD_NAVY, HUD_BORDER, TEXT_WHITE, 26.0);
                hud_btn(root, art, "复位", PolyBridgeAction::ResetCamera, 1492.0, 372.0, 48.0, 46.0, ox, oy, k, HUD_NAVY, CYAN_GLOW, TEXT_WHITE, 13.0);
            }

            // Bottom-Right 3D Camera Preset Switcher (always visible!)
            let cam_bar = panel(root, 1152.0, 648.0, 390.0, 54.0, ox, oy, k, HUD_NAVY, CYAN_GLOW, 14.0);
            root.commands().entity(cam_bar).with_children(|cb| {
                for (i, preset) in [CameraPreset::Cinema3D, CameraPreset::Follow3D, CameraPreset::SideBuild].into_iter().enumerate() {
                    let act = g.cam_preset == preset && !g.cam_manual_orbit;
                    hud_btn(
                        cb,
                        art,
                        preset.label(),
                        PolyBridgeAction::SetCameraPreset(preset),
                        8.0 + i as f32 * 126.0,
                        7.0,
                        120.0,
                        40.0,
                        0.0,
                        0.0,
                        k,
                        if act { BLUE_ACTIVE } else { HUD_ROW },
                        if act { CYAN_GLOW } else { HUD_BORDER },
                        TEXT_WHITE,
                        13.5,
                    );
                }
            });

            // Left Tool Rail (Build Mode)
            if !is_sim {
                let tools: [(&str, bool, PolyBridgeAction); 4] = [
                    ("网格", g.grid_snap, PolyBridgeAction::ToggleGrid),
                    ("删杆", g.tool == BuildTool::Delete, PolyBridgeAction::SetTool(BuildTool::Delete)),
                    ("拆点", g.tool == BuildTool::SplitJoint, PolyBridgeAction::SetTool(BuildTool::SplitJoint)),
                    ("关卡", g.level_drawer_open, PolyBridgeAction::ToggleLevels),
                ];
                for (i, (lab, active, act)) in tools.into_iter().enumerate() {
                    hud_btn(root, art, lab, act, 24.0, 114.0 + i as f32 * 60.0, 66.0, 52.0, ox, oy, k, if active { BLUE_ACTIVE } else { HUD_NAVY }, if active { CYAN_GLOW } else { HUD_BORDER }, TEXT_WHITE, 14.5);
                }
                if g.is_sandbox() {
                    hud_btn(root, art, g.sandbox_vehicle.label(), PolyBridgeAction::CycleSandboxVehicle, 24.0, 366.0, 66.0, 50.0, ox, oy, k, Color::srgb(0.84, 0.56, 0.18), GOLD_STAR, TEXT_WHITE, 13.5);
                    hud_btn(root, art, if g.sandbox_boat { "有船" } else { "无船" }, PolyBridgeAction::ToggleSandboxBoat, 24.0, 424.0, 66.0, 50.0, ox, oy, k, if g.sandbox_boat { BLUE_ACTIVE } else { HUD_NAVY }, HUD_BORDER, TEXT_WHITE, 13.5);
                }

                // Bottom-Left compact build & orbit hint pill
                let leg = panel(root, 24.0, 650.0, 376.0, 50.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 13.0);
                root.commands().entity(leg).with_children(|lg| {
                    lg.spawn((
                        Node { position_type: PositionType::Absolute, left: Val::Px(14.0 * k), top: Val::Px(16.0 * k), ..default() },
                        Text::new("拖节点连杆 · 拖空白处3D旋转 · 滚轮/双指缩放"),
                        TextFont { font: art.font.clone(), font_size: 13.0 * k, ..default() },
                        TextColor(TEXT_WHITE),
                    ));
                });

                // Bottom-Center sleek Navy-Glass 5-Card Material Dock
                let dock_w = 636.0;
                let dock_x = (DESIGN_W - dock_w) * 0.5 - 12.0;
                let dock_ent = panel(root, dock_x, 586.0, dock_w, 118.0, ox, oy, k, HUD_NAVY, HUD_BORDER, 18.0);
                root.commands().entity(dock_ent).with_children(|dk| {
                    for (i, mat) in MaterialKind::ALL.into_iter().enumerate() {
                        let allowed = lvl.mat_allowed(mat);
                        let active = g.selected_mat == mat && g.tool == BuildTool::Build;
                        let cx = 14.0 + i as f32 * 124.0;
                        let bg = if active { Color::srgba(0.11, 0.28, 0.44, 0.96) } else if allowed { HUD_ROW } else { Color::srgba(0.14, 0.18, 0.24, 0.55) };
                        let border = if active { CYAN_GLOW } else { HUD_BORDER };

                        dk.spawn((
                            Button,
                            ButtonTone(bg),
                            Action::PolyBridge(PolyBridgeAction::SelectMat(mat)),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(cx * k),
                                top: Val::Px(9.0 * k),
                                width: Val::Px(112.0 * k),
                                height: Val::Px(64.0 * k),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(Val::Px((if active { 2.8 } else { 1.4 }) * k)),
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor(border),
                            BorderRadius::all(Val::Px(13.0 * k)),
                        ))
                        .with_children(|c| {
                            if let Some(pba) = pb_assets {
                                c.spawn((
                                    Node { width: Val::Px(52.0 * k), height: Val::Px(52.0 * k), ..default() },
                                    ImageNode::new(mat_icon(pba, mat)),
                                ));
                            }
                        });

                        dk.spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(cx * k),
                            top: Val::Px(77.0 * k),
                            width: Val::Px(112.0 * k),
                            height: Val::Px(17.0 * k),
                            display: Display::Flex,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        })
                        .with_children(|lbl| {
                            lbl.spawn((
                                Text::new(mat.label()),
                                TextFont { font: art.font.clone(), font_size: 13.0 * k, ..default() },
                                TextColor(if allowed { TEXT_WHITE } else { TEXT_MUTED }),
                                TextLayout::new_with_justify(JustifyText::Center),
                            ));
                        });
                        dk.spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(cx * k),
                            top: Val::Px(95.0 * k),
                            width: Val::Px(112.0 * k),
                            height: Val::Px(15.0 * k),
                            display: Display::Flex,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        })
                        .with_children(|lbl| {
                            lbl.spawn((
                                Text::new(if allowed { mat.price_label() } else { "未开放" }),
                                TextFont { font: art.font.clone(), font_size: 11.5 * k, ..default() },
                                TextColor(TEXT_MUTED),
                                TextLayout::new_with_justify(JustifyText::Center),
                            ));
                        });
                    }
                });
            } else {
                // Sim Mode Bottom-Left compact 3D hint
                let leg = panel(root, 24.0, 650.0, 320.0, 50.0, ox, oy, k, HUD_NAVY, GOLD_STAR, 13.0);
                root.commands().entity(leg).with_children(|lg| {
                    lg.spawn((
                        Node { position_type: PositionType::Absolute, left: Val::Px(16.0 * k), top: Val::Px(16.0 * k), ..default() },
                        Text::new("拖动空白处360°环视 · 滚轮/双指缩放"),
                        TextFont { font: art.font.clone(), font_size: 13.0 * k, ..default() },
                        TextColor(Color::srgb(0.99, 0.92, 0.62)),
                    ));
                });
            }

            // Floating Drag Tooltip
            let tip_ent = root
                .spawn((
                    PbHudDragTip,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(ox + 700.0 * k),
                        top: Val::Px(oy + 220.0 * k),
                        padding: UiRect::axes(Val::Px(14.0 * k), Val::Px(7.0 * k)),
                        border: UiRect::all(Val::Px(2.0 * k)),
                        display: Display::None,
                        ..default()
                    },
                    BackgroundColor(HUD_DEEP),
                    BorderColor(CYAN_GLOW),
                    BorderRadius::all(Val::Px(12.0 * k)),
                ))
                .id();
            root.commands().entity(tip_ent).with_children(|t| {
                t.spawn((PbHudDragTipText, Text::new(""), TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() }, TextColor(TEXT_WHITE)));
            });

            // Toast Banner
            if let Some((msg, _)) = &g.toast {
                let tent = panel(root, (DESIGN_W - 420.0) * 0.5, 92.0, 420.0, 42.0, ox, oy, k, HUD_DEEP, GOLD_STAR, 14.0);
                root.commands().entity(tent).with_children(|t| {
                    t.spawn((
                        Node { width: Val::Percent(100.0), height: Val::Percent(100.0), align_items: AlignItems::Center, justify_content: JustifyContent::Center, ..default() },
                        Text::new(msg.as_str()),
                        TextFont { font: art.font.clone(), font_size: 15.0 * k, ..default() },
                        TextColor(TEXT_WHITE),
                    ));
                });
            }

            // Level Select Drawer Modal
            if g.level_drawer_open && !is_sim {
                let dim = panel(root, 0.0, 0.0, DESIGN_W, DESIGN_H, ox, oy, k, Color::srgba(0.03, 0.06, 0.12, 0.62), Color::NONE, 0.0);
                root.commands().entity(dim).insert((Button, Action::PolyBridge(PolyBridgeAction::ToggleLevels)));
                let modal = panel(root, 200.0, 88.0, 1168.0, 540.0, ox, oy, k, HUD_DEEP, CYAN_GLOW, 22.0);
                root.commands().entity(modal).with_children(|m| {
                    m.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(28.0 * k), top: Val::Px(22.0 * k), ..default() }, Text::new("选择关卡 · 12 关挑战 + 自由沙盒"), TextFont { font: art.font.clone(), font_size: 22.0 * k, ..default() }, TextColor(TEXT_WHITE)));
                    hud_btn(m, art, "关闭", PolyBridgeAction::ToggleLevels, 1054.0, 18.0, 86.0, 40.0, 0.0, 0.0, k, RED_BTN, RED_BORDER, TEXT_WHITE, 15.0);
                    for (idx, ldef) in g.levels.iter().enumerate() {
                        let col = idx % 4;
                        let row = idx / 4;
                        let cx = 28.0 + col as f32 * 282.0;
                        let cy = 80.0 + row as f32 * 112.0;
                        let selected = idx == g.level_idx;
                        let stars = g.save.stars.get(idx).copied().unwrap_or(0);
                        let bg = if selected { Color::srgb(0.11, 0.34, 0.52) } else if idx == SANDBOX_INDEX { Color::srgb(0.18, 0.34, 0.22) } else { HUD_ROW };
                        let bd = if selected { CYAN_GLOW } else { HUD_BORDER };
                        m.spawn((
                            Button,
                            ButtonTone(bg),
                            Action::PolyBridge(PolyBridgeAction::SelectLevel(idx)),
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(cx * k),
                                top: Val::Px(cy * k),
                                width: Val::Px(266.0 * k),
                                height: Val::Px(96.0 * k),
                                padding: UiRect::all(Val::Px(12.0 * k)),
                                flex_direction: FlexDirection::Column,
                                justify_content: JustifyContent::SpaceBetween,
                                border: UiRect::all(Val::Px(1.8 * k)),
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor(bd),
                            BorderRadius::all(Val::Px(13.0 * k)),
                        ))
                        .with_children(|c| {
                            c.spawn((Text::new(ldef.name), TextFont { font: art.font.clone(), font_size: 16.0 * k, ..default() }, TextColor(TEXT_WHITE)));
                            c.spawn((Text::new(ldef.hint), TextFont { font: art.font.clone(), font_size: 12.0 * k, ..default() }, TextColor(TEXT_MUTED)));
                            let st_line = if idx == SANDBOX_INDEX {
                                "无限预算 · 自由测试".to_string()
                            } else {
                                format!("{}{}   预算 {}", "★".repeat(stars as usize), "☆".repeat((3 - stars.min(3)) as usize), ldef.budget)
                            };
                            c.spawn((Text::new(st_line), TextFont { font: art.font.clone(), font_size: 13.0 * k, ..default() }, TextColor(GOLD_STAR)));
                        });
                    }
                });
            }

            // Victory / Failure Settlement Modal (above camera switcher!)
            if let Some(sim) = &g.sim {
                match sim.outcome {
                    SimOutcome::Victory => {
                        let card = panel(root, 1076.0, 282.0, 466.0, 350.0, ox, oy, k, HUD_DEEP, GOLD_STAR, 22.0);
                        root.commands().entity(card).with_children(|c| {
                            let rib = c
                                .spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(93.0 * k),
                                        top: Val::Px(-20.0 * k),
                                        width: Val::Px(280.0 * k),
                                        height: Val::Px(42.0 * k),
                                        display: Display::Flex,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(Val::Px((1.6 * k).max(1.0))),
                                        ..default()
                                    },
                                    BackgroundColor(GOLD_STAR),
                                    BorderColor(Color::srgb(1.0, 0.96, 0.78)),
                                    BorderRadius::all(Val::Px(14.0 * k)),
                                ))
                                .id();
                            c.commands().entity(rib).with_children(|r| {
                                r.spawn((
                                    Text::new(if sim.earned_stars == 3 { "完美通车 · 三星" } else { "成功通车" }),
                                    TextFont { font: art.font.clone(), font_size: 17.0 * k, ..default() },
                                    TextColor(Color::srgb(0.28, 0.14, 0.02)),
                                    TextLayout::new_with_justify(JustifyText::Center),
                                ));
                            });
                            for si in 0..3u8 {
                                let sx = 134.0 + si as f32 * 78.0;
                                let sy = if si == 1 { 34.0 } else { 44.0 };
                                let lit = si < sim.earned_stars;
                                if let Some(pba) = pb_assets {
                                    c.spawn((
                                        Node { position_type: PositionType::Absolute, left: Val::Px(sx * k), top: Val::Px(sy * k), width: Val::Px(54.0 * k), height: Val::Px(54.0 * k), ..default() },
                                        ImageNode { image: pba.ico_star.clone(), color: if lit { Color::WHITE } else { Color::srgba(0.35, 0.40, 0.46, 0.45) }, ..default() },
                                    ));
                                }
                            }
                            let rows = [
                                (true, "★ 车辆全部安全到达终点".to_string()),
                                (sim.cost <= sim.budget, format!("★ 总花费 {} / {}（{}）", sim.cost, sim.budget, if sim.cost <= sim.budget { "预算达标" } else { "超出预算" })),
                                (sim.broken_count == 0, format!("★ 峰值应力 {}% · {}", (sim.max_stress_seen * 100.0).round() as u32, if sim.broken_count == 0 { "零断裂完好" } else { "有杆件断裂" })),
                            ];
                            for (ri, (ok, line)) in rows.into_iter().enumerate() {
                                let row = panel(c, 26.0, 118.0 + ri as f32 * 48.0, 414.0, 38.0, 0.0, 0.0, k, HUD_ROW, Color::NONE, 10.0);
                                c.commands().entity(row).with_children(|r| {
                                    r.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(14.0 * k), top: Val::Px(9.0 * k), ..default() }, Text::new(line), TextFont { font: art.font.clone(), font_size: 14.5 * k, ..default() }, TextColor(if ok { Color::srgb(0.46, 0.94, 0.62) } else { TEXT_MUTED })));
                                });
                            }
                            hud_btn(c, art, "重玩优化", PolyBridgeAction::StopSim, 26.0, 276.0, 194.0, 52.0, 0.0, 0.0, k, Color::srgb(0.18, 0.28, 0.40), HUD_BORDER, TEXT_WHITE, 18.0);
                            hud_btn(c, art, "下一关 →", PolyBridgeAction::NextLevel, 238.0, 276.0, 202.0, 52.0, 0.0, 0.0, k, GREEN_BTN, GREEN_DARK, TEXT_WHITE, 18.0);
                        });
                    }
                    SimOutcome::Failed(reason) => {
                        let card = panel(root, 1086.0, 412.0, 456.0, 222.0, ox, oy, k, HUD_DEEP, RED_BTN, 20.0);
                        root.commands().entity(card).with_children(|c| {
                            c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(28.0 * k), top: Val::Px(24.0 * k), ..default() }, Text::new("测试未通过"), TextFont { font: art.font.clone(), font_size: 22.0 * k, ..default() }, TextColor(Color::srgb(1.0, 0.48, 0.44))));
                            c.spawn((Node { position_type: PositionType::Absolute, left: Val::Px(28.0 * k), top: Val::Px(66.0 * k), width: Val::Px(400.0 * k), ..default() }, Text::new(reason.label()), TextFont { font: art.font.clone(), font_size: 16.0 * k, ..default() }, TextColor(TEXT_WHITE)));
                            hud_btn(c, art, "返回建造", PolyBridgeAction::StopSim, 26.0, 144.0, 192.0, 52.0, 0.0, 0.0, k, Color::srgb(0.18, 0.28, 0.40), HUD_BORDER, TEXT_WHITE, 18.0);
                            hud_btn(c, art, "重试测试", PolyBridgeAction::RetrySim, 234.0, 144.0, 196.0, 52.0, 0.0, 0.0, k, GREEN_BTN, GREEN_DARK, TEXT_WHITE, 18.0);
                        });
                    }
                    SimOutcome::Running => {}
                }
            }
        });
}

// ---- Zero-Rebuild 60 FPS Live HUD Updater ----

pub(super) fn animate_poly_bridge_hud(
    s: Res<Session>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut stress_txt: Query<&mut Text, (With<PbHudStressText>, Without<PbHudDragTipText>)>,
    mut stress_segs: Query<(&PbHudStressSeg, &mut BackgroundColor)>,
    mut tip_node: Query<(&mut Node, &mut BorderColor), With<PbHudDragTip>>,
    mut tip_txt: Query<&mut Text, (With<PbHudDragTipText>, Without<PbHudStressText>)>,
) {
    if s.mode != GameMode::PolyBridge || s.library_open {
        return;
    }
    let g = &s.poly_bridge;

    if let Some(sim) = &g.sim {
        let pct = (sim.current_max_stress * 100.0).round() as u32;
        let label = if sim.outcome == SimOutcome::Failed(FailReason::BoatHit) && sim.broken_count == 0 {
            format!("实时峰值应力  {}% · 撞船", pct)
        } else if sim.broken_count > 0 {
            format!("实时峰值应力  {}% · 断裂", pct)
        } else {
            format!("实时峰值应力  {}%", pct)
        };
        for mut t in &mut stress_txt {
            if t.0 != label {
                t.0 = label.clone();
            }
        }
        let lit_count = ((sim.current_max_stress.clamp(0.0, 1.0)) * 16.0).round() as usize;
        for (seg, mut bg) in &mut stress_segs {
            if seg.0 < lit_count {
                let frac = seg.0 as f32 / 16.0;
                bg.0 = if frac < 0.45 {
                    Color::srgb(0.16, 0.80, 0.45)
                } else if frac < 0.72 {
                    Color::srgb(0.98, 0.76, 0.18)
                } else {
                    Color::srgb(0.95, 0.28, 0.22)
                };
            } else {
                bg.0 = HUD_ROW;
            }
        }
    }

    let (Ok(window), Ok((camera, cam_xf))) = (windows.single(), cameras.single()) else {
        return;
    };
    let win_size = Vec2::new(window.width(), window.height());
    let k = (win_size.x / DESIGN_W).min(win_size.y / DESIGN_H);
    let ox = (win_size.x - DESIGN_W * k) * 0.5;
    let oy = (win_size.y - DESIGN_H * k) * 0.5;

    if let Some(drag) = &g.drag {
        let mid_x = 0.5 * (drag.from[0] + drag.to[0]);
        let mid_y = 0.5 * (drag.from[1] + drag.to[1]) + 0.65;
        if let Ok(screen) = camera.world_to_viewport(cam_xf, Vec3::new(mid_x, mid_y, TRUSS_HALF_Z + 0.35)) {
            let msg = if drag.valid {
                format!("{} {:.1}m · 费用 {}", drag.mat.label(), drag.len, drag.cost)
            } else {
                format!("{} {:.1}m · {}", drag.mat.label(), drag.len, drag.reason)
            };
            for (mut node, mut bc) in &mut tip_node {
                node.display = Display::Flex;
                node.left = Val::Px((screen.x - 85.0 * k).clamp(ox + 90.0 * k, ox + (DESIGN_W - 240.0) * k));
                node.top = Val::Px((screen.y - 46.0 * k).clamp(oy + 90.0 * k, oy + (DESIGN_H - 220.0) * k));
                bc.0 = if drag.valid { CYAN_GLOW } else { RED_BTN };
            }
            for mut t in &mut tip_txt {
                if t.0 != msg {
                    t.0 = msg.clone();
                }
            }
        }
    } else {
        for (mut node, _) in &mut tip_node {
            node.display = Display::None;
        }
    }
}
