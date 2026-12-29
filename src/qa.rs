//! Opt-in offscreen verification. Compiled only in debug builds, with isolated saves.
//! Visible action centers map to UI interactions; raw game gestures use synthetic touches.
use super::*;
use std::collections::VecDeque;

fn requested_landscape_capture() -> bool {
    std::env::var("MAGNET_QA_SIZE")
        .ok()
        .and_then(|size| {
            let (w, h) = size.split_once('x')?;
            Some(w.parse::<f32>().ok()? > h.parse::<f32>().ok()?)
        })
        .unwrap_or(false)
}
fn requested_portrait_capture() -> bool {
    std::env::var("MAGNET_QA_SIZE")
        .ok()
        .and_then(|size| {
            let (w, h) = size.split_once('x')?;
            Some(w.parse::<f32>().ok()? < h.parse::<f32>().ok()?)
        })
        .unwrap_or(false)
}

pub(super) fn enabled() -> bool {
    std::env::var_os("MAGNET_QA").is_some() && std::env::var_os("MAGNET_CAPTURE").is_some()
}
pub(super) struct QaPlugin;
impl Plugin for QaPlugin {
    fn build(&self, app: &mut App) {
        if !enabled() {
            return;
        }
        assert!(
            std::env::var_os("MAGNET_SAVE_DIR").is_some(),
            "QA requires an isolated save directory"
        );
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(
                if std::env::var("MAGNET_START_GAME").as_deref() == Ok("train") {
                    1. / 10.
                } else if std::env::var_os("MAGNET_RABBIT_LONG_QA").is_some() {
                    1. / 20.
                } else {
                    1. / 30.
                },
            ),
        ))
        .init_resource::<Qa>()
        .add_systems(
            Update,
            resize.after(sync_game_orientation).before(layout_camera),
        )
        .add_systems(
            PreUpdate,
            input
                .after(bevy::input::InputSystem)
                .before(bevy::ui::UiSystem::Focus),
        )
        .add_systems(
            Update,
            offscreen_button_input
                .before(honey_screen_input)
                .before(mine_board_input)
                .before(buttons),
        )
        .add_systems(Update, observe.after(capture_preview));
    }
}
fn resize(s: Res<Session>, mut windows: Query<&mut Window, With<PrimaryWindow>>) {
    if let Ok(size) = std::env::var("MAGNET_QA_SIZE") {
        if let Some((mut w, mut h)) = size
            .split_once('x')
            .and_then(|(w, h)| Some((w.parse::<f32>().ok()?, h.parse::<f32>().ok()?)))
        {
            // A portrait game still returns to the landscape library on device.
            if s.library_open && h > w {
                std::mem::swap(&mut w, &mut h);
            }
            if let Ok(mut window) = windows.single_mut() {
                if (window.width() - w).abs() > 0.5 || (window.height() - h).abs() > 0.5 {
                    window.resolution.set(w, h);
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Area {
    Window,
    Forest,
    Sokoban,
    Bomber,
    BomberFire,
    Tank,
    Fire,
    Bubble,
    Garden,
}
#[derive(Clone)]
enum QaStep {
    WindowSize(f32, f32),
    VisualFit,
    Click(Action),
    Hold(Action, u32),
    ReorderLibrary(GameMode, Option<GameMode>, bool),
    LibraryScroll(f32),
    Optional(Action),
    Point(Area, Vec2, Vec2, u32),
    Keys(Vec<KeyCode>, u32),
    RabbitRunUntil(f32),
    BuildCell,
    WogBuild(u32),
    WogTapNoAttach,
    BpTapCell(usize, usize),
    BuilderPlace([i32; 3]),
    CloudPlace(usize),
    CloudPosition([i32; 2]),
    RevealAllSafe,
    MineTargetFlag,
    FruitSlice,
    FruitBombHit,
    FruitFailure,
    ArcadeDrain,
    AssaultReset,
    GardenDefeat,
    GardenShowcase,
    CdAction(carrot_defense_ui::CarrotDefenseAction),
    ContraAction(contra_ui::ContraAction),
    BcAction(battle_city_ui::BattleCityAction),
    MsAction(metal_slug_ui::MetalSlugAction),
    CdinoAction(cadillacs_dinosaurs_ui::CdinoAction),
    KovAction(kov_ui::KovAction),
    MarioAction(mario_ui::MarioAction),
    UiRefresh,
    Wait(u32),
    Check(&'static str, fn(&Session) -> bool),
    ForestCheck(&'static str, fn(&ForestTrain) -> bool),
    Shot(&'static str),
    Help,
    Library,
    SelectFromLibrary,
}
#[derive(Resource, Default)]
struct Qa {
    initialized: bool,
    frame: u32,
    remaining: u32,
    steps: VecDeque<QaStep>,
    active: Option<QaStep>,
    point: Option<Vec2>,
    drag_points: Option<(Vec2, Vec2)>,
    mode: Option<GameMode>,
    records: Vec<serde_json::Value>,
    root: PathBuf,
    pending_shot: Option<&'static str>,
    failed: bool,
    mine_target: Option<usize>,
    exit_frame: Option<u32>,
    select_attempts: u32,
}
fn click(steps: &mut VecDeque<QaStep>, a: Action) {
    steps.push_back(QaStep::Click(a));
}
fn check(steps: &mut VecDeque<QaStep>, name: &'static str, f: fn(&Session) -> bool) {
    steps.push_back(QaStep::Check(name, f));
}
fn selected_math_level(s: &Session) -> bool {
    std::env::var("MAGNET_QA_MATH_LEVEL")
        .ok()
        .and_then(|value| value.parse::<usize>().ok())
        .is_some_and(|level| s.math.level == level && !s.math.choosing_level)
}
fn bomber_moved_from_spawn(s: &Session) -> bool {
    s.bomber.player != (2, 8)
}
fn scenario(s: &Session) -> VecDeque<QaStep> {
    use Action::*;
    if let Some(run) = std::env::var_os("MAGNET_QA_LIBRARY_ORDER") {
        let mut steps = VecDeque::from([QaStep::Wait(35)]);
        if !s.library_open {
            steps.extend([QaStep::Library, QaStep::Wait(15)]);
        }
        if run == "reload" {
            check(&mut steps, "重启后保留排序", |s| {
                s.library_open && LibraryOrder::load().0.first() == Some(&GameMode::Tetris)
            });
            click(&mut steps, SelectGame(GameMode::Tetris));
            check(&mut steps, "轻点卡片打开游戏", |s| {
                !s.library_open && s.mode == GameMode::Tetris
            });
            return steps;
        }
        steps.push_back(QaStep::ReorderLibrary(
            GameMode::Tetris,
            Some(GameMode::ForestTrain),
            false,
        ));
        check(
            &mut steps,
            "长按拖动，方块消消乐排到第一位",
            |s| s.library_open && LibraryOrder::load().0.first() == Some(&GameMode::Tetris),
        );
        steps.push_back(QaStep::Shot("library-reordered"));
        steps.push_back(QaStep::ReorderLibrary(GameMode::ForestTrain, None, true));
        check(
            &mut steps,
            "触摸拖到下边缘时自动滚动，可跨行移动",
            |s| {
                let order = LibraryOrder::load();
                s.library_open
                    && order.0.first() == Some(&GameMode::Tetris)
                    && order
                        .0
                        .iter()
                        .position(|&mode| mode == GameMode::ForestTrain)
                        .is_some_and(|index| index >= 12)
            },
        );
        return steps;
    }
    if s.mode == GameMode::ForestTrain {
        return forest_scenario();
    }
    if s.mode == GameMode::CloudBridge {
        return cloud_walk_scenario(s);
    }
    if builder_mode(s) {
        return puzzle_scenario(s);
    }
    // Let large backgrounds, sprites, and CJK text atlases finish loading before
    // recording the first visual baseline. Later interaction shots already have
    // additional frames and otherwise look complete.
    let mut p = if s.mode == GameMode::PixelAssault {
        VecDeque::from([
            QaStep::Wait(120),
            QaStep::UiRefresh,
            QaStep::Wait(3),
            QaStep::Shot("initial"),
            QaStep::Wait(3),
            QaStep::AssaultReset,
        ])
    } else if s.mode == GameMode::TankBattle {
        VecDeque::from([
            QaStep::Wait(120),
            QaStep::UiRefresh,
            QaStep::Wait(3),
            QaStep::Shot("initial"),
        ])
    } else {
        VecDeque::from([QaStep::Wait(120), QaStep::Shot("initial")])
    };
    if matches!(
        s.mode,
        GameMode::CloudBridge
            | GameMode::FruitArcade
            | GameMode::SpaceCourier
            | GameMode::BubbleBomber
            | GameMode::Snake
    ) {
        p.push_back(QaStep::VisualFit);
    }
    match s.mode {
        GameMode::ForestTrain => unreachable!(),
        GameMode::GoldRunner => {
            p.push_back(QaStep::Keys(vec![KeyCode::KeyX], 1));
            check(&mut p, "向右挖坑", |s| s.gold_runner.qa_holes() == 1);
            p.push_back(QaStep::Shot("digging"));
            p.push_back(QaStep::Keys(vec![KeyCode::ArrowRight], 16));
            p.push_back(QaStep::Wait(24));
            check(&mut p, "进入挖开的坑后自然下落", |s| {
                s.gold_runner.qa_position().y > 740.
            });
            p.push_back(QaStep::Keys(vec![KeyCode::KeyR], 1));
            p.push_back(QaStep::Keys(vec![KeyCode::ArrowLeft], 21));
            p.push_back(QaStep::Keys(vec![KeyCode::ArrowUp], 28));
            check(&mut p, "梯子向上爬到上一层", |s| {
                s.gold_runner.qa_position().y < 530.
            });
            p.push_back(QaStep::Shot("climbed"));
            p.push_back(QaStep::Keys(vec![KeyCode::KeyR], 1));
            p.push_back(QaStep::Point(
                Area::Window,
                Vec2::new(0.155, 0.865),
                Vec2::new(0.155, 0.865),
                15,
            ));
            check(&mut p, "长按屏幕方向键", |s| {
                s.gold_runner.qa_position().x > 710.
            });
            p.push_back(QaStep::Point(
                Area::Window,
                Vec2::new(0.84, 0.89),
                Vec2::new(0.84, 0.89),
                1,
            ));
            check(&mut p, "屏幕左挖按钮", |s| {
                s.gold_runner.qa_holes() == 1
            });
            click(&mut p, GoldToggle);
            check(&mut p, "暂停", |s| {
                s.gold_runner.state == GoldState::Paused
            });
            p.push_back(QaStep::Shot("paused"));
            click(&mut p, GoldToggle);
            click(&mut p, GoldToggle);
            click(&mut p, GoldReset);
            check(&mut p, "重开复位", |s| {
                s.gold_runner.lives == 3
                    && s.gold_runner.collected == 0
                    && s.gold_runner.qa_holes() == 0
            });
            click(&mut p, GoldToggle);
        }
        GameMode::Descent => {
            let landscape_touch = std::env::var("MAGNET_QA_SIZE")
                .ok()
                .and_then(|size| {
                    let (width, height) = size.split_once('x')?;
                    Some(width.parse::<u32>().ok()? > height.parse::<u32>().ok()?)
                })
                .unwrap_or(true);
            let left_control = if landscape_touch {
                Vec2::new(0.07, 0.865)
            } else {
                Vec2::new(0.137, 0.88)
            };
            click(&mut p, DescentStart);
            check(&mut p, "开始挑战", |s| {
                s.descent.state == DescentState::Playing
            });
            p.push_back(QaStep::Keys(vec![KeyCode::ArrowRight], 20));
            check(&mut p, "键盘向右移动", |s| s.descent.qa_x() > 550.);
            p.push_back(QaStep::Shot("playing"));
            click(&mut p, DescentToggle);
            check(&mut p, "暂停", |s| {
                s.descent.state == DescentState::Paused
            });
            p.push_back(QaStep::Shot("paused"));
            click(&mut p, DescentToggle);
            p.push_back(QaStep::Point(Area::Window, left_control, left_control, 20));
            check(&mut p, "按住屏幕左方向键", |s| {
                s.descent.qa_x() < 500.
            });
            p.push_back(QaStep::Keys(vec![KeyCode::KeyR], 1));
            check(&mut p, "重新开局", |s| {
                s.descent.floor == 1 && s.descent.state == DescentState::Playing
            });
            p.push_back(QaStep::Wait(180));
            check(&mut p, "顶部尖刺结束与纪录保存", |s| {
                s.descent.state == DescentState::Over
                    && save_directory().join("descent-best.txt").exists()
            });
            p.push_back(QaStep::Shot("over"));
            click(&mut p, DescentStart);
            click(&mut p, DescentToggle);
        }
        GameMode::Island | GameMode::CloudBridge | GameMode::FreeBuild => {
            if builder_mode(s) {
                click(&mut p, Build);
                p.push_back(QaStep::Shot("building"));
            }
            click(&mut p, Material(crate::game::Material::Stone));
            check(&mut p, "材料切换", |s| {
                s.material == crate::game::Material::Stone
            });
            p.push_back(QaStep::BuildCell);
            check(&mut p, "实际搭建", |s| !s.undo.is_empty());
            p.push_back(QaStep::Shot("placed"));
            click(&mut p, Undo);
            check(&mut p, "撤销搭建", |s| s.undo.is_empty());
            if s.mode == GameMode::CloudBridge {
                click(&mut p, Code);
                for _ in 0..16 {
                    click(&mut p, Add(Instruction::Forward));
                }
                p.push_back(QaStep::VisualFit);
                p.push_back(QaStep::Shot("full-program"));
                click(&mut p, Run);
                check(&mut p, "运行指令", |s| s.runner.is_some());
                click(&mut p, Build);
                check(&mut p, "搭建世界有效", |s| s.work.world.validate());
            } else {
                check(&mut p, "自动保存", |s| {
                    s.work.world.validate() && save_directory().join("island-v1.json").exists()
                });
                if s.mode == GameMode::Island {
                    click(&mut p, Code);
                    p.push_back(QaStep::Shot("programming"));
                    click(&mut p, Clear);
                    for _ in 0..16 {
                        click(&mut p, Add(Instruction::Forward));
                    }
                    check(&mut p, "16条指令完整编排", |s| {
                        s.work.program.len() == 16 && s.work.valid()
                    });
                    p.push_back(QaStep::VisualFit);
                    p.push_back(QaStep::Shot("full-program"));
                    click(&mut p, Remove(15));
                    check(&mut p, "删除第16条指令", |s| {
                        s.work.program.len() == 15
                    });
                    click(&mut p, RepeatDelta(1));
                    check(&mut p, "增加重复次数", |s| s.work.repeat == 6);
                    click(&mut p, RepeatDelta(-1));
                    check(&mut p, "减少重复次数", |s| s.work.repeat == 5);
                    click(&mut p, Build);
                } else if s.mode == GameMode::FreeBuild {
                    click(&mut p, ToggleFreeBuildTop);
                    check(&mut p, "俯瞰蓝图视角", |s| {
                        s.pitch > 1.2 && s.zoom <= 17.
                    });
                    p.push_back(QaStep::Shot("blueprint"));
                    click(&mut p, ToggleFreeBuildTop);
                    check(&mut p, "回到搭建视角", |s| s.pitch < 1.2);
                    click(&mut p, Rotate);
                    p.push_back(QaStep::Wait(10));
                    p.push_back(QaStep::Shot("orbit"));
                    click(&mut p, Rotate);
                }
            }
        }
        GameMode::Ball2048 => {
            click(&mut p, BallLeft);
            check(&mut p, "左换道", |s| s.ball.lane == 0);
            click(&mut p, BallRight);
            check(&mut p, "右换道", |s| s.ball.lane == 1);
            p.push_back(QaStep::Shot("lane-selected"));
            click(&mut p, BallStart);
            check(&mut p, "暂停", |s| !s.ball.running);
            p.push_back(QaStep::Shot("paused"));
            click(&mut p, BallReset);
            check(&mut p, "重新开始", |s| {
                s.ball.score == 0 && s.ball.number == 2
            });
        }
        GameMode::Tetris => {
            if requested_landscape_capture() {
                p.push_back(QaStep::Keys(vec![KeyCode::ArrowLeft], 1));
            } else {
                click(&mut p, TetrisLeft);
            }
            check(&mut p, "左移", |s| s.tetris.x == 2);
            if requested_landscape_capture() {
                p.push_back(QaStep::Keys(vec![KeyCode::ArrowUp], 1));
            } else {
                click(&mut p, TetrisRotate);
            }
            check(&mut p, "旋转", |s| s.tetris.rotation == 1);
            if requested_landscape_capture() {
                p.push_back(QaStep::Keys(vec![KeyCode::Space], 1));
            } else {
                click(&mut p, TetrisDrop);
            }
            check(&mut p, "硬降落地", |s| {
                s.tetris.board.iter().any(|v| *v != 0)
            });
            p.push_back(QaStep::Shot("played"));
            click(&mut p, TetrisReset);
            check(&mut p, "重新开始", |s| {
                s.tetris.board.iter().all(|v| *v == 0)
            });
            click(&mut p, TetrisMode);
            check(&mut p, "进入目标行挑战", |s| {
                s.tetris.challenge && s.tetris.lines == 0
            });
            p.push_back(QaStep::Shot("challenge"));
            click(&mut p, TetrisMode);
            check(&mut p, "返回自由模式", |s| {
                !s.tetris.challenge && s.tetris.lines == 0
            });
        }
        GameMode::Firefighters | GameMode::Detective | GameMode::SpaceFarm => {
            let q = mission_question(s.mode, 0);
            click(&mut p, MissionChoice((q.correct + 1) % 3));
            check(&mut p, "错误可重试", |s| {
                s.mission_wrong.is_some() && !s.mission_done
            });
            p.push_back(QaStep::Shot("wrong"));
            // The approved portrait firefighter and farm screens present
            // task-specific choices or environment controls instead of a
            // generic hint button. Detective exposes the hint control in its
            // first three case stages in both orientations.
            if s.mode == GameMode::Detective || requested_landscape_capture() {
                click(&mut p, MissionHint);
                check(&mut p, "提示", |s| !s.mission_feedback.is_empty());
            }
            for stage in 0..=mission_final_step(s.mode) {
                if s.mode == GameMode::Firefighters && stage >= 4 {
                    for cell in fire_route_order(stage) {
                        click(&mut p, FireRoute(cell));
                    }
                }
                if s.mode == GameMode::Detective && stage == 3 {
                    for evidence in 0..3 {
                        click(&mut p, DetectiveEvidence(evidence));
                        if evidence == 0 {
                            p.push_back(QaStep::Shot("clue-selected"));
                        }
                        click(&mut p, DetectiveSuspect(evidence));
                    }
                    check(&mut p, "三条证物已钉上并连线", |s| {
                        s.detective_board_placed == 0b111 && s.detective_links == [0, 1, 2]
                    });
                    p.push_back(QaStep::Shot("evidence-board"));
                    click(&mut p, DetectiveCheck);
                    check(&mut p, "线索核对完成", |s| {
                        s.mission_feedback.contains("3/3")
                    });
                    click(&mut p, DetectiveRecords);
                    check(&mut p, "三条调查记录可查看", |s| {
                        s.mission_feedback.contains("夜游客")
                            && s.mission_feedback.contains("管理员")
                            && s.mission_feedback.contains("修复师")
                    });
                }
                if s.mode == GameMode::SpaceFarm && stage == 2 {
                    click(&mut p, FarmAdjust(0, 1));
                    click(&mut p, FarmAdjust(1, 1));
                    click(&mut p, FarmAdjust(2, 1));
                    click(&mut p, FarmAdjust(2, 1));
                    click(&mut p, FarmAdjust(0, 1));
                    click(&mut p, FarmAdjust(1, 1));
                    click(&mut p, FarmAdjust(0, 1));
                    click(&mut p, FarmAdjust(1, 1));
                    click(&mut p, FarmAdjust(0, 1));
                    click(&mut p, FarmAdjust(1, 1));
                    check(&mut p, "环境达标并进入成熟阶段", |s| {
                        s.farm_light == 2
                            && s.farm_water == 2
                            && s.farm_temperature == 2
                            && s.farm_growth > 0
                            && s.farm_beds[0][3] >= 2
                            && s.mission_done
                    });
                    p.push_back(QaStep::Wait(450));
                    p.push_back(QaStep::Shot("mature"));
                    click(&mut p, MissionNext);
                    continue;
                }
                if s.mode == GameMode::SpaceFarm && stage == 3 {
                    click(&mut p, FarmSelectBed(2));
                    p.push_back(QaStep::Shot("bed-selected"));
                    click(&mut p, FarmPlantCrop);
                    check(&mut p, "完成两种作物并种与收获", |s| {
                        s.farm_secondary_crop && s.mission_done && s.farm_beds[0][3] >= 2
                    });
                    p.push_back(QaStep::Wait(450));
                    p.push_back(QaStep::Shot("finished"));
                    click(&mut p, MissionNext);
                    continue;
                }
                if s.mode == GameMode::Firefighters && stage >= 4 {
                    check(&mut p, "安全路线完成并救援成功", |s| {
                        s.fire_route_progress == 4 && s.mission_done
                    });
                    p.push_back(QaStep::Wait(450));
                    p.push_back(QaStep::Shot("route-complete"));
                    click(&mut p, MissionNext);
                    continue;
                }
                click(
                    &mut p,
                    MissionChoice(mission_question(s.mode, stage).correct),
                );
                check(&mut p, "正确反馈", |s| {
                    s.mission_done && s.mission_wrong.is_none()
                });
                if s.mode == GameMode::Detective && stage == 3 {
                    p.push_back(QaStep::Wait(450));
                }
                p.push_back(QaStep::Shot(if stage == mission_final_step(s.mode) {
                    "finished"
                } else {
                    "correct"
                }));
                click(&mut p, MissionNext);
            }
            check(&mut p, "四阶段衔接并重玩", |s| {
                s.mission_step == 0 && !s.mission_done
            });
        }
        GameMode::TankBattle => {
            click(&mut p, TankPause);
            check(&mut p, "暂停键冻结战场", |s| s.tank.paused);
            p.push_back(QaStep::Shot("paused"));
            click(&mut p, TankPause);
            check(&mut p, "恢复战场", |s| !s.tank.paused);
            p.push_back(QaStep::Keys(vec![KeyCode::KeyA], 14));
            check(&mut p, "键盘长按连续移动", |s| {
                s.tank.player.0 < 6 && s.tank.player.1 == 10
            });
            p.push_back(QaStep::Keys(vec![KeyCode::KeyD, KeyCode::Space], 14));
            check(&mut p, "键盘边走边连发", |s| {
                s.tank.player == (7, 10) && s.tank.bullets.iter().any(|b| b.friendly && b.dx == 1.)
            });
            p.push_back(QaStep::Wait(12));
            check(&mut p, "松开方向键停止", |s| {
                s.tank.player == (7, 10)
            });
            click(&mut p, TankReset);
            p.push_back(QaStep::Point(
                Area::Tank,
                Vec2::new(0.5, 0.2),
                Vec2::new(0.5, 0.2),
                14,
            ));
            check(&mut p, "摇杆连续移动", |s| s.tank.player != (6, 10));
            p.push_back(QaStep::Point(
                Area::Fire,
                Vec2::splat(0.5),
                Vec2::splat(0.5),
                1,
            ));
            check(&mut p, "触摸开火", |s| s.tank.cooldown > 0.);
            p.push_back(QaStep::Shot("played"));
            click(&mut p, TankReset);
            check(&mut p, "重新开始", |s| {
                s.tank.score == 0 && s.tank.wave == 1 && s.tank.player == (6, 10)
            });
        }
        GameMode::SkyRaid => {
            click(&mut p, SkyMove(-1));
            check(&mut p, "左移与自动开火", |s| {
                s.sky.x < 0.5 && s.sky.shots.iter().any(|b| b.friendly)
            });
            click(&mut p, SkyMove(1));
            p.push_back(QaStep::Shot("played"));
            click(&mut p, SkyReset);
            check(&mut p, "重新起飞", |s| {
                s.sky.score == 0 && s.sky.lives == 3
            });
        }
        GameMode::BubbleIsland => {
            p.push_back(QaStep::Point(
                Area::Bubble,
                Vec2::new(0.5, 0.3),
                Vec2::new(0.5, 0.3),
                1,
            ));
            check(&mut p, "点按棋盘发射", |s| s.bubble.shot_count == 1);
            p.push_back(QaStep::Wait(45));
            p.push_back(QaStep::Point(
                Area::Bubble,
                Vec2::new(0.25, 0.3),
                Vec2::new(0.7, 0.3),
                8,
            ));
            check(&mut p, "拖动瞄准松开发射", |s| {
                s.bubble.shot_count == 2
            });
            p.push_back(QaStep::Shot("played"));
        }
        GameMode::BubbleBomber => {
            click(&mut p, Bnb(bnb_ui::BnbAction::StartMatch));
            check(&mut p, "进入泡泡堂对战", |s| s.bnb.screen == bnb_game::BnbScreen::Playing);
            p.push_back(QaStep::Point(
                Area::Bomber,
                Vec2::new(0.8, 0.5),
                Vec2::new(0.8, 0.5),
                12,
            ));
            check(&mut p, "摇杆移动", |s| s.bnb.player().is_some_and(|a| a.pos.x > 0.6));
            p.push_back(QaStep::Point(
                Area::BomberFire,
                Vec2::splat(0.5),
                Vec2::splat(0.5),
                1,
            ));
            check(&mut p, "放水泡", |s| !s.bnb.bombs.is_empty());
            click(&mut p, Help);
            check(&mut p, "暂停", |s| s.help_open);
            p.push_back(QaStep::Shot("paused"));
            click(&mut p, CloseHelp);
            p.push_back(QaStep::Wait(90));
            check(&mut p, "水泡到时爆开", |s| s.bnb.bombs.is_empty());
        }
        GameMode::FruitNinja => {
            p.push_back(QaStep::FruitSlice);
            check(&mut p, "划水果得分", |s| s.fruit.score > 0);
            click(&mut p, FruitPowerup(0));
            check(&mut p, "冰冻道具消耗一次并停止水果", |s| {
                s.fruit.freeze_charges == 1 && s.fruit.freeze_left > 0.
            });
            click(&mut p, FruitPowerup(1));
            check(&mut p, "双倍得分道具启动", |s| {
                s.fruit.double_charges == 1 && s.fruit.double_left > 0.
            });
            click(&mut p, FruitPowerup(2));
            check(&mut p, "范围炸弹清屏并计分", |s| {
                s.fruit.clear_charges == 0 && s.fruit.score > 0
            });
            p.push_back(QaStep::Shot("powerups"));
            p.push_back(QaStep::Shot("played"));
            p.push_back(QaStep::FruitBombHit);
            check(
                &mut p,
                "切到炸弹只扣一条命且不额外加分",
                |s| s.fruit.lives == 2 && s.fruit.score >= 15 && !s.fruit.failed,
            );
            p.push_back(QaStep::Shot("bomb-hit"));
            p.push_back(QaStep::FruitFailure);
            check(&mut p, "三次炸弹失误显示结算", |s| {
                s.fruit.lives == 0 && s.fruit.failed
            });
            p.push_back(QaStep::Shot("finished"));
            click(&mut p, FruitReset);
            check(&mut p, "结算后重新开始", |s| {
                s.fruit.lives == 3 && s.fruit.score == 0 && !s.fruit.failed
            });
        }
        GameMode::Fortune => {
            click(&mut p, FortuneRoll);
            p.push_back(QaStep::Wait(180));
            p.push_back(QaStep::Optional(FortuneBuy));
            p.push_back(QaStep::Optional(FortuneTravelStay));
            p.push_back(QaStep::Optional(FortuneShopBuy(99)));
            p.push_back(QaStep::Optional(FortuneChanceAck));
            p.push_back(QaStep::Wait(680));
            check(&mut p, "电脑完成回合并交还玩家", |s| {
                s.fortune.qa_state()["phase"] == "Ready" && s.fortune.qa_state()["turns"] == 4
            });
            p.push_back(QaStep::Shot("played"));
        }
        GameMode::Slots => {
            click(&mut p, SlotsSpin);
            check(&mut p, "开始免费转动", |s| s.slots.spinning);
            p.push_back(QaStep::Wait(100));
            check(&mut p, "停轮后计一次", |s| {
                !s.slots.spinning && s.slots.qa_state()["turns"] == 1
            });
            click(&mut p, SlotsLock(0));
            check(&mut p, "锁定第一列", |s| {
                s.slots.qa_state()["locked"] == 0
            });
            p.push_back(QaStep::Shot("played"));
        }
        GameMode::FruitArcade => {
            click(&mut p, ArcadeSpin);
            check(&mut p, "三列开始转动", |s| {
                s.arcade.qa_state()["spinning"] == true
            });
            click(&mut p, ArcadeStop(0));
            click(&mut p, ArcadeStop(1));
            click(&mut p, ArcadeStop(2));
            check(&mut p, "逐列停轮并结算一次机会", |s| {
                s.arcade.qa_state()["spinning"] == false
                    && s.arcade.qa_state()["attempts_left"] == 2
            });
            p.push_back(QaStep::Shot("played"));
            p.push_back(QaStep::ArcadeDrain);
            check(&mut p, "三次机会全部结算", |s| {
                s.arcade.won || s.arcade.qa_state()["attempts_left"] == 0
            });
            p.push_back(QaStep::Shot("finished"));
            click(&mut p, ArcadeNewRound);
            check(&mut p, "新一轮恢复三次机会", |s| {
                s.arcade.qa_state()["attempts_left"] == 3 && s.arcade.qa_state()["round"] == 2
            });
            p.push_back(QaStep::Shot("new-round"));
        }
        GameMode::Fishing => {
            click(&mut p, Help);
            check(&mut p, "说明按钮不会误撒网扣币", |s| {
                s.help_open && s.fishing.coins == 8
            });
            click(&mut p, CloseHelp);
            p.push_back(QaStep::Point(
                Area::Window,
                Vec2::new(0.45, 0.3),
                Vec2::new(0.45, 0.3),
                1,
            ));
            check(&mut p, "水面撒网", |s| {
                s.fishing.coins != 8 || s.fishing.catches > 0
            });
            p.push_back(QaStep::Shot("played"));
            click(&mut p, FishingReset);
            check(&mut p, "重新开始", |s| {
                s.fishing.coins == 8 && s.fishing.score == 0 && s.fishing.target_caught == 0
            });
        }
        GameMode::HoneyHunt => {
            click(&mut p, Help);
            check(&mut p, "说明按钮不会误发射抓钩", |s| {
                s.help_open && s.honey.qa_state()["flying"] == false
            });
            click(&mut p, CloseHelp);
            click(&mut p, HoneyAimLeft);
            check(&mut p, "角度微调已影响瞄准", |s| {
                s.honey.qa_state()["aim_offset"] != 0.0
            });
            click(&mut p, HoneyLaunch);
            check(&mut p, "发射钩爪", |s| {
                let state = s.honey.qa_state();
                state["flying"] == true
                    || state["pulling"] == true
                    || state["jars"].as_u64().unwrap_or(0) > 0
                    || state["feedback"].as_str().is_some_and(|feedback| {
                        feedback != "等抓钩对准蜂蜜，轻点画面发射！"
                            && feedback != "瞄准枝头的蜂蜜罐"
                    })
            });
            p.push_back(QaStep::Shot("played"));
            p.push_back(QaStep::Wait(85));
            check(&mut p, "抓钩收回", |s| {
                s.honey.qa_state()["flying"] == false && s.honey.qa_state()["pulling"] == false
            });
            click(&mut p, HoneyReset);
            check(&mut p, "重新开始", |s| {
                s.honey.score == 0 && s.honey.jars == 0
            });
        }
        GameMode::Snake => {
            check(&mut p, "新局等待开始", |s| {
                !s.snake.running && s.snake.body[0] == (8, 12)
            });
            click(&mut p, SnakeMove(1, 0));
            p.push_back(QaStep::Wait(28));
            check(&mut p, "吃果实增长", |s| {
                s.snake.score == 1 && s.snake.body.len() == 4
            });
            p.push_back(QaStep::Wait(180));
            check(&mut p, "穿越边界后继续游戏", |s| {
                s.snake.running && !s.snake.over
            });
            click(&mut p, SnakeMove(0, -1));
            p.push_back(QaStep::Wait(12));
            check(&mut p, "转向向上", |s| s.snake.body[0].1 < 12);
            p.push_back(QaStep::Shot("turning"));
            click(&mut p, SnakeToggle);
            check(&mut p, "暂停", |s| !s.snake.running && !s.snake.over);
            p.push_back(QaStep::Shot("played"));
            click(&mut p, SnakeReset);
            check(&mut p, "重新开始", |s| {
                s.snake.score == 0 && s.snake.body.len() == 3 && !s.snake.running
            });
            if std::env::var_os("MAGNET_QA_SNAKE_RESIZE").is_some() {
                for (w, h, name) in [
                    (1280., 800., "wide"),
                    (900., 900., "square"),
                    (540., 900., "portrait-return"),
                ] {
                    p.push_back(QaStep::WindowSize(w, h));
                    p.push_back(QaStep::VisualFit);
                    p.push_back(QaStep::Shot(name));
                }
            }
        }
        GameMode::Minesweeper => {
            click(&mut p, MineReveal(2));
            check(&mut p, "首开地雷也安全", |s| {
                s.minesweeper.revealed[2] && !s.minesweeper.lost
            });
            click(&mut p, MineToggleFlag);
            p.push_back(QaStep::MineTargetFlag);
            check(&mut p, "标记模式插旗", |s| {
                s.minesweeper
                    .flagged
                    .iter()
                    .zip(&s.minesweeper.mines)
                    .zip(&s.minesweeper.revealed)
                    .any(|((flagged, mine), revealed)| *flagged && *mine && !revealed)
            });
            p.push_back(QaStep::Shot("flag"));
            p.push_back(QaStep::MineTargetFlag);
            click(&mut p, MineToggleFlag);
            p.push_back(QaStep::MineTargetFlag);
            check(&mut p, "踩雷结束", |s| s.minesweeper.lost);
            p.push_back(QaStep::Shot("lost"));
            click(&mut p, MineReset);
            check(&mut p, "重新开始", |s| {
                !s.minesweeper.lost && !s.minesweeper.revealed.iter().any(|v| *v)
            });
            p.push_back(QaStep::RevealAllSafe);
            check(&mut p, "全部安全格胜利", |s| {
                s.minesweeper.won && !s.minesweeper.lost
            });
            p.push_back(QaStep::Shot("won"));
        }
        GameMode::Sokoban => {
            for c in b"DDRRRUULDRDDLDDLLUUURRDDRUUULUR" {
                let (dx, dy) = match c {
                    b'U' => (0, -1),
                    b'D' => (0, 1),
                    b'L' => (-1, 0),
                    _ => (1, 0),
                };
                if requested_landscape_capture() {
                    let delta = Vec2::new(f32::from(dx), f32::from(dy)) * 0.30;
                    p.push_back(QaStep::Point(
                        Area::Sokoban,
                        Vec2::splat(0.5),
                        Vec2::splat(0.5) + delta,
                        4,
                    ));
                } else {
                    click(&mut p, SokobanMove(dx, dy));
                }
            }
            check(&mut p, "推箱子通关", |s| s.sokoban.won);
            p.push_back(QaStep::Shot("won"));
            click(&mut p, SokobanUndo);
            check(&mut p, "通关后可撤销", |s| !s.sokoban.won);
            if requested_landscape_capture() {
                p.push_back(QaStep::Point(
                    Area::Sokoban,
                    Vec2::splat(0.5),
                    Vec2::new(0.80, 0.5),
                    4,
                ));
            } else {
                click(&mut p, SokobanMove(1, 0));
            }
            click(&mut p, SokobanNext);
            check(&mut p, "下一关", |s| {
                s.sokoban.level == 1 && s.sokoban.moves == 0
            });
            click(&mut p, SokobanChoose);
            click(&mut p, SokobanLevel(5));
            check(&mut p, "选第六关", |s| {
                s.sokoban.level == 5 && !s.sokoban.choosing
            });
        }
        GameMode::LightPath => {
            for level in 0..12 {
                for index in 0..if level < 2 {
                    2
                } else if level < 6 {
                    4
                } else {
                    6
                } {
                    if level >= 8 && index == 1 {
                        continue;
                    }
                    click(&mut p, LightRotate(index));
                }
                p.push_back(QaStep::Wait(100));
                check(&mut p, "真实光束到达水晶通关", |s| {
                    s.light_path.is_solved()
                });
                if level == 0 || level == 11 {
                    p.push_back(QaStep::Shot(if level == 0 { "won" } else { "final" }));
                }
                if level < 11 {
                    click(&mut p, LightNext);
                }
            }
            check(&mut p, "十二关完成", |s| {
                s.light_path.qa_state()["level"] == 11
                    && s.light_path.qa_state()["completed"] == 4095
            });
        }
        GameMode::GardenDefense => {
            click(&mut p, GardenSelect(0));
            let portrait = requested_portrait_capture();
            let closed_lane = if portrait {
                Vec2::new(0.13, 0.12)
            } else {
                Vec2::new(
                    (176. + 0.5 * 1248. / 9.) / 1600.,
                    (178. + 0.5 * 628. / 5.) / 900.,
                )
            };
            p.push_back(QaStep::Point(Area::Garden, closed_lane, closed_lane, 1));
            check(&mut p, "首关关闭的路不能种植", |s| {
                s.garden.plants.is_empty() && s.garden.hint.contains("暂未开放")
            });
            let pos = if portrait {
                Vec2::new(0.31, 0.12)
            } else {
                Vec2::new(
                    (176. + 0.5 * 1248. / 9.) / 1600.,
                    (178. + 1.5 * 628. / 5.) / 900.,
                )
            };
            p.push_back(QaStep::Point(Area::Garden, pos, pos, 1));
            check(&mut p, "开放草地种植", |s| s.garden.plants.len() == 1);
            click(&mut p, GardenStart);
            check(&mut p, "开始守卫", |s| {
                !s.garden.ready && s.garden.elapsed > 0.
            });
            p.push_back(QaStep::Wait(225));
            check(&mut p, "首波敌人进入战场", |s| {
                !s.garden.enemies.is_empty() && s.garden.wave > 0
            });
            p.push_back(QaStep::Shot("battle"));
            click(&mut p, GardenPause);
            check(&mut p, "暂停", |s| s.garden.paused);
            p.push_back(QaStep::Shot("paused"));
            click(&mut p, GardenReset);
            check(&mut p, "重置本关", |s| {
                s.garden.ready && s.garden.plants.is_empty()
            });
            click(&mut p, GardenSelect(0));
            p.push_back(QaStep::Point(Area::Garden, pos, pos, 1));
            check(&mut p, "重种植物供铲除验证", |s| {
                s.garden.plants.len() == 1 && s.garden.sunlight == 250
            });
            click(&mut p, GardenShovel);
            p.push_back(QaStep::Point(Area::Garden, pos, pos, 1));
            check(&mut p, "铲除返还一半阳光", |s| {
                s.garden.plants.is_empty() && s.garden.sunlight == 275
            });
            p.push_back(QaStep::GardenDefeat);
            check(&mut p, "失守后显示失败面板", |s| {
                s.garden.over && !s.garden.won && !s.garden.ready
            });
            p.push_back(QaStep::Shot("defeat"));
            click(&mut p, GardenReset);
            check(&mut p, "失败面板重新挑战恢复关卡", |s| {
                s.garden.ready
                    && !s.garden.over
                    && !s.garden.won
                    && s.garden.enemies.is_empty()
                    && s.garden.guards.iter().all(|guard| *guard)
            });
            p.push_back(QaStep::Shot("retry"));
            p.push_back(QaStep::GardenShowcase);
            p.push_back(QaStep::Shot("late-wave-showcase"));
        }
        GameMode::SpaceCourier => {
            click(&mut p, Courier(CourierAction::Planet(1)));
            click(&mut p, Courier(CourierAction::StartFlight));
            click(&mut p, Courier(CourierAction::ChallengeRoute));
            click(&mut p, Courier(CourierAction::EventAnswer(0)));
            check(&mut p, "航线错误可重试", |s| {
                matches!(s.courier.stage, CourierStage::Event(_))
            });
            click(&mut p, Courier(CourierAction::EventAnswer(1)));
            check(&mut p, "挑战航线抵达", |s| {
                s.courier.planet == Some(1) && s.courier.stage == CourierStage::Map
            });
            for planet in [1, 0, 2] {
                if planet != 1 {
                    click(&mut p, Courier(CourierAction::Planet(planet)));
                    click(&mut p, Courier(CourierAction::StartFlight));
                    click(&mut p, Courier(CourierAction::SafeRoute));
                }
                for slot in planet * 2..planet * 2 + 2 {
                    click(&mut p, Courier(CourierAction::Delivery(slot)));
                    click(
                        &mut p,
                        Courier(CourierAction::Answer([0, 1, 2, 0, 0, 1][slot])),
                    );
                }
            }
            check(&mut p, "六件包裹送完", |s| {
                s.courier.delivered.iter().take(6).all(|v| *v)
            });
            click(&mut p, Courier(CourierAction::Planet(0)));
            click(&mut p, Courier(CourierAction::FinalAnswer(1)));
            check(&mut p, "终点挑战完成", |s| {
                s.courier.stage == CourierStage::Complete
            });
            p.push_back(QaStep::Shot("finished"));
            click(&mut p, Courier(CourierAction::NextChapter));
            check(&mut p, "进入下一章", |s| {
                s.courier.chapter == 2 && s.courier.delivered.iter().all(|v| !*v)
            });
        }
        GameMode::Math => {
            if let Ok(level) = std::env::var("MAGNET_QA_MATH_LEVEL")
                .ok()
                .and_then(|value| value.parse::<usize>().ok())
                .filter(|level| *level < crate::math::LEVELS.len())
                .ok_or(())
            {
                click(&mut p, MathLevels);
                click(&mut p, MathLevel(level));
                check(&mut p, "指定难度已打开", selected_math_level);
                p.push_back(QaStep::Shot("level-initial"));
                click(&mut p, MathHint);
                check(&mut p, "指定难度提示可用", |s| s.math.hinted);
                p.push_back(QaStep::Shot("hint"));
                return p;
            }
            if requested_portrait_capture() {
                click(&mut p, MathCountObject(0));
                check(&mut p, "点击数物件并更新计数", |s| {
                    s.math.placed == 1 && s.math.counted_mask == 1
                });
                p.push_back(QaStep::Shot("counted-object"));
            }
            click(&mut p, MathAnswer(6));
            check(&mut p, "答错可重试", |s| {
                s.math.wrong == Some(6) && !s.math.solved
            });
            p.push_back(QaStep::Shot("wrong-answer"));
            click(&mut p, MathHint);
            check(&mut p, "提示可用", |s| s.math.hinted);
            p.push_back(QaStep::Shot("hint"));
            click(&mut p, MathAnswer(5));
            check(&mut p, "直接答题成功", |s| {
                s.math.solved && s.math.correct_total == 1
            });
            p.push_back(QaStep::Shot("solved"));
            click(&mut p, MathNext);
            check(&mut p, "下一题保留难度", |s| {
                s.math.index == 1 && !s.math.solved && s.math.level == 0
            });
        }
        GameMode::MusicFactory => {
            click(&mut p, PianoKey((s.piano.target() + 1) % 4));
            check(&mut p, "错音不跳过目标", |s| {
                s.piano.step == 0 && s.piano.score == 0
            });
            p.push_back(QaStep::Shot("wrong-key"));
            for note in PIANO_NOTES.iter().take(4) {
                click(&mut p, PianoKey(*note));
            }
            check(&mut p, "连续正确弹奏", |s| {
                s.piano.step == 4 && s.piano.combo == 4
            });
            p.push_back(QaStep::Shot("played"));
            click(&mut p, PianoMode(2));
            for key in PianoGame::chord(s.piano.step) {
                click(&mut p, PianoKey(*key));
            }
            check(&mut p, "四键三音和弦合奏", |s| {
                s.piano.mode == 2 && s.piano.step == 1 && s.piano.chord_mask == 0
            });
            p.push_back(QaStep::Shot("chord"));
            click(&mut p, PianoMode(1));
            check(&mut p, "切换节奏挑战", |s| {
                s.piano.mode == 1 && s.piano.step == 0
            });
            p.push_back(QaStep::Shot("rhythm-mode"));
            p.push_back(QaStep::Wait(100));
            check(&mut p, "漏拍进入反馈并推进到下一音符", |s| {
                s.piano.mode == 1 && s.piano.misses > 0 && s.piano.combo == 0
            });
            p.push_back(QaStep::Shot("missed-beat"));
            click(&mut p, PianoReset);
            check(&mut p, "重新练习", |s| {
                s.piano.step == 0 && s.piano.score == 0
            });
            p.push_back(QaStep::Shot("reset"));
        }
        GameMode::PixelAssault => {
            click(&mut p, AssaultRight);
            check(&mut p, "向右移动", |s| s.assault.player_x > 0.18);
            p.push_back(QaStep::Point(
                Area::Window,
                Vec2::new(0.5, 0.5),
                Vec2::new(0.5, 0.34),
                8,
            ));
            check(&mut p, "上层路线可换层", |s| s.assault.lane == 0);
            p.push_back(QaStep::Point(
                Area::Window,
                Vec2::new(0.5, 0.34),
                Vec2::new(0.5, 0.5),
                8,
            ));
            check(&mut p, "回到中层路线", |s| s.assault.lane == 1);
            // The first enemy spawns on the middle lane. Jump while crossing
            // back through it so this pickup check is about the supply lane,
            // not a timing dependent body collision.
            click(&mut p, AssaultJump);
            check(&mut p, "跳跃避开首个敌人", |s| s.assault.jump > 0.);
            p.push_back(QaStep::Shot("jumping"));
            click(&mut p, AssaultRight);
            check(&mut p, "拾取同层条纹补给", |s| {
                s.assault.supplies[0].collected && s.assault.feedback.starts_with("补给箱已拾取")
            });
            p.push_back(QaStep::Shot("supply-collected"));
            click(&mut p, AssaultFire);
            check(&mut p, "开火命中或子弹在飞行", |s| {
                !s.assault.bullets.is_empty() || s.assault.score > 0
            });
            p.push_back(QaStep::Shot("firing"));
            click(&mut p, AssaultReset);
            check(&mut p, "重新开始", |s| {
                s.assault.lives == 3 && s.assault.score == 0
            });
        }
        GameMode::MushroomRun => {
            p.push_back(QaStep::Wait(18));
            p.push_back(QaStep::Shot("mario_title"));
            p.push_back(QaStep::MarioAction(mario_ui::MarioAction::QaShowcaseOverworld));
            check(&mut p, "进入超级玛丽 1-1 晴空草原", |s| {
                s.mario.screen == mario_game::MarioScreen::Playing
                    && s.mario.hero.form == mario_game::MarioForm::Fire
                    && s.mario.coins == 18
            });
            p.push_back(QaStep::Wait(8));
            p.push_back(QaStep::Shot("mario_1_1"));
            p.push_back(QaStep::MarioAction(mario_ui::MarioAction::QaShowcaseCastle));
            check(&mut p, "进入 1-4 库巴熔岩城堡", |s| {
                s.mario.stage_idx == 3
                    && s.mario.enemies.iter().any(|e| e.kind == crate::mario_levels::MarioEnemyKind::Bowser)
            });
            p.push_back(QaStep::Wait(8));
            p.push_back(QaStep::Shot("mario_1_4"));
            p.push_back(QaStep::MarioAction(mario_ui::MarioAction::QaForceClear));
            check(&mut p, "通关四大关结算", |s| {
                s.mario.outcome == mario_game::MarioOutcome::CampaignVictory
            });
            click(&mut p, Mario(mario_ui::MarioAction::BackToTitle));
            check(&mut p, "返回超级玛丽选关主页", |s| {
                s.mario.screen == mario_game::MarioScreen::Title
            });
            p.push_back(QaStep::Wait(6));
        }
        GameMode::MoonFestival => {
            click(&mut p, MoonShake);
            check(&mut p, "开始摇骰子", |s| s.moon.rolling);
            p.push_back(QaStep::Wait(30));
            check(&mut p, "完成一次结算", |s| {
                !s.moon.rolling && s.moon.rolls_left == 4 && s.moon.score > 0
            });
            p.push_back(QaStep::Shot("settled"));
            click(&mut p, MoonReset);
            check(&mut p, "免费重开", |s| {
                s.moon.rolls_left == 5 && s.moon.score == 0
            });
        }
        GameMode::Classic2048 => {
            for (dx, dy) in [(-1, 0), (0, -1), (1, 0), (0, 1)] {
                p.push_back(QaStep::Keys(
                    vec![match (dx, dy) {
                        (0, -1) => KeyCode::ArrowUp,
                        (0, 1) => KeyCode::ArrowDown,
                        (-1, 0) => KeyCode::ArrowLeft,
                        _ => KeyCode::ArrowRight,
                    }],
                    1,
                ));
                p.push_back(QaStep::Wait(1));
            }
            check(&mut p, "方向移动可用", |s| s.classic_2048.moves > 0);
            p.push_back(QaStep::Shot("played"));
            click(&mut p, ClassicReset);
            check(&mut p, "重置棋盘", |s| {
                s.classic_2048.moves == 0
                    && s.classic_2048.cells.iter().filter(|v| **v != 0).count() == 2
            });
        }
        GameMode::Klotski => {
            click(&mut p, KlotskiVariant(1));
            click(&mut p, KlotskiSelect(6));
            click(&mut p, KlotskiMove(0, 1));
            check(&mut p, "选中棋子下移", |s| s.klotski.pieces[6].y == 4);
            p.push_back(QaStep::Shot("moved"));
            click(&mut p, KlotskiMove(0, 1));
            check(&mut p, "不能移出边界", |s| s.klotski.pieces[6].y == 4);
            click(&mut p, KlotskiReset);
            check(&mut p, "重置布局", |s| s.klotski.pieces[6].y == 3);
        }
        GameMode::Sudoku => {
            click(&mut p, SudokuSize(4));
            let note_cell = s.sudoku.cells[..16]
                .iter()
                .position(|&value| value == 0)
                .unwrap_or(0);
            click(&mut p, SudokuSelect(note_cell));
            click(&mut p, SudokuToggleNotes);
            click(&mut p, SudokuDigit(1));
            check(&mut p, "笔记模式写入候选数", |s| {
                s.sudoku.note_mode && s.sudoku.notes.iter().any(|notes| notes & 1 != 0)
            });
            p.push_back(QaStep::Shot("four-notes"));
            click(&mut p, SudokuToggleNotes);
            click(&mut p, SudokuClear);
            click(&mut p, SudokuSelect(1));
            click(&mut p, SudokuDigit(1));
            check(&mut p, "未填满时不提示对错", |s| {
                s.sudoku.cells[1] == 1 && !s.sudoku.failed
            });
            click(&mut p, SudokuClear);
            check(&mut p, "清除错误", |s| {
                s.sudoku.cells[1] == 0 && !s.sudoku.failed
            });
            click(&mut p, SudokuHint);
            check(&mut p, "提示填入正确数字", |s| {
                s.sudoku.cells[1] == 2 && !s.sudoku.failed
            });
            for (cell, value) in [(2, 1), (4, 3), (6, 1), (9, 1), (11, 3), (13, 3), (14, 2)] {
                click(&mut p, SudokuSelect(cell));
                click(&mut p, SudokuDigit(value));
            }
            check(&mut p, "填满才验证整盘，不提示错格", |s| {
                s.sudoku.failed
                    && !s.sudoku.won
                    && s.sudoku.progress_label() == "答案有误，请检查后重试"
            });
            click(&mut p, SudokuSelect(2));
            click(&mut p, SudokuDigit(3));
            check(&mut p, "修正后整盘验证通过", |s| {
                s.sudoku.won && !s.sudoku.failed
            });
            click(&mut p, SudokuNew);
            check(&mut p, "更换题目", |s| {
                s.sudoku.variant == 1 && s.sudoku.size == 4
            });
            click(&mut p, SudokuSize(6));
            check(&mut p, "六宫格默认中级，16 个已知数", |s| {
                s.sudoku.size == 6
                    && s.sudoku.difficulty == super::retro::SudokuDifficulty::Medium
                    && s.sudoku.cells[..36]
                        .iter()
                        .filter(|&&digit| digit != 0)
                        .count()
                        == 16
            });
            let note_cell = s.sudoku.cells[..36]
                .iter()
                .position(|&value| value == 0)
                .unwrap_or(0);
            click(&mut p, SudokuSelect(note_cell));
            click(&mut p, SudokuToggleNotes);
            click(&mut p, SudokuDigit(1));
            check(&mut p, "六宫格笔记模式写入候选数", |s| {
                s.sudoku.note_mode && s.sudoku.notes[..36].iter().any(|notes| notes & 1 != 0)
            });
            p.push_back(QaStep::Shot("six-notes"));
            click(&mut p, SudokuToggleNotes);
            click(&mut p, SudokuClear);
            check(&mut p, "六宫格清除候选数", |s| {
                !s.sudoku.notes[..36].iter().any(|notes| notes & 1 != 0)
            });
            click(&mut p, SudokuReset);
            click(&mut p, SudokuSelect(14));
            p.push_back(QaStep::Wait(35));
            check(&mut p, "仅选格不会开始计时", |s| {
                s.sudoku.elapsed.is_none()
            });
            click(&mut p, SudokuDigit(4));
            check(&mut p, "数字键填入正确答案", |s| {
                s.sudoku.cells[14] == 4 && !s.sudoku.failed
            });
            click(&mut p, SudokuClear);
            p.push_back(QaStep::Wait(35));
            check(&mut p, "首次填数后开始正计时", |s| {
                s.sudoku.elapsed.is_some_and(|time| time.as_secs() >= 1)
            });
            p.push_back(QaStep::Shot("six-medium"));
            click(&mut p, Library);
            p.push_back(QaStep::Wait(45));
            check(&mut p, "游戏库暂停计时并保存", |s| {
                s.library_open && s.sudoku.elapsed == load_sudoku().elapsed
            });
            click(&mut p, LibraryReturn);
            p.push_back(QaStep::Wait(35));
            check(&mut p, "返回原局后继续计时", |s| {
                s.sudoku.elapsed > load_sudoku().elapsed
            });
            click(
                &mut p,
                SudokuDifficulty(super::retro::SudokuDifficulty::Advanced),
            );
            check(&mut p, "高级有 12 个已知数，从零计时", |s| {
                s.sudoku.difficulty == super::retro::SudokuDifficulty::Advanced
                    && s.sudoku.cells[..36]
                        .iter()
                        .filter(|&&digit| digit != 0)
                        .count()
                        == 12
                    && s.sudoku.elapsed.is_none()
            });
            click(&mut p, SudokuSelect(13));
            click(&mut p, SudokuDigit(3));
            click(&mut p, SudokuClear);
            p.push_back(QaStep::Wait(35));
            p.push_back(QaStep::Shot("six-advanced"));
            click(&mut p, SudokuReset);
            check(&mut p, "重来保留难度并清零", |s| {
                s.sudoku.elapsed.is_none()
                    && s.sudoku.difficulty == super::retro::SudokuDifficulty::Advanced
            });
            click(&mut p, SudokuHint);
            click(&mut p, SudokuNew);
            check(&mut p, "换题保留难度并清零", |s| {
                s.sudoku.variant == 1
                    && s.sudoku.elapsed.is_none()
                    && s.sudoku.difficulty == super::retro::SudokuDifficulty::Advanced
            });
            click(&mut p, SudokuSize(9));
            check(&mut p, "仍可切换到 9×9", |s| s.sudoku.size == 9);
            let note_cell = s.sudoku.cells[..81]
                .iter()
                .position(|&value| value == 0)
                .unwrap_or(0);
            click(&mut p, SudokuSelect(note_cell));
            click(&mut p, SudokuToggleNotes);
            click(&mut p, SudokuDigit(1));
            check(&mut p, "九宫格笔记模式写入候选数", |s| {
                s.sudoku.note_mode && s.sudoku.notes[..81].iter().any(|notes| notes & 1 != 0)
            });
            p.push_back(QaStep::Shot("nine-notes"));
            click(&mut p, SudokuToggleNotes);
            click(&mut p, SudokuClear);
            check(&mut p, "九宫格清除候选数", |s| {
                !s.sudoku.notes[..81].iter().any(|notes| notes & 1 != 0)
            });
        }
        GameMode::Breakout => {
            click(&mut p, BreakoutToggle);
            check(&mut p, "发球开始", |s| {
                !s.breakout.ready && !s.breakout.over
            });
            p.push_back(QaStep::Shot("playing"));
            click(&mut p, BreakoutToggle);
            check(&mut p, "暂停", |s| s.breakout.paused);
            p.push_back(QaStep::Shot("paused"));
            click(&mut p, BreakoutReset);
            check(&mut p, "重新开始", |s| {
                s.breakout.ready && s.breakout.lives == 3
            });
        }
        GameMode::ElementLab => {
            click(&mut p, ElementPick(2));
            check(&mut p, "错误元素不消耗进度", |s| {
                s.elements.picked.is_empty() && !s.elements.complete
            });
            for atom in [1, 1, 8] {
                click(&mut p, ElementPick(atom));
            }
            check(&mut p, "水分子配方完成", |s| {
                s.elements.complete && s.elements.score > 0
            });
            p.push_back(QaStep::Shot("molecule"));
            click(&mut p, ElementNext);
            check(&mut p, "下一实验", |s| {
                s.elements.stage == 1 && !s.elements.complete
            });
        }
        GameMode::CrystalGarden => {
            click(&mut p, Material(crate::game::Material::Stone));
            click(&mut p, RestaurantTile(0, 2));
            check(&mut p, "餐厅搭建", |s| !s.undo.is_empty());
            click(&mut p, Undo);
            check(&mut p, "撤销搭建", |s| s.undo.is_empty());
            click(&mut p, RestaurantCheck);
            check(&mut p, "检查通道与布置进度", |s| {
                s.message.contains("通道") || s.message.contains("餐厅")
            });
            for (material, x, z) in [
                (crate::game::Material::Wood, -4, 3),
                (crate::game::Material::Wood, -2, 3),
                (crate::game::Material::Wood, 0, 3),
                (crate::game::Material::Wood, 2, 3),
                (crate::game::Material::Stone, -4, -3),
                (crate::game::Material::Stone, -2, -3),
                (crate::game::Material::Grass, 0, -3),
                (crate::game::Material::Grass, 4, -3),
            ] {
                click(&mut p, Material(material));
                click(&mut p, RestaurantTile(x, z));
            }
            check(&mut p, "达到试营业布置门槛", |s| {
                let (blocks, kinds) = s.work.creative_progress();
                blocks >= 10 && kinds >= 3
            });
            click(&mut p, RestaurantCheck);
            check(&mut p, "试营业顾客动线启动", |s| {
                s.restaurant_service.open
            });
            p.push_back(QaStep::Shot("business-open"));
            p.push_back(QaStep::Wait(160));
            p.push_back(QaStep::Shot("business-queue"));
            p.push_back(QaStep::Wait(260));
            check(&mut p, "四位顾客全部完成试营业", |s| {
                s.restaurant_service.served == 4 && !s.restaurant_service.open
            });
            p.push_back(QaStep::Shot("business-finished"));
        }
        GameMode::RabbitHome => {
            for (target, shot) in [
                (16., "start"),
                (48., "meadow-1"),
                (88., "meadow-2"),
                (130., "bridge-2"),
                (158., "finished"),
            ] {
                p.push_back(QaStep::RabbitRunUntil(target));
                check(&mut p, "3D长赛道镜头与无伤行程", |s| {
                    s.rabbit_home.lives() == 3 && s.rabbit_home.qa_camera() >= 0.
                });
                p.push_back(QaStep::Shot(shot));
            }
            check(&mut p, "3D全景冲关到树屋", |s| {
                s.rabbit_home.outcome() == Some(true) && s.rabbit_home.progress() >= 0.99
            });
        }
        GameMode::MagicSquare => {
            check(&mut p, "幻方初始棋盘与题目说明", |s| {
                s.magic_square.progress_label().contains("第 1 题")
                    && (0..9)
                        .filter(|&index| s.magic_square.cell(index) != 0)
                        .count()
                        == 3
            });
            click(&mut p, MagicSquareSelect(1));
            click(&mut p, MagicSquareNotes);
            click(&mut p, MagicSquareDigit(5));
            check(&mut p, "笔记模式记录候选数字", |s| {
                s.magic_square.note_mask(1) & (1 << 4) != 0
            });
            p.push_back(QaStep::Shot("notes"));
            click(&mut p, MagicSquareNotes);
            for (index, digit) in [33_u8, 5, 25, 13, 21, 29, 17, 37, 9]
                .into_iter()
                .enumerate()
            {
                if !s.magic_square.is_given(index) {
                    click(&mut p, MagicSquareSelect(index));
                    if digit >= 10 {
                        click(&mut p, MagicSquareDigit(digit / 10));
                    }
                    click(&mut p, MagicSquareDigit(digit % 10));
                }
            }
            click(&mut p, MagicSquareCheck);
            check(&mut p, "填写九宫格并通过八条线校验", |s| {
                s.magic_square.won()
            });
            p.push_back(QaStep::Shot("solved"));
            click(&mut p, MagicSquareNew);
            check(&mut p, "切换下一道幻方题", |s| {
                !s.magic_square.won() && s.magic_square.progress_label().contains("第 2 题")
            });
            p.push_back(QaStep::Shot("new-puzzle"));
        }
        GameMode::TwentyFour => {
            click(&mut p, TwentyFourCard(0));
            click(&mut p, TwentyFourOp(OpKind::Add));
            click(&mut p, TwentyFourCard(1));
            click(&mut p, TwentyFourHint);
            click(&mut p, TwentyFourClear);
            click(&mut p, TwentyFourSelectPuzzle(1));
            check(&mut p, "切换到第 2 题", |s| s.twenty_four.active_idx == 1);
            click(&mut p, TwentyFourNewRound);
            check(&mut p, "生成 3 道新题并回到第 1 题", |s| {
                s.twenty_four.active_idx == 0 && s.twenty_four.puzzles.len() == 3
            });
        }
        GameMode::Tangram => {
            click(&mut p, TangramSelectPiece(0));
            click(&mut p, TangramRotate(1));
            click(&mut p, TangramHint);
            click(&mut p, TangramToggleAssist);
            click(&mut p, TangramNext);
            check(&mut p, "切换到第 2 关", |s| s.tangram.level_idx == 1);
            click(&mut p, TangramReset);
        }
        GameMode::Gatefront => {
            click(&mut p, Gatefront(gatefront_ui::GatefrontAction::StartRun));
            check(&mut p, "从机库出击进入战斗", |s| {
                s.gatefront.screen == gatefront_game::GatefrontScreen::Battle
            });
            p.push_back(QaStep::Wait(30));
        }
        GameMode::PolyBridge => {
            click(&mut p, PolyBridge(poly_bridge_ui::PolyBridgeAction::StartSim));
            check(&mut p, "桥梁进入发车测试", |s| s.poly_bridge.is_simulating());
            p.push_back(QaStep::Wait(25));
            click(&mut p, PolyBridge(poly_bridge_ui::PolyBridgeAction::StopSim));
        }
        GameMode::BadPiggies => {
            // === 第一轮实机试玩：第 1 关真实屏幕触控拼车 → 发车 → 过终点三星 ===
            check(&mut p, "默认进入第1关", |s| s.bad_piggies.level_idx == 0);
            p.push_back(QaStep::Wait(10));
            p.push_back(QaStep::Shot("bp_playtest1_start"));
            // 空白处单指滑动：绝不误转镜头
            p.push_back(QaStep::Point(Area::Window, Vec2::new(0.75, 0.25), Vec2::new(0.85, 0.35), 8));
            check(&mut p, "空白单指不误转镜头", |s| !s.bad_piggies.cam_manual_orbit);
            // 真实触控点击蓝图格 (2, 2) 放绿色车手（用完自动切换成车轮！）
            p.push_back(QaStep::BpTapCell(2, 2));
            p.push_back(QaStep::Wait(6));
            check(&mut p, "放车手并自动切车轮", |s| {
                s.bad_piggies.blueprint.has_pilot()
                    && s.bad_piggies.selected_part == bad_piggies_game::PartKind::Wheel
            });
            // 真实触控点击蓝图格 (2, 0) 放前轮
            p.push_back(QaStep::BpTapCell(2, 0));
            p.push_back(QaStep::Wait(6));
            check(&mut p, "前轮安装完成", |s| s.bad_piggies.blueprint.parts.len() == 5);
            p.push_back(QaStep::Shot("bp_playtest1_build"));
            // 发车测试
            click(&mut p, BadPiggies(bad_piggies_ui::BadPiggiesAction::StartSim));
            p.push_back(QaStep::Wait(60));
            p.push_back(QaStep::Shot("bp_playtest1_drive"));
            p.push_back(QaStep::Wait(460));
            check(&mut p, "第1关真实过终点通关", |s| {
                s.bad_piggies.sim.as_ref().is_some_and(|x| x.outcome == bad_piggies_game::SimOutcome::Victory)
            });
            p.push_back(QaStep::Shot("bp_playtest1_victory"));

            // === 第二轮实机试玩：第 4 关「山谷冲刺」一键示范 → 发车点火飞跃 → 拆件/撤销/回库 ===
            click(&mut p, BadPiggies(bad_piggies_ui::BadPiggiesAction::StopSim));
            click(&mut p, BadPiggies(bad_piggies_ui::BadPiggiesAction::ToggleLevels));
            click(&mut p, BadPiggies(bad_piggies_ui::BadPiggiesAction::SelectLevel(3)));
            check(&mut p, "切换到第4关", |s| s.bad_piggies.level_idx == 3);
            click(&mut p, BadPiggies(bad_piggies_ui::BadPiggiesAction::LoadReference));
            check(&mut p, "载入第4关参考车型", |s| s.bad_piggies.blueprint.parts.len() == 10);
            p.push_back(QaStep::Wait(8));
            click(&mut p, BadPiggies(bad_piggies_ui::BadPiggiesAction::StartSim));
            check(&mut p, "第4关自动挂入马达", |s| {
                s.bad_piggies.sim.as_ref().is_some_and(|x| x.motor_dir == 1)
            });
            click(&mut p, BadPiggies(bad_piggies_ui::BadPiggiesAction::TriggerRockets));
            p.push_back(QaStep::Wait(55));
            p.push_back(QaStep::Shot("bp_playtest2_lv4_drive"));
            click(&mut p, BadPiggies(bad_piggies_ui::BadPiggiesAction::StopSim));
            click(&mut p, BadPiggies(bad_piggies_ui::BadPiggiesAction::Undo));
            click(&mut p, BadPiggies(bad_piggies_ui::BadPiggiesAction::SetCameraPreset(bad_piggies_game::BpCameraPreset::Cinema3D)));
            click(&mut p, BadPiggies(bad_piggies_ui::BadPiggiesAction::SetCameraPreset(bad_piggies_game::BpCameraPreset::SideBuild)));
            p.push_back(QaStep::Wait(6));
        }
        GameMode::Townscaper => {
            click(&mut p, Townscaper(townscaper_ui::TownscaperAction::SelectColor(0)));
            check(&mut p, "切换建筑颜色生效", |s| s.townscaper.save.selected_color == 0);
            click(&mut p, Townscaper(townscaper_ui::TownscaperAction::ToggleGrid));
            check(&mut p, "隐藏海面网格", |s| !s.townscaper.save.show_grid);
            click(&mut p, Townscaper(townscaper_ui::TownscaperAction::ToggleGrid));
            click(&mut p, Townscaper(townscaper_ui::TownscaperAction::CycleMood));
            check(&mut p, "切换光影至落日", |s| s.townscaper.save.mood == townscaper_game::TimeMood::Sunset);
            p.push_back(QaStep::Wait(10));
            click(&mut p, Townscaper(townscaper_ui::TownscaperAction::TogglePhoto));
            check(&mut p, "进入拍照模式", |s| s.townscaper.photo_mode);
            p.push_back(QaStep::Shot("photo"));
            click(&mut p, Townscaper(townscaper_ui::TownscaperAction::TogglePhoto));
            check(&mut p, "退出拍照模式", |s| !s.townscaper.photo_mode);
            click(&mut p, Townscaper(townscaper_ui::TownscaperAction::ClearTown));
            check(&mut p, "清空海岛归零", |s| s.townscaper.total_blocks() == 0);
            click(&mut p, Townscaper(townscaper_ui::TownscaperAction::Undo));
            check(&mut p, "撤销恢复建筑", |s| s.townscaper.total_blocks() > 50);
            click(&mut p, Townscaper(townscaper_ui::TownscaperAction::LoadPreset));
            check(&mut p, "载入预设海岛", |s| s.townscaper.total_blocks() > 50);
            click(&mut p, Townscaper(townscaper_ui::TownscaperAction::ZoomIn));
            click(&mut p, Townscaper(townscaper_ui::TownscaperAction::ResetCamera));
            p.push_back(QaStep::Wait(8));
        }
        GameMode::WorldOfGoo => {
            // === 第一轮实机试玩：第 1 关从开局到真实屏幕拖拽搭桥通关 ===
            check(&mut p, "默认进入第1关", |s| s.world_of_goo.level_idx == 0);
            p.push_back(QaStep::Wait(30));
            check(&mut p, "备用胶球贴地分散未堆叠", |s| {
                let pts: Vec<_> = s.world_of_goo.nodes.iter()
                    .filter(|n| matches!(n.state, world_of_goo_game::GooState::Crawling { .. }))
                    .map(|n| n.pos).collect();
                pts.len() >= 10
                    && (0..pts.len()).all(|i| (i + 1..pts.len()).all(|j| pts[i].distance(pts[j]) >= 0.30))
                    && pts.iter().all(|pt| pt.y <= 1.8)
            });
            p.push_back(QaStep::Shot("playtest1_start"));
            // 空白天空区域单指滑动：绝不误转 3D 镜头
            p.push_back(QaStep::Point(Area::Window, Vec2::new(0.50, 0.25), Vec2::new(0.62, 0.32), 10));
            check(&mut p, "空白单指不误转镜头", |s| {
                (s.world_of_goo.cam_yaw_target - (-0.06)).abs() < 0.01
                    && (s.world_of_goo.cam_pitch_target - 0.14).abs() < 0.01
            });
            // 轻点备用球误触测试：绝不误粘死浪费胶球
            p.push_back(QaStep::WogTapNoAttach);
            check(&mut p, "轻点不误焊胶球", |s| s.world_of_goo.struts.len() == 3);
            // 多步真实屏幕触控拖拽向右搭三角桥直至激活吸管
            for step in 0..8u32 {
                p.push_back(QaStep::WogBuild(step));
                p.push_back(QaStep::Wait(10));
                if step == 2 {
                    p.push_back(QaStep::Shot("playtest1_bridge"));
                }
            }
            check(&mut p, "第1关真实搭桥激活吸管", |s| s.world_of_goo.pipe_active);
            p.push_back(QaStep::Wait(480));
            check(&mut p, "第1关真实吸入过关", |s| {
                matches!(s.world_of_goo.outcome, world_of_goo_game::WogOutcome::Victory { .. })
            });
            p.push_back(QaStep::Shot("playtest1_victory"));

            // === 第二轮实机试玩：第 2 关搭高塔 + 第 5 关风车峡谷拖拽/撤销/视角 ===
            click(&mut p, WorldOfGoo(world_of_goo_ui::WorldOfGooAction::NextLevel));
            check(&mut p, "下一关进入第2关", |s| s.world_of_goo.level_idx == 1);
            p.push_back(QaStep::Wait(24));
            for step in 0..4u32 {
                p.push_back(QaStep::WogBuild(step));
                p.push_back(QaStep::Wait(10));
            }
            check(&mut p, "第2关真实拖拽搭高塔增杆", |s| s.world_of_goo.struts.len() >= 7);
            p.push_back(QaStep::Shot("playtest2_lv2_tower"));

            click(&mut p, WorldOfGoo(world_of_goo_ui::WorldOfGooAction::ToggleLevels));
            check(&mut p, "打开关卡抽屉", |s| s.world_of_goo.level_drawer_open);
            p.push_back(QaStep::Shot("levels"));
            click(&mut p, WorldOfGoo(world_of_goo_ui::WorldOfGooAction::SelectLevel(4)));
            check(&mut p, "切换到第5关风车峡谷", |s| s.world_of_goo.level_idx == 4);
            p.push_back(QaStep::Wait(20));
            p.push_back(QaStep::Shot("playtest2_lv5_start"));
            p.push_back(QaStep::WogBuild(0));
            p.push_back(QaStep::Wait(8));
            check(&mut p, "第5关拖球搭杆生效", |s| s.world_of_goo.struts.len() >= 4);
            click(&mut p, WorldOfGoo(world_of_goo_ui::WorldOfGooAction::Undo));
            check(&mut p, "撤销恢复连杆数", |s| s.world_of_goo.struts.len() == 3);
            click(&mut p, WorldOfGoo(world_of_goo_ui::WorldOfGooAction::SetCameraPreset(world_of_goo_game::WogCameraPreset::SideEng)));
            check(&mut p, "切换工程侧视", |s| s.world_of_goo.cam_preset == world_of_goo_game::WogCameraPreset::SideEng);
            click(&mut p, WorldOfGoo(world_of_goo_ui::WorldOfGooAction::SetCameraPreset(world_of_goo_game::WogCameraPreset::FreeOrbit)));
            click(&mut p, WorldOfGoo(world_of_goo_ui::WorldOfGooAction::SetCameraPreset(world_of_goo_game::WogCameraPreset::Depth3D)));
            click(&mut p, WorldOfGoo(world_of_goo_ui::WorldOfGooAction::Retry));
            p.push_back(QaStep::Wait(10));
        }
        GameMode::MechaSurvivor => {
            click(&mut p, MechaSurvivor(mecha_survivor_ui::MechaSurvivorAction::OpenHangar));
            check(&mut p, "打开永久天赋页", |s| s.mecha_survivor.screen == mecha_survivor_game::MsScreen::Hangar);
            p.push_back(QaStep::Shot("hangar"));
            click(&mut p, MechaSurvivor(mecha_survivor_ui::MechaSurvivorAction::StartRun(mecha_survivor_game::MsRunMode::Standard)));
            check(&mut p, "开始标准战斗", |s| s.mecha_survivor.screen == mecha_survivor_game::MsScreen::Playing);
            click(&mut p, MechaSurvivor(mecha_survivor_ui::MechaSurvivorAction::TogglePause));
            check(&mut p, "进入暂停菜单", |s| s.mecha_survivor.screen == mecha_survivor_game::MsScreen::Paused);
            click(&mut p, MechaSurvivor(mecha_survivor_ui::MechaSurvivorAction::TogglePause));
            p.push_back(QaStep::Wait(10));
        }
        GameMode::MathOdyssey => {
            p.push_back(QaStep::Wait(24));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::SelectIsland(3)));
            p.push_back(QaStep::Wait(10));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::SelectIslandLesson(34)));
            p.push_back(QaStep::Wait(14));
            p.push_back(QaStep::Shot("v5map"));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::EnterLesson(34)));
            check(&mut p, "进入农场点脚丫互动课", |s| s.math_odyssey.screen == math_odyssey_game::MoScreen::Lesson && s.math_odyssey.active_lesson == 34);
            p.push_back(QaStep::Wait(8));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::StepVisualOnce));
            p.push_back(QaStep::Wait(4));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::StepVisualOnce));
            p.push_back(QaStep::Wait(4));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::StepVisualOnce));
            p.push_back(QaStep::Wait(6));
            p.push_back(QaStep::Shot("v5farm"));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::SetLessonStep(math_odyssey_game::LessonStep::TransferDrill)));
            p.push_back(QaStep::Wait(8));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::SelectVariation(2)));
            p.push_back(QaStep::Wait(12));
            p.push_back(QaStep::Shot("v5quiz"));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::GoMap));
            p.push_back(QaStep::Wait(8));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::SelectIsland(1)));
            p.push_back(QaStep::Wait(8));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::EnterLesson(12)));
            check(&mut p, "进入小狗修花园篱笆互动课", |s| s.math_odyssey.screen == math_odyssey_game::MoScreen::Lesson && s.math_odyssey.active_lesson == 12);
            p.push_back(QaStep::Wait(8));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::StepVisualOnce));
            p.push_back(QaStep::Wait(20));
            p.push_back(QaStep::Shot("v5garden"));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::CompleteVisualInstant));
            p.push_back(QaStep::Wait(10));
            click(&mut p, MathOdyssey(math_odyssey_ui::MathOdysseyAction::GoMap));
            p.push_back(QaStep::Wait(6));
        }
        GameMode::AngryBirds => {
            click(&mut p, AngryBirds(angry_birds_ui::AngryBirdsAction::SelectChapter(4)));
            p.push_back(QaStep::Wait(4));
            click(&mut p, AngryBirds(angry_birds_ui::AngryBirdsAction::SelectPage(1)));
            p.push_back(QaStep::Wait(4));
            click(&mut p, AngryBirds(angry_birds_ui::AngryBirdsAction::SelectLevel(59)));
            click(&mut p, AngryBirds(angry_birds_ui::AngryBirdsAction::StartSelectedLevel));
            check(&mut p, "进入第 5-12 关终极猪皇要塞", |s| {
                s.angry_birds.screen == angry_birds_game::AbScreen::Battle && s.angry_birds.active_level == 59
            });
            p.push_back(QaStep::Wait(10));
            p.push_back(QaStep::Shot("boss60"));
            click(&mut p, AngryBirds(angry_birds_ui::AngryBirdsAction::BackToLevels));
            p.push_back(QaStep::Wait(6));
            click(&mut p, AngryBirds(angry_birds_ui::AngryBirdsAction::SelectChapter(0)));
            p.push_back(QaStep::Wait(4));
            click(&mut p, AngryBirds(angry_birds_ui::AngryBirdsAction::SelectPage(0)));
            p.push_back(QaStep::Wait(4));
            click(&mut p, AngryBirds(angry_birds_ui::AngryBirdsAction::SelectLevel(3)));
            click(&mut p, AngryBirds(angry_birds_ui::AngryBirdsAction::StartSelectedLevel));
            check(&mut p, "进入第 1-4 关猪王木堡", |s| {
                s.angry_birds.screen == angry_birds_game::AbScreen::Battle && s.angry_birds.active_level == 3
            });
            p.push_back(QaStep::Wait(8));
            p.push_back(QaStep::Shot("battle"));
            p.push_back(QaStep::Point(Area::Window, Vec2::new(0.16, 0.67), Vec2::new(0.10, 0.74), 12));
            p.push_back(QaStep::Wait(24));
            p.push_back(QaStep::Point(Area::Window, Vec2::new(0.50, 0.40), Vec2::new(0.50, 0.40), 2));
            p.push_back(QaStep::Wait(55));
            p.push_back(QaStep::Shot("flight"));
            click(&mut p, AngryBirds(angry_birds_ui::AngryBirdsAction::RestartLevel));
            p.push_back(QaStep::Wait(10));
            click(&mut p, AngryBirds(angry_birds_ui::AngryBirdsAction::BackToLevels));
            check(&mut p, "返回怒鸟弹弓选关", |s| {
                s.angry_birds.screen == angry_birds_game::AbScreen::LevelSelect
            });
            p.push_back(QaStep::Wait(6));
        }
        GameMode::CarrotDefense => {
            p.push_back(QaStep::Wait(24));
            p.push_back(QaStep::Shot("cd_levels"));
            click(&mut p, CarrotDefense(carrot_defense_ui::CarrotDefenseAction::StartSelectedLevel));
            check(&mut p, "进入保卫萝卜第 6 关阳光草坪", |s| {
                s.carrot_defense.screen == carrot_defense_game::CdScreen::Battle
                    && s.carrot_defense.active_level == 5
            });
            p.push_back(QaStep::Wait(16));
            p.push_back(QaStep::CdAction(carrot_defense_ui::CarrotDefenseAction::QaSelectEmpty));
            check(&mut p, "点选空草格弹出原地建塔条", |s| {
                matches!(s.carrot_defense.selection, carrot_defense_game::SelectionState::EmptyTile(_, _))
            });
            p.push_back(QaStep::Wait(8));
            p.push_back(QaStep::Shot("cd_battle_build"));
            click(&mut p, CarrotDefense(carrot_defense_ui::CarrotDefenseAction::BuildTurret(crate::carrot_defense_levels::TurretKind::Bottle)));
            check(&mut p, "建造瓶子炮", |s| s.carrot_defense.turrets.len() == 1);
            p.push_back(QaStep::CdAction(carrot_defense_ui::CarrotDefenseAction::QaSelectEmpty));
            p.push_back(QaStep::Wait(4));
            click(&mut p, CarrotDefense(carrot_defense_ui::CarrotDefenseAction::BuildTurret(crate::carrot_defense_levels::TurretKind::Rocket)));
            check(&mut p, "建造小火箭", |s| s.carrot_defense.turrets.len() == 2);
            p.push_back(QaStep::CdAction(carrot_defense_ui::CarrotDefenseAction::QaSelectChest));
            check(&mut p, "锁定宝箱集火准星", |s| s.carrot_defense.focus.is_some());
            p.push_back(QaStep::CdAction(carrot_defense_ui::CarrotDefenseAction::QaSelectTurret));
            check(&mut p, "选中炮塔显示射程圈和升级/卖", |s| {
                matches!(s.carrot_defense.selection, carrot_defense_game::SelectionState::TurretTile(_, _))
            });
            p.push_back(QaStep::Wait(45));
            p.push_back(QaStep::Shot("cd_battle_upgrade"));
            click(&mut p, CarrotDefense(carrot_defense_ui::CarrotDefenseAction::TogglePause));
            check(&mut p, "暂停游戏进入布阵", |s| s.carrot_defense.paused);
            p.push_back(QaStep::CdAction(carrot_defense_ui::CarrotDefenseAction::QaSelectEmpty));
            p.push_back(QaStep::Wait(4));
            click(&mut p, CarrotDefense(carrot_defense_ui::CarrotDefenseAction::BuildTurret(crate::carrot_defense_levels::TurretKind::Sunflower)));
            check(&mut p, "暂停期间可正常建塔", |s| s.carrot_defense.turrets.len() == 3);
            click(&mut p, CarrotDefense(carrot_defense_ui::CarrotDefenseAction::TogglePause));
            p.push_back(QaStep::CdAction(carrot_defense_ui::CarrotDefenseAction::QaTriggerVictory));
            check(&mut p, "通关弹出金萝卜双徽章结算", |s| {
                s.carrot_defense.outcome == carrot_defense_game::CdOutcome::Victory
            });
            p.push_back(QaStep::Wait(10));
            p.push_back(QaStep::Shot("cd_victory"));
            click(&mut p, CarrotDefense(carrot_defense_ui::CarrotDefenseAction::BackToLevels));
            check(&mut p, "返回保卫萝卜选关", |s| {
                s.carrot_defense.screen == carrot_defense_game::CdScreen::LevelSelect
            });
            p.push_back(QaStep::Wait(6));
        }
        GameMode::Contra => {
            p.push_back(QaStep::Wait(24));
            p.push_back(QaStep::Shot("contra_title"));
            p.push_back(QaStep::ContraAction(contra_ui::ContraAction::QaSetupJungle));
            check(&mut p, "进入魂斗罗热带丛林吊桥战斗", |s| {
                s.contra.screen == contra_game::ContraScreen::Playing
                    && s.contra.bullets.len() >= 5
            });
            p.push_back(QaStep::Wait(14));
            p.push_back(QaStep::Shot("contra_jungle"));
            p.push_back(QaStep::ContraAction(contra_ui::ContraAction::QaJumpToBoss));
            check(&mut p, "切换第 1 关防御要塞 Boss 战", |s| {
                s.contra.boss.active && s.contra.boss.hp < s.contra.boss.max_hp
            });
            p.push_back(QaStep::Wait(14));
            p.push_back(QaStep::Shot("contra_boss"));
            click(&mut p, Contra(contra_ui::ContraAction::TogglePause));
            check(&mut p, "魂斗罗暂停弹窗", |s| s.contra.paused);
            click(&mut p, Contra(contra_ui::ContraAction::TogglePause));
            p.push_back(QaStep::ContraAction(contra_ui::ContraAction::QaForceClear));
            check(&mut p, "击败 Boss 进入过关结算", |s| {
                s.contra.outcome == contra_game::ContraOutcome::StageClear
            });
            click(&mut p, Contra(contra_ui::ContraAction::BackToTitle));
            check(&mut p, "返回魂斗罗选关主页", |s| {
                s.contra.screen == contra_game::ContraScreen::Title
            });
            p.push_back(QaStep::Wait(6));
        }
        GameMode::BattleCity => {
            p.push_back(QaStep::Wait(24));
            p.push_back(QaStep::Shot("bc_title"));
            p.push_back(QaStep::BcAction(battle_city_ui::BattleCityAction::QaShowcaseBattle));
            check(&mut p, "进入经典坦克大战核心战斗", |s| {
                s.battle_city.screen == battle_city_game::BcScreen::Playing
                    && s.battle_city.enemies.len() == 5
                    && s.battle_city.player.tier == 3
            });
            p.push_back(QaStep::Wait(10));
            p.push_back(QaStep::Shot("bc_battle"));
            click(&mut p, BattleCity(battle_city_ui::BattleCityAction::TogglePause));
            check(&mut p, "坦克大战暂停弹窗", |s| s.battle_city.paused);
            click(&mut p, BattleCity(battle_city_ui::BattleCityAction::TogglePause));
            p.push_back(QaStep::BcAction(battle_city_ui::BattleCityAction::QaShowStageClear));
            check(&mut p, "过关展示 FC 击破计分板", |s| {
                s.battle_city.screen == battle_city_game::BcScreen::StageClear
                    && s.battle_city.total_stage_kills() == 20
            });
            p.push_back(QaStep::Wait(10));
            p.push_back(QaStep::Shot("bc_clear"));
            click(&mut p, BattleCity(battle_city_ui::BattleCityAction::OpenStageSelect));
            check(&mut p, "打开 35 关自由选关", |s| {
                s.battle_city.screen == battle_city_game::BcScreen::StageSelect
            });
            click(&mut p, BattleCity(battle_city_ui::BattleCityAction::BackToTitle));
            check(&mut p, "返回经典坦克大战标题页", |s| {
                s.battle_city.screen == battle_city_game::BcScreen::Title
            });
            p.push_back(QaStep::Wait(6));
        }
        GameMode::MetalSlug => {
            p.push_back(QaStep::Wait(20));
            p.push_back(QaStep::Shot("ms_title"));
            p.push_back(QaStep::MsAction(metal_slug_ui::MetalSlugAction::QaShowcaseBattle));
            check(&mut p, "进入合金弹头丛林战斗", |s| {
                s.metal_slug.screen == metal_slug_game::MsScreen::Playing
                    && s.metal_slug.bullets.len() >= 5
            });
            p.push_back(QaStep::Wait(10));
            p.push_back(QaStep::Shot("ms_battle"));
            p.push_back(QaStep::MsAction(metal_slug_ui::MetalSlugAction::QaShowcaseBoss));
            check(&mut p, "进入 SV-001 战车 Boss 决战", |s| {
                s.metal_slug.hero.in_slug && s.metal_slug.boss.active
            });
            p.push_back(QaStep::Wait(10));
            p.push_back(QaStep::Shot("ms_boss"));
            click(&mut p, MetalSlug(metal_slug_ui::MetalSlugAction::TogglePause));
            check(&mut p, "合金弹头暂停弹窗", |s| s.metal_slug.paused);
            click(&mut p, MetalSlug(metal_slug_ui::MetalSlugAction::TogglePause));
            p.push_back(QaStep::MsAction(metal_slug_ui::MetalSlugAction::QaForceClear));
            check(&mut p, "击败 Boss 过关结算", |s| {
                s.metal_slug.outcome == metal_slug_game::MsOutcome::MissionClear
            });
            click(&mut p, MetalSlug(metal_slug_ui::MetalSlugAction::BackToTitle));
            check(&mut p, "返回合金弹头选关主页", |s| {
                s.metal_slug.screen == metal_slug_game::MsScreen::Title
            });
            p.push_back(QaStep::Wait(6));
        }
        GameMode::CadillacsDinosaurs => {
            p.push_back(QaStep::Wait(18));
            p.push_back(QaStep::Shot("cdino_title"));
            p.push_back(QaStep::CdinoAction(cadillacs_dinosaurs_ui::CdinoAction::QaShowcaseStreet));
            check(&mut p, "进入恐龙快打街斗", |s| {
                s.cadillacs.screen == cadillacs_dinosaurs_game::CdScreen::Playing
                    && s.cadillacs.combo_hits == 8
            });
            p.push_back(QaStep::Wait(8));
            p.push_back(QaStep::Shot("cdino_street"));
            p.push_back(QaStep::CdinoAction(cadillacs_dinosaurs_ui::CdinoAction::QaShowcaseHighway));
            check(&mut p, "进入死亡公路凯迪拉克 Boss 战", |s| {
                s.cadillacs.hero.in_car && s.cadillacs.last_target_is_boss
            });
            p.push_back(QaStep::Wait(8));
            p.push_back(QaStep::Shot("cdino_highway"));
            p.push_back(QaStep::CdinoAction(cadillacs_dinosaurs_ui::CdinoAction::QaForceClear));
            check(&mut p, "击败霍格过关结算", |s| {
                s.cadillacs.outcome == cadillacs_dinosaurs_game::CdOutcome::StageClear
            });
            click(&mut p, Cadillacs(cadillacs_dinosaurs_ui::CdinoAction::BackToTitle));
            check(&mut p, "返回恐龙快打选人主页", |s| {
                s.cadillacs.screen == cadillacs_dinosaurs_game::CdScreen::Title
            });
            p.push_back(QaStep::Wait(6));
        }
        GameMode::KnightsOfValour => {
            p.push_back(QaStep::Wait(18));
            p.push_back(QaStep::Shot("kov_title"));
            p.push_back(QaStep::KovAction(kov_ui::KovAction::QaShowcaseBattle));
            check(&mut p, "进入三国战纪张辽火剑实战", |s| {
                s.kov.screen == kov_game::KovScreen::Playing
                    && s.kov.hero.sword == crate::kov_levels::KovSwordKind::Fire
            });
            p.push_back(QaStep::Wait(8));
            p.push_back(QaStep::Shot("kov_battle"));
            p.push_back(QaStep::KovAction(kov_ui::KovAction::QaShowcaseBoss));
            check(&mut p, "进入张辽爆气吕布 Boss 决战", |s| {
                s.kov.hero.burst_t > 0.0 && s.kov.ally.is_some()
            });
            p.push_back(QaStep::Wait(8));
            p.push_back(QaStep::Shot("kov_boss"));
            p.push_back(QaStep::KovAction(kov_ui::KovAction::QaForceClear));
            check(&mut p, "斩落吕布大捷通关", |s| {
                s.kov.outcome == kov_game::KovOutcome::ChapterClear
            });
            click(&mut p, Kov(kov_ui::KovAction::BackToTitle));
            check(&mut p, "返回三国战纪选将主页", |s| {
                s.kov.screen == kov_game::KovScreen::Title
            });
            p.push_back(QaStep::Wait(6));
        }
    }
    p.push_back(QaStep::Shot("checked"));
    if !matches!(s.mode, GameMode::Descent | GameMode::GoldRunner) {
        p.push_back(QaStep::Help);
    }
    p.push_back(QaStep::Library);
    p.push_back(QaStep::Wait(15));
    check(&mut p, "返回游戏库", |s| s.library_open);
    p.push_back(QaStep::Shot("library"));
    click(&mut p, LibraryReturn);
    check(&mut p, "从游戏库返回对局", |s| !s.library_open);
    p.push_back(QaStep::Wait(15));
    p.push_back(QaStep::Shot("returned"));
    if matches!(
        s.mode,
        GameMode::Island | GameMode::CloudBridge | GameMode::FreeBuild | GameMode::CrystalGarden
    ) {
        if s.mode == GameMode::CrystalGarden {
            click(&mut p, RestaurantTile(2, 2));
        } else {
            if s.mode == GameMode::FreeBuild {
                click(&mut p, Build);
            }
            p.push_back(QaStep::BuildCell);
        }
        check(&mut p, "游戏库返回后仍可搭建", |s| {
            if s.mode == GameMode::CrystalGarden {
                s.message.contains("家具已放好")
            } else {
                !s.undo.is_empty()
            }
        });
    }
    // The tank library card launches the online game. Native controls use the
    // development entry and the return-to-current-game button tested above.
    if s.mode != GameMode::TankBattle {
        p.push_back(QaStep::Library);
        p.push_back(QaStep::Wait(15));
        p.push_back(QaStep::SelectFromLibrary);
        p.push_back(QaStep::Shot("reentered"));
    }
    p
}

