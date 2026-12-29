//! The approved forest railway screen, with independently moving trains.
use super::*;

const W: f32 = 1672.;
const H: f32 = 941.;
const PORTRAIT_W: f32 = 941.;
const PORTRAIT_H: f32 = 1672.;
const SPEED: f32 = 86.;
const JUNCTIONS: [Vec2; 2] = [Vec2::new(612., 432.), Vec2::new(1126., 432.)];
const DIRECT: &[(f32, f32)] = &[
    (190., 390.),
    (300., 389.),
    (430., 390.),
    (500., 397.),
    (552., 414.),
    (612., 432.),
];
const BRIDGE: &[(f32, f32)] = &[(612., 432.), (1126., 432.)];
const UPPER: &[(f32, f32)] = &[
    (1126., 432.),
    (1153., 383.),
    (1175., 315.),
    (1199., 283.),
    (1235., 273.),
    (1280., 277.),
    (1320., 285.),
];
const LOWER: &[(f32, f32)] = &[
    (1126., 432.),
    (1160., 465.),
    (1191., 523.),
    (1233., 579.),
    (1290., 616.),
    (1374., 648.),
];
// The waiting circuit follows the complete oval back into the west approach.
const LOOP: &[(f32, f32)] = &[
    (612., 432.),
    (564., 465.),
    (539., 512.),
    (514., 555.),
    (480., 583.),
    (430., 600.),
    (340., 606.),
    (249., 600.),
    (177., 581.),
    (128., 554.),
    (108., 521.),
    (111., 495.),
    (135., 466.),
    (180., 434.),
    (222., 407.),
    (255., 390.),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Rail {
    Direct,
    Bridge,
    Upper,
    Lower,
    Loop,
}
impl Rail {
    fn points(self) -> &'static [(f32, f32)] {
        match self {
            Self::Direct => DIRECT,
            Self::Bridge => BRIDGE,
            Self::Upper => UPPER,
            Self::Lower => LOWER,
            Self::Loop => LOOP,
        }
    }
    fn length(self) -> f32 {
        self.points()
            .windows(2)
            .map(|p| Vec2::from(p[0]).distance(Vec2::from(p[1])))
            .sum()
    }
    fn at(self, mut distance: f32) -> (Vec2, Vec2) {
        for pair in self.points().windows(2) {
            let a = Vec2::from(pair[0]);
            let b = Vec2::from(pair[1]);
            let length = a.distance(b);
            if distance <= length {
                return (
                    a.lerp(b, (distance / length).clamp(0., 1.)),
                    (b - a).normalize(),
                );
            }
            distance -= length;
        }
        let pts = self.points();
        (
            Vec2::from(*pts.last().unwrap()),
            (Vec2::from(pts[pts.len() - 1]) - Vec2::from(pts[pts.len() - 2])).normalize(),
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum TrainStatus {
    Station,
    Moving,
    Delivered,
}
#[derive(Clone, Debug)]
struct Train {
    rail: Rail,
    distance: f32,
    direction: f32,
    status: TrainStatus,
}
impl Train {
    fn new(blue: bool) -> Self {
        let rail = if blue { Rail::Upper } else { Rail::Direct };
        Self {
            rail,
            distance: if blue { rail.length() } else { 0. },
            direction: if blue { -1. } else { 1. },
            status: TrainStatus::Station,
        }
    }
    fn point(&self) -> Vec2 {
        self.rail.at(self.distance).0
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    Ready,
    Running,
    Paused,
    Failed,
    Won,
}
#[derive(Clone, Debug)]
struct Dispatch {
    trains: [Train; 2],
    held: [bool; 2],
    switches: [bool; 2], // loop / bear branch
    delivered: u8,
    wave: u8,
    phase: Phase,
    loops: u32,
    timed_left: f32,
}
impl Default for Dispatch {
    fn default() -> Self {
        Self {
            trains: [Train::new(false), Train::new(true)],
            held: [false; 2],
            switches: [false; 2],
            delivered: 0,
            wave: 0,
            phase: Phase::Ready,
            loops: 0,
            timed_left: 42.,
        }
    }
}
#[derive(Resource, Default)]
pub(super) struct ForestTrain {
    run: Dispatch,
    snapshot: Option<Dispatch>,
    note: String,
    note_time: f32,
    clock: f32,
}
impl ForestTrain {
    fn note(&mut self, message: &str) {
        self.note = message.into();
        self.note_time = 3.5;
    }
    fn destination(&self) -> &'static str {
        if self.run.wave == 1 {
            "松鼠林"
        } else {
            "小熊镇"
        }
    }
    fn launch(&mut self) {
        if self.run.phase != Phase::Ready {
            return;
        }
        if self.run.held == [true, true] {
            self.note("两辆车都在等待，点击车站允许发车");
            return;
        }
        self.snapshot = Some(self.run.clone());
        self.run.phase = Phase::Running;
        self.release();
        self.note("让火车交替过桥，注意岔道方向");
    }
    fn release(&mut self) {
        for i in 0..2 {
            if !self.run.held[i] && self.run.trains[i].status == TrainStatus::Station {
                self.run.trains[i].status = TrainStatus::Moving;
            }
        }
    }
    fn station(&mut self, i: usize) {
        if !matches!(
            self.run.phase,
            Phase::Ready | Phase::Running | Phase::Paused
        ) {
            return;
        }
        if self.run.trains[i].status != TrainStatus::Station {
            self.note("火车已离站，撤回发车可重新安排");
            return;
        }
        self.run.held[i] = !self.run.held[i];
        self.note(if self.run.held[i] {
            "已安排等待，再点车站允许发车"
        } else {
            "已允许发车"
        });
        if self.run.phase == Phase::Running {
            self.release();
        }
    }
    fn occupied(&self, junction: usize) -> bool {
        self.run.trains.iter().any(|t| {
            t.status == TrainStatus::Moving && t.point().distance(JUNCTIONS[junction]) < 133.
        })
    }
    fn switch(&mut self, i: usize) {
        if matches!(self.run.phase, Phase::Failed | Phase::Won) {
            return;
        }
        if self.occupied(i) {
            self.note("火车正在通过，请等整列车离开岔道");
            return;
        }
        self.run.switches[i] = !self.run.switches[i];
        self.note(match (i, self.run.switches[i]) {
            (0, true) => "J1：驶入环线等待",
            (0, false) => "J1：沿主线前往木桥",
            (1, true) => "J2：通往小熊镇",
            _ => "J2：通往松鼠林",
        });
    }
    pub(super) fn pause_if_running(&mut self) {
        if self.run.phase == Phase::Running {
            self.toggle_pause();
        }
    }
    fn toggle_pause(&mut self) {
        self.run.phase = match self.run.phase {
            Phase::Running => Phase::Paused,
            Phase::Paused => Phase::Running,
            _ => return,
        };
        if self.run.phase == Phase::Running {
            self.release();
        }
    }
    fn dispatch_button(&mut self) {
        match self.run.phase {
            Phase::Ready => self.launch(),
            Phase::Running | Phase::Paused => self.toggle_pause(),
            Phase::Failed | Phase::Won => *self = Self::default(),
        }
    }
    fn undo(&mut self) {
        if let Some(state) = &self.snapshot {
            self.run = state.clone();
            self.note("已退回本轮发车前，可以重新安排");
        } else {
            self.note("先发车，再撤回这一轮安排");
        }
    }
    fn fail(&mut self, text: &str) {
        self.run.phase = Phase::Failed;
        self.note(text);
        self.note_time = f32::INFINITY;
    }
    fn enter(&mut self, i: usize, rail: Rail, direction: f32, distance: Option<f32>) {
        let t = &mut self.run.trains[i];
        t.rail = rail;
        t.direction = direction;
        t.distance = distance.unwrap_or(if direction > 0. { 0. } else { rail.length() });
    }
    fn arrive(&mut self, i: usize) {
        let t = self.run.trains[i].clone();
        match (i, t.rail, t.direction > 0.) {
            (0, Rail::Direct, true) => {
                if self.run.switches[0] {
                    self.enter(i, Rail::Loop, 1., None);
                    self.run.loops += 1;
                } else {
                    self.enter(i, Rail::Bridge, 1., None);
                }
            }
            (0, Rail::Loop, _) => self.enter(i, Rail::Direct, 1., Some(65.)),
            (0, Rail::Bridge, _) => self.enter(
                i,
                if self.run.switches[1] {
                    Rail::Lower
                } else {
                    Rail::Upper
                },
                1.,
                None,
            ),
            (0, Rail::Upper | Rail::Lower, _) => {
                let expected = if self.run.wave == 1 {
                    Rail::Upper
                } else {
                    Rail::Lower
                };
                if t.rail != expected {
                    self.fail("红车进错车站，点击“撤回发车”再安排");
                } else {
                    self.deliver(i);
                }
            }
            // An arriving train must see its own branch selected at the points.
            (1, Rail::Upper, false) => {
                if self.run.switches[1] {
                    self.enter(i, Rail::Lower, 1., None);
                } else {
                    self.enter(i, Rail::Bridge, -1., None);
                }
            }
            (1, Rail::Bridge, _) => {
                if self.run.switches[0] {
                    self.fail("蓝车回村需要 J1 主线，撤回后调整岔道");
                } else {
                    self.enter(i, Rail::Direct, -1., None);
                }
            }
            (1, Rail::Direct, false) => self.deliver(i),
            (1, Rail::Lower, _) => self.fail("蓝车要去兔子村，点击“撤回发车”再安排"),
            _ => self.fail("路线未接通，点击“撤回发车”重新安排"),
        }
    }
    fn deliver(&mut self, i: usize) {
        self.run.trains[i].status = TrainStatus::Delivered;
        self.run.delivered += 1;
        self.note(if i == 0 {
            "红车到站了！继续接送另一辆车"
        } else {
            "蓝车到兔子村了！继续接送另一辆车"
        });
        if self.run.delivered == 6 {
            self.run.phase = Phase::Won;
            self.note("全部送达！三颗星点亮，点击重开再挑战");
            self.note_time = f32::INFINITY;
        } else if self
            .run
            .trains
            .iter()
            .all(|t| t.status == TrainStatus::Delivered)
        {
            self.run.wave += 1;
            self.run.timed_left = 42.;
            self.run.trains = [Train::new(false), Train::new(true)];
            self.run.held = [false; 2];
            self.run.phase = Phase::Ready;
            self.note("本轮全部到站，安排好下一轮再发车");
        }
    }
    fn step(&mut self, dt: f32) {
        if self.run.phase != Phase::Running {
            return;
        }
        // The final wave adds the timed dispatch challenge from the approved
        // progression: the first two waves teach routing and shared-track yield.
        if self.run.wave >= 2 {
            self.run.timed_left = (self.run.timed_left - dt).max(0.);
            if self.run.timed_left <= 0. {
                self.fail("调度时间到了！撤回本轮发车，优化岔道与等待顺序");
                return;
            }
        }
        for i in 0..2 {
            if self.run.trains[i].status != TrainStatus::Moving {
                continue;
            }
            let train = &mut self.run.trains[i];
            train.distance += train.direction * SPEED * dt;
            if train.distance < 0. || train.distance > train.rail.length() {
                self.arrive(i);
                if self.run.phase != Phase::Running {
                    return;
                }
            }
        }
        let [a, b] = &self.run.trains;
        if a.status == TrainStatus::Moving
            && b.status == TrainStatus::Moving
            && a.point().distance(b.point()) < 174.
        {
            self.fail("两辆车相遇了，撤回发车后安排一辆等待");
        }
    }
    fn advance(&mut self, dt: f32) {
        self.clock += dt;
        self.note_time = (self.note_time - dt).max(0.);
        let mut remaining = dt.min(0.2);
        while remaining > 0.00001 {
            let step = remaining.min(1. / 120.);
            self.step(step);
            remaining -= step;
        }
    }
    fn hint(&self) -> String {
        if self.note_time > 0. {
            return self.note.clone();
        }
        if self.run.phase == Phase::Ready && (self.clock as u32 / 4) % 2 == 0 {
            return "点击岔道切换方向 · 点击车站等待".into();
        }
        let phase = if self.run.phase == Phase::Paused {
            "暂停中 · "
        } else {
            ""
        };
        if self.run.wave >= 2 && self.run.phase == Phase::Running {
            format!(
                "{phase}限时调度 · {:.0} 秒 · 红车→{} · 蓝车→兔子村",
                self.run.timed_left.ceil(),
                self.destination()
            )
        } else {
            format!("{phase}红车→{} · 蓝车→兔子村", self.destination())
        }
    }
    #[cfg(debug_assertions)]
    pub(super) fn qa_state(&self) -> serde_json::Value {
        serde_json::json!({"phase":format!("{:?}",self.run.phase), "delivered":self.run.delivered, "wave":self.run.wave, "timed_left":self.run.timed_left,
            "held":self.run.held,"switches":self.run.switches,"loops":self.run.loops,
            "positions":self.run.trains.iter().map(|t|[t.point().x,t.point().y]).collect::<Vec<_>>()})
    }
}

fn dispatch_button_label(phase: Phase) -> &'static str {
    match phase {
        Phase::Ready => "开始发车",
        Phase::Running => "暂停调度",
        Phase::Paused => "继续调度",
        Phase::Failed | Phase::Won => "重新开始",
    }
}

#[derive(Resource)]
pub(super) struct ForestArt {
    approved: Handle<Image>,
    portrait: Handle<Image>,
    trains: Handle<Image>,
    controls: Handle<Image>,
}
pub(super) fn setup_forest(mut commands: Commands, assets: Res<AssetServer>) {
    let load = |path: &str| {
        assets.load_with_settings(
            image_asset_path(path),
            |s: &mut bevy::image::ImageLoaderSettings| {
                s.sampler = bevy::image::ImageSampler::linear();
            },
        )
    };
    commands.insert_resource(ForestArt {
        approved: load("forest_train/autumn-railway-v2.png"),
        portrait: load("forest_train/autumn-railway-portrait-v1.png"),
        trains: load("forest_train/trains-exact.png"),
        controls: load("forest_train/controls.png"),
    });
}
fn fitted(size: Vec2) -> (f32, Vec2) {
    let scale = (size.x / W).min(size.y / H);
    (scale, (size - Vec2::new(W, H) * scale) * 0.5)
}
fn fitted_portrait(size: Vec2) -> (f32, Vec2) {
    // Use more of a phone's height while limiting the horizontal crop to
    // sixty logical units per edge, so the outer stations and switch tracks
    // remain visible on narrow devices.
    let scale = (size.y / PORTRAIT_H)
        .min(size.x / (PORTRAIT_W - 120.))
        .max(size.x / PORTRAIT_W);
    (
        scale,
        (size - Vec2::new(PORTRAIT_W, PORTRAIT_H) * scale) * 0.5,
    )
}
fn portrait_visible_canvas_x(size: Vec2) -> (f32, f32) {
    let (scale, offset) = fitted_portrait(size);
    (
        ((0. - offset.x) / scale).clamp(0., PORTRAIT_W),
        ((size.x - offset.x) / scale).clamp(0., PORTRAIT_W),
    )
}
fn portrait_station_label_rects(size: Vec2) -> [Rect; 3] {
    let (visible_left, visible_right) = portrait_visible_canvas_x(size);
    let upper_width = 230.;
    let side_width = 140.;
    [
        Rect::new(
            visible_right - 8. - upper_width,
            176.,
            visible_right - 8.,
            226.,
        ),
        Rect::new(
            visible_left + 8.,
            1067.,
            visible_left + 8. + side_width,
            1117.,
        ),
        Rect::new(
            visible_right - 8. - side_width,
            1067.,
            visible_right - 8.,
            1117.,
        ),
    ]
}
fn portrait_track_point(p: Vec2) -> Vec2 {
    Vec2::new(470. + (p.y - 432.) * 0.85, 175. + (p.x - 190.) * 0.8)
}
fn portrait_footer_target(p: Vec2, size: Vec2) -> Option<Vec2> {
    let left = 8.;
    let gap = 4.;
    let item_width = (size.x - left * 2. - gap * 2.) / 3.;
    let x = p.x - left;
    if p.y < size.y - 52. || item_width <= 0. || x < 0. {
        return None;
    }
    for index in 0..3 {
        let start = index as f32 * (item_width + gap);
        if (start..start + item_width).contains(&x) {
            return Some(Vec2::new([160., 460., 780.][index], 1465.));
        }
    }
    None
}
#[cfg(debug_assertions)]
pub(super) fn forest_screen_point(p: Vec2, size: Vec2) -> Vec2 {
    if size.y > size.x {
        let (k, offset) = fitted_portrait(size);
        return offset + portrait_track_point(p) * k;
    }
    let (k, offset) = fitted(size);
    offset + p * k
}
fn pointer(p: Vec2, size: Vec2) -> Option<Vec2> {
    if size.y > size.x {
        if let Some(target) = portrait_footer_target(p, size) {
            return Some(target);
        }
        let (scale, offset) = fitted_portrait(size);
        let p = (p - offset) / scale;
        return Rect::new(0., 0., PORTRAIT_W, PORTRAIT_H)
            .contains(p)
            .then_some(p);
    }
    let (scale, offset) = fitted(size);
    let p = (p - offset) / scale;
    Rect::new(0., 0., W, H).contains(p).then_some(p)
}
fn hit(g: &mut ForestTrain, s: &mut Session, p: Vec2) {
    if Rect::new(14., 12., 112., 94.).contains(p) {
        if g.run.phase == Phase::Running {
            g.toggle_pause();
        }
        s.library_open = true;
        s.world_dirty = true;
    } else if Rect::new(1571., 0., 1667., 81.).contains(p) {
        g.toggle_pause();
    } else if Rect::new(22., 824., 174., 919.).contains(p) {
        *g = ForestTrain::default();
    } else if Rect::new(1090., 824., 1262., 919.).contains(p) {
        g.undo();
    } else if Rect::new(1275., 824., 1460., 919.).contains(p) {
        g.dispatch_button();
    } else if p.distance(JUNCTIONS[0]) < 53. {
        g.switch(0);
    } else if p.distance(JUNCTIONS[1]) < 53. {
        g.switch(1);
    } else if Rect::new(45., 123., 496., 321.).contains(p) {
        g.station(0);
    } else if Rect::new(1355., 112., 1628., 309.).contains(p) {
        g.station(1);
    }
}
fn hit_portrait(g: &mut ForestTrain, s: &mut Session, p: Vec2, viewport: Vec2) {
    let (visible_left, visible_right) = portrait_visible_canvas_x(viewport);
    if Rect::new(visible_left + 4., 10., visible_left + 96., 110.).contains(p) {
        if g.run.phase == Phase::Running {
            g.toggle_pause();
        }
        s.library_open = true;
        s.world_dirty = true;
    } else if Rect::new(visible_right - 112., 10., visible_right - 4., 112.).contains(p) {
        g.toggle_pause();
    } else if Rect::new(20., 1430., 302., 1500.).contains(p) {
        *g = ForestTrain::default();
    } else if Rect::new(320., 1430., 618., 1500.).contains(p) {
        g.undo();
    } else if Rect::new(636., 1430., 921., 1500.).contains(p) {
        g.dispatch_button();
    } else if p.distance(portrait_track_point(JUNCTIONS[0])) < 58. {
        g.switch(0);
    } else if p.distance(portrait_track_point(JUNCTIONS[1])) < 58. {
        g.switch(1);
    } else if Rect::new(260., 125., 681., 335.).contains(p) {
        g.station(0);
    } else if Rect::new(0., 1030., 440., 1308.).contains(p) {
        g.station(1);
    }
}
pub(super) fn forest_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut s: ResMut<Session>,
    mut g: ResMut<ForestTrain>,
) {
    if s.mode != GameMode::ForestTrain || s.library_open || s.help_open {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Enter) {
        if g.run.phase == Phase::Ready {
            g.launch();
        } else {
            g.toggle_pause();
        }
    }
    if keys.just_pressed(KeyCode::KeyP) {
        g.toggle_pause();
    }
    if keys.just_pressed(KeyCode::KeyR) {
        *g = ForestTrain::default();
    }
    if keys.just_pressed(KeyCode::KeyZ) {
        g.undo();
    }
    if keys.just_pressed(KeyCode::Digit1) {
        g.switch(0);
    }
    if keys.just_pressed(KeyCode::Digit2) {
        g.switch(1);
    }
    if keys.just_pressed(KeyCode::KeyA) {
        g.station(0);
    }
    if keys.just_pressed(KeyCode::KeyB) {
        g.station(1);
    }
    // Native touch taps and mouse taps share the same aspect-fitted hit boxes.
    for point in touches.iter_just_pressed().map(|t| t.position()).chain(
        (touches.iter().next().is_none() && mouse.just_pressed(MouseButton::Left))
            .then(|| window.cursor_position())
            .flatten(),
    ) {
        let size = Vec2::new(window.width(), window.height());
        if let Some(point) = pointer(point, size) {
            if size.y > size.x {
                hit_portrait(&mut g, &mut s, point, size);
            } else {
                hit(&mut g, &mut s, point);
            }
        }
    }
    if !window.focused
        && std::env::var_os("MAGNET_CAPTURE").is_none()
        && g.run.phase == Phase::Running
    {
        g.toggle_pause();
    }
    g.advance(time.delta_secs());
    s.ui_dirty = true;
}
fn node(x: f32, y: f32, w: f32, h: f32, k: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(x * k),
        top: Val::Px(y * k),
        width: Val::Px(w * k),
        height: Val::Px(h * k),
        ..default()
    }
}
fn picture(
    p: &mut ChildSpawnerCommands,
    image: &Handle<Image>,
    source: Rect,
    target: Rect,
    k: f32,
    flip: bool,
) {
    p.spawn((
        node(
            target.min.x,
            target.min.y,
            target.width(),
            target.height(),
            k,
        ),
        ImageNode {
            image: image.clone(),
            rect: Some(source),
            flip_x: flip,
            ..default()
        },
    ));
}
fn text(
    p: &mut ChildSpawnerCommands,
    art: &Art,
    value: impl Into<String>,
    rect: Rect,
    size: f32,
    k: f32,
    color: Color,
) {
    p.spawn((
        node(rect.min.x, rect.min.y, rect.width(), rect.height(), k),
        Text::new(value),
        TextFont {
            font: art.font.clone(),
            font_size: size * k,
            ..default()
        },
        TextColor(color),
        TextLayout::new_with_justify(JustifyText::Center),
    ));
}
fn plate(p: &mut ChildSpawnerCommands, rect: Rect, k: f32, color: Color, radius: f32) {
    p.spawn((
        node(rect.min.x, rect.min.y, rect.width(), rect.height(), k),
        BackgroundColor(color),
        BorderRadius::all(Val::Px(radius * k)),
        BorderColor(Color::srgba(0.29, 0.18, 0.09, 0.55)),
    ));
}
pub(super) fn forest_ui(
    commands: &mut Commands,
    g: &ForestTrain,
    art: &Art,
    a: &ForestArt,
    width: f32,
    height: f32,
) {
    if height > width {
        forest_portrait_ui(commands, g, art, a, width, height);
        return;
    }
    let (k, offset) = fitted(Vec2::new(width, height));
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        super::backdrop_cover_bounds(width, height, W, H);
    commands
        .spawn((
            UiRoot,
            WorldInputBlocker,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
            BackgroundColor(Color::srgb(0.13, 0.21, 0.11)),
        ))
        .with_children(|root| {
            // Fill ultrawide side bands with the approved forest scene while
            // keeping the complete railway canvas and its hit targets intact.
            root.spawn((
                ImageNode::new(a.approved.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(backdrop_left),
                    top: Val::Px(backdrop_top),
                    width: Val::Px(backdrop_width),
                    height: Val::Px(backdrop_height),
                    ..default()
                },
            ));
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(offset.x),
                top: Val::Px(offset.y),
                width: Val::Px(W * k),
                height: Val::Px(H * k),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|p| {
                p.spawn((node(0., 0., W, H, k), ImageNode::new(a.approved.clone())));
                // The new scene is background-only. Draw HUD and controls above it
                // instead of painting old-screen patches over the new rail layout.
                plate(
                    p,
                    Rect::new(16., 14., 580., 80.),
                    k,
                    Color::srgba(1., 0.94, 0.78, 0.94),
                    24.,
                );
                plate(
                    p,
                    Rect::new(1140., 14., 1650., 94.),
                    k,
                    Color::srgba(1., 0.94, 0.78, 0.94),
                    24.,
                );
                plate(
                    p,
                    Rect::new(0., 806., W, H),
                    k,
                    Color::srgba(1., 0.93, 0.75, 0.97),
                    0.,
                );
                // Compact controls leave the lower rail scene visible and give
                // the six distinct delivery items room to read as a manifest.
                plate(
                    p,
                    Rect::new(22., 824., 174., 919.),
                    k,
                    Color::srgb(0.78, 0.48, 0.23),
                    20.,
                );
                plate(
                    p,
                    Rect::new(1090., 824., 1262., 919.),
                    k,
                    Color::srgb(0.83, 0.68, 0.46),
                    20.,
                );
                plate(
                    p,
                    Rect::new(1275., 824., 1460., 919.),
                    k,
                    Color::srgb(0.22, 0.66, 0.25),
                    20.,
                );
                p.spawn((
                    Button,
                    Action::Library,
                    Node {
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..node(25., 22., 80., 66., k)
                    },
                    BackgroundColor(Color::srgb(0.82, 0.56, 0.30)),
                    BorderRadius::all(Val::Px(20. * k)),
                    BorderColor(Color::srgba(0.29, 0.18, 0.09, 0.55)),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("‹"),
                        TextFont {
                            font: art.font.clone(),
                            font_size: 52. * k,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        TextLayout::new_with_justify(JustifyText::Center),
                    ));
                });
                text(
                    p,
                    art,
                    "森林小火车 · 秋林调度",
                    Rect::new(138., 20., 584., 66.),
                    31.,
                    k,
                    Color::srgb(0.30, 0.17, 0.08),
                );
                text(
                    p,
                    art,
                    "送达",
                    Rect::new(1162., 22., 1254., 78.),
                    28.,
                    k,
                    Color::srgb(0.34, 0.23, 0.12),
                );
                text(
                    p,
                    art,
                    format!("{} / 6", g.run.delivered),
                    Rect::new(1260., 22., 1430., 78.),
                    36.,
                    k,
                    Color::srgb(0.95, 0.39, 0.08),
                );
                text(
                    p,
                    art,
                    format!("第 {} 轮", g.run.wave + 1),
                    Rect::new(1430., 22., 1556., 78.),
                    22.,
                    k,
                    Color::srgb(0.38, 0.25, 0.13),
                );
                plate(
                    p,
                    Rect::new(1571., 16., 1644., 89.),
                    k,
                    Color::srgb(0.82, 0.56, 0.30),
                    18.,
                );
                text(
                    p,
                    art,
                    if g.run.phase == Phase::Paused {
                        "▶"
                    } else {
                        "Ⅱ"
                    },
                    Rect::new(1571., 16., 1644., 89.),
                    34.,
                    k,
                    Color::WHITE,
                );
                text(
                    p,
                    art,
                    "重新开始",
                    Rect::new(28., 836., 168., 906.),
                    23.,
                    k,
                    Color::WHITE,
                );
                text(
                    p,
                    art,
                    "撤回发车",
                    Rect::new(1095., 836., 1258., 906.),
                    22.,
                    k,
                    Color::srgb(0.34, 0.23, 0.12),
                );
                text(
                    p,
                    art,
                    dispatch_button_label(g.run.phase),
                    Rect::new(1280., 836., 1455., 906.),
                    23.,
                    k,
                    Color::WHITE,
                );
                plate(
                    p,
                    Rect::new(73., 178., 291., 218.),
                    k,
                    Color::srgba(1., 0.92, 0.70, 0.92),
                    12.,
                );
                text(
                    p,
                    art,
                    "兔子村车站",
                    Rect::new(76., 180., 288., 216.),
                    20.,
                    k,
                    Color::srgb(0.30, 0.19, 0.10),
                );
                plate(
                    p,
                    Rect::new(1380., 102., 1587., 142.),
                    k,
                    Color::srgba(1., 0.92, 0.70, 0.92),
                    12.,
                );
                text(
                    p,
                    art,
                    "松鼠林车站",
                    Rect::new(1383., 104., 1584., 140.),
                    19.,
                    k,
                    Color::srgb(0.30, 0.19, 0.10),
                );
                plate(
                    p,
                    Rect::new(1368., 526., 1575., 566.),
                    k,
                    Color::srgba(1., 0.92, 0.70, 0.92),
                    12.,
                );
                text(
                    p,
                    art,
                    "小熊镇车站",
                    Rect::new(1371., 528., 1572., 564.),
                    19.,
                    k,
                    Color::srgb(0.30, 0.19, 0.10),
                );
                let blocked = g.occupied(0) || g.occupied(1);
                plate(
                    p,
                    Rect::new(688., 344., 751., 407.),
                    k,
                    if blocked {
                        Color::srgb(0.82, 0.15, 0.12)
                    } else {
                        Color::srgb(0.18, 0.60, 0.28)
                    },
                    16.,
                );
                text(
                    p,
                    art,
                    if blocked { "停" } else { "行" },
                    Rect::new(688., 344., 751., 407.),
                    26.,
                    k,
                    Color::WHITE,
                );
                text(
                    p,
                    art,
                    "货物",
                    Rect::new(184., 838., 293., 865.),
                    18.,
                    k,
                    Color::srgb(0.34, 0.23, 0.12),
                );
                text(
                    p,
                    art,
                    format!("{}/6 已送达", g.run.delivered),
                    Rect::new(181., 867., 296., 900.),
                    16.,
                    k,
                    Color::srgb(0.34, 0.23, 0.12),
                );
                // Use CJK glyph pictograms instead of emoji so every bundled
                // font/platform has a deterministic icon and label.
                let cargo = [
                    ("木", "木材"),
                    ("果", "苹果"),
                    ("乳", "牛奶"),
                    ("蜜", "蜂蜜"),
                    ("草", "药草"),
                    ("麦", "面包"),
                ];
                for i in 0..6 {
                    let x = 302. + i as f32 * 127.;
                    plate(
                        p,
                        Rect::new(x, 827., x + 119., 916.),
                        k,
                        if i < g.run.delivered as usize {
                            Color::srgba(0.39, 0.68, 0.32, 0.70)
                        } else {
                            Color::srgba(0.96, 0.87, 0.68, 0.66)
                        },
                        15.,
                    );
                    let complete = i < g.run.delivered as usize;
                    plate(
                        p,
                        Rect::new(x + 43., 832., x + 76., 866.),
                        k,
                        if complete {
                            Color::srgba(0.35, 0.63, 0.31, 0.76)
                        } else {
                            Color::srgba(0.88, 0.70, 0.43, 0.72)
                        },
                        17.,
                    );
                    text(
                        p,
                        art,
                        if complete { "✓" } else { cargo[i].0 },
                        Rect::new(x + 43., 832., x + 76., 866.),
                        19.,
                        k,
                        Color::WHITE,
                    );
                    text(
                        p,
                        art,
                        cargo[i].1,
                        Rect::new(x + 3., 866., x + 116., 893.),
                        17.,
                        k,
                        Color::srgb(0.48, 0.32, 0.16),
                    );
                    text(
                        p,
                        art,
                        if complete { "1/1" } else { "0/1" },
                        Rect::new(x + 3., 893., x + 116., 912.),
                        12.,
                        k,
                        Color::srgb(0.48, 0.32, 0.16),
                    );
                }
                if g.run.wave >= 2 && g.run.phase == Phase::Running {
                    plate(
                        p,
                        Rect::new(700., 20., 1018., 84.),
                        k,
                        Color::srgb(0.72, 0.18, 0.13),
                        18.,
                    );
                    text(
                        p,
                        art,
                        format!("限时调度 · {:.0} 秒", g.run.timed_left.ceil()),
                        Rect::new(710., 23., 1008., 82.),
                        25.,
                        k,
                        Color::WHITE,
                    );
                }
                for i in 0..(g.run.delivered / 2) as usize {
                    let x = [1113., 1174., 1233.][i];
                    picture(
                        p,
                        &a.controls,
                        Rect::new(220., 440., 360., 580.),
                        Rect::new(x - 48., -5., x + 48., 91.),
                        k,
                        false,
                    );
                }
                for (i, rect) in [
                    Rect::new(568., 391., 656., 475.),
                    Rect::new(1082., 391., 1171., 475.),
                ]
                .iter()
                .enumerate()
                {
                    plate(
                        p,
                        *rect,
                        k,
                        if g.run.switches[i] {
                            Color::srgb(0.98, 0.65, 0.20)
                        } else {
                            Color::srgb(0.25, 0.65, 0.34)
                        },
                        46.,
                    );
                    text(
                        p,
                        art,
                        if g.run.switches[i] { "↘" } else { "↗" },
                        *rect,
                        45.,
                        k,
                        Color::WHITE,
                    );
                    if g.occupied(i) {
                        p.spawn((
                            node(rect.min.x, rect.min.y, rect.width(), rect.height(), k),
                            BackgroundColor(Color::srgba(0.24, 0.16, 0.06, 0.22)),
                            BorderRadius::all(Val::Px(45. * k)),
                        ));
                    }
                }
                let blue_on_bridge = g.run.trains[1].status == TrainStatus::Moving
                    && g.run.trains[1].rail == Rail::Bridge;
                if blue_on_bridge || g.run.phase == Phase::Failed {
                    let green = Rect::new(689., 340., 707., 359.);
                    let red = Rect::new(1029., 340., 1047., 359.);
                    picture(p, &a.approved, red, green, k, false);
                    if blue_on_bridge && g.run.phase != Phase::Failed {
                        picture(p, &a.approved, green, red, k, false);
                    }
                }
                for (i, train) in g.run.trains.iter().enumerate() {
                    if train.status == TrainStatus::Delivered {
                        continue;
                    }
                    let foot = train.point();
                    let sprite = if i == 0 {
                        Rect::new(78., 292., 351., 451.)
                    } else {
                        Rect::new(1197., 175., 1460., 320.)
                    };
                    let size = if i == 0 {
                        Vec2::new(220., 128.)
                    } else {
                        Vec2::new(240., 132.)
                    };
                    let (_, tangent) = train.rail.at(train.distance);
                    let moving_right = tangent.x * train.direction > 0.;
                    let flip = if i == 0 { !moving_right } else { moving_right };
                    picture(
                        p,
                        &a.trains,
                        sprite,
                        Rect::from_corners(
                            foot - Vec2::new(size.x * 0.5, size.y - 20.),
                            foot + Vec2::new(size.x * 0.5, 20.),
                        ),
                        k,
                        flip,
                    );
                    if i == 1 {
                        for j in 0..3 {
                            let age = (g.clock * 0.6 + j as f32 / 3.).fract();
                            let diameter = 15. + age * 17.;
                            let chimney_x = foot.x + if moving_right { 66. } else { -66. };
                            p.spawn((
                                node(
                                    chimney_x + age * 27. - diameter * 0.5,
                                    foot.y - 96. - age * 65.,
                                    diameter,
                                    diameter,
                                    k,
                                ),
                                BackgroundColor(Color::srgba(0.94, 0.94, 0.90, (1. - age) * 0.6)),
                                BorderRadius::all(Val::Px(30. * k)),
                            ));
                        }
                    }
                }
                for i in 0..2 {
                    if g.run.held[i] && g.run.trains[i].status == TrainStatus::Station {
                        let rect = if i == 0 {
                            Rect::new(344., 260., 451., 298.)
                        } else {
                            Rect::new(1473., 261., 1580., 299.)
                        };
                        p.spawn((
                            node(rect.min.x, rect.min.y, rect.width(), rect.height(), k),
                            BackgroundColor(Color::srgba(0.99, 0.93, 0.79, 0.94)),
                            BorderRadius::all(Val::Px(13. * k)),
                        ));
                        text(
                            p,
                            art,
                            "Ⅱ 等待",
                            rect,
                            23.,
                            k,
                            Color::srgb(0.40, 0.24, 0.12),
                        );
                    }
                }
                plate(
                    p,
                    Rect::new(372., 754., 1057., 802.),
                    k,
                    Color::srgba(1., 0.94, 0.78, 0.91),
                    16.,
                );
                text(
                    p,
                    art,
                    g.hint(),
                    Rect::new(385., 758., 1044., 799.),
                    19.,
                    k,
                    Color::srgb(0.47, 0.29, 0.17),
                );
                if g.run.phase == Phase::Paused {
                    p.spawn((
                        node(1594., 17., 42., 43., k),
                        BackgroundColor(Color::srgb(0.85, 0.56, 0.31)),
                        BorderRadius::all(Val::Px(8. * k)),
                    ));
                    text(
                        p,
                        art,
                        "▶",
                        Rect::new(1591., 14., 1642., 61.),
                        33.,
                        k,
                        Color::srgb(0.27, 0.13, 0.04),
                    );
                }
            });
        });
}

