//! A multi-stop route-planning adventure for young players.
use super::*;

const COURIER_PARCELS: usize = 6;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) enum CourierStage {
    Map,
    Route(usize),
    Event(usize),
    Delivery(usize),
    Supply,
    Final,
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CourierAction {
    Planet(usize),
    StartFlight,
    SafeRoute,
    ChallengeRoute,
    EventAnswer(usize),
    Delivery(usize),
    Answer(usize),
    Hint,
    Navigation,
    Repair,
    Candy,
    Refuel,
    SupplyAnswer(usize),
    Back,
    FinalAnswer(usize),
    NextChapter,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct CourierGame {
    pub(super) chapter: u32,
    pub(super) delivered: [bool; 9],
    pub(super) fuel: u8,
    pub(super) stars: u32,
    pub(super) tools: [u8; 3],
    pub(super) planet: Option<usize>,
    #[serde(default)]
    pub(super) selected_planet: Option<usize>,
    pub(super) stage: CourierStage,
    pub(super) feedback: String,
}

impl Default for CourierGame {
    fn default() -> Self {
        Self {
            chapter: 1,
            delivered: [false; 9],
            fuel: 6,
            stars: 0,
            tools: [1, 1, 2],
            planet: None,
            selected_planet: None,
            stage: CourierStage::Map,
            feedback: String::new(),
        }
    }
}

struct CourierQuestion {
    prompt: String,
    choices: [String; 3],
    answer: usize,
    hint: String,
}

impl CourierGame {
    pub(super) fn load() -> Self {
        let game: Self = fs::read(save_directory().join("courier-v1.json"))
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        game
    }

    pub(super) fn persist(&self) {
        if let Ok(data) = serde_json::to_vec(self) {
            let dir = save_directory();
            let _ =
                fs::create_dir_all(&dir).and_then(|_| fs::write(dir.join("courier-v1.json"), data));
        }
    }

    fn total(&self) -> usize {
        self.delivered
            .iter()
            .take(COURIER_PARCELS)
            .filter(|v| **v)
            .count()
    }

    fn event_question(&self, planet: usize) -> CourierQuestion {
        let (a, b) = match planet {
            0 => (2, 3),
            1 => (3, 4),
            _ => (4, 2),
        };
        let sum = a + b;
        CourierQuestion {
            prompt: format!("陨石带里有 {a} + {b} 颗星星碎片。"),
            choices: [
                format!("{} 颗", sum - 1),
                format!("{} 颗", sum),
                format!("{} 颗", sum + 1),
            ],
            answer: 1,
            hint: format!("陨石带有 {a} + {b} 颗闪亮碎片，再算一次试试！"),
        }
    }

    fn question(&self, slot: usize) -> CourierQuestion {
        let bump = (self.chapter.saturating_sub(1) % 4) as usize;
        let math = |a: usize, b: usize, subject: &str| {
            let a = a + bump;
            let b = b + bump;
            CourierQuestion {
                prompt: format!("{subject}有 {a} 个，又收到 {b} 个，一共有多少个？"),
                choices: [
                    format!("{} 个", a + b),
                    format!("{} 个", a + b + 1),
                    format!("{} 个", a + b - 1),
                ],
                answer: 0,
                hint: format!("可以从 {a} 开始，再往后数 {b} 个。"),
            }
        };
        match slot {
            0 => math(2, 3, "月球站的包裹"),
            1 => CourierQuestion {
                prompt: "收件人说：我要蓝色、圆圆的包裹。应该送哪一个？".into(),
                choices: ["红色方盒".into(), "蓝色圆盒".into(), "黄色长盒".into()],
                answer: 1,
                hint: "再看一遍颜色和形状线索。".into(),
            },
            2 => CourierQuestion {
                prompt: "路线上的星星顺序是：黄、蓝、黄、蓝。下一个是什么颜色？".into(),
                choices: ["绿色".into(), "蓝色".into(), "黄色".into()],
                answer: 2,
                hint: "观察黄、蓝交替出现的规律。".into(),
            },
            3 => math(3, 4, "蓝莓星的果篮"),
            4 => CourierQuestion {
                prompt: "居民说包裹放在‘树旁边’。哪条线索最有用？".into(),
                choices: [
                    "找有大树的房子".into(),
                    "找最高的山".into(),
                    "找蓝色的小河".into(),
                ],
                answer: 0,
                hint: "‘旁边’表示距离很近。".into(),
            },
            5 => CourierQuestion {
                prompt: "飞船朝北，左转后会朝向哪里？".into(),
                choices: ["东".into(), "西".into(), "南".into()],
                answer: 1,
                hint: "想象自己面朝北方，左手指向哪里。".into(),
            },
            6 => math(5, 2, "糖果星的糖果"),
            7 => CourierQuestion {
                prompt: "三份礼物要送给三位居民，每人一份。还剩几份？".into(),
                choices: ["0 份".into(), "1 份".into(), "2 份".into()],
                answer: 0,
                hint: "每份都送出去，就没有剩下的了。".into(),
            },
            _ => CourierQuestion {
                prompt: "糖果屋在灯塔的东边。应该沿哪个方向找？".into(),
                choices: ["向西".into(), "向东".into(), "向南".into()],
                answer: 1,
                hint: "地图右边通常是东方。".into(),
            },
        }
    }

    pub(super) fn act(&mut self, action: CourierAction) {
        match action {
            CourierAction::Planet(p) if p < 3 => {
                if self.total() == COURIER_PARCELS {
                    self.stage = CourierStage::Final;
                    return;
                }
                self.selected_planet = Some(p);
                self.feedback.clear();
            }
            CourierAction::StartFlight => {
                if let Some(p) = self.selected_planet {
                    if self.planet == Some(p) {
                        self.feedback = "飞船已经停靠在这里，点击包裹即可开始投递。".into();
                    } else {
                        self.stage = CourierStage::Route(p);
                        self.selected_planet = None;
                        self.feedback.clear();
                    }
                }
            }
            CourierAction::SafeRoute => {
                if let CourierStage::Route(p) = self.stage {
                    if self.fuel >= 1 {
                        self.fuel -= 1;
                        self.planet = Some(p);
                        self.stage = CourierStage::Map;
                        self.feedback = "安全抵达！挑一件包裹开始送吧。".into();
                    } else {
                        self.feedback = "燃料不够啦，可以去补给站补充。".into();
                    }
                }
            }
            CourierAction::ChallengeRoute => {
                if let CourierStage::Route(p) = self.stage {
                    if self.fuel >= 1 {
                        self.fuel -= 1;
                        self.stage = CourierStage::Event(p);
                        self.feedback = "挑战陨石带：算出答案就能找到星星捷径！".into();
                    } else {
                        self.feedback = "燃料不够啦，可以去补给站补充。".into();
                    }
                }
            }
            CourierAction::EventAnswer(answer) => {
                if let CourierStage::Event(p) = self.stage {
                    let q = self.event_question(p);
                    if answer == q.answer {
                        self.stars += 2;
                        self.planet = Some(p);
                        self.stage = CourierStage::Map;
                        self.feedback = "穿越成功！找到星星补给，继续送件吧。".into();
                    } else {
                        self.feedback = q.hint;
                    }
                }
            }
            CourierAction::Delivery(slot) if slot < COURIER_PARCELS && !self.delivered[slot] => {
                self.stage = CourierStage::Delivery(slot);
                self.feedback.clear();
            }
            CourierAction::Answer(answer) => {
                if let CourierStage::Delivery(slot) = self.stage {
                    let q = self.question(slot);
                    if answer == q.answer {
                        self.delivered[slot] = true;
                        self.stars += 1;
                        self.feedback = "送达成功！获得 1 颗星星。".into();
                        self.stage = CourierStage::Map;
                    } else {
                        self.feedback = q.hint;
                    }
                }
            }
            CourierAction::Hint => match self.stage {
                CourierStage::Delivery(slot) => self.feedback = self.question(slot).hint,
                CourierStage::Event(_) => self.feedback = "提示：把 2 和 3 合在一起数。".into(),
                _ => self.feedback = "每个星球都有三件包裹，慢慢探索吧。".into(),
            },
            CourierAction::Navigation => {
                if self.tools[0] > 0 {
                    self.tools[0] -= 1;
                    self.feedback = match self.stage {
                        CourierStage::Route(_) if self.fuel >= 2 => {
                            "导航仪建议：燃料充足，安全绕行更稳妥。".into()
                        }
                        CourierStage::Route(_) => "导航仪建议：燃料紧张，可挑战陨石带捷径。".into(),
                        CourierStage::Delivery(slot) => {
                            let q = self.question(slot);
                            format!("导航仪提示：试试「{}」。", q.choices[q.answer])
                        }
                        CourierStage::Event(_) => "导航仪找到安全缝隙：选择 5 颗碎片！".into(),
                        _ => "导航仪已标出当前最短送货路线。".into(),
                    };
                } else {
                    self.feedback = "导航仪次数用完了，可以继续观察地图寻找线索。".into();
                }
            }
            CourierAction::Repair => {
                if self.tools[1] > 0 {
                    self.tools[1] -= 1;
                    if let CourierStage::Event(p) = self.stage {
                        self.planet = Some(p);
                        self.stage = CourierStage::Map;
                        self.feedback = "修理箱帮飞船安全通过了陨石带！".into();
                    } else {
                        self.feedback = "修理箱已准备好，应对航行事件时会派上用场。".into();
                    }
                }
            }
            CourierAction::Candy => {
                if self.tools[2] > 0 && self.fuel < 8 {
                    self.tools[2] -= 1;
                    self.fuel = (self.fuel + 2).min(8);
                    self.feedback = "能量糖补充了燃料！".into();
                }
            }
            CourierAction::Refuel => self.stage = CourierStage::Supply,
            CourierAction::SupplyAnswer(answer) => {
                if answer == 1 {
                    self.fuel = (self.fuel + 3).min(8);
                    self.stage = CourierStage::Map;
                    self.feedback = "补给完成！燃料增加 3 格。".into();
                } else {
                    self.feedback = "再想想：2 + 3 等于多少？".into();
                }
            }
            CourierAction::Back => {
                self.stage = CourierStage::Map;
            }
            CourierAction::FinalAnswer(answer) => {
                if self.total() == COURIER_PARCELS {
                    if answer == 1 {
                        self.stage = CourierStage::Complete;
                        self.stars += 3;
                        self.feedback = "终点包裹送达！本章获得 3 颗奖励星星。".into();
                    } else {
                        self.feedback = "看看蓝莓旗帜上的线索，再选择一次。".into();
                    }
                }
            }
            CourierAction::NextChapter => {
                self.chapter += 1;
                self.delivered = [false; 9];
                self.fuel = 8;
                self.tools = [1, 1, 2];
                self.planet = None;
                self.stage = CourierStage::Map;
                self.feedback = "新航线已开启，六个新任务等你完成！".into();
            }
            _ => {}
        }
    }
}

#[derive(Component)]
pub(super) struct CourierCanvas;

pub(super) fn courier_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    _compact: bool,
    width: f32,
    height: f32,
) {
    let g = &s.courier;
    if height > width {
        courier_portrait_ui(commands, s, art, width, height);
        return;
    }
    let (frame_left, frame_top, frame_width, frame_height) =
        super::backdrop_cover_bounds(width, height, 1870., 841.);
    let aspect = width / height.max(1.);
    let size = if aspect < 1672. / 940. {
        width / 1672.
    } else {
        (width / 1672.).max(height / 940.)
    };
    let sx = size;
    let sy = size;
    let canvas_width = 1672. * size;
    let canvas_height = 940. * size;
    let crop_x = (canvas_width - width).max(0.) * 0.5;
    let top_offset = (height - canvas_height).max(0.) * 0.5;
    let bottom_overflow = (canvas_height - height).max(0.);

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
        ))
        .with_children(|frame| {
            frame.spawn((
                ImageNode::new(art.courier_wide_frame.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(frame_left),
                    top: Val::Px(frame_top),
                    width: Val::Px(frame_width),
                    height: Val::Px(frame_height),
                    ..default()
                },
            ));
            frame
                .spawn((
                    CourierCanvas,
                    Node {
                        width: Val::Px(canvas_width),
                        height: Val::Px(canvas_height),
                        flex_shrink: 0.,
                        position_type: PositionType::Absolute,
                        left: Val::Px(-crop_x),
                        top: Val::Px(top_offset),
                        ..default()
                    },
                    ImageNode::new(art.courier_map.clone()),
                ))
                .with_children(|root| {
                    let chapter_title = if g.chapter == 1 {
                        "第一章：蓝莓星航线".to_owned()
                    } else {
                        format!("第{}章：蓝莓星航线", g.chapter)
                    };
                    courier_image(root, &art.courier_title, 14. * sx, 0., 506. * sx, 126. * sy);
                    // Keep the approved title artwork; let its existing home area
                    // return to the library instead of trapping the player here.
                    root.spawn((
                        Button,
                        Action::Library,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(14. * sx),
                            top: Val::Px(0.),
                            width: Val::Px(506. * sx),
                            height: Val::Px(126. * sy),
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        ZIndex(5),
                    ))
                    .with_children(|btn| {
                        btn.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(14. * sx),
                                top: Val::Px(12. * sy),
                                padding: UiRect::axes(Val::Px(14. * size), Val::Px(6. * size)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(Val::Px(2. * size)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.08, 0.22, 0.42, 0.90)),
                            BorderColor(Color::srgb(0.68, 0.90, 1.0)),
                            BorderRadius::all(Val::Px(16. * size)),
                        ))
                        .with_children(|pill| {
                            label(pill, art, "← 游戏库", 18. * size, Color::WHITE);
                        });
                    });

                    if g.chapter == 1 {
                        courier_image(
                            root,
                            &art.courier_chapter_banner,
                            565. * sx,
                            15. * sy,
                            511. * sx,
                            88. * sy,
                        );
                    } else {
                        root.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(576. * sx),
                                top: Val::Px(20. * sy),
                                width: Val::Px(500. * sx),
                                height: Val::Px(76. * sy),
                                padding: UiRect::horizontal(Val::Px(22. * sx)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                border: UiRect::all(Val::Px(4. * size)),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.73, 0.92, 1.)),
                            BorderColor(Color::srgb(0.24, 0.61, 0.94)),
                            BorderRadius::all(Val::Px(34. * size)),
                        ))
                        .with_children(|p| {
                            label(p, art, chapter_title, 26. * size, NAVY);
                        });
                    }

                    root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(22. * sx),
                            top: Val::Px(22. * sy),
                            width: Val::Px(292. * sx),
                            height: Val::Px(74. * sy),
                            padding: UiRect::horizontal(Val::Px(14. * sx)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(12. * sx),
                            border: UiRect::all(Val::Px(4. * size)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.04, 0.17, 0.42, 0.95)),
                        BorderColor(Color::srgb(0.34, 0.65, 1.)),
                        BorderRadius::all(Val::Px(28. * size)),
                    ))
                    .with_children(|p| {
                        let mut parcel = ImageNode::new(art.courier_parcel.clone());
                        parcel.image_mode = NodeImageMode::Stretch;
                        p.spawn((
                            Node {
                                width: Val::Px(66. * sx),
                                height: Val::Px(62. * sy),
                                ..default()
                            },
                            parcel,
                        ));
                        label(
                            p,
                            art,
                            format!("送货 {}/6", g.total()),
                            29. * size,
                            Color::WHITE,
                        );
                    });

                    courier_resources(root, art, g, sx, sy, size, bottom_overflow);

                    for (planet, x, y, name) in [
                        (0, 409., 256., "月球站"),
                        (1, 1055., 220., "蓝莓星"),
                        (2, 1048., 657., "糖果星"),
                    ] {
                        courier_planet(
                            root,
                            art,
                            g,
                            planet,
                            name,
                            x * sx,
                            y * sy,
                            218. * sx,
                            104. * sy,
                            sx,
                            sy,
                        );
                    }

                    courier_station_button(root, art, sx, sy, size);
                    courier_panel(root, art, g, sx, sy, size);
                });
        });
}

