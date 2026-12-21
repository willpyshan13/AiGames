//! Approved v3: authored maps, one ground projection, and player-controlled walking.
use super::builder_puzzle_ui::{actor, button};
use super::builder_redesign::{bn, centered, path_icon, stroke};
use super::builder_v3_kit::*;
use super::*;
use crate::cloud_walk_game::{COUNT, CloudWalk, Map, Progress};
use crate::puzzle_game::Bridge;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CloudAction {
    Material(Bridge),
    Erase,
    Undo,
    Restart,
    Enter,
    AutoCross,
    NextStage,
    Back,
    Move(i32, i32),
    Stage(usize),
}
pub(super) struct CloudArt {
    pub sky: Handle<Image>,
    island: Handle<Image>,
    pub tiles: Handle<Image>,
}
pub(super) fn load_cloud_art(a: &AssetServer) -> CloudArt {
    CloudArt {
        sky: a.load(image_asset_path("builders/cloud-bridge-sky-v1.png")),
        island: a.load(image_asset_path("builders/cloud-walk-v3/island.png")),
        tiles: a.load(image_asset_path("builders/cloud-walk-v3/tiles.png")),
    }
}
pub(super) fn load_cloud_walk() -> CloudWalk {
    fs::read(save_directory().join("cloud-walk-v3.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<Progress>(&b).ok())
        .filter(Progress::valid)
        .map(CloudWalk::restore)
        .unwrap_or_default()
}
pub(super) fn persist_cloud_walk(s: &mut Session) {
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        fs::create_dir_all(save_directory())?;
        let mut path = save_directory().join("cloud-walk-v3.json");
        if let Ok(b) = fs::read(&path) {
            if !serde_json::from_slice::<Progress>(&b).is_ok_and(|p| p.valid()) {
                let t = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)?
                    .as_millis();
                if fs::copy(&path, path.with_extension(format!("unreadable-{t}.json"))).is_err() {
                    path = path.with_extension(format!("recovery-{t}.json"));
                }
            }
        }
        let temp = path.with_extension("tmp");
        fs::write(&temp, serde_json::to_vec_pretty(&s.cloud_walk.snapshot())?)?;
        fs::rename(temp, path)?;
        Ok(())
    })();
    if let Err(e) = result {
        s.cloud_walk.message = format!("暂未保存，搭建仍在当前游戏：{e}");
    }
}
pub(super) fn cloud_action(s: &mut Session, a: CloudAction) {
    let g = &mut s.cloud_walk;
    match a {
        CloudAction::Material(b) => {
            if g.walking {
                g.to_build();
            }
            g.material = b;
            g.erase = false;
            g.message = if b == Bridge::Stone {
                "已选石桥（抗风）· 点发光风口或普通缺口搭桥".into()
            } else {
                "已选木桥 · 点发光缺口搭桥".into()
            };
        }
        CloudAction::Erase => {
            if g.walking {
                g.to_build();
            }
            g.erase = !g.erase;
            g.message = if g.erase {
                "拆除模式 · 点已铺桥块即可收回建材".into()
            } else {
                "搭桥模式 · 点发光缺口放置桥块".into()
            };
        }
        CloudAction::Undo => g.undo(),
        CloudAction::Restart => g.restart(),
        CloudAction::Enter => g.enter(),
        CloudAction::AutoCross => {
            if g.walking && !g.won {
                g.to_build();
            } else {
                g.start_auto_walk();
            }
        }
        CloudAction::NextStage => {
            let next = (g.stage + 1) % COUNT;
            g.choose(next);
        }
        CloudAction::Back => g.to_build(),
        CloudAction::Move(x, z) => {
            g.move_dir(x, z);
        }
        CloudAction::Stage(n) => g.choose(n),
    }
}
fn canvas(w: f32, h: f32) -> (f32, Vec2) {
    let k = (w / 1280.).min(h / 720.);
    (k, Vec2::new((w - 1280. * k) * 0.5, (h - 720. * k) * 0.5))
}
fn portrait_cloud_compact(h: f32) -> bool {
    h < 520.
}
fn portrait_cloud_panel_top(h: f32) -> f32 {
    let t = ((h - 360.) / 160.).clamp(0., 1.);
    86. + 16. * t
}
fn portrait_cloud_dock_budget(h: f32) -> f32 {
    let t = ((h - 360.) / 160.).clamp(0., 1.);
    94. + 44. * t
}
fn portrait_cloud_panel_height(h: f32) -> f32 {
    let panel_top = portrait_cloud_panel_top(h);
    let preferred = (h * 0.72).max(64.);
    // Compact portrait hides the duplicate status message and compresses the
    // header/dock so the route keeps more of the available vertical space.
    let available = (h - panel_top - 10. - 8. - portrait_cloud_dock_budget(h)).max(64.);
    preferred.min(available)
}
fn cloud_background_cover_rect(
    width: f32,
    height: f32,
    viewport_width: f32,
    viewport_height: f32,
) -> Rect {
    let target_aspect = viewport_width.max(1.) / viewport_height.max(1.);
    let source_aspect = width / height;
    if target_aspect > source_aspect {
        let crop_height = (width / target_aspect).clamp(1., height);
        let top = (height - crop_height) * 0.5;
        Rect::new(0., top, width, top + crop_height)
    } else {
        let crop_width = (height * target_aspect).clamp(1., width);
        let left = (width - crop_width) * 0.5;
        Rect::new(left, 0., left + crop_width, height)
    }
}
#[derive(Clone, Copy)]
struct Projection {
    origin: Vec2,
    u: f32,
}
impl Projection {
    fn new(m: &Map) -> Self {
        let mut lo = Vec2::splat(f32::MAX);
        let mut hi = Vec2::splat(f32::MIN);
        for &[x, z] in &m.islands {
            for dx in [-1.5, 1.5] {
                for dz in [-1.5, 1.5] {
                    let p = Vec2::new(
                        x as f32 + dx - z as f32 - dz,
                        (x as f32 + dx + z as f32 + dz) * 0.48,
                    );
                    lo = lo.min(p);
                    hi = hi.max(p);
                }
            }
        }
        // Center generously across the unobstructed sunlit sky between top pills and bottom dock.
        let size = hi - lo;
        let u = (960. / size.x).min(410. / (size.y + 3.)).min(52.);
        Self {
            origin: Vec2::new(
                140. + (1000. - size.x * u) * 0.5 - lo.x * u,
                104. + (424. - (size.y + 2.4) * u) * 0.5 - lo.y * u,
            ),
            u,
        }
    }
    fn point(self, x: f32, z: f32) -> Vec2 {
        self.origin + Vec2::new(x - z, (x + z) * 0.48) * self.u
    }
    fn grid(self, p: Vec2) -> [i32; 2] {
        let v = (p - self.origin) / self.u;
        [
            ((v.x + v.y / 0.48) * 0.5).round() as i32,
            ((v.y / 0.48 - v.x) * 0.5).round() as i32,
        ]
    }
}
pub(super) fn cloud_cell_screen(s: &Session, id: usize, w: f32, h: f32) -> Vec2 {
    if w < h {
        let (point, _, _) =
            portrait_cloud_geometry(&s.cloud_walk.map, s.cloud_walk.map.cells[id].at, w, h);
        return point;
    }
    let (k, o) = canvas(w, h);
    let c = s.cloud_walk.map.cells[id].at;
    o + Projection::new(&s.cloud_walk.map).point(c[0] as f32, c[1] as f32) * k
}
fn portrait_cloud_geometry(map: &Map, cell: [i32; 2], w: f32, h: f32) -> (Vec2, f32, f32) {
    let panel_top = portrait_cloud_panel_top(h);
    // Rotate the authored landscape route for portrait so the play area fills
    // the tall board instead of shrinking to a horizontal strip.
    // Keep the hit-test transform identical to the rendered board, including
    // short-screen dock sizing.
    let panel_h = portrait_cloud_panel_height(h);
    let panel_w = w - 24.;
    let q = Projection::new(map);
    // The approved phone portrait places the two islands as the main focal
    // point. A 600px fit shrank them to a narrow cluster with unused sky on
    // both sides; tighten the horizontal design bounds while retaining the
    // vertical clamp so all six maps still fit inside the board.
    let scale = ((panel_w - 24.) / 480.).min((panel_h - 28.) / 790.);
    let source = q.point(cell[0] as f32, cell[1] as f32);
    let rotated = Vec2::new(680. - source.y, source.x - 260.);
    let island_half = 7.142 * q.u * scale * 0.49;
    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    for [x, z] in map
        .cells
        .iter()
        .map(|c| c.at)
        .chain(map.islands.iter().copied())
    {
        let p = q.point(x as f32, z as f32);
        let rotated_x = 680. - p.y;
        min_x = min_x.min(rotated_x);
        max_x = max_x.max(rotated_x);
    }
    min_x -= island_half;
    max_x += island_half;
    let side_inset = ((panel_w - (max_x - min_x) * scale).max(0.)) * 0.5;
    (
        Vec2::new(
            12. + side_inset + (rotated.x - min_x) * scale,
            panel_top + 14. + rotated.y * scale,
        ),
        scale,
        panel_top,
    )
}
fn portrait_cloud_cell_at(map: &Map, point: Vec2, w: f32, h: f32) -> Option<usize> {
    let q = Projection::new(map);
    let fit = portrait_cloud_geometry(map, map.cells.first()?.at, w, h).1;
    let tolerance = (q.u * fit * 0.58).powi(2);
    map.cells
        .iter()
        .enumerate()
        .map(|(id, cell)| {
            let center = portrait_cloud_geometry(map, cell.at, w, h).0;
            (id, center.distance_squared(point))
        })
        .min_by(|left, right| left.1.total_cmp(&right.1))
        .filter(|(_, distance)| *distance <= tolerance)
        .map(|(id, _)| id)
}
fn ink() -> Color {
    Color::srgb(0.06, 0.20, 0.24)
}
fn blue() -> Color {
    Color::srgb(0.02, 0.48, 0.98)
}
fn cream() -> Color {
    Color::srgb(1., 0.99, 0.95)
}
/// Redesigned HUD palette: deep sea-glass panels let the cloud sea stay the
/// visual focus, with warm gold for progress and blue for the main action.
fn navy() -> Color {
    Color::srgba(0.05, 0.17, 0.28, 0.88)
}
fn white() -> Color {
    Color::srgb(0.97, 0.99, 1.)
}
fn pale() -> Color {
    Color::srgb(0.72, 0.85, 0.95)
}
fn gold() -> Color {
    Color::srgb(1., 0.70, 0.24)
}
fn hud_panel(p: &mut ChildSpawnerCommands, r: [f32; 4], k: f32, fill: Color, radius: f32) {
    p.spawn((
        WorldInputBlocker,
        bn(r[0], r[1], r[2], r[3], k),
        BackgroundColor(fill),
        BorderRadius::all(Val::Px(radius * k)),
    ));
}
fn hud_pill(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    r: [f32; 4],
    label: impl Into<String>,
    size: f32,
    fg: Color,
    fill: Color,
    k: f32,
) {
    p.spawn((
        bn(r[0], r[1], r[2], r[3], k),
        BackgroundColor(fill),
        BorderRadius::all(Val::Px(14. * k)),
    ));
    centered(p, art, label, r, size, fg, k);
}
/// One quadrant of the isometric direction pad. The arrow is drawn with
/// strokes so it never depends on a font glyph being available.
fn dir_button(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    dx: i32,
    dz: i32,
    label: &str,
    r: [f32; 4],
    k: f32,
) {
    button(
        p,
        art,
        "",
        Action::CloudWalk(CloudAction::Move(dx, dz)),
        r,
        Color::srgb(0.76, 0.89, 1.),
        18.,
        false,
        k,
    );
    let arrow: &[(f32, f32)] = match (dx, dz) {
        (-1, 0) => &[(0.8, 0.8), (0.2, 0.2), (0.5, 0.2), (0.2, 0.2), (0.2, 0.5)],
        (0, -1) => &[(0.2, 0.8), (0.8, 0.2), (0.5, 0.2), (0.8, 0.2), (0.8, 0.5)],
        (0, 1) => &[(0.8, 0.2), (0.2, 0.8), (0.5, 0.8), (0.2, 0.8), (0.2, 0.5)],
        _ => &[(0.2, 0.2), (0.8, 0.8), (0.8, 0.5), (0.8, 0.8), (0.5, 0.8)],
    };
    let side = (r[3] - 16.).min(38.);
    path_icon(
        p,
        arrow,
        [r[0] + 12., r[1] + (r[3] - side) * 0.5, side, side],
        blue(),
        k,
    );
    centered(
        p,
        art,
        label,
        [r[0] + side + 20., r[1], r[2] - side - 26., r[3]],
        18.,
        ink(),
        k,
    );
}
fn bridge(p: &mut ChildSpawnerCommands, art: &Art, b: Bridge, r: [f32; 4], k: f32) {
    bridge_rotated(p, art, b, r, k, 0.);
}
fn bridge_rotated(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    b: Bridge,
    r: [f32; 4],
    k: f32,
    angle: f32,
) {
    p.spawn((
        bn(r[0], r[1], r[2], r[3], k),
        Transform::from_rotation(Quat::from_rotation_z(angle)),
        ImageNode {
            image: art.cloud_walk.tiles.clone(),
            rect: Some(if b == Bridge::Wood {
                Rect::new(48., 197., 850., 736.)
            } else {
                Rect::new(924., 197., 1727., 737.)
            }),
            ..default()
        },
    ));
}
fn diamond(
    p: &mut ChildSpawnerCommands,
    q: Projection,
    x: f32,
    z: f32,
    color: Color,
    width: f32,
    k: f32,
) {
    let a = [
        q.point(x - 0.5, z - 0.5),
        q.point(x + 0.5, z - 0.5),
        q.point(x + 0.5, z + 0.5),
        q.point(x - 0.5, z + 0.5),
    ];
    for i in 0..4 {
        stroke(p, a[i], a[(i + 1) % 4], width, color, k);
    }
}
#[derive(Component)]
pub(super) struct CloudWalkActor;
pub(super) fn cloud_walk_ui(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    let g = &s.cloud_walk;
    if w < h {
        cloud_walk_portrait(commands, s, art, w, h);
        return;
    }
    let (k, o) = canvas(w, h);
    let q = Projection::new(&g.map);
    let u = q.u;
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Px(w),
                height: Val::Px(h),
                position_type: PositionType::Absolute,
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|p| {
            p.spawn(bn(o.x / k, o.y / k, 1280., 720., k))
                .with_children(|p| {
                    // BuilderBackdrop draws one continuous sky over the full window,
                    // including wide-screen margins; a second canvas image makes seams.

                    let mut islands = g.map.islands.clone();
                    islands.sort_by_key(|c| c[0] + c[1]);
                    // The generated cap occupies 84% of sprite width and 47% of height.
                    // Calibrate that footprint to exactly 3 × 3 ground cells.
                    for [x, z] in islands {
                        let c = q.point(x as f32, z as f32);
                        p.spawn((
                            bn(
                                c.x - 0.49 * 7.142 * u,
                                c.y - 0.35 * 6.15 * u,
                                7.142 * u,
                                6.15 * u,
                                k,
                            ),
                            ImageNode::new(art.cloud_walk.island.clone()),
                        ));
                    }
                    for (id, c) in g.map.cells.iter().enumerate() {
                        let [x, z] = c.at;
                        let at = q.point(x as f32, z as f32);
                        if c.gap {
                            if let Some(b) = g.plan.bridges.get(&id) {
                                bridge(
                                    p,
                                    art,
                                    *b,
                                    [at.x - u, at.y - 0.48 * u, 2. * u, 1.13 * u],
                                    k,
                                );
                                if c.wind {
                                    p.spawn((
                                        bn(at.x - 1.35 * u, at.y - 0.55 * u, 2.7 * u, 1.3 * u, k),
                                        ImageNode::new(art.v3.wind_ribbons.clone()),
                                    ));
                                    let (tag_txt, tag_bg, tag_bd, tag_fg) = if *b == Bridge::Stone {
                                        (
                                            "石桥抗风",
                                            Color::srgba(0.86, 0.98, 0.89, 0.96),
                                            V3_GREEN_BORDER,
                                            Color::srgb(0.09, 0.40, 0.17),
                                        )
                                    } else {
                                        (
                                            "需换石桥!",
                                            Color::srgba(1.0, 0.90, 0.86, 0.96),
                                            Color::srgb(0.88, 0.38, 0.22),
                                            Color::srgb(0.62, 0.16, 0.08),
                                        )
                                    };
                                    let tr = [at.x - 42., at.y - 0.96 * u - 14., 84., 22.];
                                    p.spawn((
                                        bn(tr[0], tr[1], tr[2], tr[3], k),
                                        BackgroundColor(tag_bg),
                                        BorderColor(tag_bd),
                                        BorderRadius::all(Val::Px(11. * k)),
                                    ))
                                    .entry::<Node>()
                                    .and_modify(move |mut n| {
                                        n.border = UiRect::all(Val::Px((1.6 * k).max(1.)));
                                    });
                                    centered(p, art, tag_txt, tr, 11.5, tag_fg, k);
                                }
                            } else if c.wind {
                                p.spawn((
                                    bn(at.x - 1.24 * u, at.y - 0.78 * u, 2.48 * u, 1.70 * u, k),
                                    ImageNode::new(art.v3.slot_wind.clone()),
                                ));
                                let tr = [at.x - 52., at.y - 1.05 * u - 14., 104., 23.];
                                p.spawn((
                                    bn(tr[0], tr[1], tr[2], tr[3], k),
                                    BackgroundColor(Color::srgb(0.95, 0.52, 0.12)),
                                    BorderColor(Color::srgb(1.0, 0.96, 0.81)),
                                    BorderRadius::all(Val::Px(11.5 * k)),
                                ))
                                .entry::<Node>()
                                .and_modify(move |mut n| {
                                    n.border = UiRect::all(Val::Px((1.8 * k).max(1.)));
                                });
                                centered(p, art, "风口 · 需石桥", tr, 11.5, Color::WHITE, k);
                            } else {
                                p.spawn((
                                    bn(at.x - 0.96 * u, at.y - 0.62 * u, 1.92 * u, 1.28 * u, k),
                                    ImageNode::new(art.v3.slot_normal.clone()),
                                ));
                            }
                        } else {
                            diamond(
                                p,
                                q,
                                x as f32,
                                z as f32,
                                Color::srgba(0.13, 0.46, 0.22, 0.14),
                                0.7,
                                k,
                            );
                        }
                    }
                    // Goal island golden halo + 3D Star
                    let c = g.map.cells[g.map.goal].at;
                    let at = q.point(c[0] as f32, c[1] as f32);
                    p.spawn((
                        bn(at.x - 1.15 * u, at.y - 1.60 * u, 2.30 * u, 2.30 * u, k),
                        ImageNode::new(art.v3.fb_glow_warm.clone()),
                    ));
                    actor(
                        p,
                        art,
                        1,
                        [at.x - 0.74 * u, at.y - 1.32 * u, 1.48 * u, 1.48 * u],
                        k,
                    );
                    // Bonus Star Crystal island
                    if let Some(id) = g.map.gem.filter(|_| !g.gem_taken) {
                        let c = g.map.cells[id].at;
                        let at = q.point(c[0] as f32, c[1] as f32);
                        p.spawn((
                            bn(at.x - 0.88 * u, at.y - 1.56 * u, 1.76 * u, 1.76 * u, k),
                            ImageNode::new(art.v3.ico_gem.clone()),
                        ));
                        let tag = if g.map.spec.required {
                            "必取星晶"
                        } else {
                            "支路星晶 (可选)"
                        };
                        let tr = [at.x - 56., at.y + 0.36 * u, 112., 22.];
                        p.spawn((
                            bn(tr[0], tr[1], tr[2], tr[3], k),
                            BackgroundColor(Color::srgba(0.95, 0.99, 1.0, 0.95)),
                            BorderColor(Color::srgb(0.28, 0.75, 0.89)),
                            BorderRadius::all(Val::Px(11. * k)),
                        ))
                        .entry::<Node>()
                        .and_modify(move |mut n| {
                            n.border = UiRect::all(Val::Px((1.6 * k).max(1.)));
                        });
                        centered(p, art, tag, tr, 11.5, Color::srgb(0.04, 0.38, 0.54), k);
                    }
                    // Glossy yellow chibi robot on start/current tile
                    let c = g.map.cells[g.robot].at;
                    let at = q.point(c[0] as f32, c[1] as f32);
                    p.spawn((
                        CloudWalkActor,
                        bn(at.x - 0.60 * u, at.y - 1.44 * u, 1.20 * u, 1.46 * u, k),
                        ImageNode {
                            image: art.puzzle.actors.clone(),
                            rect: Some(Rect::new(82., 48., 356., 402.)),
                            flip_x: g.face_left,
                            ..default()
                        },
                    ));

                    // ===== 顶栏：阳光暖木奶白悬浮胶囊（0 块深灰大面板）=====
                    v3_back_button(p, art, [18., 14., 46., 46.], k);
                    v3_wood_badge(
                        p,
                        art,
                        [74., 14., 162., 46.],
                        art.cloud_walk.tiles.clone(),
                        Some(Rect::new(48., 197., 850., 736.)),
                        "云桥工程师",
                        k,
                    );
                    // Stage badge capsule
                    v3_panel(
                        p,
                        [246., 15., 184., 44.],
                        V3_CREAM,
                        V3_CREAM_BORDER,
                        V3_CREAM_LIP,
                        22.,
                        k,
                    );
                    p.spawn((
                        bn(254., 23., 58., 28., k),
                        BackgroundColor(V3_AMBER_FILL),
                        BorderColor(Color::srgb(0.90, 0.65, 0.24)),
                        BorderRadius::all(Val::Px(14. * k)),
                    ))
                    .entry::<Node>()
                    .and_modify(move |mut n| {
                        n.border = UiRect::all(Val::Px((1.4 * k).max(1.)));
                    });
                    centered(
                        p,
                        art,
                        format!("第{}关", g.stage + 1),
                        [254., 23., 58., 28.],
                        13.,
                        Color::srgb(0.42, 0.24, 0.04),
                        k,
                    );
                    centered(
                        p,
                        art,
                        g.map.spec.title.clone(),
                        [316., 15., 106., 44.],
                        15.5,
                        V3_INK,
                        k,
                    );

                    // Center compact 1..6 level stepper capsule
                    v3_panel(
                        p,
                        [478., 14., 324., 46.],
                        V3_CREAM,
                        V3_CREAM_BORDER,
                        V3_CREAM_LIP,
                        23.,
                        k,
                    );
                    for n in 0..COUNT {
                        let x = 496. + n as f32 * 50.;
                        if n + 1 < COUNT {
                            let done_line = g.progress.stars[n] > 0;
                            stroke(
                                p,
                                Vec2::new(x + 30., 37.),
                                Vec2::new(x + 50., 37.),
                                3.,
                                if done_line {
                                    Color::srgb(0.29, 0.76, 0.39)
                                } else {
                                    Color::srgb(0.87, 0.78, 0.62)
                                },
                                k,
                            );
                        }
                        let is_cur = n == g.stage;
                        let is_done = g.progress.stars[n] > 0;
                        let (fill, bd, lip, fg, lbl) = if is_cur {
                            (
                                Color::srgb(0.96, 0.56, 0.10),
                                Color::srgb(1.0, 0.95, 0.77),
                                Color::srgb(0.68, 0.33, 0.03),
                                Color::WHITE,
                                format!("{}", n + 1),
                            )
                        } else if is_done {
                            (
                                Color::srgb(0.24, 0.72, 0.35),
                                Color::srgb(0.85, 0.99, 0.88),
                                Color::srgb(0.12, 0.46, 0.20),
                                Color::WHITE,
                                "✓".into(),
                            )
                        } else {
                            (
                                Color::srgb(0.94, 0.89, 0.81),
                                Color::srgb(0.84, 0.76, 0.62),
                                Color::srgb(0.75, 0.65, 0.50),
                                V3_INK_SOFT,
                                format!("{}", n + 1),
                            )
                        };
                        let (w_dot, h_dot, y_dot) = if is_cur {
                            (34., 32., 21.)
                        } else {
                            (28., 28., 23.)
                        };
                        v3_button(
                            p,
                            art,
                            [x - (w_dot - 28.) * 0.5, y_dot, w_dot, h_dot],
                            lbl,
                            if is_cur { 15.5 } else { 14. },
                            fg,
                            fill,
                            bd,
                            lip,
                            h_dot * 0.5,
                            Action::CloudWalk(CloudAction::Stage(n)),
                            k,
                        );
                    }

                    // Right crystal & star status capsule + ? help
                    v3_panel(
                        p,
                        [1028., 15., 176., 44.],
                        V3_CREAM,
                        V3_CREAM_BORDER,
                        V3_CREAM_LIP,
                        22.,
                        k,
                    );
                    p.spawn((
                        bn(1040., 26., 22., 22., k),
                        ImageNode::new(art.v3.ico_gem.clone()),
                    ));
                    centered(
                        p,
                        art,
                        if g.map.gem.is_none() {
                            "—".into()
                        } else {
                            format!("{}/1", usize::from(g.gem_taken))
                        },
                        [1062., 15., 40., 44.],
                        14.5,
                        Color::srgb(0.05, 0.48, 0.71),
                        k,
                    );
                    p.spawn((
                        bn(1106., 27., 2., 20., k),
                        BackgroundColor(Color::srgb(0.87, 0.76, 0.58)),
                    ));
                    v3_star_strip(p, art, 1118., 27., 20., 4., g.progress.stars[g.stage], k);
                    v3_help_button(p, art, [1214., 14., 46., 46.], k);

                    // ===== 轻盈单行提示胶囊 =====
                    v3_toast_pill(p, art, [300., 584., 680., 30.], g.message.clone(), 13.5, k);

                    // ===== 底部：统一暖木奶白工程师操作坞 =====
                    v3_panel(
                        p,
                        [212., 624., 856., 80.],
                        V3_CREAM,
                        V3_CREAM_BORDER,
                        V3_CREAM_LIP,
                        24.,
                        k,
                    );
                    for (i, b) in [Bridge::Wood, Bridge::Stone].into_iter().enumerate() {
                        let x = 228. + i as f32 * 144.;
                        let selected = !g.walking && !g.erase && g.material == b;
                        let (fill, bd, lip) = if selected {
                            (V3_AMBER_FILL, V3_AMBER_BORDER, V3_AMBER_LIP)
                        } else {
                            (V3_CREAM_CARD, V3_CREAM_BORDER, V3_CREAM_LIP)
                        };
                        let y = if selected { 632. } else { 635. };
                        v3_button(
                            p,
                            art,
                            [x, y, 134., 58.],
                            "",
                            15.,
                            V3_INK,
                            fill,
                            bd,
                            lip,
                            17.,
                            Action::CloudWalk(CloudAction::Material(b)),
                            k,
                        );
                        bridge(p, art, b, [x + 8., y + 10., 56., 38.], k);
                        centered(
                            p,
                            art,
                            if b == Bridge::Wood { "木桥" } else { "石桥" },
                            [x + 64., y + 7., 64., 24.],
                            15.5,
                            V3_INK,
                            k,
                        );
                        let rem = g.remaining(b);
                        centered(
                            p,
                            art,
                            format!("剩 ×{rem}"),
                            [x + 64., y + 31., 64., 22.],
                            14.,
                            if rem == 0 {
                                V3_DANGER_INK
                            } else if b == Bridge::Stone {
                                Color::srgb(0.15, 0.41, 0.66)
                            } else {
                                Color::srgb(0.76, 0.37, 0.0)
                            },
                            k,
                        );
                        if b == Bridge::Stone {
                            let badge = [x + 88., y - 9., 40., 18.];
                            p.spawn((
                                bn(badge[0], badge[1], badge[2], badge[3], k),
                                BackgroundColor(V3_BLUE_HELP),
                                BorderColor(V3_BLUE_BORDER),
                                BorderRadius::all(Val::Px(9. * k)),
                            ))
                            .entry::<Node>()
                            .and_modify(move |mut n| {
                                n.border = UiRect::all(Val::Px((1.3 * k).max(1.)));
                            });
                            centered(p, art, "抗风", badge, 10.5, Color::WHITE, k);
                        }
                    }

                    // Divider 1
                    p.spawn((
                        bn(516., 638., 2., 52., k),
                        BackgroundColor(Color::srgba(0.84, 0.69, 0.48, 0.75)),
                    ));

                    // Tool pills: 拆除 / 撤销 / 重来
                    for (i, (act, lbl)) in [
                        (CloudAction::Erase, "拆除"),
                        (CloudAction::Undo, "撤销"),
                        (CloudAction::Restart, "重来"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let x = 528. + i as f32 * 94.;
                        let active = act == CloudAction::Erase && g.erase;
                        let (fill, bd, lip, fg) = if active {
                            (V3_DANGER_FILL, V3_DANGER_BORDER, Color::srgb(0.72, 0.36, 0.32), V3_DANGER_INK)
                        } else {
                            (V3_CREAM_CARD, V3_CREAM_BORDER, V3_CREAM_LIP, V3_INK)
                        };
                        v3_button(
                            p,
                            art,
                            [x, 638., 86., 52.],
                            lbl,
                            15.5,
                            fg,
                            fill,
                            bd,
                            lip,
                            16.,
                            Action::CloudWalk(act),
                            k,
                        );
                    }

                    // Divider 2
                    p.spawn((
                        bn(814., 638., 2., 52., k),
                        BackgroundColor(Color::srgba(0.84, 0.69, 0.48, 0.75)),
                    ));

                    // Glossy emerald hero CTA: ▶ 出发过桥 (or 下一关 → on win / 返回调整 while walking)
                    let (cta_lbl, cta_act) = if g.won {
                        ("下一关 →", CloudAction::NextStage)
                    } else if g.walking {
                        ("返回调整", CloudAction::Back)
                    } else {
                        ("▶ 出发过桥", CloudAction::AutoCross)
                    };
                    v3_hero_green(
                        p,
                        art,
                        [828., 634., 224., 60.],
                        cta_lbl,
                        20.5,
                        Action::CloudWalk(cta_act),
                        k,
                    );
                });
        });
}