fn forest_portrait_ui(
    commands: &mut Commands,
    g: &ForestTrain,
    art: &Art,
    a: &ForestArt,
    width: f32,
    height: f32,
) {
    let (k, offset) = fitted_portrait(Vec2::new(width, height));
    let (visible_left, visible_right) = portrait_visible_canvas_x(Vec2::new(width, height));
    let header_right = visible_right - 4.;
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        super::backdrop_cover_bounds(width, height, 941., 1672.);
    // Text geometry must follow the fitted canvas scale too. A larger text
    // scale here also shifted every text rectangle past the screen edge.
    let text_k = k;
    commands
        .spawn((
            UiRoot,
            WorldInputBlocker,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.13, 0.21, 0.11)),
        ))
        .with_children(|root| {
            // Fill aspect-ratio bands with the same approved forest scene.
            // The fitted gameplay canvas below keeps exact geometry and hit targets.
            root.spawn((
                ImageNode::new(a.portrait.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(backdrop_left),
                    top: Val::Px(backdrop_top),
                    width: Val::Px(backdrop_width),
                    height: Val::Px(backdrop_height),
                    ..default()
                },
            ));
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(offset.x),
                top: Val::Px(offset.y),
                width: Val::Px(PORTRAIT_W * k),
                height: Val::Px(PORTRAIT_H * k),
                overflow: Overflow::clip(),
                ..default()
            })
            .with_children(|p| {
                p.spawn((
                    node(0., 0., PORTRAIT_W, PORTRAIT_H, k),
                    ImageNode::new(a.portrait.clone()),
                ));

                // Compact status bar: the railway stays visible as the main play area.
                plate(
                    p,
                    Rect::new(visible_left + 4., 12., header_right, 118.),
                    k,
                    Color::srgba(1., 0.94, 0.78, 0.96),
                    30.,
                );
                p.spawn((
                    Button,
                    Action::Library,
                    Node {
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..node(visible_left + 8., 20., 92., 90., k)
                    },
                    BackgroundColor(Color::srgb(0.82, 0.56, 0.30)),
                    BorderRadius::all(Val::Px(28. * k)),
                    BorderColor(Color::srgba(0.29, 0.18, 0.09, 0.55)),
                ))
                .with_children(|b| {
                    b.spawn((
                        Text::new("‹"),
                        TextFont {
                            font: art.font.clone(),
                            font_size: 54. * text_k,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                        TextLayout::new_with_justify(JustifyText::Center),
                    ));
                });
                text(
                    p,
                    art,
                    "森林小火车",
                    Rect::new(visible_left + 112., 21., visible_left + 420., 73.),
                    31.,
                    text_k,
                    Color::srgb(0.30, 0.17, 0.08),
                );
                text(
                    p,
                    art,
                    format!("送达 {}/6", g.run.delivered),
                    Rect::new(visible_left + 430., 26., header_right - 112., 91.),
                    30.,
                    text_k,
                    Color::srgb(0.95, 0.39, 0.08),
                );
                plate(
                    p,
                    Rect::new(visible_right - 112., 16., header_right, 112.),
                    k,
                    Color::srgb(0.82, 0.56, 0.30),
                    26.,
                );
                text(
                    p,
                    art,
                    if g.run.phase == Phase::Paused {
                        "▶"
                    } else {
                        "Ⅱ"
                    },
                    Rect::new(visible_right - 112., 14., header_right, 112.),
                    37.,
                    text_k,
                    Color::WHITE,
                );

                // Station nameplates use the open side clearings instead of
                // covering the trains parked at the three stations.
                for (rect, title) in portrait_station_label_rects(Vec2::new(width, height))
                    .into_iter()
                    .zip(["兔子村车站", "松鼠林车站", "小熊镇车站"])
                {
                    plate(p, rect, k, Color::srgba(1., 0.92, 0.70, 0.95), 20.);
                    text(
                        p,
                        art,
                        title,
                        rect,
                        22.,
                        text_k,
                        Color::srgb(0.30, 0.19, 0.10),
                    );
                }

                // Live junction controls use the same branch state and hit targets as landscape.
                for i in 0..2 {
                    let center = portrait_track_point(JUNCTIONS[i]);
                    let rect = Rect::from_center_size(center, Vec2::splat(76.));
                    plate(
                        p,
                        rect,
                        k,
                        if g.run.switches[i] {
                            Color::srgb(0.98, 0.65, 0.20)
                        } else {
                            Color::srgb(0.25, 0.65, 0.34)
                        },
                        40.,
                    );
                    text(
                        p,
                        art,
                        if g.run.switches[i] { "↙" } else { "↘" },
                        rect,
                        38.,
                        text_k,
                        Color::WHITE,
                    );
                    if g.occupied(i) {
                        p.spawn((
                            node(rect.min.x, rect.min.y, rect.width(), rect.height(), k),
                            BackgroundColor(Color::srgba(0.24, 0.16, 0.06, 0.22)),
                            BorderRadius::all(Val::Px(40. * k)),
                        ));
                    }
                }

                // Trains follow the live route state. Rotate the sprite to follow the portrait rails.
                for (i, train) in g.run.trains.iter().enumerate() {
                    if train.status == TrainStatus::Delivered {
                        continue;
                    }
                    let source = if i == 0 {
                        Rect::new(78., 292., 351., 451.)
                    } else {
                        Rect::new(1197., 175., 1460., 320.)
                    };
                    let point = portrait_track_point(train.point());
                    let (_, tangent) = train.rail.at(train.distance);
                    let portrait_tangent =
                        Vec2::new(tangent.y * 0.85, tangent.x * 0.8) * train.direction;
                    let angle = portrait_tangent.y.atan2(portrait_tangent.x);
                    let flip = if i == 0 {
                        portrait_tangent.y < 0.
                    } else {
                        portrait_tangent.y > 0.
                    };
                    let target = Rect::from_center_size(point, Vec2::new(176., 116.));
                    picture_rotated(p, &a.trains, source, target, k, flip, angle);
                    if i == 1 {
                        for j in 0..3 {
                            let age = (g.clock * 0.6 + j as f32 / 3.).fract();
                            let diameter = 13. + age * 13.;
                            p.spawn((
                                node(
                                    point.x + 8. + age * 18.,
                                    point.y - 82. - age * 45.,
                                    diameter,
                                    diameter,
                                    k,
                                ),
                                BackgroundColor(Color::srgba(0.94, 0.94, 0.90, (1. - age) * 0.6)),
                                BorderRadius::all(Val::Px(30. * k)),
                            ));
                        }
                    }
                    if g.run.held[i] && train.status == TrainStatus::Station {
                        let rect = Rect::from_center_size(
                            point - Vec2::new(0., 86.),
                            Vec2::new(118., 38.),
                        );
                        plate(p, rect, k, Color::srgba(0.99, 0.93, 0.79, 0.94), 13.);
                        text(
                            p,
                            art,
                            "Ⅱ 等待",
                            rect,
                            19.,
                            text_k,
                            Color::srgb(0.40, 0.24, 0.12),
                        );
                    }
                }

                if g.run.wave >= 2 && g.run.phase == Phase::Running {
                    let rect = Rect::new(291., 132., 650., 184.);
                    plate(p, rect, k, Color::srgb(0.72, 0.18, 0.13), 20.);
                    text(
                        p,
                        art,
                        format!("限时调度 · {:.0} 秒", g.run.timed_left.ceil()),
                        rect,
                        22.,
                        text_k,
                        Color::WHITE,
                    );
                }
            });

            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(8.),
                right: Val::Px(8.),
                bottom: Val::Px(8.),
                height: Val::Px(44.),
                column_gap: Val::Px(4.),
                ..row()
            })
            .with_children(|dock| {
                let (dispatch_icon, dispatch_title) = match g.run.phase {
                    Phase::Ready => ("▶", "发车"),
                    Phase::Running => ("Ⅱ", "暂停"),
                    Phase::Paused => ("▶", "继续"),
                    Phase::Failed | Phase::Won => ("↻", "重开"),
                };
                for (title, fill, ink) in [
                    (
                        "↻ 重来".to_owned(),
                        Color::srgba(0.69, 0.39, 0.20, 0.90),
                        Color::WHITE,
                    ),
                    (
                        "↶ 撤回".to_owned(),
                        Color::srgba(0.95, 0.88, 0.72, 0.88),
                        Color::srgb(0.34, 0.23, 0.12),
                    ),
                    (
                        format!("{dispatch_icon} {dispatch_title}"),
                        Color::srgba(0.22, 0.58, 0.26, 0.90),
                        Color::WHITE,
                    ),
                ] {
                    dock.spawn((
                        Button,
                        ButtonTone(fill),
                        Node {
                            flex_grow: 1.,
                            height: Val::Px(44.),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            border: UiRect::all(Val::Px(1.)),
                            ..default()
                        },
                        BackgroundColor(fill),
                        BorderColor(Color::srgba(0.29, 0.18, 0.09, 0.32)),
                        BorderRadius::all(Val::Px(7.)),
                    ))
                    .with_children(|label_parent| {
                        label_parent.spawn((
                            Text::new(title),
                            TextFont {
                                font: art.font.clone(),
                                font_size: 14.,
                                ..default()
                            },
                            TextColor(ink),
                            TextLayout::new_with_justify(JustifyText::Center),
                        ));
                    });
                }
            });

            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(8.),
                right: Val::Px(8.),
                bottom: Val::Px(56.),
                height: Val::Px(26.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                column_gap: Val::Px(3.),
                ..row()
            })
            .insert((
                BackgroundColor(Color::srgba(1., 0.94, 0.78, 0.88)),
                BorderRadius::all(Val::Px(7.)),
            ))
            .with_children(|manifest| {
                let cargo = ["木材", "苹果", "牛奶", "蜂蜜", "药草", "面包"];
                for (index, title) in cargo.into_iter().enumerate() {
                    let complete = index < g.run.delivered as usize;
                    manifest
                        .spawn(Node {
                            flex_grow: 1.,
                            height: Val::Px(25.),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        })
                        .with_children(|item| {
                            item.spawn((
                                Text::new(if complete {
                                    format!("✓ {title}")
                                } else {
                                    title.to_owned()
                                }),
                                TextFont {
                                    font: art.font.clone(),
                                    font_size: 11.,
                                    ..default()
                                },
                                TextColor(if complete {
                                    Color::srgb(0.18, 0.46, 0.22)
                                } else {
                                    Color::srgb(0.31, 0.24, 0.15)
                                }),
                                TextLayout::new_with_justify(JustifyText::Center),
                            ));
                        });
                }
            });

            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(12.),
                    right: Val::Px(12.),
                    bottom: Val::Px(86.),
                    height: Val::Px(20.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Text::new(g.hint()),
                TextFont {
                    font: art.font.clone(),
                    font_size: 11.,
                    ..default()
                },
                TextColor(Color::srgb(0.31, 0.24, 0.15)),
                TextLayout::new_with_justify(JustifyText::Center),
                BackgroundColor(Color::srgba(1., 0.94, 0.78, 0.82)),
                BorderRadius::all(Val::Px(6.)),
            ));
        });
}

