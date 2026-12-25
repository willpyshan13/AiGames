//! Animated teaching scenes and feedback shared by the children's games.
use super::*;

pub(super) struct MissionQuestion {
    pub prompt: &'static str,
    pub choices: [&'static str; 3],
    pub correct: usize,
    pub hint: &'static str,
    pub success: &'static str,
}

pub(super) fn mission_final_step(mode: GameMode) -> usize {
    if mode == GameMode::Firefighters { 5 } else { 3 }
}

pub(super) fn fire_route_order(step: usize) -> [usize; 4] {
    if step == 4 {
        [0, 1, 4, 5]
    } else {
        [0, 3, 4, 5]
    }
}

pub(super) fn detective_board_ready(found: u8, placed: u8) -> bool {
    found & 0b111 == 0b111 && placed & 0b111 == 0b111
}

pub(super) fn adjust_farm_level(value: u8, delta: i8) -> u8 {
    ((value as i16) + delta as i16).clamp(0, 2) as u8
}

pub(super) fn farm_conditions_met(light: u8, water: u8, temperature: u8) -> bool {
    light >= 2 && water >= 2 && temperature >= 2
}

pub(super) fn farm_final_ready(
    light: u8,
    water: u8,
    temperature: u8,
    growth: u8,
    co_planted: bool,
) -> bool {
    farm_conditions_met(light, water, temperature) && growth > 0 && co_planted
}

fn fire_tool_icon(parent: &mut ChildSpawnerCommands, rect: [f32; 4], scale: f32, label: &str) {
    let ink = Color::srgb(1., 0.92, 0.68);
    let card_x = rect[0];
    let card_y = rect[1];
    let shape = |parent: &mut ChildSpawnerCommands, x, y, w, h, color| {
        parent.spawn((
            mission_abs([card_x + x, card_y + y, w, h], scale),
            BackgroundColor(color),
            BorderRadius::all(Val::Px((w.min(h) * 0.35) * scale)),
            bevy::ui::FocusPolicy::Pass,
        ));
    };
    match label {
        "云梯" | "救援梯" => {
            shape(parent, 28., 18., 8., 72., ink);
            shape(parent, 67., 18., 8., 72., ink);
            for rung in [28., 43., 58., 73.] {
                shape(parent, 33., rung, 37., 6., ink);
            }
        }
        "救援网" => {
            shape(parent, 27., 20., 54., 4., ink);
            shape(parent, 27., 76., 54., 4., ink);
            shape(parent, 27., 20., 4., 60., ink);
            shape(parent, 77., 20., 4., 60., ink);
            for line in [39., 51., 63.] {
                shape(parent, line, 24., 3., 52., ink);
            }
            for line in [34., 47., 60.] {
                shape(parent, 29., line, 50., 3., ink);
            }
        }
        "救援气球" => {
            parent.spawn((
                mission_abs([card_x + 34., card_y + 18., 42., 48.], scale),
                BackgroundColor(Color::srgb(1., 0.70, 0.34)),
                BorderColor(ink),
                BorderRadius::all(Val::Px(22. * scale)),
                bevy::ui::FocusPolicy::Pass,
            ));
            shape(parent, 53., 66., 4., 23., ink);
            shape(parent, 48., 87., 14., 4., ink);
        }
        "消防水带" => {
            shape(parent, 27., 25., 43., 12., ink);
            shape(parent, 61., 19., 13., 25., ink);
            shape(parent, 73., 25., 14., 12., Color::srgb(0.47, 0.83, 1.));
            shape(parent, 21., 56., 38., 10., Color::srgb(0.47, 0.83, 1.));
            shape(parent, 21., 56., 8., 27., Color::srgb(0.47, 0.83, 1.));
        }
        "急救包" => {
            shape(parent, 31., 23., 48., 54., Color::srgb(0.89, 0.28, 0.24));
            shape(parent, 50., 31., 10., 38., Color::WHITE);
            shape(parent, 36., 45., 38., 10., Color::WHITE);
        }
        "绕开路障" | "东侧通道" | "备用集合点" | "安全区" => {
            shape(parent, 27., 47., 49., 9., ink);
            shape(parent, 61., 34., 9., 35., ink);
            shape(parent, 69., 28., 17., 15., Color::srgb(0.47, 0.83, 1.));
        }
        "撞开路障" | "穿过火场" | "回到火场" | "火场里" => {
            shape(parent, 30., 29., 45., 45., Color::srgb(0.93, 0.64, 0.25));
            shape(parent, 49., 18., 8., 62., ink);
            shape(parent, 22., 45., 62., 8., ink);
        }
        "停车等待" | "屋顶上" | "留在屋顶" | "回到屋顶" => {
            parent.spawn((
                mission_abs([card_x + 28., card_y + 19., 58., 58.], scale),
                BackgroundColor(Color::srgb(0.98, 0.82, 0.40)),
                BorderColor(ink),
                BorderRadius::all(Val::Px(29. * scale)),
                bevy::ui::FocusPolicy::Pass,
            ));
            shape(parent, 54., 30., 5., 22., Color::srgb(0.36, 0.19, 0.10));
            shape(parent, 54., 49., 17., 5., Color::srgb(0.36, 0.19, 0.10));
        }
        _ => {
            parent.spawn((
                mission_abs([card_x + 25., card_y + 18., 60., 68.], scale),
                BackgroundColor(Color::srgb(0.10, 0.58, 0.39)),
                BorderColor(ink),
                BorderRadius::all(Val::Px(30. * scale)),
                bevy::ui::FocusPolicy::Pass,
            ));
            shape(parent, 51., 27., 8., 48., Color::WHITE);
            shape(parent, 31., 47., 48., 8., Color::WHITE);
        }
    }
}

pub(super) fn mission_question(mode: GameMode, step: usize) -> MissionQuestion {
    let stage = if mode == GameMode::Firefighters {
        step.min(5)
    } else {
        step % 4
    };
    let (prompt, choices, hint, success) = match (mode, stage) {
        (GameMode::Firefighters, 0) => (
            "小猫被困在二楼，选工具帮它下来",
            ["云梯", "救援网", "救援气球"],
            "需要能从地面通到窗台的工具。",
            "云梯升起来了，小猫有路下楼啦！",
        ),
        (GameMode::Firefighters, 1) => (
            "小消防员准备灭火，接上哪件工具？",
            ["消防水带", "救援梯", "急救包"],
            "想一想，哪件工具能喷出水？",
            "水流喷出来，火苗变小了！",
        ),
        (GameMode::Firefighters, 2) => (
            "前方有路障，消防车怎么通过？",
            ["绕开路障", "撞开路障", "停车等待"],
            "旁边有空路，安全地从旁边走。",
            "消防车绕开了路障，顺利赶到！",
        ),
        (GameMode::Firefighters, 3) => (
            "小猫获救了，接下来送到哪里？",
            ["安全区", "火场里", "屋顶上"],
            "找有绿色标志、远离火的地方。",
            "小猫平安到达，救援任务完成！",
        ),
        (GameMode::Firefighters, 4) => (
            "小狗也找到啦，哪条路能避开浓烟？",
            ["东侧通道", "穿过火场", "回到屋顶"],
            "观察地图边缘的备用出口，避开有火的格子。",
            "小狗沿安全通道撤离，第二只动物获救！",
        ),
        (GameMode::Firefighters, _) => (
            "主出口被烟挡住了，带大家去哪里？",
            ["备用集合点", "回到火场", "留在屋顶"],
            "沿绿色标记走到远离火场的备用出口。",
            "两只动物都抵达备用安全点，救援完成！",
        ),
        (GameMode::Detective, 0) => (
            "展品不见了，地上什么能告诉我们方向？",
            ["脚印", "糖果", "帽子"],
            "走路会在地上留下它。",
            "放大镜找到了脚印，跟着它走！",
        ),
        (GameMode::Detective, 1) => (
            "线索卡写着“蓝色展厅”，去哪儿找？",
            ["蓝色展厅", "厨房", "花园"],
            "看看场景中蓝色的门。",
            "蓝色展厅打开了，线索就在里面！",
        ),
        (GameMode::Detective, 2) => (
            "展柜旁有一根羽毛，谁来过这里？",
            ["小鸟", "小鱼", "小熊"],
            "它有翅膀，会在天上飞。",
            "小鸟飞来了，它帮我们找到了花瓶！",
        ),
        (GameMode::Detective, _) => (
            "找到了花瓶，放到哪里才合适？",
            ["展柜里", "背包里", "地板上"],
            "展品有自己的展示位置。",
            "花瓶回到展柜，小侦探破案啦！",
        ),
        (GameMode::SpaceFarm, 0) => (
            "小苗想长高，给它什么？",
            ["阳光", "冰块", "石头"],
            "天空中暖暖亮亮的是什么？",
            "阳光照下来，小苗舒展开叶子！",
        ),
        (GameMode::SpaceFarm, 1) => (
            "泥土干干的，用什么照顾小苗？",
            ["浇水", "吹风", "关门"],
            "小苗也会口渴，给泥土喝点水。",
            "小水滴落下来，植物长高了！",
        ),
        (GameMode::SpaceFarm, 2) => (
            "我们的太空番茄成熟后是什么颜色？",
            ["红色", "透明", "灰色"],
            "看看枝头慢慢变红的果实。",
            "番茄变红啦，可以收获了！",
        ),
        _ => (
            "番茄收获了，可以用来做什么？",
            ["制作补给", "扔掉", "藏起来"],
            "宇航员工作后需要吃东西。",
            "收获装进补给箱，太空农场完成！",
        ),
    };
    let mut choices = choices;
    let rotation = (step + 1) % 3;
    choices.rotate_left(rotation);
    MissionQuestion {
        prompt,
        choices,
        correct: (3 - rotation) % 3,
        hint,
        success,
    }
}

#[derive(Component)]
pub(super) struct DropIn {
    base: Vec3,
    age: f32,
    delay: f32,
}
impl DropIn {
    pub(super) fn new(base: Vec3, delay: f32) -> Self {
        Self {
            base,
            age: 0.,
            delay,
        }
    }
}

#[derive(Component)]
pub(super) struct PianoNote;

#[derive(Component)]
pub(super) struct SceneMotion {
    base: Vec2,
    amount: Vec2,
    speed: f32,
    phase: f32,
    falling: bool,
}

impl SceneMotion {
    pub(super) fn bob(base: Vec2) -> Self {
        Self {
            base,
            amount: Vec2::new(0., 2.5),
            speed: 2.8,
            phase: base.x * 0.05,
            falling: false,
        }
    }
}

#[derive(Component)]
pub(super) struct Confetti(usize);

fn shape(
    p: &mut ChildSpawnerCommands,
    rect: [f32; 4],
    color: Color,
    round: f32,
    motion: Option<(Vec2, f32, f32, bool)>,
) {
    let [x, y, w, h] = rect;
    let mut e = p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x),
            top: Val::Px(y),
            width: Val::Px(w),
            height: Val::Px(h),
            ..default()
        },
        BackgroundColor(color),
        BorderRadius::all(Val::Px(round)),
    ));
    if let Some((amount, speed, phase, falling)) = motion {
        e.insert(SceneMotion {
            base: Vec2::new(x, y),
            amount,
            speed,
            phase,
            falling,
        });
    }
}

fn cat(p: &mut ChildSpawnerCommands, x: f32, y: f32, rescued: bool) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x),
            top: Val::Px(y),
            width: Val::Px(48.),
            height: Val::Px(50.),
            ..default()
        },
        SceneMotion {
            base: Vec2::new(x, y),
            amount: Vec2::new(
                if rescued { 8. } else { 0. },
                if rescued { 12. } else { 3. },
            ),
            speed: if rescued { 5. } else { 2. },
            phase: 0.,
            falling: false,
        },
    ))
    .with_children(|p| {
        let fur = Color::srgb(1., 0.72, 0.34);
        shape(p, [5., 10., 38., 34.], fur, 14., None);
        shape(p, [5., 0., 12., 22.], fur, 5., None);
        shape(p, [31., 0., 12., 22.], fur, 5., None);
        for x in [14., 30.] {
            shape(p, [x, 22., 5., 6.], NAVY, 3., None);
        }
        shape(
            p,
            [22., 32., 6., 4.],
            Color::srgb(0.92, 0.32, 0.36),
            3.,
            None,
        );
    });
}

