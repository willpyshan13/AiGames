//! Approved v3: authored maps, one ground projection, and player-controlled walking.
use super::builder_puzzle_ui::{actor, button};
use super::builder_redesign::{bn, centered, path_icon, sprite, stroke, text};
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
    Back,
    Move(i32, i32),
    Stage(usize),
}
pub(super) struct CloudArt {
    pub sky: Handle<Image>,
    island: Handle<Image>,
    tiles: Handle<Image>,
}
pub(super) fn load_cloud_art(a: &AssetServer) -> CloudArt {
    CloudArt {
        sky: a.load(image_asset_path(
            "builders/redesign-v1/cloud-background.png",
        )),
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
            if !g.walking {
                g.material = b;
                g.erase = false;
                g.message = "选中材料，点蓝色缺口搭桥。".into();
            }
        }
        CloudAction::Erase => {
            if !g.walking {
                g.erase = !g.erase;
                g.message = "点桥块拆除，材料会退回。".into();
            }
        }
        CloudAction::Undo => g.undo(),
        CloudAction::Restart => g.restart(),
        CloudAction::Enter => g.enter(),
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
        // Same bounds, inset and projection as the approved manual-crossing diagram.
        // Three extra world units below the cap reserve room for natural rock columns.
        let size = hi - lo;
        let u = (705. / size.x).min(405. / (size.y + 3.)).min(49.);
        Self {
            origin: Vec2::new(280. + (770. - size.x * u) * 0.5 - lo.x * u, 128. - lo.y * u),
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
                            } else {
                                diamond(
                                    p,
                                    q,
                                    x as f32,
                                    z as f32,
                                    Color::srgba(0.04, 0.65, 0.96, 0.8),
                                    1.6,
                                    k,
                                );
                            }
                            if c.wind {
                                for d in [-0.11, 0.09] {
                                    stroke(
                                        p,
                                        at + Vec2::new(-0.3 * u, d * u),
                                        at + Vec2::new(0.3 * u, d * u - 0.1 * u),
                                        2.,
                                        Color::srgb(0.1, 0.67, 0.97),
                                        k,
                                    );
                                }
                            }
                        } else {
                            diamond(
                                p,
                                q,
                                x as f32,
                                z as f32,
                                Color::srgba(0.13, 0.46, 0.22, 0.19),
                                0.8,
                                k,
                            );
                        }
                    }
                    let c = g.map.cells[g.map.goal].at;
                    let at = q.point(c[0] as f32, c[1] as f32);
                    actor(
                        p,
                        art,
                        1,
                        [at.x - 0.47 * u, at.y - 0.92 * u, 0.94 * u, 0.94 * u],
                        k,
                    );
                    if let Some(id) = g.map.gem.filter(|_| !g.gem_taken) {
                        let c = g.map.cells[id].at;
                        let at = q.point(c[0] as f32, c[1] as f32);
                        sprite(
                            p,
                            art,
                            7,
                            [at.x - 0.29 * u, at.y - 0.95 * u, 0.58 * u, 0.92 * u],
                            k,
                        );
                    }
                    let c = g.map.cells[g.robot].at;
                    let at = q.point(c[0] as f32, c[1] as f32);
                    p.spawn((
                        CloudWalkActor,
                        bn(at.x - 0.4 * u, at.y - 1.26 * u, 0.8 * u, 1.26 * u, k),
                        ImageNode {
                            image: art.builder.tiles.clone(),
                            rect: Some(Rect::new(1016., 469., 1247., 843.)),
                            flip_x: g.face_left,
                            ..default()
                        },
                    ));
                    // ===== 顶栏：悬浮玻璃 HUD，云海不再被整条白板切断 =====
                    button(
                        p,
                        art,
                        "←",
                        Action::Library,
                        [22., 20., 56., 56.],
                        cream(),
                        30.,
                        false,
                        k,
                    );
                    hud_panel(p, [88., 20., 236., 56.], k, navy(), 18.);
                    centered(p, art, "云桥工程师", [96., 20., 220., 56.], 26., white(), k);
                    hud_panel(p, [336., 20., 548., 56.], k, navy(), 18.);
                    centered(
                        p,
                        art,
                        format!("第 {} 关", g.stage + 1),
                        [344., 20., 100., 56.],
                        17.,
                        gold(),
                        k,
                    );
                    stroke(
                        p,
                        Vec2::new(462., 48.),
                        Vec2::new(852., 48.),
                        3.,
                        Color::srgba(1., 1., 1., 0.30),
                        k,
                    );
                    for n in 0..COUNT {
                        let x = 452. + n as f32 * 70.;
                        button(
                            p,
                            art,
                            &format!("{}", n + 1),
                            Action::CloudWalk(CloudAction::Stage(n)),
                            [x, 30., 36., 36.],
                            if n == g.stage {
                                gold()
                            } else if g.progress.stars[n] > 0 {
                                Color::srgb(0.31, 0.78, 0.50)
                            } else {
                                Color::srgba(1., 1., 1., 0.32)
                            },
                            19.,
                            false,
                            k,
                        );
                        if g.progress.stars[n] > 0 {
                            centered(p, art, "★", [x, 62., 36., 14.], 12., gold(), k);
                        }
                    }
                    hud_panel(p, [896., 20., 224., 56.], k, navy(), 18.);
                    centered(
                        p,
                        art,
                        g.map.spec.title.clone(),
                        [904., 20., 208., 56.],
                        19.,
                        white(),
                        k,
                    );
                    button(
                        p,
                        art,
                        "",
                        Action::Help,
                        [1132., 20., 124., 56.],
                        blue(),
                        18.,
                        true,
                        k,
                    );
                    // ===== 左上：三枚任务胶囊，把进度与状态直接给到玩家 =====
                    hud_panel(p, [22., 92., 300., 54.], k, navy(), 16.);
                    centered(p, art, "目标", [30., 92., 58., 54.], 15., pale(), k);
                    centered(
                        p,
                        art,
                        if g.map.spec.required {
                            "先取星晶，再到终点"
                        } else if g.map.gem.is_some() {
                            "到终点，可选取星晶"
                        } else {
                            "补齐断桥，走到终点"
                        },
                        [88., 92., 228., 54.],
                        18.,
                        white(),
                        k,
                    );
                    hud_pill(
                        p,
                        art,
                        [22., 154., 146., 46.],
                        if g.walking {
                            "过桥模式"
                        } else {
                            "搭桥模式"
                        },
                        18.,
                        ink(),
                        if g.walking {
                            Color::srgb(0.58, 0.85, 1.)
                        } else {
                            gold()
                        },
                        k,
                    );
                    hud_pill(
                        p,
                        art,
                        [176., 154., 146., 46.],
                        if g.map.gem.is_none() {
                            "星晶 · 本关无"
                        } else if g.gem_taken {
                            "星晶 · 已取得"
                        } else {
                            "星晶 · 未取得"
                        },
                        15.,
                        ink(),
                        if g.gem_taken {
                            Color::srgb(0.55, 0.90, 0.62)
                        } else {
                            Color::srgb(0.86, 0.93, 1.)
                        },
                        k,
                    );
                    hud_panel(p, [22., 208., 300., 46.], k, navy(), 14.);
                    centered(
                        p,
                        art,
                        format!(
                            "桥梁 {}/{}   ·   本关 {} 星",
                            g.plan.bridges.len(),
                            g.map.cells.iter().filter(|c| c.gap).count(),
                            g.progress.stars[g.stage]
                        ),
                        [30., 208., 284., 46.],
                        16.,
                        white(),
                        k,
                    );
                    // ===== 右侧：两枚材料卡，上半屏留给云海 =====
                    for (i, b) in [Bridge::Wood, Bridge::Stone].into_iter().enumerate() {
                        let y = 92. + i as f32 * 112.;
                        let selected = !g.walking && !g.erase && g.material == b;
                        hud_panel(p, [1000., y, 256., 104.], k, navy(), 20.);
                        if g.walking {
                            hud_panel(
                                p,
                                [1006., y + 6., 244., 92.],
                                k,
                                Color::srgba(1., 1., 1., 0.58),
                                16.,
                            );
                        } else {
                            button(
                                p,
                                art,
                                "",
                                Action::CloudWalk(CloudAction::Material(b)),
                                [1006., y + 6., 244., 92.],
                                if selected {
                                    Color::srgb(0.68, 0.87, 1.)
                                } else {
                                    cream()
                                },
                                20.,
                                false,
                                k,
                            );
                        }
                        bridge(p, art, b, [1018., y + 16., 92., 60.], k);
                        centered(
                            p,
                            art,
                            if b == Bridge::Wood {
                                "木桥"
                            } else {
                                "石桥"
                            },
                            [1120., y + 14., 124., 36.],
                            22.,
                            ink(),
                            k,
                        );
                        centered(
                            p,
                            art,
                            format!("× {}", g.remaining(b)),
                            [1120., y + 48., 124., 38.],
                            25.,
                            if g.remaining(b) == 0 {
                                Color::srgb(0.82, 0.24, 0.24)
                            } else {
                                blue()
                            },
                            k,
                        );
                    }
                    hud_pill(
                        p,
                        art,
                        [1000., 316., 256., 48.],
                        "风口 · 只能用石桥",
                        16.,
                        Color::srgb(0.04, 0.35, 0.62),
                        Color::srgb(0.82, 0.93, 1.),
                        k,
                    );
                    // ===== 底部：悬浮操作坞（状态 / 工具或方向盘 / 主按钮）=====
                    hud_panel(p, [22., 566., 352., 138.], k, navy(), 24.);
                    centered(
                        p,
                        art,
                        if g.won {
                            "到达终点！"
                        } else if g.walking {
                            "亲自带机器人到终点"
                        } else {
                            "选路线，补好桥"
                        },
                        [34., 576., 328., 42.],
                        25.,
                        white(),
                        k,
                    );
                    let mut message = g.message.clone();
                    if g.walking {
                        message = message.chars().take(20).collect();
                    }
                    text(p, art, message, [38., 620., 320., 34.], 15., pale(), k);
                    centered(
                        p,
                        art,
                        if g.walking {
                            "按住方向键连续走 · 松开即停"
                        } else {
                            "点蓝色缺口搭桥 · 风口用石桥"
                        },
                        [34., 660., 328., 30.],
                        14.,
                        gold(),
                        k,
                    );
                    if g.walking {
                        dir_button(p, art, -1, 0, "左上", [396., 578., 186., 58.], k);
                        dir_button(p, art, 0, -1, "右上", [594., 578., 186., 58.], k);
                        dir_button(p, art, 0, 1, "左下", [396., 646., 186., 58.], k);
                        dir_button(p, art, 1, 0, "右下", [594., 646., 186., 58.], k);
                        hud_panel(p, [792., 578., 190., 126.], k, navy(), 18.);
                        centered(p, art, "W A S D", [792., 588., 190., 42.], 20., white(), k);
                        centered(
                            p,
                            art,
                            "或用方向键行走",
                            [792., 632., 190., 32.],
                            14.,
                            pale(),
                            k,
                        );
                        centered(
                            p,
                            art,
                            "按住可连续移动",
                            [792., 664., 190., 32.],
                            14.,
                            pale(),
                            k,
                        );
                    } else {
                        for (i, (a, t)) in [
                            (CloudAction::Erase, "拆除"),
                            (CloudAction::Undo, "撤销"),
                            (CloudAction::Restart, "重来"),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            button(
                                p,
                                art,
                                t,
                                Action::CloudWalk(a),
                                [396. + 194. * i as f32, 592., 180., 86.],
                                if a == CloudAction::Erase && g.erase {
                                    Color::srgb(0.68, 0.87, 1.)
                                } else {
                                    cream()
                                },
                                23.,
                                false,
                                k,
                            );
                        }
                    }
                    button(
                        p,
                        art,
                        if g.walking {
                            "← 返回搭桥"
                        } else {
                            "开始过桥 →"
                        },
                        Action::CloudWalk(if g.walking {
                            CloudAction::Back
                        } else {
                            CloudAction::Enter
                        }),
                        [996., 566., 260., 138.],
                        blue(),
                        27.,
                        true,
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
    s: Res<Session>,
    layout: Res<Layout>,
    scale: Res<UiScale>,
    time: Res<Time>,
    mut actors: Query<(&mut Node, &mut ImageNode), With<CloudWalkActor>>,
    mut position: Local<Option<(usize, Vec2, bool)>>,
) {
    if s.mode != GameMode::CloudBridge {
        return;
    }
    let g = &s.cloud_walk;
    let q = Projection::new(&g.map);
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
            old.lerp(at, 1. - (-17. * time.delta_secs()).exp())
        }
        _ => at,
    };
    *position = Some((g.stage, current, portrait));
    let (k, _) = canvas(layout.width / scale.0, layout.height / scale.0);
    for (mut node, mut image) in &mut actors {
        *node = bn(
            current.x - 17. * if portrait { 1. } else { k },
            current.y - 42. * if portrait { 1. } else { k },
            34. * if portrait { 1. } else { k },
            42. * if portrait { 1. } else { k },
            if portrait { 1. } else { k },
        );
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
    if s.mode != GameMode::CloudBridge || s.library_open || s.help_open {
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
