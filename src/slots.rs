//! Free, offline fruit reels. Five free spins per round with a collectible fruit set.
use super::*;

const SYMBOLS: usize = 5;
const ROUND_SPINS: u32 = 5;
const REEL_SYMBOL_STEP: f32 = 84.;
const FRUITS: [&str; SYMBOLS] = ["樱桃", "柠檬", "葡萄", "橙子", "幸运 7"];
const STOP: [f32; 3] = [1.8, 2.3, 2.8];
const GOLD: Color = Color::srgb_u8(255, 227, 160);
const PURPLE: Color = Color::srgb_u8(75, 41, 57);
const DARK: Color = Color::srgb_u8(75, 41, 57);

pub(super) struct SlotsGame {
    locked: Option<usize>,
    collection: [bool; SYMBOLS],
    pub(super) spinning: bool,
    clock: f32,
    age: f32,
    prize_age: f32,
    offsets: [f32; 3],
    starts: [f32; 3],
    travels: [f32; 3],
    result: [usize; 3],
    prize: u32,
    turns: u32,
    seed: u64,
}
impl SlotsGame {
    #[cfg(debug_assertions)]
    pub(super) fn qa_state(&self) -> serde_json::Value {
        serde_json::json!({"locked": self.locked, "collected": self.collected(),
            "spinning": self.spinning, "turns": self.turns, "prize": self.prize})
    }
    pub(super) fn new() -> Self {
        Self {
            locked: None,
            collection: [false; SYMBOLS],
            spinning: false,
            clock: 0.,
            age: 0.,
            prize_age: 10.,
            offsets: [0., 1., 2.],
            starts: [0.; 3],
            travels: [0.; 3],
            result: [0, 1, 2],
            prize: 0,
            turns: 0,
            seed: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(519)
                | 1,
        }
    }
    fn random(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }
    fn multiplier(result: [usize; 3]) -> u32 {
        if result[0] == result[1] && result[1] == result[2] {
            [4, 5, 6, 8, 12][result[0]]
        } else if result[0] == result[1] || result[0] == result[2] || result[1] == result[2] {
            1
        } else {
            0
        }
    }
    fn collected(&self) -> usize {
        self.collection.iter().filter(|&&found| found).count()
    }
    pub(super) fn toggle_lock(&mut self, reel: usize) {
        if !self.spinning && (1..ROUND_SPINS).contains(&self.turns) && reel < 3 {
            self.locked = if self.locked == Some(reel) {
                None
            } else {
                Some(reel)
            };
        }
    }
    pub(super) fn new_round(&mut self) {
        if !self.spinning && self.turns >= ROUND_SPINS {
            self.turns = 0;
            self.locked = None;
            self.prize = 0;
        }
    }
    pub(super) fn spin(&mut self) {
        if self.spinning || self.turns >= ROUND_SPINS {
            return;
        }
        let mut results = std::array::from_fn(|_| (self.random() % SYMBOLS as u64) as usize);
        if let Some(reel) = self.locked {
            results[reel] = self.result[reel];
        }
        self.begin(results);
    }
    fn begin(&mut self, result: [usize; 3]) {
        self.result = result;
        self.clock = 0.;
        self.spinning = true;
        self.prize = 0;
        self.prize_age = 10.;
        for i in 0..3 {
            self.starts[i] = self.offsets[i].rem_euclid(SYMBOLS as f32);
            self.travels[i] = ((result[i] as f32 - self.starts[i]).rem_euclid(SYMBOLS as f32))
                + (4 + i) as f32 * SYMBOLS as f32;
            if self.locked == Some(i) {
                self.travels[i] = 0.;
            }
        }
    }
    pub(super) fn advance(&mut self, dt: f32) -> bool {
        let dt = dt.clamp(0., 0.1);
        self.age += dt;
        self.prize_age += dt;
        if !self.spinning {
            return false;
        }
        self.clock += dt;
        for i in 0..3 {
            let t = (self.clock / STOP[i]).clamp(0., 1.);
            self.offsets[i] = self.starts[i] + self.travels[i] * (1. - (1. - t).powi(3));
        }
        if self.clock >= STOP[2] {
            self.spinning = false;
            self.turns += 1;
            self.offsets = self.result.map(|n| n as f32);
            self.prize = Self::multiplier(self.result);
            if self.prize > 1 {
                self.collection[self.result[0]] = true;
            }
            self.locked = None;
            self.prize_age = 0.;
            return true;
        }
        false
    }
    pub(super) fn preview(&mut self, scene: &str) {
        match scene {
            "locked" => {
                self.result = [0, 1, 2];
                self.offsets = self.result.map(|n| n as f32);
                self.turns = 1;
                self.locked = Some(1);
            }
            "win" => self.begin([4, 4, 4]),
            "pair" => self.begin([0, 0, 1]),
            "spin" => self.begin([0, 2, 3]),
            "settled-win" => {
                self.result = [4, 4, 4];
                self.offsets = self.result.map(|n| n as f32);
                self.turns = 1;
                self.prize = 12;
                self.collection[4] = true;
                self.prize_age = 0.4;
            }
            "settled-pair" => {
                self.result = [0, 0, 1];
                self.offsets = self.result.map(|n| n as f32);
                self.turns = 1;
                self.prize = 1;
                self.prize_age = 4.;
            }
            _ => {}
        }
    }
}
#[derive(Component)]
pub(super) enum SlotsMotion {
    Fruit(usize, usize),
    Lamp(usize),
    Coin(usize),
    WinGlow,
}