fn mission_scene(p: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let done = s.mission_done;
    let progress = s.mission_step + usize::from(done);
    p.spawn((
        Node {
            width: Val::Px(480.),
            height: Val::Px(222.),
            min_height: Val::Px(222.),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(Color::srgb(0.80, 0.93, 0.97)),
        BorderRadius::all(Val::Px(20.)),
    ))
    .with_children(|p| {
        shape(
            p,
            [0., 188., 480., 34.],
            Color::srgb(0.52, 0.77, 0.57),
            0.,
            None,
        );
        match s.mode {
            GameMode::Firefighters => {
                shape(
                    p,
                    [290., 44., 115., 144.],
                    Color::srgb(0.91, 0.71, 0.53),
                    8.,
                    None,
                );
                shape(
                    p,
                    [315., 70., 52., 50.],
                    Color::srgb(0.31, 0.44, 0.56),
                    6.,
                    None,
                );
                if progress < 2 {
                    for i in 0..5 {
                        shape(
                            p,
                            [298. + i as f32 * 21., 144., 22., 45.],
                            Color::srgb(1., 0.36 + i as f32 * 0.03, 0.14),
                            14.,
                            Some((Vec2::new(2., 10.), 7., i as f32, false)),
                        );
                    }
                }
                if progress >= 1 {
                    for x in [265., 284.] {
                        shape(p, [x, 91., 5., 99.], PAPER, 2., None);
                    }
                    for y in [105., 125., 145., 165.] {
                        shape(p, [265., y, 24., 4.], PAPER, 2., None);
                    }
                }
                p.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(45.),
                        top: Val::Px(143.),
                        ..default()
                    },
                    SceneMotion {
                        base: Vec2::new(if progress >= 3 { 145. } else { 45. }, 143.),
                        amount: Vec2::new(if progress >= 3 { 30. } else { 5. }, 2.),
                        speed: 1.5,
                        phase: 0.,
                        falling: false,
                    },
                ))
                .with_children(|p| {
                    shape(
                        p,
                        [0., 0., 102., 39.],
                        Color::srgb(0.90, 0.26, 0.23),
                        8.,
                        None,
                    );
                    shape(
                        p,
                        [70., -20., 32., 32.],
                        Color::srgb(0.93, 0.36, 0.27),
                        6.,
                        None,
                    );
                    shape(
                        p,
                        [77., -14., 18., 18.],
                        Color::srgb(0.76, 0.93, 0.98),
                        4.,
                        None,
                    );
                    for x in [15., 74.] {
                        shape(p, [x, 28., 24., 24.], NAVY, 12., None);
                    }
                });
                if progress >= 2 {
                    for i in 0..10 {
                        shape(
                            p,
                            [170., 110. + i as f32 * 3., 8., 5.],
                            Color::srgb(0.18, 0.66, 0.96),
                            4.,
                            Some((Vec2::new(160., 24.), 1.7, i as f32 / 10., true)),
                        );
                    }
                }
                cat(
                    p,
                    if progress >= 4 { 420. } else { 317. },
                    if progress >= 4 { 139. } else { 70. },
                    done,
                );
            }
            GameMode::Detective => {
                shape(
                    p,
                    [324., 30., 100., 155.],
                    Color::srgb(0.26, 0.53, 0.86),
                    12.,
                    None,
                );
                shape(
                    p,
                    [345., 50., 58., 110.],
                    Color::srgb(0.57, 0.76, 0.97),
                    6.,
                    None,
                );
                shape(
                    p,
                    [70., 157., 90., 31.],
                    Color::srgb(0.57, 0.40, 0.67),
                    4.,
                    None,
                );
                if progress >= 3 {
                    shape(
                        p,
                        [96., 102., 38., 55.],
                        Color::srgb(0.98, 0.74, 0.28),
                        17.,
                        Some((Vec2::new(0., 6.), 3., 0., false)),
                    );
                    shape(
                        p,
                        [105., 90., 20., 22.],
                        Color::srgb(0.98, 0.74, 0.28),
                        4.,
                        Some((Vec2::new(0., 6.), 3., 0., false)),
                    );
                }
                for i in 0..6 {
                    shape(
                        p,
                        [185. + i as f32 * 22., 158. + (i % 2) as f32 * 9., 11., 18.],
                        Color::srgb(0.48, 0.39, 0.50),
                        7.,
                        Some((Vec2::new(0., 3.), 2., i as f32, false)),
                    );
                }
                p.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(180.),
                        top: Val::Px(86.),
                        ..default()
                    },
                    SceneMotion {
                        base: Vec2::new(180., 86.),
                        amount: Vec2::new(45., 8.),
                        speed: 1.8,
                        phase: 0.,
                        falling: false,
                    },
                ))
                .with_children(|p| {
                    shape(p, [0., 0., 56., 56.], NAVY, 28., None);
                    shape(
                        p,
                        [7., 7., 42., 42.],
                        Color::srgb(0.74, 0.93, 0.97),
                        21.,
                        None,
                    );
                    shape(p, [43., 43., 11., 34.], NAVY, 5., None);
                });
                if progress >= 2 {
                    shape(
                        p,
                        [360., 10., 30., 21.],
                        Color::srgb(0.95, 0.63, 0.24),
                        12.,
                        Some((Vec2::new(32., 8.), 3., 0., false)),
                    );
                }
            }
            _ => {
                shape(
                    p,
                    [355., 22., 54., 54.],
                    Color::srgb(1., 0.80, 0.26),
                    27.,
                    Some((Vec2::new(4., 8.), 1.5, 0., false)),
                );
                shape(
                    p,
                    [145., 172., 170., 29.],
                    Color::srgb(0.58, 0.36, 0.23),
                    12.,
                    None,
                );
                let height = 35. + progress as f32 * 19.;
                shape(
                    p,
                    [224., 172. - height, 9., height],
                    Color::srgb(0.25, 0.57, 0.29),
                    5.,
                    None,
                );
                for i in 0..(progress + 2) {
                    let left = i % 2 == 0;
                    shape(
                        p,
                        [
                            if left { 188. } else { 229. },
                            144. - i as f32 * 17.,
                            38.,
                            17.,
                        ],
                        Color::srgb(0.30, 0.71, 0.37),
                        12.,
                        Some((Vec2::new(3., 3.), 2., i as f32, false)),
                    );
                }
                if progress >= 2 {
                    for i in 0..7 {
                        shape(
                            p,
                            [175. + i as f32 * 17., 26., 6., 12.],
                            Color::srgb(0.20, 0.60, 0.92),
                            4.,
                            Some((Vec2::new(0., 140.), 0.7, i as f32 / 7., true)),
                        );
                    }
                }
                if progress >= 3 {
                    for x in [196., 240.] {
                        shape(
                            p,
                            [x, 113., 26., 28.],
                            Color::srgb(0.94, 0.29, 0.27),
                            14.,
                            Some((Vec2::new(2., 5.), 2.5, x, false)),
                        );
                    }
                }
                if progress >= 4 {
                    shape(
                        p,
                        [355., 150., 64., 38.],
                        Color::srgb(0.90, 0.64, 0.32),
                        7.,
                        Some((Vec2::new(0., 5.), 3., 0., false)),
                    );
                }
            }
        }
        p.spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(14.),
            top: Val::Px(12.),
            ..default()
        })
        .with_children(|p| {
            label(
                p,
                art,
                if done {
                    "做到了！看看发生了什么"
                } else {
                    "观察场景，点下面的工具"
                },
                14.,
                NAVY,
            )
        });
    });
}

const MISSION_ART_W: f32 = 1672.;
const MISSION_ART_H: f32 = 941.;

fn mission_abs(rect: [f32; 4], scale: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(rect[0] * scale),
        top: Val::Px(rect[1] * scale),
        width: Val::Px(rect[2] * scale),
        height: Val::Px(rect[3] * scale),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn mission_phone_landscape_bleed(
    parent: &mut ChildSpawnerCommands,
    image: Handle<Image>,
    width: f32,
    height: f32,
) {
    let scale = (width / MISSION_ART_W).min(height / MISSION_ART_H);
    let gutter = ((width - MISSION_ART_W * scale) * 0.5).max(0.);
    let source_width = (gutter / scale).min(MISSION_ART_W);
    for (left_side, source_left) in [(true, 0.), (false, MISSION_ART_W - source_width)] {
        let mut backdrop = ImageNode::new(image.clone());
        backdrop.image_mode = NodeImageMode::Stretch;
        backdrop.rect = Some(bevy::math::Rect::new(
            source_left,
            0.,
            source_left + source_width,
            MISSION_ART_H,
        ));
        parent.spawn((
            backdrop,
            Node {
                position_type: PositionType::Absolute,
                left: if left_side { Val::Px(0.) } else { Val::Auto },
                right: if left_side { Val::Auto } else { Val::Px(0.) },
                top: Val::Px(0.),
                bottom: Val::Px(0.),
                width: Val::Px(gutter),
                ..default()
            },
            bevy::ui::FocusPolicy::Pass,
        ));
    }
}

fn mission_phone_landscape_source_rect(width: f32, height: f32) -> Option<bevy::math::Rect> {
    if width / height <= 1.9 {
        return None;
    }
    let scale = (width / MISSION_ART_W).min(height / MISSION_ART_H);
    let source_inset = ((width - MISSION_ART_W * scale) * 0.5 / scale).max(0.);
    Some(bevy::math::Rect::new(
        source_inset,
        0.,
        MISSION_ART_W - source_inset,
        MISSION_ART_H,
    ))
}

fn mission_hotspot(parent: &mut ChildSpawnerCommands, action: Action, rect: [f32; 4], scale: f32) {
    parent.spawn((
        Button,
        InvisibleHotspot,
        action,
        mission_abs(rect, scale),
        BackgroundColor(Color::srgba(0., 0., 0., 0.)),
    ));
}

fn portrait_card(
    parent: &mut ChildSpawnerCommands,
    rect: [f32; 4],
    scale: f32,
    fill: Color,
    stroke: Color,
) {
    parent.spawn((
        mission_abs(rect, scale),
        BackgroundColor(fill),
        BorderColor(stroke),
        BorderRadius::all(Val::Px(16. * scale)),
        bevy::ui::FocusPolicy::Pass,
    ));
}

fn portrait_mission_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: &str,
    action: Action,
    rect: [f32; 4],
    scale: f32,
    fill: Color,
) {
    parent.spawn((
        Button,
        action,
        mission_abs(rect, scale),
        BackgroundColor(fill),
        BorderColor(Color::srgb(0.96, 0.84, 0.62)),
        BorderRadius::all(Val::Px(13. * scale)),
    ));
    mission_overlay_label(
        parent,
        art,
        text,
        rect,
        scale,
        18.,
        Color::WHITE,
        Color::srgba(0., 0., 0., 0.45),
    );
}

