//! Runtime layers and controls positioned against the confirmed v2 artboards.
use super::builder_redesign::{
    bn, centered, path_icon, sprite, stroke, text, toolbar_icon,
};
use super::builder_v3_kit::*;
use super::*;
use crate::puzzle_game::{Bridge, Kind, LEVEL_COUNT, Op, Progress};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PuzzleAction {
    Cell(usize),
    Material(Bridge),
    Erase,
    Undo,
    Restart,
    Run,
    Step,
    Reset,
    Hint,
    Clear,
    Backspace,
    Add(Op),
    Repeat,
    Select(usize),
    Build(bool),
    Speed,
    Stage(usize),
    Next,
}
pub(super) fn puzzle_index(s: &Session) -> usize {
    usize::from(s.mode == GameMode::Island)
}
pub(super) fn load_puzzle(kind: Kind) -> Puzzle {
    let path = puzzle_save_path(kind);
    let mut game = fs::read(path)
        .ok()
        .and_then(|b| serde_json::from_slice::<Progress>(&b).ok())
        .filter(|p| p.valid(kind))
        .map(Puzzle::restore)
        .unwrap_or_else(|| Puzzle::new(kind));
    game.message = if kind == Kind::Cloud {
        "比较两条路线，选建材再点蓝色缺口。"
    } else {
        "先补桥，再编排指令；点选卡片可调整重复。"
    }
    .into();
    game
}
fn puzzle_save_path(kind: Kind) -> PathBuf {
    save_directory().join(if kind == Kind::Cloud {
        "cloud-puzzle-v2.json"
    } else {
        "robot-puzzle-v2.json"
    })
}
pub(super) fn persist_puzzle(s: &mut Session) {
    if s.mode == GameMode::CloudBridge {
        persist_cloud_walk(s);
        return;
    }
    let index = puzzle_index(s);
    let game = &s.builder_puzzles[index];
    let mut path = puzzle_save_path(game.kind);
    let saved = game.snapshot();
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        fs::create_dir_all(save_directory())?;
        if let Ok(bytes) = fs::read(&path) {
            let previous = serde_json::from_slice::<Progress>(&bytes);
            let expanding = previous
                .as_ref()
                .is_ok_and(|p| p.valid(game.kind) && p.plans.len() < LEVEL_COUNT);
            if expanding || !previous.is_ok_and(|p| p.valid(game.kind)) {
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)?
                    .as_millis();
                if fs::copy(
                    &path,
                    path.with_extension(format!(
                        "{}-{stamp}.json",
                        if expanding {
                            "before-expansion"
                        } else {
                            "unreadable"
                        }
                    )),
                )
                .is_err()
                {
                    path = path.with_extension(format!("recovery-{stamp}.json"));
                }
            }
        }
        let temp = path.with_extension("tmp");
        fs::write(&temp, serde_json::to_vec_pretty(&saved)?)?;
        fs::rename(temp, path)?;
        Ok(())
    })();
    if let Err(error) = result {
        s.builder_puzzles[index].message = format!("暂未保存，作品仍在当前游戏：{error}");
    }
}
pub(super) fn puzzle_action(s: &mut Session, a: PuzzleAction) {
    let game = &mut s.builder_puzzles[puzzle_index(s)];
    match a {
        PuzzleAction::Cell(n) => {
            if game.kind == Kind::Robot {
                game.toggle_gap(n);
            } else {
                game.place(n);
            }
        }
        PuzzleAction::Material(b) => {
            game.material = b;
            game.erase = false;
            game.build = true;
            game.message = "已选择材料，点蓝色缺口放置。".into();
        }
        PuzzleAction::Erase => {
            game.erase = !game.erase;
            game.build = true;
            game.message = "点已放的桥块拆除，材料会退回。".into();
        }
        PuzzleAction::Undo => game.undo(),
        PuzzleAction::Restart => game.restart(),
        PuzzleAction::Run => game.run(),
        PuzzleAction::Step => {
            game.running = false;
            game.step();
        }
        PuzzleAction::Reset => {
            game.reset_run();
            game.message = "机器人与机关已复位，桥梁和指令保留。".into();
        }
        PuzzleAction::Hint => game.hint(),
        PuzzleAction::Clear => game.clear(),
        PuzzleAction::Backspace => game.backspace(),
        PuzzleAction::Add(op) => game.add(op),
        PuzzleAction::Repeat => game.repeat(),
        PuzzleAction::Select(i) => {
            if i >= game.plan.cards.len() {
                game.selected = None;
                game.message = "这个卡槽还是空的，先点下方指令添加。".into();
            } else {
                game.selected = if game.selected == Some(i) {
                    None
                } else {
                    Some(i)
                };
                game.message = "点行动按钮替换这张卡，或点重复调整次数。".into();
            }
        }
        PuzzleAction::Build(build) => {
            game.reset_run();
            game.build = build;
            game.erase = false;
        }
        PuzzleAction::Speed => {
            game.slow = !game.slow;
        }
        PuzzleAction::Stage(i) => game.choose(i),
        PuzzleAction::Next => game.choose(
            crate::puzzle_game::Level::index_for_number(
                game.kind,
                game.level.number % LEVEL_COUNT + 1,
            )
            .unwrap(),
        ),
    }
    if matches!(a, PuzzleAction::Stage(_) | PuzzleAction::Next) {
        s.island_menu_open = false;
    }
}
pub(super) struct PuzzleArt {
    pub(super) cloud: Handle<Image>,
    pub(super) island: Handle<Image>,
    pub(super) actors: Handle<Image>,
    frames: Handle<Image>,
}
pub(super) fn load_puzzle_art(server: &AssetServer) -> PuzzleArt {
    let load = |path: &str| {
        server.load_with_settings(
            image_asset_path(path),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear()
            },
        )
    };
    PuzzleArt {
        cloud: load("builders/puzzle-v2/cloud-scene.png"),
        island: load("builders/puzzle-v2/island-scene.png"),
        actors: load("builders/puzzle-v2/actors.png"),
        frames: load("builders/puzzle-v2/frames.png"),
    }
}
#[derive(Component)]
pub(super) struct PuzzleActor;
pub(super) fn animate_puzzle_actor(
    time: Res<Time>,
    s: Res<Session>,
    layout: Res<Layout>,
    scale: Res<UiScale>,
    mut actors: Query<&mut Node, With<PuzzleActor>>,
    mut position: Local<Option<(Kind, usize, Vec2, bool)>>,
) {
    if !builder_mode(&s) || s.library_open {
        *position = None;
        return;
    }
    let game = &s.builder_puzzles[puzzle_index(&s)];
    let width = layout.width / scale.0;
    let height = layout.height / scale.0;
    let portrait = width < height && s.mode == GameMode::Island;
    let at = if portrait {
        let game = &s.builder_puzzles[puzzle_index(&s)];
        let rect = portrait_scene_rect(width, height, if game.build { 112. } else { 218. });
        portrait_cell_point(game, game.robot, rect) - Vec2::new(rect[0], rect[1])
    } else {
        Vec2::from_array(game.level.cells[game.robot].point)
    };
    let current = match *position {
        Some((kind, stage, old, old_portrait))
            if kind == game.kind
                && stage == game.stage
                && old_portrait == portrait
                && game.started =>
        {
            old.lerp(at, 1. - (-13. * time.delta_secs()).exp())
        }
        _ => at,
    };
    *position = Some((game.kind, game.stage, current, portrait));
    let (k, _) = builder_canvas(width, height);
    let [w, h] = if portrait {
        [44., 58.]
    } else if game.kind == Kind::Cloud {
        [76., 98.]
    } else {
        [55., 75.]
    };
    let k = if portrait { 1. } else { k };
    for mut node in &mut actors {
        *node = bn(current.x - w * 0.5, current.y - h, w, h, k);
    }
}
fn ink() -> Color {
    Color::srgb(0.07, 0.19, 0.23)
}
fn cream() -> Color {
    Color::srgb(1., 0.98, 0.93)
}
fn accent(cloud: bool) -> Color {
    if cloud {
        Color::srgb(0.01, 0.48, 1.)
    } else {
        Color::srgb(0., 0.64, 0.29)
    }
}
fn rounded(p: &mut ChildSpawnerCommands, r: [f32; 4], color: Color, k: f32) {
    p.spawn((
        bn(r[0], r[1], r[2], r[3], k),
        BackgroundColor(color),
        BorderRadius::all(Val::Px(22. * k)),
    ));
}
fn panel(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    r: [f32; 4],
    cloud: bool,
    part: usize,
    k: f32,
    f: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let mut node = p.spawn((
        WorldInputBlocker,
        bn(r[0], r[1], r[2], r[3], k),
        BackgroundColor(if cloud {
            Color::srgba(1., 1., 0.99, 0.96)
        } else {
            Color::NONE
        }),
        BorderRadius::all(Val::Px(32. * k)),
    ));
    if !cloud {
        let [x, y, right, bottom] = [
            [16., 7., 1663., 103.],
            [15., 108., 316., 325.],
            [1293., 107., 1670., 594.],
            [9., 590., 1666., 933.],
        ][part];
        node.insert(ImageNode {
            image: art.puzzle.frames.clone(),
            rect: Some(Rect::new(x, y, right, bottom)),
            ..default()
        });
    }
    node.with_children(f);
}
pub(super) fn button(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    title: &str,
    action: Action,
    r: [f32; 4],
    fill: Color,
    size: f32,
    light: bool,
    k: f32,
) {
    p.spawn((
        Button,
        action,
        ButtonTone(fill),
        Node {
            border: UiRect::all(Val::Px(1.5 * k)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..bn(r[0], r[1], r[2], r[3], k)
        },
        BackgroundColor(fill),
        BorderColor(if light {
            Color::srgba(1., 1., 1., 0.45)
        } else if matches!(action, Action::CloudWalk(CloudAction::Move(..))) {
            Color::srgb(0.56, 0.78, 0.93)
        } else {
            Color::srgba(0.70, 0.49, 0.28, 0.30)
        }),
        BorderRadius::all(Val::Px(20. * k)),
    ))
    .with_children(|p| {
        if light {
            rounded(
                p,
                [4., 3., r[2] - 8., 6.],
                Color::srgba(1., 1., 1., 0.17),
                k,
            );
        }
        let icon = match action {
            Action::Help => Some((Action::Help, "怎么玩")),
            Action::Puzzle(PuzzleAction::Erase) => Some((Action::Erase, "拆除")),
            Action::Puzzle(PuzzleAction::Undo) => Some((Action::Undo, "撤销")),
            Action::Puzzle(PuzzleAction::Restart) => Some((Action::Reset, "重来")),
            Action::Puzzle(PuzzleAction::Step) => Some((Action::Step, "单步")),
            Action::Puzzle(PuzzleAction::Reset) => Some((Action::Reset, "复位")),
            Action::Puzzle(PuzzleAction::Clear) => Some((Action::Clear, "清空")),
            Action::CloudWalk(CloudAction::Erase) => Some((Action::Erase, "拆除")),
            Action::CloudWalk(CloudAction::Undo) => Some((Action::Undo, "撤销")),
            Action::CloudWalk(CloudAction::Restart) => Some((Action::Reset, "重来")),
            _ => None,
        };
        if let Some((symbol, name)) = icon {
            let icon_size = (r[3] - 22.).min(43.).min(r[2] * 0.27);
            toolbar_icon(
                p,
                art,
                symbol,
                [14., (r[3] - icon_size) * 0.5, icon_size, icon_size],
                if action == Action::Help {
                    Color::WHITE
                } else if action == Action::Puzzle(PuzzleAction::Erase) {
                    Color::srgb(0.92, 0.22, 0.34)
                } else if matches!(symbol, Action::Undo | Action::Reset) {
                    Color::srgb(0.04, 0.53, 0.96)
                } else {
                    ink()
                },
                k,
            );
            centered(
                p,
                art,
                name,
                [icon_size + 26., 0., r[2] - icon_size - 31., r[3]],
                size.min((r[2] - icon_size - 35.) / name.chars().count() as f32),
                if light { Color::WHITE } else { ink() },
                k,
            );
        } else if matches!(
            action,
            Action::Puzzle(PuzzleAction::Hint | PuzzleAction::Repeat | PuzzleAction::Speed)
        ) {
            let icon_r = [24., (r[3] - 40.) * 0.5, 40., 40.];
            match action {
                Action::Puzzle(PuzzleAction::Hint) => {
                    ring(p, [icon_r[0] + 7., icon_r[1] + 1., 26., 28.], ink(), k);
                    path_icon(p, &[(0.35, 0.93), (0.65, 0.93)], icon_r, ink(), k);
                }
                Action::Puzzle(PuzzleAction::Repeat) => {
                    let pink = Color::srgb(0.94, 0.12, 0.57);
                    path_icon(
                        p,
                        &[
                            (0.15, 0.58),
                            (0.15, 0.32),
                            (0.34, 0.12),
                            (0.65, 0.12),
                            (0.83, 0.32),
                            (0.83, 0.58),
                        ],
                        icon_r,
                        pink,
                        k,
                    );
                    path_icon(
                        p,
                        &[(0.15, 0.38), (0.02, 0.58), (0.15, 0.77), (0.29, 0.58)],
                        icon_r,
                        pink,
                        k,
                    );
                    path_icon(
                        p,
                        &[(0.83, 0.38), (0.7, 0.58), (0.83, 0.77), (0.97, 0.58)],
                        icon_r,
                        pink,
                        k,
                    );
                }
                _ => {
                    ring(p, icon_r, ink(), k);
                    path_icon(
                        p,
                        &[(0.5, 0.18), (0.5, 0.5), (0.74, 0.62)],
                        icon_r,
                        ink(),
                        k,
                    );
                    path_icon(
                        p,
                        &[(0.2, 0.3), (0.5, 0.62), (0.8, 0.3)],
                        [r[2] - 36., r[3] * 0.35, 22., 22.],
                        ink(),
                        k,
                    );
                }
            }
            centered(p, art, title, [75., 0., r[2] - 90., r[3]], size, ink(), k);
        } else {
            centered(
                p,
                art,
                title,
                [5., 0., r[2] - 10., r[3]],
                size,
                if light { Color::WHITE } else { ink() },
                k,
            );
        }
    });
}
fn action_button(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    title: &str,
    a: PuzzleAction,
    r: [f32; 4],
    fill: Color,
    size: f32,
    light: bool,
    k: f32,
) {
    button(p, art, title, Action::Puzzle(a), r, fill, size, light, k);
}
fn ring(p: &mut ChildSpawnerCommands, r: [f32; 4], color: Color, k: f32) {
    p.spawn((
        Node {
            border: UiRect::all(Val::Px(3. * k)),
            ..bn(r[0], r[1], r[2], r[3], k)
        },
        BorderColor(color),
        BorderRadius::MAX,
    ));
}
pub(super) fn actor(p: &mut ChildSpawnerCommands, art: &Art, index: usize, r: [f32; 4], k: f32) {
    let [x, y, right, bottom] = [
        [128., 83., 346., 410.],
        [515., 83., 819., 388.],
        [937., 131., 1276., 401.],
        [1383., 130., 1729., 407.],
        [64., 495., 415., 794.],
        [490., 494., 857., 792.],
        [963., 559., 1254., 773.],
        [1408., 562., 1700., 773.],
    ][index];
    p.spawn((
        bn(r[0], r[1], r[2], r[3], k),
        ImageNode {
            image: art.puzzle.actors.clone(),
            rect: Some(Rect::new(x, y, right, bottom)),
            ..default()
        },
    ));
}
fn play_icon(p: &mut ChildSpawnerCommands, r: [f32; 4], color: Color, k: f32) {
    for i in 0..28 {
        let t = i as f32 / 27.;
        let width = (1. - (t * 2. - 1.).abs()) * r[2] * 0.64 + 2.;
        stroke(
            p,
            Vec2::new(r[0] + r[2] * 0.15, r[1] + r[3] * (0.12 + t * 0.76)),
            Vec2::new(r[0] + r[2] * 0.15 + width, r[1] + r[3] * (0.12 + t * 0.76)),
            r[3] * 0.09,
            color,
            k,
        );
    }
}
fn op_instruction(op: Op) -> Instruction {
    match op {
        Op::Forward => Instruction::Forward,
        Op::Left => Instruction::Left,
        Op::Right => Instruction::Right,
        Op::Wait => Instruction::Wait,
    }
}
fn op_color(op: Op) -> Color {
    match op {
        Op::Forward => Color::srgb(0.02, 0.56, 1.),
        Op::Left => Color::srgb(0., 0.67, 0.30),
        Op::Right => Color::srgb(0.52, 0.24, 0.93),
        Op::Wait => Color::srgb(0.96, 0.62, 0.),
    }
}
fn ghost(p: &mut ChildSpawnerCommands, point: Vec2, size: f32, k: f32) {
    let a = Vec2::new(size * 0.60, size * 0.15);
    let b = Vec2::new(-size * 0.20, size * 0.23);
    let c = Vec2::new(0., size * 0.43);
    let top = point - c * 0.35;
    let pts = [
        top - a * 0.5 - b * 0.5,
        top + a * 0.5 - b * 0.5,
        top + a * 0.5 + b * 0.5,
        top - a * 0.5 + b * 0.5,
    ];
    for i in 0..4 {
        stroke(
            p,
            pts[i],
            pts[(i + 1) % 4],
            2.4,
            Color::srgba(0.8, 0.98, 1., 0.96),
            k,
        );
        stroke(
            p,
            pts[i],
            pts[i] + c,
            2.,
            Color::srgba(0.8, 0.98, 1., 0.90),
            k,
        );
        stroke(
            p,
            pts[i] + c,
            pts[(i + 1) % 4] + c,
            2.,
            Color::srgba(0.8, 0.98, 1., 0.90),
            k,
        );
    }
}
fn wind(p: &mut ChildSpawnerCommands, at: Vec2, k: f32) {
    for (w, h) in [(73., 34.), (47., 22.), (21., 10.)] {
        ring(
            p,
            [at.x - w * 0.5, at.y - h * 0.5, w, h],
            Color::srgb(0.35, 0.93, 1.),
            k,
        );
    }
}
fn outline_star(p: &mut ChildSpawnerCommands, r: [f32; 4], k: f32) {
    let points: Vec<Vec2> = (0..10)
        .map(|i| {
            let angle = i as f32 * std::f32::consts::PI / 5. - std::f32::consts::FRAC_PI_2;
            let radius = if i % 2 == 0 { 0.46 } else { 0.21 };
            Vec2::new(
                r[0] + r[2] * (0.5 + angle.cos() * radius),
                r[1] + r[3] * (0.5 + angle.sin() * radius),
            )
        })
        .collect();
    for i in 0..10 {
        stroke(
            p,
            points[i],
            points[(i + 1) % 10],
            1.8,
            Color::srgb(0.62, 0.65, 0.65),
            k,
        );
    }
}

fn scene(p: &mut ChildSpawnerCommands, game: &Puzzle, art: &Art, k: f32) {
    p.spawn((
        bn(0., 0., 1672., 941., k),
        ImageNode::new(if game.kind == Kind::Cloud {
            art.puzzle.cloud.clone()
        } else {
            art.puzzle.island.clone()
        }),
    ));
    let mut first_empty_gap_labeled = false;
    for (i, cell) in game.level.cells.iter().enumerate() {
        if !cell.gap || !game.level.active(i) {
            continue;
        }
        let at = Vec2::from_array(cell.point);
        let cloud = game.kind == Kind::Cloud;
        let (w, h) = if cloud { (95., 83.) } else { (94., 68.) };
        if let Some(material) = game.plan.bridges.get(&i) {
            actor(
                p,
                art,
                if *material == Bridge::Wood { 2 } else { 3 },
                [at.x - w * 0.5, at.y - h * 0.48, w, h],
                k,
            );
        } else if !cloud {
            p.spawn((
                bn(at.x - 52., at.y - 36., 104., 72., k),
                ImageNode::new(art.v3.slot_normal.clone()),
            ));
            if !first_empty_gap_labeled && game.remaining(Bridge::Wood) > 0 {
                first_empty_gap_labeled = true;
                let tag = [at.x - 62., at.y - 68., 124., 28.];
                p.spawn((
                    bn(tag[0], tag[1], tag[2], tag[3], k),
                    BackgroundColor(Color::srgb(0.95, 0.54, 0.10)),
                    BorderColor(Color::srgb(1.0, 0.96, 0.80)),
                    BorderRadius::all(Val::Px(14. * k)),
                ))
                .entry::<Node>()
                .and_modify(move |mut n| {
                    n.border = UiRect::all(Val::Px((2. * k).max(1.2)));
                });
                centered(p, art, "点此直接补桥", tag, 14.5, Color::WHITE, k);
            }
        } else {
            ghost(p, at, 119., k);
        }
        if cell.wind {
            wind(p, at - Vec2::new(0., 4.), k);
        }
        p.spawn((
            Button,
            Action::Puzzle(PuzzleAction::Cell(i)),
            bn(at.x - w * 0.5, at.y - h * 0.5, w, h, k),
            BackgroundColor(Color::NONE),
        ));
    }
    // Key switch to stone gate golden dotted tether
    if let (Some(pad), Some(gate)) = (game.level.pad, game.level.gate) {
        let a = Vec2::from_array(game.level.cells[pad].point);
        let b = Vec2::from_array(game.level.cells[gate].point);
        let mid = (a + b) * 0.5 + Vec2::new(0., -75.);
        for step in 0..14 {
            let t = step as f32 / 14.;
            let p_dot = a * (1. - t).powi(2) + mid * (2. * (1. - t) * t) + b * t.powi(2);
            p.spawn((
                bn(p_dot.x - 4., p_dot.y - 4., 8., 8., k),
                BackgroundColor(Color::srgba(1.0, 0.89, 0.40, 0.90)),
                BorderRadius::MAX,
            ));
        }
    }
    // Projected golden dotted trajectory preview for currently queued code blocks
    let preview = game.preview_path();
    for pair in preview.windows(2) {
        let a = Vec2::from_array(game.level.cells[pair[0]].point);
        let b = Vec2::from_array(game.level.cells[pair[1]].point);
        for s_idx in 1..=5 {
            let t = s_idx as f32 / 5.;
            let pt = a.lerp(b, t);
            p.spawn((
                bn(pt.x - 5., pt.y - 5., 10., 10., k),
                BackgroundColor(Color::WHITE),
                BorderRadius::MAX,
            ));
            p.spawn((
                bn(pt.x - 3.2, pt.y - 3.2, 6.4, 6.4, k),
                BackgroundColor(Color::srgb(1.0, 0.72, 0.02)),
                BorderRadius::MAX,
            ));
        }
    }
    if let Some(pad) = game.level.pad {
        let at = Vec2::from_array(game.level.cells[pad].point);
        actor(
            p,
            art,
            if game.gate_open { 7 } else { 6 },
            [at.x - 40., at.y - 26., 80., 50.],
            k,
        );
    }
    if let Some(gate) = game.level.gate {
        let at = Vec2::from_array(game.level.cells[gate].point);
        actor(
            p,
            art,
            if game.gate_open { 5 } else { 4 },
            [at.x - 62., at.y - 112., 124., 126.],
            k,
        );
    }
    if let Some(bonus) = game.level.bonus.filter(|_| !game.bonus) {
        let at = Vec2::from_array(game.level.cells[bonus].point);
        p.spawn((
            bn(at.x - 36., at.y - 78., 72., 72., k),
            ImageNode::new(art.v3.ico_gem.clone()),
        ));
    }
    let at = Vec2::from_array(game.level.cells[game.level.goal].point);
    p.spawn((
        bn(at.x - 74., at.y - 128., 148., 148., k),
        ImageNode::new(art.v3.fb_glow_warm.clone()),
    ));
    actor(p, art, 1, [at.x - 48., at.y - 104., 96., 98.], k);
    let at = Vec2::from_array(game.level.cells[game.robot].point);
    let [w, h] = if game.kind == Kind::Cloud {
        [76., 98.]
    } else {
        [76., 94.]
    };
    p.spawn((
        PuzzleActor,
        bn(at.x - w * 0.5, at.y - h + 8., w, h, k),
        ImageNode {
            image: art.puzzle.actors.clone(),
            rect: Some(Rect::new(82., 48., 356., 402.)),
            flip_x: game.facing >= 2,
            ..default()
        },
    ));
}

fn portrait_scene_rect(w: f32, h: f32, control_budget: f32) -> [f32; 4] {
    // Reserve the actual instruction panel and safe bottom margin first. The
    // previous fixed 160px minimum could push the controls below very short
    // portrait viewports even after fixing the invalid clamp bounds.
    let available_scene = (h - 108. - 16. - control_budget).max(0.);
    let max_scene_height = available_scene.min((h - 310.).max(160.));
    let min_scene_height = 300_f32.min(max_scene_height);
    let scene_height = (h * 0.63).clamp(min_scene_height, max_scene_height);
    [12., 108., (w - 24.).max(0.), scene_height]
}

fn portrait_cell_point(game: &Puzzle, index: usize, rect: [f32; 4]) -> Vec2 {
    let cell = &game.level.cells[index];
    let min_x = game
        .level
        .cells
        .iter()
        .map(|c| c.grid[0])
        .min()
        .unwrap_or(0);
    let max_x = game
        .level
        .cells
        .iter()
        .map(|c| c.grid[0])
        .max()
        .unwrap_or(1);
    let min_y = game
        .level
        .cells
        .iter()
        .map(|c| c.grid[1])
        .min()
        .unwrap_or(0);
    let max_y = game
        .level
        .cells
        .iter()
        .map(|c| c.grid[1])
        .max()
        .unwrap_or(1);
    let columns = (max_y - min_y + 1).max(1) as f32;
    let rows = (max_x - min_x + 1).max(1) as f32;
    let step_x = rect[2] / columns;
    let step_y = rect[3] / rows;
    Vec2::new(
        rect[0] + (max_y - cell.grid[1]) as f32 * step_x + step_x * 0.5,
        rect[1] + (cell.grid[0] - min_x) as f32 * step_y + step_y * 0.58,
    )
}

fn puzzle_ui_portrait(commands: &mut Commands, game: &Puzzle, art: &Art, w: f32, h: f32) {
    let cloud = game.kind == Kind::Cloud;
    let color = accent(cloud);
    let control_budget = if game.build { 112. } else { 230. };
    let scene_rect = portrait_scene_rect(w, h, control_budget);
    let control_top = scene_rect[1] + scene_rect[3] + 8.;
    let control_h = (h - control_top - 8.).max(0.);
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        super::backdrop_cover_bounds(w, h, 1672., 941.);
    let outer = Color::srgb(0.96, 0.93, 0.85);
    let selected = Color::srgb(0.86, 0.94, 0.99);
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
            BackgroundColor(Color::srgb(0.79, 0.88, 0.91)),
        ))
        .with_children(|screen| {
            screen.spawn((
                ImageNode::new(if cloud {
                    art.puzzle.cloud.clone()
                } else {
                    art.puzzle.island.clone()
                }),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(backdrop_left),
                    top: Val::Px(backdrop_top),
                    width: Val::Px(backdrop_width),
                    height: Val::Px(backdrop_height),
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
                        height: Val::Px(52.),
                        padding: UiRect::horizontal(Val::Px(8.)),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..row()
                    },
                    BackgroundColor(Color::srgba(1., 0.98, 0.93, 0.96)),
                    BorderColor(Color::srgb(0.86, 0.80, 0.67)),
                    BorderRadius::all(Val::Px(14.)),
                ))
                .with_children(|head| {
                    super::button(head, art, "‹", Action::Library, 40., 38., cream(), ink());
                    label(head, art, "小小建造师", 19., ink());
                    label(
                        head,
                        art,
                        format!("第{}关", game.level.number),
                        14.,
                        Color::srgb(0.35, 0.47, 0.54),
                    );
                    super::button(head, art, "?", Action::Help, 38., 36., cream(), ink());
                });
            screen
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(12.),
                        right: Val::Px(12.),
                        top: Val::Px(64.),
                        height: Val::Px(36.),
                        padding: UiRect::horizontal(Val::Px(9.)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        ..row()
                    },
                    BackgroundColor(Color::srgba(1., 0.98, 0.93, 0.94)),
                    BorderRadius::all(Val::Px(10.)),
                ))
                .with_children(|stagebar| {
                    label(stagebar, art, game.level.title, 13., ink());
                    stagebar.spawn(row()).with_children(|steps| {
                        for number in 1..=6 {
                            let level =
                                crate::puzzle_game::Level::index_for_number(game.kind, number);
                            if let Some(index) = level {
                                super::button(
                                    steps,
                                    art,
                                    number.to_string(),
                                    Action::Puzzle(PuzzleAction::Stage(index)),
                                    28.,
                                    28.,
                                    if number == game.level.number {
                                        color
                                    } else {
                                        outer
                                    },
                                    ink(),
                                );
                            }
                        }
                    });
                    label(
                        stagebar,
                        art,
                        format!("★ {}", game.progress.stars[game.stage]),
                        12.,
                        Color::srgb(0.92, 0.57, 0.08),
                    );
                });
            portrait_puzzle_scene(screen, game, art, scene_rect);
            screen
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(10.),
                        right: Val::Px(10.),
                        top: Val::Px(control_top),
                        height: Val::Px(control_h),
                        padding: UiRect::all(Val::Px(8.)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1., 0.98, 0.93, 0.97)),
                    BorderColor(Color::srgb(0.84, 0.78, 0.65)),
                    BorderRadius::all(Val::Px(14.)),
                ))
                .with_children(|panel| {
                    panel
                        .spawn(Node {
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..row()
                        })
                        .with_children(|line| {
                            label(
                                line,
                                art,
                                if game.build { "搭建" } else { "编程" },
                                14.,
                                ink(),
                            );
                            super::button(
                                line,
                                art,
                                if game.build {
                                    "切到编程"
                                } else {
                                    "切到搭建"
                                },
                                Action::Puzzle(PuzzleAction::Build(!game.build)),
                                108.,
                                32.,
                                color,
                                Color::WHITE,
                            );
                            label(
                                line,
                                art,
                                if game.build {
                                    format!("木桥剩余 {}", game.remaining(Bridge::Wood))
                                } else {
                                    format!(
                                        "指令 {}/{}",
                                        game.plan.cards.len(),
                                        game.level.card_limit
                                    )
                                },
                                12.,
                                ink(),
                            );
                            if !game.build {
                                super::button(
                                    line,
                                    art,
                                    "清空",
                                    Action::Puzzle(PuzzleAction::Clear),
                                    50.,
                                    32.,
                                    outer,
                                    ink(),
                                );
                            }
                            super::button(
                                line,
                                art,
                                if game.running { "Ⅱ" } else { "▶" },
                                Action::Puzzle(PuzzleAction::Run),
                                42.,
                                32.,
                                color,
                                Color::WHITE,
                            );
                        });
                    if !game.build {
                        let slots = game.level.card_limit.clamp(1, 8);
                        for row_index in 0..2 {
                            panel
                                .spawn(Node {
                                    width: Val::Percent(100.),
                                    justify_content: JustifyContent::Center,
                                    column_gap: Val::Px(4.),
                                    ..row()
                                })
                                .with_children(|row| {
                                    for col_index in 0..4 {
                                        let i = row_index * 4 + col_index;
                                        if i >= slots {
                                            continue;
                                        }
                                        let label_text = game
                                            .plan
                                            .cards
                                            .get(i)
                                            .map(|card| {
                                                if card.repeats > 1 {
                                                    format!("{} ×{}", card.op.label(), card.repeats)
                                                } else {
                                                    card.op.label().to_owned()
                                                }
                                            })
                                            .unwrap_or_else(|| format!("{} · 空", i + 1));
                                        super::button(
                                            row,
                                            art,
                                            label_text,
                                            Action::Puzzle(PuzzleAction::Select(i)),
                                            (w - 52.) / 4.,
                                            32.,
                                            if game.selected == Some(i) {
                                                selected
                                            } else {
                                                outer
                                            },
                                            ink(),
                                        );
                                    }
                                });
                        }
                    }
                    panel
                        .spawn(Node {
                            width: Val::Percent(100.),
                            justify_content: JustifyContent::SpaceBetween,
                            column_gap: Val::Px(4.),
                            ..row()
                        })
                        .with_children(|tools| {
                            if game.build {
                                super::button(
                                    tools,
                                    art,
                                    "木桥",
                                    Action::Puzzle(PuzzleAction::Material(Bridge::Wood)),
                                    74.,
                                    36.,
                                    selected,
                                    ink(),
                                );
                                super::button(
                                    tools,
                                    art,
                                    "拆除",
                                    Action::Puzzle(PuzzleAction::Erase),
                                    64.,
                                    36.,
                                    outer,
                                    ink(),
                                );
                                super::button(
                                    tools,
                                    art,
                                    "撤销",
                                    Action::Puzzle(PuzzleAction::Undo),
                                    64.,
                                    36.,
                                    outer,
                                    ink(),
                                );
                                super::button(
                                    tools,
                                    art,
                                    "重来",
                                    Action::Puzzle(PuzzleAction::Restart),
                                    64.,
                                    36.,
                                    outer,
                                    ink(),
                                );
                            } else {
                                for (title, op) in [
                                    ("前进", Op::Forward),
                                    ("左转", Op::Left),
                                    ("右转", Op::Right),
                                    ("等待", Op::Wait),
                                ] {
                                    super::button(
                                        tools,
                                        art,
                                        title,
                                        Action::Puzzle(PuzzleAction::Add(op)),
                                        (w - 100.) / 5.,
                                        34.,
                                        outer,
                                        ink(),
                                    );
                                }
                                super::button(
                                    tools,
                                    art,
                                    "重复",
                                    Action::Puzzle(PuzzleAction::Repeat),
                                    (w - 100.) / 5.,
                                    34.,
                                    outer,
                                    ink(),
                                );
                            }
                        });
                    if !game.build {
                        panel
                            .spawn(Node {
                                width: Val::Percent(100.),
                                justify_content: JustifyContent::SpaceBetween,
                                column_gap: Val::Px(4.),
                                ..row()
                            })
                            .with_children(|tools| {
                                super::button(
                                    tools,
                                    art,
                                    if game.slow { "常速" } else { "慢速" },
                                    Action::Puzzle(PuzzleAction::Speed),
                                    68.,
                                    34.,
                                    outer,
                                    ink(),
                                );
                                super::button(
                                    tools,
                                    art,
                                    "单步",
                                    Action::Puzzle(PuzzleAction::Step),
                                    62.,
                                    34.,
                                    outer,
                                    ink(),
                                );
                                super::button(
                                    tools,
                                    art,
                                    "复位",
                                    Action::Puzzle(PuzzleAction::Reset),
                                    62.,
                                    34.,
                                    outer,
                                    ink(),
                                );
                                super::button(
                                    tools,
                                    art,
                                    "提示",
                                    Action::Puzzle(PuzzleAction::Hint),
                                    62.,
                                    34.,
                                    outer,
                                    ink(),
                                );
                                super::button(
                                    tools,
                                    art,
                                    if game.running { "暂停" } else { "运行" },
                                    Action::Puzzle(PuzzleAction::Run),
                                    74.,
                                    34.,
                                    color,
                                    Color::WHITE,
                                );
                            });
                    }
                    label(
                        panel,
                        art,
                        game.message.as_str(),
                        11.,
                        Color::srgb(0.34, 0.40, 0.42),
                    );
                });
        });
}