fn rect(p: &mut ChildSpawnerCommands, x: f32, y: f32, w: f32, h: f32, c: Color, r: f32) {
    p.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(x),
            top: Val::Px(y),
            width: Val::Px(w),
            height: Val::Px(h),
            ..default()
        },
        BackgroundColor(c),
        BorderRadius::all(Val::Px(r)),
    ));
}
fn fruit(p: &mut ChildSpawnerCommands, image: &Handle<Image>) {
    p.spawn((
        Node {
            width: Val::Px(76.),
            height: Val::Px(104.),
            ..default()
        },
        ImageNode {
            image: image.clone(),
            image_mode: NodeImageMode::Auto,
            ..default()
        },
    ));
}

fn slots_geometry(width: f32, height: f32) -> (bool, f32, f32, f32, f32, f32, f32, f32) {
    let portrait = width < height;
    if portrait {
        // Keep both cabinet and collection panel inside the viewport on narrow phones.
        let margin = (width * 0.06).clamp(8., 24.);
        let cabinet_w = (width - margin * 2.).clamp(1., 900.);
        // Keep the reels as the main portrait stage and use the lower band for controls.
        let cabinet_h = (height * 0.62).clamp(220., 578.).min(height - 330.);
        let reel_scale = ((cabinet_h - 16.) / 470.).clamp(0.24, 1.);
        let reel_h = 380. * reel_scale;
        let side_y = 92. + cabinet_h + 10.;
        (
            true, cabinet_w, margin, side_y, cabinet_w, cabinet_h, reel_h, reel_scale,
        )
    } else {
        let cabinet_w = if width < 420. {
            ((width - 40.) * 0.45).clamp(130., 1100.)
        } else if width < 600. {
            ((width - 40.) * 0.52).clamp(140., 1100.)
        } else {
            ((width - 300.) * 0.82).clamp(220., 1100.)
        };
        let side_x = cabinet_w + 40.;
        let side_w = (width - side_x - 16.).max(80.);
        let cabinet_h = (height - 102.).clamp(120., 605.);
        let reel_scale = ((cabinet_h - 16.) / 470.).clamp(0.24, 1.);
        let reel_h = 380. * reel_scale;
        (
            false, cabinet_w, side_x, 92., side_w, cabinet_h, reel_h, reel_scale,
        )
    }
}