fn portrait_mission_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    let scale = (width / 540.).min(height / 960.).max(0.1);
    let vertical_fill = (height / (960. * scale)).clamp(1., 1.18);
    let task = mission_question(s.mode, s.mission_step);
    let farm = s.mode == GameMode::SpaceFarm;
    let (background, title, accent) = match s.mode {
        GameMode::Firefighters => (
            art.mission_fire_scene.clone(),
            "小小消防队",
            Color::srgb(0.90, 0.28, 0.15),
        ),
        GameMode::Detective => (
            art.mission_detective_approved.clone(),
            "神秘博物馆侦探",
            Color::srgb(0.55, 0.32, 0.64),
        ),
        GameMode::SpaceFarm => {
            let scene = if farm_conditions_met(s.farm_light, s.farm_water, s.farm_temperature)
                || s.mission_step >= 3
            {
                art.mission_farm_approved.clone()
            } else if s.farm_water > 0 || s.mission_step >= 2 {
                art.mission_farm_growing.clone()
            } else {
                art.mission_farm_seedlings.clone()
            };
            (scene, "太空种植园", Color::srgb(0.10, 0.58, 0.72))
        }
        _ => return,
    };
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
            BackgroundColor(Color::srgb(0.06, 0.10, 0.15)),
        ))
        .with_children(|root| {
            let mut backdrop = ImageNode::new(background.clone());
            backdrop.image_mode = NodeImageMode::Stretch;
            // Fill the full phone canvas with the approved scene art. The
            // centered crop is atmospheric; the framed illustration below
            // remains the source of the prominent interactive scene.
            let crop_width = 941. * (540. / 960.);
            let crop_left = (1672. - crop_width) * 0.5;
            backdrop.rect = Some(bevy::math::Rect::new(
                crop_left,
                0.,
                crop_left + crop_width,
                941.,
            ));
            root.spawn((
                backdrop,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.),
                    right: Val::Px(0.),
                    top: Val::Px(0.),
                    bottom: Val::Px(0.),
                    ..default()
                },
                bevy::ui::FocusPolicy::Pass,
            ));
            if !farm {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        right: Val::Px(0.),
                        top: Val::Px(0.),
                        bottom: Val::Px(0.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.03, 0.07, 0.13, 0.38)),
                    bevy::ui::FocusPolicy::Pass,
                ));
            }
            root.spawn(Node {
                width: Val::Px(540. * scale),
                height: Val::Px(960. * scale),
                flex_shrink: 0.,
                ..default()
            })
            .insert(Transform::from_scale(Vec3::new(1., vertical_fill, 1.)))
            .with_children(|stage| {
                if farm {
                    mission_image(
                        stage,
                        background.clone(),
                        Some([571., 0., 1101., 941.]),
                        [0., 0., 540., 960.],
                        scale,
                    );
                    stage.spawn((
                        mission_abs([0., 0., 540., 960.], scale),
                        BackgroundColor(Color::srgba(0.02, 0.09, 0.17, 0.67)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                }
                portrait_card(
                    stage,
                    if farm {
                        [18., 18., 504., 88.]
                    } else {
                        [10., 10., 520., 64.]
                    },
                    scale,
                    Color::srgba(0.04, 0.10, 0.17, 0.92),
                    accent,
                );
                mission_overlay_label(
                    stage,
                    art,
                    title,
                    if farm {
                        [42., 28., 150., 40.]
                    } else {
                        [22., 16., 330., 31.]
                    },
                    scale,
                    if farm { 30. } else { 23. },
                    Color::WHITE,
                    Color::srgba(0., 0., 0., 0.5),
                );
                let status = match s.mode {
                    GameMode::Firefighters => format!(
                        "任务 {}/6 · 救出 {}/2",
                        s.mission_step + 1,
                        if s.mission_step >= 5 {
                            2
                        } else if s.mission_step >= 3 {
                            1
                        } else {
                            0
                        }
                    ),
                    GameMode::Detective => {
                        format!("展厅调查 · 案件 {}/4", (s.mission_step + 1).min(4))
                    }
                    _ => "温室 · 培育任务".to_owned(),
                };
                mission_overlay_label(
                    stage,
                    art,
                    &status,
                    if farm {
                        [42., 70., 158., 28.]
                    } else {
                        [22., 43., 330., 24.]
                    },
                    scale,
                    if farm { 16. } else { 13. },
                    Color::srgb(0.92, 0.91, 0.84),
                    Color::srgba(0., 0., 0., 0.5),
                );
                portrait_mission_button(
                    stage,
                    art,
                    "返回",
                    Action::Library,
                    if farm {
                        [430., 38., 73., 49.]
                    } else {
                        [433., 20., 92., 42.]
                    },
                    scale,
                    accent,
                );
                // Let the approved illustration occupy the upper half of the phone instead of
                // shrinking a wide game board into a small centered strip.
                let scene = match s.mode {
                    GameMode::Detective => [18., 116., 504., 252.],
                    GameMode::SpaceFarm => [18., 118., 504., 218.],
                    _ => [10., 82., 520., 332.],
                };
                if farm {
                    // Crop the wide scene to fit the reference opening without stretching it.
                    let mut image = ImageNode::new(background);
                    image.image_mode = NodeImageMode::Stretch;
                    image.rect = Some(bevy::math::Rect::new(0., 75., 1672., 798.));
                    stage.spawn((
                        image,
                        mission_abs(scene, scale),
                        BorderRadius::all(Val::Px(18. * scale)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                } else {
                    mission_image(stage, background, None, scene, scale);
                    portrait_card(
                        stage,
                        scene,
                        scale,
                        Color::srgba(0.04, 0.10, 0.15, 0.28),
                        Color::srgba(1., 1., 1., 0.58),
                    );
                }

                match s.mode {
                    GameMode::Firefighters => {
                        let route_active = s.mission_step >= 4;
                        let question_panel = if route_active {
                            [10., 428., 520., 116.]
                        } else {
                            [10., 428., 520., 194.]
                        };
                        let route_panel_y = 550.;
                        let route_panel = [10., route_panel_y, 520., 220.];
                        let tool_panel = if route_active {
                            [10., 782., 520., 153.]
                        } else {
                            [10., 660., 520., 240.]
                        };
                        portrait_card(
                            stage,
                            question_panel,
                            scale,
                            Color::srgba(0.08, 0.15, 0.19, 0.92),
                            Color::srgb(1., 0.69, 0.30),
                        );
                        mission_overlay_label(
                            stage,
                            art,
                            if s.mission_done {
                                "安全撤离完成！动物已全部救出"
                            } else {
                                &task.prompt
                            },
                            [24., 441., 492., 57.],
                            scale,
                            19.,
                            Color::WHITE,
                            Color::srgba(0., 0., 0., 0.3),
                        );
                        mission_overlay_label(
                            stage,
                            art,
                            &format!(
                                "安全路线进度 {}/4 · 救出动物 {}/2",
                                if s.mission_done {
                                    4
                                } else {
                                    s.fire_route_progress
                                },
                                if s.mission_step >= 5 {
                                    2
                                } else if s.mission_step >= 3 {
                                    1
                                } else {
                                    0
                                }
                            ),
                            [24., 495., 492., 29.],
                            scale,
                            14.,
                            Color::srgb(1., 0.84, 0.48),
                            Color::srgba(0., 0., 0., 0.3),
                        );
                        if s.mission_step < 4 && !s.mission_done {
                            for (i, choice) in task.choices.iter().enumerate() {
                                portrait_mission_button(
                                    stage,
                                    art,
                                    choice,
                                    Action::MissionChoice(i),
                                    [18. + i as f32 * 170., 541., 162., 42.],
                                    scale,
                                    if s.mission_wrong == Some(i) {
                                        Color::srgb(0.68, 0.17, 0.16)
                                    } else {
                                        accent
                                    },
                                );
                            }
                        }
                        if !s.mission_feedback.is_empty() {
                            mission_overlay_label(
                                stage,
                                art,
                                &s.mission_feedback,
                                [24., if route_active { 520. } else { 584. }, 492., 30.],
                                scale,
                                12.,
                                Color::srgb(1., 0.87, 0.61),
                                Color::srgba(0., 0., 0., 0.45),
                            );
                        }
                        if route_active {
                            portrait_card(
                                stage,
                                route_panel,
                                scale,
                                Color::srgba(0.04, 0.12, 0.16, 0.93),
                                Color::srgb(0.42, 0.76, 0.72),
                            );
                            mission_overlay_label(
                                stage,
                                art,
                                "安全撤离路线",
                                [22., route_panel_y + 4., 496., 24.],
                                scale,
                                13.,
                                Color::WHITE,
                                Color::srgba(0., 0., 0., 0.3),
                            );
                            let names = ["起点", "北路", "火点", "南路", "脚印", "集合"];
                            let order = fire_route_order(s.mission_step);
                            for cell in 0..6 {
                                let rect = [
                                    18. + (cell % 3) as f32 * 170.,
                                    route_panel_y + 38. + (cell / 3) as f32 * 82.,
                                    162.,
                                    72.,
                                ];
                                let hazard = if s.mission_step == 5 {
                                    cell == 1 || cell == 2
                                } else {
                                    cell == 2 || cell == 3
                                };
                                let visited = order[..s.fire_route_progress.min(4)].contains(&cell);
                                let fill = if visited {
                                    Color::srgb(0.10, 0.57, 0.34)
                                } else if hazard {
                                    Color::srgb(0.65, 0.20, 0.15)
                                } else {
                                    Color::srgb(0.14, 0.42, 0.52)
                                };
                                if !s.mission_done {
                                    portrait_mission_button(
                                        stage,
                                        art,
                                        names[cell],
                                        Action::FireRoute(cell),
                                        rect,
                                        scale,
                                        fill,
                                    );
                                } else {
                                    portrait_card(stage, rect, scale, fill, Color::WHITE);
                                    mission_overlay_label(
                                        stage,
                                        art,
                                        names[cell],
                                        rect,
                                        scale,
                                        17.,
                                        Color::WHITE,
                                        Color::srgba(0., 0., 0., 0.25),
                                    );
                                }
                            }
                        }
                        portrait_card(
                            stage,
                            tool_panel,
                            scale,
                            Color::srgba(0.04, 0.12, 0.16, 0.93),
                            Color::srgb(0.76, 0.91, 0.86),
                        );
                        mission_overlay_label(
                            stage,
                            art,
                            "救援工具",
                            [22., tool_panel[1] + 6., 150., 24.],
                            scale,
                            14.,
                            Color::WHITE,
                            Color::srgba(0., 0., 0., 0.3),
                        );
                        for (i, name) in ["梯", "水", "网", "气", "急救"].iter().enumerate() {
                            portrait_card(
                                stage,
                                [
                                    16. + i as f32 * 102.,
                                    if route_active { 808. } else { 695. },
                                    96.,
                                    if route_active { 112. } else { 135. },
                                ],
                                scale,
                                [
                                    Color::srgb(0.91, 0.39, 0.22),
                                    Color::srgb(0.13, 0.60, 0.77),
                                    Color::srgb(0.16, 0.56, 0.41),
                                    Color::srgb(0.92, 0.66, 0.20),
                                    Color::srgb(0.70, 0.23, 0.18),
                                ][i],
                                Color::WHITE,
                            );
                            mission_overlay_label(
                                stage,
                                art,
                                name,
                                [
                                    16. + i as f32 * 102.,
                                    if route_active { 814. } else { 700. },
                                    96.,
                                    if route_active { 46. } else { 50. },
                                ],
                                scale,
                                23.,
                                Color::WHITE,
                                Color::srgba(0., 0., 0., 0.3),
                            );
                            mission_overlay_label(
                                stage,
                                art,
                                ["云梯", "水带", "救援网", "气球", "急救包"][i],
                                [
                                    16. + i as f32 * 102.,
                                    if route_active { 866. } else { 750. },
                                    96.,
                                    28.,
                                ],
                                scale,
                                12.,
                                Color::WHITE,
                                Color::srgba(0., 0., 0., 0.3),
                            );
                        }
                    }
                    GameMode::Detective => {
                        let gold = Color::srgb(0.88, 0.71, 0.43);
                        portrait_card(
                            stage,
                            [18., 386., 504., 190.],
                            scale,
                            Color::srgba(0.14, 0.09, 0.18, 0.93),
                            gold,
                        );
                        mission_overlay_label(
                            stage,
                            art,
                            "已发现线索",
                            [40., 400., 96., 30.],
                            scale,
                            16.,
                            gold,
                            Color::srgba(0., 0., 0., 0.3),
                        );
                        for (slot, (i, glyph, name)) in
                            [(0, "足", "脚印"), (2, "羽", "羽毛"), (1, "册", "展厅记录")]
                                .into_iter()
                                .enumerate()
                        {
                            let found = s.detective_clues & (1 << i) != 0 || s.mission_step > i;
                            let attached = s.detective_board_placed & (1 << i) != 0;
                            let selected = s.detective_selected_clue == Some(i);
                            let label = if found { name } else { "待发现" };
                            let x = 58. + slot as f32 * 147.;
                            let rect = [x, 438., 126., 111.];
                            let mut card = mission_abs(rect, scale);
                            card.border = UiRect::all(Val::Px(1.5 * scale));
                            stage.spawn((
                                card,
                                BackgroundColor(if selected {
                                    Color::srgb(0.58, 0.36, 0.56)
                                } else if attached {
                                    Color::srgb(0.48, 0.31, 0.49)
                                } else {
                                    Color::srgb(0.25, 0.17, 0.23)
                                }),
                                BorderColor(if selected {
                                    gold
                                } else {
                                    Color::srgb(0.59, 0.43, 0.58)
                                }),
                                BorderRadius::all(Val::Px(16. * scale)),
                                bevy::ui::FocusPolicy::Pass,
                            ));
                            if s.mission_step == 3 && found && !s.mission_done {
                                mission_hotspot(stage, Action::DetectiveEvidence(i), rect, scale);
                            }
                            if found {
                                mission_overlay_label(
                                    stage,
                                    art,
                                    glyph,
                                    [x, 452., 126., 49.],
                                    scale,
                                    27.,
                                    Color::WHITE,
                                    Color::NONE,
                                );
                            }
                            mission_overlay_label(
                                stage,
                                art,
                                if attached && s.detective_links[i] != u8::MAX {
                                    ["夜游客", "管理员", "修复师"][s.detective_links[i] as usize]
                                } else {
                                    label
                                },
                                [x, if found { 506. } else { 475. }, 126., 32.],
                                scale,
                                16.,
                                Color::srgb(1., 0.93, 0.83),
                                Color::srgba(0., 0., 0., 0.3),
                            );
                        }
                        portrait_card(
                            stage,
                            [10., 592., 520., 129.],
                            scale,
                            Color::srgba(0.14, 0.09, 0.18, 0.92),
                            Color::srgb(0.91, 0.72, 0.47),
                        );
                        if s.mission_step == 3 && !s.mission_done {
                            mission_overlay_label(
                                stage,
                                art,
                                "选择线索后，再选择对应人物",
                                [24., 584., 492., 28.],
                                scale,
                                14.,
                                gold,
                                Color::srgba(0., 0., 0., 0.3),
                            );
                            for (i, suspect) in ["夜游客", "管理员", "修复师"].iter().enumerate()
                            {
                                let rect = [20. + i as f32 * 170., 620., 160., 38.];
                                portrait_mission_button(
                                    stage,
                                    art,
                                    suspect,
                                    Action::DetectiveSuspect(i),
                                    rect,
                                    scale,
                                    Color::srgb(0.47, 0.31, 0.49),
                                );
                            }
                        }
                        if s.mission_step < 3 {
                            mission_overlay_label(
                                stage,
                                art,
                                task.prompt,
                                [22., 602., 496., 47.],
                                scale,
                                17.,
                                Color::WHITE,
                                Color::srgba(0., 0., 0., 0.3),
                            );
                        }
                        if s.mission_step < 3 {
                            for (i, choice) in task.choices.iter().enumerate() {
                                portrait_mission_button(
                                    stage,
                                    art,
                                    choice,
                                    Action::MissionChoice(i),
                                    [18. + i as f32 * 170., 660., 162., 48.],
                                    scale,
                                    accent,
                                );
                            }
                        } else {
                            mission_overlay_label(
                                stage,
                                art,
                                &format!("线索板关联 {}/3", s.detective_board_placed.count_ones()),
                                [22., 660., 496., 42.],
                                scale,
                                18.,
                                Color::srgb(1., 0.84, 0.48),
                                Color::srgba(0., 0., 0., 0.3),
                            );
                        }
                        portrait_card(
                            stage,
                            [10., 735., 520., 108.],
                            scale,
                            Color::srgba(0.14, 0.09, 0.18, 0.93),
                            Color::srgb(0.76, 0.58, 0.39),
                        );
                        mission_overlay_label(
                            stage,
                            art,
                            "调查记录 · 线索与关联状态",
                            [22., 740., 496., 24.],
                            scale,
                            14.,
                            Color::srgb(1., 0.91, 0.76),
                            Color::srgba(0., 0., 0., 0.3),
                        );
                        let records_open = s.mission_feedback.starts_with("调查记录：");
                        if records_open {
                            for (i, fact) in [
                                "脚印吻合夜游客鞋底花纹",
                                "展柜记录有管理员签名",
                                "修复师检查时发现小鸟羽毛",
                            ]
                            .iter()
                            .enumerate()
                            {
                                if s.detective_clues & (1 << i) != 0 {
                                    mission_overlay_label(
                                        stage,
                                        art,
                                        fact,
                                        [26., 765. + i as f32 * 22., 488., 22.],
                                        scale,
                                        11.,
                                        Color::srgb(1., 0.91, 0.76),
                                        Color::srgba(0., 0., 0., 0.25),
                                    );
                                }
                            }
                        } else {
                            for (i, clue) in ["脚印", "展厅记录", "羽毛"].iter().enumerate()
                            {
                                let found = s.detective_clues & (1 << i) != 0;
                                let attached = s.detective_board_placed & (1 << i) != 0;
                                let status = if attached {
                                    "已关联"
                                } else if found || s.mission_step > i {
                                    "已发现"
                                } else {
                                    "待发现"
                                };
                                mission_overlay_label(
                                    stage,
                                    art,
                                    &format!("{} · {}", clue, status),
                                    [18. + i as f32 * 170., 770., 162., 52.],
                                    scale,
                                    13.,
                                    if found || s.mission_step > i {
                                        Color::WHITE
                                    } else {
                                        Color::srgb(0.77, 0.70, 0.65)
                                    },
                                    Color::srgba(0., 0., 0., 0.35),
                                );
                            }
                        }
                        if !s.mission_done {
                            if s.mission_step == 3 {
                                portrait_mission_button(
                                    stage,
                                    art,
                                    "核对线索",
                                    Action::DetectiveCheck,
                                    [14., 858., 158., 46.],
                                    scale,
                                    accent,
                                );
                                portrait_mission_button(
                                    stage,
                                    art,
                                    "查看记录",
                                    Action::DetectiveRecords,
                                    [191., 858., 158., 46.],
                                    scale,
                                    accent,
                                );
                                portrait_mission_button(
                                    stage,
                                    art,
                                    "提交推理",
                                    Action::MissionChoice(task.correct),
                                    [368., 858., 158., 46.],
                                    scale,
                                    Color::srgb(0.70, 0.42, 0.16),
                                );
                            } else {
                                portrait_mission_button(
                                    stage,
                                    art,
                                    "给我提示",
                                    Action::MissionHint,
                                    [100., 858., 158., 46.],
                                    scale,
                                    accent,
                                );
                                portrait_mission_button(
                                    stage,
                                    art,
                                    "查看记录",
                                    Action::DetectiveRecords,
                                    [282., 858., 158., 46.],
                                    scale,
                                    accent,
                                );
                            }
                            mission_overlay_label(
                                stage,
                                art,
                                if records_open {
                                    "调查记录已展开，请查看上方三条事实。"
                                } else {
                                    &s.mission_feedback
                                },
                                [20., 912., 500., 32.],
                                scale,
                                14.,
                                Color::srgb(1., 0.91, 0.73),
                                Color::srgba(0., 0., 0., 0.5),
                            );
                        }
                    }
                    GameMode::SpaceFarm => {
                        mission_overlay_label(
                            stage,
                            art,
                            "三块种植床 · 苗生长阶段",
                            [32., 347., 280., 33.],
                            scale,
                            19.,
                            Color::WHITE,
                            Color::srgba(0., 0., 0., 0.3),
                        );
                        let crop_names = ["番茄床", "草莓床", "生菜床"];
                        for (i, crop_name) in crop_names.iter().enumerate() {
                            let y = 390. + i as f32 * 137.;
                            let selected = s.farm_selected_bed == i;
                            let bed_growth = s.farm_beds[i][3].min(2);
                            let stage_label = if i == 2 && !s.farm_secondary_crop {
                                "待播种".to_owned()
                            } else {
                                format!("生长 {}/3", bed_growth + 1)
                            };
                            stage.spawn((
                                Button,
                                Action::FarmSelectBed(i),
                                mission_abs([18., y, 504., 120.], scale),
                                BackgroundColor(if selected {
                                    Color::srgba(0.06, 0.35, 0.43, 0.96)
                                } else {
                                    Color::srgba(0.04, 0.20, 0.29, 0.94)
                                }),
                                BorderColor(if selected {
                                    Color::srgb(0.98, 0.82, 0.43)
                                } else {
                                    Color::srgb(0.27, 0.77, 0.83)
                                }),
                                BorderRadius::all(Val::Px(18. * scale)),
                            ));
                            portrait_card(
                                stage,
                                [31., y + 14., 112., 92.],
                                scale,
                                if selected {
                                    Color::srgb(0.07, 0.43, 0.51)
                                } else {
                                    Color::srgb(0.04, 0.28, 0.36)
                                },
                                Color::srgb(0.40, 0.85, 0.83),
                            );
                            mission_overlay_label(
                                stage,
                                art,
                                "苗",
                                [37., y + 18., 100., 42.],
                                scale,
                                29.,
                                Color::WHITE,
                                Color::srgba(0., 0., 0., 0.3),
                            );
                            mission_overlay_label(
                                stage,
                                art,
                                crop_name,
                                [35., y + 67., 104., 26.],
                                scale,
                                14.,
                                Color::srgb(0.91, 0.98, 0.92),
                                Color::srgba(0., 0., 0., 0.3),
                            );
                            mission_overlay_label(
                                stage,
                                art,
                                &format!(
                                    "水分 {}%   ·   光照 {}%",
                                    s.farm_beds[i][0], s.farm_beds[i][2]
                                ),
                                [157., y + 16., 330., 25.],
                                scale,
                                15.,
                                Color::srgb(0.92, 0.97, 0.95),
                                Color::srgba(0., 0., 0., 0.25),
                            );
                            mission_overlay_label(
                                stage,
                                art,
                                &format!("温度 {}°C   ·   {}", s.farm_beds[i][1], stage_label),
                                [157., y + 47., 330., 25.],
                                scale,
                                15.,
                                Color::srgb(0.92, 0.97, 0.95),
                                Color::srgba(0., 0., 0., 0.25),
                            );
                            portrait_card(
                                stage,
                                [157., y + 82., 330., 14.],
                                scale,
                                Color::srgb(0.94, 0.97, 0.91),
                                Color::srgba(1., 1., 1., 0.5),
                            );
                            let progress = if i == 2 && !s.farm_secondary_crop {
                                0.
                            } else {
                                (bed_growth + 1) as f32 / 3.
                            };
                            portrait_card(
                                stage,
                                [157., y + 82., 330. * progress, 14.],
                                scale,
                                Color::srgb(0.20, 0.79, 0.73),
                                Color::srgba(0., 0., 0., 0.),
                            );
                        }
                        if !s.mission_done {
                            portrait_card(
                                stage,
                                [18., 816., 504., 126.],
                                scale,
                                Color::srgba(0.03, 0.12, 0.17, 0.94),
                                Color::srgb(0.38, 0.86, 0.85),
                            );
                            mission_overlay_label(
                                stage,
                                art,
                                &format!("调节目标：{}", crop_names[s.farm_selected_bed.min(2)]),
                                [31., 824., 478., 30.],
                                scale,
                                16.,
                                Color::WHITE,
                                Color::srgba(0., 0., 0., 0.3),
                            );
                        }
                        if s.mission_step < 2 && !s.mission_done {
                            for (i, choice) in task.choices.iter().enumerate() {
                                portrait_mission_button(
                                    stage,
                                    art,
                                    choice,
                                    Action::MissionChoice(i),
                                    [31. + i as f32 * 163., 857., 152., 66.],
                                    scale,
                                    accent,
                                );
                            }
                        } else if !s.mission_done {
                            let controls = [
                                (
                                    "补水",
                                    Action::FarmAdjust(1, 1),
                                    Color::srgb(0.09, 0.39, 0.51),
                                ),
                                (
                                    "补光",
                                    Action::FarmAdjust(0, 1),
                                    Color::srgb(0.08, 0.43, 0.50),
                                ),
                                (
                                    "控温",
                                    Action::FarmAdjust(2, 1),
                                    Color::srgb(0.08, 0.47, 0.51),
                                ),
                                (
                                    if !s.farm_secondary_crop {
                                        "播种"
                                    } else if s.farm_beds[0][3] >= 2 {
                                        "完成"
                                    } else {
                                        "已种"
                                    },
                                    Action::FarmPlantCrop,
                                    Color::srgb(0.07, 0.52, 0.51),
                                ),
                            ];
                            for (i, (text, action, fill)) in controls.into_iter().enumerate() {
                                portrait_mission_button(
                                    stage,
                                    art,
                                    text,
                                    action,
                                    [30. + i as f32 * 125., 857., 110., 66.],
                                    scale,
                                    fill,
                                );
                            }
                        }
                    }
                    _ => {}
                }
                if s.mission_done && s.mode == GameMode::Firefighters {
                    portrait_mission_button(
                        stage,
                        art,
                        if s.mission_step == 5 {
                            "再玩一次"
                        } else {
                            "继续救援 →"
                        },
                        Action::MissionNext,
                        [156., 506., 230., 34.],
                        scale,
                        accent,
                    );
                } else if s.mission_done {
                    portrait_card(
                        stage,
                        [38., 808., 464., 104.],
                        scale,
                        Color::srgba(0.05, 0.12, 0.17, 0.96),
                        accent,
                    );
                    mission_overlay_label(
                        stage,
                        art,
                        task.success,
                        [52., 817., 436., 42.],
                        scale,
                        17.,
                        Color::WHITE,
                        Color::srgba(0., 0., 0., 0.4),
                    );
                    portrait_mission_button(
                        stage,
                        art,
                        if (s.mode == GameMode::Firefighters && s.mission_step == 5)
                            || (s.mode != GameMode::Firefighters && s.mission_step == 3)
                        {
                            "再玩一次"
                        } else {
                            "继续 →"
                        },
                        Action::MissionNext,
                        [130., 861., 280., 40.],
                        scale,
                        accent,
                    );
                } else if s.mission_wrong.is_some() && s.mode != GameMode::Firefighters {
                    mission_overlay_label(
                        stage,
                        art,
                        &s.mission_feedback,
                        if farm {
                            [20., 786., 500., 30.]
                        } else {
                            [20., 888., 500., 35.]
                        },
                        scale,
                        14.,
                        Color::srgb(1., 0.88, 0.58),
                        Color::srgba(0., 0., 0., 0.5),
                    );
                }
            });
        });
}

fn mission_image(
    parent: &mut ChildSpawnerCommands,
    image: Handle<Image>,
    source: Option<[f32; 4]>,
    rect: [f32; 4],
    scale: f32,
) {
    let mut node = ImageNode::new(image);
    node.image_mode = NodeImageMode::Stretch;
    if let Some([left, top, right, bottom]) = source {
        node.rect = Some(bevy::math::Rect::new(left, top, right, bottom));
    }
    parent.spawn((node, mission_abs(rect, scale), bevy::ui::FocusPolicy::Pass));
}

fn mission_overlay_label(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: &str,
    rect: [f32; 4],
    scale: f32,
    font_size: f32,
    color: Color,
    shadow: Color,
) {
    parent
        .spawn((mission_abs(rect, scale), bevy::ui::FocusPolicy::Pass))
        .with_children(|slot| {
            slot.spawn((
                Text::new(text),
                TextFont {
                    font: art.font.clone(),
                    font_size: font_size * scale,
                    ..default()
                },
                TextColor(color),
                TextLayout::new_with_justify(JustifyText::Center),
                TextShadow {
                    offset: Vec2::splat(2. * scale),
                    color: shadow,
                },
                bevy::ui::FocusPolicy::Pass,
            ));
        });
}

fn mission_success_headline(mode: GameMode, step: usize) -> &'static str {
    match (mode, step) {
        (GameMode::Firefighters, 0) => "答对了！云梯升起来了",
        (GameMode::Firefighters, 1) => "答对了！水管接好了",
        (GameMode::Firefighters, 2) => "答对了！安全绕开路障",
        (GameMode::Firefighters, 3) => "答对了！小猫安全到达",
        (GameMode::Firefighters, 4) => "答对了！小狗沿通道撤离",
        (GameMode::Firefighters, _) => "答对了！两只动物抵达备用点",
        (GameMode::Detective, 0) => "答对了！找到脚印了",
        (GameMode::Detective, 1) => "答对了！蓝色展厅打开了",
        (GameMode::Detective, 2) => "答对了！小鸟留下羽毛",
        (GameMode::Detective, _) => "答对了！花瓶回到展柜",
        (GameMode::SpaceFarm, 0) => "答对了！阳光照到小苗",
        (GameMode::SpaceFarm, 1) => "答对了！小苗喝到水",
        (GameMode::SpaceFarm, 2) => "答对了！番茄变红了",
        _ => "答对了！补给制作完成",
    }
}

fn firefighters_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    scale: f32,
    width: f32,
    height: f32,
) {
    let task = mission_question(GameMode::Firefighters, s.mission_step);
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
            BackgroundColor(Color::srgb(0.12, 0.17, 0.20)),
        ))
        .with_children(|root| {
            if width / height > 1.9 {
                mission_phone_landscape_bleed(root, art.mission_fire_scene.clone(), width, height);
            }
            root.spawn(Node {
                width: Val::Px(MISSION_ART_W * scale),
                height: Val::Px(MISSION_ART_H * scale),
                flex_shrink: 0.,
                ..default()
            })
            .with_children(|stage| {
                let mut background = ImageNode::new(art.mission_fire_scene.clone());
                background.image_mode = NodeImageMode::Stretch;
                background.rect = mission_phone_landscape_source_rect(width, height);
                stage.spawn((
                    background,
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    bevy::ui::FocusPolicy::Pass,
                ));

                // Compact header and incident card keep the scene visible while
                // making the current objective and rescue progress explicit.
                stage.spawn((
                    mission_abs([20., 18., 480., 72.], scale),
                    BackgroundColor(Color::srgba(0.31, 0.08, 0.06, 0.92)),
                    BorderColor(Color::srgb(1., 0.72, 0.28)),
                    BorderRadius::all(Val::Px(22. * scale)),
                ));
                mission_overlay_label(
                    stage,
                    art,
                    "小小消防队",
                    [40., 22., 300., 62.],
                    scale,
                    36.,
                    Color::WHITE,
                    Color::srgba(0.25, 0.03, 0.02, 0.8),
                );
                mission_overlay_label(
                    stage,
                    art,
                    &format!("任务 {}/6", s.mission_step + 1),
                    [330., 26., 150., 52.],
                    scale,
                    24.,
                    Color::srgb(1., 0.87, 0.51),
                    Color::srgba(0.25, 0.03, 0.02, 0.8),
                );
                mission_hotspot(stage, Action::Library, [1470., 18., 82., 66.], scale);
                stage.spawn((
                    mission_abs([1470., 18., 82., 66.], scale),
                    BackgroundColor(Color::srgba(0.16, 0.26, 0.30, 0.92)),
                    BorderColor(Color::srgb(0.88, 0.95, 0.93)),
                    BorderRadius::all(Val::Px(18. * scale)),
                    bevy::ui::FocusPolicy::Pass,
                ));
                mission_overlay_label(
                    stage,
                    art,
                    "‹",
                    [1470., 18., 82., 66.],
                    scale,
                    38.,
                    Color::WHITE,
                    Color::srgba(0., 0., 0., 0.4),
                );
                mission_hotspot(stage, Action::Help, [1570., 18., 82., 66.], scale);
                stage.spawn((
                    mission_abs([1570., 18., 82., 66.], scale),
                    BackgroundColor(Color::srgba(0.16, 0.26, 0.30, 0.92)),
                    BorderColor(Color::srgb(0.88, 0.95, 0.93)),
                    BorderRadius::all(Val::Px(18. * scale)),
                    bevy::ui::FocusPolicy::Pass,
                ));
                mission_overlay_label(
                    stage,
                    art,
                    "?",
                    [1570., 18., 82., 66.],
                    scale,
                    30.,
                    Color::WHITE,
                    Color::srgba(0., 0., 0., 0.4),
                );

                stage.spawn((
                    mission_abs([22., 112., 392., 218.], scale),
                    BackgroundColor(Color::srgba(0.99, 0.94, 0.80, 0.94)),
                    BorderColor(Color::srgb(0.76, 0.25, 0.13)),
                    BorderRadius::all(Val::Px(20. * scale)),
                ));
                mission_overlay_label(
                    stage,
                    art,
                    &task.prompt,
                    [42., 126., 352., 86.],
                    scale,
                    24.,
                    Color::srgb(0.29, 0.12, 0.08),
                    Color::srgba(1., 1., 1., 0.45),
                );
                let rescued = if s.mission_step >= 5 {
                    2
                } else if s.mission_step >= 3 {
                    1
                } else {
                    0
                };
                mission_overlay_label(
                    stage,
                    art,
                    &format!(
                        "救出动物 {}/2    ·    安全路线 {} / 4",
                        rescued, s.fire_route_progress
                    ),
                    [42., 215., 352., 42.],
                    scale,
                    18.,
                    Color::srgb(0.15, 0.36, 0.30),
                    Color::srgba(1., 1., 1., 0.45),
                );
                mission_hotspot(stage, Action::MissionHint, [270., 265., 128., 48.], scale);
                stage.spawn((
                    mission_abs([270., 265., 128., 48.], scale),
                    BackgroundColor(Color::srgb(0.96, 0.66, 0.18)),
                    BorderRadius::all(Val::Px(14. * scale)),
                    bevy::ui::FocusPolicy::Pass,
                ));
                mission_overlay_label(
                    stage,
                    art,
                    "给我提示",
                    [270., 265., 128., 48.],
                    scale,
                    18.,
                    Color::WHITE,
                    Color::srgba(0.28, 0.10, 0.02, 0.5),
                );

                if s.mission_step >= 4 && !s.mission_done {
                    mission_overlay_label(
                        stage,
                        art,
                        &format!("点安全路格，绕开红色火点 · {}/4", s.fire_route_progress),
                        [700., 490., 480., 42.],
                        scale,
                        20.,
                        Color::WHITE,
                        Color::srgba(0.02, 0.12, 0.17, 0.8),
                    );
                    let positions = [
                        [738., 548., 92., 58.],
                        [842., 548., 92., 58.],
                        [946., 548., 92., 58.],
                        [738., 616., 92., 58.],
                        [842., 616., 92., 58.],
                        [946., 616., 92., 58.],
                    ];
                    let order = fire_route_order(s.mission_step);
                    let names = ["起点", "北路", "火点", "南路", "脚印", "集合"];
                    for cell in 0..6 {
                        let visited = order[..s.fire_route_progress.min(4)].contains(&cell);
                        let hazard = if s.mission_step == 4 {
                            cell == 2 || cell == 3
                        } else {
                            cell == 1 || cell == 2
                        };
                        let rect = positions[cell];
                        stage.spawn((
                            Button,
                            Action::FireRoute(cell),
                            mission_abs(rect, scale),
                            BackgroundColor(if visited {
                                Color::srgb(0.10, 0.60, 0.36)
                            } else if hazard {
                                Color::srgb(0.76, 0.20, 0.13)
                            } else {
                                Color::srgba(0.92, 0.98, 0.91, 0.94)
                            }),
                            BorderColor(if visited {
                                Color::srgb(0.97, 0.83, 0.35)
                            } else {
                                Color::WHITE
                            }),
                            BorderRadius::all(Val::Px(14. * scale)),
                        ));
                        mission_overlay_label(
                            stage,
                            art,
                            names[cell],
                            rect,
                            scale,
                            17.,
                            if hazard || visited {
                                Color::WHITE
                            } else {
                                Color::srgb(0.15, 0.28, 0.24)
                            },
                            Color::srgba(0., 0., 0., 0.3),
                        );
                    }
                }

                if !s.mission_feedback.is_empty() && !s.mission_done {
                    let feedback_rect = if s.mission_step >= 4 {
                        [1080., 690., 548., 60.]
                    } else {
                        [430., 690., 790., 60.]
                    };
                    stage.spawn((
                        mission_abs(feedback_rect, scale),
                        BackgroundColor(Color::srgba(0.10, 0.23, 0.25, 0.94)),
                        BorderColor(Color::srgb(0.53, 0.86, 0.76)),
                        BorderRadius::all(Val::Px(18. * scale)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                    mission_overlay_label(
                        stage,
                        art,
                        &s.mission_feedback,
                        [
                            feedback_rect[0] + 12.,
                            feedback_rect[1] + 7.,
                            feedback_rect[2] - 24.,
                            feedback_rect[3] - 14.,
                        ],
                        scale,
                        18.,
                        Color::WHITE,
                        Color::srgba(0., 0., 0., 0.45),
                    );
                }

                if s.mission_done {
                    stage.spawn((
                        mission_abs([1058., 151., 554., 257.], scale),
                        BackgroundColor(Color::srgba(0.97, 0.96, 0.85, 0.96)),
                        BorderColor(Color::srgb(0.15, 0.63, 0.39)),
                        BorderRadius::all(Val::Px(26. * scale)),
                    ));
                    mission_overlay_label(
                        stage,
                        art,
                        mission_success_headline(s.mode, s.mission_step),
                        [1082., 178., 506., 78.],
                        scale,
                        28.,
                        Color::srgb(0.10, 0.40, 0.25),
                        Color::WHITE,
                    );
                    mission_overlay_label(
                        stage,
                        art,
                        &s.mission_feedback,
                        [1082., 256., 506., 58.],
                        scale,
                        19.,
                        Color::srgb(0.25, 0.30, 0.25),
                        Color::WHITE,
                    );
                    mission_hotspot(stage, Action::MissionNext, [1174., 330., 320., 58.], scale);
                    stage.spawn((
                        mission_abs([1174., 330., 320., 58.], scale),
                        BackgroundColor(Color::srgb(0.10, 0.63, 0.35)),
                        BorderRadius::all(Val::Px(18. * scale)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                    mission_overlay_label(
                        stage,
                        art,
                        if s.mission_step == 5 {
                            "再出一次任务"
                        } else {
                            "继续救援 →"
                        },
                        [1174., 330., 320., 58.],
                        scale,
                        22.,
                        Color::WHITE,
                        Color::srgba(0., 0., 0., 0.35),
                    );
                } else {
                    // Bottom rescue-tool dock: each large card is the actual
                    // selectable action, with a clear tool glyph and name.
                    stage.spawn((
                        mission_abs([22., 768., 1628., 150.], scale),
                        BackgroundColor(Color::srgba(0.15, 0.20, 0.22, 0.94)),
                        BorderColor(Color::srgb(0.94, 0.69, 0.35)),
                        BorderRadius::all(Val::Px(24. * scale)),
                    ));
                    mission_overlay_label(
                        stage,
                        art,
                        "选择救援工具 / 安全方案",
                        [40., 778., 328., 38.],
                        scale,
                        18.,
                        Color::srgb(1., 0.85, 0.53),
                        Color::srgba(0., 0., 0., 0.3),
                    );
                    for i in 0..3 {
                        let rect = [392. + i as f32 * 412., 783., 390., 116.];
                        stage.spawn((
                            Button,
                            Action::MissionChoice(i),
                            mission_abs(rect, scale),
                            BackgroundColor(if s.mission_wrong == Some(i) {
                                Color::srgb(0.62, 0.17, 0.13)
                            } else if i == 0 {
                                Color::srgb(0.11, 0.51, 0.77)
                            } else if i == 1 {
                                Color::srgb(0.10, 0.52, 0.36)
                            } else {
                                Color::srgb(0.86, 0.43, 0.13)
                            }),
                            BorderColor(Color::srgb(1., 0.88, 0.60)),
                            BorderRadius::all(Val::Px(19. * scale)),
                        ));
                        fire_tool_icon(stage, rect, scale, task.choices[i]);
                        mission_overlay_label(
                            stage,
                            art,
                            task.choices[i],
                            [rect[0] + 92., rect[1] + 5., rect[2] - 104., rect[3] - 10.],
                            scale,
                            22.,
                            Color::WHITE,
                            Color::srgba(0., 0., 0., 0.4),
                        );
                    }
                }
            });
        });
}

pub(super) fn mission_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    logical_width: f32,
    logical_height: f32,
) {
    if logical_height > logical_width {
        portrait_mission_ui(commands, s, art, logical_width, logical_height);
        return;
    }
    let scale = (logical_width / MISSION_ART_W)
        .min(logical_height / MISSION_ART_H)
        .max(0.1);
    if s.mode == GameMode::Firefighters {
        firefighters_ui(commands, s, art, scale, logical_width, logical_height);
        return;
    }
    if s.mode == GameMode::Detective {
        detective_ui(commands, s, art, scale, logical_width, logical_height);
        return;
    }
    if s.mode == GameMode::SpaceFarm {
        farm_ui(commands, s, art, logical_width, logical_height);
        return;
    }
    let (artwork, choice_rects, hint_rect) = match s.mode {
        GameMode::Detective => (
            if s.mission_step == 0 {
                &art.mission_detective_approved
            } else {
                &art.mission_detective_steps[s.mission_step - 1]
            },
            [
                [99., 741., 458., 150.],
                [601., 741., 465., 150.],
                [1103., 741., 474., 150.],
            ],
            [1185., 531., 355., 99.],
        ),
        GameMode::SpaceFarm => (
            if s.mission_step == 0 {
                &art.mission_farm_approved
            } else {
                &art.mission_farm_steps[s.mission_step - 1]
            },
            [
                [83., 732., 475., 157.],
                [603., 732., 466., 157.],
                [1105., 732., 490., 157.],
            ],
            [1203., 526., 333., 102.],
        ),
        _ => unreachable!(),
    };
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
            BackgroundColor(Color::srgb(0.06, 0.09, 0.16)),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Px(MISSION_ART_W * scale),
                height: Val::Px(MISSION_ART_H * scale),
                flex_shrink: 0.,
                ..default()
            })
            .with_children(|stage| {
                let mut background = ImageNode::new(artwork.clone());
                background.image_mode = NodeImageMode::Stretch;
                stage.spawn((
                    background,
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    bevy::ui::FocusPolicy::Pass,
                ));

                mission_hotspot(stage, Action::Help, [1530., 14., 140., 120.], scale);
                if s.mission_done {
                    let index = mission_index(s.mode).unwrap();
                    let (
                        banner_source,
                        button_source,
                        banner_rect,
                        button_rect,
                        title_rect,
                        button_text_rect,
                        title_color,
                    ) = match s.mode {
                        GameMode::Firefighters => (
                            [330., 0., 1340., 410.],
                            [430., 570., 1240., 941.],
                            [506., 18., 660., 268.],
                            [597., 690., 478., 219.],
                            [560., 145., 552., 86.],
                            [625., 745., 422., 92.],
                            Color::srgb(0.42, 0.09, 0.05),
                        ),
                        GameMode::Detective => (
                            [170., 0., 1500., 490.],
                            [255., 545., 1410., 941.],
                            [472., 14., 728., 268.],
                            [566., 704., 540., 188.],
                            [528., 143., 616., 89.],
                            [624., 737., 424., 112.],
                            Color::srgb(0.30, 0.10, 0.08),
                        ),
                        GameMode::SpaceFarm => (
                            [270., 0., 1410., 410.],
                            [390., 555., 1280., 941.],
                            [506., 18., 660., 268.],
                            [592., 690., 488., 218.],
                            [560., 145., 552., 86.],
                            [625., 745., 422., 92.],
                            Color::srgb(0.05, 0.16, 0.42),
                        ),
                        _ => unreachable!(),
                    };
                    let overlay = art.mission_success_overlays[index].clone();
                    mission_image(
                        stage,
                        overlay.clone(),
                        Some(banner_source),
                        banner_rect,
                        scale,
                    );
                    mission_image(stage, overlay, Some(button_source), button_rect, scale);
                    mission_overlay_label(
                        stage,
                        art,
                        mission_success_headline(s.mode, s.mission_step),
                        title_rect,
                        scale,
                        40.,
                        title_color,
                        Color::srgba(1., 0.85, 0.54, 0.95),
                    );
                    let progress_line = match s.mode {
                        GameMode::Firefighters => Some(format!(
                            "救援进度：{} / 2 只动物 · {}",
                            if s.mission_step >= 5 {
                                2
                            } else if s.mission_step >= 3 {
                                1
                            } else {
                                0
                            },
                            if s.mission_step >= 5 {
                                "备用出口已确认"
                            } else {
                                "继续清理路线"
                            }
                        )),
                        GameMode::Detective => {
                            Some(format!("证据整理：{}/3 条", s.detective_clues.count_ones()))
                        }
                        GameMode::SpaceFarm => Some(format!(
                            "温室记录：光照 {} · 水分 {} · 生长 {} · {}",
                            s.farm_light,
                            s.farm_water,
                            s.farm_growth,
                            if s.farm_secondary_crop {
                                "番茄 + 生菜"
                            } else {
                                "番茄"
                            }
                        )),
                        _ => None,
                    };
                    if let Some(status) = progress_line {
                        mission_overlay_label(
                            stage,
                            art,
                            &status,
                            [552., 238., 572., 46.],
                            scale,
                            22.,
                            Color::srgb(0.22, 0.27, 0.28),
                            Color::srgba(1., 0.85, 0.54, 0.95),
                        );
                    }
                    mission_overlay_label(
                        stage,
                        art,
                        if (s.mode == GameMode::Firefighters && s.mission_step == 5)
                            || (s.mode != GameMode::Firefighters && s.mission_step == 3)
                        {
                            "再玩一次"
                        } else {
                            "下一步 →"
                        },
                        button_text_rect,
                        scale,
                        47.,
                        Color::WHITE,
                        Color::srgba(0.25, 0.06, 0.02, 0.90),
                    );
                    mission_hotspot(stage, Action::MissionNext, button_rect, scale);
                } else {
                    for (i, rect) in choice_rects.into_iter().enumerate() {
                        mission_hotspot(stage, Action::MissionChoice(i), rect, scale);
                        if s.mission_wrong == Some(i) {
                            stage.spawn((
                                Node {
                                    border: UiRect::all(Val::Px(5. * scale)),
                                    ..mission_abs(rect, scale)
                                },
                                BorderColor(Color::srgb(1., 0.27, 0.18)),
                                BorderRadius::all(Val::Px(20. * scale)),
                                bevy::ui::FocusPolicy::Pass,
                            ));
                        }
                    }
                    if s.mode == GameMode::Firefighters && s.mission_step >= 4 {
                        let order = fire_route_order(s.mission_step);
                        mission_overlay_label(
                            stage,
                            art,
                            &format!("撤离路线  {}/4  ·  绕开红色火点", s.fire_route_progress),
                            [682., 457., 392., 44.],
                            scale,
                            22.,
                            Color::srgb(0.16, 0.34, 0.35),
                            Color::srgba(0.95, 0.98, 0.91, 0.95),
                        );
                        let positions = [
                            [820., 510., 82., 58.],
                            [914., 510., 82., 58.],
                            [1008., 510., 82., 58.],
                            [820., 579., 82., 58.],
                            [914., 579., 82., 58.],
                            [1008., 579., 82., 58.],
                        ];
                        let names = ["起点", "北路", "火点", "南路", "脚印", "集合"];
                        for cell in 0..6 {
                            let visited = order[..s.fire_route_progress.min(4)].contains(&cell);
                            let hazard = if s.mission_step == 4 {
                                cell == 2 || cell == 3
                            } else {
                                cell == 1 || cell == 2
                            };
                            let fill = if visited {
                                Color::srgb(0.15, 0.66, 0.72)
                            } else if hazard {
                                Color::srgb(0.72, 0.19, 0.15)
                            } else {
                                Color::srgb(0.92, 0.97, 0.87)
                            };
                            stage
                                .spawn((
                                    Button,
                                    Action::FireRoute(cell),
                                    mission_abs(positions[cell], scale),
                                    BackgroundColor(fill),
                                    BorderColor(Color::srgb(0.77, 0.94, 0.91)),
                                    BorderRadius::all(Val::Px(14. * scale)),
                                ))
                                .with_children(|tile| {
                                    label(
                                        tile,
                                        art,
                                        names[cell],
                                        18. * scale,
                                        if hazard || visited {
                                            Color::WHITE
                                        } else {
                                            Color::srgb(0.17, 0.31, 0.31)
                                        },
                                    );
                                });
                        }
                    }
                    if s.mode == GameMode::Detective && s.mission_step == 3 {
                        mission_overlay_label(
                            stage,
                            art,
                            &format!(
                                "证物关联板  {}/3  ·  点卡片钉上或移除",
                                s.detective_board_placed.count_ones()
                            ),
                            [252., 564., 704., 44.],
                            scale,
                            21.,
                            Color::srgb(0.29, 0.20, 0.37),
                            Color::srgba(0.99, 0.93, 0.76, 0.94),
                        );
                        let cards = [
                            [270., 620., 194., 66.],
                            [482., 620., 194., 66.],
                            [694., 620., 194., 66.],
                        ];
                        for link in 0..2 {
                            let connected = s.detective_board_placed & (1 << link) != 0
                                && s.detective_board_placed & (1 << (link + 1)) != 0;
                            if connected {
                                stage.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px((cards[link][0] + cards[link][2]) * scale),
                                        top: Val::Px((cards[link][1] + 31.) * scale),
                                        width: Val::Px(18. * scale),
                                        height: Val::Px(4. * scale),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.98, 0.72, 0.24)),
                                    bevy::ui::FocusPolicy::Pass,
                                ));
                            }
                        }
                        let names = ["脚印 · 现场", "展厅 · 记录", "羽毛 · 来客"];
                        for evidence in 0..3 {
                            let attached = s.detective_board_placed & (1 << evidence) != 0;
                            stage
                                .spawn((
                                    Button,
                                    Action::DetectiveEvidence(evidence),
                                    mission_abs(cards[evidence], scale),
                                    BackgroundColor(if attached {
                                        Color::srgb(0.57, 0.37, 0.14)
                                    } else {
                                        Color::srgb(0.95, 0.86, 0.67)
                                    }),
                                    BorderColor(if attached {
                                        Color::srgb(1., 0.77, 0.31)
                                    } else {
                                        Color::srgb(0.70, 0.53, 0.30)
                                    }),
                                    BorderRadius::all(Val::Px(13. * scale)),
                                ))
                                .with_children(|card| {
                                    label(
                                        card,
                                        art,
                                        if attached {
                                            format!("📌 {}", names[evidence])
                                        } else {
                                            format!("＋ {}", names[evidence])
                                        },
                                        17. * scale,
                                        if attached {
                                            Color::WHITE
                                        } else {
                                            Color::srgb(0.32, 0.24, 0.15)
                                        },
                                    );
                                });
                        }
                    }
                    if s.mode == GameMode::SpaceFarm && s.mission_step >= 2 {
                        let panel_rect = [238., 584., 824., 124.];
                        stage.spawn((
                            mission_abs(panel_rect, scale),
                            BackgroundColor(Color::srgba(0.08, 0.22, 0.29, 0.91)),
                            BorderColor(Color::srgb(0.48, 0.87, 0.79)),
                            BorderRadius::all(Val::Px(18. * scale)),
                            bevy::ui::FocusPolicy::Pass,
                        ));
                        mission_overlay_label(
                            stage,
                            art,
                            "温室环境 · 每项单独调整",
                            [258., 590., 780., 30.],
                            scale,
                            19.,
                            Color::srgb(0.91, 0.98, 0.90),
                            Color::srgba(0.08, 0.22, 0.29, 0.0),
                        );
                        for (variable, label_text, value, y) in [
                            (0, "光照", s.farm_light, 625.),
                            (1, "水分", s.farm_water, 666.),
                        ] {
                            mission_overlay_label(
                                stage,
                                art,
                                label_text,
                                [270., y, 92., 34.],
                                scale,
                                18.,
                                Color::srgb(0.91, 0.98, 0.90),
                                Color::srgba(0.08, 0.22, 0.29, 0.0),
                            );
                            for delta in [-1, 1] {
                                let rect = if delta < 0 {
                                    [366., y, 44., 34.]
                                } else {
                                    [636., y, 44., 34.]
                                };
                                stage
                                    .spawn((
                                        Button,
                                        Action::FarmAdjust(variable, delta),
                                        mission_abs(rect, scale),
                                        BackgroundColor(Color::srgb(0.20, 0.63, 0.61)),
                                        BorderRadius::all(Val::Px(9. * scale)),
                                    ))
                                    .with_children(|button| {
                                        label(
                                            button,
                                            art,
                                            if delta < 0 { "−" } else { "+" },
                                            22. * scale,
                                            Color::WHITE,
                                        );
                                    });
                            }
                            for level in 0..2 {
                                let active = value > level;
                                stage.spawn((
                                    mission_abs(
                                        [426. + level as f32 * 92., y + 7., 78., 20.],
                                        scale,
                                    ),
                                    BackgroundColor(if active {
                                        Color::srgb(0.48, 0.88, 0.56)
                                    } else {
                                        Color::srgba(0.88, 0.94, 0.83, 0.28)
                                    }),
                                    BorderRadius::all(Val::Px(7. * scale)),
                                    bevy::ui::FocusPolicy::Pass,
                                ));
                            }
                            mission_overlay_label(
                                stage,
                                art,
                                &format!("{value} / 2"),
                                [692., y, 100., 34.],
                                scale,
                                17.,
                                Color::srgb(0.91, 0.98, 0.90),
                                Color::srgba(0.08, 0.22, 0.29, 0.0),
                            );
                        }
                        if s.mission_step == 3 {
                            stage
                                .spawn((
                                    Button,
                                    Action::FarmPlantCrop,
                                    mission_abs([806., 620., 242., 76.], scale),
                                    BackgroundColor(if s.farm_secondary_crop {
                                        Color::srgb(0.18, 0.53, 0.35)
                                    } else {
                                        Color::srgb(0.93, 0.78, 0.35)
                                    }),
                                    BorderColor(Color::srgb(0.67, 0.91, 0.66)),
                                    BorderRadius::all(Val::Px(13. * scale)),
                                ))
                                .with_children(|button| {
                                    button
                                        .spawn(Node {
                                            width: Val::Percent(100.),
                                            height: Val::Percent(100.),
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            column_gap: Val::Px(7. * scale),
                                            ..row()
                                        })
                                        .with_children(|line| {
                                            line.spawn((
                                                Node {
                                                    width: Val::Px(58. * scale),
                                                    height: Val::Px(58. * scale),
                                                    ..default()
                                                },
                                                ImageNode::new(art.farm_lettuce_icon.clone()),
                                            ));
                                            label(
                                                line,
                                                art,
                                                if s.farm_secondary_crop {
                                                    "番茄 + 生菜\n并种中"
                                                } else {
                                                    "种下生菜\n和番茄并种"
                                                },
                                                16. * scale,
                                                Color::WHITE,
                                            );
                                        });
                                });
                        }
                    }
                    mission_hotspot(stage, Action::MissionHint, hint_rect, scale);
                }
                if !s.mission_done && !s.mission_feedback.is_empty() {
                    stage.spawn((
                        mission_abs([684., 31., 485., 85.], scale),
                        BackgroundColor(Color::srgba(0.10, 0.10, 0.20, 0.90)),
                        BorderRadius::all(Val::Px(22. * scale)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                    stage
                        .spawn((
                            mission_abs([699., 41., 455., 65.], scale),
                            bevy::ui::FocusPolicy::Pass,
                        ))
                        .with_children(|p| {
                            label(p, art, &s.mission_feedback, 25. * scale, Color::WHITE);
                        });
                }
            });
        });
}