fn portrait_puzzle_scene(
    screen: &mut ChildSpawnerCommands,
    game: &Puzzle,
    art: &Art,
    rect: [f32; 4],
) {
    screen
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(rect[0]),
                top: Val::Px(rect[1]),
                width: Val::Px(rect[2]),
                height: Val::Px(rect[3]),
                overflow: Overflow::clip(),
                border: UiRect::all(Val::Px(2.)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.60, 0.82, 0.87, 0.76)),
            BorderColor(Color::srgb(0.41, 0.67, 0.68)),
            BorderRadius::all(Val::Px(18.)),
        ))
        .with_children(|board| {
            let mut backdrop = ImageNode::new(if game.kind == Kind::Cloud {
                art.puzzle.cloud.clone()
            } else {
                art.puzzle.island.clone()
            });
            backdrop.image_mode = NodeImageMode::Stretch;
            board.spawn((
                backdrop,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    right: Val::ZERO,
                    top: Val::ZERO,
                    bottom: Val::ZERO,
                    ..default()
                },
            ));
            let min_x = game
                .level
                .cells
                .iter()
                .map(|c| c.grid[0])
                .min()
                .unwrap_or(0);
            let max_x = game
                .level
                .cells
                .iter()
                .map(|c| c.grid[0])
                .max()
                .unwrap_or(1);
            let min_y = game
                .level
                .cells
                .iter()
                .map(|c| c.grid[1])
                .min()
                .unwrap_or(0);
            let max_y = game
                .level
                .cells
                .iter()
                .map(|c| c.grid[1])
                .max()
                .unwrap_or(1);
            let cols = (max_y - min_y + 1).max(1) as f32;
            let rows = (max_x - min_x + 1).max(1) as f32;
            let step_x = rect[2] / cols;
            let step_y = rect[3] / rows;
            let point = |i: usize| {
                let c = &game.level.cells[i];
                Vec2::new(
                    (max_y - c.grid[1]) as f32 * step_x + step_x * 0.5,
                    (c.grid[0] - min_x) as f32 * step_y + step_y * 0.58,
                )
            };
            for &(a, b) in &game.level.edges {
                if game.level.active(a) && game.level.active(b) {
                    stroke(
                        board,
                        point(a),
                        point(b),
                        7.,
                        Color::srgba(0.43, 0.33, 0.20, 0.64),
                        1.,
                    );
                }
            }
            for (i, cell) in game.level.cells.iter().enumerate() {
                if !game.level.active(i) {
                    continue;
                }
                let at = point(i);
                let tile_w = (step_x * 0.58).clamp(48., 96.);
                let tile_h = (step_y * 0.58).clamp(34., 58.);
                if cell.gap {
                    if let Some(material) = game.plan.bridges.get(&i) {
                        actor(
                            board,
                            art,
                            if *material == Bridge::Wood { 2 } else { 3 },
                            [at.x - tile_w * 0.5, at.y - tile_h * 0.5, tile_w, tile_h],
                            1.,
                        );
                    } else {
                        rounded(
                            board,
                            [at.x - tile_w * 0.5, at.y - tile_h * 0.5, tile_w, tile_h],
                            Color::srgba(0.25, 0.63, 0.78, 0.36),
                            1.,
                        );
                        if game.build {
                            ghost(board, at, tile_w.max(tile_h), 1.);
                        }
                    }
                    board.spawn((
                        Button,
                        Action::Puzzle(PuzzleAction::Cell(i)),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(at.x - tile_w * 0.55),
                            top: Val::Px(at.y - tile_h * 0.65),
                            width: Val::Px(tile_w * 1.1),
                            height: Val::Px(tile_h * 1.3),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                    ));
                } else {
                    rounded(
                        board,
                        [at.x - tile_w * 0.5, at.y - tile_h * 0.5, tile_w, tile_h],
                        Color::srgb(0.38, 0.63, 0.43),
                        1.,
                    );
                    rounded(
                        board,
                        [
                            at.x - tile_w * 0.44,
                            at.y - tile_h * 0.42,
                            tile_w * 0.88,
                            tile_h * 0.28,
                        ],
                        Color::srgba(0.78, 0.91, 0.58, 0.9),
                        1.,
                    );
                }
                if cell.wind {
                    wind(board, at, 1.);
                }
            }
            if let Some(pad) = game.level.pad {
                let at = point(pad);
                actor(
                    board,
                    art,
                    if game.gate_open { 7 } else { 6 },
                    [at.x - 24., at.y - 16., 48., 32.],
                    1.,
                );
            }
            if let Some(gate) = game.level.gate {
                let at = point(gate);
                actor(
                    board,
                    art,
                    if game.gate_open { 5 } else { 4 },
                    [at.x - 35., at.y - 45., 70., 76.],
                    1.,
                );
            }
            if let Some(bonus) = game.level.bonus.filter(|_| !game.bonus) {
                let at = point(bonus);
                sprite(board, art, 7, [at.x - 18., at.y - 42., 36., 45.], 1.);
            }
            let at = point(game.level.goal);
            actor(board, art, 1, [at.x - 31., at.y - 56., 62., 62.], 1.);
            let at = point(game.robot);
            let [rw, rh] = [42., 56.];
            board.spawn((
                PuzzleActor,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(at.x - rw * 0.5),
                    top: Val::Px(at.y - rh),
                    width: Val::Px(rw),
                    height: Val::Px(rh),
                    ..default()
                },
                ImageNode {
                    image: art.builder.tiles.clone(),
                    rect: Some(Rect::new(1016., 469., 1247., 843.)),
                    flip_x: game.facing >= 2,
                    ..default()
                },
            ));
        });
}