/// Tall-phone layout keeps the playable cloud route as the main panel and
/// places every build/walk tool in a compact dock below it.
fn cloud_walk_portrait(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    let g = &s.cloud_walk;
    let compact = portrait_cloud_compact(h);
    let panel_top = portrait_cloud_panel_top(h);
    let panel_h = portrait_cloud_panel_height(h);
    let panel_w = w - 24.;
    let tool_top = if compact { 18. } else { 22. };
    let tool_height = if compact { 40. } else { 50. };
    let stages_top = if compact { 60. } else { 76. };
    let stage_height = if compact { 22. } else { 26. };
    let q = Projection::new(&g.map);
    let map_point = |at: [i32; 2]| {
        let (screen, _, _) = portrait_cloud_geometry(&g.map, at, w, h);
        screen - Vec2::new(12., panel_top)
    };
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Px(w),
                height: Val::Px(h),
                position_type: PositionType::Absolute,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.48, 0.72, 0.84)),
        ))
        .with_children(|screen| {
            let bg = ImageNode {
                rect: Some(cloud_background_cover_rect(1672., 941., w, h)),
                image_mode: NodeImageMode::Stretch,
                ..ImageNode::new(art.cloud_walk.sky.clone())
            };
            screen.spawn((
                bg,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    right: Val::ZERO,
                    top: Val::ZERO,
                    bottom: Val::ZERO,
                    ..default()
                },
            ));
            screen
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(10.),
                        right: Val::Px(10.),
                        top: Val::Px(8.),
                        height: Val::Px(48.),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        padding: UiRect::horizontal(Val::Px(7.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.16, 0.27, 0.88)),
                    BorderRadius::all(Val::Px(14.)),
                ))
                .with_children(|head| {
                    button(
                        head,
                        art,
                        "‹",
                        Action::Library,
                        [0., 0., 38., 36.],
                        cream(),
                        19.,
                        false,
                        1.,
                    );
                    centered(
                        head,
                        art,
                        "云桥工程师",
                        [w * 0.25, 0., w * 0.38, 40.],
                        17.,
                        cream(),
                        1.,
                    );
                    centered(
                        head,
                        art,
                        format!("第{}关", g.stage + 1),
                        [w * 0.68, 0., w * 0.18, 36.],
                        14.,
                        gold(),
                        1.,
                    );
                    button(
                        head,
                        art,
                        "?",
                        Action::Help,
                        [w - 52., 0., 38., 36.],
                        blue(),
                        18.,
                        true,
                        1.,
                    );
                });
            screen
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(12.),
                        right: Val::Px(12.),
                        top: Val::Px(if compact { 56. } else { 62. }),
                        height: Val::Px(if compact { 26. } else { 42. }),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        padding: UiRect::horizontal(Val::Px(8.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.16, 0.27, 0.82)),
                    BorderRadius::all(Val::Px(12.)),
                ))
                .with_children(|bar| {
                    centered(
                        bar,
                        art,
                        g.map.spec.title.clone(),
                        [w * 0.02, 0., w * 0.44, if compact { 24. } else { 36. }],
                        if compact { 11. } else { 14. },
                        cream(),
                        1.,
                    );
                    centered(
                        bar,
                        art,
                        format!(
                            "★ {}   桥 {}/{}",
                            g.progress.stars[g.stage],
                            g.plan.bridges.len(),
                            g.map.cells.iter().filter(|c| c.gap).count()
                        ),
                        [w * 0.49, 0., w * 0.43, if compact { 24. } else { 36. }],
                        if compact { 10. } else { 12. },
                        gold(),
                        1.,
                    );
                });
            screen
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(12.),
                        top: Val::Px(panel_top),
                        width: Val::Px(panel_w),
                        height: Val::Px(panel_h),
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.64, 0.84, 0.91, 0.42)),
                    BorderColor(Color::srgba(1., 1., 1., 0.7)),
                    BorderRadius::all(Val::Px(18.)),
                ))
                .with_children(|board| {
                    for island in &g.map.islands {
                        let at = map_point(*island);
                        let (_, scale, _) = portrait_cloud_geometry(&g.map, *island, w, h);
                        let size = 7.142 * q.u * scale;
                        board.spawn((
                            bn(
                                at.x - size * 0.49,
                                at.y - size * 0.35,
                                size,
                                size * 0.86,
                                1.,
                            ),
                            ImageNode::new(art.cloud_walk.island.clone()),
                        ));
                    }
                    for (id, cell) in g.map.cells.iter().enumerate() {
                        let at = map_point(cell.at);
                        let (_, scale, _) = portrait_cloud_geometry(&g.map, cell.at, w, h);
                        if cell.gap {
                            if let Some(material) = g.plan.bridges.get(&id) {
                                bridge_rotated(
                                    board,
                                    art,
                                    *material,
                                    [
                                        at.x - 0.55 * scale * q.u,
                                        at.y - 0.4 * scale * q.u,
                                        1.1 * scale * q.u,
                                        0.8 * scale * q.u,
                                    ],
                                    1.,
                                    std::f32::consts::FRAC_PI_2,
                                );
                            } else {
                                diamond(
                                    board,
                                    Projection {
                                        origin: at,
                                        u: scale * q.u,
                                    },
                                    0.,
                                    0.,
                                    Color::srgba(0.04, 0.65, 0.96, 0.8),
                                    1.8,
                                    1.,
                                );
                            }
                            if cell.wind {
                                let wu = scale * q.u;
                                for d in [-0.11, 0.09] {
                                    stroke(
                                        board,
                                        at + Vec2::new(-0.3 * wu, d * wu),
                                        at + Vec2::new(0.3 * wu, d * wu - 0.1 * wu),
                                        2.,
                                        Color::srgb(0.1, 0.67, 0.97),
                                        1.,
                                    );
                                }
                            }
                        }
                    }
                    let goal = map_point(g.map.cells[g.map.goal].at);
                    actor(board, art, 1, [goal.x - 22., goal.y - 38., 44., 44.], 1.);
                    if let Some(id) = g.map.gem.filter(|_| !g.gem_taken) {
                        let gem = map_point(g.map.cells[id].at);
                        sprite(board, art, 7, [gem.x - 13., gem.y - 36., 26., 40.], 1.);
                    }
                    let pos = map_point(g.map.cells[g.robot].at);
                    board.spawn((
                        CloudWalkActor,
                        bn(pos.x - 17., pos.y - 42., 34., 42., 1.),
                        ImageNode {
                            image: art.builder.tiles.clone(),
                            rect: Some(Rect::new(1016., 469., 1247., 843.)),
                            flip_x: g.face_left,
                            ..default()
                        },
                    ));
                });
            let dock_y = panel_top + panel_h + 10.;
            screen
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(10.),
                        right: Val::Px(10.),
                        top: Val::Px(dock_y),
                        bottom: Val::Px(8.),
                        padding: UiRect::all(Val::Px(if compact { 6. } else { 8. })),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(if compact { 2. } else { 5. }),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.16, 0.27, 0.91)),
                    BorderRadius::all(Val::Px(16.)),
                ))
                .with_children(|dock| {
                    centered(
                        dock,
                        art,
                        if g.won {
                            "到达终点！"
                        } else if g.walking {
                            "过桥模式 · 按住方向移动"
                        } else {
                            "搭桥模式 · 点蓝色缺口放桥"
                        },
                        [0., 0., w - 36., if compact { 18. } else { 20. }],
                        if compact { 11. } else { 13. },
                        cream(),
                        1.,
                    );
                    dock.spawn(Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        top: Val::Px(tool_top),
                        width: Val::Percent(100.),
                        height: Val::Px(tool_height),
                        ..default()
                    })
                    .with_children(|row| {
                        let slots = if g.walking { 5. } else { 6. };
                        let step = (w - 36.) / slots;
                        let button_width = (w - 44.) / slots;
                        if !g.walking {
                            for (i, (b, title)) in [(Bridge::Wood, "木桥"), (Bridge::Stone, "石桥")]
                                .into_iter()
                                .enumerate()
                            {
                                let caption = format!("{} ×{}", title, g.remaining(b));
                                button(
                                    row,
                                    art,
                                    &caption,
                                    Action::CloudWalk(CloudAction::Material(b)),
                                    [i as f32 * step, 0., button_width, tool_height],
                                    if g.material == b && !g.erase {
                                        Color::srgb(0.68, 0.87, 1.)
                                    } else {
                                        cream()
                                    },
                                    11.,
                                    false,
                                    1.,
                                );
                            }
                            button(
                                row,
                                art,
                                if g.erase { "拆除中" } else { "拆除" },
                                Action::CloudWalk(CloudAction::Erase),
                                [2. * step, 0., button_width, tool_height],
                                cream(),
                                11.,
                                false,
                                1.,
                            );
                            button(
                                row,
                                art,
                                "撤销",
                                Action::CloudWalk(CloudAction::Undo),
                                [3. * step, 0., button_width, tool_height],
                                cream(),
                                11.,
                                false,
                                1.,
                            );
                        } else {
                            for (i, (dx, dz, label)) in [
                                (-1, 0, "右上"),
                                (0, -1, "右下"),
                                (0, 1, "左上"),
                                (1, 0, "左下"),
                            ]
                            .into_iter()
                            .enumerate()
                            {
                                button(
                                    row,
                                    art,
                                    label,
                                    Action::CloudWalk(CloudAction::Move(dx, dz)),
                                    [i as f32 * step, 0., button_width, tool_height],
                                    cream(),
                                    12.,
                                    false,
                                    1.,
                                );
                            }
                        }
                        button(
                            row,
                            art,
                            if g.walking {
                                "返回搭桥"
                            } else {
                                "开始过桥"
                            },
                            Action::CloudWalk(if g.walking {
                                CloudAction::Back
                            } else {
                                CloudAction::Enter
                            }),
                            [
                                (if g.walking { 4. } else { 5. }) * step,
                                0.,
                                button_width,
                                tool_height,
                            ],
                            blue(),
                            12.,
                            true,
                            1.,
                        );
                        if !g.walking {
                            button(
                                row,
                                art,
                                "重来",
                                Action::CloudWalk(CloudAction::Restart),
                                [4. * step, 0., button_width, tool_height],
                                cream(),
                                11.,
                                false,
                                1.,
                            );
                        }
                    });
                    dock.spawn(Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        top: Val::Px(stages_top),
                        width: Val::Percent(100.),
                        height: Val::Px(stage_height),
                        ..default()
                    })
                    .with_children(|stages| {
                        for n in 0..COUNT {
                            let title = format!(
                                "{}{}",
                                n + 1,
                                if g.progress.stars[n] > 0 { "★" } else { "" }
                            );
                            button(
                                stages,
                                art,
                                &title,
                                Action::CloudWalk(CloudAction::Stage(n)),
                                [
                                    n as f32 * (w - 36.) / COUNT as f32,
                                    0.,
                                    (w - 44.) / COUNT as f32,
                                    stage_height,
                                ],
                                if n == g.stage { gold() } else { cream() },
                                11.,
                                false,
                                1.,
                            );
                        }
                    });
                    if !compact {
                        centered(
                            dock,
                            art,
                            g.message.chars().take(46).collect::<String>(),
                            [0., 104., w - 36., 16.],
                            10.,
                            Color::srgb(0.83, 0.92, 0.96),
                            1.,
                        );
                    }
                });
        });
}
pub(super) fn animate_cloud_walk(
    mut s: ResMut<Session>,
    layout: Res<Layout>,
    scale: Res<UiScale>,
    time: Res<Time>,
    mut actors: Query<(&mut Node, &mut ImageNode), With<CloudWalkActor>>,
    mut position: Local<Option<(usize, Vec2, bool)>>,
) {
    if s.mode != GameMode::CloudBridge {
        return;
    }
    let dt = time.delta_secs();
    if s.cloud_walk.tick_auto_walk(dt) {
        s.ui_dirty = true;
        if s.cloud_walk.won {
            persist_cloud_walk(&mut s);
        }
    }
    let g = &s.cloud_walk;
    let q = Projection::new(&g.map);
    let u = q.u;
    let c = g.map.cells[g.robot].at;
    let portrait = layout.width < layout.height;
    let at = if portrait {
        let height = layout.height / scale.0;
        let (screen, _, _) = portrait_cloud_geometry(&g.map, c, layout.width / scale.0, height);
        screen - Vec2::new(12., portrait_cloud_panel_top(height))
    } else {
        q.point(c[0] as f32, c[1] as f32)
    };
    let current = match *position {
        Some((stage, old, old_portrait))
            if stage == g.stage && old_portrait == portrait && g.walking =>
        {
            old.lerp(at, 1. - (-17. * dt).exp())
        }
        _ => at,
    };
    let hop = if g.walking && current.distance(at) > 2. {
        (time.elapsed_secs() * 22.).sin().abs() * 10.
    } else {
        0.
    };
    *position = Some((g.stage, current, portrait));
    let (k, _) = canvas(layout.width / scale.0, layout.height / scale.0);
    for (mut node, mut image) in &mut actors {
        if portrait {
            *node = bn(current.x - 17., current.y - 42. - hop, 34., 42., 1.);
        } else {
            *node = bn(
                current.x - 0.60 * u,
                current.y - 1.44 * u - hop,
                1.20 * u,
                1.46 * u,
                k,
            );
        }
        image.flip_x = g.face_left;
    }
}
pub(super) fn cloud_walk_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    scale: Res<UiScale>,
    layout: Res<Layout>,
    blockers: Query<(&ComputedNode, &GlobalTransform), Or<(With<WorldInputBlocker>, With<Button>)>>,
    controls: Query<(&Action, &ComputedNode, &GlobalTransform), With<Button>>,
    mut hold: Local<(Option<(i32, i32)>, f32)>,
    mut s: ResMut<Session>,
) {
    if true || s.mode != GameMode::CloudBridge || s.library_open || s.help_open {
        *hold = (None, 0.);
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    if !s.cloud_walk.walking {
        *hold = (None, 0.);
        let p = touches
            .iter_just_pressed()
            .next()
            .map(|t| t.position())
            .or_else(|| {
                mouse
                    .just_pressed(MouseButton::Left)
                    .then(|| window.cursor_position())
                    .flatten()
            });
        if let Some(p) = p {
            let physical = p * window.scale_factor();
            let blocked = blockers.iter().any(|(n, t)| {
                Rect::from_center_size(t.translation().truncate(), n.size()).contains(physical)
            });
            if !blocked {
                let width = layout.width / scale.0;
                let height = layout.height / scale.0;
                let cell = if width < height {
                    portrait_cloud_cell_at(&s.cloud_walk.map, p / scale.0, width, height)
                } else {
                    let (k, o) = canvas(width, height);
                    let grid = Projection::new(&s.cloud_walk.map).grid((p / scale.0 - o) / k);
                    s.cloud_walk.map.id(grid)
                };
                if let Some(id) = cell {
                    s.cloud_walk.place(id);
                    s.ui_dirty = true;
                    persist_cloud_walk(&mut s);
                }
            }
        }
        return;
    }
    let dirs = [
        (KeyCode::KeyA, KeyCode::ArrowLeft, (-1, 0)),
        (KeyCode::KeyW, KeyCode::ArrowUp, (0, -1)),
        (KeyCode::KeyS, KeyCode::ArrowDown, (0, 1)),
        (KeyCode::KeyD, KeyCode::ArrowRight, (1, 0)),
    ];
    let key = dirs
        .iter()
        .find(|(a, b, _)| keys.pressed(*a) || keys.pressed(*b));
    let key_first = key.is_some_and(|(a, b, _)| keys.just_pressed(*a) || keys.just_pressed(*b));
    let points: Vec<_> = touches
        .iter()
        .map(|t| t.position() * window.scale_factor())
        .chain(
            mouse
                .pressed(MouseButton::Left)
                .then(|| window.cursor_position())
                .flatten()
                .map(|p| p * window.scale_factor()),
        )
        .collect();
    let pointer = controls.iter().find_map(|(a, n, t)| {
        if let Action::CloudWalk(CloudAction::Move(x, z)) = a {
            points
                .iter()
                .any(|p| Rect::from_center_size(t.translation().truncate(), n.size()).contains(*p))
                .then_some((*x, *z))
        } else {
            None
        }
    });
    let dir = key.map(|(_, _, d)| *d).or(pointer);
    let mut step = key_first;
    if dir != hold.0 {
        *hold = (dir, 0.);
        step |= dir.is_some();
    } else if dir.is_some() {
        hold.1 += time.delta_secs();
        if hold.1 >= 0.29 {
            hold.1 -= 0.17;
            step = true;
        }
    }
    if step {
        if let Some((x, z)) = dir {
            s.cloud_walk.move_dir(x, z);
            s.ui_dirty = true;
            if s.cloud_walk.won {
                persist_cloud_walk(&mut s);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projected_cells_roundtrip() {
        for i in 0..COUNT {
            let m = Map::new(i);
            let q = Projection::new(&m);
            for c in &m.cells {
                assert_eq!(q.grid(q.point(c.at[0] as f32, c.at[1] as f32)), c.at);
            }
        }
    }
}