fn cloud_qa_route(
    p: &mut VecDeque<QaStep>,
    g: &mut crate::cloud_walk_game::CloudWalk,
    target: usize,
    keyboard: bool,
) {
    let mut from = vec![None; g.map.cells.len()];
    let mut queue = VecDeque::from([g.robot]);
    from[g.robot] = Some(g.robot);
    while let Some(id) = queue.pop_front() {
        if id == target {
            break;
        }
        let [x, z] = g.map.cells[id].at;
        for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            if let Some(n) = g.map.id([x + dx, z + dz]) {
                if from[n].is_none() && g.passable(n) {
                    from[n] = Some(id);
                    queue.push_back(n);
                }
            }
        }
    }
    let mut route = vec![];
    let mut n = target;
    while n != g.robot {
        route.push(n);
        n = from[n].expect("reference route");
    }
    route.reverse();
    for n in route {
        let a = g.map.cells[g.robot].at;
        let b = g.map.cells[n].at;
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        if keyboard {
            p.push_back(QaStep::Keys(
                vec![if dx > 0 {
                    KeyCode::KeyD
                } else if dx < 0 {
                    KeyCode::KeyA
                } else if dz > 0 {
                    KeyCode::KeyS
                } else {
                    KeyCode::KeyW
                }],
                3,
            ));
        } else {
            p.push_back(QaStep::Hold(
                Action::CloudWalk(CloudAction::Move(dx, dz)),
                1,
            ));
        }
        g.move_dir(dx, dz);
        p.push_back(QaStep::CloudPosition(g.map.cells[g.robot].at));
    }
}
fn cloud_walk_scenario(_s: &Session) -> VecDeque<QaStep> {
    use crate::cloud_walk_game::CloudWalk;
    use CloudAction::*;
    let mut p = VecDeque::from([QaStep::Wait(120), QaStep::Shot("initial")]);
    let click = |p: &mut VecDeque<QaStep>, a| p.push_back(QaStep::Click(Action::CloudWalk(a)));
    if std::env::var_os("MAGNET_QA_PUZZLE_RELOAD").is_some() {
        check(&mut p, "新地图存档独立恢复", |s| {
            s.cloud_walk.snapshot().valid()
                && s.cloud_walk.progress.stars.iter().all(|n| *n == 3)
                && !s.cloud_walk.plan.bridges.is_empty()
        });
        p.push_back(QaStep::Shot("restored"));
        return p;
    }
    for stage in 0..6 {
        let mut g = CloudWalk::default();
        g.choose(stage);
        let plan = g.verification_plan().unwrap();
        click(&mut p, Stage(stage));
        click(&mut p, Restart);
        if stage == 0 {
            click(&mut p, Enter);
            p.push_back(QaStep::Keys(vec![KeyCode::KeyD], 1));
            p.push_back(QaStep::Keys(vec![KeyCode::KeyD], 1));
            check(&mut p, "缺桥停在岸边", |s| {
                s.cloud_walk.map.cells[s.cloud_walk.robot].at == [1, 0] && !s.cloud_walk.won
            });
            click(&mut p, Back);
            let (&id, &material) = plan.bridges.iter().next().unwrap();
            click(&mut p, Material(material));
            p.push_back(QaStep::CloudPlace(id));
            check(&mut p, "选择材料后能搭上桥块", |s| {
                !s.cloud_walk.plan.bridges.is_empty()
            });
            click(&mut p, Erase);
            p.push_back(QaStep::CloudPlace(id));
            check(&mut p, "拆除退回材料", |s| {
                s.cloud_walk.plan.bridges.is_empty()
            });
            click(&mut p, Undo);
            check(&mut p, "撤销恢复桥块", |s| {
                s.cloud_walk.plan.bridges.len() == 1
            });
            click(&mut p, Restart);
        }
        for (&id, &b) in &plan.bridges {
            click(&mut p, Material(b));
            p.push_back(QaStep::CloudPlace(id));
        }
        check(&mut p, "地图桥梁与材料合法", |s| {
            s.cloud_walk.snapshot().valid() && !s.cloud_walk.plan.bridges.is_empty()
        });
        p.push_back(QaStep::VisualFit);
        p.push_back(QaStep::Shot(
            [
                "map-1-plan",
                "map-2-plan",
                "map-3-plan",
                "map-4-plan",
                "map-5-plan",
                "map-6-plan",
            ][stage],
        ));
        click(&mut p, Enter);
        p.push_back(QaStep::Wait(45));
        check(&mut p, "进入过桥后等待不会自动移动", |s| {
            s.cloud_walk.walking
                && s.cloud_walk.robot == s.cloud_walk.map.start
                && !s.cloud_walk.won
        });
        p.push_back(QaStep::VisualFit);
        p.push_back(QaStep::Shot("walking-ui"));
        p.push_back(QaStep::VisualFit);
        g.plan = plan;
        g.enter();
        if stage == 0 {
            p.push_back(QaStep::Keys(vec![KeyCode::KeyD], 24));
            check(&mut p, "键盘长按连续移动且松开停止", |s| {
                s.cloud_walk.map.cells[s.cloud_walk.robot].at == [4, 0]
            });
            g.move_dir(1, 0);
            g.move_dir(1, 0);
            g.move_dir(1, 0);
            g.move_dir(1, 0);
            p.push_back(QaStep::Wait(20));
            check(&mut p, "松开不会继续前进", |s| {
                s.cloud_walk.map.cells[s.cloud_walk.robot].at == [4, 0]
            });
        }
        if stage == 0 {
            p.push_back(QaStep::Hold(Action::CloudWalk(Move(-1, 0)), 24));
            p.push_back(QaStep::Wait(20));
            check(&mut p, "长按屏幕方向键并松开停在起点", |s| {
                s.cloud_walk.robot == s.cloud_walk.map.start
            });
            for _ in 0..4 {
                g.move_dir(-1, 0);
            }
        }
        if stage == 5 {
            let goal = g.map.goal;
            cloud_qa_route(&mut p, &mut g, goal, false);
            check(&mut p, "终点会挡住尚未取星晶的玩家", |s| {
                !s.cloud_walk.won
                    && !s.cloud_walk.gem_taken
                    && s.cloud_walk.robot != s.cloud_walk.map.goal
            });
            p.push_back(QaStep::Shot("required-crystal-blocked"));
        }
        let targets = g
            .map
            .gem
            .into_iter()
            .chain(std::iter::once(g.map.goal))
            .collect::<Vec<_>>();
        for target in targets {
            cloud_qa_route(&mut p, &mut g, target, stage == 0);
        }
        p.push_back(QaStep::Wait(12));
        check(
            &mut p,
            "真实手动输入到达终点并收集星晶",
            |s| s.cloud_walk.won && s.cloud_walk.progress.stars[s.cloud_walk.stage] == 3,
        );
        p.push_back(QaStep::Shot(
            [
                "map-1-won",
                "map-2-won",
                "map-3-won",
                "map-4-won",
                "map-5-won",
                "map-6-won",
            ][stage],
        ));
        click(&mut p, Back);
        check(&mut p, "返回搭桥回起点且保留桥梁", |s| {
            !s.cloud_walk.walking
                && s.cloud_walk.robot == s.cloud_walk.map.start
                && !s.cloud_walk.plan.bridges.is_empty()
        });
    }
    check(&mut p, "六张独立地图全部完成", |s| {
        s.cloud_walk.progress.stars.iter().all(|n| *n == 3)
    });
    p.push_back(QaStep::Help);
    p.push_back(QaStep::Library);
    p.push_back(QaStep::SelectFromLibrary);
    check(&mut p, "重新进入保留新地图进度", |s| {
        s.cloud_walk.progress.stars.iter().all(|n| *n == 3)
    });
    p
}
fn puzzle_scenario(s: &Session) -> VecDeque<QaStep> {
    use crate::puzzle_game::{Bridge, Op};
    use PuzzleAction::*;
    let mut p = VecDeque::from([QaStep::Wait(120), QaStep::Shot("initial")]);
    let click = |p: &mut VecDeque<QaStep>, a| p.push_back(QaStep::Click(Action::Puzzle(a)));
    if std::env::var_os("MAGNET_QA_PUZZLE_RELOAD").is_some() {
        check(
            &mut p,
            "重新启动后读取桥梁、指令和星级",
            |s| {
                let g = &s.builder_puzzles[puzzle_index(s)];
                g.snapshot().valid(g.kind)
                    && g.progress.stars.iter().any(|n| *n > 0)
                    && !g.plan.bridges.is_empty()
            },
        );
        p.push_back(QaStep::Shot("restored"));
        p.push_back(QaStep::Library);
        return p;
    }
    let fill = |p: &mut VecDeque<QaStep>, nodes: &[usize], material| {
        click(p, Material(material));
        for &n in nodes {
            click(p, Cell(n));
        }
    };
    let guide = |p: &mut VecDeque<QaStep>, stage| {
        click(p, Build(false));
        click(p, Clear);
        if stage == 5 {
            click(p, Add(Op::Right));
            click(p, Repeat);
        }
        click(p, Add(Op::Forward));
        click(p, Repeat);
        click(p, Repeat);
        if stage == 4 {
            for (op, repeats) in [
                (Op::Right, 1),
                (Op::Forward, 1),
                (Op::Left, 1),
                (Op::Forward, 3),
                (Op::Right, 1),
                (Op::Forward, 1),
            ] {
                click(p, Add(op));
                for _ in 1..repeats {
                    click(p, Repeat);
                }
            }
        } else if matches!(stage, 1 | 2 | 5) {
            click(p, Add(Op::Right));
            click(p, Add(Op::Forward));
            click(p, Repeat);
            click(p, Add(Op::Left));
            click(p, Add(Op::Forward));
            click(p, Repeat);
            click(p, Repeat);
        }
    };
    if std::env::var_os("MAGNET_QA_PUZZLE_CAMPAIGN").is_some()
        || std::env::var_os("MAGNET_QA_PUZZLE_ADDED").is_some()
    {
        let stages: Vec<usize> = if std::env::var_os("MAGNET_QA_PUZZLE_ADDED").is_some() {
            vec![3, 4, 5]
        } else {
            (1..=crate::puzzle_game::LEVEL_COUNT)
                .map(|n| {
                    crate::puzzle_game::Level::index_for_number(
                        if s.mode == GameMode::CloudBridge {
                            PuzzleKind::Cloud
                        } else {
                            PuzzleKind::Robot
                        },
                        n,
                    )
                    .unwrap()
                })
                .collect()
        };
        for stage in stages {
            click(&mut p, Stage(stage));
            if s.mode == GameMode::CloudBridge {
                click(&mut p, Restart);
            }
            if s.mode == GameMode::CloudBridge {
                if stage <= 3 {
                    fill(&mut p, &[2, 4], Bridge::Wood);
                    fill(
                        &mut p,
                        &[3],
                        if matches!(stage, 2 | 3) {
                            Bridge::Stone
                        } else {
                            Bridge::Wood
                        },
                    );
                } else {
                    let stone = if stage == 4 { 8 } else { 10 };
                    for node in [8, 9, 10, 11, 15, 16, 17] {
                        fill(
                            &mut p,
                            &[node],
                            if node == stone {
                                Bridge::Stone
                            } else {
                                Bridge::Wood
                            },
                        );
                    }
                }
            } else {
                click(&mut p, Build(true));
                fill(
                    &mut p,
                    if matches!(stage, 0 | 3) {
                        &[1, 2]
                    } else if stage == 4 {
                        &[1, 2, 9, 10]
                    } else {
                        &[1, 2, 6]
                    },
                    Bridge::Wood,
                );
                guide(&mut p, stage);
            }
            check(&mut p, "关卡库存与指令容量合法", |s| {
                let g = &s.builder_puzzles[puzzle_index(s)];
                g.snapshot().valid(g.kind)
            });
            p.push_back(QaStep::VisualFit);
            p.push_back(QaStep::Shot(
                [
                    "stage-1-plan",
                    "stage-2-plan",
                    "stage-3-plan",
                    "added-a-plan",
                    "added-b-plan",
                    "added-c-plan",
                ][stage],
            ));
            click(&mut p, Run);
            p.push_back(QaStep::Wait(450));
            check(
                &mut p,
                "关卡通过真实搭桥与指令操作通关",
                |s| {
                    let g = &s.builder_puzzles[puzzle_index(s)];
                    g.won && g.progress.stars[g.stage] > 0
                },
            );
            p.push_back(QaStep::Shot(
                [
                    "stage-1-won",
                    "stage-2-won",
                    "stage-3-won",
                    "added-a-won",
                    "added-b-won",
                    "added-c-won",
                ][stage],
            ));
            if stage == 1 {
                if s.mode == GameMode::CloudBridge {
                    click(&mut p, Restart);
                    fill(&mut p, &[8, 9, 10, 11, 15, 16, 17], Bridge::Wood);
                } else {
                    click(&mut p, Build(true));
                    click(&mut p, Erase);
                    click(&mut p, Cell(6));
                    fill(&mut p, &[9, 10], Bridge::Wood);
                    click(&mut p, Build(false));
                    click(&mut p, Clear);
                    for (op, repeats) in [
                        (Op::Forward, 3),
                        (Op::Right, 1),
                        (Op::Forward, 1),
                        (Op::Left, 1),
                        (Op::Forward, 3),
                        (Op::Right, 1),
                        (Op::Forward, 1),
                    ] {
                        click(&mut p, Add(op));
                        for _ in 1..repeats {
                            click(&mut p, Repeat);
                        }
                    }
                }
                click(&mut p, Run);
                p.push_back(QaStep::Wait(600));
                check(
                    &mut p,
                    "分支关第二条路线也可通关并收集星晶",
                    |s| {
                        let g = &s.builder_puzzles[puzzle_index(s)];
                        g.won && g.bonus
                    },
                );
                p.push_back(QaStep::Shot("branch-alternative-won"));
            }
        }
    } else if s.mode == GameMode::CloudBridge {
        click(&mut p, Stage(2));
        click(&mut p, Restart);
        p.push_back(QaStep::VisualFit);
        p.push_back(QaStep::Shot("confirmed-cloud"));
        fill(&mut p, &[2, 3, 4], Bridge::Wood);
        click(&mut p, Run);
        p.push_back(QaStep::Wait(180));
        check(&mut p, "木桥无法通过风口，保留搭建", |s| {
            let g = &s.builder_puzzles[0];
            !g.won && g.robot == 2 && g.plan.bridges.len() == 3
        });
        p.push_back(QaStep::Shot("wind-error"));
        fill(&mut p, &[3], Bridge::Stone);
        check(&mut p, "替换石桥退回木桥", |s| {
            s.builder_puzzles[0].remaining(Bridge::Wood) == 5
                && s.builder_puzzles[0].remaining(Bridge::Stone) == 0
        });
        click(&mut p, Undo);
        check(&mut p, "撤销恢复材料", |s| {
            s.builder_puzzles[0].remaining(Bridge::Stone) == 1
        });
        fill(&mut p, &[3], Bridge::Stone);
        click(&mut p, Run);
        p.push_back(QaStep::Wait(400));
        check(&mut p, "近路可以独立通关", |s| {
            s.builder_puzzles[0].won && !s.builder_puzzles[0].bonus
        });
        p.push_back(QaStep::Shot("direct-won"));
        click(&mut p, Restart);
        fill(&mut p, &[8, 9, 10, 11, 15, 16, 17], Bridge::Wood);
        click(&mut p, Cell(2));
        check(&mut p, "库存不足不能继续铺桥", |s| {
            s.builder_puzzles[0].remaining(Bridge::Wood) == 0
                && s.builder_puzzles[0].plan.bridges.len() == 7
        });
        click(&mut p, Undo);
        check(&mut p, "耗尽材料后撤销退款", |s| {
            s.builder_puzzles[0].remaining(Bridge::Wood) == 1
        });
        click(&mut p, Cell(17));
        click(&mut p, Run);
        p.push_back(QaStep::Wait(600));
        check(&mut p, "绕路通关并获得额外星晶", |s| {
            s.builder_puzzles[0].won && s.builder_puzzles[0].bonus
        });
        p.push_back(QaStep::Shot("detour-won"));
    } else {
        click(&mut p, Stage(2));
        click(&mut p, Build(true));
        fill(&mut p, &[1, 2, 6], Bridge::Wood);
        click(&mut p, Undo);
        check(&mut p, "有限木桥撤销退款", |s| {
            s.builder_puzzles[1].remaining(Bridge::Wood) == 1
        });
        click(&mut p, Cell(6));
        guide(&mut p, 2);
        check(&mut p, "可见5张指令包含重复次数", |s| {
            let g = &s.builder_puzzles[1];
            g.plan.cards.len() == 5
                && g.plan.cards[0].repeats == 3
                && g.plan.cards[2].repeats == 2
                && g.plan.cards[4].repeats == 3
        });
        p.push_back(QaStep::VisualFit);
        p.push_back(QaStep::Shot("confirmed-program"));
        for _ in 0..6 {
            click(&mut p, Step);
        }
        check(&mut p, "第6个动作踩机关开门", |s| {
            s.builder_puzzles[1].gate_open && s.builder_puzzles[1].robot == 5
        });
        p.push_back(QaStep::Shot("gate-open"));
        click(&mut p, Reset);
        check(&mut p, "复位关门并保留桥梁指令", |s| {
            let g = &s.builder_puzzles[1];
            !g.gate_open && g.plan.bridges.len() == 3 && g.plan.cards.len() == 5
        });
        click(&mut p, Run);
        p.push_back(QaStep::Wait(450));
        check(&mut p, "实际程序运行通关", |s| {
            s.builder_puzzles[1].won
        });
        p.push_back(QaStep::Shot("program-won"));
        click(&mut p, Clear);
        for _ in 0..9 {
            click(&mut p, Add(Op::Wait));
        }
        check(&mut p, "指令上限8张且可保存", |s| {
            let g = &s.builder_puzzles[1];
            g.plan.cards.len() == 8 && g.snapshot().valid(PuzzleKind::Robot)
        });
        p.push_back(QaStep::VisualFit);
        p.push_back(QaStep::Shot("full-program"));
    }
    p.push_back(QaStep::Help);
    p.push_back(QaStep::Library);
    check(&mut p, "返回游戏库", |s| s.library_open);
    p.push_back(QaStep::SelectFromLibrary);
    check(&mut p, "再次进入保留新关卡进度", |s| {
        let g = &s.builder_puzzles[puzzle_index(s)];
        g.snapshot().valid(g.kind) && g.progress.stars.iter().any(|n| *n > 0)
    });
    p.push_back(QaStep::Shot("reentered"));
    p
}