fn courier_portrait_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    let g = &s.courier;
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        super::backdrop_cover_bounds(width, height, 941., 1672.);
    let scale = (width / 941.).min(height / 1672.);
    // Keep labels readable on narrow phones even though the map artwork uses
    // a smaller authored coordinate scale.
    let font_scale = scale.max(if width < 360. { 0.64 } else { 0.72 });
    let panel = Color::srgba(0.035, 0.14, 0.36, 0.34);
    let cyan = Color::srgb(0.56, 0.87, 1.);
    let narrow_header_factor = 0.30 + 0.06 * ((width - 360.) / 120.).clamp(0., 1.);
    let title_width =
        (width * narrow_header_factor).clamp(if width < 300. { 76. } else { 96. }, 320.);
    let title_height = title_width * 126. / 506.;
    let header_height = (80. * scale).max(title_height + 8. * scale);
    let status_font = (18. * font_scale).max(12.);
    let (prompt, choices): (String, Vec<(String, CourierAction)>) = match g.stage {
        CourierStage::Map => (
            "选星球航行，点下方包裹投递".into(),
            vec![
                ("燃料站".into(), CourierAction::Refuel),
                ("导航仪".into(), CourierAction::Navigation),
                ("修理箱".into(), CourierAction::Repair),
                ("能量糖".into(), CourierAction::Candy),
            ],
        ),
        CourierStage::Route(_) => (
            "选择航线".into(),
            vec![
                ("安全航线".into(), CourierAction::SafeRoute),
                ("挑战陨石带".into(), CourierAction::ChallengeRoute),
                ("返回地图".into(), CourierAction::Back),
            ],
        ),
        CourierStage::Event(planet) => {
            let q = g.event_question(planet);
            (
                q.prompt,
                q.choices
                    .into_iter()
                    .enumerate()
                    .map(|(i, c)| (c, CourierAction::EventAnswer(i)))
                    .chain([
                        ("导航提示".into(), CourierAction::Navigation),
                        ("使用修理箱".into(), CourierAction::Repair),
                    ])
                    .collect(),
            )
        }
        CourierStage::Delivery(slot) => {
            let q = g.question(slot);
            (
                q.prompt,
                q.choices
                    .into_iter()
                    .enumerate()
                    .map(|(i, c)| (c, CourierAction::Answer(i)))
                    .chain([
                        ("提示".into(), CourierAction::Hint),
                        ("返回地图".into(), CourierAction::Back),
                    ])
                    .collect(),
            )
        }
        CourierStage::Supply => (
            "补给站：2 + 3 等于多少？".into(),
            (0..3)
                .map(|i| {
                    (
                        format!("{} 个燃料", [4, 5, 6][i]),
                        CourierAction::SupplyAnswer(i),
                    )
                })
                .chain([("返回地图".into(), CourierAction::Back)])
                .collect(),
        ),
        CourierStage::Final => (
            "终点线索：包裹是蓝色圆盒".into(),
            ["红色方盒", "蓝色圆盒", "黄色长盒"]
                .into_iter()
                .enumerate()
                .map(|(i, text)| (text.into(), CourierAction::FinalAnswer(i)))
                .chain([("返回地图".into(), CourierAction::Back)])
                .collect(),
        ),
        CourierStage::Complete => (
            "本章航线完成！".into(),
            vec![("开启下一章".into(), CourierAction::NextChapter)],
        ),
    };
    // Keep the route map as the dominant play surface. Size four columns from
    // the dock's actual inner width (side margins, padding, and gaps included),
    // so narrow phones do not wrap the map actions into an extra row. Retain a
    // 44px minimum hit height for touch.
    // The dock has 20px scaled side margins, 4px scaled inner padding on
    // each side, and three 5px scaled gaps. Divide only the remaining width
    // among four actions so the buttons stay inside the dock at tiny widths.
    let choice_width = ((width - 63. * scale) / 4.).clamp(1., 210.);
    let compact_map = matches!(g.stage, CourierStage::Map);
    let choice_height = if compact_map {
        58.
    } else {
        (64. * scale).max(44.)
    };
    // The route map is the game surface. Keep its navigation controls in a
    // two-row edge dock; question stages retain the room needed to read and
    // answer their active prompt.
    let dock_h = if compact_map {
        (height * 0.13).max(108.)
    } else {
        (460. * scale).max(184.)
    };
    let dock_top = height - dock_h - 22. * scale;
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(art.courier_map_portrait.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(backdrop_left),
                    top: Val::Px(backdrop_top),
                    width: Val::Px(backdrop_width),
                    height: Val::Px(backdrop_height),
                    ..default()
                },
            ));
            root.spawn((
                Button,
                Action::Library,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(4.),
                    top: Val::Px(22. * scale),
                    width: Val::Px(44.),
                    height: Val::Px(44.),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(panel),
                BorderRadius::all(Val::Px(22. * scale)),
            ))
            .with_children(|b| label(b, art, "←", 32. * font_scale, Color::WHITE));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px((96. * scale).max(54.)),
                    right: Val::Px(22. * scale),
                    top: Val::Px(22. * scale),
                    height: Val::Px(header_height),
                    padding: UiRect::horizontal(Val::Px(10. * scale)),
                    column_gap: Val::Px(7. * scale),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                },
                BackgroundColor(panel),
                BorderRadius::all(Val::Px(24. * scale)),
            ))
            .with_children(|bar| {
                let mut logo = ImageNode::new(art.courier_title.clone());
                logo.image_mode = NodeImageMode::Stretch;
                bar.spawn((
                    Node {
                        width: Val::Px(title_width),
                        height: Val::Px(title_height),
                        flex_shrink: 0.,
                        ..default()
                    },
                    logo,
                ));
                label(
                    bar,
                    art,
                    format!("第{}章", g.chapter),
                    status_font,
                    Color::WHITE,
                );
                label(
                    bar,
                    art,
                    if width < 360. {
                        format!("油 {}/8", g.fuel)
                    } else {
                        format!("燃料 {}/8", g.fuel)
                    },
                    status_font,
                    cyan,
                );
                label(
                    bar,
                    art,
                    if width < 360. {
                        format!("件 {}/6", g.total())
                    } else {
                        format!("送货 {}/6", g.total())
                    },
                    status_font,
                    Color::srgb(1., 0.82, 0.35),
                );
            });
            if compact_map {
                let back_bottom = 22. * scale + 44.;
                let hint_top = (22. * scale + header_height + 5. * scale).max(back_bottom + 4.);
                // The help button remains a 44px touch target while the artwork
                // scale shrinks on narrow/short phones. Reserve its actual width
                // plus a scaled gap so the hint never renders beneath the button.
                let hint_right = 44. + 24. * scale;
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(24. * scale),
                        right: Val::Px(hint_right),
                        top: Val::Px(hint_top),
                        height: Val::Px(27. * scale),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.025, 0.10, 0.29, 0.38)),
                    BorderRadius::all(Val::Px(10. * scale)),
                ))
                .with_children(|hint| {
                    label(
                        hint,
                        art,
                        if g.feedback.is_empty() {
                            "选星球航行，点下方包裹投递"
                        } else {
                            &g.feedback
                        },
                        (15. * font_scale).max(11.),
                        cyan,
                    )
                });
                root.spawn((
                    Button,
                    Action::Courier(CourierAction::Hint),
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(18. * scale),
                        top: Val::Px(hint_top),
                        width: Val::Px(44.),
                        height: Val::Px(44.),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.16, 0.43, 0.76)),
                    BorderColor(cyan),
                    BorderRadius::all(Val::Px(16. * scale)),
                ))
                .with_children(|button| label(button, art, "?", 21. * font_scale, Color::WHITE));
            }
            for (planet, x, y, name) in [
                (0, 0.14, 0.155, "月球站"),
                (1, 0.63, 0.248, "蓝莓星"),
                (2, 0.16, 0.572, "糖果星"),
            ] {
                let button_width = (width * 0.28).max(96.);
                let left = (width * x).clamp(8., (width - button_width - 8.).max(8.));
                let top = if planet == 2 {
                    (height * y).min(dock_top - 102.)
                } else {
                    height * y
                };
                let delivered = (0..2).filter(|i| g.delivered[planet * 2 + *i]).count();
                let title = format!("{name} {delivered}/2");
                let selected = g.selected_planet == Some(planet);
                root.spawn((
                    Button,
                    Action::Courier(CourierAction::Planet(planet)),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left),
                        top: Val::Px(top),
                        width: Val::Px(button_width),
                        height: Val::Px(48.),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect::all(Val::Px(if selected { 3. } else { 2. })),
                        ..default()
                    },
                    BackgroundColor(if selected {
                        Color::srgb(1., 0.90, 0.62)
                    } else {
                        Color::srgba(0.94, 0.97, 1., 0.96)
                    }),
                    BorderColor(if selected {
                        Color::srgb(1., 0.72, 0.16)
                    } else {
                        cyan
                    }),
                    BorderRadius::all(Val::Px(18.)),
                ))
                .with_children(|b| {
                    label(
                        b,
                        art,
                        title,
                        (17. * font_scale).clamp(12., 16.),
                        Color::srgb(0.05, 0.18, 0.39),
                    )
                });
                let slot_width = (button_width - 4.) * 0.5;
                for parcel_in_planet in 0..2 {
                    let slot = planet * 2 + parcel_in_planet;
                    let icon = if g.delivered[slot] {
                        &art.courier_parcel_slot
                    } else {
                        &art.courier_empty_slot
                    };
                    let mut parcel_icon = ImageNode::new(icon.clone());
                    parcel_icon.image_mode = NodeImageMode::Stretch;
                    let can_deliver = g.planet == Some(planet) && !g.delivered[slot];
                    let slot_node = Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left + parcel_in_planet as f32 * (slot_width + 4.)),
                        top: Val::Px(top + 50.),
                        width: Val::Px(slot_width),
                        height: Val::Px(44.),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    };
                    if can_deliver {
                        root.spawn((
                            Button,
                            Action::Courier(CourierAction::Delivery(slot)),
                            slot_node,
                            BackgroundColor(Color::srgba(0.90, 0.96, 1., 0.86)),
                            BorderColor(cyan),
                            BorderRadius::all(Val::Px(12.)),
                        ))
                        .with_children(|button| {
                            button.spawn((
                                Node {
                                    width: Val::Px(34.),
                                    height: Val::Px(34.),
                                    ..default()
                                },
                                parcel_icon,
                            ));
                        });
                    } else {
                        root.spawn((slot_node, parcel_icon));
                    }
                }
            }
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(20. * scale),
                    right: Val::Px(20. * scale),
                    bottom: Val::Px(22. * scale),
                    height: Val::Px(dock_h),
                    padding: UiRect::all(Val::Px(if compact_map {
                        4. * scale
                    } else {
                        18. * scale
                    })),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(if compact_map { 0. } else { 10. * scale }),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.025, 0.10, 0.29, 0.24)),
                BorderColor(Color::srgba(0.56, 0.87, 1., 0.30)),
                BorderRadius::all(Val::Px(15. * scale)),
            ))
            .with_children(|dock| {
                if !compact_map {
                    label(dock, art, "航线指令", 22. * font_scale, Color::WHITE);
                    label(
                        dock,
                        art,
                        if g.feedback.is_empty() {
                            &prompt
                        } else {
                            &g.feedback
                        },
                        16. * font_scale,
                        cyan,
                    );
                }
                dock.spawn(Node {
                    width: Val::Percent(100.),
                    height: if compact_map {
                        Val::Px(choice_height)
                    } else {
                        Val::Auto
                    },
                    flex_grow: if compact_map { 0. } else { 1. },
                    flex_wrap: if compact_map {
                        FlexWrap::NoWrap
                    } else {
                        FlexWrap::Wrap
                    },
                    align_content: AlignContent::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(5. * scale),
                    row_gap: Val::Px(5. * scale),
                    ..default()
                })
                .with_children(|actions| {
                    for (text, action) in &choices {
                        if compact_map {
                            let icon = match action {
                                CourierAction::Refuel => &art.courier_fuel,
                                CourierAction::Navigation => &art.courier_navigation,
                                CourierAction::Repair => &art.courier_repair,
                                CourierAction::Candy => &art.courier_candy,
                                _ => &art.courier_parcel,
                            };
                            let mut tool_icon = ImageNode::new(icon.clone());
                            tool_icon.image_mode = NodeImageMode::Stretch;
                            actions
                                .spawn((
                                    Button,
                                    Action::Courier(*action),
                                    Node {
                                        width: Val::Px(choice_width),
                                        height: Val::Px(choice_height),
                                        flex_direction: FlexDirection::Column,
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        row_gap: Val::Px(1.),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.10, 0.37, 0.68, 0.34)),
                                    BorderRadius::all(Val::Px(10.)),
                                ))
                                .with_children(|b| {
                                    b.spawn((
                                        Node {
                                            width: Val::Px(34.),
                                            height: Val::Px(34.),
                                            ..default()
                                        },
                                        tool_icon,
                                    ));
                                    label(b, art, text, 12. * font_scale, Color::WHITE);
                                });
                        } else {
                            actions
                                .spawn((
                                    Button,
                                    Action::Courier(*action),
                                    Node {
                                        width: Val::Px(choice_width),
                                        height: Val::Px(choice_height),
                                        justify_content: JustifyContent::Center,
                                        align_items: AlignItems::Center,
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.10, 0.37, 0.68)),
                                    BorderRadius::all(Val::Px(22. * scale)),
                                ))
                                .with_children(|b| {
                                    label(b, art, text, 18. * font_scale, Color::WHITE)
                                });
                        }
                    }
                });
                if compact_map {
                    let can_fly = g
                        .selected_planet
                        .is_some_and(|planet| g.planet != Some(planet));
                    let flight_width = (width - 56. * scale).max(120.);
                    if can_fly {
                        button(
                            dock,
                            art,
                            "▶  开始飞行",
                            Action::Courier(CourierAction::StartFlight),
                            flight_width,
                            44.,
                            Color::srgb(1., 0.75, 0.20),
                            Color::srgb(0.27, 0.16, 0.05),
                        );
                    } else {
                        dock.spawn((
                            Node {
                                width: Val::Px(flight_width),
                                height: Val::Px(44.),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.48, 0.58, 0.70, 0.82)),
                            BorderRadius::all(Val::Px(18. * scale)),
                        ))
                        .with_children(|b| {
                            label(b, art, "▶  先选择目的星球", 14. * font_scale, Color::WHITE)
                        });
                    }
                }
            });
        });
}