fn picture_rotated(
    p: &mut ChildSpawnerCommands,
    image: &Handle<Image>,
    source: Rect,
    target: Rect,
    k: f32,
    flip: bool,
    angle: f32,
) {
    p.spawn((
        node(
            target.min.x,
            target.min.y,
            target.width(),
            target.height(),
            k,
        ),
        ImageNode {
            image: image.clone(),
            rect: Some(source),
            flip_x: flip,
            ..default()
        },
        Transform::from_rotation(Quat::from_rotation_z(angle)),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn run_until(g: &mut ForestTrain, predicate: impl Fn(&ForestTrain) -> bool) {
        for _ in 0..16000 {
            if predicate(g) {
                return;
            }
            g.advance(1. / 60.);
        }
        panic!("Timed out: {:?}", g.run);
    }
    #[test]
    fn dispatch_button_label_and_action_follow_each_run_phase() {
        let mut g = ForestTrain::default();
        assert_eq!(dispatch_button_label(g.run.phase), "开始发车");
        g.dispatch_button();
        assert_eq!(g.run.phase, Phase::Running);
        assert_eq!(dispatch_button_label(g.run.phase), "暂停调度");
        g.dispatch_button();
        assert_eq!(g.run.phase, Phase::Paused);
        assert_eq!(dispatch_button_label(g.run.phase), "继续调度");
        g.dispatch_button();
        assert_eq!(g.run.phase, Phase::Running);
        g.run.phase = Phase::Failed;
        assert_eq!(dispatch_button_label(g.run.phase), "重新开始");
        g.dispatch_button();
        assert_eq!(g.run.phase, Phase::Ready);
    }
    #[test]
    fn portrait_footer_maps_three_screen_targets_and_ignores_gaps() {
        let size = Vec2::new(390., 844.);
        for (x, expected) in [(68., 160.), (195., 460.), (322., 780.)] {
            assert_eq!(
                portrait_footer_target(Vec2::new(x, 820.), size),
                Some(Vec2::new(expected, 1465.))
            );
        }
        assert_eq!(portrait_footer_target(Vec2::new(130., 820.), size), None);
        assert_eq!(portrait_footer_target(Vec2::new(195., 791.), size), None);
    }
    #[test]
    fn simultaneous_departures_collide_and_undo_restores_both_trains() {
        let mut g = ForestTrain::default();
        g.launch();
        run_until(&mut g, |g| g.run.phase == Phase::Failed);
        assert!(g.note.contains("相遇"));
        g.undo();
        assert_eq!(g.run.phase, Phase::Ready);
        assert_eq!(g.run.delivered, 0);
        assert!(
            g.run
                .trains
                .iter()
                .all(|t| t.status == TrainStatus::Station)
        );
    }
    #[test]
    fn all_six_deliveries_require_correct_switches_and_each_wave_can_be_finished() {
        let mut g = ForestTrain::default();
        for wave in 0..3 {
            g.run.switches = [false, false];
            g.station(0);
            g.launch();
            run_until(&mut g, |g| {
                g.run.trains[1].status == TrainStatus::Delivered || g.run.phase == Phase::Failed
            });
            assert_ne!(g.run.phase, Phase::Failed);
            if wave != 1 {
                g.switch(1);
            }
            g.station(0);
            run_until(&mut g, |g| g.run.phase != Phase::Running);
            assert_eq!(g.run.delivered, (wave + 1) * 2);
        }
        assert_eq!(g.run.phase, Phase::Won);
    }
    #[test]
    fn wrong_destination_does_not_count_as_a_delivery() {
        let mut g = ForestTrain::default();
        g.station(1);
        g.launch();
        run_until(&mut g, |g| g.run.phase == Phase::Failed);
        assert_eq!(g.run.delivered, 0);
        assert!(g.note.contains("进错"));
        g.undo();
        assert_eq!(g.run.phase, Phase::Ready);
        assert_eq!(g.run.delivered, 0);
    }
    #[test]
    fn rewind_keeps_finished_waves_but_removes_this_waves_partial_delivery() {
        let mut g = ForestTrain::default();
        g.station(0);
        g.launch();
        run_until(&mut g, |g| g.run.delivered == 1);
        g.switch(1);
        g.station(0);
        run_until(&mut g, |g| g.run.phase == Phase::Ready);
        assert_eq!(g.run.delivered, 2);
        g.switch(1);
        g.station(0);
        g.launch();
        run_until(&mut g, |g| g.run.delivered == 3);
        g.switch(1); // Second-wave red train needs Upper, not Lower.
        g.station(0);
        run_until(&mut g, |g| g.run.phase == Phase::Failed);
        g.undo();
        assert_eq!(g.run.delivered, 2);
        assert_eq!(g.run.wave, 1);
        assert_eq!(g.run.phase, Phase::Ready);
        assert_eq!(g.run.held, [true, false]);
    }
    #[test]
    fn switch_is_locked_while_a_whole_train_occupies_junction() {
        let mut g = ForestTrain::default();
        g.run.trains[0].status = TrainStatus::Moving;
        g.run.trains[0].distance = Rail::Direct.length() - 100.;
        g.switch(0);
        assert!(!g.run.switches[0]);
        assert!(g.note.contains("正在通过"));
    }
    #[test]
    fn paused_trains_do_not_move_and_station_hold_does_not_release_until_resumed() {
        let mut g = ForestTrain::default();
        g.station(0);
        g.launch();
        g.toggle_pause();
        let distance = g.run.trains[1].distance;
        g.station(0);
        g.advance(0.2);
        assert_eq!(g.run.trains[0].status, TrainStatus::Station);
        assert_eq!(g.run.trains[1].distance, distance);
        g.toggle_pause();
        g.advance(0.1);
        assert_eq!(g.run.trains[0].status, TrainStatus::Moving);
    }
    #[test]
    fn red_train_can_take_the_loop_and_return_to_mainline() {
        let mut g = ForestTrain::default();
        g.station(1);
        g.switch(0);
        g.launch();
        run_until(&mut g, |g| g.run.trains[0].rail == Rail::Loop);
        run_until(&mut g, |g| !g.occupied(0));
        g.switch(0);
        g.switch(1);
        run_until(&mut g, |g| {
            g.run.trains[0].status == TrainStatus::Delivered || g.run.phase == Phase::Failed
        });
        assert_ne!(g.run.phase, Phase::Failed);
        assert_eq!(g.run.delivered, 1);
        assert_eq!(g.run.loops, 1);
    }
    #[test]
    fn aspect_fit_rejects_letterbox_and_preserves_touch_coordinates() {
        for size in [
            Vec2::new(960., 540.),
            Vec2::new(2000., 900.),
            Vec2::new(1280., 800.),
        ] {
            let (k, offset) = fitted(size);
            assert!(
                pointer(offset + JUNCTIONS[0] * k, size)
                    .unwrap()
                    .distance(JUNCTIONS[0])
                    < 0.001
            );
            if offset.y > 0. {
                assert!(pointer(Vec2::new(1., 0.), size).is_none());
            }
            if offset.x > 0. {
                assert!(pointer(Vec2::ZERO, size).is_none());
            }
        }
    }
    #[test]
    fn portrait_station_labels_stay_visible_and_clear_of_starting_trains() {
        let red = portrait_track_point(Vec2::from(DIRECT[0]));
        let blue = portrait_track_point(Vec2::from(*UPPER.last().unwrap()));
        for viewport in [
            Vec2::new(390., 844.),
            Vec2::new(320., 568.),
            Vec2::new(540., 900.),
            Vec2::new(240., 800.),
        ] {
            let (visible_left, visible_right) = portrait_visible_canvas_x(viewport);
            let [upper, left, right] = portrait_station_label_rects(viewport);
            for rect in [upper, left, right] {
                assert!(rect.min.x >= visible_left);
                assert!(rect.max.x <= visible_right);
            }
            assert!(upper.min.x > red.x + 88.);
            assert!(left.max.x < blue.x - 88.);
            assert!(right.min.x > blue.x + 88.);
            assert!(left.max.x < right.min.x);
        }
    }
}