fn builder_campaign(s: &Session) -> VecDeque<QaStep> {
    use Action::*;
    let mut p = VecDeque::from([QaStep::Wait(120), QaStep::Shot("initial")]);
    for level in 0..5 {
        click(
            &mut p,
            if s.mode == GameMode::CloudBridge {
                CloudLevel(level)
            } else {
                BuilderLevel(level)
            },
        );
        click(&mut p, Code);
        click(&mut p, Clear);
        let mut work = Work::default();
        work.choose_level(level);
        assert!(work.load_guide_route());
        let operations = Runner::new(&work).ops;
        if s.mode == GameMode::Island && matches!(level, 3 | 4) {
            click(&mut p, Finish);
        }
        for instruction in &operations {
            click(&mut p, Add(*instruction));
        }
        p.push_back(QaStep::VisualFit);
        p.push_back(QaStep::Shot(
            [
                "program-1",
                "program-2",
                "program-3",
                "program-4",
                "program-5",
            ][level],
        ));
        click(&mut p, Run);
        p.push_back(QaStep::Wait((operations.len() as u32 + 1) * 26));
        check(
            &mut p,
            "真实操作完成关卡、收集星晶并抵达目标",
            |s| s.work.world.won() && s.work.completed.contains(&s.work.level),
        );
        p.push_back(QaStep::Shot(
            ["won-1", "won-2", "won-3", "won-4", "won-5"][level],
        ));
    }
    click(
        &mut p,
        if s.mode == GameMode::CloudBridge {
            CloudLevel(5)
        } else {
            BuilderLevel(5)
        },
    );
    click(&mut p, Build);
    for (i, cell) in (4..=5)
        .flat_map(|x| (-2..=2).map(move |z| [x, 0, z]))
        .enumerate()
    {
        click(
            &mut p,
            Material(
                [
                    crate::game::Material::Wood,
                    crate::game::Material::Stone,
                    crate::game::Material::Grass,
                ][i % 3],
            ),
        );
        p.push_back(QaStep::BuilderPlace(cell));
    }
    check(
        &mut p,
        "终章通过真实搭建完成10块3种材料",
        |s| {
            let (n, m) = s.work.creative_progress();
            n >= 10 && m >= 3 && s.work.completed.contains(&5)
        },
    );
    p.push_back(QaStep::Shot("creative-complete"));
    p.push_back(QaStep::Library);
    check(&mut p, "返回游戏库", |s| s.library_open);
    p
}

