#[path = "tangram.rs"]
mod tangram;
use tangram::*;
#[path = "twenty_four.rs"]
mod twenty_four;
use twenty_four::*;
#[path = "forest_train.rs"]
mod forest_train;
use forest_train::*;
#[path = "gold_runner.rs"]
mod gold_runner;
use gold_runner::*;
#[path = "descent.rs"]
mod descent;
use descent::*;
#[path = "fruit_arcade.rs"]
mod fruit_arcade;
use fruit_arcade::*;
#[path = "fishing.rs"]
mod fishing;
use fishing::*;
#[path = "honey.rs"]
mod honey;
use honey::*;
#[path = "moon_festival.rs"]
mod moon_festival;
use moon_festival::*;
#[path = "slots.rs"]
mod slots;
use slots::*;
#[path = "fortune.rs"]
mod fortune;
use fortune::*;
#[path = "play_ui.rs"]
mod play_ui;
use play_ui::*;
#[path = "library.rs"]
mod library;
use library::*;
#[path = "storybook.rs"]
mod storybook;
use storybook::*;
#[path = "retro.rs"]
mod retro;
#[path = "warm_puzzle_ui.rs"]
mod warm_puzzle_ui;
#[path = "sky_raid.rs"]
mod sky_raid;
use sky_raid::*;
#[path = "sudoku_six.rs"]
mod sudoku_six;
use retro::*;
#[path = "sokoban.rs"]
mod sokoban;
use sokoban::*;
#[path = "breakout.rs"]
mod breakout;
use breakout::*;
#[path = "elements.rs"]
mod elements;
use elements::*;
#[path = "light_path.rs"]
mod light_path;
use light_path::*;
#[path = "garden_game.rs"]
mod garden_game;
use garden_game::*;
#[path = "garden_ui.rs"]
mod garden_ui;
use garden_ui::*;
#[path = "rabbit_home.rs"]
mod rabbit_home;
use rabbit_home::*;
#[path = "courier.rs"]
mod courier;
use courier::*;
#[path = "builder_redesign.rs"]
mod builder_redesign;
use builder_redesign::*;
#[path = "builder_v3_kit.rs"]
mod builder_v3_kit;
#[path = "builder_puzzle_ui.rs"]
mod builder_puzzle_ui;
use builder_puzzle_ui::*;
#[path = "cloud_walk_ui.rs"]
mod cloud_walk_ui;
use crate::puzzle_game::{Kind as PuzzleKind, Puzzle};
use cloud_walk_ui::*;
#[path = "freebuild_v2.rs"]
mod freebuild_v2;
#[path = "magcube_ui.rs"]
mod magcube_ui;
use crate::magcube_game;
#[path = "bnb_ui.rs"]
mod bnb_ui;
use crate::bnb_game;
#[path = "gatefront_ui.rs"]
mod gatefront_ui;
use crate::gatefront_game;
#[path = "poly_bridge_ui.rs"]
mod poly_bridge_ui;
use crate::poly_bridge_game;
#[path = "bad_piggies_ui.rs"]
mod bad_piggies_ui;
use crate::bad_piggies_game;
#[path = "townscaper_ui.rs"]
mod townscaper_ui;
use crate::townscaper_game;
#[path = "world_of_goo_ui.rs"]
mod world_of_goo_ui;
use crate::world_of_goo_game;
#[path = "mecha_survivor_ui.rs"]
mod mecha_survivor_ui;
use crate::mecha_survivor_game;
#[path = "math_odyssey_ui.rs"]
mod math_odyssey_ui;
use crate::math_odyssey_game;
#[path = "angry_birds_ui.rs"]
mod angry_birds_ui;
use crate::angry_birds_game;
#[path = "carrot_defense_ui.rs"]
mod carrot_defense_ui;
use crate::carrot_defense_game;
#[path = "contra_ui.rs"]
mod contra_ui;
use crate::contra_game;
#[cfg(debug_assertions)]
#[path = "qa.rs"]
mod qa;

use crate::game::{self, Instruction, Material, Runner, Save, Work};
use bevy::{
    audio::Volume,
    core_pipeline::tonemapping::Tonemapping,
    input::mouse::{MouseScrollUnit, MouseWheel},
    pbr::{DistanceFog, FogFalloff},
    prelude::*,
    render::{
        camera::{RenderTarget, ScalingMode, Viewport},
        render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages},
    },
    window::PrimaryWindow,
};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

const INK: Color = Color::srgb(0.15, 0.23, 0.25);
const MUTED: Color = Color::srgb(0.40, 0.47, 0.46);
const TEAL: Color = Color::srgb(0.12, 0.46, 0.42);
const PAPER: Color = Color::srgb(0.99, 0.98, 0.94);
const EDGE: Color = Color::srgb(0.85, 0.87, 0.80);
const NAVY: Color = Color::srgb(0.10, 0.19, 0.23);
const SLATE: Color = Color::srgb(0.17, 0.27, 0.31);
const MINT: Color = Color::srgb(0.66, 0.88, 0.73);
const SOFT: Color = Color::srgb(0.69, 0.77, 0.78);
const GARDEN_PAPER: Color = Color::srgb(0.97, 0.92, 0.77);
const GARDEN_GREEN: Color = Color::srgb(0.37, 0.53, 0.22);
const GARDEN_WOOD: Color = Color::srgb(0.35, 0.23, 0.12);
const GARDEN_WOOD_EDGE: Color = Color::srgb(0.78, 0.59, 0.31);

#[derive(Resource, Clone)]
struct OffscreenRenderTarget {
    image: Handle<Image>,
}

fn offscreen_capture_size() -> (u32, u32) {
    std::env::var("MAGNET_CAPTURE_SIZE")
        .ok()
        .and_then(|size| {
            let (width, height) = size.split_once('x')?;
            Some((width.parse().ok()?, height.parse().ok()?))
        })
        .filter(|(width, height)| *width > 0 && *height > 0)
        .unwrap_or((960, 540))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum GameMode {
    ForestTrain,
    GoldRunner,
    Descent,
    Island,
    CloudBridge,
    CrystalGarden,
    FreeBuild,
    Ball2048,
    Tetris,
    Math,
    Firefighters,
    Detective,
    SpaceFarm,
    MusicFactory,
    PixelAssault,
    MushroomRun,
    TankBattle,
    SkyRaid,
    BubbleIsland,
    BubbleBomber,
    FruitNinja,
    Fortune,
    Slots,
    FruitArcade,
    Fishing,
    HoneyHunt,
    MoonFestival,
    Snake,
    Minesweeper,
    Classic2048,
    Klotski,
    Sokoban,
    Sudoku,
    MagicSquare,
    TwentyFour,
    Tangram,
    Breakout,
    ElementLab,
    LightPath,
    GardenDefense,
    SpaceCourier,
    RabbitHome,
    Gatefront,
    GatefrontWeb,
    PolyBridge,
    BadPiggies,
    Townscaper,
    WorldOfGoo,
    MechaSurvivor,
    MathOdyssey,
    AngryBirds,
    CarrotDefense,
    Contra,
}

impl GameMode {
    fn title(self) -> &'static str {
        match self {
            Self::ForestTrain => "森林小火车",
            Self::GoldRunner => "遗迹淘金者",
            Self::Descent => "勇闯地下100层",
            Self::Island => "磁力极性岛",
            Self::CloudBridge => "磁力云桥",
            Self::CrystalGarden => "磁力蓝图",
            Self::FreeBuild => "磁力方块沙盒",
            Self::Ball2048 => "2048球球游戏",
            Self::Tetris => "方块消消乐",
            Self::Math => "数学游乐岛",
            Self::Firefighters => "小小消防队",
            Self::Detective => "神秘博物馆侦探",
            Self::SpaceFarm => "太空种植园",
            Self::MusicFactory => "彩虹钢琴派对",
            Self::PixelAssault => "像素突击队",
            Self::MushroomRun => "蘑菇跳跳岛",
            Self::TankBattle => "迷你坦克大战",
            Self::SkyRaid => "星际飞行队",
            Self::BubbleIsland => "彩虹泡泡岛",
            Self::BubbleBomber => "泡泡爆破王",
            Self::FruitNinja => "水果忍者派对",
            Self::Fortune => "口袋大富翁",
            Self::Slots => "水果转转乐",
            Self::FruitArcade => "经典水果机",
            Self::Fishing => "捕鱼达人",
            Self::HoneyHunt => "小熊寻蜜",
            Self::MoonFestival => "中秋博饼会",
            Self::Snake => "贪吃蛇",
            Self::Minesweeper => "扫雷",
            Self::Classic2048 => "经典2048",
            Self::Klotski => "华容道",
            Self::Sokoban => "推箱子",
            Self::Sudoku => "数独乐园",
            Self::MagicSquare => "幻方",
            Self::TwentyFour => "24点挑战",
            Self::Tangram => "七巧板",
            Self::Breakout => "霓虹打砖块",
            Self::ElementLab => "元素小实验室",
            Self::LightPath => "光路小侦探",
            Self::GardenDefense => "花园守卫",
            Self::SpaceCourier => "星球快递员",
            Self::RabbitHome => "小兔回家",
            Self::Gatefront => "枪火军团 · 原生版",
            Self::GatefrontWeb => "枪火军团 · WebGL版",
            Self::PolyBridge => "桥梁建筑师",
            Self::BadPiggies => "造车大冒险",
            Self::Townscaper => "城镇叠叠乐",
            Self::WorldOfGoo => "胶球世界",
            Self::MechaSurvivor => "机甲无双",
            Self::MathOdyssey => "数形秘境",
            Self::AngryBirds => "怒鸟弹弓",
            Self::CarrotDefense => "保卫萝卜",
            Self::Contra => "魂斗罗",
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Self::ForestTrain => "切换岔道、交替过桥，完成六次送达",
            Self::GoldRunner => "爬梯攀绳、挖坑困敌，收齐黄金逃出遗迹",
            Self::Descent => "左右移动穿越矿井，挑战地下100层",
            Self::Island => "利用 N/S 磁极相吸相斥，3D 隔空拉桥解开机关",
            Self::CloudBridge => "3D 磁力方块搭桥过风口，让小机器人安全抵达终点",
            Self::CrystalGarden => "3D 分层全息蓝图照图磁吸，拼出奶油小猫咖啡屋等 12 款模型",
            Self::FreeBuild => "3D 六面自由磁吸拼搭、昼夜点灯与震散一键吸回",
            Self::Ball2048 => "从空道练习到陷阱挑战，12 道闸门合成更大的球",
            Self::Tetris => "横竖屏都能畅玩的下落方块，拼满一行就会消除",
            Self::Math => "一年级冒险，从数数到竞赛思维",
            Self::Firefighters => "规划救援路线，帮助方块城的小动物",
            Self::Detective => "收集线索，找回走失的展品",
            Self::SpaceFarm => "调节光水温，培育星球植物",
            Self::MusicFactory => "追着彩色音符弹琴，连击演奏一首歌",
            Self::PixelAssault => "左右移动并跳跃；在战场上下滑切换路线，按住开火击退机械敌人。",
            Self::MushroomRun => "横版跑跳、踩小怪、收集金币，抵达终点旗帜",
            Self::TankBattle => "在砖墙迷宫里移动、开火，守住蓝色基地",
            Self::SkyRaid => "全屏 2D 拖飞、子弹时间、肉鸽强化与多阶段 Boss 决战",
            Self::BubbleIsland => "瞄准发射彩色泡泡，连成三个就会爆开",
            Self::BubbleBomber => "1:1 复刻《泡泡堂》：宝宝/皮蛋/黑妞/葱头、困泡踩破KO、按针自救与海盗船长Boss",
            Self::FruitNinja => "连切水果完成逐轮目标，躲开后期出现的炸弹",
            Self::Fortune => "大富翁4五城联游：买地建房、遥控骰子、路障转向与2×加速",
            Self::Slots => "五次免费转动，锁一列收集三连水果",
            Self::FruitArcade => "复古三列水果机，逐列停轮挑战目标组合",
            Self::Fishing => "瞄准游动的鱼群，撒网收获金币",
            Self::HoneyHunt => "绕开石块抓取蜂蜜，收集三罐后挑战移动目标",
            Self::MoonFestival => "摇动六颗骰子，收集月兔福礼",
            Self::Snake => "慢速吃果变长，碰边穿行，别撞到自己",
            Self::Minesweeper => "找出安全格，标记藏起来的地雷",
            Self::Classic2048 => "滑动数字格，合并出更大的数字",
            Self::Klotski => "移动棋子，为曹操打开通往出口的路",
            Self::Sokoban => "把每个箱子推到发光的目标格",
            Self::Sudoku => "4×4 入门、6×6 进阶与 9×9 经典数独",
            Self::MagicSquare => "高级幻方：让每行、每列与两条对角线的和相同",
            Self::TwentyFour => "一次生成 3 道题，用加减乘除拼出 24",
            Self::Tangram => "120 个奇趣剪影关卡，拖拽磁吸拼出图形",
            Self::Breakout => "拖动挡板反弹小球，连击砖块收集道具",
            Self::ElementLab => "点亮元素周期表，拼出生活里的小配方",
            Self::LightPath => "旋转镜片，让光束反射并点亮水晶",
            Self::GardenDefense => "10种植物×9种僵尸×18关三大章节：同格融合★2、能量豆大招与倍速守卫",
            Self::SpaceCourier => "规划航线、送完六件包裹、破解终点谜题",
            Self::RabbitHome => "真 3D 追尾森林长赛道，自动向前奔跑，跳跃与翻滚冲刺回蘑菇树屋",
            Self::Gatefront => "纯 Rust/Bevy 3D 跨海桥跑酷射击：竖立光门、红门翻转、首领弱点与宝箱三选一",
            Self::GatefrontWeb => "离线 WebGL2 网页版：拉丝装甲、双态光门、三大首领与 18 张突破卡",
            Self::PolyBridge => "12 关经典物理搭桥 + 自由沙盒：三角支架、钢索悬索、升降杆开合让帆船与真实拉压变色",
            Self::BadPiggies => "10 关真 3D 载具拼装冲坡 + 自由沙盒：木箱铁箱、弹簧车轮、马达火箭与气球滑翔",
            Self::Townscaper => "真 3D 不规则海面网格自由建造：轻点自动生长石台、拱桥、花园、彩旗与发光灯塔",
            Self::WorldOfGoo => "12 关真 3D 弹性胶球搭桥 + 自由冲天塔：五种胶球、风车气球、刀轮尖刺与吸管涡流",
            Self::MechaSurvivor => "3D 俯视角肉鸽清屏动作：单指走位自动开火、6把超武进化、首领五连抽与永久强化树",
            Self::MathOdyssey => "小学 3~6 年级 120 关数形结合与数学模型：三年级 40 关主力、口诀、举一反三与错题本",
            Self::AngryBirds => "5 大主题章节 60 关弹弓拆猪堡：滚石巨球、悬空石台、5 鸟技能与终极猪皇决战",
            Self::CarrotDefense => "5 大主题 60 关 Pixar 3D 萌系塔防：8 种炮塔、拆宝箱送隐藏塔、暂停布阵与金萝卜全清双徽章",
            Self::Contra => "经典 8 关高清现代街机版：1P 红衣硬核闯关、爆炸吊桥、五路散弹、6 种飞鹰胶囊武器与 30 命秘籍",
        }
    }

    fn intro(self) -> &'static str {
        match self {
            Self::ForestTrain => {
                "点击岔道切换路线，点击兔子村或松鼠林安排车站等待；两车交替过桥，红车按提示送达，蓝车回兔子村。第三轮限时 42 秒完成；空格发车/暂停，1/2切岔道，A/B等待，Z撤回，R重开。"
            }
            Self::GoldRunner => {
                "方向键或WASD移动与爬梯，Z/Q向左挖、X/E向右挖；收齐黄金，爬上出口梯通关。坑会恢复，追兵会脱困。P/空格暂停，R重试本关。"
            }
            Self::Descent => {
                "按住左右方向键或A/D移动，自然下落。避开尖刺，碎裂平台会塌陷，弹簧反弹，传送带推动角色。空格开始或暂停，P暂停，R重开。"
            }
            Self::Island => "拖拽旋转视角，双指或 +/- 缩放；摆放 N/S 磁块并释放磁力脉冲搭桥。",
            Self::CloudBridge => "点击发光虚影磁吸方块，风口需抗风石或强磁；点试跑过桥！",
            Self::CrystalGarden => "点选分层全息蓝图虚影，一块块磁吸飞入拼出 3D 模型！",
            Self::FreeBuild => "点击任意方块面 6 向磁吸；切换晴空/晚霞/星夜，随时震散再吸回！",
            Self::Ball2048 => "左右换道寻找相同数字；先通过两条数字球路线，再应对提速和陷阱。",
            Self::Tetris => "左右移动、旋转和快速下落；可切换自由模式或消除 8 行的挑战模式。",
            Self::Math => "点亮五颗数学星球，每一步都有新发现。",
            Self::Firefighters => "先救出小猫和小狗，再绕开浓烟把它们送到备用集合点。",
            Self::Detective => "收集脚印、展厅和羽毛三条证据，再推理展品的归位位置。",
            Self::SpaceFarm => "逐步调节光照和水分，观察番茄成熟，再与生菜并种完成补给。",
            Self::MusicFactory => "自由练习、节奏挑战或依次弹出三音和弦。",
            Self::PixelAssault => {
                "向前突击，按 ↑ / ↓ 切换高低路线，跳过障碍并击退同层机械小怪；失守后可从已点亮的信标续关一次。"
            }
            Self::MushroomRun => {
                "左右移动并跳跃：先过固定跳台，再借蘑菇弹跳，最后落上移动平台抵达旗帜。"
            }
            Self::TankBattle => "绕开砖墙和炮弹，消灭所有敌方坦克。",
            Self::SkyRaid => {
                "全屏任意拖动战机 2D 自由飞行，松开手指自动进入子弹时间 (0.3×)。贴近敌弹擦弹可为暴走充能；清空星区可 3 选 1 强化散射、追踪导弹与双翼僚机，点击右下角释放 EMP 清屏或黄金暴走光束，挑战可破坏双翼炮台的毁灭者母舰。"
            }
            Self::BubbleIsland => "点战场瞄准，凑齐三个同色泡泡，让整串掉下来。",
            Self::BubbleBomber => {
                "经典《泡泡堂》玩法：放置 Q 弹水泡 → 十字水浪连环爆破 → 命中困泡 4 秒 → 踩破 KO、按「针」自救或 2v2 队友碰触解救！支持经典闯关（含海盗船长 Boss）、1v3 乱斗与 2v2 组队。"
            }
            Self::FruitNinja => {
                "手指划过水果就能切开；每轮目标和飞行速度逐步提高，后期会混入炸弹。尽量一笔连切多颗水果，战败后查看轮次和最长连击。"
            }
            Self::Fortune => {
                "小美、钱多多、阿土伯与小绿探在阳光海湾、樱花温泉、雪国童话、热带珊瑚、盛唐灯火五城联游！善用遥控骰子、路障卡、转向卡与跨城火车，盖满三层豪宅成为世界首富。"
            }
            Self::Slots => "每局可免费转动五次，从第二次起可锁一列。三个同样的水果可收入图鉴。",
            Self::FruitArcade => "看清目标组合，启动后逐列停轮；三列全中即完成本轮。",
            Self::Fishing => {
                "用左右按钮移动准星，瞄准后点击撒网；也可以直接点击水面瞄准。每网消耗 2 金币。"
            }
            Self::HoneyHunt => {
                "等抓钩对准蜂蜜后轻点画面。避开灰色石头，抓到蜂蜜会自动拉回小熊身边；收集三罐后蜂蜜罐开始移动。"
            }
            Self::MoonFestival => "摇一摇六颗骰子，收下属于你的中秋福气。",
            Self::Snake => {
                "控制小蛇吃果实，碰到边界会从另一侧穿出，撞到自己才结束。慢速起步，随吃果数量逐渐提速。"
            }
            Self::Minesweeper => {
                "选择初级、中级或高级开始扫雷，数字表示周围地雷数。切换探索/标记模式翻格或插旗；首次翻开安全。高级挑战限时 10 分钟，初级和中级记录用时。"
            }
            Self::Classic2048 => "向任意方向滑动，让相同数字合并。",
            Self::Klotski => "先点选棋子，再用方向键移动；让曹操走到最下方出口。",
            Self::Sokoban => "用方向键推箱子，箱子只能推、不能拉。",
            Self::Sudoku => {
                "选择空格后打开笔记模式，再点候选数字记下可能值；关掉笔记后填入答案。行、列和宫内不能重复。"
            }
            Self::MagicSquare => {
                "选择空格后用数字键填写数值，按下一个数字可继续输入两位数；每行、每列和两条对角线的和都要相同。"
            }
            Self::TwentyFour => {
                "一次生成 3 道必有解题目，点上方扑克牌和下方运算符拼出完整算式，凑出 24 即可过关。"
            }
            Self::Tangram => {
                "点击右侧木块放上画板，单指拖动并旋转 45° 或翻转平行四边形，拼出目标剪影即可通关。"
            }
            Self::Breakout => "左右拖动挡板接球，打碎砖块，接住掉落的道具。",
            Self::ElementLab => "在元素周期表中找到需要的元素，拼出水、氧气等小配方。",
            Self::LightPath => {
                "点可转镜片改变反射方向。后四关有固定分光镜，要让主光束和分束同时点亮两枚水晶。"
            }
            Self::GardenDefense => {
                "首关先开放第 2、4 路熟悉种植与收集阳光，下一关开放五路。向日葵产阳光，豌豆和冰花自动射击，坚果挡怪，辣椒清理整条战线。先布防，再开始进攻。"
            }
            Self::SpaceCourier => {
                "在三颗行星间规划航线和补给，每颗星球送达两件包裹；完成六件后破解终点谜题。"
            }
            Self::RabbitHome => {
                "小兔在真 3D 森林木桥与草坡上自动向前奔跑。左下方向键或左右滑动控制走位，避开滚落的橡果与河水；右下角「跳跃」支持二段跳，「翻滚」可前空翻加速并撞碎木箱，一路收集胡萝卜回到山顶发光蘑菇树屋！"
            }
            Self::Gatefront | Self::GatefrontWeb => {
                "左右滑动屏幕或按 A/D 控制蓝隼机甲小队，自动开火射击并翻转红门为增益绿门。贴近红圈边缘可触发极限闪避火力过载，蓄满右下角释放火力支援轰炸首领双肩炮与胸口蓝核！"
            }
            Self::PolyBridge => {
                "选好底部建材后，从任意节点拖出即可吸附格点连杆。点击左侧「删杆」可退费删杆，「拆点」可将节点设为开合铰链；点「发车测试」看真实受力变色与通车！支持 0.5x/1x/2x 倍速。"
            }
            Self::BadPiggies => {
                "选中底部零件点入 3D 网格拼装载具（必须装上绿色车手），可旋转火箭/风扇方向。发车后实时点按火箭点火、马达加速、风扇开关与松开气球；拖动空白处可 3D 环视缩放！"
            }
            Self::Townscaper => {
                "轻点水面或屋顶即可生长石台、小屋、拱桥、花园与红白灯塔；长按或右键拆除，拖动空白处 360° 环视，滚轮/双指缩放。顶部可切换日出/白天/落日/夜晚与高清拍照！"
            }
            Self::WorldOfGoo => {
                "拖动游离胶球靠近已有节点，出现白色虚线预览后松手连入弹性骨架！绿活球与粉气球可拆下重装，灰铁球防切断；把骨架搭向巨型吸管开启涡流吸入通关。支持时间虫撤销与 3 种 3D 视角！"
            }
            Self::MechaSurvivor => {
                "单指拖动摇杆（或 WASD/方向键）丝滑走位，机甲自动锁敌火力全开！吃全屏磁铁一口吸干经验连升多级，集齐配对合成 6 把超武，打爆首领开金宝箱五连抽，金币永久强化属性冲刺无尽狂潮！"
            }
            Self::MathOdyssey => {
                "把小学 3~6 年级（三年级 40 关主力）到小初衔接的 120 个核心知识点做成 3D 探索群岛！每关按「玩图悟理 → 模型口诀 → 实战母题 → 举一反三」四步闭环学习，支持换数重练、模型图鉴与错题本。"
            }
            Self::AngryBirds => {
                "按住弹弓向后拉瞄准，松手发射小鸟；飞行中点击屏幕触发专属技能，消灭全部小猪通关。"
            }
            Self::CarrotDefense => {
                "点击空草格原地弹炮塔条建造，点击已有炮塔查看白射程圈并升级或卖出，点击宝箱与障碍物挂红准星集火拆出金币与隐藏炮塔！支持 2x 加速与暂停布阵。"
            }
            Self::Contra => {
                "左下虚拟摇杆（或 WASD/方向键）八向移动与瞄准，右下「开火/跳跃/下跳」操作；经典 3 命与秘籍 30 命随时切换，打爆空中飞鹰胶囊捡取 S/M/L/F/R/B 强力武器！"
            }
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
enum BallKind {
    Number(u64),
    Trap,
    Open,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
struct BallObstacle {
    lane: i8,
    kind: BallKind,
}

#[derive(Serialize, Deserialize)]
struct BallGame {
    #[serde(default)]
    rules_version: u8,
    number: u64,
    score: u64,
    lane: i8,
    next: usize,
    timer: f32,
    travel: f32,
    effect: f32,
    #[serde(default)]
    shields: u8,
    running: bool,
    failed: bool,
    finished: bool,
    track: Vec<BallObstacle>,
    #[serde(skip)]
    pointer_x: Option<f32>,
}

impl BallGame {
    fn stage(&self) -> usize {
        (self.next / 12).min(2)
    }

    fn new() -> Self {
        let mut game = Self {
            rules_version: 4,
            number: 2,
            score: 0,
            lane: 1,
            next: 0,
            timer: 0.,
            travel: 0.,
            effect: 0.,
            shields: 2,
            running: false,
            failed: false,
            finished: false,
            track: Vec::new(),
            pointer_x: None,
        };
        game.ensure_track();
        game
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn interval(&self) -> f32 {
        let stage_pace = [0.0, 0.16, 0.32][self.stage()];
        1.55 / (1. + (self.number.max(2) as f32).log2() * 0.075 + stage_pace)
    }

    fn ensure_track(&mut self) {
        while self.next + 12 >= self.track.len() {
            let wave = (self.track.len() / 3) as i8;
            let good_lane = (wave + 1) % 3;
            let trap_lane = (wave + 2) % 3;
            let decoy_lane = 3 - good_lane - trap_lane;
            let decoy = if wave % 4 == 0 && self.number > 2 {
                self.number / 2
            } else {
                self.number.saturating_mul(4)
            };
            // The opening is a practice stretch. Traps enter in stage two,
            // after players have learned to line up matching balls.
            let third_kind = if wave < 4 {
                BallKind::Open
            } else if wave < 8 {
                BallKind::Number(self.number.saturating_mul(8).max(4))
            } else {
                BallKind::Trap
            };
            self.track.extend([
                BallObstacle {
                    lane: good_lane,
                    kind: BallKind::Number(self.number),
                },
                BallObstacle {
                    lane: decoy_lane,
                    kind: BallKind::Number(decoy.max(2)),
                },
                BallObstacle {
                    lane: trap_lane,
                    kind: third_kind,
                },
            ]);
        }
    }

    fn advance(&mut self, dt: f32) -> Option<String> {
        if !self.running {
            return None;
        }
        self.timer += dt;
        let interval = self.interval();
        self.travel = (self.timer / interval).clamp(0., 1.);
        self.effect = (self.effect - dt).max(0.);
        // Resolve the hit while the obstacle is still overlapping the player.
        // Waiting for the full travel interval made the visual collision feel
        // disconnected from the score and number update.
        if self.travel < 0.96 {
            return None;
        }
        self.timer = 0.;
        self.travel = 0.;
        self.ensure_track();
        let gate = &self.track[self.next..self.next + 3];
        self.next += 3;
        let chosen = gate
            .iter()
            .find(|obstacle| obstacle.lane == self.lane)
            .copied();
        let result = match chosen.map(|obstacle| obstacle.kind) {
            Some(BallKind::Trap) => {
                if self.shields > 0 {
                    self.shields -= 1;
                    self.lane = 1;
                    self.effect = 0.55;
                    format!("护盾挡住了陷阱！还剩 {} 次保护，继续滚动。", self.shields)
                } else {
                    self.running = false;
                    self.failed = true;
                    self.effect = 0.8;
                    "护盾用完后撞到陷阱了！点再来一次重新滚动。".to_string()
                }
            }
            Some(BallKind::Number(value)) if value == self.number => {
                self.number = value.saturating_mul(2);
                self.score += self.number;
                self.effect = 0.45;
                format!("合并成功！{} 球变成了 {}。", value, self.number)
            }
            Some(BallKind::Number(value)) => {
                format!("前方是 {} 球，继续找相同数字。", value)
            }
            Some(BallKind::Open) => "前方是空道，可以安全通过。".to_string(),
            None => "顺利躲开这一闸，继续向前滚！".to_string(),
        };
        // Rebuild future gates from the number we have now. This keeps a
        // missed number available in the next gate instead of dead-ending.
        self.track.truncate(self.next);
        self.ensure_track();
        if self.next >= 36 && !self.failed {
            self.running = false;
            self.finished = true;
        }
        Some(result)
    }
}

const TETRIS_WIDTH: usize = 10;
const TETRIS_HEIGHT: usize = 20;
const TETRIS_LINES_PER_LEVEL: u32 = 20;
const TETRIS_CHALLENGE_LINES: u32 = 8;

#[derive(Clone, Copy)]
struct TetrisGame {
    board: [u8; TETRIS_WIDTH * TETRIS_HEIGHT],
    kind: u8,
    rotation: u8,
    x: i8,
    y: i8,
    next: u8,
    score: u32,
    best_score: u32,
    lines: u32,
    level: u32,
    drop_clock: f32,
    feedback: &'static str,
    failed: bool,
    challenge: bool,
    won: bool,
}

impl TetrisGame {
    fn new() -> Self {
        Self {
            board: [0; TETRIS_WIDTH * TETRIS_HEIGHT],
            kind: 0,
            rotation: 0,
            x: 3,
            y: 0,
            next: 1,
            score: 0,
            best_score: 0,
            lines: 0,
            level: 1,
            drop_clock: 0.75,
            feedback: "左右移动，旋转方块，拼满整行！",
            failed: false,
            challenge: false,
            won: false,
        }
    }

    fn reset(&mut self) {
        let best_score = self.best_score.max(self.score);
        let challenge = self.challenge;
        *self = Self::new();
        self.best_score = best_score;
        self.challenge = challenge;
    }

    fn toggle_mode(&mut self) {
        self.challenge = !self.challenge;
        self.reset();
        self.feedback = if self.challenge {
            "挑战模式：消除 8 行完成本轮！"
        } else {
            "自由模式：持续消行，逐级提速！"
        };
    }

    fn base_cells(kind: u8) -> [(i8, i8); 4] {
        match kind % 7 {
            0 => [(0, 1), (1, 1), (2, 1), (3, 1)], // I
            1 => [(1, 0), (2, 0), (1, 1), (2, 1)], // O
            2 => [(1, 0), (0, 1), (1, 1), (2, 1)], // T
            3 => [(1, 0), (2, 0), (0, 1), (1, 1)], // S
            4 => [(0, 0), (1, 0), (1, 1), (2, 1)], // Z
            5 => [(0, 0), (0, 1), (1, 1), (2, 1)], // J
            _ => [(2, 0), (0, 1), (1, 1), (2, 1)], // L
        }
    }

    fn cells(kind: u8, rotation: u8) -> [(i8, i8); 4] {
        let mut cells = Self::base_cells(kind);
        if kind % 7 == 1 {
            return cells;
        }
        for _ in 0..rotation % 4 {
            for cell in &mut cells {
                *cell = (3 - cell.1, cell.0);
            }
        }
        cells
    }

    fn valid(&self, x: i8, y: i8, rotation: u8) -> bool {
        Self::cells(self.kind, rotation)
            .into_iter()
            .all(|(cx, cy)| {
                let px = x + cx;
                let py = y + cy;
                px >= 0
                    && px < TETRIS_WIDTH as i8
                    && py >= 0
                    && py < TETRIS_HEIGHT as i8
                    && self.board[py as usize * TETRIS_WIDTH + px as usize] == 0
            })
    }

    fn move_by(&mut self, dx: i8, dy: i8) -> bool {
        if !self.failed && !self.won && self.valid(self.x + dx, self.y + dy, self.rotation) {
            self.x += dx;
            self.y += dy;
            true
        } else {
            false
        }
    }

    fn rotate(&mut self) {
        if self.failed || self.won {
            return;
        }
        let next = (self.rotation + 1) % 4;
        for kick in [0, -1, 1, -2, 2] {
            if self.valid(self.x + kick, self.y, next) {
                self.x += kick;
                self.rotation = next;
                self.feedback = "转好了！继续拼一整行。";
                return;
            }
        }
    }

    fn clear_lines(&mut self) -> u32 {
        let mut cleared = 0;
        let mut next_board = [0; TETRIS_WIDTH * TETRIS_HEIGHT];
        let mut target = TETRIS_HEIGHT as i8 - 1;
        for source in (0..TETRIS_HEIGHT).rev() {
            let start = source * TETRIS_WIDTH;
            if self.board[start..start + TETRIS_WIDTH]
                .iter()
                .all(|cell| *cell != 0)
            {
                cleared += 1;
            } else {
                let destination = target as usize * TETRIS_WIDTH;
                next_board[destination..destination + TETRIS_WIDTH]
                    .copy_from_slice(&self.board[start..start + TETRIS_WIDTH]);
                target -= 1;
            }
        }
        self.board = next_board;
        cleared
    }

    fn lock_piece(&mut self) {
        if self.failed || self.won {
            return;
        }
        for (cx, cy) in Self::cells(self.kind, self.rotation) {
            let px = self.x + cx;
            let py = self.y + cy;
            if px >= 0 && px < TETRIS_WIDTH as i8 && py >= 0 && py < TETRIS_HEIGHT as i8 {
                self.board[py as usize * TETRIS_WIDTH + px as usize] = self.kind + 1;
            }
        }
        let cleared = self.clear_lines();
        if cleared > 0 {
            self.lines += cleared;
            self.level = self.lines / TETRIS_LINES_PER_LEVEL + 1;
            self.score += match cleared {
                1 => 100,
                2 => 300,
                3 => 500,
                _ => 800,
            } * self.level;
            self.best_score = self.best_score.max(self.score);
            self.feedback = match cleared {
                1 => "消掉一行！",
                2 => "双消！真漂亮。",
                3 => "三消连锁！",
                _ => "四连消！太厉害了！",
            };
            if self.challenge && self.lines >= TETRIS_CHALLENGE_LINES {
                self.won = true;
                self.feedback = "挑战完成！八行目标已达成。";
                return;
            }
        }
        self.kind = self.next;
        self.next = (self.next + 3) % 7;
        self.rotation = 0;
        self.x = 3;
        self.y = 0;
        self.drop_clock = (0.76 - (self.level.saturating_sub(1) as f32 * 0.055)).max(0.24);
        if !self.valid(self.x, self.y, self.rotation) {
            self.failed = true;
            self.feedback = "方块堆到顶了，点重新开始！";
        }
    }

    fn soft_drop(&mut self) {
        if self.move_by(0, 1) {
        } else if !self.failed && !self.won {
            self.lock_piece();
        }
    }

    fn hard_drop(&mut self) {
        if self.failed || self.won {
            return;
        }
        while self.move_by(0, 1) {}
        self.lock_piece();
    }

    fn advance(&mut self, dt: f32) -> bool {
        if self.failed || self.won {
            return false;
        }
        self.drop_clock -= dt;
        if self.drop_clock > 0. {
            return false;
        }
        self.drop_clock = (0.76 - (self.level.saturating_sub(1) as f32 * 0.055)).max(0.24);
        self.soft_drop();
        true
    }

    fn cell(&self, x: usize, y: usize) -> u8 {
        let active = !self.failed
            && !self.won
            && Self::cells(self.kind, self.rotation)
                .into_iter()
                .any(|(cx, cy)| self.x + cx == x as i8 && self.y + cy == y as i8);
        if active {
            self.kind + 1
        } else {
            self.board[y * TETRIS_WIDTH + x]
        }
    }
}

#[derive(Serialize, Deserialize)]
struct TetrisSave {
    version: u8,
    board: Vec<u8>,
    kind: u8,
    rotation: u8,
    x: i8,
    y: i8,
    next: u8,
    score: u32,
    best_score: u32,
    lines: u32,
    level: u32,
    drop_clock: f32,
    failed: bool,
    #[serde(default)]
    challenge: bool,
    #[serde(default)]
    won: bool,
}

impl TetrisSave {
    fn from_game(game: &TetrisGame) -> Self {
        Self {
            version: 2,
            board: game.board.to_vec(),
            kind: game.kind,
            rotation: game.rotation,
            x: game.x,
            y: game.y,
            next: game.next,
            score: game.score,
            best_score: game.best_score,
            lines: game.lines,
            level: game.level,
            drop_clock: game.drop_clock,
            failed: game.failed,
            challenge: game.challenge,
            won: game.won,
        }
    }

    fn into_game(self) -> Option<TetrisGame> {
        if !matches!(self.version, 1 | 2)
            || self.board.len() != TETRIS_WIDTH * TETRIS_HEIGHT
            || self.board.iter().any(|cell| *cell > 7)
            || self.kind >= 7
            || self.next >= 7
            || self.rotation >= 4
            || !(-3..=9).contains(&self.x)
            || !(0..=19).contains(&self.y)
            || self.lines > 100_000
            || self.level != self.lines / TETRIS_LINES_PER_LEVEL + 1
            || !self.drop_clock.is_finite()
            || !(0. ..=1.).contains(&self.drop_clock)
        {
            return None;
        }
        let mut game = TetrisGame::new();
        game.board = self.board.try_into().ok()?;
        game.kind = self.kind;
        game.rotation = self.rotation;
        game.x = self.x;
        game.y = self.y;
        game.next = self.next;
        game.score = self.score;
        game.best_score = self.best_score.max(self.score);
        game.lines = self.lines;
        game.level = self.level;
        game.drop_clock = self.drop_clock;
        game.failed = self.failed;
        game.challenge = self.challenge;
        game.won = self.won;
        if !game.failed && !game.won && !game.valid(game.x, game.y, game.rotation) {
            return None;
        }
        game.feedback = if game.failed {
            "方块堆到顶了，点重新开始！"
        } else if game.won {
            "挑战完成！八行目标已达成。"
        } else {
            "欢迎回来，接着上一局玩！"
        };
        Some(game)
    }
}

fn load_tetris() -> TetrisGame {
    let path = save_directory().join("tetris-v1.json");
    match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice::<TetrisSave>(&bytes)
            .ok()
            .and_then(TetrisSave::into_game)
            .unwrap_or_else(|| {
                // Preserve an unreadable save rather than replacing it on the next move.
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis();
                let _ = fs::rename(
                    &path,
                    path.with_extension(format!("unreadable-{stamp}.json")),
                );
                TetrisGame::new()
            }),
        Err(_) => TetrisGame::new(),
    }
}

const PIANO_NOTES: [usize; 24] = [
    0, 2, 1, 3, 2, 0, 3, 1, 0, 1, 2, 3, 1, 0, 2, 3, 0, 2, 3, 1, 2, 1, 0, 3,
];
const PIANO_NAMES: [&str; 4] = ["Do", "Re", "Mi", "Fa"];

struct PianoGame {
    step: usize,
    mode: u8,
    chord_mask: u8,
    score: usize,
    combo: usize,
    misses: usize,
    fall: f32,
    flash: f32,
    last_key: Option<usize>,
    feedback: String,
}

impl PianoGame {
    fn new() -> Self {
        Self {
            step: 0,
            mode: 0,
            chord_mask: 0,
            score: 0,
            combo: 0,
            misses: 0,
            fall: 0.,
            flash: 0.,
            last_key: None,
            feedback: "练习模式：按亮起的琴键，音符会等你。".into(),
        }
    }

    fn reset(&mut self) {
        let mode = self.mode;
        *self = Self::new();
        self.mode = mode;
        self.feedback = match mode {
            0 => "练习：音符会等你按对，再继续。".into(),
            1 => "节奏：趁音符到达节拍线前按下对应琴键。".into(),
            _ => "和弦：依次按亮一组琴键，完成整组和弦。".into(),
        };
    }

    fn target(&self) -> usize {
        if self.mode != 2 {
            return PIANO_NOTES[self.step % PIANO_NOTES.len()];
        }
        let chord = Self::chord(self.step);
        chord
            .iter()
            .copied()
            .find(|key| self.chord_mask & (1 << key) == 0)
            .unwrap_or(chord[0])
    }

    fn chord(step: usize) -> &'static [usize] {
        const CHORDS: [&[usize]; 4] = [&[0, 1, 2], &[1, 2, 3], &[0, 2, 3], &[0, 1, 3]];
        CHORDS[step % CHORDS.len()]
    }

    fn choose_mode(&mut self, mode: u8) {
        self.reset();
        self.mode = mode.min(2);
        self.feedback = match self.mode {
            0 => "练习：音符会等你按对，再继续。".into(),
            1 => "节奏：趁音符到达节拍线前按下对应琴键。".into(),
            _ => "和弦：依次按亮一组琴键，完成整组和弦。".into(),
        };
    }

    fn hit(&mut self, key: usize) {
        self.last_key = Some(key);
        self.flash = 0.28;
        if self.mode == 2 {
            let chord = Self::chord(self.step);
            if !chord.contains(&key) || self.chord_mask & (1 << key) != 0 {
                self.combo = 0;
                self.feedback = format!(
                    "这组和弦还需要 {}。",
                    chord
                        .iter()
                        .filter(|&&n| self.chord_mask & (1 << n) == 0)
                        .map(|&n| PIANO_NAMES[n])
                        .collect::<Vec<_>>()
                        .join("、")
                );
                return;
            }
            self.chord_mask |= 1 << key;
            if chord.iter().all(|&n| self.chord_mask & (1 << n) != 0) {
                self.combo += 1;
                self.score += 30 + self.combo.min(10);
                self.step += 1;
                self.chord_mask = 0;
                self.fall = 0.;
                self.feedback = format!("和弦完成！{} 连击", self.combo);
            } else {
                self.feedback = format!("{} 已按下，再补齐这组和弦。", PIANO_NAMES[key]);
            }
            return;
        }
        if key != self.target() {
            if self.mode == 1 {
                self.combo = 0;
            }
            self.feedback = format!(
                "这个是 {}，看准落下的 {} 音符。",
                PIANO_NAMES[key],
                PIANO_NAMES[self.target()]
            );
            return;
        }
        if self.mode == 1 && self.fall < 1.1 {
            self.combo = 0;
            self.feedback = "太早啦！等音符靠近下方节拍线再按。".into();
            return;
        }
        let (timing, base_points) = if self.mode == 1 {
            if self.fall >= 2.2 {
                ("完美！", 20)
            } else if self.fall >= 1.6 {
                ("很好！", 14)
            } else {
                ("早了一点", 8)
            }
        } else if self.fall > 1.12 {
            ("完美！", 15)
        } else if self.fall > 0.72 {
            ("很好！", 12)
        } else {
            ("弹对啦！", 10)
        };
        self.combo += 1;
        self.score += base_points + self.combo.min(10);
        self.step += 1;
        self.fall = 0.;
        self.feedback = format!("{} {} 连击", timing, self.combo);
    }

    fn advance(&mut self, dt: f32) -> bool {
        let mut changed = false;
        self.fall = (self.fall + dt * if self.mode == 1 { 1.35 } else { 1. }).min(3.2);
        if self.mode != 0 && self.fall >= 3.2 {
            self.fall = 0.;
            self.combo = 0;
            self.misses += 1;
            self.chord_mask = 0;
            self.step += 1;
            changed = true;
            self.feedback = if self.mode == 2 {
                "和弦时间到了，下一组继续。".into()
            } else {
                "错过这个音符了，跟上下一拍。".into()
            };
        }
        let was_flashing = self.flash > 0.;
        self.flash = (self.flash - dt).max(0.);
        changed || (was_flashing && self.flash == 0.)
    }
}

#[derive(Clone)]
struct AssaultEnemy {
    lane: i8,
    x: f32,
    hp: u8,
    heavy: bool,
}

#[derive(Clone)]
struct AssaultBullet {
    lane: i8,
    x: f32,
}

#[derive(Clone)]
struct AssaultSpark {
    x: f32,
    lane: i8,
    life: f32,
    large: bool,
}

#[derive(Clone)]
struct AssaultSupply {
    x: f32,
    lane: i8,
    collected: bool,
}

struct AssaultGame {
    lane: i8,
    player_x: f32,
    camera_x: f32,
    moving: bool,
    distance: f32,
    stage: u8,
    score: u32,
    combo: u32,
    lives: u8,
    jump: f32,
    cooldown: f32,
    spawn_clock: f32,
    redraw: f32,
    wave: u32,
    enemies: Vec<AssaultEnemy>,
    bullets: Vec<AssaultBullet>,
    sparks: Vec<AssaultSpark>,
    supplies: Vec<AssaultSupply>,
    moving_platform_x: f32,
    moving_platform_direction: f32,
    riding_platform: bool,
    muzzle: f32,
    shake: f32,
    run_phase: f32,
    feedback: String,
    failed: bool,
    finished: bool,
    checkpoint_stage: u8,
    checkpoint_used: bool,
}

#[derive(Resource, Default)]
struct AssaultSwipe {
    start: Option<(Option<u64>, Vec2)>,
}

#[derive(Component)]
struct AssaultPlayfield;

#[derive(Component)]
struct AssaultBackdrop;

impl AssaultGame {
    fn new() -> Self {
        let mut game = Self {
            lane: 1,
            player_x: 0.18,
            camera_x: 0.,
            moving: false,
            distance: 0.,
            stage: 0,
            score: 0,
            combo: 0,
            lives: 3,
            jump: 0.,
            cooldown: 0.,
            spawn_clock: 0.55,
            redraw: 0.,
            wave: 0,
            enemies: vec![],
            bullets: vec![],
            sparks: vec![],
            supplies: vec![
                AssaultSupply {
                    x: 0.46,
                    lane: 1,
                    collected: false,
                },
                AssaultSupply {
                    x: 3.56,
                    lane: 0,
                    collected: false,
                },
                AssaultSupply {
                    x: 6.24,
                    lane: 2,
                    collected: false,
                },
            ],
            moving_platform_x: 3.15,
            moving_platform_direction: 1.,
            riding_platform: false,
            muzzle: 0.,
            shake: 0.,
            run_phase: 0.,
            feedback: "向前冲！按射击清理前方的机械小怪。".into(),
            failed: false,
            finished: false,
            checkpoint_stage: 0,
            checkpoint_used: false,
        };
        game.spawn_enemy();
        game
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn spawn_enemy(&mut self) {
        let heavy = self.wave > 0 && self.wave % (5 - self.stage.min(2)) as u32 == 0;
        let lane = ((self.wave + 1 + u32::from(self.stage)) % 3) as i8;
        self.enemies.push(AssaultEnemy {
            lane,
            x: self.player_x + 0.78,
            hp: if heavy { 2 } else { 1 },
            heavy,
        });
        self.wave += 1;
    }

    fn move_player(&mut self, direction: f32, dt: f32) {
        if self.failed || self.finished || direction == 0. {
            return;
        }
        let old_x = self.player_x;
        self.player_x = (self.player_x + direction.clamp(-1., 1.) * dt * 0.42).max(0.);
        self.riding_platform = false;
        let (lo, hi) = (
            old_x.min(self.player_x) - 0.08,
            old_x.max(self.player_x) + 0.08,
        );
        for supply in &mut self.supplies {
            if !supply.collected && supply.lane == self.lane && (lo..=hi).contains(&supply.x) {
                supply.collected = true;
                if self.lives < 3 {
                    self.lives += 1;
                    self.feedback = "补给箱已拾取：护盾 +1。".into();
                } else {
                    self.score += 30;
                    self.feedback = "补给箱已拾取：护盾充足，转为能量 +30。".into();
                }
            }
        }
        self.camera_x = (self.player_x - 0.24).max(0.);
        self.distance = self.player_x * 100.;
        self.moving = true;
        self.run_phase += dt * 10.;
        let next_stage = (self.distance / 260.).floor().min(2.) as u8;
        if next_stage > self.stage {
            self.stage = next_stage;
            self.lane = 1;
            self.moving_platform_x = f32::from(next_stage) * 2.6 + 0.55;
            self.moving_platform_direction = 1.;
            self.riding_platform = false;
            self.checkpoint_stage = next_stage;
            self.checkpoint_used = false;
            self.enemies.clear();
            self.bullets.clear();
            self.sparks.push(AssaultSpark {
                x: self.player_x + 0.35,
                lane: 1,
                life: 0.7,
                large: true,
            });
            self.feedback = match self.stage {
                1 => "第 2 关：钢索管廊！炮台开始出场。".into(),
                _ => "第 3 关：夜光中继站！最后的机械小队来了。".into(),
            };
        }
        if self.distance >= 780. {
            self.distance = 780.;
            self.player_x = 7.8;
            self.camera_x = self.player_x - 0.24;
            self.finished = true;
            self.enemies.clear();
            self.bullets.clear();
            self.sparks.push(AssaultSpark {
                x: self.player_x + 0.28,
                lane: 1,
                life: 0.8,
                large: true,
            });
            self.feedback = "三关全部完成！突击队成功守住工业中继站！".into();
        }
    }

    fn stop_player(&mut self) {
        self.moving = false;
    }

    fn change_lane(&mut self, direction: i8) {
        if self.failed || self.finished || direction == 0 {
            return;
        }
        self.lane = (self.lane + direction.signum()).clamp(0, 2);
        self.riding_platform = self.stage > 0
            && self.lane == 0
            && (self.player_x - self.moving_platform_x).abs() < 0.22;
        self.feedback = if self.riding_platform {
            "登上移动平台！停留在上层随平台前进，移动或换层可离开。".into()
        } else {
            match self.lane {
                0 => "切到上层平台，瞄准同层敌人。".into(),
                2 => "切到下层平台，瞄准同层敌人。".into(),
                _ => "回到中层路线，留意前方敌人。".into(),
            }
        };
    }

    fn continue_from_checkpoint(&mut self) -> bool {
        if !self.failed || self.checkpoint_used {
            return false;
        }
        self.failed = false;
        self.checkpoint_used = true;
        self.lives = 2;
        self.stage = self.checkpoint_stage;
        self.distance = f32::from(self.checkpoint_stage) * 260.;
        self.player_x = self.distance / 100.;
        self.camera_x = (self.player_x - 0.24).max(0.);
        self.lane = 1;
        self.moving_platform_x = f32::from(self.checkpoint_stage) * 2.6 + 0.55;
        self.moving_platform_direction = 1.;
        self.riding_platform = false;
        self.moving = false;
        self.enemies.clear();
        self.bullets.clear();
        self.spawn_clock = 0.8;
        self.feedback = format!(
            "从第 {} 关信标继续！护盾已补充。",
            self.checkpoint_stage + 1
        );
        true
    }

    fn jump(&mut self) {
        if !self.failed && !self.finished && self.jump <= 0. {
            let leaving_platform = self.riding_platform;
            self.riding_platform = false;
            self.jump = 0.58;
            self.feedback = if leaving_platform {
                "跳离移动平台！落到下层路线。".into()
            } else {
                "跳跃！可以越过贴近的敌人。".into()
            };
        }
    }

    fn fire(&mut self) {
        if self.failed || self.finished || self.cooldown > 0. {
            return;
        }
        self.bullets.push(AssaultBullet {
            lane: self.lane,
            x: self.player_x + 0.10,
        });
        self.cooldown = 0.19;
        self.muzzle = 0.12;
        self.feedback = "哒哒哒！能量弹已经发射。".into();
    }

    fn advance(&mut self, dt: f32) -> bool {
        if self.failed || self.finished {
            return false;
        }
        let speed = 0.23 + (self.distance / 700.).min(0.15) + self.stage as f32 * 0.035;
        self.jump = (self.jump - dt).max(0.);
        self.cooldown = (self.cooldown - dt).max(0.);
        self.muzzle = (self.muzzle - dt).max(0.);
        self.shake = (self.shake - dt).max(0.);
        if self.stage > 0 {
            let stage_start = f32::from(self.stage) * 2.6;
            let min_x = stage_start + 0.35;
            let max_x = stage_start + 2.20;
            let old_platform_x = self.moving_platform_x;
            self.moving_platform_x += self.moving_platform_direction * dt * 0.30;
            if self.moving_platform_x >= max_x {
                self.moving_platform_x = max_x;
                self.moving_platform_direction = -1.;
            } else if self.moving_platform_x <= min_x {
                self.moving_platform_x = min_x;
                self.moving_platform_direction = 1.;
            }
            if self.riding_platform {
                self.player_x += self.moving_platform_x - old_platform_x;
                self.camera_x = (self.player_x - 0.24).max(0.);
                self.distance = self.player_x * 100.;
            }
        }
        if self.moving {
            self.run_phase += dt * 10.;
        }
        for spark in &mut self.sparks {
            spark.life -= dt;
            spark.x += if spark.large { dt * 0.03 } else { dt * 0.12 };
        }
        self.sparks.retain(|spark| spark.life > 0.);
        self.spawn_clock -= dt;
        if self.spawn_clock <= 0. {
            self.spawn_enemy();
            self.spawn_clock = (1.35 - self.distance / 900. - self.stage as f32 * 0.12).max(0.52);
        }
        for bullet in &mut self.bullets {
            bullet.x += dt * 1.35;
        }
        for enemy in &mut self.enemies {
            enemy.x -= dt * speed;
        }

        let mut used_bullets = vec![false; self.bullets.len()];
        let mut defeated = vec![];
        for (enemy_index, enemy) in self.enemies.iter_mut().enumerate() {
            for (bullet_index, bullet) in self.bullets.iter().enumerate() {
                if !used_bullets[bullet_index]
                    && bullet.lane == enemy.lane
                    && (bullet.x - enemy.x).abs() < 0.065
                {
                    used_bullets[bullet_index] = true;
                    enemy.hp = enemy.hp.saturating_sub(1);
                    self.sparks.push(AssaultSpark {
                        x: enemy.x,
                        lane: enemy.lane,
                        life: 0.20,
                        large: false,
                    });
                    if enemy.hp == 0 {
                        defeated.push(enemy_index);
                    }
                    break;
                }
            }
        }
        self.bullets = self
            .bullets
            .drain(..)
            .enumerate()
            .filter_map(|(index, bullet)| {
                (!used_bullets[index] && bullet.x < self.camera_x + 1.1).then_some(bullet)
            })
            .collect();
        defeated.sort_unstable();
        defeated.dedup();
        for index in defeated.into_iter().rev() {
            let enemy = self.enemies.remove(index);
            self.sparks.push(AssaultSpark {
                x: enemy.x,
                lane: enemy.lane,
                life: 0.46,
                large: true,
            });
            self.shake = 0.16;
            self.combo += 1;
            self.score += if enemy.heavy { 40 } else { 20 } + self.combo.min(10) * 2;
            self.feedback = format!("命中！{} 连击，能量 +{}。", self.combo, self.score);
        }

        let mut hit = false;
        self.enemies.retain(|enemy| {
            if enemy.x < self.player_x + 0.04 {
                if enemy.lane == self.lane && self.jump <= 0. {
                    hit = true;
                }
                false
            } else {
                true
            }
        });
        if hit {
            self.shake = 0.22;
            self.sparks.push(AssaultSpark {
                x: self.player_x,
                lane: self.lane,
                life: 0.38,
                large: true,
            });
            self.lives = self.lives.saturating_sub(1);
            self.combo = 0;
            self.feedback = if self.lives == 0 {
                self.failed = true;
                "能量护盾耗尽！点重新出发再试一次。".into()
            } else {
                format!("被撞到了！还剩 {} 格护盾，换道或跳起来。", self.lives)
            };
        }
        self.redraw += dt;
        if self.redraw > 0.04 {
            self.redraw = 0.;
            true
        } else {
            hit
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlatformThingKind {
    Coin,
    Walker,
    Block,
    BounceMushroom,
    MovingPlatform,
}

#[derive(Clone)]
struct PlatformThing {
    x: f32,
    y: f32,
    kind: PlatformThingKind,
    phase: f32,
    squash: f32,
}

// A compact, original side-scrolling course. The course only moves while the
// player is walking, so the controls feel like a proper platform game instead
// of an auto-runner with a cosmetic left/right button.
struct PlatformGame {
    player_x: f32,
    player_y: f32,
    velocity_y: f32,
    distance: f32,
    walk_phase: f32,
    walk_timer: f32,
    walk_direction: i8,
    score: u32,
    coins: u32,
    lives: u8,
    jump_buffer: f32,
    invulnerable: f32,
    spawn_clock: f32,
    seed: u32,
    elapsed: f32,
    standing_platform: Option<f32>,
    redraw: f32,
    things: Vec<PlatformThing>,
    feedback: String,
    failed: bool,
    finished: bool,
}

impl PlatformGame {
    // The progress meter is expressed in metres, while the stage uses a
    // compact 0..1-ish screen coordinate system.
    fn camera_x(&self) -> f32 {
        self.distance * 0.015
    }

    fn new() -> Self {
        Self {
            player_x: 0.18,
            player_y: 0.,
            velocity_y: 0.,
            distance: 0.,
            walk_phase: 0.,
            walk_timer: 0.,
            walk_direction: 1,
            score: 0,
            coins: 0,
            lives: 3,
            jump_buffer: 0.,
            invulnerable: 0.,
            spawn_clock: 0.65,
            seed: 0,
            elapsed: 0.,
            standing_platform: None,
            redraw: 0.,
            // Start with a short, readable stretch of the real course so a
            // fresh game immediately shows its jumpable ledge, reward trail,
            // and first enemy instead of an empty sky behind the controls.
            things: vec![
                PlatformThing {
                    x: 0.50,
                    y: 0.28,
                    kind: PlatformThingKind::MovingPlatform,
                    phase: 0.,
                    squash: 0.,
                },
                PlatformThing {
                    x: 0.52,
                    y: 0.46,
                    kind: PlatformThingKind::Coin,
                    phase: 0.,
                    squash: 0.,
                },
                PlatformThing {
                    x: 0.60,
                    y: 0.48,
                    kind: PlatformThingKind::Coin,
                    phase: 0.,
                    squash: 0.,
                },
                PlatformThing {
                    x: 0.73,
                    y: 0.,
                    kind: PlatformThingKind::BounceMushroom,
                    phase: 0.,
                    squash: 0.,
                },
                PlatformThing {
                    x: 0.89,
                    y: 0.,
                    kind: PlatformThingKind::Walker,
                    phase: 0.,
                    squash: 0.,
                },
            ],
            feedback: "左右移动，点跳跃越过小怪和砖块！".into(),
            failed: false,
            finished: false,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn move_player(&mut self, direction: f32, dt: f32) -> bool {
        if self.failed || self.finished || dt <= 0. || direction.abs() < f32::EPSILON {
            return false;
        }
        let direction = direction.signum();
        let speed = if direction > 0. { 14. } else { 10. };
        let before = self.distance;
        self.distance = (self.distance + direction * dt * speed).clamp(0., 300.);
        if (self.distance - before).abs() < f32::EPSILON {
            return false;
        }
        self.walk_direction = direction as i8;
        self.walk_timer = 0.14;
        true
    }

    fn jump(&mut self) {
        if self.failed || self.finished {
            return;
        }
        if self.player_y <= 0.015 || self.standing_platform.is_some() {
            self.velocity_y = 1.34;
            self.standing_platform = None;
            self.jump_buffer = 0.;
            self.feedback = "跳！看准落点继续向前。".into();
        } else if self.velocity_y <= 0. && self.player_y < 0.18 {
            // A slightly early tap carries into the landing, which feels much
            // better on touch screens than requiring a perfect frame.
            self.jump_buffer = 0.14;
            self.feedback = "已记住跳跃，落地就会马上起跳。".into();
        }
    }

    fn spawn(&mut self) {
        let kind = if self.distance < 50. {
            PlatformThingKind::Coin
        } else if self.distance < 105. {
            match self.seed % 4 {
                0 | 1 | 3 => PlatformThingKind::Coin,
                _ => PlatformThingKind::Block,
            }
        } else if self.distance < 200. {
            match self.seed % 6 {
                0 | 1 => PlatformThingKind::Coin,
                2 | 4 => PlatformThingKind::BounceMushroom,
                3 => PlatformThingKind::Walker,
                _ => PlatformThingKind::Block,
            }
        } else {
            match self.seed % 7 {
                0 => PlatformThingKind::Coin,
                1 | 2 => PlatformThingKind::Walker,
                3 => PlatformThingKind::BounceMushroom,
                4 | 5 => PlatformThingKind::MovingPlatform,
                _ => PlatformThingKind::Block,
            }
        };
        let y = match kind {
            PlatformThingKind::Coin => {
                if self.seed % 3 == 0 {
                    0.14
                } else {
                    0.43
                }
            }
            PlatformThingKind::Walker | PlatformThingKind::BounceMushroom => 0.,
            PlatformThingKind::Block => 0.12,
            PlatformThingKind::MovingPlatform => 0.24,
        };
        self.things.push(PlatformThing {
            x: self.camera_x() + 1.12,
            y,
            kind,
            phase: self.seed as f32 * 0.71,
            squash: 0.,
        });
        self.seed += 1;
    }

    fn lose_life(&mut self, message: &str) {
        self.lives = self.lives.saturating_sub(1);
        self.player_x = 0.18;
        self.player_y = 0.;
        self.velocity_y = 0.;
        self.standing_platform = None;
        self.jump_buffer = 0.;
        self.invulnerable = 1.15;
        if self.lives == 0 {
            self.failed = true;
            self.feedback = "冒险暂停啦，点重新开始再闯一次！".into();
        } else {
            self.feedback = format!("{} 还剩 {} 颗爱心。", message, self.lives);
        }
    }

    fn advance(&mut self, dt: f32) -> bool {
        if self.failed || self.finished {
            return false;
        }
        self.elapsed += dt;
        self.walk_timer = (self.walk_timer - dt).max(0.);
        if self.walk_timer > 0. {
            self.walk_phase += dt * 18.;
        }
        self.invulnerable = (self.invulnerable - dt).max(0.);
        self.jump_buffer = (self.jump_buffer - dt).max(0.);
        for thing in &mut self.things {
            thing.squash = (thing.squash - dt * 4.8).max(0.);
            if thing.kind == PlatformThingKind::MovingPlatform {
                thing.y = 0.24 + (self.elapsed * 1.7 + thing.phase).sin() * 0.11;
            }
        }
        let mut supported = false;
        if let Some(world_x) = self.standing_platform {
            if let Some(thing) = self.things.iter().find(|thing| {
                thing.kind == PlatformThingKind::MovingPlatform && (thing.x - world_x).abs() < 0.001
            }) {
                let screen_x = thing.x - self.camera_x();
                if (screen_x - self.player_x).abs() < 0.13 {
                    self.player_y = thing.y + 0.10;
                    self.velocity_y = 0.;
                    supported = true;
                }
            }
        }
        if !supported {
            self.standing_platform = None;
            let before_y = self.player_y;
            self.velocity_y -= dt * 2.85;
            self.player_y += self.velocity_y * dt;
            let landed = if self.velocity_y <= 0. {
                let camera_x = self.camera_x();
                self.things
                    .iter_mut()
                    .find(|thing| {
                        thing.kind == PlatformThingKind::MovingPlatform
                            && (thing.x - camera_x - self.player_x).abs() < 0.13
                            && before_y >= thing.y + 0.10
                            && self.player_y <= thing.y + 0.10
                    })
                    .map(|thing| {
                        thing.squash = 0.85;
                        (thing.x, thing.y + 0.10)
                    })
            } else {
                None
            };
            if let Some((world_x, height)) = landed {
                self.player_y = height;
                self.velocity_y = 0.;
                self.standing_platform = Some(world_x);
                self.feedback = "落在移动蘑菇台上！看准下一次跳跃。".into();
            } else if self.player_y <= 0. {
                self.player_y = 0.;
                self.velocity_y = 0.;
                if self.jump_buffer > 0. {
                    self.velocity_y = 1.34;
                    self.jump_buffer = 0.;
                    self.feedback = "连跳成功！".into();
                }
            }
        }
        let spawn_x = self.camera_x() + 1.12;
        let spawn_clear = self.things.iter().all(|t| (t.x - spawn_x).abs() > 0.28);
        if spawn_clear {
            self.spawn_clock -= dt;
            if self.spawn_clock <= 0. {
                self.spawn();
                self.spawn_clock = if self.distance < 105. {
                    1.22
                } else {
                    (1.12 - self.distance / 1200.).max(0.68)
                };
            }
        }
        let mut danger = false;
        let mut bounce = false;
        let mut earned = 0;
        let camera_x = self.camera_x();
        let player_x = self.player_x;
        self.things.retain_mut(|thing| {
            let screen_x = thing.x - camera_x;
            let close = (screen_x - player_x).abs() < 0.085;
            match thing.kind {
                PlatformThingKind::Coin
                    if close && (self.player_y + 0.08 - thing.y).abs() < 0.20 =>
                {
                    earned += 1;
                    false
                }
                PlatformThingKind::Walker if close => {
                    if self.player_y > 0.14 && self.velocity_y <= 0.38 {
                        earned += 2;
                        false
                    } else {
                        danger = true;
                        false
                    }
                }
                PlatformThingKind::Block if close && self.player_y < 0.18 => {
                    danger = true;
                    false
                }
                PlatformThingKind::BounceMushroom if close && self.player_y < 0.10 => {
                    bounce = true;
                    thing.squash = 1.;
                    true
                }
                PlatformThingKind::BounceMushroom | PlatformThingKind::MovingPlatform => {
                    screen_x > -0.12
                }
                _ => screen_x > -0.12,
            }
        });
        if bounce {
            self.velocity_y = 1.88;
            self.standing_platform = None;
            self.feedback = "蘑菇弹跳！借力跃上高处，顺便收集金币。".into();
        }
        if earned > 0 {
            self.coins += earned;
            self.score += earned * 10;
            self.feedback = if earned >= 2 {
                "踩中小怪！获得 2 枚金币。".into()
            } else {
                "叮！收集到一枚金币。".into()
            };
        }
        if danger && self.invulnerable <= 0. {
            self.lose_life("碰到障碍啦！");
        }
        if self.distance >= 300. {
            self.finished = true;
            self.feedback = format!("到达终点旗帜！本关收集了 {} 枚金币。", self.coins);
            return true;
        }
        self.redraw += dt;
        if self.redraw >= 0.04 {
            self.redraw = 0.;
            true
        } else {
            danger || earned > 0
        }
    }
}

#[derive(Clone)]
struct TankEnemy {
    fire_clock: f32,
    warning: f32,
    x: i8,
    y: i8,
    direction: (i8, i8),
}

#[derive(Clone)]
struct TankBullet {
    x: f32,
    y: f32,
    dx: f32,
    dy: f32,
    friendly: bool,
}

const TANK_MAP_COUNT: u8 = 12;
const TANK_GRID_SIZE: i8 = 13;

struct TankGame {
    reserves: usize,
    defeated: usize,
    spawn_clock: f32,
    invulnerable: f32,
    player: (i8, i8),
    direction: (i8, i8),
    walls: Vec<(i8, i8)>,
    steel: Vec<(i8, i8)>,
    bushes: Vec<(i8, i8)>,
    map: u8,
    enemies: Vec<TankEnemy>,
    bullets: Vec<TankBullet>,
    lives: u8,
    score: u32,
    wave: u32,
    cooldown: f32,
    paused: bool,
    enemy_clock: f32,
    patrol_step: u32,
    redraw: f32,
    feedback: String,
    failed: bool,
}

impl TankGame {
    fn new() -> Self {
        let mut game = Self {
            reserves: 0,
            defeated: 0,
            spawn_clock: 0.,
            invulnerable: 1.5,
            player: (6, 10),
            direction: (0, -1),
            walls: vec![],
            steel: vec![],
            bushes: vec![],
            map: 0,
            enemies: vec![],
            bullets: vec![],
            lives: 3,
            score: 0,
            wave: 1,
            cooldown: 0.,
            paused: false,
            enemy_clock: 0.95,
            patrol_step: 0,
            redraw: 0.,
            feedback: "守住蓝色基地！用方向键移动，开火击退红坦克。".into(),
            failed: false,
        };
        game.load_map(0);
        game.spawn_wave();
        game
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn level_total(&self) -> usize {
        [10, 12, 14, 14, 16, 16, 18, 20, 20, 22, 24, 26][self.map as usize]
    }

    fn active_limit(&self) -> usize {
        [2, 3, 3, 3, 4, 4, 4, 4, 4, 4, 5, 5][self.map as usize]
    }

    fn spawn_wave(&mut self) {
        self.enemies.clear();
        self.reserves = self.level_total();
        self.defeated = 0;
        self.spawn_clock = 2.;
        for _ in 0..self.active_limit() {
            self.spawn_reinforcement();
        }
    }

    fn spawn_reinforcement(&mut self) {
        if self.reserves == 0 || self.enemies.len() >= self.active_limit() {
            return;
        }
        let positions = [(0, 0), (6, 0), (12, 0), (0, 4), (12, 4)];
        if let Some((x, y)) = positions.into_iter().find(|&(x, y)| {
            !self.blocked(x, y)
                && (x - self.player.0).abs() + (y - self.player.1).abs() > 1
                && !self
                    .enemies
                    .iter()
                    .any(|enemy| (enemy.x, enemy.y) == (x, y))
        }) {
            self.enemies.push(TankEnemy {
                fire_clock: 1.4 + self.enemies.len() as f32 * 0.65,
                warning: 0.,
                x,
                y,
                direction: (0, 1),
            });
            self.reserves -= 1;
        }
    }

    fn blocked(&self, x: i8, y: i8) -> bool {
        !(0..TANK_GRID_SIZE).contains(&x)
            || !(0..TANK_GRID_SIZE).contains(&y)
            || (x, y) == (6, 12)
            || self.walls.contains(&(x, y))
            || self.steel.contains(&(x, y))
    }

    fn load_map(&mut self, map: u8) {
        self.map = map % TANK_MAP_COUNT;
        let (walls, steel, bushes) = match self.map {
            0 => (
                vec![
                    (1, 1),
                    (2, 1),
                    (4, 1),
                    (5, 1),
                    (1, 3),
                    (2, 3),
                    (4, 3),
                    (5, 3),
                    (1, 5),
                    (5, 5),
                ],
                vec![(3, 1), (3, 3)],
                vec![(0, 2), (1, 2), (5, 4), (6, 4)],
            ),
            1 => (
                vec![
                    (0, 1),
                    (0, 2),
                    (2, 1),
                    (4, 1),
                    (6, 2),
                    (1, 4),
                    (2, 4),
                    (3, 4),
                    (5, 4),
                    (6, 4),
                ],
                vec![(2, 0), (2, 2), (4, 2), (5, 2)],
                vec![(1, 3), (2, 3), (4, 3), (5, 3)],
            ),
            2 => (
                vec![
                    (1, 0),
                    (5, 0),
                    (1, 2),
                    (2, 2),
                    (4, 2),
                    (5, 2),
                    (0, 4),
                    (6, 4),
                    (1, 5),
                    (5, 5),
                ],
                vec![(3, 1), (3, 2), (3, 3)],
                vec![(0, 1), (6, 1), (1, 3), (5, 3)],
            ),
            3 => (
                vec![
                    (1, 1),
                    (1, 2),
                    (1, 4),
                    (1, 5),
                    (5, 1),
                    (5, 2),
                    (5, 4),
                    (5, 5),
                ],
                vec![(3, 2), (3, 4)],
                vec![(0, 3), (1, 3), (5, 3), (6, 3)],
            ),
            4 => (
                vec![
                    (1, 1),
                    (2, 1),
                    (4, 1),
                    (5, 1),
                    (1, 5),
                    (2, 5),
                    (4, 5),
                    (5, 5),
                ],
                vec![(2, 3), (4, 3)],
                vec![(3, 1), (3, 2), (3, 4), (3, 5)],
            ),
            5 => (
                vec![(1, 1), (5, 1), (1, 3), (5, 3), (1, 5), (5, 5), (3, 3)],
                vec![(2, 2), (4, 2), (2, 4), (4, 4)],
                vec![(0, 3), (0, 4), (6, 3), (6, 4)],
            ),
            6 => (
                vec![
                    (1, 1),
                    (2, 1),
                    (3, 1),
                    (3, 3),
                    (4, 3),
                    (5, 3),
                    (1, 5),
                    (2, 5),
                ],
                vec![(4, 1), (2, 3), (3, 5)],
                vec![(0, 2), (1, 2), (5, 4), (6, 4)],
            ),
            7 => (
                vec![(1, 1), (5, 1), (1, 5), (5, 5), (3, 2), (3, 4)],
                vec![(2, 2), (4, 2), (2, 4), (4, 4)],
                vec![(2, 3), (3, 3), (4, 3), (0, 3), (6, 3)],
            ),
            8 => (
                vec![
                    (1, 1),
                    (5, 1),
                    (2, 2),
                    (4, 2),
                    (2, 4),
                    (4, 4),
                    (1, 5),
                    (5, 5),
                ],
                vec![(3, 2), (3, 4)],
                vec![(1, 3), (5, 3)],
            ),
            9 => (
                vec![
                    (2, 1),
                    (4, 1),
                    (2, 2),
                    (4, 2),
                    (2, 4),
                    (4, 4),
                    (2, 5),
                    (4, 5),
                ],
                vec![(0, 1), (6, 1), (0, 5), (6, 5)],
                vec![(0, 3), (6, 3)],
            ),
            10 => (
                vec![(1, 1), (2, 1), (4, 1), (5, 1), (1, 5), (5, 5)],
                vec![(3, 2), (1, 3), (5, 3), (3, 4)],
                vec![(1, 2), (5, 2), (1, 4), (5, 4)],
            ),
            11 => (
                vec![(1, 1), (5, 1), (1, 5), (5, 5)],
                vec![(2, 1), (4, 1), (2, 3), (4, 3), (2, 5), (4, 5)],
                vec![(1, 2), (5, 2), (1, 4), (5, 4)],
            ),
            _ => unreachable!("map index is reduced modulo TANK_MAP_COUNT"),
        };
        self.walls = walls;
        self.steel = steel;
        self.bushes = bushes;
        // Expand the earlier 7 x 7 level layouts into the confirmed 13 x 13
        // Battle City grid. Each authored terrain cell becomes a 2 x 2 block.
        let expand = |tiles: Vec<(i8, i8)>| {
            tiles
                .into_iter()
                .flat_map(|(x, y)| {
                    let xs = if x == 6 {
                        vec![12]
                    } else {
                        vec![x * 2, x * 2 + 1]
                    };
                    let ys = if y == 6 {
                        vec![12]
                    } else {
                        vec![y * 2, y * 2 + 1]
                    };
                    let mut expanded = Vec::new();
                    for expanded_x in xs {
                        for &expanded_y in &ys {
                            expanded.push((expanded_x, expanded_y));
                        }
                    }
                    expanded
                })
                .collect::<Vec<_>>()
        };
        self.walls = expand(std::mem::take(&mut self.walls));
        self.steel = expand(std::mem::take(&mut self.steel));
        self.bushes = expand(std::mem::take(&mut self.bushes));
        self.bushes
            .retain(|cell| !self.walls.contains(cell) && !self.steel.contains(cell));
        self.walls
            .retain(|cell| *cell != (6, 12) && *cell != (6, 10));
        self.steel
            .retain(|cell| *cell != (6, 12) && *cell != (6, 10));
        self.bushes
            .retain(|cell| *cell != (6, 12) && *cell != (6, 10));
        self.player = (6, 10);
        self.direction = (0, -1);
        self.bullets.clear();
        self.invulnerable = 1.5;
    }

    fn map_name(&self) -> &'static str {
        match self.map {
            0 => "红砖峡谷",
            1 => "灌木通道",
            2 => "钢墙要塞",
            3 => "双路突围",
            4 => "十字街区",
            5 => "环城包抄",
            6 => "曲线走廊",
            7 => "星形堡垒",
            8 => "风车岔路",
            9 => "曲径夹击",
            10 => "双翼包围",
            11 => "花环堡垒",
            _ => unreachable!("map index is reduced modulo TANK_MAP_COUNT"),
        }
    }

    fn retry_level(&mut self) {
        let wave = self.wave;
        let score = self.score;
        *self = Self::new();
        self.wave = wave;
        self.score = score;
        self.load_map(((wave - 1) % u32::from(TANK_MAP_COUNT)) as u8);
        self.spawn_wave();
        self.feedback = format!("重新挑战{}，护甲已补满！", self.map_name());
    }

    fn move_player(&mut self, dx: i8, dy: i8) {
        if self.failed || self.paused {
            return;
        }
        self.direction = (dx, dy);
        let (x, y) = (self.player.0 + dx, self.player.1 + dy);
        if !self.blocked(x, y)
            && !self
                .enemies
                .iter()
                .any(|enemy| (enemy.x, enemy.y) == (x, y))
        {
            self.player = (x, y);
            self.feedback = "履带前进，注意红坦克的炮口。".into();
        }
    }

    fn fire(&mut self) {
        if self.failed || self.paused || self.cooldown > 0. {
            return;
        }
        self.bullets.push(TankBullet {
            x: self.player.0 as f32 + 0.5,
            y: self.player.1 as f32 + 0.5,
            dx: self.direction.0 as f32,
            dy: self.direction.1 as f32,
            friendly: true,
        });
        self.cooldown = 0.28;
        self.feedback = "砰！炮弹已经出膛。".into();
    }

    fn advance(&mut self, dt: f32) -> bool {
        if self.failed || self.paused {
            return false;
        }
        let dt = dt.clamp(0., 0.4);
        self.invulnerable = (self.invulnerable - dt).max(0.);
        self.cooldown = (self.cooldown - dt).max(0.);
        self.enemy_clock -= dt;
        for bullet in &mut self.bullets {
            bullet.x += bullet.dx * dt * if bullet.friendly { 3.1 } else { 2.0 };
            bullet.y += bullet.dy * dt * if bullet.friendly { 3.1 } else { 2.0 };
        }
        let mut removed = vec![false; self.bullets.len()];
        let mut defeated = vec![];
        let mut player_hit = false;
        let mut broken_walls = vec![];
        for i in 0..self.bullets.len() {
            for j in (i + 1)..self.bullets.len() {
                if self.bullets[i].friendly != self.bullets[j].friendly
                    && (self.bullets[i].x - self.bullets[j].x).abs() < 0.45
                    && (self.bullets[i].y - self.bullets[j].y).abs() < 0.45
                {
                    removed[i] = true;
                    removed[j] = true;
                }
            }
        }
        for (bullet_index, bullet) in self.bullets.iter().enumerate() {
            if removed[bullet_index] {
                continue;
            }
            let cell = (bullet.x.floor() as i8, bullet.y.floor() as i8);
            if !bullet.friendly && cell == (6, 12) {
                removed[bullet_index] = true;
                self.failed = true;
                self.feedback = "基地被击中！守卫任务失败。".into();
                continue;
            }
            if self.blocked(cell.0, cell.1) {
                removed[bullet_index] = true;
                if self.walls.contains(&cell) {
                    broken_walls.push(cell);
                }
                continue;
            }
            if bullet.friendly {
                if let Some(enemy_index) = self
                    .enemies
                    .iter()
                    .position(|enemy| (enemy.x, enemy.y) == cell)
                {
                    removed[bullet_index] = true;
                    defeated.push(enemy_index);
                }
            } else if cell == (6, 12) {
                removed[bullet_index] = true;
                self.failed = true;
                self.feedback = "基地被击中！守卫任务失败。".into();
            } else if cell == self.player {
                removed[bullet_index] = true;
                player_hit = true;
            }
        }
        if !broken_walls.is_empty() {
            self.walls.retain(|w| !broken_walls.contains(w));
        }
        defeated.sort_unstable();
        defeated.dedup();
        for index in defeated.into_iter().rev() {
            self.enemies.remove(index);
            self.defeated += 1;
            self.score += 50;
            self.feedback = "命中红坦克！继续清理战场。".into();
        }
        self.bullets = self
            .bullets
            .drain(..)
            .enumerate()
            .filter_map(|(index, bullet)| {
                (!removed[index]
                    && (-0.2..(TANK_GRID_SIZE as f32 + 0.2)).contains(&bullet.x)
                    && (-0.2..(TANK_GRID_SIZE as f32 + 0.2)).contains(&bullet.y))
                .then_some(bullet)
            })
            .collect();
        if player_hit && self.invulnerable <= 0. {
            self.invulnerable = 2.5;
            self.lives = self.lives.saturating_sub(1);
            if self.lives == 0 {
                self.failed = true;
                self.feedback = "护甲耗尽！点「重试本关」继续挑战。".into();
            } else {
                self.player = (6, 10);
                self.feedback = format!("挨了一炮！还剩 {} 格护甲。", self.lives);
            }
        }
        // Fire on an independent rhythm. Warning locks the barrel and position;
        // stepping into a firing lane never triggers an instant aimed shot.
        for enemy in &mut self.enemies {
            if enemy.warning > 0. {
                enemy.warning = (enemy.warning - dt).max(0.);
                if enemy.warning == 0. {
                    self.bullets.push(TankBullet {
                        x: enemy.x as f32 + 0.5,
                        y: enemy.y as f32 + 0.5,
                        dx: enemy.direction.0 as f32,
                        dy: enemy.direction.1 as f32,
                        friendly: false,
                    });
                    enemy.fire_clock = 2.8;
                }
            } else {
                enemy.fire_clock -= dt;
                if enemy.fire_clock <= 0. {
                    enemy.warning = 0.9;
                }
            }
        }
        if self.enemy_clock <= 0. {
            self.enemy_clock = 0.95;
            self.patrol_step = self.patrol_step.wrapping_add(1);
            let walls = self.walls.clone();
            let steel = self.steel.clone();
            let mut positions: Vec<_> = self
                .enemies
                .iter()
                .map(|enemy| (enemy.x, enemy.y))
                .collect();
            for (index, enemy) in self.enemies.iter_mut().enumerate() {
                if enemy.warning > 0. || enemy.fire_clock >= 2.8 {
                    continue;
                }
                let choices: Vec<_> = [(0, -1), (1, 0), (0, 1), (-1, 0)]
                    .into_iter()
                    .filter(|&(dx, dy)| {
                        let next = (enemy.x + dx, enemy.y + dy);
                        (0..TANK_GRID_SIZE).contains(&next.0)
                            && (0..TANK_GRID_SIZE).contains(&next.1)
                            && !walls.contains(&next)
                            && !steel.contains(&next)
                            && next != self.player
                            && next != (6, 12)
                            && positions
                                .iter()
                                .enumerate()
                                .all(|(other, &position)| other == index || position != next)
                    })
                    .collect();
                if !choices.is_empty() {
                    let direction = choices
                        [(self.patrol_step as usize + self.wave as usize + index) % choices.len()];
                    enemy.direction = direction;
                    enemy.x += direction.0;
                    enemy.y += direction.1;
                    positions[index] = (enemy.x, enemy.y);
                }
            }
        }
        if self.failed {
            return true;
        }
        if self.reserves > 0 && self.enemies.len() < self.active_limit() {
            self.spawn_clock -= dt;
            if self.spawn_clock <= 0. {
                self.spawn_reinforcement();
                self.spawn_clock = 2.;
            }
        } else {
            self.spawn_clock = 2.;
        }
        if self.enemies.is_empty() && self.reserves == 0 {
            self.wave += 1;
            self.load_map(((self.wave - 1) % u32::from(TANK_MAP_COUNT)) as u8);
            self.lives = (self.lives + 1).min(3);
            self.cooldown = 0.;
            self.enemy_clock = 1.5;
            self.spawn_wave();
            self.feedback = format!(
                "进入{}：第 {} 关，补充一格护甲！",
                self.map_name(),
                self.wave
            );
        }
        self.redraw += dt;
        if self.redraw >= 0.05 {
            self.redraw = 0.;
            true
        } else {
            player_hit
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BubbleKind {
    Coral,
    Gold,
    Mint,
    Violet,
    Rainbow,
    Bomb,
}

#[derive(Clone)]
struct BubbleCell {
    col: i8,
    row: i8,
    kind: BubbleKind,
    rescue: bool,
}

#[derive(Clone)]
struct BubbleShot {
    x: f32,
    y: f32,
    dx: f32,
    kind: BubbleKind,
}

#[derive(Clone)]
struct BubblePop {
    position: Vec2,
    kind: BubbleKind,
    life: f32,
}

#[derive(Component)]
struct BubbleBoard;

struct BubbleGame {
    aim: Vec2,
    pops: Vec<BubblePop>,
    cells: Vec<BubbleCell>,
    shot: Option<BubbleShot>,
    next: BubbleKind,
    score: u32,
    level: u32,
    rescued: u8,
    rescue_goal: u8,
    misses: u8,
    shot_count: u32,
    redraw: f32,
    feedback: String,
    failed: bool,
}

impl BubbleGame {
    fn new() -> Self {
        let mut game = Self {
            aim: Vec2::new(0.5, 0.2),
            pops: vec![],
            cells: vec![],
            shot: None,
            next: BubbleKind::Coral,
            score: 0,
            level: 1,
            rescued: 0,
            rescue_goal: 3,
            misses: 0,
            shot_count: 0,
            redraw: 0.,
            feedback: "按住棋盘瞄准，松手发射；连到两个同色泡泡就能消除。".into(),
            failed: false,
        };
        game.seed_board();
        game
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn palette(index: u32) -> BubbleKind {
        match index % 4 {
            0 => BubbleKind::Coral,
            1 => BubbleKind::Gold,
            2 => BubbleKind::Mint,
            _ => BubbleKind::Violet,
        }
    }

    fn position(col: i8, row: i8) -> Vec2 {
        Vec2::new(
            0.12 + col as f32 * 0.12 + if row % 2 != 0 { 0.06 } else { 0. },
            0.12 + row as f32 * 0.105,
        )
    }

    fn seed_board(&mut self) {
        self.cells.clear();
        // The concept screen opens with a substantial canopy across the top,
        // so seed five staggered rows instead of leaving most of the board
        // empty on the first turn.
        for row in 0..if self.level == 1 { 5 } else { 6 } {
            for col in 0..7 {
                self.cells.push(BubbleCell {
                    col,
                    row,
                    kind: Self::palette(((col / 2 + row) % 4) as u32),
                    rescue: row == 4 && matches!(col, 1 | 3 | 5),
                });
            }
        }
    }

    fn kind_after_shot(&self) -> BubbleKind {
        if self.shot_count > 0 && self.shot_count % 6 == 0 {
            return BubbleKind::Rainbow;
        }
        let mut kinds = Vec::new();
        for cell in &self.cells {
            if !kinds.contains(&cell.kind) {
                kinds.push(cell.kind);
            }
        }
        if kinds.is_empty() {
            BubbleKind::Coral
        } else {
            kinds[self.shot_count as usize % kinds.len()]
        }
    }

    fn shot_toward(&self, target: Vec2) -> BubbleShot {
        let vertical = (0.89 - target.y).max(0.16);
        BubbleShot {
            x: 0.5,
            y: 0.89,
            dx: ((target.x - 0.5) / vertical * 0.65).clamp(-1.3, 1.3),
            kind: self.next,
        }
    }

    fn move_shot(shot: &mut BubbleShot, dt: f32) {
        shot.x += shot.dx * dt;
        shot.y -= 0.65 * dt;
        if shot.x < 0.06 {
            shot.x = 0.12 - shot.x;
            shot.dx = shot.dx.abs();
        }
        if shot.x > 0.94 {
            shot.x = 1.88 - shot.x;
            shot.dx = -shot.dx.abs();
        }
    }

    fn contact(&self, shot: &BubbleShot) -> bool {
        shot.y <= 0.12
            || self.cells.iter().any(|cell| {
                Self::position(cell.col, cell.row).distance(Vec2::new(shot.x, shot.y)) <= 0.114
            })
    }

    fn trajectory(&self) -> Vec<Vec2> {
        let mut shot = self.shot_toward(self.aim);
        let mut dots = Vec::new();
        for i in 0..180 {
            Self::move_shot(&mut shot, 1. / 120.);
            if i % 6 == 0 {
                dots.push(Vec2::new(shot.x, shot.y));
            }
            if self.contact(&shot) {
                break;
            }
        }
        dots
    }

    fn recommended_aim(&self) -> Option<Vec2> {
        let mut fallback = None;
        for i in 0..81 {
            let dx = -1.3 + i as f32 * 2.6 / 80.;
            let target = Vec2::new(0.5 + dx * 0.16 / 0.65, 0.73);
            let mut shot = self.shot_toward(target);
            for _ in 0..180 {
                Self::move_shot(&mut shot, 1. / 120.);
                if self.contact(&shot) {
                    if let Some(index) = self.cells.iter().position(|cell| {
                        Self::position(cell.col, cell.row).distance(Vec2::new(shot.x, shot.y))
                            <= 0.114
                    }) {
                        if self.cells[index].kind == self.next
                            || matches!(self.next, BubbleKind::Rainbow | BubbleKind::Bomb)
                        {
                            if self.same_cluster(index).len() >= 2 {
                                return Some(target);
                            }
                            fallback = Some(target);
                        }
                    }
                    break;
                }
            }
        }
        fallback
    }

    fn shoot(&mut self, target: Vec2) {
        if self.failed || self.shot.is_some() {
            return;
        }
        self.aim = target;
        self.shot = Some(self.shot_toward(target));
        self.shot_count += 1;
    }

    fn vacant_nearest(&self, point: Vec2) -> (i8, i8) {
        let mut best = (3, 7);
        let mut distance = f32::INFINITY;
        for row in 0..13 {
            for col in 0..7 {
                if self
                    .cells
                    .iter()
                    .any(|cell| cell.col == col && cell.row == row)
                {
                    continue;
                }
                let p = Self::position(col, row);
                let d = p.distance_squared(point);
                if d < distance {
                    distance = d;
                    best = (col, row);
                }
            }
        }
        best
    }

    fn touching(&self, index: usize) -> Vec<usize> {
        let origin = Self::position(self.cells[index].col, self.cells[index].row);
        self.cells
            .iter()
            .enumerate()
            .filter_map(|(other, cell)| {
                (other != index && Self::position(cell.col, cell.row).distance(origin) < 0.137)
                    .then_some(other)
            })
            .collect()
    }

    fn same_cluster(&self, start: usize) -> Vec<usize> {
        let kind = self.cells[start].kind;
        let mut seen = vec![start];
        let mut cursor = 0;
        while cursor < seen.len() {
            let index = seen[cursor];
            for next in self.touching(index) {
                if self.cells[next].kind == kind && !seen.contains(&next) {
                    seen.push(next);
                }
            }
            cursor += 1;
        }
        seen
    }

    fn remove_indexes(&mut self, indexes: &[usize]) -> usize {
        let mut sorted = indexes.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        let rescued_now = sorted
            .iter()
            .filter(|&&index| self.cells[index].rescue)
            .count() as u8;
        self.rescued = self
            .rescued
            .saturating_add(rescued_now)
            .min(self.rescue_goal);
        if rescued_now > 0 {
            self.score += u32::from(rescued_now) * 60;
        }
        for index in sorted.iter().rev() {
            let cell = self.cells.remove(*index);
            self.pops.push(BubblePop {
                position: Self::position(cell.col, cell.row),
                kind: cell.kind,
                life: 0.65,
            });
        }
        sorted.len()
    }

    fn drop_unanchored(&mut self) -> usize {
        let mut anchored: Vec<usize> = self
            .cells
            .iter()
            .enumerate()
            .filter_map(|(index, cell)| (cell.row == 0).then_some(index))
            .collect();
        let mut cursor = 0;
        while cursor < anchored.len() {
            let index = anchored[cursor];
            for next in self.touching(index) {
                if !anchored.contains(&next) {
                    anchored.push(next);
                }
            }
            cursor += 1;
        }
        let dropped: Vec<_> = (0..self.cells.len())
            .filter(|index| !anchored.contains(index))
            .collect();
        self.remove_indexes(&dropped)
    }

    fn settle(&mut self, shot: BubbleShot) {
        let rescued_before = self.rescued;
        let (col, row) = self.vacant_nearest(Vec2::new(shot.x, shot.y));
        let mut kind = shot.kind;
        if kind == BubbleKind::Rainbow {
            if let Some(neighbor) = self.cells.iter().find(|cell| {
                Self::position(cell.col, cell.row).distance(Self::position(col, row)) < 0.137
                    && matches!(
                        cell.kind,
                        BubbleKind::Coral
                            | BubbleKind::Gold
                            | BubbleKind::Mint
                            | BubbleKind::Violet
                    )
            }) {
                kind = neighbor.kind;
            } else {
                kind = BubbleKind::Coral;
            }
        }
        self.cells.push(BubbleCell {
            col,
            row,
            kind,
            rescue: false,
        });
        let placed = self.cells.len() - 1;
        let removed = if shot.kind == BubbleKind::Bomb {
            let center = Self::position(col, row);
            let bombed: Vec<_> = self
                .cells
                .iter()
                .enumerate()
                .filter_map(|(index, cell)| {
                    (Self::position(cell.col, cell.row).distance(center) < 0.20).then_some(index)
                })
                .collect();
            self.remove_indexes(&bombed)
        } else {
            let cluster = self.same_cluster(placed);
            if cluster.len() >= 3 {
                self.remove_indexes(&cluster)
            } else {
                0
            }
        };
        if removed > 0 {
            let dropped = self.drop_unanchored();
            self.score += removed as u32 * 12 + dropped as u32 * 18;
            self.misses = 0;
            self.feedback = if dropped > 0 {
                format!("爆开 {} 个，掉落 {} 个！", removed, dropped)
            } else {
                format!("连消 {} 个泡泡！", removed)
            };
        } else {
            self.misses = (self.misses + 1).min(8);
            self.feedback = if self.level == 1 {
                "慢慢瞄准，第一关不会下压。".into()
            } else {
                format!("再连一个同色泡泡！距离下移还有 {} 次", 8 - self.misses)
            };
            if self.misses >= 8 && self.level > 1 {
                self.misses = 0;
                for cell in &mut self.cells {
                    cell.row += 1;
                }
                for col in 0..7 {
                    if col != 2 {
                        self.cells.push(BubbleCell {
                            col,
                            row: 0,
                            kind: Self::palette(self.shot_count + col as u32),
                            rescue: false,
                        });
                    }
                }
                self.feedback = "泡泡墙下压了，小心！".into();
            }
        }
        if self.cells.is_empty() {
            self.level += 1;
            self.rescued = 0;
            self.seed_board();
            self.feedback = format!("第 {} 关！新的彩虹泡泡来了。", self.level);
        } else if self.rescued > rescued_before {
            self.feedback = format!(
                "救出目标泡泡！救援进度 {}/{}",
                self.rescued, self.rescue_goal
            );
        }
        self.next = self.kind_after_shot();
        if self.cells.iter().any(|cell| cell.row >= 7) {
            self.failed = true;
            self.feedback = "泡泡压到底了，重新挑战吧！".into();
        }
    }

    fn advance(&mut self, dt: f32) -> bool {
        let dt = dt.min(0.05);
        let had_pops = !self.pops.is_empty();
        for pop in &mut self.pops {
            pop.life -= dt;
        }
        self.pops.retain(|pop| pop.life > 0.);
        if self.shot.is_none() && self.pops.is_empty() {
            return had_pops;
        }
        // Small substeps keep the visible aiming guide and live collisions identical.
        let steps = (dt / (1. / 120.)).ceil().max(1.) as usize;
        let mut settled = false;
        for _ in 0..steps {
            if let Some(mut shot) = self.shot.take() {
                Self::move_shot(&mut shot, dt / steps as f32);
                if self.contact(&shot) {
                    self.settle(shot);
                    settled = true;
                    break;
                }
                self.shot = Some(shot);
            }
        }
        self.redraw += dt;
        if self.redraw >= 1. / 60. || settled {
            self.redraw = 0.;
            true
        } else {
            false
        }
    }
}

#[derive(Component)]
struct BomberBoard {
    first_column: i8,
    visible_columns: i8,
}

const BOMBER_COLUMNS: i8 = 17;
const BOMBER_ROWS: i8 = 9;
const BOMBER_MAX_ROUNDS: u32 = 10;

#[derive(Clone, Copy, PartialEq, Eq)]
enum BomberBehavior {
    Patrol,
    Chase,
    Flank,
}

#[derive(Clone)]
struct BomberEnemy {
    visual: Vec2,
    x: i8,
    y: i8,
    step: u8,
    kind: u8,
}
#[derive(Clone)]
struct WaterBomb {
    x: i8,
    y: i8,
    fuse: f32,
    range: i8,
}
#[derive(Clone)]
struct WaterBlast {
    x: i8,
    y: i8,
    life: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BomberPickupKind {
    Range,
    Capacity,
    Heart,
}

#[derive(Clone)]
struct BomberPickup {
    x: i8,
    y: i8,
    kind: BomberPickupKind,
}

struct BomberGame {
    visual_player: Vec2,
    invulnerable: f32,
    started: bool,
    player: (i8, i8),
    bricks: Vec<(i8, i8)>,
    bushes: Vec<(i8, i8)>,
    pots: Vec<(i8, i8)>,
    enemies: Vec<BomberEnemy>,
    bombs: Vec<WaterBomb>,
    blasts: Vec<WaterBlast>,
    pickups: Vec<BomberPickup>,
    bomb_capacity: usize,
    blast_range: i8,
    lives: u8,
    score: u32,
    round: u32,
    remaining: f32,
    paused: bool,
    won: bool,
    enemy_clock: f32,
    redraw: f32,
    feedback: String,
    failed: bool,
    round_entry_score: u32,
    round_pots: u8,
    round_hits: u8,
    round_best_blast: u8,
    round_chains: u8,
    clear_wait: f32,
    total_stars: u8,
    last_move: (i8, i8),
}

impl BomberGame {
    fn new() -> Self {
        let mut game = Self {
            player: (2, 8),
            visual_player: Vec2::new(2., 8.),
            invulnerable: 0.,
            started: false,
            bricks: vec![],
            enemies: vec![],
            bombs: vec![],
            blasts: vec![],
            pickups: vec![],
            bomb_capacity: 2,
            blast_range: 2,
            lives: 3,
            score: 0,
            round: 1,
            remaining: 156.,
            paused: false,
            won: false,
            bushes: vec![],
            pots: vec![],
            enemy_clock: 1.2,
            redraw: 0.,
            feedback: "放下水泡后离开蓝色爆炸范围，再炸开花盆找强化道具。".into(),
            failed: false,
            round_entry_score: 0,
            round_pots: 0,
            round_hits: 0,
            round_best_blast: 0,
            round_chains: 0,
            clear_wait: 0.,
            total_stars: 0,
            last_move: (1, 0),
        };
        game.load_round();
        game
    }
    fn reset(&mut self) {
        if self.failed {
            // Retry the lost round rather than throwing away the whole run.
            self.score = self.round_entry_score;
            self.failed = false;
            self.won = false;
            self.lives = 3;
            self.load_round();
            self.feedback = format!("重试第 {} 关：{}", self.round, self.goal_text());
        } else {
            *self = Self::new();
        }
    }
    fn goal_text(&self) -> &'static str {
        match (self.round - 1) % 5 {
            0 => "炸通路线，清空小怪",
            1 => "奖励挑战：炸开两个花盆",
            2 => "奖励挑战：触发一次连锁爆破",
            3 => "奖励挑战：保持无伤通关",
            _ => "奖励挑战：一次水花击中两个小怪",
        }
    }
    fn goal_complete(&self) -> bool {
        match (self.round - 1) % 5 {
            0 => true,
            1 => self.round_pots >= 2,
            2 => self.round_chains > 0,
            3 => self.round_hits == 0,
            _ => self.round_best_blast >= 2,
        }
    }
    fn behavior(&self, kind: u8) -> BomberBehavior {
        if self.round == 1 {
            return BomberBehavior::Patrol;
        }
        match kind % 3 {
            0 => BomberBehavior::Patrol,
            1 => BomberBehavior::Chase,
            _ if self.round >= 3 => BomberBehavior::Flank,
            _ => BomberBehavior::Patrol,
        }
    }
    fn walk_distances(
        &self,
        target: (i8, i8),
    ) -> [[u16; BOMBER_COLUMNS as usize]; BOMBER_ROWS as usize] {
        let mut distances = [[u16::MAX; BOMBER_COLUMNS as usize]; BOMBER_ROWS as usize];
        let target = if self.solid(target.0, target.1) {
            self.player
        } else {
            target
        };
        distances[target.1 as usize][target.0 as usize] = 0;
        let mut queue = vec![target];
        let mut cursor = 0;
        while cursor < queue.len() {
            let (x, y) = queue[cursor];
            cursor += 1;
            for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                let point = (x + dx, y + dy);
                if self.solid(point.0, point.1) || self.bombs.iter().any(|b| (b.x, b.y) == point) {
                    continue;
                }
                if distances[point.1 as usize][point.0 as usize] == u16::MAX {
                    distances[point.1 as usize][point.0 as usize] =
                        distances[y as usize][x as usize] + 1;
                    queue.push(point);
                }
            }
        }
        distances
    }
    fn solid(&self, x: i8, y: i8) -> bool {
        !(0..BOMBER_COLUMNS).contains(&x)
            || !(0..BOMBER_ROWS).contains(&y)
            || (x % 2 == 1 && y % 2 == 1)
            || self.bricks.contains(&(x, y))
            || self.bushes.contains(&(x, y))
            || self.pots.contains(&(x, y))
    }
    fn load_round(&mut self) {
        self.round_entry_score = self.score;
        self.round_pots = 0;
        self.round_hits = 0;
        self.round_best_blast = 0;
        self.round_chains = 0;
        self.clear_wait = 0.;
        self.last_move = (1, 0);
        self.feedback = format!("第 {} 关：{}", self.round, self.goal_text());
        self.bushes.clear();
        self.pots.clear();
        self.bricks.clear();
        for y in 0..BOMBER_ROWS {
            for x in 0..BOMBER_COLUMNS {
                let reserved = (x - 2).abs() + (y - 8).abs() <= 2
                    || (x - 15).abs() + y <= 2
                    || (x - 14).abs() + (y - 4).abs() <= 1
                    || (x - 16).abs() + (y - 8).abs() <= 1;
                let density = (2 + ((self.round.saturating_sub(1) / 3) as i16)).min(5);
                let scattered = (x as i16 * 7 + y as i16 * 11 + (self.round % 9) as i16 * 3)
                    .rem_euclid(9)
                    < density;
                if scattered && !reserved && !(x % 2 == 1 && y % 2 == 1) {
                    self.bricks.push((x, y));
                }
            }
        }
        self.bushes = [
            (5, 2),
            (6, 5),
            (2, 6),
            (11, 2),
            (12, 6),
            (8, 4),
            (8, 7),
            (3, 2),
            (14, 6),
            (9, 0),
        ]
        .into_iter()
        .take(6 + ((self.round.saturating_sub(1) / 2) as usize).min(4))
        .filter(|(x, y)| !self.solid(*x, *y) && (*x, *y) != (2, 8))
        .collect();
        self.pots = [
            (3, 4),
            (6, 7),
            (10, 4),
            (13, 5),
            (4, 1),
            (9, 5),
            (15, 6),
            (7, 2),
        ]
        .into_iter()
        .take(4 + ((self.round.saturating_sub(1) / 2) as usize).min(4))
        .filter(|(x, y)| !self.solid(*x, *y) && (*x, *y) != (2, 8))
        .collect();
        self.player = (2, 8);
        self.visual_player = Vec2::new(2., 8.);
        self.started = false;
        self.invulnerable = 2.;
        self.enemy_clock = 1.2;
        self.remaining = (156. - self.round.saturating_sub(1) as f32 * 5.).max(105.);
        self.paused = false;
        self.bombs.clear();
        self.blasts.clear();
        self.pickups.clear();
        let mut spawn_points: Vec<_> = (0..BOMBER_ROWS)
            .flat_map(|y| (0..BOMBER_COLUMNS).map(move |x| (x, y)))
            .filter(|(x, y)| {
                (x - self.player.0).abs() + (y - self.player.1).abs() >= 7 && !self.solid(*x, *y)
            })
            .collect();
        spawn_points.sort_by_key(|(x, y)| {
            (i32::from(*x) * 13 + i32::from(*y) * 7 + self.round as i32 * 11).rem_euclid(31)
        });
        self.enemies = spawn_points
            .into_iter()
            .take((6 + self.round as usize).min(14))
            .enumerate()
            .map(|(step, (x, y))| BomberEnemy {
                visual: Vec2::new(x as f32, y as f32),
                x,
                y,
                step: step as u8,
                kind: (step % 7) as u8,
            })
            .collect();
    }
    fn move_player(&mut self, dx: i8, dy: i8) {
        if self.failed || self.paused || self.won || self.clear_wait > 0. {
            return;
        }
        if dx.abs() + dy.abs() != 1 {
            return;
        }
        let next = (self.player.0 + dx, self.player.1 + dy);
        if !self.solid(next.0, next.1) && !self.bombs.iter().any(|bomb| (bomb.x, bomb.y) == next) {
            self.started = true;
            self.last_move = (dx, dy);
            self.player = next;
            self.collect_pickup();
        }
    }
    fn collect_pickup(&mut self) {
        let Some(index) = self
            .pickups
            .iter()
            .position(|pickup| (pickup.x, pickup.y) == self.player)
        else {
            return;
        };
        let pickup = self.pickups.remove(index);
        match pickup.kind {
            BomberPickupKind::Range if self.blast_range < 4 => {
                self.blast_range += 1;
                self.feedback = format!("爆破范围提升到 {} 格！", self.blast_range);
            }
            BomberPickupKind::Capacity if self.bomb_capacity < 4 => {
                self.bomb_capacity += 1;
                self.feedback = format!("水泡容量提升到 {} 颗！", self.bomb_capacity);
            }
            BomberPickupKind::Heart if self.lives < 3 => {
                self.lives += 1;
                self.feedback = "捡到爱心水泡，恢复 1 条命！".into();
            }
            _ => {
                self.score += 100;
                self.feedback = "道具已满，转化为 100 分！".into();
            }
        }
    }
    fn place_bomb(&mut self) {
        if self.failed
            || self.paused
            || self.won
            || self.clear_wait > 0.
            || self.bombs.len() >= self.bomb_capacity
            || self
                .bombs
                .iter()
                .any(|bomb| (bomb.x, bomb.y) == self.player)
        {
            return;
        }
        self.started = true;
        self.bombs.push(WaterBomb {
            x: self.player.0,
            y: self.player.1,
            fuse: 2.2,
            range: self.blast_range,
        });
        self.feedback = "水泡 2 秒后爆开！离开蓝色爆炸范围，连锁爆破还能加分。".into();
    }
    fn blast_cells(&self, bomb: &WaterBomb) -> Vec<(i8, i8)> {
        let mut cells = vec![(bomb.x, bomb.y)];
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            for distance in 1..=bomb.range {
                let point = (bomb.x + dx * distance, bomb.y + dy * distance);
                if !(0..BOMBER_COLUMNS).contains(&point.0)
                    || !(0..BOMBER_ROWS).contains(&point.1)
                    || (point.0 % 2 == 1 && point.1 % 2 == 1)
                {
                    break;
                }
                cells.push(point);
                if self.bricks.contains(&point)
                    || self.pots.contains(&point)
                    || self.bushes.contains(&point)
                    || self.bombs.iter().any(|other| (other.x, other.y) == point)
                {
                    break;
                }
            }
        }
        cells
    }
    fn explode(&mut self, bomb: WaterBomb) {
        let cells = self.blast_cells(&bomb);
        // Blasts can trigger nearby bombs, setting up quick chain reactions.
        for chained in &mut self.bombs {
            if cells.contains(&(chained.x, chained.y)) {
                chained.fuse = 0.;
            }
        }
        let destroyed: Vec<_> = cells
            .iter()
            .copied()
            .filter(|cell| self.bricks.contains(cell))
            .collect();
        self.bricks.retain(|brick| !destroyed.contains(brick));
        let destroyed_pots: Vec<_> = cells
            .iter()
            .copied()
            .filter(|cell| self.pots.contains(cell))
            .collect();
        let pots_destroyed = destroyed_pots.len();
        self.round_pots = self.round_pots.saturating_add(pots_destroyed as u8);
        self.pots.retain(|pot| !cells.contains(pot));
        for (x, y) in destroyed_pots {
            // Every pot rewards exploration; hearts help a struggling player.
            let kind = if self.lives < 3 {
                BomberPickupKind::Heart
            } else if (i16::from(x) + i16::from(y) + self.round as i16) % 2 == 0 {
                BomberPickupKind::Range
            } else {
                BomberPickupKind::Capacity
            };
            self.pickups.push(BomberPickup { x, y, kind });
        }
        let defeated: Vec<_> = self
            .enemies
            .iter()
            .enumerate()
            .filter_map(|(index, enemy)| cells.contains(&(enemy.x, enemy.y)).then_some(index))
            .collect();
        self.round_best_blast = self.round_best_blast.max(defeated.len() as u8);
        for index in defeated.iter().rev() {
            self.enemies.remove(*index);
        }
        self.score +=
            destroyed.len() as u32 * 8 + pots_destroyed as u32 * 20 + defeated.len() as u32 * 60;
        self.blasts.extend(
            cells
                .into_iter()
                .map(|(x, y)| WaterBlast { x, y, life: 0.46 }),
        );
        if !defeated.is_empty() {
            self.feedback = format!("水花击中 {} 个小怪！", defeated.len());
        }
    }
    fn move_enemies(&mut self) {
        let chase_distance = self.walk_distances(self.player);
        let flank_target = (
            self.player.0 + self.last_move.0 * 2,
            self.player.1 + self.last_move.1 * 2,
        );
        let flank_distance = self.walk_distances(flank_target);
        let danger: Vec<_> = self
            .bombs
            .iter()
            .filter(|b| b.fuse <= 0.65)
            .flat_map(|b| self.blast_cells(b))
            .collect();
        for index in 0..self.enemies.len() {
            let enemy = &self.enemies[index];
            let origin = (enemy.x, enemy.y);
            if origin == self.player {
                continue;
            }
            let behavior = self.behavior(enemy.kind);
            let heading = enemy.step as usize % 4;
            let directions = [(1, 0), (0, 1), (-1, 0), (0, -1)];
            let mut options = Vec::new();
            for turn in [0, 1, 3, 2] {
                let heading = (heading + turn) % 4;
                let (dx, dy) = directions[heading];
                let point = (origin.0 + dx, origin.1 + dy);
                if !self.solid(point.0, point.1)
                    && !self.bombs.iter().any(|b| (b.x, b.y) == point)
                    && !self
                        .enemies
                        .iter()
                        .enumerate()
                        .any(|(other, e)| other != index && (e.x, e.y) == point)
                    && !self.blasts.iter().any(|b| (b.x, b.y) == point)
                {
                    options.push((point, heading));
                }
            }
            if self.round >= 5
                && behavior == BomberBehavior::Flank
                && options.iter().any(|(p, _)| !danger.contains(p))
            {
                options.retain(|(p, _)| !danger.contains(p));
            }
            let near = (origin.0 - self.player.0).abs() + (origin.1 - self.player.1).abs() <= 6;
            if behavior == BomberBehavior::Chase && near {
                options.sort_by_key(|((x, y), _)| chase_distance[*y as usize][*x as usize]);
            } else if behavior == BomberBehavior::Flank {
                options.sort_by_key(|((x, y), _)| flank_distance[*y as usize][*x as usize]);
            }
            if let Some(&((x, y), heading)) = options.first() {
                let enemy = &mut self.enemies[index];
                enemy.x = x;
                enemy.y = y;
                enemy.step = heading as u8;
            }
        }
    }
    fn lose_life(&mut self) {
        if self.invulnerable > 0. || self.failed {
            return;
        }
        self.round_hits = self.round_hits.saturating_add(1);
        self.invulnerable = 2.5;
        self.lives = self.lives.saturating_sub(1);
        self.player = (2, 8);
        self.visual_player = Vec2::new(2., 8.);
        if self.lives == 0 {
            self.failed = true;
            self.feedback = "被水柱卷走啦！重新挑战吧。".into();
        } else {
            self.feedback = format!("小心水柱！还剩 {} 条命。", self.lives);
        }
    }
    fn advance(&mut self, dt: f32) -> bool {
        if self.failed || self.paused || self.won || !self.started {
            return false;
        }
        let dt = dt.min(0.05);
        if self.clear_wait > 0. {
            self.clear_wait = (self.clear_wait - dt).max(0.);
            if self.clear_wait == 0. {
                self.round += 1;
                self.load_round();
            }
            return true;
        }
        self.remaining = (self.remaining - dt).max(0.);
        if self.remaining == 0. {
            self.failed = true;
            self.feedback = "时间到！再试一次，争取拿到三星。".into();
            return true;
        }
        self.invulnerable = (self.invulnerable - dt).max(0.);
        let target = Vec2::new(self.player.0 as f32, self.player.1 as f32);
        self.visual_player = self.visual_player.lerp(target, (dt * 15.).min(1.));
        for enemy in &mut self.enemies {
            enemy.visual = enemy
                .visual
                .lerp(Vec2::new(enemy.x as f32, enemy.y as f32), (dt * 9.).min(1.));
        }
        for bomb in &mut self.bombs {
            bomb.fuse -= dt;
        }
        let mut detonations = 0;
        while let Some(index) = self.bombs.iter().position(|bomb| bomb.fuse <= 0.) {
            let bomb = self.bombs.remove(index);
            self.explode(bomb);
            detonations += 1;
        }
        if detonations > 1 {
            self.round_chains = self.round_chains.saturating_add(1);
            // The first chain each round rewards planning with a free upgrade.
            if self.round_chains == 1 {
                if self.blast_range < 4 {
                    self.blast_range += 1;
                } else if self.bomb_capacity < 4 {
                    self.bomb_capacity += 1;
                }
            }
            let bonus = (detonations as u32 - 1) * 100;
            self.score += bonus;
            self.feedback = format!("连锁爆破 ×{}！额外奖励 +{} 分", detonations, bonus);
        }
        self.collect_pickup();
        for blast in &mut self.blasts {
            blast.life -= dt;
        }
        self.blasts.retain(|blast| blast.life > 0.);
        if self
            .blasts
            .iter()
            .any(|blast| (blast.x, blast.y) == self.player)
        {
            self.lose_life();
        }
        self.enemy_clock -= dt;
        if self.enemy_clock <= 0. {
            self.enemy_clock = (1.30 - self.round as f32 * 0.065).max(0.65);
            self.move_enemies();
        }
        // Water remains dangerous for its entire visible lifetime, including
        // to monsters that enter after the original detonation.
        let before = self.enemies.len();
        self.enemies.retain(|enemy| {
            !self
                .blasts
                .iter()
                .any(|blast| (blast.x, blast.y) == (enemy.x, enemy.y))
        });
        let defeated = before - self.enemies.len();
        if defeated > 0 {
            self.round_best_blast = self.round_best_blast.max(defeated as u8);
            self.score += defeated as u32 * 60;
            self.feedback = format!("水花击中 {} 个小怪！", defeated);
        }
        if self
            .enemies
            .iter()
            .any(|enemy| (enemy.x, enemy.y) == self.player)
        {
            self.lose_life();
        }
        if self.enemies.is_empty() && !self.failed {
            let stars = 1 + u8::from(self.lives >= 2) + u8::from(self.goal_complete());
            self.total_stars = self.total_stars.saturating_add(stars);
            self.score += u32::from(stars) * 100;
            self.lives = (self.lives + 1).min(3);
            self.bombs.clear();
            self.blasts.clear();
            if self.round >= BOMBER_MAX_ROUNDS {
                self.won = true;
                self.feedback = format!("十关通关！共拿到 {} 颗星！", self.total_stars);
            } else {
                self.clear_wait = 1.1;
                self.feedback = format!(
                    "第 {} 关完成 · {} 星！补充爱心，准备下一关",
                    self.round, stars
                );
            }
        }
        self.redraw += dt;
        if self.redraw >= 1. / 60. {
            self.redraw = 0.;
            true
        } else {
            detonations > 0
        }
    }
}

#[derive(Clone)]
struct Fruit {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    kind: u8,
    bomb: bool,
}

#[derive(Clone)]
struct FruitSlice {
    x: f32,
    y: f32,
    kind: u8,
    life: f32,
    /// The two halves fly apart perpendicular to the player's stroke. Keeping
    /// this with the effect makes the cut readable even after the fruit body
    /// has been removed from the board.
    split: Vec2,
    /// The swipe direction itself is drawn as a dotted blade trail.
    slash: Vec2,
    /// Only the first fruit in a stroke carries the floating score label.
    score: u32,
}

struct FruitGame {
    fruits: Vec<Fruit>,
    slices: Vec<FruitSlice>,
    score: u32,
    best_score: u32,
    combo: u32,
    best_combo: u32,
    combo_clock: f32,
    lives: u8,
    spawn_clock: f32,
    wave: u32,
    stage: u32,
    stage_progress: u32,
    stage_target: u32,
    time_left: f32,
    freeze_left: f32,
    double_left: f32,
    freeze_charges: u8,
    double_charges: u8,
    clear_charges: u8,
    redraw: f32,
    hit_flash: f32,
    feedback: String,
    failed: bool,
}

impl FruitGame {
    fn new() -> Self {
        Self {
            fruits: vec![],
            slices: vec![],
            score: 0,
            best_score: 0,
            combo: 0,
            best_combo: 0,
            combo_clock: 0.,
            lives: 3,
            spawn_clock: 0.15,
            wave: 0,
            stage: 1,
            stage_progress: 0,
            stage_target: 8,
            time_left: 30.,
            freeze_left: 0.,
            double_left: 0.,
            freeze_charges: 2,
            double_charges: 2,
            clear_charges: 1,
            redraw: 0.,
            hit_flash: 0.,
            feedback: "划动切水果".into(),
            failed: false,
        }
    }
    fn reset(&mut self) {
        let best_score = self.best_score;
        let best_combo = self.best_combo;
        *self = Self::new();
        self.best_score = best_score;
        self.best_combo = best_combo;
    }
    fn count_toward_target(&mut self, amount: u32) {
        self.stage_progress += amount;
        if self.stage_progress >= self.stage_target {
            self.stage_progress -= self.stage_target;
            let bonus = self.stage * 100;
            self.score += bonus;
            self.best_score = self.best_score.max(self.score);
            self.stage += 1;
            self.stage_target = 8 + (self.stage - 1) * 3;
            self.time_left = (self.time_left + 8.).min(45.);
            self.feedback = format!(
                "挑战完成！额外奖励 +{} 分 · 时间 +8 秒，进入第 {} 轮",
                bonus, self.stage
            );
        }
    }
    fn use_powerup(&mut self, kind: u8) {
        if self.failed || self.time_left <= 0. {
            return;
        }
        match kind {
            0 if self.freeze_charges > 0 && self.freeze_left <= 0. => {
                self.freeze_charges -= 1;
                self.freeze_left = 4.;
                self.feedback = "冰块 4 秒！水果停在空中。".into();
            }
            1 if self.double_charges > 0 && self.double_left <= 0. => {
                self.double_charges -= 1;
                self.double_left = 8.;
                self.feedback = "2X 得分已启动，持续 8 秒！".into();
            }
            2 if self.clear_charges > 0 => {
                self.clear_charges -= 1;
                let previous_stage = self.stage;
                let cleared = self.fruits.iter().filter(|fruit| !fruit.bomb).count() as u32;
                self.fruits.clear();
                let points = cleared * 12 * if self.double_left > 0. { 2 } else { 1 };
                self.score += points;
                self.best_score = self.best_score.max(self.score);
                self.count_toward_target(cleared);
                if self.stage == previous_stage {
                    self.feedback = format!("范围炸弹清空场上目标！+{} 分", points);
                }
            }
            _ => return,
        }
    }
    fn spawn(&mut self) {
        // Fruit launches in readable fans, so one smooth stroke can make a
        // satisfying multi-cut instead of asking the player to chase dots.
        let fever = self.wave > 0 && self.wave % 6 == 5;
        // Larger, staggered fans make each launch feel like a juicy wave,
        // while keeping enough horizontal spread for deliberate swipes.
        let count = if fever {
            7
        } else {
            4 + (self.wave % 3) as usize
        };
        let center = 0.28 + ((self.wave * 19) % 42) as f32 / 100.;
        for index in 0..count {
            let seed = self.wave * 31 + index as u32 * 17;
            let offset = index as f32 - (count.saturating_sub(1) as f32 / 2.);
            const FRUIT_KINDS: [u8; 9] = [0, 1, 2, 3, 4, 6, 7, 8, 9];
            self.fruits.push(Fruit {
                x: (center + offset * 0.072).clamp(0.08, 0.92),
                y: 1.08 + (index as f32 * 0.025),
                vx: offset * 0.048 + ((seed % 5) as f32 - 2.) * 0.010,
                vy: -0.98
                    - (seed % 10) as f32 * 0.015
                    - self.stage.saturating_sub(1).min(6) as f32 * 0.025,
                // The gold fruit appears in every sixth launch and gives a
                // small, obvious reason to vary a stroke's path.
                kind: if fever && index == count / 2 {
                    5
                } else {
                    FRUIT_KINDS[(seed as usize + self.wave as usize) % FRUIT_KINDS.len()]
                },
                // Bombs enter only after the player has had several safe
                // launches, and never interrupt a gold-fruit fever launch.
                bomb: !fever && self.wave >= 8 && index + 1 == count && self.wave % 4 == 0,
            });
        }
        self.wave += 1;
        if fever {
            self.feedback = "金色连斩波！一笔切掉整串水果。".into();
        }
    }
    fn lose_life(&mut self, message: &str) {
        self.lives = self.lives.saturating_sub(1);
        self.combo = 0;
        if self.lives == 0 {
            self.failed = true;
            self.feedback = "忍者被炸到了！点重新开始。".into();
        } else {
            self.feedback = format!("{} 还剩 {} 颗爱心。", message, self.lives);
        }
    }
    fn slice_between(&mut self, from: Vec2, to: Vec2) {
        if self.failed {
            return;
        }
        let mut cut = 0;
        let mut gold = 0;
        let mut rare_bonus = 0;
        let mut bomb = false;
        let mut slices = vec![];
        let stroke = to - from;
        let split = if stroke.length_squared() > 0.000_1 {
            Vec2::new(-stroke.y, stroke.x).normalize()
        } else {
            Vec2::Y
        };
        let slash = if stroke.length_squared() > 0.000_1 {
            stroke.normalize()
        } else {
            Vec2::X
        };
        self.fruits.retain(|fruit| {
            let point = Vec2::new(fruit.x, fruit.y);
            let t = if stroke.length_squared() > 0. {
                ((point - from).dot(stroke) / stroke.length_squared()).clamp(0., 1.)
            } else {
                0.
            };
            let distance = point.distance(from + stroke * t);
            // Fruit should feel generous to hit. Bombs deliberately require a
            // more central strike so a line that merely brushes past one does
            // not turn a successful cut into an unfair loss.
            let hit_radius = if fruit.bomb { 0.045 } else { 0.095 };
            if distance < hit_radius {
                if fruit.bomb {
                    bomb = true;
                } else {
                    cut += 1;
                    gold += u32::from(fruit.kind == 5);
                    rare_bonus += match fruit.kind {
                        6 => 4, // strawberry
                        7 => 5, // banana bunch
                        8 => 6, // peach
                        9 => 8, // pineapple
                        _ => 0,
                    };
                    slices.push(FruitSlice {
                        x: fruit.x,
                        y: fruit.y,
                        kind: fruit.kind,
                        // A slightly longer effect gives the player time to
                        // register a successful cut without slowing the game.
                        life: 0.82,
                        split,
                        slash,
                        score: 0,
                    });
                }
                false
            } else {
                true
            }
        });
        if bomb {
            self.lose_life("切到了炸弹！");
        }
        if cut > 0 && !bomb {
            let previous_stage = self.stage;
            self.combo = if self.combo_clock > 0. {
                self.combo + cut
            } else {
                cut
            };
            self.combo_clock = 1.15;
            self.best_combo = self.best_combo.max(self.combo);
            let base_points = cut * 12 + self.combo.min(15) * 3 + gold * 25 + rare_bonus;
            let points = base_points * if self.double_left > 0. { 2 } else { 1 };
            self.score += points;
            self.best_score = self.best_score.max(self.score);
            self.count_toward_target(cut as u32);
            self.hit_flash = 0.16;
            if let Some(effect) = slices.first_mut() {
                effect.score = points;
            }
            if self.stage == previous_stage {
                self.feedback = if gold > 0 {
                    format!("金色加分！+{} · {} 连击", points, self.combo)
                } else if cut >= 2 {
                    format!("一刀 {} 个！+{} · {} 连击", cut, points, self.combo)
                } else {
                    format!("漂亮！+{} · {} 连击", points, self.combo)
                };
            }
        }
        self.slices.extend(slices);
    }
    fn advance(&mut self, dt: f32) -> bool {
        if self.failed {
            return false;
        }
        let mut changed = false;
        let was_frozen = self.freeze_left > 0.;
        self.freeze_left = (self.freeze_left - dt).max(0.);
        self.double_left = (self.double_left - dt).max(0.);
        if !was_frozen {
            self.time_left = (self.time_left - dt).max(0.);
        }
        if self.time_left <= 0. {
            self.failed = true;
            self.fruits.clear();
            self.feedback = "时间到！本轮挑战结束。".into();
            return true;
        }
        self.combo_clock = (self.combo_clock - dt).max(0.);
        if self.combo > 0 && self.combo_clock == 0. {
            self.combo = 0;
            changed = true;
        }
        for slice in &mut self.slices {
            slice.life -= dt;
        }
        self.slices.retain(|slice| slice.life > 0.);
        self.hit_flash = (self.hit_flash - dt).max(0.);
        if self.freeze_left <= 0. {
            self.spawn_clock -= dt;
            if self.spawn_clock <= 0. {
                self.spawn();
                self.spawn_clock = (1.18
                    - self.wave as f32 * 0.018
                    - self.stage.saturating_sub(1).min(6) as f32 * 0.025)
                    .max(0.52);
                changed = true;
            }
            for fruit in &mut self.fruits {
                fruit.x += fruit.vx * dt;
                fruit.y += fruit.vy * dt;
                fruit.vy += dt * 0.78;
            }
            self.fruits
                .retain(|fruit| fruit.y <= 1.28 && fruit.x >= -0.10 && fruit.x <= 1.10);
        }
        self.redraw += dt;
        if self.redraw >= 0.04 {
            self.redraw = 0.;
            true
        } else {
            changed || !self.slices.is_empty() || self.hit_flash > 0.
        }
    }
}

#[derive(Resource)]
struct Session {
    gold_runner: GoldRunner,
    descent: DescentGame,
    mode: GameMode,
    help_open: bool,
    math_tools: bool,
    library_open: bool,
    magnet_modes_open: bool,
    ball: BallGame,
    tetris: TetrisGame,
    math: crate::math::MathGame,
    piano: PianoGame,
    assault: AssaultGame,
    platform: PlatformGame,
    tank: TankGame,
    sky: SkyGame,
    bubble: BubbleGame,
    bomber: BomberGame,
    bnb: bnb_game::BnbGame,
    fruit: FruitGame,
    fortune: FortuneGame,
    slots: SlotsGame,
    arcade: ArcadeGame,
    fishing: FishingGame,
    honey: HoneyGame,
    moon: MoonFestivalGame,
    snake: SnakeGame,
    minesweeper: MinesweeperGame,
    classic_2048: Classic2048Game,
    klotski: KlotskiGame,
    sokoban: SokobanGame,
    sudoku: SudokuGame,
    magic_square: MagicSquareGame,
    twenty_four: TwentyFourGame,
    tangram: TangramGame,
    tangram_board_img: Handle<Image>,
    tangram_piece_imgs: [Handle<Image>; 7],
    breakout: BreakoutGame,
    elements: ElementGame,
    light_path: LightPathGame,
    garden: GardenGame,
    courier: CourierGame,
    rabbit_home: RabbitHomeGame,
    gatefront: gatefront_game::GatefrontGame,
    poly_bridge: poly_bridge_game::PolyBridgeGame,
    bad_piggies: bad_piggies_game::BadPiggiesGame,
    townscaper: townscaper_game::TownscaperGame,
    world_of_goo: world_of_goo_game::WorldOfGooGame,
    mecha_survivor: mecha_survivor_game::MechaSurvivorGame,
    math_odyssey: math_odyssey_game::MathOdysseyGame,
    angry_birds: angry_birds_game::AngryBirdsGame,
    carrot_defense: carrot_defense_game::CarrotDefenseGame,
    contra: contra_game::ContraGame,
    contra_fire_timer: f32,
    contra_touch_jump: bool,
    contra_touch_drop: bool,
    mission_step: usize,
    mission_done: bool,
    mission_wrong: Option<usize>,
    fire_route_progress: usize,
    detective_clues: u8,
    detective_board_placed: u8,
    detective_links: [u8; 3],
    detective_selected_clue: Option<usize>,
    farm_light: u8,
    farm_water: u8,
    farm_temperature: u8,
    farm_growth: u8,
    farm_secondary_crop: bool,
    farm_selected_bed: usize,
    farm_beds: [[u8; 4]; 3],
    cheer: f32,
    mission_stars: [usize; 4],
    mission_feedback: String,
    save: Save,
    cloud_bridge_campaign: CloudBridgeCampaign,
    builder_puzzles: [Puzzle; 2],
    cloud_walk: crate::cloud_walk_game::CloudWalk,
    freebuild_v2: freebuild_v2::FreeBuildV2,
    magcube: magcube_game::MagCubeState,
    work: Work,
    runner: Option<Runner>,
    material: Material,
    erase: bool,
    build: bool,
    island_3d_view: bool,
    island_menu_open: bool,
    free_build_demo: usize,
    restaurant_service: storybook::RestaurantService,
    editor_open: bool,
    undo: Vec<game::World>,
    message: String,
    ui_dirty: bool,
    world_dirty: bool,
    clock: f32,
    save_path: PathBuf,
    yaw: f32,
    pitch: f32,
    zoom: f32,
}

#[derive(Clone, Serialize, Deserialize)]
struct CloudBridgeCampaign {
    completed: Vec<usize>,
    stars: [u8; 6],
    unlocked: usize,
}

impl Default for CloudBridgeCampaign {
    fn default() -> Self {
        Self {
            completed: vec![],
            stars: [0; 6],
            // The cloud-bridge game opens at the fourth island, as shown in
            // its approved screen. Earlier islands remain replayable.
            unlocked: 3,
        }
    }
}

impl CloudBridgeCampaign {
    fn load() -> Self {
        fs::read(save_directory().join("cloudbridge-v1.json"))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Self>(&bytes).ok())
            .filter(|campaign| {
                campaign.unlocked < 6
                    && campaign.completed.iter().all(|level| *level < 6)
                    && campaign.stars.iter().all(|stars| *stars <= 3)
            })
            .unwrap_or_default()
    }

    fn record(&mut self, level: usize, stars: u8) {
        if level >= 6 {
            return;
        }
        if !self.completed.contains(&level) {
            self.completed.push(level);
        }
        self.stars[level] = self.stars[level].max(stars);
        self.unlocked = self.unlocked.max((level + 1).min(5));
        let path = save_directory().join("cloudbridge-v1.json");
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(bytes) = serde_json::to_vec_pretty(self) {
            let temp = path.with_extension("tmp");
            if fs::write(&temp, bytes).is_ok() {
                let _ = fs::rename(temp, path);
            }
        }
    }
}

impl Session {
    fn new() -> Self {
        let mut save_path = save_directory().join("island-v1.json");
        let (save, warning) = match fs::read(&save_path) {
            Ok(bytes) => match serde_json::from_slice::<Save>(&bytes) {
                // V2 puzzles use their own saves. Preserve legacy profile
                // geometry, stars and programs for existing constructions.
                Ok(save) if save.validate() => (save, None),
                _ => {
                    // A damaged/unsupported save must never be overwritten by autosave.
                    let stamp = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis();
                    let backup = save_path.with_extension(format!("unreadable-{stamp}.json"));
                    if fs::rename(&save_path, backup).is_err() {
                        save_path = save_path.with_file_name(format!("recovered-{stamp}.json"));
                    }
                    (
                        Save::default(),
                        Some("存档无法读取。原文件已保留，本次先进入新小岛。"),
                    )
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Save::default(), None),
            Err(_) => {
                save_path = save_path.with_file_name("island-recovery.json");
                (
                    Save::default(),
                    Some("暂时无法读取本地存档，本次另存恢复文件。"),
                )
            }
        };
        let work = save.profiles[&save.active].clone();
        let cloud_bridge_campaign = CloudBridgeCampaign::load();
        let mut session = Self {
            mode: GameMode::Island,
            help_open: false,
            math_tools: false,
            library_open: std::env::var_os("MAGNET_START_LIBRARY").is_some()
                || std::env::var_os("MAGNET_START_GAME").is_none(),
            magnet_modes_open: false,
            ball: BallGame::new(),
            tetris: load_tetris(),
            math: crate::math::MathGame::default(),
            piano: PianoGame::new(),
            assault: AssaultGame::new(),
            platform: PlatformGame::new(),
            tank: TankGame::new(),
            sky: SkyGame::new(),
            bubble: BubbleGame::new(),
            bomber: BomberGame::new(),
            bnb: bnb_game::BnbGame::new(),
            fruit: FruitGame::new(),
            fortune: FortuneGame::new(),
            slots: SlotsGame::new(),
            arcade: ArcadeGame::new(),
            fishing: FishingGame::new(),
            honey: HoneyGame::new(),
            moon: MoonFestivalGame::new(),
            snake: SnakeGame::new(),
            minesweeper: MinesweeperGame::new(),
            classic_2048: Classic2048Game::new(),
            klotski: KlotskiGame::new(),
            sokoban: SokobanGame::new(),
            sudoku: load_sudoku(),
            magic_square: load_magic_square(),
            twenty_four: TwentyFourGame::new(),
            tangram: TangramGame::new(),
            tangram_board_img: Handle::default(),
            tangram_piece_imgs: std::array::from_fn(|_| Handle::default()),
            breakout: BreakoutGame::new(),
            elements: load_elements(),
            light_path: LightPathGame::new(),
            garden: GardenGame::new(),
            courier: CourierGame::load(),
            rabbit_home: RabbitHomeGame::new(),
            gatefront: gatefront_game::GatefrontGame::new(load_gatefront()),
            poly_bridge: poly_bridge_game::PolyBridgeGame::new(load_poly_bridge()),
            bad_piggies: bad_piggies_game::BadPiggiesGame::new(load_bad_piggies()),
            townscaper: townscaper_game::TownscaperGame::new(load_townscaper()),
            world_of_goo: world_of_goo_game::WorldOfGooGame::new(load_world_of_goo()),
            mecha_survivor: mecha_survivor_game::MechaSurvivorGame::new(load_mecha_survivor()),
            math_odyssey: math_odyssey_game::MathOdysseyGame::new(load_math_odyssey()),
            angry_birds: angry_birds_game::AngryBirdsGame::new(load_angry_birds()),
            carrot_defense: carrot_defense_game::CarrotDefenseGame::new(load_carrot_defense()),
            contra: contra_game::ContraGame::new(load_contra()),
            contra_fire_timer: 0.0,
            contra_touch_jump: false,
            contra_touch_drop: false,
            descent: DescentGame::new(),
            gold_runner: GoldRunner::new(),
            mission_step: 0,
            mission_done: false,
            mission_wrong: None,
            fire_route_progress: 0,
            detective_clues: 0,
            detective_board_placed: 0,
            detective_links: [u8::MAX; 3],
            detective_selected_clue: None,
            farm_light: 0,
            farm_water: 0,
            farm_temperature: 0,
            farm_growth: 0,
            farm_secondary_crop: false,
            farm_selected_bed: 0,
            farm_beds: [[50, 20, 50, 0], [50, 20, 50, 0], [50, 20, 50, 0]],
            cheer: 0.,
            mission_stars: [0; 4],
            mission_feedback: String::new(),
            message: warning.unwrap_or(game::LEVEL_HINTS[work.level]).to_owned(),
            save,
            cloud_bridge_campaign,
            builder_puzzles: [
                load_puzzle(PuzzleKind::Cloud),
                load_puzzle(PuzzleKind::Robot),
            ],
            cloud_walk: load_cloud_walk(),
            freebuild_v2: freebuild_v2::FreeBuildV2::load(),
            magcube: magcube_game::MagCubeState::default(),
            work,
            runner: None,
            material: Material::Wood,
            erase: false,
            build: true,
            island_3d_view: false,
            island_menu_open: false,
            // The fresh save opens on the house example, so the next demo action
            // advances to the bridge instead of loading the same scene twice.
            free_build_demo: 1,
            restaurant_service: storybook::RestaurantService::default(),
            editor_open: std::env::var_os("MAGNET_CAPTURE").is_some()
                && std::env::var("MAGNET_PREVIEW_MODE").as_deref() == Ok("code"),
            undo: vec![],
            ui_dirty: true,
            world_dirty: true,
            clock: 0.,
            save_path,
            yaw: 0.68,
            pitch: 0.762,
            zoom: 16.0,
        };
        session.island_3d_view = false;
        if let Some(mode) = match std::env::var("MAGNET_START_GAME").as_deref() {
            Ok("train") => Some(GameMode::ForestTrain),
            Ok("gold") => Some(GameMode::GoldRunner),
            Ok("descent") => Some(GameMode::Descent),
            Ok("fire") => Some(GameMode::Firefighters),
            Ok("detective") => Some(GameMode::Detective),
            Ok("farm") => Some(GameMode::SpaceFarm),
            Ok("cloudbridge") => Some(GameMode::CloudBridge),
            Ok("restaurant") => Some(GameMode::CrystalGarden),
            Ok("freebuild") => Some(GameMode::FreeBuild),
            Ok("island") => Some(GameMode::Island),
            _ => None,
        } {
            select_game(&mut session, mode);
        }
        #[cfg(debug_assertions)]
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("gold")
            && std::env::var_os("MAGNET_CAPTURE").is_some()
        {
            if let Ok(scene) = std::env::var("MAGNET_GOLD_SCENE") {
                session.gold_runner.prepare_preview(&scene);
            }
        }
        if session.mode == GameMode::CloudBridge
            && std::env::var_os("MAGNET_CAPTURE").is_some()
            && std::env::var_os("MAGNET_CLOUDBRIDGE_DEMO").is_some()
        {
            for x in -2..=2 {
                session.work.world.put([x, 0, 0], Material::Wood);
            }
            session.world_dirty = true;
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("ball") {
            select_game(&mut session, GameMode::Ball2048);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("breakout") {
            select_game(&mut session, GameMode::Breakout);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("garden") {
            select_game(&mut session, GameMode::GardenDefense);
            if let Ok(demo) = std::env::var("MAGNET_GARDEN_DEMO") {
                session.garden.apply_demo_state(&demo);
            }
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("elements") {
            select_game(&mut session, GameMode::ElementLab);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("lightpath") {
            select_game(&mut session, GameMode::LightPath);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("rabbit") {
            select_game(&mut session, GameMode::RabbitHome);
            if let Some(Ok(value)) = std::env::var("MAGNET_RABBIT_POS")
                .ok()
                .map(|p| p.parse::<f32>())
            {
                session.rabbit_home.qa_teleport(value);
            }
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("tetris") {
            select_game(&mut session, GameMode::Tetris);
            if std::env::var_os("MAGNET_CAPTURE").is_some() {
                match std::env::var("MAGNET_TETRIS_SCENE").as_deref() {
                    Ok("line-clear") => {
                        for x in 0..6 {
                            session.tetris.board[(TETRIS_HEIGHT - 1) * TETRIS_WIDTH + x] = 2;
                        }
                        session.tetris.kind = 0;
                        session.tetris.x = 6;
                        session.tetris.y = (TETRIS_HEIGHT - 2) as i8;
                        session.tetris.hard_drop();
                    }
                    Ok("top-out") => {
                        for y in 11..TETRIS_HEIGHT {
                            for x in 0..TETRIS_WIDTH {
                                if (x + y) % 7 != 0 {
                                    session.tetris.board[y * TETRIS_WIDTH + x] =
                                        ((x + y) % 7 + 1) as u8;
                                }
                            }
                        }
                        // Block the next spawn while leaving the lower stack
                        // visible, then use the normal lock/spawn path to end.
                        session.tetris.board[TETRIS_WIDTH + 4] = 3;
                        session.tetris.kind = 0;
                        session.tetris.x = 3;
                        session.tetris.y = 0;
                        session.tetris.hard_drop();
                    }
                    _ => {}
                }
            }
        }
        if let Some(mode) = match std::env::var("MAGNET_START_GAME").as_deref() {
            Ok("snake") => Some(GameMode::Snake),
            Ok("mines") => Some(GameMode::Minesweeper),
            Ok("classic2048") => Some(GameMode::Classic2048),
            Ok("klotski") => Some(GameMode::Klotski),
            Ok("sokoban") => Some(GameMode::Sokoban),
            Ok("sudoku") => Some(GameMode::Sudoku),
            Ok("magic-square") => Some(GameMode::MagicSquare),
            Ok("twenty-four") | Ok("24") => Some(GameMode::TwentyFour),
            Ok("tangram") => Some(GameMode::Tangram),
            _ => None,
        } {
            select_game(&mut session, mode);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("math") {
            select_game(&mut session, GameMode::Math);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("arcade") {
            select_game(&mut session, GameMode::FruitArcade);
            if std::env::var_os("MAGNET_CAPTURE").is_some()
                && std::env::var_os("MAGNET_ARCADE_DEMO").is_some()
            {
                session.arcade.preview();
            }
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("slots") {
            select_game(&mut session, GameMode::Slots);
            if std::env::var_os("MAGNET_CAPTURE").is_some() {
                if let Ok(scene) = std::env::var("MAGNET_SLOTS_SCENE") {
                    session.slots.preview(&scene);
                }
            }
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("fortune") {
            select_game(&mut session, GameMode::Fortune);
            if std::env::var_os("MAGNET_CAPTURE").is_some() {
                if let Ok(scene) = std::env::var("MAGNET_FORTUNE_SCENE") {
                    session.fortune.prepare_preview(&scene);
                }
            }
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("piano") {
            select_game(&mut session, GameMode::MusicFactory);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("shooter") {
            select_game(&mut session, GameMode::PixelAssault);
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("mushroom") | Ok("platform")
        ) {
            select_game(&mut session, GameMode::MushroomRun);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("tank") {
            select_game(&mut session, GameMode::TankBattle);
            if let Ok(map) = std::env::var("MAGNET_TANK_MAP")
                .unwrap_or_default()
                .parse::<u8>()
            {
                session.tank.wave = u32::from(map % TANK_MAP_COUNT) + 1;
                session.tank.load_map(map);
                session.tank.spawn_wave();
            }
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("sky") {
            select_game(&mut session, GameMode::SkyRaid);
            if let Ok(demo) = std::env::var("MAGNET_SKY_DEMO") {
                session.sky.apply_demo_state(&demo);
            } else if std::env::var_os("MAGNET_SKY_BOSS").is_some() {
                session.sky.score = session.sky.next_boss_score;
                session.sky.maybe_spawn_boss();
            }
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("bubble") {
            select_game(&mut session, GameMode::BubbleIsland);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("bomber") {
            select_game(&mut session, GameMode::BubbleBomber);
            if let Ok(scene) = std::env::var("MAGNET_CAPTURE_BOMBER_SCENE") {
                session.bnb.prepare_preview_scene(&scene);
            }
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("gatefront") {
            select_game(&mut session, GameMode::Gatefront);
            if let Ok(scene) = std::env::var("MAGNET_CAPTURE_GATEFRONT_SCENE") {
                session.gatefront.prepare_preview_scene(&scene);
            }
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("polybridge") | Ok("bridge")
        ) {
            select_game(&mut session, GameMode::PolyBridge);
            if let Ok(scene) = std::env::var("MAGNET_CAPTURE_POLYBRIDGE_SCENE") {
                session.poly_bridge.prepare_preview_scene(&scene);
            }
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("badpiggies") | Ok("piggies") | Ok("car")
        ) {
            select_game(&mut session, GameMode::BadPiggies);
            if let Ok(scene) = std::env::var("MAGNET_CAPTURE_BADPIGGIES_SCENE") {
                session.bad_piggies.prepare_preview_scene(&scene);
            }
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("townscaper") | Ok("town")
        ) {
            select_game(&mut session, GameMode::Townscaper);
            if let Ok(scene) = std::env::var("MAGNET_CAPTURE_TOWNSCAPER_SCENE") {
                session.townscaper.prepare_preview_scene(&scene);
            }
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("worldofgoo") | Ok("goo") | Ok("wog")
        ) {
            select_game(&mut session, GameMode::WorldOfGoo);
            if let Ok(scene) = std::env::var("MAGNET_CAPTURE_WOG_SCENE") {
                session.world_of_goo.prepare_preview_scene(&scene);
            }
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("survivor") | Ok("mechasurvivor") | Ok("ms")
        ) {
            select_game(&mut session, GameMode::MechaSurvivor);
            if let Ok(scene) = std::env::var("MAGNET_CAPTURE_SURVIVOR_SCENE") {
                session.mecha_survivor.prepare_preview_scene(&scene);
            }
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("mathodyssey") | Ok("odyssey") | Ok("shuxing") | Ok("mo")
        ) {
            select_game(&mut session, GameMode::MathOdyssey);
            if let Ok(scene) = std::env::var("MAGNET_CAPTURE_MATH_SCENE") {
                session.math_odyssey.prepare_preview_scene(&scene);
            }
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("angrybirds") | Ok("ab") | Ok("birds")
        ) {
            select_game(&mut session, GameMode::AngryBirds);
            if let Ok(scene) = std::env::var("MAGNET_CAPTURE_AB_SCENE") {
                session.angry_birds.prepare_preview_scene(&scene);
            }
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("carrot") | Ok("carrotdefense") | Ok("cd")
        ) {
            select_game(&mut session, GameMode::CarrotDefense);
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("contra") | Ok("ct")
        ) {
            select_game(&mut session, GameMode::Contra);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("fruit") {
            select_game(&mut session, GameMode::FruitNinja);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("fishing") {
            select_game(&mut session, GameMode::Fishing);
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("honey") | Ok("bear")
        ) {
            select_game(&mut session, GameMode::HoneyHunt);
        }
        if std::env::var("MAGNET_START_GAME").as_deref() == Ok("courier") {
            select_game(&mut session, GameMode::SpaceCourier);
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("moon") | Ok("bobing")
        ) {
            select_game(&mut session, GameMode::MoonFestival);
        }
        if matches!(
            std::env::var("MAGNET_START_GAME").as_deref(),
            Ok("build") | Ok("freebuild")
        ) {
            select_game(&mut session, GameMode::FreeBuild);
        }
        if let Ok(bytes) = fs::read(save_directory().join("math-v1.json")) {
            if let Ok(math) = serde_json::from_slice(&bytes) {
                session.math = math;
            }
        }
        if let Ok(bytes) = fs::read(save_directory().join("ball-v1.json")) {
            if let Ok(ball) = serde_json::from_slice::<BallGame>(&bytes) {
                if ball.rules_version == 4 {
                    session.ball = ball;
                } else {
                    let number = ball.number.max(2);
                    let score = ball.score;
                    session.ball.reset();
                    session.ball.number = number;
                    session.ball.score = score;
                }
            }
        }
        if session.mode == GameMode::Ball2048 {
            session.ball.running = true;
        }
        if std::env::var_os("MAGNET_CAPTURE").is_some()
            && std::env::var_os("MAGNET_PREVIEW_SUCCESS").is_some()
        {
            if mission_index(session.mode).is_some() {
                session.mission_step = std::env::var("MAGNET_PREVIEW_SUCCESS")
                    .ok()
                    .and_then(|value| value.parse::<usize>().ok())
                    .unwrap_or(1)
                    .min(mission_final_step(session.mode));
                session.mission_done = true;
                session.mission_feedback = mission_question(session.mode, session.mission_step)
                    .success
                    .into();
            }
            if session.mode == GameMode::Math {
                let answer = session.math.question().answer;
                session.math.placed = answer;
                session.math.answer(answer);
            }
        }
        if std::env::var_os("MAGNET_CAPTURE").is_some() {
            if session.mode == GameMode::MoonFestival
                && std::env::var_os("MAGNET_CAPTURE_MOON_RESULT").is_some()
            {
                session.moon.dice = [4, 4, 1, 2, 5, 3];
                session.moon.score = 22;
                session.moon.rolls_left = 4;
                session.moon.collection = [0, 1, 0];
                session.moon.feedback = "双福临门！+22 福气 · 还可摇 4 次".into();
            }
            if let Ok(step) = std::env::var("MAGNET_PREVIEW_MISSION_STEP") {
                if mission_index(session.mode).is_some() {
                    session.mission_step = step
                        .parse::<usize>()
                        .unwrap_or(0)
                        .min(mission_final_step(session.mode));
                    session.mission_done =
                        std::env::var_os("MAGNET_CAPTURE_MISSION_SUCCESS").is_some();
                    session.mission_feedback.clear();
                    // Keep preview-only screenshots internally consistent with the selected
                    // mission step; these values are never loaded in normal gameplay.
                    match session.mode {
                        GameMode::Firefighters if session.mission_step >= 4 => {
                            session.fire_route_progress = if session.mission_done { 4 } else { 0 };
                            if session.mission_done {
                                session.mission_feedback =
                                    mission_question(session.mode, session.mission_step)
                                        .success
                                        .into();
                            }
                        }
                        GameMode::Detective if session.mission_step >= 3 => {
                            session.detective_clues = 0b111;
                            session.detective_board_placed = 0;
                            session.detective_links = [u8::MAX; 3];
                            session.detective_selected_clue = None;
                        }
                        GameMode::SpaceFarm if session.mission_step >= 3 => {
                            session.farm_light = 2;
                            session.farm_water = 2;
                            session.farm_temperature = 2;
                            session.farm_growth = 100;
                            session.farm_secondary_crop = true;
                        }
                        _ => {}
                    }
                }
            }
        }
        if std::env::var_os("MAGNET_CAPTURE").is_some()
            && std::env::var_os("MAGNET_PREVIEW_HELP").is_some()
        {
            session.help_open = true;
        }
        session
    }
    fn persist(&mut self) {
        if builder_mode(self) {
            persist_puzzle(self);
            return;
        }
        if self.mode == GameMode::CrystalGarden {
            let path = save_directory().join("restaurant-v1.json");
            let result = (|| -> Result<(), Box<dyn std::error::Error>> {
                fs::create_dir_all(save_directory())?;
                let bytes = serde_json::to_vec_pretty(&self.work)?;
                let temp = path.with_extension("tmp");
                fs::write(&temp, bytes)?;
                fs::rename(temp, path)?;
                Ok(())
            })();
            if let Err(error) = result {
                self.message = format!("餐厅暂未保存：{error}");
            }
            return;
        }

        if !matches!(self.mode, GameMode::Island | GameMode::FreeBuild) {
            return;
        }
        // Save the editable starting world, never a transient half-executed program.
        let mut work = self.work.clone();
        if let Some(r) = &self.runner {
            work.world = r.before.clone();
        }
        if self.mode == GameMode::FreeBuild {
            self.save.free_builds.insert(self.save.active, work.world);
        } else {
            self.save.profiles.insert(self.save.active, work);
        }
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(self.save_path.parent().unwrap())?;
            let bytes = serde_json::to_vec_pretty(&self.save)?;
            let temp = self.save_path.with_extension("tmp");
            fs::write(&temp, bytes)?;
            fs::rename(temp, &self.save_path)?;
            Ok(())
        })();
        if let Err(e) = result {
            self.message = format!("保存失败，作品仍在当前游戏中：{e}");
        }
    }
    fn persist_sidecars(&self) {
        let dir = save_directory();
        let _ = fs::create_dir_all(&dir);
        if let Ok(bytes) = serde_json::to_vec_pretty(&self.math) {
            let _ = fs::write(dir.join("math-v1.json"), bytes);
        }
        if let Ok(bytes) = serde_json::to_vec_pretty(&self.ball) {
            let _ = fs::write(dir.join("ball-v1.json"), bytes);
        }
    }
    fn persist_tetris(&self) {
        let path = save_directory().join("tetris-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let bytes = serde_json::to_vec(&TetrisSave::from_game(&self.tetris))?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, bytes)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save Tetris: {error}");
        }
    }
    fn persist_elements(&self) {
        let path = save_directory().join("elements-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let bytes = serde_json::to_vec(&ElementSave::from_game(&self.elements))?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, bytes)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save elements game: {error}");
        }
    }
    fn persist_sudoku(&self) {
        let path = save_directory().join("sudoku-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let bytes = serde_json::to_vec(&SudokuSave::from_game(&self.sudoku))?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, bytes)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save Sudoku: {error}");
        }
    }
    fn persist_magic_square(&self) {
        let path = save_directory().join("magic-square-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_vec(&self.magic_square)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save Magic Square: {error}");
        }
    }
    fn persist_gatefront(&self) {
        let path = save_directory().join("gatefront-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_vec_pretty(&self.gatefront.save)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save Gatefront: {error}");
        }
    }
    fn persist_poly_bridge(&self) {
        let path = save_directory().join("poly-bridge-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_vec_pretty(&self.poly_bridge.save)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save PolyBridge: {error}");
        }
    }
    fn persist_bad_piggies(&self) {
        let path = save_directory().join("bad-piggies-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_vec_pretty(&self.bad_piggies.save)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save BadPiggies: {error}");
        }
    }
    fn persist_townscaper(&self) {
        let path = save_directory().join("townscaper-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_vec_pretty(&self.townscaper.save)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save Townscaper: {error}");
        }
    }
    fn persist_world_of_goo(&self) {
        let path = save_directory().join("world-of-goo-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_vec_pretty(&self.world_of_goo.save)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save WorldOfGoo: {error}");
        }
    }
    fn persist_mecha_survivor(&self) {
        let path = save_directory().join("mecha-survivor-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_vec_pretty(&self.mecha_survivor.save)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save MechaSurvivor: {error}");
        }
    }
    fn persist_math_odyssey(&self) {
        let path = save_directory().join("math-odyssey-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_vec_pretty(&self.math_odyssey.save)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save MathOdyssey: {error}");
        }
    }
    fn persist_angry_birds(&self) {
        let path = save_directory().join("angry-birds-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_vec_pretty(&self.angry_birds.save)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save AngryBirds: {error}");
        }
    }
    fn persist_carrot_defense(&self) {
        let path = save_directory().join("carrot-defense-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_vec_pretty(&self.carrot_defense.save)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save CarrotDefense: {error}");
        }
    }
    fn persist_contra(&self) {
        let path = save_directory().join("contra-v1.json");
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            fs::create_dir_all(path.parent().ok_or("missing save directory")?)?;
            let temp = path.with_extension("tmp");
            fs::write(&temp, serde_json::to_vec_pretty(&self.contra.save)?)?;
            fs::rename(temp, path)?;
            Ok(())
        })();
        if let Err(error) = result {
            eprintln!("Could not save Contra: {error}");
        }
    }
    fn reset_run(&mut self) {
        if let Some(r) = self.runner.take() {
            self.work.world = r.before;
            self.world_dirty = true;
        }
        self.clock = 0.;
    }
    fn edit_program(&mut self) {
        self.reset_run();
        self.ui_dirty = true;
    }
    fn level_complete(&self) -> bool {
        if self.mode == GameMode::CloudBridge && self.work.level == 5 {
            let (blocks, materials) = self.work.creative_progress();
            blocks >= 10 && materials >= 3
        } else {
            self.work.world.won()
        }
    }
    fn step(&mut self) {
        if self.work.program.is_empty() {
            self.message = "先添加一张指令卡片吧".into();
            return;
        }
        let (planned_steps, result) = {
            let runner = self.runner.get_or_insert_with(|| Runner::new(&self.work));
            let planned_steps = runner.ops.len();
            (planned_steps, runner.step(&mut self.work.world))
        };
        match result {
            Ok(done) => {
                self.world_dirty = true;
                if self.level_complete() {
                    let level = self.work.level;
                    let earned = if level == 5 || planned_steps <= game::LEVEL_STAR_PAR[level] {
                        3
                    } else {
                        2
                    };
                    self.work.stars[level] = self.work.stars[level].max(earned);
                    self.message = format!(
                        "任务完成！获得 {} 颗星，{}。",
                        earned,
                        if self.work.level < 5 {
                            "下一座岛正在等你"
                        } else {
                            "你的方块家园又变漂亮了"
                        }
                    );
                    if !self.work.completed.contains(&level) {
                        self.work.completed.push(level);
                    }
                    if self.mode == GameMode::CloudBridge {
                        self.cloud_bridge_campaign.record(level, earned);
                        self.work.completed = self.cloud_bridge_campaign.completed.clone();
                        self.work.stars = self.cloud_bridge_campaign.stars;
                    }
                    self.persist();
                } else if done {
                    self.message =
                        "指令执行完了。看看和小旗还差几步？可以点「示范路线」看看做法。".into();
                } else {
                    let runner = self
                        .runner
                        .as_ref()
                        .expect("runner stays available after a successful step");
                    self.message = format!(
                        "正在执行：{} · 第 {} / {} 步",
                        runner.ops[runner.pc - 1].label(),
                        runner.pc,
                        runner.ops.len()
                    );
                }
            }
            Err(e) => {
                self.reset_run();
                self.editor_open = true;
                self.build = false;
                self.message = format!("{e} 已自动回到起点，改一张卡片再试，或点「示范路线」。");
            }
        }
        self.ui_dirty = true;
    }
}

fn island_base_intact(work: &Work) -> bool {
    game::level(work.level)
        .blocks
        .iter()
        .filter(|block| block.pos[1] == 0 && block.material == Material::Grass)
        .all(|block| work.world.material(block.pos) == Some(Material::Grass))
}

fn launch_game(s: &mut Session, mode: GameMode) {
    #[cfg(not(test))]
    if mode == GameMode::GatefrontWeb
        && std::env::var_os("MAGNET_OFFSCREEN_CAPTURE").is_none()
        && std::env::var_os("MAGNET_QA_NO_WEBVIEW").is_none()
    {
        match crate::web_game::open_gatefront() {
            Ok(()) => {
                s.library_open = true;
                s.message = "已启动「枪火军团 · WebGL版」全离线网页版。".into();
                return;
            }
            Err(error) => {
                eprintln!("Gatefront offline WebView failed: {error}");
                s.message = format!("离线 WebGL 启动失败，已回退原生版本：{error}");
                select_game(s, GameMode::Gatefront);
                return;
            }
        }
    }
    select_game(s, mode);
}

fn select_game(s: &mut Session, mode: GameMode) {
    s.help_open = false;
    s.magnet_modes_open = false;
    s.cheer = 0.;
    if s.mode != mode && mission_index(mode).is_some() {
        s.mission_step = 0;
        s.mission_done = false;
        s.mission_wrong = None;
        s.fire_route_progress = 0;
        s.mission_feedback.clear();
        s.detective_clues = 0;
        s.detective_board_placed = 0;
        s.detective_links = [u8::MAX; 3];
        s.detective_selected_clue = None;
        s.farm_light = 0;
        s.farm_water = 0;
        s.farm_temperature = 0;
        s.farm_growth = 0;
        s.farm_secondary_crop = false;
        s.farm_selected_bed = 0;
        s.farm_beds = [[50, 20, 50, 0], [50, 20, 50, 0], [50, 20, 50, 0]];
    }
    s.reset_run();
    s.mode = mode;
    s.library_open = false;
    if let Some(m) = magcube_ui::magcube_mode_of(mode) {
        s.magcube.enter_mode(m);
    }
    s.runner = None;
    s.undo.clear();
    s.erase = false;
    s.editor_open = false;
    s.yaw = 0.68;
    s.pitch = 0.762;
    s.zoom = if mode == GameMode::CloudBridge {
        12.0
    } else {
        16.0
    };
    s.island_3d_view = false;
    if mode == GameMode::Island {
        s.work = s.save.profiles[&s.save.active].clone();
        s.island_3d_view = false;
        s.build = true;
        s.message = game::LEVEL_HINTS[s.work.level].into();
    } else {
        s.work = match mode {
            GameMode::CloudBridge => {
                let mut work = Work::default();
                work.choose_level(s.cloud_bridge_campaign.unlocked.min(5));
                work.completed = s.cloud_bridge_campaign.completed.clone();
                work.stars = s.cloud_bridge_campaign.stars;
                work
            }
            GameMode::CrystalGarden => load_restaurant_work(),
            GameMode::FreeBuild => Work {
                world: s
                    .save
                    .free_builds
                    .get(&s.save.active)
                    .cloned()
                    .unwrap_or_else(game::free_build_world),
                program: vec![],
                repeat: 1,
                finish_forward: false,
                level: 5,
                completed: vec![],
                stars: [0; 6],
            },
            GameMode::ForestTrain
            | GameMode::GoldRunner
            | GameMode::Descent
            | GameMode::Ball2048
            | GameMode::Tetris
            | GameMode::Math
            | GameMode::Firefighters
            | GameMode::Detective
            | GameMode::SpaceFarm
            | GameMode::MusicFactory
            | GameMode::PixelAssault
            | GameMode::MushroomRun
            | GameMode::TankBattle
            | GameMode::SkyRaid
            | GameMode::BubbleIsland
            | GameMode::BubbleBomber
            | GameMode::FruitNinja
            | GameMode::Fortune
            | GameMode::Slots
            | GameMode::FruitArcade
            | GameMode::Fishing
            | GameMode::HoneyHunt
            | GameMode::MoonFestival
            | GameMode::Snake
            | GameMode::Minesweeper
            | GameMode::Classic2048
            | GameMode::Klotski
            | GameMode::Sokoban
            | GameMode::Sudoku
            | GameMode::MagicSquare
            | GameMode::TwentyFour
            | GameMode::Tangram
            | GameMode::RabbitHome
            | GameMode::Gatefront
            | GameMode::GatefrontWeb
            | GameMode::PolyBridge
            | GameMode::BadPiggies
            | GameMode::Townscaper
            | GameMode::WorldOfGoo
            | GameMode::MechaSurvivor
            | GameMode::MathOdyssey
            | GameMode::AngryBirds
            | GameMode::CarrotDefense
            | GameMode::Contra => Work::default(),
            GameMode::Breakout => Work::default(),
            GameMode::ElementLab => Work::default(),
            GameMode::LightPath => Work::default(),
            GameMode::GardenDefense | GameMode::SpaceCourier => Work::default(),
            GameMode::Island => unreachable!(),
        };
        if mode == GameMode::Ball2048 {
            s.ball.reset();
            s.ball.running = true;
        }
        if mode == GameMode::MusicFactory {
            s.piano.reset();
        }
        if mode == GameMode::PixelAssault {
            s.assault.reset();
        }
        if mode == GameMode::MushroomRun {
            s.platform.reset();
        }
        if mode == GameMode::TankBattle {
            s.tank.reset();
        }
        if mode == GameMode::SkyRaid {
            s.sky.reset();
        }
        if mode == GameMode::BubbleIsland {
            s.bubble.reset();
        }
        if mode == GameMode::BubbleBomber {
            s.bomber.reset();
            s.bnb.open_lobby();
        }
        if mode == GameMode::FruitArcade {
            s.arcade = ArcadeGame::new();
        }
        if mode == GameMode::Slots {
            s.slots = SlotsGame::new();
        }
        if mode == GameMode::Fortune {
            s.fortune = FortuneGame::new();
        }
        if mode == GameMode::GardenDefense {
            s.garden.reset();
        }
        if mode == GameMode::FruitNinja {
            s.fruit.reset();
        }
        if mode == GameMode::Fishing {
            s.fishing.reset();
        }
        if mode == GameMode::HoneyHunt {
            s.honey.reset();
        }
        if mode == GameMode::MoonFestival {
            s.moon.reset();
        }
        if mode == GameMode::Snake {
            s.snake.reset();
        }
        if mode == GameMode::Minesweeper {
            s.minesweeper.reset();
        }
        if mode == GameMode::Classic2048 {
            s.classic_2048.reset();
        }
        if mode == GameMode::Klotski {
            s.klotski.reset();
        }
        if mode == GameMode::Sokoban {
            s.sokoban.reset();
        }
        if mode == GameMode::Breakout {
            s.breakout.reset();
        }
        if mode == GameMode::RabbitHome {
            s.rabbit_home.reset();
        }
        if mode == GameMode::Gatefront {
            s.gatefront.open_hangar();
        }
        if mode == GameMode::PolyBridge {
            s.poly_bridge.stop_sim();
        }
        if mode == GameMode::BadPiggies {
            s.bad_piggies.stop_sim();
        }
        if mode == GameMode::Townscaper {
            s.townscaper.photo_mode = false;
            s.townscaper.mesh_dirty = true;
        }
        if mode == GameMode::WorldOfGoo {
            s.world_of_goo.level_drawer_open = false;
        }
        if mode == GameMode::MechaSurvivor && s.mecha_survivor.screen == mecha_survivor_game::MsScreen::Paused {
            s.mecha_survivor.screen = mecha_survivor_game::MsScreen::Playing;
        }
        s.build = matches!(mode, GameMode::CrystalGarden | GameMode::FreeBuild)
            || (mode == GameMode::CloudBridge && s.work.level == 5);
        s.message = mode.intro().into();
        if mode == GameMode::CloudBridge {
            s.message = if s.work.level == 5 {
                "终章挑战：搭建至少 10 块积木，并使用 3 种材料。".into()
            } else {
                game::LEVEL_HINTS[s.work.level].into()
            };
        }
        if mode == GameMode::FreeBuild {
            // The free workshop is a full-screen 3D canvas: the ground is real
            // blocks, so orbit, zoom and the blueprint overview all stay exact.
            s.zoom = 19.;
            s.island_3d_view = true;
        }
        if mode == GameMode::CrystalGarden {
            s.restaurant_service = storybook::RestaurantService::default();
            s.message = "欢迎来到小小动物餐厅！先搭出厨房和客人的座位吧。".into();
        }
    }
    s.world_dirty = true;
    s.ui_dirty = true;
}

fn load_gatefront() -> gatefront_game::GatefrontSave {
    let path = save_directory().join("gatefront-v1.json");
    fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
fn load_poly_bridge() -> poly_bridge_game::PolyBridgeSave {
    let path = save_directory().join("poly-bridge-v1.json");
    fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
fn load_bad_piggies() -> bad_piggies_game::BpSave {
    let path = save_directory().join("bad-piggies-v1.json");
    fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
fn load_townscaper() -> townscaper_game::TownSave {
    let path = save_directory().join("townscaper-v1.json");
    fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
fn load_world_of_goo() -> world_of_goo_game::WogSave {
    let path = save_directory().join("world-of-goo-v1.json");
    fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
fn load_mecha_survivor() -> mecha_survivor_game::MsSave {
    let path = save_directory().join("mecha-survivor-v1.json");
    fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
fn load_math_odyssey() -> math_odyssey_game::MoSave {
    let path = save_directory().join("math-odyssey-v1.json");
    fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
fn load_angry_birds() -> angry_birds_game::AbSave {
    let path = save_directory().join("angry-birds-v1.json");
    fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
fn load_carrot_defense() -> carrot_defense_game::CdSave {
    let path = save_directory().join("carrot-defense-v1.json");
    fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
fn load_contra() -> contra_game::ContraSave {
    let path = save_directory().join("contra-v1.json");
    fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}
fn save_directory() -> PathBuf {
    #[cfg(target_os = "android")]
    {
        bevy::window::ANDROID_APP
            .get()
            .and_then(|app| app.internal_data_path())
            .unwrap_or_else(|| PathBuf::from("."))
    }
    #[cfg(not(target_os = "android"))]
    {
        std::env::var_os("MAGNET_SAVE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("saves"))
    }
}
fn asset_directory() -> String {
    #[cfg(target_os = "android")]
    {
        "assets".into()
    }
    #[cfg(not(target_os = "android"))]
    {
        let local = std::env::current_dir().unwrap_or_default().join("assets");
        if local.is_dir() {
            return local.to_string_lossy().into_owned();
        }
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|p| p.join("assets")))
            .unwrap_or_else(|| PathBuf::from("assets"))
            .to_string_lossy()
            .into_owned()
    }
}
#[derive(Component)]
struct WorldPiece;
#[derive(Component)]
struct BuilderBackdrop;
#[derive(Component)]
struct BuilderBackdropCamera;
#[derive(Component)]
struct IslandPlate;
#[derive(Component)]
struct IslandGoalSprite;
#[derive(Component)]
struct BuilderGhost;
#[derive(Component)]
struct Robot;
#[derive(Component)]
struct IslandRobotBillboard;
#[derive(Component)]
struct GameCamera;
#[derive(Component)]
struct MainSunLight;
#[derive(Component)]
struct UiRoot;
#[derive(Component)]
struct ButtonTone(Color);
#[derive(Component, Clone, Copy)]
struct BallObstacleScene(usize, f32);
#[derive(Component)]
struct BallPlayer(f32);
#[derive(Component)]
struct CrystalSparkle(f32);
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    CloudWalk(CloudAction),
    Puzzle(PuzzleAction),
    GoldToggle,
    GoldReset,
    GoldNext,
    DescentStart,
    DescentToggle,
    DescentEndless,
    Help,
    CloseHelp,
    MathTools,
    BubbleAssist,
    BubbleFire,
    MissionHint,
    MissionChoice(usize),
    FireRoute(usize),
    DetectiveEvidence(usize),
    DetectiveSuspect(usize),
    DetectiveCheck,
    DetectiveRecords,
    FarmAdjust(usize, i8),
    FarmSelectBed(usize),
    FarmPlantCrop,
    MissionNext,
    PianoKey(usize),
    PianoReset,
    PianoMode(u8),
    AssaultLeft,
    AssaultRight,
    AssaultJump,
    AssaultFire,
    AssaultContinue,
    AssaultReset,
    PlatformLeft,
    PlatformRight,
    PlatformJump,
    PlatformReset,
    SkyMove(i8),
    SkyEmp,
    SkyOverdrive,
    SkyPause,
    SkyPickUpgrade(usize),
    SkyRerollUpgrades,
    TankReset,
    TankRetry,
    TankPause,
    FortuneRoll,
    FortuneBuy,
    FortuneSkip,
    FortuneReset,
    FortuneCenter,
    FortuneSpeed,
    FortuneAuto,
    FortuneMapCycle,
    FortuneCardRemote,
    FortuneRemotePick(u8),
    FortuneCardBarrier,
    FortuneCardTurn,
    FortuneTravelGo,
    FortuneTravelStay,
    FortuneShopBuy(u8),
    FortuneChanceAck,
    ArcadeSpin,
    ArcadeStop(usize),
    ArcadeNewRound,
    SlotsSpin,
    SlotsLock(usize),
    SlotsNewRound,
    SkyReset,
    BubbleReset,
    BomberMove(i8, i8),
    BomberPlace,
    BomberReset,
    BomberTogglePause,
    FruitReset,
    FruitPowerup(u8),
    FishingAim(i8),
    FishingCast,
    FishingReset,
    HoneyLaunch,
    HoneyAimLeft,
    HoneyAimRight,
    HoneyReset,
    MoonShake,
    MoonReset,
    Courier(CourierAction),
    MagnetModes,
    MagnetModesClose,
    MathPlace(i32),
    MathCountObject(usize),
    MathCheck,
    MathLevels,
    MathResume,
    MathLevel(usize),
    MathAnswer(i32),
    MathHint,
    MathNext,
    Library,
    SelectGame(GameMode),
    BallLeft,
    BallRight,
    BallStart,
    BallReset,
    BreakoutToggle,
    BreakoutLaunch,
    BreakoutReset,
    BreakoutNudge(i8),
    ElementPick(u8),
    ElementObserve,
    ElementNext,
    ElementReset,
    TetrisLeft,
    TetrisRight,
    TetrisRotate,
    TetrisDown,
    TetrisDrop,
    TetrisReset,
    TetrisMode,
    BuilderTest,
    RestaurantCheck,
    RestaurantReset,
    RestaurantTile(i32, i32),
    SnakeMove(i8, i8),
    SnakeReset,
    SnakeToggle,
    MineReveal(usize),
    MineToggleFlag,
    MineDifficulty(MineDifficulty),
    MineReset,
    ClassicReset,
    ClassicUndo,
    ClassicMove(i8, i8),
    KlotskiSelect(usize),
    KlotskiMove(i8, i8),
    KlotskiReset,
    KlotskiUndo,
    KlotskiVariant(u8),
    SokobanMove(i8, i8),
    SokobanReset,
    SokobanUndo,
    SokobanChoose,
    SokobanLevel(usize),
    SokobanNext,
    SudokuSelect(usize),
    SudokuDigit(u8),
    SudokuClear,
    SudokuHint,
    SudokuToggleNotes,
    SudokuReset,
    SudokuSize(usize),
    SudokuDifficulty(SudokuDifficulty),
    SudokuNew,
    MagicSquareSelect(usize),
    MagicSquareDigit(u8),
    MagicSquareClear,
    MagicSquareHint,
    MagicSquareNotes,
    MagicSquareCheck,
    MagicSquareNew,
    MagicSquareReset,
    TwentyFourSelectPuzzle(usize),
    TwentyFourCard(usize),
    TwentyFourOp(OpKind),
    TwentyFourParen(bool),
    TwentyFourBackspace,
    TwentyFourClear,
    TwentyFourHint,
    TwentyFourNext,
    TwentyFourNewRound,
    TangramSelectPiece(usize),
    TangramRotate(i8),
    TangramFlip,
    TangramHint,
    TangramReset,
    TangramNext,
    TangramToggleAssist,
    TangramJumpTier,
    LightRotate(usize),
    LightReset,
    LightNext,
    GardenSelect(usize),
    GardenStart,
    GardenPause,
    GardenReset,
    GardenNext,
    GardenShovel,
    GardenCollectAll,
    GardenToggleSpeed,
    GardenTogglePlantFood,
    GardenOpenChapters,
    GardenOpenLoadout,
    GardenSelectChapter(u8),
    GardenSelectStage(u8),
    GardenStartEndless,
    GardenToggleDeck(usize),
    GardenRecommendDeck,
    GardenCloseOverlay,
    RabbitMove(i8),
    RabbitJump,
    RabbitRoll,
    RabbitTogglePause,
    RabbitNext,
    Material(Material),
    LibraryReturn,
    Erase,
    Build,
    Code,
    Run,
    Step,
    Reset,
    Add(Instruction),
    Remove(usize),
    Clear,
    GuideRoute,
    Repeat,
    RepeatDelta(i8),
    BuilderLevel(usize),
    Save,
    Profile(usize),
    Next,
    Previous,
    CloudLevel(usize),
    Undo,
    ClearFreeBuild,
    FreeBuildDemo,
    Rotate,
    ResetView,
    ZoomIn,
    ZoomOut,
    ToggleIslandView,
    ToggleIslandMenu,
    ToggleFreeBuildTop,
    FreeBuildV2(freebuild_v2::FbAction),
    MagCube(magcube_ui::MagCubeAction),
    Bnb(bnb_ui::BnbAction),
    Gatefront(gatefront_ui::GatefrontAction),
    PolyBridge(poly_bridge_ui::PolyBridgeAction),
    BadPiggies(bad_piggies_ui::BadPiggiesAction),
    Townscaper(townscaper_ui::TownscaperAction),
    WorldOfGoo(world_of_goo_ui::WorldOfGooAction),
    MechaSurvivor(mecha_survivor_ui::MechaSurvivorAction),
    MathOdyssey(math_odyssey_ui::MathOdysseyAction),
    AngryBirds(angry_birds_ui::AngryBirdsAction),
    CarrotDefense(carrot_defense_ui::CarrotDefenseAction),
    Contra(contra_ui::ContraAction),
    Finish,
    ToggleEditor,
}
#[derive(Resource, Default)]
struct PressGate(bool);
#[derive(Resource, Default)]
struct Layout {
    compact: bool,
    width: f32,
    height: f32,
}
#[derive(Resource, Default)]
struct Gesture {
    touch: Option<u64>,
    start: Option<Vec2>,
    last: Vec2,
    moved: bool,
    world: bool,
    pinch: Option<f32>,
}
impl Gesture {
    fn finish_tap(&mut self, released: Option<Vec2>, scale: f32) -> Option<Vec2> {
        let start = self.start.take()?;
        let point = released.unwrap_or(self.last);
        let tapped = self.world
            && !self.moved
            && self.pinch.is_none()
            && point.distance(start) <= drag_slop(self.touch.is_some(), scale);
        self.touch = None;
        tapped.then_some(point)
    }
}

#[derive(Component)]
struct WorldInputBlocker;

#[derive(Component)]
struct InvisibleHotspot;

#[derive(Resource, Default)]
struct TankHold {
    direction: Option<(i8, i8)>,
    keyboard_direction: Option<(i8, i8)>,
    keyboard_fire: bool,
    repeat_in: f32,
    pointer: Option<Option<u64>>,
    fire_pointer: Option<Option<u64>>,
    center: Vec2,
    radius: f32,
    knob: Vec2,
}
#[derive(Component)]
struct TankStick;
#[derive(Component)]
struct TankKnob;
#[derive(Component)]
struct TankFirePad;
fn tank_stick_direction(delta: Vec2, radius: f32, previous: Option<(i8, i8)>) -> Option<(i8, i8)> {
    // A smaller release zone and an axis margin prevent thumb jitter from
    // repeatedly stopping the tank or alternating its direction at 45 degrees.
    if delta.length() < radius * if previous.is_some() { 0.14 } else { 0.20 } {
        return None;
    }
    let horizontal = match previous {
        Some((x, _)) if x != 0 => delta.y.abs() <= delta.x.abs() * 1.25,
        Some(_) => delta.x.abs() > delta.y.abs() * 1.25,
        None => delta.x.abs() > delta.y.abs(),
    };
    if horizontal {
        Some((if delta.x > 0. { 1 } else { -1 }, 0))
    } else {
        Some((0, if delta.y > 0. { 1 } else { -1 }))
    }
}

impl TankHold {
    fn drive(
        &mut self,
        game: &mut TankGame,
        direction: Option<(i8, i8)>,
        firing: bool,
        dt: f32,
    ) -> bool {
        let mut changed = false;
        if let Some(direction) = direction {
            changed |= game.direction != direction;
            game.direction = direction;
            if self.direction.is_none() {
                self.repeat_in = 0.;
            } else {
                self.repeat_in -= dt.clamp(0., 0.1);
            }
            if self.repeat_in <= 0. {
                game.move_player(direction.0, direction.1);
                // Preserve the fractional frame instead of slowing down on
                // displays whose refresh period does not divide 0.18 seconds.
                self.repeat_in = (self.repeat_in + 0.18).max(0.);
                changed = true;
            }
        } else {
            self.repeat_in = 0.;
        }
        self.direction = direction;
        // TankGame owns the firing cooldown. Poll it directly so touch and
        // keyboard firing do not compete through independent repeat timers.
        if firing && game.cooldown <= 0. {
            game.fire();
            changed = true;
        }
        changed
    }
}

#[derive(Resource, Default)]
struct BubbleHold(bool);
#[derive(Resource, Default)]
struct BomberHold {
    direction: Option<(i8, i8)>,
    remaining: f32,
    touch_id: Option<u64>,
    mouse_active: bool,
}
#[derive(Component)]
struct BomberJoystick;
#[derive(Component)]
struct BomberJoystickKnob;
#[derive(Component)]
struct BomberTouchPlace;
#[derive(Resource, Default)]
struct TetrisHold {
    active: bool,
    repeat_in: f32,
}
#[derive(Resource, Default)]
struct FruitSlash {
    last: Option<Vec2>,
}
#[derive(Resource)]
struct Art {
    cloud_walk: CloudArt,
    puzzle: PuzzleArt,
    builder: BuilderArt,
    v3: builder_v3_kit::BuilderV3Art,
    gold_icon: Handle<Image>,
    forest_icon: Handle<Image>,
    descent_icon: Handle<Image>,
    storybook: StorybookArt,
    restaurant_grass: Handle<StandardMaterial>,
    cube: Handle<Mesh>,
    round: Handle<Mesh>,
    grass: Handle<StandardMaterial>,
    island_grass: Handle<StandardMaterial>,
    island_cliff: Handle<StandardMaterial>,
    island_wood: Handle<StandardMaterial>,
    island_ghost: Handle<StandardMaterial>,
    island_crystal: Handle<StandardMaterial>,
    wood: Handle<StandardMaterial>,
    stone: Handle<StandardMaterial>,
    crystal: Handle<StandardMaterial>,
    brick: Handle<StandardMaterial>,
    sand: Handle<StandardMaterial>,
    snow: Handle<StandardMaterial>,
    glass: Handle<StandardMaterial>,
    lamp: Handle<StandardMaterial>,
    leaf: Handle<StandardMaterial>,
    soil: Handle<StandardMaterial>,
    yellow: Handle<StandardMaterial>,
    dark: Handle<StandardMaterial>,
    eye: Handle<StandardMaterial>,
    red: Handle<StandardMaterial>,
    water: Handle<StandardMaterial>,
    font: Handle<Font>,
    sudoku_washi_backdrop: Handle<Image>,
    puzzle_scifi: warm_puzzle_ui::PuzzleSciFiArt,
    math_portrait_background: Handle<Image>,
    piano_stage: Handle<Image>,
    moon_festival_backdrop: Handle<Image>,
    moon_festival_backdrop_portrait: Handle<Image>,
    mushroom_backdrop: Handle<Image>,
    lightpath_background: Handle<Image>,
    lightpath_objects: Handle<Image>,
    lightpath_splitter: Handle<Image>,
    mission_fire_scene: Handle<Image>,
    mission_detective_approved: Handle<Image>,
    mission_detective_steps: [Handle<Image>; 3],
    mission_farm_approved: Handle<Image>,
    mission_farm_seedlings: Handle<Image>,
    mission_farm_growing: Handle<Image>,
    mission_farm_steps: [Handle<Image>; 3],
    farm_lettuce_icon: Handle<Image>,
    mission_pause_overlays: [Handle<Image>; 3],
    mission_success_overlays: [Handle<Image>; 3],
    minesweeper_background: Handle<Image>,
    honey_story: Handle<Image>,
    honey_claw: Handle<Image>,
    honey_jar: Handle<Image>,
    courier_map: Handle<Image>,
    courier_map_portrait: Handle<Image>,
    courier_wide_frame: Handle<Image>,
    courier_title: Handle<Image>,
    courier_chapter_banner: Handle<Image>,
    courier_route_card: Handle<Image>,
    courier_station: Handle<Image>,
    courier_moon_name: Handle<Image>,
    courier_blueberry_name: Handle<Image>,
    courier_candy_name: Handle<Image>,
    courier_progress_title: Handle<Image>,
    courier_fuel: Handle<Image>,
    courier_navigation: Handle<Image>,
    courier_repair: Handle<Image>,
    courier_candy: Handle<Image>,
    courier_asteroids: Handle<Image>,
    courier_parcel: Handle<Image>,
    courier_parcel_slot: Handle<Image>,
    courier_empty_slot: Handle<Image>,
    courier_gift: Handle<Image>,
    rabbit_forest_backdrop: Handle<Image>,
    rabbit_orchard_scene: Handle<Image>,
    rabbit_snow_scene: Handle<Image>,
    rabbit_forest_seam_bridge: Handle<Image>,
    rabbit_orchard_props: Handle<Image>,
    rabbit_home_sprite: Handle<Image>,
    rabbit_home_props: Handle<Image>,
    rabbit_home_ui: Handle<Image>,
    rabbit_retry_dialog: Handle<Image>,
    rabbit_3d: Rabbit3dArt,
    bubble_story: Handle<Image>,
    bubble_bunny: Handle<Image>,
    sky_raid: SkyRaidArt,
    tetris_landscape_backdrop: Handle<Image>,
    tetris_portrait_backdrop: Handle<Image>,
    classic2048_landscape_backdrop: Handle<Image>,
    classic2048_portrait_backdrop: Handle<Image>,
    klotski_landscape_backdrop: Handle<Image>,
    fruit_paper: Handle<Image>,
    fruit_sprites: Handle<Image>,
    fruit_extras: Handle<Image>,
    fruit_sliced: Handle<Image>,
    fruit_sliced_extras: Handle<Image>,
    slots_fruit_symbols: [Handle<Image>; 5],
    bnb: bnb_ui::BnbArt,
    element_backdrop: Handle<Image>,
    element_molecule: Handle<Image>,
    fishing_aquarium: Handle<Image>,
    fishing_fish: Handle<Image>,
    fortune: FortuneArt,
    assault_background: Handle<Image>,
    assault_hero: Handle<Image>,
    assault_combat_atlas: Handle<Image>,
    garden_backdrop: Handle<Image>,
    garden_portrait_backdrop: Handle<Image>,
    garden_plants: Handle<Image>,
    garden_enemies: Handle<Image>,
    garden_props: Handle<Image>,
    garden_v2: GardenV2Art,
    builder_backdrop: Handle<Image>,
    cloud_bridge_backdrop: Handle<Image>,
    island_landscape: Handle<Image>,
    island_free_build: Handle<Image>,
    island_goal_star: Handle<Image>,
    island_star_empty: Handle<Image>,
    island_materials: Handle<Image>,
    tank_sprites: Handle<Image>,
    placement_preview: Handle<StandardMaterial>,
    snake_pixel: Handle<Image>,
    snake_gold: Handle<Image>,
    sokoban_atlas: Handle<Image>,
}

// Small synthesized WAV clips keep the app completely offline and avoid
// shipping music that would distract from the games. They are intentionally
// short: a click confirms an action, a chime celebrates progress, and a low
// tone warns of danger.
#[derive(Resource)]
struct SoundBank {
    tap: Handle<AudioSource>,
    start: Handle<AudioSource>,
    success: Handle<AudioSource>,
    math_success_2: Handle<AudioSource>,
    math_success_4: Handle<AudioSource>,
    math_success_6: Handle<AudioSource>,
    danger: Handle<AudioSource>,
    slice: Handle<AudioSource>,
}

#[derive(Resource, Default)]
struct GameSoundState {
    initialized: bool,
    mode: Option<GameMode>,
    score: u64,
    lives: u8,
    failed: bool,
    lane: i8,
    positive: bool,
    negative: bool,
}

fn synthesized_wav(notes: &[(f32, f32)], gain: f32) -> AudioSource {
    const SAMPLE_RATE: u32 = 22_050;
    let samples = notes
        .iter()
        .flat_map(|&(frequency, duration)| {
            let count = (duration * SAMPLE_RATE as f32).round() as usize;
            (0..count).map(move |index| {
                let time = index as f32 / SAMPLE_RATE as f32;
                let fade = (time / 0.012).min(1.) * ((duration - time) / 0.035).clamp(0., 1.);
                let wave = (std::f32::consts::TAU * frequency * time).sin()
                    + (std::f32::consts::TAU * frequency * 2.01 * time).sin() * 0.16;
                (wave * fade * gain * i16::MAX as f32) as i16
            })
        })
        .collect::<Vec<_>>();
    let data_size = (samples.len() * std::mem::size_of::<i16>()) as u32;
    let mut bytes = Vec::with_capacity(44 + data_size as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_size).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_size.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    AudioSource {
        bytes: bytes.into(),
    }
}

fn play_sound(commands: &mut Commands, source: Handle<AudioSource>, volume: f32) {
    commands.spawn((
        AudioPlayer::new(source),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
    ));
}

fn button_sounds(
    buttons: Query<&Interaction, (Changed<Interaction>, With<Button>)>,
    sounds: Res<SoundBank>,
    mut commands: Commands,
) {
    if buttons
        .iter()
        .any(|interaction| *interaction == Interaction::Pressed)
    {
        play_sound(&mut commands, sounds.tap.clone(), 0.20);
    }
}

fn game_sounds(
    s: Res<Session>,
    sounds: Res<SoundBank>,
    mut state: ResMut<GameSoundState>,
    mut commands: Commands,
) {
    let (score, lives, failed, lane, positive, negative) = match s.mode {
        GameMode::Ball2048 => (
            s.ball.score,
            0,
            s.ball.failed,
            s.ball.lane,
            s.ball.finished,
            false,
        ),
        GameMode::Tetris => (
            u64::from(s.tetris.lines),
            0,
            s.tetris.failed,
            0,
            false,
            false,
        ),
        GameMode::Math => (
            u64::from(s.math.correct_total),
            0,
            false,
            0,
            s.math.solved,
            s.math.wrong.is_some(),
        ),
        GameMode::MusicFactory => (
            s.piano.score as u64,
            0,
            false,
            0,
            false,
            s.piano.last_key.is_some_and(|key| key != s.piano.target()),
        ),
        GameMode::PixelAssault => (
            u64::from(s.assault.score),
            s.assault.lives,
            s.assault.failed,
            0,
            false,
            false,
        ),
        GameMode::MushroomRun => (
            u64::from(s.platform.score),
            s.platform.lives,
            s.platform.failed,
            0,
            s.platform.finished,
            false,
        ),
        GameMode::TankBattle => (
            u64::from(s.tank.score),
            s.tank.lives,
            s.tank.failed,
            0,
            false,
            false,
        ),
        GameMode::Breakout => (
            u64::from(s.breakout.score),
            s.breakout.lives,
            s.breakout.over,
            0,
            s.breakout.won,
            false,
        ),
        GameMode::GardenDefense => (
            s.garden.score as u64,
            0,
            s.garden.over,
            0,
            s.garden.won,
            false,
        ),
        GameMode::Snake => (u64::from(s.snake.score), 0, s.snake.over, 0, false, false),
        GameMode::ElementLab => (
            u64::from(s.elements.score),
            0,
            false,
            0,
            s.elements.finished,
            false,
        ),
        GameMode::SkyRaid => (
            u64::from(s.sky.score),
            s.sky.lives,
            s.sky.failed,
            0,
            false,
            false,
        ),
        GameMode::BubbleIsland => (
            u64::from(s.bubble.score),
            0,
            s.bubble.failed,
            0,
            false,
            false,
        ),
        GameMode::BubbleBomber => (
            u64::from(s.bnb.score),
            s.bnb.lives,
            s.bnb.failed,
            0,
            false,
            false,
        ),
        GameMode::Gatefront => (
            u64::from(s.gatefront.score),
            s.gatefront.squad_count.min(u8::MAX as u32) as u8,
            s.gatefront.screen == gatefront_game::GatefrontScreen::Defeat,
            0,
            s.gatefront.screen == gatefront_game::GatefrontScreen::Victory,
            false,
        ),
        GameMode::GatefrontWeb => (0, 0, false, 0, false, false),
        GameMode::PolyBridge => {
            let sim_stars = s.poly_bridge.sim.as_ref().map(|x| x.earned_stars).unwrap_or(0);
            let done = s.poly_bridge.sim.as_ref().is_some_and(|x| x.outcome == poly_bridge_game::SimOutcome::Victory);
            let failed = s.poly_bridge.sim.as_ref().is_some_and(|x| matches!(x.outcome, poly_bridge_game::SimOutcome::Failed(_)));
            (u64::from(s.poly_bridge.current_cost()), sim_stars, failed, 0, done, false)
        }
        GameMode::BadPiggies => {
            let stars = s.bad_piggies.sim.as_ref().map(|x| x.earned_stars).unwrap_or(0);
            let done = s.bad_piggies.sim.as_ref().is_some_and(|x| x.outcome == bad_piggies_game::SimOutcome::Victory);
            let failed = s.bad_piggies.sim.as_ref().is_some_and(|x| matches!(x.outcome, bad_piggies_game::SimOutcome::Failed(_)));
            (s.bad_piggies.sim.as_ref().map(|x| x.stars_count() as u64).unwrap_or(0), stars, failed, 0, done, false)
        }
        GameMode::Townscaper => (s.townscaper.total_blocks() as u64, 0, false, 0, false, false),
        GameMode::WorldOfGoo => {
            let (stars, done) = match s.world_of_goo.outcome {
                world_of_goo_game::WogOutcome::Victory { stars, .. } => (stars, true),
                world_of_goo_game::WogOutcome::Playing => (0, false),
            };
            (u64::from(s.world_of_goo.collected), stars, false, 0, done, false)
        }
        GameMode::MechaSurvivor => (
            u64::from(s.mecha_survivor.kills),
            s.mecha_survivor.hero.level.min(255) as u8,
            matches!(s.mecha_survivor.screen, mecha_survivor_game::MsScreen::GameOver { victory: false }),
            0,
            matches!(s.mecha_survivor.screen, mecha_survivor_game::MsScreen::GameOver { victory: true }),
            false,
        ),
        GameMode::MathOdyssey => (
            s.math_odyssey.mastered_count() as u64,
            s.math_odyssey.save.streak_days.min(255) as u8,
            false,
            0,
            s.math_odyssey.mastered_count() >= math_odyssey_game::TOTAL_LESSONS,
            false,
        ),
        GameMode::AngryBirds => (
            u64::from(s.angry_birds.score),
            s.angry_birds.alive_pigs().min(255) as u8,
            s.angry_birds.outcome == angry_birds_game::AbOutcome::Defeat,
            0,
            matches!(s.angry_birds.outcome, angry_birds_game::AbOutcome::Victory { .. }),
            false,
        ),
        GameMode::CarrotDefense => (
            u64::from(s.carrot_defense.monsters_defeated),
            s.carrot_defense.carrot_hp.max(0).min(255) as u8,
            s.carrot_defense.outcome == carrot_defense_game::CdOutcome::Defeat,
            0,
            s.carrot_defense.outcome == carrot_defense_game::CdOutcome::Victory,
            false,
        ),
        GameMode::Contra => (
            s.contra.score,
            s.contra.hero.lives.min(255) as u8,
            s.contra.outcome == contra_game::ContraOutcome::GameOver,
            0,
            matches!(
                s.contra.outcome,
                contra_game::ContraOutcome::StageClear
                    | contra_game::ContraOutcome::CampaignVictory
            ),
            false,
        ),
        GameMode::FruitNinja => (
            u64::from(s.fruit.score),
            s.fruit.lives,
            s.fruit.failed,
            0,
            false,
            false,
        ),
        GameMode::Fishing => (u64::from(s.fishing.score), 0, false, 0, false, false),
        GameMode::HoneyHunt => (u64::from(s.honey.score), 0, false, 0, false, false),
        GameMode::MoonFestival => (u64::from(s.moon.score), 0, false, 0, false, false),
        mode if mission_index(mode).is_some() => {
            (0, 0, false, 0, s.mission_done, s.mission_wrong.is_some())
        }
        _ => (0, 0, false, 0, false, false),
    };
    if !state.initialized {
        state.initialized = true;
    } else if state.mode != Some(s.mode) {
        play_sound(&mut commands, sounds.start.clone(), 0.24);
    } else if (!state.failed && failed)
        || lives < state.lives
        || (!state.negative && negative && s.mode != GameMode::Math)
    {
        play_sound(&mut commands, sounds.danger.clone(), 0.30);
    } else if score > state.score || (!state.positive && positive) {
        let source = if s.mode == GameMode::Math {
            if s.math.correct_total >= 6 {
                sounds.math_success_6.clone()
            } else if s.math.correct_total >= 4 {
                sounds.math_success_4.clone()
            } else if s.math.correct_total >= 2 {
                sounds.math_success_2.clone()
            } else {
                sounds.success.clone()
            }
        } else if s.mode == GameMode::FruitNinja {
            sounds.slice.clone()
        } else {
            sounds.success.clone()
        };
        let volume = if s.mode == GameMode::Math {
            (0.22 + s.math.correct_total as f32 * 0.025).min(0.38)
        } else {
            0.26
        };
        play_sound(&mut commands, source, volume);
    } else if s.mode == GameMode::Ball2048 && lane != state.lane {
        play_sound(&mut commands, sounds.tap.clone(), 0.18);
    }
    *state = GameSoundState {
        initialized: true,
        mode: Some(s.mode),
        score,
        lives,
        failed,
        lane,
        positive,
        negative,
    };
}

impl Art {
    fn material(&self, m: Material) -> Handle<StandardMaterial> {
        match m {
            Material::Grass => self.grass.clone(),
            Material::Wood => self.wood.clone(),
            Material::Stone => self.stone.clone(),
            Material::Crystal => self.crystal.clone(),
            Material::Brick => self.brick.clone(),
            Material::Sand => self.sand.clone(),
            Material::Snow => self.snow.clone(),
            Material::Glass => self.glass.clone(),
            Material::Lamp => self.lamp.clone(),
            Material::Leaf => self.leaf.clone(),
        }
    }
}
pub fn run() {
    // All screenshots and QA are accepted only through the Winit-disabled
    // renderer. Offscreen QA injects Bevy touch/key events into the synthetic
    // Window entity; it never sends desktop input.
    let offscreen_capture = std::env::var_os("MAGNET_OFFSCREEN_CAPTURE").is_some();
    let offscreen_qa = offscreen_capture
        && std::env::var_os("MAGNET_OFFSCREEN_QA").is_some()
        && std::env::var_os("MAGNET_QA").is_some()
        && std::env::var_os("MAGNET_CAPTURE").is_some();
    let has_qa_env =
        std::env::vars_os().any(|(key, _)| key.to_string_lossy().starts_with("MAGNET_QA"));
    let has_capture_env =
        std::env::vars_os().any(|(key, _)| key.to_string_lossy().starts_with("MAGNET_CAPTURE"));
    if (has_qa_env && !offscreen_qa) || (has_capture_env && !offscreen_capture) {
        eprintln!(
            "Refusing unisolated QA/capture: QA requires the Winit-disabled offscreen renderer."
        );
        return;
    }
    // These games are built around a tall play field.  Start in the same
    // orientation that they will request after choosing them from the library,
    // so a preview never flashes the wrong layout first.
    let portrait_game = matches!(
        std::env::var("MAGNET_START_GAME").as_deref(),
        Ok("descent") | Ok("ball") | Ok("tetris") | Ok("snake")
    );
    let tank_game = matches!(
        std::env::var("MAGNET_START_GAME").as_deref(),
        Ok("tank") | Ok("train")
    );
    let mission_game = matches!(
        std::env::var("MAGNET_START_GAME").as_deref(),
        Ok("fire") | Ok("detective") | Ok("farm")
    );
    let capture_size = offscreen_capture.then(offscreen_capture_size);
    let mut plugins = DefaultPlugins
        .set(AssetPlugin {
            file_path: asset_directory(),
            ..default()
        })
        .set(WindowPlugin {
            primary_window: Some(Window {
                title: "小游戏中心".into(),
                visible: !offscreen_capture,
                resolution: capture_size
                    .map(|(width, height)| (width as f32, height as f32).into())
                    .unwrap_or_else(|| {
                        if std::env::var_os("MAGNET_PHONE_PREVIEW").is_some() {
                            if portrait_game {
                                (540_f32, 960_f32).into()
                            } else {
                                (960_f32, 540_f32).into()
                            }
                        } else if portrait_game {
                            if std::env::var("MAGNET_START_GAME").as_deref() == Ok("descent") {
                                (600_f32, 900_f32).into()
                            } else {
                                (560_f32, 900_f32).into()
                            }
                        } else if tank_game || mission_game {
                            (1280_f32, 720_f32).into()
                        } else {
                            (1280_f32, 800_f32).into()
                        }
                    }),
                cursor_options: bevy::window::CursorOptions {
                    visible: true,
                    grab_mode: bevy::window::CursorGrabMode::None,
                    ..default()
                },
                ..default()
            }),
            ..default()
        });
    if offscreen_capture {
        plugins = plugins.disable::<bevy::winit::WinitPlugin>().add(
            bevy::app::ScheduleRunnerPlugin::run_loop(std::time::Duration::from_millis(16)),
        );
    }
    let mut app = App::new();
    app.insert_resource(ClearColor(Color::srgb(0.79, 0.88, 0.91)))
        .insert_resource(AmbientLight {
            color: Color::WHITE,
            brightness: 550.,
            ..default()
        })
        .insert_resource(Session::new())
        .init_resource::<ForestTrain>()
        .init_resource::<PressGate>()
        .init_resource::<Gesture>()
        .init_resource::<LibraryDrag>()
        .insert_resource(LibraryOrder::load())
        .init_resource::<TankHold>()
        .init_resource::<SkyHold>()
        .init_resource::<BubbleHold>()
        .init_resource::<ClassicSwipe>()
        .init_resource::<KlotskiSwipe>()
        .init_resource::<SokobanSwipe>()
        .init_resource::<AssaultSwipe>()
        .init_resource::<BomberHold>()
        .init_resource::<TetrisHold>()
        .init_resource::<FruitSlash>()
        .init_resource::<Layout>()
        .init_resource::<GameSoundState>()
        .init_resource::<BreakoutPointer>()
        .init_resource::<contra_ui::ContraInputState>()
        .add_plugins(plugins.set(bevy::render::texture::ImagePlugin::default_nearest()))
        .add_systems(Startup, (setup, setup_descent, setup_gold, setup_forest, magcube_ui::setup_magcube_assets, gatefront_ui::setup_gatefront_assets, poly_bridge_ui::setup_poly_bridge_assets, bad_piggies_ui::setup_bad_piggies_assets, townscaper_ui::setup_townscaper_assets, world_of_goo_ui::setup_world_of_goo_assets, mecha_survivor_ui::setup_mecha_survivor_assets, math_odyssey_ui::setup_math_odyssey_assets, angry_birds_ui::setup_angry_birds_assets, carrot_defense_ui::setup_carrot_defense_assets, contra_ui::setup_contra_assets))
        .add_systems(Update, forest_input.before(rebuild_ui).after(buttons))
        .add_systems(Update, gold_input.before(rebuild_ui).after(buttons))
        .add_systems(Update, descent_input.before(rebuild_ui).after(buttons))
        .add_systems(
            Update,
            (
                (
                    button_feedback,
                    warm_puzzle_ui::scifi_key_feedback,
                    sokoban_feedback,
                    button_sounds,
                )
                    .chain(),
                animate_math,
                math_island_input,
                animate_math_island,
                library_scroll_input,
                (
                    piano_key_input,
                    tetris_key_input,
                    retro_key_input,
                    assault_key_input,
                    platform_key_input,
                    tank_key_input,
                    breakout_key_input,
                    garden_key_input,
                    courier_key_input,
                    rabbit_runner_input,
                    gatefront_ui::gatefront_input,
                    poly_bridge_ui::poly_bridge_input,
                    bad_piggies_ui::bad_piggies_input,
                    townscaper_ui::townscaper_input,
                    world_of_goo_ui::world_of_goo_input,
                    mecha_survivor_ui::mecha_survivor_input,
                    math_odyssey_ui::math_odyssey_input,
                    angry_birds_ui::angry_birds_input,
                    carrot_defense_ui::carrot_defense_input,
                    contra_ui::contra_input,
                )
                    .chain(),
                (
                    sky_key_input,
                    sky_pointer_input,
                    bubble_screen_input,
                    (bnb_ui::bnb_key_input, bnb_ui::bnb_joystick_input).chain(),
                    fruit_screen_input,
                    fishing_screen_input,
                    honey_screen_input,
                )
                    .chain(),
                (ball_key_input, ball_screen_input).chain(),
                (
                    mine_board_input,
                    classic_swipe_input,
                    klotski_swipe_input,
                    sokoban_swipe_input,
                    breakout_pointer_input,
                    garden_input,
                    cloud_walk_input,
                    buttons,
                    tetris_hold_input,
                    tank_touch_hold,
                    platform_touch_hold,
                    assault_swipe_input,
                    assault_touch_hold,
                )
                    .chain(),
                update_builder_preview,
                world_input,
                magcube_ui::magcube_world_input,
                tangram_drag_input,
                (sync_tangram_images, math_odyssey_ui::sync_math_odyssey_canvas, angry_birds_ui::sync_angry_birds_canvas, carrot_defense_ui::sync_carrot_defense_canvas, contra_ui::sync_contra_canvas).chain(),
                (tick, game_sounds).chain(),
                (sync_game_orientation, layout_camera).chain(),
                (
                    rebuild_world,
                    magcube_ui::sync_magcube_3d,
                    gatefront_ui::sync_gatefront_3d,
                    poly_bridge_ui::sync_poly_bridge_3d,
                    bad_piggies_ui::sync_bad_piggies_3d,
                    townscaper_ui::sync_townscaper_3d,
                    world_of_goo_ui::sync_world_of_goo_3d,
                    mecha_survivor_ui::sync_mecha_survivor_3d,
                    math_odyssey_ui::sync_math_odyssey_3d,
                    animate_robot,
                    sync_island_robot_billboard,
                    animate_crystals,
                    animate_ball_scene,
                )
                    .chain(),
                rebuild_ui,
                assault_background_fit,
                (
                    animate_tank_stick,
                    animate_play_ui,
                    animate_builder_actor,
                    animate_puzzle_actor,
                    warm_puzzle_ui::animate_puzzle_scifi_ui,
                    animate_cloud_walk,
                    freebuild_v2::animate_freebuild_v2,
                    rabbit_home_animation,
                    fortune_camera,
                    animate_fortune,
                    animate_slots,
                    animate_arcade,
                    capture_preview,
                )
                    .chain(),
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                gatefront_ui::animate_gatefront_hud_stats,
                gatefront_ui::animate_gatefront_hud_projections,
                gatefront_ui::gatefront_sfx_system,
                poly_bridge_ui::animate_poly_bridge_hud,
                poly_bridge_ui::poly_bridge_sfx_system,
                bad_piggies_ui::animate_bad_piggies_hud,
                bad_piggies_ui::bad_piggies_sfx_system,
                townscaper_ui::townscaper_sfx_system,
                world_of_goo_ui::animate_world_of_goo_hud,
                world_of_goo_ui::world_of_goo_sfx_system,
                mecha_survivor_ui::animate_mecha_survivor_hud,
                mecha_survivor_ui::mecha_survivor_sfx_system,
            )
                .after(rebuild_ui)
                .before(capture_preview),
        )
        .add_systems(Update, normalize_game_buttons.after(rebuild_ui))
        .add_systems(
            PreUpdate,
            storybook::smoke_input
                .after(bevy::input::InputSystem)
                .before(bevy::ui::UiSystem::Focus),
        );
    #[cfg(debug_assertions)]
    if !offscreen_capture || offscreen_qa {
        app.add_plugins(qa::QaPlugin);
    }
    if offscreen_capture && app.is_plugin_added::<bevy::winit::WinitPlugin>() {
        panic!("offscreen capture refused: WinitPlugin would create a native window");
    }
    app.run();
}

fn move_ball_lane(ball: &mut BallGame, direction: i8) -> bool {
    let next = (ball.lane + direction).clamp(0, 2);
    if next == ball.lane {
        false
    } else {
        ball.lane = next;
        true
    }
}

fn garden_key_input(keys: Res<ButtonInput<KeyCode>>, mut s: ResMut<Session>) {
    if s.mode != GameMode::GardenDefense || s.library_open || s.help_open {
        return;
    }
    let mut changed = false;
    for (index, key) in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
    ]
    .into_iter()
    .enumerate()
    {
        if keys.just_pressed(key) {
            s.garden.select(index);
            changed = true;
        }
    }
    if keys.just_pressed(KeyCode::Space) {
        if s.garden.ready {
            s.garden.start();
        } else {
            s.garden.toggle_pause();
        }
        changed = true;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        s.garden.toggle_pause();
        changed = true;
    }
    if keys.just_pressed(KeyCode::KeyR) {
        s.garden.reset();
        changed = true;
    }
    if keys.just_pressed(KeyCode::KeyS) {
        s.garden.toggle_shovel();
        changed = true;
    }
    if keys.just_pressed(KeyCode::KeyC) {
        changed |= s.garden.collect_all() > 0;
    }
    if keys.just_pressed(KeyCode::Escape) && s.garden.shovel {
        s.garden.toggle_shovel();
        changed = true;
    }
    if changed {
        s.ui_dirty = true;
    }
}

fn courier_key_input(keys: Res<ButtonInput<KeyCode>>, mut s: ResMut<Session>) {
    if s.mode != GameMode::SpaceCourier || s.library_open || s.help_open {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        s.reset_run();
        s.library_open = true;
        s.build = false;
        s.editor_open = false;
        s.message = "选择一个想玩的小游戏吧".into();
        s.ui_dirty = true;
    }
}

fn ball_key_input(keys: Res<ButtonInput<KeyCode>>, mut s: ResMut<Session>) {
    if s.library_open
        || s.help_open
        || s.mode != GameMode::Ball2048
        || s.ball.failed
        || s.ball.finished
    {
        return;
    }
    let direction = if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::KeyA) {
        Some(-1)
    } else if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::KeyD) {
        Some(1)
    } else {
        None
    };
    if let Some(direction) = direction {
        if move_ball_lane(&mut s.ball, direction) {
            s.message = if direction < 0 {
                "向左换道。"
            } else {
                "向右换道。"
            }
            .into();
        }
        s.ui_dirty = true;
    }
}

fn ball_screen_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    layout: Res<Layout>,
    mut s: ResMut<Session>,
) {
    if s.library_open {
        return;
    }
    if s.mode != GameMode::Math
        && (s.mode != GameMode::Ball2048 || s.ball.failed || s.ball.finished)
    {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let active = mouse.pressed(MouseButton::Left) || touches.iter().next().is_some();
    if !active {
        s.ball.pointer_x = None;
        return;
    }
    let position = touches
        .iter()
        .next()
        .map(|touch| touch.position())
        .or_else(|| window.cursor_position());
    let Some(position) = position else {
        return;
    };
    if s.mode == GameMode::Math {
        return;
    }
    // Keep the header and large portrait controls out of the gesture field.
    // A tap on a UI action should never also steer the ball behind it.
    let controls_height = if layout.compact { 176. } else { 130. };
    if position.y < if layout.compact { 104. } else { 0. }
        || position.y > window.height() - controls_height
    {
        return;
    }
    // A press on either side still works, while dragging directly across the
    // ball changes lane as soon as the finger/mouse moves enough.
    let center = window.width() * 0.5;
    let direction = match s.ball.pointer_x {
        Some(old) => {
            let delta = position.x - old;
            if delta.abs() >= 22. {
                s.ball.pointer_x = Some(position.x);
                Some(if delta < 0. { -1 } else { 1 })
            } else {
                None
            }
        }
        None => {
            s.ball.pointer_x = Some(position.x);
            let dead_zone = (window.width() * 0.12).max(48.0);
            if position.x < center - dead_zone {
                Some(-1)
            } else if position.x > center + dead_zone {
                Some(1)
            } else {
                None
            }
        }
    };
    if let Some(direction) = direction {
        if move_ball_lane(&mut s.ball, direction) {
            s.message = if direction < 0 {
                "向左换道。"
            } else {
                "向右换道。"
            }
            .into();
            s.ui_dirty = true;
        }
    }
}

fn image_asset_path(png_path: &str) -> String {
    #[cfg(target_os = "android")]
    {
        png_path
            .strip_suffix(".png")
            .map(|stem| format!("{stem}.webp"))
            .unwrap_or_else(|| png_path.to_owned())
    }
    #[cfg(not(target_os = "android"))]
    {
        png_path.to_owned()
    }
}

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut audio_sources: ResMut<Assets<AudioSource>>,
    mut images: ResMut<Assets<Image>>,
) {
    fn clay(materials: &mut Assets<StandardMaterial>, color: Color) -> Handle<StandardMaterial> {
        materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.9,
            ..default()
        })
    }
    let grass = clay(&mut materials, Color::srgb(0.57, 0.76, 0.49));
    let wood = clay(&mut materials, Color::srgb(0.80, 0.59, 0.36));
    let stone = clay(&mut materials, Color::srgb(0.62, 0.70, 0.75));
    let crystal = clay(&mut materials, Color::srgb(0.48, 0.77, 0.79));
    let soil = clay(&mut materials, Color::srgb(0.59, 0.46, 0.34));
    let glass = materials.add(StandardMaterial {
        base_color: Color::srgba(0.35, 0.78, 0.95, 0.38),
        alpha_mode: AlphaMode::Blend,
        metallic: 0.1,
        perceptual_roughness: 0.1,
        ..default()
    });
    let lamp = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.62, 0.15),
        emissive: LinearRgba::new(1.0, 0.25, 0.03, 1.0),
        ..default()
    });
    let art = Art {
        builder: load_builder_art(&assets),
        puzzle: load_puzzle_art(&assets),
        cloud_walk: load_cloud_art(&assets),
        v3: builder_v3_kit::load_builder_v3_art(&assets),
        storybook: load_storybook(&assets),
        restaurant_grass: materials.add(StandardMaterial {
            base_color_texture: Some(assets.load_with_settings(
                image_asset_path("storybook/restaurant-grass.png"),
                |s: &mut bevy::image::ImageLoaderSettings| {
                    s.sampler = bevy::image::ImageSampler::linear()
                },
            )),
            perceptual_roughness: 0.95,
            ..default()
        }),
        cube: meshes.add(Cuboid::new(1., 1., 1.)),
        round: meshes.add(Sphere::new(1.).mesh().uv(16, 12)),
        grass,
        island_grass: materials.add(StandardMaterial {
            base_color_texture: Some(assets.load(image_asset_path("builders/island-grass-v2.png"))),
            perceptual_roughness: 0.9,
            ..default()
        }),
        island_cliff: materials.add(StandardMaterial {
            base_color_texture: Some(assets.load(image_asset_path("builders/island-cliff-v2.png"))),
            perceptual_roughness: 0.9,
            ..default()
        }),
        island_wood: materials.add(StandardMaterial {
            base_color_texture: Some(assets.load(image_asset_path("builders/island-wood-v3.png"))),
            perceptual_roughness: 0.83,
            ..default()
        }),
        island_ghost: materials.add(StandardMaterial {
            base_color: Color::srgba(0.70, 0.97, 1.0, 0.78),
            emissive: LinearRgba::new(0.20, 0.65, 0.85, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        island_crystal: materials.add(StandardMaterial {
            base_color: Color::srgb(0.45, 0.92, 1.0),
            emissive: LinearRgba::new(0.10, 0.48, 0.67, 1.0),
            perceptual_roughness: 0.12,
            ..default()
        }),
        wood,
        stone,
        crystal,
        brick: clay(&mut materials, Color::srgb(0.70, 0.25, 0.18)),
        sand: clay(&mut materials, Color::srgb(0.86, 0.72, 0.42)),
        snow: clay(&mut materials, Color::srgb(0.91, 0.96, 1.0)),
        glass,
        lamp,
        leaf: clay(&mut materials, Color::srgb(0.22, 0.55, 0.22)),
        soil,
        yellow: materials.add(Color::srgb(1., 0.65, 0.13)),
        dark: materials.add(Color::srgb(0.075, 0.16, 0.19)),
        eye: materials.add(StandardMaterial {
            base_color: Color::srgb(0.5, 0.95, 0.96),
            emissive: LinearRgba::new(0.2, 0.7, 0.8, 1.),
            ..default()
        }),
        red: materials.add(Color::srgb(0.93, 0.29, 0.23)),
        water: materials.add(StandardMaterial {
            base_color: Color::srgb(0.79, 0.88, 0.91),
            unlit: true,
            perceptual_roughness: 0.38,
            ..default()
        }),
        font: assets.load("fonts/NotoSansCJKsc-Medium.otf"),
        sudoku_washi_backdrop: assets.load(image_asset_path("sudoku-washi-blossom-v1.png")),
        puzzle_scifi: warm_puzzle_ui::load_puzzle_scifi_art(&assets, image_asset_path),
        math_portrait_background: assets.load_with_settings(
            image_asset_path("storybook/math-garden-portrait-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        piano_stage: assets.load(image_asset_path("piano/stage-backdrop-v1.png")),
        moon_festival_backdrop: assets.load(image_asset_path("moon-festival-backdrop-v2.png")),
        moon_festival_backdrop_portrait: assets
            .load(image_asset_path("moon-festival-backdrop-v1.png")),
        mushroom_backdrop: assets.load(image_asset_path("mushroom-jump-backdrop-v1.png")),
        forest_icon: assets.load(image_asset_path("forest_train/approved.png")),
        descent_icon: assets.load(image_asset_path("descent/mine-atlas.png")),
        gold_icon: assets.load(image_asset_path("gold_runner/temple-atlas.png")),
        mission_fire_scene: assets.load(image_asset_path("learning/fire-rescue-scene-v1.png")),
        mission_detective_approved: assets.load(image_asset_path(
            "learning/detective-gallery-evidence-v1.png",
        )),
        mission_detective_steps: [
            assets.load(image_asset_path(
                "learning/detective-gallery-evidence-v1.png",
            )),
            assets.load(image_asset_path(
                "learning/detective-gallery-evidence-v1.png",
            )),
            assets.load(image_asset_path(
                "learning/detective-gallery-evidence-v1.png",
            )),
        ],
        mission_farm_approved: assets
            .load(image_asset_path("learning/farm-greenhouse-beds-v1.png")),
        mission_farm_seedlings: assets.load(image_asset_path(
            "learning/farm-greenhouse-seedlings-v1.png",
        )),
        mission_farm_growing: assets
            .load(image_asset_path("learning/farm-greenhouse-growing-v1.png")),
        mission_farm_steps: [
            assets.load(image_asset_path("learning/farm-step2-v2.png")),
            assets.load(image_asset_path("learning/farm-step3-v2.png")),
            assets.load(image_asset_path("learning/farm-step4-v2.png")),
        ],
        farm_lettuce_icon: assets.load(image_asset_path("learning/farm-lettuce-seedling-v1.png")),
        mission_pause_overlays: [
            assets.load(image_asset_path("learning/fire-pause-overlay-v2.png")),
            assets.load(image_asset_path("learning/detective-pause-overlay-v2.png")),
            assets.load(image_asset_path("learning/farm-pause-overlay-v2.png")),
        ],
        mission_success_overlays: [
            assets.load(image_asset_path("learning/fire-success-overlay-v2.png")),
            assets.load(image_asset_path(
                "learning/detective-success-overlay-v2.png",
            )),
            assets.load(image_asset_path("learning/farm-success-overlay-v2.png")),
        ],
        minesweeper_background: assets.load(image_asset_path(
            "minesweeper/ice-expedition-background-v1.png",
        )),
        honey_story: assets.load(image_asset_path("honey/honey-hunt-canopy-v2.png")),
        honey_claw: assets.load(image_asset_path("honey/crane-claw-v1.png")),
        honey_jar: assets.load(image_asset_path("honey/honey-jar-v1.png")),
        courier_map: assets.load(image_asset_path("courier/space-map-v1.png")),
        courier_map_portrait: assets.load(image_asset_path("courier/space-map-portrait-v1.png")),
        courier_wide_frame: assets.load(image_asset_path("courier/wide-frame-approved-v1.png")),
        courier_title: assets.load(image_asset_path("courier/title-logo-v1.png")),
        courier_chapter_banner: assets.load(image_asset_path("courier/chapter-banner-v1.png")),
        courier_route_card: assets.load(image_asset_path("courier/route-card-v1.png")),
        courier_station: assets.load(image_asset_path("courier/station-button-v1.png")),
        courier_moon_name: assets.load(image_asset_path("courier/moon-name-v1.png")),
        courier_blueberry_name: assets.load(image_asset_path("courier/blueberry-name-v1.png")),
        courier_candy_name: assets.load(image_asset_path("courier/candy-name-v1.png")),
        courier_progress_title: assets.load(image_asset_path("courier/progress-title-v1.png")),
        courier_fuel: assets.load(image_asset_path("courier/fuel-icon-v1.png")),
        courier_navigation: assets.load(image_asset_path("courier/navigation-icon-v1.png")),
        courier_repair: assets.load(image_asset_path("courier/repair-icon-v1.png")),
        courier_candy: assets.load(image_asset_path("courier/candy-icon-v1.png")),
        courier_asteroids: assets.load(image_asset_path("courier/asteroid-card-v1.png")),
        courier_parcel: assets.load(image_asset_path("courier/parcel-icon-v1.png")),
        courier_parcel_slot: assets.load(image_asset_path("courier/parcel-slot-v1.png")),
        courier_empty_slot: assets.load(image_asset_path("courier/empty-slot-v1.png")),
        courier_gift: assets.load(image_asset_path("courier/gift-v1.png")),
        rabbit_forest_backdrop: assets.load_with_settings(
            image_asset_path("rabbit/rabbit-forest-course-backdrop-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        rabbit_orchard_scene: assets.load_with_settings(
            image_asset_path("rabbit/rabbit-orchard-atlas-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        rabbit_snow_scene: assets.load_with_settings(
            image_asset_path("rabbit/rabbit-snow-atlas-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        rabbit_forest_seam_bridge: assets.load_with_settings(
            image_asset_path("rabbit/rabbit-forest-seam-bridge-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        rabbit_orchard_props: assets.load_with_settings(
            image_asset_path("rabbit/rabbit-orchard-props-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        rabbit_home_sprite: assets.load_with_settings(
            image_asset_path("rabbit/rabbit-motion-v2-atlas.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        rabbit_home_props: assets.load_with_settings(
            image_asset_path("rabbit/rabbit-sprint-props-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        rabbit_home_ui: assets.load_with_settings(
            image_asset_path("rabbit/rabbit-sprint-ui-v2.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        rabbit_retry_dialog: assets.load_with_settings(
            image_asset_path("rabbit/rabbit-retry-dialog-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        rabbit_3d: {
            let repeat_linear = |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::Descriptor(
                    bevy::image::ImageSamplerDescriptor {
                        address_mode_u: bevy::image::ImageAddressMode::Repeat,
                        address_mode_v: bevy::image::ImageAddressMode::Repeat,
                        mag_filter: bevy::image::ImageFilterMode::Linear,
                        min_filter: bevy::image::ImageFilterMode::Linear,
                        ..default()
                    },
                );
            };
            let clamp_linear = |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::Descriptor(
                    bevy::image::ImageSamplerDescriptor {
                        address_mode_u: bevy::image::ImageAddressMode::ClampToEdge,
                        address_mode_v: bevy::image::ImageAddressMode::ClampToEdge,
                        mag_filter: bevy::image::ImageFilterMode::Linear,
                        min_filter: bevy::image::ImageFilterMode::Linear,
                        ..default()
                    },
                );
            };
            Rabbit3dArt {
                sky_vista: assets.load_with_settings(image_asset_path("rabbit_3d/sky-forest-vista.png"), clamp_linear),
                tex_bridge_planks: assets.load_with_settings(image_asset_path("rabbit_3d/tex-bridge-planks.png"), repeat_linear),
                tex_meadow_grass: assets.load_with_settings(image_asset_path("rabbit_3d/tex-meadow-grass.png"), repeat_linear),
                tex_fairytale_path: assets.load_with_settings(image_asset_path("rabbit_3d/tex-fairytale-path.png"), repeat_linear),
                tex_river_water: assets.load_with_settings(image_asset_path("rabbit_3d/tex-river-water.png"), repeat_linear),
                bunny_frames: [
                    assets.load_with_settings(image_asset_path("rabbit_3d/bunny-run-0.png"), clamp_linear),
                    assets.load_with_settings(image_asset_path("rabbit_3d/bunny-run-1.png"), clamp_linear),
                    assets.load_with_settings(image_asset_path("rabbit_3d/bunny-run-2.png"), clamp_linear),
                    assets.load_with_settings(image_asset_path("rabbit_3d/bunny-jump.png"), clamp_linear),
                ],
                tex_bark_oak: assets.load_with_settings(image_asset_path("rabbit_3d/tex-bark-oak.png"), repeat_linear),
                leaf_cluster: assets.load_with_settings(image_asset_path("rabbit_3d/leaf-cluster-pixar.png"), clamp_linear),
                fx_fairy_glow: assets.load_with_settings(image_asset_path("rabbit_3d/fx-fairy-glow.png"), clamp_linear),
                fx_sunbeam: assets.load_with_settings(image_asset_path("rabbit_3d/fx-sunbeam.png"), clamp_linear),
                fx_water_foam: assets.load_with_settings(image_asset_path("rabbit_3d/fx-water-foam.png"), repeat_linear),
                prop_wildflowers: assets.load_with_settings(image_asset_path("rabbit_3d/prop-wildflowers.png"), clamp_linear),
                prop_flower_arch: assets.load_with_settings(image_asset_path("rabbit_3d/prop-flower-arch.png"), clamp_linear),
                prop_treehouse: assets.load_with_settings(image_asset_path("rabbit_3d/prop-treehouse.png"), clamp_linear),
                prop_boulder_moss: assets.load_with_settings(image_asset_path("rabbit_3d/prop-boulder-moss.png"), clamp_linear),
                prop_mushroom: assets.load_with_settings(image_asset_path("rabbit_3d/prop-mushroom.png"), clamp_linear),
                prop_carrot: assets.load_with_settings(image_asset_path("rabbit_3d/prop-carrot.png"), clamp_linear),
                prop_crate: assets.load_with_settings(image_asset_path("rabbit_3d/prop-crate.png"), clamp_linear),
                prop_acorn: assets.load_with_settings(image_asset_path("rabbit_3d/prop-acorn.png"), clamp_linear),
            }
        },
        lightpath_background: assets.load_with_settings(
            image_asset_path("lightpath/blue-optics-board-v2.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        lightpath_objects: assets.load_with_settings(
            image_asset_path("lightpath/optical-objects-v2.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        lightpath_splitter: assets.load_with_settings(
            image_asset_path("lightpath/splitter-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        bubble_story: assets.load(image_asset_path("bubble/storybook-sky-v1.png")),
        bubble_bunny: assets.load(image_asset_path("bubble/bubble-bunny-mascot-v1.png")),
        sky_raid: load_sky_raid_art(&assets),
        tetris_landscape_backdrop: assets
            .load(image_asset_path("tetris/retro-arcade-landscape-v1.png")),
        tetris_portrait_backdrop: assets
            .load(image_asset_path("tetris/retro-arcade-portrait-v1.png")),
        classic2048_landscape_backdrop: assets.load(image_asset_path(
            "storybook/classic2048-paper-landscape-v2.png",
        )),
        classic2048_portrait_backdrop: assets.load(image_asset_path(
            "storybook/classic2048-paper-portrait-v2.png",
        )),
        klotski_landscape_backdrop: assets.load(image_asset_path(
            "storybook/klotski-landscape-backdrop-v1.png",
        )),
        fruit_paper: assets.load(image_asset_path("fruit/fruit-ninja-board-v1.png")),
        fruit_sprites: assets.load(image_asset_path("fruit/fruit-sprites-v1.png")),
        fruit_extras: assets.load(image_asset_path("fruit/fruit-extras-v1.png")),
        fruit_sliced: assets.load(image_asset_path("fruit/fruit-sliced-atlas-v1.png")),
        fruit_sliced_extras: assets.load(image_asset_path("fruit/fruit-sliced-extras-v1.png")),
        slots_fruit_symbols: [
            assets.load(image_asset_path("slots/fruits/fruit-1.png")),
            assets.load(image_asset_path("slots/fruits/fruit-2.png")),
            assets.load(image_asset_path("slots/fruits/fruit-3.png")),
            assets.load(image_asset_path("slots/fruits/fruit-4.png")),
            assets.load(image_asset_path("slots/fruits/fruit-5.png")),
        ],
        bnb: bnb_ui::load_bnb_art(&assets),
        element_backdrop: assets.load(image_asset_path("elements/chemistry-lab-backdrop-v1.png")),
        element_molecule: assets.load(image_asset_path("elements/water-molecule-v1.png")),
        fishing_aquarium: assets.load(image_asset_path("fishing/aquarium-v2.png")),
        fishing_fish: assets.load(image_asset_path("fishing/fish-atlas-v1.png")),
        fortune: FortuneArt::load(&assets),
        assault_background: assets.load(image_asset_path("assault/industrial-outpost-v1.png")),
        assault_hero: assets.load(image_asset_path("assault/explorer-hero-v1.png")),
        assault_combat_atlas: assets.load(image_asset_path("assault/combat-atlas-v1.png")),
        garden_backdrop: assets.load_with_settings(
            image_asset_path("garden/backdrop-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        garden_portrait_backdrop: assets.load(image_asset_path("garden/backdrop-portrait-v1.png")),
        garden_plants: assets.load_with_settings(
            image_asset_path("garden/plants-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        garden_enemies: assets.load_with_settings(
            image_asset_path("garden/enemies-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        garden_props: assets.load_with_settings(
            image_asset_path("garden/props-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        garden_v2: load_garden_v2_art(&assets, &mut images),
        builder_backdrop: assets.load_with_settings(
            image_asset_path("builders/island-sky-v4.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        cloud_bridge_backdrop: assets.load_with_settings(
            image_asset_path("builders/cloud-bridge-sky-v1.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
        island_landscape: assets.load(image_asset_path("builders/island-landscape-v4.png")),
        island_free_build: assets.load(image_asset_path("builders/island-free-build-v1.png")),
        island_goal_star: assets.load(image_asset_path("builders/island-goal-star-v1.png")),
        island_star_empty: assets.load(image_asset_path("builders/island-star-empty-v1.png")),
        island_materials: assets.load(image_asset_path("builders/island-materials-v2.png")),
        tank_sprites: assets.load(image_asset_path("tank/tank-sprites-v4.png")),
        placement_preview: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.83, 0.25, 0.46),
            emissive: LinearRgba::new(0.45, 0.28, 0.02, 1.0),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        snake_pixel: assets.load(image_asset_path("snake/pixel-large-approved-v1.png")),
        snake_gold: assets.load(image_asset_path("snake/pixel-gold-apple-v1.png")),
        sokoban_atlas: assets.load_with_settings(
            image_asset_path("sokoban/approved-atlas.png"),
            |settings: &mut bevy::image::ImageLoaderSettings| {
                settings.sampler = bevy::image::ImageSampler::linear();
            },
        ),
    };
    let offscreen_target = if std::env::var_os("MAGNET_OFFSCREEN_CAPTURE").is_some() {
        let (width, height) = offscreen_capture_size();
        let mut image = Image::new_fill(
            Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &[0, 0, 0, 0],
            TextureFormat::bevy_default(),
            bevy::asset::RenderAssetUsages::default(),
        );
        image.texture_descriptor.usage = TextureUsages::RENDER_ATTACHMENT
            | TextureUsages::TEXTURE_BINDING
            | TextureUsages::COPY_SRC;
        let image = images.add(image);
        commands.insert_resource(OffscreenRenderTarget {
            image: image.clone(),
        });
        Some(image)
    } else {
        None
    };
    let render_target = offscreen_target.map(RenderTarget::from);
    commands.spawn((
        Camera3d::default(),
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            target: render_target.clone().unwrap_or_default(),
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedHorizontal {
                viewport_width: 16.8,
            },
            ..OrthographicProjection::default_3d()
        }),
        Tonemapping::None,
        Transform::from_xyz(12., 16., 17.).looking_at(Vec3::ZERO, Vec3::Y),
        GameCamera,
    ));
    commands.spawn((
        Camera2d,
        Camera {
            order: 2,
            clear_color: ClearColorConfig::None,
            target: render_target.clone().unwrap_or_default(),
            ..default()
        },
        bevy::ui::IsDefaultUiCamera,
    ));
    let builder_backdrop_camera = commands
        .spawn((
            Camera2d,
            Camera {
                order: 0,
                clear_color: ClearColorConfig::Custom(Color::srgb(0.49, 0.78, 0.96)),
                target: render_target.unwrap_or_default(),
                ..default()
            },
            bevy::render::view::RenderLayers::layer(1),
            BuilderBackdropCamera,
        ))
        .id();
    let mut builder_background = ImageNode::new(art.builder_backdrop.clone());
    builder_background.image_mode = NodeImageMode::Stretch;
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            ..default()
        },
        builder_background,
        UiTargetCamera(builder_backdrop_camera),
        bevy::render::view::RenderLayers::layer(1),
        Visibility::Visible,
        BuilderBackdrop,
    ));
    let mut island_plate = ImageNode::new(art.island_landscape.clone());
    island_plate.image_mode = NodeImageMode::Stretch;
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(125.),
            top: Val::Px(215.),
            width: Val::Px(760.),
            height: Val::Px(475.),
            ..default()
        },
        island_plate,
        UiTargetCamera(builder_backdrop_camera),
        bevy::render::view::RenderLayers::layer(1),
        Visibility::Visible,
        IslandPlate,
    ));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(640.),
            top: Val::Px(420.),
            width: Val::Px(95.),
            height: Val::Px(95.),
            display: Display::None,
            ..default()
        },
        ImageNode::new(art.island_goal_star.clone()),
        UiTargetCamera(builder_backdrop_camera),
        bevy::render::view::RenderLayers::layer(1),
        IslandGoalSprite,
    ));
    commands.spawn((
        Mesh3d(art.cube.clone()),
        MeshMaterial3d(art.placement_preview.clone()),
        Transform::from_scale(Vec3::splat(1.015)),
        Visibility::Hidden,
        BuilderGhost,
    ));
    commands.spawn((
        MainSunLight,
        DirectionalLight {
            illuminance: 4500.,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_xyz(-4., 12., 8.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands
        .spawn((
            Transform::from_scale(Vec3::splat(1.28)),
            Visibility::default(),
            Robot,
        ))
        .with_children(|p| {
            let parts = [
                (
                    Vec3::new(0., 0.46, 0.),
                    Vec3::new(0.52, 0.52, 0.50),
                    art.snow.clone(),
                ),
                (
                    Vec3::new(0., 0.96, 0.),
                    Vec3::new(0.70, 0.53, 0.67),
                    art.yellow.clone(),
                ),
                (
                    Vec3::new(0.358, 0.97, 0.),
                    Vec3::new(0.018, 0.35, 0.48),
                    art.dark.clone(),
                ),
                (
                    Vec3::new(0.372, 1., -0.13),
                    Vec3::new(0.024, 0.16, 0.075),
                    art.eye.clone(),
                ),
                (
                    Vec3::new(0.372, 1., 0.13),
                    Vec3::new(0.024, 0.16, 0.075),
                    art.eye.clone(),
                ),
                (
                    Vec3::new(0., 1.33, 0.),
                    Vec3::new(0.05, 0.23, 0.05),
                    art.dark.clone(),
                ),
                (
                    Vec3::new(0., 1.46, 0.),
                    Vec3::splat(0.13),
                    art.yellow.clone(),
                ),
                (
                    Vec3::new(0.08, 0.1, -0.20),
                    Vec3::new(0.46, 0.18, 0.20),
                    art.dark.clone(),
                ),
                (
                    Vec3::new(0.08, 0.1, 0.20),
                    Vec3::new(0.46, 0.18, 0.20),
                    art.dark.clone(),
                ),
                (
                    Vec3::new(0., 0.5, -0.36),
                    Vec3::new(0.20, 0.34, 0.18),
                    art.yellow.clone(),
                ),
                (
                    Vec3::new(0., 0.5, 0.36),
                    Vec3::new(0.20, 0.34, 0.18),
                    art.yellow.clone(),
                ),
            ];
            for (pos, scale, mat) in parts {
                p.spawn((
                    Mesh3d(art.cube.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_translation(pos).with_scale(scale),
                ));
            }
        });
    commands.spawn((
        IslandRobotBillboard,
        Mesh3d(meshes.add(Rectangle::new(1., 1.))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(assets.load(image_asset_path("builders/island-robot-v1.png"))),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        })),
        Transform::from_scale(Vec3::new(2.8, 2.8, 1.)),
        Visibility::Hidden,
    ));
    commands.insert_resource(art);
    commands.insert_resource(SoundBank {
        tap: audio_sources.add(synthesized_wav(&[(660., 0.045)], 0.24)),
        start: audio_sources.add(synthesized_wav(&[(392., 0.055), (523., 0.10)], 0.22)),
        success: audio_sources.add(synthesized_wav(
            &[(523., 0.055), (659., 0.065), (784., 0.12)],
            0.20,
        )),
        math_success_2: audio_sources.add(synthesized_wav(
            &[(523., 0.05), (659., 0.05), (784., 0.06), (988., 0.13)],
            0.19,
        )),
        math_success_4: audio_sources.add(synthesized_wav(
            &[
                (523., 0.05),
                (659., 0.05),
                (784., 0.05),
                (988., 0.06),
                (1175., 0.16),
            ],
            0.19,
        )),
        math_success_6: audio_sources.add(synthesized_wav(
            &[
                (523., 0.05),
                (659., 0.05),
                (784., 0.05),
                (988., 0.05),
                (1175., 0.05),
                (1568., 0.18),
            ],
            0.19,
        )),
        danger: audio_sources.add(synthesized_wav(&[(180., 0.16), (130., 0.20)], 0.22)),
        slice: audio_sources.add(synthesized_wav(&[(300., 0.035), (620., 0.075)], 0.20)),
    });
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn layout_camera(
    mut commands: Commands,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<
        (Entity, &mut Camera, &mut Transform, &mut Projection),
        (With<GameCamera>, Without<bevy::ui::IsDefaultUiCamera>),
    >,
    mut main_sun: Query<&mut Visibility, (With<MainSunLight>, Without<BuilderBackdrop>)>,
    mut ambient: ResMut<AmbientLight>,
    mut backdrop_camera: Query<
        &mut Camera,
        (
            With<BuilderBackdropCamera>,
            Without<GameCamera>,
            Without<bevy::ui::IsDefaultUiCamera>,
        ),
    >,
    mut backdrop_visibility: Query<
        (&mut Visibility, &mut ImageNode, &mut Node),
        (
            With<BuilderBackdrop>,
            Without<IslandPlate>,
            Without<IslandGoalSprite>,
        ),
    >,
    mut island_plate: Query<&mut Node, (With<IslandPlate>, Without<IslandGoalSprite>)>,
    mut island_goal_sprite: Query<&mut Node, (With<IslandGoalSprite>, Without<IslandPlate>)>,
    mut ui_scale: ResMut<UiScale>,
    mut layout: ResMut<Layout>,
    s: Res<Session>,
    art: Res<Art>,
    mc_assets: Option<Res<magcube_ui::MagCubeAssets>>,
    mut cam_cache: Local<(Option<UVec2>, u8, Option<bool>)>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let (ref mut last_physical_size, ref mut resize_cooldown, ref mut gf_fog_mood) = *cam_cache;
    let physical_size = UVec2::new(
        window.resolution.physical_width(),
        window.resolution.physical_height(),
    );
    if *last_physical_size != Some(physical_size) {
        *last_physical_size = Some(physical_size);
        // The surface color texture may still belong to the previous window
        // size while Bevy has already recreated the depth texture. Suppress
        // this camera briefly so those attachments are never mixed in a pass.
        *resize_cooldown = 3;
    }
    let show_builder_backdrop = magcube_ui::is_magcube_mode(s.mode) && !s.library_open;
    if let Ok(mut camera) = backdrop_camera.single_mut() {
        camera.is_active = show_builder_backdrop;
    }
    if let Ok((mut visibility, mut image, mut backdrop_node)) = backdrop_visibility.single_mut() {
        *visibility = if show_builder_backdrop {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if let Some(ref mca) = mc_assets {
            if magcube_ui::is_magcube_mode(s.mode) {
                image.image = magcube_ui::backdrop_image_for(mca, &s.magcube);
            }
        } else {
            image.image = art.builder_backdrop.clone();
        }
        backdrop_node.left = Val::Px(0.);
        backdrop_node.top = Val::Px(0.);
        backdrop_node.width = Val::Percent(100.);
        backdrop_node.height = Val::Percent(100.);
    }
    // Portrait phones are tall, so height alone cannot identify their compact
    // touch layout.  A narrow viewport needs the same treatment as a short one.
    let compact = cfg!(target_os = "android") || window.height() < 650. || window.width() < 650.;
    if let Ok(mut plate) = island_plate.single_mut() {
        if s.mode == GameMode::FreeBuild && compact {
            plate.left = Val::Px(85.);
            plate.top = Val::Px(72.);
            plate.width = Val::Px(585.);
            plate.height = Val::Px(360.);
        } else if s.mode == GameMode::FreeBuild {
            plate.left = Val::Px(100.);
            plate.top = Val::Px(114.);
            plate.width = Val::Px(790.);
            plate.height = Val::Px(505.);
        } else if compact {
            plate.left = Val::Px(60.);
            plate.top = Val::Px(70.);
            plate.width = Val::Px(585.);
            plate.height = Val::Px(366.);
        } else {
            plate.left = Val::Px(125.);
            plate.top = Val::Px(215.);
            plate.width = Val::Px(760.);
            plate.height = Val::Px(475.);
        }
    }
    if let Ok(mut goal) = island_goal_sprite.single_mut() {
        let illustrated_goal = !builder_mode(&s)
            && s.mode == GameMode::Island
            && !s.island_3d_view
            && island_base_intact(&s.work)
            && s.work.level == 3;
        goal.display = if illustrated_goal {
            Display::Flex
        } else {
            Display::None
        };
        if compact {
            goal.left = Val::Px(457.);
            goal.top = Val::Px(228.);
            goal.width = Val::Px(75.);
            goal.height = Val::Px(75.);
        } else {
            goal.left = Val::Px(640.);
            goal.top = Val::Px(420.);
            goal.width = Val::Px(95.);
            goal.height = Val::Px(95.);
        }
    }
    if layout.compact != compact
        || layout.width != window.width()
        || layout.height != window.height()
    {
        *layout = Layout {
            compact,
            width: window.width(),
            height: window.height(),
        };
    }
    let scale = if compact && s.mode == GameMode::MushroomRun && window.width() > window.height() {
        (window.width() / 960.).max(window.height() / 540.)
    } else if compact && window.height() > window.width() {
        (window.width() / 540.).min(window.height() / 960.)
    } else if compact {
        (window.width() / 960.).min(window.height() / 540.)
    } else {
        (window.width() / 1280.).min(window.height() / 760.)
    }
    .max(0.2);
    ui_scale.0 = scale;
    if let Ok((_, _, mut node)) = backdrop_visibility.single_mut() {
        if builder_mode(&s) {
            let cover = (window.width() / 1672.).max(window.height() / 941.);
            let size = Vec2::new(1672., 941.) * cover;
            node.left = Val::Px((window.width() - size.x) * 0.5 / scale);
            node.top = Val::Px((window.height() - size.y) * 0.5 / scale);
            node.width = Val::Px(size.x / scale);
            node.height = Val::Px(size.y / scale);
        } else {
            node.left = Val::Px(0.);
            node.top = Val::Px(0.);
            node.width = Val::Percent(100.);
            node.height = Val::Percent(100.);
        }
    }
    let Ok((cam_entity, mut camera, mut transform, mut projection)) = cameras.single_mut() else {
        return;
    };
    if s.mode == GameMode::RabbitHome || s.mode == GameMode::Gatefront || s.mode == GameMode::PolyBridge || s.mode == GameMode::BadPiggies || s.mode == GameMode::Townscaper || s.mode == GameMode::WorldOfGoo || s.mode == GameMode::MechaSurvivor || s.mode == GameMode::MathOdyssey || s.mode == GameMode::AngryBirds || s.mode == GameMode::CarrotDefense || s.mode == GameMode::Contra {
        for mut sun_vis in &mut main_sun {
            *sun_vis = Visibility::Hidden;
        }
        if s.mode == GameMode::RabbitHome {
            ambient.color = Color::srgb(0.86, 0.94, 1.0);
            ambient.brightness = 960.0;
        }
    } else {
        for mut sun_vis in &mut main_sun {
            *sun_vis = Visibility::Visible;
        }
        ambient.color = Color::WHITE;
        ambient.brightness = 550.0;
        if s.mode != GameMode::Gatefront {
            *gf_fog_mood = None;
            commands.entity(cam_entity).remove::<DistanceFog>();
        }
    }
    camera.is_active = *resize_cooldown == 0;
    *resize_cooldown = resize_cooldown.saturating_sub(1);
    if magcube_ui::is_magcube_mode(s.mode) && !s.library_open {
        ambient.color = match s.magcube.sky_mood {
            magcube_game::SkyMood::Night if s.magcube.mode == magcube_game::MagCubeMode::Sandbox => {
                Color::srgb(0.45, 0.56, 0.85)
            }
            magcube_game::SkyMood::Sunset if s.magcube.mode == magcube_game::MagCubeMode::Sandbox => {
                Color::srgb(1.0, 0.86, 0.78)
            }
            _ => Color::srgb(0.95, 0.98, 1.0),
        };
        ambient.brightness = match s.magcube.sky_mood {
            magcube_game::SkyMood::Night if s.magcube.mode == magcube_game::MagCubeMode::Sandbox => 280.0,
            magcube_game::SkyMood::Sunset if s.magcube.mode == magcube_game::MagCubeMode::Sandbox => 540.0,
            _ => 720.0,
        };
        magcube_ui::update_magcube_camera(&s.magcube, &mut camera, &mut projection, &mut transform);
        return;
    }
    if builder_mode(&s) {
        camera.is_active &= !builder_illustrated(&s);
        let (k, offset) = builder_canvas(window.width(), window.height());
        let dpi = window.scale_factor();
        camera.viewport = Some(Viewport {
            physical_position: ((offset + Vec2::new(110., 125.) * k) * dpi).as_uvec2(),
            physical_size: (Vec2::new(1180., if s.build { 640. } else { 460. }) * k * dpi)
                .as_uvec2(),
            ..default()
        });
        camera.clear_color = ClearColorConfig::None;
        let radius = 30.4;
        let horizontal = radius * s.pitch.cos();
        *transform = Transform::from_xyz(
            s.yaw.sin() * horizontal,
            radius * s.pitch.sin(),
            s.yaw.cos() * horizontal,
        )
        .looking_at(Vec3::ZERO, Vec3::Y);
        let mut ortho = OrthographicProjection::default_3d();
        ortho.scaling_mode = ScalingMode::AutoMin {
            min_width: s.zoom,
            min_height: s.zoom * 0.7,
        };
        *projection = Projection::Orthographic(ortho);
        return;
    }
    if s.mode == GameMode::CrystalGarden {
        let k = (window.width() / 1672.).min(window.height() / 941.);
        let offset =
            (Vec2::new(window.width(), window.height()) - Vec2::new(1672., 941.) * k) * 0.5;
        let dpi = window.scale_factor();
        camera.viewport = Some(Viewport {
            physical_position: ((offset + Vec2::new(355., 125.) * k) * dpi).as_uvec2(),
            physical_size: (Vec2::new(962., 655.) * k * dpi).as_uvec2(),
            ..default()
        });
        camera.clear_color = ClearColorConfig::None;
        let mut p = OrthographicProjection::default_3d();
        p.scaling_mode = ScalingMode::AutoMin {
            min_width: s.zoom * 1.1,
            min_height: s.zoom * 0.85,
        };
        *projection = Projection::Orthographic(p);
        let radius = 30.4;
        let horizontal = radius * s.pitch.cos();
        *transform = Transform::from_xyz(
            s.yaw.sin() * horizontal,
            radius * s.pitch.sin(),
            s.yaw.cos() * horizontal,
        )
        .looking_at(Vec3::ZERO, Vec3::Y);
        return;
    }
    if s.mode == GameMode::Math {
        let origin = Vec2::new(16., 108.) * scale;
        let size = Vec2::new(
            window.width() - 32. * scale,
            (window.height() - 304. * scale).max(100.),
        );
        camera.viewport = Some(Viewport {
            physical_position: (origin * window.scale_factor()).as_uvec2(),
            physical_size: (size * window.scale_factor()).as_uvec2(),
            ..default()
        });
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(1.0, 0.97, 0.91));
        let mut p = OrthographicProjection::default_3d();
        p.scaling_mode = ScalingMode::AutoMin {
            min_width: 20.,
            min_height: 10.,
        };
        let kick = if s.cheer > 0. {
            (s.cheer * 34.).sin() * s.cheer * (0.025 + s.math.correct_total.min(6) as f32 * 0.003)
        } else {
            0.
        };
        *projection = Projection::Orthographic(p);
        *transform = Transform::from_xyz(s.yaw.sin() * 18. + kick, 15., s.yaw.cos() * 18.)
            .looking_at(Vec3::new(0., 0., 0.), Vec3::Y);
        return;
    }
    if s.mode == GameMode::Ball2048 {
        camera.viewport = None;
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.54, 0.77, 0.94));
        if !matches!(*projection, Projection::Perspective(_)) {
            *projection = Projection::Perspective(PerspectiveProjection {
                fov: 52_f32.to_radians(),
                near: 0.1,
                far: 240.,
                ..default()
            });
        }
        let lane_x = if s.mode == GameMode::Math {
            0.
        } else {
            (s.ball.lane as f32 - 1.) * 2.5
        };
        let shake = if s.ball.failed {
            (s.ball.effect * 50.).sin() * s.ball.effect * 0.22
        } else {
            0.
        };
        *transform = Transform::from_xyz(lane_x + shake, 6.2, 12.5)
            .looking_at(Vec3::new(lane_x, 0.3, -12.), Vec3::Y);
        return;
    }
    if s.mode == GameMode::Gatefront && !s.library_open {
        gatefront_ui::update_gatefront_camera(
            &s.gatefront,
            &mut camera,
            &mut projection,
            &mut transform,
            &mut ambient,
            &mut commands,
            cam_entity,
            gf_fog_mood,
        );
        return;
    }
    if s.mode == GameMode::PolyBridge && !s.library_open {
        poly_bridge_ui::update_poly_bridge_camera(
            &s.poly_bridge,
            &mut camera,
            &mut projection,
            &mut transform,
            &mut ambient,
        );
        return;
    }
    if s.mode == GameMode::BadPiggies && !s.library_open {
        bad_piggies_ui::update_bad_piggies_camera(
            &s.bad_piggies,
            &mut camera,
            &mut projection,
            &mut transform,
            &mut ambient,
        );
        return;
    }
    if s.mode == GameMode::Townscaper && !s.library_open {
        townscaper_ui::update_townscaper_camera(
            &s.townscaper,
            &mut camera,
            &mut projection,
            &mut transform,
            &mut ambient,
        );
        return;
    }
    if s.mode == GameMode::WorldOfGoo && !s.library_open {
        world_of_goo_ui::update_world_of_goo_camera(
            &s.world_of_goo,
            &mut camera,
            &mut projection,
            &mut transform,
            &mut ambient,
        );
        return;
    }
    if s.mode == GameMode::MechaSurvivor && !s.library_open {
        mecha_survivor_ui::update_mecha_survivor_camera(
            &s.mecha_survivor,
            &mut camera,
            &mut projection,
            &mut transform,
            &mut ambient,
        );
        return;
    }
    if s.mode == GameMode::MathOdyssey && !s.library_open {
        math_odyssey_ui::update_math_odyssey_camera(
            &s.math_odyssey,
            &mut camera,
            &mut projection,
            &mut transform,
            &mut ambient,
        );
        return;
    }
    if s.mode == GameMode::AngryBirds && !s.library_open {
        angry_birds_ui::update_angry_birds_camera(
            &mut camera,
            &mut projection,
            &mut transform,
            &mut ambient,
        );
        return;
    }
    if s.mode == GameMode::CarrotDefense && !s.library_open {
        carrot_defense_ui::update_carrot_defense_camera(
            &mut camera,
            &mut projection,
            &mut transform,
            &mut ambient,
        );
        return;
    }
    if s.mode == GameMode::Contra && !s.library_open {
        contra_ui::update_contra_camera(
            &mut camera,
            &mut projection,
            &mut transform,
            &mut ambient,
        );
        return;
    }
    if s.mode == GameMode::RabbitHome {
        camera.viewport = None;
        camera.clear_color = ClearColorConfig::Custom(s.rabbit_home.sky_color());
        let target_fov = s.rabbit_home.camera_fov_rad();
        match &mut *projection {
            Projection::Perspective(p) => p.fov = target_fov,
            _ => {
                *projection = Projection::Perspective(PerspectiveProjection {
                    fov: target_fov,
                    near: 0.2,
                    far: 280.,
                    ..default()
                });
            }
        }
        commands.entity(cam_entity).insert(DistanceFog {
            color: s.rabbit_home.fog_color(),
            falloff: FogFalloff::Linear {
                start: 34.0,
                end: 155.0,
            },
            ..default()
        });
        *transform = s.rabbit_home.camera_transform();
        return;
    }
    if s.mode == GameMode::Tetris {
        camera.viewport = None;
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.08, 0.10, 0.22));
        return;
    }
    if s.mode == GameMode::PixelAssault {
        camera.viewport = None;
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.05, 0.08, 0.16));
        return;
    }
    if s.mode == GameMode::MushroomRun {
        camera.viewport = None;
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.40, 0.76, 0.94));
        return;
    }
    if s.mode == GameMode::TankBattle {
        camera.viewport = None;
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.08, 0.12, 0.16));
        return;
    }
    if matches!(
        s.mode,
        GameMode::ForestTrain
            | GameMode::GoldRunner
            | GameMode::Descent
            | GameMode::Breakout
            | GameMode::ElementLab
            | GameMode::LightPath
            | GameMode::GardenDefense
    ) {
        camera.viewport = None;
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.05, 0.08, 0.16));
        return;
    }
    if s.mode == GameMode::SkyRaid {
        camera.viewport = None;
        // The flight game is drawn entirely in the UI so it can use every pixel
        // of a narrow phone screen instead of inheriting the 3D island viewport.
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.70, 0.77, 0.80));
        return;
    }
    if s.mode == GameMode::BubbleIsland {
        camera.viewport = None;
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.52, 0.78, 0.86));
        return;
    }
    if s.mode == GameMode::BubbleBomber {
        camera.viewport = None;
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.30, 0.70, 0.78));
        return;
    }
    if matches!(
        s.mode,
        GameMode::Fortune
            | GameMode::Slots
            | GameMode::FruitArcade
            | GameMode::Fishing
            | GameMode::HoneyHunt
            | GameMode::MoonFestival
            | GameMode::Snake
            | GameMode::Minesweeper
            | GameMode::Classic2048
            | GameMode::Klotski
            | GameMode::Sokoban
            | GameMode::Sudoku
            | GameMode::MagicSquare
            | GameMode::TwentyFour
            | GameMode::Tangram
            | GameMode::LightPath
    ) {
        camera.viewport = None;
        return;
    }
    if s.mode == GameMode::FruitNinja {
        camera.viewport = None;
        camera.clear_color = ClearColorConfig::Custom(Color::srgb(0.08, 0.18, 0.24));
        return;
    }
    camera.clear_color = ClearColorConfig::Default;
    if !matches!(*projection, Projection::Orthographic(_)) {
        *projection = Projection::Orthographic(OrthographicProjection::default_3d());
    }
    let dpi = window.scale_factor();
    if compact && s.mode == GameMode::MushroomRun && window.width() > window.height() {
        camera.viewport = None;
        if let Projection::Orthographic(p) = &mut *projection {
            p.scaling_mode = ScalingMode::AutoMin {
                min_width: s.zoom,
                min_height: s.zoom * 0.85,
            };
        }
        return;
    }
    let island_desktop = s.mode == GameMode::Island && !compact;
    let island_compact = s.mode == GameMode::Island && compact;
    let cloud_bridge = s.mode == GameMode::CloudBridge;
    let origin = if cloud_bridge && !compact {
        Vec2::new(18., 94.) * scale
    } else if island_desktop {
        Vec2::new(18., 166.) * scale
    } else if island_compact {
        Vec2::new(8., 85.) * scale
    } else if s.mode == GameMode::FreeBuild && !compact {
        // Floating controls hug the edges, so the workshop canvas fills the
        // window except for the slim header and bottom capsule strips.
        Vec2::new(18., 64.) * scale
    } else if s.mode == GameMode::FreeBuild {
        Vec2::new(8., 56.) * scale
    } else if compact {
        Vec2::new(16., 116.) * scale
    } else {
        Vec2::new(142., 150.) * scale
    };
    let size = Vec2::new(
        (window.width()
            - if cloud_bridge && !compact {
                186. * scale
            } else if island_desktop {
                340. * scale
            } else if island_compact {
                226. * scale
            } else if compact {
                if s.build && s.mode != GameMode::FreeBuild {
                    288.
                } else {
                    32.
                }
            } else if s.mode == GameMode::FreeBuild {
                44.
            } else {
                500.
            } * scale)
            .max(100.),
        (window.height()
            - if cloud_bridge && !compact {
                224. * scale
            } else if island_desktop {
                266. * scale
            } else if island_compact {
                204. * scale
            } else if compact {
                if s.mode == GameMode::FreeBuild {
                    if s.build { 96. } else { 56. }
                } else if s.build {
                    132.
                } else if s.editor_open {
                    384.
                } else {
                    192.
                }
            } else if s.mode == GameMode::FreeBuild {
                170.
            } else {
                300.
            } * scale)
            .max(100.),
    );
    camera.viewport = Some(Viewport {
        physical_position: (origin * dpi).as_uvec2(),
        physical_size: (size * dpi).as_uvec2(),
        ..default()
    });
    let radius = 30.4;
    let horizontal = radius * s.pitch.cos();
    *transform = Transform::from_xyz(
        s.yaw.sin() * horizontal,
        radius * s.pitch.sin(),
        s.yaw.cos() * horizontal,
    )
    .looking_at(Vec3::ZERO, Vec3::Y);
    if let Projection::Orthographic(p) = &mut *projection {
        p.scaling_mode = ScalingMode::AutoMin {
            min_width: s.zoom
                * if island_desktop {
                    0.90
                } else if island_compact {
                    1.18
                } else {
                    1.25
                },
            min_height: s.zoom * 0.85,
        };
    }
}
fn cube(
    commands: &mut Commands,
    art: &Art,
    pos: Vec3,
    scale: Vec3,
    material: Handle<StandardMaterial>,
) {
    commands.spawn((
        WorldPiece,
        Mesh3d(art.cube.clone()),
        MeshMaterial3d(material),
        Transform::from_translation(pos).with_scale(scale),
    ));
}

fn spawn_restaurant_furniture(
    commands: &mut Commands,
    art: &Art,
    pos: [i32; 3],
    material: Material,
) {
    let [x, y, z] = pos.map(|value| value as f32);
    let center = Vec3::new(x, y, z);
    let wood = art.island_wood.clone();
    let stone = art.material(Material::Stone);
    let brick = art.material(Material::Brick);
    let glass = art.material(Material::Glass);
    let leaf = art.restaurant_grass.clone();
    let crystal = art.material(Material::Crystal);
    match material {
        Material::Wood => {
            // Square dining table with four visible legs.
            cube(
                commands,
                art,
                center + Vec3::new(0., 0.16, 0.),
                Vec3::new(0.90, 0.14, 0.90),
                wood.clone(),
            );
            for dx in [-0.34, 0.34] {
                for dz in [-0.34, 0.34] {
                    cube(
                        commands,
                        art,
                        center + Vec3::new(dx, -0.14, dz),
                        Vec3::new(0.10, 0.52, 0.10),
                        wood.clone(),
                    );
                }
            }
            cube(
                commands,
                art,
                center + Vec3::new(0., 0.25, 0.),
                Vec3::new(0.22, 0.035, 0.22),
                crystal,
            );
        }
        Material::Stone => {
            // Kitchen worktop with a broad preparation surface.
            cube(
                commands,
                art,
                center + Vec3::new(0., -0.03, 0.),
                Vec3::new(0.90, 0.64, 0.84),
                stone,
            );
            cube(
                commands,
                art,
                center + Vec3::new(0., 0.32, 0.),
                Vec3::new(0.98, 0.12, 0.92),
                wood,
            );
        }
        Material::Glass => {
            // Waist-high translucent divider in a warm wooden frame.
            cube(
                commands,
                art,
                center + Vec3::new(0., 0.04, 0.),
                Vec3::new(0.86, 0.72, 0.12),
                glass,
            );
            cube(
                commands,
                art,
                center + Vec3::new(0., -0.36, 0.),
                Vec3::new(0.98, 0.09, 0.22),
                wood.clone(),
            );
            cube(
                commands,
                art,
                center + Vec3::new(0., 0.43, 0.),
                Vec3::new(0.98, 0.08, 0.22),
                wood,
            );
        }
        Material::Brick => {
            // Guest-facing service counter.
            cube(
                commands,
                art,
                center + Vec3::new(0., -0.03, 0.),
                Vec3::new(0.92, 0.66, 0.84),
                brick,
            );
            cube(
                commands,
                art,
                center + Vec3::new(0., 0.34, 0.),
                Vec3::new(1.02, 0.12, 0.94),
                wood,
            );
        }
        Material::Grass => {
            // Square planter with a leafy crown.
            cube(
                commands,
                art,
                center + Vec3::new(0., -0.12, 0.),
                Vec3::new(0.56, 0.42, 0.56),
                brick,
            );
            cube(
                commands,
                art,
                center + Vec3::new(0., 0.22, 0.),
                Vec3::new(0.62, 0.16, 0.62),
                leaf.clone(),
            );
            cube(
                commands,
                art,
                center + Vec3::new(0., 0.53, 0.),
                Vec3::new(0.20, 0.48, 0.20),
                leaf.clone(),
            );
            cube(
                commands,
                art,
                center + Vec3::new(0.24, 0.43, 0.),
                Vec3::new(0.38, 0.18, 0.20),
                leaf.clone(),
            );
            cube(
                commands,
                art,
                center + Vec3::new(-0.20, 0.38, 0.12),
                Vec3::new(0.28, 0.18, 0.18),
                leaf,
            );
        }
        Material::Crystal => {
            // Sink basin set into a compact stone cabinet.
            cube(
                commands,
                art,
                center + Vec3::new(0., -0.05, 0.),
                Vec3::new(0.88, 0.60, 0.80),
                stone,
            );
            cube(
                commands,
                art,
                center + Vec3::new(0., 0.30, 0.),
                Vec3::new(0.96, 0.10, 0.90),
                wood,
            );
            cube(
                commands,
                art,
                center + Vec3::new(0., 0.37, 0.),
                Vec3::new(0.46, 0.05, 0.44),
                crystal,
            );
        }
        _ => cube(
            commands,
            art,
            center,
            Vec3::splat(0.94),
            art.material(material),
        ),
    }
}

fn island_bridge_guide(commands: &mut Commands, art: &Art, x: f32) {
    let edge = 0.43;
    let thin = 0.025;
    for y in [-edge, edge] {
        for z in [-edge, edge] {
            cube(
                commands,
                art,
                Vec3::new(x, y, z),
                Vec3::new(edge * 2., thin, thin),
                art.island_ghost.clone(),
            );
        }
    }
    for x_offset in [-edge, edge] {
        for z in [-edge, edge] {
            cube(
                commands,
                art,
                Vec3::new(x + x_offset, 0., z),
                Vec3::new(thin, edge * 2., thin),
                art.island_ghost.clone(),
            );
        }
    }
    for x_offset in [-edge, edge] {
        for y in [-edge, edge] {
            cube(
                commands,
                art,
                Vec3::new(x + x_offset, y, 0.),
                Vec3::new(thin, thin, edge * 2.),
                art.island_ghost.clone(),
            );
        }
    }
}
fn rebuild_world(
    mut commands: Commands,
    mut s: ResMut<Session>,
    art: Res<Art>,
    entities: Query<Entity, With<WorldPiece>>,
    mut robots: Query<&mut Visibility, (With<Robot>, Without<IslandPlate>)>,
    mut island_plate: Query<(&mut Visibility, &mut ImageNode), (With<IslandPlate>, Without<Robot>)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if !s.world_dirty {
        return;
    }
    s.world_dirty = false;
    if magcube_ui::is_magcube_mode(s.mode) {
        for entity in &entities {
            commands.entity(entity).despawn();
        }
        for mut robot in &mut robots {
            *robot = Visibility::Hidden;
        }
        if let Ok((mut visibility, _)) = island_plate.single_mut() {
            *visibility = Visibility::Hidden;
        }
        return;
    }
    if builder_illustrated(&s) {
        for entity in &entities {
            commands.entity(entity).despawn();
        }
        for mut robot in &mut robots {
            *robot = Visibility::Hidden;
        }
        if let Ok((mut visibility, _)) = island_plate.single_mut() {
            *visibility = Visibility::Hidden;
        }
        return;
    }
    let illustrated_island =
        s.mode == GameMode::Island && !s.island_3d_view && island_base_intact(&s.work);
    if let Ok((mut visibility, mut image)) = island_plate.single_mut() {
        *visibility = if illustrated_island || (s.mode == GameMode::FreeBuild && !s.island_3d_view)
        {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        image.image = if s.mode == GameMode::FreeBuild {
            art.island_free_build.clone()
        } else {
            art.island_landscape.clone()
        };
    }
    for e in &entities {
        commands.entity(e).despawn();
    }
    for mut visibility in &mut robots {
        *visibility = if illustrated_island
            || (s.mode == GameMode::CloudBridge && s.work.level == 5)
            || matches!(
                s.mode,
                GameMode::ForestTrain
                    | GameMode::GoldRunner
                    | GameMode::Descent
                    | GameMode::Ball2048
                    | GameMode::Tetris
                    | GameMode::Math
                            | GameMode::PixelAssault
                    | GameMode::MushroomRun
                    | GameMode::TankBattle
                    | GameMode::Breakout
                    | GameMode::ElementLab
                    | GameMode::LightPath
                    | GameMode::GardenDefense
                    | GameMode::SkyRaid
                    | GameMode::BubbleIsland
                    | GameMode::BubbleBomber
                    | GameMode::FruitNinja
                    | GameMode::Fortune
                    | GameMode::Slots
                    | GameMode::FruitArcade
                    | GameMode::Fishing
                    | GameMode::HoneyHunt
                    | GameMode::MoonFestival
                    | GameMode::Snake
                    | GameMode::Minesweeper
                    | GameMode::Classic2048
                    | GameMode::Klotski
                    | GameMode::Sokoban
                    | GameMode::Sudoku
                    | GameMode::MagicSquare
                    | GameMode::TwentyFour
                    | GameMode::Tangram
                    | GameMode::RabbitHome
                    | GameMode::Gatefront
                    | GameMode::GatefrontWeb
                    | GameMode::PolyBridge
                    | GameMode::BadPiggies
                    | GameMode::Townscaper
                    | GameMode::WorldOfGoo
                    | GameMode::MechaSurvivor
                    | GameMode::MathOdyssey
                    | GameMode::AngryBirds
                    | GameMode::CarrotDefense
                    | GameMode::Contra
                    | GameMode::FreeBuild
                    | GameMode::CrystalGarden
            ) {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
    }
    if s.mode == GameMode::Math {
        spawn_math_scene(&mut commands, &s.math, &mut meshes, &mut materials);
        return;
    }
    if s.mode == GameMode::Ball2048 {
        spawn_ball_scene(&mut commands, &s.ball, &mut meshes, &mut materials);
        return;
    }
    if s.mode == GameMode::RabbitHome {
        spawn_rabbit_home_3d_scene(&mut commands, &s.rabbit_home, &art.rabbit_3d, &mut meshes, &mut materials);
        return;
    }
    if s.mode == GameMode::Gatefront || s.mode == GameMode::GatefrontWeb || s.mode == GameMode::PolyBridge || s.mode == GameMode::BadPiggies || s.mode == GameMode::Townscaper || s.mode == GameMode::WorldOfGoo || s.mode == GameMode::MechaSurvivor || s.mode == GameMode::MathOdyssey || s.mode == GameMode::AngryBirds || s.mode == GameMode::CarrotDefense || s.mode == GameMode::Contra {
        return;
    }
    if s.mode == GameMode::Tetris {
        return;
    }
    if s.mode == GameMode::PixelAssault {
        return;
    }
    if s.mode == GameMode::MushroomRun {
        return;
    }
    if s.mode == GameMode::TankBattle {
        return;
    }
    if matches!(
        s.mode,
        GameMode::ForestTrain
            | GameMode::GoldRunner
            | GameMode::Descent
            | GameMode::Breakout
            | GameMode::ElementLab
            | GameMode::LightPath
            | GameMode::GardenDefense
    ) {
        return;
    }
    if s.mode == GameMode::SkyRaid {
        return;
    }
    if s.mode == GameMode::BubbleIsland {
        return;
    }
    if s.mode == GameMode::BubbleBomber {
        return;
    }
    if matches!(
        s.mode,
        GameMode::Fortune
            | GameMode::Slots
            | GameMode::FruitArcade
            | GameMode::Fishing
            | GameMode::HoneyHunt
            | GameMode::MoonFestival
            | GameMode::Snake
            | GameMode::Minesweeper
            | GameMode::Classic2048
            | GameMode::Klotski
            | GameMode::Sokoban
            | GameMode::Sudoku
            | GameMode::MagicSquare
            | GameMode::TwentyFour
            | GameMode::Tangram
    ) {
        return;
    }
    if s.mode == GameMode::FruitNinja {
        return;
    }
    if !matches!(
        s.mode,
        GameMode::Island | GameMode::CloudBridge | GameMode::FreeBuild | GameMode::CrystalGarden
    ) {
        cube(
            &mut commands,
            &art,
            Vec3::new(0., -0.67, 0.),
            Vec3::new(200., 0.10, 200.),
            art.water.clone(),
        );
    }
    for b in &s.work.world.blocks {
        let [x, y, z] = b.pos;
        if (illustrated_island || (s.mode == GameMode::FreeBuild && !s.island_3d_view))
            && y == 0
            && b.material == Material::Grass
        {
            continue;
        }
        if b.material == Material::Grass && !(s.mode == GameMode::CrystalGarden && y > 0) {
            // The workshop keeps a visible seam between ground tiles so every
            // cell reads as a placeable voxel slot from the orbit camera.
            let span = if s.mode == GameMode::FreeBuild {
                0.94
            } else {
                0.995
            };
            cube(
                &mut commands,
                &art,
                Vec3::new(x as f32, y as f32 - 0.05, z as f32),
                Vec3::new(span, 0.84, span),
                if matches!(
                    s.mode,
                    GameMode::Island | GameMode::CloudBridge | GameMode::CrystalGarden
                ) {
                    art.island_cliff.clone()
                } else {
                    art.soil.clone()
                },
            );
            if s.mode == GameMode::CloudBridge && y == 0 {
                cube(
                    &mut commands,
                    &art,
                    Vec3::new(x as f32, y as f32 - 0.78, z as f32),
                    Vec3::new(0.98, 0.62, 0.98),
                    art.island_cliff.clone(),
                );
            }
            cube(
                &mut commands,
                &art,
                Vec3::new(x as f32, y as f32 + 0.40, z as f32),
                Vec3::new(span, 0.18, span),
                if s.mode == GameMode::CrystalGarden {
                    art.island_wood.clone()
                } else if s.mode == GameMode::Island {
                    art.island_grass.clone()
                } else if s.mode == GameMode::CloudBridge {
                    art.grass.clone()
                } else {
                    art.grass.clone()
                },
            );
        } else if s.mode == GameMode::CrystalGarden {
            spawn_restaurant_furniture(&mut commands, &art, [x, y, z], b.material);
        } else {
            cube(
                &mut commands,
                &art,
                Vec3::new(x as f32, y as f32, z as f32),
                Vec3::splat(0.94),
                if matches!(
                    s.mode,
                    GameMode::Island | GameMode::CloudBridge | GameMode::CrystalGarden
                ) && b.material == Material::Wood
                {
                    art.island_wood.clone()
                } else {
                    art.material(b.material)
                },
            );
        }
    }
    if s.mode == GameMode::Island && s.work.level == 3 {
        // Pale magnetic landing guides show the five missing bridge positions.
        // They are scenery only; the player still has to place real blocks.
        for x in -2..=2 {
            if s.work.world.material([x, 0, 0]).is_none() {
                island_bridge_guide(&mut commands, &art, x as f32);
            }
        }
    }
    for (index, [x, z]) in s.work.world.crystals.iter().copied().enumerate() {
        commands.spawn((
            WorldPiece,
            CrystalSparkle(index as f32 * 1.7),
            Mesh3d(art.cube.clone()),
            MeshMaterial3d(if s.mode == GameMode::Island {
                art.island_crystal.clone()
            } else {
                art.crystal.clone()
            }),
            Transform::from_xyz(x as f32, 1.18, z as f32)
                .with_rotation(Quat::from_rotation_z(0.55))
                .with_scale(Vec3::new(0.42, 0.70, 0.42)),
        ));
    }
    if !matches!(s.mode, GameMode::FreeBuild | GameMode::CrystalGarden)
        && !(s.mode == GameMode::CloudBridge && s.work.level == 5)
    {
        if !matches!(
            s.mode,
            GameMode::Island | GameMode::CloudBridge | GameMode::CrystalGarden
        ) {
            spawn_island_people(&mut commands, &art, &mut meshes, &mut materials);
        }
        let [gx, gz] = s.work.world.goal;
        if s.mode == GameMode::Island {
            if !(illustrated_island && s.work.level == 3) {
                // Five gold rays make the live 3D destination read as the star in
                // the design, from the playable isometric camera.
                for ray in 0..5 {
                    let angle = ray as f32 * std::f32::consts::TAU / 5.;
                    commands.spawn((
                        WorldPiece,
                        Mesh3d(art.cube.clone()),
                        MeshMaterial3d(art.lamp.clone()),
                        Transform::from_xyz(
                            gx as f32 + angle.sin() * 0.28,
                            1.38 + angle.cos() * 0.28,
                            gz as f32,
                        )
                        .with_rotation(Quat::from_rotation_z(-angle))
                        .with_scale(Vec3::new(0.18, 0.52, 0.16)),
                    ));
                }
                commands.spawn((
                    WorldPiece,
                    CrystalSparkle(2.4),
                    Mesh3d(art.cube.clone()),
                    MeshMaterial3d(art.lamp.clone()),
                    Transform::from_xyz(gx as f32, 1.38, gz as f32)
                        .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4))
                        .with_scale(Vec3::new(0.42, 0.42, 0.18)),
                ));
            }
            // Keep the destination clear during bridge challenges; the cottage
            // belongs only in the final free-building home level.
            if s.work.level == 5 {
                spawn_island_cottage(&mut commands, &art);
            }
        } else if s.mode == GameMode::CloudBridge {
            for ray in 0..5 {
                let angle = ray as f32 * std::f32::consts::TAU / 5.;
                commands.spawn((
                    WorldPiece,
                    Mesh3d(art.cube.clone()),
                    MeshMaterial3d(art.lamp.clone()),
                    Transform::from_xyz(
                        gx as f32 + angle.sin() * 0.27,
                        1.40 + angle.cos() * 0.27,
                        gz as f32,
                    )
                    .with_rotation(Quat::from_rotation_z(-angle))
                    .with_scale(Vec3::new(0.16, 0.48, 0.15)),
                ));
            }
            commands.spawn((
                WorldPiece,
                CrystalSparkle(2.4),
                Mesh3d(art.cube.clone()),
                MeshMaterial3d(art.lamp.clone()),
                Transform::from_xyz(gx as f32, 1.40, gz as f32)
                    .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_4))
                    .with_scale(Vec3::new(0.42, 0.42, 0.18)),
            ));
        } else {
            cube(
                &mut commands,
                &art,
                Vec3::new(gx as f32, 1.25, gz as f32),
                Vec3::new(0.075, 1.5, 0.075),
                art.wood.clone(),
            );
            cube(
                &mut commands,
                &art,
                Vec3::new(gx as f32 + 0.30, 1.80, gz as f32),
                Vec3::new(0.58, 0.35, 0.055),
                art.red.clone(),
            );
        }
        for (x, z) in if s.mode == GameMode::Island {
            if s.island_3d_view {
                vec![(-5., -2.), (5., -2.)]
            } else {
                vec![]
            }
        } else {
            vec![(5., -2.), (-5., -2.)]
        } {
            cube(
                &mut commands,
                &art,
                Vec3::new(x, 0.94, z),
                Vec3::new(0.30, 0.9, 0.30),
                art.wood.clone(),
            );
            if s.mode == GameMode::Island {
                for (dx, dy, dz, size) in [
                    (0., 1.68, 0., 0.74),
                    (-0.48, 1.55, 0., 0.46),
                    (0.43, 1.58, 0.05, 0.48),
                    (0., 1.89, -0.31, 0.42),
                ] {
                    commands.spawn((
                        WorldPiece,
                        Mesh3d(art.round.clone()),
                        MeshMaterial3d(art.leaf.clone()),
                        Transform::from_xyz(x + dx, dy, z + dz).with_scale(Vec3::new(
                            size,
                            size * 0.8,
                            size,
                        )),
                    ));
                }
            } else {
                cube(
                    &mut commands,
                    &art,
                    Vec3::new(x, 1.55, z),
                    Vec3::new(1.15, 0.65, 1.10),
                    art.leaf.clone(),
                );
                cube(
                    &mut commands,
                    &art,
                    Vec3::new(x, 2., z),
                    Vec3::new(0.70, 0.40, 0.70),
                    art.grass.clone(),
                );
            }
        }
    }
}

fn spawn_island_cottage(commands: &mut Commands, art: &Art) {
    let x = 4.7;
    let z = 1.05;
    // Warm little voxel cottage: cream walls, timber door, blue windows and a
    // two-piece terracotta roof, placed on the goal island beside the star.
    cube(
        commands,
        art,
        Vec3::new(x, 0.98, z),
        Vec3::new(1.55, 0.98, 1.28),
        art.snow.clone(),
    );
    cube(
        commands,
        art,
        Vec3::new(x, 0.55, z + 0.67),
        Vec3::new(0.36, 0.74, 0.10),
        art.wood.clone(),
    );
    for wx in [x - 0.48, x + 0.48] {
        cube(
            commands,
            art,
            Vec3::new(wx, 1.12, z + 0.66),
            Vec3::new(0.31, 0.32, 0.08),
            art.glass.clone(),
        );
        cube(
            commands,
            art,
            Vec3::new(wx, 1.12, z + 0.66),
            Vec3::new(0.38, 0.045, 0.10),
            art.wood.clone(),
        );
        cube(
            commands,
            art,
            Vec3::new(wx, 1.12, z + 0.66),
            Vec3::new(0.045, 0.37, 0.10),
            art.wood.clone(),
        );
    }
    for (roof_x, tilt) in [(x - 0.40, 0.55), (x + 0.40, -0.55)] {
        commands.spawn((
            WorldPiece,
            Mesh3d(art.cube.clone()),
            MeshMaterial3d(art.brick.clone()),
            Transform::from_xyz(roof_x, 1.72, z)
                .with_rotation(Quat::from_rotation_z(tilt))
                .with_scale(Vec3::new(0.96, 0.18, 1.48)),
        ));
    }
    cube(
        commands,
        art,
        Vec3::new(x + 0.45, 2.02, z - 0.28),
        Vec3::new(0.22, 0.58, 0.22),
        art.brick.clone(),
    );
}

fn spawn_island_people(
    commands: &mut Commands,
    art: &Art,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let sphere = meshes.add(Sphere::new(0.5).mesh().uv(16, 12));
    let skin = materials.add(Color::srgb(1.0, 0.72, 0.55));
    let shirt = materials.add(Color::srgb(0.25, 0.55, 0.85));
    let dress = materials.add(Color::srgb(0.93, 0.40, 0.58));
    let hair = materials.add(Color::srgb(0.20, 0.12, 0.08));
    for (index, (x, z, outfit)) in [
        (-4.0_f32, -2.7_f32, shirt.clone()),
        (3.1_f32, -1.9_f32, dress.clone()),
        (5.0_f32, 2.8_f32, shirt.clone()),
    ]
    .into_iter()
    .enumerate()
    {
        let bob = if index == 1 { 0.08 } else { 0.0 };
        commands.spawn((
            WorldPiece,
            Mesh3d(sphere.clone()),
            MeshMaterial3d(outfit),
            Transform::from_xyz(x, 0.72 + bob, z).with_scale(Vec3::new(0.42, 0.62, 0.32)),
        ));
        commands.spawn((
            WorldPiece,
            Mesh3d(sphere.clone()),
            MeshMaterial3d(skin.clone()),
            Transform::from_xyz(x, 1.48 + bob, z).with_scale(Vec3::splat(0.42)),
        ));
        commands.spawn((
            WorldPiece,
            Mesh3d(sphere.clone()),
            MeshMaterial3d(hair.clone()),
            Transform::from_xyz(x, 1.77 + bob, z - 0.02).with_scale(Vec3::new(0.43, 0.18, 0.42)),
        ));
        for side in [-1.0_f32, 1.0] {
            commands.spawn((
                WorldPiece,
                Mesh3d(art.cube.clone()),
                MeshMaterial3d(art.dark.clone()),
                Transform::from_xyz(x + side * 0.17, 0.18, z)
                    .with_scale(Vec3::new(0.14, 0.35, 0.16)),
            ));
        }
    }
}

fn ball_radius(value: u64) -> f32 {
    // Keep late-game balls legible without letting the closest spheres cover
    // the three-lane route shown in the approved mobile composition.
    (0.52 + (value.max(2) as f32).log2() * 0.018).min(0.72)
}

fn spawn_digit_segments(
    parent: &mut ChildSpawnerCommands,
    value: &str,
    cube: &Handle<Mesh>,
    white: &Handle<StandardMaterial>,
    radius: f32,
) {
    let patterns = [
        ('0', "abcdef"),
        ('1', "bc"),
        ('2', "abdeg"),
        ('3', "abcdg"),
        ('4', "bcfg"),
        ('5', "acdfg"),
        ('6', "acdefg"),
        ('7', "abc"),
        ('8', "abcdefg"),
        ('9', "abcdfg"),
    ];
    let digits: Vec<char> = value.chars().collect();
    let glyph_scale = (1.8 / digits.len().max(1) as f32).min(1.0);
    let spacing = 0.48 * glyph_scale;
    let start = -spacing * (digits.len() as f32 - 1.) * 0.5;
    for (index, digit) in digits.iter().enumerate() {
        let Some((_, segments)) = patterns.iter().find(|(ch, _)| ch == digit) else {
            continue;
        };
        let x = start + index as f32 * spacing;
        for segment in segments.chars() {
            let (offset, scale) = match segment {
                'a' => (
                    Vec3::new(x, 0.29 * glyph_scale, radius * 1.02),
                    Vec3::new(0.34 * glyph_scale, 0.075 * glyph_scale, 0.06),
                ),
                'b' => (
                    Vec3::new(x + 0.18 * glyph_scale, 0.14 * glyph_scale, radius * 1.02),
                    Vec3::new(0.075 * glyph_scale, 0.29 * glyph_scale, 0.06),
                ),
                'c' => (
                    Vec3::new(x + 0.18 * glyph_scale, -0.14 * glyph_scale, radius * 1.02),
                    Vec3::new(0.075 * glyph_scale, 0.29 * glyph_scale, 0.06),
                ),
                'd' => (
                    Vec3::new(x, -0.29 * glyph_scale, radius * 1.02),
                    Vec3::new(0.34 * glyph_scale, 0.075 * glyph_scale, 0.06),
                ),
                'e' => (
                    Vec3::new(x - 0.18 * glyph_scale, -0.14 * glyph_scale, radius * 1.02),
                    Vec3::new(0.075 * glyph_scale, 0.29 * glyph_scale, 0.06),
                ),
                'f' => (
                    Vec3::new(x - 0.18 * glyph_scale, 0.14 * glyph_scale, radius * 1.02),
                    Vec3::new(0.075 * glyph_scale, 0.29 * glyph_scale, 0.06),
                ),
                'g' => (
                    Vec3::new(x, 0., radius * 1.02),
                    Vec3::new(0.34 * glyph_scale, 0.075 * glyph_scale, 0.06),
                ),
                _ => continue,
            };
            parent.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(white.clone()),
                Transform::from_translation(offset)
                    .with_rotation(Quat::from_rotation_x(-0.42))
                    .with_scale(scale),
            ));
        }
    }
}

fn spawn_ball_scene(
    commands: &mut Commands,
    ball: &BallGame,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let road = materials.add(StandardMaterial {
        base_color: Color::srgb(0.38, 0.38, 0.66),
        perceptual_roughness: 0.54,
        ..default()
    });
    let lane_line = materials.add(Color::srgb(0.60, 0.82, 0.86));
    let road_edge = materials.add(Color::srgb(1.0, 0.73, 0.48));
    let lane_materials = [
        materials.add(Color::srgb(0.49, 0.48, 0.76)),
        materials.add(Color::srgb(0.58, 0.54, 0.81)),
        materials.add(Color::srgb(0.42, 0.45, 0.72)),
    ];
    let turf = materials.add(Color::srgb(0.41, 0.68, 0.48));
    let ball_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.73, 0.48, 0.76),
        emissive: LinearRgba::new(0.12, 0.035, 0.005, 1.),
        alpha_mode: AlphaMode::Blend,
        metallic: 0.24,
        perceptual_roughness: 0.17,
        ..default()
    });
    let number_mats = [
        materials.add(StandardMaterial {
            base_color: Color::srgba(0.43, 0.76, 0.88, 0.80),
            alpha_mode: AlphaMode::Blend,
            metallic: 0.22,
            perceptual_roughness: 0.16,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgba(0.61, 0.84, 0.68, 0.80),
            alpha_mode: AlphaMode::Blend,
            metallic: 0.22,
            perceptual_roughness: 0.16,
            ..default()
        }),
        materials.add(StandardMaterial {
            base_color: Color::srgba(0.72, 0.61, 0.88, 0.80),
            alpha_mode: AlphaMode::Blend,
            metallic: 0.22,
            perceptual_roughness: 0.16,
            ..default()
        }),
    ];
    let trap_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.20, 0.18),
        emissive: LinearRgba::new(0.22, 0.015, 0.01, 1.),
        ..default()
    });
    let cube = meshes.add(Cuboid::new(1., 1., 1.));
    let white = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::new(0.7, 0.7, 0.7, 1.),
        unlit: true,
        ..default()
    });
    let road_piece =
        |commands: &mut Commands, pos: Vec3, scale: Vec3, material: Handle<StandardMaterial>| {
            commands.spawn((
                WorldPiece,
                Mesh3d(cube.clone()),
                MeshMaterial3d(material),
                Transform::from_translation(pos).with_scale(scale),
            ));
        };
    road_piece(
        commands,
        Vec3::new(0., -0.72, -28.),
        Vec3::new(9.5, 0.35, 78.),
        road.clone(),
    );
    for (x, material) in [-2.5, 0., 2.5].into_iter().zip(lane_materials) {
        road_piece(
            commands,
            Vec3::new(x, -0.515, -28.),
            Vec3::new(2.42, 0.035, 78.),
            material,
        );
    }
    for x in [-7.8, 7.8] {
        road_piece(
            commands,
            Vec3::new(x, -0.88, -28.),
            Vec3::new(5.8, 0.16, 78.),
            turf.clone(),
        );
    }
    for x in [-1.25, 1.25] {
        road_piece(
            commands,
            Vec3::new(x, -0.45, -28.),
            Vec3::new(0.06, 0.05, 78.),
            lane_line.clone(),
        );
    }
    road_piece(
        commands,
        Vec3::new(-4.8, -0.25, -28.),
        Vec3::new(0.18, 0.40, 78.),
        road_edge.clone(),
    );
    road_piece(
        commands,
        Vec3::new(4.8, -0.25, -28.),
        Vec3::new(0.18, 0.40, 78.),
        road_edge.clone(),
    );
    // Soft cloud banks fill the open sky beyond the track while staying clear
    // of the ball lanes and collision path.
    let cloud_material = materials.add(StandardMaterial {
        base_color: Color::srgba(0.94, 0.98, 1.0, 0.82),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 1.0,
        unlit: true,
        ..default()
    });
    let cloud_mesh = meshes.add(Sphere::new(1.).mesh().uv(18, 12));
    for (x, y, z, width) in [
        (-16.0, 6.4, -11.0, 2.4),
        (16.5, 6.9, -20.0, 2.8),
        (-15.0, 7.3, -32.0, 2.7),
        (17.0, 7.0, -42.0, 3.0),
        (-17.0, 7.5, -54.0, 3.1),
        (15.5, 6.6, -62.0, 2.6),
    ] {
        for (dx, dy, scale) in [
            (-0.95, 0.0, Vec3::new(1.0, 0.52, 0.74)),
            (0.0, 0.36, Vec3::new(1.2, 0.68, 0.82)),
            (0.98, 0.02, Vec3::new(0.96, 0.50, 0.70)),
        ] {
            commands.spawn((
                WorldPiece,
                Mesh3d(cloud_mesh.clone()),
                MeshMaterial3d(cloud_material.clone()),
                Transform::from_xyz(x + dx * width, y + dy, z).with_scale(scale * width),
            ));
        }
    }
    // The sky-bridge concept uses chunky candy-colored guard rails, little
    // pennants and floating castle isles. Keep them outside the three lanes
    // so these details enrich the scene without changing collision gameplay.
    let rail_gold = materials.add(Color::srgb(1.0, 0.73, 0.48));
    let rail_cream = materials.add(Color::srgb(1.0, 0.92, 0.72));
    let rail_coral = materials.add(Color::srgb(0.97, 0.47, 0.38));
    let rail_blue = materials.add(Color::srgb(0.33, 0.65, 0.93));
    let rail_mint = materials.add(Color::srgb(0.39, 0.78, 0.64));
    let side_rail = materials.add(Color::srgb(0.96, 0.81, 0.57));
    for side in [-1.0_f32, 1.0] {
        road_piece(
            commands,
            Vec3::new(side * 4.62, 0.18, -28.),
            Vec3::new(0.18, 0.22, 78.),
            side_rail.clone(),
        );
        for index in 0..18 {
            let z = 9.0 - index as f32 * 4.35;
            let post_color = match index % 3 {
                0 => rail_coral.clone(),
                1 => rail_blue.clone(),
                _ => rail_mint.clone(),
            };
            road_piece(
                commands,
                Vec3::new(side * 4.62, -0.08, z),
                Vec3::new(0.30, 0.83, 0.34),
                post_color,
            );
            road_piece(
                commands,
                Vec3::new(side * 4.62, 0.40, z),
                Vec3::new(0.48, 0.13, 0.48),
                rail_gold.clone(),
            );
        }
    }
    let island_rock = materials.add(Color::srgb(0.43, 0.59, 0.72));
    let island_grass = materials.add(Color::srgb(0.43, 0.76, 0.49));
    let tree_trunk = materials.add(Color::srgb(0.39, 0.25, 0.15));
    let tree_leaf_a = materials.add(Color::srgb(0.27, 0.62, 0.38));
    let tree_leaf_b = materials.add(Color::srgb(0.38, 0.72, 0.42));
    let tower_wall = rail_cream.clone();
    let tower_roof = materials.add(Color::srgb(0.90, 0.35, 0.27));
    let rock_mesh = meshes.add(Sphere::new(1.).mesh().uv(20, 12));
    let grass_mesh = meshes.add(Cuboid::new(1., 1., 1.));
    let tower_mesh = meshes.add(Cuboid::new(1., 1., 1.));
    let roof_mesh = meshes.add(Sphere::new(0.5).mesh().uv(12, 8));
    for (index, z) in [-17.0_f32, -39.0, -61.0].into_iter().enumerate() {
        for side in [-1.0_f32, 1.0] {
            let x = side * (9.0 + (index % 2) as f32 * 1.8);
            commands.spawn((
                WorldPiece,
                Mesh3d(rock_mesh.clone()),
                MeshMaterial3d(island_rock.clone()),
                Transform::from_xyz(x, -0.30, z).with_scale(Vec3::new(3.0, 0.95, 4.2)),
            ));
            // Smaller hanging rock lobes make the platforms read as floating
            // islands instead of flat oval pads.
            for (dx, dy, dz, size) in [
                (-1.1_f32, -0.92, -1.4, Vec3::new(1.15, 1.55, 1.45)),
                (0.8, -1.16, 0.9, Vec3::new(1.35, 1.75, 1.55)),
                (-0.1, -1.48, 0.1, Vec3::new(0.92, 1.70, 1.05)),
            ] {
                commands.spawn((
                    WorldPiece,
                    Mesh3d(rock_mesh.clone()),
                    MeshMaterial3d(island_rock.clone()),
                    Transform::from_xyz(x + dx, dy, z + dz).with_scale(size),
                ));
            }
            commands.spawn((
                WorldPiece,
                Mesh3d(grass_mesh.clone()),
                MeshMaterial3d(island_grass.clone()),
                Transform::from_xyz(x, 0.13, z).with_scale(Vec3::new(3.3, 0.25, 4.4)),
            ));
            // Two compact round-canopy trees frame each tower while staying
            // outside the center of the island and the ball lanes.
            for (tree_index, dx) in [-1.35_f32, 1.35].into_iter().enumerate() {
                let tree_x = x + dx;
                let tree_z = z + if tree_index == 0 { 0.9 } else { -0.9 };
                road_piece(
                    commands,
                    Vec3::new(tree_x, 0.92, tree_z),
                    Vec3::new(0.30, 1.30, 0.30),
                    tree_trunk.clone(),
                );
                commands.spawn((
                    WorldPiece,
                    Mesh3d(rock_mesh.clone()),
                    MeshMaterial3d(if tree_index == 0 {
                        tree_leaf_a.clone()
                    } else {
                        tree_leaf_b.clone()
                    }),
                    Transform::from_xyz(tree_x, 1.80, tree_z)
                        .with_scale(Vec3::new(0.92, 0.86, 0.92)),
                ));
            }
            commands.spawn((
                WorldPiece,
                Mesh3d(tower_mesh.clone()),
                MeshMaterial3d(tower_wall.clone()),
                Transform::from_xyz(x, 1.10, z).with_scale(Vec3::new(0.78, 1.75, 0.78)),
            ));
            commands.spawn((
                WorldPiece,
                Mesh3d(roof_mesh.clone()),
                MeshMaterial3d(tower_roof.clone()),
                Transform::from_xyz(x, 2.18, z).with_scale(Vec3::new(1.1, 0.72, 1.1)),
            ));
            road_piece(
                commands,
                Vec3::new(x + side * 0.72, 1.38, z - 0.08),
                Vec3::new(0.08, 1.15, 0.08),
                rail_gold.clone(),
            );
            road_piece(
                commands,
                Vec3::new(x + side * 0.92, 1.72, z - 0.08),
                Vec3::new(0.52, 0.30, 0.06),
                if index % 2 == 0 {
                    rail_coral.clone()
                } else {
                    rail_blue.clone()
                },
            );
            road_piece(
                commands,
                Vec3::new(x, 0.29, z),
                Vec3::new(1.1, 0.08, 1.1),
                rail_gold.clone(),
            );
        }
    }
    let player_x = (ball.lane as f32 - 1.) * 2.5;
    let player_radius = ball_radius(ball.number);
    let player_sphere = meshes.add(Sphere::new(player_radius).mesh().uv(24, 16));
    commands
        .spawn((
            WorldPiece,
            BallPlayer(player_radius),
            Mesh3d(player_sphere),
            MeshMaterial3d(ball_mat),
            Transform::from_xyz(player_x, player_radius, 1.0),
        ))
        .with_children(|p| {
            spawn_digit_segments(p, &ball.number.to_string(), &cube, &white, player_radius);
        });
    for (offset, obstacle) in ball.track.iter().skip(ball.next).take(8).enumerate() {
        let x = (obstacle.lane as f32 - 1.) * 2.5;
        let z = -3.5 - (offset / 3) as f32 * 7.0 + ball.travel * 7.0;
        let (material, text, radius) = match obstacle.kind {
            BallKind::Number(value) => (
                number_mats[obstacle.lane as usize].clone(),
                value.to_string(),
                ball_radius(value),
            ),
            BallKind::Trap => (trap_mat.clone(), "".into(), 0.78),
            BallKind::Open => continue,
        };
        let obstacle_sphere = meshes.add(Sphere::new(radius).mesh().uv(24, 16));
        commands
            .spawn((
                WorldPiece,
                BallObstacleScene(offset, radius),
                Mesh3d(obstacle_sphere),
                MeshMaterial3d(material),
                Transform::from_xyz(x, radius, z),
            ))
            .with_children(|p| {
                if text.is_empty() {
                    p.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(white.clone()),
                        Transform::from_xyz(0., 0., radius * 1.02)
                            .with_rotation(Quat::from_rotation_x(-0.42))
                            .with_scale(Vec3::new(0.10, 0.45, 0.04)),
                    ));
                } else {
                    spawn_digit_segments(p, &text, &cube, &white, radius);
                }
            });
    }
}

fn animate_ball_scene(
    time: Res<Time>,
    s: Res<Session>,
    mut player: Query<
        (&mut Transform, &BallPlayer),
        (With<BallPlayer>, Without<BallObstacleScene>),
    >,
    mut obstacles: Query<(&mut Transform, &BallObstacleScene), Without<BallPlayer>>,
) {
    if s.mode != GameMode::Ball2048 {
        return;
    }
    let t = time.elapsed_secs();
    let px = (s.ball.lane as f32 - 1.) * 2.5;
    for (mut transform, player_ball) in &mut player {
        transform.translation.x = px;
        transform.translation.y = player_ball.0
            + if s.ball.running {
                (t * 9.).sin().abs() * 0.10
            } else {
                0.
            };
        transform.rotation = Quat::from_rotation_x(-t * 3.0 * if s.ball.running { 1. } else { 0. });
    }
    for (mut transform, obstacle) in &mut obstacles {
        transform.translation.z = -3.5 - (obstacle.0 / 3) as f32 * 7.0 + s.ball.travel * 7.0;
        transform.translation.y = obstacle.1 + (t * 4. + obstacle.0 as f32).sin() * 0.04;
    }
}

fn animate_robot(s: Res<Session>, time: Res<Time>, mut robots: Query<&mut Transform, With<Robot>>) {
    let Ok(mut t) = robots.single_mut() else {
        return;
    };
    let target = Vec3::new(
        s.work.world.robot[0] as f32,
        0.50,
        s.work.world.robot[1] as f32,
    );
    let alpha = (time.delta_secs() * 12.).min(1.);
    t.translation = t.translation.lerp(target, alpha);
    t.rotation = t.rotation.slerp(
        Quat::from_rotation_y(-(s.work.world.facing as f32) * std::f32::consts::FRAC_PI_2),
        alpha,
    );
}

fn sync_island_robot_billboard(
    s: Res<Session>,
    robots: Query<&Transform, (With<Robot>, Without<IslandRobotBillboard>)>,
    cameras: Query<&Transform, (With<GameCamera>, Without<IslandRobotBillboard>)>,
    mut billboards: Query<(&mut Transform, &mut Visibility), With<IslandRobotBillboard>>,
) {
    let Ok((mut billboard, mut visibility)) = billboards.single_mut() else {
        return;
    };
    let illustrated = !magcube_ui::is_magcube_mode(s.mode)
        && !builder_mode(&s)
        && s.mode == GameMode::Island
        && !s.island_3d_view
        && island_base_intact(&s.work);
    *visibility = if illustrated {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    if !illustrated {
        return;
    }
    let (Ok(robot), Ok(camera)) = (robots.single(), cameras.single()) else {
        return;
    };
    billboard.translation = robot.translation + Vec3::new(0., 0.62, 0.);
    billboard.rotation = camera.rotation;
    billboard.scale = Vec3::new(2.8, 2.8, 1.);
}

fn animate_crystals(time: Res<Time>, mut crystals: Query<(&mut Transform, &CrystalSparkle)>) {
    for (mut transform, sparkle) in &mut crystals {
        transform.translation.y = 1.18 + (time.elapsed_secs() * 3. + sparkle.0).sin() * 0.12;
        transform.rotate_y(time.delta_secs() * 1.8);
    }
}

fn tick(
    time: Res<Time>,
    mut s: ResMut<Session>,
    mut sudoku_clocks: Query<&mut Text, With<SudokuClockText>>,
) {
    // The library owns its scroll state.  Letting the game underneath keep
    // animating marked the UI dirty and rebuilt the card list every few frames,
    // which snapped a phone swipe back to the top on release.
    if s.library_open || s.help_open || s.magnet_modes_open {
        return;
    }
    if s.mode == GameMode::Minesweeper {
        let before = s.minesweeper.elapsed as u32;
        s.minesweeper.tick(time.delta_secs());
        if s.minesweeper.elapsed as u32 != before {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::Sudoku {
        let before = s.sudoku.elapsed.unwrap_or_default().as_secs();
        s.sudoku.tick_clock(time.delta());
        let after = s.sudoku.elapsed.unwrap_or_default().as_secs();
        if after != before {
            for mut text in &mut sudoku_clocks {
                text.0 = s.sudoku.clock_mmss();
            }
            if after / 5 != before / 5 {
                s.persist_sudoku();
            }
        }
        return;
    }
    if s.mode == GameMode::MagicSquare {
        let before = s.magic_square.elapsed_secs();
        if s.magic_square.tick(time.delta()) {
            s.ui_dirty = true;
        }
        if s.magic_square.elapsed_secs() / 5 != before / 5 {
            s.persist_magic_square();
        }
        return;
    }
    if s.mode == GameMode::TwentyFour {
        if s.twenty_four.tick(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::Tangram {
        if s.tangram.tick(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if magcube_ui::is_magcube_mode(s.mode) {
        let before_won = s.magcube.won;
        let before_toast = s.magcube.toast.clone();
        s.magcube.tick(time.delta_secs());
        if s.magcube.ui_dirty || before_won != s.magcube.won || before_toast != s.magcube.toast {
            s.magcube.ui_dirty = false;
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::CloudBridge {
        return;
    }
    if s.mode == GameMode::CrystalGarden {
        if s.restaurant_service.advance(time.delta_secs()) {
            if !s.restaurant_service.open && s.restaurant_service.served >= 4 {
                s.message = "试营业结束：4 位客人已完成点餐，查看拥堵位置后继续调整。".into();
            }
            s.ui_dirty = true;
        }
        return;
    }
    if builder_mode(&s) {
        let index = puzzle_index(&s);
        if s.builder_puzzles[index].tick(time.delta_secs()) {
            s.ui_dirty = true;
            if s.builder_puzzles[index].won {
                persist_puzzle(&mut s);
            }
        }
        return;
    }
    if matches!(
        s.mode,
        GameMode::ForestTrain | GameMode::Descent | GameMode::GoldRunner
    ) {
        return;
    }
    s.cheer = (s.cheer - time.delta_secs()).max(0.);
    if s.mode == GameMode::Math || mission_index(s.mode).is_some() {
        return;
    }
    if s.mode == GameMode::RabbitHome {
        let before_outcome = s.rabbit_home.outcome();
        s.rabbit_home.advance(time.delta_secs());
        if s.rabbit_home.take_world_rebuild() {
            s.world_dirty = true;
        }
        if before_outcome.is_none() && s.rabbit_home.outcome().is_some() {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::FruitArcade {
        if s.arcade.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::Slots {
        if s.slots.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::Fortune {
        if s.fortune.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::MusicFactory {
        if s.piano.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::PixelAssault {
        if s.assault.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::MushroomRun {
        if s.platform.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::TankBattle {
        if s.tank.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::Breakout {
        if s.breakout.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::ElementLab {
        if s.elements.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::LightPath {
        if s.light_path.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::GardenDefense {
        if s.garden.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::SkyRaid {
        if s.sky.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::BubbleIsland {
        if s.bubble.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::BubbleBomber {
        if s.bnb.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::Gatefront {
        s.gatefront.advance(time.delta_secs());
        if s.gatefront.take_save_dirty() {
            s.persist_gatefront();
        }
        if s.gatefront.take_ui_rebuild() {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::PolyBridge {
        s.poly_bridge.advance(time.delta_secs());
        if s.poly_bridge.save_dirty {
            s.poly_bridge.save_dirty = false;
            s.persist_poly_bridge();
        }
        if s.poly_bridge.ui_dirty {
            s.poly_bridge.ui_dirty = false;
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::BadPiggies {
        s.bad_piggies.advance(time.delta_secs());
        if s.bad_piggies.save_dirty {
            s.bad_piggies.save_dirty = false;
            s.persist_bad_piggies();
        }
        if s.bad_piggies.ui_dirty {
            s.bad_piggies.ui_dirty = false;
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::Townscaper {
        s.townscaper.advance(time.delta_secs());
        if s.townscaper.save_dirty {
            s.townscaper.save_dirty = false;
            s.persist_townscaper();
        }
        if s.townscaper.ui_dirty {
            s.townscaper.ui_dirty = false;
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::WorldOfGoo {
        s.world_of_goo.advance(time.delta_secs());
        if s.world_of_goo.save_dirty {
            s.world_of_goo.save_dirty = false;
            s.persist_world_of_goo();
        }
        if s.world_of_goo.ui_dirty {
            s.world_of_goo.ui_dirty = false;
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::MechaSurvivor || s.mode == GameMode::MathOdyssey || s.mode == GameMode::AngryBirds || s.mode == GameMode::CarrotDefense || s.mode == GameMode::Contra {
        return;
    }
    if s.mode == GameMode::FruitNinja {
        if s.fruit.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::Fishing {
        if s.fishing.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::HoneyHunt {
        if s.honey.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::MoonFestival {
        if s.moon.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::Snake {
        if s.snake.advance(time.delta_secs()) {
            s.ui_dirty = true;
        }
        return;
    }
    if s.mode == GameMode::Tetris {
        if s.tetris.advance(time.delta_secs()) {
            s.ui_dirty = true;
            s.persist_tetris();
        }
        return;
    }
    if s.mode == GameMode::Ball2048 && s.ball.running {
        if let Some(message) = s.ball.advance(time.delta_secs()) {
            s.message = message;
            s.ui_dirty = true;
            s.world_dirty = true;
            s.persist_sidecars();
        }
        return;
    }
    if s.runner.as_ref().is_some_and(|r| r.running) {
        s.clock += time.delta_secs();
        if s.clock >= 0.8 {
            s.clock = 0.;
            s.step();
        }
    }
}

fn piano_key_input(keys: Res<ButtonInput<KeyCode>>, mut s: ResMut<Session>) {
    if s.help_open || s.library_open || s.mode != GameMode::MusicFactory {
        return;
    }
    for (key, note) in [
        (KeyCode::KeyA, 0),
        (KeyCode::KeyS, 1),
        (KeyCode::KeyD, 2),
        (KeyCode::KeyF, 3),
    ] {
        if keys.just_pressed(key) {
            s.piano.hit(note);
            s.ui_dirty = true;
            break;
        }
    }
}

fn rabbit_runner_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    buttons: Query<(&Action, &ComputedNode, &GlobalTransform), With<Button>>,
    mut s: ResMut<Session>,
) {
    if s.library_open || s.help_open || s.mode != GameMode::RabbitHome {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let factor = window.scale_factor();
    let physical = |point: Vec2| point * factor;
    let held_points: Vec<Vec2> = touches
        .iter()
        .map(|touch| physical(touch.position()))
        .chain(
            mouse
                .pressed(MouseButton::Left)
                .then(|| window.cursor_position())
                .flatten()
                .map(physical),
        )
        .collect();
    let mut left = false;
    let mut right = false;
    let mut jump_tap = false;
    let mut roll_tap = false;
    for (action, node, transform) in &buttons {
        let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
        match action {
            Action::RabbitMove(-1) => {
                left |= held_points.iter().any(|point| rect.contains(*point));
            }
            Action::RabbitMove(1) => {
                right |= held_points.iter().any(|point| rect.contains(*point));
            }
            Action::RabbitJump => {
                let touch_pressed = touches
                    .iter_just_pressed()
                    .any(|touch| rect.contains(physical(touch.position())));
                let mouse_pressed = mouse
                    .just_pressed(MouseButton::Left)
                    .then(|| window.cursor_position())
                    .flatten()
                    .is_some_and(|point| rect.contains(physical(point)));
                jump_tap |= touch_pressed || mouse_pressed;
            }
            Action::RabbitRoll => {
                let touch_pressed = touches
                    .iter_just_pressed()
                    .any(|touch| rect.contains(physical(touch.position())));
                let mouse_pressed = mouse
                    .just_pressed(MouseButton::Left)
                    .then(|| window.cursor_position())
                    .flatten()
                    .is_some_and(|point| rect.contains(physical(point)));
                roll_tap |= touch_pressed || mouse_pressed;
            }
            _ => {}
        }
    }
    left |= keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft);
    right |= keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight);
    let direction = if right == left {
        0
    } else if right {
        1
    } else {
        -1
    };
    let jump_key = keys.just_pressed(KeyCode::Space)
        || keys.just_pressed(KeyCode::KeyJ)
        || keys.just_pressed(KeyCode::KeyW)
        || keys.just_pressed(KeyCode::ArrowUp);
    let roll_key = keys.just_pressed(KeyCode::ShiftLeft)
        || keys.just_pressed(KeyCode::ShiftRight)
        || keys.just_pressed(KeyCode::KeyE);
    if jump_key || jump_tap {
        s.rabbit_home.jump();
    }
    if roll_key || roll_tap {
        s.rabbit_home.roll();
    }
    let before_outcome = s.rabbit_home.outcome();
    let moved = s.rabbit_home.move_player(direction, time.delta_secs());
    if moved && before_outcome.is_none() && s.rabbit_home.outcome().is_some() {
        s.ui_dirty = true;
    }
}

fn tetris_key_input(keys: Res<ButtonInput<KeyCode>>, mut s: ResMut<Session>) {
    if s.library_open || s.help_open || s.mode != GameMode::Tetris {
        return;
    }
    let mut changed = false;
    if keys.just_pressed(KeyCode::KeyA) || keys.just_pressed(KeyCode::ArrowLeft) {
        changed = s.tetris.move_by(-1, 0);
    }
    if keys.just_pressed(KeyCode::KeyD) || keys.just_pressed(KeyCode::ArrowRight) {
        changed |= s.tetris.move_by(1, 0);
    }
    if keys.just_pressed(KeyCode::KeyW) || keys.just_pressed(KeyCode::ArrowUp) {
        s.tetris.rotate();
        changed = true;
    }
    if keys.just_pressed(KeyCode::KeyS) || keys.just_pressed(KeyCode::ArrowDown) {
        s.tetris.soft_drop();
        changed = true;
    }
    if keys.just_pressed(KeyCode::Space) {
        s.tetris.hard_drop();
        changed = true;
    }
    if changed {
        s.ui_dirty = true;
        s.persist_tetris();
    }
}

// The UI is rebuilt after each move, so track the physical touch rather than
// relying on a button's Interaction state. This keeps a held ↓ button falling
// smoothly even as the board refreshes underneath the finger.
fn tetris_hold_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    controls: Query<(&Action, &ComputedNode, &GlobalTransform), With<Button>>,
    mut hold: ResMut<TetrisHold>,
    mut s: ResMut<Session>,
) {
    if s.library_open || s.help_open || s.mode != GameMode::Tetris || s.tetris.failed {
        *hold = TetrisHold::default();
        return;
    }
    let mut falling = keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown);
    let mut left = keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft);
    let mut right = keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight);
    if let Ok(window) = windows.single() {
        let physical = |point: Vec2| point * window.scale_factor();
        let held_points: Vec<Vec2> = touches
            .iter()
            .map(|touch| physical(touch.position()))
            .chain(
                mouse
                    .pressed(MouseButton::Left)
                    .then(|| window.cursor_position())
                    .flatten()
                    .map(physical),
            )
            .collect();
        for (action, node, transform) in &controls {
            let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
            let hit = held_points.iter().any(|point| rect.contains(*point));
            if hit {
                match action {
                    Action::TetrisDown => falling = true,
                    Action::TetrisLeft => left = true,
                    Action::TetrisRight => right = true,
                    _ => {}
                }
            }
        }
    }
    let dir = i8::from(right) - i8::from(left);
    if !falling && dir == 0 {
        *hold = TetrisHold::default();
        return;
    }
    if !hold.active {
        // The tap action supplies the first step. Begin repeat shortly after.
        hold.active = true;
        hold.repeat_in = 0.20;
        return;
    }
    hold.repeat_in -= time.delta_secs();
    if hold.repeat_in <= 0. {
        if falling {
            s.tetris.soft_drop();
            hold.repeat_in = 0.055;
        } else if dir != 0 {
            s.tetris.move_by(dir, 0);
            hold.repeat_in = 0.075;
        }
        s.ui_dirty = true;
    }
}

fn assault_key_input(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mut s: ResMut<Session>) {
    if s.library_open || s.help_open || s.mode != GameMode::PixelAssault {
        return;
    }
    let left = keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft);
    let right = keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight);
    let direction = if left == right {
        0.
    } else if left {
        -1.
    } else {
        1.
    };
    if direction == 0. {
        s.assault.stop_player();
    } else {
        s.assault.move_player(direction, time.delta_secs());
    }
    if keys.just_pressed(KeyCode::ArrowUp) {
        s.assault.change_lane(-1);
    }
    if keys.just_pressed(KeyCode::ArrowDown) {
        s.assault.change_lane(1);
    }
    if keys.just_pressed(KeyCode::KeyW) {
        s.assault.jump();
    }
    if keys.pressed(KeyCode::Space) || keys.pressed(KeyCode::KeyJ) {
        s.assault.fire();
    }
    if direction != 0. || keys.get_just_pressed().next().is_some() {
        s.ui_dirty = true;
    }
}

fn platform_key_input(time: Res<Time>, keys: Res<ButtonInput<KeyCode>>, mut s: ResMut<Session>) {
    if s.library_open || s.help_open || s.mode != GameMode::MushroomRun {
        return;
    }
    let mut changed = false;
    let left = keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft);
    let right = keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight);
    if left != right {
        changed |= s
            .platform
            .move_player(if right { 1. } else { -1. }, time.delta_secs());
    }
    if keys.just_pressed(KeyCode::KeyW)
        || keys.just_pressed(KeyCode::ArrowUp)
        || keys.just_pressed(KeyCode::Space)
    {
        s.platform.jump();
        changed = true;
    }
    if changed {
        s.ui_dirty = true;
    }
}

// Do not depend on `Interaction::Pressed` here. The game redraws its UI while
// walking, and Bevy correctly changes a rebuilt held button into `Hovered`.
// Raw hit-testing keeps each finger working through those redraws, including a
// second finger used to jump while the first keeps walking.
fn platform_touch_hold(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    controls: Query<(&Action, &ComputedNode, &GlobalTransform), With<Button>>,
    mut s: ResMut<Session>,
) {
    if s.library_open || s.help_open || s.mode != GameMode::MushroomRun {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let physical = |point: Vec2| point * window.scale_factor();
    let held_points: Vec<Vec2> = touches
        .iter()
        .map(|touch| physical(touch.position()))
        .chain(
            mouse
                .pressed(MouseButton::Left)
                .then(|| window.cursor_position())
                .flatten()
                .map(physical),
        )
        .collect();
    let pressed_points: Vec<Vec2> = touches
        .iter_just_pressed()
        .map(|touch| physical(touch.position()))
        .chain(
            mouse
                .just_pressed(MouseButton::Left)
                .then(|| window.cursor_position())
                .flatten()
                .map(physical),
        )
        .collect();
    let mut left = false;
    let mut right = false;
    let mut jump = false;
    for (action, node, transform) in &controls {
        let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
        match action {
            Action::PlatformLeft => left |= held_points.iter().any(|point| rect.contains(*point)),
            Action::PlatformRight => right |= held_points.iter().any(|point| rect.contains(*point)),
            Action::PlatformJump => {
                jump |= pressed_points.iter().any(|point| rect.contains(*point))
            }
            _ => {}
        }
    }
    let mut changed = false;
    if left != right {
        changed |= s
            .platform
            .move_player(if right { 1. } else { -1. }, time.delta_secs());
    }
    if jump {
        s.platform.jump();
        changed = true;
    }
    if changed {
        s.ui_dirty = true;
    }
}

fn assault_touch_hold(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    controls: Query<(&Action, &ComputedNode, &GlobalTransform), With<Button>>,
    mut s: ResMut<Session>,
) {
    if s.library_open || s.help_open || s.mode != GameMode::PixelAssault {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let physical = |point: Vec2| point * window.scale_factor();
    let held_points: Vec<Vec2> = touches
        .iter()
        .map(|touch| physical(touch.position()))
        .chain(
            mouse
                .pressed(MouseButton::Left)
                .then(|| window.cursor_position())
                .flatten()
                .map(physical),
        )
        .collect();
    let mut left = false;
    let mut right = false;
    let mut fire = false;
    for (action, node, transform) in &controls {
        let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
        let held = held_points.iter().any(|point| rect.contains(*point));
        match action {
            Action::AssaultLeft => left |= held,
            Action::AssaultRight => right |= held,
            Action::AssaultFire => fire |= held,
            _ => {}
        }
    }
    let direction = if left == right {
        0.
    } else if left {
        -1.
    } else {
        1.
    };
    if direction == 0. {
        s.assault.stop_player();
    } else {
        s.assault.move_player(direction, time.delta_secs());
    }
    if fire {
        s.assault.fire();
    }
    if direction != 0. || fire {
        s.ui_dirty = true;
    }
}

fn assault_lane_from_swipe(delta: Vec2, threshold: f32) -> Option<i8> {
    if delta.y.abs() < threshold || delta.y.abs() < delta.x.abs() * 1.2 {
        return None;
    }
    Some(if delta.y < 0. { -1 } else { 1 })
}

fn assault_swipe_input(
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    playfield: Query<(&ComputedNode, &GlobalTransform), With<AssaultPlayfield>>,
    controls: Query<(&Action, &ComputedNode, &GlobalTransform), With<Button>>,
    mut swipe: ResMut<AssaultSwipe>,
    mut s: ResMut<Session>,
) {
    if s.library_open || s.help_open || s.mode != GameMode::PixelAssault {
        swipe.start = None;
        return;
    }
    let Ok(window) = windows.single() else {
        swipe.start = None;
        return;
    };
    let Ok((field_node, field_transform)) = playfield.single() else {
        swipe.start = None;
        return;
    };
    let scale = window.scale_factor();
    let field = Rect::from_center_size(field_transform.translation().truncate(), field_node.size());
    let over_control = |point: Vec2| {
        controls.iter().any(|(action, node, transform)| {
            matches!(
                action,
                Action::AssaultLeft
                    | Action::AssaultRight
                    | Action::AssaultJump
                    | Action::AssaultFire
            ) && Rect::from_center_size(transform.translation().truncate(), node.size())
                .contains(point)
        })
    };

    if swipe.start.is_none() {
        let touch_start = touches.iter_just_pressed().find_map(|touch| {
            let point = touch.position() * scale;
            (field.contains(point) && point.y < field.max.y - 44. && !over_control(point))
                .then_some((Some(touch.id()), point))
        });
        let mouse_start = mouse
            .just_pressed(MouseButton::Left)
            .then(|| window.cursor_position())
            .flatten()
            .map(|point| point * scale)
            .filter(|point| {
                field.contains(*point) && point.y < field.max.y - 44. && !over_control(*point)
            })
            .map(|point| (None, point));
        swipe.start = touch_start.or(mouse_start);
    }

    let Some((pointer_id, start)) = swipe.start else {
        return;
    };
    if pointer_id.is_some()
        && touches
            .iter_just_canceled()
            .any(|touch| Some(touch.id()) == pointer_id)
    {
        swipe.start = None;
        return;
    }
    let end = if let Some(pointer_id) = pointer_id {
        touches
            .iter_just_released()
            .find(|touch| touch.id() == pointer_id)
            .map(|touch| touch.position() * scale)
    } else if mouse.just_released(MouseButton::Left) {
        window.cursor_position().map(|point| point * scale)
    } else {
        None
    };
    if let Some(end) = end {
        swipe.start = None;
        let threshold = (field.height() * 0.04).clamp(24., 48.);
        if let Some(direction) = assault_lane_from_swipe(end - start, threshold) {
            s.assault.change_lane(direction);
            s.ui_dirty = true;
        }
    }
}

fn assault_background_fit(
    s: Res<Session>,
    playfield: Query<&ComputedNode, With<AssaultPlayfield>>,
    mut backdrops: Query<&mut Node, With<AssaultBackdrop>>,
) {
    if s.mode != GameMode::PixelAssault || s.library_open {
        return;
    }
    let (Ok(field), Ok(mut backdrop)) = (playfield.single(), backdrops.single_mut()) else {
        return;
    };
    let field_size = field.size();
    if field_size.x <= 0. || field_size.y <= 0. {
        return;
    }
    let scale = (field_size.x / 1672.).max(field_size.y / 941.) * 1.32;
    let background_width = 1672. * scale;
    let background_height = 941. * scale;
    let parallax = (s.assault.camera_x * 9.).rem_euclid(30.) / 30.;
    let max_pan = (background_width - field_size.x)
        .max(0.)
        .min(field_size.x * 0.30);
    backdrop.left = Val::Px(-max_pan * parallax);
    backdrop.top = Val::Px((field_size.y - background_height) * 0.5);
    backdrop.width = Val::Px(background_width);
    backdrop.height = Val::Px(background_height);
}

fn tank_key_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut hold: ResMut<TankHold>,
    mut s: ResMut<Session>,
) {
    if s.library_open || s.help_open || s.mode != GameMode::TankBattle || s.tank.failed {
        hold.keyboard_direction = None;
        hold.keyboard_fire = false;
        return;
    }
    if keys.just_pressed(KeyCode::KeyP) {
        s.tank.paused = !s.tank.paused;
        s.ui_dirty = true;
    }
    if s.tank.paused {
        hold.keyboard_direction = None;
        hold.keyboard_fire = false;
        return;
    }
    let bindings = [
        ([KeyCode::KeyW, KeyCode::ArrowUp], (0, -1)),
        ([KeyCode::KeyS, KeyCode::ArrowDown], (0, 1)),
        ([KeyCode::KeyA, KeyCode::ArrowLeft], (-1, 0)),
        ([KeyCode::KeyD, KeyCode::ArrowRight], (1, 0)),
    ];
    // A newly pressed direction takes priority. Keep it while held, then
    // resume another held direction when that key is released.
    hold.keyboard_direction = bindings
        .iter()
        .find(|(pair, _)| pair.iter().any(|key| keys.just_pressed(*key)))
        .or_else(|| {
            bindings.iter().find(|(pair, direction)| {
                Some(*direction) == hold.keyboard_direction
                    && pair.iter().any(|key| keys.pressed(*key))
            })
        })
        .or_else(|| {
            bindings
                .iter()
                .find(|(pair, _)| pair.iter().any(|key| keys.pressed(*key)))
        })
        .map(|(_, direction)| *direction);
    hold.keyboard_fire = keys.pressed(KeyCode::Space) || keys.pressed(KeyCode::KeyJ);
}

// Capture each control's finger so UI rebuilding and a second finger never
// interrupt a held direction or shot. Both keyboard and touch use one cadence.
fn tank_touch_hold(
    time: Res<Time>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    controls: Query<(
        &ComputedNode,
        &GlobalTransform,
        Option<&TankStick>,
        Option<&TankFirePad>,
    )>,
    mut hold: ResMut<TankHold>,
    mut s: ResMut<Session>,
) {
    if s.library_open
        || s.help_open
        || s.mode != GameMode::TankBattle
        || s.tank.failed
        || s.tank.paused
    {
        *hold = TankHold::default();
        return;
    }
    let Ok(window) = windows.single() else {
        *hold = TankHold::default();
        return;
    };
    if !window.focused {
        *hold = TankHold::default();
        return;
    }
    let physical = |point: Vec2| point * window.scale_factor();
    // Touch-generated mouse events must not acquire the same controls twice.
    let use_mouse = touches.iter().next().is_none()
        && touches.iter_just_released().next().is_none()
        && touches.iter_just_canceled().next().is_none();
    let pointer_point = |pointer: Option<Option<u64>>| match pointer {
        Some(Some(id)) => touches.get_pressed(id).map(|t| physical(t.position())),
        Some(None) if use_mouse && mouse.pressed(MouseButton::Left) => {
            window.cursor_position().map(physical)
        }
        _ => None,
    };
    if pointer_point(hold.pointer).is_none() {
        hold.pointer = None;
    }
    if pointer_point(hold.fire_pointer).is_none() {
        hold.fire_pointer = None;
    }
    for (node, transform, stick, fire) in &controls {
        if stick.is_none() && fire.is_none() {
            continue;
        }
        let center = transform.translation().truncate();
        let radius = node.size().x.min(node.size().y) / 2.;
        if radius <= 0. {
            continue;
        }
        let inside = |point: Vec2| physical(point).distance(center) <= radius;
        let occupied = if stick.is_some() {
            hold.fire_pointer
        } else {
            hold.pointer
        };
        let touch = touches
            .iter_just_pressed()
            .find(|t| occupied != Some(Some(t.id())) && inside(t.position()));
        let pressed = touch.map(|t| Some(t.id())).or_else(|| {
            (use_mouse
                && occupied != Some(None)
                && mouse.just_pressed(MouseButton::Left)
                && window.cursor_position().is_some_and(inside))
            .then_some(None)
        });
        if stick.is_some() {
            if hold.pointer.is_none() {
                hold.pointer = pressed;
            }
            // Refresh the geometry during a resize without losing the finger.
            hold.center = center;
            hold.radius = radius;
        }
        if fire.is_some() && hold.fire_pointer.is_none() {
            hold.fire_pointer = pressed;
        }
    }
    let stick_direction = if let Some(point) = pointer_point(hold.pointer) {
        let delta = point - hold.center;
        hold.knob = delta.clamp_length_max(hold.radius * 0.6) / hold.radius.max(1.);
        tank_stick_direction(delta, hold.radius, hold.direction)
    } else {
        hold.knob = Vec2::ZERO;
        None
    };
    let direction = stick_direction.or(hold.keyboard_direction);
    let firing = pointer_point(hold.fire_pointer).is_some() || hold.keyboard_fire;
    if hold.drive(&mut s.tank, direction, firing, time.delta_secs()) {
        s.ui_dirty = true;
    }
}

fn animate_tank_stick(hold: Res<TankHold>, mut knobs: Query<&mut Node, With<TankKnob>>) {
    for mut node in &mut knobs {
        node.left = Val::Percent(32. + hold.knob.x * 50.);
        node.top = Val::Percent(32. + hold.knob.y * 50.);
    }
}

fn bubble_screen_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    boards: Query<(&ComputedNode, &GlobalTransform), With<BubbleBoard>>,
    mut hold: ResMut<BubbleHold>,
    mut s: ResMut<Session>,
) {
    if s.help_open || s.library_open || s.mode != GameMode::BubbleIsland || s.bubble.failed {
        hold.0 = false;
        return;
    }
    if touches.iter_just_canceled().next().is_some() {
        hold.0 = false;
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((node, transform)) = boards.single() else {
        return;
    };
    let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
    let active = mouse.pressed(MouseButton::Left) || touches.iter().next().is_some();
    let point = touches
        .iter()
        .next()
        .map(|t| t.position())
        .or_else(|| window.cursor_position());
    if active {
        if let Some(point) = point {
            let physical = point * window.scale_factor();
            let began = mouse.just_pressed(MouseButton::Left)
                || touches.iter_just_pressed().next().is_some();
            if began {
                hold.0 = rect.contains(physical) && s.bubble.shot.is_none();
            }
            if hold.0 {
                let uv = (physical - rect.min) / rect.size();
                if uv.y > 0.88 {
                    hold.0 = false;
                } else {
                    s.bubble.aim = uv.clamp(Vec2::new(0.06, 0.06), Vec2::new(0.94, 0.73));
                }
                s.ui_dirty = true;
            }
        }
    } else if hold.0 {
        hold.0 = false;
        let aim = s.bubble.aim;
        s.bubble.shoot(aim);
        s.ui_dirty = true;
    }
}

fn bomber_key_input(keys: Res<ButtonInput<KeyCode>>, mut s: ResMut<Session>) {
    if s.help_open || s.library_open || s.mode != GameMode::BubbleBomber {
        return;
    }
    let mut changed = false;
    if keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyP) {
        if !s.bomber.failed && !s.bomber.won {
            s.bomber.paused = !s.bomber.paused;
        }
        s.ui_dirty = true;
        return;
    }
    for (key, dx, dy) in [
        (KeyCode::KeyW, 0, -1),
        (KeyCode::ArrowUp, 0, -1),
        (KeyCode::KeyS, 0, 1),
        (KeyCode::ArrowDown, 0, 1),
        (KeyCode::KeyA, -1, 0),
        (KeyCode::ArrowLeft, -1, 0),
        (KeyCode::KeyD, 1, 0),
        (KeyCode::ArrowRight, 1, 0),
    ] {
        if keys.just_pressed(key) {
            s.bomber.move_player(dx, dy);
            changed = true;
            break;
        }
    }
    if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::KeyJ) {
        s.bomber.place_bomb();
        changed = true;
    }
    if changed {
        s.ui_dirty = true;
    }
}

fn bomber_keyboard_direction(
    keys: &ButtonInput<KeyCode>,
    previous: Option<(i8, i8)>,
) -> Option<(i8, i8)> {
    let directions = [
        (KeyCode::ArrowUp, KeyCode::KeyW, (0, -1)),
        (KeyCode::ArrowDown, KeyCode::KeyS, (0, 1)),
        (KeyCode::ArrowLeft, KeyCode::KeyA, (-1, 0)),
        (KeyCode::ArrowRight, KeyCode::KeyD, (1, 0)),
    ];
    directions
        .iter()
        .find_map(|(a, b, d)| (keys.just_pressed(*a) || keys.just_pressed(*b)).then_some(*d))
        .or_else(|| {
            directions.iter().find_map(|(a, b, d)| {
                (Some(*d) == previous && (keys.pressed(*a) || keys.pressed(*b))).then_some(*d)
            })
        })
        .or_else(|| {
            directions
                .iter()
                .find_map(|(a, b, d)| (keys.pressed(*a) || keys.pressed(*b)).then_some(*d))
        })
}

fn bomber_hold_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    controls: Query<(&Action, &ComputedNode, &GlobalTransform), With<Button>>,
    mut hold: ResMut<BomberHold>,
    pads: Query<(), With<BomberJoystick>>,
    mut s: ResMut<Session>,
) {
    if s.help_open
        || s.library_open
        || s.mode != GameMode::BubbleBomber
        || s.bomber.failed
        || s.bomber.paused
        || s.bomber.won
    {
        *hold = BomberHold::default();
        return;
    }
    if !pads.is_empty() {
        return;
    }
    let mut direction = bomber_keyboard_direction(&keys, hold.direction);
    if let Ok(window) = windows.single() {
        let point = touches.iter().next().map(|t| t.position()).or_else(|| {
            mouse
                .pressed(MouseButton::Left)
                .then(|| window.cursor_position())
                .flatten()
        });
        if let Some(point) = point {
            for (action, node, transform) in &controls {
                if let Action::BomberMove(dx, dy) = action {
                    if Rect::from_center_size(transform.translation().truncate(), node.size())
                        .contains(point * window.scale_factor())
                    {
                        direction = Some((*dx, *dy));
                        break;
                    }
                }
            }
        }
    }
    if direction != hold.direction {
        hold.direction = direction;
        hold.remaining = 0.16;
        if let Some((dx, dy)) = direction {
            if bomber_keyboard_direction(&keys, hold.direction).is_some()
                && !keys.get_just_pressed().any(|key| {
                    matches!(
                        key,
                        KeyCode::ArrowUp
                            | KeyCode::ArrowDown
                            | KeyCode::ArrowLeft
                            | KeyCode::ArrowRight
                            | KeyCode::KeyW
                            | KeyCode::KeyA
                            | KeyCode::KeyS
                            | KeyCode::KeyD
                    )
                })
            {
                s.bomber.move_player(dx, dy);
                s.ui_dirty = true;
            }
        }
    } else if let Some((dx, dy)) = direction {
        hold.remaining -= time.delta_secs();
        if hold.remaining <= 0. {
            hold.remaining = 0.16;
            s.bomber.move_player(dx, dy);
            s.ui_dirty = true;
        }
    }
}

fn bomber_joystick_input(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window, With<PrimaryWindow>>,
    pads: Query<(&ComputedNode, &GlobalTransform), With<BomberJoystick>>,
    actions: Query<(&ComputedNode, &GlobalTransform), With<BomberTouchPlace>>,
    mut knobs: Query<&mut Node, With<BomberJoystickKnob>>,
    mut hold: ResMut<BomberHold>,
    mut s: ResMut<Session>,
) {
    if s.mode != GameMode::BubbleBomber
        || s.library_open
        || s.help_open
        || s.bomber.failed
        || s.bomber.paused
        || s.bomber.won
    {
        *hold = BomberHold::default();
        for mut knob in &mut knobs {
            knob.left = Val::Percent(27.);
            knob.top = Val::Percent(27.);
        }
        return;
    }
    let (Ok(window), Ok((node, transform))) = (windows.single(), pads.single()) else {
        return;
    };
    let factor = window.scale_factor();
    let center = transform.translation().truncate();
    let radius = node.size().x * 0.5;
    if hold
        .touch_id
        .is_some_and(|id| touches.get_pressed(id).is_none())
    {
        hold.touch_id = None;
    }
    if hold.touch_id.is_none() {
        hold.touch_id = touches
            .iter_just_pressed()
            .find(|t| (t.position() * factor - center).length() <= radius)
            .map(|t| t.id());
    }
    if mouse.just_pressed(MouseButton::Left) && touches.iter().next().is_none() {
        hold.mouse_active = window
            .cursor_position()
            .is_some_and(|p| (p * factor - center).length() <= radius);
    }
    if !mouse.pressed(MouseButton::Left) {
        hold.mouse_active = false;
    }
    let point = hold
        .touch_id
        .and_then(|id| touches.get_pressed(id))
        .map(|t| t.position())
        .or_else(|| {
            if hold.mouse_active {
                window.cursor_position()
            } else {
                None
            }
        });
    let offset = point.map(|p| p * factor - center).unwrap_or(Vec2::ZERO);
    let visual = offset.clamp_length_max(radius * 0.54) / radius.max(1.) * 50.;
    for mut knob in &mut knobs {
        knob.left = Val::Percent(27. + visual.x);
        knob.top = Val::Percent(27. + visual.y);
    }
    let direction = bomber_joystick_direction(offset, radius)
        .or_else(|| bomber_keyboard_direction(&keys, hold.direction));
    if direction != hold.direction {
        hold.direction = direction;
        hold.remaining = 0.;
    }
    if let Some((dx, dy)) = direction {
        hold.remaining -= time.delta_secs();
        if hold.remaining <= 0. {
            // Keyboard's initial step is handled by bomber_key_input.
            let keyboard_initial = point.is_none() && keys.get_just_pressed().next().is_some();
            if !keyboard_initial {
                s.bomber.move_player(dx, dy);
                s.ui_dirty = true;
            }
            hold.remaining = 0.16;
        }
    }
    for (node, transform) in &actions {
        let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
        let touch_press = touches
            .iter_just_pressed()
            .any(|t| Some(t.id()) != hold.touch_id && rect.contains(t.position() * factor));
        let mouse_press = touches.iter().next().is_none()
            && mouse.just_pressed(MouseButton::Left)
            && window
                .cursor_position()
                .is_some_and(|p| rect.contains(p * factor));
        if touch_press || mouse_press {
            s.bomber.place_bomb();
            s.ui_dirty = true;
        }
    }
}

fn bomber_board_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    boards: Query<(&BomberBoard, &ComputedNode, &GlobalTransform)>,
    controls: Query<(&ComputedNode, &GlobalTransform), With<Button>>,
    mut s: ResMut<Session>,
) {
    if s.mode != GameMode::BubbleBomber
        || s.library_open
        || s.help_open
        || s.bomber.failed
        || s.bomber.paused
        || s.bomber.won
    {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let point = touches
        .iter_just_pressed()
        .next()
        .map(|t| t.position())
        .or_else(|| {
            mouse
                .just_pressed(MouseButton::Left)
                .then(|| window.cursor_position())
                .flatten()
        });
    let Some(point) = point else {
        return;
    };
    let Ok((board, node, transform)) = boards.single() else {
        return;
    };
    let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
    let point = point * window.scale_factor();
    if controls.iter().any(|(node, transform)| {
        Rect::from_center_size(transform.translation().truncate(), node.size()).contains(point)
    }) {
        return;
    }
    if !rect.contains(point) {
        return;
    }
    let grid = ((point - rect.min) / rect.size())
        * Vec2::new(board.visible_columns as f32, BOMBER_ROWS as f32);
    let target = (
        board.first_column + grid.x.floor() as i8,
        grid.y.floor() as i8,
    );
    let delta = (target.0 - s.bomber.player.0, target.1 - s.bomber.player.1);
    if delta.0.abs() + delta.1.abs() == 1 {
        let before = s.bomber.player;
        s.bomber.move_player(delta.0, delta.1);
        if before == s.bomber.player {
            s.bomber.feedback = "这里被挡住了，点亮着的空格走。".into();
        } else {
            s.bomber.feedback = "走到了！继续点身边的亮格，或按住方向键。".into();
        }
    } else {
        s.bomber.feedback = "点身边上、下、左、右的亮格，就能走一步。".into();
    }
    s.ui_dirty = true;
}

fn fruit_screen_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut slash: ResMut<FruitSlash>,
    mut s: ResMut<Session>,
) {
    if s.library_open || s.help_open || s.mode != GameMode::FruitNinja || s.fruit.failed {
        slash.last = None;
        return;
    }
    let active = mouse.pressed(MouseButton::Left) || touches.iter().next().is_some();
    if !active {
        slash.last = None;
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let point = touches
        .iter()
        .next()
        .map(|touch| touch.position())
        .or_else(|| window.cursor_position());
    let Some(point) = point else {
        return;
    };
    let current = Vec2::new(point.x / window.width(), point.y / window.height());
    if let Some(last) = slash.last {
        // Ignore sudden multi-touch finger-ID jumps (> 35% of screen in 1 frame)
        if last.distance(current) < 0.35 {
            s.fruit.slice_between(last, current);
        }
    }
    slash.last = Some(current);
    s.ui_dirty = true;
}

fn fishing_screen_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    controls: Query<(&ComputedNode, &GlobalTransform), With<Button>>,
    mut s: ResMut<Session>,
) {
    if s.library_open || s.help_open || s.mode != GameMode::Fishing {
        return;
    }
    let point = touches
        .iter_just_pressed()
        .next()
        .map(|touch| touch.position())
        .or_else(|| {
            mouse
                .just_pressed(MouseButton::Left)
                .then(|| windows.single().ok()?.cursor_position())
                .flatten()
        });
    let Some(point) = point else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let physical = point * window.scale_factor();
    if controls.iter().any(|(node, transform)| {
        Rect::from_center_size(transform.translation().truncate(), node.size()).contains(physical)
    }) {
        return;
    }
    s.fishing.fire_at(Vec2::new(
        point.x / window.width(),
        point.y / window.height(),
    ));
    s.ui_dirty = true;
}

fn honey_screen_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    controls: Query<(&ComputedNode, &GlobalTransform), With<Button>>,
    mut s: ResMut<Session>,
) {
    if s.library_open || s.help_open || s.mode != GameMode::HoneyHunt {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let point = touches
        .iter_just_pressed()
        .next()
        .map(|touch| touch.position())
        .or_else(|| {
            mouse
                .just_pressed(MouseButton::Left)
                .then(|| window.cursor_position())
                .flatten()
        });
    let Some(point) = point else {
        return;
    };
    // Buttons handle their own actions. A menu tap must not also launch a hook.
    let physical = point * window.scale_factor();
    if controls.iter().any(|(node, transform)| {
        Rect::from_center_size(transform.translation().truncate(), node.size()).contains(physical)
    }) {
        return;
    }
    s.honey.launch();
    s.ui_dirty = true;
}

fn button_feedback(
    mut buttons: Query<(&Interaction, &ButtonTone, &mut BackgroundColor), Changed<Interaction>>,
) {
    for (interaction, tone, mut background) in &mut buttons {
        let c = tone.0.to_srgba();
        let (factor, lift) = match interaction {
            Interaction::Pressed => (0.88, 0.),
            Interaction::Hovered => (0.92, 0.08),
            Interaction::None => (1., 0.),
        };
        background.0 = Color::srgba(
            c.red * factor + lift,
            c.green * factor + lift,
            c.blue * factor + lift,
            c.alpha,
        );
    }
}

// Apply the active game's palette to every screen, then give the main action a
// clear, predictable visual priority. Individual layouts remain game-specific.
fn normalize_game_buttons(
    mut commands: Commands,
    session: Res<Session>,
    mut buttons: Query<
        (
            Entity,
            Option<&Action>,
            &mut BackgroundColor,
            Option<&mut ButtonTone>,
            Option<&mut BorderColor>,
            Option<&BorderRadius>,
            &mut Node,
            Option<&Children>,
        ),
        (Added<Button>, Without<InvisibleHotspot>),
    >,
    mut text_colors: Query<&mut TextColor>,
) {
    // These screens define their own paper, ink and state colors. The generic
    // library accent would overwrite the choices and their live feedback.
    if matches!(
        session.mode,
        GameMode::Sudoku
            | GameMode::MagicSquare
            | GameMode::TwentyFour
            | GameMode::SkyRaid
            | GameMode::GardenDefense
            | GameMode::Math
            | GameMode::Fortune
            | GameMode::CloudBridge
            | GameMode::Island
            | GameMode::CrystalGarden
            | GameMode::FreeBuild
            | GameMode::PolyBridge
            | GameMode::BadPiggies
            | GameMode::Townscaper
            | GameMode::WorldOfGoo
            | GameMode::MechaSurvivor
            | GameMode::MathOdyssey
            | GameMode::AngryBirds
            | GameMode::CarrotDefense
            | GameMode::Contra
    ) && !session.library_open
    {
        return;
    }
    for (entity, action, mut background, tone, border, radius, mut node, children) in &mut buttons {
        // Zero-alpha buttons are deliberate hit areas over artwork. Leave them
        // invisible; recoloring them creates stray boxes on top of the art.
        if background.0.to_srgba().alpha <= 0.001 {
            continue;
        }
        let primary = !session.library_open && action.is_some_and(is_primary_game_action);
        let fill = if session.library_open {
            background.0.to_srgba()
        } else {
            library::card_color(session.mode).to_srgba()
        };
        let base = Color::srgba(
            fill.red * if primary { 0.78 } else { 1. },
            fill.green * if primary { 0.78 } else { 1. },
            fill.blue * if primary { 0.78 } else { 1. },
            if session.library_open {
                fill.alpha
            } else {
                0.96
            },
        );
        if primary {
            background.0 = base;
            if let Some(mut tone) = tone {
                tone.0 = base;
            }
            if let Some(children) = children {
                for child in children.iter() {
                    if let Ok(mut color) = text_colors.get_mut(child) {
                        color.0 = Color::WHITE;
                    }
                }
            }
        }
        let base = base.to_srgba();
        let edge = Color::srgba(
            (base.red + if primary { 0.22 } else { 0.18 }).clamp(0., 1.),
            (base.green + if primary { 0.22 } else { 0.18 }).clamp(0., 1.),
            (base.blue + if primary { 0.22 } else { 0.18 }).clamp(0., 1.),
            base.alpha,
        );
        if let Some(mut border) = border {
            border.0 = edge;
        } else {
            commands.entity(entity).insert(BorderColor(edge));
        }
        if node.border == UiRect::ZERO {
            node.border = UiRect::all(Val::Px(if primary { 2. } else { 1. }));
        }
        if radius.is_none() {
            commands
                .entity(entity)
                .insert(BorderRadius::all(Val::Px(12.)));
        }
    }
}

fn is_primary_game_action(action: &Action) -> bool {
    matches!(
        action,
        Action::GoldToggle
            | Action::DescentStart
            | Action::FortuneRoll
            | Action::ArcadeSpin
            | Action::ArcadeStop(_)
            | Action::ArcadeNewRound
            | Action::SlotsSpin
            | Action::HoneyLaunch
            | Action::HoneyAimLeft
            | Action::HoneyAimRight
            | Action::MoonShake
            | Action::MathCheck
            | Action::MathAnswer(_)
            | Action::MathNext
            | Action::ElementNext
            | Action::TetrisDrop
            | Action::BreakoutLaunch
            | Action::BuilderTest
            | Action::RestaurantCheck
            | Action::GardenStart
            | Action::GardenNext
            | Action::RabbitNext
            | Action::Run
            | Action::Finish
            | Action::TankRetry
            | Action::SokobanNext
            | Action::SudokuNew
            | Action::MagicSquareNew
            | Action::MagicSquareReset
            | Action::TwentyFourNewRound
            | Action::TangramNext
            | Action::TangramReset
            | Action::LightNext
            | Action::BallStart
            | Action::CloudWalk(CloudAction::Enter)
            | Action::Puzzle(PuzzleAction::Run)
    )
}

fn buttons(
    query: Query<(&Interaction, &Action), (Changed<Interaction>, With<Button>)>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut gate: ResMut<PressGate>,
    library_drag: Res<LibraryDrag>,
    offscreen: Option<Res<OffscreenRenderTarget>>,
    mut s: ResMut<Session>,
) {
    if !mouse.pressed(MouseButton::Left) && touches.iter().next().is_none() {
        gate.0 = false;
    }
    if gate.0 {
        return;
    }
    for (interaction, action) in &query {
        if *interaction != Interaction::Pressed {
            continue;
        }
        gate.0 = true;
        if s.library_open
            && ((matches!(action, Action::SelectGame(_)) && offscreen.is_none())
                || library_drag.captures_pointer())
        {
            continue;
        }
        if s.help_open && !matches!(action, Action::CloseHelp | Action::Library) {
            continue;
        }
        // Cloud direction buttons are hold controls. `cloud_walk_input` owns
        // both their tap step and repeat cadence, so dispatching the button
        // action here as well would move twice on every press.
        if s.mode == GameMode::CloudBridge
            && matches!(action, Action::CloudWalk(CloudAction::Move(..)))
        {
            break;
        }
        match *action {
            Action::CloudWalk(a) => {
                if s.mode == GameMode::CloudBridge {
                    cloud_action(&mut s, a);
                    s.ui_dirty = true;
                    if !matches!(a, CloudAction::Move(..)) || s.cloud_walk.won {
                        persist_cloud_walk(&mut s);
                    }
                }
                break;
            }
            Action::Puzzle(a) => {
                if builder_mode(&s) {
                    puzzle_action(&mut s, a);
                    s.ui_dirty = true;
                    persist_puzzle(&mut s);
                }
                break;
            }
            Action::GoldToggle => s.gold_runner.toggle(),
            Action::GoldReset => s.gold_runner.reset(),
            Action::GoldNext => s.gold_runner.next(),
            Action::DescentStart => s.descent.start(),
            Action::DescentToggle => s.descent.toggle(),
            Action::DescentEndless => s.descent.continue_endless(),
            Action::Help => s.help_open = true,
            Action::CloseHelp => s.help_open = false,
            Action::MathTools => s.math_tools = !s.math_tools,
            Action::MissionHint => {
                let task = mission_question(s.mode, s.mission_step);
                s.mission_feedback = format!("提示：{}", task.hint);
            }
            Action::BubbleAssist => {
                if s.bubble.shot.is_none() {
                    if let Some(aim) = s.bubble.recommended_aim() {
                        s.bubble.aim = aim;
                        s.bubble.feedback = "瞄好啦！点「发射」试试这条路线。".into();
                    } else {
                        s.bubble.feedback = "暂时没有直接同色路线，试着利用墙壁反弹。".into();
                    }
                }
            }
            Action::BubbleFire => {
                let aim = s.bubble.aim;
                s.bubble.shoot(aim);
            }
            Action::MissionChoice(choice) => {
                if !s.mission_done && mission_index(s.mode).is_some() {
                    let task = mission_question(s.mode, s.mission_step);
                    let prerequisites_met = !((s.mode == GameMode::Firefighters
                        && s.mission_step >= 4
                        && s.fire_route_progress < 4)
                        || (s.mode == GameMode::Detective
                            && s.mission_step == 3
                            && (!detective_board_ready(
                                s.detective_clues,
                                s.detective_board_placed,
                            ) || s.detective_links.iter().any(|link| *link == u8::MAX)))
                        || (s.mode == GameMode::SpaceFarm
                            && s.mission_step == 2
                            && !farm_conditions_met(
                                s.farm_light,
                                s.farm_water,
                                s.farm_temperature,
                            ))
                        || (s.mode == GameMode::SpaceFarm
                            && s.mission_step == 3
                            && (!farm_final_ready(
                                s.farm_light,
                                s.farm_water,
                                s.farm_temperature,
                                s.farm_growth,
                                s.farm_secondary_crop,
                            ) || s.farm_beds[0][3] < 2
                                || !s.farm_secondary_crop)));
                    if choice == task.correct && prerequisites_met {
                        let i = mission_index(s.mode).unwrap();
                        s.mission_stars[i] = s.mission_stars[i].max(s.mission_step + 1);
                        s.mission_done = true;
                        s.mission_wrong = None;
                        s.cheer = 1.4;
                        s.mission_feedback = match s.mode {
                            GameMode::Detective if s.mission_step < 3 => {
                                s.detective_clues |= 1 << s.mission_step;
                                format!(
                                    "{}  ·  已整理证据 {}/3",
                                    task.success,
                                    s.detective_clues.count_ones()
                                )
                            }
                            GameMode::Detective => "证据已经连成线索链，推理结论正确！".into(),
                            GameMode::SpaceFarm => {
                                match s.mission_step {
                                    0 => s.farm_light = 1,
                                    1 => s.farm_water = 1,
                                    2 => s.farm_growth = s.farm_growth.saturating_add(1),
                                    _ => {}
                                }
                                format!(
                                    "{}  ·  光照 {}  水分 {}  温度 {}  生长 {}",
                                    task.success,
                                    s.farm_light,
                                    s.farm_water,
                                    s.farm_temperature,
                                    s.farm_growth
                                )
                            }
                            _ => task.success.into(),
                        };
                    } else {
                        s.mission_wrong = Some(choice);
                        s.mission_feedback = if choice == task.correct
                            && s.mode == GameMode::Firefighters
                            && s.mission_step >= 4
                            && s.fire_route_progress < 4
                        {
                            "先按地面安全标记规划四步撤离路线，绕开红色火点。".into()
                        } else if choice == task.correct && s.mode == GameMode::Detective {
                            if s.detective_clues & 0b111 != 0b111 {
                                "证据还不完整，先核对脚印、展厅记录和羽毛线索。".into()
                            } else if s.detective_board_placed != 0b111
                                || s.detective_links.iter().any(|link| *link == u8::MAX)
                            {
                                "先将三条线索分别关联到夜游客、管理员和修复师，再提交推理。".into()
                            } else {
                                "证据关联完整，可以提交推理。".into()
                            }
                        } else if choice == task.correct
                            && s.mode == GameMode::SpaceFarm
                            && !farm_conditions_met(s.farm_light, s.farm_water, s.farm_temperature)
                        {
                            "把光照、水分和温度分别调到 2，再观察植物变化。".into()
                        } else if choice == task.correct
                            && s.mode == GameMode::SpaceFarm
                            && s.mission_step == 3
                            && !s.farm_secondary_crop
                        {
                            "先在温室空床并种一株生菜，再制作补给。".into()
                        } else if choice == task.correct
                            && s.mode == GameMode::SpaceFarm
                            && s.mission_step == 3
                        {
                            "果实还没成熟。先补齐光照、水分和温度，再观察生长阶段。".into()
                        } else if choice == task.correct && s.mode == GameMode::SpaceFarm {
                            "先逐项检查温室光照和土壤水分，再观察果实变化。".into()
                        } else {
                            task.hint.into()
                        };
                    }
                }
            }
            Action::FireRoute(cell) => {
                if s.mode == GameMode::Firefighters
                    && !s.mission_done
                    && s.mission_step >= 4
                    && s.fire_route_progress < 4
                {
                    let route = fire_route_order(s.mission_step);
                    if cell == route[s.fire_route_progress.min(3)] {
                        s.fire_route_progress += 1;
                        s.mission_wrong = None;
                        if s.fire_route_progress == 4 {
                            if let Some(index) = mission_index(s.mode) {
                                s.mission_stars[index] =
                                    s.mission_stars[index].max(s.mission_step + 1);
                            }
                            s.mission_done = true;
                            s.cheer = 1.4;
                            s.mission_feedback =
                                mission_question(s.mode, s.mission_step).success.into();
                        } else {
                            s.mission_feedback = format!(
                                "安全脚印已连接 {}/4，继续沿蓝绿色路线前进。",
                                s.fire_route_progress
                            );
                        }
                    } else {
                        s.fire_route_progress = usize::from(cell == route[0]);
                        let hazard = if s.mission_step == 4 {
                            cell == 2 || cell == 3
                        } else {
                            cell == 1 || cell == 2
                        };
                        s.mission_feedback = if hazard {
                            "前方是火场危险格！路线已清空，请改走安全脚印。".into()
                        } else {
                            "路线没有接上，回到起点重新规划。".into()
                        };
                    }
                }
            }
            Action::DetectiveEvidence(evidence) => {
                if s.mode == GameMode::Detective && s.mission_step == 3 && evidence < 3 {
                    let bit = 1 << evidence;
                    if s.detective_clues & bit == 0 {
                        s.mission_feedback = "这条线索还没找到，先完成前三项现场调查。".into();
                    } else {
                        s.detective_selected_clue = Some(evidence);
                        s.mission_feedback = format!(
                            "已选中{}，请选择对应人物。",
                            ["脚印", "展厅记录", "羽毛"][evidence]
                        );
                        s.mission_wrong = None;
                    }
                }
            }
            Action::DetectiveSuspect(suspect) => {
                if s.mode == GameMode::Detective && s.mission_step == 3 && suspect < 3 {
                    if let Some(clue) = s.detective_selected_clue.take() {
                        if [0, 1, 2][clue] == suspect {
                            s.detective_links[clue] = suspect as u8;
                            s.detective_board_placed |= 1 << clue;
                            s.mission_feedback = format!(
                                "{}已正确关联{}。",
                                ["脚印", "展厅记录", "羽毛"][clue],
                                ["夜游客", "管理员", "修复师"][suspect]
                            );
                        } else {
                            s.detective_links[clue] = u8::MAX;
                            s.detective_board_placed &= !(1 << clue);
                            s.mission_feedback = "人物与线索不吻合，请重新配对。".into();
                        }
                    } else {
                        s.mission_feedback =
                            "先选择一张已发现的线索，再选择人物；已关联线索可以重新选择。".into();
                    }
                }
            }
            Action::DetectiveCheck => {
                if s.mode == GameMode::Detective {
                    let missing = (0..3)
                        .filter(|i| s.detective_clues & (1 << i) == 0)
                        .map(|i| ["脚印", "展厅记录", "羽毛"][i])
                        .collect::<Vec<_>>();
                    s.mission_feedback = if missing.is_empty() {
                        format!(
                            "线索核对：已发现 3/3，人物关联 {}/3。",
                            s.detective_board_placed.count_ones()
                        )
                    } else {
                        format!("还需调查：{}。", missing.join("、"))
                    };
                }
            }
            Action::DetectiveRecords => {
                if s.mode == GameMode::Detective {
                    let facts = [
                        "脚印与夜游客鞋底花纹吻合",
                        "展柜记录由管理员签名",
                        "修复师检查展柜时发现小鸟羽毛",
                    ];
                    let found = facts
                        .iter()
                        .enumerate()
                        .filter(|(index, _)| s.detective_clues & (1 << index) != 0)
                        .map(|(_, name)| *name)
                        .collect::<Vec<_>>();
                    s.mission_feedback = if found.is_empty() {
                        "调查记录：还没有收集到线索。".into()
                    } else {
                        format!("调查记录：{}。", found.join("；"))
                    };
                }
            }
            Action::FarmAdjust(variable, delta) => {
                if s.mode == GameMode::SpaceFarm && variable < 3 && !s.mission_done {
                    let bed = s.farm_selected_bed.min(2);
                    let bed_index = match variable {
                        0 => 2,
                        1 => 0,
                        _ => 1,
                    };
                    if variable == 2 {
                        s.farm_beds[bed][bed_index] = (i16::from(s.farm_beds[bed][bed_index])
                            + i16::from(delta))
                        .clamp(0, 40) as u8;
                    } else {
                        s.farm_beds[bed][bed_index] =
                            (i16::from(s.farm_beds[bed][bed_index]) + i16::from(delta) * 10)
                                .clamp(0, 100) as u8;
                    }
                    if bed == 0 {
                        let value = if variable == 0 {
                            &mut s.farm_light
                        } else if variable == 1 {
                            &mut s.farm_water
                        } else {
                            &mut s.farm_temperature
                        };
                        *value = adjust_farm_level(*value, delta);
                    }
                    s.mission_feedback = format!(
                        "{}：水分 {}% · 光照 {}% · 温度 {}°C（达标需水分/光照≥70%、温度20–24°C）",
                        ["番茄床", "草莓床", "生菜床"][bed],
                        s.farm_beds[bed][0],
                        s.farm_beds[bed][2],
                        s.farm_beds[bed][1]
                    );
                    let planted = bed < 2 || s.farm_secondary_crop;
                    if planted
                        && s.farm_beds[bed][0] >= 70
                        && s.farm_beds[bed][2] >= 70
                        && (20..=24).contains(&s.farm_beds[bed][1])
                    {
                        s.farm_beds[bed][3] = s.farm_beds[bed][3].saturating_add(1).min(2);
                        s.farm_beds[bed][0] = s.farm_beds[bed][0].saturating_sub(20);
                        s.farm_beds[bed][2] = s.farm_beds[bed][2].saturating_sub(20);
                        s.mission_feedback = format!(
                            "{}进入生长阶段 {}/2",
                            ["番茄床", "草莓床", "生菜床"][bed],
                            s.farm_beds[bed][3]
                        );
                    }
                    if s.mission_step == 2
                        && farm_conditions_met(s.farm_light, s.farm_water, s.farm_temperature)
                        && s.farm_beds[0][3] >= 2
                    {
                        s.farm_growth = 100;
                        if let Some(index) = mission_index(s.mode) {
                            s.mission_stars[index] = s.mission_stars[index].max(s.mission_step + 1);
                        }
                        s.mission_done = true;
                        s.cheer = 1.4;
                        s.mission_feedback = format!(
                            "{}  ·  温室达标，番茄开始成熟。",
                            mission_question(s.mode, s.mission_step).success
                        );
                    }
                    if s.mission_step == 3
                        && s.farm_secondary_crop
                        && s.farm_beds[0][3] >= 2
                        && farm_final_ready(
                            s.farm_light,
                            s.farm_water,
                            s.farm_temperature,
                            s.farm_growth,
                            s.farm_secondary_crop,
                        )
                    {
                        s.mission_done = true;
                        s.cheer = 1.4;
                        s.mission_feedback =
                            mission_question(s.mode, s.mission_step).success.into();
                    }
                }
            }
            Action::FarmSelectBed(bed) => {
                if s.mode == GameMode::SpaceFarm && bed < 3 {
                    s.farm_selected_bed = bed;
                    s.mission_feedback = format!("已选择{}。", ["番茄床", "草莓床", "生菜床"][bed]);
                }
            }
            Action::FarmPlantCrop => {
                if s.mode == GameMode::SpaceFarm && s.mission_step == 3 && !s.mission_done {
                    if s.farm_selected_bed != 2 {
                        s.mission_feedback = "选择空的生菜床后再播种。".into();
                    } else if !s.farm_secondary_crop {
                        s.farm_secondary_crop = true;
                        s.farm_beds[2][3] = 0;
                        if farm_final_ready(
                            s.farm_light,
                            s.farm_water,
                            s.farm_temperature,
                            s.farm_growth,
                            s.farm_secondary_crop,
                        ) && s.farm_beds[0][3] >= 2
                        {
                            if let Some(index) = mission_index(s.mode) {
                                s.mission_stars[index] =
                                    s.mission_stars[index].max(s.mission_step + 1);
                            }
                            s.mission_done = true;
                            s.cheer = 1.4;
                            s.mission_feedback =
                                mission_question(s.mode, s.mission_step).success.into();
                        } else {
                            s.mission_feedback = "生菜床已播种；继续照顾番茄直到成熟。".into();
                        }
                    } else if farm_final_ready(
                        s.farm_light,
                        s.farm_water,
                        s.farm_temperature,
                        s.farm_growth,
                        s.farm_secondary_crop,
                    ) && s.farm_beds[0][3] >= 2
                    {
                        if let Some(index) = mission_index(s.mode) {
                            s.mission_stars[index] = s.mission_stars[index].max(s.mission_step + 1);
                        }
                        s.mission_done = true;
                        s.cheer = 1.4;
                        s.mission_feedback =
                            mission_question(s.mode, s.mission_step).success.into();
                    } else {
                        s.mission_feedback = "生菜已经播种；继续照顾番茄，达成成熟条件。".into();
                    }
                }
            }
            Action::MissionNext => {
                if s.mission_done {
                    let final_step = mission_final_step(s.mode);
                    if s.mission_step == final_step {
                        s.detective_clues = 0;
                        s.detective_board_placed = 0;
                        s.detective_links = [u8::MAX; 3];
                        s.detective_selected_clue = None;
                        s.farm_light = 0;
                        s.farm_water = 0;
                        s.farm_temperature = 0;
                        s.farm_growth = 0;
                        s.farm_secondary_crop = false;
                        s.farm_selected_bed = 0;
                        s.farm_beds = [[50, 20, 50, 0], [50, 20, 50, 0], [50, 20, 50, 0]];
                        s.mission_step = 0;
                    } else {
                        s.mission_step += 1;
                    }
                    s.mission_done = false;
                    s.mission_wrong = None;
                    s.fire_route_progress = 0;
                    s.mission_feedback.clear();
                }
            }
            Action::PianoKey(key) => {
                if s.mode == GameMode::MusicFactory {
                    s.piano.hit(key);
                }
            }
            Action::PianoReset => {
                if s.mode == GameMode::MusicFactory {
                    s.piano.reset();
                }
            }
            Action::PianoMode(mode) => {
                if s.mode == GameMode::MusicFactory {
                    s.piano.choose_mode(mode);
                    s.ui_dirty = true;
                }
            }
            Action::AssaultLeft => {
                if s.mode == GameMode::PixelAssault {
                    s.assault.move_player(-1., 0.35);
                }
            }
            Action::AssaultRight => {
                if s.mode == GameMode::PixelAssault {
                    s.assault.move_player(1., 0.35);
                }
            }
            Action::AssaultJump => {
                if s.mode == GameMode::PixelAssault {
                    s.assault.jump();
                }
            }
            Action::AssaultFire => {
                if s.mode == GameMode::PixelAssault {
                    s.assault.fire();
                }
            }
            Action::AssaultReset => {
                if s.mode == GameMode::PixelAssault {
                    s.assault.reset();
                }
            }
            Action::AssaultContinue => {
                if s.mode == GameMode::PixelAssault && s.assault.continue_from_checkpoint() {
                    s.ui_dirty = true;
                }
            }
            // Directional platform controls are processed from raw pointers in
            // `platform_touch_hold`, so holding through a UI redraw keeps
            // moving instead of being reduced to a one-frame tap.
            Action::PlatformLeft | Action::PlatformRight => {}
            Action::PlatformJump => {
                if s.mode == GameMode::MushroomRun {
                    s.platform.jump();
                }
            }
            Action::PlatformReset => {
                if s.mode == GameMode::MushroomRun {
                    s.platform.reset();
                }
            }
            Action::ArcadeSpin => s.arcade.spin(),
            Action::ArcadeStop(reel) => s.arcade.stop(reel),
            Action::ArcadeNewRound => s.arcade.new_round(),
            Action::SlotsSpin => s.slots.spin(),
            Action::SlotsLock(reel) => s.slots.toggle_lock(reel),
            Action::SlotsNewRound => s.slots.new_round(),
            Action::FortuneRoll => s.fortune.roll(),
            Action::FortuneBuy => s.fortune.choose(true),
            Action::FortuneSkip => s.fortune.choose(false),
            Action::FortuneCenter => s.fortune.recenter(),
            Action::FortuneReset => s.fortune = FortuneGame::new(),
            Action::FortuneSpeed => s.fortune.toggle_speed(),
            Action::FortuneAuto => s.fortune.toggle_auto(),
            Action::FortuneMapCycle => s.fortune.cycle_map(),
            Action::FortuneCardRemote => s.fortune.toggle_remote_picker(),
            Action::FortuneRemotePick(n) => s.fortune.use_remote_dice(n),
            Action::FortuneCardBarrier => s.fortune.use_barrier_card(),
            Action::FortuneCardTurn => s.fortune.use_turn_card(),
            Action::FortuneTravelGo => s.fortune.choose_travel(true),
            Action::FortuneTravelStay => s.fortune.choose_travel(false),
            Action::FortuneShopBuy(idx) => s.fortune.shop_buy(idx as usize),
            Action::FortuneChanceAck => s.fortune.ack_chance(),
            Action::TankRetry => s.tank.retry_level(),
            Action::TankReset => {
                if s.mode == GameMode::TankBattle {
                    s.tank.reset();
                }
            }
            Action::TankPause => {
                if s.mode == GameMode::TankBattle && !s.tank.failed {
                    s.tank.paused = !s.tank.paused;
                }
            }
            Action::SkyMove(dx) => {
                if s.mode == GameMode::SkyRaid {
                    s.sky.move_x(dx as f32 * 0.08);
                }
            }
            Action::SkyEmp => {
                if s.mode == GameMode::SkyRaid {
                    s.sky.trigger_emp();
                }
            }
            Action::SkyOverdrive => {
                if s.mode == GameMode::SkyRaid {
                    s.sky.trigger_overdrive();
                }
            }
            Action::SkyPause => {
                if s.mode == GameMode::SkyRaid && !s.sky.failed && s.sky.roguelike_choices.is_none() {
                    s.sky.paused = !s.sky.paused;
                }
            }
            Action::SkyPickUpgrade(idx) => {
                if s.mode == GameMode::SkyRaid {
                    s.sky.pick_upgrade(idx);
                }
            }
            Action::SkyRerollUpgrades => {
                if s.mode == GameMode::SkyRaid {
                    s.sky.reroll_upgrades();
                }
            }
            Action::SkyReset => {
                if s.mode == GameMode::SkyRaid {
                    s.sky.reset();
                }
            }
            Action::BubbleReset => {
                if s.mode == GameMode::BubbleIsland {
                    s.bubble.reset();
                }
            }
            Action::BomberMove(dx, dy) => {
                if s.mode == GameMode::BubbleBomber {
                    s.bomber.move_player(dx, dy);
                }
            }
            Action::BomberPlace => {
                if s.mode == GameMode::BubbleBomber {
                    s.bomber.place_bomb();
                }
            }
            Action::BomberReset => {
                if s.mode == GameMode::BubbleBomber {
                    s.bomber.reset();
                }
            }
            Action::BomberTogglePause => {
                if s.mode == GameMode::BubbleBomber && !s.bomber.failed && !s.bomber.won {
                    s.bomber.paused = !s.bomber.paused;
                }
            }
            Action::FruitReset => {
                if s.mode == GameMode::FruitNinja {
                    s.fruit.reset();
                }
            }
            Action::FruitPowerup(kind) => {
                if s.mode == GameMode::FruitNinja {
                    s.fruit.use_powerup(kind);
                    s.ui_dirty = true;
                }
            }
            Action::FishingReset => {
                if s.mode == GameMode::Fishing {
                    s.fishing.reset();
                }
            }
            Action::FishingAim(direction) => {
                if s.mode == GameMode::Fishing {
                    s.fishing.move_aim(direction);
                }
            }
            Action::FishingCast => {
                if s.mode == GameMode::Fishing {
                    s.fishing.cast_at_aim();
                }
            }
            Action::HoneyLaunch => {
                if s.mode == GameMode::HoneyHunt {
                    s.honey.launch();
                }
            }
            Action::HoneyAimLeft => {
                if s.mode == GameMode::HoneyHunt {
                    s.honey.adjust_angle(-0.18);
                }
            }
            Action::HoneyAimRight => {
                if s.mode == GameMode::HoneyHunt {
                    s.honey.adjust_angle(0.18);
                }
            }
            Action::HoneyReset => {
                if s.mode == GameMode::HoneyHunt {
                    s.honey.reset();
                }
            }
            Action::MoonShake => {
                if s.mode == GameMode::MoonFestival {
                    s.moon.shake();
                }
            }
            Action::MoonReset => {
                if s.mode == GameMode::MoonFestival {
                    s.moon.reset();
                }
            }
            Action::Courier(courier_action) => {
                if s.mode == GameMode::SpaceCourier {
                    s.courier.act(courier_action);
                    s.courier.persist();
                }
            }
            Action::MathPlace(delta) => {
                s.math.place(delta);
                s.world_dirty = true;
            }
            Action::MathCountObject(index) => {
                s.math.count_object(index);
                s.world_dirty = true;
            }
            Action::MathCheck => {
                let value = s.math.placed;
                s.math.answer(value);
                if s.math.solved {
                    s.cheer = 1.4;
                }
                s.world_dirty = true;
            }
            Action::MathLevels => s.math.choosing_level = true,
            Action::MathResume => s.math.choosing_level = false,
            Action::MathLevel(level) => {
                s.math.choose_level(level);
                s.world_dirty = true;
            }
            Action::MathAnswer(value) => {
                if !s.math.solved {
                    s.math.placed = value;
                    s.math.answer(value);
                    if s.math.solved {
                        s.cheer = 1.4;
                    }
                    s.world_dirty = true;
                }
            }
            Action::MathHint => s.math.hinted = true,
            Action::MathNext => {
                s.math.next();
                s.world_dirty = true;
            }
            Action::MagnetModes => {
                s.help_open = false;
                s.library_open = false;
                s.magnet_modes_open = true;
            }
            Action::MagnetModesClose => {
                s.magnet_modes_open = false;
                s.library_open = true;
            }
            Action::Library => {
                s.help_open = false;
                s.magnet_modes_open = false;
                s.reset_run();
                s.library_open = true;
                s.build = false;
                s.editor_open = false;
                s.message = "选择一个想玩的小游戏吧".into();
            }
            Action::LibraryReturn => {
                s.library_open = false;
                s.magnet_modes_open = false;
                // Opening the library stops the runner and clears build mode.
                // Returning to a building game must restore editable input.
                if matches!(
                    s.mode,
                    GameMode::Island
                        | GameMode::CloudBridge
                        | GameMode::FreeBuild
                        | GameMode::CrystalGarden
                ) {
                    s.build = true;
                }
            }
            Action::SelectGame(mode) => launch_game(&mut s, mode),
            Action::BallLeft => {
                if s.mode == GameMode::Ball2048 && move_ball_lane(&mut s.ball, -1) {
                    s.message = "向左换道。".into();
                }
            }
            Action::BallRight => {
                if s.mode == GameMode::Ball2048 && move_ball_lane(&mut s.ball, 1) {
                    s.message = "向右换道。".into();
                }
            }
            Action::BallStart => {
                if s.mode == GameMode::Ball2048 {
                    if s.ball.failed || s.ball.finished {
                        s.ball.reset();
                    }
                    s.ball.running = !s.ball.running;
                    s.message = if s.ball.running {
                        "球开始滚动！优先找相同数字，前四关没有陷阱。".into()
                    } else {
                        "已暂停，准备好后继续。".into()
                    };
                }
            }
            Action::BallReset => {
                if s.mode == GameMode::Ball2048 {
                    s.ball.reset();
                    s.message = "新的 2 球已经准备好。".into();
                }
            }
            Action::BreakoutLaunch => {
                if s.mode == GameMode::Breakout {
                    s.breakout.launch();
                }
            }
            Action::BreakoutToggle => {
                if s.mode == GameMode::Breakout {
                    if s.breakout.ready {
                        s.breakout.launch();
                    } else if !s.breakout.over && !s.breakout.won {
                        s.breakout.paused = !s.breakout.paused;
                    }
                }
            }
            Action::BreakoutReset => {
                if s.mode == GameMode::Breakout {
                    s.breakout.reset();
                }
            }
            Action::BreakoutNudge(direction) => {
                if s.mode == GameMode::Breakout {
                    let target = s.breakout.paddle_x + f32::from(direction.signum()) * 120.;
                    s.breakout.move_paddle(target);
                }
            }
            Action::ElementObserve => {
                if s.mode == GameMode::ElementLab {
                    s.elements.observing = !s.elements.observing;
                }
            }
            Action::ElementPick(number) => {
                if s.mode == GameMode::ElementLab {
                    s.elements.pick(number);
                }
            }
            Action::ElementNext => {
                if s.mode == GameMode::ElementLab {
                    s.elements.next();
                }
            }
            Action::ElementReset => {
                if s.mode == GameMode::ElementLab {
                    s.elements.reset();
                }
            }
            Action::TetrisLeft => {
                if s.mode == GameMode::Tetris {
                    s.tetris.move_by(-1, 0);
                }
            }
            Action::TetrisRight => {
                if s.mode == GameMode::Tetris {
                    s.tetris.move_by(1, 0);
                }
            }
            Action::TetrisRotate => {
                if s.mode == GameMode::Tetris {
                    s.tetris.rotate();
                }
            }
            Action::TetrisDown => {
                if s.mode == GameMode::Tetris {
                    s.tetris.soft_drop();
                }
            }
            Action::TetrisDrop => {
                if s.mode == GameMode::Tetris {
                    s.tetris.hard_drop();
                }
            }
            Action::TetrisReset => {
                if s.mode == GameMode::Tetris {
                    s.tetris.reset();
                }
            }
            Action::TetrisMode => {
                if s.mode == GameMode::Tetris {
                    s.tetris.toggle_mode();
                }
            }
            Action::SnakeMove(dx, dy) => {
                if s.mode == GameMode::Snake && s.snake.turn(dx, dy) {
                    s.ui_dirty = true;
                }
            }
            Action::SnakeReset => {
                if s.mode == GameMode::Snake {
                    s.snake.reset();
                }
            }
            Action::SnakeToggle => {
                if s.mode == GameMode::Snake {
                    s.snake.toggle();
                }
            }
            Action::MineReveal(cell) => {
                if s.mode == GameMode::Minesweeper {
                    s.minesweeper.reveal(cell);
                }
            }
            Action::MineDifficulty(difficulty) => {
                if s.mode == GameMode::Minesweeper {
                    s.minesweeper.set_difficulty(difficulty);
                }
            }
            Action::MineToggleFlag => {
                if s.mode == GameMode::Minesweeper {
                    s.minesweeper.flag_mode = !s.minesweeper.flag_mode;
                }
            }
            Action::MineReset => {
                if s.mode == GameMode::Minesweeper {
                    s.minesweeper.reset();
                }
            }
            Action::ClassicMove(dx, dy) => {
                if s.mode == GameMode::Classic2048 {
                    s.classic_2048.move_board(dx, dy);
                }
            }
            Action::ClassicUndo => {
                if s.mode == GameMode::Classic2048 {
                    s.classic_2048.undo();
                }
            }
            Action::ClassicReset => {
                if s.mode == GameMode::Classic2048 {
                    s.classic_2048.reset();
                }
            }
            Action::KlotskiSelect(index) => {
                if s.mode == GameMode::Klotski {
                    s.klotski.selected = index;
                }
            }
            Action::KlotskiMove(dx, dy) => {
                if s.mode == GameMode::Klotski && s.klotski.move_selected(dx, dy) {
                    s.ui_dirty = true;
                }
            }
            Action::KlotskiReset => {
                if s.mode == GameMode::Klotski {
                    s.klotski.reset();
                }
            }
            Action::KlotskiUndo => {
                if s.mode == GameMode::Klotski {
                    s.klotski.undo();
                }
            }
            Action::KlotskiVariant(variant) => {
                if s.mode == GameMode::Klotski {
                    s.klotski.choose_variant(variant);
                    s.ui_dirty = true;
                }
            }
            Action::SokobanMove(dx, dy) => {
                if s.mode == GameMode::Sokoban && s.sokoban.move_player(dx, dy) {
                    s.ui_dirty = true;
                }
            }
            Action::SokobanReset => {
                if s.mode == GameMode::Sokoban {
                    s.sokoban.reset();
                }
            }
            Action::SokobanUndo => {
                if s.mode == GameMode::Sokoban {
                    s.sokoban.undo();
                }
            }
            Action::SokobanChoose => {
                if s.mode == GameMode::Sokoban {
                    s.sokoban.choosing = !s.sokoban.choosing;
                }
            }
            Action::SokobanLevel(level) => {
                if s.mode == GameMode::Sokoban {
                    s.sokoban.select_level(level);
                }
            }
            Action::SokobanNext => {
                if s.mode == GameMode::Sokoban {
                    s.sokoban.next();
                }
            }
            Action::SudokuSelect(index) => {
                if s.mode == GameMode::Sudoku {
                    s.sudoku.select(index);
                }
            }
            Action::SudokuDigit(value) => {
                if s.mode == GameMode::Sudoku {
                    s.sudoku.set_selected(value);
                }
            }
            Action::SudokuClear => {
                if s.mode == GameMode::Sudoku {
                    s.sudoku.clear_selected();
                }
            }
            Action::SudokuHint => {
                if s.mode == GameMode::Sudoku {
                    s.sudoku.hint();
                }
            }
            Action::SudokuToggleNotes => {
                if s.mode == GameMode::Sudoku && !s.sudoku.won {
                    s.sudoku.note_mode = !s.sudoku.note_mode;
                }
            }
            Action::SudokuReset => {
                if s.mode == GameMode::Sudoku {
                    s.sudoku.reset();
                }
            }
            Action::SudokuSize(size) => {
                if s.mode == GameMode::Sudoku {
                    s.sudoku.set_size(size);
                }
            }
            Action::SudokuDifficulty(difficulty) => {
                if s.mode == GameMode::Sudoku {
                    s.sudoku.set_difficulty(difficulty);
                }
            }
            Action::SudokuNew => {
                if s.mode == GameMode::Sudoku {
                    s.sudoku.new_puzzle();
                }
            }
            Action::MagicSquareSelect(index) => {
                if s.mode == GameMode::MagicSquare {
                    s.magic_square.select(index);
                }
            }
            Action::MagicSquareDigit(digit) => {
                if s.mode == GameMode::MagicSquare {
                    s.magic_square.enter_digit(digit);
                }
            }
            Action::MagicSquareClear => {
                if s.mode == GameMode::MagicSquare {
                    s.magic_square.clear_selected();
                }
            }
            Action::MagicSquareHint => {
                if s.mode == GameMode::MagicSquare {
                    s.magic_square.hint();
                }
            }
            Action::MagicSquareNotes => {
                if s.mode == GameMode::MagicSquare {
                    s.magic_square.toggle_notes();
                }
            }
            Action::MagicSquareCheck => {
                if s.mode == GameMode::MagicSquare {
                    s.magic_square.check();
                }
            }
            Action::MagicSquareNew => {
                if s.mode == GameMode::MagicSquare {
                    s.magic_square.new_puzzle();
                }
            }
            Action::MagicSquareReset => {
                if s.mode == GameMode::MagicSquare {
                    s.magic_square.reset();
                }
            }
            Action::TwentyFourSelectPuzzle(idx) => {
                if s.mode == GameMode::TwentyFour {
                    s.twenty_four.select_puzzle(idx);
                }
            }
            Action::TwentyFourCard(idx) => {
                if s.mode == GameMode::TwentyFour {
                    s.twenty_four.tap_card(idx);
                }
            }
            Action::TwentyFourOp(op) => {
                if s.mode == GameMode::TwentyFour {
                    s.twenty_four.tap_op(op);
                }
            }
            Action::TwentyFourParen(open) => {
                if s.mode == GameMode::TwentyFour {
                    s.twenty_four.tap_paren(open);
                }
            }
            Action::TwentyFourBackspace => {
                if s.mode == GameMode::TwentyFour {
                    s.twenty_four.backspace();
                }
            }
            Action::TwentyFourClear => {
                if s.mode == GameMode::TwentyFour {
                    s.twenty_four.clear();
                }
            }
            Action::TwentyFourHint => {
                if s.mode == GameMode::TwentyFour {
                    s.twenty_four.hint();
                }
            }
            Action::TwentyFourNext => {
                if s.mode == GameMode::TwentyFour {
                    s.twenty_four.next_or_new_round();
                }
            }
            Action::TwentyFourNewRound => {
                if s.mode == GameMode::TwentyFour {
                    s.twenty_four.new_round();
                }
            }
            Action::TangramSelectPiece(idx) => {
                if s.mode == GameMode::Tangram {
                    s.tangram.select_or_spawn_piece(idx);
                }
            }
            Action::TangramRotate(delta) => {
                if s.mode == GameMode::Tangram {
                    s.tangram.rotate_selected(delta);
                }
            }
            Action::TangramFlip => {
                if s.mode == GameMode::Tangram {
                    s.tangram.flip_selected();
                }
            }
            Action::TangramHint => {
                if s.mode == GameMode::Tangram {
                    s.tangram.hint_one();
                }
            }
            Action::TangramReset => {
                if s.mode == GameMode::Tangram {
                    s.tangram.reset_level();
                }
            }
            Action::TangramNext => {
                if s.mode == GameMode::Tangram {
                    s.tangram.next_level();
                }
            }
            Action::TangramToggleAssist => {
                if s.mode == GameMode::Tangram {
                    s.tangram.toggle_assist();
                }
            }
            Action::TangramJumpTier => {
                if s.mode == GameMode::Tangram {
                    s.tangram.jump_tier();
                }
            }
            Action::LightRotate(index) => {
                if s.mode == GameMode::LightPath {
                    s.light_path.rotate(index);
                }
            }
            Action::LightReset => {
                if s.mode == GameMode::LightPath {
                    s.light_path.reset();
                }
            }
            Action::LightNext => {
                if s.mode == GameMode::LightPath {
                    s.light_path.next_level();
                }
            }
            Action::GardenSelect(index) => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.select(index);
                }
            }
            Action::GardenStart => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.start();
                }
            }
            Action::GardenPause => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.toggle_pause();
                }
            }
            Action::GardenReset => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.reset();
                }
            }
            Action::GardenNext => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.next_stage();
                }
            }
            Action::GardenShovel => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.toggle_shovel();
                }
            }
            Action::GardenCollectAll => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.collect_all();
                }
            }
            Action::GardenToggleSpeed => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.toggle_speed();
                }
            }
            Action::GardenTogglePlantFood => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.toggle_plant_food();
                }
            }
            Action::GardenOpenChapters => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.open_chapters();
                }
            }
            Action::GardenOpenLoadout => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.open_loadout();
                }
            }
            Action::GardenSelectChapter(ch) => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.select_chapter(ch);
                }
            }
            Action::GardenSelectStage(st) => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.select_stage(st);
                }
            }
            Action::GardenStartEndless => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.start_endless();
                }
            }
            Action::GardenToggleDeck(idx) => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.toggle_deck_plant(idx);
                }
            }
            Action::GardenRecommendDeck => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.apply_recommended_deck();
                }
            }
            Action::GardenCloseOverlay => {
                if s.mode == GameMode::GardenDefense {
                    s.garden.close_overlay();
                }
            }
            Action::RabbitMove(_) => {}
            Action::RabbitJump => {
                if s.mode == GameMode::RabbitHome {
                    s.rabbit_home.jump();
                }
            }
            Action::RabbitRoll => {
                if s.mode == GameMode::RabbitHome {
                    s.rabbit_home.roll();
                }
            }
            Action::RabbitTogglePause => {
                if s.mode == GameMode::RabbitHome {
                    s.rabbit_home.toggle_pause();
                    s.ui_dirty = true;
                }
            }
            Action::RabbitNext => {
                if s.mode == GameMode::RabbitHome {
                    s.rabbit_home.next();
                    s.world_dirty = true;
                }
            }
            Action::Material(m) => {
                s.reset_run();
                s.material = m;
                s.erase = false;
                s.build = true;
                s.message = if s.mode == GameMode::CrystalGarden {
                    let label = match m {
                        Material::Wood => "客桌和座椅",
                        Material::Stone => "厨房台面",
                        Material::Glass => "玻璃隔断",
                        Material::Brick => "取餐柜台",
                        Material::Grass => "盆栽装饰",
                        _ => "餐厅摆件",
                    };
                    format!("已选{label}：点击地面摆放；给入口、客桌和厨房留出通路。")
                } else {
                    format!(
                        "已选择{}：点顶面向上搭，点侧面横着搭，下面可以留空。",
                        m.label()
                    )
                };
            }
            Action::Erase => {
                s.reset_run();
                s.erase = !s.erase;
                s.build = true;
                s.message = if s.erase {
                    "拆除模式：点击要拿走的方块。可以撤销。".into()
                } else {
                    format!("已回到搭建模式，当前材料：{}。", s.material.label())
                };
            }
            Action::ToggleEditor => s.editor_open = !s.editor_open,
            Action::Build => {
                s.reset_run();
                s.build = true;
                s.erase = false;
                s.message = if s.mode == GameMode::CrystalGarden {
                    "选择桌椅、厨房台面或隔断，在平面上布置并保持通道畅通。"
                } else {
                    "点击放方块，上下拖动俯仰，左右拖动旋转，双指缩放。"
                }
                .into();
            }
            Action::RestaurantCheck => {
                if s.mode == GameMode::CrystalGarden {
                    let (blocks, kinds) = s.work.creative_progress();
                    let (route_ok, route_note) = restaurant_route_status(&s.work);
                    s.message = if blocks >= 6 && kinds >= 2 && route_ok {
                        let restaurant_work = s.work.clone();
                        if s.restaurant_service.start(&restaurant_work) {
                            "餐厅开门营业！客人们正顺着通道进店享用美食！".into()
                        } else {
                            "入口到厨房的通道暂时不通，请调整家具后再试营业。".into()
                        }
                    } else if !route_ok {
                        route_note
                    } else {
                        format!(
                            "{route_note}；再布置 {} 件家具、补齐 {} 种家具后即可开门营业。",
                            6usize.saturating_sub(blocks),
                            2usize.saturating_sub(kinds)
                        )
                    };
                }
            }
            Action::RestaurantTile(x, z) => {
                if s.mode == GameMode::CrystalGarden {
                    if (x, z) == (-5, 0) || (x, z) == (5, 0) {
                        s.message = "入口和厨房要保持空位，客人和员工才能通行。".into();
                    } else {
                        if s.restaurant_service.open {
                            s.restaurant_service.open = false;
                        }
                        let before = s.work.world.clone();
                        let material = s.material;
                        let erase = s.erase;
                        match s.work.world.edit([x, 1, z], material, erase) {
                            Ok(()) => {
                                if s.undo.len() >= 40 {
                                    s.undo.remove(0);
                                }
                                s.undo.push(before);
                                s.message = (if erase {
                                    "家具已移走，可以继续调整动线。"
                                } else {
                                    "家具已放好，留出入口到厨房的通路。"
                                })
                                .into();
                                s.persist();
                                s.world_dirty = true;
                            }
                            Err(error) => s.message = error.into(),
                        }
                    }
                    s.ui_dirty = true;
                }
            }
            Action::RestaurantReset => {
                if s.mode == GameMode::CrystalGarden {
                    let before = s.work.world.clone();
                    s.undo.push(before);
                    s.work = restaurant_starter();
                    s.restaurant_service = storybook::RestaurantService::default();
                    s.world_dirty = true;
                    s.build = true;
                    s.erase = false;
                    s.message = "餐厅已重置，可以点撤销恢复。".into();
                }
            }
            Action::BuilderTest => {
                s.reset_run();
                if let Some(path) = s.work.world.path_to_goal() {
                    let mut facing = s.work.world.facing;
                    let mut route = Vec::new();
                    for pair in path.windows(2) {
                        let delta = [pair[1][0] - pair[0][0], pair[1][1] - pair[0][1]];
                        let target = match delta {
                            [1, 0] => 0,
                            [0, 1] => 1,
                            [-1, 0] => 2,
                            [0, -1] => 3,
                            _ => continue,
                        };
                        match (target + 4 - facing) % 4 {
                            1 => {
                                route.push(Instruction::Right);
                                facing = (facing + 1) % 4;
                            }
                            2 => {
                                route.extend([Instruction::Right, Instruction::Right]);
                                facing = (facing + 2) % 4;
                            }
                            3 => {
                                route.push(Instruction::Left);
                                facing = (facing + 3) % 4;
                            }
                            _ => {}
                        }
                        route.push(Instruction::Forward);
                    }
                    s.work.program = route;
                    s.work.repeat = 1;
                    s.work.finish_forward = false;
                    s.editor_open = false;
                    s.build = false;
                    s.runner = Some(Runner::new(&s.work));
                    s.runner.as_mut().unwrap().running = true;
                    s.clock = 0.65;
                    s.message = "路线已找到！机器人正在测试你搭的桥。".into();
                } else {
                    s.build = true;
                    let progress = s.work.world.bridge_progress();
                    s.message = if s.work.level == 3 {
                        format!("桥还没接通两岸：当前铺好 {progress} / 5 格，继续搭建后再测试。")
                    } else {
                        "路线还没连通。用磁力积木接起缺口，再来测试路线。".into()
                    };
                }
            }
            Action::Code => {
                if s.mode == GameMode::FreeBuild {
                    s.build = true;
                    s.message = "自由工坊只管搭建：选材料后轻点方块，就能继续创作。".into();
                } else {
                    s.editor_open = true;
                    s.build = false;
                    s.message = game::LEVEL_HINTS[s.work.level].into();
                }
            }
            Action::Run => {
                s.editor_open = false;
                s.build = false;
                if s.runner.as_ref().is_some_and(|r| r.running) {
                    s.runner.as_mut().unwrap().running = false;
                    s.message = "已暂停，可以点「单步」观察下一步。".into();
                } else if s.work.program.is_empty() {
                    s.message = "先添加一张指令卡片吧".into();
                } else if s
                    .runner
                    .as_ref()
                    .is_some_and(|r| r.faulted || r.pc >= r.ops.len() || s.level_complete())
                {
                    s.message = "这次运行已结束。点「复位」后再试一次。".into();
                } else {
                    if s.runner.is_none() {
                        s.runner = Some(Runner::new(&s.work));
                    }
                    s.runner.as_mut().unwrap().running = true;
                    s.clock = 0.65;
                }
            }
            Action::Step => {
                s.build = false;
                if let Some(r) = &mut s.runner {
                    r.running = false;
                }
                s.step();
            }
            Action::Finish => {
                s.edit_program();
                s.work.finish_forward = !s.work.finish_forward;
            }
            Action::Reset => {
                if s.mode == GameMode::Island && s.build {
                    s.reset_run();
                    let before = s.work.world.clone();
                    let original = game::level(s.work.level);
                    if before != original {
                        if s.undo.len() >= 40 {
                            s.undo.remove(0);
                        }
                        s.undo.push(before);
                        s.work.world = original;
                        s.world_dirty = true;
                        s.persist();
                        s.message = "小岛已恢复到关卡初始状态，可用「撤销」找回刚才的搭建。".into();
                    } else {
                        s.message = "小岛已经是初始状态了。".into();
                    }
                } else {
                    s.reset_run();
                    s.message = "机器人已回到测试前的位置，可以继续搭建。".into();
                }
                if matches!(s.mode, GameMode::Island | GameMode::CloudBridge) {
                    s.build = true;
                }
            }
            Action::Add(op) => {
                s.edit_program();
                let limit = 16;
                if s.work.program.len() < limit {
                    s.work.program.push(op);
                } else {
                    s.message = format!("最多放 {limit} 张卡片，试试用重复减少指令。");
                }
            }
            Action::Remove(i) => {
                s.edit_program();
                if i < s.work.program.len() {
                    s.work.program.remove(i);
                }
            }
            Action::Clear => {
                s.edit_program();
                s.work.program.clear();
                s.message = "从下面选一张指令卡片开始吧。".into();
            }
            Action::GuideRoute => {
                s.edit_program();
                s.editor_open = true;
                s.build = false;
                s.message = if s.work.load_guide_route() {
                    "示范路线已放好：先点「单步」看每一步，再改成自己的方案。".into()
                } else {
                    "这一关是自由建造，没有固定路线。试试用 3 种材料搭 10 块。".into()
                };
            }
            Action::Repeat => {
                s.edit_program();
                s.work.repeat = s.work.repeat % 8 + 1;
            }
            Action::RepeatDelta(delta) => {
                s.edit_program();
                s.work.repeat = (s.work.repeat as i32 + delta as i32).clamp(1, 8) as usize;
            }
            Action::BuilderLevel(level) => {
                if s.mode == GameMode::Island && level < 6 {
                    s.reset_run();
                    s.work.choose_level(level);
                    s.build = true;
                    s.island_3d_view = false;
                    s.undo.clear();
                    s.world_dirty = true;
                    s.message = game::LEVEL_HINTS[level].into();
                }
            }
            Action::Save => {
                s.message = if matches!(s.mode, GameMode::Island | GameMode::FreeBuild) {
                    "已保存到这台设备，下次打开可以继续。".into()
                } else {
                    "小游戏随时可以重玩，小岛作品仍保存在原来的档案里。".into()
                };
            }
            Action::Profile(i) => {
                s.persist();
                let return_to_free_build = s.mode == GameMode::FreeBuild;
                if s.mode != GameMode::Island && !return_to_free_build {
                    select_game(&mut s, GameMode::Island);
                }
                s.save.active = i;
                if return_to_free_build {
                    select_game(&mut s, GameMode::FreeBuild);
                    s.message = format!(
                        "欢迎回来，{}！继续搭你的自由作品吧。",
                        if i == 0 { "小芽" } else { "小树" }
                    );
                } else {
                    s.work = s.save.profiles[&i].clone();
                    s.island_3d_view = false;
                    s.runner = None;
                    s.undo.clear();
                    s.world_dirty = true;
                    s.message = format!(
                        "欢迎回来，{}！{}",
                        if i == 0 { "小芽" } else { "小树" },
                        game::LEVEL_HINTS[s.work.level]
                    );
                }
            }
            Action::Next | Action::Previous => {
                if s.mode != GameMode::Island && s.mode != GameMode::CloudBridge {
                    s.message = "水晶花园可以自由搭建，先试试材料盒吧。".into();
                    s.ui_dirty = true;
                    break;
                }
                if s.mode == GameMode::CloudBridge {
                    if matches!(action, Action::Next)
                        && s.work.level < 5
                        && !s.cloud_bridge_campaign.completed.contains(&s.work.level)
                    {
                        s.message = "先完成本关目标，下一座岛就会解锁。".into();
                        s.ui_dirty = true;
                        break;
                    }
                    if s.work.level == 5
                        && matches!(action, Action::Next)
                        && !s.cloud_bridge_campaign.completed.contains(&5)
                    {
                        s.message = "先完成自由搭建挑战，再从第一座岛重新冒险。".into();
                        s.ui_dirty = true;
                        break;
                    }
                }
                s.reset_run();
                let index = if matches!(action, Action::Next) {
                    (s.work.level + 1) % 6
                } else {
                    (s.work.level + 5) % 6
                };
                if s.mode == GameMode::CloudBridge && index > s.cloud_bridge_campaign.unlocked {
                    s.message = "这座岛还没解锁，先完成前一关吧。".into();
                    s.ui_dirty = true;
                    break;
                }
                s.work.choose_level(index);
                if s.mode == GameMode::CloudBridge {
                    s.work.completed = s.cloud_bridge_campaign.completed.clone();
                    s.work.stars = s.cloud_bridge_campaign.stars;
                    s.build = index == 5;
                }
                if s.mode == GameMode::Island {
                    s.island_3d_view = false;
                    s.yaw = 0.68;
                    s.pitch = 0.762;
                    s.zoom = 16.;
                }
                s.build = true;
                s.undo.clear();
                s.world_dirty = true;
                s.message = game::LEVEL_HINTS[index].into();
            }
            Action::CloudLevel(index) => {
                if s.mode == GameMode::CloudBridge {
                    if index > 5 || index > s.cloud_bridge_campaign.unlocked {
                        s.message = "这座岛还没解锁，先完成当前目标吧。".into();
                    } else {
                        s.reset_run();
                        s.work.choose_level(index);
                        s.work.completed = s.cloud_bridge_campaign.completed.clone();
                        s.work.stars = s.cloud_bridge_campaign.stars;
                        s.build = index == 5;
                        s.undo.clear();
                        s.message = if index == 5 {
                            "终章挑战：搭建至少 10 块积木，并使用 3 种材料。".into()
                        } else {
                            game::LEVEL_HINTS[index].into()
                        };
                        s.world_dirty = true;
                    }
                }
            }
            Action::Undo => {
                s.reset_run();
                if let Some(w) = s.undo.pop() {
                    s.work.world = w;
                    s.world_dirty = true;
                    s.message = "已撤销上一次搭建。".into();
                } else {
                    s.message = "还没有需要撤销的搭建。".into();
                }
            }
            Action::ClearFreeBuild => {
                if s.mode == GameMode::FreeBuild {
                    let empty = game::free_build_world();
                    if s.work.world != empty {
                        if s.undo.len() >= 40 {
                            s.undo.remove(0);
                        }
                        let previous = s.work.world.clone();
                        s.undo.push(previous);
                        s.work.world = empty;
                        s.island_3d_view = true;
                        s.yaw = 0.68;
                        s.pitch = 0.762;
                        s.zoom = 19.;
                        s.world_dirty = true;
                        s.persist();
                        s.message = "作品已清空，可点撤销找回。".into();
                    } else {
                        s.message = "现在就是空白小岛。".into();
                    }
                }
            }
            Action::FreeBuildDemo => {
                if s.mode == GameMode::FreeBuild {
                    if s.undo.len() >= 40 {
                        s.undo.remove(0);
                    }
                    let before = s.work.world.clone();
                    s.undo.push(before);
                    let scene = s.free_build_demo % 3;
                    s.work.world = game::free_build_demo_world(scene);
                    s.free_build_demo = (scene + 1) % 3;
                    s.island_3d_view = true;
                    s.build = true;
                    s.erase = false;
                    s.world_dirty = true;
                    s.persist();
                    s.message = [
                        "已载入小屋示范，可拆改并继续搭建。",
                        "已载入桥梁示范，可替换材料或扩展道路。",
                        "已载入街区示范，可移动商铺并扩建广场。",
                    ][scene]
                        .into();
                }
            }
            Action::ResetView => {
                s.yaw = 0.68;
                s.pitch = 0.762;
                s.zoom = if s.mode == GameMode::FreeBuild {
                    19.
                } else {
                    16.
                };
                s.message = "视角已回正，可以继续搭建。".into();
            }
            Action::ToggleIslandView => {
                if s.mode == GameMode::FreeBuild {
                    // The workshop keeps its real-block 3D canvas so taps stay
                    // aligned; there is no painted backdrop to return to.
                    s.message = "自由搭建始终使用可旋转的立体画布。".into();
                } else {
                    let base_intact = island_base_intact(&s.work);
                    if s.island_3d_view && !base_intact {
                        s.message = "地形已修改，继续使用可旋转的立体视角。".into();
                    } else {
                        s.island_3d_view = !s.island_3d_view;
                        s.yaw = 0.68;
                        s.pitch = 0.762;
                        s.zoom = 16.;
                        s.world_dirty = true;
                        s.message = if s.island_3d_view {
                            "已切换到可旋转的立体搭建视角。".into()
                        } else {
                            "已回到插画场景视角。".into()
                        };
                    }
                }
            }
            Action::ToggleIslandMenu => s.island_menu_open = !s.island_menu_open,
            Action::Rotate => {
                if s.mode == GameMode::FreeBuild {
                    s.island_3d_view = true;
                    s.world_dirty = true;
                }
                s.yaw += std::f32::consts::FRAC_PI_2;
            }
            Action::ZoomIn => s.zoom = (s.zoom - 1.5).max(zoom_bounds(&s).0),
            Action::ZoomOut => s.zoom = (s.zoom + 1.5).min(zoom_bounds(&s).1),
            Action::FreeBuildV2(a) => {
                if s.freebuild_v2.apply(a) {
                    s.freebuild_v2.persist();
                }
            }
            Action::MagCube(a) => {
                magcube_ui::apply_magcube_action(&mut s, a);
            }
            Action::Bnb(a) => {
                bnb_ui::apply_bnb_action(&mut s, a);
            }
            Action::Gatefront(a) => {
                gatefront_ui::apply_gatefront_action(&mut s, a);
            }
            Action::PolyBridge(a) => {
                poly_bridge_ui::apply_poly_bridge_action(&mut s, a);
            }
            Action::BadPiggies(a) => {
                bad_piggies_ui::apply_bad_piggies_action(&mut s, a);
            }
            Action::Townscaper(a) => {
                townscaper_ui::apply_townscaper_action(&mut s, a);
            }
            Action::WorldOfGoo(a) => {
                world_of_goo_ui::apply_world_of_goo_action(&mut s, a);
            }
            Action::MechaSurvivor(a) => {
                mecha_survivor_ui::apply_mecha_survivor_action(&mut s, a);
            }
            Action::MathOdyssey(a) => {
                math_odyssey_ui::apply_math_odyssey_action(&mut s, a);
            }
            Action::AngryBirds(a) => {
                angry_birds_ui::apply_angry_birds_action(&mut s, a);
            }
            Action::CarrotDefense(a) => {
                carrot_defense_ui::apply_carrot_defense_action(&mut s, a);
            }
            Action::Contra(a) => {
                contra_ui::apply_contra_action(&mut s, a);
            }
            Action::ToggleFreeBuildTop => {
                if s.mode == GameMode::FreeBuild {
                    s.freebuild_v2.apply(freebuild_v2::FbAction::ToggleTopView);
                    if s.pitch > 1.2 {
                        s.pitch = 0.762;
                        s.zoom = 19.;
                        s.message = "回到搭建视角，继续创作。".into();
                    } else {
                        s.pitch = 1.32;
                        s.zoom = 17.;
                        s.message = "俯瞰蓝图：整座作品尽收眼底，再点一次回到搭建。".into();
                    }
                }
            }
        }
        s.ui_dirty = true;
        s.persist();
        s.persist_sidecars();
        if s.mode == GameMode::Tetris {
            s.persist_tetris();
        }
        if s.mode == GameMode::ElementLab {
            s.persist_elements();
        }
        if s.mode == GameMode::Sudoku {
            s.persist_sudoku();
        }
        if s.mode == GameMode::MagicSquare {
            s.persist_magic_square();
        }
        break;
    }
}
fn sync_tangram_images(mut s: ResMut<Session>, mut images: ResMut<Assets<Image>>) {
    if s.tangram_board_img == Handle::default() {
        s.tangram_board_img = images.add(tangram::render_board_image(&s.tangram));
        for i in 0..7 {
            s.tangram_piece_imgs[i] = images.add(tangram::render_piece_icon_image(
                i,
                128,
                s.tangram.pieces[i].on_board,
                s.tangram.selected == Some(i),
            ));
        }
        s.tangram.render_dirty = false;
        s.ui_dirty = true;
        return;
    }
    if !s.tangram.render_dirty && !s.tangram.tray_dirty {
        return;
    }
    if s.tangram.render_dirty {
        s.tangram.render_dirty = false;
        if let Some(img) = images.get_mut(&s.tangram_board_img) {
            *img = tangram::render_board_image(&s.tangram);
        }
    }
    if s.tangram.tray_dirty {
        s.tangram.tray_dirty = false;
        for i in 0..7 {
            if let Some(img) = images.get_mut(&s.tangram_piece_imgs[i]) {
                *img = tangram::render_piece_icon_image(
                    i,
                    128,
                    s.tangram.pieces[i].on_board,
                    s.tangram.selected == Some(i),
                );
            }
        }
    }
}

#[derive(Default)]
struct TangramDragState {
    piece: Option<usize>,
    offset: Vec2,
}

fn tangram_drag_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    boards: Query<(&ComputedNode, &GlobalTransform), With<warm_puzzle_ui::TangramBoard>>,
    mut drag: Local<TangramDragState>,
    mut s: ResMut<Session>,
) {
    if s.help_open || s.library_open || s.mode != GameMode::Tangram {
        drag.piece = None;
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((node, transform)) = boards.single() else {
        return;
    };
    let rect = Rect::from_center_size(transform.translation().truncate(), node.size());
    let active = mouse.pressed(MouseButton::Left) || touches.iter().next().is_some();
    let point = touches
        .iter()
        .next()
        .map(|t| t.position())
        .or_else(|| window.cursor_position());
    let began = mouse.just_pressed(MouseButton::Left) || touches.iter_just_pressed().next().is_some();

    if began {
        drag.piece = None;
        if let Some(pt) = point {
            let physical = pt * window.scale_factor();
            if rect.contains(physical) {
                let uv = (physical - rect.min) / rect.size();
                let (wx, wy) = tangram::board_uv_to_world(uv.x, uv.y);
                if let Some(idx) = s.tangram.pick_board_piece(wx, wy) {
                    s.tangram.selected = Some(idx);
                    s.tangram.render_dirty = true;
                    drag.piece = Some(idx);
                    drag.offset = Vec2::new(
                        wx - s.tangram.pieces[idx].pose.x,
                        wy - s.tangram.pieces[idx].pose.y,
                    );
                }
            }
        }
    } else if active {
        if let (Some(idx), Some(pt)) = (drag.piece, point) {
            let physical = pt * window.scale_factor();
            let uv = ((physical - rect.min) / rect.size()).clamp(Vec2::ZERO, Vec2::ONE);
            let (wx, wy) = tangram::board_uv_to_world(uv.x, uv.y);
            s.tangram.move_piece(idx, wx - drag.offset.x, wy - drag.offset.y);
        }
    } else if let Some(idx) = drag.piece.take() {
        s.tangram.release_piece(idx);
        s.ui_dirty = true;
    }
}

fn world_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut wheels: EventReader<MouseWheel>,
    mut g: ResMut<Gesture>,
    mut s: ResMut<Session>,
    scale: Res<UiScale>,
    blockers: Query<(&ComputedNode, &GlobalTransform), Or<(With<WorldInputBlocker>, With<Button>)>>,
) {
    if builder_mode(&s) || magcube_ui::is_magcube_mode(s.mode) {
        *g = Gesture::default();
        wheels.clear();
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    if !matches!(
        s.mode,
        GameMode::Island | GameMode::CloudBridge | GameMode::CrystalGarden | GameMode::FreeBuild
    ) || s.library_open
    {
        *g = Gesture::default();
        wheels.clear();
        return;
    }
    let blocked = |p: Vec2| {
        let physical = p * window.scale_factor();
        blockers.iter().any(|(node, transform)| {
            Rect::from_center_size(transform.translation().truncate(), node.size())
                .contains(physical)
        })
    };
    if g.touch
        .is_some_and(|id| touches.iter_just_canceled().any(|t| t.id() == id))
    {
        *g = Gesture::default();
        return;
    }
    let ts: Vec<_> = touches.iter().collect();
    let position = ts
        .first()
        .map(|t| t.position())
        .or_else(|| window.cursor_position());
    let illustrated_builder = builder_illustrated(&s);
    let (builder_scale, builder_origin) = builder_canvas(window.width(), window.height());
    let builder_rect = Rect::from_corners(
        builder_origin + Vec2::new(0., 104.) * builder_scale,
        builder_origin + Vec2::new(1450., if s.build { 780. } else { 595. }) * builder_scale,
    );
    let in_world = |p: Vec2| {
        if blocked(p) {
            return false;
        }
        if illustrated_builder {
            return builder_rect.contains(p);
        }
        cameras
            .single()
            .ok()
            .and_then(|(camera, _)| camera.logical_viewport_rect())
            .is_some_and(|rect| rect.contains(p))
    };
    if ts.len() >= 2 {
        if g.pinch.is_none() {
            g.world = in_world(ts[0].start_position()) && in_world(ts[1].start_position());
        }
        let distance = ts[0].position().distance(ts[1].position());
        if let Some(old) = g.pinch.filter(|_| {
            (s.mode != GameMode::Island || s.island_3d_view)
                && g.world
                && !blocked(ts[0].position())
                && !blocked(ts[1].position())
        }) {
            let (lo, hi) = zoom_bounds(&s);
            s.zoom = (s.zoom * old / distance.max(1.)).clamp(lo, hi);
        }
        g.pinch = Some(distance);
        g.moved = true;
        return;
    } else if g.pinch.take().is_some() {
        s.ui_dirty = true;
        *g = Gesture::default();
        return;
    }
    for wheel in wheels.read() {
        if (s.mode != GameMode::Island || s.island_3d_view) && position.is_some_and(in_world) {
            let d = match wheel.unit {
                MouseScrollUnit::Line => wheel.y,
                MouseScrollUnit::Pixel => wheel.y * 0.025,
            };
            let (lo, hi) = zoom_bounds(&s);
            s.zoom = (s.zoom - d).clamp(lo, hi);
            s.ui_dirty = true;
        }
    }
    let down = mouse.pressed(MouseButton::Left) || !ts.is_empty();
    if down {
        if let Some(p) = position {
            if let Some(start) = g.start {
                if p.distance(start) > drag_slop(g.touch.is_some(), scale.0) {
                    g.moved = true;
                }
                if g.moved && g.world && (s.mode != GameMode::Island || s.island_3d_view) {
                    s.yaw -= (p.x - g.last.x) * 0.006;
                    // Stop short of the poles to keep the camera upright.
                    s.pitch = (s.pitch + (p.y - g.last.y) * 0.006).clamp(0.20, 1.30);
                }
                g.last = p;
            } else if mouse.just_pressed(MouseButton::Left)
                || touches.iter_just_pressed().next().is_some()
            {
                g.touch = ts.first().map(|t| t.id());
                g.start = Some(p);
                g.last = p;
                g.moved = false;
                g.world = in_world(p);
            }
        }
        return;
    }
    let released = g.touch.and_then(|id| {
        touches
            .iter_just_released()
            .find(|t| t.id() == id)
            .map(|t| t.position())
    });
    let Some(p) = g.finish_tap(released, scale.0) else {
        return;
    };
    if !in_world(p) || !s.build {
        return;
    }
    let ray = if builder_illustrated(&s) {
        let Some(ray) = builder_pointer_to_world(&s, p, window.width(), window.height()) else {
            return;
        };
        ray
    } else {
        let Ok((camera, transform)) = cameras.single() else {
            return;
        };
        let Ok(ray) = camera.viewport_to_world(transform, p) else {
            return;
        };
        ray
    };
    let mut best: Option<(f32, [i32; 3], Vec3)> = None;
    for b in &s.work.world.blocks {
        let center = Vec3::new(b.pos[0] as f32, b.pos[1] as f32, b.pos[2] as f32);
        if let Some((t, n)) = ray_box(ray.origin, *ray.direction, center) {
            if best.is_none_or(|(old, _, _)| t < old) {
                best = Some((t, b.pos, n));
            }
        }
    }
    let pos = if let Some((_, cell, normal)) = best {
        if s.erase {
            cell
        } else {
            [
                cell[0] + normal.x as i32,
                cell[1] + normal.y as i32,
                cell[2] + normal.z as i32,
            ]
        }
    } else {
        if s.erase || ray.direction.y.abs() < 0.001 {
            return;
        }
        let t = (-0.50 - ray.origin.y) / ray.direction.y;
        if t <= 0. {
            return;
        }
        let hit = ray.origin + *ray.direction * t;
        [hit.x.round() as i32, 0, hit.z.round() as i32]
    };
    let before = s.work.world.clone();
    let material = s.material;
    let erase = s.erase;
    let erased_illustrated_ground = !builder_illustrated(&s)
        && matches!(s.mode, GameMode::Island | GameMode::FreeBuild)
        && !s.island_3d_view
        && erase
        && pos[1] == 0
        && before.material(pos) == Some(Material::Grass);
    match s.work.world.edit(pos, material, erase) {
        Ok(()) => {
            if erased_illustrated_ground {
                s.island_3d_view = true;
            }
            if s.undo.len() >= 40 {
                s.undo.remove(0);
            }
            s.undo.push(before);
            s.world_dirty = true;
            let (built, kinds) = s.work.creative_progress();
            let creative_complete = matches!(s.mode, GameMode::Island | GameMode::CloudBridge)
                && s.work.level == 5
                && built >= 10
                && kinds >= 3;
            if creative_complete {
                s.work.stars[5] = 3;
                if !s.work.completed.contains(&5) {
                    s.work.completed.push(5);
                }
                if s.mode == GameMode::CloudBridge {
                    s.cloud_bridge_campaign.record(5, 3);
                    s.work.completed = s.cloud_bridge_campaign.completed.clone();
                    s.work.stars = s.cloud_bridge_campaign.stars;
                }
            }
            s.message = if creative_complete {
                if s.mode == GameMode::CloudBridge {
                    "六座岛全部点亮！自由搭建挑战完成，可以重新冒险或继续创作。".into()
                } else {
                    "建造大师徽章解锁！这座作品使用了 3 种材料和至少 10 块积木。".into()
                }
            } else if erase {
                "拿走了一块。随时可以撤销。".into()
            } else if s.mode == GameMode::Island && s.work.level == 3 {
                format!(
                    "磁吸咔嗒！桥面已铺 {}/5 格，积木吸附成功。",
                    s.work.world.bridge_progress()
                )
            } else if s.mode == GameMode::Island && s.work.level == 5 {
                format!(
                    "咔嗒！已搭 {} 块，用了 {} 种材料（目标 10 块 / 3 种）。",
                    built, kinds
                )
            } else {
                format!("咔嗒！放好了一块{}。", material.label())
            };
            s.persist();
        }
        Err(e) => s.message = e.into(),
    }
    s.ui_dirty = true;
}
fn drag_slop(touch: bool, ui_scale: f32) -> f32 {
    if touch { (12. * ui_scale).max(8.) } else { 5. }
}

/// Zoom limits per mode. The workshop stretches further so kids can pull back
/// and see the whole creation like a blueprint sheet.
fn zoom_bounds(s: &Session) -> (f32, f32) {
    if s.mode == GameMode::FreeBuild {
        (5., 32.)
    } else {
        (8., 30.)
    }
}

fn ray_box(origin: Vec3, direction: Vec3, center: Vec3) -> Option<(f32, Vec3)> {
    let lo = center - Vec3::splat(0.49);
    let hi = center + Vec3::splat(0.49);
    let mut near = 0.;
    let mut far = f32::INFINITY;
    let mut normal = Vec3::Y;
    for i in 0..3 {
        if direction[i].abs() < 0.00001 {
            if origin[i] < lo[i] || origin[i] > hi[i] {
                return None;
            }
            continue;
        }
        let a = (lo[i] - origin[i]) / direction[i];
        let b = (hi[i] - origin[i]) / direction[i];
        let n = a.min(b);
        if n > near {
            near = n;
            normal = Vec3::ZERO;
            normal[i] = -direction[i].signum();
        }
        far = far.min(a.max(b));
        if near > far {
            return None;
        }
    }
    if far < 0. { None } else { Some((near, normal)) }
}

fn update_builder_preview(
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    touches: Res<Touches>,
    s: Res<Session>,
    mut preview: Query<(&mut Transform, &mut Visibility), With<BuilderGhost>>,
) {
    let Ok((mut transform, mut visibility)) = preview.single_mut() else {
        return;
    };
    if builder_illustrated(&s)
        || !matches!(s.mode, GameMode::Island | GameMode::FreeBuild)
        || !s.build
        || s.erase
    {
        *visibility = Visibility::Hidden;
        return;
    }
    let Ok(window) = windows.single() else {
        *visibility = Visibility::Hidden;
        return;
    };
    let position = touches
        .iter()
        .next()
        .map(|touch| touch.position())
        .or_else(|| window.cursor_position());
    let (Ok((camera, camera_transform)), Some(position)) = (cameras.single(), position) else {
        *visibility = Visibility::Hidden;
        return;
    };
    if !camera
        .logical_viewport_rect()
        .is_some_and(|viewport| viewport.contains(position))
    {
        *visibility = Visibility::Hidden;
        return;
    }
    let Ok(ray) = camera.viewport_to_world(camera_transform, position) else {
        *visibility = Visibility::Hidden;
        return;
    };
    let mut best: Option<(f32, [i32; 3], Vec3)> = None;
    for block in &s.work.world.blocks {
        let center = Vec3::new(
            block.pos[0] as f32,
            block.pos[1] as f32,
            block.pos[2] as f32,
        );
        if let Some((distance, normal)) = ray_box(ray.origin, *ray.direction, center) {
            if best.is_none_or(|(old, _, _)| distance < old) {
                best = Some((distance, block.pos, normal));
            }
        }
    }
    let target = if let Some((_, cell, normal)) = best {
        [
            cell[0] + normal.x.round() as i32,
            cell[1] + normal.y.round() as i32,
            cell[2] + normal.z.round() as i32,
        ]
    } else if ray.direction.y.abs() > 0.001 {
        let distance = (-0.50 - ray.origin.y) / ray.direction.y;
        if distance > 0. {
            let point = ray.origin + *ray.direction * distance;
            [point.x.round() as i32, 0, point.z.round() as i32]
        } else {
            *visibility = Visibility::Hidden;
            return;
        }
    } else {
        *visibility = Visibility::Hidden;
        return;
    };
    let connected = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ]
    .iter()
    .any(|delta| {
        s.work
            .world
            .material([
                target[0] + delta[0],
                target[1] + delta[1],
                target[2] + delta[2],
            ])
            .is_some()
    });
    let character_tile = target[1] == 0
        && ([target[0], target[2]] == s.work.world.robot
            || [target[0], target[2]] == s.work.world.goal);
    let valid = game::World::compact_bounds(target)
        && s.work.world.material(target).is_none()
        && (target[1] == 0 || connected)
        && !character_tile;
    if valid {
        transform.translation = Vec3::new(target[0] as f32, target[1] as f32, target[2] as f32);
        *visibility = Visibility::Visible;
    } else {
        *visibility = Visibility::Hidden;
    }
}

fn capture_target(
    target: Option<&OffscreenRenderTarget>,
) -> bevy::render::view::screenshot::Screenshot {
    target.map_or_else(
        bevy::render::view::screenshot::Screenshot::primary_window,
        |target| bevy::render::view::screenshot::Screenshot::image(target.image.clone()),
    )
}

fn capture_preview(
    mut commands: Commands,
    mut frame: Local<u32>,
    mut lightpath_solved_frame: Local<Option<u32>>,
    mut exit: EventWriter<bevy::app::AppExit>,
    mut session: ResMut<Session>,
    offscreen: Option<Res<OffscreenRenderTarget>>,
) {
    #[cfg(debug_assertions)]
    if qa::enabled() {
        return;
    }
    let Ok(path) = std::env::var("MAGNET_CAPTURE") else {
        return;
    };
    *frame += 1;
    if *frame == 5 {
        if magcube_ui::is_magcube_mode(session.mode) {
            session.magcube.apply_capture_showcase();
            session.ui_dirty = true;
            session.world_dirty = true;
        }
        if let Ok(state) = std::env::var("MAGNET_BOOK_STATE") {
            match state.as_str() {
                "math-map" => session.math.choosing_level = true,
                "math-tools" => {
                    session.math_tools = true;
                    session.math.placed = 5;
                }
                "sudoku-four" => session.sudoku.set_size(4),
                "restaurant-demo" => {
                    for (pos, material) in [
                        ([-3, 1, -3], Material::Wood),
                        ([-1, 1, -3], Material::Wood),
                        ([2, 1, -3], Material::Wood),
                        ([4, 1, -3], Material::Stone),
                        ([3, 1, -1], Material::Stone),
                        ([-4, 1, -1], Material::Glass),
                        ([-3, 1, 3], Material::Brick),
                        ([-1, 1, 3], Material::Brick),
                        ([2, 1, 3], Material::Grass),
                        ([4, 1, 3], Material::Crystal),
                    ] {
                        session.work.world.put(pos, material);
                    }
                    let work = session.work.clone();
                    if session.restaurant_service.start(&work) {
                        session.restaurant_service.advance(2.0);
                    }
                }
                "freebuild-demo" if session.mode == GameMode::FreeBuild => {
                    session.freebuild_v2 = freebuild_v2::FreeBuildV2::default();
                    session.freebuild_v2.trigger_breeze_or_meteor();
                    for _ in 0..8 {
                        session.freebuild_v2.tick(0.04);
                    }
                }
                "freebuild-night" if session.mode == GameMode::FreeBuild => {
                    session.freebuild_v2 = freebuild_v2::FreeBuildV2::default();
                    session.freebuild_v2.apply(freebuild_v2::FbAction::SetMood(freebuild_v2::SkyMood::Night));
                    session.freebuild_v2.apply(freebuild_v2::FbAction::SelectTab(freebuild_v2::PaletteTab::Residents));
                    session.freebuild_v2.trigger_fireworks();
                    for _ in 0..5 {
                        session.freebuild_v2.tick(0.04);
                    }
                }
                "cloudbridge-v3" if session.mode == GameMode::CloudBridge => {
                    session.cloud_walk.choose(3);
                    for s_i in 0..3 {
                        session.cloud_walk.progress.stars[s_i] = 3;
                    }
                    // Pre-build span 0 (Wood + Stone on wind + Wood) and 1 tile on span 1 for showcase
                    let span0 = session.cloud_walk.map.spans[0];
                    session.cloud_walk.material = crate::puzzle_game::Bridge::Wood;
                    session.cloud_walk.place(span0[0]);
                    session.cloud_walk.material = crate::puzzle_game::Bridge::Stone;
                    session.cloud_walk.place(span0[1]);
                    session.cloud_walk.material = crate::puzzle_game::Bridge::Wood;
                    session.cloud_walk.place(span0[2]);
                    let span1 = session.cloud_walk.map.spans[1];
                    session.cloud_walk.place(span1[0]);
                }
                "island-v3" if session.mode == GameMode::Island => {
                    if let Some(idx) = crate::puzzle_game::Level::index_for_number(PuzzleKind::Robot, 3) {
                        session.builder_puzzles[1].choose(idx);
                    }
                    let g = &mut session.builder_puzzles[1];
                    if let Some(i1) = crate::puzzle_game::Level::index_for_number(PuzzleKind::Robot, 1) {
                        g.progress.stars[i1] = 3;
                    }
                    if let Some(i2) = crate::puzzle_game::Level::index_for_number(PuzzleKind::Robot, 2) {
                        g.progress.stars[i2] = 3;
                    }
                    let gaps: Vec<usize> = g
                        .level
                        .cells
                        .iter()
                        .enumerate()
                        .filter(|(i, c)| c.gap && g.level.active(*i))
                        .map(|(i, _)| i)
                        .collect();
                    if let Some(&first) = gaps.first() {
                        g.toggle_gap(first);
                    }
                    g.add(crate::puzzle_game::Op::Forward);
                    g.repeat();
                    g.add(crate::puzzle_game::Op::Right);
                    g.add(crate::puzzle_game::Op::Forward);
                    g.repeat();
                    g.add(crate::puzzle_game::Op::Left);
                }
                _ => {}
            }
            session.ui_dirty = true;
            session.world_dirty = true;
        }
    }
    if *frame == 5 && session.mode == GameMode::Minesweeper {
        if let Ok(difficulty) = std::env::var("MAGNET_CAPTURE_MINES_DIFFICULTY") {
            let difficulty = match difficulty.as_str() {
                "normal" => Some(MineDifficulty::Normal),
                "hard" => Some(MineDifficulty::Hard),
                _ => Some(MineDifficulty::Easy),
            };
            if let Some(difficulty) = difficulty {
                session.minesweeper.set_difficulty(difficulty);
            }
        }
        if let Ok(state) = std::env::var("MAGNET_CAPTURE_MINES_STATE") {
            let g = &mut session.minesweeper;
            match state.as_str() {
                "playing" | "flag" => {
                    if let Some(cell) = (0..g.mines.len()).find(|&cell| !g.mines[cell]) {
                        g.reveal(cell);
                    }
                    if let Some(cell) = (0..g.mines.len()).find(|&cell| g.mines[cell]) {
                        g.toggle_flag(cell);
                    }
                    g.flag_mode = state == "flag";
                }
                "win" => {
                    for cell in 0..g.mines.len() {
                        if !g.mines[cell] {
                            g.reveal(cell);
                        }
                    }
                }
                "lost" => {
                    if let Some(safe) = (0..g.mines.len()).find(|&cell| !g.mines[cell]) {
                        g.reveal(safe);
                    }
                    if let Some(mine) = (0..g.mines.len()).find(|&cell| g.mines[cell]) {
                        g.toggle_flag(mine);
                    }
                    if let Some(mine) =
                        (0..g.mines.len()).find(|&cell| g.mines[cell] && !g.flagged[cell])
                    {
                        g.reveal(mine);
                    }
                }
                "timeout" => {
                    g.set_difficulty(MineDifficulty::Hard);
                    if let Some(safe) = (0..g.mines.len()).find(|&cell| !g.mines[cell]) {
                        g.reveal(safe);
                    }
                    g.tick(600.);
                }
                _ => {}
            }
            session.ui_dirty = true;
        }
    }
    if *frame == 5
        && session.mode == GameMode::Descent
        && std::env::var_os("MAGNET_CAPTURE_DESCENT_PLAY").is_some()
    {
        session.descent.start();
        session.ui_dirty = true;
    }

    #[cfg(debug_assertions)]
    if *frame == 2 && session.mode == GameMode::Sokoban {
        if let Ok(state) = std::env::var("MAGNET_CAPTURE_SOKOBAN_STATE") {
            session.sokoban.capture_demo(&state);
            session.ui_dirty = true;
        }
    }
    if *frame == 2
        && session.mode == GameMode::GardenDefense
        && std::env::var_os("MAGNET_CAPTURE_GARDEN_DEMO").is_some()
    {
        session.garden.demo();
        session.ui_dirty = true;
    }
    if *frame == 2
        && session.mode == GameMode::HoneyHunt
        && std::env::var_os("MAGNET_CAPTURE_HONEY_MOVING").is_some()
    {
        session.honey.jars = 3;
        session.ui_dirty = true;
    }
    if *frame == 5 && session.mode == GameMode::SkyRaid {
        if let Ok(stage) = std::env::var("MAGNET_CAPTURE_SKY_STAGE") {
            let stage = stage.parse::<u32>().unwrap_or(1).clamp(1, 5);
            session.sky.stage = stage;
            session.sky.score = (stage - 1) * 300;
            session.ui_dirty = true;
        }
        if std::env::var_os("MAGNET_CAPTURE_SKY_FAILED").is_some() {
            session.sky.failed = true;
            session.sky.enemies_defeated = 18;
            session.sky.bosses_defeated = 2;
            session.ui_dirty = true;
        }
    }
    // Exercise the same landscape-to-portrait transition as a library tap.
    if *frame == 30 && std::env::var_os("MAGNET_CAPTURE_SWITCH_TO_BALL").is_some() {
        select_game(&mut session, GameMode::Ball2048);
    }
    if *frame == 30 && std::env::var_os("MAGNET_CAPTURE_BREAKOUT_PLAY").is_some() {
        session.breakout.launch();
        session.ui_dirty = true;
    }
    if *frame == 75
        && session.mode == GameMode::FruitNinja
        && std::env::var_os("MAGNET_CAPTURE_FRUIT_DEMO").is_some()
    {
        session.fruit.fruits.clear();
        // Keep this preview internally consistent through the delayed window
        // capture: the live game normally fades cut effects and combo text in
        // about a second, which is too short for a screenshot launched here.
        session.fruit.slices = [
            (0_u8, 0.20, 0.39),
            (1, 0.42, 0.59),
            (2, 0.63, 0.41),
            (3, 0.82, 0.58),
        ]
        .into_iter()
        .enumerate()
        .map(|(index, (kind, x, y))| FruitSlice {
            x,
            y,
            kind,
            life: 3.,
            split: Vec2::new(0.10, 0.02),
            slash: Vec2::new(0.22, -0.06),
            score: if index == 0 { 168 } else { 0 },
        })
        .collect();
        session.fruit.score = 8_960;
        session.fruit.best_score = 32_600;
        session.fruit.wave = 6;
        session.fruit.stage_progress = 4;
        session.fruit.combo = 8;
        session.fruit.best_combo = 8;
        session.fruit.combo_clock = 20.;
        session.fruit.spawn_clock = 10.;
        session.fruit.feedback = "一刀 4 个！+168 · 8 连击".into();
        session.ui_dirty = true;
    }
    if std::env::var_os("MAGNET_CAPTURE_ELEMENT_DEMO").is_some() {
        if *frame == 30 || *frame == 34 {
            session.elements.pick(1);
            session.ui_dirty = true;
        }
        if *frame == 38 {
            session.elements.pick(8);
            session.persist_elements();
            session.ui_dirty = true;
        }
    }
    if std::env::var_os("MAGNET_CAPTURE_LIGHTPATH_DEMO").is_some() {
        if *frame == 30 {
            let level = std::env::var("MAGNET_CAPTURE_LIGHTPATH_LEVEL")
                .ok()
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(1);
            session.light_path.capture_demo(level.saturating_sub(1));
            session.ui_dirty = true;
        }
        if lightpath_solved_frame.is_none() && session.light_path.is_solved() {
            *lightpath_solved_frame = Some(*frame);
            commands
                .spawn(capture_target(offscreen.as_deref()))
                .observe(bevy::render::view::screenshot::save_to_disk(format!(
                    "{path}.solved.png"
                )));
        }
    }
    if std::env::var_os("MAGNET_CAPTURE_SNAKE_DEMO").is_some() {
        if *frame == 30 {
            session.snake.turn(1, 0);
            session.ui_dirty = true;
        }
        if *frame == 66 {
            session.snake.turn(0, -1);
            session.ui_dirty = true;
        }
    }
    if *frame == 100 && std::env::var_os("MAGNET_CAPTURE_SWITCH_BACK").is_some() {
        session.library_open = true;
        session.ui_dirty = true;
    }
    if *frame == 30 && std::env::var_os("MAGNET_CAPTURE_MOTION").is_some() {
        commands
            .spawn(capture_target(offscreen.as_deref()))
            .observe(bevy::render::view::screenshot::save_to_disk(format!(
                "{path}.early.png"
            )));
    }
    if *frame == 90 {
        commands
            .spawn(capture_target(offscreen.as_deref()))
            .observe(bevy::render::view::screenshot::save_to_disk(path.clone()));
    }
    if *frame == 130 && std::env::var_os("MAGNET_STORYBOOK_SMOKE").is_some() {
        commands
            .spawn(capture_target(offscreen.as_deref()))
            .observe(bevy::render::view::screenshot::save_to_disk(format!(
                "{path}.verified.png"
            )));
    }
    if *frame == 135 && std::env::var_os("MAGNET_CAPTURE_SWITCH_BACK").is_some() {
        commands
            .spawn(capture_target(offscreen.as_deref()))
            .observe(bevy::render::view::screenshot::save_to_disk(format!(
                "{path}.back.png"
            )));
    }
    let sequence = std::env::var("MAGNET_CAPTURE_SEQUENCE").ok();
    if let Some(directory) = &sequence {
        if *frame >= 12
            && *frame
                <= if std::env::var_os("MAGNET_CAPTURE_LONG").is_some() {
                    900
                } else {
                    420
                }
            && *frame % 6 == 0
        {
            commands
                .spawn(capture_target(offscreen.as_deref()))
                .observe(bevy::render::view::screenshot::save_to_disk(format!(
                    "{directory}/frame-{:04}.png",
                    *frame
                )));
        }
    }
    if std::env::var_os("MAGNET_CAPTURE_LIGHTPATH_DEMO").is_some() && sequence.is_none() {
        // Let the rebuilt UI render after the demo state changes before taking
        // the page capture; the solve-frame screenshot can land between despawn
        // and respawn of the UI tree.
        if *frame == 90 && lightpath_solved_frame.is_some() {
            commands
                .spawn(capture_target(offscreen.as_deref()))
                .observe(bevy::render::view::screenshot::save_to_disk(path.clone()));
        }
        if (lightpath_solved_frame.is_some() && *frame >= 105) || *frame > 1800 {
            exit.write(bevy::app::AppExit::Success);
        }
        return;
    }
    if *frame
        == if sequence.is_some() {
            if std::env::var_os("MAGNET_CAPTURE_LONG").is_some() {
                930
            } else {
                450
            }
        } else {
            150
        }
    {
        exit.write(bevy::app::AppExit::Success);
    }
}
fn label(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    size: f32,
    color: Color,
) {
    parent.spawn((
        Text::new(text),
        TextFont {
            font: art.font.clone(),
            font_size: size,
            ..default()
        },
        TextColor(color),
    ));
}
fn button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    action: Action,
    width: f32,
    height: f32,
    background: Color,
    color: Color,
) {
    let surface = background.to_srgba();
    let edge = Color::srgba(
        (surface.red + 0.16).clamp(0., 1.),
        (surface.green + 0.16).clamp(0., 1.),
        (surface.blue + 0.16).clamp(0., 1.),
        surface.alpha,
    );
    let font_size = match action {
        Action::SnakeMove(_, _) | Action::KlotskiMove(_, _) | Action::SokobanMove(_, _) => 28.,
        Action::SudokuSelect(_) | Action::SudokuDigit(_) => 22.,
        Action::BomberMove(_, _)
        | Action::SkyMove(_)
        | Action::PlatformLeft
        | Action::PlatformRight
        | Action::PlatformJump
        | Action::AssaultLeft
        | Action::AssaultRight
        | Action::AssaultJump
        | Action::TetrisLeft
        | Action::TetrisRight
        | Action::TetrisDown
        | Action::BreakoutNudge(_) => 26.,
        Action::BallLeft | Action::BallRight => 22.,
        _ => 16.,
    };
    parent
        .spawn((
            Button,
            ButtonTone(background),
            action,
            Node {
                width: if matches!(action, Action::PianoKey(_)) {
                    Val::Percent(100. / 4.)
                } else {
                    Val::Px(width)
                },
                height: Val::Px(height),
                min_height: Val::Px(height),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(Val::Px(if matches!(action, Action::PianoKey(_)) {
                    2.
                } else {
                    1.
                })),
                flex_shrink: 0.,
                padding: UiRect::horizontal(Val::Px(6.)),
                ..default()
            },
            BackgroundColor(background),
            BorderColor(edge),
            BorderRadius::all(Val::Px(12.)),
        ))
        .with_children(|p| label(p, art, text, font_size, color));
}

// A small icon can sit inside a reliable touch target without turning its
// artwork into a large, high contrast button that competes with the game.
fn touch_icon_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    action: Action,
    target_size: f32,
    visual_width: f32,
    visual_height: f32,
    font_size: f32,
    background: Color,
    color: Color,
) {
    let surface = background.to_srgba();
    let edge = Color::srgba(
        (surface.red + 0.16).clamp(0., 1.),
        (surface.green + 0.16).clamp(0., 1.),
        (surface.blue + 0.16).clamp(0., 1.),
        surface.alpha,
    );
    parent
        .spawn((
            Button,
            ButtonTone(Color::NONE),
            action,
            Node {
                width: Val::Px(target_size),
                height: Val::Px(target_size),
                min_width: Val::Px(target_size),
                min_height: Val::Px(target_size),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(Color::NONE),
        ))
        .with_children(|target| {
            target
                .spawn((
                    Node {
                        width: Val::Px(visual_width),
                        height: Val::Px(visual_height),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(Val::Px(1.)),
                        padding: UiRect::horizontal(Val::Px(3.)),
                        ..default()
                    },
                    BackgroundColor(background),
                    BorderColor(edge),
                    BorderRadius::all(Val::Px(8.)),
                ))
                .with_children(|visual| label(visual, art, text, font_size, color));
        });
}

// Every self-contained game gets the same escape route.  It is a small,
// high-layer node instead of a full-screen overlay, so it never blocks a
// game's own touch controls.
fn game_library_shortcut(commands: &mut Commands, art: &Art, compact: bool) {
    commands
        .spawn((
            UiRoot,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(if compact { 12. } else { 20. }),
                top: Val::Px(if compact { 10. } else { 16. }),
                ..default()
            },
            ZIndex(20),
        ))
        .with_children(|root| {
            button(
                root,
                art,
                "← 游戏库",
                Action::Library,
                if compact { 82. } else { 96. },
                if compact { 34. } else { 38. },
                Color::srgba(0.94, 0.97, 1.0, 0.94),
                Color::srgb(0.12, 0.20, 0.31),
            );
        });
}
fn row() -> Node {
    Node {
        flex_direction: FlexDirection::Row,
        column_gap: Val::Px(8.),
        align_items: AlignItems::Center,
        ..default()
    }
}
fn panel(left: Val, right: Val, top: Val, bottom: Val, width: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left,
        right,
        top,
        bottom,
        width,
        padding: UiRect::all(Val::Px(18.)),
        flex_direction: FlexDirection::Column,
        row_gap: Val::Px(8.),
        border: UiRect::all(Val::Px(1.)),
        ..default()
    }
}
fn rebuild_ui(
    mut commands: Commands,
    descent_art: Res<DescentArt>,
    gold_art: Res<GoldArt>,
    forest_art: Res<ForestArt>,
    forest: Res<ForestTrain>,
    mut s: ResMut<Session>,
    art: Res<Art>,
    roots: Query<Entity, With<UiRoot>>,
    layout: Res<Layout>,
    library_order: Res<LibraryOrder>,
    ui_scale: Res<UiScale>,
    extra_assets: (
        Option<Res<gatefront_ui::GatefrontAssets>>,
        Option<Res<poly_bridge_ui::PolyBridgeAssets>>,
        Option<Res<bad_piggies_ui::BadPiggiesAssets>>,
        Option<Res<world_of_goo_ui::WorldOfGooAssets>>,
        Option<Res<mecha_survivor_ui::MechaSurvivorAssets>>,
        Option<Res<math_odyssey_ui::MathOdysseyAssets>>,
        Option<Res<angry_birds_ui::AngryBirdsAssets>>,
        Option<Res<carrot_defense_ui::CarrotDefenseAssets>>,
        Option<Res<contra_ui::ContraAssets>>,
    ),
) {
    let (gf_assets, pb_assets, bp_assets, wog_assets, ms_assets, mo_assets, ab_assets, cd_assets, ct_assets) = extra_assets;
    if !s.ui_dirty && !layout.is_changed() {
        return;
    }
    s.ui_dirty = false;
    for root in &roots {
        commands.entity(root).despawn();
    }
    if s.library_open {
        library_ui(&mut commands, &library_order, &art, layout.compact);
        return;
    }
    if magcube_ui::is_magcube_mode(s.mode) {
        magcube_ui::magcube_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::ForestTrain {
        forest_ui(
            &mut commands,
            &forest,
            &art,
            &forest_art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::GoldRunner {
        gold_ui(
            &mut commands,
            &s,
            &art,
            &gold_art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Descent {
        descent_ui(
            &mut commands,
            &s,
            &art,
            &descent_art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.magnet_modes_open {
        magnet_modes_ui(&mut commands, &s, &art, layout.compact);
        return;
    }
    if s.mode == GameMode::Breakout {
        if s.help_open {
            help_panel(&mut commands, &s, &art);
        } else {
            breakout_ui(
                &mut commands,
                &s,
                &art,
                layout.width / ui_scale.0,
                layout.height / ui_scale.0,
            );
        }
        return;
    }
    if s.help_open {
        if mission_index(s.mode).is_some() {
            mission_pause_panel(
                &mut commands,
                &s,
                &art,
                layout.width / ui_scale.0,
                layout.height / ui_scale.0,
            );
        } else {
            help_panel(&mut commands, &s, &art);
        }
    }
    if storybook_ui(
        &mut commands,
        &s,
        &art,
        layout.width / ui_scale.0,
        layout.height / ui_scale.0,
    ) {
        return;
    }
    if s.mode == GameMode::FruitArcade {
        arcade_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Slots {
        slots_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Fortune {
        fortune_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::FreeBuild {
        freebuild_v2::freebuild_v2_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::MusicFactory {
        piano_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Tetris {
        tetris_ui(
            &mut commands,
            &s,
            &art,
            layout.compact && layout.width <= layout.height,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::PixelAssault {
        assault_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::MushroomRun {
        platform_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::TankBattle {
        tank_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::SkyRaid {
        sky_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::BubbleIsland {
        bubble_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            (layout.height / ui_scale.0 - 134.).min(layout.width / ui_scale.0 - 48.),
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::BubbleBomber {
        bnb_ui::bnb_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::FruitNinja {
        fruit_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Fishing {
        fishing_ui(&mut commands, &s, &art, layout.compact);
        return;
    }
    if s.mode == GameMode::HoneyHunt {
        honey_ui(&mut commands, &s, &art, layout.compact);
        return;
    }
    if s.mode == GameMode::MoonFestival {
        moon_festival_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::SpaceCourier {
        courier_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::RabbitHome {
        rabbit_home_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Gatefront {
        gatefront_ui::gatefront_ui(
            &mut commands,
            &s,
            &art,
            gf_assets.as_deref(),
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::PolyBridge {
        poly_bridge_ui::poly_bridge_ui(
            &mut commands,
            &s,
            &art,
            pb_assets.as_deref(),
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::BadPiggies {
        bad_piggies_ui::bad_piggies_ui(
            &mut commands,
            &s,
            &art,
            bp_assets.as_deref(),
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Townscaper {
        townscaper_ui::townscaper_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::WorldOfGoo {
        world_of_goo_ui::world_of_goo_ui(
            &mut commands,
            &s,
            &art,
            wog_assets.as_deref(),
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::MechaSurvivor {
        mecha_survivor_ui::mecha_survivor_ui(
            &mut commands,
            &s,
            &art,
            ms_assets.as_deref(),
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::MathOdyssey {
        math_odyssey_ui::math_odyssey_ui(
            &mut commands,
            &s,
            &art,
            mo_assets.as_deref(),
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::AngryBirds {
        angry_birds_ui::angry_birds_ui(
            &mut commands,
            &s,
            &art,
            ab_assets.as_deref(),
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::CarrotDefense {
        carrot_defense_ui::carrot_defense_ui(
            &mut commands,
            &s,
            &art,
            cd_assets.as_deref(),
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Contra {
        contra_ui::contra_ui(&mut commands, &s, &art, ct_assets.as_deref());
        return;
    }
    if s.mode == GameMode::Snake {
        snake_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Minesweeper {
        minesweeper_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Classic2048 {
        classic_2048_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Klotski {
        klotski_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Sokoban {
        sokoban_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Sudoku {
        sudoku_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::MagicSquare {
        magic_square_ui(
            &mut commands,
            &s.magic_square,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::TwentyFour {
        warm_puzzle_ui::twenty_four_ui(
            &mut commands,
            &s.twenty_four,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Tangram {
        warm_puzzle_ui::tangram_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::LightPath {
        light_path_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::GardenDefense {
        garden_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if mission_index(s.mode).is_some() {
        mission_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Math {
        math_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Ball2048 {
        ball_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::Breakout {
        breakout_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::ElementLab {
        element_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::FreeBuild {
        free_build_ui(
            &mut commands,
            &s,
            &art,
            layout.compact,
            layout.width,
            layout.height,
        );
        return;
    }
    if s.mode == GameMode::Island {
        builder_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if s.mode == GameMode::CloudBridge {
        builder_ui(
            &mut commands,
            &s,
            &art,
            layout.width / ui_scale.0,
            layout.height / ui_scale.0,
        );
        return;
    }
    if layout.compact {
        mobile_ui(&mut commands, &s, &art);
        return;
    }
    magnet_ui(&mut commands, &s, &art);
}

fn cloud_bridge_ui(commands: &mut Commands, s: &Session, art: &Art, compact: bool) {
    let ink = Color::srgb(0.18, 0.25, 0.31);
    let muted = Color::srgb(0.38, 0.49, 0.58);
    let paper = Color::srgba(1.0, 0.98, 0.91, 0.97);
    let soft = Color::srgb(0.88, 0.94, 0.98);
    let green = Color::srgb(0.09, 0.73, 0.31);
    let running = s.runner.as_ref().is_some_and(|runner| runner.running);
    let rail_width = if compact { 104. } else { 126. };
    let card_width = if compact { 84. } else { 102. };
    let card_height = if compact { 82. } else { 94. };
    let dock_height = if compact { 172. } else { 176. };
    let right_gap = if compact { 12. } else { 18. };
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(16.),
                    right: Val::Px(16.),
                    top: Val::Px(12.),
                    height: Val::Px(58.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                },
            ))
            .with_children(|header| {
                header.spawn(row()).with_children(|left| {
                    button(left, art, "←", Action::Library, 52., 52., paper, ink);
                    left.spawn((
                        Node {
                            height: Val::Px(52.),
                            padding: UiRect::horizontal(Val::Px(14.)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.),
                            ..row()
                        },
                        BackgroundColor(paper),
                        BorderRadius::all(Val::Px(18.)),
                    ))
                    .with_children(|brand| {
                        let mut icon = ImageNode::new(art.island_materials.clone());
                        icon.rect = Some(Rect::new(0., 0., 627., 627.));
                        brand.spawn((
                            Node {
                                width: Val::Px(34.),
                                height: Val::Px(34.),
                                ..default()
                            },
                            icon,
                        ));
                        label(brand, art, "云桥工程师", 24., ink);
                    });
                });
                header.spawn(row()).with_children(|right| {
                    button(right, art, "‹", Action::Previous, 42., 48., paper, ink);
                    right
                        .spawn((
                            Node {
                                height: Val::Px(48.),
                                padding: UiRect::horizontal(Val::Px(18.)),
                                align_items: AlignItems::Center,
                                ..row()
                            },
                            BackgroundColor(paper),
                            BorderRadius::all(Val::Px(18.)),
                        ))
                        .with_children(|level| {
                            let name =
                                ["新手村", "森林边", "风车岛", "云桥谷", "矿车站", "家园挑战"]
                                    [s.work.level.min(5)];
                            label(
                                level,
                                art,
                                format!("第 {} 关 · {name}", s.work.level + 1),
                                20.,
                                ink,
                            );
                        });
                    button(right, art, "›", Action::Next, 42., 48., paper, ink);
                    button(right, art, "?  怎么玩", Action::Help, 128., 48., paper, ink);
                });
            });

            let stage_title = format!("冒险进度 {}/6 · 过关继续下一岛", s.work.level + 1);
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(if compact { 25. } else { 31. }),
                    right: Val::Percent(if compact { 25. } else { 31. }),
                    top: Val::Px(if compact { 64. } else { 8. }),
                    height: Val::Px(if compact { 94. } else { 96. }),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    row_gap: Val::Px(5.),
                    ..default()
                },
            ))
            .with_children(|progress| {
                label(
                    progress,
                    art,
                    stage_title,
                    if compact { 14. } else { 17. },
                    Color::WHITE,
                );
                progress
                    .spawn(Node {
                        width: Val::Percent(100.),
                        height: Val::Px(42.),
                        align_items: AlignItems::Center,
                        ..row()
                    })
                    .with_children(|track| {
                        for stage in 0..6 {
                            if stage > 0 {
                                track.spawn((
                                    Node {
                                        flex_grow: 1.,
                                        height: Val::Px(4.),
                                        ..default()
                                    },
                                    BackgroundColor(if stage <= s.work.level {
                                        Color::srgb(0.31, 0.82, 0.44)
                                    } else {
                                        Color::srgba(0.88, 0.96, 1.0, 0.72)
                                    }),
                                ));
                            }
                            let is_current = stage == s.work.level;
                            let is_open = stage <= s.cloud_bridge_campaign.unlocked;
                            let fill = if is_current {
                                Color::srgb(0.13, 0.75, 0.36)
                            } else if stage < s.work.level {
                                Color::srgb(0.12, 0.73, 0.36)
                            } else if is_open {
                                Color::srgb(0.23, 0.61, 0.88)
                            } else {
                                Color::srgba(0.44, 0.62, 0.75, 0.88)
                            };
                            let edge = if is_current {
                                Color::srgb(1.0, 0.86, 0.22)
                            } else {
                                Color::WHITE
                            };
                            track
                                .spawn((
                                    Button,
                                    ButtonTone(fill),
                                    Action::CloudLevel(stage),
                                    Node {
                                        width: Val::Px(if compact { 30. } else { 36. }),
                                        height: Val::Px(if compact { 30. } else { 36. }),
                                        min_width: Val::Px(if compact { 30. } else { 36. }),
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(Val::Px(if is_current {
                                            3.
                                        } else {
                                            2.
                                        })),
                                        flex_shrink: 0.,
                                        ..default()
                                    },
                                    BackgroundColor(fill),
                                    BorderColor(edge),
                                    BorderRadius::all(Val::Percent(50.)),
                                ))
                                .with_children(|node| {
                                    label(
                                        node,
                                        art,
                                        if stage == 5 {
                                            "家".to_owned()
                                        } else {
                                            (stage + 1).to_string()
                                        },
                                        if compact { 13. } else { 15. },
                                        Color::WHITE,
                                    );
                                });
                        }
                    });
            });

            let objective = if s.work.level == 5 {
                let (built, kinds) = s.work.creative_progress();
                format!("终章挑战：搭建 {built}/10 块积木 · 使用 {kinds}/3 种材料")
            } else {
                let total = game::LEVEL_CRYSTALS[s.work.level];
                let collected = total.saturating_sub(s.work.world.crystals.len());
                format!("本关目标：收集星晶 {collected}/{total} → 抵达星星")
            };
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(if compact { 156. } else { 108. }),
                    left: Val::Percent(50.),
                    margin: UiRect::left(Val::Px(if compact { -175. } else { -235. })),
                    width: Val::Px(if compact { 350. } else { 470. }),
                    max_width: Val::Percent(68.),
                    height: Val::Px(if compact { 48. } else { 62. }),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(10.),
                    ..default()
                },
                BackgroundColor(paper),
                BorderRadius::all(Val::Px(18.)),
            ))
            .with_children(|mission| {
                let star = ImageNode::new(art.island_goal_star.clone());
                mission.spawn((
                    Node {
                        width: Val::Px(34.),
                        height: Val::Px(34.),
                        ..default()
                    },
                    star,
                ));
                label(
                    mission,
                    art,
                    objective,
                    if compact { 14. } else { 18. },
                    ink,
                );
            });

            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(right_gap),
                    top: Val::Px(88.),
                    bottom: Val::Px(dock_height + 24.),
                    width: Val::Px(rail_width),
                    padding: UiRect::all(Val::Px(if compact { 7. } else { 10. })),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(8.),
                    ..default()
                },
                BackgroundColor(paper),
                BorderRadius::all(Val::Px(22.)),
            ))
            .with_children(|rail| {
                label(rail, art, "材料", if compact { 15. } else { 18. }, ink);
                for material in [Material::Wood, Material::Grass, Material::Stone] {
                    island_material_card(
                        rail,
                        art,
                        material,
                        s.material == material && !s.erase,
                        card_width,
                        card_height,
                    );
                }
                rail.spawn(Node {
                    flex_grow: 1.,
                    ..default()
                });
                button(
                    rail,
                    art,
                    if s.build { "编程" } else { "搭建" },
                    if s.build { Action::Code } else { Action::Build },
                    card_width,
                    38.,
                    soft,
                    ink,
                );
            });

            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(16.),
                    right: Val::Px(rail_width + right_gap + 12.),
                    bottom: Val::Px(12.),
                    height: Val::Px(dock_height),
                    padding: UiRect::all(Val::Px(if compact { 9. } else { 13. })),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(8.),
                    ..default()
                },
                BackgroundColor(paper),
                BorderRadius::all(Val::Px(24.)),
            ))
            .with_children(|dock| {
                dock.spawn(Node {
                    width: Val::Percent(100.),
                    height: Val::Px(28.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                })
                .with_children(|heading| {
                    label(
                        heading,
                        art,
                        if s.build {
                            "搭建云桥"
                        } else {
                            "编排机器人的行动"
                        },
                        if compact { 17. } else { 20. },
                        ink,
                    );
                    if s.build {
                        button(heading, art, "拆除", Action::Erase, 70., 28., soft, ink);
                        button(heading, art, "撤销", Action::Undo, 70., 28., soft, ink);
                    } else {
                        button(heading, art, "清空", Action::Clear, 62., 28., soft, ink);
                    }
                });
                if s.build {
                    dock.spawn(Node {
                        width: Val::Percent(100.),
                        flex_grow: 1.,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(10.),
                        ..row()
                    })
                    .with_children(|controls| {
                        button(
                            controls,
                            art,
                            "切换编程模式",
                            Action::Code,
                            170.,
                            58.,
                            soft,
                            ink,
                        );
                        label(controls, art, &s.message, 14., muted);
                    });
                } else {
                    dock.spawn(Node {
                        width: Val::Percent(100.),
                        height: Val::Px(42.),
                        min_height: Val::Px(42.),
                        column_gap: Val::Px(6.),
                        ..row()
                    })
                    .with_children(|sequence| {
                        for index in 0..s.work.program.len().max(8) {
                            if let Some(instruction) = s.work.program.get(index).copied() {
                                let (title, color) = cloud_command_style(instruction);
                                let accent = match instruction {
                                    Instruction::Place => Color::srgb(0.76, 0.42, 0.12),
                                    Instruction::Forward => Color::srgb(0.20, 0.54, 0.91),
                                    _ => ink,
                                };
                                cloud_action_tile(
                                    sequence,
                                    art,
                                    format!("{title} ×"),
                                    Action::Remove(index),
                                    color,
                                    accent,
                                    42.,
                                    1.,
                                    if s.work.program.len() > 8 { 10. } else { 15. },
                                );
                            } else {
                                sequence.spawn((
                                    Node {
                                        flex_basis: Val::Px(0.),
                                        flex_grow: 1.,
                                        min_width: Val::Px(0.),
                                        height: Val::Percent(100.),
                                        border: UiRect::all(Val::Px(1.)),
                                        ..default()
                                    },
                                    BorderColor(Color::srgb(0.84, 0.86, 0.82)),
                                    BorderRadius::all(Val::Px(9.)),
                                ));
                            }
                        }
                    });
                    dock.spawn(Node {
                        width: Val::Percent(100.),
                        height: Val::Px(48.),
                        min_height: Val::Px(48.),
                        column_gap: Val::Px(6.),
                        ..row()
                    })
                    .with_children(|controls| {
                        for instruction in [
                            Instruction::Place,
                            Instruction::Forward,
                            Instruction::Left,
                            Instruction::Right,
                            Instruction::Back,
                            Instruction::Jump,
                            Instruction::Wait,
                        ] {
                            let (title, color) = cloud_command_style(instruction);
                            cloud_action_tile(
                                controls,
                                art,
                                title,
                                Action::Add(instruction),
                                color,
                                ink,
                                48.,
                                1.,
                                15.,
                            );
                        }
                        cloud_action_tile(
                            controls,
                            art,
                            if running { "Ⅱ 暂停" } else { "▶ 运行" },
                            Action::Run,
                            green,
                            Color::WHITE,
                            48.,
                            1.3,
                            15.,
                        );
                    });
                }
            });
        });
}

fn cloud_command_style(instruction: Instruction) -> (&'static str, Color) {
    match instruction {
        Instruction::Place => ("+ 放木块", Color::srgb(1., 0.92, 0.75)),
        Instruction::Forward => ("↑ 前进", Color::srgb(0.82, 0.92, 1.)),
        Instruction::Left => ("左转", Color::srgb(0.83, 0.96, 0.86)),
        Instruction::Right => ("右转", Color::srgb(1., 0.86, 0.86)),
        Instruction::Back => ("↓ 后退", Color::srgb(0.90, 0.88, 1.)),
        Instruction::Jump => ("跳跃", Color::srgb(1., 0.88, 0.63)),
        Instruction::Wait => ("Ⅱ 停留", Color::srgb(0.90, 0.93, 0.95)),
    }
}
fn cloud_action_tile(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    title: impl Into<String>,
    action: Action,
    bg: Color,
    fg: Color,
    height: f32,
    grow: f32,
    font_size: f32,
) {
    parent
        .spawn((
            Button,
            action,
            ButtonTone(bg),
            Node {
                flex_basis: Val::Px(0.),
                flex_grow: grow,
                min_width: Val::Px(0.),
                height: Val::Px(height),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(bg),
            BorderRadius::all(Val::Px(10.)),
        ))
        .with_children(|p| label(p, art, title, font_size, fg));
}

fn magnet_ui(commands: &mut Commands, s: &Session, art: &Art) {
    if s.mode == GameMode::Island {
        island_builder_ui(commands, s, art);
        return;
    }
    let free_build = s.mode == GameMode::FreeBuild;
    let restaurant = s.mode == GameMode::CrystalGarden;
    let cloud_bridge = s.mode == GameMode::CloudBridge;
    let (
        frame,
        frame_edge,
        panel,
        panel_edge,
        accent,
        accent_text,
        soft_panel,
        heading,
        body,
        muted,
        tray_bg,
    ) = if cloud_bridge {
        (
            Color::srgb(0.035, 0.10, 0.22),
            Color::srgb(0.10, 0.72, 0.91),
            Color::srgb(0.06, 0.15, 0.29),
            Color::srgb(0.13, 0.55, 0.72),
            Color::srgb(0.18, 0.82, 0.94),
            Color::srgb(0.02, 0.12, 0.19),
            Color::srgb(0.10, 0.22, 0.35),
            Color::srgb(0.89, 0.96, 1.0),
            Color::srgb(0.70, 0.84, 0.93),
            Color::srgb(0.49, 0.69, 0.81),
            Color::srgb(0.055, 0.14, 0.26),
        )
    } else if restaurant {
        (
            Color::srgb(0.34, 0.22, 0.15),
            Color::srgb(0.67, 0.42, 0.25),
            Color::srgb(1.0, 0.96, 0.87),
            Color::srgb(0.83, 0.68, 0.48),
            Color::srgb(0.78, 0.39, 0.25),
            Color::WHITE,
            Color::srgb(0.92, 0.87, 0.73),
            Color::srgb(0.25, 0.20, 0.15),
            Color::srgb(0.38, 0.30, 0.22),
            Color::srgb(0.48, 0.42, 0.34),
            Color::srgb(0.91, 0.91, 0.78),
        )
    } else if free_build {
        (
            Color::srgb(0.88, 0.89, 0.87),
            Color::srgb(0.69, 0.73, 0.72),
            Color::srgb(0.98, 0.98, 0.96),
            Color::srgb(0.78, 0.81, 0.79),
            Color::srgb(0.18, 0.50, 0.49),
            Color::WHITE,
            Color::srgb(0.91, 0.93, 0.91),
            Color::srgb(0.18, 0.22, 0.22),
            Color::srgb(0.34, 0.39, 0.38),
            Color::srgb(0.48, 0.54, 0.52),
            Color::srgb(0.94, 0.95, 0.93),
        )
    } else {
        (
            Color::srgb(0.14, 0.40, 0.65),
            Color::srgb(0.30, 0.68, 0.87),
            Color::srgb(0.95, 0.98, 0.88),
            Color::srgb(0.48, 0.74, 0.56),
            Color::srgb(0.97, 0.72, 0.23),
            Color::srgb(0.22, 0.29, 0.22),
            Color::srgb(0.84, 0.94, 0.76),
            Color::srgb(0.14, 0.27, 0.24),
            Color::srgb(0.27, 0.39, 0.34),
            Color::srgb(0.40, 0.53, 0.45),
            Color::srgb(0.83, 0.94, 0.77),
        )
    };
    let active = s.runner.as_ref().and_then(|runner| {
        let instruction = if runner.faulted {
            runner.pc
        } else {
            runner.pc.saturating_sub(1)
        };
        (instruction < s.work.program.len() * s.work.repeat).then_some(instruction)
    });
    let total_stars: u8 = s.work.stars.iter().sum();
    let objective = if free_build {
        "自由搭建，没有关卡限制；作品会自动保存".to_owned()
    } else if restaurant || s.work.level == 5 {
        let (built, kinds) = s.work.creative_progress();
        if restaurant {
            format!("餐厅布置：搭建 {built} / 10 块 · 使用 {kinds} / 3 种材料")
        } else {
            format!("创作目标：搭建 {built} / 10 块 · 使用 {kinds} / 3 种材料")
        }
    } else {
        let total = game::LEVEL_CRYSTALS[s.work.level];
        format!(
            "收集星晶 {} / {}，再带机器人到达小旗",
            total.saturating_sub(s.work.world.crystals.len()),
            total
        )
    };

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        ))
        .with_children(|root| {
            // Each builder has a distinct visual language while sharing the same controls.
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(16.),
                    right: Val::Px(16.),
                    top: Val::Px(10.),
                    height: Val::Px(78.),
                    ..default()
                },
                BackgroundColor(frame),
                BorderColor(frame_edge),
                BorderRadius::all(Val::Px(22.)),
            ));
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(16.),
                    right: Val::Px(16.),
                    bottom: Val::Px(10.),
                    height: Val::Px(70.),
                    padding: UiRect::horizontal(Val::Px(16.)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                },
                BackgroundColor(frame),
                BorderColor(frame_edge),
                BorderRadius::all(Val::Px(22.)),
            ))
            .with_children(|footer| {
                footer
                    .spawn(Node {
                        width: Val::Px(390.),
                        max_width: Val::Percent(32.),
                        flex_shrink: 1.,
                        ..default()
                    })
                    .with_children(|p| {
                        label(p, art, &s.message, 15., body);
                    });
                footer.spawn(row()).with_children(|p| {
                    button(
                        p,
                        art,
                        "转视角",
                        Action::Rotate,
                        82.,
                        40.,
                        soft_panel,
                        heading,
                    );
                    button(
                        p,
                        art,
                        "视角回正",
                        Action::ResetView,
                        92.,
                        40.,
                        soft_panel,
                        heading,
                    );
                    button(
                        p,
                        art,
                        "放大 +",
                        Action::ZoomIn,
                        72.,
                        40.,
                        soft_panel,
                        heading,
                    );
                    label(
                        p,
                        art,
                        format!("{}%", (1600. / s.zoom).round() as i32),
                        14.,
                        accent,
                    );
                    button(
                        p,
                        art,
                        "缩小 −",
                        Action::ZoomOut,
                        72.,
                        40.,
                        soft_panel,
                        heading,
                    );
                });
                footer.spawn(row()).with_children(|p| {
                    if !free_build {
                        button(
                            p,
                            art,
                            "玩法",
                            Action::MagnetModes,
                            72.,
                            40.,
                            accent,
                            accent_text,
                        );
                        button(
                            p,
                            art,
                            "上一关",
                            Action::Previous,
                            88.,
                            40.,
                            soft_panel,
                            heading,
                        );
                        button(
                            p,
                            art,
                            "下一关 →",
                            Action::Next,
                            104.,
                            40.,
                            accent,
                            accent_text,
                        );
                    } else {
                        label(p, art, "自由创作 · 自动保存到当前档案", 14., body);
                    }
                });
            });

            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(26.),
                    right: Val::Px(26.),
                    top: Val::Px(18.),
                    height: Val::Px(60.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                },
            ))
            .with_children(|header| {
                header
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.),
                        ..default()
                    })
                    .with_children(|p| {
                        label(p, art, s.mode.title(), 29., heading);
                        label(p, art, s.mode.subtitle(), 12., body);
                    });
                header.spawn(row()).with_children(|p| {
                    button(
                        p,
                        art,
                        "小芽 · 6岁",
                        Action::Profile(0),
                        112.,
                        42.,
                        if s.save.active == 0 {
                            accent
                        } else {
                            soft_panel
                        },
                        if s.save.active == 0 {
                            accent_text
                        } else {
                            heading
                        },
                    );
                    button(
                        p,
                        art,
                        "小树 · 9岁",
                        Action::Profile(1),
                        112.,
                        42.,
                        if s.save.active == 1 {
                            accent
                        } else {
                            soft_panel
                        },
                        if s.save.active == 1 {
                            accent_text
                        } else {
                            heading
                        },
                    );
                    button(
                        p,
                        art,
                        "保存作品",
                        Action::Save,
                        108.,
                        42.,
                        soft_panel,
                        heading,
                    );
                    button(p, art, "游戏库", Action::Library, 92., 42., panel, body);
                });
            });

            // Left seed tray: each material remains directly selectable in build mode.
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(18.),
                    top: Val::Px(108.),
                    bottom: Val::Px(92.),
                    width: Val::Px(304.),
                    padding: UiRect::all(Val::Px(14.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.),
                    ..default()
                },
                BackgroundColor(tray_bg),
                BorderColor(accent),
                BorderRadius::all(Val::Px(22.)),
            ))
            .with_children(|tray| {
                label(
                    tray,
                    art,
                    if restaurant {
                        "餐厅装饰材料"
                    } else if cloud_bridge {
                        "桥梁工程材料"
                    } else if free_build {
                        "创作材料"
                    } else {
                        "岛屿积木材料"
                    },
                    23.,
                    heading,
                );
                label(
                    tray,
                    art,
                    if restaurant {
                        "选取材料，布置厨房与客席"
                    } else if cloud_bridge {
                        "搭建桥面与支撑结构"
                    } else {
                        "选择材料，再点场景放置"
                    },
                    13.,
                    muted,
                );
                let materials = build_materials();
                for pair in materials.chunks(2) {
                    tray.spawn(row()).with_children(|cards| {
                        for &(material, color) in pair {
                            let selected = s.material == material && !s.erase;
                            button(
                                cards,
                                art,
                                format!(
                                    "{} {}",
                                    if selected { "✓" } else { "◆" },
                                    material.label()
                                ),
                                Action::Material(material),
                                126.,
                                48.,
                                if selected { accent } else { color },
                                if selected { accent_text } else { heading },
                            );
                        }
                    });
                }
                tray.spawn(Node {
                    flex_grow: 1.,
                    min_height: Val::Px(4.),
                    ..default()
                });
                tray.spawn(row()).with_children(|p| {
                    button(
                        p,
                        art,
                        if s.erase { "拆除中" } else { "拆除" },
                        Action::Erase,
                        126.,
                        42.,
                        if s.erase {
                            Color::srgb(1., 0.75, 0.65)
                        } else {
                            soft_panel
                        },
                        heading,
                    );
                    button(p, art, "撤销", Action::Undo, 126., 42., soft_panel, heading);
                });
            });

            // A compact mission card floats above the open 3D play space.
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(31.),
                    top: Val::Px(108.),
                    width: Val::Percent(36.),
                    padding: UiRect::axes(Val::Px(18.), Val::Px(12.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.),
                    ..default()
                },
                BackgroundColor(panel),
                BorderColor(panel_edge),
                BorderRadius::all(Val::Px(20.)),
            ))
            .with_children(|card| {
                if free_build {
                    label(card, art, "自由创作", 24., heading);
                } else {
                    label(
                        card,
                        art,
                        format!(
                            "关卡 {} · {}",
                            s.work.level + 1,
                            game::LEVEL_NAMES[s.work.level]
                        ),
                        24.,
                        heading,
                    );
                }
                label(card, art, objective.clone(), 15., accent);
                if !free_build && !restaurant {
                    label(
                        card,
                        art,
                        format!("星星 {total_stars} / 18     探索 {}/6", s.work.level + 1),
                        13.,
                        muted,
                    );
                }
            });

            // Right seed packet becomes the coding deck; every existing action is kept.
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(18.),
                    top: Val::Px(108.),
                    bottom: Val::Px(92.),
                    width: Val::Px(356.),
                    padding: UiRect::all(Val::Px(14.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(7.),
                    ..default()
                },
                BackgroundColor(panel),
                BorderColor(panel_edge),
                BorderRadius::all(Val::Px(22.)),
            ))
            .with_children(|deck| {
                if free_build {
                    label(deck, art, "搭建工具", 23., heading);
                    label(deck, art, "没有终点，尽情组合方块", 14., muted);
                    button(
                        deck,
                        art,
                        "作品已自动保存",
                        Action::Save,
                        322.,
                        42.,
                        accent,
                        accent_text,
                    );
                    deck.spawn(row()).with_children(|p| {
                        button(
                            p,
                            art,
                            "转视角",
                            Action::Rotate,
                            154.,
                            42.,
                            soft_panel,
                            heading,
                        );
                        button(
                            p,
                            art,
                            "视角回正",
                            Action::ResetView,
                            154.,
                            42.,
                            soft_panel,
                            heading,
                        );
                    });
                    deck.spawn(row()).with_children(|p| {
                        button(
                            p,
                            art,
                            "放大 +",
                            Action::ZoomIn,
                            100.,
                            42.,
                            soft_panel,
                            heading,
                        );
                        button(
                            p,
                            art,
                            "缩小 −",
                            Action::ZoomOut,
                            100.,
                            42.,
                            soft_panel,
                            heading,
                        );
                        label(
                            p,
                            art,
                            format!("{}%", (1600. / s.zoom).round() as i32),
                            14.,
                            accent,
                        );
                    });
                    label(deck, art, &s.message, 15., muted);
                    return;
                }

                if restaurant {
                    label(deck, art, "餐厅布置台", 23., heading);
                    label(deck, art, "用木块安排座位，用绿植点亮空间", 14., muted);
                    button(
                        deck,
                        art,
                        "保存餐厅布置",
                        Action::Save,
                        322.,
                        42.,
                        accent,
                        accent_text,
                    );
                    deck.spawn(row()).with_children(|p| {
                        button(
                            p,
                            art,
                            "转视角",
                            Action::Rotate,
                            154.,
                            42.,
                            soft_panel,
                            heading,
                        );
                        button(
                            p,
                            art,
                            "视角回正",
                            Action::ResetView,
                            154.,
                            42.,
                            soft_panel,
                            heading,
                        );
                    });
                    deck.spawn(row()).with_children(|p| {
                        button(
                            p,
                            art,
                            "放大 +",
                            Action::ZoomIn,
                            100.,
                            42.,
                            soft_panel,
                            heading,
                        );
                        button(
                            p,
                            art,
                            "缩小 −",
                            Action::ZoomOut,
                            100.,
                            42.,
                            soft_panel,
                            heading,
                        );
                        label(
                            p,
                            art,
                            format!("{}%", (1600. / s.zoom).round() as i32),
                            14.,
                            accent,
                        );
                    });
                    label(deck, art, objective, 15., accent);
                    label(deck, art, &s.message, 14., muted);
                    return;
                }

                deck.spawn(row()).with_children(|p| {
                    button(
                        p,
                        art,
                        "搭建",
                        Action::Build,
                        154.,
                        40.,
                        if s.build { accent } else { soft_panel },
                        if s.build { accent_text } else { heading },
                    );
                    button(
                        p,
                        art,
                        "编程",
                        Action::Code,
                        154.,
                        40.,
                        if !s.build { accent } else { soft_panel },
                        if !s.build { accent_text } else { heading },
                    );
                });
                deck.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                })
                .with_children(|p| {
                    label(p, art, "我的指令", 21., heading);
                    button(
                        p,
                        art,
                        "示范路线",
                        Action::GuideRoute,
                        104.,
                        34.,
                        accent,
                        accent_text,
                    );
                    button(p, art, "清空", Action::Clear, 58., 34., soft_panel, heading);
                });
                button(
                    deck,
                    art,
                    format!("重复 {} 次   ＋", s.work.repeat),
                    Action::Repeat,
                    322.,
                    38.,
                    accent,
                    accent_text,
                );
                button(
                    deck,
                    art,
                    format!(
                        "循环后再前进：{}",
                        if s.work.finish_forward { "开" } else { "关" }
                    ),
                    Action::Finish,
                    322.,
                    32.,
                    soft_panel,
                    heading,
                );
                if s.work.program.is_empty() {
                    label(deck, art, "从下方选指令卡，编排机器人的路线", 13., muted);
                } else {
                    for pair_start in (0..s.work.program.len()).step_by(2) {
                        deck.spawn(row()).with_children(|cards| {
                            for index in pair_start..(pair_start + 2).min(s.work.program.len()) {
                                let instruction = s.work.program[index];
                                let is_current = active.is_some_and(|n| {
                                    !s.work.program.is_empty() && n % s.work.program.len() == index
                                });
                                let color = if is_current {
                                    Color::srgb(1., 0.80, 0.40)
                                } else {
                                    match instruction {
                                        Instruction::Place => Color::srgb(0.73, 0.85, 0.94),
                                        Instruction::Forward | Instruction::Back => {
                                            Color::srgb(0.79, 0.88, 0.66)
                                        }
                                        Instruction::Jump => Color::srgb(0.98, 0.78, 0.40),
                                        Instruction::Wait => Color::srgb(0.84, 0.84, 0.90),
                                        _ => Color::srgb(0.87, 0.80, 0.95),
                                    }
                                };
                                button(
                                    cards,
                                    art,
                                    format!("{}  {}  ×", index + 1, instruction.label()),
                                    Action::Remove(index),
                                    154.,
                                    34.,
                                    color,
                                    heading,
                                );
                            }
                        });
                    }
                }
                for ops in [
                    [Instruction::Place, Instruction::Forward],
                    [Instruction::Left, Instruction::Right],
                    [Instruction::Back, Instruction::Jump],
                    [Instruction::Wait, Instruction::Wait],
                ] {
                    deck.spawn(row()).with_children(|p| {
                        for instruction in ops {
                            button(
                                p,
                                art,
                                format!("＋ {}", instruction.label()),
                                Action::Add(instruction),
                                154.,
                                35.,
                                soft_panel,
                                heading,
                            );
                        }
                    });
                }
                deck.spawn(Node {
                    flex_grow: 1.,
                    min_height: Val::Px(0.),
                    ..default()
                });
                let running = s.runner.as_ref().is_some_and(|runner| runner.running);
                button(
                    deck,
                    art,
                    if running {
                        "Ⅱ  暂停"
                    } else {
                        "▶  运行"
                    },
                    Action::Run,
                    322.,
                    50.,
                    accent,
                    accent_text,
                );
                deck.spawn(row()).with_children(|p| {
                    button(p, art, "单步", Action::Step, 154., 40., soft_panel, heading);
                    button(
                        p,
                        art,
                        "复位",
                        Action::Reset,
                        154.,
                        40.,
                        soft_panel,
                        heading,
                    );
                });
            });
        });
}

fn island_score_stars(parent: &mut ChildSpawnerCommands, art: &Art, earned: u8, size: f32) {
    for index in 0..3 {
        parent.spawn((
            Node {
                width: Val::Px(size),
                height: Val::Px(size),
                ..default()
            },
            ImageNode::new(if index < earned {
                art.island_goal_star.clone()
            } else {
                art.island_star_empty.clone()
            }),
        ));
    }
}

fn island_material_card(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    material: Material,
    selected: bool,
    width: f32,
    height: f32,
) {
    let index = match material {
        Material::Grass => 0,
        Material::Wood => 1,
        Material::Stone => 2,
        Material::Crystal => 3,
        _ => return,
    };
    let x = (index % 2) as f32 * 627.;
    let y = (index / 2) as f32 * 627.;
    let mut icon = ImageNode::new(art.island_materials.clone());
    icon.rect = Some(Rect::new(x, y, x + 627., y + 627.));
    icon.image_mode = NodeImageMode::Stretch;
    let tone = if selected {
        Color::srgb(0.76, 0.89, 1.)
    } else {
        Color::WHITE
    };
    parent
        .spawn((
            Button,
            ButtonTone(tone),
            Action::Material(material),
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                min_height: Val::Px(height),
                flex_shrink: 0.,
                border: UiRect::all(Val::Px(if selected { 3. } else { 1. })),
                padding: UiRect::all(Val::Px(3.)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(tone),
            BorderColor(if selected {
                Color::srgb(0.11, 0.51, 0.98)
            } else {
                Color::srgb(0.87, 0.90, 0.91)
            }),
            BorderRadius::all(Val::Px(15.)),
        ))
        .with_children(|card| {
            card.spawn((
                Node {
                    width: Val::Px(height - 28.),
                    height: Val::Px(height - 28.),
                    ..default()
                },
                icon,
            ));
            label(
                card,
                art,
                material.label(),
                if height < 70. { 12. } else { 16. },
                Color::srgb(0.05, 0.20, 0.30),
            );
        });
}

fn island_command_card(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    instruction: Instruction,
    icon: &str,
    title: &str,
    width: f32,
    height: f32,
    background: Color,
    accent: Color,
) {
    parent
        .spawn((
            Button,
            ButtonTone(background),
            Action::Add(instruction),
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                min_height: Val::Px(height),
                flex_shrink: 0.,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(2.),
                border: UiRect::all(Val::Px(1.)),
                ..default()
            },
            BackgroundColor(background),
            BorderColor(accent),
            BorderRadius::all(Val::Px(17.)),
        ))
        .with_children(|card| {
            if instruction == Instruction::Place {
                let mut image = ImageNode::new(art.island_materials.clone());
                image.rect = Some(Rect::new(627., 0., 1254., 627.));
                image.image_mode = NodeImageMode::Stretch;
                let size = if height < 70. { 27. } else { 36. };
                card.spawn((
                    Node {
                        width: Val::Px(size),
                        height: Val::Px(size),
                        ..default()
                    },
                    image,
                ));
            } else {
                label(
                    card,
                    art,
                    icon,
                    if height < 70. { 28. } else { 36. },
                    accent,
                );
            }
            label(
                card,
                art,
                title,
                if height < 70. { 13. } else { 16. },
                Color::srgb(0.06, 0.20, 0.28),
            );
        });
}

fn island_run_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    running: bool,
    width: f32,
    height: f32,
) {
    let green = Color::srgb(0.03, 0.72, 0.41);
    parent
        .spawn((
            Button,
            ButtonTone(green),
            Action::Run,
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                min_height: Val::Px(height),
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(green),
            BorderRadius::all(Val::Px(height * 0.42)),
        ))
        .with_children(|button| {
            label(
                button,
                art,
                if running {
                    "Ⅱ  暂停"
                } else {
                    "▶  运行"
                },
                if height < 70. { 19. } else { 24. },
                Color::WHITE,
            );
        });
}

fn free_build_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    compact: bool,
    width: f32,
    height: f32,
) {
    let ink = Color::srgb(0.23, 0.12, 0.07);
    let panel = Color::srgba(1.0, 0.985, 0.945, 0.96);
    let soft = Color::srgb(0.96, 0.91, 0.82);
    let muted_green = Color::srgb(0.17, 0.54, 0.31);
    let bar_height = if compact { 40. } else { 50. };
    let portrait = width < height;
    let chip = if compact {
        34.
    } else if portrait {
        42.
    } else {
        46.
    };
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        ))
        .with_children(|root| {
            // 悬浮标题：只有左上角一小块，画布不被遮挡。
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(18.),
                    top: Val::Px(14.),
                    height: Val::Px(bar_height),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(8.),
                    ..row()
                },
            ))
            .with_children(|header| {
                button(
                    header,
                    art,
                    "←",
                    Action::Library,
                    bar_height,
                    bar_height,
                    panel,
                    ink,
                );
                header
                    .spawn((
                        Node {
                            height: Val::Px(bar_height),
                            padding: UiRect::horizontal(Val::Px(12.)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(9.),
                            ..row()
                        },
                        BackgroundColor(panel),
                        BorderRadius::all(Val::Px(16.)),
                    ))
                    .with_children(|brand| {
                        let mut icon = ImageNode::new(art.island_materials.clone());
                        icon.rect = Some(Rect::new(0., 0., 627., 627.));
                        brand.spawn((
                            Node {
                                width: Val::Px(if compact { 24. } else { 32. }),
                                height: Val::Px(if compact { 24. } else { 32. }),
                                ..default()
                            },
                            icon,
                        ));
                        label(
                            brand,
                            art,
                            "自由搭建工坊",
                            if compact { 16. } else { 21. },
                            ink,
                        );
                    });
            });

            // 悬浮状态：右上角一枚小胶囊。
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(18.),
                    top: Val::Px(14.),
                    height: Val::Px(bar_height),
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.),
                    padding: UiRect::horizontal(Val::Px(14.)),
                    ..row()
                },
                BackgroundColor(panel),
                BorderRadius::all(Val::Px(16.)),
            ))
            .with_children(|status| {
                label(
                    status,
                    art,
                    format!("{} 块", s.work.world.blocks.len()),
                    if compact { 13. } else { 16. },
                    ink,
                );
                label(
                    status,
                    art,
                    if compact { "已保存" } else { "自动保存" },
                    if compact { 13. } else { 16. },
                    muted_green,
                );
                button(
                    status,
                    art,
                    if compact {
                        "示范".to_owned()
                    } else {
                        format!("示范：{}", ["小屋", "桥梁", "街区"][s.free_build_demo % 3])
                    },
                    Action::FreeBuildDemo,
                    if compact { 52. } else { 108. },
                    bar_height - 8.,
                    Color::srgb(0.78, 0.89, 0.76),
                    ink,
                );
            });

            // Portrait uses two rows so every material and tool stays on screen.
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(if portrait { 8. } else { 0. }),
                right: Val::Px(if portrait { 8. } else { 0. }),
                bottom: Val::Px(10.),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexEnd,
                flex_direction: if portrait {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                ..default()
            })
            .with_children(|center| {
                center
                    .spawn((
                        WorldInputBlocker,
                        Node {
                            width: if portrait {
                                Val::Percent(100.)
                            } else {
                                Val::Auto
                            },
                            padding: UiRect::all(Val::Px(if compact { 6. } else { 10. })),
                            column_gap: Val::Px(if compact {
                                5.
                            } else if portrait {
                                4.
                            } else {
                                8.
                            }),
                            row_gap: Val::Px(if portrait { 5. } else { 0. }),
                            align_items: AlignItems::Center,
                            flex_wrap: if portrait {
                                FlexWrap::Wrap
                            } else {
                                FlexWrap::NoWrap
                            },
                            justify_content: JustifyContent::Center,
                            max_width: if portrait { Val::Px(524.) } else { Val::Auto },
                            ..row()
                        },
                        BackgroundColor(panel),
                        BorderRadius::all(Val::Px(if compact { 20. } else { 28. })),
                    ))
                    .with_children(|bar| {
                        for &(material, color) in build_materials().iter() {
                            let selected = s.material == material && !s.erase;
                            let tone = if selected {
                                Color::srgb(1., 0.92, 0.72)
                            } else {
                                Color::WHITE
                            };
                            bar.spawn((
                                Button,
                                ButtonTone(tone),
                                Action::Material(material),
                                Node {
                                    width: Val::Px(chip),
                                    height: Val::Px(chip),
                                    min_height: Val::Px(chip),
                                    flex_shrink: 0.,
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    border: UiRect::all(Val::Px(if selected { 2.5 } else { 1. })),
                                    ..default()
                                },
                                BackgroundColor(tone),
                                BorderColor(if selected {
                                    Color::srgb(0.95, 0.55, 0.10)
                                } else {
                                    Color::srgb(0.87, 0.90, 0.91)
                                }),
                                BorderRadius::all(Val::Px(if compact { 10. } else { 13. })),
                            ))
                            .with_children(|cell| {
                                let swatch = chip * 0.5;
                                if let Some(rect) = free_material_icon(material) {
                                    let mut icon = ImageNode::new(art.island_materials.clone());
                                    icon.rect = Some(rect);
                                    icon.image_mode = NodeImageMode::Stretch;
                                    cell.spawn((
                                        Node {
                                            width: Val::Px(swatch),
                                            height: Val::Px(swatch),
                                            ..default()
                                        },
                                        icon,
                                    ));
                                } else {
                                    cell.spawn((
                                        Node {
                                            width: Val::Px(swatch),
                                            height: Val::Px(swatch),
                                            ..default()
                                        },
                                        BackgroundColor(color),
                                        BorderRadius::all(Val::Px(swatch * 0.3)),
                                    ));
                                }
                                label(
                                    cell,
                                    art,
                                    material.label(),
                                    if compact { 10. } else { 12. },
                                    Color::srgb(0.05, 0.20, 0.30),
                                );
                            });
                        }
                        bar.spawn((
                            Node {
                                width: Val::Px(1.5),
                                height: Val::Px(chip),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.6, 0.5, 0.35, 0.4)),
                        ));
                        if portrait {
                            bar.spawn(Node {
                                width: Val::Percent(100.),
                                height: Val::Px(0.),
                                flex_shrink: 0.,
                                ..default()
                            });
                        }
                        let tw = if compact { 46. } else { 62. };
                        let th = if compact { 34. } else { 44. };
                        button(
                            bar,
                            art,
                            "搭建",
                            Action::Build,
                            tw,
                            th,
                            if !s.erase {
                                Color::srgb(1., 0.92, 0.75)
                            } else {
                                soft
                            },
                            ink,
                        );
                        button(
                            bar,
                            art,
                            "拆除",
                            Action::Erase,
                            tw,
                            th,
                            if s.erase {
                                Color::srgb(1., 0.82, 0.82)
                            } else {
                                soft
                            },
                            ink,
                        );
                        button(bar, art, "撤销", Action::Undo, tw, th, soft, ink);
                        button(
                            bar,
                            art,
                            "清空",
                            Action::ClearFreeBuild,
                            tw,
                            th,
                            Color::srgb(0.91, 0.85, 1.),
                            ink,
                        );
                    });
            });

            // 右下角视角球：俯瞰 / 旋转 / 回正 / 缩放，一列小圆钮。
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(14.),
                    bottom: Val::Px(if portrait {
                        145.
                    } else if compact {
                        62.
                    } else {
                        16.
                    }),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(if compact { 5. } else { 7. }),
                    ..default()
                },
            ))
            .with_children(|view| {
                let vw = if portrait {
                    52.
                } else if compact {
                    38.
                } else {
                    46.
                };
                let glass = Color::srgba(1.0, 0.985, 0.945, 0.92);
                let top_active = s.pitch > 1.2;
                button(
                    view,
                    art,
                    "俯瞰",
                    Action::ToggleFreeBuildTop,
                    vw,
                    vw,
                    if top_active {
                        Color::srgb(0.62, 0.83, 0.87)
                    } else {
                        glass
                    },
                    ink,
                );
                button(view, art, "旋转", Action::Rotate, vw, vw, glass, ink);
                button(view, art, "回正", Action::ResetView, vw, vw, glass, ink);
                button(view, art, "+", Action::ZoomIn, vw, vw, glass, ink);
                button(view, art, "−", Action::ZoomOut, vw, vw, glass, ink);
            });
        });
}

/// The material atlas only paints the four classic blocks; the rest of the
/// palette falls back to colored swatches.
fn free_material_icon(material: Material) -> Option<Rect> {
    let index = match material {
        Material::Grass => 0,
        Material::Wood => 1,
        Material::Stone => 2,
        Material::Crystal => 3,
        _ => return None,
    };
    let x = (index % 2) as f32 * 627.;
    let y = (index / 2) as f32 * 627.;
    Some(Rect::new(x, y, x + 627., y + 627.))
}

fn island_builder_ui(commands: &mut Commands, s: &Session, art: &Art) {
    let ink = Color::srgb(0.23, 0.12, 0.07);
    let muted = Color::srgb(0.48, 0.37, 0.29);
    let panel = Color::srgba(1.0, 0.985, 0.945, 0.96);
    let soft = Color::srgb(0.96, 0.91, 0.82);
    let running = s.runner.as_ref().is_some_and(|runner| runner.running);
    let primary = &build_materials()[..4];
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        ))
        .with_children(|root| {
            // The approved design uses separate title and star plaques above the scene.
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(18.),
                    right: Val::Px(18.),
                    top: Val::Px(14.),
                    height: Val::Px(58.),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                },
            ))
            .with_children(|header| {
                header.spawn(row()).with_children(|left| {
                    button(left, art, "←", Action::Library, 54., 54., panel, ink);
                    left.spawn((
                        Node {
                            height: Val::Px(54.),
                            padding: UiRect::horizontal(Val::Px(12.)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(10.),
                            ..row()
                        },
                        BackgroundColor(panel),
                        BorderRadius::all(Val::Px(18.)),
                    ))
                    .with_children(|brand| {
                        let mut icon = ImageNode::new(art.island_materials.clone());
                        icon.rect = Some(Rect::new(0., 0., 627., 627.));
                        brand.spawn((
                            Node {
                                width: Val::Px(40.),
                                height: Val::Px(40.),
                                ..default()
                            },
                            icon,
                        ));
                        label(brand, art, "磁力小岛", 25., ink);
                        label(
                            brand,
                            art,
                            format!(
                                "  {}  {}/6",
                                game::LEVEL_NAMES[s.work.level]
                                    .split('·')
                                    .next()
                                    .unwrap_or("关卡")
                                    .trim(),
                                s.work.level + 1
                            ),
                            16.,
                            muted,
                        );
                    });
                });
                header.spawn(row()).with_children(|right| {
                    right
                        .spawn((
                            Node {
                                height: Val::Px(54.),
                                padding: UiRect::horizontal(Val::Px(18.)),
                                align_items: AlignItems::Center,
                                ..row()
                            },
                            BackgroundColor(panel),
                            BorderRadius::all(Val::Px(18.)),
                        ))
                        .with_children(|score| {
                            island_score_stars(score, art, s.work.stars[s.work.level], 36.);
                        });
                    button(
                        right,
                        art,
                        "...",
                        Action::ToggleIslandMenu,
                        66.,
                        54.,
                        panel,
                        ink,
                    );
                });
            });
            if s.island_menu_open {
                root.spawn((
                    WorldInputBlocker,
                    GlobalZIndex(30),
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(18.),
                        top: Val::Px(78.),
                        width: Val::Px(180.),
                        padding: UiRect::all(Val::Px(10.)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(7.),
                        ..default()
                    },
                    BackgroundColor(panel),
                    BorderRadius::all(Val::Px(18.)),
                ))
                .with_children(|menu| {
                    button(menu, art, "下一关", Action::Next, 160., 40., soft, ink);
                    button(menu, art, "保存进度", Action::Save, 160., 40., soft, ink);
                    button(
                        menu,
                        art,
                        if s.island_3d_view {
                            "插画视角"
                        } else {
                            "立体视角"
                        },
                        Action::ToggleIslandView,
                        160.,
                        40.,
                        soft,
                        ink,
                    );
                });
            }

            // The four bridge materials are the large, direct choices from the concept.
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(18.),
                    top: Val::Px(104.),
                    width: Val::Px(294.),
                    height: Val::Px(if s.island_3d_view { 522. } else { 326. }),
                    padding: UiRect::all(Val::Px(14.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.),
                    ..default()
                },
                BackgroundColor(panel),
                BorderRadius::all(Val::Px(24.)),
            ))
            .with_children(|tray| {
                label(tray, art, "选择材料 · 搭建磁力桥", 19., ink);
                for pair in primary.chunks(2) {
                    tray.spawn(row()).with_children(|cards| {
                        for &(material, _) in pair {
                            let selected = s.material == material && !s.erase;
                            island_material_card(
                                cards,
                                art,
                                material,
                                selected,
                                126.,
                                if s.island_3d_view { 92. } else { 120. },
                            );
                        }
                    });
                }
                if s.island_3d_view {
                    label(tray, art, "点岛上的方块表面放置", 13., muted);
                    for pair in build_materials()[4..].chunks(3) {
                        tray.spawn(row()).with_children(|cards| {
                            for &(material, color) in pair {
                                let selected = s.material == material && !s.erase;
                                button(
                                    cards,
                                    art,
                                    material.label(),
                                    Action::Material(material),
                                    80.,
                                    34.,
                                    if selected { soft } else { color },
                                    ink,
                                );
                            }
                        });
                    }
                    tray.spawn(Node {
                        flex_grow: 1.,
                        ..default()
                    });
                    tray.spawn(row()).with_children(|actions| {
                        button(
                            actions,
                            art,
                            if s.erase { "✓ 拆除" } else { "拆除" },
                            Action::Erase,
                            126.,
                            42.,
                            soft,
                            ink,
                        );
                        button(actions, art, "缩放 +", Action::ZoomIn, 64., 42., soft, ink);
                        button(actions, art, "−", Action::ZoomOut, 48., 42., soft, ink);
                    });
                    tray.spawn(row()).with_children(|tools| {
                        button(
                            tools,
                            art,
                            format!("重复 {}", s.work.repeat),
                            Action::Repeat,
                            80.,
                            30.,
                            soft,
                            ink,
                        );
                        button(tools, art, "单步", Action::Step, 56., 30., soft, ink);
                        button(tools, art, "复位", Action::Reset, 56., 30., soft, ink);
                    });
                    tray.spawn(row()).with_children(|tools| {
                        button(tools, art, "搭建", Action::Build, 80., 30., soft, ink);
                        button(tools, art, "检查", Action::BuilderTest, 80., 30., soft, ink);
                    });
                }
            });

            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(18.),
                    right: Val::Px(18.),
                    bottom: Val::Px(12.),
                    height: Val::Px(139.),
                    padding: UiRect::all(Val::Px(14.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.),
                    ..default()
                },
                BackgroundColor(panel),
                BorderRadius::all(Val::Px(24.)),
            ))
            .with_children(|dock| {
                dock.spawn(row()).with_children(|heading| {
                    label(heading, art, "编写行动 · 让机器人到达星星", 19., ink);
                    if !s.work.program.is_empty() {
                        label(
                            heading,
                            art,
                            format!("  ·  已编排 {} 步  ·  {}", s.work.program.len(), s.message),
                            13.,
                            muted,
                        );
                    }
                });
                dock.spawn(row()).with_children(|controls| {
                    for (op, icon, title, color, accent) in [
                        (
                            Instruction::Place,
                            "+",
                            "放木块",
                            Color::srgb(1.0, 0.92, 0.75),
                            Color::srgb(0.76, 0.42, 0.12),
                        ),
                        (
                            Instruction::Forward,
                            "↑",
                            "前进",
                            Color::srgb(0.82, 0.92, 1.0),
                            Color::srgb(0.12, 0.49, 0.88),
                        ),
                        (
                            Instruction::Left,
                            "←",
                            "左转",
                            Color::srgb(0.83, 0.96, 0.86),
                            Color::srgb(0.09, 0.58, 0.31),
                        ),
                        (
                            Instruction::Right,
                            "→",
                            "右转",
                            Color::srgb(1.0, 0.86, 0.86),
                            Color::srgb(0.84, 0.22, 0.25),
                        ),
                    ] {
                        island_command_card(
                            controls, art, op, icon, title, 185., 76., color, accent,
                        );
                    }
                    controls.spawn((
                        Node {
                            width: Val::Px(20.),
                            height: Val::Px(54.),
                            border: UiRect::left(Val::Px(1.)),
                            ..default()
                        },
                        BorderColor(Color::srgb(0.75, 0.82, 0.85)),
                    ));
                    button(controls, art, "↶  撤销", Action::Undo, 108., 76., soft, ink);
                    controls.spawn(Node {
                        flex_grow: 1.,
                        ..default()
                    });
                    island_run_button(controls, art, running, 190., 76.);
                });
            });
        });
}

fn island_compact_ui(commands: &mut Commands, s: &Session, art: &Art) {
    let ink = Color::srgb(0.23, 0.12, 0.07);
    let panel = Color::srgba(1.0, 0.985, 0.945, 0.96);
    let soft = Color::srgb(0.96, 0.91, 0.82);
    let running = s.runner.as_ref().is_some_and(|runner| runner.running);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(8.),
                    right: Val::Px(8.),
                    top: Val::Px(6.),
                    height: Val::Px(52.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                },
            ))
            .with_children(|bar| {
                bar.spawn(row()).with_children(|p| {
                    button(p, art, "←", Action::Library, 44., 48., panel, ink);
                    p.spawn((
                        Node {
                            height: Val::Px(48.),
                            padding: UiRect::horizontal(Val::Px(9.)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(7.),
                            ..row()
                        },
                        BackgroundColor(panel),
                        BorderRadius::all(Val::Px(16.)),
                    ))
                    .with_children(|brand| {
                        let mut icon = ImageNode::new(art.island_materials.clone());
                        icon.rect = Some(Rect::new(0., 0., 627., 627.));
                        brand.spawn((
                            Node {
                                width: Val::Px(30.),
                                height: Val::Px(30.),
                                ..default()
                            },
                            icon,
                        ));
                        label(brand, art, "磁力小岛", 20., ink);
                        label(brand, art, format!("{}/6", s.work.level + 1), 14., ink);
                    });
                });
                bar.spawn(row()).with_children(|p| {
                    p.spawn((
                        Node {
                            height: Val::Px(48.),
                            padding: UiRect::horizontal(Val::Px(10.)),
                            align_items: AlignItems::Center,
                            ..row()
                        },
                        BackgroundColor(panel),
                        BorderRadius::all(Val::Px(16.)),
                    ))
                    .with_children(|score| {
                        island_score_stars(score, art, s.work.stars[s.work.level], 28.);
                    });
                    button(
                        p,
                        art,
                        "...",
                        Action::ToggleIslandMenu,
                        58.,
                        48.,
                        panel,
                        ink,
                    );
                });
            });
            if s.island_menu_open {
                root.spawn((
                    WorldInputBlocker,
                    GlobalZIndex(30),
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(8.),
                        top: Val::Px(64.),
                        width: Val::Px(146.),
                        padding: UiRect::all(Val::Px(8.)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.),
                        ..default()
                    },
                    BackgroundColor(panel),
                    BorderRadius::all(Val::Px(16.)),
                ))
                .with_children(|menu| {
                    button(menu, art, "下一关", Action::Next, 130., 34., soft, ink);
                    button(menu, art, "保存进度", Action::Save, 130., 34., soft, ink);
                    button(
                        menu,
                        art,
                        if s.island_3d_view {
                            "插画视角"
                        } else {
                            "立体视角"
                        },
                        Action::ToggleIslandView,
                        130.,
                        34.,
                        soft,
                        ink,
                    );
                });
            }
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(8.),
                    top: Val::Px(72.),
                    width: Val::Px(206.),
                    height: Val::Px(if s.island_3d_view { 448. } else { 255. }),
                    padding: UiRect::all(Val::Px(8.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.),
                    ..default()
                },
                BackgroundColor(panel),
                BorderRadius::all(Val::Px(17.)),
            ))
            .with_children(|tray| {
                label(tray, art, "搭建磁力桥", 16., ink);
                for pair in build_materials()[..4].chunks(2) {
                    tray.spawn(row()).with_children(|cards| {
                        for &(material, _) in pair {
                            let selected = s.material == material && !s.erase;
                            island_material_card(
                                cards,
                                art,
                                material,
                                selected,
                                90.,
                                if s.island_3d_view { 56. } else { 91. },
                            );
                        }
                    });
                }
                if s.island_3d_view {
                    for pair in build_materials()[4..].chunks(3) {
                        tray.spawn(row()).with_children(|cards| {
                            for &(material, color) in pair {
                                let selected = s.material == material && !s.erase;
                                button(
                                    cards,
                                    art,
                                    material.label(),
                                    Action::Material(material),
                                    58.,
                                    30.,
                                    if selected { soft } else { color },
                                    ink,
                                );
                            }
                        });
                    }
                    tray.spawn(Node {
                        flex_grow: 1.,
                        ..default()
                    });
                    tray.spawn(row()).with_children(|p| {
                        button(
                            p,
                            art,
                            if s.erase { "✓ 拆除" } else { "拆除" },
                            Action::Erase,
                            90.,
                            36.,
                            soft,
                            ink,
                        );
                        button(p, art, "缩放 +", Action::ZoomIn, 90., 36., soft, ink);
                    });
                    tray.spawn(row()).with_children(|p| {
                        button(
                            p,
                            art,
                            format!("重复 {}", s.work.repeat),
                            Action::Repeat,
                            62.,
                            29.,
                            soft,
                            ink,
                        );
                        button(p, art, "单步", Action::Step, 55., 29., soft, ink);
                        button(p, art, "复位", Action::Reset, 55., 29., soft, ink);
                    });
                    tray.spawn(row()).with_children(|p| {
                        button(p, art, "搭建", Action::Build, 62., 29., soft, ink);
                        button(p, art, "检查", Action::BuilderTest, 80., 29., soft, ink);
                    });
                }
            });
            root.spawn((
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(8.),
                    right: Val::Px(8.),
                    bottom: Val::Px(6.),
                    height: Val::Px(112.),
                    padding: UiRect::all(Val::Px(8.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.),
                    ..default()
                },
                BackgroundColor(panel),
                BorderRadius::all(Val::Px(17.)),
            ))
            .with_children(|dock| {
                label(
                    dock,
                    art,
                    format!(
                        "编写行动 · 让机器人到达星星{}",
                        if s.work.program.is_empty() {
                            String::new()
                        } else {
                            format!("  ·  已编排 {} 步", s.work.program.len())
                        }
                    ),
                    16.,
                    ink,
                );
                dock.spawn(row()).with_children(|p| {
                    for (op, icon, title, color, accent) in [
                        (
                            Instruction::Place,
                            "+",
                            "放木块",
                            Color::srgb(1., 0.92, 0.75),
                            Color::srgb(0.76, 0.42, 0.12),
                        ),
                        (
                            Instruction::Forward,
                            "↑",
                            "前进",
                            Color::srgb(0.82, 0.92, 1.),
                            Color::srgb(0.12, 0.49, 0.88),
                        ),
                        (
                            Instruction::Left,
                            "←",
                            "左转",
                            Color::srgb(0.83, 0.96, 0.86),
                            Color::srgb(0.09, 0.58, 0.31),
                        ),
                        (
                            Instruction::Right,
                            "→",
                            "右转",
                            Color::srgb(1., 0.86, 0.86),
                            Color::srgb(0.84, 0.22, 0.25),
                        ),
                    ] {
                        island_command_card(p, art, op, icon, title, 105., 62., color, accent);
                    }
                    p.spawn(Node {
                        flex_grow: 1.,
                        ..default()
                    });
                    button(p, art, "撤销", Action::Undo, 68., 62., soft, ink);
                    island_run_button(p, art, running, 112., 62.);
                });
            });
        });
}

fn build_materials() -> [(Material, Color); 10] {
    [
        (Material::Grass, Color::srgb(0.76, 0.85, 0.59)),
        (Material::Wood, Color::srgb(0.91, 0.73, 0.46)),
        (Material::Stone, Color::srgb(0.78, 0.82, 0.81)),
        (Material::Crystal, Color::srgb(0.62, 0.83, 0.87)),
        (Material::Brick, Color::srgb(0.78, 0.43, 0.32)),
        (Material::Sand, Color::srgb(0.92, 0.78, 0.48)),
        (Material::Snow, Color::srgb(0.91, 0.96, 1.0)),
        (Material::Glass, Color::srgb(0.55, 0.84, 0.96)),
        (Material::Lamp, Color::srgb(1.0, 0.62, 0.20)),
        (Material::Leaf, Color::srgb(0.35, 0.68, 0.28)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assault_lane_swipe_is_vertical_and_clears_a_minimum_distance() {
        assert_eq!(assault_lane_from_swipe(Vec2::new(4., -42.), 24.), Some(-1));
        assert_eq!(assault_lane_from_swipe(Vec2::new(-2., 38.), 24.), Some(1));
        assert_eq!(assault_lane_from_swipe(Vec2::new(30., 10.), 24.), None);
        assert_eq!(assault_lane_from_swipe(Vec2::new(5., -20.), 24.), None);
    }

    #[test]
    fn ball_eats_matching_ball_and_doubles_immediately() {
        let mut ball = BallGame::new();
        ball.running = true;
        let before_speed = ball.interval();
        let message = ball
            .advance(before_speed * 0.97)
            .expect("matching ball should collide");
        assert_eq!(ball.number, 4);
        assert_eq!(ball.score, 4);
        assert!(message.contains("变成了 4"));
        assert!(ball.interval() < before_speed);
    }

    #[test]
    fn opening_ball_gates_are_safe_before_traps_appear() {
        let ball = BallGame::new();
        for (index, gate) in ball.track.chunks_exact(3).take(5).enumerate() {
            assert_eq!(
                gate.iter()
                    .map(|item| item.lane)
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                3
            );
            let traps = gate
                .iter()
                .filter(|item| matches!(item.kind, BallKind::Trap))
                .count();
            assert_eq!(traps, 0);
            if index < 4 {
                assert_eq!(
                    gate.iter()
                        .filter(|item| matches!(item.kind, BallKind::Open))
                        .count(),
                    1
                );
            }
            assert_eq!(
                gate.iter()
                    .filter(|item| matches!(item.kind, BallKind::Number(2)))
                    .count(),
                1
            );
        }
        let mut later = BallGame::new();
        later.next = 24;
        later.ensure_track();
        assert!(
            later
                .track
                .chunks_exact(3)
                .skip(8)
                .any(|gate| gate.iter().any(|item| matches!(item.kind, BallKind::Trap)))
        );
    }

    #[test]
    fn tetris_landscape_touch_row_stays_inside_available_width() {
        for width in [120., 180., 240., 320., 520., 800., 1920.] {
            let pad = 8.;
            let (gap, button) = tetris_landscape_touch_metrics(width, pad);
            assert!(gap >= 0. && button >= 0.);
            assert!(button * 4. + gap * 3. <= width - pad * 2. + f32::EPSILON);
        }
    }

    #[test]
    fn ball_trap_uses_a_shield_before_ending_the_run() {
        let mut ball = BallGame::new();
        ball.running = true;
        ball.lane = 2;
        ball.track = vec![
            BallObstacle {
                lane: 0,
                kind: BallKind::Number(8),
            },
            BallObstacle {
                lane: 1,
                kind: BallKind::Number(8),
            },
            BallObstacle {
                lane: 2,
                kind: BallKind::Trap,
            },
        ];
        let message = ball.advance(ball.interval()).expect("trap should resolve");
        assert!(message.contains("护盾"));
        assert!(!ball.failed);
        assert!(ball.running);
        assert_eq!(ball.shields, 1);
        assert_eq!(ball.lane, 1);
    }

    #[test]
    fn missing_a_gate_keeps_generating_the_current_number() {
        let mut ball = BallGame::new();
        ball.running = true;
        ball.lane = 0; // first gate's decoy lane
        let _ = ball.advance(ball.interval() * 0.95);
        assert_eq!(ball.number, 2);
        assert!(
            ball.track[ball.next..ball.next + 3]
                .iter()
                .any(|item| matches!(item.kind, BallKind::Number(2)))
        );
    }

    #[test]
    fn piano_correct_key_advances_song_and_builds_combo() {
        let mut piano = PianoGame::new();
        assert!(PIANO_NOTES.iter().all(|note| *note < 4));
        assert!(PianoGame::chord(0).len() == 3 && PianoGame::chord(0).iter().all(|note| *note < 4));
        assert_eq!(piano.target(), 0);
        piano.fall = 1.2;
        piano.hit(0);
        assert_eq!(piano.step, 1);
        assert_eq!(piano.combo, 1);
        assert!(piano.score >= 11);
        assert_eq!(piano.fall, 0.);
    }

    #[test]
    fn piano_waits_for_child_in_practice_mode() {
        let mut piano = PianoGame::new();
        piano.advance(20.);
        assert_eq!(piano.step, 0);
        assert_eq!(piano.fall, 3.2);
        piano.hit(2);
        assert_eq!(piano.step, 0);
        piano.hit(0);
        assert_eq!(piano.step, 1);
    }

    #[test]
    fn assault_bullet_defeats_enemy_on_matching_lane() {
        let mut assault = AssaultGame::new();
        assault.enemies = vec![AssaultEnemy {
            lane: 1,
            x: 0.42,
            hp: 1,
            heavy: false,
        }];
        assault.lane = 1;
        assault.fire();
        assault.bullets[0].x = 0.42;
        assault.advance(0.);
        assert!(assault.enemies.is_empty());
        assert_eq!(assault.combo, 1);
        assert!(assault.score >= 20);
    }

    #[test]
    fn assault_stage_unlocks_more_enemy_lanes_and_lane_change_stays_bounded() {
        let mut assault = AssaultGame::new();
        assert_eq!(assault.enemies[0].lane, 1);
        assault.change_lane(-1);
        assert_eq!(assault.lane, 0);
        assault.change_lane(-1);
        assert_eq!(assault.lane, 0);

        assault.stage = 1;
        assault.wave = 0;
        assault.spawn_enemy();
        assault.wave = 1;
        assault.spawn_enemy();
        assert_eq!(
            assault
                .enemies
                .iter()
                .map(|enemy| enemy.lane)
                .collect::<Vec<_>>(),
            [1, 2, 0]
        );

        assault.stage = 2;
        assault.wave = 0;
        assault.spawn_enemy();
        assault.wave = 1;
        assault.spawn_enemy();
        assault.wave = 2;
        assault.spawn_enemy();
        assert!(assault.enemies.iter().any(|enemy| enemy.lane == 2));
    }

    #[test]
    fn assault_supply_requires_the_matching_lane_and_restores_one_shield() {
        let mut assault = AssaultGame::new();
        assault.lives = 2;
        assault.change_lane(-1);
        assault.move_player(1., 0.67);
        assert!(!assault.supplies[0].collected);
        assault.change_lane(1);
        assault.move_player(-1., 0.10);
        assert!(assault.supplies[0].collected);
        assert_eq!(assault.lives, 3);
        assert_eq!(assault.score, 0);
    }

    #[test]
    fn assault_can_board_and_leave_a_moving_platform() {
        let mut assault = AssaultGame::new();
        assault.stage = 1;
        assault.player_x = 3.0;
        assault.moving_platform_x = 3.15;
        assault.change_lane(-1);
        assert!(assault.riding_platform);
        let before = assault.player_x;
        assault.advance(0.5);
        assert!(assault.player_x > before);
        assert_eq!(assault.distance, assault.player_x * 100.);
        assault.change_lane(1);
        assert!(!assault.riding_platform);
        assault.change_lane(-1);
        assert!(assault.riding_platform);
        assault.jump();
        assert!(!assault.riding_platform);
        assert!(assault.jump > 0.);
    }

    #[test]
    fn assault_progresses_through_three_stages_and_finishes() {
        let mut assault = AssaultGame::new();
        assault.move_player(1., 6.2);
        assert_eq!(assault.stage, 1);
        assert!(!assault.finished);

        assault.move_player(1., 6.2);
        assert_eq!(assault.stage, 2);
        assert!(!assault.finished);

        assault.move_player(1., 6.2);
        assert!(assault.finished);
        assert_eq!(assault.distance, 780.);
        let bullets_before = assault.bullets.len();
        assault.fire();
        assault.advance(1.);
        assert_eq!(assault.bullets.len(), bullets_before);
    }

    #[test]
    fn assault_camera_tracks_the_player_after_the_follow_point() {
        let mut assault = AssaultGame::new();
        assault.move_player(1., 0.5);
        let screen_x_after_first_move = assault.player_x - assault.camera_x;
        assault.move_player(1., 0.5);
        let screen_x_after_second_move = assault.player_x - assault.camera_x;
        assert!(assault.player_x > 0.24);
        assert!((screen_x_after_first_move - screen_x_after_second_move).abs() < 0.001);
        assert!(assault.distance > 0.);
    }

    #[test]
    fn platform_course_rewards_coins_and_a_safe_stomp() {
        let mut platform = PlatformGame::new();
        platform.things = vec![PlatformThing {
            x: platform.player_x,
            y: 0.14,
            kind: PlatformThingKind::Coin,
            phase: 0.,
            squash: 0.,
        }];
        platform.advance(0.);
        assert_eq!((platform.coins, platform.score), (1, 10));

        platform.player_y = 0.42;
        platform.velocity_y = 0.;
        platform.things = vec![PlatformThing {
            x: platform.player_x,
            y: 0.,
            kind: PlatformThingKind::Walker,
            phase: 0.,
            squash: 0.,
        }];
        platform.advance(0.);
        assert_eq!((platform.coins, platform.score, platform.lives), (3, 30, 3));
    }

    #[test]
    fn platform_opening_only_spawns_safe_coins() {
        let mut platform = PlatformGame::new();
        // The authored opening course intentionally contains a ledge,
        // mushrooms, and a walker. This test is about the procedural spawner,
        // so keep those starter objects out of its assertion.
        platform.things.clear();
        for _ in 0..4 {
            platform.spawn();
        }
        assert!(
            platform
                .things
                .iter()
                .all(|thing| thing.kind == PlatformThingKind::Coin)
        );
    }

    #[test]
    fn platform_only_advances_while_the_player_walks() {
        let mut platform = PlatformGame::new();
        platform.advance(1.);
        assert_eq!(platform.distance, 0.);
        assert!(platform.move_player(1., 0.5));
        assert!(platform.distance > 0.);
        assert!(platform.walk_timer > 0.);
    }

    #[test]
    fn platform_late_jump_tap_is_buffered_until_landing() {
        let mut platform = PlatformGame::new();
        platform.player_y = 0.02;
        platform.velocity_y = -0.3;
        platform.jump();
        assert!(platform.jump_buffer > 0.);
        platform.advance(0.1);
        assert!(platform.velocity_y > 0.);
    }

    #[test]
    fn platform_respawn_protection_prevents_an_immediate_second_hit() {
        let mut platform = PlatformGame::new();
        platform.things = vec![PlatformThing {
            x: platform.player_x,
            y: 0.,
            kind: PlatformThingKind::Walker,
            phase: 0.,
            squash: 0.,
        }];
        platform.advance(0.);
        assert_eq!(platform.lives, 2);
        assert!(platform.invulnerable > 0.);
        platform.things = vec![PlatformThing {
            x: platform.player_x,
            y: 0.,
            kind: PlatformThingKind::Walker,
            phase: 0.,
            squash: 0.,
        }];
        platform.advance(0.);
        assert_eq!(platform.lives, 2);
    }

    #[test]
    fn tetris_locking_a_completed_row_clears_and_scores() {
        let mut tetris = TetrisGame::new();
        for x in 0..6 {
            tetris.board[(TETRIS_HEIGHT - 1) * TETRIS_WIDTH + x] = 2;
        }
        tetris.kind = 0; // Horizontal I piece fills columns 6 through 9.
        tetris.x = 6;
        tetris.y = 18;
        assert!(tetris.valid(tetris.x, tetris.y, tetris.rotation));
        tetris.lock_piece();
        assert_eq!((tetris.lines, tetris.level, tetris.score), (1, 1, 100));
        assert!(
            tetris.board[(TETRIS_HEIGHT - 1) * TETRIS_WIDTH..]
                .iter()
                .all(|cell| *cell == 0)
        );
    }

    #[test]
    fn tetris_drops_do_not_award_points_without_a_line_clear() {
        let mut tetris = TetrisGame::new();
        tetris.soft_drop();
        assert_eq!(tetris.score, 0);
        tetris.hard_drop();
        assert_eq!(tetris.score, 0);
    }

    #[test]
    fn tetris_top_out_hides_the_next_piece_over_the_stack() {
        let mut tetris = TetrisGame::new();
        tetris.kind = 0;
        tetris.x = 3;
        tetris.y = 0;
        tetris.board[TETRIS_WIDTH + 4] = 3;
        tetris.failed = true;
        assert_eq!(tetris.cell(4, 1), 3);
    }

    #[test]
    fn tetris_save_restores_board_and_best_score_survives_restart() {
        let mut tetris = TetrisGame::new();
        tetris.hard_drop();
        tetris.score = 300;
        tetris.best_score = 300;
        tetris.lines = 2;
        let bytes = serde_json::to_vec(&TetrisSave::from_game(&tetris)).unwrap();
        let restored = serde_json::from_slice::<TetrisSave>(&bytes)
            .unwrap()
            .into_game()
            .unwrap();
        assert_eq!(restored.board, tetris.board);
        assert_eq!(
            (restored.score, restored.lines, restored.next),
            (300, 2, tetris.next)
        );
        let mut restarted = restored;
        restarted.reset();
        assert_eq!(restarted.score, 0);
        assert_eq!(restarted.best_score, 300);
        assert!(restarted.board.iter().all(|cell| *cell == 0));
    }

    #[test]
    fn tetris_rejects_a_damaged_save() {
        let mut save = TetrisSave::from_game(&TetrisGame::new());
        save.board[0] = 99;
        assert!(save.into_game().is_none());
    }

    #[test]
    fn tank_shell_destroys_enemy_and_starts_next_wave() {
        let mut tank = TankGame::new();
        tank.player = (3, 6);
        tank.direction = (0, -1);
        tank.enemies = vec![TankEnemy {
            fire_clock: 1.4,
            warning: 0.,
            x: 3,
            y: 5,
            direction: (0, 1),
        }];
        tank.reserves = 0;
        tank.fire();
        tank.advance(0.4);
        assert_eq!(tank.score, 50);
        assert_eq!(tank.wave, 2);
        assert!(!tank.enemies.is_empty());
    }

    #[test]
    fn all_tank_levels_have_reachable_enemies_and_clear_spawn() {
        let mut names = std::collections::HashSet::new();
        for map in 0..TANK_MAP_COUNT {
            let mut tank = TankGame::new();
            tank.load_map(map);
            tank.spawn_wave();
            assert!(names.insert(tank.map_name()));
            assert!(!tank.blocked(6, 10));
            assert!(tank.blocked(6, 12));
            assert!(!tank.enemies.is_empty());
            let mut visited = std::collections::HashSet::from([tank.player]);
            let mut pending = vec![tank.player];
            while let Some((x, y)) = pending.pop() {
                for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
                    let next = (x + dx, y + dy);
                    if !tank.blocked(next.0, next.1) && visited.insert(next) {
                        pending.push(next);
                    }
                }
            }
            for enemy in &tank.enemies {
                assert!(
                    visited.contains(&(enemy.x, enemy.y)),
                    "unreachable enemy in map {map}"
                );
            }
            for bush in &tank.bushes {
                assert!(!tank.blocked(bush.0, bush.1));
            }
        }
    }

    #[test]
    fn tank_progression_visits_all_twelve_maps_and_retry_keeps_level() {
        let mut tank = TankGame::new();
        for wave in 2..=13 {
            tank.lives = 2;
            tank.enemies.clear();
            tank.reserves = 0;
            tank.advance(0.01);
            assert_eq!(tank.wave, wave);
            assert_eq!(tank.map, ((wave - 1) % u32::from(TANK_MAP_COUNT)) as u8);
            assert_eq!(tank.lives, 3);
            assert!(!tank.enemies.is_empty());
            assert!(tank.bullets.is_empty());
        }
        tank.wave = 7;
        tank.score = 350;
        tank.failed = true;
        tank.lives = 0;
        tank.retry_level();
        assert_eq!(
            (tank.wave, tank.map, tank.score, tank.lives),
            (7, 6, 350, 3)
        );
        assert!(!tank.failed);
        assert_eq!(tank.enemies.len(), 4);

        tank.wave = 12;
        tank.score = 1200;
        tank.failed = true;
        tank.lives = 0;
        tank.retry_level();
        assert_eq!(
            (tank.wave, tank.map, tank.score, tank.lives),
            (12, 11, 1200, 3)
        );
        assert_eq!((tank.enemies.len(), tank.reserves), (5, 21));
        assert!(!tank.failed);
    }

    #[test]
    fn new_tank_maps_match_the_approved_grids_and_enemy_counts() {
        let layouts = [
            [
                ".......", ".#...#.", "..#S#..", ".B...B.", "..#S#..", ".#...#.", ".......",
            ],
            [
                ".......", "S.#.#.S", "..#.#..", "B.....B", "..#.#..", "S.#.#.S", ".......",
            ],
            [
                ".......", ".##.##.", ".B.S.B.", ".S...S.", ".B.S.B.", ".#...#.", ".......",
            ],
            [
                ".......", ".#S.S#.", ".B...B.", "..S.S..", ".B...B.", ".#S.S#.", ".......",
            ],
        ];
        let names = ["风车岔路", "曲径夹击", "双翼包围", "花环堡垒"];
        let totals = [20, 22, 24, 26];
        let active = [4, 4, 5, 5];
        for (index, rows) in layouts.iter().enumerate() {
            let mut tank = TankGame::new();
            tank.load_map((index + 8) as u8);
            tank.spawn_wave();
            assert_eq!(tank.map_name(), names[index]);
            assert_eq!(tank.level_total(), totals[index]);
            assert_eq!(tank.active_limit(), active[index]);
            assert_eq!(tank.enemies.len(), active[index]);
            for y in 0..TANK_GRID_SIZE {
                for x in 0..TANK_GRID_SIZE {
                    let map_y = if y == 12 { 6 } else { y / 2 };
                    let map_x = if x == 12 { 6 } else { x / 2 };
                    let tile = rows[map_y as usize].as_bytes()[map_x as usize];
                    let cell = (x, y);
                    let actual = if cell == tank.player || cell == (6, 12) {
                        b'.'
                    } else if tank.walls.contains(&cell) {
                        b'#'
                    } else if tank.steel.contains(&cell) {
                        b'S'
                    } else if tank.bushes.contains(&cell) {
                        b'B'
                    } else {
                        b'.'
                    };
                    assert_eq!(actual, tile, "map {} at {cell:?}", index + 9);
                }
            }
        }
    }

    #[test]
    fn tank_reserves_refill_without_early_level_completion() {
        let mut tank = TankGame::new();
        assert_eq!(
            (tank.level_total(), tank.enemies.len(), tank.reserves),
            (10, 2, 8)
        );
        tank.enemies.clear();
        tank.advance(0.4);
        assert_eq!(tank.wave, 1);
        assert!(tank.enemies.is_empty());
        for _ in 0..5 {
            tank.advance(0.4);
        }
        assert_eq!((tank.wave, tank.enemies.len(), tank.reserves), (1, 1, 7));
        for _ in 0..30 {
            tank.advance(0.1);
        }
        assert_eq!(tank.enemies.len(), 2);
        assert_eq!(tank.reserves, 6);
        tank.failed = true;
        tank.retry_level();
        assert_eq!(
            (tank.defeated, tank.enemies.len(), tank.reserves),
            (0, 2, 8)
        );
    }

    #[test]
    fn tank_reinforcements_wait_when_spawn_points_are_occupied() {
        let mut tank = TankGame::new();
        tank.load_map(7);
        tank.spawn_wave();
        tank.enemies.truncate(3);
        tank.player = (0, 4);
        tank.walls.extend([(0, 4), (12, 4)]);
        let reserves = tank.reserves;
        tank.spawn_reinforcement();
        assert_eq!(tank.reserves, reserves);
        tank.walls.clear();
        tank.player = (6, 10);
        tank.spawn_reinforcement();
        assert_eq!(tank.reserves, reserves - 1);
    }

    #[test]
    fn tank_maps_include_passable_bushes_and_solid_steel() {
        let mut tank = TankGame::new();
        tank.load_map(1);
        let bush = tank.bushes[0];
        let steel = tank.steel[0];
        assert!(!tank.blocked(bush.0, bush.1));
        assert!(tank.blocked(steel.0, steel.1));
        tank.load_map(2);
        assert_eq!(tank.map_name(), "钢墙要塞");
    }

    #[test]
    fn tank_enemy_warns_and_fires_without_player_in_its_lane() {
        let mut tank = TankGame::new();
        tank.enemies.truncate(1);
        tank.enemy_clock = 10.;
        tank.enemies[0].fire_clock = 0.;
        tank.advance(0.);
        assert_eq!(tank.enemies[0].warning, 0.9);
        assert!(tank.bullets.is_empty());
        let position = (tank.enemies[0].x, tank.enemies[0].y);
        let direction = tank.enemies[0].direction;
        // Move into the lane during warning: no tracking or surprise shot.
        tank.player = (0, 4);
        tank.enemy_clock = 0.;
        tank.advance(0.4);
        assert_eq!((tank.enemies[0].x, tank.enemies[0].y), position);
        assert_eq!(tank.enemies[0].direction, direction);
        assert!(tank.bullets.is_empty());
        tank.player = (3, 6);
        tank.advance(0.4);
        tank.advance(0.11);
        assert_eq!(tank.bullets.len(), 1);
        assert!(!tank.bullets[0].friendly);
        assert_eq!(tank.bullets[0].dx, direction.0 as f32);
        assert_eq!(tank.bullets[0].dy, direction.1 as f32);
    }

    #[test]
    fn tank_hit_grants_protection_against_followup_shells() {
        let mut tank = TankGame::new();
        tank.invulnerable = 0.;
        for expected_lives in [2, 2] {
            tank.bullets.push(TankBullet {
                x: 6.5,
                y: 10.5,
                dx: 0.,
                dy: 1.,
                friendly: false,
            });
            tank.advance(0.);
            assert_eq!(tank.lives, expected_lives);
            assert!(tank.invulnerable > 0.);
        }
    }

    #[test]
    fn enemy_shell_destroying_the_base_ends_the_run() {
        let mut tank = TankGame::new();
        tank.invulnerable = 0.;
        tank.bullets.push(TankBullet {
            x: 6.5,
            y: 11.9,
            dx: 0.,
            dy: 1.,
            friendly: false,
        });
        tank.advance(0.1);
        assert!(tank.failed);
        assert!(tank.feedback.contains("基地被击中"));
    }

    #[test]
    fn tank_pause_freezes_movement_and_resumes_cleanly() {
        let mut tank = TankGame::new();
        let player = tank.player;
        tank.paused = true;
        assert!(!tank.advance(0.2));
        tank.move_player(-1, 0);
        tank.fire();
        assert_eq!(tank.player, player);
        assert!(tank.bullets.is_empty());
        tank.paused = false;
        tank.move_player(-1, 0);
        assert_ne!(tank.player, player);
    }

    #[test]
    fn sky_energy_shot_defeats_enemy_and_awards_score() {
        let mut sky = SkyGame::new();
        sky.enemies = vec![SkyEnemy {
            x: 0.5,
            y: 0.5,
            vx: 0.,
            vy: 0.,
            hp: 1,
            max_hp: 1,
            kind: SkyEnemyKind::Scout,
            fire_cd: 2.,
            aim_timer: 0.,
        }];
        sky.shots = vec![SkyShot {
            x: 0.5,
            y: 0.5,
            vx: 0.,
            vy: -0.92,
            dmg: 1,
            friendly: true,
            kind: SkyShotKind::Plasma,
            grazed: false,
        }];
        sky.advance(0.);
        assert!(sky.enemies.is_empty());
        assert!(sky.score >= 30);
        assert_eq!(sky.combo, 1);
    }

    #[test]
    fn sky_ship_fires_automatically_without_a_button_press() {
        let mut sky = SkyGame::new();
        sky.shots.clear();
        sky.advance(0.);
        assert!(
            sky.shots.iter().filter(|shot| shot.friendly).count() >= 2,
            "the ship should immediately emit its paired energy shots"
        );
    }

    #[test]
    fn sky_boss_arrives_at_score_threshold_and_can_be_destroyed() {
        let mut sky = SkyGame::new();
        sky.score = sky.next_boss_score;
        sky.advance(0.);
        assert!(sky.boss.is_some());
        sky.boss = Some(SkyBoss {
            x: 0.5,
            y: 0.5,
            hp: 1,
            max_hp: 1,
            phase: 1,
            move_phase: 0.,
            left_turret_hp: 0,
            left_turret_max: 10,
            right_turret_hp: 0,
            right_turret_max: 10,
            fire_cd: 2.,
            laser_state: 0,
            laser_timer: 2.,
        });
        sky.shots = vec![SkyShot {
            x: 0.5,
            y: 0.5,
            vx: 0.,
            vy: -0.92,
            dmg: 1,
            friendly: true,
            kind: SkyShotKind::Plasma,
            grazed: false,
        }];
        sky.advance(0.);
        assert!(sky.boss.is_none());
        assert!(sky.score >= 600);
        assert!(sky.roguelike_choices.is_some());
    }

    #[test]
    fn beginner_bubble_assist_finds_a_real_scoring_shot() {
        let mut g = BubbleGame::new();
        let aim = g
            .recommended_aim()
            .expect("beginner board should offer a matching route");
        assert!(g.shot.is_none(), "assistance must not fire automatically");
        g.shoot(aim);
        for _ in 0..240 {
            g.advance(1. / 120.);
        }
        assert!(g.score > 0, "suggested route must actually remove bubbles");
        assert!(!g.failed);
    }

    #[test]
    fn bubble_aim_line_and_flight_use_identical_geometry() {
        let mut g = BubbleGame::new();
        g.cells.clear();
        g.aim = Vec2::new(0.85, 0.35);
        let dots = g.trajectory();
        let mut shot = g.shot_toward(g.aim);
        for i in 0..=12 {
            BubbleGame::move_shot(&mut shot, 1. / 120.);
            if i % 6 == 0 {
                assert!(dots[i / 6].distance(Vec2::new(shot.x, shot.y)) < 0.0001);
            }
        }
    }

    #[test]
    fn bubble_ammo_uses_remaining_colors_and_practice_does_not_descend() {
        let mut g = BubbleGame::new();
        g.cells = vec![BubbleCell {
            col: 0,
            row: 0,
            kind: BubbleKind::Mint,
            rescue: false,
        }];
        g.shot_count = 1;
        assert!(g.kind_after_shot() == BubbleKind::Mint);
        g.misses = 7;
        g.settle(BubbleShot {
            x: 0.8,
            y: 0.1,
            dx: 0.,
            kind: BubbleKind::Coral,
        });
        assert!(g.cells.iter().any(|cell| cell.col == 0 && cell.row == 0));
    }

    #[test]
    fn assault_shots_follow_the_camera_in_later_stages() {
        let mut g = AssaultGame::new();
        g.move_player(1., 8.);
        assert!(g.camera_x > 2.);
        g.enemies.clear();
        g.spawn_clock = 10.;
        g.fire();
        g.advance(0.03);
        assert_eq!(
            g.bullets.len(),
            1,
            "late-stage shots must remain in the visible world"
        );
        g.enemies.push(AssaultEnemy {
            lane: g.lane,
            x: g.bullets[0].x + 0.04,
            hp: 1,
            heavy: false,
        });
        g.advance(0.03);
        assert!(g.enemies.is_empty());
        assert!(g.score > 0);
    }

    #[test]
    fn help_blocks_arcade_keyboard_movement_and_firing() {
        for mode in [
            GameMode::PixelAssault,
            GameMode::TankBattle,
            GameMode::SkyRaid,
        ] {
            let mut app = App::new();
            let mut time = Time::<()>::default();
            time.advance_by(std::time::Duration::from_secs_f32(0.1));
            let mut keys = ButtonInput::<KeyCode>::default();
            keys.press(KeyCode::KeyD);
            keys.press(KeyCode::Space);
            app.insert_resource(time)
                .insert_resource(keys)
                .init_resource::<TankHold>();
            let mut s = Session::new();
            s.mode = mode;
            s.help_open = true;
            s.library_open = false;
            let player = s.tank.player;
            let x = s.sky.x;
            app.insert_resource(s).add_systems(
                Update,
                (assault_key_input, tank_key_input, sky_key_input).chain(),
            );
            app.update();
            let s = app.world().resource::<Session>();
            assert_eq!(s.assault.player_x, 0.18);
            assert!(s.assault.bullets.is_empty());
            assert_eq!(s.tank.player, player);
            assert!(s.tank.bullets.is_empty());
            assert_eq!(s.sky.x, x);
        }
    }

    #[test]
    fn bomber_enemies_route_around_walls_without_stacking() {
        let mut g = BomberGame::new();
        g.bricks.clear();
        g.bushes.clear();
        g.pots.clear();
        g.player = (2, 1);
        g.round = 3;
        g.enemies.truncate(2);
        for enemy in &mut g.enemies {
            enemy.kind = 1;
        }
        g.enemies[0].x = 0;
        g.enemies[0].y = 1;
        g.enemies[1].x = 0;
        g.enemies[1].y = 2;
        // Direct pursuit hits the permanent pillar at (1, 1).
        for _ in 0..4 {
            g.move_enemies();
            assert_ne!(
                (g.enemies[0].x, g.enemies[0].y),
                (g.enemies[1].x, g.enemies[1].y)
            );
        }
        assert!(g.enemies.iter().any(|enemy| (enemy.x, enemy.y) == g.player));
    }

    #[test]
    fn bomber_lingering_water_defeats_monsters_and_scores_once() {
        let mut g = BomberGame::new();
        g.started = true;
        g.enemy_clock = 10.;
        let enemy = (g.enemies[0].x, g.enemies[0].y);
        let count = g.enemies.len();
        g.blasts.push(WaterBlast {
            x: enemy.0,
            y: enemy.1,
            life: 0.4,
        });
        g.advance(0.02);
        assert_eq!(g.enemies.len(), count - 1);
        assert_eq!(g.score, 60);
        g.advance(0.02);
        assert_eq!(g.score, 60);
    }

    #[test]
    fn bomber_blocked_input_and_new_round_wait_for_valid_movement() {
        let mut g = BomberGame::new();
        g.move_player(0, 1);
        g.advance(0.05);
        assert!(!g.started);
        assert_eq!(g.remaining, 156.);
        g.move_player(1, 0);
        g.enemies.clear();
        g.advance(0.02);
        assert_eq!(g.round, 1);
        assert!(g.clear_wait > 0.);
        for _ in 0..60 {
            g.advance(0.02);
        }
        assert_eq!(g.round, 2);
        assert!(!g.started);
        let remaining = g.remaining;
        g.advance(0.05);
        assert_eq!(g.remaining, remaining);
    }

    #[test]
    fn bomber_pots_always_reward_and_help_recover_health() {
        let mut g = BomberGame::new();
        g.bricks.clear();
        g.bushes.clear();
        g.pots = vec![(4, 2)];
        g.lives = 2;
        g.explode(WaterBomb {
            x: 2,
            y: 2,
            range: 2,
            fuse: 0.,
        });
        assert_eq!(g.pickups.len(), 1);
        assert!(g.pickups[0].kind == BomberPickupKind::Heart);
        g.player = (4, 2);
        g.collect_pickup();
        assert_eq!(g.lives, 3);
    }

    #[test]
    fn bomber_keyboard_turn_prioritizes_new_direction() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyW);
        keys.clear();
        keys.press(KeyCode::KeyD);
        assert_eq!(
            bomber_keyboard_direction(&keys, Some((0, -1))),
            Some((1, 0))
        );
        keys.clear();
        assert_eq!(bomber_keyboard_direction(&keys, Some((1, 0))), Some((1, 0)));
        keys.release(KeyCode::KeyD);
        assert_eq!(
            bomber_keyboard_direction(&keys, Some((1, 0))),
            Some((0, -1))
        );
    }

    #[test]
    fn bomber_waits_then_protects_player_from_repeated_damage() {
        let mut g = BomberGame::new();
        let enemy = (g.enemies[0].x, g.enemies[0].y);
        for _ in 0..100 {
            g.advance(0.02);
        }
        assert_eq!((g.enemies[0].x, g.enemies[0].y), enemy);
        g.invulnerable = 0.;
        g.lose_life();
        assert_eq!(g.lives, 2);
        for _ in 0..60 {
            g.lose_life();
        }
        assert_eq!(g.lives, 2);
        assert!(g.invulnerable > 2.);
    }

    #[test]
    fn bomber_warning_matches_blast_and_movement_is_interpolated() {
        let mut g = BomberGame::new();
        g.bricks = vec![(2, 2)];
        let bomb = WaterBomb {
            x: 0,
            y: 2,
            fuse: 3.,
            range: 3,
        };
        let warning = g.blast_cells(&bomb);
        assert!(warning.contains(&(2, 2)));
        assert!(!warning.contains(&(3, 2)));
        g.explode(bomb);
        let actual: Vec<_> = g.blasts.iter().map(|b| (b.x, b.y)).collect();
        assert_eq!(warning, actual);
        g.move_player(1, 0);
        g.advance(0.02);
        assert_eq!(g.player, (3, 8));
        assert!(g.visual_player.x > 2. && g.visual_player.x < 3.);
        g.blasts.clear();
        g.enemy_clock = 10.;
        g.place_bomb();
        assert_eq!(g.bombs[0].fuse, 2.2);
        for _ in 0..40 {
            g.advance(0.05);
        }
        assert_eq!(g.bombs.len(), 1, "the water bubble must not burst early");
        assert!(g.blasts.is_empty());
        for _ in 0..5 {
            g.advance(0.05);
        }
        assert!(g.bombs.is_empty());
        assert!(g.blasts.iter().any(|blast| (blast.x, blast.y) == (3, 8)));
    }

    #[test]
    fn bubble_three_matching_colors_pop_and_score() {
        let mut bubble = BubbleGame::new();
        bubble.cells = vec![
            BubbleCell {
                col: 2,
                row: 0,
                kind: BubbleKind::Coral,
                rescue: false,
            },
            BubbleCell {
                col: 3,
                row: 0,
                kind: BubbleKind::Coral,
                rescue: false,
            },
        ];
        bubble.settle(BubbleShot {
            x: 0.42,
            y: 0.225,
            dx: 0.,
            kind: BubbleKind::Coral,
        });
        assert!(bubble.score >= 36);
        assert_eq!(bubble.level, 2, "clearing the cluster opens the next level");
        assert!(!bubble.cells.is_empty(), "the next level should be seeded");
    }

    #[test]
    fn bomber_water_bubble_breaks_bricks_and_defeats_enemy() {
        let mut bomber = BomberGame::new();
        bomber.bricks = vec![(2, 1)];
        bomber.enemies = vec![BomberEnemy {
            visual: Vec2::ZERO,
            x: 4,
            y: 2,
            step: 0,
            kind: 0,
        }];
        bomber.explode(WaterBomb {
            x: 2,
            y: 2,
            fuse: 0.,
            range: 2,
        });
        assert!(!bomber.bricks.contains(&(2, 1)));
        assert!(bomber.enemies.is_empty());
        assert!(bomber.score >= 68);
        assert!(!bomber.blasts.is_empty());
    }

    #[test]
    fn fruit_slash_cuts_fruit_but_leaves_distant_bomb() {
        let mut fruit = FruitGame::new();
        fruit.fruits = vec![
            Fruit {
                x: 0.5,
                y: 0.5,
                vx: 0.,
                vy: 0.,
                kind: 0,
                bomb: false,
            },
            Fruit {
                x: 0.9,
                y: 0.9,
                vx: 0.,
                vy: 0.,
                kind: 1,
                bomb: true,
            },
        ];
        fruit.slice_between(Vec2::new(0.3, 0.5), Vec2::new(0.7, 0.5));
        assert_eq!(fruit.fruits.len(), 1);
        assert!(fruit.fruits[0].bomb);
        assert!(fruit.score > 0);
        assert_eq!(fruit.lives, 3);
        assert_eq!(fruit.slices.len(), 1);
        assert!(fruit.slices[0].score > 0);
        assert!(fruit.slices[0].split.y > 0.99);
        assert!(fruit.slices[0].slash.x > 0.99);
        assert!((fruit.slices[0].life - 0.82).abs() < f32::EPSILON);
        assert!(fruit.hit_flash > 0.);
    }

    #[test]
    fn fruit_stage_progress_carries_remainder_into_the_next_round() {
        let mut fruit = FruitGame::new();
        fruit.stage_progress = 7;
        fruit.count_toward_target(3);
        assert_eq!(fruit.stage, 2);
        assert_eq!(fruit.stage_target, 11);
        assert_eq!(fruit.stage_progress, 2);
        assert_eq!(fruit.score, 100);
        assert_eq!(fruit.best_score, 100);
    }

    #[test]
    fn fruit_round_timer_finishes_the_challenge_at_zero() {
        let mut fruit = FruitGame::new();
        assert_eq!(fruit.time_left, 30.);
        fruit.advance(29.5);
        assert!(!fruit.failed);
        assert!(fruit.time_left > 0.);
        assert!(fruit.advance(0.6));
        assert!(fruit.failed);
        assert_eq!(fruit.time_left, 0.);
        assert!(fruit.feedback.contains("时间到"));
    }

    #[test]
    fn fruit_freeze_stops_spawning_and_motion_for_four_seconds() {
        let mut fruit = FruitGame::new();
        fruit.spawn_clock = 0.1;
        fruit.fruits.push(Fruit {
            x: 0.5,
            y: 0.5,
            vx: 0.2,
            vy: -0.2,
            kind: 0,
            bomb: false,
        });
        fruit.use_powerup(0);
        fruit.advance(1.);
        assert_eq!(fruit.freeze_charges, 1);
        assert_eq!(fruit.fruits.len(), 1);
        assert_eq!((fruit.fruits[0].x, fruit.fruits[0].y), (0.5, 0.5));
        assert!((fruit.spawn_clock - 0.1).abs() < f32::EPSILON);
    }

    #[test]
    fn fruit_double_points_and_clear_powerup_apply_once() {
        let mut fruit = FruitGame::new();
        fruit.fruits = vec![
            Fruit {
                x: 0.5,
                y: 0.5,
                vx: 0.,
                vy: 0.,
                kind: 0,
                bomb: false,
            },
            Fruit {
                x: 0.8,
                y: 0.8,
                vx: 0.,
                vy: 0.,
                kind: 1,
                bomb: false,
            },
        ];
        fruit.use_powerup(1);
        fruit.slice_between(Vec2::new(0.3, 0.5), Vec2::new(0.7, 0.5));
        assert_eq!(fruit.score, 30);
        assert_eq!(fruit.double_charges, 1);
        fruit.use_powerup(2);
        assert_eq!(fruit.score, 54);
        assert!(fruit.fruits.is_empty());
        assert_eq!(fruit.clear_charges, 0);
        fruit.use_powerup(2);
        assert_eq!(fruit.clear_charges, 0);
        assert_eq!(fruit.score, 54);
    }

    #[test]
    fn fruit_slash_grazing_a_bomb_keeps_the_successful_cut_safe() {
        let mut fruit = FruitGame::new();
        fruit.fruits = vec![
            Fruit {
                x: 0.50,
                y: 0.50,
                vx: 0.,
                vy: 0.,
                kind: 0,
                bomb: false,
            },
            Fruit {
                x: 0.50,
                y: 0.55,
                vx: 0.,
                vy: 0.,
                kind: 1,
                bomb: true,
            },
        ];
        fruit.slice_between(Vec2::new(0.30, 0.50), Vec2::new(0.70, 0.50));
        assert_eq!(fruit.fruits.len(), 1);
        assert!(fruit.fruits[0].bomb);
        assert!(fruit.score > 0);
        assert_eq!(fruit.lives, 3);
    }

    #[test]
    fn hitting_a_bomb_keeps_the_existing_score_without_adding_points() {
        let mut fruit = FruitGame::new();
        fruit.score = 42;
        fruit.fruits.push(Fruit {
            x: 0.5,
            y: 0.5,
            vx: 0.,
            vy: 0.,
            kind: 0,
            bomb: true,
        });
        fruit.slice_between(Vec2::new(0.5, 0.4), Vec2::new(0.5, 0.6));
        assert_eq!(fruit.lives, 2);
        assert_eq!(fruit.score, 42);
    }

    #[test]
    fn fruit_chain_cut_rewards_a_short_lived_combo_and_slice_effects() {
        let mut fruit = FruitGame::new();
        fruit.spawn_clock = 99.;
        fruit.fruits = vec![
            Fruit {
                x: 0.42,
                y: 0.50,
                vx: 0.,
                vy: 0.,
                kind: 0,
                bomb: false,
            },
            Fruit {
                x: 0.58,
                y: 0.50,
                vx: 0.,
                vy: 0.,
                kind: 5,
                bomb: false,
            },
        ];
        fruit.slice_between(Vec2::new(0.25, 0.50), Vec2::new(0.75, 0.50));
        assert!(fruit.fruits.is_empty());
        assert_eq!(fruit.combo, 2);
        assert_eq!(fruit.best_combo, 2);
        assert_eq!(fruit.slices.len(), 2);
        assert!(
            fruit.score >= 55,
            "gold fruit and a two-fruit cut should feel rewarding"
        );
        fruit.advance(1.2);
        assert_eq!(fruit.combo, 0);
    }

    #[test]
    fn fruit_bombs_do_not_appear_in_the_first_eight_waves() {
        let mut fruit = FruitGame::new();
        for _ in 0..8 {
            fruit.spawn();
        }
        assert!(fruit.fruits.iter().all(|fruit| !fruit.bomb));
        fruit.spawn();
        assert!(fruit.fruits.iter().any(|fruit| fruit.bomb));
    }

    #[test]
    fn touch_tap_tolerates_jitter_and_uses_release_location() {
        let mut gesture = Gesture {
            start: Some(Vec2::new(100., 100.)),
            last: Vec2::new(102., 101.),
            touch: Some(1),
            world: true,
            ..default()
        };
        let released = Vec2::new(106., 103.);
        assert_eq!(gesture.finish_tap(Some(released), 1.), Some(released));
        assert_eq!(gesture.finish_tap(Some(released), 1.), None);
    }

    #[test]
    fn drag_pinch_and_toolbar_gestures_never_place_blocks() {
        for (moved, world, pinch) in [
            (true, true, None),
            (false, false, None),
            (false, true, Some(50.)),
        ] {
            let mut gesture = Gesture {
                start: Some(Vec2::ZERO),
                last: Vec2::ZERO,
                touch: Some(1),
                moved,
                world,
                pinch,
            };
            assert_eq!(gesture.finish_tap(Some(Vec2::ZERO), 1.), None);
        }
    }

    #[test]
    fn large_final_touch_motion_is_not_a_tap() {
        let mut gesture = Gesture {
            start: Some(Vec2::ZERO),
            touch: Some(1),
            world: true,
            ..default()
        };
        // A release can contain motion that did not arrive in a held frame.
        assert_eq!(gesture.finish_tap(Some(Vec2::new(30., 0.)), 1.), None);
    }

    #[test]
    fn ray_hits_top_and_misses_parallel_box() {
        let (t, n) = ray_box(Vec3::new(0., 5., 0.), Vec3::NEG_Y, Vec3::ZERO).unwrap();
        assert!((t - 4.51).abs() < 0.001);
        assert_eq!(n, Vec3::Y);
        assert!(ray_box(Vec3::new(2., 5., 0.), Vec3::NEG_Y, Vec3::ZERO).is_none());
    }
}

#[derive(Component)]
struct MathTraveler;

#[derive(Component)]
struct MathBob {
    base: Vec3,
    phase: f32,
    rabbit: bool,
}

fn spawn_math_scene(
    commands: &mut Commands,
    game: &crate::math::MathGame,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let block = meshes.add(Cuboid::new(1., 1., 1.));
    let sphere = meshes.add(Sphere::new(1.).mesh().uv(20, 12));
    let grass = materials.add(Color::srgb(0.43, 0.76, 0.56));
    let soil = materials.add(Color::srgb(0.73, 0.57, 0.40));
    let cream = materials.add(Color::srgb(1., 0.96, 0.85));
    let white = materials.add(Color::srgb(1., 0.99, 0.95));
    let pink = materials.add(Color::srgb(0.98, 0.60, 0.68));
    let black = materials.add(Color::srgb(0.13, 0.17, 0.23));
    let orange = materials.add(Color::srgb(1., 0.48, 0.15));
    let green = materials.add(Color::srgb(0.16, 0.52, 0.35));
    let violet = materials.add(Color::srgb(0.53, 0.43, 0.83));
    let gold = materials.add(Color::srgb(1., 0.76, 0.22));
    let mut part = |pos: Vec3, scale: Vec3, mat: Handle<StandardMaterial>, round: bool| {
        let mut entity = commands.spawn((
            WorldPiece,
            Mesh3d(if round { sphere.clone() } else { block.clone() }),
            MeshMaterial3d(mat),
            Transform::from_translation(pos).with_scale(scale),
        ));
        if pos.y >= 0.6 && pos.y < 1.5 && pos.x.abs() < 4. && pos.z >= 0. && pos.z < 2.5 {
            entity.insert(DropIn::new(pos, ((pos.x + 3.) * 0.03).max(0.)));
        }
    };
    part(
        Vec3::new(0., -0.85, 0.),
        Vec3::new(8.3, 0.5, 5.8),
        soil.clone(),
        true,
    );
    part(
        Vec3::new(0., -0.35, 0.),
        Vec3::new(8.4, 0.6, 5.9),
        grass.clone(),
        true,
    );
    part(
        Vec3::new(0., 0.18, 1.),
        Vec3::new(8., 0.22, 5.),
        cream.clone(),
        false,
    );
    // Five small destinations gradually receive a reward house.
    for i in 0..5 {
        let x = -5.6 + i as f32 * 2.7;
        part(
            Vec3::new(x, 0.4, -3.4),
            Vec3::new(0.6, 0.6, 0.6),
            green.clone(),
            true,
        );
        part(
            Vec3::new(x, 0.1, -3.4),
            Vec3::new(0.15, 0.8, 0.15),
            soil.clone(),
            false,
        );
        if game.stars[i] > 0 {
            part(
                Vec3::new(x, 0.7, -2.5),
                Vec3::new(1.1, 1., 0.9),
                if i % 2 == 0 {
                    pink.clone()
                } else {
                    violet.clone()
                },
                false,
            );
            part(
                Vec3::new(x, 1.35, -2.5),
                Vec3::new(0.9, 0.45, 0.8),
                gold.clone(),
                true,
            );
            part(
                Vec3::new(x, 0.55, -1.99),
                Vec3::new(0.3, 0.5, 0.06),
                white.clone(),
                false,
            );
        }
    }
    for i in 0..game.placed {
        let units = if game.level == 0 { 1 } else { 10 };
        let display_count = if units == 1 {
            game.placed
        } else {
            game.placed / 10 + game.placed % 10
        };
        if i >= display_count {
            break;
        }
        let pos = Vec3::new(
            -2.8 + (i % 8) as f32 * 0.8,
            0.62 + (i / 24) as f32 * 0.6,
            (i / 8 % 3) as f32 * 0.95,
        );
        let ten = units == 10 && i < game.placed / 10;
        part(
            pos,
            if ten {
                Vec3::new(0.55, 0.22, 0.65)
            } else {
                Vec3::new(0.23, 0.38, 0.23)
            },
            if ten {
                gold.clone()
            } else if game.level == 0 {
                orange.clone()
            } else {
                violet.clone()
            },
            game.level == 0,
        );
        if game.level == 0 {
            part(
                pos + Vec3::Y * 0.4,
                Vec3::new(0.08, 0.2, 0.08),
                green.clone(),
                false,
            );
        }
    }
    drop(part);
    // Clickable supply and tray use broad hit targets above their visible surfaces.
    commands.spawn((
        WorldPiece,
        Mesh3d(block.clone()),
        MeshMaterial3d(orange.clone()),
        Transform::from_xyz(-5.3, 0.7, 1.).with_scale(Vec3::new(1.5, 0.6, 1.5)),
    ));
    for i in 0..3 {
        let base = Vec3::new(-7. + i as f32 * 6., 3.5, -5.);
        commands.spawn((
            WorldPiece,
            MathBob {
                base,
                phase: i as f32,
                rabbit: false,
            },
            Mesh3d(sphere.clone()),
            MeshMaterial3d(white.clone()),
            Transform::from_translation(base).with_scale(Vec3::new(1.7, 0.45, 0.6)),
        ));
    }
    let base = Vec3::new(5.1, 0.65, 1.);
    commands
        .spawn((
            WorldPiece,
            MathBob {
                base,
                phase: 0.,
                rabbit: true,
            },
            Transform::from_translation(base),
            Visibility::default(),
        ))
        .with_children(|p| {
            for (pos, scale, mat) in [
                (Vec3::ZERO, Vec3::new(0.65, 0.8, 0.55), white.clone()),
                (Vec3::Y * 0.9, Vec3::splat(0.62), white.clone()),
                (
                    Vec3::new(-0.3, 1.7, 0.),
                    Vec3::new(0.18, 0.65, 0.19),
                    white.clone(),
                ),
                (
                    Vec3::new(0.3, 1.7, 0.),
                    Vec3::new(0.18, 0.65, 0.19),
                    white.clone(),
                ),
                (
                    Vec3::new(-0.3, 1.7, 0.15),
                    Vec3::new(0.08, 0.48, 0.05),
                    pink.clone(),
                ),
                (
                    Vec3::new(0.3, 1.7, 0.15),
                    Vec3::new(0.08, 0.48, 0.05),
                    pink.clone(),
                ),
                (
                    Vec3::new(-0.22, 1., 0.55),
                    Vec3::splat(0.075),
                    black.clone(),
                ),
                (Vec3::new(0.22, 1., 0.55), Vec3::splat(0.075), black.clone()),
                (Vec3::new(0., 0.78, 0.60), Vec3::splat(0.08), pink.clone()),
            ] {
                p.spawn((
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(mat),
                    Transform::from_translation(pos).with_scale(scale),
                ));
            }
        });
    if game.solved {
        let burst_count = (10 + game.correct_total as usize * 8).min(66);
        let burst_colors = [
            gold.clone(),
            pink.clone(),
            orange.clone(),
            violet.clone(),
            green.clone(),
        ];
        for i in 0..burst_count {
            let angle = i as f32 * std::f32::consts::TAU / burst_count as f32;
            let ring = 3.6 + (i % 3) as f32 * 0.45;
            let base = Vec3::new(
                angle.cos() * ring,
                1.7 + (i % 5) as f32 * 0.34,
                angle.sin() * 2.8,
            );
            commands.spawn((
                WorldPiece,
                MathBob {
                    base,
                    phase: i as f32 * 0.47,
                    rabbit: false,
                },
                Mesh3d(if i % 3 == 0 {
                    block.clone()
                } else {
                    sphere.clone()
                }),
                MeshMaterial3d(burst_colors[i % burst_colors.len()].clone()),
                Transform::from_translation(base).with_scale(Vec3::splat(if i % 3 == 0 {
                    0.22
                } else {
                    0.16
                })),
            ));
        }
        if game.correct_total >= 4 {
            for i in 0..9 {
                let base = Vec3::new(-6.4 + i as f32 * 1.6, 4.2, -4.8);
                commands.spawn((
                    WorldPiece,
                    MathBob {
                        base,
                        phase: i as f32 * 0.38,
                        rabbit: false,
                    },
                    Mesh3d(block.clone()),
                    MeshMaterial3d(burst_colors[i % burst_colors.len()].clone()),
                    Transform::from_translation(base).with_scale(Vec3::new(0.32, 0.42, 0.12)),
                ));
            }
        }
    }
}

fn animate_math_island(
    time: Res<Time>,
    s: Res<Session>,
    mut objects: Query<(&mut Transform, &MathBob)>,
) {
    if s.mode != GameMode::Math {
        return;
    }
    let math_energy = (s.math.correct_total.min(6) as f32) * 0.12;
    let celebrating = s.math.solved;
    for (mut t, bob) in &mut objects {
        let phase = time.elapsed_secs()
            * if bob.rabbit && celebrating {
                7. + s.math.correct_total.min(6) as f32 * 0.8
            } else {
                1.8 + math_energy
            }
            + bob.phase;
        t.translation.y = bob.base.y
            + if bob.rabbit && celebrating {
                phase.sin().abs() * (0.7 + math_energy)
            } else {
                phase.sin() * 0.16
            };
        if bob.rabbit {
            t.rotation = Quat::from_rotation_z(if celebrating { phase.sin() * 0.12 } else { 0. });
        }
    }
}

fn math_island_input(
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<GameCamera>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut s: ResMut<Session>,
    blockers: Query<(&ComputedNode, &GlobalTransform), Or<(With<Button>, With<WorldInputBlocker>)>>,
) {
    if s.mode != GameMode::Math
        || s.help_open
        || !s.math_tools
        || s.library_open
        || s.math.choosing_level
        || s.math.solved
    {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let position = touches
        .iter_just_pressed()
        .next()
        .map(|t| t.position())
        .or_else(|| {
            if mouse.just_pressed(MouseButton::Left) {
                window.cursor_position()
            } else {
                None
            }
        });
    let Some(position) = position else {
        return;
    };
    if blockers.iter().any(|(node, transform)| {
        Rect::from_center_size(transform.translation().truncate(), node.size())
            .contains(position * window.scale_factor())
    }) {
        return;
    }
    if position.y < window.height() * 0.22 || position.y > window.height() * 0.76 {
        return;
    }
    let Ok((camera, transform)) = cameras.single() else {
        return;
    };
    let Ok(ray) = camera.viewport_to_world(transform, position) else {
        return;
    };
    if ray.direction.y.abs() < 0.001 {
        return;
    }
    let point = ray.origin + ray.direction * ((0.7 - ray.origin.y) / ray.direction.y);
    let delta = if (point.x + 5.3).abs() < 1.3 && (point.z - 1.).abs() < 1.5 {
        1
    } else if point.x.abs() < 4. && (point.z - 1.).abs() < 2.5 {
        -1
    } else {
        0
    };
    if delta != 0 {
        s.math.place(delta);
        s.ui_dirty = true;
        s.world_dirty = true;
    }
}

fn math_answer_button(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    value: i32,
    fill: Color,
    scale: f32,
    portrait: bool,
) {
    let ink = if portrait {
        Color::srgb(0.29, 0.23, 0.17)
    } else {
        Color::srgb(0.10, 0.11, 0.30)
    };
    parent
        .spawn((
            Node {
                width: Val::Px(if portrait { 220. * scale } else { 88. * scale }),
                height: Val::Px(if portrait { 102. * scale } else { 66. * scale }),
                justify_content: JustifyContent::FlexStart,
                align_items: AlignItems::Stretch,
                ..default()
            },
            BackgroundColor(ink),
            BorderRadius::all(Val::Px(17.)),
        ))
        .with_children(|shadow| {
            shadow
                .spawn((
                    Button,
                    ButtonTone(fill),
                    Action::MathAnswer(value),
                    Node {
                        width: Val::Percent(100.),
                        height: Val::Px(if portrait { 96. * scale } else { 60. * scale }),
                        min_height: Val::Px(if portrait { 96. * scale } else { 60. * scale }),
                        border: UiRect::all(Val::Px(3. * scale)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(fill),
                    BorderColor(ink),
                    BorderRadius::all(Val::Px(16. * scale)),
                ))
                .with_children(|button| {
                    label(
                        button,
                        art,
                        value.to_string(),
                        if portrait { 35. } else { 27. } * scale,
                        ink,
                    )
                });
        });
}

fn math_portrait_board(
    root: &mut ChildSpawnerCommands,
    art: &Art,
    game: &crate::math::MathGame,
    scale: f32,
    panel_ink: Color,
) {
    let opening_carrots = game.level == 0 && game.index == 0;
    root.spawn((
        WorldInputBlocker,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(250. * scale),
            left: Val::Px(14. * scale),
            right: Val::Px(14. * scale),
            height: Val::Px(322. * scale),
            padding: UiRect::all(Val::Px(16. * scale)),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            border: UiRect::all(Val::Px(2.)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.96, 0.92, 0.79)),
        BorderColor(panel_ink),
        BorderRadius::all(Val::Px(18.)),
    ))
    .with_children(|board| {
        label(
            board,
            art,
            if opening_carrots {
                "把胡萝卜数一数"
            } else {
                "用实物想一想"
            },
            18. * scale,
            panel_ink,
        );
        board
            .spawn(Node {
                width: Val::Percent(100.),
                justify_content: JustifyContent::SpaceEvenly,
                align_items: AlignItems::Center,
                ..row()
            })
            .with_children(|items| {
                for i in 0..5 {
                    items
                        .spawn((
                            Button,
                            Action::MathCountObject(i),
                            Node {
                                width: Val::Px(68. * scale),
                                height: Val::Px(130. * scale),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                row_gap: Val::Px(3. * scale),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ))
                        .with_children(|item| {
                            if opening_carrots {
                                item.spawn(Node {
                                    height: Val::Px(26. * scale),
                                    column_gap: Val::Px(2. * scale),
                                    align_items: AlignItems::FlexEnd,
                                    ..row()
                                })
                                .with_children(|leaves| {
                                    for width in [11., 15., 11.] {
                                        leaves.spawn((
                                            Node {
                                                width: Val::Px(width * scale),
                                                height: Val::Px((width + 10.) * scale),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb(0.27, 0.56, 0.28)),
                                            BorderRadius::all(Val::Px(12.)),
                                        ));
                                    }
                                });
                            }
                            item.spawn((
                                Node {
                                    width: Val::Px(40. * scale),
                                    height: Val::Px(58. * scale),
                                    border: UiRect::all(Val::Px(2.)),
                                    ..default()
                                },
                                BackgroundColor(if game.counted_mask & (1 << i) != 0 {
                                    Color::srgb(1., 0.75, 0.19)
                                } else if opening_carrots {
                                    Color::srgb(0.96, 0.44, 0.11)
                                } else {
                                    Color::srgb(0.86, 0.64, 0.27)
                                }),
                                BorderColor(Color::srgb(0.69, 0.29, 0.08)),
                                BorderRadius::all(Val::Px(24.)),
                            ));
                            label(item, art, (i + 1).to_string(), 17. * scale, panel_ink);
                        });
                }
            });
        label(
            board,
            art,
            format!("点击物件计数  ·  已数 {}", game.counted_mask.count_ones()),
            15. * scale,
            panel_ink,
        );
    });
}

fn math_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    let landscape = width > height;
    let scale = if landscape {
        (height / 540.).clamp(1., 1.45)
    } else {
        (width / 460.).clamp(0.82, 1.)
    };
    let content_width = if landscape {
        720. * scale
    } else {
        (width - 28.).min(512.)
    };
    if s.math.choosing_level {
        math_levels_ui(commands, s, art, width, height);
        return;
    }
    let g = &s.math;
    let stage = (g.correct_total / 2).min(3) as usize;
    let stage_accent = if !landscape {
        Color::srgb(0.31, 0.25, 0.18)
    } else {
        [
            Color::srgb(0.23, 0.42, 0.96),
            Color::srgb(0.96, 0.36, 0.65),
            Color::srgb(0.97, 0.62, 0.10),
            Color::srgb(0.62, 0.37, 0.96),
        ][stage]
    };
    let stage_glow = if !landscape {
        Color::srgb(0.99, 0.96, 0.84)
    } else {
        [
            Color::srgb(1.0, 0.97, 0.91),
            Color::srgb(0.86, 0.91, 1.0),
            Color::srgb(1.0, 0.92, 0.72),
            Color::srgb(1.0, 0.84, 0.93),
        ][stage]
    };
    let celebration = ["安静练习", "灯光亮起", "音乐加入", "庆典时刻"][stage];
    let decorations = ["", "✦", "✦  ♪  ✦", "✦  ♪  ★  ♫  ✦"][stage];
    let panel_ink = if landscape {
        Color::srgb(0.10, 0.11, 0.30)
    } else {
        Color::srgb(0.47, 0.34, 0.21)
    };
    let feedback = if g.solved {
        format!("答对啦！{}", g.question().explanation)
    } else if g.hinted {
        g.question().hint.into()
    } else if g.wrong.is_some() {
        format!("再试一次！舞台已经成长到第 {} 阶段。", stage + 1)
    } else if !landscape {
        "开动脑筋，一起数一数。".into()
    } else {
        "看题目，点下面的数字。拿不准就点「给我提示」。".into()
    };
    commands
        .spawn((
            UiRoot,
            Node {
                width: if landscape {
                    Val::Px(content_width)
                } else {
                    Val::Percent(100.)
                },
                height: Val::Percent(100.),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                align_self: AlignSelf::Center,
                padding: UiRect::all(Val::Px(14. * scale)),
                ..default()
            },
        ))
        .with_children(|root| {
            if !landscape {
                let mut background = ImageNode::new(art.math_portrait_background.clone());
                background.image_mode = NodeImageMode::Stretch;
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(-14. * scale),
                        top: Val::Px(-14. * scale),
                        width: Val::Px(width),
                        height: Val::Px(height),
                        ..default()
                    },
                    background,
                ));
                math_portrait_board(root, art, g, scale, panel_ink);
            }
            root.spawn((
                WorldInputBlocker,
                Node {
                    width: Val::Percent(100.),
                    padding: UiRect::all(Val::Px(if landscape { 12. } else { 0. })),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(if landscape { 5. } else { 10. }),
                    border: UiRect::all(Val::Px(if landscape { 3. } else { 0. })),
                    ..default()
                },
                BackgroundColor(if landscape { stage_glow } else { Color::NONE }),
                BorderColor(if landscape { panel_ink } else { Color::NONE }),
                BorderRadius::all(Val::Px(18.)),
            ))
            .with_children(|p| {
                if !landscape {
                    p.spawn((
                        Node {
                            width: Val::Percent(100.),
                            padding: UiRect::all(Val::Px(12.)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(3.),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.11, 0.16, 0.19)),
                        BorderRadius::all(Val::Px(18.)),
                    ))
                    .with_children(|header| {
                        header
                            .spawn(Node {
                                width: Val::Percent(100.),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                ..row()
                            })
                            .with_children(|row| {
                                label(row, art, "数学游乐岛", 25., Color::WHITE);
                                button(
                                    row,
                                    art,
                                    "返回",
                                    Action::Library,
                                    68.,
                                    34.,
                                    Color::srgb(0.34, 0.56, 0.31),
                                    Color::WHITE,
                                );
                            });
                        label(
                            header,
                            art,
                            format!(
                                "第 {}/8 题  ·  {}",
                                g.index + 1,
                                crate::math::LEVELS[g.level]
                            ),
                            15.,
                            Color::srgb(0.93, 0.92, 0.81),
                        );
                    });
                    p.spawn((
                        Node {
                            width: Val::Percent(100.),
                            padding: UiRect::all(Val::Px(12.)),
                            flex_direction: FlexDirection::Column,
                            row_gap: Val::Px(5.),
                            border: UiRect::all(Val::Px(2.)),
                            ..default()
                        },
                        BackgroundColor(stage_glow),
                        BorderColor(panel_ink),
                        BorderRadius::all(Val::Px(18.)),
                    ))
                    .with_children(|question| {
                        label(
                            question,
                            art,
                            g.question().prompt.replace('\n', " "),
                            23.,
                            panel_ink,
                        );
                        question.spawn(row()).with_children(|row| {
                            label(
                                row,
                                art,
                                format!("答对 {} 题", g.correct_total),
                                13.,
                                panel_ink,
                            );
                            for i in 0..8 {
                                row.spawn((
                                    Node {
                                        width: Val::Px(12.),
                                        height: Val::Px(12.),
                                        border: UiRect::all(Val::Px(1.)),
                                        ..default()
                                    },
                                    BackgroundColor(if i <= g.index {
                                        Color::srgb(0.42, 0.67, 0.38)
                                    } else {
                                        Color::WHITE
                                    }),
                                    BorderColor(panel_ink),
                                    BorderRadius::all(Val::Px(50.)),
                                ));
                            }
                            label(
                                row,
                                art,
                                format!("★ {}", g.stars.iter().sum::<usize>()),
                                13.,
                                panel_ink,
                            );
                        });
                        question.spawn(row()).with_children(|row| {
                            button(
                                row,
                                art,
                                "选难度",
                                Action::MathLevels,
                                76.,
                                31.,
                                Color::WHITE,
                                panel_ink,
                            );
                            button(
                                row,
                                art,
                                "怎么玩",
                                Action::Help,
                                76.,
                                31.,
                                Color::WHITE,
                                panel_ink,
                            );
                        });
                    });
                    return;
                }
                p.spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                })
                .with_children(|p| {
                    label(p, art, "数学游乐岛", 23., stage_accent);
                    label(
                        p,
                        art,
                        format!("{} · 第 {}/8 题", crate::math::LEVELS[g.level], g.index + 1),
                        14.,
                        Color::srgb(0.10, 0.11, 0.30),
                    );
                    label(
                        p,
                        art,
                        format!("★ {}", g.stars.iter().sum::<usize>()),
                        17.,
                        stage_accent,
                    );
                });
                p.spawn(row()).with_children(|p| {
                    button(
                        p,
                        art,
                        "选难度",
                        Action::MathLevels,
                        86.,
                        36.,
                        PAPER,
                        stage_accent,
                    );
                    button(
                        p,
                        art,
                        "怎么玩",
                        Action::Help,
                        86.,
                        36.,
                        PAPER,
                        stage_accent,
                    );
                    button(
                        p,
                        art,
                        "游戏库",
                        Action::Library,
                        86.,
                        36.,
                        PAPER,
                        stage_accent,
                    );
                });
                label(
                    p,
                    art,
                    g.question().prompt.replace('\n', " "),
                    26.,
                    Color::srgb(0.10, 0.11, 0.30),
                );
                p.spawn(row()).with_children(|p| {
                    label(
                        p,
                        art,
                        format!("答对 {} 题", g.correct_total),
                        15.,
                        stage_accent,
                    );
                    label(p, art, celebration, 15., Color::srgb(0.10, 0.11, 0.30));
                    if !decorations.is_empty() {
                        label(p, art, decorations, 17., stage_accent);
                    }
                });
                p.spawn(row()).with_children(|p| {
                    label(p, art, "本关", 13., Color::srgb(0.10, 0.11, 0.30));
                    for i in 0..8 {
                        let complete = i < g.index;
                        let current = i == g.index;
                        p.spawn((
                            Node {
                                width: Val::Px(17.),
                                height: Val::Px(17.),
                                border: UiRect::all(Val::Px(2.)),
                                ..default()
                            },
                            BackgroundColor(if complete {
                                Color::srgb(1.0, 0.82, 0.22)
                            } else if current {
                                stage_accent
                            } else {
                                Color::WHITE
                            }),
                            BorderColor(Color::srgb(0.10, 0.11, 0.30)),
                            BorderRadius::all(Val::Px(50.)),
                        ));
                    }
                });
            });
            root.spawn((
                WorldInputBlocker,
                Node {
                    width: Val::Percent(100.),
                    padding: UiRect::all(Val::Px(12.)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(7.),
                    border: UiRect::all(Val::Px(3.)),
                    ..default()
                },
                BackgroundColor(stage_glow),
                BorderColor(panel_ink),
                BorderRadius::all(Val::Px(18.)),
            ))
            .with_children(|p| {
                if landscape {
                    label(p, art, feedback.clone(), 16., stage_accent);
                }
                let choices = g.choices();
                if !landscape {
                    for row_index in 0..2 {
                        p.spawn(Node {
                            width: Val::Percent(100.),
                            justify_content: JustifyContent::Center,
                            column_gap: Val::Px(10.),
                            ..row()
                        })
                        .with_children(|p| {
                            for index in row_index * 2..row_index * 2 + 2 {
                                let value = choices[index];
                                let color = if g.solved && value == g.question().answer {
                                    Color::srgb(1.0, 0.82, 0.22)
                                } else if g.wrong == Some(value) {
                                    Color::srgb(0.78, 0.67, 1.0)
                                } else {
                                    Color::srgb(1.0, 0.985, 0.93)
                                };
                                math_answer_button(p, art, value, color, scale, true);
                            }
                        });
                    }
                } else {
                    p.spawn(row()).with_children(|p| {
                        for (index, value) in choices.into_iter().enumerate() {
                            let color = if g.solved && value == g.question().answer {
                                Color::srgb(1.0, 0.82, 0.22)
                            } else if g.wrong == Some(value) {
                                Color::srgb(0.78, 0.67, 1.0)
                            } else {
                                [
                                    Color::srgb(1.0, 0.49, 0.69),
                                    Color::srgb(0.43, 0.65, 1.0),
                                    Color::srgb(1.0, 0.82, 0.22),
                                    Color::srgb(0.35, 0.86, 0.68),
                                ][index]
                            };
                            math_answer_button(p, art, value, color, scale, false);
                        }
                    });
                }
                p.spawn(row()).with_children(|p| {
                    if g.solved {
                        button(
                            p,
                            art,
                            "答对了，下一题 →",
                            Action::MathNext,
                            220.,
                            52.,
                            stage_accent,
                            Color::WHITE,
                        );
                    } else {
                        button(
                            p,
                            art,
                            "给我提示",
                            Action::MathHint,
                            120.,
                            48.,
                            PAPER,
                            stage_accent,
                        );
                        button(
                            p,
                            art,
                            if s.math_tools {
                                "收起实物工具"
                            } else {
                                "我想摆实物"
                            },
                            Action::MathTools,
                            150.,
                            48.,
                            PAPER,
                            INK,
                        );
                    }
                });
                if s.math_tools && !g.solved {
                    p.spawn(row()).with_children(|p| {
                        button(
                            p,
                            art,
                            "拿回 1",
                            Action::MathPlace(-1),
                            85.,
                            48.,
                            PAPER,
                            INK,
                        );
                        button(p, art, "放入 1", Action::MathPlace(1), 85., 48., MINT, INK);
                        if g.level > 0 {
                            button(p, art, "+10", Action::MathPlace(10), 58., 48., MINT, INK);
                            button(p, art, "−10", Action::MathPlace(-10), 58., 48., PAPER, INK);
                        }
                        label(p, art, format!("已摆 {}", g.placed), 23., INK);
                        button(
                            p,
                            art,
                            if g.solved { "下一关" } else { "摆好啦" },
                            if g.solved {
                                Action::MathNext
                            } else {
                                Action::MathCheck
                            },
                            100.,
                            48.,
                            TEAL,
                            Color::WHITE,
                        );
                        button(p, art, "提示", Action::MathHint, 60., 38., PAPER, TEAL);
                        button(p, art, "转一转", Action::Rotate, 78., 44., PAPER, TEAL);
                    });
                }
                if landscape {
                    label(
                        p,
                        art,
                        if g.level == 0 {
                            "每根胡萝卜代表 1 · 答对解锁岛上小屋"
                        } else {
                            "紫色小积木代表 1 · 金色积木代表 10 · 答对建造奖励小屋"
                        },
                        13.,
                        MUTED,
                    );
                } else {
                    p.spawn((
                        Node {
                            width: Val::Percent(100.),
                            min_height: Val::Px(54.),
                            padding: UiRect::all(Val::Px(8.)),
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(12.),
                            border: UiRect::all(Val::Px(1.)),
                            ..row()
                        },
                        BackgroundColor(Color::srgb(1., 0.985, 0.92)),
                        BorderColor(panel_ink),
                        BorderRadius::all(Val::Px(15.)),
                    ))
                    .with_children(|speech| {
                        label(speech, art, "兔", 25., Color::srgb(0.34, 0.56, 0.31));
                        label(speech, art, feedback, 14., panel_ink);
                    });
                }
            });
        });
}

fn animate_math(
    time: Res<Time>,
    s: Res<Session>,
    mut travelers: Query<&mut Node, With<MathTraveler>>,
) {
    for mut node in &mut travelers {
        let target = 4. + (s.math.index as f32 + if s.math.solved { 1. } else { 0. }) * 10.5;
        let current = if let Val::Percent(value) = node.left {
            value
        } else {
            target
        };
        node.left = Val::Percent(current + (target - current) * (time.delta_secs() * 6.).min(1.));
        node.top = Val::Px(2. + (time.elapsed_secs() * 3.).sin() * 3.);
    }
}

fn math_levels_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    let landscape = width > height;
    let scale = if landscape {
        (height / 540.).clamp(1., 1.45)
    } else {
        (width / 460.).clamp(0.82, 1.)
    };
    let game = &s.math;
    let question = game.question();
    let purple = Color::srgb(0.40, 0.34, 0.79);
    let gold = Color::srgb(1., 0.79, 0.32);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::axes(Val::Px(32. * scale), Val::Px(16. * scale)),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(10.),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgb(0.08, 0.10, 0.23)),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Percent(100.),
                max_width: Val::Px(if landscape { 960. * scale } else { width - 32. }),
                justify_content: JustifyContent::SpaceBetween,
                ..row()
            })
            .with_children(|p| {
                label(p, art, "数学星球  /  一年级", 27., Color::WHITE);
                label(
                    p,
                    art,
                    format!("已点亮 {} / 40 颗星", game.stars.iter().sum::<usize>()),
                    17.,
                    gold,
                );
                button(
                    p,
                    art,
                    "游戏库",
                    Action::Library,
                    90.,
                    36.,
                    SLATE,
                    Color::WHITE,
                );
            });
            root.spawn(row()).with_children(|p| {
                for (i, name) in crate::math::LEVELS.iter().enumerate() {
                    button(
                        p,
                        art,
                        format!("{}  {} / 8", name, game.stars[i]),
                        Action::MathLevel(i),
                        150.,
                        38.,
                        if i == game.level { purple } else { SLATE },
                        Color::WHITE,
                    );
                }
            });
            root.spawn((
                Node {
                    width: Val::Percent(90.),
                    max_width: Val::Px(if landscape { 800. * scale } else { width - 48. }),
                    height: Val::Px(42.),
                    min_height: Val::Px(42.),
                    justify_content: JustifyContent::SpaceAround,
                    ..row()
                },
                BackgroundColor(Color::srgb(0.13, 0.17, 0.32)),
                BorderRadius::all(Val::Px(22.)),
            ))
            .with_children(|p| {
                for i in 0..8 {
                    label(
                        p,
                        art,
                        if i < game.stars[game.level] {
                            "★".to_owned()
                        } else {
                            format!("{}", i + 1)
                        },
                        21.,
                        if i < game.stars[game.level] {
                            gold
                        } else {
                            SOFT
                        },
                    );
                }
                p.spawn((
                    MathTraveler,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(4. + game.index as f32 * 10.5),
                        top: Val::Px(2.),
                        ..default()
                    },
                ))
                .with_children(|p| {
                    label(p, art, "◆", 28., MINT);
                });
            });
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    max_width: Val::Px(960.),
                    padding: UiRect::all(Val::Px(18.)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(10.),
                    ..default()
                },
                BackgroundColor(PAPER),
                BorderRadius::all(Val::Px(24.)),
            ))
            .with_children(|p| {
                label(
                    p,
                    art,
                    format!(
                        "{}星球  ·  第 {} / 8 关",
                        crate::math::LEVELS[game.level],
                        game.index + 1
                    ),
                    15.,
                    purple,
                );
                label(p, art, question.prompt, 26., INK);
                p.spawn(row()).with_children(|p| {
                    for value in game.choices() {
                        let color = if game.solved && value == question.answer {
                            TEAL
                        } else if game.wrong == Some(value) {
                            Color::srgb(0.73, 0.38, 0.32)
                        } else {
                            purple
                        };
                        button(
                            p,
                            art,
                            value.to_string(),
                            Action::MathAnswer(value),
                            130.,
                            48.,
                            color,
                            Color::WHITE,
                        );
                    }
                });
                let feedback = if game.solved {
                    format!("★ 答对了！ {}", question.explanation)
                } else if game.hinted {
                    format!("小提示：{}", question.hint)
                } else if game.wrong.is_some() {
                    "差一点，再想想！可以点下面的提示帮帮忙。".into()
                } else {
                    "慢慢想，不用抢时间。选出你的答案吧！".into()
                };
                label(
                    p,
                    art,
                    feedback,
                    17.,
                    if game.solved { TEAL } else { MUTED },
                );
                p.spawn(row()).with_children(|p| {
                    button(
                        p,
                        art,
                        "给我一个提示",
                        Action::MathHint,
                        148.,
                        38.,
                        Color::srgb(0.87, 0.89, 0.95),
                        INK,
                    );
                    if game.solved {
                        button(
                            p,
                            art,
                            if game.index == 7 {
                                if game.level == 4 {
                                    "完成冒险 · 再练一轮"
                                } else {
                                    "星球完成 · 下一站"
                                }
                            } else {
                                "收集星星 · 下一题"
                            },
                            Action::MathNext,
                            200.,
                            38.,
                            TEAL,
                            Color::WHITE,
                        );
                    }
                });
            });
            label(
                root,
                art,
                "数感启蒙 → 加减运算 → 生活应用 → 规律推理 → 竞赛思维",
                14.,
                SOFT,
            );
        });
}

fn ball_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    compact: bool,
    width: f32,
    height: f32,
) {
    if compact && height >= width {
        ball_portrait_ui(commands, s, art, width);
        return;
    }
    let upcoming_limit = if width < 1000. { 3 } else { 5 };
    let upcoming = s
        .ball
        .track
        .iter()
        .skip(s.ball.next)
        .take(upcoming_limit)
        .map(|item| match item.kind {
            BallKind::Number(value) => value.to_string(),
            BallKind::Trap => "陷阱".to_owned(),
            BallKind::Open => "空道".to_owned(),
        })
        .collect::<Vec<_>>()
        .join(" · ");
    let stage_name = ["合球练习", "轨道提速", "护盾闯关"][s.ball.stage()];
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(24.),
                    right: Val::Px(24.),
                    top: Val::Px(18.),
                    height: Val::Px(66.),
                    padding: UiRect::axes(Val::Px(18.), Val::Px(6.)),
                    ..row()
                },
                BackgroundColor(Color::srgba(0.05, 0.12, 0.16, 0.78)),
                BorderRadius::all(Val::Px(16.)),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(if width < 1000. { 8. } else { 16. }),
                    ..row()
                })
                .with_children(|line| {
                    ball_hud_text(
                        line,
                        art,
                        "2048 球球",
                        if width < 1000. { 18. } else { 25. },
                        Color::WHITE,
                        0.,
                        0.,
                    );
                    ball_hud_text(
                        line,
                        art,
                        format!(
                            "{}/3 {} · 球 {} · 分 {} · 盾 {} · 前 {}",
                            s.ball.stage() + 1,
                            stage_name,
                            s.ball.number,
                            s.ball.score,
                            s.ball.shields,
                            upcoming,
                        ),
                        if width < 1000. {
                            9.
                        } else if width < 1300. {
                            12.
                        } else if width < 1600. {
                            14.
                        } else {
                            16.
                        },
                        MINT,
                        1.,
                        1.,
                    );
                    ball_hud_text(
                        line,
                        art,
                        if s.ball.failed {
                            "撞到陷阱"
                        } else if s.ball.finished {
                            "完成"
                        } else {
                            "向前滚动中"
                        },
                        if width < 1000. { 12. } else { 15. },
                        MINT,
                        0.,
                        0.,
                    );
                    button(
                        line,
                        art,
                        "游戏库",
                        Action::Library,
                        if width < 1000. { 92. } else { 100. },
                        if width < 1000. { 38. } else { 42. },
                        SLATE,
                        Color::WHITE,
                    );
                });
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(24.),
                    right: Val::Px(24.),
                    bottom: Val::Px(18.),
                    padding: UiRect::all(Val::Px(12.)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                },
                BackgroundColor(Color::srgba(0.05, 0.12, 0.16, 0.86)),
                BorderRadius::all(Val::Px(18.)),
            ))
            .with_children(|p| {
                p.spawn(row()).with_children(|p| {
                    button(
                        p,
                        art,
                        "← 左道",
                        Action::BallLeft,
                        112.,
                        46.,
                        SLATE,
                        Color::WHITE,
                    );
                    button(
                        p,
                        art,
                        "右道 →",
                        Action::BallRight,
                        112.,
                        46.,
                        SLATE,
                        Color::WHITE,
                    );
                });
                label(p, art, &s.message, 16., Color::WHITE);
                p.spawn(row()).with_children(|p| {
                    button(
                        p,
                        art,
                        if s.ball.running {
                            "Ⅱ 暂停"
                        } else {
                            "▶ 开始"
                        },
                        Action::BallStart,
                        132.,
                        46.,
                        MINT,
                        NAVY,
                    );
                    button(
                        p,
                        art,
                        "再来一次",
                        Action::BallReset,
                        120.,
                        46.,
                        Color::srgb(0.92, 0.80, 0.62),
                        NAVY,
                    );
                });
            });
        });
}

fn ball_hud_text(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    text: impl Into<String>,
    size: f32,
    color: Color,
    flex_shrink: f32,
    flex_grow: f32,
) {
    parent.spawn((
        Node {
            min_width: Val::Px(0.),
            flex_shrink,
            flex_grow,
            ..default()
        },
        Text::new(text),
        TextFont {
            font: art.font.clone(),
            font_size: size,
            ..default()
        },
        TextColor(color),
        TextLayout::new_with_no_wrap(),
    ));
}

// 2048 is played one-handed on a tall screen: the board stays clear in the
// middle, while both lanes get a generous, thumb-sized target at the bottom.
// Swiping across the track remains available for players who prefer gestures.
fn ball_portrait_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32) {
    let lane_button_width = ((width - 54.) / 2.).clamp(84., 220.);
    let upcoming = s
        .ball
        .track
        .iter()
        .skip(s.ball.next)
        .take(3)
        .map(|item| match item.kind {
            BallKind::Number(value) => value.to_string(),
            BallKind::Trap => "陷阱".to_owned(),
            BallKind::Open => "空道".to_owned(),
        })
        .collect::<Vec<_>>()
        .join(" · ");
    let status = if s.ball.failed {
        "撞到陷阱"
    } else if s.ball.finished {
        "已完成"
    } else if s.ball.running {
        "滚动中"
    } else {
        "已暂停"
    };
    let stage_name = ["合球练习", "轨道提速", "护盾闯关"][s.ball.stage()];
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(14.),
                    right: Val::Px(14.),
                    top: Val::Px(12.),
                    height: Val::Px(104.),
                    padding: UiRect::axes(Val::Px(12.), Val::Px(8.)),
                    border: UiRect::all(Val::Px(1.5)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(4.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.22, 0.149, 0.122, 0.94)),
                BorderColor(Color::srgb(1.0, 0.73, 0.48)),
                BorderRadius::all(Val::Px(22.)),
            ))
            .with_children(|header| {
                header
                    .spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..row()
                    })
                    .with_children(|line| {
                        line.spawn(row()).with_children(|p| {
                            label(p, art, "2048 球球", 25., Color::srgb(1.0, 0.73, 0.48));
                            label(p, art, status, 15., Color::srgb(0.60, 0.82, 0.86));
                        });
                        button(
                            line,
                            art,
                            "游戏库",
                            Action::Library,
                            84.,
                            34.,
                            Color::srgb(0.24, 0.39, 0.42),
                            Color::WHITE,
                        );
                    });
                header
                    .spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|line| {
                        label(
                            line,
                            art,
                            format!(
                                "{}段·{}  球{}  分{} 盾{}",
                                s.ball.stage() + 1,
                                stage_name,
                                s.ball.number,
                                s.ball.score,
                                s.ball.shields
                            ),
                            if width < 420. { 12. } else { 14. },
                            Color::srgb(1.0, 0.86, 0.68),
                        );
                    });
                header
                    .spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::Center,
                        ..default()
                    })
                    .with_children(|line| {
                        label(
                            line,
                            art,
                            format!("前方 {upcoming}"),
                            if width < 420. { 12. } else { 14. },
                            Color::srgb(0.73, 0.83, 0.80),
                        );
                    });
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(14.),
                    right: Val::Px(14.),
                    bottom: Val::Px(12.),
                    height: Val::Px(164.),
                    padding: UiRect::all(Val::Px(8.)),
                    border: UiRect::all(Val::Px(1.5)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.22, 0.149, 0.122, 0.96)),
                BorderColor(Color::srgb(1.0, 0.73, 0.48)),
                BorderRadius::all(Val::Px(24.)),
            ))
            .with_children(|controls| {
                controls
                    .spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..row()
                    })
                    .with_children(|line| {
                        label(
                            line,
                            art,
                            "滑动或点按换道",
                            14.,
                            Color::srgb(0.73, 0.83, 0.80),
                        );
                        line.spawn(row()).with_children(|p| {
                            button(
                                p,
                                art,
                                if s.ball.running { "暂停" } else { "开始" },
                                Action::BallStart,
                                70.,
                                34.,
                                Color::srgb(0.99, 0.73, 0.24),
                                Color::srgb(0.19, 0.34, 0.35),
                            );
                            button(
                                p,
                                art,
                                "重来",
                                Action::BallReset,
                                62.,
                                34.,
                                Color::srgb(0.60, 0.82, 0.86),
                                Color::srgb(0.15, 0.23, 0.25),
                            );
                        });
                    });
                controls
                    .spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(10.),
                        ..row()
                    })
                    .with_children(|line| {
                        button(
                            line,
                            art,
                            "←  左道",
                            Action::BallLeft,
                            lane_button_width,
                            78.,
                            Color::srgb(0.24, 0.45, 0.51),
                            Color::WHITE,
                        );
                        button(
                            line,
                            art,
                            "右道  →",
                            Action::BallRight,
                            lane_button_width,
                            78.,
                            Color::srgb(0.78, 0.42, 0.24),
                            Color::WHITE,
                        );
                    });
            });
        });
}

fn mission_index(mode: GameMode) -> Option<usize> {
    match mode {
        GameMode::Firefighters => Some(0),
        GameMode::Detective => Some(1),
        GameMode::SpaceFarm => Some(2),
        _ => None,
    }
}
fn tetris_color(cell: u8) -> Color {
    match cell {
        1 => Color::srgb(0.20, 0.82, 0.94),
        2 => Color::srgb(0.96, 0.78, 0.20),
        3 => Color::srgb(0.72, 0.35, 0.94),
        4 => Color::srgb(0.30, 0.82, 0.47),
        5 => Color::srgb(0.94, 0.32, 0.40),
        6 => Color::srgb(0.28, 0.44, 0.91),
        7 => Color::srgb(0.94, 0.54, 0.20),
        _ => Color::srgb(0.10, 0.13, 0.25),
    }
}

fn backdrop_cover_bounds(
    view_width: f32,
    view_height: f32,
    image_width: f32,
    image_height: f32,
) -> (f32, f32, f32, f32) {
    let scale = (view_width / image_width).max(view_height / image_height);
    let drawn_width = image_width * scale;
    let drawn_height = image_height * scale;
    (
        (view_width - drawn_width) * 0.5,
        (view_height - drawn_height) * 0.5,
        drawn_width,
        drawn_height,
    )
}

fn tetris_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    _compact: bool,
    width: f32,
    height: f32,
) {
    let g = &s.tetris;
    let landscape = width > height;
    if landscape {
        tetris_landscape_ui(commands, s, art, width, height);
        return;
    }
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        backdrop_cover_bounds(width, height, 941., 1672.);
    let compact_landscape = landscape && (height < 500. || width < 850.);
    let narrow_landscape = landscape && width < 560.;
    let pad = if width <= 600. || height <= 600. {
        6.
    } else {
        16.
    };
    let top_h = if landscape {
        (height * 0.13).clamp(34., 48.)
    } else {
        // Two compact information lines share the top strip; budget their
        // actual height so the playfield does not collide with the HUD.
        (height * 0.10).clamp(68., 92.)
    };
    let controls_h = if landscape {
        (height * 0.15).clamp(38., 56.)
    } else {
        // The four primary touch actions fit on one low-profile row.
        (height * 0.06).clamp(48., 56.)
    };
    let scene_gap = if landscape { 28. } else { 8. };
    let cell = ((height - top_h - controls_h - pad * 2. - scene_gap) / TETRIS_HEIGHT as f32)
        .min((width - pad * 2. - 24.) / TETRIS_WIDTH as f32)
        // Do not force a desktop-sized cell onto extremely short viewports;
        // the lower bound previously made the board overflow its HUD rows.
        .max(3.);
    let board_width = cell * TETRIS_WIDTH as f32;
    let board_height = cell * TETRIS_HEIGHT as f32;
    let control_surface = Color::srgba(0.025, 0.075, 0.16, 0.30);
    let mut ghost_y = g.y;
    while !g.failed && g.valid(g.x, ghost_y + 1, g.rotation) {
        ghost_y += 1;
    }
    let ghost_cells = TetrisGame::cells(g.kind, g.rotation).map(|(x, y)| (g.x + x, ghost_y + y));
    let bg = Color::srgb(0.025, 0.035, 0.12);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(pad)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                row_gap: Val::Px(4.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(bg),
            BorderColor(Color::srgb(0.12, 0.39, 0.87)),
        ))
        .with_children(|root| {
            let mut backdrop = ImageNode::new(art.tetris_portrait_backdrop.clone());
            backdrop.image_mode = NodeImageMode::Stretch;
            root.spawn((
                backdrop,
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
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.008, 0.018, 0.06, 0.18)),
            ));

            let top = |parent: &mut ChildSpawnerCommands| {
                parent
                    .spawn(Node {
                        width: Val::Percent(100.),
                        max_width: Val::Px(width - pad * 2.),
                        height: Val::Px(if landscape { top_h } else { 38. }),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::SpaceBetween,
                        column_gap: Val::Px(if compact_landscape { 3. } else { 8. }),
                        ..row()
                    })
                    .with_children(|bar| {
                        label(
                            bar,
                            art,
                            if narrow_landscape {
                                "方块"
                            } else if g.challenge {
                                "方块消消乐 · 挑战"
                            } else {
                                "方块消消乐"
                            },
                            if narrow_landscape {
                                12.
                            } else if compact_landscape {
                                15.
                            } else if landscape {
                                20.
                            } else {
                                18.
                            },
                            Color::WHITE,
                        );
                        label(
                            bar,
                            art,
                            if narrow_landscape {
                                format!("分 {}", g.score)
                            } else {
                                format!("得分 {}", g.score)
                            },
                            if narrow_landscape {
                                11.
                            } else if compact_landscape {
                                12.
                            } else if landscape {
                                17.
                            } else {
                                14.
                            },
                            Color::WHITE,
                        );
                        label(
                            bar,
                            art,
                            if narrow_landscape {
                                format!("行 {}", g.lines)
                            } else {
                                format!("消行 {}", g.lines)
                            },
                            if narrow_landscape {
                                11.
                            } else if compact_landscape {
                                12.
                            } else if landscape {
                                17.
                            } else {
                                14.
                            },
                            Color::WHITE,
                        );
                        if g.challenge && !compact_landscape {
                            label(
                                bar,
                                art,
                                format!("目标 {}/8", g.lines.min(TETRIS_CHALLENGE_LINES)),
                                14.,
                                Color::srgb(1., 0.77, 0.25),
                            );
                        }
                        tetris_next_preview(
                            bar,
                            art,
                            g.next,
                            if narrow_landscape {
                                6.
                            } else if compact_landscape {
                                8.
                            } else if landscape {
                                12.
                            } else {
                                9.
                            },
                        );
                        button(
                            bar,
                            art,
                            if compact_landscape {
                                if g.challenge { "自由" } else { "挑战" }
                            } else if g.challenge {
                                "自由模式"
                            } else {
                                "挑战模式"
                            },
                            Action::TetrisMode,
                            if narrow_landscape {
                                42.
                            } else if compact_landscape {
                                58.
                            } else if landscape {
                                104.
                            } else {
                                86.
                            },
                            if compact_landscape {
                                28.
                            } else if landscape {
                                34.
                            } else {
                                30.
                            },
                            Color::srgba(0.28, 0.26, 0.62, 0.62),
                            Color::WHITE,
                        );
                        button(
                            bar,
                            art,
                            if compact_landscape {
                                "返回"
                            } else {
                                "游戏库"
                            },
                            Action::Library,
                            if narrow_landscape {
                                36.
                            } else if compact_landscape {
                                48.
                            } else if landscape {
                                84.
                            } else {
                                70.
                            },
                            if compact_landscape {
                                28.
                            } else if landscape {
                                34.
                            } else {
                                30.
                            },
                            Color::srgba(0.08, 0.19, 0.43, 0.56),
                            Color::WHITE,
                        );
                    });
            };
            if landscape {
                top(root);
            } else {
                root.spawn(Node {
                    width: Val::Percent(100.),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.),
                    ..default()
                })
                .with_children(|head| {
                    head.spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row()
                    })
                    .with_children(|line| {
                        label(
                            line,
                            art,
                            if g.challenge {
                                "方块消消乐 · 挑战"
                            } else {
                                "方块消消乐"
                            },
                            20.,
                            Color::WHITE,
                        );
                        button(
                            line,
                            art,
                            "重开",
                            Action::TetrisReset,
                            54.,
                            30.,
                            Color::srgba(0.08, 0.19, 0.43, 0.56),
                            Color::WHITE,
                        );
                        button(
                            line,
                            art,
                            "游戏库",
                            Action::Library,
                            82.,
                            32.,
                            Color::srgba(0.08, 0.19, 0.43, 0.56),
                            Color::WHITE,
                        );
                    });
                    head.spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..row()
                    })
                    .with_children(|line| {
                        label(line, art, format!("分数 {}", g.score), 14., Color::WHITE);
                        label(line, art, format!("消行 {}", g.lines), 14., Color::WHITE);
                        if g.challenge {
                            label(
                                line,
                                art,
                                format!("目标 {}/8", g.lines.min(TETRIS_CHALLENGE_LINES)),
                                13.,
                                Color::srgb(1., 0.77, 0.25),
                            );
                        }
                        tetris_next_preview(line, art, g.next, 8.);
                        button(
                            line,
                            art,
                            if g.challenge { "自由" } else { "挑战" },
                            Action::TetrisMode,
                            66.,
                            28.,
                            Color::srgba(0.28, 0.26, 0.62, 0.62),
                            Color::WHITE,
                        );
                    });
                });
            }

            root.spawn((
                Node {
                    width: Val::Px(board_width + 6.),
                    height: Val::Px(board_height + 6.),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(Val::Px(3.)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.012, 0.025, 0.075)),
                BorderColor(Color::srgb(0.72, 0.45, 1.)),
                BorderRadius::all(Val::Px(9.)),
            ))
            .with_children(|board| {
                for y in 0..TETRIS_HEIGHT {
                    board
                        .spawn(Node {
                            width: Val::Px(board_width),
                            height: Val::Px(cell),
                            column_gap: Val::Px(1.),
                            ..row()
                        })
                        .with_children(|line| {
                            for x in 0..TETRIS_WIDTH {
                                let value = g.cell(x, y);
                                let ghost = value == 0
                                    && !g.failed
                                    && !g.won
                                    && ghost_cells.contains(&(x as i8, y as i8));
                                line.spawn((
                                    Node {
                                        width: Val::Px(cell - 1.),
                                        height: Val::Px(cell - 1.),
                                        border: UiRect::all(Val::Px(if value == 0 {
                                            1.
                                        } else {
                                            2.
                                        })),
                                        ..default()
                                    },
                                    BackgroundColor(if ghost {
                                        Color::srgba(0.31, 0.53, 0.91, 0.18)
                                    } else {
                                        tetris_color(value)
                                    }),
                                    BorderColor(if value == 0 {
                                        if ghost {
                                            Color::srgb(0.40, 0.70, 1.)
                                        } else {
                                            Color::srgb(0.10, 0.19, 0.36)
                                        }
                                    } else {
                                        Color::srgb(0.74, 0.89, 1.)
                                    }),
                                    BorderRadius::all(Val::Px(if cell > 32. { 4. } else { 2. })),
                                ));
                                if value > 0 {
                                    line.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(x as f32 * cell + 3.),
                                            top: Val::Px(3.),
                                            width: Val::Px((cell - 8.).max(4.)),
                                            height: Val::Px((cell * 0.12).max(3.)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1., 1., 1., 0.35)),
                                        BorderRadius::all(Val::Px(5.)),
                                    ));
                                }
                            }
                        });
                }
            });

            if landscape {
                root.spawn(Node {
                    width: Val::Percent(100.),
                    max_width: Val::Px(width - pad * 2.),
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(6.),
                    ..row()
                })
                .with_children(|controls| {
                    let button_w = ((width - pad * 2. - 30.) / 6.).clamp(24., 132.);
                    let button_h = (height * 0.15).clamp(34., 48.);
                    for (text, action, color) in [
                        ("←", Action::TetrisLeft, control_surface),
                        ("转", Action::TetrisRotate, control_surface),
                        ("↓", Action::TetrisDown, control_surface),
                        ("↓↓", Action::TetrisDrop, control_surface),
                        ("→", Action::TetrisRight, control_surface),
                        ("重来", Action::TetrisReset, control_surface),
                    ] {
                        button(
                            controls,
                            art,
                            text,
                            action,
                            button_w,
                            button_h,
                            color,
                            Color::WHITE,
                        );
                    }
                });
            } else {
                root.spawn(Node {
                    width: Val::Percent(100.),
                    max_width: Val::Px(width - pad * 2.),
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(5.),
                    ..row()
                })
                .with_children(|controls| {
                    let w = ((width - pad * 2. - 15.) / 4.).clamp(36., 120.);
                    for text_action in [
                        ("←", Action::TetrisLeft),
                        ("旋转", Action::TetrisRotate),
                        ("→", Action::TetrisRight),
                        ("落底", Action::TetrisDrop),
                    ] {
                        button(
                            controls,
                            art,
                            text_action.0,
                            text_action.1,
                            w,
                            48.,
                            control_surface,
                            Color::WHITE,
                        );
                    }
                });
            }

            if g.failed || g.won {
                let end_width = (width - pad * 2.).clamp(120., 290.);
                let end_height = (height - pad * 2.).min(150.).max(112.);
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px((width - end_width) * 0.5),
                        top: Val::Px((height - end_height) * 0.5),
                        width: Val::Px(end_width),
                        height: Val::Px(end_height),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        row_gap: Val::Px(12.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.05, 0.12, 0.94)),
                    BorderRadius::all(Val::Px(18.)),
                ))
                .with_children(|panel| {
                    label(
                        panel,
                        art,
                        if g.won {
                            "挑战完成！"
                        } else {
                            "方块堆满啦"
                        },
                        24.,
                        Color::WHITE,
                    );
                    label(
                        panel,
                        art,
                        format!("得分 {} · 消除 {} 行", g.score, g.lines),
                        16.,
                        SOFT,
                    );
                    button(
                        panel,
                        art,
                        "重新开始",
                        Action::TetrisReset,
                        (end_width - 32.).clamp(88., 130.),
                        46.,
                        Color::srgb(0.31, 0.63, 0.84),
                        Color::WHITE,
                    );
                });
            }
        });
}

fn tetris_landscape_ui(commands: &mut Commands, s: &Session, art: &Art, width: f32, height: f32) {
    let g = &s.tetris;
    let compact = width < 760. || height < 420.;
    let tiny = width < 520.;
    let pad = (height * 0.025).clamp(8., 18.);
    // v9 follows the arcade concept: a narrow status line and a large centered
    // well. Landscape uses keyboard input so the board keeps the full height.
    // Leave room for the 36 px desktop buttons above the board frame.
    let top_h = if compact {
        (height * 0.09).clamp(48., 54.)
    } else {
        (height * 0.06).clamp(44., 54.)
    };
    let board_frame = 6.;
    let cell = ((height - top_h - board_frame) / TETRIS_HEIGHT as f32)
        .min((width - pad * 2.) / TETRIS_WIDTH as f32)
        .max(3.);
    let board_width = cell * TETRIS_WIDTH as f32;
    let board_height = cell * TETRIS_HEIGHT as f32;
    // Keep the board centered in the area below the HUD.
    let board_left = ((width - board_width) * 0.5).max(pad);
    let board_top = top_h + ((height - top_h - board_frame - board_height) * 0.5).max(0.);
    let bg = Color::srgb(0.025, 0.035, 0.12);
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        backdrop_cover_bounds(width, height, 1672., 941.);
    let mut ghost_y = g.y;
    while !g.failed && g.valid(g.x, ghost_y + 1, g.rotation) {
        ghost_y += 1;
    }
    let ghost_cells = TetrisGame::cells(g.kind, g.rotation).map(|(x, y)| (g.x + x, ghost_y + y));
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(bg),
        ))
        .with_children(|root| {
            let mut backdrop = ImageNode::new(art.tetris_landscape_backdrop.clone());
            backdrop.image_mode = NodeImageMode::Stretch;
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(backdrop_left),
                    top: Val::Px(backdrop_top),
                    width: Val::Px(backdrop_width),
                    height: Val::Px(backdrop_height),
                    ..default()
                },
                backdrop,
            ));
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.008, 0.018, 0.06, 0.22)),
            ));

            // Keep session controls and compact round stats in the slim header.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(pad),
                    right: Val::Px(pad),
                    top: Val::Px(6.),
                    height: Val::Px(top_h - 8.),
                    padding: UiRect::horizontal(Val::Px(if tiny { 6. } else { 12. })),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(if tiny { 4. } else { 8. }),
                    ..row()
                },
                BackgroundColor(Color::srgba(0.008, 0.018, 0.06, 0.20)),
                BorderRadius::all(Val::Px(8.)),
            ))
            .with_children(|header| {
                if tiny {
                    label(header, art, "方块", 13., Color::WHITE);
                    label(
                        header,
                        art,
                        format!("分 {}  ·  行 {}", g.score, g.lines),
                        11.,
                        Color::WHITE,
                    );
                    tetris_next_preview(header, art, g.next, 6.);
                    button(
                        header,
                        art,
                        if g.challenge { "自由" } else { "挑战" },
                        Action::TetrisMode,
                        36.,
                        26.,
                        Color::srgba(0.28, 0.26, 0.62, 0.62),
                        Color::WHITE,
                    );
                    button(
                        header,
                        art,
                        "重开",
                        Action::TetrisReset,
                        38.,
                        26.,
                        Color::srgba(0.08, 0.19, 0.43, 0.56),
                        Color::WHITE,
                    );
                    button(
                        header,
                        art,
                        "库",
                        Action::Library,
                        30.,
                        26.,
                        Color::srgba(0.08, 0.19, 0.43, 0.56),
                        Color::WHITE,
                    );
                } else {
                    label(
                        header,
                        art,
                        "方块消消乐",
                        if compact { 14. } else { 18. },
                        Color::WHITE,
                    );
                    label(
                        header,
                        art,
                        format!("分数 {}  ·  消行 {}", g.score, g.lines),
                        if compact { 11. } else { 14. },
                        Color::WHITE,
                    );
                    tetris_next_preview(header, art, g.next, if compact { 10. } else { 12. });
                    button(
                        header,
                        art,
                        if compact {
                            if g.challenge { "自由" } else { "挑战" }
                        } else if g.challenge {
                            "自由模式"
                        } else {
                            "挑战模式"
                        },
                        Action::TetrisMode,
                        if compact { 50. } else { 104. },
                        if compact { 28. } else { 36. },
                        Color::srgba(0.28, 0.26, 0.62, 0.62),
                        Color::WHITE,
                    );
                    button(
                        header,
                        art,
                        if compact { "返回" } else { "游戏库" },
                        Action::Library,
                        if compact { 48. } else { 84. },
                        if compact { 28. } else { 36. },
                        Color::srgba(0.08, 0.19, 0.43, 0.56),
                        Color::WHITE,
                    );
                    button(
                        header,
                        art,
                        if compact { "重开" } else { "重新开始" },
                        Action::TetrisReset,
                        if compact { 46. } else { 86. },
                        if compact { 28. } else { 36. },
                        Color::srgba(0.08, 0.19, 0.43, 0.56),
                        Color::WHITE,
                    );
                }
            });

            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(board_left - 3.),
                    top: Val::Px(board_top - 3.),
                    width: Val::Px(board_width + 6.),
                    height: Val::Px(board_height + 6.),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(Val::Px(3.)),
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.012, 0.025, 0.075)),
                BorderColor(Color::srgb(0.72, 0.45, 1.)),
                BorderRadius::all(Val::Px(9.)),
            ))
            .with_children(|board| {
                for y in 0..TETRIS_HEIGHT {
                    board
                        .spawn(Node {
                            width: Val::Px(board_width),
                            height: Val::Px(cell),
                            column_gap: Val::Px(1.),
                            ..row()
                        })
                        .with_children(|line| {
                            for x in 0..TETRIS_WIDTH {
                                let value = g.cell(x, y);
                                let ghost = value == 0
                                    && !g.failed
                                    && !g.won
                                    && ghost_cells.contains(&(x as i8, y as i8));
                                line.spawn((
                                    Node {
                                        width: Val::Px(cell - 1.),
                                        height: Val::Px(cell - 1.),
                                        border: UiRect::all(Val::Px(if value == 0 {
                                            1.
                                        } else {
                                            2.
                                        })),
                                        ..default()
                                    },
                                    BackgroundColor(if ghost {
                                        Color::srgba(0.31, 0.53, 0.91, 0.18)
                                    } else {
                                        tetris_color(value)
                                    }),
                                    BorderColor(if value == 0 {
                                        if ghost {
                                            Color::srgb(0.40, 0.70, 1.)
                                        } else {
                                            Color::srgb(0.10, 0.19, 0.36)
                                        }
                                    } else {
                                        Color::srgb(0.74, 0.89, 1.)
                                    }),
                                    BorderRadius::all(Val::Px(if cell > 32. { 4. } else { 2. })),
                                ));
                                if value > 0 {
                                    line.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(x as f32 * cell + 3.),
                                            top: Val::Px(3.),
                                            width: Val::Px((cell - 8.).max(4.)),
                                            height: Val::Px((cell * 0.12).max(3.)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1., 1., 1., 0.35)),
                                        BorderRadius::all(Val::Px(5.)),
                                    ));
                                }
                            }
                        });
                }
            });

            if g.failed || g.won {
                let end_width = (board_width - 24.).clamp(100., 290.);
                let end_height = (board_height - 24.).clamp(104., 150.);
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(board_left + (board_width - end_width) * 0.5),
                        top: Val::Px(board_top + (board_height - end_height) * 0.5),
                        width: Val::Px(end_width),
                        height: Val::Px(end_height),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        row_gap: Val::Px(10.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.04, 0.05, 0.12, 0.94)),
                    BorderRadius::all(Val::Px(18.)),
                ))
                .with_children(|panel| {
                    label(
                        panel,
                        art,
                        if g.won {
                            "挑战完成！"
                        } else {
                            "方块堆满啦"
                        },
                        if compact { 16. } else { 22. },
                        Color::WHITE,
                    );
                    label(
                        panel,
                        art,
                        format!("得分 {} · 消除 {} 行", g.score, g.lines),
                        if compact { 11. } else { 14. },
                        Color::srgb(0.84, 0.89, 0.98),
                    );
                    button(
                        panel,
                        art,
                        "重新开始",
                        Action::TetrisReset,
                        (end_width * 0.62).clamp(72., 180.),
                        if compact { 34. } else { 42. },
                        Color::srgb(0.31, 0.63, 0.84),
                        Color::WHITE,
                    );
                });
            }
        });
}

fn tetris_landscape_touch_metrics(width: f32, pad: f32) -> (f32, f32) {
    let available = (width - pad * 2.).max(0.);
    let gap = (width * 0.015).clamp(1., 8.).min(available / 3.);
    let button = ((available - gap * 3.) / 4.).clamp(0., 160.);
    (gap, button)
}

fn tetris_next_preview(parent: &mut ChildSpawnerCommands, art: &Art, kind: u8, cell: f32) {
    let cells = TetrisGame::cells(kind, 0);
    let left = f32::from(cells.iter().map(|&(x, _)| x).min().unwrap());
    let right = f32::from(cells.iter().map(|&(x, _)| x).max().unwrap());
    let top = f32::from(cells.iter().map(|&(_, y)| y).min().unwrap());
    let bottom = f32::from(cells.iter().map(|&(_, y)| y).max().unwrap());
    let x_offset = (3. - left - right) * 0.5;
    let y_offset = (1. - top - bottom) * 0.5;
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: Val::Px(4.),
            flex_shrink: 0.,
            ..row()
        })
        .with_children(|preview| {
            label(preview, art, "下个", 12., Color::srgb(0.72, 0.83, 0.98));
            preview
                .spawn(Node {
                    width: Val::Px(cell * 4.),
                    height: Val::Px(cell * 2.),
                    flex_shrink: 0.,
                    ..default()
                })
                .with_children(|shape| {
                    for (x, y) in cells {
                        shape.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px((f32::from(x) + x_offset) * cell),
                                top: Val::Px((f32::from(y) + y_offset) * cell),
                                width: Val::Px(cell),
                                height: Val::Px(cell),
                                border: UiRect::all(Val::Px(1.)),
                                ..default()
                            },
                            BackgroundColor(tetris_color(kind + 1)),
                            BorderColor(Color::srgba(1., 1., 1., 0.58)),
                        ));
                    }
                });
        });
}

fn piano_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    compact: bool,
    width: f32,
    height: f32,
) {
    let g = &s.piano;
    if width > height {
        piano_landscape_ui(commands, g, art, compact, width, height);
        return;
    }
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        backdrop_cover_bounds(width, height, 1672., 941.);
    let landscape = width > height;
    let compact_landscape = compact && landscape;
    let ultra_short_landscape = compact_landscape && height < 340.;
    let content_max_width = if landscape {
        (width - if compact_landscape { 12. } else { 32. }).max(0.)
    } else {
        900.
    };
    let key_button_width = ((width - 48.) / 4.).max(44.);
    let mode_button_width = ((width - 64.) / 3.).max(44.);
    let key_colors = [
        Color::srgb(239. / 255., 79. / 255., 143. / 255.),
        Color::srgb(245. / 255., 170. / 255., 53. / 255.),
        Color::srgb(54. / 255., 199. / 255., 216. / 255.),
        Color::srgb(115. / 255., 212. / 255., 87. / 255.),
    ];
    let note = g.target();
    let stage_min_height = if ultra_short_landscape {
        // Below 340 logical pixels, shrink the lane with the viewport so the
        // header, feedback, and four live keys still stay on screen.
        (height - 245.).clamp(40., 72.)
    } else if compact {
        120.
    } else {
        180.
    };
    let note_top = 8. + (g.fall / 3.2).clamp(0., 1.) * if compact_landscape { 58. } else { 62. };
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                padding: UiRect::all(Val::Px(if compact_landscape {
                    6.
                } else if compact {
                    10.
                } else {
                    16.
                })),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(if compact_landscape { 4. } else { 8. }),
                ..default()
            },
            BackgroundColor(Color::srgb(0.055, 0.035, 0.12)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(backdrop_left),
                    top: Val::Px(backdrop_top),
                    width: Val::Px(backdrop_width),
                    height: Val::Px(backdrop_height),
                    ..default()
                },
                ImageNode::new(art.piano_stage.clone()),
            ));
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    max_width: Val::Px(content_max_width),
                    padding: UiRect::axes(Val::Px(10.), Val::Px(6.)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    flex_wrap: FlexWrap::Wrap,
                    row_gap: Val::Px(6.),
                    ..row()
                },
                BackgroundColor(Color::srgba(0.09, 0.04, 0.22, 0.88)),
                BorderColor(Color::srgba(0.76, 0.54, 1.0, 0.40)),
                BorderRadius::all(Val::Px(12.)),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    width: if width < 440. {
                        Val::Percent(100.)
                    } else {
                        Val::Auto
                    },
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|p| {
                    label(
                        p,
                        art,
                        "彩虹钢琴派对",
                        if compact_landscape { 22. } else { 23. },
                        Color::srgb(1.0, 0.48, 0.82),
                    );
                    if compact_landscape && !ultra_short_landscape {
                        label(
                            p,
                            art,
                            "四键演奏 · 单音、节奏与三音和弦",
                            if compact_landscape { 12. } else { 15. },
                            SOFT,
                        );
                    }
                });
                button(
                    p,
                    art,
                    "?",
                    Action::Help,
                    44.,
                    if ultra_short_landscape { 32. } else { 44. },
                    PAPER,
                    TEAL,
                );
                button(
                    p,
                    art,
                    "重开",
                    Action::PianoReset,
                    54.,
                    44.,
                    Color::srgb(0.32, 0.38, 0.66),
                    Color::WHITE,
                );
                button(
                    p,
                    art,
                    "游戏库",
                    Action::Library,
                    82.,
                    44.,
                    SLATE,
                    Color::WHITE,
                );
            });
            root.spawn((Node {
                width: Val::Percent(100.),
                max_width: Val::Px(content_max_width),
                flex_grow: 1.,
                min_height: Val::Px(0.),
                padding: UiRect::all(Val::Px(if compact_landscape {
                    4.
                } else if compact {
                    14.
                } else {
                    20.
                })),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(if compact_landscape { 3. } else { 12. }),
                ..default()
            },))
                .with_children(|p| {
                    p.spawn((
                        Node {
                            width: Val::Percent(100.),
                            padding: UiRect::axes(Val::Px(8.), Val::Px(5.)),
                            justify_content: JustifyContent::SpaceBetween,
                            ..row()
                        },
                        BackgroundColor(Color::srgba(0.09, 0.04, 0.22, 0.80)),
                        BorderRadius::all(Val::Px(10.)),
                    ))
                    .with_children(|p| {
                        label(
                            p,
                            art,
                            "当前演奏",
                            if compact_landscape { 16. } else { 20. },
                            Color::WHITE,
                        );
                        label(
                            p,
                            art,
                            format!(
                                "得分 {}  ·  连击 {}  ·  {}/{} 音符",
                                g.score,
                                g.combo,
                                g.step % PIANO_NOTES.len() + 1,
                                PIANO_NOTES.len()
                            ),
                            if compact_landscape { 13. } else { 16. },
                            SOFT,
                        );
                    });
                    p.spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(8.),
                        ..row()
                    })
                    .with_children(|tabs| {
                        for (mode, title) in [(0, "自由练习"), (1, "节奏挑战"), (2, "和弦合奏")]
                        {
                            button(
                                tabs,
                                art,
                                title,
                                Action::PianoMode(mode),
                                mode_button_width,
                                if ultra_short_landscape {
                                    26.
                                } else if compact_landscape {
                                    30.
                                } else {
                                    38.
                                },
                                if g.mode == mode {
                                    Color::srgb(0.67, 0.32, 0.67)
                                } else {
                                    Color::srgb(0.25, 0.29, 0.50)
                                },
                                Color::WHITE,
                            );
                        }
                    });
                    p.spawn((
                        Node {
                            width: Val::Percent(100.),
                            flex_grow: 1.,
                            min_height: Val::Px(stage_min_height),
                            position_type: PositionType::Relative,
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        // Keep the stage art visible through the play lanes. The
                        // previous near-opaque slab made the main play area read
                        // as a control panel and hid the approved full-screen set.
                        BackgroundColor(Color::srgba(0.035, 0.025, 0.10, 0.18)),
                    ))
                    .with_children(|stage| {
                        for lane in 0..4 {
                            stage.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Percent(lane as f32 * 100. / 4.),
                                    width: Val::Percent(100. / 4.),
                                    height: Val::Percent(100.),
                                    border: UiRect::right(Val::Px(1.)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.38, 0.14, 0.42, 0.14)),
                                BorderColor(Color::srgba(0.96, 0.64, 1.0, 0.48)),
                            ));
                        }
                        stage.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(0.),
                                right: Val::Px(0.),
                                bottom: Val::Px(28.),
                                height: Val::Px(4.),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(1., 0.82, 0.28)),
                        ));
                        stage
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(8.),
                                    right: Val::Px(8.),
                                    bottom: Val::Px(38.),
                                    flex_direction: FlexDirection::Column,
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                bevy::ui::FocusPolicy::Pass,
                            ))
                            .with_children(|feedback| {
                                if g.mode == 2 {
                                    let chord = PianoGame::chord(g.step)
                                        .iter()
                                        .map(|&key| PIANO_NAMES[key])
                                        .collect::<Vec<_>>()
                                        .join(" + ");
                                    label(feedback, art, format!("本组和弦：{chord}"), 14., SOFT);
                                }
                                label(feedback, art, &g.feedback, 14., Color::srgb(1., 0.87, 0.54));
                            });
                        stage
                            .spawn((
                                PianoNote,
                                Button,
                                Action::PianoKey(note),
                                ButtonTone(key_colors[note]),
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Percent(note as f32 * 100. / 4. + 1.2),
                                    top: Val::Percent(note_top),
                                    width: Val::Percent(100. / 4. - 2.4),
                                    height: Val::Px(if ultra_short_landscape {
                                        36.
                                    } else if compact_landscape {
                                        38.
                                    } else if compact {
                                        48.
                                    } else {
                                        58.
                                    }),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(key_colors[note]),
                                BorderRadius::all(Val::Px(14.)),
                            ))
                            .with_children(|p| label(p, art, PIANO_NAMES[note], 22., Color::WHITE));
                    });
                    p.spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(0.),
                        ..row()
                    })
                    .with_children(|keys| {
                        for key in 0..4 {
                            let background = key_colors[key];
                            button(
                                keys,
                                art,
                                format!(
                                    "{} · {}",
                                    ["A", "S", "D", "F"][key],
                                    ["哆", "来", "咪", "发"][key]
                                ),
                                Action::PianoKey(key),
                                key_button_width,
                                if ultra_short_landscape {
                                    42.
                                } else if compact_landscape {
                                    48.
                                } else if compact {
                                    76.
                                } else {
                                    88.
                                },
                                background,
                                Color::WHITE,
                            );
                        }
                    });
                });
        });
}

fn piano_landscape_ui(
    commands: &mut Commands,
    g: &PianoGame,
    art: &Art,
    compact: bool,
    width: f32,
    height: f32,
) {
    let tight = compact || width < 900. || height < 500.;
    let two_row_header = width < 680.;
    let pad = if tight { 6. } else { 16. };
    let gap = if tight { 4. } else { 8. };
    let content_width = (width - pad * 2.).max(0.);
    let header_height = if two_row_header {
        92.
    } else if tight {
        48.
    } else {
        56.
    };
    let key_height = if tight { 48. } else { 64. };
    let key_colors = [
        Color::srgb(239. / 255., 79. / 255., 143. / 255.),
        Color::srgb(245. / 255., 170. / 255., 53. / 255.),
        Color::srgb(54. / 255., 199. / 255., 216. / 255.),
        Color::srgb(115. / 255., 212. / 255., 87. / 255.),
    ];
    let note = g.target();
    let note_top = 4. + (g.fall / 3.2).clamp(0., 1.) * 66.;
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        backdrop_cover_bounds(width, height, 1672., 941.);

    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: UiRect::all(Val::Px(pad)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(gap),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.055, 0.035, 0.12)),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(backdrop_left),
                    top: Val::Px(backdrop_top),
                    width: Val::Px(backdrop_width),
                    height: Val::Px(backdrop_height),
                    ..default()
                },
                ImageNode::new(art.piano_stage.clone()),
            ));
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    max_width: Val::Px(content_width),
                    height: Val::Px(header_height),
                    padding: UiRect::horizontal(Val::Px(if tight { 6. } else { 10. })),
                    flex_direction: if two_row_header {
                        FlexDirection::Column
                    } else {
                        FlexDirection::Row
                    },
                    justify_content: JustifyContent::SpaceBetween,
                    row_gap: Val::Px(4.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.09, 0.04, 0.22, 0.88)),
                BorderColor(Color::srgba(0.76, 0.54, 1.0, 0.40)),
                BorderRadius::all(Val::Px(12.)),
            ))
            .with_children(|header| {
                let identity = |parent: &mut ChildSpawnerCommands| {
                    parent
                        .spawn(Node {
                            column_gap: Val::Px(if tight { 4. } else { 10. }),
                            align_items: AlignItems::Center,
                            ..row()
                        })
                        .with_children(|left| {
                            label(
                                left,
                                art,
                                if tight {
                                    "彩虹钢琴"
                                } else {
                                    "彩虹钢琴派对"
                                },
                                if tight { 18. } else { 22. },
                                Color::srgb(1., 0.48, 0.82),
                            );
                            for (caption, action) in [
                                ("‹", Action::Library),
                                ("?", Action::Help),
                                ("重", Action::PianoReset),
                            ] {
                                button(
                                    left,
                                    art,
                                    caption,
                                    action,
                                    44.,
                                    44.,
                                    Color::srgba(0.16, 0.10, 0.28, 0.62),
                                    Color::WHITE,
                                );
                            }
                        });
                };
                if two_row_header {
                    header
                        .spawn(Node {
                            width: Val::Percent(100.),
                            height: Val::Px(44.),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..row()
                        })
                        .with_children(|line| {
                            identity(line);
                            label(
                                line,
                                art,
                                format!("{}分 · 连击{} · {}/24", g.score, g.combo, g.step % 24 + 1),
                                if width < 560. { 11. } else { 13. },
                                SOFT,
                            );
                        });
                    header
                        .spawn(Node {
                            width: Val::Percent(100.),
                            height: Val::Px(44.),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            ..row()
                        })
                        .with_children(|line| {
                            piano_mode_buttons(line, art, g.mode, (content_width - 72.) / 3.);
                            label(line, art, "A  S  D  F", 12., SOFT);
                        });
                } else {
                    header
                        .spawn(Node {
                            width: Val::Percent(100.),
                            height: Val::Px(header_height),
                            justify_content: JustifyContent::SpaceBetween,
                            align_items: AlignItems::Center,
                            column_gap: Val::Px(8.),
                            ..row()
                        })
                        .with_children(|line| {
                            identity(line);
                            label(
                                line,
                                art,
                                format!(
                                    "得分 {} · 连击 {} · {}/24",
                                    g.score,
                                    g.combo,
                                    g.step % 24 + 1
                                ),
                                14.,
                                SOFT,
                            );
                            piano_mode_buttons(line, art, g.mode, 104.);
                            label(line, art, "A S D F", 13., SOFT);
                        });
                }
            });
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    max_width: Val::Px(content_width),
                    flex_grow: 1.,
                    min_height: Val::Px(if tight { 56. } else { 96. }),
                    position_type: PositionType::Relative,
                    overflow: Overflow::clip(),
                    ..default()
                },
                // Let the rainbow stage remain visible inside the lanes; the
                // play field should not become a large opaque panel.
                BackgroundColor(Color::srgba(0.035, 0.025, 0.10, 0.18)),
            ))
            .with_children(|stage| {
                for lane in 0..4 {
                    stage.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(lane as f32 * 25.),
                            width: Val::Percent(25.),
                            height: Val::Percent(100.),
                            border: UiRect::right(Val::Px(1.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.38, 0.14, 0.42, 0.14)),
                        BorderColor(Color::srgba(0.96, 0.64, 1., 0.48)),
                    ));
                }
                stage.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        right: Val::Px(0.),
                        bottom: Val::Px(24.),
                        height: Val::Px(4.),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(1., 0.82, 0.28)),
                ));
                stage
                    .spawn((
                        PianoNote,
                        Button,
                        Action::PianoKey(note),
                        ButtonTone(key_colors[note]),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(note as f32 * 25. + 1.2),
                            top: Val::Percent(note_top),
                            width: Val::Percent(22.6),
                            height: Val::Px(if tight { 38. } else { 52. }),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(key_colors[note]),
                        BorderRadius::all(Val::Px(14.)),
                    ))
                    .with_children(|p| label(p, art, PIANO_NAMES[note], 20., Color::WHITE));
                let mode_hint = match g.mode {
                    1 => "节奏挑战 · 跟上落下的音符",
                    2 => "和弦合奏 · 按顺序弹出本组音符",
                    _ => "自由练习 · 按亮起的音轨演奏",
                };
                stage
                    .spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(12.),
                            top: Val::Px(8.),
                            ..default()
                        },
                        bevy::ui::FocusPolicy::Pass,
                    ))
                    .with_children(|hint| {
                        label(
                            hint,
                            art,
                            mode_hint,
                            if tight { 12. } else { 14. },
                            Color::srgb(1., 0.95, 0.78),
                        );
                    });
                if !g.feedback.is_empty() {
                    stage
                        .spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                right: Val::Px(12.),
                                top: Val::Px(8.),
                                ..default()
                            },
                            bevy::ui::FocusPolicy::Pass,
                        ))
                        .with_children(|feedback| {
                            label(
                                feedback,
                                art,
                                &g.feedback,
                                if tight { 12. } else { 14. },
                                Color::srgb(1., 0.87, 0.54),
                            );
                        });
                }
            });
            let key_gap = if tight { 4. } else { 8. };
            let key_width = ((content_width - key_gap * 3.) / 4.)
                .min((height * 0.38).clamp(64., 260.))
                .max(44.);
            root.spawn(Node {
                width: Val::Percent(100.),
                max_width: Val::Px(content_width),
                height: Val::Px(key_height),
                justify_content: JustifyContent::Center,
                column_gap: Val::Px(key_gap),
                ..row()
            })
            .with_children(|keys| {
                for key in 0..4 {
                    button(
                        keys,
                        art,
                        format!(
                            "{} · {}",
                            ["A", "S", "D", "F"][key],
                            ["哆", "来", "咪", "发"][key]
                        ),
                        Action::PianoKey(key),
                        key_width,
                        key_height,
                        key_colors[key],
                        Color::WHITE,
                    );
                }
            });
        });
}

fn piano_mode_buttons(parent: &mut ChildSpawnerCommands, art: &Art, active_mode: u8, width: f32) {
    parent
        .spawn(Node {
            column_gap: Val::Px(4.),
            align_items: AlignItems::Center,
            ..row()
        })
        .with_children(|tabs| {
            for (mode, title) in [(0, "自由"), (1, "节奏"), (2, "和弦")] {
                button(
                    tabs,
                    art,
                    title,
                    Action::PianoMode(mode),
                    width.clamp(44., 104.),
                    44.,
                    if active_mode == mode {
                        Color::srgb(0.67, 0.32, 0.67)
                    } else {
                        Color::srgb(0.25, 0.29, 0.50)
                    },
                    Color::WHITE,
                );
            }
        });
}

fn platform_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    compact: bool,
    width: f32,
    height: f32,
) {
    let g = &s.platform;
    let (backdrop_left, backdrop_top, backdrop_width, backdrop_height) =
        backdrop_cover_bounds(width, height, 1672., 941.);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                padding: UiRect::all(Val::Px(if compact && width > height {
                    0.
                } else if compact {
                    14.
                } else {
                    24.
                })),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(12.),
                ..default()
            },
            BackgroundColor(Color::srgb(0.31, 0.68, 0.84)),
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(art.mushroom_backdrop.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(backdrop_left),
                    top: Val::Px(backdrop_top),
                    width: Val::Px(backdrop_width),
                    height: Val::Px(backdrop_height),
                    ..default()
                },
                ZIndex(-1),
            ));
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    height: if height > width {
                        Val::Px(78.)
                    } else {
                        Val::Auto
                    },
                    padding: UiRect::all(Val::Px(if height > width { 10. } else { 0. })),
                    border: UiRect::all(Val::Px(if height > width { 1.5 } else { 0. })),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..row()
                },
                BackgroundColor(if height > width {
                    Color::srgba(0.04, 0.17, 0.25, 0.96)
                } else {
                    Color::NONE
                }),
                BorderColor(if height > width {
                    Color::srgb(0.31, 0.70, 0.40)
                } else {
                    Color::NONE
                }),
                BorderRadius::all(Val::Px(if height > width { 20. } else { 0. })),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|p| {
                    label(
                        p,
                        art,
                        "蘑菇跳跳岛",
                        if height > width { 24. } else { 28. },
                        Color::WHITE,
                    );
                    label(
                        p,
                        art,
                        if height > width {
                            format!(
                                "路程 {:.0}m · 金币 {} · 分 {} · 爱心 {}/3",
                                g.distance.min(300.),
                                g.coins,
                                g.score,
                                g.lives
                            )
                        } else {
                            "原创横版跑跳闯关 · 踩怪、金币、终点旗帜".to_owned()
                        },
                        if height > width { 11. } else { 15. },
                        Color::srgb(0.91, 0.97, 1.),
                    );
                });
                p.spawn(row()).with_children(|p| {
                    if height <= width {
                        label(
                            p,
                            art,
                            format!("{}m / 300m", g.distance.min(300.).round()),
                            17.,
                            Color::srgb(1., 0.91, 0.38),
                        );
                    } else {
                        button(
                            p,
                            art,
                            "重来",
                            Action::PlatformReset,
                            60.,
                            42.,
                            Color::srgb(0.23, 0.48, 0.31),
                            Color::WHITE,
                        );
                    }
                    button(
                        p,
                        art,
                        if height > width {
                            "返回"
                        } else {
                            "游戏库"
                        },
                        Action::Library,
                        if height > width { 60. } else { 82. },
                        if height > width { 42. } else { 38. },
                        if height > width {
                            Color::srgb(0.23, 0.60, 0.34)
                        } else {
                            SLATE
                        },
                        Color::WHITE,
                    );
                });
            });
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    min_height: Val::Px(if compact { 0. } else { 420. }),
                    padding: UiRect::all(Val::Px(if compact { 12. } else { 18. })),
                    border: UiRect::all(Val::Px(if height > width { 1.5 } else { 0. })),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(10.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.08, 0.20, 0.34, 0.08)),
                BorderColor(if height > width {
                    Color::srgba(0.94, 0.96, 0.88, 0.90)
                } else {
                    Color::NONE
                }),
                BorderRadius::all(Val::Px(24.)),
            ))
            .with_children(|p| {
                if height <= width {
                    p.spawn(Node {
                        width: Val::Percent(100.),
                        justify_content: JustifyContent::SpaceBetween,
                        ..row()
                    })
                    .with_children(|p| {
                        label(
                            p,
                            art,
                            format!("金币 {}  ·  得分 {}", g.coins, g.score),
                            18.,
                            Color::srgb(1., 0.87, 0.30),
                        );
                        label(
                            p,
                            art,
                            if g.invulnerable > 0. {
                                format!("爱心 {}/3 · 护盾中", g.lives)
                            } else {
                                format!("爱心 {}/3", g.lives)
                            },
                            17.,
                            Color::srgb(1., 0.78, 0.80),
                        );
                    });
                }
                p.spawn((
                    Node {
                        width: Val::Percent(100.),
                        flex_grow: 1.,
                        min_height: Val::Px(if compact { 200. } else { 265. }),
                        position_type: PositionType::Relative,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.39, 0.76, 0.94, 0.08)),
                    BorderRadius::all(Val::Px(16.)),
                ))
                .with_children(|stage| {
                    if height > width {
                        // The approved portrait composition shows a readable
                        // chain of floating ledges. Keep these distant ledges
                        // subdued and non-interactive; live collision objects
                        // remain rendered above them from `g.things` below.
                        for (left, bottom, ledge_width, mushroom_x) in [
                            (4., 74., 62., 18.),
                            (49., 54., 61., 73.),
                            (5., 34., 65., 23.),
                        ] {
                            stage
                                .spawn(Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Percent(left),
                                    bottom: Val::Percent(bottom),
                                    width: Val::Percent(ledge_width),
                                    height: Val::Px(42.),
                                    ..default()
                                })
                                .with_children(|ledge| {
                                    ledge.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.),
                                            right: Val::Px(0.),
                                            bottom: Val::Px(0.),
                                            height: Val::Px(11.),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.42, 0.25, 0.15, 0.86)),
                                    ));
                                    ledge.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.),
                                            right: Val::Px(0.),
                                            bottom: Val::Px(10.),
                                            height: Val::Px(22.),
                                            border: UiRect::all(Val::Px(2.)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.30, 0.62, 0.32, 0.90)),
                                        BorderColor(Color::srgba(0.94, 0.90, 0.70, 0.76)),
                                        BorderRadius::all(Val::Px(18.)),
                                    ));
                                    ledge.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Percent(mushroom_x),
                                            bottom: Val::Px(30.),
                                            width: Val::Px(12.),
                                            height: Val::Px(17.),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(1., 0.87, 0.65, 0.82)),
                                        BorderRadius::all(Val::Px(6.)),
                                    ));
                                    ledge.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Percent(mushroom_x - 17.),
                                            bottom: Val::Px(42.),
                                            width: Val::Px(47.),
                                            height: Val::Px(28.),
                                            border: UiRect::all(Val::Px(2.)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgba(0.88, 0.30, 0.20, 0.90)),
                                        BorderColor(Color::srgba(1., 0.92, 0.78, 0.88)),
                                        BorderRadius::all(Val::Px(18.)),
                                    ));
                                    for (cap_left, top, size) in [
                                        (mushroom_x - 12., -19., 6.),
                                        (mushroom_x - 6., -23., 7.),
                                        (mushroom_x, -18., 5.),
                                    ] {
                                        ledge.spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Percent(cap_left),
                                                top: Val::Px(top),
                                                width: Val::Px(size),
                                                height: Val::Px(size),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgba(1., 0.94, 0.72, 0.92)),
                                            BorderRadius::all(Val::Px(size / 2.)),
                                        ));
                                    }
                                });
                        }
                    }
                    for (left, top, width) in [(10., 13., 74.), (42., 25., 104.), (76., 9., 64.)] {
                        stage.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(left),
                                top: Val::Percent(top),
                                width: Val::Px(width),
                                height: Val::Px(16.),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1., 1., 1., 0.20)),
                            BorderRadius::all(Val::Px(12.)),
                        ));
                    }
                    stage.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.),
                            right: Val::Px(0.),
                            bottom: Val::Px(0.),
                            height: Val::Percent(10.),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.30, 0.64, 0.30, 0.66)),
                    ));
                    stage.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.),
                            right: Val::Px(0.),
                            bottom: Val::Percent(9.),
                            height: Val::Px(7.),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.62, 0.40, 0.20, 0.68)),
                    ));
                    // The flag gives a clear visual destination throughout the run.
                    stage.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Percent(4.),
                            bottom: Val::Percent(21.),
                            width: Val::Px(5.),
                            height: Val::Percent(48.),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.93, 0.94, 0.88)),
                    ));
                    stage.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Percent(4.5),
                            bottom: Val::Percent(55.),
                            width: Val::Px(42.),
                            height: Val::Px(25.),
                            ..default()
                        },
                        BackgroundColor(if g.finished {
                            Color::srgb(1., 0.76, 0.20)
                        } else {
                            Color::srgb(0.90, 0.27, 0.25)
                        }),
                        BorderRadius::all(Val::Px(4.)),
                    ));
                    for thing in &g.things {
                        let squash = thing.squash.clamp(0., 1.);
                        let mut bottom = 22. + thing.y * 60.;
                        if thing.kind == PlatformThingKind::BounceMushroom {
                            let cap_height = 19. - squash * 7.;
                            stage
                                .spawn(Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Percent((thing.x - g.camera_x()) * 100.),
                                    bottom: Val::Percent(bottom),
                                    width: Val::Px(42.),
                                    height: Val::Px(38.),
                                    ..default()
                                })
                                .with_children(|mushroom| {
                                    mushroom.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(15.),
                                            bottom: Val::Px(0.),
                                            width: Val::Px(12.),
                                            height: Val::Px(18.),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(1., 0.88, 0.66)),
                                        BorderRadius::all(Val::Px(5.)),
                                    ));
                                    mushroom
                                        .spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Px(1.),
                                                bottom: Val::Px(11. + squash * 2.),
                                                width: Val::Px(40.),
                                                height: Val::Px(cap_height),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb(0.94, 0.32, 0.19)),
                                            BorderRadius::all(Val::Px(16.)),
                                        ))
                                        .with_children(|cap| {
                                            for (left, top, size) in
                                                [(7., 4., 6.), (18., 2., 7.), (29., 5., 5.)]
                                            {
                                                cap.spawn((
                                                    Node {
                                                        position_type: PositionType::Absolute,
                                                        left: Val::Px(left),
                                                        top: Val::Px(top),
                                                        width: Val::Px(size),
                                                        height: Val::Px(size),
                                                        ..default()
                                                    },
                                                    BackgroundColor(Color::srgb(1., 0.9, 0.69)),
                                                    BorderRadius::all(Val::Px(size / 2.)),
                                                ));
                                            }
                                        });
                                    for (left, angle) in [(2., -0.45), (31., 0.45)] {
                                        mushroom.spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Px(left),
                                                bottom: Val::Px(3.),
                                                width: Val::Px(11.),
                                                height: Val::Px(5.),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb(0.43, 0.7, 0.34)),
                                            BorderRadius::all(Val::Px(5.)),
                                            Transform::from_rotation(Quat::from_rotation_z(angle)),
                                        ));
                                    }
                                });
                            continue;
                        }
                        let (width, mut height, color) = match thing.kind {
                            PlatformThingKind::Coin => (
                                if compact { 24. } else { 28. },
                                if compact { 24. } else { 28. },
                                Color::srgb(1., 0.79, 0.17),
                            ),
                            PlatformThingKind::Walker => (
                                if compact { 34. } else { 40. },
                                if compact { 30. } else { 36. },
                                Color::srgb(0.53, 0.30, 0.18),
                            ),
                            PlatformThingKind::Block => (
                                if compact { 34. } else { 40. },
                                if compact { 34. } else { 40. },
                                Color::srgb(0.82, 0.42, 0.16),
                            ),
                            PlatformThingKind::BounceMushroom => unreachable!(),
                            PlatformThingKind::MovingPlatform => {
                                (76., 22., Color::srgb(0.35, 0.62, 0.25))
                            }
                        };
                        if thing.kind == PlatformThingKind::MovingPlatform {
                            height -= squash * 7.;
                            bottom += squash * 4.;
                        }
                        stage
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Percent((thing.x - g.camera_x()) * 100.),
                                    bottom: Val::Percent(bottom),
                                    width: Val::Px(width),
                                    height: Val::Px(height),
                                    ..default()
                                },
                                BackgroundColor(color),
                                BorderRadius::all(Val::Px(
                                    if matches!(
                                        thing.kind,
                                        PlatformThingKind::Coin | PlatformThingKind::Walker
                                    ) {
                                        width / 2.
                                    } else {
                                        4.
                                    },
                                )),
                            ))
                            .with_children(|piece| {
                                if matches!(thing.kind, PlatformThingKind::Walker) {
                                    for left in [9., 22.] {
                                        piece.spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Px(left),
                                                top: Val::Px(9.),
                                                width: Val::Px(5.),
                                                height: Val::Px(6.),
                                                ..default()
                                            },
                                            BackgroundColor(Color::WHITE),
                                            BorderRadius::all(Val::Px(4.)),
                                        ));
                                    }
                                }
                                if matches!(thing.kind, PlatformThingKind::Block) {
                                    piece.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(7.),
                                            top: Val::Px(7.),
                                            width: Val::Px(width - 14.),
                                            height: Val::Px(4.),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(1., 0.72, 0.30)),
                                    ));
                                }
                                if matches!(thing.kind, PlatformThingKind::MovingPlatform) {
                                    piece.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(0.),
                                            right: Val::Px(0.),
                                            top: Val::Px(0.),
                                            height: Val::Px(5.),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(0.72, 0.88, 0.43)),
                                        BorderRadius::all(Val::Px(3.)),
                                    ));
                                }
                            });
                    }
                    let walking = g.walk_timer > 0.;
                    let stride = if walking { g.walk_phase.sin() * 5. } else { 0. };
                    let bob = if walking {
                        g.walk_phase.sin().abs() * 1.8
                    } else {
                        0.
                    };
                    let hero_width = if compact { 38. } else { 46. };
                    let hero_height = if compact { 50. } else { 60. };
                    let jumping = g.player_y > 0.06;
                    let hero_bottom = 22. + g.player_y * 60. + bob;
                    let shadow_width = (34. - g.player_y * 24.).max(16.);
                    let shadow_alpha = (0.34 - g.player_y * 0.52).clamp(0.07, 0.34);
                    stage.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent((g.player_x * 100. - 2.1).clamp(0., 94.)),
                            bottom: Val::Percent(20.),
                            width: Val::Px(shadow_width),
                            height: Val::Px(7.),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.20, 0.25, 0.18, shadow_alpha)),
                        BorderRadius::all(Val::Px(8.)),
                    ));
                    stage
                        .spawn((Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(g.player_x * 100.),
                            bottom: Val::Percent(hero_bottom),
                            width: Val::Px(hero_width),
                            height: Val::Px(hero_height),
                            ..default()
                        },))
                        .with_children(|hero| {
                            // A small trail pack gives the runner a readable
                            // explorer silhouette against the bright sky.
                            hero.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(1.),
                                    bottom: Val::Px(11.),
                                    width: Val::Px(13.),
                                    height: Val::Px(20.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.42, 0.58, 0.27)),
                                BorderRadius::all(Val::Px(5.)),
                            ));
                            hero.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(10.),
                                    bottom: Val::Px(7.),
                                    width: Val::Px(hero_width - 16.),
                                    height: Val::Px(24.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.17, 0.38, 0.72)),
                                BorderRadius::all(Val::Px(7.)),
                            ));
                            hero.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(9.),
                                    bottom: Val::Px(28.),
                                    width: Val::Px(24.),
                                    height: Val::Px(17.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(1., 0.78, 0.59)),
                                BorderRadius::all(Val::Px(10.)),
                            ));
                            // Hat dome, brim and the thin brass band read as a
                            // single explorer cap instead of a red rectangle.
                            hero.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(8.),
                                    top: Val::Px(1.),
                                    width: Val::Px(30.),
                                    height: Val::Px(13.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.82, 0.25, 0.16)),
                                BorderRadius::all(Val::Px(10.)),
                            ));
                            hero.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(4.),
                                    top: Val::Px(11.),
                                    width: Val::Px(38.),
                                    height: Val::Px(5.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.68, 0.20, 0.13)),
                                BorderRadius::all(Val::Px(3.)),
                            ));
                            hero.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(14.),
                                    top: Val::Px(12.),
                                    width: Val::Px(17.),
                                    height: Val::Px(2.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.98, 0.77, 0.35)),
                                BorderRadius::all(Val::Px(1.)),
                            ));
                            // Eye direction and a small smile make facing and
                            // air-time readable even in the compact viewport.
                            for left in [18., 27.] {
                                hero.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(if g.walk_direction >= 0 {
                                            left
                                        } else {
                                            34. - left
                                        }),
                                        top: Val::Px(20.),
                                        width: Val::Px(3.),
                                        height: Val::Px(if jumping { 4. } else { 5. }),
                                        ..default()
                                    },
                                    BackgroundColor(INK),
                                    BorderRadius::all(Val::Px(2.)),
                                ));
                            }
                            hero.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(if g.walk_direction >= 0 { 24. } else { 14. }),
                                    top: Val::Px(28.),
                                    width: Val::Px(5.),
                                    height: Val::Px(2.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.48, 0.19, 0.16)),
                                BorderRadius::all(Val::Px(2.)),
                            ));
                            // Short arms swing with the legs while walking and
                            // lift during jumps.
                            for (left, swing) in
                                [(2., -stride * 0.35), (hero_width - 9., stride * 0.35)]
                            {
                                hero.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px((left + swing).clamp(0., hero_width - 8.)),
                                        bottom: Val::Px(if jumping { 18. } else { 14. }),
                                        width: Val::Px(7.),
                                        height: Val::Px(if jumping { 13. } else { 11. }),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(1., 0.72, 0.52)),
                                    BorderRadius::all(Val::Px(4.)),
                                ));
                            }
                            hero.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(10.),
                                    bottom: Val::Px(25.),
                                    width: Val::Px(18.),
                                    height: Val::Px(5.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.89, 0.42, 0.23)),
                                BorderRadius::all(Val::Px(3.)),
                            ));
                            // Separate animated legs make walking immediately
                            // visible, even while the camera keeps the hero in a
                            // comfortable on-screen position.
                            hero.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px((10. + stride).clamp(4., hero_width - 14.)),
                                    bottom: Val::Px(0.),
                                    width: Val::Px(9.),
                                    height: Val::Px(14.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.36, 0.25, 0.19)),
                                BorderRadius::all(Val::Px(4.)),
                            ));
                            hero.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px((27. - stride).clamp(16., hero_width - 11.)),
                                    bottom: Val::Px(0.),
                                    width: Val::Px(9.),
                                    height: Val::Px(14.),
                                    ..default()
                                },
                                BackgroundColor(Color::srgb(0.36, 0.25, 0.19)),
                                BorderRadius::all(Val::Px(4.)),
                            ));
                        });
                });
                if height > width {
                    p.spawn((
                        Node {
                            width: Val::Percent(100.),
                            padding: UiRect::horizontal(Val::Px(10.)),
                            min_height: Val::Px(if height > width { 30. } else { 0. }),
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(if height > width {
                            Color::srgba(0.03, 0.15, 0.22, 0.88)
                        } else {
                            Color::NONE
                        }),
                        BorderRadius::all(Val::Px(if height > width { 12. } else { 0. })),
                    ))
                    .with_children(|feedback| {
                        label(
                            feedback,
                            art,
                            &g.feedback,
                            if height > width { 14. } else { 17. },
                            Color::srgb(1., 0.89, 0.50),
                        );
                    });
                }
            });
            root.spawn((
                Node {
                    position_type: if height <= width {
                        PositionType::Absolute
                    } else {
                        PositionType::Relative
                    },
                    left: if height <= width {
                        Val::Px(18.)
                    } else {
                        Val::Auto
                    },
                    right: if height <= width {
                        Val::Px(18.)
                    } else {
                        Val::Auto
                    },
                    bottom: if height <= width {
                        Val::Px(10.)
                    } else {
                        Val::Auto
                    },
                    width: if height <= width {
                        Val::Auto
                    } else {
                        Val::Percent(100.)
                    },
                    max_width: Val::Px(900.),
                    padding: UiRect::all(Val::Px(if height > width { 8. } else { 0. })),
                    border: UiRect::all(Val::Px(if height > width { 1.5 } else { 0. })),
                    justify_content: JustifyContent::Center,
                    column_gap: Val::Px(18.),
                    ..row()
                },
                BackgroundColor(if height > width {
                    Color::srgba(0.03, 0.22, 0.15, 0.96)
                } else {
                    Color::NONE
                }),
                BorderColor(if height > width {
                    Color::srgb(0.77, 0.86, 0.67)
                } else {
                    Color::NONE
                }),
                BorderRadius::all(Val::Px(if height > width { 20. } else { 0. })),
            ))
            .with_children(|controls| {
                if height > width {
                    controls
                        .spawn(Node {
                            width: Val::Percent(100.),
                            justify_content: JustifyContent::SpaceEvenly,
                            column_gap: Val::Px(8.),
                            ..row()
                        })
                        .with_children(|pad| {
                            let control_width = ((width - 74.) / 3.).clamp(76., 120.);
                            button(
                                pad,
                                art,
                                "← 左移",
                                Action::PlatformLeft,
                                control_width,
                                64.,
                                Color::srgb(0.22, 0.47, 0.31),
                                Color::WHITE,
                            );
                            button(
                                pad,
                                art,
                                "右移 →",
                                Action::PlatformRight,
                                control_width,
                                64.,
                                Color::srgb(0.22, 0.47, 0.31),
                                Color::WHITE,
                            );
                            button(
                                pad,
                                art,
                                "跳跃",
                                Action::PlatformJump,
                                control_width,
                                64.,
                                Color::srgb(0.86, 0.54, 0.22),
                                Color::WHITE,
                            );
                        });
                    return;
                }
                controls.spawn(row()).with_children(|pad| {
                    button(
                        pad,
                        art,
                        "←",
                        Action::PlatformLeft,
                        72.,
                        56.,
                        Color::srgb(0.19, 0.38, 0.66),
                        Color::WHITE,
                    );
                    button(
                        pad,
                        art,
                        "→",
                        Action::PlatformRight,
                        72.,
                        56.,
                        Color::srgb(0.19, 0.38, 0.66),
                        Color::WHITE,
                    );
                });
                button(
                    controls,
                    art,
                    "跳跃 ↑",
                    Action::PlatformJump,
                    104.,
                    58.,
                    Color::srgb(0.86, 0.54, 0.22),
                    Color::WHITE,
                );
                return;
            });
            if height <= width && width > 1024. {
                label(
                    root,
                    art,
                    if compact {
                        "按住 ← / → 连续移动 · 跳跃可提前一点按"
                    } else {
                        "键盘：A / D 或 ← / → 移动 · W、↑ 或空格跳跃"
                    },
                    14.,
                    Color::srgb(0.92, 0.98, 1.),
                );
            }
        });
}

fn assault_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    compact: bool,
    width: f32,
    height: f32,
) {
    let g = &s.assault;
    let portrait = height > width;
    let merged_hud = !portrait && width >= 800.;
    let title_size = if portrait {
        (width * 0.055).clamp(18., 28.)
    } else {
        28.
    };
    let run_info_size = if portrait {
        (width * 0.037).clamp(12., 17.)
    } else {
        17.
    };
    let stage_title_size = if portrait {
        (width * 0.05).clamp(15., 20.)
    } else {
        20.
    };
    let stage_score_size = if portrait {
        (width * 0.035).clamp(11., 17.)
    } else {
        17.
    };
    let stage_min_height = if portrait {
        // Reserve the portrait header, scene-card chrome, status and bottom
        // actions first. The former 120px floor could push the whole page
        // below the viewport on very short devices.
        (height - 176.).clamp(64., 240.)
    } else if compact {
        (height - 176.).clamp(64., 185.)
    } else {
        240.
    };
    let (stage_name, stage_hint, stage_tint, ground_color) = match g.stage {
        0 => (
            "第一关 · 信标前哨",
            "上/下滑切层 · 跳跃躲障 · 按住射击",
            Color::srgba(0.03, 0.12, 0.16, 0.08),
            Color::srgb(0.22, 0.33, 0.36),
        ),
        1 => (
            "第二关 · 钢索管廊",
            "上/下滑切层 · 瞄准同层敌人",
            Color::srgba(0.10, 0.13, 0.15, 0.12),
            Color::srgb(0.31, 0.30, 0.27),
        ),
        _ => (
            "第三关 · 夜光中继站",
            "上/下滑切层 · 留意下层补给箱",
            Color::srgba(0.04, 0.14, 0.20, 0.18),
            Color::srgb(0.16, 0.27, 0.31),
        ),
    };
    // The three tactical heights are presented as one continuous landscape:
    // floor plus two short ledges, rather than the old board-game lanes.
    let lane_top = |lane: i8| match (portrait, lane) {
        (true, 0) => 18.,
        (true, 1) => 47.,
        (true, _) => 76.,
        (false, 0) => 25.,
        (false, 1) => 48.,
        (false, _) => 67.,
    };
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                padding: if portrait {
                    UiRect::all(Val::Px(8.))
                } else {
                    UiRect::axes(
                        Val::Px(if compact { 14. } else { 24. }),
                        Val::Px(if compact { 4. } else { 40. }),
                    )
                },
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(if portrait {
                    6.
                } else if compact {
                    4.
                } else {
                    12.
                }),
                ..default()
            },
            BackgroundColor(Color::srgb(0.05, 0.08, 0.16)),
        ))
        .with_children(|root| {
            root.spawn(Node {
                width: Val::Percent(100.),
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
                    label(p, art, "像素突击队", title_size, Color::WHITE);
                });
                label(
                    p,
                    art,
                    format!("路程 {}m  ·  连击 {}", g.distance.round(), g.combo),
                    run_info_size,
                    Color::srgb(1., 0.80, 0.30),
                );
                if merged_hud {
                    label(p, art, stage_name, 15., SOFT);
                    label(
                        p,
                        art,
                        format!(
                            "得分 {} · 护盾 {}/3 · 信标 {}/3",
                            g.score,
                            g.lives,
                            g.checkpoint_stage + 1
                        ),
                        15.,
                        Color::srgb(0.55, 0.91, 0.97),
                    );
                }
                button(
                    p,
                    art,
                    "游戏库",
                    Action::Library,
                    82.,
                    38.,
                    SLATE,
                    Color::WHITE,
                );
                if !portrait {
                    button(
                        p,
                        art,
                        "重",
                        Action::AssaultReset,
                        40.,
                        38.,
                        Color::srgba(0.16, 0.30, 0.39, 0.38),
                        Color::WHITE,
                    );
                }
            });
            root.spawn((
                Node {
                    width: Val::Percent(100.),
                    flex_grow: 1.,
                    min_height: Val::Px(0.),
                    padding: UiRect::all(Val::Px(0.)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(if portrait { 5. } else { 8. }),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.11, 0.16, 0.30, 0.0)),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    width: Val::Percent(100.),
                    display: if merged_hud {
                        Display::None
                    } else {
                        Display::Flex
                    },
                    justify_content: JustifyContent::SpaceBetween,
                    ..row()
                })
                .with_children(|p| {
                    label(p, art, stage_name, stage_title_size, Color::WHITE);
                    label(
                        p,
                        art,
                        format!("得分 {}  ·  护盾 {}/3", g.score, g.lives),
                        stage_score_size,
                        SOFT,
                    );
                    if !portrait {
                        label(
                            p,
                            art,
                            format!("信标 {}/3", g.checkpoint_stage + 1),
                            14.,
                            Color::srgb(0.55, 0.91, 0.97),
                        );
                    }
                });
                p.spawn((
                    AssaultPlayfield,
                    Node {
                        width: Val::Percent(100.),
                        flex_grow: 1.,
                        min_height: Val::Px(stage_min_height),
                        position_type: PositionType::Relative,
                        overflow: Overflow::clip(),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.035, 0.09, 0.12)),
                ))
                .with_children(|stage| {
                    let camera_x = g.camera_x;
                    stage.spawn((
                        AssaultBackdrop,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.),
                            top: Val::Px(0.),
                            width: Val::Percent(100.),
                            height: Val::Percent(100.),
                            ..default()
                        },
                        ImageNode::new(art.assault_background.clone()),
                    ));
                    stage.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(0.),
                            right: Val::Px(0.),
                            top: Val::Px(0.),
                            bottom: Val::Px(0.),
                            ..default()
                        },
                        BackgroundColor(stage_tint),
                    ));
                    // The approved portrait scene keeps its vertical arena free
                    // of instructional chrome. Keep the contextual hint in
                    // landscape, where it sits in the wide scene's safe edge.
                    if !portrait {
                        stage
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Px(12.),
                                    top: Val::Px(10.),
                                    right: Val::Px(112.),
                                    height: Val::Px(28.),
                                    align_items: AlignItems::Center,
                                    padding: UiRect::horizontal(Val::Px(8.)),
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.02, 0.08, 0.12, 0.66)),
                                BorderRadius::all(Val::Px(8.)),
                                ZIndex(2),
                            ))
                            .with_children(|hint| {
                                label(
                                    hint,
                                    art,
                                    format!("{} · {}", stage_hint, g.feedback),
                                    12.,
                                    Color::srgb(1., 0.84, 0.46),
                                )
                            });
                    }
                    // Steel cover ledges sit above the continuous metal floor. The
                    // industrial backdrop supplies depth while keeping combat lanes clear.
                    for (left, top, width) in [
                        (0., 76., 100.),
                        (35., 57., 24.),
                        (71., 40., 19.),
                        (4., 35., 20.),
                    ] {
                        let screen_left = (left - camera_x * 26.).rem_euclid(130.) - 15.;
                        stage
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Percent(screen_left),
                                    top: Val::Percent(top),
                                    width: Val::Percent(width),
                                    height: Val::Percent(8.),
                                    border: UiRect::all(Val::Px(2.)),
                                    ..default()
                                },
                                BackgroundColor(ground_color),
                                BorderRadius::all(Val::Px(4.)),
                                BorderColor(Color::srgb(0.36, 0.72, 0.78)),
                            ))
                            .with_children(|platform| {
                                platform.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(1.),
                                        right: Val::Px(1.),
                                        top: Val::Px(1.),
                                        height: Val::Px(3.),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.35, 0.86, 0.91)),
                                    BorderRadius::all(Val::Px(2.)),
                                ));
                                platform.spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Px(0.),
                                        right: Val::Px(0.),
                                        bottom: Val::Px(0.),
                                        height: Val::Px(5.),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(0.03, 0.08, 0.13, 0.74)),
                                ));
                                for bolt_x in [Val::Percent(8.), Val::Percent(92.)] {
                                    platform.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: bolt_x,
                                            top: Val::Px(5.),
                                            width: Val::Px(4.),
                                            height: Val::Px(4.),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(0.78, 0.86, 0.83)),
                                        BorderRadius::all(Val::Percent(50.)),
                                    ));
                                }
                            });
                    }
                    if g.checkpoint_stage > 0 {
                        assault_atlas_sprite(
                            stage,
                            &art.assault_combat_atlas,
                            Rect::new(792., 650., 1128., 1230.),
                            46.,
                            2.,
                            70.,
                            112.,
                        );
                    }
                    if g.stage > 0 {
                        let platform_screen_x = g.moving_platform_x - camera_x;
                        if (-0.2..=1.1).contains(&platform_screen_x) {
                            stage
                                .spawn((
                                    Node {
                                        position_type: PositionType::Absolute,
                                        left: Val::Percent(
                                            (platform_screen_x * 100.).clamp(-8., 94.),
                                        ),
                                        top: Val::Percent(lane_top(0) + 28.),
                                        width: Val::Px(78.),
                                        height: Val::Px(13.),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(0.76, 0.59, 0.30)),
                                    BorderColor(if g.riding_platform {
                                        Color::srgb(1., 0.95, 0.60)
                                    } else {
                                        Color::srgb(1., 0.84, 0.48)
                                    }),
                                    BorderRadius::all(Val::Px(3.)),
                                ))
                                .with_children(|platform| {
                                    for support_x in [8., 64.] {
                                        platform.spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                left: Val::Px(support_x),
                                                top: Val::Px(12.),
                                                width: Val::Px(6.),
                                                height: Val::Px(14.),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb(0.39, 0.46, 0.45)),
                                        ));
                                    }
                                    platform.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            left: Val::Px(24.),
                                            right: Val::Px(24.),
                                            top: Val::Px(4.),
                                            height: Val::Px(4.),
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(0.34, 0.40, 0.41)),
                                    ));
                                });
                        }
                    }
                    for supply in g.supplies.iter().filter(|supply| !supply.collected) {
                        let supply_x = supply.x - camera_x;
                        if !(-0.25..=1.2).contains(&supply_x) {
                            continue;
                        }
                        let supply_top = lane_top(supply.lane) + 20.;
                        assault_atlas_sprite(
                            stage,
                            &art.assault_combat_atlas,
                            Rect::new(154., 836., 566., 1230.),
                            (supply_x * 100.).clamp(-4., 96.),
                            supply_top,
                            54.,
                            54.,
                        );
                    }
                    // The hero artwork is a full pixel silhouette, while its
                    // position is driven every frame: a small run bob, jump arc
                    // and recoil kick give separate readable movement states.
                    let run_bob = (g.run_phase * 2.).sin() * 1.2;
                    stage.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(
                                ((g.player_x - camera_x) * 100.
                                    + if g.muzzle > 0. { -0.7 } else { 0. }
                                    + if g.shake > 0. { 1.2 } else { 0. })
                                .clamp(0., 92.),
                            ),
                            top: Val::Percent((lane_top(g.lane) - g.jump * 34. + run_bob).max(1.)),
                            width: Val::Px(if compact { 80. } else { 98. }),
                            height: Val::Px(if compact { 80. } else { 98. }),
                            ..default()
                        },
                        ImageNode::new(art.assault_hero.clone()),
                    ));
                    for bullet in &g.bullets {
                        // Long translucent trail followed by a bright core reads as a
                        // fast projectile even during a low-refresh UI redraw.
                        let bullet_x = bullet.x - camera_x;
                        stage.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent((bullet_x * 100. - 5.).max(0.)),
                                top: Val::Percent(lane_top(bullet.lane) + 17.),
                                width: Val::Percent(6.),
                                height: Val::Px(3.),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.25, 0.95, 1., 0.38)),
                            BorderRadius::all(Val::Px(4.)),
                        ));
                        stage.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent((bullet_x * 100.).max(0.)),
                                top: Val::Percent(lane_top(bullet.lane) + 15.),
                                width: Val::Px(18.),
                                height: Val::Px(7.),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.66, 0.98, 1.)),
                            BorderRadius::all(Val::Px(5.)),
                        ));
                    }
                    for spark in &g.sparks {
                        let size = if spark.large {
                            44. * spark.life / 0.46
                        } else {
                            20. * spark.life / 0.20
                        };
                        stage.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent((spark.x - camera_x) * 100. - 2.),
                                top: Val::Percent(lane_top(spark.lane) + 8.),
                                width: Val::Px(size.max(6.)),
                                height: Val::Px(size.max(6.)),
                                ..default()
                            },
                            BackgroundColor(if spark.large {
                                Color::srgba(1., 0.45, 0.12, 0.82)
                            } else {
                                Color::srgba(1., 0.94, 0.36, 0.95)
                            }),
                            BorderRadius::all(Val::Percent(50.)),
                        ));
                    }
                    for enemy in &g.enemies {
                        let (source, width, height) = if enemy.heavy {
                            (Rect::new(656., 88., 1160., 568.), 76., 72.)
                        } else {
                            (Rect::new(154., 146., 478., 558.), 54., 68.)
                        };
                        assault_atlas_sprite(
                            stage,
                            &art.assault_combat_atlas,
                            source,
                            (enemy.x - camera_x) * 100.,
                            lane_top(enemy.lane) - 2.,
                            width,
                            height,
                        );
                    }
                    if g.finished {
                        stage
                            .spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: Val::Percent(20.),
                                    right: Val::Percent(20.),
                                    top: Val::Percent(28.),
                                    height: Val::Percent(34.),
                                    justify_content: JustifyContent::Center,
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor(Color::srgba(0.02, 0.06, 0.13, 0.88)),
                                BorderRadius::all(Val::Px(18.)),
                            ))
                            .with_children(|panel| {
                                label(
                                    panel,
                                    art,
                                    "🎉 三关通关！",
                                    32.,
                                    Color::srgb(1., 0.83, 0.30),
                                )
                            });
                    }
                    if !g.finished && !g.failed {
                        // Touch controls float over the lower scene edge so the
                        // combat stage keeps the vertical space they used to occupy.
                        let size = if portrait {
                            44.
                        } else if compact {
                            48.
                        } else {
                            58.
                        };
                        stage
                            .spawn((Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(10.),
                                right: Val::Px(10.),
                                bottom: Val::Px(10.),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::FlexEnd,
                                ..row()
                            },))
                            .with_children(|overlay| {
                                overlay
                                    .spawn((Node {
                                        column_gap: Val::Px(5.),
                                        ..row()
                                    },))
                                    .with_children(|pad| {
                                        for (text, action) in [
                                            ("←", Action::AssaultLeft),
                                            ("→", Action::AssaultRight),
                                        ] {
                                            button(
                                                pad,
                                                art,
                                                text,
                                                action,
                                                size,
                                                size,
                                                Color::srgba(0.16, 0.33, 0.48, 0.48),
                                                Color::WHITE,
                                            );
                                        }
                                    });
                                overlay
                                    .spawn((Node {
                                        column_gap: Val::Px(5.),
                                        ..row()
                                    },))
                                    .with_children(|actions| {
                                        button(
                                            actions,
                                            art,
                                            "跳",
                                            Action::AssaultJump,
                                            size,
                                            size,
                                            Color::srgba(0.16, 0.33, 0.48, 0.48),
                                            Color::WHITE,
                                        );
                                        button(
                                            actions,
                                            art,
                                            "射",
                                            Action::AssaultFire,
                                            size * 1.12,
                                            size * 1.12,
                                            Color::srgba(0.11, 0.57, 0.52, 0.54),
                                            Color::WHITE,
                                        );
                                    });
                            });
                    }
                });
            });
            root.spawn(Node {
                width: Val::Percent(100.),
                display: if portrait || g.failed {
                    Display::Flex
                } else {
                    Display::None
                },
                flex_direction: if portrait {
                    FlexDirection::Column
                } else {
                    FlexDirection::Row
                },
                justify_content: if portrait {
                    JustifyContent::Center
                } else {
                    JustifyContent::SpaceBetween
                },
                align_items: if portrait {
                    AlignItems::Center
                } else {
                    AlignItems::Stretch
                },
                row_gap: Val::Px(if portrait { 3. } else { 0. }),
                ..default()
            })
            .with_children(|p| {
                if portrait {
                    label(
                        p,
                        art,
                        format!(
                            "进度 {}/3  ·  信标 {}{}",
                            g.stage + 1,
                            g.checkpoint_stage + 1,
                            if g.checkpoint_used { " 已用" } else { "" }
                        ),
                        run_info_size,
                        SOFT,
                    );
                }
                p.spawn(Node {
                    column_gap: Val::Px(if portrait { 8. } else { 0. }),
                    justify_content: if portrait {
                        JustifyContent::Center
                    } else {
                        JustifyContent::FlexEnd
                    },
                    ..row()
                })
                .with_children(|actions| {
                    if g.failed && !g.checkpoint_used {
                        button(
                            actions,
                            art,
                            "从信标继续",
                            Action::AssaultContinue,
                            if portrait { 112. } else { 122. },
                            44.,
                            Color::srgb(0.92, 0.63, 0.27),
                            NAVY,
                        );
                    }
                    button(
                        actions,
                        art,
                        if portrait { "重开" } else { "重新出发" },
                        Action::AssaultReset,
                        if portrait { 88. } else { 104. },
                        44.,
                        Color::srgb(0.34, 0.42, 0.72),
                        Color::WHITE,
                    );
                });
            });
        });
}

fn assault_atlas_sprite(
    parent: &mut ChildSpawnerCommands,
    atlas: &Handle<Image>,
    source: Rect,
    left_percent: f32,
    top_percent: f32,
    width: f32,
    height: f32,
) {
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(left_percent),
            top: Val::Percent(top_percent),
            width: Val::Px(width),
            height: Val::Px(height),
            ..default()
        },
        ImageNode {
            image: atlas.clone(),
            rect: Some(source),
            ..default()
        },
    ));
}

fn bubble_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    compact: bool,
    side: f32,
    width: f32,
    height: f32,
) {
    let g = &s.bubble;
    let field_top = if compact { 62. } else { 76. };
    let landscape = width > height;
    let board_width = if landscape {
        (width * 0.48).min(side * 2.)
    } else {
        side
    };
    let board_height = if landscape { height - 142. } else { side };
    let size = if landscape {
        board_height * 0.114
    } else {
        side * 0.114
    };
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.25, 0.16, 0.29)),
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(art.bubble_story.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    width: Val::Percent(100.),
                    height: Val::Percent(100.),
                    ..default()
                },
            ));
            // A large uninterrupted board keeps the aiming gesture precise on a phone.
            root.spawn((
                BubbleBoard,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(if landscape { 68. } else { field_top }),
                    width: Val::Px(board_width),
                    height: Val::Px(board_height),
                    left: Val::Percent(50.),
                    margin: UiRect::left(Val::Px(-board_width / 2.)),
                    overflow: Overflow::clip(),
                    border: UiRect::ZERO,
                    ..default()
                },
                BackgroundColor(Color::srgba(0.94, 0.78, 0.98, 0.12)),
                BorderColor(Color::srgba(1.0, 0.84, 0.96, 0.52)),
                BorderRadius::all(Val::Px(20.)),
            ))
            .with_children(|board| {
                // Water-like dots make gaps in the cluster feel alive rather than blank.
                for (x, y) in [
                    (8., 17.),
                    (24., 36.),
                    (43., 11.),
                    (68., 30.),
                    (86., 19.),
                    (15., 65.),
                    (55., 54.),
                    (80., 73.),
                    (37., 82.),
                ] {
                    board.spawn((
                        SceneMotion::bob(Vec2::new(
                            x * board_width / 100.,
                            y * board_height / 100.,
                        )),
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(x),
                            top: Val::Percent(y),
                            width: Val::Px(4.),
                            height: Val::Px(4.),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(1., 0.98, 0.93, 0.55)),
                        BorderRadius::all(Val::Px(4.)),
                    ));
                }
                if g.shot.is_none() && !g.failed {
                    for point in g.trajectory() {
                        board.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(point.x * 100.),
                                top: Val::Percent(point.y * 100.),
                                width: Val::Px(5.),
                                height: Val::Px(5.),
                                margin: UiRect::all(Val::Px(-2.5)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(1., 1., 1., 0.7)),
                            BorderRadius::all(Val::Px(3.)),
                        ));
                    }
                    board
                        .spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(50.),
                            top: Val::Percent(89.),
                            margin: UiRect {
                                left: Val::Px(-size / 2.),
                                top: Val::Px(-size / 2.),
                                ..default()
                            },
                            width: Val::Px(size),
                            height: Val::Px(size),
                            ..default()
                        })
                        .with_children(|p| bubble_sprite(p, art, g.next, size));
                }
                for pop in &g.pops {
                    let age = 0.65 - pop.life;
                    for i in 0..3 {
                        let angle = i as f32 * std::f32::consts::TAU / 5.;
                        let pos =
                            Vec2::new(pop.position.x * board_width, pop.position.y * board_height)
                                + Vec2::new(angle.cos(), angle.sin()) * age * 70.;
                        board.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Px(pos.x),
                                top: Val::Px(pos.y + age * age * 45.),
                                width: Val::Px(8. * pop.life / 0.65),
                                height: Val::Px(8. * pop.life / 0.65),
                                ..default()
                            },
                            BackgroundColor(bubble_color(pop.kind).with_alpha(pop.life / 0.65)),
                            BorderRadius::all(Val::Px(5.)),
                        ));
                    }
                }
                for cell in &g.cells {
                    let point = BubbleGame::position(cell.col, cell.row);
                    if cell.rescue {
                        board.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(point.x * 100.),
                                top: Val::Percent(point.y * 100.),
                                margin: UiRect {
                                    left: Val::Px(-size / 2. - 4.),
                                    top: Val::Px(-size / 2. - 4.),
                                    ..default()
                                },
                                width: Val::Px(size + 8.),
                                height: Val::Px(size + 8.),
                                border: UiRect::all(Val::Px(3.)),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                            BorderColor(Color::srgb(1., 0.77, 0.30)),
                            BorderRadius::all(Val::Percent(50.)),
                        ));
                    }
                    board
                        .spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(point.x * 100.),
                            top: Val::Percent(point.y * 100.),
                            margin: UiRect {
                                left: Val::Px(-size / 2.),
                                top: Val::Px(-size / 2.),
                                ..default()
                            },
                            width: Val::Px(size),
                            height: Val::Px(size),
                            ..default()
                        })
                        .with_children(|bubble| bubble_sprite(bubble, art, cell.kind, size));
                }
                if let Some(shot) = &g.shot {
                    board
                        .spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(shot.x * 100.),
                            top: Val::Percent(shot.y * 100.),
                            margin: UiRect {
                                left: Val::Px(-size / 2.),
                                top: Val::Px(-size / 2.),
                                ..default()
                            },
                            width: Val::Px(size),
                            height: Val::Px(size),
                            ..default()
                        })
                        .with_children(|bubble| bubble_sprite(bubble, art, shot.kind, size));
                }
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(if compact { 18. } else { 46. }),
                right: Val::Px(if compact { 18. } else { 46. }),
                top: Val::Px(if compact { 12. } else { 18. }),
                padding: UiRect::horizontal(Val::Px(if landscape { 12. } else { 0. })),
                height: Val::Px(if landscape { 58. } else { 0. }),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: Val::Px(10.),
                ..row()
            })
            .insert((
                BackgroundColor(if landscape {
                    Color::srgba(0.28, 0.12, 0.40, 0.86)
                } else {
                    Color::NONE
                }),
                BorderColor(Color::srgba(1., 0.78, 0.92, 0.75)),
                BorderRadius::all(Val::Px(18.)),
                ZIndex(6),
            ))
            .with_children(|top| {
                top.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .with_children(|brand| {
                    label(
                        brand,
                        art,
                        "彩虹泡泡岛",
                        if landscape {
                            23.
                        } else if compact {
                            20.
                        } else {
                            30.
                        },
                        Color::srgb(1.0, 0.91, 0.98),
                    );
                    label(
                        brand,
                        art,
                        format!("第 {} 关 · 得分 {:04}", g.level, g.score),
                        if compact { 13. } else { 16. },
                        Color::srgb(0.86, 0.91, 1.0),
                    );
                });
                if landscape {
                    top.spawn((
                        Node {
                            padding: UiRect::axes(Val::Px(12.), Val::Px(6.)),
                            align_items: AlignItems::Center,
                            ..row()
                        },
                        BackgroundColor(Color::srgba(0.76, 0.42, 0.73, 0.82)),
                        BorderRadius::all(Val::Px(14.)),
                    ))
                    .with_children(|objective| {
                        label(
                            objective,
                            art,
                            format!("救援 {}/{}", g.rescued, g.rescue_goal),
                            15.,
                            Color::WHITE,
                        );
                    });
                } else {
                    label(
                        top,
                        art,
                        format!("救援泡泡：{}/{}", g.rescued, g.rescue_goal),
                        12.,
                        Color::srgb(1.0, 0.78, 0.88),
                    );
                }
                top.spawn(row()).with_children(|next| {
                    label(
                        next,
                        art,
                        "下一颗",
                        if compact { 12. } else { 16. },
                        Color::srgb(1.0, 0.88, 0.96),
                    );
                    next.spawn(Node {
                        width: Val::Px(if compact { 30. } else { 40. }),
                        height: Val::Px(if compact { 30. } else { 40. }),
                        ..default()
                    })
                    .with_children(|bubble| {
                        bubble_sprite(bubble, art, g.next, if compact { 30. } else { 40. })
                    });
                });
                top.spawn(row()).with_children(|nav| {
                    button(
                        nav,
                        art,
                        "怎么玩",
                        Action::Help,
                        if compact { 62. } else { 90. },
                        42.,
                        Color::srgb(0.39, 0.24, 0.42),
                        Color::srgb(1.0, 0.89, 0.96),
                    );
                    button(
                        nav,
                        art,
                        "游戏库",
                        Action::Library,
                        if compact { 66. } else { 90. },
                        42.,
                        Color::srgb(0.39, 0.24, 0.42),
                        Color::srgb(1.0, 0.89, 0.96),
                    );
                });
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50.),
                    margin: UiRect::left(Val::Px(if compact { -42. } else { -48. })),
                    bottom: Val::Px(if landscape {
                        48.
                    } else if compact {
                        26.
                    } else {
                        34.
                    }),
                    width: Val::Px(if compact { 84. } else { 96. }),
                    height: Val::Px(if compact { 78. } else { 90. }),
                    border: UiRect::all(Val::Px(3.)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.54, 0.39, 0.67)),
                BorderColor(Color::srgb(1.0, 0.76, 0.88)),
                BorderRadius::all(Val::Px(28.)),
            ))
            .with_children(|cannon| {
                cannon
                    .spawn(Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        right: Val::Px(0.),
                        bottom: Val::Px(if compact { 10. } else { 12. }),
                        height: Val::Px(if compact { 30. } else { 34. }),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|badge| {
                        label(
                            badge,
                            art,
                            "♥",
                            if compact { 21. } else { 25. },
                            Color::srgb(1.0, 0.77, 0.84),
                        );
                    });
                cannon.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(40.),
                        top: Val::Px(-20.),
                        width: Val::Percent(20.),
                        height: Val::Px(40.),
                        border: UiRect::all(Val::Px(2.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.98, 0.91, 0.96)),
                    BorderColor(Color::srgb(0.76, 0.58, 0.82)),
                    BorderRadius::all(Val::Px(8.)),
                ));
            });
            if landscape {
                root.spawn((
                    Button,
                    WorldInputBlocker,
                    Action::BubbleFire,
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(50.),
                        margin: UiRect::left(Val::Px(-58.)),
                        bottom: Val::Px(5.),
                        width: Val::Px(116.),
                        height: Val::Px(38.),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(Val::Px(2.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.91, 0.23, 0.62)),
                    BorderColor(Color::WHITE),
                    BorderRadius::all(Val::Px(19.)),
                    ZIndex(8),
                ))
                .with_children(|button| {
                    label(button, art, "发射", 17., Color::WHITE);
                });
            }
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(18.),
                right: Val::Px(18.),
                bottom: Val::Px(4.),
                justify_content: JustifyContent::Center,
                ..row()
            })
            .with_children(|hint| {
                label(
                    hint,
                    art,
                    &g.feedback,
                    if compact { 11. } else { 13. },
                    Color::srgb(1.0, 0.91, 0.96),
                )
            });
            if width >= 760. {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(20.),
                        bottom: Val::Px(34.),
                        width: Val::Px(176.),
                        height: Val::Px(188.),
                        ..default()
                    },
                    ImageNode::new(art.bubble_bunny.clone()),
                    ZIndex(5),
                ));
            }
            if !compact {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(22.),
                        top: Val::Px(100.),
                        width: Val::Px(if compact { 150. } else { 230. }),
                        padding: UiRect::all(Val::Px(12.)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.25, 0.14, 0.31, 0.89)),
                    BorderRadius::all(Val::Px(18.)),
                ))
                .with_children(|p| {
                    label(
                        p,
                        art,
                        "按住瞄准
松手发射",
                        24.,
                        Color::srgb(1.0, 0.88, 0.96),
                    );
                    label(
                        p,
                        art,
                        "看白色虚线
连到两个同色泡泡",
                        16.,
                        Color::srgb(0.92, 0.91, 1.0),
                    );
                    label(
                        p,
                        art,
                        if g.level == 1 {
                            "第 1 关：泡泡墙不会下压"
                        } else {
                            "连续 8 次未消除才会下压"
                        },
                        13.,
                        Color::srgb(1.0, 0.79, 0.89),
                    );
                    button(
                        p,
                        art,
                        "帮我瞄准",
                        Action::BubbleAssist,
                        160.,
                        52.,
                        PAPER,
                        NAVY,
                    );
                    button(p, art, "发射 →", Action::BubbleFire, 160., 60., MINT, NAVY);
                    button(
                        p,
                        art,
                        "重新开始",
                        Action::BubbleReset,
                        120.,
                        44.,
                        PAPER,
                        NAVY,
                    );
                });
            }
            if g.failed {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        align_self: AlignSelf::Center,
                        justify_self: JustifySelf::Center,
                        width: Val::Px(if compact { 300. } else { 360. }),
                        height: Val::Px(212.),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.08, 0.18, 0.29, 0.93)),
                    BorderRadius::all(Val::Px(20.)),
                ))
                .with_children(|panel| {
                    label(panel, art, "泡泡压到底啦", 24., Color::WHITE);
                    label(panel, art, format!("本次泡泡分 {}", g.score), 15., SOFT);
                    button(
                        panel,
                        art,
                        "重新挑战",
                        Action::BubbleReset,
                        136.,
                        44.,
                        Color::srgb(0.94, 0.45, 0.25),
                        Color::WHITE,
                    );
                    button(
                        panel,
                        art,
                        "回到游戏库",
                        Action::Library,
                        136.,
                        42.,
                        PAPER,
                        NAVY,
                    );
                });
            }
        });
}

fn fruit_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    compact: bool,
    width: f32,
    height: f32,
) {
    let g = &s.fruit;
    let landscape = width > height;
    let compact_landscape = landscape && compact;
    let (paper_left, paper_top, paper_width, paper_height) =
        backdrop_cover_bounds(width, height, 1672., 941.);
    let size = if landscape {
        108.
    } else if compact {
        84.
    } else {
        150.
    };
    let narrow_compact = compact && width < 360.;
    let score_font = if narrow_compact {
        14.
    } else if compact {
        20.
    } else {
        28.
    };
    let best_font = if narrow_compact {
        10.
    } else if compact {
        12.
    } else {
        15.
    };
    let power_gaps = if compact { 4. } else { 16. };
    let power_right_margin = if compact { 10. } else { 20. };
    let power_column_width = ((width - power_right_margin - power_gaps * 2.) / 3.).max(1.);
    let power_diameter = if compact {
        power_column_width.min(54.)
    } else {
        66.
    };
    let power_button_width = power_column_width
        .min(if compact { 98. } else { 122. })
        .max(power_diameter);
    let landscape_goal_width = if compact_landscape {
        ((width - 32.) * 0.52).clamp(100., 164.)
    } else {
        164.
    };
    let landscape_timer_width = if compact_landscape {
        ((width - 32.) * 0.38).clamp(90., 132.)
    } else {
        132.
    };
    let landscape_timer_left = if compact_landscape {
        width - landscape_timer_width - 12.
    } else {
        202.
    };
    let (feedback_left, feedback_top, feedback_width) = if landscape {
        (width * 0.23, if compact { 65. } else { 82. }, width * 0.54)
    } else if compact {
        (138., 78., (width - 150.).max(1.))
    } else {
        (200., 96., (width - 224.).max(1.))
    };
    let end_panel_scale = ((width - 24.) / 310.)
        .min((height - 24.) / 160.)
        .clamp(0.45, 1.);
    let end_panel_width = (width - 24.).clamp(1., 310.);
    let end_panel_height = (height - 24.).clamp(1., 160.);
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                overflow: Overflow::clip(),
                ..default()
            },
            BackgroundColor(Color::srgb(0.94, 0.88, 0.75)),
        ))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(art.fruit_paper.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(paper_left),
                    top: Val::Px(paper_top),
                    width: Val::Px(paper_width),
                    height: Val::Px(paper_height),
                    ..default()
                },
            ));
            for (x, y, w) in [
                (4., 18., 22.),
                (62., 12., 16.),
                (75., 72., 19.),
                (20., 82., 14.),
            ] {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(x),
                        top: Val::Percent(y),
                        width: Val::Percent(w),
                        height: Val::Px(2.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.19, 0.18, 0.15, 0.20)),
                ));
            }
            if g.hit_flash > 0. {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(1., 0.84, 0.40, (g.hit_flash / 0.16) * 0.14)),
                ));
            }
            for fruit in &g.fruits {
                root.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(fruit.x * 100.),
                    top: Val::Percent(fruit.y * 100.),
                    width: Val::Px(size),
                    height: Val::Px(size),
                    ..default()
                })
                .with_children(|node| fruit_sprite(node, art, fruit.kind, fruit.bomb, size));
            }
            for slice in &g.slices {
                let fade = (slice.life / 0.82).clamp(0., 1.);
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(slice.x * 100.),
                        top: Val::Percent(slice.y * 100.),
                        width: Val::Px(size * 1.55),
                        height: Val::Px(size * 1.55),
                        overflow: Overflow::visible(),
                        ..default()
                    },
                    // Effects should sit above remaining fruit, but underneath
                    // the score and navigation controls drawn later.
                    ZIndex(3),
                ))
                .with_children(|node| {
                    fruit_slice_sprite(node, art, slice, size, fade);
                });
            }
            // Top score plate, target card, and heart bank follow the confirmed
            // fruit-party composition while keeping the play field unobstructed.
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: if narrow_compact {
                        Val::Px((width * 0.34).max(82.))
                    } else {
                        Val::Percent(28.)
                    },
                    top: Val::Px(if compact { 10. } else { 16. }),
                    height: Val::Px(if compact { 54. } else { 66. }),
                    left: if compact {
                        Val::Px(if narrow_compact { 12. } else { width * 0.24 })
                    } else {
                        Val::Percent(36.)
                    },
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(2.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.12, 0.025, 0.018, 0.78)),
                BorderRadius::all(Val::Px(16.)),
            ))
            .with_children(|plate| {
                label(
                    plate,
                    art,
                    format!("得分  {:04}", g.score),
                    score_font,
                    Color::srgb(1., 0.82, 0.35),
                );
                label(
                    plate,
                    art,
                    format!("最佳  {:05}", g.best_score),
                    best_font,
                    Color::srgb(1., 0.91, 0.72),
                );
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(if landscape {
                        if compact_landscape { 12. } else { 24. }
                    } else if compact {
                        12.
                    } else {
                        24.
                    }),
                    top: Val::Px(if landscape {
                        82.
                    } else if compact {
                        78.
                    } else {
                        96.
                    }),
                    width: Val::Px(if landscape {
                        landscape_goal_width
                    } else if compact {
                        118.
                    } else {
                        168.
                    }),
                    height: Val::Px(if landscape {
                        60.
                    } else if compact {
                        90.
                    } else {
                        112.
                    }),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(4.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.12, 0.025, 0.018, 0.78)),
                BorderRadius::all(Val::Px(14.)),
            ))
            .with_children(|card| {
                label(
                    card,
                    art,
                    "本轮目标",
                    if compact { 12. } else { 15. },
                    Color::srgb(1., 0.88, 0.68),
                );
                label(
                    card,
                    art,
                    format!("{}/{}", g.stage_progress, g.stage_target),
                    if compact { 25. } else { 34. },
                    Color::srgb(1., 0.82, 0.35),
                );
                label(
                    card,
                    art,
                    format!("第 {} 轮", g.stage),
                    if compact { 12. } else { 15. },
                    Color::srgb(1., 0.91, 0.72),
                );
            });
            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(if landscape {
                        landscape_timer_left
                    } else if compact {
                        12.
                    } else {
                        24.
                    }),
                    top: Val::Px(if landscape {
                        82.
                    } else if compact {
                        174.
                    } else {
                        218.
                    }),
                    width: Val::Px(if landscape {
                        landscape_timer_width
                    } else if compact {
                        118.
                    } else {
                        168.
                    }),
                    height: Val::Px(if landscape {
                        60.
                    } else if compact {
                        56.
                    } else {
                        68.
                    }),
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(1.),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.12, 0.025, 0.018, 0.82)),
                BorderRadius::all(Val::Px(14.)),
            ))
            .with_children(|timer| {
                label(
                    timer,
                    art,
                    "限时挑战",
                    if compact { 11. } else { 14. },
                    Color::srgb(1., 0.88, 0.68),
                );
                label(
                    timer,
                    art,
                    format!("0:{:02}", g.time_left.ceil() as u32),
                    if compact { 23. } else { 30. },
                    if g.time_left <= 10. {
                        Color::srgb(1., 0.30, 0.22)
                    } else {
                        Color::srgb(1., 0.82, 0.35)
                    },
                );
            });
            if g.freeze_left > 0. || g.double_left > 0. {
                root.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(if landscape {
                        12.
                    } else if compact {
                        12.
                    } else {
                        24.
                    }),
                    top: Val::Px(if landscape {
                        144.
                    } else if compact {
                        238.
                    } else {
                        294.
                    }),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(2.),
                    ..default()
                })
                .with_children(|status| {
                    if g.freeze_left > 0. {
                        label(
                            status,
                            art,
                            format!("❄ 冻结 {:.0}s", g.freeze_left.ceil()),
                            if compact { 11. } else { 14. },
                            Color::srgb(0.66, 0.91, 1.),
                        );
                    }
                    if g.double_left > 0. {
                        label(
                            status,
                            art,
                            format!("×2 得分 {:.0}s", g.double_left.ceil()),
                            if compact { 11. } else { 14. },
                            Color::srgb(1., 0.82, 0.35),
                        );
                    }
                });
            }
            root.spawn(Node {
                position_type: PositionType::Absolute,
                right: Val::Px(if compact { 12. } else { 24. }),
                top: Val::Px(if compact { 14. } else { 20. }),
                height: Val::Px(if compact { 44. } else { 50. }),
                align_items: AlignItems::Center,
                column_gap: Val::Px(if compact { 2. } else { 8. }),
                ..row()
            })
            .with_children(|bank| {
                if narrow_compact {
                    label(
                        bank,
                        art,
                        format!("{} ♥", g.lives),
                        15.,
                        Color::srgb(0.94, 0.18, 0.20),
                    );
                } else {
                    for i in 0..3 {
                        label(
                            bank,
                            art,
                            if i < g.lives as usize { "♥" } else { "♡" },
                            if compact { 24. } else { 34. },
                            if i < g.lives as usize {
                                Color::srgb(0.94, 0.18, 0.20)
                            } else {
                                Color::srgb(0.64, 0.43, 0.38)
                            },
                        );
                    }
                }
                if compact {
                    touch_icon_button(
                        bank,
                        art,
                        "?",
                        Action::Help,
                        44.,
                        28.,
                        28.,
                        18.,
                        Color::srgba(0.12, 0.025, 0.018, 0.82),
                        Color::WHITE,
                    );
                    touch_icon_button(
                        bank,
                        art,
                        "库",
                        Action::Library,
                        44.,
                        34.,
                        30.,
                        14.,
                        Color::srgba(0.12, 0.025, 0.018, 0.82),
                        Color::WHITE,
                    );
                } else {
                    button(
                        bank,
                        art,
                        "?",
                        Action::Help,
                        42.,
                        42.,
                        Color::srgba(0.12, 0.025, 0.018, 0.82),
                        Color::WHITE,
                    );
                    button(
                        bank,
                        art,
                        "游戏库",
                        Action::Library,
                        86.,
                        42.,
                        Color::srgba(0.12, 0.025, 0.018, 0.82),
                        Color::WHITE,
                    );
                }
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                left: Val::Px(feedback_left),
                top: Val::Px(feedback_top),
                width: Val::Px(feedback_width),
                max_width: Val::Px(feedback_width),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|p| {
                label(
                    p,
                    art,
                    &g.feedback,
                    if compact { 13. } else { 17. },
                    Color::srgb(1.0, 0.88, 0.67),
                );
            });
            root.spawn(Node {
                position_type: PositionType::Absolute,
                right: Val::Px(if compact { 10. } else { 20. }),
                bottom: Val::Px(if compact { 8. } else { 12. }),
                align_items: AlignItems::FlexEnd,
                column_gap: Val::Px(if compact { 2. } else { 8. }),
                ..row()
            })
            .with_children(|powers| {
                for (name, count, action, color, icon) in [
                    (
                        "冰冻",
                        g.freeze_charges,
                        0,
                        Color::srgb(0.16, 0.50, 0.74),
                        "❄",
                    ),
                    (
                        "双倍",
                        g.double_charges,
                        1,
                        Color::srgb(0.80, 0.39, 0.12),
                        "×2",
                    ),
                    (
                        "清场",
                        g.clear_charges,
                        2,
                        Color::srgb(0.54, 0.26, 0.45),
                        "●",
                    ),
                ] {
                    let diameter = power_diameter;
                    powers
                        .spawn((
                            Button,
                            Action::FruitPowerup(action),
                            Node {
                                width: Val::Px(power_button_width),
                                height: Val::Px(diameter + if compact { 20. } else { 22. }),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(2.),
                                ..default()
                            },
                            BackgroundColor(Color::NONE),
                        ))
                        .with_children(|power| {
                            power
                                .spawn((
                                    Node {
                                        width: Val::Px(diameter),
                                        height: Val::Px(diameter),
                                        position_type: PositionType::Relative,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        border: UiRect::all(Val::Px(2.)),
                                        ..default()
                                    },
                                    BackgroundColor(color),
                                    BorderColor(Color::srgba(1., 0.92, 0.82, 0.88)),
                                    BorderRadius::all(Val::Percent(50.)),
                                ))
                                .with_children(|disc| {
                                    if action == 2 {
                                        // A simple fuse highlight keeps the clear-item
                                        // icon legible without relying on emoji fonts.
                                        disc.spawn((
                                            Node {
                                                position_type: PositionType::Absolute,
                                                width: Val::Px(9.),
                                                height: Val::Px(4.),
                                                left: Val::Px(diameter * 0.58),
                                                top: Val::Px(diameter * 0.20),
                                                ..default()
                                            },
                                            BackgroundColor(Color::srgb(1., 0.79, 0.35)),
                                            BorderRadius::all(Val::Px(2.)),
                                        ));
                                    }
                                    label(
                                        disc,
                                        art,
                                        icon,
                                        if compact { 22. } else { 28. },
                                        Color::WHITE,
                                    );
                                    disc.spawn((
                                        Node {
                                            position_type: PositionType::Absolute,
                                            right: Val::Px(-2.),
                                            top: Val::Px(-1.),
                                            min_width: Val::Px(if compact { 22. } else { 26. }),
                                            height: Val::Px(if compact { 19. } else { 22. }),
                                            padding: UiRect::horizontal(Val::Px(4.)),
                                            align_items: AlignItems::Center,
                                            justify_content: JustifyContent::Center,
                                            ..default()
                                        },
                                        BackgroundColor(Color::srgb(0.20, 0.07, 0.05)),
                                        BorderColor(Color::srgba(1., 0.88, 0.66, 0.85)),
                                        BorderRadius::all(Val::Px(10.)),
                                    ))
                                    .with_children(|badge| {
                                        label(
                                            badge,
                                            art,
                                            format!("×{}", count),
                                            if compact { 9. } else { 11. },
                                            Color::WHITE,
                                        );
                                    });
                                });
                            label(
                                power,
                                art,
                                name,
                                if compact { 10. } else { 12. },
                                Color::srgb(1., 0.91, 0.72),
                            );
                        });
                }
            });
            if g.failed {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        align_self: AlignSelf::Center,
                        justify_self: JustifySelf::Center,
                        width: Val::Px(end_panel_width),
                        height: Val::Px(end_panel_height),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(12. * end_panel_scale),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.02, 0.06, 0.10, 0.92)),
                    BorderRadius::all(Val::Px(20. * end_panel_scale)),
                ))
                .with_children(|panel| {
                    label(
                        panel,
                        art,
                        if g.time_left <= 0. {
                            "时间到"
                        } else {
                            "忍者休息一下"
                        },
                        24. * end_panel_scale,
                        Color::WHITE,
                    );
                    label(
                        panel,
                        art,
                        format!("本次得分 {}", g.score),
                        15. * end_panel_scale,
                        SOFT,
                    );
                    label(
                        panel,
                        art,
                        format!("到达第 {} 轮 · 最长连击 {}", g.stage, g.best_combo),
                        13. * end_panel_scale,
                        SOFT,
                    );
                    button(
                        panel,
                        art,
                        "重新切水果",
                        Action::FruitReset,
                        140. * end_panel_scale,
                        44. * end_panel_scale,
                        Color::srgb(0.82, 0.33, 0.25),
                        Color::WHITE,
                    );
                });
            }
        });
}

fn fruit_color(kind: u8) -> Color {
    let colors = [
        Color::srgb(0.95, 0.28, 0.28),
        Color::srgb(1., 0.70, 0.18),
        Color::srgb(0.28, 0.78, 0.40),
        Color::srgb(0.72, 0.35, 0.80),
        Color::srgb(0.95, 0.52, 0.18),
    ];
    match kind {
        5 => Color::srgb(1.0, 0.78, 0.18),
        6 => Color::srgb(0.91, 0.20, 0.25),
        7 => Color::srgb(0.98, 0.76, 0.20),
        8 => Color::srgb(0.98, 0.47, 0.56),
        9 => Color::srgb(0.95, 0.65, 0.20),
        _ => colors[kind as usize % colors.len()],
    }
}

fn fruit_sprite(parent: &mut ChildSpawnerCommands, art: &Art, kind: u8, bomb: bool, _size: f32) {
    if (6..=9).contains(&kind) && !bomb {
        let cell_w = 647.5;
        let cell_h = 607.;
        let index = (kind - 6) as usize;
        let column = index % 2;
        let row = index / 2;
        let inset = 10.;
        let mut image = ImageNode::new(art.fruit_extras.clone());
        image.rect = Some(Rect::from_corners(
            Vec2::new(column as f32 * cell_w + inset, row as f32 * cell_h + inset),
            Vec2::new(
                (column + 1) as f32 * cell_w - inset,
                (row + 1) as f32 * cell_h - inset,
            ),
        ));
        parent.spawn((
            image,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                ..default()
            },
        ));
        return;
    }
    let index = if bomb { 6 } else { kind.min(5) as usize };
    let column = index % 4;
    let row = index / 4;
    let cell = 443.5;
    let inset = 8.;
    let mut image = ImageNode::new(art.fruit_sprites.clone());
    image.rect = Some(Rect::from_corners(
        Vec2::new(column as f32 * cell + inset, row as f32 * cell + inset),
        Vec2::new(
            (column + 1) as f32 * cell - inset,
            (row + 1) as f32 * cell - inset,
        ),
    ));
    parent.spawn((
        image,
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            ..default()
        },
    ));
}

fn bomber_joystick_direction(offset: Vec2, radius: f32) -> Option<(i8, i8)> {
    let min = radius.max(1.) * 0.24;
    if offset.length() < min {
        return None;
    }
    if offset.x.abs() >= offset.y.abs() {
        Some((if offset.x > 0. { 1 } else { -1 }, 0))
    } else {
        Some((0, if offset.y > 0. { 1 } else { -1 }))
    }
}

fn bubble_color(kind: BubbleKind) -> Color {
    match kind {
        BubbleKind::Coral => Color::srgb(0.94, 0.31, 0.35),
        BubbleKind::Gold => Color::srgb(1.00, 0.70, 0.18),
        BubbleKind::Mint => Color::srgb(0.23, 0.79, 0.61),
        BubbleKind::Violet => Color::srgb(0.55, 0.40, 0.91),
        BubbleKind::Rainbow => Color::srgb(0.96, 0.48, 0.72),
        BubbleKind::Bomb => Color::srgb(0.26, 0.28, 0.40),
    }
}

fn fruit_slice_image(art: &Art, kind: u8) -> ImageNode {
    let (texture, index, cell_w, cell_h, inset) = if kind <= 3 {
        (art.fruit_sliced.clone(), kind as usize, 630.5, 623.5, 18.)
    } else {
        let index = match kind {
            4 | 8 => 2, // orange
            5 | 9 => 3, // starfruit
            6 => 0,     // strawberry
            7 => 1,     // banana
            _ => 0,
        };
        (art.fruit_sliced_extras.clone(), index, 627., 627., 18.)
    };
    let column = index % 2;
    let row = index / 2;
    let mut image = ImageNode::new(texture);
    image.rect = Some(Rect::from_corners(
        Vec2::new(column as f32 * cell_w + inset, row as f32 * cell_h + inset),
        Vec2::new(
            (column + 1) as f32 * cell_w - inset,
            (row + 1) as f32 * cell_h - inset,
        ),
    ));
    image
}

fn fruit_slice_sprite(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    slice: &FruitSlice,
    size: f32,
    fade: f32,
) {
    let progress = 1. - fade;
    let drift = slice.slash * (size * progress * 0.40);
    let mut image = fruit_slice_image(art, slice.kind);
    image.color = Color::srgba(1., 1., 1., fade);
    parent.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(-size * (0.88 + progress * 0.08) + drift.x),
            top: Val::Px(-size * (0.88 + progress * 0.08) + drift.y),
            width: Val::Px(size * (1.76 + progress * 0.16)),
            height: Val::Px(size * (1.76 + progress * 0.16)),
            ..default()
        },
        image,
    ));
}

fn bubble_sprite(parent: &mut ChildSpawnerCommands, art: &Art, kind: BubbleKind, size: f32) {
    let color = bubble_color(kind);
    parent
        .spawn((
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                border: UiRect::all(Val::Px(2.)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(color),
            BorderColor(Color::srgba(1., 1., 1., 0.65)),
            BorderRadius::all(Val::Px(size)),
        ))
        .with_children(|body| {
            body.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(18.),
                    top: Val::Percent(14.),
                    width: Val::Percent(30.),
                    height: Val::Percent(23.),
                    ..default()
                },
                BackgroundColor(Color::srgba(1., 1., 1., 0.56)),
                BorderRadius::all(Val::Px(size)),
            ));
            if kind == BubbleKind::Rainbow {
                body.spawn((
                    Node {
                        width: Val::Percent(46.),
                        height: Val::Percent(16.),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.45, 0.80, 0.95)),
                    BorderRadius::all(Val::Px(5.)),
                ));
            } else if kind == BubbleKind::Bomb {
                label(body, art, "★", size * 0.45, Color::srgb(1., 0.80, 0.25));
            }
        });
}

fn tank_ui(
    commands: &mut Commands,
    s: &Session,
    art: &Art,
    _compact: bool,
    width: f32,
    height: f32,
) {
    // Keep the same approved 13×13 pixel battlefield on phones and wide
    // displays. The old desktop-only painterly scene was a different visual
    // proposal and split the game into two unrelated designs.
    tank_mobile_ui(commands, &s.tank, art, width, height);
}

fn tank_classic_tile(
    parent: &mut ChildSpawnerCommands,
    index: usize,
    width: f32,
    height: f32,
    variation: usize,
) {
    match index {
        2 => {
            parent
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(width * 0.025),
                        top: Val::Px(height * 0.025),
                        width: Val::Px(width * 0.95),
                        height: Val::Px(height * 0.95),
                        flex_direction: FlexDirection::Column,
                        justify_content: JustifyContent::SpaceEvenly,
                        padding: UiRect::all(Val::Px(2.)),
                        row_gap: Val::Px(2.),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.42, 0.10, 0.06)),
                    BorderColor(Color::srgb(0.67, 0.22, 0.10)),
                ))
                .with_children(|wall| {
                    for row_index in 0..3 {
                        wall.spawn(Node {
                            width: Val::Percent(100.),
                            height: Val::Percent(29.),
                            column_gap: Val::Px(2.),
                            ..row()
                        })
                        .with_children(|line| {
                            let count = if (row_index + variation) % 2 == 0 {
                                2
                            } else {
                                3
                            };
                            for brick in 0..count {
                                line.spawn((
                                    Node {
                                        width: Val::Percent(100. / count as f32),
                                        height: Val::Percent(100.),
                                        border: UiRect::all(Val::Px(1.)),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgb(
                                        0.72 + (brick % 2) as f32 * 0.06,
                                        0.20,
                                        0.09,
                                    )),
                                    BorderColor(Color::srgb(0.90, 0.39, 0.18)),
                                    BorderRadius::all(Val::Px(2.)),
                                ));
                            }
                        });
                    }
                });
        }
        3 => {
            parent
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(width * 0.025),
                        top: Val::Px(height * 0.025),
                        width: Val::Px(width * 0.95),
                        height: Val::Px(height * 0.95),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.52, 0.56, 0.54)),
                    BorderColor(Color::srgb(0.78, 0.81, 0.77)),
                ))
                .with_children(|steel| {
                    for (left, top) in [(8., 8.), (82., 8.), (8., 76.), (82., 76.)] {
                        steel.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(left),
                                top: Val::Percent(top),
                                width: Val::Px(4.),
                                height: Val::Px(4.),
                                ..default()
                            },
                            BackgroundColor(Color::srgb(0.80, 0.83, 0.81)),
                            BorderRadius::all(Val::Percent(50.)),
                        ));
                    }
                });
        }
        4 => {
            parent
                .spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(width * 0.025),
                        top: Val::Px(height * 0.025),
                        width: Val::Px(width * 0.95),
                        height: Val::Px(height * 0.95),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.32, 0.12)),
                    BorderColor(Color::srgb(0.31, 0.51, 0.17)),
                ))
                .with_children(|grass| {
                    for leaf in 0..7 {
                        let x = (leaf * 17 + variation * 7) % 80;
                        let y = (leaf * 29 + variation * 11) % 78;
                        grass.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(x as f32),
                                top: Val::Percent(y as f32),
                                width: Val::Px(width * 0.19),
                                height: Val::Px(height * 0.21),
                                ..default()
                            },
                            BackgroundColor(if leaf % 2 == 0 {
                                Color::srgb(0.28, 0.60, 0.16)
                            } else {
                                Color::srgb(0.18, 0.45, 0.13)
                            }),
                            BorderRadius::all(Val::Px(5.)),
                        ));
                    }
                });
        }
        _ => {}
    }
}

fn tank_sprite_image(art: &Art, friendly: bool, tint: Color) -> ImageNode {
    let cell = 887.;
    let column = usize::from(!friendly);
    let mut image = ImageNode::new(art.tank_sprites.clone());
    image.image_mode = NodeImageMode::Stretch;
    image.color = tint;
    image.rect = Some(Rect::from_corners(
        Vec2::new(column as f32 * cell, 0.),
        Vec2::new((column + 1) as f32 * cell, cell),
    ));
    image
}

fn tank_hud_stat(
    parent: &mut ChildSpawnerCommands,
    art: &Art,
    _icon: &str,
    caption: &str,
    value: impl Into<String>,
    _accent: Color,
) {
    let value = value.into();
    let level = caption == "战区";
    let armor = caption == "护甲";
    let count = value.parse::<usize>().unwrap_or(0).min(3);
    parent
        .spawn((
            Node {
                width: Val::Percent(100.),
                min_height: Val::Px(34.),
                padding: UiRect::axes(Val::Px(8.), Val::Px(5.)),
                column_gap: Val::Px(8.),
                align_items: AlignItems::Center,
                border: UiRect::bottom(Val::Px(1.)),
                ..row()
            },
            BackgroundColor(Color::srgba(0.10, 0.10, 0.10, 0.10)),
            BorderColor(Color::srgba(0.12, 0.12, 0.12, 0.24)),
        ))
        .with_children(|stat| {
            if !level {
                label(stat, art, caption, 12., Color::srgb(0.16, 0.16, 0.16));
            }
            label(
                stat,
                art,
                value,
                if level { 20. } else { 18. },
                Color::srgb(0.08, 0.08, 0.08),
            );
            if armor {
                for _ in 0..count {
                    label(stat, art, "◆", 13., Color::srgb(0.13, 0.36, 0.65));
                }
            }
        });
}

fn tank_mobile_ui(commands: &mut Commands, g: &TankGame, art: &Art, width: f32, height: f32) {
    let compact_landscape = width > height;
    let ultra_compact_landscape = compact_landscape && width < 520.;
    let stick_side = if compact_landscape {
        (height * 0.24).clamp(72., 128.)
    } else {
        (width * 0.27).clamp(92., 144.)
    };
    let fire_side = if compact_landscape {
        (height * 0.23).clamp(64., 120.)
    } else {
        (width * 0.20).clamp(78., 112.)
    };
    let portrait_hud_bottom = if width < 340. { 48. } else { 58. };
    let portrait_controls_top = height - height * 0.06 - stick_side.max(fire_side);
    let portrait_available = (portrait_controls_top - portrait_hud_bottom - 16.).max(1.);
    let portrait_board_height = if compact_landscape {
        0.
    } else {
        (width * 0.92).min(portrait_available)
    };
    let board_top = if ultra_compact_landscape {
        height * 0.19
    } else if compact_landscape {
        height * 0.052
    } else {
        // The approved phone composition places the arena lower in the tall
        // canvas, balancing the top HUD against the generous bottom controls.
        portrait_hud_bottom + ((portrait_available - portrait_board_height) * 0.68).max(0.)
    };
    let board_height = if compact_landscape {
        height * if ultra_compact_landscape { 0.76 } else { 0.852 }
    } else {
        portrait_board_height
    };
    let board_left = if ultra_compact_landscape {
        width * 0.05
    } else if compact_landscape {
        width * 0.1125
    } else {
        (width - board_height) * 0.5
    };
    let board_width = if ultra_compact_landscape {
        (board_height * 1.37).min(width * 0.90)
    } else if compact_landscape {
        // Match the approved v6 frame: the 13×13 battle area occupies about
        // two thirds of the phone width, with the gray status rail at right.
        (width * 0.676).min((width - board_left - 150.).max(0.))
    } else {
        board_height
    };
    let cell_w = board_width / TANK_GRID_SIZE as f32;
    let cell_h = board_height / TANK_GRID_SIZE as f32;
    // Portrait gets a square 13×13 arena and a separate bottom control zone;
    // landscape keeps its side HUD while the lightweight controls float over
    // the lower battlefield corners.
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                position_type: PositionType::Relative,
                overflow: Overflow::clip(),
                ..default()
            },
            // The approved v6 phone-landscape frame uses a black pixel field
            // with a separate gray information rail; gray must not wash over
            // the full viewport. Keep the approved deep-blue portrait surface.
            BackgroundColor(if compact_landscape {
                Color::BLACK
            } else {
                Color::srgb(0.055, 0.065, 0.09)
            }),
        ))
        .with_children(|root| {
            if !compact_landscape {
                // Low contrast pixel flecks carry the approved arcade texture
                // without competing with the grid or affecting touch targets.
                for i in 0..1050usize {
                    let seed = i.wrapping_mul(7919).wrapping_add(104729);
                    let x = (seed.wrapping_mul(17) % 1000) as f32 / 10.;
                    let y = (seed.wrapping_mul(31) % 1000) as f32 / 10.;
                    let side = 1. + (seed % 3) as f32;
                    root.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(x),
                            top: Val::Percent(y),
                            width: Val::Px(side),
                            height: Val::Px(side),
                            ..default()
                        },
                        BackgroundColor(if i % 4 == 0 {
                            Color::srgba(0.34, 0.40, 0.53, 0.24)
                        } else {
                            Color::srgba(0.19, 0.24, 0.34, 0.28)
                        }),
                    ));
                }
            }
            if compact_landscape {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(0.),
                        top: Val::Px(0.),
                        width: Val::Px((width - board_left - board_width).max(0.)),
                        height: Val::Percent(100.),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.48, 0.48, 0.46)),
                ));
            }

            root.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(board_left),
                    top: Val::Px(board_top),
                    width: Val::Px(board_width),
                    height: Val::Px(board_height),
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::clip(),
                    border: UiRect::all(Val::Px(2.)),
                    ..default()
                },
                BackgroundColor(Color::BLACK),
                BorderColor(Color::srgb(0.33, 0.33, 0.32)),
            ))
            .with_children(|board| {
                for y in 0..TANK_GRID_SIZE {
                    board
                        .spawn(Node {
                            width: Val::Px(board_width),
                            height: Val::Px(cell_h),
                            min_height: Val::Px(cell_h),
                            column_gap: Val::Px(0.),
                            ..row()
                        })
                        .with_children(|row_node| {
                            for x in 0..TANK_GRID_SIZE {
                                let wall = g.walls.contains(&(x, y));
                                let steel = g.steel.contains(&(x, y));
                                let bush = g.bushes.contains(&(x, y));
                                row_node
                                    .spawn((
                                        Node {
                                            width: Val::Px(cell_w),
                                            height: Val::Px(cell_h),
                                            min_width: Val::Px(cell_w),
                                            min_height: Val::Px(cell_h),
                                            border: UiRect::all(Val::Px(0.5)),
                                            ..default()
                                        },
                                        BackgroundColor(Color::BLACK),
                                        BorderColor(Color::srgba(0.40, 0.40, 0.39, 0.38)),
                                    ))
                                    .with_children(|tile| {
                                        let obstacle = if wall {
                                            Some(2)
                                        } else if steel {
                                            Some(3)
                                        } else if bush {
                                            Some(4)
                                        } else {
                                            None
                                        };
                                        if let Some(index) = obstacle {
                                            tank_classic_tile(
                                                tile,
                                                index,
                                                cell_w,
                                                cell_h,
                                                (x + y) as usize,
                                            );
                                        } else if (x, y) == (6, 12) {
                                            tile.spawn((
                                                Node {
                                                    position_type: PositionType::Absolute,
                                                    left: Val::Px(cell_w * 0.08),
                                                    top: Val::Px(cell_h * 0.08),
                                                    width: Val::Px(cell_w * 0.84),
                                                    height: Val::Px(cell_h * 0.84),
                                                    justify_content: JustifyContent::Center,
                                                    align_items: AlignItems::Center,
                                                    ..default()
                                                },
                                                BackgroundColor(Color::srgb(0.20, 0.43, 0.18)),
                                                BorderColor(Color::srgb(0.67, 0.77, 0.42)),
                                            ))
                                            .with_children(|base| {
                                                label(
                                                    base,
                                                    art,
                                                    "★",
                                                    cell_h * 0.48,
                                                    Color::srgb(0.88, 0.80, 0.40),
                                                );
                                            });
                                        }
                                    });
                            }
                        });
                }
                let draw_tank = |parent: &mut ChildSpawnerCommands,
                                 x: i8,
                                 y: i8,
                                 friendly: bool,
                                 tint: Color,
                                 direction: (i8, i8)| {
                    parent.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(x as f32 * cell_w + (cell_w - cell_h * 0.88) * 0.5),
                            top: Val::Px(y as f32 * cell_h + cell_h * 0.06),
                            width: Val::Px(cell_h * 0.88),
                            height: Val::Px(cell_h * 0.88),
                            ..default()
                        },
                        Transform::from_rotation(Quat::from_rotation_z(match direction {
                            (0, -1) => 0.0,
                            (1, 0) => -std::f32::consts::FRAC_PI_2,
                            (0, 1) => std::f32::consts::PI,
                            (-1, 0) => std::f32::consts::FRAC_PI_2,
                            _ => 0.0,
                        })),
                        tank_sprite_image(art, friendly, tint),
                    ));
                };
                draw_tank(
                    board,
                    g.player.0,
                    g.player.1,
                    true,
                    if g.invulnerable > 0.0 {
                        Color::srgb(0.85, 0.97, 1.0)
                    } else {
                        Color::WHITE
                    },
                    g.direction,
                );
                for enemy in &g.enemies {
                    draw_tank(
                        board,
                        enemy.x,
                        enemy.y,
                        false,
                        if enemy.warning > 0.0 {
                            Color::srgb(1.0, 0.90, 0.62)
                        } else {
                            Color::WHITE
                        },
                        enemy.direction,
                    );
                }
                for bullet in &g.bullets {
                    board.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(bullet.x * cell_w - cell_h * 0.10),
                            top: Val::Px(bullet.y * cell_h - cell_h * 0.10),
                            width: Val::Px(cell_h * 0.20),
                            height: Val::Px(cell_h * 0.20),
                            ..default()
                        },
                        BackgroundColor(if bullet.friendly {
                            Color::srgb(1.0, 0.84, 0.20)
                        } else {
                            Color::srgb(1.0, 0.39, 0.15)
                        }),
                        BorderRadius::all(Val::Percent(50.)),
                    ));
                }
            });

            if !compact_landscape {
                // Portrait HUD is a single full-width row above the square arena.
                let narrow_portrait = width < 340.;
                root.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(8.),
                    right: Val::Px(8.),
                    top: Val::Px(5.),
                    height: Val::Px(if narrow_portrait { 38. } else { 48. }),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(3.),
                    padding: UiRect::horizontal(Val::Px(8.)),
                    border: UiRect::bottom(Val::Px(2.)),
                    ..default()
                })
                .insert(BackgroundColor(Color::srgba(0.015, 0.02, 0.035, 0.84)))
                .insert(BorderColor(Color::srgb(0.42, 0.46, 0.54)))
                .with_children(|hud| {
                    if narrow_portrait {
                        label(hud, art, format!("关{}", g.wave), 9., Color::WHITE);
                        label(hud, art, format!("分{}", g.score % 1000), 9., Color::WHITE);
                        label(hud, art, format!("盾{}", g.lives), 9., Color::WHITE);
                        label(
                            hud,
                            art,
                            format!("敌{}", g.enemies.len() + g.reserves),
                            9.,
                            Color::WHITE,
                        );
                        touch_icon_button(
                            hud,
                            art,
                            "库",
                            Action::Library,
                            44.,
                            26.,
                            30.,
                            9.,
                            Color::srgb(0.18, 0.18, 0.18),
                            Color::WHITE,
                        );
                        touch_icon_button(
                            hud,
                            art,
                            if g.paused { "▶" } else { "Ⅱ" },
                            Action::TankPause,
                            44.,
                            26.,
                            30.,
                            9.,
                            Color::srgb(0.35, 0.35, 0.33),
                            Color::WHITE,
                        );
                        touch_icon_button(
                            hud,
                            art,
                            "重",
                            Action::TankReset,
                            44.,
                            26.,
                            30.,
                            9.,
                            Color::srgb(0.20, 0.20, 0.19),
                            Color::WHITE,
                        );
                    } else {
                        label(hud, art, "迷你坦克大战", 20., Color::srgb(1.0, 0.56, 0.12));
                        label(hud, art, &format!("关卡 {:02}", g.wave), 16., Color::WHITE);
                        label(
                            hud,
                            art,
                            &format!("分数 {:05}", g.score),
                            16.,
                            Color::srgb(1.0, 0.82, 0.18),
                        );
                        label(hud, art, &format!("生命 {}", g.lives), 16., Color::WHITE);
                        touch_icon_button(
                            hud,
                            art,
                            if g.paused { "▶" } else { "Ⅱ" },
                            Action::TankPause,
                            40.,
                            36.,
                            28.,
                            17.,
                            Color::srgb(0.08, 0.10, 0.15),
                            Color::WHITE,
                        );
                    }
                });
            } else if !ultra_compact_landscape {
                root.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(board_left + board_width + 16.),
                    right: Val::Px(8.),
                    top: Val::Px(height * 0.16),
                    width: Val::Px((width - board_left - board_width - 24.).max(1.)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::FlexStart,
                    row_gap: Val::Px(6.),
                    ..default()
                })
                .with_children(|hud| {
                    tank_hud_stat(
                        hud,
                        art,
                        "★",
                        "战区",
                        format!("第 {} 关", g.wave),
                        Color::WHITE,
                    );
                    tank_hud_stat(
                        hud,
                        art,
                        "分",
                        "得分",
                        format!("{:05}", g.score),
                        Color::WHITE,
                    );
                    tank_hud_stat(hud, art, "盾", "护甲", g.lives.to_string(), Color::WHITE);
                    tank_hud_stat(
                        hud,
                        art,
                        "敌",
                        "敌军",
                        (g.enemies.len() + g.reserves).to_string(),
                        Color::WHITE,
                    );
                    button(
                        hud,
                        art,
                        if g.paused { "继续" } else { "暂停" },
                        Action::TankPause,
                        150.,
                        44.,
                        Color::srgb(0.35, 0.35, 0.33),
                        Color::WHITE,
                    );
                    button(
                        hud,
                        art,
                        "重新开始",
                        Action::TankReset,
                        150.,
                        44.,
                        Color::srgb(0.20, 0.20, 0.19),
                        Color::WHITE,
                    );
                });

                root.spawn(Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(14.),
                    top: Val::Px(18.),
                    width: Val::Px(150.),
                    height: Val::Px(44.),
                    ..default()
                })
                .with_children(|nav| {
                    button(
                        nav,
                        art,
                        "游戏库",
                        Action::Library,
                        150.,
                        44.,
                        Color::srgb(0.18, 0.18, 0.18),
                        Color::WHITE,
                    );
                });
            } else {
                root.spawn(Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(8.),
                    right: Val::Px(8.),
                    top: Val::Px(5.),
                    height: Val::Px(48.),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    column_gap: Val::Px(4.),
                    ..default()
                })
                .with_children(|hud| {
                    label(hud, art, &format!("{}关", g.wave), 11., Color::WHITE);
                    label(hud, art, &format!("分{:05}", g.score), 11., Color::WHITE);
                    label(hud, art, &format!("盾{}", g.lives), 11., Color::WHITE);
                    label(
                        hud,
                        art,
                        &format!("敌{}", g.enemies.len() + g.reserves),
                        11.,
                        Color::WHITE,
                    );
                    button(
                        hud,
                        art,
                        "库",
                        Action::Library,
                        36.,
                        30.,
                        Color::srgb(0.18, 0.18, 0.18),
                        Color::WHITE,
                    );
                    button(
                        hud,
                        art,
                        if g.paused { "▶" } else { "Ⅱ" },
                        Action::TankPause,
                        32.,
                        30.,
                        Color::srgb(0.35, 0.35, 0.33),
                        Color::WHITE,
                    );
                    button(
                        hud,
                        art,
                        "重",
                        Action::TankReset,
                        32.,
                        30.,
                        Color::srgb(0.20, 0.20, 0.19),
                        Color::WHITE,
                    );
                });
            }

            if g.paused {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(board_left),
                        top: Val::Px(board_top),
                        width: Val::Px(board_width),
                        height: Val::Px(board_height),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0., 0., 0., 0.68)),
                    ZIndex(4),
                ))
                .with_children(|overlay| {
                    label(overlay, art, "暂停", 42., Color::WHITE);
                });
            }

            root.spawn((
                TankStick,
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(width * 0.01),
                    bottom: Val::Px(height * 0.03),
                    width: Val::Px(stick_side),
                    height: Val::Px(stick_side),
                    border: UiRect::all(Val::Px(if compact_landscape { 2. } else { 2. })),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.10, 0.12, 0.18, 0.82)),
                BorderColor(Color::srgba(1., 1., 1., 0.75)),
                BorderRadius::all(Val::Px(if compact_landscape { 8. } else { 18. })),
            ))
            .with_children(|stick| {
                if compact_landscape {
                    for (left, top, w, h) in [
                        (33., 0., 34., 35.),
                        (33., 65., 34., 35.),
                        (0., 33., 35., 34.),
                        (65., 33., 35., 34.),
                    ] {
                        stick.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(left),
                                top: Val::Percent(top),
                                width: Val::Percent(w),
                                height: Val::Percent(h),
                                border: UiRect::all(Val::Px(1.)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.16, 0.16, 0.16, 0.94)),
                            BorderColor(Color::srgb(0.84, 0.84, 0.84)),
                            BorderRadius::all(Val::Px(4.)),
                        ));
                    }
                } else {
                    for (left, top, w, h) in [
                        (35., 7., 30., 30.),
                        (35., 63., 30., 30.),
                        (7., 35., 30., 30.),
                        (63., 35., 30., 30.),
                    ] {
                        stick.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(left),
                                top: Val::Percent(top),
                                width: Val::Percent(w),
                                height: Val::Percent(h),
                                border: UiRect::all(Val::Px(1.)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.28, 0.31, 0.39, 0.94)),
                            BorderColor(Color::srgb(0.70, 0.73, 0.80)),
                            BorderRadius::all(Val::Px(5.)),
                        ));
                    }
                    stick.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(36.),
                            top: Val::Percent(36.),
                            width: Val::Percent(28.),
                            height: Val::Percent(28.),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.035, 0.045, 0.07)),
                        BorderRadius::all(Val::Px(4.)),
                    ));
                }
                for (glyph, left, top) in [
                    ("▲", 45., 5.),
                    ("▼", 45., 79.),
                    ("◀", 9., 42.),
                    ("▶", 78., 42.),
                ] {
                    stick
                        .spawn(Node {
                            position_type: PositionType::Absolute,
                            left: Val::Percent(left),
                            top: Val::Percent(top),
                            ..default()
                        })
                        .with_children(|arrow| {
                            label(
                                arrow,
                                art,
                                glyph,
                                if compact_landscape { 22. } else { 18. },
                                Color::WHITE,
                            )
                        });
                }
            });

            root.spawn((
                TankFirePad,
                WorldInputBlocker,
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(width * 0.025),
                    bottom: Val::Px(height * 0.03),
                    width: Val::Px(fire_side),
                    height: Val::Px(fire_side),
                    border: UiRect::all(Val::Px(4.)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(if compact_landscape {
                    Color::srgba(0.12, 0.12, 0.12, 0.72)
                } else {
                    Color::srgba(0.72, 0.08, 0.07, 0.97)
                }),
                BorderColor(if compact_landscape {
                    Color::WHITE
                } else {
                    Color::srgb(1.0, 0.48, 0.26)
                }),
                BorderRadius::all(Val::Percent(50.)),
            ))
            .with_children(|fire| {
                if compact_landscape {
                    fire.spawn((
                        Node {
                            width: Val::Px(fire_side * 0.31),
                            height: Val::Px(fire_side * 0.31),
                            border: UiRect::all(Val::Px(3.)),
                            position_type: PositionType::Relative,
                            ..default()
                        },
                        BorderColor(Color::WHITE),
                        BorderRadius::all(Val::Percent(50.)),
                    ))
                    .with_children(|target| {
                        target.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(45.),
                                top: Val::Percent(-20.),
                                width: Val::Percent(10.),
                                height: Val::Percent(140.),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                            BorderRadius::all(Val::Px(3.)),
                        ));
                        target.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                left: Val::Percent(-20.),
                                top: Val::Percent(45.),
                                width: Val::Percent(140.),
                                height: Val::Percent(10.),
                                ..default()
                            },
                            BackgroundColor(Color::WHITE),
                            BorderRadius::all(Val::Px(3.)),
                        ));
                    });
                }
                label(
                    fire,
                    art,
                    "A",
                    if compact_landscape { 18. } else { 30. },
                    Color::WHITE,
                );
            });

            if compact_landscape {
                let bomb_key_side = (fire_side * 0.48).max(44.);
                let key_color = Color::srgb(0.26, 0.26, 0.25);
                root.spawn((
                    Button,
                    ButtonTone(key_color),
                    Action::TankPause,
                    Node {
                        position_type: PositionType::Absolute,
                        right: Val::Px(width * 0.025 + fire_side + 14.),
                        bottom: Val::Px(height * 0.03 + fire_side * 0.55),
                        width: Val::Px(bomb_key_side),
                        height: Val::Px(bomb_key_side),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: UiRect::all(Val::Px(2.)),
                        ..default()
                    },
                    BackgroundColor(key_color),
                    BorderColor(Color::WHITE),
                    BorderRadius::all(Val::Percent(50.)),
                ))
                .with_children(|key| label(key, art, "B", 16., Color::WHITE));
            }

            if g.failed {
                root.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(0.),
                        right: Val::Px(0.),
                        top: Val::Px(0.),
                        bottom: Val::Px(0.),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.02, 0.05, 0.04, 0.86)),
                    ZIndex(5),
                ))
                .with_children(|panel| {
                    label(panel, art, "基地失守", 32., Color::srgb(1.0, 0.67, 0.27));
                    label(
                        panel,
                        art,
                        "可以重试当前关卡，护甲会补满",
                        18.,
                        Color::WHITE,
                    );
                    panel.spawn(row()).with_children(|actions| {
                        button(
                            actions,
                            art,
                            "重试本关",
                            Action::TankRetry,
                            118.,
                            46.,
                            Color::srgb(0.30, 0.74, 0.60),
                            NAVY,
                        );
                        button(
                            actions,
                            art,
                            "返回游戏库",
                            Action::Library,
                            128.,
                            46.,
                            SLATE,
                            Color::WHITE,
                        );
                    });
                });
            }
        });
}
fn magnet_modes_ui(commands: &mut Commands, _s: &Session, art: &Art, compact: bool) {
    commands
        .spawn((
            UiRoot,
            Node {
                width: Val::Percent(100.),
                height: Val::Percent(100.),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(if compact { 13. } else { 18. }),
                padding: UiRect::all(Val::Px(if compact { 22. } else { 36. })),
                ..default()
            },
            BackgroundColor(Color::srgba(0.07, 0.15, 0.19, 0.97)),
        ))
        .with_children(|root| {
            label(
                root,
                art,
                "磁力方块探险家",
                if compact { 28. } else { 34. },
                Color::WHITE,
            );
            label(
                root,
                art,
                "选择一种玩法，所有内容都属于同一个方块世界",
                if compact { 14. } else { 17. },
                SOFT,
            );
            for (mode, description, color) in [
                (
                    GameMode::Island,
                    "小小建造师 · 六关编程闯关",
                    Color::srgb(0.28, 0.62, 0.59),
                ),
                (
                    GameMode::CloudBridge,
                    "云桥工程师 · 搭桥穿越云海",
                    Color::srgb(0.35, 0.53, 0.77),
                ),
                (
                    GameMode::CrystalGarden,
                    "小小动物餐厅 · 自由装修餐厅",
                    Color::srgb(0.59, 0.40, 0.70),
                ),
                (
                    GameMode::FreeBuild,
                    "自由搭建工坊 · 保存你的作品",
                    Color::srgb(0.80, 0.50, 0.24),
                ),
            ] {
                button(
                    root,
                    art,
                    description,
                    Action::SelectGame(mode),
                    if compact { 330. } else { 400. },
                    if compact { 54. } else { 60. },
                    color,
                    Color::WHITE,
                );
            }
            button(
                root,
                art,
                "← 返回游戏库",
                Action::MagnetModesClose,
                142.,
                42.,
                SLATE,
                Color::WHITE,
            );
        });
}

fn library_icon(parent: &mut ChildSpawnerCommands, art: &Art, mode: GameMode) {
    parent
        .spawn((
            Node {
                width: Val::Px(72.),
                height: Val::Px(72.),
                flex_shrink: 0.,
                position_type: PositionType::Relative,
                ..default()
            },
            BackgroundColor(library::card_color(mode)),
            BorderRadius::all(Val::Px(16.)),
        ))
        .with_children(|icon| {
            let block = |icon: &mut ChildSpawnerCommands,
                         x: f32,
                         y: f32,
                         w: f32,
                         h: f32,
                         radius: f32,
                         color: Color| {
                icon.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(x),
                        top: Val::Px(y),
                        width: Val::Px(w),
                        height: Val::Px(h),
                        ..default()
                    },
                    BackgroundColor(color),
                    BorderRadius::all(Val::Px(radius)),
                ));
            };
            let white = Color::WHITE;
            let pale = Color::srgba(1., 1., 1., 0.65);
            match mode {
                GameMode::ForestTrain => {
                    icon.spawn((
                        Node {
                            width: Val::Px(72.),
                            height: Val::Px(72.),
                            ..default()
                        },
                        ImageNode {
                            image: art.forest_icon.clone(),
                            rect: Some(Rect::new(74., 287., 302., 415.)),
                            ..default()
                        },
                    ));
                }
                GameMode::GoldRunner => {
                    icon.spawn((
                        Node {
                            width: Val::Px(72.),
                            height: Val::Px(72.),
                            ..default()
                        },
                        ImageNode {
                            image: art.gold_icon.clone(),
                            rect: Some(Rect::new(58., 447., 249., 650.)),
                            ..default()
                        },
                    ));
                }
                GameMode::Descent => {
                    icon.spawn((
                        Node {
                            width: Val::Px(72.),
                            height: Val::Px(72.),
                            ..default()
                        },
                        ImageNode {
                            image: art.descent_icon.clone(),
                            rect: Some(Rect::new(52., 679., 262., 879.)),
                            ..default()
                        },
                    ));
                }
                GameMode::Island => {
                    block(icon, 12., 39., 25., 21., 3., white);
                    block(icon, 39., 39., 21., 21., 3., pale);
                    block(icon, 25., 16., 24., 21., 3., white);
                }
                GameMode::Tetris => {
                    for (x, y) in [(15., 36.), (29., 36.), (43., 36.), (43., 22.)] {
                        block(icon, x, y, 13., 13., 2., white);
                    }
                }
                GameMode::Breakout => {
                    for (x, y) in [(12., 17.), (28., 17.), (44., 17.), (20., 30.), (36., 30.)] {
                        block(icon, x, y, 14., 10., 3., pale);
                    }
                    block(icon, 19., 53., 34., 7., 4., white);
                    block(icon, 32., 42., 8., 8., 4., white);
                }
                GameMode::ElementLab => {
                    for (x, y) in [
                        (11., 12.),
                        (31., 12.),
                        (51., 12.),
                        (11., 32.),
                        (31., 32.),
                        (51., 32.),
                    ] {
                        block(
                            icon,
                            x,
                            y,
                            15.,
                            15.,
                            3.,
                            if x == 31. { pale } else { white },
                        );
                    }
                    block(icon, 31., 52., 15., 8., 3., pale);
                }
                GameMode::LightPath => {
                    let beam = Color::srgb(0.45, 0.90, 1.);
                    block(icon, 9., 34., 27., 4., 2., beam);
                    block(icon, 33., 22., 4., 17., 2., beam);
                    block(icon, 33., 22., 20., 4., 2., beam);
                    block(icon, 49., 15., 13., 13., 7., white);
                }
                GameMode::GardenDefense => {
                    icon.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(4.),
                            top: Val::Px(4.),
                            width: Val::Px(64.),
                            height: Val::Px(64.),
                            ..default()
                        },
                        ImageNode {
                            image: art.garden_plants.clone(),
                            rect: Some(Rect::new(44., 34., 273., 297.)),
                            ..default()
                        },
                    ));
                }
                GameMode::Ball2048 | GameMode::BubbleIsland | GameMode::BubbleBomber => {
                    block(icon, 10., 31., 24., 24., 12., white);
                    block(icon, 35., 14., 26., 26., 13., pale);
                    block(icon, 39., 43., 17., 17., 9., white);
                }
                GameMode::Gatefront => {
                    let gold = Color::srgb(0.98, 0.75, 0.14);
                    let cyan = Color::srgb(0.22, 0.86, 1.0);
                    block(icon, 14., 18., 44., 36., 14., Color::srgb(0.16, 0.42, 0.82));
                    block(icon, 32., 12., 8., 18., 3., gold);
                    block(icon, 20., 30., 32., 9., 4., cyan);
                    block(icon, 12., 48., 48., 12., 4., Color::srgb(0.82, 0.16, 0.20));
                }
                GameMode::GatefrontWeb => {
                    let gold = Color::srgb(0.98, 0.75, 0.14);
                    let cyan = Color::srgb(0.22, 0.86, 1.0);
                    block(icon, 14., 16., 44., 38., 12., Color::srgb(0.08, 0.22, 0.44));
                    block(icon, 20., 22., 32., 18., 4., cyan);
                    block(icon, 26., 27., 20., 8., 2., Color::srgb(0.06, 0.14, 0.28));
                    block(icon, 18., 46., 36., 8., 4., gold);
                }
                GameMode::PolyBridge => {
                    let wood = Color::srgb(0.84, 0.60, 0.34);
                    let road = Color::srgb(0.24, 0.28, 0.33);
                    let anchor = Color::srgb(0.90, 0.29, 0.23);
                    let water = Color::srgb(0.32, 0.72, 0.80);
                    block(icon, 6., 44., 60., 16., 4., water);
                    block(icon, 8., 33., 56., 9., 2., road);
                    block(icon, 16., 18., 40., 6., 2., wood);
                    block(icon, 16., 18., 6., 18., 2., wood);
                    block(icon, 33., 18., 6., 18., 2., wood);
                    block(icon, 50., 18., 6., 18., 2., wood);
                    block(icon, 6., 31., 10., 10., 5., anchor);
                    block(icon, 56., 31., 10., 10., 5., anchor);
                }
                GameMode::BadPiggies => {
                    let wood = Color::srgb(0.78, 0.54, 0.28);
                    let wheel = Color::srgb(0.16, 0.19, 0.23);
                    let rocket = Color::srgb(0.90, 0.22, 0.18);
                    let green = Color::srgb(0.38, 0.82, 0.26);
                    block(icon, 20., 26., 34., 18., 3., wood);
                    block(icon, 28., 16., 18., 14., 7., green);
                    block(icon, 10., 31., 14., 8., 4., rocket);
                    block(icon, 22., 40., 14., 14., 7., wheel);
                    block(icon, 40., 40., 14., 14., 7., wheel);
                }
                GameMode::Townscaper => {
                    let stone = Color::srgb(0.84, 0.80, 0.72);
                    let red = Color::srgb(0.78, 0.30, 0.24);
                    let cream = Color::srgb(0.95, 0.90, 0.80);
                    let roof = Color::srgb(0.68, 0.28, 0.18);
                    let sea = Color::srgb(0.28, 0.72, 0.80);
                    block(icon, 12., 48., 48., 10., 4., sea);
                    block(icon, 16., 40., 40., 10., 2., stone);
                    block(icon, 18., 28., 18., 14., 2., red);
                    block(icon, 16., 22., 22., 8., 3., roof);
                    block(icon, 38., 18., 14., 24., 2., cream);
                    block(icon, 38., 25., 14., 6., 1., red);
                    block(icon, 36., 12., 18., 8., 4., roof);
                }
                GameMode::WorldOfGoo => {
                    let goo = Color::srgb(0.12, 0.14, 0.18);
                    let green = Color::srgb(0.28, 0.78, 0.30);
                    let pink = Color::srgb(0.94, 0.38, 0.58);
                    let eye = Color::WHITE;
                    block(icon, 16., 38., 40., 6., 3., goo);
                    block(icon, 16., 32., 18., 18., 9., goo);
                    block(icon, 38., 32., 18., 18., 9., goo);
                    block(icon, 26., 18., 20., 20., 10., green);
                    block(icon, 44., 10., 12., 15., 6., pink);
                    block(icon, 31., 24., 4., 4., 2., eye);
                    block(icon, 37., 24., 4., 4., 2., eye);
                }
                GameMode::MechaSurvivor => {
                    let orange = Color::srgb(0.96, 0.44, 0.16);
                    let blue = Color::srgb(0.18, 0.46, 0.88);
                    let cyan = Color::srgb(0.38, 0.92, 1.0);
                    let white_armor = Color::srgb(0.94, 0.96, 1.0);
                    block(icon, 10., 10., 52., 52., 26., orange);
                    block(icon, 16., 16., 40., 40., 20., Color::srgb(0.12, 0.16, 0.24));
                    block(icon, 24., 22., 24., 26., 6., white_armor);
                    block(icon, 18., 24., 10., 16., 4., blue);
                    block(icon, 44., 24., 10., 16., 4., blue);
                    block(icon, 28., 26., 16., 6., 3., cyan);
                }
                GameMode::MathOdyssey => {
                    let em = Color::srgb(0.06, 0.62, 0.44);
                    let bl = Color::srgb(0.20, 0.48, 0.94);
                    let am = Color::srgb(0.96, 0.66, 0.14);
                    block(icon, 10., 10., 52., 52., 14., em);
                    block(icon, 16., 16., 40., 40., 8., white);
                    block(icon, 22., 24., 12., 10., 3., em);
                    block(icon, 22., 38., 22., 10., 3., bl);
                    block(icon, 46., 38., 8., 10., 3., am);
                    block(icon, 38., 22., 16., 12., 3., Color::srgb(0.99, 0.92, 0.72));
                }
                GameMode::AngryBirds => {
                    let red = Color::srgb(0.88, 0.12, 0.28);
                    let dark_red = Color::srgb(0.55, 0.06, 0.16);
                    let cream = Color::srgb(0.99, 0.95, 0.78);
                    let beak = Color::srgb(0.96, 0.62, 0.04);
                    let brow = Color::srgb(0.10, 0.12, 0.16);
                    block(icon, 10., 10., 52., 52., 26., dark_red);
                    block(icon, 13., 13., 46., 46., 23., red);
                    block(icon, 20., 40., 32., 16., 8., cream);
                    block(icon, 21., 27., 12., 12., 6., white);
                    block(icon, 37., 27., 12., 12., 6., white);
                    block(icon, 25., 31., 5., 5., 3., brow);
                    block(icon, 41., 31., 5., 5., 3., brow);
                    block(icon, 19., 22., 16., 5., 2., brow);
                    block(icon, 36., 22., 16., 5., 2., brow);
                    block(icon, 32., 36., 16., 9., 4., beak);
                }
                GameMode::Contra => {
                    let red = Color::srgb(0.92, 0.20, 0.16);
                    let skin = Color::srgb(0.94, 0.72, 0.54);
                    let gun = Color::srgb(0.22, 0.26, 0.30);
                    let gold = Color::srgb(1.0, 0.84, 0.30);
                    // Head & iconic red headband
                    block(icon, 20., 12., 28., 28., 12., skin);
                    block(icon, 16., 14., 36., 9., 4., red);
                    block(icon, 8., 18., 12., 6., 3., red);
                    // Olive torso & rifle
                    block(icon, 20., 38., 28., 22., 6., Color::srgb(0.32, 0.42, 0.24));
                    block(icon, 18., 44., 40., 8., 3., gun);
                    block(icon, 56., 42., 10., 12., 5., gold);
                }
                GameMode::CarrotDefense => {
                    let orange = Color::srgb(0.98, 0.50, 0.14);
                    let orange_hi = Color::srgb(1.0, 0.72, 0.34);
                    let leaf = Color::srgb(0.24, 0.76, 0.30);
                    let petal = Color::srgb(1.0, 0.84, 0.28);
                    // Yellow flower cushion
                    block(icon, 14., 42., 44., 18., 9., petal);
                    // Green carrot leaves
                    block(icon, 24., 6., 10., 18., 5., leaf);
                    block(icon, 38., 6., 10., 18., 5., leaf);
                    block(icon, 31., 4., 10., 16., 5., leaf);
                    // Cute chubby carrot body
                    block(icon, 19., 18., 34., 38., 16., orange);
                    block(icon, 23., 22., 10., 16., 5., orange_hi);
                    // Smiling eyes
                    let dark = Color::srgb(0.26, 0.14, 0.08);
                    block(icon, 27., 31., 6., 5., 2., dark);
                    block(icon, 39., 31., 6., 5., 2., dark);
                }
                GameMode::PixelAssault => {
                    block(icon, 15., 25., 29., 15., 3., white);
                    block(icon, 42., 28., 20., 7., 2., white);
                    block(icon, 25., 38., 10., 18., 2., pale);
                    block(icon, 10., 28., 8., 8., 2., pale);
                }
                GameMode::MushroomRun => {
                    block(icon, 13., 20., 46., 26., 19., white);
                    block(icon, 29., 40., 14., 20., 4., pale);
                    block(icon, 25., 25., 7., 7., 4., pale);
                    block(icon, 43., 30., 6., 6., 3., pale);
                }
                GameMode::TankBattle => {
                    block(icon, 14., 34., 44., 20., 5., white);
                    block(icon, 23., 24., 24., 13., 5., pale);
                    block(icon, 45., 28., 17., 5., 2., white);
                    for x in [22., 45.] {
                        block(icon, x, 50., 9., 9., 5., pale);
                    }
                }
                GameMode::SkyRaid => {
                    block(icon, 30., 13., 12., 47., 6., white);
                    block(icon, 12., 35., 48., 10., 4., pale);
                    block(icon, 22., 54., 28., 6., 3., white);
                }
                GameMode::Fishing => {
                    block(icon, 13., 25., 39., 27., 14., white);
                    block(icon, 48., 29., 14., 19., 3., pale);
                    block(icon, 22., 33., 5., 5., 3., Color::srgb(0.08, 0.50, 0.68));
                }
                GameMode::HoneyHunt => {
                    block(icon, 19., 28., 34., 32., 8., pale);
                    block(icon, 16., 21., 40., 10., 3., white);
                    block(icon, 25., 36., 22., 16., 7., Color::srgb(0.86, 0.52, 0.15));
                }
                GameMode::Snake => {
                    for (x, y) in [(14., 42.), (28., 42.), (42., 42.), (42., 28.), (42., 14.)] {
                        block(icon, x, y, 16., 16., 8., white);
                    }
                    block(icon, 51., 20., 4., 4., 2., Color::srgb(0.28, 0.68, 0.34));
                }
                GameMode::Minesweeper => {
                    block(icon, 18., 18., 36., 36., 18., white);
                    block(icon, 33., 9., 6., 12., 2., pale);
                    block(icon, 24., 26., 8., 8., 4., Color::srgb(0.38, 0.44, 0.54));
                }
                GameMode::Detective => {
                    icon.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(13.),
                            top: Val::Px(12.),
                            width: Val::Px(32.),
                            height: Val::Px(32.),
                            border: UiRect::all(Val::Px(5.)),
                            ..default()
                        },
                        BorderColor(white),
                        BorderRadius::all(Val::Percent(50.)),
                    ));
                    block(icon, 42., 42., 20., 8., 4., white);
                }
                GameMode::SpaceFarm => {
                    block(icon, 16., 16., 40., 40., 20., white);
                    block(icon, 28., 27., 16., 16., 8., Color::srgb(0.18, 0.56, 0.70));
                    block(icon, 32., 9., 8., 10., 4., pale);
                }
                GameMode::MusicFactory => {
                    for x in [12., 24., 36., 48.] {
                        block(icon, x, 16., 11., 43., 2., white);
                    }
                    for x in [20., 32., 44.] {
                        block(icon, x, 16., 7., 26., 2., Color::srgb(0.44, 0.24, 0.12));
                    }
                }
                GameMode::FruitNinja => {
                    block(icon, 15., 24., 42., 35., 18., white);
                    block(icon, 35., 15., 17., 9., 8., pale);
                    block(icon, 27., 31., 8., 8., 4., Color::srgb(0.84, 0.31, 0.24));
                }
                GameMode::Fortune => {
                    block(icon, 14., 14., 44., 44., 8., white);
                    for (x, y) in [(23., 23.), (42., 23.), (32., 32.), (23., 42.), (42., 42.)] {
                        block(icon, x, y, 7., 7., 4., Color::srgb(0.18, 0.55, 0.44));
                    }
                }
                GameMode::Slots | GameMode::FruitArcade => {
                    for x in [10., 29., 48.] {
                        block(icon, x, 20., 15., 33., 3., white);
                        block(icon, x + 4., 32., 7., 8., 4., Color::srgb(0.55, 0.23, 0.42));
                    }
                }
                GameMode::MoonFestival => {
                    block(icon, 15., 16., 42., 42., 21., white);
                    block(icon, 28., 13., 36., 41., 21., Color::srgb(0.78, 0.16, 0.18));
                }
                GameMode::Sudoku | GameMode::MagicSquare => {
                    for (col, x) in [15., 29., 43.].into_iter().enumerate() {
                        for (row, y) in [15., 29., 43.].into_iter().enumerate() {
                            block(
                                icon,
                                x,
                                y,
                                13.,
                                13.,
                                1.,
                                if (col + row) % 2 == 0 { white } else { pale },
                            );
                        }
                    }
                }
                GameMode::TwentyFour => {
                    block(icon, 13., 15., 25., 36., 5., pale);
                    block(icon, 32., 19., 25., 36., 5., white);
                    block(icon, 37., 26., 15., 15., 4., Color::srgb(0.79, 0.27, 0.23));
                }
                GameMode::Tangram => {
                    block(icon, 14., 14., 21., 21., 3., Color::srgb(0.89, 0.40, 0.36));
                    block(icon, 37., 14., 21., 21., 3., Color::srgb(0.94, 0.58, 0.27));
                    block(icon, 14., 37., 21., 21., 3., Color::srgb(0.95, 0.77, 0.30));
                    block(icon, 37., 37., 21., 21., 3., Color::srgb(0.39, 0.66, 0.48));
                }
                GameMode::Classic2048 | GameMode::Klotski | GameMode::Sokoban => {
                    for (x, y) in [(13., 13.), (37., 13.), (13., 37.), (37., 37.)] {
                        block(icon, x, y, 21., 21., 4., white);
                    }
                    if mode == GameMode::Sokoban {
                        block(
                            icon,
                            22.,
                            22.,
                            28.,
                            28.,
                            4.,
                            Color::srgba(0.28, 0.20, 0.12, 0.85),
                        );
                    }
                }
                _ => {
                    let symbol = match mode {
                        GameMode::Math => "+",
                        GameMode::Firefighters => "火",
                        _ => "游",
                    };
                    icon.spawn(Node {
                        width: Val::Percent(100.),
                        height: Val::Percent(100.),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|center| label(center, art, symbol, 31., Color::WHITE));
                }
            }
        });
}

// The world fills the phone; controls float above it in a collapsible bottom dock.
fn mobile_ui(commands: &mut Commands, s: &Session, art: &Art) {
    let (frame, frame_edge, accent, accent_text, panel_color, ink, soft_text) = match s.mode {
        GameMode::CloudBridge => (
            Color::srgb(0.035, 0.10, 0.22),
            Color::srgb(0.10, 0.72, 0.91),
            Color::srgb(0.18, 0.82, 0.94),
            Color::srgb(0.02, 0.12, 0.19),
            Color::srgb(0.10, 0.22, 0.35),
            Color::srgb(0.89, 0.96, 1.0),
            Color::srgb(0.70, 0.84, 0.93),
        ),
        GameMode::CrystalGarden => (
            Color::srgb(0.34, 0.22, 0.15),
            Color::srgb(0.67, 0.42, 0.25),
            Color::srgb(0.78, 0.39, 0.25),
            Color::WHITE,
            Color::srgb(0.92, 0.87, 0.73),
            Color::srgb(0.25, 0.20, 0.15),
            Color::srgb(0.48, 0.42, 0.34),
        ),
        GameMode::FreeBuild => (
            Color::srgb(0.88, 0.89, 0.87),
            Color::srgb(0.69, 0.73, 0.72),
            Color::srgb(0.18, 0.50, 0.49),
            Color::WHITE,
            Color::srgb(0.91, 0.93, 0.91),
            Color::srgb(0.18, 0.22, 0.22),
            Color::srgb(0.48, 0.54, 0.52),
        ),
        _ => (
            Color::srgb(0.14, 0.40, 0.65),
            Color::srgb(0.30, 0.68, 0.87),
            Color::srgb(0.97, 0.72, 0.23),
            Color::srgb(0.22, 0.29, 0.22),
            Color::srgb(0.84, 0.94, 0.76),
            Color::srgb(0.14, 0.27, 0.24),
            Color::srgb(0.40, 0.53, 0.45),
        ),
    };
    commands.spawn((UiRoot, Node {
        width: Val::Percent(100.), height: Val::Percent(100.), ..default()
    })).with_children(|root| {
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(10.),
                right: Val::Px(10.),
                top: Val::Px(8.),
                height: Val::Px(58.),
                ..default()
            },
            BackgroundColor(frame),
            BorderColor(frame_edge),
            BorderRadius::all(Val::Px(18.)),
        ));
        root.spawn((WorldInputBlocker, Node {
            position_type: PositionType::Absolute,
            left: Val::Px(24.), right: Val::Px(24.), top: Val::Px(18.),
            height: Val::Px(44.), justify_content: JustifyContent::SpaceBetween,
            ..row()
        },)).with_children(|p| {
            if s.mode == GameMode::FreeBuild {
                p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.), ..default() }).with_children(|p| {
                    label(p, art, s.mode.title(), 17., ink);
                    label(p, art, "想搭什么就搭什么", 11., soft_text);
                });
            } else {
                p.spawn(row()).with_children(|p| {
                    button(p, art, "←", Action::Previous, 44., 44., panel_color, ink);
                    p.spawn(Node { flex_direction: FlexDirection::Column, row_gap: Val::Px(2.), ..default() }).with_children(|p| {
                        label(p, art, s.mode.title(), 11., soft_text);
                        label(p, art, game::LEVEL_NAMES[s.work.level], 19., ink);
                    });
                    button(p, art, "→", Action::Next, 44., 44., panel_color, ink);
                });
            }
            p.spawn(row()).with_children(|p| {
                if matches!(s.mode, GameMode::Island | GameMode::CloudBridge | GameMode::CrystalGarden | GameMode::FreeBuild) {
                    button(p, art, "玩法", Action::MagnetModes, 56., 44., panel_color, accent);
                }
                button(p, art, if s.save.active == 0 { "小芽" } else { "小树" }, Action::Profile(1-s.save.active), 64., 44., panel_color, accent);
                button(p, art, "保存", Action::Save, 64., 44., panel_color, ink);
                button(p, art, "游戏库", Action::Library, 76., 44., panel_color, accent);
                button(p, art, "转向", Action::Rotate, 64., 44., panel_color, ink);
                button(p, art, "放大", Action::ZoomIn, 62., 44., panel_color, ink);
                label(p, art, format!("{}%", (1600. / s.zoom).round() as i32), 13., accent);
                button(p, art, "缩小", Action::ZoomOut, 62., 44., panel_color, ink);
            });
        });
        root.spawn((WorldInputBlocker, Node {
            position_type: PositionType::Absolute, left: Val::Px(24.), top: Val::Px(70.),
            max_width: Val::Percent(if s.build { 66. } else { 92. }), padding: UiRect::axes(Val::Px(14.), Val::Px(8.)),
            ..row()
        }, BackgroundColor(panel_color), BorderColor(frame_edge), BorderRadius::all(Val::Px(12.))))
        .with_children(|p| {
            label(p, art, if s.mode == GameMode::CrystalGarden { "布置" } else { "目标" }, 13., accent);
            label(p, art, &s.message, 14., ink);
        });
        let mut dock = if s.build {
            panel(Val::Auto, Val::Px(18.), Val::Px(92.), Val::Auto, Val::Px(236.))
        } else {
            panel(Val::Px(24.), Val::Px(24.), Val::Auto, Val::Px(16.), Val::Auto)
        };
        dock.padding = UiRect::all(Val::Px(12.));
        dock.border = UiRect::ZERO;
        dock.row_gap = Val::Px(10.);
        if s.build {
            dock.flex_direction = FlexDirection::Column;
            dock.max_height = Val::Px(430.);
        }
        root.spawn((WorldInputBlocker, dock, BackgroundColor(frame),
            BorderColor(frame_edge), BorderRadius::all(Val::Px(20.))))
        .with_children(|p| {
            if s.build {
                p.spawn(if s.build { Node { flex_wrap: FlexWrap::Wrap, row_gap: Val::Px(7.), column_gap: Val::Px(7.), ..row() } } else { row() }).with_children(|p| {
                    for m in [Material::Grass, Material::Wood, Material::Stone, Material::Crystal, Material::Brick, Material::Sand, Material::Snow, Material::Glass, Material::Lamp, Material::Leaf] {
                        button(p, art, m.label(), Action::Material(m), 100., 44.,
                            if s.material == m && !s.erase { accent } else { panel_color },
                            if s.material == m && !s.erase { accent_text } else { ink });
                    }
                    button(p, art, "拆除", Action::Erase, 80., 44., if s.erase { Color::srgb(1.,0.78,0.70) } else { panel_color }, if s.erase { ink } else { soft_text });
                    button(p, art, "撤销", Action::Undo, 80., 44., panel_color, soft_text);
                });
            } else if s.editor_open {
                p.spawn(row()).with_children(|p| {
                    button(p, art, format!("重复 {} 次", s.work.repeat), Action::Repeat, 120., 44., Color::srgb(0.98,0.81,0.44), INK);
                    button(p, art, format!("结束前进：{}", if s.work.finish_forward { "开" } else { "关" }), Action::Finish, 170., 44., SLATE, Color::WHITE);
                    button(p, art, "清空", Action::Clear, 70., 44., SLATE, SOFT);
                    button(p, art, "示范路线", Action::GuideRoute, 100., 44., MINT, NAVY);
                });
                p.spawn(Node { height: Val::Px(48.), ..row() }).with_children(|p| {
                    if s.work.program.is_empty() { label(p, art, "点下方指令，告诉机器人怎么走", 17., SOFT); }
                    let active = s.runner.as_ref().map(|r| if r.faulted { r.pc } else { r.pc.saturating_sub(1) } % s.work.program.len().max(1));
                    for (i, op) in s.work.program.iter().enumerate() {
                        button(p, art, format!("{} {}", i+1, op.label()), Action::Remove(i), 101., 44.,
                            if active == Some(i) { Color::srgb(1.,0.80,0.40) } else { Color::srgb(0.79,0.88,0.77) }, INK);
                    }
                });
                p.spawn(row()).with_children(|p| {
                    for op in [Instruction::Place, Instruction::Forward, Instruction::Left, Instruction::Right, Instruction::Back, Instruction::Jump, Instruction::Wait] {
                        button(p, art, format!("＋{}",op.label()), Action::Add(op), 136., 44., Color::srgb(0.85,0.91,0.95), INK);
                    }
                });

            }
            if s.build {
                p.spawn(Node { flex_wrap: FlexWrap::Wrap, row_gap: Val::Px(7.), ..row() }).with_children(|p| {
                    button(p, art, "视角回正", Action::ResetView, 100., 44., panel_color, ink);
                    if s.mode != GameMode::FreeBuild {
                        button(p, art, if s.mode == GameMode::CrystalGarden { "继续布置" } else { "编程 →" }, Action::Code, 100., 44., accent, accent_text);
                    }
                });
                label(p, art,
                    if s.erase { "拆除中 · 点材料恢复搭建" }
                    else if s.mode == GameMode::FreeBuild { "自由创作 · 作品自动保存" }
                    else if s.mode == GameMode::CrystalGarden { "轻点布置餐厅 · 拖动转视角" }
                    else { "轻点搭建 · 拖动转视角" },
                    13., soft_text);
                return;
            }
            p.spawn(Node { justify_content: JustifyContent::SpaceBetween, ..row() }).with_children(|p| {
                p.spawn(row()).with_children(|p| {
                    button(p, art, "搭建", Action::Build, 80., 44., if s.build { accent } else { panel_color }, if s.build { accent_text } else { soft_text });
                    button(p, art, if s.editor_open && !s.build { "收起 ↓" } else { "编程 ↑" },
                        if s.build { Action::Code } else { Action::ToggleEditor }, 100., 44., if !s.build && s.editor_open { accent } else { panel_color }, if !s.build && s.editor_open { accent_text } else { soft_text });
                });
                if !s.build && !s.editor_open {
                    label(p, art, if s.mode == GameMode::CloudBridge { "拖动查看桥梁 · 滚轮缩放" } else { "拖动环视小岛 · 滚轮缩放" }, 13., soft_text);
                }
                p.spawn(row()).with_children(|p| {
                    button(p, art, "复位", Action::Reset, 72., 44., panel_color, soft_text);
                    button(p, art, "单步", Action::Step, 72., 44., panel_color, soft_text);
                    button(p, art, if s.runner.as_ref().is_some_and(|r| r.running) { "Ⅱ 暂停" } else { "▶ 运行" }, Action::Run, 112., 44., accent, accent_text);
                });
            });
        });
    });
}

// Most games follow the phone sensor. Side-scrollers with approved
// landscape-only layouts stay horizontal rather than stretching into portrait.
fn game_wants_portrait(mode: GameMode, library_open: bool) -> bool {
    !library_open
        && matches!(
            mode,
            GameMode::SkyRaid | GameMode::Tetris | GameMode::Ball2048 | GameMode::Descent
        )
}
fn sync_game_orientation(
    s: Res<Session>,
    mut applied: Local<Option<(bool, bool, bool)>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    let portrait = game_wants_portrait(s.mode, s.library_open);
    let game_wide = matches!(
        s.mode,
        GameMode::ForestTrain
            | GameMode::TankBattle
            | GameMode::Firefighters
            | GameMode::Detective
            | GameMode::SpaceFarm
            | GameMode::RabbitHome
            | GameMode::BubbleBomber
            | GameMode::Gatefront
            | GameMode::GatefrontWeb
            | GameMode::PolyBridge
            | GameMode::BadPiggies
            | GameMode::Townscaper
            | GameMode::WorldOfGoo
            | GameMode::MechaSurvivor
            | GameMode::MathOdyssey
            | GameMode::AngryBirds
            | GameMode::CarrotDefense
            | GameMode::Contra
    ) && !s.library_open;
    // Lock orientation by default: only the few portrait-native games use portrait;
    // everything else (including the game library) stays locked to landscape.
    let dual_orientation = false;
    if *applied == Some((portrait, game_wide, dual_orientation)) {
        return;
    }
    #[cfg(target_os = "android")]
    {
        let Some(app) = bevy::window::ANDROID_APP.get() else {
            return;
        };
        // AndroidApp owns the VM and Activity global reference for this call.
        let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) };
        let result: jni::errors::Result<()> = vm.attach_current_thread(|env| {
            let activity =
                unsafe { jni::objects::JObject::from_raw(env, app.activity_as_ptr().cast()) };
            env.call_method(
                &activity,
                jni::jni_str!("setRequestedOrientation"),
                jni::jni_sig!("(I)V"),
                // 4 = SCREEN_ORIENTATION_SENSOR: let these games use either
                // direction and let their viewport-specific UI choose a layout.
                &[jni::objects::JValue::Int(if dual_orientation {
                    4
                } else if portrait {
                    1
                } else {
                    0
                })],
            )?;
            Ok(())
        });
        if let Err(error) = result {
            eprintln!("Cannot update screen orientation: {error}");
            return;
        }
    }
    // Desktop follows the same orientation transition for consistent capture
    // and iteration across target platforms.
    if cfg!(not(target_os = "android"))
        && !dual_orientation
        && std::env::var_os("MAGNET_CAPTURE_SIZE").is_none()
    {
        if let Ok(mut window) = windows.single_mut() {
            let phone_preview = std::env::var_os("MAGNET_PHONE_PREVIEW").is_some();
            let (width, height) = if portrait {
                if phone_preview {
                    (540., 960.)
                } else if s.mode == GameMode::Descent {
                    (600., 900.)
                } else {
                    (560., 900.)
                }
            } else if phone_preview {
                (960., 540.)
            } else if game_wide {
                (1280., 720.)
            } else {
                (1280., 800.)
            };
            window.resolution.set(width, height);
        }
    }
    *applied = Some((portrait, game_wide, dual_orientation));
}
#[cfg(test)]
mod orientation_tests {
    use super::*;
    #[test]
    fn only_selected_games_use_portrait_and_library_restores_landscape() {
        for portrait_mode in [
            GameMode::Descent,
            GameMode::SkyRaid,
            GameMode::Ball2048,
            GameMode::Tetris,
        ] {
            assert!(game_wants_portrait(portrait_mode, false));
            assert!(!game_wants_portrait(portrait_mode, true));
        }
        for landscape_mode in [
            GameMode::Island,
            GameMode::CloudBridge,
            GameMode::CrystalGarden,
            GameMode::FreeBuild,
            GameMode::Math,
            GameMode::Firefighters,
            GameMode::Detective,
            GameMode::SpaceFarm,
            GameMode::MusicFactory,
            GameMode::PixelAssault,
            GameMode::MushroomRun,
            GameMode::TankBattle,
            GameMode::BubbleIsland,
            GameMode::BubbleBomber,
            GameMode::FruitNinja,
            GameMode::Fortune,
            GameMode::Slots,
            GameMode::FruitArcade,
            GameMode::Fishing,
            GameMode::HoneyHunt,
            GameMode::MoonFestival,
            GameMode::GardenDefense,
            GameMode::Sokoban,
            GameMode::Minesweeper,
            GameMode::Sudoku,
            GameMode::MagicSquare,
            GameMode::TwentyFour,
            GameMode::Tangram,
        ] {
            assert!(!game_wants_portrait(landscape_mode, true));
            assert!(!game_wants_portrait(landscape_mode, false));
        }
    }
}

#[cfg(test)]
#[path = "tank_controls_tests.rs"]
mod tank_controls_tests;

#[cfg(test)]
mod tank_stick_tests {
    use super::*;
    #[test]
    fn dead_zone_and_four_directions() {
        assert_eq!(tank_stick_direction(Vec2::new(5., 8.), 90., None), None);
        for (point, expected) in [
            (Vec2::new(70., 20.), (1, 0)),
            (Vec2::new(-70., 20.), (-1, 0)),
            (Vec2::new(20., -70.), (0, -1)),
            (Vec2::new(20., 70.), (0, 1)),
        ] {
            assert_eq!(tank_stick_direction(point, 90., None), Some(expected));
            assert_eq!(tank_stick_direction(point * 3., 90., None), Some(expected));
        }
    }
}

#[cfg(test)]
mod bomber_joystick_tests {
    use super::*;

    #[test]
    fn joystick_has_dead_zone_and_uses_dominant_axis() {
        assert_eq!(bomber_joystick_direction(Vec2::ZERO, 56.), None);
        assert_eq!(bomber_joystick_direction(Vec2::new(5., -5.), 56.), None);
        assert_eq!(
            bomber_joystick_direction(Vec2::new(45., 20.), 56.),
            Some((1, 0))
        );
        assert_eq!(
            bomber_joystick_direction(Vec2::new(-45., 20.), 56.),
            Some((-1, 0))
        );
        assert_eq!(
            bomber_joystick_direction(Vec2::new(20., -45.), 56.),
            Some((0, -1))
        );
        assert_eq!(
            bomber_joystick_direction(Vec2::new(20., 45.), 56.),
            Some((0, 1))
        );
        // A captured finger may leave the ring without losing its direction.
        assert_eq!(
            bomber_joystick_direction(Vec2::new(500., 20.), 56.),
            Some((1, 0))
        );
    }
}

#[cfg(test)]
mod bomber_multitouch_tests {
    use super::*;
    use bevy::input::{
        InputPlugin,
        touch::{TouchInput, TouchPhase},
    };

    #[test]
    fn captured_joystick_survives_second_finger_and_stops_on_release() {
        let mut app = App::new();
        app.add_plugins(InputPlugin)
            .init_resource::<Time>()
            .init_resource::<BomberHold>()
            .add_systems(Update, bomber_joystick_input);
        let mut session = Session::new();
        session.mode = GameMode::BubbleBomber;
        session.library_open = false;
        session.help_open = false;
        session.bomber = BomberGame::new();
        session.bomber.bricks.clear();
        session.bomber.bushes.clear();
        session.bomber.pots.clear();
        app.insert_resource(session);
        let window = app
            .world_mut()
            .spawn((Window::default(), PrimaryWindow))
            .id();
        app.world_mut().spawn((
            BomberJoystick,
            ComputedNode {
                size: Vec2::splat(100.),
                ..default()
            },
            GlobalTransform::from_translation(Vec3::new(100., 100., 0.)),
        ));
        let knob = app
            .world_mut()
            .spawn((BomberJoystickKnob, Node::default()))
            .id();
        app.world_mut().spawn((
            BomberTouchPlace,
            ComputedNode {
                size: Vec2::splat(100.),
                ..default()
            },
            GlobalTransform::from_translation(Vec3::new(800., 100., 0.)),
        ));
        let send = |app: &mut App, id, phase, position| {
            app.world_mut().send_event(TouchInput {
                window,
                id,
                phase,
                position,
                force: None,
            });
        };
        send(&mut app, 11, TouchPhase::Started, Vec2::new(100., 70.));
        app.update();
        assert_eq!(app.world().resource::<Session>().bomber.player, (2, 7));
        assert_eq!(app.world().resource::<BomberHold>().touch_id, Some(11));
        send(&mut app, 22, TouchPhase::Started, Vec2::new(800., 100.));
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(170));
        app.update();
        let session = app.world().resource::<Session>();
        assert_eq!(session.bomber.player, (2, 6));
        assert_eq!(session.bomber.bombs.len(), 1);
        assert_eq!(
            (session.bomber.bombs[0].x, session.bomber.bombs[0].y),
            (2, 6)
        );
        assert_eq!(app.world().resource::<BomberHold>().touch_id, Some(11));
        send(&mut app, 11, TouchPhase::Ended, Vec2::new(100., 70.));
        app.update();
        assert_eq!(app.world().resource::<Session>().bomber.player, (2, 6));
        assert_eq!(app.world().resource::<BomberHold>().direction, None);
        assert_eq!(
            app.world().get::<Node>(knob).unwrap().left,
            Val::Percent(27.)
        );
    }
}

#[cfg(test)]
mod bomber_gameplay_tests {
    use super::*;
    fn empty_arena() -> BomberGame {
        let mut g = BomberGame::new();
        g.bricks.clear();
        g.bushes.clear();
        g.pots.clear();
        g.enemies.clear();
        g
    }
    fn enemy(x: i8, y: i8, kind: u8) -> BomberEnemy {
        BomberEnemy {
            x,
            y,
            kind,
            step: 0,
            visual: Vec2::new(x as f32, y as f32),
        }
    }
    #[test]
    fn retry_keeps_round_and_upgrades_without_farming_score() {
        let mut g = BomberGame::new();
        g.round = 7;
        g.score = 900;
        g.load_round();
        g.score = 1300;
        g.blast_range = 4;
        g.bomb_capacity = 3;
        g.failed = true;
        g.lives = 0;
        g.reset();
        assert_eq!(g.round, 7);
        assert_eq!(g.score, 900);
        assert_eq!(g.lives, 3);
        assert_eq!(g.blast_range, 4);
        assert_eq!(g.bomb_capacity, 3);
        assert!(!g.started);
        assert!(!g.failed);
        assert!(!g.enemies.is_empty());
    }
    #[test]
    fn patrol_chase_and_flank_choose_different_routes() {
        let mut g = empty_arena();
        g.round = 3;
        g.player = (4, 4);
        g.last_move = (1, 0);
        g.enemies = vec![enemy(6, 4, 0)];
        g.move_enemies();
        assert_eq!((g.enemies[0].x, g.enemies[0].y), (7, 4));
        g.enemies = vec![enemy(6, 4, 1)];
        g.move_enemies();
        assert_eq!((g.enemies[0].x, g.enemies[0].y), (5, 4));
        g.enemies = vec![enemy(4, 2, 1)];
        g.move_enemies();
        assert_eq!((g.enemies[0].x, g.enemies[0].y), (4, 3));
        g.enemies = vec![enemy(4, 2, 2)];
        g.move_enemies();
        assert_eq!((g.enemies[0].x, g.enemies[0].y), (5, 2));
        g.round = 1;
        assert!(g.behavior(1) == BomberBehavior::Patrol);
        g.round = 2;
        assert!(g.behavior(2) == BomberBehavior::Patrol);
    }
    #[test]
    fn chain_reward_upgrades_only_once_per_round() {
        let mut g = empty_arena();
        g.started = true;
        g.enemy_clock = 10.;
        g.invulnerable = 10.;
        g.enemies = vec![enemy(16, 8, 0)];
        for expected_chains in 1..=2 {
            g.bombs = vec![
                WaterBomb {
                    x: 2,
                    y: 0,
                    fuse: 0.,
                    range: 2,
                },
                WaterBomb {
                    x: 4,
                    y: 0,
                    fuse: 2.,
                    range: 2,
                },
            ];
            g.advance(0.02);
            assert_eq!(g.round_chains, expected_chains);
            assert_eq!(g.blast_range, 3);
        }
    }
    #[test]
    fn round_clear_awards_once_pauses_then_waits_for_next_input() {
        let mut g = empty_arena();
        g.started = true;
        g.lives = 2;
        g.advance(0.02);
        assert_eq!(g.round, 1);
        assert_eq!(g.total_stars, 3);
        assert_eq!(g.lives, 3);
        let score = g.score;
        let time = g.remaining;
        let player = g.player;
        g.move_player(1, 0);
        g.place_bomb();
        assert_eq!(g.player, player);
        assert!(g.bombs.is_empty());
        for _ in 0..10 {
            g.advance(0.02);
        }
        assert_eq!(g.remaining, time);
        assert_eq!(g.score, score);
        for _ in 0..60 {
            g.advance(0.02);
        }
        assert_eq!(g.round, 2);
        assert!(!g.started);
        assert_eq!(g.total_stars, 3);
        assert_eq!(g.score, score);
    }
    #[test]
    fn optional_goals_are_attainable_and_do_not_block_clearing() {
        for round in [2, 7] {
            let mut g = BomberGame::new();
            g.round = round;
            g.load_round();
            assert!(g.pots.len() >= 2);
        }
        let mut g = empty_arena();
        g.round = 2;
        g.pots = vec![(2, 0), (4, 0)];
        g.explode(WaterBomb {
            x: 3,
            y: 0,
            fuse: 0.,
            range: 1,
        });
        assert_eq!(g.round_pots, 2);
        assert!(g.goal_complete());
        g.round = 3;
        g.round_chains = 0;
        g.started = true;
        g.advance(0.02);
        assert!(g.clear_wait > 0.);
        assert_eq!(g.total_stars, 2);
    }
}