fn farm_panel(
    parent: &mut ChildSpawnerCommands,
    rect: [f32; 4],
    scale: f32,
    fill: Color,
    stroke: Color,
) {
    parent.spawn((
        mission_abs(rect, scale),
        BackgroundColor(fill),
        BorderColor(stroke),
        BorderRadius::all(Val::Px(20. * scale)),
        bevy::ui::FocusPolicy::Pass,
    ));
}

fn farm_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    action: Action,
    text: &str,
    rect: [f32; 4],
    scale: f32,
    fill: Color,
    text_color: Color,
    font_size: f32,
) {
    parent
        .spawn((
            Button,
            action,
            mission_abs(rect, scale),
            BackgroundColor(fill),
            BorderColor(Color::srgba(0.76, 0.94, 0.94, 0.92)),
            BorderRadius::all(Val::Px(15. * scale)),
        ))
        .with_children(|button| {
            label(button, art, text, font_size * scale, text_color);
        });
}

fn farm_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    logical_width: f32,
    logical_height: f32,
) {
    let scale = (logical_width / MISSION_ART_W)
        .min(logical_height / MISSION_ART_H)
        .max(0.1);
    let task = mission_question(GameMode::SpaceFarm, s.mission_step);
    let mature = farm_conditions_met(s.farm_light, s.farm_water, s.farm_temperature);
    let scene = if mature || s.mission_step >= 3 {
        art.mission_farm_approved.clone()
    } else if s.farm_water > 0 || s.mission_step >= 2 {
        art.mission_farm_growing.clone()
    } else {
        art.mission_farm_seedlings.clone()
    };
    let levels = [s.farm_light, s.farm_water, s.farm_temperature];
    let level_names = ["光照", "水分", "温度"];
    let level_colors = [
        Color::srgb(0.99, 0.75, 0.25),
        Color::srgb(0.24, 0.77, 0.87),
        Color::srgb(0.61, 0.82, 0.94),
    ];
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
            BackgroundColor(Color::srgb(0.04, 0.12, 0.19)),
        ))
        .with_children(|root| {
            if logical_width / logical_height > 1.9 {
                mission_phone_landscape_bleed(root, scene.clone(), logical_width, logical_height);
            }
            root.spawn(Node {
                width: Val::Px(MISSION_ART_W * scale),
                height: Val::Px(MISSION_ART_H * scale),
                flex_shrink: 0.,
                ..default()
            })
            .with_children(|stage| {
                let mut background = ImageNode::new(scene);
                background.image_mode = NodeImageMode::Stretch;
                background.rect =
                    mission_phone_landscape_source_rect(logical_width, logical_height);
                stage.spawn((
                    background,
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    bevy::ui::FocusPolicy::Pass,
                ));

                // The header and task list follow the confirmed farm layout;
                // all labels are rendered live so progress never freezes in art.
                farm_panel(
                    stage,
                    [22., 16., 342., 84.],
                    scale,
                    Color::srgba(0.04, 0.18, 0.26, 0.88),
                    Color::srgb(0.45, 0.86, 0.91),
                );
                mission_overlay_label(
                    stage,
                    art,
                    "太空种植园",
                    [38., 24., 245., 42.],
                    scale,
                    30.,
                    Color::srgb(0.94, 0.99, 0.98),
                    Color::srgba(0., 0.06, 0.11, 0.75),
                );
                mission_overlay_label(
                    stage,
                    art,
                    "星际温室 · 植物生长实验",
                    [42., 65., 260., 24.],
                    scale,
                    14.,
                    Color::srgb(0.62, 0.91, 0.88),
                    Color::srgba(0., 0.06, 0.11, 0.7),
                );
                farm_panel(
                    stage,
                    [650., 22., 272., 62.],
                    scale,
                    Color::srgba(0.05, 0.20, 0.28, 0.84),
                    Color::srgb(0.47, 0.87, 0.87),
                );
                mission_overlay_label(
                    stage,
                    art,
                    &format!("任务  {}/4", s.mission_step + 1),
                    [663., 31., 244., 42.],
                    scale,
                    24.,
                    Color::WHITE,
                    Color::srgba(0., 0.05, 0.10, 0.7),
                );
                farm_button(
                    stage,
                    art,
                    Action::Help,
                    "暂停",
                    [1490., 20., 78., 58.],
                    scale,
                    Color::srgb(0.94, 0.63, 0.24),
                    Color::srgb(0.20, 0.20, 0.23),
                    19.,
                );
                farm_button(
                    stage,
                    art,
                    Action::Library,
                    "游戏库",
                    [1578., 20., 80., 58.],
                    scale,
                    Color::srgb(0.06, 0.35, 0.47),
                    Color::WHITE,
                    16.,
                );

                farm_panel(
                    stage,
                    [22., 126., 264., 264.],
                    scale,
                    Color::srgba(0.04, 0.18, 0.26, 0.90),
                    Color::srgb(0.49, 0.86, 0.82),
                );
                mission_overlay_label(
                    stage,
                    art,
                    "种植目标",
                    [38., 138., 232., 34.],
                    scale,
                    21.,
                    Color::srgb(0.97, 0.91, 0.68),
                    Color::srgba(0., 0.04, 0.08, 0.7),
                );
                let objectives = ["照亮温室", "补足水分", "观察番茄成熟", "并种并制作补给"];
                for (index, objective) in objectives.iter().enumerate() {
                    let done =
                        index < s.mission_step || (s.mission_done && index == s.mission_step);
                    let y = 183. + index as f32 * 43.;
                    farm_panel(
                        stage,
                        [36., y, 236., 36.],
                        scale,
                        if index == s.mission_step && !s.mission_done {
                            Color::srgba(0.16, 0.48, 0.52, 0.92)
                        } else {
                            Color::srgba(0.10, 0.28, 0.34, 0.83)
                        },
                        if index == s.mission_step && !s.mission_done {
                            Color::srgb(0.81, 0.93, 0.71)
                        } else {
                            Color::srgba(0.54, 0.76, 0.75, 0.45)
                        },
                    );
                    mission_overlay_label(
                        stage,
                        art,
                        &format!("{}  {}", if done { "✓" } else { "○" }, objective),
                        [42., y + 3., 224., 30.],
                        scale,
                        15.,
                        if done {
                            Color::srgb(0.72, 0.94, 0.68)
                        } else {
                            Color::srgb(0.94, 0.97, 0.91)
                        },
                        Color::srgba(0., 0.05, 0.08, 0.65),
                    );
                }
                farm_button(
                    stage,
                    art,
                    Action::MissionHint,
                    "观察提示",
                    [48., 405., 216., 54.],
                    scale,
                    Color::srgb(0.87, 0.67, 0.25),
                    Color::srgb(0.18, 0.20, 0.19),
                    17.,
                );

                // Live greenhouse instruments replace the static meters shown
                // in the approved image. Their bars track each independent value.
                farm_panel(
                    stage,
                    [1402., 190., 248., 428.],
                    scale,
                    Color::srgba(0.04, 0.18, 0.25, 0.92),
                    Color::srgb(0.52, 0.88, 0.88),
                );
                mission_overlay_label(
                    stage,
                    art,
                    "温室环境",
                    [1418., 202., 215., 36.],
                    scale,
                    22.,
                    Color::srgb(0.97, 0.91, 0.68),
                    Color::srgba(0., 0.05, 0.1, 0.7),
                );
                for index in 0..3 {
                    let y = 254. + index as f32 * 72.;
                    mission_overlay_label(
                        stage,
                        art,
                        &format!("{}  {} / 2", level_names[index], levels[index]),
                        [1420., y, 212., 26.],
                        scale,
                        16.,
                        Color::WHITE,
                        Color::srgba(0., 0.05, 0.1, 0.65),
                    );
                    stage.spawn((
                        mission_abs([1424., y + 31., 202., 13.], scale),
                        BackgroundColor(Color::srgba(0.82, 0.94, 0.94, 0.22)),
                        BorderRadius::all(Val::Px(7. * scale)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                    stage.spawn((
                        mission_abs(
                            [1424., y + 31., 202. * levels[index].min(2) as f32 / 2., 13.],
                            scale,
                        ),
                        BackgroundColor(level_colors[index]),
                        BorderRadius::all(Val::Px(7. * scale)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                }
                if s.mission_step >= 2 && !s.mission_done {
                    for index in 0..3 {
                        let y = 482. + index as f32 * 42.;
                        mission_overlay_label(
                            stage,
                            art,
                            level_names[index],
                            [1415., y, 66., 34.],
                            scale,
                            14.,
                            Color::srgb(0.87, 0.96, 0.93),
                            Color::srgba(0., 0.05, 0.08, 0.6),
                        );
                        farm_button(
                            stage,
                            art,
                            Action::FarmAdjust(index, -1),
                            "−",
                            [1486., y, 46., 34.],
                            scale,
                            Color::srgb(0.10, 0.51, 0.61),
                            Color::WHITE,
                            20.,
                        );
                        farm_button(
                            stage,
                            art,
                            Action::FarmAdjust(index, 1),
                            "+",
                            [1540., y, 46., 34.],
                            scale,
                            Color::srgb(0.10, 0.51, 0.61),
                            Color::WHITE,
                            20.,
                        );
                    }
                }

                // Three planted beds are already visible in the background;
                // the selector marks the active crop and the live growth stage.
                let bed_rects = [
                    [392., 542., 250., 42.],
                    [704., 542., 250., 42.],
                    [1014., 542., 250., 42.],
                ];
                for (index, name) in ["番茄床", "草莓床", "生菜床"].iter().enumerate() {
                    farm_button(
                        stage,
                        art,
                        Action::FarmSelectBed(index),
                        &format!(
                            "{} · 水{} 光{} 温{}",
                            name,
                            s.farm_beds[index][0],
                            s.farm_beds[index][2],
                            s.farm_beds[index][1]
                        ),
                        bed_rects[index],
                        scale,
                        if index == s.farm_selected_bed {
                            Color::srgb(0.10, 0.38, 0.46)
                        } else if index == 0 && s.farm_growth > 0 {
                            Color::srgb(0.98, 0.74, 0.27)
                        } else if index == 2 && s.farm_secondary_crop {
                            Color::srgb(0.57, 0.89, 0.55)
                        } else {
                            Color::srgba(0.80, 0.92, 0.89, 0.52)
                        },
                        Color::WHITE,
                        14.,
                    );
                }
                if s.mission_step == 3 && !s.mission_done {
                    farm_button(
                        stage,
                        art,
                        Action::FarmPlantCrop,
                        if s.farm_secondary_crop {
                            "✓ 已并种生菜"
                        } else {
                            "＋ 种下生菜苗"
                        },
                        [1090., 604., 290., 62.],
                        scale,
                        if s.farm_secondary_crop {
                            Color::srgb(0.17, 0.53, 0.33)
                        } else {
                            Color::srgb(0.85, 0.66, 0.20)
                        },
                        Color::WHITE,
                        17.,
                    );
                }

                if !s.mission_feedback.is_empty() && !s.mission_done {
                    farm_panel(
                        stage,
                        [360., 694., 944., 56.],
                        scale,
                        Color::srgba(0.04, 0.17, 0.23, 0.90),
                        Color::srgba(0.56, 0.86, 0.86, 0.75),
                    );
                    mission_overlay_label(
                        stage,
                        art,
                        &s.mission_feedback,
                        [376., 703., 912., 38.],
                        scale,
                        18.,
                        Color::WHITE,
                        Color::srgba(0., 0.03, 0.06, 0.65),
                    );
                }
                farm_panel(
                    stage,
                    [256., 776., 1154., 144.],
                    scale,
                    Color::srgba(0.04, 0.17, 0.24, 0.91),
                    Color::srgb(0.53, 0.85, 0.84),
                );
                mission_overlay_label(
                    stage,
                    art,
                    if s.mission_done {
                        "温室日志已记录"
                    } else {
                        "选择下一步操作"
                    },
                    [276., 784., 1112., 28.],
                    scale,
                    16.,
                    Color::srgb(0.96, 0.90, 0.69),
                    Color::srgba(0., 0.04, 0.08, 0.65),
                );

                if s.mission_done {
                    farm_panel(
                        stage,
                        [518., 328., 636., 264.],
                        scale,
                        Color::srgba(0.03, 0.14, 0.20, 0.95),
                        Color::srgb(0.91, 0.76, 0.37),
                    );
                    mission_overlay_label(
                        stage,
                        art,
                        mission_success_headline(GameMode::SpaceFarm, s.mission_step),
                        [544., 354., 584., 58.],
                        scale,
                        31.,
                        Color::srgb(0.99, 0.92, 0.68),
                        Color::srgba(0., 0.02, 0.04, 0.8),
                    );
                    mission_overlay_label(
                        stage,
                        art,
                        &format!(
                            "光照 {}  ·  水分 {}  ·  温度 {}  ·  生长 {}",
                            s.farm_light, s.farm_water, s.farm_temperature, s.farm_growth
                        ),
                        [548., 425., 576., 42.],
                        scale,
                        19.,
                        Color::srgb(0.82, 0.94, 0.93),
                        Color::srgba(0., 0.02, 0.04, 0.8),
                    );
                    farm_button(
                        stage,
                        art,
                        Action::MissionNext,
                        if s.mission_step == mission_final_step(GameMode::SpaceFarm) {
                            "再做一次实验"
                        } else {
                            "继续种植 →"
                        },
                        [650., 486., 372., 72.],
                        scale,
                        Color::srgb(0.92, 0.63, 0.22),
                        Color::WHITE,
                        21.,
                    );
                } else {
                    for i in 0..3 {
                        let x = 278. + i as f32 * 375.;
                        let fill = if s.mission_wrong == Some(i) {
                            Color::srgb(0.67, 0.22, 0.18)
                        } else {
                            [
                                Color::srgb(0.11, 0.45, 0.68),
                                Color::srgb(0.12, 0.52, 0.39),
                                Color::srgb(0.81, 0.49, 0.18),
                            ][i]
                        };
                        farm_button(
                            stage,
                            art,
                            Action::MissionChoice(i),
                            task.choices[i],
                            [x, 825., 350., 76.],
                            scale,
                            fill,
                            Color::WHITE,
                            22.,
                        );
                    }
                }
            });
        });
}

fn detective_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    scale: f32,
    width: f32,
    height: f32,
) {
    let artwork = art.mission_detective_approved.clone();
    let task = mission_question(GameMode::Detective, s.mission_step);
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
            BackgroundColor(Color::srgb(0.12, 0.08, 0.17)),
        ))
        .with_children(|root| {
            if width / height > 1.9 {
                mission_phone_landscape_bleed(root, artwork.clone(), width, height);
            }
            root.spawn(Node {
                width: Val::Px(MISSION_ART_W * scale),
                height: Val::Px(MISSION_ART_H * scale),
                flex_shrink: 0.,
                ..default()
            })
            .with_children(|stage| {
                let mut background = ImageNode::new(artwork);
                background.image_mode = NodeImageMode::Stretch;
                background.rect = mission_phone_landscape_source_rect(width, height);
                stage.spawn((
                    background,
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    bevy::ui::FocusPolicy::Pass,
                ));

                stage.spawn((
                    mission_abs([26., 22., 482., 78.], scale),
                    BackgroundColor(Color::srgba(0.20, 0.12, 0.28, 0.94)),
                    BorderColor(Color::srgb(0.82, 0.64, 0.38)),
                    BorderRadius::all(Val::Px(20. * scale)),
                    bevy::ui::FocusPolicy::Pass,
                ));
                mission_overlay_label(
                    stage,
                    art,
                    "神秘博物馆侦探",
                    [42., 31., 450., 56.],
                    scale,
                    34.,
                    Color::srgb(1., 0.91, 0.76),
                    Color::srgba(0., 0., 0., 0.68),
                );
                stage.spawn((
                    mission_abs([570., 27., 402., 60.], scale),
                    BackgroundColor(Color::srgba(0.22, 0.13, 0.29, 0.90)),
                    BorderColor(Color::srgb(0.79, 0.61, 0.39)),
                    BorderRadius::all(Val::Px(18. * scale)),
                    bevy::ui::FocusPolicy::Pass,
                ));
                mission_overlay_label(
                    stage,
                    art,
                    &format!("案件进度  {}/4", (s.mission_step + 1).min(4)),
                    [587., 34., 368., 44.],
                    scale,
                    24.,
                    Color::srgb(1., 0.91, 0.72),
                    Color::srgba(0., 0., 0., 0.62),
                );

                let back = [1450., 21., 78., 66.];
                let help = [1542., 21., 92., 66.];
                for (rect, action, label_text) in
                    [(back, Action::Library, "‹"), (help, Action::Help, "?")]
                {
                    stage.spawn((
                        mission_abs(rect, scale),
                        BackgroundColor(Color::srgba(0.22, 0.13, 0.29, 0.92)),
                        BorderColor(Color::srgb(0.82, 0.64, 0.38)),
                        BorderRadius::all(Val::Px(18. * scale)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                    mission_overlay_label(
                        stage,
                        art,
                        label_text,
                        rect,
                        scale,
                        32.,
                        Color::WHITE,
                        Color::srgba(0., 0., 0., 0.5),
                    );
                    mission_hotspot(stage, action, rect, scale);
                }

                let task_panel = [590., 139., 421., 227.];
                stage.spawn((
                    mission_abs(task_panel, scale),
                    BackgroundColor(Color::srgba(0.20, 0.12, 0.28, 0.90)),
                    BorderColor(Color::srgb(0.83, 0.66, 0.42)),
                    BorderRadius::all(Val::Px(22. * scale)),
                    bevy::ui::FocusPolicy::Pass,
                ));
                mission_overlay_label(
                    stage,
                    art,
                    if s.mission_step >= 3 {
                        "证据整理"
                    } else {
                        "当前线索"
                    },
                    [614., 154., 374., 35.],
                    scale,
                    21.,
                    Color::srgb(0.98, 0.81, 0.52),
                    Color::srgba(0., 0., 0., 0.35),
                );
                let prompt = if s.mission_step >= 3 {
                    if s.mission_feedback.starts_with("调查记录：") {
                        "脚印吻合夜游客鞋底；展柜记录有管理员签名；修复师发现小鸟羽毛。"
                    } else if s.mission_feedback.starts_with("线索核对：") {
                        s.mission_feedback.as_str()
                    } else if let Some(clue) = s.detective_selected_clue {
                        match clue {
                            0 => "已选脚印，请选择对应人物。",
                            1 => "已选展厅记录，请选择对应人物。",
                            _ => "已选羽毛，请选择对应人物。",
                        }
                    } else {
                        "先点一张线索卡，再选择匹配人物。"
                    }
                } else {
                    task.prompt
                };
                mission_overlay_label(
                    stage,
                    art,
                    prompt,
                    [619., 192., 364., 92.],
                    scale,
                    26.,
                    Color::srgb(1., 0.95, 0.87),
                    Color::srgba(0., 0., 0., 0.38),
                );
                if s.mission_step < 3 {
                    let hint_rect = [835., 315., 146., 38.];
                    stage.spawn((
                        mission_abs(hint_rect, scale),
                        BackgroundColor(Color::srgb(0.47, 0.28, 0.56)),
                        BorderColor(Color::srgb(0.97, 0.76, 0.43)),
                        BorderRadius::all(Val::Px(13. * scale)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                    mission_overlay_label(
                        stage,
                        art,
                        "给我提示",
                        hint_rect,
                        scale,
                        17.,
                        Color::WHITE,
                        Color::srgba(0., 0., 0., 0.4),
                    );
                    mission_hotspot(stage, Action::MissionHint, hint_rect, scale);
                }
                if let Some(wrong) = s.mission_wrong {
                    if s.mission_step < 3 {
                        mission_overlay_label(
                            stage,
                            art,
                            task.hint,
                            [620., 292., 361., 48.],
                            scale,
                            18.,
                            Color::srgb(1., 0.78, 0.49),
                            Color::srgba(0., 0., 0., 0.3),
                        );
                        let _ = wrong;
                    }
                }

                let clue_names = ["脚印 · 现场", "展厅 · 记录", "羽毛 · 来客"];
                let clue_cards = [
                    [1106., 214., 162., 110.],
                    [1273., 99., 180., 111.],
                    [1482., 214., 164., 110.],
                ];
                for evidence in 0..3 {
                    let found = s.detective_clues & (1 << evidence) != 0;
                    let attached = s.detective_board_placed & (1 << evidence) != 0;
                    let selected = s.detective_selected_clue == Some(evidence);
                    let label = if attached && s.detective_links[evidence] < 3 {
                        format!(
                            "{}\n关联：{}",
                            clue_names[evidence],
                            ["夜游客", "管理员", "修复师"][s.detective_links[evidence] as usize]
                        )
                    } else if attached {
                        format!("{}\n已关联", clue_names[evidence])
                    } else if found {
                        clue_names[evidence].to_owned()
                    } else {
                        "待发现线索".to_owned()
                    };
                    let rect = clue_cards[evidence];
                    if s.mission_step == 3 && !s.mission_done {
                        stage.spawn((
                            Button,
                            Action::DetectiveEvidence(evidence),
                            mission_abs(rect, scale),
                            BackgroundColor(Color::srgba(1., 0.97, 0.89, 0.30)),
                            BorderColor(if selected {
                                Color::srgb(1., 0.81, 0.37)
                            } else if attached {
                                Color::srgb(1., 0.72, 0.24)
                            } else {
                                Color::srgb(0.63, 0.43, 0.29)
                            }),
                            BorderRadius::all(Val::Px(13. * scale)),
                        ));
                    }
                    mission_overlay_label(
                        stage,
                        art,
                        &label,
                        [rect[0] + 9., rect[1] + 10., rect[2] - 18., rect[3] - 20.],
                        scale,
                        19.,
                        if found {
                            Color::srgb(0.27, 0.20, 0.26)
                        } else {
                            Color::srgb(0.46, 0.39, 0.36)
                        },
                        Color::srgba(1., 0.91, 0.72, 0.8),
                    );
                }

                if s.mission_step == 3 && !s.mission_done {
                    mission_overlay_label(
                        stage,
                        art,
                        &format!("线索配对 {}/3", s.detective_board_placed.count_ones()),
                        [615., 284., 370., 25.],
                        scale,
                        14.,
                        Color::srgb(1., 0.84, 0.52),
                        Color::srgba(0., 0., 0., 0.35),
                    );
                    for (index, name) in ["夜游客", "管理员", "修复师"].iter().enumerate()
                    {
                        let rect = [616. + index as f32 * 122., 314., 114., 42.];
                        stage.spawn((
                            Button,
                            Action::DetectiveSuspect(index),
                            mission_abs(rect, scale),
                            BackgroundColor(Color::srgb(0.47, 0.31, 0.49)),
                            BorderColor(Color::srgb(0.91, 0.72, 0.47)),
                            BorderRadius::all(Val::Px(12. * scale)),
                        ));
                        mission_overlay_label(
                            stage,
                            art,
                            name,
                            rect,
                            scale,
                            15.,
                            Color::WHITE,
                            Color::srgba(0., 0., 0., 0.35),
                        );
                    }
                }

                if s.mission_done {
                    stage.spawn((
                        mission_abs([424., 355., 824., 250.], scale),
                        BackgroundColor(Color::srgba(0.18, 0.11, 0.25, 0.96)),
                        BorderColor(Color::srgb(0.93, 0.72, 0.39)),
                        BorderRadius::all(Val::Px(26. * scale)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                    mission_overlay_label(
                        stage,
                        art,
                        mission_success_headline(GameMode::Detective, s.mission_step),
                        [454., 387., 766., 62.],
                        scale,
                        34.,
                        Color::srgb(1., 0.91, 0.68),
                        Color::srgba(0., 0., 0., 0.55),
                    );
                    mission_overlay_label(
                        stage,
                        art,
                        task.success,
                        [470., 458., 734., 48.],
                        scale,
                        22.,
                        Color::WHITE,
                        Color::srgba(0., 0., 0., 0.4),
                    );
                    let next = [625., 524., 425., 64.];
                    stage.spawn((
                        mission_abs(next, scale),
                        BackgroundColor(Color::srgb(0.43, 0.24, 0.53)),
                        BorderColor(Color::srgb(1., 0.81, 0.43)),
                        BorderRadius::all(Val::Px(19. * scale)),
                        bevy::ui::FocusPolicy::Pass,
                    ));
                    mission_overlay_label(
                        stage,
                        art,
                        if s.mission_step == 3 {
                            "案件结案 · 再玩一次"
                        } else {
                            "下一条线索 →"
                        },
                        next,
                        scale,
                        24.,
                        Color::WHITE,
                        Color::srgba(0., 0., 0., 0.42),
                    );
                    mission_hotspot(stage, Action::MissionNext, next, scale);
                } else if s.mission_step < 3 {
                    for (i, rect) in [
                        [78., 774., 485., 119.],
                        [594., 774., 485., 119.],
                        [1110., 774., 485., 119.],
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        stage.spawn((
                            Button,
                            Action::MissionChoice(i),
                            mission_abs(rect, scale),
                            BackgroundColor(if s.mission_wrong == Some(i) {
                                Color::srgb(0.60, 0.23, 0.30)
                            } else {
                                Color::srgb(0.34, 0.20, 0.43)
                            }),
                            BorderColor(Color::srgb(0.91, 0.70, 0.41)),
                            BorderRadius::all(Val::Px(22. * scale)),
                        ));
                        mission_overlay_label(
                            stage,
                            art,
                            task.choices[i],
                            [rect[0] + 14., rect[1] + 8., rect[2] - 28., rect[3] - 16.],
                            scale,
                            26.,
                            Color::srgb(1., 0.95, 0.85),
                            Color::srgba(0., 0., 0., 0.45),
                        );
                    }
                } else {
                    for (i, (rect, action, label)) in [
                        (
                            [78., 774., 485., 119.],
                            Action::DetectiveCheck,
                            "核对线索配对",
                        ),
                        (
                            [594., 774., 485., 119.],
                            Action::DetectiveRecords,
                            "查看案件记录",
                        ),
                        (
                            [1110., 774., 485., 119.],
                            Action::MissionChoice(task.correct),
                            "提交推理",
                        ),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        stage.spawn((
                            Button,
                            action,
                            mission_abs(rect, scale),
                            BackgroundColor(if i == 2 && s.mission_wrong.is_some() {
                                Color::srgb(0.60, 0.23, 0.30)
                            } else {
                                Color::srgb(0.34, 0.20, 0.43)
                            }),
                            BorderColor(Color::srgb(0.91, 0.70, 0.41)),
                            BorderRadius::all(Val::Px(22. * scale)),
                        ));
                        mission_overlay_label(
                            stage,
                            art,
                            label,
                            [rect[0] + 14., rect[1] + 8., rect[2] - 28., rect[3] - 16.],
                            scale,
                            26.,
                            Color::srgb(1., 0.95, 0.85),
                            Color::srgba(0., 0., 0., 0.45),
                        );
                    }
                }
            });
        });
}

pub(super) fn mission_pause_panel(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    logical_width: f32,
    logical_height: f32,
) {
    let scale = (logical_width / MISSION_ART_W)
        .min(logical_height / MISSION_ART_H)
        .max(0.1);
    if s.mode == GameMode::SpaceFarm {
        commands
            .spawn((
                UiRoot,
                GlobalZIndex(200),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.02, 0.07, 0.11, 0.76)),
                bevy::ui::FocusPolicy::Block,
            ))
            .with_children(|root| {
                root.spawn(Node {
                    width: Val::Px(MISSION_ART_W * scale),
                    height: Val::Px(MISSION_ART_H * scale),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|stage| {
                    farm_panel(
                        stage,
                        [476., 244., 720., 440.],
                        scale,
                        Color::srgba(0.03, 0.16, 0.23, 0.98),
                        Color::srgb(0.54, 0.88, 0.86),
                    );
                    mission_overlay_label(
                        stage,
                        art,
                        "温室实验已暂停",
                        [520., 284., 632., 68.],
                        scale,
                        35.,
                        Color::srgb(0.98, 0.91, 0.67),
                        Color::srgba(0., 0.02, 0.04, 0.8),
                    );
                    mission_overlay_label(
                        stage,
                        art,
                        "当前进度已保留。准备好后继续照料植物。",
                        [520., 368., 632., 54.],
                        scale,
                        19.,
                        Color::srgb(0.82, 0.94, 0.92),
                        Color::srgba(0., 0.02, 0.04, 0.8),
                    );
                    farm_button(
                        stage,
                        art,
                        Action::CloseHelp,
                        "继续实验",
                        [548., 464., 270., 70.],
                        scale,
                        Color::srgb(0.13, 0.55, 0.54),
                        Color::WHITE,
                        21.,
                    );
                    farm_button(
                        stage,
                        art,
                        Action::Library,
                        "返回游戏库",
                        [854., 464., 270., 70.],
                        scale,
                        Color::srgb(0.87, 0.63, 0.25),
                        Color::srgb(0.17, 0.19, 0.18),
                        21.,
                    );
                });
            });
        return;
    }
    let index = mission_index(s.mode).unwrap();
    let (panel_rect, continue_rect, library_rect) = match s.mode {
        GameMode::Firefighters => (
            [251., 141., 1170., 659.],
            [509., 540., 321., 121.],
            [838., 540., 328., 121.],
        ),
        GameMode::Detective => (
            [356., 170., 960., 600.],
            [521., 531., 316., 129.],
            [838., 531., 316., 129.],
        ),
        GameMode::SpaceFarm => (
            [311., 170., 1050., 600.],
            [492., 530., 344., 132.],
            [837., 530., 344., 132.],
        ),
        _ => unreachable!(),
    };
    commands
        .spawn((
            UiRoot,
            GlobalZIndex(200),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.06, 0.10, 0.62)),
            bevy::ui::FocusPolicy::Block,
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Px(MISSION_ART_W * scale),
                height: Val::Px(MISSION_ART_H * scale),
                flex_shrink: 0.,
                ..default()
            })
            .with_children(|stage| {
                mission_image(
                    stage,
                    art.mission_pause_overlays[index].clone(),
                    None,
                    panel_rect,
                    scale,
                );
                mission_hotspot(stage, Action::CloseHelp, continue_rect, scale);
                mission_hotspot(stage, Action::Library, library_rect, scale);
            });
        });
}

pub(super) fn animate_play_ui(
    mut commands: Commands,
    time: Res<Time>,
    s: Res<Session>,
    scale: Res<UiScale>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut nodes: Query<(
        &mut Node,
        Option<&SceneMotion>,
        Option<&PianoNote>,
        Option<&Confetti>,
        Option<&mut BackgroundColor>,
    )>,
    mut initialized: Local<bool>,
    mut drops: Query<(&mut Transform, &mut DropIn)>,
) {
    if s.help_open {
        return;
    }
    for (mut transform, mut drop) in &mut drops {
        drop.age += time.delta_secs();
        let progress = ((drop.age - drop.delay) / 0.45).clamp(0., 1.);
        transform.translation = drop.base + Vec3::Y * (1. - progress).powi(2) * 2.4;
    }
    if !*initialized {
        for i in 0..24 {
            commands.spawn((
                Confetti(i),
                GlobalZIndex(100),
                bevy::ui::FocusPolicy::Pass,
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Px(8.),
                    height: Val::Px(12.),
                    display: Display::None,
                    ..default()
                },
                BackgroundColor(MINT),
            ));
        }
        *initialized = true;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let screen = Vec2::new(window.width(), window.height()) / scale.0;
    for (mut node, motion, piano, confetti, color) in &mut nodes {
        if let Some(m) = motion {
            let phase = time.elapsed_secs() * m.speed + m.phase;
            let factor = if m.falling {
                phase.fract()
            } else {
                phase.sin()
            };
            let pos = m.base + m.amount * factor;
            node.left = Val::Px(pos.x);
            node.top = Val::Px(pos.y);
        }
        if piano.is_some() {
            node.top = Val::Percent(8. + s.piano.fall / 3.2 * 66.);
        }
        if let Some(Confetti(index)) = confetti {
            node.display = if s.cheer > 0. && !s.library_open {
                Display::Flex
            } else {
                Display::None
            };
            let progress = (1.4 - s.cheer).max(0.);
            let angle = *index as f32 * 2.399;
            node.left = Val::Px(screen.x * 0.5 + angle.cos() * progress * 180.);
            node.top =
                Val::Px(screen.y * 0.4 + angle.sin() * progress * 130. + progress * progress * 65.);
            if let Some(mut color) = color {
                color.0 = [
                    MINT,
                    Color::srgb(1., 0.76, 0.25),
                    Color::srgb(0.97, 0.43, 0.47),
                    Color::srgb(0.40, 0.71, 0.98),
                ][*index % 4]
                    .with_alpha((s.cheer / 0.6).min(1.));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_mission_has_matching_choices_and_rotating_answer() {
        let expected = [
            ["云梯", "消防水带", "绕开路障", "安全区"],
            ["脚印", "蓝色展厅", "小鸟", "展柜里"],
            ["阳光", "浇水", "红色", "制作补给"],
        ];
        for (mode, answers) in [
            GameMode::Firefighters,
            GameMode::Detective,
            GameMode::SpaceFarm,
        ]
        .into_iter()
        .zip(expected)
        {
            for (step, expected) in answers.into_iter().enumerate() {
                let q = mission_question(mode, step);
                assert_eq!(q.choices[q.correct], expected);
                assert!(!q.hint.is_empty());
                assert_eq!(q.choices.iter().filter(|&&v| v == expected).count(), 1);
            }
        }
    }

    #[test]
    fn firefighter_late_routes_use_four_unique_non_hazard_cells() {
        let fifth = fire_route_order(4);
        let sixth = fire_route_order(5);
        assert_eq!(fifth, [0, 1, 4, 5]);
        assert_eq!(sixth, [0, 3, 4, 5]);
        assert_eq!(
            fifth
                .iter()
                .copied()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            4
        );
        assert_eq!(
            sixth
                .iter()
                .copied()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            4
        );
        assert!(!fifth.iter().any(|cell| [2, 3].contains(cell)));
        assert!(!sixth.iter().any(|cell| [1, 2].contains(cell)));
    }

    #[test]
    fn detective_conclusion_requires_all_found_clues_and_board_links() {
        assert!(!detective_board_ready(0b011, 0b111));
        assert!(!detective_board_ready(0b111, 0b101));
        assert!(detective_board_ready(0b111, 0b111));
    }

    #[test]
    fn farm_controls_change_one_bounded_variable_at_a_time() {
        assert_eq!(adjust_farm_level(1, 1), 2);
        assert_eq!(adjust_farm_level(2, 1), 2);
        assert_eq!(adjust_farm_level(0, -1), 0);
        assert!(!farm_conditions_met(2, 2, 1));
        assert!(!farm_conditions_met(2, 1, 2));
        assert!(farm_conditions_met(2, 2, 2));
        assert!(!farm_final_ready(2, 2, 2, 1, false));
        assert!(farm_final_ready(2, 2, 2, 1, true));
    }
}

pub(super) fn help_panel(commands: &mut Commands, s: &Session, art: &Art) {
    let (instruction, reminder) = match s.mode {
        GameMode::Island => (
            "1  在蓝色缺口搭桥，再切到编程\n2  添加行动卡；点选卡片后可修改或调整重复次数\n3  点单步观察，踩下机关后再通过星门",
            "共有6关。每关指令容量不同，请看左侧计数；重复1–4次。取星关必须拿星晶，转身关从朝左开始。复位保留桥梁和程序。",
        ),
        GameMode::CloudBridge => (
            "1  比较路线，用有限建材补好缺口\n2  风口只能用石桥；撤销和拆除会退回材料\n3  点开始过桥，用四向按钮或WASD亲自移动",
            "共有6张独立地图：双岛、分岔、转角、风口、环岛和中枢。方向键与WASD对应四个斜向网格方向。返回搭桥会回到起点并保留桥梁；第6关必须先取星晶。",
        ),
        GameMode::FruitArcade => (
            "1  记住右侧三列目标水果\n2  开始转动后，分别按下每列的停止键\n3  三列全中即可完成目标",
            "每轮有三次挑战机会。转轮可随时停止；失败后还能再试，机会用完或完成目标后可开启新一轮。",
        ),
        GameMode::Slots => (
            "1  每局可免费转动五次\n2  从第二次起可以锁定一列，再转动其余两列\n3  中间一行三个相同图案时，收入水果图鉴",
            "锁定只对下一次转动生效。再玩一局时，本次游玩已收录的图鉴会保留。",
        ),
        GameMode::Fortune => (
            "1  按住地图拖动，查看四周街区\n2  掷骰子，视角自动跟随角色\n3  空地可以买，自己的房子可以升级\n4  点「回到角色」恢复跟随",
            "每人初始 1200 金币。12 轮后比金币加房产的总资产；金币用完则提前结束。",
        ),
        GameMode::Math => (
            "1  读上方题目
2  点一个数字，马上知道对不对
3  不确定时点「给我提示」",
            "想慢慢数，可以展开「我想摆实物」。难度由你自己选择。",
        ),
        GameMode::Firefighters => (
            "1  根据现场选云梯、水枪或绕行方式
2  第 5、6 关先点出四步安全路线，再提交撤离地点
3  绕开红色火点；走错节点后重新从起点规划",
            "青绿色节点代表可走路段。第 5 关走北侧通道，第 6 关走南侧通道；到达集合点后再选择撤离答案。",
        ),
        GameMode::Detective => (
            "1  逐关寻找脚印、展厅记录和羽毛
2  第 4 关点三张证物卡，钉到线索板并连好
3  三条证据齐全后，再判断花瓶该放在哪里",
            "已钉好的卡片会连成金线。点已钉卡片可以移除，再重新整理证据关系。",
        ),
        GameMode::SpaceFarm => (
            "1  先分别建立光照和水分
2  第 3、4 关用「− / +」独立调整环境，两项都需达到 2
3  第 4 关种下生菜与番茄并种，再提交补给用途",
            "每次只改一项环境变量。光照和水分分开显示；观察番茄成熟并完成第二种作物并种后，才能提交补给方案。",
        ),
        GameMode::MusicFactory => (
            "1  找亮起的彩色琴键
2  点琴键，或直接点落下的音符
3  跟着下一个亮键继续弹",
            "音符会等你。不用认识英文字母，也不用抢时间。",
        ),
        GameMode::BubbleIsland => (
            "1  按住棋盘，看看白色瞄准线
2  松手发射，连成三个同色就消除
3  利用两侧墙壁反弹，清空后进入下一关",
            "第一关不会下压。宽窗口还有瞄准辅助和发射按钮。",
        ),
        GameMode::BubbleBomber => (
            "1  在选角大厅挑选宝宝、皮蛋、黑妞或葱头，切换闯关 / 1v3 / 2v2
2  左摇杆移动、右放泡；水柱命中对手会困入大水泡 4 秒，快去踩破 KO
3  自己被困泡时立刻按「针」自救，或靠 2v2 队友碰触解救",
            "踢泡鞋可把水泡踢滑出去；飞镖可远程扎破敌方水泡或引爆水泡。海盗船长 Boss 关卡支持飞碟坐骑！",
        ),
        GameMode::Gatefront | GameMode::GatefrontWeb => (
            "1  整备机库可切换主武器、选择关卡与永久强化（本地离线自动存档）
2  左右滑动屏幕控制蓝隼机甲小队，射击红门可翻转为增益绿门
3  贴近红圈边缘触发极限闪避火力过载，蓄满释放火力支援轰炸巨蟹号 Boss",
            "8 关战役与无尽战线均内置战地三选一肉鸽强化宝箱，集火 Boss 肩炮可提升胸口蓝核弱点伤害！",
        ),
        GameMode::PolyBridge => (
            "1  底部选择路面、木梁、钢梁、钢索或升降杆，从任意节点拖出连杆
2  发车后每根杆件会按真实受力从绿变黄、橙、红，超载会直接断裂
3  点击左侧「删杆」可退费修改，「拆点」用于制作游船开合桥",
            "提示：三角支架最稳固！钢索只受拉力不受压力；开合桥用拆点分开中间并装升降杆拉起让帆船通过。",
        ),
        GameMode::BadPiggies => (
            "1  点击底部零件后放入 3D 网格拼装载具，必须包含绿色车手且相邻连接
2  火箭与风扇可点击左侧「旋转」调整喷射方向；右键或「拆件」回收零件
3  发车后点右下角按钮实时操控火箭点火、马达加速、风扇开关与松开气球",
            "提示：拖动空白处可 360° 环视，滚轮/双指缩放；收集全部三个星箱并按时无损抵达终点拿三星。",
        ),
        GameMode::Townscaper => (
            "1  轻点海面网格生成石台与白浪边，叠放自动长出彩色坡顶小屋与暖窗
2  堆高至 5 层且红白交替自动变身灯塔，隔水两岸架石拱桥，围合出草坪花园
3  长按或右键拆除顶层；拖动空白处 360° 环视，滚轮/双指缩放，顶部可切 4 时段光影",
            "提示：可随时点「预设」回到示范海岛，「清空」从空海面开始自由建造，或点「拍照」隐藏界面赏景。",
        ),
        GameMode::WorldOfGoo => (
            "1  拖动游离胶球靠近已有骨架，出现白色虚线预览后松手即可连入三角支架
2  绿活球与粉气球可拆下重装；灰铁球耐撞击防切断，水滴球可单杆垂降跨尖刺
3  将骨架搭近巨型吸管自动开启涡流吸入，达标通关，多吸胶球可冲三星！",
            "提示：点击左上角关卡标题可选择全部 12 关或「自由冲天塔」；拖动空白处 3D 环视，支持时间虫撤销与重试。",
        ),
        GameMode::MechaSurvivor => (
            "1  单指拖动摇杆（或 WASD/方向键）走位，机甲自动锁敌发射 6 套武器
2  拾取发光晶石升级三选一，集齐主武器与配对核心可进化为金色超武！
3  击杀首领开启五连抽金宝箱，金币永久强化 6 项属性，通关可冲无尽狂潮",
            "提示：吃到蓝色磁铁球可一口吸干全屏经验晶石，连升多级极度解压！",
        ),
        GameMode::MathOdyssey => (
            "1  在 3D 群岛点击任意岛屿与关卡（三年级 40 关为主力，共 120 关）
2  先按「玩图悟理」拖动观察变化，再记「模型口诀」，最后做「母题」
3  在「举一反三」里用同源对照表连刷 3 道变式，支持换数重练与错题本！",
            "提示：右上角可随时打开「数学模型图鉴」按年级查找公式与速查图解。",
        ),
        GameMode::FruitNinja => (
            "1  按住屏幕，划过飞起来的水果
2  尽量一笔切过一整串，连击会加分
3  金色水果额外加 25 分，炸弹不能碰",
            "每次挥刀后的 1.15 秒内继续切，连击不会断。水果落地只扣一颗爱心；炸弹也会打断连击。",
        ),
        GameMode::Fishing => (
            "1  看右侧目标鱼，捕满 3 条完成收集
2  看准目标鱼游过网圈时点水面撒网
3  下方图鉴记录四种鱼的捕获数量",
            "每张网消耗 2 金币；网住多条鱼会同时计入图鉴。目标完成后自动切换到下一种鱼，捕获越多鱼群移动越快。",
        ),
        GameMode::HoneyHunt => (
            "1  等抓钩摆向蜂蜜罐，再点画面或「放下抓钩」
2  躲开灰色石头；抓到蜂蜜会自动收回
3  等抓钩收回，再瞄准下一罐蜂蜜",
            "蜂蜜罐 +20 分，金蜂蜜 +45 分，彩虹蜜 +90 分。碰到石头会空手收回；看说明时抓钩会暂停。",
        ),
        GameMode::MoonFestival => (
            "1  点「摇一摇」，等待六颗骰子停稳
2  骰子里的红色四越多，获得的福气越多
3  五次免费机会结束后，可点「再来一局」重新开始",
            "这是离线趣味收藏小游戏。所有福礼只保存在本局里，不含真实兑换、奖品或付费内容。",
        ),
        _ => (
            "1  看动画，再读下面的小任务
2  点一个工具或答案
3  看发生了什么，再点「下一步」",
            "不用赶时间。拿不准就点「给我提示」，选错可以马上再试。",
        ),
    };
    commands
        .spawn((
            UiRoot,
            GlobalZIndex(200),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.04, 0.10, 0.15, 0.92)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: Val::Px(740.),
                    max_width: Val::Percent(94.),
                    padding: UiRect::all(Val::Px(26.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(20.),
                    ..default()
                },
                BackgroundColor(PAPER),
                BorderRadius::all(Val::Px(24.)),
            ))
            .with_children(|p| {
                label(p, art, format!("{} · 已暂停", s.mode.title()), 25., TEAL);
                label(p, art, instruction, 23., INK);
                label(p, art, reminder, 17., MUTED);
                p.spawn(row()).with_children(|p| {
                    button(
                        p,
                        art,
                        "知道了，继续玩 →",
                        Action::CloseHelp,
                        260.,
                        56.,
                        MINT,
                        NAVY,
                    );
                    button(p, art, "回游戏库", Action::Library, 140., 56., PAPER, TEAL);
                });
            });
        });
}