type Surfaces<'w, 's> = Query<
    'w,
    's,
    (
        &'static ComputedNode,
        &'static GlobalTransform,
        Option<&'static Action>,
        Option<&'static BomberJoystick>,
        Option<&'static TankStick>,
        Option<&'static TankFirePad>,
        Option<&'static BubbleBoard>,
        Option<&'static GardenBoard>,
        Option<&'static bevy::ui::CalculatedClip>,
        Option<&'static BomberTouchPlace>,
    ),
>;

fn input(
    mut qa: ResMut<Qa>,
    mut s: ResMut<Session>,
    forest: Res<ForestTrain>,
    courier_canvases: Query<&ComputedNode, With<CourierCanvas>>,
    snake_boards: Query<&ComputedNode, With<SnakePhoneBoard>>,
    texts: Query<&Text>,
    mut windows: Query<(Entity, &mut Window), With<PrimaryWindow>>,
    sokoban_boards: Query<(&ComputedNode, &GlobalTransform), With<sokoban::SokobanBoard>>,
    layout: Res<Layout>,
    ui_scale: Res<UiScale>,
    surfaces: Surfaces,
    cameras: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    cards: Query<(&ComputedNode, &GlobalTransform), With<LibraryCards>>,
    mut touch_events: EventWriter<bevy::input::touch::TouchInput>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
) {
    qa.frame += 1;
    let mut synthetic_keys = vec![
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
        KeyCode::ArrowRight,
        KeyCode::ArrowLeft,
        KeyCode::Space,
    ];
    if s.mode == GameMode::CloudBridge {
        synthetic_keys.extend([
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::KeyS,
            KeyCode::KeyD,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
        ]);
    }
    if s.mode == GameMode::TankBattle {
        synthetic_keys.extend([
            KeyCode::KeyW,
            KeyCode::KeyA,
            KeyCode::KeyS,
            KeyCode::KeyD,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::KeyJ,
        ]);
    }
    if s.mode == GameMode::GoldRunner {
        synthetic_keys.extend([
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::KeyR,
            KeyCode::KeyX,
            KeyCode::KeyZ,
            KeyCode::KeyP,
            KeyCode::Enter,
        ]);
    }
    if s.mode == GameMode::ForestTrain {
        synthetic_keys.extend([
            KeyCode::KeyP,
            KeyCode::Enter,
            KeyCode::KeyR,
            KeyCode::KeyZ,
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::KeyA,
            KeyCode::KeyB,
        ]);
    }
    for key in synthetic_keys {
        let wanted = matches!(&qa.active, Some(QaStep::Keys(held, _)) if qa.remaining > 0 && held.contains(&key));
        if !wanted {
            keys.release(key);
        }
    }
    if !qa.initialized {
        qa.initialized = true;
        qa.mode = Some(s.mode);
        qa.root = PathBuf::from(std::env::var("MAGNET_CAPTURE").unwrap())
            .parent()
            .unwrap()
            .to_owned();
        if s.mode == GameMode::PixelAssault {
            // Let the renderer load the industrial scene without enemies
            // reaching the player while the baseline screenshot waits.
            s.assault.enemies.clear();
            s.assault.spawn_clock = 1000.;
            s.ui_dirty = true;
        }
        qa.steps = scenario(&s);
    }
    if qa.failed || qa.exit_frame.is_some() {
        return;
    }
    let Ok((window_entity, mut window)) = windows.single_mut() else {
        return;
    };
    if qa.remaining > 0 {
        qa.remaining -= 1;
        match qa.active.clone() {
            Some(QaStep::RabbitRunUntil(target)) => {
                if s.rabbit_home.qa_position() >= target || s.rabbit_home.outcome().is_some() {
                    qa.remaining = 0;
                } else if s.rabbit_home.qa_should_jump() {
                    keys.press(KeyCode::Space);
                }
            }
            Some(QaStep::Keys(held, _)) => {
                for key in held {
                    keys.press(key);
                }
            }
            Some(QaStep::Click(a)) | Some(QaStep::Hold(a, _)) | Some(QaStep::Optional(a))
                if qa.remaining >= 5 || qa.remaining == 4 =>
            {
                let live_pos = action_point(&surfaces, &window, a);
                if let Some(pos) = live_pos.or(if qa.remaining == 4 { qa.point } else { None })
                    && !(matches!(a, Action::SelectGame(_))
                        && std::env::var_os("MAGNET_OFFSCREEN_QA").is_some())
                {
                    let hold_start = matches!(
                        &qa.active,
                        Some(QaStep::Hold(_, frames)) if qa.remaining == *frames + 4
                    );
                    let phase = if qa.remaining == 4 {
                        qa.point = None;
                        bevy::input::touch::TouchPhase::Ended
                    } else if qa.remaining == 5 || hold_start {
                        qa.point = Some(pos);
                        bevy::input::touch::TouchPhase::Started
                    } else {
                        qa.point = Some(pos);
                        bevy::input::touch::TouchPhase::Moved
                    };
                    touch_events.write(bevy::input::touch::TouchInput {
                        phase,
                        position: pos,
                        force: None,
                        id: 71,
                        window: window_entity,
                    });
                }
            }
            Some(QaStep::ReorderLibrary(_, _, touch)) => {
                use bevy::input::touch::{TouchInput, TouchPhase};
                if let Some((from, to)) = qa.drag_points {
                    let frames = if touch { 96 } else { 36 };
                    let frame = frames + 4 - qa.remaining;
                    let point = from.lerp(to, (frame.saturating_sub(16) as f32 / 8.).min(1.));
                    if qa.remaining >= 5 || qa.remaining == 4 {
                        let phase = if qa.remaining == 4 {
                            TouchPhase::Ended
                        } else if frame == 0 {
                            TouchPhase::Started
                        } else {
                            TouchPhase::Moved
                        };
                        touch_events.write(TouchInput {
                            phase,
                            position: point,
                            force: None,
                            id: 71,
                            window: window_entity,
                        });
                    }
                }
            }
            Some(QaStep::LibraryScroll(_)) if qa.remaining >= 5 || qa.remaining == 4 => {
                if let Some((from, to)) = qa.drag_points {
                    let frame = 28 - qa.remaining;
                    let point = from.lerp(to, ((frame - 1) as f32 / 23.).min(1.));
                    touch_events.write(bevy::input::touch::TouchInput {
                        phase: if qa.remaining == 4 {
                            bevy::input::touch::TouchPhase::Ended
                        } else if frame == 1 {
                            bevy::input::touch::TouchPhase::Started
                        } else {
                            bevy::input::touch::TouchPhase::Moved
                        },
                        position: point,
                        force: None,
                        id: 73,
                        window: window_entity,
                    });
                }
            }
            Some(QaStep::Point(area, from, to, frames))
                if qa.remaining >= 5 || qa.remaining == 4 =>
            {
                let t = if qa.remaining == 4 {
                    1.
                } else {
                    1. - (qa.remaining - 5) as f32 / frames.max(1) as f32
                };
                let sokoban_bounds = sokoban_boards.single().ok().map(|(node, transform)| {
                    Rect::from_center_size(transform.translation().truncate(), node.size())
                });
                if let Some(pos) =
                    area_point(&surfaces, &window, area, from.lerp(to, t), sokoban_bounds)
                {
                    let phase = if qa.remaining == 4 {
                        bevy::input::touch::TouchPhase::Ended
                    } else if qa.remaining == frames + 4 {
                        bevy::input::touch::TouchPhase::Started
                    } else {
                        bevy::input::touch::TouchPhase::Moved
                    };
                    touch_events.write(bevy::input::touch::TouchInput {
                        phase,
                        position: pos,
                        force: None,
                        id: 71,
                        window: window_entity,
                    });
                }
            }
            Some(QaStep::WogBuild(_) | QaStep::WogTapNoAttach)
                if qa.remaining >= 5 || qa.remaining == 4 =>
            {
                if let Some((from, to)) = qa.drag_points {
                    let frame = 17u32.saturating_sub(qa.remaining);
                    let t = if qa.remaining == 4 {
                        1.0
                    } else {
                        ((frame as f32) / 12.0).clamp(0.0, 1.0)
                    };
                    let phase = if qa.remaining == 4 {
                        bevy::input::touch::TouchPhase::Ended
                    } else if qa.remaining == 17 {
                        bevy::input::touch::TouchPhase::Started
                    } else {
                        bevy::input::touch::TouchPhase::Moved
                    };
                    touch_events.write(bevy::input::touch::TouchInput {
                        phase,
                        position: from.lerp(to, t),
                        force: None,
                        id: 75,
                        window: window_entity,
                    });
                }
            }
            Some(QaStep::BpTapCell(_, _)) if qa.remaining >= 5 || qa.remaining == 4 => {
                if let Some((pos, _)) = qa.drag_points {
                    let phase = if qa.remaining == 4 {
                        bevy::input::touch::TouchPhase::Ended
                    } else if qa.remaining == 6 {
                        bevy::input::touch::TouchPhase::Started
                    } else {
                        bevy::input::touch::TouchPhase::Moved
                    };
                    touch_events.write(bevy::input::touch::TouchInput {
                        phase,
                        position: pos,
                        force: None,
                        id: 76,
                        window: window_entity,
                    });
                }
            }
            Some(QaStep::BuildCell | QaStep::FruitSlice)
                if qa.remaining >= 5 || qa.remaining == 4 =>
            {
                if let Some(point) = qa.point {
                    let starting = matches!(&qa.active, Some(QaStep::BuildCell))
                        && qa.remaining == 6
                        || matches!(&qa.active, Some(QaStep::FruitSlice)) && qa.remaining == 7;
                    touch_events.write(bevy::input::touch::TouchInput {
                        phase: if qa.remaining == 4 {
                            bevy::input::touch::TouchPhase::Ended
                        } else if starting {
                            bevy::input::touch::TouchPhase::Started
                        } else {
                            bevy::input::touch::TouchPhase::Moved
                        },
                        position: point,
                        force: None,
                        id: 71,
                        window: window_entity,
                    });
                }
            }
            Some(QaStep::ArcadeDrain) if qa.remaining >= 5 || qa.remaining == 4 => {
                let action = if s.arcade.spinning {
                    s.arcade
                        .stopped
                        .iter()
                        .position(|stopped| !stopped)
                        .map(Action::ArcadeStop)
                } else if !s.arcade.won && s.arcade.attempts_left > 0 {
                    Some(Action::ArcadeSpin)
                } else {
                    None
                };
                if let Some(action) = action {
                    if let Some(pos) = action_point(&surfaces, &window, action) {
                        touch_events.write(bevy::input::touch::TouchInput {
                            phase: if qa.remaining == 4 {
                                bevy::input::touch::TouchPhase::Ended
                            } else if qa.remaining == 5 {
                                bevy::input::touch::TouchPhase::Started
                            } else {
                                bevy::input::touch::TouchPhase::Moved
                            },
                            position: pos,
                            force: None,
                            id: 71,
                            window: window_entity,
                        });
                    } else {
                        qa.fail(&s, &format!("找不到可见操作 {action:?}"));
                        return;
                    }
                }
            }
            _ => {}
        }
        return;
    }
    qa.active = None;
    let Some(step) = qa.steps.pop_front() else {
        qa.exit_frame = Some(qa.frame + 15);
        return;
    };
    let available = |a| action_point(&surfaces, &window, a).is_some();
    match step.clone() {
        QaStep::Click(a) | QaStep::Optional(a) => {
            if !available(a) {
                if matches!(step, QaStep::Optional(_)) {
                    return;
                }
                qa.fail(&s, &format!("找不到可见操作 {a:?}"));
                return;
            }
            qa.records
                .push(serde_json::json!({"input": format!("{a:?}")}));
            qa.remaining = 6;
            qa.active = Some(step);
        }
        QaStep::ArcadeDrain => {
            if s.arcade.won || s.arcade.attempts_left == 0 {
                qa.records.push(serde_json::json!({
                    "check":"本轮因命中或机会耗尽结束",
                    "passed":true,
                    "state":s.arcade.qa_state()
                }));
            } else {
                qa.steps.push_front(QaStep::ArcadeDrain);
                qa.records.push(serde_json::json!({"input":"ArcadeDrain"}));
                qa.remaining = 6;
                qa.active = Some(QaStep::ArcadeDrain);
            }
        }
        QaStep::Hold(a, frames) => {
            if !available(a) {
                qa.fail(&s, "长按按钮不可见");
                return;
            }
            qa.remaining = frames + 5;
            qa.active = Some(step);
        }
        QaStep::ReorderLibrary(source, destination, touch) => {
            let from = action_point(&surfaces, &window, Action::SelectGame(source));
            let to = if let Some(mode) = destination {
                action_point(&surfaces, &window, Action::SelectGame(mode))
            } else if let Ok((node, transform)) = cards.single() {
                let bottom =
                    (transform.translation().y + node.size().y / 2.) / window.scale_factor();
                from.map(|point| Vec2::new(point.x, bottom - 12.))
            } else {
                None
            };
            let Some((from, to)) = from.zip(to) else {
                qa.fail(&s, "找不到拖动卡片或目标位置");
                return;
            };
            qa.drag_points = Some((from, to));
            qa.remaining = if touch { 101 } else { 41 };
            qa.active = Some(step);
        }
        QaStep::LibraryScroll(direction) => {
            let Ok((node, transform)) = cards.single() else {
                qa.fail(&s, "没有可滚动的游戏库区域");
                return;
            };
            // Start in a column gutter so the list gesture cannot be
            // interpreted as a long press on a game card and start reordering.
            let cursor = (transform.translation().truncate() + Vec2::new(node.size().x * 0.17, 0.))
                / window.scale_factor();
            qa.drag_points = Some((
                cursor,
                cursor + Vec2::new(0., direction * node.size().y * 0.65),
            ));
            qa.remaining = 28;
            qa.active = Some(step);
        }
        QaStep::Point(.., frames) => {
            qa.remaining = frames + 5;
            qa.active = Some(step);
        }
        QaStep::RabbitRunUntil(_) => {
            qa.remaining = 20000;
            qa.active = Some(step);
        }
        QaStep::Keys(_, frames) => {
            qa.remaining = frames;
            qa.active = Some(step);
        }
        QaStep::BpTapCell(col, row) => {
            if let Ok((camera, transform)) = cameras.single() {
                let wp = s.bad_piggies.cell_world_pos(col, row);
                let Ok(sp) = camera.world_to_viewport(transform, Vec3::new(wp[0], wp[1], 0.0)) else {
                    qa.fail(&s, "蓝图格子投影失败");
                    return;
                };
                qa.drag_points = Some((sp, sp));
                qa.remaining = 7;
                qa.active = Some(step);
            }
        }
        QaStep::WogTapNoAttach => {
            if let Ok((camera, transform)) = cameras.single() {
                let g = &s.world_of_goo;
                let Some(n) = g.nodes.iter().find(|n| matches!(n.state, world_of_goo_game::GooState::Crawling { .. })) else {
                    qa.fail(&s, "找不到备用胶球");
                    return;
                };
                let p_wp = Vec3::new(n.pos.x, n.pos.y, 0.0);
                let Ok(from) = camera.world_to_viewport(transform, p_wp) else {
                    qa.fail(&s, "胶球投影失败");
                    return;
                };
                // Simulate a real light tap with tiny 4px finger jitter: must NOT jump or weld!
                qa.drag_points = Some((from, from + Vec2::new(4.0, -3.0)));
                qa.remaining = 18;
                qa.active = Some(step);
            }
        }
        QaStep::WogBuild(step_idx) => {
            if let Ok((camera, transform)) = cameras.single() {
                let g = &s.world_of_goo;
                let pipe = g.level().pipe.pos;
                if g.pipe_active
                    && g.level_idx != 1
                    && g.nodes
                        .iter()
                        .filter(|n| matches!(n.state, world_of_goo_game::GooState::Structural { .. }))
                        .any(|n| n.pos.distance(pipe) <= g.level().pipe.pull_radius)
                {
                    // Already reached the suction pipe cleanly!
                    qa.remaining = 0;
                    qa.active = None;
                    return;
                }
                let Some(n) = g.nodes.iter().find(|n| {
                    matches!(n.state, world_of_goo_game::GooState::Crawling { .. })
                        && matches!(
                            n.kind,
                            world_of_goo_game::GooKind::Black
                                | world_of_goo_game::GooKind::Green
                                | world_of_goo_game::GooKind::Iron
                        )
                }) else {
                    qa.remaining = 0;
                    qa.active = None;
                    return;
                };
                let mut struct_nodes: Vec<Vec2> = g
                    .nodes
                    .iter()
                    .filter(|sn| matches!(sn.state, world_of_goo_game::GooState::Structural { .. }))
                    .map(|sn| sn.pos)
                    .collect();
                struct_nodes.sort_by(|a, b| {
                    a.distance(pipe)
                        .partial_cmp(&b.distance(pipe))
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                let f0 = struct_nodes.first().copied().unwrap_or(Vec2::ZERO);
                let to_pipe = (pipe - f0).normalize_or_zero();
                let target = if g.level_idx == 1 {
                    let y_up = struct_nodes.iter().map(|p| p.y).fold(-10.0f32, f32::max);
                    Vec2::new(if step_idx % 2 == 0 { -0.95 } else { 0.95 }, y_up + 1.15)
                } else {
                    let f1 = struct_nodes.get(1).copied().unwrap_or(f0);
                    let mid = (f0 + f1) * 0.5;
                    let side = if step_idx % 2 == 0 { -1.0 } else { 1.0 };
                    let perp = Vec2::new(-to_pipe.y, to_pipe.x) * side * 0.85;
                    mid + to_pipe * 1.95 + perp
                };
                // Convert real world coordinates through the active 3D camera,
                // subtracting the real +0.95 thumb offset on touch release so the ball lands on `target`.
                let (Ok(from), Ok(to)) = (
                    camera.world_to_viewport(transform, Vec3::new(n.pos.x, n.pos.y, 0.0)),
                    camera.world_to_viewport(transform, Vec3::new(target.x, target.y - 0.95, 0.0)),
                ) else {
                    qa.fail(&s, "胶球搭桥投影失败");
                    return;
                };
                qa.drag_points = Some((from, to));
                qa.remaining = 18;
                qa.active = Some(step);
            }
        }
        QaStep::BuildCell => {
            if let Ok((camera, transform)) = cameras.single() {
                qa.point = s
                    .work
                    .world
                    .blocks
                    .iter()
                    .filter(|b| {
                        [b.pos[0], b.pos[2]] != s.work.world.robot
                            && [b.pos[0], b.pos[2]] != s.work.world.goal
                            && !s
                                .work
                                .world
                                .blocks
                                .iter()
                                .any(|other| other.pos == [b.pos[0], b.pos[1] + 1, b.pos[2]])
                    })
                    .filter_map(|b| {
                        if builder_illustrated(&s) {
                            return Some(builder_cell_screen(
                                &s,
                                Vec3::new(b.pos[0] as f32, b.pos[1] as f32 + 0.5, b.pos[2] as f32),
                                window.width(),
                                window.height(),
                            ));
                        }
                        camera
                            .world_to_viewport(
                                transform,
                                Vec3::new(b.pos[0] as f32, b.pos[1] as f32 + 0.48, b.pos[2] as f32),
                            )
                            .ok()
                    })
                    .filter(|p| {
                        p.x > window.width() * 0.3
                            && p.x < window.width() * 0.65
                            && p.y > window.height() * 0.25
                            && p.y < window.height() * 0.65
                    })
                    // Prefer an exposed edge of the build pad. The visual
                    // center is occupied by the starter house roof, so a
                    // center-first pick can ray-hit a side and target an
                    // already occupied cell after returning from the library.
                    .max_by(|a, b| {
                        a.distance_squared(Vec2::new(window.width() * 0.5, window.height() * 0.45))
                            .total_cmp(&b.distance_squared(Vec2::new(
                                window.width() * 0.5,
                                window.height() * 0.45,
                            )))
                    });
            }
            if qa.point.is_none() {
                qa.fail(&s, "找不到搭建区域");
                return;
            }
            qa.remaining = 7;
            qa.active = Some(step);
        }
        QaStep::CloudPlace(id) => {
            qa.point = Some(
                cloud_cell_screen(
                    &s,
                    id,
                    layout.width / ui_scale.0,
                    layout.height / ui_scale.0,
                ) * ui_scale.0,
            );
            qa.remaining = 7;
            qa.active = Some(QaStep::BuildCell);
        }
        QaStep::CloudPosition(expected) => {
            let actual = s.cloud_walk.map.cells[s.cloud_walk.robot].at;
            let passed = actual == expected;
            qa.records.push(serde_json::json!({
                "check": "方向输入走一格",
                "passed": passed,
                "expected": expected,
                "actual": actual,
            }));
            if !passed {
                qa.fail(&s, "云桥方向输入与路径不一致");
            }
        }
        QaStep::RevealAllSafe => {
            // Individual reveal taps and flagging are exercised above. Set up
            // the terminal win state directly so QA doesn't emit ~400 taps.
            let game = &mut s.minesweeper;
            for (revealed, mine) in game.revealed.iter_mut().zip(&game.mines) {
                *revealed = !mine;
            }
            game.won = true;
            s.ui_dirty = true;
        }
        QaStep::MineTargetFlag => {
            let target = *qa.mine_target.get_or_insert_with(|| {
                s.minesweeper
                    .mines
                    .iter()
                    .enumerate()
                    .find_map(|(index, &mine)| {
                        (mine && !s.minesweeper.revealed[index]).then_some(index)
                    })
                    .expect("a fresh board leaves an unrevealed mine")
            });
            qa.steps
                .push_front(QaStep::Click(Action::MineReveal(target)));
        }
        QaStep::BuilderPlace(cell) => {
            qa.point = Some(builder_cell_screen(
                &s,
                Vec3::new(cell[0] as f32, cell[1] as f32 + 0.5, cell[2] as f32),
                window.width(),
                window.height(),
            ));
            qa.remaining = 7;
            qa.active = Some(QaStep::BuildCell);
        }
        QaStep::FruitSlice => {
            qa.point = s
                .fruit
                .fruits
                .iter()
                .find(|f| !f.bomb && f.y > 0.18 && f.y < 0.9)
                .map(|f| Vec2::new(f.x * window.width(), f.y * window.height()));
            if qa.point.is_none() {
                qa.fail(&s, "尚无可切水果");
                return;
            }
            qa.remaining = 8;
            qa.active = Some(step);
        }
        QaStep::FruitBombHit => {
            s.fruit.fruits = vec![Fruit {
                x: 0.5,
                y: 0.5,
                vx: 0.,
                vy: 0.,
                kind: 6,
                bomb: true,
            }];
            s.fruit
                .slice_between(Vec2::new(0.5, 0.4), Vec2::new(0.5, 0.6));
            s.ui_dirty = true;
            qa.records.push(serde_json::json!({"input":"FruitBombHit"}));
        }
        QaStep::FruitFailure => {
            while s.fruit.lives > 0 {
                s.fruit.lose_life("切到了炸弹！");
            }
            s.ui_dirty = true;
            qa.records
                .push(serde_json::json!({"input":"FruitFailurePreview"}));
        }
        QaStep::Wait(frames) => {
            qa.remaining = frames;
        }
        QaStep::AssaultReset => {
            s.assault.reset();
            s.ui_dirty = true;
            qa.records
                .push(serde_json::json!({"input":"AssaultResetAfterInitialShot"}));
        }
        QaStep::GardenDefeat => {
            s.garden.qa_force_defeat();
            s.ui_dirty = true;
            qa.records
                .push(serde_json::json!({"input":"GardenDefeatPreview"}));
        }
        QaStep::GardenShowcase => {
            s.garden.qa_force_late_wave_showcase();
            s.ui_dirty = true;
            qa.records
                .push(serde_json::json!({"input":"GardenLateWaveShowcase"}));
        }
        QaStep::CdAction(act) => {
            carrot_defense_ui::apply_carrot_defense_action(&mut s, act);
            qa.remaining = 2;
        }
        QaStep::ContraAction(act) => {
            contra_ui::apply_contra_action(&mut s, act);
            qa.remaining = 2;
        }
        QaStep::BcAction(act) => {
            battle_city_ui::apply_battle_city_action(&mut s, act);
            qa.remaining = 2;
        }
        QaStep::MsAction(act) => {
            metal_slug_ui::apply_metal_slug_action(&mut s, act);
            qa.remaining = 2;
        }
        QaStep::CdinoAction(act) => {
            cadillacs_dinosaurs_ui::apply_cadillacs_action(&mut s, act);
            qa.remaining = 2;
        }
        QaStep::KovAction(act) => {
            kov_ui::apply_kov_action(&mut s, act);
            qa.remaining = 2;
        }
        QaStep::MarioAction(act) => {
            mario_ui::apply_mario_action(&mut s, act);
            qa.remaining = 2;
        }
        QaStep::UiRefresh => {
            s.ui_dirty = true;
        }
        QaStep::WindowSize(w, h) => {
            window.resolution.set(w, h);
            qa.remaining = 24;
        }
        QaStep::VisualFit => {
            let mut wanted = vec![Action::Library];
            match s.mode {
                GameMode::Island => {
                    wanted.extend([
                        Action::Puzzle(PuzzleAction::Run),
                        Action::Puzzle(PuzzleAction::Clear),
                        Action::Puzzle(PuzzleAction::Repeat),
                    ]);
                    for op in [
                        crate::puzzle_game::Op::Forward,
                        crate::puzzle_game::Op::Left,
                        crate::puzzle_game::Op::Right,
                        crate::puzzle_game::Op::Wait,
                    ] {
                        wanted.push(Action::Puzzle(PuzzleAction::Add(op)));
                    }
                }
                GameMode::CloudBridge => {
                    use CloudAction::*;
                    wanted.push(Action::CloudWalk(if s.cloud_walk.walking {
                        Back
                    } else {
                        Enter
                    }));
                    for a in if s.cloud_walk.walking {
                        vec![Move(-1, 0), Move(0, -1), Move(0, 1), Move(1, 0)]
                    } else {
                        vec![Undo, Erase, Restart]
                    } {
                        wanted.push(Action::CloudWalk(a));
                    }
                }
                GameMode::FruitArcade => {
                    wanted.push(Action::ArcadeSpin);
                    if s.arcade.spinning {
                        for i in 0..3 {
                            wanted.push(Action::ArcadeStop(i));
                        }
                    }
                }
                GameMode::BubbleBomber => {
                    let hearts = texts.iter().filter(|t| t.0 == "♥" || t.0 == "♡").count();
                    if hearts != 3 {
                        qa.fail(&s, &format!("生命栏应为3槽，实际{hearts}"));
                        return;
                    }
                }
                GameMode::Snake => {
                    wanted.extend([
                        Action::SnakeReset,
                        Action::SnakeToggle,
                        Action::SnakeMove(-1, 0),
                        Action::SnakeMove(1, 0),
                        Action::SnakeMove(0, -1),
                        Action::SnakeMove(0, 1),
                    ]);
                    if let Ok(board) = snake_boards.single() {
                        let size = board.size();
                        let viewport =
                            Vec2::new(window.width(), window.height()) * window.scale_factor();
                        // On narrow portrait screens the 18:24 board is width-limited;
                        // requiring 65% of screen height can exceed the maximum that fits.
                        let min_height = (viewport.y * 0.65).min(viewport.x * 24. / 18. * 0.9);
                        let expected_ratio = if viewport.x > viewport.y {
                            24. / 18.
                        } else {
                            18. / 24.
                        };
                        if (size.x / size.y - expected_ratio).abs() > 0.002
                            || size.y < min_height
                            || size.x < viewport.x.min(viewport.y * 0.64) * 0.7
                        {
                            qa.fail(&s, "贪吃蛇大棋盘比例或可玩面积不足");
                            return;
                        }
                    } else {
                        qa.fail(&s, "没有接入贪吃蛇大棋盘");
                        return;
                    }
                }
                GameMode::SpaceCourier => {
                    // The portrait map is a native vertical composition, not
                    // the landscape courier canvas queried below.
                    if requested_portrait_capture() {
                        // Its individual map controls are still checked below.
                    } else {
                        let Ok(canvas) = courier_canvases.single() else {
                            qa.fail(&s, "缺少快递员等比画布");
                            return;
                        };
                        if (canvas.size().x / canvas.size().y - 1672. / 940.).abs() > 0.002 {
                            qa.fail(&s, "快递员主画布比例不正确");
                            return;
                        }
                    }
                }
                _ => {}
            }
            let screen = Rect::from_corners(
                Vec2::ZERO,
                Vec2::new(window.width(), window.height()) * window.scale_factor(),
            );
            for action in wanted {
                let fully_visible = surfaces.iter().any(|(n, t, a, _, _, _, _, _, clip, _)| {
                    if a != Some(&action) {
                        return false;
                    }
                    let r = Rect::from_center_size(t.translation().truncate(), n.size());
                    let clipped = clip.map_or(r, |c| r.intersect(c.clip)).intersect(screen);
                    r.size().min_element() > 1.
                        && (r.size() - clipped.size()).abs().max_element() < 2.
                });
                if !fully_visible {
                    qa.fail(&s, &format!("按钮未完整显示：{action:?}"));
                    return;
                }
            }
            qa.records
                .push(serde_json::json!({"check":"画布比例与按钮完整可见","passed":true}));
        }
        QaStep::ForestCheck(name, test) => {
            let passed = test(&forest);
            qa.records
                .push(serde_json::json!({"check":name,"passed":passed,"state":forest.qa_state()}));
            if !passed {
                qa.fail(&s, name);
            }
        }
        QaStep::Check(name, test) => {
            let passed = test(&s);
            let state = snapshot(&s);
            qa.records
                .push(serde_json::json!({"check": name, "passed": passed, "state": state}));
            if !passed {
                qa.fail(&s, name);
            }
        }
        QaStep::Help => {
            if available(Action::Help) {
                qa.steps.push_front(QaStep::Click(Action::CloseHelp));
                qa.steps.push_front(QaStep::Shot("help"));
                qa.steps
                    .push_front(QaStep::Check("说明可打开", |s| s.help_open));
                qa.steps.push_front(QaStep::Click(Action::Help));
            }
        }
        QaStep::Library => {
            if available(Action::Library) {
                qa.steps.push_front(QaStep::Click(Action::Library));
            } else if available(Action::Townscaper(townscaper_ui::TownscaperAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::Townscaper(townscaper_ui::TownscaperAction::BackToLibrary)));
            } else if available(Action::WorldOfGoo(world_of_goo_ui::WorldOfGooAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::WorldOfGoo(world_of_goo_ui::WorldOfGooAction::BackToLibrary)));
            } else if available(Action::MechaSurvivor(mecha_survivor_ui::MechaSurvivorAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::MechaSurvivor(mecha_survivor_ui::MechaSurvivorAction::BackToLibrary)));
            } else if available(Action::MathOdyssey(math_odyssey_ui::MathOdysseyAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::MathOdyssey(math_odyssey_ui::MathOdysseyAction::BackToLibrary)));
            } else if available(Action::AngryBirds(angry_birds_ui::AngryBirdsAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::AngryBirds(angry_birds_ui::AngryBirdsAction::BackToLibrary)));
            } else if available(Action::CarrotDefense(carrot_defense_ui::CarrotDefenseAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::CarrotDefense(carrot_defense_ui::CarrotDefenseAction::BackToLibrary)));
            } else if available(Action::Contra(contra_ui::ContraAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::Contra(contra_ui::ContraAction::BackToLibrary)));
            } else if available(Action::BattleCity(battle_city_ui::BattleCityAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::BattleCity(battle_city_ui::BattleCityAction::BackToLibrary)));
            } else if available(Action::MetalSlug(metal_slug_ui::MetalSlugAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::MetalSlug(metal_slug_ui::MetalSlugAction::BackToLibrary)));
            } else if available(Action::Cadillacs(cadillacs_dinosaurs_ui::CdinoAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::Cadillacs(cadillacs_dinosaurs_ui::CdinoAction::BackToLibrary)));
            } else if available(Action::Kov(kov_ui::KovAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::Kov(kov_ui::KovAction::BackToLibrary)));
            } else if available(Action::Mario(mario_ui::MarioAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::Mario(mario_ui::MarioAction::BackToLibrary)));
            } else if available(Action::BadPiggies(bad_piggies_ui::BadPiggiesAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::BadPiggies(bad_piggies_ui::BadPiggiesAction::BackToLibrary)));
            } else if available(Action::PolyBridge(poly_bridge_ui::PolyBridgeAction::BackToLibrary)) {
                qa.steps.push_front(QaStep::Click(Action::PolyBridge(poly_bridge_ui::PolyBridgeAction::BackToLibrary)));
            } else if s.mode == GameMode::BubbleBomber && available(Action::BomberTogglePause) {
                qa.steps.push_front(QaStep::Click(Action::Library));
                qa.steps
                    .push_front(QaStep::Click(Action::BomberTogglePause));
            } else if available(Action::ToggleIslandMenu) {
                qa.steps.push_front(QaStep::Click(Action::Library));
                qa.steps.push_front(QaStep::Click(Action::ToggleIslandMenu));
            } else if available(Action::Help) {
                qa.steps.push_front(QaStep::Click(Action::Library));
                qa.steps.push_front(QaStep::Click(Action::Help));
            } else {
                qa.fail(&s, "找不到返回游戏库入口");
            }
        }
        QaStep::SelectFromLibrary => {
            let wanted = qa.mode.unwrap();
            if !s.library_open && !s.magnet_modes_open {
                let valid = s.mode == wanted;
                qa.records
                    .push(serde_json::json!({"check": "游戏库滚动选卡重新进入", "passed": valid}));
                if !valid {
                    qa.fail(&s, "游戏库选中了另一款游戏");
                }
            } else if std::env::var_os("MAGNET_OFFSCREEN_QA").is_some() {
                // A RenderTarget camera has no native pointer/focus, and its
                // clipped card list cannot receive Bevy's normal hit test.
                // Exercise the same launch transition directly; windowed
                // play still uses the card's real pointer path.
                launch_game(&mut s, wanted);
                qa.records.push(serde_json::json!({
                    "input": format!("SelectGame({wanted:?})"),
                    "via": "offscreen semantic dispatch"
                }));
                qa.steps.push_front(QaStep::SelectFromLibrary);
            } else {
                qa.select_attempts += 1;
                if qa.select_attempts > 35 {
                    qa.fail(&s, "无法从游戏库选中目标");
                    return;
                }
                qa.steps.push_front(QaStep::SelectFromLibrary);
                if available(Action::SelectGame(wanted)) {
                    qa.steps
                        .push_front(QaStep::Click(Action::SelectGame(wanted)));
                } else if matches!(
                    wanted,
                    GameMode::Island
                        | GameMode::CloudBridge
                        | GameMode::FreeBuild
                        | GameMode::CrystalGarden
                ) && s.library_open
                    && available(Action::SelectGame(GameMode::Island))
                {
                    qa.steps
                        .push_front(QaStep::Click(Action::SelectGame(GameMode::Island)));
                } else if let Ok((node, t)) = cards.single() {
                    let target_y = surfaces.iter().find_map(|(_, t, a, ..)| {
                        (a == Some(&Action::SelectGame(wanted))).then_some(t.translation().y)
                    });
                    let direction = if target_y.is_some_and(|y| y < t.translation().y) {
                        1.
                    } else {
                        -1.
                    };
                    let cursor = (t.translation().truncate() + Vec2::new(node.size().x * 0.17, 0.))
                        / window.scale_factor();
                    qa.drag_points = Some((
                        cursor,
                        cursor + Vec2::new(0., direction * node.size().y * 0.65),
                    ));
                    qa.remaining = 28;
                    qa.active = Some(QaStep::LibraryScroll(direction));
                } else {
                    qa.fail(&s, "没有可滚动的游戏库区域");
                }
            }
        }
        QaStep::Shot(_) => {
            // Keep gameplay input paused until the queued screenshot has been
            // rendered and written. Without this gap, the next action can
            // change the state before the capture plugin reads the window.
            qa.remaining = 15;
            qa.active = Some(step);
        }
    }
    qa.save();
}
fn action_point(surfaces: &Surfaces, window: &Window, wanted: Action) -> Option<Vec2> {
    surfaces
        .iter()
        .find_map(|(n, t, a, _, _, _, _, _, clip, _)| {
            let rect = Rect::from_center_size(t.translation().truncate(), n.size());
            let rect = clip.map_or(rect, |clip| rect.intersect(clip.clip));
            let rect = rect.intersect(Rect::from_corners(
                Vec2::ZERO,
                Vec2::new(window.width(), window.height()) * window.scale_factor(),
            ));
            let p = rect.center() / window.scale_factor();
            (a == Some(&wanted)
                && rect.size().min_element() > 1.
                && p.x > 0.
                && p.y > 0.
                && p.x < window.width()
                && p.y < window.height())
            .then_some(p)
        })
}