fn courier_image(
    parent: &mut ChildSpawnerCommands,
    texture: &Handle<Image>,
    left: f32,
    top: f32,
    width: f32,
    height: f32,
) {
    let mut image = ImageNode::new(texture.clone());
    image.image_mode = NodeImageMode::Stretch;
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top: Val::Px(top),
            width: Val::Px(width),
            height: Val::Px(height),
            ..default()
        },
        image,
    ));
}

fn courier_resources(
    root: &mut ChildSpawnerCommands,
    art: &Art,
    g: &CourierGame,
    sx: f32,
    sy: f32,
    size: f32,
    bottom_overflow: f32,
) {
    // Place the fuel meter in the open header gap between the chapter banner
    // and parcel counter, keeping the title artwork visible.
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(1090. * sx),
            top: Val::Px(22. * sy),
            width: Val::Px(240. * sx),
            height: Val::Px(74. * sy),
            padding: UiRect::horizontal(Val::Px(13. * sx)),
            align_items: AlignItems::Center,
            column_gap: Val::Px(10. * sx),
            border: UiRect::all(Val::Px(3. * size)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.04, 0.17, 0.42, 0.94)),
        BorderColor(Color::srgb(0.34, 0.65, 1.)),
        BorderRadius::all(Val::Px(25. * size)),
    ))
    .with_children(|hud| {
        let mut fuel = ImageNode::new(art.courier_fuel.clone());
        fuel.image_mode = NodeImageMode::Stretch;
        hud.spawn((
            Node {
                width: Val::Px(45. * sx),
                height: Val::Px(48. * sy),
                ..default()
            },
            fuel,
        ));
        hud.spawn(Node {
            flex_direction: FlexDirection::Column,
            flex_grow: 1.,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(4. * sy),
            ..default()
        })
        .with_children(|stats| {
            label(
                stats,
                art,
                format!("燃料 {}/8", g.fuel),
                21. * size,
                Color::WHITE,
            );
            stats
                .spawn((
                    Node {
                        width: Val::Percent(100.),
                        height: Val::Px(10. * sy),
                        column_gap: Val::Px(2. * sx),
                        padding: UiRect::all(Val::Px(2. * size)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.18, 0.33, 0.54)),
                    BorderRadius::all(Val::Px(5. * size)),
                ))
                .with_children(|bar| {
                    for i in 0..8 {
                        bar.spawn((
                            Node {
                                width: Val::Percent(12.5),
                                height: Val::Percent(100.),
                                flex_grow: if i == 7 { 0. } else { 1. },
                                ..default()
                            },
                            BackgroundColor(if i < g.fuel as usize {
                                Color::srgb(0.23, 0.87, 0.64)
                            } else {
                                Color::srgb(0.38, 0.49, 0.64)
                            }),
                            BorderRadius::all(Val::Px(3. * size)),
                        ));
                    }
                });
        });
    });

    // Four compact action icons sit at the safe bottom edge rather than in a
    // tall side card: refuel, navigation, repair, and energy candy.
    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            // Keep the lower-right candy planet and its parcel hit targets
            // clear; the map's left lower quadrant is intentionally empty.
            left: Val::Px(20. * sx),
            bottom: Val::Px(14. * sy + bottom_overflow),
            width: Val::Px(470. * sx),
            height: Val::Px(108. * sy),
            padding: UiRect::horizontal(Val::Px(10. * sx)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: Val::Px(5. * sx),
            border: UiRect::all(Val::Px(3. * size)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.04, 0.17, 0.42, 0.88)),
        BorderColor(Color::srgb(0.34, 0.65, 1.)),
        BorderRadius::all(Val::Px(28. * size)),
    ))
    .with_children(|dock| {
        for (icon, name, action, count) in [
            (&art.courier_fuel, "补给", CourierAction::Refuel, 0),
            (
                &art.courier_navigation,
                "导航",
                CourierAction::Navigation,
                g.tools[0],
            ),
            (
                &art.courier_repair,
                "修理",
                CourierAction::Repair,
                g.tools[1],
            ),
            (&art.courier_candy, "能量", CourierAction::Candy, g.tools[2]),
        ] {
            courier_tool_button(
                dock,
                art,
                icon,
                name,
                count,
                action,
                sx * 0.72,
                sy * 0.72,
                size * 0.82,
            );
        }
    });
}