pub(super) fn slots_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    let g = &s.slots;
    let (portrait, cabinet_w, side_x, side_y, side_w, cabinet_h, reel_h, reel_scale) =
        slots_geometry(width, height);
    let reel_w = (cabinet_w - 76.) / 3.;
    let symbol_w = (96. * reel_scale).min((reel_w - 8.).max(8.));
    let reel_y = 120. * reel_scale;
    let compact_controls = height - side_y < 430.;
    let compact_header = width < 520.;
    let very_narrow_header = width < 300.;
    let header_button_width = if very_narrow_header {
        38.
    } else if compact_header {
        ((width - 208.) / 2.).clamp(54., 86.)
    } else {
        86.
    };
    let porcelain = Color::srgb_u8(255, 244, 218);
    let cobalt = Color::srgb_u8(75, 41, 57);
    let cherry = Color::srgb_u8(255, 185, 204);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
            BackgroundColor(porcelain),
        ))
        .with_children(|root| {
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(24.),
                right: Val::Px(24.),
                top: Val::Px(15.),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..row()
            })
            .with_children(|p| {
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|p| {
                    label(
                        p,
                        art,
                        if very_narrow_header {
                            "转转乐"
                        } else {
                            "水果转转乐"
                        },
                        if compact_header { 22. } else { 30. },
                        DARK,
                    );
                    if !very_narrow_header {
                        label(
                            p,
                            art,
                            if compact_header {
                                "每局免费五次 · 收集三连"
                            } else {
                                "每局免费转动五次 · 收集三连图案"
                            },
                            if compact_header { 11. } else { 13. },
                            PURPLE,
                        );
                    }
                });
                p.spawn(row()).with_children(|p| {
                    button(
                        p,
                        art,
                        if very_narrow_header {
                            "玩"
                        } else {
                            "怎么玩"
                        },
                        Action::Help,
                        header_button_width,
                        if compact_header { 34. } else { 44. },
                        PURPLE,
                        PAPER,
                    );
                    button(
                        p,
                        art,
                        if very_narrow_header {
                            "库"
                        } else {
                            "游戏库"
                        },
                        Action::Library,
                        header_button_width,
                        if compact_header { 34. } else { 44. },
                        PURPLE,
                        PAPER,
                    );
                });
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(if portrait { side_x } else { 24. }),
                    top: Val::Px(92.),
                    width: Val::Px(cabinet_w),
                    height: Val::Px(cabinet_h),
                    border: UiRect::all(Val::Px(5.)),
                    ..default()
                },
                BackgroundColor(cobalt),
                BorderColor(GOLD),
                BorderRadius::all(Val::Px(28.)),
            ))
            .with_children(|cab| {
                rect(
                    cab,
                    10.,
                    10.,
                    cabinet_w - 20.,
                    cabinet_h - 24.,
                    Color::srgb_u8(255, 227, 160),
                    22.,
                );
                cab.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(0.),
                    right: Val::Px(0.),
                    top: Val::Px(22. * reel_scale),
                    justify_content: JustifyContent::Center,
                    ..row()
                })
                .with_children(|p| label(p, art, "水果转转乐", 30. * reel_scale, cobalt));
                for i in 0..3 {
                    cab.spawn((
                        SlotsMotion::Lamp(i),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(32. + i as f32 * (reel_w + 6.) + reel_w / 2. - 7.),
                            top: Val::Px(70. * reel_scale),
                            width: Val::Px(14. * reel_scale),
                            height: Val::Px(14. * reel_scale),
                            ..default()
                        },
                        BackgroundColor(GOLD),
                        BorderRadius::all(Val::Px(10.)),
                    ));
                    cab.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(32. + i as f32 * (reel_w + 6.)),
                            top: Val::Px(reel_y - 30. * reel_scale),
                            width: Val::Px(reel_w),
                            height: Val::Px(reel_h),
                            overflow: Overflow::clip(),
                            border: UiRect::all(Val::Px(4.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(1., 0.96, 0.84)),
                        BorderColor(GOLD),
                        BorderRadius::all(Val::Px(14.)),
                    ))
                    .with_children(|reel| {
                        for symbol in 0..SYMBOLS {
                            reel.spawn((
                                SlotsMotion::Fruit(i, symbol),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px((reel_w - symbol_w) / 2.),
                                    width: Val::Px(symbol_w),
                                    height: Val::Px(104. * reel_scale),
                                    ..default()
                                },
                            ))
                            .with_children(|p| fruit(p, &art.slots_fruit_symbols[symbol]));
                        }
                        rect(
                            reel,
                            0.,
                            0.,
                            reel_w,
                            32. * reel_scale,
                            Color::srgba(0.05, 0.36, 0.37, 0.13),
                            0.,
                        );
                        rect(
                            reel,
                            0.,
                            168. * reel_scale,
                            reel_w,
                            32. * reel_scale,
                            Color::srgba(0.05, 0.36, 0.37, 0.13),
                            0.,
                        );
                    });
                }
                cab.spawn((
                    SlotsMotion::WinGlow,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(26.),
                        top: Val::Px(reel_y - 30. * reel_scale + (reel_h - 104. * reel_scale) / 2.),
                        width: Val::Px(cabinet_w - 64.),
                        height: Val::Px(104. * reel_scale),
                        border: UiRect::all(Val::Px(3.)),
                        ..default()
                    },
                    BorderColor(GOLD),
                    BorderRadius::all(Val::Px(10.)),
                    BackgroundColor(Color::NONE),
                ));
                for i in 0..24 {
                    cab.spawn((
                        SlotsMotion::Coin(i),
                        Node {
                            position_type: PositionType::Absolute,
                            width: Val::Px(13.),
                            height: Val::Px(13.),
                            ..default()
                        },
                        BackgroundColor(GOLD),
                        BorderRadius::all(Val::Px(10.)),
                    ));
                }
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(side_x),
                    top: Val::Px(side_y),
                    width: Val::Px(side_w),
                    height: if portrait {
                        Val::Px((height - side_y - 20.).max(180.))
                    } else {
                        Val::Auto
                    },
                    padding: UiRect::all(Val::Px(if compact_controls { 8. } else { 18. })),
                    flex_direction: FlexDirection::Column,
                    justify_content: if portrait {
                        JustifyContent::SpaceBetween
                    } else {
                        JustifyContent::FlexStart
                    },
                    row_gap: Val::Px(if compact_controls { 6. } else { 12. }),
                    ..default()
                },
                BackgroundColor(Color::srgb_u8(255, 252, 241)),
                BorderColor(Color::srgb_u8(232, 193, 117)),
                BorderRadius::all(Val::Px(22.)),
            ))
            .with_children(|side| {
                label(
                    side,
                    art,
                    if side_w < 150. {
                        format!("转动 {}/{}", ROUND_SPINS - g.turns, ROUND_SPINS)
                    } else {
                        format!("剩余转动  {}/{}", ROUND_SPINS - g.turns, ROUND_SPINS)
                    },
                    if side_w < 150. {
                        13.
                    } else if compact_controls {
                        18.
                    } else {
                        24.
                    },
                    cobalt,
                );
                side.spawn((
                    Node {
                        height: Val::Px(8.),
                        width: Val::Percent(100.),
                        ..default()
                    },
                    BackgroundColor(Color::srgb_u8(238, 224, 194)),
                    BorderRadius::all(Val::Px(8.)),
                ))
                .with_children(|track| {
                    track.spawn((
                        Node {
                            width: Val::Percent(
                                (g.turns as f32 / ROUND_SPINS as f32 * 100.).clamp(0., 100.),
                            ),
                            height: Val::Percent(100.),
                            ..default()
                        },
                        BackgroundColor(cherry),
                        BorderRadius::all(Val::Px(8.)),
                    ));
                });
                let message = if side_w < 150. && !g.spinning {
                    "锁列后再转动".to_owned()
                } else if g.spinning {
                    "转轮依次停下…".into()
                } else if g.prize > 1 {
                    format!("三连！已收集{}", FRUITS[g.result[0]])
                } else if g.turns == 0 {
                    "三列同图案，连成一线".into()
                } else {
                    "可以锁一列，再转动其他两列".into()
                };
                label(
                    side,
                    art,
                    message,
                    if compact_controls { 12. } else { 17. },
                    cobalt,
                );
                if !g.spinning && (1..ROUND_SPINS).contains(&g.turns) {
                    side.spawn(row()).with_children(|locks| {
                        for i in 0..3 {
                            let locked = g.locked == Some(i);
                            button(
                                locks,
                                art,
                                if locked {
                                    if side_w < 150. {
                                        "✓".to_owned()
                                    } else if side_w < 210. {
                                        format!("已锁{}", i + 1)
                                    } else {
                                        format!("已锁 {}", i + 1)
                                    }
                                } else {
                                    if side_w < 150. {
                                        "锁".to_owned()
                                    } else if side_w < 210. {
                                        format!("锁{}", i + 1)
                                    } else {
                                        format!("锁定 {}", i + 1)
                                    }
                                },
                                Action::SlotsLock(i),
                                (side_w - if compact_controls { 28. } else { 48. }) / 3.,
                                if compact_controls { 34. } else { 44. },
                                if locked { cobalt } else { porcelain },
                                if locked { PAPER } else { DARK },
                            );
                        }
                    });
                }
                if g.turns >= ROUND_SPINS {
                    button(
                        side,
                        art,
                        if side_w < 150. {
                            "再玩"
                        } else {
                            "再玩一局"
                        },
                        Action::SlotsNewRound,
                        side_w
                            - if portrait && !compact_controls {
                                36.
                            } else {
                                16.
                            },
                        if compact_controls { 42. } else { 60. },
                        cherry,
                        PAPER,
                    );
                } else if !g.spinning {
                    button(
                        side,
                        art,
                        if side_w < 150. {
                            "转动"
                        } else {
                            "开始转动"
                        },
                        Action::SlotsSpin,
                        side_w
                            - if portrait && !compact_controls {
                                36.
                            } else {
                                16.
                            },
                        if compact_controls { 42. } else { 60. },
                        cherry,
                        PAPER,
                    );
                }
                label(
                    side,
                    art,
                    format!("图鉴  {}/{}", g.collected(), SYMBOLS),
                    if side_w < 150. {
                        12.
                    } else if compact_controls {
                        15.
                    } else {
                        20.
                    },
                    cobalt,
                );
                side.spawn(Node {
                    width: Val::Percent(100.),
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: Val::Px(if compact_controls {
                        4.
                    } else if portrait {
                        5.
                    } else {
                        8.
                    }),
                    row_gap: Val::Px(if compact_controls { 4. } else { 8. }),
                    ..default()
                })
                .with_children(|collection| {
                    for (i, fruit) in FRUITS.iter().enumerate() {
                        collection
                            .spawn((
                                Node {
                                    min_width: Val::Px(if compact_controls {
                                        (side_w - 32.) / 3.
                                    } else if portrait {
                                        (side_w - 70.) / 3.
                                    } else {
                                        (side_w - 56.) / 2.
                                    }),
                                    padding: UiRect::axes(
                                        Val::Px(if compact_controls {
                                            4.
                                        } else if portrait {
                                            5.
                                        } else {
                                            8.
                                        }),
                                        Val::Px(if compact_controls { 2. } else { 6. }),
                                    ),
                                    ..default()
                                },
                                BackgroundColor(if g.collection[i] {
                                    Color::srgb_u8(252, 224, 173)
                                } else {
                                    Color::srgb_u8(241, 238, 227)
                                }),
                                BorderRadius::all(Val::Px(10.)),
                            ))
                            .with_children(|chip| {
                                label(
                                    chip,
                                    art,
                                    if g.collection[i] {
                                        format!("✓ {fruit}")
                                    } else {
                                        format!("○ {fruit}")
                                    },
                                    if compact_controls {
                                        11.
                                    } else if portrait {
                                        12.
                                    } else {
                                        15.
                                    },
                                    if g.collection[i] {
                                        cobalt
                                    } else {
                                        Color::srgb_u8(102, 88, 75)
                                    },
                                )
                            });
                    }
                });
            });
        });
}