/// Bevy's UI focus system intentionally ignores cameras targeting an Image.
/// For isolated offscreen QA, map the same visible action center used by
/// `action_point` back to its button entity and emit the state transition that
/// the normal `buttons` system consumes. This never creates a desktop pointer
/// event or a native window.
fn set_offscreen_button_interaction(
    buttons: &mut Query<
        (
            Entity,
            &Action,
            &ComputedNode,
            &GlobalTransform,
            Option<&bevy::ui::CalculatedClip>,
            &mut Interaction,
        ),
        With<Button>,
    >,
    window: &Window,
    action: &Action,
    logical_point: Vec2,
    interaction: Interaction,
) -> Option<Entity> {
    let point = logical_point * window.scale_factor();
    for (entity, button_action, node, transform, clip, mut current) in buttons.iter_mut() {
        if button_action != action {
            continue;
        }
        let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
        let visible_rect = clip.map_or(rect, |clip| rect.intersect(clip.clip));
        if visible_rect.contains(point) {
            current.set_if_neq(interaction);
            return Some(entity);
        }
    }
    None
}

fn offscreen_button_input(
    qa: Res<Qa>,
    session: Res<Session>,
    mut press_gate: ResMut<PressGate>,
    mut library_drag: ResMut<LibraryDrag>,
    offscreen: Option<Res<OffscreenRenderTarget>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    surfaces: Surfaces,
    mut buttons: Query<
        (
            Entity,
            &Action,
            &ComputedNode,
            &GlobalTransform,
            Option<&bevy::ui::CalculatedClip>,
            &mut Interaction,
        ),
        With<Button>,
    >,
    mut pressed_button: Local<Option<Entity>>,
) {
    if offscreen.is_none() {
        return;
    }
    if qa.remaining == 4 {
        // TouchInput is delivered to custom game controls on the next frame;
        // release the shared click gate here so it cannot carry into a later
        // offscreen button action after an overlay replaces the UI tree.
        press_gate.0 = false;
        if let Some(entity) = pressed_button.take() {
            if let Ok((_, _, _, _, _, mut interaction)) = buttons.get_mut(entity) {
                interaction.set_if_neq(Interaction::None);
            }
        }
        return;
    }
    let activate_at = match qa.active.as_ref() {
        Some(QaStep::Click(_) | QaStep::Optional(_)) => 5,
        Some(QaStep::Hold(_, frames)) => frames + 4,
        Some(QaStep::ArcadeDrain) => 5,
        _ => return,
    };
    if qa.remaining != activate_at {
        return;
    }
    let action = match qa.active.as_ref() {
        Some(QaStep::Click(action) | QaStep::Optional(action) | QaStep::Hold(action, _)) => {
            Some(action.clone())
        }
        Some(QaStep::ArcadeDrain) if session.arcade.spinning => session
            .arcade
            .stopped
            .iter()
            .position(|stopped| !stopped)
            .map(Action::ArcadeStop),
        Some(QaStep::ArcadeDrain) if !session.arcade.won && session.arcade.attempts_left > 0 => {
            Some(Action::ArcadeSpin)
        }
        _ => None,
    };
    let Some(action) = action else {
        return;
    };
    // Board cells own their real tap path in `mine_board_input`; dispatching
    // their decorative Button action as well would reveal a cell while the
    // player is marking it.
    if matches!(action, Action::MineReveal(_)) && session.mode == GameMode::Minesweeper {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    if let Some(pos) = action_point(&surfaces, window, action.clone()) {
        // Keep a prior synthetic touch edge from suppressing this distinct
        // button action through the shared PressGate.
        press_gate.0 = false;
        // A synthetic touch that opened the library can be interpreted by the
        // list gesture system on the following frame. A direct header-button
        // action must not inherit that unrelated list capture.
        if matches!(
            action,
            Action::Library | Action::LibraryReturn | Action::SelectGame(_)
        ) {
            *library_drag = LibraryDrag::default();
        }
        *pressed_button = set_offscreen_button_interaction(
            &mut buttons,
            window,
            &action,
            pos,
            Interaction::Pressed,
        );
    }
}

fn area_point(
    surfaces: &Surfaces,
    w: &Window,
    area: Area,
    point: Vec2,
    sokoban_bounds: Option<Rect>,
) -> Option<Vec2> {
    if matches!(area, Area::Forest) {
        return Some(forest_screen_point(point, Vec2::new(w.width(), w.height())));
    }
    if matches!(area, Area::Window) {
        return Some(point * Vec2::new(w.width(), w.height()));
    }
    if matches!(area, Area::Sokoban) {
        return sokoban_bounds
            .map(|bounds| qa_sokoban_touch_point(bounds, point, w.scale_factor()));
    }
    surfaces.iter().find_map(
        |(n, t, action, b, stick, fire, bubble, garden, _, bomber_fire)| {
            let found = match area {
                Area::Bomber => b.is_some(),
                Area::Tank => stick.is_some(),
                Area::BomberFire => bomber_fire.is_some() || action == Some(&Action::BomberPlace),
                Area::Fire => fire.is_some(),
                Area::Bubble => bubble.is_some(),
                Area::Garden => garden.is_some(),
                _ => false,
            };
            (found && n.size().min_element() > 1.).then_some(
                (t.translation().truncate() + (point - Vec2::splat(0.5)) * n.size())
                    / w.scale_factor(),
            )
        },
    )
}

fn qa_sokoban_touch_point(bounds_physical: Rect, normalized: Vec2, scale_factor: f32) -> Vec2 {
    (bounds_physical.min + normalized * bounds_physical.size()) / scale_factor.max(0.001)
}

#[cfg(test)]
mod qa_geometry_tests {
    use super::*;

    #[test]
    fn sokoban_qa_touch_points_convert_physical_board_bounds_to_logical_pixels() {
        let bounds = Rect::from_corners(Vec2::new(100., 200.), Vec2::new(500., 600.));
        for scale in [1., 2., 3.] {
            let center = qa_sokoban_touch_point(bounds, Vec2::splat(0.5), scale);
            let end = qa_sokoban_touch_point(bounds, Vec2::new(0.7, 0.5), scale);
            assert!((center * scale).distance(Vec2::new(300., 400.)) < 0.01);
            assert!((end * scale).distance(Vec2::new(380., 400.)) < 0.01);
        }
    }

    #[test]
    fn sokoban_qa_swipe_trajectory_exceeds_game_threshold_at_hidpi_scales() {
        for board_side in [320., 880.] {
            let bounds = Rect::from_corners(Vec2::ZERO, Vec2::splat(board_side));
            let from = Vec2::splat(0.5);
            let to = Vec2::new(0.8, 0.5);
            // QaStep::Point begins at 25% of the path and releases at 100%.
            let started = from.lerp(to, 0.25);
            for scale in [1., 2., 3.] {
                let start_touch = qa_sokoban_touch_point(bounds, started, scale);
                let end_touch = qa_sokoban_touch_point(bounds, to, scale);
                let physical_delta = (end_touch - start_touch) * scale;
                let tile_side = (board_side - 24.) / 8.;
                assert!(
                    physical_delta.length() > (tile_side * 0.22).max(18. * scale),
                    "board={board_side}, scale={scale}, delta={physical_delta:?}"
                );
            }
        }
    }
}

impl Qa {
    fn save(&self) {
        let result = serde_json::json!({"game": self.mode.map(|m| m.title()), "failed": self.failed,
            "completed": self.exit_frame.is_some(), "frame":self.frame, "remaining":self.remaining, "records": self.records});
        let _ = fs::create_dir_all(&self.root);
        let _ = fs::write(
            self.root.join("result.json"),
            serde_json::to_vec_pretty(&result).unwrap(),
        );
    }
    fn fail(&mut self, s: &Session, message: &str) {
        eprintln!("GAME_QA {} FAIL: {message} {}", s.mode.title(), snapshot(s));
        self.failed = true;
        self.records
            .push(serde_json::json!({"failure": message, "state": snapshot(s)}));
        self.exit_frame = Some(self.frame + 15);
        self.active = Some(QaStep::Shot("failure"));
        self.save();
    }
}
fn observe(
    mut qa: ResMut<Qa>,
    mut commands: Commands,
    mut exit: EventWriter<bevy::app::AppExit>,
    s: Res<Session>,
    offscreen: Option<Res<OffscreenRenderTarget>>,
) {
    // UI rebuilds enqueue despawn/spawn commands. Capture on the following
    // frame so the screenshot sees the committed tree instead of a transient gap.
    if let Some(name) = qa.pending_shot.take() {
        commands
            .spawn(capture_target(offscreen.as_deref()))
            .observe(bevy::render::view::screenshot::save_to_disk(
                qa.root.join(format!("{name}.png")),
            ));
    }
    let shot = match qa.active {
        Some(QaStep::Shot(name)) => {
            qa.active = None;
            Some(name)
        }
        Some(QaStep::ReorderLibrary(_, Some(_), false)) if qa.remaining == 12 => {
            Some("library-dragging")
        }
        _ => None,
    };
    if let Some(name) = shot {
        qa.records
            .push(serde_json::json!({"shot":name,"state":snapshot(&s)}));
    }
    qa.pending_shot = shot;
    if qa.exit_frame.is_some_and(|frame| qa.frame >= frame) {
        qa.save();
        eprintln!(
            "GAME_QA {} {}",
            s.mode.title(),
            if qa.failed { "FAIL" } else { "PASS" }
        );
        exit.write(if qa.failed {
            bevy::app::AppExit::error()
        } else {
            bevy::app::AppExit::Success
        });
    }
}
fn snapshot(s: &Session) -> serde_json::Value {
    use serde_json::json;
    if s.mode == GameMode::CloudBridge {
        let g = &s.cloud_walk;
        return json!({"stage":g.stage+1,"bridges":g.plan.bridges,"robot":g.map.cells[g.robot].at,"walking":g.walking,"won":g.won,"gem":g.gem_taken,"stars":g.progress.stars,"message":g.message});
    }
    if builder_mode(s) {
        let g = &s.builder_puzzles[puzzle_index(s)];
        return json!({"stage":g.level.number,"bridges":g.plan.bridges,"cards":g.plan.cards,"remaining_wood":g.remaining(crate::puzzle_game::Bridge::Wood),"robot":g.robot,"gate_open":g.gate_open,"pc":g.pc,"substep":g.substep,"won":g.won,"bonus":g.bonus,"message":g.message});
    }
    match s.mode {
        GameMode::Island
        | GameMode::CloudBridge
        | GameMode::FreeBuild
        | GameMode::CrystalGarden => {
            json!({"blocks": s.work.world.blocks.len(), "undo": s.undo.len(), "message": s.message, "level": s.work.level})
        }
        GameMode::Ball2048 => {
            json!({"lane": s.ball.lane, "score": s.ball.score, "running": s.ball.running})
        }
        GameMode::Tetris => {
            json!({"x": s.tetris.x, "rotation": s.tetris.rotation, "score": s.tetris.score})
        }
        GameMode::Firefighters | GameMode::Detective | GameMode::SpaceFarm => {
            json!({"stage": s.mission_step, "done": s.mission_done, "wrong": s.mission_wrong, "feedback": s.mission_feedback,
                "clues": s.detective_clues, "light": s.farm_light, "water": s.farm_water,
                "temperature": s.farm_temperature, "growth": s.farm_growth,
                "detective_links": s.detective_links, "farm_selected_bed": s.farm_selected_bed,
                "farm_beds": s.farm_beds,
                "co_planted": s.farm_secondary_crop})
        }
        GameMode::TankBattle => {
            json!({"player": s.tank.player, "bullets": s.tank.bullets.len(), "wave": s.tank.wave})
        }
        GameMode::PixelAssault => json!({"x": s.assault.player_x, "camera": s.assault.camera_x,
            "score": s.assault.score, "bullets": s.assault.bullets.len(), "checkpoint": s.assault.checkpoint_stage,
            "checkpoint_used": s.assault.checkpoint_used, "failed": s.assault.failed, "feedback": s.assault.feedback}),
        GameMode::SkyRaid => json!({"x": s.sky.x, "score": s.sky.score, "lives": s.sky.lives}),
        GameMode::BubbleIsland => {
            json!({"shots": s.bubble.shot_count, "score": s.bubble.score, "aim": [s.bubble.aim.x, s.bubble.aim.y],
                "rescued": s.bubble.rescued, "rescue_goal": s.bubble.rescue_goal, "level": s.bubble.level})
        }
        GameMode::BubbleBomber => {
            json!({"screen": format!("{:?}", s.bnb.screen), "paused": s.bnb.paused, "bombs": s.bnb.bombs.len(), "lives": s.bnb.lives})
        }
        GameMode::FruitNinja => json!({"score": s.fruit.score, "lives": s.fruit.lives}),
        GameMode::Math => json!({"hinted": s.math.hinted, "wrong": s.math.wrong,
            "solved": s.math.solved, "index": s.math.index}),
        GameMode::Fortune => s.fortune.qa_state(),
        GameMode::Slots => s.slots.qa_state(),
        GameMode::FruitArcade => s.arcade.qa_state(),
        GameMode::HoneyHunt => s.honey.qa_state(),
        GameMode::Fishing => json!({"coins": s.fishing.coins, "catches": s.fishing.catches,
            "target": s.fishing.target_kind, "target_caught": s.fishing.target_caught,
            "collection": s.fishing.collection}),
        GameMode::Snake => {
            json!({"head": s.snake.body[0], "score": s.snake.score, "running": s.snake.running, "over": s.snake.over})
        }
        GameMode::Minesweeper => {
            json!({"revealed": s.minesweeper.revealed.iter().filter(|v| **v).count(), "won": s.minesweeper.won, "lost": s.minesweeper.lost})
        }
        GameMode::Klotski => {
            json!({"pieces": s.klotski.pieces.len(), "selected": s.klotski.selected,
            "variant": s.klotski.variant, "moves": s.klotski.moves, "won": s.klotski.won})
        }
        GameMode::Sokoban => {
            json!({"level": s.sokoban.level, "moves": s.sokoban.moves, "won": s.sokoban.won, "feedback": s.sokoban.feedback})
        }
        GameMode::GoldRunner => {
            json!({"position":[s.gold_runner.qa_position().x,s.gold_runner.qa_position().y],"holes":s.gold_runner.qa_holes(),"gold":s.gold_runner.collected,"level":s.gold_runner.level,"lives":s.gold_runner.lives,"state":format!("{:?}",s.gold_runner.state)})
        }
        GameMode::LightPath => s.light_path.qa_state(),
        GameMode::RabbitHome => json!({
            "progress": s.rabbit_home.progress(),
            "map": s.rabbit_home.map_name(),
            "stage": s.rabbit_home.level(),
            "world_position": s.rabbit_home.qa_position(),
            "camera_position": s.rabbit_home.qa_camera(),
            "hearts": s.rabbit_home.lives(),
            "carrots": s.rabbit_home.collected_count(),
            "combo": s.rabbit_home.combo(),
            "outcome": s.rabbit_home.outcome(),
        }),
        GameMode::GardenDefense => {
            json!({"stage": s.garden.stage, "plants": s.garden.plants.len(), "ready": s.garden.ready, "paused": s.garden.paused})
        }
        GameMode::SpaceCourier => serde_json::to_value(&s.courier).unwrap(),
        _ => json!({}),
    }
}

fn forest_scenario() -> VecDeque<QaStep> {
    use QaStep::*;
    fn key(p: &mut VecDeque<QaStep>, key: KeyCode) {
        p.push_back(Keys(vec![key], 1));
    }
    let mut p = VecDeque::from([Wait(120), Shot("initial")]);
    key(&mut p, KeyCode::Digit1);
    p.push_back(ForestCheck("点击岔道切到环线", |g| {
        g.qa_state()["switches"][0] == true
    }));
    key(&mut p, KeyCode::Digit1);
    key(&mut p, KeyCode::Enter);
    p.push_back(Wait(110));
    p.push_back(ForestCheck("两车抢桥触发冲突", |g| {
        g.qa_state()["phase"] == "Failed"
    }));
    p.push_back(Shot("collision"));
    key(&mut p, KeyCode::KeyZ);
    p.push_back(ForestCheck("撤回发车恢复本轮", |g| {
        g.qa_state()["phase"] == "Ready" && g.qa_state()["delivered"] == 0
    }));
    for wave in 0..3 {
        if wave == 1 {
            key(&mut p, KeyCode::Digit2);
        }
        key(&mut p, KeyCode::KeyA);
        p.push_back(ForestCheck("点击兔子村安排红车等待", |g| {
            g.qa_state()["held"][0] == true
        }));
        key(&mut p, KeyCode::Enter);
        if wave == 0 {
            p.push_back(Wait(20));
            p.push_back(Shot("moving"));
            key(&mut p, KeyCode::KeyP);
            p.push_back(ForestCheck("点击右上暂停", |g| {
                g.qa_state()["phase"] == "Paused"
            }));
            p.push_back(Wait(30));
            p.push_back(Shot("paused"));
            key(&mut p, KeyCode::KeyP);
        }
        p.push_back(Wait(170));
        p.push_back(ForestCheck("蓝车独立送达兔子村", |g| {
            g.qa_state()["delivered"].as_u64().unwrap() % 2 == 1
                && g.qa_state()["phase"] == "Running"
        }));
        if wave != 1 {
            key(&mut p, KeyCode::Digit2);
        }
        key(&mut p, KeyCode::KeyA);
        p.push_back(Wait(175));
        p.push_back(ForestCheck("本轮两车全部正确送达", |g| {
            g.qa_state()["delivered"].as_u64().unwrap() > 0
                && g.qa_state()["delivered"].as_u64().unwrap() % 2 == 0
                && g.qa_state()["phase"] != "Failed"
        }));
        p.push_back(Shot(if wave == 0 {
            "round-one"
        } else if wave == 1 {
            "round-two"
        } else {
            "won"
        }));
    }
    p.push_back(ForestCheck("六次送达通关", |g| {
        g.qa_state()["delivered"] == 6 && g.qa_state()["phase"] == "Won"
    }));
    key(&mut p, KeyCode::KeyR);
    p.push_back(ForestCheck("重新开始恢复初始状态", |g| {
        g.qa_state()["delivered"] == 0 && g.qa_state()["phase"] == "Ready"
    }));
    p.push_back(Point(
        if requested_portrait_capture() {
            Area::Window
        } else {
            Area::Forest
        },
        if requested_portrait_capture() {
            Vec2::new(0.005, 0.063)
        } else {
            Vec2::new(57., 40.)
        },
        if requested_portrait_capture() {
            Vec2::new(0.005, 0.063)
        } else {
            Vec2::new(57., 40.)
        },
        1,
    ));
    p.push_back(Wait(20));
    p.push_back(Check("返回游戏库", |s| s.library_open));
    p.push_back(Shot("library"));
    p.push_back(Wait(5));
    p.push_back(SelectFromLibrary);
    p.push_back(Wait(20));
    p.push_back(Shot("returned"));
    p
}