pub(super) fn puzzle_ui(commands: &mut Commands, s: &Session, art: &Art, w: f32, h: f32) {
    if s.mode == GameMode::CloudBridge {
        cloud_walk_ui(commands, s, art, w, h);
        return;
    }
    let game = &s.builder_puzzles[puzzle_index(s)];
    if w < h {
        puzzle_ui_portrait(commands, game, art, w, h);
        return;
    }
    let cloud = game.kind == Kind::Cloud;
    let col = accent(cloud);
    let (k, offset) = builder_canvas(w, h);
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
        .with_children(|screen| {
            screen
                .spawn(bn(offset.x / k, offset.y / k, 1672., 941., k))
                .with_children(|root| {
                    scene(root, game, art, k);
                    if !cloud {
                        // ===== 顶栏：轻盈阳光暖木奶白悬浮胶囊（0 块白底表单侧栏！）=====
                        v3_back_button(root, art, [24., 18., 54., 54.], k);
                        v3_wood_badge(
                            root,
                            art,
                            [90., 18., 208., 54.],
                            art.puzzle.actors.clone(),
                            Some(Rect::new(82., 48., 356., 402.)),
                            "小小建造师",
                            k,
                        );
                        // Stage & title pill
                        v3_panel(
                            root,
                            [310., 19., 254., 52.],
                            V3_CREAM,
                            V3_CREAM_BORDER,
                            V3_CREAM_LIP,
                            26.,
                            k,
                        );
                        root.spawn((
                            bn(320., 29., 68., 32., k),
                            BackgroundColor(V3_AMBER_FILL),
                            BorderColor(Color::srgb(0.90, 0.65, 0.24)),
                            BorderRadius::all(Val::Px(16. * k)),
                        ))
                        .entry::<Node>()
                        .and_modify(move |mut n| {
                            n.border = UiRect::all(Val::Px((1.5 * k).max(1.)));
                        });
                        centered(
                            root,
                            art,
                            format!("第{}关", game.level.number),
                            [320., 29., 68., 32.],
                            16.,
                            Color::srgb(0.42, 0.24, 0.04),
                            k,
                        );
                        centered(
                            root,
                            art,
                            game.level.title,
                            [392., 19., 164., 52.],
                            18.5,
                            V3_INK,
                            k,
                        );

                        // Center 1..6 level stepper + 3 PNG stars
                        v3_panel(
                            root,
                            [596., 18., 504., 54.],
                            V3_CREAM,
                            V3_CREAM_BORDER,
                            V3_CREAM_LIP,
                            27.,
                            k,
                        );
                        for number in 1..=6 {
                            let represented =
                                crate::puzzle_game::Level::index_for_number(game.kind, number);
                            let current = number == game.level.number;
                            let done = represented.is_some_and(|i| game.progress.stars[i] > 0);
                            let x = 616. + (number - 1) as f32 * 58.;
                            if number < 6 {
                                stroke(
                                    root,
                                    Vec2::new(x + 34., 45.),
                                    Vec2::new(x + 58., 45.),
                                    3.5,
                                    if done {
                                        Color::srgb(0.29, 0.76, 0.39)
                                    } else {
                                        Color::srgb(0.87, 0.78, 0.62)
                                    },
                                    k,
                                );
                            }
                            let (fill, bd, lip, fg, lbl) = if current {
                                (
                                    Color::srgb(0.96, 0.56, 0.10),
                                    Color::srgb(1.0, 0.95, 0.77),
                                    Color::srgb(0.68, 0.33, 0.03),
                                    Color::WHITE,
                                    number.to_string(),
                                )
                            } else if done {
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
                                    number.to_string(),
                                )
                            };
                            let (dw, dh, dy) = if current {
                                (40., 38., 26.)
                            } else {
                                (34., 34., 28.)
                            };
                            if let Some(i) = represented {
                                v3_button(
                                    root,
                                    art,
                                    [x - (dw - 34.) * 0.5, dy, dw, dh],
                                    lbl,
                                    if current { 19. } else { 17. },
                                    fg,
                                    fill,
                                    bd,
                                    lip,
                                    dh * 0.5,
                                    Action::Puzzle(PuzzleAction::Stage(i)),
                                    k,
                                );
                            }
                        }
                        v3_star_strip(
                            root,
                            art,
                            990.,
                            31.,
                            28.,
                            5.,
                            game.progress.stars[game.stage],
                            k,
                        );

                        // Right: Direct-tap bridge stock pill + Hint pill + ? Help circle
                        v3_panel(
                            root,
                            [1224., 19., 184., 52.],
                            V3_AMBER_FILL,
                            V3_AMBER_BORDER,
                            V3_AMBER_LIP,
                            26.,
                            k,
                        );
                        actor(root, art, 2, [1238., 28., 44., 34.], k);
                        centered(
                            root,
                            art,
                            format!("木桥 剩 {}", game.remaining(Bridge::Wood)),
                            [1284., 19., 116., 52.],
                            18.5,
                            Color::srgb(0.45, 0.22, 0.02),
                            k,
                        );
                        v3_button(
                            root,
                            art,
                            [1420., 19., 128., 52.],
                            "提示",
                            18.5,
                            V3_INK,
                            V3_CREAM,
                            V3_CREAM_BORDER,
                            V3_CREAM_LIP,
                            26.,
                            Action::Puzzle(PuzzleAction::Hint),
                            k,
                        );
                        v3_help_button(root, art, [1560., 18., 54., 54.], k);

                        robot_controls(root, game, art, col, k);
                    } else {
                        cloud_controls(root, game, art, col, k);
                    }
                });
        });
}
fn cloud_controls(root: &mut ChildSpawnerCommands, game: &Puzzle, art: &Art, col: Color, k: f32) {
    panel(root, art, [32., 110., 355., 98.], true, 1, k, |p| {
        actor(p, art, 1, [20., 22., 58., 60.], k);
        text(p, art, "本关目标", [95., 13., 245., 36.], 29., ink(), k);
        text(p, art, "搭桥抵达终点", [95., 53., 245., 35.], 26., ink(), k);
    });
    if game.level.bonus.is_some() {
        panel(root, art, [32., 216., 201., 58.], true, 1, k, |p| {
            sprite(p, art, 7, [20., 9., 37., 43.], k);
            text(
                p,
                art,
                if game.bonus {
                    "星晶已收集"
                } else {
                    "额外星晶"
                },
                [83., 16., 126., 35.],
                22.,
                ink(),
                k,
            );
        });
    }
    panel(root, art, [1465., 120., 183., 635.], true, 2, k, |p| {
        centered(p, art, "剩余建材", [7., 17., 170., 45.], 29., ink(), k);
        for (i, b) in [Bridge::Wood, Bridge::Stone].into_iter().enumerate() {
            let selected = game.material == b && !game.erase;
            let y = 70. + i as f32 * 184.;
            p.spawn((
                Button,
                Action::Puzzle(PuzzleAction::Material(b)),
                Node {
                    border: UiRect::all(Val::Px(if selected { 4. } else { 1. } * k)),
                    ..bn(17., y, 147., 166., k)
                },
                BackgroundColor(Color::WHITE),
                BorderColor(if selected {
                    col
                } else {
                    Color::srgb(0.85, 0.87, 0.88)
                }),
                BorderRadius::all(Val::Px(24. * k)),
            ))
            .with_children(|p| {
                actor(
                    p,
                    art,
                    if b == Bridge::Wood { 2 } else { 3 },
                    [15., 13., 116., 111.],
                    k,
                );
                centered(
                    p,
                    art,
                    format!(
                        "{} ×{}",
                        if b == Bridge::Wood {
                            "木桥"
                        } else {
                            "石桥"
                        },
                        game.remaining(b)
                    ),
                    [2., 122., 143., 38.],
                    25.,
                    ink(),
                    k,
                );
                if selected {
                    rounded(p, [110., 12., 32., 32.], col, k);
                    centered(p, art, "✓", [110., 12., 32., 32.], 25., Color::WHITE, k);
                }
            });
        }
        wind(p, Vec2::new(90., 493.), k);
        centered(
            p,
            art,
            if game.level.cells.iter().any(|c| c.wind) {
                "风口请用石桥"
            } else {
                "拆除会退回建材"
            },
            [7., 531., 171., 45.],
            23.,
            ink(),
            k,
        );
    });
    panel(root, art, [24., 785., 1620., 130.], true, 3, k, |p| {
        text(
            p,
            art,
            if game.started
                || game.won
                || game.message.contains("用完")
                || game.message.contains("还没接通")
            {
                game.message.as_str()
            } else {
                "选一条路，规划建材"
            },
            [32., 32., 560., 64.],
            if game.started || game.won { 25. } else { 33. },
            ink(),
            k,
        );
        for (i, (title, action)) in [
            ("拆除", PuzzleAction::Erase),
            ("撤销", PuzzleAction::Undo),
            ("重来", PuzzleAction::Restart),
        ]
        .into_iter()
        .enumerate()
        {
            action_button(
                p,
                art,
                title,
                action,
                [605. + i as f32 * 211., 24., 191., 80.],
                if i == 0 {
                    Color::srgb(1., 0.91, 0.92)
                } else {
                    Color::srgb(0.88, 0.95, 1.)
                },
                30.,
                false,
                k,
            );
        }
        action_button(
            p,
            art,
            if game.running {
                "暂停"
            } else if game.won {
                "再走一次"
            } else {
                "试走"
            },
            PuzzleAction::Run,
            [1280., 19., 324., 91.],
            col,
            42.,
            true,
            k,
        );
        play_icon(p, [1301., 38., 51., 51.], Color::WHITE, k);
    });
}
fn robot_controls(root: &mut ChildSpawnerCommands, game: &Puzzle, art: &Art, _col: Color, k: f32) {
    // Optional compact feedback pill on bottom-left when message is informative
    if game.started || game.won || game.hint > 0 || game.message.contains("桥") {
        v3_toast_pill(root, art, [36., 664., 620., 38.], game.message.clone(), 16.5, k);
    }

    // ===== 极简悬浮播控微胶囊（取代整块笨重白底右侧表单！）=====
    v3_panel(
        root,
        [1246., 650., 392., 54.],
        V3_CREAM,
        V3_CREAM_BORDER,
        V3_CREAM_LIP,
        27.,
        k,
    );
    v3_button(
        root,
        art,
        [1258., 658., 104., 38.],
        if game.slow { "1× 慢速" } else { "2× 常速" },
        16.,
        Color::srgb(0.36, 0.18, 0.02),
        V3_AMBER_FILL,
        V3_AMBER_BORDER,
        V3_AMBER_LIP,
        19.,
        Action::Puzzle(PuzzleAction::Speed),
        k,
    );
    v3_button(
        root,
        art,
        [1374., 658., 120., 38.],
        "单步",
        16.5,
        V3_INK,
        V3_CREAM_CARD,
        V3_CREAM_BORDER,
        V3_CREAM_LIP,
        19.,
        Action::Puzzle(PuzzleAction::Step),
        k,
    );
    v3_button(
        root,
        art,
        [1506., 658., 120., 38.],
        "复位",
        16.5,
        V3_INK,
        V3_CREAM_CARD,
        V3_CREAM_BORDER,
        V3_CREAM_LIP,
        19.,
        Action::Puzzle(PuzzleAction::Reset),
        k,
    );

    // ===== 底部：暖木奶白彩色积木编程底座 =====
    v3_panel(
        root,
        [32., 718., 1608., 206.],
        V3_CREAM,
        V3_CREAM_BORDER,
        V3_CREAM_LIP,
        28.,
        k,
    );

    // Row 1: "我的指令" + counter + dynamic sequence track + 退格 + 清空
    centered(root, art, "我的指令", [48., 734., 108., 32.], 20., V3_INK, k);
    let cnt_r = [64., 768., 76., 28.];
    root.spawn((
        bn(cnt_r[0], cnt_r[1], cnt_r[2], cnt_r[3], k),
        BackgroundColor(V3_AMBER_FILL),
        BorderColor(Color::srgb(0.91, 0.72, 0.40)),
        BorderRadius::all(Val::Px(14. * k)),
    ))
    .entry::<Node>()
    .and_modify(move |mut n| {
        n.border = UiRect::all(Val::Px((1.5 * k).max(1.)));
    });
    centered(
        root,
        art,
        format!("{} / {}", game.plan.cards.len(), game.level.card_limit),
        cnt_r,
        16.,
        Color::srgb(0.70, 0.41, 0.08),
        k,
    );

    // Recessed program sequence rail
    let track = [164., 732., 1216., 76.];
    root.spawn((
        bn(track[0], track[1], track[2], track[3], k),
        BackgroundColor(Color::srgba(0.83, 0.68, 0.46, 0.24)),
        BorderColor(Color::srgba(0.71, 0.52, 0.28, 0.42)),
        BorderRadius::all(Val::Px(20. * k)),
    ))
    .entry::<Node>()
    .and_modify(move |mut n| {
        n.border = UiRect::all(Val::Px((2. * k).max(1.)));
    });

    let slot_count = game.level.card_limit.clamp(1, 8);
    let pad_x = 12.;
    let gap = 14.;
    let slot_w = (track[2] - pad_x * 2. - gap * (slot_count - 1) as f32) / slot_count as f32;
    let brick_colors = |op: Op| match op {
        Op::Forward => (
            Color::srgb(0.18, 0.58, 0.94),
            Color::srgb(0.74, 0.90, 1.0),
            Color::srgb(0.08, 0.35, 0.66),
            "↑ 前进",
        ),
        Op::Left => (
            Color::srgb(0.55, 0.31, 0.92),
            Color::srgb(0.89, 0.82, 1.0),
            Color::srgb(0.32, 0.13, 0.66),
            "↩ 左转",
        ),
        Op::Right => (
            Color::srgb(0.94, 0.54, 0.12),
            Color::srgb(1.0, 0.89, 0.71),
            Color::srgb(0.66, 0.32, 0.02),
            "↪ 右转",
        ),
        Op::Wait => (
            Color::srgb(0.62, 0.62, 0.62),
            Color::WHITE,
            Color::srgb(0.4, 0.4, 0.4),
            "等待",
        ),
    };

    for i in 0..slot_count {
        let sx = track[0] + pad_x + i as f32 * (slot_w + gap);
        let sy = track[1] + 9.;
        let sh = 56.;
        if i + 1 < slot_count {
            centered(
                root,
                art,
                "▸",
                [sx + slot_w, sy, gap, sh],
                16.,
                Color::srgb(0.78, 0.61, 0.37),
                k,
            );
        }
        if let Some(card) = game.plan.cards.get(i) {
            let (fill, mut bd, lip, lbl) = brick_colors(card.op);
            let highlight = game.selected == Some(i) || (game.started && game.pc == i);
            if highlight {
                bd = Color::srgb(1.0, 0.92, 0.38);
            }
            v3_button(
                root,
                art,
                [sx, sy, slot_w, sh],
                lbl,
                19.5,
                Color::WHITE,
                fill,
                bd,
                lip,
                15.,
                Action::Puzzle(PuzzleAction::Select(i)),
                k,
            );
            centered(
                root,
                art,
                format!("{}", i + 1),
                [sx + 6., sy + 4., 22., 18.],
                13.,
                Color::srgba(1., 1., 1., 0.88),
                k,
            );
            if card.repeats > 1 {
                let badge = [sx + slot_w - 36., sy - 9., 40., 24.];
                root.spawn((
                    bn(badge[0], badge[1], badge[2], badge[3], k),
                    BackgroundColor(Color::srgb(0.92, 0.20, 0.48)),
                    BorderColor(Color::srgb(1.0, 0.89, 0.94)),
                    BorderRadius::all(Val::Px(12. * k)),
                ))
                .entry::<Node>()
                .and_modify(move |mut n| {
                    n.border = UiRect::all(Val::Px((2. * k).max(1.)));
                });
                centered(
                    root,
                    art,
                    format!("×{}", card.repeats),
                    badge,
                    14.,
                    Color::WHITE,
                    k,
                );
            }
        } else {
            root.spawn((
                bn(sx, sy, slot_w, sh, k),
                BackgroundColor(Color::srgba(1.0, 0.99, 0.96, 0.72)),
                BorderColor(Color::srgba(0.80, 0.64, 0.42, 0.68)),
                BorderRadius::all(Val::Px(15. * k)),
            ))
            .entry::<Node>()
            .and_modify(move |mut n| {
                n.border = UiRect::all(Val::Px((2. * k).max(1.)));
            });
            centered(
                root,
                art,
                format!("{} · 空位", i + 1),
                [sx, sy, slot_w, sh],
                16.5,
                Color::srgb(0.72, 0.58, 0.38),
                k,
            );
        }
    }

    // Single-step Backspace (⌫ 退格) + Clear (清空)
    v3_button(
        root,
        art,
        [1394., 740., 106., 60.],
        "⌫ 退格",
        18.,
        V3_INK,
        V3_CREAM_CARD,
        V3_CREAM_BORDER,
        V3_CREAM_LIP,
        17.,
        Action::Puzzle(PuzzleAction::Backspace),
        k,
    );
    v3_button(
        root,
        art,
        [1512., 740., 108., 60.],
        "清空",
        18.,
        V3_DANGER_INK,
        V3_DANGER_FILL,
        V3_DANGER_BORDER,
        Color::srgb(0.76, 0.40, 0.36),
        17.,
        Action::Puzzle(PuzzleAction::Clear),
        k,
    );

    // Row 2: 4 Vibrant Toy-Brick Commands (NO useless '等待' card!) + Glossy Emerald Hero Run CTA
    let cmd_defs: [(f32, &str, Color, Color, Color, PuzzleAction); 4] = [
        (
            54.,
            "↑ 前进",
            Color::srgb(0.18, 0.58, 0.94),
            Color::srgb(0.74, 0.90, 1.0),
            Color::srgb(0.08, 0.35, 0.66),
            PuzzleAction::Add(Op::Forward),
        ),
        (
            310.,
            "↩ 左转",
            Color::srgb(0.55, 0.31, 0.92),
            Color::srgb(0.89, 0.82, 1.0),
            Color::srgb(0.32, 0.13, 0.66),
            PuzzleAction::Add(Op::Left),
        ),
        (
            566.,
            "↪ 右转",
            Color::srgb(0.94, 0.54, 0.12),
            Color::srgb(1.0, 0.89, 0.71),
            Color::srgb(0.66, 0.32, 0.02),
            PuzzleAction::Add(Op::Right),
        ),
        (
            822.,
            "重复 ×2",
            Color::srgb(0.90, 0.24, 0.52),
            Color::srgb(1.0, 0.84, 0.91),
            Color::srgb(0.62, 0.10, 0.32),
            PuzzleAction::Repeat,
        ),
    ];
    for (x, lbl, fill, bd, lip, act) in cmd_defs {
        v3_button(
            root,
            art,
            [x, 830., 242., 68.],
            lbl,
            23.,
            Color::WHITE,
            fill,
            bd,
            lip,
            19.,
            Action::Puzzle(act),
            k,
        );
    }

    let (run_lbl, run_act) = if game.won {
        ("下一关 →", PuzzleAction::Next)
    } else if game.running {
        ("暂停运行", PuzzleAction::Run)
    } else {
        ("▶ 运行程序", PuzzleAction::Run)
    };
    v3_hero_green(
        root,
        art,
        [1366., 828., 254., 70.],
        run_lbl,
        24.,
        Action::Puzzle(run_act),
        k,
    );
}