fn courier_tool_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    icon: &Handle<Image>,
    name: &str,
    _count: u8,
    action: CourierAction,
    sx: f32,
    sy: f32,
    size: f32,
) {
    parent
        .spawn((
            Button,
            Action::Courier(action),
            Node {
                width: Val::Px(98. * sx),
                height: Val::Px(126. * sy),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(0. * sy),
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|button| {
            let mut image = ImageNode::new(icon.clone());
            image.image_mode = NodeImageMode::Stretch;
            button.spawn((
                Node {
                    width: Val::Px(86. * sx),
                    height: Val::Px(86. * sy),
                    ..default()
                },
                image,
            ));
            label(button, art, name, 17. * size, NAVY);
        });
}

fn courier_planet(
    root: &mut ChildSpawnerCommands,
    art: &Art,
    g: &CourierGame,
    planet: usize,
    _name: &str,
    left: f32,
    top: f32,
    width: f32,
    height: f32,
    sx: f32,
    sy: f32,
) {
    let delivered = (0..2).filter(|i| g.delivered[planet * 2 + *i]).count();
    let size = sx.min(sy);
    let selected = g.selected_planet == Some(planet);
    let (name_art, name_width, name_height) = match planet {
        0 => (&art.courier_moon_name, 75., 35.),
        1 => (&art.courier_blueberry_name, 88., 31.),
        _ => (&art.courier_candy_name, 83., 34.),
    };
    root.spawn((
        Button,
        Action::Courier(CourierAction::Planet(planet)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top: Val::Px(top),
            width: Val::Px(width),
            height: Val::Px(height),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ))
    .with_children(|card| {
        card.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16. * sx),
                top: Val::Px(38. * sy),
                width: Val::Px(186. * sx),
                height: Val::Px(64. * sy),
                border: UiRect::all(Val::Px(2. * size)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.94, 0.98, 1.)),
            BorderColor(Color::srgb(0.28, 0.51, 0.82)),
            BorderRadius::all(Val::Px(17. * size)),
        ));
        card.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(5. * sx),
                top: Val::Px(0.),
                width: Val::Px(208. * sx),
                height: Val::Px(53. * sy),
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(8. * sx),
                border: UiRect::all(Val::Px(3. * size)),
                ..default()
            },
            BackgroundColor(Color::WHITE),
            BorderColor(if selected {
                Color::srgb(1., 0.72, 0.16)
            } else {
                Color::srgb(0.20, 0.43, 0.75)
            }),
            BorderRadius::all(Val::Px(28. * size)),
        ))
        .with_children(|header| {
            let mut name = ImageNode::new(name_art.clone());
            name.image_mode = NodeImageMode::Stretch;
            header.spawn((
                Node {
                    width: Val::Px(name_width * sx),
                    height: Val::Px(name_height * sy),
                    ..default()
                },
                name,
            ));
            label(header, art, format!("{delivered}/2"), 22. * size, NAVY);
        });
        card.spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(20. * sx),
            top: Val::Px(50. * sy),
            width: Val::Px(178. * sx),
            height: Val::Px(46. * sy),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: Val::Px(5. * sx),
            ..default()
        })
        .with_children(|slots| {
            for i in 0..2 {
                if g.delivered[planet * 2 + i] {
                    let mut parcel = ImageNode::new(art.courier_parcel_slot.clone());
                    parcel.image_mode = NodeImageMode::Stretch;
                    slots.spawn((
                        Node {
                            width: Val::Px(42. * sx),
                            height: Val::Px(38. * sy),
                            ..default()
                        },
                        parcel,
                    ));
                } else {
                    let mut empty = ImageNode::new(art.courier_empty_slot.clone());
                    empty.image_mode = NodeImageMode::Stretch;
                    slots.spawn((
                        Node {
                            width: Val::Px(39. * sx),
                            height: Val::Px(39. * sy),
                            ..default()
                        },
                        empty,
                    ));
                }
            }
        });
    });
}