pub(super) fn animate_slots(
    s: Res<Session>,
    layout: Res<Layout>,
    scale: Res<UiScale>,
    mut nodes: Query<(&SlotsMotion, &mut Node, Option<&mut BackgroundColor>)>,
) {
    if s.mode != GameMode::Slots || s.library_open {
        return;
    }
    let g = &s.slots;
    let (_, cabinet_w, _, _, _, _, reel_h, reel_scale) =
        slots_geometry(layout.width / scale.0, layout.height / scale.0);
    for (motion, mut node, color) in &mut nodes {
        match *motion {
            SlotsMotion::Fruit(reel, symbol) => {
                let mut relative = (symbol as f32 - g.offsets[reel]).rem_euclid(SYMBOLS as f32);
                if relative > 2.5 {
                    relative -= 5.;
                }
                node.top = Val::Px(
                    (reel_h - 104. * reel_scale) / 2. + relative * REEL_SYMBOL_STEP * reel_scale,
                );
            }
            SlotsMotion::Lamp(i) => {
                if let Some(mut c) = color {
                    c.0 = if g.spinning && g.clock < STOP[i] {
                        if ((g.age * 9.) as usize + i) % 2 == 0 {
                            GOLD
                        } else {
                            PURPLE
                        }
                    } else {
                        MINT
                    };
                }
            }
            SlotsMotion::WinGlow => {
                if let Some(mut c) = color {
                    c.0 = GOLD.with_alpha(
                        if !g.spinning
                            && (g.prize > 0 && SlotsGame::multiplier(g.result) > 1)
                            && g.prize_age < 2.
                        {
                            (g.prize_age * 12.).sin().abs() * 0.12
                        } else {
                            0.
                        },
                    );
                }
            }
            SlotsMotion::Coin(i) => {
                let t = g.prize_age - i as f32 * 0.025;
                node.display = if (g.prize > 0 && SlotsGame::multiplier(g.result) > 1)
                    && !g.spinning
                    && (0.0..1.8).contains(&t)
                {
                    Display::Flex
                } else {
                    Display::None
                };
                let angle = i as f32 * 2.399;
                node.left = Val::Px(cabinet_w * 0.5 + angle.cos() * t * 160.);
                node.top = Val::Px(180. + angle.sin() * t * 100. + t * t * 90.);
                node.width = Val::Px(4. + 9. * (t * 18.).cos().abs());
                if let Some(mut c) = color {
                    c.0 = GOLD.with_alpha((1.8 - t).clamp(0., 1.));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rewards_match_every_symbol_and_pair_position() {
        for (symbol, m) in [4, 5, 6, 8, 12].into_iter().enumerate() {
            assert_eq!(SlotsGame::multiplier([symbol; 3]), m);
        }
        for result in [[0, 0, 1], [0, 1, 0], [1, 0, 0]] {
            assert_eq!(SlotsGame::multiplier(result), 1);
        }
        assert_eq!(SlotsGame::multiplier([0, 1, 2]), 0);
    }
    #[test]
    fn last_spin_settles_and_unlocks_the_next_round() {
        let mut game = SlotsGame::new();
        game.turns = ROUND_SPINS - 1;
        game.begin([4; 3]);
        for _ in 0..30 {
            game.advance(0.1);
        }
        assert_eq!(game.turns, ROUND_SPINS);
        assert!(game.collection[4]);
        game.spin();
        assert!(!game.spinning);
        game.new_round();
        assert_eq!(game.turns, 0);
        assert!(game.collection[4]);
    }
}