fn courier_station_button(
    root: &mut ChildSpawnerCommands,
    art: &Art,
    sx: f32,
    sy: f32,
    _size: f32,
) {
    courier_image(
        root,
        &art.courier_station,
        786. * sx,
        414. * sy,
        134. * sx,
        69. * sy,
    );
    root.spawn((
        Button,
        Action::Courier(CourierAction::Refuel),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(794. * sx),
            top: Val::Px(421. * sy),
            width: Val::Px(122. * sx),
            height: Val::Px(54. * sy),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));
}

fn courier_panel(
    root: &mut ChildSpawnerCommands,
    art: &Art,
    g: &CourierGame,
    sx: f32,
    sy: f32,
    size: f32,
) {
    if matches!(g.stage, CourierStage::Route(_)) {
        courier_image(
            root,
            &art.courier_route_card,
            1318. * sx,
            123. * sy,
            346. * sx,
            548. * sy,
        );
        for (left, top, width, height, action) in [
            (1345., 464., 300., 84., CourierAction::SafeRoute),
            (1345., 558., 300., 86., CourierAction::ChallengeRoute),
        ] {
            root.spawn((
                Button,
                Action::Courier(action),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(left * sx),
                    top: Val::Px(top * sy),
                    width: Val::Px(width * sx),
                    height: Val::Px(height * sy),
                    ..default()
                },
                BackgroundColor(Color::NONE),
            ));
        }
        return;
    }

    // Map navigation should stay a small overlay on the star field. Keep the
    // larger panel only for question/event stages that need room for answers.
    let map_stage = matches!(g.stage, CourierStage::Map);
    let panel_width = (if map_stage { 296. } else { 336. }) * sx;
    let panel_height = (if map_stage { 390. } else { 538. }) * sy;
    let inner_width = panel_width - 34. * sx;

    root.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(16. * sx),
            top: Val::Px(130. * sy),
            width: Val::Px(panel_width),
            height: Val::Px(panel_height),
            padding: UiRect::all(Val::Px(15. * size)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(8. * sy),
            overflow: Overflow::clip(),
            border: UiRect::all(Val::Px(5. * size)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.99, 0.98, 1., 0.98)),
        BorderColor(Color::srgb(0.62, 0.51, 0.96)),
        BorderRadius::all(Val::Px(28. * size)),
    ))
    .with_children(|p| {
        let title = match g.stage {
            CourierStage::Route(_) => "陨石带",
            CourierStage::Map if g.selected_planet.is_some() && g.selected_planet != g.planet => {
                "航线目的地"
            }
            CourierStage::Map if g.planet.is_some() => "星球送货清单",
            CourierStage::Map => "星图导航",
            CourierStage::Event(_) => "陨石带挑战",
            CourierStage::Delivery(_) => "包裹挑战",
            CourierStage::Supply => "补给站",
            CourierStage::Final => "终点包裹",
            CourierStage::Complete => "本章完成！",
        };
        p.spawn((
            Node {
                width: Val::Percent(100.),
                height: Val::Px(51. * sy),
                min_height: Val::Px(51. * sy),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.34, 0.27, 0.73)),
            BorderRadius::all(Val::Px(18. * size)),
        ))
        .with_children(|h| label(h, art, title, 25. * size, Color::WHITE));

        match g.stage {
            CourierStage::Route(_) => {
                courier_panel_art(p, art, inner_width, 220. * sy);
                label(p, art, "绕行更安全，穿越可收集星星", 16.5 * size, NAVY);
                button(
                    p,
                    art,
                    "绕行 · 燃料-1",
                    Action::Courier(CourierAction::SafeRoute),
                    inner_width,
                    82. * sy,
                    Color::srgb(0.10, 0.54, 0.92),
                    Color::WHITE,
                );
                button(
                    p,
                    art,
                    "穿越 · 挑战",
                    Action::Courier(CourierAction::ChallengeRoute),
                    inner_width,
                    82. * sy,
                    Color::srgb(0.98, 0.68, 0.12),
                    Color::srgb(0.28, 0.17, 0.02),
                );
            }
            CourierStage::Event(planet) => {
                let q = g.event_question(planet);
                courier_panel_art(p, art, inner_width, 135. * sy);
                label(p, art, q.prompt, 17. * size, INK);
                for (i, t) in q.choices.iter().enumerate() {
                    button(
                        p,
                        art,
                        t.clone(),
                        Action::Courier(CourierAction::EventAnswer(i)),
                        inner_width,
                        44. * sy,
                        Color::srgb(0.20, 0.57, 0.87),
                        Color::WHITE,
                    );
                }
                button(
                    p,
                    art,
                    "修理箱：安全通过",
                    Action::Courier(CourierAction::Repair),
                    inner_width,
                    42. * sy,
                    Color::srgb(0.77, 0.37, 0.56),
                    Color::WHITE,
                );
            }
            CourierStage::Delivery(slot) => {
                let q = g.question(slot);
                label(
                    p,
                    art,
                    format!("第{}件包裹", slot % 3 + 1),
                    15. * size,
                    MUTED,
                );
                label(p, art, q.prompt, 19. * size, INK);
                for (i, t) in q.choices.iter().enumerate() {
                    button(
                        p,
                        art,
                        t.clone(),
                        Action::Courier(CourierAction::Answer(i)),
                        inner_width,
                        47. * sy,
                        Color::srgb(0.13, 0.55, 0.89),
                        Color::WHITE,
                    );
                }
                button(
                    p,
                    art,
                    "给我一点提示",
                    Action::Courier(CourierAction::Hint),
                    inner_width,
                    40. * sy,
                    Color::srgb(0.61, 0.48, 0.81),
                    Color::WHITE,
                );
            }
            CourierStage::Supply => {
                label(
                    p,
                    art,
                    "补给站问题：2 + 3 单位燃料是多少？",
                    18. * size,
                    INK,
                );
                for (i, t) in ["4 格", "5 格", "6 格"].iter().enumerate() {
                    button(
                        p,
                        art,
                        *t,
                        Action::Courier(CourierAction::SupplyAnswer(i)),
                        inner_width,
                        48. * sy,
                        Color::srgb(0.16, 0.61, 0.79),
                        Color::WHITE,
                    );
                }
            }
            CourierStage::Final => {
                label(
                    p,
                    art,
                    "三颗星球的包裹都送到了！终点信号指向哪颗星球？",
                    18. * size,
                    INK,
                );
                for (i, t) in ["糖果星", "蓝莓星", "月球站"].iter().enumerate() {
                    button(
                        p,
                        art,
                        *t,
                        Action::Courier(CourierAction::FinalAnswer(i)),
                        inner_width,
                        46. * sy,
                        Color::srgb(0.17, 0.59, 0.85),
                        Color::WHITE,
                    );
                }
            }
            CourierStage::Complete => {
                courier_panel_art(p, art, inner_width, 170. * sy);
                label(
                    p,
                    art,
                    "六件包裹全部送达，终点礼物也找到啦！",
                    18. * size,
                    INK,
                );
                button(
                    p,
                    art,
                    "开启下一章",
                    Action::Courier(CourierAction::NextChapter),
                    inner_width,
                    48. * sy,
                    Color::srgb(0.98, 0.66, 0.14),
                    Color::WHITE,
                );
            }
            CourierStage::Map => {
                if let Some(planet) = g.selected_planet.filter(|planet| g.planet != Some(*planet)) {
                    label(
                        p,
                        art,
                        format!("准备前往{}", ["月球站", "蓝莓星", "糖果星"][planet]),
                        20. * size,
                        INK,
                    );
                    courier_panel_art(p, art, inner_width, 112. * sy);
                    label(p, art, "选好航线后再消耗燃料。", 16. * size, MUTED);
                    button(
                        p,
                        art,
                        "开始飞行",
                        Action::Courier(CourierAction::StartFlight),
                        inner_width,
                        58. * sy,
                        Color::srgb(1., 0.75, 0.20),
                        Color::srgb(0.27, 0.16, 0.05),
                    );
                } else if let Some(planet) = g.planet {
                    label(
                        p,
                        art,
                        ["月球站", "蓝莓星", "糖果星"][planet],
                        20. * size,
                        INK,
                    );
                    for i in 0..2 {
                        let slot = planet * 2 + i;
                        if !g.delivered[slot] {
                            button(
                                p,
                                art,
                                format!("包裹 {} · 开始送件", i + 1),
                                Action::Courier(CourierAction::Delivery(slot)),
                                inner_width,
                                45. * sy,
                                Color::srgb(0.13, 0.55, 0.89),
                                Color::WHITE,
                            );
                        } else {
                            label(
                                p,
                                art,
                                format!("包裹 {} · 已送达 ✓", i + 1),
                                15. * size,
                                MUTED,
                            );
                        }
                    }
                    label(p, art, "选地图上的其他星球继续航行。", 14. * size, MUTED);
                } else {
                    courier_panel_art(p, art, inner_width, 148. * sy);
                    label(p, art, "点击地图上的星球，再开始飞行。", 17. * size, INK);
                }
            }
        }

        if !g.feedback.is_empty() && !matches!(g.stage, CourierStage::Route(_)) {
            label(
                p,
                art,
                &g.feedback,
                15. * size,
                Color::srgb(0.55, 0.27, 0.12),
            );
        }

        if !matches!(
            g.stage,
            CourierStage::Map | CourierStage::Route(_) | CourierStage::Complete
        ) {
            button(
                p,
                art,
                "返回星图",
                Action::Courier(CourierAction::Back),
                inner_width,
                38. * sy,
                Color::srgb(0.35, 0.42, 0.55),
                Color::WHITE,
            );
        }
    });
}

fn courier_panel_art(parent: &mut ChildSpawnerCommands, art: &Art, width: f32, height: f32) {
    let mut image = ImageNode::new(art.courier_asteroids.clone());
    image.image_mode = NodeImageMode::Stretch;
    parent.spawn((
        Node {
            width: Val::Px(width),
            height: Val::Px(height),
            min_height: Val::Px(height),
            ..default()
        },
        image,
        BorderRadius::all(Val::Px(18.)),
    ));
}
